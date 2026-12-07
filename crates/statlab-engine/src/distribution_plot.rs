//! Graph › Distribution plot: the density (or probabilities) of up to four distributions on one
//! graph, or one distribution with an area shaded by x values or by probability. A translation of
//! the Python in src/analyses/distributionPlot.ts, line by line, with SciPy's frozen distributions
//! (`stats.norm`, `lognorm`, `expon`, `weibull_min`, `gamma`, `beta`, `uniform`, `t`, `chi2`, `f`,
//! `binom`, `poisson` and `randint`) written out as SciPy defines them: its generic `pdf`, `cdf`,
//! `sf`, `ppf`, `isf`, `support` and `stats` around each distribution's own formulas, with the
//! special functions of `statlab_core` in place of SciPy's (Cephes and Boost), which agree with
//! them to a few units in the last place for parameters of everyday size.

use std::f64::consts::{LN_2, PI};

use serde::{Deserialize, Serialize};
use statlab_core::distributions::beta_pdf;
use statlab_core::incomplete::{beta_inc, beta_inc_inv, gamma_inc, gamma_inc_inv};
use statlab_core::pymath::{lgamma, normal_inv_cdf};
use statlab_core::scipy::{binomial_pmf, ln_gamma_half_ratio, ndtr, t_quantile, t_upper_tail};
use statlab_core::sum::sort_floats;

use crate::EngineError;
use crate::parts::{linspace, py_fsum};

/// One of `distributions = [...]`: StatLab's name for it and its parameters as the dialog gives them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlotDistribution {
    pub name: String,
    pub parameters: Vec<f64>,
}

/// `shade = {...}`: by "x" or "probability"; "right", "left", "both" (tails) or "middle".
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadeInput {
    pub by: String,
    pub area: String,
    pub values: Vec<f64>,
}

/// The variables the Python script starts with.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DistributionPlotInput {
    pub distributions: Vec<PlotDistribution>,
    pub shade: Option<ShadeInput>,
}

/// One distribution's curve; NaN and infinities are null in JSON, as the script's None.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Curve {
    pub name: String,
    pub parameters: Vec<f64>,
    pub discrete: bool,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub mean: f64,
    pub sd: f64,
}

/// The shaded area: where it is cut, its probability and the probability of each piece.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shaded {
    pub cuts: Vec<f64>,
    pub probability: f64,
    pub pieces: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DistributionPlotOutput {
    pub curves: Vec<Curve>,
    pub shade: Option<Shaded>,
}

/// SciPy's `xlogy(a, x)`: a·ln x, and 0 where a is 0 (even at x = 0).
fn xlogy(a: f64, x: f64) -> f64 {
    if a == 0.0 && !x.is_nan() { 0.0 } else { a * x.ln() }
}

/// Γ(x) for x >= 1, as `scipy.special.gamma` (the Weibull distribution's moments).
fn gamma_function(x: f64) -> f64 {
    lgamma(x).exp()
}

/// The standard form of a continuous distribution (location 0, scale 1), with its shapes.
#[derive(Debug, Clone, Copy)]
enum Standard {
    Normal,
    Lognormal(f64),
    Exponential,
    Weibull(f64),
    Gamma(f64),
    Beta(f64, f64),
    Uniform,
    T(f64),
    ChiSquare(f64),
    F(f64, f64),
}

impl Standard {
    /// SciPy's `_argcheck`: whether the shapes are valid.
    fn valid(self) -> bool {
        match self {
            Standard::Normal | Standard::Exponential | Standard::Uniform => true,
            Standard::Lognormal(s) | Standard::Weibull(s) | Standard::Gamma(s) | Standard::T(s) | Standard::ChiSquare(s) => s > 0.0,
            Standard::Beta(a, b) | Standard::F(a, b) => a > 0.0 && b > 0.0,
        }
    }

    /// `_get_support`: the ends of the support, a and b.
    fn support(self) -> (f64, f64) {
        match self {
            Standard::Normal | Standard::T(_) => (f64::NEG_INFINITY, f64::INFINITY),
            Standard::Beta(..) | Standard::Uniform => (0.0, 1.0),
            _ => (0.0, f64::INFINITY),
        }
    }

    /// `_support_mask`: a <= x <= b, but a < x < b for the lognormal (`_open_support_mask`).
    fn in_density_support(self, x: f64) -> bool {
        let (a, b) = self.support();
        if matches!(self, Standard::Lognormal(_)) { a < x && x < b } else { a <= x && x <= b }
    }

    fn pdf(self, x: f64) -> f64 {
        match self {
            Standard::Normal => (-(x * x) / 2.0).exp() / (2.0 * PI).sqrt(),
            Standard::Lognormal(s) => {
                let log_pdf =
                    if x != 0.0 { -(x.ln() * x.ln()) / (2.0 * (s * s)) - (s * x * (2.0 * PI).sqrt()).ln() } else { f64::NEG_INFINITY };
                log_pdf.exp()
            }
            Standard::Exponential => (-x).exp(),
            Standard::Weibull(c) => c * x.powf(c - 1.0) * (-x.powf(c)).exp(),
            Standard::Gamma(a) => (xlogy(a - 1.0, x) - x - lgamma(a)).exp(),
            // Boost's density, infinite at an end where a shape is below 1, and 0 at a subnormal x
            // where the first shape is above 1 (below it Boost raises, see `density_raises`).
            Standard::Beta(a, b) => {
                if a > 1.0 && x > 0.0 && x < f64::MIN_POSITIVE {
                    0.0
                } else {
                    beta_pdf(x, a, b).unwrap_or(f64::INFINITY)
                }
            }
            Standard::Uniform => 1.0,
            Standard::T(df) => (ln_gamma_half_ratio(0.5 * df) - 0.5 * (df.ln() + PI.ln()) - (df + 1.0) / 2.0 * (x * x / df).ln_1p()).exp(),
            Standard::ChiSquare(df) => (xlogy(df / 2.0 - 1.0, x) - x / 2.0 - lgamma(df / 2.0) - (LN_2 * df) / 2.0).exp(),
            Standard::F(n, m) => {
                let betaln = lgamma(n / 2.0) + lgamma(m / 2.0) - lgamma((n + m) / 2.0);
                (m / 2.0 * m.ln() + n / 2.0 * n.ln() + xlogy(n / 2.0 - 1.0, x) - ((n + m) / 2.0 * (m + n * x).ln() + betaln)).exp()
            }
        }
    }

    /// `_cdf`, for a < x < b.
    fn cdf(self, x: f64) -> f64 {
        match self {
            Standard::Normal => ndtr(x),
            Standard::Lognormal(s) => ndtr(x.ln() / s),
            Standard::Exponential => -(-x).exp_m1(),
            Standard::Weibull(c) => -(-x.powf(c)).exp_m1(),
            Standard::Gamma(a) => gamma_inc(a, x, false),
            Standard::Beta(a, b) => beta_inc(a, b, x, 1.0 - x, false),
            Standard::Uniform => x,
            Standard::T(df) => {
                if x >= 0.0 {
                    1.0 - t_upper_tail(x, df)
                } else {
                    t_upper_tail(-x, df)
                }
            }
            Standard::ChiSquare(df) => gamma_inc(df / 2.0, x / 2.0, false),
            Standard::F(n, m) => f_tail(x, n, m, false),
        }
    }

    /// `_sf`, for a < x < b.
    fn sf(self, x: f64) -> f64 {
        match self {
            Standard::Normal => ndtr(-x),
            Standard::Lognormal(s) => ndtr(-(x.ln() / s)),
            Standard::Exponential => (-x).exp(),
            Standard::Weibull(c) => (-x.powf(c)).exp(),
            Standard::Gamma(a) => gamma_inc(a, x, true),
            Standard::Beta(a, b) => beta_inc(a, b, x, 1.0 - x, true),
            Standard::Uniform => 1.0 - x,
            Standard::T(df) => {
                if x >= 0.0 {
                    t_upper_tail(x, df)
                } else {
                    1.0 - t_upper_tail(-x, df)
                }
            }
            Standard::ChiSquare(df) => gamma_inc(df / 2.0, x / 2.0, true),
            Standard::F(n, m) => f_tail(x, n, m, true),
        }
    }

    /// `_ppf`, for 0 < q < 1.
    fn ppf(self, q: f64) -> f64 {
        match self {
            Standard::Normal => normal_inv_cdf(q),
            Standard::Lognormal(s) => (s * normal_inv_cdf(q)).exp(),
            Standard::Exponential => -(-q).ln_1p(),
            Standard::Weibull(c) => (-(-q).ln_1p()).powf(1.0 / c),
            Standard::Gamma(a) => gamma_inc_inv(q, a, false),
            Standard::Beta(a, b) => beta_inc_inv(q, a, b, false).0,
            Standard::Uniform => q,
            Standard::T(df) => t_quantile(q, df),
            Standard::ChiSquare(df) => 2.0 * gamma_inc_inv(q, df / 2.0, false),
            // `fdtri`: x = m·w/(n·(1 − w)) for I_w(n/2, m/2) = q, with 1 − w kept to its own digits.
            Standard::F(n, m) => {
                let (w, y) = beta_inc_inv(q, n / 2.0, m / 2.0, false);
                m * w / (n * y)
            }
        }
    }

    /// `_isf`, for 0 < q < 1; `_ppf(1 − q)` where the distribution has none of its own.
    fn isf(self, q: f64) -> f64 {
        match self {
            Standard::Normal => -normal_inv_cdf(q),
            Standard::Lognormal(s) => (s * -normal_inv_cdf(q)).exp(),
            Standard::Exponential => -q.ln(),
            Standard::Weibull(c) => (-q.ln()).powf(1.0 / c),
            Standard::Gamma(a) => gamma_inc_inv(q, a, true),
            Standard::Beta(a, b) => beta_inc_inv(q, a, b, true).0,
            Standard::T(df) => -t_quantile(q, df),
            Standard::ChiSquare(df) => 2.0 * gamma_inc_inv(q, df / 2.0, true),
            Standard::Uniform | Standard::F(..) => self.ppf(1.0 - q),
        }
    }

    /// `_stats`: the mean and variance, from `_munp` for the Weibull.
    fn stats(self) -> (f64, f64) {
        match self {
            Standard::Normal | Standard::Exponential => (if matches!(self, Standard::Normal) { 0.0 } else { 1.0 }, 1.0),
            Standard::Lognormal(s) => {
                let p = (s * s).exp();
                (p.sqrt(), p * (p - 1.0))
            }
            Standard::Weibull(c) => {
                let mu = gamma_function(1.0 + 1.0 / c);
                let mu2p = gamma_function(1.0 + 2.0 / c);
                (mu, if mu.is_infinite() { f64::INFINITY } else { mu2p - mu * mu })
            }
            Standard::Gamma(a) => (a, a),
            Standard::Beta(a, b) => {
                let a_plus_b = a + b;
                (a / a_plus_b, a * b / (a_plus_b.powi(2) * (a_plus_b + 1.0)))
            }
            Standard::Uniform => (0.5, 1.0 / 12.0),
            Standard::T(df) => {
                let mu = if df > 1.0 { 0.0 } else { f64::INFINITY };
                let mu2 = if df > 1.0 && df <= 2.0 {
                    f64::INFINITY
                } else if df > 2.0 {
                    df / (df - 2.0)
                } else {
                    f64::NAN
                };
                (mu, mu2)
            }
            Standard::ChiSquare(df) => (df, 2.0 * df),
            Standard::F(n, m) => {
                let mu = if m > 2.0 { m / (m - 2.0) } else { f64::INFINITY };
                let mu2 = if m > 4.0 { 2.0 * m * m * (n + (m - 2.0)) / (n * (m - 2.0).powi(2) * (m - 4.0)) } else { f64::INFINITY };
                (mu, mu2)
            }
        }
    }
}

/// The F distribution's tails, `fdtr` and `fdtrc`: I_w(n/2, m/2) with w = n·x/(m + n·x), and its
/// complement, with 1 − w = m/(m + n·x) passed as it is.
fn f_tail(x: f64, n: f64, m: f64, upper: bool) -> f64 {
    let denominator = n * x + m;
    beta_inc(n / 2.0, m / 2.0, n * x / denominator, m / denominator, upper)
}

/// A discrete distribution, located at 0.
#[derive(Debug, Clone, Copy)]
enum Counts {
    Binomial(f64, f64),
    Poisson(f64),
    /// `randint(low, high)`: every whole number from low to high − 1.
    Integer(f64, f64),
}

impl Counts {
    fn valid(self) -> bool {
        match self {
            Counts::Binomial(n, p) => n >= 0.0 && n.fract() == 0.0 && (0.0..=1.0).contains(&p),
            Counts::Poisson(mu) => mu >= 0.0,
            Counts::Integer(low, high) => high > low && low.fract() == 0.0 && high.fract() == 0.0,
        }
    }

    fn support(self) -> (f64, f64) {
        match self {
            Counts::Binomial(n, _) => (0.0, n),
            Counts::Poisson(_) => (0.0, f64::INFINITY),
            Counts::Integer(low, high) => (low, high - 1.0),
        }
    }

    /// `_pmf`, at a whole k in the support.
    fn pmf(self, k: f64) -> f64 {
        match self {
            Counts::Binomial(n, p) => binomial_pmf(k, n, p),
            Counts::Poisson(mu) => (xlogy(k, mu) - lgamma(k + 1.0) - mu).exp(),
            Counts::Integer(low, high) => 1.0 / (high - low),
        }
    }

    /// `_cdf`, for a <= k < b.
    fn cdf(self, k: f64) -> f64 {
        let j = k.floor();
        match self {
            // `bdtr`: I_(1−p)(n − k, k + 1).
            Counts::Binomial(n, p) => beta_inc(n - j, j + 1.0, 1.0 - p, p, false),
            Counts::Poisson(mu) => gamma_inc(j + 1.0, mu, true),
            Counts::Integer(low, high) => (j - low + 1.0) / (high - low),
        }
    }

    /// `_sf`, for a <= k < b: P(X > k).
    fn sf(self, k: f64) -> f64 {
        let j = k.floor();
        match self {
            Counts::Binomial(n, p) => beta_inc(n - j, j + 1.0, 1.0 - p, p, true),
            Counts::Poisson(mu) => gamma_inc(j + 1.0, mu, false),
            Counts::Integer(..) => 1.0 - self.cdf(k),
        }
    }
}

/// A frozen SciPy distribution: its shapes, and for a continuous one its location and scale.
#[derive(Debug, Clone, Copy)]
enum Frozen {
    Continuous { standard: Standard, loc: f64, scale: f64 },
    Discrete(Counts),
}

/// The smallest whole k from `low` to `high` at which `test` holds, `test` being false below some k
/// and true from it on: from a guess, by steps that double until they pass it, then by halves; NaN
/// if `test` fails at `high`. About 2·log₂ of the distance from the guess in tests, so a Poisson of
/// mean 10⁹ or a binomial of 10⁹ trials takes no longer than a small one.
fn smallest(test: impl Fn(f64) -> bool, guess: f64, low: f64, high: f64) -> f64 {
    let start = if guess.is_finite() { guess.floor().max(low).min(high) } else { low };
    // test(above) holds; below is under `low` or a k where test fails.
    let (mut below, mut above);
    let mut step = 1.0;
    if test(start) {
        above = start;
        loop {
            let k = above - step;
            if k < low {
                below = low - 1.0;
                break;
            }
            if test(k) {
                above = k;
                step *= 2.0;
            } else {
                below = k;
                break;
            }
        }
    } else {
        below = start;
        loop {
            if below >= high {
                return f64::NAN;
            }
            let k = (below + step).min(high);
            if test(k) {
                above = k;
                break;
            }
            below = k;
            step *= 2.0;
        }
    }
    while above - below > 1.0 {
        let middle = (below + (above - below) / 2.0).floor();
        // Past 2^53 the whole numbers between them may not be doubles.
        if middle <= below || middle >= above {
            break;
        }
        if test(middle) {
            above = middle;
        } else {
            below = middle;
        }
    }
    above
}

impl Frozen {
    /// `frozen(name, p)`: the SciPy distribution for StatLab's parameters.
    fn new(name: &str, p: &[f64]) -> Result<Frozen, EngineError> {
        let needed = match name {
            "t" | "chisquare" | "poisson" => 1,
            "normal" | "exponential" | "beta" | "uniform" | "f" | "binomial" | "integer" => 2,
            "lognormal" | "weibull" | "gamma" => 3,
            other => return Err(EngineError::new(format!("There is no {other} distribution."))),
        };
        if p.len() < needed {
            return Err(EngineError::new(format!("The {name} distribution takes {needed} parameters.")));
        }
        let continuous = |standard, loc, scale| Frozen::Continuous { standard, loc, scale };
        // Python's int(): toward 0, refusing what has no whole value.
        let int = |x: f64| if x.is_finite() { Ok(x.trunc()) } else { Err(EngineError::new("A whole-number parameter is not finite.")) };
        Ok(match name {
            "normal" => continuous(Standard::Normal, p[0], p[1]),
            "lognormal" => continuous(Standard::Lognormal(p[1]), p[2], p[0].exp()),
            "exponential" => continuous(Standard::Exponential, p[1], p[0]),
            "weibull" => continuous(Standard::Weibull(p[0]), p[2], p[1]),
            "gamma" => continuous(Standard::Gamma(p[0]), p[2], p[1]),
            "beta" => continuous(Standard::Beta(p[0], p[1]), 0.0, 1.0),
            "uniform" => continuous(Standard::Uniform, p[0], p[1] - p[0]),
            "t" => continuous(Standard::T(p[0]), 0.0, 1.0),
            "chisquare" => continuous(Standard::ChiSquare(p[0]), 0.0, 1.0),
            "f" => continuous(Standard::F(p[0], p[1]), 0.0, 1.0),
            "binomial" => Frozen::Discrete(Counts::Binomial(int(p[0])?, p[1])),
            "poisson" => Frozen::Discrete(Counts::Poisson(p[0])),
            _ => Frozen::Discrete(Counts::Integer(int(p[0])?, int(p[1])? + 1.0)),
        })
    }

    /// Valid shapes, a positive scale and a location that is a number (otherwise SciPy's every
    /// answer is NaN, its `badvalue`).
    fn valid(self) -> bool {
        match self {
            Frozen::Continuous { standard, loc, scale } => standard.valid() && scale > 0.0 && !loc.is_nan(),
            Frozen::Discrete(counts) => counts.valid(),
        }
    }

    fn support(self) -> (f64, f64) {
        if !self.valid() {
            return (f64::NAN, f64::NAN);
        }
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                let (a, b) = standard.support();
                (a * scale + loc, b * scale + loc)
            }
            Frozen::Discrete(counts) => counts.support(),
        }
    }

    /// `pdf` (continuous) or `pmf` (discrete).
    fn density(self, x: f64) -> f64 {
        if !self.valid() || x.is_nan() {
            return f64::NAN;
        }
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                let z = (x - loc) / scale;
                if z.is_nan() {
                    f64::NAN
                } else if standard.in_density_support(z) {
                    standard.pdf(z) / scale
                } else {
                    0.0
                }
            }
            Frozen::Discrete(counts) => {
                let (a, b) = counts.support();
                if a <= x && x <= b && x.floor() == x { clip(counts.pmf(x)) } else { 0.0 }
            }
        }
    }

    /// Whether SciPy's `pdf(x)` raises: Boost's beta density (`ibeta_derivative`) reports an
    /// overflow at a subnormal x, such as the point just above 0 kept beside the end of the support,
    /// when the first shape is below 1, where the density is finite but past what Boost's steps hold.
    fn density_raises(self, x: f64) -> bool {
        match self {
            Frozen::Continuous { standard: Standard::Beta(a, _), loc, scale } if self.valid() => {
                let z = (x - loc) / scale;
                a < 1.0 && z > 0.0 && z < f64::MIN_POSITIVE
            }
            _ => false,
        }
    }

    fn cdf(self, x: f64) -> f64 {
        if !self.valid() || x.is_nan() {
            return f64::NAN;
        }
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                let z = (x - loc) / scale;
                let (a, b) = standard.support();
                if z.is_nan() {
                    f64::NAN
                } else if a < z && z < b {
                    standard.cdf(z)
                } else if z >= b {
                    1.0
                } else {
                    0.0
                }
            }
            Frozen::Discrete(counts) => {
                let (a, b) = counts.support();
                if a <= x && x < b && x.is_finite() {
                    clip(counts.cdf(x))
                } else if x >= b {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    fn sf(self, x: f64) -> f64 {
        if !self.valid() || x.is_nan() {
            return f64::NAN;
        }
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                let z = (x - loc) / scale;
                let (a, b) = standard.support();
                if z.is_nan() {
                    f64::NAN
                } else if a < z && z < b {
                    standard.sf(z)
                } else if z <= a {
                    1.0
                } else {
                    0.0
                }
            }
            Frozen::Discrete(counts) => {
                let (a, b) = counts.support();
                if a <= x && x < b && x.is_finite() {
                    clip(counts.sf(x))
                } else if x < a {
                    1.0
                } else {
                    0.0
                }
            }
        }
    }

    fn ppf(self, q: f64) -> f64 {
        if !self.valid() {
            return f64::NAN;
        }
        let (a, b) = self.support();
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                if q > 0.0 && q < 1.0 {
                    standard.ppf(q) * scale + loc
                } else if q == 0.0 {
                    a
                } else if q == 1.0 {
                    b
                } else {
                    f64::NAN
                }
            }
            Frozen::Discrete(counts) => {
                if q > 0.0 && q < 1.0 {
                    self.count_ppf(counts, q)
                } else if q == 0.0 {
                    a - 1.0
                } else if q == 1.0 {
                    b
                } else {
                    f64::NAN
                }
            }
        }
    }

    fn isf(self, q: f64) -> f64 {
        if !self.valid() {
            return f64::NAN;
        }
        let (a, b) = self.support();
        match self {
            Frozen::Continuous { standard, loc, scale } => {
                if q > 0.0 && q < 1.0 {
                    standard.isf(q) * scale + loc
                } else if q == 1.0 {
                    a
                } else if q == 0.0 {
                    b
                } else {
                    f64::NAN
                }
            }
            Frozen::Discrete(counts) => {
                if q > 0.0 && q < 1.0 {
                    match counts {
                        // Boost's quantile of the complement: the smallest k with P(X > k) <= q.
                        Counts::Binomial(n, p) => {
                            let guess = n * p - normal_inv_cdf(q) * (n * p * (1.0 - p)).sqrt();
                            smallest(|k| self.sf(k) <= q, guess, 0.0, n)
                        }
                        _ => self.count_ppf(counts, 1.0 - q),
                    }
                } else if q == 1.0 {
                    a - 1.0
                } else if q == 0.0 {
                    b
                } else {
                    f64::NAN
                }
            }
        }
    }

    /// A discrete `_ppf(q)` for 0 < q < 1: the smallest k with P(X <= k) >= q, as Boost's binomial
    /// quantile and SciPy's Poisson `pdtrik` give it, and `randint`'s own formula.
    fn count_ppf(self, counts: Counts, q: f64) -> f64 {
        match counts {
            Counts::Binomial(n, p) => {
                let guess = n * p + normal_inv_cdf(q) * (n * p * (1.0 - p)).sqrt();
                smallest(|k| self.cdf(k) >= q, guess, 0.0, n)
            }
            Counts::Poisson(mu) => smallest(|k| self.cdf(k) >= q, mu + normal_inv_cdf(q) * mu.sqrt(), 0.0, f64::INFINITY),
            Counts::Integer(low, high) => {
                let vals = (q * (high - low) + low).ceil() - 1.0;
                let vals1 = (vals - 1.0).max(low).min(high);
                if counts.cdf(vals1) >= q { vals1 } else { vals }
            }
        }
    }

    /// `stats(moments="mv")`: the mean and variance.
    fn stats(self) -> Result<(f64, f64), EngineError> {
        if !self.valid() {
            return Ok((f64::NAN, f64::NAN));
        }
        Ok(match self {
            Frozen::Continuous { standard, loc, scale } => {
                let (mu, mu2) = standard.stats();
                (mu * scale + loc, mu2 * scale * scale)
            }
            Frozen::Discrete(Counts::Binomial(n, p)) => {
                let mu = n * p;
                (mu, mu - n * (p * p))
            }
            Frozen::Discrete(Counts::Poisson(mu)) => (mu, mu),
            Frozen::Discrete(Counts::Integer(low, high)) => {
                // The script's ends are int64 (NumPy would keep ends within 32 bits as int32 on Pyodide):
                // high − low and its square wrap around past 2^63.
                if !(low.abs() <= 9.2e18 && high.abs() <= 9.2e18) {
                    return Err(EngineError::new("The integer distribution's ends are too large."));
                }
                let d = (high as i64).wrapping_sub(low as i64);
                ((high + low - 1.0) / 2.0, d.wrapping_mul(d).wrapping_sub(1) as f64 / 12.0)
            }
        })
    }
}

/// `np.clip(v, 0, 1)`, NaN kept.
fn clip(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// Python's `min` of numbers: the first, replaced by each later one below it (so NaN first stays).
fn py_min(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut values = values.into_iter();
    let mut best = values.next().unwrap_or(f64::NAN);
    for v in values {
        if v < best {
            best = v;
        }
    }
    best
}

/// Python's `max` of numbers, as [`py_min`].
fn py_max(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut values = values.into_iter();
    let mut best = values.next().unwrap_or(f64::NAN);
    for v in values {
        if v > best {
            best = v;
        }
    }
    best
}

/// `span(name, f)`: from the 0.01% to the 99.99% point, or to the end of the support where it is close.
fn span(f: Frozen) -> (f64, f64) {
    let (mut lo, mut hi) = (f.ppf(0.0001), f.ppf(0.9999));
    let (low_end, high_end) = f.support();
    if low_end.is_finite() && (lo - low_end) <= 0.05 * (hi - lo) {
        lo = low_end;
    }
    if high_end.is_finite() && (high_end - hi) <= 0.05 * (hi - lo) {
        hi = high_end;
    }
    (lo, hi)
}

/// A cut by probability: the x with this tail probability.
type Cut = Box<dyn Fn(f64) -> f64>;

/// `area(f, is_discrete)`: the shaded cuts and probabilities. For counts, a tail includes its cut:
/// P(X ≤ x) on the left, P(X ≥ x) on the right; by probability, each tail is the largest that does
/// not exceed its share.
fn area(f: Frozen, is_discrete: bool, shade: &ShadeInput) -> Result<Shaded, EngineError> {
    let (by, place) = (shade.by.as_str(), shade.area.as_str());
    let value = |i: usize| shade.values.get(i).copied().ok_or_else(|| EngineError::new("The shaded area needs more values."));
    let floor = |x: f64| if x.is_finite() { Ok(x.floor()) } else { Err(EngineError::new("A cut is not finite.")) };
    let ceil = |x: f64| if x.is_finite() { Ok(x.ceil()) } else { Err(EngineError::new("A cut is not finite.")) };
    let left = |x: f64| -> Result<f64, EngineError> { Ok(if is_discrete { f.cdf(floor(x)?) } else { f.cdf(x) }) };
    let right = |x: f64| -> Result<f64, EngineError> { Ok(if is_discrete { f.sf(ceil(x)? - 1.0) } else { f.sf(x) }) };
    if !matches!(place, "right" | "left" | "both" | "middle") {
        return Err(EngineError::new(format!("There is no {place} area.")));
    }
    let cuts: Vec<f64> = if by == "probability" {
        let p = value(0)?;
        let (left_cut, right_cut): (Cut, Cut) = if is_discrete {
            let (lowest, highest) = f.support();
            let start = py_max([lowest, floor(f.ppf(1e-12))? - 1.0]);
            let last = py_min([highest, ceil(f.isf(1e-12))? + 1.0]);
            // np.arange(start, last + 1) holds the candidates; P(X ≤ k) rises and P(X ≥ k) falls
            // along them, so each cut is found by halving rather than by computing them all.
            let has_candidates = start <= last;
            (
                // The last k with P(X ≤ k) within its share, else the first − 1.
                Box::new(move |q: f64| {
                    if !has_candidates {
                        return f64::NAN;
                    }
                    // NaN counts as past the share, as Python's comparison found it.
                    let within = |k: f64| f.cdf(k) <= q * (1.0 + 1e-12);
                    let over = smallest(|k| !within(k), start, start, last);
                    if over.is_nan() { last } else { over - 1.0 }
                }),
                // The first k with P(X ≥ k) within its share, else the last + 1.
                Box::new(move |q: f64| {
                    if !has_candidates {
                        return f64::NAN;
                    }
                    let within = smallest(|k| f.sf(k - 1.0) <= q * (1.0 + 1e-12), last, start, last);
                    if within.is_nan() { last + 1.0 } else { within }
                }),
            )
        } else {
            (Box::new(move |q| f.ppf(q)), Box::new(move |q| f.isf(q)))
        };
        let one = if is_discrete { 1.0 } else { 0.0 };
        match place {
            "right" => vec![right_cut(p)],
            "left" => vec![left_cut(p)],
            "both" => vec![left_cut(p / 2.0), right_cut(p / 2.0)],
            _ => {
                let tail = (1.0 - p) / 2.0;
                vec![left_cut(tail) + one, right_cut(tail) - one]
            }
        }
    } else {
        shade.values.clone()
    };
    let cut = |i: usize| cuts.get(i).copied().ok_or_else(|| EngineError::new("The shaded area needs more values."));
    let pieces = match place {
        "right" => vec![right(cut(0)?)?],
        "left" => vec![left(cut(0)?)?],
        "both" => vec![left(cut(0)?)?, right(cut(1)?)?],
        _ => {
            let below = if is_discrete { f.cdf(ceil(cut(0)?)? - 1.0) } else { f.cdf(cut(0)?) };
            let piece = left(cut(1)?)? - below;
            // Python's max(0.0, piece): 0.0 unless piece is above it (NaN gives 0.0).
            vec![if piece > 0.0 { piece } else { 0.0 }]
        }
    };
    Ok(Shaded { probability: py_fsum(&pieces)?, cuts, pieces })
}

fn curve(distribution: &PlotDistribution, f: Frozen, counts: &[f64], points: &[f64]) -> Result<Curve, EngineError> {
    let discrete = matches!(f, Frozen::Discrete(_));
    let x = if discrete { counts.to_vec() } else { points.to_vec() };
    if x.iter().any(|&v| f.density_raises(v)) {
        return Err(EngineError::new("OverflowError: Boost's beta density overflows at a subnormal x."));
    }
    let y = x.iter().map(|&v| f.density(v)).collect();
    let (mean, var) = f.stats()?;
    if var.is_finite() && var < 0.0 {
        return Err(EngineError::new("The variance is negative (math.sqrt raises)."));
    }
    Ok(Curve { name: distribution.name.clone(), parameters: distribution.parameters.clone(), discrete, x, y, mean, sd: var.sqrt() })
}

/// The distribution plot of these distributions, with the first one's area shaded if asked.
pub fn distribution_plot(input: &DistributionPlotInput) -> Result<DistributionPlotOutput, EngineError> {
    let dists = input.distributions.iter().map(|d| Frozen::new(&d.name, &d.parameters)).collect::<Result<Vec<_>, _>>()?;
    if dists.is_empty() {
        return Err(EngineError::new("There is no distribution to plot."));
    }
    let spans: Vec<(f64, f64)> = dists.iter().map(|&f| span(f)).collect();
    let (mut lo, mut hi) = (py_min(spans.iter().map(|s| s.0)), py_max(spans.iter().map(|s| s.1)));

    let shaded = match &input.shade {
        Some(shade) => Some(area(dists[0], matches!(dists[0], Frozen::Discrete(_)), shade)?),
        None => None,
    };
    if let Some(shaded) = &shaded {
        // Keep the cuts in view.
        let finite: Vec<f64> = shaded.cuts.iter().copied().filter(|c| c.is_finite()).collect();
        lo = py_min(std::iter::once(lo).chain(finite.iter().copied()));
        hi = py_max(std::iter::once(hi).chain(finite.iter().copied()));
    }
    if !lo.is_finite() || !hi.is_finite() {
        return Err(EngineError::new("The plot's range is not finite (math.floor raises)."));
    }

    // Counts at every whole number (thinned to at most about 2000 when the range is wide); densities
    // at 401 points, plus the cuts and the ends of any bounded support, so sharp edges are drawn upright.
    let (first, last) = (lo.floor(), hi.ceil());
    let step = 1f64.max(((last - first + 1.0) / 2000.0).ceil());
    let length = ((last + 1.0 - first) / step).ceil().max(0.0) as usize;
    let counts: Vec<f64> = (0..length).map(|i| first + i as f64 * step).collect();
    let mut points = numpy_linspace(lo, hi, 401);
    if let Some(shaded) = &shaded {
        points.extend(shaded.cuts.iter().copied().filter(|&c| lo <= c && c <= hi));
    }
    for f in &dists {
        let (a, b) = f.support();
        for end in [a, b] {
            if lo < end && end < hi {
                points.extend([end, end.next_down(), end.next_up()]);
            }
        }
    }
    // np.unique: sorted, each value once.
    sort_floats(&mut points);
    points.dedup_by(|a, b| a == b);

    let curves = input.distributions.iter().zip(&dists).map(|(d, &f)| curve(d, f, &counts, &points)).collect::<Result<Vec<_>, _>>()?;
    Ok(DistributionPlotOutput { curves, shade: shaded })
}

/// `np.linspace(lo, hi, num)`, with its rule for a step that is 0 (equal or nearly equal ends):
/// (i/div)·delta + start.
fn numpy_linspace(lo: f64, hi: f64, num: usize) -> Vec<f64> {
    let div = (num - 1) as f64;
    let delta = hi - lo;
    if delta / div == 0.0 {
        let mut out: Vec<f64> = (0..num).map(|i| i as f64 / div * delta + lo).collect();
        out[num - 1] = hi;
        return out;
    }
    linspace(lo, hi, num)
}
