//! The storyboard report (P4) from the command line and `statlab mcp`: a project with a workspace
//! is told phase by phase, keeps its workspace, and a project without one reads as before.

mod common;

use common::{CSV, DESCRIPTIVE, FakeIo, IMR, recipe};
use serde_json::{Value, json};
use statlab_cli::mcp::Server;
use statlab_data::files::project::{parse_project, project_to_json};
use statlab_data::json::{Js, from_serde, stringify};
use statlab_data::workspace::read_workspace;
use statlab_report::i18n::Lang;

/// A project of lot 12 with its descriptive statistics, made by the command line; and that entry's id.
fn lot_project() -> (FakeIo, String) {
    let mut io = FakeIo::new(&[("first.json", &recipe(DESCRIPTIVE, "Lot 12")), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["run", "first.json", "lot.csv", "-o", "lot.statlab", "-q"]), 0);
    let project = parse_project(&io.text("lot.statlab")).unwrap();
    let Js::Array(entries) = &project.content.output else { panic!("no output") };
    let id = entries
        .iter()
        .find(|entry| matches!(entry.get("analysis"), Some(Js::String(analysis)) if analysis == "stat.basic.descriptive"))
        .and_then(|entry| if let Some(Js::String(id)) = entry.get("id") { Some(id.clone()) } else { None })
        .unwrap();
    (io, id)
}

/// The project with a DMAIC workspace: Define passed with a charter, the descriptive statistics
/// attached to Measure.
fn with_workspace(io: &mut FakeIo, entry: &str) {
    let mut project = parse_project(&io.text("lot.statlab")).unwrap();
    let saved = json!({
        "roadmap": "dmaic", "current": "measure",
        "phases": [{ "id": "define", "status": "passed", "checks": [true, true, true, true, true], "notes": "", "signedBy": "Luis", "signedAt": "2026-12-01" }],
        "tools": [{ "id": "t1", "kind": "charter", "phase": "define", "title": "Lot 12 diameters",
                    "data": { "metric": "Diameter Cpk", "baseline": 0.8, "goal": 1.33 } }],
        "links": [{ "entry": entry, "phase": "measure" }],
    });
    project.content.workspace = read_workspace(Some(&from_serde(&saved)));
    let text = project_to_json(&project.content, common::NOW, "", statlab_cli::BUILD).unwrap();
    io.files.insert("/work/lot.statlab".into(), text.into_bytes());
}

fn at(text: &str, line: &str) -> usize {
    text.find(line).unwrap_or_else(|| panic!("no “{line}” in:\n{text}"))
}

#[test]
fn run_writes_the_storyboard_of_a_project_with_a_workspace_and_keeps_the_workspace() {
    let (mut io, entry) = lot_project();
    with_workspace(&mut io, &entry);
    io.files.insert("/work/more.json".into(), recipe(IMR, "Lot 12 chart").into_bytes());
    let outputs = ["report.md", "report.html", "report.pdf", "report.zip", "more.statlab"];
    let mut argv = vec!["run", "more.json", "lot.statlab", "-q"];
    for file in outputs {
        argv.extend(["-o", file]);
    }
    assert_eq!(io.run(&argv), 0, "{:?}", io.stderr);
    let md = io.text("report.md");
    let places: Vec<usize> = [
        "# Lot 12",
        "## Roadmap: DMAIC",
        "## 1\\. Define",
        "### Lot 12 diameters",
        "## 2\\. Measure",
        "### Descriptive statistics",
        "## 3\\. Analyze",
        "## Outside the phases",
        "### I-MR chart",
    ]
    .iter()
    .map(|line| at(&md, line))
    .collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{places:?}");
    assert!(md.contains("*Passed · signed off by Luis · December 1, 2026*"));
    // The charter's computed change: 1.33 − 0.8 = 0.53, and 100 · 0.53 / 0.8 = 66.25 % of the baseline.
    assert!(md.contains("| Change to reach the goal | 0.53 |"));
    assert!(md.contains("| Change, % of the baseline | 66.25 |"));
    assert!(io.text("report.html").contains("<h2>Roadmap: DMAIC</h2>"));
    assert!(io.text("report.pdf").starts_with("%PDF-"));
    assert_eq!(&io.files["/work/report.zip"][..2], b"PK");
    // The project the run wrote keeps its workspace, now version 3.
    let more = parse_project(&io.text("more.statlab")).unwrap();
    assert_eq!(stringify(&more.content.workspace), stringify(&parse_project(&io.text("lot.statlab")).unwrap().content.workspace));
    assert!(io.text("more.statlab").contains("\"version\": 3") || io.text("more.statlab").contains("\"version\":3"));
}

#[test]
fn a_project_whose_report_settings_untick_the_storyboard_gets_the_plain_report() {
    let (mut io, entry) = lot_project();
    with_workspace(&mut io, &entry);
    let mut project = parse_project(&io.text("lot.statlab")).unwrap();
    project.content.report = from_serde(&json!({ "toggled": ["storyboard"], "paper": "auto" }));
    io.files
        .insert("/work/lot.statlab".into(), project_to_json(&project.content, common::NOW, "", statlab_cli::BUILD).unwrap().into_bytes());
    io.files.insert("/work/more.json".into(), recipe(IMR, "Lot 12 chart").into_bytes());
    assert_eq!(io.run(&["run", "more.json", "lot.statlab", "-q", "-o", "report.md"]), 0);
    let md = io.text("report.md");
    assert!(!md.contains("Roadmap"));
    assert!(at(&md, "## Descriptive statistics") < at(&md, "## I-MR chart"));
}

#[test]
fn a_project_without_a_workspace_writes_the_plain_report() {
    let (mut io, _) = lot_project();
    io.files.insert("/work/more.json".into(), recipe(IMR, "Lot 12 chart").into_bytes());
    assert_eq!(io.run(&["run", "more.json", "lot.statlab", "-q", "-o", "report.md", "-o", "again.statlab"]), 0);
    let md = io.text("report.md");
    assert!(!md.contains("Roadmap") && !md.contains("Outside the phases"));
    assert!(at(&md, "## Descriptive statistics") < at(&md, "## I-MR chart"));
    assert!(matches!(parse_project(&io.text("again.statlab")).unwrap().content.workspace, Js::Null));
}

#[test]
fn statlab_mcp_returns_the_storyboards_text() {
    let (mut io, entry) = lot_project();
    with_workspace(&mut io, &entry);
    let server = Server::new(Lang::En, None, None);
    let request = json!({
        "jsonrpc": "2.0", "id": 7, "method": "tools/call",
        "params": { "name": "run_recipe", "arguments": { "recipe": serde_json::from_str::<Value>(&recipe(IMR, "Chart")).unwrap(), "data_file": "lot.statlab", "outputs": ["chart.md"] } },
    });
    server.receive(&mut io, &request.to_string());
    let answer: Value = serde_json::from_str(io.stdout.last().unwrap()).unwrap();
    let text = answer["result"]["content"][0]["text"].as_str().unwrap();
    assert!(at(text, "## 2\\. Measure") < at(text, "### Descriptive statistics"), "{text}");
    assert!(text.contains("## Outside the phases"));
}
