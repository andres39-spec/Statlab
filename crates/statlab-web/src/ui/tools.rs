//! The Data and Calc dialogs' frame and fields, a translation of v1's `src/tools/ToolDialog.tsx`,
//! `ToolHost.tsx` and `columns.ts`: a form in a dialog, where Enter submits and the footer has the
//! links to learn about the tool, then Cancel and OK. The dialogs themselves are `data_tools.rs`
//! and `calc_tools.rs`.
//!
//! Until R10e moves the worksheet's state into Rust, the page keeps it: a dialog reads the page's
//! worksheet when it opens (`sheet.rs`), and hands the page its change as a function of the
//! worksheet, with the line to log, through the page's `apply(change, log)`; `report(log)` logs a
//! result that leaves the worksheet as it is.

use std::any::Any;
use std::rc::Rc;

use js_sys::Function;
use leptos::prelude::*;
use statlab_data::format::column_label;
use statlab_data::formula::{FormulaError, FormulaErrorCode};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet, used_column_count};
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use wasm_bindgen::prelude::*;

use super::sheet::JsSheet;
use super::{code, dialog, get, object};

/// The page's functions a dialog calls.
struct Handlers {
    apply: Function,
    report: Function,
    close: Function,
    learn_link: Function,
    formula_link: Function,
    /// The Stat and Graph dialogs': runs the analysis with the settings given as JSON.
    run: Function,
}

impl Handlers {
    fn read(handlers: &JsValue) -> Handlers {
        let function = |name: &str| get(handlers, name).dyn_into::<Function>().unwrap_or_else(|_| Function::new_no_args(""));
        Handlers {
            apply: function("apply"),
            report: function("report"),
            close: function("close"),
            learn_link: function("learnLink"),
            formula_link: function("formulaLink"),
            run: function("run"),
        }
    }
}

/// A line for the Output pane, kept in both languages (v1's `LogText`): a text with its
/// placeholders' values, or one already filled in each language.
pub(crate) enum LogText {
    Text(Localized, Vec<(&'static str, String)>),
    Filled(String, String),
}

impl LogText {
    fn object(&self) -> JsValue {
        match self {
            LogText::Text(text, vars) => {
                let vars: Vec<(&str, JsValue)> = vars.iter().map(|(name, value)| (*name, JsValue::from_str(value))).collect();
                object(&[("text", object(&[("en", text.en.into()), ("es", text.es.into())])), ("vars", object(&vars))])
            }
            LogText::Filled(en, es) => object(&[("text", object(&[("en", en.as_str().into()), ("es", es.as_str().into())]))]),
        }
    }
}

/// What every Data and Calc dialog works with (v1's `ToolProps`).
#[derive(Clone, Copy)]
pub(crate) struct Tool {
    pub lang: RwSignal<Lang>,
    pub regional: Regional,
    /// The worksheet's columns the selection covered when the tool opened, to start from.
    pub left: usize,
    pub right: usize,
    sheet: StoredValue<Rc<JsSheet>, LocalStorage>,
    handlers: StoredValue<Handlers, LocalStorage>,
    id: StoredValue<&'static str>,
    serial: StoredValue<(String, u32)>,
    /// The changes handed to the page, kept until the dialog closes: the page may call one again
    /// after `apply` returns (v1's tests do).
    changes: StoredValue<Vec<Change>, LocalStorage>,
}

/// A change of the worksheet as the page calls it: v1's worksheet in, the changed one out.
type Change = Closure<dyn Fn(JsValue) -> JsValue>;

impl Tool {
    pub fn worksheet(self) -> Rc<JsSheet> {
        self.sheet.get_value()
    }

    /// v1's `t(text)`, following the language.
    pub fn t(self, text: Localized) -> impl Fn() -> &'static str + Copy + Send + Sync + 'static {
        let lang = self.lang;
        move || text.get(lang.get())
    }

    /// v1's `t(text, vars)`, in the language now (tracked inside a reactive closure).
    pub fn say(self, text: Localized, vars: &[(&str, &str)]) -> String {
        translate(&text, self.lang.get(), vars)
    }

    /// `new Intl.NumberFormat(lang).format(n)`.
    pub fn count(self, n: f64) -> String {
        count_in(n, self.lang.get())
    }

    /// An id unique to this dialog, for labels and hints.
    pub fn field_id(self) -> String {
        self.serial
            .try_update_value(|(base, serial)| {
                *serial += 1;
                format!("{base}-{serial}")
            })
            .unwrap_or_default()
    }

    /// Columns that hold data or a name (`usedColumns`).
    pub fn used_columns(self) -> Vec<usize> {
        (0..used_column_count(&self.worksheet().worksheet)).collect()
    }

    /// "C2-T Line": the label, then the name if there is one (`columnTitle`).
    pub fn column_title(self, index: usize) -> String {
        column_title(&self.worksheet().worksheet, index)
    }

    /// Apply the change as one undo step and log it. The page calls `change` with its worksheet
    /// at once, before `apply` returns.
    pub fn apply(self, change: impl Fn(&Worksheet) -> Worksheet + 'static, log: LogText) {
        let sheet = self.worksheet();
        let change = Closure::<dyn Fn(JsValue) -> JsValue>::new(move |worksheet: JsValue| {
            let input = if worksheet == sheet.object { sheet.clone() } else { Rc::new(JsSheet::read(&worksheet)) };
            input.write(&change(&input.worksheet))
        });
        let function: JsValue = change.as_ref().clone();
        self.changes.update_value(|changes| changes.push(change));
        self.handlers.with_value(|handlers| _ = handlers.apply.call2(&JsValue::NULL, &function, &log.object()));
    }

    /// Log a result that leaves the worksheet as it is.
    pub fn report(self, log: LogText) {
        self.handlers.with_value(|handlers| _ = handlers.report.call1(&JsValue::NULL, &log.object()));
    }

    /// Runs the analysis with these settings, in v1's shapes (`onRun(analysisRun(id, worksheet,
    /// settings, regional))`): the page builds the run from them until R10e.
    pub fn run(self, settings: serde_json::Value) {
        let text = JsValue::from_str(&settings.to_string());
        self.handlers.with_value(|handlers| _ = handlers.run.call1(&JsValue::NULL, &text));
    }

    fn close(self) {
        self.handlers.with_value(|handlers| _ = handlers.close.call0(&JsValue::NULL));
    }

    /// The tool's Learn article (`learnLink`): its address and title.
    fn learn_link(self, lang: Lang) -> Option<(String, String)> {
        self.handlers.with_value(|handlers| {
            let link =
                handlers.learn_link.call2(&JsValue::NULL, &JsValue::from_str(self.id.get_value()), &JsValue::from_str(code(lang))).ok()?;
            Some((get(&link, "path").as_string()?, get(&link, "title").as_string().unwrap_or_default()))
        })
    }

    /// The tool's formulas page (`formulaLink`).
    fn formula_link(self, lang: Lang) -> Option<String> {
        self.handlers.with_value(|handlers| {
            handlers
                .formula_link
                .call2(&JsValue::NULL, &JsValue::from_str(self.id.get_value()), &JsValue::from_str(code(lang)))
                .ok()?
                .as_string()
        })
    }
}

pub(crate) fn count_in(n: f64, lang: Lang) -> String {
    let locales = js_sys::Array::of1(&JsValue::from_str(code(lang)));
    let format = js_sys::Intl::NumberFormat::new(&locales, &js_sys::Object::new()).format();
    format.call1(&JsValue::NULL, &JsValue::from_f64(n)).ok().and_then(|text| text.as_string()).unwrap_or_default()
}

pub(crate) fn column_title(worksheet: &Worksheet, index: usize) -> String {
    let column = worksheet.columns.get(index);
    let label = column_label(index, column);
    match column {
        Some(column) if !column.name.is_empty() => format!("{label} {}", column.name),
        _ => label,
    }
}

/// The kinds of data a column holds, in the order the dialogs list them (`TYPE_LABELS`).
pub(crate) const TYPE_LABELS: [(ColumnType, &str, Localized); 3] =
    [(ColumnType::Numeric, "numeric", ui::typeNumeric), (ColumnType::Text, "text", ui::typeText), (ColumnType::Date, "date", ui::typeDate)];

/// "Numbers", "Text" or "Dates and times" (`typeLabel`).
pub(crate) fn type_label(kind: ColumnType) -> Localized {
    TYPE_LABELS.iter().find(|(each, ..)| *each == kind).map_or(ui::typeText, |(.., text)| *text)
}

/// The same, to use inside a sentence (`typeName`): `toLowerCase`, which leaves the words of both
/// languages as `to_lowercase` does.
pub(crate) fn type_name(kind: ColumnType, lang: Lang) -> String {
    type_label(kind).get(lang).to_lowercase()
}

/// A formula error in words, with where it is (`formulaMessage`): "There is no column named
/// “Diametr”. (at character 1)"
pub(crate) fn formula_message(error: &FormulaError, lang: Lang) -> String {
    use FormulaErrorCode as Code;
    let text = match error.code {
        Code::Empty => ui::formulaEmpty,
        Code::Unexpected => ui::formulaUnexpected,
        Code::UnexpectedEnd => ui::formulaUnexpectedEnd,
        Code::Unclosed => ui::formulaUnclosed,
        Code::UnterminatedText => ui::formulaUnterminated,
        Code::UnknownColumn => ui::formulaUnknownColumn,
        Code::UnknownFunction => ui::formulaUnknownFunction,
        Code::Arguments => ui::formulaArguments,
        Code::NeedsNumbers => ui::formulaNeedsNumbers,
        Code::NeedsText => ui::formulaNeedsText,
        Code::NeedsDates => ui::formulaNeedsDates,
        Code::CannotCompare => ui::formulaCannotCompare,
        Code::IfTypes => ui::formulaIfTypes,
        Code::ReservedName => ui::formulaReservedName,
        Code::UnknownName => ui::formulaUnknownName,
    };
    let message = translate(&text, lang, &[("detail", error.detail.as_deref().unwrap_or_default())]);
    if error.code == Code::Empty {
        return message;
    }
    let position = (error.position + 1).to_string();
    translate(&ui::previewAt, lang, &[("message", &message), ("position", &position)])
}

/// A dialog's form: what `ToolDialog` takes.
pub(crate) struct Form {
    pub wide: bool,
    pub can_submit: Signal<bool>,
    pub submit: Rc<dyn Fn()>,
    /// The submit button's words, when OK would not say what it does.
    pub submit_label: Option<Localized>,
    pub body: Box<dyn FnOnce() -> AnyView>,
}

/// `use:shows=move || text`: a text field shows `text`, written only when it differs from what the field
/// holds, as React writes a controlled field's value. Leptos's `prop:value` writes it again even when it is
/// the same, which can come between a key and the text it types, and moves the caret to the end.
pub(crate) fn shows<F: Fn() -> String + 'static>(element: web_sys::Element, text: F) {
    shows_text(element, Box::new(text));
}

/// `shows` for any text, compiled once rather than for each field's closure.
fn shows_text(element: web_sys::Element, text: Box<dyn Fn() -> String>) {
    let write = Rc::new(move || {
        let text = text();
        let key = JsValue::from_str("value");
        if js_sys::Reflect::get(&element, &key).ok().and_then(|value| value.as_string()).as_deref() != Some(text.as_str()) {
            _ = js_sys::Reflect::set(&element, &key, &JsValue::from_str(&text));
        }
    });
    untrack({
        let write = write.clone();
        move || write()
    });
    Effect::new(move |_| write());
}

/// A labelled control with an optional hint, linked for screen readers (`Field`). `control` gets
/// the control's id and the hint's id.
pub(crate) fn field(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    hint: Option<Box<dyn Fn() -> String + Send + Sync>>,
    class: &str,
    control: impl FnOnce(String, Option<String>) -> AnyView + 'static,
) -> AnyView {
    field_of(tool, Box::new(label), hint, class, Box::new(control))
}

/// `field`, compiled once: the generic functions here only box their closures and call one of
/// these, since a copy of each view for every dialog's closures took about 500 KB.
fn field_of(tool: Tool, label: Words, hint: Hint, class: &str, control: Box<dyn FnOnce(String, Option<String>) -> AnyView>) -> AnyView {
    let id = tool.field_id();
    let hint_id = format!("{id}-hint");
    let described_by = hint.is_some().then(|| hint_id.clone());
    view! {
        <div class=format!("field {class}")>
            <label for=id.clone() class="field__label">
                {move || label()}
            </label>
            {control(id, described_by)}
            {hint.map(|hint| view! { <span id=hint_id class="field__hint">{move || hint()}</span> })}
        </div>
    }
    .into_any()
}

/// A hint under a field, in the language now.
pub(crate) type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;
/// A label's words, in the language now.
type Words = Box<dyn Fn() -> String + Send + Sync>;

/// One column from a list; -1 stands for "(none)" when `allow_none` is set (`ColumnSelect`).
pub(crate) fn column_select(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    columns: Vec<usize>,
    value: RwSignal<i64>,
    allow_none: bool,
    hint: Hint,
) -> AnyView {
    column_choice(tool, label, Signal::stored(columns), value.into(), move |column| value.set(column), allow_none, hint)
}

/// `ColumnSelect` with columns that follow the dialog's other choices, showing `value` and handing
/// a new choice to `set`.
pub(crate) fn column_choice(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    columns: Signal<Vec<usize>>,
    value: Signal<i64>,
    set: impl Fn(i64) + 'static,
    allow_none: bool,
    hint: Hint,
) -> AnyView {
    column_choice_of(tool, Box::new(label), columns, value, Box::new(set), allow_none, hint)
}

fn column_choice_of(
    tool: Tool,
    label: Words,
    columns: Signal<Vec<usize>>,
    value: Signal<i64>,
    set: Box<dyn Fn(i64)>,
    allow_none: bool,
    hint: Hint,
) -> AnyView {
    field_of(
        tool,
        label,
        hint,
        "",
        Box::new(move |id, described_by| {
            let options = move || {
                columns
                    .get()
                    .into_iter()
                    .map(|index| {
                        let title = tool.column_title(index);
                        view! { <option value=index.to_string() prop:selected=move || value.get() == index as i64>{title}</option> }
                    })
                    .collect_view()
            };
            view! {
                <select id=id aria-describedby=described_by on:change=move |event| set(event_target_value(&event).parse().unwrap_or(-1))>
                    {allow_none.then(|| view! { <option value="-1" prop:selected=move || value.get() == -1>{tool.t(ui::none)}</option> })}
                    {options}
                </select>
            }
            .into_any()
        }),
    )
}

/// Several columns, as a native multi-select list (`ColumnList`). `hint` replaces the usual "hold
/// Ctrl to choose several"; `invalid` marks the choice as one that cannot run.
pub(crate) fn column_list(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    columns: Vec<usize>,
    value: RwSignal<Vec<usize>>,
    hint: Hint,
    invalid: Signal<bool>,
) -> AnyView {
    column_picks(tool, label, Signal::stored(columns), value.into(), move |chosen| value.set(chosen), hint, invalid)
}

/// `ColumnList` with columns that follow the dialog's other choices, showing `value` and handing a
/// new choice to `set`.
pub(crate) fn column_picks(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    columns: Signal<Vec<usize>>,
    value: Signal<Vec<usize>>,
    set: impl Fn(Vec<usize>) + 'static,
    hint: Hint,
    invalid: Signal<bool>,
) -> AnyView {
    column_picks_of(tool, Box::new(label), columns, value, Box::new(set), hint, invalid)
}

fn column_picks_of(
    tool: Tool,
    label: Words,
    columns: Signal<Vec<usize>>,
    value: Signal<Vec<usize>>,
    set: Box<dyn Fn(Vec<usize>)>,
    hint: Hint,
    invalid: Signal<bool>,
) -> AnyView {
    let hint = hint.unwrap_or_else(|| Box::new(move || tool.t(ui::severalHint)().to_owned()));
    let id = tool.field_id();
    let hint_id = format!("{id}-hint");
    let options = move || {
        columns
            .get()
            .into_iter()
            .map(|index| {
                let title = tool.column_title(index);
                view! { <option value=index.to_string() prop:selected=move || value.with(|chosen| chosen.contains(&index))>{title}</option> }
            })
            .collect_view()
    };
    view! {
        <div class=move || if invalid.get() { "field field--error" } else { "field " }>
            <label for=id.clone() class="field__label">
                {move || label()}
            </label>
            <select
                id=id
                multiple
                aria-invalid=move || invalid.get().then_some("true")
                size=move || columns.with(|columns| columns.len().clamp(3, 8))
                aria-describedby=hint_id.clone()
                on:change=move |event| {
                    let select: web_sys::HtmlSelectElement = event_target(&event);
                    let chosen = select.selected_options();
                    set((0..chosen.length())
                        .filter_map(|i| chosen.item(i))
                        .filter_map(|option| option.get_attribute("value")?.parse().ok())
                        .collect());
                }
            >
                {options}
            </select>
            <span id=hint_id class="field__hint">
                {move || hint()}
            </span>
        </div>
    }
    .into_any()
}

/// A hint that shows only while it gives one.
type Maybe = Box<dyn Fn() -> Option<String> + Send + Sync>;

/// `Field` whose hint and class follow the dialog: the hint shows while `hint` gives one, and the
/// control is described by it then.
fn live_field_of(
    tool: Tool,
    label: Words,
    hint: Maybe,
    class: Words,
    control: Box<dyn FnOnce(String, Signal<Option<String>>) -> AnyView>,
) -> AnyView {
    let id = tool.field_id();
    let hint_id = format!("{id}-hint");
    let hint = Memo::new(move |_| hint());
    let described_by = {
        let hint_id = hint_id.clone();
        Signal::derive(move || hint.with(Option::is_some).then(|| hint_id.clone()))
    };
    view! {
        <div class=move || format!("field {}", class())>
            <label for=id.clone() class="field__label">
                {move || label()}
            </label>
            {control(id, described_by)}
            {move || hint.get().map(|hint| view! { <span id=hint_id.clone() class="field__hint">{hint}</span> })}
        </div>
    }
    .into_any()
}

/// A text box in a `Field` (v1's `<input inputMode=… value=… />`): `invalid` sets
/// `aria-invalid`, and `class` the field's classes (`marked` gives the usual ones).
pub(crate) fn text_box(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    text: RwSignal<String>,
    hint: impl Fn() -> Option<String> + Send + Sync + 'static,
    invalid: Signal<bool>,
    class: impl Fn() -> String + Send + Sync + 'static,
    mode: Option<&'static str>,
) -> AnyView {
    text_box_of(tool, Box::new(label), text, Box::new(hint), invalid, Box::new(class), mode)
}

fn text_box_of(
    tool: Tool,
    label: Words,
    text: RwSignal<String>,
    hint: Maybe,
    invalid: Signal<bool>,
    class: Words,
    mode: Option<&'static str>,
) -> AnyView {
    live_field_of(
        tool,
        label,
        hint,
        class,
        Box::new(move |id, described_by| {
            view! {
                <input
                    id=id
                    inputmode=mode
                    aria-describedby=move || described_by.get()
                    aria-invalid=move || invalid.get().then_some("true")
                    use:shows=move || text.get()
                    on:input=move |event| text.set(event_target_value(&event))
                />
            }
            .into_any()
        }),
    )
}

/// A field's classes: `field--nested` when it sits under the choice it belongs to, and
/// `field--error` while `error` holds.
pub(crate) fn marked(nested: bool, error: Signal<bool>) -> impl Fn() -> String + Send + Sync + 'static {
    move || match (nested, error.get()) {
        (false, false) => String::new(),
        (false, true) => "field--error".to_owned(),
        (true, false) => "field--nested".to_owned(),
        (true, true) => "field--nested field--error".to_owned(),
    }
}

/// A check box in its own row (`Check`).
pub(crate) fn check(tool: Tool, label: Localized, value: RwSignal<bool>) -> AnyView {
    view! {
        <label class="field field--check">
            <input type="checkbox" prop:checked=move || value.get() on:change=move |event| value.set(event_target_checked(&event)) />
            <span>{tool.t(label)}</span>
        </label>
    }
    .into_any()
}

/// A check box inside a fieldset: `<label><input type="checkbox" />words</label>`.
pub(crate) fn boxed(words: impl Fn() -> String + Send + Sync + 'static, value: RwSignal<bool>) -> AnyView {
    view! {
        <label>
            <input type="checkbox" prop:checked=move || value.get() on:change=move |event| value.set(event_target_checked(&event)) />
            {words}
        </label>
    }
    .into_any()
}

/// One radio button of a group named `name`, chosen while `value` is `option`.
pub(crate) fn radio<T: Copy + PartialEq + Send + Sync + 'static>(
    tool: Tool,
    name: &'static str,
    option: T,
    words: Localized,
    value: RwSignal<T>,
) -> AnyView {
    view! {
        <label>
            <input type="radio" name=name prop:checked=move || value.get() == option on:change=move |_| value.set(option) />
            {tool.t(words)}
        </label>
    }
    .into_any()
}

/// Radio buttons for one of a few choices (`Radios`).
pub(crate) fn radios<T: Copy + PartialEq + Send + Sync + 'static>(
    tool: Tool,
    name: &'static str,
    label: Localized,
    options: &[(T, Localized)],
    value: RwSignal<T>,
) -> AnyView {
    let buttons = options.iter().map(|&(option, words)| radio(tool, name, option, words, value)).collect_view();
    view! {
        <fieldset class="field field--radios">
            <legend class="field__label">{tool.t(label)}</legend>
            {buttons}
        </fieldset>
    }
    .into_any()
}

/// A choice from a short list, as a drop-down (`Choice`); `options` may follow the dialog.
pub(crate) fn choice(
    tool: Tool,
    label: Localized,
    options: impl Fn() -> Vec<(&'static str, Localized)> + Send + Sync + 'static,
    value: Signal<&'static str>,
    set: impl Fn(&'static str) + 'static,
    hint: impl Fn() -> Option<String> + Send + Sync + 'static,
) -> AnyView {
    choice_of(tool, label, Box::new(options), value, Box::new(set), Box::new(hint))
}

fn choice_of(
    tool: Tool,
    label: Localized,
    options: Box<dyn Fn() -> Vec<(&'static str, Localized)> + Send + Sync>,
    value: Signal<&'static str>,
    set: Box<dyn Fn(&'static str)>,
    hint: Maybe,
) -> AnyView {
    let options = Memo::new(move |_| options());
    live_field_of(
        tool,
        Box::new(move || tool.t(label)().to_owned()),
        hint,
        Box::new(String::new),
        Box::new(move |id, described_by| {
            view! {
            <select
                id=id
                aria-describedby=move || described_by.get()
                on:change=move |event| {
                    let chosen = event_target_value(&event);
                    if let Some(&(option, _)) = options.get_untracked().iter().find(|(option, _)| *option == chosen) {
                        set(option);
                    }
                }
            >
                {move || {
                    options
                        .get()
                        .into_iter()
                        .map(|(option, words)| view! { <option value=option prop:selected=move || value.get() == option>{tool.t(words)}</option> })
                        .collect_view()
                }}
            </select>
        }
        .into_any()
        }),
    )
}

/// A short message in place of the form, when there is nothing to work on (`Empty`).
pub(crate) fn empty(tool: Tool, text: Localized) -> AnyView {
    view! { <p class="tool__empty">{tool.t(text)}</p> }.into_any()
}

/// The links in a dialog's footer to its tool's Learn article and formulas, each in a new tab
/// (`HelpLinks`).
fn help_links(tool: Tool) -> impl IntoView {
    move || {
        let lang = tool.lang.get();
        let learn = tool.learn_link(lang);
        let formulas = tool.formula_link(lang);
        if learn.is_none() && formulas.is_none() {
            return None;
        }
        let new_tab = move || view! { <span class="sr-only">" " {ui::opensInNewTab.get(lang)}</span> };
        Some(view! {
            <p class="dialog__help">
                {learn.map(|(path, _)| view! { <a href=path target="_blank" rel="noopener">{ui::dialogLearn.get(lang)} {new_tab()}</a> })}
                {formulas.map(|path| view! { <a href=path target="_blank" rel="noopener">{ui::formulasLink.get(lang)} {new_tab()}</a> })}
            </p>
        })
    }
}

/// Builds a dialog's form.
type Build = fn(Tool) -> Form;

/// The Data, Calc, Stat and Graph commands that open a dialog, and the dialog each opens (v1's
/// `TOOLS` and `ANALYSES`).
const TOOLS: &[(&str, Build)] = &[
    ("data.sort", super::data_tools::sort),
    ("data.subset", super::data_tools::subset),
    ("data.stack", super::data_tools::stack),
    ("data.unstack", super::data_tools::unstack),
    ("data.recode", super::data_tools::recode),
    ("data.change-type", super::data_tools::change_type),
    ("data.extract-date", super::data_tools::extract_date),
    ("calc.calculator", super::calc_tools::calculator),
    ("calc.patterned", super::data_tools::pattern),
    ("calc.random", super::calc_tools::random_data),
    ("calc.distributions", super::calc_tools::probability),
    ("stat.basic.descriptive", super::analyses::descriptive),
    ("stat.basic.graphical-summary", super::analyses::graphical_summary),
    ("stat.basic.normality", super::analyses::normality),
    ("graph.histogram", super::graph_dialogs::histogram),
    ("graph.boxplot", super::graph_dialogs::boxplot),
    ("graph.individual-value", super::graph_dialogs::individual_value),
    ("graph.time-series", super::graph_dialogs::time_series),
    ("graph.probability", super::distribution_dialogs::probability_plot),
    ("graph.distribution", super::distribution_dialogs::distribution_plot),
    ("graph.dotplot", super::graph_dialogs::dotplot),
    ("graph.interval", super::graph_dialogs::interval_plot),
    ("graph.scatterplot", super::relation_dialogs::scatterplot),
    ("graph.matrix", super::relation_dialogs::matrix_plot),
    ("graph.bubble", super::relation_dialogs::bubble_plot),
    ("graph.bar", super::category_dialogs::bar_chart),
    ("graph.pie", super::category_dialogs::pie_chart),
    ("stat.control-charts.subgroups.xbar-r", super::control_dialogs::xbar_r),
    ("stat.control-charts.subgroups.xbar-s", super::control_dialogs::xbar_s),
    ("stat.control-charts.subgroups.xbar", super::control_dialogs::xbar),
    ("stat.control-charts.subgroups.r", super::control_dialogs::r),
    ("stat.control-charts.subgroups.s", super::control_dialogs::s),
    ("stat.control-charts.individuals.i-mr", super::control_dialogs::i_mr),
    ("stat.control-charts.individuals.i", super::control_dialogs::i),
    ("stat.control-charts.individuals.mr", super::control_dialogs::mr),
    ("stat.control-charts.attributes.p", super::control_dialogs::p),
    ("stat.control-charts.attributes.np", super::control_dialogs::np),
    ("stat.control-charts.attributes.c", super::control_dialogs::c),
    ("stat.control-charts.attributes.u", super::control_dialogs::u),
    ("stat.quality.run-chart", super::quality_dialogs::run_chart),
    ("stat.quality.pareto", super::quality_dialogs::pareto),
    ("stat.quality.cause-effect", super::quality_dialogs::cause_effect),
    ("stat.quality.chunky-data", super::quality_dialogs::chunky),
    ("stat.quality.capability.normal", super::capability_dialogs::capability_normal),
    ("stat.quality.capability.summary", super::capability_dialogs::capability_summary),
];

/// An open dialog, until the page lets go of it.
pub(crate) struct Open {
    pub frame: dialog::DialogFrame,
    pub _mounted: Vec<Box<dyn Any>>,
}

impl Drop for Open {
    fn drop(&mut self) {
        // The views first, then the frame, which puts focus back where it was.
        self._mounted.clear();
        self.frame.close();
    }
}

/// Opens tool `id`'s dialog, titled `title`, on the page's worksheet; `handlers` holds the page's
/// `apply(change, log)`, `report(log)`, `close()`, `learnLink(tool, lang)` and
/// `formulaLink(tool, lang)`.
pub(crate) fn open(
    shell: &mut super::Shell,
    id: &str,
    title: String,
    worksheet: &JsValue,
    regional: Regional,
    selection: &JsValue,
    handlers: &JsValue,
) -> Option<Box<dyn Any>> {
    let (id, build) = *TOOLS.iter().find(|(each, _)| *each == id)?;
    shell.next_id += 1;
    let base = format!("tool{}", shell.next_id);
    let side = |key: &str| get(selection, key).as_f64().filter(|n| *n >= 0.0).unwrap_or(0.0) as usize;
    let owner = Owner::new();
    let tool = owner.with(|| Tool {
        lang: shell.lang,
        regional,
        left: side("left"),
        right: side("right"),
        sheet: StoredValue::new_local(Rc::new(JsSheet::read(worksheet))),
        handlers: StoredValue::new_local(Handlers::read(handlers)),
        id: StoredValue::new(id),
        serial: StoredValue::new((base.clone(), 0)),
        changes: StoredValue::new_local(Vec::new()),
    });
    let form = owner.with(|| build(tool));
    let on_close = Closure::<dyn Fn()>::new(move || tool.close());
    let class = if form.wide { "dialog--wide" } else { "" };
    let frame = dialog::open(
        &shell.owner,
        shell.lang,
        format!("{base}-title"),
        title,
        class.to_owned(),
        on_close.as_ref().clone().unchecked_into(),
    );
    let form_id = format!("{base}-form");
    let (can_submit, submit) = (form.can_submit, form.submit);
    let body = form.body;
    let footer = {
        let form_id = form_id.clone();
        let label = form.submit_label;
        owner.with(|| {
            leptos::mount::mount_to(frame.footer(), move || {
                view! {
                    {help_links(tool)}
                    <button type="button" class="button" on:click=move |_| tool.close()>
                        {tool.t(ui::cancel)}
                    </button>
                    <button type="submit" form=form_id class="button button--primary" disabled=move || !can_submit.get()>
                        {tool.t(label.unwrap_or(ui::ok))}
                    </button>
                }
            })
        })
    };
    let body = owner.with(|| {
        leptos::mount::mount_to(frame.body(), move || {
            view! {
                <form
                    id=form_id
                    class="tool"
                    on:submit=move |event| {
                        event.prevent_default();
                        if can_submit.get_untracked() {
                            submit();
                        }
                    }
                >
                    {body()}
                </form>
            }
        })
    });
    frame.show_footer(true);
    frame.focus_field();
    // Unused until the frame closes: kept so the language and the dialog's signals stay alive.
    let keep: Vec<Box<dyn Any>> =
        vec![Box::new(footer), Box::new(body), Box::new(owner), Box::new(shell.owner.clone()), Box::new(on_close)];
    Some(Box::new(Open { frame, _mounted: keep }))
}
