//! Accelerated life testing (P11): its Python, its input for the engine and its reader. Units run
//! under one or two stresses harder than those of use; the relation of life to the stress, fitted
//! by maximum likelihood with whatever was still running counted for what it says, carries the
//! answer back to use. Reference: W. Nelson, Accelerated Testing (Wiley, 1990).

use serde_json::{Value, json};
use statlab_core::life::Family;
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::life_python::{ACCELERATED_LIFE, DISTRIBUTIONS, LIFE_FIT};
use super::life_stress::{
    LIFE_FAMILIES, LifeColumns, base_of, checks_table, ends_of, family_name, fitted_line, floats, life_head, life_input, life_meta,
    life_rows, of_logs, parameter_name, percent_of, percent_scale, py_row, residual_plots, series, units_table,
};
use super::trend_analysis::py_list;
use super::{Built, PythonScript, finite, json_text, values_of};
use crate::views::plain::{accelerated_life as words, life_stress as shared, list};

/// The relations of life to a stress.
pub const RELATIONS: &[&str] = &["arrhenius", "inverse", "power", "linear"];

/// The most conditions a probability plot shows, spread from the lowest stress to the highest.
const MOST_PLOTTED: usize = 8;

/// A stress: its column, how life goes with it, and its values in use.
#[derive(Clone, Debug, PartialEq)]
pub struct AltStress {
    pub column: usize,
    pub relation: String,
    pub design: Vec<f64>,
}

/// Accelerated life testing's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct AltSettings {
    pub life: LifeColumns,
    pub family: String,
    /// One or two; two conditions of use pair their values in order.
    pub stresses: Vec<AltStress>,
    pub interaction: bool,
    /// The shape (Weibull) or scale held rather than estimated.
    pub given: Option<f64>,
    pub percents: Vec<f64>,
    pub survival_at: Vec<f64>,
    pub level: f64,
    pub residuals: bool,
}

/// The run of an accelerated life test: its Python, its meta and the engine's input.
pub fn accelerated_life_script(worksheet: &Worksheet, settings: &AltSettings) -> Result<Built, String> {
    if !LIFE_FAMILIES.contains(&settings.family.as_str()) {
        return Err("Choose the distribution of the lives.".to_owned());
    }
    if !matches!(settings.stresses.len(), 1 | 2) || settings.stresses.iter().any(|s| !RELATIONS.contains(&s.relation.as_str())) {
        return Err("Choose one or two stresses and how life goes with each.".to_owned());
    }
    if settings.stresses.iter().any(|s| s.design.len() != settings.stresses[0].design.len()) {
        return Err(
            "Give both stresses the same number of conditions of use: the first value of one goes with the first of the other.".to_owned()
        );
    }
    let columns: Vec<_> = settings.stresses.iter().map(|s| values_of(worksheet, s.column)).collect();
    let rows = life_rows(worksheet, &settings.life, |i| columns.iter().all(|c| c.get(i).and_then(finite).is_some()))?;
    let names: Vec<String> = settings.stresses.iter().map(|s| variable_name(worksheet, s.column)).collect();
    let values: Vec<Vec<f64>> = columns.iter().map(|c| rows.rows.iter().filter_map(|&i| c.get(i).and_then(finite)).collect()).collect();
    let interaction = settings.interaction && settings.stresses.len() == 2;
    let times = variable_name(worksheet, settings.life.times);
    let stresses_py: Vec<String> = settings
        .stresses
        .iter()
        .zip(&names)
        .zip(&values)
        .map(|((s, name), values)| {
            format!(
                "    {{\"name\": {}, \"relation\": {}, \"design\": {}, \"values\": [\n{}\n    ]}},",
                json_text(name),
                json_text(&s.relation),
                py_row(&s.design),
                py_list(&values.iter().map(|&v| Some(v)).collect::<Vec<_>>())
            )
        })
        .collect();
    let mut code = format!(
        "# Accelerated life test of {times}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport bisect\nimport itertools\nimport math\n\nimport numpy as np\nfrom scipy import special\n\n{}# Each stress: how life goes with it (arrhenius, inverse, power or linear), its values in use (design)\n# and each record's.\nstresses = [\n{}\n]\ninteraction = {}\n\n",
        life_head(&rows, &settings.family, settings.given, settings.level, &settings.percents, &settings.survival_at),
        stresses_py.join("\n"),
        super::py_bool(interaction),
    );
    for part in [DISTRIBUTIONS, "\n\n", LIFE_FIT, "\n\n", ACCELERATED_LIFE] {
        code.push_str(part);
    }
    code.push_str(PRINT);
    let mut input = life_input(&rows, &settings.family, settings.given, settings.level, &settings.percents, &settings.survival_at);
    input["stresses"] = settings
        .stresses
        .iter()
        .zip(&values)
        .map(|(s, values)| json!({ "relation": s.relation, "values": values, "design": s.design }))
        .collect();
    input["interaction"] = json!(interaction);
    // One stress: the units themselves on the relation plot, at the time each failed or was last seen.
    let drawn = |running: bool| -> Vec<Value> {
        if values.len() != 1 {
            return Vec::new();
        }
        let ends = rows.start.iter().zip(&rows.end).zip(&values[0]);
        ends.filter(|((_, end), _)| end.is_none() == running)
            .filter_map(|((start, end), &stress)| Some(json!([stress, if running { (*start)? } else { (*end)? }])))
            .collect()
    };
    let mut meta = life_meta(worksheet, &settings.life, &rows);
    meta["family"] = json!(settings.family);
    meta["logs"] = json!(Family::from_id(&settings.family).is_some_and(Family::is_log));
    meta["stresses"] = settings.stresses.iter().zip(&names).map(|(s, name)| json!({ "name": name, "relation": s.relation })).collect();
    meta["interaction"] = json!(interaction);
    meta["percents"] = json!(settings.percents);
    meta["survivalAt"] = json!(settings.survival_at);
    meta["level"] = json!(percent_of(settings.level));
    meta["residuals"] = json!(settings.residuals);
    meta["decimals"] = json!(data_decimals(values_of(worksheet, settings.life.times).iter()));
    meta["drawn"] = json!({ "failed": drawn(false), "running": drawn(true) });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

/// What the script prints once `result` is worked out.
const PRINT: &str = r#"
for name, c in zip(["constant"] + [f"{s['relation']} {s['name']}" for s in stresses] + ["product"], result["coefficients"]):
    print(f"{name}: {c['estimate']:.6g} (SE {c['se']:.4g})")
if result["spread"] is not None:
    print(f"{result['spread']['name']}: {result['spread']['estimate']:.6g}")
for one in result["design"]:
    for percent, t in zip(percents, one["percentiles"]):
        print(f"In use at {one['stress']}: {percent}% failed by {t['estimate']:.6g} ({t['lower']:.6g} to {t['upper']:.6g})")
"#;

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn rows_of(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// The stresses' columns of a table.
fn stress_heads(meta: &Value) -> Vec<(Value, &'static str)> {
    rows_of(&meta["stresses"]).iter().map(|s| (m("lstName", &[("name", s["name"].clone())]), "sig6")).collect()
}

/// A table of times by which units fail, a row for each condition and percent.
fn percentile_table(caption: &str, meta: &Value, conditions: &[Value]) -> Option<Value> {
    let percents = rows_of(&meta["percents"]);
    let mut heads = stress_heads(meta);
    heads.extend([(p("lstPercentCol"), "number"), (p("lstLife"), "sig6"), (p("lstSe"), "sig4")]);
    heads.extend(ends_of(meta));
    let rows: Vec<Vec<Value>> = conditions
        .iter()
        .flat_map(|at| {
            percents.iter().zip(rows_of(&at["percentiles"])).map(|(percent, t)| {
                let mut row = rows_of(&at["stress"]);
                row.extend([percent.clone(), t["estimate"].clone(), t["se"].clone(), t["lower"].clone(), t["upper"].clone()]);
                row
            })
        })
        .collect();
    (!rows.is_empty()).then(|| table(p(caption), &heads, rows))
}

/// The scale of a stress on its axis.
fn stress_scale(relation: &Value) -> &'static str {
    match relation.as_str() {
        Some("arrhenius" | "inverse") => "inverse",
        Some("power") => "log",
        _ => "linear",
    }
}

fn relation_plots(meta: &Value, value: &Value) -> Vec<Value> {
    let stresses = rows_of(&meta["stresses"]);
    let level = num("number", &meta["level"]);
    let mut out = Vec::new();
    for plot in rows_of(&value["plots"]) {
        let k = plot["stress"].as_u64().unwrap_or(0) as usize;
        let Some(stress) = stresses.get(k) else { continue };
        let xs = floats(&plot["x"]);
        let mut lines: Vec<Value> = rows_of(&plot["lines"])
            .iter()
            .enumerate()
            .filter_map(|(i, line)| {
                let name = m("altPercentLine", &[("percent", num("number", &line["percent"]))]);
                let mut drawn = series(name, "line", i, xs.iter().copied().zip(floats(&line["estimate"])).collect())?;
                if drawn["xs"].as_array().map(Vec::len) == Some(xs.len()) {
                    drawn["lower"] = line["lower"].clone();
                    drawn["upper"] = line["upper"].clone();
                }
                Some(drawn)
            })
            .collect();
        if stresses.len() == 1 {
            let points = |key: &str| rows_of(&meta["drawn"][key]).iter().map(|pair| (shared::f(&pair[0]), shared::f(&pair[1]))).collect();
            let color = lines.len();
            lines.extend(series(p("altFailures"), "points", color, points("failed")));
            lines.extend(series(p("altRunning"), "open", color, points("running")));
        }
        if lines.is_empty() {
            continue;
        }
        let name = stress["name"].clone();
        let key = match (&plot["other"], stresses.get(1 - k.min(1))) {
            (other, Some(held)) if !other.is_null() && stresses.len() == 2 => m(
                "altRelationKeyOther",
                &[("name", name.clone()), ("other", held["name"].clone()), ("value", num("sig6", other)), ("level", level.clone())],
            ),
            _ => m("altRelationKey", &[("level", level.clone())]),
        };
        let mut uses: Vec<f64> = rows_of(&value["design"]).iter().map(|one| shared::f(&one["stress"][k])).collect();
        uses.sort_by(f64::total_cmp);
        uses.dedup();
        out.push(json!({
            "title": m("altRelationTitle", &[("name", name.clone())]),
            "xTitle": m("lstName", &[("name", name)]),
            "yTitle": m("lstName", &[("name", meta["times"].clone())]),
            "key": key,
            "x": stress_scale(&stress["relation"]),
            "y": if of_logs(meta) { "log" } else { "linear" },
            "series": lines,
            "guides": uses.iter().take(10).map(|at| json!({ "at": at, "name": p("altUseGuide") })).collect::<Vec<_>>(),
        }));
    }
    out
}

/// Every condition's failures on one probability plot, with the model's line and its own.
fn probability_plot(meta: &Value, value: &Value) -> Option<Value> {
    let base = base_of(meta);
    let logs = of_logs(meta);
    let tested = rows_of(&value["tested"]);
    let sigma = shared::f(&value["sigma"]);
    let shown: Vec<usize> = if tested.len() <= MOST_PLOTTED {
        (0..tested.len()).collect()
    } else {
        (0..MOST_PLOTTED).map(|i| i * (tested.len() - 1) / (MOST_PLOTTED - 1)).collect()
    };
    let mut lines = Vec::new();
    for (color, &c) in shown.iter().enumerate() {
        let at = &tested[c];
        let name = words::condition(meta, &at["stress"], "altAt");
        let shares: Vec<f64> = floats(&at["points"]["p"]).iter().map(|v| 100.0 * v).collect();
        let points = floats(&at["points"]["times"]).into_iter().zip(shares.iter().copied()).collect();
        let around: Vec<f64> = if shares.is_empty() { vec![10.0, 90.0] } else { shares.clone() };
        lines.extend(series(name, "points", color, points));
        lines.extend(series(
            m("testText", &[("text", json!(""))]),
            "line",
            color,
            fitted_line(base, shared::f(&at["location"]), sigma, logs, &around),
        ));
        let (location, own) = (shared::f(&at["ownLocation"]), shared::f(&at["ownSigma"]));
        lines.extend(series(m("testText", &[("text", json!(""))]), "dashed", color, fitted_line(base, location, own, logs, &around)));
    }
    if lines.is_empty() {
        return None;
    }
    let spread = p(if value["spread"]["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" });
    let key = if shown.len() < tested.len() {
        let count = |n: usize| num("count", &json!(n));
        m("altProbabilityKeySome", &[("shown", count(shown.len())), ("count", count(tested.len())), ("spread", spread)])
    } else {
        m("altProbabilityKey", &[("spread", spread)])
    };
    Some(json!({
        "title": m("altProbabilityTitle", &[("family", family_name(meta))]),
        "xTitle": m("lstName", &[("name", meta["times"].clone())]),
        "yTitle": p("lstPercent"),
        "key": key,
        "x": if logs { "log" } else { "linear" },
        "y": percent_scale(base),
        "series": lines,
    }))
}

/// Accelerated life testing's result, from the engine's output and the builder's meta.
pub fn read_accelerated_life(
    id: &str,
    meta: &statlab_data::json::Js,
    value: Option<&statlab_data::json::Js>,
) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let (tested, design) = (value["tested"].as_array()?, value["design"].as_array()?);
    let stresses = rows_of(&meta["stresses"]);
    if coefficients.len() < 2 || tested.len() < 2 || stresses.is_empty() {
        return None;
    }
    let level = num("number", &meta["level"]);
    let at = |stress: &Value| words::condition(&meta, stress, "altAt");
    let mut tables = vec![units_table(
        p("altUnitsCaption"),
        stress_heads(&meta),
        tested.iter().map(|t| (rows_of(&t["stress"]), &t["counts"], t["longest"].clone())).collect(),
    )];
    // The relation: the constant, a slope for each stress, their product, and the shape or scale.
    let x_name = |s: &Value| {
        let key = match s["relation"].as_str() {
            Some("arrhenius") => "altXArrhenius",
            Some("inverse") => "altXInverse",
            Some("power") => "altXPower",
            _ => "altXLinear",
        };
        m(key, &[("name", s["name"].clone())])
    };
    let mut names = vec![p("lstConstant")];
    names.extend(stresses.iter().map(x_name));
    if coefficients.len() > names.len() {
        names.push(m("altXProduct", &[("a", x_name(&stresses[0])), ("b", x_name(stresses.last()?))]));
    }
    let mut heads = vec![(p("lstTerm"), "text"), (p("lstCoef"), "sig6"), (p("lstSe"), "sig4")];
    heads.extend(ends_of(&meta));
    heads.extend([(p("lstZ"), "fixed2"), (p("lstP"), "p")]);
    let mut rows: Vec<Vec<Value>> = names
        .into_iter()
        .zip(coefficients)
        .map(|(name, c)| {
            vec![name, c["estimate"].clone(), c["se"].clone(), c["lower"].clone(), c["upper"].clone(), c["z"].clone(), c["p"].clone()]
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
    tables.push(table(p("altCoefCaption"), &heads, rows));
    let [stress_name, relation_name, shape_name] = words::check_names(&value);
    tables.extend(checks_table(vec![
        (stress_name, &value["stressTest"]),
        (relation_name, &value["relation"]),
        (shape_name, &value["shapes"]),
    ]));
    // What use can expect.
    tables.extend(percentile_table("altUseCaption", &meta, design));
    let times = rows_of(&meta["survivalAt"]);
    if !times.is_empty() && !design.is_empty() {
        let mut heads = stress_heads(&meta);
        heads.extend([(p("lstLife"), "sig6"), (p("lstSurvival"), "fixed4")]);
        heads.extend(ends_of(&meta).map(|(head, _)| (head, "fixed4")));
        let rows = design
            .iter()
            .flat_map(|one| {
                times.iter().zip(rows_of(&one["survival"])).map(|(t, chances)| {
                    let mut row = rows_of(&one["stress"]);
                    let s = &chances["survival"];
                    row.extend([t.clone(), s["estimate"].clone(), s["lower"].clone(), s["upper"].clone()]);
                    row
                })
            })
            .collect();
        tables.push(table(p("altLastingCaption"), &heads, rows));
    }
    let factors = rows_of(&value["factors"]);
    if !factors.is_empty() {
        let mut heads: Vec<(Value, &str)> = Vec::new();
        for key in ["altUseOf", "altTestOf"] {
            heads.extend(stresses.iter().map(|s| (m(key, &[("name", s["name"].clone())]), "sig6")));
        }
        heads.push((p("altFactor"), "sig6"));
        heads.extend(ends_of(&meta));
        let place = |x: &Value| x.as_u64().unwrap_or(0) as usize;
        let rows = factors
            .iter()
            .filter_map(|x| {
                let mut row = rows_of(&design.get(place(&x["design"]))?["stress"]);
                row.extend(rows_of(&tested.get(place(&x["tested"]))?["stress"]));
                row.extend([x["estimate"].clone(), x["lower"].clone(), x["upper"].clone()]);
                Some(row)
            })
            .collect();
        tables.push(table(p("altFactorsCaption"), &heads, rows));
    }
    tables.extend(percentile_table("altTestedCaption", &meta, tested));
    // Each condition by itself, beside what the model gives it.
    if tested.iter().any(|t| t["own"].as_array().is_some_and(|own| !own.is_empty())) {
        let parameters: Vec<Value> = rows_of(&tested[0]["parameters"]);
        let mut heads = stress_heads(&meta);
        for parameter in &parameters {
            let name = [("parameter", parameter_name(&parameter["name"]))];
            heads.push((m("altAloneOf", &name), "sig6"));
            heads.extend(ends_of(&meta));
            heads.push((m("altCommonOf", &name), "sig6"));
        }
        let rows = tested
            .iter()
            .map(|t| {
                let mut row = rows_of(&t["stress"]);
                for (k, common) in rows_of(&t["parameters"]).iter().enumerate() {
                    let own = &t["own"][k];
                    row.extend([own["estimate"].clone(), own["lower"].clone(), own["upper"].clone(), common["estimate"].clone()]);
                }
                row
            })
            .collect();
        tables.push(table(p("altAloneCaption"), &heads, rows));
    }
    tables.push(table(
        p("lstFitCaption"),
        &[(p("lstDistribution"), "text"), (p("lstLogLikelihood"), "sig6"), (p("lstAic"), "fixed2")],
        vec![vec![family_name(&meta), value["logLikelihood"].clone(), value["aic"].clone()]],
    ));

    // The readings.
    let mut readings = Vec::new();
    let percents = floats(&meta["percents"]);
    for one in design.iter().take(3) {
        for k in shared::told(&percents) {
            let t = &one["percentiles"][k];
            if t["estimate"].is_null() {
                continue;
            }
            readings.push(m(
                "altUseReading",
                &[
                    ("use", at(&one["stress"])),
                    ("percent", num("number", &json!(percents[k]))),
                    ("life", num("sig6", &t["estimate"])),
                    ("level", level.clone()),
                    ("lower", num("sig6", &t["lower"])),
                    ("upper", num("sig6", &t["upper"])),
                ],
            ));
        }
        if words::beyond(&value, one) {
            readings.push(m("altBeyond", &[("use", at(&one["stress"]))]));
        }
    }
    if let (Some(x), Some(one)) = (factors.iter().rfind(|x| x["design"] == json!(0)), design.first()) {
        let hardest = &tested[(x["tested"].as_u64().unwrap_or(0) as usize).min(tested.len() - 1)];
        readings.push(m(
            "altFactorReading",
            &[
                ("use", at(&one["stress"])),
                ("factor", num("sig6", &x["estimate"])),
                ("tested", at(&hardest["stress"])),
                ("level", level.clone()),
                ("lower", num("sig6", &x["lower"])),
                ("upper", num("sig6", &x["upper"])),
            ],
        ));
    }
    if of_logs(&meta) && meta["interaction"].as_bool() != Some(true) {
        for (s, c) in stresses.iter().zip(coefficients.iter().skip(1)) {
            let mut values = vec![("level", level.clone()), ("lower", num("sig6", &c["lower"])), ("upper", num("sig6", &c["upper"]))];
            match s["relation"].as_str() {
                Some("arrhenius") => {
                    values.push(("energy", num("sig6", &c["estimate"])));
                    readings.push(m("altEnergyReading", &values));
                }
                Some("power") => {
                    values.extend([("name", s["name"].clone()), ("power", num("sig6", &c["estimate"]))]);
                    readings.push(m("altPowerReading", &values));
                }
                _ => {}
            }
        }
    }
    let spread_word = p(if spread["name"] == "shape" { "detailsLstShapeWord" } else { "detailsLstScaleWord" });
    for (test, below, above) in [
        ("stressTest", "altStressShown", "altStressNone"),
        ("shapes", "altShapesShown", "altShapesNone"),
        ("relation", "altRelationShown", "altRelationNone"),
    ] {
        let Some(chance) = value[test]["p"].as_f64() else { continue };
        let mut values = vec![("p", crate::views::plain::p_shown(chance))];
        if test == "shapes" {
            values.push(("spread", spread_word.clone()));
        }
        readings.push(m(if chance < shared::ALPHA { below } else { above }, &values));
    }
    if words::wrong_way(&meta, &value) {
        readings.push(m("altWrongWay", &[("name", list(vec![stresses[0]["name"].clone()]))]));
    }
    // The plots.
    let mut plots = relation_plots(&meta, &value);
    plots.extend(probability_plot(&meta, &value));
    if meta["residuals"].as_bool() != Some(false) {
        plots.extend(residual_plots(&meta, &value));
    }
    let (plain, details) = words::accelerated_story(&meta, &value);
    let mut entries = vec![("lstCensoredTerm", "glossaryLstCensored"), ("lstPercentileTerm", "glossaryLstPercentile")];
    if meta["family"] == "weibull" {
        entries.push(("lstShapeTerm", "glossaryLstShape"));
    }
    if !factors.is_empty() {
        entries.push(("altFactorTerm", "glossaryAltFactor"));
    }
    if of_logs(&meta) && stresses.iter().any(|s| s["relation"] == "arrhenius") {
        entries.push(("altEnergyTerm", "glossaryAltEnergy"));
    }
    entries.push(("lstLikelihoodTerm", "glossaryLstLikelihood"));
    let decimals = js::number(&js::to_precision(meta["decimals"].as_f64().unwrap_or(0.0), 6));
    finish(json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": decimals,
        "tables": tables,
        "stressPlots": plots,
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
