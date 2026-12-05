//! The distributions that Calc › Probability distributions, Calc › Random data and Graph ›
//! Distribution plot offer: their parameters, which values each accepts, and how to compute and
//! sample them. A translation of v1's src/data/distributionCatalog.ts.
//!
//! Samplers: the normal by Marsaglia's polar method; the lognormal from it; the exponential,
//! Weibull, uniform and integer distributions by inversion; the gamma by Marsaglia and Tsang's
//! method (ACM TOMS 26, 2000), with the beta, chi-square, t and F built from gamma and normal
//! values; the binomial and Poisson by inversion, searching from the mode with the probability
//! recurrences. Each sampler takes the generator at every draw, where v1's closures held it, so
//! samplers that share one (the beta's two gammas) draw from it in the same order.

use crate::distributions::*;
use crate::random::Random;

/// The distributions, in v1's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistributionId {
    Normal,
    Lognormal,
    Exponential,
    Weibull,
    Gamma,
    Beta,
    Uniform,
    T,
    Chisquare,
    F,
    Binomial,
    Poisson,
    Integer,
}

pub const DISTRIBUTION_IDS: [DistributionId; 13] = {
    use DistributionId::*;
    [Normal, Lognormal, Exponential, Weibull, Gamma, Beta, Uniform, T, Chisquare, F, Binomial, Poisson, Integer]
};

impl DistributionId {
    /// The id v1 stores in project files and recipes.
    pub fn as_str(self) -> &'static str {
        use DistributionId::*;
        match self {
            Normal => "normal",
            Lognormal => "lognormal",
            Exponential => "exponential",
            Weibull => "weibull",
            Gamma => "gamma",
            Beta => "beta",
            Uniform => "uniform",
            T => "t",
            Chisquare => "chisquare",
            F => "f",
            Binomial => "binomial",
            Poisson => "poisson",
            Integer => "integer",
        }
    }

    pub fn parse(id: &str) -> Option<DistributionId> {
        DISTRIBUTION_IDS.into_iter().find(|known| known.as_str() == id)
    }

    pub fn spec(self) -> &'static DistributionSpec {
        &DISTRIBUTIONS[self as usize]
    }
}

/// Which values a parameter accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterKind {
    Real,
    Positive,
    Probability,
    Count,
    Whole,
}

#[derive(Debug)]
pub struct ParameterSpec {
    pub id: &'static str,
    pub kind: ParameterKind,
    pub default: f64,
}

#[derive(Debug)]
pub struct DistributionSpec {
    pub id: DistributionId,
    /// Takes whole-number values only.
    pub discrete: bool,
    pub params: &'static [ParameterSpec],
}

const fn param(id: &'static str, kind: ParameterKind, default: f64) -> ParameterSpec {
    ParameterSpec { id, kind, default }
}

/// A function that draws one value each call from the generator it is given.
pub type Sampler = Box<dyn FnMut(&mut dyn Random) -> f64>;

// ---- Samplers ------------------------------------------------------------------------

/// Standard normal values, two at a time by Marsaglia's polar method.
fn normal_sampler() -> impl FnMut(&mut dyn Random) -> f64 {
    let mut spare: Option<f64> = None;
    move |random| {
        if let Some(value) = spare.take() {
            return value;
        }
        loop {
            let u = 2.0 * random.next() - 1.0;
            let v = 2.0 * random.next() - 1.0;
            let s = u * u + v * v;
            if s > 0.0 && s < 1.0 {
                let factor = ((-2.0 * s.ln()) / s).sqrt();
                spare = Some(v * factor);
                return u * factor;
            }
        }
    }
}

/// Gamma values with scale 1 (Marsaglia and Tsang; below shape 1, boosted by U^(1/shape)).
fn gamma_sampler(shape: f64) -> impl FnMut(&mut dyn Random) -> f64 {
    let mut normal = normal_sampler();
    let boosted = shape < 1.0;
    let d = (if boosted { shape + 1.0 } else { shape }) - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    move |random| {
        let value;
        loop {
            let mut x;
            let mut v;
            loop {
                x = normal(random);
                v = 1.0 + c * x;
                // v1's `do … while (v <= 0)`, which a NaN also ends.
                if v > 0.0 || v.is_nan() {
                    break;
                }
            }
            v = v * v * v;
            let u = random.next();
            let x2 = x * x;
            if u < 1.0 - 0.0331 * x2 * x2 || u.ln() < 0.5 * x2 + d * (1.0 - v + v.ln()) {
                value = d * v;
                break;
            }
        }
        if boosted { value * js_pow(random.next(), 1.0 / shape) } else { value }
    }
}

/// Inversion for a discrete distribution: from the mode, walk down or up with the ratio of
/// neighbouring probabilities until the cumulative probability passes u.
#[allow(clippy::too_many_arguments, reason = "v1's signature, kept for the side-by-side reading")]
fn discrete_sampler(
    mode: f64,
    pmf: f64,
    cdf: f64,
    low: f64,
    high: f64,
    up: impl Fn(f64) -> f64 + 'static,
    down: impl Fn(f64) -> f64 + 'static,
) -> Option<Sampler> {
    // Without the probabilities at the mode, the walk would draw wrong values, or never end.
    if !(pmf > 0.0 && (0.0..=1.0).contains(&cdf)) {
        return None;
    }
    Some(Box::new(move |random| {
        let u = random.next();
        let (mut k, mut p, mut f) = (mode, pmf, cdf);
        if u <= f {
            // Smallest k with F(k) ≥ u: step down while F(k − 1) = F(k) − p(k) still reaches u.
            while k > low && f - p >= u && p > 0.0 {
                f -= p;
                p *= down(k);
                k -= 1.0;
            }
            return k;
        }
        while f < u && k < high {
            p *= up(k);
            f += p;
            k += 1.0;
            if p == 0.0 && k > mode {
                break;
            }
        }
        k
    }))
}

// ---- The catalog ---------------------------------------------------------------------

use DistributionId as D;
use ParameterKind::*;

static DISTRIBUTIONS: [DistributionSpec; 13] = [
    DistributionSpec { id: D::Normal, discrete: false, params: &[param("mean", Real, 0.0), param("sd", Positive, 1.0)] },
    DistributionSpec {
        id: D::Lognormal,
        discrete: false,
        params: &[param("location", Real, 0.0), param("scale", Positive, 1.0), param("threshold", Real, 0.0)],
    },
    DistributionSpec { id: D::Exponential, discrete: false, params: &[param("scale", Positive, 1.0), param("threshold", Real, 0.0)] },
    DistributionSpec {
        id: D::Weibull,
        discrete: false,
        params: &[param("shape", Positive, 2.0), param("scale", Positive, 1.0), param("threshold", Real, 0.0)],
    },
    DistributionSpec {
        id: D::Gamma,
        discrete: false,
        params: &[param("shape", Positive, 2.0), param("scale", Positive, 1.0), param("threshold", Real, 0.0)],
    },
    DistributionSpec { id: D::Beta, discrete: false, params: &[param("a", Positive, 2.0), param("b", Positive, 2.0)] },
    DistributionSpec { id: D::Uniform, discrete: false, params: &[param("lower", Real, 0.0), param("upper", Real, 1.0)] },
    DistributionSpec { id: D::T, discrete: false, params: &[param("df", Positive, 10.0)] },
    DistributionSpec { id: D::Chisquare, discrete: false, params: &[param("df", Positive, 5.0)] },
    DistributionSpec { id: D::F, discrete: false, params: &[param("df1", Positive, 5.0), param("df2", Positive, 10.0)] },
    DistributionSpec { id: D::Binomial, discrete: true, params: &[param("trials", Count, 10.0), param("probability", Probability, 0.5)] },
    DistributionSpec { id: D::Poisson, discrete: true, params: &[param("mean", Positive, 1.0)] },
    DistributionSpec { id: D::Integer, discrete: true, params: &[param("minimum", Whole, 1.0), param("maximum", Whole, 6.0)] },
];

impl DistributionSpec {
    /// Checks between parameters, such as lower below upper; each parameter's own kind is checked
    /// first.
    fn consistent(&self, v: &[f64]) -> bool {
        match self.id {
            D::Uniform => v[0] < v[1] && (v[1] - v[0]).is_finite(),
            D::Integer => v[0] <= v[1],
            _ => true,
        }
    }

    /// Density (continuous) or probability of exactly x (discrete); none where undefined, such as
    /// an infinite density.
    pub fn pdf(&self, x: f64, v: &[f64]) -> Option<f64> {
        if v.len() < self.params.len() {
            return None;
        }
        match self.id {
            D::Normal => normal_pdf(x, v[0], v[1]),
            D::Lognormal => lognormal_pdf(x, v[0], v[1], v[2]),
            D::Exponential => exponential_pdf(x, v[0], v[1]),
            D::Weibull => weibull_pdf(x, v[0], v[1], v[2]),
            D::Gamma => gamma_pdf(x, v[0], v[1], v[2]),
            D::Beta => beta_pdf(x, v[0], v[1]),
            D::Uniform => uniform_pdf(x, v[0], v[1]),
            D::T => t_pdf(x, v[0]),
            D::Chisquare => chi_square_pdf(x, v[0]),
            D::F => f_pdf(x, v[0], v[1]),
            D::Binomial => binomial_pdf(x, v[0], v[1]),
            D::Poisson => poisson_pdf(x, v[0]),
            D::Integer => integer_pdf(x, v[0], v[1]),
        }
    }

    pub fn cdf(&self, x: f64, v: &[f64]) -> Option<f64> {
        if v.len() < self.params.len() {
            return None;
        }
        match self.id {
            D::Normal => normal_cdf(x, v[0], v[1]),
            D::Lognormal => lognormal_cdf(x, v[0], v[1], v[2]),
            D::Exponential => exponential_cdf(x, v[0], v[1]),
            D::Weibull => weibull_cdf(x, v[0], v[1], v[2]),
            D::Gamma => gamma_cdf(x, v[0], v[1], v[2]),
            D::Beta => beta_cdf(x, v[0], v[1]),
            D::Uniform => uniform_cdf(x, v[0], v[1]),
            D::T => t_cdf(x, v[0]),
            D::Chisquare => chi_square_cdf(x, v[0]),
            D::F => f_cdf(x, v[0], v[1]),
            D::Binomial => binomial_cdf(x, v[0], v[1]),
            D::Poisson => poisson_cdf(x, v[0]),
            D::Integer => integer_cdf(x, v[0], v[1]),
        }
    }

    /// The value with this lower-tail probability; for discrete distributions the smallest x with
    /// P(X ≤ x) ≥ p.
    pub fn inv(&self, p: f64, v: &[f64]) -> Option<f64> {
        if v.len() < self.params.len() {
            return None;
        }
        match self.id {
            D::Normal => normal_inv(p, v[0], v[1]),
            D::Lognormal => lognormal_inv(p, v[0], v[1], v[2]),
            D::Exponential => exponential_inv(p, v[0], v[1]),
            D::Weibull => weibull_inv(p, v[0], v[1], v[2]),
            D::Gamma => gamma_inv(p, v[0], v[1], v[2]),
            D::Beta => beta_inv(p, v[0], v[1]),
            D::Uniform => uniform_inv(p, v[0], v[1]),
            D::T => t_inv(p, v[0]),
            D::Chisquare => chi_square_inv(p, v[0]),
            D::F => f_inv(p, v[0], v[1]),
            D::Binomial => binomial_inv(p, v[0], v[1]),
            D::Poisson => poisson_inv(p, v[0]),
            D::Integer => integer_inv(p, v[0], v[1]),
        }
    }

    /// A function that draws one value each call, for valid parameters; none for parameters too
    /// large to sample faithfully (a Poisson mean of 10⁹, whose cumulative probability cannot be
    /// computed), or too few of them.
    pub fn sampler(&self, v: &[f64]) -> Option<Sampler> {
        if v.len() < self.params.len() {
            return None;
        }
        Some(match self.id {
            D::Normal => {
                let (m, s) = (v[0], v[1]);
                let mut z = normal_sampler();
                Box::new(move |random| m + s * z(random))
            }
            D::Lognormal => {
                let (l, s, t) = (v[0], v[1], v[2]);
                let mut z = normal_sampler();
                Box::new(move |random| t + (l + s * z(random)).exp())
            }
            D::Exponential => {
                let (s, t) = (v[0], v[1]);
                Box::new(move |random| t - s * random.next().ln())
            }
            D::Weibull => {
                let (k, s, t) = (v[0], v[1], v[2]);
                Box::new(move |random| t + s * js_pow(-random.next().ln(), 1.0 / k))
            }
            D::Gamma => {
                let (k, s, t) = (v[0], v[1], v[2]);
                let mut g = gamma_sampler(k);
                Box::new(move |random| t + s * g(random))
            }
            D::Beta => {
                let (mut x, mut y) = (gamma_sampler(v[0]), gamma_sampler(v[1]));
                Box::new(move |random| {
                    let gx = x(random);
                    gx / (gx + y(random))
                })
            }
            D::Uniform => {
                let (a, b) = (v[0], v[1]);
                Box::new(move |random| a + random.next() * (b - a))
            }
            D::T => {
                let df = v[0];
                let mut z = normal_sampler();
                let mut g = gamma_sampler(df / 2.0);
                Box::new(move |random| z(random) / ((2.0 * g(random)) / df).sqrt())
            }
            D::Chisquare => {
                let mut g = gamma_sampler(v[0] / 2.0);
                Box::new(move |random| 2.0 * g(random))
            }
            D::F => {
                let (a, b) = (v[0], v[1]);
                let (mut x, mut y) = (gamma_sampler(a / 2.0), gamma_sampler(b / 2.0));
                Box::new(move |random| x(random) / a / (y(random) / b))
            }
            D::Binomial => {
                let (n, p) = (v[0], v[1]);
                if p == 0.0 {
                    return Some(Box::new(|_| 0.0));
                }
                if p == 1.0 {
                    return Some(Box::new(move |_| n));
                }
                let mode = ((n + 1.0) * p).floor().min(n);
                let odds = p / (1.0 - p);
                return discrete_sampler(
                    mode,
                    binomial_pdf(mode, n, p).unwrap_or(f64::NAN),
                    binomial_cdf(mode, n, p).unwrap_or(f64::NAN),
                    0.0,
                    n,
                    move |k| ((n - k) / (k + 1.0)) * odds,
                    move |k| k / (n - k + 1.0) / odds,
                );
            }
            D::Poisson => {
                let m = v[0];
                let mode = m.floor();
                return discrete_sampler(
                    mode,
                    poisson_pdf(mode, m).unwrap_or(f64::NAN),
                    poisson_cdf(mode, m).unwrap_or(f64::NAN),
                    0.0,
                    f64::INFINITY,
                    move |k| m / (k + 1.0),
                    move |k| k / m,
                );
            }
            D::Integer => {
                let (a, b) = (v[0], v[1]);
                Box::new(move |random| a + (random.next() * (b - a + 1.0)).floor())
            }
        })
    }
}

/// Whether a value suits a parameter of this kind.
pub fn parameter_accepts(kind: ParameterKind, value: f64) -> bool {
    let safe_integer = value.is_finite() && value.fract() == 0.0 && value.abs() <= 9007199254740991.0;
    match kind {
        Real => value.is_finite(),
        Positive => value > 0.0 && value.is_finite(),
        Probability => (0.0..=1.0).contains(&value),
        Count => safe_integer && value >= 0.0,
        Whole => safe_integer,
    }
}

/// Whether every parameter is in range, each on its own and together.
pub fn valid_parameters(spec: &DistributionSpec, values: &[f64]) -> bool {
    values.len() == spec.params.len()
        && spec.params.iter().zip(values).all(|(p, &value)| parameter_accepts(p.kind, value))
        && spec.consistent(values)
}

/// `count` values drawn from the distribution, or none for invalid parameters or ones too large to sample.
pub fn random_values(spec: &DistributionSpec, values: &[f64], random: &mut dyn Random, count: usize) -> Option<Vec<f64>> {
    if !valid_parameters(spec, values) {
        return None;
    }
    let mut draw = spec.sampler(values)?;
    Some((0..count).map(|_| draw(random)).collect())
}
