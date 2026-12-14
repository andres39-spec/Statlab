//! Stat › Basic Statistics › 1-sample Z, 1-sample t, 2-sample t and Paired t: the Show-code Python
//! that tests a mean or a difference of means with NumPy and SciPy, and the same data for the Rust
//! engine (statlab-engine's `means_tests.rs`). Data come from columns or as a summary.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::descriptive::{data_decimals, finite_or_null, python_values, variable_name};
use super::python_parts::MOMENTS_CODE;
use super::{Built, PythonScript, fill, json_texts, values_of};

/// A test's settings as the builder takes them: columns by index, or a summary (`{n, mean,
/// stdev}`, and for a 2-sample t `{first, second}` of those).
#[derive(Clone, Debug, PartialEq)]
pub struct MeansSettings {
    pub test: String,
    /// The samples of a 1-sample Z or t.
    pub columns: Vec<usize>,
    /// The two columns of a 2-sample or paired t.
    pub first: Option<usize>,
    pub second: Option<usize>,
    pub summary: Option<Value>,
    pub sigma: Option<f64>,
    pub hypothesized: Option<f64>,
    pub alternative: String,
    pub level: f64,
    pub pooled: bool,
    /// A 2-sample t's samples stacked in one column (`samples`), told apart by a column of groups:
    /// each group's name and values, in the groups' order, and the two columns.
    pub stacked: Option<Stacked>,
}

/// Both samples of a 2-sample t in one column, split by a column of two groups.
#[derive(Clone, Debug, PartialEq)]
pub struct Stacked {
    pub samples: usize,
    pub groups: usize,
    pub first: (String, Vec<CellValue>),
    pub second: (String, Vec<CellValue>),
}

/// The tests' names in the Python's first line.
fn title(test: &str) -> &'static str {
    match test {
        "one-z" => "1-sample Z",
        "one-t" => "1-sample t",
        "two-t" => "2-sample t",
        _ => "Paired t",
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import stats

nan = float("nan")
"#;

const PARTS: &str = r#"
${MOMENTS_CODE}

def described(values):
    """N, N*, the mean and the standard deviation of a column's values (nan marks a missing value),
    and the values."""
    x = np.array(values, dtype=float)
    data = x[~np.isnan(x)]
    mean, sd = mean_sd(data)
    return np.float64(data.size), x.size - data.size, mean, sd, data


def centered(data, mean):
    """The mean minus the hypothesized value: from the values, the mean of x − h, which is exact for
    x near h, so a mean a few units in the last place from h keeps its digits."""
    return mean - hypothesized if data is None else mean_sd(data - hypothesized)[0]


def p_value(dist, statistic, alternative):
    """The p-value of the statistic for the alternative hypothesis."""
    if math.isnan(statistic):
        return nan
    if alternative == "less":
        return dist.cdf(statistic)
    if alternative == "greater":
        return dist.sf(statistic)
    return 2 * dist.sf(abs(statistic))


def interval(dist, estimate, se, enough):
    """The confidence interval, or the one bound a one-sided alternative gives (None for no end)."""
    alpha = 1 - level
    if not enough:
        return (None if alternative == "less" else nan), (None if alternative == "greater" else nan)
    if alternative == "less":
        return None, estimate + dist.ppf(1 - alpha) * se
    if alternative == "greater":
        return estimate - dist.ppf(1 - alpha) * se, None
    half = dist.ppf(1 - alpha / 2) * se
    return estimate - half, estimate + half

"#;

const ONE_SAMPLE: &str = r#"
rows = []
with np.errstate(divide="ignore", invalid="ignore"):
    for n, missing, mean, sd, data in samples:
        if sigma is None:
            se, dist, df = sd / np.sqrt(n), stats.t(n - 1), n - 1
            enough = n >= 2 and se > 0 and math.isfinite(se)
        else:
            se, dist, df = sigma / np.sqrt(n), stats.norm, None
            enough = n >= 1 and se > 0 and math.isfinite(se)
        lower, upper = interval(dist, mean, se, enough)
        statistic = centered(data, mean) / se if enough and hypothesized is not None else nan
        rows.append({
            "N": n, "N*": missing, "Mean": mean, "StDev": sd, "SE Mean": se,
            "lower": lower, "upper": upper, "statistic": statistic, "df": df,
            "p": p_value(dist, statistic, alternative),
        })
result = {"samples": rows}

for name, row in zip(names, rows):
    shown = lambda v: "*" if v is None or math.isnan(v) else f"{v:.6g}"
    print(f"{name}: N {row['N']:.0f}, mean {shown(row['Mean'])}, {level * 100:.12g}% bounds ({shown(row['lower'])}, {shown(row['upper'])}), "
          f"{'Z' if sigma is not None else 'T'} {shown(row['statistic'])}, P-value {shown(row['p'])}")
"#;

const TWO_SAMPLE: &str = r#"
(n1, missing1, mean1, sd1, _), (n2, missing2, mean2, sd2, _) = first, second
with np.errstate(divide="ignore", invalid="ignore"):
    difference = mean1 - mean2
    # By hypot, so that no standard deviation is squared: squares past 1e154 overflow, and below
    # 1e-162 underflow.
    if pooled:
        df = n1 + n2 - 2
        sp = math.hypot(np.sqrt(n1 - 1) * sd1, np.sqrt(n2 - 1) * sd2) / np.sqrt(df)
        se = sp * np.sqrt(1 / n1 + 1 / n2)
    else:
        # Welch-Satterthwaite's degrees of freedom, not truncated, from each sample's share of the
        # variance of the difference.
        se1, se2 = sd1 / np.sqrt(n1), sd2 / np.sqrt(n2)
        se = math.hypot(se1, se2)
        r, q = (se1 / se) ** 2, (se2 / se) ** 2
        df = 1 / (r * r / (n1 - 1) + q * q / (n2 - 1))
        sp = None
    dist = stats.t(df)
    enough = n1 >= 2 and n2 >= 2 and se > 0 and math.isfinite(se)
    lower, upper = interval(dist, difference, se, enough)
    statistic = (difference - hypothesized) / se if enough else nan
    result = {
        "first": {"N": n1, "N*": missing1, "Mean": mean1, "StDev": sd1, "SE Mean": sd1 / np.sqrt(n1)},
        "second": {"N": n2, "N*": missing2, "Mean": mean2, "StDev": sd2, "SE Mean": sd2 / np.sqrt(n2)},
        "difference": difference, "pooled": sp, "SE": se, "lower": lower, "upper": upper,
        "statistic": statistic, "df": df, "p": p_value(dist, statistic, alternative),
    }

print(f"{names[0]} − {names[1]}: difference {difference:.6g}, T {statistic:.4f}, DF {df:.4g}, P-value {result['p']:.4g}")
"#;

const PAIRED_COLUMNS: &str = r#"
def pairs(first, second):
    """The rows where both columns have a value, and how many rows were left out."""
    rows = max(len(first), len(second))
    x = np.array(first + [nan] * (rows - len(first)), dtype=float)
    y = np.array(second + [nan] * (rows - len(second)), dtype=float)
    both = ~np.isnan(x) & ~np.isnan(y)
    return x[both], y[both], rows - int(both.sum())


def statistics_of(data):
    mean, sd = mean_sd(data)
    n = np.float64(data.size)
    return {"N": n, "Mean": mean, "StDev": sd, "SE Mean": sd / np.sqrt(n)}


with np.errstate(divide="ignore", invalid="ignore"):
    x, y, missing = pairs(first, second)
    first_statistics, second_statistics = statistics_of(x), statistics_of(y)
    differences = statistics_of(x - y)
    # Differences the same in decimal (1.1 − 1.0 and 2.2 − 2.1) part in binary by a few units in
    # the last place of the values; a standard deviation no larger than that is rounding, not
    # variation, so it is 0, and there is no test.
    scale = max(np.abs(x).max(initial=0.0), np.abs(y).max(initial=0.0))
    if differences["StDev"] <= 4 * np.finfo(float).eps * scale:
        differences["StDev"] = differences["SE Mean"] = 0.0
    shift = mean_sd((x - y) - hypothesized)[0]
"#;

const PAIRED_SUMMARY: &str = r#"
with np.errstate(divide="ignore", invalid="ignore"):
    first_statistics = second_statistics = missing = None
    differences = {"N": n, "Mean": mean, "StDev": sd, "SE Mean": sd / np.sqrt(n)}
    shift = mean - hypothesized
"#;

const PAIRED: &str = r#"
with np.errstate(divide="ignore", invalid="ignore"):
    n, mean, se = differences["N"], differences["Mean"], differences["SE Mean"]
    df = n - 1
    dist = stats.t(df)
    enough = n >= 2 and se > 0 and math.isfinite(se)
    lower, upper = interval(dist, mean, se, enough)
    statistic = shift / se if enough else nan
    result = {
        "first": first_statistics, "second": second_statistics, "difference": differences, "missing": missing,
        "lower": lower, "upper": upper, "statistic": statistic, "df": df, "p": p_value(dist, statistic, alternative),
    }

print(f"Mean difference {mean:.6g}, T {statistic:.4f}, DF {df:.0f}, P-value {result['p']:.4g}")
"#;

/// A number as Python reads it back exactly, or None.
fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// A summary's field, or nan.
fn field(summary: &Value, key: &str) -> f64 {
    summary.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A summary as the Python's tuple `(N, N*, mean, standard deviation, values)` (no values), and as
/// the engine's sample.
fn summary_sample(summary: &Value, with_stdev: bool) -> (String, Value) {
    let (n, mean) = (field(summary, "n"), field(summary, "mean"));
    let stdev = with_stdev.then(|| field(summary, "stdev"));
    let python = format!(
        "(np.float64({}), None, {}, {}, None)",
        js::number_to_string(n),
        js::number_to_string(mean),
        stdev.map_or("nan".to_owned(), js::number_to_string)
    );
    let engine = match stdev {
        Some(stdev) => json!({ "n": n, "mean": mean, "stdev": stdev }),
        None => json!({ "n": n, "mean": mean }),
    };
    (python, engine)
}

/// A column's values as a Python call of `described`, and as the engine's sample.
fn column_sample(worksheet: &Worksheet, column: usize) -> (String, Value) {
    values_sample(values_of(worksheet, column))
}

/// A sample from its values (a column's, or a group's of a stacked column).
fn values_sample(values: &[CellValue]) -> (String, Value) {
    let python = format!("described([\n{}\n    ])", python_values(values));
    (python, json!({ "values": values.iter().map(finite_or_null).collect::<Vec<_>>() }))
}

/// The settings every test shares, as the Python starts with them.
fn shared_settings(settings: &MeansSettings) -> String {
    let level = js::number_to_string(settings.level);
    let hypothesis = if settings.test.starts_with("one-") { "hypothesized mean (None for no test)" } else { "hypothesized difference" };
    format!(
        "# The {hypothesis}, the alternative (\"not-equal\", \"less\" or \"greater\") and the\n# confidence level.\nhypothesized = {}\nalternative = \"{}\"\nlevel = {level}\n",
        py_number(settings.hypothesized),
        settings.alternative
    )
}

/// The decimals to show means and intervals with: the data's, or for summarized data the
/// summary's means'.
fn decimals(worksheet: &Worksheet, columns: &[usize], summary: Option<&Value>) -> usize {
    match summary {
        Some(summary) => {
            let means = [&summary["mean"], &summary["first"]["mean"], &summary["second"]["mean"]];
            let cells: Vec<_> =
                means.iter().filter_map(|mean| mean.as_f64()).map(|mean| Some(statlab_data::worksheet::Value::Number(mean))).collect();
            data_decimals(cells.iter())
        }
        None => data_decimals(columns.iter().flat_map(|&column| values_of(worksheet, column).iter())),
    }
}

/// The run of a test of means: its Python, its meta and the engine's input.
pub fn means_test_script(worksheet: &Worksheet, settings: &MeansSettings) -> Built {
    let summary = settings.summary.as_ref();
    let mut code = fill(HEADER, &[("title", title(&settings.test))]);
    // The helpers first: the data below call `described`.
    code.push_str(&fill(PARTS, &[("MOMENTS_CODE", MOMENTS_CODE)]));
    let (names, input, used): (Vec<String>, Value, Vec<usize>) = match settings.test.as_str() {
        "one-z" | "one-t" => {
            let z = settings.test == "one-z";
            let (names, samples): (Vec<String>, Vec<(String, Value)>) = match summary {
                Some(summary) => (vec!["Sample".to_owned()], vec![summary_sample(summary, !z)]),
                None => settings.columns.iter().map(|&column| (variable_name(worksheet, column), column_sample(worksheet, column))).unzip(),
            };
            code.push_str(&format!(
                "\n# Each sample's N, N*, mean, standard deviation and values{}.\nnames = {}\nsamples = [\n{}\n]\n",
                if summary.is_some() { ", as summarized" } else { ", from its values" },
                json_texts(&names),
                samples.iter().map(|(python, _)| format!("    {python},")).collect::<Vec<_>>().join("\n")
            ));
            code.push_str(&format!("# The known standard deviation (None for a t test).\nsigma = {}\n", py_number(settings.sigma)));
            let mut input = json!({
                "samples": samples.into_iter().map(|(_, engine)| engine).collect::<Vec<_>>(),
                "hypothesized": settings.hypothesized,
                "alternative": settings.alternative,
                "level": settings.level,
            });
            if let Some(sigma) = settings.sigma {
                input["sigma"] = json!(sigma);
            }
            (names, input, settings.columns.clone())
        }
        "two-t" => {
            let (names, first, second, used) = match summary {
                Some(summary) => (
                    vec!["Sample 1".to_owned(), "Sample 2".to_owned()],
                    summary_sample(&summary["first"], true),
                    summary_sample(&summary["second"], true),
                    Vec::new(),
                ),
                None => match &settings.stacked {
                    Some(stacked) => (
                        vec![stacked.first.0.clone(), stacked.second.0.clone()],
                        values_sample(&stacked.first.1),
                        values_sample(&stacked.second.1),
                        vec![stacked.samples],
                    ),
                    None => {
                        let (a, b) = (settings.first.unwrap_or_default(), settings.second.unwrap_or_default());
                        (
                            vec![variable_name(worksheet, a), variable_name(worksheet, b)],
                            column_sample(worksheet, a),
                            column_sample(worksheet, b),
                            vec![a, b],
                        )
                    }
                },
            };
            if let Some(stacked) = &settings.stacked {
                code.push_str(&format!(
                    "\n# {}, split by the groups in {}.",
                    variable_name(worksheet, stacked.samples),
                    variable_name(worksheet, stacked.groups)
                ));
            }
            code.push_str(&format!(
                "\n# Each sample's N, N*, mean, standard deviation and values; the test is of the first mean minus the second.\nnames = {}\nfirst = {}\nsecond = {}\n# Whether the variances are assumed equal (the pooled standard deviation).\npooled = {}\n",
                json_texts(&names),
                first.0,
                second.0,
                super::py_bool(settings.pooled)
            ));
            let input = json!({
                "first": first.1, "second": second.1, "hypothesized": settings.hypothesized.unwrap_or(0.0),
                "alternative": settings.alternative, "level": settings.level, "pooled": settings.pooled,
            });
            (names, input, used)
        }
        _ => match summary {
            Some(summary) => {
                let (n, mean, sd) = (field(summary, "n"), field(summary, "mean"), field(summary, "stdev"));
                code.push_str(&format!(
                    "\n# The paired differences' number, mean and standard deviation, as summarized.\nnames = [\"Difference\"]\nn, mean, sd = np.float64({}), {}, {}\n",
                    js::number_to_string(n),
                    js::number_to_string(mean),
                    js::number_to_string(sd)
                ));
                let input = json!({
                    "summary": { "n": n, "mean": mean, "stdev": sd }, "hypothesized": settings.hypothesized.unwrap_or(0.0),
                    "alternative": settings.alternative, "level": settings.level,
                });
                (vec!["Difference".to_owned()], input, Vec::new())
            }
            None => {
                let (a, b) = (settings.first.unwrap_or_default(), settings.second.unwrap_or_default());
                let names = vec![variable_name(worksheet, a), variable_name(worksheet, b)];
                let (x, y) = (values_of(worksheet, a), values_of(worksheet, b));
                code.push_str(&format!(
                    "\n# The two columns, row by row; the test is of the first minus the second. nan marks a missing value.\nnames = {}\nfirst = [\n{}\n]\nsecond = [\n{}\n]\n",
                    json_texts(&names),
                    python_values(x),
                    python_values(y)
                ));
                let values = |v: &[statlab_data::worksheet::CellValue]| v.iter().map(finite_or_null).collect::<Vec<_>>();
                let input = json!({
                    "first": values(x), "second": values(y), "hypothesized": settings.hypothesized.unwrap_or(0.0),
                    "alternative": settings.alternative, "level": settings.level,
                });
                (names, input, vec![a, b])
            }
        },
    };
    code.push_str(&shared_settings(settings));
    match settings.test.as_str() {
        "one-z" | "one-t" => code.push_str(ONE_SAMPLE),
        "two-t" => code.push_str(TWO_SAMPLE),
        _ => {
            code.push_str(if summary.is_some() { PAIRED_SUMMARY } else { PAIRED_COLUMNS });
            code.push_str(PAIRED);
        }
    }
    let meta = json!({
        "test": settings.test,
        "names": names,
        "summarized": summary.is_some(),
        "decimals": decimals(worksheet, &used, summary),
        "hypothesized": settings.hypothesized,
        "alternative": settings.alternative,
        "level": settings.level,
        "sigma": settings.sigma,
        "pooled": settings.pooled,
    });
    let mut meta = meta;
    if let Some(stacked) = &settings.stacked {
        meta["response"] = json!(variable_name(worksheet, stacked.samples));
        meta["groups"] = json!(variable_name(worksheet, stacked.groups));
    }
    Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input }
}
