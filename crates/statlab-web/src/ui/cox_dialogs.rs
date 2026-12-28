//! Stat › Reliability/Survival › Cox regression (P11): each unit's time, the column that says
//! whether it failed or was still running (with the value for the latter, read from the column when
//! it can be), when it came under watch, the continuous and categorical predictors with the model
//! on them, strata, clusters, how failures at the same time are handled, the time scale of the test
//! of proportional hazards, the level, the times to give the survival at, the residual plots and the
//! rows to predict.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::basic_tests::label;
use statlab_report::scripts::cox::running_value;
use statlab_report::scripts::fit_regression::MOST_LEVELS;

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, level_of};
use super::power_dialogs::{field, read_list};
use super::tools::{Form, Hint, Tool, check, choice, column_choice, column_picks, empty, marked, radios, text_box};

/// The most columns of strata.
const MOST_STRATA: usize = 2;

/// The most times the survival is given at.
const MOST_TIMES: usize = 50;

/// What the status column says: no column, the value it takes for still running, one that must be
/// typed, or too many values.
#[derive(Clone, PartialEq)]
enum Status {
    None,
    Reads(String),
    Ask,
    Many(usize),
}

/// Cox regression.
pub(crate) fn cox(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the time and the rest the continuous predictors.
    let time = tool.start("time", initial.first().map_or(-1, |&index| index as i64));
    let status = tool.start("status", -1_i64);
    let censored = tool.start("censored", String::new());
    let start = tool.start("start", -1_i64);
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let model = tool.start("model", "linear");
    let strata = tool.start("strata", Vec::<usize>::new());
    let cluster = tool.start("cluster", -1_i64);
    let ties = tool.start("ties", "efron");
    let transform = tool.start("transform", "km");
    let (level_text, level) = level_of(tool);
    let times_text = tool.start("times", String::new());
    let times = read_list(tool, times_text, |t| t.is_finite() && t >= 0.0, dl::coxTimesInvalid);
    let residuals = tool.start("residuals", true);
    let predict = tool.start("predict", false);

    let ending = Memo::new(move |_| {
        let column = status.get();
        if column < 0 {
            return Status::None;
        }
        let worksheet = &tool.worksheet().worksheet;
        let labels: Vec<Option<String>> = worksheet.columns[column as usize].values.iter().map(label).collect();
        let mut seen: Vec<&String> = labels.iter().flatten().collect();
        seen.sort();
        seen.dedup();
        if seen.len() > 2 {
            return Status::Many(seen.len());
        }
        running_value(&labels).map_or(Status::Ask, Status::Reads)
    });
    let ending_ok = Signal::derive(move || match ending.get() {
        Status::None | Status::Reads(_) => true,
        Status::Ask => censored.with(|text| !trim(text).is_empty()),
        Status::Many(_) => false,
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
    let strata_bad = Signal::derive(move || strata.with(Vec::len) > MOST_STRATA);
    let times_bad =
        Signal::derive(move || times.with(|(values, error)| error.is_some() || values.as_ref().is_some_and(|v| v.len() > MOST_TIMES)));
    let can_submit = Signal::derive(move || {
        time.get() >= 0
            && ending_ok.get()
            && !none.get()
            && too_many.get().is_none()
            && !strata_bad.get()
            && !times_bad.get()
            && level.with(|(value, _)| value.is_some())
    });
    // A column chosen in one place leaves the others: the time first, then the status, the start and
    // the predictors.
    Effect::new(move |_| {
        let singles = [time.get(), status.get(), start.get()];
        if singles[1] >= 0 && singles[1] == singles[0] {
            status.set(-1);
        }
        if singles[2] >= 0 && singles[..2].contains(&singles[2]) {
            start.set(-1);
        }
        if cluster.get() >= 0 && cluster.get() == singles[0] {
            cluster.set(-1);
        }
        let taken = move |column: &usize| singles.contains(&(*column as i64));
        for picks in [continuous, categorical, strata] {
            if picks.with(|picked| picked.iter().any(taken)) {
                picks.update(|picked| picked.retain(|column| !taken(column)));
            }
        }
    });
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            let typed = trim(&censored.get_untracked()).to_owned();
            let given = status.get_untracked() >= 0 && !typed.is_empty();
            tool.run(json!({
                "time": time.get_untracked(),
                "start": start.get_untracked(),
                "status": status.get_untracked(),
                "censored": if given { json!(typed) } else { Value::Null },
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "model": model.get_untracked(),
                "strata": strata.get_untracked(),
                "cluster": cluster.get_untracked(),
                "ties": ties.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "transform": transform.get_untracked(),
                "times": times.get_untracked().0.unwrap_or_default(),
                "residuals": residuals.get_untracked(),
                "predict": predict.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let numeric = Signal::stored(usable.clone());
            // The columns not taken by another part, but for `own`'s.
            let free = move |from: Vec<usize>, own: RwSignal<Vec<usize>>| {
                Signal::derive(move || {
                    let singles = [time.get(), status.get(), start.get()];
                    let picked: Vec<usize> =
                        [continuous, categorical, strata].into_iter().filter(|picks| *picks != own).flat_map(|picks| picks.get()).collect();
                    let open = |index: &usize| !singles.contains(&(*index as i64)) && !picked.contains(index);
                    from.iter().copied().filter(open).collect::<Vec<_>>()
                })
            };
            let status_columns = Signal::derive({
                let all = all.clone();
                move || all.iter().copied().filter(|&index| index as i64 != time.get()).collect::<Vec<_>>()
            });
            let start_columns = Signal::derive({
                let usable = usable.clone();
                move || usable.iter().copied().filter(|&index| ![time.get(), status.get()].contains(&(index as i64))).collect::<Vec<_>>()
            });
            let cluster_columns = Signal::derive({
                let all = all.clone();
                move || all.iter().copied().filter(|&index| index as i64 != time.get()).collect::<Vec<_>>()
            });
            let status_hint: Hint = Some(Box::new(move || match ending.get() {
                Status::Many(count) => tool.say(dl::coxCensoredTooMany, &[("count", &count.to_string())]),
                _ => tool.t(dl::coxStatusHint)().to_owned(),
            }));
            let running_part = move || {
                matches!(ending.get(), Status::Reads(_) | Status::Ask).then(|| {
                    let bad = Signal::derive(move || !ending_ok.get());
                    let hint = move || {
                        Some(match ending.get() {
                            Status::Reads(value) => tool.say(dl::coxCensoredHint, &[("value", &value)]),
                            _ => tool.t(dl::coxCensoredAsk)().to_owned(),
                        })
                    };
                    text_box(tool, words(tool, dl::coxCensored), censored, hint, bad, marked(false, bad), None)
                })
            };
            let continuous_hint: Hint =
                Some(Box::new(move || tool.t(if none.get() { dl::frNoPredictor } else { dl::coxContinuousHint })().to_owned()));
            let categorical_hint: Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::frCategoricalHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_categorical = Signal::derive(move || too_many.get().is_some());
            let strata_hint: Hint =
                Some(Box::new(move || tool.t(if strata_bad.get() { dl::coxStrataMany } else { dl::coxStrataHint })().to_owned()));
            let times_problem = Signal::derive(move || {
                times_bad.get().then(|| times.with(|(_, error)| error.clone()).unwrap_or_else(|| tool.t(dl::coxTimesInvalid)().to_owned()))
            });
            view! {
                {column_choice(tool, words(tool, dl::coxTime), numeric, time.into(), move |chosen| time.set(chosen), false, hint(tool, dl::coxTimeHint))}
                {column_choice(tool, words(tool, dl::coxStatus), status_columns, status.into(), move |chosen| status.set(chosen), true, status_hint)}
                {running_part}
                {column_choice(tool, words(tool, dl::coxStart), start_columns, start.into(), move |chosen| start.set(chosen), true, hint(tool, dl::coxStartHint))}
                {column_picks(tool, words(tool, dl::frContinuous), free(usable.clone(), continuous), continuous.into(), move |picked| continuous.set(picked), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), free(all.clone(), categorical), categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad_categorical)}
                {radios(tool, "cox-model", dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {column_picks(tool, words(tool, dl::coxStrata), free(all.clone(), strata), strata.into(), move |picked| strata.set(picked), strata_hint, strata_bad)}
                {column_choice(tool, words(tool, dl::coxCluster), cluster_columns, cluster.into(), move |chosen| cluster.set(chosen), true, hint(tool, dl::coxClusterHint))}
                {choice(
                    tool,
                    dl::coxTies,
                    || vec![("efron", dl::coxTiesEfron), ("breslow", dl::coxTiesBreslow), ("exact", dl::coxTiesExact)],
                    ties.into(),
                    move |chosen| ties.set(chosen),
                    move || Some(tool.t(dl::coxTiesHint)().to_owned()),
                )}
                {choice(
                    tool,
                    dl::coxTransform,
                    || {
                        vec![
                            ("km", dl::coxTransformKm),
                            ("identity", dl::coxTransformIdentity),
                            ("log", dl::coxTransformLog),
                            ("rank", dl::coxTransformRank),
                        ]
                    },
                    transform.into(),
                    move |chosen| transform.set(chosen),
                    move || Some(tool.t(dl::coxTransformHint)().to_owned()),
                )}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {field(tool, dl::coxTimes, times_text, times_problem, Some(dl::coxTimesHint))}
                {check(tool, dl::coxResiduals, residuals)}
                {check(tool, dl::coxPredict, predict)}
            }
            .into_any()
        }),
    }
}
