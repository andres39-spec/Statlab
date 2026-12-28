//! v1's `src/node/mcp.test.ts`: the server as a client sees it, one JSON-RPC line at a time. The
//! npx package is driven the same way by `cargo xtask cli-smoke`.

mod common;

use common::{CSV, DESCRIPTIVE, FakeIo};
use serde_json::{Value, json};
use statlab_cli::CLI_VERSION;
use statlab_cli::mcp::{MCP_VERSIONS, Server};
use statlab_data::files::project::parse_project;
use statlab_report::i18n::Lang;

/// Send each message to a server, and read what it sends back.
fn exchange(io: &mut FakeIo, messages: &[Value]) -> Vec<Value> {
    let server = Server::new(Lang::En, None, None);
    for message in messages {
        server.receive(io, &message.to_string());
    }
    io.stdout.drain(..).map(|line| serde_json::from_str(&line).unwrap()).collect()
}

/// A tools/call's result: its text, and whether it is an error.
fn call(io: &mut FakeIo, name: &str, arguments: Value) -> (String, bool) {
    let answers =
        exchange(io, &[json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": name, "arguments": arguments } })]);
    let result = &answers.last().unwrap()["result"];
    let text = result["content"].as_array().unwrap().iter().map(|part| part["text"].as_str().unwrap()).collect::<Vec<_>>().join("\n");
    (text, result["isError"] == json!(true))
}

#[test]
fn introduces_itself_and_its_tools_to_an_mcp_client() {
    let mut io = FakeIo::new(&[]);
    let answers = exchange(
        &mut io,
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": { "name": "x", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        ],
    );
    let init = &answers[0]["result"];
    assert_eq!(init["serverInfo"]["name"], "statlab");
    assert_eq!(init["serverInfo"]["version"], CLI_VERSION);
    assert_eq!(init["capabilities"], json!({ "tools": { "listChanged": false } }));
    assert!(init["instructions"].as_str().unwrap().contains("get_guide"));
    let tools = answers[1]["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools.iter().map(|tool| tool["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["get_guide", "describe_data", "check_recipe", "run_recipe"]);
    let run = &tools[3];
    assert_eq!(run["inputSchema"]["required"], json!(["outputs"]));
    let description = run["description"].as_str().unwrap();
    assert!(description.contains("Relative paths are from /work"));
    assert!(!description.contains("download") && !description.contains("MB"), "{description}");
    assert_eq!(run["annotations"]["readOnlyHint"], false);
    assert_eq!(run["annotations"]["destructiveHint"], true);
}

#[test]
fn agrees_on_the_protocol_version_the_client_asks_for_or_offers_its_newest() {
    let mut io = FakeIo::new(&[]);
    let answers = exchange(
        &mut io,
        &[
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "2099-01-01" } }),
        ],
    );
    let versions: Vec<&Value> = answers.iter().map(|answer| &answer["result"]["protocolVersion"]).collect();
    assert_eq!(versions, [&json!("2025-06-18"), &json!(MCP_VERSIONS[0])]);
}

#[test]
fn answers_what_it_does_not_know_with_json_rpc_errors_and_ignores_notifications() {
    let mut io = FakeIo::new(&[]);
    let server = Server::new(Lang::En, None, None);
    server.receive(&mut io, "{ not json");
    for message in [
        json!({ "jsonrpc": "2.0", "id": 3, "method": "resources/list" }),
        json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "plot", "arguments": {} } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 5, "method": "ping" }),
        json!({ "jsonrpc": "2.0", "id": 6, "result": {} }),
        json!([1, 2]),
    ] {
        server.receive(&mut io, &message.to_string());
    }
    let answers: Vec<Value> = io.stdout.iter().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(
        answers,
        [
            json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "Parse error" } }),
            json!({ "jsonrpc": "2.0", "id": 3, "error": { "code": -32601, "message": "Method not found: resources/list" } }),
            json!({ "jsonrpc": "2.0", "id": 4, "error": { "code": -32602, "message": "Unknown tool: plot" } }),
            json!({ "jsonrpc": "2.0", "id": 5, "result": {} }),
            json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "Invalid request" } }),
        ]
    );
}

#[test]
fn gives_the_guide_with_a_data_files_columns_when_asked() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let (guide, error) = call(&mut io, "get_guide", json!({ "data_file": "lot.csv" }));
    assert!(!error);
    assert!(guide.contains("statlab-recipe"));
    assert!(guide.contains("`Diameter`: numeric; 5 values, 0 missing"));
    let (es, _) = call(&mut io, "get_guide", json!({ "lang": "es" }));
    assert!(es.starts_with("# StatLab para asistentes de IA"), "{}", &es[..80]);
}

#[test]
fn describes_a_data_file_by_its_columns_and_statistics_without_its_values() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let (text, error) = call(&mut io, "describe_data", json!({ "data_file": "lot.csv" }));
    assert!(!error);
    assert_eq!(
        text,
        [
            "lot.csv: 5 rows",
            "- `Diameter`: numeric; 5 values, 0 missing; mean 25.005, standard deviation 0.0120416, minimum 24.99, maximum 25.021",
            "- `Shift`: text; 5 values, 0 missing; 2 distinct values",
        ]
        .join("\n")
    );
    let (missing, error) = call(&mut io, "describe_data", json!({ "data_file": "nope.csv" }));
    assert!(error);
    assert!(missing.starts_with("StatLab couldn’t read “nope.csv”"), "{missing}");
}

#[test]
fn checks_a_recipe_given_as_an_object_or_as_text_against_a_data_file_or_the_data_it_brings() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let descriptive: Value = serde_json::from_str(DESCRIPTIVE).unwrap();
    let (ready, error) = call(&mut io, "check_recipe", json!({ "recipe": { "steps": [descriptive] }, "data_file": "lot.csv" }));
    assert!(!error);
    assert!(ready.contains("  ✓ 1. Descriptive statistics: Diameter"));

    let own = json!({ "name": "Lathe 3", "data": { "columns": [{ "name": "Width", "type": "numeric", "values": [1, 2, 3] }] }, "steps": [{ "note": "A note." }, descriptive] });
    let (problems, error) = call(&mut io, "check_recipe", json!({ "recipe": own.to_string() }));
    assert!(!error);
    assert!(problems.contains("The worksheet has no column named “Diameter”."), "{problems}");

    let (neither, error) = call(&mut io, "check_recipe", json!({ "data_file": "lot.csv" }));
    assert!(error);
    assert!(neither.contains("\"recipe_file\""));
    let (wrong, _) = call(&mut io, "check_recipe", json!({ "recipe": 5 }));
    assert_eq!(wrong, "“recipe” must be an object or text.");
}

#[test]
fn runs_a_recipe_writes_the_files_and_returns_the_reports_text_without_the_data() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let descriptive: Value = serde_json::from_str(DESCRIPTIVE).unwrap();
    let recipe =
        json!({ "name": "Lot 12", "description": "Diameters of lot 12.", "steps": [{ "note": "The numbers first." }, descriptive] });
    let request = json!({
        "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": "run_recipe", "arguments": { "recipe": recipe, "data_file": "lot.csv", "outputs": ["out/lot.statlab", "lot.md"] }, "_meta": { "progressToken": 42 } },
    });
    let answers = exchange(&mut io, &[request]);
    let (progress, result) = answers.split_at(answers.len() - 1);
    let result = &result[0]["result"];
    assert_eq!(result.get("isError"), None);
    let text = result["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("  ✓ Descriptive statistics"));
    assert!(text.contains("Wrote out/lot.statlab"));
    assert!(text.contains("What the report says (graphs by their titles):"));
    assert!(text.contains("# Lot 12"));
    assert!(text.contains("The numbers first."));
    assert!(!text.contains("25.012"), "the data stays on this computer");
    // Each line the command says comes as progress first, numbered.
    assert!(progress.iter().enumerate().all(|(index, message)| message["method"] == "notifications/progress"
        && message["params"]["progressToken"] == 42
        && message["params"]["progress"] == json!(index + 1)));
    assert!(progress.iter().any(|message| message["params"]["message"] == "Wrote lot.md"));

    let project = parse_project(&io.text("out/lot.statlab")).unwrap();
    assert_eq!(statlab_data::json::stringify(&project.content.info), r#"{"title":"Lot 12","description":"Diameters of lot 12."}"#);

    let (_, error) = call(&mut io, "run_recipe", json!({ "recipe": recipe, "data_file": "lot.csv" }));
    assert!(error, "a run needs outputs");
}

#[test]
fn runs_a_recipe_that_prepares_the_data_first() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let sort: Value = json!({ "command": "data.sort", "settings": { "by": [{ "column": "Diameter", "descending": false }] } });
    let descriptive: Value = serde_json::from_str(DESCRIPTIVE).unwrap();
    let recipe = json!({ "format": "statlab-recipe", "version": 3, "name": "Lot 12", "steps": [sort, descriptive] });
    let (ready, error) = call(&mut io, "check_recipe", json!({ "recipe": recipe, "data_file": "lot.csv" }));
    assert!(!error);
    assert!(ready.contains("  ✓ 1. Sort: Diameter"), "{ready}");
    let (ran, error) = call(&mut io, "run_recipe", json!({ "recipe": recipe, "data_file": "lot.csv", "outputs": ["lot.statlab"] }));
    assert!(!error, "{ran}");
    let values = &parse_project(&io.text("lot.statlab")).unwrap().content.worksheet.columns;
    let column = values.iter().find(|column| column.name == "Diameter").unwrap();
    let numbers: Vec<f64> = column
        .values
        .iter()
        .flatten()
        .filter_map(|value| if let statlab_data::worksheet::Value::Number(x) = value { Some(*x) } else { None })
        .collect();
    assert!(numbers.len() > 2 && numbers.is_sorted(), "{numbers:?}");
}

#[test]
fn serves_the_lines_on_standard_input_answering_on_standard_output_and_talking_on_standard_error() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    io.input.extend([
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-11-25" } }).to_string(),
        "  ".to_owned(),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "describe_data", "arguments": { "data_file": "lot.csv" } } }).to_string(),
    ]);
    assert_eq!(io.run(&["mcp"]), 0);
    let ids: Vec<Value> = io.stdout.iter().map(|line| serde_json::from_str::<Value>(line).unwrap()["id"].clone()).collect();
    assert_eq!(ids, [json!(1), json!(2)]);
    assert_eq!(
        io.stderr,
        ["StatLab’s MCP server is running: an AI app talks to it on this terminal’s input and output. Stop it with Ctrl+C."]
    );
}

#[test]
fn answers_an_internal_error_as_the_tools_error_and_keeps_serving() {
    // v1 caught a tool's exception and answered with its message; a panic does the same here.
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    let (text, is_error) = call(&mut io, "describe_data", json!({ "data_file": "panic.csv" }));
    assert!(is_error);
    assert!(text.contains("an internal error while reading /work/panic.csv"), "{text}");
    let (text, is_error) = call(&mut io, "describe_data", json!({ "data_file": "lot.csv" }));
    assert!(!is_error, "{text}");
    assert!(text.contains("Diameter"), "{text}");
}
