//! Stat › ANOVA › Main effects plot and Interaction plot: the Show-code Python that computes their
//! means with `math.fsum`, step for step as the Rust engine does (statlab-engine's
//! `factor_plots.rs`), the same data for the engine, and the reader that turns the engine's output
//! into a "test" result with its plots of means.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// The most factors either plot takes, as the engine's `MOST_FACTORS`.
pub const MOST_FACTORS: usize = 9;
/// The most levels a factor may have, as the engine's `MOST_LEVELS`.
pub const MOST_LEVELS: usize = 50;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct FactorPlotSettings {
    /// The responses, a plot each.
    pub columns: Vec<usize>,
    pub factors: Vec<usize>,
    /// The interaction plot: each pair both ways round, rather than once.
    pub full: bool,
}

const CODE: &str = r#"


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly (the values and n copies of -m in one fsum): what
    rounding m leaves of the mean, with no noise from values that cancel."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def mean(data):
    """The mean: the sum's mean, corrected by what its rounding leaves."""
    if not data:
        return None
    rough = math.fsum(data) / len(data)
    return rough + remainder(data, rough)


def departure(means):
    """The departure from parallel lines and, for two levels each, the interaction effect, from the
    cell means taken from the first one; None where a cell has no rows."""
    if any(m is None for row in means for m in row):
        return None, None
    a, b = len(means), len(means[0])
    base = means[0][0]
    d = [[m - base for m in row] for row in means]
    rows_ = [math.fsum(row) / b for row in d]
    columns = [math.fsum(row[j] for row in d) / a for j in range(b)]
    grand = math.fsum(v for row in d for v in row) / (a * b)
    largest = 0.0
    for i in range(a):
        for j in range(b):
            largest = max(largest, abs(math.fsum([d[i][j], -rows_[i], -columns[j], grand])))
    effect = None
    if a == 2 and b == 2:
        effect = ((means[1][1] - means[0][1]) - (means[1][0] - means[0][0])) / 2
    return effect, largest


def at(column, i):
    value = column[i] if i < len(column) else None
    return None if value is None or (isinstance(value, float) and math.isnan(value)) else value


out = []
for name, column in zip(responses, values):
    # The rows used: the response and every factor have a value. A row with nothing at all is
    # not counted; every other row left out is a missing one.
    length = max([len(column)] + [len(of) for of in rows])
    used, seen = [], 0
    for i in range(length):
        y = at(column, i)
        keys = [at(of, i) for of in rows]
        if y is not None or any(key is not None for key in keys):
            seen += 1
        if y is not None and all(key is not None for key in keys):
            used.append((y, keys))
    counts = {}
    for _, keys in used:
        counts[tuple(keys)] = counts.get(tuple(keys), 0) + 1
    # Balanced: every combination of every factor's levels holds the same number of rows.
    balanced = len(counts) == math.prod(len(names) for names in levels) and len(set(counts.values())) == 1
    response = {"N": len(used), "missing": seen - len(used), "mean": mean([y for y, _ in used]), "balanced": balanced}
    print(f"{name}: N = {len(used)}, overall mean {response['mean']}")
    if not pairs:
        response["factors"] = []
        for j, (factor, names) in enumerate(zip(factor_names, levels)):
            groups = [[y for y, keys in used if keys[j] == level] for level in range(len(names))]
            means = [mean(group) for group in groups]
            present = [m for m in means if m is not None]
            spread = max(present) - min(present) if present else None
            response["factors"].append({"means": means, "counts": [len(g) for g in groups], "spread": spread})
            print(f"  {factor}: means {dict(zip(names, means))}, spread {spread}")
    else:
        response["pairs"] = []
        for first in range(len(levels)):
            for second in range(first + 1, len(levels)):
                cells = [[[] for _ in levels[second]] for _ in levels[first]]
                for y, keys in used:
                    cells[keys[first]][keys[second]].append(y)
                means = [[mean(cell) for cell in row] for row in cells]
                effect, largest = departure(means)
                response["pairs"].append({
                    "first": first,
                    "second": second,
                    "means": means,
                    "counts": [[len(cell) for cell in row] for row in cells],
                    "effect": effect,
                    "departure": largest,
                })
                print(f"  {factor_names[first]} x {factor_names[second]}: effect {effect}, departure {largest}")
    out.append(response)
result = {"responses": out}
"#;

/// The run of either plot: its Python, its meta and the engine's input; an error where a factor is
/// missing or has more than `MOST_LEVELS` levels.
pub fn factor_plots_script(
    worksheet: &Worksheet,
    settings: &FactorPlotSettings,
    pairs: bool,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let plot = if pairs { "The interaction plot" } else { "The main effects plot" };
    let least = if pairs { 2 } else { 1 };
    if settings.factors.len() < least || settings.factors.len() > MOST_FACTORS {
        return Err(format!("{plot} takes {least} to {MOST_FACTORS} factors."));
    }
    let mut factor_names = Vec::new();
    let mut levels = Vec::new();
    let mut rows = Vec::new();
    for &column in &settings.factors {
        let index = group_index(worksheet, Some(column), regional, natural).ok_or_else(|| format!("{plot} needs its factor columns."))?;
        if index.labels.len() > MOST_LEVELS {
            return Err(format!("A factor may have at most {MOST_LEVELS} levels; {} has {}.", index.name, index.labels.len()));
        }
        if index.labels.is_empty() {
            return Err(format!("{} has no values.", index.name));
        }
        factor_names.push(index.name);
        levels.push(index.labels);
        rows.push(index.of);
    }
    let responses: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let values: Vec<&[CellValue]> = settings.columns.iter().map(|&column| values_of(worksheet, column)).collect();
    let title = if pairs { "Interaction plot" } else { "Main effects plot" };
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\n\nnan = float(\"nan\")\n\n# The interaction plot's means (True) or the main effects plot's (False).\npairs = {}\n",
        if pairs { "True" } else { "False" }
    );
    let row_lines: Vec<String> = rows
        .iter()
        .map(|of| {
            let cells: Vec<String> = of.iter().map(|level| level.map_or_else(|| "None".to_owned(), |level| level.to_string())).collect();
            format!("    [{}],", cells.join(", "))
        })
        .collect();
    let level_lines: Vec<String> = levels.iter().map(|names| format!("    {},", json_texts(names))).collect();
    code.push_str(&format!(
        "\n# Each factor's name and levels, and each row's level by its place in that list (None where\n# the row has none).\nfactor_names = {}\nlevels = [\n{}\n]\nrows = [\n{}\n]\n",
        json_texts(&factor_names),
        level_lines.join("\n"),
        row_lines.join("\n")
    ));
    let value_lines: Vec<String> = values.iter().map(|column| format!("    [\n{}\n    ],", python_values(column))).collect();
    code.push_str(&format!(
        "\n# Each response's name and values (nan marks a missing value).\nresponses = {}\nvalues = [\n{}\n]\n",
        json_texts(&responses),
        value_lines.join("\n")
    ));
    code.push_str(CODE);
    let input = json!({
        "responses": values.iter().map(|column| engine_values(column)).collect::<Vec<_>>(),
        "factors": levels.iter().zip(&rows).map(|(names, of)| json!({ "levels": names.len(), "of": of })).collect::<Vec<_>>(),
    });
    let meta = json!({
        "responses": responses,
        "factors": factor_names,
        "levels": levels,
        "decimals": data_decimals(values.iter().flat_map(|column| column.iter())),
        "full": settings.full,
    });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &str) -> Value {
    m("anomName", &[("name", json!(text))])
}

/// A plot of means: its panels, each with its levels and its lines.
fn plot(title: Value, y_title: Value, reference: &Value, panels: Vec<Value>) -> Value {
    json!({ "title": title, "yTitle": y_title, "reference": reference, "panels": panels })
}

fn panel(title: Value, x_title: Value, labels: &[Value], series: Vec<Value>) -> Value {
    json!({ "title": title, "xTitle": x_title, "labels": labels, "series": series })
}

/// The readings every result shares at its end: a warning for unbalanced rows, and that the plot
/// has no test.
fn closing(readings: &mut Vec<Value>, unbalanced: bool) {
    if unbalanced {
        readings.push(p("fpUnbalanced"));
    }
    readings.push(p("fpNoTest"));
}

/// The readings of a response's rows: the overall mean and the rows left out.
fn overall(readings: &mut Vec<Value>, response: &str, value: &Value) -> bool {
    let n = value["N"].as_u64().unwrap_or(0);
    if n == 0 {
        readings.push(m("fpNoRows", &[("response", json!(response))]));
        return false;
    }
    readings.push(m("fpOverall", &[("response", json!(response)), ("mean", num("stat", &value["mean"])), ("n", json!(n.to_string()))]));
    match value["missing"].as_u64().unwrap_or(0) {
        0 => {}
        1 => readings.push(p("fpMissingOne")),
        count => readings.push(m("fpMissing", &[("count", json!(count.to_string()))])),
    }
    true
}

/// A Main effects plot or Interaction plot result, from the engine's output and the builder's meta.
pub fn read_factor_plots(
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
    pairs: bool,
) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let responses = meta["responses"].as_array()?;
    let factors = meta["factors"].as_array()?;
    let levels = meta["levels"].as_array()?;
    let results = value["responses"].as_array()?;
    if results.len() != responses.len() || levels.len() != factors.len() || factors.iter().any(|factor| !factor.is_string()) {
        return None;
    }
    let full = meta["full"].as_bool().unwrap_or(false);
    let (mut tables, mut readings, mut plots) = (Vec::new(), Vec::new(), Vec::new());
    let mut unbalanced = false;
    for (response, result) in responses.iter().zip(results) {
        let response = response.as_str()?;
        let any = overall(&mut readings, response, result);
        if factors.len() > 1 && any && !result["balanced"].as_bool()? {
            unbalanced = true;
        }
        let y_title = m("fpMeanAxis", &[("response", json!(response))]);
        if !pairs {
            let main = result["factors"].as_array()?;
            if main.len() != factors.len() {
                return None;
            }
            let mut body = Vec::new();
            let mut spreads = Vec::new();
            let mut panels = Vec::new();
            for ((factor, names), effect) in factors.iter().zip(levels).zip(main) {
                let names = names.as_array()?;
                let means = effect["means"].as_array()?;
                let counts = effect["counts"].as_array()?;
                if means.len() != names.len() || counts.len() != names.len() {
                    return None;
                }
                for ((level, mean), count) in names.iter().zip(means).zip(counts) {
                    body.push(vec![factor.clone(), level.clone(), count.clone(), mean.clone()]);
                }
                let present: Vec<f64> = means.iter().filter_map(Value::as_f64).collect();
                let low = present.iter().copied().reduce(f64::min);
                let high = present.iter().copied().reduce(f64::max);
                spreads.push((factor.as_str()?.to_owned(), names.len(), low, high, effect["spread"].clone()));
                panels.push(panel(name(factor.as_str()?), name(factor.as_str()?), names, vec![json!({ "name": null, "values": means })]));
            }
            tables.push(table(
                m("fpMeansCaption", &[("response", json!(response))]),
                &[(p("anovaFactor"), "text"), (p("anovaLevel"), "text"), (p("testN"), "count"), (p("fpMean"), "stat")],
                body,
            ));
            // The factors ranked by how far their level means spread.
            spreads.sort_by(|a, b| b.4.as_f64().unwrap_or(-1.0).total_cmp(&a.4.as_f64().unwrap_or(-1.0)));
            let rows: Vec<Vec<Value>> = spreads
                .iter()
                .map(|(factor, count, low, high, spread)| vec![json!(factor), json!(count), json!(low), json!(high), spread.clone()])
                .collect();
            tables.push(table(
                m("fpSpreadCaption", &[("response", json!(response))]),
                &[
                    (p("anovaFactor"), "text"),
                    (p("fpLevels"), "count"),
                    (p("fpSmallest"), "stat"),
                    (p("fpLargest"), "stat"),
                    (p("fpSpread"), "stat"),
                ],
                rows,
            ));
            if any && let Some((factor, _, _, _, spread)) = spreads.first().filter(|(_, _, _, _, spread)| spread.as_f64().is_some()) {
                if spreads.len() > 1 {
                    readings
                        .push(m("fpMoves", &[("factor", json!(factor)), ("response", json!(response)), ("spread", num("stat", spread))]));
                } else {
                    readings.push(m("fpMovesOne", &[("factor", json!(factor)), ("spread", num("stat", spread))]));
                }
            }
            plots.push(plot(m("fpMainTitle", &[("response", json!(response))]), y_title, &result["mean"], panels));
        } else {
            let found = result["pairs"].as_array()?;
            let mut panels = Vec::new();
            for pair in found {
                let (first, second) = (pair["first"].as_u64()? as usize, pair["second"].as_u64()? as usize);
                let (a, b) = (factors.get(first)?.as_str()?, factors.get(second)?.as_str()?);
                let (rows_names, column_names) = (levels.get(first)?.as_array()?, levels.get(second)?.as_array()?);
                let means = pair["means"].as_array()?;
                if means.len() != rows_names.len()
                    || means.iter().any(|row| row.as_array().is_none_or(|row| row.len() != column_names.len()))
                {
                    return None;
                }
                let mut columns = vec![(name(a), "text")];
                columns.extend(column_names.iter().map(|level| (name(level.as_str().unwrap_or_default()), "stat")));
                let body: Vec<Vec<Value>> = rows_names
                    .iter()
                    .zip(means)
                    .map(|(level, row)| std::iter::once(level.clone()).chain(row.as_array().into_iter().flatten().cloned()).collect())
                    .collect();
                tables.push(table(
                    m("fpCellsCaption", &[("response", json!(response)), ("first", json!(a)), ("second", json!(b))]),
                    &columns,
                    body,
                ));
                // A line for each level of the second factor across the first's, and, drawn both
                // ways round, the other way too.
                let lines = |transpose: bool| -> Vec<Value> {
                    if transpose {
                        rows_names.iter().zip(means).map(|(level, row)| json!({ "name": level, "values": row })).collect()
                    } else {
                        column_names
                            .iter()
                            .enumerate()
                            .map(
                                |(j, level)| json!({ "name": level, "values": means.iter().map(|row| row[j].clone()).collect::<Vec<_>>() }),
                            )
                            .collect()
                    }
                };
                panels.push(panel(m("fpPairPanel", &[("first", json!(a)), ("second", json!(b))]), name(a), rows_names, lines(false)));
                if full {
                    panels.push(panel(m("fpPairPanel", &[("first", json!(b)), ("second", json!(a))]), name(b), column_names, lines(true)));
                }
                let empty = pair["counts"]
                    .as_array()?
                    .iter()
                    .flat_map(|row| row.as_array().into_iter().flatten())
                    .filter(|count| count.as_u64() == Some(0))
                    .count();
                let pair_name = [("first", json!(a)), ("second", json!(b))];
                if !any {
                    continue;
                }
                if empty > 0 {
                    let mut values = pair_name.to_vec();
                    values.push(("count", json!(empty.to_string())));
                    readings.push(m(if empty == 1 { "fpEmptyOne" } else { "fpEmpty" }, &values));
                } else if pair["effect"].is_number() {
                    let mut values = pair_name.to_vec();
                    values.push(("effect", num("stat", &pair["effect"])));
                    readings.push(m("fpEffect", &values));
                } else if pair["departure"].is_number() {
                    let mut values = pair_name.to_vec();
                    values.push(("departure", num("stat", &pair["departure"])));
                    readings.push(m("fpDeparture", &values));
                }
            }
            plots.push(plot(m("fpInteractionTitle", &[("response", json!(response))]), y_title, &result["mean"], panels));
        }
    }
    closing(&mut readings, unbalanced);
    let terms: &[(&str, &str)] = if pairs {
        &[
            ("fpInteractionTerm", "glossaryFpInteraction"),
            ("fpDepartureTerm", "glossaryFpDeparture"),
            ("fpOverallTerm", "glossaryFpOverall"),
        ]
    } else {
        &[("fpMainTerm", "glossaryFpMain"), ("fpSpread", "glossaryFpSpread"), ("fpOverallTerm", "glossaryFpOverall")]
    };
    let (plain, details) = crate::views::plain::anova::factor_story(&meta, &value, pairs);
    let result = json!({
        "kind": "test",
        "command": if pairs { "stat.anova.interaction" } else { "stat.anova.main-effects" },
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "plots": plots,
        "readings": readings,
        "glossary": glossary(terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
