//! Stat › Quality Tools › Individual distribution identification and Johnson transformation (P11):
//! the Show-code Python that fits what the Rust engine fits (statlab-engine's `distribution_id.rs`
//! and `johnson.rs`), the same data for the engine, and the readers that turn the engine's output
//! into a "test" result with its tables, its probability plots four to a graph and, for the
//! transformation, the p-value against z.

use serde_json::{Value, json};
use statlab_core::pymath::normal_inv_cdf;
use statlab_data::js;
use statlab_data::operations::store_column;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet, used_column_count};

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fits_python::{BASE, FITS, IDENTIFY, JOHNSON, PLOT, TRANSFORM};
use super::{Built, PythonScript, finite, json_text, values_of};
use crate::views::plain::{fits as words, num};

/// The settings of an identification as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DistributionIdSettings {
    /// One column, or several whose rows are subgroups.
    pub columns: Vec<usize>,
    pub families: Vec<String>,
    /// As percents.
    pub percents: Vec<f64>,
    /// As a fraction (0.95).
    pub confidence: f64,
    /// Box-Cox's λ: "rounded" or "optimal".
    pub lambda: String,
    /// The p-value a Johnson transformation must pass.
    pub criterion: f64,
}

/// The settings of a Johnson transformation as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct JohnsonSettings {
    pub columns: Vec<usize>,
    pub criterion: f64,
    /// Write the transformed values into new columns.
    pub store: bool,
}

/// The columns' values row by row, their names and the most decimals they are written with.
pub(super) fn pooled(worksheet: &Worksheet, columns: &[usize]) -> Result<(Vec<Option<f64>>, String, usize), String> {
    if columns.is_empty() {
        return Err("Choose a column.".to_owned());
    }
    let cells: Vec<_> = columns.iter().map(|&c| values_of(worksheet, c)).collect();
    let rows = cells.iter().map(|c| c.len()).max().unwrap_or(0);
    let mut values = Vec::with_capacity(rows * columns.len());
    for row in 0..rows {
        values.extend(cells.iter().map(|c| c.get(row).and_then(finite)));
    }
    let name = columns.iter().map(|&c| variable_name(worksheet, c)).collect::<Vec<_>>().join(", ");
    let decimals = cells.iter().map(|c| data_decimals(c.iter())).max().unwrap_or(0);
    Ok((values, name, decimals))
}

/// Values as a Python list, ten to a line.
pub(super) fn python_list(values: &[Option<f64>]) -> String {
    let lines: Vec<String> = values
        .chunks(10)
        .map(|chunk| chunk.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", "))
        .collect();
    format!("[\n    {}\n]", lines.join(",\n    "))
}

fn numbers(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn opening(title: &str) -> String {
    format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import optimize, special\n\n"
    )
}

pub fn distribution_id_script(worksheet: &Worksheet, settings: &DistributionIdSettings) -> Result<Built, String> {
    let (values, name, decimals) = pooled(worksheet, &settings.columns)?;
    let mut code = opening("Individual distribution identification");
    code.push_str(&format!(
        "# {}, None where a value is missing.\nvalues = {}\nfamilies = [{}]\npercents = {}  # the percentiles\nconfidence = {}\nlambda_choice = {}  # Box-Cox's lambda: \"rounded\" (to 0.5) or \"optimal\"\ncriterion = {}  # the p-value a Johnson transformation must pass\n\n",
        name.replace('\n', " "),
        python_list(&values),
        settings.families.iter().map(|id| json_text(id)).collect::<Vec<_>>().join(", "),
        numbers(&settings.percents),
        js::number_to_string(settings.confidence),
        json_text(&settings.lambda),
        js::number_to_string(settings.criterion),
    ));
    for part in [BASE, JOHNSON, FITS, PLOT, IDENTIFY] {
        code.push_str(part);
    }
    let input = json!({
        "values": values, "families": settings.families, "percents": settings.percents, "confidence": settings.confidence,
        "lambdaChoice": settings.lambda, "criterion": settings.criterion,
    });
    let meta = json!({ "name": name, "decimals": decimals });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

pub fn johnson_script(worksheet: &Worksheet, settings: &JohnsonSettings) -> Result<Built, String> {
    let (values, name, decimals) = pooled(worksheet, &settings.columns)?;
    let mut code = opening("The Johnson transformation");
    code.push_str("nan = math.nan\n\n");
    code.push_str(&format!(
        "# {}, None where a value is missing.\nvalues = {}\ncriterion = {}  # the p-value the transformation must pass\n\n",
        name.replace('\n', " "),
        python_list(&values),
        js::number_to_string(settings.criterion),
    ));
    for part in [BASE, JOHNSON, TRANSFORM] {
        code.push_str(part);
    }
    let names: Vec<String> = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect();
    let input = json!({ "values": values, "criterion": settings.criterion });
    let meta = json!({ "name": name, "decimals": decimals, "names": names, "store": settings.store });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// A distribution's name as a message.
pub(crate) fn name_of(id: &str) -> Value {
    p(&format!("diDist_{}", id.replace('-', "_")))
}

/// A p-value as a cell: the number, or the bound the tables end at.
pub(crate) fn p_cell(value: &Value) -> Value {
    match (value["value"].as_f64(), value["bound"].as_str()) {
        (Some(v), Some("<")) => m("diPBelow", &[("p", num("number", v))]),
        (Some(v), Some(_)) => m("diPAbove", &[("p", num("number", v))]),
        (Some(v), None) => m("diPIs", &[("p", num("p", v))]),
        _ => p("diDash"),
    }
}

/// A test's p-value, which has no bound but its size.
fn exact_cell(value: Option<f64>) -> Value {
    match value {
        Some(v) if v < 0.0005 => m("diPBelow", &[("p", num("number", 0.001))]),
        Some(v) => m("diPIs", &[("p", num("p", v))]),
        None => p("diDash"),
    }
}

/// Johnson's function with its constants, as a message.
pub(crate) fn johnson_function(best: &Value) -> Value {
    let value = |key: &str| best[key].as_f64().unwrap_or(f64::NAN);
    let at = |key: &str| (key.to_owned(), num("sig6", value(key)));
    let (curve, from, last) = match best["curve"].as_str() {
        Some("SB") => ("Sb", value("low"), Some("high")),
        Some("SL") => ("Sl", value("epsilon"), None),
        _ => ("Su", value("epsilon"), Some("lambda")),
    };
    // x − (−2.9) reads x + 2.9.
    let key = format!("joFunction{curve}{}", if from < 0.0 { "Below" } else { "" });
    let mut values = vec![at("gamma"), at("eta"), ("low".to_owned(), num("sig6", from.abs()))];
    values.extend(last.map(at));
    let values: Vec<(&str, Value)> = values.iter().map(|(name, value)| (name.as_str(), value.clone())).collect();
    m(&key, &values)
}

/// A fit's parameter by name.
pub(crate) fn parameter(fit: &Value, name: &str) -> Option<f64> {
    fit["parameters"].as_array()?.iter().find(|pair| pair[0].as_str() == Some(name))?[1].as_f64()
}

/// The Box-Cox or Johnson function of a fit, as a message.
pub(crate) fn function_of(fit: &Value) -> Option<Value> {
    match fit["id"].as_str()? {
        "box-cox" => {
            let lambda = parameter(fit, "lambda")?;
            Some(if lambda == 0.0 { p("diBoxCoxLog") } else { m("diBoxCoxPower", &[("lambda", num("sig6", lambda))]) })
        }
        "johnson" => {
            let at = |key: &str| json!(parameter(fit, key));
            let high = parameter(fit, "epsilon").zip(parameter(fit, "width")).map(|(e, w)| e + w);
            Some(johnson_function(&json!({
                "curve": fit["curve"], "gamma": at("gamma"), "eta": at("eta"), "epsilon": at("epsilon"), "lambda": at("width"),
                "low": at("epsilon"), "high": high,
            })))
        }
        _ => None,
    }
}

/// One plot of a graph of probability plots, from the engine's.
pub(super) fn fit_plot(id: &str, plot: &Value, note: Value, name: &Value) -> Value {
    let axis = plot["axis"].as_str().unwrap_or("plain");
    json!({
        "title": name_of(id),
        "note": note,
        "xTitle": match axis {
            "past" => m("diPastAxis", &[("name", name.clone())]),
            "transformed" => m("diTransformedAxis", &[("name", name.clone())]),
            _ => m("testText", &[("text", name.clone())]),
        },
        "log": axis == "past" || axis == "log",
        "xs": plot["xs"], "scores": plot["scores"], "heights": plot["heights"], "line": plot["line"], "lower": plot["lower"],
        "upper": plot["upper"], "ticks": plot["ticks"],
    })
}

/// The statistic and its p-value under a plot's title.
pub(super) fn note_of(fit: &Value) -> Value {
    let ad = num("fixed3", fit["ad"].as_f64().unwrap_or(f64::NAN));
    if fit["p"].is_null() { m("diNoteAd", &[("ad", ad)]) } else { m("diNote", &[("ad", ad), ("p", p_cell(&fit["p"]))]) }
}

pub fn read_distribution_id(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let fits = value["fits"].as_array()?;
    let percents = value["percents"].as_array()?;
    let name = &meta["name"];
    value["n"].as_f64()?;
    let mut tables = vec![table(
        m("diDataTable", &[("name", name.clone())]),
        &[
            (p("cmN"), "count"),
            (p("diMissing"), "count"),
            (p("cmMean"), "sig6"),
            (p("cmSd"), "sig6"),
            (p("diMedian"), "sig6"),
            (p("diMinimum"), "sig6"),
            (p("diMaximum"), "sig6"),
            (p("diSkewness"), "sig4"),
            (p("diKurtosis"), "sig4"),
        ],
        vec![
            ["n", "missing", "mean", "sd", "median", "min", "max", "skewness", "kurtosis"].iter().map(|key| value[*key].clone()).collect(),
        ],
    )];
    let there: Vec<&Value> = fits.iter().filter(|fit| fit["left"].is_null()).collect();
    // The remarks take a column only when there is one.
    let held = |fit: &Value| fit["held"] == json!(true) && fit["id"] != json!("exponential2");
    let remarks = fits.iter().any(|fit| fit["left"].is_string() || held(fit));
    let rows = fits
        .iter()
        .map(|fit| {
            let id = fit["id"].as_str().unwrap_or("normal");
            let mut row = match fit["left"].as_str() {
                Some(left) => vec![name_of(id), Value::Null, p("diDash"), p("diDash"), p(&format!("diLeft_{}", left.replace('-', "_")))],
                None => vec![
                    name_of(id),
                    fit["ad"].clone(),
                    p_cell(&fit["p"]),
                    exact_cell(fit["test"][1].as_f64()),
                    p(if held(fit) { "diHeld" } else { "diDash" }),
                ],
            };
            row.truncate(if remarks { 5 } else { 4 });
            row
        })
        .collect();
    let head = [(p("cmDistribution"), "text"), (p("diAd"), "fixed3"), (p("diP"), "text"), (p("diLrt"), "text"), (p("diRemark"), "text")];
    tables.push(table(p("diFitTable"), &head[..if remarks { 5 } else { 4 }], rows));
    if !there.is_empty() {
        let rows = there
            .iter()
            .map(|fit| {
                let mut row = vec![name_of(fit["id"].as_str().unwrap_or("normal"))];
                row.extend(["location", "shape", "scale", "threshold"].iter().map(|key| json!(parameter(fit, key))));
                row
            })
            .collect();
        tables.push(table(
            p("diParameterTable"),
            &[
                (p("cmDistribution"), "text"),
                (p("cmLocation"), "sig6"),
                (p("cmShape"), "sig6"),
                (p("cmScale"), "sig6"),
                (p("diThreshold"), "sig6"),
            ],
            rows,
        ));
    }
    let functions: Vec<Vec<Value>> = there.iter().filter_map(|fit| Some(vec![name_of(fit["id"].as_str()?), function_of(fit)?])).collect();
    if !functions.is_empty() {
        tables.push(table(p("diFunctionTable"), &[(p("diTransformation"), "text"), (p("diFunction"), "text")], functions));
    }
    if !percents.is_empty() && !there.is_empty() {
        let mut rows = Vec::new();
        for fit in &there {
            for (percent, row) in percents.iter().zip(fit["percentiles"].as_array()?) {
                let mut cells = vec![name_of(fit["id"].as_str()?), percent.clone()];
                cells.extend((0..4).map(|i| row[i].clone()));
                rows.push(cells);
            }
        }
        tables.push(table(
            m("diPercentileTable", &[("level", num("percent", value["confidence"].as_f64()?))]),
            &[
                (p("cmDistribution"), "text"),
                (p("diPercent"), "number"),
                (p("diPercentile"), "sig6"),
                (p("diSe"), "sig6"),
                (p("diLower"), "sig6"),
                (p("diUpper"), "sig6"),
            ],
            rows,
        ));
    }
    let graphs: Vec<Value> = there
        .chunks(4)
        .enumerate()
        .map(|(k, four)| {
            json!({
                "title": m("diPlotTitle", &[("name", name.clone()), ("part", num("count", (k + 1) as f64)), ("parts", num("count", there.len().div_ceil(4) as f64))]),
                "yTitle": p("diPercent"),
                "key": m("diPlotKey", &[("level", num("percent", value["confidence"].as_f64().unwrap_or(0.95)))]),
                "shares": value["shares"],
                "plots": four.iter().map(|fit| fit_plot(fit["id"].as_str().unwrap_or("normal"), &fit["plot"], note_of(fit), name)).collect::<Vec<_>>(),
            })
        })
        .collect();
    let (plain, details) = words::identification_story(&meta, &value);
    let mut result = json!({
        "kind": "test",
        "command": "stat.quality.distribution-id",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": words::identification_readings(&value),
        "glossary": glossary(&[
            ("diAd", "glossaryDiAd"),
            ("diP", "glossaryDiP"),
            ("diLrt", "glossaryDiLrt"),
            ("diThreshold", "glossaryDiThreshold"),
            ("diPercentile", "glossaryDiPercentile"),
        ]),
    });
    if !graphs.is_empty() {
        result["fits"] = json!(graphs);
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A normal probability plot for a graph of them, with the line of its mean and standard deviation.
fn normal_panel(title: Value, side: &Value, x_title: Value) -> Option<Value> {
    let (mean, sd) = (side["mean"].as_f64()?, side["sd"].as_f64()?);
    let heights: Vec<f64> = (0..=16).map(|k| -4.0 + 0.5 * f64::from(k)).collect();
    let line: Vec<f64> = heights.iter().map(|h| mean + sd * h).collect();
    let none = vec![Value::Null; heights.len()];
    let ticks: Vec<[f64; 2]> =
        [0.1, 1.0, 5.0, 10.0, 25.0, 50.0, 75.0, 90.0, 95.0, 99.0, 99.9].iter().map(|t| [*t, normal_inv_cdf(t / 100.0)]).collect();
    Some(json!({
        "title": title,
        "note": m("diNote", &[("ad", num("fixed3", side["ad"].as_f64()?)), ("p", p_cell(&side["p"]))]),
        "xTitle": x_title,
        "log": false,
        "xs": side["plot"]["xs"], "scores": side["plot"]["scores"], "heights": heights, "line": line, "lower": none, "upper": none,
        "ticks": ticks,
    }))
}

pub fn read_johnson(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let name = &meta["name"];
    let status = value["status"].as_str()?;
    let (before, best) = (&value["before"], &value["best"]);
    let found = status == "found";
    let mut rows = vec![vec![
        p("joOriginal"),
        value["n"].clone(),
        before["mean"].clone(),
        before["sd"].clone(),
        before["ad"].clone(),
        p_cell(&before["p"]),
    ]];
    if !best.is_null() {
        rows.push(vec![
            p(if found { "joTransformed" } else { "joBestTried" }),
            value["n"].clone(),
            best["mean"].clone(),
            best["sd"].clone(),
            best["ad"].clone(),
            p_cell(&best["p"]),
        ]);
    }
    let mut tables = vec![table(
        m("joCompareTable", &[("name", name.clone())]),
        &[
            (p("joData"), "text"),
            (p("cmN"), "count"),
            (p("cmMean"), "sig6"),
            (p("cmSd"), "sig6"),
            (p("diAd"), "fixed3"),
            (p("diP"), "text"),
        ],
        rows,
    )];
    if !best.is_null() {
        tables.push(table(
            p(if found { "joFunctionTable" } else { "joTriedTable" }),
            &[(p("cmItem"), "text"), (p("cmValue"), "text")],
            vec![
                vec![p("joCurve"), p(&format!("joCurve_{}", best["curve"].as_str()?))],
                vec![p("diFunction"), johnson_function(best)],
                vec![p("joZ"), m("joNumber", &[("value", num("number", best["z"].as_f64()?))])],
            ],
        ));
        let mut rows = Vec::new();
        for (key, from) in [("joGamma", "gamma"), ("joEta", "eta"), ("joEpsilon", "epsilon"), ("joLambda", "lambda")] {
            if best[from].is_number() {
                rows.push(vec![p(key), best[from].clone()]);
            }
        }
        for (key, i) in [("joFarLow", 0), ("joLow", 1), ("joHigh", 2), ("joFarHigh", 3)] {
            rows.push(vec![p(key), best["quantiles"][i].clone()]);
        }
        rows.push(vec![p("joRatio"), best["ratio"].clone()]);
        tables.push(table(p("joConstantTable"), &[(p("cmItem"), "text"), (p("cmValue"), "sig6")], rows));
    }
    let text = m("testText", &[("text", name.clone())]);
    let mut plots = vec![normal_panel(p("joOriginal"), before, text)?];
    if !best.is_null() {
        plots.push(normal_panel(
            p(if found { "joTransformed" } else { "joBestTried" }),
            best,
            m("diTransformedAxis", &[("name", name.clone())]),
        )?);
    }
    let points = value["points"].as_array()?;
    let mut result = json!({
        "kind": "test",
        "command": "stat.quality.johnson",
        "decimals": meta["decimals"],
        "tables": tables,
        "fits": [{
            "title": m("joPlotTitle", &[("name", name.clone())]),
            "yTitle": p("diPercent"),
            "key": p("joPlotKey"),
            "shares": value["shares"],
            "plots": plots,
        }],
        "readings": words::johnson_readings(&value),
        "glossary": glossary(&[("diAd", "glossaryDiAd"), ("diP", "glossaryJoP"), ("joZ", "glossaryJoZ"), ("joCurve", "glossaryJoCurve")]),
    });
    let stored = if found { stored_names(&meta) } else { Vec::new() };
    if !stored.is_empty() {
        let names = stored.join(", ");
        result["readings"].as_array_mut()?.push(m("joReadStored", &[("names", m("testText", &[("text", json!(names))]))]));
    }
    if points.iter().any(|point| point["p"]["value"].is_number()) {
        // A line for each run of one curve; a z that gives none leaves a gap.
        let mut series: Vec<Value> = Vec::new();
        for (k, curve) in ["SB", "SL", "SU"].iter().enumerate() {
            if !points.iter().any(|point| point["curve"].as_str() == Some(curve)) {
                continue;
            }
            series.push(json!({
                "name": p(&format!("joCurve_{curve}")),
                "xs": points.iter().map(|point| point["z"].clone()).collect::<Vec<_>>(),
                "ys": points.iter().map(|point| if point["curve"].as_str() == Some(curve) { point["p"]["value"].clone() } else { Value::Null }).collect::<Vec<_>>(),
                "color": k,
            }));
        }
        let mut marks = Vec::new();
        if let (Some(z), Some(pv)) = (best["z"].as_f64(), best["p"]["value"].as_f64()) {
            marks.push([z, pv]);
        }
        result["curves"] = json!([{
            "title": m("joSearchTitle", &[("name", name.clone())]),
            "xTitle": p("joZAxis"),
            "yTitle": p("joPAxis"),
            "series": series,
            "marks": marks,
            "reference": value["criterion"],
            "referenceName": p("joCriterionLine"),
            "key": p("joSearchKey"),
        }]);
    }
    let (plain, details) = words::johnson_story(&meta, &value);
    result["plain"] = json!(plain);
    result["details"] = json!(details);
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The names of the columns a Johnson transformation writes when it is asked to keep its transformed
/// values: one for each column analysed, named after it.
fn stored_names(meta: &Value) -> Vec<String> {
    let names = if meta["store"] == json!(true) { meta["names"].as_array() } else { None };
    names.map(|names| names.iter().map(|name| format!("{} (Johnson)", name.as_str().unwrap_or_default())).collect()).unwrap_or_default()
}

/// Those columns, once a curve is found. None for any other analysis.
pub fn stored_columns(command: &str, meta: &Value, value: &statlab_data::json::Js) -> Vec<Column> {
    let names = if command == "stat.quality.johnson" { stored_names(meta) } else { Vec::new() };
    let value = statlab_data::json::to_serde(value);
    let Some(values) = value["values"].as_array() else { return Vec::new() };
    let count = names.len().max(1);
    names
        .into_iter()
        .enumerate()
        .map(|(k, name)| {
            let cells = values.iter().skip(k).step_by(count).map(|v| v.as_f64().map(Cell::Number)).collect();
            Column { name, kind: ColumnType::Numeric, values: cells }
        })
        .collect()
}

/// The worksheet with those columns after its last used one.
pub fn with_stored(worksheet: &Worksheet, columns: Vec<Column>) -> Worksheet {
    columns.into_iter().fold(worksheet.clone(), |worksheet, column| {
        let at = used_column_count(&worksheet);
        store_column(&worksheet, at, column)
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use statlab_data::regional::DEFAULT_REGIONAL;

    use super::*;
    use crate::i18n::Lang;

    /// x − (−2.9) reads x + 2.9.
    #[test]
    fn johnsons_function_starts_below_zero_with_a_plus() {
        let words = |best: Value| crate::views::test_result::render(&[johnson_function(&best)], 0.0, DEFAULT_REGIONAL, Lang::En).concat();
        assert_eq!(words(json!({ "curve": "SB", "gamma": 1.5, "eta": 2.0, "low": -2.9, "high": 9.0 })), "1.5 + 2·ln((x + 2.9)/(9 − x))");
        assert_eq!(words(json!({ "curve": "SB", "gamma": 1.5, "eta": 2.0, "low": 2.9, "high": 9.0 })), "1.5 + 2·ln((x − 2.9)/(9 − x))");
        assert_eq!(words(json!({ "curve": "SL", "gamma": 1.5, "eta": 2.0, "epsilon": -2.9 })), "1.5 + 2·ln(x + 2.9)");
        assert_eq!(words(json!({ "curve": "SU", "gamma": 1.5, "eta": 2.0, "epsilon": -2.9, "lambda": 4.0 })), "1.5 + 2·asinh((x + 2.9)/4)");
    }
}
