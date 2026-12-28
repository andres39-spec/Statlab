//! Stat › Regression › Nonlinear regression (P11): a response, its predictors, a curve of the
//! catalog or the user's own formula, read as it is typed so that each number to find gets its row
//! of a start, limits and a lock, the method, the values to predict at, the confidence level and
//! what to draw.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_core::curves::{CURVES, curve as catalog_curve};
use statlab_data::js::trim;
use statlab_data::settings::{MOST_NONLINEAR_PREDICTORS, MOST_PLS_COMPONENTS, MOST_PLS_RESPONSES, MOST_REPEATED_READINGS};
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::fit_regression::MOST_LEVELS;
use statlab_report::scripts::nonlinear::{read_curve, same_parameter};
use statlab_report::views::plain::nonlinear as nl;
use statlab_report::views::test_result::render;

use super::analyses::{group_count, hint, initial_columns, number, numeric_columns, words};
use super::association_dialogs::{field_of, level_of};
use super::power_dialogs::{field, read_list};
use super::tools::{Form, Tool, check, choice, column_choice, column_picks, empty, marked, radios, text_box};

/// What is asked of one number of the curve: the texts of its start, its least and its largest
/// value, and whether it is locked.
type Asked = (RwSignal<String>, RwSignal<String>, RwSignal<String>, RwSignal<bool>);

fn nothing_asked() -> Asked {
    (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new(false))
}

/// One parameter's settings as the dialog holds them.
fn saved_asked(tool: Tool, saved: &serde_json::Value) -> Option<(String, Asked)> {
    let asked = nothing_asked();
    for (text, key) in [(asked.0, "start"), (asked.1, "lower"), (asked.2, "upper")] {
        if let Some(value) = saved.get(key).and_then(serde_json::Value::as_f64) {
            text.set(tool.number_words(value));
        }
    }
    asked.3.set(saved.get("locked").and_then(serde_json::Value::as_bool).unwrap_or(false));
    Some((saved.get("name")?.as_str()?.to_owned(), asked))
}

/// A parameter's settings: none when nothing is asked of it, or an error when what is does not fit.
fn asked_settings(tool: Tool, name: &str, asked: Asked) -> Result<Option<serde_json::Value>, ()> {
    let value = |text: RwSignal<String>| -> Result<Option<f64>, ()> {
        let text = text.get();
        if trim(&text).is_empty() { Ok(None) } else { number(tool, &text).map(Some).ok_or(()) }
    };
    let (start, lower, upper, locked) = (value(asked.0)?, value(asked.1)?, value(asked.2)?, asked.3.get());
    if locked && start.is_none() {
        return Err(());
    }
    // A locked parameter has no use for limits.
    let (lower, upper) = if locked { (None, None) } else { (lower, upper) };
    if lower.zip(upper).is_some_and(|(lower, upper)| lower >= upper) {
        return Err(());
    }
    Ok((start.is_some() || lower.is_some() || upper.is_some())
        .then(|| json!({ "name": name, "start": start, "lower": lower, "upper": upper, "locked": locked })))
}

fn curve_words(id: &str) -> Localized {
    match id {
        "rise" => nl::nlCurveRise,
        "asymptotic" => nl::nlCurveAsymptotic,
        "decay" => nl::nlCurveDecay,
        "double-decay" => nl::nlCurveDouble,
        "michaelis-menten" => nl::nlCurveMichaelis,
        "power" => nl::nlCurvePower,
        "shifted-power" => nl::nlCurveShifted,
        "logistic" => nl::nlCurveLogistic,
        "logistic4" => nl::nlCurveLogistic4,
        "gompertz" => nl::nlCurveGompertz,
        "weibull" => nl::nlCurveWeibull,
        "hill" => nl::nlCurveHill,
        "gaussian" => nl::nlCurveGaussian,
        "lorentzian" => nl::nlCurveLorentzian,
        _ => nl::nlCurveOwn,
    }
}

/// Stat › Regression › Nonlinear regression.
pub(crate) fn nonlinear(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest its predictors.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let predictors = tool.start("predictors", initial.iter().skip(1).copied().take(MOST_NONLINEAR_PREDICTORS).collect::<Vec<_>>());
    let curve = tool.start("curve", "rise");
    let formula = tool.start("formula", String::new());
    let asked = tool.start_from(Vec::new(), |saved| {
        saved.get("parameters")?.as_array()?.iter().map(|one| saved_asked(tool, one)).collect::<Option<Vec<(String, Asked)>>>()
    });
    let method = tool.start("method", "gauss-newton");
    let predict_text = tool.start("predict", String::new());
    let predict = read_list(tool, predict_text, f64::is_finite, dl::pwListInvalid);
    let predict_rows = tool.start("predictRows", false);
    let (level_text, level) = level_of(tool);
    let (show_ci, show_pi, residuals) = (tool.start("showCi", true), tool.start("showPi", true), tool.start("residuals", true));
    // A row of a parameter typed later belongs to the dialog, not to the text box.
    let owner = StoredValue::new(Owner::current());
    let own = Signal::derive(move || curve.get() == "own");
    // The numbers to find, once the formula reads, or what is wrong with it.
    let names: Memo<Result<Vec<String>, String>> = Memo::new(move |_| {
        let chosen = predictors.get();
        let response = usize::try_from(response.get()).unwrap_or(usize::MAX);
        let read = formula.with(|formula| read_curve(&tool.worksheet().worksheet, response, &chosen, curve.get(), formula));
        read.map(|read| read.expression.parameters)
    });
    Effect::new(move |_| {
        let Ok(names) = names.get() else { return };
        let missing: Vec<String> = asked
            .with_untracked(|asked| names.into_iter().filter(|name| !asked.iter().any(|(own, _)| same_parameter(own, name))).collect());
        for name in missing {
            let one = owner.with_value(|owner| owner.as_ref().map_or_else(nothing_asked, |owner| owner.with(nothing_asked)));
            asked.update(|asked| asked.push((name, one)));
        }
    });
    let asked_of = move |name: &str| asked.with(|asked| asked.iter().find(|(own, _)| same_parameter(own, name)).map(|(_, one)| *one));
    // The first parameter whose numbers do not fit.
    let bad = Memo::new(move |_| {
        names.get().ok()?.into_iter().find(|name| asked_of(name).is_some_and(|one| asked_settings(tool, name, one).is_err()))
    });
    let one = Signal::derive(move || predictors.with(Vec::len) == 1);
    let wrong_count = Signal::derive(move || match predictors.with(Vec::len) {
        0 => Some(dl::nldNoPredictor),
        1 => None,
        _ if !own.get() => Some(dl::nldOnePredictor),
        count if count > MOST_NONLINEAR_PREDICTORS => Some(dl::nldPredictorsHint),
        _ => None,
    });
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && wrong_count.get().is_none()
            && names.with(Result::is_ok)
            && bad.with(Option::is_none)
            && level.with(|(value, _)| value.is_some())
            && (!one.get() || predict.with(|(_, error)| error.is_none()))
    });
    // The response leaves the predictors.
    Effect::new(move |_| {
        let chosen = response.get();
        predictors.update(|picked| picked.retain(|&column| column as i64 != chosen));
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let names = names.get_untracked().unwrap_or_default();
            let parameters: Vec<serde_json::Value> = untrack(|| {
                names.iter().filter_map(|name| asked_of(name).and_then(|one| asked_settings(tool, name, one).ok().flatten())).collect()
            });
            let single = one.get_untracked();
            tool.run(json!({
                "response": response.get_untracked(),
                "predictors": predictors.get_untracked(),
                "curve": curve.get_untracked(),
                "formula": if own.get_untracked() { formula.with_untracked(|text| trim(text).to_owned()) } else { String::new() },
                "parameters": parameters,
                "method": method.get_untracked(),
                "predict": if single { predict.get_untracked().0.unwrap_or_default() } else { Vec::new() },
                "predictRows": predict_rows.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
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
            let numeric = usable.clone();
            let predictor_columns = Signal::derive(move || {
                let chosen = response.get();
                numeric.iter().copied().filter(|&index| index as i64 != chosen).collect::<Vec<_>>()
            });
            let predictors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(wrong_count.get().unwrap_or(dl::nldPredictorsHint))().to_owned()));
            let curves =
                || CURVES.iter().map(|curve| (curve.id, curve_words(curve.id))).chain([("own", nl::nlCurveOwn)]).collect::<Vec<_>>();
            let curve_hint = move || catalog_curve(curve.get()).map(|curve| format!("Y = {}", curve.formula));
            // A formula is wrong once something is typed and the predictors are chosen.
            let formula_problem = Signal::derive(move || {
                let typed = formula.with(|formula| !trim(formula).is_empty());
                let problem = names.with(|names| names.as_ref().err().cloned());
                problem.filter(|_| typed && wrong_count.get().is_none()).map(|why| engine_error(&why, tool.lang.get()))
            });
            let formula_missing =
                Signal::derive(move || formula.with(|formula| trim(formula).is_empty()) || formula_problem.get().is_some());
            let formula_hint = move || Some(formula_problem.get().unwrap_or_else(|| tool.t(dl::nldFormulaHint)().to_owned()));
            let predict_problem = Signal::derive(move || predict.with(|(_, error)| error.clone()));
            let rows = move |name: String| {
                let Some((start, lower, upper, locked)) = asked_of(&name) else { return ().into_any() };
                let label = {
                    let name = name.clone();
                    move |words: Localized| {
                        let name = name.clone();
                        move || tool.say(words, &[("name", &name)])
                    }
                };
                let what = {
                    let name = name.clone();
                    move || {
                        let place = names.with(|names| names.as_ref().ok()?.iter().position(|own| *own == name))?;
                        let predictor = predictors.with(|picked| picked.first().copied())?;
                        let worksheet = &tool.worksheet().worksheet;
                        let called = statlab_report::scripts::descriptive::variable_name(worksheet, predictor);
                        let meaning = nl::meaning(curve.get(), place, &json!(called));
                        render(&[meaning], 0.0, tool.regional, tool.lang.get()).pop().map(|what| format!("{name}: {what}"))
                    }
                };
                let lock = label(dl::nldLock);
                let box_of = |words, text: RwSignal<String>| {
                    let unused = Signal::derive(move || locked.get() && words != dl::nldStart);
                    let field = text_box(tool, label(words), text, || None, Signal::stored(false), String::new, Some("decimal"));
                    view! { <div class="field" hidden=move || unused.get()>{field}</div> }
                };
                view! {
                    {move || what().map(|what| view! { <p class="field__hint">{what}</p> })}
                    <div class="tool__row">{box_of(dl::nldStart, start)} {box_of(dl::nldLeast, lower)} {box_of(dl::nldMost, upper)}</div>
                    <label class="field field--check">
                        <input type="checkbox" prop:checked=move || locked.get() on:change=move |event| locked.set(event_target_checked(&event)) />
                        <span>{lock}</span>
                    </label>
                }
                .into_any()
            };
            let any_asked = asked.with_untracked(|asked| !asked.is_empty());
            let more_hint = move || match bad.get() {
                Some(name) => tool.say(dl::nldBad, &[("name", &name)]),
                None => tool.t(dl::nldMoreHint)().to_owned(),
            };
            view! {
                {column_choice(tool, words(tool, dl::flResponse), columns, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::flResponseHint))}
                {column_picks(tool, words(tool, dl::nldPredictors), predictor_columns, predictors.into(), move |picked| predictors.set(picked), predictors_hint, Signal::derive(move || wrong_count.get().is_some()))}
                {choice(tool, dl::nldCurve, curves, curve.into(), move |chosen| curve.set(chosen), curve_hint)}
                {move || own.get().then(|| text_box(tool, words(tool, dl::nldFormula), formula, formula_hint, formula_missing, marked(false, formula_missing), None))}
                <details class="floor-setup__more" open=any_asked>
                    <summary>{tool.t(dl::nldMore)}</summary>
                    <p class="field__hint" aria-live="polite">{more_hint}</p>
                    <For each=move || names.get().unwrap_or_default() key=|name| name.clone() children=rows />
                    {radios(tool, "nonlinear-method", dl::nldMethod, &[("gauss-newton", dl::nldGauss), ("levenberg-marquardt", dl::nldMarquardt)], method)}
                </details>
                {move || one.get().then(|| field(tool, dl::flPredict, predict_text, predict_problem, Some(dl::flPredictHint)))}
                {check(tool, dl::nldPredictRows, predict_rows)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::flShowCi, show_ci)}
                {check(tool, dl::flShowPi, show_pi)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// Stat › Regression › Orthogonal regression: the readings of two instruments, a column each or one
/// for each repeat, how far each errs against the other, whether they measure the same thing, and
/// where to read the line.
pub(crate) fn orthogonal(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    let response = tool.start("response", initial.first().copied().into_iter().collect::<Vec<_>>());
    let predictor = tool.start("predictor", initial.get(1).copied().into_iter().collect::<Vec<_>>());
    let source = tool.start_from("given", |saved| Some(if saved.get("ratio")?.is_null() { "repeats" } else { "given" }));
    let ratio_text = tool.start("ratio", "1".to_owned());
    let compare = tool.start("compare", true);
    let at_text = tool.start("at", String::new());
    let at = read_list(tool, at_text, f64::is_finite, dl::pwListInvalid);
    let (level_text, level) = level_of(tool);
    let (least_squares, residuals) = (tool.start("leastSquares", true), tool.start("residuals", true));
    let ratio = Memo::new(move |_| ratio_text.with(|text| number(tool, text)).filter(|ratio| *ratio > 0.0 && ratio.is_finite()));
    let count = move |picked: RwSignal<Vec<usize>>| Signal::derive(move || !(1..=MOST_REPEATED_READINGS).contains(&picked.with(Vec::len)));
    let (bad_response, bad_predictor) = (count(response), count(predictor));
    // Repeats of both to estimate the ratio from.
    let too_few = Signal::derive(move || source.get() == "repeats" && (response.with(Vec::len) < 2 || predictor.with(Vec::len) < 2));
    let can_submit = Signal::derive(move || {
        !bad_response.get()
            && !bad_predictor.get()
            && !too_few.get()
            && (source.get() == "repeats" || ratio.get().is_some())
            && level.with(|(value, _)| value.is_some())
            && at.with(|(_, error)| error.is_none())
    });
    // A column holds one instrument's readings: the one it was given to last.
    let chosen = move |picked: Vec<usize>, own: RwSignal<Vec<usize>>, other: RwSignal<Vec<usize>>| {
        other.update(|other| other.retain(|column| !picked.contains(column)));
        own.set(picked);
    };
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "predictor": predictor.get_untracked(),
                "ratio": if source.get_untracked() == "repeats" { None } else { ratio.get_untracked() },
                "compare": compare.get_untracked(),
                "at": at.get_untracked().0.unwrap_or_default(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "leastSquares": least_squares.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let ratio_problem = Signal::derive(move || ratio.get().is_none().then(|| tool.t(dl::ordRatioBad)().to_owned()));
            let source_hint = move || tool.t(if too_few.get() { dl::ordTooFew } else { dl::ordRepeatsHint })();
            let at_problem = Signal::derive(move || at.with(|(_, error)| error.clone()));
            view! {
                {column_picks(tool, words(tool, dl::ordResponse), columns, response.into(), move |picked| chosen(picked, response, predictor), hint(tool, dl::ordColumnsHint), bad_response)}
                {column_picks(tool, words(tool, dl::ordPredictor), columns, predictor.into(), move |picked| chosen(picked, predictor, response), hint(tool, dl::ordColumnsHint), bad_predictor)}
                {radios(tool, "orthogonal-ratio", dl::ordSource, &[("given", dl::ordGiven), ("repeats", dl::ordRepeats)], source)}
                {move || if source.get() == "given" {
                    field(tool, dl::ordRatio, ratio_text, ratio_problem, Some(dl::ordRatioHint))
                } else {
                    view! { <p class="field__hint" aria-live="polite">{source_hint}</p> }.into_any()
                }}
                {check(tool, dl::ordCompare, compare)}
                {field(tool, dl::ordAt, at_text, at_problem, Some(dl::ordAtHint))}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::ordLeastSquares, least_squares)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// Partial least squares: responses, predictors that may move together or outnumber the rows, how
/// rows are left out to choose the number of components, and what to give.
pub(crate) fn partial_least_squares(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response and the rest the continuous predictors.
    let responses = tool.start("responses", initial.first().copied().into_iter().collect::<Vec<_>>());
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let validation = tool.start("validation", "one");
    let (size_text, groups) = (tool.start("size", "5".to_owned()), tool.start("groups", -1_i64));
    let components_text = tool.start("components", String::new());
    let (predict, listed, residuals) = (tool.start("predict", false), tool.start("listed", false), tool.start("residuals", true));
    let (level_text, level) = level_of(tool);
    let whole = move |text: &str, most: f64| number(tool, text).filter(|k| *k >= 1.0 && *k <= most && k.fract() == 0.0);
    let size = Memo::new(move |_| size_text.with(|text| whole(text, 1e6)));
    // Blank for as many as are usually tried; `Err` for what is not a number of components.
    let components = Memo::new(move |_| {
        components_text
            .with(|text| if trim(text).is_empty() { Ok(None) } else { whole(text, MOST_PLS_COMPONENTS as f64).map(Some).ok_or(()) })
    });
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
    let bad_responses = Signal::derive(move || !(1..=MOST_PLS_RESPONSES).contains(&responses.with(Vec::len)));
    let none = Signal::derive(move || continuous.with(Vec::is_empty) && categorical.with(Vec::is_empty));
    let no_groups = Signal::derive(move || validation.get() == "groups" && groups.get() < 0);
    let can_submit = Signal::derive(move || {
        !bad_responses.get()
            && !none.get()
            && too_many.get().is_none()
            && !no_groups.get()
            && (validation.get() != "runs" || size.get().is_some())
            && components.get().is_ok()
            && level.with(|(value, _)| value.is_some())
    });
    // A column has one part in the model: the one it was given last.
    let chosen = move |picked: Vec<usize>, own: RwSignal<Vec<usize>>| {
        for other in [responses, continuous, categorical].into_iter().filter(|other| *other != own) {
            if other.with_untracked(|other| other.iter().any(|column| picked.contains(column))) {
                other.update(|other| other.retain(|column| !picked.contains(column)));
            }
        }
        own.set(picked);
    };
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "responses": responses.get_untracked(),
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "components": components.get_untracked().ok().flatten(),
                "validation": validation.get_untracked(),
                "size": size.get_untracked().unwrap_or(5.0),
                "groups": groups.get_untracked(),
                "predict": predict.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "listed": listed.get_untracked(),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let (numeric, every) = (Signal::stored(usable.clone()), Signal::stored(all.clone()));
            let continuous_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if none.get() { dl::frNoPredictor } else { dl::pldContinuousHint })().to_owned()));
            let categorical_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::frCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let size_problem = Signal::derive(move || size.get().is_none().then(|| tool.t(dl::pldSizeBad)().to_owned()));
            let components_problem = Signal::derive(move || components.get().is_err().then(|| tool.t(dl::pldComponentsBad)().to_owned()));
            view! {
                {column_picks(tool, words(tool, dl::pldResponses), numeric, responses.into(), move |picked| chosen(picked, responses), hint(tool, dl::pldResponsesHint), bad_responses)}
                {column_picks(tool, words(tool, dl::frContinuous), numeric, continuous.into(), move |picked| chosen(picked, continuous), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), every, categorical.into(), move |picked| chosen(picked, categorical), categorical_hint, bad_categorical)}
                {radios(
                    tool,
                    "pls-validation",
                    dl::pldValidation,
                    &[("one", dl::pldOne), ("runs", dl::pldRuns), ("groups", dl::pldGroups), ("none", dl::pldNone)],
                    validation,
                )}
                {move || (validation.get() == "runs").then(|| field(tool, dl::pldSize, size_text, size_problem, None))}
                {move || (validation.get() == "groups").then(|| {
                    let note = move || tool.t(if no_groups.get() { dl::pldNoGroups } else { dl::pldGroupsHint })().to_owned();
                    column_choice(tool, words(tool, dl::pldGroupsColumn), every, groups.into(), move |chosen| groups.set(chosen), true, Some(Box::new(note)))
                })}
                {move || {
                    let (label, note) =
                        if validation.get() == "none" { (dl::pldComponents, dl::pldComponentsHint) } else { (dl::pldMost, dl::pldMostHint) };
                    field(tool, label, components_text, components_problem, Some(note))
                }}
                {check(tool, dl::pldPredict, predict)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::pldListed, listed)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}
