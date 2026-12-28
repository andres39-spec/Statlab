//! Stat › Equivalence Tests: 1-sample, 2-sample, paired and 2×2 crossover. One dialog for the four,
//! each with its data, what it compares, the hypothesis with its equivalence limits and the level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::graphs::group_index;

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{Read, field_of, read};
use super::means_dialogs::Summary;
use super::remember::{either, given};
use super::sheet::natural_order;
use super::tools::{Form, Tool, boxed, choice, column_choice, empty, marked, radio, text_box};

fn any(value: f64) -> bool {
    value.is_finite()
}

fn other(used: &[usize], taken: &[i64]) -> i64 {
    used.iter().map(|&index| index as i64).find(|index| !taken.contains(index)).unwrap_or(-1)
}

/// The hypothesis, its limits and the level, which the four tests share.
#[derive(Clone, Copy)]
struct Limits {
    hypothesis: RwSignal<&'static str>,
    lower_text: RwSignal<String>,
    upper_text: RwSignal<String>,
    lower: Memo<Read>,
    upper: Memo<Read>,
    level_text: RwSignal<String>,
    level: Memo<Read>,
}

impl Limits {
    fn new(tool: Tool) -> Self {
        let lower_text = tool.start("lower", String::new());
        let upper_text = tool.start("upper", String::new());
        let level_text = tool.start_level("level");
        Limits {
            hypothesis: tool.start("hypothesis", "between"),
            lower_text,
            upper_text,
            lower: read(tool, lower_text, any, dl::capNumberInvalid),
            upper: read(tool, upper_text, any, dl::capNumberInvalid),
            level_text,
            level: read(tool, level_text, |value| value > 50.0 && (60.0..=99.99).contains(&value), dl::eqLevelInvalid),
        }
    }

    fn uses_lower(self) -> bool {
        self.hypothesis.get() != "less"
    }

    fn uses_upper(self) -> bool {
        self.hypothesis.get() != "greater"
    }

    /// The problem with the limits, if any: their order, or a ratio's limits not above 0.
    fn problem(self, positive: bool) -> Option<Localized> {
        let (lower, upper) = (self.lower.get().0, self.upper.get().0);
        let used = [self.uses_lower().then_some(lower).flatten(), self.uses_upper().then_some(upper).flatten()];
        if positive && used.iter().flatten().any(|&limit| limit <= 0.0) {
            return Some(dl::eqLimitPositive);
        }
        match (self.hypothesis.get(), lower, upper) {
            ("between", Some(lower), Some(upper)) if lower >= upper => Some(dl::eqLimitsOrder),
            _ => None,
        }
    }

    fn ok(self, positive: bool) -> bool {
        let given = |field: Memo<Read>| field.with(|(value, _)| value.is_some());
        (!self.uses_lower() || given(self.lower))
            && (!self.uses_upper() || given(self.upper))
            && self.problem(positive).is_none()
            && self.level.with(|(value, _)| value.is_some())
    }

    fn settings(self, settings: &mut Value) {
        let hypothesis = self.hypothesis.get_untracked();
        settings["hypothesis"] = json!(hypothesis);
        settings["lower"] = json!(if hypothesis == "less" { None } else { self.lower.get_untracked().0 });
        settings["upper"] = json!(if hypothesis == "greater" { None } else { self.upper.get_untracked().0 });
        settings["level"] = json!(self.level.get_untracked().0.unwrap_or(95.0) / 100.0);
    }

    fn view(self, tool: Tool, positive: Signal<bool>) -> AnyView {
        let hypotheses = || vec![("between", dl::eqBetween), ("greater", dl::eqGreater), ("less", dl::eqLess)];
        let problem = move || self.problem(positive.get()).map(|problem| tool.t(problem)().to_owned());
        let note = move || if positive.get() { dl::eqRatioLimitsHint } else { dl::eqLimitsHint };
        view! {
            {choice(tool, dl::eqHypothesis, hypotheses, self.hypothesis.into(), move |chosen| self.hypothesis.set(chosen), move || None)}
            {move || self.uses_lower().then(|| field_of(tool, dl::eqLower, self.lower_text, self.lower, None, true))}
            {move || self.uses_upper().then(|| field_of(tool, dl::eqUpper, self.upper_text, self.upper, None, true))}
            <p class="field__hint">{move || problem().unwrap_or_else(|| tool.t(note())().to_owned())}</p>
            {field_of(tool, dl::meansLevelField, self.level_text, self.level, None, true)}
        }
        .into_any()
    }
}

/// What is compared: a difference, a ratio by Fieller's method, or a ratio by log transformation
/// (`ratio` false for the crossover, which takes no Fieller's ratio).
fn forms(ratio: bool) -> Vec<(&'static str, Localized)> {
    let mut forms = vec![("difference", dl::eqFormDifference)];
    if ratio {
        forms.push(("ratio", dl::eqFormRatio));
    }
    forms.push(("log", dl::eqFormLog));
    forms
}

/// 1-sample: a sample's mean against a target.
pub(crate) fn one_sample(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let source = tool
        .start_from(if numeric.is_empty() { "summary" } else { "columns" }, |saved| either(given(saved, "summary"), "summary", "columns"));
    let initial = initial_columns(&numeric, tool);
    let column = tool.start("column", initial.first().map_or(-1, |&index| index as i64));
    let summary = Summary::new(tool, "summary", 2.0, true);
    let target_text = tool.start("target", "0".to_owned());
    let target = read(tool, target_text, any, dl::capNumberInvalid);
    let multiply = tool.start("multiply", false);
    let limits = Limits::new(tool);
    let positive = Signal::stored(false);
    let target_ok = Signal::derive(move || target.with(|(value, _)| value.is_some_and(|target| !multiply.get() || target > 0.0)));
    let can_submit = Signal::derive(move || {
        let data = if source.get() == "summary" { summary.ok() } else { column.get() >= 0 };
        data && target_ok.get() && limits.ok(positive.get())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let summarized = source.get_untracked() == "summary";
            let mut settings = json!({
                "column": if summarized { -1 } else { column.get_untracked() },
                "summary": if summarized { summary.json() } else { Value::Null },
                "target": target.get_untracked().0.unwrap_or(0.0),
                "multiply": multiply.get_untracked(),
            });
            limits.settings(&mut settings);
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let numeric = numeric.clone();
            let data = move || {
                if source.get() == "summary" {
                    return summary.view(tool, None);
                }
                if numeric.is_empty() {
                    return empty(tool, dl::analysisNoNumeric);
                }
                column_choice(
                    tool,
                    words(tool, dl::eqSample),
                    Signal::stored(numeric.clone()),
                    column.into(),
                    move |chosen| column.set(chosen),
                    false,
                    None,
                )
            };
            let target_note = move || {
                if multiply.get() && target.with(|(value, _)| value.is_some_and(|target| target <= 0.0)) {
                    dl::eqTargetPositive
                } else {
                    dl::eqTargetHint
                }
            };
            let target_error = Signal::derive(move || target.with(|(_, error)| error.clone()));
            let target_bad = Signal::derive(move || !target_ok.get());
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::meansData)}</legend>
                    {radio(tool, "eq-data", "columns", dl::meansColumns, source)}
                    {radio(tool, "eq-data", "summary", dl::meansSummarized, source)}
                </fieldset>
                {data}
                {text_box(tool, words(tool, dl::eqTarget), target_text, move || Some(target_error.get().unwrap_or_else(|| tool.t(target_note())().to_owned())), target_bad, marked(false, target_bad), Some("decimal"))}
                {boxed(words(tool, dl::eqMultiply), multiply)}
                {limits.view(tool, positive)}
            }
            .into_any()
        }),
    }
}

/// 2-sample and paired: a test sample against a reference, as a difference or a ratio.
fn two(tool: Tool, paired: bool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let source = tool.start_from(if numeric.is_empty() && !paired { "summary" } else { "columns" }, |saved| {
        either(given(saved, "summary"), "summary", "columns")
    });
    let initial = initial_columns(&numeric, tool);
    let test = tool.start("test", initial.first().map_or(-1, |&index| index as i64));
    let reference = tool.start("reference", initial.get(1).map_or(-1, |&index| index as i64));
    let samples = [Summary::new(tool, "summary.test", 2.0, true), Summary::new(tool, "summary.reference", 2.0, true)];
    let form = tool.start("form", "difference");
    let pooled = tool.start("pooled", false);
    let limits = Limits::new(tool);
    let positive = Signal::derive(move || form.get() != "difference");
    let summarized = Signal::derive(move || !paired && source.get() == "summary");
    let same = Signal::derive(move || !summarized.get() && test.get() >= 0 && test.get() == reference.get());
    let log_summary = Signal::derive(move || summarized.get() && form.get() == "log");
    let can_submit = Signal::derive(move || {
        let data =
            if summarized.get() { samples[0].ok() && samples[1].ok() } else { test.get() >= 0 && reference.get() >= 0 && !same.get() };
        data && !log_summary.get() && limits.ok(positive.get())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let summarized = summarized.get_untracked();
            let (first, second) = if summarized { (-1, -1) } else { (test.get_untracked(), reference.get_untracked()) };
            let mut settings = json!({ "test": first, "reference": second, "form": form.get_untracked() });
            if !paired {
                settings["summary"] =
                    if summarized { json!({ "test": samples[0].json(), "reference": samples[1].json() }) } else { Value::Null };
                settings["pooled"] = json!(pooled.get_untracked());
            }
            limits.settings(&mut settings);
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let numeric = numeric.clone();
            let data = move || {
                if summarized.get() {
                    return view! {
                        {samples[0].view(tool, Some(dl::eqTestColumn))}
                        {samples[1].view(tool, Some(dl::eqReferenceColumn))}
                    }
                    .into_any();
                }
                if numeric.is_empty() {
                    return empty(tool, dl::analysisNoNumeric);
                }
                let columns = Signal::stored(numeric.clone());
                let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                    if same.get() {
                        tool.t(dl::meansSameColumns)().to_owned()
                    } else if paired {
                        tool.t(dl::eqPairedHint)().to_owned()
                    } else {
                        String::new()
                    }
                }));
                view! {
                    {column_choice(tool, words(tool, dl::eqTestColumn), columns, test.into(), move |chosen| test.set(chosen), false, None)}
                    {column_choice(tool, words(tool, dl::eqReferenceColumn), columns, reference.into(), move |chosen| reference.set(chosen), false, second_hint)}
                }
                .into_any()
            };
            let form_hint = move || log_summary.get().then(|| tool.t(dl::eqLogNeedsData)().to_owned());
            view! {
                {(!paired).then(|| view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::meansData)}</legend>
                        {radio(tool, "eq-data", "columns", dl::meansColumns, source)}
                        {radio(tool, "eq-data", "summary", dl::meansSummarized, source)}
                    </fieldset>
                })}
                {data}
                {choice(tool, dl::eqForm, || forms(true), form.into(), move |chosen| form.set(chosen), form_hint)}
                {(!paired).then(|| boxed(words(tool, dl::meansPooledField), pooled))}
                {limits.view(tool, positive)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn two_sample(tool: Tool) -> Form {
    two(tool, false)
}

pub(crate) fn paired(tool: Tool) -> Form {
    two(tool, true)
}

/// 2×2 crossover: a response by subject, period and treatment, the test treatment named.
pub(crate) fn crossover(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let used = tool.used_columns();
    let initial = initial_columns(&numeric, tool);
    let response = tool.start("column", initial.first().or(numeric.first()).map_or(-1, |&index| index as i64));
    let subject = tool.start("subject", other(&used, &[response.get_untracked()]));
    let period = tool.start("period", other(&used, &[response.get_untracked(), subject.get_untracked()]));
    let treatment = tool.start("treatment", other(&used, &[response.get_untracked(), subject.get_untracked(), period.get_untracked()]));
    // The treatment column's values as shown, in the order the analysis takes them.
    let levels = Memo::new(move |_| {
        let column = treatment.get();
        let natural = natural_order();
        (column >= 0)
            .then(|| group_index(&tool.worksheet().worksheet, Some(column as usize), tool.regional, &natural))
            .flatten()
            .map_or_else(Vec::new, |index| index.labels)
    });
    let test_text = tool.start("testLevel", levels.get_untracked().last().cloned().unwrap_or_default());
    Effect::new(move |previous: Option<i64>| {
        let column = treatment.get();
        if previous.is_some_and(|previous| previous != column) {
            test_text.set(levels.get_untracked().last().cloned().unwrap_or_default());
        }
        column
    });
    let form = tool.start("form", "difference");
    let limits = Limits::new(tool);
    let positive = Signal::derive(move || form.get() == "log");
    let same = Signal::derive(move || {
        let columns = [response.get(), subject.get(), period.get(), treatment.get()];
        columns.iter().enumerate().any(|(i, column)| columns[..i].contains(column))
    });
    let level_ok = Signal::derive(move || test_text.with(|text| levels.with(|levels| levels.iter().any(|level| level == trim(text)))));
    let can_submit = Signal::derive(move || {
        [response.get(), subject.get(), period.get(), treatment.get()].iter().all(|&column| column >= 0)
            && !same.get()
            && level_ok.get()
            && limits.ok(positive.get())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let mut settings = json!({
                "column": response.get_untracked(),
                "subject": subject.get_untracked(),
                "period": period.get_untracked(),
                "treatment": treatment.get_untracked(),
                "testLevel": trim(&test_text.get_untracked()),
                "form": form.get_untracked(),
            });
            limits.settings(&mut settings);
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() || used.len() < 4 {
                return empty(tool, dl::analysisNoNumeric);
            }
            let all = Signal::stored(used.clone());
            let treatment_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if same.get() { dl::eqDifferent } else { dl::eqTreatmentHint })().to_owned()));
            let level_hint = move || {
                let typed = trim(&test_text.get()).to_owned();
                Some(if level_ok.get() || typed.is_empty() {
                    tool.say(dl::eqTestLevelHint, &[("values", &levels.get().join(", "))])
                } else {
                    tool.say(dl::eqTestLevelInvalid, &[("value", &typed)])
                })
            };
            let level_bad = Signal::derive(move || !level_ok.get());
            view! {
                {column_choice(tool, words(tool, dl::npResponse), Signal::stored(numeric.clone()), response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::npResponseHint))}
                {column_choice(tool, words(tool, dl::eqSubject), all, subject.into(), move |chosen| subject.set(chosen), false, hint(tool, dl::eqSubjectHint))}
                {column_choice(tool, words(tool, dl::eqPeriod), all, period.into(), move |chosen| period.set(chosen), false, hint(tool, dl::eqPeriodHint))}
                {column_choice(tool, words(tool, dl::eqTreatment), all, treatment.into(), move |chosen| treatment.set(chosen), false, treatment_hint)}
                {text_box(tool, words(tool, dl::eqTestLevel), test_text, level_hint, level_bad, marked(false, level_bad), None)}
                {choice(tool, dl::eqForm, || forms(false), form.into(), move |chosen| form.set(chosen), || None)}
                {limits.view(tool, positive)}
            }
            .into_any()
        }),
    }
}
