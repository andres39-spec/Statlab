//! Stat › Power and Sample Size for the tests. The Show-code Python works out power, sample sizes
//! or effects as the Rust engine does (statlab-engine's `power.rs`), step for step: the same power
//! functions with SciPy's distributions (noncentral t and F among them), the same doubling and
//! halving for a sample size, and SciPy's brentq, which the engine follows step for step, for an
//! effect; and the power curves. Also the engine's input, and the reader that turns the engine's
//! output into a "test" result with a plot of the curves.

use serde_json::{Value, json};
use statlab_data::js;

use super::basic_tests::{glossary, m, num, p, table};
use super::{Built, PythonScript, fill};

/// The settings of a power calculation as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct PowerSettings {
    /// The command's name after `stat.power.`.
    pub test: String,
    pub sizes: Vec<f64>,
    /// The differences, comparison proportions, ratios or largest differences.
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
    /// `less`, `not-equal` or `greater` (none for one-way ANOVA).
    pub alternative: String,
    pub alpha: f64,
    pub sigma: Option<f64>,
    /// The hypothesized proportion (1 proportion) or the baseline (2 proportions).
    pub hypothesized: Option<f64>,
    /// `stdev` or `variance`, for the ratios of variances.
    pub scale: String,
    /// `f` or `levene`, for 2 variances.
    pub method: String,
    pub levels: Option<f64>,
}

fn title(test: &str) -> &'static str {
    match test {
        "one-z" => "Power and sample size for a 1-sample Z test",
        "one-t" => "Power and sample size for a 1-sample t test",
        "two-t" => "Power and sample size for a 2-sample t test",
        "paired-t" => "Power and sample size for a paired t test",
        "one-proportion" => "Power and sample size for a test of 1 proportion",
        "two-proportions" => "Power and sample size for a test of 2 proportions",
        "one-variance" => "Power and sample size for a test of 1 variance",
        "two-variances" => "Power and sample size for a test of 2 variances",
        _ => "Power and sample size for one-way ANOVA",
    }
}

/// What the effects are, as the Python's comment names them.
fn effect_words(test: &str) -> &'static str {
    match test {
        "one-proportion" | "two-proportions" => "the comparison proportions",
        "one-variance" | "two-variances" => "the ratios",
        "one-way" => "the largest differences between means",
        _ => "the differences",
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math
import sys

import numpy as np
from scipy import integrate, optimize, special, stats

# Two of the three lists are given and the empty one is worked out: the sample sizes, the effects
# (${effects}) and the power values.
sizes = ${sizes}
effects = ${effects_list}
powers = ${powers}
alternative = "${alternative}"
alpha = ${alpha}
"#;

const SIDES: &str = r#"
a = alpha / 2 if alternative == "not-equal" else alpha


def sides(upper, lower):
    """The power on the side the alternative gives, or on both."""
    if alternative == "greater":
        return upper()
    if alternative == "less":
        return lower()
    return upper() + lower()
"#;

const MEAN_FAR: &str = r#"

def far(n, target, upward):
    """An effect past which the power passes the target, by doubling from σ."""
    e = sigma if upward else -sigma
    for _ in range(60):
        if power(n, e) > target:
            break
        e *= 2
    return e


def curve_span(widest):
    reach = 1.5 * (widest if widest else sigma)
    return {"greater": (0.0, reach), "less": (-reach, 0.0)}.get(alternative, (-reach, reach))


def keep(e):
    return True
"#;

const Z: &str = r#"
# The 1-sample Z test: λ = δ√n/σ.
least, null, both_sides = 1, 0.0, False


def power(n, e):
    lam, z = e * math.sqrt(n) / sigma, stats.norm.isf(a)
    return sides(lambda: stats.norm.cdf(lam - z), lambda: stats.norm.cdf(-z - lam))
"#;

const T: &str = r#"
# ${what}: noncentral t with ν = ${nu} and λ = ${lam}. P(T > t) is the integral of
# f_ν(s)·Φ(λ − t·s) over the density of s = √(χ²_ν/ν), and P(T ≤ t) that of f_ν(s)·Φ(t·s − λ):
# each tail integrated on its own, with the integrand scaled by its peak, so that a tail of 1e-70
# keeps its digits (SciPy's nct.sf and nct.cdf give NaN or 0 far out).
least, null, both_sides = 2, 0.0, False
"#;

/// Noncentral t's tails, by quadrature in logarithms (shared with Sample size for tolerance
/// intervals).
pub(super) const NCT: &str = r#"SQRT_2PI = math.sqrt(2 * math.pi)


def stirling_error(a):
    """ln Γ(a + 1) − (a + ½)·ln a + a − ln √(2π)."""
    if a > 15:
        a2 = a * a
        return (1 / 12 - (1 / 360 - (1 / 1260 - (1 / 1680 - 1 / (1188 * a2)) / a2) / a2) / a2) / a
    return math.lgamma(a + 1) - (a + 0.5) * math.log(a) + a - math.log(SQRT_2PI)


def log_scale_density(u, nu):
    """ln of the density of s = √(χ²_ν/ν) at s = e^u, per unit of u."""
    a = nu / 2
    return math.log(2) + 0.5 * math.log(a) - math.log(SQRT_2PI) - stirling_error(a) - a * (math.expm1(2 * u) - 2 * u)


def scale_edge(a, height, sign):
    """The u on the side of 0 that sign gives where a·(e^(2u) − 1 − 2u) reaches height."""
    h = lambda u: a * (math.expm1(2 * u) - 2 * u) - height
    far = sign * 0.5
    while h(far) < 0:
        far *= 2
        if abs(far) > 1e6:
            return far
    return optimize.brentq(h, 0.0, far, xtol=1e-12, rtol=4 * np.finfo(float).eps, maxiter=200)


def nct_tail(t, nu, lam, upper):
    """P(T > t) (upper) or P(T ≤ t) for noncentral t."""
    inner = (lambda s: special.log_ndtr(lam - t * s)) if upper else (lambda s: special.log_ndtr(t * s - lam))
    if t == 0:
        return math.exp(inner(1.0))
    a = nu / 2
    height = 50 - max(inner(1.0), -745.0)
    lo, hi = scale_edge(a, height, -1), scale_edge(a, height, 1)
    log_g = lambda u: log_scale_density(u, nu) + inner(math.exp(u))
    grid = np.linspace(lo, hi, 401)
    logs = [log_g(u) for u in grid]
    peak = int(np.argmax(logs))
    top = logs[peak]
    value = integrate.quad(lambda u: math.exp(log_g(u) - top), lo, hi, points=[grid[peak]], epsabs=0, epsrel=1e-13, limit=1000)[0]
    return min(math.exp(top + math.log(value)), 1.0) if value > 0 else 0.0
"#;

const T_POWER: &str = r#"

def power(n, e):
    nu, lam = ${nu_code}, ${lam_code}
    t = stats.t.isf(a, nu)
    return sides(lambda: nct_tail(t, nu, lam, True), lambda: nct_tail(-t, nu, lam, False))
"#;

const PROPORTION_FAR: &str = r#"

def far(n, target, upward):
    """A proportion's own end, the last double before 1 or the smallest above 0."""
    return 1 - sys.float_info.epsilon / 2 if upward else sys.float_info.min


def curve_span(widest):
    return {"greater": (null, 1.0), "less": (0.0, null)}.get(alternative, (0.0, 1.0))


def keep(e):
    return 0 < e < 1
"#;

const ONE_P: &str = r#"
# The test of 1 proportion, by the normal approximation.
least, null, both_sides = 1, hypothesized, True


def power(n, e):
    s0, s1, z = math.sqrt(null * (1 - null) / n), math.sqrt(e * (1 - e) / n), stats.norm.isf(a)
    return sides(lambda: stats.norm.cdf((e - null - z * s0) / s1), lambda: stats.norm.cdf((null - e - z * s0) / s1))
"#;

const TWO_P: &str = r#"
# The test of 2 proportions, by the normal approximation: e is p₁, the baseline p₂.
least, null, both_sides = 1, baseline, True


def power(n, e):
    pc = (e + baseline) / 2
    sc = math.sqrt(2 * pc * (1 - pc) / n)
    s = math.sqrt(baseline * (1 - baseline) / n + e * (1 - e) / n)
    d, z = e - baseline, stats.norm.isf(a)
    return sides(lambda: stats.norm.cdf((d - z * sc) / s), lambda: stats.norm.cdf((-d - z * sc) / s))
"#;

const RATIO_FAR: &str = r#"

def far(n, target, upward):
    """A ratio past which the power passes the target, by doubling (or halving) from 1."""
    e, step = (2.0, 2.0) if upward else (0.5, 0.5)
    for _ in range(60):
        if power(n, e) > target:
            break
        e *= step
    return e


def curve_span(widest):
    top = max(1.5 * (widest if widest is not None else 1.0), 1.5)
    return {"greater": (1.0, top), "less": (0.0, 1.0)}.get(alternative, (0.0, top))


def keep(e):
    return e > 0
"#;

const ONE_V: &str = r#"
# The chi-square test of 1 variance, with the variance ratio v = σ²/σ₀².
least, null, both_sides = 2, 1.0, True


def power(n, e):
    v, k = (e * e if scale == "stdev" else e), n - 1
    return sides(lambda: stats.chi2.sf(stats.chi2.isf(a, k) / v, k), lambda: stats.chi2.cdf(stats.chi2.ppf(a, k) / v, k))
"#;

const TWO_F: &str = r#"
# The F test of 2 variances, with the variance ratio v = σ₁²/σ₂² and n in each sample.
least, null, both_sides = 2, 1.0, True


def power(n, e):
    v, k = (e * e if scale == "stdev" else e), n - 1
    return sides(lambda: stats.f.sf(stats.f.isf(a, k, k) / v, k, k), lambda: stats.f.cdf(stats.f.ppf(a, k, k) / v, k, k))
"#;

const LEVENE: &str = r#"
# Levene's test of 2 variances by its normal approximation, with ρ = σ₁/σ₂ and n in each sample.
least, null, both_sides = 2, 1.0, True


def power(n, e):
    rho = e if scale == "stdev" else math.sqrt(e)
    c = math.sqrt(math.pi / 2 - 1)
    w = c * math.sqrt((rho * rho + 1) / n)
    t = stats.t.isf(a, 2 * n - 2)
    shift = (rho - 1) / w
    return sides(lambda: stats.norm.cdf(shift - t), lambda: stats.norm.cdf(-t - shift))
"#;

const ANOVA: &str = r#"
# One-way ANOVA: noncentral F with λ = n·D²/(2σ²), the means least favourable for a largest
# difference D (two means D apart, the rest midway), n in each level.
least, null, both_sides = 2, 0.0, False



SQRT_2PI = math.sqrt(2 * math.pi)


def stirling_error(a):
    """ln Γ(a + 1) − (a + ½)·ln a + a − ln √(2π)."""
    if a > 15:
        a2 = a * a
        return (1 / 12 - (1 / 360 - (1 / 1260 - (1 / 1680 - 1 / (1188 * a2)) / a2) / a2) / a2) / a
    return math.lgamma(a + 1) - (a + 0.5) * math.log(a) + a - math.log(SQRT_2PI)


def deviance(x, m):
    """x·ln(x/m) + m − x, by its series where x is close to m and the closed form would cancel."""
    if abs(x - m) < 0.1 * (x + m):
        v = (x - m) / (x + m)
        s = (x - m) * v
        if abs(s) < sys.float_info.min:
            return s
        ej, v = 2 * x * v, v * v
        for j in range(1, 1000):
            ej *= v
            following = s + ej / (2 * j + 1)
            if following == s:
                return following
            s = following
    return x * math.log(x / m) + m - x


def poisson_pmf(j, mu):
    """P(J = j) for J Poisson of mean mu, by Loader's saddle-point method (stats.poisson.pmf loses
    about 1e-16·j·ln mu of itself at large j)."""
    if j == 0:
        return math.exp(-mu)
    return math.exp(-stirling_error(j) - deviance(j, mu)) / math.sqrt(2 * math.pi * j)


def ncf_sf(x, d1, d2, lam):
    """P(F > x) for noncentral F: the Poisson mixture of central F tails, Σ P(J = j)·(1 − I_y(d₁/2 + j,
    d₂/2)) with J Poisson of mean λ/2, summed outward from the weights' mode until the terms stop
    mattering (SciPy's ncf.sf is not used: it gives −0.95 at λ = 0)."""
    y_complement = d2 / (d1 * x + d2)
    tail = lambda j: special.betainc(d2 / 2, d1 / 2 + j, y_complement)
    mu = lam / 2
    if mu == 0:
        return tail(0)
    terms, total = [], 0.0
    j = math.floor(mu)
    mode = j
    while True:
        weight, q = poisson_pmf(j, mu), tail(j)
        if q >= 1:
            # The rest are the weights' own upper tail, P(J ≥ j).
            rest = 1.0 if j == 0 else special.gammainc(j, mu)
            terms.append(rest)
            total += rest
            break
        terms.append(weight * q)
        total += weight * q
        if weight <= 1e-18 * total or weight == 0:
            break
        j += 1
    j = mode - 1
    while j >= 0:
        weight = poisson_pmf(j, mu)
        if weight <= 1e-18 * total or weight == 0:
            break
        terms.append(weight * tail(j))
        total += terms[-1]
        if terms[-1] <= 1e-18 * total:
            break
        j -= 1
    return min(math.fsum(terms), 1.0)


def power(n, e):
    d1, d2 = levels - 1, levels * (n - 1)
    lam = n * e * e / (2 * sigma * sigma)
    return ncf_sf(stats.f.isf(alpha, d1, d2), d1, d2, lam)
"#;

const ANOVA_SPAN: &str = r#"

def curve_span(widest):
    return (0.0, 1.5 * (widest if widest else sigma))
"#;

const CHECKS: &str = r#"

# The checks the engine makes before it starts.
if not 0 < alpha < 1:
    raise ValueError("The significance level must be between 0 and 1.")
if sum(1 for values in (sizes, effects, powers) if values) != 2:
    raise ValueError("Give values for two of sample sizes, effects and power values, and leave the third empty.")
if not all(math.isfinite(n) and least <= n <= 10**9 and n == int(n) for n in sizes):
    raise ValueError(f"Each sample size must be a whole number from {least} to 1,000,000,000.")
if not all(0 < target < 1 for target in powers):
    raise ValueError("Each power value must be between 0 and 1.")
if not all(math.isfinite(e) and effect_ok(e) for e in effects):
    raise ValueError("${effect_message}")
"#;

const SEARCH: &str = r#"

def size_for(e, target):
    """The smallest sample size whose power reaches the target: doubling, then halving the gap."""
    reaches = lambda n: power(n, e) >= target
    low = least
    if reaches(low):
        return low
    high = low
    while True:
        high = min(2 * high, 10**9)
        if reaches(high):
            break
        if high >= 10**9:
            return None
        low = high
    while high - low > 1:
        middle = (low + high) // 2
        if reaches(middle):
            high = middle
        else:
            low = middle
    return high


def effect_on(n, target, upward):
    """Where the power is the target, between the null value and a far end, by brentq."""
    g = lambda e: power(n, e) - target
    end = far(n, target, upward)
    if not (g(null) < 0 and g(end) > 0):
        return None
    return optimize.brentq(g, null, end, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=200)


def effects_for(n, target):
    """The effect on the alternative's side, or for a two-sided test of proportions or variances
    one on each side (lower first)."""
    if alternative == "less":
        return [effect_on(n, target, False)]
    if alternative == "not-equal" and both_sides:
        found = [e for e in (effect_on(n, target, False), effect_on(n, target, True)) if e is not None]
        return found or [None]
    return [effect_on(n, target, True)]


rows = []
if not powers:
    solve = "power"
    for n in sizes:
        for e in effects:
            rows.append({"size": n, "effect": e, "target": None, "power": float(power(n, e))})
elif not sizes:
    solve = "size"
    for e in effects:
        for target in powers:
            n = size_for(e, target)
            rows.append({"size": n, "effect": e, "target": target, "power": None if n is None else float(power(n, e))})
else:
    solve = "effect"
    for n in sizes:
        for target in powers:
            for e in effects_for(n, target):
                rows.append({"size": n, "effect": None if e is None else float(e), "target": None, "power": target})

# The power curves: for each sample size (the first ten), the power at 101 effects.
widest = max((abs(row["effect"]) for row in rows if row["effect"] is not None), default=None)
lo, hi = curve_span(widest)
grid = [e for e in (lo if i == 0 else hi if i == 100 else (lo * (100 - i) + hi * i) / 100 for i in range(101)) if keep(e)]
curve_sizes = []
for row in rows:
    if row["size"] is not None and row["size"] not in curve_sizes and len(curve_sizes) < 10:
        curve_sizes.append(row["size"])
curves = [{"size": n, "effects": grid, "powers": [float(power(n, e)) for e in grid]} for n in curve_sizes]

result = {"solve": solve, "rows": rows, "curves": curves}
for row in rows:
    print(f"size {row['size']}, effect {row['effect']}, target {row['target']}, power {row['power']}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// A power calculation: its Python, its meta and the engine's input.
pub fn power_script(settings: &PowerSettings) -> Result<Built, String> {
    let test = settings.test.as_str();
    let anova = test == "one-way";
    let alternative = if anova { "greater" } else { settings.alternative.as_str() };
    let mut code = fill(
        HEADER,
        &[
            ("title", title(test)),
            ("effects", effect_words(test)),
            ("sizes", &py_list(&settings.sizes)),
            ("effects_list", &py_list(&settings.effects)),
            ("powers", &py_list(&settings.powers)),
            ("alternative", alternative),
            ("alpha", &js::number_to_string(settings.alpha)),
        ],
    );
    let mut input = json!({
        "sizes": settings.sizes, "effects": settings.effects, "powers": settings.powers, "alpha": settings.alpha,
    });
    if !anova {
        input["alternative"] = json!(alternative);
    }
    match test {
        "one-z" | "one-t" | "paired-t" | "two-t" | "one-way" => {
            code.push_str(&format!("sigma = {}\n", py_number(settings.sigma)));
            input["sigma"] = json!(settings.sigma);
        }
        "one-proportion" => {
            code.push_str(&format!("hypothesized = {}\n", py_number(settings.hypothesized)));
            input["hypothesized"] = json!(settings.hypothesized);
        }
        "two-proportions" => {
            code.push_str(&format!("baseline = {}\n", py_number(settings.hypothesized)));
            input["hypothesized"] = json!(settings.hypothesized);
        }
        _ => {
            code.push_str(&format!("scale = \"{}\"  # the ratios are of standard deviations (\"stdev\") or variances\n", settings.scale));
            input["scale"] = json!(settings.scale);
        }
    }
    if anova {
        code.push_str(&format!("levels = {}\n", py_number(settings.levels)));
        input["levels"] = json!(settings.levels);
    }
    if test == "two-variances" {
        input["method"] = json!(settings.method);
    }
    let (effect_ok, effect_message, model_check) = match test {
        "one-proportion" => (
            "0 < e < 1",
            "Each comparison proportion must be between 0 and 1.",
            "if not (hypothesized is not None and 0 < hypothesized < 1):\n    raise ValueError(\"The hypothesized proportion must be between 0 and 1.\")\n",
        ),
        "two-proportions" => (
            "0 < e < 1",
            "Each comparison proportion must be between 0 and 1.",
            "if not (baseline is not None and 0 < baseline < 1):\n    raise ValueError(\"The baseline proportion must be between 0 and 1.\")\n",
        ),
        "one-variance" | "two-variances" => ("e > 0", "Each ratio must be above 0.", ""),
        "one-way" => (
            "e >= 0",
            "Each largest difference between means must be 0 or more.",
            "if not (levels is not None and 2 <= levels <= 1000 and levels == int(levels)):\n    raise ValueError(\"The number of levels must be a whole number from 2 to 1000.\")\nif not (sigma is not None and math.isfinite(sigma) and sigma > 0):\n    raise ValueError(\"The standard deviation must be above 0.\")\n",
        ),
        _ => (
            "True",
            "Each difference must be a number.",
            "if not (sigma is not None and math.isfinite(sigma) and sigma > 0):\n    raise ValueError(\"The standard deviation must be above 0.\")\n",
        ),
    };
    code.push_str(model_check);
    code.push_str(SIDES);
    match test {
        "one-z" => {
            code.push_str(Z);
            code.push_str(MEAN_FAR);
        }
        "one-t" | "paired-t" | "two-t" => {
            let (what, nu, lam, nu_code, lam_code) = match test {
                "two-t" => ("The 2-sample t test, n in each sample", "2n − 2", "δ√(n/2)/σ", "2 * n - 2", "e * math.sqrt(n / 2) / sigma"),
                "paired-t" => ("The paired t test, σ the differences'", "n − 1", "δ√n/σ", "n - 1", "e * math.sqrt(n) / sigma"),
                _ => ("The 1-sample t test", "n − 1", "δ√n/σ", "n - 1", "e * math.sqrt(n) / sigma"),
            };
            code.push_str(&fill(T, &[("what", what), ("nu", nu), ("lam", lam)]));
            code.push_str(NCT);
            code.push_str(&fill(T_POWER, &[("nu_code", nu_code), ("lam_code", lam_code)]));
            code.push_str(MEAN_FAR);
        }
        "one-proportion" | "two-proportions" => {
            code.push_str(if test == "one-proportion" { ONE_P } else { TWO_P });
            code.push_str(PROPORTION_FAR);
        }
        "one-variance" | "two-variances" => {
            code.push_str(match (test, settings.method.as_str()) {
                ("one-variance", _) => ONE_V,
                (_, "levene") => LEVENE,
                _ => TWO_F,
            });
            code.push_str(RATIO_FAR);
        }
        "one-way" => {
            code.push_str(ANOVA);
            code.push_str(&MEAN_FAR.replace(
                "\n\ndef curve_span(widest):\n    reach = 1.5 * (widest if widest else sigma)\n    return {\"greater\": (0.0, reach), \"less\": (-reach, 0.0)}.get(alternative, (-reach, reach))\n",
                ANOVA_SPAN,
            ));
        }
        _ => return Err(format!("There is no power calculation {test}.")),
    }
    code.push_str(&format!("\n\ndef effect_ok(e):\n    return {effect_ok}\n"));
    code.push_str(&fill(CHECKS, &[("effect_message", effect_message)]));
    code.push_str(SEARCH);
    let meta = json!({
        "test": test,
        "alternative": alternative,
        "alpha": settings.alpha,
        "sigma": settings.sigma,
        "hypothesized": settings.hypothesized,
        "scale": settings.scale,
        "method": settings.method,
        "levels": settings.levels,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A Power and Sample Size result, from the engine's output and the builder's meta.
pub fn read_power(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let test = meta["test"].as_str()?;
    let solve = value["solve"].as_str()?;
    let rows = value["rows"].as_array()?;
    let squared = meta["scale"].as_str() != Some("variance");
    let alternative = meta["alternative"].as_str().unwrap_or("not-equal");
    let op = json!(match alternative {
        "less" => "<",
        "greater" => ">",
        _ => "≠",
    });
    let alpha = num("number", &meta["alpha"]);
    let effect_head = p(match test {
        "one-proportion" => "pwComparison",
        "two-proportions" => "pwComparison1",
        "one-variance" | "two-variances" if squared => "pwSdRatio",
        "one-variance" | "two-variances" => "pwVarRatio",
        "one-way" => "pwLargest",
        _ => "pwDifference",
    });
    let size_head = p(match test {
        "two-t" | "two-proportions" | "two-variances" => "pwSizeEach",
        "one-way" => "pwSizeLevel",
        _ => "pwSize",
    });

    let (columns, cells): (Vec<(Value, &str)>, Vec<Vec<Value>>) = match solve {
        "power" => (
            vec![(effect_head.clone(), "sig6"), (size_head, "count"), (p("pwPower"), "sig6")],
            rows.iter().map(|row| vec![row["effect"].clone(), row["size"].clone(), row["power"].clone()]).collect(),
        ),
        "size" => (
            vec![(effect_head.clone(), "sig6"), (size_head, "count"), (p("pwTarget"), "number"), (p("pwActual"), "sig6")],
            rows.iter().map(|row| vec![row["effect"].clone(), row["size"].clone(), row["target"].clone(), row["power"].clone()]).collect(),
        ),
        _ => (
            vec![(size_head, "count"), (p("pwPower"), "number"), (effect_head.clone(), "sig6")],
            rows.iter().map(|row| vec![row["size"].clone(), row["power"].clone(), row["effect"].clone()]).collect(),
        ),
    };
    let tables = vec![table(p("pwCaption"), &columns, cells)];

    // The readings: what is tested, how the power is worked out, what was solved for.
    let mut readings = Vec::new();
    let sigma = num("sig6", &meta["sigma"]);
    let ratio = |two: bool| {
        p(match (two, squared) {
            (false, true) => "pwSdRatioOne",
            (false, false) => "pwVarRatioOne",
            (true, true) => "pwSdRatioTwo",
            (true, false) => "pwVarRatioTwo",
        })
    };
    readings.push(match test {
        "one-z" | "one-t" => m(
            "pwAboutMean",
            &[
                ("test", p(if test == "one-z" { "pwOneZ" } else { "pwOneT" })),
                ("alpha", alpha.clone()),
                ("sigma", sigma.clone()),
                ("op", op.clone()),
            ],
        ),
        "paired-t" => m("pwAboutPaired", &[("alpha", alpha.clone()), ("sigma", sigma.clone()), ("op", op.clone())]),
        "two-t" => m("pwAboutTwoT", &[("alpha", alpha.clone()), ("sigma", sigma.clone()), ("op", op.clone())]),
        "one-proportion" => m("pwAboutOneP", &[("alpha", alpha.clone()), ("p0", num("number", &meta["hypothesized"])), ("op", op.clone())]),
        "two-proportions" => {
            m("pwAboutTwoP", &[("alpha", alpha.clone()), ("p2", num("number", &meta["hypothesized"])), ("op", op.clone())])
        }
        "one-variance" => m("pwAboutOneV", &[("alpha", alpha.clone()), ("ratio", ratio(false)), ("op", op.clone())]),
        "two-variances" => m(
            "pwAboutTwoV",
            &[
                ("test", p(if meta["method"].as_str() == Some("levene") { "pwLevene" } else { "pwFTest" })),
                ("alpha", alpha.clone()),
                ("ratio", ratio(true)),
                ("op", op.clone()),
            ],
        ),
        _ => m("pwAboutAnova", &[("k", num("count", &meta["levels"])), ("alpha", alpha.clone()), ("sigma", sigma.clone())]),
    });
    readings.push(p(match test {
        "one-z" => "pwMethodZ",
        "one-t" | "paired-t" | "two-t" => "pwMethodT",
        "one-proportion" | "two-proportions" => "pwMethodP",
        "one-variance" => "pwMethodChi",
        "two-variances" if meta["method"].as_str() == Some("levene") => "pwMethodLevene",
        "two-variances" => "pwMethodF",
        _ => "pwMethodAnova",
    }));
    let both = alternative == "not-equal" && matches!(test, "one-proportion" | "two-proportions" | "one-variance" | "two-variances");
    readings.push(p(match solve {
        "power" => "pwSolvePower",
        "size" => "pwSolveSize",
        _ if both => "pwSolveEffectBoth",
        _ => "pwSolveEffect",
    }));
    match solve {
        "size" if rows.iter().any(|row| row["size"].is_null()) => readings.push(p("pwNoSize")),
        "effect" if rows.iter().any(|row| row["effect"].is_null()) => readings.push(p("pwNoEffect")),
        _ => {}
    }

    // The power curves, with the table's points.
    let series: Vec<Value> = value["curves"]
        .as_array()?
        .iter()
        .map(|curve| {
            json!({
                "name": format!("n = {}", js::number_to_string(curve["size"].as_f64().unwrap_or(f64::NAN))),
                "xs": curve["effects"],
                "ys": curve["powers"],
            })
        })
        .collect();
    let marks: Vec<Value> = rows.iter().filter_map(|row| Some(json!([row["effect"].as_f64()?, row["power"].as_f64()?]))).collect();
    let curves = if series.is_empty() {
        Vec::new()
    } else {
        vec![json!({ "title": p("pwCurveTitle"), "xTitle": effect_head, "yTitle": p("pwPower"), "series": series, "marks": marks })]
    };

    let mut terms = vec![("pwPowerTerm", "glossaryPwPower"), ("pwAlphaTerm", "glossaryPwAlpha"), ("pwEffectTerm", "glossaryPwEffect")];
    match test {
        "one-t" | "paired-t" | "two-t" => terms.push(("pwNoncentralT", "glossaryPwNoncentralT")),
        "one-way" => terms.push(("pwNoncentralF", "glossaryPwNoncentralF")),
        _ => {}
    }
    let (plain, details) = crate::views::plain::power::power_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": format!("stat.power.{test}"),
        "decimals": 2,
        "tables": tables,
        "curves": curves,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
