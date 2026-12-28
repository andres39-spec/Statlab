//! Stat › Multivariate › Correspondence analysis (P11). The builder writes Show-code Python that
//! maps the table as the Rust engine does (statlab-engine's `correspondence.rs`): the counts and the
//! chi-square parts in exact fractions, the axes on 50-digit decimals; also the engine's input, and
//! the reader that turns its output into a "test" result with the maps.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::decimal_eigen::DECIMAL_EIGEN;
use super::descriptive::variable_name;
use super::graphs::{GroupIndex, group_index};
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::correspondence::{correspondence_readings, correspondence_story, names_of};

/// The most rows and columns of a table, and the most categories of all the variables together.
pub const MOST_CATEGORIES: usize = 100;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct CorrespondenceSettings {
    /// "raw" (a table made from two columns of categories), "table" (one typed in columns of
    /// counts) or "multiple" (several columns of categories).
    pub data: String,
    /// The rows of data's two category columns; for a typed table, the column of its rows' names.
    pub rows: Option<usize>,
    pub columns: Option<usize>,
    pub frequencies: Option<usize>,
    /// The typed table's columns.
    pub counts: Vec<usize>,
    pub variables: Vec<usize>,
    pub extra_variables: Vec<usize>,
    /// The supplementary rows and columns, by name, separated by semicolons.
    pub extra_rows: String,
    pub extra_columns: String,
    pub components: usize,
    /// "symmetric", "rows" (rows in principal, columns in standard coordinates) or "columns".
    pub map: String,
    /// Whether to show the table with its expected counts, residuals and profiles.
    pub tables: bool,
}

const HEADER: &str = r#"# Correspondence analysis, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and SciPy.
import decimal
import math
import operator
from decimal import Decimal
from fractions import Fraction

from scipy.special import gammaincc

"#;

/// What both analyses share, after the eigenvalues.
const COMMON: &str = r#"

def axes_of(gram):
    """The axes' inertias, those that are not 0 with the largest first, and their unit vectors."""
    values, vectors = eigen(gram)
    kept = [k for k, v in enumerate(values) if v > Decimal("1e-24") * values[0]]
    return [values[k] for k in kept], [vectors[k] for k in kept]


def turned(vector):
    """-1 if the first of the vector's largest is below 0, else 1."""
    big = max(abs(v) for v in vector)
    return -1 if next(v for v in vector if abs(v) >= big * (1 - Decimal("1e-9"))) < 0 else 1


def point(at, count, mass, distance, standard, share=True):
    """A point of the map from its standard coordinates on every axis."""
    known = distance > Fraction(1, 10**28)
    on = lambda f: [None if tied[k] else to_float(f(k)) for k in range(kept)]
    square = lambda k: inertias[k] * standard[k] ** 2 / dec(distance)
    out = {
        "at": at, "count": to_float(count), "mass": to_float(mass), "distance": to_float(distance) if known else 0.0,
        "coordinates": on(lambda k: inertias[k].sqrt() * standard[k]), "standard": on(lambda k: standard[k]),
        "correlations": on(square) if known else [None] * kept,
        "quality": to_float(sum(square(k) for k in range(kept))) if known and not any(tied[:kept]) else None,
    }
    if share:
        out["inertia"] = to_float(mass * distance / total)
        out["contributions"] = on(lambda k: dec(mass) * standard[k] ** 2)
    return out


def ties():
    return [any(j != k and abs(v - w) <= Decimal("1e-9") * inertias[0] for j, w in enumerate(inertias)) for k, v in enumerate(inertias)]


def show(points, names):
    for at, own in zip(points, names):
        where = "  ".join("       *" if v is None else f"{v:8.3f}" for v in at["coordinates"])
        print(f"{own:>24}  {where}")
"#;

const SIMPLE: &str = r#"
if any(v is not None and v < 0 for row in counts or [frequencies or []] for v in row):
    raise ValueError("A count cannot be below 0.")
sizes = [v for row in counts or [frequencies or []] for v in row if v]
if sizes and min(sizes) < 1e-15 * max(sizes):
    raise ValueError("The counts are too far apart in size: beside the largest, the smallest are nothing.")
left_out = blanks = 0
if counts is not None:
    cells = [[Fraction(v or 0) for v in row] for row in counts]  # a blank cell counts as 0
    blanks = sum(v is None for row in counts for v in row)
else:
    cells = [[Fraction(0)] * len(column_names) for _ in row_names]
    for i, j, times in zip(row_codes, column_codes, frequencies or [1] * len(row_codes)):
        if i is None or j is None or times is None:
            left_out += 1
        else:
            cells[i][j] += Fraction(times)
if len(row_names) > 100 or len(column_names) > 100:
    raise ValueError("Correspondence analysis takes at most 100 rows and 100 columns.")
# A category with no count anywhere is not there; the supplementary ones are placed afterwards.
here = [i for i, row in enumerate(cells) if sum(row) > 0]
there = [j for j in range(len(column_names)) if sum(row[j] for row in cells) > 0]
rows, extra_rows = [i for i in here if i not in supplementary_rows], [i for i in here if i in supplementary_rows]
columns, extra_columns = [j for j in there if j not in supplementary_columns], [j for j in there if j in supplementary_columns]
if len(rows) < 2 or len(columns) < 2:
    raise ValueError("Correspondence analysis needs at least two rows and two columns with counts, besides the supplementary ones.")
for i in here:
    if sum(cells[i][j] for j in columns) == 0:
        raise ValueError(f"{row_names[i]} has no counts in the categories analyzed, so it has no profile: leave it out.")
for j in there:
    if sum(cells[i][j] for i in rows) == 0:
        raise ValueError(f"{column_names[j]} has no counts in the categories analyzed, so it has no profile: leave it out.")

table = [[cells[i][j] for j in columns] for i in rows]
row_totals, column_totals = [sum(row) for row in table], [sum(column) for column in zip(*table)]
n = sum(row_totals)
r, c = [v / n for v in row_totals], [v / n for v in column_totals]
# Each cell's gap from independence and its part of the inertia, chi-square over n.
gaps = [[v / n - a * b for v, b in zip(row, c)] for row, a in zip(table, r)]
parts = [[gap * gap / (a * b) for gap, b in zip(row, c)] for row, a in zip(gaps, r)]
total = sum(map(sum, parts))
if total <= Fraction(1, 10**28):
    raise ValueError("Every row has the same profile: the rows and columns are independent in this table, so there is nothing to map.")
s = [[dec(gap) / dec(a * b).sqrt() for gap, b in zip(row, c)] for row, a in zip(gaps, r)]

# The axes, from the cross products of the smaller side; the other side's vectors through s.
across = [list(column) for column in zip(*s)]
by_rows = len(rows) <= len(columns)
small, large = (s, across) if by_rows else (across, s)
inertias, near = axes_of([[sum(map(operator.mul, a, b)) for b in small] for a in small])
far = [[sum(map(operator.mul, line, v)) / inertia.sqrt() for line in large] for v, inertia in zip(near, inertias)]
left, right = (near, far) if by_rows else (far, near)
tied, kept = ties(), min(components, len(inertias))
signs = [turned(u) for u in left]
row_standard = [[sign * u[i] / dec(a).sqrt() for u, sign in zip(left, signs)] for i, a in enumerate(r)]
column_standard = [[sign * v[j] / dec(b).sqrt() for v, sign in zip(right, signs)] for j, b in enumerate(c)]


def extra(at, line, masses, others):
    """A supplementary line, by its profile less the average one."""
    gap = [v / sum(line) - mass for v, mass in zip(line, masses)]
    distance = sum(v * v / mass for v, mass in zip(gap, masses))
    standard = [sum(dec(v) * other[k] for v, other in zip(gap, others)) / inertias[k].sqrt() for k in range(len(inertias))]
    return point(at, sum(line), sum(line) / n, distance, standard, share=False)


chi, df = total * n, (len(rows) - 1) * (len(columns) - 1)
whole = all(v.denominator == 1 for row in table for v in row)
result = {
    "n": to_float(n), "leftOut": left_out, "blanks": blanks, "chiSquare": to_float(chi), "df": df,
    "p": float(gammaincc(df / 2, float(chi) / 2)) if whole else None, "inertia": to_float(total),
    "axes": [{"inertia": to_float(v), "share": to_float(v / dec(total)), "tied": t} for v, t in zip(inertias, tied)], "components": kept,
    "rows": [point(at, row_totals[i], r[i], sum(parts[i]) / r[i], row_standard[i]) for i, at in enumerate(rows)],
    "columns": [point(at, column_totals[j], c[j], sum(row[j] for row in parts) / c[j], column_standard[j]) for j, at in enumerate(columns)],
    "extraRows": [extra(i, [cells[i][j] for j in columns], c, column_standard) for i in extra_rows],
    "extraColumns": [extra(j, [cells[i][j] for i in rows], r, row_standard) for j in extra_columns],
    "table": [[to_float(v) for v in row] for row in table],
    "expected": [[to_float(n * a * b) for b in c] for a in r],
    "residuals": [[to_float(v * dec(n).sqrt()) for v in row] for row in s],
}
print(f"Chi-square = {result['chiSquare']:.4f} with {df} degrees of freedom" + (f", p = {result['p']:.4g}" if whole else ""))
print("Inertia by axis: " + ", ".join(f"{a['inertia']:.4f} ({100 * a['share']:.1f}%)" for a in result["axes"]))
show(result["rows"] + result["extraRows"], [row_names[i] for i in rows + extra_rows])
show(result["columns"] + result["extraColumns"], [column_names[j] for j in columns + extra_columns])
"#;

const MULTIPLE: &str = r#"
active = [at for at, v in enumerate(variables) if not v["supplementary"]]
if len(active) < 2:
    raise ValueError("Multiple correspondence analysis needs at least two variables besides the supplementary ones.")
q, given = len(active), len(variables[0]["codes"])
if any(v is not None and v < 0 for v in frequencies or []):
    raise ValueError("A count cannot be below 0.")
sizes = [v for v in frequencies or [] if v]
if sizes and min(sizes) < 1e-15 * max(sizes):
    raise ValueError("The counts are too far apart in size: beside the largest, the smallest are nothing.")
weights = [None if v is None else Fraction(v) for v in frequencies or [1] * given]
whole = [i for i in range(given) if weights[i] is not None and all(variables[at]["codes"][i] is not None for at in active)]
left_out, used = given - len(whole), [i for i in whole if weights[i] > 0]
n = sum(weights[i] for i in used)
if not used:
    raise ValueError("No row has a value in every variable.")
categories, extras = [], []
for at, v in enumerate(variables):
    met = sorted({v["codes"][i] for i in used} - {None})
    if not v["supplementary"] and len(met) < 2:
        raise ValueError(f"{v['name']} has a single category among the rows used, so it tells nothing: leave it out.")
    (extras if v["supplementary"] else categories).extend((at, level) for level in met)
if max(len(categories), len(extras)) > 100:
    raise ValueError("Multiple correspondence analysis takes at most 100 categories in all.")

# How often each pair of categories meets (Burt's table), and with each supplementary one.
members = {category: {i for i in used if variables[category[0]]["codes"][i] == category[1]} for category in categories + extras}
together = lambda a, b: sum(weights[i] for i in members[a] & members[b])
burt = [[together(a, b) for b in categories] for a in categories]
own = [burt[j][j] for j in range(len(categories))]
masses = [v / (n * q) for v in own]
total = Fraction(len(categories), q) - 1
gram = [[dec((n * burt[a][b] - own[a] * own[b]) / (n * q)) / dec(own[a] * own[b]).sqrt() for b in range(len(own))] for a in range(len(own))]
inertias, vectors = axes_of(gram)
tied, kept = ties(), min(components, len(inertias))
standard = [[turned(v) * v[j] / dec(mass).sqrt() for v in vectors] for j, mass in enumerate(masses)]
points = [{**point(level, own[j], masses[j], n / own[j] - 1, standard[j]), "variable": at} for j, (at, level) in enumerate(categories)]
extra_points = []
for at, level in extras:
    # The average place of its rows, each the average of its answers.
    beside = [together((at, level), b) for b in categories]
    count = sum(beside) / q
    where = [sum(dec(v) * line[k] for v, line in zip(beside, standard)) / (dec(count) * q * inertias[k]) for k in range(len(inertias))]
    extra_points.append({**point(level, count, count / n, n / count - 1, where, share=False), "variable": at})

# The inertias adjusted for what each question shares with itself (Greenacre).
stretch, floor = Decimal(q) / (q - 1), Decimal(1) / q
adjusted = [(stretch * (v - floor)) ** 2 if (v - floor) * q > Decimal("1e-9") else None for v in inertias]
adjusted_total = stretch * (sum(v * v for v in inertias) - dec(total) / q)
result = {
    "n": to_float(n), "leftOut": left_out, "used": len(used), "inertia": to_float(total),
    "axes": [{"inertia": to_float(v), "share": to_float(v / dec(total)), "tied": t, "adjusted": a and to_float(a),
              "adjustedShare": a and to_float(a / adjusted_total)} for v, t, a in zip(inertias, tied, adjusted)],
    "components": kept, "columns": points, "extraColumns": extra_points,
}
print("Inertia by axis: " + ", ".join(f"{a['inertia']:.4f} ({100 * a['share']:.1f}%)" for a in result["axes"]))
show(points + extra_points, [f"{variables[at]['name']}: {variables[at]['levels'][level]}" for at, level in categories + extras])
"#;

/// Items as a Python list's lines.
fn lines(items: Vec<String>) -> String {
    items.chunks(16).map(|chunk| chunk.join(", ")).collect::<Vec<_>>().join(",\n    ")
}

fn python_codes(codes: &[Option<usize>]) -> String {
    lines(codes.iter().map(|code| code.map_or_else(|| "None".to_owned(), |k| k.to_string())).collect())
}

fn python_numbers(values: &[Option<f64>]) -> String {
    lines(values.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect())
}

/// The names between the semicolons, each found among these.
fn named(text: &str, names: &[String], what: &str) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for name in text.split(';').map(str::trim).filter(|name| !name.is_empty()) {
        let at = names.iter().position(|own| own.trim() == name).ok_or_else(|| {
            if what == "row" {
                format!("No row of the table is called {name}.")
            } else {
                format!("No column of the table is called {name}.")
            }
        })?;
        if !out.contains(&at) {
            out.push(at);
        }
    }
    Ok(out)
}

/// A column of numbers, as long as the other columns.
fn numbers_of(worksheet: &Worksheet, column: usize, rows: usize) -> Vec<Option<f64>> {
    let values = values_of(worksheet, column);
    (0..rows).map(|i| values.get(i).and_then(finite)).collect()
}

fn index_of(worksheet: &Worksheet, column: Option<usize>, regional: Regional, natural: Natural) -> Result<GroupIndex, String> {
    group_index(worksheet, column, regional, natural)
        .ok_or_else(|| "Choose a column for the table's rows and another for its columns.".to_owned())
}

fn padded(codes: &[Option<usize>], rows: usize) -> Vec<Option<usize>> {
    (0..rows).map(|i| codes.get(i).copied().flatten()).collect()
}

/// The run of a correspondence analysis: its Python, its meta and the engine's input.
pub fn correspondence_script(
    worksheet: &Worksheet,
    settings: &CorrespondenceSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let mut code = HEADER.to_owned();
    let analysis = if settings.data == "multiple" { "multiple" } else { "simple" };
    let mut input = json!({ "analysis": analysis, "components": settings.components });
    let mut meta = json!({
        "analysis": analysis,
        "map": settings.map,
        "tables": settings.tables,
    });
    let weights = |rows: usize| settings.frequencies.map(|column| numbers_of(worksheet, column, rows));
    let python_weights = |weights: &Option<Vec<Option<f64>>>| {
        weights.as_ref().map_or_else(|| "None".to_owned(), |weights| format!("[\n    {},\n]", python_numbers(weights)))
    };
    if analysis == "multiple" {
        let of = |column: usize| -> Result<GroupIndex, String> { index_of(worksheet, Some(column), regional, natural) };
        let mut variables = Vec::new();
        for (columns, extra) in [(&settings.variables, false), (&settings.extra_variables, true)] {
            for &column in columns {
                variables.push((of(column)?, extra));
            }
        }
        let length = settings.frequencies.map_or(0, |column| values_of(worksheet, column).len());
        let rows = variables.iter().map(|(index, _)| index.of.len()).fold(length, usize::max);
        let frequencies = weights(rows);
        code.push_str(
            "# The variables: their categories and each row's by its place among them (None where missing); a\n# supplementary one is placed on the map but does not draw it.\nvariables = [\n",
        );
        for (index, extra) in &variables {
            code.push_str(&format!(
                "    {{\"name\": {}, \"supplementary\": {}, \"levels\": {}, \"codes\": [\n    {},\n    ]}},\n",
                json_text(&index.name),
                super::py_bool(*extra),
                json_texts(&index.labels),
                python_codes(&padded(&index.of, rows)),
            ));
        }
        code.push_str(&format!(
            "]\n# How many times each row counts (None: once each), and how many axes to give.\nfrequencies = {}\ncomponents = {}\n",
            python_weights(&frequencies),
            settings.components,
        ));
        input["variables"] = variables
            .iter()
            .map(|(index, extra)| json!({ "name": index.name, "levels": index.labels, "codes": padded(&index.of, rows), "extra": extra }))
            .collect();
        input["frequencies"] = json!(frequencies);
        meta["variables"] =
            variables.iter().map(|(index, extra)| json!({ "name": index.name, "levels": index.labels, "extra": extra })).collect();
        code.push_str(DECIMAL_EIGEN);
        code.push_str(COMMON);
        code.push_str(MULTIPLE);
        return Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input });
    }

    let (row_names, column_names): (Vec<String>, Vec<String>);
    if settings.data == "table" {
        let labels = settings.rows.and_then(|column| group_index(worksheet, Some(column), regional, natural));
        let columns: Vec<_> = settings.counts.iter().map(|&column| values_of(worksheet, column)).collect();
        let last = columns.iter().map(|c| c.iter().rposition(|v| finite(v).is_some()).map_or(0, |at| at + 1)).max().unwrap_or(0);
        row_names = (0..last)
            .map(|i| {
                let label = labels.as_ref().and_then(|index| index.of.get(i).copied().flatten().map(|k| index.labels[k].clone()));
                label.unwrap_or_else(|| (i + 1).to_string())
            })
            .collect();
        column_names = settings.counts.iter().map(|&column| variable_name(worksheet, column)).collect();
        let counts: Vec<Vec<Option<f64>>> =
            (0..last).map(|i| columns.iter().map(|column| column.get(i).and_then(finite)).collect()).collect();
        code.push_str(&format!(
            "# The table's rows and columns, and its counts row by row (None for a blank cell).\nrow_names = {}\ncolumn_names = {}\ncounts = [\n{}]\nrow_codes = column_codes = frequencies = None\n",
            json_texts(&row_names),
            json_texts(&column_names),
            counts.iter().map(|row| format!("    [{}],\n", python_numbers(row))).collect::<String>(),
        ));
        input["counts"] = json!(counts);
        meta["rowTitle"] = json!(labels.map(|index| index.name));
        meta["columnTitle"] = Value::Null;
    } else {
        if settings.rows.is_none() || settings.columns.is_none() {
            return Err("Choose a column for the table's rows and another for its columns.".to_owned());
        }
        let across = index_of(worksheet, settings.rows, regional, natural)?;
        let down = index_of(worksheet, settings.columns, regional, natural)?;
        let length = settings.frequencies.map_or(0, |column| values_of(worksheet, column).len());
        let rows = across.of.len().max(down.of.len()).max(length);
        let frequencies = weights(rows);
        let (row_codes, column_codes) = (padded(&across.of, rows), padded(&down.of, rows));
        code.push_str(&format!(
            "# The rows of data that make the table: each one's row and column by their places among the names\n# (None where missing), and how many times it counts (None: once each).\nrow_names = {}\ncolumn_names = {}\nrow_codes = [\n    {},\n]\ncolumn_codes = [\n    {},\n]\nfrequencies = {}\ncounts = None\n",
            json_texts(&across.labels),
            json_texts(&down.labels),
            python_codes(&row_codes),
            python_codes(&column_codes),
            python_weights(&frequencies),
        ));
        input["rowCodes"] = json!(row_codes);
        input["columnCodes"] = json!(column_codes);
        input["frequencies"] = json!(frequencies);
        meta["rowTitle"] = json!(across.name);
        meta["columnTitle"] = json!(down.name);
        (row_names, column_names) = (across.labels, down.labels);
    }
    let extra_rows = named(&settings.extra_rows, &row_names, "row")?;
    let extra_columns = named(&settings.extra_columns, &column_names, "column")?;
    let places = |list: &[usize]| list.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
    code.push_str(&format!(
        "# The supplementary rows and columns, by their places: put on the map without drawing it; and how\n# many axes to give.\nsupplementary_rows, supplementary_columns = [{}], [{}]\ncomponents = {}\n",
        places(&extra_rows),
        places(&extra_columns),
        settings.components,
    ));
    code.push_str(DECIMAL_EIGEN);
    code.push_str(COMMON);
    code.push_str(SIMPLE);
    input["rowNames"] = json!(row_names);
    input["columnNames"] = json!(column_names);
    input["extraRows"] = json!(extra_rows);
    input["extraColumns"] = json!(extra_columns);
    meta["rowNames"] = json!(row_names);
    meta["columnNames"] = json!(column_names);
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The most axes whose coordinates a table lists.
const MOST_SHOWN: usize = 10;

/// Correspondence analysis's result, from the engine's output and the builder's meta.
pub fn read_correspondence(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let multiple = meta["analysis"] == json!("multiple");
    let axes = value["axes"].as_array()?.clone();
    let kept = value["components"].as_u64()? as usize;
    if axes.is_empty() || kept == 0 || kept > axes.len() || (!multiple && !value["rows"].is_array()) {
        return None;
    }
    let f = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let title = |key: &str, other: &str| meta[key].as_str().map_or_else(|| p(other), |name| m("testText", &[("text", json!(name))]));
    let mut tables = Vec::new();

    if !multiple {
        // Weights need not be whole numbers.
        let total = if f(&value["n"]).fract() == 0.0 { "count" } else { "data" };
        tables.push(table(
            p("crsTest"),
            &[(p("crsChi"), "fixed2"), (p("crsDf"), "count"), (p("crsP"), "p"), (p("crsTotal"), total), (p("crsInertia"), "sig4")],
            vec![vec![value["chiSquare"].clone(), value["df"].clone(), value["p"].clone(), value["n"].clone(), value["inertia"].clone()]],
        ));
    }

    // The axes.
    let mut heads = vec![(p("crsAxis"), "count"), (p("crsInertia"), "sig4"), (p("crsPercent"), "fixed1"), (p("crsCumulative"), "fixed1")];
    if multiple {
        heads.extend([(p("crsAdjusted"), "sig4"), (p("crsAdjustedPercent"), "fixed1")]);
    }
    let mut running = 0.0;
    let rows = axes
        .iter()
        .enumerate()
        .map(|(k, axis)| {
            let share = 100.0 * f(&axis["share"]);
            running += share;
            let mut row = vec![json!(k + 1), axis["inertia"].clone(), json!(share), json!(running.min(100.0))];
            if multiple {
                row.extend([axis["adjusted"].clone(), axis["adjustedShare"].as_f64().map_or(Value::Null, |v| json!(100.0 * v))]);
            }
            row
        })
        .collect();
    tables.push(table(p("crsAxes"), &heads, rows));

    // The points of each kind.
    let shown = kept.min(MOST_SHOWN);
    let axis_head = |key: &str, k: usize| m(key, &[("k", num("count", &json!(k + 1)))]);
    let mut points_table = |caption: Value, key: &str, active: bool| {
        let points = value[key].as_array().cloned().unwrap_or_default();
        if points.is_empty() {
            return;
        }
        let names = names_of(&meta, &points, matches!(key, "rows" | "extraRows"));
        let mut heads = Vec::new();
        if multiple {
            heads.push((p("crsVariable"), "text"));
        }
        heads.extend([(p("crsCategory"), "text"), (p("crsQuality"), "fixed3")]);
        if active {
            heads.extend([(p("crsMass"), "fixed3"), (p("crsShare"), "fixed3")]);
        }
        for k in 0..shown {
            heads.extend([(axis_head("crsCoordinate", k), "fixed3"), (axis_head("crsCorrelation", k), "fixed3")]);
            if active {
                heads.push((axis_head("crsContribution", k), "fixed3"));
            }
        }
        let rows = points
            .iter()
            .zip(&names)
            .map(|(point, name)| {
                let mut row = Vec::new();
                if let Some(variable) = &name.variable {
                    row.push(json!(variable));
                }
                row.extend([json!(name.level), point["quality"].clone()]);
                if active {
                    row.extend([point["mass"].clone(), point["inertia"].clone()]);
                }
                for k in 0..shown {
                    row.extend([point["coordinates"][k].clone(), point["correlations"][k].clone()]);
                    if active {
                        row.push(point["contributions"][k].clone());
                    }
                }
                row
            })
            .collect();
        tables.push(table(caption, &heads, rows));
    };
    if multiple {
        points_table(p("crsCategories"), "columns", true);
        points_table(p("crsExtraCategories"), "extraColumns", false);
    } else {
        let of = |key: &str, title: Value| m(key, &[("name", title)]);
        let (across, down) = (title("rowTitle", "crsRowsName"), title("columnTitle", "crsColumnsName"));
        points_table(of("crsRowPoints", across.clone()), "rows", true);
        points_table(of("crsColumnPoints", down.clone()), "columns", true);
        points_table(of("crsExtraRowPoints", across), "extraRows", false);
        points_table(of("crsExtraColumnPoints", down), "extraColumns", false);
    }

    // The table, what independence expects, the residuals and the profiles.
    if meta["tables"] == json!(true) && !multiple {
        let counts = value["table"].as_array()?;
        let row_names = names_of(&meta, value["rows"].as_array()?, true);
        let column_names = names_of(&meta, value["columns"].as_array()?, false);
        let cell = |i: usize, j: usize| f(&counts[i][j]);
        let row_total = |i: usize| (0..column_names.len()).map(|j| cell(i, j)).sum::<f64>();
        let column_total = |j: usize| (0..row_names.len()).map(|i| cell(i, j)).sum::<f64>();
        let mut grid = |caption: &str, format: &'static str, of: &dyn Fn(usize, usize) -> Value, total: Option<&str>| {
            let mut heads = vec![(title("rowTitle", "crsRowsName"), "text")];
            heads.extend(column_names.iter().map(|name| (m("testText", &[("text", json!(name.level))]), format)));
            if let Some(total) = total {
                heads.push((p(total), format));
            }
            let mut rows: Vec<Vec<Value>> = row_names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let mut row = vec![json!(name.level)];
                    row.extend((0..column_names.len()).map(|j| of(i, j)));
                    if total == Some("crsTotal") {
                        row.push(json!(row_total(i)));
                    } else if total.is_some() {
                        row.push(json!(100.0));
                    }
                    row
                })
                .collect();
            if caption == "crsCounts" {
                let mut row = vec![p("crsTotal")];
                row.extend((0..column_names.len()).map(|j| json!(column_total(j))));
                row.push(value["n"].clone());
                rows.push(row);
            }
            tables.push(table(p(caption), &heads, rows));
        };
        grid("crsCounts", "number", &|i, j| counts[i][j].clone(), Some("crsTotal"));
        grid("crsExpected", "fixed2", &|i, j| value["expected"][i][j].clone(), None);
        grid("crsResiduals", "fixed2", &|i, j| value["residuals"][i][j].clone(), None);
        grid("crsRowProfiles", "fixed1", &|i, j| json!(100.0 * cell(i, j) / row_total(i)), None);
        grid("crsColumnProfiles", "fixed1", &|i, j| json!(100.0 * cell(i, j) / column_total(j)), None);
    }

    // The maps: the first two axes, and the third against them where it was asked for.
    let mut maps = Vec::new();
    let pairs: &[(usize, usize)] = match kept {
        0 | 1 => &[],
        2 => &[(0, 1)],
        _ => &[(0, 1), (0, 2), (1, 2)],
    };
    for &(a, b) in pairs {
        if axes[a]["tied"] == json!(true) || axes[b]["tied"] == json!(true) {
            continue;
        }
        let place = |points: &Value, coordinates: &str| -> Vec<Value> {
            points.as_array().into_iter().flatten().map(|point| json!([point[coordinates][a], point[coordinates][b]])).collect()
        };
        let mut sets = Vec::new();
        if multiple {
            let columns = value["columns"].as_array()?;
            let extras = value["extraColumns"].as_array()?;
            let (names, extra_names) = (names_of(&meta, columns, false), names_of(&meta, extras, false));
            for (points, names, extra) in [(columns, &names, false), (extras, &extra_names, true)] {
                let places = place(&json!(points), "coordinates");
                let mut at = 0;
                while at < points.len() {
                    let end = at + points[at..].iter().take_while(|point| point["variable"] == points[at]["variable"]).count();
                    let variable = names[at].variable.clone().unwrap_or_default();
                    sets.push(json!({
                        "name": if extra { m("crsExtraSet", &[("name", json!(variable))]) } else { json!(variable) },
                        "points": places[at..end],
                        "names": names[at..end].iter().map(|name| name.short.clone()).collect::<Vec<_>>(),
                    }));
                    at = end;
                }
            }
        } else {
            let on = |standard: &str| if meta["map"] == json!(standard) { "standard" } else { "coordinates" };
            for (key, extra, coordinates, own, fallback) in [
                ("rows", false, on("columns"), "rowTitle", "crsRowsName"),
                ("columns", false, on("rows"), "columnTitle", "crsColumnsName"),
                ("extraRows", true, on("columns"), "rowTitle", "crsRowsName"),
                ("extraColumns", true, on("rows"), "columnTitle", "crsColumnsName"),
            ] {
                let points = value[key].as_array()?;
                if points.is_empty() {
                    continue;
                }
                let name = title(own, fallback);
                sets.push(json!({
                    "name": if extra { m("crsExtraSet", &[("name", name)]) } else { name },
                    "points": place(&value[key], coordinates),
                    "names": names_of(&meta, points, matches!(key, "rows" | "extraRows")).into_iter().map(|name| name.short).collect::<Vec<_>>(),
                }));
            }
        }
        let axis = |k: usize| {
            m("crsAxisShare", &[("k", num("count", &json!(k + 1))), ("share", num("fixed1", &json!(100.0 * f(&axes[k]["share"]))))])
        };
        maps.push(json!({
            "title": p(match (multiple, meta["map"].as_str()) {
                (true, _) => "crsCategoryMap",
                (_, Some("rows")) => "crsRowMap",
                (_, Some("columns")) => "crsColumnMap",
                _ => "crsSymmetricMap",
            }),
            "xTitle": axis(a),
            "yTitle": axis(b),
            "square": true,
            "sets": sets,
            "key": p(match (multiple, meta["map"].as_str()) {
                (true, _) => "crsCategoryKey",
                (_, Some("rows")) => "crsRowKey",
                (_, Some("columns")) => "crsColumnKey",
                _ => "crsSymmetricKey",
            }),
        }));
    }

    let (plain, details) = correspondence_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.multivariate.correspondence",
        "plain": plain,
        "details": details,
        "decimals": 3,
        "tables": tables,
        "pointMaps": maps,
        "readings": correspondence_readings(&meta, &value),
        "glossary": glossary(&[
            ("crsInertiaWord", "glossaryCrsInertia"),
            ("crsMassWord", "glossaryCrsMass"),
            ("crsQualityWord", "glossaryCrsQuality"),
            ("crsContributionWord", "glossaryCrsContribution"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
