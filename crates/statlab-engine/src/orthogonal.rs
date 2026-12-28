//! Stat › Regression › Orthogonal regression (P11), Deming's line for comparing two instruments
//! that both measure with error, as common quality software's help describes it (Fuller,
//! Measurement Error Models, 1987, section 1.3, the ratio of the error variances known):
//!
//! - With δ the variance of Y's errors over X's and m the sample variances and covariance on
//!   n − 1, the slope is [m_yy − δm_xx + √((m_yy − δm_xx)² + 4δm_xy²)]/(2m_xy) and the constant
//!   Ȳ − slope·X̄; the errors' variances σ²ₑₓ = [m_yy + δm_xx − √…]/(2δ) and δσ²ₑₓ, the true
//!   values' σ²ₓ = [√… − (m_yy − δm_xx)]/(2δ). Each is written in the form that does not cancel.
//! - The slope's variance [σ²ₓs_vv + σ²ₑₓs_vv − slope²σ⁴ₑₓ]/((n − 1)σ⁴ₓ), with s_vv =
//!   (n − 1)(δ + slope²)σ²ₑₓ/(n − 2), and the constant's s_vv/n + X̄²·V(slope); their intervals
//!   and tests by Student's t on n − 2 degrees of freedom. Common quality software takes the normal
//!   distribution, which calls two identical instruments different in 21% of studies of 6 parts and
//!   13% of 20 at 95% (either the slope or the gap at the mean); t keeps each at 5%. Two instruments
//!   that read alike have a constant of 0 and a slope of 1.
//! - Beside them the jackknife's (Linnet, Clinical Chemistry 39, 1993, pp. 424–432): the line fitted
//!   n times, each point left out once, with t on n − 2 degrees of freedom, as NIST's Dataplot gives it.
//! - δ is given, for one reading of each instrument, or estimated from repeated readings of each
//!   part: the pooled variances within the parts. The line passes through the parts' averages,
//!   whose errors' ratio is δ·kₓ/k_y with kₓ and k_y readings a part.
//! - The line at values of X with its distance from Y = X, the residuals Y − constant − slope·X
//!   over their standard deviation √((δ + slope²)σ²ₑₓ), and the least-squares line, which takes X
//!   as exact and so comes out flatter.
//!
//! The sums are in double-double on the values as they are written, each column in units of a
//! power of two, so readings a billion off keep the digits that differ. The Show-code Python is in
//! statlab-report's `scripts/orthogonal.rs`; scripts/references/orthogonalRegression.py holds the
//! numbers to mpmath's, by the covariance matrix's eigenvectors, and to NIST Dataplot's example.

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::elementary::as_written;
use statlab_core::pymath::ldexp;
use statlab_core::scipy::{t_quantile, t_upper_tail};

use crate::EngineError;

/// Points along the line and its band.
pub const LINE_POINTS: usize = 41;
/// The most values of X to read the line at.
pub const MOST_READ: usize = 1000;
const LARGEST: f64 = 1e150;
const SMALLEST: f64 = 1e-150;
/// Points whose 1 − r² is this small, in units of their size over their spread, lie on the line:
/// the rest is double-double's rounding.
const ON_THE_LINE: f64 = 1e-29;
/// Points whose leaning is this small a share of their spread have none.
const NO_LEANING: f64 = 1e-14;
/// The share of the spread left without one part, at or below which the rest are all alike.
const ONE_PART: f64 = 1e-20;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct OrthogonalInput {
    /// Each instrument's readings, a column for each repeat.
    pub y: Vec<Vec<f64>>,
    pub x: Vec<Vec<f64>>,
    /// Each part's row in the worksheet (1, 2, … when left out).
    #[serde(default)]
    pub rows: Vec<usize>,
    /// The variance of one reading's error in Y over X's; missing to estimate it from the repeats.
    #[serde(default)]
    pub ratio: Option<f64>,
    pub confidence: f64,
    /// Values of X to read the line at.
    #[serde(default)]
    pub at: Vec<f64>,
}

/// One instrument's scatter between readings of the same part.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Repeatability {
    pub readings: usize,
    pub sd: f64,
    pub df: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Estimate {
    pub estimate: f64,
    pub se: f64,
    pub z: Option<f64>,
    pub p: Option<f64>,
    pub lower: f64,
    pub upper: f64,
    /// The value two instruments that read alike have, 0 for the constant and 1 for the slope, and
    /// its test.
    pub alike: f64,
    pub alike_z: Option<f64>,
    pub alike_p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Jackknife {
    /// The mean of the estimates, corrected for the bias they show, and their standard error.
    pub corrected: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
}

/// The line at a value of X, and how far it is from Y = X there.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineAt {
    pub x: f64,
    pub fit: f64,
    pub se: f64,
    pub lower: f64,
    pub upper: f64,
    pub gap: f64,
    pub gap_lower: f64,
    pub gap_upper: f64,
    /// The test that the two read alike there.
    pub gap_p: Option<f64>,
    pub extrapolated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Apart {
    pub row: usize,
    pub x: f64,
    pub y: f64,
    pub fit: f64,
    pub residual: f64,
    pub standardized: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrthogonalOutput {
    pub n: usize,
    /// The averages of each part's readings, which the line is fitted to.
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    /// Of one reading's error, and of the averages'.
    pub ratio: f64,
    pub ratio_of_averages: f64,
    pub estimated: bool,
    pub repeat_x: Option<Repeatability>,
    pub repeat_y: Option<Repeatability>,
    pub constant: Estimate,
    pub slope: Estimate,
    pub critical: f64,
    pub jackknife_constant: Option<Jackknife>,
    pub jackknife_slope: Option<Jackknife>,
    pub jackknife_df: f64,
    pub jackknife_critical: Option<f64>,
    /// The errors' variances about the line, of the averages, and the true values' of X.
    pub error_variance_x: f64,
    pub error_variance_y: f64,
    pub true_variance_x: f64,
    pub mean_x: f64,
    pub mean_y: f64,
    pub correlation: f64,
    pub least_squares_constant: f64,
    pub least_squares_slope: f64,
    /// The line at the least, the mean and the largest X, and then at the values asked for.
    pub at: Vec<LineAt>,
    pub line: Vec<LineAt>,
    /// Each part's true readings as the line estimates them.
    pub fitted_x: Vec<f64>,
    pub fits: Vec<f64>,
    pub residuals: Vec<f64>,
    pub standardized: Vec<Option<f64>>,
    pub rows: Vec<usize>,
    pub unusual: Vec<Apart>,
}

/// A column's values and their mean, in units of 2^shift.
struct Column {
    shift: i32,
    mean: Dd,
    /// The departures from the mean.
    from: Vec<Dd>,
    values: Vec<Dd>,
}

fn column(averages: Vec<Dd>, shift: i32) -> Column {
    let n = Dd::new(averages.len() as f64);
    // From the first value, so that readings a billion off keep the digits that tell them apart.
    let first = averages[0];
    let apart: Vec<Dd> = averages.iter().map(|&v| v - first).collect();
    let center = sum(apart.iter().copied()) / n;
    Column { shift, mean: first + center, from: apart.into_iter().map(|d| d - center).collect(), values: averages }
}

/// Each part's average of its readings, and the readings' pooled scatter about them.
fn averages(readings: &[Vec<f64>], shift: i32) -> (Vec<Dd>, Option<(Dd, f64)>) {
    let k = readings.len();
    let n = readings[0].len();
    let count = Dd::new(k as f64);
    let mut within = Dd::new(0.0);
    let means = (0..n)
        .map(|i| {
            let first = as_written(readings[0][i]);
            let from: Vec<Dd> = readings.iter().map(|column| as_written(column[i]) - first).collect();
            let mean = sum(from.iter().copied()) / count;
            within = within + sum(from.iter().map(|&d| (d - mean).scale(-shift).square()));
            (first + mean).scale(-shift)
        })
        .collect();
    let df = (n * (k - 1)) as f64;
    (means, (k > 1).then(|| (within / Dd::new(df), df)))
}

/// The sums of squares and products that a line is fitted to.
#[derive(Clone, Copy)]
struct Sums {
    xx: Dd,
    yy: Dd,
    xy: Dd,
}

/// The slope, none when the points lean no way or straight up.
fn slope(s: Sums, ratio: Dd) -> Option<Dd> {
    let (tilt, root) = spread(s, ratio);
    if tilt.to_f64() >= 0.0 && s.xy.square().to_f64() <= NO_LEANING.powi(2) * (s.xx * s.yy).to_f64() {
        return None;
    }
    let two = Dd::new(2.0);
    let slope = if tilt.to_f64() > 0.0 { (tilt + root) / (two * s.xy) } else { two * ratio * s.xy / (root - tilt) };
    slope.is_finite().then_some(slope)
}

/// m_yy − δm_xx, and √((m_yy − δm_xx)² + 4δm_xy²).
fn spread(s: Sums, ratio: Dd) -> (Dd, Dd) {
    let tilt = s.yy - ratio * s.xx;
    (tilt, (tilt.square() + Dd::new(4.0) * ratio * s.xy.square()).sqrt())
}

pub fn orthogonal(input: &OrthogonalInput) -> Result<OrthogonalOutput, EngineError> {
    if !(input.confidence > 0.0 && input.confidence < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0 and 1."));
    }
    let n = input.x.first().map_or(0, Vec::len);
    if input.y.is_empty() || input.x.iter().chain(&input.y).any(|readings| readings.len() != n) {
        return Err(EngineError::new("Every column of readings must have the same number of values."));
    }
    if n < 3 {
        return Err(EngineError::new("An orthogonal regression needs at least 3 rows with a value in every column."));
    }
    let size = |readings: &[Vec<f64>]| readings.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    if input.x.iter().chain(&input.y).flatten().chain(&input.at).any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    let (size_x, size_y) = (size(&input.x), size(&input.y));
    if size_x > LARGEST || size_y > LARGEST || (size_x > 0.0 && size_x < SMALLEST) || (size_y > 0.0 && size_y < SMALLEST) {
        return Err(EngineError::new("The values are too large or too small to fit a line to: record them in other units."));
    }
    if input.at.len() > MOST_READ {
        return Err(EngineError::new(format!("The line is read at {MOST_READ} values of X at most.")));
    }
    let shift = |size: f64| if size > 0.0 { size.log2().floor() as i32 } else { 0 };
    let (shift_x, shift_y) = (shift(size_x), shift(size_y));
    let (means_x, within_x) = averages(&input.x, shift_x);
    let (means_y, within_y) = averages(&input.y, shift_y);
    let (x, y) = (column(means_x, shift_x), column(means_y, shift_y));
    let count = Dd::new(n as f64);
    let products = |a: &[Dd], b: &[Dd]| sum(a.iter().zip(b).map(|(&a, &b)| a * b));
    let s = Sums { xx: products(&x.from, &x.from), yy: products(&y.from, &y.from), xy: products(&x.from, &y.from) };
    // A spread no more than rounding is none.
    let none = |s: Dd, column: &Column| s.to_f64() <= (4.0 * f64::EPSILON * 2.0).powi(2) * 1e-10 * column.values.len() as f64;
    if none(s.xx, &x) {
        return Err(EngineError::new("X is the same in every row: a line needs parts of different sizes."));
    }
    if none(s.yy, &y) {
        return Err(EngineError::new("Y is the same in every row: a line needs parts of different sizes."));
    }

    // The ratio of the errors' variances: of one reading, and of the averages the line is fitted to.
    let (kx, ky) = (input.x.len() as f64, input.y.len() as f64);
    let repeatability = |within: Option<(Dd, f64)>, readings: usize, shift: i32| {
        within.map(|(variance, df)| Repeatability { readings, sd: ldexp(variance.sqrt().to_f64(), shift), df })
    };
    let one = match (input.ratio, within_x, within_y) {
        (Some(ratio), ..) => {
            if !(1e-300..=1e300).contains(&ratio) {
                return Err(EngineError::new("The error variance ratio must be a positive number."));
            }
            as_written(ratio).scale(2 * (shift_x - shift_y))
        }
        (None, Some((of_x, _)), Some((of_y, _))) => {
            if of_x.to_f64() <= 0.0 || of_y.to_f64() <= 0.0 {
                return Err(EngineError::new(
                    "The repeated readings of at least one instrument never differ, so they give no ratio of the errors: give the ratio.",
                ));
            }
            of_y / of_x
        }
        _ => {
            return Err(EngineError::new(
                "Give the error variance ratio, or at least two readings of every part by each instrument to estimate it from.",
            ));
        }
    };
    let ratio = one * Dd::new(kx) / Dd::new(ky);
    if !(1e-250..=1e250).contains(&ratio.to_f64()) {
        return Err(EngineError::new("The error variance ratio is too far from the readings' own scales: check it."));
    }
    let ratio_out = |r: Dd| r.scale(2 * (shift_y - shift_x)).to_f64();

    // The line.
    let (tilt, root) = spread(s, ratio);
    let Some(b1) = slope(s, ratio) else {
        return Err(EngineError::new("X and Y do not move together in these rows, so no line can be told from another."));
    };
    let b0 = y.mean - b1 * x.mean;
    let df = Dd::new((n - 1) as f64);
    let two = Dd::new(2.0);
    // Errors and true values, from products that do not cancel: 4δ(m_xx·m_yy − m_xy²) is
    // (m_yy + δm_xx)² less the root's square.
    let apart = s.xx * s.yy - s.xy.square();
    let far = |column: &Column, s: Dd| (column.mean.square() * count / s).to_f64().sqrt();
    let exact = apart.to_f64() <= ON_THE_LINE * (1.0 + far(&x, s.xx) + far(&y, s.yy)) * (s.xx * s.yy).to_f64();
    let error_x = if exact { Dd::new(0.0) } else { two * apart / (s.yy + ratio * s.xx + root) / df };
    let true_x = if tilt.to_f64() > 0.0 { two * s.xy.square() / (root + tilt) / df } else { (root - tilt) / (two * ratio) / df };
    let about = df / Dd::new((n - 2) as f64) * (ratio + b1.square()) * error_x;
    let slope_variance = ((true_x + error_x) * about - b1.square() * error_x.square()) / (df * true_x.square());
    let slope_variance = if slope_variance.to_f64() > 0.0 { slope_variance } else { Dd::new(0.0) };
    let center_variance = about / count;
    let constant_variance = center_variance + x.mean.square() * slope_variance;

    // The intervals and the tests.
    let own_df = (n - 2) as f64;
    let critical = t_quantile((1.0 + input.confidence) / 2.0, own_df);
    let wide = Dd::new(critical);
    let rise = shift_y - shift_x;
    let two_sided = |t: f64| (2.0 * t_upper_tail(t.abs(), own_df)).min(1.0);
    let estimate = |value: Dd, variance: Dd, shift: i32, alike: f64| {
        let se = variance.sqrt();
        let against = |null: Dd| {
            let z = ((value.scale(shift) - null).scale(-shift) / se).to_f64();
            (se.to_f64() > 0.0 && z.is_finite()).then_some(z)
        };
        let (z, alike_z) = (against(Dd::new(0.0)), against(Dd::new(alike)));
        Estimate {
            estimate: value.scale(shift).to_f64(),
            se: se.scale(shift).to_f64(),
            z,
            p: z.map(two_sided),
            lower: (value - wide * se).scale(shift).to_f64(),
            upper: (value + wide * se).scale(shift).to_f64(),
            alike,
            alike_z,
            alike_p: alike_z.map(two_sided),
        }
    };

    // The jackknife: the line without each point in turn.
    let without: Option<Vec<(Dd, Dd)>> = (n > 3 && !exact)
        .then(|| {
            let share = count / df;
            (0..n)
                .map(|i| {
                    let (dx, dy) = (x.from[i], y.from[i]);
                    let left = Sums { xx: s.xx - share * dx.square(), yy: s.yy - share * dy.square(), xy: s.xy - share * dx * dy };
                    // The rest are all alike in X or in Y: only this part's size makes a line.
                    let held = left.xx.to_f64() <= ONE_PART * s.xx.to_f64() || left.yy.to_f64() <= ONE_PART * s.yy.to_f64();
                    let slope = slope(left, ratio).filter(|_| !held)?;
                    Some((y.mean - dy / df - slope * (x.mean - dx / df), slope))
                })
                .collect()
        })
        .flatten();
    let jackknife_critical = without.is_some().then_some(critical);
    let jackknife = |whole: Dd, pick: fn(&(Dd, Dd)) -> Dd, shift: i32| {
        without.as_ref().zip(jackknife_critical).map(|(all, t)| {
            let from: Vec<Dd> = all.iter().map(|one| pick(one) - whole).collect();
            let mean = sum(from.iter().copied()) / count;
            let se = (sum(from.iter().map(|&d| (d - mean).square())) * df / count).sqrt();
            Jackknife {
                corrected: (whole - df * mean).scale(shift).to_f64(),
                se: se.scale(shift).to_f64(),
                lower: (whole - Dd::new(t) * se).scale(shift).to_f64(),
                upper: (whole + Dd::new(t) * se).scale(shift).to_f64(),
            }
        })
    };

    // The line where it is read.
    let (low, high) = x.values.iter().fold((x.values[0], x.values[0]), |(low, high), &v| {
        (if (v - low).to_f64() < 0.0 { v } else { low }, if (v - high).to_f64() > 0.0 { v } else { high })
    });
    let read = |at: Dd| {
        let from = at - x.mean;
        let fit = y.mean + b1 * from;
        let se = (center_variance + from.square() * slope_variance).sqrt();
        let half = wide * se;
        // How far Y is from X; what double-double's rounding leaves of equal readings is 0.
        let own = at.scale(shift_x - shift_y);
        let apart = |v: Dd| if (v - own).to_f64().abs() <= 1e-30 * own.to_f64().abs() { Dd::ZERO } else { v - own };
        let gap = |v: Dd| apart(v).scale(shift_y).to_f64();
        LineAt {
            x: at.scale(shift_x).to_f64(),
            fit: fit.scale(shift_y).to_f64(),
            se: se.scale(shift_y).to_f64(),
            lower: (fit - half).scale(shift_y).to_f64(),
            upper: (fit + half).scale(shift_y).to_f64(),
            gap: gap(fit),
            gap_p: (se.to_f64() > 0.0).then(|| two_sided((apart(fit) / se).to_f64())),
            gap_lower: gap(fit - half),
            gap_upper: gap(fit + half),
            extrapolated: (at - low).to_f64() < 0.0 || (at - high).to_f64() > 0.0,
        }
    };
    let steps = (LINE_POINTS - 1) as f64;
    let line = (0..LINE_POINTS)
        .map(|k| read(if k + 1 == LINE_POINTS { high } else { low + (high - low) * Dd::new(k as f64) / Dd::new(steps) }))
        .collect();
    let at = [low, x.mean, high].into_iter().chain(input.at.iter().map(|&v| as_written(v).scale(-shift_x))).map(read).collect();

    // Each part's distance from the line, and its true readings as the line has them.
    let scatter = ((ratio + b1.square()) * error_x).sqrt();
    let rows: Vec<usize> = if input.rows.len() == n { input.rows.clone() } else { (1..=n).collect() };
    let (mut fitted_x, mut fits, mut residuals, mut standardized, mut unusual) =
        (Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::with_capacity(n), Vec::new());
    for (i, &row) in rows.iter().enumerate() {
        let residual = y.from[i] - b1 * x.from[i];
        let true_from = x.from[i] + b1 * residual / (b1.square() + ratio);
        let fit = (y.mean + b1 * true_from).scale(shift_y).to_f64();
        let out = if exact { 0.0 } else { residual.scale(shift_y).to_f64() };
        let own = (!exact).then(|| (residual / scatter).to_f64());
        fitted_x.push((x.mean + true_from).scale(shift_x).to_f64());
        fits.push(fit);
        residuals.push(out);
        standardized.push(own);
        if let Some(own) = own.filter(|own| own.abs() > 2.0) {
            unusual.push(Apart {
                row,
                x: x.values[i].scale(shift_x).to_f64(),
                y: y.values[i].scale(shift_y).to_f64(),
                fit,
                residual: out,
                standardized: own,
            });
        }
    }
    let plain = s.xy / s.xx;
    let r = (s.xy / (s.xx * s.yy).sqrt()).to_f64();
    Ok(OrthogonalOutput {
        n,
        ratio: ratio_out(one),
        ratio_of_averages: ratio_out(ratio),
        estimated: input.ratio.is_none(),
        repeat_x: repeatability(within_x, input.x.len(), shift_x),
        repeat_y: repeatability(within_y, input.y.len(), shift_y),
        constant: estimate(b0, constant_variance, shift_y, 0.0),
        slope: estimate(b1, slope_variance, rise, 1.0),
        critical,
        jackknife_constant: jackknife(b0, |one| one.0, shift_y),
        jackknife_slope: jackknife(b1, |one| one.1, rise),
        jackknife_df: own_df,
        jackknife_critical,
        error_variance_x: error_x.scale(2 * shift_x).to_f64(),
        error_variance_y: (ratio * error_x).scale(2 * shift_y).to_f64(),
        true_variance_x: true_x.scale(2 * shift_x).to_f64(),
        mean_x: x.mean.scale(shift_x).to_f64(),
        mean_y: y.mean.scale(shift_y).to_f64(),
        correlation: r.clamp(-1.0, 1.0),
        least_squares_constant: (y.mean - plain * x.mean).scale(shift_y).to_f64(),
        least_squares_slope: plain.scale(rise).to_f64(),
        at,
        line,
        fitted_x,
        fits,
        residuals,
        standardized,
        x: x.values.iter().map(|v| v.scale(x.shift).to_f64()).collect(),
        y: y.values.iter().map(|v| v.scale(y.shift).to_f64()).collect(),
        rows,
        unusual,
    })
}
