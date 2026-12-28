//! Orthogonal regression (P11): the Show-code Python against the Rust engine, on the reference
//! cases, on seeded random readings of two instruments (one to four readings a part, the ratio
//! given or estimated, missing cells, falling lines, ties and every level), and at the edges,
//! where both must refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::Column;
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, differences, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("orthogonal regression: the reference cases", references),
    ("orthogonal regression: 60 seeded random studies", random),
    ("orthogonal regression: the edges", edges),
];

const ORTHOGONAL: &str = "stat.regression.orthogonal";

/// The differences past 12 significant digits. Both sides carry 30 digits or more, so what is
/// left is the last rounding of numbers near 0 against what they are the difference of: a gap or a
/// residual against the readings' size, the constant against its standard error, and a normal tail
/// far out, where z's own rounding grows into z² units in the last place, and which SciPy gives as 0
/// where the engine still has a subnormal number.
fn beyond(python: &Value, rust: &Value) -> Vec<Difference> {
    differences(python, rust, 12)
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let field = d.path.rsplit('.').next().unwrap_or_default();
            let tail = ["p", "alikeP", "gapP"].contains(&field);
            !(tail && a == 0.0 && b < 1e-300) && !(tail && (a - b).abs() <= 4.0 * f64::EPSILON * (1.0 - 2.0 * b.max(1e-308).ln()) * b)
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree.
fn check(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let Ok(run) = analysis_run(ORTHOGONAL, &worksheet, settings, DEFAULT_REGIONAL, &natural_compare) else { return Ok(false) };
    let (python, rust) = referee.both(ORTHOGONAL, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
    match (python, rust) {
        (Ok(python), Ok(rust)) => {
            let value = json::parse(&rust.to_string()).map_err(|error| format!("{label}: {error}"))?;
            match json::get(Some(&run.finished_status(Some(&value))), "state") {
                Some(json::Js::String(state)) if state == "done" => {}
                _ => return Err(format!("{label}: the report could not read the engine's result")),
            }
            none(&beyond(&python, &rust), label).map(|()| true)
        }
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: only the Python refused: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: only the engine refused: {error}")),
    }
}

/// The settings of `ky` columns of Y before `kx` of X.
fn settings(ky: usize, kx: usize, ratio: Value) -> Value {
    json!({
        "response": (0..ky).collect::<Vec<_>>(), "predictor": (ky..ky + kx).collect::<Vec<_>>(), "ratio": ratio, "compare": true,
        "at": [], "level": 0.95, "leastSquares": true, "residuals": true,
    })
}

fn columns(y: &[Vec<Option<f64>>], x: &[Vec<Option<f64>>]) -> Vec<Column> {
    let named = |name: &'static str, own: &[Vec<Option<f64>>]| -> Vec<Column> {
        own.iter().enumerate().map(|(k, values)| numeric(&format!("{name} {}", k + 1), values.clone())).collect()
    };
    [named("Caliper", y), named("Micrometer", x)].concat()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("orthogonal-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let lists = |value: &Value| -> Vec<Vec<Option<f64>>> {
            value.as_array().into_iter().flatten().map(|own| own.as_array().into_iter().flatten().map(Value::as_f64).collect()).collect()
        };
        let (y, x) = (lists(&input["y"]), lists(&input["x"]));
        let mut own = settings(y.len(), x.len(), input["ratio"].clone());
        (own["at"], own["level"]) = (input["at"].clone(), input["confidence"].clone());
        if !check(referee, columns(&y, &x), &own, label)? {
            return Err(format!("{label}: refused"));
        }
        checked += 1;
    }
    if checked < 15 { Err(format!("only {checked} reference cases")) } else { Ok(()) }
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut fitted = 0;
    for seed in 0..60u32 {
        let mut random = create_random(7100 + seed);
        let mut normal = move || {
            let (a, b) = (random.next(), random.next());
            (-2.0 * a.ln()).sqrt() * (std::f64::consts::TAU * b).cos()
        };
        let pick = |k: usize| (seed as usize * 7 + 3) / (k + 1);
        let n = 3 + pick(0) % 28;
        let (ky, kx) = (1 + seed as usize % 4, 1 + (seed as usize / 4) % 3);
        let scale = [1.0, 1e-6, 1e5, 250.0][seed as usize % 4];
        let slope = [1.0, 1.05, -2.0, 0.4, 30.0][seed as usize % 5];
        let noise = [0.02, 0.3, 1.0][seed as usize % 3];
        let shift = if seed % 6 == 5 { 1e9 } else { 0.0 };
        let places = if seed % 7 == 3 { 0 } else { 3 };
        let rounded = |v: f64| {
            let unit = 10f64.powi(places);
            // As a gauge writes it: a few decimals of its own scale.
            format!("{:.14e}", (v * unit).round() / unit * scale + shift).parse::<f64>().unwrap_or(v)
        };
        let truth: Vec<f64> = (0..n).map(|_| 10.0 + 3.0 * normal()).collect();
        let mut read = |own: &dyn Fn(f64) -> f64, k: usize| -> Vec<Vec<Option<f64>>> {
            (0..k).map(|_| truth.iter().map(|&t| Some(rounded(own(t) + noise * normal()))).collect()).collect()
        };
        let mut x = read(&|t| t, kx);
        let y = read(&|t| 0.5 + slope * t, ky);
        if seed % 5 == 1 && n > 6 {
            x[0][2] = None;
        }
        let ratio = if ky > 1 && kx > 1 && seed % 2 == 0 { Value::Null } else { json!([1.0, 0.25, 4.0, 1e-3][pick(2) % 4]) };
        let mut own = settings(ky, kx, ratio);
        own["at"] = if seed % 3 == 0 { json!([rounded(10.0), rounded(40.0)]) } else { json!([]) };
        own["level"] = json!([0.8, 0.95, 0.99, 0.9999][pick(3) % 4]);
        own["compare"] = json!(seed % 4 != 3);
        fitted += usize::from(check(referee, columns(&y, &x), &own, &format!("seed {seed}"))?);
    }
    if fitted < 50 { Err(format!("only {fitted} of 60 fitted")) } else { Ok(()) }
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| -> Vec<Option<f64>> { values.iter().copied().map(Some).collect() };
    let line = [1.1, 2.3, 3.7, 4.2, 5.9];
    for (label, y, x, ratio, expected) in [
        ("exactly on a line", vec![some(&[3.3, 5.7, 8.5, 9.5, 12.9])], vec![some(&line)], json!(1), true),
        ("a level line", vec![some(&[1.0, 1.0, 2.0, 2.0])], vec![some(&[1.0, 9.0, 1.0, 9.0])], json!(1), true),
        ("no leaning", vec![some(&[1.0, 1.0, 9.0, 9.0])], vec![some(&[1.0, 2.0, 1.0, 2.0])], json!(1), false),
        ("two rows", vec![some(&[1.0, 2.0])], vec![some(&[1.0, 2.0])], json!(1), false),
        ("the same X", vec![some(&line)], vec![some(&[2.0; 5])], json!(1), false),
        ("the same Y", vec![some(&[0.3; 5])], vec![some(&line)], json!(1), false),
        ("repeats that never differ", vec![some(&line), some(&line)], vec![some(&line), some(&line)], Value::Null, false),
        ("identical instruments", vec![some(&line)], vec![some(&line)], json!(4), true),
        ("values near 1e149", vec![some(&line.map(|v| v * 1e149))], vec![some(&line.map(|v| v * v * 1e148))], json!(0.5), true),
        ("values too large", vec![some(&line.map(|v| v * 1e200))], vec![some(&line)], json!(1), false),
        ("one point holds the lean", vec![some(&[1.0, 2.0, 1.0, 2.0, 40.0])], vec![some(&[1.0, 1.0, 2.0, 2.0, 40.0])], json!(1), true),
    ] {
        let own = settings(y.len(), x.len(), ratio);
        if check(referee, columns(&y, &x), &own, label)? != expected {
            return Err(format!("{label}: expected {}", if expected { "a result" } else { "a refusal" }));
        }
    }
    Ok(())
}
