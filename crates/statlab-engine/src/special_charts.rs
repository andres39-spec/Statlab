//! The Shewhart charts of P8b: Laney's P′ and U′ charts, the Z-MR chart for short runs, the
//! I-MR-R/S chart (between/within) and the zone chart.
//!
//! - **Laney P′ and U′** (Laney, "Improved control charts for attributes", Quality Engineering 14,
//!   2002): each proportion pᵢ = xᵢ/nᵢ (or rate uᵢ = cᵢ/nᵢ) becomes zᵢ = (pᵢ − p̄)/σ_pᵢ with the
//!   binomial σ_pᵢ = √(p̄(1 − p̄)/nᵢ) (Poisson's √(ū/nᵢ)); σ_z = MR̄_z/d2(2), the z-scores' average
//!   moving range, widens the limits to p̄ ± 3σ_pᵢσ_z, within 0 and 1. p̄ and σ_z may be given.
//! - **Z-MR**: each value standardized by its part's mean and standard deviation, z = (x − μⱼ)/σⱼ,
//!   charted against 0 ± 3 with the moving range of the z's against d2(2) and d2(2) + 3d3(2). μⱼ is
//!   the part's mean (or given); σ is the average moving range within runs (consecutive rows of one
//!   part) over d2(2), pooled over every run ("constant"), over every run on the logarithms
//!   ("relative", for spread that grows with size), over each part's runs ("parts") or for each run
//!   alone ("runs"), or given for each part.
//! - **I-MR-R/S**: an I chart of the subgroup means with σ̂_x̄ = MR̄/d2(2) from their moving
//!   ranges, the MR chart of the means, and an R or S chart within subgroups on σ_within (Rbar,
//!   Sbar or pooled); σ_between = √(max(0, σ̂_x̄² − σ_within²·mean(1/nᵢ))) and
//!   σ_total = √(σ_between² + σ_within²) (Wheeler, Advanced Topics in Statistical Process Control).
//! - **Zone**: each subgroup mean's zone from its distance to the center μ in standard errors
//!   σ/√nᵢ (within 1, 2 or 3, or beyond), scored with the zone's weight (0, 2, 4 and 8 unless
//!   given); the scores add up while the points stay on one side of the center line, restart at
//!   the point's own weight when one crosses, and signal at the fourth weight or more, starting
//!   again from 0 after a signal if asked.
//!
//! A moving range needs two values in a row: a missing value breaks it.

use serde::{Deserialize, Serialize};
use statlab_core::constants::{c4, range_constants};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::control_charts::{Panel, panel, special_causes, std_ddof1, within_sigma};

/// The most rows or subgroups a chart takes.
pub const MOST_POINTS: usize = 100_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialChartInput {
    /// "laney-p", "laney-u", "z-mr", "i-mr-r-s" or "zone".
    pub chart: String,
    /// Laney: each subgroup's count and size.
    #[serde(default)]
    pub counts: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub sizes: Option<Vec<Option<f64>>>,
    /// Z-MR: each row's value and part, and each row's part's known mean and σ, if given.
    #[serde(default)]
    pub values: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub parts: Option<Vec<Option<String>>>,
    #[serde(default)]
    pub known_means: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub known_sigmas: Option<Vec<Option<f64>>>,
    /// Z-MR: "constant", "relative", "parts" or "runs".
    #[serde(default)]
    pub sigma_by: Option<String>,
    /// I-MR-R/S and zone: each subgroup's values.
    #[serde(default)]
    pub subgroups: Option<Vec<Vec<Option<f64>>>>,
    /// σ within subgroups: "pooled", "sbar" or "rbar".
    #[serde(default)]
    pub sigma_method: Option<String>,
    /// I-MR-R/S: the chart within subgroups, "r" or "s".
    #[serde(default)]
    pub within: Option<String>,
    /// Laney: the proportion or rate and σ_z, if given; zone: μ and σ, if given.
    #[serde(default)]
    pub mean: Option<f64>,
    #[serde(default)]
    pub sigma: Option<f64>,
    /// Zone: the four weights, and whether the score starts again after a signal.
    #[serde(default)]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub reset: Option<bool>,
    /// The tests for special causes, as [test, K].
    #[serde(default)]
    pub tests: Vec<(u32, u32)>,
}

/// One test and the points (counting from 0) that fail it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TestHits {
    pub test: u32,
    pub points: Vec<usize>,
}

/// A chart's panel: its points, center line and limits (missing where there is no point), and the
/// points failing each test it takes.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PanelOut {
    pub name: String,
    pub values: Vec<Option<f64>>,
    pub center: Vec<Option<f64>>,
    pub lower: Vec<Option<f64>>,
    pub upper: Vec<Option<f64>>,
    pub tests: Vec<TestHits>,
}

/// A Z-MR chart's part or run, with the mean and σ its values were standardized by.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRow {
    pub part: String,
    /// The run's first and last rows (counting from 0), for runs; the part's first row otherwise.
    pub first: usize,
    pub last: usize,
    pub n: usize,
    pub mean: f64,
    pub sigma: f64,
    pub mean_given: bool,
    pub sigma_given: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialChartOutput {
    pub chart: String,
    /// The points (rows or subgroups) and those charted, and the values present and missing.
    pub points: usize,
    pub plotted: usize,
    pub observed: usize,
    pub missing: usize,
    pub panels: Vec<PanelOut>,
    /// Laney: p̄ or ū, σ_z and the z-scores' average moving range.
    pub rate: Option<f64>,
    pub rate_given: bool,
    pub sigma_z: Option<f64>,
    pub sigma_z_given: bool,
    pub average_moving_range: Option<f64>,
    pub z_scores: Option<Vec<Option<f64>>>,
    /// Z-MR: the parts or runs, and how σ was found.
    pub groups: Option<Vec<GroupRow>>,
    pub runs: Option<usize>,
    /// I-MR-R/S: the mean of the means and the standard deviations; zone: μ and σ.
    pub mean: Option<f64>,
    pub mean_given: bool,
    pub sigma_means: Option<f64>,
    pub sigma_within: Option<f64>,
    pub sigma_between: Option<f64>,
    pub sigma_total: Option<f64>,
    pub sigma: Option<f64>,
    pub sigma_given: bool,
    pub sizes: Option<Vec<usize>>,
    /// Zone: each point's zone (1 to 4) and side, its score, and the points that signal.
    pub zones: Option<Vec<Option<u32>>>,
    pub sides: Option<Vec<Option<i32>>>,
    pub scores: Option<Vec<Option<f64>>>,
    pub signals: Option<Vec<usize>>,
    pub weights: Option<Vec<f64>>,
}

fn opt(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn mean(values: &[f64]) -> f64 {
    fsum(values.iter().copied()) / values.len() as f64
}

/// A panel's output with the points failing each chosen test.
fn panel_out(name: &str, p: &Panel, tests: &[(u32, u32)]) -> PanelOut {
    let hits = special_causes(p, &[0], tests);
    let to_opt = |v: &[f64]| v.iter().map(|&x| opt(x)).collect::<Vec<_>>();
    let present: Vec<bool> = p.values.iter().map(|v| v.is_finite()).collect();
    let keep = |v: &[f64]| v.iter().zip(&present).map(|(&x, &ok)| if ok { opt(x) } else { None }).collect::<Vec<_>>();
    PanelOut {
        name: name.to_owned(),
        values: to_opt(&p.values),
        center: keep(&p.center),
        lower: keep(&p.lcl),
        upper: keep(&p.ucl),
        tests: hits.0.into_iter().map(|(test, points)| TestHits { test: test.parse().unwrap_or(0), points }).collect(),
    }
}

/// The chosen tests a panel takes: those up to `most`.
fn tests_up_to(tests: &[(u32, u32)], most: u32) -> Vec<(u32, u32)> {
    tests.iter().copied().filter(|&(test, _)| test <= most).collect()
}

fn empty_output(chart: &str) -> SpecialChartOutput {
    SpecialChartOutput {
        chart: chart.to_owned(),
        points: 0,
        plotted: 0,
        observed: 0,
        missing: 0,
        panels: Vec::new(),
        rate: None,
        rate_given: false,
        sigma_z: None,
        sigma_z_given: false,
        average_moving_range: None,
        z_scores: None,
        groups: None,
        runs: None,
        mean: None,
        mean_given: false,
        sigma_means: None,
        sigma_within: None,
        sigma_between: None,
        sigma_total: None,
        sigma: None,
        sigma_given: false,
        sizes: None,
        zones: None,
        sides: None,
        scores: None,
        signals: None,
        weights: None,
    }
}

pub fn special_chart(input: &SpecialChartInput) -> Result<SpecialChartOutput, EngineError> {
    for &(test, k) in &input.tests {
        if !(1..=8).contains(&test) || k == 0 || k > 100 {
            return Err(EngineError::new("The tests are numbered 1 to 8, each with a K from 1 to 100."));
        }
    }
    match input.chart.as_str() {
        "laney-p" | "laney-u" => laney(input),
        "z-mr" => z_mr(input),
        "i-mr-r-s" => between_within(input),
        "zone" => zone(input),
        _ => Err(EngineError::new("The chart is a Laney P′, Laney U′, Z-MR, I-MR-R/S or zone chart.")),
    }
}

fn laney(input: &SpecialChartInput) -> Result<SpecialChartOutput, EngineError> {
    let proportion = input.chart == "laney-p";
    let counts = input.counts.as_ref().ok_or_else(|| EngineError::new("A Laney chart needs its counts."))?;
    let sizes = input.sizes.as_ref().ok_or_else(|| EngineError::new("A Laney chart needs its subgroup sizes."))?;
    if counts.len() != sizes.len() {
        return Err(EngineError::new("There must be one subgroup size for each count."));
    }
    if counts.len() > MOST_POINTS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_POINTS} subgroups.")));
    }
    let count = counts.len();
    let mut usable = vec![false; count];
    for i in 0..count {
        if let (Some(x), Some(n)) = (counts[i], sizes[i]) {
            if !(x.is_finite() && n.is_finite()) {
                return Err(EngineError::new("A count or size is too large to chart."));
            }
            if x < 0.0 || n <= 0.0 {
                return Err(EngineError::new("Counts must be 0 or more and subgroup sizes above 0."));
            }
            if proportion && x > n {
                return Err(EngineError::new("A count of defectives is larger than its subgroup."));
            }
            usable[i] = true;
        }
    }
    let present: Vec<usize> = (0..count).filter(|&i| usable[i]).collect();
    if present.len() < 2 {
        return Err(EngineError::new("A Laney chart needs at least two subgroups with a count and a size."));
    }
    let (rate, rate_given) = match input.mean {
        Some(r) if proportion && r > 0.0 && r < 1.0 => (r, true),
        Some(r) if !proportion && r > 0.0 && r.is_finite() => (r, true),
        Some(_) if proportion => return Err(EngineError::new("The proportion must be above 0 and below 1.")),
        Some(_) => return Err(EngineError::new("The rate must be above 0.")),
        None => {
            let x = fsum(present.iter().map(|&i| counts[i].unwrap_or(0.0)));
            let n = fsum(present.iter().map(|&i| sizes[i].unwrap_or(0.0)));
            (x / n, false)
        }
    };
    if !(rate > 0.0 && rate.is_finite()) || (proportion && rate >= 1.0) {
        return Err(EngineError::new(if proportion {
            "Every subgroup has no defectives, or all are defective: there is no variation to chart."
        } else {
            "There are no defects in the data: there is no variation to chart."
        }));
    }
    let mut values = vec![f64::NAN; count];
    let mut binomial = vec![f64::NAN; count];
    let mut z = vec![f64::NAN; count];
    for &i in &present {
        let (x, n) = (counts[i].unwrap_or(0.0), sizes[i].unwrap_or(1.0));
        values[i] = x / n;
        binomial[i] = if proportion { (rate * (1.0 - rate) / n).sqrt() } else { (rate / n).sqrt() };
        z[i] = (values[i] - rate) / binomial[i];
    }
    let ranges: Vec<f64> = (1..count).filter(|&i| usable[i] && usable[i - 1]).map(|i| (z[i] - z[i - 1]).abs()).collect();
    let average = (!ranges.is_empty()).then(|| mean(&ranges));
    let (sigma_z, sigma_z_given) = match input.sigma {
        Some(s) if s > 0.0 && s.is_finite() => (s, true),
        Some(_) => return Err(EngineError::new("σ_z must be above 0.")),
        None => match average {
            Some(average) => (average / range_constants(2).0, false),
            None => return Err(EngineError::new("σ_z needs two subgroups in a row with counts.")),
        },
    };
    if !(sigma_z > 0.0 && sigma_z.is_finite()) {
        return Err(EngineError::new("The z-scores do not vary from one subgroup to the next: give σ_z."));
    }
    let center = vec![rate; count];
    let sd: Vec<f64> = binomial.iter().map(|b| b * sigma_z).collect();
    let upper = vec![1.0; count];
    let p = panel(values, center, sd, Some(0.0), proportion.then_some(upper.as_slice()));
    let mut out = empty_output(&input.chart);
    out.points = count;
    out.plotted = present.len();
    out.observed = present.len();
    out.missing = count - present.len();
    out.panels = vec![panel_out(if proportion { "p" } else { "u" }, &p, &tests_up_to(&input.tests, 4))];
    out.rate = Some(rate);
    out.rate_given = rate_given;
    out.sigma_z = Some(sigma_z);
    out.sigma_z_given = sigma_z_given;
    out.average_moving_range = average;
    out.z_scores = Some(z.iter().map(|&v| opt(v)).collect());
    Ok(out)
}

/// The rows of each run: consecutive rows of one part, rows with no part left out.
fn runs_of(parts: &[Option<String>]) -> Vec<(String, Vec<usize>)> {
    let mut runs: Vec<(String, Vec<usize>)> = Vec::new();
    let mut previous: Option<usize> = None;
    for (i, part) in parts.iter().enumerate() {
        let Some(part) = part else {
            previous = None;
            continue;
        };
        match runs.last_mut() {
            Some((name, rows)) if name == part && previous == Some(i - 1) => rows.push(i),
            _ => runs.push((part.clone(), vec![i])),
        }
        previous = Some(i);
    }
    runs
}

/// The one known value a part's rows give, if any; two different ones are refused.
fn known_for(rows: &[usize], known: Option<&Vec<Option<f64>>>, part: &str, what: &str) -> Result<Option<f64>, EngineError> {
    let Some(known) = known else { return Ok(None) };
    let mut found: Option<f64> = None;
    for &i in rows {
        if let Some(Some(v)) = known.get(i) {
            match found {
                Some(f) if f != *v => return Err(EngineError::new(format!("Part {part} has two different known {what}s."))),
                _ => found = Some(*v),
            }
        }
    }
    Ok(found)
}

fn z_mr(input: &SpecialChartInput) -> Result<SpecialChartOutput, EngineError> {
    let values = input.values.as_ref().ok_or_else(|| EngineError::new("A Z-MR chart needs its values."))?;
    let parts = input.parts.as_ref().ok_or_else(|| EngineError::new("A Z-MR chart needs a part for each value."))?;
    let count = values.len();
    if parts.len() != count
        || input.known_means.as_ref().is_some_and(|k| k.len() != count)
        || input.known_sigmas.as_ref().is_some_and(|k| k.len() != count)
    {
        return Err(EngineError::new("There must be one part for each value."));
    }
    if count > MOST_POINTS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_POINTS} values.")));
    }
    let by = input.sigma_by.as_deref().unwrap_or("constant");
    if !["constant", "relative", "parts", "runs"].contains(&by) {
        return Err(EngineError::new("σ is estimated as a constant, relative to size, by parts or by runs."));
    }
    let relative = by == "relative";
    if relative && (input.known_means.is_some() || input.known_sigmas.is_some()) {
        return Err(EngineError::new(
            "Relative to size works on the logarithms of the data, so it takes no known means or standard deviations.",
        ));
    }
    // The values charted: those with a part, on the log scale for relative to size.
    let mut y = vec![f64::NAN; count];
    for i in 0..count {
        if let (Some(v), Some(_)) = (values[i], &parts[i]) {
            if !v.is_finite() {
                return Err(EngineError::new("A value is too large to chart."));
            }
            if relative && v <= 0.0 {
                return Err(EngineError::new("Relative to size takes the logarithm of each value, so every value must be above 0."));
            }
            y[i] = v;
        }
    }
    // Relative to size: each value's logarithm as ln(x/x₀) = ln(1 + (x − x₀)/x₀), x₀ its part's first
    // value, so the small differences of logarithms keep their digits; the part's means are
    // ln x₀ more.
    let mut log_origin: Vec<(String, f64)> = Vec::new();
    if relative {
        for i in 0..count {
            let (Some(part), true) = (&parts[i], y[i].is_finite()) else { continue };
            let origin = match log_origin.iter().position(|(name, _)| name == part) {
                Some(k) => log_origin[k].1,
                None => {
                    log_origin.push((part.clone(), y[i]));
                    y[i]
                }
            };
            y[i] = ((y[i] - origin) / origin).ln_1p();
        }
    }
    let log_of = |part: &str| log_origin.iter().find(|(name, _)| name == part).map_or(0.0, |(_, origin)| origin.ln());
    let present: Vec<usize> = (0..count).filter(|&i| y[i].is_finite()).collect();
    if present.len() < 2 {
        return Err(EngineError::new("A Z-MR chart needs at least two values with a part."));
    }
    let runs = runs_of(parts);
    // Each part's rows, in order of first appearance.
    let mut part_rows: Vec<(String, Vec<usize>)> = Vec::new();
    for (part, rows) in &runs {
        match part_rows.iter_mut().find(|(name, _)| name == part) {
            Some((_, all)) => all.extend(rows),
            None => part_rows.push((part.clone(), rows.clone())),
        }
    }
    // The moving ranges within each run.
    let run_ranges: Vec<Vec<f64>> = runs
        .iter()
        .map(|(_, rows)| {
            rows.windows(2).filter(|w| y[w[0]].is_finite() && y[w[1]].is_finite()).map(|w| (y[w[1]] - y[w[0]]).abs()).collect()
        })
        .collect();
    let d2 = range_constants(2).0;
    let all_ranges: Vec<f64> = run_ranges.concat();
    let constant = (!all_ranges.is_empty()).then(|| mean(&all_ranges) / d2);
    // Each part's mean and, unless by runs, its σ.
    let mut part_mean = Vec::new();
    let mut part_sigma: Vec<(Option<f64>, bool)> = Vec::new();
    for (part, rows) in &part_rows {
        let with: Vec<f64> = rows.iter().filter(|&&i| y[i].is_finite()).map(|&i| y[i]).collect();
        // The mean as an origin, the part's first value, and the mean of the departures from it,
        // which are exact, so values far from 0 keep the digits that differ.
        let (m, given) = match known_for(rows, input.known_means.as_ref(), part, "mean")? {
            Some(m) if m.is_finite() => ((m, 0.0), true),
            Some(_) => return Err(EngineError::new("A known mean is not a number.")),
            None if !with.is_empty() => ((with[0], mean(&with.iter().map(|v| v - with[0]).collect::<Vec<_>>())), false),
            None => ((f64::NAN, 0.0), false),
        };
        part_mean.push((m, given));
        let sigma = match known_for(rows, input.known_sigmas.as_ref(), part, "standard deviation")? {
            Some(s) if s > 0.0 && s.is_finite() => (Some(s), true),
            Some(_) => return Err(EngineError::new("A known standard deviation must be above 0.")),
            None => match by {
                "constant" | "relative" => (constant, false),
                "parts" => {
                    let ranges: Vec<f64> =
                        runs.iter().zip(&run_ranges).filter(|((name, _), _)| name == part).flat_map(|(_, r)| r.iter().copied()).collect();
                    ((!ranges.is_empty()).then(|| mean(&ranges) / d2), false)
                }
                _ => (None, false),
            },
        };
        part_sigma.push(sigma);
    }
    let index_of = |part: &str| part_rows.iter().position(|(name, _)| name == part).unwrap_or(0);
    let mut z = vec![f64::NAN; count];
    let mut groups = Vec::new();
    if by == "runs" {
        for ((part, rows), ranges) in runs.iter().zip(&run_ranges) {
            let j = index_of(part);
            let (m, mean_given) = part_mean[j];
            let (sigma, sigma_given) = match part_sigma[j] {
                (Some(s), true) => (s, true),
                _ if !ranges.is_empty() => (mean(ranges) / d2, false),
                _ => {
                    if rows.iter().all(|&i| !y[i].is_finite()) {
                        continue;
                    }
                    return Err(EngineError::new(format!(
                        "The run of part {part} starting at row {} has no two values in a row to estimate its standard deviation.",
                        rows[0] + 1
                    )));
                }
            };
            standardize(&mut z, &y, rows, m, sigma, part)?;
            let n = rows.iter().filter(|&&i| y[i].is_finite()).count();
            groups.push(GroupRow {
                part: part.clone(),
                first: rows[0],
                last: *rows.last().unwrap_or(&rows[0]),
                n,
                mean: m.0 + m.1 + log_of(part),
                sigma,
                mean_given,
                sigma_given,
            });
        }
    } else {
        for (j, (part, rows)) in part_rows.iter().enumerate() {
            let n = rows.iter().filter(|&&i| y[i].is_finite()).count();
            if n == 0 {
                continue;
            }
            let (m, mean_given) = part_mean[j];
            let (sigma, sigma_given) = match part_sigma[j] {
                (Some(s), given) => (s, given),
                (None, _) if by == "parts" => {
                    return Err(EngineError::new(format!("Part {part} has no two values in a row to estimate its standard deviation.")));
                }
                (None, _) => return Err(EngineError::new("The standard deviation needs two values of one part in a row.")),
            };
            standardize(&mut z, &y, rows, m, sigma, part)?;
            groups.push(GroupRow {
                part: part.clone(),
                first: rows[0],
                last: *rows.last().unwrap_or(&rows[0]),
                n,
                mean: m.0 + m.1 + log_of(part),
                sigma,
                mean_given,
                sigma_given,
            });
        }
    }
    let (d2, d3) = range_constants(2);
    let mut mr = vec![f64::NAN; count];
    for i in 1..count {
        if z[i].is_finite() && z[i - 1].is_finite() {
            mr[i] = (z[i] - z[i - 1]).abs();
        }
    }
    let z_panel = panel(z.clone(), vec![0.0; count], vec![1.0; count], None, None);
    let mr_panel = panel(mr, vec![d2; count], vec![d3; count], Some(0.0), None);
    let mut out = empty_output("z-mr");
    out.points = count;
    out.plotted = present.len();
    out.observed = present.len();
    out.missing = count - present.len();
    out.panels = vec![panel_out("z", &z_panel, &input.tests), panel_out("mr", &mr_panel, &tests_up_to(&input.tests, 1))];
    out.groups = Some(groups);
    out.runs = Some(runs.len());
    Ok(out)
}

fn standardize(z: &mut [f64], y: &[f64], rows: &[usize], m: (f64, f64), sigma: f64, part: &str) -> Result<(), EngineError> {
    if !(sigma > 0.0 && sigma.is_finite()) {
        return Err(EngineError::new(format!("Part {part} shows no variation from one value to the next: give its standard deviation.")));
    }
    for &i in rows {
        if y[i].is_finite() {
            z[i] = ((y[i] - m.0) - m.1) / sigma;
            if !z[i].is_finite() {
                return Err(EngineError::new("A value is too far from its part's mean to chart."));
            }
        }
    }
    Ok(())
}

/// The subgroups' values present, and the counts of the values present and missing.
fn subgroups_of(input: &SpecialChartInput) -> Result<(Vec<Vec<f64>>, usize, usize), EngineError> {
    let subgroups = input.subgroups.as_ref().ok_or_else(|| EngineError::new("The chart needs its subgroups."))?;
    if subgroups.len() > MOST_POINTS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_POINTS} subgroups.")));
    }
    let groups: Vec<Vec<f64>> = subgroups.iter().map(|g| g.iter().flatten().copied().collect()).collect();
    if groups.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("A value is too large to chart."));
    }
    let total: usize = subgroups.iter().map(Vec::len).sum();
    let observed: usize = groups.iter().map(Vec::len).sum();
    Ok((groups, observed, total - observed))
}

fn method_of(input: &SpecialChartInput, default: &str) -> Result<String, EngineError> {
    let method = input.sigma_method.clone().unwrap_or_else(|| default.to_owned());
    if !["pooled", "sbar", "rbar"].contains(&method.as_str()) {
        return Err(EngineError::new("σ is estimated by the pooled standard deviation, Sbar or Rbar."));
    }
    Ok(method)
}

fn between_within(input: &SpecialChartInput) -> Result<SpecialChartOutput, EngineError> {
    let (groups, observed, missing) = subgroups_of(input)?;
    let count = groups.len();
    let within = input.within.as_deref().unwrap_or("r");
    if within != "r" && within != "s" {
        return Err(EngineError::new("The chart within subgroups is an R or an S chart."));
    }
    let method = method_of(input, if within == "s" { "sbar" } else { "rbar" })?;
    let present: Vec<usize> = (0..count).filter(|&i| !groups[i].is_empty()).collect();
    if present.len() < 2 {
        return Err(EngineError::new("An I-MR-R/S chart needs at least two subgroups with values."));
    }
    if !groups.iter().any(|g| g.len() >= 2) {
        return Err(EngineError::new("An I-MR-R/S chart needs subgroups of two or more values to see the variation within them."));
    }
    // Each mean as the first value plus the mean of the departures from it, which are exact, so the
    // moving ranges of means far from 0 keep their digits.
    let origin = groups[present[0]][0];
    let departures = |g: &Vec<f64>| if g.is_empty() { f64::NAN } else { mean(&g.iter().map(|v| v - origin).collect::<Vec<_>>()) };
    let offsets: Vec<f64> = groups.iter().map(departures).collect();
    let means: Vec<f64> = offsets.iter().map(|d| origin + d).collect();
    let grand = origin + mean(&present.iter().map(|&i| offsets[i]).collect::<Vec<_>>());
    let (d2, d3) = range_constants(2);
    let mut mr = vec![f64::NAN; count];
    for i in 1..count {
        if offsets[i].is_finite() && offsets[i - 1].is_finite() {
            mr[i] = (offsets[i] - offsets[i - 1]).abs();
        }
    }
    let ranges: Vec<f64> = mr.iter().copied().filter(|v| v.is_finite()).collect();
    if ranges.is_empty() {
        return Err(EngineError::new("The moving ranges need two subgroups in a row with values."));
    }
    let average = mean(&ranges);
    let sigma_means = average / d2;
    let sigma_within = within_sigma(&groups, &method)?;
    if !sigma_within.is_finite() {
        return Err(EngineError::new("The data show no variation within subgroups."));
    }
    let inverse = mean(&present.iter().map(|&i| 1.0 / groups[i].len() as f64).collect::<Vec<_>>());
    let between = (sigma_means * sigma_means - sigma_within * sigma_within * inverse).max(0.0).sqrt();
    let total = (between * between + sigma_within * sigma_within).sqrt();
    let i_panel = panel(means.clone(), vec![grand; count], vec![sigma_means; count], None, None);
    let mr_panel = panel(mr, vec![d2 * sigma_means; count], vec![d3 * sigma_means; count], Some(0.0), None);
    let (mut w, mut center, mut sd) = (vec![f64::NAN; count], vec![f64::NAN; count], vec![f64::NAN; count]);
    for (i, g) in groups.iter().enumerate() {
        let n = g.len();
        if n < 2 {
            continue;
        }
        if within == "r" {
            let (d2n, d3n) = range_constants(n as u32);
            let (lo, hi) = g.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
            (w[i], center[i], sd[i]) = (hi - lo, d2n * sigma_within, d3n * sigma_within);
        } else {
            let c = c4(n as f64);
            (w[i], center[i], sd[i]) = (std_ddof1(g), c * sigma_within, sigma_within * (1.0 - c * c).max(0.0).sqrt());
        }
    }
    let w_panel = panel(w, center, sd, Some(0.0), None);
    let mut out = empty_output("i-mr-r-s");
    out.points = count;
    out.plotted = present.len();
    out.observed = observed;
    out.missing = missing;
    out.panels = vec![
        panel_out("i", &i_panel, &input.tests),
        panel_out("mr", &mr_panel, &tests_up_to(&input.tests, 1)),
        panel_out(within, &w_panel, &tests_up_to(&input.tests, 4)),
    ];
    out.mean = Some(grand);
    out.sigma_means = Some(sigma_means);
    out.average_moving_range = Some(average);
    out.sigma_within = Some(sigma_within);
    out.sigma_between = Some(between);
    out.sigma_total = Some(total);
    out.sizes = Some(groups.iter().map(Vec::len).collect());
    Ok(out)
}

fn zone(input: &SpecialChartInput) -> Result<SpecialChartOutput, EngineError> {
    let (groups, observed, missing) = subgroups_of(input)?;
    let count = groups.len();
    let weights = input.weights.clone().unwrap_or_else(|| vec![0.0, 2.0, 4.0, 8.0]);
    if weights.len() != 4
        || weights.iter().any(|w| !(w.is_finite() && *w >= 0.0))
        || weights.windows(2).any(|w| w[1] < w[0])
        || weights[3] <= 0.0
    {
        return Err(EngineError::new("The four weights are 0 or more, each at least the one before, and the last above 0."));
    }
    let reset = input.reset.unwrap_or(true);
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let present: Vec<usize> = (0..count).filter(|&i| sizes[i] > 0).collect();
    if present.len() < 2 {
        return Err(EngineError::new("A zone chart needs at least two subgroups with values."));
    }
    let individuals = sizes.iter().all(|&n| n <= 1);
    // Means as the first value plus the mean of the exact departures from it.
    let origin = groups[present[0]][0];
    let all: Vec<f64> = groups.concat().iter().map(|v| v - origin).collect();
    let (mu, mean_given) = match input.mean {
        Some(m) if m.is_finite() => (m, true),
        Some(_) => return Err(EngineError::new("The mean is not a number.")),
        None => (origin + mean(&all), false),
    };
    let mu_offset = if mean_given { mu - origin } else { mean(&all) };
    let (sigma, sigma_given) = match input.sigma {
        Some(s) if s > 0.0 && s.is_finite() => (s, true),
        Some(_) => return Err(EngineError::new("The standard deviation must be above 0.")),
        None if individuals => {
            let ranges: Vec<f64> =
                (1..count).filter(|&i| sizes[i] == 1 && sizes[i - 1] == 1).map(|i| (groups[i][0] - groups[i - 1][0]).abs()).collect();
            if ranges.is_empty() {
                return Err(EngineError::new("The moving ranges need two values in a row."));
            }
            (mean(&ranges) / range_constants(2).0, false)
        }
        None => (within_sigma(&groups, &method_of(input, "pooled")?)?, false),
    };
    if !(sigma > 0.0 && sigma.is_finite()) {
        return Err(EngineError::new("The data show no variation to set the zones by; give the process standard deviation."));
    }
    let offsets: Vec<f64> =
        groups.iter().map(|g| if g.is_empty() { f64::NAN } else { mean(&g.iter().map(|v| v - origin).collect::<Vec<_>>()) }).collect();
    let means: Vec<f64> = offsets.iter().map(|d| origin + d).collect();
    let (mut zones, mut sides, mut scores, mut signals) = (vec![None; count], vec![None; count], vec![None; count], Vec::new());
    let (mut score, mut side, mut fresh) = (0.0_f64, 0_i32, true);
    for &i in &present {
        let z = (offsets[i] - mu_offset) / (sigma / (sizes[i] as f64).sqrt());
        let distance = z.abs();
        let zone = if distance <= 1.0 {
            1
        } else if distance <= 2.0 {
            2
        } else if distance <= 3.0 {
            3
        } else {
            4
        };
        let here = if z > 0.0 {
            1
        } else if z < 0.0 {
            -1
        } else {
            0
        };
        let weight = weights[zone - 1];
        if fresh || (here != 0 && side != 0 && here != side) {
            score = weight;
        } else {
            score += weight;
        }
        fresh = false;
        if here != 0 {
            side = here;
        }
        zones[i] = Some(zone as u32);
        sides[i] = Some(here);
        scores[i] = Some(score);
        if score >= weights[3] {
            signals.push(i);
            if reset {
                fresh = true;
                side = 0;
            }
        }
    }
    let sd: Vec<f64> = sizes.iter().map(|&n| if n > 0 { sigma / (n as f64).sqrt() } else { f64::NAN }).collect();
    let means_panel = panel(means, vec![mu; count], sd, None, None);
    let score_values: Vec<f64> = scores.iter().map(|s| s.unwrap_or(f64::NAN)).collect();
    let mut out = empty_output("zone");
    out.points = count;
    out.plotted = present.len();
    out.observed = observed;
    out.missing = missing;
    let mut score_panel = panel_out("score", &panel(score_values, vec![0.0; count], vec![0.0; count], None, None), &[]);
    score_panel.center = score_panel.values.iter().map(|v| v.map(|_| 0.0)).collect();
    score_panel.lower = vec![None; count];
    score_panel.upper = score_panel.values.iter().map(|v| v.map(|_| weights[3])).collect();
    out.panels = vec![panel_out("xbar", &means_panel, &[]), score_panel];
    out.mean = Some(mu);
    out.mean_given = mean_given;
    out.sigma = Some(sigma);
    out.sigma_given = sigma_given;
    out.sizes = Some(sizes);
    out.zones = Some(zones);
    out.sides = Some(sides);
    out.scores = Some(scores);
    out.signals = Some(signals);
    out.weights = Some(weights);
    Ok(out)
}
