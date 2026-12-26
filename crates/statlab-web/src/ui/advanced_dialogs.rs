//! Graph › Advanced plots › Parallel coordinates plot, Binned scatterplot and Wafer plot (P10).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::graphs::group_index;

use super::analyses::{
    as_i64, group_count, group_select, hint, initial_columns, labelled_group_select, numeric_columns, other_columns, words,
};
use super::association_dialogs::{field_of, read};
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, choice, column_choice, column_list, empty, marked, pick, radios, text_box};
use super::workspace::focus_later;

/// The most axes and groups of a parallel coordinates plot, and wafers drawn one by one.
const MOST_AXES: usize = 20;
const MOST_GROUPS: usize = 7;
const MOST_WAFERS: usize = 25;

/// The numeric column other than `not` to start with: the first of `preferred`, else the first.
fn another(numeric: &[usize], not: &[i64], preferred: &[usize]) -> i64 {
    let free = |index: &&usize| !not.contains(&(**index as i64));
    preferred.iter().find(free).or_else(|| numeric.iter().find(free)).map_or(-1, |&index| index as i64)
}

/// A note in place of the form when the worksheet has too few numeric columns.
fn too_few(tool: Tool, count: usize, need: &'static str) -> AnyView {
    if count == 0 {
        return empty(tool, dl::analysisNoNumeric);
    }
    view! { <p class="tool__empty">{move || tool.say(dl::graphNeedColumns, &[("n", need)])}</p> }.into_any()
}

/// The chosen axes in order, each with a check box that turns it upside down and buttons that move
/// it, which keep the focus on the axis they moved.
fn axis_order(tool: Tool, chosen: RwSignal<Vec<usize>>, flipped: RwSignal<Vec<usize>>) -> AnyView {
    let base = tool.field_id();
    let legend = format!("{base}-legend");
    let rows = move || {
        let axes = chosen.get();
        let count = axes.len();
        axes.into_iter()
            .enumerate()
            .map(|(k, column)| {
                let name = tool.column_title(column);
                let id = {
                    let base = base.clone();
                    move |k: usize, action: &str| format!("{base}-{k}-{action}")
                };
                let button = |to: usize, action: &'static str, mark: &'static str, text: Localized, off: bool| {
                    let label = {
                        let name = name.clone();
                        move || tool.say(text, &[("name", &name)])
                    };
                    let next = id.clone();
                    let moved = move |_| {
                        chosen.update(|axes| axes.swap(k, to));
                        // At either end the button that moved it is off, so the other one takes the focus.
                        let action = match action {
                            "left" if to == 0 => "right",
                            "right" if to + 1 == count => "left",
                            action => action,
                        };
                        focus_later(next(to, action));
                    };
                    view! {
                        <button
                            type="button"
                            id=id(k, action)
                            class="axis-order__move"
                            aria-label=label.clone()
                            title=label
                            disabled=off
                            on:click=moved
                        >
                            {mark}
                        </button>
                    }
                };
                let left = button(k.saturating_sub(1), "left", "↑", dl::advAxisLeft, k == 0);
                let right = button((k + 1).min(count - 1), "right", "↓", dl::advAxisRight, k + 1 == count);
                let flip_label = {
                    let name = name.clone();
                    move || tool.say(dl::advFlipAxis, &[("name", &name)])
                };
                let flip = move |event| {
                    let on = event_target_checked(&event);
                    flipped.update(|flipped| {
                        flipped.retain(|&index| index != column);
                        if on {
                            flipped.push(column);
                        }
                    });
                };
                view! {
                    <li class="axis-order__axis">
                        <span class="axis-order__name">{name.clone()}</span>
                        <label class="axis-order__flip">
                            <input
                                type="checkbox"
                                aria-label=flip_label
                                prop:checked=move || flipped.with(|flipped| flipped.contains(&column))
                                on:change=flip
                            />
                            {tool.t(dl::advFlip)}
                        </label>
                        {left}
                        {right}
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class="field">
            <span class="field__label" id=legend.clone()>
                {tool.t(dl::advAxes)}
            </span>
            <ol class="axis-order" aria-labelledby=legend>
                {rows}
            </ol>
            <span class="field__hint">{tool.t(dl::advAxesHint)}</span>
        </div>
    }
    .into_any()
}

/// Graph › Advanced plots › Parallel coordinates plot.
pub(crate) fn parallel(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = initial_columns(&numeric, tool);
    // The axes in the order drawn: a column just chosen goes to the end, and none moves by itself.
    let usual = if start.len() >= 2 {
        start
    } else if numeric.len() <= 8 {
        numeric.clone()
    } else {
        Vec::new()
    };
    let chosen = tool.start("columns", usual);
    let picked = RwSignal::new(chosen.get_untracked());
    Effect::new(move |_| {
        let picked = picked.get();
        chosen.update(|axes| {
            axes.retain(|index| picked.contains(index));
            axes.extend(picked.iter().copied().filter(|index| !axes.contains(index)).collect::<Vec<_>>());
        });
    });
    // A memo, so that moving an axis redraws the rows and not the list, whose buttons keep the focus.
    let several = Memo::new(move |_| chosen.with(Vec::len) >= 2);
    let flipped = tool.start("flipped", Vec::<usize>::new());
    let scale = tool.start("scale", "range");
    let group = tool.start("group", -1_i64);
    let labels = Memo::new(move |_| {
        let natural = natural_order();
        usize::try_from(group.get())
            .ok()
            .and_then(|column| group_index(&tool.worksheet().worksheet, Some(column), tool.regional, &natural))
            .map_or_else(Vec::new, |index| index.labels)
    });
    // The last group is on top until another is chosen, or the settings it opened with name one.
    let named = labels.get_untracked();
    let top = tool.start_from(named.len().saturating_sub(1), |saved| named.iter().position(|label| saved["top"].as_str() == Some(label)));
    Effect::new(move |before: Option<Vec<String>>| {
        let labels = labels.get();
        if before.is_some_and(|before| before != labels) {
            top.set(labels.len().saturating_sub(1));
        }
        labels
    });
    let wrong = Signal::derive(move || picked.with(|picked| !picked.is_empty() && !(2..=MOST_AXES).contains(&picked.len())));
    let can_submit = Signal::derive(move || {
        chosen.with(|axes| (2..=MOST_AXES).contains(&axes.len()) && !axes.contains(&usize::try_from(group.get()).unwrap_or(usize::MAX)))
            && group_count(&tool.worksheet().worksheet, group.get()) <= MOST_GROUPS
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let axes = chosen.get_untracked();
            let turned: Vec<usize> = flipped.get_untracked().into_iter().filter(|index| axes.contains(index)).collect();
            let top = labels.with_untracked(|labels| labels.get(top.get_untracked()).cloned());
            tool.run(
                json!({ "columns": axes, "scale": scale.get_untracked(), "flipped": turned, "group": group.get_untracked(), "top": top }),
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 2 {
                return too_few(tool, numeric.len(), "2");
            }
            let list_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || tool.t(if wrong.get() { dl::advTwoAxes } else { dl::advColumnsHint })().to_owned()));
            view! {
                {column_list(tool, words(tool, dl::advColumns), numeric.clone(), picked, list_hint, wrong)}
                {move || several.get().then(|| axis_order(tool, chosen, flipped))}
                {radios(
                    tool,
                    "parallel-scale",
                    dl::advAxisScale,
                    &[("range", dl::advScaleRange), ("z", dl::advScaleZ), ("common", dl::advScaleCommon)],
                    scale,
                )}
                {group_select(tool, move || as_i64(&chosen.get()), group, MOST_GROUPS, words(tool, dl::advGroupsHint))}
                {move || {
                    (2..=MOST_GROUPS).contains(&labels.with(Vec::len)).then(|| {
                        pick(
                            tool,
                            words(tool, dl::advTop),
                            move || labels.get().into_iter().enumerate().collect(),
                            top,
                            move || Some(tool.t(dl::advTopHint)().to_owned()),
                        )
                    })
                }}
            }
            .into_any()
        }),
    }
}

/// Graph › Advanced plots › Binned scatterplot.
pub(crate) fn binned_scatterplot(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    // Two selected columns are X and then Y, as for a scatterplot.
    let start = initial_columns(&numeric, tool);
    let first_x = another(&numeric, &[], &start);
    let x = tool.start("x", first_x);
    let y = tool.start("y", another(&numeric, &[first_x], &start));
    let shape = tool.start("shape", "rectangles");
    let rule = tool.start("rule", "auto");
    let bins = |path| {
        let text = tool.start(path, "20".to_owned());
        (text, read(tool, text, |k| (1.0..=100.0).contains(&k) && k.fract() == 0.0, dl::advBinsInvalid))
    };
    let ((x_bins_text, x_bins), (y_bins_text, y_bins)) = (bins("xBins"), bins("yBins"));
    let typed = |path, check: fn(f64) -> bool, problem| {
        let text = tool.start(path, String::new());
        (text, read(tool, text, check, problem))
    };
    let (x_width_text, x_width) = typed("xWidth", |w| w > 0.0, dl::advWidthInvalid);
    let (y_width_text, y_width) = typed("yWidth", |w| w > 0.0, dl::advWidthInvalid);
    let (x_start_text, x_start) = typed("xStart", f64::is_finite, dl::capNumberInvalid);
    let (y_start_text, y_start) = typed("yStart", f64::is_finite, dl::capNumberInvalid);
    let means = tool.start("means", false);
    let scale = tool.start("scale", "linear");
    let can_submit = Signal::derive(move || {
        let given = |field: Memo<(Option<f64>, Option<String>)>| field.with(|(value, _)| value.is_some());
        let sound = |field: Memo<(Option<f64>, Option<String>)>| field.with(|(_, problem)| problem.is_none());
        x.get() >= 0
            && y.get() >= 0
            && x.get() != y.get()
            && match rule.get() {
                "count" => given(x_bins) && given(y_bins),
                "width" => given(x_width) && given(y_width) && sound(x_start) && sound(y_start),
                _ => true,
            }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let rule = rule.get_untracked();
            let when = |on: &str, field: Memo<(Option<f64>, Option<String>)>| field.get_untracked().0.filter(|_| rule == on);
            tool.run(json!({
                "y": y.get_untracked(),
                "x": x.get_untracked(),
                "shape": shape.get_untracked(),
                "rule": rule,
                "xBins": when("count", x_bins),
                "yBins": when("count", y_bins),
                "xWidth": when("width", x_width),
                "yWidth": when("width", y_width),
                "xStart": when("width", x_start),
                "yStart": when("width", y_start),
                "means": means.get_untracked(),
                "scale": scale.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 2 {
                return too_few(tool, numeric.len(), "2");
            }
            let but = |other: RwSignal<i64>| {
                let numeric = numeric.clone();
                Signal::derive(move || numeric.iter().copied().filter(|&index| index as i64 != other.get()).collect())
            };
            view! {
                {column_choice(tool, words(tool, dl::graphSurfaceY), but(x), y.into(), move |column| y.set(column), false, None)}
                {column_choice(tool, words(tool, dl::graphSurfaceX), but(y), x.into(), move |column| x.set(column), false, None)}
                {radios(
                    tool,
                    "binned-shape",
                    dl::advShape,
                    &[("rectangles", dl::advRectangles), ("hexagons", dl::advHexagons)],
                    shape,
                )}
                {radios(
                    tool,
                    "binned-rule",
                    dl::advBins,
                    &[("auto", dl::advBinsAuto), ("count", dl::advBinsCount), ("width", dl::advBinsWidth)],
                    rule,
                )}
                {move || match rule.get() {
                    "count" => view! {
                        {field_of(tool, dl::advXBins, x_bins_text, x_bins, None, true)}
                        {field_of(tool, dl::advYBins, y_bins_text, y_bins, None, true)}
                    }
                    .into_any(),
                    "width" => view! {
                        {field_of(tool, dl::advXWidth, x_width_text, x_width, None, true)}
                        {field_of(tool, dl::advYWidth, y_width_text, y_width, None, true)}
                        {field_of(tool, dl::advXStart, x_start_text, x_start, Some(dl::advStartHint), false)}
                        {field_of(tool, dl::advYStart, y_start_text, y_start, Some(dl::advStartHint), false)}
                    }
                    .into_any(),
                    _ => ().into_any(),
                }}
                {radios(tool, "binned-scale", dl::advCountScale, &[("linear", dl::advLinear), ("log", dl::advLog)], scale)}
                {check(tool, dl::advMeans, means)}
            }
            .into_any()
        }),
    }
}

/// Graph › Advanced plots › Wafer plot.
pub(crate) fn wafer(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let start = initial_columns(&numeric, tool);
    let first_x = another(&numeric, &[], &start);
    let first_y = another(&numeric, &[first_x], &start);
    let (x, y) = (tool.start("x", first_x), tool.start("y", first_y));
    let measure = tool.start("measure", "value");
    let value = tool.start("value", another(&numeric, &[first_x, first_y], &start));
    let is_numeric = numeric.clone();
    // A code may be text; a measurement is a number.
    let values = Signal::derive(move || {
        let not = [x.get(), y.get()];
        if measure.get() == "code" {
            other_columns(tool, &not)
        } else {
            is_numeric.iter().copied().filter(|&index| !not.contains(&(index as i64))).collect::<Vec<_>>()
        }
    });
    let pass_text = tool.start("pass", String::new());
    let by_wafer = tool.start("wafer", -1_i64);
    let layout = tool.start("layout", "each");
    let positive = |path, check: fn(f64) -> bool, start: &str, problem| {
        let text = tool.start(path, start.to_owned());
        (text, read(tool, text, check, problem))
    };
    let (diameter_text, diameter) = positive("diameter", |d| d > 0.0, "", dl::advDiameterInvalid);
    let (exclusion_text, exclusion) = positive("exclusion", |e| (0.0..=1e6).contains(&e), "0", dl::advExclusionInvalid);
    let (rings_text, rings) = positive("rings", |k| (1.0..=10.0).contains(&k) && k.fract() == 0.0, "3", dl::advRingsInvalid);
    let (target_text, target) = positive("target", f64::is_finite, "", dl::capNumberInvalid);
    let notch = tool.start("notch", "bottom");
    let scale = tool.start("scale", "sequential");
    let smooth = tool.start("smooth", false);
    let wafers = Memo::new(move |_| group_count(&tool.worksheet().worksheet, by_wafer.get()));
    let can_submit = Signal::derive(move || {
        let columns = [x.get(), y.get(), value.get(), by_wafer.get()];
        let apart = (0..4).all(|i| columns[i] < 0 || !columns[..i].contains(&columns[i]));
        let given = |field: Memo<(Option<f64>, Option<String>)>| field.with(|(value, _)| value.is_some());
        columns[..3].iter().all(|&column| column >= 0)
            && apart
            && values.with(|values| values.contains(&(value.get().max(0) as usize)))
            && diameter.with(|(d, problem)| problem.is_none() && d.is_none_or(|d| exclusion.with(|(e, _)| d > 2.0 * e.unwrap_or(0.0))))
            && given(exclusion)
            && given(rings)
            && (measure.get() == "code" || scale.get() == "sequential" || given(target))
            && (layout.get() == "stack" || wafers.get() <= MOST_WAFERS)
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let code = measure.get_untracked() == "code";
            let pass = pass_text.get_untracked();
            let diverging = !code && scale.get_untracked() == "diverging";
            tool.run(json!({
                "x": x.get_untracked(),
                "y": y.get_untracked(),
                "measure": measure.get_untracked(),
                "value": value.get_untracked(),
                "pass": (code && !pass.trim().is_empty()).then(|| pass.trim().to_owned()),
                "wafer": by_wafer.get_untracked(),
                "layout": layout.get_untracked(),
                "diameter": diameter.get_untracked().0,
                "notch": notch.get_untracked(),
                "exclusion": exclusion.get_untracked().0.unwrap_or(0.0),
                "rings": rings.get_untracked().0.unwrap_or(3.0),
                "scale": if diverging { "diverging" } else { "sequential" },
                "target": if code { None } else { target.get_untracked().0 },
                "smooth": !code && smooth.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.len() < 2 {
                return too_few(tool, numeric.len(), "2");
            }
            let but = |other: RwSignal<i64>| {
                let numeric = numeric.clone();
                Signal::derive(move || numeric.iter().copied().filter(|&index| index as i64 != other.get()).collect())
            };
            let quiet = Signal::stored(false);
            view! {
                {column_choice(
                    tool,
                    words(tool, dl::advWaferX),
                    but(y),
                    x.into(),
                    move |column| x.set(column),
                    false,
                    hint(tool, dl::advWaferXHint),
                )}
                {column_choice(tool, words(tool, dl::advWaferY), but(x), y.into(), move |column| y.set(column), false, None)}
                {radios(tool, "wafer-measure", dl::advMeasure, &[("value", dl::advMeasureValue), ("code", dl::advMeasureCode)], measure)}
                {column_choice(tool, words(tool, dl::advWaferValue), values, value.into(), move |column| value.set(column), false, None)}
                {move || {
                    (measure.get() == "code").then(|| {
                        text_box(
                            tool,
                            words(tool, dl::advPass),
                            pass_text,
                            move || Some(tool.t(dl::advPassHint)().to_owned()),
                            quiet,
                            marked(false, quiet),
                            None,
                        )
                    })
                }}
                {labelled_group_select(
                    tool,
                    dl::advWaferColumn,
                    move || vec![x.get(), y.get(), value.get()],
                    by_wafer,
                    10_000,
                    move || {
                        let text = if wafers.get() > MOST_WAFERS && layout.get() == "each" { dl::advTooManyWafers } else { dl::advWaferColumnHint };
                        tool.t(text)().to_owned()
                    },
                )}
                {move || {
                    (by_wafer.get() >= 0)
                        .then(|| radios(tool, "wafer-layout", dl::advLayout, &[("each", dl::advLayoutEach), ("stack", dl::advLayoutStack)], layout))
                }}
                {field_of(tool, dl::advDiameter, diameter_text, diameter, Some(dl::advDiameterHint), false)}
                {choice(
                    tool,
                    dl::advNotch,
                    || vec![
                        ("bottom", dl::advNotchBottom),
                        ("top", dl::advNotchTop),
                        ("left", dl::advNotchLeft),
                        ("right", dl::advNotchRight),
                    ],
                    notch.into(),
                    move |side| notch.set(side),
                    || None,
                )}
                {field_of(tool, dl::advExclusion, exclusion_text, exclusion, Some(dl::advExclusionHint), true)}
                {field_of(tool, dl::advRings, rings_text, rings, Some(dl::advRingsHint), true)}
                {move || {
                    (measure.get() == "value").then(|| {
                        view! {
                            {radios(
                                tool,
                                "wafer-scale",
                                dl::advColors,
                                &[("sequential", dl::advSequential), ("diverging", dl::advDiverging)],
                                scale,
                            )}
                            {move || field_of(tool, dl::advTarget, target_text, target, Some(dl::advTargetHint), scale.get() == "diverging")}
                            {check(tool, dl::advSmooth, smooth)}
                        }
                    })
                }}
            }
            .into_any()
        }),
    }
}
