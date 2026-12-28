//! Stat › Dominant-Cause Tools › Realistic tolerance parallelogram (P5): the Show-code Python that
//! computes it step for step as the Rust engine does (statlab-engine's `tolerance_parallelogram.rs`),
//! the same data for the engine, and the reader that turns the engine's output into a "test"
//! result: the fitted line, the band about it, the realistic tolerance for the cause, and the plot
//! of the pairs with the line, the band, the specification and the tolerance's limits.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ParallelogramSettings {
    /// The cause.
    pub x: usize,
    /// The output.
    pub y: usize,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    /// "sigma" (k residual standard deviations), "enclose" (the largest residual) or
    /// "prediction" (the prediction interval's half-width at the mean of X).
    pub band: String,
    pub k: f64,
    pub level: f64,
}

const CODE: &str = r#"

def mean(v):
    return math.fsum(v) / len(v)


n = len(x)
if n < 3:
    raise ValueError("A realistic tolerance parallelogram needs at least 3 pairs.")
if n > 10000:
    raise ValueError("A realistic tolerance parallelogram takes at most 10000 pairs.")
if any(abs(v) > 1e150 for v in x + y + [lsl or 0.0, usl or 0.0]):
    raise ValueError("A realistic tolerance parallelogram needs finite values no larger than 1e150 in size.")
if lsl is None and usl is None:
    raise ValueError("A realistic tolerance parallelogram needs the output's lower or upper specification limit.")
if lsl is not None and usl is not None and lsl >= usl:
    raise ValueError("The lower specification limit must be below the upper one.")
# The pairs as departures from the first pair, so values far from 0 keep their digits.
x0, y0 = x[0], y[0]
dx = [v - x0 for v in x]
dy = [v - y0 for v in y]
mx, my = mean(dx), mean(dy)
cx = [v - mx for v in dx]
cy = [v - my for v in dy]
sxx = math.fsum(v * v for v in cx)
if sxx == 0:
    raise ValueError("A realistic tolerance parallelogram needs the cause to take more than one value.")
sxy = math.fsum(a * b for a, b in zip(cx, cy))
syy = math.fsum(v * v for v in cy)
slope = sxy / sxx
residuals = [b - slope * a for a, b in zip(cx, cy)]
sse = math.fsum(r * r for r in residuals)
df = n - 2.0
s = math.sqrt(sse / df)
max_residual = max(abs(r) for r in residuals)
se_slope = s / math.sqrt(sxx)
t_slope = slope / se_slope if se_slope > 0 else None

# The band's half-width h about the line.
if band == "sigma":
    half, multiplier = k * s, k
elif band == "enclose":
    half, multiplier = max_residual, None
else:
    multiplier = -stats.t.ppf((1 - level) / 2, df) * math.sqrt(1 + 1 / n)
    half = multiplier * s


def at(limit, toward):
    """Where a band line meets a limit: x-bar + (limit -/+ h - y-bar) / slope."""
    return x0 + mx + ((limit - y0) - my + toward) / slope


low = high = low_from = high_from = None
if slope == 0:
    fits = (lsl is None or y0 + my - half >= lsl) and (usl is None or y0 + my + half <= usl)
else:
    from_lsl = None if lsl is None else at(lsl, half)
    from_usl = None if usl is None else at(usl, -half)
    if slope > 0:
        low, high = from_lsl, from_usl
        low_from, high_from = (None if from_lsl is None else "lsl"), (None if from_usl is None else "usl")
    else:
        low, high = from_usl, from_lsl
        low_from, high_from = (None if from_usl is None else "usl"), (None if from_lsl is None else "lsl")
    fits = low <= high if low is not None and high is not None else True

result = {
    "n": n,
    "xMean": x0 + mx,
    "yMean": y0 + my,
    "xMin": min(x),
    "xMax": max(x),
    "slope": slope,
    "intercept": y0 + my - slope * (x0 + mx),
    "s": s,
    "rSq": 1 - sse / syy if syy > 0 else None,
    "seSlope": se_slope,
    "tSlope": t_slope,
    "pSlope": None if t_slope is None else 2 * stats.t.sf(abs(t_slope), df),
    "df": df,
    "maxResidual": max_residual,
    "band": band,
    "half": half,
    "multiplier": multiplier,
    "lsl": lsl,
    "usl": usl,
    "low": low,
    "high": high,
    "lowFrom": low_from,
    "highFrom": high_from,
    "fits": fits,
    "bandShare": 2 * half / (usl - lsl) if lsl is not None and usl is not None else None,
}
print(f"Output = {result['intercept']:.6g} + {slope:.6g} * cause, s = {s:.6g}")
print(f"Band half-width h = {half:.6g}")
print(f"Realistic tolerance for the cause: {low} to {high}")
"#;

fn py_number(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), statlab_data::js::number_to_string)
}

/// The run of a realistic tolerance parallelogram: its Python, its meta and the engine's input.
pub fn parallelogram_script(worksheet: &Worksheet, settings: &ParallelogramSettings) -> Result<Built, String> {
    let (xs, ys) = (values_of(worksheet, settings.x), values_of(worksheet, settings.y));
    let mut x = Vec::new();
    let mut y = Vec::new();
    for row in 0..xs.len().max(ys.len()) {
        if let (Some(a), Some(b)) = (xs.get(row).and_then(finite), ys.get(row).and_then(finite)) {
            x.push(a);
            y.push(b);
        }
    }
    let (x_name, y_name) = (variable_name(worksheet, settings.x), variable_name(worksheet, settings.y));
    let line = |values: &[f64]| {
        values
            .chunks(10)
            .map(|chunk| format!("    {},", chunk.iter().map(|v| statlab_data::js::number_to_string(*v)).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut code = String::from(
        "# Realistic tolerance parallelogram, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\nfrom scipy import stats\n",
    );
    code.push_str(&format!(
        "\n# The cause ({x_name}) and the output ({y_name}), in the rows where both are numbers.\nx = [\n{}\n]\ny = [\n{}\n]\nlsl, usl = {}, {}  # the output's specification limits (None where there is none)\nband = {}  # \"sigma\": k residual standard deviations; \"enclose\": the largest residual; \"prediction\": a prediction interval\nk = {}\nlevel = {}  # of the prediction interval\n",
        line(&x),
        line(&y),
        py_number(settings.lsl),
        py_number(settings.usl),
        json!(settings.band),
        statlab_data::js::number_to_string(settings.k),
        statlab_data::js::number_to_string(settings.level),
    ));
    code.push_str(CODE);
    let input = json!({ "x": x, "y": y, "lsl": settings.lsl, "usl": settings.usl, "band": settings.band, "k": settings.k, "level": settings.level });
    let x_cells: Vec<statlab_data::worksheet::CellValue> = x.iter().map(|v| Some(statlab_data::worksheet::Value::Number(*v))).collect();
    let y_cells: Vec<statlab_data::worksheet::CellValue> = y.iter().map(|v| Some(statlab_data::worksheet::Value::Number(*v))).collect();
    let mut meta = json!({
        "x": x_name,
        "y": y_name,
        "decimals": data_decimals(y_cells.iter()),
        "xDecimals": data_decimals(x_cells.iter()),
        "level": settings.level,
    });
    if x.len() <= 5000 {
        meta["pairs"] = json!(x.iter().zip(&y).map(|(a, b)| [a, b]).collect::<Vec<_>>());
    }
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A realistic tolerance parallelogram result, from the engine's output and the builder's meta.
pub fn read_parallelogram(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() || !value["n"].is_u64() {
        return None;
    }
    let x_name = json!(meta["x"].as_str().unwrap_or_default());
    let y_name = json!(meta["y"].as_str().unwrap_or_default());
    let fit = table(
        p("tpFit"),
        &[
            (p("tpSlope"), "sig6"),
            (p("tpIntercept"), "sig6"),
            (p("tpS"), "sig6"),
            (p("tpRSq"), "fixed2"),
            (p("mgT"), "fixed2"),
            (p("mgP"), "p"),
            (p("mvN"), "count"),
        ],
        vec![vec![
            value["slope"].clone(),
            value["intercept"].clone(),
            value["s"].clone(),
            json!(value["rSq"].as_f64().map(|r| r * 100.0)),
            value["tSlope"].clone(),
            value["pSlope"].clone(),
            value["n"].clone(),
        ]],
    );
    let band_name = band_name(&value, &meta);
    let tolerance = table(
        p("tpTolerance"),
        &[
            (p("tpBand"), "text"),
            (p("tpHalf"), "sig6"),
            (m("tpLow", &[("name", x_name.clone())]), "sig6"),
            (m("tpHigh", &[("name", x_name.clone())]), "sig6"),
            (p("tpBandShare"), "fixed2"),
        ],
        vec![vec![
            band_name.clone(),
            value["half"].clone(),
            value["low"].clone(),
            value["high"].clone(),
            json!(value["bandShare"].as_f64().map(|share| share * 100.0)),
        ]],
    );
    let mut readings = vec![m(
        "tpReadLine",
        &[
            ("y", y_name.clone()),
            ("x", x_name.clone()),
            ("intercept", num("sig6", &value["intercept"])),
            ("slope", num("sig6", &value["slope"])),
            ("s", num("sig6", &value["s"])),
        ],
    )];
    readings.push(m("tpReadBand", &[("band", band_name), ("half", num("sig6", &value["half"]))]));
    let fits = value["fits"].as_bool() == Some(true);
    let (low, high) = (value["low"].as_f64(), value["high"].as_f64());
    readings.push(if value["slope"].as_f64() == Some(0.0) {
        p(if fits { "tpReadFlatFits" } else { "tpReadFlatFails" })
    } else if !fits {
        p("tpReadNone")
    } else {
        match (low, high) {
            (Some(_), Some(_)) => {
                m("tpReadBoth", &[("name", x_name.clone()), ("low", num("sig6", &value["low"])), ("high", num("sig6", &value["high"]))])
            }
            (Some(_), None) => m("tpReadAbove", &[("name", x_name.clone()), ("low", num("sig6", &value["low"]))]),
            (None, Some(_)) => m("tpReadBelow", &[("name", x_name.clone()), ("high", num("sig6", &value["high"]))]),
            (None, None) => p("tpReadFlatFits"),
        }
    });
    if value["pSlope"].as_f64().is_some_and(|pv| pv >= 0.05) {
        readings.push(m("tpReadWeak", &[("p", crate::views::plain::p_shown(value["pSlope"].as_f64().unwrap_or(1.0)))]));
    }
    let (x_min, x_max) = (value["xMin"].as_f64()?, value["xMax"].as_f64()?);
    if fits && (low.is_some_and(|l| l < x_min) || high.is_some_and(|h| h > x_max)) {
        readings.push(p("tpReadBeyond"));
    }
    // The plot: the pairs, the line, the band's lines, the specification and the tolerance's limits.
    let (slope, intercept, half) = (value["slope"].as_f64()?, value["intercept"].as_f64()?, value["half"].as_f64()?);
    let mut lo = x_min;
    let mut hi = x_max;
    for end in [low, high].into_iter().flatten().filter(|_| fits) {
        lo = lo.min(end);
        hi = hi.max(end);
    }
    let pad = (hi - lo) * 0.05;
    let (lo, hi) = if pad > 0.0 { (lo - pad, hi + pad) } else { (lo - 1.0, hi + 1.0) };
    let at = |x: f64| intercept + slope * x;
    let marks: Vec<[f64; 2]> =
        meta["pairs"].as_array().into_iter().flatten().filter_map(|pair| Some([pair.get(0)?.as_f64()?, pair.get(1)?.as_f64()?])).collect();
    let mut series = vec![
        json!({ "name": p("tpLine"), "xs": [lo, hi], "ys": [at(lo), at(hi)], "color": 0 }),
        json!({ "name": p("tpBandLines"), "xs": [lo, hi, (lo + hi) / 2.0, lo, hi], "ys": [at(lo) + half, at(hi) + half, Value::Null, at(lo) - half, at(hi) - half], "color": 1, "dashed": true }),
    ];
    let mut y_values: Vec<f64> = vec![at(lo) - half, at(lo) + half, at(hi) - half, at(hi) + half];
    y_values.extend(marks.iter().map(|[_, y]| *y));
    for (key, name) in [("lsl", "tpLsl"), ("usl", "tpUsl")] {
        if let Some(limit) = value[key].as_f64() {
            y_values.push(limit);
            series.push(json!({ "name": p(name), "xs": [lo, hi], "ys": [limit, limit], "color": 2, "dashed": true }));
        }
    }
    let y_lo = y_values.iter().copied().fold(f64::INFINITY, f64::min);
    let y_hi = y_values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let ends: Vec<f64> = [low, high].into_iter().flatten().filter(|_| fits).collect();
    if !ends.is_empty() {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for (i, end) in ends.iter().enumerate() {
            if i > 0 {
                xs.push((ends[0] + end) / 2.0);
                ys.push(Value::Null);
            }
            xs.extend([*end, *end]);
            ys.extend([json!(y_lo), json!(y_hi)]);
        }
        series.push(json!({ "name": m("tpLimits", &[("name", x_name.clone())]), "xs": xs, "ys": ys, "color": 3 }));
    }
    let curve = json!({
        "title": m("tpTitle", &[("y", y_name.clone()), ("x", x_name.clone())]),
        "xTitle": m("anomName", &[("name", x_name.clone())]),
        "yTitle": m("anomName", &[("name", y_name.clone())]),
        "series": series,
        "marks": marks,
        "fitY": true,
        "key": p("tpKey"),
    });
    let (plain, details) = crate::views::plain::agreement_tolerance::parallelogram_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.dominant-cause.tolerance-parallelogram",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": [fit, tolerance],
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[("tpTerm", "glossaryTp"), ("tpBandTerm", "glossaryTpBand")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The band's name, with its multiple of s or the prediction interval's level (from the meta).
pub(crate) fn band_name(value: &Value, meta: &Value) -> Value {
    match value["band"].as_str() {
        Some("enclose") => p("tpBandEnclose"),
        Some("prediction") => m("tpBandPrediction", &[("level", num("percent", &json!(meta["level"].as_f64().unwrap_or(0.95))))]),
        _ => m("tpBandSigma", &[("k", num("number", &value["multiplier"]))]),
    }
}
