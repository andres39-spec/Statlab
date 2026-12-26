//! Selecting points in graphs (P10). A graph whose points are worksheet rows has a Select points
//! toggle; the rows chosen are marked in every graph of them in the Output pane and in the
//! worksheet, and a panel beside the results (below them in a narrow window) lists them and says what can be done with them. The
//! selection lasts for the session and is not saved. The rows behind each point come from
//! statlab-report's `brush`; what a click or a key reaches is `crate::points`.

use std::collections::BTreeSet;
use std::sync::Arc;

use leptos::html;
use leptos::prelude::*;
use statlab_data::format::display_value;
use statlab_data::json::{self, Js};
use statlab_data::operations::{filter_rows, store_column};
use statlab_data::source::{data_fingerprint, find_column};
use statlab_data::worksheet::{Column, ColumnType, EditResult, Value, Worksheet, row_count, unique_name, used_column_count};
use statlab_report::brush::{Rows, rows, selectable};
use statlab_report::charts::shapes::{Drawing, Mark};
use statlab_report::i18n::{Localized, brushing as words, plural, strings as ui, translate};
use statlab_report::views::results::AnalysisResult;

use super::app::{App, undo_keys};
use super::t;
use super::tools::{LogText, column_title, count_in, shows};
use crate::points::{boxed, in_order, nearest, rings, step, together};

/// How far from a point a click still reaches it, in the page's pixels: with a mouse, by touch.
const REACH: (f64, f64) = (12.0, 24.0);
/// How far the pointer moves before a press is a box rather than a click.
const DRAG: f64 = 5.0;
/// Rows the panel lists.
const LISTED: usize = 100;

/// The rows selected (0 for the first), and the data their graphs were drawn from.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct Brush {
    pub rows: Arc<BTreeSet<u32>>,
    /// The columns of the results the points were chosen in, and their fingerprint: while it holds,
    /// the rows are the same ones.
    columns: Vec<String>,
    data: String,
    /// What the panel says besides, such as why a selection was cleared.
    said: String,
}

/// The app's part of it.
#[derive(Clone, Copy)]
pub(crate) struct Brushing {
    pub state: RwSignal<Brush>,
    /// Asks the worksheet to bring a row into view; the count tells one asking from the next.
    pub show_row: RwSignal<(u32, u32)>,
}

impl Brushing {
    pub fn new() -> Brushing {
        Brushing { state: RwSignal::new(Brush::default()), show_row: RwSignal::new((0, 0)) }
    }

    fn show(self, row: u32) {
        self.show_row.update(|(count, at)| (*count, *at) = (*count + 1, row));
    }

    fn clear(self, said: String) {
        self.state.set(Brush { said, ..Brush::default() });
    }
}

/// A result's rows, for the points of its graphs.
struct Found {
    rows: Rows,
    columns: Vec<String>,
}

/// The rows of a worksheet, or none when the result is not up to date with it.
type Kept = Option<(Arc<Worksheet>, Option<Arc<Found>>)>;

/// The result a graph belongs to.
#[derive(Clone, Copy)]
pub(crate) struct Source {
    app: App,
    id: StoredValue<String>,
    result: StoredValue<Arc<AnalysisResult>>,
    kept: StoredValue<Kept>,
}

impl Source {
    pub fn new(app: App, id: String, result: Arc<AnalysisResult>) -> Source {
        Source { app, id: StoredValue::new(id), result: StoredValue::new(result), kept: StoredValue::new(None) }
    }

    /// The rows behind its points on this worksheet: none when its data have changed since, worked
    /// out once for each worksheet.
    fn found(self, sheet: &Arc<Worksheet>) -> Option<Arc<Found>> {
        let kept = self.kept.with_value(|kept| kept.as_ref().filter(|(of, _)| Arc::ptr_eq(of, sheet)).map(|(_, found)| found.clone()));
        if let Some(found) = kept {
            return found;
        }
        let found = self.find(sheet).map(Arc::new);
        self.kept.set_value(Some((sheet.clone(), found.clone())));
        found
    }

    fn find(self, sheet: &Worksheet) -> Option<Found> {
        let id = self.id.get_value();
        let entry = self
            .app
            .output
            .with_untracked(|output| output.entries.iter().find(|entry| json::text(entry.get("id")) == Some(id.as_str())).cloned())?;
        let source = entry.get("source")?;
        let mut columns = names(source);
        if data_fingerprint(sheet, &columns).ok().as_deref() != json::text(source.get("data")) {
            return None;
        }
        // As the worksheet has them, which is how they read best.
        columns.sort_by_key(|name| find_column(sheet, name));
        let settings = source.get("settings").cloned().unwrap_or(Js::Null);
        let analysis = json::text(entry.get("analysis"))?;
        let regional = self.app.regional.get_untracked();
        let natural = super::sheet::natural_order();
        let rows = self.result.with_value(|result| rows(analysis, &settings, sheet, regional, &natural, result));
        Some(Found { rows, columns })
    }
}

/// The columns a result reads, by name.
fn names(source: &Js) -> Vec<String> {
    let columns = json::array(source.get("columns")).unwrap_or_default();
    columns.iter().filter_map(|name| json::text(Some(name))).map(str::to_owned).collect()
}

/// How a choice of points changes the selection.
#[derive(Clone, Copy, PartialEq)]
enum How {
    Only,
    /// Added, or taken out when all of them were in it.
    Toggle,
    Add,
}

fn choose(app: App, found: &Found, chosen: BTreeSet<u32>, how: How) {
    let first = chosen.first().copied();
    let mut added = true;
    app.brush.state.update(|brush| {
        let mut rows = if how == How::Only { BTreeSet::new() } else { (*brush.rows).clone() };
        if how == How::Toggle && !chosen.is_empty() && chosen.is_subset(&rows) {
            rows.retain(|row| !chosen.contains(row));
            added = false;
        } else {
            rows.extend(&chosen);
        }
        if rows.is_empty() {
            *brush = Brush::default();
            return;
        }
        if how == How::Only {
            brush.columns.clear();
        }
        for name in &found.columns {
            if !brush.columns.contains(name) {
                brush.columns.push(name.clone());
            }
        }
        brush.data = data_fingerprint(&app.worksheet(), &brush.columns).unwrap_or_default();
        brush.rows = Arc::new(rows);
        brush.said = String::new();
    });
    if let Some(first) = first.filter(|_| added) {
        app.brush.show(first);
    }
}

/// Row numbers in words: “3, 7 and 12”, or “3 to 7”, at most five of them.
fn row_words(app: App, rows: &[u32]) -> String {
    let number = |row: u32| (row + 1).to_string();
    let run = rows.len() > 2 && rows.windows(2).all(|pair| pair[1] == pair[0] + 1);
    if run {
        return app.say(&words::rowRange, &[("first", &number(rows[0])), ("last", &number(rows[rows.len() - 1]))]);
    }
    let shown = rows.iter().take(5).map(|row| number(*row)).collect::<Vec<_>>().join(", ");
    match rows.len().saturating_sub(5) {
        0 => shown,
        more => app.say(&words::andMore, &[("rows", &shown), ("count", &more.to_string())]),
    }
}

/// A point in words: its row and what the row holds in the result's columns.
fn point_words(app: App, found: &Found, points: &[Mark], at: usize) -> String {
    let here = together(points, at);
    let mut all = BTreeSet::new();
    for &i in &here {
        let point = &points[i];
        all.extend(found.rows.of(point.plot, point.series, point.index));
    }
    let all: Vec<u32> = all.into_iter().collect();
    let sheet = app.worksheet();
    match all[..] {
        [] => app.say(&words::pointNoRow, &[]),
        [row] => {
            let values: Vec<String> = found
                .columns
                .iter()
                .filter_map(|name| {
                    let column = &sheet.columns[find_column(&sheet, name)?];
                    let value = column.values.get(row as usize).cloned().flatten();
                    Some(format!("{name} {}", display_value(&value, column.kind, app.regional.get_untracked())))
                })
                .take(6)
                .collect();
            app.say(&words::pointRow, &[("row", &(row + 1).to_string()), ("values", &values.join(", "))])
        }
        _ if here.len() > 1 => app.say(&words::pointsHere, &[("count", &here.len().to_string()), ("rows", &row_words(app, &all))]),
        _ => app.say(&words::pointRows, &[("rows", &row_words(app, &all))]),
    }
}

/// A graph's pieces with the rings of the rows selected, and its Select points toggle when its
/// points are worksheet rows. `picture` draws a piece as it was.
pub(crate) fn graph(source: Source, title: String, pieces: Vec<Drawing>, picture: impl Fn(&Drawing) -> AnyView) -> AnyView {
    let app = source.app;
    let lang = app.lang;
    let is_point = |mark: &Mark| source.result.with_value(|result| selectable(result, mark.plot));
    let marks = |drawing: &Drawing| -> Vec<Mark> {
        in_order(drawing.shapes.iter().flat_map(|shape| shape.marks.iter().copied()).filter(is_point).collect())
    };
    let points: Vec<Arc<Vec<Mark>>> = pieces.iter().map(|piece| Arc::new(marks(piece))).collect();
    if points.iter().all(|points| points.is_empty()) {
        return pieces.iter().map(picture).collect_view().into_any();
    }
    let selecting = RwSignal::new(false);
    let why = RwSignal::new(None::<Localized>);
    let reading = RwSignal::new(String::new());
    let toggle = NodeRef::<html::Button>::new();
    let base = source.id.with_value(|id| {
        let text: String = title.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
        format!("points-{id}-{text}")
    });
    let hint_id = format!("{base}-how");
    let on_toggle = {
        let points = points.clone();
        move |_| {
            if selecting.get_untracked() {
                selecting.set(false);
                return;
            }
            let found = source.found(&app.worksheet());
            let known = |found: &Arc<Found>| {
                points.iter().flat_map(|points| points.iter()).any(|p| found.rows.any(p.plot, p.series, p.index, |_| true))
            };
            let problem = match &found {
                None => Some(words::notCurrent),
                Some(found) if !known(found) => Some(words::noRows),
                Some(_) => None,
            };
            selecting.set(problem.is_none());
            why.set(problem);
        }
    };
    // Points of a result whose data have changed can no longer be told apart by row.
    Effect::new(move |_| {
        let sheet = app.sheet.get();
        if selecting.get_untracked() && source.found(&sheet).is_none() {
            selecting.set(false);
            why.set(Some(words::notCurrent));
        }
    });
    let hint = hint_id.clone();
    let plots = pieces
        .iter()
        .zip(points)
        .enumerate()
        .map(|(k, (piece, points))| {
            let size = (piece.width, piece.height);
            let part = Part { source, size, points, selecting, reading, toggle, id: format!("{base}-{k}"), hint: hint.clone() };
            let label = title.clone();
            view! {
                <div class="chart__plot" style=format!("max-width: {0}px; --chart-width: {0}px;", piece.width)>
                    {picture(piece)}
                    {overlay(part, label)}
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="chart__select">
            <button
                node_ref=toggle
                type="button"
                class="chart__toggle"
                aria-pressed=move || selecting.get().to_string()
                title=t(words::selectPointsTitle, lang)
                on:click=on_toggle
            >
                {t(words::selectPoints, lang)}
            </button>
            <span class="chart__why" role="status">
                {move || why.get().map(|why| why.get(lang.get()))}
            </span>
        </div>
        {plots}
        <p class="chart__reading" aria-hidden="true">{move || reading.get()}</p>
        <p class="chart__how" id=hint_id hidden=move || !selecting.get()>{t(words::howTo, lang)}</p>
    }
    .into_any()
}

/// A piece of a graph, as the overlay needs it.
#[derive(Clone)]
struct Part {
    source: Source,
    size: (f64, f64),
    points: Arc<Vec<Mark>>,
    selecting: RwSignal<bool>,
    /// The current point in words, shown under the graph.
    reading: RwSignal<String>,
    toggle: NodeRef<html::Button>,
    id: String,
    hint: String,
}

/// A press on the overlay: where it began and where it is, in the drawing's units.
#[derive(Clone, Copy, PartialEq)]
struct Press {
    from: (f64, f64),
    to: (f64, f64),
    boxed: bool,
}

fn overlay(part: Part, title: String) -> impl IntoView {
    let Part { source, size: (width, height), points, selecting, reading, toggle, id, hint } = part;
    let app = source.app;
    let lang = app.lang;
    let points = StoredValue::new(points);
    let current = RwSignal::new(None::<usize>);
    let press = RwSignal::new(None::<Press>);
    let surface = NodeRef::<html::Div>::new();
    let view_box = format!("0 0 {width} {height}");

    // The rings, wherever the selection's rows are drawn in a graph up to date with the worksheet.
    let selected = Memo::new(move |_| {
        app.brush.state.with(|brush| {
            if brush.rows.is_empty() {
                return String::new();
            }
            let Some(found) = source.found(&app.sheet.get()) else { return String::new() };
            points.with_value(|points| {
                let marked: Vec<(f64, f64)> = points
                    .iter()
                    .filter(|p| found.rows.any(p.plot, p.series, p.index, |row| brush.rows.contains(&row)))
                    .map(|p| (p.x, p.y))
                    .collect();
                let radius = if marked.len() > 500 { 4.0 } else { 6.5 };
                rings(marked.into_iter(), radius)
            })
        })
    });
    let ring = move || {
        let at = current.get().filter(|_| selecting.get())?;
        points.with_value(|points| points.get(at).map(|p| rings([(p.x, p.y)].into_iter(), 10.0)))
    };
    let found = move || source.found(&app.worksheet());
    let rows_of = move |found: &Found, at: &[usize]| -> BTreeSet<u32> {
        points.with_value(|points| {
            at.iter().flat_map(|&i| found.rows.of(points[i].plot, points[i].series, points[i].index)).collect::<BTreeSet<u32>>()
        })
    };
    let go_to = move |at: usize| {
        let Some(found) = found() else { return };
        current.set(Some(at));
        reading.set(points.with_value(|points| point_words(app, &found, points, at)));
    };
    let pick = move |at: usize, how: How| {
        let Some(found) = found() else { return };
        let here = points.with_value(|points| together(points, at));
        choose(app, &found, rows_of(&found, &here), how);
    };
    // Where the pointer is, in the drawing's units, and how many of the page's pixels one is.
    let place = move |event: &web_sys::PointerEvent| -> Option<((f64, f64), f64)> {
        let rect = surface.get_untracked()?.get_bounding_client_rect();
        let scale = rect.width() / width;
        (scale > 0.0)
            .then(|| (((f64::from(event.client_x()) - rect.left()) / scale, (f64::from(event.client_y()) - rect.top()) / scale), scale))
    };
    let reach = |event: &web_sys::PointerEvent| if event.pointer_type() == "touch" { REACH.1 } else { REACH.0 };
    let on_down = move |event: web_sys::PointerEvent| {
        if event.button() != 0 {
            return;
        }
        let Some((at, _)) = place(&event) else { return };
        if let Some(surface) = surface.get_untracked() {
            _ = surface.set_pointer_capture(event.pointer_id());
        }
        press.set(Some(Press { from: at, to: at, boxed: false }));
    };
    let on_move = move |event: web_sys::PointerEvent| {
        let Some((at, scale)) = place(&event) else { return };
        match press.get_untracked() {
            Some(held) => {
                let away = (at.0 - held.from.0).hypot(at.1 - held.from.1) * scale;
                press.set(Some(Press { to: at, boxed: held.boxed || away > DRAG, ..held }));
            }
            // The tips under the overlay are out of reach: the point under the pointer reads below.
            None => {
                let near = points.with_value(|points| nearest(points, at.0, at.1, reach(&event) / scale));
                if let Some(near) = near.filter(|near| current.get_untracked() != Some(*near)) {
                    go_to(near);
                }
            }
        }
    };
    let on_up = move |event: web_sys::PointerEvent| {
        let Some(held) = press.get_untracked() else { return };
        press.set(None);
        let Some((at, scale)) = place(&event) else { return };
        let more = event.shift_key() || event.ctrl_key() || event.meta_key();
        if held.boxed {
            let Some(found) = found() else { return };
            let inside = points.with_value(|points| boxed(points, held.from, at));
            choose(app, &found, rows_of(&found, &inside), if more { How::Add } else { How::Only });
            return;
        }
        match points.with_value(|points| nearest(points, at.0, at.1, reach(&event) / scale)) {
            Some(near) => {
                go_to(near);
                // A finger has no Shift: each tap adds a point or takes it out.
                pick(near, if more || event.pointer_type() == "touch" { How::Toggle } else { How::Only });
            }
            None if !more => app.brush.clear(String::new()),
            None => {}
        }
    };
    let on_key = move |event: web_sys::KeyboardEvent| {
        let key = event.key();
        let at = current.get_untracked();
        let control = event.ctrl_key() || event.meta_key();
        match (key.as_str(), at) {
            ("a" | "A", _) if control => {
                let Some(found) = found() else { return };
                let all: Vec<usize> = points.with_value(|points| (0..points.len()).collect());
                choose(app, &found, rows_of(&found, &all), How::Only);
            }
            (" " | "Enter", Some(at)) => pick(at, if key == " " { How::Toggle } else { How::Only }),
            ("Escape", _) if app.brush.state.with_untracked(|brush| !brush.rows.is_empty()) => app.brush.clear(String::new()),
            ("Escape", _) => {
                selecting.set(false);
                if let Some(toggle) = toggle.get_untracked() {
                    _ = toggle.focus();
                }
            }
            _ if control || event.alt_key() => return,
            _ => {
                let Some(next) = points.with_value(|points| step(points, at, &key)) else { return };
                if event.shift_key() {
                    if let Some(at) = at {
                        pick(at, How::Add);
                    }
                    pick(next, How::Add);
                }
                go_to(next);
            }
        }
        event.prevent_default();
        event.stop_propagation();
    };
    // The first point reads out as the list takes focus from the keyboard.
    let on_focus = move |_| {
        if current.get_untracked().is_none() && press.get_untracked().is_none() {
            go_to(0);
        }
    };
    let chosen = move |at: usize| {
        let Some(found) = found() else { return false };
        app.brush.state.with(|brush| {
            points.with_value(|points| {
                points.get(at).is_some_and(|p| found.rows.any(p.plot, p.series, p.index, |row| brush.rows.contains(&row)))
            })
        })
    };
    let option_id = {
        let id = id.clone();
        move |at: usize| format!("{id}-{at}")
    };
    let active = option_id.clone();
    let count = points.with_value(|points| points.len());
    view! {
        <svg class="chart__marked" viewBox=view_box aria-hidden="true">
            <path class="chart__halo" d=move || selected.get()></path>
            <path class="chart__ring" d=move || selected.get()></path>
            <path class="chart__current" d=ring></path>
            {move || {
                press.get().filter(|press| press.boxed).map(|Press { from, to, .. }| view! {
                    <rect
                        class="chart__box"
                        x=from.0.min(to.0).to_string()
                        y=from.1.min(to.1).to_string()
                        width=(from.0 - to.0).abs().to_string()
                        height=(from.1 - to.1).abs().to_string()
                    ></rect>
                })
            }}
        </svg>
        {move || {
            let (hint, option_id, active, title) = (hint.clone(), option_id.clone(), active.clone(), title.clone());
            selecting.get().then(move || view! {
                <div
                    node_ref=surface
                    class="chart__points"
                    role="listbox"
                    tabindex="0"
                    aria-multiselectable="true"
                    aria-label=move || translate(&words::pointsOf, lang.get(), &[("title", &title)])
                    aria-describedby=hint
                    aria-activedescendant=move || current.get().map(|at| active(at))
                    on:pointerdown=on_down
                    on:pointermove=on_move
                    on:pointerup=on_up
                    on:pointercancel=move |_| press.set(None)
                    on:keydown=on_key
                    on:focus=on_focus
                >
                    {move || current.get().map(|at| view! {
                        <div
                            id=option_id(at)
                            class="sr-only"
                            role="option"
                            aria-selected=move || chosen(at).to_string()
                            aria-posinset=at + 1
                            aria-setsize=count
                        >
                            {move || reading.get()}
                        </div>
                    })}
                </div>
            })
        }}
    }
}

// ---- The panel ------------------------------------------------------------------------------

/// “1 row” or “12 rows”.
fn row_count_words(app: App, count: usize) -> String {
    let text = plural(count as f64, words::rowsOne, words::rowsMany);
    app.say(&text, &[("count", &count_in(count as f64, app.lang.get_untracked()))])
}

/// Columns that hold only 0, 1 and missing values: the ones that can take the mark.
fn indicators(sheet: &Worksheet) -> Vec<usize> {
    let marks = |column: &Column| {
        let mut any = false;
        column.kind == ColumnType::Numeric
            && column.values.iter().all(|value| match value {
                None => true,
                Some(Value::Number(v)) => {
                    any = true;
                    *v == 0.0 || *v == 1.0
                }
                Some(_) => false,
            })
            && any
    };
    (0..used_column_count(sheet)).filter(|&index| marks(&sheet.columns[index])).collect()
}

/// Write 1 in the rows selected, in a new column (0 in the others) or in one that marks rows
/// already (the others as they are).
fn mark_rows(app: App, into: Option<usize>, name: &str) {
    let brush = app.brush.state.get_untracked();
    let sheet = app.worksheet();
    let length = row_count(&sheet);
    let index = into.unwrap_or_else(|| used_column_count(&sheet));
    let mut column = match into {
        Some(index) => sheet.columns[index].clone(),
        None => {
            let taken = sheet.columns.iter().filter(|column| !column.name.is_empty()).map(|column| column.name.to_lowercase()).collect();
            Column { name: unique_name(name.trim(), &taken), kind: ColumnType::Numeric, values: Vec::new() }
        }
    };
    column.values.resize(length.max(column.values.len()), None);
    for (row, value) in column.values.iter_mut().enumerate() {
        if brush.rows.contains(&(row as u32)) {
            *value = Some(Value::Number(1.0));
        } else if value.is_none() {
            *value = Some(Value::Number(0.0));
        }
    }
    let result =
        app.edit(move |worksheet| EditResult { worksheet: store_column(worksheet, index, column), conversions: vec![], error: None });
    let count = row_count_words(app, brush.rows.len());
    let title = column_title(&result.worksheet, index);
    let said = app.say(
        if into.is_some() { &words::markedToo } else { &words::marked },
        &[("rows", &count), ("column", &title), ("undo", undo_keys(app.mac))],
    );
    // The rows are where they were, even when a graph reads the column marked.
    app.brush.state.update(|brush| {
        brush.data = data_fingerprint(&result.worksheet, &brush.columns).unwrap_or_default();
        brush.said = said;
    });
}

/// Take every row that is not selected out of the worksheet, as Data › Subset does.
fn keep_rows(app: App) {
    let rows = app.brush.state.with_untracked(|brush| brush.rows.clone());
    let total = row_count(&app.worksheet());
    let lang = app.lang.get_untracked();
    let log = LogText::Text(ui::logSubset, vec![("kept", count_in(rows.len() as f64, lang)), ("total", count_in(total as f64, lang))]);
    // Cleared first, so the change of data is not told as a surprise.
    app.brush.clear(app.say(&words::kept, &[("rows", &row_count_words(app, rows.len())), ("undo", undo_keys(app.mac))]));
    app.apply_change("data.subset", |worksheet| filter_rows(worksheet, |row| rows.contains(&(row as u32))), &log);
}

/// The panel after the results: how many rows are selected, which, and what to do with them.
pub(crate) fn panel(app: App) -> impl IntoView {
    let lang = app.lang;
    let state = app.brush.state;
    // The rows are no longer the same ones once the data their graphs were drawn from change.
    Effect::new(move |_| {
        let sheet = app.sheet.get();
        let gone = state.with_untracked(|brush| {
            let changed = !brush.rows.is_empty() && data_fingerprint(&sheet, &brush.columns).ok().as_deref() != Some(brush.data.as_str());
            changed.then_some(brush.rows.len())
        });
        if let Some(count) = gone {
            app.brush.clear(app.say(&words::goneChanged, &[("count", &row_count_words(app, count))]));
        }
    });
    let count = Memo::new(move |_| state.with(|brush| brush.rows.len()));
    let any = Memo::new(move |_| count.get() > 0);
    let status = move || {
        let count = count.get();
        let said = state.with(|brush| brush.said.clone());
        let selected = (count > 0).then(|| {
            let text = plural(count as f64, words::selectedOne, words::selectedMany);
            translate(&text, lang.get(), &[("count", &count_in(count as f64, lang.get()))])
        });
        [selected, (!said.is_empty()).then_some(said)].into_iter().flatten().collect::<Vec<_>>().join(" ")
    };
    let dismissable = move || !any.get() && state.with(|brush| !brush.said.is_empty());
    view! {
        <section class="brush" aria-label=t(words::panelTitle, lang)>
            <div class="brush__top">
                <p class="brush__said" role="status">{status}</p>
                {move || dismissable().then(|| view! {
                    <button type="button" class="output__dismiss" aria-label=t(ui::dismiss, lang) on:click=move |_| app.brush.clear(String::new())>
                        "×"
                    </button>
                })}
            </div>
            {move || any.get().then(|| panel_body(app))}
        </section>
    }
}

fn panel_body(app: App) -> impl IntoView {
    let lang = app.lang;
    let state = app.brush.state;
    // -1 for a new column.
    let into = RwSignal::new(-1_i64);
    let name = RwSignal::new(words::defaultName.get(lang.get_untracked()).to_owned());
    // The columns listed: the graph's until the reader chooses others.
    let picked = RwSignal::new(None::<Vec<String>>);
    let listed = Memo::new(move |_| picked.get().unwrap_or_else(|| state.with(|brush| brush.columns.clone())));
    let choices = move || app.sheet.with(|sheet| indicators(sheet));
    let blank = move || into.get() < 0 && name.with(|name| name.trim().is_empty());
    let on_mark = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        if blank() {
            return;
        }
        let sheet = app.worksheet();
        let index = usize::try_from(into.get_untracked()).ok().filter(|index| indicators(&sheet).contains(index));
        mark_rows(app, index, &name.get_untracked());
    };
    let columns = move || {
        let sheet = app.sheet.get();
        (0..used_column_count(&sheet))
            .map(|index| {
                let key = sheet.columns.get(index).map(|column| column.name.clone()).filter(|name| !name.is_empty());
                let key = key.unwrap_or_else(|| format!("C{}", index + 1));
                let title = column_title(&sheet, index);
                let shown = key.clone();
                view! {
                    <label class="brush__column">
                        <input
                            type="checkbox"
                            prop:checked=move || listed.with(|listed| listed.contains(&shown))
                            on:change=move |event| {
                                let mut next = listed.get_untracked();
                                next.retain(|name| *name != key);
                                if event_target_checked(&event) {
                                    next.push(key.clone());
                                }
                                picked.set(Some(next));
                            }
                        />
                        {title}
                    </label>
                }
            })
            .collect_view()
    };
    let table = move || {
        let sheet = app.sheet.get();
        let regional = app.regional.get();
        let rows = state.with(|brush| brush.rows.clone());
        let columns: Vec<usize> = listed.with(|names| names.iter().filter_map(|name| find_column(&sheet, name)).collect());
        let body = rows
            .iter()
            .take(LISTED)
            .map(|&row| {
                let number = (row + 1).to_string();
                let label = translate(&words::goToRow, lang.get(), &[("row", &number)]);
                let cells = columns
                    .iter()
                    .map(|&index| {
                        let column = &sheet.columns[index];
                        let value = column.values.get(row as usize).cloned().flatten();
                        let class = (column.kind == ColumnType::Text).then_some("stats__text");
                        view! { <td class=class>{display_value(&value, column.kind, regional)}</td> }
                    })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row">
                            <button type="button" class="link-button" aria-label=label on:click=move |_| app.brush.show(row)>{number}</button>
                        </th>
                        {cells}
                    </tr>
                }
            })
            .collect_view();
        let more = rows.len().saturating_sub(LISTED);
        view! {
            <table class="stats__table">
                <thead>
                    <tr>
                        <th scope="col">{t(words::row, lang)}</th>
                        {columns.iter().map(|&index| view! { <th scope="col">{column_title(&sheet, index)}</th> }).collect_view()}
                    </tr>
                </thead>
                <tbody>{body}</tbody>
            </table>
            {(more > 0).then(|| view! {
                <p class="brush__more">{translate(&words::moreRows, lang.get(), &[("count", &count_in(more as f64, lang.get()))])}</p>
            })}
        }
    };
    let (into_id, name_id) = ("brush-into", "brush-name");
    view! {
        <form class="brush__actions" on:submit=on_mark>
            <label for=into_id>{t(words::markIn, lang)}</label>
            <select id=into_id on:change=move |event| into.set(event_target_value(&event).parse().unwrap_or(-1))>
                <option value="-1" prop:selected=move || into.get() < 0>{t(words::newColumn, lang)}</option>
                {move || {
                    let sheet = app.sheet.get();
                    choices()
                        .into_iter()
                        .map(|index| {
                            let title = column_title(&sheet, index);
                            view! { <option value=index.to_string() prop:selected=move || into.get() == index as i64>{title}</option> }
                        })
                        .collect_view()
                }}
            </select>
            {move || (into.get() < 0).then(|| view! {
                <label for=name_id>{t(words::columnName, lang)}</label>
                <input id=name_id required use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
            })}
            <button type="submit" class="pane__action" disabled=blank>{t(words::mark, lang)}</button>
            <button
                type="button"
                class="pane__action"
                title=move || translate(&words::showOnlyTitle, lang.get(), &[("undo", undo_keys(app.mac))])
                on:click=move |_| keep_rows(app)
            >
                {t(words::showOnly, lang)}
            </button>
            <button type="button" class="pane__action" on:click=move |_| app.brush.clear(String::new())>{t(words::clear, lang)}</button>
        </form>
        <details class="brush__columns">
            <summary>{t(words::columnsShown, lang)}</summary>
            <div class="brush__choices" role="group" aria-label=t(words::columnsShown, lang)>{columns}</div>
        </details>
        <div class="brush__rows stats" role="region" aria-label=t(words::panelTitle, lang) tabindex="0">{table}</div>
    }
}
