//! Stat › Time Series › Decomposition (P9): the Show-code Python that computes it in exact
//! fractions, step for step as the Rust engine does (statlab-engine's `decomposition.rs`), the same
//! data for the engine, and the reader that turns the engine's output into a "test" result: the
//! seasonal indices, the trend, the accuracy measures, the forecasts, each value's components, and
//! the plots of the data with its fits and forecasts, of the components, and of the indices.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::trend_analysis::{accuracy_table, forecast_table, py_list, series, time_plot};
use super::{Built, PythonScript, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DecompositionSettings {
    pub column: usize,
    /// The number of periods in a season.
    pub length: f64,
    /// "multiplicative" or "additive".
    pub model: String,
    /// "trend" (trend plus seasonal) or "seasonal" (seasonal only).
    pub components: String,
    /// The first value's place in the season, 1 to the length.
    pub first: f64,
    pub forecasts: f64,
    pub origin: Option<f64>,
}

const CODE: &str = r#"
MOST_VALUES, MOST_LENGTH, MOST_FORECASTS = 100000, 1000, 1000

if model not in ("multiplicative", "additive"):
    raise ValueError("The model is multiplicative or additive.")
if components not in ("trend", "seasonal"):
    raise ValueError("The components are the trend and the seasonal pattern, or the seasonal pattern only.")
if not (math.isfinite(length) and length == int(length) and 2 <= length <= MOST_LENGTH):
    raise ValueError(f"The seasonal length is a whole number from 2 to {MOST_LENGTH}.")
L = int(length)
if not (math.isfinite(first) and first == int(first) and 1 <= first <= L):
    raise ValueError(f"The first value's place in the season is a whole number from 1 to {L}.")
if not (math.isfinite(forecasts) and forecasts >= 0 and forecasts == int(forecasts)):
    raise ValueError("The number of forecasts is a whole number, 0 or more.")
forecasts = int(forecasts)
if forecasts > MOST_FORECASTS:
    raise ValueError(f"Ask for at most {MOST_FORECASTS} forecasts.")
values = [None if v is None or not math.isfinite(v) else float(v) for v in values]
while values and values[-1] is None:
    values.pop()
if len(values) > MOST_VALUES:
    raise ValueError(f"Decomposition takes at most {MOST_VALUES} values.")
if origin is None:
    n = len(values)
else:
    if not (math.isfinite(origin) and origin >= 1 and origin == int(origin)) or origin > len(values):
        raise ValueError(f"The forecast origin is a row from 1 to {len(values)}, the last value.")
    n = int(origin)
if None in values[:n]:
    raise ValueError(f"Decomposition needs every value of the series; row {values.index(None) + 1} is missing.")
if n < 2 * L:
    raise ValueError(f"Decomposition needs at least two full seasons, {2 * L} values.")
mult = model == "multiplicative"
if mult and any(v <= 0 for v in values[:n]):
    raise ValueError("A multiplicative decomposition needs every value above 0; use the additive model.")
y = [Fraction(v) for v in values[:n]]


def season(t):
    """The place in the season of the value at t = 0, 1, ... (0 to L - 1)."""
    return (int(first) - 1 + t) % L


def median(v):
    v = sorted(v)
    k = len(v)
    return v[k // 2] if k % 2 else (v[k // 2 - 1] + v[k // 2]) / 2


def num(x):
    return None if x is None else float(x)


# 1. The centered moving average of length L (for an even L, the 2 x L average).
half = L // 2
cma = [None] * n
for t in range(half, n - half):
    if L % 2:
        cma[t] = sum(y[t - half:t + half + 1]) / L
    else:
        cma[t] = (y[t - half] / 2 + sum(y[t - half + 1:t + half]) + y[t + half] / 2) / L
# 2. The raw seasonal values; 3. each season's median, rescaled: the seasonal indices.
raw = [None if c is None else (y[t] / c if mult else y[t] - c) for t, c in enumerate(cma)]
medians = [median([r for t, r in enumerate(raw) if r is not None and season(t) == j]) for j in range(L)]
if mult:
    total = sum(medians)
    if total <= 0:
        raise ValueError("The seasonal medians add up to 0 or less, so they cannot be scaled to average 1.")
    indices = [x * L / total for x in medians]
else:
    indices = [x - sum(medians) / L for x in medians]
s = [indices[season(t)] for t in range(n)]
# 4. The seasonally adjusted data and the trend: a least-squares line, or their mean.
adjusted = [y[t] / s[t] if mult else y[t] - s[t] for t in range(n)]
if components == "trend":
    mt = Fraction(n + 1, 2)
    ma = sum(adjusted) / n
    b1 = sum((t + 1 - mt) * (a - ma) for t, a in enumerate(adjusted)) / sum((t + 1 - mt) ** 2 for t in range(n))
    b0 = ma - b1 * mt
    coefficients, level = [float(b0), float(b1)], None
else:
    b0, b1 = sum(adjusted) / n, Fraction(0)
    coefficients, level = None, float(b0)
trend = [b0 + b1 * (t + 1) for t in range(n)]
# 5. The fits, the errors and the components.
fits = [trend[t] * s[t] if mult else trend[t] + s[t] for t in range(n)]
errors = [y[t] - fits[t] for t in range(n)]
nonzero = [abs(errors[t] / y[t]) for t in range(n) if y[t] != 0]
periods = list(range(n + 1, n + forecasts + 1))
ahead = [(b0 + b1 * t) * indices[season(t - 1)] if mult else b0 + b1 * t + indices[season(t - 1)] for t in periods]
result = {
    "model": model,
    "components": components,
    "seasonalLength": L,
    "first": int(first),
    "length": n,
    "values": values[:n],
    "seasons": [season(t) + 1 for t in range(n)],
    "movingAverage": [num(c) for c in cma],
    "raw": [num(r) for r in raw],
    "medians": [float(x) for x in medians],
    "indices": [float(x) for x in indices],
    "coefficients": coefficients,
    "level": level,
    "trend": [float(x) for x in trend],
    "seasonal": [float(x) for x in s],
    "fits": [float(x) for x in fits],
    "residuals": [float(e) for e in errors],
    "detrended": [(num(y[t] / trend[t]) if trend[t] > 0 else None) if mult else float(y[t] - trend[t]) for t in range(n)],
    "adjusted": [float(x) for x in adjusted],
    "adjustedDetrended": [(num(y[t] / fits[t]) if fits[t] > 0 else None) if mult else float(errors[t]) for t in range(n)],
    "mape": float(100 * sum(nonzero) / len(nonzero)) if nonzero else None,
    "mad": float(sum(abs(e) for e in errors) / n),
    "msd": float(sum(e * e for e in errors) / n),
    "forecastPeriods": periods,
    "forecasts": [float(x) for x in ahead],
    "actual": [values[t - 1] if t <= len(values) else None for t in periods],
}
print("Seasonal indices:", [round(float(x), 6) for x in indices])
print("Trend:", coefficients if coefficients else level)
print(f"MAPE = {result['mape']}, MAD = {result['mad']:.6g}, MSD = {result['msd']:.6g}")
"#;

fn py_value(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), statlab_data::js::number_to_string)
}

/// The run of a decomposition: its Python, its meta and the engine's input.
pub fn decomposition_script(worksheet: &Worksheet, settings: &DecompositionSettings) -> Result<Built, String> {
    let values = series(worksheet, settings.column);
    let name = variable_name(worksheet, settings.column);
    let mut code = String::from(
        "# Decomposition, as computed by StatLab (https://statlab.cc), in exact fractions.\n# Runs as is with Python 3.\nimport math\nfrom fractions import Fraction\n",
    );
    code.push_str(&format!(
        "\n# {name}, in time order.\nvalues = [\n{}\n]\nlength = {}  # periods in a season\nmodel = {}  # \"multiplicative\" or \"additive\"\ncomponents = {}  # \"trend\": trend plus seasonal; \"seasonal\": seasonal only\nfirst = {}  # the first value's place in the season\nforecasts = {}  # periods to forecast\norigin = {}  # the last row decomposed (None: every row)\n",
        py_list(&values),
        statlab_data::js::number_to_string(settings.length),
        json!(settings.model),
        json!(settings.components),
        statlab_data::js::number_to_string(settings.first),
        statlab_data::js::number_to_string(settings.forecasts),
        py_value(settings.origin),
    ));
    code.push_str(CODE);
    let mut input = json!({
        "values": values,
        "length": settings.length,
        "model": settings.model,
        "components": settings.components,
        "first": settings.first,
        "forecasts": settings.forecasts,
    });
    if let Some(origin) = settings.origin {
        input["origin"] = json!(origin);
    }
    let meta = json!({ "column": name, "rows": values.len(), "decimals": data_decimals(values_of(worksheet, settings.column).iter()) });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|v| v.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// A decomposition result, from the engine's output and the builder's meta.
pub fn read_decomposition(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() || !value["seasonalLength"].is_u64() || !value["indices"].is_array() {
        return None;
    }
    let name = json!(meta["column"].as_str().unwrap_or_default());
    let mult = value["model"] == "multiplicative";
    let with_trend = value["components"] == "trend";
    let model = p(if mult { "dcMultiplicative" } else { "dcAdditive" });
    // The seasonal indices.
    let indices = table(
        m("dcIndicesTable", &[("model", model.clone())]),
        &[(p("dcSeason"), "count"), (p("dcMedian"), "sig6"), (p("dcIndex"), "sig6")],
        (0..value["indices"].as_array()?.len())
            .map(|j| vec![json!(j + 1), value["medians"][j].clone(), value["indices"][j].clone()])
            .collect(),
    );
    let trend = if with_trend {
        table(
            p("dcTrendTable"),
            &[(p("trTerm"), "text"), (p("trCoefficient"), "sig6")],
            vec![vec![p("trB0"), value["coefficients"][0].clone()], vec![p("trB1"), value["coefficients"][1].clone()]],
        )
    } else {
        table(p("dcLevelTable"), &[(p("dcLevel"), "sig6")], vec![vec![value["level"].clone()]])
    };
    let mut tables = vec![indices, trend, accuracy_table(&value)];
    tables.extend(forecast_table(&value));
    let data = floats(&value["values"]);
    if data.len() <= 2000 {
        let rows = (0..data.len())
            .map(|i| {
                vec![
                    json!(i + 1),
                    value["seasons"][i].clone(),
                    json!(data[i]),
                    value["movingAverage"][i].clone(),
                    value["trend"][i].clone(),
                    value["seasonal"][i].clone(),
                    value["detrended"][i].clone(),
                    value["adjusted"][i].clone(),
                    value["fits"][i].clone(),
                    value["residuals"][i].clone(),
                ]
            })
            .collect();
        tables.push(table(
            p("trEach"),
            &[
                (p("trTime"), "count"),
                (p("dcSeason"), "count"),
                (m("anomName", &[("name", name.clone())]), "sig6"),
                (p("dcMovingAverage"), "sig6"),
                (p("dcTrend"), "sig6"),
                (p("dcSeasonal"), "sig6"),
                (p("dcDetrended"), "sig6"),
                (p("dcAdjusted"), "sig6"),
                (p("trFit"), "sig6"),
                (p("dcError"), "sig6"),
            ],
            rows,
        ));
    }
    let as_values = |key: &str| value[key].as_array().cloned().unwrap_or_default();
    let plot = time_plot(
        m("dcPlotTitle", &[("name", name.clone())]),
        m("anomName", &[("name", name.clone())]),
        &data,
        &[(p("trFits"), as_values("fits")), (p("dcTrend"), as_values("trend"))],
        &value,
    );
    // The component analysis: each of the four series against time.
    let xs: Vec<usize> = (1..=data.len()).collect();
    let component = |title: &str, key: Option<&str>, y_title: Value| {
        let ys: Vec<Value> = key.map_or_else(|| data.iter().map(|v| json!(v)).collect(), as_values);
        let marks: Vec<[f64; 2]> = ys.iter().enumerate().filter_map(|(i, y)| y.as_f64().map(|y| [(i + 1) as f64, y])).collect();
        json!({
            "title": m(title, &[("name", name.clone())]),
            "xTitle": p("trTime"),
            "yTitle": y_title,
            "series": [{ "name": p("dcComponentLine"), "xs": xs, "ys": ys, "color": 0 }],
            "marks": marks,
            "fitY": true,
            "key": p("dcCompKey"),
        })
    };
    let ratio = |key: &str| p(if mult { key } else { "dcDifference" });
    let mut curves = vec![
        plot,
        component("dcCompData", None, m("anomName", &[("name", name.clone())])),
        component("dcCompDetrended", Some("detrended"), ratio("dcRatio")),
        component("dcCompAdjusted", Some("adjusted"), m("anomName", &[("name", name.clone())])),
        component("dcCompBoth", Some("adjustedDetrended"), ratio("dcRatio")),
    ];
    // The seasonal indices by season.
    let seasons: Vec<usize> = (1..=value["indices"].as_array()?.len()).collect();
    let index_marks: Vec<[f64; 2]> =
        value["indices"].as_array()?.iter().enumerate().filter_map(|(j, v)| v.as_f64().map(|v| [(j + 1) as f64, v])).collect();
    curves.push(json!({
        "title": m("dcIndexPlot", &[("name", name.clone())]),
        "xTitle": p("dcSeason"),
        "yTitle": p("dcIndex"),
        "series": [{ "name": p("dcIndex"), "xs": seasons, "ys": value["indices"], "color": 0 }],
        "marks": index_marks,
        "fitY": true,
        "reference": if mult { 1.0 } else { 0.0 },
        "key": p("dcIndexKey"),
    }));
    let mut readings = vec![m("dcReadIndices", &[("model", model.clone()), ("length", num("count", &value["seasonalLength"]))])];
    readings.push(if with_trend {
        m("dcReadTrend", &[("b0", num("sig6", &value["coefficients"][0])), ("b1", num("sig6", &value["coefficients"][1]))])
    } else {
        m("dcReadLevel", &[("level", num("sig6", &value["level"]))])
    });
    readings.push(m(
        "trReadAccuracy",
        &[("mape", num("sig4", &value["mape"])), ("mad", num("sig4", &value["mad"])), ("msd", num("sig4", &value["msd"]))],
    ));
    let (plain, details) = crate::views::plain::decomposition::decomposition_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.time-series.decomposition",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "readings": readings,
        "glossary": glossary(&[
            ("dcIndexTerm", "glossaryDcIndex"),
            ("dcMovingAverageTerm", "glossaryDcMovingAverage"),
            ("trMapeTerm", "glossaryTrMape"),
            ("trMadTerm", "glossaryTrMad"),
            ("trMsdTerm", "glossaryTrMsd"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
