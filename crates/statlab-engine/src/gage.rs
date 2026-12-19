//! Stat › Quality Tools › Gage Study › Gage R&R (crossed): how much of the variation in a study's
//! measurements comes from the measurement system, by the methods Minitab 22.6's help describes,
//! from a balanced study of a parts, b operators and n trials (every operator measures every part n
//! times).
//!
//! - The ANOVA method: the two-way analysis of variance of parts, operators and their interaction,
//!   with F for parts and operators over MS_part×operator and F for the interaction over
//!   MS_repeatability. When the interaction's p-value is at least α (0.05 by default) it is pooled
//!   into the error and the table is fitted again without it. The variance components:
//!   repeatability MS_repeatability; operator (MS_operator − MS_part×operator)/(an), interaction
//!   (MS_part×operator − MS_repeatability)/n and part (MS_part − MS_part×operator)/(bn), or without
//!   the interaction operator (MS_operator − MS_repeatability)/(an) and part
//!   (MS_part − MS_repeatability)/(bn); a negative one is 0. With one operator, the one-way analysis
//!   of variance of parts, whose error is the gage's whole component.
//! - The Xbar and R method: repeatability R̄/d₂*(ab, n) from the average range of each operator's
//!   trials on each part, reproducibility √((R_o/d₂*(1, b))² − repeatability²/(an)) (0 when
//!   negative) from the range of the operators' averages, and part-to-part R_p/d₂*(1, a) from the
//!   range of the parts' averages, with d₂*(g, m) the constant the Automotive Industry Action
//!   Group's MSA manual tabulates (Duncan's table): √(d₂² + d₃²/g) by Patnaik's approximation, and
//!   d₂ itself past g = 20, as the table gives.
//! - %Contribution, StdDev, Study Var (k standard deviations, 6 by default), %Study Var,
//!   %Tolerance (Study Var over USL − LSL, or with one limit half of it over the limit's distance
//!   from the mean of all measurements) and, with a historical standard deviation σ_h at least the
//!   gage's, the part's √(σ_h² − σ_gage²) and the total σ_h, so %Study Var is against the
//!   process's own variation; the number of distinct categories ⌊1.41·σ_part/σ_gage⌋, at least 1.
//! - The charts by operator: the ranges and averages of each part's trials, R̄ with D₃R̄ and D₄R̄,
//!   and ȳ ± A₂R̄.
//!
//! The means are taken in two passes (`anova::centred`), and each deviation of a mean from another
//! adds the difference of what rounding left of each, so values near 10⁹ that differ in their
//! last digits keep them; values past 2¹²⁸ or below 2⁻¹²⁸ in size are worked in units of a power
//! of two. The Show-code Python (statlab-report's `scripts/gage.rs`) computes the same with NumPy
//! and SciPy, and scripts/references/gageRR.py holds the engine to mpmath and the Learn article's
//! worked example.

use serde::{Deserialize, Serialize};
use statlab_core::constants::range_constants;
use statlab_core::pymath::ldexp;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::{Centred, centred, unit_shift};
use crate::basic_tests::f_tails;

/// The most measurements a study takes.
pub const MOST_MEASUREMENTS: usize = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum GageMethod {
    #[serde(rename = "anova")]
    Anova,
    #[serde(rename = "xbarR")]
    XbarR,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GageInput {
    /// Each part's trials by each operator: `cells[part][operator][trial]`.
    pub cells: Vec<Vec<Vec<f64>>>,
    pub method: GageMethod,
    /// The interaction is removed when its p-value is at least α.
    pub alpha: f64,
    /// The number of standard deviations in the study variation.
    pub multiplier: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The tolerance's width, USL − LSL, when the limits themselves are not given.
    pub tolerance: Option<f64>,
    /// A historical standard deviation of the process.
    pub historical: Option<f64>,
}

/// A line of an analysis of variance table.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnovaRow {
    pub source: &'static str,
    #[serde(rename = "DF")]
    pub df: usize,
    #[serde(rename = "SS")]
    pub ss: f64,
    #[serde(rename = "MS")]
    pub ms: Option<f64>,
    #[serde(rename = "F")]
    pub f: Option<f64>,
    #[serde(rename = "P")]
    pub p: Option<f64>,
}

/// A source of variation with its share.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentRow {
    pub source: &'static str,
    pub variance: f64,
    pub contribution: f64,
    pub stdev: f64,
    pub study: f64,
    pub study_percent: f64,
    pub tolerance_percent: Option<f64>,
}

/// The charts by operator: each operator's ranges and averages of the parts' trials.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GageCharts {
    pub ranges: Vec<Vec<f64>>,
    pub means: Vec<Vec<f64>>,
    pub r_bar: f64,
    pub r_lower: f64,
    pub r_upper: f64,
    pub grand: f64,
    pub x_lower: f64,
    pub x_upper: f64,
    pub part_means: Vec<f64>,
    pub operator_means: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GageOutput {
    /// The analysis of variance (with the interaction, when there are operators); none for Xbar and R.
    pub anova: Option<Vec<AnovaRow>>,
    /// The table without the interaction, when it was removed.
    pub reduced: Option<Vec<AnovaRow>>,
    /// Whether the variance components keep the interaction.
    pub interaction: bool,
    pub components: Vec<ComponentRow>,
    /// Whether the historical standard deviation set the process variation.
    pub historical_used: bool,
    /// The number of distinct categories; none when the gage has no error at all.
    pub ndc: Option<u64>,
    pub mean: f64,
    pub charts: GageCharts,
}

/// The average range's constant d₂*(g, m) for g ranges of m values: √(d₂² + d₃²/g) up to
/// g = 20, d₂ past it (the MSA manual's Appendix C).
pub fn d2_star(g: usize, m: usize) -> f64 {
    let (d2, d3) = range_constants(m as u32);
    if g > 20 { d2 } else { (d2 * d2 + d3 * d3 / g as f64).sqrt() }
}

/// A mean, kept as its rounded value and what the rounding left.
#[derive(Clone, Copy)]
struct Mean {
    value: f64,
    left: f64,
}

impl Mean {
    fn of(values: &[f64]) -> Self {
        let Centred { mean, correction, .. } = centred(values);
        Mean { value: mean, left: correction }
    }

    /// self − other, with what rounding left of each.
    fn minus(self, other: Mean) -> f64 {
        (self.value - other.value) + (self.left - other.left)
    }
}

/// The spread of means, largest less smallest.
fn spread(means: &[Mean]) -> f64 {
    let most = means.iter().copied().max_by(|a, b| a.minus(*b).total_cmp(&0.0)).unwrap_or(Mean { value: 0.0, left: 0.0 });
    let least = means.iter().copied().min_by(|a, b| a.minus(*b).total_cmp(&0.0)).unwrap_or(Mean { value: 0.0, left: 0.0 });
    most.minus(least)
}

/// A table's line, with its mean square and test.
fn line(source: &'static str, df: usize, ss: f64, test: Option<(f64, usize, usize)>) -> AnovaRow {
    let ms = (source != "total" && df > 0).then(|| ss / df as f64);
    let (f, p) = match test {
        Some((over, d1, d2)) if over > 0.0 => {
            let f = ss / df as f64 / over;
            (Some(f), Some(f_tails(f, d1 as f64, d2 as f64).1))
        }
        _ => (None, None),
    };
    AnovaRow { source, df, ss, ms, f, p }
}

fn check(input: &GageInput) -> Result<(usize, usize, usize), EngineError> {
    let a = input.cells.len();
    let b = input.cells.first().map_or(0, Vec::len);
    let n = input.cells.first().and_then(|part| part.first()).map_or(0, Vec::len);
    if a < 2 {
        return Err(EngineError::new("A gage R&R study needs at least 2 parts."));
    }
    if b == 0 || n < 2 {
        return Err(EngineError::new("A gage R&R study needs each part measured at least twice by each operator."));
    }
    if input.cells.iter().any(|part| part.len() != b || part.iter().any(|trials| trials.len() != n)) {
        return Err(EngineError::new("A gage R&R study needs every operator to measure every part the same number of times."));
    }
    if a.saturating_mul(b).saturating_mul(n) > MOST_MEASUREMENTS {
        return Err(EngineError::new(format!("A gage R&R study takes at most {MOST_MEASUREMENTS} measurements.")));
    }
    if input.cells.iter().flatten().flatten().any(|y| !y.is_finite()) {
        return Err(EngineError::new("Every measurement must be a number."));
    }
    if input.method == GageMethod::XbarR && b < 2 {
        return Err(EngineError::new("The Xbar and R method needs at least 2 operators; with one, use the ANOVA method."));
    }
    if !(input.alpha > 0.0 && input.alpha <= 1.0) {
        return Err(EngineError::new("The significance level to remove the interaction must be above 0 and at most 1."));
    }
    if !(input.multiplier > 0.0 && input.multiplier.is_finite()) {
        return Err(EngineError::new("The study variation's multiplier must be a positive number."));
    }
    if input.historical.is_some_and(|h| !(h > 0.0 && h.is_finite())) {
        return Err(EngineError::new("The historical standard deviation must be a positive number."));
    }
    if input.tolerance.is_some_and(|t| !(t > 0.0 && t.is_finite())) {
        return Err(EngineError::new("The tolerance must be a positive number."));
    }
    if [input.lower, input.upper].iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("The specification limits must be numbers."));
    }
    if let (Some(lower), Some(upper)) = (input.lower, input.upper)
        && upper <= lower
    {
        return Err(EngineError::new("The upper specification limit must be above the lower one."));
    }
    Ok((a, b, n))
}

/// A crossed gage R&R study.
pub fn gage_crossed(input: &GageInput) -> Result<GageOutput, EngineError> {
    check(input)?;
    let shift = unit_shift(input.cells.iter().flatten().flatten());
    if shift == 0 {
        return in_units(input);
    }
    let scale = |v: f64| ldexp(v, shift);
    let scaled = GageInput {
        cells: input.cells.iter().map(|part| part.iter().map(|trials| trials.iter().map(|&y| scale(y)).collect()).collect()).collect(),
        lower: input.lower.map(scale),
        upper: input.upper.map(scale),
        tolerance: input.tolerance.map(scale),
        historical: input.historical.map(scale),
        ..input.clone()
    };
    let mut output = in_units(&scaled)?;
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
        back(&mut row.study);
    }
    back(&mut output.mean);
    let charts = &mut output.charts;
    for v in charts.ranges.iter_mut().chain(charts.means.iter_mut()).flatten() {
        back(v);
    }
    for v in [&mut charts.r_bar, &mut charts.r_lower, &mut charts.r_upper, &mut charts.grand, &mut charts.x_lower, &mut charts.x_upper] {
        back(v);
    }
    charts.part_means.iter_mut().chain(charts.operator_means.iter_mut()).for_each(back);
    Ok(output)
}

fn in_units(input: &GageInput) -> Result<GageOutput, EngineError> {
    let (a, b, n) = check(input)?;
    let cells = &input.cells;
    let everything: Vec<f64> = cells.iter().flatten().flatten().copied().collect();
    let all = centred(&everything);
    let grand = Mean { value: all.mean, left: all.correction };
    let part_means: Vec<Mean> = cells.iter().map(|part| Mean::of(&part.iter().flatten().copied().collect::<Vec<_>>())).collect();
    let operator_means: Vec<Mean> =
        (0..b).map(|j| Mean::of(&cells.iter().flat_map(|part| part[j].iter().copied()).collect::<Vec<_>>())).collect();
    let cell_stats: Vec<Vec<Centred>> = cells.iter().map(|part| part.iter().map(|trials| centred(trials)).collect()).collect();
    let cell_means: Vec<Vec<Mean>> =
        cell_stats.iter().map(|part| part.iter().map(|c| Mean { value: c.mean, left: c.correction }).collect()).collect();
    let (af, bf, nf) = (a as f64, b as f64, n as f64);
    let ss_part = bf * nf * fsum(part_means.iter().map(|m| m.minus(grand).powi(2)));
    let ss_error = fsum(cell_stats.iter().flatten().map(|c| c.ss));
    let ss_total = all.ss;
    let (df_part, df_error, df_total) = (a - 1, a * b * (n - 1), a * b * n - 1);
    let mut components: Vec<(&'static str, f64)> = Vec::new();
    let (mut anova, mut reduced, mut interaction) = (None, None, false);
    match input.method {
        GageMethod::Anova if b == 1 => {
            let ms_error = ss_error / df_error as f64;
            anova = Some(vec![
                line("part", df_part, ss_part, Some((ms_error, df_part, df_error))),
                line("repeatability", df_error, ss_error, None),
                line("total", df_total, ss_total, None),
            ]);
            let ms_part = ss_part / df_part as f64;
            components.push(("repeatability", ms_error));
            components.push(("part", ((ms_part - ms_error) / nf).max(0.0)));
        }
        GageMethod::Anova => {
            let ss_operator = af * nf * fsum(operator_means.iter().map(|m| m.minus(grand).powi(2)));
            let ss_inter = nf
                * fsum((0..a).flat_map(|i| {
                    let (part_means, operator_means, cell_means) = (&part_means, &operator_means, &cell_means);
                    (0..b).map(move |j| (cell_means[i][j].minus(part_means[i]) - operator_means[j].minus(grand)).powi(2))
                }));
            let (df_operator, df_inter) = (b - 1, (a - 1) * (b - 1));
            let ms = |ss: f64, df: usize| ss / df as f64;
            let (ms_part, ms_operator, ms_inter, ms_error) =
                (ms(ss_part, df_part), ms(ss_operator, df_operator), ms(ss_inter, df_inter), ms(ss_error, df_error));
            let full = vec![
                line("part", df_part, ss_part, Some((ms_inter, df_part, df_inter))),
                line("operator", df_operator, ss_operator, Some((ms_inter, df_operator, df_inter))),
                line("interaction", df_inter, ss_inter, Some((ms_error, df_inter, df_error))),
                line("repeatability", df_error, ss_error, None),
                line("total", df_total, ss_total, None),
            ];
            interaction = full[2].p.is_none_or(|p| p < input.alpha);
            anova = Some(full);
            if interaction {
                components.push(("repeatability", ms_error));
                components.push(("operator", ((ms_operator - ms_inter) / (af * nf)).max(0.0)));
                components.push(("interaction", ((ms_inter - ms_error) / nf).max(0.0)));
                components.push(("part", ((ms_part - ms_inter) / (bf * nf)).max(0.0)));
            } else {
                let (ss_pooled, df_pooled) = (ss_inter + ss_error, df_inter + df_error);
                let ms_pooled = ms(ss_pooled, df_pooled);
                reduced = Some(vec![
                    line("part", df_part, ss_part, Some((ms_pooled, df_part, df_pooled))),
                    line("operator", df_operator, ss_operator, Some((ms_pooled, df_operator, df_pooled))),
                    line("repeatability", df_pooled, ss_pooled, None),
                    line("total", df_total, ss_total, None),
                ]);
                components.push(("repeatability", ms_pooled));
                components.push(("operator", ((ms_operator - ms_pooled) / (af * nf)).max(0.0)));
                components.push(("part", ((ms_part - ms_pooled) / (bf * nf)).max(0.0)));
            }
        }
        GageMethod::XbarR => {
            let ranges = cells.iter().flatten().map(|trials| range(trials));
            let r_bar = fsum(ranges) / (a * b) as f64;
            let repeat = r_bar / d2_star(a * b, n);
            let repro = spread(&operator_means) / d2_star(1, b);
            components.push(("repeatability", repeat * repeat));
            components.push(("reproducibility", (repro * repro - repeat * repeat / (af * nf)).max(0.0)));
            let part = spread(&part_means) / d2_star(1, a);
            components.push(("part", part * part));
        }
    }
    let get = |components: &[(&str, f64)], key: &str| components.iter().find(|(source, _)| *source == key).map(|c| c.1);
    if input.method == GageMethod::Anova && b > 1 {
        let reproducibility = get(&components, "operator").unwrap_or(0.0) + get(&components, "interaction").unwrap_or(0.0);
        components.push(("reproducibility", reproducibility));
    }
    let gage = get(&components, "repeatability").unwrap_or(0.0) + get(&components, "reproducibility").unwrap_or(0.0);
    components.push(("gage", gage));
    let mut part = get(&components, "part").unwrap_or(0.0);
    let mut total = gage + part;
    let historical_used = input.historical.is_some_and(|h| h >= gage.sqrt());
    if let Some(h) = input.historical.filter(|_| historical_used) {
        total = h * h;
        part = (total - gage).max(0.0);
    }
    components.retain(|(source, _)| *source != "part");
    components.push(("part", part));
    components.push(("total", total));
    let order: &[&str] = match (input.method, b) {
        (_, 1) => &["gage", "repeatability", "part", "total"],
        (GageMethod::XbarR, _) => &["gage", "repeatability", "reproducibility", "part", "total"],
        _ => &["gage", "repeatability", "reproducibility", "operator", "interaction", "part", "total"],
    };
    let sd = |variance: f64, source: &str| match (source, input.historical.filter(|_| historical_used)) {
        ("total", Some(h)) => h,
        _ => variance.sqrt(),
    };
    let total_sd = sd(total, "total");
    let k = input.multiplier;
    let tolerance: Option<f64> = match (input.lower, input.upper, input.tolerance) {
        (Some(lower), Some(upper), _) => Some(upper - lower),
        (_, _, Some(width)) => Some(width),
        (Some(limit), None, None) | (None, Some(limit), None) => Some(2.0 * (limit - grand.value - grand.left).abs()),
        _ => None,
    };
    let rows: Vec<ComponentRow> = order
        .iter()
        .filter_map(|&source| get(&components, source).map(|variance| (source, variance)))
        .map(|(source, variance)| {
            let stdev = sd(variance, source);
            ComponentRow {
                source,
                variance,
                contribution: 100.0 * variance / total,
                stdev,
                study: k * stdev,
                study_percent: 100.0 * stdev / total_sd,
                tolerance_percent: tolerance.filter(|&t| t > 0.0).map(|t| 100.0 * k * stdev / t),
            }
        })
        .collect();
    let gage_sd = gage.sqrt();
    let ndc = (gage_sd > 0.0).then(|| (1.41 * part.sqrt() / gage_sd).floor().max(1.0) as u64);
    // The charts by operator.
    let (d2, d3) = range_constants(n as u32);
    let ranges: Vec<Vec<f64>> = (0..b).map(|j| (0..a).map(|i| range(&cells[i][j])).collect()).collect();
    let r_bar = fsum(ranges.iter().flatten().copied()) / (a * b) as f64;
    let a2 = 3.0 / (d2 * nf.sqrt());
    let charts = GageCharts {
        means: (0..b).map(|j| (0..a).map(|i| cell_means[i][j].value).collect()).collect(),
        ranges,
        r_bar,
        r_lower: (1.0 - 3.0 * d3 / d2).max(0.0) * r_bar,
        r_upper: (1.0 + 3.0 * d3 / d2) * r_bar,
        grand: grand.value,
        x_lower: grand.value - a2 * r_bar,
        x_upper: grand.value + a2 * r_bar,
        part_means: part_means.iter().map(|m| m.value).collect(),
        operator_means: operator_means.iter().map(|m| m.value).collect(),
    };
    Ok(GageOutput { anova, reduced, interaction, components: rows, historical_used, ndc, mean: grand.value, charts })
}

/// The largest value less the smallest.
fn range(values: &[f64]) -> f64 {
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    most - least
}
