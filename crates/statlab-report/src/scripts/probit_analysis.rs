//! Probit analysis (P11): its Python, its input for the engine and its reader. Units tried at
//! several stresses, each giving way or holding, and the distribution of the stress that a unit
//! withstands. Reference: D. J. Finney, Probit Analysis, 3rd ed. (Cambridge University Press, 1971).

use serde_json::{Value, json};
use statlab_core::life::Family;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{default_event, glossary, label, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::glm;
use super::graphs::group_index;
use super::life_python::{DISTRIBUTIONS, PROBIT};
use super::life_stress::{base_of, ends_of, family_name, floats, percent_of, percent_scale, py_row, series};
use super::trend_analysis::py_list;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};
use crate::views::plain::{life_stress as shared, probit_analysis as words};

/// The distributions this command takes, as the settings name them.
pub const PROBIT_FAMILIES: &[&str] = &["normal", "lognormal", "logistic", "loglogistic", "weibull", "smallest-extreme", "largest-extreme"];

/// The most groups drawn and told one by one.
const MOST_DRAWN: usize = 10;

/// Probit analysis's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct ProbitSettings {
    /// The units that gave way at each stress, or one unit's outcome a row.
    pub response: usize,
    pub trials: Option<usize>,
    /// The outcome that means giving way, with one unit a row; none for the default.
    pub event: Option<String>,
    pub stress: usize,
    pub group: Option<usize>,
    pub family: String,
    /// The share of units that give way whatever the stress.
    pub natural: f64,
    pub estimate_natural: bool,
    pub percents: Vec<f64>,
    pub stresses: Vec<f64>,
    pub level: f64,
}

/// The outcome that means giving way when none is named: the larger number, or the last text in
/// order.
pub fn gave_way_by_default(worksheet: &Worksheet, column: usize) -> Option<String> {
    let labels: Vec<Option<String>> = values_of(worksheet, column).iter().map(label).collect();
    default_event(labels.iter())
}

/// The run of a probit analysis: its Python, its meta and the engine's input.
pub fn probit_script(worksheet: &Worksheet, settings: &ProbitSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    if !PROBIT_FAMILIES.contains(&settings.family.as_str()) {
        return Err("Choose the distribution of the strengths.".to_owned());
    }
    let response = values_of(worksheet, settings.response);
    let trials = settings.trials.map(|c| values_of(worksheet, c));
    let stress = values_of(worksheet, settings.stress);
    let group = match settings.group {
        Some(column) => Some(group_index(worksheet, Some(column), regional, natural).ok_or("The group column is not in the worksheet.")?),
        None => None,
    };
    let labels: Vec<Option<String>> = if trials.is_none() { response.iter().map(label).collect() } else { Vec::new() };
    let mut used = Vec::new();
    for (i, value) in response.iter().enumerate() {
        let answered = match trials {
            Some(trials) => finite(value).is_some() && trials.get(i).and_then(finite).is_some(),
            None => labels[i].is_some(),
        };
        let grouped = group.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some());
        if answered && grouped && stress.get(i).and_then(finite).is_some() {
            used.push(i);
        }
    }
    if used.is_empty() {
        return Err("There are no rows to fit.".to_owned());
    }
    let mut event = None;
    let (events, tried): (Vec<f64>, Vec<f64>) = match trials {
        Some(trials) => used.iter().filter_map(|&i| Some((finite(&response[i])?, finite(&trials[i])?))).unzip(),
        None => {
            let mut seen: Vec<&String> = used.iter().filter_map(|&i| labels[i].as_ref()).collect();
            seen.sort();
            seen.dedup();
            if seen.len() > 2 {
                return Err(format!(
                    "The response has {} different values; with one unit a row it needs two, gave way and held (or give the units tried, with the response as how many gave way).",
                    seen.len()
                ));
            }
            let asked = settings.event.as_deref().map(js::trim).filter(|text| !text.is_empty()).map(str::to_owned);
            let gave = asked.or_else(|| default_event(used.iter().map(|&i| &labels[i]))).ok_or("There are no rows to fit.")?;
            if !seen.iter().any(|value| **value == gave) {
                return Err(format!("The outcome {gave} is not a value of the response."));
            }
            let events = used.iter().map(|&i| f64::from(labels[i].as_ref() == Some(&gave))).collect();
            event = Some(gave);
            (events, vec![1.0; used.len()])
        }
    };
    let at: Vec<f64> = used.iter().filter_map(|&i| finite(&stress[i])).collect();
    // The groups with a row, in their natural order.
    let (codes, names) = match &group {
        Some(group) => {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            let codes: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).filter_map(|g| present.iter().position(|&q| q == g)).collect();
            (codes, present.iter().map(|&g| group.labels[g].clone()).collect::<Vec<String>>())
        }
        None => (Vec::new(), Vec::new()),
    };
    let given = (!settings.estimate_natural).then_some(settings.natural);
    let list = |values: &[f64]| py_list(&values.iter().map(|&v| Some(v)).collect::<Vec<_>>());
    let stress_name = variable_name(worksheet, settings.stress);
    let mut code = format!(
        "# Probit analysis, {} against {stress_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport itertools\nimport math\nimport sys\n\nimport numpy as np\nfrom scipy import special\n\nfamily = {}\n# Each row's stress, the units that gave way and the units tried.\nstress = [\n{}\n]\nevents = [\n{}\n]\ntrials = [\n{}\n]\ngroups = {}  # each row's group, from 0 (None: one group)\nnames = {}\nnatural = {}  # the share that gives way whatever the stress (None: estimated)\nlevel = {}  # of the confidence intervals\npercents = {}  # the percents to give the stresses of\nstresses = {}  # the stresses to give the chances of holding at\n\n",
        variable_name(worksheet, settings.response),
        json_text(&settings.family),
        list(&at),
        list(&events),
        list(&tried),
        if codes.is_empty() {
            "None".to_owned()
        } else {
            format!("[{}]", codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
        },
        json_texts(&names),
        given.map_or_else(|| "None".to_owned(), js::number_to_string),
        js::number_to_string(settings.level),
        py_row(&settings.percents),
        py_row(&settings.stresses),
    );
    for part in [DISTRIBUTIONS, "\n\n", &glm::loader(), "\n\n", PROBIT, PRINT] {
        code.push_str(part);
    }
    let mut input = json!({
        "family": settings.family,
        "stress": at,
        "events": events,
        "trials": tried,
        "natural": given,
        "level": settings.level,
        "percents": settings.percents,
        "stresses": settings.stresses,
    });
    if !codes.is_empty() {
        input["groups"] = json!(codes);
        input["count"] = json!(names.len());
    }
    let mut different: Vec<f64> = at.iter().zip(&tried).filter(|(_, n)| **n > 0.0).map(|(s, _)| s + 0.0).collect();
    different.sort_by(f64::total_cmp);
    different.dedup();
    let meta = json!({
        "response": variable_name(worksheet, settings.response),
        "trials": settings.trials.map(|c| variable_name(worksheet, c)),
        "event": event,
        "stress": stress_name,
        "group": settings.group.map(|c| variable_name(worksheet, c)),
        "groups": names,
        "family": settings.family,
        "logs": Family::from_id(&settings.family).is_some_and(Family::is_log),
        "estimateNatural": settings.estimate_natural,
        "settings": different.len(),
        "span": [different.first(), different.last()],
        "percents": settings.percents,
        "stresses": settings.stresses,
        "level": percent_of(settings.level),
        "decimals": data_decimals(values_of(worksheet, settings.stress).iter()),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

/// What the script prints once `result` is worked out.
const PRINT: &str = r#"
for g, group in enumerate(result["groups"]):
    for percent, s in zip(percents, group["percentiles"]):
        ends = "no end" if s["lower"] is None or s["upper"] is None else f"{s['lower']:.6g} to {s['upper']:.6g}"
        print(f"{names[g] + ': ' if names else ''}{percent}% give way at {s['estimate']:.6g} ({ends})")
print(f"Pearson chi-square = {result['pearson']['chi']}, p = {result['pearson']['p']}")
"#;

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

fn rows_of(value: &Value) -> Vec<Value> {
    value.as_array().cloned().unwrap_or_default()
}

/// The response curve on even percents, and the same on the distribution's own scale.
fn plots(meta: &Value, value: &Value) -> Vec<Value> {
    let names = rows_of(&meta["groups"]);
    let groups = rows_of(&value["groups"]);
    let logs = meta["logs"].as_bool() == Some(true);
    let natural = shared::f(&value["natural"]["estimate"]);
    // What the stress adds to the natural response, in percent.
    let own = |share: f64| 100.0 * (share - natural) / (1.0 - natural);
    let stress = m("lstName", &[("name", meta["stress"].clone())]);
    let level = num("number", &meta["level"]);
    let mut out = Vec::new();
    for curve in [true, false] {
        let mut lines = Vec::new();
        for (g, group) in groups.iter().enumerate().take(MOST_DRAWN) {
            let xs = floats(&group["curve"]["x"]);
            let ys = floats(&group["curve"]["chance"]);
            let of = |v: f64| if curve { 100.0 * v } else { own(v) };
            let places: Vec<(f64, f64)> =
                xs.iter().copied().zip(ys.iter().map(|&v| of(v))).filter(|(_, y)| curve || (*y > 1e-3 && *y < 99.999)).collect();
            let quiet = || m("testText", &[("text", json!(""))]);
            if let Some(mut line) = series(if names.is_empty() { p("prbModel") } else { quiet() }, "line", g, places) {
                if curve && groups.len() == 1 && line["xs"].as_array().map(Vec::len) == Some(xs.len()) {
                    for key in ["lower", "upper"] {
                        let limits: Vec<Value> = floats(&group["curve"][key])
                            .iter()
                            .map(|v| if v.is_finite() { json!(100.0 * v) } else { Value::Null })
                            .collect();
                        line[key] = json!(limits);
                    }
                }
                lines.push(line);
            }
            let points: Vec<(f64, f64)> = rows_of(&value["rows"])
                .iter()
                .filter(|row| row["group"].as_u64() == Some(g as u64))
                .map(|row| (shared::f(&row["stress"]), of(shared::f(&row["events"]) / shared::f(&row["trials"]))))
                .filter(|(_, y)| curve || (*y > 0.0 && *y < 100.0))
                .collect();
            let name = match names.get(g) {
                Some(name) => m("prbGroup", &[("name", name.clone())]),
                None => p("prbTriedPoints"),
            };
            lines.extend(series(name, "points", g, points));
        }
        if lines.is_empty() {
            continue;
        }
        let (title, key) = if curve {
            let bare = groups.len() > 1;
            (p("prbCurveTitle"), if bare { p("prbCurveKeyBare") } else { m("prbCurveKey", &[("level", level.clone())]) })
        } else {
            (m("prbLineTitle", &[("family", family_name(meta))]), p(if natural > 0.0 { "prbLineKeyNatural" } else { "prbLineKey" }))
        };
        out.push(json!({
            "title": title,
            "xTitle": stress,
            "yTitle": p("prbCurveY"),
            "key": key,
            "x": if logs { "log" } else { "linear" },
            "y": if curve { "share" } else { percent_scale(base_of(meta)) },
            "series": lines,
        }));
    }
    out
}

/// Probit analysis's result, from the engine's output and the builder's meta.
pub fn read_probit(id: &str, meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let coefficients = value["coefficients"].as_array()?;
    let groups = value["groups"].as_array()?;
    let names = rows_of(&meta["groups"]);
    if groups.is_empty() || coefficients.len() != groups.len() + 1 || !(names.is_empty() || names.len() == groups.len()) {
        return None;
    }
    let logs = meta["logs"].as_bool() == Some(true);
    let level = num("number", &meta["level"]);
    let stress = meta["stress"].clone();
    let stress_head = || m("prbStressCol", &[("name", stress.clone())]);
    let group_name = |g: &Value| names.get(g.as_u64().unwrap_or(0) as usize).cloned().unwrap_or_default();
    // A table's rows by group, with the group's name first when there are groups.
    let by_group = |heads: Vec<(Value, &'static str)>, rows: &dyn Fn(usize, &Value) -> Vec<Vec<Value>>| {
        let mut all = Vec::new();
        if !names.is_empty() {
            all.push((m("prbGroup", &[("name", meta["group"].clone())]), "text"));
        }
        all.extend(heads);
        let mut lines = Vec::new();
        for (g, group) in groups.iter().enumerate() {
            for row in rows(g, group) {
                let mut line = if names.is_empty() { Vec::new() } else { vec![names[g].clone()] };
                line.extend(row);
                lines.push(line);
            }
        }
        (all, lines)
    };
    let mut tables = Vec::new();
    let tried = rows_of(&value["rows"]);
    if !tried.is_empty() {
        let heads = vec![
            (stress_head(), "sig6"),
            (p("prbTried"), "count"),
            (p("prbGave"), "count"),
            (p("prbExpected"), "sig4"),
            (p("prbChance"), "fixed4"),
            (p("prbResidual"), "fixed2"),
        ];
        let (heads, rows) = by_group(heads, &|g, _| {
            tried
                .iter()
                .filter(|row| row["group"].as_u64() == Some(g as u64))
                .map(|row| ["stress", "trials", "events", "expected", "chance", "residual"].iter().map(|key| row[key].clone()).collect())
                .collect()
        });
        tables.push(table(p("prbTriedCaption"), &heads, rows));
    }
    let mut rows: Vec<Vec<Value>> = coefficients
        .iter()
        .map(|c| {
            let name = match &c["group"] {
                Value::Null if logs => m("prbSlopeLog", &[("name", stress.clone())]),
                Value::Null => stress_head(),
                _ if names.is_empty() => p("lstConstant"),
                g => m("prbConstantOf", &[("group", group_name(g))]),
            };
            vec![name, c["estimate"].clone(), c["se"].clone(), c["z"].clone(), c["p"].clone()]
        })
        .collect();
    let natural = &value["natural"];
    let estimated = meta["estimateNatural"].as_bool() == Some(true);
    if estimated || shared::f(&natural["estimate"]) > 0.0 {
        let name = if estimated { p("prbNatural") } else { m("lstFixedAt", &[("name", p("prbNatural"))]) };
        let se = if estimated { natural["se"].clone() } else { Value::Null };
        rows.push(vec![name, natural["estimate"].clone(), se, Value::Null, Value::Null]);
    }
    tables.push(table(
        p("prbCoefCaption"),
        &[(p("lstTerm"), "text"), (p("lstCoef"), "sig6"), (p("lstSe"), "sig4"), (p("lstZ"), "fixed2"), (p("lstP"), "p")],
        rows,
    ));
    // The distribution of the strengths.
    let weibull = meta["family"] == "weibull";
    let mut heads = vec![(p("lstParameter"), "text"), (p("lstEstimate"), "sig6"), (p("lstSe"), "sig4")];
    heads.extend(ends_of(&meta));
    let line = |name: Value, at: &Value| {
        let mut row = vec![name];
        row.extend(["estimate", "se", "lower", "upper"].iter().map(|key| at[key].clone()));
        row
    };
    let place = p(if weibull { "lstScale" } else { "lstLocation" });
    let mut rows: Vec<Vec<Value>> = groups
        .iter()
        .enumerate()
        .map(|(g, group)| {
            let name = match names.get(g) {
                Some(name) => m("prbParameterOf", &[("parameter", place.clone()), ("group", name.clone())]),
                None => place.clone(),
            };
            line(name, &group["location"])
        })
        .collect();
    rows.push(line(p(if weibull { "lstShape" } else { "lstScale" }), &value["spread"]));
    tables.push(table(p("prbDistributionCaption"), &heads, rows));
    let percents = floats(&meta["percents"]);
    if !percents.is_empty() {
        let mut heads = vec![(p("prbPercent"), "number"), (stress_head(), "sig6")];
        heads.extend(ends_of(&meta));
        let (heads, rows) = by_group(heads, &|_, group| {
            let at = |k: usize| &group["percentiles"][k];
            let row = |(k, percent): (usize, &f64)| {
                vec![json!(percent), at(k)["estimate"].clone(), at(k)["lower"].clone(), at(k)["upper"].clone()]
            };
            percents.iter().enumerate().map(row).collect()
        });
        tables.push(table(p("prbPercentCaption"), &heads, rows));
    }
    let stresses = floats(&meta["stresses"]);
    if !stresses.is_empty() {
        let mut heads = vec![(stress_head(), "sig6"), (p("prbHold"), "fixed4")];
        heads.extend(ends_of(&meta).map(|(head, _)| (head, "fixed4")));
        let (heads, rows) = by_group(heads, &|_, group| {
            let at = |k: usize| &group["survival"][k];
            let row = |(k, s): (usize, &f64)| vec![json!(s), at(k)["estimate"].clone(), at(k)["lower"].clone(), at(k)["upper"].clone()];
            stresses.iter().enumerate().map(row).collect()
        });
        tables.push(table(p("prbHoldCaption"), &heads, rows));
    }
    let strengths = rows_of(&value["strengths"]);
    if !strengths.is_empty() {
        let mut heads = vec![(p("lstCheck"), "text"), (p(if logs { "prbRatio" } else { "prbGap" }), "sig6")];
        heads.extend(ends_of(&meta));
        let rows = strengths
            .iter()
            .map(|s| {
                let (a, b, numbers) = words::stronger_first(s, logs);
                let mut row = vec![m("prbPair", &[("a", group_name(&json!(a))), ("b", group_name(&json!(b)))])];
                row.extend(numbers.map(|v| json!(v)));
                row
            })
            .collect();
        tables.push(table(p("prbStrengthCaption"), &heads, rows));
    }
    let checks = [("pearson", "prbPearson"), ("deviance", "prbDeviance"), ("groupTest", "prbSame"), ("slopes", "prbSlopes")];
    let rows: Vec<Vec<Value>> = checks
        .iter()
        .filter(|(key, _)| value[key].is_object())
        .map(|(key, name)| vec![p(name), value[key]["df"].clone(), value[key]["chi"].clone(), value[key]["p"].clone()])
        .collect();
    tables.push(table(
        p("prbChecksCaption"),
        &[(p("lstCheck"), "text"), (p("lstDf"), "count"), (p("lstChi"), "fixed2"), (p("lstP"), "p")],
        rows,
    ));
    tables.push(table(
        p("lstFitCaption"),
        &[(p("lstDistribution"), "text"), (p("lstLogLikelihood"), "sig6")],
        vec![vec![family_name(&meta), value["logLikelihood"].clone()]],
    ));

    // The readings.
    let mut readings = Vec::new();
    for (g, group) in groups.iter().enumerate().take(3) {
        let named = |mut values: Vec<(&'static str, Value)>| {
            values.extend(names.get(g).map(|name| ("group", name.clone())));
            values
        };
        for k in shared::told(&percents) {
            let at = &group["percentiles"][k];
            if at["estimate"].is_null() {
                continue;
            }
            let mut values =
                vec![("percent", num("number", &json!(percents[k]))), ("stress", stress.clone()), ("value", num("sig6", &at["estimate"]))];
            let open = at["lower"].is_null() || at["upper"].is_null();
            if !open {
                values.extend([("level", level.clone()), ("lower", num("sig6", &at["lower"])), ("upper", num("sig6", &at["upper"]))]);
            }
            let key = match (names.is_empty(), open) {
                (true, false) => "prbReading",
                (true, true) => "prbReadingOpen",
                (false, false) => "prbReadingGroup",
                (false, true) => "prbReadingGroupOpen",
            };
            readings.push(m(key, &named(values)));
        }
        for (k, s) in stresses.iter().enumerate().take(2) {
            let at = &group["survival"][k];
            let of = |key: &str| num("sig4", &json!(100.0 * shared::f(&at[key])));
            if at["estimate"].is_null() || at["lower"].is_null() || at["upper"].is_null() {
                continue;
            }
            let values = vec![
                ("stress", stress.clone()),
                ("value", num("sig6", &json!(s))),
                ("share", of("estimate")),
                ("level", level.clone()),
                ("lower", of("lower")),
                ("upper", of("upper")),
            ];
            readings.push(m(if names.is_empty() { "prbHoldReading" } else { "prbHoldReadingGroup" }, &named(values)));
        }
    }
    if let Some(chance) = value["pearson"]["p"].as_f64() {
        readings.push(m(if chance < shared::ALPHA { "prbMisses" } else { "prbFits" }, &[("p", crate::views::plain::p_shown(chance))]));
    }
    if let Some(chance) = value["groupTest"]["p"].as_f64() {
        let key = if chance < shared::ALPHA { "prbGroupsShown" } else { "prbGroupsNone" };
        readings.push(m(key, &[("stress", stress.clone()), ("p", crate::views::plain::p_shown(chance))]));
    }
    if let Some(chance) = value["slopes"]["p"].as_f64().filter(|&v| v < shared::ALPHA) {
        readings.push(m("prbSlopesShown", &[("p", crate::views::plain::p_shown(chance))]));
    }
    let (plain, details) = words::probit_story(&meta, &value);
    let mut entries = vec![("prbFiducialTerm", "glossaryPrbFiducial"), ("prbDevianceTerm", "glossaryPrbDeviance")];
    if weibull {
        entries.push(("lstShapeTerm", "glossaryLstShape"));
    }
    if estimated || shared::f(&natural["estimate"]) > 0.0 {
        entries.push(("prbNaturalTerm", "glossaryPrbNatural"));
    }
    finish(json!({
        "kind": "test",
        "command": id,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "stressPlots": plots(&meta, &value),
        "readings": readings,
        "glossary": glossary(&entries),
    }))
}
