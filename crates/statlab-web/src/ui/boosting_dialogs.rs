//! Stat › Predictive Analytics › Gradient boosting (P12): the response, the predictors, how the
//! model is judged, how many trees it adds and how large each is.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::gradient_boosting::{MOST_CLASSES, MOST_LEVELS, MOST_PREDICTORS};

use super::analyses::{group_count, numeric_columns, selected, words};
use super::association_dialogs::{Read, field_of, read};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios, text_box};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

fn whole(value: f64, low: f64, high: f64) -> bool {
    value.fract() == 0.0 && (low..=high).contains(&value)
}

/// Gradient boosting: a response in numbers or classes on continuous and categorical predictors.
pub(crate) fn gradient_boosting(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    // The first column chosen in the worksheet, or the first there is, which the list shows, is the
    // response; the other numeric ones chosen are the continuous predictors.
    let chosen: Vec<usize> = all.iter().copied().filter(|&index| selected(tool, index)).collect();
    let first = chosen.first().or(all.first()).copied();
    let numbers: Vec<usize> = chosen.into_iter().filter(|index| Some(*index) != first && usable.contains(index)).collect();
    let response = tool.start("response", first.map_or(-1, |index| index as i64));
    let classes = tool.start("classes", false);
    let event = tool.start("event", String::new());
    let continuous = tool.start("continuous", numbers);
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let prior = tool.start("prior", "data");
    let validation = tool.start("validation", "auto");
    let (folds_text, share_text) = (tool.start("folds", "5".to_owned()), tool.start("share", tool.number_words(0.3)));
    let folds = read(tool, folds_text, |v| whole(v, 2.0, 20.0), dl::boostFoldsInvalid);
    let share = read(tool, share_text, |v| (0.05..=0.8).contains(&v), dl::boostShareInvalid);
    let groups = tool.start("groups", -1_i64);
    let choose = tool.start("choose", true);
    let trees_text = tool.start("trees", "300".to_owned());
    let trees = read(tool, trees_text, |v| whole(v, 1.0, 5000.0), dl::boostTreesInvalid);
    let rate_text = tool.start("rate", tool.number_words(0.1));
    let rate = read(tool, rate_text, |v| (0.001..=1.0).contains(&v), dl::boostRateInvalid);
    let limit = tool.start("limit", "depth");
    let size_text = tool.start("size", "3".to_owned());
    let size = read(tool, size_text, |v| whole(v, 1.0, 64.0), dl::boostSizeInvalid);
    let leaf_text = tool.start("minLeaf", "5".to_owned());
    let leaf = read(tool, leaf_text, |v| whole(v, 1.0, 100_000.0), dl::boostLeafInvalid);
    let sample_text = tool.start("sample", tool.number_words(0.5));
    let sample = read(tool, sample_text, |v| (0.1..=1.0).contains(&v), dl::boostSampleInvalid);
    let tries_text = tool.start("tries", String::new());
    let tries = read(tool, tries_text, |v| whole(v, 1.0, MOST_PREDICTORS as f64), dl::boostTriesInvalid);
    let seed_text = tool.start("seed", "1".to_owned());
    let seed = read(tool, seed_text, |v| whole(v, 0.0, 9_007_199_254_740_991.0), dl::rsSeedInvalid);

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
    let value = |field: Memo<Read>| field.with(|(value, _)| *value);
    // Choosing the number of trees needs rows held out, and folds of its own besides the one judged.
    let unjudged = Signal::derive(move || choose.get() && validation.get() == "none");
    let few_folds = Signal::derive(move || choose.get() && validation.get() == "folds" && value(folds).is_some_and(|k| k < 3.0));
    let wrong_size = Signal::derive(move || value(size).is_some_and(|k| if limit.get() == "depth" { k > 10.0 } else { k < 2.0 }));
    let many_tries = Signal::derive(move || value(tries).is_some_and(|k| k > predictors.get() as f64));
    let can_submit = Signal::derive(move || {
        let has = |field: Memo<Read>| value(field).is_some();
        response.get() >= 0
            && !response_problem.get()
            && !wrong_count.get()
            && too_many.get().is_none()
            && !unjudged.get()
            && match validation.get() {
                "folds" => has(folds) && !few_folds.get(),
                "held" => has(share),
                _ => true,
            }
            && [trees, rate, size, leaf, sample, seed].into_iter().all(has)
            && !wrong_size.get()
            && !many_tries.get()
            && tries.with(|(_, error)| error.is_none())
    });
    // A column chosen as the response leaves the other lists.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let chosen = chosen as usize;
            continuous.update(|picked| picked.retain(|&column| column != chosen));
            categorical.update(|picked| picked.retain(|&column| column != chosen));
            if groups.get_untracked() == chosen as i64 {
                groups.set(-1);
            }
        }
    });
    // A column chosen as a predictor is no longer the groups'.
    Effect::new(move |_| {
        let taken = |column: i64| {
            continuous.with(|all| all.contains(&(column as usize))) || categorical.with(|all| all.contains(&(column as usize)))
        };
        let chosen = groups.get();
        if chosen >= 0 && taken(chosen) {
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
                "groups": if validation.get_untracked() == "none" { -1 } else { groups.get_untracked() },
                "trees": number(trees, 300.0),
                "rate": number(rate, 0.1),
                "limit": limit.get_untracked(),
                "size": number(size, 3.0),
                "minLeaf": number(leaf, 5.0),
                "sample": number(sample, 0.5),
                "tries": tries.get_untracked().0,
                "choose": choose.get_untracked(),
                "validation": validation.get_untracked(),
                // StatLab's own choice of how to judge takes these folds too, when they are enough.
                "folds": Some(number(folds, 5.0)).filter(|k| *k >= 3.0 || !choose.get_untracked()).unwrap_or(5.0),
                "share": number(share, 0.3),
                "prior": if by_class { prior.get_untracked() } else { "data" },
                "seed": number(seed, 1.0),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if all.len() < 2 {
                return empty(tool, dl::boostNoColumns);
            }
            let responses = Signal::stored(all.clone());
            let numbers = usable.clone();
            let continuous_columns = Signal::derive(move || {
                let response = response.get();
                categorical.with(|categorical| {
                    numbers.iter().copied().filter(|&index| index as i64 != response && !categorical.contains(&index)).collect::<Vec<_>>()
                })
            });
            let others = all.clone();
            let categorical_columns = Signal::derive(move || {
                let response = response.get();
                continuous.with(|continuous| {
                    others.iter().copied().filter(|&index| index as i64 != response && !continuous.contains(&index)).collect::<Vec<_>>()
                })
            });
            let others = all.clone();
            let group_columns = Signal::derive(move || {
                let response = response.get();
                let (continuous, categorical) = (continuous.get(), categorical.get());
                others
                    .iter()
                    .copied()
                    .filter(|&index| index as i64 != response && !continuous.contains(&index) && !categorical.contains(&index))
                    .collect::<Vec<_>>()
            });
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
                    || tool.t(dl::boostCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let never = Signal::derive(|| false);
            let warning = move |shown: Signal<bool>, text| {
                move || shown.get().then(|| view! { <p class="field__hint" role="status">{tool.t(text)}</p> })
            };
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
                {move || {
                    by_class.get().then(|| {
                        radios(tool, "gradient-boosting-prior", dl::boostPrior, &[("data", dl::boostPriorData), ("equal", dl::boostPriorEqual)], prior)
                    })
                }}
                {radios(
                    tool,
                    "gradient-boosting-validation",
                    dl::boostValidation,
                    &[("auto", dl::boostAuto), ("folds", dl::boostFoldsChoice), ("held", dl::boostHeldChoice), ("none", dl::boostNoneChoice)],
                    validation,
                )}
                {move || (validation.get() == "folds").then(|| field_of(tool, dl::boostFolds, folds_text, folds, None, true))}
                {warning(few_folds, dl::boostFoldsChoose)}
                {move || (validation.get() == "held").then(|| field_of(tool, dl::boostShare, share_text, share, None, true))}
                {move || {
                    let hint: Hint = Some(Box::new(move || tool.t(dl::boostGroupsHint)().to_owned()));
                    (validation.get() != "none").then(|| {
                        column_choice(tool, words(tool, dl::boostGroups), group_columns, groups.into(), move |chosen| groups.set(chosen), true, hint)
                    })
                }}
                {field_of(tool, dl::boostTrees, trees_text, trees, Some(dl::boostTreesHint), true)}
                {check(tool, dl::boostChoose, choose)}
                {warning(unjudged, dl::boostChooseNone)}
                {field_of(tool, dl::boostRate, rate_text, rate, Some(dl::boostRateHint), true)}
                {radios(tool, "gradient-boosting-limit", dl::boostLimit, &[("depth", dl::boostDepth), ("leaves", dl::boostLeaves)], limit)}
                {field_of(tool, dl::boostSize, size_text, size, Some(dl::boostSizeHint), true)}
                {warning(wrong_size, dl::boostSizeWrong)}
                {field_of(tool, dl::boostLeaf, leaf_text, leaf, None, true)}
                {field_of(tool, dl::boostSample, sample_text, sample, Some(dl::boostSampleHint), true)}
                {field_of(tool, dl::boostTries, tries_text, tries, Some(dl::boostTriesHint), false)}
                {warning(many_tries, dl::boostTriesMany)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::boostSeedHint), true)}
            }
            .into_any()
        }),
    }
}
