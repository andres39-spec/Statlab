//! The storyboard report (P4): a project with a workspace told phase by phase, in every report
//! format; and a project without one, which writes the same report as before.

use serde_json::json;
use statlab_data::json::{Js, from_serde, to_serde};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::workspace::read_workspace;
use statlab_report::examples::build::{StepRun, build_example};
use statlab_report::examples::menus::command_title;
use statlab_report::examples::{examples, examples_date};
use statlab_report::i18n::Lang;
use statlab_report::views::results::AnalysisResult;
use statlab_report::views::{ResultView, result_view};
use statlab_report::writers::bundle::{BundleOptions, report_bundle};
use statlab_report::writers::document::{
    AnalysisEntry, LearnLink, OutputEntry, ProjectInfo, ReportInput, ReportSettings, build_report, report_items,
};
use statlab_report::writers::html::{Paper, report_html};
use statlab_report::writers::markdown::{MarkdownImages, report_markdown};
use statlab_report::writers::pdf::report_pdf;

/// 3 December 2026, 12:00 UTC.
const NOW: f64 = 1_796_299_200_000.0;

/// A descriptive statistics result, as the engine gives it for two filling heads.
fn descriptive_result() -> serde_json::Value {
    let stats = |mean: f64| json!({ "N": 25, "N*": 0, "Mean": mean, "SE Mean": 0.31, "StDev": 1.55, "Minimum": 498.8, "Q1": 501.6, "Median": 502.6, "Q3": 503.7, "Maximum": 506.1 });
    json!({ "kind": "descriptive", "rows": [
        { "name": "Head 1", "decimals": 1, "stats": stats(502.8) },
        { "name": "Head 2", "decimals": 1, "stats": stats(501.9) },
    ] })
}

/// The fill weights example, its descriptive statistics with a result and every other step done
/// without one, so the report holds a real analysis among the example's own notes.
fn fill_weights(lang: Lang) -> (ProjectInfo, Vec<OutputEntry>, statlab_data::worksheet::Worksheet, Regional) {
    let example = examples().into_iter().find(|example| example.id == "fill-weights").unwrap();
    let mut run = |step: StepRun| -> Result<Js, String> {
        let title = command_title(step.id);
        let mut status = json!({ "state": "done" });
        if step.id == "stat.basic.descriptive" {
            status["result"] = descriptive_result();
        }
        Ok(from_serde(&json!({
            "id": "random", "createdAt": statlab_data::js::to_iso_string(step.now).unwrap(), "author": step.author,
            "kind": "analysis", "analysis": step.id, "title": { "en": title.en, "es": title.es },
            "code": "import numpy as np\n", "status": status,
        })))
    };
    let built = build_example(&example, lang, &mut run, examples_date()).unwrap();
    let entries: Vec<OutputEntry> = serde_json::from_value(to_serde(&built.content.output)).unwrap();
    let info: ProjectInfo = serde_json::from_value(to_serde(&built.content.info)).unwrap();
    (info, entries, built.report.worksheet, built.report.regional)
}

fn view_of(regional: Regional, lang: Lang) -> impl Fn(&AnalysisEntry) -> ResultView {
    move |entry| match entry.status.get("result").map(AnalysisResult::from_value) {
        Some(Ok(result)) => result_view(&result, regional, lang),
        _ => ResultView { plain: vec![], details: vec![], tables: vec![], graphs: vec![], explain: vec![], glossary: vec![] },
    }
}

fn learn(tool: &str, _: Lang) -> Option<LearnLink> {
    (tool == "stat.basic.descriptive")
        .then(|| LearnLink { path: "/learn/descriptive-statistics/".into(), title: "Descriptive statistics".into() })
}

fn defaults() -> ReportSettings {
    ReportSettings { toggled: vec![], paper: "auto".into() }
}

/// The fill weights project's report input, with a workspace or none, handed to `f`.
fn with_input<T>(lang: Lang, workspace: Option<&Js>, f: impl FnOnce(&ReportInput) -> T) -> T {
    with_regional(lang, None, workspace, f)
}

/// The same, in the region given (else the example's own).
fn with_regional<T>(lang: Lang, regional: Option<Regional>, workspace: Option<&Js>, f: impl FnOnce(&ReportInput) -> T) -> T {
    let (info, entries, worksheet, own) = fill_weights(lang);
    let regional = regional.unwrap_or(own);
    let view = view_of(regional, lang);
    f(&ReportInput {
        info,
        entries: &entries,
        worksheet,
        author: "Ana".into(),
        file_name: Some("fill-weights.statlab".into()),
        regional,
        lang,
        now: NOW,
        time_zone_offset: 0.0,
        learn_link: Some(&learn),
        view_of: &view,
        workspace,
    })
}

/// The entry ids of the fill weights project: its descriptive statistics and its first note.
fn ids(lang: Lang) -> (String, String) {
    let (_, entries, ..) = fill_weights(lang);
    let analysis = entries.iter().find_map(|entry| match entry {
        OutputEntry::Analysis(analysis) if analysis.analysis == "stat.basic.descriptive" => Some(analysis.id.clone()),
        _ => None,
    });
    let note = entries.iter().find_map(|entry| match entry {
        OutputEntry::Note(note) => Some(note.id.clone()),
        _ => None,
    });
    (analysis.unwrap(), note.unwrap())
}

/// A DMAIC workspace: Define passed with its checklist half ticked and signed off, a charter and a
/// SIPOC in it, the note attached to Define and the descriptive statistics to Measure, the current
/// phase.
fn workspace(lang: Lang) -> Js {
    let (analysis, note) = ids(lang);
    let saved = json!({
        "roadmap": "dmaic",
        "current": "measure",
        "phases": [
            { "id": "define", "status": "passed", "checks": [true, true, false, true, false],
              "notes": "The sponsor approved the charter on the line.\n\nThe guard metric is the giveaway in grams.",
              "signedBy": "Marta Ruiz", "signedAt": "2026-12-20" },
            { "id": "measure", "status": "open", "checks": [], "notes": "", "signedBy": "", "signedAt": "" },
        ],
        "tools": [
            { "id": "t1", "kind": "charter", "phase": "define", "title": "Line 3 fill charter", "updatedAt": "2026-12-21T09:30:00.000Z",
              "data": {
                "problem": "Jars from Head 1 vary more than the label allows.\nGiveaway costs 2 g a jar.",
                "metric": "Fill weight standard deviation", "unit": "g", "baseline": 1.55, "goal": 1.0,
                "sponsor": "Luis Ortega", "start": "2026-12-01",
                "team": [ { "name": "Ana", "role": "Leader", "area": "Quality" }, { "name": "Iker", "role": "Operator", "area": "Line 3" } ],
              } },
            { "id": "t2", "kind": "sipoc", "phase": "define", "title": "",
              "data": {
                "process": "Filling",
                "rows": [
                  { "supplier": "Roaster", "input": "Ground coffee", "step": "Dose", "output": "Filled jar", "customer": "Capper" },
                  { "supplier": "", "input": "", "step": "", "output": "", "customer": "" },
                  { "supplier": "Glassworks", "input": "Jars", "step": "Weigh", "output": "Checked jar", "customer": "Packing" },
                ],
              } },
            { "id": "t3", "kind": "no-such-tool", "phase": "define", "title": "Gone", "data": {} },
        ],
        "links": [ { "entry": analysis, "phase": "measure" }, { "entry": note, "phase": "define" } ],
    });
    let workspace = read_workspace(Some(&from_serde(&saved)));
    assert!(matches!(workspace, Js::Object(_)));
    workspace
}

/// The fill weights report as Markdown and HTML.
fn plain_outputs(lang: Lang, workspace: Option<&Js>, settings: &ReportSettings) -> (String, String) {
    with_input(lang, workspace, |input| {
        let doc = build_report(input, settings);
        (report_markdown(&doc, MarkdownImages::Inline), report_html(&doc, Paper::A4, None))
    })
}

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/storyboard");

fn golden(name: &str) -> String {
    std::fs::read_to_string(format!("{GOLDEN}/{name}")).unwrap()
}

#[test]
fn a_project_without_a_workspace_writes_the_report_it_wrote_before() {
    // The files were written by the report before the storyboard existed. When the examples
    // change, `STATLAB_WRITE_GOLDEN=1` rewrites them from the plain report (no workspace).
    if std::env::var_os("STATLAB_WRITE_GOLDEN").is_some() {
        let (md, html) = plain_outputs(Lang::En, None, &defaults());
        std::fs::write(format!("{GOLDEN}/fill-weights.en.md"), md).unwrap();
        std::fs::write(format!("{GOLDEN}/fill-weights.en.html"), html).unwrap();
        std::fs::write(format!("{GOLDEN}/fill-weights.es.md"), plain_outputs(Lang::Es, None, &defaults()).0).unwrap();
    }
    let (md, html) = plain_outputs(Lang::En, None, &defaults());
    assert!(md == golden("fill-weights.en.md"), "the Markdown report changed");
    assert!(html == golden("fill-weights.en.html"), "the HTML report changed");
    let (md, _) = plain_outputs(Lang::Es, None, &defaults());
    assert!(md == golden("fill-weights.es.md"), "the Spanish Markdown report changed");
}

#[test]
fn the_storyboard_unticked_writes_the_plain_report_byte_for_byte() {
    let workspace = workspace(Lang::En);
    let plain = ReportSettings { toggled: vec!["storyboard".into()], paper: "auto".into() };
    let (md, html) = plain_outputs(Lang::En, Some(&workspace), &plain);
    assert!(md == golden("fill-weights.en.md"));
    assert!(html == golden("fill-weights.en.html"));
    let pdf = |workspace: Option<&Js>, settings: &ReportSettings| {
        with_input(Lang::En, workspace, |input| report_pdf(&build_report(input, settings), Paper::A4, NOW).unwrap())
    };
    assert!(pdf(Some(&workspace), &plain) == pdf(None, &defaults()));
    assert!(pdf(Some(&workspace), &defaults()) != pdf(None, &defaults()));
}

#[test]
fn the_storyboard_is_a_report_item_only_with_a_workspace() {
    let workspace = workspace(Lang::En);
    let items = with_input(Lang::En, Some(&workspace), report_items);
    assert_eq!(items[0].key, "storyboard");
    assert!(items[0].default_on);
    assert_eq!(items[0].label, "Storyboard: the project phase by phase, with its tools");
    assert_eq!(items[1].key, "cover");
    let items = with_input(Lang::Es, None, report_items);
    assert!(items.iter().all(|item| item.key != "storyboard"));
    // A workspace on a roadmap StatLab does not know is no storyboard.
    let unknown = from_serde(&json!({ "roadmap": "nowhere", "phases": [] }));
    let items = with_input(Lang::En, Some(&unknown), report_items);
    assert!(items.iter().all(|item| item.key != "storyboard"));
}

/// Where each line starts in a text, panicking when one is missing.
fn at(text: &str, line: &str) -> usize {
    text.find(line).unwrap_or_else(|| panic!("no “{line}” in:\n{text}"))
}

#[test]
fn the_storyboard_tells_the_project_phase_by_phase_in_markdown() {
    let workspace = workspace(Lang::En);
    let (md, _) = plain_outputs(Lang::En, Some(&workspace), &defaults());
    // The cover, the roadmap, the phases in order, what is attached to none, and the data last.
    let order = [
        "# Fill weights on a two-head filler",
        "## Roadmap: DMAIC",
        "## 1\\. Define",
        "## 2\\. Measure",
        "## 3\\. Analyze",
        "## 4\\. Improve",
        "## 5\\. Control",
        "## Outside the phases",
        "## Data",
        "*Made with StatLab",
    ];
    let places: Vec<usize> = order.iter().map(|line| at(&md, line)).collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{places:?}");
    // The roadmap's phases at a glance: Define passed with two tools and no analysis, Measure the
    // current phase with one analysis.
    assert!(md.contains("| Phase | Status | Tools | Analyses |"));
    assert!(md.contains("| 1\\. Define | Passed | 2 | 0 |"));
    assert!(md.contains("| 2\\. Measure | Open, the current phase | 0 | 1 |"));
    assert!(md.contains("| 3\\. Analyze | Open | 0 | 0 |"));

    let define = &md[places[2]..places[3]];
    assert!(define.contains("*Passed · signed off by Marta Ruiz · December 20, 2026*"), "{define}");
    assert!(define.contains("Tollgate: An approved charter with a baseline metric and a goal"));
    assert!(define.contains("| Tollgate checklist | Done |"));
    assert!(define.contains("| The problem is stated in numbers, without causes or solutions | Yes |"));
    assert!(define.contains("| The scope says what is in and what is out | No |"));
    assert!(
        define.contains("### Phase notes\n\nThe sponsor approved the charter on the line.\n\nThe guard metric is the giveaway in grams.")
    );
    // The charter: its title, kind and date, purpose, and only the fields filled in.
    assert!(define.contains("### Line 3 fill charter\n\n*Project charter · last edited December 21, 2026*\n\nStates the problem"));
    assert!(define.contains(
        "#### The case\n\n##### Problem statement\n\nJars from Head 1 vary more than the label allows.  \nGiveaway costs 2 g a jar."
    ));
    assert!(!define.contains("Business case"), "an empty field is left out");
    assert!(!define.contains("Scope and dates\n\n#####"));
    assert!(define.contains("| Primary metric | Fill weight standard deviation |"));
    assert!(define.contains("| Baseline | 1.55 |"));
    // Computed: the goal less the baseline, 1.0 − 1.55 = −0.55 g; and that as a share of the
    // baseline, 100 · (−0.55 / 1.55) = −35.4838… %, to 6 significant digits −35.4839.
    assert!(define.contains("| Change to reach the goal | -0.55 |"));
    assert!(define.contains("| Change, % of the baseline | -35.4839 |"));
    // The team table has two rows, so two members.
    assert!(define.contains("| Team members | 2 |"));
    assert!(
        define.contains(
            "#### Team\n\n| Name | Role | Area |\n| :--- | :--- | :--- |\n| Ana | Leader | Quality |\n| Iker | Operator | Line 3 |"
        )
    );
    // The SIPOC, untitled, under its kind's name; its empty row left out.
    assert!(define.contains("### SIPOC\n\nMaps the process"));
    assert!(
        define.contains("| Roaster | Ground coffee | Dose | Filled jar | Capper |\n| Glassworks | Jars | Weigh | Checked jar | Packing |")
    );
    assert!(!define.contains("Gone"), "a tool of a kind StatLab does not know is left out");
    // The note attached to Define, as the plain report writes a note.
    assert!(define.contains("### Note\n\n*by StatLab"));

    let measure = &md[places[3]..places[4]];
    assert!(measure.contains("*Open, the current phase*"));
    assert!(measure.contains("Tollgate: An accepted measurement system and the baseline capability"));
    // The attached analysis, as the plain report writes it, one level down.
    assert!(measure.contains("### Descriptive statistics\n\n*by StatLab"));
    assert!(measure.contains("| Head 1 |"));
    assert!(measure.contains("Learn more: [Descriptive statistics]"));
    let analyze = &md[places[4]..places[5]];
    assert!(analyze.contains("Nothing is recorded in this phase yet."));
    // Every other analysis, attached to no phase, after the phases.
    let outside = &md[places[7]..places[8]];
    assert!(outside.contains("These analyses and notes are not attached to any phase."));
    assert!(outside.contains("### Boxplot"));
    assert!(!outside.contains("### Descriptive statistics"));
}

#[test]
fn the_storyboard_speaks_spanish_with_a_decimal_comma() {
    let workspace = workspace(Lang::Es);
    let comma = Regional { decimal: Decimal::Comma, date_order: DateOrder::Dmy };
    let md = with_regional(Lang::Es, Some(comma), Some(&workspace), |input| {
        report_markdown(&build_report(input, &defaults()), MarkdownImages::Inline)
    });
    for line in ["## Hoja de ruta: DMAIC", "## 1\\. Definir", "## 2\\. Medir", "## Fuera de las fases"] {
        at(&md, line);
    }
    assert!(md.contains("*Aprobada · firmada por Marta Ruiz · 20 de diciembre de 2026*"));
    assert!(md.contains("| 2\\. Medir | Abierta, la fase actual | 0 | 1 |"));
    assert!(md.contains("| Lista de la revisión de fase | Hecho |"));
    assert!(md.contains("| El alcance dice qué entra y qué no | No |"));
    assert!(md.contains("| Línea base | 1,55 |"));
    assert!(md.contains("| Cambio para llegar a la meta | -0,55 |"));
    assert!(md.contains("| Cambio, % de la línea base | -35,4839 |"));
    assert!(md.contains("*Acta del proyecto · última edición: 21 de diciembre de 2026*"));
    assert!(md.contains("Todavía no hay nada registrado en esta fase."));
    assert!(md.contains("### Estadísticas descriptivas"));
}

#[test]
fn the_storyboard_is_written_as_html_and_pdf_too() {
    let workspace = workspace(Lang::En);
    let (_, html) = plain_outputs(Lang::En, Some(&workspace), &defaults());
    let places: Vec<usize> = [
        "<h2>Roadmap: DMAIC</h2>",
        "<h2>1. Define</h2>",
        "<h3>Line 3 fill charter</h3>",
        "<h2>2. Measure</h2>",
        "<h3>Descriptive statistics</h3>",
        "<h2>Outside the phases</h2>",
    ]
    .iter()
    .map(|line| at(&html, line))
    .collect();
    assert!(places.windows(2).all(|pair| pair[0] < pair[1]), "{places:?}");
    assert!(html.contains("<h5>Problem statement</h5>"));
    let pdf = with_input(Lang::En, Some(&workspace), |input| report_pdf(&build_report(input, &defaults()), Paper::Letter, NOW).unwrap());
    assert!(pdf.starts_with(b"%PDF-"));
}

#[test]
fn the_zip_holds_the_tools_tables_beside_the_analyses() {
    let workspace = workspace(Lang::En);
    let names = |workspace: Option<&Js>| -> Vec<String> {
        with_input(Lang::En, workspace, |input| {
            report_bundle(input, &defaults(), BundleOptions { paper: Paper::A4, project: None })
                .unwrap()
                .into_iter()
                .map(|file| file.name)
                .collect()
        })
    };
    let with = names(Some(&workspace));
    assert!(with.contains(&"tables/t1-line-3-fill-charter.csv".to_owned()), "{with:?}");
    assert!(with.contains(&"tables/t2-sipoc.csv".to_owned()));
    assert!(with.contains(&"report.md".to_owned()) && with.contains(&"code/notebook.ipynb".to_owned()));
    let without = names(None);
    assert!(!without.iter().any(|name| name.starts_with("tables/t")));
    assert_eq!(with.len(), without.len() + 2);
}

#[test]
fn the_report_command_takes_the_workspace_as_json() {
    // `report.build` on JSON: a workspace beside the entries makes the storyboard, null none.
    let input = |workspace: serde_json::Value| {
        json!({
            "settings": { "toggled": [], "paper": "auto" },
            "input": {
                "info": { "title": "Seal leaks", "description": "" },
                "entries": [{ "id": "n1", "createdAt": "2026-12-02T15:30:00.000Z", "kind": "note", "text": "Leaks come from cavity 3." }],
                "worksheet": { "columns": [] }, "author": "", "fileName": null,
                "regional": { "decimal": ".", "dateOrder": "mdy" }, "lang": "en", "now": NOW, "workspace": workspace,
            },
        })
    };
    let workspace = json!({ "roadmap": "8d", "phases": [], "tools": [], "links": [{ "entry": "n1", "phase": "d4" }] });
    let doc = statlab_report::writers::commands::run("report.build", &input(workspace)).unwrap().unwrap();
    let headings: Vec<&str> = doc["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|block| block["kind"] == "heading")
        .map(|block| block["text"].as_str().unwrap())
        .collect();
    assert_eq!(headings[0], "Roadmap: 8D problem solving");
    let note = headings.iter().position(|heading| *heading == "Note").unwrap();
    assert!(headings[note - 1].starts_with("5. "), "the note sits in D4, the fifth phase: {headings:?}");
    let doc = statlab_report::writers::commands::run("report.build", &input(serde_json::Value::Null)).unwrap().unwrap();
    assert_eq!(doc["blocks"][0]["kind"], "title");
    assert_eq!(doc["blocks"][2]["text"], "Note");
}

/// A workspace with tools whose computed columns are codes, and a number outside its field's range.
fn coded_workspace() -> Js {
    read_workspace(Some(&from_serde(&json!({
        "roadmap": "dmaic",
        "tools": [
            { "id": "t1", "kind": "pfmea", "phase": "analyze", "title": "Filler PFMEA", "data": { "rows": [
                { "step": "Dose", "mode": "Overfill", "cause": "Worn valve", "severity": 7, "occurrence": 6, "detection": 3, "occurrenceAfter": 11 },
                { "step": "Weigh", "mode": "Missed jar", "cause": "Sensor dirty", "severity": 4, "occurrence": 2, "detection": 2 },
            ] } },
            { "id": "t2", "kind": "impact-effort", "phase": "improve", "title": "", "data": { "ideas": [
                { "idea": "Clean the sensor each shift", "impact": 8, "effort": 2 },
            ] } },
        ],
    }))))
}

#[test]
fn the_storyboard_writes_codes_in_words_and_marks_numbers_a_field_does_not_take() {
    let workspace = coded_workspace();
    for (lang, high, low, quick, invalid) in [
        (Lang::En, "| High |", "| Low |", "| Quick win |", "11 (outside what this field takes)"),
        (Lang::Es, "| Alta |", "| Baja |", "| Victoria rápida |", "11 (fuera de lo que admite este campo)"),
    ] {
        let (md, _) = plain_outputs(lang, Some(&workspace), &defaults());
        for expected in [high, low, quick, invalid] {
            assert!(md.contains(expected), "{expected} in {md}");
        }
        // The first row: RPN 126, high; its revised occurrence of 11 leaves nothing after.
        let row = md.lines().find(|line| line.contains("Worn valve")).unwrap();
        assert!(row.contains(&format!("| 126 {high}")), "{row}");
    }
}
