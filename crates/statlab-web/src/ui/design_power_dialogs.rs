//! Stat › Power and Sample Size › 2-level factorial design and Plackett-Burman design: the
//! design (its factors, its corner runs and, for a factorial, the model's terms), two of
//! replicates, effects and power values, each a list of numbers separated by spaces, the center
//! points, the blocks, the curvature term, the standard deviation and the significance level;
//! StatLab works out the third list.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::doe_design::{MOST_FACTORIAL_FACTORS, MOST_PB_FACTORS, PB_RUNS, TwoLevel};
use statlab_report::i18n::{Localized, dialogs as dl, translate};

use super::analyses::words;
use super::doe_dialogs::{count_in, order_word, roman};
use super::power_dialogs::{List, field, read_list, read_one};
use super::tools::{Form, Tool, check, pick, radios};

type One = Memo<(Option<f64>, Option<String>)>;

fn between(value: f64) -> bool {
    value > 0.0 && value < 1.0
}

fn positive(value: f64) -> bool {
    value > 0.0 && value.is_finite()
}

pub(crate) fn factorial(tool: Tool) -> Form {
    design_power(tool, true)
}

pub(crate) fn plackett_burman(tool: Tool) -> Form {
    design_power(tool, false)
}

/// The corner runs a design of k factors can have.
fn run_options(factorial: bool, k: usize) -> Vec<usize> {
    if factorial { TwoLevel::run_choices(k) } else { PB_RUNS.iter().copied().filter(|&runs| runs > k).collect() }
}

fn design_power(tool: Tool, factorial: bool) -> Form {
    let most = if factorial { MOST_FACTORIAL_FACTORS } else { MOST_PB_FACTORS };
    let factors_text = tool.start("factors", if factorial { "3" } else { "7" }.to_owned());
    let factors = Memo::new(move |_| {
        factors_text.with(|text| {
            statlab_data::js::trim(text).parse::<usize>().ok().filter(|k| (2..=most).contains(k)).map(|k| (k, run_options(factorial, k)))
        })
    });
    let runs = tool.start("corners", if factorial { 8 } else { 12 });
    // A change of the factors keeps the runs when the design still has them, else takes the fewest.
    Effect::new(move |_| {
        if let Some((_, options)) = factors.get()
            && !options.contains(&runs.get_untracked())
            && let Some(&first) = options.first()
        {
            runs.set(first);
        }
    });
    let order = tool.start_from("2", order_word);

    let replicates_text = tool.start("replicates", String::new());
    let effects_text = tool.start("effects", String::new());
    let powers_text = tool.start("powers", String::new());
    let replicates =
        read_list(tool, replicates_text, |value| value.fract() == 0.0 && (1.0..=1e6).contains(&value), dl::dpReplicatesInvalid);
    let effects = read_list(tool, effects_text, positive, dl::dpEffectInvalid);
    let powers = read_list(tool, powers_text, between, dl::pwPowerInvalid);
    let centers_text = tool.start("centers", "0".to_owned());
    let centers = read_one(tool, centers_text, |value| value.fract() == 0.0 && (0.0..=1e6).contains(&value), dl::dpCentersInvalid);
    let blocks = tool.start("blocks", false);
    let curvature = tool.start("curvature", true);
    let sigma_text = tool.start("sigma", "1".to_owned());
    let sigma = read_one(tool, sigma_text, positive, dl::basicPositiveInvalid);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = read_one(tool, alpha_text, between, dl::pwAlphaInvalid);

    // The model's order, no higher than the factors.
    let order_of = move |k: usize| order.get().parse::<usize>().unwrap_or(2).min(k);
    let terms = Memo::new(move |_| {
        let (k, options) = factors.get()?;
        let corners = runs.get();
        if !options.contains(&corners) {
            return None;
        }
        if factorial { TwoLevel::of(k, corners).map(|design| design.model_terms(order_of(k))) } else { Some(k) }
    });

    let given =
        Signal::derive(move || [replicates, effects, powers].iter().filter(|list| list.with(|(values, _)| values.is_some())).count());
    let lists_ok = Signal::derive(move || {
        given.get() == 2 && [replicates, effects, powers].iter().all(|list| list.with(|(_, problem)| problem.is_none()))
    });
    let has = |memo: One| memo.with(|(value, _)| value.is_some());
    let can_submit = Signal::derive(move || lists_ok.get() && terms.get().is_some() && has(centers) && has(sigma) && has(alpha));

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let Some((k, _)) = factors.get_untracked() else { return };
            let list = |memo: Memo<List>| memo.get_untracked().0.unwrap_or_default();
            let one = |memo: One| memo.get_untracked().0;
            let mut settings = json!({
                "factors": k,
                "corners": runs.get_untracked(),
                "replicates": list(replicates),
                "effects": list(effects),
                "powers": list(powers),
                "centers": one(centers),
                "blocks": blocks.get_untracked(),
                "curvature": curvature.get_untracked(),
                "sigma": one(sigma),
                "alpha": one(alpha),
            });
            if factorial {
                settings["order"] = json!(order.get_untracked().parse::<usize>().unwrap_or(2).min(k));
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            let problem = |memo: Memo<List>| Signal::derive(move || memo.with(|(_, problem)| problem.clone()));
            let single = |memo: One| Signal::derive(move || memo.with(|(_, problem)| problem.clone()));
            let factors_problem = Signal::derive(move || {
                factors.with(Option::is_none).then(|| tool.say(dl::doeFactorsInvalid, &[("max", &most.to_string())]))
            });
            let factors_hint: Localized = dl::doeFactors;
            let run_choices = move || {
                let lang = tool.lang.get();
                let Some((k, options)) = factors.get() else { return Vec::new() };
                options
                    .into_iter()
                    .map(|corners| {
                        let count = count_in(corners, lang);
                        let label = match (factorial, TwoLevel::of(k, corners)) {
                            (true, Some(design)) if design.p() > 0 => translate(
                                &dl::doeRunsFraction,
                                lang,
                                &[
                                    ("runs", &count),
                                    ("fraction", &(1usize << design.p()).to_string()),
                                    ("resolution", &design.resolution().map(roman).unwrap_or_default()),
                                ],
                            ),
                            (true, _) => translate(&dl::doeRunsFull, lang, &[("runs", &count)]),
                            (false, _) => translate(&dl::doeRunsPb, lang, &[("runs", &count)]),
                        };
                        (corners, label)
                    })
                    .collect::<Vec<_>>()
            };
            let runs_hint = move || Some(tool.t(if factorial { dl::doeRunsHint } else { dl::doeRunsPbHint })().to_owned());
            let two_of_three = move || {
                let missing = given.get() != 2;
                view! {
                    <p class=if missing { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {tool.t(dl::dpTwoOfThree)}
                    </p>
                }
            };
            let model = move || {
                terms.get().map(|terms| {
                    let lang = tool.lang.get();
                    let text = translate(&dl::dpTerms, lang, &[("terms", &count_in(terms, lang)), ("runs", &count_in(runs.get(), lang))]);
                    view! { <p class="tool__preview" role="status">{text}</p> }
                })
            };
            view! {
                {two_of_three}
                {field(tool, factors_hint, factors_text, factors_problem, None)}
                {pick(tool, words(tool, dl::doeRuns), run_choices, runs, runs_hint)}
                {factorial.then(|| radios(tool, "design-power-order", dl::facOrder, &[("1", dl::facOrder1), ("2", dl::facOrder2), ("3", dl::facOrder3), ("15", dl::facOrderAll)], order))}
                {model}
                {field(tool, dl::dpReplicates, replicates_text, problem(replicates), Some(dl::dpReplicatesHint))}
                {field(tool, dl::dpEffects, effects_text, problem(effects), Some(dl::dpEffectsHint))}
                {field(tool, dl::pwPowers, powers_text, problem(powers), Some(dl::pwPowersHint))}
                {field(tool, dl::dpCenters, centers_text, single(centers), None)}
                {check(tool, dl::dpBlocks, blocks)}
                {check(tool, dl::dpCurvature, curvature)}
                {field(tool, dl::meansStdev, sigma_text, single(sigma), Some(dl::dpSigmaHint))}
                {field(tool, dl::pwAlpha, alpha_text, single(alpha), None)}
            }
            .into_any()
        }),
    }
}
