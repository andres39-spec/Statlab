//! What automated model comparison says in every kind of outcome (P12): whole analyses, from the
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

const COMMAND: &str = "stat.predictive.model-comparison";

/// The settings with a change to them: the response first, then the continuous predictors.
fn settings(continuous: &[usize], change: Value) -> Value {
    let mut settings = json!({
        "response": 0, "classes": false, "event": null, "continuous": continuous, "categorical": [], "groups": -1,
        "candidates": ["linear", "interactions", "quadratic", "tree"], "measure": "loss", "folds": 5, "alpha": 0.05, "seed": 1,
    });
    for (key, value) in change.as_object().unwrap() {
        settings[key] = value.clone();
    }
    settings
}

/// The result of a comparison, and its texts in English after the plain words' rules have passed in
/// both languages: In plain words, then all of them.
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
        assert!(!all.contains('{') && !all.contains("NaN"), "{all}");
        if std::env::var("STATLAB_SHOW").is_ok() {
            println!("{all}\n\n{}", result["tables"]);
        }
        [plain.join("\n"), all]
    });
    let [plain, all] = en;
    (output, plain, all)
}

fn numbers(name: &str, values: impl IntoIterator<Item = Option<f64>>) -> Value {
    json!({ "name": name, "type": "numeric", "values": values.into_iter().collect::<Vec<_>>() })
}

fn words(name: &str, values: impl IntoIterator<Item = Option<&'static str>>) -> Value {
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
}

/// Two predictors from 0 to 10 and noise near normal, a sum of 12 uniform draws.
struct Data {
    x: Vec<f64>,
    z: Vec<f64>,
    noise: Vec<f64>,
}

fn data(seed: u64, n: usize) -> Data {
    let mut draws = Draws(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut uniform = || (0..n).map(|_| (draws.next() * 1000.0).round() / 100.0).collect::<Vec<f64>>();
    let (x, z) = (uniform(), uniform());
    let noise = (0..n).map(|_| (0..12).map(|_| draws.next()).sum::<f64>() - 6.0).collect();
    Data { x, z, noise }
}

fn some(values: &[f64]) -> impl Iterator<Item = Option<f64>> + '_ {
    values.iter().copied().map(Some)
}

fn rounded(v: f64) -> Option<f64> {
    Some((100.0 * v).round() / 100.0)
}

#[test]
fn a_line_is_suggested_when_the_rest_add_nothing_to_it() {
    let d = data(1, 80);
    let y = (0..80).map(|i| rounded(20.0 + 3.0 * d.x[i] - 2.0 * d.z[i] + d.noise[i]));
    let columns = json!([numbers("Force", y), numbers("Heat", some(&d.x)), numbers("Time", some(&d.z))]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "folds": 10 })));
    assert_eq!(output["candidates"][output["suggested"].as_u64().unwrap() as usize]["kind"], "linear");
    assert!(plain.contains("StatLab suggests the regression"), "{plain}");
    assert!(plain.contains("where guessing the average every time is off by"), "{plain}");
    assert!(plain.contains("Worse than the best one by more than chance would explain: the decision tree."), "{plain}");
    assert!(plain.contains("80 rows are few"), "{plain}");
    assert!(plain.contains("open Stat › Regression › Fit regression model"), "{plain}");
    assert!(all.contains("the terms “Linear”"), "{all}");
}

#[test]
fn nothing_to_find_comes_first_and_nothing_is_suggested() {
    let d = data(2, 60);
    let columns = json!([numbers("Force", some(&d.noise)), numbers("Heat", some(&d.x)), numbers("Time", some(&d.z))]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "folds": 10 })));
    assert_eq!(output["suggested"], Value::Null);
    assert!(plain.contains("None of these models is shown to do better than guessing, so StatLab suggests none of them."), "{plain}");
    assert!(plain.contains("look for better data rather than a fancier model"), "{plain}");
    assert!(!plain.contains("StatLab suggests the"), "{plain}");
    assert!(all.starts_with("No model is shown to beat guessing at the 0.05 level"), "{all}");
}

#[test]
fn a_bend_is_left_to_the_models_that_can_follow_it() {
    let d = data(3, 120);
    let mut y: Vec<Option<f64>> = (0..120).map(|i| rounded((d.x[i] - 5.0).powi(2) + 0.3 * d.z[i] + d.noise[i])).collect();
    let (mut x, mut z) = (d.x.iter().copied().map(Some).collect::<Vec<_>>(), d.z.iter().copied().map(Some).collect::<Vec<_>>());
    // Rows to predict: one inside the data, one far beyond, one that lacks a predictor; and a gap.
    y.extend([None, None, None]);
    x.extend([Some(2.0), Some(40.0), Some(3.0)]);
    z.extend([Some(4.0), Some(4.0), None]);
    x[7] = None;
    let columns = json!([numbers("Warp", y), numbers("Heat", x), numbers("Time", z)]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "candidates": ["linear", "quadratic", "tree"] })));
    assert_eq!(output["gaps"], 1);
    assert_eq!(output["candidates"][output["suggested"].as_u64().unwrap() as usize]["kind"], "quadratic");
    assert!(plain.contains("StatLab suggests the regression with pairs and curves"), "{plain}");
    assert!(plain.contains("One row was left out because it lacks some predictor"), "{plain}");
    assert!(plain.contains("That row lies outside anything the models have seen (Heat)"), "{plain}");
    assert!(plain.contains("Row 123: the model suggested has no answer for it"), "{plain}");
    assert!(all.contains("the terms “Quadratic”"), "{all}");
}

#[test]
fn classes_a_setting_parts_completely_leave_the_regressions_without_a_place() {
    let d = data(4, 60);
    let y = (0..60).map(|i| Some(if d.x[i] > 6.0 { "Fail" } else { "Pass" }));
    let columns = json!([words("Leak", y), numbers("Heat", some(&d.x)), numbers("Time", some(&d.z))]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "candidates": ["linear", "tree"] })));
    assert_eq!(output["candidates"][1]["status"], "failed");
    assert!(plain.contains("There is no place in the ranking for the regression, since it could not be fitted"), "{plain}");
    assert!(plain.contains("the predictors part the classes perfectly or nearly"), "{plain}");
    assert!(plain.contains("StatLab suggests the decision tree"), "{plain}");
    assert!(all.contains("Not ranked, since some fold left them without an answer: Regression."), "{all}");
}

#[test]
fn chances_can_help_where_the_class_named_is_no_better() {
    // A rare class whose chance climbs with the heat but never passes a half.
    let d = data(5, 600);
    let mut draws = Draws(55);
    let y: Vec<_> = d.x.iter().map(|x| Some(if draws.next() < 0.04 * x { "Fail" } else { "Pass" })).collect();
    let columns = json!([words("Leak", y), numbers("Heat", some(&d.x)), numbers("Time", some(&d.z))]);
    let (output, plain, _) =
        told(columns.clone(), settings(&[1, 2], json!({ "candidates": ["linear", "tree"], "event": "Fail", "folds": 10 })));
    assert_eq!(output["suggested"], 1);
    let error = |c: usize| output["candidates"][c]["held"]["error"].as_f64().unwrap();
    assert_eq!(plain.contains("It names the right class no more often than that"), error(1) >= error(0), "{plain}");
    assert!(error(1) >= error(0), "the case this test is for");
    assert!(plain.contains("ranked by how much chance they gave to what really happened"), "{plain}");
    // Ranked by the share wrong, nothing beats naming the commonest class.
    let by_wrong = settings(&[1, 2], json!({ "candidates": ["linear", "tree"], "measure": "wrong" }));
    let (output, plain, _) = told(columns, by_wrong);
    assert_eq!(output["suggested"], Value::Null);
    assert!(plain.contains("StatLab suggests none of them") && !plain.contains("ranked by how much chance"), "{plain}");
}

#[test]
fn a_model_that_names_the_classes_but_not_their_chances_is_not_lost() {
    // The die-casting records of the end-to-end tests: two rules, 60 rows, 5 folds of 12.
    let pressure: Vec<f64> = (0..60).map(|i| f64::from(56 + (i * 7) % 30)).collect();
    let speed: Vec<f64> = (0..60).map(|i| f64::from(22 + (i * 11) % 19) / 10.0).collect();
    let leaks = |i: usize| pressure[i] < 65.0 || (i % 2 == 1 && speed[i] > 3.4);
    let columns = json!([
        words("Leak", (0..60).map(|i| Some(if leaks(i) { "Leaks" } else { "Good" }))),
        numbers("Pressure", some(&pressure)),
        numbers("Speed", some(&speed)),
        words("Cavity", (0..60).map(|i| Some(["A", "B"][i % 2]))),
    ]);
    let asked = |measure: &str| settings(&[1, 2], json!({ "categorical": [3], "candidates": ["linear", "tree"], "measure": measure }));
    let (output, plain, all) = told(columns.clone(), asked("loss"));
    assert_eq!(output["suggested"], Value::Null);
    let named = output["byClass"].as_u64().unwrap() as usize;
    assert!(plain.contains("But in naming the class, more than luck is at work"), "{plain}");
    assert!(!plain.contains("look for better data"), "{plain}");
    assert!(all.contains("does beat guessing: it misclassifies"), "{all}");
    // Taking the advice gives the very model it named.
    let (output, plain, _) = told(columns, asked("wrong"));
    assert_eq!(output["suggested"], named);
    assert!(plain.contains("StatLab suggests"), "{plain}");
}

#[test]
fn three_classes_by_the_share_wrong_with_groups_and_every_model() {
    let d = data(6, 90);
    let of = |i: usize| ["Low", "Mid", "High"][((d.x[i] + 0.8 * d.noise[i]) / 3.4).clamp(0.0, 2.0) as usize];
    let columns = json!([
        words("Grade", (0..90).map(|i| Some(of(i)))),
        numbers("Heat", some(&d.x)),
        numbers("Time", some(&d.z)),
        numbers("Batch", (0..90).map(|i| Some((i / 5) as f64))),
    ]);
    let change =
        json!({ "candidates": ["linear", "interactions", "quadratic", "tree", "forest", "boosting"], "measure": "wrong", "groups": 3 });
    let (output, plain, all) = told(columns, settings(&[1, 2], change));
    assert_eq!(output["groups"], 18);
    assert!(output["suggested"].is_u64());
    assert!(plain.contains("The random forest averages hundreds of trees") && plain.contains("the choice gets"), "{plain}");
    assert!(all.contains("Whole groups of Batch stayed in one fold.") && all.contains("Nominal logistic regression"), "{all}");
}

#[test]
fn models_that_come_out_the_same_or_too_large_are_told() {
    // One predictor has no pairs; a level only one fold has judges no model.
    let d = data(7, 40);
    let y: Vec<_> = (0..40).map(|i| rounded(4.0 * d.x[i] + d.noise[i])).collect();
    let (_, plain, _) = told(json!([numbers("Force", y.clone()), numbers("Heat", some(&d.x))]), settings(&[1], json!({})));
    assert!(plain.contains("With these data the regression with pairs is the same model as the regression"), "{plain}");
    let shop = (0..40).map(|i| {
        Some(if i == 11 {
            "New"
        } else if i % 2 == 0 {
            "East"
        } else {
            "West"
        })
    });
    let columns = json!([numbers("Force", y), numbers("Heat", some(&d.x)), words("Shop", shop)]);
    let (output, plain, all) = told(columns, settings(&[1], json!({ "categorical": [2], "candidates": ["linear", "tree"] })));
    assert_eq!(output["candidates"][1]["status"], "ok");
    assert_eq!((&output["n"], &output["judged"]), (&json!(40), &json!(39)));
    assert!(plain.contains("StatLab suggests the regression") && plain.contains("Shop “New” came in one row only"), "{plain}");
    assert!(all.contains("One row judges no model") && all.contains("(Shop = New) judge no candidate"), "{all}");
    // Nothing left to compare: the only model asked for has no place, and the level is named once.
    let shop = (0..40).map(|i| Some(["A", "B", "C", "D", "E", "F", "G"][if i < 7 { i } else { 0 }]));
    let columns = json!([numbers("Force", some(&d.noise)), words("Shop", shop)]);
    let (_, plain, _) = told(columns, settings(&[], json!({ "categorical": [1], "candidates": ["linear"] })));
    assert_eq!(plain.matches("Shop “B”").count(), 1, "{plain}");
    assert!(plain.contains("join that category with one like it or gather more of its rows"), "{plain}");
    assert!(plain.contains("None of the models asked for could be fitted in every part"), "{plain}");
}

#[test]
fn a_model_too_sure_of_itself_is_told_of() {
    // A clear cutoff, and three rows on the wrong side of it: the boosted trees call them all but impossible.
    let d = data(8, 150);
    let y = (0..150).map(|i| Some(if (d.x[i] > 5.0) != [11, 40, 77].contains(&i) { "Fail" } else { "Pass" }));
    let columns = json!([words("Leak", y), numbers("Heat", some(&d.x)), numbers("Time", some(&d.z))]);
    let (output, plain, all) = told(columns, settings(&[1, 2], json!({ "candidates": ["linear", "boosting"] })));
    let capped: Vec<&Value> = output["candidates"].as_array().unwrap().iter().map(|c| &c["capped"]).filter(|c| c.is_object()).collect();
    assert!(!capped.is_empty(), "{output}");
    assert!(all.contains("for the class") && all.contains("with its chances as they are"), "{all}");
    assert!(all.contains("A chance below 1/(2n) = 0.00333 counts as 0.00333"), "{all}");
    let suggested = &output["candidates"][output["suggested"].as_u64().unwrap() as usize];
    assert_eq!(plain.contains("Take care with its chances"), suggested["capped"].is_object(), "{plain}");
}

#[test]
fn rows_that_repeat_ask_whether_they_share_a_batch() {
    let d = data(9, 20);
    let each = |of: &[f64]| (0..80).map(|i| Some(of[i / 4])).collect::<Vec<_>>();
    let y: Vec<_> = (0..80).map(|i| rounded(d.noise[i / 4] + 0.1 * d.x[i % 20])).collect();
    let columns = json!([
        numbers("Force", y),
        numbers("Heat", each(&d.x)),
        numbers("Time", each(&d.z)),
        numbers("Batch", (0..80).map(|i| Some((i / 4) as f64))),
    ]);
    let asked = json!({ "candidates": ["linear", "tree"] });
    let (output, plain, _) = told(columns.clone(), settings(&[1, 2], asked.clone()));
    assert_eq!(output["repeats"], 80);
    assert!(plain.contains("Are they pieces of one batch?"), "{plain}");
    // The batches named, the question goes, and so does what the tree had learned by heart.
    let mut grouped = settings(&[1, 2], asked);
    grouped["groups"] = json!(3);
    let (output, plain, all) = told(columns, grouped);
    assert!(!plain.contains("pieces of one batch"), "{plain}");
    assert_eq!((&output["suggested"], &output["units"]), (&Value::Null, &json!(20)));
    assert!(all.contains("within each of the 20 groups"), "{all}");
}
