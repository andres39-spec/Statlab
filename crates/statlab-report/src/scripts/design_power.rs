//! Stat › Power and Sample Size › 2-level factorial design and Plackett-Burman design (P7i). The
//! builder counts the terms the design's model estimates (statlab-data's `TwoLevel::model_terms`
//! for a factorial, the main effects for Plackett-Burman); the Show-code Python works out power,
//! replicates or effects as the Rust engine does (statlab-engine's `design_power.rs`), step for
//! step: the noncentral t by quadrature in logarithms as for the t tests, the same doubling and
//! halving for the replicates, and SciPy's brentq, which the engine follows step for step, for an
//! effect; and the power curves. Also the engine's input, and the reader that turns the engine's
//! output into a "test" result with a plot of the curves.

use serde_json::{Value, json};
use statlab_data::doe_design::{PB_RUNS, TwoLevel};
use statlab_data::js;

use super::basic_tests::{glossary, m, num, p, table};
use super::power::NCT;
use super::{Built, PythonScript, fill};

/// The settings of a design's power calculation as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DesignPowerSettings {
    /// `factorial` or `plackett-burman`.
    pub design: String,
    pub factors: f64,
    /// The corner points of one replicate.
    pub corners: f64,
    /// The model's highest order (a factorial's).
    pub order: f64,
    pub replicates: Vec<f64>,
    pub effects: Vec<f64>,
    pub powers: Vec<f64>,
    pub centers: f64,
    pub blocks: bool,
    pub curvature: bool,
    pub sigma: f64,
    pub alpha: f64,
}

/// The terms the design's model estimates besides the constant, or why there is no such design.
fn model_terms(settings: &DesignPowerSettings) -> Result<usize, String> {
    let (k, corners) = (settings.factors as usize, settings.corners as usize);
    if settings.design == "factorial" {
        let design =
            TwoLevel::of(k, corners).ok_or_else(|| format!("There is no 2-level factorial design of {k} factors in {corners} runs."))?;
        if !(1.0..=settings.factors).contains(&settings.order) || settings.order.fract() != 0.0 {
            return Err("The model's order must be a whole number from 1 to the number of factors.".to_owned());
        }
        Ok(design.model_terms(settings.order as usize))
    } else if PB_RUNS.contains(&corners) && k >= 2 && k < corners {
        Ok(k)
    } else {
        Err(format!("There is no Plackett-Burman design of {k} factors in {corners} runs."))
    }
}

const HEADER: &str = r#"# ${title}, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import math

import numpy as np
from scipy import integrate, optimize, special, stats

# ${design}
# Two of the three lists are given and the empty one is worked out: the replicates, the effects
# (a factor's mean at its high level less its mean at its low level) and the power values.
replicates = ${replicates}
effects = ${effects}
powers = ${powers}
corners = ${corners}  # corner points in one replicate
terms = ${terms}  # ${terms_words}
centers = ${centers}  # center points in each block (in the design when there are no blocks)
blocks = ${blocks}  # each replicate a block of its own, with its term in the model
curvature = ${curvature}  # the center points' term in the model, when there are center points
sigma = ${sigma}
alpha = ${alpha}

# The checks the engine makes before it starts.
if not 0 < alpha < 1:
    raise ValueError("The significance level must be between 0 and 1.")
if not (math.isfinite(sigma) and sigma > 0):
    raise ValueError("The standard deviation must be above 0.")
if sum(1 for values in (replicates, effects, powers) if values) != 2:
    raise ValueError("Give values for two of replicates, effects and power values, and leave the third empty.")
if not all(math.isfinite(r) and 1 <= r <= 10**6 and r == int(r) for r in replicates):
    raise ValueError("Each number of replicates must be a whole number from 1 to 1,000,000.")
if not all(math.isfinite(e) and e > 0 for e in effects):
    raise ValueError("Each effect must be above 0.")
if not all(0 < target < 1 for target in powers):
    raise ValueError("Each power value must be between 0 and 1.")


def runs(r):
    """The corner runs of r replicates and the center points."""
    return r * corners + centers * (r if blocks else 1)


def df(r):
    """The error's degrees of freedom: the runs less the terms, the blocks past the first, the
    center points' term and the constant."""
    return runs(r) - terms - (r - 1 if blocks else 0) - (1 if curvature and centers > 0 else 0) - 1


# The effect's t test: an effect is the mean of N/2 runs less the mean of the other N/2, N the
# corner runs, so its variance is 4σ²/N and t is noncentral t with δ = (Δ/σ)·√N/2. P(T > t) is the
# integral of f_ν(s)·Φ(δ − t·s) over the density of s = √(χ²_ν/ν), and P(T ≤ t) that of
# f_ν(s)·Φ(t·s − δ): each tail integrated on its own, with the integrand scaled by its peak, so that
# a tail of 1e-70 keeps its digits (SciPy's nct.sf and nct.cdf give NaN or 0 far out).
"#;

const SEARCH: &str = r#"

def power(r, e):
    """The power of the two-sided t test of an effect e with r replicates; None with no degrees of
    freedom for the error."""
    nu = df(r)
    if nu < 1:
        return None
    lam = e / sigma * math.sqrt(r * corners) / 2
    t = stats.t.isf(alpha / 2, nu)
    return min(nct_tail(t, nu, lam, True) + nct_tail(-t, nu, lam, False), 1.0)


def reaches(r, e, target):
    value = power(r, e)
    return value is not None and value >= target


def replicates_for(e, target):
    """The fewest replicates whose power reaches the target: doubling, then halving the gap."""
    low = 1
    if reaches(low, e, target):
        return low
    high = low
    while True:
        high = min(2 * high, 10**6)
        if reaches(high, e, target):
            break
        if high >= 10**6:
            return None
        low = high
    while high - low > 1:
        middle = (low + high) // 2
        if reaches(middle, e, target):
            high = middle
        else:
            low = middle
    return high


def effect_for(r, target):
    """Where the power with r replicates is the target, by brentq between 0 and a far end found by
    doubling from σ; None if no effect reaches it."""
    if df(r) < 1:
        return None
    g = lambda e: power(r, e) - target
    if not g(0.0) < 0:
        return None
    far = sigma
    for _ in range(1100):
        if not math.isfinite(far) or g(far) > 0:
            break
        far *= 2
    if not (math.isfinite(far) and g(far) > 0):
        return None
    return optimize.brentq(g, 0.0, far, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=200)


def row(r, e, target, value):
    return {"replicates": r, "runs": None if r is None else runs(r), "df": None if r is None else df(r),
            "effect": e, "target": target, "power": value}


rows = []
if not powers:
    solve = "power"
    for r in replicates:
        for e in effects:
            value = power(r, e)
            rows.append(row(r, e, None, None if value is None else float(value)))
elif not replicates:
    solve = "replicates"
    for e in effects:
        for target in powers:
            r = replicates_for(e, target)
            value = None if r is None else power(r, e)
            rows.append(row(r, e, target, None if value is None else float(value)))
else:
    solve = "effect"
    for r in replicates:
        for target in powers:
            e = effect_for(r, target)
            rows.append(row(r, None if e is None else float(e), None, target))

# The power curves: for each number of replicates with a test (the first ten), the power at 101
# effects from 0 to 1.5 times the largest effect in the table (or 3σ).
widest = max((row["effect"] for row in rows if row["effect"] is not None), default=None)
reach = 1.5 * (widest if widest is not None else 2 * sigma)
grid = [reach * i / 100 for i in range(101)]
curve_replicates = []
for row_ in rows:
    r = row_["replicates"]
    if r is not None and r not in curve_replicates and len(curve_replicates) < 10 and df(r) >= 1:
        curve_replicates.append(r)
curves = [{"replicates": r, "effects": grid, "powers": [float(power(r, e)) for e in grid]} for r in curve_replicates]

result = {"solve": solve, "rows": rows, "curves": curves}
for row_ in rows:
    print(f"replicates {row_['replicates']}, runs {row_['runs']}, DF {row_['df']}, effect {row_['effect']}, "
          f"target {row_['target']}, power {row_['power']}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_bool(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// A design's power calculation: its Python, its meta and the engine's input.
pub fn design_power_script(settings: &DesignPowerSettings) -> Result<Built, String> {
    let terms = model_terms(settings)?;
    let factorial = settings.design == "factorial";
    let n = |v: f64| js::number_to_string(v);
    let (title, design, terms_words) = if factorial {
        (
            "Power and sample size for a 2-level factorial design",
            format!("A 2-level factorial design of {} factors in {} corner points a replicate.", n(settings.factors), n(settings.corners)),
            format!("the model's terms besides the constant: every effect up to order {}, those aliased counted once", n(settings.order)),
        )
    } else {
        (
            "Power and sample size for a Plackett-Burman design",
            format!("A Plackett-Burman design of {} factors in {} runs a replicate.", n(settings.factors), n(settings.corners)),
            "the model's terms besides the constant: the main effects".to_owned(),
        )
    };
    let mut code = fill(
        HEADER,
        &[
            ("title", title),
            ("design", &design),
            ("replicates", &py_list(&settings.replicates)),
            ("effects", &py_list(&settings.effects)),
            ("powers", &py_list(&settings.powers)),
            ("corners", &n(settings.corners)),
            ("terms", &terms.to_string()),
            ("terms_words", &terms_words),
            ("centers", &n(settings.centers)),
            ("blocks", py_bool(settings.blocks)),
            ("curvature", py_bool(settings.curvature)),
            ("sigma", &n(settings.sigma)),
            ("alpha", &n(settings.alpha)),
        ],
    );
    code.push_str(NCT);
    code.push_str(SEARCH);
    let input = json!({
        "corners": settings.corners,
        "terms": terms,
        "centers": settings.centers,
        "blocks": settings.blocks,
        "curvature": settings.curvature,
        "replicates": settings.replicates,
        "effects": settings.effects,
        "powers": settings.powers,
        "sigma": settings.sigma,
        "alpha": settings.alpha,
    });
    let meta = json!({
        "design": settings.design,
        "factors": settings.factors,
        "corners": settings.corners,
        "order": if factorial { json!(settings.order) } else { Value::Null },
        "terms": terms,
        "centers": settings.centers,
        "blocks": settings.blocks,
        "curvature": settings.curvature,
        "sigma": settings.sigma,
        "alpha": settings.alpha,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A design's power result, from the engine's output and the builder's meta.
pub fn read_design_power(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factorial = meta["design"].as_str()? == "factorial";
    let solve = value["solve"].as_str()?;
    let rows = value["rows"].as_array()?;
    let lead = [(p("dpReplicates"), "count"), (p("dpRuns"), "count"), (p("dpErrorDf"), "count")];
    let start = |row: &Value| vec![row["replicates"].clone(), row["runs"].clone(), row["df"].clone()];
    let (columns, cells): (Vec<(Value, &str)>, Vec<Vec<Value>>) = match solve {
        "power" => (
            lead.iter().cloned().chain([(p("dpEffect"), "sig6"), (p("pwPower"), "sig6")]).collect(),
            rows.iter().map(|row| [start(row), vec![row["effect"].clone(), row["power"].clone()]].concat()).collect(),
        ),
        "replicates" => (
            [(p("dpEffect"), "sig6"), (p("pwTarget"), "number")]
                .into_iter()
                .chain(lead.iter().cloned())
                .chain([(p("pwActual"), "sig6")])
                .collect(),
            rows.iter()
                .map(|row| [vec![row["effect"].clone(), row["target"].clone()], start(row), vec![row["power"].clone()]].concat())
                .collect(),
        ),
        _ => (
            lead.iter().cloned().chain([(p("pwPower"), "number"), (p("dpEffect"), "sig6")]).collect(),
            rows.iter().map(|row| [start(row), vec![row["power"].clone(), row["effect"].clone()]].concat()).collect(),
        ),
    };
    let tables = vec![table(p("pwCaption"), &columns, cells)];

    let alpha = num("number", &meta["alpha"]);
    let sigma = num("sig6", &meta["sigma"]);
    let mut readings = vec![if factorial {
        m(
            "dpAboutFactorial",
            &[
                ("k", num("count", &meta["factors"])),
                ("corners", num("count", &meta["corners"])),
                ("terms", num("count", &meta["terms"])),
                ("order", num("count", &meta["order"])),
                ("alpha", alpha.clone()),
                ("sigma", sigma.clone()),
            ],
        )
    } else {
        m(
            "dpAboutPb",
            &[("k", num("count", &meta["factors"])), ("corners", num("count", &meta["corners"])), ("alpha", alpha), ("sigma", sigma)],
        )
    }];
    let centers = meta["centers"].as_f64().unwrap_or(0.0);
    let blocks = meta["blocks"].as_bool() == Some(true);
    if blocks {
        readings.push(m("dpBlocks", &[("centers", num("count", &meta["centers"]))]));
    } else if centers > 0.0 {
        readings.push(m("dpCenters", &[("centers", num("count", &meta["centers"]))]));
    }
    if centers > 0.0 {
        readings.push(p(if meta["curvature"].as_bool() == Some(false) { "dpNoCurvature" } else { "dpCurvature" }));
    }
    readings.push(p("dpMethod"));
    readings.push(p(match solve {
        "power" => "pwSolvePower",
        "replicates" => "dpSolveReplicates",
        _ => "pwSolveEffect",
    }));
    if rows.iter().any(|row| row["df"].as_f64().is_some_and(|df| df < 1.0)) {
        readings.push(p("dpNoTest"));
    }
    match solve {
        "replicates" if rows.iter().any(|row| row["replicates"].is_null()) => readings.push(p("dpNoReplicates")),
        "effect" if rows.iter().any(|row| row["effect"].is_null() && row["df"].as_f64().is_some_and(|df| df >= 1.0)) => {
            readings.push(p("dpNoEffect"))
        }
        _ => {}
    }

    let series: Vec<Value> = value["curves"]
        .as_array()?
        .iter()
        .map(|curve| {
            json!({
                "name": format!("r = {}", js::number_to_string(curve["replicates"].as_f64().unwrap_or(f64::NAN))),
                "xs": curve["effects"],
                "ys": curve["powers"],
            })
        })
        .collect();
    let marks: Vec<Value> = rows.iter().filter_map(|row| Some(json!([row["effect"].as_f64()?, row["power"].as_f64()?]))).collect();
    let curves = if series.is_empty() {
        Vec::new()
    } else {
        vec![json!({ "title": p("pwCurveTitle"), "xTitle": p("dpEffect"), "yTitle": p("pwPower"), "series": series, "marks": marks })]
    };
    let terms = [
        ("pwPowerTerm", "glossaryPwPower"),
        ("pwAlphaTerm", "glossaryPwAlpha"),
        ("dpEffectTerm", "glossaryDpEffect"),
        ("dpReplicateTerm", "glossaryDpReplicate"),
        ("dpCenterTerm", "glossaryDpCenter"),
        ("pwNoncentralT", "glossaryPwNoncentralT"),
    ];
    let (plain, details) = crate::views::plain::design_power::design_power_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": format!("stat.power.{}", if factorial { "factorial" } else { "plackett-burman" }),
        "decimals": 2,
        "tables": tables,
        "curves": curves,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
