//! Stat › Resampling: the 1-sample bootstrap, the 2-sample bootstrap and the randomization test.
//! The Show-code Python draws every resample from `numpy.random.default_rng(seed)`, as the Rust
//! engine does draw for draw (statlab-core's `numpy_random.rs`), so it gives the engine's numbers:
//! each resample's statistic along a row of NumPy's draws, the percentile interval at the order
//! statistics B·α/2 and B·(1 − α/2), and for the randomization test every split of the pooled values
//! (`itertools.combinations`) or B shuffles (`rng.permutation`), each difference worked out on
//! correctly rounded sums (`math.fsum`) as the engine does. Also the engine's input, and the readers
//! that turn the engine's output into "test" results.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::python_parts::BINS_CODE;
use super::{Built, PythonScript, fill, json_texts, values_of};

/// The settings of the three commands as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ResamplingSettings {
    /// The command's name after `stat.resampling.`: `bootstrap-one`, `bootstrap-two` or
    /// `randomization`.
    pub command: String,
    /// The 1-sample bootstrap's columns.
    pub columns: Vec<usize>,
    /// The two samples of the 2-sample bootstrap and the randomization test.
    pub first: Option<usize>,
    pub second: Option<usize>,
    /// `mean`, `median`, `stdev`, `variance`, `sum`, `minimum` or `maximum` (two samples: `mean` or
    /// `median`).
    pub statistic: String,
    pub resamples: f64,
    pub seed: f64,
    /// A bootstrap's interval (`two-sided`, `lower` or `upper`) and its level, a fraction.
    pub interval: String,
    pub level: f64,
    /// The randomization test's alternative and method (`auto` or `sampled`).
    pub alternative: String,
    pub method: String,
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math

import numpy as np

nan = float("nan")
MOST_RESAMPLES = 1_000_000
MOST_DRAWS = 100_000_000  # resamples times values
"#;

const PARTS: &str = r#"

def present(values):
    """A column's values without the missing ones (nan)."""
    return [v for v in values if not math.isnan(v)]


def finite(x):
    return float(x) if math.isfinite(x) else None


def observed(values):
    """A sample's statistics, as NumPy works them out; one past the largest double is missing."""
    x = np.array(present(values), dtype=float)
    with np.errstate(over="ignore", invalid="ignore"):
        variance = finite(x.var(ddof=1)) if x.size > 1 else None
        return {
            "N": int(x.size),
            "missing": len(values) - int(x.size),
            "mean": finite(x.mean()),
            "stdev": math.sqrt(variance) if variance is not None else None,
            "variance": variance,
            "sum": finite(x.sum()),
            "minimum": float(x.min()),
            "median": finite(np.median(x)),
            "maximum": float(x.max()),
        }


def check_seed():
    if not (seed == int(seed) and 0 <= seed <= 2**53 - 1):
        raise ValueError("The seed must be a whole number from 0 to 9007199254740991.")


def check_resamples(values):
    if not (resamples == int(resamples) and 1 <= resamples <= MOST_RESAMPLES):
        raise ValueError("The number of resamples must be a whole number from 1 to 1,000,000.")
    if resamples * values > MOST_DRAWS:
        raise ValueError(
            "That many resamples of these values is too much to work out here: keep the resamples times the values within 100,000,000."
        )


def check_finite(samples):
    if any(len(x) == 0 or not np.isfinite(x).all() for x in samples):
        raise ValueError("Each sample needs at least one value, and every value must be finite.")


${BINS_CODE}

def bins(sorted_values):
    """The histogram's bars, or None where the values are too close to 0 or too far apart."""
    try:
        bars = histogram(sorted_values, 0)
    except (ValueError, OverflowError):
        return None
    return {"edges": [float(e) for e in bars["edges"]], "counts": [int(c) for c in bars["counts"]]}
"#;

const BOOTSTRAP: &str = r#"

def check_level():
    if not 0.5 <= level < 1:
        raise ValueError("The confidence level must be from 50% to below 100%.")


def along_rows(rows):
    """The statistic of each resample, a row."""
    with np.errstate(over="ignore", invalid="ignore"):
        return {
            "mean": lambda: rows.mean(axis=1),
            "median": lambda: np.median(rows, axis=1),
            "stdev": lambda: rows.std(axis=1, ddof=1),
            "variance": lambda: rows.var(axis=1, ddof=1),
            "sum": lambda: rows.sum(axis=1),
            "minimum": lambda: rows.min(axis=1),
            "maximum": lambda: rows.max(axis=1),
        }[statistic]()


def resampled(x, rng):
    """The statistic of `resamples` resamples of x, each n values drawn with replacement:
    rng.integers(0, n, size=(rows, n)) a block of rows at a time, which draws the same numbers as
    one call for every row."""
    n = x.size
    block = max(1, 1_000_000 // n)
    out = []
    for start in range(0, resamples, block):
        out.append(along_rows(x[rng.integers(0, n, size=(min(block, resamples - start), n))]))
    return np.concatenate(out)


def order_statistic(s, pos):
    """The pos-th smallest (from 1), interpolated when pos is not whole; none below 1 or past the end."""
    if pos < 1:
        return None
    y = math.trunc(pos)
    z = pos - y
    if y > len(s):
        return None
    if z == 0:
        return float(s[y - 1])
    if y >= len(s):
        return None
    return float(s[y - 1] + z * (s[y] - s[y - 1]))


def percentile_interval(s):
    """The percentile interval: the sorted statistics at B·α/2 and B·(1 − α/2), or at B·α (a lower
    bound) or B·(1 − α) (an upper bound)."""
    b, alpha = len(s), 1 - level
    if interval == "two-sided":
        lower, upper = order_statistic(s, b * alpha / 2), order_statistic(s, b * (1 - alpha / 2))
        return (lower, upper) if lower is not None and upper is not None else (None, None)
    if interval == "lower":
        return order_statistic(s, b * alpha), None
    return None, (None if b * alpha < 1 else order_statistic(s, b * (1 - alpha)))


def distribution(stats):
    """The bootstrap distribution: its mean, standard deviation (the bootstrap standard error),
    interval and histogram."""
    if not np.isfinite(stats).all():
        raise ValueError("The values are too large to resample.")
    s = np.sort(stats)
    lower, upper = percentile_interval(s)
    with np.errstate(over="ignore", invalid="ignore"):
        return {
            "resamples": int(stats.size),
            "average": finite(stats.mean()),
            "stdev": finite(stats.std(ddof=1)) if stats.size > 1 else None,
            "lower": lower,
            "upper": upper,
            "bins": bins(s),
        }


def whole(x):
    """The statistic of the sample itself."""
    return float(along_rows(x.reshape(1, -1))[0])
"#;

const ONE: &str = r#"
check_level()
check_seed()
if not columns:
    raise ValueError("Choose at least one column.")
samples = [np.array(present(values), dtype=float) for values in columns]
check_finite(samples)
rows = []
for name, values, x in zip(names, columns, samples):
    if statistic in ("stdev", "variance") and x.size < 2:
        raise ValueError("The standard deviation and variance need at least two values in each sample.")
    check_resamples(x.size)
    # Each column's resamples from its own generator, seeded alike.
    stats = resampled(x, np.random.default_rng(seed))
    rows.append({"observed": observed(values), "statistic": whole(x), "bootstrap": distribution(stats)})
    print(name, rows[-1]["statistic"], rows[-1]["bootstrap"]["lower"], rows[-1]["bootstrap"]["upper"])

result = {"samples": rows}
"#;

const TWO: &str = r#"
check_level()
if statistic not in ("mean", "median"):
    raise ValueError("Two samples are compared by their means or their medians.")
check_seed()
x, y = np.array(present(first), dtype=float), np.array(present(second), dtype=float)
check_finite([x, y])
check_resamples(x.size + y.size)
# The first sample's resamples, then the second's, from one generator.
rng = np.random.default_rng(seed)
from_first = resampled(x, rng)
from_second = resampled(y, rng)
result = {
    "first": observed(first),
    "second": observed(second),
    "statistic": whole(x) - whole(y),
    "bootstrap": distribution(from_first - from_second),
}
print(result["statistic"], result["bootstrap"]["lower"], result["bootstrap"]["upper"])
"#;

const RANDOMIZATION: &str = r#"
import itertools

EXACT_SPLITS = 1_000_000  # every split is counted up to this many
EXACT_WORK = 20_000_000  # and while splits times values stay within this


def unit_shift(values):
    """The power of two that brings values past 2^±128 near 1, so sums of them neither overflow
    nor lose digits; 0 otherwise."""
    largest = max((abs(v) for v in values), default=0.0)
    if largest == 0 or 2.0**-128 <= largest <= 2.0**128:
        return 0
    return -math.floor(math.log2(largest))


def middle(group):
    s = sorted(group)
    k = len(s)
    return s[k // 2] if k % 2 == 1 else (s[k // 2 - 1] + s[k // 2]) / 2


def difference(inside):
    """D of a split, first group less second, from which positions are in the first group."""
    g1 = [scaled[i] for i in range(n) if inside[i]]
    g2 = [scaled[i] for i in range(n) if not inside[i]]
    if statistic == "mean":
        d = math.fsum(g1) / len(g1) - math.fsum(g2) / len(g2)
    else:
        d = middle(g1) - middle(g2)
    return math.ldexp(d, -shift)


def as_extreme(d):
    """Whether a split's D is at least as extreme as the observed one. Differences within the
    tolerance of it count as equal to it: differences equal in the decimals as typed part in their
    doubles' last bits (15.3 + 12.2 and 14.3 + 13.2)."""
    if alternative == "greater":
        return d >= d0 - tolerance
    if alternative == "less":
        return d <= d0 + tolerance
    return abs(d) >= abs(d0) - tolerance


if statistic not in ("mean", "median"):
    raise ValueError("Two samples are compared by their means or their medians.")
check_seed()
a, b = present(first), present(second)
check_finite([np.array(a), np.array(b)])
pooled = a + b
n, n1 = len(pooled), len(a)
shift = unit_shift(pooled)
scaled = [math.ldexp(v, shift) for v in pooled]
tolerance = math.ldexp(max(abs(v) for v in pooled), -46)
d0 = difference([i < n1 for i in range(n)])
if not math.isfinite(d0):
    raise ValueError("The values are too large to resample.")
splits = math.comb(n, n1)
exact = method == "auto" and splits <= EXACT_SPLITS and splits * n <= EXACT_WORK
ds = []
if exact:
    # Every way of choosing the first group's positions.
    for chosen in itertools.combinations(range(n), n1):
        inside = [False] * n
        for i in chosen:
            inside[i] = True
        ds.append(difference(inside))
else:
    check_resamples(n)
    rng = np.random.default_rng(seed)
    for _ in range(resamples):
        inside = [False] * n
        for i in rng.permutation(n)[:n1]:
            inside[i] = True
        ds.append(difference(inside))
count = sum(as_extreme(d) for d in ds)
total = len(ds)
p = count / total
d = np.array(ds)
with np.errstate(over="ignore", invalid="ignore"):
    result = {
        "first": observed(first),
        "second": observed(second),
        "statistic": d0,
        "method": "exact" if exact else "sampled",
        "splits": total,
        "extreme": count,
        "p": p,
        "error": None if exact else math.sqrt(p * (1 - p) / total),
        "average": finite(d.mean()),
        "stdev": finite(d.std(ddof=1)) if total > 1 else None,
        "bins": bins(np.sort(d)),
    }
print(result["method"], result["extreme"], "of", total, "splits: p =", p)
"#;

fn title(command: &str) -> &'static str {
    match command {
        "bootstrap-one" => "1-sample bootstrap",
        "bootstrap-two" => "2-sample bootstrap",
        _ => "Randomization test",
    }
}

fn needed(column: Option<usize>) -> Result<usize, String> {
    column.ok_or_else(|| "The command needs its columns.".to_owned())
}

/// A resampling command: its Python, its meta and the engine's input.
pub fn resampling_script(worksheet: &Worksheet, settings: &ResamplingSettings) -> Result<Built, String> {
    let command = settings.command.as_str();
    let mut code = fill(HEADER, &[("title", title(command))]);
    // The bars' widths as powers of ten in doubles (10.0 ** k), as the engine works them, so that
    // resampled statistics that sit on an edge (means of a few values near 1e200) fall in the same bar.
    let bins = BINS_CODE.trim_end().replace("power = 10 ** math.floor", "power = 10.0 ** math.floor");
    code.push_str(&fill(PARTS, &[("BINS_CODE", &bins)]));
    let resamples = js::number_to_string(settings.resamples);
    let seed = js::number_to_string(settings.seed);
    let level = js::number_to_string(settings.level);
    let (input, meta);
    if command == "bootstrap-one" {
        if settings.columns.is_empty() {
            return Err("Choose at least one column.".to_owned());
        }
        let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
        code.push_str(BOOTSTRAP);
        code.push_str(&format!(
            "\n\n# The statistic (\"mean\", \"median\", \"stdev\", \"variance\", \"sum\", \"minimum\" or \"maximum\"), how\n# many resamples, the generator's seed (the same seed draws the same resamples), the interval\n# (\"two-sided\", \"lower\" for a lower bound or \"upper\") and its confidence level.\nstatistic = \"{}\"\nresamples = {resamples}\nseed = {seed}\ninterval = \"{}\"\nlevel = {level}\n",
            settings.statistic, settings.interval
        ));
        code.push_str(&format!(
            "\n# Each column's values (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\n",
            json_texts(&names),
            settings
                .columns
                .iter()
                .map(|&column| format!("    [\n{}\n    ],", python_values(values_of(worksheet, column))))
                .collect::<Vec<_>>()
                .join("\n")
        ));
        code.push_str(ONE);
        input = json!({
            "samples": settings.columns.iter().map(|&column| json!(engine_values(values_of(worksheet, column)))).collect::<Vec<_>>(),
            "statistic": settings.statistic,
            "resamples": settings.resamples,
            "seed": settings.seed,
            "level": settings.level,
            "interval": settings.interval,
        });
        meta = json!({
            "command": command,
            "names": names,
            "decimals": data_decimals(settings.columns.iter().flat_map(|&column| values_of(worksheet, column).iter())),
            "statistic": settings.statistic,
            "resamples": settings.resamples,
            "seed": settings.seed,
            "level": settings.level,
            "interval": settings.interval,
        });
    } else {
        let (first, second) = (needed(settings.first)?, needed(settings.second)?);
        let names = vec![variable_name(worksheet, first), variable_name(worksheet, second)];
        let decimals = data_decimals(values_of(worksheet, first).iter().chain(values_of(worksheet, second)));
        let samples = format!(
            "\n# The two samples (nan marks a missing value); the difference is first less second.\nnames = {}\nfirst = [\n{}\n]\nsecond = [\n{}\n]\n",
            json_texts(&names),
            python_values(values_of(worksheet, first)),
            python_values(values_of(worksheet, second))
        );
        if command == "bootstrap-two" {
            code.push_str(BOOTSTRAP);
            code.push_str(&format!(
                "\n\n# The statistic compared (\"mean\" or \"median\"), how many resamples, the generator's seed (the\n# same seed draws the same resamples), the interval (\"two-sided\", \"lower\" for a lower bound or\n# \"upper\") and its confidence level.\nstatistic = \"{}\"\nresamples = {resamples}\nseed = {seed}\ninterval = \"{}\"\nlevel = {level}\n",
                settings.statistic, settings.interval
            ));
            code.push_str(&samples);
            code.push_str(TWO);
            input = json!({
                "first": engine_values(values_of(worksheet, first)),
                "second": engine_values(values_of(worksheet, second)),
                "statistic": settings.statistic,
                "resamples": settings.resamples,
                "seed": settings.seed,
                "level": settings.level,
                "interval": settings.interval,
            });
            meta = json!({
                "command": command,
                "names": names,
                "decimals": decimals,
                "statistic": settings.statistic,
                "resamples": settings.resamples,
                "seed": settings.seed,
                "level": settings.level,
                "interval": settings.interval,
            });
        } else {
            code.push_str(&format!(
                "\n# The statistic compared (\"mean\" or \"median\"), the alternative (\"not-equal\", \"less\" or\n# \"greater\": the first's above the second's), \"auto\" to count every split when there are few\n# enough or \"sampled\" to draw shuffles, how many, and the generator's seed.\nstatistic = \"{}\"\nalternative = \"{}\"\nmethod = \"{}\"\nresamples = {resamples}\nseed = {seed}\n",
                settings.statistic, settings.alternative, settings.method
            ));
            code.push_str(&samples);
            code.push_str(RANDOMIZATION);
            input = json!({
                "first": engine_values(values_of(worksheet, first)),
                "second": engine_values(values_of(worksheet, second)),
                "statistic": settings.statistic,
                "alternative": settings.alternative,
                "method": settings.method,
                "resamples": settings.resamples,
                "seed": settings.seed,
            });
            meta = json!({
                "command": command,
                "names": names,
                "decimals": decimals,
                "statistic": settings.statistic,
                "alternative": settings.alternative,
                "method": settings.method,
                "resamples": settings.resamples,
                "seed": settings.seed,
            });
        }
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// The statistic's name, as a message.
fn statistic_name(statistic: &str) -> Value {
    p(match statistic {
        "median" => "rsMedian",
        "stdev" => "rsStdev",
        "variance" => "rsVariance",
        "sum" => "rsSum",
        "minimum" => "rsMinimum",
        "maximum" => "rsMaximum",
        _ => "rsMean",
    })
}

/// The observed samples' table: a row for each.
fn observed_table(names: &[Value], observed: &[&Value]) -> Value {
    let columns = [
        (p("testSample"), "text"),
        (p("rsN"), "count"),
        (p("rsMissing"), "count"),
        (p("rsMeanHead"), "stat"),
        (p("rsStdevHead"), "stat"),
        (p("rsVarianceHead"), "stat"),
        (p("rsSumHead"), "stat"),
        (p("rsMinimumHead"), "data"),
        (p("rsMedianHead"), "stat"),
        (p("rsMaximumHead"), "data"),
    ];
    let rows = names
        .iter()
        .zip(observed)
        .map(|(name, o)| {
            vec![
                name.clone(),
                o["N"].clone(),
                o["missing"].clone(),
                o["mean"].clone(),
                o["stdev"].clone(),
                o["variance"].clone(),
                o["sum"].clone(),
                o["minimum"].clone(),
                o["median"].clone(),
                o["maximum"].clone(),
            ]
        })
        .collect();
    table(p("rsObservedCaption"), &columns, rows)
}

/// The interval's heading: its level and kind.
fn interval_head(meta: &Value) -> Value {
    let key = match meta["interval"].as_str() {
        Some("lower") => "rsLowerBound",
        Some("upper") => "rsUpperBound",
        _ => "rsInterval",
    };
    m(key, &[("level", num("percent", &meta["level"]))])
}

/// The interval as a cell: both ends, or the one end of a bound.
fn interval_cell(bootstrap: &Value) -> Value {
    let (lower, upper) = (&bootstrap["lower"], &bootstrap["upper"]);
    if lower.is_null() && upper.is_null() { Value::Null } else { json!([lower, upper]) }
}

/// The histogram of the resampled statistics, with lines at the observed one and the interval's ends.
fn histogram(title: Value, x_title: Value, bins: &Value, lines: Vec<(f64, Value)>) -> Option<Value> {
    let edges = bins["edges"].as_array()?;
    if edges.len() < 2 {
        return None;
    }
    Some(json!({
        "title": title,
        "xTitle": x_title,
        "yTitle": p("rsFrequency"),
        "edges": edges,
        "counts": bins["counts"],
        "lines": lines.into_iter().map(|(at, name)| json!({ "at": at, "name": name })).collect::<Vec<_>>(),
    }))
}

/// The lines a bootstrap's histogram marks: the observed statistic and the interval's ends.
fn bootstrap_lines(statistic: &Value, bootstrap: &Value) -> Vec<(f64, Value)> {
    let mut lines = Vec::new();
    if let Some(at) = statistic.as_f64() {
        lines.push((at, m("rsLineObserved", &[("value", num("stat", statistic))])));
    }
    for (key, end) in [("rsLineLower", &bootstrap["lower"]), ("rsLineUpper", &bootstrap["upper"])] {
        if let Some(at) = end.as_f64() {
            lines.push((at, m(key, &[("value", num("stat", end))])));
        }
    }
    lines
}

/// How few resamples the interval needs: B·α/2 (or B·α) must reach 1.
fn least_resamples(meta: &Value) -> f64 {
    let alpha = 1.0 - meta["level"].as_f64().unwrap_or(0.95);
    let share = if meta["interval"].as_str() == Some("two-sided") { alpha / 2.0 } else { alpha };
    // The smallest whole B with B·share ≥ 1, allowing for share's rounding.
    let least = (1.0 / share).ceil();
    if (least - 1.0) * share >= 1.0 { least - 1.0 } else { least }
}

/// A bootstrap's reading of one sample or difference.
fn bootstrap_reading(name: Value, meta: &Value, statistic: &Value, bootstrap: &Value) -> Value {
    let stat = statistic_name(meta["statistic"].as_str().unwrap_or("mean"));
    let resamples = num("count", &bootstrap["resamples"]);
    let se = num("stat", &bootstrap["stdev"]);
    let value = num("stat", statistic);
    match (bootstrap["lower"].as_f64(), bootstrap["upper"].as_f64()) {
        (None, None) => m(
            "rsReadNoInterval",
            &[
                ("name", name),
                ("statistic", stat),
                ("value", value),
                ("resamples", resamples),
                ("se", se),
                ("least", num("count", &json!(least_resamples(meta)))),
            ],
        ),
        (Some(_), Some(_)) => m(
            "rsReadInterval",
            &[
                ("name", name),
                ("statistic", stat),
                ("value", value),
                ("resamples", resamples),
                ("se", se),
                ("level", num("percent", &meta["level"])),
                ("lower", num("stat", &bootstrap["lower"])),
                ("upper", num("stat", &bootstrap["upper"])),
            ],
        ),
        (Some(_), None) => m(
            "rsReadLower",
            &[
                ("name", name),
                ("statistic", stat),
                ("value", value),
                ("resamples", resamples),
                ("se", se),
                ("level", num("percent", &meta["level"])),
                ("bound", num("stat", &bootstrap["lower"])),
            ],
        ),
        (None, Some(_)) => m(
            "rsReadUpper",
            &[
                ("name", name),
                ("statistic", stat),
                ("value", value),
                ("resamples", resamples),
                ("se", se),
                ("level", num("percent", &meta["level"])),
                ("bound", num("stat", &bootstrap["upper"])),
            ],
        ),
    }
}

fn to_result(
    meta: &Value,
    value: &Value,
    tables: Vec<Value>,
    histograms: Vec<Value>,
    readings: Vec<Value>,
    terms: &[(&str, &str)],
) -> Option<statlab_data::json::Js> {
    let command = format!("stat.resampling.{}", meta["command"].as_str()?);
    let (plain, details) = crate::views::plain::resampling::resampling_story(meta, value);
    let result = json!({
        "kind": "test",
        "command": command,
        "decimals": meta["decimals"].as_u64().unwrap_or(0),
        "tables": tables,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

const BOOTSTRAP_TERMS: &[(&str, &str)] =
    &[("rsBootstrapTerm", "glossaryRsBootstrap"), ("rsPercentileTerm", "glossaryRsPercentile"), ("rsSeedTerm", "glossaryRsSeed")];

/// A resampling result, from the engine's output and the builder's meta.
pub fn read_resampling(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let names: Vec<Value> = meta["names"].as_array()?.clone();
    let stat = statistic_name(meta["statistic"].as_str()?);
    let method_reading = m("rsMethodBootstrap", &[("seed", num("number", &meta["seed"])), ("resamples", num("count", &meta["resamples"]))]);
    match meta["command"].as_str()? {
        "bootstrap-one" => {
            let samples = value["samples"].as_array()?;
            if samples.len() != names.len() {
                return None;
            }
            let observed: Vec<&Value> = samples.iter().map(|row| &row["observed"]).collect();
            let columns = [
                (p("testSample"), "text"),
                (m("rsObservedHead", &[("statistic", stat.clone())]), "stat"),
                (p("rsResamples"), "count"),
                (p("rsBootMean"), "stat"),
                (p("rsBootSe"), "stat"),
                (interval_head(&meta), "interval:stat"),
            ];
            let rows = names
                .iter()
                .zip(samples)
                .map(|(name, row)| {
                    let b = &row["bootstrap"];
                    vec![
                        name.clone(),
                        row["statistic"].clone(),
                        b["resamples"].clone(),
                        b["average"].clone(),
                        b["stdev"].clone(),
                        interval_cell(b),
                    ]
                })
                .collect();
            let tables =
                vec![observed_table(&names, &observed), table(m("rsBootstrapCaption", &[("statistic", stat.clone())]), &columns, rows)];
            let histograms = names
                .iter()
                .zip(samples)
                .filter_map(|(name, row)| {
                    histogram(
                        m("rsHistogramTitle", &[("statistic", stat.clone()), ("name", name.clone())]),
                        m("rsHistogramAxis", &[("statistic", stat.clone())]),
                        &row["bootstrap"]["bins"],
                        bootstrap_lines(&row["statistic"], &row["bootstrap"]),
                    )
                })
                .collect();
            let mut readings: Vec<Value> = names
                .iter()
                .zip(samples)
                .map(|(name, row)| bootstrap_reading(name.clone(), &meta, &row["statistic"], &row["bootstrap"]))
                .collect();
            readings.push(method_reading);
            readings.push(p("rsMethodPercentile"));
            to_result(&meta, &value, tables, histograms, readings, BOOTSTRAP_TERMS)
        }
        "bootstrap-two" => {
            let difference = m("rsDifferenceName", &[("first", names[0].clone()), ("second", names[1].clone())]);
            let b = &value["bootstrap"];
            let columns = [
                (p("testDifference"), "text"),
                (m("rsObservedHead", &[("statistic", stat.clone())]), "stat"),
                (p("rsResamples"), "count"),
                (p("rsBootMean"), "stat"),
                (p("rsBootSe"), "stat"),
                (interval_head(&meta), "interval:stat"),
            ];
            let row = vec![
                difference.clone(),
                value["statistic"].clone(),
                b["resamples"].clone(),
                b["average"].clone(),
                b["stdev"].clone(),
                interval_cell(b),
            ];
            let tables = vec![
                observed_table(&names, &[&value["first"], &value["second"]]),
                table(m("rsBootstrapTwoCaption", &[("statistic", stat.clone())]), &columns, vec![row]),
            ];
            let histograms = histogram(
                m("rsHistogramTwoTitle", &[("statistic", stat.clone()), ("first", names[0].clone()), ("second", names[1].clone())]),
                m("rsHistogramTwoAxis", &[("statistic", stat.clone())]),
                &b["bins"],
                bootstrap_lines(&value["statistic"], b),
            )
            .into_iter()
            .collect();
            let mut readings = vec![bootstrap_reading(difference, &meta, &value["statistic"], b)];
            if let (Some(lower), Some(upper)) = (b["lower"].as_f64(), b["upper"].as_f64()) {
                readings.push(p(if lower > 0.0 || upper < 0.0 { "rsZeroOutside" } else { "rsZeroInside" }));
            }
            readings.push(m(
                "rsMethodBootstrapTwo",
                &[("seed", num("number", &meta["seed"])), ("resamples", num("count", &meta["resamples"]))],
            ));
            readings.push(p("rsMethodPercentile"));
            to_result(&meta, &value, tables, histograms, readings, BOOTSTRAP_TERMS)
        }
        "randomization" => {
            let exact = value["method"].as_str() == Some("exact");
            let difference = m("rsDifferenceName", &[("first", names[0].clone()), ("second", names[1].clone())]);
            let mut columns = vec![
                (p("testDifference"), "text"),
                (m("rsObservedHead", &[("statistic", stat.clone())]), "stat"),
                (p("testMethod"), "text"),
                (p("rsSplits"), "count"),
                (p("rsExtreme"), "count"),
                (p("testPValue"), "p"),
            ];
            let mut row = vec![
                difference.clone(),
                value["statistic"].clone(),
                p(if exact { "rsExact" } else { "rsSampled" }),
                value["splits"].clone(),
                value["extreme"].clone(),
                value["p"].clone(),
            ];
            if !exact {
                columns.push((p("rsPError"), "sig2"));
                row.push(value["error"].clone());
            }
            let tables = vec![
                observed_table(&names, &[&value["first"], &value["second"]]),
                table(m("rsRandomizationCaption", &[("statistic", stat.clone())]), &columns, vec![row]),
            ];
            let mut lines = Vec::new();
            if let Some(d0) = value["statistic"].as_f64() {
                lines.push((d0, m("rsLineObserved", &[("value", num("stat", &value["statistic"]))])));
                if meta["alternative"].as_str() == Some("not-equal") && d0 != 0.0 {
                    lines.push((-d0, m("rsLineMirror", &[("value", num("stat", &json!(-d0)))])));
                }
            }
            let histograms = histogram(
                m(if exact { "rsSplitsTitle" } else { "rsShufflesTitle" }, &[("statistic", stat.clone())]),
                m("rsHistogramTwoAxis", &[("statistic", stat.clone())]),
                &value["bins"],
                lines,
            )
            .into_iter()
            .collect();
            let n = |key: &str| value[key]["N"].clone();
            let alternative = p(match meta["alternative"].as_str() {
                Some("greater") => "rsGreater",
                Some("less") => "rsLess",
                _ => "rsNotEqual",
            });
            let mut readings = vec![m(
                if exact { "rsReadExact" } else { "rsReadSampled" },
                &[
                    ("statistic", stat.clone()),
                    ("first", names[0].clone()),
                    ("second", names[1].clone()),
                    ("value", num("stat", &value["statistic"])),
                    ("n1", num("count", &n("first"))),
                    ("n2", num("count", &n("second"))),
                    ("splits", num("count", &value["splits"])),
                    ("extreme", num("count", &value["extreme"])),
                    ("alternative", alternative),
                    // As many digits as tell the p-value from 0 and from α (M4 review: "p = 0.000").
                    ("p", num(&format!("sig{}", crate::views::p_digits(value["p"].as_f64().unwrap_or(f64::NAN), 0.05)), &value["p"])),
                ],
            )];
            if !exact {
                readings.push(m("rsReadError", &[("error", num("sig2", &value["error"])), ("seed", num("number", &meta["seed"]))]));
            }
            readings.push(p("rsReadNull"));
            to_result(
                &meta,
                &value,
                tables,
                histograms,
                readings,
                &[("rsRandomizationTerm", "glossaryRsRandomization"), ("testPValue", "glossaryRsP"), ("rsSeedTerm", "glossaryRsSeed")],
            )
        }
        _ => None,
    }
}
