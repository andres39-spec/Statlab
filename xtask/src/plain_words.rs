//! Every result explains itself twice (P3a): each result of Help › Examples, run in the Rust engine
//! as `cargo xtask build` runs it, has In plain words and The details in both languages; its plain
//! words keep their rules (no symbols, no textbook words, each statistical word explained where it
//! first appears); and each decimal number they quote is one the result shows.

use serde_json::Value;
use statlab_data::json;
use statlab_report::examples::build::example_regional;
use statlab_report::examples::examples;
use statlab_report::i18n::Lang;
use statlab_report::views::plain::check;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;

use crate::build::run_example;

/// The commands whose results do not yet explain themselves twice; P3a empties it.
const PENDING: &[&str] = &[
    "graph.bar",
    "graph.boxplot",
    "graph.bubble",
    "graph.distribution",
    "graph.dotplot",
    "graph.histogram",
    "graph.individual-value",
    "graph.interval",
    "graph.matrix",
    "graph.pie",
    "graph.probability",
    "graph.scatterplot",
    "graph.time-series",
    "stat.basic.descriptive",
    "stat.basic.graphical-summary",
    "stat.basic.normality",
    "stat.control-charts.attributes.c",
    "stat.control-charts.attributes.np",
    "stat.control-charts.attributes.p",
    "stat.control-charts.attributes.u",
    "stat.control-charts.individuals.i",
    "stat.control-charts.individuals.i-mr",
    "stat.control-charts.individuals.mr",
    "stat.control-charts.subgroups.r",
    "stat.control-charts.subgroups.s",
    "stat.control-charts.subgroups.xbar",
    "stat.control-charts.subgroups.xbar-r",
    "stat.control-charts.subgroups.xbar-s",
    "stat.quality.capability.normal",
    "stat.quality.capability.summary",
    "stat.quality.cause-effect",
    "stat.quality.chunky-data",
    "stat.quality.pareto",
    "stat.quality.run-chart",
];

/// The numbers with a decimal mark in a text (`/\d+[.,]\d+/`).
fn decimals(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        if chars[at].is_ascii_digit() {
            let start = at;
            while at < chars.len() && chars[at].is_ascii_digit() {
                at += 1;
            }
            if at + 1 < chars.len() && matches!(chars[at], '.' | ',') && chars[at + 1].is_ascii_digit() {
                at += 1;
                while at < chars.len() && chars[at].is_ascii_digit() {
                    at += 1;
                }
                found.push(chars[start..at].iter().collect());
            }
        } else {
            at += 1;
        }
    }
    found
}

#[test]
fn every_result_explains_itself_twice() {
    let mut missing = Vec::new();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for example in examples() {
        for lang in [Lang::En, Lang::Es] {
            let built = run_example(&example, lang).unwrap();
            let Value::Array(entries) = json::to_serde(&built.content.output) else { panic!("{}: no output", example.id) };
            for entry in entries.iter().filter(|entry| entry["kind"] == "analysis" && entry["status"]["state"] == "done") {
                let command = entry["analysis"].as_str().unwrap_or_default().to_owned();
                let result = AnalysisResult::from_value(&entry["status"]["result"]).unwrap();
                let view = result_view(&result, example_regional(lang), lang);
                seen.insert(command.clone());
                if view.plain.is_empty() || view.details.is_empty() {
                    if !PENDING.contains(&command.as_str()) {
                        missing.push(format!("{} {command} ({lang:?})", example.id));
                    }
                    continue;
                }
                if PENDING.contains(&command.as_str()) {
                    failures.push(format!("{command} explains itself twice: take it out of PENDING"));
                }
                if let Err(error) = check(&view.plain, lang) {
                    failures.push(format!("{} {command} ({lang:?}): {error}", example.id));
                }
                let shown: String = view
                    .tables
                    .iter()
                    .flat_map(|table| table.table.rows.iter().flatten().chain(&table.table.head))
                    .chain(&view.explain)
                    .chain(&view.details)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" ");
                let shown = decimals(&shown);
                for number in view.plain.iter().flat_map(|paragraph| decimals(paragraph)) {
                    // "less than 0.001" stands for a p-value the table shows as 0.000.
                    if !shown.contains(&number) && number != "0.001" && number != "0,001" {
                        failures.push(format!("{} {command} ({lang:?}): {number} is not a number the result shows", example.id));
                    }
                }
            }
        }
    }
    for command in PENDING {
        assert!(seen.contains(*command), "{command} is in PENDING but no example runs it");
    }
    assert!(missing.is_empty(), "results without both explanations:\n{}", missing.join("\n"));
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Prints every result's two explanations: `cargo test -p xtask print_plain_words -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_plain_words() {
    let filter = std::env::var("STATLAB_PLAIN").unwrap_or_default();
    for example in examples() {
        for lang in [Lang::En, Lang::Es] {
            let built = run_example(&example, lang).unwrap();
            let Value::Array(entries) = json::to_serde(&built.content.output) else { continue };
            for entry in entries.iter().filter(|entry| entry["kind"] == "analysis" && entry["status"]["state"] == "done") {
                let command = entry["analysis"].as_str().unwrap_or_default();
                if !command.contains(&filter) {
                    continue;
                }
                let result = AnalysisResult::from_value(&entry["status"]["result"]).unwrap();
                let view = result_view(&result, example_regional(lang), lang);
                println!(
                    "==== {} {command} ({lang:?})\n-- plain\n{}\n-- details\n{}\n",
                    example.id,
                    view.plain.join("\n\n"),
                    view.explain.iter().chain(&view.details).cloned().collect::<Vec<_>>().join("\n\n")
                );
            }
        }
    }
}
