//! Stat › Multivariate › Item analysis (P9). The builder writes Show-code Python that works out
//! Cronbach's alpha as the Rust engine does (statlab-engine's `item_analysis.rs`): the covariances
//! in exact fractions, alpha and alpha with each item left out from them, the correlations with one
//! square root each, and each item's squared multiple correlation by NumPy's least squares; also
//! the engine's input, and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, p, table};
use super::descriptive::{python_values, variable_name};
use super::{Built, PythonScript, json_texts, py_bool, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemAnalysisSettings {
    pub columns: Vec<usize>,
    /// Whether to standardize each item first.
    pub standardize: bool,
}

const HEADER: &str = r#"# Item analysis (Cronbach's alpha), as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math
from fractions import Fraction
from operator import mul

import numpy as np

nan = float("nan")
"#;

const CODE: &str = r#"
k = len(columns)
if not 2 <= k <= 50:
    raise ValueError("Item analysis takes 2 to 50 items.")
length = max(len(c) for c in columns)


def cell(column, i):
    return column[i] if i < len(column) and math.isfinite(column[i]) else None


# Rows with a missing value in any item are left out.
rows = [i for i in range(length) if all(cell(c, i) is not None for c in columns)]
n = len(rows)
if n < 2:
    raise ValueError("Item analysis needs at least two rows with a value in every item.")


def whole(values):
    """The values as whole numbers over one power of two (every double is one): (numbers, exponent)."""
    fractions = [Fraction(x) for x in values]
    e = max(f.denominator.bit_length() - 1 for f in fractions)
    return [f.numerator << (e - f.denominator.bit_length() + 1) for f in fractions], e


def root(q):
    """The square root of a fraction q ≥ 0 as a double, at any size."""
    if q == 0:
        return 0.0
    half = (q.numerator.bit_length() - q.denominator.bit_length()) // 2
    return math.ldexp(math.sqrt(q / Fraction(4) ** half), half)


# Each item's departures from its mean, exact: n·x − Σx, over n·2^e; the covariances in exact
# fractions, Σ(x − x̄)(y − ȳ)/(n − 1).
data = [whole([c[i] for i in rows]) for c in columns]
departures = [([n * x - sum(values) for x in values], e) for values, e in data]
exact_means = [Fraction(sum(values), n << e) for values, e in data]
cov = [[Fraction(sum(map(mul, departures[a][0], departures[b][0])), (n * n * (n - 1)) << (departures[a][1] + departures[b][1]))
        for b in range(k)] for a in range(k)]
sds = []
for j in range(k):
    largest = max(abs(columns[j][i]) for i in rows)
    sd = root(cov[j][j])
    # A spread within a few units in the last place of the values is rounding, none at all.
    if not sd > 4 * 2.0 ** -52 * largest:
        raise ValueError(f"Every item needs some spread: item {j + 1} has the same value in every row used.")
    sds.append(sd)
if not standardize and (any(not 2.0 ** -1022 <= cov[j][j] < 2 ** 1024 for j in range(k))
                        or sum(map(sum, cov)) >= 2 ** 1024):
    raise ValueError("The values are too large or too small for their variances to be worked out: record them in "
                     "other units, or standardize them.")


def correlation(a, b):
    """cov(a, b)/√(var a · var b), from the exact ratio of the squares: one rounding."""
    if a == b:
        return 1.0
    if cov[a][b] == 0:
        return 0.0
    return math.copysign(root(cov[a][b] ** 2 / (cov[a][a] * cov[b][b])), cov[a][b])


corr = [[correlation(a, b) for b in range(k)] for a in range(k)]
rbar = math.fsum(corr[a][b] for a in range(k) for b in range(k) if a != b) / (k * (k - 1))
standardized_alpha = k * rbar / (1 + (k - 1) * rbar)

# The matrix the analysis works on: the covariances, or with standardized items the correlations.
c = corr if standardize else cov
means = [0.0] * k if standardize else [float(x) for x in exact_means]
item_sds = [1.0] * k if standardize else sds


def add(values):
    return math.fsum(values) if standardize else sum(values, Fraction(0))


def sqrt(x):
    return math.sqrt(x) if standardize else root(x)


def alpha_of(items):
    """Cronbach's alpha of these items: none with one item or a total with no spread."""
    if len(items) < 2:
        return None
    total = add(c[a][b] for a in items for b in items)
    if total <= 0:
        return None
    return len(items) / (len(items) - 1) * (1 - add(c[a][a] for a in items) / total)


every = list(range(k))
total_var = add(c[a][b] for a in every for b in every)
if not total_var > 0 or total_var <= 1e-24 * add(c[a][a] for a in every):
    raise ValueError("The total of the items has no spread, so alpha cannot be worked out: some items cancel others "
                     "(check for items scored the other way round).")
alpha = alpha_of(every)
total_mean = sum(exact_means) if not standardize else 0

# The squared multiple correlations: each item's R² on the others by least squares, on each
# item's departures scaled by its own power of two (which changes no R²), so items of very
# different sizes keep their digits.
work = []
for d, e in departures:
    exact = [Fraction(x, n << e) for x in d]
    top = max(abs(x) for x in exact)
    shift = Fraction(2) ** (top.numerator.bit_length() - top.denominator.bit_length()) if top else Fraction(1)
    work.append(np.array([float(x / shift) for x in exact]))
omitted, raises = [], []
for i in every:
    rest = [j for j in every if j != i]
    var = add(c[a][b] for a in rest for b in rest)
    cross = add(c[i][j] for j in rest)
    if var > 0:
        r = cross / math.sqrt(var) if standardize else math.copysign(root(cross ** 2 / (c[i][i] * var)), cross) if cross else 0.0
    else:
        r = None
    design = np.column_stack([np.ones(n)] + [work[j] for j in rest])
    beta = np.linalg.lstsq(design, work[i], rcond=None)[0]
    sst = math.fsum(work[i] ** 2)
    sse = math.fsum((work[i] - design @ beta) ** 2)
    smc = min(1.0, max(0.0, 1 - sse / sst)) if sst > 0 else 0.0
    without = alpha_of(rest)
    if without is not None and without - alpha > 1e-12 * max(1, abs(alpha)):
        raises.append(i)
    omitted.append({"mean": float(total_mean - exact_means[i]) if not standardize else 0.0,
                    "sd": sqrt(var) if var >= 0 else None, "correlation": r, "smc": smc,
                    "alpha": None if without is None else float(without)})

result = {
    "n": n, "leftOut": length - n, "k": k, "alpha": float(alpha), "standardizedAlpha": standardized_alpha,
    "meanCorrelation": rbar, "means": means, "sds": item_sds, "totalMean": float(total_mean),
    "totalSd": sqrt(total_var), "covariance": [[float(x) for x in row] for row in cov], "correlation": corr,
    "omitted": omitted, "raise": raises, "standardize": standardize,
}
print(f"Cronbach's alpha {result['alpha']:.4f}, standardized alpha {standardized_alpha:.4f}")
for name, o in zip(names, omitted):
    shown = "*" if o["alpha"] is None else f"{o['alpha']:.4f}"
    print(f"Without {name}: alpha {shown}, item-adjusted total correlation {o['correlation']}")
"#;

/// The run of item analysis: its Python, its meta and the engine's input.
pub fn item_analysis_script(worksheet: &Worksheet, settings: &ItemAnalysisSettings) -> Result<Built, String> {
    let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let mut code = HEADER.to_owned();
    code.push_str(&format!(
        "\n# Whether to standardize each item first (alpha is then the standardized alpha).\nstandardize = {}\n",
        py_bool(settings.standardize)
    ));
    let lists: Vec<String> =
        settings.columns.iter().map(|&column| format!("    [\n{}\n    ],", python_values(values_of(worksheet, column)))).collect();
    code.push_str(&format!(
        "\n# Each item's values, one row per person or part (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\n",
        json_texts(&names),
        lists.join("\n")
    ));
    code.push_str(CODE);
    let input = json!({
        "columns": settings.columns.iter().map(|&column| json!(engine_values(values_of(worksheet, column)))).collect::<Vec<_>>(),
        "standardize": settings.standardize,
    });
    let meta = json!({ "names": names });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn named(name: &Value) -> Value {
    m("testText", &[("text", name.clone())])
}

/// Item analysis's result, from the engine's output and the builder's meta.
pub fn read_item_analysis(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    value["alpha"].as_f64()?;
    let omitted = value["omitted"].as_array()?;
    let k = omitted.len();
    if k < 2 || value["means"].as_array()?.len() != k {
        return None;
    }
    let names: Vec<Value> = (0..k).map(|j| meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)))).collect();
    let raises: Vec<u64> = value["raise"].as_array().map(|r| r.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();

    let summary = vec![
        vec![p(if value["standardize"] == json!(true) { "itemAlphaStandardizedItems" } else { "itemAlpha" }), value["alpha"].clone()],
        vec![p("itemStandardizedAlpha"), value["standardizedAlpha"].clone()],
        vec![p("itemMeanCorrelation"), value["meanCorrelation"].clone()],
    ];
    let mut tables = vec![table(p("itemAlphaTable"), &[(p("itemStatistic"), "text"), (p("itemValue"), "fixed4")], summary)];

    let mut stats: Vec<Vec<Value>> = (0..k).map(|j| vec![names[j].clone(), value["means"][j].clone(), value["sds"][j].clone()]).collect();
    stats.push(vec![p("itemTotal"), value["totalMean"].clone(), value["totalSd"].clone()]);
    tables.push(table(
        m("itemStatsCaption", &[("n", crate::views::plain::num("count", value["n"].as_f64().unwrap_or(0.0)))]),
        &[(p("itemVariable"), "text"), (p("itemMean"), "sig6"), (p("itemSd"), "sig6")],
        stats,
    ));

    let rows: Vec<Vec<Value>> = (0..k)
        .map(|i| {
            let o = &omitted[i];
            vec![
                names[i].clone(),
                o["mean"].clone(),
                o["sd"].clone(),
                o["correlation"].clone(),
                o["smc"].clone(),
                o["alpha"].clone(),
                if raises.contains(&(i as u64)) { p("itemRaisesMark") } else { json!("") },
            ]
        })
        .collect();
    tables.push(table(
        p("itemOmittedCaption"),
        &[
            (p("itemOmitted"), "text"),
            (p("itemAdjMean"), "sig6"),
            (p("itemAdjSd"), "sig6"),
            (p("itemAdjCorrelation"), "fixed4"),
            (p("itemSmc"), "fixed4"),
            (p("itemAlphaWithout"), "fixed4"),
            (p("itemRaises"), "text"),
        ],
        rows,
    ));

    for (key, caption, format) in [("correlation", "itemCorrelationMatrix", "fixed4"), ("covariance", "itemCovarianceMatrix", "sig6")] {
        let mut heads = vec![(p("itemVariable"), "text")];
        heads.extend(names.iter().map(|name| (named(name), format)));
        let rows: Vec<Vec<Value>> = (0..k)
            .map(|a| {
                let mut row = vec![names[a].clone()];
                row.extend((0..k).map(|b| value[key][a][b].clone()));
                row
            })
            .collect();
        tables.push(table(p(caption), &heads, rows));
    }

    let readings = crate::views::plain::item_analysis::item_readings(&meta, &value);
    let (plain, details) = crate::views::plain::item_analysis::item_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.multivariate.item",
        "plain": plain,
        "details": details,
        "decimals": 4,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("itemAlpha", "glossaryItemAlpha"),
            ("itemAdjCorrelation", "glossaryItemAdjCorrelation"),
            ("itemSmc", "glossaryItemSmc"),
            ("itemStandardizedAlpha", "glossaryItemStandardizedAlpha"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
