//! The augmented Dickey-Fuller test (P11): the Show-code Python against the Rust engine, on the
//! reference cases, seeded random series (wandering, stationary, about a line and exploding ones, with
//! every regression, every way to choose the lagged changes and every level) and the edges; and every
//! result read as the app reads it, its In plain words held to their rules in both languages.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, differences, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("dickey-fuller: the reference cases", references),
    ("dickey-fuller: 80 seeded random series", random),
    ("dickey-fuller: the edges", edges),
];

const DICKEY_FULLER: &str = "stat.time-series.dickey-fuller";

/// The Python works the regressions by NumPy's QR in doubles where the engine takes double-double
/// arithmetic, so a t near 0 keeps fewer digits of itself: t values within 1e-10, and the p-values,
/// which move by about t² times their t's share, within that. The critical values hold all 12 digits.
fn allowed(d: &Difference) -> bool {
    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return false };
    let apart = (a - b).abs();
    let share = apart / a.abs().max(b.abs());
    let word = d.path.rsplit('.').next().unwrap_or_default();
    match word {
        "t" | "tau" => apart <= 1e-10 || share <= 1e-10,
        "p" => share <= 1e-8,
        "estimate" | "se" => share <= 1e-10,
        "sigma" => share <= 1e-11,
        "aic" | "bic" => apart <= 1e-9,
        _ => false,
    }
}

/// What is left of the differences once the test's own allowances are made (the examples' referee
/// takes them too). The charts' series and correlograms are not in the Python: the correlograms' own
/// referee holds them.
pub fn slack(command: &str, found: Vec<Difference>) -> Vec<Difference> {
    if command != DICKEY_FULLER {
        return found;
    }
    let drawn = |d: &Difference| d.python.is_null() && ["result.series", "result.changes"].contains(&d.path.as_str());
    found.into_iter().filter(|d| !drawn(d) && !allowed(d)).collect()
}

fn check(referee: &mut Referee, column: Column, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(vec![column]);
    read(&worksheet, settings, label)?;
    match referee.both(DICKEY_FULLER, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python stopped: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: only the Rust stopped: {error}")),
        (Ok(python), Ok(rust)) => none(&slack(DICKEY_FULLER, differences(&python, &rust, 12)), label).map(|()| true),
    }
}

/// The engine's result read as the app reads it, its In plain words held to their rules.
fn read(worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run = analysis_run(DICKEY_FULLER, worksheet, settings, DEFAULT_REGIONAL, &natural_compare)
        .map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    if !matches!(json::get(Some(&status), "state"), Some(json::Js::String(state)) if state == "done") {
        return Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status)));
    }
    let status = json::to_serde(&status);
    for lang in [Lang::En, Lang::Es] {
        for key in ["plain", "details", "readings"] {
            let messages: Vec<Value> = status["result"][key].as_array().cloned().unwrap_or_default();
            let words = statlab_report::views::test_result::render(&messages, 0.0, DEFAULT_REGIONAL, lang);
            if words.is_empty() || words.iter().any(|text| text.contains('{') || text.contains('}')) {
                return Err(format!("{label}: {key}: {words:?}"));
            }
            if key == "plain" {
                statlab_report::views::plain::check(&words, lang).map_err(|error| format!("{label}: {error}"))?;
            }
        }
    }
    Ok(())
}

fn settings(input: &Value) -> Value {
    let mut out = json!({ "column": 0, "terms": "constant", "choice": "aic", "lags": null, "difference": 0, "alpha": 0.05 });
    for (key, value) in input.as_object().into_iter().flatten() {
        if key != "values" {
            out[key] = value.clone();
        }
    }
    out
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("dickey-fuller.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let values = case["input"]["values"].as_array().into_iter().flatten().map(Value::as_f64).collect();
        if check(referee, numeric("Series", values), &settings(&case["input"]), label)? {
            checked += 1;
        }
    }
    super::check(checked >= 30, || format!("only {checked} reference cases were checked"))
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn whole(random: &mut impl Random, most: usize) -> usize {
    (random.next() * (most + 1) as f64).floor() as usize
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(19790601);
    let mut checked = 0;
    for i in 0..80 {
        let r = &mut random;
        let n = 12 + whole(r, 150);
        let pull = [0.3, 0.8, 0.95, 1.0, 1.02, -0.4][i % 6];
        let slope = if whole(r, 2) == 0 { 0.1 * normal(r) } else { 0.0 };
        let base = [0.0, 20.0, 1000.0][whole(r, 2)];
        let mut x = 0.0;
        let mut values: Vec<Option<f64>> = (0..n)
            .map(|t| {
                x = pull * x + normal(r);
                Some(((base + slope * t as f64 + x) * 100.0).round() / 100.0)
            })
            .collect();
        if i % 9 == 4 {
            values.insert(0, None);
            values.push(None);
        }
        let choice = ["aic", "bic", "t", "given"][whole(r, 3)];
        let terms = ["none", "constant", "trend", "quadratic"][whole(r, 3)];
        let alpha = [0.05, 0.01, 0.1, 0.025][whole(r, 3)];
        let s = settings(&json!({
            "terms": terms,
            "choice": choice,
            "lags": if choice == "given" || r.next() < 0.3 { Some(whole(r, 4)) } else { None },
            "difference": if n > 20 { whole(r, 2) } else { 0 },
            "alpha": alpha,
        }));
        if check(referee, numeric("Series", values), &s, &format!("random series {i}: {s}"))? {
            checked += 1;
        }
    }
    super::check(checked >= 70, || format!("only {checked} of 80 random series were tested"))
}

fn edges(referee: &mut Referee) -> Result<()> {
    let column = |values: Vec<f64>| numeric("Series", values.into_iter().map(Some).collect());
    let base: Vec<f64> = vec![5.0, 5.9, 5.2, 4.1, 4.8, 5.6, 6.3, 5.1, 4.4, 4.9, 5.7, 5.3, 4.0, 3.9, 4.7, 5.5, 5.8, 6.1, 5.0, 4.3];
    let ask = |more: Value| settings(&more);
    for (name, scale, shift) in [("a billion off", 1.0, 1e9), ("near 1e150", 1e150, 0.0), ("near 1e-150", 1e-150, 0.0)] {
        let values: Vec<f64> = base.iter().map(|y| shift + scale * y).collect();
        let both = check(referee, column(values), &ask(json!({})), name)?;
        super::check(both, || format!("{name}: both refused"))?;
    }
    check(referee, column(base[..10].to_vec()), &ask(json!({ "terms": "quadratic" })), "the fewest values")?;
    let mut refused = |column: Column, s: &Value, label: &str| -> Result<()> {
        let both = check(referee, column, s, label)?;
        super::check(!both, || format!("{label}: both gave a result"))
    };
    let mut gap: Vec<Option<f64>> = base.iter().copied().map(Some).collect();
    gap[5] = None;
    refused(numeric("Series", gap), &ask(json!({})), "a gap")?;
    refused(column(base[..9].to_vec()), &ask(json!({})), "too few values")?;
    refused(column((0..20).map(f64::from).collect()), &ask(json!({})), "a straight line")?;
    refused(column(vec![3.5; 20]), &ask(json!({})), "a constant series")?;
    refused(column(base.clone()), &ask(json!({ "choice": "given", "lags": 9 })), "too many lagged changes")
}
