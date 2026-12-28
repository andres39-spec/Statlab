//! The VDA 5 study (P8f): an uncertainty budget for a measurement system (MS) and a measurement
//! process (MP), its expanded uncertainties and the capability ratios Q_MS and Q_MP, after the
//! GUM's rules for standard uncertainties (JCGM 100:2008) as VDA volume 5 and ISO 22514-7 apply them.
//!
//! - Each component's standard uncertainty u from how it was found: a standard deviation as it is,
//!   an expanded uncertainty U over its coverage factor k, the half-width a of limits with no
//!   preferred value inside them as a/√3 (a rectangular distribution), and a resolution RE as
//!   RE/√12. Readings of a reference standard, if given, add the measurement system's repeatability
//!   (their standard deviation) and bias (|x̄ − x_ref|/√3).
//! - Resolution and repeatability show the same scatter, so of the components of those kinds only
//!   the largest counts: among the system's for u_MS, among all for u_MP.
//! - u_MS is the root sum of squares of the system's components; u_MP of the system's and the
//!   process's together. U = k·u (k = 2 by default), Q = 2U/TOL, and the conformance zone, where a
//!   measured value proves conformance (ISO 14253-1), runs from LSL + U_MP to USL − U_MP.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most components a budget takes.
pub const MOST_COMPONENTS: usize = 50;
/// The most readings of the reference.
pub const MOST_READINGS: usize = 100_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Component {
    pub name: String,
    /// "ms" (the measurement system) or "mp" (the measurement process).
    pub stage: String,
    /// "standard", "expanded", "rectangular", "resolution" or "repeatability".
    pub kind: String,
    pub value: f64,
    /// An expanded uncertainty's coverage factor.
    #[serde(default)]
    pub k: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vda5Input {
    #[serde(default)]
    pub components: Vec<Component>,
    /// Readings of a reference standard, and its value.
    #[serde(default)]
    pub readings: Vec<Option<f64>>,
    #[serde(default)]
    pub reference: Option<f64>,
    #[serde(default)]
    pub lsl: Option<f64>,
    #[serde(default)]
    pub usl: Option<f64>,
    /// The tolerance, when the limits are not both given.
    #[serde(default)]
    pub tolerance: Option<f64>,
    #[serde(default = "two")]
    pub k: f64,
    /// The largest Q_MS, Q_MP and resolution share that pass, as fractions.
    #[serde(default = "q_ms_limit")]
    pub q_ms_limit: f64,
    #[serde(default = "q_mp_limit")]
    pub q_mp_limit: f64,
    #[serde(default = "resolution_limit")]
    pub resolution_limit: f64,
}

fn two() -> f64 {
    2.0
}

fn q_ms_limit() -> f64 {
    0.15
}

fn q_mp_limit() -> f64 {
    0.30
}

fn resolution_limit() -> f64 {
    0.05
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

/// √(Σ u²), each u scaled by the largest so that neither squares nor sums overflow or underflow.
fn root_sum_squares(us: &[f64]) -> f64 {
    let top = us.iter().fold(0.0_f64, |a, &b| a.max(b));
    if top == 0.0 {
        return 0.0;
    }
    top * fsum(us.iter().map(|u| (u / top) * (u / top))).sqrt()
}

pub fn vda5(input: &Vda5Input) -> Result<Value, EngineError> {
    let k = input.k;
    if !(k > 0.0 && k.is_finite()) {
        return Err(err("The coverage factor must be above 0."));
    }
    let tolerance = match (input.lsl, input.usl) {
        (Some(l), Some(u)) if l.is_finite() && u.is_finite() => {
            if l >= u {
                return Err(err("The lower specification limit must be below the upper one."));
            }
            u - l
        }
        _ => match input.tolerance {
            Some(t) if t > 0.0 && t.is_finite() => t,
            _ => return Err(err("Give both specification limits or the tolerance's width.")),
        },
    };
    if !tolerance.is_finite() {
        return Err(err("The tolerance is too large to work with."));
    }
    for (name, limit) in [("Q_MS", input.q_ms_limit), ("Q_MP", input.q_mp_limit), ("resolution", input.resolution_limit)] {
        if !(limit > 0.0 && limit < 1.0) {
            return Err(EngineError::new(format!("The largest {name} must lie between 0% and 100%.")));
        }
    }
    if input.components.len() > MOST_COMPONENTS {
        return Err(EngineError::new(format!("A budget takes at most {MOST_COMPONENTS} components.")));
    }
    // (name or source, stage, kind, value, k, u)
    let mut rows: Vec<(Value, String, String, f64, Option<f64>, f64)> = Vec::new();
    for c in &input.components {
        if !matches!(c.stage.as_str(), "ms" | "mp") {
            return Err(err("Each component belongs to the measurement system (ms) or the measurement process (mp)."));
        }
        if !(c.value >= 0.0 && c.value.is_finite()) {
            return Err(err("Each component's value must be a number of 0 or more."));
        }
        let u = match c.kind.as_str() {
            "standard" | "repeatability" => c.value,
            "expanded" => {
                let factor = c.k.unwrap_or(2.0);
                if !(factor > 0.0 && factor.is_finite()) {
                    return Err(err("An expanded uncertainty's coverage factor must be above 0."));
                }
                c.value / factor
            }
            "rectangular" => c.value / 3.0_f64.sqrt(),
            "resolution" => c.value / 12.0_f64.sqrt(),
            _ => return Err(err("A component is a standard deviation, an expanded uncertainty, limits, a resolution or a repeatability.")),
        };
        let k = (c.kind == "expanded").then(|| c.k.unwrap_or(2.0));
        rows.push((json!(c.name), c.stage.clone(), c.kind.clone(), c.value, k, u));
    }
    let readings: Vec<f64> = input.readings.iter().flatten().copied().collect();
    let mut reference_study = Value::Null;
    if !input.readings.is_empty() {
        if readings.len() > MOST_READINGS {
            return Err(EngineError::new(format!("The study takes at most {MOST_READINGS} readings.")));
        }
        let Some(reference) = input.reference.filter(|r| r.is_finite()) else {
            return Err(err("Give the reference standard's value for its readings."));
        };
        if readings.len() < 2 || readings.iter().any(|v| !v.is_finite()) {
            return Err(err("The reference needs at least two readings, each a number."));
        }
        let n = readings.len() as f64;
        // The mean and standard deviation from the departures from the first reading, so values far
        // from 0 keep the digits that differ.
        let origin = readings[0];
        let departures: Vec<f64> = readings.iter().map(|v| v - origin).collect();
        let shift = fsum(departures.iter().copied()) / n;
        let mean = origin + shift;
        let s = (fsum(departures.iter().map(|d| (d - shift) * (d - shift))) / (n - 1.0)).sqrt();
        let bias = shift + (origin - reference);
        rows.push((json!({ "source": "repeatability" }), "ms".to_owned(), "repeatability".to_owned(), s, None, s));
        rows.push((json!({ "source": "bias" }), "ms".to_owned(), "rectangular".to_owned(), bias.abs(), None, bias.abs() / 3.0_f64.sqrt()));
        reference_study = json!({ "n": readings.len(), "mean": mean, "sd": s, "reference": reference, "bias": bias });
    }
    if !rows.iter().any(|row| row.1 == "ms") {
        return Err(err("Give at least one component of the measurement system, or readings of a reference standard."));
    }
    if rows.iter().any(|row| !row.5.is_finite()) {
        return Err(err("A component is too large to work with."));
    }
    let overlaps = |kind: &str| kind == "resolution" || kind == "repeatability";
    // Of the overlapping components, the largest of each stage's set counts.
    let largest = |stages: &[&str]| -> Option<usize> {
        rows.iter()
            .enumerate()
            .filter(|(_, row)| stages.contains(&row.1.as_str()) && overlaps(&row.2))
            .fold(None, |best: Option<(usize, f64)>, (i, row)| match best {
                Some((_, u)) if u >= row.5 => best,
                _ => Some((i, row.5)),
            })
            .map(|(i, _)| i)
    };
    let (top_ms, top_mp) = (largest(&["ms"]), largest(&["ms", "mp"]));
    let used_ms: Vec<bool> = rows.iter().enumerate().map(|(i, row)| row.1 == "ms" && (!overlaps(&row.2) || Some(i) == top_ms)).collect();
    let used_mp: Vec<bool> = rows.iter().enumerate().map(|(i, row)| !overlaps(&row.2) || Some(i) == top_mp).collect();
    let pick = |used: &[bool]| -> Vec<f64> { rows.iter().zip(used).filter(|(_, u)| **u).map(|(row, _)| row.5).collect() };
    let u_ms = root_sum_squares(&pick(&used_ms));
    let u_mp = root_sum_squares(&pick(&used_mp));
    let (big_ms, big_mp) = (k * u_ms, k * u_mp);
    let (q_ms, q_mp) = (2.0 * big_ms / tolerance, 2.0 * big_mp / tolerance);
    let share = |u: f64, of: f64| if of > 0.0 { (u / of) * (u / of) } else { 0.0 };
    let components: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(i, (name, stage, kind, value, factor, u))| {
            json!({
                "name": name, "stage": stage, "kind": kind, "value": value, "k": factor, "u": u,
                "usedMs": used_ms[i], "usedMp": used_mp[i],
                "shareMs": if used_ms[i] { json!(share(*u, u_ms)) } else { Value::Null },
                "shareMp": if used_mp[i] { json!(share(*u, u_mp)) } else { Value::Null },
            })
        })
        .collect();
    let resolution =
        rows.iter().filter(|row| row.2 == "resolution").map(|row| row.3).fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))));
    let ends = if input.lsl.is_some() && input.usl.is_some() { 2.0 } else { 1.0 };
    let conformance = match (input.lsl, input.usl) {
        (Some(l), Some(u)) => json!({ "lower": l + big_mp, "upper": u - big_mp }),
        (Some(l), None) => json!({ "lower": l + big_mp, "upper": null }),
        (None, Some(u)) => json!({ "lower": null, "upper": u - big_mp }),
        _ => Value::Null,
    };
    let has_mp = rows.iter().any(|row| row.1 == "mp");
    Ok(json!({
        "components": components,
        "reference": reference_study,
        "tolerance": tolerance,
        "lsl": input.lsl,
        "usl": input.usl,
        "k": k,
        "uMs": u_ms,
        "bigUMs": big_ms,
        "qMs": q_ms,
        "uMp": u_mp,
        "bigUMp": big_mp,
        "qMp": q_mp,
        "hasMp": has_mp,
        "qMsLimit": input.q_ms_limit,
        "qMpLimit": input.q_mp_limit,
        "resolutionLimit": input.resolution_limit,
        "resolution": resolution,
        "resolutionShare": resolution.map(|re| re / tolerance),
        "msCapable": q_ms <= input.q_ms_limit,
        "mpCapable": q_mp <= input.q_mp_limit,
        "resolutionOk": resolution.map(|re| re / tolerance <= input.resolution_limit),
        "conformance": conformance,
        // Each limit given pulls the zone in by U_MP; a single limit only once.
        "conformanceShare": (tolerance - ends * big_mp) / tolerance,
    }))
}
