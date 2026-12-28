//! The File menu's dialogs, translations of v1's `src/files/ProjectDialogs.tsx` (File › Project
//! details, and the question before work is replaced) and `src/files/ImportDialog.tsx` (how to read
//! a data file, with a preview).

use std::rc::Rc;

use leptos::prelude::*;
use statlab_data::delimited::parse_delimited;
use statlab_data::files::detect::{decimal_unsettled, delimiter_decimal, detect_delimiter, detect_text_regional};
use statlab_data::files::import_data::{ImportMode, ImportOptions, count_data, import_rows, suggest_header};
use statlab_data::files::xlsx::{WorkbookSheet, XLSX_FORMATS};
use statlab_data::format::{column_label, display_value};
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{ColumnType, empty_worksheet, row_count};
use statlab_report::i18n::{Localized, strings as ui};

use super::app::{App, MAX_AUTHOR, has_data, info_text, localized};
use super::dialog::{Content, show};
use super::tools::shows;

/// File › Project details: the title and description the report starts with, and the user's name.
pub(crate) fn details(app: App) {
    let owner = app.new_owner();
    let (info, author) = (app.output.with_untracked(|output| output.info.clone()), app.author.get_untracked());
    let id = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("details{}", shell.next_id)
    });
    let (title, description, name) =
        owner.with(|| (RwSignal::new(info_text(&info, "title")), RwSignal::new(info_text(&info, "description")), RwSignal::new(author)));
    let save = move || {
        app.close("details");
        app.set_author(&name.get_untracked());
        let (next_title, next_description) = (title.get_untracked().trim().to_owned(), description.get_untracked().trim().to_owned());
        let same = app.output.with_untracked(|output| {
            info_text(&output.info, "title") == next_title && info_text(&output.info, "description") == next_description
        });
        if !same {
            app.set_info(next_title, next_description);
            app.message(localized(&ui::logDetailsTitle), &ui::logDetails, &[], "info", true);
        }
    };
    let form_id = format!("{id}-form");
    let field = move |key: &str, label: Localized, hint: Localized, control: Box<dyn FnOnce(String, String) -> AnyView>| {
        let (control_id, hint_id) = (format!("{id}-{key}"), format!("{id}-{key}-hint"));
        view! {
            <div class="field ">
                <label for=control_id.clone() class="field__label">{app.t(label)}</label>
                {control(control_id, hint_id.clone())}
                <span id=hint_id class="field__hint">{app.t(hint)}</span>
            </div>
        }
        .into_any()
    };
    let body = {
        let form_id = form_id.clone();
        Box::new(move || {
            view! {
                <form id=form_id class="details__form" on:submit=move |event| {
                    event.prevent_default();
                    save();
                }>
                    {field("title", ui::detailsProjectTitle, ui::detailsProjectTitleHint, Box::new(move |id, hint| view! {
                        <input id=id aria-describedby=hint maxlength="200" use:shows=move || title.get() on:input=move |event| title.set(event_target_value(&event)) />
                    }.into_any()))}
                    {field("description", ui::detailsDescription, ui::detailsDescriptionHint, Box::new(move |id, hint| view! {
                        <textarea id=id aria-describedby=hint rows="4" maxlength="20000" use:shows=move || description.get() on:input=move |event| description.set(event_target_value(&event))></textarea>
                    }.into_any()))}
                    {field("author", ui::detailsAuthor, ui::detailsAuthorHint, Box::new(move |id, hint| view! {
                        <input id=id aria-describedby=hint maxlength=MAX_AUTHOR.to_string() autocomplete="name" use:shows=move || name.get() on:input=move |event| name.set(event_target_value(&event)) />
                    }.into_any()))}
                </form>
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let footer = Box::new(move || {
        view! {
            <button type="button" class="button" on:click=move |_| app.close("details")>{app.t(ui::detailsCancel)}</button>
            <button type="submit" form=form_id class="button button--primary">{app.t(ui::detailsSave)}</button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "details",
        owner,
        Content {
            title: Box::new(move || app.t(ui::detailsTitle)().to_owned()),
            class: "details",
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("details")),
        },
    );
}

/// The question before opening a project or starting a new one (v1's `UnsavedPrompt`).
pub(crate) struct Unsaved {
    /// Opening a project, rather than starting a new one.
    pub opening: bool,
    pub name: String,
    pub save: Box<dyn Fn()>,
    pub discard: Box<dyn Fn()>,
}

/// Save the work in progress, drop it, or stay.
pub(crate) fn unsaved(app: App, prompt: Unsaved) {
    let Unsaved { opening, name, save, discard } = prompt;
    let (save, discard) = (Rc::new(save), Rc::new(discard));
    let words = if opening { ui::unsavedOpen } else { ui::unsavedNew };
    let body = Box::new(move || {
        view! { <p class="unsaved__text">{move || { app.lang.track(); app.say(&words, &[("name", &name)]) }}</p> }.into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    let footer = Box::new(move || {
        view! {
            <button type="button" class="button" on:click=move |_| app.close("unsaved")>{app.t(ui::unsavedCancel)}</button>
            <button type="button" class="button" on:click=move |_| { app.close("unsaved"); discard(); }>{app.t(ui::unsavedDiscard)}</button>
            <button type="button" class="button button--primary" on:click=move |_| { app.close("unsaved"); save(); }>{app.t(ui::unsavedSave)}</button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "unsaved",
        app.new_owner(),
        Content {
            title: Box::new(move || app.t(ui::unsavedTitle)().to_owned()),
            class: "unsaved",
            focus_field: false,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("unsaved")),
        },
    );
}

/// A data file to import: delimited text, or an Excel workbook's sheets.
pub(crate) enum ImportSource {
    Text { name: String, text: String },
    Workbook { name: String, sheets: Vec<WorkbookSheet> },
}

impl ImportSource {
    fn name(&self) -> &str {
        match self {
            ImportSource::Text { name, .. } | ImportSource::Workbook { name, .. } => name,
        }
    }

    /// The file's rows for a delimiter (text files) or sheet (workbooks).
    fn rows(&self, delimiter: u8, sheet: usize) -> Vec<Vec<String>> {
        match self {
            ImportSource::Text { text, .. } => parse_delimited(text, delimiter, true),
            ImportSource::Workbook { sheets, .. } => sheets.get(sheet).map(|sheet| sheet.rows.clone()).unwrap_or_default(),
        }
    }
}

const PREVIEW_ROWS: usize = 10;
const DELIMITER_LABELS: [(u8, &str, Localized); 4] =
    [(b',', ",", ui::delimiterComma), (b';', ";", ui::delimiterSemicolon), (b'\t', "\t", ui::delimiterTab), (b'|', "|", ui::delimiterPipe)];
pub(crate) const DATE_LABELS: [(DateOrder, &str, Localized); 3] =
    [(DateOrder::Dmy, "dmy", ui::dateDmy), (DateOrder::Mdy, "mdy", ui::dateMdy), (DateOrder::Ymd, "ymd", ui::dateYmd)];

/// Layout and formats detected for a set of rows, the dialog's starting choices.
fn detected(rows: &[Vec<String>], regional: Regional, is_text: bool, delimiter: u8) -> (Regional, bool) {
    let formats = if is_text { detect_text_regional(rows, regional, delimiter) } else { XLSX_FORMATS };
    (formats, suggest_header(rows, formats))
}

/// Preview a data file and confirm how to read it. It starts from what the file itself suggests
/// (delimiter, decimal separator, date order, header row); every choice can be changed and the
/// preview follows.
pub(crate) fn import(app: App, source: ImportSource) {
    let owner = app.new_owner();
    let regional = app.regional.get_untracked();
    let worksheet_has_data = has_data(app);
    let id = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("import{}", shell.next_id)
    });
    let is_text = matches!(source, ImportSource::Text { .. });
    let name = source.name().to_owned();
    let sheets: Vec<String> = match &source {
        ImportSource::Workbook { sheets, .. } => sheets.iter().map(|sheet| sheet.name.clone()).collect(),
        ImportSource::Text { .. } => Vec::new(),
    };
    let text_columns_of = {
        let columns: Vec<Vec<usize>> = match &source {
            ImportSource::Workbook { sheets, .. } => sheets.iter().map(|sheet| sheet.text_columns.clone()).collect(),
            ImportSource::Text { .. } => Vec::new(),
        };
        move |sheet: usize| columns.get(sheet).cloned().unwrap_or_default()
    };
    let start_delimiter = match &source {
        ImportSource::Text { text, .. } => detect_delimiter(text, regional.decimal),
        ImportSource::Workbook { .. } => b',',
    };
    let source = Rc::new(source);
    let (delimiter, sheet, rows, choices, mode) = owner.with(|| {
        let rows = source.rows(start_delimiter, 0);
        let choices = detected(&rows, regional, is_text, start_delimiter);
        (
            RwSignal::new(start_delimiter),
            RwSignal::new(0usize),
            StoredValue::new_local(Rc::new(rows)),
            RwSignal::new(choices),
            RwSignal::new(ImportMode::Replace),
        )
    });
    // `rows` changes only with the layout, which re-detects the choices, so it needs no signal.
    let layout = owner.with(|| RwSignal::new(0u32));
    let change_layout = {
        let source = Rc::clone(&source);
        move |next_delimiter: u8, next_sheet: usize| {
            delimiter.set(next_delimiter);
            sheet.set(next_sheet);
            let next = source.rows(next_delimiter, next_sheet);
            choices.set(detected(&next, regional, is_text, next_delimiter));
            rows.set_value(Rc::new(next));
            layout.update(|n| *n += 1);
        }
    };
    let (options, counted, empty, preview) = owner.with(|| {
        let options = Memo::new(move |_| {
            let ((formats, header), mode) = (choices.get(), mode.get());
            ImportOptions {
                header,
                decimal: formats.decimal,
                date_order: formats.date_order,
                mode,
                text_columns: text_columns_of(sheet.get()),
            }
        });
        let counted = Memo::new(move |_| {
            layout.track();
            let header = choices.with(|(_, header)| *header);
            rows.with_value(|rows| count_data(rows, header))
        });
        // A header alone still makes named columns; with no header there must be data.
        let empty = Memo::new(move |_| {
            let (data_rows, columns) = counted.get();
            columns == 0 || (data_rows == 0 && !choices.with(|(_, header)| *header))
        });
        let preview = Memo::new(move |_| {
            layout.track();
            let mut options = options.get();
            options.mode = ImportMode::Replace;
            let take = PREVIEW_ROWS + usize::from(options.header);
            rows.with_value(|rows| import_rows(&empty_worksheet(), &rows[..take.min(rows.len())], &options).worksheet)
        });
        (options, counted, empty, preview)
    });
    let accept = move || {
        if empty.get_untracked() {
            return;
        }
        app.close("import");
        let options = options.get_untracked();
        let name = source.name().to_owned();
        rows.with_value(|rows| super::project::apply_import(app, &name, rows, &options));
    };
    let preview_id = format!("{id}-preview");
    let mode_name = format!("{id}-mode");
    let body = {
        let change_layout = change_layout.clone();
        let change_sheet = change_layout.clone();
        Box::new(move || {
            let sheet_choice = (sheets.len() > 1).then(|| {
                let options = sheets
                    .iter()
                    .enumerate()
                    .map(|(index, name)| view! { <option value=index.to_string() prop:selected=move || sheet.get() == index>{name.clone()}</option> })
                    .collect_view();
                view! {
                    <label class="field">
                        <span class="field__label">{app.t(ui::importSheet)}</span>
                        <select on:change=move |event| change_sheet(delimiter.get_untracked(), event_target_value(&event).parse().unwrap_or(0))>{options}</select>
                    </label>
                }
            });
            // No number settles the decimal separator and the delimiter does not either: the
            // choice is the computer's language, which reads 1,234 a thousand times off if wrong.
            let guess = move || {
                layout.track();
                let unsettled =
                    rows.with_value(|rows| delimiter_decimal(rows, delimiter.get_untracked()).is_none() && decimal_unsettled(rows));
                unsettled.then(|| view! { <p class="field__hint" role="note">{app.t(ui::importDecimalGuess)}</p> })
            };
            let text_choices = is_text.then(|| {
                let delimiters = DELIMITER_LABELS
                    .iter()
                    .map(|&(value, text, label)| view! { <option value=text prop:selected=move || delimiter.get() == value>{app.t(label)}</option> })
                    .collect_view();
                let dates = DATE_LABELS
                    .iter()
                    .map(|&(order, text, label)| view! { <option value=text prop:selected=move || choices.with(|(formats, _)| formats.date_order == order)>{app.t(label)}</option> })
                    .collect_view();
                view! {
                    <label class="field">
                        <span class="field__label">{app.t(ui::importDelimiter)}</span>
                        <select on:change=move |event| {
                            let chosen = event_target_value(&event);
                            if let Some(&(value, ..)) = DELIMITER_LABELS.iter().find(|(_, text, _)| *text == chosen) {
                                change_layout(value, sheet.get_untracked());
                            }
                        }>{delimiters}</select>
                    </label>
                    <label class="field">
                        <span class="field__label">{app.t(ui::importDecimal)}</span>
                        <select on:change=move |event| {
                            let decimal = if event_target_value(&event) == "," { Decimal::Comma } else { Decimal::Point };
                            choices.update(|(formats, _)| formats.decimal = decimal);
                        }>
                            <option value="." prop:selected=move || choices.with(|(formats, _)| formats.decimal == Decimal::Point)>{app.t(ui::decimalPoint)}</option>
                            <option value="," prop:selected=move || choices.with(|(formats, _)| formats.decimal == Decimal::Comma)>{app.t(ui::decimalComma)}</option>
                        </select>
                    </label>
                    {guess}
                    <label class="field">
                        <span class="field__label">{app.t(ui::importDates)}</span>
                        <select on:change=move |event| {
                            let chosen = event_target_value(&event);
                            if let Some(&(order, ..)) = DATE_LABELS.iter().find(|(_, text, _)| *text == chosen) {
                                choices.update(|(formats, _)| formats.date_order = order);
                            }
                        }>{dates}</select>
                    </label>
                }
            });
            let where_to = worksheet_has_data.then(|| {
                let (replace_name, append_name) = (mode_name.clone(), mode_name.clone());
                view! {
                    <fieldset class="field field--radios">
                        <legend class="field__label">{app.t(ui::importWhere)}</legend>
                        <label>
                            <input type="radio" name=replace_name prop:checked=move || mode.get() == ImportMode::Replace on:change=move |_| mode.set(ImportMode::Replace) />
                            {app.t(ui::importReplace)}
                        </label>
                        <label>
                            <input type="radio" name=append_name prop:checked=move || mode.get() == ImportMode::Append on:change=move |_| mode.set(ImportMode::Append) />
                            {app.t(ui::importAppend)}
                        </label>
                    </fieldset>
                }
            });
            let table = move || {
                if empty.get() {
                    return None;
                }
                let preview_id = preview_id.clone();
                let labelled = preview_id.clone();
                let regional = app.regional.get();
                Some(preview.with(|preview| {
                    let shown = PREVIEW_ROWS.min(row_count(preview));
                    let labels = preview
                        .columns
                        .iter()
                        .enumerate()
                        .map(|(c, column)| view! { <th scope="col" class="preview__label">{column_label(c, Some(column))}</th> })
                        .collect_view();
                    let names = preview
                        .columns
                        .iter()
                        .map(|column| view! { <th scope="col" class="preview__name">{column.name.clone()}</th> })
                        .collect_view();
                    let body = (0..shown)
                        .map(|r| {
                            let cells = preview
                                .columns
                                .iter()
                                .map(|column| {
                                    let text =
                                        column.values.get(r).map(|value| display_value(value, column.kind, regional)).unwrap_or_default();
                                    let class = if column.kind == ColumnType::Text { "" } else { "preview__num" };
                                    view! { <td class=class>{text}</td> }
                                })
                                .collect_view();
                            view! { <tr><th scope="row" class="preview__row">{(r + 1).to_string()}</th>{cells}</tr> }
                        })
                        .collect_view();
                    let caption = app.say(&ui::importPreview, &[("count", &shown.to_string())]);
                    view! {
                        <div class="import__preview" tabindex="0" role="region" aria-labelledby=labelled>
                            <table class="preview">
                                <caption id=preview_id>{caption}</caption>
                                <thead>
                                    <tr><td></td>{labels}</tr>
                                    <tr><td></td>{names}</tr>
                                </thead>
                                <tbody>{body}</tbody>
                            </table>
                        </div>
                    }
                }))
            };
            view! {
                <div class="import__options">
                    {sheet_choice}
                    {text_choices}
                    <label class="field field--check">
                        <input type="checkbox" prop:checked=move || choices.with(|(_, header)| *header) on:change=move |event| choices.update(|(_, header)| *header = event_target_checked(&event)) />
                        <span>{app.t(ui::importHeader)}</span>
                    </label>
                    {where_to}
                </div>
                {table}
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let footer = Box::new(move || {
        let summary = move || {
            app.lang.track();
            if empty.get() {
                return app.say(&ui::importEmpty, &[]);
            }
            let (data_rows, columns) = counted.get();
            app.say(&ui::importSummary, &[("rows", &app.count(data_rows as f64)), ("columns", &app.count(columns as f64))])
        };
        view! {
            <span class="dialog__summary">{summary}</span>
            <button type="button" class="button" on:click=move |_| app.close("import")>{app.t(ui::cancel)}</button>
            <button type="button" class="button button--primary" disabled=move || empty.get() on:click=move |_| accept()>{app.t(ui::importButton)}</button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "import",
        owner,
        Content {
            title: Box::new(move || format!("{}: {name}", app.t(ui::importTitle)())),
            class: "dialog--wide",
            focus_field: false,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("import")),
        },
    );
}
