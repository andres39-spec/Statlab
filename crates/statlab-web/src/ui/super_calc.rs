//! Calc › Super calculator, a translation of v1's `src/tools/SuperCalculator.tsx`: a panel beside
//! the worksheet for quick answers. Each line is a formula in the Calculator's language, with
//! probability functions, variables (x = 2.5) and `ans`. It reads columns but never changes them,
//! and keeps its history and variables in the browser (`calc_pad.rs`).

use std::any::Any;
use std::rc::Rc;

use js_sys::Function;
use leptos::html;
use leptos::prelude::*;
use statlab_data::format::display_value;
use statlab_data::formula::{FormulaValue, calculate};
use statlab_data::regional::Regional;
use statlab_report::i18n::{Lang, plural, strings as ui, translate};
use wasm_bindgen::prelude::*;

use super::sheet::{JsSheet, locale_compare};
use super::tools::{count_in, formula_message, shows};
use super::{get, regional_of, t};
use crate::calc_pad::{PadEntry, PadState, add_calculation, copy_text, listed_variables, parse_pad, save_text};

/// Where the pad keeps its history and variables in the browser (v1's key).
const PAD_STORAGE_KEY: &str = "statlab.calculator";

/// How many values of a column answer to show.
const SAMPLE: usize = 8;

fn load_pad() -> PadState {
    // Storage can be blocked (private windows, site policies).
    let saved = window().local_storage().ok().flatten().and_then(|storage| storage.get_item(PAD_STORAGE_KEY).ok().flatten());
    parse_pad(saved.as_deref())
}

fn save_pad(state: &PadState) {
    // Full or blocked storage: the pad still works, it just won't be there next visit.
    let Ok(Some(storage)) = window().local_storage() else { return };
    match save_text(state) {
        None => _ = storage.remove_item(PAD_STORAGE_KEY),
        Some(text) => _ = storage.set_item(PAD_STORAGE_KEY, &text),
    }
}

/// An answer in words: the value, or a column's first values.
fn show(value: &FormulaValue, regional: Regional, lang: Lang) -> String {
    if value.scalar {
        return display_value(value.values.first().unwrap_or(&None), value.kind, regional);
    }
    let shown: Vec<String> = value
        .values
        .iter()
        .take(SAMPLE)
        .map(|each| {
            let text = display_value(each, value.kind, regional);
            if text.is_empty() { "\"\"".to_owned() } else { text }
        })
        .collect();
    let sample = shown.join(", ") + if value.values.len() > SAMPLE { ", …" } else { "" };
    let count = count_in(value.values.len() as f64, lang);
    translate(&plural(value.values.len() as f64, ui::padValueOne, ui::padValues), lang, &[("count", &count), ("sample", &sample)])
}

/// The same, shorter, for the list of variables.
fn show_short(value: &FormulaValue, regional: Regional, lang: Lang) -> String {
    if value.scalar {
        return show(value, regional, lang);
    }
    let count = count_in(value.values.len() as f64, lang);
    translate(&plural(value.values.len() as f64, ui::padColumnOne, ui::padColumn), lang, &[("count", &count)])
}

/// `text.slice(start, end)` in UTF-16 units, as a text field's selection counts.
fn splice(text: &str, start: u32, end: u32, insert: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let (start, end) = ((start as usize).min(units.len()), (end as usize).min(units.len()));
    let (start, end) = (start.min(end), end.max(start));
    let mut out = String::from_utf16_lossy(&units[..start]);
    out.push_str(insert);
    out.push_str(&String::from_utf16_lossy(&units[end..]));
    out
}

/// The panel in the page, until `unmount`.
#[wasm_bindgen]
pub struct CalcPad {
    sheet: RwSignal<Rc<JsSheet>, LocalStorage>,
    regional: RwSignal<Regional>,
    field: NodeRef<html::Input>,
    mounted: Option<Box<dyn Any>>,
    /// Where focus was when it opened, to go back to when it closes.
    previous: Option<web_sys::HtmlElement>,
}

#[wasm_bindgen]
impl CalcPad {
    /// Work with this worksheet (v1's `Worksheet`) after an edit, an undo or opening a file.
    #[wasm_bindgen(js_name = setWorksheet)]
    pub fn set_worksheet(&self, worksheet: JsValue) {
        let next = self.sheet.with_untracked(|sheet| sheet.reread(&worksheet));
        self.sheet.set(Rc::new(next));
    }

    #[wasm_bindgen(js_name = setRegional)]
    pub fn set_regional(&self, regional: JsValue) {
        self.regional.set(regional_of(&regional));
    }

    /// Bring focus to the input: on opening, and whenever the calculator is asked for again.
    pub fn focus(&self) {
        if let Some(field) = self.field.get_untracked() {
            _ = field.focus();
        }
    }

    pub fn unmount(&mut self) {
        self.mounted = None;
        if let Some(previous) = self.previous.take()
            && previous.is_connected()
            && previous.closest(".calcpad").ok().flatten().is_none()
        {
            _ = previous.focus();
        }
    }
}

/// Draw the panel in `parent`; `handlers` holds the page's `close()` and `openGuide(section)`.
pub fn mount(
    shell: &super::Shell,
    id_base: String,
    parent: web_sys::HtmlElement,
    worksheet: &JsValue,
    regional: &JsValue,
    handlers: &JsValue,
) -> CalcPad {
    let previous = document().active_element().and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    let function = |name: &str| get(handlers, name).dyn_into::<Function>().unwrap_or_else(|_| Function::new_no_args(""));
    let (close, open_guide) = (function("close"), function("openGuide"));
    let owner = Owner::new();
    let (sheet, regional, handlers) = owner.with(|| {
        (
            RwSignal::new_local(Rc::new(JsSheet::read(worksheet))),
            RwSignal::new(regional_of(regional)),
            StoredValue::new_local((close, open_guide)),
        )
    });
    let field = NodeRef::<html::Input>::new();
    let lang = shell.lang;
    let handle = owner.with(|| leptos::mount::mount_to(parent, move || view(lang, sheet, regional, field, handlers, id_base)));
    let pad = CalcPad { sheet, regional, field, mounted: Some(Box::new((handle, owner, shell.owner.clone()))), previous };
    pad.focus();
    pad
}

fn view(
    lang: RwSignal<Lang>,
    sheet: RwSignal<Rc<JsSheet>, LocalStorage>,
    regional: RwSignal<Regional>,
    field: NodeRef<html::Input>,
    handlers: StoredValue<(Function, Function), LocalStorage>,
    id_base: String,
) -> impl IntoView {
    let [title_id, input_id, preview_id, hint_id, variables_id] =
        ["title", "input", "preview", "hint", "variables"].map(|part| format!("{id_base}-{part}"));
    let pad = RwSignal::new(load_pad());
    let input = RwSignal::new(String::new());
    // Set once Enter is pressed on a line with an error, so the error is announced.
    let attempted = RwSignal::new(false);
    // Position in the history while ↑ and ↓ bring back earlier lines, and the line being written before that.
    let recall = StoredValue::new(None::<(usize, String)>);
    let copied = RwSignal::new(None::<(f64, bool)>);
    let log_ref = NodeRef::<html::Div>::new();
    let close = move || handlers.with_value(|(close, _)| _ = close.call0(&JsValue::NULL));

    let outcome = Memo::new(move |_| {
        let text = input.get();
        if text.trim().is_empty() {
            return None;
        }
        let sheet = sheet.get();
        Some(pad.with(|pad| calculate(&text, &sheet.worksheet, &pad.variables, &locale_compare)))
    });

    Effect::new(move |_| pad.with(save_pad));

    // Keep the newest answer in view.
    Effect::new(move |_| {
        pad.with(|pad| pad.entries.len());
        if let Some(log) = log_ref.get() {
            log.set_scroll_top(log.scroll_height());
        }
    });

    // The copy note goes after 2 seconds.
    Effect::new(move |_| {
        if copied.get().is_some() {
            let shown = copied.get_untracked();
            set_timeout(
                move || {
                    if copied.get_untracked() == shown {
                        copied.set(None);
                    }
                },
                std::time::Duration::from_secs(2),
            );
        }
    });

    let edit = move |text: String| {
        input.set(text);
        attempted.set(false);
        recall.set_value(None);
    };

    let submit = move || {
        let Some(outcome) = outcome.get_untracked() else { return };
        match outcome {
            Err(_) => attempted.set(true),
            Ok(calculation) => {
                let line = input.get_untracked();
                pad.update(|pad| *pad = add_calculation(pad, &line, &calculation));
                edit(String::new());
            }
        }
    };

    let browse = move |step: i64| {
        let count = pad.with_untracked(|pad| pad.entries.len());
        if count == 0 {
            return;
        }
        let (at, draft) = recall.get_value().unwrap_or_else(|| (count, input.get_untracked()));
        let index = (at as i64 + step).clamp(0, count as i64) as usize;
        recall.set_value((index != count).then(|| (index, draft.clone())));
        input.set(if index == count { draft } else { pad.with_untracked(|pad| pad.entries[index].input.clone()) });
        attempted.set(false);
    };

    let insert = move |text: String| {
        let Some(element) = field.get_untracked() else { return };
        let current = input.get_untracked();
        let length = current.encode_utf16().count() as u32;
        let start = element.selection_start().ok().flatten().unwrap_or(length);
        let end = element.selection_end().ok().flatten().unwrap_or(length);
        let changed = splice(&current, start, end, &text);
        let caret = start + text.encode_utf16().count() as u32;
        element.set_value(&changed);
        edit(changed);
        _ = element.focus();
        _ = element.set_selection_range(caret, caret);
    };

    let copy = move |entry: &PadEntry| {
        let (id, text) = (entry.id, copy_text(&entry.value, regional.get_untracked()));
        let clipboard = window().navigator().clipboard();
        leptos::task::spawn_local(async move {
            let ok = wasm_bindgen_futures::JsFuture::from(clipboard.write_text(&text)).await.is_ok();
            copied.set(Some((id, ok)));
        });
    };

    let error = Memo::new(move |_| {
        let lang = lang.get();
        outcome.with(|outcome| match outcome {
            Some(Err(error)) => Some(formula_message(error, lang)),
            _ => None,
        })
    });
    let preview = move || {
        let (lang, regional) = (lang.get(), regional.get());
        outcome.with(|outcome| match outcome {
            Some(Ok(calculation)) => format!("= {}", show(&calculation.value, regional, lang)),
            _ => error.get().unwrap_or_default(),
        })
    };

    let entry_view = move |entry: PadEntry| {
        let id = entry.id;
        let value = entry.value.clone();
        let line = entry.input.clone();
        let label = move || translate(&ui::padCopyLabel, lang.get(), &[("input", &line)]);
        let input_text = entry.input.clone();
        view! {
            <li class="calcpad__entry">
                <code class="calcpad__line">{input_text}</code>
                <div class="calcpad__answer">
                    <span class="calcpad__value">"= " {move || show(&value, regional.get(), lang.get())}</span>
                    <button
                        type="button"
                        class="calcpad__copy"
                        aria-label=label
                        on:click={
                            let entry = entry.clone();
                            move |_| copy(&entry)
                        }
                    >
                        {move || if copied.get() == Some((id, true)) { t(ui::padCopied, lang)() } else { t(ui::padCopy, lang)() }}
                    </button>
                </div>
            </li>
        }
    };

    let variables_view = move || {
        let (lang_now, regional_now) = (lang.get(), regional.get());
        pad.with(|pad| {
            let listed = listed_variables(pad, &locale_compare);
            (!listed.is_empty()).then(|| {
                let items = listed
                    .into_iter()
                    .map(|(name, value)| {
                        let shown = show_short(value, regional_now, lang_now);
                        let label = format!("{} {name}", ui::insert.get(lang_now));
                        let inserted = name.clone();
                        view! {
                            <li class="calcpad__var">
                                <button type="button" class="calcpad__name" aria-label=label on:click=move |_| insert(inserted.clone())>
                                    {name.clone()}
                                </button>
                                <span class="calcpad__var-value">" = " {shown}</span>
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <section class="calcpad__variables" aria-labelledby=variables_id.clone()>
                        <h3 id=variables_id.clone() class="calcpad__heading">
                            {ui::padVariables.get(lang_now)}
                        </h3>
                        <ul class="calcpad__vars">{items}</ul>
                    </section>
                }
            })
        })
    };

    let described_by = format!("{preview_id} {hint_id}");
    view! {
        <aside
            class="pane calcpad"
            aria-labelledby=title_id.clone()
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if event.key() == "Escape" && !event.default_prevented() {
                    event.prevent_default();
                    close();
                }
            }
        >
            <header class="pane__header">
                <h2 id=title_id.clone() class="pane__title">
                    {t(ui::superCalculator, lang)}
                </h2>
                <button
                    type="button"
                    class="pane__action"
                    aria-label=t(ui::padClearLabel, lang)
                    disabled=move || pad.with(|pad| pad.entries.is_empty() && pad.variables.is_empty())
                    on:click=move |_| {
                        pad.set(PadState::default());
                        if let Some(field) = field.get_untracked() {
                            _ = field.focus();
                        }
                    }
                >
                    {t(ui::padClear, lang)}
                </button>
                <button type="button" class="calcpad__close" aria-label=t(ui::padClose, lang) on:click=move |_| close()>
                    "×"
                </button>
            </header>

            <div node_ref=log_ref class="pane__body calcpad__body">
                <div role="log" aria-label=t(ui::padHistory, lang) class="calcpad__log">
                    <Show
                        when=move || pad.with(|pad| !pad.entries.is_empty())
                        fallback=move || view! { <p class="output__empty">{t(ui::padEmpty, lang)}</p> }
                    >
                        <ol class="calcpad__entries">
                            <For
                                each=move || pad.with(|pad| pad.entries.clone())
                                key=|entry| entry.id.to_bits()
                                children=entry_view
                            />
                        </ol>
                    </Show>
                </div>
                {variables_view}
            </div>

            <form
                class="calcpad__form"
                on:submit=move |event| {
                    event.prevent_default();
                    submit();
                }
            >
                <label for=input_id.clone() class="field__label">
                    {t(ui::padExpression, lang)}
                </label>
                <input
                    node_ref=field
                    id=input_id
                    class="calcpad__input tool__code"
                    aria-describedby=described_by
                    aria-invalid=move || if attempted.get() && error.with(Option::is_some) { "true" } else { "false" }
                    spellcheck="false"
                    autocapitalize="off"
                    autocomplete="off"
                    enterkeyhint="done"
                    use:shows=move || input.get()
                    on:input=move |event| edit(event_target_value(&event))
                    on:keydown=move |event: web_sys::KeyboardEvent| {
                        if event.key() == "ArrowUp" || event.key() == "ArrowDown" {
                            event.prevent_default();
                            browse(if event.key() == "ArrowUp" { -1 } else { 1 });
                        }
                    }
                />
                {move || {
                    if attempted.get() && let Some(error) = error.get() {
                        view! {
                            <p id=preview_id.clone() class="calcpad__preview tool__preview--error" role="alert">
                                {error}
                            </p>
                        }
                        .into_any()
                    } else {
                        let class = if error.with(Option::is_some) { "calcpad__preview calcpad__preview--muted" } else { "calcpad__preview" };
                        view! {
                            <p id=preview_id.clone() class=class>
                                {preview}
                            </p>
                        }
                        .into_any()
                    }
                }}
                <p id=hint_id class="field__hint">
                    {t(ui::padHint, lang)}
                    " "
                    <button
                        type="button"
                        class="link-button"
                        on:click=move |_| handlers.with_value(|(_, open)| _ = open.call1(&JsValue::NULL, &JsValue::from_str("formulas")))
                    >
                        {t(ui::padReference, lang)}
                    </button>
                </p>
            </form>

            <p class="sr-only" role="status">
                {move || match copied.get() {
                    Some((_, true)) => t(ui::padCopied, lang)(),
                    Some((_, false)) => t(ui::padCopyFailed, lang)(),
                    None => "",
                }}
            </p>
        </aside>
    }
}
