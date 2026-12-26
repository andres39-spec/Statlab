//! Stat › Power and Sample Size: 1-sample Z, 1-sample t, 2-sample t, paired t, 1 and 2
//! proportions, 1 and 2 variances and one-way ANOVA. One dialog for the nine: two of sample sizes,
//! effects and power values, each a list of numbers separated by spaces, and StatLab works out the
//! third.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{number, words};
use super::tools::{Form, Tool, choice, marked, radios, text_box};

/// A list as typed: its numbers (none when empty), or the reason it cannot be used.
pub(crate) type List = (Option<Vec<f64>>, Option<String>);

/// The most values a list takes, as the settings' shape allows.
const MOST: usize = 100;

/// Numbers separated by spaces or semicolons, each one `check` accepts.
pub(crate) fn read_list(
    tool: Tool,
    text: RwSignal<String>,
    check: impl Fn(f64) -> bool + Send + Sync + 'static,
    problem: Localized,
) -> Memo<List> {
    Memo::new(move |_| -> List {
        text.with(|text| {
            let parts: Vec<&str> = text.split(|c: char| c == ';' || c.is_whitespace()).filter(|part| !part.is_empty()).collect();
            if parts.is_empty() {
                return (None, None);
            }
            let lang = tool.lang.get();
            let Some(values) = parts.iter().map(|part| number(tool, part)).collect::<Option<Vec<f64>>>() else {
                return (None, Some(dl::pwListInvalid.get(lang).to_owned()));
            };
            if values.len() > MOST {
                return (None, Some(dl::pwTooMany.get(lang).to_owned()));
            }
            if !values.iter().all(|&value| check(value)) {
                return (None, Some(problem.get(lang).to_owned()));
            }
            (Some(values), None)
        })
    })
}

/// One number, which must be given and that `check` accepts.
pub(crate) fn read_one(
    tool: Tool,
    text: RwSignal<String>,
    check: fn(f64) -> bool,
    problem: Localized,
) -> Memo<(Option<f64>, Option<String>)> {
    Memo::new(move |_| {
        text.with(|text| {
            let lang = tool.lang.get();
            match number(tool, trim(text)) {
                Some(value) if check(value) => (Some(value), None),
                Some(_) => (None, Some(problem.get(lang).to_owned())),
                None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
            }
        })
    })
}

/// A text box showing its problem, or else its hint, under it.
pub(crate) fn field(
    tool: Tool,
    label: Localized,
    text: RwSignal<String>,
    problem: Signal<Option<String>>,
    note: Option<Localized>,
) -> AnyView {
    let bad = Signal::derive(move || problem.with(Option::is_some));
    let hint = move || problem.get().or_else(|| note.map(|note| tool.t(note)().to_owned()));
    text_box(tool, words(tool, label), text, hint, bad, marked(false, bad), Some("decimal"))
}

fn between(value: f64) -> bool {
    value > 0.0 && value < 1.0
}

fn positive(value: f64) -> bool {
    value > 0.0 && value.is_finite()
}

/// The test: "one-z", "one-t", "two-t", "paired-t", "one-proportion", "two-proportions",
/// "one-variance", "two-variances" or "one-way".
fn power(tool: Tool, test: &'static str) -> Form {
    let proportion = test.contains("proportion");
    let variance = test.contains("variance");
    let anova = test == "one-way";
    // Where the settings keep the effects.
    let key = if proportion {
        "proportions"
    } else if variance {
        "ratios"
    } else {
        "differences"
    };
    let least = if matches!(test, "one-z" | "one-proportion" | "two-proportions") { 1.0 } else { 2.0 };

    let sizes_text = tool.start("sizes", String::new());
    let effects_text = tool.start(key, String::new());
    let powers_text = tool.start("powers", String::new());
    let sizes = read_list(
        tool,
        sizes_text,
        move |value| value.fract() == 0.0 && value >= least && value <= 1e9,
        if least == 1.0 { dl::pwSizeInvalid1 } else { dl::pwSizeInvalid2 },
    );
    let (effect_check, effect_problem): (fn(f64) -> bool, Localized) = if proportion {
        (between, dl::pwProportionInvalid)
    } else if variance {
        (positive, dl::pwRatioInvalid)
    } else if anova {
        (|value| value >= 0.0 && value.is_finite(), dl::pwDifferenceInvalid)
    } else {
        (f64::is_finite, dl::capNumberInvalid)
    };
    let effects = read_list(tool, effects_text, effect_check, effect_problem);
    let powers = read_list(tool, powers_text, between, dl::pwPowerInvalid);

    let sigma_text = tool.start("sigma", if proportion || variance { String::new() } else { "1".to_owned() });
    let sigma = read_one(tool, sigma_text, positive, dl::basicPositiveInvalid);
    let proportion_text = tool.start(if test == "two-proportions" { "baseline" } else { "hypothesized" }, String::new());
    let other = read_one(tool, proportion_text, between, dl::pwOneProportionInvalid);
    let levels_text = tool.start("levels", "3".to_owned());
    let levels = read_one(tool, levels_text, |value| value.fract() == 0.0 && (2.0..=1000.0).contains(&value), dl::pwLevelsInvalid);
    let scale = tool.start("scale", "stdev");
    let method = tool.start("method", "f");
    let alternative = tool.start("alternative", "not-equal");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = read_one(tool, alpha_text, between, dl::pwAlphaInvalid);

    let given = Signal::derive(move || [sizes, effects, powers].iter().filter(|list| list.with(|(values, _)| values.is_some())).count());
    let lists_ok =
        Signal::derive(move || given.get() == 2 && [sizes, effects, powers].iter().all(|list| list.with(|(_, problem)| problem.is_none())));
    let extras_ok = Signal::derive(move || {
        let has = |memo: Memo<(Option<f64>, Option<String>)>| memo.with(|(value, _)| value.is_some());
        has(alpha)
            && match test {
                "one-proportion" | "two-proportions" => has(other),
                "one-variance" | "two-variances" => true,
                "one-way" => has(sigma) && has(levels),
                _ => has(sigma),
            }
    });
    let can_submit = Signal::derive(move || lists_ok.get() && extras_ok.get());

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let list = |memo: Memo<List>| memo.get_untracked().0.unwrap_or_default();
            let mut settings = json!({ "sizes": list(sizes), key: list(effects), "powers": list(powers) });
            let one = |memo: Memo<(Option<f64>, Option<String>)>| memo.get_untracked().0;
            match test {
                "one-proportion" => settings["hypothesized"] = json!(one(other)),
                "two-proportions" => settings["baseline"] = json!(one(other)),
                "one-variance" => settings["scale"] = json!(scale.get_untracked()),
                "two-variances" => {
                    settings["scale"] = json!(scale.get_untracked());
                    settings["method"] = json!(method.get_untracked());
                }
                "one-way" => {
                    settings["levels"] = json!(one(levels));
                    settings["sigma"] = json!(one(sigma));
                }
                _ => settings["sigma"] = json!(one(sigma)),
            }
            if !anova {
                settings["alternative"] = json!(alternative.get_untracked());
            }
            settings["alpha"] = json!(one(alpha));
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let problem = |memo: Memo<List>| Signal::derive(move || memo.with(|(_, problem)| problem.clone()));
            let single = |memo: Memo<(Option<f64>, Option<String>)>| Signal::derive(move || memo.with(|(_, problem)| problem.clone()));
            let sizes_label = match test {
                "two-t" | "two-proportions" | "two-variances" | "one-way" => dl::pwSizesEach,
                _ => dl::pwSizes,
            };
            let (effects_label, effects_hint): (Signal<Localized>, Localized) = match test {
                "one-proportion" => (Signal::stored(dl::pwProportions), dl::pwProportionsHint),
                "two-proportions" => (Signal::stored(dl::pwProportions1), dl::pwProportions1Hint),
                "one-variance" | "two-variances" => (
                    Signal::derive(move || if scale.get() == "variance" { dl::pwRatiosVar } else { dl::pwRatiosSd }),
                    if test == "one-variance" { dl::pwRatioOneHint } else { dl::pwRatioTwoHint },
                ),
                "one-way" => (Signal::stored(dl::pwLargest), dl::pwLargestHint),
                "two-t" => (Signal::stored(dl::pwDifferences), dl::pwDifferencesTwoHint),
                "paired-t" => (Signal::stored(dl::pwDifferences), dl::pwDifferencesPairedHint),
                _ => (Signal::stored(dl::pwDifferences), dl::pwDifferencesHint),
            };
            let effects_field = {
                let bad = Signal::derive(move || effects.with(|(_, problem)| problem.is_some()));
                let hint = move || effects.with(|(_, problem)| problem.clone()).or_else(|| Some(tool.t(effects_hint)().to_owned()));
                text_box(
                    tool,
                    move || tool.t(effects_label.get())().to_owned(),
                    effects_text,
                    hint,
                    bad,
                    marked(false, bad),
                    Some("decimal"),
                )
            };
            let extra = match test {
                "one-proportion" => field(tool, dl::pwHypothesized, proportion_text, single(other), None),
                "two-proportions" => field(tool, dl::pwBaseline, proportion_text, single(other), None),
                "one-variance" | "two-variances" => {
                    let scales = radios(tool, "power-scale", dl::pwScale, &[("stdev", dl::pwScaleSd), ("variance", dl::pwScaleVar)], scale);
                    let methods = (test == "two-variances").then(|| {
                        let options = || vec![("f", dl::pwMethodF), ("levene", dl::pwMethodLevene)];
                        choice(tool, dl::pwMethod, options, method.into(), move |chosen| method.set(chosen), || None)
                    });
                    view! { {scales} {methods} }.into_any()
                }
                "one-way" => view! {
                    {field(tool, dl::pwLevels, levels_text, single(levels), None)}
                    {field(tool, dl::meansStdev, sigma_text, single(sigma), Some(dl::pwSigmaHint))}
                }
                .into_any(),
                "paired-t" => field(tool, dl::pwSigmaPaired, sigma_text, single(sigma), Some(dl::pwSigmaHint)),
                "one-z" => field(tool, dl::meansSigmaField, sigma_text, single(sigma), Some(dl::pwSigmaHint)),
                _ => field(tool, dl::meansStdev, sigma_text, single(sigma), Some(dl::pwSigmaHint)),
            };
            let alternatives = || vec![("not-equal", dl::meansNotEqual), ("less", dl::meansLess), ("greater", dl::meansGreater)];
            let two_of_three = move || {
                let missing = given.get() != 2;
                view! {
                    <p class=if missing { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {tool.t(dl::pwTwoOfThree)}
                    </p>
                }
            };
            view! {
                {two_of_three}
                {field(tool, sizes_label, sizes_text, problem(sizes), None)}
                {effects_field}
                {field(tool, dl::pwPowers, powers_text, problem(powers), Some(dl::pwPowersHint))}
                {extra}
                {(!anova).then(|| choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None))}
                {field(tool, dl::pwAlpha, alpha_text, single(alpha), None)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn one_z(tool: Tool) -> Form {
    power(tool, "one-z")
}

pub(crate) fn one_t(tool: Tool) -> Form {
    power(tool, "one-t")
}

pub(crate) fn two_t(tool: Tool) -> Form {
    power(tool, "two-t")
}

pub(crate) fn paired_t(tool: Tool) -> Form {
    power(tool, "paired-t")
}

pub(crate) fn one_proportion(tool: Tool) -> Form {
    power(tool, "one-proportion")
}

pub(crate) fn two_proportions(tool: Tool) -> Form {
    power(tool, "two-proportions")
}

pub(crate) fn one_variance(tool: Tool) -> Form {
    power(tool, "one-variance")
}

pub(crate) fn two_variances(tool: Tool) -> Form {
    power(tool, "two-variances")
}

pub(crate) fn one_way(tool: Tool) -> Form {
    power(tool, "one-way")
}
