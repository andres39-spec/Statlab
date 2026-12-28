//! Stat › Predictive Analytics › Automated model comparison (P12): the response, the predictors, the
//! models compared with guessing, the folds they are judged on and how sure to be that two differ.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::gradient_boosting::{MOST_CLASSES, MOST_LEVELS, MOST_PREDICTORS};
use statlab_report::scripts::model_comparison::CANDIDATES;

use super::analyses::{group_count, initial_columns, numeric_columns, words};
use super::association_dialogs::{Read, field_of, read};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios, text_box};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

fn whole(value: f64, low: f64, high: f64) -> bool {
    value.fract() == 0.0 && (low..=high).contains(&value)
}

/// A kind of model's words, in the order of `CANDIDATES`.
fn kind_words(kind: &str) -> Localized {
    match kind {
        "linear" => dl::cmpLinear,
        "interactions" => dl::cmpInteractions,
        "quadratic" => dl::cmpQuadratic,
        "tree" => dl::cmpTree,
        "forest" => dl::cmpForest,
        _ => dl::cmpBoosting,
    }
}

/// Automated model comparison: the models a response in numbers or classes is predicted by.
pub(crate) fn model_comparison(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest the continuous predictors.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let classes = tool.start("classes", false);
    let event = tool.start("event", String::new());
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let groups = tool.start("groups", -1_i64);
    let candidates = tool.start("candidates", CANDIDATES.to_vec());
    let measure = tool.start("measure", "loss");
    let folds_text = tool.start("folds", "10".to_owned());
    let folds = read(tool, folds_text, |v| whole(v, 3.0, 20.0), dl::cmpFoldsInvalid);
    let alpha_text = tool.start("alpha", tool.number_words(0.05));
    let alpha = read(tool, alpha_text, |v| (0.0001..=0.4).contains(&v), dl::cmpAlphaInvalid);
    let seed_text = tool.start("seed", "1".to_owned());
    let seed = read(tool, seed_text, |v| whole(v, 0.0, 4_294_967_295.0), dl::cmpSeedInvalid);

    // A response in text always names classes; one in numbers does when the box is ticked.
    let numeric = Signal::derive({
        let usable = usable.clone();
        move || usize::try_from(response.get()).is_ok_and(|column| usable.contains(&column))
    });
    let by_class = Signal::derive(move || response.get() >= 0 && (!numeric.get() || classes.get()));
    let count = Memo::new(move |_| if by_class.get() { group_count(&tool.worksheet().worksheet, response.get()) } else { 0 });
    let response_problem = Memo::new(move |_| by_class.get() && !(2..=MOST_CLASSES).contains(&count.get()));
    // A categorical predictor with too many levels: its name and how many it has.
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        categorical.with(|chosen| {
            chosen.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let predictors = Signal::derive(move || continuous.with(Vec::len) + categorical.with(Vec::len));
    let wrong_count = Signal::derive(move || !(1..=MOST_PREDICTORS).contains(&predictors.get()));
    let none_chosen = Signal::derive(move || candidates.with(Vec::is_empty));
    let has = |field: Memo<Read>| field.with(|(value, _)| value.is_some());
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !response_problem.get()
            && !wrong_count.get()
            && too_many.get().is_none()
            && !none_chosen.get()
            && [folds, alpha, seed].into_iter().all(has)
    });
    // A column chosen as the response leaves the other lists.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let column = chosen as usize;
            continuous.update(|picked| picked.retain(|&other| other != column));
            categorical.update(|picked| picked.retain(|&other| other != column));
            if groups.get_untracked() == chosen {
                groups.set(-1);
            }
        }
    });
    // A column chosen as a predictor is no longer the groups'.
    Effect::new(move |_| {
        let chosen = groups.get();
        let taken = |column: usize| continuous.with(|all| all.contains(&column)) || categorical.with(|all| all.contains(&column));
        if usize::try_from(chosen).is_ok_and(taken) {
            groups.set(-1);
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let number = |field: Memo<Read>, usual: f64| field.get_untracked().0.unwrap_or(usual);
            let by_class = by_class.get_untracked();
            let named = event.get_untracked().trim().to_owned();
            tool.run(json!({
                "response": response.get_untracked(),
                "classes": numeric.get_untracked() && classes.get_untracked(),
                "event": if by_class && count.get_untracked() == 2 && !named.is_empty() { json!(named) } else { json!(null) },
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "groups": groups.get_untracked(),
                "candidates": candidates.get_untracked(),
                "measure": if by_class { measure.get_untracked() } else { "loss" },
                "folds": number(folds, 10.0),
                "alpha": number(alpha, 0.05),
                "seed": number(seed, 1.0),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if all.len() < 2 {
                return empty(tool, dl::cmpNoColumns);
            }
            let responses = Signal::stored(all.clone());
            // The columns a list may take: those neither the response nor in the lists before it.
            let free = move |from: Vec<usize>, taken: Vec<RwSignal<Vec<usize>>>| {
                Signal::derive(move || {
                    let response = response.get();
                    from.iter()
                        .copied()
                        .filter(|&index| index as i64 != response && !taken.iter().any(|list| list.with(|list| list.contains(&index))))
                        .collect::<Vec<_>>()
                })
            };
            let continuous_columns = free(usable.clone(), vec![categorical]);
            let categorical_columns = free(all.clone(), vec![continuous]);
            let group_columns = free(all.clone(), vec![continuous, categorical]);
            let response_hint: Hint = Some(Box::new(move || {
                if response_problem.get() {
                    tool.say(dl::boostClassesCount, &[("count", &count.get().to_string()), ("max", &MOST_CLASSES.to_string())])
                } else {
                    tool.t(dl::boostResponseHint)().to_owned()
                }
            }));
            let continuous_hint: Hint = Some(Box::new(move || {
                let text = match predictors.get() {
                    0 => dl::frNoPredictor,
                    k if k > MOST_PREDICTORS => dl::boostTooManyPredictors,
                    _ => dl::frContinuousHint,
                };
                tool.t(text)().to_owned()
            }));
            let categorical_hint: Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::cmpCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let never = Signal::derive(|| false);
            let groups_hint: Hint = Some(Box::new(move || tool.t(dl::boostGroupsHint)().to_owned()));
            let kinds = CANDIDATES
                .iter()
                .map(|&kind| {
                    let on = move || candidates.with(|chosen| chosen.contains(&kind));
                    let set = move |event| {
                        let ticked = event_target_checked(&event);
                        candidates.update(|chosen| {
                            *chosen = CANDIDATES
                                .into_iter()
                                .filter(|other| if *other == kind { ticked } else { chosen.contains(other) })
                                .collect();
                        });
                    };
                    view! {
                        <label>
                            <input type="checkbox" prop:checked=on on:change=set />
                            {tool.t(kind_words(kind))}
                        </label>
                    }
                })
                .collect_view();
            view! {
                {column_choice(tool, words(tool, dl::boostResponse), responses, response.into(), move |chosen| response.set(chosen), false, response_hint)}
                {move || (response.get() >= 0 && numeric.get()).then(|| check(tool, dl::boostClasses, classes))}
                {move || {
                    (by_class.get() && count.get() == 2).then(|| {
                        let hint = move || Some(tool.t(dl::boostEventHint)().to_owned());
                        text_box(tool, words(tool, dl::boostEvent), event, hint, never, || "field--nested".to_owned(), None)
                    })
                }}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, wrong_count)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::cmpCandidates)}</legend>
                    {kinds}
                    {move || {
                        let text = if none_chosen.get() { dl::cmpNoCandidates } else { dl::cmpCandidatesHint };
                        view! { <span class="field__hint" role="status">{tool.t(text)}</span> }
                    }}
                </fieldset>
                {move || {
                    by_class.get().then(|| {
                        radios(tool, "model-comparison-measure", dl::cmpMeasure, &[("loss", dl::cmpMeasureLoss), ("wrong", dl::cmpMeasureWrong)], measure)
                    })
                }}
                {field_of(tool, dl::boostFolds, folds_text, folds, Some(dl::cmpFoldsHint), true)}
                {column_choice(tool, words(tool, dl::boostGroups), group_columns, groups.into(), move |chosen| groups.set(chosen), true, groups_hint)}
                {field_of(tool, dl::cmpAlpha, alpha_text, alpha, Some(dl::cmpAlphaHint), true)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::cmpSeedHint), true)}
            }
            .into_any()
        }),
    }
}
