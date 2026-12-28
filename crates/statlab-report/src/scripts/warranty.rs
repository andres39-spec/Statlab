//! Stat › Reliability/Survival › Warranty analysis (P11): Python that repeats statlab-engine's
//! `warranty.rs` with NumPy and SciPy, the engine's input from the worksheet, and the reader that
//! turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::json::Js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::{Built, PythonScript, fill, finite, json_text, values_of};
use crate::views::plain::warranty as story;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct WarrantySettings {
    /// "triangle" or "intervals".
    pub layout: String,
    pub shipments: Option<usize>,
    pub returns: Vec<usize>,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub frequency: Option<usize>,
    /// The settings that are not columns, as they came.
    pub rest: Value,
}

const CODE: &str = r#"# Warranty analysis, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import optimize, special

${data}
family = ${family}
given, shape, scale = ${given}, ${shape}, ${scale}  # the parameters, if given rather than fitted
warranty = ${warranty}  # its length in periods, or None
ages = ${ages}  # ages to give the share returned at
periods = ${periods}  # periods to forecast
production = ${production}  # units to be shipped in each of them; one number repeats
cost = ${cost}  # of a return, or None
level = ${level}  # the confidence level, in percent

np.seterr(all="ignore")
BASE = {"weibull": "sev", "exponential": "sev", "lognormal": "normal", "loglogistic": "logistic"}[family]

# Units that came back as (start, end, units, age their batch has reached), and units still in use as {age: units}.
returned, running, history = [], {}, []
if layout == "triangle":
    while shipments and shipments[-1] is None and all(cell is None for cell in returns[-1]):
        shipments, returns = shipments[:-1], returns[:-1]
    columns = max(map(len, returns), default=0)
    if len(shipments) > columns:
        raise ValueError("There are more batches than columns of returns.")
    history = [0] * columns
    for i, (shipped, row) in enumerate(zip(shipments, returns)):
        if shipped is None or shipped < 0 or shipped % 1:
            raise ValueError(f"In row {i + 1}, the units shipped must be a whole number of 0 or more.")
        age = columns - i
        for j, back in enumerate(row):
            if not back:
                continue
            a = j - i + 1 if cells == "calendar" else j + 1
            if back < 0 or back % 1 or not 1 <= a <= age:
                raise ValueError(f"In row {i + 1}, the returns do not fit the batch's age.")
            history[i + a - 1] += back
            returned.append((a - 1, a, back, age))
            shipped -= back
        if shipped < 0:
            raise ValueError(f"In row {i + 1}, more units came back than were shipped.")
        running[age] = running.get(age, 0) + shipped
else:
    for start, end, units in zip(starts, ends, frequencies or [1] * len(starts)):
        if not units or (start is None and end is None):
            continue
        if units < 0 or units % 1 or min(v for v in (start, end) if v is not None) < 0 or end == 0:
            raise ValueError("Ages must be above 0 and frequencies whole numbers of 0 or more.")
        if end is None:
            running[start] = running.get(start, 0) + units
        elif (start or 0) > end:
            raise ValueError("An interval's end comes before its start.")
        else:
            returned.append((start or 0, end, units, end))

# No unit counts past its warranty: one returned later counts as in use when its warranty ended.
late, cap = 0, math.inf if warranty is None else warranty
kept = []
for a, b, n, reached in returned:
    if a > cap or (a >= cap and a < b):
        late += n
        running[cap] = running.get(cap, 0) + n
    else:
        kept.append((a, b, n, min(reached, cap if layout == "triangle" else max(cap, a))))
capped = {}
for t, n in running.items():
    capped[min(t, cap)] = capped.get(min(t, cap), 0) + n
running = {t: n for t, n in sorted(capped.items()) if n}
groups = {}
for a, b, n, _ in kept:
    groups[a, b] = groups.get((a, b), 0) + n
groups = dict(sorted(groups.items()))
came_back, still = sum(groups.values()), sum(running.values())
units = came_back + still
if not units:
    raise ValueError("There are no units to analyze.")


def tails(z):
    """The standard distribution's F(z) and 1 − F(z)."""
    if BASE == "sev":
        return -np.expm1(-np.exp(z)), np.exp(-np.exp(z))
    if BASE == "normal":
        return special.ndtr(z), special.ndtr(-z)
    return 1 / (1 + np.exp(-z)), 1 / (1 + np.exp(z))


def density(z):
    if BASE == "sev":
        return np.exp(z - np.exp(z))
    if BASE == "normal":
        return np.exp(-z * z / 2) / math.sqrt(2 * math.pi)
    return 1 / (np.exp(-z / 2) + np.exp(z / 2)) ** 2


def between(z, width):
    """The chance of an end between z and z + width."""
    if BASE == "sev":
        return -np.exp(-np.exp(z)) * np.expm1(-np.exp(z) * np.expm1(width))
    (f0, s0), (f1, s1) = tails(z), tails(z + width)
    return np.where(np.real(z) + np.real(z + width) > 0, s0 - s1, f1 - f0)


def ratio(a, b):
    """ln(b/a) of ages above 0."""
    return np.log1p((b - a) / a)


# The records by kind: before the first look, between two ages, at an age, and still in use.
def columns_of(rows, k):
    return [np.array([row[i] for row in rows], dtype=float) for i in range(k)]


first = columns_of([(b, n) for (a, b), n in groups.items() if a == 0], 2)
middle = columns_of([(a, b, n) for (a, b), n in groups.items() if 0 < a < b], 3)
exact = columns_of([(a, n) for (a, b), n in groups.items() if a == b], 2)
censored = columns_of([(t, n) for t, n in running.items() if t > 0], 2)
unit = math.exp(np.median([math.log(b) for _, b in groups] + [math.log(t) for t in running if t > 0] or [0.0]))


def slopes(mu, eta):
    """Every record's part of the slopes of ln L in μ (from ln unit) and η = ln σ."""
    phi = np.exp(-eta)
    at_mu, at_eta = [], []

    def add(n, z, slope, more=0.0):
        """A record's slope in z, and what else it adds in η."""
        at_mu.append(-phi * n * slope)
        at_eta.append(n * (more - z * slope))

    t, n = first
    z = (np.log(t / unit) - mu) * phi
    add(n, z, np.exp(z) / np.expm1(np.exp(z)) if BASE == "sev" else density(z) / tails(z)[0])
    a, b, n = middle
    z, width = (np.log(a / unit) - mu) * phi, ratio(a, b) * phi
    if BASE == "sev":
        drop = np.exp(z) * np.expm1(width)
        by_z, by_width = drop / np.expm1(drop) - np.exp(z), np.exp(z + width) / np.expm1(drop)
    else:
        chance = between(z, width)
        by_z, by_width = (density(z + width) - density(z)) / chance, density(z + width) / chance
    add(n, z, by_z, -width * by_width)
    t, n = exact
    z = (np.log(t / unit) - mu) * phi
    add(n, z, -np.expm1(z) if BASE == "sev" else -z if BASE == "normal" else -np.tanh(z / 2), -1.0)
    t, n = censored
    z = (np.log(t / unit) - mu) * phi
    add(n, z, -np.exp(z) if BASE == "sev" else -density(z) / tails(z)[1])
    return np.concatenate(at_mu), np.concatenate(at_eta)


def ln_likelihood(mu, eta):
    phi = math.exp(-eta)
    t, n = first
    parts = [n * np.log(tails((np.log(t / unit) - mu) * phi)[0])]
    a, b, n = middle
    parts.append(n * np.log(between((np.log(a / unit) - mu) * phi, ratio(a, b) * phi)))
    t, n = exact
    parts.append(n * (np.log(density((np.log(t / unit) - mu) * phi)) - eta - np.log(t)))
    t, n = censored
    z = (np.log(t / unit) - mu) * phi
    parts.append(n * (-np.exp(z) if BASE == "sev" else np.log(tails(z)[1])))
    return math.fsum(np.concatenate(parts))


free = 1 if family == "exponential" else 2
if given:
    if not (scale or 0) > 0 or (free == 2 and not (shape or 0) > 0):
        raise ValueError("The parameters given must be above 0.")
    unit, mu = scale, 0.0
    eta = 0.0 if family == "exponential" else -math.log(shape) if family == "weibull" else math.log(shape)
    covariance, best = np.zeros((free, free)), None
else:
    if not came_back:
        raise ValueError("No unit has come back yet, so there is nothing to fit.")
    looks = {t for t in running if t > 0}
    if free == 2 and len(groups) == 1 and not any(a < t < b for a, b in groups for t in looks) and all(t <= a for a, _ in groups for t in looks):
        raise ValueError("Every return agrees with one single age, so no spread can be fitted.")
    # Nelder and Mead's simplex to come near the maximum, then Newton's method on the exact slopes.
    start = [math.log(sum(t * n for t, n in running.items()) / came_back / unit + 1), 0.0][:free]
    loss = lambda v: np.nan_to_num(-ln_likelihood(v[0], v[1] if free == 2 else 0.0), nan=1e300, posinf=1e300)
    for _ in range(3):
        start = optimize.minimize(loss, start, method="Nelder-Mead", options={"xatol": 1e-9, "fatol": 1e-9, "maxiter": 4000}).x
    v = np.array(start)
    for _ in range(50):
        at = lambda v: [part.sum() for part in slopes(v[0], v[1] if free == 2 else 0.0)[:free]]
        curvature = np.array([np.imag(at(v + 1e-30j * np.eye(free)[k])) / 1e-30 for k in range(free)])
        gradient = np.array([math.fsum(part) for part in slopes(v[0], v[1] if free == 2 else 0.0)[:free]])
        step = np.linalg.solve(curvature, gradient)
        v = v - step
        if np.max(np.abs(step)) < 1e-13 * max(1.0, np.max(np.abs(v))):
            break
    else:
        raise ValueError("The distribution could not be fitted to these returns.")
    covariance = np.linalg.inv(-(curvature + curvature.T) / 2)
    if not np.all(np.linalg.eigvalsh(covariance) > 0):
        raise ValueError("The distribution could not be fitted to these returns.")
    mu, eta = float(v[0]), float(v[1]) if free == 2 else 0.0
    best = ln_likelihood(mu, eta)
sigma = math.exp(eta)
miss = (100 - level) / 100
z = -float(special.ndtri(miss / 2))


def back(t, d, mu=mu, eta=eta):
    """The chance that a unit in use at the age t comes back in the next d periods."""
    phi = np.exp(-eta)
    if t <= 0:
        return tails((math.log(d / unit) - mu) * phi)[0]
    at = (math.log(t / unit) - mu) * phi
    if BASE == "sev":
        return -np.expm1(-np.exp(at) * np.expm1(ratio(t, t + d) * phi))
    return between(at, ratio(t, t + d) * phi) / tails(at)[1]


def limits(s, spread=1.0):
    """The limits of a count expected to be s with a Poisson count's spread widened."""
    low = spread * float(special.gammaincinv(s / spread, miss / 2)) if s > 0 else 0.0
    return low, spread * float(special.gammainccinv(s / spread + 1, miss / 2))


# The returns by age.
whole = all(a < b for a, b in groups) and all(p[1] <= q[0] for p, q in zip(groups, list(groups)[1:]))
by_age, lasted = [], 1.0
for (a, b), n in groups.items():
    if a == b:
        continue
    at_risk = sum(k for t, k in running.items() if t >= b) + sum(k for (c, _), k in groups.items() if c >= a)
    lasted *= (at_risk - n) / at_risk
    by_age.append({"from": a, "to": b, "atRisk": at_risk, "returns": n, "rate": n / at_risk, "fitted": float(back(a, b - a)),
                   "cumulative": 1 - lasted if whole else None})

# So far, and by the ages asked.
expected = math.fsum([n * float(back(0, reached)) for _, _, n, reached in kept] + [n * float(back(0, t)) for t, n in running.items() if t > 0])
low, high = limits(expected)


def share(age):
    """The chance of having come back by an age, with its limits."""
    at = (math.log(age / unit) - mu) / sigma
    slope = np.array([-1 / sigma, -at])[:free]
    se = math.sqrt(max(slope @ covariance @ slope, 0.0))
    return [float(tails(v)[0]) for v in (at, at - z * se, at + z * se)]


within = [dict(zip(("age", "share", "lower", "upper", "units"), (age, *share(age), units * share(age)[0])))
          for age in ([] if warranty is None else [warranty]) + ages]

# To come.
shipping = (production * periods if len(production) == 1 else production + [0] * periods)[:periods]


def total(d, mu=mu, eta=eta):
    """The returns expected in the next d periods."""
    parts = [n * back(t, min(d, cap - t), mu, eta) for t, n in running.items() if t < cap]
    parts += [n * back(0, min(d - j, cap), mu, eta) for j, n in enumerate(shipping[:d]) if n > 0]
    return math.fsum(np.real(parts)) + 1j * math.fsum(np.imag(parts))


forecast, before = [], 0.0
for d in range(1, periods + 1):
    s = total(d).real
    slope = np.array([total(d, mu + 1e-30j).imag, total(d, mu, eta + 1e-30j).imag][:free]) / 1e-30
    variance = max(float(slope @ covariance @ slope), 0.0)
    row = [d, shipping[d - 1], s - before, s, math.sqrt(variance), *limits(s), *limits(s, 1 + variance / s if s > 0 else 1.0)]
    row = dict(zip(("period", "production", "returns", "cumulative", "se", "lower", "upper", "wideLower", "wideUpper"), row))
    if cost is not None:
        row.update(cost=cost * s, costLower=cost * row["wideLower"], costUpper=cost * row["wideUpper"])
    before = s
    forecast.append(row)

top = max([*running, *(b for _, b in groups)]) + periods
top = max([top, *([] if warranty is None else [warranty]), *ages])
xs = [top * k / 100 for k in range(101)]
shares = [[0.0] * 3] + [share(x) for x in xs[1:]]


def named(name, estimate, slope, exponential):
    """A parameter with its standard error and limits, on ln for one above 0."""
    se = math.sqrt(slope @ covariance @ slope)
    if exponential:
        return {"name": name, "estimate": estimate, "se": estimate * se, "lower": estimate * math.exp(-z * se), "upper": estimate * math.exp(z * se)}
    return {"name": name, "estimate": estimate, "se": se, "lower": estimate - z * se, "upper": estimate + z * se}


at_mu, at_eta = np.eye(2)[0][:free], np.eye(2)[1][:free]
if family == "exponential":
    parameters = [named("scale", unit * math.exp(mu), at_mu, True)]
elif family == "weibull":
    parameters = [named("shape", 1 / sigma, at_eta, True), named("scale", unit * math.exp(mu), at_mu, True)]
else:
    parameters = [named("location", math.log(unit) + mu, at_mu, False), named("scale", sigma, at_eta, True)]
result = {
    "units": units, "returned": came_back, "running": still, "late": late, "history": history, "ages": by_age,
    "suspended": [[t, n] for t, n in running.items()], "parameters": parameters, "logLikelihood": best,
    "expected": {"value": expected, "lower": low, "upper": high}, "costSoFar": None if cost is None else cost * came_back,
    "within": within, "forecast": forecast,
    "curve": {"xs": xs, "share": [v[0] for v in shares], "lower": [v[1] for v in shares], "upper": [v[2] for v in shares]},
}
print(f"{came_back} of {units} units came back; the fit expects {expected:.6g}")
for row in parameters:
    print(f"{row['name']}: {row['estimate']:.6g} ({row['lower']:.6g} to {row['upper']:.6g})")
for row in within:
    print(f"By age {row['age']}: {100 * row['share']:.4g}% ({100 * row['lower']:.4g}% to {100 * row['upper']:.4g}%), {row['units']:.4g} units")
for row in forecast:
    print(f"Period {row['period']}: {row['returns']:.4g} returns; {row['cumulative']:.4g} in all ({row['wideLower']:.4g} to {row['wideUpper']:.4g})")
"#;

fn literal(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Bool(b) => if *b { "True" } else { "False" }.to_owned(),
        Value::Number(n) => js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::Array(items) => format!("[{}]", items.iter().map(literal).collect::<Vec<_>>().join(", ")),
        other => json_text(other.as_str().unwrap_or_default()),
    }
}

/// The run of a warranty analysis: its Python, its meta and the engine's input.
pub fn warranty_script(worksheet: &Worksheet, settings: &WarrantySettings) -> Result<Built, String> {
    let read = |index: usize| -> Vec<Option<f64>> { values_of(worksheet, index).iter().map(finite).collect() };
    let rest = &settings.rest;
    let mut input = json!({ "layout": settings.layout });
    for key in ["family", "given", "shape", "scale", "warranty", "ages", "periods", "production", "cost", "level"] {
        input[key] = rest[key].clone();
    }
    let pad = |mut column: Vec<Option<f64>>, rows: usize| {
        column.resize(rows, None);
        column
    };
    let data = if settings.layout == "triangle" {
        let shipments = settings.shipments.map(read).ok_or("Choose the column of units shipped.")?;
        if settings.returns.is_empty() {
            return Err("Choose the columns of returns.".to_owned());
        }
        let columns: Vec<Vec<Option<f64>>> = settings.returns.iter().map(|c| read(*c)).collect();
        // Rows after the last batch are left out.
        let filled = |column: &[Option<f64>]| column.iter().rposition(Option::is_some).map_or(0, |i| i + 1);
        let rows = columns.iter().map(|c| filled(c)).chain([filled(&shipments)]).max().unwrap_or(0);
        let columns: Vec<Vec<Option<f64>>> = columns.into_iter().map(|c| pad(c, rows)).collect();
        let returns: Vec<Vec<Option<f64>>> = (0..rows).map(|i| columns.iter().map(|c| c[i]).collect()).collect();
        input["cells"] = rest["cells"].clone();
        input["shipments"] = json!(pad(shipments, rows));
        input["returns"] = json!(returns);
        let table: Vec<String> = returns.iter().map(|row| format!("    {},\n", literal(&json!(row)))).collect();
        format!(
            "# A batch a row: the units shipped, and its returns by {}; None where a cell is empty.\nlayout, cells = \"triangle\", {}\nshipments = {}\nreturns = [\n{}]",
            if rest["cells"] == "calendar" { "calendar period, the first batch's first" } else { "age, the first period in use first" },
            literal(&rest["cells"]),
            literal(&input["shipments"]),
            table.concat(),
        )
    } else {
        let start = settings.start.map(read).ok_or("Choose the column of starting ages.")?;
        let end = settings.end.map(read).ok_or("Choose the column of ending ages.")?;
        let frequencies = settings.frequency.map(read);
        let rows = start.len().max(end.len()).max(frequencies.as_ref().map_or(0, Vec::len));
        input["starts"] = json!(pad(start, rows));
        input["ends"] = json!(pad(end, rows));
        input["frequencies"] = json!(frequencies.map(|f| pad(f, rows)));
        format!(
            "# Units that came back after the start and by the end; no end where they are still in use at the start.\nlayout = \"intervals\"\nstarts = {}\nends = {}\nfrequencies = {}",
            literal(&input["starts"]),
            literal(&input["ends"]),
            literal(&input["frequencies"]),
        )
    };
    let mut values: Vec<(&str, String)> = vec![("data", data)];
    for key in ["family", "given", "shape", "scale", "warranty", "ages", "periods", "production", "cost", "level"] {
        values.push((key, literal(&input[key])));
    }
    let pairs: Vec<(&str, &str)> = values.iter().map(|(key, value)| (*key, value.as_str())).collect();
    let mut meta = json!({ "layout": settings.layout, "unit": rest["unit"], "cells": rest["cells"] });
    for key in ["family", "given", "warranty", "periods", "production", "cost", "level"] {
        meta[key] = input[key].clone();
    }
    Ok(Built { script: PythonScript { code: fill(CODE, &pairs), packages: vec!["numpy", "scipy"] }, meta, input })
}

fn percent(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(100.0 * v))
}

/// A warranty analysis' result, from the engine's output and the builder's meta.
pub fn read_warranty(meta: &Js, value: Option<&Js>) -> Option<Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let given = meta["given"].as_bool()?;
    let family = meta["family"].as_str()?;
    let level = num("number", &meta["level"]);
    let unit = |key: &str| m(key, &[("unit", story::units(&meta))]);
    let forecast = value["forecast"].as_array()?;
    let costs = !meta["cost"].is_null();

    let mut units = vec![
        vec![p("waShipped"), value["units"].clone()],
        vec![p("waReturned"), value["returned"].clone()],
        vec![p("waRunning"), value["running"].clone()],
    ];
    if value["late"].as_f64()? > 0.0 {
        units.push(vec![p("waLate"), value["late"].clone()]);
    }
    units.push(vec![p("waExpected"), value["expected"]["value"].clone()]);
    units.push(vec![m("waExpectedLower", &[("level", level.clone())]), value["expected"]["lower"].clone()]);
    units.push(vec![m("waExpectedUpper", &[("level", level.clone())]), value["expected"]["upper"].clone()]);
    if costs {
        units.push(vec![p("waCostSoFar"), value["costSoFar"].clone()]);
    }
    let mut tables = vec![table(p("waUnitsCaption"), &[(p("waItem"), "text"), (p("waValue"), "sig6")], units)];

    let label = |name: &str| match (family, name) {
        ("weibull", "shape") => p("waShape"),
        ("weibull", _) => p("waCharacteristic"),
        ("exponential", _) => p("waMean"),
        (_, "location") => p("waLocation"),
        _ => p("waSigma"),
    };
    let parameters = value["parameters"].as_array()?;
    tables.push(if given {
        table(
            p("waGivenCaption"),
            &[(p("waItem"), "text"), (p("waValue"), "sig6")],
            parameters.iter().map(|row| vec![label(row["name"].as_str().unwrap_or_default()), row["estimate"].clone()]).collect(),
        )
    } else {
        table(
            p("waFitCaption"),
            &[(p("waItem"), "text"), (p("waEstimate"), "sig6"), (p("waSe"), "sig6"), (p("waLower"), "sig6"), (p("waUpper"), "sig6")],
            parameters
                .iter()
                .map(|row| {
                    let mut cells = vec![label(row["name"].as_str().unwrap_or_default())];
                    cells.extend(["estimate", "se", "lower", "upper"].map(|key| row[key].clone()));
                    cells
                })
                .collect(),
        )
    });

    let ages = value["ages"].as_array()?;
    let whole = ages.iter().all(|row| row["cumulative"].is_number());
    if !ages.is_empty() {
        let mut columns = vec![
            (unit("waFrom"), "sig6"),
            (p("waTo"), "sig6"),
            (p("waAtRisk"), "count"),
            (p("waBack"), "count"),
            (p("waRate"), "sig4"),
            (p("waFitted"), "sig4"),
        ];
        if whole {
            columns.push((p("waCumulative"), "sig4"));
        }
        let cells = ages
            .iter()
            .map(|row| {
                let mut cells = vec![
                    row["from"].clone(),
                    row["to"].clone(),
                    row["atRisk"].clone(),
                    row["returns"].clone(),
                    percent(&row["rate"]),
                    percent(&row["fitted"]),
                ];
                if whole {
                    cells.push(percent(&row["cumulative"]));
                }
                cells
            })
            .collect();
        tables.push(table(p("waAgesCaption"), &columns, cells));
    }
    let suspended = value["suspended"].as_array()?;
    if suspended.len() <= 60 {
        let cells = suspended.iter().map(|row| vec![row[0].clone(), row[1].clone()]).collect();
        tables.push(table(p("waRunningCaption"), &[(unit("waAge"), "sig6"), (p("waUnits"), "count")], cells));
    }

    let within = value["within"].as_array()?;
    if !within.is_empty() {
        let mut columns = vec![(unit("waAge"), "sig6"), (p("waShareBack"), "sig4")];
        if !given {
            columns.extend([(p("waLower"), "sig4"), (p("waUpper"), "sig4")]);
        }
        columns.push((p("waOfShipped"), "sig6"));
        let cells = within
            .iter()
            .map(|row| {
                let mut cells = vec![row["age"].clone(), percent(&row["share"])];
                if !given {
                    cells.extend([percent(&row["lower"]), percent(&row["upper"])]);
                }
                cells.push(row["units"].clone());
                cells
            })
            .collect();
        tables.push(table(m(if given { "waWithinGiven" } else { "waWithinCaption" }, &[("level", level.clone())]), &columns, cells));
    }

    if !forecast.is_empty() {
        let mut columns = vec![
            (unit("waPeriod"), "count"),
            (p("waShipping"), "sig6"),
            (p("waInPeriod"), "sig5"),
            (p("waTotal"), "sig5"),
            (p("waLower"), "sig5"),
            (p("waUpper"), "sig5"),
        ];
        let mut keys = vec!["period", "production", "returns", "cumulative", "wideLower", "wideUpper"];
        if !given {
            columns.extend([(p("waPoissonLower"), "sig5"), (p("waPoissonUpper"), "sig5")]);
            keys.extend(["lower", "upper"]);
        }
        let cells =
            |keys: &[&str]| -> Vec<Vec<Value>> { forecast.iter().map(|row| keys.iter().map(|key| row[*key].clone()).collect()).collect() };
        tables.push(table(m("waForecastCaption", &[("level", level.clone())]), &columns, cells(&keys)));
        if costs {
            tables.push(table(
                m("waCostCaption", &[("level", level.clone())]),
                &[(unit("waPeriod"), "count"), (p("waCost"), "sig6"), (p("waLower"), "sig6"), (p("waUpper"), "sig6")],
                cells(&["period", "cost", "costLower", "costUpper"]),
            ));
        }
    }

    // The share back by age, and the returns to come.
    let hundred = |key: &str| -> Value { json!(value["curve"][key].as_array().map(|ys| ys.iter().map(percent).collect::<Vec<_>>())) };
    let mut series = vec![json!({ "name": p("waCurveFit"), "xs": value["curve"]["xs"], "ys": hundred("share") })];
    if !given {
        let name = m("waCurveLimits", &[("level", level.clone())]);
        // The key names the limits once.
        for (key, name) in [("lower", &name), ("upper", &json!(""))] {
            series.push(json!({ "name": name, "xs": value["curve"]["xs"], "ys": hundred(key), "dashed": true, "color": 1 }));
        }
    }
    let marks: Vec<Value> = if whole { ages.iter().map(|row| json!([row["to"], percent(&row["cumulative"])])).collect() } else { vec![] };
    let mut curves = vec![json!({
        "title": p("waCurveTitle"), "xTitle": unit("waAge"), "yTitle": p("waShareBack"), "series": series, "marks": marks, "fitY": true,
        "key": p(if whole && !ages.is_empty() { "waCurveKey" } else { "waCurveKeyPlain" }),
    })];
    if !forecast.is_empty() {
        let line = |key: &str| -> Value {
            json!(std::iter::once(json!(0.0)).chain(forecast.iter().map(|row| row[key].clone())).collect::<Vec<_>>())
        };
        let xs = line("period");
        let mut series = vec![json!({ "name": p("waTotal"), "xs": xs, "ys": line("cumulative") })];
        let name = m("waForecastLimits", &[("level", level.clone())]);
        for (key, name) in [("wideLower", &name), ("wideUpper", &json!(""))] {
            series.push(json!({ "name": name, "xs": xs, "ys": line(key), "dashed": true, "color": 1 }));
        }
        curves.push(json!({
            "title": p("waForecastTitle"), "xTitle": unit("waPeriod"), "yTitle": p("waTotal"), "series": series,
            "marks": forecast.iter().map(|row| json!([row["period"], row["cumulative"]])).collect::<Vec<_>>(),
            "fitY": true, "key": p("waForecastKey"),
        }));
        let history = value["history"].as_array()?;
        if !history.is_empty() {
            // The periods so far end at 0, where the ones to come begin.
            let past = history.len() as f64;
            let so_far: Vec<Value> = (0..history.len()).map(|i| json!(i as f64 + 1.0 - past)).collect();
            curves.push(json!({
                "title": p("waHistoryTitle"), "xTitle": unit("waCalendar"), "yTitle": p("waInPeriod"),
                "series": [
                    { "name": p("waSoFar"), "xs": so_far, "ys": history },
                    { "name": p("waToCome"), "xs": forecast.iter().map(|row| row["period"].clone()).collect::<Vec<_>>(),
                      "ys": forecast.iter().map(|row| row["returns"].clone()).collect::<Vec<_>>(), "dashed": true, "color": 1 },
                ],
                "marks": so_far.iter().zip(history).map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
                "fitY": true, "key": p("waHistoryKey"),
            }));
        }
    }

    let (plain, details) = story::warranty_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.reliability.warranty",
        "decimals": 2,
        "tables": tables,
        "curves": curves,
        "readings": story::readings(&meta, &value),
        "glossary": glossary(&[("waTermRisk", "waTermRiskText"), ("waTermCensored", "waTermCensoredText"), ("waTermLimits", "waTermLimitsText")]),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
