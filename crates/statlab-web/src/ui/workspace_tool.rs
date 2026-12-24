//! The workspace's tool editor (P4): one dialog drawn from a tool's definition alone (statlab-data's
//! `ToolDef`). Its fields become labelled inputs, its tables editable tables with rows added, removed
//! and moved, its computed values read-only in the app's number format, and its drawing, when
//! statlab-report's `tool_drawing` gives one, sits beneath as the Output pane draws charts.
//!
//! What is typed is kept in the dialog and written to the workspace a moment after typing stops,
//! and at once when the dialog closes, so autosave and the unsaved mark follow as for other edits.

use std::time::Duration;

use leptos::prelude::*;
use statlab_data::format::{display_number, format_number};
use statlab_data::json::{self, Js};
use statlab_data::parse::parse_number;
use statlab_data::workspace::{
    FieldDef, FieldKind, MAX_ROWS, Section, TableDef, ToolDef, Words, computed, empty_row, read_data, tool, update_tool, with_field,
    workspace_tools,
};
use statlab_report::charts::shapes::{APP_PALETTE, drawing_to_svg};
use statlab_report::i18n::workspace as words;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use statlab_report::workspace::tool_drawing;

use super::app::{App, now_iso};
use super::dialog::{Content, show};
use super::workspace::{code, focus_later, menu_id, next_id, say};

/// How long typing may pause before what was typed is written to the workspace.
const WRITE_DELAY: Duration = Duration::from_millis(400);

/// Where a value goes in the tool's data.
#[derive(Clone, Copy, Debug)]
enum Slot {
    Field(&'static str),
    Cell { table: &'static str, row: usize, column: &'static str },
}

/// The editor's state, shared by its parts.
#[derive(Clone, Copy)]
struct Editor {
    app: App,
    def: &'static ToolDef,
    tool: StoredValue<String>,
    /// The tool's data and title as typed so far.
    draft: StoredValue<Js>,
    title: StoredValue<String>,
    /// Bumped on every change, for what is worked out from the data.
    version: RwSignal<u64>,
    /// Bumped when a table's rows are added, removed or moved, to draw its rows again.
    structure: RwSignal<u64>,
    pending: StoredValue<Option<TimeoutHandle>>,
    base: StoredValue<String>,
}

impl Editor {
    fn lang(self) -> Lang {
        self.app.lang.get()
    }

    fn t(self, words: Localized) -> impl Fn() -> &'static str + Copy + Send + Sync + 'static {
        self.app.t(words)
    }

    fn id(self, parts: &[&str]) -> String {
        let mut id = self.base.get_value();
        for part in parts {
            id.push('-');
            id.push_str(part);
        }
        id
    }

    /// The tool's data now, to read from.
    fn with_data<T>(self, read: impl FnOnce(&Js) -> T) -> Option<T> {
        self.draft.try_with_value(read)
    }

    /// Put a value in its slot, then write it shortly.
    fn put(self, slot: Slot, value: Js) {
        self.draft.update_value(|data| {
            *data = match slot {
                Slot::Field(key) => with_field(data, key, value),
                Slot::Cell { table, row, column } => {
                    let mut rows = json::array(data.get(table)).unwrap_or_default().to_vec();
                    if let Some(item) = rows.get_mut(row) {
                        *item = with_field(item, column, value);
                    }
                    with_field(data, table, Js::Array(rows))
                }
            }
        });
        self.changed();
    }

    /// The object a slot's value sits in: the tool's data for a field, the row for a cell.
    fn holder(self, slot: Slot) -> Js {
        self.draft.with_value(|data| match slot {
            Slot::Field(_) => data.clone(),
            Slot::Cell { table, row, .. } => json::array(data.get(table)).and_then(|rows| rows.get(row)).cloned().unwrap_or(Js::Null),
        })
    }

    /// Change a table's rows, then draw them again and write them shortly.
    fn rows(self, table: &'static str, change: impl FnOnce(&mut Vec<Js>)) {
        self.draft.update_value(|data| {
            let mut rows = json::array(data.get(table)).unwrap_or_default().to_vec();
            change(&mut rows);
            *data = with_field(data, table, Js::Array(rows));
        });
        self.structure.update(|count| *count += 1);
        self.changed();
    }

    fn changed(self) {
        self.version.update(|count| *count += 1);
        if let Some(Some(timer)) = self.pending.try_update_value(Option::take) {
            timer.clear();
        }
        let timer = set_timeout_with_handle(move || self.write(), WRITE_DELAY).ok();
        self.pending.set_value(timer);
    }

    /// Write what was typed to the workspace.
    fn write(self) {
        _ = self.pending.try_update_value(Option::take);
        let (Some(tool), Some(data), Some(title)) = (self.tool.try_get_value(), self.draft.try_get_value(), self.title.try_get_value())
        else {
            return;
        };
        let now = now_iso();
        let workspace = self.app.workspace();
        let next = update_tool(&workspace, &tool, |item| {
            let item = with_field(item, "data", data.clone());
            let item = with_field(&item, "title", Js::String(title.clone()));
            with_field(&item, "updatedAt", Js::String(now.clone()))
        });
        self.app.set_workspace(next);
    }

    /// Write at once whatever is still waiting.
    fn flush(self) {
        if let Some(Some(timer)) = self.pending.try_update_value(Option::take) {
            timer.clear();
            self.write();
        }
    }

    fn close(self) {
        self.flush();
        self.app.close("workspace-tool");
    }
}

/// A number as the app writes it for editing, or "" for none.
fn number_text(value: Option<&Js>, app: App) -> String {
    json::number(value).filter(|x| x.is_finite()).map(|x| format_number(x, app.regional.get_untracked())).unwrap_or_default()
}

/// Open a workspace tool in the editor.
pub(crate) fn open(app: App, tool_id: &str) {
    let workspace = app.workspace();
    let Some(item) = workspace_tools(&workspace).iter().find(|item| json::text(item.get("id")) == Some(tool_id)) else { return };
    let Some(def) = json::text(item.get("kind")).and_then(tool) else { return };
    let data = read_data(def, item.get("data"));
    let title = json::text(item.get("title")).unwrap_or_default().to_owned();
    let owner = app.new_owner();
    let base = next_id(app, "wtool");
    let editor = owner.with(|| Editor {
        app,
        def,
        tool: StoredValue::new(tool_id.to_owned()),
        draft: StoredValue::new(data),
        title: StoredValue::new(title),
        version: RwSignal::new(0),
        structure: RwSignal::new(0),
        pending: StoredValue::new(None),
        base: StoredValue::new(base),
    });
    let body = Box::new(move || body(editor).into_any()) as Box<dyn FnOnce() -> AnyView>;
    let footer = Box::new(move || {
        let lang = app.lang;
        view! {
            {move || {
                let lang = lang.get();
                app.learn_link(&menu_id(def), lang).map(|(path, _)| {
                    view! {
                        <p class="dialog__help">
                            <a href=path target="_blank" rel="noopener">
                                {ui::dialogLearn.get(lang)}
                                <span class="sr-only">" " {ui::opensInNewTab.get(lang)}</span>
                            </a>
                        </p>
                    }
                })
            }}
            <button type="button" class="button button--primary" on:click=move |_| editor.close()>{editor.t(words::done)}</button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "workspace-tool",
        owner,
        Content {
            title: Box::new(move || say(def.name, app.lang.get()).to_owned()),
            class: "dialog--wide tooled",
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: std::rc::Rc::new(move || editor.close()),
        },
    );
}

fn body(editor: Editor) -> impl IntoView {
    let def = editor.def;
    let (title_id, title_hint) = (editor.id(&["title"]), editor.id(&["title", "hint"]));
    let initial_title = editor.title.get_value();
    let sections = def
        .sections
        .iter()
        .enumerate()
        .map(|(index, section)| match section {
            Section::Fields { heading, fields } => fields_view(editor, index, *heading, fields).into_any(),
            Section::Table(table) => table_view(editor, table).into_any(),
        })
        .collect_view();
    view! {
        <div class="tool tooled__body">
            <p class="tooled__purpose">{move || say(def.purpose, editor.lang())}</p>
            <div class="field">
                <label for=title_id.clone() class="field__label">{editor.t(words::toolName)}</label>
                <input
                    id=title_id
                    maxlength="500"
                    aria-describedby=title_hint.clone()
                    prop:value=initial_title
                    on:input=move |event| {
                        editor.title.set_value(event_target_value(&event));
                        editor.changed();
                    }
                />
                <span id=title_hint class="field__hint">
                    {move || translate(&words::toolNameHint, editor.lang(), &[("tool", say(def.name, editor.lang()))])}
                </span>
            </div>
            {sections}
            {move || drawing(editor)}
            <p class="field__hint">{editor.t(words::savedNote)}</p>
        </div>
    }
}

/// The tool's drawing, as it is now.
fn drawing(editor: Editor) -> Option<impl IntoView> {
    editor.version.track();
    let lang = code(editor.lang());
    let picture = editor.with_data(|data| tool_drawing(editor.def.kind, data, lang)).flatten()?;
    // drawing_to_svg escapes every piece of text it writes.
    let svg = drawing_to_svg(&picture, &APP_PALETTE);
    Some(view! {
        <figure class="chart tooled__drawing">
            <figcaption class="sr-only">{editor.t(words::drawing)}</figcaption>
            <div class="chart__picture" style=format!("max-width: {}px;", picture.width) inner_html=svg></div>
        </figure>
    })
}

/// A computed value in the app's number format, or a dash.
fn shown(value: Option<f64>, editor: Editor) -> String {
    match value {
        Some(x) => display_number(x, editor.app.regional.get()),
        None => words::computedNone.get(editor.lang()).to_owned(),
    }
}

fn fields_view(
    editor: Editor,
    index: usize,
    heading: Option<statlab_data::workspace::Words>,
    fields: &'static [FieldDef],
) -> impl IntoView {
    let heading_id = editor.id(&["section", &index.to_string()]);
    let labelled = heading.map(|_| heading_id.clone());
    let items = fields
        .iter()
        .map(|field| {
            let id = editor.id(&[field.key]);
            let hint_id = field.hint.map(|_| editor.id(&[field.key, "hint"]));
            let label = move || say(field.label, editor.lang());
            let hint = field.hint.map(|hint| {
                let hint_id = hint_id.clone().unwrap_or_default();
                view! { <span id=hint_id class="field__hint">{move || say(hint, editor.lang())}</span> }
            });
            let value = editor.with_data(|data| data.get(field.key).cloned()).flatten();
            if matches!(field.kind, FieldKind::Check) {
                let checked = matches!(value, Some(Js::Bool(true)));
                return view! {
                    <div class="field field--check tooled__check">
                        <input
                            type="checkbox"
                            id=id.clone()
                            aria-describedby=hint_id.clone()
                            prop:checked=checked
                            on:change=move |event| editor.put(Slot::Field(field.key), Js::Bool(event_target_checked(&event)))
                        />
                        <label for=id>{label}</label>
                        {hint}
                    </div>
                }
                .into_any();
            }
            let wide = matches!(field.kind, FieldKind::LongText);
            let control = match field.kind {
                FieldKind::Computed(_) => {
                    let kind = field.kind;
                    view! {
                        <output id=id.clone() class="tooled__computed" aria-describedby=hint_id.clone()>
                            {move || {
                                editor.version.track();
                                let value = editor.with_data(|data| computed(&kind, data, data)).flatten();
                                // A code reads as its words: "Not yet", not 0.
                                match value.and_then(|x| field.code_words(x)) {
                                    Some(words) => say(words, editor.lang()).to_owned(),
                                    None => shown(value, editor),
                                }
                            }}
                        </output>
                    }
                    .into_any()
                }
                _ => input(editor, field, Slot::Field(field.key), value.as_ref(), id.clone(), None, hint_id.clone()),
            };
            view! {
                <div class=if wide { "field tooled__field tooled__field--wide" } else { "field tooled__field" }>
                    <label for=id class="field__label">{label}</label>
                    {control}
                    {hint}
                </div>
            }
            .into_any()
        })
        .collect_view();
    view! {
        <section class="tooled__section" aria-labelledby=labelled>
            {heading.map(|heading| view! { <h3 id=heading_id class="tooled__heading">{move || say(heading, editor.lang())}</h3> })}
            <div class="tooled__fields">{items}</div>
        </section>
    }
}

/// A control for a value of a kind, writing to its slot. `label` names it when no `<label>` does (a
/// table's cell).
fn input(
    editor: Editor,
    field: &'static FieldDef,
    slot: Slot,
    value: Option<&Js>,
    id: String,
    label: Option<String>,
    hint: Option<String>,
) -> AnyView {
    let text = || json::text(value).unwrap_or_default().to_owned();
    match field.kind {
        FieldKind::Text => view! {
            <input
                id=id
                aria-label=label
                aria-describedby=hint
                prop:value=text()
                on:input=move |event| editor.put(slot, Js::String(event_target_value(&event)))
            />
        }
        .into_any(),
        FieldKind::LongText => view! {
            <textarea
                id=id
                rows=if label.is_some() { "2" } else { "3" }
                aria-label=label
                aria-describedby=hint
                prop:value=text()
                on:input=move |event| editor.put(slot, Js::String(event_target_value(&event)))
            ></textarea>
        }
        .into_any(),
        FieldKind::Date => view! {
            <input
                id=id
                type="date"
                aria-label=label
                aria-describedby=hint
                prop:value=text()
                on:input=move |event| editor.put(slot, Js::String(event_target_value(&event)))
            />
        }
        .into_any(),
        FieldKind::Number => {
            // Not a number at all, or a number the field does not take (a rating of 11).
            let invalid = RwSignal::new(false);
            let out_of_range = RwSignal::new(field.is_invalid(&editor.holder(slot)));
            let error_id = format!("{id}-error");
            let described = move || {
                let mut ids: Vec<String> = hint.iter().cloned().collect();
                if invalid.get() || out_of_range.get() {
                    ids.push(error_id.clone());
                }
                (!ids.is_empty()).then(|| ids.join(" "))
            };
            let error_shown = format!("{id}-error");
            view! {
                <input
                    id=id
                    inputmode="decimal"
                    class="tooled__number"
                    aria-label=label
                    aria-describedby=described
                    aria-invalid=move || (invalid.get() || out_of_range.get()).then_some("true")
                    prop:value=number_text(value, editor.app)
                    on:input=move |event| {
                        let typed = event_target_value(&event);
                        let trimmed = typed.trim();
                        if trimmed.is_empty() {
                            invalid.set(false);
                            editor.put(slot, Js::Null);
                        } else if let Some(x) = parse_number(trimmed, editor.app.regional.get_untracked().decimal).filter(|x| x.is_finite()) {
                            invalid.set(false);
                            editor.put(slot, Js::Number(x));
                        } else {
                            invalid.set(true);
                        }
                        out_of_range.set(!invalid.get_untracked() && field.is_invalid(&editor.holder(slot)));
                    }
                />
                {move || {
                    let words = if invalid.get() {
                        Some(words::notNumber)
                    } else if out_of_range.get() {
                        Some(words::outOfRange)
                    } else {
                        None
                    };
                    words.map(|words| view! { <span id=error_shown.clone() class="field__hint tooled__error">{editor.t(words)}</span> })
                }}
            }
            .into_any()
        }
        FieldKind::Choice(options) => {
            let chosen = RwSignal::new(text());
            let items = options
                .iter()
                .map(|(value, words)| {
                    let value: &'static str = value;
                    let words = *words;
                    view! { <option value=value prop:selected=move || chosen.with(|chosen| chosen == value)>{move || say(words, editor.lang())}</option> }
                })
                .collect_view();
            view! {
                <select
                    id=id
                    aria-label=label
                    aria-describedby=hint
                    on:change=move |event| {
                        let value = event_target_value(&event);
                        chosen.set(value.clone());
                        editor.put(slot, Js::String(value));
                    }
                >
                    <option value="" prop:selected=move || chosen.with(String::is_empty)>{editor.t(words::choose)}</option>
                    {items}
                </select>
            }
            .into_any()
        }
        FieldKind::Check => view! {
            <input
                id=id
                type="checkbox"
                aria-label=label
                aria-describedby=hint
                prop:checked=matches!(value, Some(Js::Bool(true)))
                on:change=move |event| editor.put(slot, Js::Bool(event_target_checked(&event)))
            />
        }
        .into_any(),
        FieldKind::Computed(_) => view! {
            <output id=id class="tooled__computed" aria-label=label aria-describedby=hint>
                {move || {
                    editor.version.track();
                    let Slot::Cell { table, row, column } = slot else { return shown(None, editor) };
                    let value = editor
                        .with_data(|data| json::array(data.get(table)).and_then(|rows| rows.get(row)).and_then(|item| computed(&field.kind, item, data)))
                        .flatten();
                    // A code reads as its words: "High", not 3.
                    match value.and_then(|x| field.code_words(x).or_else(|| crate::phases::coded(editor.def.kind, column, x))) {
                        Some(words) => say(words, editor.lang()).to_owned(),
                        None => shown(value, editor),
                    }
                }}
            </output>
        }
        .into_any(),
    }
}

/// The longest hint shown as a line under its column's name; a longer one opens from there.
const LONG_HINT: usize = 80;

/// What opens a long column hint.
const COLUMN_HINT: Words = Words::new("What it means", "Qué significa");

/// The id of a table column's hint.
fn hint_id(editor: Editor, table: &TableDef, column: &FieldDef) -> String {
    editor.id(&[table.key, "hint", column.key])
}

fn table_view(editor: Editor, table: &'static TableDef) -> impl IntoView {
    let heading_id = editor.id(&[table.key]);
    let add_id = editor.id(&[table.key, "add"]);
    let row_count = move || {
        editor.structure.track();
        editor.with_data(|data| json::array(data.get(table.key)).map_or(0, <[Js]>::len)).unwrap_or(0)
    };
    // A column's hint sits under its name, where it shows on any screen, and describes each of its
    // cells to a screen reader.
    let headers = table
        .columns
        .iter()
        .map(|column| {
            let hint = column.hint.map(|hint| {
                let line =
                    view! { <span id=hint_id(editor, table, column) class="tooled__colhint">{move || say(hint, editor.lang())}</span> };
                // A long hint (a rating scale) opens under its name, so the header stays short; the
                // cells are described by it all the same.
                if hint.en.chars().count().max(hint.es.chars().count()) > LONG_HINT {
                    view! {
                        <details class="tooled__colmore">
                            <summary>{move || say(COLUMN_HINT, editor.lang())}</summary>
                            {line}
                        </details>
                    }
                    .into_any()
                } else {
                    line.into_any()
                }
            });
            view! {
                <th scope="col">
                    <span class="tooled__colname">{move || say(column.label, editor.lang())}</span>
                    {hint}
                </th>
            }
        })
        .collect_view();
    let add = {
        let add_id = add_id.clone();
        move |_: leptos::ev::MouseEvent| {
            let at = row_count();
            editor.rows(table.key, |rows| rows.push(empty_row(table)));
            let first = table.columns.iter().find(|column| !matches!(column.kind, FieldKind::Computed(_)));
            focus_later(first.map_or_else(|| add_id.clone(), |column| editor.id(&[table.key, &at.to_string(), column.key])));
        }
    };
    let totals = (!table.totals.is_empty()).then(|| {
        let items = table
            .totals
            .iter()
            .map(|(label, compute)| {
                let compute = *compute;
                let label = *label;
                view! {
                    <div class="tooled__total">
                        <dt>{move || say(label, editor.lang())}</dt>
                        <dd>
                            {move || {
                                editor.version.track();
                                shown(editor.with_data(|data| compute(data, data)).flatten().filter(|x| x.is_finite()), editor)
                            }}
                        </dd>
                    </div>
                }
            })
            .collect_view();
        view! {
            <dl class="tooled__totals" aria-label=move || translate(&words::totals, editor.lang(), &[("table", say(table.label, editor.lang()))])>
                {items}
            </dl>
        }
    });
    let full = move || row_count() >= MAX_ROWS;
    let (section_label, table_label) = (heading_id.clone(), heading_id.clone());
    view! {
        <section class="tooled__section" aria-labelledby=section_label>
            <h3 id=heading_id class="tooled__heading">{move || say(table.label, editor.lang())}</h3>
            <div class="tooled__scroll">
                <table class="tooled__table" aria-labelledby=table_label>
                    <thead>
                        <tr>
                            <th scope="col" class="tooled__n">{editor.t(words::rowNumber)}</th>
                            {headers}
                            <th scope="col" class="tooled__actions-head">
                                <span class="sr-only">{editor.t(words::rowActions)}</span>
                            </th>
                        </tr>
                    </thead>
                    <tbody>{move || rows_view(editor, table)}</tbody>
                </table>
            </div>
            {move || (row_count() == 0).then(|| view! { <p class="field__hint">{editor.t(words::noRows)}</p> })}
            <button type="button" id=add_id class="button tooled__add" disabled=full on:click=add>
                {editor.t(words::addRow)}
            </button>
            {totals}
        </section>
    }
}

/// A table's rows, drawn again whenever rows are added, removed or moved (not as cells are typed in).
fn rows_view(editor: Editor, table: &'static TableDef) -> impl IntoView {
    editor.structure.track();
    let rows: Vec<Js> = editor.with_data(|data| json::array(data.get(table.key)).unwrap_or_default().to_vec()).unwrap_or_default();
    let count = rows.len();
    rows.into_iter()
        .enumerate()
        .map(|(row, item)| {
            let n = (row + 1).to_string();
            let cells = table
                .columns
                .iter()
                .map(|column| {
                    let id = editor.id(&[table.key, &row.to_string(), column.key]);
                    let label = translate(
                        &words::cell,
                        editor.app.lang.get_untracked(),
                        &[("column", say(column.label, editor.app.lang.get_untracked())), ("n", &n)],
                    );
                    let slot = Slot::Cell { table: table.key, row, column: column.key };
                    let hint = column.hint.map(|_| hint_id(editor, table, column));
                    view! { <td>{input(editor, column, slot, item.get(column.key), id, Some(label), hint)}</td> }
                })
                .collect_view();
            let [up_id, down_id, remove_id] = ["up", "down", "remove"].map(|action| editor.id(&[table.key, &row.to_string(), action]));
            let action_label = move |words: Localized| {
                let n = n.clone();
                move || translate(&words, editor.lang(), &[("n", &n)])
            };
            let moved = move |to: usize, action: &'static str| {
                editor.rows(table.key, |rows| rows.swap(row, to));
                focus_later(editor.id(&[table.key, &to.to_string(), action]));
            };
            let removed = move || {
                editor.rows(table.key, |rows| {
                    rows.remove(row);
                });
                let next = if count > 1 {
                    editor.id(&[table.key, &row.min(count - 2).to_string(), "remove"])
                } else {
                    editor.id(&[table.key, "add"])
                };
                focus_later(next);
            };
            view! {
                <tr>
                    <th scope="row" class="tooled__n">{(row + 1).to_string()}</th>
                    {cells}
                    <td class="tooled__actions">
                        <button
                            type="button"
                            id=up_id
                            class="tooled__action"
                            aria-label=action_label(words::moveUp)
                            title=action_label(words::moveUp)
                            disabled=row == 0
                            on:click=move |_| moved(row - 1, "up")
                        >
                            "↑"
                        </button>
                        <button
                            type="button"
                            id=down_id
                            class="tooled__action"
                            aria-label=action_label(words::moveDown)
                            title=action_label(words::moveDown)
                            disabled=row + 1 == count
                            on:click=move |_| moved(row + 1, "down")
                        >
                            "↓"
                        </button>
                        <button
                            type="button"
                            id=remove_id
                            class="tooled__action tooled__action--remove"
                            aria-label=action_label(words::removeRow)
                            title=action_label(words::removeRow)
                            on:click=move |_| removed()
                        >
                            "×"
                        </button>
                    </td>
                </tr>
            }
        })
        .collect_view()
}
