//! Chromium and the DevTools protocol: the browser started headless with a debugging port, and one
//! WebSocket connection to it per test thread, which sends commands and keeps the events it reads.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

use crate::Result;

/// The Chromium to drive: `STATLAB_CHROMIUM` if set, else Playwright's (which cloud sessions have),
/// else one on the path (GitHub's runners have Google Chrome).
fn chromium() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("STATLAB_CHROMIUM") {
        return Ok(PathBuf::from(path));
    }
    let preinstalled = Path::new("/opt/pw-browsers/chromium");
    if preinstalled.exists() {
        return Ok(preinstalled.to_path_buf());
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    for name in ["chromium", "chromium-browser", "google-chrome", "google-chrome-stable"] {
        for dir in std::env::split_paths(&path) {
            if dir.join(name).is_file() {
                return Ok(dir.join(name));
            }
        }
    }
    Err("No Chromium found: set STATLAB_CHROMIUM to its path.".to_owned())
}

/// A headless Chromium, stopped when dropped.
pub struct Browser {
    child: Child,
    profile: PathBuf,
    /// The browser's WebSocket address.
    pub address: String,
}

impl Browser {
    pub fn launch() -> Result<Browser> {
        let profile = std::env::temp_dir().join(format!("statlab-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&profile);
        std::fs::create_dir_all(&profile).map_err(|error| error.to_string())?;
        let mut child = Command::new(chromium()?)
            // Chromium reads file names in the system's encoding: without a UTF-8 locale (as in a
            // bare container) it cannot open a file whose name is not ASCII.
            .env("LC_ALL", "C.UTF-8")
            .args([
                "--headless=new",
                "--no-sandbox",
                "--remote-debugging-port=0",
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-domain-reliability",
                "--disable-sync",
                "--disable-default-apps",
                "--disable-extensions",
                "--no-pings",
                "--metrics-recording-only",
                "--disable-features=OptimizationHints,MediaRouter,Translate,AutofillServerCommunication",
                "--window-size=1280,800",
            ])
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("Chromium: {error}"))?;
        let stderr = child.stderr.take().ok_or("Chromium has no stderr")?;
        let mut lines = BufReader::new(stderr).lines();
        let address = loop {
            let Some(Ok(line)) = lines.next() else {
                let _ = child.kill();
                return Err("Chromium stopped before it listened for DevTools.".to_owned());
            };
            if let Some(address) = line.strip_prefix("DevTools listening on ") {
                break address.trim().to_owned();
            }
        };
        // Keep reading what Chromium writes, so it never blocks on a full pipe.
        std::thread::spawn(move || for _ in lines {});
        Ok(Browser { child, profile, address })
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.profile);
    }
}

/// One connection to the browser. Commands to a page carry its session.
pub struct Cdp {
    socket: WebSocket<TcpStream>,
    next: u64,
    /// Events read while waiting for answers, oldest first.
    pub events: VecDeque<Value>,
}

impl Cdp {
    pub fn connect(address: &str) -> Result<Cdp> {
        let rest = address.strip_prefix("ws://").ok_or("not a ws:// address")?;
        let host = rest.split('/').next().unwrap_or_default();
        let stream = TcpStream::connect(host).map_err(|error| error.to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(60))).map_err(|error| error.to_string())?;
        stream.set_nodelay(true).map_err(|error| error.to_string())?;
        let (socket, _) = tungstenite::client(address, stream).map_err(|error| error.to_string())?;
        Ok(Cdp { socket, next: 0, events: VecDeque::new() })
    }

    fn read(&mut self) -> Result<Value> {
        loop {
            match self.socket.read().map_err(|error| format!("DevTools: {error}"))? {
                Message::Text(text) => return serde_json::from_str(text.as_str()).map_err(|error| error.to_string()),
                Message::Binary(bytes) => return serde_json::from_slice(&bytes).map_err(|error| error.to_string()),
                Message::Close(_) => return Err("DevTools closed the connection".to_owned()),
                _ => {}
            }
        }
    }

    /// Send a command and wait for its answer, keeping the events that come first.
    pub fn call(&mut self, session: Option<&str>, method: &str, params: Value) -> Result<Value> {
        self.next += 1;
        let id = self.next;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        self.socket.send(Message::text(message.to_string())).map_err(|error| format!("DevTools: {error}"))?;
        loop {
            let message = self.read()?;
            if message.get("id").and_then(Value::as_u64) == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(format!("{method}: {}", error.get("message").and_then(Value::as_str).unwrap_or("failed")));
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            if message.get("method").is_some() {
                self.events.push_back(message);
            }
        }
    }

    /// Read whatever events have arrived, without waiting long.
    pub fn poll(&mut self) -> Result<()> {
        // An empty command's answer comes after every event sent before it.
        self.call(None, "Browser.getVersion", json!({}))?;
        Ok(())
    }
}
