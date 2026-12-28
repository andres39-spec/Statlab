//! ARIMA and Forecast with best ARIMA (P11): the Show-code Python against the Rust engine, on the
//! reference cases, seeded random series (stationary, wandering and seasonal ones, with and without a
//! constant, by both methods, differenced too often and too little, origins inside, empty cells at
//! the ends and every level) and the edges; and every result read as the app reads it, its In plain
//! words held to their rules in both languages.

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
    ("arima: the reference cases", references),
    ("arima: the reference searches for the best model", best_references),
    ("arima: 60 seeded random series", random),
    ("arima: 24 seeded random series, the best model", random_best),
    ("arima: the edges", edges),
];

const ARIMA: &str = "stat.time-series.arima";
const BEST: &str = "stat.time-series.best-arima";

/// What only the engine reports: how its own search went (the other peaks and the edge), and how near
/// two roots come to cancel.
fn own_words(rust: &mut Value) {
    if let Some(rust) = rust.as_object_mut() {
        for key in ["apart", "peaks", "rival", "edge"] {
            rust.remove(key);
        }
    }
    for model in rust.get_mut("models").and_then(Value::as_array_mut).into_iter().flatten() {
        model.as_object_mut().map(|model| model.remove("edge"));
    }
    // The Python gives the residuals' correlations alone.
    let column = |rows: &Value, key: &str| -> Value { rows.as_array().into_iter().flatten().map(|row| row[key].clone()).collect() };
    rust["acf"] = column(&rust["acf"], "r");
    rust["pacf"] = column(&rust["pacf"]["rows"], "phi");
}

/// Whether the two agree at a place where 12 digits do not hold, and why.
///
/// - The engine finishes the peak in double-double arithmetic; the Python's Newton steps end where
///   the slope is rounding, about 1e-13 of the likelihood's terms, so where the likelihood is flat the
///   estimates part by up to about 1e-8 of their own standard errors. The fits, residuals and
///   forecasts move with them, by less than that share of σ.
/// - The curvatures are the Python's differences of exact slopes with three levels of Richardson's
///   extrapolation, good to about 1e-11, where the engine differentiates twice: standard errors, t
///   and correlations within 1e-8. A p-value moves by about t² times its t's own share.
fn allowed(d: &Difference, python: &Value) -> bool {
    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return false };
    let apart = (a - b).abs();
    let share = apart / a.abs().max(b.abs());
    let sigma = python["sigma"].as_f64().unwrap_or(0.0);
    let path = d.path.trim_start_matches("result.");
    if let Some(rest) = path.strip_prefix("estimates[") {
        let Some((i, key)) = rest.split_once("].").and_then(|(i, key)| Some((i.parse::<usize>().ok()?, key))) else { return false };
        let row = &python["estimates"][i];
        return match key {
            "estimate" => row["se"].as_f64().is_some_and(|se| apart <= 1e-8 * se) || share <= 1e-9,
            "p" => share <= 1e-8 * (1.0 + row["t"].as_f64().unwrap_or(0.0).powi(2)),
            _ => share <= 1e-8,
        };
    }
    let word = path.split(['[', '.']).next().unwrap_or_default();
    match word {
        "correlations" => apart <= 1e-8,
        "acf" | "pacf" => apart <= 1e-8,
        "fits" | "residuals" | "forecasts" => apart <= 1e-8 * sigma || share <= 1e-12,
        "ljungBox" | "roots" | "ss" | "ms" | "sigma" | "variance" => share <= 1e-8,
        // The log-likelihood and the criteria can come near 0; n of their terms do not.
        "logLikelihood" | "aic" | "aicc" | "bic" | "models" => apart <= 1e-11 * python["used"].as_f64().unwrap_or(1.0),
        _ => false,
    }
}

/// Where the two results of `stat.time-series.arima` or `best-arima` part by more than their own
/// allowances; `None` for any other command. The examples' referee asks it too.
pub fn parted(command: &str, python: &Value, rust: &Value) -> Option<Vec<Difference>> {
    if ![ARIMA, BEST].contains(&command) {
        return None;
    }
    let mut rust = rust.clone();
    own_words(&mut rust);
    Some(differences(python, &rust, 12).into_iter().filter(|d| !allowed(d, python)).collect())
}

/// Whether both engines gave a result; an error if they disagree.
fn check(referee: &mut Referee, id: &str, column: Column, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(vec![column]);
    read(id, &worksheet, settings, label)?;
    match referee.both(id, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python stopped: {error}")),
        // The least squares can fall all the way to the edge where the model breaks down, with a shallow
        // low place of no meaning on the way: which of the Python's random starts and the engine's
        // spread ones stop in it is chance. The engine then says that there is no lowest point.
        (Ok(_), Err(error)) if error.to_string().contains("The sum of squares has no lowest point") => Ok(false),
        (Ok(_), Err(error)) => Err(format!("{label}: only the Rust stopped: {error}")),
        (Ok(python), Ok(rust)) => none(&parted(id, &python, &rust).unwrap_or_default(), label).map(|()| true),
    }
}

/// The engine's result read as the app reads it, its In plain words held to their rules.
fn read(id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run = analysis_run(id, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    if !matches!(json::get(Some(&status), "state"), Some(json::Js::String(state)) if state == "done") {
        return Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status)));
    }
    let status = json::to_serde(&status);
    let values = run.input["values"].as_array().cloned().unwrap_or_default();
    // Numbers past 1e15 or below 1e-6 print in scientific notation, whose signs the rules refuse.
    let ordinary = values.iter().filter_map(Value::as_f64).all(|y| y == 0.0 || (1e-6..1e12).contains(&y.abs()));
    for lang in [Lang::En, Lang::Es] {
        for key in ["plain", "details", "readings"] {
            let messages: Vec<Value> = status["result"][key].as_array().cloned().unwrap_or_default();
            let words = statlab_report::views::test_result::render(&messages, 0.0, DEFAULT_REGIONAL, lang);
            if words.is_empty() || words.iter().any(|text| text.contains('{') || text.contains('}')) {
                return Err(format!("{label}: {key}: {words:?}"));
            }
            if key == "plain" && ordinary {
                statlab_report::views::plain::check(&words, lang).map_err(|error| format!("{label}: {error}"))?;
            }
        }
    }
    Ok(())
}

/// Settings from a reference case's input or a random one: its own fields over the defaults.
fn settings(defaults: Value, input: &Value) -> Value {
    let mut out = defaults;
    for (key, value) in input.as_object().into_iter().flatten() {
        if key != "values" {
            out[key] = value.clone();
        }
    }
    out
}

fn arima_settings(input: &Value) -> Value {
    settings(
        json!({
            "column": 0, "ar": 0, "difference": 0, "ma": 0, "seasonalAr": 0, "seasonalDifference": 0, "seasonalMa": 0, "period": 1,
            "constant": true, "method": "likelihood", "start": null, "forecasts": 0, "origin": null, "confidence": 0.95, "residuals": true,
        }),
        input,
    )
}

fn best_settings(input: &Value) -> Value {
    settings(
        json!({
            "column": 0, "difference": 0, "seasonalDifference": 0, "period": 1, "mostAr": 2, "mostMa": 2, "mostSeasonalAr": 0,
            "mostSeasonalMa": 0, "mostTerms": 6, "constant": "with", "criterion": "aicc", "forecasts": 0, "origin": null,
            "confidence": 0.95, "residuals": true,
        }),
        input,
    )
}

fn series(input: &Value) -> Column {
    numeric("Series", input["values"].as_array().into_iter().flatten().map(Value::as_f64).collect())
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("arima.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        if check(referee, ARIMA, series(&case["input"]), &arima_settings(&case["input"]), label)? {
            checked += 1;
        }
    }
    super::check(checked >= 35, || format!("only {checked} reference cases were checked"))
}

fn best_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("arima.json")?;
    for case in refs["best"].as_array().ok_or("no searches")? {
        let label = case["name"].as_str().unwrap_or_default();
        let both = check(referee, BEST, series(&case["input"]), &best_settings(&case["input"]), label)?;
        super::check(both, || format!("{label}: both refused"))?;
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn whole(random: &mut impl Random, most: usize) -> usize {
    (random.next() * (most + 1) as f64).floor() as usize
}

/// A series from an ARMA(1, 1) with a seasonal term, summed d times and over its season.
struct Made {
    values: Vec<Option<f64>>,
    difference: usize,
    seasonal: usize,
    period: usize,
}

fn made(random: &mut impl Random) -> Made {
    let period = [1, 4, 6, 12][whole(random, 3)];
    let n = (15 + whole(random, 85)).max(5 * period);
    let (phi, theta) = (1.7 * random.next() - 0.85, 1.7 * random.next() - 0.85);
    let season = if period > 1 { (1.7 * random.next() - 0.85) * (1.0 - phi.abs()) } else { 0.0 };
    let early = 60;
    let mut x = vec![0.0; n + early];
    let mut before = 0.0;
    for t in period..n + early {
        let shock = normal(random);
        x[t] = phi * x[t - 1] + season * x[t - period] + shock - theta * before;
        before = shock;
    }
    let mut x = x.split_off(early);
    let difference = [0, 0, 1, 1, 2][whole(random, 4)];
    let seasonal = usize::from(period > 1 && random.next() < 0.4);
    for _ in 0..difference {
        (1..n).for_each(|t| x[t] += x[t - 1]);
    }
    if seasonal == 1 {
        (period..n).for_each(|t| x[t] += x[t - period]);
    }
    let base = [0.0, 10.0, 50.0][whole(random, 2)];
    // Written to two decimals, as a worksheet holds them.
    let mut values: Vec<Option<f64>> = x.iter().map(|v| Some(((base + v) * 100.0).round() / 100.0)).collect();
    if random.next() < 0.2 {
        values.insert(0, None);
        values.push(None);
    }
    Made { values, difference, seasonal, period }
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(19760101);
    let mut checked = 0;
    for i in 0..60 {
        let made = made(&mut random);
        let r = &mut random;
        let n = made.values.len();
        // Mostly the differences it needs, now and then one too few or one too many.
        let difference = match whole(r, 5) {
            0 => made.difference.saturating_sub(1),
            1 => made.difference + 1,
            _ => made.difference,
        };
        let season = usize::from(made.period > 1);
        let lost = difference + made.seasonal * made.period;
        let confidence = [0.95, 0.9, 0.99, 0.8][i % 4];
        let s = json!({
            "ar": whole(r, 2), "difference": difference, "ma": whole(r, 2),
            "seasonalAr": season * whole(r, 1), "seasonalDifference": made.seasonal, "seasonalMa": season * whole(r, 1),
            "period": made.period,
            "constant": difference + made.seasonal == 0 || r.next() < 0.5,
            "method": if r.next() < 0.2 { "leastSquares" } else { "likelihood" },
            "forecasts": whole(r, 8),
            "origin": if r.next() < 0.25 { Some(lost + 3 + whole(r, n - lost - 5)) } else { None },
            "confidence": confidence,
        });
        if check(referee, ARIMA, numeric("Series", made.values), &arima_settings(&s), &format!("random series {i}: {s}"))? {
            checked += 1;
        }
    }
    super::check(checked >= 45, || format!("only {checked} of 60 random series were fitted"))
}

fn random_best(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(19730901);
    let mut checked = 0;
    for i in 0..24 {
        let made = made(&mut random);
        let r = &mut random;
        let season = usize::from(made.period > 1);
        let constant = ["with", "without", "both"][whole(r, 2)];
        let criterion = ["aicc", "aic", "bic"][whole(r, 2)];
        let s = json!({
            "difference": made.difference, "seasonalDifference": made.seasonal, "period": made.period,
            "mostAr": 1 + whole(r, 1), "mostMa": 1 + whole(r, 1), "mostSeasonalAr": season * whole(r, 1), "mostSeasonalMa": season * whole(r, 1),
            "mostTerms": 2 + whole(r, 2),
            "constant": constant,
            "criterion": criterion,
            "forecasts": whole(r, 6),
        });
        if check(referee, BEST, numeric("Series", made.values), &best_settings(&s), &format!("random series {i}: {s}"))? {
            checked += 1;
        }
    }
    super::check(checked >= 22, || format!("only {checked} of 24 random searches gave a model"))
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base: Vec<f64> =
        vec![5.0, 5.9, 5.2, 4.1, 4.8, 5.6, 6.3, 5.1, 4.4, 4.9, 5.7, 5.3, 4.0, 3.9, 4.7, 5.5, 5.8, 6.1, 5.0, 4.3, 4.6, 5.2, 5.4, 4.5];
    let column = |values: Vec<f64>| numeric("Series", values.into_iter().map(Some).collect());
    let ask = |ar: usize, difference: usize, ma: usize, more: Value| {
        let mut s = arima_settings(&json!({ "ar": ar, "difference": difference, "ma": ma, "forecasts": 3 }));
        for (key, value) in more.as_object().into_iter().flatten() {
            s[key] = value.clone();
        }
        s
    };
    // Values far from 0 against their spread, and near the ends of the doubles.
    for (name, scale, shift) in [("a billion off", 1.0, 1e9), ("near 1e150", 1e150, 0.0), ("near 1e-150", 1e-150, 0.0)] {
        let values: Vec<f64> = base.iter().map(|y| shift + scale * y).collect();
        let both = check(referee, ARIMA, column(values), &ask(1, 0, 1, json!({})), name)?;
        super::check(both, || format!("{name}: both refused"))?;
    }
    // Starting values, nothing but a mean, nothing but a random walk, and a root on the unit circle.
    check(referee, ARIMA, column(base.clone()), &ask(1, 0, 1, json!({ "start": [0.5, -0.2] })), "starting values")?;
    check(referee, ARIMA, column(base.clone()), &ask(0, 0, 0, json!({})), "nothing but a mean")?;
    check(referee, ARIMA, column(base.clone()), &ask(0, 1, 0, json!({ "constant": false })), "a random walk")?;
    check(referee, ARIMA, column(base.clone()), &ask(0, 1, 1, json!({ "constant": false })), "one difference too many")?;
    // What both refuse.
    let mut refused = |id: &str, column: Column, s: &Value, label: &str| -> Result<()> {
        let both = check(referee, id, column, s, label)?;
        super::check(!both, || format!("{label}: both gave a result"))
    };
    let mut gap: Vec<Option<f64>> = base.iter().copied().map(Some).collect();
    gap[5] = None;
    refused(ARIMA, numeric("Series", gap), &ask(1, 0, 0, json!({})), "a gap")?;
    refused(ARIMA, column(vec![7.5; 12]), &ask(1, 0, 0, json!({})), "a constant series")?;
    refused(ARIMA, column((0..12).map(f64::from).collect()), &ask(1, 1, 0, json!({})), "a straight line differenced")?;
    refused(ARIMA, column(base[..4].to_vec()), &ask(1, 0, 1, json!({})), "too few values")?;
    refused(ARIMA, column(base.clone()), &ask(1, 0, 0, json!({ "origin": 25 })), "an origin past the end")?;
    refused(ARIMA, column(base.clone()), &ask(1, 0, 0, json!({ "start": [1.5] })), "a starting value past the edge")?;
    refused(ARIMA, column(base.clone()), &ask(1, 0, 1, json!({ "start": [0.5] })), "too few starting values")?;
    refused(BEST, column(vec![7.5; 12]), &best_settings(&json!({})), "a search on a constant series")
}
