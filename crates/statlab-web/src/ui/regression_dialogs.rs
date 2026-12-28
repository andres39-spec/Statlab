//! Stat › Regression › Fitted line plot: a response, a predictor, a linear, quadratic or cubic
//! model, the confidence level, values of X to predict at, and which bands and plots to draw. And
//! Fit regression model: a response, continuous and categorical predictors, the model's terms,
//! weights, the residual plots and how to choose the terms (every one, stepwise, forward, backward
//! or forward by AICc or BIC). And Best subsets: a response, the free predictors whose every
//! combination is fitted, the predictors in every model and how many models of each size to list.
//! And Binary logistic regression and Poisson regression: a response (events, one a row or out of
//! a trials column, or counts with an optional exposure), continuous and categorical predictors,
//! the model's terms, the link for events, the confidence level and the residual plots. And
//! Stat › ANOVA › General linear model: a response, factors, covariates, the model's terms, the
//! fitted means, Tukey's comparisons, Dunnett's with a control, the confidence level and the residual plots. And
//! Stat › Regression › Response optimizer: each response with its goal, limits, target, weight and
//! importance, the continuous and categorical predictors, every response's model and the level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::dialogs as dl;

use statlab_data::js::trim;
use statlab_data::settings::{MOST_FREE_PREDICTORS, MOST_OPTIMIZER_CONTINUOUS, MOST_OPTIMIZER_RESPONSES};
use statlab_report::scripts::fit_regression::MOST_LEVELS;
use statlab_report::scripts::graphs::group_index;

use super::analyses::{group_count, hint, initial_columns, number, numeric_columns, words};
use super::association_dialogs::{Read, field_of, level_of, read};
use super::power_dialogs::{field, read_list};
use super::remember::Kept;
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, choice, column_choice, column_picks, column_select, empty, marked, pick, radios, text_box};

pub(crate) fn fitted_line(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the second the predictor, as a scatterplot's Y
    // and X; with one chosen, the predictor is the next numeric column.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let predictor = tool.start(
        "predictor",
        initial.get(1).or_else(|| usable.iter().find(|&&index| Some(&index) != initial.first())).map_or(-1, |&index| index as i64),
    );
    let model = tool.start("model", "linear");
    let (level_text, level) = level_of(tool);
    let predict_text = tool.start("predict", String::new());
    let predict = read_list(tool, predict_text, f64::is_finite, dl::pwListInvalid);
    let (show_ci, show_pi, residuals) = (tool.start("showCi", true), tool.start("showPi", true), tool.start("residuals", true));
    let same = Signal::derive(move || response.get() >= 0 && response.get() == predictor.get());
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && predictor.get() >= 0
            && !same.get()
            && level.with(|(value, _)| value.is_some())
            && predict.with(|(_, error)| error.is_none())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "predictor": predictor.get_untracked(),
                "model": model.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "predict": predict.get_untracked().0.unwrap_or_default(),
                "showCi": show_ci.get_untracked(),
                "showPi": show_pi.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let predictor_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::flSameColumns } else { dl::flPredictorHint })().to_owned()));
            let predict_problem = Signal::derive(move || predict.with(|(_, error)| error.clone()));
            view! {
                {column_choice(tool, words(tool, dl::flResponse), columns, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::flResponseHint))}
                {column_choice(tool, words(tool, dl::flPredictor), columns, predictor.into(), move |chosen| predictor.set(chosen), false, predictor_hint)}
                {radios(tool, "fitted-line-model", dl::flModel, &[("linear", dl::flLinear), ("quadratic", dl::flQuadratic), ("cubic", dl::flCubic)], model)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {field(tool, dl::flPredict, predict_text, predict_problem, Some(dl::flPredictHint))}
                {check(tool, dl::flShowCi, show_ci)}
                {check(tool, dl::flShowPi, show_pi)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// The alphas to enter and to remove a selection method starts with.
pub(crate) fn usual_alphas(selection: &str) -> (&'static str, &'static str) {
    match selection {
        "stepwise" => ("0.15", "0.15"),
        "forward" => ("0.25", ""),
        "backward" => ("", "0.1"),
        _ => ("", ""),
    }
}

pub(crate) fn fit_regression(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest the continuous predictors.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let model = tool.start("model", "linear");
    let weights = tool.start("weights", -1_i64);
    let residuals = tool.start("residuals", true);
    // How the terms are chosen, with each method's alphas filled in when it is picked.
    let selection = tool.start("selection", "none");
    // Settings that leave an alpha out mean the method's own.
    let usual = usual_alphas(selection.get_untracked());
    let (enter_text, remove_text) = (tool.start("alphaEnter", usual.0.to_owned()), tool.start("alphaRemove", usual.1.to_owned()));
    let hierarchical = tool.start("hierarchical", true);
    let predict = tool.start("predict", false);
    let (level_text, level) = level_of(tool);
    let enter = read(tool, enter_text, |value| value > 0.0 && value <= 1.0, dl::frAlphaInvalid);
    let remove_read = read(tool, remove_text, |value| value > 0.0 && value <= 1.0, dl::frAlphaInvalid);
    let remove = Memo::new(move |_| -> Read {
        let (value, error) = remove_read.get();
        let entered = enter.with(|(value, _)| *value);
        match (value, entered) {
            (Some(out), Some(entered)) if selection.get() == "stepwise" && entered > out => {
                (None, Some(dl::frAlphaOrder.get(tool.lang.get()).to_owned()))
            }
            _ => (value, error),
        }
    });
    let uses_enter = move || matches!(selection.get(), "stepwise" | "forward");
    let uses_remove = move || matches!(selection.get(), "stepwise" | "backward");
    // A categorical predictor with too many levels: its name and how many it has.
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
            && !none.get()
            && too_many.get().is_none()
            && level.with(|(value, _)| value.is_some())
            && (!uses_enter() || enter.with(|(value, _)| value.is_some()))
            && (!uses_remove() || remove.with(|(value, _)| value.is_some()))
    });
    // A column chosen in one place leaves the others.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let chosen = chosen as usize;
            continuous.update(|picked| picked.retain(|&column| column != chosen));
            categorical.update(|picked| picked.retain(|&column| column != chosen));
            if weights.get_untracked() == chosen as i64 {
                weights.set(-1);
            }
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "model": model.get_untracked(),
                "weights": weights.get_untracked(),
                "residuals": residuals.get_untracked(),
                "selection": selection.get_untracked(),
                "alphaEnter": if uses_enter() { enter.get_untracked().0 } else { None },
                "alphaRemove": if uses_remove() { remove.get_untracked().0 } else { None },
                "hierarchical": hierarchical.get_untracked(),
                "predict": predict.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let numeric = usable.clone();
            let continuous_columns = Signal::derive(move || {
                let response = response.get();
                categorical.with(|categorical| {
                    numeric.iter().copied().filter(|&index| index as i64 != response && !categorical.contains(&index)).collect::<Vec<_>>()
                })
            });
            let categorical_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    continuous.with(|continuous| {
                        all.iter().copied().filter(|&index| index as i64 != response && !continuous.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let weighable = usable.clone();
            let weight_columns = Signal::derive(move || {
                let response = response.get();
                let (continuous, categorical) = (continuous.get(), categorical.get());
                weighable
                    .iter()
                    .copied()
                    .filter(|&index| index as i64 != response && !continuous.contains(&index) && !categorical.contains(&index))
                    .collect::<Vec<_>>()
            });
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
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {radios(tool, "fit-regression-model", dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {column_choice(tool, words(tool, dl::frWeights), weight_columns, weights.into(), move |chosen| weights.set(chosen), true, hint(tool, dl::frWeightsHint))}
                {check(tool, dl::flResiduals, residuals)}
                {choice(
                    tool,
                    dl::frSelection,
                    || {
                        vec![
                            ("none", dl::frSelectionNone),
                            ("stepwise", dl::frStepwise),
                            ("forward", dl::frForward),
                            ("backward", dl::frBackward),
                            ("forwardAicc", dl::frForwardAicc),
                            ("forwardBic", dl::frForwardBic),
                        ]
                    },
                    selection.into(),
                    move |chosen| {
                        selection.set(chosen);
                        let (entering, leaving) = usual_alphas(chosen);
                        enter_text.set(entering.to_owned());
                        remove_text.set(leaving.to_owned());
                    },
                    move || (selection.get() != "none").then(|| tool.t(dl::frSelectionHint)().to_owned()),
                )}
                {move || uses_enter().then(|| field_of(tool, dl::frAlphaEnter, enter_text, enter, None, true))}
                {move || uses_remove().then(|| field_of(tool, dl::frAlphaRemove, remove_text, remove, None, true))}
                {move || (selection.get() != "none").then(|| check(tool, dl::frHierarchical, hierarchical))}
                {check(tool, dl::frPredict, predict)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn best_subsets(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest the free predictors.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let free = tool.start("free", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let always = tool.start("always", Vec::<usize>::new());
    let best_text = tool.start("best", "2".to_owned());
    let best = read(tool, best_text, |value| value.fract() == 0.0 && (1.0..=10.0).contains(&value), dl::bsBestInvalid);
    let none = Signal::derive(move || free.with(Vec::is_empty));
    let too_many = Signal::derive(move || free.with(|free| free.len() > MOST_FREE_PREDICTORS));
    let can_submit =
        Signal::derive(move || response.get() >= 0 && !none.get() && !too_many.get() && best.with(|(value, _)| value.is_some()));
    // A column chosen in one place leaves the others.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let chosen = chosen as usize;
            free.update(|picked| picked.retain(|&column| column != chosen));
            always.update(|picked| picked.retain(|&column| column != chosen));
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "free": free.get_untracked(),
                "always": always.get_untracked(),
                "best": best.get_untracked().0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let numeric = usable.clone();
            let free_columns = Signal::derive(move || {
                let response = response.get();
                always.with(|always| {
                    numeric.iter().copied().filter(|&index| index as i64 != response && !always.contains(&index)).collect::<Vec<_>>()
                })
            });
            let numeric = usable.clone();
            let always_columns = Signal::derive(move || {
                let response = response.get();
                free.with(|free| {
                    numeric.iter().copied().filter(|&index| index as i64 != response && !free.contains(&index)).collect::<Vec<_>>()
                })
            });
            let free_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if none.get() {
                    tool.t(dl::bsNoFree)().to_owned()
                } else if too_many.get() {
                    tool.say(dl::bsTooMany, &[("count", &free.with(Vec::len).to_string()), ("max", &MOST_FREE_PREDICTORS.to_string())])
                } else {
                    tool.t(dl::bsFreeHint)().to_owned()
                }
            }));
            let bad_free = Signal::derive(move || none.get() || too_many.get());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::bsFree), free_columns, free.into(), move |picked| free.set(picked), free_hint, bad_free)}
                {column_picks(tool, words(tool, dl::bsAlways), always_columns, always.into(), move |picked| always.set(picked), Some(Box::new(move || tool.t(dl::bsAlwaysHint)().to_owned())), Signal::stored(false))}
                {field_of(tool, dl::bsBest, best_text, best, None, true)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn binary_logistic(tool: Tool) -> Form {
    glm(tool, true)
}

pub(crate) fn poisson(tool: Tool) -> Form {
    glm(tool, false)
}

/// Binary logistic regression (`binary`) or Poisson regression.
fn glm(tool: Tool, binary: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest the continuous predictors.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let model = tool.start("model", "linear");
    // The trials (events) or the exposure (counts).
    let extra = tool.start(if binary { "trials" } else { "exposure" }, -1_i64);
    let event = tool.start("event", String::new());
    let link = tool.start("link", "logit");
    let (level_text, level) = level_of(tool);
    let residuals = tool.start("residuals", true);
    let predict = tool.start("predict", false);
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
    let can_submit =
        Signal::derive(move || response.get() >= 0 && !none.get() && too_many.get().is_none() && level.with(|(value, _)| value.is_some()));
    // A column chosen in one place leaves the others.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let chosen = chosen as usize;
            continuous.update(|picked| picked.retain(|&column| column != chosen));
            categorical.update(|picked| picked.retain(|&column| column != chosen));
            if extra.get_untracked() == chosen as i64 {
                extra.set(-1);
            }
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let level = level.get_untracked().0.unwrap_or(95.0) / 100.0;
            let settings = if binary {
                let typed = trim(&event.get_untracked()).to_owned();
                let one_a_row = extra.get_untracked() < 0;
                json!({
                    "response": response.get_untracked(),
                    "trials": extra.get_untracked(),
                    "event": if typed.is_empty() || !one_a_row { serde_json::Value::Null } else { json!(typed) },
                    "continuous": continuous.get_untracked(),
                    "categorical": categorical.get_untracked(),
                    "model": model.get_untracked(),
                    "link": link.get_untracked(),
                    "level": level,
                    "residuals": residuals.get_untracked(),
                    "predict": predict.get_untracked(),
                })
            } else {
                json!({
                    "response": response.get_untracked(),
                    "exposure": extra.get_untracked(),
                    "continuous": continuous.get_untracked(),
                    "categorical": categorical.get_untracked(),
                    "model": model.get_untracked(),
                    "level": level,
                    "residuals": residuals.get_untracked(),
                    "predict": predict.get_untracked(),
                })
            };
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            // Events one a row may be text; counts and trials are numbers.
            let responses: Vec<usize> = if binary { all.clone() } else { usable.clone() };
            if responses.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(responses);
            let numeric = usable.clone();
            let continuous_columns = Signal::derive(move || {
                let response = response.get();
                categorical.with(|categorical| {
                    numeric.iter().copied().filter(|&index| index as i64 != response && !categorical.contains(&index)).collect::<Vec<_>>()
                })
            });
            let categorical_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    continuous.with(|continuous| {
                        all.iter().copied().filter(|&index| index as i64 != response && !continuous.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let countable = usable.clone();
            let extra_columns = Signal::derive(move || {
                let response = response.get();
                let (continuous, categorical) = (continuous.get(), categorical.get());
                countable
                    .iter()
                    .copied()
                    .filter(|&index| index as i64 != response && !continuous.contains(&index) && !categorical.contains(&index))
                    .collect::<Vec<_>>()
            });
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
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let response_hint = if binary { dl::glResponseBinaryHint } else { dl::glResponseCountHint };
            let (extra_label, extra_hint) = if binary { (dl::glTrials, dl::glTrialsHint) } else { (dl::glExposure, dl::glExposureHint) };
            let event_part = move || {
                (binary && extra.get() < 0).then(|| {
                    text_box(
                        tool,
                        words(tool, dl::glEvent),
                        event,
                        move || Some(tool.t(dl::glEventHint)().to_owned()),
                        Signal::stored(false),
                        marked(false, Signal::stored(false)),
                        None,
                    )
                })
            };
            let link_part = move || {
                binary.then(|| {
                    radios(
                        tool,
                        "glm-link",
                        dl::glLink,
                        &[("logit", dl::glLogit), ("normit", dl::glNormit), ("gompit", dl::glGompit)],
                        link,
                    )
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, response_hint))}
                {column_choice(tool, words(tool, extra_label), extra_columns, extra.into(), move |chosen| extra.set(chosen), true, hint(tool, extra_hint))}
                {event_part}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {radios(tool, if binary { "binary-logistic-model" } else { "poisson-model" }, dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {link_part}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::flResiduals, residuals)}
                {check(tool, dl::frPredict, predict)}
            }
            .into_any()
        }),
    }
}

/// Stat › ANOVA › General linear model.
pub(crate) fn general_linear_model(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let factors = tool.start("factors", Vec::<usize>::new());
    let covariates = tool.start("covariates", Vec::<usize>::new());
    let model = tool.start("model", "full");
    let means = tool.start("means", true);
    let comparisons = tool.start("comparisons", true);
    // Dunnett's comparisons with a control: of which factor, its control level and the alternative.
    let compared = tool.start("controlFactor", -1_i64);
    let control_levels = Memo::new(move |_| {
        let (sheet, natural) = (tool.worksheet(), natural_order());
        usize::try_from(compared.get())
            .ok()
            .and_then(|column| group_index(&sheet.worksheet, Some(column), tool.regional, &natural))
            .map_or_else(Vec::new, |index| index.labels)
    });
    let control = tool.start_from(0_usize, |saved| {
        let name = saved.get("control")?.as_str()?.to_owned();
        control_levels.with_untracked(|names| names.iter().position(|level| *level == name))
    });
    Effect::new(move |before: Option<Vec<String>>| {
        let names = control_levels.get();
        if before.is_some_and(|before| before != names) {
            control.set(0);
        }
        names
    });
    let alternative = tool.start("alternative", "not-equal");
    // A column that is no longer a factor has no comparisons.
    Effect::new(move |_| {
        let chosen = compared.get();
        if chosen >= 0 && !factors.with(|factors| factors.contains(&(chosen as usize))) {
            compared.set(-1);
        }
    });
    let (level_text, level) = level_of(tool);
    let residuals = tool.start("residuals", true);
    let predict = tool.start("predict", false);
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        factors.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || factors.with(Vec::is_empty));
    let can_submit =
        Signal::derive(move || response.get() >= 0 && !none.get() && too_many.get().is_none() && level.with(|(value, _)| value.is_some()));
    // A column chosen as the response leaves the others.
    Effect::new(move |_| {
        let chosen = response.get();
        if chosen >= 0 {
            let chosen = chosen as usize;
            factors.update(|picked| picked.retain(|&column| column != chosen));
            covariates.update(|picked| picked.retain(|&column| column != chosen));
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "factors": factors.get_untracked(),
                "covariates": covariates.get_untracked(),
                "model": model.get_untracked(),
                "means": means.get_untracked(),
                "comparisons": comparisons.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "residuals": residuals.get_untracked(),
                "predict": predict.get_untracked(),
                "controlFactor": compared.get_untracked(),
                "control": control_levels.with_untracked(|names| names.get(control.get_untracked()).cloned()),
                "alternative": (compared.get_untracked() >= 0).then(|| alternative.get_untracked()),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let factor_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    covariates.with(|covariates| {
                        all.iter().copied().filter(|&index| index as i64 != response && !covariates.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let numeric = usable.clone();
            let covariate_columns = Signal::derive(move || {
                let response = response.get();
                factors.with(|factors| {
                    numeric.iter().copied().filter(|&index| index as i64 != response && !factors.contains(&index)).collect::<Vec<_>>()
                })
            });
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(if none.get() { dl::gmNoFactor } else { dl::gmFactorsHint })().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_factors = Signal::derive(move || none.get() || too_many.get().is_some());
            let covariates_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(dl::gmCovariatesHint)().to_owned()));
            let with_control = move || {
                (compared.get() >= 0).then(|| {
                    let ways =
                        || vec![("not-equal", dl::anovaAnyDifference), ("greater", dl::anovaAboveControl), ("less", dl::anovaBelowControl)];
                    view! {
                        {pick(
                            tool,
                            words(tool, dl::anovaControl),
                            move || control_levels.with(|names| names.iter().cloned().enumerate().collect()),
                            control,
                            move || Some(tool.t(dl::anovaControlHint)().to_owned()),
                        )}
                        {choice(tool, dl::anovaControlLooks, ways, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                    }
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::gmFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {column_picks(tool, words(tool, dl::gmCovariates), covariate_columns, covariates.into(), move |picked| covariates.set(picked), covariates_hint, Signal::stored(false))}
                {radios(tool, "glm-model", dl::flModel, &[("main", dl::gmMain), ("twoWay", dl::gmTwoWay), ("full", dl::gmFull)], model)}
                {check(tool, dl::gmMeans, means)}
                {check(tool, dl::gmComparisons, comparisons)}
                {column_choice(tool, words(tool, dl::gmControlFactor), Signal::derive(move || factors.get()), compared.into(), move |chosen| compared.set(chosen), true, hint(tool, dl::gmControlFactorHint))}
                {with_control}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::flResiduals, residuals)}
                {check(tool, dl::frPredict, predict)}
            }
            .into_any()
        }),
    }
}

/// One response of the Response optimizer as the dialog holds it: its column, its goal, and the
/// texts of its lower limit, target, upper limit, weight and importance.
type Goal =
    (RwSignal<i64>, RwSignal<&'static str>, RwSignal<String>, RwSignal<String>, RwSignal<String>, RwSignal<String>, RwSignal<String>);

/// A goal as the settings hold it.
fn saved_goal(tool: Tool, saved: &serde_json::Value) -> Option<Goal> {
    let goal = new_goal(saved.get("response")?.as_i64()?);
    goal.1.set(Kept::read(saved.get("goal")?, tool.regional.decimal)?);
    for (text, key) in [(goal.2, "lower"), (goal.3, "target"), (goal.4, "upper"), (goal.5, "weight"), (goal.6, "importance")] {
        if let Some(value) = saved.get(key).and_then(serde_json::Value::as_f64) {
            text.set(tool.number_words(value));
        }
    }
    Some(goal)
}

fn new_goal(column: i64) -> Goal {
    (
        RwSignal::new(column),
        RwSignal::new("maximize"),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new("1".to_owned()),
        RwSignal::new("1".to_owned()),
    )
}

/// A response's settings, none when it has no column, or an error when its numbers do not fit its goal.
fn goal_settings(tool: Tool, goal: &Goal, tracked: bool) -> Result<Option<serde_json::Value>, ()> {
    let (column, kind, lower, target, upper, weight, importance) = goal;
    let read = |text: &RwSignal<String>| if tracked { text.get() } else { text.get_untracked() };
    let column = if tracked { column.get() } else { column.get_untracked() };
    if column < 0 {
        return Ok(None);
    }
    let kind = if tracked { kind.get() } else { kind.get_untracked() };
    let value = |text: &RwSignal<String>| -> Result<Option<f64>, ()> {
        let text = read(text);
        if trim(&text).is_empty() { Ok(None) } else { number(tool, &text).map(Some).ok_or(()) }
    };
    let scale = |text: &RwSignal<String>| -> Result<f64, ()> {
        match value(text)? {
            None => Ok(1.0),
            Some(v) if (0.1..=10.0).contains(&v) => Ok(v),
            Some(_) => Err(()),
        }
    };
    let target = value(target)?.ok_or(())?;
    let (lower, upper) = (value(lower)?, value(upper)?);
    let (lower, upper) = match kind {
        "maximize" => (Some(lower.filter(|&l| l < target).ok_or(())?), None),
        "minimize" => (None, Some(upper.filter(|&u| u > target).ok_or(())?)),
        _ => (Some(lower.filter(|&l| l < target).ok_or(())?), Some(upper.filter(|&u| u > target).ok_or(())?)),
    };
    Ok(Some(json!({
        "response": column,
        "goal": kind,
        "lower": lower,
        "target": target,
        "upper": upper,
        "weight": scale(weight)?,
        "importance": scale(importance)?,
    })))
}

/// Stat › Regression › Response optimizer.
pub(crate) fn response_optimizer(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the first response and the rest the continuous predictors.
    let goals = tool.start_from(vec![new_goal(initial.first().map_or(-1, |&index| index as i64))], |saved| {
        saved.get("responses")?.as_array()?.iter().map(|goal| saved_goal(tool, goal)).collect()
    });
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().take(MOST_OPTIMIZER_CONTINUOUS).collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let model = tool.start("model", "quadratic");
    let (level_text, level) = level_of(tool);
    // A response added later belongs to the dialog, not to the add button.
    let owner = StoredValue::new(Owner::current());
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        categorical.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let responses_chosen =
        Memo::new(move |_| goals.with(|goals| goals.iter().map(|goal| goal.0.get()).filter(|&c| c >= 0).collect::<Vec<_>>()));
    // The first response whose numbers do not fit its goal, counted from 1.
    let bad_goal =
        Memo::new(move |_| goals.with(|goals| goals.iter().position(|goal| goal_settings(tool, goal, true).is_err()).map(|i| i + 1)));
    let none = Signal::derive(move || continuous.with(Vec::is_empty) && categorical.with(Vec::is_empty));
    let can_submit = Signal::derive(move || {
        let chosen = responses_chosen.get();
        let mut distinct = chosen.clone();
        distinct.sort_unstable();
        distinct.dedup();
        !chosen.is_empty()
            && distinct.len() == chosen.len()
            && bad_goal.get().is_none()
            && !none.get()
            && too_many.get().is_none()
            && level.with(|(value, _)| value.is_some())
    });
    // A column chosen as a response leaves the predictors.
    Effect::new(move |_| {
        let chosen = responses_chosen.get();
        continuous.update(|picked| picked.retain(|column| !chosen.contains(&(*column as i64))));
        categorical.update(|picked| picked.retain(|column| !chosen.contains(&(*column as i64))));
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let responses: Vec<serde_json::Value> =
                goals.with_untracked(|goals| goals.iter().filter_map(|goal| goal_settings(tool, goal, false).ok().flatten()).collect());
            tool.run(json!({
                "responses": responses,
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "model": model.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let can_add = Memo::new(move |_| goals.with(Vec::len) < MOST_OPTIMIZER_RESPONSES);
            let response_columns = usable.clone();
            let rows = move |(k, goal): (usize, Goal)| {
                let (column, kind, lower, target, upper, weight, importance) = goal;
                let n = (k + 1).to_string();
                let label = move |words: statlab_report::i18n::Localized| {
                    let n = n.clone();
                    move || tool.say(words, &[("n", &n)])
                };
                let number_box = |words, text: RwSignal<String>| {
                    text_box(tool, label(words), text, || None, Signal::stored(false), String::new, Some("decimal"))
                };
                view! {
                    <div class="tool__row">
                        {column_select(tool, label(dl::opResponseN), response_columns.clone(), column, true, None)}
                        {choice(tool, dl::opGoal, || vec![("maximize", dl::opMaximize), ("minimize", dl::opMinimize), ("target", dl::opTarget)], kind.into(), move |chosen| kind.set(chosen), || None)}
                        {number_box(dl::opLowerN, lower)}
                        {number_box(dl::opTargetN, target)}
                        {number_box(dl::opUpperN, upper)}
                        {number_box(dl::opWeightN, weight)}
                        {number_box(dl::opImportanceN, importance)}
                    </div>
                }
            };
            let numeric = usable.clone();
            let continuous_columns = Signal::derive(move || {
                let chosen = responses_chosen.get();
                categorical.with(|categorical| {
                    numeric
                        .iter()
                        .copied()
                        .filter(|&index| !chosen.contains(&(index as i64)) && !categorical.contains(&index))
                        .collect::<Vec<_>>()
                })
            });
            let categorical_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let chosen = responses_chosen.get();
                    continuous.with(|continuous| {
                        all.iter()
                            .copied()
                            .filter(|&index| !chosen.contains(&(index as i64)) && !continuous.contains(&index))
                            .collect::<Vec<_>>()
                    })
                }
            });
            let too_many_continuous = Signal::derive(move || continuous.with(Vec::len) > MOST_OPTIMIZER_CONTINUOUS);
            let continuous_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if none.get() { dl::frNoPredictor } else { dl::opContinuousHint })().to_owned()));
            let categorical_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::frCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let goals_hint = move || match bad_goal.get() {
                Some(n) => tool.say(dl::opBadGoal, &[("n", &n.to_string())]),
                None if responses_chosen.with(Vec::is_empty) => tool.t(dl::opNoResponse)().to_owned(),
                None => tool.t(dl::opResponsesHint)().to_owned(),
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::opResponses)}</legend>
                    <span class="field__hint" aria-live="polite">{goals_hint}</span>
                    <For each=move || goals.get().into_iter().enumerate() key=|(k, _)| *k children=rows />
                </fieldset>
                {move || {
                    can_add
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="button"
                                    on:click=move |_| {
                                        let make = || new_goal(-1);
                                        let goal = owner.with_value(|owner| owner.as_ref().map_or_else(make, |owner| owner.with(make)));
                                        goals.update(|goals| goals.push(goal));
                                    }
                                >
                                    {tool.t(dl::opAddResponse)}
                                </button>
                            }
                        })
                }}
                {column_picks(tool, words(tool, dl::frContinuous), continuous_columns, continuous.into(), move |picked| continuous.set(picked), continuous_hint, Signal::derive(move || none.get() || too_many_continuous.get()))}
                {column_picks(tool, words(tool, dl::frCategorical), categorical_columns, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {radios(tool, "optimizer-model", dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}
