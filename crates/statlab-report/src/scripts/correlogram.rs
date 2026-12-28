//! Stat › Time Series › Autocorrelation, Partial autocorrelation and Cross correlation (P9). The
//! builders write Show-code Python that works each function out as the Rust engine does
//! (statlab-engine's `correlogram.rs`): the series without the empty cells at its ends, differenced
//! if asked, its deviations from the mean scaled by a power of two and every sum by `math.fsum`
//! (the engine's long sums of products are compensated, which agrees to the last bit or so);
//! Bartlett's standard errors, the limits from Student's t and Ljung and Box's Q with its
//! chi-square p-value; the Durbin-Levinson recursion; and the cross correlation at each shift.
//! Also the engine's input, and the readers that turn the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};
use crate::views::plain::correlogram as plain;

/// The most values a series may hold, as the engine's `MOST_VALUES`.
pub const MOST_VALUES: usize = 100_000;

/// The settings of Autocorrelation and Partial autocorrelation.
#[derive(Clone, Debug, PartialEq)]
pub struct CorrelogramSettings {
    pub column: usize,
    /// The number of lags, or None for the default.
    pub lags: Option<f64>,
    /// Difference the series at this lag first (0 for none).
    pub difference: f64,
}

/// The settings of Cross correlation.
#[derive(Clone, Debug, PartialEq)]
pub struct CrossCorrelationSettings {
    pub x: usize,
    pub y: usize,
    pub lags: Option<f64>,
    pub difference: f64,
}

const COMMON: &str = r#"
from scipy.special import gammaincc
from scipy.stats import t as student_t

MOST_VALUES = 100_000
FEWEST = 3
MOST_LAGS = 1000  # and at most n/2: past it fewer than half the values pair up


def whole(value, what):
    if not (math.isfinite(value) and value >= 0 and value == int(value) and value <= MOST_VALUES):
        raise ValueError(f"The {what} must be a whole number.")
    return int(value)


def series(values, difference):
    """The series without the empty cells at its ends, refused with a gap inside, then differenced."""
    if len(values) > MOST_VALUES:
        raise ValueError(f"A series may hold at most {MOST_VALUES} values.")
    present = [i for i, v in enumerate(values) if v is not None]
    if not present:
        raise ValueError("The series has no values.")
    first, last = present[0], present[-1]
    x = []
    for i in range(first, last + 1):
        v = values[i]
        if v is None or not math.isfinite(v):
            raise ValueError(f"The series has a missing value in row {i + 1}; the readings must be evenly spaced, so fill the gap or shorten the series.")
        x.append(v)
    if difference > 0:
        if len(x) < difference + FEWEST:
            raise ValueError(f"Differences at lag {difference} need at least {difference + FEWEST} values.")
        x = [x[t] - x[t - difference] for t in range(difference, len(x))]
        if not all(math.isfinite(v) for v in x):
            raise ValueError("The differences are too large to work with.")
    if len(x) < FEWEST:
        raise ValueError(f"A series needs at least {FEWEST} values.")
    return x


def deviations(x):
    """The mean, and the deviations from it scaled by a power of two (None if all are the same):
    the first value plus the mean of the departures from it, so values far from 0 keep their digits.
    Values near the largest double, whose departures pass it, are worked in eighths."""
    unit = 0 if all(math.isfinite(v - x[0]) for v in x) else 3
    origin = math.ldexp(x[0], -unit)
    departures = [math.ldexp(v, -unit) - origin for v in x]
    shift = math.fsum(departures) / len(x)
    d = [v - shift for v in departures]
    mean = math.ldexp(origin + shift, unit)
    largest = max(abs(v) for v in d)
    if largest == 0 or not math.isfinite(largest):
        return mean, None
    exponent = math.frexp(largest)[1] - 1
    return mean, [math.ldexp(v, -exponent) for v in d]


def most_lags(n):
    return min(n // 2, MOST_LAGS)


def lags_of(lags, n, default):
    if lags is None:
        return min(default, most_lags(n))
    lags = whole(lags, "number of lags")
    if lags < 1 or lags > most_lags(n):
        raise ValueError(f"With {n} values, ask for 1 to {most_lags(n)} lags.")
    return lags
"#;

const AUTO: &str = r#"

def default_lags(n):
    return max(n // 4 if n <= 240 else math.isqrt(n) + 45, 1)


difference = whole(difference, "lag of the differences")
x = series(values, difference)
n = len(x)
mean, d = deviations(x)
if d is None:
    raise ValueError("Every difference is the same, so the series has no pattern to measure." if difference > 0
                     else "Every value is the same, so the series has no pattern to measure.")
lags = lags_of(lags, n, default_lags(n))
total = math.fsum(v * v for v in d)
r = [math.fsum(d[t] * d[t + k] for t in range(n - k)) / total for k in range(1, lags + 1)]
critical = float(student_t.ppf(0.975, n - 1))
"#;

const ACF: &str = r#"
rows, squares, terms = [], [], []
for k, rk in enumerate(r, start=1):
    # Bartlett's standard error, from the autocorrelations below this lag.
    se = math.sqrt((1 + 2 * math.fsum(squares)) / n)
    squares.append(rk * rk)
    terms.append(rk * rk / (n - k))
    q = n * (n + 2) * math.fsum(terms)  # Ljung and Box's Q
    rows.append({"lag": k, "r": rk, "se": se, "t": rk / se, "limit": critical * se,
                 "lbq": q, "df": k, "p": float(gammaincc(k / 2, q / 2))})

result = {"n": n, "lags": lags, "difference": difference, "mean": mean, "tCritical": critical, "rows": rows}
print(f"n = {n}, mean = {mean:.6g}, limits ±{critical:.4f}·SE")
for row in rows:
    flag = " *" if abs(row["r"]) > row["limit"] else ""
    print(f"lag {row['lag']:3d}: r = {row['r']: .4f}  SE = {row['se']:.4f}  t = {row['t']: .2f}  LBQ = {row['lbq']:.2f}  p = {row['p']:.4f}{flag}")
"#;

const PACF: &str = r#"
root = math.sqrt(n)
phi, rows = [], []
for k in range(1, lags + 1):
    # Durbin-Levinson: the order-k coefficients from the order-(k − 1) ones.
    top = r[k - 1] - math.fsum(phi[j] * r[k - 2 - j] for j in range(k - 1))
    bottom = 1 - math.fsum(phi[j] * r[j] for j in range(k - 1))
    kk = top / bottom
    phi = [phi[j] - kk * phi[k - 2 - j] for j in range(k - 1)] + [kk]
    rows.append({"lag": k, "phi": kk, "t": kk * root})

result = {"n": n, "lags": lags, "difference": difference, "mean": mean, "tCritical": critical,
          "se": 1 / root, "limit": critical / root, "rows": rows}
print(f"n = {n}, limits ±{critical / root:.4f}")
for row in rows:
    flag = " *" if abs(row["phi"]) > critical / root else ""
    print(f"lag {row['lag']:3d}: PACF = {row['phi']: .4f}  t = {row['t']: .2f}{flag}")
"#;

const CCF: &str = r#"

difference = whole(difference, "lag of the differences")
x, y = series(x, difference), series(y, difference)
if len(x) != len(y):
    raise ValueError(f"The two series must have the same number of values (the first has {len(x) + difference}, the second {len(y) + difference}).")
n = len(x)
mean_x, dx = deviations(x)
mean_y, dy = deviations(y)
if dx is None or dy is None:
    raise ValueError("Every value of a series is the same, so it cannot move with the other.")
lags = lags_of(lags, n, math.isqrt(n) + 10)
scale = math.sqrt(math.fsum(v * v for v in dx)) * math.sqrt(math.fsum(v * v for v in dy))
rows = []
for k in range(-lags, lags + 1):
    # At lag k the first series at time t + k is paired with the second at time t.
    if k >= 0:
        s = math.fsum(dx[t + k] * dy[t] for t in range(n - k))
    else:
        s = math.fsum(dx[t] * dy[t - k] for t in range(n + k))
    rows.append({"lag": k, "r": s / scale})

result = {"n": n, "lags": lags, "difference": difference, "meanX": mean_x, "meanY": mean_y,
          "limit": 2 / math.sqrt(n), "rows": rows}
print(f"n = {n}, limits ±2/√n = ±{2 / math.sqrt(n):.4f}; a peak at a negative lag means the first series leads")
for row in rows:
    flag = " *" if abs(row["r"]) > 2 / math.sqrt(n) else ""
    print(f"lag {row['lag']:4d}: r = {row['r']: .4f}{flag}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn list(values: &[Option<f64>]) -> String {
    values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")
}

fn column_values(worksheet: &Worksheet, column: usize) -> Result<(Vec<Option<f64>>, usize), String> {
    let cells = values_of(worksheet, column);
    if cells.len() > MOST_VALUES {
        return Err(format!("A series may hold at most {MOST_VALUES} values."));
    }
    Ok((cells.iter().map(finite).collect(), data_decimals(cells.iter())))
}

/// The run of Autocorrelation (`partial` false) or Partial autocorrelation: its Python, its meta
/// and the engine's input.
pub fn correlogram_script(worksheet: &Worksheet, settings: &CorrelogramSettings, partial: bool) -> Result<Built, String> {
    let (values, decimals) = column_values(worksheet, settings.column)?;
    let name = variable_name(worksheet, settings.column);
    let title = if partial { "Partial autocorrelation" } else { "Autocorrelation" };
    let mut code =
        format!("# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\n");
    code.push_str(&format!(
        "# {}: the readings in time order, None where a cell is empty.\nvalues = [{}]\nlags = {}  # None for the default\ndifference = {}  # difference the series at this lag first (0 for none)\n",
        name.replace('\n', " "),
        list(&values),
        number_or_none(settings.lags),
        js::number_to_string(settings.difference),
    ));
    code.push_str(COMMON);
    code.push_str(AUTO);
    code.push_str(if partial { PACF } else { ACF });
    let input = json!({ "values": values, "lags": settings.lags, "difference": settings.difference });
    let meta = json!({ "name": name, "decimals": decimals, "lagsGiven": settings.lags.is_some() });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

/// The run of Cross correlation: its Python, its meta and the engine's input.
pub fn cross_correlation_script(worksheet: &Worksheet, settings: &CrossCorrelationSettings) -> Result<Built, String> {
    let (x, decimals_x) = column_values(worksheet, settings.x)?;
    let (y, decimals_y) = column_values(worksheet, settings.y)?;
    let (name_x, name_y) = (variable_name(worksheet, settings.x), variable_name(worksheet, settings.y));
    let mut code =
        "# Cross correlation, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\n"
            .to_owned();
    code.push_str(&format!(
        "# The two series in time order, None where a cell is empty.\nx = [{}]  # {}\ny = [{}]  # {}\nlags = {}  # each way; None for the default\ndifference = {}  # difference both series at this lag first (0 for none)\n",
        list(&x),
        name_x.replace('\n', " "),
        list(&y),
        name_y.replace('\n', " "),
        number_or_none(settings.lags),
        js::number_to_string(settings.difference),
    ));
    code.push_str(COMMON);
    code.push_str(CCF);
    let input = json!({ "x": x, "y": y, "lags": settings.lags, "difference": settings.difference });
    let meta = json!({ "x": name_x, "y": name_y, "decimals": decimals_x.max(decimals_y), "lagsGiven": settings.lags.is_some() });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn summary(value: &Value, extra: Vec<Vec<Value>>) -> Value {
    let mut rows = vec![vec![p("cgValues"), value["n"].clone()]];
    if value["difference"].as_f64().is_some_and(|d| d > 0.0) {
        rows.push(vec![p("cgDifferenceAt"), value["difference"].clone()]);
    }
    rows.extend(extra);
    table(p("cgSeries"), &[(p("cgItem"), "text"), (p("cgValue"), "sig6")], rows)
}

/// The correlogram chart's JSON: lags, values, limits, its words.
fn chart(title: Value, y_title: Value, key: Value, limit_line: Value, rows: &[Value], field: &str, limits: Vec<f64>) -> Value {
    json!({
        "title": title,
        "xTitle": p("cgLagAxis"),
        "yTitle": y_title,
        "key": key,
        "limitLine": limit_line,
        "lags": rows.iter().map(|r| r["lag"].clone()).collect::<Vec<_>>(),
        "values": rows.iter().map(|r| r[field].clone()).collect::<Vec<_>>(),
        "limits": limits,
    })
}

fn finish(
    command: &str,
    meta: &Value,
    (plain, details): (Vec<Value>, Vec<Value>),
    tables: Vec<Value>,
    chart: Value,
    readings: Vec<Value>,
    glossary_pairs: &[(&str, &str)],
) -> Option<statlab_data::json::Js> {
    let result = json!({
        "kind": "test",
        "command": command,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "correlograms": [chart],
        "readings": readings,
        "glossary": glossary(glossary_pairs),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn beyond_mark(r: f64, limit: f64) -> Value {
    if r.abs() > limit { p("cgYes") } else { json!("") }
}

/// Autocorrelation's result, from the engine's output and the builder's meta.
pub fn read_autocorrelation(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let rows = value["rows"].as_array()?.clone();
    if rows.is_empty() {
        return None;
    }
    let name = meta["name"].clone();
    let first = summary(
        &value,
        vec![
            vec![p("cgLagsUsed"), value["lags"].clone()],
            vec![m("cgMeanOf", &[("name", name.clone())]), value["mean"].clone()],
            vec![p("cgTCritical"), value["tCritical"].clone()],
        ],
    );
    let table_rows: Vec<Vec<Value>> = rows
        .iter()
        .map(|r| {
            let (rk, limit) = (r["r"].as_f64().unwrap_or(f64::NAN), r["limit"].as_f64().unwrap_or(f64::NAN));
            vec![
                r["lag"].clone(),
                r["r"].clone(),
                r["se"].clone(),
                r["t"].clone(),
                r["limit"].clone(),
                r["lbq"].clone(),
                r["df"].clone(),
                r["p"].clone(),
                beyond_mark(rk, limit),
            ]
        })
        .collect();
    let functions = table(
        m("cgAcfTable", &[("name", name.clone())]),
        &[
            (p("cgLag"), "count"),
            (p("cgAcf"), "fixed4"),
            (p("cgSe"), "fixed4"),
            (p("cgT"), "fixed2"),
            (p("cgLimit"), "fixed4"),
            (p("cgLbq"), "fixed2"),
            (p("cgDf"), "count"),
            (p("cgP"), "p"),
            (p("cgBeyond"), "text"),
        ],
        table_rows,
    );
    let limits = rows.iter().map(|r| r["limit"].as_f64().unwrap_or(f64::NAN)).collect();
    let picture = chart(m("cgAcfChart", &[("name", name)]), p("cgAcfAxis"), p("cgAcfKey"), p("cgLimitLine"), &rows, "r", limits);
    let story = plain::acf_story(&meta, &value);
    finish(
        "stat.time-series.autocorrelation",
        &meta,
        story,
        vec![first, functions],
        picture,
        plain::acf_readings(&value),
        &[("cgGlossAcf", "glossaryCgAcf"), ("cgGlossLjung", "glossaryCgLjung"), ("cgGlossLag", "glossaryCgLag")],
    )
}

/// Partial autocorrelation's result.
pub fn read_partial_autocorrelation(
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let rows = value["rows"].as_array()?.clone();
    let limit = value["limit"].as_f64()?;
    if rows.is_empty() {
        return None;
    }
    let name = meta["name"].clone();
    let first = summary(
        &value,
        vec![
            vec![p("cgLagsUsed"), value["lags"].clone()],
            vec![m("cgMeanOf", &[("name", name.clone())]), value["mean"].clone()],
            vec![p("cgSeOne"), value["se"].clone()],
            vec![p("cgTCritical"), value["tCritical"].clone()],
            vec![p("cgLimitPlusMinus"), value["limit"].clone()],
        ],
    );
    let table_rows: Vec<Vec<Value>> = rows
        .iter()
        .map(|r| vec![r["lag"].clone(), r["phi"].clone(), r["t"].clone(), beyond_mark(r["phi"].as_f64().unwrap_or(f64::NAN), limit)])
        .collect();
    let functions = table(
        m("cgPacfTable", &[("name", name.clone())]),
        &[(p("cgLag"), "count"), (p("cgPacf"), "fixed4"), (p("cgT"), "fixed2"), (p("cgBeyond"), "text")],
        table_rows,
    );
    let picture = chart(
        m("cgPacfChart", &[("name", name)]),
        p("cgPacfAxis"),
        p("cgPacfKey"),
        p("cgLimitLine"),
        &rows,
        "phi",
        vec![limit; rows.len()],
    );
    let story = plain::pacf_story(&meta, &value);
    finish(
        "stat.time-series.partial-autocorrelation",
        &meta,
        story,
        vec![first, functions],
        picture,
        plain::pacf_readings(&value),
        &[("cgGlossPacf", "glossaryCgPacf"), ("cgGlossLag", "glossaryCgLag")],
    )
}

/// Cross correlation's result.
pub fn read_cross_correlation(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let rows = value["rows"].as_array()?.clone();
    let limit = value["limit"].as_f64()?;
    if rows.is_empty() {
        return None;
    }
    let (x, y) = (meta["x"].clone(), meta["y"].clone());
    let first = summary(
        &value,
        vec![
            vec![p("cgLagsEach"), value["lags"].clone()],
            vec![m("cgMeanOf", &[("name", x.clone())]), value["meanX"].clone()],
            vec![m("cgMeanOf", &[("name", y.clone())]), value["meanY"].clone()],
            vec![p("cgLimitTwo"), value["limit"].clone()],
        ],
    );
    let table_rows: Vec<Vec<Value>> =
        rows.iter().map(|r| vec![r["lag"].clone(), r["r"].clone(), beyond_mark(r["r"].as_f64().unwrap_or(f64::NAN), limit)]).collect();
    let functions = table(
        m("cgCcfTable", &[("x", x.clone()), ("y", y.clone())]),
        &[(p("cgLag"), "number"), (p("cgCcf"), "fixed4"), (p("cgBeyond"), "text")],
        table_rows,
    );
    let picture = chart(
        m("cgCcfChart", &[("x", x.clone()), ("y", y.clone())]),
        p("cgCcfAxis"),
        m("cgCcfKey", &[("x", x), ("y", y)]),
        p("cgLimitLineTwo"),
        &rows,
        "r",
        vec![limit; rows.len()],
    );
    let story = plain::ccf_story(&meta, &value);
    finish(
        "stat.time-series.cross-correlation",
        &meta,
        story,
        vec![first, functions],
        picture,
        plain::ccf_readings(&meta, &value),
        &[("cgGlossCcf", "glossaryCgCcf"), ("cgGlossLag", "glossaryCgLag")],
    )
}
