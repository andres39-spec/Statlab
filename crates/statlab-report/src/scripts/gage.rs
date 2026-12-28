//! Stat › Quality Tools › Gage Study › Gage R&R study (crossed): the Show-code Python that computes
//! it with NumPy and SciPy, step for step as the Rust engine does (statlab-engine's `gage.rs`), the
//! same data for the engine, and the reader that turns the engine's output into a "test" result
//! with its tables, its charts by operator, its plot of means and its components of variation.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The most parts and the most operators a study takes, so its charts stay readable.
pub const MOST_PARTS: usize = 500;
pub const MOST_OPERATORS: usize = 50;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct GageSettings {
    pub part: usize,
    /// None for a study with one operator.
    pub operator: Option<usize>,
    pub column: usize,
    /// "anova" or "xbarR".
    pub method: String,
    /// The interaction is removed when its p-value is at least this.
    pub alpha: f64,
    /// Standard deviations in the study variation (6 by default).
    pub multiplier: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    /// The tolerance's width, when the limits are not given.
    pub tolerance: Option<f64>,
    /// A historical standard deviation of the process.
    pub historical: Option<f64>,
}

pub(super) const HELPERS: &str = r#"

${RANGE_CONSTANTS}


def d2_star(g, m):
    """Duncan's d2*: the mean of the average of g ranges of m values, over the standard deviation,
    by Patnaik's approximation sqrt(d2^2 + d3^2/g); d2 itself past 20 ranges."""
    d2, d3 = range_constants(m)
    return d2 if g > 20 else math.sqrt(d2 * d2 + d3 * d3 / g)


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly: what rounding m leaves of the mean."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """The mean (rounded, then corrected by what that rounding leaves), what the rounding left
    of it, and the sum of squares about the exact mean."""
    n = len(data)
    rough = math.fsum(data) / n
    mean = rough + remainder(data, rough)
    deviations = [v - mean for v in data]
    total = math.fsum(deviations)
    return mean, remainder(data, mean), max(math.fsum(d * d for d in deviations) - total * total / n, 0.0)


def mean_of(data):
    mean, left, _ = centred(data)
    return mean, left


def minus(a, b):
    """The difference of two means, with what rounding left of each."""
    return (a[0] - b[0]) + (a[1] - b[1])


def spread(means):
    """The largest mean less the smallest."""
    order = functools.cmp_to_key(lambda a, b: (minus(a, b) > 0) - (minus(a, b) < 0))
    return minus(max(means, key=order), min(means, key=order))


def line(source, df, ss, test=None):
    """A line of the ANOVA table, its F over the mean square `over` with (d1, d2) degrees of freedom."""
    ms = ss / df if source != "total" and df > 0 else None
    f = p = None
    if test is not None and test[0] > 0:
        over, d1, d2 = test
        f = ss / df / over
        p = float(stats.f.sf(f, d1, d2))
    return {"source": source, "DF": df, "SS": ss, "MS": ms, "F": f, "P": p}


"#;

pub(super) const CROSSED: &str = r#"a, b = len(cells), len(cells[0])
n = len(cells[0][0])
if a < 2:
    raise ValueError("A gage R&R study needs at least 2 parts.")
if n < 2:
    raise ValueError("A gage R&R study needs each part measured at least twice by each operator.")
if any(len(part) != b or any(len(trials) != n for trials in part) for part in cells):
    raise ValueError("Every part must be measured the same number of times by every operator.")
if method == "xbarR" and b < 2:
    raise ValueError("The Xbar and R method needs at least 2 operators; with one, use the ANOVA method.")

# Values past 2^128 or below 2^-128 are worked in units of a power of two (exact), so their squares
# neither overflow nor underflow; every result is scaled back at the end.
largest = max(abs(y) for part in cells for trials in part for y in trials)
shift = 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))
cells = [[[math.ldexp(y, shift) for y in trials] for trials in part] for part in cells]
lower, upper, tolerance, historical = (None if v is None else math.ldexp(v, shift) for v in (lower, upper, tolerance, historical))

everything = [y for part in cells for trials in part for y in trials]
mean_all, left_all, ss_total = centred(everything)
grand = (mean_all, left_all)
part_means = [mean_of([y for trials in part for y in trials]) for part in cells]
operator_means = [mean_of([y for part in cells for y in part[j]]) for j in range(b)]
cell_stats = [[centred(trials) for trials in part] for part in cells]
cell_means = [[(c[0], c[1]) for c in row] for row in cell_stats]
ss_part = b * n * math.fsum(minus(m, grand) ** 2 for m in part_means)
ss_error = math.fsum(c[2] for row in cell_stats for c in row)
df_part, df_error, df_total = a - 1, a * b * (n - 1), a * b * n - 1

components = {}
anova = reduced = None
interaction = False
if method == "anova" and b == 1:
    # One operator: a one-way ANOVA of the parts; the error is repeatability.
    ms_error = ss_error / df_error
    anova = [line("part", df_part, ss_part, (ms_error, df_part, df_error)), line("repeatability", df_error, ss_error), line("total", df_total, ss_total)]
    components["repeatability"] = ms_error
    components["part"] = max((ss_part / df_part - ms_error) / n, 0.0)
elif method == "anova":
    # The two-way ANOVA with the interaction, parts and operators tested over it.
    ss_operator = a * n * math.fsum(minus(m, grand) ** 2 for m in operator_means)
    ss_inter = n * math.fsum((minus(cell_means[i][j], part_means[i]) - minus(operator_means[j], grand)) ** 2 for i in range(a) for j in range(b))
    df_operator, df_inter = b - 1, (a - 1) * (b - 1)
    ms_part, ms_operator, ms_inter, ms_error = ss_part / df_part, ss_operator / df_operator, ss_inter / df_inter, ss_error / df_error
    anova = [
        line("part", df_part, ss_part, (ms_inter, df_part, df_inter)),
        line("operator", df_operator, ss_operator, (ms_inter, df_operator, df_inter)),
        line("interaction", df_inter, ss_inter, (ms_error, df_inter, df_error)),
        line("repeatability", df_error, ss_error),
        line("total", df_total, ss_total),
    ]
    # The interaction stays unless its p-value is at least alpha.
    interaction = anova[2]["P"] is None or anova[2]["P"] < alpha
    if interaction:
        components["repeatability"] = ms_error
        components["operator"] = max((ms_operator - ms_inter) / (a * n), 0.0)
        components["interaction"] = max((ms_inter - ms_error) / n, 0.0)
        components["part"] = max((ms_part - ms_inter) / (b * n), 0.0)
    else:
        # Without it, its sum of squares joins the error's.
        ss_pooled, df_pooled = ss_inter + ss_error, df_inter + df_error
        ms_pooled = ss_pooled / df_pooled
        reduced = [
            line("part", df_part, ss_part, (ms_pooled, df_part, df_pooled)),
            line("operator", df_operator, ss_operator, (ms_pooled, df_operator, df_pooled)),
            line("repeatability", df_pooled, ss_pooled),
            line("total", df_total, ss_total),
        ]
        components["repeatability"] = ms_pooled
        components["operator"] = max((ms_operator - ms_pooled) / (a * n), 0.0)
        components["part"] = max((ms_part - ms_pooled) / (b * n), 0.0)
else:
    # Xbar and R: repeatability from the average range, reproducibility from the range of the
    # operators' averages, part-to-part from the range of the parts' averages.
    r_bar = math.fsum(max(trials) - min(trials) for part in cells for trials in part) / (a * b)
    repeat = r_bar / d2_star(a * b, n)
    repro = spread(operator_means) / d2_star(1, b)
    components["repeatability"] = repeat * repeat
    components["reproducibility"] = max(repro * repro - repeat * repeat / (a * n), 0.0)
    part_sd = spread(part_means) / d2_star(1, a)
    components["part"] = part_sd * part_sd

if method == "anova" and b > 1:
    components["reproducibility"] = components.get("operator", 0.0) + components.get("interaction", 0.0)
if b == 1:
    order = ["gage", "repeatability", "part", "total"]
elif method == "xbarR":
    order = ["gage", "repeatability", "reproducibility", "part", "total"]
else:
    order = ["gage", "repeatability", "reproducibility", "operator", "interaction", "part", "total"]
# The charts take each operator's trials on each part.
by_operator = [[cells[i][j] for i in range(a)] for j in range(b)]
part_list = part_means
"#;

const NESTED: &str = r#"o, p = len(cells), len(cells[0])
n = len(cells[0][0])
if o < 2:
    raise ValueError("A nested gage R&R study needs at least 2 operators.")
if p < 2:
    raise ValueError("A nested gage R&R study needs at least 2 parts for each operator.")
if n < 2:
    raise ValueError("A nested gage R&R study needs each part measured at least twice.")
if any(len(parts) != p or any(len(trials) != n for trials in parts) for parts in cells):
    raise ValueError("A nested gage R&R study needs every operator to measure the same number of parts, each the same number of times.")

# Values past 2^128 or below 2^-128 are worked in units of a power of two (exact), so their squares
# neither overflow nor underflow; every result is scaled back at the end.
largest = max(abs(y) for part in cells for trials in part for y in trials)
shift = 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))
cells = [[[math.ldexp(y, shift) for y in trials] for trials in part] for part in cells]
lower, upper, tolerance, historical = (None if v is None else math.ldexp(v, shift) for v in (lower, upper, tolerance, historical))

everything = [y for parts in cells for trials in parts for y in trials]
mean_all, left_all, ss_total = centred(everything)
grand = (mean_all, left_all)
operator_means = [mean_of([y for trials in parts for y in trials]) for parts in cells]
part_stats = [[centred(trials) for trials in parts] for parts in cells]
part_means = [[(c[0], c[1]) for c in row] for row in part_stats]
# The nested ANOVA: operators, parts within operators, and the repeats within parts.
ss_operator = p * n * math.fsum(minus(m, grand) ** 2 for m in operator_means)
ss_part = n * math.fsum(minus(part_means[j][i], operator_means[j]) ** 2 for j in range(o) for i in range(p))
ss_error = math.fsum(c[2] for row in part_stats for c in row)
df_operator, df_part, df_error, df_total = o - 1, o * (p - 1), o * p * (n - 1), o * p * n - 1
ms_operator, ms_part, ms_error = ss_operator / df_operator, ss_part / df_part, ss_error / df_error
# Operators are tested over the parts within them, which they never share; parts over repeatability.
anova = [
    line("operator", df_operator, ss_operator, (ms_part, df_operator, df_part)),
    line("part", df_part, ss_part, (ms_error, df_part, df_error)),
    line("repeatability", df_error, ss_error),
    line("total", df_total, ss_total),
]
reduced = None
interaction = False
components = {
    "repeatability": ms_error,
    "reproducibility": max((ms_operator - ms_part) / (p * n), 0.0),
    "part": max((ms_part - ms_error) / n, 0.0),
}
order = ["gage", "repeatability", "reproducibility", "part", "total"]
# The charts take each operator's trials on each of its own parts.
by_operator = cells
part_list = [m for row in part_means for m in row]
"#;

/// The components' evaluation: `rows` and `ndc` from `components` in `order`.
pub(super) const EVALUATION: &str = r#"gage = components.get("repeatability", 0.0) + components.get("reproducibility", 0.0)
components["gage"] = gage
part = components["part"]
total = gage + part
# A historical standard deviation sets the total, when it is at least the gage's own.
historical_used = historical is not None and historical >= math.sqrt(gage)
if historical_used:
    total = historical * historical
    part = max(total - gage, 0.0)
components["part"] = part
components["total"] = total


def sd(variance, source):
    return historical if source == "total" and historical_used else math.sqrt(variance)


total_sd = sd(total, "total")
k = multiplier
if lower is not None and upper is not None:
    width = upper - lower
elif tolerance is not None:
    width = tolerance
elif lower is not None or upper is not None:
    # One limit: twice the distance from the overall mean to it; a limit within rounding of the mean gives none.
    limit = lower if lower is not None else upper
    distance = abs(limit - grand[0] - grand[1])
    width = 0.0 if distance <= 4 * sys.float_info.epsilon * max(abs(limit), abs(grand[0])) else 2 * distance
else:
    width = None
rows = []
for source in order:
    if source not in components:
        continue
    variance = components[source]
    stdev = sd(variance, source)
    rows.append({
        "source": source,
        "variance": variance,
        "contribution": 100 * variance / total,
        "stdev": stdev,
        "study": k * stdev,
        "studyPercent": 100 * stdev / total_sd,
        "tolerancePercent": 100 * k * stdev / width if width is not None and width > 0 else None,
    })
gage_sd = math.sqrt(gage)
# The number of distinct categories: how many groups of parts the gage tells apart.
ndc = max(math.floor(1.41 * math.sqrt(part) / gage_sd), 1) if gage_sd > 0 else None
"#;

const TAIL: &str = r#"
# The charts by operator: each operator's range and average of each part's trials.
d2, d3 = range_constants(n)
ranges = [[max(trials) - min(trials) for trials in parts] for parts in by_operator]
r_bar = math.fsum(r for row in ranges for r in row) / sum(len(row) for row in ranges)
a2 = 3 / (d2 * math.sqrt(n))
charts = {
    "ranges": ranges,
    "means": [[mean_of(trials)[0] for trials in parts] for parts in by_operator],
    "rBar": r_bar,
    "rLower": max(1 - 3 * d3 / d2, 0.0) * r_bar,
    "rUpper": (1 + 3 * d3 / d2) * r_bar,
    "grand": grand[0],
    "xLower": grand[0] - a2 * r_bar,
    "xUpper": grand[0] + a2 * r_bar,
    "partMeans": [m[0] for m in part_list],
    "operatorMeans": [m[0] for m in operator_means],
}

# Back to the data's units (twice over for a variance), infinite where past the largest double.
def unit(v, power=1):
    try:
        return math.ldexp(v, -power * shift)
    except OverflowError:
        return math.copysign(math.inf, v)


for table in (anova or []) + (reduced or []):
    table["SS"] = unit(table["SS"], 2)
    if table["MS"] is not None:
        table["MS"] = unit(table["MS"], 2)
for row in rows:
    row["variance"] = unit(row["variance"], 2)
    row["stdev"] = unit(row["stdev"])
    row["study"] = unit(row["study"])
charts["ranges"] = [[unit(v) for v in row] for row in charts["ranges"]]
charts["means"] = [[unit(v) for v in row] for row in charts["means"]]
for key in ("rBar", "rLower", "rUpper", "grand", "xLower", "xUpper"):
    charts[key] = unit(charts[key])
charts["partMeans"] = [unit(v) for v in charts["partMeans"]]
charts["operatorMeans"] = [unit(v) for v in charts["operatorMeans"]]

for row in rows:
    print(f"{row['source']}: variance {row['variance']:.6g}, %Contribution {row['contribution']:.2f}, %Study Var {row['studyPercent']:.2f}")
print(f"Number of distinct categories: {ndc}")
result = {
    "anova": anova,
    "reduced": reduced,
    "interaction": interaction,
    "components": rows,
    "historicalUsed": historical_used,
    "ndc": ndc,
    "mean": unit(grand[0]),
    "charts": charts,
}
"#;

/// A number as Python reads it back exactly, or None.
pub(super) fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The study's data: the parts' and operators' names, and each part's measurements by each
/// operator, in the order of the rows (`cells[part][operator][trial]`).
pub struct GageData {
    pub parts: Vec<String>,
    pub operators: Vec<String>,
    pub cells: Vec<Vec<Vec<f64>>>,
}

/// The rows with a part, an operator (if any) and a measurement, gathered by part and operator.
pub fn gage_data(worksheet: &Worksheet, settings: &GageSettings, regional: Regional, natural: Natural) -> Result<GageData, String> {
    let parts = group_index(worksheet, Some(settings.part), regional, natural).ok_or("A gage study needs its part column.")?;
    let operators = match settings.operator {
        Some(column) => Some(group_index(worksheet, Some(column), regional, natural).ok_or("The operator column is missing.")?),
        None => None,
    };
    if parts.labels.len() > MOST_PARTS {
        return Err(format!("A gage study takes at most {MOST_PARTS} parts; {} has {}.", parts.name, parts.labels.len()));
    }
    if let Some(operators) = &operators
        && operators.labels.len() > MOST_OPERATORS
    {
        return Err(format!("A gage study takes at most {MOST_OPERATORS} operators; {} has {}.", operators.name, operators.labels.len()));
    }
    let b = operators.as_ref().map_or(1, |operators| operators.labels.len());
    let mut cells = vec![vec![Vec::new(); b]; parts.labels.len()];
    for (row, value) in values_of(worksheet, settings.column).iter().enumerate() {
        let (Some(y), Some(Some(i))) = (finite(value), parts.of.get(row)) else { continue };
        let j = match &operators {
            Some(operators) => match operators.of.get(row) {
                Some(Some(j)) => *j,
                _ => continue,
            },
            None => 0,
        };
        cells[*i][j].push(y);
    }
    Ok(GageData { parts: parts.labels, operators: operators.map_or_else(Vec::new, |operators| operators.labels), cells })
}

/// A nested study's data: the operators' names, each operator's own parts' names in order, and
/// each part's measurements (`cells[operator][part][trial]`). A part named under two operators is
/// two parts, since no part is measured by two operators.
pub fn nested_data(worksheet: &Worksheet, settings: &GageSettings, regional: Regional, natural: Natural) -> Result<GageData, String> {
    let parts = group_index(worksheet, Some(settings.part), regional, natural).ok_or("A gage R&R study needs its part column.")?;
    let operators =
        group_index(worksheet, settings.operator, regional, natural).ok_or("A nested gage R&R study needs its operator column.")?;
    if operators.labels.len() > MOST_OPERATORS {
        return Err(format!(
            "A gage R&R study takes at most {MOST_OPERATORS} operators; {} has {}.",
            operators.name,
            operators.labels.len()
        ));
    }
    // Each operator's parts, in the parts' order, with their measurements.
    let mut by_operator: Vec<std::collections::BTreeMap<usize, Vec<f64>>> = vec![Default::default(); operators.labels.len()];
    for (row, value) in values_of(worksheet, settings.column).iter().enumerate() {
        let (Some(y), Some(Some(i)), Some(Some(j))) = (finite(value), parts.of.get(row), operators.of.get(row)) else { continue };
        by_operator[*j].entry(*i).or_default().push(y);
    }
    let count: usize = by_operator.iter().map(std::collections::BTreeMap::len).sum();
    if count > MOST_PARTS {
        return Err(format!("A gage R&R study takes at most {MOST_PARTS} parts; {} has {count}.", parts.name));
    }
    let names: Vec<String> = by_operator.iter().flat_map(|parts_of| parts_of.keys().map(|&i| parts.labels[i].clone())).collect();
    let cells: Vec<Vec<Vec<f64>>> = by_operator.into_iter().map(|parts_of| parts_of.into_values().collect()).collect();
    Ok(GageData { parts: names, operators: operators.labels, cells })
}

/// The run of a gage R&R study, crossed or (with the method "nested") nested: its Python, its meta
/// and the engine's input.
pub fn gage_script(worksheet: &Worksheet, settings: &GageSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let nested = settings.method == "nested";
    let data =
        if nested { nested_data(worksheet, settings, regional, natural)? } else { gage_data(worksheet, settings, regional, natural)? };
    let mut code = format!(
        "# Gage R&R study ({}), as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport functools\nimport math\nimport sys\n\nimport numpy as np\nfrom scipy import stats\n",
        if nested { "nested" } else { "crossed" }
    );
    if nested {
        code.push_str(&format!(
            "\n# The standard deviations in the study variation, the specification limits or the tolerance's\n# width, and a historical standard deviation of the process (None where not given).\nmultiplier = {}\nlower = {}\nupper = {}\ntolerance = {}\nhistorical = {}\n",
            js::number_to_string(settings.multiplier),
            py_number(settings.lower),
            py_number(settings.upper),
            py_number(settings.tolerance),
            py_number(settings.historical),
        ));
    } else {
        code.push_str(&format!(
            "\n# The method (\"anova\" or \"xbarR\"), the significance level to remove the interaction, the\n# standard deviations in the study variation, the specification limits or the tolerance's width,\n# and a historical standard deviation of the process (None where not given).\nmethod = {}\nalpha = {}\nmultiplier = {}\nlower = {}\nupper = {}\ntolerance = {}\nhistorical = {}\n",
            json_text(&settings.method),
            js::number_to_string(settings.alpha),
            js::number_to_string(settings.multiplier),
            py_number(settings.lower),
            py_number(settings.upper),
            py_number(settings.tolerance),
            py_number(settings.historical),
        ));
    }
    let values = |trials: &Vec<f64>| trials.iter().map(|y| js::number_to_string(*y)).collect::<Vec<_>>().join(", ");
    if nested {
        let mut names = data.parts.iter();
        let lines: Vec<String> = data
            .operators
            .iter()
            .zip(&data.cells)
            .map(|(operator, parts)| {
                let trials: Vec<String> = parts
                    .iter()
                    .map(|trials| format!("        [{}],  # {}", values(trials), names.next().map_or("", String::as_str)))
                    .collect();
                format!("    [  # {operator}\n{}\n    ],", trials.join("\n"))
            })
            .collect();
        code.push_str(&format!(
            "\n# Each operator's own parts, each part's measurements, in the order of the rows.\noperators = {}\nparts = {}\ncells = [\n{}\n]\n",
            json_texts(&data.operators),
            json_texts(&data.parts),
            lines.join("\n")
        ));
    } else {
        let operators: Vec<String> = if data.operators.is_empty() { vec![String::new()] } else { data.operators.clone() };
        let lines: Vec<String> = data
            .parts
            .iter()
            .zip(&data.cells)
            .map(|(part, row)| {
                let trials: Vec<String> = row
                    .iter()
                    .zip(&operators)
                    .map(|(trials, operator)| {
                        if operator.is_empty() {
                            format!("        [{}],", values(trials))
                        } else {
                            format!("        [{}],  # {operator}", values(trials))
                        }
                    })
                    .collect();
                format!("    [  # {part}\n{}\n    ],", trials.join("\n"))
            })
            .collect();
        code.push_str(&format!(
            "\n# Each part's measurements by each operator, in the order of the rows.\nparts = {}\noperators = {}\ncells = [\n{}\n]\n",
            json_texts(&data.parts),
            json_texts(&data.operators),
            lines.join("\n")
        ));
    }
    code.push_str(&super::fill(HELPERS, &[("RANGE_CONSTANTS", RANGE_CONSTANTS)]));
    code.push_str(if nested { NESTED } else { CROSSED });
    code.push_str(EVALUATION);
    code.push_str(TAIL);
    let measured: Vec<statlab_data::worksheet::CellValue> =
        data.cells.iter().flatten().flatten().map(|y| Some(statlab_data::worksheet::Value::Number(*y))).collect();
    let input = if nested {
        json!({
            "cells": data.cells,
            "multiplier": settings.multiplier,
            "lower": settings.lower,
            "upper": settings.upper,
            "tolerance": settings.tolerance,
            "historical": settings.historical,
        })
    } else {
        json!({
            "cells": data.cells,
            "method": settings.method,
            "alpha": settings.alpha,
            "multiplier": settings.multiplier,
            "lower": settings.lower,
            "upper": settings.upper,
            "tolerance": settings.tolerance,
            "historical": settings.historical,
        })
    };
    let meta = json!({
        "parts": data.parts,
        "operators": data.operators,
        "part": variable_name(worksheet, settings.part),
        "operator": settings.operator.map(|column| variable_name(worksheet, column)),
        "measurement": variable_name(worksheet, settings.column),
        "trials": data.cells.first().and_then(|row| row.first()).map_or(0, Vec::len),
        "decimals": data_decimals(measured.iter()),
        "method": settings.method,
        "alpha": settings.alpha,
        "multiplier": settings.multiplier,
        "lower": settings.lower,
        "upper": settings.upper,
        "tolerance": settings.tolerance,
        "historical": settings.historical,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A source of variation's name as a message: the part's and operator's columns by their names.
pub(super) fn source_name(source: &str, meta: &Value) -> Value {
    let part = meta["part"].as_str().unwrap_or_default();
    let operator = meta["operator"].as_str().unwrap_or_default();
    match source {
        "part" if meta["method"] == "nested" => m("gageWithin", &[("a", json!(part)), ("b", json!(operator))]),
        "part" => json!(part),
        "operator" => json!(operator),
        "interaction" => m("gageBy", &[("a", json!(part)), ("b", json!(operator))]),
        "repeatability" => p("gageRepeatability"),
        "reproducibility" => p("gageReproducibility"),
        "gage" => p("gageTotalRR"),
        _ => p("gageTotal"),
    }
}

/// An ANOVA table's rows.
pub(super) fn anova_rows(rows: &[Value], meta: &Value) -> Option<Vec<Vec<Value>>> {
    rows.iter()
        .map(|row| {
            let source = row["source"].as_str()?;
            let name = match source {
                "repeatability" => p("gageRepeatability"),
                "total" => p("anovaTotal"),
                _ => source_name(source, meta),
            };
            Some(vec![name, row["DF"].clone(), row["SS"].clone(), row["MS"].clone(), row["F"].clone(), row["P"].clone()])
        })
        .collect()
}

pub(super) fn anova_table(caption: Value, rows: Vec<Vec<Value>>) -> Value {
    table(
        caption,
        &[
            (p("anovaSource"), "text"),
            (p("testDf"), "count"),
            (p("anovaSS"), "sig6"),
            (p("anovaMS"), "sig6"),
            (p("testFValue"), "fixed2"),
            (p("testPValue"), "p"),
        ],
        rows,
    )
}

/// A decision chart's lines named as a control chart's.
pub(super) fn control_lines(center: &str) -> Value {
    json!([p("gageUcl"), p(center), p("gageLcl")])
}

/// A crossed or nested gage R&R result, from the engine's output and the builder's meta.
pub fn read_gage(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let parts: Vec<String> = meta["parts"].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let operators: Vec<String> =
        meta["operators"].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let rows = value["components"].as_array()?;
    let charts = &value["charts"];
    let nested = meta["method"] == "nested";
    let (a, b) = (parts.len(), operators.len().max(1));
    if a < 2 || charts["ranges"].as_array()?.len() != b || charts["partMeans"].as_array()?.len() != a {
        return None;
    }
    // Each operator's count of parts: all of them in a crossed study, its own in a nested one.
    let counts: Vec<usize> = charts["ranges"].as_array()?.iter().map(|row| row.as_array().map_or(0, Vec::len)).collect();
    if counts.iter().any(|&count| count != if nested { a / b } else { a }) || (nested && a % b != 0) {
        return None;
    }
    let alpha = meta["alpha"].as_f64()?;
    let multiplier = meta["multiplier"].as_f64()?;
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    // The analysis of variance.
    if let Some(anova) = value["anova"].as_array() {
        let caption = if nested {
            p("gageAnovaNested")
        } else if b == 1 {
            p("gageAnovaOne")
        } else {
            p("gageAnovaWith")
        };
        tables.push(anova_table(caption, anova_rows(anova, &meta)?));
        if b > 1 && !nested {
            let p_inter = anova.get(2).map(|row| row["P"].clone()).unwrap_or(Value::Null);
            let values = [("p", num("p", &p_inter)), ("alpha", num("number", &json!(alpha)))];
            readings.push(if value["interaction"] == json!(true) {
                if p_inter.is_null() { p("gageInteractionNoTest") } else { m("gageInteractionKept", &values) }
            } else {
                m("gageInteractionRemoved", &values)
            });
        }
    }
    if let Some(reduced) = value["reduced"].as_array() {
        tables.push(anova_table(p("gageAnovaWithout"), anova_rows(reduced, &meta)?));
    }
    // The variance components and the gage evaluation.
    let name_of = |row: &Value| Some(source_name(row["source"].as_str()?, &meta));
    let components: Vec<Vec<Value>> =
        rows.iter().map(|row| Some(vec![name_of(row)?, row["variance"].clone(), row["contribution"].clone()])).collect::<Option<_>>()?;
    tables.push(table(
        p("gageComponents"),
        &[(p("anovaSource"), "text"), (p("gageVarComp"), "sig6"), (p("gageContribution"), "fixed2")],
        components,
    ));
    let tolerance = rows.first().is_some_and(|row| !row["tolerancePercent"].is_null());
    let mut columns = vec![
        (p("anovaSource"), "text"),
        (p("gageStdDev"), "sig6"),
        (m("gageStudyVar", &[("k", num("number", &json!(multiplier)))]), "sig6"),
        (p("gageStudyPercent"), "fixed2"),
    ];
    if tolerance {
        columns.push((p("gageTolerancePercent"), "fixed2"));
    }
    let evaluation: Vec<Vec<Value>> = rows
        .iter()
        .map(|row| {
            let mut cells = vec![name_of(row)?, row["stdev"].clone(), row["study"].clone(), row["studyPercent"].clone()];
            if tolerance {
                cells.push(row["tolerancePercent"].clone());
            }
            Some(cells)
        })
        .collect::<Option<_>>()?;
    tables.push(table(p("gageEvaluation"), &columns, evaluation));
    // The readings: the number of distinct categories, the limits used and the guidelines.
    match value["ndc"].as_u64() {
        Some(ndc) => readings.push(m("gageNdc", &[("ndc", json!(ndc.to_string()))])),
        None => readings.push(p("gageNoGageError")),
    }
    let one_limit = meta["lower"].is_null() != meta["upper"].is_null();
    if tolerance && one_limit {
        readings.push(m("gageOneLimit", &[("mean", num("stat", &value["mean"]))]));
    }
    if let Some(h) = meta["historical"].as_f64() {
        readings.push(m(
            if value["historicalUsed"] == json!(true) { "gageHistoricalUsed" } else { "gageHistoricalSmall" },
            &[("h", num("sig6", &json!(h)))],
        ));
    }
    readings.push(p("gageGuidelines"));
    if meta["method"] == "xbarR" {
        readings.push(p("gageXbarRNote"));
    }
    if nested {
        readings.push(p("gageNestedNote"));
    }
    // The charts: the components of variation, the R and Xbar charts by operator, and the means.
    let wanted = ["gage", "repeatability", "reproducibility", "part"];
    let picked: Vec<&Value> = wanted.iter().filter_map(|source| rows.iter().find(|row| row["source"] == *source)).collect();
    let mut series =
        vec![json!({ "name": p("gageContribution"), "values": picked.iter().map(|row| row["contribution"].clone()).collect::<Vec<_>>() })];
    series
        .push(json!({ "name": p("gageStudyPercent"), "values": picked.iter().map(|row| row["studyPercent"].clone()).collect::<Vec<_>>() }));
    if tolerance {
        series.push(json!({ "name": p("gageTolerancePercent"), "values": picked.iter().map(|row| row["tolerancePercent"].clone()).collect::<Vec<_>>() }));
    }
    let categories: Vec<Value> = picked
        .iter()
        .map(|row| {
            p(match row["source"].as_str().unwrap_or_default() {
                "gage" => "gageBarGage",
                "repeatability" => "gageBarRepeat",
                "reproducibility" => "gageBarReprod",
                _ => "gageBarPart",
            })
        })
        .collect();
    let bars = json!({ "title": p("gageComponentsTitle"), "yTitle": p("gagePercent"), "categories": categories, "series": series });
    let label = |j: usize, i: usize| if operators.is_empty() { parts[i].clone() } else { format!("{} · {}", operators[j], parts[i]) };
    let labels: Vec<String> = if nested {
        // Each operator's own parts, in the order the parts list them.
        let mut next = 0;
        counts
            .iter()
            .enumerate()
            .flat_map(|(j, &count)| {
                let start = next;
                next += count;
                (start..start + count).map(move |i| (j, i))
            })
            .map(|(j, i)| label(j, i))
            .collect()
    } else {
        (0..b).flat_map(|j| (0..a).map(move |i| (j, i))).map(|(j, i)| label(j, i)).collect()
    };
    let flat =
        |key: &str| -> Option<Vec<Value>> { Some(charts[key].as_array()?.iter().filter_map(Value::as_array).flatten().cloned().collect()) };
    let (ranges, means) = (flat("ranges")?, flat("means")?);
    let width = labels.len();
    if ranges.len() != width || means.len() != width {
        return None;
    }
    let by = if operators.is_empty() { p("gagePartAxis") } else { p("gageOperatorPartAxis") };
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let r_chart = json!({
        "title": p("gageRChartTitle"),
        "xTitle": by,
        "yTitle": p("gageRange"),
        "labels": labels,
        "points": ranges,
        "center": charts["rBar"],
        "lower": vec![charts["rLower"].clone(); width],
        "upper": vec![charts["rUpper"].clone(); width],
        "key": p("gageRKey"),
        "lines": control_lines("gageRBar"),
    });
    let x_chart = json!({
        "title": p("gageXChartTitle"),
        "xTitle": by,
        "yTitle": m("gageMeanOf", &[("name", measurement.clone())]),
        "labels": labels,
        "points": means,
        "center": charts["grand"],
        "lower": vec![charts["xLower"].clone(); width],
        "upper": vec![charts["xUpper"].clone(); width],
        "key": p("gageXKey"),
        "lines": control_lines("gageXBar"),
    });
    let part_name = json!(meta["part"].as_str().unwrap_or_default());
    let part_source = source_name("part", &meta);
    let mut panels = vec![json!({
        "title": m("gageByName", &[("name", part_source.clone())]),
        "xTitle": if nested { by.clone() } else { m("anomName", &[("name", part_name.clone())]) },
        "labels": if nested { json!(labels) } else { json!(parts) },
        "series": [{ "name": null, "values": charts["partMeans"] }],
    })];
    if nested {
        let operator_name = json!(meta["operator"].as_str().unwrap_or_default());
        panels.push(json!({
            "title": m("gageByName", &[("name", operator_name.clone())]),
            "xTitle": m("anomName", &[("name", operator_name)]),
            "labels": operators,
            "series": [{ "name": null, "values": charts["operatorMeans"] }],
        }));
    } else if !operators.is_empty() {
        let operator_name = json!(meta["operator"].as_str().unwrap_or_default());
        panels.push(json!({
            "title": m("gageByName", &[("name", operator_name.clone())]),
            "xTitle": m("anomName", &[("name", operator_name.clone())]),
            "labels": operators,
            "series": [{ "name": null, "values": charts["operatorMeans"] }],
        }));
        let lines: Vec<Value> =
            operators.iter().zip(charts["means"].as_array()?).map(|(name, values)| json!({ "name": name, "values": values })).collect();
        panels.push(json!({
            "title": m("gageBy", &[("a", part_name.clone()), ("b", operator_name)]),
            "xTitle": m("anomName", &[("name", part_name)]),
            "labels": parts,
            "series": lines,
        }));
    }
    let plot = json!({
        "title": m("gageMeansTitle", &[("name", measurement.clone())]),
        "yTitle": m("gageMeanOf", &[("name", measurement)]),
        "reference": value["mean"],
        "panels": panels,
    });
    let (plain, details) = crate::views::plain::gage::crossed_story(&meta, &value);
    let terms = [
        ("gageRepeatability", if nested { "glossaryGageRepeatabilityNested" } else { "glossaryGageRepeatability" }),
        ("gageReproducibility", if nested { "glossaryGageReproducibilityNested" } else { "glossaryGageReproducibility" }),
        ("gageStudyPercent", "glossaryGageStudy"),
        ("gageTolerancePercent", "glossaryGageTolerance"),
        ("gageNdcTerm", "glossaryGageNdc"),
    ];
    let terms: Vec<(&str, &str)> = terms.into_iter().filter(|(term, _)| tolerance || *term != "gageTolerancePercent").collect();
    let result = json!({
        "kind": "test",
        "command": if nested { "stat.quality.gage.nested" } else { "stat.quality.gage.crossed" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": [r_chart, x_chart],
        "plots": [plot],
        "bars": [bars],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
