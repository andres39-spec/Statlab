//! Stat › Equivalence Tests: 1-sample, 2-sample, paired and 2×2 crossover. The Show-code Python
//! computes each step as the Rust engine does (statlab-engine's `equivalence.rs`): TOST, the two
//! one-sided t tests, with SciPy's t distribution, Berger and Hsu's interval for equivalence, and
//! for a ratio of means Fieller's bounds by SciPy's brentq. Also the same data for the engine, and
//! the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::python_parts::MOMENTS_CODE;
use super::tables::{engine_factor, factor, python_factor};
use super::{Built, Natural, PythonScript, fill, json_texts, py_bool, values_of};

/// The settings of the four tests as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct EquivalenceSettings {
    /// The command's name after `stat.equivalence.`: `one-sample`, `two-sample`, `paired` or
    /// `crossover`.
    pub test: String,
    /// The 1-sample's column.
    pub column: Option<usize>,
    /// The test and reference columns of a 2-sample or paired test.
    pub test_column: Option<usize>,
    pub reference: Option<usize>,
    /// A summary instead of columns: `{n, mean, stdev}` (1-sample), or `{test, reference}` of
    /// those (2-sample).
    pub summary: Option<Value>,
    /// The 1-sample's target, and whether its limits are multiples of it.
    pub target: f64,
    pub multiply: bool,
    /// `difference`, `ratio` or `log` (ratio by log transformation).
    pub form: String,
    /// 2-sample: whether the variances are assumed equal.
    pub pooled: bool,
    /// The crossover's columns and its test treatment's value.
    pub response: Option<usize>,
    pub subject: Option<usize>,
    pub period: Option<usize>,
    pub treatment: Option<usize>,
    pub test_level: String,
    /// `between`, `greater` or `less`, and the limits it needs.
    pub hypothesis: String,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub level: f64,
}

fn title(test: &str) -> &'static str {
    match test {
        "one-sample" => "Equivalence test for one sample",
        "two-sample" => "Equivalence test for two samples",
        "paired" => "Equivalence test for paired data",
        _ => "Equivalence test for a 2x2 crossover",
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import optimize, stats

nan = float("nan")
"#;

const PARTS: &str = r#"
${MOMENTS_CODE}

def present(values):
    """A column's values without the missing ones (nan), and how many were missing."""
    x = np.array(values, dtype=float)
    return x[~np.isnan(x)], int(np.isnan(x).sum())


def statistics(data, missing):
    """N, N* (None where not counted), the mean, the standard deviation and its standard error."""
    mean, sd = mean_sd(data)
    n = np.float64(data.size)
    return {"N": n, "N*": missing, "Mean": mean, "StDev": sd, "SE Mean": sd / np.sqrt(n)}


def logs(data):
    """The logarithms, which a ratio by log transformation tests; every value must be above 0."""
    if np.any(data <= 0) or np.any(np.isinf(data)):
        raise ValueError("A ratio by log transformation needs every value above 0.")
    return np.log(data)


def t_sf(t, df):
    return nan if math.isnan(t) or math.isnan(df) else float(stats.t.sf(t, df))


def t_cdf(t, df):
    return nan if math.isnan(t) or math.isnan(df) else float(stats.t.cdf(t, df))


def check_limits(ratio):
    """The limits the hypothesis needs, checked; the other is None."""
    global lower, upper
    if not 0.5 < level < 1:
        raise ValueError("The confidence level must be between 50% and 100%.")
    lower = None if hypothesis == "less" else lower
    upper = None if hypothesis == "greater" else upper
    needed = {"between": lower is not None and upper is not None, "greater": lower is not None, "less": upper is not None}[hypothesis]
    given = [v for v in (lower, upper) if v is not None]
    if not needed or any(not math.isfinite(v) for v in given):
        raise ValueError("The hypothesis needs its equivalence limits.")
    if lower is not None and upper is not None and lower >= upper:
        raise ValueError("The lower limit must be below the upper limit.")
    if ratio and any(v <= 0 for v in given):
        raise ValueError("The limits of a ratio must be above 0.")


def intervals(tests, d_l, d_u, one):
    """The larger p-value, and Berger and Hsu's interval [min(C, D_L), max(C, D_U)] for
    equivalence, C being `one` (0, or 1 for a ratio) or the nearer limit when the limits do not
    hold it; "between" also gives the 100(1 - 2α)% interval [D_L, D_U], a one-sided hypothesis its
    one bound."""
    ps = [test["p"] for test in tests]
    p = nan if any(math.isnan(v) for v in ps) else max(ps)
    found = {"tests": tests, "p": p, "lower": None, "upper": None, "lower2": None, "upper2": None}
    if hypothesis == "between":
        c = min(max(one, lower), upper)
        found.update(lower=nan if math.isnan(d_l) else min(c, d_l), upper=nan if math.isnan(d_u) else max(c, d_u), lower2=d_l, upper2=d_u)
    elif hypothesis == "greater":
        found["lower"] = d_l
    else:
        found["upper"] = d_u
    return found


def tost(d, se, df, log):
    """TOST of a difference d with standard error se and df degrees of freedom: the lower test of
    H0: D <= lower and the upper of H0: D >= upper. With `log`, d is a log ratio, the limits are
    ratios, and the bounds are given back as ratios."""
    enough = se > 0 and math.isfinite(se) and df > 0
    scale = (lambda v: float(np.log(v))) if log else (lambda v: v)
    back = (lambda v: float(np.exp(v))) if log else (lambda v: float(v))
    tests = []
    if lower is not None:
        t = float((d - scale(lower)) / se) if enough else nan
        tests.append({"limit": lower, "t": t, "df": df, "p": t_sf(t, df)})
    if upper is not None:
        t = float((d - scale(upper)) / se) if enough else nan
        tests.append({"limit": upper, "t": t, "df": df, "p": t_cdf(t, df)})
    half = stats.t.ppf(1 - alpha, df) * se if enough else nan
    return intervals(tests, back(d - half), back(d + half), 1.0 if log else 0.0)


def root(f, a, b):
    """Brent's method with SciPy's default relative tolerance."""
    try:
        return optimize.brentq(f, a, b, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=200)
    except (ValueError, RuntimeError):
        return nan


def fieller(t_of, df_of, estimate):
    """TOST of a ratio of positive means by Fieller's method: t_of(r) is the t of
    mean(test) - r*mean(reference), df_of(r) its degrees of freedom. The lower bound is the r in
    (0, estimate) where the lower one-sided test just rejects at α (none if it rejects at no r above
    0); the upper, the r past the estimate where the upper test just does, searched by doubling
    (none where the reference mean is too uncertain for one)."""
    tests = []
    if lower is not None:
        t, df = t_of(lower), df_of(lower)
        tests.append({"limit": lower, "t": t, "df": df, "p": t_sf(t, df)})
    if upper is not None:
        t, df = t_of(upper), df_of(upper)
        tests.append({"limit": upper, "t": t, "df": df, "p": t_cdf(t, df)})
    q = lambda r: stats.t.ppf(1 - alpha, df_of(r))
    below = lambda r: t_of(r) - q(r)
    above = lambda r: t_of(r) + q(r)
    usable = math.isfinite(estimate) and estimate > 0 and not math.isnan(below(0.0))
    d_l = root(below, 0.0, estimate) if usable and below(0.0) > 0 else nan
    d_u = nan
    if usable:
        high = estimate
        for _ in range(64):
            high *= 2
            if above(high) < 0:
                d_u = root(above, estimate, high)
                break
    return intervals(tests, d_l, d_u, 1.0)


def welch_df(se_a, se_b, na, nb):
    """Welch's degrees of freedom from the two standard errors, by each one's share of the variance
    of the difference, (se_i/se)**2, so that no variance is squared."""
    se = np.float64(math.hypot(se_a, se_b))
    r, q = (se_a / se) ** 2, (se_b / se) ** 2
    return 1 / (r * r / (na - 1) + q * q / (nb - 1))


def output(samples, estimate, se, df, found):
    result = {"samples": samples, "estimate": estimate, "se": se, "df": df, "pooled": None, "lowerLimit": lower, "upperLimit": upper}
    result.update(found)
    result.update(missing=None, sequences=None, period=None, carryover=None, dropped=None)
    return result
"#;

const ONE_SAMPLE: &str = r#"
alpha = 1 - level
check_limits(False)
if not math.isfinite(target):
    raise ValueError("The target must be a number.")
if multiply:
    if target <= 0:
        raise ValueError("Limits as multiples of the target need a target above 0.")
    lower = None if lower is None else lower * target
    upper = None if upper is None else upper * target
with np.errstate(divide="ignore", invalid="ignore"):
    if summary is None:
        data, missing = present(values)
        sample = statistics(data, missing)
        d = mean_sd(data - target)[0]
    else:
        n, mean, sd = summary
        sample = {"N": np.float64(n), "N*": None, "Mean": mean, "StDev": sd, "SE Mean": sd / np.sqrt(np.float64(n))}
        d = mean - target
    df, se = sample["N"] - 1, sample["SE Mean"]
    result = output([sample], d, se, df, tost(d, se, df, False))

print(f"Mean - target {d:.6g}, SE {se:.6g}, DF {df:.0f}, P-value {result['p']:.4g}")
"#;

const TWO_SAMPLE: &str = r#"
alpha = 1 - level
check_limits(form != "difference")
with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
    if summaries is None:
        (data_a, missing_a), (data_b, missing_b) = present(test), present(reference)
        shown_a, shown_b = statistics(data_a, missing_a), statistics(data_b, missing_b)
    else:
        shown_a, shown_b = ({"N": np.float64(n), "N*": None, "Mean": mean, "StDev": sd, "SE Mean": sd / np.sqrt(np.float64(n))}
                            for n, mean, sd in summaries)
    if form == "log":
        if summaries is not None:
            raise ValueError("A ratio by log transformation needs the data, not their summary.")
        # The data's own statistics are shown; the test works on their logarithms.
        a, b = statistics(logs(data_a), None), statistics(logs(data_b), None)
    else:
        a, b = shown_a, shown_b
    # Standard errors and the pooled standard deviation by hypot, so that no standard deviation is
    # squared: squares past 1e154 overflow, and below 1e-162 underflow.
    se_a, se_b = a["StDev"] / np.sqrt(a["N"]), b["StDev"] / np.sqrt(b["N"])
    df_pooled = a["N"] + b["N"] - 2
    term = lambda s: np.sqrt(s["N"] - 1) * s["StDev"] if s["N"] > 1 else 0.0
    sp = float(math.hypot(term(a), term(b)) / np.sqrt(df_pooled)) if pooled else None
    enough = a["N"] >= 2 and b["N"] >= 2
    if form == "ratio":
        if not (a["Mean"] > 0 and b["Mean"] > 0):
            raise ValueError("A ratio needs both means above 0.")
        estimate = a["Mean"] / b["Mean"]

        def t_of(r):
            se = sp * np.sqrt(1 / a["N"] + r * r / b["N"]) if pooled else math.hypot(se_a, r * se_b)
            return float((a["Mean"] - r * b["Mean"]) / se) if enough and se > 0 else nan

        df_of = (lambda r: df_pooled) if pooled else (lambda r: welch_df(se_a, r * se_b, a["N"], b["N"]))
        result = output([shown_a, shown_b], estimate, None, df_pooled if pooled else None, fieller(t_of, df_of, estimate))
    else:
        d = a["Mean"] - b["Mean"]
        if pooled:
            se, df = sp * np.sqrt(1 / a["N"] + 1 / b["N"]), df_pooled
        else:
            se, df = math.hypot(se_a, se_b), welch_df(se_a, se_b, a["N"], b["N"])
        se = float(se) if enough else nan
        log = form == "log"
        result = output([shown_a, shown_b], float(np.exp(d)) if log else d, se, df, tost(d, se, df, log))
    result["pooled"] = sp

print(f"{names[0]} against {names[1]}: estimate {result['estimate']:.6g}, P-value {result['p']:.4g}")
"#;

const PAIRED: &str = r#"
alpha = 1 - level
check_limits(form != "difference")


def pairs(first, second):
    """The rows where both columns have a value, and how many rows were left out."""
    rows = max(len(first), len(second))
    x = np.array(first + [nan] * (rows - len(first)), dtype=float)
    y = np.array(second + [nan] * (rows - len(second)), dtype=float)
    both = ~np.isnan(x) & ~np.isnan(y)
    return x[both], y[both], rows - int(both.sum())


with np.errstate(divide="ignore", invalid="ignore", over="ignore"):
    x, y, missing = pairs(test, reference)
    shown_t, shown_r = statistics(x, None), statistics(y, None)
    n = np.float64(x.size)
    df = n - 1
    if form == "ratio":
        if not (shown_t["Mean"] > 0 and shown_r["Mean"] > 0):
            raise ValueError("A ratio needs both means above 0.")
        estimate = shown_t["Mean"] / shown_r["Mean"]

        def t_of(r):
            mean, sd = mean_sd(x - r * y)
            se = sd / np.sqrt(n)
            return float(mean / se) if n >= 2 and se > 0 else nan

        differences = statistics(x - y, None)
        result = output([shown_t, shown_r, differences], estimate, None, df, fieller(t_of, lambda r: df, estimate))
    else:
        log = form == "log"
        d = statistics(logs(x) - logs(y) if log else x - y, None)
        # Differences the same in decimal (1.1 - 1.0 and 2.2 - 2.1) part in binary by a few units in
        # the last place of the values; a spread no larger than that is rounding, not variation.
        scale = max(np.abs(x).max(initial=0.0), np.abs(y).max(initial=0.0))
        if not log and d["StDev"] <= 4 * np.finfo(float).eps * scale:
            d["StDev"] = d["SE Mean"] = 0.0
        se = d["SE Mean"] if n >= 2 else nan
        result = output([shown_t, shown_r, d], float(np.exp(d["Mean"])) if log else d["Mean"], se, df, tost(d["Mean"], se, df, log))
    result["missing"] = missing

print(f"{names[0]} against {names[1]}: estimate {result['estimate']:.6g}, P-value {result['p']:.4g}")
"#;

const CROSSOVER: &str = r#"
alpha = 1 - level
check_limits(form == "log")
if form == "ratio":
    raise ValueError("A crossover tests a difference or a ratio by log transformation.")
if len(periods) != 2 or len(treatments) != 2 or test_treatment >= 2:
    raise ValueError("A 2x2 crossover needs a period column with two values and a treatment column with two.")
log = form == "log"

# Each subject's (treatment, value) in each period.
cells = [[None, None] for _ in subjects]
lost = 0
for i in range(max(len(response), len(subject_of), len(period_of), len(treatment_of))):
    value = response[i] if i < len(response) and not math.isnan(response[i]) else None
    s, p, t = (of[i] if i < len(of) else None for of in (subject_of, period_of, treatment_of))
    if value is None or s is None or p is None or t is None:
        lost += 1
        continue
    if math.isinf(value) or (log and value <= 0):
        raise ValueError("A ratio by log transformation needs every value above 0." if log else "Every value must be finite.")
    if cells[s][p] is not None:
        raise ValueError("Each subject may have only one value in each period.")
    cells[s][p] = (t, value)

f = (lambda y: math.log(y)) if log else (lambda y: y)
# Reference first (0) and test first (1): each subject's half difference and total.
pd, totals, dropped = [[], []], [[], []], 0
for first, second in cells:
    if first is not None and second is not None:
        (t1, y1), (t2, y2) = first, second
        if t1 == t2:
            raise ValueError("Each subject must receive both treatments, one in each period.")
        sequence = int(t1 == test_treatment)
        pd[sequence].append((f(y1) - f(y2)) / 2)
        totals[sequence].append(f(y1) + f(y2))
    elif first is not None or second is not None:
        dropped += 1
n1, n2 = len(pd[0]), len(pd[1])
if n1 == 0 or n2 == 0 or n1 + n2 < 3:
    raise ValueError("A crossover needs subjects in both sequences, and at least three in all.")
with np.errstate(divide="ignore", invalid="ignore"):
    sequences = [statistics(np.array(pd[0]), None), statistics(np.array(pd[1]), None)]
    df = float(n1 + n2 - 2)
    root_n = math.sqrt(1 / n1 + 1 / n2)
    def root_squares(sets):
        """√(Σ(v − mean)²/df) over sets of values with their means, in one compensated sum;
        deviations past 2**128 or below 2**-128 in size are squared in units of a power of two."""
        d = [float(v - mean) for values, mean in sets for v in values]
        largest = max((abs(x) for x in d if math.isfinite(x)), default=0.0)
        k = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
        return math.ldexp(math.sqrt(math.fsum(math.ldexp(x, k) * math.ldexp(x, k) for x in d) / df), -k)

    s_pd = root_squares([(pd[0], sequences[0]["Mean"]), (pd[1], sequences[1]["Mean"])])
    se = s_pd * root_n
    d = sequences[1]["Mean"] - sequences[0]["Mean"]
    result = output([], math.exp(d) if log else d, se, df, tost(d, se, df, log))


    def effect(estimate, se):
        """A two-sided t test of an estimate."""
        t = estimate / se if se > 0 and math.isfinite(se) else nan
        return {"estimate": estimate, "se": se, "t": t, "df": df, "p": nan if math.isnan(t) else float(2 * stats.t.sf(abs(t), df))}


    a, b = mean_sd(np.array(totals[0]))[0], mean_sd(np.array(totals[1]))[0]
    s_total = root_squares([(totals[0], a), (totals[1], b)])
    result.update(pooled=s_pd, period=effect(-(sequences[0]["Mean"] + sequences[1]["Mean"]), se),
                  carryover=effect(a - b, s_total * root_n), sequences=sequences, missing=lost, dropped=dropped)

print(f"T - R estimate {result['estimate']:.6g}, P-value {result['p']:.4g}; period {result['period']['estimate']:.6g}, "
      f"carryover P-value {result['carryover']['p']:.4g}")
"#;

fn py_number(value: Option<f64>) -> String {
    value.filter(|v| v.is_finite()).map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn needed(column: Option<usize>) -> Result<usize, String> {
    column.ok_or_else(|| "The command needs its columns.".to_owned())
}

/// A summary's field, or NaN.
fn field(summary: &Value, key: &str) -> f64 {
    summary.get(key).and_then(Value::as_f64).unwrap_or(f64::NAN)
}

/// A summary as the Python's `(n, mean, sd)` and the engine's sample.
fn summary_sample(summary: &Value) -> (String, Value) {
    let (n, mean, sd) = (field(summary, "n"), field(summary, "mean"), field(summary, "stdev"));
    let python = format!("({}, {}, {})", js::number_to_string(n), js::number_to_string(mean), js::number_to_string(sd));
    (python, json!({ "n": n, "mean": mean, "stdev": sd }))
}

/// The settings every test shares, as the Python starts with them.
fn shared(settings: &EquivalenceSettings) -> String {
    format!(
        "\n# The hypothesis (\"between\" the limits, \"greater\" than the lower or \"less\" than the upper),\n# the equivalence limits (None where not needed) and the confidence level.\nhypothesis = \"{}\"\nlower = {}\nupper = {}\nlevel = {}\n",
        settings.hypothesis,
        py_number(settings.lower),
        py_number(settings.upper),
        js::number_to_string(settings.level)
    )
}

/// An equivalence test: its Python, its meta and the engine's input.
pub fn equivalence_script(
    worksheet: &Worksheet,
    settings: &EquivalenceSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let test = settings.test.as_str();
    let mut code = fill(HEADER, &[("title", title(test))]);
    code.push_str(&fill(PARTS, &[("MOMENTS_CODE", MOMENTS_CODE)]));
    code.push_str(&shared(settings));
    let summary = settings.summary.as_ref().filter(|summary| !summary.is_null());
    let mut input = json!({
        "hypothesis": settings.hypothesis, "lower": settings.lower, "upper": settings.upper, "level": settings.level,
    });
    let mut meta = json!({
        "test": test,
        "summarized": summary.is_some(),
        "form": settings.form,
        "hypothesis": settings.hypothesis,
        "lower": settings.lower,
        "upper": settings.upper,
        "level": settings.level,
    });
    match test {
        "one-sample" => {
            let (name, python, sample, decimals) = match summary {
                Some(summary) => {
                    let (python, sample) = summary_sample(summary);
                    let cells = [Some(statlab_data::worksheet::Value::Number(field(summary, "mean")))];
                    (None, format!("values = None\nsummary = {python}"), sample, data_decimals(cells.iter()))
                }
                None => {
                    let column = needed(settings.column)?;
                    let values = values_of(worksheet, column);
                    (
                        Some(variable_name(worksheet, column)),
                        format!("summary = None\nvalues = [\n{}\n]", python_values(values)),
                        json!({ "values": engine_values(values) }),
                        data_decimals(values.iter()),
                    )
                }
            };
            code.push_str(&format!(
                "\n# The target, and whether the limits are multiples of it.\ntarget = {}\nmultiply = {}\n\n# The sample's values (nan marks a missing value), or its n, mean and standard deviation.\n{python}\n",
                js::number_to_string(settings.target),
                py_bool(settings.multiply)
            ));
            code.push_str(ONE_SAMPLE);
            input["sample"] = sample;
            input["target"] = json!(settings.target);
            input["multiply"] = json!(settings.multiply);
            meta["names"] = json!(name.into_iter().collect::<Vec<_>>());
            meta["decimals"] = json!(decimals);
            meta["target"] = json!(settings.target);
            meta["multiply"] = json!(settings.multiply);
        }
        "two-sample" | "paired" => {
            let paired = test == "paired";
            let (names, decimals) = match summary.filter(|_| !paired) {
                Some(summary) => {
                    let (a, sample_a) = summary_sample(&summary["test"]);
                    let (b, sample_b) = summary_sample(&summary["reference"]);
                    code.push_str(&format!(
                        "\n# The test and reference samples' n, mean and standard deviation, as summarized.\nnames = [\"Test\", \"Reference\"]\ntest = reference = None\nsummaries = [{a}, {b}]\n"
                    ));
                    input["test"] = sample_a;
                    input["reference"] = sample_b;
                    let cells: Vec<_> = [field(&summary["test"], "mean"), field(&summary["reference"], "mean")]
                        .into_iter()
                        .map(|mean| Some(statlab_data::worksheet::Value::Number(mean)))
                        .collect();
                    (Vec::new(), data_decimals(cells.iter()))
                }
                None => {
                    let (a, b) = (needed(settings.test_column)?, needed(settings.reference)?);
                    let names = vec![variable_name(worksheet, a), variable_name(worksheet, b)];
                    let (x, y) = (values_of(worksheet, a), values_of(worksheet, b));
                    code.push_str(&format!(
                        "\n# The test and reference columns{} (nan marks a missing value).\nnames = {}\ntest = [\n{}\n]\nreference = [\n{}\n]\n{}",
                        if paired { ", row by row" } else { "" },
                        json_texts(&names),
                        python_values(x),
                        python_values(y),
                        if paired { "" } else { "summaries = None\n" }
                    ));
                    if paired {
                        input["test"] = json!(engine_values(x));
                        input["reference"] = json!(engine_values(y));
                    } else {
                        input["test"] = json!({ "values": engine_values(x) });
                        input["reference"] = json!({ "values": engine_values(y) });
                    }
                    (names, data_decimals(x.iter().chain(y)))
                }
            };
            code.push_str(&format!(
                "\n# What is tested: \"difference\" (test - reference), \"ratio\" (test/reference, Fieller's) or \"log\"\n# (the ratio by log transformation){}.\nform = \"{}\"\n",
                if paired { "" } else { "; and whether the variances are assumed equal" },
                settings.form
            ));
            input["form"] = json!(settings.form);
            if paired {
                code.push_str(PAIRED);
            } else {
                code.push_str(&format!("pooled = {}\n", py_bool(settings.pooled)));
                code.push_str(TWO_SAMPLE);
                input["pooled"] = json!(settings.pooled);
                meta["pooled"] = json!(settings.pooled);
            }
            meta["names"] = json!(names);
            meta["decimals"] = json!(decimals);
        }
        "crossover" => {
            let response = needed(settings.response)?;
            let subject = factor(worksheet, needed(settings.subject)?, regional, natural)?;
            let period = factor(worksheet, needed(settings.period)?, regional, natural)?;
            let treatment = factor(worksheet, needed(settings.treatment)?, regional, natural)?;
            let test_index = treatment
                .labels
                .iter()
                .position(|label| *label == settings.test_level)
                .ok_or_else(|| format!("The treatment column has no value {}.", settings.test_level))?;
            let values = values_of(worksheet, response);
            let ((subjects, subject_of), (periods, period_of), (treatments, treatment_of)) =
                (python_factor(&subject), python_factor(&period), python_factor(&treatment));
            code.push_str(&format!(
                "\n# What is tested: \"difference\" (test - reference) or \"log\" (the ratio by log transformation).\nform = \"{}\"\n\n# The response (nan marks a missing value); the subjects, periods and treatments, and each row's\n# by their places in those lists (None where the row has none); the test treatment's place.\nresponse = [\n{}\n]\nsubjects = {subjects}\nsubject_of = {subject_of}\nperiods = {periods}\nperiod_of = {period_of}\ntreatments = {treatments}\ntreatment_of = {treatment_of}\ntest_treatment = {test_index}\n",
                settings.form,
                python_values(values)
            ));
            code.push_str(CROSSOVER);
            input["response"] = json!(engine_values(values));
            input["subject"] = engine_factor(&subject);
            input["period"] = engine_factor(&period);
            input["treatment"] = engine_factor(&treatment);
            input["test"] = json!(test_index);
            input["form"] = json!(settings.form);
            meta["response"] = json!(variable_name(worksheet, response));
            meta["periods"] = json!(period.labels);
            // The reference treatment's label, then the test's.
            let reference = treatment.labels.iter().enumerate().find(|(index, _)| *index != test_index).map(|(_, label)| label.clone());
            meta["treatments"] = json!([reference, settings.test_level]);
            meta["decimals"] = json!(data_decimals(values.iter()));
        }
        _ => return Err(format!("There is no equivalence test {test}.")),
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The alpha of a level, as the reading shows it.
fn alpha(level: f64) -> Value {
    json!(js::number(&js::to_precision(1.0 - level, 12)))
}

/// A p-value with as many digits as tell it from α.
fn p_value(value: &Value, alpha: f64) -> Value {
    let digits = value.as_f64().map_or(3, |pv| crate::views::p_digits(pv, alpha));
    num(&format!("sig{digits}"), value)
}

/// An Equivalence test result, from the engine's output and the builder's meta.
pub fn read_equivalence(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let test = meta["test"].as_str()?;
    let level = meta["level"].as_f64()?;
    let a = 1.0 - level;
    let hypothesis = meta["hypothesis"].as_str()?;
    let form = meta["form"].as_str().unwrap_or("difference");
    let ratio = form != "difference" && test != "one-sample";
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    let names: Vec<Value> = meta["names"].as_array().map(|names| names.iter().map(|name| json!(name)).collect()).unwrap_or_default();
    let name = |index: usize, fallback: &str| names.get(index).cloned().unwrap_or_else(|| p(fallback));
    let treatments = meta["treatments"].as_array().cloned().unwrap_or_default();

    // What is tested.
    let symbol = match (test, ratio) {
        ("one-sample", _) => m("eqSymbolOne", &[("target", num("number", &meta["target"]))]),
        (_, false) => p("eqSymbolDifference"),
        (_, true) => p("eqSymbolRatio"),
    };
    let estimate_format = if ratio { "fixed4" } else { "stat" };

    // The data.
    let statistic_heads = |first: Value, missing: bool| {
        let mut heads = vec![(first, "text"), (p("testN"), "count")];
        if missing {
            heads.push((p("npMissing"), "count"));
        }
        heads.extend([(p("statMean"), "data"), (p("testStDev"), "stat"), (p("statSEMean"), "stat")]);
        heads
    };
    let statistic_row = |label: Value, sample: &Value, missing: bool| {
        let mut row = vec![label, sample["N"].clone()];
        if missing {
            row.push(sample["N*"].clone());
        }
        row.extend([sample["Mean"].clone(), sample["StDev"].clone(), sample["SE Mean"].clone()]);
        row
    };
    match test {
        "crossover" => {
            let sequences = value["sequences"].as_array()?;
            let (reference, tested) = (treatments.first()?.clone(), treatments.get(1)?.clone());
            let label = |first: &Value, second: &Value| m("eqSequence", &[("first", first.clone()), ("second", second.clone())]);
            tables.push(table(
                p("eqHalfDifferences"),
                &[(p("eqSequenceHead"), "text"), (p("testN"), "count"), (p("statMean"), "stat"), (p("testStDev"), "stat")],
                vec![
                    vec![
                        label(&reference, &tested),
                        sequences.first()?["N"].clone(),
                        sequences[0]["Mean"].clone(),
                        sequences[0]["StDev"].clone(),
                    ],
                    vec![
                        label(&tested, &reference),
                        sequences.get(1)?["N"].clone(),
                        sequences[1]["Mean"].clone(),
                        sequences[1]["StDev"].clone(),
                    ],
                ],
            ));
        }
        _ => {
            let samples = value["samples"].as_array()?;
            let missing = test != "paired";
            let mut rows = Vec::new();
            for (index, sample) in samples.iter().enumerate() {
                let label = match (test, index) {
                    ("one-sample", _) => name(0, "testSample"),
                    (_, 0) => names.first().cloned().unwrap_or_else(|| p("eqTest")),
                    (_, 1) => names.get(1).cloned().unwrap_or_else(|| p("eqReference")),
                    _ if form == "log" => p("eqLogDifference"),
                    _ => p("testDifference"),
                };
                rows.push(statistic_row(label, sample, missing));
            }
            tables.push(table(p("testStatistics"), &statistic_heads(p("testSample"), missing), rows));
        }
    }

    // The estimate and its intervals.
    let level_value = num("percent", &json!(level));
    let level2 = num("percent", &json!(1.0 - 2.0 * a));
    let ci_head = match hypothesis {
        "greater" => m("eqLowerHead", &[("level", level_value.clone())]),
        "less" => m("eqUpperHead", &[("level", level_value.clone())]),
        _ => m("eqCiHead", &[("level", level_value.clone())]),
    };
    let interval_format = if ratio { "interval:fixed4" } else { "interval:stat" };
    let mut heads = vec![
        (p("eqQuantity"), "text"),
        (p("testEstimate"), estimate_format),
        (p(if form == "log" && test != "one-sample" { "eqSeLog" } else { "eqSe" }), "stat"),
        (p("testDf"), "df"),
        (ci_head, interval_format),
    ];
    let mut row =
        vec![symbol.clone(), value["estimate"].clone(), value["se"].clone(), value["df"].clone(), json!([value["lower"], value["upper"]])];
    if hypothesis == "between" {
        heads.push((m("eqCi2Head", &[("level", level2.clone())]), interval_format));
        row.push(json!([value["lower2"], value["upper2"]]));
    }
    tables.push(table(p("testEstimation"), &heads, vec![row]));

    // The two one-sided tests.
    let tests = value["tests"].as_array()?;
    let mut rows = Vec::new();
    let mut tested = tests.iter();
    if hypothesis != "less" {
        let lower = tested.next()?;
        rows.push(vec![
            m("eqNullLower", &[("symbol", symbol.clone()), ("limit", num("sig6", &lower["limit"]))]),
            lower["df"].clone(),
            lower["t"].clone(),
            lower["p"].clone(),
        ]);
    }
    if hypothesis != "greater" {
        let upper = tested.next()?;
        rows.push(vec![
            m("eqNullUpper", &[("symbol", symbol.clone()), ("limit", num("sig6", &upper["limit"]))]),
            upper["df"].clone(),
            upper["t"].clone(),
            upper["p"].clone(),
        ]);
    }
    tables.push(table(
        p("testTest"),
        &[(p("eqNullHead"), "text"), (p("testDf"), "df"), (p("eqTValue"), "fixed3"), (p("testPValue"), "p")],
        rows,
    ));

    // The crossover's period effect and carryover.
    if test == "crossover" {
        let (period, carryover) = (&value["period"], &value["carryover"]);
        let (reference, tested_label) = (treatments.first()?.clone(), treatments.get(1)?.clone());
        let effect = |label: Value, effect: &Value| {
            vec![label, effect["estimate"].clone(), effect["se"].clone(), effect["df"].clone(), effect["t"].clone(), effect["p"].clone()]
        };
        tables.push(table(
            p("eqEffects"),
            &[
                (p("eqEffectHead"), "text"),
                (p("testEstimate"), "stat"),
                (p("eqSe"), "stat"),
                (p("testDf"), "df"),
                (p("eqTValue"), "fixed3"),
                (p("testPValue"), "p"),
            ],
            vec![
                effect(p("eqPeriodEffect"), period),
                effect(m("eqCarryover", &[("reference", reference), ("test", tested_label)]), carryover),
            ],
        ));
    }

    // The readings.
    let (lower, upper) = (&value["lowerLimit"], &value["upperLimit"]);
    let limit = |v: &Value| num("sig6", v);
    readings.push(match hypothesis {
        "greater" => m("eqHypothesesGreater", &[("symbol", symbol.clone()), ("lower", limit(lower))]),
        "less" => m("eqHypothesesLess", &[("symbol", symbol.clone()), ("upper", limit(upper))]),
        _ => m("eqHypothesesBetween", &[("symbol", symbol.clone()), ("lower", limit(lower)), ("upper", limit(upper))]),
    });
    let bound_format = if ratio { "fixed4" } else { "stat" };
    match value["p"].as_f64() {
        None => readings.push(p("testNoP")),
        Some(pv) => {
            let shown = pv < a;
            let mut values = vec![
                ("p", p_value(&value["p"], a)),
                ("alpha", num("number", &alpha(level))),
                ("symbol", symbol.clone()),
                ("level", level_value.clone()),
                ("ciLower", num(bound_format, &value["lower"])),
                ("ciUpper", num(bound_format, &value["upper"])),
            ];
            let key = match hypothesis {
                "greater" => {
                    values.push(("lower", limit(lower)));
                    if shown { "eqShownGreater" } else { "eqNotShownGreater" }
                }
                "less" => {
                    values.push(("upper", limit(upper)));
                    if shown { "eqShownLess" } else { "eqNotShownLess" }
                }
                _ => {
                    values.push(("lower", limit(lower)));
                    values.push(("upper", limit(upper)));
                    if shown { "eqShownBetween" } else { "eqNotShownBetween" }
                }
            };
            // A test at a limit with p above 1 − α puts the value past that limit (M4 review: it read
            // as "more data may settle it").
            let past = value["tests"].as_array().into_iter().flatten().find(|row| row["p"].as_f64().is_some_and(|pl| pl > 1.0 - a));
            match past {
                Some(row) if !shown => readings.push(m(
                    "eqBeyondLimit",
                    &[
                        ("p", p_value(&value["p"], a)),
                        ("alpha", num("number", &alpha(level))),
                        ("limit", limit(&row["limit"])),
                        ("pl", p_value(&row["p"], a)),
                        ("symbol", symbol.clone()),
                    ],
                )),
                _ => readings.push(m(key, &values)),
            }
        }
    }
    if test == "crossover" {
        let period = &value["period"];
        if let Some(pv) = period["p"].as_f64() {
            readings.push(m(
                if pv < a { "eqPeriodShown" } else { "eqPeriodNotShown" },
                &[("estimate", num("stat", &period["estimate"])), ("p", p_value(&period["p"], a))],
            ));
        }
        if let Some(pv) = value["carryover"]["p"].as_f64() {
            readings
                .push(m(if pv < a { "eqCarryoverShown" } else { "eqCarryoverNotShown" }, &[("p", p_value(&value["carryover"]["p"], a))]));
        }
        if let Some(dropped) = value["dropped"].as_u64().filter(|&k| k > 0) {
            readings.push(m("eqDropped", &[("k", json!(dropped.to_string()))]));
        }
    }
    if hypothesis == "between" {
        readings.push(m("eqTostNote", &[("level", level_value), ("level2", level2)]));
    } else {
        readings.push(p("eqOneSidedNote"));
    }
    if meta["multiply"].as_bool() == Some(true) {
        readings.push(m("eqMultiplied", &[("target", num("number", &meta["target"]))]));
    }
    match (test, form) {
        ("two-sample", _) if meta["pooled"].as_bool() == Some(true) => {
            readings.push(m("eqPooledNote", &[("sp", num("stat", &value["pooled"]))]));
        }
        ("two-sample", _) => readings.push(p("eqWelchNote")),
        _ => {}
    }
    match (test, form) {
        ("two-sample" | "paired", "ratio") => readings.push(p("eqRatioNote")),
        (_, "log") if test != "one-sample" => readings.push(p("eqLogNote")),
        _ => {}
    }
    if test == "crossover" {
        readings.push(p("eqCrossoverNote"));
    }

    let mut terms = vec![("eqTost", "glossaryEqTost"), ("eqLimitsTerm", "glossaryEqLimits"), ("eqCiTerm", "glossaryEqCi")];
    if ratio && form == "ratio" {
        terms.push(("eqFieller", "glossaryEqFieller"));
    }
    if test == "crossover" {
        terms.push(("eqPeriodEffect", "glossaryEqPeriod"));
        terms.push(("eqCarryoverTerm", "glossaryEqCarryover"));
    }
    terms.push(("testPValue", "glossaryTestP"));
    terms.push(("testDf", "glossaryTestDf"));
    let (plain, details) = crate::views::plain::equivalence::equivalence_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": format!("stat.equivalence.{test}"),
        "decimals": meta["decimals"].as_u64().unwrap_or(2),
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
