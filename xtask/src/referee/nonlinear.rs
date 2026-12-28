//! Nonlinear regression (P11): the Show-code Python against the Rust engine, on the reference
//! cases, on seeded random data drawn about every curve of the catalog and about formulas of the
//! user's own (starting values given and left to StatLab, limits, locked parameters, repeated
//! settings, missing cells and rows to predict, by both methods and at every level), and at the
//! edges, where both must refuse.

use serde_json::{Value, json};
use statlab_core::curves::CURVES;
use statlab_core::expression::{Formula, Jet, Order};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, differences, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("nonlinear regression: the reference cases", references),
    ("nonlinear regression: 60 seeded random curves", random),
    ("nonlinear regression: the edges", edges),
];

const NONLINEAR: &str = "stat.regression.nonlinear";

/// The least squares are iterated on both sides: the engine's end in double-double, NumPy's in
/// doubles, whose residuals carry the rounding of the response and the fits they are the difference
/// of. Along the parameters that rounding is a small share of each one's standard error, so
/// estimates and everything that follows from them are held to that share of the error's own size
/// besides 12 significant digits of themselves.
const SHARE: f64 = 1e-7;
/// A profile's end is solved by nested searches in the Python, each stopped at a relative offset of
/// 1e-9, and by Venzon and Moolgavkar's equations in the engine.
const END_SHARE: f64 = 1e-6;

fn at<'a>(value: &'a Value, path: &str) -> &'a Value {
    // "result.parameters[2].lower" to its value.
    let mut here = value;
    for step in path.trim_start_matches("result").split(['.', '[', ']']).filter(|step| !step.is_empty()) {
        here = match step.parse::<usize>() {
            Ok(k) if here.is_array() => &here[k],
            _ => &here[step],
        };
    }
    here
}

/// The differences beyond the tolerances above.
fn beyond(python: &Value, rust: &Value) -> Vec<Difference> {
    let s = rust["s"].as_f64().unwrap_or(0.0);
    let largest = |key: &str| rust[key].as_array().into_iter().flatten().filter_map(Value::as_f64).fold(0.0f64, |m, v| m.max(v.abs()));
    // What rounding alone leaves in a residual.
    let grain = 64.0 * f64::EPSILON * largest("fits");
    differences(python, rust, 12)
        .into_iter()
        .filter(|d| {
            // How many steps each search took, and which of its ways round a hard start it came by,
            // follow the last bits of every step.
            if ["result.iterations", "result.route", "result.algorithm"].contains(&d.path.as_str()) {
                return false;
            }
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let gap = (a - b).abs();
            let field = d.path.rsplit('.').next().unwrap_or_default();
            let parent = at(rust, d.path.rsplit_once('.').map_or("", |(parent, _)| parent));
            // A share of the sum of squares and of S that rounding in the residuals leaves.
            let rough = 1e-9 + if s > 0.0 { 10.0 * grain / s } else { f64::INFINITY };
            !match field {
                // Rounding in the residuals moves an estimate by the same share of its error.
                "estimate" | "waldLower" | "waldUpper" => {
                    gap <= (SHARE + if s > 0.0 { grain / s } else { 0.0 }) * parent["se"].as_f64().unwrap_or(0.0)
                }
                "lower" | "upper" => {
                    let half = (parent["waldUpper"].as_f64().unwrap_or(0.0) - parent["waldLower"].as_f64().unwrap_or(0.0)) / 2.0;
                    let away = (b - parent["estimate"].as_f64().unwrap_or(0.0)).abs();
                    gap <= END_SHARE * half.max(away)
                }
                "fit" | "ciLower" | "ciUpper" | "piLower" | "piUpper" => {
                    gap <= SHARE * parent["seFit"].as_f64().unwrap_or(0.0).max(s) + grain
                }
                "sse" | "mse" | "s" | "se" | "seFit" | "ss" | "ms" | "f" | "lineS" => gap <= rough.max(SHARE) * b.abs(),
                "p" => gap <= 1e-6 * b.abs() * (1.0 + b.max(1e-300).ln().abs()),
                "residual" => gap <= SHARE * s + grain,
                "standardized" => gap <= SHARE * (1.0 + b.abs()) + 10.0 * rough,
                _ if d.path.starts_with("result.correlations") => gap <= SHARE,
                _ if d.path.starts_with("result.fits") || d.path.starts_with("result.residuals") => gap <= SHARE * s + grain,
                _ if d.path.starts_with("result.standardized") => gap <= SHARE * (1.0 + b.abs()) + 10.0 * rough,
                _ if d.path.starts_with("result.leverage") => gap <= SHARE,
                _ if d.path.starts_with("result.elsewhere.parameters") => gap <= 1e-6 * b.abs().max(1e-6),
                _ => false,
            }
        })
        .collect()
}

/// Whether both engines gave a result; an error if they disagree.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    // The builder may refuse what neither engine then sees.
    let run = match analysis_run(NONLINEAR, &worksheet, settings, DEFAULT_REGIONAL, &natural_compare) {
        Ok(run) => run,
        Err(_) => return Ok(false),
    };
    let (python, rust) = referee.both(NONLINEAR, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    match (python, rust) {
        (Ok(python), Ok(rust)) => {
            shown(&run, &rust, label)?;
            none(&beyond(&python, &rust), label).map(|()| true)
        }
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python refused: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: only the engine refused: {error}")),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn shown(run: &statlab_report::scripts::analyses::AnalysisRun, rust: &Value, label: &str) -> Result<()> {
    let value = json::parse(&rust.to_string()).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// Settings with everything at its default.
fn settings(predictors: usize, curve: &str, formula: &str) -> Value {
    json!({
        "response": predictors, "predictors": (0..predictors).collect::<Vec<_>>(), "curve": curve, "formula": formula, "parameters": [],
        "method": "gauss-newton", "predict": [], "predictRows": false, "level": 0.95, "showCi": true, "showPi": true, "residuals": true,
    })
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("nonlinear-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let list = |value: &Value| -> Vec<Option<f64>> { value.as_array().into_iter().flatten().map(Value::as_f64).collect() };
        let names = input["predictors"].as_array().ok_or("no predictors")?;
        let mut columns: Vec<Column> = names
            .iter()
            .zip(input["x"].as_array().ok_or("no x")?)
            .map(|(names, x)| numeric(names[0].as_str().unwrap_or_default(), list(x)))
            .collect();
        let mut y = list(&input["y"]);
        // The rows to predict are typed below the data, with no response.
        for row in input["predict"].as_array().into_iter().flatten() {
            for (column, v) in columns.iter_mut().zip(row.as_array().into_iter().flatten()) {
                column.values.push(v.as_f64().map(statlab_data::worksheet::Value::Number));
            }
            y.push(None);
        }
        let mut own = settings(columns.len(), "own", input["formula"].as_str().unwrap_or_default());
        columns.push(numeric("Response", y));
        own["method"] = input["algorithm"].clone();
        own["level"] = input["confidence"].clone();
        own["predictRows"] = json!(true);
        own["parameters"] = input["parameters"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| json!({ "name": p["name"], "start": p["start"], "lower": p.get("lower"), "upper": p.get("upper"), "locked": p.get("locked") == Some(&json!(true)) }))
            .collect();
        if check(referee, columns, &own, label)? {
            checked += 1;
        }
    }
    if checked < 19 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// Curves with the parameters their data are drawn about, and the range of x.
#[allow(clippy::type_complexity)]
const TRUTHS: [(&str, &[f64], f64, f64); 14] = [
    ("rise", &[20.0, 0.13], 1.0, 30.0),
    ("asymptotic", &[50.0, 30.0, 0.05], 0.0, 100.0),
    ("decay", &[8.0, 0.02], 0.0, 200.0),
    ("double-decay", &[50.0, 1.2, 30.0, 0.1], 0.0, 20.0),
    ("michaelis-menten", &[212.0, 0.06], 0.02, 1.1),
    ("power", &[3.0, 1.7], 1.0, 40.0),
    ("shifted-power", &[5.0, 2.0, 0.5], 0.5, 90.0),
    ("logistic", &[100.0, 40.0, 6.0], 0.0, 90.0),
    ("logistic4", &[4.0, 60.0, 180.0, 9.0], 120.0, 240.0),
    ("gompertz", &[80.0, 0.08, 22.0], 0.0, 90.0),
    ("weibull", &[70.0, 60.0, 26.0, 2.4], 1.0, 60.0),
    ("hill", &[55.0, 2.5, 12.0], 0.0, 60.0),
    ("gaussian", &[9.0, 451.5, 4.0], 430.0, 475.0),
    ("lorentzian", &[9.0, 12.0, 1.3], 0.0, 25.0),
];

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(19880415);
    let mut checked = 0;
    for turn in 0..60 {
        let (id, truth, low, high) = TRUTHS[turn % 14];
        let curve = CURVES.iter().find(|curve| curve.id == id).ok_or("no such curve")?;
        let expression = curve.expression();
        let mut jet = Jet::new(&expression);
        let n = 8 + (random.next() * 30.0) as usize;
        let own: Vec<f64> =
            truth.iter().enumerate().map(|(k, v)| if id == "gaussian" && k == 1 { *v } else { v * (0.8 + 0.4 * random.next()) }).collect();
        // Every setting twice in some, one of a kind in others; two decimals, as written down.
        let repeated = turn % 3 == 1;
        let noise = [0.005, 0.02, 0.05][turn / 14 % 3];
        let mut x = Vec::new();
        let mut y = Vec::new();
        for i in 0..n {
            let place = if repeated { i / 2 * 2 } else { i };
            let v = ((low + (high - low) * place as f64 / (n - 1) as f64) * 100.0).round() / 100.0;
            expression.evaluate(&[v], &own, Order::Value, &mut jet);
            let size = truth.iter().take(1).fold(0.0f64, |m, v| m.max(v.abs()));
            x.push(Some(v));
            y.push(Some(((jet.value() + noise * size * normal(&mut random)) * 1000.0).round() / 1000.0));
        }
        if turn % 5 == 2 {
            y[n / 2] = None;
            x[1] = None;
        }
        let mut setup = settings(1, id, "");
        setup["method"] = json!(if turn % 2 == 0 { "gauss-newton" } else { "levenberg-marquardt" });
        setup["level"] = json!([0.95, 0.9, 0.99, 0.8][turn % 4]);
        setup["predictRows"] = json!(turn % 5 == 2);
        setup["predict"] = if turn % 4 == 0 { json!([low + 0.3 * (high - low), high * 1.2]) } else { json!([]) };
        // Starting values of the user's own, limits and locks, in turn.
        let name = |k: usize| format!("θ{}", k + 1);
        match turn % 6 {
            1 => {
                setup["parameters"] = (0..own.len())
                    .map(|k| json!({ "name": name(k), "start": own[k] * (0.9 + 0.2 * random.next()), "lower": null, "upper": null, "locked": false }))
                    .collect();
            }
            3 => setup["parameters"] = json!([{ "name": "theta1", "start": own[0], "lower": null, "upper": null, "locked": true }]),
            5 => setup["parameters"] = json!([{ "name": name(0), "start": null, "lower": null, "upper": own[0] * 0.97, "locked": false }]),
            _ => {}
        }
        if check(referee, vec![numeric("Setting", x), numeric("Result", y)], &setup, &format!("random {turn} ({id})"))? {
            checked += 1;
        }
    }
    if checked < 50 {
        return Err(format!("only {checked} random curves were fitted"));
    }
    // Formulas of the user's own, some with two predictors.
    let own: [(&str, &[&str], &[f64], bool); 6] = [
        ("top - drop*exp(-(Hours/tau)^k)", &["Hours"], &[60.0, 45.0, 11.0, 1.4], true),
        ("a*Hours*exp(-b*Hours)", &["Hours"], &[4.0, 0.12], false),
        ("base + slope*sqrt(Hours + 1) + c*ln(C1 + 2)", &["Hours"], &[4.0, 1.5, -2.0], false),
        ("k*Hours*exp(-E/('Temp (°C)' + 273.15))", &["Hours", "Temp (°C)"], &[9e4, 3500.0], true),
        ("a/(1 + b*Hours) + c*C2", &["Hours", "Temp (°C)"], &[30.0, 0.2, 0.05], false),
        ("mean + amp*sin(2*pi*x/24 + phase)", &["Hours"], &[20.0, 5.0, 0.7], true),
    ];
    for (turn, (formula, names, truth, given)) in own.into_iter().enumerate() {
        let predictors: Vec<Vec<String>> = names
            .iter()
            .enumerate()
            .map(|(k, name)| {
                let mut own = vec![(*name).to_owned(), format!("C{}", k + 1)];
                if names.len() == 1 {
                    own.push("x".to_owned());
                }
                own
            })
            .collect();
        let expression = Formula::parse(formula).map_err(|error| format!("{formula}: {error:?}"))?.bind(&predictors);
        let mut jet = Jet::new(&expression);
        let mut columns: Vec<Vec<Option<f64>>> = vec![Vec::new(); names.len()];
        let mut y = Vec::new();
        for i in 0..24 {
            let row: Vec<f64> =
                (0..names.len()).map(|k| if k == 0 { (i % 12) as f64 * 2.0 + 0.5 } else { 40.0 + 10.0 * (i / 6) as f64 }).collect();
            expression.evaluate(&row, truth, Order::Value, &mut jet);
            y.push(Some(((jet.value() * (1.0 + 0.01 * normal(&mut random))) * 1e4).round() / 1e4));
            columns.iter_mut().zip(&row).for_each(|(column, v)| column.push(Some(*v)));
        }
        let mut sheet: Vec<Column> = names.iter().zip(columns).map(|(name, values)| numeric(name, values)).collect();
        sheet.push(numeric("Result", y));
        let mut setup = settings(names.len(), "own", formula);
        setup["method"] = json!("levenberg-marquardt");
        if given {
            setup["parameters"] = expression
                .parameters
                .iter()
                .zip(truth)
                .map(|(name, v)| json!({ "name": name, "start": v * 1.05, "lower": null, "upper": null, "locked": false }))
                .collect();
        }
        if !check(referee, sheet, &setup, &format!("own formula {turn}"))? {
            return Err(format!("the formula {formula} was not fitted"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let x: Vec<Option<f64>> = (1..=10).map(|i| Some(f64::from(i))).collect();
    let rise = |a: f64, b: f64| -> Vec<Option<f64>> {
        (1..=10).map(|i| Some(((a * (1.0 - (-b * f64::from(i)).exp())) * 100.0).round() / 100.0)).collect()
    };
    let mut fits = 0;
    let mut try_it = |referee: &mut Referee, x: &[Option<f64>], y: Vec<Option<f64>>, setup: Value, label: &str| -> Result<bool> {
        let fitted = check(referee, vec![numeric("Setting", x.to_vec()), numeric("Result", y)], &setup, label)?;
        fits += usize::from(fitted);
        Ok(fitted)
    };
    let refuse = |fitted: bool, label: &str| if fitted { Err(format!("{label}: was not refused")) } else { Ok(()) };
    // What both refuse.
    let flat = try_it(referee, &x, vec![Some(3.0); 10], settings(1, "rise", ""), "flat")?;
    refuse(flat, "flat")?;
    let few = try_it(referee, &x[..2], rise(20.0, 0.2)[..2].to_vec(), settings(1, "rise", ""), "two rows")?;
    refuse(few, "two rows")?;
    let aliased = try_it(referee, &x, rise(20.0, 0.2), settings(1, "own", "a*b*x"), "aliased")?;
    refuse(aliased, "aliased")?;
    // Growth that has not begun to slow, steeper than an exponential, says nothing of an S-shaped
    // curve's level: the search runs off.
    let growth = (1..=10).map(|i| Some((100.0 * (0.3 * f64::from(i) + 0.02 * f64::from(i * i)).exp()).round() / 100.0)).collect();
    let runs = try_it(referee, &x, growth, settings(1, "logistic", ""), "growth with no level")?;
    refuse(runs, "growth with no level")?;
    // What both fit.
    for (label, x, y, setup) in [
        (
            "exact points",
            x.clone(),
            (1..=10).map(|i| Some(6.0 * f64::from(i) / (2.0 + f64::from(i)))).collect::<Vec<_>>(),
            settings(1, "michaelis-menten", ""),
        ),
        ("one row more than the parameters", x[..3].to_vec(), vec![Some(5.1), Some(8.9), Some(11.7)], settings(1, "rise", "")),
        ("values near 1e-90", x.clone(), rise(20.0, 0.2).into_iter().map(|v| v.map(|v| v * 1e-90)).collect(), settings(1, "rise", "")),
        ("values near 1e120", x.clone(), rise(20.0, 0.2).into_iter().map(|v| v.map(|v| v * 1e120)).collect(), settings(1, "rise", "")),
        ("a straight line in the user's words", x.clone(), rise(20.0, 0.05), settings(1, "own", "a + b*x")),
        ("a single parameter", x.clone(), rise(20.0, 0.05), settings(1, "own", "a*x")),
        (
            "values a million off",
            x.clone(),
            rise(20.0, 0.2).into_iter().map(|v| v.map(|v| v + 1e6)).collect(),
            settings(1, "asymptotic", ""),
        ),
    ] {
        if !try_it(referee, &x, y, setup, label)? {
            return Err(format!("{label}: was refused"));
        }
    }
    if fits < 7 {
        return Err(format!("only {fits} edges were fitted"));
    }
    Ok(())
}
