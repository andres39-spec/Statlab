//! v1's `src/node/cli.test.ts` and `cli.python.test.ts`, with the Rust engine where v1 had Python:
//! nothing is downloaded or started, and the analyses run.

mod common;

use common::{CSV, DESCRIPTIVE, FakeIo, IMR, recipe};
use statlab_cli::{CLI_VERSION, cli_tarball};
use statlab_data::files::project::{OpenedProject, parse_project};
use statlab_data::json::Js;

fn project(io: &FakeIo, name: &str) -> OpenedProject {
    parse_project(&io.text(name)).unwrap_or_else(|error| panic!("{name} is not a project: {error:?}"))
}

fn kinds(project: &OpenedProject) -> Vec<String> {
    let Js::Array(entries) = &project.content.output else { panic!("no output") };
    entries.iter().map(|entry| if let Some(Js::String(kind)) = entry.get("kind") { kind.clone() } else { String::new() }).collect()
}

fn text_of(value: Option<&Js>) -> &str {
    if let Some(Js::String(text)) = value { text } else { "" }
}

#[test]
fn shows_the_version() {
    let mut io = FakeIo::new(&[]);
    assert_eq!(io.run(&["--version"]), 0);
    assert_eq!(io.stdout, [format!("StatLab command line {CLI_VERSION} (build {})", statlab_cli::BUILD)]);
}

#[test]
fn shows_the_help_in_either_language_and_downloads_nothing() {
    let mut io = FakeIo::new(&[]);
    assert_eq!(io.run(&[]), 0);
    let help = io.stdout.join("\n");
    assert!(help.contains("statlab run <recipe> [<data>] [options]"));
    assert!(help.contains(&format!("claude mcp add statlab -- npx -y {} mcp", cli_tarball())));
    assert!(help.contains("statlab-for-ai-assistants.md"));
    assert!(help.contains("nothing is downloaded"));
    assert!(!help.contains("STATLAB_CACHE") && !help.contains("pyodide") && !help.contains('{'), "{help}");
    let mut es = FakeIo::new(&[]).with_locale("es-MX");
    assert_eq!(es.run(&["help"]), 0);
    assert!(es.stdout.join("\n").contains("Uso:"));
}

#[test]
fn explains_a_command_it_cant_follow_and_exits_with_2() {
    let mut io = FakeIo::new(&[]);
    assert_eq!(io.run(&["plot", "x.csv"]), 2);
    assert_eq!(io.stderr, ["There is no command “plot”.", "Run “statlab help” to see how to use it."]);
    let mut es = FakeIo::new(&[]);
    assert_eq!(es.run(&["run", "--lang", "es"]), 2);
    assert_eq!(
        es.stderr[0],
        "“statlab run” necesita un archivo de receta, y un archivo de datos salvo que la receta traiga sus propios datos."
    );
}

#[test]
fn check_lists_every_step_as_ready_with_the_columns_it_reads() {
    let weekly = recipe(&format!("{DESCRIPTIVE},{IMR}"), "Weekly check");
    let mut io = FakeIo::new(&[("weekly.json", &weekly), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["check", "weekly.json", "lot.csv"]), 0);
    assert_eq!(
        io.stdout,
        [
            "lot.csv: 5 rows of Diameter, Shift",
            "Recipe “Weekly check”",
            "  ✓ 1. Descriptive statistics: Diameter",
            "  ✓ 2. I-MR chart: Diameter",
            "All 2 steps are ready."
        ]
    );
    assert!(io.stderr.is_empty());
}

#[test]
fn check_says_what_is_wrong_with_each_step_that_isnt_ready_and_exits_with_1() {
    let steps = format!(
        r#"{{"command":"stat.basic.descriptive","settings":{{"columns":["Diam"]}}}},{IMR},{{"command":"stat.regression.nonlinear"}}"#
    );
    let mut io = FakeIo::new(&[("r.json", &recipe(&steps, "")), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["check", "r.json", "lot.csv"]), 1);
    assert_eq!(io.stdout[1], "Recipe from r.json");
    assert_eq!(io.stdout[2], "  ✕ 1. Descriptive statistics");
    assert!(io.stdout[3].starts_with("       ") && io.stdout[3].contains("“Diam”"), "{}", io.stdout[3]);
    assert_eq!(io.stdout[4], "  ✓ 2. I-MR chart: Diameter");
    assert_eq!(io.stdout[5], "  ✕ 3. stat.regression.nonlinear");
    assert!(io.stdout[6].contains("P11"), "{}", io.stdout[6]);
    assert_eq!(io.stdout.last().unwrap(), "1 of 3 steps are ready.");
}

#[test]
fn check_speaks_the_language_of_the_locale_or_the_one_asked_for() {
    let r = recipe(DESCRIPTIVE, "Weekly check");
    let mut io = FakeIo::new(&[("r.json", &r), ("lot.csv", CSV)]).with_locale("es-MX");
    assert_eq!(io.run(&["check", "r.json", "lot.csv"]), 0);
    assert_eq!(
        io.stdout,
        [
            "lot.csv: 5 filas de Diameter, Shift",
            "Receta “Weekly check”",
            "  ✓ 1. Estadísticas descriptivas: Diameter",
            "El paso está listo."
        ]
    );
    let mut en = FakeIo::new(&[("r.json", &r), ("lot.csv", CSV)]).with_locale("es-MX");
    en.run(&["check", "r.json", "lot.csv", "--lang", "en"]);
    assert_eq!(en.stdout.last().unwrap(), "The step is ready.");
}

#[test]
fn check_stays_quiet_when_asked_except_for_the_exit_status() {
    let mut io = FakeIo::new(&[("r.json", &recipe(DESCRIPTIVE, "Weekly check")), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["check", "r.json", "lot.csv", "-q"]), 0);
    assert!(io.stdout.is_empty());
}

#[test]
fn names_a_file_it_cant_read_or_understand() {
    let r = recipe(DESCRIPTIVE, "Weekly check");
    let mut missing = FakeIo::new(&[("r.json", &r)]);
    assert_eq!(missing.run(&["check", "r.json", "lot.csv"]), 2);
    assert!(
        missing.stderr[0].starts_with("StatLab couldn’t read “lot.csv” (") && missing.stderr[0].contains("no such file"),
        "{}",
        missing.stderr[0]
    );

    let mut not_json = FakeIo::new(&[("r.json", r#"{ "steps": [ }"#), ("lot.csv", CSV)]);
    assert_eq!(not_json.run(&["check", "r.json", "lot.csv"]), 2);
    assert!(
        not_json.stderr[0]
            .starts_with("r.json isn’t a recipe StatLab can run. StatLab couldn’t read this as a recipe: the JSON has a mistake"),
        "{}",
        not_json.stderr[0]
    );

    let mut is_project = FakeIo::new(&[("r.statlab", r#"{"format":"statlab-project","version":2}"#), ("lot.csv", CSV)]);
    assert_eq!(is_project.run(&["check", "r.statlab", "lot.csv"]), 2);
    assert_eq!(
        is_project.stderr[0],
        "r.statlab isn’t a recipe StatLab can run. It’s a StatLab project: give it as the data file, after the recipe."
    );

    let mut kind = FakeIo::new(&[("r.json", &r), ("lot.pdf", "%PDF")]);
    assert_eq!(kind.run(&["check", "r.json", "lot.pdf"]), 2);
    assert_eq!(kind.stderr[0], "StatLab reads data from .csv, .tsv, .txt and .xlsx files and .statlab projects, not “lot.pdf”.");
}

#[test]
fn run_runs_nothing_when_a_step_isnt_ready_and_writes_nothing() {
    let steps = format!(r#"{DESCRIPTIVE},{{"command":"graph.histogram","settings":{{"columns":["Width"]}}}}"#);
    let mut io = FakeIo::new(&[("r.json", &recipe(&steps, "Weekly check")), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv"]), 1);
    assert_eq!(io.stderr, ["Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again."]);
    assert_eq!(io.files.keys().collect::<Vec<_>>(), ["/work/lot.csv", "/work/r.json"]);
}

#[test]
fn run_refuses_outputs_it_cant_write_or_that_would_replace_an_input_before_reading_anything() {
    let r = recipe(DESCRIPTIVE, "Weekly check");
    let mut io = FakeIo::new(&[("r.json", &r), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "report.docx"]), 2);
    assert_eq!(io.stderr[0], "StatLab can’t write “report.docx”: name a .pdf, .html, .md, .zip, .statlab or .ipynb file.");
    let mut same = FakeIo::new(&[("r.json", &r), ("lot.statlab", "{}")]);
    assert_eq!(same.run(&["run", "r.json", "lot.statlab", "--out", "./lot.statlab"]), 2);
    assert_eq!(same.stderr[0], "Writing “./lot.statlab” would replace one of the files StatLab reads. Choose another name.");
}

#[test]
fn run_runs_every_step_and_writes_every_kind_of_output() {
    let steps = format!(
        r#"{DESCRIPTIVE},{IMR},{{"command":"stat.quality.capability.normal","settings":{{"columns":["Diameter"],"subgroup":{{"kind":"number","value":1}},"lsl":24.95,"usl":25.05}}}}"#
    );
    let mut io = FakeIo::new(&[("weekly.json", &recipe(&steps, "Lot 12 capability")), ("lot 12.csv", CSV)]);
    let files = ["report.pdf", "report.html", "report.md", "report.zip", "out/lot.statlab", "code.ipynb"];
    let mut argv = vec!["run", "weekly.json", "lot 12.csv"];
    for file in files {
        argv.extend(["-o", file]);
    }
    assert_eq!(io.run(&argv), 0);
    assert!(io.stderr.is_empty(), "{:?}", io.stderr);
    let ran: Vec<&str> = io
        .stdout
        .iter()
        .map(String::as_str)
        .filter(|line| line.strip_prefix("  ✓ ").is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit())))
        .collect();
    assert_eq!(ran, ["  ✓ Descriptive statistics", "  ✓ I-MR chart", "  ✓ Normal capability analysis"]);
    let wrote: Vec<String> = files.iter().map(|file| format!("Wrote {file}")).collect();
    assert_eq!(io.stdout[io.stdout.len() - files.len()..], wrote[..]);

    let saved = project(&io, "out/lot.statlab");
    assert_eq!(text_of(saved.content.info.get("title")), "Lot 12 capability");
    assert_eq!(kinds(&saved), ["message", "analysis", "analysis", "analysis"]);
    let Js::Array(entries) = &saved.content.output else { unreachable!() };
    for entry in &entries[1..] {
        assert_eq!(text_of(entry.get("status").and_then(|status| status.get("state"))), "done");
    }
    assert!(io.text("report.pdf").starts_with("%PDF-"));
    assert!(io.text("report.html").contains("<h2") && io.text("report.html").contains("I-MR chart"));
    assert!(io.text("report.html").contains("Cpk"));
    assert!(io.text("report.md").starts_with("# Lot 12 capability"));
    // Every result's tables, read back from the entries the run made.
    for heading in ["### Control limits", "### Tests for special causes", "### Potential (within) capability", "### Overall capability"] {
        assert!(io.text("report.md").contains(heading), "{heading}");
    }
    let zip = &io.files["/work/report.zip"];
    assert_eq!(&zip[..2], b"PK");
    assert!(zip.windows(25).any(|name| name == b"lot-12-capability.statlab"), "the ZIP holds the project");
    assert!(io.text("code.ipynb").contains("\"nbformat\": 4"));
    // One code cell per analysis, each importing NumPy.
    let notebook: serde_json::Value = serde_json::from_str(&io.text("code.ipynb")).expect("a notebook");
    let numpy_cells = notebook["cells"]
        .as_array()
        .expect("cells")
        .iter()
        .filter(|cell| {
            cell["cell_type"] == "code"
                && cell["source"]
                    .as_array()
                    .is_some_and(|lines| lines.iter().filter_map(|line| line.as_str()).collect::<String>().contains("import numpy"))
        })
        .count();
    assert_eq!(numpy_cells, 3);

    // Again, on the project it wrote: its results stay, and the new ones follow.
    let mut again = FakeIo::new(&[("weekly.json", &recipe(DESCRIPTIVE, "Lot 12 again"))]);
    again.files.insert("/work/lot.statlab".into(), io.files["/work/out/lot.statlab"].clone());
    // Without --out, the PDF is named after the project, and -q keeps the terminal quiet.
    assert_eq!(again.run(&["run", "weekly.json", "lot.statlab", "-q"]), 0);
    assert!(again.stdout.is_empty() && again.stderr.is_empty(), "{:?} {:?}", again.stdout, again.stderr);
    assert!(again.text("lot.pdf").starts_with("%PDF-"));
    assert_eq!(again.run(&["run", "weekly.json", "lot.statlab", "-o", "more.statlab", "-q"]), 0);
    let more = project(&again, "more.statlab");
    assert_eq!(text_of(more.content.info.get("title")), "Lot 12 capability");
    assert_eq!(kinds(&more), ["message", "analysis", "analysis", "analysis", "message", "analysis"]);
}

#[test]
fn run_writes_the_report_even_when_an_analysis_fails() {
    let data = "Size\n-1e308\n1e308\n";
    let steps = r#"{"command":"graph.histogram","settings":{"columns":["Size"]}}"#;
    let mut io = FakeIo::new(&[("r.json", &recipe(steps, "Weekly check")), ("lot.csv", data)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "out/lot.statlab", "-o", "lot.pdf"]), 1);
    assert_eq!(
        io.stdout,
        [
            "lot.csv: 2 rows of Size",
            "Recipe “Weekly check”",
            "  ✓ 1. Histogram: Size",
            "The step is ready.",
            "  ✕ Histogram: The engine reported an error: These values are too close to 0 or too far apart to divide into intervals of equal width.",
            "Wrote out/lot.statlab",
            "Wrote lot.pdf",
        ]
    );
    assert_eq!(io.stderr, ["1 of 1 analyses failed; the report says why."]);
    let saved = project(&io, "out/lot.statlab");
    assert_eq!(kinds(&saved), ["message", "analysis"]);
    let Js::Array(entries) = &saved.content.output else { unreachable!() };
    let status = entries[1].get("status");
    assert_eq!(text_of(status.and_then(|status| status.get("state"))), "failed");
    assert_eq!(text_of(status.and_then(|status| status.get("reason"))), "python");
    assert!(io.text("lot.pdf").starts_with("%PDF-"));
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "lot.md"]), 1);
    assert!(io.text("lot.md").contains("This analysis did not finish, so it has no result. The engine reported an error: These values"));
}

#[test]
fn a_step_refused_for_its_data_fails_alone_and_the_report_says_why() {
    // A factor of 51 levels: ready by its settings, refused once the data are read (M4 review).
    let mut data = String::from("Strength,Batch\n");
    for i in 0..102 {
        data.push_str(&format!("{},B{}\n", 50 + i % 7, i % 51));
    }
    let steps = r#"{"command":"stat.anova.one-way","settings":{"columns":["Strength"],"factor":"Batch"}},{"command":"stat.basic.descriptive","settings":{"columns":["Strength"]}}"#;
    let mut io = FakeIo::new(&[("r.json", &recipe(steps, "Batches")), ("lot.csv", &data)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "lot.md", "--lang", "es"]), 1);
    assert!(io.stdout.iter().any(|line| line.starts_with("  ✕ ")), "{:?}", io.stdout);
    assert!(io.stdout.iter().any(|line| line.starts_with("  ✓ ")), "{:?}", io.stdout);
    let report = io.text("lot.md");
    assert!(report.contains("Este análisis no terminó"), "{report}");
    assert!(report.contains("51"), "{report}");
}

#[test]
fn tolerance_intervals_read_on_clearly_skewed_data() {
    // An Anderson-Darling p-value below 0.005 made the result unreadable (M4 review).
    let mut data = String::from("Life\n");
    for i in 1..=60 {
        data.push_str(&format!("{}\n", (i as f64 / 61.0).powi(6) * 1000.0));
    }
    let steps = r#"{"command":"stat.quality.tolerance-intervals","settings":{"columns":["Life"],"coverage":90,"confidence":95}}"#;
    let mut io = FakeIo::new(&[("r.json", &recipe(steps, "Life")), ("life.csv", &data)]);
    assert_eq!(io.run(&["run", "r.json", "life.csv", "-o", "life.md"]), 0, "{:?} {:?}", io.stdout, io.stderr);
    assert!(io.text("life.md").contains("< 0.005"), "{}", io.text("life.md"));
}

#[test]
fn a_vda_5_budget_without_readings_is_ready_and_runs() {
    // The dialog's default, a budget with no readings of a reference, was refused by the recipe
    // rules (M4 review).
    let steps = r#"{"command":"stat.quality.gage.vda-5","settings":{"components":[{"name":"Calibration","stage":"ms","kind":"expanded","value":0.002,"k":2},{"name":"Temperature","stage":"mp","kind":"standard","value":0.001,"k":null}],"lsl":24.95,"usl":25.05,"tolerance":null,"k":2,"qMsLimit":15,"qMpLimit":30,"resolutionLimit":5}}"#;
    let mut io = FakeIo::new(&[("r.json", &recipe(steps, "Micrometer")), ("d.csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "d.csv", "-o", "vda.md"]), 0, "{:?} {:?}", io.stdout, io.stderr);
}

const OWN_DATA: &str = r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25.012,24.998,25.004,25.021,24.99]}]}"#;
const NOTE: &str = r#"{"note":"First, the numbers that describe the diameters."}"#;

fn own_project(steps: &str, data: &str) -> String {
    format!(
        r#"{{"format":"statlab-recipe","version":2,"name":"Lathe 3","description":"Shaft diameters in March.","data":{data},"steps":[{steps}]}}"#
    )
}

#[test]
fn a_recipe_with_its_own_data_checks_its_steps_and_lists_its_notes() {
    let mut io = FakeIo::new(&[("lathe.json", &own_project(&format!("{NOTE},{DESCRIPTIVE}"), OWN_DATA))]);
    assert_eq!(io.run(&["check", "lathe.json"]), 0);
    assert_eq!(
        io.stdout,
        [
            "the recipe’s data: 5 rows of Diameter",
            "Recipe “Lathe 3”",
            "  · 1. Note: First, the numbers that describe the diameters.",
            "  ✓ 2. Descriptive statistics: Diameter",
            "The step is ready.",
        ]
    );
}

#[test]
fn a_recipe_with_its_own_data_runs_into_a_project_named_after_the_recipe_file() {
    let steps = format!(r#"{NOTE},{DESCRIPTIVE},{{"note":"Then a control chart."}},{IMR}"#);
    let mut io = FakeIo::new(&[("lathe.recipe.json", &own_project(&steps, OWN_DATA))]);
    assert_eq!(io.run(&["run", "lathe.recipe.json", "-o", "lathe.statlab"]), 0);
    let made = project(&io, "lathe.statlab");
    assert_eq!(text_of(made.content.info.get("title")), "Lathe 3");
    assert_eq!(text_of(made.content.info.get("description")), "Shaft diameters in March.");
    assert_eq!(made.content.worksheet.columns.len(), 1);
    assert_eq!(made.content.worksheet.columns[0].values.len(), 5);
    assert_eq!(kinds(&made), ["message", "note", "analysis", "note", "analysis"]);
    let Js::Array(entries) = &made.content.output else { unreachable!() };
    assert_eq!(text_of(entries[1].get("text")), "First, the numbers that describe the diameters.");

    let mut named = FakeIo::new(&[("lathe.recipe.json", &own_project(NOTE, OWN_DATA))]);
    assert_eq!(named.run(&["run", "lathe.recipe.json"]), 0);
    assert!(named.stdout.contains(&"The recipe has no analyses to run, only data or notes.".to_owned()));
    assert_eq!(named.stdout.last().unwrap(), "Wrote lathe.pdf");
}

const PREPARE: &str = r#"{"command":"data.subset","settings":{"condition":"'Diameter' > 25"}},
    {"command":"calc.calculator","settings":{"formula":"('Diameter' - 25) * 1000","name":"Off (µm)"}}"#;

#[test]
fn a_recipe_prepares_the_data_and_the_steps_after_see_what_it_left() {
    let steps = format!(r#"{PREPARE},{{"command":"stat.basic.descriptive","settings":{{"columns":["Off (µm)"]}}}}"#);
    let recipe = own_project(&steps, OWN_DATA).replace("\"version\":2", "\"version\":3");
    let mut io = FakeIo::new(&[("prepare.json", &recipe)]);
    assert_eq!(io.run(&["check", "prepare.json"]), 0);
    assert_eq!(
        io.stdout[2..],
        [
            "  ✓ 1. Subset the worksheet: Diameter",
            "  ✓ 2. Calculator: Diameter",
            "  ✓ 3. Descriptive statistics: Off (µm)",
            "All 3 steps are ready.",
        ]
    );

    assert_eq!(io.run(&["run", "prepare.json", "-o", "prepare.statlab", "-o", "prepare.md"]), 0);
    let made = project(&io, "prepare.statlab");
    // The project holds the worksheet the steps left, and the report says what they did.
    assert_eq!(kinds(&made), ["message", "message", "message", "analysis"]);
    assert_eq!(made.content.worksheet.columns.len(), 2);
    assert_eq!(made.content.worksheet.columns[1].name, "Off (µm)");
    let kept = made.content.worksheet.columns[0].values.len();
    assert!(kept < 5 && made.content.worksheet.columns[1].values.len() == kept);
    assert!(io.stdout.iter().any(|line| line.starts_with("  ✓ ") && line.contains("* 1000")), "{:?}", io.stdout);
}

#[test]
fn a_data_step_that_cannot_run_stops_the_recipe_and_says_why() {
    let steps = format!(r#"{{"command":"calc.calculator","settings":{{"formula":"'Width' * 2"}}}},{DESCRIPTIVE}"#);
    let mut io = FakeIo::new(&[("bad.json", &own_project(&steps, OWN_DATA))]);
    assert_eq!(io.run(&["run", "bad.json"]), 1);
    assert!(io.stdout.iter().any(|line| line.contains("✕ 1. Calculator")), "{:?}", io.stdout);
    assert!(io.stdout.iter().any(|line| line.contains("Width")), "{:?}", io.stdout);
    // A recipe of data steps alone is worth running: it writes the worksheet they left.
    let mut only = FakeIo::new(&[("only.json", &own_project(PREPARE, OWN_DATA))]);
    assert_eq!(only.run(&["run", "only.json", "-o", "only.statlab"]), 0, "{:?}", only.stdout);
    assert_eq!(project(&only, "only.statlab").content.worksheet.columns.len(), 2);
}

#[test]
fn a_recipe_with_its_own_data_names_every_problem_with_it_and_runs_nothing() {
    let data = r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25.01,"25,02"]}]}"#;
    let mut io = FakeIo::new(&[("lathe.json", &own_project(DESCRIPTIVE, data))]);
    assert_eq!(io.run(&["run", "lathe.json"]), 1);
    assert_eq!(
        io.stdout,
        ["The recipe’s data has problems:", "  ✕ Column 1 (“Diameter”), row 2: a numeric column takes numbers, or null when missing."]
    );
    assert_eq!(io.stderr, ["Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again."]);
    assert!(!io.has("lathe.pdf"));
}

#[test]
fn takes_a_data_file_only_when_the_recipe_brings_none() {
    let mut twice = FakeIo::new(&[("lathe.json", &own_project(DESCRIPTIVE, OWN_DATA)), ("lot.csv", CSV)]);
    assert_eq!(twice.run(&["check", "lathe.json", "lot.csv"]), 2);
    assert_eq!(twice.stderr[0], "lathe.json brings its own data, so it takes no data file.");
    let mut none = FakeIo::new(&[("r.json", &recipe(DESCRIPTIVE, "Weekly check"))]);
    assert_eq!(none.run(&["check", "r.json"]), 2);
    assert_eq!(none.stderr[0], "r.json brings no data of its own: give a data file after it.");
}

#[test]
fn ai_file_writes_the_file_for_ai_assistants_with_the_datas_column_names() {
    let mut io = FakeIo::new(&[("lot.csv", CSV)]);
    assert_eq!(io.run(&["ai-file", "lot.csv", "--statistics"]), 0);
    let file = io.text("statlab-for-ai-assistants.md");
    assert!(file.contains("Diameter") && file.contains("statlab-recipe"));
    assert_eq!(io.stdout, ["lot.csv: 5 rows of Diameter, Shift", "Wrote statlab-for-ai-assistants.md"]);
}

#[test]
fn ai_file_works_without_data_in_spanish_and_only_writes_markdown() {
    let mut io = FakeIo::new(&[]).with_locale("es-ES");
    assert_eq!(io.run(&["ai-file"]), 0);
    assert!(io.has("statlab-para-asistentes-de-ia.md"));
    let mut txt = FakeIo::new(&[]);
    assert_eq!(txt.run(&["ai-file", "-o", "ai.txt"]), 2);
    assert_eq!(txt.stderr[0], "The file for AI assistants is Markdown, so “ai.txt” should end in .md.");
}

#[test]
fn run_names_files_as_nodes_path_does() {
    // `path.extname("..pdf")` is ".pdf", so it is a PDF to write; a data file named "..csv" names
    // the report "..pdf", as v1 did.
    let mut io = FakeIo::new(&[("r.json", &recipe(DESCRIPTIVE, "Dots")), ("..csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "..csv", "-o", "..pdf", "-q"]), 0);
    assert!(io.text("..pdf").starts_with("%PDF-"));
    let mut io = FakeIo::new(&[("r.json", &recipe(DESCRIPTIVE, "Dots")), ("..csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "..csv", "-q"]), 0);
    assert!(io.has("..pdf"), "{:?}", io.files.keys().collect::<Vec<_>>());
}

#[test]
fn run_reports_a_saved_result_nested_deeper_than_serde_allows() {
    // A project whose saved result carries an extra field 200 levels deep, which v1 keeps and shows.
    let mut io = FakeIo::new(&[("r.json", &recipe(DESCRIPTIVE, "Deep")), ("lot.csv", CSV)]);
    assert_eq!(io.run(&["run", "r.json", "lot.csv", "-o", "lot.statlab", "-q"]), 0);
    let mut saved: serde_json::Value = serde_json::from_str(&io.text("lot.statlab")).expect("a project");
    let deep = (0..200).fold(serde_json::Value::from(1), |inner, _| serde_json::Value::Array(vec![inner]));
    let entry = saved["output"].as_array_mut().expect("output").iter_mut().find(|entry| entry["kind"] == "analysis").expect("an analysis");
    entry["status"]["result"]["extra"] = deep;
    let text = serde_json::to_string(&saved).expect("text");
    io.files.insert("/work/deep.statlab".into(), text.into_bytes());
    assert_eq!(io.run(&["run", "r.json", "deep.statlab", "-o", "deep.md", "-q"]), 0, "{:?}", io.stderr);
    assert!(io.text("deep.md").contains("Descriptive statistics"));
}
