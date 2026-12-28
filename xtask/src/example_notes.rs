//! The examples' notes against their results, as the build writes them (v1's
//! `src/node/examples.python.test.ts`, which ran the Python engine; these run the Rust one, as
//! `cargo xtask build` does): each number a note quotes is shown by a result or is one of the
//! example's givens, and the control charts flag the points the notes explain.

use serde_json::Value;
use statlab_data::js::{number_to_string, to_fixed};
use statlab_data::json;
use statlab_report::examples::build::{BuiltExample, example_regional};
use statlab_report::examples::example::{Example, ExampleItem};
use statlab_report::examples::examples;
use statlab_report::i18n::Lang;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;

use crate::build::run_example;

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

struct Built {
    example: Example,
    output: Vec<(Lang, Vec<Value>)>,
}

fn built() -> Vec<Built> {
    examples()
        .into_iter()
        .map(|example| {
            let output = LANGS
                .into_iter()
                .map(|lang| {
                    let built: BuiltExample = run_example(&example, lang).unwrap();
                    let Value::Array(entries) = json::to_serde(&built.content.output) else { panic!("{}: no output", example.id) };
                    (lang, entries)
                })
                .collect();
            Built { example, output }
        })
        .collect()
}

/// The entries whose analysis ran, with their results.
fn done(entries: &[Value]) -> Vec<(&Value, AnalysisResult)> {
    entries
        .iter()
        .filter(|entry| entry["kind"] == "analysis" && entry["status"]["state"] == "done")
        .map(|entry| (entry, AnalysisResult::from_value(&entry["status"]["result"]).unwrap()))
        .collect()
}

fn digit(text: &[u8], at: usize) -> bool {
    text.get(at).is_some_and(u8::is_ascii_digit)
}

fn digits(text: &[u8], from: usize) -> usize {
    text[from..].iter().take_while(|c| c.is_ascii_digit()).count()
}

/// Every number a result shows (`/\d+(?:\.\d+)?/g`): its tables, its reading in words, its graphs'
/// titles and keys, in both languages.
fn shown_numbers(built: &Built) -> Vec<f64> {
    let mut numbers = Vec::new();
    for (lang, entries) in &built.output {
        for (_, result) in done(entries) {
            numbers.extend(view_numbers(&result, *lang));
        }
    }
    numbers
}

/// The numbers one result shows, in one language.
pub(crate) fn view_numbers(result: &AnalysisResult, lang: Lang) -> Vec<f64> {
    let mut numbers = Vec::new();
    let view = result_view(result, example_regional(lang), lang);
    let mut parts: Vec<&str> = Vec::new();
    for table in &view.tables {
        parts.extend(table.table.head.iter().map(String::as_str));
        parts.extend(table.table.rows.iter().flatten().map(String::as_str));
    }
    parts.extend(view.explain.iter().map(String::as_str));
    parts.extend(view.plain.iter().map(String::as_str));
    parts.extend(view.details.iter().map(String::as_str));
    for graph in &view.graphs {
        parts.push(&graph.title);
        parts.push(graph.key.as_deref().unwrap_or(""));
    }
    let text = parts.join(" ");
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if !digit(bytes, at) {
            at += 1;
            continue;
        }
        let mut end = at + digits(bytes, at);
        if bytes.get(end) == Some(&b'.') && digit(bytes, end + 1) {
            end += 1 + digits(bytes, end + 1);
        }
        numbers.push(text[at..end].parse().unwrap());
        at = end;
    }
    numbers
}

#[derive(Debug)]
pub(crate) struct Quoted {
    pub written: String,
    pub value: f64,
    pub decimals: usize,
    pub percent: bool,
}

fn word(c: Option<&u8>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

/// A note without its list numbers (`/^\d+\. /gm`) and times of day (`/\b\d{1,2}:\d{2}\b/g`).
fn cleaned(text: &str) -> String {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| {
            let bytes = line.as_bytes();
            let n = digits(bytes, 0);
            if n > 0 && line[n..].starts_with(". ") { &line[n + 2..] } else { line }
        })
        .collect();
    let text = lines.join("\n");
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut at = 0;
    while at < bytes.len() {
        if digit(bytes, at) && (at == 0 || !word(bytes.get(at - 1))) {
            let n = digits(bytes, at);
            let colon = at + n;
            if (1..=2).contains(&n) && bytes.get(colon) == Some(&b':') && digits(bytes, colon + 1) == 2 && !word(bytes.get(colon + 3)) {
                at = colon + 3;
                continue;
            }
        }
        let next = at + text[at..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&text[at..next]);
        at = next;
    }
    out
}

/// The numbers a note quotes, as written (`/(\d{1,3}(?:,\d{3})+|\d+)(\.\d+)?(%?)/g`): 0.507, 83,516,
/// 3.29%. Small whole numbers (counts, days, subgroup numbers) are left out.
pub(crate) fn quoted_numbers(text: &str) -> Vec<Quoted> {
    let text = cleaned(text);
    let bytes = text.as_bytes();
    let mut quoted = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if !digit(bytes, at) {
            at += 1;
            continue;
        }
        let run = digits(bytes, at);
        let mut end = at + run;
        let mut whole = text[at..end].to_owned();
        // The thousands form needs at most three digits before its first comma.
        if run <= 3 {
            while bytes.get(end) == Some(&b',') && digits(bytes, end + 1) >= 3 {
                whole.push_str(&text[end + 1..end + 4]);
                end += 4;
            }
        }
        let mut fraction = String::new();
        if bytes.get(end) == Some(&b'.') && digit(bytes, end + 1) {
            let n = digits(bytes, end + 1);
            fraction = text[end..end + 1 + n].to_owned();
            end += 1 + n;
        }
        let written = text[at..end].to_owned();
        let percent = bytes.get(end) == Some(&b'%');
        if percent {
            end += 1;
        }
        let value: f64 = format!("{whole}{fraction}").parse().unwrap();
        let decimals = fraction.len().saturating_sub(1);
        if decimals > 0 || percent || value >= 100.0 {
            quoted.push(Quoted { written, value, decimals, percent });
        }
        at = end;
    }
    quoted
}

/// The control charts' failing points, numbered from 1 as the charts label them, by panel.
fn failures(entries: &[Value]) -> Vec<String> {
    done(entries)
        .into_iter()
        .filter_map(|(entry, result)| {
            let AnalysisResult::ControlChart(chart) = result else { return None };
            let panels: Vec<String> = chart.rows[0]
                .panels
                .iter()
                .map(|panel| {
                    let points: Vec<String> = panel
                        .tests
                        .iter()
                        .flat_map(|test| test.points.iter().map(move |point| format!("{} ({})", point + 1, number_to_string(test.test))))
                        .collect();
                    let points = if points.is_empty() { "none".to_owned() } else { points.join(", ") };
                    format!("{}: {points}", panel.statistic)
                })
                .collect();
            Some(format!("{}: {}", entry["analysis"].as_str().unwrap_or(""), panels.join("; ")))
        })
        .collect()
}

#[test]
fn the_examples_tell_what_their_results_show() {
    for built in built() {
        let example = &built.example;
        // Every step runs, in both languages.
        let steps = example.items.iter().filter(|item| matches!(item, ExampleItem::Step { .. })).count();
        for (lang, entries) in &built.output {
            assert_eq!(entries.len(), example.items.len(), "{} ({lang:?})", example.id);
            assert_eq!(done(entries).len(), steps, "{} ({lang:?})", example.id);
        }

        // The notes quote only numbers that the results show, or the example's givens.
        let shown = shown_numbers(&built);
        let matches = |n: &Quoted| {
            example.givens.contains(&n.written.as_str())
                || shown.iter().any(|&value| {
                    let scaled: &[f64] = if n.percent { &[value, value * 100.0] } else { &[value] };
                    scaled.iter().any(|v| to_fixed(v.abs(), n.decimals) == to_fixed(n.value, n.decimals))
                })
        };
        for item in &example.items {
            let ExampleItem::Note(text) = item else { continue };
            for (lang, note) in [(Lang::En, text.en), (Lang::Es, text.es)] {
                let stray: Vec<String> = quoted_numbers(note).into_iter().filter(|n| !matches(n)).map(|n| n.written).collect();
                assert!(stray.is_empty(), "{} ({lang:?}): {stray:?} in “{}…”", example.id, note.chars().take(60).collect::<String>());
            }
        }

        // The control charts flag the special causes the notes explain.
        let expected: &[&str] = match example.id {
            "shaft-diameters" => &[
                "stat.control-charts.individuals.i-mr: i: none; mr: none",
                "stat.control-charts.subgroups.xbar-r: xbar: 19 (1); r: none",
                "stat.control-charts.subgroups.xbar: xbar: 19 (1)",
                "stat.control-charts.subgroups.r: r: none",
            ],
            "molding-defects" => &[
                "stat.control-charts.attributes.p: p: 17 (1)",
                "stat.control-charts.attributes.np: np: 17 (1)",
                "stat.control-charts.attributes.c: c: none",
                "stat.control-charts.attributes.u: u: none",
                "stat.control-charts.subgroups.xbar-s: xbar: none; s: none",
                "stat.control-charts.subgroups.s: s: none",
            ],
            "resin-strength" => &["stat.control-charts.individuals.i: i: 22 (1)", "stat.control-charts.individuals.mr: mr: 22 (1), 23 (1)"],
            "fill-weights" | "spot-welding" | "pump-noise" | "coffee-roastery" | "oxide-film" | "life-tests" | "leaky-castings" => &[],
            other => panic!("no expected special causes for {other}"),
        };
        for (lang, entries) in &built.output {
            assert_eq!(failures(entries), expected, "{} ({lang:?})", example.id);
        }
    }
}

#[test]
fn notes_are_read_as_v1_read_them() {
    let found: Vec<(String, f64, usize, bool)> =
        quoted_numbers("1. At 08:30 the mean was 0.507 mm, 83,516 ppm (3.29%) on 12 days; 1,2345 and 12345,678 and 25%.\n2. Then 7.")
            .into_iter()
            .map(|n| (n.written, n.value, n.decimals, n.percent))
            .collect();
    let expected: Vec<(String, f64, usize, bool)> = vec![
        ("0.507".into(), 0.507, 3, false),
        ("83,516".into(), 83516.0, 0, false),
        ("3.29".into(), 3.29, 2, true),
        ("1,234".into(), 1234.0, 0, false),
        ("12345".into(), 12345.0, 0, false),
        ("678".into(), 678.0, 0, false),
        ("25".into(), 25.0, 0, true),
    ];
    assert_eq!(found, expected);
    assert_eq!(cleaned("a1:30 b 1:30 12:345 9:05"), "a1:30 b  12:345 ");
}
