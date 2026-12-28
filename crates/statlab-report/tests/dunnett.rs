//! One-way ANOVA's comparisons with a control and with the best, and the general linear model's with a
//! control, through the report: the reader's
//! tables and readings from an engine's output, and In plain words' rules in both languages on every
//! branch they take.

use serde_json::{Value, json};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::i18n::Lang;
use statlab_report::scripts::anova::read_anova;
use statlab_report::scripts::fit_regression::read_fit_regression;
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

const NAMES: [&str; 4] = ["Current", "North", "South", "West"];

fn meta(extra: Value) -> Value {
    let mut meta = json!({ "names": NAMES, "response": "Strength", "factor": "Supplier", "decimals": 1, "level": 0.95, "equalVariances": true,
        "comparisons": [] });
    for (key, value) in extra.as_object().unwrap() {
        meta[key.as_str()] = value.clone();
    }
    meta
}

/// An engine's output around some comparisons, its analysis of variance made up.
fn output(comparison: Value) -> Value {
    let levels: Vec<Value> = [51.95, 55.5, 50.3, 55.58]
        .iter()
        .map(|mean| json!({ "N": 6, "mean": mean, "stdev": 2.7, "lower": mean - 2.3, "upper": mean + 2.3 }))
        .collect();
    json!({
        "levels": levels,
        "anova": { "DF": [3, 20, 23], "SS": [120.0, 146.0, 266.0], "MS": [40.0, 7.3], "F": 5.48, "p": 0.0065 },
        "S": 2.7, "R2": 0.45, "R2adj": 0.37, "R2pred": 0.21, "welch": null, "comparisons": [comparison],
    })
}

fn dunnett(rows: &[(usize, f64, f64)], control: usize) -> Value {
    let pairs: Vec<Value> = rows
        .iter()
        .map(|&(j, diff, p)| json!({ "i": control, "j": j, "diff": diff, "se": 1.56, "lower": diff - 3.97, "upper": diff + 3.97, "T": diff / 1.56, "p": p }))
        .collect();
    json!({ "method": "dunnett", "critical": 2.5403, "confidence": 0.98052, "pairs": pairs, "groups": null })
}

fn hsu(ends: &[(f64, f64)]) -> Value {
    let rows: Vec<Value> = ends
        .iter()
        .enumerate()
        .map(|(level, &(lower, upper))| json!({ "level": level, "diff": (lower + upper) / 2.0, "lower": lower, "upper": upper, "T": 1.0, "p": 0.2, "critical": 2.1923 }))
        .collect();
    json!({ "method": "hsu", "critical": 2.1923, "confidence": 0.9798, "pairs": [], "groups": null, "best": rows })
}

fn read(meta: &Value, output: &Value) -> Value {
    to_serde(&read_anova(&from_serde(meta), Some(&from_serde(output))).expect("a result"))
}

fn texts(result: &Value, key: &str, lang: Lang) -> Vec<String> {
    render(result[key].as_array().unwrap(), result["decimals"].as_f64().unwrap(), DEFAULT_REGIONAL, lang)
}

fn holds(meta: &Value, output: &Value, says: &str) {
    let result = read(meta, output);
    for lang in [Lang::En, Lang::Es] {
        let plain = texts(&result, "plain", lang);
        check(&plain, lang).unwrap_or_else(|error| panic!("{says}: {error}\n{plain:#?}"));
        for key in ["readings", "details", "plain"] {
            let all = texts(&result, key, lang).join("\n");
            assert!(!all.contains('{') && !all.contains("null"), "{all}");
        }
    }
    let plain = texts(&result, "plain", Lang::En).join("\n");
    assert!(plain.contains(says), "{says}\nin\n{plain}");
}

#[test]
fn dunnetts_branches() {
    let none = [(1, 3.55, 0.086), (2, -1.65, 0.596), (3, 3.63, 0.078)];
    let above = [(1, 5.55, 0.004), (2, -1.65, 0.596), (3, 5.63, 0.003)];
    let below = [(1, -5.55, 0.004), (2, -1.65, 0.596), (3, -5.63, 0.003)];
    let both = [(1, 5.55, 0.004), (2, -6.65, 0.001), (3, 1.63, 0.6)];
    let one = [(1, 5.55, 0.004), (2, -1.65, 0.596), (3, 1.63, 0.6)];
    let under = [(1, 1.55, 0.7), (2, -6.65, 0.001), (3, 1.63, 0.6)];
    for (way, rows, says) in [
        ("not-equal", none, "there is no sign that any group's true average differs"),
        ("not-equal", above, "a different true average: North and West. All of those averaged higher than Current."),
        ("not-equal", below, "All of those averaged lower than Current."),
        ("not-equal", both, "Of those, North averaged higher than Current and South lower."),
        ("not-equal", one, "a higher true average: North."),
        ("not-equal", under, "a lower true average: South."),
        ("greater", none, "no sign that any group's true average is higher"),
        ("greater", above, "a higher true average: North and West."),
        ("less", none, "no sign that any group's true average is lower"),
        ("less", below, "a lower true average: North and West."),
    ] {
        holds(&meta(json!({ "control": 0, "alternative": way })), &output(dunnett(&rows, 0)), says);
    }
}

#[test]
fn hsus_branches() {
    for (best, ends, says) in [
        (
            "largest",
            [(-7.06, 0.0), (-3.51, 3.35), (-8.71, 0.0), (-3.35, 3.51)],
            "Any of these: North and West. The data give good reason to rule out Current and South.",
        ),
        ("largest", [(-7.06, 1.0), (-3.51, 3.35), (-8.71, 0.3), (-3.35, 3.51)], "None can be ruled out with these data."),
        (
            "largest",
            [(-7.06, 0.0), (-9.51, 0.0), (-8.71, 0.0), (0.0, 8.51)],
            "to conclude that it is West: every other group can be ruled out.",
        ),
        ("smallest", [(-1.0, 7.06), (0.0, 3.35), (-3.0, 0.4), (0.0, 3.51)], "the lowest true average? Any of these: Current and South."),
        ("smallest", [(0.0, 7.06), (0.0, 3.35), (-8.71, 0.0), (0.0, 3.51)], "to conclude that it is South"),
    ] {
        holds(&meta(json!({ "best": best })), &output(hsu(&ends)), says);
    }
}

/// The tables as a reader sees them: the control named, a bound for a one-sided comparison, and
/// each level's own critical value only when the sizes differ.
#[test]
fn tables() {
    let table = |result: &Value| -> Value { result["tables"].as_array().unwrap().last().unwrap().clone() };
    let mut bound = dunnett(&[(1, 5.55, 0.004), (2, -1.65, 0.596), (3, 5.63, 0.003)], 0);
    for pair in bound["pairs"].as_array_mut().unwrap() {
        pair["upper"] = Value::Null;
    }
    let shown = table(&read(&meta(json!({ "control": 0, "alternative": "greater" })), &output(bound)));
    assert_eq!(shown["caption"], json!({ "key": "anovaDunnettCaption", "values": { "control": "Current" } }));
    assert_eq!(shown["head"][3]["key"], "anovaLowerBoundHead");
    assert_eq!(shown["rows"][0][3], json!([5.55 - 3.97, null]));
    let mut unequal = hsu(&[(-7.06, 0.0), (-3.51, 3.35), (-8.71, 0.0), (-3.35, 3.51)]);
    assert_eq!(table(&read(&meta(json!({ "best": "largest" })), &output(unequal.clone())))["head"].as_array().unwrap().len(), 5);
    unequal["critical"] = Value::Null;
    let result = read(&meta(json!({ "best": "largest" })), &output(unequal));
    assert_eq!(table(&result)["head"].as_array().unwrap().len(), 6);
    assert_eq!(table(&result)["rows"][1][4], 2.1923);
    assert!(texts(&result, "readings", Lang::En).join("\n").contains("each level on its own critical value"));
}

/// With no spread to compare, the tables stay and the readings say why nothing is tested.
#[test]
fn nothing_to_test() {
    let mut empty = dunnett(&[(1, 1.0, 0.5), (2, 2.0, 0.5), (3, 3.0, 0.5)], 0);
    for pair in empty["pairs"].as_array_mut().unwrap() {
        for key in ["se", "lower", "upper", "T", "p"] {
            pair[key] = Value::Null;
        }
    }
    empty["critical"] = Value::Null;
    let result = read(&meta(json!({ "control": 0, "alternative": "not-equal" })), &output(empty));
    assert!(texts(&result, "readings", Lang::En).join("\n").contains("The Dunnett comparisons need at least two levels with a spread"));
}

// ---- The general linear model ----

/// The engine's output for ten strengths of three suppliers, without its comparisons.
const MODEL: &str = r#"{"n":10,"rank":3,"model":[0],"coefficients":[{"term":null,"levels":[],"coef":52.138888888888886,"se":0.3798553980882595,"t":137.2598340086624,"p":2.873882440650047e-13,"vif":null,"aliased":false},{"term":0,"levels":[0],"coef":-1.1388888888888888,"se":0.5492699981468108,"t":-2.073459123439112,"p":0.07682343203036822,"vif":1.2777777777777777,"aliased":false},{"term":0,"levels":[1],"coef":3.111111111111111,"se":0.5121969142940492,"t":6.0740528189223735,"p":0.0005038201338394476,"vif":1.2777777777777777,"aliased":false}],"s":1.1902380714238083,"rSquared":0.8431527613022275,"rSquaredAdj":0.7983392645314353,"rSquaredPred":0.6825710645402223,"press":20.069444444444443,"aicc":44.29508816738828,"bic":37.50542853936446,"regression":{"df":2.0,"ss":53.30833333333333,"ms":26.654166666666665,"f":18.814705882352943,"p":0.0015281608547980782},"terms":[{"df":2.0,"ss":53.30833333333333,"ms":26.654166666666665,"f":18.814705882352943,"p":0.0015281608547980782}],"error":{"df":7.0,"ss":9.916666666666666,"ms":1.4166666666666665,"f":null,"p":null},"lackOfFit":null,"pureError":null,"total":{"df":9.0,"ss":63.225,"ms":null,"f":null,"p":null},"equations":[{"levels":[0],"terms":[{"monomial":[],"coef":51.0}]},{"levels":[1],"terms":[{"monomial":[],"coef":55.25}]},{"levels":[2],"terms":[{"monomial":[],"coef":50.166666666666664}]}],"fits":[51.0,51.0,51.0,55.25,55.25,55.25,50.166666666666664,50.166666666666664,50.166666666666664,55.25],"residuals":[-1.0,1.0,-4.622231866529366e-31,-1.25,1.75,-0.25,-0.16666666666666666,-1.1666666666666667,1.3333333333333333,-0.25],"standardized":[-1.0289915108550531,1.0289915108550531,-4.7562373518624245e-31,-1.212678125181665,1.697749375254331,-0.24253562503633297,-0.17149858514250882,-1.200490095997562,1.3719886811400706,-0.24253562503633297],"leverage":[0.3333333333333333,0.3333333333333333,0.3333333333333333,0.25,0.25,0.25,0.3333333333333333,0.3333333333333333,0.3333333333333333,0.25],"unusual":[],"selection":null,"sequential":[{"df":2.0,"ss":53.30833333333333,"ms":26.654166666666665,"f":18.814705882352943,"p":0.0015281608547980782}],"means":[{"term":0,"means":[{"levels":[0],"mean":51.0,"se":0.6871842709362768,"lower":49.37506740763097,"upper":52.62493259236903},{"levels":[1],"mean":55.25,"se":0.5951190357119042,"lower":53.84276709557112,"upper":56.65723290442888},{"levels":[2],"mean":50.166666666666664,"se":0.6871842709362768,"lower":48.541734074297636,"upper":51.79159925903569}]}]}"#;

fn model(way: &str, comparisons: Value) -> Value {
    let meta = json!({
        "response": "Strength", "continuous": [], "ranges": [], "categorical": [{ "name": "Supplier", "levels": ["Current", "North", "South"] }],
        "terms": [[0]], "model": "main", "weights": null, "residuals": false, "selection": null, "decimals": 1, "predict": null, "level": 95.0,
        "effects": true, "means": true, "comparisons": false, "control": { "factor": 0, "level": 0, "alternative": way },
    });
    let mut output: Value = serde_json::from_str(MODEL).unwrap();
    output["dunnett"] = comparisons;
    to_serde(&read_fit_regression(&from_serde(&meta), Some(&from_serde(&output))).expect("a result"))
}

fn compared(rows: [(f64, f64); 2], ends: (bool, bool)) -> Value {
    let end = |given: bool, value: f64| if given { json!(value) } else { Value::Null };
    let pairs: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(k, &(diff, p))| {
            json!({ "i": 0, "j": k + 1, "diff": diff, "se": 0.95, "lower": end(ends.0, diff - 2.5), "upper": end(ends.1, diff + 2.5), "t": diff / 0.95, "p": p })
        })
        .collect();
    json!({ "term": 0, "factor": 0, "critical": 2.7439, "confidence": 0.9712, "exact": true, "pairs": pairs })
}

/// Every branch of the comparisons with a control in both languages, by In plain words' rules.
#[test]
fn a_models_branches() {
    let none = json!({ "term": 0, "factor": 0, "critical": null, "confidence": null, "exact": false, "pairs": [] });
    for (way, comparisons, says, details) in [
        (
            "not-equal",
            compared([(4.25, 0.004), (-0.83, 0.615)], (true, true)),
            "a higher true average: North.",
            "the critical value 2.744 of the largest |T|",
        ),
        (
            "not-equal",
            compared([(4.25, 0.004), (-3.83, 0.01)], (true, true)),
            "Of those, North averaged higher than Current and South lower.",
            "|T|",
        ),
        (
            "not-equal",
            compared([(1.25, 0.4), (-0.83, 0.615)], (true, true)),
            "there is no sign that any group's true average differs",
            "|T|",
        ),
        ("greater", compared([(4.25, 0.004), (-0.83, 0.915)], (true, false)), "a higher true average: North.", "of the largest T of"),
        (
            "less",
            compared([(4.25, 0.999), (-0.83, 0.315)], (false, true)),
            "no sign that any group's true average is lower",
            "of the largest −T of",
        ),
        ("not-equal", none, "Use the comparison of every pair instead, which works for any data.", "In this model they are not"),
    ] {
        let result = model(way, comparisons);
        for lang in [Lang::En, Lang::Es] {
            let plain = texts(&result, "plain", lang);
            check(&plain, lang).unwrap_or_else(|error| panic!("{says}: {error}\n{plain:#?}"));
            for key in ["readings", "details", "plain"] {
                let all = texts(&result, key, lang).join("\n");
                assert!(!all.contains('{') && !all.contains("null"), "{all}");
            }
        }
        let (plain, told) = (texts(&result, "plain", Lang::En).join("\n"), texts(&result, "details", Lang::En).join("\n"));
        assert!(plain.contains(says), "{says}\nin\n{plain}");
        assert!(told.contains(details), "{details}\nin\n{told}");
    }
}

/// The table names the factor and its control; with no exact answer there is a reading instead.
#[test]
fn a_models_table() {
    let caption = |result: &Value| result["tables"].as_array().unwrap().last().unwrap()["caption"].clone();
    let shown = model("greater", compared([(4.25, 0.004), (-0.83, 0.915)], (true, false)));
    assert_eq!(caption(&shown), json!({ "key": "glmDunnettCaption", "values": { "factor": "Supplier", "control": "Current" } }));
    assert_eq!(shown["tables"].as_array().unwrap().last().unwrap()["rows"][0][3], json!([1.75, null]));
    let none = model("not-equal", json!({ "term": 0, "factor": 0, "critical": null, "confidence": null, "exact": false, "pairs": [] }));
    assert_ne!(caption(&none)["key"], "glmDunnettCaption");
    assert!(texts(&none, "readings", Lang::En).join("\n").contains("Dunnett"));
}
