//! Main effects and interaction plots against scripts/references/factorPlots.py, which works every
//! mean out in exact fractions, and the spreads, effects and departures from those means (and checks
//! the Learn articles' spot welding numbers): each value within a few units in its last place, or 1e-15 for values near 0, and the
//! values near 10¹⁵ exactly.

use serde_json::{Value, json};
use statlab_engine::run;

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/factor-plots.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn agree(actual: &Value, expected: &Value, path: &str, exact: bool) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            let slack = if exact { 0.0 } else { 6e-16 * e.abs() + 1e-15 };
            assert!((a - e).abs() <= slack, "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), exact);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {a:?} against {e:?}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), exact);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}

fn plot(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// The expected output of one command: the other command's part left out.
fn expected_for(expected: &Value, drop: &str) -> Value {
    let responses: Vec<Value> = expected
        .as_array()
        .unwrap()
        .iter()
        .map(|response| {
            let mut response = response.clone();
            response.as_object_mut().unwrap().remove(drop);
            response
        })
        .collect();
    json!({ "responses": responses })
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references();
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let dataset = case["dataset"].as_str().unwrap();
        let input = &refs["datasets"][dataset];
        let exact = dataset == "large";
        let main = plot("stat.anova.main-effects", input).unwrap();
        agree(&main, &expected_for(&case["expected"], "pairs"), &format!("{name}, main effects"), exact);
        if input["factors"].as_array().unwrap().len() >= 2 {
            let pairs = plot("stat.anova.interaction", input).unwrap();
            agree(&pairs, &expected_for(&case["expected"], "factors"), &format!("{name}, interaction"), exact);
        }
    }
}

#[test]
fn reproduce_the_learn_articles_welding_numbers() {
    let refs = references();
    let input = &refs["datasets"]["welding"];
    let main = plot("stat.anova.main-effects", input).unwrap();
    let response = &main["responses"][0];
    assert_eq!(response["mean"].as_f64().unwrap(), 5.998125);
    let means: Vec<Vec<f64>> = response["factors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|factor| factor["means"].as_array().unwrap().iter().map(|m| m.as_f64().unwrap()).collect())
        .collect();
    let printed = [[5.338, 6.659], [5.728, 6.269], [6.259, 5.738]];
    for (row, printed) in means.iter().zip(printed) {
        for (mean, printed) in row.iter().zip(printed) {
            assert!((mean - printed).abs() <= 0.0005 + 1e-12, "{mean} against {printed}");
        }
    }
    let pairs = plot("stat.anova.interaction", input).unwrap();
    let effect = pairs["responses"][0]["pairs"][0]["effect"].as_f64().unwrap();
    assert!((effect - 0.51125).abs() < 1e-15, "{effect}");
}

#[test]
fn refuse_what_the_plots_do_not_take() {
    let one = json!({ "responses": [[1.0, 2.0]], "factors": [{ "levels": 2, "of": [0, 1] }] });
    assert!(plot("stat.anova.main-effects", &one).is_ok());
    assert_eq!(plot("stat.anova.interaction", &one).unwrap_err(), "The interaction plot takes 2 to 9 factors.");
    let many = json!({ "responses": [[1.0]], "factors": vec![json!({ "levels": 1, "of": [0] }); 10] });
    assert_eq!(plot("stat.anova.main-effects", &many).unwrap_err(), "The main effects plot takes 1 to 9 factors.");
    let wide = json!({ "responses": [[1.0]], "factors": [{ "levels": 51, "of": [0] }] });
    assert_eq!(plot("stat.anova.main-effects", &wide).unwrap_err(), "A factor may have 1 to 50 levels.");
    let past = json!({ "responses": [[1.0]], "factors": [{ "levels": 2, "of": [2] }] });
    assert_eq!(plot("stat.anova.main-effects", &past).unwrap_err(), "A row names a level the factor does not have.");
    let none = json!({ "responses": [], "factors": [{ "levels": 2, "of": [0] }] });
    assert_eq!(plot("stat.anova.main-effects", &none).unwrap_err(), "There is no response.");
}

#[test]
fn give_no_means_where_no_row_is_complete() {
    let input = json!({
        "responses": [[null, 2.0, 3.0]],
        "factors": [{ "levels": 2, "of": [0, null, 1] }, { "levels": 2, "of": [1, 0, null] }],
    });
    let main = plot("stat.anova.main-effects", &input).unwrap();
    let response = &main["responses"][0];
    assert_eq!(response["N"], 0);
    assert_eq!(response["missing"], 3);
    assert_eq!(response["mean"], Value::Null);
    assert_eq!(response["factors"][0]["spread"], Value::Null);
    assert_eq!(response["balanced"], false);
    let pairs = plot("stat.anova.interaction", &input).unwrap();
    assert_eq!(pairs["responses"][0]["pairs"][0]["departure"], Value::Null);
}
