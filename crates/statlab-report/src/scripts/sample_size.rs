//! Stat › Power and Sample Size › Sample size for estimation and Sample size for tolerance
//! intervals. The Show-code Python works sample sizes and margins of error, or sample sizes and
//! maximum percentages, out as the Rust engine does (statlab-engine's `sample_size.rs`), step for
//! step: the same interval margins from SciPy's inverse incomplete beta and gamma functions, the
//! same doubling and halving for a sample size, the two-sided normal tolerance factor from Odeh,
//! Chou and Owen's integral, the one-sided one from noncentral t (by quadrature in logarithms, as
//! for the power of t tests) and the nonparametric interval from order statistics. Also the
//! engine's input, and the readers that turn the engine's output into "test" results.

use serde_json::{Value, json};
use statlab_data::js;

use super::basic_tests::{glossary, m, num, p, table};
use super::power::NCT;
use super::{Built, PythonScript, fill};

/// Sample size for estimation's settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct EstimationSettings {
    /// `mean`, `proportion`, `rate`, `stdev` or `variance`.
    pub parameter: String,
    pub planning: f64,
    pub known: bool,
    pub length: f64,
    pub margins: Vec<f64>,
    pub sizes: Vec<f64>,
    /// `two-sided`, `lower` or `upper`.
    pub interval: String,
    /// In percent.
    pub level: f64,
}

/// Sample size for tolerance intervals' settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ToleranceSettings {
    /// The minimum percentage of the population in the interval.
    pub coverage: f64,
    /// The maximum acceptable percentages.
    pub targets: Vec<f64>,
    pub sizes: Vec<f64>,
    /// `two-sided` or `one-sided`.
    pub interval: String,
    /// In percent.
    pub level: f64,
    /// The chance of covering more than the maximum.
    pub probability: f64,
}

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

const ESTIMATION: &str = r#"# Sample size for estimation, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and SciPy.
import math
from statistics import NormalDist

from scipy import optimize, special, stats

# What is estimated ("mean", "proportion", "rate", "stdev" or "variance") and its planning value:
# the standard deviation for a mean, else the proportion, rate, standard deviation or variance
# expected. Give margins of error or sample sizes, and leave the other empty.
parameter = "${parameter}"
planning = ${planning}
known = ${known}  # whether σ is known (a mean)
length = ${length}  # the length of observation of each unit (a rate)
margins = ${margins}
sizes = ${sizes}
interval = "${interval}"  # "two-sided", "lower" (a lower bound) or "upper"
level = ${level}  # the confidence level, in percent

if not 0 < level < 100:
    raise ValueError("The confidence level must be between 0 and 100.")
if interval != "two-sided" and level <= 50:
    raise ValueError("A one-sided bound needs a confidence level above 50%.")
if not (0 < planning < 1 if parameter == "proportion" else 0 < planning < math.inf):
    raise ValueError("The planning value is out of range.")
if bool(margins) == bool(sizes):
    raise ValueError("Give margins of error or sample sizes, and leave the other empty.")
if not 0 < length < math.inf:
    raise ValueError("The length of observation must be above 0.")
miss = (100 - level) / 100
a = miss / 2 if interval == "two-sided" else miss
least = 2 if parameter in ("stdev", "variance") or (parameter == "mean" and not known) else 1
if not all(least <= n <= 10**9 and n == int(n) for n in sizes):
    raise ValueError(f"Each sample size must be a whole number from {least} to 1,000,000,000.")
if not all(0 < m < math.inf for m in margins):
    raise ValueError("Each margin of error must be above 0.")


def margins_at(n):
    """The margins below and above the planning value of the interval n values would give."""
    s = planning
    if parameter == "mean":
        quantile = -NormalDist().inv_cdf(a) if known else stats.t.isf(a, n - 1)
        margin = quantile * s / math.sqrt(n)
        return margin, margin
    if parameter == "proportion":
        # The exact (Clopper-Pearson) interval with x = n·s events, each bound the root of the
        # incomplete beta function by Brent's method (SciPy's betaincinv loses its digits past
        # a billion values).
        x = n * s
        solve = lambda f: optimize.brentq(f, 0.0, 1.0, xtol=1e-300, rtol=4 * 2.0 ** -52, maxiter=500)
        lower = solve(lambda p: special.betainc(x, n - x + 1, p) - a)
        upper = solve(lambda p: special.betaincc(x + 1, n - x, p) - a)
        return s - lower, upper - s
    if parameter == "rate":
        # The exact interval for n units of the given length, with n·length·s events.
        units = n * length
        events = units * s
        return s - special.gammaincinv(events, a) / units, special.gammainccinv(events + 1, a) / units - s
    # Chi-square quantiles with ν = n − 1 degrees of freedom.
    nu = n - 1
    high, low = 2 * special.gammainccinv(nu / 2, a), 2 * special.gammaincinv(nu / 2, a)
    if parameter == "variance":
        return s - nu * s / high, nu * s / low - s
    return s - s * math.sqrt(nu / high), s * math.sqrt(nu / low) - s


def sides(n):
    below, above = margins_at(n)
    return (None if interval == "upper" else float(below)), (None if interval == "lower" else float(above))


def within(n, margin):
    return all(m is None or m <= margin for m in sides(n))


def smallest(ok, low, most):
    """The smallest whole n from low to most for which ok holds: doubling, then halving the gap."""
    if ok(low):
        return low
    holds = low
    while True:
        if holds >= most:
            return None
        fails, holds = holds, min(2 * holds, most)
        if ok(holds):
            break
    while holds - fails > 1:
        middle = (fails + holds) // 2
        if ok(middle):
            holds = middle
        else:
            fails = middle
    return holds


rows = []
if sizes:
    solve = "margin"
    for n in sizes:
        below, above = sides(n)
        rows.append({"margin": None, "size": n, "below": below, "above": above})
else:
    solve = "size"
    for margin in margins:
        n = smallest(lambda n: within(n, margin), least, 10**9)
        below, above = (None, None) if n is None else sides(n)
        rows.append({"margin": margin, "size": n, "below": below, "above": above})

result = {"solve": solve, "rows": rows}
for row in rows:
    print(f"margin {row['margin']}, size {row['size']}: below {row['below']}, above {row['above']}")
"#;

/// Sample size for estimation: its Python, its meta and the engine's input.
pub fn estimation_script(settings: &EstimationSettings) -> Result<Built, String> {
    let code = fill(
        ESTIMATION,
        &[
            ("parameter", &settings.parameter),
            ("planning", &js::number_to_string(settings.planning)),
            ("known", if settings.known { "True" } else { "False" }),
            ("length", &js::number_to_string(settings.length)),
            ("margins", &py_list(&settings.margins)),
            ("sizes", &py_list(&settings.sizes)),
            ("interval", &settings.interval),
            ("level", &js::number_to_string(settings.level)),
        ],
    );
    let mut input = json!({
        "parameter": settings.parameter,
        "planning": settings.planning,
        "margins": settings.margins,
        "sizes": settings.sizes,
        "interval": settings.interval,
        "level": settings.level,
    });
    match settings.parameter.as_str() {
        "mean" => input["known"] = json!(settings.known),
        "rate" => input["length"] = json!(settings.length),
        _ => {}
    }
    let meta = json!({
        "parameter": settings.parameter,
        "planning": settings.planning,
        "known": settings.known,
        "length": settings.length,
        "interval": settings.interval,
        "level": settings.level,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

const TOLERANCE: &str = r#"# Sample size for tolerance intervals, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math
from statistics import NormalDist

import numpy as np
from scipy import integrate, optimize, special

# The interval should cover at least `coverage` percent of the population with the confidence
# level, and more than a maximum acceptable percentage with chance at most `probability`. Give
# maximum acceptable percentages or sample sizes, and leave the other empty.
coverage = ${coverage}
targets = ${targets}
sizes = ${sizes}
interval = "${interval}"  # "two-sided" or "one-sided" (a bound)
level = ${level}  # the confidence level, in percent
probability = ${probability}

if not (0 < level < 100 and 0 < coverage < 100):
    raise ValueError("The confidence level and the minimum percentage must be between 0 and 100.")
if not 0 < probability < level / 100:
    raise ValueError("The chance of covering more than the maximum must be above 0 and below the confidence level.")
if bool(targets) == bool(sizes):
    raise ValueError("Give maximum acceptable percentages or sample sizes, and leave the other empty.")
if not all(coverage < target < 100 for target in targets):
    raise ValueError("Each maximum acceptable percentage must be above the minimum and below 100.")
if not all(2 <= n <= 10**7 and n == int(n) for n in sizes):
    raise ValueError("Each sample size must be a whole number from 2 to 10,000,000.")
two = interval == "two-sided"
q = (100 - coverage) / 100  # the share the interval may miss
a = (100 - level) / 100
chance = probability
EPS = np.finfo(float).eps
MOST = 10**7


def upper_z(share):
    return -NormalDist().inv_cdf(share)


def ln(x):
    """ln x, −∞ at 0 (where a chance underflows), as the engine takes it."""
    return math.log(x) if x > 0 else -math.inf


def root(g, lo, hi):
    return optimize.brentq(g, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=300)


def bracketed(gap, guess, step):
    """The root of a falling gap, stepping out from the guess by doubling steps, then brentq."""
    lo, hi, width = guess - step, guess + step, step
    for _ in range(200):
        at_lo, at_hi = gap(lo), gap(hi)
        if math.isnan(at_lo) or math.isnan(at_hi):
            return math.nan
        if at_lo >= 0 >= at_hi:
            return root(gap, lo, hi)
        width *= 2
        if at_lo < 0:
            lo, hi = lo - width, lo
        else:
            lo, hi = hi, hi + width
    return math.nan


# The normal method, two-sided: x̄ ± k·s covers at least 1 − q of the population when
# k·s/σ ≥ r(z), r the half-width with Φ(z + r) − Φ(z − r) = 1 − q, z the mean's error in σ, so
# P(coverage ≥ 1 − q) = √(2/π) ∫₀^∞ Q_χ²ν(ν r(u/√n)²/k²) e^(−u²/2) du (Odeh, Chou and Owen).
def half_width(z, share):
    ln_q = math.log(share)
    gap = lambda r: np.logaddexp(special.log_ndtr(-(r + z)), special.log_ndtr(-(r - z))) - ln_q
    lo, hi = max(z + upper_z(share), 0.0), z + upper_z(share / 2)
    if gap(lo) <= 0:
        return lo
    if gap(hi) >= 0:
        return hi
    return optimize.brentq(gap, lo, hi, xtol=1e-300, rtol=4 * EPS, maxiter=200)


def two_sided_coverage(k, n, share, at_least):
    """P(x̄ ± k·s from n values covers at least 1 − share), or (not at_least) less."""
    nu = n - 1
    tail = special.gammaincc if at_least else special.gammainc
    g = lambda u: tail(nu / 2, nu * (half_width(u / math.sqrt(n), share) / k) ** 2 / 2) * math.exp(-u * u / 2)
    total = integrate.quad(g, 0, 13, epsabs=0, epsrel=2e-14, limit=200)[0]
    return min(max(total * math.sqrt(2 / math.pi), 0.0), 1.0)


def two_sided_factor(n):
    """k where P(coverage < 1 − q) = a, by brentq on ln k from Howe's approximation."""
    gap = lambda ln_k: ln(two_sided_coverage(math.exp(ln_k), n, q, False)) - math.log(a)
    nu = n - 1
    guess = math.log(upper_z(q / 2) * math.sqrt(nu * (1 + 1 / n) / (2 * special.gammaincinv(nu / 2, a))))
    return math.exp(bracketed(gap, guess, 0.25))


# The normal method, one-sided: the bound x̄ + k·s covers at least 1 − q when noncentral t with
# ν = n − 1 and δ = z_{1−q}√n is at most k√n (Faulkenberry and Daly).
${nct}

def one_sided_factor(n):
    """k√n: noncentral t's upper a quantile."""
    nu, delta = n - 1, upper_z(q) * math.sqrt(n)
    gap = lambda t: ln(nct_tail(t, nu, delta, True)) - math.log(a)
    guess = delta + upper_z(a) * math.sqrt(1 + delta * delta / (2 * nu))
    return bracketed(gap, guess, 0.1 * (1 + abs(guess)))


def normal_exceed(n, share):
    """The chance that the normal interval from n values covers more than 1 − share."""
    if two:
        return two_sided_coverage(two_sided_factor(n), n, share, True)
    return nct_tail(one_sided_factor(n), n - 1, upper_z(share) * math.sqrt(n), False)


def normal_target(n):
    """The share q* at which the normal interval from n values has chance `chance` of covering
    more than 1 − q*."""
    if two:
        k = two_sided_factor(n)
        gap = lambda ln_s: ln(two_sided_coverage(k, n, math.exp(ln_s), True)) - math.log(chance)
        top = math.log(q)
        if gap(top) <= 0:
            return math.nan
        lo = top - 1
        while gap(lo) > 0:
            if lo < -700:
                return math.nan
            lo -= 2 * (top - lo)
        return math.exp(root(gap, lo, top))
    t, nu = one_sided_factor(n), n - 1
    gap = lambda delta: ln(nct_tail(t, nu, delta, False)) - math.log(chance)
    guess = t + upper_z(chance)
    return special.ndtr(-bracketed(gap, guess, 0.1 * (1 + abs(guess))) / math.sqrt(n))


# The nonparametric method: order statistics j spacings apart cover a share distributed as
# Beta(j, n − j + 1), whatever the population, so they cover at least 1 − share with chance
# P(Bin(n, 1 − share) ≤ j − 1) = I_share(n − j + 1, j).
def spacings_coverage(j, n, share, at_least):
    if j >= n + 1:
        return 1.0 if at_least else 0.0
    return special.betainc(n - j + 1, j, share) if at_least else special.betaincc(n - j + 1, j, share)


def most_spacings(n):
    return n - 1 if two else n


def fewest_spacings(n):
    """The fewest spacings that reach the confidence, and whether any does."""
    most = most_spacings(n)
    if spacings_coverage(most, n, q, False) > a:
        return most, False
    lo, hi = 0, most
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if spacings_coverage(mid, n, q, False) <= a:
            hi = mid
        else:
            lo = mid
    return hi, True


def nonparametric_holds(n, share):
    j, reached = fewest_spacings(n)
    return reached and spacings_coverage(j, n, share, True) <= chance


def relaxed_holds(n, share):
    """Whether spacings taken as a real number, just enough for the confidence, pass: from the
    first n where they do, the whole spacings pass at some n on."""
    most = most_spacings(n)
    if spacings_coverage(most, n, q, False) > a:
        return False
    gap = lambda j: ln(spacings_coverage(j, n, q, False)) - math.log(a)
    lo = min(1.0, most)
    if gap(lo) * gap(most) < 0:
        j = optimize.brentq(gap, lo, most, xtol=1e-12, rtol=4 * EPS, maxiter=300)
    else:
        j = 1.0 if gap(1.0) <= 0 else most
    return spacings_coverage(j, n, share, True) <= chance


def smallest(ok, low, most):
    """The smallest whole n from low to most for which ok holds: doubling, then halving the gap."""
    if ok(low):
        return low
    holds = low
    while True:
        if holds >= most:
            return None
        fails, holds = holds, min(2 * holds, most)
        if ok(holds):
            break
    while holds - fails > 1:
        middle = (fails + holds) // 2
        if ok(middle):
            holds = middle
        else:
            fails = middle
    return holds


def nonparametric_size(share):
    """The first n that passes: the chance is a sawtooth in n, so each n is tried in turn."""
    n = smallest(lambda n: relaxed_holds(n, share), 2, MOST)
    while n is not None and n <= MOST:
        if nonparametric_holds(n, share):
            return n
        n += 1
    return None


def finite(x):
    return float(x) if math.isfinite(x) else None


rows = []
if sizes:
    solve = "target"
    for n in sizes:
        normal = normal_target(n)
        j, _ = fewest_spacings(n)
        share = special.betaincinv(n - j + 1, j, chance)
        rows.append({
            "target": None, "size": n,
            "normal": finite(100 * (1 - normal)), "nonparametric": finite(100 * (1 - share)),
            "confidence": 100 * float(spacings_coverage(j, n, q, True)), "error": chance,
        })
else:
    solve = "size"
    for target in targets:
        share = (100 - target) / 100
        normal = smallest(lambda n: normal_exceed(n, share) <= chance, 2, MOST)
        n = nonparametric_size(share)
        confidence = error = None
        if n is not None:
            j, _ = fewest_spacings(n)
            confidence = 100 * float(spacings_coverage(j, n, q, True))
            error = float(spacings_coverage(j, n, share, True))
        rows.append({"target": target, "size": None, "normal": normal, "nonparametric": n, "confidence": confidence, "error": error})

result = {"solve": solve, "rows": rows}
for row in rows:
    print(row)
"#;

/// Sample size for tolerance intervals: its Python, its meta and the engine's input.
pub fn tolerance_script(settings: &ToleranceSettings) -> Result<Built, String> {
    let code = fill(
        TOLERANCE,
        &[
            ("coverage", &js::number_to_string(settings.coverage)),
            ("targets", &py_list(&settings.targets)),
            ("sizes", &py_list(&settings.sizes)),
            ("interval", &settings.interval),
            ("level", &js::number_to_string(settings.level)),
            ("probability", &js::number_to_string(settings.probability)),
            ("nct", NCT),
        ],
    );
    let input = json!({
        "coverage": settings.coverage,
        "targets": settings.targets,
        "sizes": settings.sizes,
        "interval": settings.interval,
        "level": settings.level,
        "probability": settings.probability,
    });
    let meta = json!({
        "coverage": settings.coverage,
        "interval": settings.interval,
        "level": settings.level,
        "probability": settings.probability,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn to_result(
    command: &str,
    tables: Vec<Value>,
    readings: Vec<Value>,
    terms: &[(&str, &str)],
    (plain, details): (Vec<Value>, Vec<Value>),
) -> Option<statlab_data::json::Js> {
    let result = json!({
        "kind": "test",
        "command": command,
        "decimals": 2,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A Sample size for estimation result, from the engine's output and the builder's meta.
pub fn read_estimation(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let solve = value["solve"].as_str()?;
    let rows = value["rows"].as_array()?;
    let parameter = meta["parameter"].as_str()?;
    let interval = meta["interval"].as_str()?;
    let mut columns: Vec<(Value, &str)> = Vec::new();
    if solve == "size" {
        columns.push((p("ssMargin"), "sig6"));
    }
    columns.push((p(if parameter == "rate" { "ssUnits" } else { "pwSize" }), "count"));
    if interval != "upper" {
        columns.push((p("ssBelow"), "sig6"));
    }
    if interval != "lower" {
        columns.push((p("ssAbove"), "sig6"));
    }
    let cells = rows
        .iter()
        .map(|row| {
            let mut cells = Vec::new();
            if solve == "size" {
                cells.push(row["margin"].clone());
            }
            cells.push(row["size"].clone());
            if interval != "upper" {
                cells.push(row["below"].clone());
            }
            if interval != "lower" {
                cells.push(row["above"].clone());
            }
            cells
        })
        .collect();
    let tables = vec![table(p("ssEstimationCaption"), &columns, cells)];

    let level = num("number", &meta["level"]);
    let planning = num("sig6", &meta["planning"]);
    let bounds = p(match interval {
        "lower" => "ssLowerBound",
        "upper" => "ssUpperBound",
        _ => "ssTwoSided",
    });
    let mut readings = vec![match parameter {
        "mean" => m("ssAboutMean", &[("level", level), ("bounds", bounds), ("sigma", planning)]),
        "proportion" => m("ssAboutProportion", &[("level", level), ("bounds", bounds), ("p", planning)]),
        "rate" => m("ssAboutRate", &[("level", level), ("bounds", bounds), ("rate", planning), ("length", num("sig6", &meta["length"]))]),
        "stdev" => m("ssAboutStdev", &[("level", level), ("bounds", bounds), ("sigma", planning)]),
        _ => m("ssAboutVariance", &[("level", level), ("bounds", bounds), ("variance", planning)]),
    }];
    readings.push(p(match parameter {
        "mean" if meta["known"].as_bool() == Some(true) => "ssMethodZ",
        "mean" => "ssMethodT",
        "proportion" => "ssMethodProportion",
        "rate" => "ssMethodRate",
        _ => "ssMethodChi",
    }));
    readings.push(p(if solve == "size" { "ssSolveSize" } else { "ssSolveMargin" }));
    if parameter != "mean" && interval == "two-sided" {
        readings.push(p("ssUnequal"));
    }
    if solve == "size" && rows.iter().any(|row| row["size"].is_null()) {
        readings.push(p("ssNoSize"));
    }
    to_result(
        "stat.power.estimation",
        tables,
        readings,
        &[("ssMarginTerm", "glossarySsMargin"), ("ssPlanningTerm", "glossarySsPlanning"), ("ssConfidenceTerm", "glossarySsConfidence")],
        crate::views::plain::sample_size::estimation_story(&meta, &value),
    )
}

/// A Sample size for tolerance intervals result, from the engine's output and the builder's meta.
pub fn read_tolerance(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let solve = value["solve"].as_str()?;
    let rows = value["rows"].as_array()?;
    let (columns, cells): (Vec<(Value, &str)>, Vec<Vec<Value>>) = if solve == "size" {
        (
            vec![
                (p("tiTarget"), "number"),
                (p("tiNormalSize"), "count"),
                (p("tiNonparametricSize"), "count"),
                (p("tiAchieved"), "sig4"),
                (p("tiError"), "sig4"),
            ],
            rows.iter()
                .map(|row| {
                    vec![
                        row["target"].clone(),
                        row["normal"].clone(),
                        row["nonparametric"].clone(),
                        row["confidence"].clone(),
                        row["error"].clone(),
                    ]
                })
                .collect(),
        )
    } else {
        (
            vec![(p("pwSize"), "count"), (p("tiNormalTarget"), "sig6"), (p("tiNonparametricTarget"), "sig6"), (p("tiAchieved"), "sig4")],
            rows.iter()
                .map(|row| vec![row["size"].clone(), row["normal"].clone(), row["nonparametric"].clone(), row["confidence"].clone()])
                .collect(),
        )
    };
    let tables = vec![table(p("tiCaption"), &columns, cells)];
    let two = meta["interval"].as_str() != Some("one-sided");
    let mut readings = vec![m(
        if two { "tiAboutTwo" } else { "tiAboutOne" },
        &[
            ("coverage", num("number", &meta["coverage"])),
            ("level", num("number", &meta["level"])),
            ("chance", num("number", &meta["probability"])),
        ],
    )];
    readings.push(p(if two { "tiMethodNormalTwo" } else { "tiMethodNormalOne" }));
    readings.push(p("tiMethodNonparametric"));
    readings.push(p(if solve == "size" { "tiSolveSize" } else { "tiSolveTarget" }));
    let missing = |key: &str| rows.iter().any(|row| row[key].is_null());
    if missing("normal") || missing("nonparametric") {
        readings.push(p(if solve == "size" { "tiNoSize" } else { "tiNoTarget" }));
    }
    to_result(
        "stat.power.tolerance-intervals",
        tables,
        readings,
        &[("tiToleranceTerm", "glossaryTiTolerance"), ("tiNonparametricTerm", "glossaryTiNonparametric")],
        crate::views::plain::sample_size::tolerance_story(&meta, &value),
    )
}
