//! Stat › Quality Tools › Capability analysis › Automated (P11): the Show-code Python that fits
//! every method, chooses the first whose p-value passes and gives its capability, as the Rust engine
//! does (statlab-engine's `capability_automated.rs`), the same data for the engine, and the reader
//! that turns the engine's output into a "test" result: the methods considered with the decision on
//! each, the chart in time order, and the chosen method's own tables and histogram.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::capability_more::{
    box_cox_tables, fitted_tables, histogram, index_rows, item, items_table, limit_lines, limits_rows, list, nonnormal_tables,
    nonparametric_tables, observed_table, one_sample_functions,
};
use super::capability_python::{CAPABILITY, SIGMA_WITHIN};
use super::chunky::INCREMENT_OF;
use super::control_data::{SubgroupSpec, column_subgroups, row_subgroups};
use super::control_python::{C4, RANGE_CONSTANTS, SPECIAL_CAUSES, STAGE_BOUNDS, WITHIN_SIGMA};
use super::descriptive::{data_decimals, variable_name};
use super::distribution_id::{fit_plot, name_of, note_of, p_cell};
use super::fits_python::{AUTOMATED, BASE, FITS, JOHNSON, METHODS, PLOT};
use super::python_parts::{BINS_CODE, anderson_darling_code};
use super::{Built, PythonScript, finite, values_of};
use crate::views::plain::{capability_automated as words, num};

/// The most values the engine fits every distribution to.
const MOST_VALUES: usize = 20_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AutomatedSettings {
    /// "column" (one column with a subgroup size or ID column) or "rows".
    pub layout: String,
    pub columns: Vec<usize>,
    pub subgroup: SubgroupSpec,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub alpha: f64,
    /// A fraction, 0.95 for 95%.
    pub confidence: f64,
}

pub fn automated_script(worksheet: &Worksheet, settings: &AutomatedSettings, regional: Regional) -> Result<Built, String> {
    let first = *settings.columns.first().ok_or("Choose a column.")?;
    let rows = settings.layout == "rows";
    let (name, data) = if rows {
        let names = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect::<Vec<_>>().join(", ");
        (names, row_subgroups(worksheet, &settings.columns))
    } else {
        (variable_name(worksheet, first), column_subgroups(worksheet, first, settings.subgroup, regional))
    };
    let groups: Vec<Vec<Option<f64>>> = data.subgroups.iter().map(|group| group.iter().map(finite).collect()).collect();
    let total: usize = groups.iter().map(Vec::len).sum();
    if total > MOST_VALUES {
        return Err(format!("The analysis takes at most {MOST_VALUES} values; this one has {total}."));
    }
    let labels: Vec<String> =
        (0..groups.len()).map(|i| data.labels.as_ref().and_then(|l| l.get(i).cloned()).unwrap_or_else(|| (i + 1).to_string())).collect();
    let limit = |v: Option<f64>| v.map_or_else(|| "None".to_owned(), js::number_to_string);
    let mut code = format!(
        "# Automated capability analysis, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom decimal import Decimal\nfrom statistics import NormalDist\n\nimport numpy as np\nfrom scipy import optimize, special\n\nnan = math.nan\nnormal = NormalDist()\n\n# {}, in subgroups in time order, None where a value is missing.\nsubgroups = [\n    {}\n]\nlsl, usl = {}, {}  # the specification limits, None where there is none\nalpha = {}  # a method is used only if its p-value is above this\nconfidence = {}\nlambda_choice, given_lambda = \"rounded\", None  # Box-Cox's lambda, to 0.5\n\n",
        name.replace('\n', " "),
        groups.chunks(8).map(|some| some.iter().map(|g| list(g)).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join(",\n    "),
        limit(settings.lsl),
        limit(settings.usl),
        js::number_to_string(settings.alpha),
        js::number_to_string(settings.confidence),
    );
    for part in [
        INCREMENT_OF,
        "\n\n\n",
        BASE,
        JOHNSON,
        FITS,
        PLOT,
        METHODS,
        BINS_CODE,
        "\n\n",
        &anderson_darling_code(),
        "\n\n",
        RANGE_CONSTANTS,
        "\n\n\n",
        C4,
    ] {
        code.push_str(part);
    }
    for part in
        [WITHIN_SIGMA, SIGMA_WITHIN, CAPABILITY.split("\n\n\ndef cpm_of").next().unwrap_or(CAPABILITY), STAGE_BOUNDS, SPECIAL_CAUSES]
    {
        code.push_str("\n\n\n");
        code.push_str(part);
    }
    code.push('\n');
    code.push_str(one_sample_functions());
    code.push_str(AUTOMATED);
    let input = json!({
        "subgroups": groups, "lsl": settings.lsl, "usl": settings.usl, "alpha": settings.alpha, "confidence": settings.confidence,
    });
    let used: &[usize] = if rows { &settings.columns } else { &settings.columns[..1] };
    let decimals = used.iter().map(|&c| data_decimals(values_of(worksheet, c).iter())).max().unwrap_or(0);
    let meta = json!({ "name": name, "labels": labels, "decimals": decimals, "confidence": settings.confidence });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

fn f(value: &Value, key: &str) -> Option<f64> {
    value[key].as_f64()
}

/// What was decided about a method, and why.
fn decision(method: &Value, chosen: &str, rounded: bool) -> Value {
    if let Some(left) = method["left"].as_str() {
        return p(&match left {
            "limit" => "caLeftLimit".to_owned(),
            left => format!("diLeft_{}", left.replace('-', "_")),
        });
    }
    let id = method["id"].as_str().unwrap_or("normal");
    if id == chosen {
        return p(match id {
            "nonparametric" => "caUsedLast",
            "normal" if rounded => "caUsedRounded",
            _ => "caUsed",
        });
    }
    if id == "nonparametric" {
        p("caNotNeeded")
    } else if method["passes"] == json!(true) {
        p("caLater")
    } else {
        p("caPassed")
    }
}

/// Points by their labels, up to 20 of them.
fn places(at: &Value, labels: &[&str]) -> Value {
    let at: Vec<&str> = at.as_array().into_iter().flatten().filter_map(|i| labels.get(i.as_u64()? as usize).copied()).collect();
    if at.is_empty() {
        return p("caNone");
    }
    let shown = at[..at.len().min(20)].join(", ");
    let key = if at.len() > 20 { "caPlacesMore" } else { "caPlaces" };
    m(key, &[("places", json!(shown)), ("count", num("count", at.len() as f64))])
}

pub fn read_automated(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let mut value = statlab_data::json::to_serde(value?);
    let (lsl, usl, alpha) = (f(&value, "lsl"), f(&value, "usl"), f(&value, "alpha")?);
    for (key, limit) in [("lsl", lsl), ("usl", usl)] {
        value["result"][key] = json!(limit);
    }
    let value = value;
    let (chosen, kind) = (value["chosen"].as_str()?, value["kind"].as_str()?);
    let result = &value["result"];
    let methods = value["methods"].as_array()?;
    let name = &meta["name"];
    let labels: Vec<&str> = meta["labels"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let mut rows = vec![vec![p("cmN"), value["n"].clone()], vec![p("diMissing"), value["missing"].clone()]];
    item(&mut rows, "cmMean", f(&value, "mean"));
    item(&mut rows, "cmSd", f(&value, "sd"));
    limits_rows(&mut rows, &value);
    let mut tables = vec![items_table("cmSummary", rows)];
    let outside = |method: &Value| {
        let (below, above) = (f(method, "below"), f(method, "above"));
        if below.is_none() && above.is_none() { Value::Null } else { json!((below.unwrap_or(0.0) + above.unwrap_or(0.0)) * 1e6) }
    };
    tables.push(table(
        m("caMethodTable", &[("alpha", num("number", alpha))]),
        &[
            (p("caMethod"), "text"),
            (p("diAd"), "fixed3"),
            (p("diP"), "text"),
            (p("cmPpk"), "sig4"),
            (p("caPpm"), "sig4"),
            (p("caDecision"), "text"),
        ],
        methods
            .iter()
            .map(|method| {
                vec![
                    name_of(method["id"].as_str().unwrap_or("normal")),
                    method["ad"].clone(),
                    p_cell(&method["p"]),
                    method["ppk"].clone(),
                    outside(method),
                    decision(method, chosen, value["rounded"]["passes"] == json!(true)),
                ]
            })
            .collect(),
    ));
    let mut charts = Vec::new();
    let steady = &value["stability"];
    if steady.is_object() {
        let chart = steady["chart"].as_str()?.replace('-', "_");
        tables.push(table(
            p("caStabilityTable"),
            &[(p("cmItem"), "text"), (p("cmValue"), "text")],
            vec![
                vec![p("caChart"), p(&format!("{}{chart}", if steady["scores"] == json!(true) { "caChartScores_" } else { "caChart_" }))],
                vec![p("caBeyond"), places(&steady["beyond"], &labels)],
                vec![p("caRuns"), places(&steady["runs"], &labels)],
                vec![p(&format!("caSpread_{chart}")), places(&steady["spreadBeyond"], &labels)],
            ],
        ));
        let center = steady["center"].as_array()?.iter().find_map(Value::as_f64);
        if let Some(center) = center {
            charts.push(json!({
                "title": m(if steady["scores"] == json!(true) { "caChartTitleScores" } else { "caChartTitle" }, &[("name", name.clone())]),
                "xTitle": p(if chart == "i_mr" { "caObservation" } else { "cmSubgroup" }),
                "yTitle": p(if steady["scores"] == json!(true) { "caScore" } else if chart == "i_mr" { "caIndividual" } else { "cmSubgroupMean" }),
                "labels": labels,
                "points": steady["values"],
                "center": center,
                "lower": steady["lower"],
                "upper": steady["upper"],
                "key": p("caChartKey"),
                "lines": [p("cmUclLine"), p("cmMeanLine"), p("cmLclLine")],
            }));
        }
    }
    match kind {
        "normal" => {
            let mut rows = vec![vec![p("cmN"), result["n"].clone()]];
            item(&mut rows, "cmSubgroups", f(result, "subgroups").filter(|_| result["individuals"] != json!(true)));
            item(&mut rows, "cmSdWithin", f(result, "sigmaWithin"));
            item(&mut rows, "cmSdOverall", f(result, "sigmaOverall"));
            tables.push(items_table("cmSpreads", rows));
            let mut rows = index_rows(
                &[&result["within"], &result["overall"]],
                ["cmSpreadRow", "cmLowerRow", "cmUpperRow", "cmKRow", "cmPpmExpectedRow"],
            );
            rows.push(vec![p("cmZBench"), result["within"]["bench"].clone(), result["overall"]["bench"].clone()]);
            tables.push(table(p("cmIndices"), &[(p("cmIndex"), "text"), (p("caWithinHead"), "sig6"), (p("cmOverallHead"), "sig6")], rows));
            let mut rows = Vec::new();
            for (key, label) in [("cp", "caCp"), ("cpk", "caCpk"), ("pp", "cmPp"), ("ppk", "cmPpk")] {
                if let Some(ends) = result["intervals"][key].as_array() {
                    rows.push(vec![p(label), ends[0].clone(), ends[1].clone()]);
                }
            }
            if !rows.is_empty() {
                tables.push(table(
                    m("caIntervalTable", &[("level", num("percent", f(&value, "confidence")?))]),
                    &[(p("cmIndex"), "text"), (p("diLower"), "sig6"), (p("diUpper"), "sig6")],
                    rows,
                ));
            }
            tables.push(observed_table(result, f(result, "n")?));
        }
        "box-cox" => {
            box_cox_tables(result, &mut tables);
            tables.push(observed_table(result, f(result, "n")?));
        }
        "nonparametric" => nonparametric_tables(result, &mut tables, &meta),
        "johnson" => {
            tables.push(table(
                p("joFunctionTable"),
                &[(p("cmItem"), "text"), (p("cmValue"), "text")],
                vec![
                    vec![p("joCurve"), p(&format!("joCurve_{}", result["curveId"].as_str()?))],
                    vec![p("diFunction"), words::johnson_of(result)],
                ],
            ));
            let mut rows = Vec::new();
            for (key, from) in [("cmTMean", "mean"), ("cmTSd", "sd"), ("cmTLsl", "tl"), ("cmTUsl", "tu")] {
                item(&mut rows, key, f(result, from));
            }
            tables.push(items_table("cmTransformedTable", rows));
            let sides = json!({
                "spread": result["pp"], "lower": result["ppl"], "upper": result["ppu"], "k": result["ppk"], "below": result["below"],
                "above": result["above"],
            });
            tables.push(table(
                p("cmIndices"),
                &[(p("cmIndex"), "text"), (p("cmValue"), "sig6")],
                index_rows(&[&sides], ["cmPp", "cmPpl", "cmPpu", "cmPpk", "cmPpmExpectedRow"]),
            ));
            tables.push(observed_table(result, f(result, "n")?));
        }
        _ if matches!(chosen, "lognormal" | "weibull" | "gamma" | "exponential" | "smallest-extreme" | "largest-extreme") => {
            nonnormal_tables(result, &mut tables);
        }
        _ => {
            let mut rows = Vec::new();
            for (key, from) in [("cmLocation", "location"), ("cmShape", "shape"), ("cmScale", "scale"), ("diThreshold", "threshold")] {
                item(&mut rows, key, f(&result["parameters"], from));
            }
            tables.push(items_table("cmFitTable", rows));
            fitted_tables(result, &mut tables);
        }
    }
    let plots: Vec<Value> = value["plots"]
        .as_array()?
        .iter()
        .filter_map(|plot| {
            let id = plot["id"].as_str()?;
            let fit = methods.iter().find(|method| method["id"].as_str() == Some(id))?;
            Some(fit_plot(id, &plot["plot"], note_of(fit), name))
        })
        .collect();
    let (plain, details) = words::story(&meta, &value);
    let key = m("diPlotKey", &[("level", num("percent", f(&value, "confidence")?))]);
    let curve = (kind != "nonparametric").then_some(&result["curve"]);
    let title = if kind == "nonparametric" { "cmHistogram" } else { "cmHistogramFit" };
    let mut out = json!({
        "kind": "test",
        "command": "stat.quality.capability.automated",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": words::readings(&value),
        "glossary": glossary(&[("diP", "glossaryDiP"), ("cmPpk", "glossaryCaPpk"), ("cmPercentileTerm", "glossaryCmPercentile"), ("cmZBench", "glossaryCmZBench")]),
    });
    if !plots.is_empty() {
        out["fits"] = json!([{
            "title": m("caPlotTitle", &[("name", name.clone())]), "yTitle": p("diPercent"), "key": key, "shares": value["shares"], "plots": plots,
        }]);
    }
    let histograms: Vec<Value> = histogram(
        &result["bins"],
        m(title, &[("name", name.clone())]),
        m("cmValueOf", &[("name", name.clone())]),
        limit_lines(lsl, usl),
        curve,
    )
    .into_iter()
    .collect();
    if !histograms.is_empty() {
        out["histograms"] = json!(histograms);
    }
    if !charts.is_empty() {
        out["charts"] = json!(charts);
    }
    let out = statlab_data::json::from_serde(&out);
    statlab_data::results::test::is_test_result(Some(&out)).then_some(out)
}
