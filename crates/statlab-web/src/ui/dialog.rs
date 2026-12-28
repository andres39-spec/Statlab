//! The modal dialog's frame, a translation of v1's src/app/Dialog.tsx: the native <dialog> element,
//! so the browser keeps focus inside, makes the page behind it inert and closes it with Escape. It
//! has a title, a Close button, a body and a footer, into which each dialog draws.

use std::any::Any;
use std::cell::RefCell;

use leptos::html;
use leptos::prelude::*;
use statlab_report::i18n::{Lang, strings as ui};
use wasm_bindgen::prelude::*;

/// An open dialog, until `close`.
#[wasm_bindgen]
pub struct DialogFrame {
    dialog: web_sys::HtmlDialogElement,
    body: web_sys::HtmlElement,
    footer: web_sys::HtmlElement,
    heading: web_sys::HtmlElement,
    /// Where focus was when it opened, to go back to when it closes: the browser would return it
    /// itself, but the dialog is taken out of the page before it closes, so focus would fall to the
    /// page's body instead.
    previous: Option<web_sys::HtmlElement>,
    /// Where the dialog it was opened from returns focus: that dialog may close as this one opens
    /// (Help › Examples asking to save first), taking `previous` out of the page with it.
    fallback: Option<web_sys::HtmlElement>,
    mounted: Option<Box<dyn Any>>,
    _cancel: Option<Closure<dyn FnMut(web_sys::Event)>>,
    /// Brings back a dialog the browser closed on its own.
    forced: Option<Closure<dyn Fn()>>,
}

#[wasm_bindgen]
impl DialogFrame {
    /// Where the dialog's content goes.
    #[wasm_bindgen(getter)]
    pub fn body(&self) -> web_sys::HtmlElement {
        self.body.clone()
    }

    /// Where its buttons go; shown only after `showFooter(true)`.
    #[wasm_bindgen(getter)]
    pub fn footer(&self) -> web_sys::HtmlElement {
        self.footer.clone()
    }

    // The title and the footer change at once, not on the next tick as Leptos's signals would, so
    // the content and the frame around it stay in step.
    #[wasm_bindgen(js_name = setTitle)]
    pub fn set_title(&self, title: String) {
        if self.heading.text_content().as_deref() != Some(title.as_str()) {
            self.heading.set_text_content(Some(&title));
        }
    }

    #[wasm_bindgen(js_name = showFooter)]
    pub fn show_footer(&self, shown: bool) {
        self.footer.set_hidden(!shown);
    }

    /// Moves focus to the body's field marked data-autofocus, or else its first field, instead of
    /// the Close button.
    #[wasm_bindgen(js_name = focusField)]
    pub fn focus_field(&self) {
        let field = self
            .body
            .query_selector("[data-autofocus]")
            .ok()
            .flatten()
            .or_else(|| self.body.query_selector("input, select, textarea, button").ok().flatten());
        if let Some(field) = field.and_then(|field| field.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = field.focus();
        }
    }

    /// Closes the dialog, takes it out of the page and puts focus back where it was.
    pub fn close(&mut self) {
        if let Some(forced) = self.forced.take() {
            let _ = self.dialog.remove_event_listener_with_callback("close", forced.as_ref().unchecked_ref());
        }
        if self.dialog.open() {
            self.dialog.close();
        }
        self.mounted = None;
        self._cancel = None;
        let dialog = self.dialog.clone();
        RETURNS.with_borrow_mut(|returns| returns.retain(|(each, _)| *each != dialog));
        if let Some(previous) = [self.previous.take(), self.fallback.take()].into_iter().flatten().find(|element| element.is_connected()) {
            let _ = previous.focus();
        }
    }
}

/// Opens a dialog titled `title` at the end of the page, with these extra classes; `on_close` is
/// called when the user closes it (Escape or the Close button), and the caller then calls `close`.
pub fn open(owner: &Owner, lang: RwSignal<Lang>, id: String, title: String, class_name: String, on_close: js_sys::Function) -> DialogFrame {
    // Under an owner of its own below the shell's, not whichever happens to be current (a menu's,
    // which goes first), so that what the frame makes goes when it closes.
    let frame_owner = owner.with(Owner::new);
    frame_owner.with(|| open_under(owner, &frame_owner, lang, id, title, class_name, on_close))
}

thread_local! {
    /// Each open dialog and where it returns focus, for a dialog opened from one that is closing.
    static RETURNS: RefCell<Vec<(web_sys::HtmlDialogElement, web_sys::HtmlElement)>> = const { RefCell::new(Vec::new()) };
}

fn open_under(
    owner: &Owner,
    frame_owner: &Owner,
    lang: RwSignal<Lang>,
    id: String,
    title: String,
    class_name: String,
    on_close: js_sys::Function,
) -> DialogFrame {
    let previous = document().active_element().and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    let opener = previous.as_ref().and_then(|element| element.closest("dialog").ok().flatten());
    let fallback = opener.and_then(|opener| {
        RETURNS.with_borrow(|returns| {
            returns
                .iter()
                .find(|(each, _)| AsRef::<JsValue>::as_ref(each) == AsRef::<JsValue>::as_ref(&opener))
                .map(|(_, element)| element.clone())
        })
    });
    let heading_ref = NodeRef::<html::H2>::new();
    let dialog_ref = NodeRef::<html::Dialog>::new();
    let body_ref = NodeRef::<html::Div>::new();
    let footer_ref = NodeRef::<html::Footer>::new();
    let closing = on_close.clone();
    let handle = {
        leptos::mount::mount_to(document().body().expect("the page has a body"), move || {
            let title_id = id.clone();
            view! {
                <dialog node_ref=dialog_ref class=format!("dialog {class_name}") aria-labelledby=title_id>
                    <header class="dialog__header">
                        <h2 node_ref=heading_ref id=id class="dialog__title">
                            {title}
                        </h2>
                        <button
                            type="button"
                            class="dialog__close"
                            aria-label=move || ui::close.get(lang.get())
                            on:click=move |_| {
                                let _ = closing.call0(&JsValue::NULL);
                            }
                        >
                            "×"
                        </button>
                    </header>
                    <div node_ref=body_ref class="dialog__body"></div>
                    <footer node_ref=footer_ref class="dialog__footer" hidden=true></footer>
                </dialog>
            }
        })
    };
    let dialog: web_sys::HtmlDialogElement = dialog_ref.get_untracked().expect("the dialog is drawn");
    // Escape: the owner closes the dialog rather than the browser closing it underneath.
    let cancel = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        event.prevent_default();
        let _ = on_close.call0(&JsValue::NULL);
    });
    let _ = dialog.add_event_listener_with_callback("cancel", cancel.as_ref().unchecked_ref());
    // A second Escape (or Android's back) closes it whatever `cancel` said, when a dialog asks for an
    // answer before it goes: only its owner takes it away, so it comes back.
    let again = dialog.clone();
    let forced = Closure::<dyn Fn()>::new(move || {
        if again.is_connected() && !again.open() {
            let _ = again.show_modal();
        }
    });
    let _ = dialog.add_event_listener_with_callback("close", forced.as_ref().unchecked_ref());
    if !dialog.open() {
        let _ = dialog.show_modal();
    }
    if let Some(returns_to) = previous.clone().or_else(|| fallback.clone()) {
        RETURNS.with_borrow_mut(|returns| returns.push((dialog.clone(), returns_to)));
    }
    DialogFrame {
        body: body_ref.get_untracked().expect("the body is drawn").into(),
        footer: footer_ref.get_untracked().expect("the footer is drawn"),
        heading: heading_ref.get_untracked().expect("the title is drawn").into(),
        dialog,
        previous,
        fallback,
        // The shell's signals (the language) stay while the dialog is open, whatever the page keeps.
        mounted: Some(Box::new((handle, frame_owner.clone(), owner.clone()))),
        _cancel: Some(cancel),
        forced: Some(forced),
    }
}

/// A dialog drawn in Rust (R10): what `show` takes besides the app and its kind.
pub(crate) struct Content {
    /// The title, in the language now.
    pub title: Box<dyn Fn() -> String + Send + Sync>,
    pub class: &'static str,
    /// Give focus to the body's first field rather than the Close button.
    pub focus_field: bool,
    pub body: Box<dyn FnOnce() -> AnyView>,
    pub footer: Option<Box<dyn FnOnce() -> AnyView>>,
    /// Escape, the Close button, and whatever else closes it without acting.
    pub on_close: std::rc::Rc<dyn Fn()>,
}

/// Show a dialog of this kind, in place of the one of the same kind that was open; it stays until
/// `app.close(kind)`. Its views run under their own owner, made here.
pub(crate) fn show(app: super::app::App, kind: &'static str, owner: Owner, content: Content) {
    let Content { title, class, focus_field, body, footer, on_close } = content;
    let (shell_owner, lang, id) = app.with_shell(|shell| {
        shell.next_id += 1;
        (shell.owner.clone(), shell.lang, format!("dialog{}", shell.next_id))
    });
    let closing = Closure::<dyn Fn()>::new(move || on_close());
    let frame =
        open(&shell_owner, lang, format!("{id}-title"), untrack(&title), class.to_owned(), closing.as_ref().clone().unchecked_into());
    let heading = frame.heading.clone();
    let (body_host, footer_host) = (frame.body(), frame.footer());
    let shown_footer = footer.is_some();
    let views = owner.with(|| {
        // The title follows the language.
        Effect::new(move |_| {
            let title = title();
            if heading.text_content().as_deref() != Some(title.as_str()) {
                heading.set_text_content(Some(&title));
            }
        });
        let body = leptos::mount::mount_to(body_host, body);
        let footer = footer.map(|footer| leptos::mount::mount_to(footer_host, footer));
        (body, footer)
    });
    frame.show_footer(shown_footer);
    if focus_field {
        frame.focus_field();
    }
    let keep: Vec<Box<dyn Any>> = vec![Box::new(views), Box::new(owner), Box::new(shell_owner), Box::new(closing)];
    app.show(kind, Box::new(super::tools::Open { frame, _mounted: keep }));
}
