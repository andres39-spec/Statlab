//! Stat › Basic Statistics › Correlation, Covariance, Outlier Test and Goodness-of-Fit Test for
//! Poisson: the Show-code Python that computes each with NumPy and SciPy, step for step as the
//! Rust engine does (statlab-engine's `association.rs`), the same data for the engine, and the
//! reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{Reading, engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::{Built, PythonScript, fill, json_texts, values_of};

/// The settings of the four commands as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AssociationSettings {
    /// The command's name after `stat.basic.`: `correlation`, `covariance`, `outlier` or
    /// `poisson-fit`.
    pub test: String,
    /// The columns of a correlation, covariance or outlier test.
    pub columns: Vec<usize>,
    /// The counts of a Poisson fit, and their frequencies if given.
    pub column: Option<usize>,
    pub frequencies: Option<usize>,
    /// A historical Poisson mean.
    pub historical: Option<f64>,
    /// `pearson` or `spearman` (correlation); `grubbs`, `r10`, `r11`, `r12`, `r20`, `r21` or `r22`
    /// (outlier test).
    pub method: String,
    /// `either`, `smallest` or `largest` (outlier test).
    pub alternative: String,
    pub level: f64,
}

fn title(test: &str) -> &'static str {
    match test {
        "correlation" => "Correlation",
        "covariance" => "Covariance",
        "outlier" => "Outlier test",
        _ => "Goodness-of-fit test for Poisson",
    }
}

pub(super) const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math
from statistics import NormalDist

import numpy as np
from scipy import special, stats

nan = float("nan")
"#;

pub(super) const PARTS: &str = r#"

def present(values):
    """A column's values without the missing ones (nan)."""
    return [value for value in values if not math.isnan(value)]


def mean_of(data):
    """The mean, corrected once by the mean of the deviations from it."""
    mean = math.fsum(data) / len(data)
    return mean + math.fsum(v - mean for v in data) / len(data)
"#;

pub(super) const CORRELATION: &str = r#"

def both(x, y):
    """The rows where both columns have a value."""
    rows = [(a, b) for a, b in zip(x, y) if not math.isnan(a) and not math.isnan(b)]
    return [a for a, _ in rows], [b for _, b in rows]


def scaled(deviations):
    """The deviations times a power of two that brings the largest near 1, exactly, so that values
    near 1e200 or 1e-170, whose squares would overflow or underflow, keep their r."""
    top = max((abs(v) for v in deviations), default=0.0)
    if not 0 < top < math.inf:
        return deviations
    k = math.frexp(top)[1]
    return [math.ldexp(v, -k) for v in deviations]


def pearson(x, y):
    """Pearson's r and 1 - r^2, or None when a column has no spread. Near |r| = 1, 1 - r^2 is the
    residual sum of squares of y on x over the sum of squares of y, which keeps its digits."""
    mx, my = mean_of(x), mean_of(y)
    dx, dy = scaled([v - mx for v in x]), scaled([v - my for v in y])
    sxx = math.fsum(d * d for d in dx)
    syy = math.fsum(d * d for d in dy)
    sxy = math.fsum(a * b for a, b in zip(dx, dy))
    if not (0 < sxx < math.inf and 0 < syy < math.inf):
        return None
    r = min(max(sxy / math.sqrt(sxx) / math.sqrt(syy), -1.0), 1.0)
    if r * r < 0.5:
        rest = (1 - r) * (1 + r)
    else:
        slope = sxy / sxx
        rest = min(max(math.fsum((b - slope * a) * (b - slope * a) for a, b in zip(dx, dy)) / syy, 0.0), 1.0)
    return (math.copysign(1.0, r), 0.0) if rest == 0 else (r, rest)


def pair(x, y):
    """N, r, the interval from Fisher's z and the p-value of rho = 0."""
    n = len(x)
    if n < 2:
        return n, nan, nan, nan, nan
    found = pearson(stats.rankdata(x), stats.rankdata(y)) if method == "spearman" else pearson(x, y)
    if found is None:
        return n, nan, nan, nan, nan
    r, rest = found
    if rest == 0:
        end = r if n >= 4 else nan
        return n, r, end, end, (0.0 if n >= 3 else nan)
    a = (n - 2) / 2
    p = nan
    if n >= 3:
        # 2 P(T > |t|) on n - 2 degrees of freedom, as the incomplete beta function of 1 - r^2.
        p = special.betainc(a, 0.5, rest) if rest <= 0.5 else special.betaincc(0.5, a, r * r)
    lower = upper = nan
    if n >= 4:
        se = math.sqrt((1 + r * r / 2 if method == "spearman" else 1) / (n - 3))
        zc = -NormalDist().inv_cdf((1 - level) / 2)
        # Fisher's z, from 1 - r^2 near |r| = 1, where r alone may have rounded to +-1.
        z = math.atanh(r) if r * r < 0.5 else math.copysign(math.log((1 + abs(r)) / math.sqrt(rest)), r)
        lower, upper = math.tanh(z - zc * se), math.tanh(z + zc * se)
    return n, r, lower, upper, p


pairs = []
for i in range(len(columns)):
    for j in range(i + 1, len(columns)):
        n, r, lower, upper, p = pair(*both(columns[i], columns[j]))
        pairs.append({"first": i, "second": j, "N": n, "r": r, "lower": lower, "upper": upper, "p": p})
        print(f"{names[i]} and {names[j]}: N {n}, r {r:.6g}, CI ({lower:.6g}, {upper:.6g}), P-value {p:.6g}")
result = {"pairs": pairs}
"#;

const COVARIANCE: &str = r#"

def both(x, y):
    """The rows where both columns have a value."""
    rows = [(a, b) for a, b in zip(x, y) if not math.isnan(a) and not math.isnan(b)]
    return [a for a, _ in rows], [b for _, b in rows]


def covariance(x, y):
    x, y = both(x, y)
    if len(x) < 2:
        return nan
    mx, my = mean_of(x), mean_of(y)
    return math.fsum((a - mx) * (b - my) for a, b in zip(x, y)) / (len(x) - 1)


# The lower triangle, row by row: the variances on the diagonal.
matrix = [[covariance(columns[i], columns[j]) for j in range(i + 1)] for i in range(len(columns))]
result = {"matrix": matrix, "N": [len(present(column)) for column in columns]}
for name, row in zip(names, matrix):
    print(name, " ".join(f"{value:.6g}" for value in row))
"#;

const OUTLIER: &str = r#"

def grubbs(values):
    """Grubbs' test of the smallest value, the largest, or the farther from the mean."""
    data = present(values)
    n = len(data)
    out = {"N": n, "mean": nan, "stdev": nan, "min": nan, "max": nan, "G": nan, "p": nan, "side": None, "row": None, "value": nan}
    if n == 0:
        return out
    mean = mean_of(data)
    lo, hi = min(data), max(data)
    out.update({"mean": mean, "min": lo, "max": hi})
    if n < 3:
        return out
    s = math.sqrt(math.fsum((v - mean) * (v - mean) for v in data) / (n - 1))
    out["stdev"] = s
    if not 0 < s < math.inf:
        return out
    low, high = (mean - lo) / s, (hi - mean) / s
    side = "smallest" if alternative == "smallest" or (alternative == "either" and low > high) else "largest"
    g, value = (low, lo) if side == "smallest" else (high, hi)
    # P(T > t) on n - 2 degrees of freedom, where t^2 = n(n - 2)G^2/((n - 1)^2 - nG^2), as the
    # incomplete beta function of 1 - w with w = nG^2/(n - 1)^2.
    w = min(n * g * g / ((n - 1) * (n - 1)), 1.0)
    a = (n - 2) / 2
    if w >= 1:
        tail = 0.0
    elif w >= 0.5:
        tail = special.betainc(a, 0.5, 1 - w) / 2
    else:
        tail = special.betaincc(0.5, a, w) / 2
    ends = 2 if alternative == "either" else 1
    out.update({"G": g, "p": min(ends * n * tail, 1.0), "side": side, "row": values.index(value), "value": value})
    return out


samples = [grubbs(values) for values in columns]
result = {"samples": samples}
for name, r in zip(names, samples):
    print(f"{name}: N {r['N']}, G {r['G']:.6g}, P-value {r['p']:.6g}, {r['side']} value {r['value']:.6g} in row {r['row']}")
"#;

const DIXON: &str = r#"

# Gauss-Legendre rules: 20 nodes on panels half a unit wide, 16 for short differences.
GL_NODES, GL_WEIGHTS = np.polynomial.legendre.leggauss(20)
SHORT_NODES, SHORT_WEIGHTS = np.polynomial.legendre.leggauss(16)


def ln_between(a, d):
    """ln(Phi(a + d) - Phi(a)) for arrays a and d >= 0, without the difference's cancellation."""
    a, d = np.broadcast_arrays(np.asarray(a, dtype=float), np.asarray(d, dtype=float))
    b = a + d
    out = np.full(a.shape, -np.inf)
    with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
        short = (d > 0) & (d < 1) & (d * np.maximum(np.abs(a), np.abs(b)) < 1)
        s = 0.5 * d[short][:, None] * (1 + SHORT_NODES)
        inside = np.exp(-a[short][:, None] * s - 0.5 * s * s) @ SHORT_WEIGHTS
        out[short] = -0.5 * a[short] ** 2 - 0.5 * math.log(2 * math.pi) + np.log(0.5 * d[short] * inside)
        upper = (d > 0) & ~short & (a >= 0)
        la, lb = special.log_ndtr(-a[upper]), special.log_ndtr(-b[upper])
        out[upper] = la + np.log(-np.expm1(lb - la))
        lower = (d > 0) & ~short & (b <= 0)
        la, lb = special.log_ndtr(a[lower]), special.log_ndtr(b[lower])
        out[lower] = lb + np.log(-np.expm1(la - lb))
        across = (d > 0) & ~short & (a < 0) & (b > 0)
        out[across] = np.log1p(-(special.ndtr(a[across]) + special.ndtr(-b[across])))
    return out


def panels(low, high, width):
    """Gauss-Legendre nodes and weights on panels of this width over [low, high]."""
    edges = np.linspace(low, high, int(round((high - low) / width)) + 1)
    half, middle = np.diff(edges)[:, None] / 2, (edges[:-1] + edges[1:])[:, None] / 2
    return (middle + half * GL_NODES).ravel(), (half * GL_WEIGHTS).ravel()


U_NODES, U_WEIGHTS = panels(-38, 38, 0.5)
Y_NODES, Y_WEIGHTS = panels(0, 76, 0.5)


def dixon_tail(r, n, i, j):
    """P(R > r) for Dixon's ratio r_ij of n normal values. Given the (j + 1)th smallest value u
    and the largest u + y, the k = n - j - 2 values between are spread over (Phi(u), Phi(u + y)),
    and the ratio passes r when at most i - 1 of them lie above u + (1 - r)y."""
    if r <= 0:
        return 1.0
    if r >= 1:
        return 0.0
    k = n - j - 2
    coefficient = math.lgamma(n + 1) - math.lgamma(j + 1) - math.lgamma(k + 1)
    terms = []
    for start in range(0, len(U_NODES), 160):
        u = U_NODES[start:start + 160][:, None]
        y = Y_NODES[None, :]
        below = ln_between(u, (1 - r) * y)
        if i == 1:
            inside = k * below
        else:
            above = ln_between(u + (1 - r) * y, r * y)
            inside = (k - 1) * below + np.logaddexp(below, math.log(k) + above)
        outer = coefficient + (j * special.log_ndtr(u) if j else 0) - 0.5 * u * u - 0.5 * math.log(2 * math.pi)
        ln = outer + inside - 0.5 * (u + y) ** 2 - 0.5 * math.log(2 * math.pi)
        terms.append((np.exp(ln) @ Y_WEIGHTS) * U_WEIGHTS[start:start + 160])
    return min(math.fsum(np.concatenate(terms).tolist()), 1.0)


# Each ratio's i (the values in its gap) and j (the values left out at the other end).
RATIOS = {"r10": (1, 0), "r11": (1, 1), "r12": (1, 2), "r20": (2, 0), "r21": (2, 1), "r22": (2, 2)}


def dixon(values):
    """Dixon's test of the smallest value, the largest, or the end with the larger ratio."""
    i, j = RATIOS[method]
    data = sorted(present(values))
    n = len(data)
    out = {"N": n, "min": nan, "max": nan, "r": nan, "p": nan, "side": None, "row": None, "value": nan}
    if n == 0:
        return out
    out.update({"min": data[0], "max": data[-1]})
    if n < i + j + 2:
        return out

    def ratio(top, inner, bottom):
        # A range past the largest double is taken on the values halved, which leaves the ratio.
        gap, spread = top - inner, top - bottom
        if math.isinf(spread):
            gap, spread = 0.5 * top - 0.5 * inner, 0.5 * top - 0.5 * bottom
        return gap / spread if spread > 0 else nan

    low = ratio(-data[0], -data[i], -data[n - 1 - j])
    high = ratio(data[-1], data[n - 1 - i], data[j])
    smallest = alternative == "smallest" or (alternative == "either" and (low > high or (math.isnan(high) and not math.isnan(low))))
    side = "smallest" if smallest else "largest"
    r, value = (low, data[0]) if smallest else (high, data[-1])
    if not math.isfinite(r):
        return out
    ends = 2 if alternative == "either" else 1
    out.update({"r": r, "p": min(ends * dixon_tail(r, n, i, j), 1.0), "side": side, "row": values.index(value), "value": value})
    return out


samples = [dixon(values) for values in columns]
result = {"samples": samples}
for name, r in zip(names, samples):
    print(f"{name}: N {r['N']}, {method} {r['r']:.6g}, P-value {r['p']:.6g}, {r['side']} value {r['value']:.6g} in row {r['row']}")
"#;

const POISSON_FIT: &str = r#"

def le(k):
    """P(X <= k)."""
    return special.gammaincc(k + 1, lam)


def ge(k):
    """P(X >= k), its own upper tail."""
    return 1.0 if k == 0 else special.gammainc(k, lam)


counts = {}
for value, frequency in zip(values, frequencies):
    if math.isnan(value) or math.isnan(frequency):
        continue
    if value < 0 or value != math.floor(value) or value > 1e7:
        raise ValueError("The counts must be whole numbers from 0 to 10,000,000.")
    if frequency < 0 or frequency != math.floor(frequency) or frequency > 1e15:
        raise ValueError("The frequencies must be whole numbers 0 or more.")
    counts[int(value)] = counts.get(int(value), 0.0) + frequency
counts = {k: f for k, f in sorted(counts.items()) if f > 0}
if not counts:
    raise ValueError("The test needs at least one count.")
n = math.fsum(counts.values())
mean = math.fsum(k * f for k, f in counts.items()) / n
lam = mean if historical is None else historical
if not 0 < lam < math.inf:
    raise ValueError("The Poisson mean must be above 0.")
distinct = list(counts)

# The categories: a first "<= x" expecting at least 2, a last ">= x" expecting more than 2, and
# the integers between, grouped where one alone expects fewer than 2.
stop = distinct[-3] if len(distinct) >= 3 else distinct[0]
first = next((v for v in distinct if n * le(v) >= 2 or v >= stop), stop)
last = next((v for v in reversed(distinct) if v > first + 1 and n * ge(v) > 2), first + 1)
categories = [("le", first, first)]
# The group's probability is a running sum, compensated (Neumaier's), so that a gap of millions of
# unlikely integers costs one pass.
group, total, carry = None, 0.0, 0.0
middle = stats.poisson.pmf(np.arange(first + 1, last), lam) if last > first + 1 else []
for v, probability in zip(range(first + 1, last), middle):
    group = (v if group is None else group[0], v)
    t = total + probability
    carry += (total - t) + probability if abs(total) >= abs(probability) else (probability - t) + total
    total = t
    if n * (total + carry) >= 2:
        categories.append(("eq" if group[0] == group[1] else "range", group[0], group[1]))
        group, total, carry = None, 0.0, 0.0
if group is not None:
    if len(categories) > 1:
        _, low, _ = categories.pop()
        categories.append(("range", low, group[1]))
    else:
        categories.append(("eq" if group[0] == group[1] else "range", group[0], group[1]))
categories.append(("ge", last, last))

rows = []
for kind, low, high in categories:
    if kind == "le":
        probability, observed = le(high), math.fsum(f for k, f in counts.items() if k <= high)
    elif kind == "ge":
        probability, observed = ge(low), math.fsum(f for k, f in counts.items() if k >= low)
    else:
        probability = math.fsum(stats.poisson.pmf(range(low, high + 1), lam))
        observed = math.fsum(f for k, f in counts.items() if low <= k <= high)
    expected = n * probability
    rows.append({"kind": kind, "low": low, "high": high, "observed": observed, "probability": probability,
                 "expected": expected, "contribution": (observed - expected) * (observed - expected) / expected})
statistic = math.fsum(row["contribution"] for row in rows)
df = len(rows) - (1 if historical is not None else 2)
p = special.gammaincc(df / 2, statistic / 2) if df > 0 else nan
result = {"N": n, "mean": mean, "lambda": lam, "categories": rows, "statistic": statistic, "df": df, "p": p}
print(f"Poisson mean {lam:.6g}, chi-square {statistic:.6g}, DF {df}, P-value {p:.6g}")
"#;

/// The run of one of the four commands: its Python, its meta and the engine's input.
pub fn association_script(worksheet: &Worksheet, settings: &AssociationSettings) -> Built {
    let test = settings.test.as_str();
    let mut code = fill(HEADER, &[("title", title(test))]);
    let column_list = |used: &[usize]| {
        used.iter().map(|&column| format!("    [\n{}\n    ],", python_values(values_of(worksheet, column)))).collect::<Vec<_>>().join("\n")
    };
    let engine_columns =
        |used: &[usize]| -> Vec<Value> { used.iter().map(|&column| json!(engine_values(values_of(worksheet, column)))).collect() };
    let used: Vec<usize> = if test == "poisson-fit" { settings.column.into_iter().collect() } else { settings.columns.clone() };
    let names: Vec<String> = used.iter().map(|&column| variable_name(worksheet, column)).collect();
    let input = match test {
        "correlation" => {
            code.push_str(&format!(
                "\n# The method (\"pearson\" or \"spearman\") and the confidence level.\nmethod = \"{}\"\nlevel = {}\n",
                settings.method,
                js::number_to_string(settings.level)
            ));
            json!({ "columns": engine_columns(&used), "method": settings.method, "level": settings.level })
        }
        "covariance" => json!({ "columns": engine_columns(&used) }),
        "outlier" if settings.method != "grubbs" => {
            code.push_str(&format!(
                "\n# Dixon's ratio (\"r10\", \"r11\", \"r12\", \"r20\", \"r21\" or \"r22\") and the value tested:\n# \"either\" (the end with the larger ratio), \"smallest\" or \"largest\".\nmethod = \"{}\"\nalternative = \"{}\"\n",
                settings.method, settings.alternative
            ));
            json!({ "columns": engine_columns(&used), "method": settings.method, "alternative": settings.alternative })
        }
        "outlier" => {
            code.push_str(&format!(
                "\n# The value tested: \"either\" (the smallest or the largest, whichever is farther from the\n# mean), \"smallest\" or \"largest\".\nalternative = \"{}\"\n",
                settings.alternative
            ));
            json!({ "columns": engine_columns(&used), "method": settings.method, "alternative": settings.alternative })
        }
        _ => {
            code.push_str(&format!(
                "\n# A historical Poisson mean, or None for the data's own.\nhistorical = {}\n",
                settings.historical.map_or_else(|| "None".to_owned(), js::number_to_string)
            ));
            let frequencies = settings.frequencies.map(|column| json!(engine_values(values_of(worksheet, column))));
            json!({ "values": engine_columns(&used).first().cloned().unwrap_or(json!([])), "frequencies": frequencies, "historical": settings.historical })
        }
    };
    code.push_str(PARTS);
    if test == "poisson-fit" {
        let counts = used.first().map_or_else(String::new, |&column| python_values(values_of(worksheet, column)));
        let frequencies = match settings.frequencies {
            Some(column) => format!("[\n{}\n]", python_values(values_of(worksheet, column))),
            None => "[1.0] * len(values)".to_owned(),
        };
        code.push_str(&format!(
            "\n# The counts (nan marks a missing value) and how many times each was seen.\nvalues = [\n{counts}\n]\nfrequencies = {frequencies}\n"
        ));
    } else {
        code.push_str(&format!(
            "\n# Each column's values (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\n",
            json_texts(&names),
            column_list(&used)
        ));
    }
    code.push_str(match test {
        "correlation" => CORRELATION,
        "covariance" => COVARIANCE,
        "outlier" if settings.method != "grubbs" => DIXON,
        "outlier" => OUTLIER,
        _ => POISSON_FIT,
    });
    let mut decimal_columns = used.clone();
    if test == "poisson-fit" {
        decimal_columns.clear();
    }
    let decimals = data_decimals(decimal_columns.iter().flat_map(|&column| values_of(worksheet, column).iter()));
    let meta = json!({
        "test": test,
        "names": names,
        "decimals": decimals,
        "method": settings.method,
        "alternative": if test == "outlier" { settings.alternative.as_str() } else { "not-equal" },
        "level": if test == "poisson-fit" { 0.95 } else { settings.level },
        "historical": settings.historical,
    });
    Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input }
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn column_name(meta: &Value, index: usize) -> Value {
    meta["names"].get(index).cloned().unwrap_or(Value::Null)
}

fn read_correlation(
    meta: &Value,
    value: &Value,
    reading: &Reading,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let spearman = meta["method"].as_str()? == "spearman";
    let count = meta["names"].as_array()?.len();
    let pairs = value["pairs"].as_array()?;
    if pairs.len() != count * count.saturating_sub(1) / 2 {
        return None;
    }
    let mut rows = Vec::new();
    let mut doubt = false;
    let mut said = Vec::new();
    for pair in pairs {
        let (i, j) = (pair["first"].as_u64()? as usize, pair["second"].as_u64()? as usize);
        let (first, second) = (column_name(meta, i), column_name(meta, j));
        if !first.is_string() || !second.is_string() {
            return None;
        }
        rows.push(vec![
            first.clone(),
            second.clone(),
            pair["N"].clone(),
            pair["r"].clone(),
            json!([pair["lower"], pair["upper"]]),
            pair["p"].clone(),
        ]);
        let name = m("testPairName", &[("first", first), ("second", second)]);
        if pair["r"].is_null() {
            said.push(m("testNoCorrelation", &[("name", name)]));
            continue;
        }
        said.push(m("testCorrelationValue", &[("name", name.clone()), ("r", num("fixed4", &pair["r"]))]));
        said.push(reading.interval(name.clone(), "ρ", &pair["lower"], &pair["upper"], "fixed4"));
        said.push(reading.evidence(name, &pair["p"], "ρ", 0.0, &mut doubt));
    }
    tables.push(table(
        p(if spearman { "testPairwiseSpearman" } else { "testPairwisePearson" }),
        &[
            (m("testSampleNumber", &[("k", json!("1"))]), "text"),
            (m("testSampleNumber", &[("k", json!("2"))]), "text"),
            (p("testN"), "count"),
            (p("testCorrelation"), "fixed4"),
            (reading.interval_head("ρ", None), "interval:fixed4"),
            (p("testPValue"), "p"),
        ],
        rows,
    ));
    readings.push(p(if spearman { "testSpearmanNote" } else { "testPearsonNote" }));
    readings.push(p(if spearman { "testFisherZSpearman" } else { "testFisherZ" }));
    readings.push(m("testHypotheses", &[("symbol", json!("ρ")), ("h", num("number", &json!(0))), ("op", json!("≠"))]));
    readings.extend(said);
    Some(vec![("testCorrelation", "glossaryTestCorrelation"), ("testCiTerm", "glossaryTestCi"), ("testPValue", "glossaryTestP")])
}

fn read_covariance(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let names = meta["names"].as_array()?;
    let matrix = value["matrix"].as_array()?;
    if matrix.len() != names.len() || names.iter().any(|name| !name.is_string()) {
        return None;
    }
    let cell = |i: usize, j: usize| -> Option<Value> {
        let (row, column) = if j <= i { (i, j) } else { (j, i) };
        let value = matrix.get(row)?.as_array()?.get(column)?;
        (value.is_null() || value.is_number()).then(|| value.clone())
    };
    let mut rows = Vec::new();
    for (i, name) in names.iter().enumerate() {
        if matrix[i].as_array()?.len() != i + 1 {
            return None;
        }
        let mut row = vec![name.clone()];
        for j in 0..names.len() {
            row.push(cell(i, j)?);
        }
        rows.push(row);
    }
    let mut columns: Vec<(Value, &str)> = vec![(p("analysisVariable"), "text")];
    columns.extend(names.iter().map(|name| (m("testText", &[("text", name.clone())]), "sig6")));
    tables.push(table(p("testCovariances"), &columns, rows));
    readings.push(p("testCovarianceNote"));
    Some(vec![("testCovariance", "glossaryTestCovariance")])
}

fn read_outlier(
    meta: &Value,
    value: &Value,
    reading: &Reading,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let samples = value["samples"].as_array()?;
    let count = meta["names"].as_array()?.len();
    if samples.len() != count {
        return None;
    }
    let alternative = meta["alternative"].as_str()?;
    let dixon = match meta["method"].as_str()? {
        "grubbs" => None,
        "r10" => Some(("r₁₀", 1, 0)),
        "r11" => Some(("r₁₁", 1, 1)),
        "r12" => Some(("r₁₂", 1, 2)),
        "r20" => Some(("r₂₀", 2, 0)),
        "r21" => Some(("r₂₁", 2, 1)),
        "r22" => Some(("r₂₂", 2, 2)),
        _ => return None,
    };
    let side_of = |side: &str| p(if side == "smallest" { "testSmallestWord" } else { "testLargestWord" });
    let mut rows = Vec::new();
    let mut found = Vec::new();
    let mut said = Vec::new();
    let alpha = 1.0 - reading.level;
    for (index, sample) in samples.iter().enumerate() {
        let name = reading.name(index, count);
        rows.push(match dixon {
            Some(_) => vec![
                name.clone(),
                sample["N"].clone(),
                sample["min"].clone(),
                sample["max"].clone(),
                sample["r"].clone(),
                sample["p"].clone(),
            ],
            None => vec![
                name.clone(),
                sample["N"].clone(),
                sample["mean"].clone(),
                sample["stdev"].clone(),
                sample["min"].clone(),
                sample["max"].clone(),
                sample["G"].clone(),
                sample["p"].clone(),
            ],
        });
        let Some(pv) = sample["p"].as_f64() else {
            said.push(match dixon {
                Some((ratio, i, j)) => {
                    m("testDixonNoTest", &[("name", name), ("ratio", json!(ratio)), ("count", json!((i + j + 2).to_string()))])
                }
                None => m("testOutlierNoTest", &[("name", name)]),
            });
            continue;
        };
        let side = sample["side"].as_str()?;
        let row = sample["row"].as_u64()? + 1;
        let values = [
            ("name", name.clone()),
            ("p", num(&format!("sig{}", crate::views::p_digits(pv, alpha)), &sample["p"])),
            ("alpha", num("number", &reading.alpha())),
            ("value", num("data", &sample["value"])),
            ("side", side_of(side)),
            ("row", json!(row.to_string())),
        ];
        if pv < alpha {
            found.push(vec![name, json!(row), sample["value"].clone()]);
            said.push(m("testOutlierFound", &values));
        } else {
            said.push(m("testOutlierNotFound", &values));
        }
    }
    tables.push(match dixon {
        Some((ratio, _, _)) => table(
            p("testDixonTable"),
            &[
                (p("analysisVariable"), "text"),
                (p("testN"), "count"),
                (p("statMinimum"), "data"),
                (p("statMaximum"), "data"),
                (m("testText", &[("text", json!(ratio))]), "fixed3"),
                (p("testPValue"), "p"),
            ],
            rows,
        ),
        None => table(
            p("testGrubbsTable"),
            &[
                (p("analysisVariable"), "text"),
                (p("testN"), "count"),
                (p("statMean"), "stat"),
                (p("statStDev"), "stat"),
                (p("statMinimum"), "data"),
                (p("statMaximum"), "data"),
                (p("testG"), "fixed3"),
                (p("testPValue"), "p"),
            ],
            rows,
        ),
    });
    if !found.is_empty() {
        tables.push(table(
            p("testOutliers"),
            &[(p("analysisVariable"), "text"), (p("testRow"), "count"), (p("testOutlier"), "data")],
            found,
        ));
    }
    let tested = match alternative {
        "smallest" => "testSideSmallest",
        "largest" => "testSideLargest",
        _ => "testSideEither",
    };
    readings.push(m("testOutlierHypotheses", &[("side", p(tested))]));
    readings.extend(said);
    match dixon {
        Some((ratio, _, j)) => {
            let left = ["testDixonNoneLeft", "testDixonOneLeft", "testDixonTwoLeft"][j];
            readings.push(m("testDixonNote", &[("ratio", json!(ratio)), ("left", p(left))]));
            Some(vec![("testDixonRatio", "glossaryTestDixonRatio"), ("testPValue", "glossaryTestP")])
        }
        None => {
            readings.push(p("testGrubbsNote"));
            Some(vec![("testG", "glossaryTestG"), ("testPValue", "glossaryTestP")])
        }
    }
}

fn read_poisson_fit(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let categories = value["categories"].as_array()?;
    if categories.len() < 2 {
        return None;
    }
    let mut rows = Vec::new();
    let mut small = 0;
    for category in categories {
        let (low, high) = (category["low"].as_u64()?, category["high"].as_u64()?);
        let label = match category["kind"].as_str()? {
            "le" => m("testAtMostK", &[("k", json!(high.to_string()))]),
            "ge" => m("testAtLeastK", &[("k", json!(low.to_string()))]),
            "eq" => json!(low.to_string()),
            "range" => m("testRangeK", &[("low", json!(low.to_string())), ("high", json!(high.to_string()))]),
            _ => return None,
        };
        if category["expected"].as_f64().is_some_and(|expected| expected < 5.0) {
            small += 1;
        }
        rows.push(vec![
            label,
            category["probability"].clone(),
            category["observed"].clone(),
            category["expected"].clone(),
            category["contribution"].clone(),
        ]);
    }
    tables.push(table(
        p("testPoissonCounts"),
        &[
            (p("testCategory"), "text"),
            (p("testPoissonProbability"), "fixed6"),
            (p("testObserved"), "count"),
            (p("testExpected"), "fixed4"),
            (p("testContribution"), "fixed4"),
        ],
        rows,
    ));
    tables.push(table(
        p("testChiSquareTest"),
        &[
            (p("analysisVariable"), "text"),
            (p("testN"), "count"),
            (p("testDf"), "df"),
            (p("testChiSquare"), "fixed5"),
            (p("testPValue"), "p"),
        ],
        vec![vec![column_name(meta, 0), value["N"].clone(), value["df"].clone(), value["statistic"].clone(), value["p"].clone()]],
    ));
    if meta["historical"].is_number() {
        readings.push(m("testPoissonHistorical", &[("lambda", num("number", &value["lambda"])), ("mean", num("fixed4", &value["mean"]))]));
    } else {
        readings.push(m("testPoissonMean", &[("lambda", num("fixed4", &value["lambda"]))]));
    }
    readings.push(p("testPoissonGrouping"));
    readings.push(p("testPoissonHypotheses"));
    if categories
        .iter()
        .any(|category| category["expected"].as_f64() == Some(0.0) && category["observed"].as_f64().is_some_and(|o| o > 0.0))
    {
        readings.push(p("testPoissonImpossible"));
    }
    match value["p"].as_f64() {
        Some(pv) => {
            let values =
                [("p", num(&format!("sig{}", crate::views::p_digits(pv, 0.05)), &value["p"])), ("alpha", num("number", &json!(0.05)))];
            readings.push(m(if pv < 0.05 { "testPoissonEvidence" } else { "testPoissonNoEvidence" }, &values));
        }
        None => readings.push(p("testPoissonNoTest")),
    }
    if small * 5 > categories.len() {
        readings.push(m("testPoissonSmall", &[("k", json!(small.to_string())), ("n", json!(categories.len().to_string()))]));
    }
    Some(vec![("testExpected", "glossaryTestExpected"), ("testContribution", "glossaryTestContribution"), ("testPValue", "glossaryTestP")])
}

/// A Correlation, Covariance, Outlier Test or Poisson fit result, from the engine's output and the
/// builder's meta.
pub fn read_association(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let test = meta["test"].as_str()?;
    let reading = Reading { meta: &meta, alternative: meta["alternative"].as_str()?, level: meta["level"].as_f64()? };
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    let terms = match test {
        "correlation" => read_correlation(&meta, &value, &reading, &mut tables, &mut readings)?,
        "covariance" => read_covariance(&meta, &value, &mut tables, &mut readings)?,
        "outlier" => read_outlier(&meta, &value, &reading, &mut tables, &mut readings)?,
        "poisson-fit" => read_poisson_fit(&meta, &value, &mut tables, &mut readings)?,
        _ => return None,
    };
    let (plain, details) = crate::views::plain::association::association_story(test, &meta, &value);
    let result = json!({
        "kind": "test",
        "command": format!("stat.basic.{test}"),
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_where_the_poisson_expects_none_is_read_as_impossible() {
        let category = |kind: &str, low: u64, observed: f64, expected: f64| {
            json!({ "kind": kind, "low": low, "high": low, "observed": observed, "probability": expected / 10.0, "expected": expected,
                    "contribution": if expected == 0.0 { Value::Null } else { json!((observed - expected).powi(2) / expected) } })
        };
        let value = |first: f64| {
            json!({ "N": 10, "mean": 5e6, "lambda": 5e6, "statistic": null, "df": 0, "p": null,
                    "categories": [category("le", 0, 5.0, first), category("ge", 1, 5.0, 10.0 - first)] })
        };
        let said = |value: &Value| {
            let (mut tables, mut readings) = (Vec::new(), Vec::new());
            read_poisson_fit(&json!({ "columns": ["Defects"] }), value, &mut tables, &mut readings).unwrap();
            serde_json::to_string(&readings).unwrap()
        };
        assert!(said(&value(0.0)).contains("testPoissonImpossible"));
        assert!(!said(&value(2.5)).contains("testPoissonImpossible"));
    }
}
