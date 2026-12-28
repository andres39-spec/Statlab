//! Stat › Quality Tools › Gage Study › EMP crossed: Wheeler's evaluation of the measurement
//! process (EMP III, 2006) for a crossed study of a parts, k operators and n trials, by the
//! methods common quality software's help describes, with exact decision limits where it takes approximations.
//!
//! - The variance components come from the crossed gage R&R (`gage::gage_crossed`), by the ANOVA
//!   method (with the part × operator interaction when its p-value is below α) or by Xbar and R:
//!   test-retest error (repeatability), operator (reproducibility), the interaction, and part,
//!   with each one's share of their total.
//! - The EMP statistics: the test-retest error σₑ, its degrees of freedom (the error's in the
//!   analysis of variance; for Xbar and R, Patnaik's ν for ak ranges of n values, which solves
//!   Γ((ν + 1)/2)²·2/(ν·Γ(ν/2)²) = d₂²/(d₂² + d₃²/g), the table the MSA manual rounds), the
//!   probable error 0.67449σₑ (Φ⁻¹(0.75) to every digit), and the intraclass correlations part /
//!   (part + test-retest), with the operator's bias added below, and with the interaction too
//!   when it is kept; each is a class (first from 0.8, second from 0.5, third from 0.2, else
//!   fourth) with its attenuation of process signals, 1 − √ICC; the bias impact is the first less
//!   the second, and the bias and interaction impact the first less the third.
//! - The effective resolution: 0.1, 0.22 and 2.2 probable errors against the measurement
//!   increment, which is one unit of the last decimal place any measurement uses (as its shortest
//!   digits write it) or the user's, and the power of ten between 0.22 and 2.2 probable errors.
//! - The charts by operator: the repeatability chart (each part's range, R̄ with D₃R̄ and D₄R̄, or
//!   with nine trials or more each standard deviation, S̄ with B₃S̄ and B₄S̄), the signal-to-noise
//!   chart (each part's average about the grand average ± 3σ/√n, σ = R̄/d₂ or S̄/c₄), the
//!   parallelism plot (the same averages), the analysis of main effects (each operator's average
//!   about the grand average ± h·σₑ·√((k − 1)/(kan)), h Nelson's exact critical value of the
//!   analysis of means for k levels on σₑ's degrees of freedom, where common quality software's help takes
//!   Student's t(α/2) for each operator alone) and the analysis of mean ranges (each operator's
//!   mean range, or its pooled standard deviation, against the beta form of the analysis of means
//!   for variances, Wludyka and Nelson 1997: R̄ⱼ²/ΣR̄ᵢ² between the α/(2k) and 1 − α/(2k) points of
//!   Beta(ν/2, (k − 1)ν/2), each mean range a scaled χ on Patnaik's ν, or Sⱼ² of a(n − 1) degrees
//!   of freedom exactly; with two operators, whose points mirror each other, α/2 on each side,
//!   where common quality software's help takes Wheeler's table for ranges and a chi-square interval about S̄).
//!
//! Values past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units of a power of two, as the gage
//! studies' are. The Show-code Python (statlab-report's `scripts/emp.rs`) computes the same with
//! NumPy and SciPy, and scripts/references/empCrossed.py holds the engine to mpmath on StatLab's own
//! micrometer study, checked against statsmodels' analysis of variance.

use serde::{Deserialize, Serialize};
use statlab_core::anom::anom_isf;
use statlab_core::constants::{c4, range_constants};
use statlab_core::incomplete::beta_inc_inv;
use statlab_core::pymath::{ldexp, lgamma};
use statlab_core::roots::brentq;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{centred, unit_shift};
use crate::gage::{AnovaRow, GageInput, GageMethod, gage_crossed};

/// Φ⁻¹(0.75): the probable error is this many standard deviations.
pub const PROBABLE: f64 = 0.674_489_750_196_081_7;

/// The most trials a part takes for the charts of ranges; from one more, standard deviations.
pub const MOST_RANGE_TRIALS: usize = 8;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EmpInput {
    /// Each part's trials by each operator: `cells[part][operator][trial]`.
    pub cells: Vec<Vec<Vec<f64>>>,
    pub method: GageMethod,
    /// The interaction is removed when its p-value is at least α.
    pub alpha: f64,
    /// The chance of a false alarm for the decision limits of the analyses of main effects and
    /// mean ranges.
    pub decision: f64,
    /// The measurement increment, when the user gives it.
    pub increment: Option<f64>,
}

/// A source of variation with its share.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmpComponent {
    pub source: &'static str,
    pub variance: f64,
    pub percent: Option<f64>,
    pub stdev: f64,
}

/// An intraclass correlation with its class.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Intraclass {
    /// "noBias", "withBias" or "withInteraction".
    pub kind: &'static str,
    pub value: f64,
    /// 1 (first class) to 4 (fourth).
    pub class: u8,
    pub attenuation: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Resolution {
    pub lower: f64,
    pub smallest: f64,
    pub increment: f64,
    /// Whether the user gave the increment.
    pub given: bool,
    pub largest: f64,
    /// The power of ten between the smallest and largest effective increments.
    pub recommended: f64,
}

/// The charts by operator.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmpCharts {
    /// "range" or "stdev": what the repeatability chart and the analysis of mean ranges plot.
    pub spread: &'static str,
    /// Each operator's spread of each part's trials: `spreads[operator][part]`.
    pub spreads: Vec<Vec<f64>>,
    pub spread_center: f64,
    pub spread_lower: f64,
    pub spread_upper: f64,
    /// Each operator's average of each part's trials.
    pub means: Vec<Vec<f64>>,
    pub grand: f64,
    pub mean_lower: f64,
    pub mean_upper: f64,
    pub operator_means: Vec<f64>,
    pub part_means: Vec<f64>,
    /// The analysis of main effects' critical value and decision limits.
    pub anome_h: f64,
    pub anome_lower: f64,
    pub anome_upper: f64,
    /// Each operator's mean range, or pooled standard deviation.
    pub operator_spreads: Vec<f64>,
    pub anomr_center: f64,
    pub anomr_lower: f64,
    pub anomr_upper: f64,
    /// The degrees of freedom of each operator's spread.
    pub anomr_df: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmpOutput {
    pub anova: Option<Vec<AnovaRow>>,
    pub reduced: Option<Vec<AnovaRow>>,
    pub interaction: bool,
    pub components: Vec<EmpComponent>,
    pub test_retest: f64,
    pub df: f64,
    pub probable_error: f64,
    pub intraclass: Vec<Intraclass>,
    pub bias_impact: Option<f64>,
    pub interaction_impact: Option<f64>,
    pub resolution: Resolution,
    pub mean: f64,
    pub charts: EmpCharts,
}

/// ln of (E[χ_ν]/√ν)², 2·[ln Γ((ν + 1)/2) − ln Γ(ν/2)] + ln(2/ν), from ν = 20 on by its
/// asymptotic series in a = ν/2 (the Bernoulli polynomials' B_k(½) − B_k(0)), where the two
/// log-gammas would cancel.
pub fn ln_chi_mean_squared(nu: f64) -> f64 {
    let a = nu / 2.0;
    if a < 10.0 {
        return 2.0 * (lgamma(a + 0.5) - lgamma(a)) - a.ln();
    }
    let w = 1.0 / (a * a);
    2.0 * (-1.0 / 8.0 + w * (1.0 / 192.0 + w * (-1.0 / 640.0 + w * (17.0 / 14336.0 + w * (-31.0 / 18432.0 + w * (691.0 / 180224.0)))))) / a
}

/// Patnaik's degrees of freedom for the average of g ranges of m values, which the MSA manual's
/// Appendix C rounds: the ν with (E[χ_ν]/√ν)² = d₂²/(d₂² + d₃²/g).
pub fn patnaik_df(g: usize, m: usize) -> f64 {
    let (d2, d3) = range_constants(m as u32);
    let c = d3 * d3 / (g as f64 * d2 * d2);
    let target = -c.ln_1p();
    let gap = |nu: f64| ln_chi_mean_squared(nu) - target;
    brentq(gap, 1e-3, 10.0 / c + 10.0, 1e-300, 4.0 * f64::EPSILON, 300).map_or(f64::NAN, |root| root.root)
}

/// The class of an intraclass correlation: 1 from 0.8, 2 from 0.5, 3 from 0.2, else 4.
pub fn class_of(icc: f64) -> u8 {
    if icc >= 0.8 {
        1
    } else if icc >= 0.5 {
        2
    } else if icc >= 0.2 {
        3
    } else {
        4
    }
}

/// One unit of the last decimal place a value's shortest digits use, or 1 for whole numbers.
pub fn increment_of(values: impl IntoIterator<Item = f64>) -> f64 {
    let places = values
        .into_iter()
        .map(|v| {
            let text = format!("{}", v.abs());
            text.split_once('.').map_or(0, |(_, decimals)| decimals.trim_end_matches('0').len())
        })
        .max()
        .unwrap_or(0);
    power_of_ten(-(places as i32))
}

/// 10^p, correctly rounded.
fn power_of_ten(p: i32) -> f64 {
    format!("1e{p}").parse().unwrap_or(f64::NAN)
}

/// The power of ten at or above x, for x > 0; none (NaN) for 0 or less, and x itself past the
/// largest double.
fn power_at_or_above(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return f64::NAN;
    }
    if x.is_infinite() {
        return x;
    }
    let mut p = x.log10().ceil() as i32;
    while power_of_ten(p - 1) >= x {
        p -= 1;
    }
    while power_of_ten(p) < x {
        p += 1;
    }
    power_of_ten(p)
}

/// The largest value less the smallest.
fn range(values: &[f64]) -> f64 {
    values.iter().copied().fold(f64::NEG_INFINITY, f64::max) - values.iter().copied().fold(f64::INFINITY, f64::min)
}

/// An EMP crossed study.
pub fn emp_crossed(input: &EmpInput) -> Result<EmpOutput, EngineError> {
    let b = input.cells.first().map_or(0, Vec::len);
    if b < 2 && !input.cells.is_empty() {
        return Err(EngineError::new("An EMP study needs at least 2 operators."));
    }
    if !(input.decision > 0.0 && input.decision < 1.0) {
        return Err(EngineError::new("The chance of a false alarm for the decision limits must be above 0 and below 1."));
    }
    if input.increment.is_some_and(|i| !(i > 0.0 && i.is_finite())) {
        return Err(EngineError::new("The measurement increment must be a positive number."));
    }
    let gage_input = |cells: Vec<Vec<Vec<f64>>>| GageInput {
        cells,
        method: input.method,
        alpha: input.alpha,
        multiplier: 6.0,
        lower: None,
        upper: None,
        tolerance: None,
        historical: None,
    };
    // The checks of a crossed gage R&R study: at least 2 parts, 2 trials, balanced, numbers.
    gage_crossed(&gage_input(input.cells.clone()))
        .map_err(|error| EngineError::new(error.to_string().replace("A gage R&R study", "An EMP study")))?;
    let (increment, given) = match input.increment {
        Some(increment) => (increment, true),
        None => (increment_of(input.cells.iter().flatten().flatten().copied()), false),
    };
    let shift = unit_shift(input.cells.iter().flatten().flatten());
    let scale = |v: f64| ldexp(v, shift);
    let cells: Vec<Vec<Vec<f64>>> =
        input.cells.iter().map(|part| part.iter().map(|trials| trials.iter().map(|&y| scale(y)).collect()).collect()).collect();
    let gage = gage_crossed(&gage_input(cells.clone()))?;
    let mut output = in_units(input, &cells, gage, scale(increment))?;
    output.resolution.given = given;
    if shift != 0 {
        scale_back(&mut output, shift);
    }
    Ok(output)
}

fn scale_back(output: &mut EmpOutput, shift: i32) {
    let back = |v: &mut f64| *v = ldexp(*v, -shift);
    let back2 = |v: &mut f64| *v = ldexp(*v, -2 * shift);
    for row in output.anova.iter_mut().chain(output.reduced.iter_mut()).flatten() {
        back2(&mut row.ss);
        if let Some(ms) = row.ms.as_mut() {
            back2(ms);
        }
    }
    for row in &mut output.components {
        back2(&mut row.variance);
        back(&mut row.stdev);
    }
    back(&mut output.test_retest);
    back(&mut output.probable_error);
    back(&mut output.mean);
    let r = &mut output.resolution;
    for v in [&mut r.lower, &mut r.smallest, &mut r.increment, &mut r.largest] {
        back(v);
    }
    // The recommended power of ten is found again in the data's own units.
    r.recommended = power_at_or_above(r.smallest);
    let c = &mut output.charts;
    for v in c.spreads.iter_mut().chain(c.means.iter_mut()).flatten() {
        back(v);
    }
    for v in c.operator_means.iter_mut().chain(c.part_means.iter_mut()).chain(c.operator_spreads.iter_mut()) {
        back(v);
    }
    for v in [
        &mut c.spread_center,
        &mut c.spread_lower,
        &mut c.spread_upper,
        &mut c.grand,
        &mut c.mean_lower,
        &mut c.mean_upper,
        &mut c.anome_lower,
        &mut c.anome_upper,
        &mut c.anomr_center,
        &mut c.anomr_lower,
        &mut c.anomr_upper,
    ] {
        back(v);
    }
}

fn in_units(input: &EmpInput, cells: &[Vec<Vec<f64>>], gage: crate::gage::GageOutput, increment: f64) -> Result<EmpOutput, EngineError> {
    let (a, k, n) = (cells.len(), cells[0].len(), cells[0][0].len());
    let variance = |source: &str| gage.components.iter().find(|row| row.source == source).map(|row| row.variance);
    let repeat = variance("repeatability").unwrap_or(0.0);
    let operator = match input.method {
        GageMethod::Anova => variance("operator").unwrap_or(0.0),
        GageMethod::XbarR => variance("reproducibility").unwrap_or(0.0),
    };
    let interaction = variance("interaction").filter(|_| gage.interaction);
    let part = variance("part").unwrap_or(0.0);
    let total = repeat + operator + interaction.unwrap_or(0.0) + part;
    let mut sources = vec![("testRetest", repeat), ("operator", operator)];
    if let Some(inter) = interaction {
        sources.push(("interaction", inter));
    }
    sources.push(("part", part));
    sources.push(("total", total));
    let components: Vec<EmpComponent> = sources
        .into_iter()
        .map(|(source, variance)| EmpComponent {
            source,
            variance,
            percent: (total > 0.0).then(|| 100.0 * variance / total),
            stdev: variance.sqrt(),
        })
        .collect();
    let test_retest = repeat.sqrt();
    let df = match input.method {
        GageMethod::Anova => {
            let table = gage.reduced.as_ref().or(gage.anova.as_ref());
            table.and_then(|rows| rows.iter().find(|row| row.source == "repeatability")).map_or(f64::NAN, |row| row.df as f64)
        }
        GageMethod::XbarR => patnaik_df(a * k, n),
    };
    let probable_error = PROBABLE * test_retest;
    let correlation = |extra: f64| {
        let whole = part + repeat + extra;
        (whole > 0.0).then(|| part / whole)
    };
    let mut intraclass = Vec::new();
    let mut add = |kind: &'static str, value: Option<f64>| {
        if let Some(value) = value {
            intraclass.push(Intraclass { kind, value, class: class_of(value), attenuation: 1.0 - value.sqrt() });
        }
        value
    };
    let no_bias = add("noBias", correlation(0.0));
    let with_bias = add("withBias", correlation(operator));
    let with_interaction = interaction.and_then(|inter| add("withInteraction", correlation(operator + inter)));
    let bias_impact = no_bias.zip(with_bias).map(|(x, y)| x - y);
    let interaction_impact = no_bias.zip(with_interaction).map(|(x, y)| x - y);
    let smallest = 0.22 * probable_error;
    let resolution = Resolution {
        lower: 0.1 * probable_error,
        smallest,
        increment,
        given: false,
        largest: 2.2 * probable_error,
        recommended: power_at_or_above(smallest),
    };
    let charts = charts(input, cells, (a, k, n), test_retest, df);
    Ok(EmpOutput {
        anova: gage.anova,
        reduced: gage.reduced,
        interaction: gage.interaction,
        components,
        test_retest,
        df,
        probable_error,
        intraclass,
        bias_impact,
        interaction_impact,
        resolution,
        mean: gage.mean,
        charts,
    })
}

/// The lower and upper points of Beta(ν/2, (k − 1)ν/2) for the analysis of mean ranges.
fn beta_points(alpha: f64, k: usize, nu: f64) -> (f64, f64) {
    let tail = if k == 2 { alpha / 2.0 } else { alpha / (2.0 * k as f64) };
    let (shape_a, shape_b) = (nu / 2.0, (k - 1) as f64 * nu / 2.0);
    (beta_inc_inv(tail, shape_a, shape_b, false).0, beta_inc_inv(tail, shape_a, shape_b, true).0)
}

fn charts(input: &EmpInput, cells: &[Vec<Vec<f64>>], (a, k, n): (usize, usize, usize), test_retest: f64, df: f64) -> EmpCharts {
    let by_operator: Vec<Vec<&[f64]>> = (0..k).map(|j| (0..a).map(|i| cells[i][j].as_slice()).collect()).collect();
    let ranges = n <= MOST_RANGE_TRIALS;
    let spreads: Vec<Vec<f64>> = by_operator
        .iter()
        .map(|parts| parts.iter().map(|trials| if ranges { range(trials) } else { (centred(trials).ss / (n - 1) as f64).sqrt() }).collect())
        .collect();
    let count = (a * k) as f64;
    let spread_center = fsum(spreads.iter().flatten().copied()) / count;
    let (spread_lower, spread_upper, sigma) = if ranges {
        let (d2, d3) = range_constants(n as u32);
        ((1.0 - 3.0 * d3 / d2).max(0.0) * spread_center, (1.0 + 3.0 * d3 / d2) * spread_center, spread_center / d2)
    } else {
        let c = c4(n as f64);
        let width = 3.0 * (1.0 - c * c).sqrt() / c;
        ((1.0 - width).max(0.0) * spread_center, (1.0 + width) * spread_center, spread_center / c)
    };
    let means: Vec<Vec<f64>> = by_operator.iter().map(|parts| parts.iter().map(|trials| centred(trials).mean).collect()).collect();
    let everything: Vec<f64> = cells.iter().flatten().flatten().copied().collect();
    let grand = centred(&everything).mean;
    let half = 3.0 * sigma / (n as f64).sqrt();
    let operator_means: Vec<f64> =
        (0..k).map(|j| centred(&cells.iter().flat_map(|part| part[j].iter().copied()).collect::<Vec<_>>()).mean).collect();
    let part_means: Vec<f64> = cells.iter().map(|part| centred(&part.iter().flatten().copied().collect::<Vec<_>>()).mean).collect();
    let anome_h = anom_isf(input.decision, k, df);
    let anome_half = anome_h * test_retest * ((k - 1) as f64 / (k * a * n) as f64).sqrt();
    // Each operator's spread: the mean of its ranges, or the root mean square of its standard
    // deviations, with its degrees of freedom.
    let operator_spreads: Vec<f64> = spreads
        .iter()
        .map(|row| if ranges { fsum(row.iter().copied()) / a as f64 } else { (fsum(row.iter().map(|s| s * s)) / a as f64).sqrt() })
        .collect();
    let anomr_df = if ranges { patnaik_df(a, n) } else { (a * (n - 1)) as f64 };
    let anomr_center = if ranges { spread_center } else { (fsum(operator_spreads.iter().map(|s| s * s)) / k as f64).sqrt() };
    let mean_square = fsum(operator_spreads.iter().map(|s| s * s)) / k as f64;
    let (low, high) = beta_points(input.decision, k, anomr_df);
    let kf = k as f64;
    EmpCharts {
        spread: if ranges { "range" } else { "stdev" },
        spreads,
        spread_center,
        spread_lower,
        spread_upper,
        means,
        grand,
        mean_lower: grand - half,
        mean_upper: grand + half,
        operator_means,
        part_means,
        anome_h,
        anome_lower: grand - anome_half,
        anome_upper: grand + anome_half,
        operator_spreads,
        anomr_center,
        anomr_lower: (kf * low * mean_square).sqrt(),
        anomr_upper: (kf * high * mean_square).sqrt(),
        anomr_df,
    }
}
