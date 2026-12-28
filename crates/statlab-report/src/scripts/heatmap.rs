//! Graph › Advanced › Heatmap (P10): the Show-code Python that works the cells, the order and the
//! color bands out as the Rust engine does (statlab-engine's `heatmap.rs`), the same data for the
//! engine, and the reader that turns the engine's output into a "test" result with its map.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, describe_code, python_values, variable_name};
use super::graphs::GroupIndex;
use super::tables::{engine_factor, factor, python_factor};
use super::{Built, Natural, PythonScript, fill, values_of};

/// The most categories on each axis, as the engine's `MOST_LEVELS`.
pub const MOST_LEVELS: usize = 200;
/// The largest table of cells written beside the map: past it the means of each row and column are.
const MOST_TABLE_ROWS: usize = 60;
const MOST_TABLE_COLUMNS: usize = 12;
/// How many cells resting on few rows are listed.
const MOST_LISTED: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub struct HeatmapSettings {
    pub rows: usize,
    pub columns: usize,
    /// None counts the rows.
    pub values: Option<usize>,
    /// `mean`, `median`, `sum`, `count`, `minimum`, `maximum` or `stdev`.
    pub statistic: String,
    /// `data` (as they first appear), `natural`, `mean` or `cluster`.
    pub row_order: String,
    pub column_order: String,
    /// `sequential` or `diverging`.
    pub scale: String,
    pub center: Option<f64>,
    pub low: Option<f64>,
    pub high: Option<f64>,
    /// Whether the values are written in the cells.
    pub show: bool,
}

const HEADER: &str = r#"# Heatmap of ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import math
from fractions import Fraction

import numpy as np

nan = float("nan")

# The categories down the side and across, and each row's by its place in those lists (None where
# the row has none).
row_names = ${rowNames}
row_of = ${rowOf}
column_names = ${columnNames}
column_of = ${columnOf}

# The values (nan marks a missing one), or None to count the rows.
values = ${values}
statistic = "${statistic}"
# "given" keeps the order above, "mean" puts the highest mean first, "cluster" puts lines alike
# side by side.
row_order = "${rowOrder}"
column_order = "${columnOrder}"
# A diverging scale's center (None for a sequential scale), and the caps on the scale's ends.
center = ${center}
low = ${low}
high = ${high}


"#;

pub(super) const CODE: &str = r#"


def mean(values):
    """The mean in exact fractions, rounded once; None of no values."""
    values = [Fraction(v) for v in values if v is not None]
    return float(sum(values) / len(values)) if values else None


def statistic_of(values):
    if statistic == "count":
        return float(len(values))
    if not values:
        return None
    if statistic == "mean":
        return mean(values)
    if statistic == "sum":
        return math.fsum(values)
    if statistic == "stdev" and len(values) < 2:
        return None
    names = {"median": "Median", "minimum": "Minimum", "maximum": "Maximum", "stdev": "StDev"}
    return float(describe(values)[names[statistic]])


def clustered(lines):
    """The lines' order by average linkage on the distances between their cells, over the cells
    both have, scaled up for those they lack; two that share none are as far as the farthest pair."""
    n = len(lines)
    if n < 3:
        return list(range(n))
    d = []
    for i in range(n):
        for j in range(i + 1, n):
            squares = [(a - b) * (a - b) for a, b in zip(lines[i], lines[j]) if a is not None and b is not None]
            d.append(math.sqrt(len(lines[i]) / len(squares) * math.fsum(squares)) if squares else None)
    farthest = max((v for v in d if v is not None), default=0.0)
    return leaf_order(n, amalgamate(n, [farthest if v is None else v for v in d]))


def places(order, means, lines):
    if order == "mean":
        return sorted(range(len(means)), key=lambda i: math.inf if means[i] is None else -means[i])
    return clustered(lines) if order == "cluster" else list(range(len(means)))


def steps(size):
    """The round steps 1, 2, 2.5 and 5 times each power of 10, rising: (digits, power of 10)."""
    e = math.floor(math.log10(size)) - 3
    while True:
        for c10 in (10, 20, 25, 50):
            yield c10, e
        e += 1


def decimal(k, e):
    return float(f"{k}e{e}")


def sequential_breaks(low, high):
    """Every multiple of the smallest round step with at most 6 of them strictly inside the scale."""
    size = high - low
    if not size > 0:
        return []
    for c10, e in steps(size):
        step = decimal(c10, e - 1)
        if step == 0 or size / step > 8:
            continue
        k, breaks = math.floor(low / step) - 1, []
        while (at := decimal(k * c10, e - 1)) < high and len(breaks) <= 6:
            if at > low and at not in breaks[-1:]:
                breaks.append(at)
            k += 1
        if len(breaks) <= 6:
            return breaks


def diverging_breaks(center, half):
    """center ± step·(k − 1/2), at most 4 each way, for the smallest round step that reaches."""
    if not half > 0:
        return []
    for c10, e in steps(half):
        step = decimal(c10, e - 1)
        if step == 0 or half / step > 4.5:
            continue
        arm = [at for at in (decimal((2 * k - 1) * 5 * c10, e - 2) for k in range(1, 5)) if at < half]
        breaks = [center - at for at in reversed(arm)] + [center + at for at in arm]
        return [b for i, b in enumerate(breaks) if i == 0 or b != breaks[i - 1]]


if max(len(row_names), len(column_names)) > 200:
    raise ValueError("A heatmap takes at most 200 categories on each axis.")
if low is not None and high is not None and low >= high:
    raise ValueError("The low end of the scale must be below the high end.")

# Each pairing's values. A row without a category or a value is left out.
cells, n, missing = {}, 0, 0
for k in range(max(len(row_of), len(column_of), 0 if values is None else len(values))):
    i = row_of[k] if k < len(row_of) else None
    j = column_of[k] if k < len(column_of) else None
    if values is None:
        v = None if i is None or j is None else 1.0
    else:
        v = values[k] if k < len(values) and not math.isnan(values[k]) else None
    if i is None or j is None or v is None:
        missing += any(x is not None for x in (i, j, v))
        continue
    cells.setdefault((i, j), []).append(v)
    n += 1
if n == 0:
    raise ValueError("No row has a row category, a column category and a value.")
if values is None:
    statistic = "count"
rows = sorted({i for i, _ in cells})
columns = sorted({j for _, j in cells})
grid = [[statistic_of(cells.get((i, j), [])) for j in columns] for i in rows]
present = [v for line in grid for v in line if v is not None]
if not present:
    raise ValueError("A standard deviation needs at least two values in a cell, and no cell has two.")
smallest, largest = min(present), max(present)
if not math.isfinite(largest - smallest) or not math.isfinite(math.fsum(present)):
    raise ValueError("The values are too large to work out.")
row_means = [mean(line) for line in grid]
column_means = [mean(line) for line in zip(*grid)]
# The distances take the departures from the lowest value in units of a power of two (exact).
shift = -math.floor(math.log2(largest - smallest)) if largest > smallest else 0
small = [[None if v is None else math.ldexp(v - smallest, shift) for v in line] for line in grid]
down = places(row_order, row_means, small)
across = places(column_order, column_means, [list(line) for line in zip(*small)])
rows, columns = [rows[i] for i in down], [columns[j] for j in across]
grid = [[grid[i][j] for j in across] for i in down]
counts = [[len(cells.get((i, j), [])) for j in columns] for i in rows]


def extreme(sign):
    """The highest (sign 1) or lowest (−1) cell, the first of them where several tie."""
    at = [(i, j) for i in range(len(rows)) for j in range(len(columns)) if grid[i][j] is not None]
    i, j = max(at, key=lambda at: sign * grid[at[0]][at[1]])
    return {
        "row": rows[i], "column": columns[j], "value": grid[i][j], "count": counts[i][j], "ties": present.count(grid[i][j]),
        "rowRest": mean([v for k, v in enumerate(grid[i]) if k != j]),
        "columnRest": mean([line[j] for k, line in enumerate(grid) if k != i]),
    }


bottom, top = smallest if low is None else low, largest if high is None else high
if center is None:
    breaks = sequential_breaks(bottom, top)
else:
    breaks = diverging_breaks(center, max(abs(top - center), abs(bottom - center)))
resting = [c for line, held in zip(grid, counts) for v, c in zip(line, held) if v is not None] if values is not None else []
result = {
    "N": n, "missing": missing, "rows": rows, "columns": columns, "values": grid, "counts": counts,
    "rowMeans": [row_means[i] for i in down], "columnMeans": [column_means[j] for j in across], "grand": mean(present),
    "highest": extreme(1), "lowest": extreme(-1), "filled": len(present), "empty": len(rows) * len(columns) - len(present),
    "few": sum(1 <= c < 5 for c in resting), "single": sum(c == 1 for c in resting), "breaks": breaks,
    "below": sum(low is not None and v < low for v in present), "above": sum(high is not None and v > high for v in present),
}
print("".ljust(16) + "".join(column_names[j][:11].rjust(12) for j in columns))
for i, line in zip(rows, grid):
    print(row_names[i][:15].ljust(16) + "".join(("*" if v is None else f"{v:.6g}").rjust(12) for v in line))
"#;

/// A factor with its levels in the order they first appear in the data.
fn as_they_appear(index: GroupIndex) -> GroupIndex {
    let mut place = vec![None; index.labels.len()];
    let mut order = Vec::new();
    for &level in index.of.iter().flatten() {
        if place[level].is_none() {
            place[level] = Some(order.len());
            order.push(level);
        }
    }
    GroupIndex {
        name: index.name,
        labels: order.iter().map(|&level| index.labels[level].clone()).collect(),
        of: index.of.iter().map(|level| level.and_then(|level| place[level])).collect(),
    }
}

/// The heatmap: its Python, its meta and the engine's input.
pub fn heatmap_script(worksheet: &Worksheet, settings: &HeatmapSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let axis = |column: usize, order: &str| -> Result<GroupIndex, String> {
        let index = factor(worksheet, column, regional, natural)?;
        if index.labels.len() > MOST_LEVELS {
            return Err(format!("A heatmap takes at most {MOST_LEVELS} categories on each axis; these data have {}.", index.labels.len()));
        }
        Ok(if order == "data" { as_they_appear(index) } else { index })
    };
    let (rows, columns) = (axis(settings.rows, &settings.row_order)?, axis(settings.columns, &settings.column_order)?);
    let diverging = settings.scale == "diverging";
    if diverging && settings.center.is_none() {
        return Err("The scale's center and ends must be finite numbers.".to_owned());
    }
    let center = settings.center.filter(|_| diverging);
    let values = settings.values.map(|column| values_of(worksheet, column));
    let order = |order: &str| if matches!(order, "mean" | "cluster") { order.to_owned() } else { "given".to_owned() };
    let (row_order, column_order) = (order(&settings.row_order), order(&settings.column_order));
    let statistic = if values.is_none() { "count" } else { settings.statistic.as_str() };
    let ((row_names, row_of), (column_names, column_of)) = (python_factor(&rows), python_factor(&columns));
    let python = |value: Option<f64>| value.map_or_else(|| "None".to_owned(), statlab_data::js::number_to_string);
    let value_name = settings.values.map(|column| variable_name(worksheet, column));
    let mut code = fill(
        HEADER,
        &[
            ("title", &format!("{} by {}", rows.name, columns.name).replace('\n', " ")),
            ("rowNames", &row_names),
            ("rowOf", &row_of),
            ("columnNames", &column_names),
            ("columnOf", &column_of),
            ("values", &values.map_or_else(|| "None".to_owned(), |values| format!("[\n{}\n]", python_values(values)))),
            ("statistic", statistic),
            ("rowOrder", &row_order),
            ("columnOrder", &column_order),
            ("center", &python(center)),
            ("low", &python(settings.low)),
            ("high", &python(settings.high)),
        ],
    );
    code.push_str(describe_code());
    code.push_str("\n\n\n");
    code.push_str(&super::cluster::ordering_code());
    code.push_str(CODE.trim_start_matches('\n').trim_start());
    let input = json!({
        "rows": engine_factor(&rows),
        "columns": engine_factor(&columns),
        "values": values.map(engine_values),
        "statistic": statistic,
        "rowOrder": row_order,
        "columnOrder": column_order,
        "center": center,
        "low": settings.low,
        "high": settings.high,
    });
    let meta = json!({
        "rowName": rows.name,
        "columnName": columns.name,
        "valueName": value_name,
        "rowLevels": rows.labels,
        "columnLevels": columns.labels,
        "statistic": statistic,
        "rowOrder": settings.row_order,
        "columnOrder": settings.column_order,
        "center": center,
        "low": settings.low,
        "high": settings.high,
        "show": settings.show,
        "decimals": values.map_or(0, data_decimals),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The statistic as the title and the tables name it.
pub(crate) fn statistic_name(statistic: &str) -> Value {
    p(match statistic {
        "median" => "hmMedian",
        "sum" => "hmSum",
        "count" => "hmCount",
        "minimum" => "hmMinimum",
        "maximum" => "hmMaximum",
        "stdev" => "hmStdev",
        _ => "hmMean",
    })
}

/// How the cells' values and their means are written: the data's decimals, one more for a mean, a
/// median or a standard deviation of several values, and one more again for the means of cells.
pub(crate) fn formats(meta: &Value, value: &Value) -> (String, String) {
    let decimals = meta["decimals"].as_u64().unwrap_or(0);
    let raw = value["single"] == value["filled"];
    let extra = match meta["statistic"].as_str() {
        Some("mean" | "median") => u64::from(!raw),
        Some("stdev") => 1,
        _ => 0,
    };
    let cell = if meta["statistic"] == "count" { "count".to_owned() } else { format!("fixed{}", (decimals + extra).min(9)) };
    (cell, format!("fixed{}", (decimals + extra + 1).min(9)))
}

/// What the values are, in words: "mean of Rejects", or "count of rows".
pub(crate) fn values_name(meta: &Value) -> Value {
    match meta["valueName"].as_str() {
        Some(name) => {
            m("hmStatisticOf", &[("statistic", statistic_name(meta["statistic"].as_str().unwrap_or("mean"))), ("name", json!(name))])
        }
        None => p("hmCountOfRows"),
    }
}

pub fn read_heatmap(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (row_name, column_name) = (json!(meta["rowName"].as_str()?), json!(meta["columnName"].as_str()?));
    let labels = |axis: &str, levels: &str| -> Option<Vec<Value>> {
        let levels = meta[levels].as_array()?;
        value[axis].as_array()?.iter().map(|index| levels.get(index.as_u64()? as usize).cloned()).collect()
    };
    let (rows, columns) = (labels("rows", "rowLevels")?, labels("columns", "columnLevels")?);
    let grid = |key: &str| -> Option<Vec<Vec<Value>>> {
        let lines = value[key].as_array().filter(|lines| lines.len() == rows.len())?;
        lines.iter().map(|line| line.as_array().filter(|line| line.len() == columns.len()).cloned()).collect()
    };
    let (values, counts) = (grid("values")?, grid("counts")?);
    let (row_means, column_means) = (value["rowMeans"].as_array()?, value["columnMeans"].as_array()?);
    if row_means.len() != rows.len() || column_means.len() != columns.len() {
        return None;
    }
    let (cell_format, mean_format) = formats(&meta, &value);
    let text = |value: &Value| m("testText", &[("text", value.clone())]);
    let what = values_name(&meta);
    let counted = meta["valueName"].is_null();
    let caption = |key: &str| m(key, &[("what", what.clone()), ("rows", row_name.clone()), ("columns", column_name.clone())]);

    let means_table = |name: &Value, labels: &[Value], means: &[Value]| {
        table(
            m("hmMeansCaption", &[("name", name.clone()), ("what", what.clone())]),
            &[(text(name), "text"), (p("hmCellsMean"), mean_format.as_str())],
            labels.iter().zip(means).map(|(label, mean)| vec![text(label), mean.clone()]).collect(),
        )
    };
    let mut tables = Vec::new();
    if rows.len() <= MOST_TABLE_ROWS && columns.len() <= MOST_TABLE_COLUMNS {
        let mut heads: Vec<(Value, &str)> =
            vec![(m("tablesRowsByColumns", &[("rows", row_name.clone()), ("columns", column_name.clone())]), "text")];
        heads.extend(columns.iter().map(|label| (text(label), cell_format.as_str())));
        heads.push((p("hmCellsMean"), mean_format.as_str()));
        let lines = rows
            .iter()
            .zip(&values)
            .zip(row_means)
            .map(|((label, line), mean)| {
                let mut cells = vec![text(label)];
                cells.extend(line.iter().cloned());
                cells.push(mean.clone());
                cells
            })
            .collect();
        tables.push(table(caption("hmTableCaption"), &heads, lines));
    } else {
        tables.push(means_table(&row_name, &rows, row_means));
    }
    tables.push(means_table(&column_name, &columns, column_means));
    let level = |levels: &str, index: &Value| -> Option<Value> { meta[levels].as_array()?.get(index.as_u64()? as usize).cloned() };
    let (highest, lowest) = (&value["highest"], &value["lowest"]);
    let mut extremes = Vec::new();
    for (name, point) in [("svHighest", highest), ("svLowest", lowest)] {
        let mut line = vec![
            p(name),
            text(&level("rowLevels", &point["row"])?),
            text(&level("columnLevels", &point["column"])?),
            point["value"].clone(),
        ];
        if !counted {
            line.push(point["count"].clone());
        }
        extremes.push(line);
    }
    let mut heads: Vec<(Value, &str)> =
        vec![(p("svPoint"), "text"), (text(&row_name), "text"), (text(&column_name), "text"), (what.clone(), &cell_format)];
    if !counted {
        heads.push((p("hmRowsBehind"), "count"));
    }
    tables.push(table(p("hmExtremesCaption"), &heads, extremes));
    let (few, single, filled) = (value["few"].as_u64()?, value["single"].as_u64()?, value["filled"].as_u64()?);
    if few > 0 && few < filled {
        let mut resting: Vec<(u64, usize, usize)> = Vec::new();
        for (i, line) in counts.iter().enumerate() {
            for (j, count) in line.iter().enumerate() {
                let count = count.as_u64()?;
                if (1..5).contains(&count) && !values[i][j].is_null() {
                    resting.push((count, i, j));
                }
            }
        }
        resting.sort();
        let listed = resting.len().min(MOST_LISTED);
        tables.push(table(
            if listed < resting.len() {
                m("hmFewCaptionFirst", &[("k", json!(listed.to_string())), ("n", json!(resting.len().to_string()))])
            } else {
                p("hmFewCaption")
            },
            &[(text(&row_name), "text"), (text(&column_name), "text"), (what.clone(), &cell_format), (p("hmRowsBehind"), "count")],
            resting[..listed]
                .iter()
                .map(|&(count, i, j)| vec![text(&rows[i]), text(&columns[j]), values[i][j].clone(), json!(count)])
                .collect(),
        ));
    }

    let mut readings = Vec::new();
    let place = |point: &Value| -> Option<Vec<(&'static str, Value)>> {
        Some(vec![
            ("row", level("rowLevels", &point["row"])?),
            ("column", level("columnLevels", &point["column"])?),
            ("value", num(&cell_format, &point["value"])),
        ])
    };
    if highest["value"] == lowest["value"] {
        readings.push(m("hmReadFlat", &[("value", num(&cell_format, &highest["value"]))]));
    } else {
        readings.push(m("hmReadHighest", &place(highest)?));
        if !highest["rowRest"].is_null() && !highest["columnRest"].is_null() {
            let mut said = place(highest)?;
            said.extend([
                ("rowRest", num(&mean_format, &highest["rowRest"])),
                ("columnRest", num(&mean_format, &highest["columnRest"])),
                ("grand", num(&mean_format, &value["grand"])),
            ]);
            readings.push(m("hmReadRest", &said));
        }
        readings.push(m("hmReadLowest", &place(lowest)?));
    }
    if !counted {
        if single == filled {
            readings.push(p("hmReadSingle"));
        } else if few > 0 {
            readings.push(m("hmReadFew", &[("k", json!(few.to_string())), ("n", json!(filled.to_string()))]));
        }
    }
    let empty = value["empty"].as_u64()?;
    if empty > 0 {
        readings.push(m("hmReadEmpty", &[("k", json!(empty.to_string()))]));
    }
    for (key, one, count, cap) in [("hmReadBelow", "hmReadBelowOne", "below", "low"), ("hmReadAbove", "hmReadAboveOne", "above", "high")] {
        match value[count].as_u64()? {
            0 => {}
            1 => readings.push(m(one, &[("cap", num("sig6", &meta[cap]))])),
            k => readings.push(m(key, &[("k", json!(k.to_string())), ("cap", num("sig6", &meta[cap]))])),
        }
    }
    match value["missing"].as_u64()? {
        0 => {}
        1 => readings.push(p("hmReadMissingOne")),
        k => readings.push(m("hmReadMissing", &[("k", json!(k.to_string()))])),
    }

    let diverging = !meta["center"].is_null();
    let dotted = few > 0 && few < filled;
    let map = json!({
        "kind": "table",
        "title": caption("hmTitle"),
        "rowTitle": text(&row_name),
        "columnTitle": text(&column_name),
        "keyTitle": what,
        "rows": rows,
        "columns": columns,
        "values": values,
        "format": cell_format,
        "show": meta["show"].as_bool()?,
        "counts": if counted { Value::Null } else { json!(counts) },
        // A dot marks the cells that rest on fewer than 5 rows.
        "dots": if dotted {
            json!(counts.iter().map(|line| line.iter().map(|c| (1..5).contains(&c.as_u64().unwrap_or(0))).collect()).collect::<Vec<Vec<bool>>>())
        } else {
            Value::Null
        },
        "breaks": value["breaks"],
        "diverging": diverging,
        "key": m(
            match (diverging, dotted) {
                (false, false) => "hmKey",
                (false, true) => "hmKeyFew",
                (true, false) => "hmKeyDiverging",
                (true, true) => "hmKeyDivergingFew",
            },
            &[("center", num("sig6", &meta["center"]))],
        ),
    });
    let mut terms = vec![("hmCellTerm", "glossaryHmCell"), ("hmCellsMean", "glossaryHmCellsMean")];
    if meta["rowOrder"] == "cluster" || meta["columnOrder"] == "cluster" {
        terms.push(("hmClusterTerm", "glossaryHmCluster"));
    }
    let (plain, details) = crate::views::plain::heatmap::heatmap_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "graph.advanced.heatmap",
        "decimals": meta["decimals"],
        "tables": tables,
        "maps": [map],
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
