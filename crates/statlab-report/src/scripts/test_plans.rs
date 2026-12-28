//! Stat › Reliability/Survival › Test plans (P11): the Show-code Python of a demonstration, an
//! estimation or an accelerated test plan, which works it out as the Rust engine does
//! (statlab-engine's `test_plans.rs`) with NumPy and SciPy; the engine's input; and the reader that
//! turns the engine's output into a "test" result with its curves.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::json::Js;

use super::basic_tests::{glossary, m, num, p, table};
use super::{Built, PythonScript, fill};
use crate::views::plain::test_plans as story;

/// The settings as the dialog gives them, which are the engine's input.
#[derive(Clone, Debug, PartialEq)]
pub struct TestPlanSettings {
    pub input: Value,
}

fn py(value: &Value) -> String {
    match value {
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Bool(b) => if *b { "True" } else { "False" }.to_owned(),
        Value::String(text) => format!("\"{text}\""),
        Value::Array(items) => format!("[{}]", items.iter().map(py).collect::<Vec<_>>().join(", ")),
        _ => "None".to_owned(),
    }
}

/// The families' standard distributions, shared by the three scripts.
const FAMILIES: &str = r#"LOG = family in ("weibull", "exponential", "lognormal", "loglogistic")
BASE = {"weibull": "sev", "exponential": "sev", "smallest-extreme": "sev", "largest-extreme": "lev",
        "lognormal": "normal", "normal": "normal", "loglogistic": "logistic", "logistic": "logistic"}[family]
np.seterr(all="ignore")


def quantile(p, q):
    """z with F(z) = p and 1 − F(z) = q, from the smaller of the two."""
    if BASE == "sev":
        return math.log(-math.log1p(-p)) if p < q else math.log(-math.log(q))
    if BASE == "lev":
        return -math.log(-math.log1p(-q)) if q < p else -math.log(-math.log(p))
    if BASE == "logistic":
        return math.log(p / q)
    return float(special.ndtri(p)) if p < q else -float(special.ndtri(q))


def chances(z):
    """F(z) and 1 − F(z)."""
    if BASE == "sev":
        return -np.expm1(-np.exp(z)), np.exp(-np.exp(z))
    if BASE == "lev":
        return np.exp(-np.exp(-z)), -np.expm1(-np.exp(-z))
    if BASE == "logistic":
        return 1 / (1 + np.exp(-z)), 1 / (1 + np.exp(z))
    return special.ndtr(z), special.ndtr(-z)


def y_of(t):
    if LOG and not t > 0:
        raise ValueError("Each time must be above 0.")
    return math.log(t) if LOG else t


def t_of(y):
    return float(np.exp(y)) if LOG else float(y)


def number(v):
    """A number, or None where it is out of range."""
    return float(v) if v is not None and math.isfinite(v) else None
"#;

const DEMONSTRATION: &str = r#"# Demonstration test plan, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import optimize, special

family = ${family}
shape = ${shape}  # assumed: the Weibull's shape, or the scale σ of the others
# The requirement: "scale", "reliability" (at %, by a time), "percentile" (the at-th, a time) or "mean".
goal, value, at = ${goal}, ${value}, ${at}
level = ${level}  # the confidence level, in percent
failures = ${failures}  # the failures allowed
sizes = ${sizes}  # give sample sizes or test times, and leave the other empty
times = ${times}

${families}

if not 50 <= level < 100:
    raise ValueError("The confidence level must be at least 50% and below 100%.")
if bool(sizes) == bool(times):
    raise ValueError("Give sample sizes or test times, and leave the other empty.")
if family != "exponential" and not (shape or 0) > 0:
    raise ValueError("The shape or scale assumed must be above 0.")
sigma = 1.0 if family == "exponential" else 1 / shape if family == "weibull" else float(shape)
miss, sure = (100 - level) / 100, level / 100

# The location μ₀ of a product that only just meets the requirement.
mu = y_of(value)
if goal == "reliability":
    mu -= sigma * quantile((100 - at) / 100, at / 100)
elif goal == "percentile":
    mu -= sigma * quantile(at / 100, (100 - at) / 100)
elif goal == "mean":
    if family in ("weibull", "exponential"):
        mu -= math.lgamma(1 + sigma)
    elif family == "lognormal":
        mu -= sigma * sigma / 2
    elif family == "loglogistic":
        if sigma >= 1:
            raise ValueError("A loglogistic life has no mean when its scale is 1 or more.")
        mu -= math.lgamma(1 + sigma) + math.lgamma(1 - sigma)
    else:
        mu -= sigma * {"sev": -np.euler_gamma, "lev": np.euler_gamma}.get(BASE, 0.0)


def passing(m, n, q, r):
    """The chance that at most m of n units fail, each with chance q = 1 − r."""
    if m >= n:
        return 1.0
    if m == 0:
        return math.exp(n * (math.log1p(-q) if q < 0.5 else float(np.log(r))))
    # The binomial's lower tail, from the smaller of the two chances.
    return float(special.betaincc(m + 1, n - m, q) if q < 0.5 else special.betainc(n - m, m + 1, r))


def failing(m, n, chance, above):
    """The chance of failing at which at most m of n units fail with this chance, and 1 less it."""
    if m == 0:
        u = (math.log1p(-above) if chance > 0.5 else math.log(chance)) / n
        return -math.expm1(u), math.exp(u)
    # SciPy's inverse incomplete beta function loses digits for large n, so by Brent's method.
    a, b = m + 1, n - m
    if above < chance:
        gap = lambda q: special.betainc(a, b, q) - above
    else:
        gap = lambda q: special.betaincc(a, b, q) - chance
    q = optimize.brentq(gap, 0.0, 1.0, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=1000)
    return q, 1 - q


def fewest(m, q, r):
    """The fewest units with which at most m failures show the requirement: doubling, then halving."""
    lo, hi = m, m + 1
    while passing(m, hi, q, r) > miss:
        lo, hi = hi, 2 * hi
        if hi > 2 * 10**9:
            raise ValueError("The plan would need more than a billion units: test for longer.")
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if passing(m, mid, q, r) <= miss:
            hi = mid
        else:
            lo = mid
    if hi > 10**9:
        raise ValueError("The plan would need more than a billion units: test for longer.")
    return hi


def improvement(m, n, gap, chance, above):
    """How many times longer (or how much longer) than required the life must be to pass with this chance."""
    q, r = failing(m, n, chance, above)
    more = gap - sigma * quantile(q, r)
    return float(np.exp(more)) if LOG else more


rows, better, plans = [], [], []
for m in failures:
    for given in sizes or times:
        if sizes:
            n = given
            if n <= m:
                rows.append({"failures": m, "size": n, "time": None, "reliability": None, "confidence": None})
                better.append([None] * 4)
                plans.append(None)
                continue
            gap = sigma * quantile(*failing(m, n, miss, sure))
            time = t_of(mu + gap)
        else:
            time = given
            gap = y_of(time) - mu
            q, r = map(float, chances(gap / sigma))
            n = fewest(m, q, r)
        q, r = map(float, chances(gap / sigma))
        shown = 1 - passing(0, n, q, r) if m == 0 else float(special.betainc(m + 1, n - m, q))
        rows.append({"failures": m, "size": n, "time": number(time), "reliability": number(r), "confidence": 100 * shown})
        better.append([number(improvement(m, n, gap, c / 100, (100 - c) / 100)) for c in (50, 80, 90, 95)])
        plans.append((m, n, gap))

# The chance of passing against how much better the product is than required.
far = max((improvement(m, n, gap, 0.99, 0.01) for m, n, gap in filter(None, plans)), default=math.nan)
start, top = (1.0, min(far, 10.0)) if LOG else (0.0, far)
curves = None
if math.isfinite(top) and top > start:
    xs = [start + (top - start) * k / 100 for k in range(101)]
    ys = []
    for plan in plans:
        if plan is None:
            ys.append(None)
            continue
        m, n, gap = plan
        ys.append([passing(m, n, *map(float, chances((gap - (math.log(x) if LOG else x)) / sigma))) for x in xs])
    curves = {"xs": xs, "ys": ys}

result = {"plan": "demonstration", "solve": "time" if sizes else "size", "scale": number(t_of(mu)), "sigma": sigma,
          "rows": rows, "passing": better, "top": number(top), "curves": curves}
if family == "exponential":
    # Half a chi-square quantile times the mean: the total time on test, failed units replaced or repaired.
    result["total"] = [{"failures": m, "factor": float(special.gammainccinv(m + 1, miss)),
                        "total": number(float(special.gammainccinv(m + 1, miss)) * t_of(mu))} for m in failures]
for row, needed in zip(rows, better):
    print(f"{row['size']} units for {row['time']} with at most {row['failures']} failures: confidence {row['confidence']}%, "
          f"passes 9 times in 10 when lives are {needed[2]} {'times' if LOG else 'longer than'} the requirement's")
for row in result.get("total", []):
    print(f"or {row['total']} of total time on test with at most {row['failures']} failures")
"#;

/// The information a unit gives and the interval from it, shared by estimation and accelerated plans.
const INFORMATION: &str = r#"NODES, WEIGHTS = np.polynomial.legendre.leggauss(20)
LOWEST, HIGHEST = {"sev": (-50.0, 6.5), "lev": (-6.5, 50.0), "normal": (-13.0, 13.0), "logistic": (-50.0, 50.0)}[BASE]


def density(z):
    """The standard density f and the slope of its logarithm."""
    if BASE == "sev":
        return np.exp(z - np.exp(z)), -np.expm1(z)
    if BASE == "lev":
        return np.exp(-z - np.exp(-z)), np.expm1(-z)
    if BASE == "logistic":
        half = np.exp(-z / 2) + np.exp(z / 2)
        return 1 / half**2, -np.tanh(z / 2)
    return np.exp(-z * z / 2) / math.sqrt(2 * math.pi), -z


def information(end):
    """(origin o, i₁₁, i₁₂, i₂₂): the information a unit is expected to give on (μ + oσ, σ), in units of
    1/σ². `end` is how its test ends, as z: None (at its failure), a time, or a list of inspections."""
    if isinstance(end, list):
        o = min(np.real(end[-1]), HIGHEST) + (end[-1] - np.real(end[-1]))
        cdf, sf = zip(*map(chances, end))
        f = [density(z)[0] for z in end]
        w = [(z - o) * d for z, d in zip(end, f)]
        # Each interval's chance and minus the change of f, and of (z − o)f, over it.
        p = [cdf[0]] + [sf[k] - sf[k + 1] if np.real(end[k]) > 0 else cdf[k + 1] - cdf[k] for k in range(len(end) - 1)] + [sf[-1]]
        a = [-f[0]] + [f[k] - f[k + 1] for k in range(len(end) - 1)] + [f[-1]]
        b = [-w[0]] + [w[k] - w[k + 1] for k in range(len(end) - 1)] + [w[-1]]
        kept = [(p, a, b) for p, a, b in zip(p, a, b) if np.real(p) > 0]
        return o, sum(a * a / p for p, a, b in kept), sum(a * b / p for p, a, b in kept), sum(b * b / p for p, a, b in kept)
    running = end is not None and np.real(end) < HIGHEST
    top = end if running else HIGHEST
    o = top if running else 0.0
    # The failures: ∫ score·scoreᵀ f by Gauss and Legendre's rule on panels half a unit wide.
    low = min(LOWEST, np.real(top) - 45) if LOWEST < -20 else min(LOWEST, np.real(top))
    panels = max(math.ceil((np.real(top) - low) / 0.5), 1)
    width = (top - low) / panels
    z = (low + width * np.arange(panels))[:, None] + width * (NODES + 1) / 2
    f, slope = density(z)
    f = f * WEIGHTS / 2 * width
    a, b = -slope, -1 - (z - o) * slope
    i11, i12, i22 = np.sum(f * a * a), np.sum(f * a * b), np.sum(f * b * b)
    if running:
        # The units still running, with the hazard f/S at the end.
        i11 = i11 + density(top)[0] ** 2 / chances(top)[1]
    return o, i11, i12, i22


def share_failing(end):
    if end is None:
        return 1.0
    return float(chances(end[-1] if isinstance(end, list) else end)[0])


# The interval: on ln t for the log families, on t for the others, on z for a reliability.
two, low_side = sides == "two", bound == "lower"
miss = (100 - level) / 100
reach_z = -float(special.ndtri(miss / 2 if two else miss))


def reach(precision):
    """How far the bound is from the estimate, in σ (in z for a reliability), or None if out of reach."""
    if target == "reliability":
        end = estimate - precision if low_side else estimate + precision
        return abs(quantile(1 - end, end) - z_at) if 0 < end < 1 else None
    if LOG:
        part = precision / estimate
        if low_side and part >= 1:
            return None
        return (-math.log1p(-part) if low_side else math.log1p(part)) / sigma
    return precision / sigma


def described(variance, n, precision=None):
    half = reach_z * math.sqrt(variance / n)
    if target == "reliability":
        lower, upper = float(chances(z_at + half)[1]), float(chances(z_at - half)[1])
        below, above = estimate - lower, upper - estimate
    elif LOG:
        lower, upper = estimate * math.exp(-sigma * half), estimate * float(np.exp(sigma * half))
        below, above = -estimate * math.expm1(-sigma * half), estimate * float(np.expm1(sigma * half))
    else:
        lower, upper, below, above = estimate - sigma * half, estimate + sigma * half, sigma * half, sigma * half
    confidence = None
    if precision is not None:
        beyond = float(special.ndtr(-reach(precision) / math.sqrt(variance / n)))
        confidence = 100 * (1 - (2 * beyond if two else beyond))
    return {"precision": precision, "size": n, "lower": number(lower) if two or low_side else None,
            "upper": number(upper) if two or not low_side else None, "distance": number(below if low_side else above),
            "confidence": confidence}


def curve(variance, rows, least):
    """The precision against the number of units."""
    given = [row["size"] for row in rows if row["size"] is not None]
    if not given:
        return None
    start, stop = math.log(max(min(given) / 2, least)), math.log(2 * max(given))
    xs = [math.exp(start + (stop - start) * k / 100) for k in range(101)]
    return {"xs": xs, "ys": [described(variance, n)["distance"] for n in xs]}


NOTHING = {"size": None, "lower": None, "upper": None, "distance": None, "confidence": None, "failures": None}


def the_target(mu):
    """The estimate and its z."""
    if target == "percentile":
        z = quantile(target_at / 100, (100 - target_at) / 100)
        return t_of(mu + sigma * z), z
    z = (y_of(target_at) - mu) / sigma
    return float(chances(z)[1]), z


if not 50 <= level < 100:
    raise ValueError("The confidence level must be at least 50% and below 100%.")
if bool(sizes) == bool(precisions):
    raise ValueError("Give precisions or sample sizes, and leave the other empty.")
"#;

const ESTIMATION: &str = r#"# Estimation test plan, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import special

family = ${family}
# What is estimated: a "percentile" (its percent) or the "reliability" (at a time).
target, target_at = ${target}, ${targetAt}
# The life expected: "parameters" (scale and shape), "percentiles" (two points: percent failed, time) or
# "percentile" (one point and the shape).
planning = ${planning}
scale, shape = ${scale}, ${shape}
points = ${points}
known = ${known}  # whether the shape is taken as known when the life is estimated
# How the test ends: "none" (every unit fails), "time", "percent" (failed) or "inspections".
censor, stops = ${censor}, ${stops}
precisions = ${precisions}  # distances from the estimate to the bound, or sample sizes
sizes = ${sizes}
bound, sides = ${bound}, ${sides}
level = ${level}  # the confidence level, in percent

${families}

# The planning values: location μ and scale σ.
if planning == "percentiles":
    (p1, t1), (p2, t2) = points
    z1, z2 = quantile(p1 / 100, (100 - p1) / 100), quantile(p2 / 100, (100 - p2) / 100)
    sigma = (math.log(t2 / t1) if LOG else t2 - t1) / (z2 - z1)
    if not sigma > 0:
        raise ValueError("Of the two planning points, the one with more units failed must be the later one.")
    mu = y_of(t1) - sigma * z1
else:
    if family != "exponential" and not (shape or 0) > 0:
        raise ValueError("The shape or scale assumed must be above 0.")
    sigma = 1.0 if family == "exponential" else 1 / shape if family == "weibull" else float(shape)
    if planning == "percentile":
        (p1, t1), = points
        mu = y_of(t1) - sigma * quantile(p1 / 100, (100 - p1) / 100)
    else:
        mu = y_of(scale)
known = known or family == "exponential"

${information}

estimate, z_at = the_target(mu)
end = None
if censor == "time":
    end = (y_of(stops[0]) - mu) / sigma
elif censor == "percent":
    end = quantile(stops[0] / 100, (100 - stops[0]) / 100)
elif censor == "inspections":
    if any(b <= a for a, b in zip(stops, stops[1:])):
        raise ValueError("The inspection times must be 1 to 50 numbers in rising order.")
    end = [(y_of(t) - mu) / sigma for t in stops]
failing = share_failing(end)
if failing < 1e-10:
    raise ValueError("Almost no unit would fail before the test ends: test for longer.")

# The variance of the estimate from one unit, in units of σ² (or of z).
o, i11, i12, i22 = information(end)
variance = 1 / i11 if known else 1 / i11 + (z_at - o - i12 / i11) ** 2 / (i22 - i12 * i12 / i11)
variance = float(variance)
least = 1 if known else 2

rows = []
for precision in precisions:
    r = reach(precision)
    if r is None:
        rows.append({"precision": precision, **NOTHING})
        continue
    n = max(math.ceil(variance * (reach_z / r) * (reach_z / r)), least)
    rows.append({**described(variance, n, precision), "failures": n * failing})
for n in sizes:
    rows.append({**described(variance, n), "failures": n * failing})

result = {"plan": "estimation", "solve": "size" if precisions else "precision", "scale": number(t_of(mu)), "sigma": sigma,
          "estimate": estimate, "failing": failing, "variance": variance * (1 if target == "reliability" else sigma * sigma),
          "rows": rows, "curve": curve(variance, rows, least)}
print(f"Expected {target}: {estimate}; {100 * failing:.4g}% of the units fail in the test")
for row in rows:
    print(f"{row['size']} units: bound(s) {row['lower']} to {row['upper']}, {row['failures']} failures expected")
"#;

const ACCELERATED: &str = r#"# Accelerated life test plan, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import optimize, special

family = ${family}
shape = ${shape}  # assumed: the Weibull's shape, or the scale σ of the others
# What is estimated at the design stress: a "percentile" (its percent) or the "reliability" (at a time).
target, target_at = ${target}, ${targetAt}
# μ = β₀ + β₁x, x the stress: 1/(kT) ("arrhenius", in °C), 1/T ("inverse", in °C), "log" or "linear".
relation = ${relation}
design = ${design}
stresses = ${stresses}
# The life expected: points (percent failed, time, stress), and with only one the slope β₁ (the
# activation energy in eV for Arrhenius).
points = ${points}
slope = ${slope}
allocation, weights = ${allocation}, ${weights}  # "optimal", "equal" or "given" shares of the units
# How the test ends: "none" (every unit fails), "time" (one, or one a level) or "inspections".
censor, stops = ${censor}, ${stops}
precisions = ${precisions}  # distances from the estimate to the bound, or sample sizes
sizes = ${sizes}
bound, sides = ${bound}, ${sides}
level = ${level}  # the confidence level, in percent

${families}

BOLTZMANN = 8.617333262145179e-5  # eV/K


def x_of(stress):
    if relation in ("arrhenius", "inverse"):
        kelvin = stress + 273.15
        if not kelvin > 0:
            raise ValueError("A temperature must be above absolute zero.")
        return 1 / (BOLTZMANN * kelvin) if relation == "arrhenius" else 1 / kelvin
    if relation == "log":
        if not stress > 0:
            raise ValueError("Each stress must be above 0 to take its logarithm.")
        return math.log(stress)
    return stress


def stress_of(x):
    if relation == "arrhenius":
        return 1 / (BOLTZMANN * x) - 273.15
    if relation == "inverse":
        return 1 / x - 273.15
    return math.exp(x) if relation == "log" else x


if family != "exponential" and not (shape or 0) > 0:
    raise ValueError("The shape or scale assumed must be above 0.")
sigma = 1.0 if family == "exponential" else 1 / shape if family == "weibull" else float(shape)
known = family == "exponential"
x0, xs = x_of(design), [x_of(stress) for stress in stresses]
if len(set(xs)) < len(xs) or not (all(x > x0 for x in xs) or all(x < x0 for x in xs)):
    raise ValueError("The stress levels must be different, and all on the same side of the design stress.")
places = [(x_of(stress), y_of(time) - sigma * quantile(percent / 100, (100 - percent) / 100)) for percent, time, stress in points]
if len(places) == 2:
    slope = (places[1][1] - places[0][1]) / (places[1][0] - places[0][0])


def location(x):
    return places[0][1] + slope * (x - places[0][0])


if not slope * (xs[0] - x0) < 0:
    raise ValueError("The life must get shorter as the stress goes from the design level to the test's.")
mu = location(x0)

${information}

estimate, z_at = the_target(mu)


def end_at(k, where):
    """How the test ends at level k for units at this location, as z."""
    if censor == "none":
        return None
    if censor == "inspections":
        return [(y_of(t) - where) / sigma for t in stops]
    return (y_of(stops[k if len(stops) > 1 else 0]) - where) / sigma


failing = [share_failing(end_at(k, location(x))) for k, x in enumerate(xs)]
if min(failing) < 1e-10:
    raise ValueError("At one of the stress levels almost no unit would fail before the test ends.")

farthest = max(abs(x - x0) for x in xs)


def root_rows(info, place):
    """Rows whose squares and products are a unit's information on (σ, slope, the estimate)."""
    o, i11, i12, i22 = info
    if known:
        r = math.sqrt(i11)
        return np.array([[r * place, r]])
    r11 = math.sqrt(i22)
    r12 = i12 / r11
    r22 = math.sqrt(max(i11 - r12 * r12, 0))
    gap = o - z_at
    return np.array([[r11 + r12 * gap, r12 * place, r12], [r22 * gap, r22 * place, r22]])


levels = [root_rows(information(end_at(k, location(x))), (x - x0) / farthest) for k, x in enumerate(xs)]


def state(w, levels):
    """The variance V of the estimate for these shares, dV/dw = −d, and M⁻¹'s root; None without two levels."""
    stacked = np.vstack([math.sqrt(share) * rows for share, rows in zip(w, levels) if share > 0])
    k = stacked.shape[1]
    if len(stacked) < k:
        return None
    r = np.linalg.qr(stacked, mode="r")
    size = np.abs(np.diag(r))
    if not size.min() > 1e-13 * size.max():
        return None
    inverse = np.linalg.solve(r, np.eye(k))
    u = inverse[:, -1] * inverse[-1, -1]
    return float(inverse[-1, -1] ** 2), np.array([np.sum((rows @ u) ** 2) for rows in levels]), inverse, u


def best_shares(levels):
    """V is convex in the shares, least where d equals V at every level in use and is no larger elsewhere:
    the multiplicative algorithm, then Newton's method on the levels in use."""
    w = np.full(len(levels), 1 / len(levels))
    for _ in range(150):
        v, d, _, _ = state(w, levels)
        w = w * np.sqrt(d / v)
        w /= w.sum()
    w[w < 1e-4] = 0
    w /= w.sum()
    last = math.inf
    for _ in range(200):
        v, d, inverse, u = state(w, levels)
        used = np.flatnonzero(w > 0)
        off = np.max(np.abs(d[used] / v - 1))
        if off < 1e-13 or (off < 1e-9 and off >= last):
            idle = np.flatnonzero(w == 0)
            if len(idle) and d[idle].max() > v * (1 + 1e-9):
                w[idle[np.argmax(d[idle])]] = 1e-3
                w /= w.sum()
                last = math.inf
                continue
            return w
        last = off
        half = np.array([inverse.T @ (levels[j].T @ (levels[j] @ u)) for j in used])
        m = len(used)
        system = np.zeros((m + 1, m + 1))
        system[:m, :m] = 2 * half @ half.T / v
        system[:m, m] = system[m, :m] = 1
        if abs(np.linalg.det(system)) < 1e-12:
            w[used[np.argmin(w[used])]] = 0
            w /= w.sum()
            last = math.inf
            continue
        step = np.linalg.solve(system, np.append(d[used] / v, 0))[:m]
        cuts = [(-w[j] / s, j) for j, s in zip(used, step) if w[j] + s <= 0]
        size, out = min(cuts) if cuts else (1.0, None)
        w[used] += size * step
        if out is not None:
            w[out] = 0
            last = math.inf
        w /= w.sum()
    raise ValueError("The best shares of the units could not be found.")


if allocation == "optimal":
    shares = [float(w) for w in best_shares(levels)]
elif allocation == "equal":
    shares = [1 / len(xs)] * len(xs)
else:
    shares = [w / math.fsum(weights) for w in weights]
variance = state(shares, levels)[0]


def allocate(n):
    """n whole units in these shares, by the largest remainder."""
    parts = [w * n for w in shares]
    whole = [math.floor(part + 1e-9) for part in parts]
    order = sorted((k for k in range(len(parts)) if shares[k] > 0), key=lambda k: (-round((parts[k] - whole[k]) * 1e9), k))
    for k in order[: n - sum(whole)]:
        whole[k] += 1
    return whole


def row_of(n, precision=None):
    units = allocate(n)
    found = state([k / n for k in units], levels)
    if found is None:
        return None, None
    return {**described(found[0], n, precision), "failures": [k * p for k, p in zip(units, failing)], "units": units}, found[0]


rows = []
for precision in precisions:
    r = reach(precision)
    if r is None:
        rows.append({"precision": precision, **NOTHING, "units": None})
        continue
    n = max(math.ceil(variance * (reach_z / r) * (reach_z / r)), 2 if known else 3)
    while True:
        row, v = row_of(n, precision)
        if row and reach_z * math.sqrt(v / n) <= r:
            break
        n += 1
    rows.append(row)
for n in sizes:
    rows.append(row_of(n)[0] or {"precision": None, **NOTHING, "size": n, "units": None})

# The best plan of two levels, the highest one fixed: the low level and its share.
hardest = max(range(len(xs)), key=lambda k: abs(xs[k] - x0))
span = xs[hardest] - x0


def pair_matrix(place):
    """A unit's information on (σ, slope, the estimate) at a place from 0 (design) to 1 (the highest)."""
    o, i11, i12, i22 = information(end_at(hardest, location(x0 + span * place)))
    j = np.array([[o - z_at, place, 1], [1, 0, 0]], dtype=complex if np.iscomplexobj(place) else float)
    found = j.T @ np.array([[i11, i12], [i12, i22]]) @ j
    return found[1:, 1:] if known else found


HIGH = pair_matrix(1.0)
LAST = np.array([0, 1.0] if known else [0, 0, 1.0])


def pair_share(low):
    """The best share of the low level: where a unit is worth as much at either."""
    def gap(share):
        u = np.linalg.solve(share * low + (1 - share) * HIGH, LAST)
        return float((u @ low @ u - u @ HIGH @ u) / u[-1])
    return optimize.brentq(gap, 1e-12, 1 - 1e-12, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=200)


def pair_variance(place, share):
    return np.linalg.solve(share * pair_matrix(place) + (1 - share) * HIGH, LAST)[-1]


def pair_slope(place):
    """dV/dplace over the best share, by a complex step."""
    share = pair_share(pair_matrix(place))
    return float(np.imag(pair_variance(place + 1e-30j, share)))


best, found = None, []
for k in range(1, 60):
    try:
        v = float(pair_variance(k / 60, pair_share(pair_matrix(k / 60))))
        if v > 0 and math.isfinite(v):
            found.append((v, k))
    except (ValueError, np.linalg.LinAlgError):
        pass
o, i11, i12, i22 = information(end_at(hardest, mu))
alone = 1 / i11 if known else 1 / i11 + (z_at - o - i12 / i11) ** 2 / (i22 - i12 * i12 / i11)
v, k = min(found)
if 1 < k < 59 and not v >= alone:
    middle = pair_slope(k / 60)
    ends = (k / 60, (k + 1) / 60) if middle < 0 else ((k - 1) / 60, k / 60)
    place = optimize.brentq(pair_slope, *ends, xtol=1e-15, rtol=4 * np.finfo(float).eps, maxiter=200)
    share = pair_share(pair_matrix(place))
    x = x0 + span * place
    best = {"stress": stress_of(x), "share": share, "variance": float(pair_variance(place, share)) * (1 if target == "reliability" else sigma * sigma),
            "failing": share_failing(end_at(hardest, location(x)))}

result = {"plan": "accelerated", "solve": "size" if precisions else "precision", "scale": number(t_of(mu)), "sigma": sigma,
          "intercept": places[0][1] - slope * places[0][0], "slope": slope, "estimate": estimate,
          "variance": variance * (1 if target == "reliability" else sigma * sigma),
          "levels": [{"stress": stress, "scale": number(t_of(location(x))), "share": share, "failing": p,
                      "factor": number(float(np.exp(mu - location(x)))) if LOG else None}
                     for stress, x, share, p in zip(stresses, xs, shares, failing)],
          "best": best, "rows": rows, "curve": curve(variance, rows, 2)}
print(f"Expected {target} at the design stress: {estimate}")
print("Shares of the units:", {stress: round(share, 4) for stress, share in zip(stresses, shares)})
for row in rows:
    print(f"{row['size']} units ({row['units']}): bound(s) {row['lower']} to {row['upper']}, failures expected {row['failures']}")
if best:
    print(f"Best plan of two levels: {100 * best['share']:.4g}% of the units at {best['stress']:.6g}")
"#;

/// The points as Python tuples: (percent, time) or (percent, time, stress).
fn points(value: &Value, with_stress: bool) -> String {
    let point = |item: &Value| {
        let mut parts = vec![py(&item["percent"]), py(&item["time"])];
        if with_stress {
            parts.push(py(&item["stress"]));
        }
        format!("({})", parts.join(", "))
    };
    format!("[{}]", value.as_array().map(|items| items.iter().map(point).collect::<Vec<_>>().join(", ")).unwrap_or_default())
}

/// A test plan's Python, its meta and the engine's input.
pub fn test_plans_script(settings: &TestPlanSettings) -> Result<Built, String> {
    let input = &settings.input;
    let kind = input["plan"].as_str().unwrap_or_default();
    let template = match kind {
        "demonstration" => DEMONSTRATION,
        "estimation" => ESTIMATION,
        "accelerated" => ACCELERATED,
        _ => return Err("There is no such kind of test plan.".to_owned()),
    };
    let accelerated = kind == "accelerated";
    let mut values: Vec<(&str, String)> =
        vec![("families", FAMILIES.trim_end().to_owned()), ("information", INFORMATION.trim_end().to_owned())];
    for key in [
        "family",
        "shape",
        "goal",
        "value",
        "at",
        "level",
        "failures",
        "sizes",
        "times",
        "target",
        "targetAt",
        "planning",
        "scale",
        "known",
        "censor",
        "stops",
        "precisions",
        "bound",
        "sides",
        "relation",
        "design",
        "stresses",
        "slope",
        "allocation",
        "weights",
    ] {
        values.push((key, py(&input[key])));
    }
    values.push(("points", points(&input["points"], accelerated)));
    let pairs: Vec<(&str, &str)> = values.iter().map(|(key, value)| (*key, value.as_str())).collect();
    Ok(Built {
        script: PythonScript { code: fill(template, &pairs), packages: vec!["numpy", "scipy"] },
        meta: input.clone(),
        input: input.clone(),
    })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The family's name.
fn family_name(meta: &Value) -> Value {
    p(match meta["family"].as_str() {
        Some("weibull") => "lpWeibull",
        Some("exponential") => "lpExponential",
        Some("lognormal") => "lpLognormal",
        Some("loglogistic") => "lpLoglogistic",
        Some("logistic") => "lpLogistic",
        Some("smallest-extreme") => "lpSmallest",
        Some("largest-extreme") => "lpLargest",
        _ => "lpNormal",
    })
}

/// The family with the shape or scale it takes as known.
fn family_known(meta: &Value) -> Value {
    let shape = num("sig5", &meta["shape"]);
    match meta["family"].as_str() {
        Some("exponential") => family_name(meta),
        Some("weibull") => m("lpWithShape", &[("family", family_name(meta)), ("v", shape)]),
        _ => m("lpWithSigma", &[("family", family_name(meta)), ("v", shape)]),
    }
}

fn percent_of(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(100.0 * v))
}

/// A list of numbers written one after another.
fn numbers(values: &Value) -> Value {
    story::numbers(values.as_array().map_or(&[], Vec::as_slice))
}

/// A test plan's result, from the engine's output and the builder's meta.
pub fn read_test_plans(meta: &Js, value: Option<&Js>) -> Option<Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (tables, curves, readings, terms) =
        if value["plan"].as_str()? == "demonstration" { demonstration_result(&meta, &value)? } else { estimation_result(&meta, &value)? };
    let (plain, details) = story::plan_story(&meta, &value);
    let mut result = json!({
        "kind": "test",
        "command": "stat.reliability.test-plans",
        "decimals": 2,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(terms),
        "plain": plain,
        "details": details,
    });
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

type Parts = (Vec<Value>, Vec<Value>, Vec<Value>, &'static [(&'static str, &'static str)]);

fn demonstration_result(meta: &Value, value: &Value) -> Option<Parts> {
    let rows = value["rows"].as_array()?;
    let log = story::is_log(meta);
    let mut tables = vec![table(
        p("lpDemoCaption"),
        &[(p("lpFailures"), "count"), (p("lpSize"), "count"), (p("lpTime"), "sig6"), (p("lpConfidence"), "sig6")],
        rows.iter().map(|row| vec![row["failures"].clone(), row["size"].clone(), row["time"].clone(), row["confidence"].clone()]).collect(),
    )];
    let mut columns = vec![(p("lpFailures"), "count"), (p("lpSize"), "count")];
    for chance in [50.0, 80.0, 90.0, 95.0] {
        columns.push((m("lpChance", &[("v", num("number", &json!(chance)))]), "sig4"));
    }
    let better = rows
        .iter()
        .zip(value["passing"].as_array()?)
        .map(|(row, needed)| {
            let mut cells = vec![row["failures"].clone(), row["size"].clone()];
            cells.extend(needed.as_array().cloned().unwrap_or_default());
            cells
        })
        .collect();
    tables.push(table(p(if log { "lpBetterRatio" } else { "lpBetterShift" }), &columns, better));
    if let Some(total) = value["total"].as_array() {
        tables.push(table(
            p("lpTotalCaption"),
            &[(p("lpFailures"), "count"), (p("lpFactor"), "sig6"), (p("lpTotal"), "sig6")],
            total.iter().map(|row| vec![row["failures"].clone(), row["factor"].clone(), row["total"].clone()]).collect(),
        ));
    }
    let mut curves = Vec::new();
    if let Some(ys) = value["curves"]["ys"].as_array() {
        let series: Vec<Value> = rows
            .iter()
            .zip(ys)
            .filter(|(_, ys)| ys.is_array())
            .map(|(row, ys)| {
                let name = m("lpPassName", &[("n", num("count", &row["size"])), ("m", num("count", &row["failures"]))]);
                json!({ "name": name, "xs": value["curves"]["xs"], "ys": ys })
            })
            .collect();
        if !series.is_empty() {
            curves.push(json!({
                "title": p("lpPassTitle"),
                "xTitle": p(if log { "lpRatioAxis" } else { "lpShiftAxis" }),
                "yTitle": p("lpPassAxis"),
                "series": series,
                "marks": [],
                "key": p("lpPassKey"),
            }));
        }
    }
    let life = num("sig6", &meta["value"]);
    let at = num("number", &meta["at"]);
    let goal = match meta["goal"].as_str() {
        Some("reliability") => m("lpGoalReliability", &[("at", at), ("value", life)]),
        Some("percentile") => m("lpGoalPercentile", &[("at", at), ("value", life)]),
        Some("mean") => m("lpGoalMean", &[("value", life)]),
        _ => m(
            match meta["family"].as_str() {
                Some("weibull") => "lpGoalScale",
                Some("exponential") => "lpGoalMean",
                Some("lognormal" | "loglogistic") => "lpGoalMedian",
                _ => "lpGoalLocation",
            },
            &[("value", life)],
        ),
    };
    let level = meta["level"].as_f64()?;
    let mut readings = vec![m("lpReadDemo", &[("family", family_known(meta)), ("level", num("number", &meta["level"])), ("goal", goal)])];
    if rows.iter().any(|row| !row["time"].is_null()) {
        readings.push(m("lpReadPass", &[("miss", num("sig4", &json!(100.0 - level)))]));
    }
    if rows.iter().any(|row| row["time"].is_null()) {
        readings.push(p("lpReadNone"));
    }
    if value["total"].is_array() {
        readings.push(p("lpReadTotal"));
    }
    Some((tables, curves, readings, &[("lpTermDemo", "lpTermDemoText"), ("lpTermRatio", "lpTermRatioText")]))
}

fn estimation_result(meta: &Value, value: &Value) -> Option<Parts> {
    let rows = value["rows"].as_array()?;
    let accelerated = value["plan"].as_str()? == "accelerated";
    let reliability = meta["target"].as_str() == Some("reliability");
    let log = story::is_log(meta);
    let (low, two) = (meta["bound"].as_str() != Some("upper"), meta["sides"].as_str() == Some("two"));
    let family = meta["family"].as_str()?;

    // The planning values.
    let mut planning = Vec::new();
    if accelerated {
        planning.push(vec![p("lpIntercept"), value["intercept"].clone()]);
        planning.push(vec![
            p(if meta["relation"].as_str() == Some("arrhenius") && log { "lpEnergy" } else { "lpSlope" }),
            value["slope"].clone(),
        ]);
    } else {
        planning.push(vec![
            p(match family {
                "weibull" => "lpCharacteristic",
                "exponential" => "lpMean",
                "lognormal" | "loglogistic" => "lpMedian",
                _ => "lpLocation",
            }),
            value["scale"].clone(),
        ]);
    }
    match family {
        "exponential" => {}
        "weibull" => planning.push(vec![p("lpShape"), value["sigma"].as_f64().map_or(Value::Null, |s| json!(1.0 / s))]),
        _ => planning.push(vec![p("lpSigma"), value["sigma"].clone()]),
    }
    let at = num(if reliability { "sig6" } else { "number" }, &meta["targetAt"]);
    planning.push(vec![m(if reliability { "lpReliability" } else { "lpPercentile" }, &[("at", at.clone())]), value["estimate"].clone()]);
    if !accelerated {
        planning.push(vec![p("lpFailing"), percent_of(&value["failing"])]);
    }
    planning.push(vec![
        p(if reliability {
            "lpUnitErrorScore"
        } else if log {
            "lpUnitError"
        } else {
            "lpUnitErrorLife"
        }),
        value["variance"].as_f64().map_or(Value::Null, |v| json!(v.sqrt())),
    ]);
    let mut tables = vec![table(p("lpPlanningCaption"), &[(p("lpItem"), "text"), (p("lpValue"), "sig6")], planning)];

    if accelerated {
        let mut columns = vec![
            (p("lpStress"), "text"),
            (
                p(match family {
                    "weibull" => "lpCharacteristic",
                    "exponential" => "lpMean",
                    "lognormal" | "loglogistic" => "lpMedian",
                    _ => "lpLocation",
                }),
                "sig6",
            ),
            (p("lpShare"), "sig5"),
            (p("lpFailing"), "sig5"),
        ];
        if log {
            columns.push((p("lpFactorHead"), "sig5"));
        }
        let cells = value["levels"]
            .as_array()?
            .iter()
            .map(|level| {
                let mut cells = vec![
                    story::stress(meta, &level["stress"]),
                    level["scale"].clone(),
                    percent_of(&level["share"]),
                    percent_of(&level["failing"]),
                ];
                if log {
                    cells.push(level["factor"].clone());
                }
                cells
            })
            .collect();
        tables.push(table(p("lpLevelsCaption"), &columns, cells));
    }

    // The plans.
    let solve = value["solve"].as_str()? == "size";
    let mut columns = Vec::new();
    if solve {
        columns.push((p("lpPrecision"), "sig6"));
    }
    columns.push((p("lpSize"), "count"));
    if two || low {
        columns.push((p("lpLower"), "sig6"));
    }
    if two || !low {
        columns.push((p("lpUpper"), "sig6"));
    }
    columns.push((p("lpDistance"), "sig6"));
    if solve {
        columns.push((p("lpConfidence"), "sig6"));
    }
    columns.push((p("lpExpected"), "sig4"));
    let expected = |row: &Value| match &row["failures"] {
        Value::Array(parts) => json!(parts.iter().filter_map(Value::as_f64).sum::<f64>()),
        other => other.clone(),
    };
    let cells = rows
        .iter()
        .map(|row| {
            let mut cells = Vec::new();
            if solve {
                cells.push(row["precision"].clone());
            }
            cells.push(row["size"].clone());
            if two || low {
                cells.push(row["lower"].clone());
            }
            if two || !low {
                cells.push(row["upper"].clone());
            }
            cells.push(row["distance"].clone());
            if solve {
                cells.push(row["confidence"].clone());
            }
            cells.push(expected(row));
            cells
        })
        .collect();
    tables.push(table(p(if accelerated { "lpAccCaption" } else { "lpEstCaption" }), &columns, cells));

    if accelerated {
        let stresses = meta["stresses"].as_array()?;
        for (caption, key, format) in [("lpUnitsCaption", "units", "count"), ("lpExpectedCaption", "failures", "sig4")] {
            let mut columns = vec![(p("lpSize"), "count")];
            columns.extend(stresses.iter().map(|v| (m("lpAt", &[("stress", story::stress(meta, v))]), format)));
            let cells: Vec<Vec<Value>> = rows
                .iter()
                .filter(|row| row[key].is_array())
                .map(|row| std::iter::once(row["size"].clone()).chain(row[key].as_array().cloned().unwrap_or_default()).collect())
                .collect();
            if !cells.is_empty() {
                tables.push(table(p(caption), &columns, cells));
            }
        }
        let best = &value["best"];
        if best.is_object() {
            tables.push(table(
                p("lpBestCaption"),
                &[(p("lpBestLow"), "text"), (p("lpBestShare"), "sig5"), (p("lpBestFailing"), "sig5"), (p("lpBestUnits"), "sig4")],
                vec![vec![
                    story::stress(meta, &best["stress"]),
                    percent_of(&best["share"]),
                    percent_of(&best["failing"]),
                    json!(story::pair_units(value)),
                ]],
            ));
        }
    }

    let mut curves = Vec::new();
    if value["curve"]["ys"].is_array() {
        let marks: Vec<Value> = rows
            .iter()
            .filter(|row| row["size"].is_number() && row["distance"].is_number())
            .map(|row| json!([row["size"], row["distance"]]))
            .collect();
        curves.push(json!({
            "title": p("lpSizeTitle"),
            "xTitle": p("lpSize"),
            "yTitle": p("lpDistance"),
            "series": [{ "name": p("lpSizeName"), "xs": value["curve"]["xs"], "ys": value["curve"]["ys"] }],
            "marks": marks,
            "fitY": true,
            "key": p("lpSizeKey"),
        }));
    }

    let mut readings = vec![m(
        "lpReadEst",
        &[
            (
                "family",
                if !accelerated && meta["known"].as_bool() == Some(true) && meta["shape"].is_number() {
                    family_known(meta)
                } else {
                    family_name(meta)
                },
            ),
            ("what", m(if reliability { "lpWhatReliability" } else { "lpWhatPercentile" }, &[("at", at)])),
            ("bound", p(if low { "lpBoundLower" } else { "lpBoundUpper" })),
            ("level", num("number", &meta["level"])),
            ("sides", p(if two { "lpTwoSided" } else { "lpOneSided" })),
        ],
    )];
    if accelerated {
        let x = p(match meta["relation"].as_str() {
            Some("arrhenius") => "lpXArrhenius",
            Some("inverse") => "lpXInverse",
            Some("log") => "lpXLog",
            _ => "lpXLinear",
        });
        readings.push(m(
            if log { "lpReadRelation" } else { "lpReadRelationLife" },
            &[("x", x), ("design", story::stress(meta, &meta["design"]))],
        ));
        readings.push(p(match meta["allocation"].as_str() {
            Some("equal") => "lpReadEqual",
            Some("given") => "lpReadGiven",
            _ => "lpReadOptimal",
        }));
        if meta["allocation"].as_str() == Some("optimal")
            && let Some(left) = value["levels"].as_array()?.iter().find(|level| level["share"].as_f64() == Some(0.0))
        {
            readings.push(m("lpReadLeft", &[("stress", story::stress(meta, &left["stress"]))]));
        }
    }
    let stops = meta["stops"].as_array().cloned().unwrap_or_default();
    let ends = numbers(&meta["stops"]);
    readings.push(match meta["censor"].as_str() {
        Some("time") if stops.len() > 1 => m("lpEndTimes", &[("t", ends)]),
        Some("time") => m("lpEndTime", &[("t", ends)]),
        Some("percent") => m("lpEndPercent", &[("t", ends)]),
        Some("inspections") => m("lpEndInspections", &[("t", ends)]),
        _ => p("lpEndNone"),
    });
    if rows.iter().any(|row| row["size"].is_null()) {
        readings.push(p("lpReadUnreachable"));
    }
    if story::few(value) {
        readings.push(p("lpReadFew"));
    }
    let terms: &[(&str, &str)] = if accelerated {
        &[("lpTermPlanning", "lpTermPlanningText"), ("lpTermCensored", "lpTermCensoredText"), ("lpTermFactor", "lpTermFactorText")]
    } else {
        &[("lpTermPlanning", "lpTermPlanningText"), ("lpTermCensored", "lpTermCensoredText")]
    };
    Some((tables, curves, readings, terms))
}
