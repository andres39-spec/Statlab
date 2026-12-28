//! Stat › Predictive Analytics › Decision tree (P12): the response, the predictors, how the tree is
//! judged and how large it is kept.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::decision_tree::{MOST_CLASSES, MOST_LEVELS, MOST_PREDICTORS};
use statlab_report::scripts::graphs::group_index;

use super::analyses::{group_count, numeric_columns, selected, words};
use super::association_dialogs::{Read, field_of, read};
use super::power_dialogs::read_list;
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios, text_box};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

fn whole(value: f64, low: f64, high: f64) -> bool {
    value.fract() == 0.0 && (low..=high).contains(&value)
}

/// Decision tree: a response in numbers or classes on continuous and categorical predictors.
pub(crate) fn decision_tree(tool: Tool) -> Form {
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
    let continuous = tool.start("continuous", numbers);
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let prior = tool.start("prior", "data");
    let priors_text = tool.start("priors", String::new());
    let priors = read_list(tool, priors_text, |p| p > 0.0 && p.is_finite(), dl::daPriorsPositive);
    let validation = tool.start("validation", "folds");
    let (folds_text, share_text) = (tool.start("folds", "10".to_owned()), tool.start("share", tool.number_words(0.3)));
    let folds = read(tool, folds_text, |v| whole(v, 3.0, 50.0), dl::dtFoldsInvalid);
    let share = read(tool, share_text, |v| (0.05..=0.9).contains(&v), dl::dtShareInvalid);
    let groups = tool.start("groups", -1_i64);
    let seed_text = tool.start("seed", "1".to_owned());
    let seed = read(tool, seed_text, |v| whole(v, 0.0, 9_007_199_254_740_991.0), dl::rsSeedInvalid);
    let size = tool.start("size", "one-se");
    let leaves_text = tool.start("leaves", String::new());
    let leaves = read(tool, leaves_text, |v| whole(v, 1.0, 200.0), dl::dtLeavesInvalid);
    let depth_text = tool.start("maxDepth", String::new());
    let depth = read(tool, depth_text, |v| whole(v, 1.0, 100.0), dl::dtDepthInvalid);
    let split_text = tool.start("minSplit", "10".to_owned());
    let split = read(tool, split_text, |v| whole(v, 2.0, 100_000.0), dl::dtSplitInvalid);
    let leaf_text = tool.start("minLeaf", "3".to_owned());
    let leaf = read(tool, leaf_text, |v| whole(v, 1.0, 100_000.0), dl::dtLeafInvalid);

    // A response in text always names classes; one in numbers does when the box is ticked.
    let numeric = Signal::derive({
        let usable = usable.clone();
        move || usize::try_from(response.get()).is_ok_and(|column| usable.contains(&column))
    });
    let by_class = Signal::derive(move || response.get() >= 0 && (!numeric.get() || classes.get()));
    let count = Memo::new(move |_| if by_class.get() { group_count(&tool.worksheet().worksheet, response.get()) } else { 0 });
    let response_problem = Memo::new(move |_| by_class.get() && !(2..=MOST_CLASSES).contains(&count.get()));
    // One chance for each class.
    let given = Signal::derive(move || by_class.get() && prior.get() == "given");
    let checked = Memo::new(move |_| -> (Option<Vec<f64>>, Option<String>) {
        let (values, problem) = priors.get();
        match &values {
            Some(values) if values.len() != count.get() && count.get() >= 2 => {
                (None, Some(tool.say(dl::dtPriorsCount, &[("count", &count.get().to_string())])))
            }
            _ => (values, problem),
        }
    });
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
    let has = |field: Memo<Read>| field.with(|(value, _)| value.is_some());
    let fine = |field: Memo<Read>| field.with(|(_, error)| error.is_none());
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !response_problem.get()
            && !wrong_count.get()
            && too_many.get().is_none()
            && (!given.get() || checked.with(|(values, _)| values.is_some()))
            && match validation.get() {
                "folds" => has(folds),
                "held" => has(share) && has(folds),
                _ => true,
            }
            && has(seed)
            && (size.get() != "leaves" || has(leaves))
            && fine(depth)
            && has(split)
            && has(leaf)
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
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let number = |field: Memo<Read>, usual: f64| field.get_untracked().0.unwrap_or(usual);
            tool.run(json!({
                "response": response.get_untracked(),
                "classes": numeric.get_untracked() && classes.get_untracked(),
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "prior": if by_class.get_untracked() { prior.get_untracked() } else { "data" },
                "priors": given.get_untracked().then(|| checked.get_untracked().0).flatten(),
                "maxDepth": depth.get_untracked().0,
                "minSplit": number(split, 10.0),
                "minLeaf": number(leaf, 3.0),
                "validation": validation.get_untracked(),
                "folds": number(folds, 10.0),
                "share": number(share, 0.3),
                "groups": if validation.get_untracked() == "none" { -1 } else { groups.get_untracked() },
                "seed": number(seed, 1.0),
                "size": size.get_untracked(),
                "leaves": if size.get_untracked() == "leaves" { leaves.get_untracked().0 } else { None },
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if all.len() < 2 {
                return empty(tool, dl::dtNoColumns);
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
                    tool.say(dl::dtClassesCount, &[("count", &count.get().to_string()), ("max", &MOST_CLASSES.to_string())])
                } else {
                    tool.t(dl::dtResponseHint)().to_owned()
                }
            }));
            let continuous_hint: Hint = Some(Box::new(move || {
                let text = match predictors.get() {
                    0 => dl::frNoPredictor,
                    k if k > MOST_PREDICTORS => dl::dtTooManyPredictors,
                    _ => dl::frContinuousHint,
                };
                tool.t(text)().to_owned()
            }));
            let categorical_hint: Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::dtCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            // The classes as the chances are given for them.
            let priors_hint = move || {
                checked.with(|(_, problem)| problem.clone()).or_else(|| {
                    let natural = natural_order();
                    let names = usize::try_from(response.get())
                        .ok()
                        .and_then(|column| group_index(&tool.worksheet().worksheet, Some(column), tool.regional, &natural))
                        .map(|index| index.labels.into_iter().take(MOST_CLASSES).collect::<Vec<_>>())
                        .unwrap_or_default();
                    Some(tool.say(dl::daPriorsHint, &[("groups", &names.join("; "))]))
                })
            };
            let priors_bad = Signal::derive(move || checked.with(|(_, problem)| problem.is_some()));
            view! {
                {column_choice(tool, words(tool, dl::dtResponse), responses, response.into(), move |chosen| response.set(chosen), false, response_hint)}
                {move || (response.get() >= 0 && numeric.get()).then(|| check(tool, dl::dtClasses, classes))}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, wrong_count)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {move || {
                    by_class.get().then(|| {
                        radios(
                            tool,
                            "decision-tree-prior",
                            dl::dtPrior,
                            &[("data", dl::daProportional), ("equal", dl::daEqual), ("given", dl::daGiven)],
                            prior,
                        )
                    })
                }}
                {move || {
                    given.get().then(|| {
                        text_box(tool, words(tool, dl::dtPriors), priors_text, priors_hint, priors_bad, || "field--nested".to_owned(), None)
                    })
                }}
                {radios(
                    tool,
                    "decision-tree-validation",
                    dl::dtValidation,
                    &[("folds", dl::dtFoldsChoice), ("held", dl::dtHeldChoice), ("none", dl::dtNoneChoice)],
                    validation,
                )}
                {move || (validation.get() == "folds").then(|| field_of(tool, dl::dtFolds, folds_text, folds, Some(dl::dtFoldsHint), true))}
                {move || (validation.get() == "held").then(|| view! {
                    {field_of(tool, dl::dtShare, share_text, share, None, true)}
                    {field_of(tool, dl::dtFoldsHeld, folds_text, folds, Some(dl::dtFoldsHeldHint), true)}
                })}
                {move || {
                    let hint: Hint = Some(Box::new(move || tool.t(dl::dtGroupsHint)().to_owned()));
                    (validation.get() != "none").then(|| {
                        view! {
                            {column_choice(tool, words(tool, dl::dtGroups), group_columns, groups.into(), move |chosen| groups.set(chosen), true, hint)}
                            {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::dtSeedHint), true)}
                        }
                    })
                }}
                {radios(
                    tool,
                    "decision-tree-size",
                    dl::dtSize,
                    &[("one-se", dl::dtOneSe), ("smallest", dl::dtSmallest), ("leaves", dl::dtLeavesChoice)],
                    size,
                )}
                {move || (size.get() == "leaves").then(|| field_of(tool, dl::dtLeaves, leaves_text, leaves, None, true))}
                {field_of(tool, dl::dtDepth, depth_text, depth, Some(dl::dtDepthHint), false)}
                {field_of(tool, dl::dtSplit, split_text, split, None, true)}
                {field_of(tool, dl::dtLeaf, leaf_text, leaf, Some(dl::dtLeafHint), true)}
            }
            .into_any()
        }),
    }
}
