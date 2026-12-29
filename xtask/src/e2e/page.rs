//! A page of the built site in a browser context of its own (its own storage, as a fresh visitor
//! has), and what a test does with it: find elements as the accessibility tree names them, click,
//! type and press keys as a person does, read the clipboard and downloads, and wait for the page.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::cdp::Cdp;
use crate::Result;

/// How long a test waits for the page to show something before it fails.
const PATIENCE: Duration = Duration::from_secs(15);

/// The browser has one clipboard for all its pages: a test that uses it holds it to the end.
static CLIPBOARD: Mutex<()> = Mutex::new(());

/// What the page asks the engine's worker, kept for the test (`e2e.requests`); while `e2e.hold` is
/// true requests wait until `e2e.release()`, and with `e2e.fail` set the engine answers each with
/// that error, as the app's own error path expects. `e2e.workers` holds each worker the page made
/// (with `terminated`), `e2e.reply(i, data)` answers as worker i would and `e2e.crash(i, message)`
/// makes it fail as a crashed worker does. Anything the site's rules (`public/_headers`) refuse is
/// written to the console as an error, so every test that ends in `no_errors` holds the app to them.
const ENGINE_PROBE: &str = "(() => {
  document.addEventListener('securitypolicyviolation', (event) =>
    console.error(`Content Security Policy: ${event.effectiveDirective} refused ${event.blockedURI} at ${event.sourceFile}:${event.lineNumber}`));
  const post = Worker.prototype.postMessage;
  const e2e = (window.e2e = { requests: [], hold: false, held: [], fail: null, workers: [] });
  const Made = window.Worker;
  window.Worker = class extends Made {
    constructor(...args) { super(...args); this.terminated = false; e2e.workers.push(this) }
    terminate() { this.terminated = true; return super.terminate() }
  };
  e2e.reply = (worker, data) => e2e.workers[worker].dispatchEvent(new MessageEvent('message', { data }));
  e2e.crash = (worker, message) => e2e.workers[worker].dispatchEvent(new ErrorEvent('error', { message, cancelable: true }));
  e2e.release = () => { e2e.hold = false; for (const [worker, message] of e2e.held.splice(0)) post.call(worker, message) };
  Worker.prototype.postMessage = function (message, ...rest) {
    if (message && message.type === 'rust') {
      e2e.requests.push(JSON.parse(JSON.stringify(message)));
      if (e2e.fail !== null) {
        const reply = { type: 'error', id: message.id, message: e2e.fail };
        setTimeout(() => this.dispatchEvent(new MessageEvent('message', { data: reply })));
        return;
      }
      if (e2e.hold) { e2e.held.push([this, message]); return }
    }
    return post.call(this, message, ...rest);
  };
})()";

/// An element, by the browser's id for its node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct El(i64);

/// Which accessible names match.
#[derive(Clone, Copy, Debug)]
pub enum Name<'a> {
    Any,
    Is(&'a str),
    Starts(&'a str),
    Has(&'a str),
    Ends(&'a str),
}

impl Name<'_> {
    fn matches(&self, name: &str) -> bool {
        match self {
            Name::Any => true,
            Name::Is(text) => name == *text,
            Name::Starts(text) => name.starts_with(text),
            Name::Has(text) => name.contains(text),
            Name::Ends(text) => name.ends_with(text),
        }
    }
}

/// Whether the whole app is up (`ui/takeover.rs` marks the page).
pub const READY: &str = "document.documentElement.dataset.statlab === 'ready'";

/// What a page starts with.
#[derive(Clone, Debug)]
pub struct Setup {
    /// The browser's language (`navigator.language`), which sets the app's language and regional
    /// settings on a first visit.
    pub locale: &'static str,
    /// localStorage before the app starts: the autosaved worksheet, the language, the user's name.
    pub storage: Vec<(String, String)>,
    /// The path the page opens.
    pub path: &'static str,
    pub width: u32,
    pub height: u32,
}

impl Default for Setup {
    fn default() -> Setup {
        Setup { locale: "en-US", storage: Vec::new(), path: "/", width: 1280, height: 800 }
    }
}

impl Setup {
    pub fn locale(mut self, locale: &'static str) -> Setup {
        self.locale = locale;
        self
    }

    /// The worksheet the app starts with, as if autosaved: columns as `{ name, type, values }`.
    pub fn worksheet(mut self, columns: Value) -> Setup {
        let record = json!({ "savedAt": 1, "worksheet": { "version": 1, "columns": columns } });
        self.storage.push(("statlab.worksheetBackup".to_owned(), record.to_string()));
        self
    }

    pub fn store(mut self, key: &str, value: &str) -> Setup {
        self.storage.push((key.to_owned(), value.to_owned()));
        self
    }
}

pub struct Page {
    cdp: Cdp,
    session: String,
    context: String,
    /// The page's target, whose id is also its main frame's.
    target: String,
    pub base: String,
    /// Errors the page reported (uncaught exceptions and console errors).
    pub errors: Vec<String>,
    /// Errors a test expects, which `errors` leaves out.
    pub expected_errors: Vec<String>,
    downloads: PathBuf,
    /// Finished downloads: the name the page gave and the file.
    finished: Vec<(String, PathBuf)>,
    started: Vec<(String, String)>,
    chooser: Option<i64>,
    /// Requests held by `refuse`, to be answered with an error status.
    paused: Vec<(String, u32)>,
    refused: Vec<(String, u32)>,
    /// Requests `hold` keeps waiting: what their URLs contain, and the ones waiting now.
    held: Vec<String>,
    waiting: Vec<String>,
    clipboard: Option<MutexGuard<'static, ()>>,
}

impl Page {
    /// A new browser context with one page, opened at `setup.path` once its storage is set.
    pub fn open(address: &str, base: &str, setup: Setup) -> Result<Page> {
        let mut cdp = Cdp::connect(address)?;
        let context = cdp.call(None, "Target.createBrowserContext", json!({ "disposeOnDetach": true }))?["browserContextId"]
            .as_str()
            .ok_or("no browser context")?
            .to_owned();
        let target = cdp.call(None, "Target.createTarget", json!({ "url": "about:blank", "browserContextId": context }))?["targetId"]
            .as_str()
            .ok_or("no target")?
            .to_owned();
        let session = cdp.call(None, "Target.attachToTarget", json!({ "targetId": target, "flatten": true }))?["sessionId"]
            .as_str()
            .ok_or("no session")?
            .to_owned();
        let downloads = std::env::temp_dir().join(format!("statlab-e2e-downloads-{context}"));
        std::fs::create_dir_all(&downloads).map_err(|error| error.to_string())?;
        let mut page = Page {
            cdp,
            session,
            context: context.clone(),
            target,
            base: base.to_owned(),
            errors: Vec::new(),
            expected_errors: Vec::new(),
            downloads: downloads.clone(),
            finished: Vec::new(),
            started: Vec::new(),
            chooser: None,
            paused: Vec::new(),
            refused: Vec::new(),
            held: Vec::new(),
            waiting: Vec::new(),
            clipboard: None,
        };
        let origin = base.trim_end_matches('/');
        page.cdp.call(
            None,
            "Browser.grantPermissions",
            json!({ "permissions": ["clipboardReadWrite", "clipboardSanitizedWrite"], "origin": origin, "browserContextId": context }),
        )?;
        page.cdp.call(
            None,
            "Browser.setDownloadBehavior",
            json!({ "behavior": "allowAndName", "browserContextId": context, "downloadPath": downloads, "eventsEnabled": true }),
        )?;
        for method in ["Runtime.enable", "Page.enable", "DOM.enable", "Accessibility.enable"] {
            page.send(method, json!({}))?;
        }
        page.send("Page.setInterceptFileChooserDialog", json!({ "enabled": true }))?;
        page.send("Emulation.setFocusEmulationEnabled", json!({ "enabled": true }))?;
        page.send("Emulation.setLocaleOverride", json!({ "locale": setup.locale }))?;
        page.send("Emulation.setUserAgentOverride", json!({ "userAgent": "StatLab end-to-end tests", "acceptLanguage": setup.locale }))?;
        page.send(
            "Emulation.setDeviceMetricsOverride",
            json!({ "width": setup.width, "height": setup.height, "deviceScaleFactor": 1, "mobile": false }),
        )?;
        // Files are opened and saved as Firefox and Safari do it (an <input> and a download), since a
        // test can answer neither the File System Access pickers nor its permission prompts.
        page.send(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": "delete Window.prototype.showOpenFilePicker; delete Window.prototype.showSaveFilePicker; delete window.showOpenFilePicker; delete window.showSaveFilePicker;" }),
        )?;
        page.send("Page.addScriptToEvaluateOnNewDocument", json!({ "source": ENGINE_PROBE }))?;
        if !setup.storage.is_empty() {
            page.goto("/robots.txt")?;
            for (key, value) in &setup.storage {
                page.eval(&format!("localStorage.setItem({}, {})", json!(key), json!(value)))?;
            }
        }
        page.goto(setup.path)?;
        if setup.path == "/" {
            page.welcomed()?;
        }
        Ok(page)
    }

    /// The page as it looks now, as a PNG in the folder `STATLAB_E2E_SHOTS` names; nothing without one.
    pub fn shot(&mut self, name: &str) -> Result<()> {
        let Ok(folder) = std::env::var("STATLAB_E2E_SHOTS") else { return Ok(()) };
        let shot = self.send("Page.captureScreenshot", json!({ "format": "png" }))?;
        let png = statlab_report::writers::from_base64(shot["data"].as_str().unwrap_or_default())?;
        std::fs::write(std::path::Path::new(&folder).join(format!("{name}.png")), png).map_err(|error| error.to_string())
    }

    fn send(&mut self, method: &str, params: Value) -> Result<Value> {
        let session = self.session.clone();
        let result = self.cdp.call(Some(&session), method, params);
        self.take_events();
        while let Some((request, status)) = self.paused.pop() {
            self.cdp.call(
                Some(&session),
                "Fetch.fulfillRequest",
                json!({ "requestId": request, "responseCode": status, "responseHeaders": [], "body": "" }),
            )?;
            self.take_events();
        }
        result
    }

    /// Answer requests for URLs that contain `part` with an error status (404, say), as a server
    /// that has lost the file does.
    pub fn refuse(&mut self, part: &str, status: u32) -> Result<()> {
        self.refused.push((part.to_owned(), status));
        self.intercept()
    }

    /// Answer what `refuse` refused again.
    pub fn accept_again(&mut self) -> Result<()> {
        self.refused.clear();
        self.intercept()
    }

    /// Keep requests for URLs that contain `part` waiting until `let_through`, as a slow connection does.
    pub fn hold(&mut self, part: &str) -> Result<()> {
        self.held.push(part.to_owned());
        self.intercept()
    }

    /// Answer the requests `hold` kept waiting, and those to come.
    pub fn let_through(&mut self) -> Result<()> {
        self.held.clear();
        self.cdp.poll()?;
        self.take_events();
        for request in std::mem::take(&mut self.waiting) {
            self.send("Fetch.continueRequest", json!({ "requestId": request }))?;
        }
        self.intercept()
    }

    fn intercept(&mut self) -> Result<()> {
        let parts = self.refused.iter().map(|(part, _)| part).chain(&self.held);
        let patterns: Vec<Value> = parts.map(|part| json!({ "urlPattern": format!("*{part}*") })).collect();
        // Without a pattern `Fetch.enable` would take every request.
        if patterns.is_empty() {
            self.send("Fetch.disable", json!({}))?;
        } else {
            self.send("Fetch.enable", json!({ "patterns": patterns }))?;
        }
        Ok(())
    }

    /// The page as it looks now, as a PNG in base64.
    pub fn picture(&mut self) -> Result<String> {
        let shot = self.send("Page.captureScreenshot", json!({ "format": "png" }))?;
        Ok(shot["data"].as_str().unwrap_or_default().to_owned())
    }

    /// Look through the events read so far.
    fn take_events(&mut self) {
        while let Some(event) = self.cdp.events.pop_front() {
            let params = &event["params"];
            match event["method"].as_str().unwrap_or_default() {
                "Runtime.exceptionThrown" => {
                    let details = &params["exceptionDetails"];
                    let text = details["exception"]["description"].as_str().or(details["text"].as_str()).unwrap_or("error");
                    self.error(text.to_owned());
                }
                "Runtime.consoleAPICalled" if params["type"] == "error" => {
                    let text: Vec<String> = params["args"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|arg| {
                            arg["value"].as_str().map(str::to_owned).or(arg["description"].as_str().map(str::to_owned)).unwrap_or_default()
                        })
                        .collect();
                    self.error(text.join(" "));
                }
                // Every connection hears of every context's downloads: keep this page's own.
                "Browser.downloadWillBegin" if params["frameId"].as_str() == Some(self.target.as_str()) => {
                    let guid = params["guid"].as_str().unwrap_or_default().to_owned();
                    self.started.push((guid, params["suggestedFilename"].as_str().unwrap_or_default().to_owned()));
                }
                "Browser.downloadProgress" if params["state"] == "completed" => {
                    let guid = params["guid"].as_str().unwrap_or_default();
                    if let Some((_, name)) = self.started.iter().find(|(id, _)| id == guid) {
                        self.finished.push((name.clone(), self.downloads.join(guid)));
                    }
                }
                "Page.fileChooserOpened" => self.chooser = params["backendNodeId"].as_i64(),
                "Fetch.requestPaused" => {
                    let url = params["request"]["url"].as_str().unwrap_or_default();
                    if self.held.iter().any(|part| url.contains(part.as_str())) {
                        self.waiting.push(params["requestId"].as_str().unwrap_or_default().to_owned());
                        continue;
                    }
                    let status = self.refused.iter().find(|(part, _)| url.contains(part.as_str())).map_or(404, |(_, status)| *status);
                    self.paused.push((params["requestId"].as_str().unwrap_or_default().to_owned(), status));
                }
                _ => {}
            }
        }
    }

    fn error(&mut self, text: String) {
        if !self.expected_errors.iter().any(|expected| text.contains(expected.as_str())) {
            self.errors.push(text);
        }
    }

    /// Fails if the page reported an error.
    pub fn no_errors(&mut self) -> Result<()> {
        self.cdp.poll()?;
        self.take_events();
        if self.errors.is_empty() { Ok(()) } else { Err(format!("The page reported errors: {:?}", self.errors)) }
    }

    pub fn goto(&mut self, path: &str) -> Result<()> {
        let url = format!("{}{}", self.base.trim_end_matches('/'), path);
        self.send("Page.navigate", json!({ "url": url }))?;
        self.wait_for("the page to load", |page| Ok(page.eval("document.readyState")? == "complete"))
    }

    /// Reload, as a person does, and wait for the app.
    pub fn reload(&mut self) -> Result<()> {
        self.send("Page.reload", json!({}))?;
        std::thread::sleep(Duration::from_millis(100));
        self.wait_for("the page after reloading", |page| Ok(page.eval("document.readyState")? == "complete"))?;
        self.welcomed()
    }

    /// Past the welcome page, if it shows, with the whole app in the place of its first screen.
    pub fn welcomed(&mut self) -> Result<()> {
        self.eval("document.getElementById('welcome')?.close()")?;
        self.wait_for("the app", |page| Ok(page.eval(READY)? == true))
    }

    /// The value of a JavaScript expression (awaited if it is a promise).
    pub fn eval(&mut self, expression: &str) -> Result<Value> {
        let result = self.send("Runtime.evaluate", json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }))?;
        if let Some(details) = result.get("exceptionDetails") {
            return Err(format!("{expression}: {}", details["exception"]["description"].as_str().unwrap_or("threw")));
        }
        Ok(result["result"]["value"].clone())
    }

    fn object(&mut self, el: El) -> Result<String> {
        let node = self.send("DOM.resolveNode", json!({ "backendNodeId": el.0, "objectGroup": "e2e" }))?;
        node["object"]["objectId"].as_str().map(str::to_owned).ok_or_else(|| "the element left the page".to_owned())
    }

    /// Call `function` (JavaScript, with `this` the element) and give its value.
    pub fn call(&mut self, el: El, function: &str, args: &[Value]) -> Result<Value> {
        let object = self.object(el)?;
        let arguments: Vec<Value> = args.iter().map(|value| json!({ "value": value })).collect();
        let result = self.send(
            "Runtime.callFunctionOn",
            json!({ "functionDeclaration": function, "objectId": object, "arguments": arguments, "returnByValue": true, "awaitPromise": true }),
        )?;
        if let Some(details) = result.get("exceptionDetails") {
            return Err(format!("{function}: {}", details["exception"]["description"].as_str().unwrap_or("threw")));
        }
        Ok(result["result"]["value"].clone())
    }

    fn document(&mut self) -> Result<El> {
        let root = self.send("DOM.getDocument", json!({ "depth": 0 }))?;
        root["root"]["backendNodeId"].as_i64().map(El).ok_or_else(|| "no document".to_owned())
    }

    fn elements_of(&mut self, object: &str) -> Result<Vec<El>> {
        let properties = self.send("Runtime.getProperties", json!({ "objectId": object, "ownProperties": true }))?;
        let mut found = Vec::new();
        for property in properties["result"].as_array().into_iter().flatten() {
            if property["name"].as_str().is_some_and(|name| name.parse::<usize>().is_ok())
                && let Some(id) = property["value"]["objectId"].as_str()
            {
                let node = self.send("DOM.describeNode", json!({ "objectId": id }))?;
                if let Some(backend) = node["node"]["backendNodeId"].as_i64() {
                    found.push(El(backend));
                }
            }
        }
        Ok(found)
    }

    /// The elements matching a CSS selector, in `root` or the whole page.
    pub fn css(&mut self, root: Option<El>, selector: &str) -> Result<Vec<El>> {
        let root = match root {
            Some(root) => root,
            None => self.document()?,
        };
        let object = self.object(root)?;
        let list = self.send(
            "Runtime.callFunctionOn",
            json!({ "functionDeclaration": "function(s){return Array.from(this.querySelectorAll(s))}", "objectId": object, "arguments": [{ "value": selector }] }),
        )?;
        let Some(id) = list["result"]["objectId"].as_str() else { return Ok(Vec::new()) };
        let id = id.to_owned();
        self.elements_of(&id)
    }

    pub fn css_one(&mut self, root: Option<El>, selector: &str) -> Result<Option<El>> {
        Ok(self.css(root, selector)?.into_iter().next())
    }

    /// The elements with an ARIA role whose accessible name matches, as the browser's
    /// accessibility tree has them (hidden ones left out), in the page's order.
    pub fn all(&mut self, root: Option<El>, role: &str, name: Name) -> Result<Vec<El>> {
        Ok(self.all_named(root, role, name)?.into_iter().map(|(el, _)| el).collect())
    }

    /// As `all`, with each one's accessible name.
    pub fn all_named(&mut self, root: Option<El>, role: &str, name: Name) -> Result<Vec<(El, String)>> {
        let root = match root {
            Some(root) => root,
            None => self.document()?,
        };
        let nodes = self.send("Accessibility.queryAXTree", json!({ "backendNodeId": root.0, "role": chrome_role(role) }))?;
        let mut found = Vec::new();
        for node in nodes["nodes"].as_array().into_iter().flatten() {
            if node["ignored"].as_bool() == Some(true) {
                continue;
            }
            let label = node["name"]["value"].as_str().unwrap_or_default().to_owned();
            if let Some(backend) = node["backendDOMNodeId"].as_i64()
                && name.matches(&label)
            {
                found.push((El(backend), label));
            }
        }
        Ok(found)
    }

    /// The names of the elements with a role, in order.
    pub fn names(&mut self, root: Option<El>, role: &str) -> Result<Vec<String>> {
        Ok(self.all_named(root, role, Name::Any)?.into_iter().map(|(_, name)| name).collect())
    }

    pub fn query(&mut self, root: Option<El>, role: &str, name: Name) -> Result<Option<El>> {
        Ok(self.all(root, role, name)?.into_iter().next())
    }

    /// The one element with a role and name, waiting for it to appear.
    pub fn find(&mut self, root: Option<El>, role: &str, name: Name) -> Result<El> {
        let start = Instant::now();
        loop {
            let found = self.all(root, role, name)?;
            match found.len() {
                1 => return Ok(found[0]),
                0 if start.elapsed() < PATIENCE => std::thread::sleep(Duration::from_millis(25)),
                0 => return Err(format!("No {role} named {name:?} appeared.")),
                count => return Err(format!("{count} elements with role {role} named {name:?}.")),
            }
        }
    }

    /// Wait until `ready` holds.
    pub fn wait_for(&mut self, what: &str, mut ready: impl FnMut(&mut Page) -> Result<bool>) -> Result<()> {
        let start = Instant::now();
        loop {
            match ready(self) {
                Ok(true) => return Ok(()),
                result if start.elapsed() >= PATIENCE => {
                    return Err(format!("Waited for {what}{}", result.err().map(|error| format!(": {error}")).unwrap_or_default()));
                }
                _ => std::thread::sleep(Duration::from_millis(25)),
            }
        }
    }

    /// Wait up to `limit` for `ready` to hold, and say whether it did (no error when it did not).
    pub fn wait_until(&mut self, limit: Duration, mut ready: impl FnMut(&mut Page) -> Result<bool>) -> Result<bool> {
        let start = Instant::now();
        loop {
            if ready(self).unwrap_or(false) {
                return Ok(true);
            }
            if start.elapsed() >= limit {
                return Ok(false);
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// Wait until `value` gives `expected`, and fail with the last value given if it never does.
    pub fn wait_eq<T: PartialEq + std::fmt::Debug>(&mut self, expected: T, mut value: impl FnMut(&mut Page) -> Result<T>) -> Result<()> {
        let start = Instant::now();
        loop {
            let got = value(self);
            if let Ok(got) = &got
                && *got == expected
            {
                return Ok(());
            }
            if start.elapsed() >= PATIENCE {
                return Err(format!("Expected {expected:?}, got {got:?}"));
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    pub fn text(&mut self, el: El) -> Result<String> {
        Ok(self.call(el, "function(){return this.textContent}", &[])?.as_str().unwrap_or_default().to_owned())
    }

    pub fn texts(&mut self, els: &[El]) -> Result<Vec<String>> {
        els.iter().map(|el| self.text(*el)).collect()
    }

    pub fn attr(&mut self, el: El, name: &str) -> Result<Option<String>> {
        Ok(self.call(el, "function(n){return this.getAttribute(n)}", &[json!(name)])?.as_str().map(str::to_owned))
    }

    /// A property of the element, such as `value`, `checked`, `disabled` or `open`.
    pub fn prop(&mut self, el: El, name: &str) -> Result<Value> {
        self.call(el, "function(n){return this[n]}", &[json!(name)])
    }

    /// The element's tag name, in lower case.
    pub fn tag(&mut self, el: El) -> Result<String> {
        Ok(self.call(el, "function(){return this.tagName.toLowerCase()}", &[])?.as_str().unwrap_or_default().to_owned())
    }

    /// The heading of a level (1 to 6) with a name, waiting for it.
    pub fn heading(&mut self, root: Option<El>, level: u8, name: Name) -> Result<El> {
        let tag = format!("h{level}");
        let mut found = None;
        self.wait_for(&format!("a level-{level} heading named {name:?}"), |page| {
            for el in page.all(root, "heading", name)? {
                if page.tag(el)? == tag {
                    found = Some(el);
                    return Ok(true);
                }
            }
            Ok(false)
        })?;
        found.ok_or_else(|| "no heading".to_owned())
    }

    /// Whether the element has focus.
    pub fn focused(&mut self, el: El) -> Result<bool> {
        Ok(self.call(el, "function(){return document.activeElement === this}", &[])? == true)
    }

    fn center(&mut self, el: El) -> Result<(f64, f64)> {
        self.send("DOM.scrollIntoViewIfNeeded", json!({ "backendNodeId": el.0 }))?;
        let quads = self.send("DOM.getContentQuads", json!({ "backendNodeId": el.0 }))?;
        let quad = quads["quads"].get(0).and_then(Value::as_array).ok_or("the element has no box to click")?;
        let at = |index: usize| quad.get(index).and_then(Value::as_f64).unwrap_or_default();
        Ok(((at(0) + at(2) + at(4) + at(6)) / 4.0, (at(1) + at(3) + at(5) + at(7)) / 4.0))
    }

    fn mouse(&mut self, kind: &str, (x, y): (f64, f64), count: u32, modifiers: u32) -> Result<()> {
        let button = if kind == "mouseMoved" { "none" } else { "left" };
        let buttons = if kind == "mousePressed" { 1 } else { 0 };
        self.send(
            "Input.dispatchMouseEvent",
            json!({ "type": kind, "x": x, "y": y, "button": button, "buttons": buttons, "clickCount": count, "modifiers": modifiers }),
        )?;
        Ok(())
    }

    /// Click the middle of the element, as a person does with a mouse.
    pub fn click(&mut self, el: El) -> Result<()> {
        self.click_with(el, "")
    }

    /// Click with modifier keys held (`"Control"`, `"Shift"`, or both as `"Control+Shift"`).
    pub fn click_with(&mut self, el: El, keys: &str) -> Result<()> {
        let at = self.center(el)?;
        let modifiers = modifiers_of(keys);
        self.mouse("mouseMoved", at, 0, modifiers)?;
        self.mouse("mousePressed", at, 1, modifiers)?;
        self.mouse("mouseReleased", at, 1, modifiers)
    }

    /// Move the mouse onto the middle of the element, `(dx, dy)` from it, without pressing.
    pub fn hover_at(&mut self, el: El, (dx, dy): (f64, f64)) -> Result<()> {
        let (x, y) = self.center(el)?;
        self.mouse("mouseMoved", (x + dx, y + dy), 0, 0)
    }

    pub fn hover(&mut self, el: El) -> Result<()> {
        self.hover_at(el, (0.0, 0.0))
    }

    /// Move the mouse through the middles of the elements in turn, all found first, so that nothing
    /// the page does between the moves (a submenu opening on a slow machine) can stop the next one.
    pub fn sweep(&mut self, els: &[El]) -> Result<()> {
        let points = els.iter().map(|&el| self.center(el)).collect::<Result<Vec<_>>>()?;
        for at in points {
            self.mouse("mouseMoved", at, 0, 0)?;
        }
        Ok(())
    }

    pub fn double_click(&mut self, el: El) -> Result<()> {
        let at = self.center(el)?;
        self.mouse("mouseMoved", at, 0, 0)?;
        self.mouse("mousePressed", at, 1, 0)?;
        self.mouse("mouseReleased", at, 1, 0)?;
        self.mouse("mousePressed", at, 2, 0)?;
        self.mouse("mouseReleased", at, 2, 0)
    }

    /// Press on one element and let go on another.
    pub fn drag(&mut self, from: El, to: El) -> Result<()> {
        let start = self.center(from)?;
        self.mouse("mouseMoved", start, 0, 0)?;
        self.mouse("mousePressed", start, 1, 0)?;
        let end = self.center(to)?;
        self.send("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": end.0, "y": end.1, "button": "left", "buttons": 1 }))?;
        self.mouse("mouseReleased", end, 1, 0)
    }

    /// Press on one element and carry it over another, still holding it.
    pub fn drag_over(&mut self, from: El, to: El) -> Result<()> {
        let start = self.center(from)?;
        self.mouse("mouseMoved", start, 0, 0)?;
        self.mouse("mousePressed", start, 1, 0)?;
        let end = self.center(to)?;
        self.send("Input.dispatchMouseEvent", json!({ "type": "mouseMoved", "x": end.0, "y": end.1, "button": "left", "buttons": 1 }))?;
        Ok(())
    }

    /// Let go of the mouse over an element.
    pub fn let_go(&mut self, over: El) -> Result<()> {
        let end = self.center(over)?;
        self.mouse("mouseReleased", end, 1, 0)
    }

    /// Click a place on the page, with modifier keys held.
    pub fn click_at(&mut self, at: (f64, f64), keys: &str) -> Result<()> {
        self.drag_at(at, at, keys)
    }

    /// Press at one place on the page and let go at another, halfway in between on the way.
    pub fn drag_at(&mut self, from: (f64, f64), to: (f64, f64), keys: &str) -> Result<()> {
        let modifiers = modifiers_of(keys);
        self.mouse("mouseMoved", from, 0, modifiers)?;
        self.mouse("mousePressed", from, 1, modifiers)?;
        if from != to {
            for at in [((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0), to] {
                let moved = json!({ "type": "mouseMoved", "x": at.0, "y": at.1, "button": "left", "buttons": 1, "modifiers": modifiers });
                self.send("Input.dispatchMouseEvent", moved)?;
            }
        }
        self.mouse("mouseReleased", to, 1, modifiers)
    }

    /// The middle of an element on the page, scrolled into view.
    pub fn center_of(&mut self, el: El) -> Result<(f64, f64)> {
        self.center(el)
    }

    /// Give the page a touch screen: its pointer is a finger from here on.
    pub fn touch(&mut self) -> Result<()> {
        self.send("Emulation.setTouchEmulationEnabled", json!({ "enabled": true, "maxTouchPoints": 1 }))?;
        Ok(())
    }

    /// Tap a place on the page with a finger.
    pub fn tap_at(&mut self, (x, y): (f64, f64)) -> Result<()> {
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchStart", "touchPoints": [{ "x": x, "y": y }] }))?;
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchEnd", "touchPoints": [] }))?;
        Ok(())
    }

    /// Put a finger on one element, slide it to another and lift it.
    pub fn touch_drag(&mut self, from: El, to: El) -> Result<()> {
        let start = self.center(from)?;
        let end = self.center(to)?;
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchStart", "touchPoints": [{ "x": start.0, "y": start.1 }] }))?;
        for step in 1..=4 {
            let part = f64::from(step) / 4.0;
            let at = (start.0 + (end.0 - start.0) * part, start.1 + (end.1 - start.1) * part);
            self.send("Input.dispatchTouchEvent", json!({ "type": "touchMove", "touchPoints": [{ "x": at.0, "y": at.1 }] }))?;
        }
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchEnd", "touchPoints": [] }))?;
        Ok(())
    }

    /// Slide a finger up the page by so many pixels (down, if negative) from a place on it.
    pub fn swipe_up(&mut self, (x, y): (f64, f64), by: f64) -> Result<()> {
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchStart", "touchPoints": [{ "x": x, "y": y }] }))?;
        for step in 1..=10 {
            let at = y - by * f64::from(step) / 10.0;
            self.send("Input.dispatchTouchEvent", json!({ "type": "touchMove", "touchPoints": [{ "x": x, "y": at }] }))?;
        }
        // At rest before it lifts, or the page would glide on and the next tap would only stop it.
        std::thread::sleep(Duration::from_millis(150));
        let rest = json!({ "type": "touchMove", "touchPoints": [{ "x": x, "y": y - by - 1.0 }] });
        self.send("Input.dispatchTouchEvent", rest)?;
        self.send("Input.dispatchTouchEvent", json!({ "type": "touchEnd", "touchPoints": [] }))?;
        // What the finger moved is drawn a little later: a scroll shows by now if there is one.
        std::thread::sleep(Duration::from_millis(250));
        Ok(())
    }

    /// Click the menu bar's items in turn (`["Stat", "Basic Statistics", "Descriptive statistics"]`),
    /// each found by the start of its name.
    pub fn menu(&mut self, path: &[&str]) -> Result<()> {
        for (index, name) in path.iter().enumerate() {
            let item = self.find(None, "menuitem", Name::Starts(name))?;
            if index + 1 == path.len() {
                self.click(item)?;
                break;
            }
            self.open_submenu(item)?;
        }
        Ok(())
    }

    /// Open a menu item's submenu. One the pointer opens (it rests on it while the menu bar draws) closes
    /// again on a click, whether the pointer opened it before the click or just between the check and the
    /// click (both seen on CI's slower machines), so click until the submenu stays open.
    pub fn open_submenu(&mut self, item: El) -> Result<()> {
        for _ in 0..4 {
            if self.attr(item, "aria-expanded")?.as_deref() == Some("true") {
                break;
            }
            self.click(item)?;
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(1) && self.attr(item, "aria-expanded")?.as_deref() != Some("true") {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        Ok(())
    }

    /// Type text into whatever has focus, a key at a time.
    pub fn type_text(&mut self, text: &str) -> Result<()> {
        for character in text.chars() {
            if character == '\n' {
                self.press("Enter")?;
                continue;
            }
            let text = character.to_string();
            let (code, key_code) = code_of(&text);
            for kind in ["keyDown", "keyUp"] {
                let mut event = json!({ "type": kind, "key": text, "code": code, "windowsVirtualKeyCode": key_code });
                if kind == "keyDown" {
                    event["text"] = json!(text);
                    event["unmodifiedText"] = event["text"].clone();
                }
                self.send("Input.dispatchKeyEvent", event)?;
            }
        }
        Ok(())
    }

    /// Insert text at once, as an input method or a paste does (no key events).
    pub fn insert_text(&mut self, text: &str) -> Result<()> {
        self.send("Input.insertText", json!({ "text": text }))?;
        Ok(())
    }

    /// Clear a text field and type into it.
    pub fn fill(&mut self, el: El, text: &str) -> Result<()> {
        self.click(el)?;
        self.call(el, "function(){this.select ? this.select() : null}", &[])?;
        self.press("Delete")?;
        self.type_text(text)
    }

    /// Press a key, with modifiers before it: `"Enter"`, `"Control+z"`, `"Shift+Tab"`.
    pub fn press(&mut self, keys: &str) -> Result<()> {
        let (held, key) = match keys.rsplit_once('+') {
            Some((held, key)) if !key.is_empty() => (held, key),
            _ => ("", keys),
        };
        let modifiers = modifiers_of(held);
        let (code, key_code) = code_of(key);
        let text = match key {
            "Enter" => Some("\r".to_owned()),
            _ if key.chars().count() == 1 && modifiers & !8 == 0 => Some(key.to_owned()),
            _ => None,
        };
        let mut down = json!({ "type": if text.is_some() { "keyDown" } else { "rawKeyDown" }, "key": key, "code": code,
            "windowsVirtualKeyCode": key_code, "modifiers": modifiers });
        if let Some(text) = &text {
            down["text"] = json!(text);
            down["unmodifiedText"] = json!(text);
        }
        // Chromium runs editing shortcuts only when they are named.
        if modifiers & 2 != 0 && matches!(key, "c" | "x" | "v" | "C" | "X" | "V") {
            self.hold_clipboard();
        }
        if modifiers & 2 != 0 {
            let command = match key.to_lowercase().as_str() {
                "a" => Some("selectAll"),
                "c" => Some("copy"),
                "x" => Some("cut"),
                "v" => Some("paste"),
                _ => None,
            };
            if let Some(command) = command {
                down["commands"] = json!([command]);
            }
        }
        self.send("Input.dispatchKeyEvent", down)?;
        self.send(
            "Input.dispatchKeyEvent",
            json!({ "type": "keyUp", "key": key, "code": code, "windowsVirtualKeyCode": key_code, "modifiers": modifiers }),
        )?;
        Ok(())
    }

    /// Choose an option of a drop-down list by its value, as picking it from the list does.
    pub fn select(&mut self, el: El, value: &str) -> Result<()> {
        self.click(el)?;
        let found = self.call(
            el,
            "function(v){if(![...this.options].some((o)=>o.value===v))return false;this.value=v;\
             this.dispatchEvent(new Event('input',{bubbles:true}));this.dispatchEvent(new Event('change',{bubbles:true}));return true}",
            &[json!(value)],
        )?;
        // Close the list the click opened.
        self.press("Escape")?;
        if found == true { Ok(()) } else { Err(format!("No option {value:?}")) }
    }

    /// Select (or, with `on` false, deselect) options of a list box by their text, keeping the
    /// others as they are, as Ctrl+click does.
    pub fn pick_options(&mut self, el: El, labels: &[&str], on: bool) -> Result<()> {
        for label in labels {
            let found = self.call(
                el,
                "function(t,on){const o=[...this.options].find((o)=>o.textContent===t);if(!o)return false;o.selected=on;\
                 this.dispatchEvent(new Event('input',{bubbles:true}));this.dispatchEvent(new Event('change',{bubbles:true}));return true}",
                &[json!(label), json!(on)],
            )?;
            if found != true {
                return Err(format!("No option {label:?}"));
            }
        }
        Ok(())
    }

    /// The text of a list's selected options.
    pub fn selected(&mut self, el: El) -> Result<Vec<String>> {
        let value = self.call(el, "function(){return [...this.selectedOptions].map((o)=>o.textContent)}", &[])?;
        Ok(value.as_array().into_iter().flatten().filter_map(|text| text.as_str().map(str::to_owned)).collect())
    }

    /// Take the browser's clipboard for the rest of the test.
    pub fn hold_clipboard(&mut self) {
        if self.clipboard.is_none() {
            self.clipboard = Some(CLIPBOARD.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        }
    }

    /// The system clipboard's text.
    pub fn clipboard(&mut self) -> Result<String> {
        self.hold_clipboard();
        Ok(self.eval("navigator.clipboard.readText()")?.as_str().unwrap_or_default().to_owned())
    }

    pub fn set_clipboard(&mut self, text: &str) -> Result<()> {
        self.hold_clipboard();
        self.eval(&format!("navigator.clipboard.writeText({})", json!(text)))?;
        Ok(())
    }

    /// How many downloads have begun in this page.
    pub fn download_count(&mut self) -> usize {
        let _ = self.cdp.poll();
        self.take_events();
        self.started.len()
    }

    /// Wait for the next download to finish: the name the page gave it and its bytes.
    pub fn download(&mut self) -> Result<(String, Vec<u8>)> {
        let start = Instant::now();
        loop {
            self.cdp.poll()?;
            self.take_events();
            if !self.finished.is_empty() {
                let (name, path) = self.finished.remove(0);
                let bytes = std::fs::read(&path).map_err(|error| format!("{name}: {error}"))?;
                return Ok((name, bytes));
            }
            if start.elapsed() > PATIENCE {
                return Err("No download finished.".to_owned());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// Answer the file chooser the page opened with these files.
    pub fn choose_files(&mut self, files: &[PathBuf]) -> Result<()> {
        self.wait_for("a file chooser", |page| {
            page.cdp.poll()?;
            page.take_events();
            Ok(page.chooser.is_some())
        })?;
        let backend = self.chooser.take();
        let files: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
        self.send("DOM.setFileInputFiles", json!({ "files": files, "backendNodeId": backend }))?;
        Ok(())
    }

    /// Write a file for the page to open, in this page's own folder.
    pub fn file(&self, name: &str, bytes: &[u8]) -> Result<PathBuf> {
        let folder = self.downloads.join("files");
        std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let path = folder.join(name);
        std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
        Ok(path)
    }

    /// Wait for the page's own timers and frames to run, for checks that something did not happen.
    pub fn settle(&mut self) -> Result<()> {
        self.eval("new Promise((done) => requestAnimationFrame(() => setTimeout(done, 50)))")?;
        Ok(())
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = self.cdp.call(None, "Target.disposeBrowserContext", json!({ "browserContextId": self.context }));
        let _ = std::fs::remove_dir_all(&self.downloads);
    }
}

/// The accessibility tree's name for an ARIA role, where it differs.
fn chrome_role(role: &str) -> &str {
    match role {
        "img" => "image",
        other => other,
    }
}

fn modifiers_of(keys: &str) -> u32 {
    keys.split('+').filter(|key| !key.is_empty()).fold(0, |bits, key| {
        bits | match key {
            "Alt" => 1,
            "Control" => 2,
            "Meta" => 4,
            "Shift" => 8,
            _ => 0,
        }
    })
}

/// A key's `code` and Windows key code.
fn code_of(key: &str) -> (String, u32) {
    let named = |code: &str, number: u32| (code.to_owned(), number);
    match key {
        "Enter" | "\n" => named("Enter", 13),
        "Tab" => named("Tab", 9),
        "Escape" => named("Escape", 27),
        "Backspace" => named("Backspace", 8),
        "Delete" => named("Delete", 46),
        "ArrowLeft" => named("ArrowLeft", 37),
        "ArrowUp" => named("ArrowUp", 38),
        "ArrowRight" => named("ArrowRight", 39),
        "ArrowDown" => named("ArrowDown", 40),
        "Home" => named("Home", 36),
        "End" => named("End", 35),
        "PageUp" => named("PageUp", 33),
        "PageDown" => named("PageDown", 34),
        "F2" => named("F2", 113),
        " " => named("Space", 32),
        "." => named("Period", 190),
        "," => named("Comma", 188),
        "-" => named("Minus", 189),
        "=" => named("Equal", 187),
        "/" => named("Slash", 191),
        _ => {
            let mut characters = key.chars();
            match (characters.next(), characters.next()) {
                (Some(c), None) if c.is_ascii_alphabetic() => (format!("Key{}", c.to_ascii_uppercase()), c.to_ascii_uppercase() as u32),
                (Some(c), None) if c.is_ascii_digit() => (format!("Digit{c}"), c as u32),
                _ => (String::new(), 0),
            }
        }
    }
}
