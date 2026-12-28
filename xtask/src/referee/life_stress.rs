//! Accelerated life testing, regression with life data and probit analysis (P11): the Show-code
//! Python, which climbs the likelihood on μ/σ and 1/σ in NumPy, against the Rust engine's Newton
//! steps on ln σ in double-double arithmetic, on the reference cases, seeded random tests (every
//! distribution and relation, one stress or two, units still running, found failed at a look or
//! between looks, alike units on one row, a shape given) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Difference, Referee, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("accelerated life testing: the reference cases", alt_references),
    ("accelerated life testing: 40 seeded random tests", alt_random),
    ("accelerated life testing: no failures, one stress, stresses together, far values", alt_edges),
    ("regression with life data: the reference cases with a dialog's model", regression_references),
    ("regression with life data: 40 seeded random sets", regression_random),
    ("regression with life data: an aliased predictor, a group without failures, far values", regression_edges),
    ("probit analysis: the reference cases", probit_references),
    ("probit analysis: 40 seeded random sets", probit_random),
    ("probit analysis: separation, one stress, no trend, one unit a row, far values", probit_edges),
];

const FAMILIES: [&str; 8] =
    ["weibull", "lognormal", "exponential", "loglogistic", "normal", "logistic", "smallest-extreme", "largest-extreme"];

const ACCELERATED: &str = "stat.reliability.accelerated-life";

/// What the two routes may part by beyond 12 digits, each for its reason.
///
/// A likelihood-ratio χ² is twice the difference of two log-likelihoods, each a sum of as many terms
/// as there are records and right to a few units in its last place, so it is held to 1e-11 of the
/// log-likelihood rather than of itself, and its p-value to what that moves it: dp ≈ p·dχ²/2.
///
/// A p-value or a chance far out in a tail magnifies the last place of its z by about z², which is
/// near its |ln p|, and z = estimate/SE and (y − μ)/σ carry the condition of the covariance (a
/// stress as 1/(kT), far from 0 against its range): p is held to 1e-11·(1 + |ln p|) of itself.
///
/// Everything else worked out from the two maxima, an estimate or its interval's end, is held to
/// 1e-11 of itself or, where it cancels (a constant, a location near 0, a residual), to 1e-11 of
/// the terms that cancel, `scale`.
///
/// Where a curve passes through every point, as probit's does with two stresses, its residuals and
/// their χ² are rounding alone: a residual is held to 1e-12 and a χ² of fit to 1e-20, the square of
/// what rounding leaves. Below 1e-300 SciPy's tails underflow to 0 where the engine's go on.
fn settle(found: Vec<Difference>, scale: f64, ll: f64) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            // Each condition by itself: both refuse it, each in its own words.
            if d.path.ends_with(".ownRefused") {
                return d.python.is_null() != d.rust.is_null();
            }
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let gap = (a - b).abs();
            let size = a.abs().max(b.abs());
            let ends = |keys: &[&str]| keys.iter().any(|key| d.path.ends_with(key));
            let ratio = ["shapes", "relation", "stressTest", "lackOfFit", "regression", "lr", "slopes", "groupTest"]
                .iter()
                .any(|key| d.path.ends_with(&format!(".{key}.chi")) || d.path.ends_with(&format!(".{key}.p")));
            let tail = ends(&[".p"]) || d.path.contains(".survival.") || d.path.contains(".failure.");
            let allowed = if ratio && ends(&[".chi"]) {
                1e-11 * ll.abs().max(1.0)
            } else if ratio {
                size * 1e-11 * (ll.abs().max(1.0) + size.ln().abs())
            } else if tail {
                1e-300 + size * 1e-11 * (1.0 + size.ln().abs())
            } else if ends(&[".residual"]) {
                1e-12 + size * 1e-11
            } else if ends(&["pearson.chi", "deviance.chi"]) {
                1e-20 + size * 1e-11
            } else {
                1e-11
                    * size.max(if d.path.contains(".coefficients[") || d.path.contains("ocation") || d.path.contains(".residuals.") {
                        scale
                    } else {
                        0.0
                    })
            };
            gap > allowed
        })
        .collect()
}

/// The size of the largest coefficient times its stress, which the constant cancels.
fn scale_of(python: Option<&Value>) -> f64 {
    let Some(value) = python else { return 1.0 };
    let numbers = value["coefficients"].as_array().into_iter().flatten().filter_map(|c| c["estimate"].as_f64());
    numbers.fold(1.0, |size, b| size.max(b.abs()))
}

/// What is left of the differences of one of the three commands' results past those tolerances, for
/// Help › Examples; another command's are left as they are.
pub fn slack(command: &str, python: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if ![ACCELERATED, REGRESSION, PROBIT].contains(&command) {
        return found;
    }
    settle(found, scale_of(Some(python)), python["logLikelihood"].as_f64().unwrap_or(0.0))
}

/// Runs both and compares them; whether both gave a result.
fn held(referee: &mut Referee, id: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let (python, rust) = referee.both(id, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    match (&python, &rust) {
        (Err(_), Err(_)) => return Ok(false),
        (Err(error), Ok(_)) => return Err(format!("{label}: only the Python refused it: {error}")),
        (Ok(_), Err(error)) => return Err(format!("{label}: only the Rust refused it: {error}")),
        _ => {}
    }
    let (python, rust) = (python.unwrap_or_default(), rust.unwrap_or_default());
    none(&slack(id, &python, super::differences(&python, &rust, 12)), label).map(|()| true)
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// The settings of the lives in the columns `times`, `ends` and `frequency` (−1: none).
fn lives(family: &str, frequency: i64, given: &Value, level: f64, percents: &Value, times: &Value) -> Value {
    json!({
        "times": 0, "ends": 1, "status": -1, "failed": null, "frequency": frequency, "family": family, "given": given,
        "percents": percents, "survivalAt": times, "level": level, "residuals": true,
    })
}

/// Adds fields to a settings object.
fn with(mut settings: Value, more: Value) -> Value {
    if let (Some(into), Value::Object(more)) = (settings.as_object_mut(), more) {
        into.extend(more);
    }
    settings
}

fn alt_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("accelerated-life.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut columns = vec![numeric("Hours", floats(&input["start"])), numeric("Failed by", floats(&input["end"]))];
        let frequency = if input["weights"].is_array() {
            columns.push(numeric("Units", floats(&input["weights"])));
            2
        } else {
            -1
        };
        let stresses = input["stresses"].as_array().ok_or("no stresses")?;
        let first = columns.len();
        columns.extend(stresses.iter().enumerate().map(|(k, s)| numeric(&format!("Stress {}", k + 1), floats(&s["values"]))));
        let level = input["level"].as_f64().unwrap_or(0.95);
        let second = stresses.get(1);
        let settings = with(
            lives(input["family"].as_str().unwrap_or_default(), frequency, &input["given"], level, &input["percents"], &input["times"]),
            json!({
                "stress": first, "relation": stresses[0]["relation"], "design": stresses[0]["design"],
                "stress2": if second.is_some() { json!(first + 1) } else { json!(-1) },
                "relation2": second.map_or(json!("linear"), |s| s["relation"].clone()),
                "design2": second.map_or(json!([]), |s| s["design"].clone()),
                "interaction": input["interaction"],
            }),
        );
        if !held(referee, ACCELERATED, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 10 { Err(format!("only {checked} reference cases")) } else { Ok(()) }
}

/// A standard value of a distribution's residual.
fn residual(random: &mut impl Random, family: &str) -> f64 {
    let u = (random.next() * 0.9998 + 0.0001).clamp(1e-4, 1.0 - 1e-4);
    match family {
        "lognormal" | "normal" => statlab_core::pymath::normal_inv_cdf(u),
        "loglogistic" | "logistic" => (u / (1.0 - u)).ln(),
        "largest-extreme" => -(-u.ln()).ln(),
        _ => (-(1.0 - u).ln()).ln(),
    }
}

/// A rounded number, as someone would write it.
fn written(value: f64) -> f64 {
    statlab_data::js::number(&statlab_data::js::to_precision(value, 5))
}

/// How a unit's life is known: exactly, still running at `stop`, or between two looks.
fn known(random: &mut impl Random, life: f64, stop: f64, looks: bool) -> (Option<f64>, Option<f64>) {
    if life > stop {
        return (Some(stop), None);
    }
    if !looks || random.next() < 0.5 {
        return (Some(written(life)), Some(written(life)));
    }
    let step = stop / 6.0;
    let k = (life / step).floor();
    (if k < 1.0 { None } else { Some(written(k * step)) }, Some(written((k + 1.0) * step)))
}

fn alt_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let mut fitted = 0;
    for k in 0..40 {
        let family = FAMILIES[k % 8];
        let logs = k % 8 < 4;
        let two = k % 5 == 3;
        let conditions = 2 + (random.next() * 3.0).floor() as usize + usize::from(two) * 2;
        let relation = ["arrhenius", "power", "linear", "inverse"][(k / 2) % 4];
        let sigma = 0.2 + random.next() * 0.6;
        let looks = k % 3 == 1;
        let frequent = k % 7 == 2;
        let (mut start, mut end, mut stress, mut other, mut units) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for c in 0..conditions {
            let s = [60.0, 80.0, 100.0, 120.0, 140.0, 160.0][c];
            let v = [5.0, 9.0, 7.0, 11.0, 6.0, 8.0][c];
            let n = 6 + (random.next() * 10.0).floor() as usize;
            for _ in 0..n {
                let location = 8.0 - 0.025 * (s - 60.0) - if two { 0.15 * (v - 5.0) } else { 0.0 };
                let life = location + sigma * residual(&mut random, family);
                let (life, stop) = if logs { (life.exp(), 2000.0) } else { (life, 7.6) };
                let (a, b) = known(&mut random, life, stop, looks && life > 0.0);
                start.push(a);
                end.push(b);
                // A blank cell here and there leaves its row out.
                stress.push(if random.next() < 0.03 { None } else { Some(s) });
                other.push(Some(v));
                units.push(Some(1.0 + (random.next() * 4.0).floor()));
            }
        }
        let mut columns =
            vec![numeric("Hours", start), numeric("Failed by", end), numeric("Temperature", stress), numeric("Voltage", other)];
        if frequent {
            columns.push(numeric("Units", units));
        }
        let given =
            if k % 6 == 5 && family != "exponential" { json!(if family == "weibull" { 1.0 / sigma } else { sigma }) } else { Value::Null };
        let level = [0.95, 0.9, 0.99][k % 3];
        let times = if logs { json!([500, 3000]) } else { json!([6.5, 9]) };
        let settings = with(
            lives(family, if frequent { 4 } else { -1 }, &given, level, &json!([1, 10, 50]), &times),
            json!({
                "stress": 2, "relation": relation, "design": [45, 70],
                "stress2": if two { 3 } else { -1 }, "relation2": "power", "design2": if two { json!([4, 5]) } else { json!([]) },
                "interaction": two && k % 2 == 1,
            }),
        );
        fitted += usize::from(held(referee, ACCELERATED, columns, &settings, &format!("random test {k}"))?);
    }
    if fitted < 32 { Err(format!("only {fitted} of 40 random tests were fitted")) } else { Ok(()) }
}

fn alt_edges(referee: &mut Referee) -> Result<()> {
    let id = ACCELERATED;
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let base = [1140.0, 1620.0, 2250.0, 2710.0, 3000.0, 510.0, 780.0, 1010.0, 1390.0, 2040.0, 260.0, 410.0, 540.0, 730.0, 990.0];
    let fails = [true, true, true, true, false, true, true, true, true, true, true, true, true, true, true];
    let heat: Vec<f64> = (0..15).map(|i| [85.0, 105.0, 125.0][i / 5]).collect();
    let settings = |family: &str, relation: &str, design: Value, times: Value| {
        with(
            lives(family, -1, &Value::Null, 0.95, &json!([10, 50]), &times),
            json!({ "stress": 2, "relation": relation, "design": design, "stress2": -1, "relation2": "linear", "design2": [], "interaction": false }),
        )
    };
    let columns = |scale: f64, shift: f64, stress: &[f64]| {
        let starts: Vec<f64> = base.iter().map(|t| t * scale + shift).collect();
        let ends = starts.iter().zip(fails).map(|(&t, failed)| failed.then_some(t)).collect();
        vec![numeric("Hours", some(&starts)), numeric("Failed by", ends), numeric("Heat", some(stress))]
    };
    // Every unit still running; one stress; a stress that never changes the order; times near the
    // doubles' ends and a billion off; no condition of use asked for.
    let running = vec![numeric("Hours", some(&base)), numeric("Failed by", vec![None; 15]), numeric("Heat", some(&heat))];
    let expect = [
        ("no failures", running, settings("weibull", "arrhenius", json!([55]), json!([])), false),
        ("one stress", columns(1.0, 0.0, &[85.0; 15]), settings("weibull", "arrhenius", json!([55]), json!([])), false),
        ("times near 1e150", columns(1e147, 0.0, &heat), settings("weibull", "arrhenius", json!([55]), json!([2e150])), true),
        ("times near 1e-150", columns(1e-153, 0.0, &heat), settings("lognormal", "inverse", json!([55]), json!([2e-150])), true),
        ("times a billion off", columns(1.0, 1e9, &heat), settings("normal", "linear", json!([55]), json!([1e9])), true),
        ("no condition of use", columns(1.0, 0.0, &heat), settings("loglogistic", "power", json!([]), json!([])), true),
        (
            "below absolute zero",
            columns(1.0, 0.0, &heat.iter().map(|h| h - 400.0).collect::<Vec<_>>()),
            settings("weibull", "arrhenius", json!([55]), json!([])),
            false,
        ),
        ("a time of 0", columns(1.0, -260.0, &heat), settings("weibull", "arrhenius", json!([55]), json!([])), false),
    ];
    for (label, columns, settings, fits) in expect {
        if held(referee, id, columns, &settings, label)? != fits {
            return Err(format!("{label}: expected {}", if fits { "a fit" } else { "a refusal" }));
        }
    }
    // The status form gives what the two times give, whichever word means failed.
    let mut columns = columns(1.0, 0.0, &heat);
    let status = fails.iter().map(|&f| Some(if f { "Failed" } else { "Running" }.to_owned())).collect();
    columns.push(text("Status", status));
    let mut told = settings("weibull", "arrhenius", json!([55]), json!([10000]));
    let first = referee.both(id, &sheet(columns.clone()), &told)?;
    told["ends"] = json!(-1);
    told["status"] = json!(3);
    let second = referee.both(id, &sheet(columns), &told)?;
    if first.0 != second.0 || first.1 != second.1 { Err("the status form parts from the two times".to_owned()) } else { Ok(()) }
}

// ---- Regression with life data ------------------------------------------------------------------

const REGRESSION: &str = "stat.reliability.life-regression";

fn regression_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("life-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let continuous = input["continuous"].as_array().cloned().unwrap_or_default();
        let categorical = input["categorical"].as_array().cloned().unwrap_or_default();
        // The dialog's model with the same terms, whatever their order; a case with terms of its
        // own is the engine's tests'.
        let sorted = |terms: Vec<Vec<usize>>| {
            let mut terms = terms;
            terms.iter_mut().for_each(|t| t.sort_unstable());
            terms.sort();
            terms
        };
        let terms: Vec<Vec<usize>> = serde_json::from_value(input["terms"].clone()).map_err(|e| e.to_string())?;
        let terms = sorted(terms);
        let model = ["linear", "interactions", "quadratic"]
            .into_iter()
            .find(|model| model_terms(model, continuous.len(), categorical.len()).map(sorted) == Some(terms.clone()));
        let Some(model) = model else { continue };
        // The rows to predict at go below the lives, which are blank there.
        let new = input["predict"]["rows"].as_array().map_or(0, Vec::len);
        let below = |mut values: Vec<Option<f64>>, more: Vec<Option<f64>>| {
            values.extend(more);
            values
        };
        let mut columns = vec![
            numeric("Hours", below(floats(&input["start"]), vec![None; new])),
            numeric("Failed by", below(floats(&input["end"]), vec![None; new])),
        ];
        let frequency = if input["weights"].is_array() {
            columns.push(numeric("Units", below(floats(&input["weights"]), vec![None; new])));
            2
        } else {
            -1
        };
        let first = columns.len();
        for (f, values) in continuous.iter().enumerate() {
            columns.push(numeric(&format!("X{}", f + 1), below(floats(values), floats(&input["predict"]["continuous"][f]))));
        }
        for (f, factor) in categorical.iter().enumerate() {
            let levels = factor["levels"].as_array().cloned().unwrap_or_default();
            let named = |codes: &Value| -> Vec<Option<String>> {
                codes
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|c| levels[c.as_u64().unwrap_or(0) as usize].as_str().map(str::to_owned))
                    .collect()
            };
            let mut values = named(&factor["codes"]);
            values.extend(named(&input["predict"]["categorical"][f]));
            columns.push(text(&format!("Group {}", f + 1), values));
        }
        let level = input["level"].as_f64().unwrap_or(0.95);
        let settings = with(
            lives(input["family"].as_str().unwrap_or_default(), frequency, &input["given"], level, &input["percents"], &input["times"]),
            json!({
                "continuous": (first..first + continuous.len()).collect::<Vec<_>>(),
                "categorical": (first + continuous.len()..first + continuous.len() + categorical.len()).collect::<Vec<_>>(),
                "model": model, "predict": new > 0,
            }),
        );
        if !held(referee, REGRESSION, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 14 { Err(format!("only {checked} reference cases")) } else { Ok(()) }
}

fn regression_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261228);
    let mut fitted = 0;
    for k in 0..40 {
        let family = FAMILIES[k % 8];
        let logs = k % 8 < 4;
        let sigma = 0.2 + random.next() * 0.5;
        let looks = k % 3 == 1;
        let model = ["linear", "interactions", "quadratic"][(k / 3) % 3];
        // One numeric predictor or two, with a factor of two or three levels, or none.
        let (two, levels) = (k % 4 == 1, [2, 3, 0][k % 3]);
        let n = 30 + (random.next() * 30.0).floor() as usize;
        let (mut start, mut end) = (Vec::new(), Vec::new());
        let (mut heat, mut load, mut supplier) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..n + 4 {
            let h = written(60.0 + 60.0 * random.next());
            let v = written(1.0 + 3.0 * random.next());
            let g = (random.next() * levels.max(1) as f64).floor() as usize;
            heat.push(if random.next() < 0.03 { None } else { Some(h) });
            load.push(Some(v));
            supplier.push((levels > 0).then(|| ["Arbor", "Birch", "Cedar"][g].to_owned()));
            // The last rows have no life: rows to predict at.
            if i >= n {
                start.push(None);
                end.push(None);
                continue;
            }
            let location = 8.0 - 0.02 * (h - 60.0) - if two { 0.2 * v } else { 0.0 } + [0.0, 0.4, -0.3][g];
            let life = location + sigma * residual(&mut random, family);
            let (life, stop) = if logs { (life.exp(), 2500.0) } else { (life, 7.8) };
            let (a, b) = known(&mut random, life, stop, looks && life > 0.0);
            start.push(a);
            end.push(b);
        }
        let columns = vec![
            numeric("Hours", start),
            numeric("Failed by", end),
            numeric("Temperature", heat),
            numeric("Load", load),
            text("Supplier", supplier),
        ];
        let given =
            if k % 7 == 5 && family != "exponential" { json!(if family == "weibull" { 1.0 / sigma } else { sigma }) } else { Value::Null };
        let times = if logs { json!([500, 3000]) } else { json!([6.5, 9]) };
        let settings = with(
            lives(family, -1, &given, [0.95, 0.9, 0.99][k % 3], &json!([1, 10, 50]), &times),
            json!({
                "continuous": if two { json!([2, 3]) } else { json!([2]) },
                "categorical": if levels > 0 { json!([4]) } else { json!([]) },
                "model": model, "predict": k % 5 != 0,
            }),
        );
        fitted += usize::from(held(referee, REGRESSION, columns, &settings, &format!("random set {k}"))?);
    }
    if fitted < 34 { Err(format!("only {fitted} of 40 random sets were fitted")) } else { Ok(()) }
}

fn regression_edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let base = [1140.0, 1620.0, 2250.0, 2710.0, 3000.0, 510.0, 780.0, 1010.0, 1390.0, 2040.0, 260.0, 410.0, 540.0, 730.0, 990.0];
    let fails = [true, true, true, true, false, true, true, true, true, true, true, true, true, true, true];
    let heat: Vec<f64> = (0..15).map(|i| [85.0, 105.0, 125.0][i / 5]).collect();
    let maker: Vec<Option<&str>> = (0..15).map(|i| Some(["A", "B"][i % 2])).collect();
    let settings = |family: &str, continuous: Value, categorical: Value, times: Value| {
        with(
            lives(family, -1, &Value::Null, 0.95, &json!([10, 50]), &times),
            json!({ "continuous": continuous, "categorical": categorical, "model": "linear", "predict": true }),
        )
    };
    let columns = |scale: f64, shift: f64, fails: &[bool]| {
        let starts: Vec<f64> = base.iter().map(|t| t * scale + shift).collect();
        let ends = starts.iter().zip(fails).map(|(&t, &failed)| failed.then_some(t)).collect();
        vec![
            numeric("Hours", some(&starts)),
            numeric("Failed by", ends),
            numeric("Heat", some(&heat)),
            super::texts("Maker", &maker),
            numeric("Twice the heat", heat.iter().map(|h| Some(2.0 * h + 1.0)).collect()),
            numeric("Constant", vec![Some(7.0); 15]),
        ]
    };
    let none_of_b: Vec<bool> = (0..15).map(|i| i % 2 == 0).collect();
    let expect = [
        ("a predictor given twice over", columns(1.0, 0.0, &fails), settings("weibull", json!([2, 4]), json!([3]), json!([1000])), true),
        ("a constant predictor", columns(1.0, 0.0, &fails), settings("weibull", json!([5]), json!([]), json!([])), false),
        ("a group with no failure", columns(1.0, 0.0, &none_of_b), settings("weibull", json!([2]), json!([3]), json!([])), false),
        ("no failure at all", columns(1.0, 0.0, &[false; 15]), settings("weibull", json!([2]), json!([3]), json!([])), false),
        ("times near 1e150", columns(1e147, 0.0, &fails), settings("weibull", json!([2]), json!([3]), json!([2e150])), true),
        ("times near 1e-150", columns(1e-153, 0.0, &fails), settings("lognormal", json!([2]), json!([3]), json!([2e-150])), true),
        ("times a billion off", columns(1.0, 1e9, &fails), settings("normal", json!([2]), json!([3]), json!([1e9])), true),
        ("a time of 0", columns(1.0, -260.0, &fails), settings("weibull", json!([2]), json!([3]), json!([])), false),
    ];
    for (label, columns, settings, fits) in expect {
        if held(referee, REGRESSION, columns, &settings, label)? != fits {
            return Err(format!("{label}: expected {}", if fits { "a fit" } else { "a refusal" }));
        }
    }
    Ok(())
}

// ---- Probit analysis ----------------------------------------------------------------------------

const PROBIT: &str = "stat.reliability.probit";

/// The settings of units tried in the columns 0 to 2 (stress, gave way, tried) and the group's in 3.
fn tried(family: &str, group: bool, natural: &Value, level: f64, percents: &Value, stresses: &Value) -> Value {
    json!({
        "stress": 0, "response": 1, "trials": 2, "event": null, "group": if group { 3 } else { -1 }, "family": family,
        "natural": natural.as_f64().unwrap_or(0.0), "estimateNatural": natural.is_null(),
        "percents": percents, "stresses": stresses, "level": level,
    })
}

fn probit_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("probit-analysis.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut columns = vec![
            numeric("Dose", floats(&input["stress"])),
            numeric("Gave way", floats(&input["events"])),
            numeric("Tried", floats(&input["trials"])),
        ];
        let grouped = input["groups"].is_array();
        if grouped {
            let named = |c: &Value| c.as_u64().map(|c| format!("Group {}", c + 1));
            columns.push(text("Kind", input["groups"].as_array().into_iter().flatten().map(named).collect()));
        }
        let level = input["level"].as_f64().unwrap_or(0.95);
        let settings =
            tried(input["family"].as_str().unwrap_or_default(), grouped, &input["natural"], level, &input["percents"], &input["stresses"]);
        if !held(referee, PROBIT, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 18 { Err(format!("only {checked} reference cases")) } else { Ok(()) }
}

fn probit_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261229);
    let mut fitted = 0;
    for k in 0..40 {
        let family = ["weibull", "lognormal", "normal", "loglogistic", "logistic", "smallest-extreme", "largest-extreme"][k % 7];
        let logs = matches!(family, "weibull" | "lognormal" | "loglogistic");
        let groups = [1, 1, 2, 3][k % 4];
        // Known, unknown or no units that give way whatever the stress.
        let natural = match k % 5 {
            1 => json!(0.05),
            3 => Value::Null,
            _ => json!(0.0),
        };
        let share = if k % 5 == 1 || k % 5 == 3 { 0.05 + 0.1 * random.next() } else { 0.0 };
        let at = 4 + (random.next() * 4.0).floor() as usize;
        let sigma = if logs { 0.25 + 0.3 * random.next() } else { 1.0 + 1.5 * random.next() };
        let (mut stress, mut events, mut trials, mut kind) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for g in 0..groups {
            for i in 0..=at {
                // A run with no stress at all, where the natural response shows.
                let s = if i == 0 { 0.0 } else { written(3.0 + 7.0 * i as f64 / at as f64) };
                if i == 0 && share == 0.0 {
                    continue;
                }
                let n = 10 + (random.next() * 30.0).floor() as usize;
                let y = if logs { s.ln() } else { s };
                let place = (if logs { 1.9 } else { 7.0 }) + 0.15 * g as f64;
                let gave = (0..n).filter(|_| place + sigma * residual(&mut random, family) <= y || random.next() < share).count();
                stress.push(Some(s));
                events.push(if random.next() < 0.03 { None } else { Some(gave as f64) });
                trials.push(Some(n as f64));
                kind.push(Some(["Cork", "Ash", "Beech"][g].to_owned()));
            }
        }
        let columns = vec![numeric("Force", stress), numeric("Broke", events), numeric("Tried", trials), text("Kind", kind)];
        let settings = tried(family, groups > 1, &natural, [0.95, 0.9, 0.99][k % 3], &json!([1, 10, 50, 99]), &json!([4, 9]));
        fitted += usize::from(held(referee, PROBIT, columns, &settings, &format!("random set {k}"))?);
    }
    if fitted < 34 { Err(format!("only {fitted} of 40 random sets were fitted")) } else { Ok(()) }
}

fn probit_edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let columns = |stress: &[f64], events: &[f64]| {
        vec![numeric("Force", some(stress)), numeric("Broke", some(events)), numeric("Tried", vec![Some(20.0); stress.len()])]
    };
    let settings = |family: &str| tried(family, false, &json!(0.0), 0.95, &json!([1, 50]), &json!([3]));
    let share = |natural: Value| tried("normal", false, &natural, 0.95, &json!([1, 50]), &json!([3]));
    let steps = [2.0, 3.0, 4.0, 5.0, 6.0];
    let broke = [1.0, 4.0, 11.0, 17.0, 20.0];
    // A few units that give way anyway, and then every one: no curve is as likely as a sudden step.
    let sudden = [3.0, 2.0, 1.0, 20.0, 20.0];
    let expect = [
        ("a sudden step above a share to estimate", columns(&steps, &sudden), share(Value::Null), false),
        ("a sudden step above a share given", columns(&steps, &sudden), share(json!(0.1)), false),
        ("a curve above a share to estimate", columns(&steps, &[2.0, 3.0, 9.0, 18.0, 20.0]), share(Value::Null), true),
        ("as it should be", columns(&steps, &broke), settings("normal"), true),
        ("everything holds, then everything gives way", columns(&steps, &[0.0, 0.0, 20.0, 20.0, 20.0]), settings("normal"), false),
        ("one stress", columns(&[3.0; 5], &broke), settings("normal"), false),
        ("nothing gives way", columns(&steps, &[0.0; 5]), settings("lognormal"), false),
        ("fewer give way as the stress rises", columns(&steps, &[20.0, 17.0, 11.0, 4.0, 1.0]), settings("weibull"), false),
        ("a flat response", columns(&steps, &[10.0; 5]), settings("logistic"), false),
        ("the fewest stresses", columns(&steps[1..3], &broke[1..3]), settings("logistic"), true),
        ("a weak trend, with no end to Fieller's intervals", columns(&steps, &[8.0, 9.0, 9.0, 10.0, 11.0]), settings("normal"), true),
        ("more gave way than were tried", columns(&steps, &[1.0, 4.0, 11.0, 17.0, 21.0]), settings("normal"), false),
        ("a stress of 0 among logarithms", columns(&[0.0, 3.0, 4.0, 5.0, 6.0], &[0.0, 4.0, 11.0, 17.0, 20.0]), settings("lognormal"), true),
        ("units that give way at no stress", columns(&[0.0, 3.0, 4.0, 5.0, 6.0], &broke), settings("lognormal"), false),
    ];
    for (label, columns, settings, fits) in expect {
        if held(referee, PROBIT, columns, &settings, label)? != fits {
            return Err(format!("{label}: expected {}", if fits { "a fit" } else { "a refusal" }));
        }
    }
    // One unit a row gives what the counts give.
    let (mut stress, mut outcome) = (Vec::new(), Vec::new());
    for (s, r) in steps.iter().zip(broke) {
        for i in 0..20 {
            stress.push(Some(*s));
            outcome.push(Some(if f64::from(i) < r { "Broke" } else { "Held" }));
        }
    }
    let mut told = settings("normal");
    let counted = referee.both(PROBIT, &sheet(columns(&steps, &broke)), &told)?;
    told["trials"] = json!(-1);
    told["event"] = json!("Broke");
    let single = referee.both(PROBIT, &sheet(vec![numeric("Force", stress), super::texts("Outcome", &outcome)]), &told)?;
    if counted.0 != single.0 || counted.1 != single.1 {
        return Err("one unit a row parts from the counts".to_owned());
    }
    // Units each at a stress of their own: 120, and 500, whose neighbours the engine pools to find
    // the share before it climbs on them all, where the Python climbs on them all from the start.
    for (label, units) in [("120 stresses", 120), ("500 stresses", 500)] {
        let mut random = create_random(77 + units);
        let stress: Vec<f64> = (0..units).map(|_| (random.next() * 1e6).round() / 1e5).collect();
        let gave: Vec<Option<&str>> = stress
            .iter()
            .map(|s| Some(if random.next() < 0.1 + 0.9 / (1.0 + (-2.0 * (s - 5.0)).exp()) { "Broke" } else { "Held" }))
            .collect();
        let mut told = tried("logistic", false, &Value::Null, 0.95, &json!([1, 50]), &json!([3]));
        told["trials"] = json!(-1);
        told["event"] = json!("Broke");
        if !held(referee, PROBIT, vec![numeric("Force", some(&stress)), super::texts("Outcome", &gave)], &told, label)? {
            return Err(format!("{label}: expected a fit"));
        }
    }
    Ok(())
}
