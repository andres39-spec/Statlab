//! Stat › Quality Tools › Gage Study › EMP crossed: the Show-code Python that computes Wheeler's
//! evaluation of the measurement process with NumPy and SciPy, step for step as the Rust engine does
//! (statlab-engine's `emp.rs`, on the crossed gage R&R's variance components), the same data for the
//! engine, and the reader that turns the engine's output into a "test" result with its tables, its
//! four charts by operator and its parallelism plot.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::anom::CRITICAL;
use super::basic_tests::{glossary, m, num, p, table};
use super::control_python::{C4, RANGE_CONSTANTS};
use super::descriptive::{data_decimals, variable_name};
use super::gage::{CROSSED, GageSettings, HELPERS, anova_rows, anova_table, gage_data, py_number};
use super::{Built, Natural, PythonScript, json_text, json_texts};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct EmpSettings {
    pub part: usize,
    pub operator: usize,
    pub column: usize,
    /// "anova" or "xbarR".
    pub method: String,
    /// The interaction is removed when its p-value is at least this.
    pub alpha: f64,
    /// The chance of a false alarm for the decision limits of the analyses of main effects and of
    /// mean ranges.
    pub decision: f64,
    /// The measurement increment, when the user gives it.
    pub increment: Option<f64>,
}

const CHECKS: &str = r#"
# The checks of an EMP study, then the measurement increment: one unit of the last decimal place
# any measurement uses, as its shortest digits write it (1 for whole numbers), unless given.
if cells and len(cells[0]) < 2:
    raise ValueError("An EMP study needs at least 2 operators.")
if not 0 < decision < 1:
    raise ValueError("The chance of a false alarm for the decision limits must be above 0 and below 1.")
if increment is not None and not (increment > 0 and math.isfinite(increment)):
    raise ValueError("The measurement increment must be a positive number.")
given = increment is not None
if not given:
    places = max((max(-Decimal(repr(abs(y))).normalize().as_tuple().exponent, 0) for part in cells for trials in part for y in trials), default=0)
    increment = float(f"1e{-places}")

"#;

const EMP_TAIL: &str = r#"
${C4}


PROBABLE = 0.6744897501960817  # the normal's upper quartile: the probable error is this many σ
MOST_RANGE_TRIALS = 8  # from 9 trials a part, standard deviations instead of ranges


def ln_chi_mean_squared(nu):
    """ln of (E[χ_ν]/√ν)²; from ν = 20 on by its series in a = ν/2, where the log-gammas cancel."""
    a = nu / 2
    if a < 10:
        return 2 * (math.lgamma(a + 0.5) - math.lgamma(a)) - math.log(a)
    w = 1 / (a * a)
    return 2 * (-1 / 8 + w * (1 / 192 + w * (-1 / 640 + w * (17 / 14336 + w * (-31 / 18432 + w * (691 / 180224)))))) / a


def patnaik(g, m):
    """Patnaik's degrees of freedom for the average of g ranges of m values: the ν with
    (E[χ_ν]/√ν)² = d2²/(d2² + d3²/g)."""
    d2, d3 = range_constants(m)
    c = d3 * d3 / (g * d2 * d2)
    target = -math.log1p(c)
    return optimize.brentq(lambda nu: ln_chi_mean_squared(nu) - target, 1e-3, 10 / c + 10, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=300)


def class_of(icc):
    return 1 if icc >= 0.8 else 2 if icc >= 0.5 else 3 if icc >= 0.2 else 4


def power_at_or_above(x):
    """The power of ten at or above x."""
    if math.isnan(x) or x <= 0:
        return math.nan
    if math.isinf(x):
        return x
    p = math.ceil(math.log10(x))
    while float(f"1e{p - 1}") >= x:
        p -= 1
    while float(f"1e{p}") < x:
        p += 1
    return float(f"1e{p}")


# The sources of variation: test-retest error (repeatability), the operators' bias, their
# interaction with the parts when it is kept, and the parts.
repeat = components["repeatability"]
bias = components["operator"] if method == "anova" else components["reproducibility"]
inter = components["interaction"] if interaction else None
part = components["part"]
total = repeat + bias + (inter if inter is not None else 0.0) + part
sources = [("testRetest", repeat), ("operator", bias)] + ([("interaction", inter)] if inter is not None else []) + [("part", part), ("total", total)]
rows = [{"source": s, "variance": v, "percent": 100 * v / total if total > 0 else None, "stdev": math.sqrt(v)} for s, v in sources]
test_retest = math.sqrt(repeat)
if method == "anova":
    df = float(next(row["DF"] for row in (reduced or anova) if row["source"] == "repeatability"))
else:
    df = patnaik(a * b, n)
probable = PROBABLE * test_retest


# The intraclass correlations: the parts' share of the variation, with the operators' bias and the
# interaction added to the error in turn; each one's class and attenuation 1 − √ICC.
def correlation(extra):
    whole = part + repeat + extra
    return part / whole if whole > 0 else None


intraclass = []


def add(kind, value):
    if value is not None:
        intraclass.append({"kind": kind, "value": value, "class": class_of(value), "attenuation": 1 - math.sqrt(value)})
    return value


no_bias = add("noBias", correlation(0.0))
with_bias = add("withBias", correlation(bias))
with_inter = add("withInteraction", correlation(bias + inter)) if inter is not None else None
bias_impact = no_bias - with_bias if no_bias is not None and with_bias is not None else None
inter_impact = no_bias - with_inter if no_bias is not None and with_inter is not None else None
resolution = {
    "lower": 0.1 * probable,
    "smallest": 0.22 * probable,
    "increment": math.ldexp(increment, shift),
    "given": given,
    "largest": 2.2 * probable,
}

# The charts by operator: the repeatability chart of each part's range (or standard deviation),
# the signal-to-noise chart of each part's average, and the analyses of main effects and of mean
# ranges with their decision limits.
ranges_used = n <= MOST_RANGE_TRIALS
spreads = [[max(t) - min(t) if ranges_used else math.sqrt(centred(t)[2] / (n - 1)) for t in parts] for parts in by_operator]
spread_center = math.fsum(s for row in spreads for s in row) / (a * b)
if ranges_used:
    d2, d3 = range_constants(n)
    spread_lower, spread_upper, sigma = max(1 - 3 * d3 / d2, 0.0) * spread_center, (1 + 3 * d3 / d2) * spread_center, spread_center / d2
else:
    c = c4(n)
    width = 3 * math.sqrt(1 - c * c) / c
    spread_lower, spread_upper, sigma = max(1 - width, 0.0) * spread_center, (1 + width) * spread_center, spread_center / c
half = 3 * sigma / math.sqrt(n)
# The analysis of main effects: h is the exact critical value of the analysis of means for b levels
# on the test-retest error's degrees of freedom.
h = anom_isf(decision, b, df)
anome_half = h * test_retest * math.sqrt((b - 1) / (b * a * n))
# The analysis of mean ranges: each operator's mean range (or pooled standard deviation) against the
# beta form of the analysis of means for variances, each mean range a scaled χ on Patnaik's ν.
operator_spreads = [math.fsum(row) / a if ranges_used else math.sqrt(math.fsum(s * s for s in row) / a) for row in spreads]
anomr_df = patnaik(a, n) if ranges_used else float(a * (n - 1))
mean_square = math.fsum(s * s for s in operator_spreads) / b
anomr_center = spread_center if ranges_used else math.sqrt(mean_square)
tail = decision / 2 if b == 2 else decision / (2 * b)
low = special.betaincinv(anomr_df / 2, (b - 1) * anomr_df / 2, tail)
high = special.betainccinv(anomr_df / 2, (b - 1) * anomr_df / 2, tail)
charts = {
    "spread": "range" if ranges_used else "stdev",
    "spreads": spreads,
    "spreadCenter": spread_center,
    "spreadLower": spread_lower,
    "spreadUpper": spread_upper,
    "means": [[centred(t)[0] for t in parts] for parts in by_operator],
    "grand": grand[0],
    "meanLower": grand[0] - half,
    "meanUpper": grand[0] + half,
    "operatorMeans": [m[0] for m in operator_means],
    "partMeans": [m[0] for m in part_means],
    "anomeH": h,
    "anomeLower": grand[0] - anome_half,
    "anomeUpper": grand[0] + anome_half,
    "operatorSpreads": operator_spreads,
    "anomrCenter": anomr_center,
    "anomrLower": math.sqrt(b * low * mean_square),
    "anomrUpper": math.sqrt(b * high * mean_square),
    "anomrDf": anomr_df,
}


# Back to the data's units (twice over for a variance), infinite where past the largest double.
def unit(v, power=1):
    try:
        return math.ldexp(v, -power * shift)
    except OverflowError:
        return math.copysign(math.inf, v)


for line_ in (anova or []) + (reduced or []):
    line_["SS"] = unit(line_["SS"], 2)
    if line_["MS"] is not None:
        line_["MS"] = unit(line_["MS"], 2)
for row in rows:
    row["variance"] = unit(row["variance"], 2)
    row["stdev"] = unit(row["stdev"])
for key in ("lower", "smallest", "increment", "largest"):
    resolution[key] = unit(resolution[key])
resolution["recommended"] = power_at_or_above(resolution["smallest"])
for key in ("spreads", "means"):
    charts[key] = [[unit(v) for v in row] for row in charts[key]]
for key in ("operatorMeans", "partMeans", "operatorSpreads"):
    charts[key] = [unit(v) for v in charts[key]]
for key in ("spreadCenter", "spreadLower", "spreadUpper", "grand", "meanLower", "meanUpper", "anomeLower", "anomeUpper", "anomrCenter", "anomrLower", "anomrUpper"):
    charts[key] = unit(charts[key])

for item in intraclass:
    print(f"Intraclass correlation ({item['kind']}): {item['value']:.6f}, class {item['class']}, attenuation {100 * item['attenuation']:.1f}%")
print(f"Test-retest error {unit(test_retest):.6g} on {df:.4g} degrees of freedom, probable error {unit(probable):.6g}")
result = {
    "anova": anova,
    "reduced": reduced,
    "interaction": interaction,
    "components": rows,
    "testRetest": unit(test_retest),
    "df": df,
    "probableError": unit(probable),
    "intraclass": intraclass,
    "biasImpact": bias_impact,
    "interactionImpact": inter_impact,
    "resolution": resolution,
    "mean": unit(grand[0]),
    "charts": charts,
}
"#;

/// The run of an EMP crossed study: its Python, its meta and the engine's input.
pub fn emp_script(worksheet: &Worksheet, settings: &EmpSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let gage = GageSettings {
        part: settings.part,
        operator: Some(settings.operator),
        column: settings.column,
        method: settings.method.clone(),
        alpha: settings.alpha,
        multiplier: 6.0,
        lower: None,
        upper: None,
        tolerance: None,
        historical: None,
    };
    let data = gage_data(worksheet, &gage, regional, natural)?;
    let mut code = "# EMP crossed (Wheeler's evaluation of the measurement process), as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport functools\nimport math\nfrom decimal import Decimal\n\nimport numpy as np\nfrom scipy import integrate, optimize, special, stats\n".to_owned();
    code.push_str(&format!(
        "\n# The method (\"anova\" or \"xbarR\"), the significance level to remove the interaction, the chance\n# of a false alarm for the decision limits, and the measurement increment (None to read it from\n# the data).\nmethod = {}\nalpha = {}\ndecision = {}\nincrement = {}\n",
        json_text(&settings.method),
        js::number_to_string(settings.alpha),
        js::number_to_string(settings.decision),
        py_number(settings.increment),
    ));
    let values = |trials: &Vec<f64>| trials.iter().map(|y| js::number_to_string(*y)).collect::<Vec<_>>().join(", ");
    let lines: Vec<String> = data
        .parts
        .iter()
        .zip(&data.cells)
        .map(|(part, row)| {
            let trials: Vec<String> =
                row.iter().zip(&data.operators).map(|(trials, operator)| format!("        [{}],  # {operator}", values(trials))).collect();
            format!("    [  # {part}\n{}\n    ],", trials.join("\n"))
        })
        .collect();
    code.push_str(&format!(
        "\n# Each part's measurements by each operator, in the order of the rows.\nparts = {}\noperators = {}\ncells = [\n{}\n]\n",
        json_texts(&data.parts),
        json_texts(&data.operators),
        lines.join("\n")
    ));
    code.push_str(&super::fill(HELPERS, &[("RANGE_CONSTANTS", RANGE_CONSTANTS)]));
    code.push_str(CRITICAL);
    code.push_str(CHECKS);
    // The crossed gage R&R's variance components, with this study's name in its messages; there are
    // no specification limits to scale.
    let crossed: String = CROSSED
        .replace("A gage R&R study", "An EMP study")
        .lines()
        .filter(|line| !line.starts_with("lower, upper, tolerance, historical ="))
        .map(|line| format!("{line}\n"))
        .collect();
    code.push_str(&crossed);
    code.push_str(&super::fill(EMP_TAIL, &[("C4", C4)]));
    let measured: Vec<statlab_data::worksheet::CellValue> =
        data.cells.iter().flatten().flatten().map(|y| Some(statlab_data::worksheet::Value::Number(*y))).collect();
    let input = json!({
        "cells": data.cells,
        "method": settings.method,
        "alpha": settings.alpha,
        "decision": settings.decision,
        "increment": settings.increment,
    });
    let meta = json!({
        "parts": data.parts,
        "operators": data.operators,
        "part": variable_name(worksheet, settings.part),
        "operator": variable_name(worksheet, settings.operator),
        "measurement": variable_name(worksheet, settings.column),
        "trials": data.cells.first().and_then(|row| row.first()).map_or(0, Vec::len),
        "decimals": data_decimals(measured.iter()),
        "method": settings.method,
        "alpha": settings.alpha,
        "decision": settings.decision,
        "increment": settings.increment,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A source of variation's name: the part's and operator's columns by their names.
fn source_name(source: &str, meta: &Value) -> Value {
    let part = json!(meta["part"].as_str().unwrap_or_default());
    let operator = json!(meta["operator"].as_str().unwrap_or_default());
    match source {
        "testRetest" => p("empTestRetest"),
        "operator" => operator,
        "interaction" => m("gageBy", &[("a", part), ("b", operator)]),
        "part" => part,
        _ => p("gageTotal"),
    }
}

/// Each name of `names` where `outside` holds.
fn picked(names: &[String], outside: impl Fn(usize) -> bool) -> Vec<String> {
    names.iter().enumerate().filter(|(i, _)| outside(*i)).map(|(_, name)| name.clone()).collect()
}

fn floats(value: &Value) -> Option<Vec<f64>> {
    value.as_array()?.iter().map(|v| v.as_f64().or(v.is_null().then_some(f64::NAN))).collect()
}

fn grid(value: &Value) -> Option<Vec<Vec<f64>>> {
    value.as_array()?.iter().map(floats).collect()
}

/// A decision chart's lines.
fn decision_lines(center: &str) -> Value {
    json!([p("empUdl"), p(center), p("empLdl")])
}

/// What the charts flag, for the readings and the plain words.
pub struct Flags {
    /// Operator · part of each spread above the repeatability chart's upper limit.
    pub wide: Vec<(String, String)>,
    pub anome_high: Vec<String>,
    pub anome_low: Vec<String>,
    pub anomr_high: Vec<String>,
    pub anomr_low: Vec<String>,
}

/// What the charts flag.
pub fn flags(meta: &Value, value: &Value) -> Option<Flags> {
    let names = |key: &str| -> Option<Vec<String>> { meta[key].as_array()?.iter().map(|v| v.as_str().map(str::to_owned)).collect() };
    let (parts, operators) = (names("parts")?, names("operators")?);
    let charts = &value["charts"];
    let spreads = grid(&charts["spreads"])?;
    let upper = charts["spreadUpper"].as_f64()?;
    let mut wide = Vec::new();
    for (j, row) in spreads.iter().enumerate() {
        for (i, &spread) in row.iter().enumerate() {
            if spread > upper {
                wide.push((operators.get(j)?.clone(), parts.get(i)?.clone()));
            }
        }
    }
    let means = floats(&charts["operatorMeans"])?;
    let operator_spreads = floats(&charts["operatorSpreads"])?;
    if means.len() != operators.len() || operator_spreads.len() != operators.len() {
        return None;
    }
    let bound = |key: &str| charts[key].as_f64().unwrap_or(f64::NAN);
    let (al, au, rl, ru) = (bound("anomeLower"), bound("anomeUpper"), bound("anomrLower"), bound("anomrUpper"));
    Some(Flags {
        wide,
        anome_high: picked(&operators, |j| means[j] > au),
        anome_low: picked(&operators, |j| means[j] < al),
        anomr_high: picked(&operators, |j| operator_spreads[j] > ru),
        anomr_low: picked(&operators, |j| operator_spreads[j] < rl),
    })
}

/// An EMP crossed result, from the engine's output and the builder's meta.
pub fn read_emp(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let parts: Vec<String> = meta["parts"].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let operators: Vec<String> =
        meta["operators"].as_array()?.iter().map(|name| name.as_str().map(str::to_owned)).collect::<Option<_>>()?;
    let (a, b) = (parts.len(), operators.len());
    let charts = &value["charts"];
    let spreads = grid(&charts["spreads"])?;
    let means = grid(&charts["means"])?;
    if a < 2 || b < 2 || spreads.len() != b || means.len() != b || spreads.iter().chain(&means).any(|row| row.len() != a) {
        return None;
    }
    let flags = flags(&meta, &value)?;
    let alpha = meta["alpha"].as_f64()?;
    let decision = num("number", &json!(meta["decision"].as_f64()?));
    let ranges = charts["spread"] == "range";
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    // The analysis of variance behind the components.
    if let Some(anova) = value["anova"].as_array() {
        let names = json!({ "part": meta["part"], "operator": meta["operator"], "method": "anova" });
        tables.push(anova_table(p("gageAnovaWith"), anova_rows(anova, &names)?));
        let p_inter = anova.get(2).map(|row| row["P"].clone()).unwrap_or(Value::Null);
        let values = [("p", num("p", &p_inter)), ("alpha", num("number", &json!(alpha)))];
        readings.push(if value["interaction"] == json!(true) {
            if p_inter.is_null() { p("gageInteractionNoTest") } else { m("gageInteractionKept", &values) }
        } else {
            m("gageInteractionRemoved", &values)
        });
        if let Some(reduced) = value["reduced"].as_array() {
            tables.push(anova_table(p("gageAnovaWithout"), anova_rows(reduced, &names)?));
        }
    }
    // The variance components.
    let rows = value["components"].as_array()?;
    let components: Vec<Vec<Value>> = rows
        .iter()
        .map(|row| {
            Some(vec![source_name(row["source"].as_str()?, &meta), row["variance"].clone(), row["percent"].clone(), row["stdev"].clone()])
        })
        .collect::<Option<_>>()?;
    tables.push(table(
        p("gageComponents"),
        &[(p("anovaSource"), "text"), (p("gageVarComp"), "sig6"), (p("gageContribution"), "fixed2"), (p("gageStdDev"), "sig6")],
        components,
    ));
    // The EMP statistics.
    let mut statistics = vec![
        vec![p("empTestRetest"), value["testRetest"].clone(), json!(""), Value::Null],
        vec![p("testDf"), value["df"].clone(), json!(""), Value::Null],
        vec![p("empProbableError"), value["probableError"].clone(), json!(""), Value::Null],
    ];
    for item in value["intraclass"].as_array()? {
        let kind = item["kind"].as_str()?;
        let class = item["class"].as_u64()?;
        if !(1..=4).contains(&class) {
            return None;
        }
        statistics.push(vec![
            p(match kind {
                "noBias" => "empIccNoBias",
                "withBias" => "empIccWithBias",
                _ => "empIccWithInteraction",
            }),
            item["value"].clone(),
            p(["empClass1", "empClass2", "empClass3", "empClass4"][class as usize - 1]),
            json!(item["attenuation"].as_f64().map(|v| 100.0 * v)),
        ]);
    }
    if !value["biasImpact"].is_null() {
        statistics.push(vec![p("empBiasImpact"), value["biasImpact"].clone(), json!(""), Value::Null]);
    }
    if !value["interactionImpact"].is_null() {
        statistics.push(vec![p("empInteractionImpact"), value["interactionImpact"].clone(), json!(""), Value::Null]);
    }
    tables.push(table(
        p("empStatistics"),
        &[(p("empStatistic"), "text"), (p("empValue"), "sig6"), (p("empClass"), "text"), (p("empAttenuation"), "fixed2")],
        statistics,
    ));
    // Wheeler's classes.
    let guidelines: Vec<Vec<Value>> = [("empClass1", 0.8), ("empClass2", 0.5), ("empClass3", 0.2), ("empClass4", 0.0)]
        .iter()
        .enumerate()
        .map(|(i, &(class, lowest))| {
            let highest: f64 = [1.0, 0.8, 0.5, 0.2][i];
            vec![p(class), json!(lowest), json!(highest), json!(100.0 * (1.0 - highest.sqrt())), json!(100.0 * (1.0 - f64::sqrt(lowest)))]
        })
        .collect();
    tables.push(table(
        p("empGuidelines"),
        &[
            (p("empClass"), "text"),
            (p("empIccFrom"), "number"),
            (p("empIccTo"), "number"),
            (p("empAttenuationFrom"), "fixed2"),
            (p("empAttenuationTo"), "fixed2"),
        ],
        guidelines,
    ));
    // The effective resolution.
    let resolution = &value["resolution"];
    let given = resolution["given"] == json!(true);
    tables.push(table(
        p("empResolution"),
        &[(p("empStatistic"), "text"), (p("empValue"), "sig6")],
        vec![
            vec![p("empLowerBound"), resolution["lower"].clone()],
            vec![p("empSmallest"), resolution["smallest"].clone()],
            vec![p(if given { "empIncrementGiven" } else { "empIncrement" }), resolution["increment"].clone()],
            vec![p("empLargest"), resolution["largest"].clone()],
            vec![p("empRecommended"), resolution["recommended"].clone()],
        ],
    ));
    // The readings.
    let field = |key: &str| resolution[key].as_f64().unwrap_or(f64::NAN);
    let increment = field("increment");
    let sig = |x: f64| num("sig6", &json!(x));
    readings.push(if increment < field("lower") {
        m("empIncrementTooFine", &[("inc", sig(increment)), ("lower", sig(field("lower")))])
    } else if increment < field("smallest") {
        m("empIncrementFine", &[("inc", sig(increment)), ("smallest", sig(field("smallest")))])
    } else if increment > field("largest") {
        m("empIncrementCoarse", &[("inc", sig(increment)), ("largest", sig(field("largest")))])
    } else if increment.is_finite() && field("largest").is_finite() {
        m("empIncrementRight", &[("inc", sig(increment))])
    } else {
        p("empNoError")
    });
    let wide: Vec<String> = flags.wide.iter().map(|(operator, part)| format!("{operator} · {part}")).collect();
    readings.push(if wide.is_empty() {
        p(if ranges { "empNoWideRange" } else { "empNoWideStdev" })
    } else {
        m(if ranges { "empWideRange" } else { "empWideStdev" }, &[("names", json!(wide.join(", ")))])
    });
    let anome: Vec<String> = flags.anome_high.iter().chain(&flags.anome_low).cloned().collect();
    readings.push(if anome.is_empty() {
        m("empAnomeNone", &[("alpha", decision.clone())])
    } else {
        m("empAnomeSome", &[("names", json!(anome.join(", "))), ("alpha", decision.clone())])
    });
    let anomr: Vec<String> = flags.anomr_high.iter().chain(&flags.anomr_low).cloned().collect();
    readings.push(if anomr.is_empty() {
        m("empAnomrNone", &[("alpha", decision.clone())])
    } else {
        m("empAnomrSome", &[("names", json!(anomr.join(", "))), ("alpha", decision.clone())])
    });
    if meta["method"] == "xbarR" {
        readings.push(p("empXbarRNote"));
    }
    readings.push(p("empClassesNote"));
    // The charts by operator.
    let labels: Vec<String> =
        (0..b).flat_map(|j| (0..a).map(move |i| (j, i))).map(|(j, i)| format!("{} · {}", operators[j], parts[i])).collect();
    let width = labels.len();
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let flat = |rows: &Vec<Vec<f64>>| -> Vec<Value> { rows.iter().flatten().map(|&v| json!(v.is_finite().then_some(v))).collect() };
    let repeat_chart = json!({
        "title": p(if ranges { "empRepeatRange" } else { "empRepeatStdev" }),
        "xTitle": p("gageOperatorPartAxis"),
        "yTitle": p(if ranges { "gageRange" } else { "empStdev" }),
        "labels": labels,
        "points": flat(&spreads),
        "center": charts["spreadCenter"],
        "lower": vec![charts["spreadLower"].clone(); width],
        "upper": vec![charts["spreadUpper"].clone(); width],
        "key": p(if ranges { "empRepeatKeyRange" } else { "empRepeatKeyStdev" }),
        "lines": json!([p("gageUcl"), p(if ranges { "gageRBar" } else { "empSBar" }), p("gageLcl")]),
    });
    let signal_chart = json!({
        "title": p("empSignalTitle"),
        "xTitle": p("gageOperatorPartAxis"),
        "yTitle": m("gageMeanOf", &[("name", measurement.clone())]),
        "labels": labels,
        "points": flat(&means),
        "center": charts["grand"],
        "lower": vec![charts["meanLower"].clone(); width],
        "upper": vec![charts["meanUpper"].clone(); width],
        "key": p("empSignalKey"),
        "lines": json!([p("gageUcl"), p("gageXBar"), p("gageLcl")]),
    });
    let operator_name = json!(meta["operator"].as_str().unwrap_or_default());
    let anome_chart = json!({
        "title": p("empAnomeTitle"),
        "xTitle": m("anomName", &[("name", operator_name.clone())]),
        "yTitle": m("gageMeanOf", &[("name", measurement.clone())]),
        "labels": operators,
        "points": charts["operatorMeans"],
        "center": charts["grand"],
        "lower": vec![charts["anomeLower"].clone(); b],
        "upper": vec![charts["anomeUpper"].clone(); b],
        "key": p("empAnomeKey"),
        "lines": decision_lines("gageXBar"),
    });
    let anomr_chart = json!({
        "title": p(if ranges { "empAnomrRangeTitle" } else { "empAnomrStdevTitle" }),
        "xTitle": m("anomName", &[("name", operator_name.clone())]),
        "yTitle": p(if ranges { "empMeanRange" } else { "empPooledStdev" }),
        "labels": operators,
        "points": charts["operatorSpreads"],
        "center": charts["anomrCenter"],
        "lower": vec![charts["anomrLower"].clone(); b],
        "upper": vec![charts["anomrUpper"].clone(); b],
        "key": p(if ranges { "empAnomrKeyRange" } else { "empAnomrKeyStdev" }),
        "lines": decision_lines(if ranges { "gageRBar" } else { "empSBar" }),
    });
    // The parallelism plot: each operator's average of each part.
    let part_name = json!(meta["part"].as_str().unwrap_or_default());
    let lines: Vec<Value> = operators
        .iter()
        .zip(&means)
        .map(|(name, values)| json!({ "name": name, "values": values.iter().map(|&v| json!(v.is_finite().then_some(v))).collect::<Vec<_>>() }))
        .collect();
    let plot = json!({
        "title": p("empParallelTitle"),
        "yTitle": m("gageMeanOf", &[("name", measurement)]),
        "reference": value["mean"],
        "panels": [{
            "title": m("gageBy", &[("a", part_name.clone()), ("b", operator_name)]),
            "xTitle": m("anomName", &[("name", part_name)]),
            "labels": parts,
            "series": lines,
        }],
    });
    let (plain, details) = crate::views::plain::emp::emp_story(&meta, &value, &flags);
    let terms = [
        ("empTestRetest", "glossaryEmpTestRetest"),
        ("empProbableError", "glossaryEmpProbableError"),
        ("empIccTerm", "glossaryEmpIcc"),
        ("empAttenuation", "glossaryEmpAttenuation"),
        ("empResolution", "glossaryEmpResolution"),
        ("empAnomeTitle", "glossaryEmpAnome"),
        ("empAnomrTerm", "glossaryEmpAnomr"),
    ];
    let result = json!({
        "kind": "test",
        "command": "stat.quality.gage.emp",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": [repeat_chart, signal_chart, anome_chart, anomr_chart],
        "plots": [plot],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
