//! File › Preferences (P10): how StatLab looks and what its dialogs offer first, kept in this
//! browser (`preferences.rs`), with the language and the author's name, which keep the keys they
//! already had. Nothing changes until Save; Reset fills in what StatLab starts with.

use std::rc::Rc;

use leptos::prelude::*;
use statlab_data::regional::{DateOrder, Decimal};
use statlab_report::i18n::{Localized, preferences as pf, strings as ui};
use statlab_report::views::control_chart::test_text;
use wasm_bindgen::{JsCast, JsValue};

use super::app::{App, MAX_AUTHOR, browser_regional, storage};
use super::dialog::{Content, show};
use super::file_dialogs::DATE_LABELS;
use super::tools::shows;
use super::{LANGS, lang_of, save_lang, show_lang};
use crate::preferences::{LEVELS, PAPERS, Preferences, STORAGE_KEY, TEXT_SIZES, THEMES};

/// A page's style sheets' rules for dark mode apply by the system's setting, or always or never
/// for a theme of one's own. The rules themselves change, so each style has one dark version
/// whoever wrote it.
fn show_theme(theme: &str) {
    let get = |object: &JsValue, key: &str| js_sys::Reflect::get(object, &key.into()).unwrap_or(JsValue::UNDEFINED);
    let count = |list: &JsValue| get(list, "length").as_f64().unwrap_or(0.0) as u32;
    let each = |list: &JsValue, i: u32| js_sys::Reflect::get_u32(list, i).unwrap_or(JsValue::UNDEFINED);
    let page = document();
    let sheets = get(&page, "styleSheets");
    let media = match theme {
        "dark" => "all",
        "light" => "not all",
        _ => "(prefers-color-scheme: dark)",
    };
    for i in 0..count(&sheets) {
        // A style sheet from elsewhere (a browser's extension) keeps its rules to itself.
        let rules = get(&each(&sheets, i), "cssRules");
        if rules.is_undefined() {
            continue;
        }
        for j in 0..count(&rules) {
            let rule = each(&rules, j);
            let list = get(&rule, "media");
            let text = get(&list, "mediaText").as_string().unwrap_or_default();
            let marked = get(&rule, "statlabDark").is_truthy();
            if marked || text.contains("prefers-color-scheme: dark") {
                _ = js_sys::Reflect::set(&rule, &"statlabDark".into(), &true.into());
                _ = js_sys::Reflect::set(&list, &"mediaText".into(), &media.into());
            }
        }
    }
    let Some(root) = page.document_element().and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    // Form fields and scroll bars follow the color scheme.
    _ = match theme {
        "system" => root.style().remove_property("color-scheme").map(|_| ()),
        theme => root.style().set_property("color-scheme", theme),
    };
}

/// The whole interface larger, its text with it.
fn show_text_size(size: u32) {
    let Some(root) = document().document_element().and_then(|root| root.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    _ = if size == 100 {
        root.style().remove_property("zoom").map(|_| ())
    } else {
        root.style().set_property("zoom", &format!("{size}%"))
    };
}

/// Shows the page as the preferences say.
pub(crate) fn show_page(preferences: &Preferences) {
    show_theme(preferences.theme);
    show_text_size(preferences.text_size);
}

/// Keeps these preferences and puts them to work.
fn keep(app: App, next: Preferences) {
    if let Some(storage) = storage() {
        // Not remembering them is harmless.
        _ = match next.write() {
            Some(text) => storage.set_item(STORAGE_KEY, &text),
            None => storage.remove_item(STORAGE_KEY),
        };
    }
    show_page(&next);
    let regional = next.regional(browser_regional());
    if app.regional.get_untracked() != regional {
        app.regional.set(regional);
    }
    if !next.remember {
        app.remembered.update_value(|all| all.clear());
    }
    app.preferences.set(next);
}

const THEME_LABELS: [Localized; 3] = [pf::themeSystem, pf::themeLight, pf::themeDark];
const PAPER_LABELS: [Localized; 3] = [pf::paperAuto, ui::reportPaperLetter, ui::reportPaperA4];

/// A list of choices: their values, and their words in the language now.
fn choices(
    app: App,
    label: Localized,
    hint: Option<Localized>,
    options: Vec<(String, Box<dyn Fn() -> String + Send + Sync>)>,
    value: Signal<String>,
    set: impl Fn(String) + 'static,
) -> AnyView {
    let id = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("preference{}", shell.next_id)
    });
    let hint_id = hint.map(|_| format!("{id}-hint"));
    let options = options
        .into_iter()
        .map(|(option, words)| {
            let this = option.clone();
            view! { <option value=option prop:selected=move || value.with(|value| *value == this)>{move || words()}</option> }
        })
        .collect_view();
    view! {
        <div class="field">
            <label for=id.clone() class="field__label">{app.t(label)}</label>
            <select id=id aria-describedby=hint_id.clone() on:change=move |event| set(event_target_value(&event))>{options}</select>
            {hint.map(|hint| view! { <span id=hint_id class="field__hint">{app.t(hint)}</span> })}
        </div>
    }
    .into_any()
}

/// File › Preferences.
pub(crate) fn open(app: App) {
    let owner = app.new_owner();
    let form_id = app.with_shell(|shell| {
        shell.next_id += 1;
        format!("preferences{}", shell.next_id)
    });
    let (draft, lang, name) = owner.with(|| {
        (RwSignal::new(app.preferences.get_untracked()), RwSignal::new(app.lang.get_untracked()), RwSignal::new(app.author.get_untracked()))
    });
    let save = move || {
        app.close("preferences");
        let next = lang.get_untracked();
        if app.lang.get_untracked() != next {
            app.lang.set(next);
            show_lang(next);
            save_lang(next);
        }
        app.set_author(&name.get_untracked());
        keep(app, draft.get_untracked());
    };
    let words = move |text: Localized| Box::new(move || app.t(text)().to_owned()) as Box<dyn Fn() -> String + Send + Sync>;
    let body = {
        let form_id = form_id.clone();
        Box::new(move || {
            let languages = LANGS.iter().map(|&(_, code, own)| (code.to_owned(), Box::new(move || own.to_owned()) as _)).collect();
            let language = choices(
                app,
                pf::language,
                None,
                languages,
                Signal::derive(move || super::code(lang.get()).to_owned()),
                move |chosen| lang.set(lang_of(&chosen).unwrap_or_default()),
            );
            let browser = browser_regional();
            let decimal_name = |decimal: Decimal| if decimal == Decimal::Comma { ui::decimalComma } else { ui::decimalPoint };
            let decimals = vec![
                (String::new(), Box::new(move || app.say(&pf::byBrowser, &[("choice", app.t(decimal_name(browser.decimal))())])) as _),
                (".".to_owned(), words(ui::decimalPoint)),
                (",".to_owned(), words(ui::decimalComma)),
            ];
            let decimal = choices(
                app,
                pf::decimal,
                None,
                decimals,
                Signal::derive(move || {
                    let mark = |decimal| if decimal == Decimal::Comma { "," } else { "." };
                    draft.with(|draft| draft.decimal.map_or("", mark).to_owned())
                }),
                move |chosen| {
                    draft.update(|draft| {
                        draft.decimal = match chosen.as_str() {
                            "." => Some(Decimal::Point),
                            "," => Some(Decimal::Comma),
                            _ => None,
                        };
                    });
                },
            );
            let order_name = |order: DateOrder| DATE_LABELS.iter().find(|(each, ..)| *each == order).map_or(ui::importDates, |(.., label)| *label);
            let mut orders = vec![(
                String::new(),
                Box::new(move || app.say(&pf::byBrowser, &[("choice", app.t(order_name(browser.date_order))())])) as Box<_>,
            )];
            orders.extend(DATE_LABELS.iter().map(|&(_, text, label)| (text.to_owned(), words(label))));
            let dates = choices(
                app,
                pf::dates,
                None,
                orders,
                Signal::derive(move || {
                    let word = |order| DATE_LABELS.iter().find(|(each, ..)| *each == order).map_or("", |(_, text, _)| text);
                    draft.with(|draft| draft.date_order.map_or("", word).to_owned())
                }),
                move |chosen| {
                    draft.update(|draft| draft.date_order = DATE_LABELS.iter().find(|(_, text, _)| *text == chosen).map(|(order, ..)| *order));
                },
            );
            let theme = choices(
                app,
                pf::theme,
                None,
                THEMES.iter().zip(THEME_LABELS).map(|(theme, label)| ((*theme).to_owned(), words(label))).collect(),
                Signal::derive(move || draft.with(|draft| draft.theme.to_owned())),
                move |chosen| draft.update(|draft| draft.theme = THEMES.into_iter().find(|each| *each == chosen).unwrap_or("system")),
            );
            let size = choices(
                app,
                pf::textSize,
                None,
                TEXT_SIZES.iter().map(|&size| (size.to_string(), Box::new(move || format!("{size}%")) as _)).collect(),
                Signal::derive(move || draft.with(|draft| draft.text_size.to_string())),
                move |chosen| draft.update(|draft| draft.text_size = chosen.parse().unwrap_or(100)),
            );
            let level = choices(
                app,
                pf::level,
                Some(pf::offersHint),
                LEVELS.iter().map(|&level| (level.to_string(), Box::new(move || format!("{level}%")) as _)).collect(),
                Signal::derive(move || draft.with(|draft| draft.level.to_string())),
                move |chosen| draft.update(|draft| draft.level = chosen.parse().unwrap_or(95.0)),
            );
            let tests = (1..=8u8)
                .map(|test| {
                    view! {
                        <label>
                            <input
                                type="checkbox"
                                prop:checked=move || draft.with(|draft| draft.tests.contains(&test))
                                on:change=move |event| {
                                    let on = event_target_checked(&event);
                                    draft.update(|draft| {
                                        draft.tests.retain(|other| *other != test);
                                        if on {
                                            draft.tests.push(test);
                                            draft.tests.sort_unstable();
                                        }
                                    });
                                }
                            />
                            {move || format!("{}: {}", app.say(&ui::ccTestNumber, &[("test", &test.to_string())]), app.t(test_text(test))())}
                        </label>
                    }
                })
                .collect_view();
            let paper = choices(
                app,
                pf::paper,
                Some(pf::paperHint),
                PAPERS.iter().zip(PAPER_LABELS).map(|(paper, label)| ((*paper).to_owned(), words(label))).collect(),
                Signal::derive(move || draft.with(|draft| draft.paper.to_owned())),
                move |chosen| draft.update(|draft| draft.paper = PAPERS.into_iter().find(|each| *each == chosen).unwrap_or("auto")),
            );
            let author_id = format!("{form_id}-author");
            let author_hint = format!("{form_id}-author-hint");
            view! {
                <form id=form_id class="tool" on:submit=move |event| {
                    event.prevent_default();
                    save();
                }>
                    <fieldset class="preferences__group">
                        <legend>{app.t(pf::groupLook)}</legend>
                        <div class="tool__row">{language} {theme} {size}</div>
                    </fieldset>
                    <fieldset class="preferences__group">
                        <legend>{app.t(pf::groupWriting)}</legend>
                        <div class="tool__row">{decimal} {dates}</div>
                    </fieldset>
                    <fieldset class="preferences__group">
                        <legend>{app.t(pf::groupDialogs)}</legend>
                        <label class="field field--check field--check-hint">
                            <input
                                type="checkbox"
                                prop:checked=move || draft.with(|draft| draft.remember)
                                on:change=move |event| draft.update(|draft| draft.remember = event_target_checked(&event))
                            />
                            <span>
                                {app.t(pf::remember)}
                                <span class="field__hint">{app.t(pf::rememberHint)}</span>
                            </span>
                        </label>
                        <div class="tool__row">{level}</div>
                        <fieldset class="field field--radios">
                            <legend class="field__label">{app.t(pf::tests)}</legend>
                            {tests}
                        </fieldset>
                    </fieldset>
                    <fieldset class="preferences__group">
                        <legend>{app.t(pf::groupReports)}</legend>
                        <div class="tool__row">
                            {paper}
                            <div class="field">
                                <label for=author_id.clone() class="field__label">{app.t(ui::detailsAuthor)}</label>
                                <input
                                    id=author_id
                                    aria-describedby=author_hint.clone()
                                    maxlength=MAX_AUTHOR.to_string()
                                    autocomplete="name"
                                    use:shows=move || name.get()
                                    on:input=move |event| name.set(event_target_value(&event))
                                />
                                <span id=author_hint class="field__hint">{app.t(ui::detailsAuthorHint)}</span>
                            </div>
                        </div>
                    </fieldset>
                    <p class="field__hint">{app.t(pf::keptHere)}</p>
                </form>
            }
            .into_any()
        }) as Box<dyn FnOnce() -> AnyView>
    };
    let footer = Box::new(move || {
        view! {
            // What StatLab starts with; the language and the name are the person's own, and stay.
            <button type="button" class="button" title=app.t(pf::resetPreferencesTitle) on:click=move |_| draft.set(Preferences::default())>
                {app.t(pf::reset)}
            </button>
            <button type="button" class="button" on:click=move |_| app.close("preferences")>{app.t(ui::cancel)}</button>
            <button type="submit" form=form_id class="button button--primary">{app.t(pf::save)}</button>
        }
        .into_any()
    }) as Box<dyn FnOnce() -> AnyView>;
    show(
        app,
        "preferences",
        owner,
        Content {
            title: Box::new(move || app.t(pf::preferencesTitle)().to_owned()),
            class: "dialog--wide",
            focus_field: true,
            body,
            footer: Some(footer),
            on_close: Rc::new(move || app.close("preferences")),
        },
    );
}
