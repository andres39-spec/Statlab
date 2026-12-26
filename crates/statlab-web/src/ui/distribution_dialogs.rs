//! Graph › Probability plot and Graph › Distribution plot, a translation of v1's
//! `src/analyses/DistributionGraphDialogs.tsx`.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value as Json, json};
use statlab_core::distribution_catalog::DistributionId;
use statlab_data::json::from_serde;
use statlab_data::regional::Decimal;
use statlab_data::settings::valid;
use statlab_report::i18n::{Localized, dialogs as dl, strings as ui};
use statlab_report::views::distribution_text::distribution_name;

use super::analyses::{initial_columns, number, numeric_columns, words};
use super::calc_tools::{DistributionState, distribution_fields};
use super::remember::{at, given};
use super::tools::{Form, Tool, check, choice, column_list, empty, marked, radio, text_box};

/// The distributions a probability plot fits (`PLOT_DISTRIBUTIONS`).
const PLOT_DISTRIBUTIONS: [&str; 4] = ["normal", "lognormal", "exponential", "weibull"];

/// Graph › Probability plot: numeric columns against a fitted normal, lognormal, exponential or
/// Weibull.
pub(crate) fn probability_plot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&numeric, tool));
    let distribution = tool.start("distribution", "normal");
    let intervals = tool.start_from(true, |saved| Some(given(saved, "level")));
    let level_text = if tool.saved().is_some_and(|saved| !given(&saved, "level")) {
        tool.start_from(tool.usual_level(), |_| None)
    } else {
        tool.start_level("level")
    };
    let level = Memo::new(move |_| level_text.with(|text| number(tool, text)));
    let level_ok = Signal::derive(move || !intervals.get() || level.get().is_some_and(|level| (50.0..=99.9).contains(&level)));
    Form {
        wide: false,
        can_submit: Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && level_ok.get()),
        submit: Rc::new(move || {
            let level = if intervals.get_untracked() { level.get_untracked() } else { None };
            tool.run(json!({ "columns": chosen.get_untracked(), "distribution": distribution.get_untracked(), "level": level }))
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let options = || PLOT_DISTRIBUTIONS.iter().map(|&id| (id, distribution_name(id).unwrap_or(ui::distribution))).collect();
            let level_field = move || {
                intervals.get().then(|| {
                    let bad = Signal::derive(move || !level_ok.get());
                    text_box(
                        tool,
                        words(tool, dl::capLevel),
                        level_text,
                        move || (!level_ok.get()).then(|| tool.t(dl::capLevelInvalid)().to_owned()),
                        bad,
                        marked(true, bad),
                        Some("decimal"),
                    )
                })
            };
            view! {
                {column_list(tool, words(tool, dl::analysisVariables), numeric, chosen, None, Signal::stored(false))}
                {choice(
                    tool,
                    ui::distribution,
                    options,
                    distribution.into(),
                    move |id| distribution.set(id),
                    move || (distribution.get() != "normal").then(|| tool.t(dl::ppPositiveHint)().to_owned()),
                )}
                {check(tool, dl::ppIntervals, intervals)}
                {level_field}
            }
            .into_any()
        }),
    }
}

/// The most distributions one plot shows.
const MAX_DISTRIBUTIONS: usize = 4;

const AREAS: [(&str, Localized); 5] = [
    ("none", dl::dpAreaNone),
    ("right", dl::dpAreaRight),
    ("left", dl::dpAreaLeft),
    ("both", dl::dpAreaBoth),
    ("middle", dl::dpAreaMiddle),
];

/// The shaded area's settings, or the problem with them.
fn shade_of(tool: Tool, area: &str, by: &str, probability: &str, xs: &[String; 2]) -> Result<Json, String> {
    let lang = tool.lang.get();
    if by == "probability" {
        return match number(tool, probability) {
            Some(p) if p > 0.0 && p < 1.0 => Ok(json!({ "by": by, "area": area, "values": [p] })),
            _ => Err(dl::dpProbabilityInvalid.get(lang).to_owned()),
        };
    }
    let two = area == "both" || area == "middle";
    let values: Option<Vec<f64>> = xs[..if two { 2 } else { 1 }].iter().map(|text| number(tool, text)).collect();
    match values {
        None => Err(dl::dpXInvalid.get(lang).to_owned()),
        Some(values) if two && values[0] >= values[1] => Err(dl::dpXOrder.get(lang).to_owned()),
        Some(values) => Ok(json!({ "by": by, "area": area, "values": values })),
    }
}

/// Graph › Distribution plot: one to four distributions, or one with an area shaded.
pub(crate) fn distribution_plot(tool: Tool) -> Form {
    let regional = tool.regional;
    let states = tool.start_from(vec![(0_u32, DistributionState::new(DistributionId::Normal, regional))], |saved| {
        let saved: Option<Vec<(u32, DistributionState)>> = saved
            .get("distributions")?
            .as_array()?
            .iter()
            .enumerate()
            .map(|(key, each)| Some((key as u32, DistributionState::of(each.get("id")?.as_str()?, each.get("values")?, regional)?)))
            .collect();
        saved.filter(|states| !states.is_empty())
    });
    let next_key = StoredValue::new(states.with_untracked(Vec::len) as u32);
    // A distribution added later belongs to the dialog, not to the add button, which leaves the
    // page at four distributions and would take their signals with it.
    let owner = StoredValue::new(Owner::current());
    let area = tool.start("shade.area", "none");
    let by = tool.start("shade.by", "probability");
    let probability_text = tool.start_from(if regional.decimal == Decimal::Comma { "0,05" } else { "0.05" }.to_owned(), |saved| {
        (at(saved, "shade.by")? == "probability").then(|| at(saved, "shade.values.0")?.as_f64().map(|p| tool.number_words(p)))?
    });
    let x_texts = [0, 1].map(|i| {
        tool.start_from(String::new(), |saved| {
            (at(saved, "shade.by")? == "x").then(|| at(saved, &format!("shade.values.{i}"))?.as_f64().map(|x| tool.number_words(x)))?
        })
    });

    // Each distribution's parameters, or the problem with them.
    let read = Memo::new(move |_| {
        let lang = tool.lang.get();
        states.with(|states| states.iter().map(|(_, state)| state.read(regional, lang)).collect::<Vec<_>>())
    });
    let single = Signal::derive(move || states.with(Vec::len) == 1);
    let shade = Memo::new(move |_| {
        let area = area.get();
        if !single.get() || area == "none" {
            return Ok(Json::Null);
        }
        let xs = x_texts.map(|text| text.get());
        probability_text.with(|probability| shade_of(tool, area, by.get(), probability, &xs))
    });
    let settings = Memo::new(move |_| {
        let distributions: Vec<Json> = states.with(|states| {
            read.with(|read| {
                states
                    .iter()
                    .zip(read)
                    .filter_map(|((_, state), entry)| {
                        entry.as_ref().ok().map(|values| json!({ "id": state.id.get().as_str(), "values": values }))
                    })
                    .collect()
            })
        });
        json!({ "distributions": distributions, "shade": shade.get().unwrap_or(Json::Null) })
    });
    let problem = Memo::new(move |_| {
        let parameters = read.with(|read| read.iter().find_map(|entry| entry.as_ref().err().map(|(problem, _)| problem.clone())));
        parameters.or_else(|| shade.get().err())
    });
    let ok = Signal::derive(move || {
        problem.with(Option::is_none) && settings.with(|settings| valid("graph.distribution", &from_serde(settings)))
    });
    let shade_problem = Signal::derive(move || shade.with(Result::is_err));

    Form {
        wide: true,
        can_submit: ok,
        submit: Rc::new(move || tool.run(settings.get_untracked())),
        submit_label: None,
        body: Box::new(move || {
            let blocks = move || {
                states
                    .get()
                    .into_iter()
                    .map(|(key, state)| {
                        let place = move || states.with(|states| states.iter().position(|(each, _)| *each == key).unwrap_or(0));
                        let bad = Signal::derive(move || {
                            read.with(|read| read.get(place()).and_then(|entry| entry.as_ref().err().map(|(_, bad)| *bad)).unwrap_or(-2))
                        });
                        let n = move || (place() + 1).to_string();
                        view! {
                            <fieldset class="dist-block" aria-label=move || single.get().then(|| tool.t(ui::distribution)())>
                                {move || (!single.get()).then(|| view! { <legend>{move || tool.say(dl::dpDistributionN, &[("n", &n())])}</legend> })}
                                {distribution_fields(tool, state, bad)}
                                {move || {
                                    (!single.get())
                                        .then(|| {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="link-button dist-block__remove"
                                                    on:click=move |_| states.update(|states| states.retain(|(each, _)| *each != key))
                                                >
                                                    {move || tool.say(dl::dpRemove, &[("n", &n())])}
                                                </button>
                                            }
                                        })
                                }}
                            </fieldset>
                        }
                    })
                    .collect_view()
            };
            let can_add = Memo::new(move |_| states.with(Vec::len) < MAX_DISTRIBUTIONS);
            let add = move || {
                can_add.get().then(|| {
                    view! {
                        <button
                            type="button"
                            class="link-button dist-add"
                            on:click=move |_| {
                                let last = states.with_untracked(|states| states.last().map_or(DistributionId::Normal, |(_, state)| state.id.get_untracked()));
                                let key = next_key.get_value();
                                next_key.set_value(key + 1);
                                let make = || DistributionState::new(last, regional);
                                let state = owner.with_value(|owner| owner.as_ref().map_or_else(make, |owner| owner.with(make)));
                                states.update(|states| states.push((key, state)));
                            }
                        >
                            {tool.t(dl::dpAdd)}
                        </button>
                    }
                })
            };
            let x_field = move |i: usize, label: Localized| {
                let text = x_texts[i];
                let invalid = Signal::derive(move || shade_problem.get() && text.with(|text| number(tool, text).is_none()));
                text_box(tool, words(tool, label), text, || None, invalid, String::new, Some("decimal"))
            };
            let shade_fields = move || {
                let area_now = area.get();
                (area_now != "none").then(|| {
                    let two = area_now == "both" || area_now == "middle";
                    let values = move || {
                        if by.get() == "probability" {
                            let hint = match area_now {
                                "both" => dl::dpProbabilityBothHint,
                                "middle" => dl::dpProbabilityMiddleHint,
                                _ => dl::dpProbabilityTailHint,
                            };
                            text_box(
                                tool,
                                words(tool, dl::dpProbabilityField),
                                probability_text,
                                move || Some(tool.t(hint)().to_owned()),
                                shade_problem,
                                String::new,
                                Some("decimal"),
                            )
                        } else if two {
                            view! { <div class="tool__row">{x_field(0, dl::dpXLow)} {x_field(1, dl::dpXHigh)}</div> }.into_any()
                        } else {
                            x_field(0, dl::dpX)
                        }
                    };
                    let discrete = move || {
                        let discrete = states.with(|states| states.first().is_some_and(|(_, state)| state.id.get().spec().discrete));
                        discrete.then(|| {
                            let hint = if by.get() == "x" { dl::dpDiscreteXHint } else { dl::dpDiscreteProbabilityHint };
                            view! { <p class="field__hint">{tool.t(hint)}</p> }
                        })
                    };
                    view! {
                        <div class="field--nested dist-shade">
                            <fieldset class="field field--radios">
                                <legend class="field__label">{tool.t(dl::dpShadeBy)}</legend>
                                {radio(tool, "dist-shade-by", "probability", dl::dpByProbability, by)}
                                {radio(tool, "dist-shade-by", "x", dl::dpByX, by)}
                            </fieldset>
                            {values}
                            {discrete}
                        </div>
                    }
                })
            };
            let shading = move || {
                if single.get() {
                    view! {
                        {choice(tool, dl::dpShade, || AREAS.to_vec(), area.into(), move |chosen| area.set(chosen), || None)}
                        {shade_fields}
                    }
                    .into_any()
                } else {
                    view! { <p class="field__hint">{tool.t(dl::dpShadeOne)}</p> }.into_any()
                }
            };
            view! {
                {blocks}
                {add}
                {shading}
                {move || problem.get().map(|problem| view! { <p class="tool__preview tool__preview--error" role="status">{problem}</p> })}
            }
            .into_any()
        }),
    }
}
