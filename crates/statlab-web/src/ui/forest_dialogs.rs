//! Stat › Predictive Analytics › Random forest (P12): the response, the predictors, the trees, and
//! how the forest is judged.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::graphs::group_index;
use statlab_report::scripts::random_forest::{MOST_CLASSES, MOST_LEVELS, MOST_PREDICTORS};

use super::analyses::{group_count, numeric_columns, selected, words};
use super::association_dialogs::{Read, field_of, read};
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios, text_box};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

fn whole(value: f64, low: f64, high: f64) -> bool {
    value.fract() == 0.0 && (low..=high).contains(&value)
}

/// Random forest: a response in numbers or classes on continuous and categorical predictors.
pub(crate) fn random_forest(tool: Tool) -> Form {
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
    let groups = tool.start("groups", -1_i64);
    let trees_text = tool.start("trees", "300".to_owned());
    let trees = read(tool, trees_text, |v| whole(v, 1.0, 3000.0), dl::rfTreesInvalid);
    let tries_text = tool.start("tries", String::new());
    let tries = read(tool, tries_text, |v| whole(v, 1.0, 200.0), dl::rfTriesInvalid);
    let leaf_text = tool.start("minLeaf", String::new());
    let leaf = read(tool, leaf_text, |v| whole(v, 1.0, 100_000.0), dl::rfLeafInvalid);
    let prior = tool.start("prior", "data");
    let validation = tool.start("validation", "oob");
    let (folds_text, share_text) = (tool.start("folds", "10".to_owned()), tool.start("share", tool.number_words(0.3)));
    let folds = read(tool, folds_text, |v| whole(v, 2.0, 50.0), dl::rfFoldsInvalid);
    let share = read(tool, share_text, |v| (0.05..=0.9).contains(&v), dl::rfShareInvalid);
    let seed_text = tool.start("seed", "1".to_owned());
    let seed = read(tool, seed_text, |v| whole(v, 0.0, 4_294_967_295.0), dl::rfSeedInvalid);

    // A response in text always names classes; one in numbers does when the box is ticked.
    let numeric = Signal::derive({
        let usable = usable.clone();
        move || usize::try_from(response.get()).is_ok_and(|column| usable.contains(&column))
    });
    let by_class = Signal::derive(move || response.get() >= 0 && (!numeric.get() || classes.get()));
    let count = Memo::new(move |_| if by_class.get() { group_count(&tool.worksheet().worksheet, response.get()) } else { 0 });
    let response_problem = Memo::new(move |_| by_class.get() && !(2..=MOST_CLASSES).contains(&count.get()));
    // The two classes, one of which the graphs look for.
    let two = Memo::new(move |_| -> Vec<String> {
        if count.get() != 2 {
            return Vec::new();
        }
        let natural = natural_order();
        usize::try_from(response.get())
            .ok()
            .and_then(|column| group_index(&tool.worksheet().worksheet, Some(column), tool.regional, &natural))
            .map(|index| index.labels)
            .unwrap_or_default()
    });
    let event_typed = move || statlab_data::js::trim(&event.get()).to_owned();
    let event_bad = Signal::derive(move || {
        let typed = event_typed();
        two.with(|two| two.len() == 2 && !typed.is_empty() && !two.contains(&typed))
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
    // No more predictors tried than there are.
    let tries_checked = Memo::new(move |_| -> Read {
        let (value, problem) = tries.get();
        if value.is_some_and(|tries| tries > predictors.get().max(1) as f64) {
            return (None, Some(tool.t(dl::rfTriesInvalid)().to_owned()));
        }
        (value, problem)
    });
    let has = |field: Memo<Read>| field.with(|(value, _)| value.is_some());
    let fine = |field: Memo<Read>| field.with(|(_, error)| error.is_none());
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !response_problem.get()
            && !event_bad.get()
            && !wrong_count.get()
            && too_many.get().is_none()
            && has(trees)
            && fine(tries_checked)
            && fine(leaf)
            && match validation.get() {
                "folds" => has(folds),
                "held" => has(share),
                _ => true,
            }
            && has(seed)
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
            let typed = statlab_data::js::trim(&event.get_untracked()).to_owned();
            let named = two.with_untracked(|two| two.contains(&typed));
            tool.run(json!({
                "response": response.get_untracked(),
                "classes": numeric.get_untracked() && classes.get_untracked(),
                "event": named.then_some(typed),
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "groups": groups.get_untracked(),
                "trees": number(trees, 300.0),
                "tries": tries_checked.get_untracked().0,
                "minLeaf": leaf.get_untracked().0,
                "prior": if by_class.get_untracked() { prior.get_untracked() } else { "data" },
                "validation": validation.get_untracked(),
                "folds": number(folds, 10.0),
                "share": number(share, 0.3),
                "seed": number(seed, 1.0),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if all.len() < 2 {
                return empty(tool, dl::rfNoColumns);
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
                    tool.say(dl::rfClassesCount, &[("count", &count.get().to_string()), ("max", &MOST_CLASSES.to_string())])
                } else {
                    tool.t(dl::rfResponseHint)().to_owned()
                }
            }));
            let continuous_hint: Hint = Some(Box::new(move || {
                let text = match predictors.get() {
                    0 => dl::frNoPredictor,
                    k if k > MOST_PREDICTORS => dl::rfTooManyPredictors,
                    _ => dl::frContinuousHint,
                };
                tool.t(text)().to_owned()
            }));
            let categorical_hint: Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::rfCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let groups_hint: Hint = Some(Box::new(move || tool.t(dl::rfGroupsHint)().to_owned()));
            let event_hint = move || {
                Some(two.with(|two| {
                    if event_bad.get() {
                        tool.say(dl::rfEventInvalid, &[("classes", &two.join("; "))])
                    } else {
                        tool.say(dl::rfEventHint, &[("class", two.last().map_or("", String::as_str))])
                    }
                }))
            };
            // How many an empty box tries: the usual share of the predictors chosen.
            let tries_hint = move || {
                tries_checked.with(|(_, error)| error.clone()).or_else(|| {
                    let p = predictors.get();
                    let usual = if by_class.get() { p.isqrt() } else { p / 3 }.max(1);
                    Some(if p == 0 {
                        tool.t(dl::rfTriesHintNone)().to_owned()
                    } else {
                        tool.say(dl::rfTriesHint, &[("count", &usual.to_string())])
                    })
                })
            };
            let tries_bad = Signal::derive(move || tries_checked.with(|(_, error)| error.is_some()));
            view! {
                {column_choice(tool, words(tool, dl::rfResponse), responses, response.into(), move |chosen| response.set(chosen), false, response_hint)}
                {move || (response.get() >= 0 && numeric.get()).then(|| check(tool, dl::rfClasses, classes))}
                {move || {
                    two.with(|two| two.len() == 2)
                        .then(|| text_box(tool, words(tool, dl::rfEvent), event, event_hint, event_bad, || "field--nested".to_owned(), None))
                }}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, wrong_count)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {column_choice(tool, words(tool, dl::rfGroups), group_columns, groups.into(), move |chosen| groups.set(chosen), true, groups_hint)}
                {move || {
                    by_class
                        .get()
                        .then(|| {
                            radios(tool, "random-forest-prior", dl::rfPrior, &[("data", dl::rfPriorData), ("equal", dl::rfPriorEqual)], prior)
                        })
                }}
                {radios(
                    tool,
                    "random-forest-validation",
                    dl::rfValidation,
                    &[("oob", dl::rfOobChoice), ("folds", dl::rfFoldsChoice), ("held", dl::rfHeldChoice)],
                    validation,
                )}
                {move || (validation.get() == "folds").then(|| field_of(tool, dl::rfFolds, folds_text, folds, None, true))}
                {move || (validation.get() == "held").then(|| field_of(tool, dl::rfShare, share_text, share, None, true))}
                {field_of(tool, dl::rfTrees, trees_text, trees, Some(dl::rfTreesHint), true)}
                {text_box(tool, words(tool, dl::rfTries), tries_text, tries_hint, tries_bad, String::new, Some("decimal"))}
                {field_of(tool, dl::rfLeaf, leaf_text, leaf, Some(dl::rfLeafHint), false)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::rfSeedHint), true)}
            }
            .into_any()
        }),
    }
}
