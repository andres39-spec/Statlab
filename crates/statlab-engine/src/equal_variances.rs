//! Stat › ANOVA › Test for equal variances: whether the levels of a factor share one standard
//! deviation, by the methods Minitab 22.6's help describes.
//!
//! - Each level's standard deviation with a Bonferroni confidence interval, each at level 1 − α/k:
//!   Bonett's (2006), or for normal data the chi-square interval.
//! - The multiple comparisons test of Banga and Fox (Minitab's white paper "Multiple comparisons
//!   method"), from Bonett's test of two standard deviations: for each pair of levels the pooled
//!   kurtosis γ̂ᵢⱼ about the trimmed means and bᵢⱼ = √((γ̂ᵢⱼ − rᵢ)/(nᵢ − 1) + (γ̂ᵢⱼ − rⱼ)/(nⱼ − 1)),
//!   rᵢ = (nᵢ − 3)/nᵢ, the standard error of ln(Sᵢ²/Sⱼ²); the Vᵢ that best fit Vᵢ + Vⱼ ≈ bᵢⱼ
//!   (Hochberg, Weiss and Hart, 1982); and each level's interval Sᵢ√cᵢ·exp(±z·Vᵢ/2), z = q/√2 with
//!   q the upper α point of the range of k standard normal values and cᵢ = nᵢ/(nᵢ − z), so two
//!   intervals fail to overlap exactly when that pair differs at α. The white paper and Minitab's
//!   help print exp(±z·Vᵢ), the width on the scale of the variance; their numbers are these. Its
//!   p-value is the smallest over the pairs of P(Q > z√2), z the root of Bonett's equation
//!   (`smallest_root`) and Q the range of k standard normal values. With two levels, z is the
//!   normal's upper α/2 point, Vᵢ = bᵢ/(b₁ + b₂)·√(b₁² + b₂²), and the p-value is Bonett's own.
//! - Levene's test as Brown and Forsythe (1974) modified it: the one-way ANOVA of the absolute
//!   deviations from each level's median.
//! - For normal data, Bartlett's test, or the F test with two levels.
//!
//! The Show-code Python (statlab-report's `scripts/equal_variances.rs`) computes the same with
//! SciPy, and scripts/references/equalVariances.py holds the engine to mpmath and the published
//! examples.

use serde::{Deserialize, Serialize};
use statlab_core::range::{normal_range_sf, studentized_range_isf};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::anova::centred;
use crate::basic_tests::{chi2_ge, chi2_quantile, f_tails, fourth_moment, median, solve, z_upper_quantile};
use crate::descriptive::present;

/// The most levels the test takes.
pub const MOST_LEVELS: usize = 100;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualVariancesInput {
    /// Each level's values; a missing one is null.
    pub levels: Vec<Vec<Option<f64>>>,
    /// The confidence level, 1 − α.
    pub level: f64,
    /// Bartlett's test (or the F test) for normal data, rather than the multiple comparisons test.
    pub normal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelRow {
    #[serde(rename = "N")]
    pub n: usize,
    #[serde(rename = "StDev")]
    pub stdev: Option<f64>,
    /// The Bonferroni confidence interval for σ.
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The multiple comparison interval.
    pub mc_lower: Option<f64>,
    pub mc_upper: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct McTest {
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FTest {
    pub statistic: Option<f64>,
    #[serde(rename = "DF")]
    pub df: [usize; 2],
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChiTest {
    pub statistic: f64,
    #[serde(rename = "DF")]
    pub df: usize,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EqualVariancesOutput {
    pub levels: Vec<LevelRow>,
    /// The multiple comparisons test; none for normal data or when a level does not vary.
    pub mc: Option<McTest>,
    pub levene: FTest,
    pub bartlett: Option<ChiTest>,
    pub f: Option<FTest>,
}

/// The values' variance, summed about their exact mean.
fn variance(data: &[f64]) -> f64 {
    centred(data).ss / (data.len() as f64 - 1.0)
}

/// Bonett's interval for σ at the one-sided level γ; none when n is not above z or nothing varies.
fn bonett_interval(data: &[f64], s2: f64, gamma: f64) -> (Option<f64>, Option<f64>) {
    let n = data.len() as f64;
    let z = z_upper_quantile(gamma);
    if n <= z || s2 == 0.0 {
        return (None, None);
    }
    let kurtosis = n * fourth_moment(data) / ((n - 1.0) * s2).powi(2);
    let se = ((kurtosis - (n - 3.0) / n) / (n - 1.0)).sqrt();
    let c = n / (n - z);
    ((c * s2 * (-c * z * se).exp()).sqrt().into(), (c * s2 * (c * z * se).exp()).sqrt().into())
}

/// The chi-square interval for σ at the one-sided level γ.
fn chi_square_interval(n: usize, s2: f64, gamma: f64) -> (Option<f64>, Option<f64>) {
    let df = n as f64 - 1.0;
    ((df * s2 / chi2_quantile(1.0 - gamma, df)).sqrt().into(), (df * s2 / chi2_quantile(gamma, df)).sqrt().into())
}

/// The smallest root of Bonett's L(z) = ln(na/nb) + ln((nb − z)/(na − z)) − z·se + ln(va/vb), for
/// z below both sizes (the white paper's algorithm): with equal sizes a line, whose root is
/// ln(va/vb)/se however far out; with na < nb convex, its smallest root left of its minimum z_m, or
/// none when L(z_m) > 0; with na > nb falling, its one root below nb.
fn smallest_root(na: f64, nb: f64, log_ratio: f64, se: f64) -> Option<f64> {
    if na == nb {
        return Some(log_ratio / se);
    }
    let l = |z: f64| (na / nb).ln() + ((nb - z) / (na - z)).ln() - z * se + log_ratio;
    let high = if na < nb {
        let zm = (na + nb - ((na - nb) * (na - nb - 4.0 / se)).sqrt()) / 2.0;
        if l(zm) > 0.0 {
            return None;
        }
        zm
    } else {
        nb - nb * 1e-15
    };
    let mut low = high - 1.0;
    while l(low) <= 0.0 {
        low = high - 2.0 * (high - low);
    }
    Some(solve(|z| -l(z), low, high))
}

/// The one-way ANOVA F test of the groups (Levene's, on the absolute deviations from the medians);
/// no statistic when nothing varies within them.
fn one_way_f(groups: &[Vec<f64>]) -> FTest {
    let k = groups.len();
    let everything: Vec<f64> = groups.concat();
    let total = centred(&everything);
    let big_n = total.n;
    let grand = total.mean + total.correction;
    let summaries: Vec<_> = groups.iter().map(|g| centred(g)).collect();
    let between = fsum(summaries.iter().map(|s| {
        let gap = s.mean + s.correction - grand;
        s.n as f64 * gap * gap
    }));
    let within = fsum(summaries.iter().map(|s| s.ss));
    let df = [k - 1, big_n - k];
    if within == 0.0 || df[1] == 0 {
        return FTest { statistic: None, df, p: None };
    }
    let f = (between / df[0] as f64) / (within / df[1] as f64);
    FTest { statistic: Some(f), df, p: Some(f_tails(f, df[0] as f64, df[1] as f64).1) }
}

/// Test for equal variances.
pub fn equal_variances(input: &EqualVariancesInput) -> Result<EqualVariancesOutput, EngineError> {
    let level = input.level;
    if !(level > 0.0 && level < 1.0) {
        return Err(EngineError::new("The confidence level is not between 0 and 1."));
    }
    if input.levels.len() > MOST_LEVELS {
        return Err(EngineError::new(format!("The test for equal variances takes at most {MOST_LEVELS} levels.")));
    }
    let data: Vec<Vec<f64>> = input.levels.iter().map(|values| present(values)).collect();
    if data.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("A value is too large to analyze."));
    }
    let used: Vec<usize> = (0..data.len()).filter(|&i| !data[i].is_empty()).collect();
    let k = used.len();
    if k < 2 {
        return Err(EngineError::new("The test for equal variances needs at least two levels with values."));
    }
    if used.iter().any(|&i| data[i].len() < 2) {
        return Err(EngineError::new("Each level needs at least two values, to estimate its spread."));
    }
    let alpha = 1.0 - level;
    let kf = k as f64;
    let gamma = alpha / (2.0 * kf);
    let variances: Vec<f64> = data.iter().map(|values| if values.len() >= 2 { variance(values) } else { f64::NAN }).collect();
    let mut levels: Vec<LevelRow> = data
        .iter()
        .zip(&variances)
        .map(|(values, &s2)| {
            if values.is_empty() {
                return LevelRow { n: 0, stdev: None, lower: None, upper: None, mc_lower: None, mc_upper: None };
            }
            let (lower, upper) =
                if input.normal { chi_square_interval(values.len(), s2, gamma) } else { bonett_interval(values, s2, gamma) };
            LevelRow { n: values.len(), stdev: Some(s2.sqrt()), lower, upper, mc_lower: None, mc_upper: None }
        })
        .collect();
    let groups: Vec<Vec<f64>> = used.iter().map(|&i| data[i].clone()).collect();
    let s2: Vec<f64> = used.iter().map(|&i| variances[i]).collect();
    let ns: Vec<f64> = groups.iter().map(|g| g.len() as f64).collect();
    let deviations: Vec<Vec<f64>> = groups
        .iter()
        .map(|g| {
            let m = median(g);
            g.iter().map(|v| (v - m).abs()).collect()
        })
        .collect();
    let levene = one_way_f(&deviations);
    let constant = s2.contains(&0.0);
    if input.normal {
        let (mut bartlett, mut f) = (None, None);
        if !constant && k == 2 {
            let statistic = s2[0] / s2[1];
            let df = [groups[0].len() - 1, groups[1].len() - 1];
            let (below, above) = f_tails(statistic, df[0] as f64, df[1] as f64);
            f = Some(FTest { statistic: Some(statistic), df, p: Some((2.0 * below.min(above)).min(1.0)) });
        } else if !constant {
            let v: Vec<f64> = ns.iter().map(|n| n - 1.0).collect();
            let sum_v = fsum(v.iter().copied());
            let pooled = fsum(v.iter().zip(&s2).map(|(vi, si)| vi * si)) / sum_v;
            let correction = 1.0 + (fsum(v.iter().map(|vi| 1.0 / vi)) - 1.0 / sum_v) / (3.0 * (kf - 1.0));
            let statistic = (sum_v * pooled.ln() - fsum(v.iter().zip(&s2).map(|(vi, si)| vi * si.ln()))) / correction;
            bartlett = Some(ChiTest { statistic, df: k - 1, p: chi2_ge(statistic, kf - 1.0) });
        }
        return Ok(EqualVariancesOutput { levels, mc: None, levene, bartlett, f });
    }
    if constant {
        return Ok(EqualVariancesOutput { levels, mc: None, levene, bartlett: None, f: None });
    }
    let q4: Vec<f64> = groups.iter().map(|g| fourth_moment(g)).collect();
    let r: Vec<f64> = ns.iter().map(|n| (n - 3.0) / n).collect();
    let pooled_kurtosis = |i: usize, j: usize| (ns[i] + ns[j]) * (q4[i] + q4[j]) / ((ns[i] - 1.0) * s2[i] + (ns[j] - 1.0) * s2[j]).powi(2);
    let (v, z) = if k == 2 {
        let g = pooled_kurtosis(0, 1);
        let b: Vec<f64> = (0..2).map(|i| ((g - r[i]) / (ns[i] - 1.0)).sqrt()).collect();
        let whole = (b[0] * b[0] + b[1] * b[1]).sqrt();
        (vec![b[0] / (b[0] + b[1]) * whole, b[1] / (b[0] + b[1]) * whole], z_upper_quantile(alpha / 2.0))
    } else {
        let mut b = vec![vec![0.0; k]; k];
        for i in 0..k {
            for j in 0..k {
                if i != j {
                    let g = pooled_kurtosis(i, j);
                    b[i][j] = ((g - r[i]) / (ns[i] - 1.0) + (g - r[j]) / (ns[j] - 1.0)).sqrt();
                }
            }
        }
        let total = fsum((0..k).flat_map(|j| (j + 1..k).map(move |l| (j, l))).map(|(j, l)| b[j][l]));
        let v =
            (0..k).map(|i| ((kf - 1.0) * fsum((0..k).filter(|&j| j != i).map(|j| b[i][j])) - total) / ((kf - 1.0) * (kf - 2.0))).collect();
        (v, studentized_range_isf(alpha, kf, f64::INFINITY) / std::f64::consts::SQRT_2)
    };
    for (a, &i) in used.iter().enumerate() {
        if ns[a] > z && v[a] > 0.0 {
            let centre = (ns[a] / (ns[a] - z) * s2[a]).sqrt();
            levels[i].mc_lower = Some(centre * (-z * v[a] / 2.0).exp());
            levels[i].mc_upper = Some(centre * (z * v[a] / 2.0).exp());
        }
    }
    let tail = |root: Option<f64>| root.map_or(0.0, |z| normal_range_sf(z * std::f64::consts::SQRT_2, kf));
    let mut p: Option<f64> = None;
    for a in 0..k {
        for c in a + 1..k {
            let se = v[a] + v[c];
            if !(se > 0.0 && se.is_finite()) {
                continue;
            }
            let pair = if ns[a] == ns[c] {
                tail(smallest_root(ns[a], ns[c], (s2[a] / s2[c]).ln(), se).map(f64::abs))
            } else {
                tail(smallest_root(ns[a], ns[c], (s2[a] / s2[c]).ln(), se)).min(tail(smallest_root(ns[c], ns[a], (s2[c] / s2[a]).ln(), se)))
            };
            p = Some(p.map_or(pair, |p| p.min(pair)));
        }
    }
    Ok(EqualVariancesOutput { levels, mc: Some(McTest { p }), levene, bartlett: None, f: None })
}
