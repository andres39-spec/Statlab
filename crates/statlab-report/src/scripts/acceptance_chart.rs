//! Stat › Control Charts › Acceptance control chart (P8f). The Show-code Python that works the chart
//! out as the Rust engine does (statlab-engine's `acceptance_chart.rs`): σ given or estimated within
//! subgroups, the acceptable process levels from the specification and p₁, each subgroup's
//! acceptance control limits from α and its size, the rejectable levels and the subgroup size from
//! p₂ and β, and each mean's expected fraction beyond the specification. Also the engine's input,
//! and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::control_data::{SubgroupSpec, column_subgroups, row_subgroups};
use super::control_python::{C4, RANGE_CONSTANTS, WITHIN_SIGMA};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most subgroups the chart takes, as the engine's `MOST_SUBGROUPS`.
pub const MOST_SUBGROUPS: usize = 100_000;

/// The settings as the builder takes them; p₁ and p₂ as fractions.
#[derive(Clone, Debug, PartialEq)]
pub struct AcceptanceChartSettings {
    pub columns: Vec<usize>,
    pub layout: String,
    pub subgroup: SubgroupSpec,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub sigma: Option<f64>,
    pub sigma_method: String,
    pub p1: f64,
    pub alpha: f64,
    pub p2: Option<f64>,
    pub beta: f64,
}

const CODE: &str = r#"
from statistics import NormalDist

from scipy.special import ndtr

nan = float("nan")

${RANGE_CONSTANTS}


${C4}


${WITHIN_SIGMA}


def upper_z(q):
    """The z with a chance q above it."""
    return -NormalDist().inv_cdf(q)


if lsl is None and usl is None:
    raise ValueError("Give a lower or an upper specification limit, or both.")
if lsl is not None and usl is not None and not lsl < usl:
    raise ValueError("The lower specification limit must be below the upper one.")
groups = [[v for v in g if v is not None] for g in subgroups]
sizes = [len(g) for g in groups]
present = [i for i, n in enumerate(sizes) if n > 0]
if not present:
    raise ValueError("The chart needs at least one subgroup with values.")
# Each mean as the first value plus the mean of the departures from it.
origin = groups[present[0]][0]
shifts = [math.fsum(v - origin for v in g) / len(g) if g else None for g in groups]
means = [origin + s if s is not None else None for s in shifts]
individuals = all(n <= 1 for n in sizes)
sigma_given = sigma is not None
if sigma is None:
    if individuals:
        ranges = [abs(groups[i][0] - groups[i - 1][0]) for i in range(1, len(groups)) if sizes[i] and sizes[i - 1]]
        if not ranges:
            raise ValueError("The moving ranges need two values in a row; give the process standard deviation.")
        sigma = math.fsum(ranges) / len(ranges) / range_constants(2)[0]
    else:
        sigma = within_sigma([np.array(g, dtype=float) for g in groups], sigma_method)
if not sigma > 0:
    raise ValueError("The data show no variation within subgroups to set the limits by; give the process standard deviation.")

# The acceptable process levels, and each subgroup's acceptance control limits.
z1, za = upper_z(p1), upper_z(alpha)
uapl = usl - z1 * sigma if usl is not None else None
lapl = lsl + z1 * sigma if lsl is not None else None
if uapl is not None and lapl is not None and not lapl < uapl:
    raise ValueError("The acceptable process levels cross: the process is not capable enough for an acceptance control chart at this fraction.")
count = len(groups)
lower, upper, beyond, above, below = [None] * count, [None] * count, [None] * count, [], []
for i in present:
    margin = za * sigma / math.sqrt(sizes[i])
    if uapl is not None:
        upper[i] = uapl + margin
        if means[i] > upper[i]:
            above.append(i)
    if lapl is not None:
        lower[i] = lapl - margin
        if means[i] < lower[i]:
            below.append(i)
    # The share expected beyond the specification at this mean.
    beyond[i] = (float(ndtr(((lsl - origin) - shifts[i]) / sigma)) if lsl is not None else 0.0) + \
        (float(ndtr((shifts[i] - (usl - origin)) / sigma)) if usl is not None else 0.0)
outside = sorted(above + below)
if lsl is not None and usl is not None:
    center = lsl + (usl - lsl) / 2
else:
    center = math.fsum(means[i] for i in present) / len(present)

# The rejectable process levels, and the subgroup size that meets both risks.
rejectable = None
if p2 is not None:
    z2, zb = upper_z(p2), upper_z(beta)
    exact = ((za + zb) / (z1 - z2)) ** 2
    rejectable = {"urpl": usl - z2 * sigma if usl is not None else None, "lrpl": lsl + z2 * sigma if lsl is not None else None,
                  "zP2": z2, "zBeta": zb, "exact": exact, "n": max(math.ceil(exact * (1 - 4 * np.finfo(float).eps)), 1)}

observed = sum(sizes)
result = {
    "subgroups": count, "plotted": len(present), "observed": observed,
    "missing": sum(len(g) for g in subgroups) - observed, "sizes": sizes, "means": means,
    "individuals": individuals, "sigma": sigma, "sigmaGiven": sigma_given, "lsl": lsl, "usl": usl,
    "p1": p1, "alpha": alpha, "p2": p2, "beta": beta, "zP1": z1, "zAlpha": za, "uapl": uapl, "lapl": lapl,
    "center": center, "lower": lower, "upper": upper, "beyond": beyond, "outside": outside,
    "above": above, "below": below, "last": present[-1], "rejectable": rejectable,
    "cp": (usl - lsl) / (6 * sigma) if lsl is not None and usl is not None else None,
}
print(f"Standard deviation: {sigma:.6g}    APLs: {lapl}, {uapl}")
print(f"Means past the acceptance control limits: {[i + 1 for i in outside] or 'none'}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of an acceptance control chart: its Python, its meta and the engine's input.
pub fn acceptance_chart_script(worksheet: &Worksheet, settings: &AcceptanceChartSettings, regional: Regional) -> Result<Built, String> {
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
        return Err(format!(
            "An acceptance control chart takes at most {MOST_SUBGROUPS} subgroups; this one has {}.",
            data.subgroups.len()
        ));
    }
    let groups: Vec<Vec<Option<f64>>> = data.subgroups.iter().map(|group| group.iter().map(finite).collect()).collect();
    let literal = groups
        .iter()
        .map(|group| format!("    [{}],", group.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n");
    let mut code =
        "# Acceptance control chart, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\n"
            .to_owned();
    code.push_str(&format!(
        "\n# {}: each subgroup's values, None where one is missing.\nsubgroups = [\n{literal}\n]\nlsl, usl = {}, {}\nsigma = {}  # σ; None to estimate it\nsigma_method = {}\np1, alpha = {}, {}  # the acceptable fraction beyond a limit, and the risk of a false alarm there\np2, beta = {}, {}  # the rejectable fraction (None for none), and the risk of missing it\n",
        name.replace('\n', " "),
        number_or_none(settings.lsl),
        number_or_none(settings.usl),
        number_or_none(settings.sigma),
        super::json_text(&settings.sigma_method),
        js::number_to_string(settings.p1),
        js::number_to_string(settings.alpha),
        number_or_none(settings.p2),
        js::number_to_string(settings.beta),
    ));
    code.push_str(&super::fill(CODE, &[("RANGE_CONSTANTS", RANGE_CONSTANTS), ("C4", C4), ("WITHIN_SIGMA", WITHIN_SIGMA)]));
    let labels: Vec<String> = data.labels.clone().unwrap_or_else(|| (1..=groups.len()).map(|i| i.to_string()).collect());
    let input = json!({
        "subgroups": groups,
        "lsl": settings.lsl,
        "usl": settings.usl,
        "sigma": settings.sigma,
        "sigmaMethod": settings.sigma_method,
        "p1": settings.p1,
        "alpha": settings.alpha,
        "p2": settings.p2,
        "beta": settings.beta,
    });
    let meta = json!({
        "name": name,
        "labels": labels,
        "rows": data.rows,
        "sigmaMethod": settings.sigma_method,
        "decimals": data_decimals(values.iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// An acceptance control chart's result, from the engine's output and the builder's meta.
pub fn read_acceptance_chart(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let labels: Vec<String> = meta["labels"].as_array()?.iter().map(|label| label.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let count = labels.len();
    let (lower, upper, sizes, means, beyond) = (
        value["lower"].as_array()?,
        value["upper"].as_array()?,
        value["sizes"].as_array()?,
        value["means"].as_array()?,
        value["beyond"].as_array()?,
    );
    if count == 0 || [lower.len(), upper.len(), sizes.len(), means.len(), beyond.len()].iter().any(|&len| len != count) {
        return None;
    }
    let outside = indices(&value["outside"]);

    // The estimates, the levels and the subgroup size.
    let mut summary = vec![vec![
        p(if value["sigmaGiven"] == json!(true) {
            "acSigmaGiven"
        } else if value["individuals"] == json!(true) {
            "acSigmaMr"
        } else {
            match meta["sigmaMethod"].as_str() {
                Some("rbar") => "acSigmaRbar",
                Some("sbar") => "acSigmaSbar",
                _ => "acSigmaPooled",
            }
        }),
        value["sigma"].clone(),
    ]];
    for (key, field) in [("acLsl", "lsl"), ("acUsl", "usl"), ("acLapl", "lapl"), ("acUapl", "uapl")] {
        if value[field].is_number() {
            summary.push(vec![p(key), value[field].clone()]);
        }
    }
    if let Some(rejectable) = value["rejectable"].as_object() {
        for (key, field) in [("acLrpl", "lrpl"), ("acUrpl", "urpl")] {
            if rejectable[field].is_number() {
                summary.push(vec![p(key), rejectable[field].clone()]);
            }
        }
    }
    summary.push(vec![
        p(if value["lsl"].is_number() && value["usl"].is_number() { "acMiddle" } else { "acCenterMean" }),
        value["center"].clone(),
    ]);
    if value["cp"].is_number() {
        summary.push(vec![p("acCp"), value["cp"].clone()]);
    }
    let mut settings = vec![
        vec![p("acP1"), json!(value["p1"].as_f64().unwrap_or(f64::NAN) * 100.0)],
        vec![p("acAlpha"), value["alpha"].clone()],
        vec![p("acZP1"), value["zP1"].clone()],
        vec![p("acZAlpha"), value["zAlpha"].clone()],
    ];
    if let Some(rejectable) = value["rejectable"].as_object() {
        settings.extend([
            vec![p("acP2"), json!(value["p2"].as_f64().unwrap_or(f64::NAN) * 100.0)],
            vec![p("acBeta"), value["beta"].clone()],
            vec![p("acZP2"), rejectable["zP2"].clone()],
            vec![p("acZBeta"), rejectable["zBeta"].clone()],
            vec![p("acNExact"), rejectable["exact"].clone()],
            vec![p("acN"), rejectable["n"].clone()],
        ]);
    }
    settings.push(vec![p("acSubgroups"), value["plotted"].clone()]);
    settings.push(vec![p("acBeyondCount"), json!(outside.len())]);
    let mut tables = vec![
        table(p("acSummary"), &[(p("acItem"), "text"), (p("acValue"), "sig6")], summary),
        table(p("acSettings"), &[(p("acItem"), "text"), (p("acValue"), "sig6")], settings),
    ];

    // The points.
    let mark = |i: usize| if outside.contains(&i) { p("acBeyondYes") } else { json!("") };
    let rows: Vec<Vec<Value>> = (0..count)
        .map(|i| {
            vec![
                json!(labels[i]),
                sizes[i].clone(),
                means[i].clone(),
                lower[i].clone(),
                upper[i].clone(),
                beyond[i].as_f64().map_or(Value::Null, |b| json!(b * 1e6)),
                mark(i),
            ]
        })
        .collect();
    tables.push(table(
        p("acPoints"),
        &[
            (p("acSubgroup"), "text"),
            (p("testN"), "count"),
            (p("acMean"), "stat"),
            (p("acLacl"), "stat"),
            (p("acUacl"), "stat"),
            (p("acPpm"), "sig4"),
            (p("acBeyond"), "text"),
        ],
        rows,
    ));

    // The chart: the means against the acceptance control limits, about the middle of the specification.
    let name = meta["name"].clone();
    let charts = vec![json!({
        "title": m("acChart", &[("name", name)]),
        "xTitle": p("acSubgroup"),
        "yTitle": p("acMean"),
        "labels": labels,
        "points": means,
        "center": value["center"],
        "lower": lower,
        "upper": upper,
        "key": p("acKey"),
        "lines": [p("acUacl"), p(if value["lsl"].is_number() && value["usl"].is_number() { "acMiddle" } else { "acCenterMean" }), p("acLacl")],
    })];

    let readings = crate::views::plain::vda5_acceptance::acceptance_readings(&meta, &value);
    let (plain, details) = crate::views::plain::vda5_acceptance::acceptance_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.control-charts.acceptance",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&[("acApl", "glossaryAcApl"), ("acAcl", "glossaryAcAcl"), ("acRpl", "glossaryAcRpl")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
