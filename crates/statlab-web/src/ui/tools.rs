//! The Data and Calc dialogs' frame and fields, a translation of v1's `src/tools/ToolDialog.tsx`,
//! `ToolHost.tsx` and `columns.ts`: a form in a dialog, where Enter submits and the footer has the
//! links to learn about the tool, then Cancel and OK. The dialogs themselves are `data_tools.rs`
//! and `calc_tools.rs`, and the Stat and Graph dialogs' are `analyses.rs` and the rest.
//!
//! A dialog reads the worksheet as it was when it opened, and its change is one undo step.

use std::rc::Rc;
use std::sync::Arc;

use leptos::prelude::*;
use statlab_data::format::column_label;
use statlab_data::regional::{DateOrder, Decimal, Regional};
use statlab_data::worksheet::{ColumnType, Worksheet, used_column_count};
use statlab_report::examples::menus::command_title;
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::engine_errors::engine_error;
use statlab_report::i18n::{Lang, Localized, brushing, preferences as pf, strings as ui, translate};
use statlab_report::scripts::analyses::analysis_run;
use wasm_bindgen::{JsCast, JsValue};

use super::app::App;
use super::code;
use super::dialog::{Content, show};
use super::remember::{Choices, Start};
use statlab_report::examples::recipe_texts::change_text;

/// A line for the Output pane, kept in both languages (v1's `LogText`): a text with its
/// placeholders' values, or one already filled in each language.
pub(crate) enum LogText {
    Text(Localized, Vec<(&'static str, String)>),
    Filled(String, String),
}

impl LogText {
    /// The line in English and Spanish.
    pub fn said(&self) -> [String; 2] {
        match self {
            LogText::Filled(en, es) => [en.clone(), es.clone()],
            LogText::Text(words, vars) => {
                let vars: Vec<(&str, &str)> = vars.iter().map(|(name, value)| (*name, value.as_str())).collect();
                [Lang::En, Lang::Es].map(|lang| translate(words, lang, &vars))
            }
        }
    }
}

/// The worksheet a dialog works on: as it was when the dialog opened.
pub(crate) struct Sheet {
    pub worksheet: Arc<Worksheet>,
}

/// What every Data and Calc dialog works with (v1's `ToolProps`).
#[derive(Clone, Copy)]
pub(crate) struct Tool {
    pub app: App,
    pub lang: RwSignal<Lang>,
    pub regional: Regional,
    /// The worksheet's columns the selection covered when the tool opened, to start from.
    pub left: usize,
    pub right: usize,
    sheet: StoredValue<Rc<Sheet>, LocalStorage>,
    id: StoredValue<&'static str>,
    serial: StoredValue<(String, u32)>,
    /// Why the analysis could not start with these settings, shown in the dialog, which stays open.
    refusal: RwSignal<Option<String>>,
    /// The settings the dialog's choices start from, by position, if any (`remember.rs`).
    pub(super) start: StoredValue<Option<Rc<serde_json::Value>>, LocalStorage>,
    /// The dialog's signals by where its settings keep them.
    pub(super) choices: StoredValue<Choices, LocalStorage>,
    /// The result whose settings the dialog edits.
    edits: StoredValue<Option<String>>,
    /// Whether what it runs goes in a new result rather than the one it edits.
    as_new: RwSignal<bool>,
    /// What the dialog says beside its button while the button waits.
    pub(super) waits: RwSignal<Localized>,
}

impl Tool {
    /// The fields' tool for a panel beside the worksheet rather than a dialog (Help › Simulators), made
    /// under the panel's own owner.
    pub fn beside(app: App, id: &'static str, base: &str) -> Tool {
        Tool {
            app,
            lang: app.lang,
            regional: app.regional.get_untracked(),
            left: 0,
            right: 0,
            sheet: StoredValue::new_local(Rc::new(Sheet { worksheet: app.worksheet() })),
            id: StoredValue::new(id),
            serial: StoredValue::new((base.to_owned(), 0)),
            refusal: RwSignal::new(None),
            start: StoredValue::new_local(None),
            choices: StoredValue::new_local(Choices::default()),
            edits: StoredValue::new(None),
            as_new: RwSignal::new(false),
            waits: RwSignal::new(brushing::requiredWaits),
        }
    }

    pub fn worksheet(self) -> Rc<Sheet> {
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

    /// Apply the change to the worksheet as it is now, as one undo step, log it and close.
    pub fn apply(self, change: impl Fn(&Worksheet) -> Worksheet + 'static, log: LogText) {
        self.remember_choices(self.id.get_value());
        self.app.apply_change(self.id.get_value(), change, &log);
        self.close();
    }

    /// Run this Data or Calc command with its settings by position, as `statlab_data::data_steps` has
    /// them, so that a recipe can hold it too; say what it did and close, or why it could not.
    pub fn step(self, settings: serde_json::Value) {
        let id = self.id.get_value();
        match self.app.run_step(id, &statlab_data::json::from_serde(&settings)) {
            Ok(()) => {
                self.remember_choices(id);
                self.close();
            }
            Err(problem) => self.refuse(&change_text(&problem, self.lang.get_untracked())),
        }
    }

    /// How texts of numbers and dates read here, in the settings of a data step that reads some.
    pub fn written(self, mut settings: serde_json::Value) -> serde_json::Value {
        settings["decimal"] = serde_json::json!(if self.regional.decimal == Decimal::Comma { "," } else { "." });
        settings["dateOrder"] = serde_json::json!(match self.regional.date_order {
            DateOrder::Dmy => "dmy",
            DateOrder::Mdy => "mdy",
            DateOrder::Ymd => "ymd",
        });
        settings
    }

    /// Log a result that leaves the worksheet as it is, and close.
    pub fn report(self, log: LogText) {
        self.remember_choices(self.id.get_value());
        self.app.log_text(self.id.get_value(), &log);
        self.close();
    }

    /// Run the analysis with these settings, in v1's shapes (`onRun(analysisRun(id, worksheet,
    /// settings, regional))`), and close.
    pub fn run(self, settings: serde_json::Value) {
        let id = self.id.get_value();
        let natural = super::sheet::natural_order();
        match analysis_run(id, &self.app.worksheet(), &settings, self.regional, &natural) {
            Ok(run) => {
                super::remember::remember_run(self.app, id, &run.source);
                match self.edits.get_value().filter(|_| !self.as_new.get_untracked()) {
                    Some(entry) => super::live::edit_entry(self.app, &entry, run),
                    None => self.app.run_analysis(id, run),
                }
                self.close();
            }
            // Refused before it could start (a factor of 3 settings with no planned levels): say why
            // and keep the dialog open to fix it, where it closed and said nothing (M4 review).
            Err(error) => self.refusal.set(Some(engine_error(&error, self.lang.get_untracked()))),
        }
    }

    /// Say in the dialog, which stays open, why the analysis could not start.
    pub fn refuse(self, why: &str) {
        self.refusal.set(Some(engine_error(why, self.lang.get_untracked())));
    }

    pub fn close(self) {
        self.app.close("tool");
    }

    /// Open the dialog again with its defaults, for the same result when it edits one.
    fn reset(self) {
        let id = self.id.get_value();
        self.app.remembered.update_value(|all| _ = all.remove(id));
        let edits = self.edits.get_value();
        open_from(self.app, id, Start { edits, ..Start::default() });
    }

    /// The tool's Learn article (`learnLink`): its address and title.
    fn learn_link(self, lang: Lang) -> Option<(String, String)> {
        self.app.learn_link(self.id.get_value(), lang)
    }

    /// The tool's formulas page (`formulaLink`).
    fn formula_link(self, lang: Lang) -> Option<String> {
        self.app.formula_link(self.id.get_value(), lang)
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
    let filled = class.contains("field--needed");
    view! {
        <div class=format!("field {class}")>
            <label for=id.clone() class="field__label">
                {move || label()}
                {needed(tool, filled)}
            </label>
            {control(id, described_by)}
            {hint.map(|hint| view! { <span id=hint_id class="field__hint">{move || hint()}</span> })}
        </div>
    }
    .into_any()
}

/// The hints of limits where one of several will do: the dialog waits, but for none in particular.
const EITHER: [Localized; 6] =
    [dl::capSpecMissing, dl::gageT1NeedsTolerance, dl::vddNeedsSpec, dl::acdNeedsLimit, dl::tpdNeedsLimit, dl::pcdNeedsLimit];

/// Whether a text is one of these, in the language now.
fn is_one_of(tool: Tool, label: &str, words: &[Localized]) -> bool {
    words.iter().any(|word| word.get(tool.app.lang.get_untracked()) == label)
}

/// Whether a list of columns must have some chosen: neither its label nor its hint calls it
/// optional, and it is not one of a pair where either will do.
fn must_choose(tool: Tool, label: &str, hint: &str) -> bool {
    let words = format!("{label} {hint}").to_lowercase();
    !["optional", "opcional"].iter().any(|word| words.contains(word)) && !is_one_of(tool, label, &[dl::frContinuous, dl::frCategorical])
}

/// Whether a text box that starts empty must be filled: the dialog already marks it as missing, or
/// it is one of the few that only keep the dialog waiting.
fn must_fill(tool: Tool, label: &str, hint: Option<String>, invalid: bool) -> bool {
    invalid && !hint.is_some_and(|hint| is_one_of(tool, &hint, &EITHER))
        || is_one_of(tool, label, &[dl::ccSubgroupSize, dl::ccSizes, dl::meansSigmaField])
}

/// "(required)" after a label, for the eye: the control says so itself, with `aria-required`.
fn needed(tool: Tool, needed: bool) -> impl IntoView {
    needed.then(|| {
        view! {
            <span class="field__needed" aria-hidden="true">
                " "
                {tool.t(brushing::required)}
            </span>
        }
    })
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
    let filled = !allow_none;
    // A saved column that no longer suits (it holds text now) gives way to the choice the list shows.
    if tool.restored() {
        let listed = columns.get_untracked();
        let saved = value.get_untracked();
        if !usize::try_from(saved).is_ok_and(|saved| listed.contains(&saved)) && !(saved < 0 && allow_none) {
            let usual = if allow_none { None } else { listed.first() };
            let usual = usual.map_or(-1, |&index| index as i64);
            if usual != saved {
                set(usual);
            }
        }
    }
    field_of(
        tool,
        label,
        hint,
        if filled { "field--needed" } else { "" },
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
                <select
                    id=id
                    aria-describedby=described_by
                    aria-required=filled.then_some("true")
                    on:change=move |event| set(event_target_value(&event).parse().unwrap_or(-1))
                >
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
    if tool.restored() {
        let (listed, saved) = (columns.get_untracked(), value.get_untracked());
        let fit: Vec<usize> = saved.iter().copied().filter(|index| listed.contains(index)).collect();
        if fit.len() < saved.len() {
            set(fit);
        }
    }
    let hint = hint.unwrap_or_else(|| Box::new(move || tool.t(ui::severalHint)().to_owned()));
    let filled = must_choose(tool, &untrack(&label), &untrack(&hint));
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
                {needed(tool, filled)}
            </label>
            <select
                id=id
                multiple
                aria-required=filled.then_some("true")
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
    filled: bool,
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
                {needed(tool, filled)}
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
    let filled = text.with_untracked(String::is_empty) && must_fill(tool, &untrack(&label), untrack(&hint), invalid.get_untracked());
    live_field_of(
        tool,
        label,
        hint,
        class,
        filled,
        Box::new(move |id, described_by| {
            view! {
                <input
                    id=id
                    inputmode=mode
                    aria-describedby=move || described_by.get()
                    aria-invalid=move || invalid.get().then_some("true")
                    aria-required=filled.then_some("true")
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
        false,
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

/// A choice among options worked out as the dialog runs, each a number and its words, as a
/// drop-down; `value` follows the choice.
pub(crate) fn pick(
    tool: Tool,
    label: impl Fn() -> String + Send + Sync + 'static,
    options: impl Fn() -> Vec<(usize, String)> + Send + Sync + 'static,
    value: RwSignal<usize>,
    hint: impl Fn() -> Option<String> + Send + Sync + 'static,
) -> AnyView {
    let options = Memo::new(move |_| options());
    live_field_of(
        tool,
        Box::new(label),
        Box::new(hint),
        Box::new(String::new),
        false,
        Box::new(move |id, described_by| {
            view! {
                <select
                    id=id
                    aria-describedby=move || described_by.get()
                    on:change=move |event| {
                        if let Ok(chosen) = event_target_value(&event).parse::<usize>() {
                            value.set(chosen);
                        }
                    }
                >
                    {move || {
                        options
                            .get()
                            .into_iter()
                            .map(|(option, words)| view! { <option value=option.to_string() prop:selected=move || value.get() == option>{words}</option> })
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

/// Submit the form with this id, as its submit button does.
fn submit_form(id: &str) {
    let form = document().get_element_by_id(id).and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok());
    if let Some(form) = form {
        _ = form.request_submit();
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
    ("stat.basic.one-z", super::means_dialogs::one_z),
    ("stat.basic.one-t", super::means_dialogs::one_t),
    ("stat.basic.two-t", super::means_dialogs::two_t),
    ("stat.basic.paired-t", super::means_dialogs::paired_t),
    ("stat.basic.one-proportion", super::basic_dialogs::one_proportion),
    ("stat.basic.two-proportions", super::basic_dialogs::two_proportions),
    ("stat.basic.one-poisson", super::basic_dialogs::one_poisson),
    ("stat.basic.two-poisson", super::basic_dialogs::two_poisson),
    ("stat.basic.one-variance", super::basic_dialogs::one_variance),
    ("stat.basic.two-variances", super::basic_dialogs::two_variances),
    ("stat.basic.correlation", super::association_dialogs::correlation),
    ("stat.basic.covariance", super::association_dialogs::covariance),
    ("stat.basic.outlier", super::association_dialogs::outlier),
    ("stat.basic.poisson-fit", super::association_dialogs::poisson_fit),
    ("stat.anova.one-way", super::anova_dialogs::one_way),
    ("stat.anova.means", super::anom_dialogs::analysis_of_means),
    ("stat.quality.gage.worksheet", super::gage_dialogs::worksheet),
    ("stat.doe.factorial.create", super::doe_dialogs::factorial),
    ("stat.doe.factorial.general", super::doe_dialogs::general),
    ("stat.doe.response-surface.create", super::doe_dialogs::response_surface),
    ("stat.doe.mixture.create", super::mixture_dialogs::mixture),
    ("stat.doe.mixture.analyze", super::mixture_dialogs::analyze),
    ("stat.doe.taguchi.create", super::taguchi_dialogs::create),
    ("stat.doe.taguchi.analyze", super::taguchi_dialogs::analyze),
    // P11: optimal, definitive screening and split-plot designs.
    ("stat.doe.optimal", super::designs_dialogs::optimal),
    ("stat.doe.screening.definitive", super::designs_dialogs::definitive),
    ("stat.doe.screening.analyze", super::design_analysis_dialogs::screening),
    ("stat.doe.factorial.split-plot", super::designs_dialogs::split_plot),
    ("stat.doe.factorial.analyze-split-plot", super::design_analysis_dialogs::split_plot),
    ("stat.control-charts.time-weighted.moving-average", super::time_weighted_dialogs::moving_average),
    ("stat.control-charts.time-weighted.ewma", super::time_weighted_dialogs::ewma),
    ("stat.control-charts.time-weighted.cusum", super::time_weighted_dialogs::cusum),
    ("stat.control-charts.attributes.laney-p", super::special_charts_dialogs::laney_p),
    ("stat.control-charts.attributes.laney-u", super::special_charts_dialogs::laney_u),
    ("stat.control-charts.individuals.z-mr", super::special_charts_dialogs::z_mr),
    ("stat.control-charts.subgroups.i-mr-r-s", super::special_charts_dialogs::i_mr_r_s),
    ("stat.control-charts.subgroups.zone", super::special_charts_dialogs::zone),
    ("stat.control-charts.rare-events.g", super::rare_events_dialogs::g_chart),
    ("stat.control-charts.rare-events.t", super::rare_events_dialogs::t_chart),
    ("stat.control-charts.multivariate.t-squared", super::rare_events_dialogs::t_squared),
    ("stat.control-charts.multivariate.generalized-variance", super::rare_events_dialogs::generalized_variance),
    ("stat.control-charts.multivariate.mewma", super::rare_events_dialogs::mewma),
    ("stat.doe.screening.plackett-burman", super::doe_dialogs::plackett_burman),
    ("stat.doe.factorial.analyze", super::doe_dialogs::analyze),
    ("stat.doe.factorial.binary", super::doe_dialogs::analyze_binary),
    ("stat.doe.response-surface.analyze", super::doe_dialogs::analyze_surface),
    ("stat.quality.gage.crossed", super::gage_dialogs::crossed),
    ("stat.quality.gage.nested", super::gage_dialogs::nested),
    ("stat.quality.gage.emp", super::gage_dialogs::emp),
    ("stat.quality.gage.run-chart", super::gage_dialogs::run_chart),
    ("stat.quality.gage.linearity-bias", super::gage_dialogs::linearity),
    ("stat.quality.gage.type-1", super::gage_dialogs::type1),
    ("stat.quality.gage.attribute", super::gage_dialogs::attribute),
    ("stat.quality.attribute-agreement", super::gage_dialogs::agreement),
    ("stat.regression.fitted-line", super::regression_dialogs::fitted_line),
    ("stat.regression.fit", super::regression_dialogs::fit_regression),
    ("stat.regression.best-subsets", super::regression_dialogs::best_subsets),
    ("stat.regression.binary-logistic", super::regression_dialogs::binary_logistic),
    ("stat.regression.poisson", super::regression_dialogs::poisson),
    ("stat.regression.ordinal-logistic", super::category_regression_dialogs::ordinal),
    ("stat.regression.nominal-logistic", super::category_regression_dialogs::nominal),
    ("stat.anova.glm", super::regression_dialogs::general_linear_model),
    // P11: MANOVA and the multivariate methods.
    ("stat.anova.manova", super::multi_dialogs::manova),
    ("stat.multivariate.factor", super::multi_dialogs::factor),
    ("stat.multivariate.discriminant", super::multi_dialogs::discriminant),
    ("stat.multivariate.correspondence", super::multi_dialogs::correspondence),
    // P12: the decision tree.
    ("stat.predictive.decision-tree", super::tree_dialogs::decision_tree),
    // P12: the random forest.
    ("stat.predictive.random-forest", super::forest_dialogs::random_forest),
    ("stat.regression.optimizer", super::regression_dialogs::response_optimizer),
    // P12: gradient boosting.
    ("stat.predictive.gradient-boosting", super::boosting_dialogs::gradient_boosting),
    // P12: model comparison.
    ("stat.predictive.model-comparison", super::comparison_dialogs::model_comparison),
    // P11: nonlinear, orthogonal and partial least squares regression.
    ("stat.regression.nonlinear", super::curve_dialogs::nonlinear),
    ("stat.regression.orthogonal", super::curve_dialogs::orthogonal),
    ("stat.regression.pls", super::curve_dialogs::partial_least_squares),
    ("stat.anova.equal-variances", super::equal_variances_dialogs::equal_variances),
    ("stat.anova.main-effects", super::factor_plots_dialogs::main_effects),
    ("stat.anova.interaction", super::factor_plots_dialogs::interaction),
    ("stat.tables.tally", super::tables_dialogs::tally),
    ("stat.tables.cross-tabulation", super::tables_dialogs::cross_tabulation),
    ("stat.tables.chi-square-fit", super::tables_dialogs::chi_square_fit),
    ("stat.tables.tabulated", super::advanced_graph_dialogs::tabulated),
    ("stat.nonparametrics.sign", super::nonparametrics_dialogs::sign),
    ("stat.nonparametrics.wilcoxon", super::nonparametrics_dialogs::wilcoxon),
    ("stat.nonparametrics.mann-whitney", super::nonparametrics_dialogs::mann_whitney),
    ("stat.nonparametrics.kruskal-wallis", super::nonparametrics_dialogs::kruskal_wallis),
    ("stat.nonparametrics.mood-median", super::nonparametrics_dialogs::mood_median),
    ("stat.nonparametrics.friedman", super::nonparametrics_dialogs::friedman),
    ("stat.nonparametrics.runs", super::nonparametrics_dialogs::runs),
    ("stat.equivalence.one-sample", super::equivalence_dialogs::one_sample),
    ("stat.equivalence.two-sample", super::equivalence_dialogs::two_sample),
    ("stat.equivalence.paired", super::equivalence_dialogs::paired),
    ("stat.equivalence.crossover", super::equivalence_dialogs::crossover),
    ("stat.power.one-z", super::power_dialogs::one_z),
    ("stat.power.one-t", super::power_dialogs::one_t),
    ("stat.power.two-t", super::power_dialogs::two_t),
    ("stat.power.paired-t", super::power_dialogs::paired_t),
    ("stat.power.one-proportion", super::power_dialogs::one_proportion),
    ("stat.power.two-proportions", super::power_dialogs::two_proportions),
    ("stat.power.one-variance", super::power_dialogs::one_variance),
    ("stat.power.two-variances", super::power_dialogs::two_variances),
    ("stat.power.one-way", super::power_dialogs::one_way),
    ("stat.power.estimation", super::sample_size_dialogs::estimation),
    ("stat.power.tolerance-intervals", super::sample_size_dialogs::tolerance_intervals),
    ("stat.power.factorial", super::design_power_dialogs::factorial),
    ("stat.power.plackett-burman", super::design_power_dialogs::plackett_burman),
    ("stat.resampling.bootstrap-one", super::resampling_dialogs::bootstrap_one),
    ("stat.resampling.bootstrap-two", super::resampling_dialogs::bootstrap_two),
    ("stat.resampling.randomization", super::resampling_dialogs::randomization),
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
    ("graph.3d.contour", super::surface_dialogs::contour_plot),
    ("graph.3d.surface", super::surface_dialogs::surface_3d_plot),
    ("graph.3d.wireframe", super::surface_dialogs::wireframe_plot),
    ("graph.builder", super::graph_builder::graph_builder),
    ("graph.advanced.heatmap", super::advanced_graph_dialogs::heatmap),
    ("graph.advanced.correlogram", super::advanced_graph_dialogs::correlogram),
    // P10: the parallel coordinates, binned scatter and wafer plots.
    ("graph.advanced.parallel", super::advanced_dialogs::parallel),
    ("graph.advanced.binned-scatterplot", super::advanced_dialogs::binned_scatterplot),
    ("graph.advanced.wafer", super::advanced_dialogs::wafer),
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
    ("stat.quality.capability.nonnormal", super::capability_more_dialogs::nonnormal),
    ("stat.quality.capability.nonparametric", super::capability_more_dialogs::nonparametric),
    ("stat.quality.capability.between-within", super::capability_more_dialogs::between_within),
    ("stat.quality.capability.batch", super::capability_more_dialogs::batch),
    ("stat.quality.capability.binomial", super::capability_more_dialogs::binomial),
    ("stat.quality.capability.poisson", super::capability_more_dialogs::poisson),
    ("stat.quality.box-cox", super::capability_more_dialogs::box_cox),
    // P11: distribution identification, Johnson and automated capability.
    ("stat.quality.distribution-id", super::fits_dialogs::identification),
    ("stat.quality.johnson", super::fits_dialogs::johnson),
    ("stat.quality.capability.automated", super::fits_dialogs::automated),
    ("stat.quality.tolerance-intervals", super::tolerance_sampling_dialogs::tolerance_intervals),
    ("stat.quality.acceptance-sampling", super::tolerance_sampling_dialogs::acceptance_sampling),
    ("stat.quality.gage.vda-5", super::vda5_acceptance_dialogs::vda5),
    ("stat.control-charts.acceptance", super::vda5_acceptance_dialogs::acceptance_chart),
    // P5's dominant-cause tools.
    ("stat.dominant-cause.components-search", super::dominant_cause_dialogs::components_search),
    ("stat.dominant-cause.variables-search", super::dominant_cause_dialogs::variables_search),
    ("stat.dominant-cause.concentration", super::dominant_cause_dialogs::concentration),
    ("stat.dominant-cause.pre-control", super::pre_control_oee_dialogs::pre_control),
    ("stat.quality.oee", super::pre_control_oee_dialogs::oee),
    // P9: trend analysis and decomposition.
    ("stat.time-series.trend", super::time_series_trend_dialogs::trend),
    ("stat.time-series.decomposition", super::time_series_trend_dialogs::decomposition),
    // P9: principal components and item analysis.
    ("stat.multivariate.principal-components", super::principal_components_item_dialogs::principal_components),
    ("stat.multivariate.item", super::principal_components_item_dialogs::item),
    // P9: moving average, single and double exponential smoothing.
    ("stat.time-series.moving-average", super::smoothing_dialogs::moving_average),
    ("stat.time-series.single-exponential", super::smoothing_dialogs::single_exponential),
    ("stat.time-series.double-exponential", super::smoothing_dialogs::double_exponential),
    // P9: Winters' method.
    ("stat.time-series.winters", super::winters_dialogs::winters),
    // P11: the mixed effects model and the expanded gage R&R.
    ("stat.anova.mixed", super::mixed_dialogs::mixed_model),
    ("stat.quality.gage.expanded", super::gage_expanded_dialogs::expanded),
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    ("stat.time-series.arima", super::arima_dialogs::arima),
    ("stat.time-series.best-arima", super::arima_dialogs::best_arima),
    ("stat.time-series.dickey-fuller", super::arima_dialogs::dickey_fuller),
    // P11: Cox regression and repairable systems.
    ("stat.reliability.cox", super::cox_dialogs::cox),
    ("stat.reliability.repairable", super::repairable_dialogs::repairable),
    // P11: the distribution analysis of life data.
    ("stat.reliability.distribution", super::life_distribution_dialogs::distribution),
    // P11: accelerated life testing, regression with life data and probit analysis.
    ("stat.reliability.accelerated-life", super::life_stress_dialogs::accelerated_life),
    ("stat.reliability.life-regression", super::life_stress_dialogs::life_regression),
    ("stat.reliability.probit", super::life_stress_dialogs::probit),
    // P11: test plans, warranty analysis and the stability study.
    ("stat.reliability.test-plans", super::reliability_plans_dialogs::test_plans),
    ("stat.reliability.warranty", super::reliability_plans_dialogs::warranty),
    ("stat.reliability.stability", super::reliability_plans_dialogs::stability),
    ("stat.reliability.stability-worksheet", super::reliability_plans_dialogs::stability_worksheet),
    ("stat.dominant-cause.end-count", super::end_count_dialogs::end_count),
    ("stat.dominant-cause.b-vs-c", super::end_count_dialogs::b_vs_c),
    ("stat.dominant-cause.paired-comparisons", super::end_count_dialogs::paired_comparisons),
    ("stat.dominant-cause.product-process-search", super::end_count_dialogs::product_process_search),
    // P5: the charts of variation and two dominant-cause tools.
    ("stat.quality.multi-vari", super::variation_dialogs::multi_vari),
    // P9: cluster observations and cluster variables.
    ("stat.multivariate.cluster-observations", super::cluster_dialogs::observations),
    ("stat.multivariate.cluster-variables", super::cluster_dialogs::variables),
    ("stat.quality.variability", super::variation_dialogs::variability),
    ("stat.dominant-cause.measurement-agreement", super::variation_dialogs::measurement_agreement),
    ("stat.dominant-cause.tolerance-parallelogram", super::variation_dialogs::tolerance_parallelogram),
    // P9: the correlograms.
    ("stat.time-series.autocorrelation", super::correlogram_dialogs::autocorrelation),
    ("stat.time-series.partial-autocorrelation", super::correlogram_dialogs::partial_autocorrelation),
    ("stat.time-series.cross-correlation", super::correlogram_dialogs::cross_correlation),
];

/// An open dialog, until the app lets go of it.
pub(crate) struct Open {
    pub frame: super::dialog::DialogFrame,
    pub _mounted: Vec<Box<dyn std::any::Any>>,
}

impl Drop for Open {
    fn drop(&mut self) {
        // The views first, then the frame, which puts focus back where it was.
        self._mounted.clear();
        self.frame.close();
    }
}

/// Opens tool `id`'s dialog on the worksheet as it is, with its last settings of this session while
/// they still fit; false if `id` has none.
pub(crate) fn open(app: App, id: &str) -> bool {
    if super::assistant::open(app, id) {
        return true;
    }
    open_from(app, id, super::remember::last(app, id))
}

/// Opens tool `id`'s dialog with its choices as `start` says; false if `id` has none.
pub(crate) fn open_from(app: App, id: &str, start: Start) -> bool {
    let Some(&(id, build)) = TOOLS.iter().find(|(each, _)| *each == id) else { return false };
    open_with(app, id, start, Box::new(move |tool| (build(tool), None)));
    true
}

/// Whether a command opens a dialog of `TOOLS`.
pub(crate) fn has_dialog(id: &str) -> bool {
    TOOLS.iter().any(|(each, _)| *each == id)
}

/// Opens a dialog built by `build` as tool `id`'s (its title and Learn links).
pub(crate) fn open_form(app: App, id: &'static str, build: Box<dyn FnOnce(Tool) -> Form>) {
    open_labelled(app, id, Box::new(move |tool| (build(tool), None)));
}

/// A tool's form, and the words its submit button says when they change with the form.
pub(crate) type BuildLabelled = Box<dyn FnOnce(Tool) -> (Form, Option<Signal<String>>)>;

/// `open_form` for a dialog whose submit button's words follow its choices, when `build` gives them.
pub(crate) fn open_labelled(app: App, id: &'static str, build: BuildLabelled) {
    open_with(app, id, Start::default(), build);
}

fn open_with(app: App, id: &'static str, start: Start, build: BuildLabelled) {
    let Start { settings, edits, missing, unread } = start;
    let (filled, editing) = (settings.is_some(), edits.is_some());
    let base = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("tool{}", shell.next_id)
    });
    let selection = app.selection.get_value();
    let owner = app.new_owner();
    let tool = owner.with(|| Tool {
        app,
        lang: app.lang,
        regional: app.regional.get_untracked(),
        left: selection.left,
        right: selection.right,
        sheet: StoredValue::new_local(Rc::new(Sheet { worksheet: app.worksheet() })),
        id: StoredValue::new(id),
        serial: StoredValue::new((base.clone(), 0)),
        refusal: RwSignal::new(None),
        start: StoredValue::new_local(settings.map(Rc::new)),
        choices: StoredValue::new_local(Choices::default()),
        edits: StoredValue::new(edits),
        as_new: RwSignal::new(false),
        waits: RwSignal::new(brushing::requiredWaits),
    });
    let (form, words) = owner.with(|| build(tool));
    let form_id = format!("{base}-form");
    let (can_submit, submit) = (form.can_submit, form.submit);
    let label = form.submit_label;
    let footer = {
        let (form_id, waits_id) = (form_id.clone(), format!("{base}-waits"));
        Box::new(move || {
            let new_form = form_id.clone();
            let submit_waits = waits_id.clone();
            view! {
                {help_links(tool)}
                // Back to the defaults, when the dialog opened with other settings.
                {filled
                    .then(|| {
                        view! {
                            <button type="button" class="button" title=tool.t(pf::resetTitle) on:click=move |_| tool.reset()>
                                {tool.t(pf::reset)}
                            </button>
                        }
                    })}
                <button type="button" class="button" on:click=move |_| tool.close()>
                    {tool.t(ui::cancel)}
                </button>
                <span id=waits_id.clone() class="tool__waits">{move || (!can_submit.get()).then(|| tool.waits.get().get(tool.lang.get()))}</span>
                {editing
                    .then(|| {
                        view! {
                            // Not a submit button: Enter presses a form's first one, and it updates.
                            <button
                                type="button"
                                class="button"
                                aria-describedby=waits_id.clone()
                                disabled=move || !can_submit.get()
                                on:click=move |_| {
                                    tool.as_new.set(true);
                                    submit_form(&new_form);
                                }
                            >
                                {tool.t(pf::addNew)}
                            </button>
                        }
                    })}
                <button
                    type="submit"
                    form=form_id
                    class="button button--primary"
                    aria-describedby=submit_waits
                    disabled=move || !can_submit.get()
                    on:click=move |_| tool.as_new.set(false)
                >
                    {move || match words {
                        Some(words) => words.get(),
                        None if editing => tool.t(pf::update)().to_owned(),
                        None => tool.t(label.unwrap_or(ui::ok))().to_owned(),
                    }}
                </button>
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let body = form.body;
    let body = Box::new(move || {
        // An edited result that reads columns the worksheet no longer has starts from the defaults.
        let notice = unread.then(|| {
            view! {
                <p class="tool__notice">
                    {move || {
                        if missing.is_empty() {
                            tool.t(pf::unreadSettings)().to_owned()
                        } else {
                            let names = missing.iter().map(|name| format!("“{name}”")).collect::<Vec<_>>().join(", ");
                            tool.say(pf::missingColumns, &[("columns", &names)])
                        }
                    }}
                </p>
            }
        });
        view! {
            <form
                id=form_id
                class="tool"
                on:submit=move |event| {
                    event.prevent_default();
                    if can_submit.get_untracked() {
                        tool.refusal.set(None);
                        submit();
                    }
                }
            >
                {notice}
                {body()}
                {move || tool.refusal.get().map(|why| view! { <p class="tool__refusal" role="alert">{why}</p> })}
            </form>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    let title = command_title(id);
    show(
        app,
        "tool",
        owner,
        Content {
            title: Box::new(move || if app.lang.get() == Lang::Es { title.es.clone() } else { title.en.clone() }),
            class: if form.wide { "dialog--wide" } else { "" },
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || tool.close()),
        },
    );
}
