//! Regression with life data (P11): its Python, its input for the engine and its reader. How long
//! units last, by predictors that are numbers or groups, their products and squares, with
//! whatever was still running counted for what it says. Reference: J. F. Lawless, Statistical
//! Models and Methods for Lifetime Data, 2nd ed. (Wiley, 2003), chapter 6.

use serde_json::{Value, json};
use statlab_core::life::Family;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::{MOST_LEVELS, coefficient_name, model_terms, new_rows, new_rows_json, new_rows_py, predictor_names, term_name};
use super::graphs::group_index;
use super::life_python::{DISTRIBUTIONS, LIFE_FIT, LIFE_REGRESSION};
use super::life_stress::{
    LIFE_FAMILIES, LifeColumns, checks_table, ends_of, family_name, floats, life_head, life_input, life_meta, life_rows, of_logs,
    parameter_name, percent_of, residual_plots, units_table,
};
use super::trend_analysis::py_list;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::{fit_regression as regression_words, life_regression as words, life_stress as shared, list};

/// Regression with life data's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct LifeRegressionSettings {
    pub life: LifeColumns,
    pub family: String,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// `linear`, `interactions` or `quadratic`.
    pub model: String,
    pub given: Option<f64>,
    pub percents: Vec<f64>,
    pub survival_at: Vec<f64>,
    pub level: f64,
    /// Whether to predict at the rows with every predictor but no life.
    pub predict: bool,
    pub residuals: bool,
}

/// The run of a regression with life data: its Python, its meta and the engine's input.
pub fn life_regression_script(
    worksheet: &Worksheet,
    settings: &LifeRegressionSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    if !LIFE_FAMILIES.contains(&settings.family.as_str()) {
        return Err("Choose the distribution of the lives.".to_owned());
    }
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("The model needs at least one predictor.".to_owned());
    }
    let terms = model_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be linear, with interactions or quadratic.")?;
    let columns: Vec<_> = settings.continuous.iter().map(|&c| values_of(worksheet, c)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let complete = |i: usize| {
        columns.iter().all(|c| c.get(i).and_then(finite).is_some()) && groups.iter().all(|g| g.of.get(i).copied().flatten().is_some())
    };
    let rows = life_rows(worksheet, &settings.life, complete)?;
    let present: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let mut present: Vec<usize> = rows.rows.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            present
        })
        .collect();
    if present.iter().any(|levels| levels.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    let levels: Vec<Vec<String>> =
        groups.iter().zip(&present).map(|(group, present)| present.iter().map(|&g| group.labels[g].clone()).collect()).collect();
    let codes: Vec<Vec<usize>> = groups
        .iter()
        .zip(&present)
        .map(|(group, present)| {
            rows.rows.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect()
        })
        .collect();
    let x: Vec<Vec<f64>> = columns.iter().map(|c| rows.rows.iter().filter_map(|&i| c.get(i).and_then(finite)).collect()).collect();
    let names: Vec<String> = settings.continuous.iter().map(|&c| variable_name(worksheet, c)).collect();
    // A row with no life at all (with a status, no time) is one to predict.
    let new = if settings.predict {
        let times = values_of(worksheet, settings.life.times);
        let ends = settings.life.ends.map(|c| values_of(worksheet, c));
        let lived = |i: usize| times.get(i).and_then(finite).is_some() || ends.is_some_and(|c| c.get(i).and_then(finite).is_some());
        let new = new_rows(lived, &columns, &groups, &present, |_| true)?;
        Some(new).filter(|new| !new.rows.is_empty())
    } else {
        None
    };
    let times = variable_name(worksheet, settings.life.times);
    let continuous_py: Vec<String> = names
        .iter()
        .zip(&x)
        .map(|(name, values)| {
            let values: Vec<Option<f64>> = values.iter().map(|&v| Some(v)).collect();
            format!("    {{\"name\": {}, \"values\": [\n{}\n    ]}},", json_text(name), py_list(&values))
        })
        .collect();
    let categorical_py: Vec<String> = groups
        .iter()
        .zip(&levels)
        .zip(&codes)
        .map(|((group, levels), codes)| {
            let codes: Vec<String> = codes.iter().map(usize::to_string).collect();
            format!("    {{\"name\": {}, \"levels\": {}, \"codes\": [{}]}},", json_text(&group.name), json_texts(levels), codes.join(", "))
        })
        .collect();
    let places: Vec<usize> = rows.rows.iter().map(|i| i + 1).collect();
    let mut code = format!(
        "# Regression with life data, {times}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport bisect\nimport itertools\nimport math\n\nimport numpy as np\nfrom scipy import special\n\n{}# The numeric predictors.\ncontinuous = [\n{}\n]\n# The categorical predictors: their levels (the first the reference) and each record's level.\ncategorical = [\n{}\n]\n# The terms: each a list of predictors, the numeric first (0, 1, ...), then the categorical.\nterms = {}\nrows = [{}]  # each record's place in the worksheet\n# The rows to predict at (None: none).\npredict = {}\n\n",
        life_head(&rows, &settings.family, settings.given, settings.level, &settings.percents, &settings.survival_at),
        continuous_py.join("\n"),
        categorical_py.join("\n"),
        serde_json::to_string(&terms).unwrap_or_default(),
        places.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
        new_rows_py(new.as_ref()),
    );
    for part in [DISTRIBUTIONS, "\n\n", LIFE_FIT, "\n\n", LIFE_REGRESSION] {
        code.push_str(part);
    }
    code.push_str(PRINT);
    let mut input = life_input(&rows, &settings.family, settings.given, settings.level, &settings.percents, &settings.survival_at);
    input["continuous"] = json!(x);
    input["categorical"] = levels.iter().zip(&codes).map(|(levels, codes)| json!({ "levels": levels, "codes": codes })).collect();
    input["terms"] = json!(terms);
    input["rows"] = json!(places);
    let mut meta = life_meta(worksheet, &settings.life, &rows);
    if let Some(new) = &new {
        let (predict, shown) = new_rows_json(new, &levels);
        input["predict"] = predict;
        meta["predict"] = shown;
    }
    meta["family"] = json!(settings.family);
    meta["logs"] = json!(Family::from_id(&settings.family).is_some_and(Family::is_log));
    meta["continuous"] = json!(names);
    meta["ranges"] = x
        .iter()
        .map(|values| {
            json!([values.iter().copied().fold(f64::INFINITY, f64::min), values.iter().copied().fold(f64::NEG_INFINITY, f64::max)])
        })
        .collect();
    meta["categorical"] = groups.iter().zip(&levels).map(|(group, levels)| json!({ "name": group.name, "levels": levels })).collect();
    meta["terms"] = json!(terms);
    meta["model"] = json!(settings.model);
    meta["percents"] = json!(settings.percents);
    meta["survivalAt"] = json!(settings.survival_at);
    meta["level"] = json!(percent_of(settings.level));
    meta["residuals"] = json!(settings.residuals);
    meta["decimals"] = json!(data_decimals(values_of(worksheet, settings.life.times).iter()));
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

/// What the script prints once `result` is worked out.
const PRINT: &str = r#"
predictors = [v["name"] for v in continuous + categorical]
for b in result["coefficients"]:
    name = "constant" if b["term"] is None else "*".join(predictors[f] for f in terms[b["term"]]) + (f" {b['levels']}" if b["levels"] else "")
    print(f"{name}: left out" if b["aliased"] else f"{name}: {b['estimate']:.6g} (SE {b['se']:.4g})")
if result["spread"] is not None:
    print(f"{result['spread']['name']}: {result['spread']['estimate']:.6g}")
for one in result["predictions"]:
    for percent, t in zip(percents, one["percentiles"]):
        print(f"Row {one['row']}: {percent}% failed by {t['estimate']:.6g} ({t['lower']:.6g} to {t['upper']:.6g})")
"#;

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The columns that say which new row a line of a table is for.
fn new_row_heads(meta: &Value) -> Vec<(Value, &'static str)> {
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let mut heads = vec![(p("regObs"), "count")];
    let names = predictor_names(meta);
    heads.extend(
        names.iter().enumerate().map(|(f, name)| (m("lstName", &[("name", json!(name))]), if f < continuous { "sig6" } else { "text" })),
    );
    heads
}

fn new_row(meta: &Value, at: &Value, i: usize) -> Vec<Value> {
    let shown = &meta["predict"];
    let mut row = vec![at["row"].clone()];
    for key in ["continuous", "categorical"] {
        row.extend(shown[key].as_array().into_iter().flatten().map(|values| values[i].clone()));
    }
    row
}

/// Regression with life data's result, from the engine's output and the builder's meta.
pub fn read_life_regression(
    id: &str,
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let tests = value["terms"].as_array()?;
    let terms: Vec<Vec<usize>> = meta["terms"]
        .as_array()?
        .iter()
        .map(|t| t.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect())
        .collect();
    if coefficients.is_empty() || tests.len() != terms.len() {
        return None;
    }
    let names = predictor_names(&meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let level = num("number", &meta["level"]);
    let mut tables = vec![units_table(p("lrUnitsCaption"), Vec::new(), vec![(Vec::new(), &value["counts"], Value::Null)])];
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    if !factors.is_empty() {
        tables.push(table(
            p("fitFactorCaption"),
            &[(p("fitFactor"), "text"), (p("fitLevels"), "count"), (p("fitValues"), "text")],
            factors
                .iter()
                .map(|f| {
                    let levels: Vec<&str> = f["levels"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                    vec![f["name"].clone(), json!(levels.len()), json!(levels.join(", "))]
                })
                .collect(),
        ));
    }
    // The coefficients, with the shape or scale.
    let mut heads = vec![(p("lstTerm"), "text"), (p("lstCoef"), "sig6"), (p("lstSe"), "sig4")];
    heads.extend(ends_of(&meta));
    heads.extend([(p("lstZ"), "fixed2"), (p("lstP"), "p")]);
    let mut rows: Vec<Vec<Value>> = coefficients
        .iter()
        .map(|c| {
            let mut row = vec![coefficient_name(&meta, c)];
            row.extend(["estimate", "se", "lower", "upper", "z", "p"].iter().map(|key| c[key].clone()));
            row
        })
        .collect();
    let spread = &value["spread"];
    if spread.is_object() {
        let name = parameter_name(&spread["name"]);
        let fixed = spread["fixed"].as_bool() == Some(true);
        let name = if fixed { m("lstFixedAt", &[("name", name)]) } else { name };
        let or_none = |key: &str| if fixed { Value::Null } else { spread[key].clone() };
        rows.push(vec![name, spread["estimate"].clone(), or_none("se"), or_none("lower"), or_none("upper"), Value::Null, Value::Null]);
    }
    tables.push(table(p("lrCoefCaption"), &heads, rows));
    // The terms' tests.
    let line = |name: Value, df: &Value, wald: &Value, lr: &Value| {
        vec![name, df.clone(), wald["chi"].clone(), wald["p"].clone(), lr["chi"].clone(), lr["p"].clone()]
    };
    let regression = &value["regression"];
    let mut rows = Vec::new();
    if regression.is_object() {
        rows.push(line(p("lrModel"), &regression["df"], &Value::Null, regression));
    }
    for (term, test) in terms.iter().zip(tests) {
        rows.push(line(m("fitIndent", &[("name", json!(term_name(&names, term)))]), &test["df"], &test["wald"], &test["lr"]));
    }
    tables.push(table(
        p("lrTestsCaption"),
        &[
            (p("lstTerm"), "text"),
            (p("lstDf"), "count"),
            (p("lrWald"), "fixed2"),
            (p("lstP"), "p"),
            (p("lrLr"), "fixed2"),
            (p("lstP"), "p"),
        ],
        rows,
    ));
    let ratios = value["ratios"].as_array().cloned().unwrap_or_default();
    if !ratios.is_empty() {
        let name = |r: &Value| {
            let f = r["predictor"].as_u64().unwrap_or(0) as usize;
            let name = json!(names.get(f).cloned().unwrap_or_default());
            if f < continuous {
                return m("glmPerUnit", &[("name", name), ("unit", num("number", &json!(words::step_of(&meta, f))))]);
            }
            let levels = &meta["categorical"][f - continuous]["levels"];
            let at = |key: &str| levels[r[key].as_u64().unwrap_or(0) as usize].clone();
            m("glmLevelPair", &[("name", name), ("a", at("levelA")), ("b", at("levelB"))])
        };
        let mut heads = vec![(p("glmComparison"), "text"), (p("lrRatio"), "sig4")];
        heads.extend(ends_of(&meta).map(|(head, _)| (head, "sig4")));
        // A predictor's ratio is for the step In plain words tells, a power of ten its range holds.
        let rows = ratios
            .iter()
            .map(|r| {
                let f = r["predictor"].as_u64().unwrap_or(0) as usize;
                let step = if f < continuous { words::step_of(&meta, f) } else { 1.0 };
                let over = |key: &str| json!(r[key].as_f64().map(|ratio| ratio.powf(step)));
                vec![name(r), over("ratio"), over("lower"), over("upper")]
            })
            .collect();
        tables.push(table(p("lrRatiosCaption"), &heads, rows));
    }
    let [lack_name, shape_name] = words::check_names(&value);
    tables.extend(checks_table(vec![(lack_name, &value["lackOfFit"]), (shape_name, &value["shapes"])]));
    // The new rows.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    let percents = floats(&meta["percents"]);
    let note = |at: &Value| if at["beyond"].as_bool() == Some(true) { p("lrBeyondNote") } else { json!("") };
    if !predictions.is_empty() && !percents.is_empty() {
        let mut heads = new_row_heads(&meta);
        heads.extend([(p("lstPercentCol"), "number"), (p("lstLife"), "sig6")]);
        heads.extend(ends_of(&meta));
        heads.push((p("regNote"), "text"));
        let rows = predictions
            .iter()
            .enumerate()
            .flat_map(|(i, at)| {
                let first = new_row(&meta, at, i);
                percents.iter().enumerate().map(move |(k, percent)| {
                    let t = &at["percentiles"][k];
                    let mut row = first.clone();
                    row.extend([json!(percent), t["estimate"].clone(), t["lower"].clone(), t["upper"].clone(), note(at)]);
                    row
                })
            })
            .collect();
        tables.push(table(p("lrPredictCaption"), &heads, rows));
    }
    let times = floats(&meta["survivalAt"]);
    if !predictions.is_empty() && !times.is_empty() {
        let mut heads = new_row_heads(&meta);
        heads.extend([(p("lstLife"), "sig6"), (p("lstSurvival"), "fixed4")]);
        heads.extend(ends_of(&meta).map(|(head, _)| (head, "fixed4")));
        heads.push((p("regNote"), "text"));
        let rows = predictions
            .iter()
            .enumerate()
            .flat_map(|(i, at)| {
                let first = new_row(&meta, at, i);
                times.iter().enumerate().map(move |(k, t)| {
                    let s = &at["survival"][k]["survival"];
                    let mut row = first.clone();
                    row.extend([json!(t), s["estimate"].clone(), s["lower"].clone(), s["upper"].clone(), note(at)]);
                    row
                })
            })
            .collect();
        tables.push(table(p("lrLastingCaption"), &heads, rows));
    }
    tables.push(table(
        p("lstFitCaption"),
        &[(p("lstDistribution"), "text"), (p("lstLogLikelihood"), "sig6"), (p("lstAic"), "fixed2")],
        vec![vec![family_name(&meta), value["logLikelihood"].clone(), value["aic"].clone()]],
    ));

    // The readings: the location's equation at each combination of the groups, and the tests.
    let mut readings = Vec::new();
    let mut linear = meta.clone();
    let times_name = meta["times"].as_str().unwrap_or_default();
    linear["response"] = json!(if of_logs(&meta) { format!("ln({times_name})") } else { times_name.to_owned() });
    readings.extend(regression_words::equations(&linear, &value).into_iter().map(|equation| m("lrEquationIs", &[("equation", equation)])));
    if let Some(chance) = regression["p"].as_f64() {
        readings.push(m(if chance < shared::ALPHA { "lrShown" } else { "lrNone" }, &[("p", crate::views::plain::p_shown(chance))]));
        let shown: Vec<Value> = terms
            .iter()
            .zip(tests)
            .filter(|(_, test)| words::term_p(test).is_some_and(|v| v < shared::ALPHA))
            .map(|(term, _)| json!(term_name(&names, term)))
            .collect();
        readings.push(if shown.is_empty() { p("fitTermsNone") } else { m("fitTermsShown", &[("terms", list(shown))]) });
    }
    let spread_word = p(if spread["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" });
    for (test, below, above) in [("lackOfFit", "lrLackShown", "lrLackNone"), ("shapes", "altShapesShown", "altShapesNone")] {
        let Some(chance) = value[test]["p"].as_f64() else { continue };
        let mut values = vec![("p", crate::views::plain::p_shown(chance))];
        if test == "shapes" {
            values.push(("spread", spread_word.clone()));
        }
        readings.push(m(if chance < shared::ALPHA { below } else { above }, &values));
    }
    for (i, at) in predictions.iter().enumerate().take(3) {
        for k in shared::told(&percents) {
            let t = &at["percentiles"][k];
            if t["estimate"].is_null() {
                continue;
            }
            readings.push(m(
                "altUseReading",
                &[
                    ("use", regression_words::settings_of(&meta, i)),
                    ("percent", num("number", &json!(percents[k]))),
                    ("life", num("sig6", &t["estimate"])),
                    ("level", level.clone()),
                    ("lower", num("sig6", &t["lower"])),
                    ("upper", num("sig6", &t["upper"])),
                ],
            ));
        }
    }
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(&meta, c)).collect();
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", list(aliased))]));
    }
    let plots = if meta["residuals"].as_bool() != Some(false) { residual_plots(&meta, &value) } else { Vec::new() };
    let (plain, details) = words::life_regression_story(&meta, &value);
    let mut entries = vec![("lstCensoredTerm", "glossaryLstCensored")];
    if of_logs(&meta) {
        entries.push(("lrRatioTerm", "glossaryLrRatio"));
    }
    if meta["family"] == "weibull" {
        entries.push(("lstShapeTerm", "glossaryLstShape"));
    }
    if !predictions.is_empty() {
        entries.push(("lstPercentileTerm", "glossaryLstPercentile"));
    }
    entries.extend([("lrResidualTerm", "glossaryLrResidual"), ("lstLikelihoodTerm", "glossaryLstLikelihood")]);
    finish(json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "stressPlots": plots,
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
