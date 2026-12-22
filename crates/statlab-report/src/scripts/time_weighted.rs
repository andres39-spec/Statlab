//! Stat › Control Charts › Time-weighted charts: the moving average, EWMA and CUSUM charts (P8a).
//! The Show-code Python that computes each step for step as the Rust engine does (statlab-engine's
//! `time_weighted.rs`), the same data for the engine, and the reader that turns the engine's output
//! into a "test" result: a summary, a table of the points and the chart (two for the CUSUM).

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::control_data::{SubgroupSpec, column_subgroups, row_subgroups};
use super::control_python::{C4, RANGE_CONSTANTS, WITHIN_SIGMA};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most subgroups a chart takes, as the engine's `MOST_SUBGROUPS`.
pub const MOST_SUBGROUPS: usize = 100_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct TimeWeightedSettings {
    /// "moving-average", "ewma" or "cusum".
    pub chart: String,
    pub columns: Vec<usize>,
    /// "column" (one column in subgroups) or "rows" (a subgroup per row across the columns).
    pub layout: String,
    pub subgroup: SubgroupSpec,
    pub target: Option<f64>,
    pub sigma: Option<f64>,
    pub sigma_method: String,
    pub span: usize,
    pub lambda: f64,
    pub width: f64,
    pub k: f64,
    pub h: f64,
}

const CODE: &str = r#"
nan = float("nan")

${RANGE_CONSTANTS}


${C4}


${WITHIN_SIGMA}


def mean_of(values):
    return math.fsum(values) / len(values)


groups = [np.array([v for v in g if v is not None], dtype=float) for g in subgroups]
sizes = [int(g.size) for g in groups]
present = [i for i, n in enumerate(sizes) if n > 0]
if len(present) < 2:
    raise ValueError("A time-weighted chart needs at least two subgroups with values.")
means = [mean_of(list(g)) if g.size else None for g in groups]
individuals = all(n <= 1 for n in sizes)
values = [float(v) for g in groups for v in g]
missing = sum(1 for g in subgroups for v in g if v is None)
target_given, sigma_given = target is not None, sigma is not None
mu = target if target is not None else mean_of(values)
if sigma is None:
    if individuals:
        # The average moving range of two values in a row, over d2(2).
        ranges = [abs(groups[i][0] - groups[i - 1][0]) for i in range(1, len(groups)) if sizes[i] and sizes[i - 1]]
        sigma = mean_of(ranges) / range_constants(2)[0]
    else:
        sigma = within_sigma(groups, sigma_method)
if not sigma > 0:
    raise ValueError("The data show no variation within subgroups to set the limits by.")

count = len(groups)
points, lower, upper = [None] * count, [None] * count, [None] * count
lower_points, outside, outside_lower = None, [], []
standardized, upward, downward, center = False, None, None, mu
${CHART}
if chart != "cusum":
    outside = [i for i in present if points[i] > upper[i] or points[i] < lower[i]]

result = {
    "chart": chart, "subgroups": count, "plotted": len(present), "observed": len(values), "missing": missing,
    "sizes": sizes, "means": means, "individuals": individuals, "target": mu, "targetGiven": target_given,
    "sigma": sigma, "sigmaGiven": sigma_given, "points": points, "lowerPoints": lower_points,
    "center": center, "lower": lower, "upper": upper, "outside": outside, "outsideLower": outside_lower,
    "standardized": standardized, "upward": upward, "downward": downward,
}
print(f"Target: {mu:.6g}    Standard deviation: {sigma:.6g}")
print(f"Points past the limits: {[i + 1 for i in outside + outside_lower] or 'none'}")
"#;

const MOVING_AVERAGE: &str = r#"# The moving average of the last `span` subgroup means, with limits that widen while fewer are in it.
for p, i in enumerate(present):
    window = present[max(0, p - span + 1):p + 1]
    w = len(window)
    points[i] = math.fsum(means[j] for j in window) / w
    spread = width * sigma * math.sqrt(math.fsum(1 / sizes[j] for j in window)) / w
    lower[i], upper[i] = mu - spread, mu + spread"#;

const EWMA: &str = r#"# z = λ·x̄ + (1 − λ)·z from z₀ = μ₀, with Var(z) = λ²σ²/n + (1 − λ)²·Var(z) from 0.
z, var = mu, 0.0
for i in present:
    z += lam * (means[i] - z)
    var = lam * lam * sigma * sigma / sizes[i] + (1 - lam) * (1 - lam) * var
    spread = width * math.sqrt(var)
    points[i], lower[i], upper[i] = z, mu - spread, mu + spread"#;

const CUSUM: &str = r#"# The tabular CUSUM of Z = (x̄ − μ₀)/(σ/√n): the upper sum of Z − k and the lower of −Z − k, each kept
# at 0 or above; drawn in the data's units when every subgroup has n values, in standard deviations if not.
standardized = any(sizes[i] != sizes[present[0]] for i in present)
unit = 1.0 if standardized else sigma / math.sqrt(sizes[present[0]])
lower_points = [None] * count
high = low = 0.0
high_run = low_run = 0
for p, i in enumerate(present):
    z = (means[i] - mu) / (sigma / math.sqrt(sizes[i]))
    high = max(0.0, high + z - k)
    low = max(0.0, low - z - k)
    high_run = high_run + 1 if high > 0 else 0
    low_run = low_run + 1 if low > 0 else 0
    points[i], lower_points[i], lower[i], upper[i] = high * unit, -low * unit, -h * unit, h * unit
    if high > h:
        outside.append(i)
        if upward is None:
            # The shift started after the sum was last 0; the new mean is μ₀ + K + S/N.
            upward = {"signal": i, "start": present[p + 1 - high_run],
                      "mean": None if standardized else mu + (k * unit + high * unit / high_run)}
    if low > h:
        outside_lower.append(i)
        if downward is None:
            downward = {"signal": i, "start": present[p + 1 - low_run],
                        "mean": None if standardized else mu - (k * unit + low * unit / low_run)}
center = 0.0"#;

/// The chart's name in the script's first line.
fn title(chart: &str) -> &'static str {
    match chart {
        "moving-average" => "Moving average chart",
        "ewma" => "EWMA chart",
        _ => "CUSUM chart",
    }
}

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of a time-weighted chart: its Python, its meta and the engine's input.
pub fn time_weighted_script(worksheet: &Worksheet, settings: &TimeWeightedSettings, regional: Regional) -> Result<Built, String> {
    let (name, values, data) = if settings.layout == "rows" {
        (
            settings.columns.iter().map(|&index| variable_name(worksheet, index)).collect::<Vec<_>>().join(", "),
            settings.columns.iter().flat_map(|&index| values_of(worksheet, index).iter().cloned()).collect::<Vec<CellValue>>(),
            row_subgroups(worksheet, &settings.columns),
        )
    } else {
        let index = *settings.columns.first().ok_or("Choose a column to chart.")?;
        (
            variable_name(worksheet, index),
            values_of(worksheet, index).to_vec(),
            column_subgroups(worksheet, index, settings.subgroup, regional),
        )
    };
    if data.subgroups.len() > MOST_SUBGROUPS {
        return Err(format!("A time-weighted chart takes at most {MOST_SUBGROUPS} subgroups; this one has {}.", data.subgroups.len()));
    }
    let groups: Vec<Vec<Option<f64>>> = data.subgroups.iter().map(|group| group.iter().map(finite).collect()).collect();
    let literal = groups
        .iter()
        .map(|group| format!("    [{}],", group.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n");
    let chart = settings.chart.as_str();
    let mut code = format!(
        "# {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy.\nimport math\n\nimport numpy as np\n",
        title(chart)
    );
    code.push_str(&format!(
        "\n# {}: each subgroup's values, None where one is missing.\nsubgroups = [\n{literal}\n]\nchart = {}\ntarget = {}  # μ₀; None for the mean of every value\nsigma = {}  # σ; None to estimate it\nsigma_method = {}\n",
        name.replace('\n', " "),
        super::json_text(chart),
        number_or_none(settings.target),
        number_or_none(settings.sigma),
        super::json_text(&settings.sigma_method),
    ));
    code.push_str(&match chart {
        "moving-average" => format!("span, width = {}, {}\n", settings.span, js::number_to_string(settings.width)),
        "ewma" => format!("lam, width = {}, {}\n", js::number_to_string(settings.lambda), js::number_to_string(settings.width)),
        _ => format!("k, h = {}, {}\n", js::number_to_string(settings.k), js::number_to_string(settings.h)),
    });
    let body = match chart {
        "moving-average" => MOVING_AVERAGE,
        "ewma" => EWMA,
        _ => CUSUM,
    };
    code.push_str(&super::fill(CODE, &[("RANGE_CONSTANTS", RANGE_CONSTANTS), ("C4", C4), ("WITHIN_SIGMA", WITHIN_SIGMA), ("CHART", body)]));
    let labels: Vec<String> = data.labels.clone().unwrap_or_else(|| (1..=groups.len()).map(|i| i.to_string()).collect());
    let input = json!({
        "chart": chart,
        "subgroups": groups,
        "target": settings.target,
        "sigma": settings.sigma,
        "sigmaMethod": settings.sigma_method,
        "span": settings.span,
        "lambda": settings.lambda,
        "width": settings.width,
        "k": settings.k,
        "h": settings.h,
    });
    let meta = json!({
        "chart": chart,
        "name": name,
        "labels": labels,
        "rows": data.rows,
        "sigmaMethod": settings.sigma_method,
        "span": settings.span,
        "lambda": settings.lambda,
        "width": settings.width,
        "k": settings.k,
        "h": settings.h,
        "decimals": data_decimals(values.iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// A time-weighted chart's result, from the engine's output and the builder's meta.
pub fn read_time_weighted(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let chart = meta["chart"].as_str()?;
    let labels: Vec<String> = meta["labels"].as_array()?.iter().map(|label| label.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let count = labels.len();
    let (points, lower, upper) = (value["points"].as_array()?, value["lower"].as_array()?, value["upper"].as_array()?);
    let (sizes, means) = (value["sizes"].as_array()?, value["means"].as_array()?);
    let lows = value["lowerPoints"].as_array();
    if count == 0
        || [points.len(), lower.len(), upper.len(), sizes.len(), means.len()].iter().any(|&len| len != count)
        || (chart == "cusum") != lows.is_some()
        || lows.is_some_and(|lows| lows.len() != count)
    {
        return None;
    }
    let (outside, outside_lower) = (indices(&value["outside"]), indices(&value["outsideLower"]));
    let id = format!("stat.control-charts.time-weighted.{chart}");
    let statistic = p(match chart {
        "moving-average" => "twMovingAverage",
        "ewma" => "twEwma",
        _ => "twUpperSum",
    });

    // The estimates, and the chart's settings.
    let mut summary = vec![
        vec![p(if value["targetGiven"] == json!(true) { "twTargetGiven" } else { "twTargetMean" }), value["target"].clone()],
        vec![
            p(if value["sigmaGiven"] == json!(true) {
                "twSigmaGiven"
            } else if value["individuals"] == json!(true) {
                "twSigmaMr"
            } else {
                match meta["sigmaMethod"].as_str() {
                    Some("rbar") => "twSigmaRbar",
                    Some("sbar") => "twSigmaSbar",
                    _ => "twSigmaPooled",
                }
            }),
            value["sigma"].clone(),
        ],
    ];
    for (key, shift) in [("twShiftMeanUp", &value["upward"]), ("twShiftMeanDown", &value["downward"])] {
        if shift["mean"].is_number() {
            summary.push(vec![p(key), shift["mean"].clone()]);
        }
    }
    let beyond = indices(&value["outside"]).len() + indices(&value["outsideLower"]).len();
    let mut settings = vec![vec![p("twSubgroups"), value["plotted"].clone()], vec![p("twBeyondCount"), json!(beyond)]];
    let own = match chart {
        "moving-average" => [("twSpan", "span"), ("twWidth", "width")],
        "ewma" => [("twLambda", "lambda"), ("twWidth", "width")],
        _ => [("twK", "k"), ("twH", "h")],
    };
    for (key, field) in own {
        settings.push(vec![p(key), meta[field].clone()]);
    }
    let mut tables = vec![
        table(p("twSummary"), &[(p("twItem"), "text"), (p("twValue"), "stat")], summary),
        table(p("twSettings"), &[(p("twItem"), "text"), (p("twValue"), "typed")], settings),
    ];

    // The points.
    let mark = |beyond: bool| if beyond { p("twBeyondYes") } else { json!("") };
    let mut rows = Vec::with_capacity(count);
    for i in 0..count {
        let mut row = vec![json!(labels[i]), sizes[i].clone(), means[i].clone(), points[i].clone()];
        if let Some(lows) = lows {
            row.extend([lows[i].clone(), upper[i].clone()]);
            row.push(mark(outside.contains(&i) || outside_lower.contains(&i)));
        } else {
            row.extend([lower[i].clone(), upper[i].clone(), mark(outside.contains(&i))]);
        }
        rows.push(row);
    }
    let mut columns = vec![(p("twSubgroup"), "text"), (p("testN"), "count"), (p("twMean"), "stat"), (statistic.clone(), "stat")];
    if chart == "cusum" {
        columns.extend([(p("twLowerSum"), "stat"), (p("twDecision"), "stat"), (p("twBeyond"), "text")]);
    } else {
        columns.extend([(p("twLcl"), "stat"), (p("twUcl"), "stat"), (p("twBeyond"), "text")]);
    }
    tables.push(table(p("twPoints"), &columns, rows));

    // The chart, or the CUSUM's two.
    let name = meta["name"].clone();
    let none = vec![Value::Null; count];
    let mut charts = Vec::new();
    if let Some(lows) = lows {
        let units = if value["standardized"] == json!(true) { "twSdUnits" } else { "twDataUnits" };
        charts.push(json!({
            "title": m("twUpperChart", &[("name", name.clone())]),
            "xTitle": p("twSubgroup"),
            "yTitle": p(units),
            "labels": labels,
            "points": points,
            "center": 0,
            "lower": none,
            "upper": upper,
            "key": p("twCusumKey"),
            "lines": [p("twDecisionShort"), p("twZero"), p("twDecisionShort")],
        }));
        charts.push(json!({
            "title": m("twLowerChart", &[("name", name.clone())]),
            "xTitle": p("twSubgroup"),
            "yTitle": p(units),
            "labels": labels,
            "points": lows,
            "center": 0,
            "lower": lower,
            "upper": none,
            "key": p("twCusumKey"),
            "lines": [p("twDecisionShort"), p("twZero"), p("twDecisionShort")],
        }));
    } else {
        charts.push(json!({
            "title": m(if chart == "ewma" { "twEwmaChart" } else { "twMaChart" }, &[("name", name.clone())]),
            "xTitle": p("twSubgroup"),
            "yTitle": statistic,
            "labels": labels,
            "points": points,
            "center": value["target"],
            "lower": lower,
            "upper": upper,
            "key": p("twKey"),
            "lines": [p("twUcl"), p("twTarget"), p("twLcl")],
        }));
    }

    let readings = crate::views::plain::time_weighted::readings(&meta, &value);
    let (plain, details) = crate::views::plain::time_weighted::time_weighted_story(&meta, &value);
    let terms = [
        (
            match chart {
                "moving-average" => "twMovingAverage",
                "ewma" => "twEwma",
                _ => "twCusumTerm",
            },
            match chart {
                "moving-average" => "glossaryTwMovingAverage",
                "ewma" => "glossaryTwEwma",
                _ => "glossaryTwCusum",
            },
        ),
        ("twTarget", "glossaryTwTarget"),
    ];
    let result = json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
