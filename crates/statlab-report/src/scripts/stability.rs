//! Stat › Reliability/Survival › Stability study (P11): Python that repeats statlab-engine's
//! `stability.rs`, exactly in fractions for fixed batches and with NumPy's matrices for random ones,
//! the engine's input from the worksheet, and the reader that turns the engine's output into a
//! "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::variable_name;
use super::graphs::group_index;
use super::power::NCT;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, fill, finite, json_text, json_texts, py_bool, values_of};
use crate::views::plain::stability as story;

/// The most batches of a study, as the engine takes them.
const MOST_BATCHES: usize = 100;
/// The most batches drawn together.
const MOST_DRAWN: usize = 12;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct StabilitySettings {
    pub response: usize,
    pub time: usize,
    pub batch: Option<usize>,
    /// The settings that are not columns, as they came.
    pub rest: Value,
}

const CODE: &str = r#"# Stability study, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import json
import math
from fractions import Fraction

import numpy as np
from scipy import integrate, optimize, special, stats

${data}
random = ${random}  # the batches as a random sample of all to come, or as they are
lower, upper = ${lower}, ${upper}  # the specification
change = ${change}  # with two limits: whether the response is known to only fall or only rise
percent = ${percent}  # the percent of the units to keep inside; None for the mean
level = ${level}  # the confidence, in percent
alpha = ${alpha}  # the level of the tests for pooling the batches

rows = [i for i, v in enumerate(zip(response, time, batch)) if None not in v]
used = [k for k in range(len(names)) if any(batch[i] == k for i in rows)]
exact = [Fraction(response[i]) for i in rows]
months = [Fraction(time[i]) for i in rows]
if min(months) < 0:
    raise ValueError("The times must be 0 or more.")
own = [used.index(batch[i]) for i in rows]
n, k = len(rows), len(used)
if random and k < 3:
    raise ValueError("Random batches need three batches at least.")
last = max(months)
limits = [(Fraction(v), sign) for v, sign, out in ((lower, 1, "rises"), (upper, -1, "falls"))
          if v is not None and (None in (lower, upper) or change != out)]
miss = (100 - level) / 100 / len(limits)
z = None if percent is None else -special.ndtri((100 - percent) / 100)


def to_float(v):
    return None if v is None else float(v)


def root_of(v):
    """√v of a fraction, whatever its size."""
    if v == 0:
        return 0.0
    k = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    return math.ldexp(math.sqrt(v / Fraction(4) ** k), k)


# ---- The noncentral t, for a percentile's bound -------------------------------------------------
${nct}

def factor(df, shift):
    """k with P(line − k·se ≤ percentile) = 1 − miss: Student's t for the mean (a shift of 0)."""
    if shift == 0:
        return -float(special.stdtrit(df, miss))
    f = lambda t: math.log(nct_tail(t, df, shift, True)) - math.log(miss)
    guess = float(stats.nct.isf(miss, df, shift))
    guess, gap = guess if math.isfinite(guess) else shift, 1e-7
    while f(guess - gap * abs(guess)) < 0 or f(guess + gap * abs(guess)) > 0:
        gap *= 10
    return optimize.brentq(f, guess - gap * abs(guess), guess + gap * abs(guess), xtol=1e-300, rtol=1e-15)


# ---- Where a bound first meets a limit ----------------------------------------------------------
def reach(at, x):
    """How far the bound lies from the line at a time."""
    line, se, spread, df = at(x)
    return factor(df, 0 if z is None else z * spread / se) * se if se > 0 else 0.0


def shelf(at):
    """The state, the time and the limit: "found", "never", or "outside" from the start."""
    first = ("never", None, None)
    for limit, sign in limits:
        side = "lower" if sign > 0 else "upper"

        def inside(x):
            line, se, spread, df = at(x)
            gap = float(sign * (line - limit))
            if se == 0:
                return gap
            if z is None:
                return gap - factor(df, 0) * se
            return math.log(miss) - math.log(max(nct_tail(gap / se, df, z * spread / se, True), 1e-300))

        if inside(0.0) < 0:
            return "outside", None, side
        before, step = 0.0, 1
        while step <= 100_000:
            x = float(last) / 20 * step
            if inside(x) < 0:
                life = optimize.brentq(inside, before, x, xtol=1e-300, rtol=1e-15)
                if first[1] is None or life < first[1]:
                    first = ("found", life, side)
                break
            before, step = x, step + 1 if step < 100 else step * 2
    return first


def meets(at_zero, slope):
    """Where a line itself meets a limit."""
    times = [(limit - at_zero) / slope for limit, sign in limits if sign * slope < 0]
    return min((float(t) for t in times if t >= 0), default=None)


def curve(at, life):
    end = float(last) if life is None else max(float(last), min(1.1 * life, 3 * float(last)))
    xs = [end * k / 40 for k in range(41)]
    line, far = [float(at(x)[0]) for x in xs], [reach(at, x) for x in xs]
    signs = [sign for _, sign in limits]
    return {"xs": xs, "fit": line, "lower": [a - b for a, b in zip(line, far)] if 1 in signs else None,
            "upper": [a + b for a, b in zip(line, far)] if -1 in signs else None}, end


# ---- Straight lines, exactly in fractions -------------------------------------------------------
def sums(places):
    """The number, means and sums of squares and products of some rows."""
    m = len(places)
    mx, my = sum(months[i] for i in places) / m, sum(exact[i] for i in places) / m
    product = lambda a, ma, b, mb: sum((a[i] - ma) * (b[i] - mb) for i in places)
    return m, mx, my, product(months, mx, months, mx), product(months, mx, exact, my), product(exact, my, exact, my)


each = [sums([i for i in range(n) if own[i] == j]) for j in range(k)]
total = sums(range(n))
xx, xy = sum(s[3] for s in each), sum(s[4] for s in each)
# Each line: its mean, its middle time, its slope, and what the variance at a time is made of.
models = {
    "separate": [(s[2], s[1], s[4] / s[3], s[0], s[3]) for s in each],
    "parallel": [(s[2], s[1], xy / xx, s[0], xx) for s in each],
    "pooled": [(total[2], total[1], total[4] / total[3], n, total[3])],
}
spent = {"separate": 2 * k, "parallel": k + 1, "pooled": 2}


def line_of(model, j):
    return models[model][j if len(models[model]) > 1 else 0]


def value_at(line, x):
    return line[0] + line[2] * (x - line[1])


def leverage(line, x):
    return Fraction(1, line[3]) + (x - line[1]) ** 2 / line[4]


def error(model):
    left = sum((y - value_at(line_of(model, j), x)) ** 2 for x, y, j in zip(months, exact, own))
    return left if left > sum(y * y for y in exact) * Fraction(2) ** -100 else Fraction(0)


errors = {model: error(model) for model in models}


def lines_study(model, tests):
    """The shelf life from lines fitted by least squares."""
    df = n - spent[model]
    variance = errors[model] / df
    s = root_of(variance)

    def bound(line):
        return lambda x: (value_at(line, Fraction(x)), root_of(variance * leverage(line, Fraction(x))), s, df)

    lines = []
    for j, line in enumerate(models[model]):
        state, life, limit = shelf(bound(line))
        start = value_at(line, 0)
        lines.append({"batch": names[used[j]] if len(models[model]) > 1 else None, "intercept": to_float(start), "interceptSe": bound(line)(0)[1],
                      "slope": to_float(line[2]), "slopeSe": root_of(variance / line[4]), "meets": meets(start, line[2]),
                      "life": life, "state": state, "limit": limit})
    outside = [j for j, line in enumerate(lines) if line["state"] == "outside"]
    found = [j for j, line in enumerate(lines) if line["state"] == "found"]
    shortest = outside[0] if outside else min(found, key=lambda j: lines[j]["life"], default=0)
    chosen = lines[shortest]
    fits, residuals, unusual, press = [], [], [], Fraction(0)
    for i, x, y, j in zip(rows, months, exact, own):
        line = line_of(model, j)
        fit, h = value_at(line, x), leverage(line, x)
        e = y - fit if errors[model] else Fraction(0)
        standardized = float(e) / (s * root_of(1 - h)) if s > 0 and 1 - h > 1e-10 else None
        press = None if press is None or 1 - h <= 1e-10 else press + (e / (1 - h)) ** 2
        fits.append(to_float(fit))
        residuals.append(to_float(e))
        large, far = standardized is not None and abs(standardized) > 2, h > min(3 * spent[model] / n, 0.99)
        if large or far:
            unusual.append({"row": i + 1, "batch": names[batch[i]], "time": to_float(x), "y": to_float(y), "fit": fits[-1],
                            "residual": residuals[-1], "standardized": standardized, "large": large, "far": far})
    drawn, end = curve(bound(models[model][shortest]), chosen["life"])
    full = errors["separate"] / (n - 2 * k)
    whole = total[5]
    return {
        "n": n, "batches": [{"name": names[used[j]], "n": s_[0]} for j, s_ in enumerate(each)], "lastTime": to_float(last),
        "model": model if k > 1 else "single", "tests": tests,
        "error": None if random else {"df": n - 2 * k, "ss": to_float(errors["separate"]), "ms": to_float(full)},
        "total": None if random else {"df": n - 1, "ss": to_float(whole)},
        "s": s, "df": df, "rSquared": to_float(1 - errors[model] / whole) if whole else None,
        "rSquaredAdj": to_float(1 - errors[model] / df * (n - 1) / whole) if whole else None,
        "rSquaredPred": to_float(1 - press / whole) if whole and press is not None else None,
        "lines": lines, "shortest": shortest, "life": chosen["life"], "state": chosen["state"], "limit": chosen["limit"],
        "fits": fits, "residuals": residuals, "unusual": unusual, "curve": drawn, "reach": end,
    }


def fixed():
    """The batches as they are: may they share a slope, and then a line?"""
    mse = errors["separate"] / (n - 2 * k)

    def test(term, gained, df):
        gained = max(gained, Fraction(0))
        f = gained / df / mse if mse else None
        df2 = n - 2 * k
        p = float(special.betainc(df2 / 2, df / 2, float(1 / (1 + f * Fraction(df, df2))))) if mse else float(gained == 0)
        return {"term": term, "df": df, "ss": to_float(gained), "ms": to_float(gained / df), "f": to_float(f), "p": p}

    tests = [test("time", total[5] - errors["pooled"], 1)]
    if k == 1:
        return lines_study("pooled", tests)
    tests.append(test("batch", errors["pooled"] - errors["parallel"], k - 1))
    tests.append(test("interaction", errors["parallel"] - errors["separate"], k - 1))
    return lines_study("separate" if tests[2]["p"] < alpha else "parallel" if tests[1]["p"] < alpha else "pooled", tests)


# ---- Batches as a random sample, by restricted maximum likelihood -------------------------------
def scaled():
    """The rows in units of powers of two, the responses less their mean: for the matrices."""
    unit = 2.0 ** math.ceil(math.log2(float(last)))
    middle = sum(exact) / n
    size = max(abs(y - middle) for y in exact)
    size = Fraction(2) ** (size.numerator.bit_length() - size.denominator.bit_length())
    return unit, middle, size, np.array([float(x) for x in months]) / unit, np.array([float((y - middle) / size) for y in exact])


def restricted(slopes):
    """The components of σ², of the batches and, if `slopes`, of their slopes, with the highest
    restricted likelihood; and what the bound needs from them, in the scaled units."""
    unit, middle, size, x, y = scaled()
    same = np.equal.outer(own, own).astype(float)
    parts = [np.eye(n), same, same * np.outer(x, x)]
    X = np.column_stack([np.ones(n), x])

    def look(c):
        V = sum(v * part for v, part in zip(c, parts))
        inverse = np.linalg.inv(V)
        C = np.linalg.inv(X.T @ inverse @ X)
        P = inverse - inverse @ X @ C @ X.T @ inverse
        deviance = np.linalg.slogdet(V)[1] - np.linalg.slogdet(C)[1] + y @ P @ y + (n - 2) * math.log(2 * math.pi)
        return deviance, C, P, C @ X.T @ inverse @ y

    def ratios(theta):
        """−2 ln L at the ratios of the components to σ², with the best σ²."""
        V = parts[0] + theta[0] * parts[1] + theta[1] * parts[2]
        inverse = np.linalg.inv(V)
        A = X.T @ inverse @ X
        r = y - X @ np.linalg.solve(A, X.T @ inverse @ y)
        error = float(r @ inverse @ r) / (n - 2)
        return (n - 2) * math.log(error) + np.linalg.slogdet(V)[1] + np.linalg.slogdet(A)[1], error

    # Where to begin: the lowest hollows of a grid, each followed down by Nelder and Mead's simplex.
    grid = [math.exp(1.5 * k) for k in range(-6, 13)]
    tries = [(a, 0.0) for a in grid] + ([(0.0, d) for d in grid] + [(a, d) for a in grid for d in grid] if slopes else [])
    best, theta = ratios((0.0, 0.0))[0], (0.0, 0.0)
    for start in sorted(tries, key=lambda t: ratios(t)[0])[:8]:
        free = [i for i in (0, 1) if start[i] > 0]

        def of(logs):
            out = [0.0, 0.0]
            for i, v in zip(free, logs):
                out[i] = math.exp(min(max(v, -50.0), 50.0))
            return out

        found = optimize.minimize(lambda v: ratios(of(v))[0], [math.log(start[i]) for i in free], method="Nelder-Mead",
                                  options={"xatol": 1e-8, "fatol": 1e-12, "maxiter": 2000})
        if found.fun < best - 1e-9:
            best, theta = found.fun, [v if v > 1e-10 else 0.0 for v in of(found.x)]

    # Newton's method on the exact slopes, over the components above 0.
    error = ratios(theta)[1]
    c = np.array([error, error * theta[0], error * theta[1]])
    on = [i for i in range(3) if c[i] > 0]
    for _ in range(50):
        P = look(c)[2]
        PV, Py = [P @ part for part in parts], P @ y
        slope = np.array([np.trace(PV[i]) - Py @ parts[i] @ Py for i in on])
        curvature = np.array([[2 * Py @ parts[i] @ P @ parts[j] @ Py - np.sum(PV[i] * PV[j].T) for j in on] for i in on])
        step = np.linalg.solve(curvature, slope)
        c[on] -= step
        if np.all(np.abs(step) < 1e-12 * c[on]):
            break
    covariance = np.zeros((3, 3))
    covariance[np.ix_(on, on)] = np.linalg.inv(curvature / 2)
    deviance, C, P, beta = look(c)
    # Back to a likelihood of the data's own units.
    deviance += (n - 2) * 2 * (math.log(size.numerator) - math.log(size.denominator)) + 2 * math.log(unit)
    return {"c": c, "covariance": covariance, "deviance": deviance, "C": C, "beta": beta, "Py": P @ y,
            "unit": unit, "middle": middle, "size": size, "x": x}


def randoms():
    """The batches as a sample: do their slopes vary, and do their levels?"""
    if errors["separate"] == 0:
        raise ValueError("Every value lies exactly on its batch's line, so there is no scatter to estimate.")
    both, shifts = restricted(True), restricted(False)
    df = n - 2
    ln = lambda v: math.log(v.numerator) - math.log(v.denominator)
    one = df * (ln(errors["pooled"]) - math.log(df) + 1 + math.log(2 * math.pi)) + math.log(n) + ln(total[3])

    def test(term, less, more):
        gained = max(less - more, 0.0)
        gained = 0.0 if gained < 1e-11 * max(abs(less), 1) else gained
        # A variance cannot fall below 0: half a chi-square's chance.
        return {"term": term, "ratio": gained, "p": float(special.ndtr(-math.sqrt(gained))) if gained else 1.0, "minusTwoLogL": more}

    tests = [test("interaction", shifts["deviance"], both["deviance"]), test("batch", one, shifts["deviance"])]
    if tests[0]["p"] >= alpha and tests[1]["p"] >= alpha:
        return {**lines_study("pooled", tests), "components": None}
    model, fit = ("separate", both) if tests[0]["p"] < alpha else ("parallel", shifts)
    c, C, beta, unit, size = fit["c"], fit["C"], fit["beta"], fit["unit"], fit["size"]
    own_units = lambda v, power=1, times=0: float(Fraction(float(v)) * size**power / Fraction(unit) ** times)

    def at(t):
        u = float(t) / unit
        g = np.array([1.0, 1.0, u * u])
        spread = float(g @ c)
        line = fit["middle"] + Fraction(float(beta[0] + beta[1] * u)) * size
        # A value's variance over batches and errors, with Satterthwaite's degrees of freedom.
        return line, own_units(math.sqrt(C[0, 0] + 2 * u * C[0, 1] + u * u * C[1, 1])), own_units(math.sqrt(spread)), \
            2 * spread**2 / float(g @ fit["covariance"] @ g)

    state, life, limit = shelf(at)
    drawn, end = curve(at, life)
    lines = []
    for j in range(k):
        here = [i for i in range(n) if own[i] == j]
        shift, tilt = c[1] * sum(fit["Py"][here]), c[2] * sum(fit["x"][here] * fit["Py"][here])
        lines.append((fit["middle"] + Fraction(float(beta[0] + shift)) * size, Fraction(float(beta[1] + tilt)) * size / Fraction(unit)))
    fits = [lines[j][0] + lines[j][1] * x for j, x in zip(own, months)]
    se = [math.sqrt(fit["covariance"][i, i]) for i in range(3)]
    slopes = model == "separate"
    start, slope = fit["middle"] + Fraction(float(beta[0])) * size, Fraction(float(beta[1])) * size / Fraction(unit)
    return {
        "n": n, "batches": [{"name": names[used[j]], "n": s_[0]} for j, s_ in enumerate(each)], "lastTime": to_float(last),
        "model": model, "tests": tests,
        "components": {"batch": own_units(c[1], 2), "batchSe": own_units(se[1], 2), "interaction": own_units(c[2], 2, 2) if slopes else None,
                       "interactionSe": own_units(se[2], 2, 2) if slopes else None, "error": own_units(c[0], 2), "errorSe": own_units(se[0], 2)},
        "minusTwoLogL": fit["deviance"],
        "mean": {"intercept": float(start), "interceptSe": own_units(math.sqrt(C[0, 0])), "slope": float(slope),
                 "slopeSe": own_units(math.sqrt(C[1, 1]), 1, 1), "meets": meets(start, slope)},
        "lines": [{"batch": names[used[j]], "intercept": float(a), "slope": float(b)} for j, (a, b) in enumerate(lines)],
        "life": life, "state": state, "limit": limit, "df": at(end if life is None else life)[3],
        "fits": [float(f) for f in fits], "residuals": [float(y - f) for y, f in zip(exact, fits)], "curve": drawn, "reach": end,
    }


result = randoms() if random else fixed()
"#;

fn literal(value: &Value) -> String {
    value.as_f64().map_or("None".to_owned(), js::number_to_string)
}

/// The run of a stability study: its Python, its meta and the engine's input.
pub fn stability_script(
    worksheet: &Worksheet,
    settings: &StabilitySettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let read = |index: usize| -> Vec<Option<f64>> { values_of(worksheet, index).iter().map(finite).collect() };
    let (mut response, mut time) = (read(settings.response), read(settings.time));
    let rows = response.iter().zip(&time).rposition(|(y, x)| y.is_some() && x.is_some()).map_or(0, |i| i + 1);
    response.truncate(rows);
    time.truncate(rows);
    let batches = match settings.batch {
        Some(column) => Some(group_index(worksheet, Some(column), regional, natural).ok_or("The batch column is not in the worksheet.")?),
        None => None,
    };
    let (names, batch) = match &batches {
        Some(groups) => {
            // The batches measured, in their own order.
            let of: Vec<Option<usize>> =
                (0..rows).map(|i| groups.of.get(i).copied().flatten().filter(|_| response[i].is_some() && time[i].is_some())).collect();
            let used: Vec<usize> = (0..groups.labels.len()).filter(|k| of.contains(&Some(*k))).collect();
            if used.len() > MOST_BATCHES {
                return Err(format!("A stability study takes at most {MOST_BATCHES} batches; {} has {}.", groups.name, used.len()));
            }
            let place = |k: usize| used.iter().position(|u| *u == k);
            (used.iter().map(|k| groups.labels[*k].clone()).collect(), Some(of.into_iter().map(|k| k.and_then(place)).collect::<Vec<_>>()))
        }
        None => (vec![], None),
    };
    let rest = &settings.rest;
    let random = rest["batches"] == "random";
    let input = json!({
        "response": response, "time": time, "batch": batch, "names": names, "random": random,
        "lower": rest["lower"], "upper": rest["upper"], "change": rest["change"], "percent": rest["percent"],
        "level": rest["level"], "alpha": rest["alpha"],
    });
    let list = |values: &[Option<f64>]| -> String {
        let cells: Vec<String> = values.iter().map(|v| v.map_or("None".to_owned(), js::number_to_string)).collect();
        let lines: Vec<String> = cells.chunks(12).map(|line| format!("    {},\n", line.join(", "))).collect();
        format!("[\n{}]", lines.concat())
    };
    let places: Vec<Option<f64>> = match &batch {
        Some(batch) => batch.iter().map(|k| k.map(|k| k as f64)).collect(),
        None => vec![Some(0.0); rows],
    };
    let data = format!(
        "# The response, its time and its batch, by its place in the names from 0 (None where a cell is empty).\nresponse = {}\ntime = {}\nbatch = {}\nnames = {}",
        list(&response),
        list(&time),
        list(&places),
        if batch.is_some() { json_texts(&names) } else { "[\"\"]".to_owned() },
    );
    let values = [
        ("data", data),
        ("random", py_bool(random).to_owned()),
        ("lower", literal(&rest["lower"])),
        ("upper", literal(&rest["upper"])),
        ("change", json_text(rest["change"].as_str().unwrap_or("either"))),
        ("percent", literal(&rest["percent"])),
        ("level", literal(&rest["level"])),
        ("alpha", literal(&rest["alpha"])),
        ("nct", NCT.to_owned()),
    ];
    let pairs: Vec<(&str, &str)> = values.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let points: Vec<Value> = (0..rows)
        .filter_map(|i| {
            let k = match &batch {
                Some(batch) => batch[i]?,
                None => 0,
            };
            Some(json!([time[i]?, response[i]?, k]))
        })
        .collect();
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "time": variable_name(worksheet, settings.time),
        "batch": settings.batch.map(|column| variable_name(worksheet, column)),
        "points": points,
        "random": random, "lower": rest["lower"], "upper": rest["upper"], "change": rest["change"], "percent": rest["percent"],
        "level": rest["level"], "alpha": rest["alpha"], "unit": rest["unit"], "residuals": rest["residuals"],
    });
    Ok(Built { script: PythonScript { code: fill(CODE, &pairs), packages: vec!["numpy", "scipy"] }, meta, input })
}

/// A stability study's result, from the engine's output and the builder's meta.
pub fn read_stability(meta: &Js, value: Option<&Js>) -> Option<Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let random = !value["components"].is_null();
    let level = num("number", &meta["level"]);
    let unit = |key: &str| m(key, &[("unit", story::units(&meta))]);
    let lines = value["lines"].as_array()?;
    let model = value["model"].as_str()?;
    let limit_name = |side: &Value| match side.as_str() {
        Some("lower") => p("sbLowerLimit"),
        Some("upper") => p("sbUpperLimit"),
        _ => json!("–"),
    };
    let life_row = |name: Value, row: &Value| {
        let note = match row["state"].as_str() {
            Some("outside") => p("sbOutside"),
            Some("never") => p("sbNever"),
            _ => limit_name(&row["limit"]),
        };
        vec![name, row["meets"].clone(), row["life"].clone(), note]
    };
    let batch_name = |row: &Value| if row["batch"].is_string() { row["batch"].clone() } else { p("sbAllBatches") };

    let mut tables = Vec::new();
    let columns = [(p("sbBatch"), "text"), (unit("sbMeets"), "sig6"), (unit("sbLife"), "sig6"), (p("sbLimitMet"), "text")];
    let mut cells: Vec<Vec<Value>> = Vec::new();
    if random {
        let mut row = value["mean"].clone();
        for key in ["life", "state", "limit"] {
            row[key] = value[key].clone();
        }
        cells.push(life_row(p("sbEveryBatch"), &row));
    } else {
        cells.extend(lines.iter().map(|row| life_row(batch_name(row), row)));
        if lines.len() > 1 {
            let mut shortest = lines[value["shortest"].as_u64()? as usize].clone();
            shortest["meets"] = Value::Null;
            cells.push(life_row(p("sbStudy"), &shortest));
        }
    }
    let caption = if meta["percent"].is_null() { "sbLifeCaption" } else { "sbLifeCaptionPercent" };
    tables.push(table(m(caption, &[("level", level.clone()), ("percent", num("number", &meta["percent"]))]), &columns, cells));

    // Whether the batches may share a slope and a line.
    let term = |name: &str| match name {
        "time" => p("sbTermTime"),
        "batch" => p("sbTermBatch"),
        _ => p("sbTermInteraction"),
    };
    let tests = value["tests"].as_array()?;
    if value["error"].is_object() {
        let columns = [
            (p("sbSource"), "text"),
            (p("sbDf"), "count"),
            (p("sbSs"), "sig6"),
            (p("sbMs"), "sig6"),
            (p("sbF"), "fixed2"),
            (p("sbP"), "p"),
        ];
        let mut cells: Vec<Vec<Value>> = tests
            .iter()
            .map(|t| {
                vec![
                    term(t["term"].as_str().unwrap_or_default()),
                    t["df"].clone(),
                    t["ss"].clone(),
                    t["ms"].clone(),
                    t["f"].clone(),
                    t["p"].clone(),
                ]
            })
            .collect();
        let error = &value["error"];
        cells.push(vec![p("sbError"), error["df"].clone(), error["ss"].clone(), error["ms"].clone(), Value::Null, Value::Null]);
        cells.push(vec![p("sbTotal"), value["total"]["df"].clone(), value["total"]["ss"].clone(), Value::Null, Value::Null, Value::Null]);
        tables.push(table(p(if tests.len() > 1 { "sbTestsCaption" } else { "sbTestsCaptionOne" }), &columns, cells));
    } else {
        let cells = tests
            .iter()
            .map(|t| {
                vec![
                    p(if t["term"] == "interaction" { "sbSlopesVary" } else { "sbLevelsVary" }),
                    t["ratio"].clone(),
                    t["minusTwoLogL"].clone(),
                    t["p"].clone(),
                ]
            })
            .collect();
        let columns = [(p("sbTest"), "text"), (p("sbRatio"), "sig5"), (p("sbDeviance"), "sig6"), (p("sbP"), "p")];
        tables.push(table(p("sbRandomTestsCaption"), &columns, cells));
    }

    if random {
        let parts = &value["components"];
        let mut cells = vec![vec![p("sbLevels"), parts["batch"].clone(), parts["batchSe"].clone()]];
        if parts["interaction"].is_number() {
            cells.push(vec![p("sbSlopes"), parts["interaction"].clone(), parts["interactionSe"].clone()]);
        }
        cells.push(vec![p("sbWithin"), parts["error"].clone(), parts["errorSe"].clone()]);
        tables.push(table(p("sbComponentsCaption"), &[(p("sbSource"), "text"), (p("sbVariance"), "sig6"), (p("sbSe"), "sig6")], cells));
        let mean = &value["mean"];
        let mut cells = vec![vec![p("sbAverageLine"), mean["intercept"].clone(), mean["slope"].clone()]];
        cells.push(vec![p("sbSe"), mean["interceptSe"].clone(), mean["slopeSe"].clone()]);
        cells.extend(lines.iter().map(|row| vec![batch_name(row), row["intercept"].clone(), row["slope"].clone()]));
        tables.push(table(
            p("sbRandomLinesCaption"),
            &[(p("sbBatch"), "text"), (p("sbIntercept"), "sig6"), (unit("sbSlope"), "sig6")],
            cells,
        ));
    } else {
        let columns =
            [(p("sbBatch"), "text"), (p("sbIntercept"), "sig6"), (p("sbSe"), "sig4"), (unit("sbSlope"), "sig6"), (p("sbSe"), "sig4")];
        let cells = lines
            .iter()
            .map(|row| {
                vec![batch_name(row), row["intercept"].clone(), row["interceptSe"].clone(), row["slope"].clone(), row["slopeSe"].clone()]
            })
            .collect();
        tables.push(table(p("sbLinesCaption"), &columns, cells));
        let percent = |key: &str| value[key].as_f64().map_or(Value::Null, |v| json!(100.0 * v));
        tables.push(table(
            p("sbFitCaption"),
            &[(p("sbS"), "sig6"), (p("sbDf"), "count"), (p("sbR2"), "fixed2"), (p("sbR2Adj"), "fixed2"), (p("sbR2Pred"), "fixed2")],
            vec![vec![value["s"].clone(), value["df"].clone(), percent("rSquared"), percent("rSquaredAdj"), percent("rSquaredPred")]],
        ));
        let unusual = value["unusual"].as_array()?;
        if !unusual.is_empty() {
            let columns = [
                (p("sbRow"), "count"),
                (p("sbBatch"), "text"),
                (unit("sbTime"), "sig6"),
                (p("sbMeasured"), "sig6"),
                (p("sbFit"), "sig6"),
                (p("sbResidual"), "sig4"),
                (p("sbStandardized"), "fixed2"),
                (p("sbWhy"), "text"),
            ];
            let cells = unusual
                .iter()
                .map(|u| {
                    let why = match (u["large"] == true, u["far"] == true) {
                        (true, true) => "sbBoth",
                        (true, false) => "sbLarge",
                        _ => "sbFar",
                    };
                    let batch = u["batch"].as_str().filter(|name| !name.is_empty()).map_or(json!("–"), |name| json!(name));
                    let mut cells = vec![u["row"].clone(), batch];
                    cells.extend(["time", "y", "fit", "residual", "standardized"].map(|key| u[key].clone()));
                    cells.push(p(why));
                    cells
                })
                .collect();
            tables.push(table(p("sbUnusualCaption"), &columns, cells));
        }
    }

    // The line that sets the shelf life, with its bound, the limits and the data it rests on.
    let points = meta["points"].as_array()?;
    let end = value["reach"].as_f64()?;
    let limits: Vec<(Value, f64)> = [("sbLowerLimit", &meta["lower"]), ("sbUpperLimit", &meta["upper"])]
        .iter()
        .filter_map(|(key, v)| Some((p(key), v.as_f64()?)))
        .collect();
    let curve = &value["curve"];
    let bound_name = if meta["percent"].is_null() {
        m("sbBound", &[("level", level.clone())])
    } else {
        m("sbBoundPercent", &[("level", level.clone()), ("percent", num("number", &meta["percent"]))])
    };
    let chosen = value["shortest"].as_u64().map(|k| k as usize).filter(|_| lines.len() > 1 && !random);
    let name = match chosen {
        Some(k) => m("sbLineOf", &[("batch", lines[k]["batch"].clone())]),
        None => p(if random { "sbAverageLine" } else { "sbLine" }),
    };
    let mut series = vec![json!({ "name": name, "xs": curve["xs"], "ys": curve["fit"] })];
    for key in ["lower", "upper"] {
        if curve[key].is_array() {
            series.push(json!({ "name": bound_name, "xs": curve["xs"], "ys": curve[key], "dashed": true, "color": 1 }));
        }
    }
    let limit_lines = |series: &mut Vec<Value>| {
        for (name, at) in &limits {
            series.push(json!({ "name": name, "xs": [0, end], "ys": [at, at], "color": 2 }));
        }
    };
    limit_lines(&mut series);
    if let (Some(life), Some(met)) = (value["life"].as_f64(), value["limit"].as_str().and_then(|side| meta[side].as_f64())) {
        // Up or down from the limit to the line, where the bound meets it.
        let ys = curve["fit"].as_array()?;
        let xs = curve["xs"].as_array()?;
        let (x0, x1) = (xs[0].as_f64()?, xs[xs.len() - 1].as_f64()?);
        let (y0, y1) = (ys[0].as_f64()?, ys[ys.len() - 1].as_f64()?);
        let line = y0 + (y1 - y0) * ((life - x0) / (x1 - x0));
        series.push(json!({ "name": p("sbLifeLine"), "xs": [life, life], "ys": [met, line], "dashed": true, "color": 3 }));
    }
    let marks = |which: Option<usize>| -> Vec<Value> {
        points.iter().filter(|q| which.is_none_or(|k| q[2].as_u64() == Some(k as u64))).map(|q| json!([q[0], q[1]])).collect()
    };
    let mut curves = vec![json!({
        "title": match chosen {
            Some(k) => m("sbShelfTitleOf", &[("batch", lines[k]["batch"].clone())]),
            None => p("sbShelfTitle"),
        },
        "xTitle": unit("sbTimeAxis"), "yTitle": m("sbName", &[("name", meta["response"].clone())]), "series": series, "marks": marks(chosen), "fitY": true,
        "key": p(if chosen.is_some() { "sbShelfKeyOf" } else { "sbShelfKey" }),
    })];
    if lines.len() > 1 && lines.len() <= MOST_DRAWN {
        let mut series: Vec<Value> = lines
            .iter()
            .enumerate()
            .filter_map(|(k, row)| {
                let (start, slope) = (row["intercept"].as_f64()?, row["slope"].as_f64()?);
                Some(json!({ "name": row["batch"], "xs": [0, end], "ys": [start, start + slope * end], "color": k }))
            })
            .collect();
        for (name, at) in &limits {
            series.push(json!({ "name": name, "xs": [0, end], "ys": [at, at], "dashed": true, "color": lines.len() }));
        }
        curves.push(json!({
            "title": p("sbLinesTitle"), "xTitle": unit("sbTimeAxis"), "yTitle": m("sbName", &[("name", meta["response"].clone())]), "series": series, "marks": marks(None),
            "fitY": true, "key": p(if random { "sbLinesKeyRandom" } else { "sbLinesKey" }),
        }));
    }
    let (more, histograms) = if meta["residuals"] == true { residual_plots(&value) } else { (vec![], vec![]) };
    curves.extend(more);

    let (plain, details) = story::stability_story(&meta, &value);
    let mut result = json!({
        "kind": "test",
        "command": "stat.reliability.stability",
        "decimals": 2,
        "tables": tables,
        "curves": curves,
        "readings": story::readings(&meta, &value),
        "glossary": glossary(&[("sbTermLife", "sbTermLifeText"), ("sbTermBound", "sbTermBoundText"), ("sbTermPool", "sbTermPoolText")]),
        "plain": plain,
        "details": details,
    });
    if model != "none" && !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
