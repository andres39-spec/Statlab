//! `cargo xtask cli-smoke` (after `build`): installs the command line from the tarball the build
//! wrote (dist/cli/statlab-<version>.tgz, the same bytes as dist/cli/statlab.tgz) into a new folder,
//! as npm does from statlab.cc, and runs it: --version, check and run on a small CSV file, run on a
//! project that brings its own data (as an AI assistant writes one), and `statlab mcp` driven over
//! standard input and output as an AI app drives it (initialize, the initialized notification,
//! tools/list and tools/call). The package is the Rust command line compiled to WebAssembly, with
//! no Python and nothing to download. A translation of v1's `scripts/cli/smoke.mjs`, which used the
//! official MCP client; statlab-cli's tests hold the server to the protocol message by message.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use statlab_data::js::to_fixed;

use crate::{Result, root};

/// A folder of its own under the system's temporary folder, removed when dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn write(path: &Path, bytes: impl AsRef<[u8]>) -> Result<()> {
    fs::write(path, bytes).map_err(|error| format!("{}: {error}", path.display()))
}

fn said(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

/// The diameters of the CSV file and of the project, as v1's smoke test made them.
fn diameters(step: usize, modulus: usize, middle: f64) -> Vec<String> {
    (0..30).map(|i| to_fixed(25.0 + (((i * step) % modulus) as f64 - middle) * 0.002, 3)).collect()
}

/// A JSON-RPC conversation with `statlab mcp` over its standard input and output.
struct Mcp {
    child: std::process::Child,
    input: std::process::ChildStdin,
    output: BufReader<std::process::ChildStdout>,
    next: u64,
}

impl Mcp {
    fn send(&mut self, message: &Value) -> Result<()> {
        writeln!(self.input, "{message}").and_then(|()| self.input.flush()).map_err(|error| format!("statlab mcp: {error}"))
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next += 1;
        let id = self.next;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let mut line = String::new();
            if self.output.read_line(&mut line).map_err(|error| format!("statlab mcp: {error}"))? == 0 {
                return Err(format!("statlab mcp stopped before answering {method}"));
            }
            let message: Value = serde_json::from_str(&line).map_err(|error| format!("statlab mcp wrote {line:?}: {error}"))?;
            if message["id"] == json!(id) {
                if message.get("error").is_some() {
                    return Err(format!("statlab mcp: {method}: {}", message["error"]));
                }
                return Ok(message["result"].clone());
            }
        }
    }
}

pub fn cli_smoke(args: &[String]) -> Result<()> {
    if !args.is_empty() {
        return Err("Usage: cargo xtask cli-smoke".to_owned());
    }
    let cli = root().join("dist/cli");
    let latest = cli.join("statlab.tgz");
    if !latest.exists() {
        return Err(format!("{} is missing: run cargo xtask build first.", latest.display()));
    }
    let mut versioned: Vec<String> = fs::read_dir(&cli)
        .map_err(|error| error.to_string())?
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| {
            name.strip_prefix("statlab-").and_then(|rest| rest.strip_suffix(".tgz")).is_some_and(|version| {
                let parts: Vec<&str> = version.split('.').collect();
                parts.len() == 3 && parts.iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            })
        })
        .collect();
    versioned.sort();
    let [name] = versioned.as_slice() else {
        return Err(format!(
            "dist/cli should hold one versioned tarball, not {}.",
            if versioned.is_empty() { "none".to_owned() } else { versioned.join(", ") }
        ));
    };
    let tarball = cli.join(name);
    if read(&tarball)? != read(&latest)? {
        return Err(format!("{name} and statlab.tgz differ."));
    }
    let number = &name["statlab-".len()..name.len() - ".tgz".len()];

    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |time| time.as_nanos());
    let scratch = Scratch(std::env::temp_dir().join(format!("statlab-cli-{}-{stamp}", std::process::id())));
    let dir = &scratch.0;
    fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let npm = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let installed = Command::new(npm)
        .args(["install", "--no-audit", "--no-fund", "--loglevel=error", "--prefix"])
        .arg(dir)
        .arg(&tarball)
        .status()
        .map_err(|error| format!("npm: {error}"))?;
    if !installed.success() {
        return Err(format!("npm install {name} failed ({installed})"));
    }
    let bin = dir.join("node_modules/.bin/statlab");
    let statlab = |args: &[&str]| -> Result<Output> {
        Command::new(&bin)
            .args(args)
            .current_dir(dir)
            .env("LANG", "en_US.UTF-8")
            .output()
            .map_err(|error| format!("{}: {error}", bin.display()))
    };
    let mut failures = Vec::new();

    let version = statlab(&["--version"])?;
    if !version.status.success() || !String::from_utf8_lossy(&version.stdout).starts_with(&format!("StatLab command line {number} (build "))
    {
        failures.push(format!("--version: {}", said(&version)));
    }

    write(&dir.join("lot.csv"), format!("Diameter\n{}\n", diameters(7, 11, 5.0).join("\n")))?;
    let recipe = json!({
        "format": "statlab-recipe",
        "version": 1,
        "name": "Smoke test",
        "steps": [{ "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Diameter"] } }],
    });
    write(&dir.join("recipe.json"), recipe.to_string())?;
    let check = statlab(&["check", "recipe.json", "lot.csv"])?;
    if !check.status.success() || !String::from_utf8_lossy(&check.stdout).contains("The step is ready.") {
        failures.push(format!("check: {}", said(&check)));
    }

    let run = statlab(&["run", "recipe.json", "lot.csv", "-o", "report.pdf", "-o", "lot.statlab"])?;
    let done = |entry: &Value| entry["status"]["state"] == "done";
    if !run.status.success() {
        failures.push(format!("run: {}", said(&run)));
    } else if !read(&dir.join("report.pdf"))?.starts_with(b"%PDF-") {
        failures.push("run wrote no PDF".to_owned());
    } else {
        let saved: Value = serde_json::from_slice(&read(&dir.join("lot.statlab"))?).map_err(|error| format!("lot.statlab: {error}"))?;
        if !saved["output"].as_array().is_some_and(|output| output.iter().any(done)) {
            failures.push("run wrote no result".to_owned());
        }
    }

    // A whole project as an AI assistant writes it: data, details, notes and analyses in one file.
    let values: Vec<f64> = diameters(5, 13, 6.0).iter().map(|value| value.parse().unwrap_or(f64::NAN)).collect();
    let project = json!({
        "format": "statlab-recipe",
        "version": 2,
        "name": "Lathe 3",
        "description": "Thirty shafts in the order made.",
        "data": { "columns": [{ "name": "Diameter (mm)", "type": "numeric", "values": values }] },
        "steps": [
            { "note": "Is the diameter stable?" },
            { "command": "stat.control-charts.individuals.i-mr", "settings": { "columns": ["Diameter (mm)"] } },
        ],
    });
    write(&dir.join("lathe-3.json"), project.to_string())?;
    let own = statlab(&["run", "lathe-3.json", "-o", "lathe-3.statlab"])?;
    if !own.status.success() {
        failures.push(format!("run with its own data: {}", said(&own)));
    } else {
        let saved: Value =
            serde_json::from_slice(&read(&dir.join("lathe-3.statlab"))?).map_err(|error| format!("lathe-3.statlab: {error}"))?;
        let output = saved["output"].as_array().cloned().unwrap_or_default();
        if saved["info"]["title"] != "Lathe 3" || !output.iter().any(|entry| entry["kind"] == "note") || !output.iter().any(done) {
            let kinds: Vec<String> = output.iter().map(|entry| entry["kind"].as_str().unwrap_or("?").to_owned()).collect();
            failures.push(format!("run with its own data wrote {} and {}", saved["info"], kinds.join(", ")));
        }
    }

    // statlab mcp, as an AI app starts it.
    let mut child = Command::new(&bin)
        .arg("mcp")
        .current_dir(dir)
        .env("LANG", "en_US.UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("statlab mcp: {error}"))?;
    let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else { return Err("statlab mcp: no pipes".to_owned()) };
    let mut mcp = Mcp { child, input, output: BufReader::new(output), next: 0 };
    let talk = |mcp: &mut Mcp, failures: &mut Vec<String>| -> Result<()> {
        let hello = mcp.request(
            "initialize",
            json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "smoke", "version": "1.0.0" } }),
        )?;
        if hello["serverInfo"]["name"] != "statlab" || !hello["protocolVersion"].is_string() {
            failures.push(format!("mcp initialize: {hello}"));
        }
        mcp.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        let tools = mcp.request("tools/list", json!({}))?;
        let names: Vec<&str> =
            tools["tools"].as_array().map(|tools| tools.iter().filter_map(|tool| tool["name"].as_str()).collect()).unwrap_or_default();
        if names != ["get_guide", "describe_data", "check_recipe", "run_recipe"] {
            failures.push(format!("mcp tools: {}", names.join(", ")));
        }
        let text = |result: &Value| -> String {
            result["content"]
                .as_array()
                .map(|parts| parts.iter().filter_map(|part| part["text"].as_str()).collect::<Vec<_>>().join("\n"))
                .unwrap_or_default()
        };
        let described = mcp.request("tools/call", json!({ "name": "describe_data", "arguments": { "data_file": "lot.csv" } }))?;
        if described["isError"] == true || !text(&described).contains("`Diameter`: numeric; 30 values") {
            failures.push(format!("mcp describe_data: {described}"));
        }
        let ran = mcp.request(
            "tools/call",
            json!({ "name": "run_recipe", "arguments": { "recipe": project, "outputs": ["mcp.statlab", "mcp.pdf"] } }),
        )?;
        let said = text(&ran);
        if ran["isError"] == true || !said.contains("# Lathe 3") || !said.contains("Is the diameter stable?") {
            failures.push(format!("mcp run_recipe: {said}"));
        } else if !read(&dir.join("mcp.pdf"))?.starts_with(b"%PDF-") {
            failures.push("mcp run_recipe wrote no PDF".to_owned());
        }
        Ok(())
    };
    let talked = talk(&mut mcp, &mut failures);
    drop(mcp.input);
    let ended = mcp.child.wait().map_err(|error| format!("statlab mcp: {error}"))?;
    talked?;
    if !ended.success() {
        failures.push(format!("statlab mcp ended with {ended} when its input closed"));
    }

    if failures.is_empty() {
        println!(
            "✓ The command line installs from {} and runs:\n{}\n✓ It runs a project with its own data, and serves MCP clients.",
            tarball.display(),
            String::from_utf8_lossy(&run.stdout)
        );
        Ok(())
    } else {
        Err(failures.iter().map(|failure| format!("✕ {failure}")).collect::<Vec<_>>().join("\n"))
    }
}
