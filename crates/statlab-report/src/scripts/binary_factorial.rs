//! Stat › DOE › Factorial design › Analyze binary response (P7k): the builder and its Show-code
//! Python, and the reader of the engine's result.
//!
//! The Python runs Analyze factorial design's own script on each run's share of events for the
//! design's structure (its counts, the terms it can estimate and their alias chains, which depend
//! on the codes alone), then Binary logistic regression's own script on the blocks' columns, the
//! factors' codes and the center points' indicator, and from its fits the effects, the deviance
//! table by groups of terms, the odds ratios and the equation of the link in uncoded units.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{default_event, glossary, label, m, num, p, table};
use super::descriptive::variable_name;
use super::factorial::{factorial_terms, letters, read_factor};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, py_bool, values_of};

const MOST_FACTORS: usize = 15;
const MOST_TERMS: usize = 127;

/// The settings of Analyze binary response.
#[derive(Debug, Clone)]
pub struct BinaryFactorialSettings {
    /// Each run's events (with trials), or each run's outcome (without).
    pub response: usize,
    pub trials: Option<usize>,
    /// The outcome that counts as the event, when each row is one outcome.
    pub event: Option<String>,
    pub factors: Vec<usize>,
    pub levels: Vec<Option<[f64; 2]>>,
    pub blocks: Option<usize>,
    pub order: usize,
    pub curvature: bool,
    /// logit, normit or gompit.
    pub link: String,
    pub alpha: f64,
    pub residuals: bool,
}

/// What follows Binary logistic regression's script: the design's coefficients, the deviance table
/// by groups of terms, the odds ratios, the effects plots' scores and the equations.
const POST: &str = r#"
# ---- The design's coefficients: each term's effect is twice its coefficient ------------------------
if any(c["aliased"] for c in coefficients):
    raise ValueError("A term of the design cannot be estimated from these runs.")
glm_result = result
coefficients = []
for j, row_ in enumerate(glm_result["coefficients"]):
    source = {"kind": "constant"} if j == 0 else glm_sources[j - 1]
    entry = dict(source)
    entry.update({
        "effect": finite(2 * row_["coef"]) if source["kind"] == "term" and row_["coef"] is not None else None,
        "coefficient": row_["coef"], "se": row_["se"], "z": row_["z"], "p": row_["p"], "vif": row_["vif"],
    })
    coefficients.append(entry)


# ---- The deviance table: each group's likelihood-ratio chi-square, the deviance it removes ----------
def dropped(source, groups):
    kept = [g for g in model if g not in groups]
    try:
        reduced = fit(kept) if kept else null
    except (ValueError, StopIteration, ZeroDivisionError):
        # A reduced model that cannot be fitted leaves this line without its test.
        return dict(source, df=len(groups), deviance=None, mean=None, p=None)
    lr = max(reduced["deviance"] - fitted["deviance"], 0.0)
    return dict(source, df=len(groups), deviance=finite(lr), mean=finite(lr / len(groups)),
                p=finite(float(stats.chi2.sf(lr, len(groups)))))


lr_all = glm_result["regression"]["lr"]
table = [{"kind": "regression", "df": p - 1, "deviance": lr_all,
          "mean": finite(lr_all / (p - 1)) if lr_all is not None and p > 1 else None, "p": glm_result["regression"]["lrP"]}]
if block_count > 1:
    table.append(dropped({"kind": "blocks"}, [g for g, s_ in enumerate(glm_sources) if s_["kind"] == "block"]))
highest = max((len(design_terms[t]) for t in design_model), default=0)
for order in range(1, highest + 1):
    own = [g for g, s_ in enumerate(glm_sources) if s_["kind"] == "term" and len(design_terms[s_["term"]]) == order]
    if not own:
        continue
    table.append(dropped({"kind": "order", "order": order}, own))
    for g in own:
        line_ = glm_result["terms"][g]
        table.append({"kind": "term", "term": glm_sources[g]["term"], "df": line_["df"], "deviance": line_["lr"],
                      "mean": line_["lr"], "p": line_["lrP"]})
if use_curvature:
    table.append(dropped({"kind": "curvature"}, [len(glm_sources) - 1]))
error_deviance = glm_result["deviance"]
table.append({"kind": "error", "df": n - p, "deviance": error_deviance,
              "mean": finite(error_deviance / (n - p)) if error_deviance is not None and n > p else None, "p": None})
table.append({"kind": "total", "df": n - 1, "deviance": glm_result["nullDeviance"], "mean": None, "p": None})


# ---- The odds ratios from each factor's low level to its high, for the logit ------------------------
def exp_or_none(v):
    try:
        return finite(math.exp(v))
    except OverflowError:
        return None


z_critical = -NormalDist().inv_cdf(alpha / 2)
odds_ratios = []
if link == "logit":
    for f in range(len(design_names)):
        holding = [t for t in design_model if f in design_terms[t]]
        if len(holding) != 1 or design_terms[holding[0]] != [f]:
            continue
        held = next(row_ for row_ in coefficients if row_["kind"] == "term" and row_["term"] == holding[0])
        if held["coefficient"] is None or held["se"] is None:
            continue
        b_, se_ = held["coefficient"], held["se"]
        odds_ratios.append({"factor": f, "ratio": exp_or_none(2 * b_), "lower": exp_or_none(2 * (b_ - z_critical * se_)),
                            "upper": exp_or_none(2 * (b_ + z_critical * se_))})


# ---- The effects plots: each term's z against the normal and half-normal scores of its rank ---------
def rank(values, i):
    """The place of values[i] among values, smallest first; values within 1e-12 of each other tie, in order."""
    v = values[i]
    return sum((j < i) if abs(w - v) <= TIED * max(abs(w), abs(v)) else (w < v) for j, w in enumerate(values))


term_coefficients = [c for c in coefficients if c["kind"] == "term" and c["effect"] is not None]
plotted = [c["z"] if c["z"] is not None else 0.0 for c in term_coefficients]
absolute_plotted = [abs(v) for v in plotted]
m_ = len(term_coefficients)
effects = []
for i, row_ in enumerate(term_coefficients):
    effects.append({
        "term": row_["term"],
        "effect": row_["effect"],
        "standardized": row_["z"],
        "normalScore": NormalDist().inv_cdf((rank(plotted, i) + 0.5) / m_),
        "halfNormalScore": NormalDist().inv_cdf(0.5 + 0.5 * (rank(absolute_plotted, i) + 0.5) / m_),
        "significant": row_["p"] is not None and row_["p"] < alpha,
    })

# The design's names again: the fit's steps reused k, n and p for its own.
terms, k = design_terms, len(design_names)
"#;

/// The end of the Python: the result and a short printout.
const RESULT: &str = r#"
result = {
    "n": glm_result["n"], "patterns": glm_result["patterns"], "rank": p, "link": link,
    "events": glm_result["events"], "trials": glm_result["trials"],
    "cornerPoints": design_info["cornerPoints"], "centerPoints": design_info["centerPoints"], "blocks": block_count,
    "botched": design_info["botched"], "model": design_model, "coefficients": coefficients, "oddsRatios": odds_ratios,
    "deviance": glm_result["deviance"], "nullDeviance": glm_result["nullDeviance"],
    "devianceRSquared": glm_result["devianceRSquared"], "devianceRSquaredAdj": glm_result["devianceRSquaredAdj"],
    "logLikelihood": glm_result["logLikelihood"], "aic": glm_result["aic"], "aicc": glm_result["aicc"],
    "bic": glm_result["bic"], "auc": glm_result["auc"], "table": table, "goodness": glm_result["goodness"],
    "aliased": design_info["aliased"], "aliases": design_info["aliases"], "effects": effects, "critical": z_critical,
    "equations": equations, "fits": glm_result["fits"], "residuals": glm_result["residuals"],
    "standardized": glm_result["standardized"], "leverage": glm_result["leverage"], "unusual": glm_result["unusual"],
}


def term_name(term):
    return "".join(letters[f] for f in term)


print(f"{'Term':<8}{'Effect':>12}{'Coef':>12}{'SE Coef':>12}{'Z':>12}{'P':>14}")
for c in coefficients:
    name = {"constant": "Constant", "centerPoint": "Ct Pt"}.get(c["kind"]) or (
        f"Block {c['block'] + 1}" if c["kind"] == "block" else term_name(terms[c["term"]]))
    cells = [c["effect"], c["coefficient"], c["se"], c["z"], c["p"]]
    print(f"{name:<8}" + "".join(f"{'' if v is None else f'{v:.6g}':>{w}}" for v, w in zip(cells, (12, 12, 12, 12, 14))))
if glm_result["devianceRSquared"] is not None:
    print(f"Deviance R-sq = {100 * glm_result['devianceRSquared']:.2f}%")
print("Significant at alpha = %g: %s" % (alpha, ", ".join(term_name(terms[x["term"]]) for x in effects if x["significant"]) or "none"))
"#;

/// A part of another script, from `start` (or its beginning) to `end` (or its end).
fn part<'a>(script: &'a str, start: Option<&str>, end: Option<&str>) -> &'a str {
    let from = start.and_then(|s| script.find(s)).unwrap_or(0);
    let to = end.and_then(|e| script[from..].find(e)).map_or(script.len(), |i| from + i);
    &script[from..to]
}

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of Analyze binary response: its Python, its meta and the engine's input.
pub fn binary_factorial_script(
    worksheet: &Worksheet,
    settings: &BinaryFactorialSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let k = settings.factors.len();
    if k == 0 || k > MOST_FACTORS {
        return Err(format!("Choose from 1 to {MOST_FACTORS} factors."));
    }
    if settings.order == 0 {
        return Err("The highest order of the terms must be at least 1.".to_owned());
    }
    if !["logit", "normit", "gompit"].contains(&settings.link.as_str()) {
        return Err(format!("Unknown link: {}.", settings.link));
    }
    let terms = factorial_terms(k, settings.order);
    if terms.len() > MOST_TERMS {
        return Err(format!("The model would have {} terms; lower the highest order to keep it within {MOST_TERMS}.", terms.len()));
    }
    if !settings.levels.is_empty() && settings.levels.len() != k {
        return Err("Give each factor's levels, or none.".to_owned());
    }
    let factors: Vec<_> = settings
        .factors
        .iter()
        .enumerate()
        .map(|(j, &column)| read_factor(worksheet, column, settings.levels.get(j).copied().flatten(), regional, natural))
        .collect::<Result<_, _>>()?;
    let block_index = settings
        .blocks
        .map(|column| group_index(worksheet, Some(column), regional, natural).ok_or("The blocks column is not in the worksheet."))
        .transpose()?;
    let response = values_of(worksheet, settings.response);
    // Each row one outcome, read as text: the event or not; else each row's events of its trials.
    let labelled = settings.trials.is_none();
    let labels: Vec<Option<String>> = if labelled { response.iter().map(label).collect() } else { Vec::new() };
    let trials = settings.trials.map(|column| values_of(worksheet, column));
    let end = response.len().max(factors.iter().map(|f| f.codes.len()).max().unwrap_or(0));
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            let present = if labelled { labels.get(i).is_some_and(Option::is_some) } else { response.get(i).and_then(finite).is_some() };
            present
                && trials.as_ref().is_none_or(|t| t.get(i).and_then(finite).is_some())
                && factors.iter().all(|f| f.codes.get(i).copied().flatten().is_some())
                && block_index.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some())
        })
        .collect();
    if used.len() < 2 {
        return Err("The design needs at least two runs with a response and every factor.".to_owned());
    }
    let (events, event): (Vec<f64>, Option<String>) = if labelled {
        let mut seen: Vec<&String> = used.iter().filter_map(|&i| labels[i].as_ref()).collect();
        seen.sort();
        seen.dedup();
        if seen.len() > 2 {
            return Err(format!(
                "The response has {} different values; each run needs one of two outcomes, the event and the other (or give the trials, with the response as each run's events).",
                seen.len()
            ));
        }
        let event = settings
            .event
            .as_deref()
            .map(js::trim)
            .filter(|event| !event.is_empty())
            .map(str::to_owned)
            .or_else(|| default_event(used.iter().map(|&i| &labels[i])))
            .ok_or("There are no runs to fit.")?;
        if !seen.iter().any(|value| **value == event) {
            return Err(format!("The event, {event}, is not a value of the response."));
        }
        (used.iter().map(|&i| if labels[i].as_deref() == Some(event.as_str()) { 1.0 } else { 0.0 }).collect(), Some(event))
    } else {
        (used.iter().filter_map(|&i| finite(&response[i])).collect(), None)
    };
    let trial_values: Option<Vec<f64>> = trials.as_ref().map(|t| used.iter().filter_map(|&i| finite(&t[i])).collect());
    let coded: Vec<Vec<f64>> = factors.iter().map(|f| used.iter().map(|&i| f.codes[i].unwrap_or(0.0)).collect()).collect();
    let (blocks, block_levels): (Option<Vec<usize>>, Vec<String>) = match &block_index {
        Some(group) => {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            let codes = used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect();
            (Some(codes), present.iter().map(|&g| group.labels[g].clone()).collect())
        }
        None => (None, Vec::new()),
    };
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let response_name = variable_name(worksheet, settings.response);
    let trials_name = settings.trials.map(|column| variable_name(worksheet, column));
    let names: Vec<String> = factors.iter().map(|f| f.name.clone()).collect();
    let letters = letters(k);
    let ranges: Vec<Value> = factors.iter().map(|f| f.range.map_or(Value::Null, |r| json!(r))).collect();
    let ranges_py = format!(
        "[{}]",
        factors
            .iter()
            .map(|f| f.range.map_or_else(|| "None".to_owned(), |[low, high]| py_list(&[low, high])))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let what = match &event {
        Some(event) => format!("Each run's outcome: 1 where {response_name} is {}, else 0.", json_text(event)),
        None => format!("Each run's events ({response_name})."),
    };
    let mut code = format!(
        "# Analyze binary response of {response_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nimport sys\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nfrom scipy import special, stats\n\n# {what}\nevents = {}\ntrials = {}  # each run's trials (None: one a run)\n# The factors, their letters, and each run's coded value: -1 at the low level, +1 at the high, 0 at a center point.\nnames = {}\nletters = {}\ncoded = [\n{}\n]\n# Each numeric factor's low and high levels (None for a text factor), for the equation in uncoded units.\nranges = {}\n# Each run's block, from 0 (None: one block).\nblocks = {}\n# The terms: each a list of factors (0 the first).\nterms = {}\ncurvature = {}  # fit the center points' indicator when the design has them\nlink = {}  # logit, normit or gompit\nalpha = {}  # the significance level\nrows = [{}]  # each run's place in the worksheet\n\n# ---- The design's structure, from the codes alone: Analyze factorial design's own steps, on each run's share\ny = [e / t if t else 0.0 for e, t in zip(events, trials)] if trials is not None else list(events)\n",
        py_list(&events),
        trial_values.as_deref().map_or_else(|| "None".to_owned(), py_list),
        json_texts(&names),
        json_texts(&letters),
        coded
            .iter()
            .map(|codes| format!("    [{}],", codes.iter().map(|&v| js::number_to_string(v)).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join("\n"),
        ranges_py,
        blocks
            .as_ref()
            .map_or_else(|| "None".to_owned(), |b| format!("[{}]", b.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))),
        serde_json::to_string(&terms).unwrap_or_default(),
        py_bool(settings.curvature),
        json_text(&settings.link),
        js::number_to_string(settings.alpha),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    let factorial = super::factorial::SCRIPT;
    code.push_str(part(factorial, None, Some("# ---- The effects:")));
    code.push_str(
        r#"design_info = {"cornerPoints": corner_points, "centerPoints": center_points, "botched": botched,
          "aliased": aliased_terms, "aliases": aliases}
design_model, design_terms, design_names = model, terms, names

# ---- The fit: Binary logistic regression's own steps, on the blocks' columns, the terms' and the center points'
binomial = True
y = list(events)
exposure = None
level = 1 - alpha
units = []
predict = None
continuous, glm_sources = [], []
for b_ in range(block_count - 1):
    continuous.append({"name": f"Block {b_ + 1}",
                       "values": [1 if blocks[i] == b_ else -1 if blocks[i] == block_count - 1 else 0 for i in range(n)]})
    glm_sources.append({"kind": "block", "block": b_})
# Each term its own column, the product of its factors' codes, so interactions of any order enter as one predictor each.
for t in design_model:
    continuous.append({"name": "*".join(design_names[f] for f in design_terms[t]),
                       "values": [math.prod(coded[f][i] for f in design_terms[t]) for i in range(n)]})
    glm_sources.append({"kind": "term", "term": t})
if use_curvature:
    continuous.append({"name": "Ct Pt", "values": [1 if c else 0 for c in center]})
    glm_sources.append({"kind": "centerPoint"})
categorical = []
terms = [[j] for j in range(len(continuous))]

"#,
    );
    code.push_str(part(super::glm::SCRIPT, None, Some("\nnames = [col")));
    code.push_str(POST);
    code.push_str(part(factorial, Some("# ---- The equations in uncoded units"), Some("# ---- Each row's standardized residual")));
    code.push_str(RESULT);
    let meta = json!({
        "response": response_name,
        "event": event,
        "trials": trials_name,
        "factors": factors.iter().zip(&letters).map(|(f, letter)| json!({
            "name": f.name,
            "letter": letter,
            "low": f.low,
            "high": f.high,
            "numeric": f.range.is_some(),
        })).collect::<Vec<_>>(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms,
        "order": settings.order,
        "alpha": settings.alpha,
        "curvature": settings.curvature,
        "link": settings.link,
        "residuals": settings.residuals,
        "decimals": 0,
    });
    let mut input = json!({
        "y": events,
        "factors": coded,
        "ranges": ranges,
        "blocks": blocks,
        "terms": terms,
        "curvature": settings.curvature,
        "link": settings.link,
        "alpha": settings.alpha,
        "rows": rows,
    });
    if let Some(values) = &trial_values {
        input["trials"] = json!(values);
    }
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// Analyze binary response's result, from the engine's output and the builder's meta.
pub fn read_binary_factorial(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::binary_factorial as words;
    use crate::views::plain::factorial::{term_label, term_of};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factors = meta["factors"].as_array()?.clone();
    let terms = meta["terms"].as_array()?;
    let coefficients = value["coefficients"].as_array()?.clone();
    let lines = value["table"].as_array()?.clone();
    if factors.is_empty()
        || coefficients.is_empty()
        || value["model"].as_array()?.iter().any(|t| t.as_u64().is_none_or(|t| t as usize >= terms.len()))
    {
        return None;
    }
    let label = |t: &Value| json!(term_label(&meta, &term_of(&meta, t)));
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let alpha_text = num("number", &json!(alpha));
    let block_levels = meta["blockLevels"].as_array().cloned().unwrap_or_default();
    let mut tables = Vec::new();

    // The response.
    let events = value["events"].as_f64().unwrap_or(f64::NAN);
    let trials = value["trials"].as_f64().unwrap_or(f64::NAN);
    let (event_row, other_row) = match meta["event"].as_str() {
        Some(event) => (m("glmEventRow", &[("value", json!(event))]), p("glmOtherRow")),
        None => (p("glmEventsRow"), p("glmNoneventsRow")),
    };
    tables.push(table(
        m("glmResponseCaption", &[("name", response.clone())]),
        &[(p("glmValue"), "text"), (p("glmCount"), "count")],
        vec![vec![event_row, json!(events)], vec![other_row, json!(trials - events)], vec![p("regTotal"), json!(trials)]],
    ));
    // The factors and the design.
    tables.push(table(
        p("facFactorsCaption"),
        &[(p("facFactor"), "text"), (p("facName"), "text"), (p("facLow"), "text"), (p("facHigh"), "text")],
        factors.iter().map(|f| vec![f["letter"].clone(), f["name"].clone(), f["low"].clone(), f["high"].clone()]).collect(),
    ));
    tables.push(table(
        p("facDesignCaption"),
        &[(p("facRuns"), "count"), (p("facCorners"), "count"), (p("facCenters"), "count"), (p("facBlocks"), "count")],
        vec![vec![value["n"].clone(), value["cornerPoints"].clone(), value["centerPoints"].clone(), value["blocks"].clone()]],
    ));
    // The coded coefficients.
    let coefficient_name = |c: &Value| -> Value {
        match c["kind"].as_str() {
            Some("constant") => p("regConstant"),
            Some("block") => {
                let b = c["block"].as_u64().unwrap_or(0) as usize;
                m("facBlockCoef", &[("block", block_levels.get(b).cloned().unwrap_or_else(|| json!(b + 1)))])
            }
            Some("centerPoint") => p("facCtPt"),
            _ => label(&c["term"]),
        }
    };
    tables.push(table(
        p("bfacCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("facEffect"), "sig6"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("glmZ"), "fixed2"),
            (p("regP"), "p"),
            (p("fitVif"), "fixed2"),
        ],
        coefficients
            .iter()
            .map(|c| {
                vec![
                    coefficient_name(c),
                    c["effect"].clone(),
                    c["coefficient"].clone(),
                    c["se"].clone(),
                    c["z"].clone(),
                    c["p"].clone(),
                    c["vif"].clone(),
                ]
            })
            .collect(),
    ));
    // The odds ratios.
    let ratios = value["oddsRatios"].as_array().cloned().unwrap_or_default();
    if !ratios.is_empty() {
        let level = json!(js::number(&js::to_precision(100.0 * (1.0 - alpha), 12)));
        tables.push(table(
            p("glmOddsCaption"),
            &[
                (p("glmComparison"), "text"),
                (p("glmOddsRatio"), "sig4"),
                (m("glmLower", &[("level", num("number", &level))]), "sig4"),
                (m("glmUpper", &[("level", num("number", &level))]), "sig4"),
            ],
            ratios
                .iter()
                .map(|r| {
                    let f = r["factor"].as_u64().unwrap_or(0) as usize;
                    let factor = factors.get(f).cloned().unwrap_or(Value::Null);
                    let name = m(
                        "bfacRatioName",
                        &[("name", factor["name"].clone()), ("high", factor["high"].clone()), ("low", factor["low"].clone())],
                    );
                    vec![name, r["ratio"].clone(), r["lower"].clone(), r["upper"].clone()]
                })
                .collect(),
        ));
    }
    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("glmDevRsq"), "fixed2"),
            (p("glmDevRsqAdj"), "fixed2"),
            (p("glmAic"), "fixed2"),
            (p("fitAicc"), "fixed2"),
            (p("fitBic"), "fixed2"),
            (p("glmAuc"), "fixed4"),
        ],
        vec![vec![
            pct("devianceRSquared"),
            pct("devianceRSquaredAdj"),
            value["aic"].clone(),
            value["aicc"].clone(),
            value["bic"].clone(),
            value["auc"].clone(),
        ]],
    ));
    // The deviance table.
    let rows: Vec<Vec<Value>> = lines
        .iter()
        .map(|line| {
            let name = match line["kind"].as_str() {
                Some("regression") => p("regRegression"),
                Some("blocks") => p("facBlocksLine"),
                Some("order") => match line["order"].as_u64() {
                    Some(1) => p("facLinear"),
                    order => m("facWay", &[("order", json!(order.unwrap_or(2).to_string()))]),
                },
                Some("term") => m("facTermLine", &[("name", label(&line["term"]))]),
                Some("curvature") => p("facCurvature"),
                Some("error") => p("regError"),
                _ => p("regTotal"),
            };
            vec![name, line["df"].clone(), line["deviance"].clone(), line["mean"].clone(), line["p"].clone()]
        })
        .collect();
    tables.push(table(
        p("glmDevianceCaption"),
        &[(p("regSource"), "text"), (p("regDf"), "count"), (p("bfacAdjDev"), "sig6"), (p("bfacAdjMean"), "sig6"), (p("regP"), "p")],
        rows,
    ));
    // The goodness-of-fit tests.
    let goodness = &value["goodness"];
    let fit_line = |name: &str, test: &Value| vec![p(name), test["df"].clone(), test["chi"].clone(), test["p"].clone()];
    let mut fit_rows = vec![fit_line("glmDevianceTest", &goodness["deviance"]), fit_line("glmPearsonTest", &goodness["pearson"])];
    if goodness["hosmerLemeshow"].is_object() {
        fit_rows.push(fit_line("glmHosmerTest", &goodness["hosmerLemeshow"]));
    }
    tables.push(table(
        p("glmGoodnessCaption"),
        &[(p("glmTest"), "text"), (p("regDf"), "count"), (p("glmChi"), "fixed2"), (p("regP"), "p")],
        fit_rows,
    ));
    // The terms left out and the alias chains.
    let aliased = value["aliased"].as_array().cloned().unwrap_or_default();
    if !aliased.is_empty() {
        tables.push(table(
            p("facAliasedCaption"),
            &[(p("regTerm"), "text"), (p("facSameAs"), "text")],
            aliased
                .iter()
                .map(|a| {
                    let with = if a["with"].is_u64() {
                        if a["sign"].as_i64() == Some(-1) { m("facNegative", &[("term", label(&a["with"]))]) } else { label(&a["with"]) }
                    } else if a["blocks"].as_bool() == Some(true) {
                        p("facBlocksWith")
                    } else {
                        p("facCombination")
                    };
                    vec![label(&a["term"]), with]
                })
                .collect(),
        ));
    }
    let chains = value["aliases"].as_array().cloned().unwrap_or_default();
    if !chains.is_empty() {
        tables.push(table(
            p("facAliasCaption"),
            &[(p("regTerm"), "text"), (p("facAliases"), "text")],
            chains
                .iter()
                .map(|chain| {
                    let aliases: Vec<String> = chain["aliases"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|a| {
                            let factors: Vec<usize> =
                                a["factors"].as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect();
                            let name = term_label(&meta, &factors);
                            if a["sign"].as_i64() == Some(-1) { format!("−{name}") } else { name }
                        })
                        .collect();
                    vec![label(&chain["term"]), json!(aliases.join(", "))]
                })
                .collect(),
        ));
    }
    // The unusual runs.
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        let note = |u: &Value| {
            p(match (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true)) {
                (true, true) => "regNoteBoth",
                (true, false) => "regNoteR",
                _ => "regNoteX",
            })
        };
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", response.clone())]), "sig6"),
                (p("glmTrials"), "count"),
                (p("glmFitChance"), "sig4"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
                (p("regNote"), "text"),
            ],
            unusual
                .iter()
                .map(|u| {
                    vec![
                        u["row"].clone(),
                        u["y"].clone(),
                        u["trials"].clone(),
                        u["fit"].clone(),
                        u["residual"].clone(),
                        u["standardized"].clone(),
                        note(u),
                    ]
                })
                .collect(),
        ));
    }

    // The effects plots on the standardized effects, z.
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    let mut plots = Vec::new();
    if !effects.is_empty() {
        let labels: Vec<Value> = effects.iter().map(|e| label(&e["term"])).collect();
        let plotted: Vec<f64> = effects.iter().map(|e| e["standardized"].as_f64().unwrap_or(0.0)).collect();
        let absolute: Vec<f64> = plotted.iter().map(|v| v.abs()).collect();
        let significant: Vec<bool> = effects.iter().map(|e| e["significant"].as_bool() == Some(true)).collect();
        let scores = |key: &str| -> Vec<Value> { effects.iter().map(|e| e[key].clone()).collect() };
        let key = |name: &str| m(name, &[("alpha", alpha_text.clone())]);
        plots.push(json!({
            "title": p("facParetoStd"),
            "xTitle": p("facAbsStdEffect"),
            "yTitle": p("regTerm"),
            "kind": "pareto",
            "labels": labels,
            "values": absolute,
            "significant": significant,
            "reference": value["critical"].clone(),
            "referenceName": p("facCritical"),
            "key": key("facParetoKey"),
        }));
        plots.push(json!({
            "title": p("facNormalStd"),
            "xTitle": p("facStdEffect"),
            "yTitle": p("facNormalScore"),
            "kind": "normal",
            "labels": labels,
            "values": plotted,
            "scores": scores("normalScore"),
            "significant": significant,
            "scale": 1.0,
            "key": key("facNormalKey"),
        }));
        plots.push(json!({
            "title": p("facHalfStd"),
            "xTitle": p("facAbsStdEffect"),
            "yTitle": p("facHalfScore"),
            "kind": "halfNormal",
            "labels": labels,
            "values": absolute,
            "scores": scores("halfNormalScore"),
            "significant": significant,
            "scale": 1.0,
            "key": key("facHalfKey"),
        }));
    }

    let readings = words::readings(&meta, &value);
    let (plain, details) = words::binary_factorial_story(&meta, &value);
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.factorial.binary",
        "decimals": 0,
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("facEffectTerm", "glossaryFacEffect"),
            ("facAliasTerm", "glossaryFacAlias"),
            ("glmLinkTerm", "glossaryGlmLink"),
            ("glmOddsTerm", "glossaryGlmOdds"),
            ("glmDevianceTerm", "glossaryGlmDeviance"),
            ("glmResidTerm", "glossaryGlmResid"),
        ]),
    });
    if !plots.is_empty() {
        result["effects"] = json!(plots);
    }
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    if !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    finish(result)
}
