//! Stat › Regression › Ordinal logistic regression and Nominal logistic regression (P11): a column
//! of categories, optional frequencies, the categories' order or the reference event, continuous
//! and categorical predictors, the model's terms, the link (ordinal) and the confidence level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::category_regression::{MOST_CATEGORIES, response_categories};
use statlab_report::scripts::fit_regression::MOST_LEVELS;

use super::analyses::{group_count, hint, numeric_columns, words};
use super::association_dialogs::{field_of, level_of};
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, marked, pick, radios, text_box};

pub(crate) fn ordinal(tool: Tool) -> Form {
    category_regression(tool, true)
}

pub(crate) fn nominal(tool: Tool) -> Form {
    category_regression(tool, false)
}

/// The categories typed in order, apart by semicolons.
fn typed_order(text: &str) -> Vec<String> {
    text.split(';').map(|name| trim(name).to_owned()).filter(|name| !name.is_empty()).collect()
}

fn category_regression(tool: Tool, ordinal: bool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    // The first text column chosen in the worksheet, or the first there is, is the response; the
    // numeric columns chosen are the continuous predictors.
    let selected: Vec<usize> = used.iter().copied().filter(|&column| super::analyses::selected(tool, column)).collect();
    let is_text = |column: &&usize| !numeric.contains(column);
    let first = selected.iter().find(is_text).or_else(|| used.iter().find(is_text)).or(used.first()).map_or(-1, |&column| column as i64);
    let response = tool.start("response", first);
    let continuous = tool.start(
        "continuous",
        selected.iter().copied().filter(|column| numeric.contains(column) && *column as i64 != first).collect::<Vec<_>>(),
    );
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let frequencies = tool.start("frequencies", -1_i64);
    let model = tool.start("model", "linear");
    let link = tool.start("link", "logit");
    let (level_text, level) = level_of(tool);
    let predict = tool.start("predict", false);
    // The categories of the response, in their natural order.
    let categories = Memo::new(move |_| {
        let column = response.get();
        if column < 0 {
            return Vec::new();
        }
        response_categories(&tool.worksheet().worksheet, column as usize, tool.regional, &natural_order())
    });
    let order_text = tool.start("order", String::new());
    // The reference event: 0 for the last in order, else the category's place and 1.
    let reference = tool.start_from(0_usize, |saved: &Value| {
        let name = saved.get("reference")?.as_str()?.to_owned();
        categories.with_untracked(|categories| categories.iter().position(|category| *category == name)).map(|place| place + 1)
    });
    // A column chosen in one place leaves the others, and its categories the choices made on them.
    Effect::new(move |before: Option<i64>| {
        let chosen = response.get();
        if chosen >= 0 {
            let column = chosen as usize;
            continuous.update(|picked| picked.retain(|&other| other != column));
            categorical.update(|picked| picked.retain(|&other| other != column));
            if frequencies.get_untracked() == chosen {
                frequencies.set(-1);
            }
        }
        if before.is_some_and(|before| before != chosen) {
            order_text.set(String::new());
            reference.set(0);
        }
        chosen
    });
    let count_problem = Memo::new(move |_| {
        let count = categories.with(Vec::len);
        (response.get() >= 0 && !(2..=MOST_CATEGORIES).contains(&count)).then_some(count)
    });
    // What is wrong with the order typed: a category it leaves out, or names twice.
    let order_problem = Memo::new(move |_| {
        let named = order_text.with(|text| typed_order(text));
        if !ordinal || named.is_empty() {
            return None;
        }
        let twice = named.iter().enumerate().find(|(i, name)| named[..*i].contains(name)).map(|(_, name)| (dl::crOrderTwice, name.clone()));
        twice.or_else(|| {
            categories.with(|categories| {
                categories
                    .iter()
                    .find(|category| !named.iter().any(|name| name == trim(category)))
                    .map(|name| (dl::crOrderLeavesOut, name.clone()))
            })
        })
    });
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        categorical.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || continuous.with(Vec::is_empty) && categorical.with(Vec::is_empty));
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && count_problem.with(Option::is_none)
            && order_problem.with(Option::is_none)
            && !none.get()
            && too_many.with(Option::is_none)
            && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let mut settings = json!({
                "response": response.get_untracked(),
                "frequencies": frequencies.get_untracked(),
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "model": model.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "predict": predict.get_untracked(),
            });
            if ordinal {
                let order = order_text.with_untracked(|text| typed_order(text));
                settings["order"] = if order.is_empty() { Value::Null } else { json!(order) };
                settings["link"] = json!(link.get_untracked());
            } else {
                let place = reference.get_untracked().checked_sub(1);
                settings["reference"] =
                    json!(place.and_then(|place| categories.with_untracked(|categories| categories.get(place).cloned())));
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(used.clone());
            let free = move |index: usize| index as i64 != response.get();
            let numbers = numeric.clone();
            let continuous_columns = Signal::derive(move || {
                let (categorical, frequencies) = (categorical.get(), frequencies.get());
                numbers
                    .iter()
                    .copied()
                    .filter(|&index| free(index) && !categorical.contains(&index) && index as i64 != frequencies)
                    .collect::<Vec<_>>()
            });
            let all = used.clone();
            let categorical_columns = Signal::derive(move || {
                let (continuous, frequencies) = (continuous.get(), frequencies.get());
                all.iter()
                    .copied()
                    .filter(|&index| free(index) && !continuous.contains(&index) && index as i64 != frequencies)
                    .collect::<Vec<_>>()
            });
            let countable = numeric.clone();
            let frequency_columns = Signal::derive(move || {
                let (continuous, categorical) = (continuous.get(), categorical.get());
                countable
                    .iter()
                    .copied()
                    .filter(|&index| free(index) && !continuous.contains(&index) && !categorical.contains(&index))
                    .collect::<Vec<_>>()
            });
            let response_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || match count_problem.get() {
                Some(count) => tool.say(dl::crCategoryCount, &[("count", &count.to_string()), ("max", &MOST_CATEGORIES.to_string())]),
                None => tool.t(if ordinal { dl::crResponseOrdinalHint } else { dl::crResponseNominalHint })().to_owned(),
            }));
            let found = move || categories.with(|categories| categories.join("; "));
            let order_bad = Signal::derive(move || order_problem.with(Option::is_some));
            let order_part = move || {
                ordinal.then(|| {
                    text_box(
                        tool,
                        words(tool, dl::crOrder),
                        order_text,
                        move || {
                            Some(match order_problem.get() {
                                Some((problem, name)) => tool.say(problem, &[("name", &name)]),
                                None => tool.say(dl::crOrderHint, &[("values", &found())]),
                            })
                        },
                        order_bad,
                        marked(false, order_bad),
                        None,
                    )
                })
            };
            let reference_part = move || {
                (!ordinal).then(|| {
                    pick(
                        tool,
                        words(tool, dl::crReference),
                        move || {
                            categories.with(|categories| {
                                let last = categories.last().cloned().unwrap_or_default();
                                std::iter::once((0, tool.say(dl::crReferenceLast, &[("name", &last)])))
                                    .chain(categories.iter().enumerate().map(|(place, name)| (place + 1, name.clone())))
                                    .collect()
                            })
                        },
                        reference,
                        move || Some(tool.t(dl::crReferenceHint)().to_owned()),
                    )
                })
            };
            let continuous_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if none.get() { dl::frNoPredictor } else { dl::frContinuousHint })().to_owned()));
            let categorical_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::frCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.with(Option::is_some));
            let link_part = move || {
                ordinal.then(|| {
                    radios(
                        tool,
                        "ordinal-link",
                        dl::glLink,
                        &[("logit", dl::glLogit), ("normit", dl::glNormit), ("gompit", dl::glGompit)],
                        link,
                    )
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, response_hint)}
                {order_part}
                {reference_part}
                {column_choice(tool, words(tool, dl::crFrequencies), frequency_columns, frequencies.into(), move |chosen| frequencies.set(chosen), true, hint(tool, dl::crFrequenciesHint))}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {radios(tool, if ordinal { "ordinal-model" } else { "nominal-model" }, dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {link_part}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::frPredict, predict)}
            }
            .into_any()
        }),
    }
}
