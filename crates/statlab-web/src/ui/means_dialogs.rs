//! Stat › Basic Statistics › 1-sample Z, 1-sample t, 2-sample t and Paired t: one dialog for the
//! four tests of means, each taking its samples from columns or from their summaries.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, initial_columns, number, numeric_columns, whole_number, words};
use super::remember::{either, given};
use super::tools::{Form, Tool, boxed, choice, column_choice, column_list, empty, marked, radio, text_box};

/// A number field's value: none when empty; or the reason it cannot be used.
type Read = (Option<f64>, Option<String>);

/// A number field: empty is none; anything else must read as a number that `check` accepts.
fn read(tool: Tool, text: RwSignal<String>, check: fn(f64) -> Option<Localized>) -> Memo<Read> {
    Memo::new(move |_| -> Read {
        text.with(|text| {
            if trim(text).is_empty() {
                return (None, None);
            }
            let lang = tool.lang.get();
            match number(tool, text) {
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
                Some(value) => match check(value) {
                    Some(problem) => (None, Some(problem.get(lang).to_owned())),
                    None => (Some(value), None),
                },
            }
        })
    })
}

fn any(_: f64) -> Option<Localized> {
    None
}

fn positive(value: f64) -> Option<Localized> {
    (value <= 0.0).then_some(dl::ccKnownPositive)
}

/// One sample's summary as typed: its size from `min` up, its mean and, but for a Z test, its
/// standard deviation.
#[derive(Clone, Copy)]
pub(crate) struct Summary {
    n_text: RwSignal<String>,
    mean_text: RwSignal<String>,
    stdev_text: RwSignal<String>,
    n: Memo<Option<f64>>,
    mean: Memo<Read>,
    stdev: Memo<Read>,
    min: f64,
    with_stdev: bool,
}

impl Summary {
    /// `path` is where the settings keep it.
    pub(crate) fn new(tool: Tool, path: &str, min: f64, with_stdev: bool) -> Self {
        let n_text = tool.start(format!("{path}.n"), String::new());
        let mean_text = tool.start(format!("{path}.mean"), String::new());
        let stdev_text = tool.start(format!("{path}.stdev"), String::new());
        Summary {
            n_text,
            mean_text,
            stdev_text,
            n: Memo::new(move |_| n_text.with(|text| whole_number(text, min))),
            mean: read(tool, mean_text, any),
            stdev: read(tool, stdev_text, positive),
            min,
            with_stdev,
        }
    }

    pub(crate) fn ok(self) -> bool {
        self.n.get().is_some()
            && self.mean.with(|(value, _)| value.is_some())
            && (!self.with_stdev || self.stdev.with(|(value, _)| value.is_some()))
    }

    pub(crate) fn json(self) -> Value {
        let mut summary = json!({ "n": self.n.get_untracked(), "mean": self.mean.get_untracked().0 });
        if self.with_stdev {
            summary["stdev"] = json!(self.stdev.get_untracked().0);
        }
        summary
    }

    /// Its fields, under `legend` where there are two samples.
    pub(crate) fn view(self, tool: Tool, legend: Option<Localized>) -> AnyView {
        let n_hint = move || {
            let typed = self.n_text.with(|text| !trim(text).is_empty());
            (typed && self.n.get().is_none()).then(|| tool.say(dl::ccSizeInvalid, &[("min", if self.min > 1.0 { "2" } else { "1" })]))
        };
        let n_bad = Signal::derive(move || self.n_text.with(|text| !trim(text).is_empty()) && self.n.get().is_none());
        let fields = view! {
            {number_box(tool, dl::meansSize, self.n_text, n_hint, n_bad, Some("numeric"))}
            {field_of(tool, dl::meansMean, self.mean_text, self.mean)}
            {self.with_stdev.then(|| field_of(tool, dl::meansStdev, self.stdev_text, self.stdev))}
        };
        match legend {
            Some(legend) => view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(legend)}</legend>
                    {fields}
                </fieldset>
            }
            .into_any(),
            None => fields.into_any(),
        }
    }
}

/// A text box for a number, with its problem or hint under it.
fn number_box(
    tool: Tool,
    label: Localized,
    text: RwSignal<String>,
    shown: impl Fn() -> Option<String> + Send + Sync + 'static,
    bad: Signal<bool>,
    mode: Option<&'static str>,
) -> AnyView {
    text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), mode)
}

/// A number field read by `field`, showing its problem.
fn field_of(tool: Tool, label: Localized, text: RwSignal<String>, field: Memo<Read>) -> AnyView {
    let error = Signal::derive(move || field.with(|(_, error)| error.clone()));
    let bad = Signal::derive(move || error.with(Option::is_some));
    number_box(tool, label, text, move || error.get(), bad, Some("decimal"))
}

/// The test: "one-z", "one-t", "two-t" or "paired-t".
fn means(tool: Tool, test: &'static str) -> Form {
    let one = test.starts_with("one");
    let z = test == "one-z";
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let source = tool.start_from(if numeric.is_empty() { "summary" } else { "columns" }, |saved| {
        either(given(saved, "summary"), "summary", if given(saved, "samples") { "stacked" } else { "columns" })
    });
    let initial = initial_columns(&numeric, tool);
    let chosen = tool.start("columns", initial.clone());
    let first = tool.start("first", initial.first().map_or(-1, |&index| index as i64));
    let second = tool.start("second", initial.get(1).map_or(-1, |&index| index as i64));
    // A 2-sample t's samples stacked in one column, split by a column of groups.
    let all_columns: Vec<usize> = (0..tool.worksheet().worksheet.columns.len()).collect();
    let stacked_samples = tool.start("samples", initial.first().map_or(-1, |&index| index as i64));
    let stacked_groups =
        tool.start("groups", all_columns.iter().find(|&&index| Some(&index) != initial.first()).map_or(-1, |&index| index as i64));
    let stacked_same = Signal::derive(move || stacked_samples.get() >= 0 && stacked_samples.get() == stacked_groups.get());
    let samples = [
        Summary::new(tool, if test == "two-t" { "summary.first" } else { "summary" }, if z { 1.0 } else { 2.0 }, !z),
        Summary::new(tool, "summary.second", 2.0, true),
    ];
    let sigma_text = tool.start("sigma", String::new());
    let sigma = read(tool, sigma_text, positive);
    let hypothesized_text = tool.start("hypothesized", if one { String::new() } else { "0".to_owned() });
    let hypothesized = read(tool, hypothesized_text, any);
    let alternative = tool.start("alternative", "not-equal");
    let level_text = tool.start_level("level");
    let level = read(tool, level_text, |value| (!(1.0..=99.99).contains(&value)).then_some(dl::meansLevelInvalid));
    let pooled = tool.start("pooled", false);

    let same_columns = Signal::derive(move || !one && first.get() >= 0 && first.get() == second.get());
    let data_ok = Signal::derive(move || {
        if source.get() == "summary" {
            samples[0].ok() && (test != "two-t" || samples[1].ok())
        } else if source.get() == "stacked" {
            stacked_samples.get() >= 0 && stacked_groups.get() >= 0 && !stacked_same.get()
        } else if one {
            chosen.with(|chosen| !chosen.is_empty())
        } else {
            first.get() >= 0 && second.get() >= 0 && !same_columns.get()
        }
    });
    let hypothesized_ok = Signal::derive(move || hypothesized.with(|(value, error)| error.is_none() && (one || value.is_some())));
    let can_submit = Signal::derive(move || {
        data_ok.get()
            && hypothesized_ok.get()
            && level.with(|(value, _)| value.is_some())
            && (!z || sigma.with(|(value, _)| value.is_some()))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let summarized = source.get_untracked() == "summary";
            let summary = match (summarized, test) {
                (false, _) => Value::Null,
                (true, "two-t") => json!({ "first": samples[0].json(), "second": samples[1].json() }),
                (true, _) => samples[0].json(),
            };
            let level = level.get_untracked().0.unwrap_or(95.0) / 100.0;
            let alternative = alternative.get_untracked();
            let hypothesized = hypothesized.get_untracked().0;
            let settings = if one {
                let columns = if summarized { Vec::new() } else { chosen.get_untracked() };
                let mut settings = json!({ "columns": columns, "summary": summary, "hypothesized": hypothesized, "alternative": alternative, "level": level });
                if z {
                    settings["sigma"] = json!(sigma.get_untracked().0);
                }
                settings
            } else {
                let stacked = source.get_untracked() == "stacked";
                let (first, second) = if summarized || stacked { (-1, -1) } else { (first.get_untracked(), second.get_untracked()) };
                let mut settings = json!({
                    "first": first,
                    "second": second,
                    "summary": summary,
                    "hypothesized": hypothesized.unwrap_or(0.0),
                    "alternative": alternative,
                    "level": level,
                });
                if test == "two-t" {
                    settings["pooled"] = json!(pooled.get_untracked());
                    let (samples, groups) =
                        if stacked { (stacked_samples.get_untracked(), stacked_groups.get_untracked()) } else { (-1, -1) };
                    settings["samples"] = json!(samples);
                    settings["groups"] = json!(groups);
                }
                settings
            };
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let numeric_empty = numeric.is_empty();
            let columns_part = {
                let numeric = numeric.clone();
                move || {
                    if numeric.is_empty() {
                        return empty(tool, dl::analysisNoNumeric);
                    }
                    if one {
                        let bad = Signal::stored(false);
                        return column_list(
                            tool,
                            words(tool, dl::meansSamples),
                            numeric.clone(),
                            chosen,
                            hint(tool, dl::meansSamplesHint),
                            bad,
                        );
                    }
                    let columns = Signal::stored(numeric.clone());
                    let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                        if same_columns.get() {
                            tool.t(dl::meansSameColumns)().to_owned()
                        } else if test == "paired-t" {
                            tool.t(dl::meansPairedHint)().to_owned()
                        } else {
                            String::new()
                        }
                    }));
                    view! {
                        {column_choice(tool, words(tool, dl::meansSample1), columns, first.into(), move |column| first.set(column), true, None)}
                        {column_choice(tool, words(tool, dl::meansSample2), columns, second.into(), move |column| second.set(column), true, second_hint)}
                    }
                    .into_any()
                }
            };
            let summary_part = move || match test {
                "two-t" => view! {
                    {samples[0].view(tool, Some(dl::meansSample1))}
                    {samples[1].view(tool, Some(dl::meansSample2))}
                }
                .into_any(),
                "paired-t" => samples[0].view(tool, Some(dl::meansDifferences)),
                _ => samples[0].view(tool, None),
            };
            let stacked_part = {
                let numeric = numeric.clone();
                let all_columns = all_columns.clone();
                move || {
                    let groups_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                        if stacked_same.get() {
                            tool.t(dl::meansStackedSame)().to_owned()
                        } else {
                            tool.t(dl::meansStackedHint)().to_owned()
                        }
                    }));
                    view! {
                        {column_choice(
                            tool,
                            words(tool, dl::meansStackedSamples),
                            Signal::stored(numeric.clone()),
                            stacked_samples.into(),
                            move |column| stacked_samples.set(column),
                            true,
                            None,
                        )}
                        {column_choice(
                            tool,
                            words(tool, dl::meansStackedGroups),
                            Signal::stored(all_columns.clone()),
                            stacked_groups.into(),
                            move |column| stacked_groups.set(column),
                            true,
                            groups_hint,
                        )}
                    }
                    .into_any()
                }
            };
            let data = move || match source.get() {
                "summary" => summary_part(),
                "stacked" => stacked_part(),
                _ => columns_part(),
            };
            let sigma_field = z.then(|| {
                let error = Signal::derive(move || {
                    sigma
                        .with(|(_, error)| error.clone())
                        .or_else(|| sigma_text.with(|text| trim(text).is_empty()).then(|| tool.t(dl::meansSigmaHint)().to_owned()))
                });
                let bad = Signal::derive(move || sigma.with(|(_, error)| error.is_some()));
                number_box(tool, dl::meansSigmaField, sigma_text, move || error.get(), bad, Some("decimal"))
            });
            let hypothesized_field = {
                let label = if one { dl::meansHypothesizedMean } else { dl::meansHypothesizedDifference };
                let error = Signal::derive(move || hypothesized.with(|(_, error)| error.clone()));
                let bad =
                    Signal::derive(move || error.with(Option::is_some) || (!one && hypothesized_text.with(|text| trim(text).is_empty())));
                let shown = move || {
                    error.get().or_else(|| {
                        if one {
                            Some(tool.t(dl::meansHypothesizedHint)().to_owned())
                        } else {
                            hypothesized_text.with(|text| trim(text).is_empty()).then(|| tool.t(dl::capNumberInvalid)().to_owned())
                        }
                    })
                };
                number_box(tool, label, hypothesized_text, shown, bad, Some("decimal"))
            };
            let alternatives = || vec![("not-equal", dl::meansNotEqual), ("less", dl::meansLess), ("greater", dl::meansGreater)];
            let level_field = {
                let error = Signal::derive(move || {
                    level
                        .with(|(_, error)| error.clone())
                        .or_else(|| level_text.with(|text| trim(text).is_empty()).then(|| tool.t(dl::meansLevelInvalid)().to_owned()))
                });
                let bad = Signal::derive(move || error.with(Option::is_some));
                number_box(tool, dl::meansLevelField, level_text, move || error.get(), bad, Some("decimal"))
            };
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::meansData)}</legend>
                    {radio(tool, "means-data", "columns", dl::meansColumns, source)}
                    {(test == "two-t" && !numeric_empty).then(|| radio(tool, "means-data", "stacked", dl::meansStacked, source))}
                    {radio(tool, "means-data", "summary", dl::meansSummarized, source)}
                </fieldset>
                {data}
                {sigma_field}
                {hypothesized_field}
                {choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                {level_field}
                {(test == "two-t").then(|| boxed(words(tool, dl::meansPooledField), pooled))}
            }
            .into_any()
        }),
    }
}

pub(crate) fn one_z(tool: Tool) -> Form {
    means(tool, "one-z")
}

pub(crate) fn one_t(tool: Tool) -> Form {
    means(tool, "one-t")
}

pub(crate) fn two_t(tool: Tool) -> Form {
    means(tool, "two-t")
}

pub(crate) fn paired_t(tool: Tool) -> Form {
    means(tool, "paired-t")
}
