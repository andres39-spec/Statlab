//! Stat › Tables › Tally individual variables, Cross tabulation and chi-square, and Chi-square
//! goodness-of-fit test: the Show-code Python that computes each with Python's integers and SciPy,
//! step for step as the Rust engine does (statlab-engine's `tables.rs`), the same data for the
//! engine, and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{FISHER, engine_values, glossary, m, num, p, table};
use super::descriptive::{python_values, variable_name};
use super::graphs::{GroupIndex, group_index};
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// The most levels a variable of a cross tabulation may have, as the engine's `MOST_LEVELS`.
pub const MOST_LEVELS: usize = 1000;
/// The most cells a cross tabulation may have, as the engine's `MOST_CELLS`.
pub const MOST_CELLS: usize = 100_000;

/// The settings of Tally individual variables.
#[derive(Clone, Debug, PartialEq)]
pub struct TallySettings {
    pub columns: Vec<usize>,
    pub percents: bool,
    pub cumulative: bool,
}

/// The settings of Cross tabulation and chi-square.
#[derive(Clone, Debug, PartialEq)]
pub struct CrossSettings {
    pub rows: usize,
    pub columns: usize,
    pub frequencies: Option<usize>,
    /// `none`, `row`, `column` or `total`.
    pub percents: String,
    pub expected: bool,
    pub contributions: bool,
    pub residuals: bool,
}

/// The settings of the Chi-square goodness-of-fit test.
#[derive(Clone, Debug, PartialEq)]
pub struct FitSettings {
    /// The observed counts (summarized) or each row's category.
    pub column: usize,
    pub summarized: bool,
    /// The categories' names, beside summarized counts.
    pub names: Option<usize>,
    /// `equal`, `specific` or `historical`.
    pub test: String,
    /// The test proportions, or historical counts.
    pub proportions: Option<usize>,
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3${scipy}.
import math
${imports}
nan = float("nan")
"#;

const TALLY: &str = r#"

result = {"columns": []}
for name, labels, of in zip(names, levels, rows):
    counts = [0] * len(labels)
    for level in of:
        if level is not None:
            counts[level] += 1
    n = sum(counts)
    cumulative = list(itertools.accumulate(counts))
    # 100·c/N with Python's integers: 100·c is exact, so it is rounded once.
    percent = lambda c: 100 * c / n if n else nan
    result["columns"].append({
        "N": n, "missing": sum(level is None for level in of), "counts": counts, "cumulative": cumulative,
        "percents": [percent(c) for c in counts], "cumulativePercents": [percent(c) for c in cumulative],
    })
    print(f"{name}: N = {n}")
    for label, c in zip(labels, counts):
        print(f"  {label}: {c} ({percent(c):.2f}%)")
"#;

const CROSS: &str = r#"

def excess(u):
    """(1 + u)·ln(1 + u) − u: by its series Σ (−1)^k u^k/(k(k − 1)) where |u| < 1/2, whose terms
    would otherwise cancel, and directly elsewhere."""
    if abs(u) >= 0.5:
        return 1.0 if u == -1 else (1 + u) * math.log1p(u) - u
    s, power = 0.0, -u
    for k in range(2, 200):
        power *= -u
        t = s + power / (k * (k - 1))
        if t == s:
            break
        s = t
    return s


def chi_square(statistic, df):
    return {"statistic": statistic, "df": df, "p": special.gammaincc(df / 2, statistic / 2)}


# The counts, as whole numbers in Python's integers; a row missing any value it uses is left out.
length = max(len(row_of), len(column_of), 0 if frequencies is None else len(frequencies))
table = [[0] * len(column_levels) for _ in row_levels]
missing = 0
for i in range(length):
    r = row_of[i] if i < len(row_of) else None
    c = column_of[i] if i < len(column_of) else None
    if frequencies is None:
        f = 1.0
    else:
        f = frequencies[i] if i < len(frequencies) and not math.isnan(frequencies[i]) else None
    if r is None or c is None or f is None:
        given = (r is not None) + (c is not None) + (frequencies is not None and f is not None)
        missing += given > 0
        continue
    if not 0 <= f <= 1e15 or f != math.floor(f):
        raise ValueError("The frequencies must be whole numbers from 0 to 1,000,000,000,000,000.")
    table[r][c] += int(f)

# Levels whose total is 0 are left out.
kept_rows = [i for i in range(len(row_levels)) if any(table[i])]
kept_columns = [j for j in range(len(column_levels)) if any(row[j] for row in table)]
if not kept_rows:
    raise ValueError("The table has no counts.")
counts = [[table[i][j] for j in kept_columns] for i in kept_rows]
R = [sum(row) for row in counts]
C = [sum(column) for column in zip(*counts)]
N = sum(R)
if N > 2**53:
    raise ValueError("The counts add up to more than 9,007,199,254,740,992.")
n = float(N)
cells = [(i, j) for i in range(len(R)) for j in range(len(C))]
grid = lambda cell: [[cell(i, j) for j in range(len(C))] for i in range(len(R))]

# E = R·C/N, and O − E = (O·N − R·C)/N from its exact numerator, rounded once.
expected_of = lambda i, j: float(R[i] * C[j]) / n
deviation = lambda i, j: float(counts[i][j] * N - R[i] * C[j]) / n


def adjusted(i, j):
    if R[i] == N or C[j] == N:
        return nan
    variance = expected_of(i, j) * (float(N - R[i]) / n) * (float(N - C[j]) / n)
    return deviation(i, j) / math.sqrt(variance)


expected = grid(expected_of)
contributions = grid(lambda i, j: deviation(i, j) ** 2 / expected_of(i, j))
df = (len(R) - 1) * (len(C) - 1)
pearson = likelihood = None
if df > 0:
    pearson = chi_square(math.fsum(sum(contributions, [])), df)
    # Σ O·ln(O/E) as Σ E·φ(u), u = O/E − 1 = (O·N − R·C)/(R·C): each term is at least 0, so no
    # digits cancel where the counts are near their expected ones.
    likelihood = chi_square(2 * math.fsum(
        expected_of(i, j) * excess(float(counts[i][j] * N - R[i] * C[j]) / float(R[i] * C[j])) for i, j in cells), df)
alternative = "not-equal"
flat = sum(expected, [])
result = {
    "N": n, "missing": missing, "rows": kept_rows, "columns": kept_columns, "counts": counts,
    "rowTotals": R, "columnTotals": C, "expected": expected, "contributions": contributions,
    "standardized": grid(lambda i, j: deviation(i, j) / math.sqrt(expected_of(i, j))),
    "adjusted": grid(adjusted), "pearson": pearson, "likelihood": likelihood,
    "fisher": fisher(float(counts[0][0]), float(R[0]), float(counts[1][0]), float(R[1])) if len(R) == 2 and len(C) == 2 else None,
    "small": sum(e < 5 for e in flat), "least": min(flat),
}
if pearson:
    print(f"Pearson chi-square {pearson['statistic']:.6g}, likelihood ratio {likelihood['statistic']:.6g}, DF {df}, "
          f"P-values {pearson['p']:.6g} and {likelihood['p']:.6g}")
"#;

const FIT: &str = r#"

if summarized:
    observed, used, missing = [], [], 0
    for i, value in enumerate(counts):
        if math.isnan(value):
            missing += 1
            continue
        if not 0 <= value <= 1e15 or value != math.floor(value):
            raise ValueError("The counts must be whole numbers from 0 to 1,000,000,000,000,000.")
        observed.append(int(value))
        used.append(i)
else:
    observed = [0] * len(levels)
    for level in of:
        if level is not None:
            observed[level] += 1
    used = list(range(len(levels)))
    missing = sum(level is None for level in of)
if not observed:
    raise ValueError("The test needs at least one category.")
N = sum(observed)
if N > 2**53:
    raise ValueError("The counts add up to more than 9,007,199,254,740,992.")
if N == 0:
    raise ValueError("Every count is 0, so there is nothing to test.")
n, k = float(N), len(observed)

if test == "equal":
    weights = [1.0] * k
else:
    if proportions is None:
        raise ValueError("Give the test proportions.")
    if summarized:
        weights = [proportions[i] if i < len(proportions) else nan for i in used]
        if any(math.isnan(w) for w in weights):
            raise ValueError("Each count needs its test proportion.")
    else:
        weights = [w for w in proportions if not math.isnan(w)]
        if len(weights) != k:
            raise ValueError(f"Give one test proportion for each of the {k} categories.")
    if not all(0 < w < math.inf for w in weights):
        raise ValueError("The historical counts must be above 0." if test == "historical" else "The test proportions must be above 0.")
    if test == "specific" and abs(math.fsum(weights) - 1) > 1e-3:
        raise ValueError("The test proportions must add up to 1.")

# The proportions are the weights over their total W, so the expected counts add up to N; and
# O − E = (O·W − N·w)/W from its exact numerator, so a count near its expected one keeps its digits.
total = math.fsum(weights)
exact = sum(map(Fraction, weights))
categories = []
for o, category, w in zip(observed, used, weights):
    expected = n * w / total
    deviation = float(o * exact - N * Fraction(w)) / total
    categories.append({"category": category, "observed": o, "proportion": w / total, "expected": expected,
                       "contribution": deviation * deviation / expected})
statistic = math.fsum(c["contribution"] for c in categories)
df = k - 1
p = special.gammaincc(df / 2, statistic / 2) if df > 0 else nan
result = {"N": n, "missing": missing, "categories": categories, "statistic": statistic, "df": df, "p": p,
          "small": sum(c["expected"] < 5 for c in categories)}
print(f"Chi-square {statistic:.6g}, DF {df}, P-value {p:.6g}")
"#;

fn header(title: &str, scipy: bool, imports: &str) -> String {
    super::fill(HEADER, &[("title", title), ("scipy", if scipy { " and SciPy" } else { "" }), ("imports", imports)])
}

/// A factor's levels and rows as Python lists.
pub(super) fn python_factor(index: &GroupIndex) -> (String, String) {
    let rows: Vec<String> = index.of.iter().map(|level| level.map_or_else(|| "None".to_owned(), |level| level.to_string())).collect();
    (json_texts(&index.labels), format!("[{}]", rows.join(", ")))
}

pub(super) fn engine_factor(index: &GroupIndex) -> Value {
    json!({ "levels": index.labels.len(), "of": index.of })
}

pub(super) fn factor(worksheet: &Worksheet, column: usize, regional: Regional, natural: Natural) -> Result<GroupIndex, String> {
    group_index(worksheet, Some(column), regional, natural).ok_or_else(|| "The command needs its columns.".to_owned())
}

/// Tally individual variables: its Python, its meta and the engine's input.
pub fn tally_script(worksheet: &Worksheet, settings: &TallySettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    if settings.columns.is_empty() {
        return Err("Choose at least one column to tally.".to_owned());
    }
    let factors = settings.columns.iter().map(|&column| factor(worksheet, column, regional, natural)).collect::<Result<Vec<_>, _>>()?;
    let mut code = header("Tally of individual variables", false, "import itertools\n");
    let (levels, rows): (Vec<String>, Vec<String>) = factors.iter().map(python_factor).unzip();
    let names: Vec<String> = factors.iter().map(|index| index.name.clone()).collect();
    code.push_str(&format!(
        "\n# Each column's name and levels, and each row's level by its place in that list (None where\n# the row has none).\nnames = {}\nlevels = [\n{}\n]\nrows = [\n{}\n]\n",
        json_texts(&names),
        levels.iter().map(|line| format!("    {line},")).collect::<Vec<_>>().join("\n"),
        rows.iter().map(|line| format!("    {line},")).collect::<Vec<_>>().join("\n"),
    ));
    code.push_str(TALLY);
    let input = json!({ "columns": factors.iter().map(engine_factor).collect::<Vec<_>>() });
    let meta = json!({
        "names": names,
        "levels": factors.iter().map(|index| index.labels.clone()).collect::<Vec<_>>(),
        "percents": settings.percents,
        "cumulative": settings.cumulative,
    });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

/// Cross tabulation and chi-square: its Python, its meta and the engine's input.
pub fn cross_script(worksheet: &Worksheet, settings: &CrossSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let rows = factor(worksheet, settings.rows, regional, natural)?;
    let columns = factor(worksheet, settings.columns, regional, natural)?;
    for index in [&rows, &columns] {
        if index.labels.len() > MOST_LEVELS {
            return Err(format!("A variable may have at most {MOST_LEVELS} levels; {} has {}.", index.name, index.labels.len()));
        }
    }
    if rows.labels.len() * columns.labels.len() > MOST_CELLS {
        return Err(format!("The table may have at most {MOST_CELLS} cells."));
    }
    let mut code = header("Cross tabulation and chi-square", true, "import numpy as np\nfrom scipy import stats, special\n");
    code.push_str("TIE = 1e-12  # two probabilities this close, relatively, are a tie\n");
    let ((row_levels, row_of), (column_levels, column_of)) = (python_factor(&rows), python_factor(&columns));
    code.push_str(&format!(
        "\n# Each variable's levels, and each row's level by its place in that list (None where the row\n# has none).\nrow_levels = {row_levels}\nrow_of = {row_of}\ncolumn_levels = {column_levels}\ncolumn_of = {column_of}\n"
    ));
    let frequencies = settings.frequencies.map(|column| values_of(worksheet, column));
    code.push_str(&match frequencies {
        Some(values) => {
            format!("\n# How many times each row was seen (nan marks a missing value).\nfrequencies = [\n{}\n]\n", python_values(values))
        }
        None => "\n# Each row seen once.\nfrequencies = None\n".to_owned(),
    });
    code.push_str(FISHER);
    code.push_str(CROSS);
    let input = json!({
        "rows": engine_factor(&rows),
        "columns": engine_factor(&columns),
        "frequencies": frequencies.map(engine_values),
    });
    let meta = json!({
        "rowName": rows.name,
        "columnName": columns.name,
        "rowLevels": rows.labels,
        "columnLevels": columns.labels,
        "percents": settings.percents,
        "expected": settings.expected,
        "contributions": settings.contributions,
        "residuals": settings.residuals,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

/// The Chi-square goodness-of-fit test: its Python, its meta and the engine's input.
pub fn fit_script(worksheet: &Worksheet, settings: &FitSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let mut code = header("Chi-square goodness-of-fit test", true, "from fractions import Fraction\n\nfrom scipy import special\n");
    code.push_str(&format!(
        "\n# The test: \"equal\" proportions, \"specific\" ones, or in proportion to \"historical\" counts.\ntest = \"{}\"\nsummarized = {}\n",
        settings.test,
        if settings.summarized { "True" } else { "False" }
    ));
    let name = variable_name(worksheet, settings.column);
    let (input_data, labels) = if settings.summarized {
        let counts = values_of(worksheet, settings.column);
        code.push_str(&format!(
            "\n# The observed count of each category (nan marks a missing value).\ncounts = [\n{}\n]\n",
            python_values(counts)
        ));
        let names = settings.names.and_then(|column| worksheet.columns.get(column));
        let label = |row: usize| -> Option<String> {
            let names = names?;
            let cell = names.values.get(row)?.as_ref()?;
            Some(display_value(&Some(cell.clone()), names.kind, regional))
        };
        let labels: Vec<Value> = (0..counts.len()).map(|row| label(row).map_or(Value::Null, Value::String)).collect();
        (json!({ "counts": engine_values(counts) }), labels)
    } else {
        let index = factor(worksheet, settings.column, regional, natural)?;
        let (levels, of) = python_factor(&index);
        code.push_str(&format!(
            "\n# The categories, and each row's category by its place in that list (None where the row has\n# none).\nlevels = {levels}\nof = {of}\n"
        ));
        (json!({ "categories": engine_factor(&index) }), index.labels.iter().map(|label| json!(label)).collect())
    };
    let proportions = settings.proportions.filter(|_| settings.test != "equal").map(|column| values_of(worksheet, column));
    code.push_str(&match proportions {
        Some(values) => format!(
            "\n# The test proportions (or historical counts), {} (nan marks a missing value).\nproportions = [\n{}\n]\n",
            if settings.summarized { "row by row beside the counts" } else { "in the categories' order" },
            python_values(values)
        ),
        None => "\nproportions = None\n".to_owned(),
    });
    code.push_str(FIT);
    let mut input = input_data;
    input["test"] = json!(settings.test);
    input["proportions"] = proportions.map_or(Value::Null, |values| json!(engine_values(values)));
    let meta = json!({ "name": name, "labels": labels, "test": settings.test, "summarized": settings.summarized });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

const ALPHA: f64 = 0.05;

fn text(value: &Value) -> Value {
    m("testText", &[("text", value.clone())])
}

/// A p-value with as many digits as tell it from α.
fn p_value(value: &Value) -> Value {
    let digits = value.as_f64().map_or(3, |pv| crate::views::p_digits(pv, ALPHA));
    num(&format!("sig{digits}"), value)
}

fn read_tally(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let names = meta["names"].as_array()?;
    let levels = meta["levels"].as_array()?;
    let columns = value["columns"].as_array()?;
    if names.len() != columns.len() || levels.len() != columns.len() {
        return None;
    }
    let (percents, cumulative) = (meta["percents"].as_bool()?, meta["cumulative"].as_bool()?);
    for ((name, labels), column) in names.iter().zip(levels).zip(columns) {
        let labels = labels.as_array()?;
        let list = |key: &str| column[key].as_array().filter(|list| list.len() == labels.len());
        let (counts, cumulatives, shares, cumulative_shares) =
            (list("counts")?, list("cumulative")?, list("percents")?, list("cumulativePercents")?);
        let mut heads: Vec<(Value, &str)> = vec![(text(name), "text"), (p("tablesCount"), "count")];
        if percents {
            heads.push((p("tablesPercent"), "fixed2"));
        }
        if cumulative {
            heads.push((p("tablesCumulativeCount"), "count"));
            if percents {
                heads.push((p("tablesCumulativePercent"), "fixed2"));
            }
        }
        let mut rows = Vec::new();
        for i in 0..labels.len() {
            let mut row = vec![text(&labels[i]), counts[i].clone()];
            if percents {
                row.push(shares[i].clone());
            }
            if cumulative {
                row.push(cumulatives[i].clone());
                if percents {
                    row.push(cumulative_shares[i].clone());
                }
            }
            rows.push(row);
        }
        let n = column["N"].as_f64()?;
        let mut total = vec![p("testN"), column["N"].clone()];
        if percents {
            total.push(if n > 0.0 { json!(100) } else { Value::Null });
        }
        if cumulative {
            total.push(Value::Null);
            if percents {
                total.push(Value::Null);
            }
        }
        rows.push(total);
        tables.push(table(m("tablesTallyCaption", &[("name", name.clone())]), &heads, rows));
        // The most frequent level, the first of them on a tie.
        let tallies: Vec<f64> = counts.iter().map(Value::as_f64).collect::<Option<_>>()?;
        let mut top = None;
        for (i, &count) in tallies.iter().enumerate() {
            if top.is_none_or(|best: usize| count > tallies[best]) {
                top = Some(i);
            }
        }
        match top {
            Some(i) if n > 0.0 => readings.push(m(
                "tablesTallyRead",
                &[
                    ("name", name.clone()),
                    ("n", num("count", &column["N"])),
                    ("k", json!(labels.len().to_string())),
                    ("level", labels[i].clone()),
                    ("count", num("count", &counts[i])),
                    ("percent", num("fixed2", &shares[i])),
                ],
            )),
            _ => readings.push(m("tablesTallyEmpty", &[("name", name.clone())])),
        }
        if column["missing"].as_f64()? > 0.0 {
            readings.push(m("tablesMissing", &[("name", name.clone()), ("k", num("count", &column["missing"]))]));
        }
    }
    Some(vec![("tablesCount", "glossaryTablesCount"), ("tablesPercent", "glossaryTablesPercent")])
}

/// A grid of the engine's as a table: the row levels down the side, the column levels across.
fn grid_table(caption: &str, corner: &Value, row_labels: &[Value], column_labels: &[Value], format: &str, grid: &Value) -> Option<Value> {
    let grid = grid.as_array().filter(|grid| grid.len() == row_labels.len())?;
    let mut heads: Vec<(Value, &str)> = vec![(text(corner), "text")];
    heads.extend(column_labels.iter().map(|label| (text(label), format)));
    let mut rows = Vec::new();
    for (label, row) in row_labels.iter().zip(grid) {
        let row = row.as_array().filter(|row| row.len() == column_labels.len())?;
        let mut cells = vec![text(label)];
        cells.extend(row.iter().cloned());
        rows.push(cells);
    }
    Some(table(p(caption), &heads, rows))
}

fn read_cross(
    meta: &Value,
    value: &Value,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<Vec<(&'static str, &'static str)>> {
    let (row_name, column_name) = (&meta["rowName"], &meta["columnName"]);
    let (row_levels, column_levels) = (meta["rowLevels"].as_array()?, meta["columnLevels"].as_array()?);
    let pick = |key: &str, levels: &[Value]| -> Option<Vec<Value>> {
        value[key].as_array()?.iter().map(|index| levels.get(index.as_u64()? as usize).cloned()).collect()
    };
    let (row_labels, column_labels) = (pick("rows", row_levels)?, pick("columns", column_levels)?);
    let (r, c) = (row_labels.len(), column_labels.len());
    let numbers = |key: &str, length: usize| -> Option<Vec<f64>> {
        let list = value[key].as_array().filter(|list| list.len() == length)?;
        list.iter().map(Value::as_f64).collect()
    };
    let (row_totals, column_totals) = (numbers("rowTotals", r)?, numbers("columnTotals", c)?);
    let n = value["N"].as_f64()?;
    let counts: Vec<Vec<f64>> = value["counts"]
        .as_array()
        .filter(|grid| grid.len() == r)?
        .iter()
        .map(|row| row.as_array().filter(|row| row.len() == c)?.iter().map(Value::as_f64).collect())
        .collect::<Option<_>>()?;

    // The counts with their totals.
    let corner = m("tablesRowsByColumns", &[("rows", row_name.clone()), ("columns", column_name.clone())]);
    let mut heads: Vec<(Value, &str)> = vec![(corner.clone(), "text")];
    heads.extend(column_labels.iter().map(|label| (text(label), "count")));
    heads.push((p("tablesAll"), "count"));
    let mut rows: Vec<Vec<Value>> = (0..r)
        .map(|i| {
            let mut cells = vec![text(&row_labels[i])];
            cells.extend(counts[i].iter().map(|&count| json!(count)));
            cells.push(json!(row_totals[i]));
            cells
        })
        .collect();
    let mut all = vec![p("tablesAll")];
    all.extend(column_totals.iter().map(|&total| json!(total)));
    all.push(json!(n));
    rows.push(all);
    tables.push(table(p("tablesCountsCaption"), &heads, rows));

    // Percents, worked out here from the counts.
    let percents = meta["percents"].as_str()?;
    if percents != "none" {
        let base = |i: Option<usize>, j: Option<usize>| match percents {
            "row" => i.map_or(n, |i| row_totals[i]),
            "column" => j.map_or(n, |j| column_totals[j]),
            _ => n,
        };
        let share = |count: f64, of: f64| if of > 0.0 { json!(100.0 * count / of) } else { Value::Null };
        let mut heads: Vec<(Value, &str)> = vec![(corner.clone(), "text")];
        heads.extend(column_labels.iter().map(|label| (text(label), "fixed2")));
        heads.push((p("tablesAll"), "fixed2"));
        let mut rows: Vec<Vec<Value>> = (0..r)
            .map(|i| {
                let mut cells = vec![text(&row_labels[i])];
                cells.extend((0..c).map(|j| share(counts[i][j], base(Some(i), Some(j)))));
                cells.push(share(row_totals[i], base(Some(i), None)));
                cells
            })
            .collect();
        let mut all = vec![p("tablesAll")];
        all.extend((0..c).map(|j| share(column_totals[j], base(None, Some(j)))));
        all.push(share(n, n));
        rows.push(all);
        let caption = match percents {
            "row" => "tablesRowPercents",
            "column" => "tablesColumnPercents",
            _ => "tablesTotalPercents",
        };
        tables.push(table(p(caption), &heads, rows));
    }
    let mut terms = vec![("tablesAll", "glossaryTablesAll")];
    if meta["expected"].as_bool()? {
        tables.push(grid_table("tablesExpectedCaption", &corner, &row_labels, &column_labels, "fixed3", &value["expected"])?);
        terms.push(("testExpected", "glossaryTablesExpected"));
    }
    if meta["contributions"].as_bool()? {
        tables.push(grid_table("tablesContributionsCaption", &corner, &row_labels, &column_labels, "fixed4", &value["contributions"])?);
        terms.push(("testContribution", "glossaryTablesContribution"));
    }
    if meta["residuals"].as_bool()? {
        tables.push(grid_table("tablesStandardizedCaption", &corner, &row_labels, &column_labels, "fixed3", &value["standardized"])?);
        tables.push(grid_table("tablesAdjustedCaption", &corner, &row_labels, &column_labels, "fixed3", &value["adjusted"])?);
        terms.push(("tablesStandardized", "glossaryTablesStandardized"));
        terms.push(("tablesAdjusted", "glossaryTablesAdjusted"));
    }

    // The tests.
    readings.push(m("tablesHypotheses", &[("rows", row_name.clone()), ("columns", column_name.clone())]));
    let pearson = &value["pearson"];
    if pearson.is_object() {
        let likelihood = &value["likelihood"];
        let row = |method: &str, test: &Value| vec![p(method), test["statistic"].clone(), test["df"].clone(), test["p"].clone()];
        tables.push(table(
            p("tablesChiSquareCaption"),
            &[(p("tablesTest"), "text"), (p("testChiSquare"), "fixed4"), (p("testDf"), "df"), (p("testPValue"), "p")],
            vec![row("tablesPearson", pearson), row("tablesLikelihood", likelihood)],
        ));
        terms.push(("tablesLikelihood", "glossaryTablesLikelihood"));
        if let Some(pv) = pearson["p"].as_f64() {
            let values = [
                ("p", p_value(&pearson["p"])),
                ("alpha", num("number", &json!(ALPHA))),
                ("rows", row_name.clone()),
                ("columns", column_name.clone()),
            ];
            readings.push(m(if pv < ALPHA { "tablesEvidence" } else { "tablesNoEvidence" }, &values));
        }
    } else {
        readings.push(p("tablesNoTest"));
    }
    if value["fisher"].is_number() {
        tables.push(table(p("tablesFisherCaption"), &[(p("testPValue"), "p")], vec![vec![value["fisher"].clone()]]));
        readings.push(m("tablesFisherNote", &[("p", p_value(&value["fisher"]))]));
        terms.push(("tablesFisher", "glossaryTablesFisher"));
    }
    let small = value["small"].as_f64()?;
    if small > 0.0 && pearson.is_object() {
        readings.push(m("tablesSmall", &[("k", num("count", &value["small"])), ("n", json!((r * c).to_string()))]));
    }
    if value["least"].as_f64().is_some_and(|least| least < 1.0) && pearson.is_object() {
        readings.push(m("tablesBelowOne", &[("least", num("fixed3", &value["least"]))]));
    }
    if value["missing"].as_f64()? > 0.0 {
        readings.push(m("tablesMissingRows", &[("k", num("count", &value["missing"]))]));
    }
    if r < row_levels.len() || c < column_levels.len() {
        readings.push(p("tablesDropped"));
    }
    terms.push(("testPValue", "glossaryTestP"));
    Some(terms)
}

fn read_fit(meta: &Value, value: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) -> Option<Vec<(&'static str, &'static str)>> {
    let labels = meta["labels"].as_array()?;
    let categories = value["categories"].as_array()?;
    if categories.is_empty() {
        return None;
    }
    let mut rows = Vec::new();
    for category in categories {
        let index = category["category"].as_u64()? as usize;
        let label = match labels.get(index)? {
            Value::Null => m("tablesRowK", &[("k", json!((index + 1).to_string()))]),
            label => text(label),
        };
        rows.push(vec![
            label,
            category["observed"].clone(),
            category["proportion"].clone(),
            category["expected"].clone(),
            category["contribution"].clone(),
        ]);
    }
    tables.push(table(
        p("testPoissonCounts"),
        &[
            (p("testCategory"), "text"),
            (p("testObserved"), "count"),
            (p("tablesTestProportion"), "sig6"),
            (p("testExpected"), "fixed4"),
            (p("testContribution"), "fixed4"),
        ],
        rows,
    ));
    tables.push(table(
        p("testChiSquareTest"),
        &[
            (p("analysisVariable"), "text"),
            (p("testN"), "count"),
            (p("testDf"), "df"),
            (p("testChiSquare"), "fixed4"),
            (p("testPValue"), "p"),
        ],
        vec![vec![text(&meta["name"]), value["N"].clone(), value["df"].clone(), value["statistic"].clone(), value["p"].clone()]],
    ));
    let k = categories.len();
    readings.push(match meta["test"].as_str()? {
        "equal" => m("tablesFitEqual", &[("k", json!(k.to_string()))]),
        "historical" => p("tablesFitHistorical"),
        _ => p("tablesFitSpecific"),
    });
    readings.push(p("tablesFitHypotheses"));
    match value["p"].as_f64() {
        Some(pv) => readings.push(m(
            if pv < ALPHA { "tablesFitEvidence" } else { "tablesFitNoEvidence" },
            &[("p", p_value(&value["p"])), ("alpha", num("number", &json!(ALPHA)))],
        )),
        None => readings.push(p("tablesFitNoTest")),
    }
    let small = value["small"].as_f64()?;
    if small * 5.0 > k as f64 {
        readings.push(m("testPoissonSmall", &[("k", json!((small as usize).to_string())), ("n", json!(k.to_string()))]));
    }
    if value["missing"].as_f64()? > 0.0 {
        readings.push(m("tablesMissingRows", &[("k", num("count", &value["missing"]))]));
    }
    Some(vec![
        ("tablesTestProportion", "glossaryTablesTestProportion"),
        ("testExpected", "glossaryTablesFitExpected"),
        ("testContribution", "glossaryTestContribution"),
        ("testPValue", "glossaryTestP"),
    ])
}

/// A Tally, Cross tabulation or Chi-square goodness-of-fit result, from the engine's output and the
/// builder's meta.
pub fn read_tables(command: &str, meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value.is_object() {
        return None;
    }
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    let terms = match command {
        "stat.tables.tally" => read_tally(&meta, &value, &mut tables, &mut readings)?,
        "stat.tables.cross-tabulation" => read_cross(&meta, &value, &mut tables, &mut readings)?,
        "stat.tables.chi-square-fit" => read_fit(&meta, &value, &mut tables, &mut readings)?,
        _ => return None,
    };
    let (plain, details) = crate::views::plain::tables::tables_story(command, &meta, &value);
    let result = json!({
        "kind": "test",
        "command": command,
        "decimals": 0,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
