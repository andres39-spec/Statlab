//! `statlab mcp` (v1's `src/node/mcp.ts`): StatLab's tools for an AI app on the same computer
//! (Claude Code, Claude Desktop, Codex and other MCP clients), over the Model Context Protocol on
//! standard input and output. The app reads the guide, looks at a data file, and checks and runs
//! recipes, which write the report and a project file on this computer. The data file is read here:
//! the app sees its column names and summary statistics and the report's text, never the values
//! themselves, unless it reads the file with tools of its own.
//!
//! Messages are JSON-RPC 2.0, one to a line. Only what an MCP server with tools needs is here:
//! initialize, ping, tools/list and tools/call; notifications are taken and ignored. Every tool runs
//! the command line's own code (`run_file_command`), so it answers what `statlab check` and `statlab
//! run` would. Where v1 answered calls as they finished, each started while the last ran (Python
//! took seconds to start), this answers each in turn, as it arrives: the analyses take milliseconds.

use statlab_data::js;
use statlab_data::json::{self, Js};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{Worksheet, empty_worksheet, row_count};
use statlab_report::examples::ai_file::{AiFileOptions, Via, ai_file, worksheet_lines};
use statlab_report::i18n::{Lang, Localized, translate};

use crate::args::{FileCommand, FileCommandKind, FileOptions, lang_of};
use crate::cli::{CommandHooks, read_data_for, run_file_command};
use crate::data::DataOptions;
use crate::words;
use crate::{BUILD, CLI_VERSION, Io, NaturalOrder, learn_summary};

/// The protocol versions this server speaks, newest first.
pub const MCP_VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The longest report text a tool returns, in UTF-16 units; the files hold the rest.
/// Below Claude Code's 50,000 characters for one tool's answer (M4 review: 60,000 went past it).
const MAX_REPORT: usize = 45_000;

const INSTRUCTIONS: &str = "StatLab SPC is a free statistics app for quality work (control charts, capability, graphs, Pareto charts and more; https://statlab.cc). These tools run its analyses on this computer.
Call get_guide first and follow it: it says how to interview the person, which analyses fit which questions, and the recipe format. Then check the recipe with check_recipe and run it with run_recipe, which writes the report and a .statlab project file that the person opens in StatLab (File › Open project…) to see, change and add to every result. Every number comes from StatLab: quote only numbers a run_recipe result shows.";

/// The tools, as tools/list gives them, with `@WHERE@` for where relative paths start.
const TOOLS: &str = r#"[
  {
    "name": "get_guide",
    "title": "Read StatLab’s guide",
    "description": "Read this first. How to help the person: the questions to ask, which StatLab analysis answers which question, the recipe format (data, notes and analysis steps) and every analysis with its settings, defaults and rules. With data_file, it lists that file’s columns too.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "data_file": { "type": "string", "description": "A data file on this computer: .csv, .tsv, .txt, .xlsx, or a .statlab project (its worksheet). @WHERE@" },
        "sheet": { "type": "string", "description": "The Excel sheet to read (by default, the first)." },
        "header": { "type": "boolean", "description": "Whether the first row holds column names (detected when not given)." },
        "statistics": { "type": "boolean", "description": "Add each column’s summary statistics." },
        "lang": { "type": "string", "enum": ["en", "es"], "description": "The language of the answer and of the report: en (English) or es (Spanish). By default, the server’s." }
      },
      "additionalProperties": false
    },
    "annotations": { "readOnlyHint": true, "openWorldHint": false }
  },
  {
    "name": "describe_data",
    "title": "Describe a data file",
    "description": "Read a data file on this computer and list its columns as StatLab reads them: name, type (numeric, text or date), how many values and how many missing, and summary statistics. The values stay on this computer: use the file as data_file in check_recipe and run_recipe rather than copying them into a recipe.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "data_file": { "type": "string", "description": "A data file on this computer: .csv, .tsv, .txt, .xlsx, or a .statlab project (its worksheet). @WHERE@" },
        "sheet": { "type": "string", "description": "The Excel sheet to read (by default, the first)." },
        "header": { "type": "boolean", "description": "Whether the first row holds column names (detected when not given)." },
        "lang": { "type": "string", "enum": ["en", "es"], "description": "The language of the answer and of the report: en (English) or es (Spanish). By default, the server’s." }
      },
      "required": ["data_file"],
      "additionalProperties": false
    },
    "annotations": { "readOnlyHint": true, "openWorldHint": false }
  },
  {
    "name": "check_recipe",
    "title": "Check a recipe",
    "description": "Check every step of a recipe against its data (data_file, or the data the recipe brings) without running anything, as StatLab’s File › Run recipe does: missing columns, wrong or unknown settings, settings that do not go together, planned analyses. Fix what it names and check again before run_recipe.",
    "inputSchema": {
      "type": "object",
      "properties": {
        "recipe": { "type": ["object", "string"], "description": "The recipe, as the guide describes it: the JSON object, or its text. With \"data\" in it, it brings its own data and takes no data_file." },
        "recipe_file": { "type": "string", "description": "Or the path of a recipe file (.json). @WHERE@" },
        "data_file": { "type": "string", "description": "A data file on this computer: .csv, .tsv, .txt, .xlsx, or a .statlab project (its worksheet). @WHERE@" },
        "sheet": { "type": "string", "description": "The Excel sheet to read (by default, the first)." },
        "header": { "type": "boolean", "description": "Whether the first row holds column names (detected when not given)." },
        "lang": { "type": "string", "enum": ["en", "es"], "description": "The language of the answer and of the report: en (English) or es (Spanish). By default, the server’s." }
      },
      "additionalProperties": false
    },
    "annotations": { "readOnlyHint": true, "openWorldHint": false }
  },
  {
    "name": "run_recipe",
    "title": "Run a recipe and write the report",
    "description": "Run every step of a recipe with StatLab on this computer and write the files named in outputs, replacing files of those names: .statlab for the project (the person opens it in StatLab with File › Open to see every result and change it), .pdf, .html or .md for the report, .zip for the report with its parts, .ipynb for the Python code that reproduces each result. Nothing runs unless every step is ready. Returns what ran and the report’s text, with graphs by their titles. @WHERE@",
    "inputSchema": {
      "type": "object",
      "properties": {
        "recipe": { "type": ["object", "string"], "description": "The recipe, as the guide describes it: the JSON object, or its text. With \"data\" in it, it brings its own data and takes no data_file." },
        "recipe_file": { "type": "string", "description": "Or the path of a recipe file (.json). @WHERE@" },
        "data_file": { "type": "string", "description": "A data file on this computer: .csv, .tsv, .txt, .xlsx, or a .statlab project (its worksheet). @WHERE@" },
        "sheet": { "type": "string", "description": "The Excel sheet to read (by default, the first)." },
        "header": { "type": "boolean", "description": "Whether the first row holds column names (detected when not given)." },
        "outputs": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "The files to write, such as [\"shafts.statlab\", \"shafts.pdf\"]." },
        "title": { "type": "string", "description": "The report’s title (by default, the recipe’s name)." },
        "lang": { "type": "string", "enum": ["en", "es"], "description": "The language of the answer and of the report: en (English) or es (Spanish). By default, the server’s." }
      },
      "required": ["outputs"],
      "additionalProperties": false
    },
    "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false }
  }
]"#;

/// The tools, as tools/list gives them. Paths are relative to the folder the server started in.
pub fn tools(cwd: &str) -> Js {
    let mut quoted = String::new();
    json::write_string(&mut quoted, &format!("Relative paths are from {cwd}; use absolute paths when unsure."));
    let text = TOOLS.replace("@WHERE@", &quoted[1..quoted.len() - 1]);
    json::parse(&text).expect("the tools are JSON")
}

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn object(entries: Vec<(&str, Js)>) -> Js {
    Js::Object(entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

fn text_content(text: String, is_error: bool) -> Js {
    let mut entries = vec![("content", Js::Array(vec![object(vec![("type", s("text")), ("text", Js::String(text))])]))];
    if is_error {
        entries.push(("isError", Js::Bool(true)));
    }
    object(entries)
}

/// What the server was started with: the language, and the --locale and --paper every call takes.
pub struct Server {
    lang: Lang,
    locale: Option<String>,
    paper: Option<crate::args::Paper>,
}

/// A call's surroundings: the server's, but what the command says comes back in the answer, and
/// as progress if the client asked for it.
struct CallIo<'a> {
    io: &'a mut dyn Io,
    lines: Vec<String>,
    token: Option<Js>,
    count: u32,
}

impl CallIo<'_> {
    fn hear(&mut self, line: &str) {
        self.lines.push(line.to_owned());
        if let Some(token) = &self.token {
            self.count += 1;
            let params =
                object(vec![("progressToken", token.clone()), ("progress", Js::Number(f64::from(self.count))), ("message", s(line))]);
            self.io.out(&json::stringify(&object(vec![
                ("jsonrpc", s("2.0")),
                ("method", s("notifications/progress")),
                ("params", params),
            ])));
        }
    }
}

impl Io for CallIo<'_> {
    fn cwd(&self) -> String {
        self.io.cwd()
    }
    fn locale(&self) -> String {
        self.io.locale()
    }
    fn now(&self) -> f64 {
        self.io.now()
    }
    fn time_zone_offset(&self, time: f64) -> f64 {
        self.io.time_zone_offset(time)
    }
    fn resolve(&self, file: &str) -> String {
        self.io.resolve(file)
    }
    fn read_file(&mut self, path: &str) -> Result<Vec<u8>, String> {
        self.io.read_file(path)
    }
    fn write_file(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        self.io.write_file(path, data)
    }
    fn out(&mut self, line: &str) {
        self.hear(line);
    }
    fn err(&mut self, line: &str) {
        self.hear(line);
    }
    fn read_line(&mut self) -> Option<String> {
        None
    }
    fn regional_for(&self, locale: &str) -> Regional {
        self.io.regional_for(locale)
    }
    fn valid_locale(&self, tag: &str) -> bool {
        self.io.valid_locale(tag)
    }
    fn natural_order(&self) -> NaturalOrder {
        self.io.natural_order()
    }
    fn new_entry_id(&mut self) -> String {
        self.io.new_entry_id()
    }
}

/// Whether an argument is what a tool takes.
type Check<'a> = dyn Fn(Option<&Js>) -> bool + 'a;

/// tools/call for a tool this server does not have.
struct UnknownTool(String);

impl Server {
    pub fn new(lang: Lang, locale: Option<String>, paper: Option<crate::args::Paper>) -> Self {
        Server { lang, locale, paper }
    }

    fn call(&self, io: &mut dyn Io, name: &str, args: &Js, token: Option<Js>) -> Result<Js, UnknownTool> {
        let arg = |key: &str| args.get(key);
        let lang = json::text(arg("lang")).and_then(lang_of).unwrap_or(self.lang);
        let t = |text: &Localized, vars: &[(&str, &str)]| translate(text, lang, vars);
        let problem = |text: String| Ok(text_content(text, true));
        let is_text = |value: Option<&Js>| json::text(value).is_some_and(|text| !text.is_empty());
        let checks: [(&str, &Check, &str); 9] = [
            ("data_file", &is_text, "a path"),
            ("sheet", &is_text, "text"),
            ("header", &json::is_bool, "true or false"),
            ("statistics", &json::is_bool, "true or false"),
            ("recipe_file", &is_text, "a path"),
            ("recipe", &|value| json::is_object(value) || is_text(value), "an object or text"),
            ("title", &is_text, "text"),
            (
                "outputs",
                &|value| json::array(value).is_some_and(|items| !items.is_empty() && items.iter().all(|item| is_text(Some(item)))),
                "a list of paths",
            ),
            ("lang", &|value| json::text(value).and_then(lang_of).is_some(), "\"en\" or \"es\""),
        ];
        for (key, ok, expected) in checks {
            if arg(key).is_some() && !ok(arg(key)) {
                return problem(t(&words::mcpArgument, &[("name", key), ("expected", expected)]));
            }
        }

        let mut call_io = CallIo { io, lines: Vec::new(), token, count: 0 };
        let outputs: Vec<String> =
            json::array(arg("outputs")).unwrap_or_default().iter().filter_map(|item| json::text(Some(item)).map(str::to_owned)).collect();
        let options = FileOptions {
            out: outputs,
            title: json::text(arg("title")).map(str::to_owned),
            sheet: json::text(arg("sheet")).map(str::to_owned),
            header: match arg("header") {
                Some(Js::Bool(header)) => Some(*header),
                _ => None,
            },
            lang: Some(lang),
            locale: self.locale.clone(),
            paper: self.paper,
            statistics: matches!(arg("statistics"), Some(Js::Bool(true))),
            quiet: false,
        };
        let data = json::text(arg("data_file")).map(str::to_owned);
        let read = |io: &mut dyn Io, file: &str| {
            let regional = io.regional_for(&options.locale.clone().unwrap_or_else(|| io.locale()));
            let reading = DataOptions { regional, sheet: options.sheet.as_deref(), header: options.header };
            read_data_for(io, file, &reading, lang)
        };

        match name {
            "get_guide" => {
                let (worksheet, note) = match &data {
                    Some(file) => match read(&mut call_io, file) {
                        Ok(read) => read,
                        Err(error) => return problem(error),
                    },
                    None => (empty_worksheet(), None),
                };
                Ok(match guide(&worksheet, lang, options.statistics, call_io.now()) {
                    Ok(text) => text_content(
                        match note {
                            Some(note) => format!("{note}\n\n{text}"),
                            None => text,
                        },
                        false,
                    ),
                    Err(error) => text_content(error, true),
                })
            }
            "describe_data" => {
                let Some(file) = &data else { return problem(t(&words::mcpArgument, &[("name", "data_file"), ("expected", "a path")])) };
                let (worksheet, note): (Worksheet, _) = match read(&mut call_io, file) {
                    Ok(read) => read,
                    Err(error) => return problem(error),
                };
                let mut lines = vec![t(&words::mcpFile, &[("file", file), ("rows", &row_count(&worksheet).to_string())])];
                lines.extend(note);
                lines.extend(worksheet_lines(&worksheet, lang, true));
                Ok(text_content(lines.join("\n"), false))
            }
            "check_recipe" | "run_recipe" => {
                let recipe_text = match arg("recipe") {
                    Some(recipe @ Js::Object(_)) => Some(json::stringify(recipe)),
                    Some(Js::String(text)) => Some(text.clone()),
                    _ => None,
                };
                let recipe_file = json::text(arg("recipe_file")).map(str::to_owned);
                if recipe_text.is_none() == recipe_file.is_none() {
                    return problem(t(&words::mcpNeedRecipe, &[]));
                }
                let command = if name == "check_recipe" { FileCommandKind::Check } else { FileCommandKind::Run };
                if command == FileCommandKind::Run && options.out.is_empty() {
                    return problem(t(&words::mcpArgument, &[("name", "outputs"), ("expected", "a list of paths")]));
                }
                let file_command = FileCommand { command, recipe: recipe_file.unwrap_or_else(|| "recipe".to_owned()), data, options };
                let mut hooks = CommandHooks { recipe_text, want_report_text: true, report_text: None };
                let status = run_file_command(&file_command, &mut call_io, lang, &mut hooks);
                let mut text = call_io.lines.join("\n");
                if let Some(full) = hooks.report_text {
                    let shown = shown_report(full, &t(&words::mcpCut, &[]));
                    text = format!("{text}\n\n{}\n\n{shown}", t(&words::mcpReport, &[]));
                }
                // A check that finds problems did its work; a run that did not finish did not.
                let is_error = if command == FileCommandKind::Check { status == 2 } else { status != 0 };
                Ok(text_content(text, is_error))
            }
            _ => Err(UnknownTool(name.to_owned())),
        }
    }

    /// Take one line from the client, writing its answer, if it needs one, with `io.out`.
    pub fn receive(&self, io: &mut dyn Io, line: &str) {
        let message = match json::parse(line) {
            Ok(message) => message,
            Err(_) => return fail(io, Js::Null, -32700, "Parse error"),
        };
        self.handle(io, &message);
    }

    fn handle(&self, io: &mut dyn Io, message: &Js) {
        let is_record = matches!(message, Js::Object(_));
        let method = json::text(message.get("method"));
        if !is_record || !json::is(message.get("jsonrpc"), "2.0") || method.is_none() {
            // An answer to a request this server never makes.
            if is_record && message.get("id").is_some() && (message.get("result").is_some() || message.get("error").is_some()) {
                return;
            }
            return fail(io, message.get("id").cloned().unwrap_or(Js::Null), -32600, "Invalid request");
        }
        // A notification.
        let Some(id) = message.get("id").cloned() else { return };
        let method = method.unwrap_or_default();
        let empty = Js::Object(Vec::new());
        let params = match message.get("params") {
            Some(params @ Js::Object(_)) => params,
            _ => &empty,
        };
        match method {
            "initialize" => {
                let asked = json::text(params.get("protocolVersion")).unwrap_or_default();
                let version = if MCP_VERSIONS.contains(&asked) { asked } else { MCP_VERSIONS[0] };
                let server_info = object(vec![
                    ("name", s("statlab")),
                    ("title", s("StatLab")),
                    ("version", s(CLI_VERSION)),
                    ("websiteUrl", s("https://statlab.cc")),
                ]);
                let capabilities = object(vec![("tools", object(vec![("listChanged", Js::Bool(false))]))]);
                let result = object(vec![
                    ("protocolVersion", s(version)),
                    ("capabilities", capabilities),
                    ("serverInfo", server_info),
                    ("instructions", s(INSTRUCTIONS)),
                ]);
                reply(io, id, result);
            }
            "ping" => reply(io, id, Js::Object(Vec::new())),
            "tools/list" => {
                let tools = tools(&io.cwd());
                reply(io, id, object(vec![("tools", tools)]));
            }
            "tools/call" => {
                let name = json::text(params.get("name")).unwrap_or_default();
                let args = match params.get("arguments") {
                    Some(args @ Js::Object(_)) => args,
                    _ => &empty,
                };
                let token = match json::get(params.get("_meta").filter(|meta| matches!(meta, Js::Object(_))), "progressToken") {
                    Some(token @ (Js::String(_) | Js::Number(_))) => Some(token.clone()),
                    _ => None,
                };
                // A tool that stops on an internal error answers with it, and the server goes on, as
                // v1's caught exceptions did (natively: WebAssembly can't catch a panic).
                let called = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.call(io, name, args, token)));
                match called {
                    Ok(Ok(result)) => reply(io, id, result),
                    Ok(Err(UnknownTool(tool))) => fail(io, id, -32602, &format!("Unknown tool: {tool}")),
                    Err(panic) => reply(io, id, text_content(panic_message(panic.as_ref()), true)),
                }
            }
            other => fail(io, id, -32601, &format!("Method not found: {other}")),
        }
    }
}

/// The report as a tool returns it: whole up to `MAX_REPORT` UTF-16 units, else cut there, with a
/// note that the files hold the rest.
fn shown_report(full: String, cut_note: &str) -> String {
    if js::length(&full) > MAX_REPORT { format!("{}\n\n{cut_note}", js::slice(&full, 0.0, Some(MAX_REPORT as f64))) } else { full }
}

/// What a panic said, as an exception's message.
pub fn panic_message(panic: &(dyn std::any::Any + Send)) -> String {
    panic
        .downcast_ref::<&str>()
        .map(|text| (*text).to_owned())
        .or_else(|| panic.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "StatLab stopped on an internal error.".to_owned())
}

fn send(io: &mut dyn Io, message: Js) {
    io.out(&json::stringify(&message));
}

fn reply(io: &mut dyn Io, id: Js, result: Js) {
    send(io, object(vec![("jsonrpc", s("2.0")), ("id", id), ("result", result)]));
}

fn fail(io: &mut dyn Io, id: Js, code: i32, message: &str) {
    let error = object(vec![("code", Js::Number(f64::from(code))), ("message", s(message))]);
    send(io, object(vec![("jsonrpc", s("2.0")), ("id", id), ("error", error)]));
}

/// get_guide's text: the file for AI assistants, as the MCP server's.
fn guide(worksheet: &Worksheet, lang: Lang, statistics: bool, now: f64) -> Result<String, String> {
    let date = js::to_iso_string(now).unwrap_or_default();
    let summaries = |tool: &str, lang: Lang| learn_summary(tool, lang);
    ai_file(&AiFileOptions {
        worksheet,
        lang,
        statistics,
        build: BUILD,
        date: date.get(..10).unwrap_or_default(),
        via: Via::Mcp,
        summaries: &summaries,
    })
}

/// `statlab mcp`: serve until the client closes standard input.
pub fn serve_mcp(options: &FileOptions, io: &mut dyn Io, lang: Lang) -> i32 {
    io.err(&translate(&words::mcpStarted, lang, &[]));
    // stdout carries the protocol alone: what the commands say goes to the client in each answer.
    let server = Server::new(lang, options.locale.clone(), options.paper);
    while let Some(line) = io.read_line() {
        if !js::trim(&line).is_empty() {
            server.receive(io, &line);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::{MAX_REPORT, shown_report};

    #[test]
    fn cuts_a_long_report_at_45000_utf16_units() {
        let whole = "a".repeat(MAX_REPORT);
        assert_eq!(shown_report(whole.clone(), "(cut)"), whole);
        // 22,500 emoji are 45,000 UTF-16 units, as JavaScript counts them.
        let emoji = "😀".repeat(MAX_REPORT / 2);
        assert_eq!(shown_report(emoji.clone(), "(cut)"), emoji);
        let long = format!("{whole}bcd");
        assert_eq!(shown_report(long, "(cut)"), format!("{whole}\n\n(cut)"));
    }
}
