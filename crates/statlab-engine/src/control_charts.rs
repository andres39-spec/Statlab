//! Stat › Control Charts: the Xbar-R, Xbar-S, Xbar, R, S, I-MR, I, MR, P, NP, C and U charts, with
//! the 8 tests for special causes, stages and historical values. A translation of the Python in
//! src/analyses/controlPython.ts, line by line: `within_sigma`, `stage_bounds`, `known`, `panel`,
//! `special_causes`, the three `chart_of` (subgroups, individuals, attributes) and the loop that
//! makes `result`, with d2, d3 and c4 from statlab-core's `constants`.

use serde::{Deserialize, Serialize};
use statlab_core::constants::{c4, range_constants};
use statlab_core::sum::{np_mean, np_sum};

use crate::EngineError;
use crate::descriptive::present;
use crate::parts::{PyDict, dict_literal, in_square_range};

/// The variables the script starts with: the chart (which sets its family and panels), `charts`
/// in order (a name given twice keeps its first place and its last data, as in a dict literal),
/// `tests` as [test, K] pairs in order, `sigma_method` and `historical` (each list at least one
/// value long, None to estimate).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ControlChartInput {
    pub chart: String,
    pub charts: Vec<ChartData>,
    pub tests: Vec<(u32, u32)>,
    pub sigma: String,
    pub historical: Historical,
}

/// One chart's data: subgroups (Xbar, R and S charts), values (I and MR charts) or counts with
/// their subgroup sizes (P, NP and U charts; C charts have none), and where each stage starts.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartData {
    pub name: String,
    #[serde(default)]
    pub subgroups: Option<Vec<Vec<Option<f64>>>>,
    #[serde(default)]
    pub values: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub counts: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub sizes: Option<Vec<Option<f64>>>,
    pub stages: Vec<usize>,
}

/// Known values to use instead of estimates: one for all stages, or one per stage.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Historical {
    pub mean: Vec<Option<f64>>,
    #[serde(default)]
    pub sigma: Vec<Option<f64>>,
}

/// A stage: its first point, and the center and σ its limits come from.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StageOutput {
    pub start: usize,
    pub mean: f64,
    pub sigma: f64,
}

/// A panel as the script shows it: points, center line, limits, and the points failing each test
/// (by its number, as text, the way JSON writes a dict's int keys).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PanelOutput {
    pub values: Vec<f64>,
    pub center: Vec<f64>,
    pub ucl: Vec<f64>,
    pub lcl: Vec<f64>,
    pub tests: PyDict<Vec<usize>>,
}

/// One chart in `result`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "N*")]
    pub missing: usize,
    pub sizes: Option<Vec<f64>>,
    pub stages: Vec<StageOutput>,
    pub panels: PyDict<PanelOutput>,
}

#[derive(Clone, Copy, PartialEq)]
enum Family {
    Subgroups,
    Individuals,
    Attributes,
}

/// The family and panels of each chart (`PANELS` in src/analyses/controlChartResult.ts).
fn chart_kind(chart: &str) -> Option<(Family, &'static [&'static str])> {
    Some(match chart {
        "xbar-r" => (Family::Subgroups, &["xbar", "r"]),
        "xbar-s" => (Family::Subgroups, &["xbar", "s"]),
        "xbar" => (Family::Subgroups, &["xbar"]),
        "r" => (Family::Subgroups, &["r"]),
        "s" => (Family::Subgroups, &["s"]),
        "i-mr" => (Family::Individuals, &["i", "mr"]),
        "i" => (Family::Individuals, &["i"]),
        "mr" => (Family::Individuals, &["mr"]),
        "p" => (Family::Attributes, &["p"]),
        "np" => (Family::Attributes, &["np"]),
        "c" => (Family::Attributes, &["c"]),
        "u" => (Family::Attributes, &["u"]),
        _ => return None,
    })
}

/// Python's `math.sqrt`, which raises on a negative number where Rust's gives NaN.
fn py_sqrt(x: f64) -> Result<f64, EngineError> {
    if x < 0.0 {
        return Err(EngineError::new(
            "The control limits cannot be worked out from these values: check that no count is negative or larger than its subgroup.",
        ));
    }
    Ok(x.sqrt())
}

/// A missing value (None) as the script's nan.
fn nan_for_missing(values: &[Option<f64>]) -> Vec<f64> {
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        out.push(value.unwrap_or(f64::NAN));
    }
    out
}

/// The values that are not nan (`x[~np.isnan(x)]`).
fn not_nan(values: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    for &v in values {
        if !v.is_nan() {
            out.push(v);
        }
    }
    out
}

/// NumPy's `np.ptp` of values with none missing: the largest less the smallest.
fn ptp(values: &[f64]) -> f64 {
    let (mut low, mut high) = (values[0], values[0]);
    for &v in values {
        if v < low {
            low = v;
        }
        if v > high {
            high = v;
        }
    }
    high - low
}

/// NumPy's sum of squared deviations from `mean`, `np.sum((g - mean) ** 2)`, each square a product.
pub(crate) fn squared_deviations(values: &[f64], mean: f64) -> f64 {
    let mut squares = Vec::with_capacity(values.len());
    for x in values {
        let d = x - mean;
        squares.push(d * d);
    }
    np_sum(&squares)
}

/// NumPy's `g.std(ddof=1)` for 2 or more values: the mean as the sum over n, then the sum of the
/// squared deviations, over n − 1, and its square root.
pub(crate) fn std_ddof1(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    (squared_deviations(values, np_sum(values) / n) / (n - 1.0)).sqrt()
}

/// σ within subgroups from the subgroups with 2 or more values, each subgroup weighted as in
/// common quality software's methods for unequal sizes: Rbar (weights d2²/d3²), Sbar (weights c4²/(1 − c4²)) or
/// the pooled standard deviation divided by c4(d + 1), d its degrees of freedom.
pub(crate) fn within_sigma(groups: &[Vec<f64>], method: &str) -> Result<f64, EngineError> {
    let (mut terms, mut weights) = (Vec::new(), Vec::new());
    // The pooled standard deviation's degrees of freedom, and Python's sum of the groups' sums of
    // squares, one after another from 0.
    let (mut dof, mut total) = (0, 0.0);
    for g in groups {
        if g.len() < 2 {
            continue;
        }
        if method == "rbar" {
            let (d2, d3) = range_constants(g.len() as u32);
            let f = (d2 * d2) / (d3 * d3);
            terms.push(f * ptp(g) / d2);
            weights.push(f);
        } else if method == "sbar" {
            let c = c4(g.len() as f64);
            let h = (c * c) / (1.0 - c * c);
            terms.push(h * std_ddof1(g) / c);
            weights.push(h);
        } else {
            dof += g.len() - 1;
            total += squared_deviations(g, np_mean(g));
        }
    }
    if method == "rbar" || method == "sbar" {
        return Ok(if weights.is_empty() { f64::NAN } else { np_sum(&terms) / np_sum(&weights) });
    }
    if dof == 0 {
        return Ok(f64::NAN);
    }
    let pooled = py_sqrt(total / dof as f64)?;
    Ok(pooled / c4((dof + 1) as f64))
}

/// Each stage's points, as (first, past the last).
/// The app always gives stage starts in order and within the data; input from elsewhere that
/// doesn't is refused here rather than read past the end.
fn stage_bounds(starts: &[usize], length: usize) -> Result<Vec<(usize, usize)>, EngineError> {
    let mut bounds = Vec::with_capacity(starts.len());
    for (k, &start) in starts.iter().enumerate() {
        let end = if k + 1 < starts.len() { starts[k + 1] } else { length };
        if start > end || end > length {
            return Err(EngineError::new("The input is not what this command takes: the stages must start in order, within the data."));
        }
        bounds.push((start, end));
    }
    Ok(bounds)
}

/// The historical value for a stage: one value for all stages or one per stage; None to estimate.
fn known(values: &[Option<f64>], stage: usize) -> Result<Option<f64>, EngineError> {
    let value = if values.len() > 1 { values.get(stage) } else { values.first() };
    // Python raises an IndexError here.
    value
        .copied()
        .ok_or_else(|| EngineError::new("There are more stages than historical values: give one value for all stages, or one for each."))
}

/// NumPy's `np.maximum` and `np.minimum`: NaN if either is NaN.
fn np_maximum(a: f64, b: f64) -> f64 {
    if a >= b || a.is_nan() { a } else { b }
}

fn np_minimum(a: f64, b: f64) -> f64 {
    if a <= b || a.is_nan() { a } else { b }
}

/// A chart's points with the center line and 3-sigma limits, `sd` being each point's standard
/// deviation. Limits stop where the statistic cannot go: 0 for ranges and counts, 1 for a proportion.
pub(crate) struct Panel {
    pub(crate) values: Vec<f64>,
    pub(crate) center: Vec<f64>,
    pub(crate) ucl: Vec<f64>,
    pub(crate) lcl: Vec<f64>,
    pub(crate) sd: Vec<f64>,
}

pub(crate) fn panel(values: Vec<f64>, center: Vec<f64>, sd: Vec<f64>, lower: Option<f64>, upper: Option<&[f64]>) -> Panel {
    let (mut ucl, mut lcl) = (Vec::with_capacity(center.len()), Vec::with_capacity(center.len()));
    for i in 0..center.len() {
        let (mut high, mut low) = (center[i] + 3.0 * sd[i], center[i] - 3.0 * sd[i]);
        if let Some(lower) = lower {
            low = np_maximum(low, lower);
        }
        if let Some(upper) = upper {
            high = np_minimum(high, upper[i]);
        }
        ucl.push(high);
        lcl.push(low);
    }
    Panel { values, center, ucl, lcl, sd }
}

/// The points (counting from 0) that fail each chosen test, stage by stage. A point fails when it
/// completes the pattern, and every later point fails while the pattern goes on. z is a point's
/// distance from the center line in standard deviations; missing points are passed over. A point
/// on the center line is on neither side, and equal neighbours neither rise nor fall.
pub(crate) fn special_causes(p: &Panel, starts: &[usize], chosen: &[(u32, u32)]) -> PyDict<Vec<usize>> {
    let values = &p.values;
    let mut z = Vec::with_capacity(values.len());
    for (i, value) in values.iter().enumerate() {
        z.push((value - p.center[i]) / p.sd[i]);
    }
    let mut failed: Vec<Vec<usize>> = vec![Vec::new(); chosen.len()];
    // The chart itself has already refused stages that don't fit its points.
    for (a, b) in stage_bounds(starts, values.len()).unwrap_or_default() {
        let mut points = Vec::new();
        for (i, z) in z.iter().enumerate().take(b).skip(a) {
            if z.is_finite() {
                points.push(i);
            }
        }
        for k in 0..points.len() {
            let i = points[k];
            for (slot, &(test, big_k)) in chosen.iter().enumerate() {
                // Tests 3 and 4 count K steps (K + 1 points), as K points each rising, falling or
                // turning from the one before; tests 5 and 6 look at K + 1 points.
                let window = if (3..=6).contains(&test) { big_k + 1 } else { big_k } as usize;
                let last = &points[(k + 1).saturating_sub(window)..=k];
                let hit = if test == 1 {
                    // 1 point more than K standard deviations from the center line.
                    z[i].abs() > f64::from(big_k)
                } else if test == 5 || test == 6 {
                    // K out of K + 1 points more than 2 (test 5) or 1 (test 6) σ away, same side.
                    let zone = if test == 5 { 2.0 } else { 1.0 };
                    let mut hit = false;
                    for side in [1.0, -1.0] {
                        let mut beyond = 0;
                        for &j in last {
                            if side * z[j] > zone {
                                beyond += 1;
                            }
                        }
                        hit |= side * z[i] > zone && beyond >= big_k;
                    }
                    hit
                } else if last.len() < window {
                    false
                } else {
                    // Each point of the run, and each step from the one before.
                    let (mut above, mut below, mut within, mut outside) = (true, true, true, true);
                    let (mut rising, mut falling, mut alternating) = (true, true, true);
                    for (m, &j) in last.iter().enumerate() {
                        above &= z[j] > 0.0;
                        below &= z[j] < 0.0;
                        within &= z[j].abs() < 1.0;
                        outside &= z[j].abs() > 1.0;
                        if m > 0 {
                            let step = values[j] - values[last[m - 1]];
                            rising &= step > 0.0;
                            falling &= step < 0.0;
                            alternating &= step != 0.0;
                            if m > 1 {
                                alternating &= sign(step) == -sign(values[last[m - 1]] - values[last[m - 2]]);
                            }
                        }
                    }
                    match test {
                        // K points in a row on the same side of the center line.
                        2 => above || below,
                        // K points in a row, each increasing (or each decreasing) from the one before.
                        3 => rising || falling,
                        // K points in a row, each turning the other way from the one before.
                        4 => alternating,
                        // K points in a row within 1 σ of the center line, either side.
                        7 => within,
                        // Test 8: K points in a row more than 1 σ from the center line, either side.
                        _ => outside,
                    }
                };
                if hit {
                    failed[slot].push(i);
                }
            }
        }
    }
    let mut out = PyDict::new();
    for (slot, points) in failed.into_iter().enumerate() {
        out.insert(&chosen[slot].0.to_string(), points);
    }
    out
}

/// NumPy's `np.sign` of a number that is not NaN.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// What each `chart_of` gives: its panels by statistic, stages, sizes, and the counts of present
/// and missing values.
struct Chart {
    panels: Vec<(&'static str, Panel)>,
    stages: Vec<StageOutput>,
    sizes: Option<Vec<f64>>,
    observed: usize,
    missing: usize,
}

/// Xbar, R and S points, with μ and σ worked out stage by stage. The Xbar center line is the mean
/// of all observations; its limits are μ ± 3σ/√n. The R chart's are d2·σ ± 3·d3·σ and the S
/// chart's c4·σ ± 3·σ·√(1 − c4²), both for each subgroup's own size n.
fn subgroup_chart(
    data: &ChartData,
    subgroups: &[Vec<Option<f64>>],
    sigma_method: &str,
    historical: &Historical,
) -> Result<Chart, EngineError> {
    let count = subgroups.len();
    let (mut groups, mut sizes, mut total, mut observed) = (Vec::with_capacity(count), Vec::with_capacity(count), 0, 0);
    for subgroup in subgroups {
        let group = present(subgroup);
        sizes.push(group.len() as f64);
        observed += group.len();
        total += subgroup.len();
        groups.push(group);
    }
    let nan = || vec![f64::NAN; count];
    let (mut values, mut center, mut sd) = ([nan(), nan(), nan()], [nan(), nan(), nan()], [nan(), nan(), nan()]);
    let mut stages = Vec::new();
    for (k, (a, b)) in stage_bounds(&data.stages, count)?.into_iter().enumerate() {
        let observations = groups[a..b].concat();
        let mu = match known(&historical.mean, k)? {
            Some(mu) => mu,
            None if !observations.is_empty() => np_mean(&observations),
            None => f64::NAN,
        };
        let sigma = match known(&historical.sigma, k)? {
            Some(sigma) => sigma,
            None => within_sigma(&groups[a..b], sigma_method)?,
        };
        stages.push(StageOutput { start: a, mean: mu, sigma });
        for i in a..b {
            let (n, g) = (groups[i].len(), &groups[i]);
            if n == 0 {
                continue;
            }
            (values[0][i], center[0][i], sd[0][i]) = (np_mean(g), mu, sigma / (n as f64).sqrt());
            if n >= 2 {
                let (d2, d3) = range_constants(n as u32);
                (values[1][i], center[1][i], sd[1][i]) = (ptp(g), d2 * sigma, d3 * sigma);
                let c = c4(n as f64);
                (values[2][i], center[2][i], sd[2][i]) = (std_ddof1(g), c * sigma, sigma * py_sqrt(1.0 - c * c)?);
            }
        }
    }
    let [xbar_v, r_v, s_v] = values;
    let [xbar_c, r_c, s_c] = center;
    let [xbar_s, r_s, s_s] = sd;
    let panels = vec![
        ("xbar", panel(xbar_v, xbar_c, xbar_s, None, None)),
        ("r", panel(r_v, r_c, r_s, Some(0.0), None)),
        ("s", panel(s_v, s_c, s_s, Some(0.0), None)),
    ];
    Ok(Chart { panels, stages, sizes: Some(sizes), observed, missing: total - observed })
}

/// Individual values and moving ranges of 2, with μ and σ worked out stage by stage: σ is the
/// average moving range divided by d2(2). A moving range needs both of its values, in one stage.
/// The I chart's limits are μ ± 3σ; the MR chart's d2·σ ± 3·d3·σ, with d2 and d3 for 2 values.
fn individuals_chart(data: &ChartData, values: &[Option<f64>], historical: &Historical) -> Result<Chart, EngineError> {
    let x = nan_for_missing(values);
    let size = x.len();
    let mut mr = vec![f64::NAN; size];
    let (mut center_i, mut sd_i, mut center_mr, mut sd_mr) =
        (vec![f64::NAN; size], vec![f64::NAN; size], vec![f64::NAN; size], vec![f64::NAN; size]);
    let (d2, d3) = range_constants(2);
    let mut stages = Vec::new();
    for (k, (a, b)) in stage_bounds(&data.stages, size)?.into_iter().enumerate() {
        for i in a + 1..b {
            mr[i] = (x[i] - x[i - 1]).abs();
        }
        let (present, ranges) = (not_nan(&x[a..b]), not_nan(&mr[a..b]));
        let mu = match known(&historical.mean, k)? {
            Some(mu) => mu,
            None if !present.is_empty() => np_mean(&present),
            None => f64::NAN,
        };
        let sigma = match known(&historical.sigma, k)? {
            Some(sigma) => sigma,
            None if !ranges.is_empty() => np_mean(&ranges) / d2,
            None => f64::NAN,
        };
        stages.push(StageOutput { start: a, mean: mu, sigma });
        for i in a..b {
            (center_i[i], sd_i[i]) = (mu, sigma);
        }
        for i in a + 1..b {
            (center_mr[i], sd_mr[i]) = (d2 * sigma, d3 * sigma);
        }
    }
    let observed = not_nan(&x).len();
    let panels = vec![("i", panel(x, center_i, sd_i, None, None)), ("mr", panel(mr, center_mr, sd_mr, Some(0.0), None))];
    Ok(Chart { panels, stages, sizes: None, observed, missing: size - observed })
}

/// P, NP, C or U chart points, with the proportion defective or mean count worked out stage by
/// stage from all the stage's counts and subgroup sizes.
fn attribute_chart(chart: &'static str, data: &ChartData, counts: &[Option<f64>], historical: &Historical) -> Result<Chart, EngineError> {
    let x = nan_for_missing(counts);
    let size = x.len();
    let n = match &data.sizes {
        Some(sizes) if sizes.len() < size => {
            return Err(EngineError::new("The input is not what this command takes: there are fewer subgroup sizes than counts."));
        }
        Some(sizes) => nan_for_missing(sizes),
        None => vec![1.0; size],
    };
    let mut usable = Vec::with_capacity(size);
    for i in 0..size {
        usable.push(!x[i].is_nan() && !n[i].is_nan() && n[i] > 0.0);
    }
    // A count is of defectives or defects, so never below 0; and a P or NP chart's defectives are
    // items out of the n inspected, so never more than n.
    for i in 0..size {
        if usable[i] && x[i] < 0.0 {
            return Err(EngineError::new(format!(
                "Subgroup {} has a count of {}, below 0: a count of defectives or defects can't be negative.",
                i + 1,
                x[i]
            )));
        }
        if usable[i] && (chart == "p" || chart == "np") && x[i] > n[i] {
            return Err(EngineError::new(format!(
                "Subgroup {} counts {} defectives out of {} items: a P or NP chart's count can't be larger than its subgroup size.",
                i + 1,
                x[i],
                n[i]
            )));
        }
    }
    let (mut values, mut center, mut sd, mut upper) =
        (vec![f64::NAN; size], vec![f64::NAN; size], vec![f64::NAN; size], vec![f64::NAN; size]);
    let mut stages = Vec::new();
    for (k, (a, b)) in stage_bounds(&data.stages, size)?.into_iter().enumerate() {
        let rate = match known(&historical.mean, k)? {
            Some(rate) => rate,
            None => {
                let (mut units, mut defects) = (Vec::new(), Vec::new());
                for i in a..b {
                    if usable[i] {
                        units.push(n[i]);
                        defects.push(x[i]);
                    }
                }
                let (units, defects) = (np_sum(&units), np_sum(&defects));
                if units > 0.0 { defects / units } else { f64::NAN }
            }
        };
        stages.push(StageOutput { start: a, mean: rate, sigma: f64::NAN });
        for i in a..b {
            if !usable[i] {
                continue;
            }
            match chart {
                // Proportion defective: p ± 3·√(p(1 − p)/n), between 0 and 1.
                "p" => (values[i], center[i], sd[i], upper[i]) = (x[i] / n[i], rate, py_sqrt(rate * (1.0 - rate) / n[i])?, 1.0),
                // Number defective: n·p ± 3·√(n·p(1 − p)), between 0 and n.
                "np" => (values[i], center[i], sd[i], upper[i]) = (x[i], n[i] * rate, py_sqrt(n[i] * rate * (1.0 - rate))?, n[i]),
                // Defects per subgroup: c ± 3·√c, from 0.
                "c" => (values[i], center[i], sd[i]) = (x[i], rate, py_sqrt(rate)?),
                // Defects per unit: u ± 3·√(u/n), from 0.
                _ => (values[i], center[i], sd[i]) = (x[i] / n[i], rate, py_sqrt(rate / n[i])?),
            }
        }
    }
    let capped = chart == "p" || chart == "np";
    let panels = vec![(chart, panel(values, center, sd, Some(0.0), if capped { Some(&upper) } else { None }))];
    let mut observed = 0;
    for &u in &usable {
        observed += usize::from(u);
    }
    Ok(Chart { panels, stages, sizes: data.sizes.as_ref().map(|_| n), observed, missing: size - observed })
}

/// The panels a chart shows, each with the points failing the tests it takes: all 8 on Xbar and I
/// charts, tests 1 to 4 on the others.
fn panels_out(panels: &[(&'static str, Panel)], shown: &[&'static str], tests: &[(u32, u32)], starts: &[usize]) -> PyDict<PanelOutput> {
    let mut out = PyDict::new();
    for &statistic in shown {
        let p = &panels.iter().find(|(name, _)| *name == statistic).expect("every chart has its panels").1;
        let mut chosen = Vec::new();
        for &(test, k) in tests {
            if statistic == "xbar" || statistic == "i" || test <= 4 {
                chosen.push((test, k));
            }
        }
        let tests = special_causes(p, starts, &chosen);
        out.insert(
            statistic,
            PanelOutput { values: p.values.clone(), center: p.center.clone(), ucl: p.ucl.clone(), lcl: p.lcl.clone(), tests },
        );
    }
    out
}

/// A chart's panels, its stages and its subgroup sizes (None for single values).
pub(crate) type ChartParts = (PyDict<PanelOutput>, Vec<StageOutput>, Option<Vec<f64>>);

/// The capability summary's control chart (an Xbar-R, Xbar-S or I-MR chart, as `chart` says), in
/// one stage, with the capability analysis's own historical mean and σ: its panels, its stage and
/// its subgroup sizes (None for single values).
pub(crate) fn summary_chart(
    chart: &str,
    subgroups: &[Vec<Option<f64>>],
    values: &[Option<f64>],
    tests: &[(u32, u32)],
    mean: Option<f64>,
    sigma: Option<f64>,
) -> Result<ChartParts, EngineError> {
    let historical = Historical { mean: vec![mean], sigma: vec![sigma] };
    let data = ChartData { name: String::new(), subgroups: None, values: None, counts: None, sizes: None, stages: vec![0] };
    let (chart, shown): (Chart, &[&'static str]) = match chart {
        "i-mr" => (individuals_chart(&data, values, &historical)?, &["i", "mr"]),
        "xbar-r" => (subgroup_chart(&data, subgroups, "rbar", &historical)?, &["xbar", "r"]),
        _ => (subgroup_chart(&data, subgroups, "sbar", &historical)?, &["xbar", "s"]),
    };
    Ok((panels_out(&chart.panels, shown, tests, &data.stages), chart.stages, chart.sizes))
}

fn chart_name(data: &ChartData) -> &str {
    &data.name
}

/// The script's `result`: each chart by name, with the panels its kind shows.
pub fn control_charts(input: &ControlChartInput) -> Result<PyDict<ChartRow>, EngineError> {
    let (family, shown) =
        chart_kind(&input.chart).ok_or_else(|| EngineError::new(format!("There is no control chart named {}.", input.chart)))?;
    let missing_data = || EngineError::new("The input is not what this command takes: a chart has no data of its kind.");
    let mut result = PyDict::new();
    for data in dict_literal(&input.charts, chart_name) {
        match family {
            Family::Subgroups => {
                in_square_range(data.subgroups.iter().flatten().flatten().flatten())?;
            }
            Family::Individuals => in_square_range(data.values.iter().flatten().flatten())?,
            Family::Attributes => {}
        }
        let chart = match family {
            Family::Subgroups => subgroup_chart(data, data.subgroups.as_ref().ok_or_else(missing_data)?, &input.sigma, &input.historical)?,
            Family::Individuals => individuals_chart(data, data.values.as_ref().ok_or_else(missing_data)?, &input.historical)?,
            Family::Attributes => attribute_chart(shown[0], data, data.counts.as_ref().ok_or_else(missing_data)?, &input.historical)?,
        };
        let Chart { panels, stages, sizes, observed, missing } = chart;
        let out = panels_out(&panels, shown, &input.tests, &data.stages);
        result.insert(&data.name, ChartRow { n: observed, missing, sizes, stages, panels: out });
    }
    Ok(result)
}
