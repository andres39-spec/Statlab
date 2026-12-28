//! Decomposition (P9, Stat › Time Series › Decomposition): a series in time order split into a
//! trend, a seasonal pattern of a given length L and what is left, by the classical method
//! (Makridakis, Wheelwright and Hyndman, Forecasting: Methods and Applications, 3rd ed., Wiley,
//! 1998, section 4/2), with the seasonal indices taken as the medians of the raw seasonal values,
//! as common quality software's methods page describes.
//!
//! 1. The centered moving average of length L: the mean of L values about each point, or for an
//!    even L the 2 × L average, (½yₜ₋ₗ/₂ + yₜ₋ₗ/₂₊₁ + … + yₜ₊ₗ/₂₋₁ + ½yₜ₊ₗ/₂)/L; none for the
//!    first and last ⌊L/2⌋ points.
//! 2. The raw seasonal values, each value over its moving average (multiplicative) or less it
//!    (additive).
//! 3. Each season's median of its raw values, rescaled so the medians average 1 (multiplicative)
//!    or 0 (additive): the seasonal indices.
//! 4. The seasonally adjusted data, each value over (or less) its season's index; the trend, the
//!    least-squares line Tₜ = b₀ + b₁·t through them (trend plus seasonal), or their mean (seasonal
//!    only, where common quality software's help does not say what it fits).
//! 5. The fits Tₜ·Sₜ (or Tₜ + Sₜ), the residuals yₜ − fit, the detrended data yₜ/Tₜ (or yₜ − Tₜ),
//!    the seasonally adjusted and detrended data yₜ/(TₜSₜ) (or yₜ − Tₜ − Sₜ), the forecasts the
//!    trend times (or plus) each future period's index, and MAPE, MAD and MSD.
//!
//! The values are worked as departures from the first one (exactly, for values of one size), so a
//! series a billion off keeps the digits in which its values differ.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::double_double::Dd;
use statlab_core::least_squares::least_squares;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::trend_analysis::accuracy;

/// The longest series the analysis takes.
pub const MOST_VALUES: usize = 100_000;
/// The longest season.
pub const MOST_LENGTH: usize = 1000;
/// The most forecasts.
pub const MOST_FORECASTS: usize = 1000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecompositionInput {
    pub values: Vec<Option<f64>>,
    /// The number of periods in one season.
    pub length: f64,
    /// "multiplicative" or "additive".
    pub model: String,
    /// "trend" (trend plus seasonal) or "seasonal" (seasonal only).
    #[serde(default = "trend")]
    pub components: String,
    /// The first value's place in the season, 1 to L.
    #[serde(default = "one")]
    pub first: f64,
    #[serde(default)]
    pub forecasts: f64,
    /// The last row decomposed, counted from 1; all the rows when missing.
    #[serde(default)]
    pub origin: Option<f64>,
}

fn trend() -> String {
    "trend".to_owned()
}

fn one() -> f64 {
    1.0
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn whole(x: f64) -> bool {
    x.is_finite() && x.fract() == 0.0
}

/// The median of a list (not empty).
fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    if n % 2 == 1 { values[n / 2] } else { (values[n / 2 - 1] + values[n / 2]) / 2.0 }
}

fn maybe(x: Option<f64>) -> Value {
    x.filter(|x| x.is_finite()).map_or(Value::Null, |x| json!(x))
}

/// The trend line (or the level) at a period, as a departure from the first value.
type Line = Box<dyn Fn(f64) -> f64>;

pub fn decomposition(input: &DecompositionInput) -> Result<Value, EngineError> {
    let multiplicative = match input.model.as_str() {
        "multiplicative" => true,
        "additive" => false,
        _ => return Err(err("The model is multiplicative or additive.")),
    };
    let with_trend = match input.components.as_str() {
        "trend" => true,
        "seasonal" => false,
        _ => return Err(err("The components are the trend and the seasonal pattern, or the seasonal pattern only.")),
    };
    if !whole(input.length) || input.length < 2.0 || input.length > MOST_LENGTH as f64 {
        return Err(EngineError::new(format!("The seasonal length is a whole number from 2 to {MOST_LENGTH}.")));
    }
    let season = input.length as usize;
    if !whole(input.first) || input.first < 1.0 || input.first > input.length {
        return Err(EngineError::new(format!("The first value's place in the season is a whole number from 1 to {season}.")));
    }
    let first = input.first as usize - 1;
    if !(whole(input.forecasts) && input.forecasts >= 0.0) {
        return Err(err("The number of forecasts is a whole number, 0 or more."));
    }
    let forecasts = input.forecasts as usize;
    if forecasts > MOST_FORECASTS {
        return Err(EngineError::new(format!("Ask for at most {MOST_FORECASTS} forecasts.")));
    }
    let mut values: Vec<Option<f64>> = input.values.iter().map(|v| v.filter(|x| x.is_finite())).collect();
    while values.last().is_some_and(Option::is_none) {
        values.pop();
    }
    if values.len() > MOST_VALUES {
        return Err(EngineError::new(format!("Decomposition takes at most {MOST_VALUES} values.")));
    }
    let n = match input.origin {
        None => values.len(),
        Some(o) => {
            if !(whole(o) && o >= 1.0) || o as usize > values.len() {
                return Err(EngineError::new(format!("The forecast origin is a row from 1 to {}, the last value.", values.len())));
            }
            o as usize
        }
    };
    if let Some(row) = values[..n].iter().position(Option::is_none) {
        return Err(EngineError::new(format!(
            "Decomposition needs every value of the series; row {} is missing. Fill it in or start the series after it.",
            row + 1
        )));
    }
    let y: Vec<f64> = values[..n].iter().map(|v| v.unwrap_or(0.0)).collect();
    if n < 2 * season {
        return Err(EngineError::new(format!("Decomposition needs at least two full seasons, {} values.", 2 * season)));
    }
    if multiplicative && y.iter().any(|&v| v <= 0.0) {
        return Err(err("A multiplicative decomposition needs every value above 0; use the additive model."));
    }
    let base = y[0];
    // The departures from the first value; exact when the values are of one size.
    let x: Vec<f64> = y.iter().map(|v| v - base).collect();
    if x.iter().any(|v| !v.is_finite()) {
        return Err(err("The values are too far apart to work with."));
    }
    let season_of = |t: usize| (first + t) % season; // t from 0

    // 1. The centered moving average, as a departure from the first value.
    let half = season / 2;
    let mut average: Vec<Option<f64>> = vec![None; n];
    for t in half..n - half {
        let m = if season % 2 == 1 {
            fsum(x[t - half..=t + half].iter().copied()) / season as f64
        } else {
            fsum(x[t - half + 1..t + half].iter().copied().chain([x[t - half] / 2.0, x[t + half] / 2.0])) / season as f64
        };
        average[t] = Some(m);
    }
    // 2. The raw seasonal values.
    let raw: Vec<Option<f64>> = (0..n)
        .map(|t| {
            average[t].map(|m| {
                let d = x[t] - m;
                if multiplicative { 1.0 + d / (base + m) } else { d }
            })
        })
        .collect();
    // 3. The medians and the seasonal indices.
    let mut by_season: Vec<Vec<f64>> = vec![Vec::new(); season];
    for t in 0..n {
        if let Some(r) = raw[t] {
            by_season[season_of(t)].push(r);
        }
    }
    let medians: Vec<f64> = by_season.iter_mut().map(|v| median(v)).collect();
    let indices: Vec<f64> = if multiplicative {
        let total = fsum(medians.iter().copied());
        if total.is_nan() || total <= 0.0 {
            return Err(err("The seasonal medians add up to 0 or less, so they cannot be scaled to average 1."));
        }
        medians.iter().map(|m| m * season as f64 / total).collect()
    } else {
        let mean = fsum(medians.iter().copied()) / season as f64;
        medians.iter().map(|m| m - mean).collect()
    };
    // 4. The seasonally adjusted data and the trend, as departures from the first value.
    let seasonal: Vec<f64> = (0..n).map(|t| indices[season_of(t)]).collect();
    let adjusted_x: Vec<f64> = (0..n).map(|t| if multiplicative { y[t] / seasonal[t] - base } else { x[t] - seasonal[t] }).collect();
    let (coefficients, level, line): (Option<Vec<f64>>, Option<f64>, Line) = if with_trend {
        let time: Vec<Dd> = (1..=n).map(|t| Dd::new(t as f64)).collect();
        let fit = least_squares(&[vec![Dd::ONE; n], time], &adjusted_x, None);
        let (c0, c1) = (fit.coefficients[0], fit.coefficients[1]);
        // b₀ in the data's units: the first value plus the line's intercept, in double-double.
        let b0 = (Dd::new(base) + Dd::new(c0)).to_f64();
        (Some(vec![b0, c1]), None, Box::new(move |t: f64| (Dd::new(c0) + Dd::product(c1, t)).to_f64()))
    } else {
        let mean = fsum(adjusted_x.iter().copied()) / n as f64;
        (None, Some((Dd::new(base) + Dd::new(mean)).to_f64()), Box::new(move |_| mean))
    };
    // 5. The components, fits and residuals.
    let trend_x: Vec<f64> = (1..=n).map(|t| line(t as f64)).collect();
    let trend: Vec<f64> = trend_x.iter().map(|d| (Dd::new(base) + Dd::new(*d)).to_f64()).collect();
    let fit_of = |trend_dep: f64, index: f64| -> f64 {
        if multiplicative {
            (Dd::new(base) + Dd::new(trend_dep)).mul_f64(index).to_f64()
        } else {
            (Dd::new(base) + Dd::new(trend_dep) + Dd::new(index)).to_f64()
        }
    };
    let fits: Vec<f64> = (0..n).map(|t| fit_of(trend_x[t], seasonal[t])).collect();
    // Each residual as a departure from the first value less the fit's, in double-double.
    let residuals: Vec<f64> = (0..n)
        .map(|t| {
            if multiplicative {
                (Dd::new(x[t]) - ((Dd::new(base) + Dd::new(trend_x[t])).mul_f64(seasonal[t]) - Dd::new(base))).to_f64()
            } else {
                (Dd::new(x[t]) - Dd::new(trend_x[t]) - Dd::new(seasonal[t])).to_f64()
            }
        })
        .collect();
    let detrended: Vec<Value> = (0..n)
        .map(|t| {
            if multiplicative {
                maybe((trend[t] > 0.0).then(|| y[t] / trend[t]))
            } else {
                json!((Dd::new(x[t]) - Dd::new(trend_x[t])).to_f64())
            }
        })
        .collect();
    let adjusted: Vec<f64> = (0..n).map(|t| (Dd::new(base) + Dd::new(adjusted_x[t])).to_f64()).collect();
    let both: Vec<Value> =
        (0..n).map(|t| if multiplicative { maybe((fits[t] > 0.0).then(|| y[t] / fits[t])) } else { json!(residuals[t]) }).collect();
    let observed: Vec<Option<f64>> = y.iter().map(|v| Some(*v)).collect();
    let errors: Vec<Option<f64>> = residuals.iter().map(|e| Some(*e)).collect();
    let (mape, mad, msd) = accuracy(&observed, &errors);
    let periods: Vec<usize> = (n + 1..=n + forecasts).collect();
    let ahead: Vec<Value> = periods.iter().map(|&t| maybe(Some(fit_of(line(t as f64), indices[season_of(t - 1)])))).collect();
    let actual: Vec<Value> = periods.iter().map(|&t| values.get(t - 1).copied().flatten().map_or(Value::Null, |v| json!(v))).collect();
    let on_base = |v: Option<f64>| v.map(|d| (Dd::new(base) + Dd::new(d)).to_f64());
    Ok(json!({
        "model": input.model,
        "components": input.components,
        "seasonalLength": season,
        "first": first + 1,
        "length": n,
        "values": y,
        "seasons": (0..n).map(|t| season_of(t) + 1).collect::<Vec<_>>(),
        "movingAverage": average.iter().map(|m| maybe(on_base(*m))).collect::<Vec<_>>(),
        "raw": raw.iter().map(|r| maybe(*r)).collect::<Vec<_>>(),
        "medians": medians,
        "indices": indices,
        "coefficients": coefficients,
        "level": level,
        "trend": trend,
        "seasonal": seasonal,
        "fits": fits,
        "residuals": residuals,
        "detrended": detrended,
        "adjusted": adjusted,
        "adjustedDetrended": both,
        "mape": mape,
        "mad": mad,
        "msd": msd,
        "forecastPeriods": periods,
        "forecasts": ahead,
        "actual": actual,
    }))
}
