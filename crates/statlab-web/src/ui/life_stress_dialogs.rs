//! Stat › Reliability/Survival › Accelerated life testing: the lives (with a status, or the looks
//! that found each unit failed), the distribution, one or two stresses with how life goes with
//! each and their values in ordinary use, the percents and times to answer for, and the shape or
//! scale if known. Regression with life data: the lives, the distribution, the continuous and
//! categorical predictors and the model's terms. Probit analysis: the units that gave way of those
//! tried at each stress (or one unit's outcome a row), groups, the distribution of the strengths,
//! the units that give way on their own, and the percents and stresses to answer for (P11).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_data::worksheet::ColumnType;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::fit_regression::MOST_LEVELS;
use statlab_report::scripts::life_stress::{failed_by_default, status_labels};
use statlab_report::scripts::probit_analysis::gave_way_by_default;

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{Read, field_of, level_of, read};
use super::power_dialogs::{List, field, read_list};
use super::tools::{Form, Tool, check, choice, column_choice, column_picks, empty, marked, radios, text_box};

/// The most groups a probit analysis compares.
const MOST_GROUPS: usize = 50;

/// The distributions of lives, as the settings name them.
const FAMILIES: [(&str, Localized); 8] = [
    ("weibull", dl::lstFamilyWeibull),
    ("lognormal", dl::lstFamilyLognormal),
    ("exponential", dl::lstFamilyExponential),
    ("loglogistic", dl::lstFamilyLoglogistic),
    ("normal", dl::lstFamilyNormal),
    ("logistic", dl::lstFamilyLogistic),
    ("smallest-extreme", dl::lstFamilySmallest),
    ("largest-extreme", dl::lstFamilyLargest),
];

const RELATIONS: [(&str, Localized); 4] =
    [("arrhenius", dl::altRelArrhenius), ("inverse", dl::altRelInverse), ("power", dl::altRelPower), ("linear", dl::altRelLinear)];

/// Whether a distribution takes times above 0.
fn of_logs(family: &str) -> bool {
    matches!(family, "weibull" | "lognormal" | "exponential" | "loglogistic")
}

/// The columns that hold data.
fn filled_columns(tool: Tool) -> Vec<usize> {
    let worksheet = &tool.worksheet().worksheet;
    worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
}

/// The columns of a list that no other choice of the dialog has taken.
fn apart(columns: Vec<usize>, taken: impl Fn() -> Vec<i64> + Send + Sync + 'static) -> Signal<Vec<usize>> {
    Signal::derive(move || {
        let taken = taken();
        columns.iter().copied().filter(|&index| !taken.contains(&(index as i64))).collect()
    })
}

/// A column's choice.
fn place(tool: Tool, label: Localized, columns: Signal<Vec<usize>>, value: RwSignal<i64>, optional: bool, note: Localized) -> AnyView {
    column_choice(tool, words(tool, label), columns, value.into(), move |chosen| value.set(chosen), optional, hint(tool, note))
}

/// The numbers of a list box, or none when they are wrong; an empty box is an empty list.
fn given_list(list: Memo<List>) -> Vec<f64> {
    list.with_untracked(|(values, _)| values.clone().unwrap_or_default())
}

fn wrong(list: Memo<List>) -> bool {
    list.with(|(_, error)| error.is_some())
}

fn list_field(tool: Tool, label: Localized, text: RwSignal<String>, list: Memo<List>, note: Localized) -> AnyView {
    field(tool, label, text, Signal::derive(move || list.with(|(_, error)| error.clone())), Some(note))
}

/// The choices that both life commands share.
#[derive(Clone, Copy)]
struct Lives {
    times: RwSignal<i64>,
    ends: RwSignal<i64>,
    status: RwSignal<i64>,
    failed: RwSignal<String>,
    frequency: RwSignal<i64>,
    family: RwSignal<&'static str>,
    given_text: RwSignal<String>,
    given: Memo<Read>,
    percents_text: RwSignal<String>,
    percents: Memo<List>,
    asked_text: RwSignal<String>,
    asked: Memo<List>,
    level_text: RwSignal<String>,
    level: Memo<Read>,
    residuals: RwSignal<bool>,
    /// What is wrong with the status that means failed, if anything.
    failed_wrong: Memo<Option<String>>,
}

impl Lives {
    fn new(tool: Tool, first: i64) -> Lives {
        let times = tool.start("times", first);
        let (ends, status) = (tool.start("ends", -1_i64), tool.start("status", -1_i64));
        let failed = tool.start("failed", String::new());
        let frequency = tool.start("frequency", -1_i64);
        let family = tool.start("family", "weibull");
        let given_text = tool.start("given", String::new());
        let given = read(tool, given_text, |value| value > 0.0 && value.is_finite(), dl::lstGivenInvalid);
        let percents_text = tool.start("percents", "1; 5; 10; 50".to_owned());
        let percents = read_list(tool, percents_text, |p| p > 0.0 && p < 100.0, dl::lstPercentsInvalid);
        let asked_text = tool.start("survivalAt", String::new());
        let asked = read_list(tool, asked_text, move |t| t.is_finite() && (t > 0.0 || !of_logs(family.get())), dl::lstTimesAskedInvalid);
        let (level_text, level) = level_of(tool);
        let residuals = tool.start("residuals", true);
        // The looks say how each unit ended, so they leave no use for a status.
        Effect::new(move |_| {
            if ends.get() >= 0 && status.get_untracked() >= 0 {
                status.set(-1);
            }
        });
        let failed_wrong = Memo::new(move |_| {
            let column = usize::try_from(status.get()).ok()?;
            let labels = status_labels(&tool.worksheet().worksheet, column);
            let typed = trim(&failed.get()).to_owned();
            let shown = shown_labels(&labels);
            if typed.is_empty() {
                return failed_by_default(&labels).is_none().then(|| tool.say(dl::lstFailedMissing, &[("values", &shown)]));
            }
            (!labels.contains(&typed)).then(|| tool.say(dl::lstFailedUnknown, &[("value", &typed), ("values", &shown)]))
        });
        Lives {
            times,
            ends,
            status,
            failed,
            frequency,
            family,
            given_text,
            given,
            percents_text,
            percents,
            asked_text,
            asked,
            level_text,
            level,
            residuals,
            failed_wrong,
        }
    }

    fn taken(self) -> [i64; 4] {
        [self.times.get(), self.ends.get(), self.status.get(), self.frequency.get()]
    }

    fn ready(self) -> bool {
        self.times.get() >= 0
            && self.failed_wrong.with(Option::is_none)
            && (self.family.get() == "exponential" || self.given.with(|(_, error)| error.is_none()))
            && !wrong(self.percents)
            && !wrong(self.asked)
            && self.level.with(|(value, _)| value.is_some())
    }

    /// The settings both share, with the command's own.
    fn settings(self, more: Value) -> Value {
        let typed = trim(&self.failed.get_untracked()).to_owned();
        let known = self.status.get_untracked() >= 0 && !typed.is_empty();
        let given = self.given.with_untracked(|(value, _)| *value).filter(|_| self.family.get_untracked() != "exponential");
        let mut settings = json!({
            "times": self.times.get_untracked(),
            "ends": self.ends.get_untracked(),
            "status": self.status.get_untracked(),
            "failed": if known { json!(typed) } else { Value::Null },
            "frequency": self.frequency.get_untracked(),
            "family": self.family.get_untracked(),
            "given": given,
            "percents": given_list(self.percents),
            "survivalAt": given_list(self.asked),
            "level": self.level.get_untracked().0.unwrap_or(95.0) / 100.0,
            "residuals": self.residuals.get_untracked(),
        });
        if let (Some(into), Value::Object(more)) = (settings.as_object_mut(), more) {
            into.extend(more);
        }
        settings
    }

    /// The columns of the lives and their distribution; `others` are the columns the command's own
    /// choices take.
    fn columns(self, tool: Tool, others: impl Fn() -> Vec<i64> + Copy + Send + Sync + 'static) -> AnyView {
        let numeric = numeric_columns(&tool.worksheet().worksheet);
        let list = |columns: &[usize], mine: usize| {
            apart(columns.to_vec(), move || {
                let own = self.taken();
                own.iter().enumerate().filter(|&(k, _)| k != mine).map(|(_, &c)| c).chain(others()).filter(|&c| c >= 0).collect()
            })
        };
        // A status may be words or numbers.
        let any = filled_columns(tool);
        let (times, ends, status, frequency) = (list(&numeric, 0), list(&numeric, 1), list(&any, 2), list(&numeric, 3));
        let times_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
            Some(Box::new(move || tool.t(if self.ends.get() >= 0 { dl::lstTimesHintLooks } else { dl::lstTimesHint })().to_owned()));
        let time_columns = column_choice(
            tool,
            words(tool, dl::lstTimesField),
            times,
            self.times.into(),
            move |chosen| self.times.set(chosen),
            false,
            times_hint,
        );
        let status_part = move || {
            (self.ends.get() < 0).then(|| {
                let bad = Signal::derive(move || self.failed_wrong.with(Option::is_some));
                let failed_hint = move || {
                    self.failed_wrong.get().or_else(|| {
                        let column = usize::try_from(self.status.get()).ok()?;
                        let value = failed_by_default(&status_labels(&tool.worksheet().worksheet, column))?;
                        Some(tool.say(dl::lstFailedHint, &[("value", &value)]))
                    })
                };
                view! {
                    {place(tool, dl::lstStatusField, status, self.status, true, dl::lstStatusHint)}
                    {move || {
                        (self.status.get() >= 0).then(|| {
                            text_box(tool, words(tool, dl::lstFailedField), self.failed, failed_hint, bad, marked(true, bad), None)
                        })
                    }}
                }
            })
        };
        view! {
            {time_columns}
            {status_part}
            {place(tool, dl::lstEndsField, ends, self.ends, true, dl::lstEndsHint)}
            {place(tool, dl::lstFrequencyField, frequency, self.frequency, true, dl::lstFrequencyHint)}
            {choice(tool, dl::lstFamilyField, || FAMILIES.to_vec(), self.family.into(), move |chosen| self.family.set(chosen), || None)}
        }
        .into_any()
    }

    /// What the fit is asked for.
    fn asked(self, tool: Tool) -> AnyView {
        let given = move || {
            (self.family.get() != "exponential").then(|| {
                let label = if self.family.get() == "weibull" { dl::lstGivenShape } else { dl::lstGivenScale };
                field_of(tool, label, self.given_text, self.given, Some(dl::lstGivenHint), false)
            })
        };
        view! {
            {list_field(tool, dl::lstPercentsField, self.percents_text, self.percents, dl::lstPercentsHint)}
            {list_field(tool, dl::lstTimesAskedField, self.asked_text, self.asked, dl::lstTimesAskedHint)}
            {given}
            {field_of(tool, dl::meansLevelField, self.level_text, self.level, None, true)}
            {check(tool, dl::lstResidualsField, self.residuals)}
        }
        .into_any()
    }
}

/// The first few values of a status, for a message.
fn shown_labels(labels: &[String]) -> String {
    let mut shown: Vec<&str> = labels.iter().take(6).map(String::as_str).collect();
    if labels.len() > shown.len() {
        shown.push("…");
    }
    shown.join(", ")
}

/// Whether a relation takes a stress.
fn takes(relation: &str, stress: f64) -> bool {
    stress.is_finite()
        && match relation {
            "arrhenius" | "inverse" => stress > -273.15,
            "power" => stress > 0.0,
            _ => true,
        }
}

/// Stat › Reliability/Survival › Accelerated life testing.
pub(crate) fn accelerated_life(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    let at = |k: usize| initial.get(k).map_or(-1, |&index| index as i64);
    let lives = Lives::new(tool, at(0));
    let stress = tool.start("stress", at(1));
    let relation = tool.start("relation", "arrhenius");
    let design_text = tool.start("design", String::new());
    let design = read_list(tool, design_text, move |s| takes(relation.get(), s), dl::altDesignInvalid);
    let second = tool.start("stress2", -1_i64);
    let relation2 = tool.start("relation2", "power");
    let design2_text = tool.start("design2", String::new());
    let design2 = read_list(tool, design2_text, move |s| takes(relation2.get(), s), dl::altDesignInvalid);
    let interaction = tool.start("interaction", false);
    let count = move |list: Memo<List>| list.with(|(values, _)| values.as_ref().map_or(0, Vec::len));
    let unpaired = Signal::derive(move || second.get() >= 0 && !wrong(design) && !wrong(design2) && count(design) != count(design2));
    let can_submit = Signal::derive(move || {
        lives.ready() && stress.get() >= 0 && !wrong(design) && (second.get() < 0 || !wrong(design2) && !unpaired.get())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let two = second.get_untracked() >= 0;
            tool.run(lives.settings(json!({
                "stress": stress.get_untracked(),
                "relation": relation.get_untracked(),
                "stress2": second.get_untracked(),
                "relation2": relation2.get_untracked(),
                "interaction": two && interaction.get_untracked(),
                "design": given_list(design),
                "design2": if two { given_list(design2) } else { Vec::new() },
            })));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let taken = move || vec![stress.get(), second.get()];
            let stresses = apart(usable.clone(), move || {
                let mut taken = lives.taken().to_vec();
                taken.push(second.get());
                taken
            });
            let seconds = apart(usable.clone(), move || {
                let mut taken = lives.taken().to_vec();
                taken.push(stress.get());
                taken
            });
            let relations = move |label: Localized, value: RwSignal<&'static str>| {
                choice(tool, label, || RELATIONS.to_vec(), value.into(), move |chosen| value.set(chosen), || None)
            };
            let second_part = move || {
                (second.get() >= 0).then(|| {
                    let problem = Signal::derive(move || {
                        design2.with(|(_, error)| error.clone()).or_else(|| unpaired.get().then(|| tool.t(dl::altDesignPairs)().to_owned()))
                    });
                    view! {
                        {relations(dl::altRelation2Field, relation2)}
                        {field(tool, dl::altDesign2Field, design2_text, problem, Some(dl::altDesign2Hint))}
                        {check(tool, dl::altInteractionField, interaction)}
                    }
                })
            };
            view! {
                {lives.columns(tool, taken)}
                {place(tool, dl::altStressField, stresses, stress, false, dl::altStressHint)}
                {relations(dl::altRelationField, relation)}
                {list_field(tool, dl::altDesignField, design_text, design, dl::altDesignHint)}
                {place(tool, dl::altSecondField, seconds, second, true, dl::altSecondHint)}
                {second_part}
                {lives.asked(tool)}
            }
            .into_any()
        }),
    }
}

/// Stat › Reliability/Survival › Regression with life data.
pub(crate) fn life_regression(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let initial = initial_columns(&usable, tool);
    let lives = Lives::new(tool, initial.first().map_or(-1, |&index| index as i64));
    let continuous = tool.start("continuous", initial.iter().skip(1).copied().collect::<Vec<_>>());
    let categorical = tool.start("categorical", Vec::<usize>::new());
    let model = tool.start("model", "linear");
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
    let can_submit = Signal::derive(move || lives.ready() && !none.get() && too_many.get().is_none());
    // A column the lives take leaves the predictors.
    Effect::new(move |_| {
        let taken = lives.taken();
        for list in [continuous, categorical] {
            if list.with_untracked(|picked| picked.iter().any(|&column| taken.contains(&(column as i64)))) {
                list.update(|picked| picked.retain(|&column| !taken.contains(&(column as i64))));
            }
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(lives.settings(json!({
                "continuous": continuous.get_untracked(),
                "categorical": categorical.get_untracked(),
                "model": model.get_untracked(),
                "predict": predict.get_untracked(),
            })));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let without = move |columns: Vec<usize>, other: RwSignal<Vec<usize>>| {
                apart(columns, move || lives.taken().into_iter().chain(other.get().into_iter().map(|c| c as i64)).collect())
            };
            let numbers = without(usable.clone(), categorical);
            let any = without(filled_columns(tool), continuous);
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
            let bad = Signal::derive(move || too_many.get().is_some());
            // The predictors leave the lives' choices as they are: picked columns move, not these.
            view! {
                {lives.columns(tool, Vec::new)}
                {column_picks(tool, words(tool, dl::frContinuous), numbers, continuous.into(), move |picked| continuous.set(picked), continuous_hint, none)}
                {column_picks(tool, words(tool, dl::frCategorical), any, categorical.into(), move |picked| categorical.set(picked), categorical_hint, bad)}
                {radios(tool, "life-regression-model", dl::flModel, &[("linear", dl::frLinear), ("interactions", dl::frInteractions), ("quadratic", dl::frQuadratic)], model)}
                {lives.asked(tool)}
                {check(tool, dl::lrPredictField, predict)}
            }
            .into_any()
        }),
    }
}

/// Stat › Reliability/Survival › Probit analysis.
pub(crate) fn probit(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all = filled_columns(tool);
    let initial = initial_columns(&usable, tool);
    let at = |k: usize| initial.get(k).map_or(-1, |&index| index as i64);
    // As the worksheet usually holds them: the stress, the units tried and those that gave way.
    let three = initial.len() >= 3;
    let stress = tool.start("stress", at(0));
    let response = tool.start("response", if three { at(2) } else { at(1) });
    let trials = tool.start("trials", if three { at(1) } else { -1 });
    let event = tool.start("event", String::new());
    let group = tool.start("group", -1_i64);
    let family = tool.start("family", "normal");
    let natural = tool.start_from("none", |saved| {
        Some(if saved.get("estimateNatural")?.as_bool()? {
            "estimate"
        } else if saved.get("natural")?.as_f64()? > 0.0 {
            "known"
        } else {
            "none"
        })
    });
    let share_text = tool.start("natural", "0".to_owned());
    let share = read(tool, share_text, |value| (0.0..1.0).contains(&value), dl::prbNaturalInvalid);
    let percents_text = tool.start("percents", "1; 5; 10; 50".to_owned());
    let percents = read_list(tool, percents_text, |p| p > 0.0 && p < 100.0, dl::lstPercentsInvalid);
    let stresses_text = tool.start("stresses", String::new());
    let stresses = read_list(tool, stresses_text, move |s| s.is_finite() && (s >= 0.0 || !of_logs(family.get())), dl::prbStressesInvalid);
    let (level_text, level) = level_of(tool);
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let count = group_count(worksheet, group.get());
        (count > MOST_GROUPS).then(|| (worksheet.columns[group.get() as usize].name.clone(), count))
    });
    // Units that gave way out of those tried are counts, so the response is then a numeric column.
    let numeric_response = Signal::derive(move || {
        let worksheet = &tool.worksheet().worksheet;
        usize::try_from(response.get()).ok().and_then(|c| worksheet.columns.get(c)).is_some_and(|c| c.kind == ColumnType::Numeric)
    });
    Effect::new(move |_| {
        if response.get() >= 0 && !numeric_response.get() && trials.get_untracked() >= 0 {
            trials.set(-1);
        }
    });
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && stress.get() >= 0
            && too_many.get().is_none()
            && (natural.get() != "known" || share.with(|(value, _)| value.is_some()))
            && !wrong(percents)
            && !wrong(stresses)
            && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let typed = trim(&event.get_untracked()).to_owned();
            let single = trials.get_untracked() < 0;
            let known = natural.get_untracked() == "known";
            tool.run(json!({
                "response": response.get_untracked(),
                "trials": trials.get_untracked(),
                "event": if single && !typed.is_empty() { json!(typed) } else { Value::Null },
                "stress": stress.get_untracked(),
                "group": group.get_untracked(),
                "family": family.get_untracked(),
                "natural": share.with_untracked(|(value, _)| *value).filter(|_| known).unwrap_or(0.0),
                "estimateNatural": natural.get_untracked() == "estimate",
                "percents": given_list(percents),
                "stresses": given_list(stresses),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let list = |columns: &[usize], mine: usize| {
                apart(columns.to_vec(), move || {
                    let taken = [stress.get(), response.get(), trials.get(), group.get()];
                    taken.into_iter().enumerate().filter(|&(k, c)| k != mine && c >= 0).map(|(_, c)| c).collect()
                })
            };
            let (stress_columns, response_columns, trial_columns, group_columns) =
                (list(&usable, 0), list(&all, 1), list(&usable, 2), list(&all, 3));
            let trials_part = move || {
                (response.get() < 0 || numeric_response.get())
                    .then(|| place(tool, dl::prbTrialsField, trial_columns, trials, true, dl::prbTrialsHint))
            };
            let event_part = move || {
                (trials.get() < 0 && response.get() >= 0).then(|| {
                    let usual = move || {
                        let column = usize::try_from(response.get()).ok()?;
                        let value = gave_way_by_default(&tool.worksheet().worksheet, column)?;
                        Some(tool.say(dl::prbEventHint, &[("value", &value)]))
                    };
                    text_box(
                        tool,
                        words(tool, dl::prbEventField),
                        event,
                        usual,
                        Signal::stored(false),
                        marked(true, Signal::stored(false)),
                        None,
                    )
                })
            };
            let group_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::prbGroupHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::prbTooManyGroups, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_GROUPS.to_string())])
                    },
                )
            }));
            let families = || {
                let mut families =
                    vec![("normal", dl::prbFamilyNormal), ("lognormal", dl::prbFamilyLognormal), ("weibull", dl::prbFamilyWeibull)];
                families.extend(FAMILIES.iter().filter(|(id, _)| !matches!(*id, "normal" | "lognormal" | "weibull" | "exponential")));
                families
            };
            let share_part = move || (natural.get() == "known").then(|| field_of(tool, dl::prbNaturalShare, share_text, share, None, true));
            view! {
                {place(tool, dl::prbStressField, stress_columns, stress, false, dl::prbStressHint)}
                {place(tool, dl::prbResponseField, response_columns, response, false, dl::prbResponseHint)}
                {trials_part}
                {event_part}
                {column_choice(tool, words(tool, dl::prbGroupField), group_columns, group.into(), move |chosen| group.set(chosen), true, group_hint)}
                {choice(tool, dl::lstFamilyField, families, family.into(), move |chosen| family.set(chosen), || None)}
                {list_field(tool, dl::prbPercentsField, percents_text, percents, dl::prbPercentsHint)}
                {list_field(tool, dl::prbStressesField, stresses_text, stresses, dl::prbStressesHint)}
                {radios(tool, "probit-natural", dl::prbNaturalField, &[("none", dl::prbNaturalNone), ("known", dl::prbNaturalKnown), ("estimate", dl::prbNaturalEstimate)], natural)}
                {share_part}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}
