//! Stat › Dominant-Cause Tools › Measurement agreement plot (P5): the Show-code Python that
//! computes it step for step as the Rust engine does (statlab-engine's `measurement_agreement.rs`),
//! the same data for the engine, and the reader that turns the engine's output into a "test"
//! result: the band's length and width with their ratio, the parts' and the measurement's spread,
//! the bias between the readings, and the plot of the second reading against the first.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AgreementSettings {
    pub first: usize,
    pub second: usize,
    /// "range" (the band enclosing every point) or "sd" (±3 standard deviations).
    pub band: String,
    pub level: f64,
    pub guide: f64,
}

const CODE: &str = r#"

def mean(v):
    return math.fsum(v) / len(v)


def sd(v):
    m = mean(v)
    return math.sqrt(math.fsum((x - m) * (x - m) for x in v) / (len(v) - 1))


n = len(first)
if n < 3:
    raise ValueError("A measurement agreement plot needs at least 3 parts read twice.")
if n > 10000:
    raise ValueError("A measurement agreement plot takes at most 10000 parts.")
if any(abs(v) > 1e150 for v in first + second):
    raise ValueError("A measurement agreement plot needs finite readings no larger than 1e150 in size.")
root2 = math.sqrt(2)
# The readings as departures from the first one, so readings far from 0 keep their digits.
origin = first[0]
a = [x - origin for x in first]
b = [y - origin for y in second]
averages = [(x + y) / 2 for x, y in zip(a, b)]
differences = [y - x for x, y in zip(first, second)]

# Along the line of agreement u = (x1 + x2)/sqrt(2), across it v = (x2 - x1)/sqrt(2).
range_p = root2 * (max(averages) - min(averages))
range_m = (max(differences) - min(differences)) / root2
s_average, s_difference = sd(averages), sd(differences)
sd_p = 6 * root2 * s_average
sd_m = 6 * s_difference / root2


def ratio(p, m):
    return p / m if m > 0 else None


bias = mean(differences)
if band == "range":
    delta_p, delta_m, chosen = range_p, range_m, ratio(range_p, range_m)
    u_low, u_high = root2 * min(averages), root2 * max(averages)
    v_low, v_high = min(differences) / root2, max(differences) / root2
else:
    u, v = root2 * mean(averages), bias / root2
    delta_p, delta_m, chosen = sd_p, sd_m, ratio(sd_p, sd_m)
    u_low, u_high, v_low, v_high = u - sd_p / 2, u + sd_p / 2, v - sd_m / 2, v + sd_m / 2
u_low, u_high = u_low + root2 * origin, u_high + root2 * origin

# The measurement's spread from the differences, the parts' from the averages.
sigma_m = s_difference / root2
sigma_p = math.sqrt(max(s_average * s_average - sigma_m * sigma_m / 2, 0.0))
sigma_total = math.sqrt(sigma_p * sigma_p + sigma_m * sigma_m)

# The bias between the readings: the paired t test and interval.
df = n - 1.0
se = s_difference / math.sqrt(n)
t = bias / se if se > 0 else None
half = -stats.t.ppf((1 - level) / 2, df) * se if se > 0 else None

result = {
    "n": n,
    "meanFirst": origin + mean(a),
    "meanSecond": origin + mean(b),
    "averageLow": origin + min(averages),
    "averageHigh": origin + max(averages),
    "differenceLow": min(differences),
    "differenceHigh": max(differences),
    "rangeP": range_p,
    "rangeM": range_m,
    "rangeRatio": ratio(range_p, range_m),
    "sdP": sd_p,
    "sdM": sd_m,
    "sdRatio": ratio(sd_p, sd_m),
    "band": band,
    "deltaP": delta_p,
    "deltaM": delta_m,
    "ratio": chosen,
    "guide": guide,
    "passes": chosen >= guide if chosen is not None else delta_p > 0,
    "uLow": u_low,
    "uHigh": u_high,
    "vLow": v_low,
    "vHigh": v_high,
    "sigmaM": sigma_m,
    "sigmaP": sigma_p,
    "sigmaTotal": sigma_total,
    "shareM": sigma_m / sigma_total if sigma_total > 0 else None,
    "bias": bias,
    "sdDifference": s_difference,
    "se": se,
    "df": df,
    "t": t,
    "p": None if t is None else 2 * stats.t.sf(abs(t), df),
    "level": level,
    "biasLower": None if half is None else bias - half,
    "biasUpper": None if half is None else bias + half,
}
print(f"Delta p = {delta_p:.6g}, Delta m = {delta_m:.6g}, ratio = {chosen}")
print(f"Measurement sigma = {sigma_m:.6g}, parts sigma = {sigma_p:.6g}")
print(f"Mean difference = {bias:.6g}, p = {result['p']}")
"#;

/// The run of a measurement agreement plot: its Python, its meta and the engine's input.
pub fn agreement_script(worksheet: &Worksheet, settings: &AgreementSettings) -> Result<Built, String> {
    let (xs, ys) = (values_of(worksheet, settings.first), values_of(worksheet, settings.second));
    let mut first = Vec::new();
    let mut second = Vec::new();
    for row in 0..xs.len().max(ys.len()) {
        if let (Some(x), Some(y)) = (xs.get(row).and_then(finite), ys.get(row).and_then(finite)) {
            first.push(x);
            second.push(y);
        }
    }
    let (first_name, second_name) = (variable_name(worksheet, settings.first), variable_name(worksheet, settings.second));
    let line = |values: &[f64]| {
        values
            .chunks(10)
            .map(|chunk| format!("    {},", chunk.iter().map(|v| statlab_data::js::number_to_string(*v)).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let mut code = String::from(
        "# Measurement agreement plot, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\nfrom scipy import stats\n",
    );
    code.push_str(&format!(
        "\n# Each part's two readings, in the rows where both are numbers: {first_name} and {second_name}.\nfirst = [\n{}\n]\nsecond = [\n{}\n]\nband = {}  # \"range\": the box enclosing every point; \"sd\": 6 standard deviations\nlevel = {}  # of the bias's interval\nguide = {}  # the least length-to-width ratio that passes\n",
        line(&first),
        line(&second),
        json!(settings.band),
        statlab_data::js::number_to_string(settings.level),
        statlab_data::js::number_to_string(settings.guide),
    ));
    code.push_str(CODE);
    let input = json!({ "first": first, "second": second, "band": settings.band, "level": settings.level, "guide": settings.guide });
    let cells: Vec<statlab_data::worksheet::CellValue> =
        first.iter().chain(&second).map(|v| Some(statlab_data::worksheet::Value::Number(*v))).collect();
    let mut meta = json!({
        "first": first_name,
        "second": second_name,
        "decimals": data_decimals(cells.iter()),
    });
    if first.len() <= 5000 {
        meta["pairs"] = json!(first.iter().zip(&second).map(|(x, y)| [x, y]).collect::<Vec<_>>());
    }
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A measurement agreement plot result, from the engine's output and the builder's meta.
pub fn read_agreement(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() || !value["n"].is_u64() {
        return None;
    }
    let first = json!(meta["first"].as_str().unwrap_or_default());
    let second = json!(meta["second"].as_str().unwrap_or_default());
    let chosen = value["band"].as_str() == Some("sd");
    let ratio = |x: &Value| json!(x.as_f64());
    let bands = table(
        p("mgBands"),
        &[(p("mgBand"), "text"), (p("mgDeltaP"), "stat"), (p("mgDeltaM"), "stat"), (p("mgRatio"), "fixed2")],
        vec![
            vec![
                p(if chosen { "mgBandRange" } else { "mgBandRangeChosen" }),
                value["rangeP"].clone(),
                value["rangeM"].clone(),
                ratio(&value["rangeRatio"]),
            ],
            vec![
                p(if chosen { "mgBandSdChosen" } else { "mgBandSd" }),
                value["sdP"].clone(),
                value["sdM"].clone(),
                ratio(&value["sdRatio"]),
            ],
        ],
    );
    let total = value["sigmaTotal"].as_f64();
    let share = |s: &Value| json!(s.as_f64().zip(total).filter(|(_, t)| *t > 0.0).map(|(s, t)| s / t * 100.0));
    let sources = table(
        p("mgSources"),
        &[(p("mgSource"), "text"), (p("mvSd"), "stat"), (p("mgShare"), "fixed2")],
        vec![
            vec![p("mgParts"), value["sigmaP"].clone(), share(&value["sigmaP"])],
            vec![p("mgMeasurement"), value["sigmaM"].clone(), share(&value["sigmaM"])],
            vec![p("mgReading"), value["sigmaTotal"].clone(), share(&value["sigmaTotal"])],
        ],
    );
    let interval = if value["biasLower"].is_null() { Value::Null } else { json!([value["biasLower"], value["biasUpper"]]) };
    let bias = table(
        p("mgBias"),
        &[
            (p("mvN"), "count"),
            (m("mgMeanOf", &[("name", first.clone())]), "stat"),
            (m("mgMeanOf", &[("name", second.clone())]), "stat"),
            (p("mgMeanDifference"), "stat"),
            (p("mgSdDifference"), "stat"),
            (p("mgT"), "fixed2"),
            (p("mvDf"), "df"),
            (p("mgP"), "p"),
            (m("mgCi", &[("level", num("percent", &value["level"]))]), "interval:stat"),
        ],
        vec![vec![
            value["n"].clone(),
            value["meanFirst"].clone(),
            value["meanSecond"].clone(),
            value["bias"].clone(),
            value["sdDifference"].clone(),
            value["t"].clone(),
            value["df"].clone(),
            value["p"].clone(),
            interval,
        ]],
    );
    let mut readings = Vec::new();
    readings.push(match value["ratio"].as_f64() {
        Some(r) => m(
            if value["passes"].as_bool() == Some(true) { "mgReadPasses" } else { "mgReadFails" },
            &[("ratio", num("fixed2", &json!(r))), ("guide", num("number", &value["guide"]))],
        ),
        None => p("mgReadExact"),
    });
    readings.push(m("mgReadSigmas", &[("m", num("stat", &value["sigmaM"])), ("p", num("stat", &value["sigmaP"]))]));
    if let Some(pv) = value["p"].as_f64() {
        readings.push(m(
            if pv < 1.0 - value["level"].as_f64().unwrap_or(0.95) { "mgReadBias" } else { "mgReadNoBias" },
            &[("bias", num("stat", &value["bias"])), ("p", crate::views::plain::p_shown(pv))],
        ));
    }
    // The plot: each part's readings, the line of agreement and the band about it.
    let root2 = std::f64::consts::SQRT_2;
    let corner = |u: f64, v: f64| ((u - v) / root2, (u + v) / root2);
    let (u0, u1, v0, v1) = (value["uLow"].as_f64()?, value["uHigh"].as_f64()?, value["vLow"].as_f64()?, value["vHigh"].as_f64()?);
    let box_points = [corner(u0, v0), corner(u1, v0), corner(u1, v1), corner(u0, v1), corner(u0, v0)];
    let marks: Vec<[f64; 2]> =
        meta["pairs"].as_array().into_iter().flatten().filter_map(|pair| Some([pair.get(0)?.as_f64()?, pair.get(1)?.as_f64()?])).collect();
    let mut lo = box_points.iter().flat_map(|(x, y)| [*x, *y]).fold(f64::INFINITY, f64::min);
    let mut hi = box_points.iter().flat_map(|(x, y)| [*x, *y]).fold(f64::NEG_INFINITY, f64::max);
    for [x, y] in &marks {
        lo = lo.min(x.min(*y));
        hi = hi.max(x.max(*y));
    }
    let curve = json!({
        "title": m("mgTitle", &[("first", first.clone()), ("second", second.clone())]),
        "xTitle": m("anomName", &[("name", first.clone())]),
        "yTitle": m("anomName", &[("name", second.clone())]),
        "series": [
            { "name": p("mgLine"), "xs": [lo, hi], "ys": [lo, hi], "color": 1 },
            {
                "name": p(if chosen { "mgBoxSd" } else { "mgBoxRange" }),
                "xs": box_points.iter().map(|(x, _)| *x).collect::<Vec<_>>(),
                "ys": box_points.iter().map(|(_, y)| *y).collect::<Vec<_>>(),
                "color": 2,
                "dashed": true,
            },
        ],
        "marks": marks,
        "fitY": true,
        "key": p("mgKey"),
    });
    let (plain, details) = crate::views::plain::agreement_tolerance::agreement_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.dominant-cause.measurement-agreement",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": [bands, sources, bias],
        "curves": [curve],
        "readings": readings,
        "glossary": glossary(&[("mgDeltaPTerm", "glossaryMgDeltaP"), ("mgDeltaMTerm", "glossaryMgDeltaM")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
