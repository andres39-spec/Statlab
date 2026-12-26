//! Stat › Power and Sample Size › Sample size for estimation and Sample size for tolerance
//! intervals: margins of error or sample sizes (maximum percentages or sample sizes), each a list
//! of numbers separated by spaces, and StatLab works out the other.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::power_dialogs::{List, field, read_list, read_one};
use super::tools::{Form, Tool, check, choice, radios};

type One = Memo<(Option<f64>, Option<String>)>;

fn positive(value: f64) -> bool {
    value > 0.0 && value.is_finite()
}

fn level_ok(value: f64) -> bool {
    (1.0..=99.99).contains(&value)
}

/// The note above the two lists, marked when not exactly one of them is filled in.
fn either(tool: Tool, words: Localized, given: Signal<usize>) -> impl IntoView {
    move || {
        let wrong = given.get() != 1;
        view! {
            <p class=if wrong { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                {tool.t(words)}
            </p>
        }
    }
}

fn problem_of(memo: Memo<List>) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn single(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

pub(crate) fn estimation(tool: Tool) -> Form {
    let parameter = tool.start("parameter", "mean");
    let planning_text = tool.start("planning", String::new());
    let planning = Memo::new(move |_| {
        let proportion = parameter.get() == "proportion";
        planning_text.with(|text| {
            let lang = tool.lang.get();
            match super::analyses::number(tool, statlab_data::js::trim(text)) {
                Some(value) if proportion && value > 0.0 && value < 1.0 => (Some(value), None),
                Some(value) if !proportion && positive(value) => (Some(value), None),
                Some(_) if proportion => (None, Some(dl::ssProportionInvalid.get(lang).to_owned())),
                Some(_) => (None, Some(dl::basicPositiveInvalid.get(lang).to_owned())),
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
            }
        })
    });
    let known = tool.start("known", false);
    let length_text = tool.start("length", "1".to_owned());
    let length = read_one(tool, length_text, positive, dl::basicPositiveInvalid);
    let margins_text = tool.start("margins", String::new());
    let margins = read_list(tool, margins_text, positive, dl::ssMarginInvalid);
    let sizes_text = tool.start("sizes", String::new());
    let least = Memo::new(move |_| match parameter.get() {
        "mean" if !known.get() => 2.0,
        "stdev" | "variance" => 2.0,
        _ => 1.0,
    });
    let sizes = read_list(tool, sizes_text, move |value| value.fract() == 0.0 && value >= least.get() && value <= 1e9, dl::pwSizeInvalid2);
    let interval = tool.start("interval", "two-sided");
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, level_ok, dl::ssLevelInvalid);

    let given = Signal::derive(move || [margins, sizes].iter().filter(|list| list.with(|(values, _)| values.is_some())).count());
    let can_submit = Signal::derive(move || {
        let has = |memo: One| memo.with(|(value, _)| value.is_some());
        given.get() == 1
            && [margins, sizes].iter().all(|list| list.with(|(_, problem)| problem.is_none()))
            && has(planning)
            && has(level)
            && (parameter.get() != "rate" || has(length))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let list = |memo: Memo<List>| memo.get_untracked().0.unwrap_or_default();
            let one = |memo: One| memo.get_untracked().0;
            let rate = parameter.get_untracked() == "rate";
            tool.run(json!({
                "parameter": parameter.get_untracked(),
                "planning": one(planning),
                "known": parameter.get_untracked() == "mean" && known.get_untracked(),
                "length": if rate { one(length) } else { Some(1.0) },
                "margins": list(margins),
                "sizes": list(sizes),
                "interval": interval.get_untracked(),
                "level": one(level),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            let parameters = || {
                vec![
                    ("mean", dl::ssMean),
                    ("proportion", dl::ssProportion),
                    ("rate", dl::ssRate),
                    ("stdev", dl::ssStdev),
                    ("variance", dl::ssVariance),
                ]
            };
            let planning_field = move || {
                let label = match parameter.get() {
                    "proportion" => dl::ssPlanningProportion,
                    "rate" => dl::ssPlanningRate,
                    "variance" => dl::ssPlanningVariance,
                    _ => dl::ssPlanningSigma,
                };
                field(tool, label, planning_text, single(planning), Some(dl::ssPlanningHint))
            };
            let extra = move || match parameter.get() {
                "mean" => Some(check(tool, dl::ssKnown, known)),
                "rate" => Some(field(tool, dl::ssLength, length_text, single(length), Some(dl::ssLengthHint))),
                _ => None,
            };
            let sizes_field = move || {
                field(tool, if parameter.get() == "rate" { dl::ssUnitsField } else { dl::pwSizes }, sizes_text, problem_of(sizes), None)
            };
            let intervals = || vec![("two-sided", dl::ssTwoSided), ("lower", dl::ssLowerBound), ("upper", dl::ssUpperBound)];
            view! {
                {choice(tool, dl::ssParameter, parameters, parameter.into(), move |chosen| parameter.set(chosen), || None)}
                {planning_field}
                {extra}
                {either(tool, dl::ssEitherList, given)}
                {field(tool, dl::ssMargins, margins_text, problem_of(margins), Some(dl::ssMarginsHint))}
                {sizes_field}
                {choice(tool, dl::ssInterval, intervals, interval.into(), move |chosen| interval.set(chosen), || None)}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn tolerance_intervals(tool: Tool) -> Form {
    let coverage_text = tool.start("coverage", "95".to_owned());
    let coverage = read_one(tool, coverage_text, |value| value > 0.0 && value < 100.0, dl::tiCoverageInvalid);
    let targets_text = tool.start("targets", String::new());
    let targets = read_list(
        tool,
        targets_text,
        move |value| coverage.with(|(minimum, _)| minimum.is_none_or(|minimum| value > minimum) && value < 100.0),
        dl::tiTargetInvalid,
    );
    let sizes_text = tool.start("sizes", String::new());
    let sizes = read_list(tool, sizes_text, |value| value.fract() == 0.0 && (2.0..=1e7).contains(&value), dl::tiSizeInvalid);
    let interval = tool.start("interval", "two-sided");
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, level_ok, dl::ssLevelInvalid);
    let chance_text = tool.start("probability", "0.05".to_owned());
    let chance = Memo::new(move |_| {
        let confidence = level.with(|(level, _)| level.unwrap_or(100.0)) / 100.0;
        chance_text.with(|text| {
            let lang = tool.lang.get();
            match super::analyses::number(tool, statlab_data::js::trim(text)) {
                Some(value) if value > 0.0 && value < confidence => (Some(value), None),
                Some(_) => (None, Some(dl::tiChanceInvalid.get(lang).to_owned())),
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
            }
        })
    });

    let given = Signal::derive(move || [targets, sizes].iter().filter(|list| list.with(|(values, _)| values.is_some())).count());
    let can_submit = Signal::derive(move || {
        let has = |memo: One| memo.with(|(value, _)| value.is_some());
        given.get() == 1
            && [targets, sizes].iter().all(|list| list.with(|(_, problem)| problem.is_none()))
            && has(coverage)
            && has(level)
            && has(chance)
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let list = |memo: Memo<List>| memo.get_untracked().0.unwrap_or_default();
            let one = |memo: One| memo.get_untracked().0;
            tool.run(json!({
                "coverage": one(coverage),
                "targets": list(targets),
                "sizes": list(sizes),
                "interval": interval.get_untracked(),
                "level": one(level),
                "probability": one(chance),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            view! {
                {field(tool, dl::tiCoverage, coverage_text, single(coverage), None)}
                {either(tool, dl::tiEitherList, given)}
                {field(tool, dl::tiTargets, targets_text, problem_of(targets), Some(dl::tiTargetsHint))}
                {field(tool, dl::pwSizes, sizes_text, problem_of(sizes), None)}
                {radios(tool, "tolerance-interval", dl::tiInterval, &[("two-sided", dl::tiTwoSided), ("one-sided", dl::tiOneSided)], interval)}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
                {field(tool, dl::tiChance, chance_text, single(chance), None)}
            }
            .into_any()
        }),
    }
}
