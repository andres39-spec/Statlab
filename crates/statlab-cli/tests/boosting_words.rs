//! What gradient boosting says where a confident word would mislead (P12): whole analyses, from the
//! worksheet to In plain words, in both languages. Here because this crate has both the engine and
//! the views.

#[path = "../../statlab-report/tests/common/mod.rs"]
mod common;

use common::{build, checks, read, sheet};
use serde_json::{Value, json};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::i18n::Lang;
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

const COMMAND: &str = "stat.predictive.gradient-boosting";

/// The settings with a change to them: the response first, then the continuous predictors.
fn settings(continuous: &[usize], change: Value) -> Value {
    let mut settings = json!({
        "response": 0, "classes": false, "event": null, "continuous": continuous, "categorical": [], "groups": -1, "trees": 100,
        "rate": 0.1, "limit": "depth", "size": 3, "minLeaf": 5, "sample": 0.5, "tries": null, "choose": true, "validation": "auto",
        "folds": 5, "share": 0.3, "prior": "data", "seed": 1,
    });
    for (key, value) in change.as_object().unwrap() {
        settings[key] = value.clone();
    }
    settings
}

/// What the engine gave, then In plain words and all the texts in English, after the plain words' rules
/// have passed in both languages.
fn told(columns: Value, settings: Value) -> (Value, String, String) {
    let run = build(COMMAND, &sheet(json!({ "columns": columns })), settings);
    let engine = &run["rust"];
    let output = statlab_engine::run(engine["command"].as_str().unwrap(), &engine["input"].to_string()).unwrap();
    let output: Value = serde_json::from_str(&output).unwrap();
    let result = read(COMMAND, &run["meta"], &output).unwrap_or_else(|| panic!("no result from {output}"));
    assert!(checks(&result));
    let [en, _] = [Lang::En, Lang::Es].map(|lang| {
        let texts = |key: &str| render(result[key].as_array().unwrap(), result["decimals"].as_f64().unwrap(), DEFAULT_REGIONAL, lang);
        let plain = texts("plain");
        check(&plain, lang).unwrap_or_else(|error| panic!("{error}\n{plain:#?}"));
        let all = [texts("readings"), plain.clone(), texts("details")].concat().join("\n");
        assert!(!all.replace("F_{m−1}", "").contains('{') && !all.contains("NaN"), "{all}");
        if std::env::var("STATLAB_SHOW").is_ok() {
            println!("{all}\n");
        }
        [plain.join("\n"), all]
    });
    let [plain, all] = en;
    (output, plain, all)
}

fn numbers(name: &str, values: impl IntoIterator<Item = f64>) -> Value {
    json!({ "name": name, "type": "numeric", "values": values.into_iter().map(|v| (1000.0 * v).round() / 1000.0).collect::<Vec<_>>() })
}

fn words(name: &str, values: impl IntoIterator<Item = &'static str>) -> Value {
    json!({ "name": name, "type": "text", "values": values.into_iter().collect::<Vec<_>>() })
}

/// Seeded uniform draws (xorshift64).
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    /// Between −1 and 1.
    fn uniform(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| 2.0 * self.next() - 1.0).collect()
    }

    fn noise(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| (0..12).map(|_| self.next()).sum::<f64>() - 6.0).collect()
    }
}

fn draws(seed: u64) -> Draws {
    Draws(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

#[test]
fn a_pair_is_to_be_set_together_only_when_it_works_together() {
    let n = 200;
    let mut of = draws(1);
    let (a, b, e) = (of.uniform(n), of.uniform(n), of.noise(n));
    let columns = |y: Vec<f64>| json!([numbers("Force", y), numbers("Heat", a.clone()), numbers("Time", b.clone())]);
    // What one does turns round with the other.
    let (output, plain, all) = told(columns((0..n).map(|i| 3.0 * a[i] * b[i] + 0.4 * e[i]).collect()), settings(&[1, 2], json!({})));
    assert_eq!(output["pair"]["alone"]["together"], true);
    assert!(plain.contains("So set the two together, not one at a time."), "{plain}");
    assert!(all.contains("work together: trees that can only add effects up do worse"), "{all}");
    // Chances whose logarithm of the odds only adds the two up: the trees find a joint part all the same.
    let mut asked = 0;
    for seed in 2..12 {
        let mut of = draws(seed);
        let (a, b) = (of.uniform(n), of.uniform(n));
        let y = (0..n).map(|i| if of.next() < 1.0 / (1.0 + (-3.0 * (a[i] + b[i])).exp()) { "Pass" } else { "Fail" });
        let columns = json!([words("Leak", y.collect::<Vec<_>>()), numbers("Heat", a.clone()), numbers("Time", b.clone())]);
        let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "folds": 3 })));
        assert!(!plain.contains("set the two together"), "{seed}: {plain}");
        if output["pair"]["alone"].is_object() {
            asked += 1;
            assert!(plain.contains("these data do not show that the two work together"), "{seed}: {plain}");
            assert!(all.contains("It is not shown that"), "{seed}: {all}");
        }
    }
    assert!(asked > 2, "a joint part of 5% or more in {asked} of 10");
    // With the number of trees given, the question is not asked, and nothing is told to do.
    let given = settings(&[1, 2], json!({ "choose": false }));
    let (_, plain, _) = told(columns((0..n).map(|i| 3.0 * a[i] * b[i] + 0.4 * e[i]).collect()), given);
    assert!(plain.contains("take it as a question to ask in a trial") && !plain.contains("set the two together"), "{plain}");
}

#[test]
fn batches_that_share_their_luck_are_not_sold_as_a_model() {
    // 20 batches of 10 parts, each with a luck of its own that nothing recorded explains.
    let mut of = draws(3);
    let (a, b, luck, e) = (of.uniform(20), of.uniform(20), of.noise(20), of.noise(200));
    let every = |of: &[f64]| (0..200).map(|i| of[i / 10]).collect::<Vec<_>>();
    let y: Vec<f64> = (0..200).map(|i| luck[i / 10] + 0.2 * e[i]).collect();
    let columns = json!([
        numbers("Force", y),
        numbers("Heat", every(&a)),
        numbers("Time", every(&b)),
        numbers("Batch", (0..200).map(|i| (i / 10) as f64)),
    ]);
    // Without the batches the rows held out are near copies of those learned from: it asks.
    let (output, plain, _) = told(columns.clone(), settings(&[1, 2], json!({})));
    assert_eq!(output["repeats"], 200);
    assert!(plain.contains("Are they pieces of one batch?"), "{plain}");
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "groups": 3 })));
    assert_eq!((&output["held"]["beats"], &output["repeats"]), (&json!(false), &json!(0)));
    assert!(!plain.contains("one batch") && plain.starts_with("Gradient boosting builds"), "{plain}");
    assert!(all.contains("The rows of one group of Batch share their luck"), "{all}");
}

#[test]
fn a_bound_on_the_loss_is_told_and_beats_nothing_by_itself() {
    let n = 150;
    let mut of = draws(4);
    let (a, b) = (of.uniform(n), of.uniform(n));
    let y = (0..n).map(|i| if (a[i] > 0.0) != [11, 40, 77].contains(&i) { "Pass" } else { "Fail" });
    let columns = json!([words("Leak", y.collect::<Vec<_>>()), numbers("Heat", a.clone()), numbers("Time", b.clone())]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "minLeaf": 1, "sample": 1.0, "rate": 0.3, "choose": false })));
    let capped = &output["held"]["capped"];
    assert!(capped["rows"].as_u64().unwrap() > 0, "{output}");
    assert!(all.contains("counts as 0.00333") && all.contains("with the chances as they are, the log loss is"), "{all}");
    let beats = output["held"]["beats"] == json!(true);
    assert_eq!(plain.contains("Take care with its chances"), beats, "{plain}");
    assert_eq!(plain.contains("StatLab limits how much one such miss can count"), !beats, "{plain}");
}
