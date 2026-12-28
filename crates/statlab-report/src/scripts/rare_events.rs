//! Stat › Control Charts › Rare event charts: the G chart and the T chart (P8c). The Show-code Python
//! that computes each step for step as the Rust engine does (statlab-engine's `rare_events.rs`), the
//! same data for the engine, and the reader that turns the engine's output into a "test" result: a
//! summary, a table of the points and the chart.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most points a chart takes, as the engine's `MOST_POINTS`.
pub const MOST_POINTS: usize = 100_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct RareEventSettings {
    /// "g" or "t".
    pub chart: String,
    pub column: usize,
    /// How many of the first points set the parameters; None for every point.
    pub baseline: Option<usize>,
    /// The T chart's distribution: "weibull" or "exponential".
    pub distribution: String,
    /// The G chart's given chance of an event, the T chart's given scale and shape.
    pub p: Option<f64>,
    pub scale: Option<f64>,
    pub shape: Option<f64>,
    /// The limits' width K: each tail is the normal's beyond K.
    pub k: f64,
    /// Test 1 (a point past a limit) and test 2 (`run` points in a row on one side).
    pub tests: Vec<u32>,
    pub run: u32,
}

const SCRIPT: &str = r#"
present = [i for i, v in enumerate(values) if v is not None]
if any(not math.isfinite(values[i]) for i in present):
    raise ValueError("A value is too large to chart.")
if any(values[i] < 0 for i in present):
    raise ValueError("The gaps or times between events are 0 or more.")
m = baseline if baseline is not None else len(values)
if not (2 <= m <= len(values)):
    raise ValueError("The baseline is at least 2 points and at most every point.")
base = [values[i] for i in present if i < m]
if len(base) < 2:
    raise ValueError("The parameters need at least two values in the baseline.")
mean = math.fsum(base) / len(base)
tail = float(special.ndtr(-k))  # each tail of the limits, as a normal chart's beyond K

# Each limit is a quantile q of the distribution, taken from ln(1 − P) so the upper one keeps its digits.
if chart == "g":
    if p_given is not None:
        p, given = p_given, True
        ln_q = math.log1p(-p)
    else:
        if not mean > 0:
            raise ValueError("Every gap in the baseline is 0: there is no rate to chart.")
        p, given = 1 / (mean + 1), False
        ln_q = -math.log1p(1 / mean)  # ln(1 − p) = −ln(1 + 1/mean)
    quantile = lambda l: l / ln_q - 1  # ln(1 − P)/ln(1 − p) − 1, the geometric's continuous quantile
    scale = shape = None
    dist = "geometric"
elif distribution == "exponential":
    if scale_given is not None:
        theta, given = scale_given, True
    else:
        if not mean > 0:
            raise ValueError("Every time in the baseline is 0: there is no rate to chart.")
        theta, given = mean, False
    quantile = lambda l: -theta * l
    p, scale, shape, dist = None, theta, None, "exponential"
else:
    if shape_given is not None:
        beta, eta, given = shape_given, scale_given, True
    else:
        x = np.sort(np.array(base, dtype=float))
        if x[0] <= 0:
            raise ValueError("A Weibull fit takes times above 0.")
        if x[0] == x[-1]:
            raise ValueError("The times do not vary, so no Weibull shape fits them.")
        # The maximum likelihood shape solves Σ yᵏ ln y / Σ yᵏ − 1/k − mean(ln y) = 0, y = x / max(x).
        y = x / x[-1]
        ln = np.log(y)
        ln_mean = np.mean(ln)
        score = lambda b: np.sum(y ** b * ln) / np.sum(y ** b) - 1 / b - ln_mean
        lo, hi = 0.01, 1.0
        while score(hi) < 0:
            lo, hi = hi, hi * 2
        while score(lo) > 0:
            lo /= 2
        beta = optimize.brentq(score, lo, hi, xtol=1e-14, rtol=1e-15, maxiter=100)
        eta = x[-1] * np.mean(y ** beta) ** (1 / beta)
        given = False
    quantile = lambda l: eta * (-l) ** (1 / beta)
    p, scale, shape, dist = None, float(eta), float(beta), "weibull"
lower = max(quantile(math.log1p(-tail)), 0.0)
center = quantile(math.log(0.5))
upper = quantile(math.log(tail))

# Test 1: a point past a limit. Test 2: `run` points in a row on one side of the center line.
hits = []
for test, run in tests:
    points = []
    for n, i in enumerate(present):
        if test == 1:
            hit = values[i] > upper or values[i] < lower
        else:
            last = present[n + 1 - run:n + 1] if n + 1 >= run else []
            hit = len(last) == run and (all(values[j] > center for j in last) or all(values[j] < center for j in last))
        if hit:
            points.append(i)
    hits.append({"test": test, "points": points})

result = {"chart": chart, "distribution": dist, "points": len(values), "observed": len(present),
          "missing": len(values) - len(present), "baseline": len(base), "tail": tail, "mean": mean, "p": p,
          "scale": scale, "shape": shape, "given": given, "lower": lower, "center": center, "upper": upper,
          "values": values, "tests": hits}
print(f"Center line: {center:.6g}    LCL: {lower:.6g}    UCL: {upper:.6g}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of a G or T chart: its Python, its meta and the engine's input.
pub fn rare_event_script(worksheet: &Worksheet, settings: &RareEventSettings) -> Result<Built, String> {
    let chart = settings.chart.as_str();
    let values: Vec<Option<f64>> = values_of(worksheet, settings.column).iter().map(finite).collect();
    if values.len() > MOST_POINTS {
        return Err(format!("A chart takes at most {MOST_POINTS} points; this one has {}.", values.len()));
    }
    let name = variable_name(worksheet, settings.column);
    let mut tests: Vec<(u32, u32)> = Vec::new();
    for t in [1, 2] {
        if settings.tests.contains(&t) {
            tests.push((t, if t == 1 { 1 } else { settings.run }));
        }
    }
    let list = format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "));
    let title = if chart == "g" { "G chart" } else { "T chart" };
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import optimize, special\n\n# {}: the {} between events, in order, None where one is missing.\nvalues = {list}\nchart = {}\nbaseline = {}  # how many of the first points set the parameters; None for every point\n",
        name.replace('\n', " "),
        if chart == "g" { "opportunities" } else { "times" },
        super::json_text(chart),
        settings.baseline.map_or_else(|| "None".to_owned(), |b| b.to_string()),
    );
    code.push_str(&format!(
        "distribution = {}  # the T chart's: \"weibull\" or \"exponential\"\np_given = {}  # the G chart's chance of an event, or None\nscale_given = {}  # the T chart's mean or Weibull scale, or None\nshape_given = {}  # the T chart's Weibull shape, or None\nk = {}  # the limits' width in standard deviations of a normal chart\ntests = [{}]  # (test, K)\n",
        super::json_text(&settings.distribution),
        number_or_none(settings.p),
        number_or_none(settings.scale),
        number_or_none(settings.shape),
        js::number_to_string(settings.k),
        tests.iter().map(|(t, k)| format!("({t}, {k})")).collect::<Vec<_>>().join(", "),
    ));
    code.push_str(SCRIPT);
    let input = json!({
        "chart": chart, "values": values, "baseline": settings.baseline, "distribution": settings.distribution,
        "p": settings.p, "scale": settings.scale, "shape": settings.shape, "k": settings.k, "tests": tests,
    });
    let cells = values_of(worksheet, settings.column);
    let meta = json!({
        "chart": chart,
        "name": name,
        "labels": (1..=values.len()).map(|i| i.to_string()).collect::<Vec<_>>(),
        "rows": (1..=values.len()).map(|i| [i, i]).collect::<Vec<_>>(),
        "run": settings.run,
        "decimals": data_decimals(cells.iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// A G or T chart's result, from the engine's output and the builder's meta.
pub fn read_rare_event(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let chart = meta["chart"].as_str()?;
    let labels: Vec<String> = meta["labels"].as_array()?.iter().map(|label| label.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let count = labels.len();
    let values = value["values"].as_array()?;
    if count == 0 || values.len() != count {
        return None;
    }
    let g = chart == "g";
    let id = format!("stat.control-charts.rare-events.{chart}");
    let name = meta["name"].clone();
    let (lower, center, upper) = (value["lower"].as_f64()?, value["center"].as_f64()?, value["upper"].as_f64()?);

    let mut summary: Vec<Vec<Value>> = vec![vec![p(if g { "reMeanGap" } else { "reMeanTime" }), value["mean"].clone()]];
    match value["distribution"].as_str()? {
        "geometric" => {
            summary.push(vec![p(if value["given"] == json!(true) { "reChanceGiven" } else { "reChance" }), value["p"].clone()]);
            summary.push(vec![p("rePerThousand"), json!(value["p"].as_f64()? * 1000.0)]);
        }
        "exponential" => {
            summary.push(vec![p(if value["given"] == json!(true) { "reThetaGiven" } else { "reTheta" }), value["scale"].clone()]);
            summary.push(vec![p("rePerThousandTime"), json!(1000.0 / value["scale"].as_f64()?)]);
        }
        _ => {
            let given = value["given"] == json!(true);
            summary.push(vec![p(if given { "reShapeGiven" } else { "reShape" }), value["shape"].clone()]);
            summary.push(vec![p(if given { "reScaleGiven" } else { "reScale" }), value["scale"].clone()]);
            if let Some(mean) = value["mean"].as_f64().filter(|mean| *mean > 0.0) {
                summary.push(vec![p("rePerThousandTime"), json!(1000.0 / mean)]);
            }
        }
    }
    summary.push(vec![p("reLcl"), json!(lower)]);
    summary.push(vec![p("reCenter"), json!(center)]);
    summary.push(vec![p("reUcl"), json!(upper)]);
    let settings = vec![
        vec![
            p("reDistribution"),
            p(match value["distribution"].as_str()? {
                "geometric" => "reDistGeometric",
                "exponential" => "reDistExponential",
                _ => "reDistWeibull",
            }),
        ],
        vec![p("rePlotted"), json!(js::number_to_string(value["observed"].as_f64()?))],
        vec![p("reBaseline"), json!(js::number_to_string(value["baseline"].as_f64()?))],
        vec![p("reTail"), json!(js::number_to_string(value["tail"].as_f64()?))],
    ];
    let mut tables = vec![
        table(p("reSummary"), &[(p("reItem"), "text"), (p("reValue"), "sig6")], summary),
        table(p("reSettings"), &[(p("reItem"), "text"), (p("reValue"), "text")], settings),
    ];
    let mut failing: Vec<(usize, Vec<u64>)> = Vec::new();
    for test in value["tests"].as_array().into_iter().flatten() {
        let number = test["test"].as_u64().unwrap_or(0);
        for i in indices(&test["points"]) {
            match failing.iter_mut().find(|(point, _)| *point == i) {
                Some((_, tests)) => tests.push(number),
                None => failing.push((i, vec![number])),
            }
        }
    }
    let rows: Vec<Vec<Value>> = (0..count)
        .map(|i| {
            let tests = failing
                .iter()
                .find(|(point, _)| *point == i)
                .map_or(String::new(), |(_, t)| t.iter().map(u64::to_string).collect::<Vec<_>>().join(", "));
            vec![json!(labels[i]), values[i].clone(), json!(tests)]
        })
        .collect();
    tables.push(table(
        p("rePoints"),
        &[(p("reEvent"), "text"), (p(if g { "reGap" } else { "reTime" }), "data"), (p("reTests"), "text")],
        rows,
    ));
    let charts = vec![json!({
        "title": m(if g { "reGChart" } else { "reTChart" }, &[("name", name.clone())]),
        "xTitle": p("reEvent"),
        "yTitle": p(if g { "reGap" } else { "reTime" }),
        "labels": labels,
        "points": values,
        "center": center,
        "lower": vec![lower; count],
        "upper": vec![upper; count],
        "key": p("reKey"),
        "lines": [p("reUclLine"), p("reMedianLine"), p("reLclLine")],
    })];
    let readings = crate::views::plain::rare_events::readings(&meta, &value);
    let (plain, details) = crate::views::plain::rare_events::rare_event_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&[if g { ("reGap", "glossaryReGap") } else { ("reTime", "glossaryReTime") }]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
