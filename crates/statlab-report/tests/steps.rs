//! A recipe's steps run outside the app, and the log line of a run, as v1's
//! `src/recipes/runSteps.test.ts` checked them.

use std::cell::RefCell;

use statlab_data::json::{self, Js};
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};
use statlab_report::examples::recipe_texts::recipe_log;
use statlab_report::scripts::steps::{StepRunOptions, run_steps};

fn worksheet() -> Worksheet {
    let values = [25.01, 24.99, 25.02, 25.0, 24.98].iter().map(|&x| Some(Value::Number(x))).collect();
    Worksheet { columns: vec![Column { name: "Diameter".into(), kind: ColumnType::Numeric, values }] }
}

const NOW: f64 = 1_796_292_000_000.0; // 3 December 2026, 10:00 UTC

fn checks(steps: &[&str]) -> Vec<StepCheck> {
    steps.iter().map(|step| check_step(&json::parse(step).unwrap(), &worksheet())).collect()
}

const READY: [&str; 2] = [
    r#"{"command":"graph.histogram","settings":{"columns":["diameter"]}}"#,
    r#"{"command":"stat.basic.descriptive","settings":{"columns":["Diameter"]}}"#,
];

fn natural(a: &str, b: &str) -> std::cmp::Ordering {
    a.cmp(b)
}

/// The entries of the steps, with the engine giving `answer` each time.
fn run(steps: &[StepCheck], author: Option<&str>, answer: &mut dyn FnMut(&str) -> Result<Js, String>) -> (Vec<Js>, Vec<String>) {
    let sheet = worksheet();
    let options = StepRunOptions { worksheet: &sheet, regional: DEFAULT_REGIONAL, natural: &natural, now: NOW, author };
    let made = RefCell::new(Vec::new());
    let mut next = 0;
    let mut new_id = || {
        next += 1;
        format!("e-{next}")
    };
    let mut on_entry = |entry: &Js| made.borrow_mut().push(json::text(entry.get("kind")).unwrap_or_default().to_owned());
    let mut engine = |run: &statlab_report::scripts::analyses::AnalysisRun| answer(&run.script.code);
    let (entries, _) = run_steps(steps, &options, &mut engine, &mut new_id, &mut on_entry).unwrap();
    (entries, made.into_inner())
}

fn text<'a>(entry: &'a Js, path: &[&str]) -> Option<&'a str> {
    let mut at = Some(entry);
    for key in path {
        at = at.and_then(|value| value.get(key));
    }
    json::text(at)
}

#[test]
fn makes_an_analysis_entry_for_each_step_in_order_with_its_code_source_and_title() {
    let mut scripts = Vec::new();
    let (entries, _) = run(&checks(&READY), Some("Ana"), &mut |code| {
        scripts.push(code.to_owned());
        Ok(Js::String("not a result".into()))
    });
    assert_eq!(
        entries.iter().map(|entry| text(entry, &["analysis"]).unwrap()).collect::<Vec<_>>(),
        ["graph.histogram", "stat.basic.descriptive"]
    );
    assert_eq!(
        entries.iter().map(|entry| text(entry, &["title", "en"]).unwrap()).collect::<Vec<_>>(),
        ["Histogram", "Descriptive statistics"]
    );
    assert_eq!(entries.iter().map(|entry| text(entry, &["code"]).unwrap().to_owned()).collect::<Vec<_>>(), scripts);
    assert_eq!(entries[0].get("source").and_then(|source| source.get("columns")), Some(&Js::Array(vec![Js::String("Diameter".into())])));
    assert_eq!(text(&entries[0], &["kind"]), Some("analysis"));
    assert_eq!(text(&entries[0], &["createdAt"]), Some("2026-12-03T10:00:00.000Z"));
    assert_eq!(text(&entries[0], &["author"]), Some("Ana"));
    assert_eq!((text(&entries[0], &["status", "state"]), text(&entries[0], &["status", "reason"])), (Some("failed"), Some("result")));
    assert_ne!(entries[0].get("id"), entries[1].get("id"));
}

#[test]
fn records_a_python_error_by_its_last_line_and_goes_on_with_the_next_step() {
    let mut calls = 0;
    let (entries, _) = run(&checks(&READY), None, &mut |_| {
        calls += 1;
        Err("Traceback (most recent call last):\n  File \"<exec>\", line 3\nValueError: too few values".into())
    });
    assert_eq!(calls, 2);
    assert_eq!(text(&entries[0], &["status", "reason"]), Some("python"));
    assert_eq!(text(&entries[0], &["status", "message"]), Some("ValueError: too few values"));
    assert_eq!(entries[0].get("author"), None);
}

#[test]
fn puts_each_note_where_the_recipe_has_it_signed_like_the_results_and_tells_of_each_entry() {
    let steps = checks(&[
        r#"{"note":"Shape first."}"#,
        r#"{"command":"graph.histogram","settings":{"columns":["Diameter"]}}"#,
        r#"{"note":"Then the numbers."}"#,
    ]);
    let (entries, made) = run(&steps, Some("Ana"), &mut |_| Ok(Js::Null));
    assert_eq!(entries.iter().map(|entry| text(entry, &["kind"]).unwrap()).collect::<Vec<_>>(), ["note", "analysis", "note"]);
    assert_eq!(made, ["note", "analysis", "note"]);
    assert_eq!(
        entries[0],
        json::parse(r#"{"id":"e-1","createdAt":"2026-12-03T10:00:00.000Z","author":"Ana","kind":"note","text":"Shape first."}"#).unwrap()
    );
}

#[test]
fn skips_steps_that_did_not_pass_their_check() {
    let mut steps = checks(&READY);
    steps.extend(checks(&[r#"{"command":"graph.boxplot","settings":{"columns":["Bore"]}}"#]));
    assert_eq!(run(&steps, None, &mut |_| Ok(Js::Null)).0.len(), 2);
}

#[test]
fn the_log_line_names_the_recipe_and_counts_its_steps() {
    let vars = |pairs: &[(&'static str, &str)]| pairs.iter().map(|(k, v)| (*k, (*v).to_owned())).collect::<Vec<_>>();
    let (text, given) = recipe_log("Lot check", 3, 3);
    assert_eq!(text.en, "Ran the recipe{name}: {count} steps.");
    assert_eq!(given, vars(&[("count", "3"), ("name", " “Lot check”")]));
    assert_eq!(recipe_log("", 1, 1).1, vars(&[("count", "1"), ("name", "")]));
    assert_eq!(recipe_log("X", 2, 5).1, vars(&[("ready", "2"), ("count", "5"), ("name", " “X”")]));
}
