//! Stat › Reliability/Survival › Test plans, Warranty analysis and Stability study (P11): a
//! demonstration, an estimation or an accelerated life test, one dialog whose fields follow the kind
//! of plan; the returns of shipped units, by batch and period or by the ages they came back between;
//! and a response against time in storage, batch by batch, with its limits. Create stability study
//! worksheet writes the rows of such a study.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value as Json, json};
use statlab_data::json::to_serde;
use statlab_data::life_plans;
use statlab_data::settings::valid;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{number, numeric_columns, words};
use super::power_dialogs::{List, field, read_list, read_one};
use super::tools::{Form, Tool, check, choice, column_choice, column_list, marked, radios, text_box};

const PLANS_ID: &str = "stat.reliability.test-plans";
const WARRANTY_ID: &str = "stat.reliability.warranty";
const STABILITY_ID: &str = "stat.reliability.stability";

type One = Memo<(Option<f64>, Option<String>)>;

fn problem_of(memo: Memo<List>) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn single(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn list(memo: Memo<List>) -> Vec<f64> {
    memo.with(|(values, _)| values.clone()).unwrap_or_default()
}

fn one(memo: One) -> Option<f64> {
    memo.with(|(value, _)| *value)
}

/// One number that may be left out: no value and no problem when the box is empty.
fn maybe_one(tool: Tool, text: RwSignal<String>, check: fn(f64) -> bool, problem: Localized) -> One {
    let read = read_one(tool, text, check, problem);
    Memo::new(move |_| if text.with(|text| text.trim().is_empty()) { (None, None) } else { read.get() })
}

fn share_ok(value: f64) -> bool {
    value > 0.0 && value < 100.0
}

fn positive(value: f64) -> bool {
    value > 0.0 && value.is_finite()
}

/// A command's settings with what this dialog does not ask for left as a recipe leaves it.
fn over_defaults(id: &str, given: Json) -> Json {
    let mut settings: serde_json::Map<String, Json> =
        life_plans::defaults(id).into_iter().map(|(key, value)| (key.to_owned(), to_serde(&value))).collect();
    if let Json::Object(given) = given {
        settings.extend(given);
    }
    Json::Object(settings)
}

/// The note above two lists of which exactly one is filled in.
fn either(tool: Tool, words: Localized, first: Memo<List>, second: Memo<List>) -> impl IntoView {
    move || {
        let given = [first, second].iter().filter(|list| list.with(|(values, _)| values.is_some())).count();
        view! {
            <p class=if given == 1 { "tool__preview" } else { "tool__preview tool__preview--error" } role="status">
                {tool.t(words)}
            </p>
        }
    }
}

/// A distribution of lives.
fn families() -> Vec<(&'static str, Localized)> {
    vec![
        ("weibull", dl::rpWeibull),
        ("exponential", dl::rpExponential),
        ("lognormal", dl::rpLognormal),
        ("loglogistic", dl::rpLoglogistic),
        ("normal", dl::rpNormal),
        ("logistic", dl::rpLogistic),
        ("smallest-extreme", dl::rpSmallest),
        ("largest-extreme", dl::rpLargest),
    ]
}

pub(crate) fn test_plans(tool: Tool) -> Form {
    let plan = tool.start("plan", "demonstration");
    let family = tool.start("family", "weibull");
    let time_ok = move |value: f64| value.is_finite() && (value > 0.0 || !life_plans::is_log(family.get()));
    // One time, checked against the family.
    let time = move |text: RwSignal<String>| -> One {
        Memo::new(move |_| {
            text.with(|text| {
                let lang = tool.lang.get();
                match number(tool, statlab_data::js::trim(text)) {
                    Some(value) if time_ok(value) => (Some(value), None),
                    Some(_) => (None, Some(dl::rpTimeInvalid.get(lang).to_owned())),
                    None => (None, Some(dl::capNumberInvalid.get(lang).to_owned())),
                }
            })
        })
    };
    let shape_text = tool.start("shape", String::new());
    let shape = read_one(tool, shape_text, positive, dl::basicPositiveInvalid);
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, |value| (50.0..=99.99).contains(&value), dl::rpLevelInvalid);
    let sizes_text = tool.start("sizes", String::new());
    let sizes = read_list(tool, sizes_text, |value| value.fract() == 0.0 && (1.0..=1e9).contains(&value), dl::pwSizeInvalid1);

    // Demonstration.
    let goal = tool.start("goal", "reliability");
    let at_text = tool.start("at", "95".to_owned());
    let at = read_one(tool, at_text, share_ok, dl::rpPercentInvalid);
    let value_text = tool.start("value", String::new());
    let value = time(value_text);
    let failures_text = tool.start("failures", "0".to_owned());
    let failures = read_list(tool, failures_text, |value| value.fract() == 0.0 && (0.0..=1000.0).contains(&value), dl::rpFailuresInvalid);
    let times_text = tool.start("times", String::new());
    let times = read_list(tool, times_text, time_ok, dl::rpTimeInvalid);

    // Estimation and accelerated.
    let target = tool.start("target", "percentile");
    let target_text = tool.start("targetAt", String::new());
    let target_percent = read_one(tool, target_text, share_ok, dl::rpPercentInvalid);
    let target_time = time(target_text);
    let target_at: One = Memo::new(move |_| if target.get() == "percentile" { target_percent.get() } else { target_time.get() });
    let planning = tool.start("planning", "parameters");
    let line = tool.start_from("points", |saved| super::remember::either(super::remember::given(saved, "slope"), "slope", "points"));
    let scale_text = tool.start("scale", String::new());
    let scale = time(scale_text);
    let known = tool.start("known", false);
    let point = |k: usize| {
        let percent = tool.start(format!("points.{k}.percent"), String::new());
        let at = tool.start(format!("points.{k}.time"), String::new());
        let stress = tool.start(format!("points.{k}.stress"), String::new());
        let read = (
            read_one(tool, percent, share_ok, dl::rpPercentInvalid),
            time(at),
            read_one(tool, stress, f64::is_finite, dl::capNumberInvalid),
        );
        ((percent, at, stress), read)
    };
    let ((percent1, time1, stress1), read1) = point(0);
    let ((percent2, time2, stress2), read2) = point(1);
    let censor = tool.start("censor", "none");
    let stops_text = tool.start("stops", String::new());
    let stops = read_list(
        tool,
        stops_text,
        move |value| if censor.get() == "percent" { share_ok(value) } else { time_ok(value) },
        dl::rpTimeInvalid,
    );
    let precisions_text = tool.start("precisions", String::new());
    let precisions = read_list(tool, precisions_text, positive, dl::rpPrecisionInvalid);
    let bound = tool.start("bound", "lower");
    let sides = tool.start("sides", "two");

    // Accelerated.
    let relation = tool.start("relation", "arrhenius");
    let design_text = tool.start("design", String::new());
    let design = read_one(tool, design_text, f64::is_finite, dl::capNumberInvalid);
    let stresses_text = tool.start("stresses", String::new());
    let stresses_read = read_list(tool, stresses_text, f64::is_finite, dl::capNumberInvalid);
    let stresses: Memo<List> = Memo::new(move |_| {
        let (values, problem) = stresses_read.get();
        let wrong = values.as_ref().is_some_and(|values| {
            let distinct = values.iter().enumerate().all(|(i, v)| !values[..i].contains(v));
            let side = design.with(|(design, _)| design.is_none_or(|d| values.iter().all(|v| *v > d) || values.iter().all(|v| *v < d)));
            !(2..=10).contains(&values.len()) || !distinct || !side
        });
        if wrong { (None, Some(dl::rpStressesInvalid.get(tool.lang.get()).to_owned())) } else { (values, problem) }
    });
    let slope_text = tool.start("slope", String::new());
    let slope = read_one(tool, slope_text, f64::is_finite, dl::capNumberInvalid);
    let allocation = tool.start("allocation", "optimal");
    let weights_text = tool.start("weights", String::new());
    let weights = read_list(tool, weights_text, |value| value >= 0.0 && value.is_finite(), dl::rpWeightsInvalid);

    // The settings as they stand, with what the kind of plan does not use as a recipe leaves it.
    let settings = Signal::derive(move || {
        let shaped = family.get() != "exponential";
        let kind = plan.get();
        let mut out = json!({ "plan": kind, "family": family.get(), "level": one(level), "sizes": list(sizes) });
        let mut set = |key: &str, value: Json| out[key] = value;
        if kind == "demonstration" {
            set("shape", json!(one(shape).filter(|_| shaped)));
            set("goal", json!(goal.get()));
            set("value", json!(one(value)));
            set("at", json!(one(at).filter(|_| matches!(goal.get(), "reliability" | "percentile"))));
            set("failures", json!(list(failures)));
            set("times", json!(list(times)));
            return over_defaults(PLANS_ID, out);
        }
        let accelerated = kind == "accelerated";
        let two = if accelerated { line.get() == "points" } else { planning.get() == "percentiles" };
        let point = |(percent, time, stress): (One, One, One)| json!({ "percent": one(percent), "time": one(time), "stress": one(stress).filter(|_| accelerated) });
        let points = if !accelerated && planning.get() == "parameters" {
            vec![]
        } else if two {
            vec![point(read1), point(read2)]
        } else {
            vec![point(read1)]
        };
        set("goal", json!("reliability"));
        set("shape", json!(one(shape).filter(|_| shaped && (accelerated || !two))));
        set("target", json!(target.get()));
        set("targetAt", json!(one(target_at)));
        set("points", json!(points));
        set("censor", json!(censor.get()));
        set("stops", json!(if censor.get() == "none" { vec![] } else { list(stops) }));
        set("precisions", json!(list(precisions)));
        set("bound", json!(bound.get()));
        set("sides", json!(sides.get()));
        if accelerated {
            set("relation", json!(relation.get()));
            set("design", json!(one(design)));
            set("stresses", json!(list(stresses)));
            set("slope", json!(one(slope).filter(|_| !two)));
            set("allocation", json!(allocation.get()));
            set("weights", json!(if allocation.get() == "given" { list(weights) } else { vec![] }));
        } else {
            set("planning", json!(planning.get()));
            set("scale", json!(one(scale).filter(|_| planning.get() == "parameters")));
            set("known", json!(known.get() && shaped));
        }
        over_defaults(PLANS_ID, out)
    });
    let can_submit = Signal::derive(move || {
        let settings = settings.get();
        let lists = match plan.get() {
            "demonstration" => vec![sizes, failures, times],
            _ => vec![sizes, precisions],
        };
        settings["level"].is_number()
            && lists.iter().all(|list| list.with(|(_, problem)| problem.is_none()))
            && valid(PLANS_ID, &statlab_data::json::from_serde(&settings))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || tool.run(settings.get_untracked())),
        submit_label: None,
        body: Box::new(move || {
            let kinds =
                || vec![("demonstration", dl::rpDemonstration), ("estimation", dl::rpEstimation), ("accelerated", dl::rpAccelerated)];
            let shape_field = move || {
                let (label, hint) = if family.get() == "weibull" { (dl::rpShape, dl::rpShapeHint) } else { (dl::rpSigma, dl::rpSigmaHint) };
                let needed = family.get() != "exponential" && (plan.get() != "estimation" || planning.get() != "percentiles");
                needed.then(|| field(tool, label, shape_text, single(shape), Some(hint)))
            };
            let demonstration = move || {
                let goals = || {
                    vec![
                        ("reliability", dl::rpGoalReliability),
                        ("percentile", dl::rpGoalPercentile),
                        ("mean", dl::rpGoalMean),
                        ("scale", dl::rpGoalScale),
                    ]
                };
                let share = move || match goal.get() {
                    "reliability" => Some(field(tool, dl::rpReliability, at_text, single(at), None)),
                    "percentile" => Some(field(tool, dl::rpPercent, at_text, single(at), None)),
                    _ => None,
                };
                let lasts = move || {
                    let label = if goal.get() == "reliability" { dl::rpValueTime } else { dl::rpValueLife };
                    field(tool, label, value_text, single(value), None)
                };
                view! {
                    {choice(tool, dl::rpGoal, goals, goal.into(), move |chosen| goal.set(chosen), || None)}
                    {share}
                    {lasts}
                    {field(tool, dl::rpFailures, failures_text, problem_of(failures), Some(dl::rpFailuresHint))}
                    {either(tool, dl::rpEither, sizes, times)}
                    {field(tool, dl::pwSizes, sizes_text, problem_of(sizes), None)}
                    {field(tool, dl::rpTimes, times_text, problem_of(times), None)}
                }
                .into_any()
            };
            let point_fields = move |title: Localized,
                                     texts: (RwSignal<String>, RwSignal<String>, RwSignal<String>),
                                     read: (One, One, One),
                                     stress: bool| {
                view! {
                    <fieldset class="field">
                        <legend class="field__label">{tool.t(title)}</legend>
                        {field(tool, dl::rpPointPercent, texts.0, single(read.0), None)}
                        {field(tool, dl::rpPointTime, texts.1, single(read.1), None)}
                        {stress.then(|| field(tool, dl::rpPointStress, texts.2, single(read.2), None))}
                    </fieldset>
                }
                .into_any()
            };
            let life = move || {
                if plan.get() == "accelerated" {
                    let two = line.get() == "points";
                    let slope_field = move || {
                        let energy = relation.get() == "arrhenius";
                        field(
                            tool,
                            if energy { dl::rpEnergy } else { dl::rpSlope },
                            slope_text,
                            single(slope),
                            energy.then_some(dl::rpEnergyHint),
                        )
                    };
                    return view! {
                        {radios(tool, "rp-line", dl::rpPlanning, &[("points", dl::rpByTwo), ("slope", dl::rpByEnergy)], line)}
                        {point_fields(if two { dl::rpPoint1 } else { dl::rpPoint }, (percent1, time1, stress1), read1, true)}
                        {two.then(|| point_fields(dl::rpPoint2, (percent2, time2, stress2), read2, true))}
                        {(!two).then(|| view! { {slope_field} })}
                    }
                    .into_any();
                }
                let ways = move || {
                    let mut ways = vec![("parameters", dl::rpByParameters)];
                    if family.get() != "exponential" {
                        ways.push(("percentiles", dl::rpByPercentiles));
                    }
                    ways.push(("percentile", dl::rpByPercentile));
                    ways
                };
                let by = planning.get();
                view! {
                    {choice(tool, dl::rpPlanning, ways, planning.into(), move |chosen| planning.set(chosen), move || Some(tool.t(dl::rpPlanningHint)().to_owned()))}
                    {(by == "parameters").then(|| field(tool, dl::rpScale, scale_text, single(scale), None))}
                    {(by != "parameters").then(|| point_fields(if by == "percentiles" { dl::rpPoint1 } else { dl::rpPoint }, (percent1, time1, stress1), read1, false))}
                    {(by == "percentiles").then(|| point_fields(dl::rpPoint2, (percent2, time2, stress2), read2, false))}
                }
                .into_any()
            };
            let estimation = move || {
                let accelerated = plan.get() == "accelerated";
                let targets = || vec![("percentile", dl::rpGoalPercentile), ("reliability", dl::rpTargetReliability)];
                let where_at = move || {
                    let label = if target.get() == "percentile" { dl::rpPercent } else { dl::rpAtTime };
                    field(tool, label, target_text, single(target_at), None)
                };
                let relations =
                    || vec![("arrhenius", dl::rpArrhenius), ("inverse", dl::rpInverse), ("log", dl::rpLog), ("linear", dl::rpLinear)];
                let ends = move || {
                    let mut ends = vec![("none", dl::rpEndNone), ("time", dl::rpEndTime)];
                    if plan.get() != "accelerated" {
                        ends.push(("percent", dl::rpEndPercent));
                    }
                    ends.push(("inspections", dl::rpEndInspections));
                    ends
                };
                let stop = move || {
                    let (label, hint) = match censor.get() {
                        "none" => return None,
                        "percent" => (dl::rpStopPercent, None),
                        "inspections" => (dl::rpStopInspections, None),
                        _ => (dl::rpStopTime, (plan.get() == "accelerated").then_some(dl::rpStopTimesHint)),
                    };
                    Some(field(tool, label, stops_text, problem_of(stops), hint))
                };
                let shares = || vec![("optimal", dl::rpOptimal), ("equal", dl::rpEqual), ("given", dl::rpGiven)];
                let weights_field = move || {
                    (allocation.get() == "given")
                        .then(|| field(tool, dl::rpWeights, weights_text, problem_of(weights), Some(dl::rpWeightsHint)))
                };
                let can_know =
                    move || (plan.get() == "estimation" && family.get() != "exponential").then(|| check(tool, dl::rpKnown, known));
                view! {
                    {choice(tool, dl::rpTarget, targets, target.into(), move |chosen| target.set(chosen), || None)}
                    {where_at}
                    {accelerated.then(|| view! {
                        {choice(tool, dl::rpRelation, relations, relation.into(), move |chosen| relation.set(chosen), || None)}
                        {field(tool, dl::rpDesign, design_text, single(design), None)}
                        {field(tool, dl::rpStresses, stresses_text, problem_of(stresses), Some(dl::rpStressesHint))}
                    })}
                    {life}
                    {can_know}
                    {choice(tool, dl::rpEnd, ends, censor.into(), move |chosen| censor.set(chosen), || None)}
                    {stop}
                    {accelerated.then(|| view! {
                        {choice(tool, dl::rpAllocation, shares, allocation.into(), move |chosen| allocation.set(chosen), || None)}
                        {weights_field}
                    })}
                    {either(tool, dl::rpEitherPrecision, precisions, sizes)}
                    {field(tool, dl::rpPrecisions, precisions_text, problem_of(precisions), Some(dl::rpPrecisionsHint))}
                    {field(tool, dl::pwSizes, sizes_text, problem_of(sizes), None)}
                    {radios(tool, "rp-bound", dl::rpBound, &[("lower", dl::rpBoundLower), ("upper", dl::rpBoundUpper)], bound)}
                    {radios(tool, "rp-sides", dl::rpSides, &[("two", dl::rpTwoSided), ("one", dl::rpOneSided)], sides)}
                }
                .into_any()
            };
            view! {
                {choice(tool, dl::rpKind, kinds, plan.into(), move |chosen| plan.set(chosen), || None)}
                {choice(tool, dl::rpFamily, families, family.into(), move |chosen| family.set(chosen), || None)}
                {shape_field}
                {move || if plan.get() == "demonstration" { demonstration() } else { estimation() }}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
            }
            .into_any()
        }),
    }
}

/// What a period is.
fn units() -> Vec<(&'static str, Localized)> {
    vec![
        ("period", dl::rwPeriod),
        ("day", dl::rwDay),
        ("week", dl::rwWeek),
        ("month", dl::rwMonth),
        ("quarter", dl::rwQuarter),
        ("year", dl::rwYear),
    ]
}

pub(crate) fn warranty(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let layout = tool.start("layout", "triangle");
    let cells = tool.start("cells", "age");
    let col = |path: &str| tool.start(path, -1_i64);
    let (shipments, start, end, frequency) = (col("shipments"), col("start"), col("end"), col("frequency"));
    let returns = tool.start("returns", Vec::<usize>::new());
    let family = tool.start("family", "weibull");
    let given = tool.start("given", false);
    let shape_text = tool.start("shape", String::new());
    let shape = read_one(tool, shape_text, positive, dl::basicPositiveInvalid);
    let scale_text = tool.start("scale", String::new());
    let scale = read_one(tool, scale_text, positive, dl::basicPositiveInvalid);
    let unit = tool.start("unit", "month");
    let warranty_text = tool.start("warranty", String::new());
    let warranty = maybe_one(tool, warranty_text, positive, dl::basicPositiveInvalid);
    let ages_text = tool.start("ages", String::new());
    let ages = read_list(tool, ages_text, positive, dl::basicPositiveInvalid);
    let periods_text = tool.start("periods", "5".to_owned());
    let periods = read_one(tool, periods_text, |value| value.fract() == 0.0 && (0.0..=240.0).contains(&value), dl::rwPeriodsInvalid);
    let production_text = tool.start("production", String::new());
    let production = read_list(tool, production_text, |value| (0.0..=1e12).contains(&value), dl::rwProductionInvalid);
    let cost_text = tool.start("cost", String::new());
    let cost = maybe_one(tool, cost_text, positive, dl::basicPositiveInvalid);
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, |value| (50.0..=99.99).contains(&value), dl::rpLevelInvalid);

    let settings = Signal::derive(move || {
        let triangle = layout.get() == "triangle";
        let pick = |column: RwSignal<i64>, show: bool| if show { column.get() } else { -1 };
        let shaped = given.get() && family.get() != "exponential";
        // The list gives them in worksheet order; a recipe's own order stays until they are chosen again.
        let chosen = returns.get();
        over_defaults(
            WARRANTY_ID,
            json!({
                "layout": layout.get(), "cells": cells.get(), "shipments": pick(shipments, triangle),
                "returns": if triangle { chosen } else { vec![] }, "start": pick(start, !triangle), "end": pick(end, !triangle),
                "frequency": pick(frequency, !triangle), "family": family.get(), "given": given.get(),
                "shape": one(shape).filter(|_| shaped), "scale": one(scale).filter(|_| given.get()), "warranty": one(warranty),
                "ages": list(ages), "periods": one(periods), "production": list(production), "cost": one(cost),
                "level": one(level), "unit": unit.get(),
            }),
        )
    });
    let can_submit = Signal::derive(move || {
        let settings = settings.get();
        settings["level"].is_number()
            && settings["periods"].is_number()
            && [warranty, cost].iter().all(|memo| memo.with(|(_, problem)| problem.is_none()))
            && [ages, production].iter().all(|list| list.with(|(_, problem)| problem.is_none()))
            && valid(WARRANTY_ID, &statlab_data::json::from_serde(&settings))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || tool.run(settings.get_untracked())),
        submit_label: None,
        body: Box::new(move || {
            let columns = Signal::stored(numeric.clone());
            let pick = move |label: Localized, value: RwSignal<i64>, optional: bool, note: Option<Localized>| {
                let note = note.map(|note| -> Box<dyn Fn() -> String + Send + Sync> { Box::new(move || tool.t(note)().to_owned()) });
                column_choice(tool, words(tool, label), columns, value.into(), move |chosen| value.set(chosen), optional, note)
            };
            let data = move || {
                if layout.get() == "triangle" {
                    view! {
                        {pick(dl::rwShipments, shipments, false, None)}
                        {column_list(tool, words(tool, dl::rwReturns), columns.get_untracked(), returns, Some(Box::new(move || tool.t(dl::rwReturnsHint)().to_owned())), Signal::stored(false))}
                        {radios(tool, "rw-cells", dl::rwCells, &[("age", dl::rwByAge), ("calendar", dl::rwByCalendar)], cells)}
                    }
                    .into_any()
                } else {
                    view! {
                        {pick(dl::rwStart, start, false, Some(dl::rwStartHint))}
                        {pick(dl::rwEnd, end, false, Some(dl::rwEndHint))}
                        {pick(dl::rwFrequency, frequency, true, None)}
                    }
                    .into_any()
                }
            };
            let life = || {
                vec![
                    ("weibull", dl::rpWeibull),
                    ("exponential", dl::rpExponential),
                    ("lognormal", dl::rpLognormal),
                    ("loglogistic", dl::rpLoglogistic),
                ]
            };
            let known = move || {
                given.get().then(|| {
                    let (shaped, middle) = match family.get() {
                        "weibull" => (Some(dl::rwShapeGiven), dl::rwScaleWeibull),
                        "exponential" => (None, dl::rwScaleMean),
                        _ => (Some(dl::rwSigmaGiven), dl::rwScaleMedian),
                    };
                    view! {
                        {shaped.map(|label| field(tool, label, shape_text, single(shape), None))}
                        {field(tool, middle, scale_text, single(scale), None)}
                    }
                })
            };
            view! {
                {radios(tool, "rw-layout", dl::rwLayout, &[("triangle", dl::rwTriangle), ("intervals", dl::rwIntervals)], layout)}
                {data}
                {choice(tool, dl::rwUnit, units, unit.into(), move |chosen| unit.set(chosen), || None)}
                {choice(tool, dl::rwFamily, life, family.into(), move |chosen| family.set(chosen), || None)}
                {check(tool, dl::rwGiven, given)}
                {known}
                {field(tool, dl::rwWarranty, warranty_text, single(warranty), Some(dl::rwWarrantyHint))}
                {field(tool, dl::rwAges, ages_text, problem_of(ages), Some(dl::rwAgesHint))}
                {field(tool, dl::rwPeriods, periods_text, single(periods), None)}
                {field(tool, dl::rwProduction, production_text, problem_of(production), Some(dl::rwProductionHint))}
                {field(tool, dl::rwCost, cost_text, single(cost), None)}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn stability(tool: Tool) -> Form {
    let sheet = tool.worksheet();
    let worksheet = &sheet.worksheet;
    let numeric = numeric_columns(worksheet);
    // Any column that holds data may name the batches.
    let every: Vec<usize> = (0..worksheet.columns.len()).filter(|&index| !worksheet.columns[index].values.is_empty()).collect();
    let col = |path: &str| tool.start(path, -1_i64);
    let (response, time, batch) = (col("response"), col("time"), col("batch"));
    let batches = tool.start("batches", "fixed");
    let change = tool.start("change", "either");
    let unit = tool.start("unit", "month");
    let residuals = tool.start("residuals", false);
    let lower_text = tool.start("lower", String::new());
    let lower = maybe_one(tool, lower_text, f64::is_finite, dl::rsLimitInvalid);
    let upper_text = tool.start("upper", String::new());
    let upper = maybe_one(tool, upper_text, f64::is_finite, dl::rsLimitInvalid);
    let percent_text = tool.start("percent", String::new());
    let percent = maybe_one(tool, percent_text, |value| value > 50.0 && value <= 99.9999, dl::rsPercentInvalid);
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, |value| (50.0..=99.99).contains(&value), dl::rpLevelInvalid);
    let alpha_text = tool.start("alpha", "0.25".to_owned());
    let alpha = read_one(tool, alpha_text, |value| (0.0..=1.0).contains(&value), dl::rsAlphaInvalid);

    let settings = Signal::derive(move || {
        over_defaults(
            STABILITY_ID,
            json!({
                "response": response.get(), "time": time.get(), "batch": batch.get(), "batches": batches.get(), "lower": one(lower),
                "upper": one(upper), "change": change.get(), "percent": one(percent), "level": one(level), "alpha": one(alpha),
                "unit": unit.get(), "residuals": residuals.get(),
            }),
        )
    });
    let can_submit = Signal::derive(move || {
        let settings = settings.get();
        settings["level"].is_number()
            && settings["alpha"].is_number()
            && [lower, upper, percent].iter().all(|memo| memo.with(|(_, problem)| problem.is_none()))
            && valid(STABILITY_ID, &statlab_data::json::from_serde(&settings))
    });

    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || tool.run(settings.get_untracked())),
        submit_label: None,
        body: Box::new(move || {
            let (numbers, all) = (Signal::stored(numeric.clone()), Signal::stored(every.clone()));
            let pick = move |label: Localized, columns: Signal<Vec<usize>>, value: RwSignal<i64>, optional: bool| {
                column_choice(tool, words(tool, label), columns, value.into(), move |chosen| value.set(chosen), optional, None)
            };
            let limits = move || {
                let (low, high) = (one(lower), one(upper));
                let ordered = (low.is_some() || high.is_some()) && !matches!((low, high), (Some(low), Some(high)) if low >= high);
                view! {
                    <p class=if ordered { "tool__preview" } else { "tool__preview tool__preview--error" } role="status">
                        {tool.t(dl::rsLimitsNeeded)}
                    </p>
                }
            };
            let sampled = move || {
                (batches.get() == "random" && (batch.get() < 0 || one(percent).is_none())).then(|| {
                    view! { <p class="tool__preview tool__preview--error" role="status">{tool.t(dl::rsRandomNeeds)}</p> }
                })
            };
            let ways = move || {
                (one(lower).is_some() && one(upper).is_some()).then(|| {
                    radios(
                        tool,
                        "rs-change",
                        dl::rsChange,
                        &[("either", dl::rsEither), ("falls", dl::rsFalls), ("rises", dl::rsRises)],
                        change,
                    )
                })
            };
            view! {
                {pick(dl::rsResponse, numbers, response, false)}
                {pick(dl::rsTime, numbers, time, false)}
                {choice(tool, dl::rsUnit, units, unit.into(), move |chosen| unit.set(chosen), || None)}
                {pick(dl::rsBatch, all, batch, true)}
                {radios(tool, "rs-batches", dl::rsBatches, &[("fixed", dl::rsFixed), ("random", dl::rsRandom)], batches)}
                {sampled}
                {field(tool, dl::rsLower, lower_text, single(lower), None)}
                {field(tool, dl::rsUpper, upper_text, single(upper), None)}
                {limits}
                {ways}
                {field(tool, dl::rsPercent, percent_text, single(percent), Some(dl::rsPercentHint))}
                {field(tool, dl::meansLevelField, level_text, single(level), None)}
                {field(tool, dl::rsAlpha, alpha_text, single(alpha), None)}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

pub(crate) fn stability_worksheet(tool: Tool) -> Form {
    use statlab_core::random::{MAX_SEED, is_seed};
    use statlab_data::format::column_label;
    use statlab_data::gage_worksheet::operator_letters;
    use statlab_data::js::trim;
    use statlab_data::stability_worksheet::{
        MOST_BATCHES, MOST_TESTS, MOST_TIMES, StabilityNames, add_stability_worksheet, stability_rows, study_ok,
    };
    use statlab_data::worksheet::used_column_count;
    use statlab_report::i18n::strings as ui;

    use super::calc_tools::{count_all, fill_all, new_seed, same};

    let batches_text = tool.start("batches", "3".to_owned());
    let names_text = tool.start("names", String::new());
    let times_text = tool.start("times", "0 3 6 9 12 18 24".to_owned());
    let tests_text = tool.start("tests", "1".to_owned());
    let response = tool.start("response", dl::ssResponseDefault.get(tool.lang.get_untracked()).to_owned());
    let shuffle = tool.start("shuffle", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let whole = move |text: RwSignal<String>| {
        Memo::new(move |_| text.with(|text| number(tool, trim(text))).filter(|value| value.fract() == 0.0 && (1.0..=1e6).contains(value)))
    };
    let (batches, tests) = (whole(batches_text), whole(tests_text));
    let times = read_list(tool, times_text, |value| value >= 0.0 && value.is_finite(), dl::rpTimeInvalid);
    let size = Memo::new(move |_| {
        let (batches, tests) = (batches.get()? as usize, tests.get()? as usize);
        let times = times.with(|(values, _)| values.clone())?;
        study_ok(batches, &times, tests).then_some((batches, times, tests))
    });
    // As many names as batches, or A, B, C and on when none are given.
    let names = Memo::new(move |_| -> Option<Vec<String>> {
        let batches = batches.get()? as usize;
        let given: Vec<String> =
            names_text.with(|text| text.split(',').map(|name| trim(name).to_owned()).filter(|name| !name.is_empty()).collect());
        if given.is_empty() { Some(operator_letters(batches.min(MOST_BATCHES))) } else { (given.len() == batches).then_some(given) }
    });
    let seed = Memo::new(move |_| seed_text.with(|text| number(tool, trim(text))).filter(|seed| is_seed(*seed)));
    let ready = Memo::new(move |_| Some((size.get()?, names.get()?, seed.get()? as u32)));
    let problem = Memo::new(move |_| {
        if size.with(Option::is_none) {
            let (batches, times, tests) = (MOST_BATCHES.to_string(), MOST_TIMES.to_string(), MOST_TESTS.to_string());
            Some(tool.say(dl::ssInvalid, &[("batches", &batches), ("times", &times), ("tests", &tests)]))
        } else if names.with(Option::is_none) {
            let count = batches.get().unwrap_or_default().to_string();
            Some(tool.say(dl::ssNamesCount, &[("count", &count)]))
        } else if seed.with(Option::is_none) {
            Some(tool.say(ui::randomSeedInvalid, &[("max", &(MAX_SEED as u64).to_string())]))
        } else {
            None
        }
    });

    Form {
        wide: false,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some(((batches, times, tests), names, seed)) = ready.get_untracked() else { return };
            let rows = stability_rows(batches, times.len(), tests, shuffle.get_untracked().then_some(seed));
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let response = trim(&response.get_untracked()).to_owned();
            let response = if response.is_empty() { dl::ssResponseDefault.get(lang).to_owned() } else { response };
            let log = fill_all(
                dl::ssLog,
                &[
                    ("batches", count_all(batches as f64)),
                    ("times", count_all(times.len() as f64)),
                    ("tests", count_all(tests as f64)),
                    ("rows", count_all(rows.len() as f64)),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 3, None))),
                    ("seed", same(seed.to_string())),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let columns = StabilityNames {
                        run: dl::ssColumnRun.get(lang),
                        batch: dl::ssColumnBatch.get(lang),
                        time: dl::ssColumnTime.get(lang),
                        response: &response,
                    };
                    add_stability_worksheet(worksheet, &rows, &names, &times, &columns)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let bad = |wrong: Signal<bool>| (wrong, marked(false, wrong));
            let batches_bad = Signal::derive(move || batches.with(Option::is_none));
            let tests_bad = Signal::derive(move || tests.with(Option::is_none));
            let names_bad = Signal::derive(move || names.with(Option::is_none));
            let seed_bad = Signal::derive(move || seed.with(Option::is_none));
            let whole_box = move |label: Localized, text: RwSignal<String>, wrong: Signal<bool>, hint: Option<Localized>| {
                let (invalid, class) = bad(wrong);
                text_box(
                    tool,
                    words(tool, label),
                    text,
                    move || hint.map(|hint| tool.t(hint)().to_owned()),
                    invalid,
                    class,
                    Some("numeric"),
                )
            };
            let name_box = move |label: Localized, text: RwSignal<String>, wrong: Signal<bool>, hint: Option<Localized>| {
                let (invalid, class) = bad(wrong);
                text_box(tool, words(tool, label), text, move || hint.map(|hint| tool.t(hint)().to_owned()), invalid, class, None)
            };
            let preview = move || {
                problem.get().unwrap_or_else(|| {
                    let Some(((batches, times, tests), names, seed)) = ready.get() else { return String::new() };
                    let rows = stability_rows(batches, times.len(), tests, shuffle.get().then_some(seed));
                    let first: Vec<String> = rows
                        .iter()
                        .take(3)
                        .map(|(batch, time)| {
                            tool.say(
                                dl::ssPreviewRow,
                                &[("batch", &names[*batch]), ("time", &super::doe_dialogs::short(times[*time], tool.regional))],
                            )
                        })
                        .collect();
                    let first = first.join("; ") + if rows.len() > 3 { "; …" } else { "" };
                    tool.say(dl::ssPreview, &[("rows", &tool.count(rows.len() as f64)), ("first", &first)])
                })
            };
            view! {
                {whole_box(dl::ssBatches, batches_text, batches_bad, Some(dl::ssBatchesHint))}
                {name_box(dl::ssNames, names_text, names_bad, Some(dl::ssNamesHint))}
                {field(tool, dl::ssTimes, times_text, problem_of(times), Some(dl::ssTimesHint))}
                {whole_box(dl::ssTests, tests_text, tests_bad, None)}
                {name_box(dl::ssResponse, response, Signal::stored(false), None)}
                {check(tool, dl::ssShuffle, shuffle)}
                {whole_box(ui::randomSeed, seed_text, seed_bad, Some(ui::randomSeedHint))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}
