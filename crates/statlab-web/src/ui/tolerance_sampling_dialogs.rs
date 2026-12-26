//! Stat › Quality Tools › Tolerance intervals and Acceptance sampling (P8e): an interval that holds
//! a share of the population, from columns or a summary; and a sampling plan by attributes or by
//! variables, created from the AQL, RQL and the two risks, or plans of the user's own compared.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;

use super::analyses::{hint, initial_columns, numeric_columns, whole_number, words};
use super::means_dialogs::Summary;
use super::power_dialogs::{List, field, read_list, read_one};
use super::remember::{either, given};
use super::tools::{Form, Tool, column_list, empty, radio, radios};

type One = Memo<(Option<f64>, Option<String>)>;

fn single(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn problem_of(memo: Memo<List>) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn percent_ok(value: f64) -> bool {
    (50.0..=99.999).contains(&value)
}

/// Tolerance intervals: columns, or one sample's summary, the coverage, the confidence and the side.
pub(crate) fn tolerance_intervals(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let source = tool
        .start_from(if numeric.is_empty() { "summary" } else { "columns" }, |saved| either(given(saved, "summary"), "summary", "columns"));
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let summary = Summary::new(tool, "summary", 2.0, true);
    let coverage_text = tool.start_scaled("coverage", "95".to_owned(), 100.0);
    let coverage = read_one(tool, coverage_text, percent_ok, dl::tlLevelInvalid);
    let level_text = tool.start_level("confidence");
    let level = read_one(tool, level_text, percent_ok, dl::tlLevelInvalid);
    let interval = tool.start("interval", "two-sided");
    let can_submit = Signal::derive(move || {
        let data = if source.get() == "summary" { summary.ok() } else { !chosen.with(Vec::is_empty) };
        data && coverage.with(|(value, _)| value.is_some()) && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let summarized = source.get_untracked() == "summary";
            tool.run(json!({
                "columns": if summarized { Vec::new() } else { chosen.get_untracked() },
                "summary": if summarized { summary.json() } else { Value::Null },
                "coverage": coverage.get_untracked().0.unwrap_or(95.0) / 100.0,
                "confidence": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "interval": interval.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let data = {
                let numeric = numeric.clone();
                move || {
                    if source.get() == "summary" {
                        return view! {
                            {summary.view(tool, None)}
                            <p class="field__hint">{tool.t(dl::tlSummaryHint)}</p>
                        }
                        .into_any();
                    }
                    if numeric.is_empty() {
                        return empty(tool, dl::analysisNoNumeric);
                    }
                    column_list(
                        tool,
                        words(tool, dl::meansSamples),
                        numeric.clone(),
                        chosen,
                        hint(tool, dl::tlSamplesHint),
                        Signal::stored(false),
                    )
                }
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::tlData)}</legend>
                    {radio(tool, "tl-data", "columns", dl::meansColumns, source)}
                    {radio(tool, "tl-data", "summary", dl::meansSummarized, source)}
                </fieldset>
                {data}
                {field(tool, dl::tiCoverage, coverage_text, single(coverage), None)}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
                {radios(tool, "tl-interval", dl::tiInterval, &[("two-sided", dl::tlTwoSided), ("lower", dl::tlLower), ("upper", dl::tlUpper)], interval)}
            }
            .into_any()
        }),
    }
}

/// Acceptance sampling: attributes or variables, a plan created or plans compared.
pub(crate) fn acceptance_sampling(tool: Tool) -> Form {
    let kind = tool.start("kind", "attributes");
    let mode = tool.start("mode", "create");
    let distribution = tool.start("distribution", "binomial");
    let sigma = tool.start("sigma", "unknown");
    let aql_text = tool.start_scaled("aql", "1".to_owned(), 100.0);
    let rql_text = tool.start_scaled("rql", "5".to_owned(), 100.0);
    let level_ok = |value: f64| (0.0001..=99.9).contains(&value);
    let aql = read_one(tool, aql_text, level_ok, dl::asLevelInvalid);
    let rql = read_one(tool, rql_text, level_ok, dl::asLevelInvalid);
    let order = Memo::new(move |_| match (aql.get().0, rql.get().0) {
        (Some(aql), Some(rql)) if aql >= rql => Some(tool.t(dl::asLevelsOrder)().to_owned()),
        _ => None,
    });
    let risk_ok = |value: f64| value > 0.0 && value < 0.5;
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let beta_text = tool.start("beta", "0.1".to_owned());
    let alpha = read_one(tool, alpha_text, risk_ok, dl::asRiskInvalid);
    let beta = read_one(tool, beta_text, risk_ok, dl::asRiskInvalid);
    let lot_text = tool.start("lot", String::new());
    let lot = Memo::new(move |_| {
        lot_text.with(|text| {
            if trim(text).is_empty() {
                return (None, None);
            }
            match whole_number(text, 2.0) {
                Some(value) if value <= 1e7 => (Some(value), None),
                _ => (None, Some(tool.t(dl::asLotInvalid)().to_owned())),
            }
        })
    });
    let attributes = Signal::derive(move || kind.get() == "attributes");
    let lot_problem = Signal::derive(move || {
        lot.with(|(_, problem)| problem.clone()).or_else(|| {
            (attributes.get() && distribution.get() == "hypergeometric" && lot.with(|(value, _)| value.is_none()))
                .then(|| tool.t(dl::asLotNeeded)().to_owned())
        })
    });
    let sizes_text = tool.start("sizes", String::new());
    let sizes = read_list(tool, sizes_text, |value| value.fract() == 0.0 && (1.0..=1e9).contains(&value), dl::asSizeInvalid);
    let acceptance_text = tool.start("acceptance", String::new());
    let acceptance = read_list(tool, acceptance_text, |value| (0.0..=1e9).contains(&value), dl::asCriticalInvalid);
    // What the lists must also keep: as many acceptance numbers as sizes, whole and below their size
    // by attributes, sizes of 2 or more by variables, and sizes within the lot.
    let compare_problem = Signal::derive(move || {
        if mode.get() != "compare" {
            return None;
        }
        let (Some(sizes), Some(numbers)) = (sizes.get().0, acceptance.get().0) else { return None };
        let lot = lot.get().0.unwrap_or(f64::INFINITY);
        let bad = sizes.len() != numbers.len()
            || sizes.iter().zip(&numbers).any(|(&n, &c)| if attributes.get() { c.fract() != 0.0 || c >= n || n > lot } else { n < 2.0 });
        bad.then(|| tool.t(if attributes.get() { dl::asAcceptanceInvalid } else { dl::asCriticalInvalid })().to_owned())
    });
    let can_submit = Signal::derive(move || {
        let has = |memo: One| memo.with(|(value, _)| value.is_some());
        let lists = mode.get() != "compare"
            || (sizes.with(|(values, _)| values.is_some())
                && acceptance.with(|(values, _)| values.is_some())
                && compare_problem.get().is_none());
        has(aql) && has(rql) && order.get().is_none() && has(alpha) && has(beta) && lot_problem.get().is_none() && lists
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let compare = mode.get_untracked() == "compare";
            let list = |memo: Memo<List>| if compare { memo.get_untracked().0.unwrap_or_default() } else { Vec::new() };
            tool.run(json!({
                "kind": kind.get_untracked(),
                "mode": mode.get_untracked(),
                "distribution": distribution.get_untracked(),
                "sigma": sigma.get_untracked(),
                "aql": aql.get_untracked().0.unwrap_or(1.0) / 100.0,
                "rql": rql.get_untracked().0.unwrap_or(5.0) / 100.0,
                "alpha": alpha.get_untracked().0,
                "beta": beta.get_untracked().0,
                "lot": if kind.get_untracked() == "attributes" { lot.get_untracked().0 } else { None },
                "sizes": list(sizes),
                "acceptance": list(acceptance),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let by_kind = move || {
                if attributes.get() {
                    radios(
                        tool,
                        "as-distribution",
                        dl::asDistribution,
                        &[("binomial", dl::asDistBinomial), ("hypergeometric", dl::asDistHyper), ("poisson", dl::asDistPoisson)],
                        distribution,
                    )
                } else {
                    radios(tool, "as-sigma", dl::asSigma, &[("unknown", dl::asSigmaUnknown), ("known", dl::asSigmaKnown)], sigma)
                }
            };
            let aql_problem = Signal::derive(move || aql.with(|(_, problem)| problem.clone()).or_else(|| order.get()));
            let plans = move || {
                (mode.get() == "compare").then(|| {
                    let numbers_problem = Signal::derive(move || problem_of(acceptance).get().or_else(|| compare_problem.get()));
                    view! {
                        {field(tool, dl::asSizes, sizes_text, problem_of(sizes), Some(dl::asSizesHint))}
                        {move || field(tool, if attributes.get() { dl::asAcceptance } else { dl::asCritical }, acceptance_text, numbers_problem, Some(dl::asAcceptanceHint))}
                    }
                })
            };
            view! {
                {radios(tool, "as-kind", dl::asKind, &[("attributes", dl::asKindAttributes), ("variables", dl::asKindVariables)], kind)}
                {by_kind}
                {field(tool, dl::asAql, aql_text, aql_problem, Some(dl::asLevelsHint))}
                {field(tool, dl::asRql, rql_text, single(rql), None)}
                {field(tool, dl::asAlpha, alpha_text, single(alpha), None)}
                {field(tool, dl::asBeta, beta_text, single(beta), None)}
                {move || attributes.get().then(|| field(tool, dl::asLot, lot_text, lot_problem, Some(dl::asLotHint)))}
                {radios(tool, "as-mode", dl::asMode, &[("create", dl::asModeCreate), ("compare", dl::asModeCompare)], mode)}
                {plans}
            }
            .into_any()
        }),
    }
}
