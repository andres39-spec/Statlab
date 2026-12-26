//! Data › Plant-floor data entry's setup (P10): what an engineer fills in once for a station, read
//! by statlab-report's `plant_floor::setup`. It makes the station's columns, takes limits from
//! readings already in the worksheet if asked to (worked out by the engine), and opens the entry
//! screen (`plant_floor.rs`).

use std::rc::Rc;

use leptos::prelude::*;
use statlab_data::plant_floor::{
    Limits, LimitsFrom, Names, Station, column_readings, find_columns, go_on, make_columns, read_station, readings, write_station,
};
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Localized, plant_floor as pf, translate};
use statlab_report::plant_floor::live::{new_limits, points, question};
use statlab_report::plant_floor::setup::{Draft, Field, of, same_judgment, station, tests_of, usual};

use super::analyses::numeric_columns;
use super::app::App;
use super::control_dialogs::test_boxes;
use super::tools::{Form, Tool, choice, column_select, field, marked, open_form, radio, shows, text_box};

pub(crate) const ID: &str = "data.plant-floor";

const CHARTS: [(&str, Localized); 8] = [
    ("i-mr", pf::chartIMR),
    ("xbar-r", pf::chartXbarR),
    ("xbar-s", pf::chartXbarS),
    ("p", pf::chartP),
    ("np", pf::chartNP),
    ("c", pf::chartC),
    ("u", pf::chartU),
    ("pre-control", pf::chartPC),
];

/// The setup, filled in with the station the project has, if any.
pub(crate) fn set_up(app: App) {
    open_form(app, ID, Box::new(form));
}

/// Where the limits come from, as the radio buttons give it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lines {
    /// Those of the station there already.
    Keep,
    Estimate,
    Baseline,
    Known,
}

/// Where the readings go.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    New,
    /// The columns of the station there already.
    Station,
    /// Another column of readings, gone on with.
    Column,
}

/// The dialog's fields.
#[derive(Clone, Copy)]
struct Fields {
    measure: RwSignal<String>,
    unit: RwSignal<String>,
    chart: RwSignal<&'static str>,
    size: RwSignal<String>,
    lsl: RwSignal<String>,
    usl: RwSignal<String>,
    target: RwSignal<String>,
    decimals: RwSignal<Option<usize>>,
    lines: RwSignal<Lines>,
    mean: RwSignal<String>,
    sigma: RwSignal<String>,
    points: RwSignal<String>,
    tests: RwSignal<Vec<u8>>,
    extra: RwSignal<String>,
    causes: RwSignal<String>,
    actions: RwSignal<String>,
    into: RwSignal<Place>,
    onto: RwSignal<i64>,
    onto_sizes: RwSignal<i64>,
    baseline: RwSignal<i64>,
    baseline_sizes: RwSignal<i64>,
    /// Whether the user has tried to open the station: problems show from then on.
    tried: RwSignal<bool>,
}

impl Fields {
    fn draft(self) -> Draft {
        Draft {
            measure: self.measure.get(),
            unit: self.unit.get(),
            chart: self.chart.get().to_owned(),
            size: self.size.get(),
            lsl: self.lsl.get(),
            usl: self.usl.get(),
            target: self.target.get(),
            decimals: self.decimals.get(),
            from: match self.lines.get() {
                Lines::Keep | Lines::Baseline => LimitsFrom::Baseline,
                Lines::Estimate => LimitsFrom::Estimate,
                Lines::Known => LimitsFrom::Known,
            },
            mean: self.mean.get(),
            sigma: self.sigma.get(),
            points: self.points.get(),
            tests: self.tests.get(),
            fields: self.extra.get(),
            causes: self.causes.get(),
            actions: self.actions.get(),
        }
    }
}

fn is_counts(chart: &str) -> bool {
    matches!(chart, "p" | "np" | "c" | "u")
}

fn is_sized(chart: &str) -> bool {
    matches!(chart, "p" | "np" | "u")
}

fn is_grouped(chart: &str) -> bool {
    matches!(chart, "xbar-r" | "xbar-s")
}

/// The chosen column, if one is.
fn chosen(column: i64) -> Option<usize> {
    usize::try_from(column).ok()
}

fn form(tool: Tool) -> Form {
    let app = tool.app;
    let regional = tool.regional;
    let sheet = tool.worksheet();
    let before = read_station(&app.plant_floor());
    // The station's own columns, if they are all still there.
    let placed = before.as_ref().map(|station| find_columns(&sheet.worksheet, station));
    let count = match (&before, &placed) {
        (Some(_), Some(Ok(found))) => Some(readings(&sheet.worksheet, found).rows()),
        _ => None,
    };
    let lost = match placed {
        Some(Err(names)) => Some(names.join(", ")),
        _ => None,
    };
    let draft = before.as_ref().map_or_else(|| usual(app.lang.get_untracked()), |station| of(station, regional));
    let keeps = before.as_ref().is_some_and(|station| station.limits.is_some() && station.from != LimitsFrom::Known);
    let numeric = numeric_columns(&sheet.worksheet);
    let first = numeric.iter().copied().find(|&index| (tool.left..=tool.right).contains(&index)).or(numeric.first().copied());
    let first = first.map_or(-1, |index| index as i64);
    let fields = Fields {
        measure: RwSignal::new(draft.measure),
        unit: RwSignal::new(draft.unit),
        chart: RwSignal::new(CHARTS.iter().find(|(chart, _)| *chart == draft.chart).map_or("i-mr", |(chart, _)| chart)),
        size: RwSignal::new(draft.size),
        lsl: RwSignal::new(draft.lsl),
        usl: RwSignal::new(draft.usl),
        target: RwSignal::new(draft.target),
        decimals: RwSignal::new(draft.decimals),
        lines: RwSignal::new(match draft.from {
            _ if keeps => Lines::Keep,
            LimitsFrom::Known if draft.chart != "pre-control" => Lines::Known,
            _ => Lines::Estimate,
        }),
        mean: RwSignal::new(draft.mean),
        sigma: RwSignal::new(draft.sigma),
        points: RwSignal::new(draft.points),
        tests: RwSignal::new(draft.tests),
        extra: RwSignal::new(draft.fields),
        causes: RwSignal::new(draft.causes),
        actions: RwSignal::new(draft.actions),
        into: RwSignal::new(if count.is_some() { Place::Station } else { Place::New }),
        onto: RwSignal::new(first),
        onto_sizes: RwSignal::new(-1),
        baseline: RwSignal::new(first),
        baseline_sizes: RwSignal::new(-1),
        tried: RwSignal::new(false),
    };
    let before = StoredValue::new(before);
    // Limits kept only for the chart and the samples they were worked out for.
    let can_keep = Memo::new(move |_| {
        keeps
            && before.with_value(|before| {
                before.as_ref().is_some_and(|before| {
                    before.chart == fields.chart.get()
                        && (before.subgroup() == 1 || fields.size.with(|size| size.trim() == before.size.to_string()))
                })
            })
    });
    Effect::new(move |_| {
        if !can_keep.get() && fields.lines.get_untracked() == Lines::Keep {
            fields.lines.set(Lines::Estimate);
        }
    });
    // A size that suits the chart, until one is typed.
    Effect::new(move |old: Option<&'static str>| {
        let chart = fields.chart.get();
        let usual = |chart: &str| match chart {
            "xbar-r" => "5",
            "xbar-s" => "10",
            "p" | "np" => "100",
            "u" => "1",
            _ => "",
        };
        let size = fields.size.get_untracked();
        if size.is_empty() || old.is_some_and(|old| old != chart && size == usual(old)) {
            fields.size.set(usual(chart).to_owned());
        }
        chart
    });
    let submit = Rc::new(move || open_station(tool, fields, before));
    Form {
        wide: true,
        can_submit: Signal::stored(true),
        submit,
        submit_label: Some(pf::setupStart),
        body: Box::new(move || body(tool, fields, numeric, can_keep, count, lost)),
    }
}

/// Read the setup, take its limits, make the columns and open the entry screen; or say what to
/// correct.
fn open_station(tool: Tool, fields: Fields, before: StoredValue<Option<Station>>) {
    let refuse = move |words: Localized| tool.refuse(words.get(tool.lang.get_untracked()));
    fields.tried.set(true);
    let mut now = match untrack(|| station(&fields.draft(), tool.regional)) {
        Ok(now) => now,
        // Shown beside its field; said once more by the buttons, where the eyes are.
        Err((_, words)) => return refuse(words),
    };
    if fields.into.get_untracked() == Place::Column && chosen(fields.onto.get_untracked()).is_none() {
        return refuse(pf::badColumn);
    }
    if now.pre_control() {
        return finish(tool, fields, before, now, None);
    }
    match fields.lines.get_untracked() {
        Lines::Estimate | Lines::Known => {
            let limits = now.limits;
            finish(tool, fields, before, now, limits);
        }
        Lines::Keep => {
            let kept = before.with_value(|before| before.as_ref().map(|before| (before.from, before.points, before.limits)));
            let Some((from, points, limits)) = kept else { return };
            // Worked out from points of columns the station no longer writes, they are a baseline.
            if fields.into.get_untracked() == Place::Station {
                now.from = from;
            }
            now.points = points;
            finish(tool, fields, before, now, limits);
        }
        Lines::Baseline => {
            let Some(column) = chosen(fields.baseline.get_untracked()) else { return refuse(pf::badColumn) };
            let sizes = chosen(fields.baseline_sizes.get_untracked()).filter(|_| now.sized());
            let given = column_readings(&tool.worksheet().worksheet, column, sizes, now.size);
            let count = points(&now, &given);
            // As a station that waited for exactly these points.
            let asking = Station { from: LimitsFrom::Estimate, points: count, limits: None, ..now.clone() };
            let Some(asked) = question(&asking, &given).filter(|_| count >= 2) else { return refuse(pf::badBaseline) };
            let engine = tool.app.env.with_value(|env| env.engine.clone());
            engine.run_rust(&asked.command, &asked.input, move |answer| {
                // Cancelled meanwhile.
                if fields.tried.try_get_untracked().is_none() {
                    return;
                }
                let lang = tool.lang.get_untracked();
                match answer {
                    Ok(answer) => match new_limits(&asking, &given, &answer) {
                        Some(limits) => finish(tool, fields, before, now, Some(limits)),
                        None => refuse(pf::badBaseline),
                    },
                    Err(error) => tool.refuse(&translate(&pf::engineFailed, lang, &[("why", &engine_error(&error.message, lang))])),
                }
            });
        }
    }
}

fn finish(tool: Tool, fields: Fields, before: StoredValue<Option<Station>>, mut now: Station, limits: Option<Limits>) {
    let app = tool.app;
    let lang = tool.lang.get_untracked();
    let names = Names {
        time: pf::columnTime.get(lang),
        size: pf::columnSize.get(lang),
        cause: pf::columnCause.get(lang),
        action: pf::columnAction.get(lang),
    };
    now.limits = limits;
    let current = app.worksheet();
    let before = before.get_value();
    // Readings still waiting for an answer go on with a station of the same thing.
    if let Some(before) = before.as_ref().filter(|before| before.measure == now.measure && before.counts() == now.counts()) {
        let sized = now.sized();
        now.waiting = before.waiting.clone();
        for entry in &mut now.waiting {
            entry.fields.resize(now.fields.len(), String::new());
            entry.size = if sized { entry.size.or(Some(now.size)) } else { None };
        }
    }
    let mut same = None;
    let sheet = match (fields.into.get_untracked(), &before) {
        (Place::Station, Some(before)) => {
            // Nothing judged otherwise than before: the station goes on where it was.
            same = same_judgment(before, &now).then_some((before.start, before.judged));
            go_on(&current, before, &mut now, &names)
        }
        (Place::Column, _) => {
            let sizes = chosen(fields.onto_sizes.get_untracked()).filter(|_| now.sized());
            Some(make_columns(&current, &mut now, chosen(fields.onto.get_untracked()), sizes, &names))
        }
        _ => None,
    };
    let sheet = sheet.unwrap_or_else(|| make_columns(&current, &mut now, None, None, &names));
    let rows = find_columns(&sheet, &now).map_or(0, |found| readings(&sheet, &found).rows());
    (now.start, now.judged) = same.unwrap_or((rows, rows));
    app.replace_worksheet(sheet);
    app.set_plant_floor(write_station(&now), true);
    tool.close();
    // The entry screen beneath, if this was opened from it, gives way to the new one.
    app.close(super::plant_floor::KIND);
    super::plant_floor::open(app);
}

/// A text of several lines in its own field.
fn lines_box(
    tool: Tool,
    label: Localized,
    hint: Option<Localized>,
    text: RwSignal<String>,
    rows: &'static str,
    bad: Signal<Option<Localized>>,
) -> AnyView {
    let hint = Box::new(move || match (bad.get(), hint) {
        (Some(problem), _) => problem.get(tool.lang.get()).to_owned(),
        (None, Some(hint)) => hint.get(tool.lang.get()).to_owned(),
        _ => String::new(),
    }) as Box<dyn Fn() -> String + Send + Sync>;
    field(
        tool,
        move || tool.t(label)().to_owned(),
        Some(hint),
        "",
        move |id, described_by| {
            view! {
                <textarea
                    id=id
                    aria-describedby=described_by
                    aria-invalid=move || bad.get().is_some().then_some("true")
                    rows=rows
                    use:shows=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                ></textarea>
            }
            .into_any()
        },
    )
}

fn body(tool: Tool, fields: Fields, numeric: Vec<usize>, can_keep: Memo<bool>, count: Option<usize>, lost: Option<String>) -> AnyView {
    let regional = tool.regional;
    let problem = Memo::new(move |_| {
        if !fields.tried.get() {
            return None;
        }
        station(&fields.draft(), regional).err()
    });
    let problem_of = move |field: Field| Signal::derive(move || problem.get().filter(|(each, _)| *each == field).map(|(_, words)| words));
    // A text field with its problem, or else its hint, under it.
    let typed = move |field: Field, label: Localized, hint: Option<Localized>, text: RwSignal<String>, mode: Option<&'static str>| {
        let bad = problem_of(field);
        let invalid = Signal::derive(move || bad.get().is_some());
        text_box(
            tool,
            move || tool.t(label)().to_owned(),
            text,
            move || bad.get().or(hint).map(|words| tool.t(words)().to_owned()),
            invalid,
            marked(false, invalid),
            mode,
        )
    };
    let decimal = Some("decimal");
    let chart = fields.chart;
    let counts = Memo::new(move |_| is_counts(chart.get()));
    let sized = Memo::new(move |_| is_sized(chart.get()));
    let zones = Memo::new(move |_| chart.get() == "pre-control");
    let numeric = StoredValue::new(numeric);
    let has_numeric = numeric.with_value(|columns| !columns.is_empty());

    let size_field = move || {
        let chart = chart.get();
        let (label, hint) = match chart {
            "p" | "np" => (pf::setupInspected, Some(pf::setupInspectedHint)),
            "u" => (pf::setupUnits, Some(pf::setupInspectedHint)),
            _ if is_grouped(chart) => (pf::setupSubgroup, None),
            _ => return None,
        };
        Some(typed(Field::Size, label, hint, fields.size, Some(if chart == "u" { "decimal" } else { "numeric" })))
    };
    let specification = move || {
        (!counts.get()).then(|| {
            let hint = if zones.get() { pf::setupZonesHint } else { pf::setupSpecHint };
            view! {
                <div class="tool__row floor-setup__row">
                    {typed(Field::Lsl, pf::setupLsl, Some(hint), fields.lsl, decimal)}
                    {typed(Field::Usl, pf::setupUsl, None, fields.usl, decimal)}
                    {move || zones.get().then(|| typed(Field::Target, pf::setupTarget, None, fields.target, decimal))}
                    {decimals_field(tool, fields)}
                </div>
            }
        })
    };
    let limits = move || {
        (!zones.get()).then(|| {
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(pf::setupLimits)}</legend>
                    {move || can_keep.get().then(|| radio(tool, "floor-limits", Lines::Keep, pf::setupKeep, fields.lines))}
                    {radio(tool, "floor-limits", Lines::Estimate, pf::setupEstimate, fields.lines)}
                    {move || {
                        (fields.lines.get() == Lines::Estimate)
                            .then(|| view! { <div class="field--nested">{typed(Field::Points, pf::setupPoints, Some(pf::setupPointsHint), fields.points, Some("numeric"))}</div> })
                    }}
                    {has_numeric.then(|| radio(tool, "floor-limits", Lines::Baseline, pf::setupBaseline, fields.lines))}
                    {move || {
                        (fields.lines.get() == Lines::Baseline)
                            .then(|| view! { <div class="tool__row field--nested">{column_fields(tool, pf::setupBaselineColumn, numeric, fields.baseline, fields.baseline_sizes, sized)}</div> })
                    }}
                    {radio(tool, "floor-limits", Lines::Known, pf::setupKnown, fields.lines)}
                    {move || {
                        (fields.lines.get() == Lines::Known)
                            .then(|| {
                                let mean = match chart.get() {
                                    "p" | "np" => pf::setupShare,
                                    "c" => pf::setupRateC,
                                    "u" => pf::setupRateU,
                                    _ => pf::setupMean,
                                };
                                view! {
                                    <div class="tool__row field--nested">
                                        {typed(Field::Mean, mean, None, fields.mean, decimal)}
                                        {(!counts.get()).then(|| typed(Field::Sigma, pf::setupSigma, None, fields.sigma, decimal))}
                                    </div>
                                }
                            })
                    }}
                </fieldset>
            }
        })
    };
    let tests = move || {
        (!zones.get()).then(|| {
            view! {
                <details class="floor-setup__more">
                    <summary>{tool.t(pf::setupTests)}</summary>
                    <fieldset class="field field--radios">
                        <legend class="sr-only">{tool.t(pf::setupTests)}</legend>
                        {test_boxes(tool, tests_of(chart.get()).to_vec(), fields.tests)}
                        <span class="field__hint">{tool.t(pf::setupTestsHint)}</span>
                    </fieldset>
                </details>
            }
        })
    };
    let columns = (count.is_some() || has_numeric).then(|| {
        let go_on = count.map(|count| {
            let words = move || tool.say(pf::setupGoOn, &[("n", &tool.count(count as f64))]);
            view! {
                <label>
                    <input
                        type="radio"
                        name="floor-into"
                        prop:checked=move || fields.into.get() == Place::Station
                        on:change=move |_| fields.into.set(Place::Station)
                    />
                    {words}
                </label>
            }
        });
        view! {
            <fieldset class="field field--radios">
                <legend class="field__label">{tool.t(pf::setupColumns)}</legend>
                {go_on}
                {radio(tool, "floor-into", Place::New, pf::setupNewColumns, fields.into)}
                {has_numeric.then(|| radio(tool, "floor-into", Place::Column, pf::setupOnto, fields.into))}
                {move || {
                    (fields.into.get() == Place::Column)
                        .then(|| view! { <div class="tool__row field--nested">{column_fields(tool, pf::setupOntoColumn, numeric, fields.onto, fields.onto_sizes, sized)}</div> })
                }}
            </fieldset>
        }
    });
    let none = Signal::stored(None);
    view! {
        <p class="tool__note">{tool.t(pf::setupLead)}</p>
        {lost.map(|names| view! { <p class="tool__note">{move || tool.say(pf::setupLost, &[("names", &names)])}</p> })}
        <div class="tool__row floor-setup__row">
            {typed(Field::Measure, pf::setupMeasure, Some(pf::setupMeasureHint), fields.measure, None)}
            {text_box(tool, move || tool.t(pf::setupUnit)().to_owned(), fields.unit, || None, Signal::stored(false), String::new, None)}
        </div>
        <div class="tool__row floor-setup__row">
            {choice(tool, pf::setupChart, || CHARTS.to_vec(), chart.into(), move |value| chart.set(value), || None)}
            {size_field}
        </div>
        {specification}
        {limits}
        {tests}
        {lines_box(tool, pf::setupFields, Some(pf::setupFieldsHint), fields.extra, "2", problem_of(Field::Fields))}
        <details class="floor-setup__more">
            <summary>{tool.t(pf::setupReaction)}</summary>
            <div class="tool__row">
                {lines_box(tool, pf::setupCauses, None, fields.causes, "6", none)}
                {lines_box(tool, pf::setupActions, None, fields.actions, "6", none)}
            </div>
        </details>
        {columns}
    }
    .into_any()
}

/// A column of readings and, for the charts that need it, its column of numbers inspected.
fn column_fields(
    tool: Tool,
    label: Localized,
    numeric: StoredValue<Vec<usize>>,
    column: RwSignal<i64>,
    sizes: RwSignal<i64>,
    sized: Memo<bool>,
) -> impl IntoView {
    let columns = numeric.get_value();
    view! {
        {column_select(tool, move || tool.t(label)().to_owned(), columns.clone(), column, false, None)}
        {move || sized.get().then(|| column_select(tool, move || tool.t(pf::setupBaselineSizes)().to_owned(), columns.clone(), sizes, true, None))}
    }
}

fn decimals_field(tool: Tool, fields: Fields) -> AnyView {
    field(
        tool,
        move || tool.t(pf::setupDecimals)().to_owned(),
        None,
        "",
        move |id, described_by| {
            view! {
            <select
                id=id
                aria-describedby=described_by
                on:change=move |event| fields.decimals.set(event_target_value(&event).parse().ok())
            >
                <option value="" selected=move || fields.decimals.get().is_none()>
                    {tool.t(pf::setupDecimalsAsTyped)}
                </option>
                {(0..=6usize)
                    .map(|n| view! { <option value=n.to_string() selected=move || fields.decimals.get() == Some(n)>{n.to_string()}</option> })
                    .collect_view()}
            </select>
        }
        .into_any()
        },
    )
}
