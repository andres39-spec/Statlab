//! The fitted line plot: the Show-code Python, which solves least squares exactly in fractions,
//! against the Rust engine's double-double QR, on the reference cases, seeded random data (every
//! degree and level, predictions inside and outside the data, missing cells) and the edges: points
//! exactly on a line, as many points as coefficients, a point of leverage 1, replicates, x a
//! million off and values near 1e±200.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("fitted line plot: the reference cases", references),
    ("fitted line plot: 40 seeded random data sets", random),
    ("fitted line plot: a line, too few points, leverage 1, missing cells, far values", edges),
];

const COMMAND: &str = "stat.regression.fitted-line";

fn model_of(degree: u64) -> &'static str {
    match degree {
        1 => "linear",
        2 => "quadratic",
        _ => "cubic",
    }
}

/// The largest size among the responses, the unit a value in the response's units is held to.
fn y_scale(y: &[Option<f64>]) -> f64 {
    y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()))
}

/// Values in the response's units: a fit, a residual or a band's end, which cancel toward 0 where
/// the points lie close to the line.
fn in_response_units(path: &str) -> bool {
    ["fit", "residual", "ciLower", "ciUpper", "piLower", "piUpper", "seFit"].iter().any(|key| path.ends_with(&format!(".{key}")))
        || path.contains(".fits[")
        || path.contains(".residuals[")
}

/// Whether both engines gave a result; an error if they disagree.
///
/// Each engine works its numbers out its own way (the Python in exact fractions rounded once, the
/// Rust in double-double), so a value in the response's units that cancels toward 0 (a residual,
/// a fit near 0, a band's end) is held to 1e-13 of the largest response rather than to 12 digits
/// of itself: the inputs carry only that much. A standardized residual is that residual over
/// S·√(1 − h), and is held to the same share of the largest response over S.
fn fit(referee: &mut Referee, x: Vec<Option<f64>>, y: Vec<Option<f64>>, settings: Value, label: &str) -> Result<bool> {
    let scale = y_scale(&y);
    let worksheet = sheet(vec![numeric("X", x), numeric("Y", y)]);
    let mut settings = settings;
    settings["response"] = json!(1);
    settings["predictor"] = json!(0);
    for (key, value) in [("showCi", json!(true)), ("showPi", json!(true)), ("residuals", json!(true)), ("predict", json!([]))] {
        if settings.get(key).is_none() {
            settings[key] = value;
        }
    }
    match referee.verdict(COMMAND, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let floor = if in_response_units(&d.path) {
                        1e-13 * scale
                    } else if d.path.contains(".standardized") {
                        1e-10
                    } else {
                        return true;
                    };
                    !super::within(a, b, floor)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn settings_of(input: &Value) -> Value {
    json!({
        "model": model_of(input["degree"].as_u64().unwrap_or(1)),
        "level": input["confidence"].as_f64().unwrap_or(0.95),
        "predict": input["predict"].clone(),
    })
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("regression.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        if !fit(referee, floats(&input["x"]), floats(&input["y"]), settings_of(input), label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261220);
    for k in 0..40 {
        let n = 6 + (random.next() * 60.0).floor() as usize;
        let degree = 1 + (k % 3) as u64;
        let start = [0.0, -5.0, 100.0, 1e4][(random.next() * 4.0).floor() as usize];
        let step = [0.1, 1.0, 2.5, 0.003][(random.next() * 4.0).floor() as usize];
        let decimals = [0, 1, 2, 3][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let coefficients: Vec<f64> = (0..=degree).map(|_| (random.next() - 0.5) * 10.0).collect();
        let noise = [0.01, 0.5, 3.0][(random.next() * 3.0).floor() as usize];
        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        for i in 0..n {
            let at = start + step * (i as f64 + random.next());
            let u = (at - start) / (step * n as f64);
            let truth: f64 = coefficients.iter().enumerate().map(|(power, c)| c * u.powi(power as i32)).sum();
            x.push(Some((at * 1e4).round() / 1e4));
            y.push(Some(round(100.0 + truth + noise * normal(&mut random))));
            if k % 7 == 3 && i % 5 == 2 {
                if i % 2 == 0 {
                    x[i] = None;
                } else {
                    y[i] = None;
                }
            }
        }
        let level = [0.9, 0.95, 0.99, 0.999][k % 4];
        let predict: Vec<f64> = match k % 3 {
            0 => vec![],
            1 => vec![round(start + step * n as f64 / 2.0)],
            _ => vec![round(start - step), round(start + step * 2.0 * n as f64)],
        };
        let label = format!("random fit {k}");
        let settings = json!({ "model": model_of(degree), "level": level, "predict": predict });
        if !fit(referee, x, y, settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let linear = json!({ "model": "linear", "level": 0.95, "predict": [2.5] });
    let cubic = json!({ "model": "cubic", "level": 0.95, "predict": [] });
    // Points exactly on a line: no scatter, so S is 0 and the tests have nothing to divide by.
    fit(referee, some(&[1.0, 2.0, 3.0, 4.0]), some(&[3.0, 5.0, 7.0, 9.0]), linear.clone(), "on a line")?;
    // A response that never changes.
    fit(referee, some(&[1.0, 2.0, 3.0, 4.0]), some(&[5.0, 5.0, 5.0, 5.0]), linear.clone(), "a flat response")?;
    // A flat response of a value no power of two divides, a million off: still its own constant.
    let far: Vec<f64> = (0..6).map(|i| 1e6 + 0.37 * i as f64).collect();
    fit(referee, some(&far), some(&[0.3; 6]), linear.clone(), "a flat response of 0.3")?;
    // Three points for a line, four for a cubic: one point left over, or none.
    fit(referee, some(&[1.0, 2.0, 4.0]), some(&[1.0, 3.0, 2.0]), linear.clone(), "three points for a line")?;
    let answered = fit(referee, some(&[1.0, 2.0, 3.0, 4.0]), some(&[1.0, 4.0, 2.0, 8.0]), cubic.clone(), "four points for a cubic")?;
    if answered {
        return Err("four points for a cubic: a fit with no error degrees of freedom was not refused".to_owned());
    }
    // A point alone at its x has leverage 1 in a quadratic over three distinct x.
    fit(
        referee,
        some(&[1.0, 1.0, 2.0, 2.0, 3.0]),
        some(&[2.0, 2.4, 3.9, 4.3, 9.0]),
        json!({ "model": "quadratic", "level": 0.95, "predict": [] }),
        "leverage 1",
    )?;
    // Missing cells on either side.
    fit(
        referee,
        vec![Some(1.0), None, Some(3.0), Some(4.0), Some(5.0), Some(6.0)],
        vec![Some(2.1), Some(3.0), None, Some(8.2), Some(9.9), Some(12.3)],
        linear.clone(),
        "missing cells",
    )?;
    // A cubic a million off and values near 1e±200.
    let far: Vec<f64> = (0..12).map(|i| 1e6 + f64::from(i)).collect();
    let curve: Vec<f64> = (0..12).map(|i| f64::from(i).powi(3) * 0.01 - f64::from(i) + f64::from((i * 7) % 5) * 0.1).collect();
    fit(referee, some(&far), some(&curve), cubic.clone(), "a cubic a million off")?;
    let tiny: Vec<f64> = (0..10).map(|i| 1e-200 * (1.0 + f64::from(i))).collect();
    let huge: Vec<f64> = (0..10).map(|i| 1e200 * (3.0 + 2.0 * f64::from(i) + f64::from((i * 3) % 4) * 0.1)).collect();
    fit(referee, some(&tiny), some(&huge), linear.clone(), "x near 1e-200, y near 1e200")?;
    fit(referee, some(&huge), some(&tiny), linear, "x near 1e200, y near 1e-200")?;
    Ok(())
}
