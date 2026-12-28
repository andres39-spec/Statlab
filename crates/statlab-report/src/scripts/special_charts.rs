//! Stat › Control Charts: Laney's P′ and U′ charts, the Z-MR chart, the I-MR-R/S chart and the
//! zone chart (P8b). The Show-code Python that computes each step for step as the Rust engine does
//! (statlab-engine's `special_charts.rs`), the same data for the engine, and the reader that turns
//! the engine's output into a "test" result: a summary, a table of the points and the charts.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::control_charts::test_k;
use super::control_data::{SubgroupSpec, attribute_sizes, column_subgroups, row_subgroups};
use super::control_python::{C4, PANEL, RANGE_CONSTANTS, SPECIAL_CAUSES, STAGE_BOUNDS, WITHIN_SIGMA};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most rows or subgroups a chart takes, as the engine's `MOST_POINTS`.
pub const MOST_POINTS: usize = 100_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct SpecialChartSettings {
    /// "laney-p", "laney-u", "z-mr", "i-mr-r-s" or "zone".
    pub chart: String,
    pub columns: Vec<usize>,
    /// "column" or "rows" (I-MR-R/S and zone).
    pub layout: String,
    /// The subgroups (I-MR-R/S and zone), or the subgroup sizes (Laney).
    pub subgroup: SubgroupSpec,
    /// Z-MR: the part column, and the columns of known means and standard deviations.
    pub part: Option<usize>,
    pub means: Option<usize>,
    pub sigmas: Option<usize>,
    pub sigma_by: String,
    pub sigma_method: String,
    pub within: String,
    /// Laney: p̄ or ū and σ_z, if known; zone: μ and σ, if known.
    pub mean: Option<f64>,
    pub sigma: Option<f64>,
    pub weights: Vec<f64>,
    pub reset: bool,
    pub tests: Vec<u32>,
}

const COMMON: &str = r#"
nan = float("nan")

${RANGE_CONSTANTS}


${C4}


${WITHIN_SIGMA}


${STAGE_BOUNDS}


${PANEL}


${SPECIAL_CAUSES}


def mean_of(values):
    return math.fsum(values) / len(values)


def opt(x):
    return float(x) if x is not None and math.isfinite(x) else None


def panel_out(name, values, center, sd, chosen, lower=None, upper=None):
    """A panel's points, center line and limits (none where there is no point), and the points
    failing each chosen test."""
    p = panel(values, center, sd, lower, upper)
    failed = special_causes(p, [0], dict(chosen))
    present = [math.isfinite(v) for v in p["values"]]
    keep = lambda a: [opt(x) if ok else None for x, ok in zip(a, present)]
    return {"name": name, "values": [opt(v) for v in p["values"]], "center": keep(p["center"]),
            "lower": keep(p["lcl"]), "upper": keep(p["ucl"]),
            "tests": [{"test": t, "points": points} for t, points in failed.items()]}


d2, d3 = range_constants(2)
result = {key: None for key in [
    "panels", "rate", "sigmaZ", "averageMovingRange", "zScores", "groups", "runs", "mean", "sigmaMeans",
    "sigmaWithin", "sigmaBetween", "sigmaTotal", "sigma", "sizes", "zones", "sides", "scores", "signals", "weights"]}
result.update(chart=chart, rateGiven=False, sigmaZGiven=False, meanGiven=False, sigmaGiven=False)
"#;

const LANEY: &str = r#"
# Laney's chart: each share's z-score against the binomial (Poisson) spread, σ_z from the z-scores'
# average moving range over d2(2), and limits widened by σ_z.
count = len(counts)
usable = [counts[i] is not None and sizes[i] is not None for i in range(count)]
present = [i for i in range(count) if usable[i]]
if any(counts[i] < 0 or sizes[i] <= 0 for i in present):
    raise ValueError("Counts must be 0 or more and subgroup sizes above 0.")
if proportion and any(counts[i] > sizes[i] for i in present):
    raise ValueError("A count of defectives is larger than its subgroup.")
if len(present) < 2:
    raise ValueError("A Laney chart needs at least two subgroups with a count and a size.")
if mean is not None:
    rate, result["rateGiven"] = mean, True
else:
    rate = math.fsum(counts[i] for i in present) / math.fsum(sizes[i] for i in present)
if not (0 < rate < (1 if proportion else math.inf)):
    raise ValueError("There is no variation to chart.")
values, binomial, z = [nan] * count, [nan] * count, [nan] * count
for i in present:
    values[i] = counts[i] / sizes[i]
    binomial[i] = math.sqrt(rate * (1 - rate) / sizes[i]) if proportion else math.sqrt(rate / sizes[i])
    z[i] = (values[i] - rate) / binomial[i]
ranges = [abs(z[i] - z[i - 1]) for i in range(1, count) if usable[i] and usable[i - 1]]
average = mean_of(ranges) if ranges else None
if sigma is not None:
    sigma_z, result["sigmaZGiven"] = sigma, True
else:
    sigma_z = average / d2
if not (0 < sigma_z < math.inf):
    raise ValueError("The z-scores do not vary from one subgroup to the next: give sigma_z.")
sd = [b * sigma_z for b in binomial]
result.update(points=count, plotted=len(present), observed=len(present), missing=count - len(present),
              rate=rate, sigmaZ=sigma_z, averageMovingRange=average, zScores=[opt(v) for v in z])
result["panels"] = [panel_out("p" if proportion else "u", values, [rate] * count, sd, [t for t in tests if t[0] <= 4],
                              lower=0.0, upper=[1.0] * count if proportion else None)]
print(f"Center line: {rate:.6g}    sigma_z: {sigma_z:.6g}")
"#;

const Z_MR: &str = r#"
# Z-MR: each value standardized by its part's mean and standard deviation. A run is a stretch of
# consecutive rows of one part; σ is the average moving range within runs over d2(2).
count = len(values)
relative = sigma_by == "relative"
if relative and (known_means is not None or known_sigmas is not None):
    raise ValueError("Relative to size takes no known means or standard deviations.")
y = [float(values[i]) if values[i] is not None and parts[i] is not None else nan for i in range(count)]
if relative and any(v <= 0 for v in y if math.isfinite(v)):
    raise ValueError("Relative to size takes the logarithm of each value, so every value must be above 0.")
log_origin = {}
if relative:
    # ln(x/x₀) = ln(1 + (x − x₀)/x₀), x₀ the part's first value, so small differences keep their digits.
    for i in range(count):
        if parts[i] is not None and math.isfinite(y[i]):
            origin = log_origin.setdefault(parts[i], y[i])
            y[i] = math.log1p((y[i] - origin) / origin)
present = [i for i in range(count) if math.isfinite(y[i])]
if len(present) < 2:
    raise ValueError("A Z-MR chart needs at least two values with a part.")
runs, previous = [], None
for i, part in enumerate(parts):
    if part is None:
        previous = None
        continue
    if runs and runs[-1][0] == part and previous == i - 1:
        runs[-1][1].append(i)
    else:
        runs.append((part, [i]))
    previous = i
part_rows = {}
for part, rows in runs:
    part_rows.setdefault(part, []).extend(rows)
run_ranges = [[abs(y[b] - y[a]) for a, b in zip(rows, rows[1:]) if math.isfinite(y[a]) and math.isfinite(y[b])] for _, rows in runs]
pooled = [r for ranges in run_ranges for r in ranges]
constant = mean_of(pooled) / d2 if pooled else None


def known(rows, column):
    """The one known value a part's rows give, if any; two different ones are refused."""
    found = {column[i] for i in rows if column is not None and column[i] is not None}
    if len(found) > 1:
        raise ValueError("A part has two different known values.")
    return found.pop() if found else None


def mean_parts(part, rows):
    """The mean as the part's first value plus the mean of the departures from it."""
    m = known(rows, known_means)
    if m is not None:
        return (m, 0.0), True
    with_values = [y[i] for i in rows if math.isfinite(y[i])]
    return (with_values[0], mean_of([v - with_values[0] for v in with_values])), False


z = [nan] * count
groups = []


def standardize(rows, m, s):
    if s is None or not (0 < s < math.inf):
        raise ValueError("A part shows no variation from one value to the next: give its standard deviation.")
    for i in rows:
        if math.isfinite(y[i]):
            z[i] = ((y[i] - m[0]) - m[1]) / s
            if not math.isfinite(z[i]):
                raise ValueError("A value is too far from its part's mean to chart.")


def group(part, rows, m, mean_given, s, sigma_given):
    shift = math.log(log_origin[part]) if part in log_origin else 0.0
    groups.append({"part": part, "first": rows[0], "last": rows[-1], "n": sum(1 for i in rows if math.isfinite(y[i])),
                   "mean": m[0] + m[1] + shift, "sigma": s, "meanGiven": mean_given, "sigmaGiven": sigma_given})


if sigma_by == "runs":
    for (part, rows), ranges in zip(runs, run_ranges):
        if not any(math.isfinite(y[i]) for i in rows):
            continue
        m, mean_given = mean_parts(part, part_rows[part])
        s = known(part_rows[part], known_sigmas)
        sigma_given = s is not None
        if s is None:
            s = mean_of(ranges) / d2
        standardize(rows, m, s)
        group(part, rows, m, mean_given, s, sigma_given)
else:
    for part, rows in part_rows.items():
        if not any(math.isfinite(y[i]) for i in rows):
            continue
        m, mean_given = mean_parts(part, rows)
        s = known(rows, known_sigmas)
        sigma_given = s is not None
        if s is None and sigma_by == "parts":
            s = mean_of([r for (name, _), ranges in zip(runs, run_ranges) if name == part for r in ranges]) / d2
        elif s is None:
            s = constant
        standardize(rows, m, s)
        group(part, rows, m, mean_given, s, sigma_given)
mr = [abs(z[i] - z[i - 1]) if math.isfinite(z[i]) and math.isfinite(z[i - 1]) else nan for i in range(1, count)]
mr = [nan] + mr
result.update(points=count, plotted=len(present), observed=len(present), missing=count - len(present), groups=groups, runs=len(runs))
result["panels"] = [panel_out("z", z, [0.0] * count, [1.0] * count, tests),
                    panel_out("mr", mr, [d2] * count, [d3] * count, [t for t in tests if t[0] <= 1], lower=0.0)]
print(f"Parts: {len(part_rows)}    Runs: {len(runs)}")
"#;

const BETWEEN_WITHIN: &str = r#"
# I-MR-R/S: an I chart and an MR chart of the subgroup means, σ̂ of the means from their average moving
# range, and an R or S chart within subgroups. Each mean is the first value plus the mean of the
# departures from it, so means far from 0 keep their digits.
groups = [np.array([v for v in g if v is not None], dtype=float) for g in subgroups]
count = len(groups)
observed = sum(g.size for g in groups)
present = [i for i in range(count) if groups[i].size]
if len(present) < 2 or not any(g.size >= 2 for g in groups):
    raise ValueError("An I-MR-R/S chart needs at least two subgroups, some of two or more values.")
origin = float(groups[present[0]][0])
offsets = [mean_of([v - origin for v in g]) if g.size else nan for g in groups]
means = [origin + d for d in offsets]
grand = origin + mean_of([offsets[i] for i in present])
mr = [nan] + [abs(offsets[i] - offsets[i - 1]) if math.isfinite(offsets[i]) and math.isfinite(offsets[i - 1]) else nan
              for i in range(1, count)]
average = mean_of([r for r in mr if math.isfinite(r)])
sigma_means = average / d2
sigma_within = within_sigma(groups, sigma_method)
if not math.isfinite(sigma_within):
    raise ValueError("The data show no variation within subgroups.")
inverse = mean_of([1 / groups[i].size for i in present])
between = math.sqrt(max(0.0, sigma_means * sigma_means - sigma_within * sigma_within * inverse))
total = math.sqrt(between * between + sigma_within * sigma_within)
w, center, spread = [nan] * count, [nan] * count, [nan] * count
for i, g in enumerate(groups):
    n = g.size
    if n < 2:
        continue
    if within == "r":
        d2n, d3n = range_constants(n)
        w[i], center[i], spread[i] = float(np.ptp(g)), d2n * sigma_within, d3n * sigma_within
    else:
        c = c4(n)
        w[i], center[i], spread[i] = float(g.std(ddof=1)), c * sigma_within, sigma_within * math.sqrt(max(0.0, 1 - c * c))
result.update(points=count, plotted=len(present), observed=observed, missing=sum(len(g) for g in subgroups) - observed,
              mean=grand, sigmaMeans=sigma_means, averageMovingRange=average, sigmaWithin=sigma_within,
              sigmaBetween=between, sigmaTotal=total, sizes=[int(g.size) for g in groups])
result["panels"] = [panel_out("i", means, [grand] * count, [sigma_means] * count, tests),
                    panel_out("mr", mr, [d2 * sigma_means] * count, [d3 * sigma_means] * count, [t for t in tests if t[0] <= 1], lower=0.0),
                    panel_out(within, w, center, spread, [t for t in tests if t[0] <= 4], lower=0.0)]
print(f"Standard deviations: means {sigma_means:.6g}, within {sigma_within:.6g}, between {between:.6g}, total {total:.6g}")
"#;

const ZONE: &str = r#"
# Zone chart: each mean's zone by its distance from μ in standard errors σ/√n, scored with the zone's
# weight; the scores add up while the points stay on one side, restart when one crosses, and signal
# at the fourth weight or more.
groups = [np.array([v for v in g if v is not None], dtype=float) for g in subgroups]
count = len(groups)
sizes = [int(g.size) for g in groups]
observed = sum(sizes)
present = [i for i in range(count) if sizes[i]]
if len(present) < 2:
    raise ValueError("A zone chart needs at least two subgroups with values.")
if len(weights) != 4 or any(w < 0 for w in weights) or any(b < a for a, b in zip(weights, weights[1:])) or weights[3] <= 0:
    raise ValueError("The four weights are 0 or more, each at least the one before, and the last above 0.")
individuals = all(n <= 1 for n in sizes)
origin = float(groups[present[0]][0])
departures = [v - origin for g in groups for v in g]
if mean is not None:
    mu, mu_offset, result["meanGiven"] = mean, mean - origin, True
else:
    mu, mu_offset = origin + mean_of(departures), mean_of(departures)
if sigma is not None:
    result["sigmaGiven"] = True
elif individuals:
    sigma = mean_of([abs(groups[i][0] - groups[i - 1][0]) for i in range(1, count) if sizes[i] == 1 and sizes[i - 1] == 1]) / d2
else:
    sigma = within_sigma(groups, sigma_method)
if not (0 < sigma < math.inf):
    raise ValueError("The data show no variation to set the zones by; give the process standard deviation.")
offsets = [mean_of([v - origin for v in g]) if g.size else nan for g in groups]
means = [origin + d for d in offsets]
zones, sides, scores, signals = [None] * count, [None] * count, [None] * count, []
score, side, fresh = 0.0, 0, True
for i in present:
    z = (offsets[i] - mu_offset) / (sigma / math.sqrt(sizes[i]))
    zone = 1 if abs(z) <= 1 else 2 if abs(z) <= 2 else 3 if abs(z) <= 3 else 4
    here = (z > 0) - (z < 0)
    if fresh or (here != 0 and side != 0 and here != side):
        score = weights[zone - 1]
    else:
        score += weights[zone - 1]
    fresh = False
    if here != 0:
        side = here
    zones[i], sides[i], scores[i] = zone, here, score
    if score >= weights[3]:
        signals.append(i)
        if reset:
            fresh, side = True, 0
sd = [sigma / math.sqrt(n) if n else nan for n in sizes]
result.update(points=count, plotted=len(present), observed=observed, missing=sum(len(g) for g in subgroups) - observed,
              mean=mu, sigma=sigma, sizes=sizes, zones=zones, sides=sides, scores=scores, signals=signals,
              weights=[float(w) for w in weights])
result["panels"] = [panel_out("xbar", means, [mu] * count, sd, []),
                    {"name": "score", "values": scores, "center": [None if s is None else 0.0 for s in scores],
                     "lower": [None] * count, "upper": [None if s is None else float(weights[3]) for s in scores], "tests": []}]
print(f"Center line: {mu:.6g}    Standard deviation: {sigma:.6g}    Signals at: {[i + 1 for i in signals] or 'none'}")
"#;

/// The chart's name in the script's first line.
fn title(chart: &str) -> &'static str {
    match chart {
        "laney-p" => "Laney P′ chart",
        "laney-u" => "Laney U′ chart",
        "z-mr" => "Z-MR chart",
        "i-mr-r-s" => "I-MR-R/S chart",
        _ => "Zone chart",
    }
}

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn list_of(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "))
}

fn text_or_none(value: &Option<String>) -> String {
    value.as_ref().map_or_else(|| "None".to_owned(), |text| super::json_text(text))
}

/// The tests with their usual K, as the engine and Python take them.
fn tests_with_k(tests: &[u32]) -> Vec<(u32, u32)> {
    let mut chosen: Vec<u32> = tests.iter().copied().filter(|t| (1..=8).contains(t)).collect();
    chosen.sort_unstable();
    chosen.dedup();
    chosen.into_iter().filter_map(|t| test_k(f64::from(t)).map(|k| (t, k as u32))).collect()
}

/// A column's cells as text labels, missing cells as none.
fn labels_of(worksheet: &Worksheet, column: usize, regional: Regional) -> Vec<Option<String>> {
    let Some(col) = worksheet.columns.get(column) else { return Vec::new() };
    col.values
        .iter()
        .map(|cell| {
            if cell.is_none() {
                return None;
            }
            let text = display_value(cell, col.kind, regional);
            (!js::trim(&text).is_empty()).then_some(text)
        })
        .collect()
}

/// The run of a P8b chart: its Python, its meta and the engine's input.
pub fn special_chart_script(worksheet: &Worksheet, settings: &SpecialChartSettings, regional: Regional) -> Result<Built, String> {
    let chart = settings.chart.as_str();
    let tests = tests_with_k(&settings.tests);
    let tests_py = format!("[{}]", tests.iter().map(|(t, k)| format!("({t}, {k})")).collect::<Vec<_>>().join(", "));
    let mut code = format!(
        "# {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy.\nimport math\n\nimport numpy as np\n",
        title(chart)
    );
    let index = *settings.columns.first().ok_or("Choose a column to chart.")?;
    let (name, values, input, labels, rows): (String, Vec<CellValue>, Value, Vec<String>, Vec<[usize; 2]>);
    match chart {
        "laney-p" | "laney-u" => {
            let counts: Vec<Option<f64>> = values_of(worksheet, index).iter().map(finite).collect();
            let length = counts.len();
            let sizes = attribute_sizes(worksheet, length, settings.subgroup);
            if length > MOST_POINTS {
                return Err(format!("A Laney chart takes at most {MOST_POINTS} subgroups; this one has {length}."));
            }
            name = variable_name(worksheet, index);
            values = values_of(worksheet, index).to_vec();
            code.push_str(&format!(
                "\n# {}: each subgroup's count and size, None where one is missing.\ncounts = {}\nsizes = {}\nchart = {}\nproportion = {}\nmean = {}  # p̄ or ū; None for the data's own\nsigma = {}  # σ_z; None to estimate it\ntests = {}  # (test, K)\n",
                name.replace('\n', " "),
                list_of(&counts),
                list_of(&sizes),
                super::json_text(chart),
                super::py_bool(chart == "laney-p"),
                number_or_none(settings.mean),
                number_or_none(settings.sigma),
                tests_py,
            ));
            input =
                json!({ "chart": chart, "counts": counts, "sizes": sizes, "mean": settings.mean, "sigma": settings.sigma, "tests": tests });
            labels = (1..=length).map(|i| i.to_string()).collect();
            rows = (1..=length).map(|i| [i, i]).collect();
        }
        "z-mr" => {
            let part = settings.part.ok_or("Choose the part column.")?;
            let measured: Vec<Option<f64>> = values_of(worksheet, index).iter().map(finite).collect();
            let length = measured.len();
            if length > MOST_POINTS {
                return Err(format!("A Z-MR chart takes at most {MOST_POINTS} values; this one has {length}."));
            }
            let mut parts = labels_of(worksheet, part, regional);
            parts.resize(length, None);
            let known = |column: Option<usize>| {
                column.map(|c| {
                    let mut v: Vec<Option<f64>> = values_of(worksheet, c).iter().map(finite).collect();
                    v.resize(length, None);
                    v
                })
            };
            let (means, sigmas) = (known(settings.means), known(settings.sigmas));
            name = variable_name(worksheet, index);
            values = values_of(worksheet, index).to_vec();
            code.push_str(&format!(
                "\n# {}: each row's value and part, None where one is missing.\nvalues = {}\nparts = [{}]\nknown_means = {}  # each row's part's known mean, or None\nknown_sigmas = {}  # each row's part's known standard deviation, or None\nchart = \"z-mr\"\nsigma_by = {}  # \"constant\", \"relative\", \"parts\" or \"runs\"\ntests = {}  # (test, K)\n",
                name.replace('\n', " "),
                list_of(&measured),
                parts.iter().map(text_or_none).collect::<Vec<_>>().join(", "),
                means.as_ref().map_or_else(|| "None".to_owned(), |v| list_of(v)),
                sigmas.as_ref().map_or_else(|| "None".to_owned(), |v| list_of(v)),
                super::json_text(&settings.sigma_by),
                tests_py,
            ));
            input = json!({
                "chart": "z-mr", "values": measured, "parts": parts, "knownMeans": means, "knownSigmas": sigmas,
                "sigmaBy": settings.sigma_by, "tests": tests,
            });
            labels = (1..=length).map(|i| i.to_string()).collect();
            rows = (1..=length).map(|i| [i, i]).collect();
        }
        _ => {
            let data = if settings.layout == "rows" {
                name = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect::<Vec<_>>().join(", ");
                values = settings.columns.iter().flat_map(|&c| values_of(worksheet, c).iter().cloned()).collect();
                row_subgroups(worksheet, &settings.columns)
            } else {
                name = variable_name(worksheet, index);
                values = values_of(worksheet, index).to_vec();
                column_subgroups(worksheet, index, settings.subgroup, regional)
            };
            if data.subgroups.len() > MOST_POINTS {
                return Err(format!("A chart takes at most {MOST_POINTS} subgroups; this one has {}.", data.subgroups.len()));
            }
            let groups: Vec<Vec<Option<f64>>> = data.subgroups.iter().map(|group| group.iter().map(finite).collect()).collect();
            let literal = groups.iter().map(|group| format!("    {},", list_of(group))).collect::<Vec<_>>().join("\n");
            code.push_str(&format!(
                "\n# {}: each subgroup's values, None where one is missing.\nsubgroups = [\n{literal}\n]\nchart = {}\nsigma_method = {}  # σ within subgroups: \"pooled\", \"sbar\" or \"rbar\"\n",
                name.replace('\n', " "),
                super::json_text(chart),
                super::json_text(&settings.sigma_method),
            ));
            if chart == "zone" {
                code.push_str(&format!(
                    "mean = {}  # μ; None for the mean of every value\nsigma = {}  # σ; None to estimate it\nweights = [{}]\nreset = {}  # start again after a signal\n",
                    number_or_none(settings.mean),
                    number_or_none(settings.sigma),
                    settings.weights.iter().map(|w| js::number_to_string(*w)).collect::<Vec<_>>().join(", "),
                    super::py_bool(settings.reset),
                ));
                input = json!({
                    "chart": "zone", "subgroups": groups, "sigmaMethod": settings.sigma_method, "mean": settings.mean,
                    "sigma": settings.sigma, "weights": settings.weights, "reset": settings.reset, "tests": [],
                });
            } else {
                code.push_str(&format!(
                    "within = {}  # the chart within subgroups: \"r\" or \"s\"\ntests = {}  # (test, K)\n",
                    super::json_text(&settings.within),
                    tests_py
                ));
                input = json!({
                    "chart": "i-mr-r-s", "subgroups": groups, "sigmaMethod": settings.sigma_method, "within": settings.within, "tests": tests,
                });
            }
            labels = data.labels.clone().unwrap_or_else(|| (1..=groups.len()).map(|i| i.to_string()).collect());
            rows = data.rows.clone();
        }
    }
    code.push_str(&super::fill(
        COMMON,
        &[
            ("RANGE_CONSTANTS", RANGE_CONSTANTS),
            ("C4", C4),
            ("WITHIN_SIGMA", WITHIN_SIGMA),
            ("STAGE_BOUNDS", STAGE_BOUNDS),
            ("PANEL", PANEL),
            ("SPECIAL_CAUSES", SPECIAL_CAUSES),
        ],
    ));
    code.push_str(match chart {
        "laney-p" | "laney-u" => LANEY,
        "z-mr" => Z_MR,
        "i-mr-r-s" => BETWEEN_WITHIN,
        _ => ZONE,
    });
    let meta = json!({
        "chart": chart,
        "name": name,
        "labels": labels,
        "rows": rows,
        "part": settings.part.map(|c| variable_name(worksheet, c)),
        "sigmaBy": settings.sigma_by,
        "sigmaMethod": settings.sigma_method,
        "within": settings.within,
        "tests": tests.iter().map(|(t, _)| t).collect::<Vec<_>>(),
        // Laney's proportions and rates are fractions of counts: two decimals, so the statistics show five.
        "decimals": if chart.starts_with("laney") { 2 } else { data_decimals(values.iter()) },
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// The points of a panel past its limits, and those failing any test, with the tests they fail.
pub(crate) fn flagged(panel: &Value) -> (Vec<usize>, Vec<(usize, Vec<u64>)>) {
    let values = panel["values"].as_array().cloned().unwrap_or_default();
    let beyond: Vec<usize> = (0..values.len())
        .filter(|&i| {
            let (Some(v), up, lo) = (values[i].as_f64(), panel["upper"][i].as_f64(), panel["lower"][i].as_f64()) else { return false };
            up.is_some_and(|u| v > u) || lo.is_some_and(|l| v < l)
        })
        .collect();
    let mut failing: Vec<(usize, Vec<u64>)> = Vec::new();
    for test in panel["tests"].as_array().into_iter().flatten() {
        let number = test["test"].as_u64().unwrap_or(0);
        for i in indices(&test["points"]) {
            match failing.iter_mut().find(|(point, _)| *point == i) {
                Some((_, tests)) => tests.push(number),
                None => failing.push((i, vec![number])),
            }
        }
    }
    failing.sort_by_key(|(i, _)| *i);
    (beyond, failing)
}

/// The panel's words: its statistic, the chart's title and its y axis.
fn panel_words(chart: &str, name: &str) -> (&'static str, &'static str) {
    match (chart, name) {
        ("laney-p", _) => ("spProportion", "spLaneyPChart"),
        ("laney-u", _) => ("spRate", "spLaneyUChart"),
        (_, "z") => ("spZ", "spZChart"),
        ("z-mr", "mr") => ("spMovingRange", "spZMrChart"),
        (_, "i") => ("spSubgroupMean", "spMeansChart"),
        (_, "mr") => ("spMovingRange", "spMeansMrChart"),
        (_, "r") => ("spRange", "spRChart"),
        (_, "s") => ("spStDev", "spSChart"),
        (_, "xbar") => ("spSubgroupMean", "spZoneMeansChart"),
        _ => ("spScore", "spScoreChart"),
    }
}

/// A P8b chart's result, from the engine's output and the builder's meta.
pub fn read_special_chart(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let chart = meta["chart"].as_str()?;
    let labels: Vec<String> = meta["labels"].as_array()?.iter().map(|label| label.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let count = labels.len();
    let panels = value["panels"].as_array()?;
    if count == 0
        || panels.is_empty()
        || panels
            .iter()
            .any(|panel| ["values", "center", "lower", "upper"].iter().any(|key| panel[*key].as_array().map(Vec::len) != Some(count)))
    {
        return None;
    }
    let family = match chart {
        "laney-p" | "laney-u" => "attributes",
        "z-mr" => "individuals",
        _ => "subgroups",
    };
    let id = format!("stat.control-charts.{family}.{chart}");
    let name = meta["name"].clone();
    let point_word = p(match chart {
        "laney-p" | "laney-u" | "i-mr-r-s" | "zone" => "spSubgroup",
        _ => "spObservation",
    });

    // The summary: the estimates, in the data's units, and the chart's settings.
    let mut summary: Vec<Vec<Value>> = Vec::new();
    let mut settings: Vec<Vec<Value>> = vec![vec![p("spPlotted"), value["plotted"].clone()]];
    match chart {
        "laney-p" | "laney-u" => {
            let center = if chart == "laney-p" { "spProportionBar" } else { "spRateBar" };
            summary.push(vec![p(if value["rateGiven"] == json!(true) { "spGiven" } else { center }), value["rate"].clone()]);
            if value["averageMovingRange"].is_number() {
                summary.push(vec![p("spZMovingRange"), value["averageMovingRange"].clone()]);
            }
            summary.push(vec![p(if value["sigmaZGiven"] == json!(true) { "spSigmaZGiven" } else { "spSigmaZ" }), value["sigmaZ"].clone()]);
        }
        "i-mr-r-s" => {
            for (key, field) in [
                ("spGrandMean", "mean"),
                ("spAverageMr", "averageMovingRange"),
                ("spSigmaMeans", "sigmaMeans"),
                ("spSigmaWithin", "sigmaWithin"),
                ("spSigmaBetween", "sigmaBetween"),
                ("spSigmaTotal", "sigmaTotal"),
            ] {
                summary.push(vec![p(key), value[field].clone()]);
            }
        }
        "zone" => {
            summary.push(vec![p(if value["meanGiven"] == json!(true) { "spMeanGiven" } else { "spGrandMean" }), value["mean"].clone()]);
            summary.push(vec![
                p(if value["sigmaGiven"] == json!(true) { "spSigmaGiven" } else { "spSigmaEstimated" }),
                value["sigma"].clone(),
            ]);
            let weights: Vec<String> =
                value["weights"].as_array()?.iter().map(|w| js::number_to_string(w.as_f64().unwrap_or(f64::NAN))).collect();
            settings.push(vec![p("spWeights"), json!(weights.join(", "))]);
            settings.push(vec![p("spSignals"), json!(indices(&value["signals"]).len())]);
        }
        _ => {
            let mut parts: Vec<&str> = value["groups"].as_array()?.iter().filter_map(|g| g["part"].as_str()).collect();
            parts.sort_unstable();
            parts.dedup();
            settings.push(vec![p("spParts"), json!(parts.len())]);
            settings.push(vec![p("spRuns"), value["runs"].clone()]);
        }
    }
    let mut tables = Vec::new();
    if !summary.is_empty() {
        tables.push(table(p("spSummary"), &[(p("spItem"), "text"), (p("spValue"), "stat")], summary));
    }
    let settings: Vec<Vec<Value>> = settings
        .into_iter()
        .map(|row| match &row[1] {
            Value::Number(n) => vec![row[0].clone(), json!(js::number_to_string(n.as_f64().unwrap_or(0.0)))],
            _ => row,
        })
        .collect();
    tables.push(table(p("spSettings"), &[(p("spItem"), "text"), (p("spValue"), "text")], settings));

    // Z-MR: the parts or runs.
    if chart == "z-mr" {
        let by_runs = meta["sigmaBy"] == json!("runs");
        let rows: Vec<Vec<Value>> = value["groups"]
            .as_array()?
            .iter()
            .map(|g| {
                let mut row = vec![g["part"].clone()];
                if by_runs {
                    row.push(json!(format!("{}–{}", g["first"].as_u64().unwrap_or(0) + 1, g["last"].as_u64().unwrap_or(0) + 1)));
                }
                row.extend([g["n"].clone(), g["mean"].clone(), g["sigma"].clone()]);
                row
            })
            .collect();
        let mut columns = vec![(p("spPart"), "text")];
        if by_runs {
            columns.push((p("spRows"), "text"));
        }
        columns.extend([
            (p("testN"), "count"),
            (p(if meta["sigmaBy"] == json!("relative") { "spLogMean" } else { "spMean" }), "stat"),
            (p("spSigmaPart"), "stat"),
        ]);
        tables.push(table(p(if by_runs { "spRunsTable" } else { "spPartsTable" }), &columns, rows));
    }

    // The points: each panel's value, its limits, and the tests it fails.
    let tests_text = |panel: &Value, i: usize| {
        let (beyond, failing) = flagged(panel);
        let mut parts: Vec<String> =
            failing.iter().find(|(point, _)| *point == i).map_or(Vec::new(), |(_, t)| t.iter().map(u64::to_string).collect());
        if parts.is_empty() && beyond.contains(&i) && panel["tests"].as_array().is_none_or(Vec::is_empty) {
            parts.push("✕".to_owned());
        }
        json!(parts.join(", "))
    };
    let main = &panels[0];
    let mut columns = vec![(point_word.clone(), "text")];
    let mut rows: Vec<Vec<Value>> = (0..count).map(|i| vec![json!(labels[i])]).collect();
    if chart == "zone" {
        columns.extend([(p("spSubgroupMean"), "stat"), (p("spZone"), "count"), (p("spScore"), "typed"), (p("spSignal"), "text")]);
        let signals = indices(&value["signals"]);
        for (i, row) in rows.iter_mut().enumerate() {
            row.extend([
                main["values"][i].clone(),
                value["zones"][i].clone(),
                value["scores"][i].clone(),
                if signals.contains(&i) { p("spYes") } else { json!("") },
            ]);
        }
    } else {
        for panel in panels {
            let (word, _) = panel_words(chart, panel["name"].as_str().unwrap_or(""));
            columns.extend([
                (p(word), "stat"),
                (m("spLclOf", &[("of", p(word))]), "stat"),
                (m("spUclOf", &[("of", p(word))]), "stat"),
                (m("spTestsOf", &[("of", p(word))]), "text"),
            ]);
            for (i, row) in rows.iter_mut().enumerate() {
                row.extend([panel["values"][i].clone(), panel["lower"][i].clone(), panel["upper"][i].clone(), tests_text(panel, i)]);
            }
        }
    }
    tables.push(table(p("spPoints"), &columns, rows));

    // The charts.
    let mut charts = Vec::new();
    for panel in panels {
        let panel_name = panel["name"].as_str().unwrap_or("");
        let (word, title) = panel_words(chart, panel_name);
        let center = panel["center"].as_array()?.iter().find_map(Value::as_f64).unwrap_or(0.0);
        charts.push(json!({
            "title": m(title, &[("name", name.clone())]),
            "xTitle": point_word,
            "yTitle": p(word),
            "labels": labels,
            "points": panel["values"],
            "center": center,
            "lower": panel["lower"],
            "upper": panel["upper"],
            "key": p(if panel_name == "score" { "spScoreKey" } else { "spKey" }),
            "lines": if panel_name == "score" { json!([p("spSignalLine"), p("spZero"), p("spZero")]) } else { json!([p("spUcl"), p("spCenter"), p("spLcl")]) },
        }));
    }

    let readings = crate::views::plain::special_charts::readings(&meta, &value);
    let (plain, details) = crate::views::plain::special_charts::special_chart_story(&meta, &value);
    let term = match chart {
        "laney-p" | "laney-u" => ("spSigmaZ", "glossarySpSigmaZ"),
        "z-mr" => ("spZ", "glossarySpZ"),
        "i-mr-r-s" => ("spSigmaBetween", "glossarySpBetween"),
        _ => ("spZone", "glossarySpZone"),
    };
    let result = json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&[term]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
