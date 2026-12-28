//! Stat › ANOVA › MANOVA (P11): 2 to 20 responses on factors, their interactions and covariates,
//! compared all at once, as the general linear model fits each (`fit_regression.rs` with
//! `effects`, factors coded (1, 0, −1)).
//!
//! - The least squares of every response on the one design matrix, in double-double arithmetic
//!   (`statlab_core::multi_fit`); E, the error's sums of squares and cross products on ν = n − rank
//!   degrees of freedom, and each term's H = bᵀV⁻¹b, what E would grow by without its columns
//!   (adjusted, as the general linear model's), on q degrees of freedom.
//! - With p responses, s = min(p, q), m = (|p − q| − 1)/2 and n = (ν − p − 1)/2, and
//!   λ₁ ≥ … ≥ λₛ the eigenvalues of E⁻¹H, taken from G'E⁻¹G or L⁻¹HL⁻ᵀ (H = GGᵀ, E = LLᵀ),
//!   whichever is s × s, by Jacobi's rotations in double-double; an eigenvalue of at most 10⁻¹²
//!   (or 10⁻²⁸ of the largest) is 0:
//!   - Wilks' Λ = Π 1/(1 + λᵢ), with Rao's F = (1 − Λ^(1/t))/Λ^(1/t) · (rt − 2u)/(pq) on pq and
//!     rt − 2u, r = ν − (p − q + 1)/2, u = (pq − 2)/4 and t = √((p²q² − 4)/(p² + q² − 5)), 1 when
//!     p² + q² ≤ 5: exact when s is 1 or 2;
//!   - the Lawley-Hotelling trace U = Σλᵢ, F = 2(sn + 1)U/(s²(2m + s + 1)) on s(2m + s + 1) and
//!     2(sn + 1): exact when s = 1;
//!   - Pillai's trace V = Σλᵢ/(1 + λᵢ), F = (2n + s + 1)/(2m + s + 1) · V/(s − V) on s(2m + s + 1)
//!     and s(2n + s + 1): exact when s = 1;
//!   - Roy's largest root λ₁, with the F of its upper bound, λ₁(ν − d + q)/d on d = max(p, q) and
//!     ν − d + q: exact when s = 1; otherwise its p-value is a lower bound.
//! - Each eigenvector is scaled so that its combination of the responses has a standard deviation
//!   of 1 within the settings (aᵀ(E/ν)a = 1), and turned so that the largest of its coefficients
//!   times their responses' standard deviations is positive; none for an eigenvalue of 0 or one
//!   within 10⁻⁹ of its neighbour, whose direction is not unique.
//! - The error's correlations (each pair of responses' partial correlation, the terms held fixed),
//!   each response's own analysis of variance with S and R², each factor term's fitted means, and
//!   for each pair of a factor's levels Hotelling's T² = dᵀ(E/ν)⁻¹d/h on the pooled error, whose
//!   F = T²(ν − p + 1)/(pν) on p and ν − p + 1 is exact, with Bonferroni's adjustment for the
//!   factor's pairs.
//! - Refused: fewer error degrees of freedom than responses, a response with no spread or fitted
//!   exactly (its error within 4ε of its values), and a response whose errors are a combination of
//!   the others' (1 − R² at most 10⁻¹²).

use serde::{Deserialize, Serialize};
use statlab_core::double_double::{Dd, sum};
use statlab_core::multi_fit::{MultiFit, multi_fit};
use statlab_core::pymath::ldexp;
use statlab_core::symmetric::{Cholesky, cholesky};

use crate::EngineError;
use crate::anova::f_sf;
use crate::fit_regression::{Categorical, Column, FitRegressionInput, Prepared, check};
use crate::principal_components::jacobi;

/// The most responses.
pub const MOST_RESPONSES: usize = 20;
/// The most rows.
pub const MOST_ROWS: usize = 100_000;
/// The most combinations of a term's levels that get a fitted mean each.
const MOST_MEANS: usize = 300;
/// An eigenvalue at most this is 0.
const ZERO: f64 = 1e-12;
/// Eigenvalues within this share of each other are tied.
const TIE: f64 = 1e-9;
/// A response whose errors keep at most this share of their spread beside the ones before it.
const COMBINATION: f64 = 1e-12;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManovaInput {
    /// Each response's values, every row complete.
    pub responses: Vec<Vec<f64>>,
    /// The covariates.
    #[serde(default)]
    pub continuous: Vec<Vec<f64>>,
    /// The factors.
    #[serde(default)]
    pub categorical: Vec<Categorical>,
    /// Each term's predictors: the covariates by their place, then the factors after them.
    pub terms: Vec<Vec<usize>>,
}

/// One of the four tests of a term.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultivariateTest {
    pub value: Option<f64>,
    pub f: Option<f64>,
    pub df1: f64,
    pub df2: f64,
    pub p: Option<f64>,
    /// Whether F follows its distribution exactly rather than nearly.
    pub exact: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermTests {
    pub term: usize,
    /// 0 when the term cannot be estimated; nothing else is given then.
    pub df: usize,
    #[serde(skip_serializing_if = "Option::is_none", flatten)]
    pub tests: Option<Tests>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tests {
    /// The hypothesis's sums of squares and cross products over the responses.
    pub h: Vec<Vec<Option<f64>>>,
    pub s: usize,
    pub m: f64,
    pub n: f64,
    pub wilks: MultivariateTest,
    pub hotelling: MultivariateTest,
    pub pillai: MultivariateTest,
    pub roy: MultivariateTest,
    pub eigenvalues: Vec<f64>,
    pub proportion: Vec<Option<f64>>,
    pub vectors: Vec<Option<Vec<Option<f64>>>>,
    /// Each eigenvector's coefficients times their responses' standard deviations.
    pub standardized: Vec<Option<Vec<f64>>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseLine {
    pub ss: Option<f64>,
    pub ms: Option<f64>,
    pub f: Option<f64>,
    pub p: Option<f64>,
}

/// A response's own analysis of variance.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResponseAnova {
    pub terms: Vec<ResponseLine>,
    pub error_ss: Option<f64>,
    pub error_ms: Option<f64>,
    pub total: Option<f64>,
    pub s: Option<f64>,
    pub r_squared: f64,
    pub r_squared_adj: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelMeans {
    pub levels: Vec<usize>,
    /// The rows at these levels.
    pub n: usize,
    pub means: Vec<Option<f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermMeans {
    pub term: usize,
    pub means: Vec<LevelMeans>,
}

/// Two levels' means compared over every response at once.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPair {
    pub i: usize,
    pub j: usize,
    pub t2: Option<f64>,
    pub f: Option<f64>,
    pub p: Option<f64>,
    pub adjusted: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelComparison {
    pub term: usize,
    pub factor: usize,
    pub df1: usize,
    pub df2: usize,
    pub pairs: Vec<LevelPair>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManovaOutput {
    pub n: usize,
    pub rank: usize,
    pub df_error: usize,
    /// E, the error's sums of squares and cross products over the responses.
    pub error: Vec<Vec<Option<f64>>>,
    /// Each response's standard deviation within the settings.
    pub sds: Vec<Option<f64>>,
    /// The error's correlations: each pair of responses' partial correlation.
    pub partial: Vec<Vec<f64>>,
    pub terms: Vec<TermTests>,
    pub responses: Vec<ResponseAnova>,
    /// Each factor term's fitted means, and each factor's comparisons: none when a column of the
    /// design is aliased, since the means are then not estimable.
    pub means: Option<Vec<TermMeans>>,
    pub comparisons: Option<Vec<LevelComparison>>,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

fn test(value: f64, f: f64, df1: f64, df2: f64, exact: bool) -> MultivariateTest {
    MultivariateTest { value: finite(value), f: finite(f), df1, df2, p: finite(f_sf(f, df1, df2)), exact }
}

/// What the terms are tested against: the error's degrees of freedom, its Cholesky factor in the
/// responses' scaled units, and each response's scale and scaled standard deviation.
struct Error<'a> {
    df: usize,
    factor: &'a Cholesky,
    shifts: &'a [i32],
    /// √Eⱼⱼ in scaled units.
    roots: &'a [Dd],
}

/// The tests of a hypothesis H = GGᵀ (a row of G for each response) on its columns' degrees of
/// freedom.
#[allow(clippy::many_single_char_names, reason = "the method's own letters")]
fn term_tests(g: &[Vec<Dd>], error: &Error) -> Tests {
    let p = g.len();
    let q = g[0].len();
    let v = error.df as f64;
    let s = p.min(q);
    // Y = L⁻¹G, a column of Y for each of G's.
    let y: Vec<Vec<Dd>> = (0..q).map(|c| error.factor.forward(&g.iter().map(|row| row[c]).collect::<Vec<_>>())).collect();
    let small: Vec<Vec<Dd>> = if q <= p {
        (0..q).map(|a| (0..q).map(|b| sum(y[a].iter().zip(&y[b]).map(|(x, z)| *x * *z))).collect()).collect()
    } else {
        (0..p).map(|a| (0..p).map(|b| sum(y.iter().map(|col| col[a] * col[b]))).collect()).collect()
    };
    let (values, vectors) = jacobi(&small);
    let mut order: Vec<usize> = (0..s).collect();
    order.sort_by(|&a, &b| values[b].hi.total_cmp(&values[a].hi).then(a.cmp(&b)));
    let top = values[order[0]].to_f64();
    let cut = ZERO.max(1e-28 * top);
    let lambda: Vec<Dd> = order.iter().map(|&k| if values[k].to_f64() <= cut { Dd::ZERO } else { values[k] }).collect();
    let eigenvalues: Vec<f64> = lambda.iter().map(|l| l.to_f64()).collect();

    let (pf, qf, sf) = (p as f64, q as f64, s as f64);
    let m = ((pf - qf).abs() - 1.0) / 2.0;
    let n = (v - pf - 1.0) / 2.0;
    // Wilks' lambda and Rao's F, through ln Λ so that a small lambda keeps its digits.
    let ln_wilks = -eigenvalues.iter().map(|l| l.ln_1p()).sum::<f64>();
    let over = pf * pf + qf * qf - 5.0;
    let t = if over > 0.0 { ((pf * pf * qf * qf - 4.0) / over).sqrt() } else { 1.0 };
    let r = v - (pf - qf + 1.0) / 2.0;
    let u = (pf * qf - 2.0) / 4.0;
    let (d1, d2) = (pf * qf, r * t - 2.0 * u);
    let wilks = test(ln_wilks.exp(), (-ln_wilks / t).exp_m1() * d2 / d1, d1, d2, s <= 2);
    let trace = sum(lambda.iter().copied()).to_f64();
    let (d1, d2) = (sf * (2.0 * m + sf + 1.0), 2.0 * (sf * n + 1.0));
    let hotelling = test(trace, trace * d2 / (sf * d1), d1, d2, s == 1);
    // V = Σλ/(1 + λ), and s − V = Σ1/(1 + λ), each without cancelling.
    let pillai_value = sum(lambda.iter().map(|&l| l / (Dd::ONE + l))).to_f64();
    let rest = sum(lambda.iter().map(|&l| Dd::ONE / (Dd::ONE + l))).to_f64();
    let d2 = sf * (2.0 * n + sf + 1.0);
    let pillai = test(pillai_value, pillai_value / rest * (2.0 * n + sf + 1.0) / (2.0 * m + sf + 1.0), d1, d2, s == 1);
    let d = pf.max(qf);
    let roy = test(eigenvalues[0], eigenvalues[0] * (v - d + qf) / d, d, v - d + qf, s == 1);

    let root_v = Dd::new(v).sqrt();
    let mut coefficients = Vec::with_capacity(s);
    let mut standardized = Vec::with_capacity(s);
    for k in 0..s {
        let near = |a: Dd, b: Dd| (a - b).abs().to_f64() <= TIE * a.to_f64().max(b.to_f64());
        let tied = lambda[k] == Dd::ZERO || (0..s).any(|j| j != k && near(lambda[k], lambda[j]));
        if tied {
            coefficients.push(None);
            standardized.push(None);
            continue;
        }
        // The unit eigenvector w of L⁻¹HL⁻ᵀ, and a = √ν·L⁻ᵀw.
        let small: Vec<Dd> = vectors.iter().map(|row| row[order[k]]).collect();
        let w: Vec<Dd> = if q <= p {
            let root = lambda[k].sqrt();
            (0..p).map(|i| sum((0..q).map(|c| y[c][i] * small[c])) / root).collect()
        } else {
            small
        };
        let a: Vec<Dd> = error.factor.backward(&w).iter().map(|x| *x * root_v).collect();
        let std: Vec<f64> = a.iter().zip(error.roots).map(|(x, root)| (*x * *root / root_v).to_f64()).collect();
        let sign = if crate::principal_components::must_turn(&std) { -1.0 } else { 1.0 };
        coefficients.push(Some(a.iter().zip(error.shifts).map(|(x, &shift)| finite(sign * ldexp(x.to_f64(), shift))).collect()));
        standardized.push(Some(std.iter().map(|x| sign * x).collect()));
    }
    Tests {
        h: squares(
            &(0..p).map(|a| (0..p).map(|b| sum(g[a].iter().zip(&g[b]).map(|(x, z)| *x * *z))).collect()).collect::<Vec<_>>(),
            error.shifts,
        ),
        s,
        m,
        n,
        wilks,
        hotelling,
        pillai,
        roy,
        proportion: eigenvalues.iter().map(|l| (trace > 0.0).then(|| l / trace)).collect(),
        eigenvalues,
        vectors: coefficients,
        standardized,
    }
}

/// A hypothesis's factor with a response it does not move at all, but for the rounding of
/// double-double arithmetic, given exactly 0: the responses' scaled values are near 1, and two
/// doubles that differ do so by 10⁻¹⁶ of themselves.
fn settled(mut g: Vec<Vec<Dd>>, n: usize) -> Vec<Vec<Dd>> {
    for row in &mut g {
        if sum(row.iter().map(|x| x.square())).to_f64() <= 1e-36 * n as f64 {
            row.fill(Dd::ZERO);
        }
    }
    g
}

/// A matrix over the responses, back in their own units.
fn squares(matrix: &[Vec<Dd>], shifts: &[i32]) -> Vec<Vec<Option<f64>>> {
    matrix
        .iter()
        .zip(shifts)
        .map(|(row, &a)| row.iter().zip(shifts).map(|(v, &b)| finite(ldexp(ldexp(v.to_f64(), -a), -b))).collect())
        .collect()
}

pub fn manova(input: &ManovaInput) -> Result<ManovaOutput, EngineError> {
    let p = input.responses.len();
    if !(2..=MOST_RESPONSES).contains(&p) {
        return Err(EngineError::new(format!("MANOVA takes 2 to {MOST_RESPONSES} responses.")));
    }
    let n = input.responses[0].len();
    if input.responses.iter().any(|y| y.len() != n) {
        return Err(EngineError::new("The response and the predictors must have the same number of values."));
    }
    if n > MOST_ROWS {
        return Err(EngineError::new(format!("MANOVA takes at most {MOST_ROWS} rows.")));
    }
    if input.responses.iter().flatten().any(|v| !v.is_finite()) {
        return Err(EngineError::new("The values must be numbers."));
    }
    // The general linear model of the first response, whose design every response shares.
    let one = FitRegressionInput {
        y: input.responses[0].clone(),
        continuous: input.continuous.clone(),
        categorical: input.categorical.clone(),
        terms: input.terms.clone(),
        weights: None,
        rows: Vec::new(),
        selection: None,
        predict: None,
        level: 0.95,
        effects: true,
        means: false,
        comparisons: false,
    };
    check(&one)?;
    for (j, y) in input.responses.iter().enumerate() {
        if y.iter().all(|v| *v == y[0]) {
            return Err(EngineError::new(format!("Every response needs some spread: response {} has the same value in every row.", j + 1)));
        }
    }
    let prepared = Prepared::new(&one);
    let every: Vec<usize> = (0..input.terms.len()).collect();
    let (columns, values) = prepared.design(&every)?;
    let fit = multi_fit(&values, &input.responses);
    if fit.rank <= 1 {
        return Err(EngineError::new("None of the terms can be estimated from these data."));
    }
    if n < fit.rank + p {
        return Err(EngineError::new(format!(
            "MANOVA needs at least as many error degrees of freedom as responses: {} rows for {p} responses and a model with {} coefficients.",
            fit.rank + p,
            fit.rank
        )));
    }
    let df = n - fit.rank;
    let e = fit.error();
    for (j, y) in input.responses.iter().enumerate() {
        let largest = ldexp(y.iter().fold(0.0f64, |m, v| m.max(v.abs())), fit.response_shift[j]);
        if e[j][j].to_f64() <= n as f64 * (4.0 * f64::EPSILON * largest).powi(2) {
            return Err(EngineError::new(format!(
                "Response {} is fitted exactly by the model, so there is no error left to test the terms against.",
                j + 1
            )));
        }
    }
    let factor = cholesky(&e, COMBINATION).map_err(|j| {
        EngineError::new(format!(
            "Response {} is a combination of the responses before it once the model is fitted, so it adds nothing to them: leave it out.",
            j + 1
        ))
    })?;
    let roots: Vec<Dd> = (0..p).map(|j| e[j][j].sqrt()).collect();
    let error = Error { df, factor: &factor, shifts: &fit.response_shift, roots: &roots };
    let own = |t: usize| -> Vec<usize> { (0..columns.len()).filter(|&j| columns[j].term == Some(t) && !fit.aliased[j]).collect() };
    let hypotheses: Vec<Option<Vec<Vec<Dd>>>> = every
        .iter()
        .map(|&t| Some(own(t)).filter(|own| !own.is_empty()).and_then(|own| fit.hypothesis(&own)).map(|g| settled(g, n)))
        .collect();
    let terms: Vec<TermTests> = hypotheses
        .iter()
        .enumerate()
        .map(|(t, g)| TermTests { term: t, df: g.as_ref().map_or(0, |g| g[0].len()), tests: g.as_ref().map(|g| term_tests(g, &error)) })
        .collect();

    let v = Dd::new(df as f64);
    let responses = (0..p)
        .map(|j| {
            let back = |x: Dd| finite(ldexp(x.to_f64(), -2 * fit.response_shift[j]));
            let mse = e[j][j] / v;
            let lines = hypotheses
                .iter()
                .map(|g| {
                    let Some(g) = g else { return ResponseLine { ss: None, ms: None, f: None, p: None } };
                    let q = g[j].len() as f64;
                    let ss = sum(g[j].iter().map(|x| x.square()));
                    let ms = ss / Dd::new(q);
                    let f = (ms / mse).to_f64();
                    ResponseLine { ss: back(ss), ms: back(ms), f: finite(f), p: finite(f_sf(f, q, df as f64)) }
                })
                .collect();
            ResponseAnova {
                terms: lines,
                error_ss: back(e[j][j]),
                error_ms: back(mse),
                total: back(fit.total[j]),
                s: finite(ldexp(mse.sqrt().to_f64(), -fit.response_shift[j])),
                r_squared: (Dd::ONE - e[j][j] / fit.total[j]).to_f64().max(0.0),
                r_squared_adj: (Dd::ONE - mse / (fit.total[j] / Dd::new((n - 1) as f64))).to_f64(),
            }
        })
        .collect();
    let (means, comparisons) = match means_and_comparisons(input, &prepared, &columns, &fit, &factor, df) {
        Some((means, comparisons)) => (Some(means), Some(comparisons)),
        None => (None, None),
    };
    Ok(ManovaOutput {
        n,
        rank: fit.rank,
        df_error: df,
        error: squares(&e, &fit.response_shift),
        sds: (0..p).map(|j| finite(ldexp((e[j][j] / v).sqrt().to_f64(), -fit.response_shift[j]))).collect(),
        partial: (0..p).map(|a| (0..p).map(|b| if a == b { 1.0 } else { (e[a][b] / (roots[a] * roots[b])).to_f64() }).collect()).collect(),
        terms,
        responses,
        means,
        comparisons,
    })
}

/// The fitted means of each term of factors alone (the other factors' levels weighed alike, each
/// covariate at its mean), and each factor's pairs of levels compared by Hotelling's T².
fn means_and_comparisons(
    input: &ManovaInput,
    prepared: &Prepared,
    columns: &[Column],
    fit: &MultiFit,
    factor: &Cholesky,
    df: usize,
) -> Option<(Vec<TermMeans>, Vec<LevelComparison>)> {
    if fit.aliased.iter().any(|&a| a) {
        return None;
    }
    let p = input.responses.len();
    let c = input.continuous.len();
    let n = input.responses[0].len();
    let centers: Vec<Dd> = prepared.x.iter().map(|col| sum(col.iter().map(|&v| Dd::new(v))) / Dd::new(n as f64)).collect();
    let mut means = Vec::new();
    let mut comparisons = Vec::new();
    for (t, term) in input.terms.iter().enumerate() {
        if term.iter().any(|&f| f < c) {
            continue;
        }
        let factors: Vec<usize> = term.iter().map(|&f| f - c).collect();
        let counts: Vec<usize> = factors.iter().map(|&g| input.categorical[g].levels.len()).collect();
        let combos: usize = counts.iter().product();
        if combos > MOST_MEANS {
            continue;
        }
        let mut entries = Vec::with_capacity(combos);
        let mut rows = Vec::with_capacity(combos);
        for combo in 0..combos {
            let mut levels = vec![0; factors.len()];
            let mut rest = combo;
            for (place, &count) in counts.iter().enumerate().rev() {
                levels[place] = rest % count;
                rest /= count;
            }
            let row = prepared.mean_row(columns, &factors, &levels, &centers);
            let fitted = fit.predict(&row);
            entries.push(LevelMeans {
                n: (0..n).filter(|&i| factors.iter().zip(&levels).all(|(&g, &level)| input.categorical[g].codes[i] == level)).count(),
                levels,
                means: fitted.iter().zip(&fit.response_shift).map(|(v, &shift)| finite(ldexp(v.to_f64(), -shift))).collect(),
            });
            rows.push(row);
        }
        means.push(TermMeans { term: t, means: entries });
        if factors.len() != 1 {
            continue;
        }
        let k = rows.len();
        let many = (k * (k - 1) / 2) as f64;
        let df2 = df + 1 - p;
        let mut pairs = Vec::new();
        for i in 0..k {
            for j in i + 1..k {
                let contrast: Vec<Dd> = rows[j].iter().zip(&rows[i]).map(|(&a, &b)| a - b).collect();
                let h = fit.unscaled_variance(&contrast);
                let differences: Vec<Dd> =
                    fit.predict(&contrast).into_iter().map(|d| if d.to_f64().abs() <= 1e-18 { Dd::ZERO } else { d }).collect();
                let z = factor.forward(&differences);
                let t2 = sum(z.iter().map(|x| x.square())) * Dd::new(df as f64) / h;
                let f = (t2 * Dd::new(df2 as f64) / Dd::new((p * df) as f64)).to_f64();
                let tail = finite(f_sf(f, p as f64, df2 as f64));
                pairs.push(LevelPair { i, j, t2: finite(t2.to_f64()), f: finite(f), p: tail, adjusted: tail.map(|p| (many * p).min(1.0)) });
            }
        }
        comparisons.push(LevelComparison { term: t, factor: factors[0], df1: p, df2, pairs });
    }
    Some((means, comparisons))
}
