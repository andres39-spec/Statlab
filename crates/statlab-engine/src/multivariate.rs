//! The multivariate control charts (P8c): Hotelling's T², the generalized variance |S| and the MEWMA.
//!
//! - T²: individual observations against the baseline's mean vector x̄ and covariance S (the first m
//!   points, every point by default), T² = (x − x̄)′S⁻¹(x − x̄), a point of the baseline against
//!   ((m − 1)²/m)·B(1 − α; p/2, (m − p − 1)/2) and a later one against
//!   p(m + 1)(m − 1)/(m(m − p))·F(1 − α; p, m − p); subgroups of n against the grand mean and the
//!   average of the subgroups' covariance matrices, T² = n(x̄ⱼ − x̄̄)′S̄⁻¹(x̄ⱼ − x̄̄), against
//!   p(m ∓ 1)(n − 1)/(mn − m − p + 1)·F(1 − α; p, mn − m − p + 1); a given mean and covariance
//!   against χ²(1 − α; p), or, estimated from m observations, the Phase II limit for m. The center
//!   line is the median of the same distribution.
//! - Generalized variance: each subgroup's |S| against b₁|Σ| ± K√b₂|Σ|, |Σ| the baseline's average
//!   |S| over b₁, or given.
//! - MEWMA: Zᵢ = λ(xᵢ − μ) + (1 − λ)Zᵢ₋₁, T²ᵢ = Zᵢ′Σ_Zᵢ⁻¹Zᵢ with the exact covariance
//!   Σ_Zᵢ = λ/(2 − λ)·[1 − (1 − λ)²ⁱ]·Σ/n, against h, given or found for an in-control average run
//!   length by Runger and Prabhu's (1996) Markov chain on ‖Z‖², by Nyström's method.
//!
//! Each covariance is factored as D^½RD^½, R the correlations, by Cholesky's method, so variables of
//! any scale keep their digits. Reference values: scripts/references/multivariateCharts.py, into
//! src/analyses/references/multivariate-charts.json.

use serde::{Deserialize, Serialize};
use statlab_core::incomplete::{beta_inc_inv, gamma_inc_inv};
use statlab_core::pymath::lgamma;
use statlab_core::quadrature::leggauss;
use statlab_core::roots::brentq;
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most points a chart takes, and the most variables.
pub const MOST_POINTS: usize = 100_000;
pub const MOST_VARIABLES: usize = 10;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultivariateInput {
    /// "t-squared", "generalized-variance" or "mewma".
    pub chart: String,
    /// Each variable's column, row by row; None where a value is missing.
    pub variables: Vec<Vec<Option<f64>>>,
    /// The subgroup size: consecutive rows of n (1, individual observations, by default).
    #[serde(default)]
    pub size: Option<usize>,
    /// How many of the first points estimate the parameters; None for every point.
    #[serde(default)]
    pub baseline: Option<usize>,
    /// A given mean vector, with `covariance`.
    #[serde(default)]
    pub mean: Option<Vec<f64>>,
    /// A given covariance matrix, row by row.
    #[serde(default)]
    pub covariance: Option<Vec<f64>>,
    /// T²: the given parameters were estimated from this many observations (or subgroups).
    #[serde(default)]
    pub estimated_from: Option<usize>,
    /// Generalized variance: a given |Σ|.
    #[serde(default)]
    pub determinant: Option<f64>,
    /// T²: the false-alarm rate, 0.00135 by default: the upper tail a 3-sigma chart leaves above its upper limit, since T² has only that one (as common quality software's help takes it).
    #[serde(default)]
    pub alpha: Option<f64>,
    /// Generalized variance: the limits' width in standard deviations, 3 by default.
    #[serde(default)]
    pub k: Option<f64>,
    /// MEWMA: the weight λ, 0.1 by default.
    #[serde(default)]
    pub lambda: Option<f64>,
    /// MEWMA: the given limit h.
    #[serde(default)]
    pub h: Option<f64>,
    /// MEWMA: the in-control average run length h is found for, 200 by default.
    #[serde(default)]
    pub arl: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MultivariateOutput {
    pub chart: String,
    pub points: usize,
    pub variables: usize,
    pub size: usize,
    pub missing: usize,
    pub given: bool,
    /// The observations (individuals) or subgroups the parameters come from.
    pub baseline_count: usize,
    pub mean: Vec<f64>,
    pub covariance: Vec<f64>,
    pub center: f64,
    /// Each point's upper limit (T², MEWMA).
    pub limits: Vec<f64>,
    /// The lower limit (generalized variance; 0 otherwise).
    pub lower: f64,
    pub values: Vec<Option<f64>>,
    pub signals: Vec<usize>,
    /// Each point's variables: (x̄ − μ)/√(Sⱼⱼ/n) (T²), Zⱼ over its standard deviation (MEWMA), or
    /// each subgroup's standard deviations (generalized variance).
    pub parts: Vec<Option<Vec<f64>>>,
    // T²
    pub alpha: Option<f64>,
    pub phase1: Option<f64>,
    pub phase2: Option<f64>,
    // Generalized variance
    pub b1: Option<f64>,
    pub b2: Option<f64>,
    pub sigma: Option<f64>,
    pub k: Option<f64>,
    // MEWMA
    pub lambda: Option<f64>,
    pub h: Option<f64>,
    pub h_given: Option<bool>,
    pub arl: Option<f64>,
}

/// A covariance matrix factored as D^½RD^½ with R = LLᵀ.
/// A mean vector and its covariance matrix, row by row.
type MeanCovariance = (Vec<f64>, Vec<f64>);

struct Factor {
    p: usize,
    /// The standard deviations √Sⱼⱼ.
    sd: Vec<f64>,
    /// Cholesky's L of the correlations, row by row.
    l: Vec<f64>,
}

impl Factor {
    fn new(s: &[f64], p: usize) -> Result<Factor, EngineError> {
        let mut sd = Vec::with_capacity(p);
        for j in 0..p {
            let v = s[j * p + j];
            if !(v > 0.0 && v.is_finite()) {
                return Err(EngineError::new("A variable does not vary, so the covariance has no inverse."));
            }
            sd.push(v.sqrt());
        }
        let mut l = vec![0.0; p * p];
        for a in 0..p {
            for b in 0..=a {
                let mut sum = s[a * p + b] / sd[a] / sd[b];
                for c in 0..b {
                    sum -= l[a * p + c] * l[b * p + c];
                }
                if a == b {
                    if sum.is_nan() || sum <= 1e-12 {
                        return Err(EngineError::new(
                            "The variables are tied together (one follows from the others), so the covariance has no inverse.",
                        ));
                    }
                    l[a * p + a] = sum.sqrt();
                } else {
                    l[a * p + b] = sum / l[b * p + b];
                }
            }
        }
        Ok(Factor { p, sd, l })
    }

    /// dᵀS⁻¹d, each dⱼ over its standard deviation first.
    fn quad(&self, d: &[f64]) -> f64 {
        let p = self.p;
        let mut y = vec![0.0; p];
        for a in 0..p {
            let mut sum = d[a] / self.sd[a];
            for (c, yc) in y.iter().enumerate().take(a) {
                sum -= self.l[a * p + c] * yc;
            }
            y[a] = sum / self.l[a * p + a];
        }
        fsum(y.iter().map(|v| v * v))
    }

    /// ln |S|.
    fn ln_det(&self) -> f64 {
        let p = self.p;
        fsum((0..p).map(|j| 2.0 * self.sd[j].ln() + 2.0 * self.l[j * p + j].ln()))
    }
}

/// The mean of each column: the plain mean corrected by the mean of the departures from it.
fn mean_of(rows: &[&[f64]], p: usize) -> Vec<f64> {
    (0..p)
        .map(|j| {
            let n = rows.len() as f64;
            let m = fsum(rows.iter().map(|r| r[j])) / n;
            m + fsum(rows.iter().map(|r| r[j] - m)) / n
        })
        .collect()
}

/// The sample covariance matrix of rows, row by row.
fn cov_of(rows: &[&[f64]], p: usize) -> Vec<f64> {
    let m = mean_of(rows, p);
    let n = rows.len() as f64;
    let mut s = vec![0.0; p * p];
    for a in 0..p {
        for b in 0..=a {
            let v = fsum(rows.iter().map(|r| (r[a] - m[a]) * (r[b] - m[b]))) / (n - 1.0);
            s[a * p + b] = v;
            s[b * p + a] = v;
        }
    }
    s
}

/// The (1 − P) quantile of B(a, b) for an upper tail P, and of F(d₁, d₂) and χ²(k).
fn beta_upper(tail: f64, a: f64, b: f64) -> f64 {
    beta_inc_inv(tail, a, b, true).0
}
fn f_upper(tail: f64, d1: f64, d2: f64) -> f64 {
    let (x, y) = beta_inc_inv(tail, d1 / 2.0, d2 / 2.0, true);
    d2 / d1 * x / y
}
fn chi2_upper(tail: f64, k: f64) -> f64 {
    2.0 * gamma_inc_inv(tail, k / 2.0, true)
}

/// The noncentral chi-square density of k degrees of freedom and noncentrality ncp at x, its
/// Poisson mixture summed outward from the largest term.
fn ncx2_pdf(x: f64, k: f64, ncp: f64) -> f64 {
    if x <= 0.0 {
        return if k == 2.0 && x == 0.0 { 0.5 * (-ncp / 2.0).exp() } else { 0.0 };
    }
    let half = ncp / 2.0;
    let ln_x = x.ln();
    let term = |j: f64| {
        let poisson = if half > 0.0 { -half + j * half.ln() - lgamma(j + 1.0) } else { 0.0 };
        (poisson + (k / 2.0 + j - 1.0) * ln_x - x / 2.0 - (k / 2.0 + j) * std::f64::consts::LN_2 - lgamma(k / 2.0 + j)).exp()
    };
    if half == 0.0 {
        return term(0.0);
    }
    let mode = half.floor();
    let mut total = 0.0;
    let mut j = mode;
    loop {
        let t = term(j);
        total += t;
        if t <= total * 1e-17 || j > mode + 10_000.0 {
            break;
        }
        j += 1.0;
    }
    j = mode - 1.0;
    while j >= 0.0 {
        let t = term(j);
        total += t;
        if t <= total * 1e-17 {
            break;
        }
        j -= 1.0;
    }
    total
}

/// The in-control average run length of a MEWMA chart with the asymptotic covariance, from Z₀ = 0:
/// Nyström's method on ARL(u) = 1 + ∫₀ᴴ g(v | u) ARL(v) dv in v = w², Gauss-Legendre nodes.
pub fn mewma_arl(h: f64, p: usize, lambda: f64) -> f64 {
    const NODES: usize = 48;
    let (xs, ws) = leggauss(NODES);
    let big_h = h * lambda / (2.0 - lambda);
    let top = big_h.sqrt();
    let w: Vec<f64> = xs.iter().map(|x| top * (x + 1.0) / 2.0).collect();
    let wt: Vec<f64> = ws.iter().map(|a| top / 2.0 * a).collect();
    let c = ((1.0 - lambda) / lambda).powi(2);
    let l2 = lambda * lambda;
    let k = p as f64;
    let kern = |v: f64, u: f64| ncx2_pdf(v / l2, k, c * u) / l2;
    let n = NODES;
    let mut a = vec![0.0; n * (n + 1)];
    for r in 0..n {
        for b in 0..n {
            a[r * (n + 1) + b] = f64::from(u8::from(r == b)) - wt[b] * 2.0 * w[b] * kern(w[b] * w[b], w[r] * w[r]);
        }
        a[r * (n + 1) + n] = 1.0;
    }
    // Gaussian elimination with partial pivoting.
    for col in 0..n {
        let mut pivot = col;
        for r in col + 1..n {
            if a[r * (n + 1) + col].abs() > a[pivot * (n + 1) + col].abs() {
                pivot = r;
            }
        }
        if pivot != col {
            for c2 in 0..=n {
                a.swap(col * (n + 1) + c2, pivot * (n + 1) + c2);
            }
        }
        let d = a[col * (n + 1) + col];
        for r in col + 1..n {
            let f = a[r * (n + 1) + col] / d;
            if f != 0.0 {
                for c2 in col..=n {
                    a[r * (n + 1) + c2] -= f * a[col * (n + 1) + c2];
                }
            }
        }
    }
    let mut arl = vec![0.0; n];
    for r in (0..n).rev() {
        let mut sum = a[r * (n + 1) + n];
        for c2 in r + 1..n {
            sum -= a[r * (n + 1) + c2] * arl[c2];
        }
        arl[r] = sum / a[r * (n + 1) + r];
    }
    1.0 + fsum((0..n).map(|b| wt[b] * 2.0 * w[b] * kern(w[b] * w[b], 0.0) * arl[b]))
}

/// The h whose in-control average run length is `target`.
pub fn mewma_h(p: usize, lambda: f64, target: f64) -> Result<f64, EngineError> {
    let goal = target.ln();
    let f = |h: f64| mewma_arl(h, p, lambda).ln() - goal;
    let (mut lo, mut hi) = (0.5, 1.0);
    while f(hi) < 0.0 {
        (lo, hi) = (hi, hi * 2.0);
        if hi > 1e4 {
            return Err(EngineError::new("No limit h reaches that average run length."));
        }
    }
    // A short run length needs a limit below 0.5.
    while f(lo) > 0.0 {
        (hi, lo) = (lo, lo / 2.0);
        if lo < 1e-6 {
            return Err(EngineError::new("That average run length is too short for any limit h; choose a longer one."));
        }
    }
    let root = brentq(f, lo, hi, 1e-14, 1e-15, 200).map_err(|e| EngineError::new(format!("No limit h was found ({e:?}).")))?;
    Ok(root.root)
}

fn tests_of(values: &[Option<f64>], limits: &[f64], lower: f64) -> Vec<usize> {
    (0..values.len()).filter(|&i| values[i].is_some_and(|v| v > limits[i] || v < lower)).collect()
}

pub fn multivariate_chart(input: &MultivariateInput) -> Result<MultivariateOutput, EngineError> {
    let chart = input.chart.as_str();
    if !["t-squared", "generalized-variance", "mewma"].contains(&chart) {
        return Err(EngineError::new("The chart is a T², generalized variance or MEWMA chart."));
    }
    let p = input.variables.len();
    if !(2..=MOST_VARIABLES).contains(&p) {
        return Err(EngineError::new(format!("A multivariate chart takes 2 to {MOST_VARIABLES} variables.")));
    }
    let rows = input.variables[0].len();
    if input.variables.iter().any(|v| v.len() != rows) {
        return Err(EngineError::new("The variables' columns have different lengths."));
    }
    let n = input.size.unwrap_or(1);
    if n == 0 || (chart == "generalized-variance" && n < p + 1) {
        return Err(EngineError::new(format!(
            "The subgroup size is at least {}.",
            if chart == "generalized-variance" { p + 1 } else { 1 }
        )));
    }
    if !rows.is_multiple_of(n) {
        return Err(EngineError::new("The rows do not split into whole subgroups of that size."));
    }
    let points = rows / n;
    if points > MOST_POINTS {
        return Err(EngineError::new(format!("A chart takes at most {MOST_POINTS} points.")));
    }
    // Each column is taken from its first value, so that values far from 0 keep the digits in which
    // they differ: every chart depends only on the departures from the mean.
    let origin: Vec<f64> = input.variables.iter().map(|v| v.iter().flatten().copied().find(|x| x.is_finite()).unwrap_or(0.0)).collect();
    // Each row's values, None when one is missing.
    let mut data: Vec<Option<Vec<f64>>> = Vec::with_capacity(rows);
    for r in 0..rows {
        let mut row = Vec::with_capacity(p);
        let mut complete = true;
        for (j, v) in input.variables.iter().enumerate() {
            match v[r] {
                Some(x) if x.is_finite() => row.push(x - origin[j]),
                Some(_) => return Err(EngineError::new("A value is too large to chart.")),
                None => complete = false,
            }
        }
        data.push(complete.then_some(row));
    }
    if n > 1 && data.iter().any(Option::is_none) {
        return Err(EngineError::new("Each subgroup needs every variable in every row; remove or fill the missing values."));
    }
    let group = |g: usize| -> Option<Vec<&[f64]>> {
        let mut out = Vec::with_capacity(n);
        for row in &data[g * n..(g + 1) * n] {
            out.push(row.as_deref()?);
        }
        Some(out)
    };
    let missing = (0..points).filter(|&g| group(g).is_none()).count();
    let m = match input.baseline {
        Some(m) if m == 0 || m > points => return Err(EngineError::new("The baseline is at least 1 point and at most every point.")),
        Some(m) => m,
        None => points,
    };
    let base: Vec<Vec<&[f64]>> = (0..m).filter_map(group).collect();
    let nf = n as f64;
    // The point's vector: the row, or the subgroup's mean.
    let centre_of = |g: &[&[f64]]| if n == 1 { g[0].to_vec() } else { mean_of(g, p) };
    let given_matrix = || -> Result<Option<MeanCovariance>, EngineError> {
        match (&input.mean, &input.covariance) {
            (Some(mu), Some(s)) => {
                if mu.len() != p || s.len() != p * p || mu.iter().chain(s).any(|v| !v.is_finite()) {
                    return Err(EngineError::new(format!(
                        "A given mean has {p} values and a given covariance {} ({p} rows of {p}).",
                        p * p
                    )));
                }
                for a in 0..p {
                    for b in 0..a {
                        if (s[a * p + b] - s[b * p + a]).abs() > 1e-12 * (s[a * p + a] * s[b * p + b]).sqrt() {
                            return Err(EngineError::new("A given covariance matrix is symmetric."));
                        }
                    }
                }
                Ok(Some((mu.iter().zip(&origin).map(|(m, o)| m - o).collect(), s.clone())))
            }
            (None, None) => Ok(None),
            _ => Err(EngineError::new("Give both the mean and the covariance, or neither.")),
        }
    };
    let estimate = |need: usize| -> Result<(Vec<f64>, Vec<f64>), EngineError> {
        if n == 1 {
            if base.len() < need {
                return Err(EngineError::new(format!("The parameters need at least {need} complete observations in the baseline.")));
            }
            let rows: Vec<&[f64]> = base.iter().map(|g| g[0]).collect();
            Ok((mean_of(&rows, p), cov_of(&rows, p)))
        } else {
            if base.len() < 2 || base.len() * (n - 1) < p {
                return Err(EngineError::new("The parameters need more subgroups in the baseline."));
            }
            let means: Vec<Vec<f64>> = base.iter().map(|g| mean_of(g, p)).collect();
            let refs: Vec<&[f64]> = means.iter().map(Vec::as_slice).collect();
            let mu = mean_of(&refs, p);
            let mut s = vec![0.0; p * p];
            let covs: Vec<Vec<f64>> = base.iter().map(|g| cov_of(g, p)).collect();
            for (c, item) in s.iter_mut().enumerate() {
                *item = fsum(covs.iter().map(|v| v[c])) / covs.len() as f64;
            }
            Ok((mu, s))
        }
    };
    let mut out = MultivariateOutput {
        chart: chart.to_owned(),
        points,
        variables: p,
        size: n,
        missing,
        given: false,
        baseline_count: base.len(),
        mean: Vec::new(),
        covariance: Vec::new(),
        center: 0.0,
        limits: Vec::new(),
        lower: 0.0,
        values: Vec::new(),
        signals: Vec::new(),
        parts: Vec::new(),
        alpha: None,
        phase1: None,
        phase2: None,
        b1: None,
        b2: None,
        sigma: None,
        k: None,
        lambda: None,
        h: None,
        h_given: None,
        arl: None,
    };
    let deviations = |mu: &[f64], f: &Factor, g: &[&[f64]]| -> Vec<f64> {
        let x = centre_of(g);
        (0..p).map(|j| (x[j] - mu[j]) / (f.sd[j] / nf.sqrt())).collect()
    };
    match chart {
        "t-squared" => {
            let alpha = input.alpha.unwrap_or(0.00135);
            if !(alpha > 0.0 && alpha < 0.5) {
                return Err(EngineError::new("The false-alarm rate α is above 0 and below 0.5."));
            }
            let pf = p as f64;
            let (mu, s, ph1, ph2, center) = if let Some((mu, s)) = given_matrix()? {
                out.given = true;
                match input.estimated_from {
                    Some(mm) => {
                        let mmf = mm as f64;
                        let (ucl, med) = if n == 1 {
                            if mm < p + 1 {
                                return Err(EngineError::new(format!("Parameters estimated from m observations need m above {p}.")));
                            }
                            let c = pf * (mmf + 1.0) * (mmf - 1.0) / (mmf * (mmf - pf));
                            (c * f_upper(alpha, pf, mmf - pf), c * f_upper(0.5, pf, mmf - pf))
                        } else {
                            let d2 = mmf * nf - mmf - pf + 1.0;
                            if d2 < 1.0 {
                                return Err(EngineError::new("Too few subgroups estimated the parameters for that many variables."));
                            }
                            let c = pf * (mmf + 1.0) * (nf - 1.0) / d2;
                            (c * f_upper(alpha, pf, d2), c * f_upper(0.5, pf, d2))
                        };
                        out.baseline_count = mm;
                        (mu, s, None, ucl, med)
                    }
                    None => {
                        out.baseline_count = 0;
                        (mu, s, None, chi2_upper(alpha, pf), chi2_upper(0.5, pf))
                    }
                }
            } else {
                if input.estimated_from.is_some() {
                    return Err(EngineError::new(
                        "The number of observations behind the parameters goes with a given mean and covariance.",
                    ));
                }
                let (mu, s) = estimate(p + 2)?;
                let mb = base.len() as f64;
                if n == 1 {
                    let c1 = (mb - 1.0) * (mb - 1.0) / mb;
                    let c2 = pf * (mb + 1.0) * (mb - 1.0) / (mb * (mb - pf));
                    let half = (mb - pf - 1.0) / 2.0;
                    (
                        mu,
                        s,
                        Some(c1 * beta_upper(alpha, pf / 2.0, half)),
                        c2 * f_upper(alpha, pf, mb - pf),
                        c1 * beta_upper(0.5, pf / 2.0, half),
                    )
                } else {
                    let d2 = mb * nf - mb - pf + 1.0;
                    if d2 < 1.0 {
                        return Err(EngineError::new("The baseline needs more subgroups for that many variables."));
                    }
                    let c1 = pf * (mb - 1.0) * (nf - 1.0) / d2;
                    let c2 = pf * (mb + 1.0) * (nf - 1.0) / d2;
                    (mu, s, Some(c1 * f_upper(alpha, pf, d2)), c2 * f_upper(alpha, pf, d2), c1 * f_upper(0.5, pf, d2))
                }
            };
            let f = Factor::new(&s, p)?;
            out.limits = (0..points).map(|g| if g < m && ph1.is_some() { ph1.unwrap_or(ph2) } else { ph2 }).collect();
            for g in 0..points {
                match group(g) {
                    Some(rows) => {
                        let x = centre_of(&rows);
                        let d: Vec<f64> = (0..p).map(|j| x[j] - mu[j]).collect();
                        out.values.push(Some(nf * f.quad(&d)));
                        out.parts.push(Some(deviations(&mu, &f, &rows)));
                    }
                    None => {
                        out.values.push(None);
                        out.parts.push(None);
                    }
                }
            }
            out.alpha = Some(alpha);
            out.phase1 = ph1;
            out.phase2 = Some(ph2);
            out.center = center;
            out.mean = mu.iter().zip(&origin).map(|(m, o)| m + o).collect();
            out.covariance = s;
        }
        "generalized-variance" => {
            let k = input.k.unwrap_or(3.0);
            if !(k > 0.0 && k <= 10.0) {
                return Err(EngineError::new("The limits' width K is above 0 and at most 10."));
            }
            // ∏(n − i), ∏(n − i + 2) and (n − 1)ᵖ, i = 1 to p, each exact up to 2⁵³.
            let (mut prod_a, mut prod_b) = (1.0, 1.0);
            for i in 1..=p {
                prod_a *= (n - i) as f64;
                prod_b *= (n - i + 2) as f64;
            }
            let lead = (nf - 1.0).powi(p as i32);
            let b1 = prod_a / lead;
            let b2 = prod_a * (prod_b - prod_a) / (lead * lead);
            let mut dets = Vec::with_capacity(points);
            for g in 0..points {
                let rows = group(g).ok_or_else(|| EngineError::new("Each subgroup needs every variable."))?;
                let s = cov_of(&rows, p);
                let sd: Vec<f64> = (0..p).map(|j| s[j * p + j].sqrt()).collect();
                let det = match Factor::new(&s, p) {
                    Ok(f) => {
                        let ln_det = f.ln_det();
                        // Below about 1e-308 |S| is not 0 but cannot be written: say so rather than
                        // read it as variables tied together.
                        if ln_det.is_finite() && ln_det < -708.0 {
                            return Err(EngineError::new(
                                "A subgroup's generalized variance is too small to chart; record the variables in larger units.",
                            ));
                        }
                        ln_det.exp()
                    }
                    Err(_) => 0.0,
                };
                if !det.is_finite() {
                    return Err(EngineError::new("A subgroup's generalized variance is too large to chart."));
                }
                dets.push(det);
                out.parts.push(Some(sd));
            }
            let (sigma, given) = match input.determinant {
                Some(d) if d > 0.0 && d.is_finite() => (d, true),
                Some(_) => return Err(EngineError::new("A given |Σ| is above 0.")),
                None => match given_matrix()? {
                    Some((_, s)) => (Factor::new(&s, p)?.ln_det().exp(), true),
                    None if m < 2 => return Err(EngineError::new("The baseline needs at least 2 subgroups.")),
                    None => (fsum(dets[..m].iter().copied()) / m as f64 / b1, false),
                },
            };
            if !(sigma > 0.0 && sigma.is_finite()) {
                return Err(EngineError::new(
                    "The baseline's generalized variance is 0: the variables are tied together in every subgroup.",
                ));
            }
            let upper = sigma * (b1 + k * b2.sqrt());
            let lower = (sigma * (b1 - k * b2.sqrt())).max(0.0);
            out.given = given;
            out.b1 = Some(b1);
            out.b2 = Some(b2);
            out.sigma = Some(sigma);
            out.k = Some(k);
            out.center = b1 * sigma;
            out.lower = lower;
            out.limits = vec![upper; points];
            out.values = dets.into_iter().map(Some).collect();
        }
        _ => {
            let lambda = input.lambda.unwrap_or(0.1);
            if !(lambda > 0.0 && lambda <= 1.0) {
                return Err(EngineError::new("The weight λ is above 0 and at most 1."));
            }
            let (mu, s) = match given_matrix()? {
                Some(ms) => {
                    out.given = true;
                    out.baseline_count = 0;
                    ms
                }
                None => estimate(p + 1)?,
            };
            let f = Factor::new(&s, p)?;
            let (h, h_given) = match input.h {
                Some(h) if h > 0.0 && h.is_finite() => (h, true),
                Some(_) => return Err(EngineError::new("The limit h is above 0.")),
                None => {
                    let target = input.arl.unwrap_or(200.0);
                    if !(2.0..=1e5).contains(&target) {
                        return Err(EngineError::new("The in-control average run length is 2 to 100000."));
                    }
                    if lambda < 0.05 {
                        return Err(EngineError::new("For λ below 0.05, give the limit h."));
                    }
                    out.arl = Some(target);
                    (mewma_h(p, lambda, target)?, false)
                }
            };
            let mut z = vec![0.0; p];
            let mut count = 0i32;
            for g in 0..points {
                match group(g) {
                    Some(rows) => {
                        let x = centre_of(&rows);
                        count += 1;
                        for j in 0..p {
                            z[j] = lambda * (x[j] - mu[j]) + (1.0 - lambda) * z[j];
                        }
                        // λ/(2 − λ)·[1 − (1 − λ)²ⁱ] without cancelling: −expm1(2i·ln(1 − λ)).
                        let decay = if lambda == 1.0 { 1.0 } else { -(2.0 * f64::from(count) * (-lambda).ln_1p()).exp_m1() };
                        let factor = lambda / (2.0 - lambda) * decay / nf;
                        out.values.push(Some(f.quad(&z) / factor));
                        // Each variable's running average in its own standard deviations.
                        out.parts.push(Some((0..p).map(|j| z[j] / (f.sd[j] * factor.sqrt())).collect()));
                    }
                    None => {
                        out.values.push(None);
                        out.parts.push(None);
                    }
                }
            }
            out.lambda = Some(lambda);
            out.h = Some(h);
            out.h_given = Some(h_given);
            out.center = chi2_upper(0.5, p as f64);
            out.limits = vec![h; points];
            out.mean = mu.iter().zip(&origin).map(|(m, o)| m + o).collect();
            out.covariance = s;
        }
    }
    out.signals = tests_of(&out.values, &out.limits, out.lower);
    Ok(out)
}
