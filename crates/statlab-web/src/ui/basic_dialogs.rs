//! Stat › Basic Statistics › 1 Proportion, 2 Proportions, 1-Sample Poisson Rate, 2-Sample Poisson
//! Rate, 1 Variance and 2 Variances: one dialog for the six, each taking its samples from columns
//! or from their summaries.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, initial_columns, number, numeric_columns, words};
use super::remember::{either, given};
use super::tools::{Form, Tool, boxed, choice, column_choice, column_list, empty, marked, radio, text_box};

/// A number field's value: none when empty; or the reason it cannot be used.
type Read = (Option<f64>, Option<String>);

/// A number field: empty is none; anything else must read as a number that `check` accepts.
fn read(tool: Tool, text: RwSignal<String>, check: fn(f64) -> bool, problem: Localized) -> Memo<Read> {
    Memo::new(move |_| -> Read {
        text.with(|text| {
            if trim(text).is_empty() {
                return (None, None);
            }
            let lang = tool.lang.get();
            match number(tool, text) {
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
                Some(value) if check(value) => (Some(value), None),
                Some(_) => (None, Some(problem.get(lang).to_owned())),
            }
        })
    })
}

fn whole(value: f64) -> bool {
    value >= 0.0 && value.fract() == 0.0 && value <= 1e15
}

/// A text box for a number, showing its problem or hint under it.
fn field_of(tool: Tool, label: Localized, text: RwSignal<String>, field: Memo<Read>, note: Option<Localized>, required: bool) -> AnyView {
    let error = Signal::derive(move || {
        field.with(|(_, error)| error.clone()).or_else(|| {
            let empty = text.with(|text| trim(text).is_empty());
            if empty && required { Some(tool.t(dl::capNumberInvalid)().to_owned()) } else { note.map(|note| tool.t(note)().to_owned()) }
        })
    });
    let bad = Signal::derive(move || field.with(|(_, error)| error.is_some()) || (required && text.with(|text| trim(text).is_empty())));
    text_box(tool, words(tool, label), text, move || error.get(), bad, marked(false, bad), Some("decimal"))
}

/// A summary's field names, labels, checks, how its two numbers go together and the problem when not.
type Kind = ([&'static str; 2], [Localized; 2], [fn(f64) -> bool; 2], fn(f64, f64) -> bool, Localized);

/// One sample's summary as typed: two numbers, such as events and trials.
#[derive(Clone, Copy)]
struct Summary {
    texts: [RwSignal<String>; 2],
    values: [Memo<Read>; 2],
    /// The two fields' names in the settings, and their labels.
    keys: [&'static str; 2],
    labels: [Localized; 2],
    /// Whether the two numbers go together (no more events than trials).
    fits: fn(f64, f64) -> bool,
    problem: Localized,
}

impl Summary {
    /// `path` is where the settings keep it.
    fn new(tool: Tool, test: &str, path: &str) -> Self {
        let (keys, labels, checks, fits, problem): Kind = if test.contains("proportion") {
            (
                ["events", "trials"],
                [dl::basicEvents, dl::basicTrials],
                [whole, |v| whole(v) && v >= 1.0],
                |a, b| a <= b,
                dl::basicEventsInvalid,
            )
        } else if test.contains("poisson") {
            (["total", "n"], [dl::basicTotal, dl::basicCountsN], [whole, |v| whole(v) && v >= 1.0], |_, _| true, dl::basicCountsInvalid)
        } else {
            (
                ["n", "stdev"],
                [dl::basicSigmaSize, dl::meansStdev],
                [|v| whole(v) && v >= 2.0, |v| v > 0.0 && v.is_finite()],
                |_, _| true,
                dl::basicPositiveInvalid,
            )
        };
        let texts = keys.map(|key| tool.start(format!("{path}.{key}"), String::new()));
        let problems = if test.contains("variance") { [dl::basicSizeInvalid, dl::basicPositiveInvalid] } else { [problem, problem] };
        Summary {
            texts,
            values: [read(tool, texts[0], checks[0], problems[0]), read(tool, texts[1], checks[1], problems[1])],
            keys,
            labels,
            fits,
            problem,
        }
    }

    fn ok(self) -> bool {
        match (self.values[0].get().0, self.values[1].get().0) {
            (Some(a), Some(b)) => (self.fits)(a, b),
            _ => false,
        }
    }

    fn json(self) -> Value {
        json!({ self.keys[0]: self.values[0].get_untracked().0, self.keys[1]: self.values[1].get_untracked().0 })
    }

    fn view(self, tool: Tool, legend: Option<Localized>) -> AnyView {
        let misfit = move || match (self.values[0].get().0, self.values[1].get().0) {
            (Some(a), Some(b)) if !(self.fits)(a, b) => Some(tool.t(self.problem)().to_owned()),
            _ => None,
        };
        let fields = view! {
            {field_of(tool, self.labels[0], self.texts[0], self.values[0], None, true)}
            {field_of(tool, self.labels[1], self.texts[1], self.values[1], None, true)}
            <p class="field__hint" role="status">{misfit}</p>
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

/// The test: "one-proportion", "two-proportions", "one-poisson", "two-poisson", "one-variance"
/// or "two-variances".
fn basic(tool: Tool, test: &'static str) -> Form {
    let one = test.starts_with("one-");
    let proportion = test.contains("proportion");
    let poisson = test.contains("poisson");
    let variance = test.contains("variance");
    let usable = {
        let worksheet = &tool.worksheet().worksheet;
        if proportion { (0..worksheet.columns.len()).collect::<Vec<_>>() } else { numeric_columns(worksheet) }
    };
    let source = tool
        .start_from(if usable.is_empty() { "summary" } else { "columns" }, |saved| either(given(saved, "summary"), "summary", "columns"));
    let initial = initial_columns(&usable, tool);
    let chosen = tool.start("columns", initial.clone());
    let first = tool.start("first", initial.first().map_or(-1, |&index| index as i64));
    let second = tool.start("second", initial.get(1).map_or(-1, |&index| index as i64));
    let samples = [Summary::new(tool, test, if one { "summary" } else { "summary.first" }), Summary::new(tool, test, "summary.second")];
    let event = tool.start("event", String::new());
    let length_text = tool.start("length", "1".to_owned());
    let length = read(tool, length_text, |v| v > 0.0 && v.is_finite(), dl::basicPositiveInvalid);
    let hypothesized_text = tool.start(
        "hypothesized",
        match test {
            "two-variances" => "1".to_owned(),
            _ if one => String::new(),
            _ => "0".to_owned(),
        },
    );
    let (check, problem): (fn(f64) -> bool, Localized) = match test {
        "one-proportion" => (|v| v > 0.0 && v < 1.0, dl::basicHypProportionInvalid),
        "two-proportions" => (|v| v > -1.0 && v < 1.0, dl::basicDifferenceInvalid),
        "two-poisson" => (|_| true, dl::capNumberInvalid),
        _ => (|v| v > 0.0 && v.is_finite(), dl::basicPositiveInvalid),
    };
    let hypothesized = read(tool, hypothesized_text, check, problem);
    let alternative = tool.start("alternative", "not-equal");
    let level_text = tool.start_level("level");
    let level = read(tool, level_text, |value| (1.0..=99.99).contains(&value), dl::meansLevelInvalid);
    let method = tool.start("method", "exact");
    let pooled = tool.start("pooled", false);
    let normal = tool.start("normal", false);

    let same_columns = Signal::derive(move || !one && first.get() >= 0 && first.get() == second.get());
    let data_ok = Signal::derive(move || {
        if source.get() == "summary" {
            samples[0].ok() && (one || samples[1].ok())
        } else if one {
            chosen.with(|chosen| !chosen.is_empty())
        } else {
            first.get() >= 0 && second.get() >= 0 && !same_columns.get()
        }
    });
    let hypothesized_ok = Signal::derive(move || {
        hypothesized
            .with(|(value, error)| error.is_none() && (one || value.is_some()) && (!pooled.get() || variance || one || *value == Some(0.0)))
    });
    let can_submit = Signal::derive(move || {
        data_ok.get()
            && hypothesized_ok.get()
            && level.with(|(value, _)| value.is_some())
            && (!poisson || length.with(|(value, _)| value.is_some()))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let summarized = source.get_untracked() == "summary";
            let summary = match (summarized, one) {
                (false, _) => Value::Null,
                (true, true) => samples[0].json(),
                (true, false) => json!({ "first": samples[0].json(), "second": samples[1].json() }),
            };
            let mut settings = if one {
                json!({ "columns": if summarized { Vec::new() } else { chosen.get_untracked() }, "summary": summary })
            } else {
                let (first, second) = if summarized { (-1, -1) } else { (first.get_untracked(), second.get_untracked()) };
                json!({ "first": first, "second": second, "summary": summary })
            };
            if proportion {
                let typed = trim(&event.get_untracked()).to_owned();
                settings["event"] = if typed.is_empty() || summarized { Value::Null } else { json!(typed) };
            }
            if poisson {
                settings["length"] = json!(length.get_untracked().0.unwrap_or(1.0));
            }
            let h = hypothesized.get_untracked().0;
            settings["hypothesized"] = if one { json!(h) } else { json!(h.unwrap_or(if variance { 1.0 } else { 0.0 })) };
            settings["alternative"] = json!(alternative.get_untracked());
            settings["level"] = json!(level.get_untracked().0.unwrap_or(95.0) / 100.0);
            match test {
                "one-proportion" | "one-poisson" => settings["method"] = json!(method.get_untracked()),
                "two-proportions" | "two-poisson" => settings["pooled"] = json!(pooled.get_untracked()),
                "two-variances" => settings["normal"] = json!(normal.get_untracked()),
                _ => {}
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let columns_part = {
                let usable = usable.clone();
                move || {
                    if usable.is_empty() {
                        return empty(tool, dl::analysisNoNumeric);
                    }
                    let note = if proportion {
                        dl::basicProportionColumns
                    } else if poisson {
                        dl::basicPoissonColumns
                    } else {
                        dl::meansSamplesHint
                    };
                    if one {
                        return column_list(
                            tool,
                            words(tool, dl::meansSamples),
                            usable.clone(),
                            chosen,
                            hint(tool, note),
                            Signal::stored(false),
                        );
                    }
                    let columns = Signal::stored(usable.clone());
                    let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                        if same_columns.get() { tool.t(dl::meansSameColumns)().to_owned() } else { tool.t(note)().to_owned() }
                    }));
                    view! {
                        {column_choice(tool, words(tool, dl::meansSample1), columns, first.into(), move |column| first.set(column), true, None)}
                        {column_choice(tool, words(tool, dl::meansSample2), columns, second.into(), move |column| second.set(column), true, second_hint)}
                    }
                    .into_any()
                }
            };
            let event_part = move || {
                proportion.then(|| {
                    text_box(
                        tool,
                        words(tool, dl::basicEvent),
                        event,
                        move || Some(tool.t(dl::basicEventHint)().to_owned()),
                        Signal::stored(false),
                        marked(false, Signal::stored(false)),
                        None,
                    )
                })
            };
            let summary_part = move || {
                if one {
                    samples[0].view(tool, None)
                } else {
                    view! {
                        {samples[0].view(tool, Some(dl::meansSample1))}
                        {samples[1].view(tool, Some(dl::meansSample2))}
                    }
                    .into_any()
                }
            };
            let data = move || {
                if source.get() == "summary" { summary_part() } else { view! { {columns_part()} {event_part()} }.into_any() }
            };
            let length_field = poisson.then(|| field_of(tool, dl::basicLength, length_text, length, Some(dl::basicLengthHint), true));
            let hypothesized_field = {
                let label = match test {
                    "one-proportion" => dl::basicHypProportion,
                    "one-poisson" => dl::basicHypRate,
                    "one-variance" => dl::basicHypSigma,
                    "two-variances" => dl::basicHypRatio,
                    _ => dl::basicHypDifference,
                };
                field_of(tool, label, hypothesized_text, hypothesized, one.then_some(dl::basicOptionalHint), !one)
            };
            let alternatives = || vec![("not-equal", dl::meansNotEqual), ("less", dl::meansLess), ("greater", dl::meansGreater)];
            let methods = move || match test {
                "one-proportion" => {
                    vec![
                        ("exact", dl::basicExact),
                        ("wilson", dl::basicWilson),
                        ("agresti-coull", dl::basicAgresti),
                        ("normal", dl::basicNormal),
                    ]
                }
                _ => vec![("exact", dl::basicExactRate), ("normal", dl::basicNormal)],
            };
            let level_field = field_of(tool, dl::meansLevelField, level_text, level, None, true);
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::meansData)}</legend>
                    {radio(tool, "basic-data", "columns", dl::meansColumns, source)}
                    {radio(tool, "basic-data", "summary", dl::meansSummarized, source)}
                </fieldset>
                {data}
                {length_field}
                {hypothesized_field}
                {choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                {level_field}
                {matches!(test, "one-proportion" | "one-poisson").then(|| choice(tool, dl::basicMethod, methods, method.into(), move |chosen| method.set(chosen), || None))}
                {(test == "two-proportions").then(|| boxed(words(tool, dl::basicPooledProportion), pooled))}
                {(test == "two-poisson").then(|| boxed(words(tool, dl::basicPooledRate), pooled))}
                {(test == "two-variances").then(|| boxed(words(tool, dl::basicNormalData), normal))}
            }
            .into_any()
        }),
    }
}

pub(crate) fn one_proportion(tool: Tool) -> Form {
    basic(tool, "one-proportion")
}

pub(crate) fn two_proportions(tool: Tool) -> Form {
    basic(tool, "two-proportions")
}

pub(crate) fn one_poisson(tool: Tool) -> Form {
    basic(tool, "one-poisson")
}

pub(crate) fn two_poisson(tool: Tool) -> Form {
    basic(tool, "two-poisson")
}

pub(crate) fn one_variance(tool: Tool) -> Form {
    basic(tool, "one-variance")
}

pub(crate) fn two_variances(tool: Tool) -> Form {
    basic(tool, "two-variances")
}
