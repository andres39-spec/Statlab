//! Recipes, the data a recipe brings and the shapes of settings, as v1's
//! `src/recipes/recipe.test.ts`, `src/recipes/recipeData.test.ts` and `src/analyses/shape.test.ts`
//! checked them. Their words, and the steps' scripts, are statlab-report's (its tests).

use statlab_data::js::date_utc;
use statlab_data::json::{self, Js, to_serde};
use statlab_data::recipe::{
    MAX_STEPS, Recipe, RecipeError, StepCheck, StepProblem, check_step, count_steps, parse_recipe, recipe_defaults, recipe_from_entries,
    recipe_text,
};
use statlab_data::recipe_data::{DataProblem, MAX_DATA_COLUMNS, prepare_recipe, read_recipe_data};
use statlab_data::settings::{shape_of, valid};
use statlab_data::shape::{Problem, ProblemKind, Shape, choice, columns, list, literal, nullable, num, num_from, whole};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};

fn js(text: &str) -> Js {
    json::parse(text).unwrap()
}

fn same(a: &Js, b: &Js) -> bool {
    to_serde(a) == to_serde(b)
}

fn numbers(name: &str, values: &[f64]) -> Column {
    Column { name: name.into(), kind: ColumnType::Numeric, values: values.iter().map(|&x| Some(Value::Number(x))).collect() }
}

fn texts(name: &str, values: &[&str]) -> Column {
    Column { name: name.into(), kind: ColumnType::Text, values: values.iter().map(|&x| Some(Value::Text(x.into()))).collect() }
}

fn sheet() -> Worksheet {
    Worksheet {
        columns: vec![
            numbers("Diameter", &[25.01, 24.98, 25.03, 25.0, 24.99, 25.02, 25.01, 24.97, 25.0, 25.04]),
            texts("Shift", &["A", "A", "B", "B", "A", "A", "B", "B", "A", "A"]),
            numbers("", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]),
        ],
    }
}

const HISTOGRAM: &str = r#"{"command":"graph.histogram","settings":{"columns":["Diameter"],"fit":true}}"#;

fn recipe(steps: &str, extra: &str) -> String {
    let mut data = js(&format!(r#"{{"format":"statlab-recipe","version":1,"name":"Shafts","steps":{steps}}}"#));
    if let (Js::Object(fields), Js::Object(more)) = (&mut data, js(extra)) {
        for (key, value) in more {
            match fields.iter_mut().find(|(k, _)| *k == key) {
                Some(field) => field.1 = value,
                None => fields.push((key, value)),
            }
        }
    }
    json::stringify(&data)
}

fn shafts(steps: &[&str]) -> Recipe {
    Recipe { name: "Shafts".into(), description: String::new(), steps: steps.iter().map(|step| js(step)).collect(), data: None }
}

fn read(text: &str) -> Recipe {
    parse_recipe(text).unwrap_or_else(|error| panic!("{error:?}"))
}

// ---- Reading a recipe ------------------------------------------------------------------------

#[test]
fn reads_a_recipe_file() {
    assert_eq!(read(&recipe(&format!("[{HISTOGRAM}]"), "{}")), shafts(&[HISTOGRAM]));
}

#[test]
fn takes_the_recipe_out_of_an_assistants_answer_from_its_first_json_block() {
    let file = recipe(&format!("[{HISTOGRAM}]"), "{}");
    let answer = [
        "Here is a recipe that checks the shafts:",
        "",
        "```json",
        &file,
        "```",
        "",
        "Step 1 draws a histogram. Another example:",
        "```json",
        "{ \"steps\": [] }",
        "```",
    ]
    .join("\n");
    assert_eq!(read(&answer), shafts(&[HISTOGRAM]));
    // A block without a language, or JSON with words around it, works too.
    assert!(parse_recipe(&format!("Try this:\n```\n{file}\n```")).is_ok());
    assert!(parse_recipe(&format!("Try this: {file} and tell me.")).is_ok());
}

#[test]
fn takes_a_list_of_steps_alone_or_a_recipe_without_its_format_line_or_name() {
    let unnamed = Recipe { name: String::new(), ..shafts(&[HISTOGRAM]) };
    assert_eq!(read(&format!("[{HISTOGRAM}]")), unnamed);
    assert_eq!(read(&format!(r#"{{"steps":[{HISTOGRAM}]}}"#)), unnamed);
}

#[test]
fn says_why_text_is_not_a_recipe() {
    let one = format!("[{HISTOGRAM}]");
    assert_eq!(parse_recipe("  \n"), Err(RecipeError::Empty));
    assert!(matches!(parse_recipe(r#"{ "steps": [ }"#), Err(RecipeError::Json(_))));
    assert_eq!(parse_recipe(r#""histogram""#), Err(RecipeError::Shape));
    assert_eq!(parse_recipe(r#"{"command":"graph.histogram"}"#), Err(RecipeError::Shape));
    assert_eq!(parse_recipe(r#"{"format":"statlab-project","version":2,"worksheet":{}}"#), Err(RecipeError::Project));
    assert_eq!(parse_recipe(&recipe(&one, r#"{"version":4}"#)), Err(RecipeError::Newer("4".into())));
    assert_eq!(parse_recipe(&recipe(&one, r#"{"version":"2"}"#)), Err(RecipeError::Shape));
    assert_eq!(parse_recipe(&recipe("[]", "{}")), Err(RecipeError::NoSteps));
    let many = format!("[{}]", vec![HISTOGRAM; MAX_STEPS + 1].join(","));
    assert_eq!(parse_recipe(&recipe(&many, "{}")), Err(RecipeError::TooMany("200".into())));
}

// ---- A recipe that is a whole project (version 2) --------------------------------------------

const DATA: &str = r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25.01,24.98]}]}"#;
const NOTE: &str = r#"{"note":"First we look at the shape of the data."}"#;

#[test]
fn reads_its_description_its_data_and_the_notes_between_its_steps_as_written() {
    let text = recipe(&format!("[{NOTE},{HISTOGRAM}]"), &format!(r#"{{"version":2,"description":"  Lathe 3, March.  ","data":{DATA}}}"#));
    let made = read(&text);
    assert_eq!(made.description, "Lathe 3, March.");
    assert_eq!(made.steps, [js(NOTE), js(HISTOGRAM)]);
    assert!(same(made.data.as_ref().unwrap(), &js(DATA)));
}

#[test]
fn takes_data_with_no_steps_a_project_to_start_from() {
    let made = read(&format!(r#"{{"format":"statlab-recipe","version":2,"name":"Lot 7","data":{DATA}}}"#));
    assert_eq!((made.name.as_str(), made.description.as_str(), made.steps.len()), ("Lot 7", "", 0));
    assert!(same(made.data.as_ref().unwrap(), &js(DATA)));
    assert!(parse_recipe(&recipe("[]", &format!(r#"{{"data":{DATA}}}"#))).is_ok());
}

#[test]
fn checks_a_note_text_alone_in_its_step() {
    let ws = sheet();
    assert_eq!(check_step(&js(NOTE), &ws), StepCheck::Note("First we look at the shape of the data.".into()));
    assert_eq!(check_step(&js(r#"{"note":"  Two\n\nparagraphs.  "}"#), &ws), StepCheck::Note("Two\n\nparagraphs.".into()));
    let note_text = StepCheck::Bad { id: None, problems: vec![StepProblem::NoteText] };
    assert_eq!(check_step(&js(r#"{"note":""}"#), &ws), note_text);
    assert_eq!(check_step(&js(r#"{"note":42}"#), &ws), note_text);
    assert_eq!(check_step(&Js::Object(vec![("note".into(), Js::String("x".repeat(100_001)))]), &ws), note_text);
    assert_eq!(
        check_step(&js(r#"{"note":"First.","command":"graph.histogram"}"#), &ws),
        StepCheck::Bad { id: None, problems: vec![StepProblem::StepKey("command".into())] }
    );
}

#[test]
fn counts_commands_apart_from_notes() {
    let ws = sheet();
    let checks: Vec<_> = [NOTE, HISTOGRAM, r#"{"command":"graph.boxplot","settings":{"columns":["Bore"]}}"#, r#"{"note":1}"#]
        .iter()
        .map(|step| check_step(&js(step), &ws))
        .collect();
    assert_eq!(count_steps(&checks), (3, 1, 1));
}

#[test]
fn writes_its_description_and_data_a_column_to_a_line_and_reads_back_the_same() {
    let made = Recipe { description: "Lathe 3.".into(), data: Some(js(DATA)), ..shafts(&[NOTE, HISTOGRAM]) };
    let text = recipe_text(&made);
    assert_eq!(
        text,
        [
            "{",
            r#"  "format": "statlab-recipe","#,
            r#"  "version": 2,"#,
            r#"  "name": "Shafts","#,
            r#"  "description": "Lathe 3.","#,
            r#"  "data": {"#,
            r#"    "columns": ["#,
            r#"      { "name": "Diameter", "type": "numeric", "values": [25.01, 24.98] }"#,
            "    ]",
            "  },",
            r#"  "steps": ["#,
            r#"    { "note": "First we look at the shape of the data." },"#,
            r#"    { "command": "graph.histogram", "settings": { "columns": ["Diameter"], "fit": true } }"#,
            "  ]",
            "}",
            "",
        ]
        .join("\n")
    );
    assert_eq!(read(&text), made);
}

// ---- Checking a step against the worksheet ---------------------------------------------------

fn analysis(check: StepCheck) -> (String, Js, Vec<String>) {
    match check {
        StepCheck::Analysis { id, settings, columns } => (id, settings, columns),
        other => panic!("{other:?}"),
    }
}

#[test]
fn fills_in_the_defaults_and_finds_columns_by_name_whatever_their_case() {
    let ws = sheet();
    let (id, settings, columns) = analysis(check_step(&js(r#"{"command":"graph.histogram","settings":{"columns":["diameter"]}}"#), &ws));
    assert_eq!(id, "graph.histogram");
    assert!(same(&settings, &js(r#"{"columns":[0],"fit":false}"#)));
    assert_eq!(columns, ["Diameter"]);
    // A column without a name is C1, C2… by its place, as results show it.
    let (_, settings, columns) = analysis(check_step(&js(r#"{"command":"stat.basic.descriptive","settings":{"columns":["C3"]}}"#), &ws));
    assert!(same(&settings, &js(r#"{"columns":[2]}"#)));
    assert_eq!(columns, ["C3"]);
}

#[test]
fn lets_a_steps_settings_replace_the_defaults_an_object_or_a_list_as_a_whole() {
    let step = js(
        r#"{"command":"stat.control-charts.individuals.i-mr","settings":{"columns":["Diameter"],"tests":[1,2],"historical":{"mean":[25],"sigma":[]}}}"#,
    );
    let (_, settings, _) = analysis(check_step(&step, &sheet()));
    for (key, value) in [
        ("columns", "[0]"),
        ("layout", r#""column""#),
        ("subgroup", r#"{"kind":"number","value":1}"#),
        ("stage", "-1"),
        ("tests", "[1,2]"),
        ("sigma", r#""pooled""#),
        ("historical", r#"{"mean":[25],"sigma":[]}"#),
    ] {
        assert!(same(settings.get(key).unwrap(), &js(value)), "{key}");
    }
}

#[test]
fn names_the_columns_the_worksheet_lacks() {
    assert_eq!(
        check_step(&js(r#"{"command":"graph.boxplot","settings":{"columns":["Diametre","Width"],"group":"Shift"}}"#), &sheet()),
        StepCheck::Bad { id: Some("graph.boxplot".into()), problems: vec![StepProblem::Columns(vec!["Diametre".into(), "Width".into()])] }
    );
}

fn setting(path: &str, kind: ProblemKind, expected: Option<&str>) -> StepProblem {
    StepProblem::Setting(Problem { path: path.into(), kind, expected: expected.map(str::to_owned) })
}

#[test]
fn says_where_a_setting_is_wrong_missing_or_unknown() {
    let ws = sheet();
    let histogram = Some("graph.histogram".to_owned());
    assert_eq!(
        check_step(&js(r#"{"command":"graph.histogram","settings":{"columns":["Diameter"],"fit":"yes","bins":10}}"#), &ws),
        StepCheck::Bad {
            id: histogram.clone(),
            problems: vec![setting("bins", ProblemKind::Unknown, None), setting("fit", ProblemKind::Expected, Some("true | false"))]
        }
    );
    assert_eq!(
        check_step(&js(r#"{"command":"graph.histogram"}"#), &ws),
        StepCheck::Bad { id: histogram, problems: vec![setting("columns", ProblemKind::Missing, Some("[column name, …] (1 or more)"))] }
    );
    let StepCheck::Bad { problems, .. } = check_step(&js(r#"{"command":"graph.histogram","settings":["Diameter"]}"#), &ws) else {
        panic!()
    };
    assert!(matches!(&problems[..], [StepProblem::Setting(Problem { path, kind: ProblemKind::Expected, .. })] if path.is_empty()));
}

#[test]
fn says_when_settings_break_the_commands_rules() {
    let ws = sheet();
    let step = r#"{"command":"stat.quality.capability.normal","settings":{"columns":["Diameter"],"subgroup":{"kind":"number","value":1}"#;
    assert_eq!(
        check_step(&js(&format!("{step}}}}}")), &ws),
        StepCheck::Bad { id: Some("stat.quality.capability.normal".into()), problems: vec![StepProblem::Rules] }
    );
    assert!(matches!(check_step(&js(&format!(r#"{step},"lsl":24.9,"usl":25.1}}}}"#)), &ws), StepCheck::Analysis { .. }));
    // A target outside the limits, where Cpm would be negative.
    assert_eq!(
        check_step(&js(&format!(r#"{step},"lsl":24.9,"usl":25.1,"target":25.2}}}}"#)), &ws),
        StepCheck::Bad { id: Some("stat.quality.capability.normal".into()), problems: vec![StepProblem::Rules] }
    );
    assert!(matches!(check_step(&js(&format!(r#"{step},"lsl":24.9,"usl":25.1,"target":25.1}}}}"#)), &ws), StepCheck::Analysis { .. }));
}

#[test]
fn runs_only_analyses_that_exist_and_says_why_not() {
    let ws = sheet();
    let bad = |problem| StepCheck::Bad { id: None, problems: vec![problem] };
    assert_eq!(
        check_step(&js(r#"{"command":"stat.regression.nonlinear","settings":{}}"#), &ws),
        bad(StepProblem::Planned { command: "stat.regression.nonlinear".into(), phase: "P11".into() })
    );
    assert_eq!(
        check_step(&js(r#"{"command":"data.insert-rows","settings":{}}"#), &ws),
        bad(StepProblem::NotAnalysis("data.insert-rows".into()))
    );
    assert_eq!(check_step(&js(r#"{"command":"graph.histogramm"}"#), &ws), bad(StepProblem::UnknownCommand("graph.histogramm".into())));
    assert_eq!(check_step(&js(r#"{"settings":{}}"#), &ws), bad(StepProblem::NoCommand));
    assert_eq!(check_step(&js(r#""graph.histogram""#), &ws), bad(StepProblem::NoCommand));
    let Js::Object(mut fields) = js(HISTOGRAM) else { panic!() };
    fields.push(("comment".into(), Js::String("x".into())));
    assert_eq!(
        check_step(&Js::Object(fields), &ws),
        StepCheck::Bad { id: Some("graph.histogram".into()), problems: vec![StepProblem::StepKey("comment".into())] }
    );
}

// ---- Recipes from results --------------------------------------------------------------------

fn entry(id: &str, settings: &str) -> Js {
    js(&format!(
        r#"{{"id":"e-{id}","createdAt":"2026-12-03T10:00:00Z","kind":"analysis","analysis":"{id}","title":{{"en":"{id}","es":"{id}"}},
            "code":"","fileName":"x.py","status":{{"state":"running"}},"source":{{"settings":{settings},"columns":[],"data":"0"}}}}"#
    ))
}

fn entries() -> Vec<Js> {
    vec![
        entry("graph.histogram", r#"{"columns":["Diameter"],"fit":true}"#),
        entry("graph.boxplot", r#"{"columns":["Diameter"],"group":"Shift","showMean":false}"#),
        entry("stat.basic.descriptive", r#"{"columns":["C3"]}"#),
    ]
}

#[test]
fn writes_each_results_command_and_its_settings_one_step_to_a_line() {
    let made = recipe_from_entries("Shafts", &entries());
    assert_eq!(
        made,
        shafts(&[
            HISTOGRAM,
            r#"{"command":"graph.boxplot","settings":{"columns":["Diameter"],"group":"Shift","showMean":false}}"#,
            r#"{"command":"stat.basic.descriptive","settings":{"columns":["C3"]}}"#,
        ])
    );
    let text = recipe_text(&made);
    assert_eq!(
        text,
        [
            "{",
            r#"  "format": "statlab-recipe","#,
            r#"  "version": 2,"#,
            r#"  "name": "Shafts","#,
            r#"  "steps": ["#,
            r#"    { "command": "graph.histogram", "settings": { "columns": ["Diameter"], "fit": true } },"#,
            r#"    { "command": "graph.boxplot", "settings": { "columns": ["Diameter"], "group": "Shift", "showMean": false } },"#,
            r#"    { "command": "stat.basic.descriptive", "settings": { "columns": ["C3"] } }"#,
            "  ]",
            "}",
            "",
        ]
        .join("\n")
    );
    // Each step reads back and checks against the worksheet.
    for step in &read(&text).steps {
        assert!(matches!(check_step(step, &sheet()), StepCheck::Analysis { .. }), "{step:?}");
    }
}

#[test]
fn leaves_out_results_that_cannot_run_again() {
    let mut list = entries();
    let Js::Object(fields) = &mut list[0] else { panic!() };
    fields.retain(|(key, _)| key != "source");
    assert_eq!(recipe_from_entries("", &list[..2]).steps.len(), 1);
}

// ---- Recipe defaults -------------------------------------------------------------------------

const ANALYSES: &[(&str, &[&str])] = &[
    ("stat.basic.descriptive", &["columns"]),
    ("stat.basic.graphical-summary", &["columns"]),
    ("stat.basic.normality", &["column"]),
    ("graph.histogram", &["columns"]),
    ("graph.boxplot", &["columns"]),
    ("graph.individual-value", &["columns"]),
    ("graph.time-series", &["columns"]),
    ("graph.probability", &["columns"]),
    ("graph.distribution", &["distributions"]),
    ("graph.dotplot", &["columns"]),
    ("graph.interval", &["columns"]),
    ("graph.scatterplot", &["ys", "x"]),
    ("graph.matrix", &["columns"]),
    ("graph.bubble", &["y", "x", "size"]),
    ("graph.bar", &["bars", "categories"]),
    ("graph.pie", &["pies", "columns"]),
    ("stat.control-charts.subgroups.xbar-r", &["columns", "subgroup"]),
    ("stat.control-charts.subgroups.xbar-s", &["columns", "subgroup"]),
    ("stat.control-charts.subgroups.xbar", &["columns", "subgroup"]),
    ("stat.control-charts.subgroups.r", &["columns", "subgroup"]),
    ("stat.control-charts.subgroups.s", &["columns", "subgroup"]),
    ("stat.control-charts.individuals.i-mr", &["columns"]),
    ("stat.control-charts.individuals.i", &["columns"]),
    ("stat.control-charts.individuals.mr", &["columns"]),
    ("stat.control-charts.attributes.p", &["columns", "subgroup"]),
    ("stat.control-charts.attributes.np", &["columns", "subgroup"]),
    ("stat.control-charts.attributes.c", &["columns"]),
    ("stat.control-charts.attributes.u", &["columns", "subgroup"]),
    ("stat.quality.run-chart", &["columns"]),
    ("stat.quality.pareto", &["defects"]),
    ("stat.quality.cause-effect", &["effect", "branches"]),
    ("stat.quality.chunky-data", &["columns"]),
    ("stat.quality.capability.normal", &["columns", "subgroup"]),
    ("stat.quality.capability.summary", &["columns", "subgroup"]),
    ("assistant.msa", &["analysis"]),
    ("assistant.capability", &["analysis"]),
    ("assistant.graphs", &["analysis"]),
    ("assistant.tests", &["analysis"]),
    ("assistant.regression", &["analysis"]),
    ("assistant.doe", &["analysis"]),
    ("assistant.control-charts", &["analysis"]),
];

#[test]
fn recipe_defaults_are_settings_of_each_command_of_the_settings_shape() {
    for (id, _) in ANALYSES {
        let shape = shape_of(id).unwrap_or_else(|| panic!("{id}"));
        for (key, value) in recipe_defaults(id) {
            let field = shape.fields().iter().find(|(field, _)| *field == key).unwrap_or_else(|| panic!("{id}: {key}"));
            assert!(field.1.read(&value, &mut |_| 0.0, &mut Vec::new(), key).is_some(), "{id}: {key}");
        }
    }
}

#[test]
fn recipe_defaults_leave_a_recipe_to_give_the_columns_and_what_no_default_could_guess() {
    for (id, required) in ANALYSES {
        let defaults = recipe_defaults(id);
        let left: Vec<&str> =
            shape_of(id).unwrap().fields().iter().map(|(key, _)| *key).filter(|key| !defaults.iter().any(|(d, _)| d == key)).collect();
        assert_eq!(left, *required, "{id}");
    }
}

#[test]
fn recipe_defaults_follow_each_charts_usual_estimate_of_sigma() {
    let sigma = |id: &str| recipe_defaults(id).into_iter().find(|(key, _)| *key == "sigma").map(|(_, value)| value);
    assert_eq!(sigma("stat.control-charts.subgroups.xbar-r"), Some(Js::String("rbar".into())));
    assert_eq!(sigma("stat.control-charts.subgroups.xbar-s"), Some(Js::String("sbar".into())));
    assert_eq!(sigma("stat.control-charts.subgroups.xbar"), Some(Js::String("pooled".into())));
    // A command without checks beyond its shape takes any settings of its shape.
    assert!(valid("graph.histogram", &js(r#"{"columns":[0],"fit":false}"#)));
}

// ---- The data a recipe brings ----------------------------------------------------------------

fn utc(y: f64, m0: f64, d: f64, hours: f64) -> Option<Value> {
    Some(Value::Number(date_utc(y, m0, d).unwrap() + hours * 3_600_000.0))
}

fn problems_of(data: &str) -> Vec<DataProblem> {
    read_recipe_data(&js(data)).expect_err("read without problems")
}

#[test]
fn makes_a_worksheet_of_typed_columns_with_null_for_a_missing_value() {
    let read = read_recipe_data(&js(r#"{"columns":[
        {"name":"Diameter","type":"numeric","values":[25.012,24.998,null,25.003]},
        {"name":" Shift ","type":"text","values":["A","B",null,"A"]},
        {"name":"Made","type":"date","values":["2026-03-01","2026-03-01 14:30","2026-03-02T06:05:09",null]}]}"#))
    .unwrap();
    let n = |x: f64| Some(Value::Number(x));
    let t = |x: &str| Some(Value::Text(x.into()));
    assert_eq!(
        read.columns,
        [
            Column { name: "Diameter".into(), kind: ColumnType::Numeric, values: vec![n(25.012), n(24.998), None, n(25.003)] },
            Column { name: "Shift".into(), kind: ColumnType::Text, values: vec![t("A"), t("B"), None, t("A")] },
            Column {
                name: "Made".into(),
                kind: ColumnType::Date,
                values: vec![
                    utc(2026.0, 2.0, 1.0, 0.0),
                    utc(2026.0, 2.0, 1.0, 14.5),
                    utc(2026.0, 2.0, 2.0, 6.0 + 5.0 / 60.0 + 9.0 / 3600.0),
                    None
                ],
            },
        ]
    );
}

#[test]
fn takes_what_can_only_mean_one_thing() {
    let read = read_recipe_data(&js(r#"{"columns":[
        {"name":"Width","type":"numeric","values":["10.5","-2e-3","",7]},
        {"name":"Operator","type":"text","values":[1,2,"","Ana"]},
        {"name":"Day","type":"date","values":["","2026-01-31"]}]}"#))
    .unwrap();
    let n = |x: f64| Some(Value::Number(x));
    let t = |x: &str| Some(Value::Text(x.into()));
    assert_eq!(read.columns[0].values, [n(10.5), n(-0.002), None, n(7.0)]);
    assert_eq!(read.columns[1].values, [t("1"), t("2"), None, t("Ana")]);
    assert_eq!(read.columns[2].values, [None, utc(2026.0, 0.0, 31.0, 0.0)]);
}

fn value(column: usize, name: &str, row: usize, expected: ColumnType) -> DataProblem {
    DataProblem::Value { column, name: name.into(), row, expected }
}

#[test]
fn names_each_value_that_does_not_fit_its_column_by_column_and_row() {
    use ColumnType::{Date, Numeric, Text};
    assert_eq!(
        problems_of(
            r#"{"columns":[
            {"name":"Width","type":"numeric","values":[10.5,"10,5","n/a",true,1e400]},
            {"name":"Day","type":"date","values":["2026-02-30","03/04/2026",45000]},
            {"name":"Shift","type":"text","values":["A",{"shift":"B"}]}]}"#
        ),
        [
            value(1, "Width", 2, Numeric),
            value(1, "Width", 3, Numeric),
            value(1, "Width", 4, Numeric),
            value(1, "Width", 5, Numeric),
            value(2, "Day", 1, Date),
            value(2, "Day", 2, Date),
            value(2, "Day", 3, Date),
            value(3, "Shift", 2, Text),
        ]
    );
}

#[test]
fn stops_listing_a_columns_values_after_a_few_and_counts_the_rest() {
    let values = vec![r#""x""#; 50].join(",");
    let problems = problems_of(&format!(r#"{{"columns":[{{"name":"Width","type":"numeric","values":[{values}]}}]}}"#));
    assert_eq!(problems.len(), 6);
    assert_eq!(problems[5], DataProblem::MoreValues { column: 1, name: "Width".into(), count: 45 });
}

#[test]
fn checks_every_columns_name_type_and_values() {
    assert_eq!(
        problems_of(
            r#"{"columns":[
            {"name":"Width","type":"numeric","values":[1]},
            {"name":"width","type":"numeric","values":[2]},
            {"name":"","type":"numeric","values":[3]},
            {"type":"text","values":["a"]},
            {"name":"Size","type":"number","values":[4]},
            {"name":"Count","type":"numeric","values":5},
            {"name":"Extra","type":"numeric","values":[6],"unit":"mm"},
            "Lot"]}"#
        ),
        [
            DataProblem::DuplicateName { column: 2, name: "width".into() },
            DataProblem::ColumnName { column: 3 },
            DataProblem::ColumnName { column: 4 },
            DataProblem::ColumnType { column: 5, name: "Size".into() },
            DataProblem::ColumnValues { column: 6, name: "Count".into() },
            DataProblem::ColumnKey { column: 7, name: "Extra".into(), key: "unit".into() },
            DataProblem::ColumnObject { column: 8 },
        ]
    );
}

#[test]
fn needs_a_list_of_columns_and_not_too_many() {
    assert_eq!(problems_of("null"), [DataProblem::DataObject]);
    assert_eq!(problems_of(r#"[{"name":"A","type":"numeric","values":[1]}]"#), [DataProblem::DataObject]);
    assert_eq!(problems_of(r#"{"columns":[]}"#), [DataProblem::NoColumns]);
    assert_eq!(problems_of(r#"{"columns":[{"name":"A","type":"numeric","values":[1]}],"rows":1}"#), [DataProblem::DataKey("rows".into())]);
    let many: Vec<String> =
        (1..=MAX_DATA_COLUMNS + 1).map(|index| format!(r#"{{"name":"C{index}","type":"numeric","values":[]}}"#)).collect();
    assert_eq!(problems_of(&format!(r#"{{"columns":[{}]}}"#, many.join(","))), [DataProblem::TooManyColumns(MAX_DATA_COLUMNS.to_string())]);
}

const STEPS: [&str; 2] = [r#"{"note":"Shape first."}"#, r#"{"command":"graph.histogram","settings":{"columns":["Diameter"]}}"#];

fn bore() -> Worksheet {
    Worksheet { columns: vec![numbers("Bore", &[1.0, 2.0, 3.0])] }
}

#[test]
fn prepares_the_steps_against_the_recipes_own_data_when_it_brings_some() {
    let made = Recipe { data: Some(js(r#"{"columns":[{"name":"Diameter","type":"numeric","values":[25,25.1]}]}"#)), ..shafts(&STEPS) };
    let prepared = prepare_recipe(&made, &bore());
    let data = Worksheet { columns: vec![numbers("Diameter", &[25.0, 25.1])] };
    assert_eq!(prepared.data.as_ref(), Some(&data));
    assert_eq!(prepared.worksheet, data);
    assert!(prepared.data_problems.is_empty());
    assert!(prepared.checks.iter().all(|check| !matches!(check, StepCheck::Bad { .. })));
    assert_eq!(prepared.counts, (1, 1, 1));
}

#[test]
fn prepares_them_against_the_worksheet_as_it_is_when_it_brings_none() {
    let prepared = prepare_recipe(&shafts(&STEPS), &bore());
    assert_eq!(prepared.data, None);
    assert_eq!(prepared.worksheet, bore());
    assert_eq!(prepared.counts, (1, 0, 1));
}

#[test]
fn says_what_is_wrong_with_its_data_and_checks_the_steps_against_nothing() {
    let made = Recipe { data: Some(js(r#"{"columns":[]}"#)), ..shafts(&STEPS) };
    let prepared = prepare_recipe(&made, &bore());
    assert_eq!(prepared.data, None);
    assert_eq!(prepared.data_problems, [DataProblem::NoColumns]);
    assert_eq!(prepared.worksheet, Worksheet::default());
}

// ---- The shapes of settings ------------------------------------------------------------------

fn subgroup() -> Shape {
    Shape::Tagged {
        key: "kind",
        variants: vec![
            ("number", Shape::Obj(vec![("kind", literal("number")), ("value", num_from(0.0, f64::INFINITY))])),
            ("column", Shape::Obj(vec![("kind", literal("column")), ("column", Shape::Column)])),
        ],
    }
}

#[test]
fn shapes_describe_each_kind_of_value() {
    let doc = |shape: Shape| shape.doc(false);
    assert_eq!(doc(Shape::Bool), "true | false");
    assert_eq!(doc(num()), "number");
    assert_eq!(doc(num_from(0.0, f64::INFINITY)), "number ≥ 0");
    assert_eq!(doc(whole(1.0, 8.0)), "whole number from 1 to 8");
    assert_eq!(doc(Shape::Percent { min: 1.0, max: 99.99 }), "percent from 1 to 99.99");
    assert_eq!(doc(Shape::Text(200)), "text");
    assert_eq!(doc(choice(&["two", "lower"])), r#""two" | "lower""#);
    assert_eq!(doc(Shape::Choice(vec![Js::Number(2.0), Js::Number(3.0)])), "2 | 3");
    assert_eq!(doc(literal("number")), r#""number""#);
    assert_eq!(doc(nullable(num())), "number | null");
    assert_eq!(doc(Shape::Column), "column name");
    assert_eq!(doc(Shape::OptionalColumn), "column name | null");
    assert_eq!(doc(columns(1, usize::MAX)), "[column name, …] (1 or more)");
    assert_eq!(doc(list(num(), 0, 8)), "[number, …] (up to 8)");
    assert_eq!(doc(columns(2, 10)), "[column name, …] (2 to 10)");
}

#[test]
fn shapes_lay_out_objects_and_their_variants_one_field_to_a_line() {
    assert_eq!(subgroup().doc(false), r#"{ "kind": "number", "value": number ≥ 0 } | { "kind": "column", "column": column name }"#);
    let shape = Shape::Obj(vec![
        ("columns", columns(1, usize::MAX)),
        ("subgroup", subgroup()),
        ("historical", Shape::Obj(vec![("mean", nullable(num()))])),
    ]);
    assert_eq!(
        shape.doc(false),
        [
            "{",
            r#"  "columns": [column name, …] (1 or more),"#,
            r#"  "subgroup": { "kind": "number", "value": number ≥ 0 } | { "kind": "column", "column": column name },"#,
            r#"  "historical": { "mean": number | null }"#,
            "}",
        ]
        .join("\n")
    );
    assert_eq!(shape.fields().iter().map(|(key, _)| *key).collect::<Vec<_>>(), ["columns", "subgroup", "historical"]);
}

fn checked() -> Shape {
    Shape::Obj(vec![
        ("columns", columns(1, usize::MAX)),
        ("tests", list(whole(1.0, 8.0), 0, 8)),
        ("sigma", choice(&["rbar", "sbar"])),
        ("subgroup", subgroup()),
    ])
}

const GOOD: &str = r#"{"columns":["Diameter"],"tests":[1,2],"sigma":"rbar","subgroup":{"kind":"number","value":5}}"#;

fn check(value: &Js) -> (Option<Js>, Vec<Problem>) {
    let mut problems = Vec::new();
    let read = checked().read(
        value,
        &mut |name| ["Diameter", "Line", "Day"].iter().position(|n| *n == name).map_or(-1.0, |i| i as f64),
        &mut problems,
        "",
    );
    (read, problems)
}

fn with(key: &str, value: &str) -> Js {
    let mut good = js(GOOD);
    let Js::Object(fields) = &mut good else { panic!() };
    match fields.iter_mut().find(|(k, _)| k == key) {
        Some(field) => field.1 = js(value),
        None => fields.push((key.into(), js(value))),
    }
    good
}

fn problem(path: &str, kind: ProblemKind, expected: Option<&str>) -> Problem {
    Problem { path: path.into(), kind, expected: expected.map(str::to_owned) }
}

#[test]
fn shapes_read_a_good_value_without_problems() {
    let (read, problems) = check(&js(GOOD));
    assert!(same(&read.unwrap(), &js(r#"{"columns":[0],"tests":[1,2],"sigma":"rbar","subgroup":{"kind":"number","value":5}}"#)));
    assert!(problems.is_empty());
}

#[test]
fn shapes_name_a_missing_field_an_unknown_one_and_a_wrong_value_by_their_path() {
    use ProblemKind::{Expected, Missing, Unknown};
    let Js::Object(mut fields) = js(GOOD) else { panic!() };
    fields.retain(|(key, _)| key != "columns");
    assert_eq!(check(&Js::Object(fields)).1, [problem("columns", Missing, Some("[column name, …] (1 or more)"))]);
    assert_eq!(check(&with("colour", r#""red""#)).1, [problem("colour", Unknown, None)]);
    assert_eq!(check(&with("tests", "[1,9]")).1, [problem("tests[1]", Expected, Some("whole number from 1 to 8"))]);
    assert_eq!(check(&with("sigma", r#""pooled""#)).1, [problem("sigma", Expected, Some(r#""rbar" | "sbar""#))]);
    assert_eq!(check(&with("subgroup", r#"{"kind":"number","value":-1}"#)).1, [problem("subgroup.value", Expected, Some("number ≥ 0"))]);
    assert_eq!(check(&with("subgroup", r#"{"kind":"size","value":5}"#)).1, [problem("subgroup", Expected, Some(&subgroup().doc(false)))]);
    assert_eq!(check(&with("columns", "[]")).1, [problem("columns", Expected, Some("[column name, …] (1 or more)"))]);
    assert_eq!(check(&js(r#""Diameter""#)).1, [problem("", Expected, Some(&checked().doc(false)))]);
}

#[test]
fn shapes_report_every_problem_not_only_the_first() {
    let (read, problems) =
        check(&js(r#"{"columns":["Diameter"],"tests":"all","sigma":"rbar","subgroup":{"kind":"number","value":5},"extra":1}"#));
    assert_eq!(read, None);
    assert_eq!(problems.iter().map(|problem| problem.path.as_str()).collect::<Vec<_>>(), ["extra", "tests"]);
}

// ---- A file that is a recipe -----------------------------------------------------------------

#[test]
fn knows_a_recipe_with_or_without_its_format_and_an_answer_with_one_inside() {
    use statlab_data::recipe::looks_like_recipe_text;
    assert!(looks_like_recipe_text(r#"{"format":"statlab-recipe","version":2,"steps":[]}"#));
    assert!(looks_like_recipe_text(r#"{"steps":[{"note":"Hi"}]}"#));
    assert!(looks_like_recipe_text(r#"{"data":{"columns":[]}}"#));
    assert!(looks_like_recipe_text("Here it is:\n```json\n{ \"format\": \"statlab-recipe\", \"version\": 2 }\n```"));
    assert!(looks_like_recipe_text("Here it is:\n```json\n{ \"format\" :\n \"statlab-recipe\", \"steps\": [ ] }\n```"));
    // Project files, other JSON and data are left alone.
    assert!(!looks_like_recipe_text(r#"{"format":"statlab-project","version":2,"worksheet":{}}"#));
    assert!(!looks_like_recipe_text(r#"{"format":"something-else","steps":[]}"#));
    assert!(!looks_like_recipe_text("[1, 2, 3]"));
    assert!(!looks_like_recipe_text("Diameter\n25.01\n24.99\n"));
    assert!(!looks_like_recipe_text(""));
}

/// Given smoothing weights may be 0, the part that never moves, as the optimal ones can come out
/// (the settings' shape keeps them from 0 to 1).
#[test]
fn takes_smoothing_weights_of_zero() {
    let ok = |id: &str, settings: &str| statlab_data::settings::valid(id, &js(settings));
    let single = r#"{"column": 0, "optimal": false, "alpha": 0, "forecasts": 2, "origin": null}"#;
    assert!(ok("stat.time-series.single-exponential", single));
    let double = r#"{"column": 0, "optimal": false, "alpha": 0, "gamma": 0, "forecasts": 2, "origin": null}"#;
    assert!(ok("stat.time-series.double-exponential", double));
}
