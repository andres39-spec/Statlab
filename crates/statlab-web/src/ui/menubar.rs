//! The application menu bar, translated from v1's `src/app/MenuBar.tsx`: the WAI-ARIA menubar
//! pattern, with one tab stop, arrow keys between and within menus, Home and End, Escape,
//! type-ahead, and submenus that open on hover or with the Right arrow. The helpers it walks the
//! tree with are in `crate::shell`.

use std::time::Duration;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use statlab_report::examples::menus::{MenuEntry, MenuNode, Submenu};
use statlab_report::i18n::{Lang, strings as ui, translate};
use wasm_bindgen::JsCast;

use crate::shell::{
    Path, aria_shortcut, dotted_id, entries_at, first_focusable, format_shortcut, is_submenu, is_type_ahead, last_focusable,
    match_first_char, next_focusable, node_at, path_key, starts_with,
};

/// How long the pointer must rest on an item before the open submenu changes, so a diagonal move
/// toward an open submenu does not close it on the way across.
const HOVER_DELAY: Duration = Duration::from_millis(150);

/// The menu bar's state, all of it `Copy`, so every handler can hold it.
#[derive(Clone, Copy)]
struct Bar {
    menus: &'static [Submenu],
    lang: Signal<Lang>,
    mac: bool,
    id_base: &'static str,
    bar: NodeRef<html::Ul>,
    /// Open menus: [] none, [i] top menu i, [i, j] also its submenu at j, and so on.
    open_path: RwSignal<Path>,
    /// The menu bar item that holds the menu bar's single tab stop.
    active_top: RwSignal<usize>,
    /// Focus moves after render, once the menu holding the target exists; the count tells one
    /// request from the next.
    focus_request: RwSignal<Option<(u64, Path)>>,
    hover_timer: StoredValue<Option<TimeoutHandle>>,
    /// Open-path key a running hover timer will apply, so pointer moves within one item don't
    /// restart it.
    pending_hover: StoredValue<Option<String>>,
    /// A submenu closed by clicking it again, which resting on it must not reopen until the
    /// pointer moves on.
    closed_by_click: StoredValue<Option<String>>,
    on_select: UnsyncCallback<String>,
}

impl Bar {
    fn is_open(&self) -> bool {
        !self.open_path.with(Vec::is_empty)
    }

    fn item_id(&self, path: &[usize]) -> String {
        format!("{}-{}", self.id_base, path_key(path))
    }

    fn label_of(&self, node: &MenuNode) -> String {
        node.label().get(self.lang.get_untracked()).to_owned()
    }

    fn cancel_hover(&self) {
        if let Some(handle) = self.hover_timer.get_value() {
            handle.clear();
        }
        self.hover_timer.set_value(None);
        self.pending_hover.set_value(None);
    }

    fn set_open_path(&self, path: Path) {
        self.cancel_hover();
        self.open_path.set(path);
    }

    fn focus_path(&self, path: Path) {
        let serial = self.focus_request.with_untracked(|request| request.as_ref().map_or(0, |(serial, _)| serial + 1));
        self.focus_request.set(Some((serial, path)));
    }

    fn neighbour_top(&self, top: usize, step: isize) -> usize {
        let n = self.menus.len() as isize;
        ((top as isize + step + n) % n) as usize
    }

    /// Open the menu of the submenu at `path` and focus its first or last item.
    fn open_menu(&self, path: Path, first: bool) {
        let entries = entries_at(self.menus, &path);
        let index = if first { first_focusable(&entries) } else { last_focusable(&entries) };
        self.set_open_path(path.clone());
        self.active_top.set(path[0]);
        if let Some(index) = index {
            let mut target = path;
            target.push(index);
            self.focus_path(target);
        }
    }

    fn close_all(&self, focus_top: Option<usize>) {
        self.set_open_path(Vec::new());
        if let Some(top) = focus_top {
            self.focus_path(vec![top]);
        }
    }

    /// Close the submenu holding the item at `path` and focus the item that opened it.
    fn close_submenu_of(&self, path: &[usize]) {
        let opener = &path[..path.len() - 1];
        self.set_open_path(opener[..opener.len() - 1].to_vec());
        self.focus_path(opener.to_vec());
    }

    fn activate(&self, path: &[usize]) {
        if !matches!(node_at(self.menus, path), Some(MenuNode::Leaf(_))) {
            return;
        }
        self.close_all(Some(path[0]));
        self.on_select.run(dotted_id(self.menus, path));
    }

    // ---- Menu bar items ----------------------------------------------------------------------

    fn on_top_click(&self, event: &ev::MouseEvent, top: usize) {
        self.active_top.set(top);
        if self.open_path.with_untracked(|open| open.first() == Some(&top)) {
            self.close_all(None);
        } else if event.detail() == 0 {
            // detail is 0 when Enter or Space produced the click: move into the menu.
            self.open_menu(vec![top], true);
        } else {
            self.set_open_path(vec![top]);
        }
    }

    fn on_top_key_down(&self, event: &ev::KeyboardEvent, top: usize) {
        let is_open = self.open_path.with_untracked(|open| !open.is_empty());
        let move_to = |next: usize| {
            if is_open {
                self.open_menu(vec![next], true);
            } else {
                self.active_top.set(next);
                self.focus_path(vec![next]);
            }
        };
        match event.key().as_str() {
            "ArrowRight" => move_to(self.neighbour_top(top, 1)),
            "ArrowLeft" => move_to(self.neighbour_top(top, -1)),
            "Home" => move_to(0),
            "End" => move_to(self.menus.len() - 1),
            "ArrowDown" => self.open_menu(vec![top], true),
            "ArrowUp" => self.open_menu(vec![top], false),
            "Escape" => {
                if !is_open {
                    return;
                }
                self.close_all(Some(top));
            }
            key => {
                if !is_type_ahead(key, event.ctrl_key(), event.meta_key(), event.alt_key()) {
                    return;
                }
                let tops = entries_at(self.menus, &[]);
                let Some(found) = match_first_char(&tops, top, key, |node| self.label_of(node)) else { return };
                move_to(found);
            }
        }
        event.prevent_default();
    }

    // Hover reacts to pointer *movement*, not pointerenter: browsers also fire enter events when a
    // menu opens under a resting pointer, which would steal focus from someone using the keyboard.
    fn on_top_pointer_move(&self, event: &ev::PointerEvent, top: usize) {
        if event.pointer_type() == "touch" || !self.open_path.with_untracked(|open| !open.is_empty() && open[0] != top) {
            return;
        }
        self.set_open_path(vec![top]);
        self.active_top.set(top);
        focus_target(event);
    }

    // ---- Items inside menus ------------------------------------------------------------------

    fn on_item_click(&self, event: &ev::MouseEvent, path: &[usize]) {
        if !is_submenu(self.menus, path) {
            self.activate(path);
        } else if event.detail() == 0 {
            self.open_menu(path.to_vec(), true);
        } else if self.open_path.with_untracked(|open| starts_with(open, path)) {
            // A second click closes the submenu again, as a second click on the menu bar does.
            self.closed_by_click.set_value(Some(path_key(path)));
            self.set_open_path(path[..path.len() - 1].to_vec());
        } else {
            self.closed_by_click.set_value(None);
            self.set_open_path(path.to_vec());
            self.show_submenu(path);
        }
    }

    // ---- Menus taller than the window --------------------------------------------------------

    /// The open menu under the menu bar, which scrolls when it is taller than the window.
    fn open_menu_element(&self) -> Option<web_sys::Element> {
        self.bar.get_untracked()?.query_selector(".menubar__entry > .menu").ok().flatten()
    }

    /// Once a menu is drawn, tell its styles where it starts, so that it ends at the window's foot
    /// however many lines the app bar takes.
    fn measure(&self) {
        let bar = *self;
        request_animation_frame(move || {
            if let Some(menu) = bar.open_menu_element() {
                let style = menu.unchecked_ref::<web_sys::HtmlElement>().style();
                _ = style.set_property("--menu-top", &format!("{}px", menu.get_bounding_client_rect().top()));
            }
        });
    }

    /// A submenu that opened in line below its item may lie past the menu's foot: scroll to it, its
    /// item in view first of all.
    fn show_submenu(&self, path: &[usize]) {
        let (bar, id) = (*self, self.item_id(path));
        request_animation_frame(move || {
            let (Some(menu), Some(item)) = (bar.open_menu_element(), document().get_element_by_id(&id)) else { return };
            let Some(entry) = item.parent_element() else { return };
            let (view, entry) = (menu.get_bounding_client_rect(), entry.get_bounding_client_rect());
            let past = entry.bottom() - view.bottom() + 4.0;
            let above = entry.top() - view.top() - 4.0;
            if past > 0.0 || above < 0.0 {
                menu.set_scroll_top(menu.scroll_top() + past.min(above).round() as i32);
            }
        });
    }

    /// A finger that slides over an open menu scrolls that menu or nothing, never the page behind it.
    /// (`overscroll-behavior` alone holds the page only behind a menu that scrolls.)
    fn on_touch_move(&self, event: &ev::TouchEvent) {
        if self.open_path.with_untracked(Vec::is_empty) || event.touches().length() > 1 {
            return;
        }
        let target = event.target().and_then(|target| target.dyn_into::<web_sys::Node>().ok());
        let scrolls =
            self.open_menu_element().is_some_and(|menu| menu.contains(target.as_ref()) && menu.scroll_height() > menu.client_height());
        if !scrolls && event.cancelable() {
            event.prevent_default();
        }
    }

    fn on_item_key_down(&self, event: &ev::KeyboardEvent, path: &[usize]) {
        let parent = &path[..path.len() - 1];
        let entries = entries_at(self.menus, parent);
        let index = path[path.len() - 1];
        let top = path[0];
        let move_to = |next: Option<usize>| {
            let Some(next) = next else { return };
            self.set_open_path(parent.to_vec());
            let mut target = parent.to_vec();
            target.push(next);
            self.focus_path(target);
        };
        match event.key().as_str() {
            "ArrowDown" => move_to(next_focusable(&entries, index as isize, 1)),
            "ArrowUp" => move_to(next_focusable(&entries, index as isize, -1)),
            "Home" => move_to(first_focusable(&entries)),
            "End" => move_to(last_focusable(&entries)),
            "ArrowRight" => {
                if is_submenu(self.menus, path) {
                    self.open_menu(path.to_vec(), true);
                } else {
                    self.open_menu(vec![self.neighbour_top(top, 1)], true);
                }
            }
            "ArrowLeft" => {
                if path.len() > 2 {
                    self.close_submenu_of(path);
                } else {
                    self.open_menu(vec![self.neighbour_top(top, -1)], true);
                }
            }
            "Escape" => {
                if path.len() > 2 {
                    self.close_submenu_of(path);
                } else {
                    self.close_all(Some(top));
                }
            }
            "Tab" => {
                // Let the browser move focus on, out of the menu bar.
                self.close_all(None);
                return;
            }
            key => {
                if !is_type_ahead(key, event.ctrl_key(), event.meta_key(), event.alt_key()) {
                    return;
                }
                let Some(found) = match_first_char(&entries, index, key, |node| self.label_of(node)) else { return };
                move_to(Some(found));
            }
        }
        event.prevent_default();
    }

    fn on_item_pointer_move(&self, event: &ev::PointerEvent, path: &[usize]) {
        if event.pointer_type() == "touch" {
            return;
        }
        let target = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(target) = &target
            && document().active_element().as_ref() != Some(target.unchecked_ref())
        {
            _ = target.focus();
        }
        if self.closed_by_click.get_value().as_deref() == Some(path_key(path).as_str()) {
            return;
        }
        self.closed_by_click.set_value(None);
        // Resting on a submenu opens it; resting on a command closes its open siblings.
        let target = if is_submenu(self.menus, path) { path.to_vec() } else { path[..path.len() - 1].to_vec() };
        let key = path_key(&target);
        if self.open_path.with_untracked(|open| path_key(open) == key) {
            // Back on the open branch (e.g. reached the submenu diagonally): keep it.
            self.cancel_hover();
            return;
        }
        if self.pending_hover.get_value().as_deref() == Some(key.as_str()) {
            return;
        }
        self.cancel_hover();
        self.pending_hover.set_value(Some(key));
        let bar = *self;
        let handle = set_timeout_with_handle(
            move || {
                bar.pending_hover.set_value(None);
                bar.hover_timer.set_value(None);
                bar.open_path.set(target);
            },
            HOVER_DELAY,
        );
        self.hover_timer.set_value(handle.ok());
    }

    // ---- Rendering ---------------------------------------------------------------------------

    fn render_menu(self, opener: Path) -> AnyView {
        let items = entries_at(self.menus, &opener)
            .into_iter()
            .enumerate()
            .map(|(index, entry)| {
                let node = match entry {
                    MenuEntry::Separator => return view! { <li role="separator" class="menu__separator"></li> }.into_any(),
                    MenuEntry::Leaf(leaf) => MenuNode::Leaf(leaf),
                    MenuEntry::Submenu(submenu) => MenuNode::Submenu(submenu),
                };
                let mut path = opener.clone();
                path.push(index);
                let submenu = matches!(node, MenuNode::Submenu(_));
                let expanded = {
                    let path = path.clone();
                    Memo::new(move |_| submenu && self.open_path.with(|open| starts_with(open, &path)))
                };
                let lang = self.lang;
                let label = node.label();
                let shortcut = match node {
                    MenuNode::Leaf(leaf) if leaf.phase.is_none() => leaf.shortcut,
                    _ => None,
                };
                let phase = match node {
                    MenuNode::Leaf(leaf) => leaf.phase,
                    MenuNode::Submenu(_) => None,
                };
                let end = if submenu {
                    view! { <span class="menu__chevron" aria-hidden="true">"›"</span> }.into_any()
                } else if let Some(phase) = phase {
                    phase_badge(phase, lang).into_any()
                } else if let Some(shortcut) = shortcut {
                    view! { <span class="menu__shortcut" aria-hidden="true">{format_shortcut(shortcut, self.mac)}</span> }.into_any()
                } else {
                    ().into_any()
                };
                let (click, key, hover, child) = (path.clone(), path.clone(), path.clone(), path.clone());
                view! {
                    <li role="none" class="menu__entry">
                        <button
                            type="button"
                            role="menuitem"
                            id=self.item_id(&path)
                            data-menu-path=path_key(&path)
                            tabindex="-1"
                            class="menu__item"
                            aria-haspopup=submenu.then_some("menu")
                            aria-expanded=move || submenu.then(|| expanded.get().to_string())
                            aria-keyshortcuts=shortcut.map(|shortcut| aria_shortcut(shortcut, self.mac))
                            on:click=move |event| self.on_item_click(&event, &click)
                            on:keydown=move |event| self.on_item_key_down(&event, &key)
                            on:pointermove=move |event| self.on_item_pointer_move(&event, &hover)
                        >
                            <span class="menu__label">{move || label.get(lang.get())}</span>
                            {end}
                        </button>
                        {move || expanded.get().then(|| self.render_menu(child.clone()))}
                    </li>
                }
                .into_any()
            })
            .collect_view();
        view! {
            <ul role="menu" aria-labelledby=self.item_id(&opener) class="menu">
                {items}
            </ul>
        }
        .into_any()
    }
}

/// Focus the element an event is on.
fn focus_target(event: &ev::PointerEvent) {
    if let Some(target) = event.current_target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()) {
        _ = target.focus();
    }
}

/// Shows which build phase delivers a command that is not built yet.
fn phase_badge(phase: &'static str, lang: Signal<Lang>) -> impl IntoView {
    let later = phase == "Later";
    view! {
        <span class="menu__phase" aria-hidden="true">
            {move || if later { ui::laterBadge.get(lang.get()).to_owned() } else { phase.to_owned() }}
        </span>
        <span class="sr-only">
            ", "
            {move || {
                if later { ui::laterComing.get(lang.get()).to_owned() } else { translate(&ui::phaseComing, lang.get(), &[("phase", phase)]) }
            }}
        </span>
    }
}

/// The menu bar over `menus`. `on_select` gets the dotted id of the command chosen.
#[component]
pub fn MenuBar(
    menus: &'static [Submenu],
    #[prop(into)] label: Signal<String>,
    lang: Signal<Lang>,
    mac: bool,
    id_base: &'static str,
    on_select: UnsyncCallback<String>,
) -> impl IntoView {
    let bar = Bar {
        menus,
        lang,
        mac,
        id_base,
        bar: NodeRef::new(),
        open_path: RwSignal::new(Vec::new()),
        active_top: RwSignal::new(0),
        focus_request: RwSignal::new(None),
        hover_timer: StoredValue::new(None),
        pending_hover: StoredValue::new(None),
        closed_by_click: StoredValue::new(None),
        on_select,
    };

    Effect::new(move |_| {
        let Some((_, path)) = bar.focus_request.get() else { return };
        let Some(element) = bar.bar.get() else { return };
        let selector = format!("[data-menu-path=\"{}\"]", path_key(&path));
        if let Ok(Some(target)) = element.query_selector(&selector)
            && let Ok(target) = target.dyn_into::<web_sys::HtmlElement>()
        {
            _ = target.focus();
        }
    });

    let open_top = Memo::new(move |_| bar.open_path.with(|open| open.first().copied()));
    Effect::new(move |_| {
        if open_top.get().is_some() {
            bar.measure();
        }
    });

    // A press anywhere outside the menu bar closes its menus.
    let outside: StoredValue<Option<WindowListenerHandle>> = StoredValue::new(None);
    Effect::new(move |_| {
        let open = bar.is_open();
        if let Some(handle) = outside.try_update_value(Option::take).flatten() {
            handle.remove();
        }
        if open {
            let handle = window_event_listener(ev::pointerdown, move |event| {
                let inside = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|target| bar.bar.get_untracked().is_some_and(|element| element.contains(Some(&target))));
                if inside {
                    return;
                }
                bar.cancel_hover();
                bar.open_path.set(Vec::new());
            });
            outside.set_value(Some(handle));
        }
    });
    on_cleanup(move || {
        if let Some(handle) = outside.try_update_value(Option::take).flatten() {
            handle.remove();
        }
        if let Some(Some(handle)) = bar.hover_timer.try_get_value() {
            handle.clear();
        }
    });

    let tops = menus
        .iter()
        .enumerate()
        .map(|(top, menu)| {
            let expanded = Memo::new(move |_| bar.open_path.with(|open| open.first() == Some(&top)));
            let label = menu.label;
            view! {
                <li role="none" class="menubar__entry">
                    <button
                        type="button"
                        role="menuitem"
                        id=bar.item_id(&[top])
                        data-menu-path=path_key(&[top])
                        tabindex=move || if bar.active_top.get() == top { "0" } else { "-1" }
                        class="menubar__item"
                        aria-haspopup="menu"
                        aria-expanded=move || expanded.get().to_string()
                        on:click=move |event| bar.on_top_click(&event, top)
                        on:keydown=move |event| bar.on_top_key_down(&event, top)
                        on:pointermove=move |event| bar.on_top_pointer_move(&event, top)
                    >
                        {move || label.get(lang.get())}
                    </button>
                    {move || expanded.get().then(|| bar.render_menu(vec![top]))}
                </li>
            }
        })
        .collect_view();

    view! {
        <ul
            node_ref=bar.bar
            role="menubar"
            aria-label=move || label.get()
            class="menubar"
            on:touchmove=move |event| bar.on_touch_move(&event)
        >
            {tops}
        </ul>
    }
}
