//! Stat › DOE › Screening design › Analyze screening design (P11): the Show-code Python that chooses
//! the terms step by step, by sweeping one matrix of exact fractions, and then fits them as Analyze
//! factorial design's does (`factorial.rs`); the same data for the engine (statlab-engine's
//! `screening.rs`); and the reader that turns its output into a "test" result with the steps, the
//! fit's tables, the effects plots and each term's look-alike among the effects left out.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::factorial::{DesignRows, Factor, SCRIPT as FIT, design_python, letters, read_design, read_factor, tables_and_plots};
use super::fit_regression::steps_table;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, py_bool, values_of};

/// The most factors, those a 48-run Plackett-Burman design takes.
pub const MOST_FACTORS: usize = 47;

/// The most terms the steps choose among.
pub const MOST_TERMS: usize = 255;

/// Which terms are candidates.
pub const TERM_SETS: [&str; 4] = ["linear", "interactions", "squares", "quadratic"];

/// How the terms are chosen: every one, or as Fit regression model chooses them.
pub const METHODS: [&str; 6] = ["none", "stepwise", "forward", "backward", "forwardAicc", "forwardBic"];

/// Analyze screening design's settings, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreeningSettings {
    pub response: usize,
    pub factors: Vec<usize>,
    /// Each numeric factor's planned low and high levels, if given; else they come from the data.
    pub levels: Vec<Option<[f64; 2]>>,
    pub blocks: Option<usize>,
    /// One of `TERM_SETS`.
    pub terms: String,
    /// One of `METHODS`.
    pub selection: String,
    /// The alphas of the steps by p-values: 0.15 stepwise, 0.25 forward and 0.1 backward when left out.
    pub alpha_enter: Option<f64>,
    pub alpha_remove: Option<f64>,
    pub hierarchical: bool,
    pub alpha: f64,
    pub residuals: bool,
}

/// The candidates: the main effects, then the squares of the factors that had a setting between
/// their levels, then the two-factor interactions.
pub fn screening_terms(set: &str, middles: &[bool]) -> Vec<Vec<usize>> {
    let k = middles.len();
    let mut terms: Vec<Vec<usize>> = (0..k).map(|a| vec![a]).collect();
    if matches!(set, "squares" | "quadratic") {
        terms.extend((0..k).filter(|&a| middles[a]).map(|a| vec![a, a]));
    }
    if matches!(set, "interactions" | "quadratic") {
        terms.extend((0..k).flat_map(|a| (a + 1..k).map(move |b| vec![a, b])));
    }
    terms
}

/// The choice of the terms: the steps, by sweeping (X, y)'(X, y).
const SELECTION: &str = r#"
# ---- Choosing the terms, step by step ---------------------------------------------------------------
def sweep(matrix, j, sign):
    """Beaton's sweep of the matrix on its j-th diagonal entry (sign 1), or its undoing (sign -1)."""
    lead = matrix[j][j]
    row = [v / lead for v in matrix[j]]
    for i in range(len(matrix)):
        if i != j and matrix[i][j] != 0:
            factor = matrix[i][j]
            matrix[i] = [v - factor * w if w else v for v, w in zip(matrix[i], row)]
            matrix[i][j] = sign * factor / lead
    matrix[j] = [sign * v for v in row]
    matrix[j][j] = -1 / lead


# (X, y)'(X, y) of the constant, the blocks and every candidate, exactly. Swept on the terms of a model,
# its last entry is the model's error sum of squares, its last column the coefficients, and its entries
# in the model -(X'X)^-1; a term outside would lower the error by entry[j][y]^2 / entry[j][j].
start = block_count
columns = [[Fraction(1)] * n] + [[Fraction(int(b == own)) for b in blocks] for own in range(1, block_count)]
columns += [[Fraction(product(term, i)) for i in range(n)] for term in candidates]
total = sum((v - sum(Y) / n) ** 2 for v in Y)
matrix = [[sum(a * c for a, c in zip(u, v)) for v in columns + [Y]] for u in columns + [Y]]
for j in range(start):
    sweep(matrix, j, 1)
chosen = []


def error():
    return Fraction(0) if matrix[-1][-1] <= ROUNDING * total else matrix[-1][-1]


def free():
    return n - start - len(chosen)


def f_tail(f, df_):
    f = to_float(f)
    return None if f is None else float(stats.f.sf(f, 1, df_))


def test(t):
    """The sum of squares of a term, adjusted for the rest of the model, and its p-value: in the model, or as
    it would enter it; None when it is aliased or leaves no error to test it against."""
    j = start + t
    own = matrix[j][-1] ** 2 / abs(matrix[j][j]) if matrix[j][j] else None
    if t in chosen:
        return None if free() == 0 or error() == 0 else (own, f_tail(own / (error() / free()), free()))
    if own is None or free() < 2:
        return None
    left = error() - own
    if left <= ROUNDING * total:
        return (own, 0.0) if error() > 0 else None  # it explains everything left
    return own, f_tail(own / (left / (free() - 1)), free() - 1)


def log_of(v):
    return math.log(v.numerator) - math.log(v.denominator)


def summary():
    sse_, df_, inside = error(), free(), [*range(start), *(start + t for t in chosen)]
    press_ = Fraction(0)
    for i in range(n):
        h = -sum(columns[a][i] * matrix[a][c] * columns[c][i] for a in inside for c in inside if columns[a][i] and columns[c][i])
        if 1 - h <= LEVERAGE_ONE:
            press_ = None
            break
        press_ += ((Y[i] - sum(columns[a][i] * matrix[a][-1] for a in inside)) / (1 - h)) ** 2
    if sse_ == 0 and press_ is not None:
        press_ = Fraction(0)
    aicc = bic = None
    if sse_ > 0:
        likelihood, q = n * (log_of(sse_) - math.log(n)) + n + n * math.log(2 * math.pi), n - df_ + 1  # -2 ln L; S counts too
        aicc = likelihood + 2 * q + 2 * q * (q + 1) / (n - q - 1) if n - q - 1 > 0 else None
        bic = likelihood + q * math.log(n)
    return {"s": root(sse_ / df_), "rSquared": to_float(1 - sse_ / total) if total else None,
            "rSquaredAdj": to_float(1 - (sse_ / df_) / (total / (n - 1))) if total else None,
            "rSquaredPred": to_float(1 - press_ / total) if press_ is not None and total else None, "aicc": aicc, "bic": bic}


def first_of(tests):
    """The term of the least sum of squares, or the largest when they are negative; of those tied with it but for
    rounding, the first in order."""
    least = min(value for value, _, _ in tests)
    return next(entry for entry in tests if abs(entry[0] - least) <= abs(least) / 10**12)


def select():
    """The steps, the place of the one kept, and the terms chosen."""
    global matrix, chosen
    method, alpha_enter, alpha_remove, hierarchical = (selection[key] for key in ("method", "alphaEnter", "alphaRemove", "hierarchical"))
    criterion = {"forwardAicc": "aicc", "forwardBic": "bic"}.get(method)
    every = range(len(candidates))
    parts = [[candidates.index([f]) for f in sorted(set(term))] if len(term) > 1 else [] for term in candidates]
    begun = summary()
    # The model of every candidate: Mallows' Cp is against its error, and backward elimination starts there.
    kept = [list(row) for row in matrix]
    for t in every:
        if matrix[start + t][start + t] != 0:
            sweep(matrix, start + t, 1)
            chosen.append(t)
    whole_error = error() / free() if free() > 0 and error() > 0 else None

    def step(action, term, p_):
        tests = [test(t) for t in chosen]
        return {"action": action, "term": term, "p": p_, "model": list(chosen), "tests": [None if v is None else v[1] for v in tests],
                **summary(), "cp": None if whole_error is None else to_float(error() / whole_error - n + 2 * (n - free()))}

    steps = []
    if method == "backward":
        if whole_error is None:
            raise ValueError("Backward elimination needs the model of every term to leave an error to test them against.")
        steps.append(step(None, None, None))
    else:
        matrix, chosen = kept, []
    seen, best, stale = [list(chosen)], math.inf, 0
    while len(steps) <= 4 * len(candidates) + 4:
        if alpha_remove is not None:
            # A main effect stays while a square or interaction of it is in (heredity).
            leaving = [(t, test(t)) for t in chosen if not (hierarchical and any(t in parts[u] for u in chosen))]
            leaving = [(v[0], t, v[1]) for t, v in leaving if v is not None]
            if leaving:
                _, t, p_ = first_of(leaving)
                if p_ > alpha_remove:
                    sweep(matrix, start + t, -1)
                    chosen = [u for u in chosen if u != t]
                    seen.append(list(chosen))
                    steps.append(step("remove", t, p_))
                    continue
        if method == "backward":
            break
        entering = [(t, test(t)) for t in every if t not in chosen and (not hierarchical or all(u in chosen for u in parts[t]))]
        entering = [(-v[0], t, v[1]) for t, v in entering if v is not None]
        if not entering:
            break
        _, t, p_ = first_of(entering)
        if (criterion is None and p_ > alpha_enter) or sorted(chosen + [t]) in seen:
            break
        sweep(matrix, start + t, 1)
        chosen = sorted(chosen + [t])
        seen.append(list(chosen))
        steps.append(step("enter", t, p_))
        if criterion is not None:
            value = steps[-1][criterion]
            best, stale = (value, 0) if value is not None and value < best else (best, stale + 1)
            if not hierarchical and stale >= 8:
                break  # without heredity, 8 steps that do not improve the criterion end the search
    place = len(steps) - 1 if steps else None
    if criterion is not None:
        scores = [(entry[criterion], i) for i, entry in enumerate(steps) if entry[criterion] is not None]
        if not scores:
            raise ValueError("No step's model leaves enough rows for AICc." if criterion == "aicc" else "No step's model leaves an error for BIC.")
        lowest, place = min(scores)
        if begun[criterion] is not None and lowest >= begun[criterion]:
            place = None  # the constant (and the blocks) alone scores as well
        return steps, place, begun, steps[place]["model"] if place is not None else []
    return steps, place, begun, chosen


steps, began = None, None
if selection is None:
    chosen = list(range(len(candidates)))
elif total == 0:  # a response that never changes: nothing to explain
    steps, place, began, chosen = [], None, {"s": 0.0, "aicc": None, "bic": None}, []
else:
    steps, place, began, chosen = select()
    for number, entry in enumerate(steps, 1):
        change = {"enter": "enters", "remove": "leaves", None: "every term"}[entry["action"]]
        name = "" if entry["term"] is None else "*".join(letters[f] for f in candidates[entry["term"]]) + " "
        note = "" if entry["p"] is None else f" (p = {entry['p']:.4g})"
        print(f"Step {number}: {name}{change}{note}{' <- kept' if place == number - 1 else ''}")
picked = list(chosen)
terms = [candidates[t] for t in picked]
"#;

/// What Analyze factorial design's Python has not: the squares' line of the analysis of variance,
/// and a model of no term.
const ORDERS: [&str; 2] = [
    r#"for order in range(1, max(len(term) for term in terms) + 1):
    own = [j for j, s_ in enumerate(sources) if s_["kind"] == "term" and len(terms[s_["term"]]) == order]
    if all(aliased[j] for j in own):
        continue
    anova.append(dict(kind="order", order=order, **group(own)))
"#,
    r#"for order in (1, "squares", 2):
    of_order = lambda term: ("squares" if len(set(term)) < len(term) else len(term)) == order
    own = [j for j, s_ in enumerate(sources) if s_["kind"] == "term" and of_order(terms[s_["term"]])]
    if all(aliased[j] for j in own):
        continue
    anova.append(dict(kind="squares", **group(own)) if order == "squares" else dict(kind="order", order=order, **group(own)))
"#,
];

const LOOK_ALIKES: &str = r#"

# ---- Look-alikes: for each term fitted, the main effect, square or interaction left out whose column has the
# largest correlation with its own, when that is at least 0.2: part of what the term shows may be the other's.
def centred(term):
    column = [Fraction(product(term, i)) for i in range(n)]
    average = sum(column) / n
    return [v - average for v in column]


fit = result
fitted = [terms[t] for t in fit["model"]]
others = [[a] for a in range(k)] + [[a, c] for a in range(k) for c in range(a, k)]
others = [(term, centred(term)) for term in others if term not in fitted]
others = [(term, column, sum(v * v for v in column)) for term, column in others if any(column)]
look_alikes = []
for t, own in zip(fit["model"], map(centred, fitted)):
    size, most = sum(v * v for v in own), None
    for term, column, other in others:
        cross = sum(a * c for a, c in zip(own, column))
        if most is None or cross * cross / (size * other) > most[1]:
            most = (term, cross * cross / (size * other), cross)
    if most is not None and most[1] >= Fraction(1, 25):
        look_alikes.append({"term": picked[t], "like": most[0], "correlation": math.copysign(root(most[1]), most[2])})
for entry in look_alikes:
    pair = [term_name(term) for term in (candidates[entry["term"]], entry["like"])]
    print(f"{pair[0]} looks like {pair[1]}: r = {entry['correlation']:.3f}")
result = {
    "chosen": picked,
    "start": None if began is None else {key: began[key] for key in ("s", "aicc", "bic")},
    "selection": None if selection is None else {**selection, "steps": steps, "chosen": place},
    "lookAlikes": look_alikes,
    "fit": fit,
}
"#;

/// The Python after the data: the fit's own tools, the selection, the fit and the look-alikes.
fn script() -> String {
    let (tools, fit) = FIT.split_once("# ---- The design matrix").unwrap_or((FIT, ""));
    format!(
        "{tools}{}\n\n# ---- The design matrix{}{LOOK_ALIKES}",
        SELECTION.trim_start_matches('\n'),
        fit.replacen(ORDERS[0], ORDERS[1], 1)
    )
}

/// The run of Analyze screening design: its Python, its meta and the engine's input.
pub fn screening_script(
    worksheet: &Worksheet,
    settings: &ScreeningSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let k = settings.factors.len();
    if !(2..=MOST_FACTORS).contains(&k) {
        return Err(format!("Choose from 2 to {MOST_FACTORS} factors."));
    }
    if !TERM_SETS.contains(&settings.terms.as_str()) || !METHODS.contains(&settings.selection.as_str()) {
        return Err("The terms or the way to choose them is not one StatLab knows.".to_owned());
    }
    if !settings.levels.is_empty() && settings.levels.len() != k {
        return Err("Give each factor's levels, or none.".to_owned());
    }
    let factors: Vec<Factor> = settings
        .factors
        .iter()
        .enumerate()
        .map(|(j, &column)| read_factor(worksheet, column, settings.levels.get(j).copied().flatten(), regional, natural))
        .collect::<Result<_, _>>()?;
    let DesignRows { y, coded, blocks, block_levels, rows } =
        read_design(worksheet, settings.response, &factors, settings.blocks, regional, natural)?;
    // A square is the constant again when its factor was only ever at its two levels.
    let middles: Vec<bool> = coded.iter().map(|codes| codes.iter().any(|v| v.abs() != 1.0)).collect();
    let terms = screening_terms(&settings.terms, &middles);
    if terms.len() > MOST_TERMS {
        return Err(format!(
            "There would be {} terms to choose among; take fewer factors or leave out the interactions to keep them within {MOST_TERMS}.",
            terms.len()
        ));
    }
    let method = settings.selection.as_str();
    let enters = match method {
        "stepwise" => Some(settings.alpha_enter.unwrap_or(0.15)),
        "forward" => Some(settings.alpha_enter.unwrap_or(0.25)),
        _ => None,
    };
    let leaves = match method {
        "stepwise" => Some(settings.alpha_remove.unwrap_or(0.15)),
        "backward" => Some(settings.alpha_remove.unwrap_or(0.1)),
        _ => None,
    };
    let selection = (method != "none")
        .then(|| json!({ "method": method, "alphaEnter": enters, "alphaRemove": leaves, "hierarchical": settings.hierarchical }));
    let response_name = variable_name(worksheet, settings.response);
    let py_alpha = |alpha: Option<f64>| alpha.map_or_else(|| "None".to_owned(), js::number_to_string);
    let selection_python = if selection.is_none() {
        "None".to_owned()
    } else {
        format!(
            "{{\"method\": \"{method}\", \"alphaEnter\": {}, \"alphaRemove\": {}, \"hierarchical\": {}}}",
            py_alpha(enters),
            py_alpha(leaves),
            py_bool(settings.hierarchical)
        )
    };
    let mut code = format!(
        "# Analyze screening design of {response_name}, as computed by StatLab (https://statlab.cc).\n{}# The terms to choose among: each a factor (0 the first), a factor twice for its square, or two factors.\ncandidates = {}\n# How they are chosen (None: every one is fitted). Heredity: a square or interaction only after its factors.\nselection = {selection_python}\ncurvature = False  # the squares take the place of the center points' indicator\nalpha = {}  # the significance level\nrows = [{}]  # each row's place in the worksheet\n",
        design_python(&response_name, &factors, &y, &coded, blocks.as_deref()),
        serde_json::to_string(&terms).unwrap_or_default(),
        js::number_to_string(settings.alpha),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    code.push_str(&script());
    let ranges: Vec<Value> = factors.iter().map(|f| f.range.map_or(Value::Null, |r| json!(r))).collect();
    let meta = json!({
        "response": response_name,
        "factors": factors.iter().zip(letters(k)).zip(&middles).map(|((f, letter), middle)| json!({
            "name": f.name,
            "letter": letter,
            "low": f.low,
            "high": f.high,
            "numeric": f.range.is_some(),
            "middle": middle,
        })).collect::<Vec<_>>(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms,
        "alpha": settings.alpha,
        "curvature": false,
        "residuals": settings.residuals,
        "decimals": data_decimals(values_of(worksheet, settings.response).iter()),
    });
    let input = json!({
        "y": y,
        "factors": coded,
        "ranges": ranges,
        "blocks": blocks,
        "terms": terms,
        "selection": selection,
        "alpha": settings.alpha,
        "rows": rows,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

/// Analyze screening design's result, from the engine's output and the builder's meta.
pub fn read_screening(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::{factorial::term_label, screening as words};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let candidates: Vec<Vec<usize>> = meta["terms"]
        .as_array()?
        .iter()
        .map(|t| t.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|f| f as usize).collect())
        .collect();
    let chosen: Vec<usize> = value["chosen"].as_array()?.iter().filter_map(Value::as_u64).map(|t| t as usize).collect();
    if chosen.iter().any(|&t| t >= candidates.len()) {
        return None;
    }
    // The fit counts the terms chosen from 0.
    let fit = &value["fit"];
    let mut fit_meta = meta.clone();
    fit_meta["terms"] = json!(chosen.iter().map(|&t| candidates[t].clone()).collect::<Vec<_>>());
    let (mut tables, plots) = tables_and_plots(&fit_meta, fit)?;
    // The design's own line: a definitive screening design's runs are not corners.
    *tables.get_mut(1)? = table(
        p("facDesignCaption"),
        &[
            (p("facRuns"), "count"),
            (p("facCenters"), "count"),
            (p("facBlocks"), "count"),
            (p("scrCandidates"), "count"),
            (p("scrChosen"), "count"),
        ],
        vec![vec![fit["n"].clone(), fit["centerPoints"].clone(), fit["blocks"].clone(), json!(candidates.len()), json!(chosen.len())]],
    );
    let step_name = |t: usize| candidates.get(t).map(|term| json!(term_label(&meta, term))).unwrap_or_default();
    if let Some(steps) = steps_table(&value["selection"], &step_name) {
        tables.insert(2, steps);
    }
    let alike = value["lookAlikes"].as_array().cloned().unwrap_or_default();
    if !alike.is_empty() {
        tables.push(table(
            p("scrAlikeCaption"),
            &[(p("regTerm"), "text"), (p("scrAlike"), "text"), (p("scrCorrelation"), "fixed3")],
            alike
                .iter()
                .map(|entry| {
                    let like: Vec<usize> =
                        entry["like"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|f| f as usize).collect();
                    vec![
                        entry["term"].as_u64().map(|t| step_name(t as usize)).unwrap_or_default(),
                        json!(term_label(&meta, &like)),
                        entry["correlation"].clone(),
                    ]
                })
                .collect(),
        ));
    }
    let readings = words::readings(&meta, &fit_meta, &value);
    let (plain, details) = words::screening_story(&meta, &fit_meta, &value);
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(fit) } else { (Vec::new(), Vec::new()) };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.screening.analyze",
        "decimals": meta["decimals"].as_u64().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("scrDesignTerm", "glossaryScrDesign"),
            ("scrHeredityTerm", "glossaryScrHeredity"),
            ("facEffectTerm", "glossaryFacEffect"),
            ("fitStepwiseTerm", "glossaryFitStepwise"),
            ("regRsqTerm", "glossaryRegRsq"),
            ("regResidTerm", "glossaryRegResid"),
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
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts of Analyze factorial design's Python this one builds on are still there.
    #[test]
    fn builds_on_the_factorial_python() {
        assert!(FIT.contains("# ---- The design matrix") && FIT.contains(ORDERS[0]));
    }

    #[test]
    fn squares_need_a_setting_between_the_levels() {
        assert_eq!(
            screening_terms("quadratic", &[true, false, true]),
            [vec![0], vec![1], vec![2], vec![0, 0], vec![2, 2], vec![0, 1], vec![0, 2], vec![1, 2]]
        );
    }
}
