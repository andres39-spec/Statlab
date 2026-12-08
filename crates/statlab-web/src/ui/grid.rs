//! The worksheet: a spreadsheet-style grid that only draws the cells in view, a translation of
//! v1's `src/worksheet/WorksheetGrid.tsx`. It follows the WAI-ARIA grid pattern: one tab stop,
//! aria-activedescendant for the current cell, arrow keys to move, Shift to extend the selection.
//! Its logic without the browser (sizes, keys, the cells in view) is `crate::grid`.
//!
//! Until R10 moves the worksheet's state into Rust, the page keeps it (v1's `useWorksheet`, with
//! undo): the grid reads v1's worksheet object as it draws, and sends each edit back as a request
//! (`write`, `rename`, `clear` or `paste`) that the page carries out with v1's own operations.

use std::any::Any;
use std::rc::Rc;

use js_sys::{Array, Function, Reflect};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use statlab_data::delimited::{delimited_fields, push_delimited_cell};
use statlab_data::files::detect::{SAMPLE_ROWS, detect_regional};
use statlab_data::format::{column_label, display_value, format_value};
use statlab_data::js::trim;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{CellValue, Column, ColumnType, Value};
use statlab_report::i18n::{Lang, strings as ui, translate};
use wasm_bindgen::prelude::*;

use super::t;
use crate::grid::{
    COL_OVERSCAN, COL_WIDTH, Cell, EditMode, EditorKey, HEADER_HEIGHT, KeyAction, Keys, Place, ROW_HEADER_WIDTH, ROW_HEIGHT, ROW_OVERSCAN,
    Range, clamp, cols_shown, editor_key, grid_key, header_click, page_rows, rows_shown, scroll_into_view, visible_range,
};

fn get(target: &JsValue, key: &str) -> JsValue {
    Reflect::get(target, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

fn object(pairs: &[(&str, JsValue)]) -> JsValue {
    let object = js_sys::Object::new();
    for (key, value) in pairs {
        _ = Reflect::set(&object, &JsValue::from_str(key), value);
    }
    object.into()
}

/// A key event's key and modifiers.
fn keys_of<'a>(event: &web_sys::KeyboardEvent, key: &'a str) -> Keys<'a> {
    Keys {
        key,
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
        alt: event.alt_key(),
        alt_graph: event.get_modifier_state("AltGraph"),
        shift: event.shift_key(),
    }
}

/// Pasted text as the page's rows of cells (ragged rows padded with blanks, as `parse_tsv` pads
/// them), and its first rows, those `detect_regional` reads, as Rust's. Each cell is a slice of
/// the clipboard's own string, so 100,000 rows are neither copied in WebAssembly's memory nor
/// decoded one cell at a time, and a lone surrogate stays as v1 kept it: the Rust text holds
/// U+FFFD in its place, one UTF-16 unit as well, so the offsets agree.
fn tsv_block(text: &str, raw: &js_sys::JsString) -> (Array, Vec<Vec<String>>) {
    let rows = Array::new();
    let mut row = Array::new();
    let mut sample: Vec<Vec<String>> = Vec::new();
    let mut sample_row: Vec<String> = Vec::new();
    let mut width = 0;
    let (mut byte, mut unit) = (0, 0_u32);
    let mut unit_at = |to: usize| {
        unit += text[byte..to].encode_utf16().count() as u32;
        byte = to;
        unit
    };
    delimited_fields(text, b'\t', |field| {
        let (start, end) = (unit_at(field.start), unit_at(field.end));
        let cell = raw.slice(start, end);
        row.push(&if field.doubled_quotes { cell.replace_all("\"\"", "\"") } else { cell }.into());
        if sample.len() < SAMPLE_ROWS {
            sample_row.push(field.text(text).into_owned());
        }
        if field.ends_row {
            width = width.max(row.length());
            rows.push(&std::mem::replace(&mut row, Array::new()).into());
            if sample.len() < SAMPLE_ROWS {
                sample.push(std::mem::take(&mut sample_row));
            }
        }
    });
    for row in rows.iter() {
        let row: Array = row.unchecked_into();
        for _ in row.length()..width {
            row.push(&JsValue::from_str(""));
        }
    }
    (rows, sample)
}

/// An error the page's handler threw, shown in the console as the browser shows an uncaught one.
fn report(error: &JsValue) -> JsValue {
    web_sys::console::error_1(error);
    JsValue::UNDEFINED
}

/// `target[name](...args)`, for objects that only look like the browser's (the tests' clipboard).
fn call_method(target: &JsValue, name: &str, args: &[JsValue]) -> JsValue {
    let Ok(method) = get(target, name).dyn_into::<Function>() else { return JsValue::UNDEFINED };
    Reflect::apply(&method, target, &args.iter().collect::<Array>()).unwrap_or(JsValue::UNDEFINED)
}

/// A column of the page's worksheet, as the grid reads it.
#[derive(Clone)]
struct SheetColumn {
    /// v1's column object: an edit makes a new one, so an unchanged column is not read again.
    object: JsValue,
    name: String,
    kind: ColumnType,
    values: Array,
    /// Whether it holds a value, which its label shows (C1-T, C1-D).
    has_data: bool,
}

impl SheetColumn {
    fn read(object: JsValue) -> SheetColumn {
        let values: Array = get(&object, "values").dyn_into().unwrap_or_default();
        let kind = match get(&object, "type").as_string().as_deref() {
            Some("text") => ColumnType::Text,
            Some("date") => ColumnType::Date,
            _ => ColumnType::Numeric,
        };
        let has_data = values.iter().any(|value| !value.is_null() && !value.is_undefined());
        SheetColumn { name: get(&object, "name").as_string().unwrap_or_default(), kind, values, has_data, object }
    }

    fn len(&self) -> usize {
        self.values.length() as usize
    }

    /// The value in `row`, missing past the end too.
    fn value(&self, row: usize) -> CellValue {
        let value = self.values.get(row as u32);
        if let Some(number) = value.as_f64() { Some(Value::Number(number)) } else { value.as_string().map(Value::Text) }
    }
}

/// The page's worksheet (v1's `Worksheet`), read as the grid needs it.
#[derive(Default)]
pub struct Sheet {
    columns: Vec<SheetColumn>,
    /// The longest column's length: v1's `rowCount`.
    rows: usize,
}

impl Sheet {
    fn read(worksheet: &JsValue, previous: &Sheet) -> Sheet {
        let objects: Array = get(worksheet, "columns").dyn_into().unwrap_or_default();
        let columns: Vec<SheetColumn> = objects
            .iter()
            .enumerate()
            .map(|(index, object)| match previous.columns.get(index) {
                Some(column) if column.object == object => column.clone(),
                _ => SheetColumn::read(object),
            })
            .collect();
        let rows = columns.iter().map(SheetColumn::len).max().unwrap_or(0);
        Sheet { columns, rows }
    }

    fn column(&self, col: i64) -> Option<&SheetColumn> {
        usize::try_from(col).ok().and_then(|col| self.columns.get(col))
    }

    fn label(&self, col: i64) -> String {
        let column = self.column(col).map(|column| Column {
            name: String::new(),
            kind: column.kind,
            values: if column.has_data { vec![Some(Value::Number(0.0))] } else { Vec::new() },
        });
        column_label(col as usize, column.as_ref())
    }

    /// The last row with data and the last column, as the keys and the headers jump to them.
    fn last_row(&self) -> i64 {
        self.rows.saturating_sub(1) as i64
    }

    fn last_col(&self) -> i64 {
        self.columns.len().saturating_sub(1) as i64
    }
}

fn regional_of(value: &JsValue) -> Regional {
    Regional {
        decimal: if get(value, "decimal").as_string().as_deref() == Some(",") { Decimal::Comma } else { Decimal::Point },
        date_order: match get(value, "dateOrder").as_string().as_deref() {
            Some("dmy") => DateOrder::Dmy,
            Some("ymd") => DateOrder::Ymd,
            _ => DateOrder::Mdy,
        },
    }
}

fn regional_object(regional: Regional) -> JsValue {
    let decimal = if regional.decimal == Decimal::Comma { "," } else { "." };
    let order = match regional.date_order {
        DateOrder::Dmy => "dmy",
        DateOrder::Mdy => "mdy",
        DateOrder::Ymd => "ymd",
    };
    object(&[("decimal", decimal.into()), ("dateOrder", order.into())])
}

fn range_object(range: Range) -> JsValue {
    object(&[
        ("top", (range.top as f64).into()),
        ("bottom", (range.bottom as f64).into()),
        ("left", (range.left as f64).into()),
        ("right", (range.right as f64).into()),
    ])
}

/// What the page gave the grid to call: v1's `onEdit` (here with a request rather than a
/// function), `onUndo`, `onRedo`, `onDuplicateName` and `onSelectionChange`.
struct Handlers {
    edit: Function,
    undo: Function,
    redo: Function,
    duplicate_name: Function,
    selection_change: Function,
}

/// The cell being edited. The text typed so far is kept apart (`State::value`), so typing does not
/// draw the grid again.
#[derive(Clone, Debug, PartialEq)]
struct Editing {
    cell: Cell,
    original: String,
    mode: EditMode,
    /// Counts the edits, so editing the same cell again starts a new editor.
    session: u32,
}

/// The grid's state, shared by its parts and handlers.
#[derive(Clone, Copy)]
struct State {
    id_base: &'static str,
    lang: RwSignal<Lang>,
    sheet: RwSignal<Rc<Sheet>, LocalStorage>,
    regional: RwSignal<Regional>,
    active: RwSignal<Cell>,
    anchor: RwSignal<Cell>,
    editing: RwSignal<Option<Editing>>,
    /// The editor's text, which v1 keeps in `editing.value`.
    value: StoredValue<String>,
    sessions: StoredValue<u32>,
    dragging: StoredValue<bool>,
    /// The grid's scroll position (top, left) and size (height, width), which say what is in view.
    scroll: RwSignal<(f64, f64)>,
    viewport: RwSignal<(f64, f64)>,
    grid: NodeRef<html::Div>,
    /// The rows of column labels and names, and the body, where `Painted` draws the cells.
    labels: NodeRef<html::Div>,
    names: NodeRef<html::Div>,
    body: NodeRef<html::Div>,
    painted: StoredValue<Painted, LocalStorage>,
    handlers: StoredValue<Handlers, LocalStorage>,
}

impl State {
    fn cell_id(self, row: i64, col: i64) -> String {
        format!("{}-{row}-{col}", self.id_base)
    }

    fn selection(self) -> Range {
        Range::between(self.anchor.get(), self.active.get())
    }

    fn selection_untracked(self) -> Range {
        Range::between(self.anchor.get_untracked(), self.active.get_untracked())
    }

    fn select(self, cell: Cell, extend: bool) {
        let next = clamp(cell);
        self.active.set(next);
        if !extend {
            self.anchor.set(next);
        }
    }

    fn focus_grid(self) {
        if let Some(grid) = self.grid.get_untracked() {
            _ = grid.focus();
        }
    }

    fn owns_focus(self) -> bool {
        let grid = self.grid.get_untracked();
        grid.is_some_and(|grid| document().active_element().is_some_and(|active| JsValue::from(active) == JsValue::from(grid)))
    }

    /// Send an edit to the page; its error, if it gave one.
    fn edit(self, request: JsValue) -> Option<String> {
        let edit = self.handlers.with_value(|handlers| handlers.edit.clone());
        let result = edit.call1(&JsValue::NULL, &request).unwrap_or_else(|error| report(&error));
        get(&result, "error").as_string()
    }

    fn call(self, pick: fn(&Handlers) -> &Function, argument: Option<JsValue>) {
        let function = self.handlers.with_value(|handlers| pick(handlers).clone());
        let result = match argument {
            Some(argument) => function.call1(&JsValue::NULL, &argument),
            None => function.call0(&JsValue::NULL),
        };
        if let Err(error) = result {
            report(&error);
        }
    }

    // ---- Editing ----------------------------------------------------------------

    fn start_edit(self, cell: Cell, mode: EditMode, initial: Option<String>) {
        let regional = self.regional.get_untracked();
        // The editor holds the value in full, not shortened as the cell shows it.
        let shown = self.sheet.with_untracked(|sheet| {
            let column = sheet.column(cell.col);
            if cell.row == -1 {
                column.map(|column| column.name.clone()).unwrap_or_default()
            } else {
                match (column, usize::try_from(cell.row)) {
                    (Some(column), Ok(row)) if row < column.len() => format_value(&column.value(row), column.kind, regional),
                    _ => String::new(),
                }
            }
        });
        let original = if shown == "*" { String::new() } else { shown };
        self.active.set(cell);
        self.anchor.set(cell);
        self.value.set_value(initial.unwrap_or_else(|| original.clone()));
        let session = self.sessions.get_value() + 1;
        self.sessions.set_value(session);
        self.editing.set(Some(Editing { cell, original, mode, session }));
    }

    fn commit(self, step: Option<(i64, i64)>) {
        let Some(current) = self.editing.get_untracked() else { return };
        self.editing.set(None);
        let value = self.value.get_value();
        let Cell { row, col } = current.cell;
        if value != current.original {
            if row == -1 {
                let request = object(&[("kind", "rename".into()), ("col", (col as f64).into()), ("name", value.as_str().into())]);
                if self.edit(request).as_deref() == Some("duplicate-name") {
                    self.call(|handlers| &handlers.duplicate_name, Some(trim(&value).into()));
                }
            } else {
                self.edit(object(&[
                    ("kind", "write".into()),
                    ("row", (row as f64).into()),
                    ("col", (col as f64).into()),
                    ("value", value.as_str().into()),
                ]));
            }
        }
        if let Some((rows, cols)) = step {
            self.select(Cell { row: row + rows, col: col + cols }, false);
        }
        self.focus_grid();
    }

    fn cancel_edit(self) {
        self.editing.set(None);
        self.focus_grid();
    }

    fn on_editor_key_down(self, event: &web_sys::KeyboardEvent) {
        let Some(current) = self.editing.get_untracked() else { return };
        if event.is_composing() {
            return; // Let an input method finish composing first.
        }
        let key = event.key();
        let keys = keys_of(event, &key);
        match editor_key(keys, current.mode) {
            EditorKey::Commit { rows, cols } => self.commit(Some((rows, cols))),
            EditorKey::Cancel => self.cancel_edit(),
            EditorKey::Pass => return,
        }
        event.prevent_default();
    }

    // ---- Keyboard ---------------------------------------------------------------

    fn on_key_down(self, event: &web_sys::KeyboardEvent) {
        let (target, current) = (event.target().map(JsValue::from), event.current_target().map(JsValue::from));
        if target != current {
            return; // Keys typed into the cell editor.
        }
        let active = self.active.get_untracked();
        let page = page_rows(self.grid.get_untracked().map_or(0.0, |grid| f64::from(grid.client_height())));
        let place = self.sheet.with_untracked(|sheet| Place {
            active,
            last_row: sheet.last_row(),
            last_col: sheet.last_col(),
            column_end: sheet.column(active.col).map_or(1, SheetColumn::len).saturating_sub(1) as i64,
            page,
        });
        let key = event.key();
        let keys = keys_of(event, &key);
        match grid_key(keys, place) {
            KeyAction::Pass => return,
            KeyAction::Select { cell, extend } => self.select(cell, extend),
            KeyAction::SelectAll => {
                self.anchor.set(Cell { row: 0, col: 0 });
                self.active.set(Cell { row: place.last_row, col: place.last_col });
            }
            KeyAction::Undo => self.call(|handlers| &handlers.undo, None),
            KeyAction::Redo => self.call(|handlers| &handlers.redo, None),
            KeyAction::Edit => self.start_edit(active, EditMode::Edit, None),
            KeyAction::Type(text) => self.start_edit(active, EditMode::Replace, Some(text)),
            KeyAction::Clear => {
                self.edit(object(&[("kind", "clear".into()), ("range", range_object(self.selection_untracked()))]));
            }
            KeyAction::Collapse => self.anchor.set(active),
        }
        event.prevent_default();
    }

    // ---- Mouse --------------------------------------------------------------------

    fn hit_cell(self, target: Option<web_sys::EventTarget>) -> Option<Cell> {
        let element = target?.dyn_into::<web_sys::Element>().ok()?.closest("[data-row]").ok()??;
        let grid = self.grid.get_untracked()?;
        if !grid.contains(Some(&element)) {
            return None;
        }
        let number = |name: &str| element.get_attribute(name).and_then(|value| value.parse::<i64>().ok());
        Some(Cell { row: number("data-row")?, col: number("data-col")? })
    }

    fn on_pointer_down(self, event: &web_sys::PointerEvent) {
        if event.button() != 0 {
            return;
        }
        let Some(hit) = self.hit_cell(event.target()) else { return };
        if self.editing.with_untracked(|editing| editing.as_ref().is_some_and(|editing| editing.cell == hit)) {
            return; // Clicking inside the editor.
        }
        let (last_row, last_col) = self.sheet.with_untracked(|sheet| (sheet.last_row(), sheet.last_col()));
        match header_click(hit, self.anchor.get_untracked(), event.shift_key(), last_row, last_col) {
            // A column label selects the whole column, a row number the whole row.
            Some((anchor, active)) => {
                self.anchor.set(anchor);
                self.active.set(active);
            }
            None => {
                self.select(hit, event.shift_key());
                self.dragging.set_value(true);
            }
        }
    }

    fn on_pointer_move(self, event: &web_sys::PointerEvent) {
        if !self.dragging.get_value() {
            return;
        }
        if event.buttons() & 1 == 0 {
            self.dragging.set_value(false);
            return;
        }
        if let Some(hit) = self.hit_cell(event.target())
            && hit.row >= -1
            && hit.col >= 0
            && hit != self.active.get_untracked()
        {
            self.active.set(hit);
        }
    }

    fn on_double_click(self, event: &web_sys::MouseEvent) {
        // Double-clicking a word in the open editor selects it; v1 began the edit again, which
        // threw away what was typed.
        let editing = self.editing.with_untracked(|editing| editing.as_ref().map(|editing| editing.cell));
        if let Some(hit) = self.hit_cell(event.target())
            && hit.row >= -1
            && hit.col >= 0
            && editing != Some(hit)
        {
            self.start_edit(hit, EditMode::Edit, None);
        }
    }

    // ---- Clipboard ------------------------------------------------------------------

    /// The selected cells as tab-separated text, written straight into one string: a copy of
    /// 100,000 rows would otherwise hold every cell at once in WebAssembly's memory, which never
    /// shrinks.
    fn selection_text(self) -> String {
        let range = self.selection_untracked();
        let regional = self.regional.get_untracked();
        self.sheet.with_untracked(|sheet| {
            let mut text = String::new();
            for row in range.top..=range.bottom {
                if row > range.top {
                    text.push_str("\r\n");
                }
                for col in range.left..=range.right {
                    if col > range.left {
                        text.push('\t');
                    }
                    let column = sheet.column(col);
                    let cell = if row == -1 {
                        column.map(|column| column.name.clone()).unwrap_or_default()
                    } else {
                        match (column, usize::try_from(row)) {
                            (Some(column), Ok(row)) => match column.value(row) {
                                None => String::new(),
                                value => format_value(&value, column.kind, regional),
                            },
                            _ => String::new(),
                        }
                    };
                    push_delimited_cell(&mut text, &cell, '\t');
                }
            }
            text
        })
    }

    fn on_copy(self, event: &web_sys::Event) {
        let data = get(event, "clipboardData");
        if !self.owns_focus() || data.is_null() || data.is_undefined() {
            return;
        }
        call_method(&data, "setData", &["text/plain".into(), self.selection_text().into()]);
        event.prevent_default();
    }

    fn on_cut(self, event: &web_sys::Event) {
        let data = get(event, "clipboardData");
        if !self.owns_focus() || data.is_null() || data.is_undefined() {
            return;
        }
        self.on_copy(event);
        self.edit(object(&[("kind", "clear".into()), ("range", range_object(self.selection_untracked()))]));
    }

    fn on_paste(self, event: &web_sys::Event) {
        if !self.owns_focus() {
            return;
        }
        let data = get(event, "clipboardData");
        let raw =
            if data.is_null() || data.is_undefined() { JsValue::UNDEFINED } else { call_method(&data, "getData", &["text/plain".into()]) };
        let Some(text) = raw.as_string().filter(|text| !text.is_empty()) else { return };
        event.prevent_default();
        let range = self.selection_untracked();
        let (rows, sample) = tsv_block(&text, raw.unchecked_ref());
        // Read numbers and dates the way the pasted block itself writes them (1,5 from a Spanish Excel).
        let formats = detect_regional(&sample, self.regional.get_untracked());
        let fill =
            object(&[("rows", ((range.bottom - range.top + 1) as f64).into()), ("cols", ((range.right - range.left + 1) as f64).into())]);
        self.edit(object(&[
            ("kind", "paste".into()),
            ("top", (range.top as f64).into()),
            ("left", (range.left as f64).into()),
            ("block", rows.into()),
            ("formats", regional_object(formats)),
            ("fill", fill),
        ]));
        let corner = Cell { row: range.top, col: range.left };
        self.active.set(corner);
        self.anchor.set(corner);
    }

    // ---- Drawing ----------------------------------------------------------------------

    /// What the cells in view show now (tracked, so the painting effect follows it).
    fn frame(self) -> Frame {
        let sheet = self.sheet.get();
        let active = self.active.get();
        let rows_shown = rows_shown(sheet.rows, active.row);
        let cols_shown = cols_shown(sheet.columns.len(), active.col);
        let (top, left) = self.scroll.get();
        let (height, width) = self.viewport.get();
        Frame {
            regional: self.regional.get(),
            lang: self.lang.get(),
            active,
            selection: self.selection(),
            editing: self.editing.get(),
            rows: visible_range(rows_shown, ROW_HEIGHT, HEADER_HEIGHT, top, height, ROW_OVERSCAN),
            cols: visible_range(cols_shown, COL_WIDTH, ROW_HEADER_WIDTH, left, width, COL_OVERSCAN),
            width: ROW_HEADER_WIDTH as i64 + cols_shown as i64 * COL_WIDTH as i64,
            sheet,
        }
    }

    /// Draw the cells in view, if anything they show has changed.
    fn paint(self) {
        let (Some(labels), Some(names), Some(body)) = (self.labels.get(), self.names.get(), self.body.get()) else { return };
        let frame = self.frame();
        let focus = self.painted.try_update_value(|painted| {
            if painted.frame.as_ref().is_none_or(|last| !last.same(&frame)) {
                painted.paint(self, &frame, [&labels, &names, &body]);
                painted.frame = Some(frame);
            }
            painted.focus.take()
        });
        // Focus a new editor once the drawing is done: focusing blurs what had focus at once, and
        // its handlers may draw again.
        if let Some(Some(input)) = focus {
            focus_at_end(&input);
        }
    }

    // ---- Scrolling --------------------------------------------------------------------

    fn read_scroll(self) {
        let Some(grid) = self.grid.get_untracked() else { return };
        let scroll = (f64::from(grid.scroll_top()), f64::from(grid.scroll_left()));
        let viewport = (f64::from(grid.client_height()), f64::from(grid.client_width()));
        if self.scroll.get_untracked() != scroll {
            self.scroll.set(scroll);
        }
        if self.viewport.get_untracked() != viewport {
            self.viewport.set(viewport);
        }
    }
}

/// The worksheet grid, drawn by `Shell::mountGrid`, until `unmount`.
#[wasm_bindgen]
pub struct Grid {
    // Dropped first, so the grid leaves the page before its state goes.
    mounted: Option<Box<dyn Any>>,
    state: State,
    _owner: Owner,
}

#[wasm_bindgen]
impl Grid {
    /// Show this worksheet (v1's `Worksheet`), after an edit, an undo or opening a file.
    #[wasm_bindgen(js_name = setWorksheet)]
    pub fn set_worksheet(&self, worksheet: JsValue) {
        let Some(previous) = self.state.sheet.try_get_untracked() else { return };
        self.state.sheet.set(Rc::new(Sheet::read(&worksheet, &previous)));
        // At once, as v1's React drew it, so what reads the page after an edit finds it there.
        untrack(|| self.state.paint());
    }

    /// Read and show numbers and dates in these conventions (v1's `Regional`).
    #[wasm_bindgen(js_name = setRegional)]
    pub fn set_regional(&self, regional: JsValue) {
        let regional = regional_of(&regional);
        if self.state.regional.try_get_untracked().is_some_and(|current| current != regional) {
            self.state.regional.set(regional);
            untrack(|| self.state.paint());
        }
    }

    /// Take the grid out of the page.
    pub fn unmount(&mut self) {
        self.mounted = None;
    }
}

/// Draw the grid in `parent`; `handlers` holds v1's callbacks: `edit(request)`, which returns v1's
/// `EditResult`, `undo()`, `redo()`, `duplicateName(name)` and `selectionChange(range)`.
pub fn mount(
    shell: &mut super::Shell,
    parent: web_sys::HtmlElement,
    labelled_by: String,
    worksheet: &JsValue,
    regional: &JsValue,
    handlers: &JsValue,
) -> Grid {
    let function = |name: &str| get(handlers, name).dyn_into::<Function>().unwrap_or_else(|_| Function::new_no_args(""));
    let handlers = Handlers {
        edit: function("edit"),
        undo: function("undo"),
        redo: function("redo"),
        duplicate_name: function("duplicateName"),
        selection_change: function("selectionChange"),
    };
    shell.next_id += 1;
    let id_base: &'static str = Box::leak(format!("shell-grid{}", shell.next_id).into_boxed_str());
    let owner = Owner::new();
    let start = Cell { row: 0, col: 0 };
    let state = owner.with(|| State {
        id_base,
        lang: shell.lang,
        sheet: RwSignal::new_local(Rc::new(Sheet::read(worksheet, &Sheet::default()))),
        regional: RwSignal::new(regional_of(regional)),
        active: RwSignal::new(start),
        anchor: RwSignal::new(start),
        editing: RwSignal::new(None),
        value: StoredValue::new(String::new()),
        sessions: StoredValue::new(0),
        dragging: StoredValue::new(false),
        scroll: RwSignal::new((0.0, 0.0)),
        viewport: RwSignal::new((0.0, 0.0)),
        grid: NodeRef::new(),
        labels: NodeRef::new(),
        names: NodeRef::new(),
        body: NodeRef::new(),
        painted: StoredValue::new_local(Painted::default()),
        handlers: StoredValue::new_local(handlers),
    });
    let handle = leptos::mount::mount_to(parent, move || view(state, labelled_by));
    // Drawn at once, as v1's React drew it, rather than on the next tick as Leptos would.
    untrack(|| {
        state.read_scroll();
        state.paint();
    });
    Grid { mounted: Some(Box::new((handle, shell.owner.clone()))), state, _owner: owner }
}

/// The grid's ResizeObserver and what it calls.
type Observer = (web_sys::ResizeObserver, Closure<dyn FnMut(Array)>);

/// A listener on the document, removed when the grid leaves the page.
struct DocumentListener(&'static str, Closure<dyn FnMut(web_sys::Event)>);

impl Drop for DocumentListener {
    fn drop(&mut self) {
        _ = document().remove_event_listener_with_callback(self.0, self.1.as_ref().unchecked_ref());
    }
}

fn view(state: State, labelled_by: String) -> impl IntoView {
    let lang = state.lang;
    let rows_shown = Memo::new(move |_| rows_shown(state.sheet.with(|sheet| sheet.rows), state.active.get().row));
    let cols_shown = Memo::new(move |_| cols_shown(state.sheet.with(|sheet| sheet.columns.len()), state.active.get().col));
    let content_width = move || ROW_HEADER_WIDTH as i64 + cols_shown.get() as i64 * COL_WIDTH as i64;
    let content_height = move || HEADER_HEIGHT as i64 + rows_shown.get() as i64 * ROW_HEIGHT as i64;
    let content = NodeRef::<html::Div>::new();
    let selection = Memo::new(move |_| state.selection());
    // Where the editor is, and which edit it is.
    let edit_at = Memo::new(move |_| state.editing.with(|editing| editing.as_ref().map(|editing| (editing.cell, editing.session))));

    // The selected cells, whenever they change.
    Effect::new(move |_| {
        let range = selection.get();
        state.call(|handlers| &handlers.selection_change, Some(range_object(range)));
    });

    // Keep the current cell in view, below the sticky headers and right of the row numbers.
    Effect::new(move |_| {
        let active = state.active.get();
        let Some(grid) = state.grid.get() else { return };
        // The sheet grows to hold a current cell past its end: size it before scrolling there, as
        // v1 scrolled after React had drawn, whatever order Leptos updates the style in.
        if let Some(content) = content.get_untracked() {
            let style = web_sys::HtmlElement::style(&content);
            _ = style.set_property("width", &format!("{}px", untrack(content_width)));
            _ = style.set_property("height", &format!("{}px", untrack(content_height)));
        }
        let (top, left) = scroll_into_view(
            active,
            f64::from(grid.scroll_top()),
            f64::from(grid.scroll_left()),
            f64::from(grid.client_height()),
            f64::from(grid.client_width()),
        );
        grid.set_scroll_top(top as i32);
        grid.set_scroll_left(left as i32);
        // The browser reports the scroll a frame later; draw the rows now in view at once.
        state.read_scroll();
    });

    // The grid's size, now and whenever it changes.
    let observer: StoredValue<Option<Observer>, LocalStorage> = StoredValue::new_local(None);
    state.grid.on_load(move |grid| {
        state.read_scroll();
        let changed = Closure::<dyn FnMut(Array)>::new(move |_| state.read_scroll());
        // Browsers without ResizeObserver (and the tests' jsdom) keep the size read here.
        if let Ok(resize) = web_sys::ResizeObserver::new(changed.as_ref().unchecked_ref()) {
            resize.observe(&grid);
            observer.set_value(Some((resize, changed)));
        }
    });

    // Copy, cut and paste reach the document; the grid takes them while it has focus.
    let listener = |kind: &'static str, handle: fn(State, &web_sys::Event)| {
        let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| handle(state, &event));
        _ = document().add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref());
        DocumentListener(kind, closure)
    };
    // Safari only offers copy, cut and paste for a non-editable element when the matching before*
    // event is cancelled; other browsers ignore this.
    let enable_command = |state: State, event: &web_sys::Event| {
        if state.owns_focus() {
            event.prevent_default();
        }
    };
    let listeners = StoredValue::new_local(vec![
        listener("copy", |state, event| state.on_copy(event)),
        listener("cut", |state, event| state.on_cut(event)),
        listener("paste", |state, event| state.on_paste(event)),
        listener("beforecopy", enable_command),
        listener("beforecut", enable_command),
        listener("beforepaste", enable_command),
    ]);
    let pointer_up = window_event_listener(ev::pointerup, move |_| state.dragging.set_value(false));
    let pointer_up = StoredValue::new_local(Some(pointer_up));
    on_cleanup(move || {
        listeners.update_value(Vec::clear);
        if let Some(Some(handle)) = pointer_up.try_update_value(Option::take) {
            handle.remove();
        }
        if let Some(Some((resize, _))) = observer.try_update_value(Option::take) {
            resize.disconnect();
        }
    });

    // The cells in view are drawn by `Painted` below, which changes only what changed: a grid of
    // reactive views cost 190 KB of WebAssembly, and v1's React redrew every row in view at once.
    Effect::new(move |_| state.paint());
    on_cleanup(move || {
        // The editor's listeners go before the editor, which may still be in the page.
        _ = state.painted.try_update_value(|painted| *painted = Painted::default());
    });

    view! {
        <div
            node_ref=state.grid
            role="grid"
            class="ws"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-rowcount=move || (rows_shown.get() + 2).to_string()
            aria-colcount=move || (cols_shown.get() + 1).to_string()
            aria-multiselectable="true"
            aria-activedescendant=move || {
                let active = state.active.get();
                edit_at.get().is_none().then(|| state.cell_id(active.row, active.col))
            }
            on:keydown=move |event| state.on_key_down(&event)
            on:pointerdown=move |event| state.on_pointer_down(&event)
            on:pointermove=move |event| state.on_pointer_move(&event)
            on:dblclick=move |event| state.on_double_click(&event)
            on:scroll=move |_| state.read_scroll()
        >
            <div
                node_ref=content
                class="ws__content"
                style:width=move || format!("{}px", content_width())
                style:height=move || format!("{}px", content_height())
            >
                <div role="rowgroup" class="ws__head" style:width=move || format!("{}px", content_width())>
                    <div node_ref=state.labels role="row" aria-rowindex="1" class="ws__row">
                        <div role="columnheader" aria-colindex="1" class="ws__corner">
                            <span class="sr-only">{t(ui::row, lang)}</span>
                        </div>
                    </div>
                    <div node_ref=state.names role="row" aria-rowindex="2" class="ws__row">
                        <div role="rowheader" aria-colindex="1" class="ws__corner ws__corner--names">
                            <span class="sr-only">{t(ui::columnNames, lang)}</span>
                        </div>
                    </div>
                </div>
                <div
                    node_ref=state.body
                    role="rowgroup"
                    class="ws__body"
                    style:width=move || format!("{}px", content_width())
                    style:height=move || format!("{}px", rows_shown.get() as i64 * ROW_HEIGHT as i64)
                ></div>
            </div>
        </div>
    }
}

/// What the cells in view show, read once for each painting.
#[derive(Clone)]
struct Frame {
    sheet: Rc<Sheet>,
    regional: Regional,
    lang: Lang,
    active: Cell,
    selection: Range,
    editing: Option<Editing>,
    rows: Option<(usize, usize)>,
    cols: Option<(usize, usize)>,
    width: i64,
}

impl Frame {
    fn same(&self, other: &Frame) -> bool {
        Rc::ptr_eq(&self.sheet, &other.sheet)
            && (self.regional, self.lang, self.active, self.selection, self.rows, self.cols, self.width)
                == (other.regional, other.lang, other.active, other.selection, other.rows, other.cols, other.width)
            && self.editing == other.editing
    }

    fn editing_at(&self, row: i64, col: i64) -> Option<&Editing> {
        self.editing.as_ref().filter(|editing| editing.cell == Cell { row, col })
    }

    fn cols(&self) -> std::ops::Range<i64> {
        self.cols.map_or(0..0, |(first, last)| first as i64..last as i64 + 1)
    }

    fn rows(&self) -> std::ops::Range<i64> {
        self.rows.map_or(0..0, |(first, last)| first as i64..last as i64 + 1)
    }

    fn cell_class(&self, base: &str, row: i64, col: i64) -> String {
        let selected = if self.selection.contains(row, col) { " is-selected" } else { "" };
        let active = if self.active == (Cell { row, col }) { " is-active" } else { "" };
        format!("{base}{selected}{active}")
    }

    /// What a cell shows: blank past the end of its column, * for a missing number or date.
    fn text(&self, row: i64, col: i64) -> String {
        match (self.sheet.column(col), usize::try_from(row)) {
            (Some(column), Ok(row)) if row < column.len() => display_value(&column.value(row), column.kind, self.regional),
            _ => String::new(),
        }
    }

    fn editor_label(&self, row: i64, col: i64) -> String {
        let column = column_label(col as usize, None);
        if row == -1 {
            translate(&ui::columnNameOf, self.lang, &[("column", &column)])
        } else {
            format!("{column}, {} {}", ui::row.get(self.lang), row + 1)
        }
    }
}

fn left(col: i64) -> String {
    format!("left: {}px;", ROW_HEADER_WIDTH as i64 + col * COL_WIDTH as i64)
}

fn div(attributes: &[(&str, &str)]) -> web_sys::HtmlElement {
    let element: web_sys::HtmlElement = document().create_element("div").map(JsCast::unchecked_into).expect("a div");
    for (name, value) in attributes {
        _ = element.set_attribute(name, value);
    }
    element
}

/// An event's name and what it calls.
type EventListener = (&'static str, Closure<dyn FnMut(web_sys::Event)>);

/// The cell editor, with its listeners, removed when it goes.
struct Editor {
    session: u32,
    input: web_sys::HtmlInputElement,
    listeners: Vec<EventListener>,
}

impl Drop for Editor {
    fn drop(&mut self) {
        for (kind, listener) in &self.listeners {
            _ = self.input.remove_event_listener_with_callback(kind, listener.as_ref().unchecked_ref());
        }
    }
}

impl Editor {
    fn new(state: State, editing: &Editing, label: &str) -> Editor {
        let input: web_sys::HtmlInputElement = document().create_element("input").map(JsCast::unchecked_into).expect("an input");
        input.set_class_name("ws__editor");
        _ = input.set_attribute("aria-label", label);
        _ = input.set_attribute("spellcheck", "false");
        _ = input.set_attribute("autocomplete", "off");
        input.set_value(&state.value.get_value());
        let typed = input.clone();
        let listeners: Vec<EventListener> = vec![
            ("input", Closure::new(move |_: web_sys::Event| state.value.set_value(typed.value()))),
            (
                "keydown",
                Closure::new(move |event: web_sys::Event| state.on_editor_key_down(event.unchecked_ref::<web_sys::KeyboardEvent>())),
            ),
            ("blur", Closure::new(move |_: web_sys::Event| state.commit(None))),
        ];
        for (kind, listener) in &listeners {
            _ = input.add_event_listener_with_callback(kind, listener.as_ref().unchecked_ref());
        }
        Editor { session: editing.session, input, listeners }
    }
}

/// Focus an editor, with the caret at the end, unless it has focus already.
fn focus_at_end(input: &web_sys::HtmlInputElement) {
    let active = document().active_element().map(JsValue::from);
    if active != Some(JsValue::from(input.clone())) {
        _ = input.focus();
        let end = input.value().encode_utf16().count() as u32;
        _ = input.set_selection_range(end, end);
    }
}

/// A cell in the page, and what it shows, so painting it again changes only what changed.
struct Node {
    element: web_sys::HtmlElement,
    class: String,
    selected: Option<bool>,
    /// Its text, or none while it holds the editor.
    text: Option<String>,
    editor: Option<Editor>,
}

impl Node {
    fn new(element: web_sys::HtmlElement) -> Node {
        Node { element, class: String::new(), selected: None, text: None, editor: None }
    }

    fn set_class(&mut self, class: String) {
        if self.class != class {
            self.element.set_class_name(&class);
            self.class = class;
        }
    }

    fn set_selected(&mut self, selected: bool) {
        if self.selected != Some(selected) {
            _ = self.element.set_attribute("aria-selected", if selected { "true" } else { "false" });
            self.selected = Some(selected);
        }
    }

    fn set_text(&mut self, text: String) {
        if self.text.as_ref() != Some(&text) {
            self.editor = None; // Its listeners go first, before it leaves the page.
            self.element.set_text_content(Some(&text));
            self.text = Some(text);
        }
    }

    /// Show the editor for this edit, or the text when the cell is not being edited; a new
    /// editor, to be focused once the drawing is done.
    fn set_content(
        &mut self,
        state: State,
        frame: &Frame,
        row: i64,
        col: i64,
        text: impl FnOnce() -> String,
    ) -> Option<web_sys::HtmlInputElement> {
        let Some(editing) = frame.editing_at(row, col) else {
            self.set_text(text());
            return None;
        };
        if self.editor.as_ref().is_some_and(|editor| editor.session == editing.session) {
            return None;
        }
        let editor = Editor::new(state, editing, &frame.editor_label(row, col));
        self.editor = None;
        self.element.set_text_content(None);
        _ = self.element.append_child(&editor.input);
        let input = editor.input.clone();
        self.text = None;
        self.editor = Some(editor);
        Some(input)
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        self.editor = None;
        self.element.remove();
    }
}

/// A row in the page: its number and its cells.
struct RowNode {
    element: web_sys::HtmlElement,
    head: Node,
    width: i64,
    cells: Vec<(i64, Node)>,
}

impl Drop for RowNode {
    fn drop(&mut self) {
        self.element.remove();
    }
}

/// Keep `nodes` to the keys in `wanted`, in order, making each new one with `make` and putting it
/// in `parent` in its place, so the page lists them in order, as screen readers read them.
fn keep<T>(
    nodes: &mut Vec<(i64, T)>,
    wanted: std::ops::Range<i64>,
    parent: &web_sys::Element,
    element: fn(&T) -> &web_sys::HtmlElement,
    mut make: impl FnMut(i64) -> T,
) {
    // What is kept is where the old range and the new one meet, so the new ones go before it and
    // after it.
    nodes.retain(|(key, _)| wanted.contains(key));
    let (first, end) = match (nodes.first(), nodes.last()) {
        (Some((first, _)), Some((last, _))) => (*first, *last + 1),
        _ => (wanted.end, wanted.end),
    };
    let before = nodes.first().map(|(_, node)| element(node).clone());
    let mut all = Vec::with_capacity(wanted.clone().count());
    for key in wanted.start..first {
        let node = make(key);
        _ = parent.insert_before(element(&node), before.as_ref().map(AsRef::as_ref));
        all.push((key, node));
    }
    all.append(nodes);
    for key in end.max(wanted.start)..wanted.end {
        let node = make(key);
        _ = parent.append_child(element(&node));
        all.push((key, node));
    }
    *nodes = all;
}

/// The cells drawn in the page.
#[derive(Default)]
struct Painted {
    /// What was drawn last.
    frame: Option<Frame>,
    labels: Vec<(i64, Node)>,
    names: Vec<(i64, Node)>,
    rows: Vec<(i64, RowNode)>,
    /// A new editor, to focus after drawing.
    focus: Option<web_sys::HtmlInputElement>,
}

impl Painted {
    fn paint(&mut self, state: State, frame: &Frame, [labels, names, body]: [&web_sys::HtmlDivElement; 3]) {
        // Column labels (C1, C2-T...): a click selects the column.
        keep(
            &mut self.labels,
            frame.cols(),
            labels,
            |node| &node.element,
            |col| {
                Node::new(div(&[
                    ("role", "columnheader"),
                    ("aria-colindex", &(col + 2).to_string()),
                    ("data-row", "-2"),
                    ("data-col", &col.to_string()),
                    ("style", &left(col)),
                ]))
            },
        );
        for &mut (col, ref mut node) in &mut self.labels {
            let marked = col >= frame.selection.left && col <= frame.selection.right;
            node.set_class(if marked { "ws__label is-marked" } else { "ws__label" }.to_owned());
            node.set_text(frame.sheet.label(col));
        }

        // Column names, which the name row's editor renames.
        keep(
            &mut self.names,
            frame.cols(),
            names,
            |node| &node.element,
            |col| {
                Node::new(div(&[
                    ("id", &state.cell_id(-1, col)),
                    ("role", "columnheader"),
                    ("aria-colindex", &(col + 2).to_string()),
                    ("data-row", "-1"),
                    ("data-col", &col.to_string()),
                    ("style", &left(col)),
                ]))
            },
        );
        for &mut (col, ref mut node) in &mut self.names {
            node.set_selected(frame.selection.contains(-1, col));
            node.set_class(frame.cell_class("ws__name", -1, col));
            if let Some(input) =
                node.set_content(state, frame, -1, col, || frame.sheet.column(col).map(|column| column.name.clone()).unwrap_or_default())
            {
                self.focus = Some(input);
            }
        }

        keep(
            &mut self.rows,
            frame.rows(),
            body,
            |row| &row.element,
            |row| {
                let element = div(&[("role", "row"), ("aria-rowindex", &(row + 3).to_string()), ("class", "ws__row")]);
                let mut head =
                    Node::new(div(&[("role", "rowheader"), ("aria-colindex", "1"), ("data-row", &row.to_string()), ("data-col", "-1")]));
                head.set_text((row + 1).to_string());
                _ = element.append_child(&head.element);
                RowNode { element, head, width: -1, cells: Vec::new() }
            },
        );
        for &mut (row, ref mut node) in &mut self.rows {
            if node.width != frame.width {
                _ = node.element.set_attribute("style", &format!("top: {}px; width: {}px;", row * ROW_HEIGHT as i64, frame.width));
                node.width = frame.width;
            }
            let marked = row >= frame.selection.top && row <= frame.selection.bottom;
            node.head.set_class(if marked { "ws__rowhead is-marked" } else { "ws__rowhead" }.to_owned());
            keep(
                &mut node.cells,
                frame.cols(),
                &node.element,
                |node| &node.element,
                |col| {
                    Node::new(div(&[
                        ("id", &state.cell_id(row, col)),
                        ("role", "gridcell"),
                        ("aria-colindex", &(col + 2).to_string()),
                        ("data-row", &row.to_string()),
                        ("data-col", &col.to_string()),
                        ("style", &left(col)),
                    ]))
                },
            );
            for &mut (col, ref mut cell) in &mut node.cells {
                let text = frame.text(row, col);
                let kind = if text == "*" {
                    "missing"
                } else if frame.sheet.column(col).is_some_and(|column| column.kind == ColumnType::Text) {
                    "text"
                } else {
                    "num"
                };
                cell.set_selected(frame.selection.contains(row, col));
                cell.set_class(frame.cell_class(&format!("ws__cell ws__cell--{kind}"), row, col));
                if let Some(input) = cell.set_content(state, frame, row, col, || text) {
                    self.focus = Some(input);
                }
            }
        }
    }
}
