//! The Assistant's report cards (P10) from the worksheet to the words, through the builders, the
//! engine and the reader as the app runs them: every finding is said in both languages by the plain
//! words' rules, and good data, simulated by the thousand, rarely get a Caution. The Learn article
//! (`content/learn/<lang>/assistant-report-cards.md`) states the rates this measures.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::assistant::area_of;
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::json::{from_serde, to_serde};
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Worksheet;
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

use crate::referee::assistant as sets;
use crate::referee::{numbers, sheet, texts};

/// A card's result as its report reads it, and the engine's checks; the error if it is refused.
fn card(worksheet: &Worksheet, step: &Value) -> Result<(Value, Vec<Value>), String> {
    let (id, settings) = match check_step(&from_serde(step), worksheet) {
        StepCheck::Analysis { id, settings, .. } => (id, to_serde(&settings)),
        other => panic!("{step}: {other:?}"),
    };
    let run = analysis_run(&id, worksheet, &settings, DEFAULT_REGIONAL, &natural_compare)?;
    let output = statlab_engine::run(&run.command, &json::stringify(&from_serde(&run.input))).map_err(|error| error.to_string())?;
    let status = to_serde(&run.finished_status(Some(&json::parse(&output).unwrap())));
    assert_eq!(status["state"], "done", "{step}: {output}");
    let output: Value = serde_json::from_str(&output).unwrap();
    Ok((status["result"].clone(), output["checks"].as_array().unwrap().clone()))
}

fn word<'a>(check: &'a Value, key: &str) -> &'a str {
    check[key].as_str().unwrap_or_default()
}

#[test]
fn every_seeded_card_is_said_in_plain_words_in_both_languages() {
    let all = [
        sets::comparisons_sets(),
        sets::capability_sets(),
        sets::control_charts_sets(),
        sets::measurement_sets(),
        sets::regressions_sets(),
        sets::experiments_sets(),
        sets::graphs_sets(),
        sets::edges_sets(),
    ];
    let mut failures = std::collections::BTreeSet::new();
    let mut found = std::collections::BTreeSet::new();
    for (label, worksheet, step) in all.iter().flatten() {
        let Ok((result, checks)) = card(worksheet, step) else { continue };
        found.extend(checks.iter().map(|each| format!("{} {} {}", word(each, "id"), word(each, "verdict"), word(each, "case"))));
        for lang in [Lang::En, Lang::Es] {
            let written = |key: &str| {
                let messages = result[key].as_array().cloned().unwrap_or_default();
                render(&messages, 0.0, DEFAULT_REGIONAL, lang)
            };
            let plain = written("plain");
            assert!(!plain.is_empty() && !written("details").is_empty(), "{label}: a card without its two explanations");
            if let Err(error) = check(&plain, lang) {
                failures.insert(format!("{} {error}", step["analysis"]["command"]).chars().take(400).collect::<String>());
            }
            for text in plain.iter().chain(&written("details")).chain(&written("readings")) {
                if text.contains('{') || text.contains("plainCard") || text.contains("cardNum") {
                    failures.insert(format!("{label}: unfilled: {text}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.into_iter().collect::<Vec<_>>().join("\n"));
    println!("{} findings:\n{}", found.len(), found.into_iter().collect::<Vec<_>>().join("\n"));
}

/// `n` independent normal values about `mean`, by Box and Muller's method on the seeded generator,
/// recorded to 3 decimals.
fn normal(random: &mut impl Random, n: usize, mean: f64, sd: f64) -> Vec<f64> {
    (0..n)
        .map(|_| {
            let (u, v) = (1.0 - random.next(), random.next());
            let z = (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos();
            ((mean + sd * z) * 1000.0).round() / 1000.0
        })
        .collect()
}

fn step(command: &str, settings: Value, more: Value) -> Value {
    let mut out = json!({ "analysis": { "command": command, "settings": settings } });
    out.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    json!({ "command": area_of(command), "settings": out })
}

/// A study done as it should be, of data with nothing wrong.
fn good(kind: &str, random: &mut impl Random) -> (Worksheet, Value) {
    match kind {
        "two samples" => (
            sheet(vec![numbers("A", &normal(random, 25, 20.0, 1.0)), numbers("B", &normal(random, 25, 20.5, 1.0))]),
            step("stat.basic.two-t", json!({ "first": "A", "second": "B" }), json!({ "difference": 1, "inOrder": true })),
        ),
        "three groups" => (
            sheet(["A", "B", "C"].map(|name| numbers(name, &normal(random, 25, 20.0, 1.0))).to_vec()),
            step("stat.anova.one-way", json!({ "columns": ["A", "B", "C"] }), json!({ "difference": 1.2, "inOrder": true })),
        ),
        "capability" => (
            sheet(vec![numbers("Diameter", &normal(random, 125, 25.0, 0.01))]),
            step(
                "stat.quality.capability.normal",
                json!({ "columns": ["Diameter"], "subgroup": { "kind": "number", "value": 5 }, "lsl": 24.95, "usl": 25.05 }),
                json!({}),
            ),
        ),
        "individuals chart" => (
            sheet(vec![numbers("Fill", &normal(random, 40, 500.0, 2.0))]),
            step("stat.control-charts.individuals.i-mr", json!({ "columns": ["Fill"] }), json!({})),
        ),
        "averages chart" => (
            sheet(vec![numbers("Diameter", &normal(random, 125, 25.0, 0.01))]),
            step(
                "stat.control-charts.subgroups.xbar-r",
                json!({ "columns": ["Diameter"], "subgroup": { "kind": "number", "value": 5 } }),
                json!({}),
            ),
        ),
        "gauge study" => {
            let sizes = normal(random, 10, 25.0, 0.02);
            let errors = normal(random, 60, 0.0, 0.002);
            let names: Vec<Option<&str>> = (0..60).map(|i| Some(["Ana", "Ben", "Cruz"][(i / 10) % 3])).collect();
            let parts: Vec<f64> = (0..60).map(|i| f64::from(i % 10 + 1)).collect();
            let readings: Vec<f64> = (0..60).map(|i| ((sizes[i % 10] + errors[i]) * 1000.0).round() / 1000.0).collect();
            (
                sheet(vec![numbers("Part", &parts), texts("Operator", &names), numbers("Reading", &readings)]),
                step(
                    "stat.quality.gage.crossed",
                    json!({ "part": "Part", "operator": "Operator", "column": "Reading", "lower": 24.92, "upper": 25.08 }),
                    json!({}),
                ),
            )
        }
        "regression" => {
            let (x, z, e) = (normal(random, 40, 50.0, 5.0), normal(random, 40, 10.0, 2.0), normal(random, 40, 0.0, 1.0));
            let y: Vec<f64> = (0..40).map(|i| 3.0 + 0.5 * x[i] - 0.8 * z[i] + e[i]).collect();
            (
                sheet(vec![numbers("Y", &y), numbers("X", &x), numbers("Z", &z)]),
                step("stat.regression.fit", json!({ "response": "Y", "continuous": ["X", "Z"] }), json!({ "inOrder": true })),
            )
        }
        _ => {
            let e = normal(random, 19, 0.0, 1.0);
            let level = |i: usize, k: usize| if i >= 16 { 0.0 } else { f64::from((i >> k) as u32 & 1) * 2.0 - 1.0 };
            let y: Vec<f64> = (0..19).map(|i| 50.0 + 2.0 * level(i, 0) - 1.5 * level(i, 1) + e[i]).collect();
            let factor = |k: usize| (0..19).map(|i| 100.0 + 10.0 * level(i, k)).collect::<Vec<_>>();
            (
                sheet(vec![numbers("Y", &y), numbers("A", &factor(0)), numbers("B", &factor(1)), numbers("C", &factor(2))]),
                step("stat.doe.factorial.analyze", json!({ "response": "Y", "factors": ["A", "B", "C"] }), json!({ "difference": 2.5 })),
            )
        }
    }
}

/// Findings the gate review of P10 found wrong: true of the numbers, and wrong for the study.
#[test]
fn a_card_says_what_the_study_was() {
    let found = |worksheet: &Worksheet, step: &Value, id: &str| {
        let (_, checks) = card(worksheet, step).unwrap();
        let each = checks.iter().find(|each| word(each, "id") == id).unwrap_or_else(|| panic!("no {id}: {checks:?}"));
        (word(each, "verdict").to_owned(), word(each, "case").to_owned())
    };
    let said = |verdict: &str, case: &str| (verdict.to_owned(), case.to_owned());
    // Two settings three times over with both effects and their interaction leave only pure error,
    // which the analysis of variance has no row for.
    let level = |i: usize, k: usize| f64::from((i >> k) as u32 & 1) * 2.0 - 1.0;
    let y: Vec<f64> = (0..12).map(|i| 50.0 + 2.0 * level(i, 0) - level(i, 1) + [0.3, -0.2, 0.1][i / 4] * level(i, 0)).collect();
    let factor = |k: usize| numbers(["A", "B"][k], &(0..12).map(|i| 10.0 + level(i, k)).collect::<Vec<_>>());
    let twice = sheet(vec![numbers("Y", &y), factor(0), factor(1)]);
    let analyze = step("stat.doe.factorial.analyze", json!({ "response": "Y", "factors": ["A", "B"] }), json!({}));
    assert_eq!(found(&twice, &analyze, "repeats"), said("good", "repeats"));
    // The parts of a process that uses a tenth of its tolerance are alike, whoever picks them.
    let mut random = create_random(7);
    let (sizes, errors) = (normal(&mut random, 10, 25.0, 0.01), normal(&mut random, 60, 0.0, 0.002));
    let names: Vec<Option<&str>> = (0..60).map(|i| Some(["Ana", "Ben", "Cruz"][(i / 10) % 3])).collect();
    let study = sheet(vec![
        numbers("Part", &(0..60).map(|i| f64::from(i % 10 + 1)).collect::<Vec<_>>()),
        texts("Operator", &names),
        numbers("Reading", &(0..60).map(|i| sizes[i % 10] + errors[i]).collect::<Vec<_>>()),
    ]);
    let gauge = |known: Value| {
        let settings =
            json!({ "part": "Part", "operator": "Operator", "column": "Reading", "lower": 24.8, "upper": 25.2, "historical": known });
        step("stat.quality.gage.crossed", settings, json!({}))
    };
    assert_eq!(found(&study, &gauge(Value::Null), "cover"), said("none", "narrow"));
    assert_eq!(found(&study, &gauge(json!(0.02)), "cover"), said("good", "knownSpread"));
}

/// How many cards of good data hold a Caution or a Stop. A card makes three to eight checks at once
/// on good data, each a hypothesis test at 1 in 100 or a rule luck breaks about as rarely, so
/// 2 to 7 cards in 100 caution by luck, which the card itself says.
#[test]
fn good_data_are_rarely_cautioned() {
    // Enough here to hold the rates below their bound; the article's come from 1,000 of each kind,
    // `STATLAB_SETS=1000 cargo test --release -p xtask good_data -- --nocapture`.
    let sets: usize = std::env::var("STATLAB_SETS").ok().and_then(|n| n.parse().ok()).unwrap_or(100);
    let kinds =
        ["two samples", "three groups", "capability", "individuals chart", "averages chart", "gauge study", "regression", "experiment"];
    let counted: Vec<(&str, usize, BTreeMap<String, usize>)> = std::thread::scope(|scope| {
        let handles: Vec<_> = kinds
            .iter()
            .enumerate()
            .map(|(seed, kind)| {
                scope.spawn(move || {
                    let mut random = create_random(20_270_000 + seed as u32);
                    let mut cautioned = 0;
                    let mut by_check = BTreeMap::new();
                    for _ in 0..sets {
                        let (worksheet, step) = good(kind, &mut random);
                        let (_, checks) = card(&worksheet, &step).unwrap();
                        let raised: Vec<&Value> =
                            checks.iter().filter(|each| ["caution", "stop"].contains(&word(each, "verdict"))).collect();
                        cautioned += usize::from(!raised.is_empty());
                        for each in raised {
                            *by_check
                                .entry(format!("{} {} {}", word(each, "verdict"), word(each, "id"), word(each, "case")))
                                .or_insert(0) += 1;
                        }
                    }
                    (*kind, cautioned, by_check)
                })
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });
    for (kind, cautioned, by_check) in &counted {
        println!("{kind}: {cautioned} of {sets} cards; {by_check:?}");
    }
    for (kind, cautioned, by_check) in &counted {
        assert!(*cautioned as f64 <= 0.14 * sets as f64, "{kind}: {cautioned} of {sets} good sets cautioned: {by_check:?}");
    }
}

/// Help › Examples carries a card of a comparison and one of a capability study; `--nocapture`
/// prints what they say.
#[test]
fn the_examples_have_their_report_cards() {
    use statlab_report::examples::build::example_regional;
    use statlab_report::views::{result_view, results::AnalysisResult};
    for (id, area) in [("fill-weights", "assistant.tests"), ("shaft-diameters", "assistant.capability")] {
        let example = statlab_report::examples::examples().into_iter().find(|example| example.id == id).unwrap();
        for lang in [Lang::En, Lang::Es] {
            let built = crate::build::run_example(&example, lang).unwrap();
            let entries = to_serde(&built.content.output);
            let entry =
                entries.as_array().unwrap().iter().find(|entry| entry["analysis"] == area).unwrap_or_else(|| panic!("{id}: no card"));
            let result = AnalysisResult::from_value(&entry["status"]["result"]).unwrap_or_else(|_| panic!("{id}: {}", entry["status"]));
            let view = result_view(&result, example_regional(lang), lang);
            assert!(view.tables[0].table.rows.len() >= 5, "{id}");
            println!(
                "{id} {lang:?}\n{}\n{}",
                view.plain.join("\n"),
                view.tables.iter().flat_map(|t| &t.table.rows).map(|row| row.join(" | ")).collect::<Vec<_>>().join("\n")
            );
        }
    }
}
