//! Stat › Reliability/Survival › Distribution analysis (P11): what to learn from a life test (how
//! long units last by one distribution, which distribution fits best, the share still running with
//! none assumed, or what each way of failing does), its columns, how the units still running are
//! told apart, and the method, percents, times and level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_data::settings::{LIFE_DISTRIBUTIONS, life_assumes, life_threshold};
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::life_distribution::status_words;
use statlab_report::views::capitalized;
use statlab_report::views::plain::life_distribution as life;

use super::analyses::{
    group_count, hint, initial_columns, labelled_group_select, number, numeric_columns, other_columns, whole_number, words,
};
use super::power_dialogs::{List, field, read_list, read_one};
use super::sheet::natural_order;
use super::tools::{Form, Tool, boxed, choice, column_choice, empty, marked, pick, radios, text_box};

/// The most groups, and the most ways to fail, the engine takes.
const MOST_GROUPS: usize = 12;

type One = Memo<(Option<f64>, Option<String>)>;

fn level_ok(value: f64) -> bool {
    (50.0..=99.99).contains(&value)
}

/// A number that may be left out: none when empty, or why it cannot be used.
fn optional(tool: Tool, text: RwSignal<String>, check: fn(f64) -> bool, problem: Localized) -> One {
    Memo::new(move |_| {
        text.with(|text| match (trim(text).is_empty(), number(tool, trim(text))) {
            (true, _) => (None, None),
            (_, Some(value)) if check(value) => (Some(value), None),
            _ => (None, Some(problem.get(tool.lang.get()).to_owned())),
        })
    })
}

fn problem(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

/// Distribution analysis of life data.
pub(crate) fn distribution(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let analysis = tool.start("analysis", "fit");
    let time = tool.start("time", initial_columns(&numeric, tool).first().map_or(-1, |&c| c as i64));
    let end = tool.start("end", -1_i64);
    let followed = tool.start_from("exact", |saved| super::remember::either(super::remember::given(saved, "end"), "looks", "exact"));
    let status = tool.start("status", -1_i64);
    let censored = tool.start("censored", String::new());
    let stop_time_text = tool.start("stopTime", String::new());
    let stop_failures_text = tool.start("stopFailures", String::new());
    let frequencies = tool.start("frequencies", -1_i64);
    let group = tool.start("group", -1_i64);
    let mode = tool.start("mode", -1_i64);
    let family = tool.start("distribution", "weibull");
    let families: Vec<(&'static str, RwSignal<bool>)> = LIFE_DISTRIBUTIONS
        .iter()
        .map(|&id| {
            let usual = matches!(id, "weibull" | "lognormal" | "exponential" | "loglogistic");
            let listed = move |saved: &Value| Some(saved.get("distributions")?.as_array()?.iter().any(|each| each == id));
            (id, tool.start_from(usual, listed))
        })
        .collect();
    let method = tool.start("method", "ml");
    let assumed_text = tool.start("assumed", String::new());
    let positions = tool.start("positions", "median");
    let estimate = tool.start("estimate", "kaplan-meier");
    let cuts_text = tool.start("cuts", String::new());
    let percents_text = tool.start("percents", "1; 5; 10; 25; 50; 75; 90".to_owned());
    let times_text = tool.start("times", String::new());
    let confidence_text = tool.start_level("confidence");

    let looks = Memo::new(move |_| followed.get() == "looks");
    let modes = Memo::new(move |_| analysis.get() == "modes");
    let confidence = read_one(tool, confidence_text, level_ok, dl::lddLevelInvalid);
    let stop_time = optional(tool, stop_time_text, f64::is_finite, dl::capNumberInvalid);
    let stop_failures = Memo::new(move |_| {
        let bad = || (None, Some(dl::lddStopFailuresInvalid.get(tool.lang.get()).to_owned()));
        stop_failures_text.with(|text| match trim(text).is_empty() {
            true => (None, None),
            false => whole_number(text, 1.0).filter(|&n| n <= 50_000.0).map_or_else(bad, |n| (Some(n), None)),
        })
    });
    let assumed = optional(tool, assumed_text, |v| (0.001..=1000.0).contains(&v), dl::lddAssumedInvalid);
    let cuts = read_list(tool, cuts_text, |v| v >= 0.0 && v.is_finite(), dl::lddCutsInvalid);
    let percents = read_list(tool, percents_text, |v| (0.0001..=99.9999).contains(&v), dl::lddPercentsInvalid);
    let times = read_list(tool, times_text, f64::is_finite, dl::capNumberInvalid);
    // What the analysis takes of the choices that belong to only some of them.
    let assumes = Memo::new(move |_| analysis.get() == "fit" && life_assumes(family.get()));
    let actuarial = Memo::new(move |_| analysis.get() == "survival" && estimate.get() == "actuarial");
    let exact = Memo::new(move |_| !looks.get() || modes.get());

    // The words of the status column, and those StatLab takes for still running.
    let told = Memo::new(move |_| {
        let column = status.get();
        let same = modes.get() && column == mode.get();
        usize::try_from(column).ok().map(|k| status_words(&tool.worksheet().worksheet, k, same, &natural_order()))
    });
    let place = RwSignal::new(0_usize);
    let word = censored.get_untracked();
    let found = told.with_untracked(|told| told.as_ref().and_then(|(words, _)| words.iter().position(|each| *each == word)));
    place.set(found.map_or(0, |at| at + 1));
    Effect::new(move |previous: Option<i64>| {
        let column = status.get();
        if previous.is_some_and(|previous| previous != column) {
            place.set(0);
        }
        column
    });
    let chosen = Memo::new(move |_| {
        let at = place.get().checked_sub(1)?;
        told.with(|told| told.as_ref().and_then(|(words, _)| words.get(at).cloned()))
    });
    let unsure = Memo::new(move |_| exact.get() && chosen.get().is_none() && told.with(|told| matches!(told, Some((_, None)))));

    let mode_count = Memo::new(move |_| group_count(&tool.worksheet().worksheet, mode.get()));
    let same_column = Memo::new(move |_| {
        let mut used = vec![time.get(), frequencies.get(), group.get()];
        if modes.get() {
            used.push(mode.get());
        }
        if !exact.get() {
            used.push(end.get());
        } else if !modes.get() || status.get() != mode.get() {
            used.push(status.get());
        }
        used.retain(|&column| column >= 0);
        used.iter().enumerate().any(|(i, column)| used[..i].contains(column))
    });
    let ticked = {
        let families = families.clone();
        Memo::new(move |_| families.iter().filter(|(_, on)| on.get()).map(|(id, _)| *id).collect::<Vec<_>>())
    };
    let can_submit = Signal::derive(move || {
        let list = |list: Memo<List>| list.with(|(_, problem)| problem.is_none());
        let one = |one: One| one.with(|(_, problem)| problem.is_none());
        time.get() >= 0
            && (exact.get() || end.get() >= 0)
            && !same_column.get()
            && !unsure.get()
            && (!exact.get() || (one(stop_time) && one(stop_failures)))
            && group_count(&tool.worksheet().worksheet, group.get()) <= MOST_GROUPS
            && (!modes.get() || (mode.get() >= 0 && mode_count.get() <= MOST_GROUPS + 1))
            && (analysis.get() != "compare" || ticked.with(|ticked| !ticked.is_empty()))
            && (!assumes.get() || one(assumed))
            && (!actuarial.get() || list(cuts))
            && list(percents)
            && list(times)
            && confidence.with(|(value, _)| value.is_some())
    });

    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let kind = analysis.get_untracked();
            let exact = exact.get_untracked();
            let when = |on: bool, column: RwSignal<i64>| if on { column.get_untracked() } else { -1 };
            let one = |on: bool, value: One| if on { json!(value.get_untracked().0) } else { Value::Null };
            let list = |value: Memo<List>| json!(value.get_untracked().0.unwrap_or_default());
            let status_given = exact && status.get_untracked() >= 0;
            let chosen_families = ticked.get_untracked();
            // The families with a threshold are not for the ways to fail.
            let family = family.get_untracked();
            let family = if kind == "modes" && life_threshold(family) { "weibull" } else { family };
            tool.run(json!({
                "time": time.get_untracked(),
                "end": when(!exact, end),
                "status": when(exact, status),
                "censored": if status_given { json!(chosen.get_untracked()) } else { Value::Null },
                "stopTime": one(exact, stop_time),
                "stopFailures": one(exact, stop_failures),
                "frequencies": when(true, frequencies),
                "group": when(true, group),
                "mode": when(kind == "modes", mode),
                "analysis": kind,
                "distribution": family,
                "distributions": if chosen_families.is_empty() { vec!["weibull"] } else { chosen_families },
                "method": method.get_untracked(),
                "assumed": one(assumes.get_untracked(), assumed),
                "positions": positions.get_untracked(),
                "estimate": estimate.get_untracked(),
                "cuts": list(cuts),
                "percents": list(percents),
                "times": list(times),
                "confidence": confidence.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(numeric.clone());
            let any_column = Signal::derive(move || other_columns(tool, &[time.get()]));
            let numbers = {
                let numeric = numeric.clone();
                Signal::derive(move || numeric.iter().copied().filter(|&k| k as i64 != time.get()).collect::<Vec<_>>())
            };
            let time_words = move || tool.t(if exact.get() { dl::lddTime } else { dl::lddSeen })().to_owned();
            let time_hint = move || tool.t(if exact.get() { dl::lddTimeHint } else { dl::lddSeenHint })().to_owned();
            let status_hint = move || tool.t(dl::lddStatusHint)().to_owned();
            let word_options = move || {
                let mut options = vec![(0, tool.t(dl::lddWordTell)().to_owned())];
                told.with(|told| {
                    if let Some((words, _)) = told {
                        options.extend(words.iter().cloned().enumerate().map(|(i, word)| (i + 1, word)));
                    }
                });
                options
            };
            let word_hint = move || {
                if chosen.get().is_some() {
                    return None;
                }
                Some(told.with(|told| match told {
                    Some((_, Some(words))) if words.is_empty() => tool.t(dl::lddWordNone)().to_owned(),
                    Some((_, Some(words))) => tool.say(dl::lddWordTold, &[("words", &words.join(", "))]),
                    _ => tool.t(dl::lddWordUnsure)().to_owned(),
                }))
            };
            let how_still_running = move || {
                let word = move || (status.get() >= 0).then(|| pick(tool, words(tool, dl::lddWord), word_options, place, word_hint));
                view! {
                    {column_choice(tool, words(tool, dl::lddStatus), any_column, status.into(), move |c| status.set(c), true, Some(Box::new(status_hint)))}
                    {word}
                    {field(tool, dl::lddStopTime, stop_time_text, problem(stop_time), Some(dl::lddStopTimeHint))}
                    {field(tool, dl::lddStopFailures, stop_failures_text, problem(stop_failures), Some(dl::lddStopFailuresHint))}
                }
            };
            let followed_by = move || {
                (!modes.get())
                    .then(|| radios(tool, "ldd-followed", dl::lddFollowed, &[("exact", dl::lddExact), ("looks", dl::lddLooks)], followed))
            };
            let censoring = move || {
                if exact.get() {
                    how_still_running().into_any()
                } else {
                    column_choice(tool, words(tool, dl::lddEnd), numbers, end.into(), move |c| end.set(c), true, hint(tool, dl::lddEndHint))
                }
            };
            let what_failed = move || {
                modes.get().then(|| {
                    let mode_hint = move || {
                        let count = mode_count.get();
                        if count > MOST_GROUPS + 1 {
                            let name = super::analyses::variable_name(tool, mode.get());
                            let values = [("name", name.as_str()), ("count", &count.to_string()), ("max", &MOST_GROUPS.to_string())];
                            tool.say(dl::graphTooManyGroups, &values)
                        } else {
                            tool.t(dl::lddModeHint)().to_owned()
                        }
                    };
                    column_choice(
                        tool,
                        words(tool, dl::lddMode),
                        any_column,
                        mode.into(),
                        move |c| mode.set(c),
                        true,
                        Some(Box::new(mode_hint)),
                    )
                })
            };
            let ticks = families.clone();
            let distributions = move || match analysis.get() {
                "survival" => None,
                "compare" => {
                    let boxes =
                        ticks.iter().map(|&(id, on)| boxed(move || capitalized(tool.t(life::family_words(id))()), on)).collect_view();
                    let none = move || {
                        ticked.with(Vec::is_empty).then(|| {
                            view! { <span class="field field--error"><span class="field__hint">{tool.t(dl::lddDistributionsNone)}</span></span> }
                        })
                    };
                    Some(
                        view! {
                            <fieldset class="field field--radios">
                                <legend class="field__label">{tool.t(dl::lddDistributions)}</legend>
                                {boxes}
                                {none}
                            </fieldset>
                        }
                        .into_any(),
                    )
                }
                kind => {
                    let options = move || {
                        let known = LIFE_DISTRIBUTIONS.iter().filter(|id| kind == "fit" || !life_threshold(id));
                        known.map(|&id| (id, life::family_words(id))).collect::<Vec<_>>()
                    };
                    let shown = Signal::derive(move || {
                        let chosen = family.get();
                        if kind != "fit" && life_threshold(chosen) { "weibull" } else { chosen }
                    });
                    let note = move || Some(tool.t(dl::lddDistributionHint)().to_owned());
                    Some(choice(tool, dl::lddDistribution, options, shown, move |id| family.set(id), note))
                }
            };
            let assuming = move || {
                assumes.get().then(|| {
                    let label = if family.get() == "weibull" { dl::lddAssumed } else { dl::lddAssumedScale };
                    field(tool, label, assumed_text, problem(assumed), Some(dl::lddAssumedHint))
                })
            };
            let methods = move || {
                if analysis.get() == "survival" {
                    let by = [("kaplan-meier", dl::lddEstimateKm), ("actuarial", dl::lddEstimateLife)];
                    let ends = move || {
                        actuarial.get().then(|| {
                            let bad = Signal::derive(move || cuts.with(|(_, problem)| problem.clone()));
                            field(tool, dl::lddCuts, cuts_text, bad, Some(dl::lddCutsHint))
                        })
                    };
                    return view! {
                        {radios(tool, "ldd-estimate", dl::lddEstimate, &by, estimate)}
                        {ends}
                    }
                    .into_any();
                }
                let points = move || {
                    vec![
                        ("median", dl::lddMedianRank),
                        ("herd-johnson", dl::lddHerdJohnson),
                        ("modified-km", dl::lddModifiedKm),
                        ("km", dl::lddKm),
                    ]
                };
                view! {
                    {radios(tool, "ldd-method", dl::lddMethod, &[("ml", dl::lddMl), ("ls", dl::lddLs)], method)}
                    {choice(tool, dl::lddPositions, points, positions.into(), move |id| positions.set(id), || None)}
                }
                .into_any()
            };
            let questions = [("fit", dl::lddFit), ("compare", dl::lddCompare), ("survival", dl::lddSurvival), ("modes", dl::lddModes)];
            let list_problem = |list: Memo<List>| Signal::derive(move || list.with(|(_, problem)| problem.clone()));
            let same_note = move || {
                same_column.get().then(|| {
                    view! { <div class="field field--error"><span class="field__hint">{tool.t(dl::lddSame)}</span></div> }
                })
            };
            let times_bad = list_problem(times);
            let times_box = text_box(
                tool,
                words(tool, dl::lddTimes),
                times_text,
                move || times_bad.get().or_else(|| Some(tool.t(dl::lddTimesHint)().to_owned())),
                Signal::derive(move || times_bad.with(Option::is_some)),
                marked(false, Signal::derive(move || times_bad.with(Option::is_some))),
                Some("decimal"),
            );
            view! {
                {radios(tool, "ldd-analysis", dl::lddQuestion, &questions, analysis)}
                {column_choice(tool, time_words, columns, time.into(), move |c| time.set(c), false, Some(Box::new(time_hint)))}
                {what_failed}
                {followed_by}
                {censoring}
                <p class="field__hint">{tool.t(dl::lddNote)}</p>
                {column_choice(tool, words(tool, dl::lddFrequencies), numbers, frequencies.into(), move |c| frequencies.set(c), true, hint(tool, dl::lddFrequenciesHint))}
                {labelled_group_select(tool, dl::lddGroup, move || vec![time.get()], group, MOST_GROUPS, move || tool.t(dl::lddGroupHint)().to_owned())}
                {same_note}
                {distributions}
                {assuming}
                {methods}
                {times_box}
                {field(tool, dl::lddPercents, percents_text, list_problem(percents), None)}
                {field(tool, dl::meansLevelField, confidence_text, problem(confidence), None)}
            }
            .into_any()
        }),
    }
}
