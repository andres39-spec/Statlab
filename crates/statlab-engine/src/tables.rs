//! Stat › Tables › Tally individual variables, Cross tabulation and chi-square, and Chi-square
//! goodness-of-fit test, by the methods common quality software's help describes:
//!
//! - Tally: each level's count and cumulative count, and the percents 100·c/N and 100·Σc/N, where
//!   N counts the rows with a value.
//! - Cross tabulation: the count of each row level by each column level, each row weighted by its
//!   frequency if one is given, levels whose total is 0 left out; each cell's expected count
//!   E = R·C/N, its contribution to chi-square (O − E)²/E, its standardized residual (O − E)/√E
//!   and its adjusted residual (O − E)/√(E(1 − R/N)(1 − C/N)); Pearson's chi-square Σ(O − E)²/E
//!   and the likelihood-ratio chi-square 2·Σ O·ln(O/E), cells with O = 0 adding nothing, each on
//!   (r − 1)(c − 1) degrees of freedom with the chi-square distribution's upper tail as its
//!   p-value; and for a 2 × 2 table Fisher's exact test, two-sided, as 2 Proportions takes it.
//! - Chi-square goodness-of-fit test: each category's observed count, given or counted from a
//!   column of categories; the test proportions (equal, given, or historical counts) divided by
//!   their total, so the expected counts N·p add up to N; the contributions (O − E)²/E; and the
//!   chi-square test on k − 1 degrees of freedom.
//!
//! The counts are whole numbers to 2⁵³, so each cell's O·N − R·C is worked out exactly in 128-bit
//! integers: near the expected counts O − E is a small difference of large numbers, and taken from
//! the rounded E it would lose its digits (SciPy's likelihood-ratio statistic of four cells near
//! 10¹² comes out below 0). The Show-code Python (statlab-report's `scripts/tables.rs`) computes
//! the same with Python's integers, and scripts/references/tablesTests.py holds both to exact
//! fractions and the published examples.

use serde::{Deserialize, Serialize};
use statlab_core::sum::fsum;

use crate::EngineError;
use crate::basic_tests::{chi2_ge, fisher};
use crate::factor_plots::Factor;
use crate::means_tests::Alternative;

/// The most levels a variable of a cross tabulation may have.
pub const MOST_LEVELS: usize = 1000;
/// The most cells a cross tabulation may have.
pub const MOST_CELLS: usize = 100_000;
/// The largest total count, so that every count is a whole number a double holds exactly.
const MOST_TOTAL: u128 = 1 << 53;

fn check_factor(factor: &Factor) -> Result<(), EngineError> {
    if factor.of.iter().flatten().any(|&level| level >= factor.levels) {
        return Err(EngineError::new("A row names a level the variable does not have."));
    }
    Ok(())
}

/// A frequency or count as a whole number, or an error.
fn whole(value: f64, what: &str) -> Result<u128, EngineError> {
    if !(0.0..=1e15).contains(&value) || value.fract() != 0.0 {
        return Err(EngineError::new(format!("The {what} must be whole numbers from 0 to 1,000,000,000,000,000.")));
    }
    Ok(value as u128)
}

fn check_total(total: u128) -> Result<f64, EngineError> {
    if total > MOST_TOTAL {
        return Err(EngineError::new("The counts add up to more than 9,007,199,254,740,992."));
    }
    Ok(total as f64)
}

// ---- Tally --------------------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TallyInput {
    pub columns: Vec<Factor>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TallyColumn {
    #[serde(rename = "N")]
    pub n: usize,
    pub missing: usize,
    pub counts: Vec<usize>,
    pub cumulative: Vec<usize>,
    pub percents: Vec<f64>,
    pub cumulative_percents: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TallyOutput {
    pub columns: Vec<TallyColumn>,
}

/// 100·c/N, rounded once: 100·c is exact.
fn percent(count: usize, n: usize) -> f64 {
    if n == 0 { f64::NAN } else { 100.0 * count as f64 / n as f64 }
}

/// The counts and percents of each level of each column.
pub fn tally(input: &TallyInput) -> Result<TallyOutput, EngineError> {
    if input.columns.is_empty() {
        return Err(EngineError::new("Choose at least one column to tally."));
    }
    let mut columns = Vec::new();
    for column in &input.columns {
        check_factor(column)?;
        let mut counts = vec![0usize; column.levels];
        for &level in column.of.iter().flatten() {
            counts[level] += 1;
        }
        let n: usize = counts.iter().sum();
        let cumulative: Vec<usize> = counts.iter().scan(0, |total, &count| Some(*total + count).inspect(|&sum| *total = sum)).collect();
        columns.push(TallyColumn {
            n,
            missing: column.of.iter().filter(|level| level.is_none()).count(),
            percents: counts.iter().map(|&count| percent(count, n)).collect(),
            cumulative_percents: cumulative.iter().map(|&count| percent(count, n)).collect(),
            counts,
            cumulative,
        });
    }
    Ok(TallyOutput { columns })
}

// ---- Cross tabulation ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrossInput {
    pub rows: Factor,
    pub columns: Factor,
    /// How many times each row was seen; none for once each.
    #[serde(default)]
    pub frequencies: Option<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChiSquare {
    pub statistic: f64,
    pub df: usize,
    pub p: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossOutput {
    #[serde(rename = "N")]
    pub n: f64,
    pub missing: usize,
    /// The levels kept, those whose total is above 0, by their index.
    pub rows: Vec<usize>,
    pub columns: Vec<usize>,
    pub counts: Vec<Vec<f64>>,
    pub row_totals: Vec<f64>,
    pub column_totals: Vec<f64>,
    pub expected: Vec<Vec<f64>>,
    pub contributions: Vec<Vec<f64>>,
    pub standardized: Vec<Vec<f64>>,
    /// Null where the row or column holds every count.
    pub adjusted: Vec<Vec<f64>>,
    /// With at least 2 rows and 2 columns.
    pub pearson: Option<ChiSquare>,
    pub likelihood: Option<ChiSquare>,
    /// For a 2 × 2 table.
    pub fisher: Option<f64>,
    /// How many cells expect fewer than 5, and the least expected count.
    pub small: usize,
    pub least: f64,
}

/// φ(u) = (1 + u)·ln(1 + u) − u for u ≥ −1: by its series Σ (−1)ᵏ uᵏ/(k(k − 1)) from k = 2 where
/// |u| < 1/2, whose terms would otherwise cancel, and directly elsewhere.
pub fn excess(u: f64) -> f64 {
    if u.abs() >= 0.5 {
        return if u == -1.0 { 1.0 } else { (1.0 + u) * u.ln_1p() - u };
    }
    let (mut sum, mut power) = (0.0, -u);
    for k in 2..200 {
        power *= -u;
        let term = power / (k * (k - 1)) as f64;
        let next = sum + term;
        if next == sum {
            break;
        }
        sum = next;
    }
    sum
}

/// The cross tabulation of two variables with the chi-square tests of their association.
pub fn cross_tabulation(input: &CrossInput) -> Result<CrossOutput, EngineError> {
    let (row_factor, column_factor) = (&input.rows, &input.columns);
    for factor in [row_factor, column_factor] {
        check_factor(factor)?;
        if factor.levels > MOST_LEVELS {
            return Err(EngineError::new(format!("A variable may have at most {MOST_LEVELS} levels.")));
        }
    }
    if row_factor.levels.saturating_mul(column_factor.levels) > MOST_CELLS {
        return Err(EngineError::new(format!("The table may have at most {MOST_CELLS} cells.")));
    }
    let length = row_factor.of.len().max(column_factor.of.len()).max(input.frequencies.as_ref().map_or(0, Vec::len));
    let mut table = vec![vec![0u128; column_factor.levels]; row_factor.levels];
    let mut missing = 0;
    for i in 0..length {
        let r = row_factor.of.get(i).copied().flatten();
        let c = column_factor.of.get(i).copied().flatten();
        let f = match &input.frequencies {
            Some(frequencies) => frequencies.get(i).copied().flatten().filter(|f| !f.is_nan()),
            None => Some(1.0),
        };
        let given = usize::from(r.is_some()) + usize::from(c.is_some()) + usize::from(input.frequencies.is_some() && f.is_some());
        let (Some(r), Some(c), Some(f)) = (r, c, f) else {
            missing += usize::from(given > 0);
            continue;
        };
        table[r][c] += whole(f, "frequencies")?;
    }
    let kept_rows: Vec<usize> = (0..row_factor.levels).filter(|&i| table[i].iter().any(|&count| count > 0)).collect();
    let kept_columns: Vec<usize> = (0..column_factor.levels).filter(|&j| table.iter().any(|row| row[j] > 0)).collect();
    if kept_rows.is_empty() {
        return Err(EngineError::new("The table has no counts."));
    }
    let counts: Vec<Vec<u128>> = kept_rows.iter().map(|&i| kept_columns.iter().map(|&j| table[i][j]).collect()).collect();
    let row_totals: Vec<u128> = counts.iter().map(|row| row.iter().sum()).collect();
    let column_totals: Vec<u128> = (0..kept_columns.len()).map(|j| counts.iter().map(|row| row[j]).sum()).collect();
    let total: u128 = row_totals.iter().sum();
    let n = check_total(total)?;
    let (r_count, c_count) = (kept_rows.len(), kept_columns.len());
    let grid = |cell: &dyn Fn(usize, usize) -> f64| -> Vec<Vec<f64>> {
        (0..r_count).map(|i| (0..c_count).map(|j| cell(i, j)).collect()).collect()
    };
    // O·N − R·C, exact, and so O − E = (O·N − R·C)/N rounded once.
    let difference = |i: usize, j: usize| (counts[i][j] * total) as i128 - (row_totals[i] * column_totals[j]) as i128;
    let expected_of = |i: usize, j: usize| (row_totals[i] * column_totals[j]) as f64 / n;
    let deviation = |i: usize, j: usize| difference(i, j) as f64 / n;
    let expected = grid(&expected_of);
    let contributions = grid(&|i, j| {
        let d = deviation(i, j);
        d * d / expected_of(i, j)
    });
    let standardized = grid(&|i, j| deviation(i, j) / expected_of(i, j).sqrt());
    let adjusted = grid(&|i, j| {
        let (r, c) = (row_totals[i], column_totals[j]);
        if r == total || c == total {
            return f64::NAN;
        }
        let variance = expected_of(i, j) * ((total - r) as f64 / n) * ((total - c) as f64 / n);
        deviation(i, j) / variance.sqrt()
    });
    let df = (r_count - 1) * (c_count - 1);
    let (pearson, likelihood) = if df > 0 {
        let x2 = fsum(contributions.iter().flatten().copied());
        // Σ O·ln(O/E) is Σ [O·ln(O/E) − (O − E)], since the O − E add up to 0, and each of those
        // terms is E·φ(u) ≥ 0 with u = O/E − 1 = (O·N − R·C)/(R·C), exact: so no digits cancel
        // where the counts are near their expected ones, as they would in the plain sum.
        let terms = (0..r_count).flat_map(|i| (0..c_count).map(move |j| (i, j))).map(|(i, j)| {
            let rc = (row_totals[i] * column_totals[j]) as f64;
            expected_of(i, j) * excess(difference(i, j) as f64 / rc)
        });
        let g2 = 2.0 * fsum(terms);
        let dof = df as f64;
        (Some(ChiSquare { statistic: x2, df, p: chi2_ge(x2, dof) }), Some(ChiSquare { statistic: g2, df, p: chi2_ge(g2, dof) }))
    } else {
        (None, None)
    };
    let fisher = (r_count == 2 && c_count == 2).then(|| {
        let f = |v: u128| v as f64;
        fisher(f(counts[0][0]), f(row_totals[0]), f(counts[1][0]), f(row_totals[1]), Alternative::NotEqual)
    });
    let small = expected.iter().flatten().filter(|&&e| e < 5.0).count();
    let least = expected.iter().flatten().copied().fold(f64::INFINITY, f64::min);
    Ok(CrossOutput {
        n,
        missing,
        rows: kept_rows,
        columns: kept_columns,
        counts: counts.iter().map(|row| row.iter().map(|&v| v as f64).collect()).collect(),
        row_totals: row_totals.iter().map(|&v| v as f64).collect(),
        column_totals: column_totals.iter().map(|&v| v as f64).collect(),
        expected,
        contributions,
        standardized,
        adjusted,
        pearson,
        likelihood,
        fisher,
        small,
        least,
    })
}

// ---- Chi-square goodness of fit -----------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FitTest {
    /// Every category equally likely.
    Equal,
    /// Proportions that add up to 1.
    Specific,
    /// Historical counts, in proportion.
    Historical,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FitInput {
    /// The observed count of each category, one a row; or
    #[serde(default)]
    pub counts: Option<Vec<Option<f64>>>,
    /// each row's category, counted.
    #[serde(default)]
    pub categories: Option<Factor>,
    pub test: FitTest,
    /// One for each category: row by row beside the counts, or in the categories' order.
    #[serde(default)]
    pub proportions: Option<Vec<Option<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FitCategory {
    /// The row of its count, or its level.
    pub category: usize,
    pub observed: f64,
    pub proportion: f64,
    pub expected: f64,
    pub contribution: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FitOutput {
    #[serde(rename = "N")]
    pub n: f64,
    pub missing: usize,
    pub categories: Vec<FitCategory>,
    pub statistic: f64,
    pub df: usize,
    pub p: f64,
    pub small: usize,
}

/// a·b as the sum of two doubles, exactly.
fn product(a: f64, b: f64) -> (f64, f64) {
    let high = a * b;
    (high, a.mul_add(b, -high))
}

/// The chi-square goodness-of-fit test of the categories' counts against the test proportions.
pub fn chi_square_fit(input: &FitInput) -> Result<FitOutput, EngineError> {
    let (observed, used, missing): (Vec<u128>, Vec<usize>, usize) = match (&input.counts, &input.categories) {
        (Some(counts), None) => {
            let (mut observed, mut used, mut missing) = (Vec::new(), Vec::new(), 0);
            for (i, count) in counts.iter().enumerate() {
                match count.filter(|v| !v.is_nan()) {
                    Some(count) => {
                        observed.push(whole(count, "counts")?);
                        used.push(i);
                    }
                    None => missing += 1,
                }
            }
            (observed, used, missing)
        }
        (None, Some(categories)) => {
            check_factor(categories)?;
            let mut observed = vec![0u128; categories.levels];
            for &level in categories.of.iter().flatten() {
                observed[level] += 1;
            }
            (observed, (0..categories.levels).collect(), categories.of.iter().filter(|level| level.is_none()).count())
        }
        _ => return Err(EngineError::new("Give either the counts or a column of categories.")),
    };
    if observed.is_empty() {
        return Err(EngineError::new("The test needs at least one category."));
    }
    let n = check_total(observed.iter().sum())?;
    if n == 0.0 {
        return Err(EngineError::new("Every count is 0, so there is nothing to test."));
    }
    let k = observed.len();
    let weights: Vec<f64> = match input.test {
        FitTest::Equal => vec![1.0; k],
        test => {
            let given = input.proportions.as_ref().ok_or_else(|| EngineError::new("Give the test proportions."))?;
            let weights: Vec<f64> = if input.counts.is_some() {
                used.iter()
                    .map(|&i| given.get(i).copied().flatten().filter(|v| !v.is_nan()))
                    .collect::<Option<Vec<f64>>>()
                    .ok_or_else(|| EngineError::new("Each count needs its test proportion."))?
            } else {
                let present: Vec<f64> = given.iter().flatten().copied().filter(|v| !v.is_nan()).collect();
                if present.len() != k {
                    return Err(EngineError::new(format!("Give one test proportion for each of the {k} categories.")));
                }
                present
            };
            if weights.iter().any(|&w| !(w > 0.0 && w.is_finite())) {
                return Err(EngineError::new(if test == FitTest::Historical {
                    "The historical counts must be above 0."
                } else {
                    "The test proportions must be above 0."
                }));
            }
            if test == FitTest::Specific && (fsum(weights.iter().copied()) - 1.0).abs() > 1e-3 {
                return Err(EngineError::new("The test proportions must add up to 1."));
            }
            weights
        }
    };
    // W = Σw, and the part of the exact sum its rounding leaves out.
    let total = fsum(weights.iter().copied());
    let total_low = fsum(weights.iter().copied().chain([-total]));
    let mut categories = Vec::new();
    for ((&count, &category), &weight) in observed.iter().zip(&used).zip(&weights) {
        let proportion = weight / total;
        let expected = n * weight / total;
        let o = count as f64;
        // O − E = (O·W − N·w)/W, the products exact as two doubles each and W with its low part,
        // so that a count near its expected one keeps the digits of their difference.
        let (ow, ow_low) = product(o, total);
        let (nw, nw_low) = product(n, weight);
        let deviation = ((ow - nw) + (ow_low - nw_low) + o * total_low) / total;
        let contribution = deviation * deviation / expected;
        categories.push(FitCategory { category, observed: o, proportion, expected, contribution });
    }
    let statistic = fsum(categories.iter().map(|category| category.contribution));
    let df = k - 1;
    let p = if df > 0 { chi2_ge(statistic, df as f64) } else { f64::NAN };
    let small = categories.iter().filter(|category| category.expected < 5.0).count();
    Ok(FitOutput { n, missing, categories, statistic, df, p, small })
}
