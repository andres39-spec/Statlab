//! Stat › Quality Tools › Attribute agreement analysis: how well appraisers who rate samples into
//! categories agree with themselves, with each other and with a known standard, as common quality software's
//! help describes the method.
//!
//! Each appraiser rates each of n samples m times (trials), into k categories numbered in order
//! (0 to k − 1). The tables:
//!
//! - Assessment agreement: the samples matched (every trial of the appraiser alike; every trial the
//!   standard; every rating of every appraiser alike; every rating the standard) out of those
//!   inspected, with Clopper and Pearson's interval (one-sided at 0% and 100%).
//! - Fleiss' kappa for each category and overall, with its standard error under no agreement
//!   beyond chance and the z test of κ > 0. Against the standard, each trial is paired with the
//!   standard as two ratings and the kappas averaged over the trials, their variances summed over
//!   the trials' count squared.
//! - For ordered categories, Kendall's coefficient of concordance W of the trials (mid-ranks for
//!   ties) with its chi-square test, and against the standard Kendall's tau-b of each trial,
//!   averaged, with its z test (corrected toward 0 by 2/(kN(N − 1))).
//! - For two categories with a standard, each appraiser's disagreements.
//!
//! The kappas and W are ratios of whole numbers, worked in 128-bit integers and divided once.
//! scripts/references/attributeAgreement.py holds the engine to exact fractions and mpmath at 40
//! digits, the textile study common quality software's help works, statsmodels' `fleiss_kappa` and SciPy's
//! `kendalltau`; the Show-code Python (statlab-report's `scripts/attribute_agreement.rs`) computes
//! the same with Python's fractions and SciPy.

use serde::{Deserialize, Serialize};
use statlab_core::incomplete::beta_inc_inv;
use statlab_core::scipy::ndtr;
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::basic_tests::chi2_ge;

/// The most samples, ratings of a sample (appraisers × trials) and categories a study takes.
pub const MOST_SAMPLES: usize = 10_000;
pub const MOST_RATINGS: usize = 1_000;
pub const MOST_CATEGORIES: usize = 100;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AttributeAgreementInput {
    /// How many categories there are, numbered 0 to k − 1 in their order.
    pub categories: usize,
    /// `ratings[a][s]`: appraiser a's trials on sample s, each a category's number.
    pub ratings: Vec<Vec<Vec<usize>>>,
    /// Each sample's standard rating, when known.
    #[serde(default)]
    pub standard: Option<Vec<usize>>,
    /// Whether the categories are ordered (Kendall's coefficients).
    #[serde(default)]
    pub ordered: bool,
    /// The confidence level of the intervals, between 0 and 1.
    #[serde(default = "default_level")]
    pub level: f64,
}

fn default_level() -> f64 {
    0.95
}

/// Fleiss' kappa for one category, or overall (the last row), with its test.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct KappaRow {
    pub kappa: Option<f64>,
    pub se: Option<f64>,
    pub z: Option<f64>,
    pub p: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Kendall {
    /// Kendall's coefficient of concordance and its chi-square test.
    Concordance {
        coef: f64,
        #[serde(rename = "chiSquare")]
        chi_square: f64,
        df: usize,
        p: f64,
    },
    /// Kendall's correlation with the standard and its z test.
    Correlation { coef: f64, se: f64, z: f64, p: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disagreement {
    /// Samples whose standard is the first category that every trial put in the second, of the
    /// samples whose standard is the first; and the reverse.
    pub first_as_second: usize,
    pub first_samples: usize,
    pub second_as_first: usize,
    pub second_samples: usize,
    /// Samples whose trials differ, with two trials or more.
    pub mixed: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Agreement {
    pub inspected: usize,
    pub matched: usize,
    pub percent: f64,
    pub lower: f64,
    pub upper: f64,
    /// Each category's kappa, then the overall one.
    pub kappa: Vec<KappaRow>,
    pub kendall: Option<Kendall>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disagreement: Option<Option<Disagreement>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttributeAgreementOutput {
    pub appraisers: usize,
    pub samples: usize,
    pub trials: usize,
    pub categories: usize,
    /// Each appraiser with themselves (two trials or more).
    pub within: Option<Vec<Agreement>>,
    /// Each appraiser against the standard.
    pub vs_standard: Option<Vec<Agreement>>,
    /// All appraisers with each other (two appraisers or more).
    pub between: Option<Agreement>,
    /// All appraisers against the standard.
    pub all_vs_standard: Option<Agreement>,
}

/// Clopper and Pearson's interval for `matched` of `inspected`, in percent: the α/2 and 1 − α/2
/// quantiles of the beta distributions, α where every sample or none matched.
fn interval(matched: usize, inspected: usize, level: f64) -> (f64, f64) {
    let alpha = 1.0 - level;
    let (x, n) = (matched as f64, inspected as f64);
    let lower =
        if matched == 0 { 0.0 } else { beta_inc_inv(if matched == inspected { alpha } else { alpha / 2.0 }, x, n - x + 1.0, false).0 };
    let upper =
        if matched == inspected { 1.0 } else { beta_inc_inv(if matched == 0 { alpha } else { alpha / 2.0 }, x + 1.0, n - x, true).0 };
    (100.0 * lower, 100.0 * upper)
}

fn agreement(matched: usize, inspected: usize, level: f64, kappa: Vec<KappaRow>, kendall: Option<Kendall>) -> Agreement {
    let (lower, upper) = interval(matched, inspected, level);
    Agreement { inspected, matched, percent: 100.0 * matched as f64 / inspected as f64, lower, upper, kappa, kendall, disagreement: None }
}

/// A ratio of whole numbers, divided once.
fn ratio(numerator: i128, denominator: i128) -> f64 {
    numerator as f64 / denominator as f64
}

/// Each category's kappa and variance, then the overall ones, for n samples each rated m times
/// (`rows[s]` the m ratings of sample s); None where a kappa is undefined.
fn fleiss(rows: &[Vec<usize>], k: usize) -> Vec<(Option<f64>, Option<f64>)> {
    let n = rows.len() as i128;
    let m = rows[0].len() as i128;
    let nm = n * m;
    // x[s][j]: the ratings of sample s in category j; totals[j] = Σ_s x[s][j].
    let mut totals = vec![0i128; k];
    let mut agree = vec![0i128; k]; // Σ_s x(m − x)
    let mut squares = 0i128;
    let mut counts = vec![0i128; k];
    for row in rows {
        counts.iter_mut().for_each(|c| *c = 0);
        for &r in row {
            counts[r] += 1;
        }
        for j in 0..k {
            let x = counts[j];
            totals[j] += x;
            agree[j] += x * (m - x);
            squares += x * x;
        }
    }
    let base = 2.0 / (nm * (m - 1)) as f64;
    let mut out = Vec::with_capacity(k + 1);
    // κ_j = 1 − Σx(m − x)·nm / ((m − 1)·S_j(nm − S_j)).
    for j in 0..k {
        let spread = (m - 1) * totals[j] * (nm - totals[j]);
        let kappa = (spread > 0).then(|| ratio(spread - agree[j] * nm, spread));
        out.push((kappa, Some(base)));
    }
    // κ = 1 − (nm² − Σx²)·nm / ((m − 1)·Σ S_j(nm − S_j)), and
    // Var(κ) = 2/(nm(m − 1))·[Q² − nm·Σ S_j(nm − S_j)(nm − 2S_j)]/Q² with Q = Σ S_j(nm − S_j).
    let q: i128 = totals.iter().map(|s| s * (nm - s)).sum();
    if q == 0 {
        out.push((None, None));
    } else {
        let spread = (m - 1) * q;
        let kappa = ratio(spread - (nm * m - squares) * nm, spread);
        let cubic: i128 = totals.iter().map(|s| s * (nm - s) * (nm - 2 * s)).sum();
        let var = base * ratio(q * q - nm * cubic, q * q);
        out.push((Some(kappa), Some(var)));
    }
    out
}

fn kappa_rows(parts: &[(Option<f64>, Option<f64>)]) -> Vec<KappaRow> {
    parts
        .iter()
        .map(|&(kappa, var)| {
            let se = var.map(f64::sqrt);
            match (kappa, se) {
                (Some(kappa), Some(se)) if se > 0.0 => {
                    let z = kappa / se;
                    KappaRow { kappa: Some(kappa), se: Some(se), z: Some(z), p: Some(ndtr(-z)) }
                }
                _ => KappaRow { kappa, se, z: None, p: None },
            }
        })
        .collect()
}

/// The kappas of each trial against the standard, averaged, their variances summed over T².
fn against_standard(trials: &[Vec<usize>], standard: &[usize], k: usize) -> Vec<KappaRow> {
    let sets: Vec<Vec<(Option<f64>, Option<f64>)>> =
        trials.iter().map(|trial| fleiss(&trial.iter().zip(standard).map(|(&r, &s)| vec![r, s]).collect::<Vec<_>>(), k)).collect();
    let t = sets.len() as f64;
    let averaged: Vec<(Option<f64>, Option<f64>)> = (0..=k)
        .map(|j| {
            let kappas: Option<Vec<f64>> = sets.iter().map(|set| set[j].0).collect();
            let variances: Option<Vec<f64>> = sets.iter().map(|set| set[j].1).collect();
            (kappas.map(|v| fsum(v) / t), variances.map(|v| fsum(v) / (t * t)))
        })
        .collect();
    kappa_rows(&averaged)
}

/// Twice each value's mid-rank among the values (whole numbers), and Σ(t³ − t) over its ties.
fn midranks(values: &[usize], k: usize) -> (Vec<i128>, i128) {
    let mut counts = vec![0i128; k];
    for &v in values {
        counts[v] += 1;
    }
    let mut twice = vec![0i128; k];
    let (mut below, mut ties) = (0i128, 0i128);
    for j in 0..k {
        let t = counts[j];
        twice[j] = 2 * below + t + 1;
        ties += t * t * t - t;
        below += t;
    }
    (values.iter().map(|&v| twice[v]).collect(), ties)
}

/// Kendall's coefficient of concordance of the trials (each a rating of every sample).
fn concordance(trials: &[Vec<usize>], k: usize) -> Option<Kendall> {
    let judges = trials.len() as i128;
    let n = trials[0].len();
    let big_n = n as i128;
    let mut sums = vec![0i128; n];
    let mut ties = 0i128;
    for trial in trials {
        let (twice, t) = midranks(trial, k);
        ties += t;
        sums.iter_mut().zip(twice).for_each(|(s, r)| *s += r);
    }
    // 12ΣR² − 3k²N(N + 1)² with R = s/2, over k²N(N² − 1) − kΣT.
    let numerator = 3 * sums.iter().map(|s| s * s).sum::<i128>() - 3 * judges * judges * big_n * (big_n + 1) * (big_n + 1);
    let denominator = judges * judges * big_n * (big_n * big_n - 1) - judges * ties;
    if n < 2 || denominator <= 0 {
        return None;
    }
    let coef = ratio(numerator, denominator);
    let chi_square = ratio(judges * (big_n - 1) * numerator, denominator);
    Some(Kendall::Concordance { coef, chi_square, df: n - 1, p: chi2_ge(chi_square, (n - 1) as f64) })
}

/// Kendall's tau-b of a trial with the standard, from their k × k table; None when either is
/// constant.
fn tau_b(trial: &[usize], standard: &[usize], k: usize) -> Option<f64> {
    let mut table = vec![vec![0i128; k]; k];
    for (&x, &y) in trial.iter().zip(standard) {
        table[x][y] += 1;
    }
    // above[i][j]: the ratings in rows past i and columns past j; and in rows past i, columns
    // before j.
    let mut after = vec![vec![0i128; k + 1]; k + 1]; // Σ over rows ≥ i, columns ≥ j
    for i in (0..k).rev() {
        for j in (0..k).rev() {
            after[i][j] = table[i][j] + after[i + 1][j] + after[i][j + 1] - after[i + 1][j + 1];
        }
    }
    let (mut concordant, mut discordant) = (0i128, 0i128);
    for i in 0..k {
        for j in 0..k {
            let cell = table[i][j];
            if cell == 0 {
                continue;
            }
            concordant += cell * after[i + 1][j + 1];
            discordant += cell * (after[i + 1][0] - after[i + 1][j]);
        }
    }
    let n = trial.len() as i128;
    let pairs = n * (n - 1) / 2;
    let tied = |counts: Vec<i128>| counts.iter().map(|c| c * (c - 1) / 2).sum::<i128>();
    let tx = tied((0..k).map(|i| table[i].iter().sum()).collect());
    let ty = tied((0..k).map(|j| (0..k).map(|i| table[i][j]).sum()).collect());
    if pairs == tx || pairs == ty {
        return None;
    }
    Some((concordant - discordant) as f64 / (((pairs - tx) as f64).sqrt() * ((pairs - ty) as f64).sqrt()))
}

/// Kendall's correlation of the trials with the standard: their tau-b averaged, and its z test.
fn correlation(trials: &[Vec<usize>], standard: &[usize], k: usize) -> Option<Kendall> {
    let taus: Option<Vec<f64>> = trials.iter().map(|trial| tau_b(trial, standard, k)).collect();
    let judges = trials.len() as f64;
    let n = standard.len() as f64;
    let coef = fsum(taus?) / judges;
    let pairs = judges * n * (n - 1.0);
    let se = (2.0 * (2.0 * n + 5.0)).sqrt() / (3.0 * pairs.sqrt());
    // The continuity correction moves the coefficient toward 0 and stops there, so a coefficient
    // within 2/pairs of 0 gives z = 0 rather than one of the other sign. The test is one-sided:
    // the alternative is that the appraisers agree with the standard better than chance.
    let shift = 2.0 / pairs;
    let z = (if coef > 0.0 { (coef - shift).max(0.0) } else { (coef + shift).min(0.0) }) / se;
    Some(Kendall::Correlation { coef, se, z, p: ndtr(-z) })
}

pub fn attribute_agreement(input: &AttributeAgreementInput) -> Result<AttributeAgreementOutput, EngineError> {
    let k = input.categories;
    let appraisers = input.ratings.len();
    if !(2..=MOST_CATEGORIES).contains(&k) {
        return Err(EngineError::new(format!("An attribute agreement analysis needs 2 to {MOST_CATEGORIES} categories.")));
    }
    if appraisers == 0 || input.ratings[0].is_empty() {
        return Err(EngineError::new("An attribute agreement analysis needs at least one appraiser and one sample."));
    }
    let n = input.ratings[0].len();
    let m = input.ratings[0][0].len();
    if n > MOST_SAMPLES {
        return Err(EngineError::new(format!("An attribute agreement analysis takes at most {MOST_SAMPLES} samples.")));
    }
    if m == 0 || appraisers * m > MOST_RATINGS {
        return Err(EngineError::new(format!(
            "Each sample needs at least one rating, and at most {MOST_RATINGS} from all the appraisers together."
        )));
    }
    if appraisers == 1 && m == 1 && input.standard.is_none() {
        return Err(EngineError::new(
            "With one appraiser rating each sample once and no standard, there is nothing to compare: add a second trial, another appraiser or the standard.",
        ));
    }
    if input.ratings.iter().any(|a| a.len() != n || a.iter().any(|s| s.len() != m)) {
        return Err(EngineError::new("Each appraiser must rate every sample the same number of times."));
    }
    if input.ratings.iter().flatten().flatten().any(|&r| r >= k) {
        return Err(EngineError::new("Each rating must be one of the categories."));
    }
    if let Some(standard) = &input.standard
        && (standard.len() != n || standard.iter().any(|&s| s >= k))
    {
        return Err(EngineError::new("Each sample needs one standard rating, one of the categories."));
    }
    if !(input.level > 0.0 && input.level < 1.0) {
        return Err(EngineError::new("The confidence level must be between 0% and 100%."));
    }
    let level = input.level;
    let standard = input.standard.as_deref();
    // Each appraiser's trials, each a rating of every sample.
    let trials_of = |a: usize| -> Vec<Vec<usize>> { (0..m).map(|t| (0..n).map(|s| input.ratings[a][s][t]).collect()).collect() };
    let alike = |row: &[usize]| row.iter().all(|&r| r == row[0]);
    let within = (m >= 2).then(|| {
        (0..appraisers)
            .map(|a| {
                let rows = &input.ratings[a];
                let matched = rows.iter().filter(|row| alike(row)).count();
                let kendall = if input.ordered { concordance(&trials_of(a), k) } else { None };
                agreement(matched, n, level, kappa_rows(&fleiss(rows, k)), kendall)
            })
            .collect()
    });
    let vs_standard = standard.map(|standard| {
        (0..appraisers)
            .map(|a| {
                let rows = &input.ratings[a];
                let matched = rows.iter().zip(standard).filter(|(row, s)| row.iter().all(|r| r == *s)).count();
                let trials = trials_of(a);
                let kendall = if input.ordered { correlation(&trials, standard, k) } else { None };
                let mut entry = agreement(matched, n, level, against_standard(&trials, standard, k), kendall);
                entry.disagreement = Some((k == 2).then(|| {
                    let first: Vec<usize> = (0..n).filter(|&s| standard[s] == 0).collect();
                    let second: Vec<usize> = (0..n).filter(|&s| standard[s] == 1).collect();
                    Disagreement {
                        first_as_second: first.iter().filter(|&&s| rows[s].iter().all(|&r| r == 1)).count(),
                        first_samples: first.len(),
                        second_as_first: second.iter().filter(|&&s| rows[s].iter().all(|&r| r == 0)).count(),
                        second_samples: second.len(),
                        mixed: (m >= 2).then(|| rows.iter().filter(|row| !alike(row)).count()),
                    }
                }));
                entry
            })
            .collect()
    });
    // Every rating of a sample, appraiser by appraiser; and every trial of every appraiser.
    let pooled: Vec<Vec<usize>> = (0..n).map(|s| (0..appraisers).flat_map(|a| input.ratings[a][s].iter().copied()).collect()).collect();
    let every_trial: Vec<Vec<usize>> = (0..appraisers).flat_map(trials_of).collect();
    let between = (appraisers >= 2).then(|| {
        let matched = pooled.iter().filter(|row| alike(row)).count();
        let kendall = if input.ordered { concordance(&every_trial, k) } else { None };
        agreement(matched, n, level, kappa_rows(&fleiss(&pooled, k)), kendall)
    });
    let all_vs_standard = standard.map(|standard| {
        let matched = pooled.iter().zip(standard).filter(|(row, s)| row.iter().all(|r| r == *s)).count();
        let kendall = if input.ordered { correlation(&every_trial, standard, k) } else { None };
        agreement(matched, n, level, against_standard(&every_trial, standard, k), kendall)
    });
    Ok(AttributeAgreementOutput { appraisers, samples: n, trials: m, categories: k, within, vs_standard, between, all_vs_standard })
}
