//! Stat › Quality Tools › Multi-vari chart and Variability chart (P5): the Show-code Python that
//! computes them step for step as the Rust engine does (statlab-engine's `multi_vari.rs`), the same
//! data for the engine, and the reader that turns the engine's output into a "test" result: the
//! families of variation, the variance components, the cells, and the chart of variation itself.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_texts, values_of};

/// The most factors either chart takes, as the engine's `MOST_FACTORS`.
pub const MOST_FACTORS: usize = 4;
/// The most levels a factor may have, as the engine's.
pub const MOST_LEVELS: usize = 100;
/// The most values whose dots the chart draws; past it, only the lines.
pub const MOST_DOTS: usize = 5000;

/// The settings as the builder takes them: the multi-vari chart's center ("mean" or "median") or
/// the variability chart's model ("nested" or "crossed") and whether to draw the standard deviations.
#[derive(Clone, Debug, PartialEq)]
pub struct VariationSettings {
    pub response: usize,
    /// Outermost first.
    pub factors: Vec<usize>,
    pub center: String,
    pub model: String,
    pub sd_chart: bool,
}

const CODE: &str = r#"

def mean(v):
    return math.fsum(v) / len(v)


def median(v):
    return float(np.median(np.array(v, dtype=float)))


def sd(v):
    """The sample standard deviation; None for fewer than 2 values."""
    if len(v) < 2:
        return None
    m = mean(v)
    return math.sqrt(math.fsum((x - m) * (x - m) for x in v) / (len(v) - 1))


def spread(v):
    return max(v) - min(v)


k = len(levels)
n = len(values)

# The departures from the first value, in units of a power of two past 2^128 or below 2^-128
# (exact); every result is scaled back at the end.
largest = max(abs(y) for y in values)
shift = 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))
origin = math.ldexp(values[0], shift)
d = [math.ldexp(y, shift) - origin for y in values]


def back(v):
    return math.ldexp(origin + v, -shift)


def unscale(v):
    return None if v is None else math.ldexp(v, -shift)


def pick(m, md):
    return md if center == "median" else m


# The cells: each combination of the levels that has values, in order.
leaves = {}
for r, path in enumerate(rows):
    leaves.setdefault(tuple(path), []).append(r)
paths = sorted(leaves)
cell_values = [[d[r] for r in leaves[path]] for path in paths]
cell_means = [mean(v) for v in cell_values]
cell_medians = [median(v) for v in cell_values]
cells = [
    {
        "path": list(path),
        "n": len(v),
        "mean": back(cell_means[i]),
        "median": back(cell_medians[i]),
        "center": back(pick(cell_means[i], cell_medians[i])),
        "sd": unscale(sd(v)),
        "min": back(min(v)),
        "max": back(max(v)),
    }
    for i, (path, v) in enumerate(zip(paths, cell_values))
]

# The groups of each depth 1 .. k-1: the cells sharing their first levels.
group_spans = []
for depth in range(1, k):
    spans = []
    for i, path in enumerate(paths):
        if spans and spans[-1][0] == path[:depth]:
            spans[-1][2] = i
        else:
            spans.append([path[:depth], i, i])
    group_spans.append(spans)
groups, group_centers = [], []
for spans in group_spans:
    level, centers = [], []
    for path, first, last in spans:
        v = [x for c in cell_values[first : last + 1] for x in c]
        m, md = mean(v), median(v)
        centers.append(pick(m, md))
        level.append({"path": list(path), "n": len(v), "mean": back(m), "median": back(md), "center": back(pick(m, md)), "first": first, "last": last})
    groups.append(level)
    group_centers.append(centers)

# The families: at each depth, the range of the children's centers within each group above.
leaf_centers = [pick(a, b) for a, b in zip(cell_means, cell_medians)]
families = []
for depth in range(1, k + 1):
    if depth == k:
        children, child_paths = leaf_centers, paths
    else:
        children, child_paths = group_centers[depth - 1], [s[0] for s in group_spans[depth - 1]]
    by_parent = {}
    for path, c in zip(child_paths, children):
        by_parent.setdefault(path[: depth - 1], []).append(c)
    ranges = [spread(v) for v in by_parent.values() if len(v) >= 2]
    families.append({"range": unscale(mean(ranges)) if ranges else None, "groups": len(ranges)})
within_ranges = [spread(v) for v in cell_values if len(v) >= 2]


def components():
    """The variance components of the nested or crossed random-effects model, or why there are none."""
    per_cell = len(cell_values[0])
    if any(len(v) != per_cell for v in cell_values):
        return None, "unbalanced"
    if model == "nested":
        for depth in range(k):
            counts = {}
            for path in (paths if depth + 1 == k else [s[0] for s in group_spans[depth]]):
                counts[path[:depth]] = counts.get(path[:depth], 0) + 1
            if len(set(counts.values())) > 1:
                return None, "unbalanced"
        terms = [tuple(range(depth)) for depth in range(1, k + 1)]
    else:
        present = 1
        for f in range(k):
            present *= len({path[f] for path in paths})
        if present != len(paths):
            return None, "notCrossed"
        terms = sorted((tuple(f for f in range(k) if mask >> f & 1) for mask in range(1, 1 << k)), key=lambda t: (len(t), t))
    full = tuple(range(k))
    error_term = None
    if per_cell == 1:
        terms = [t for t in terms if t != full]
        error_term = list(full)

    def key(r, term):
        return tuple(rows[r][f] for f in term)

    grand = mean(d)
    effects, counts, dfs = [], [], []
    for t, term in enumerate(terms):
        cellsof = {}
        for r, v in enumerate(d):
            cellsof.setdefault(key(r, term), []).append(v)
        inside = [s for s in range(t) if all(f in term for f in terms[s])]
        effect = {}
        for cell, v in cellsof.items():
            e = mean(v) - grand
            for s in inside:
                e -= effects[s][tuple(cell[term.index(f)] for f in terms[s])]
            effect[cell] = e
        df = len(cellsof) - 1.0 - sum(dfs[s] for s in inside)
        counts.append(len(cellsof))
        dfs.append(df)
        effects.append(effect)
    # A term with no degrees of freedom (a factor with one level, and the interactions it enters)
    # has no mean square: it is left out of the model.
    dropped = [list(term) for term, df in zip(terms, dfs) if df < 0.5]
    kept_terms = [t for t, df in enumerate(dfs) if df >= 0.5]
    terms = [terms[t] for t in kept_terms]
    effects = [effects[t] for t in kept_terms]
    counts = [counts[t] for t in kept_terms]
    dfs = [dfs[t] for t in kept_terms]
    ss = [math.fsum(e * e for e in (effects[t][key(r, term)] for r in range(n))) for t, term in enumerate(terms)]
    residuals = []
    for r in range(n):
        fitted = grand
        for t, term in enumerate(terms):
            fitted += effects[t][key(r, term)]
        residuals.append(d[r] - fitted)
    error_ss = math.fsum(e * e for e in residuals)
    error_df = n - 1.0 - sum(dfs)
    if error_df < 1:
        return None, "noError"
    error_ms = error_ss / error_df
    ms = [a / b for a, b in zip(ss, dfs)]
    # From the largest term down: E(MS_T) = error + sum over U containing T of (N/cells_U) * component_U.
    estimates = [0.0] * len(terms)
    for t in reversed(range(len(terms))):
        rest = ms[t] - error_ms
        for u in range(t + 1, len(terms)):
            if all(f in terms[u] for f in terms[t]):
                rest -= n / counts[u] * estimates[u]
        estimates[t] = rest / (n / counts[t])
    kept = [max(e, 0.0) for e in estimates]
    total = math.fsum([*kept, error_ms])

    def share(v):
        return v / total if total > 0 else None

    def scale(v):
        return math.ldexp(v, -2 * shift)

    sources = [
        {"term": list(term), "df": dfs[t], "ss": scale(ss[t]), "ms": scale(ms[t]), "estimate": scale(estimates[t]), "variance": scale(kept[t]), "share": share(kept[t])}
        for t, term in enumerate(terms)
    ]
    error = {"term": error_term, "df": error_df, "ss": scale(error_ss), "ms": scale(error_ms), "estimate": scale(error_ms), "variance": scale(error_ms), "share": share(error_ms)}
    return {"model": model, "sources": sources, "error": error, "total": scale(total), "dropped": dropped}, None


found, missing = components()
result = {
    "n": n,
    "mean": back(mean(d)),
    "median": back(median(d)),
    "sd": unscale(sd(d)),
    "center": center,
    "cells": cells,
    "groups": groups,
    "families": families,
    "within": unscale(mean(within_ranges)) if within_ranges else None,
    "withinCells": len(within_ranges),
    "components": found,
    "missing": missing,
}
for name, family in zip(factors, families):
    if family["range"] is not None:
        print(f"{name}: average range of the centers {family['range']:.6g}")
if result["within"] is not None:
    print(f"Within the cells: average range {result['within']:.6g}")
if found is not None:
    for source in [*found["sources"], found["error"]]:
        print(f"{source['term']}: component {source['variance']:.6g}, share {source['share']}")
"#;

/// The run of a multi-vari or variability chart: its Python, its meta and the engine's input.
pub fn variation_script(
    worksheet: &Worksheet,
    settings: &VariationSettings,
    variability: bool,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let chart = if variability { "A variability chart" } else { "A multi-vari chart" };
    if settings.factors.is_empty() || settings.factors.len() > MOST_FACTORS {
        return Err(format!("{chart} takes 1 to {MOST_FACTORS} factors."));
    }
    let mut indexes = Vec::new();
    for &column in &settings.factors {
        indexes.push(group_index(worksheet, Some(column), regional, natural).ok_or_else(|| format!("{chart} needs its factor columns."))?);
    }
    let response = values_of(worksheet, settings.response);
    // The rows with a value and every factor's level.
    let length = indexes.iter().map(|index| index.of.len()).chain(std::iter::once(response.len())).max().unwrap_or(0);
    let mut kept: Vec<(Vec<usize>, f64)> = Vec::new();
    for row in 0..length {
        let Some(value) = response.get(row).and_then(finite) else { continue };
        let path: Option<Vec<usize>> = indexes.iter().map(|index| index.of.get(row).copied().flatten()).collect();
        if let Some(path) = path {
            kept.push((path, value));
        }
    }
    if kept.is_empty() {
        return Err(format!("{chart} needs at least one row with a value and every factor's level."));
    }
    // Each factor's levels that these rows use, in their order.
    let mut levels: Vec<Vec<String>> = Vec::new();
    let mut remap: Vec<Vec<Option<usize>>> = Vec::new();
    for (f, index) in indexes.iter().enumerate() {
        let mut used = vec![false; index.labels.len()];
        for (path, _) in &kept {
            used[path[f]] = true;
        }
        let mut map = vec![None; index.labels.len()];
        let mut names = Vec::new();
        for (i, label) in index.labels.iter().enumerate() {
            if used[i] {
                map[i] = Some(names.len());
                names.push(label.clone());
            }
        }
        if names.len() > MOST_LEVELS {
            return Err(format!("A factor may have at most {MOST_LEVELS} levels; {} has {}.", index.name, names.len()));
        }
        levels.push(names);
        remap.push(map);
    }
    let rows: Vec<Vec<usize>> =
        kept.iter().map(|(path, _)| path.iter().enumerate().map(|(f, &l)| remap[f][l].unwrap_or(0)).collect()).collect();
    let values: Vec<f64> = kept.iter().map(|(_, value)| *value).collect();
    let factor_names: Vec<String> = indexes.iter().map(|index| index.name.clone()).collect();
    let name = variable_name(worksheet, settings.response);
    let title = if variability { "Variability chart" } else { "Multi-vari chart" };
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy.\nimport math\n\nimport numpy as np\n\n# {}\n{} = {}\n",
        if variability {
            "The variance components' model: \"nested\" or \"crossed\"."
        } else {
            "What the chart joins: each group's \"mean\" or \"median\"."
        },
        if variability { "model" } else { "center" },
        json!(if variability { settings.model.as_str() } else { settings.center.as_str() }),
    );
    code.push_str(&format!("{} = {}\n", if variability { "center" } else { "model" }, json!(if variability { "mean" } else { "nested" })));
    let level_lines: Vec<String> = levels.iter().map(|names| format!("    {},", json_texts(names))).collect();
    let row_lines: Vec<String> = rows
        .chunks(8)
        .map(|chunk| {
            format!(
                "    {}",
                chunk
                    .iter()
                    .map(|row| format!("({},)", row.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")))
                    .collect::<Vec<_>>()
                    .join(", ")
                    + ","
            )
        })
        .collect();
    let value_lines: Vec<String> = values
        .chunks(10)
        .map(|chunk| format!("    {},", chunk.iter().map(|v| statlab_data::js::number_to_string(*v)).collect::<Vec<_>>().join(", ")))
        .collect();
    code.push_str(&format!(
        "\n# The factors, outermost first, and their levels.\nfactors = {}\nlevels = [\n{}\n]\n# Each value's level of every factor, by its place in that factor's list, and the values ({}).\nrows = [\n{}\n]\nvalues = [\n{}\n]\n",
        json_texts(&factor_names),
        level_lines.join("\n"),
        name,
        row_lines.join("\n"),
        value_lines.join("\n")
    ));
    code.push_str(CODE);
    let mut input = json!({ "levels": levels.iter().map(Vec::len).collect::<Vec<_>>(), "rows": rows, "values": values });
    if variability {
        input["model"] = json!(settings.model);
    } else {
        input["center"] = json!(settings.center);
    }
    let cells: Vec<statlab_data::worksheet::CellValue> = values.iter().map(|y| Some(statlab_data::worksheet::Value::Number(*y))).collect();
    let mut meta = json!({
        "kind": if variability { "variability" } else { "multiVari" },
        "response": name,
        "factors": factor_names,
        "levels": levels,
        "decimals": data_decimals(cells.iter()),
        "sdChart": variability && settings.sd_chart,
    });
    if values.len() <= MOST_DOTS {
        meta["rows"] = json!(rows);
        meta["values"] = json!(values);
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn name(text: &str) -> Value {
    m("anomName", &[("name", json!(text))])
}

/// A term's name: a factor's own, one within the factor before it, or crossed factors joined.
pub(crate) fn term_name(term: &[usize], factors: &[String], nested: bool) -> Value {
    match term {
        [] => p("mvWithin"),
        [only] => name(&factors[*only]),
        _ if nested => {
            let inner = term[term.len() - 1];
            m("mvWithinOf", &[("inner", json!(factors[inner])), ("outer", json!(factors[term[term.len() - 2]]))])
        }
        _ => name(&term.iter().map(|&f| factors[f].as_str()).collect::<Vec<_>>().join(" × ")),
    }
}

/// The error's name: the spread within the cells, or the deepest term standing in for it.
pub(crate) fn error_name(error: &Value, factors: &[String], nested: bool) -> Value {
    match error["term"].as_array() {
        Some(term) => {
            let term: Vec<usize> = term.iter().filter_map(|f| f.as_u64().map(|f| f as usize)).collect();
            term_name(&term, factors, nested)
        }
        None => p("mvWithin"),
    }
}

/// A family's name: the first factor's, or the factor within the one before it.
/// A family's name: a nested factor within the one before it; a crossed one at each level of it.
pub(crate) fn family_name(depth: usize, factors: &[String], nested: bool) -> Value {
    if depth == 0 {
        name(&factors[0])
    } else {
        m(if nested { "mvWithinOf" } else { "mvAtEachOf" }, &[("inner", json!(factors[depth])), ("outer", json!(factors[depth - 1]))])
    }
}

/// A multi-vari or variability chart result, from the engine's output and the builder's meta.
pub fn read_variation(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let variability = meta["kind"].as_str()? == "variability";
    let factors: Vec<String> = meta["factors"].as_array()?.iter().map(|f| f.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let levels: Vec<Vec<String>> = meta["levels"]
        .as_array()?
        .iter()
        .map(|names| names.as_array().and_then(|names| names.iter().map(|n| n.as_str().map(str::to_owned)).collect()))
        .collect::<Option<_>>()?;
    let k = factors.len();
    let cells = value["cells"].as_array()?;
    let families = value["families"].as_array()?;
    let groups = value["groups"].as_array()?;
    if k == 0 || levels.len() != k || cells.is_empty() || families.len() != k || groups.len() + 1 != k {
        return None;
    }
    let label = |f: usize, level: &Value| -> Option<String> { levels[f].get(level.as_u64()? as usize).cloned() };
    let path_of = |cell: &Value| -> Option<Vec<usize>> {
        let path: Vec<usize> = cell["path"].as_array()?.iter().map(|l| l.as_u64().map(|l| l as usize)).collect::<Option<_>>()?;
        (path.len() == k && path.iter().enumerate().all(|(f, &l)| l < levels[f].len())).then_some(path)
    };
    let paths: Vec<Vec<usize>> = cells.iter().map(path_of).collect::<Option<_>>()?;
    let response = meta["response"].as_str().unwrap_or_default().to_owned();
    let nested = value["components"]["model"].as_str() != Some("crossed");
    let center_is_median = value["center"].as_str() == Some("median");
    let mut tables = Vec::new();
    // The families of variation (the multi-vari chart's first table; the variability chart's too).
    let mut family_rows: Vec<Vec<Value>> = (0..k)
        .map(|depth| vec![family_name(depth, &factors, nested), families[depth]["range"].clone(), families[depth]["groups"].clone()])
        .collect();
    if !value["within"].is_null() {
        family_rows.push(vec![p("mvWithin"), value["within"].clone(), value["withinCells"].clone()]);
    }
    let family_table = table(
        p(if center_is_median { "mvFamiliesMedian" } else { "mvFamilies" }),
        &[(p("mvFamily"), "text"), (p("mvRange"), "stat"), (p("mvGroups"), "count")],
        family_rows,
    );
    // The variance components.
    let components = &value["components"];
    let component_table = components.is_object().then(|| {
        let sources = components["sources"].as_array().cloned().unwrap_or_default();
        let mut rows: Vec<Vec<Value>> = sources
            .iter()
            .map(|source| {
                let term: Vec<usize> =
                    source["term"].as_array().into_iter().flatten().filter_map(|f| f.as_u64().map(|f| f as usize)).collect();
                component_row(term_name(&term, &factors, nested), source)
            })
            .collect();
        rows.push(component_row(error_name(&components["error"], &factors, nested), &components["error"]));
        let total = components["total"].as_f64();
        rows.push(vec![
            p("mvTotal"),
            Value::Null,
            Value::Null,
            Value::Null,
            components["total"].clone(),
            json!(total.map(|_| 100.0)),
            json!(total.map(f64::sqrt)),
        ]);
        table(
            p(if nested { "mvComponentsNested" } else { "mvComponentsCrossed" }),
            &[
                (p("mvSource"), "text"),
                (p("mvDf"), "df"),
                (p("mvSs"), "sig6"),
                (p("mvMs"), "sig6"),
                (p("mvComponent"), "sig6"),
                (p("mvShare"), "fixed2"),
                (p("mvSd"), "stat"),
            ],
            rows,
        )
    });
    if variability {
        tables.extend(component_table.clone());
        tables.push(family_table);
    } else {
        tables.push(family_table);
        tables.extend(component_table);
    }
    // The outermost factor's groups.
    if k >= 2 {
        let rows: Vec<Vec<Value>> = groups[0]
            .as_array()?
            .iter()
            .map(|group| {
                let level = group["path"].get(0).and_then(|l| label(0, l)).unwrap_or_default();
                let mut row = vec![json!(level), group["n"].clone(), group["mean"].clone()];
                if !variability {
                    row.push(group["median"].clone());
                }
                row
            })
            .collect();
        let mut columns = vec![(name(&factors[0]), "text"), (p("mvN"), "count"), (p("mvCellMean"), "stat")];
        if !variability {
            columns.push((p("mvCellMedian"), "stat"));
        }
        tables.push(table(m("gageByName", &[("name", json!(factors[0]))]), &columns, rows));
    }
    // The cells.
    let mut columns: Vec<(Value, &str)> = factors.iter().map(|f| (name(f), "text")).collect();
    columns.extend([(p("mvN"), "count"), (p("mvCellMean"), "stat")]);
    if !variability {
        columns.push((p("mvCellMedian"), "stat"));
    }
    columns.extend([(p("mvSd"), "stat"), (p("mvMin"), "data"), (p("mvMax"), "data")]);
    let cell_rows: Vec<Vec<Value>> = cells
        .iter()
        .zip(&paths)
        .map(|(cell, path)| {
            let mut row: Vec<Value> = path.iter().enumerate().map(|(f, &l)| json!(levels[f][l])).collect();
            row.extend([cell["n"].clone(), cell["mean"].clone()]);
            if !variability {
                row.push(cell["median"].clone());
            }
            row.extend([cell["sd"].clone(), cell["min"].clone(), cell["max"].clone()]);
            row
        })
        .collect();
    tables.push(table(p("mvCells"), &columns, cell_rows));
    // The readings.
    let mut readings = vec![m(
        "mvOverall",
        &[("n", num("count", &value["n"])), ("mean", num("stat", &value["mean"])), ("cells", num("count", &json!(cells.len())))],
    )];
    if let Some(sd) = value["sd"].as_f64() {
        readings.push(m("mvOverallSd", &[("sd", num("stat", &json!(sd)))]));
    }
    match value["missing"].as_str() {
        Some("unbalanced") => readings.push(p("mvMissingUnbalanced")),
        Some("notCrossed") => readings.push(p("mvMissingNotCrossed")),
        Some("noError") => readings.push(p("mvMissingNoError")),
        _ => {}
    }
    if components.is_object()
        && components["sources"].as_array().is_some_and(|s| s.iter().any(|s| s["estimate"].as_f64().is_some_and(|e| e < 0.0)))
    {
        readings.push(p("mvNegative"));
    }
    // The chart.
    let plot = variation_plot(&meta, &value, &factors, &levels, &paths, variability, &response)?;
    let (plain, details) = crate::views::plain::multi_vari::variation_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": if variability { "stat.quality.variability" } else { "stat.quality.multi-vari" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "variation": [plot],
        "readings": readings,
        "glossary": glossary(&[("mvFamilyTerm", "glossaryMvFamily"), ("mvComponentTerm", "glossaryMvComponent")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A component's row: its source, df, SS, MS, the component (0 when negative), its share and its
/// standard deviation.
fn component_row(source_name: Value, source: &Value) -> Vec<Value> {
    let variance = source["variance"].as_f64();
    vec![
        source_name,
        source["df"].clone(),
        source["ss"].clone(),
        source["ms"].clone(),
        source["variance"].clone(),
        json!(source["share"].as_f64().map(|s| s * 100.0)),
        json!(variance.map(f64::sqrt)),
    ]
}

/// The chart of variation: a slot for each cell, the levels in rows under the axis, every value as
/// a dot, and the lines: the multi-vari chart's centers joined within each group at every level,
/// the variability chart's cell means within each group with each outermost group's mean across it.
#[allow(clippy::too_many_arguments)]
fn variation_plot(
    meta: &Value,
    value: &Value,
    factors: &[String],
    levels: &[Vec<String>],
    paths: &[Vec<usize>],
    variability: bool,
    response: &str,
) -> Option<Value> {
    let k = factors.len();
    let cells = value["cells"].as_array()?;
    let groups = value["groups"].as_array()?;
    let slots = cells.len();
    // The rows of labels, innermost first.
    let mut rows = Vec::new();
    rows.push(json!({
        "name": factors[k - 1],
        "labels": paths.iter().enumerate().map(|(i, path)| json!({ "text": levels[k - 1][path[k - 1]], "from": i, "to": i })).collect::<Vec<_>>(),
    }));
    for depth in (1..k).rev() {
        let spans: Vec<Value> = groups[depth - 1]
            .as_array()?
            .iter()
            .map(|group| {
                let level = group["path"][depth - 1].as_u64().unwrap_or(0) as usize;
                json!({ "text": levels[depth - 1].get(level).cloned().unwrap_or_default(), "from": group["first"], "to": group["last"] })
            })
            .collect();
        rows.push(json!({ "name": factors[depth - 1], "labels": spans }));
    }
    // Each cell's values, for the dots.
    let mut points: Vec<Vec<f64>> = Vec::new();
    if let (Some(rows_of), Some(values)) = (meta["rows"].as_array(), meta["values"].as_array()) {
        points = vec![Vec::new(); slots];
        let slot_of: std::collections::HashMap<Vec<usize>, usize> = paths.iter().enumerate().map(|(i, path)| (path.clone(), i)).collect();
        for (row, v) in rows_of.iter().zip(values) {
            let path: Option<Vec<usize>> = row.as_array().map(|row| row.iter().filter_map(|l| l.as_u64().map(|l| l as usize)).collect());
            if let (Some(slot), Some(v)) = (path.and_then(|path| slot_of.get(&path).copied()), v.as_f64()) {
                points[slot].push(v);
            }
        }
    }
    let center_key = if value["center"].as_str() == Some("median") { "center" } else { "mean" };
    // A line through points grouped by their parent: a break between parents.
    let joined = |items: &[(usize, f64, f64)]| -> (Vec<f64>, Vec<Value>) {
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for (i, &(parent, x, y)) in items.iter().enumerate() {
            if i > 0 && items[i - 1].0 != parent {
                xs.push((items[i - 1].1 + x) / 2.0);
                ys.push(Value::Null);
            }
            xs.push(x);
            ys.push(json!(y));
        }
        (xs, ys)
    };
    // The parent of a cell at depth d: the index of the group of depth d − 1 it falls in (0 at the top).
    let parent_of = |slot: usize, depth: usize| -> usize {
        if depth == 0 {
            return 0;
        }
        groups[depth - 1]
            .as_array()
            .and_then(|spans| {
                spans.iter().position(|g| {
                    g["first"].as_u64().is_some_and(|a| a as usize <= slot) && g["last"].as_u64().is_some_and(|b| slot <= b as usize)
                })
            })
            .unwrap_or(0)
    };
    let mut lines = Vec::new();
    let cell_items: Vec<(usize, f64, f64)> =
        cells.iter().enumerate().filter_map(|(i, cell)| Some((parent_of(i, k - 1), i as f64, cell[center_key].as_f64()?))).collect();
    let (xs, ys) = joined(&cell_items);
    let line_name =
        |f: usize| m(if variability || center_key == "mean" { "mvLineMean" } else { "mvLineMedian" }, &[("name", json!(factors[f]))]);
    lines.push(json!({ "name": line_name(k - 1), "xs": xs, "ys": ys, "color": 0, "marks": true }));
    if variability {
        if k >= 2 {
            // Each outermost group's mean across its cells, dashed.
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for group in groups[0].as_array()? {
                let (first, last) = (group["first"].as_f64()?, group["last"].as_f64()?);
                if !xs.is_empty() {
                    xs.push(first - 0.5);
                    ys.push(Value::Null);
                }
                xs.extend([first - 0.35, last + 0.35]);
                ys.extend([group["mean"].clone(), group["mean"].clone()]);
            }
            lines.push(json!({ "name": line_name(0), "xs": xs, "ys": ys, "color": 1, "dashed": true }));
        }
    } else {
        for depth in (1..k).rev() {
            let items: Vec<(usize, f64, f64)> = groups[depth - 1]
                .as_array()?
                .iter()
                .filter_map(|g| {
                    let (first, last) = (g["first"].as_u64()? as usize, g["last"].as_u64()? as usize);
                    Some((parent_of(first, depth - 1), (first + last) as f64 / 2.0, g["center"].as_f64()?))
                })
                .collect();
            let (xs, ys) = joined(&items);
            lines.push(json!({ "name": line_name(depth - 1), "xs": xs, "ys": ys, "color": k - depth, "marks": true }));
        }
    }
    let mut plot = json!({
        "title": m(if variability { "mvVariabilityTitle" } else { "mvTitle" }, &[("name", json!(response))]),
        "yTitle": name(response),
        "slots": slots,
        "rows": rows,
        "points": points,
        "lines": lines,
        "reference": if center_key == "center" { value["median"].clone() } else { value["mean"].clone() },
    });
    if center_key == "center" {
        plot["referenceName"] = p("mvReferenceMedian");
    }
    if variability && meta["sdChart"].as_bool() == Some(true) {
        let items: Vec<(usize, f64, f64)> =
            cells.iter().enumerate().filter_map(|(i, cell)| Some((parent_of(i, k - 1), i as f64, cell["sd"].as_f64()?))).collect();
        if !items.is_empty() {
            let (xs, ys) = joined(&items);
            let pooled = value["components"]["error"]["term"]
                .is_null()
                .then(|| value["components"]["error"]["ms"].as_f64().map(f64::sqrt))
                .flatten();
            plot["lower"] = json!({
                "yTitle": p("mvSdAxis"),
                "lines": [{ "name": p("mvLineSd"), "xs": xs, "ys": ys, "color": 2, "marks": true }],
                "reference": pooled,
                "referenceName": p("mvReferencePooled"),
            });
        }
    }
    Some(plot)
}
