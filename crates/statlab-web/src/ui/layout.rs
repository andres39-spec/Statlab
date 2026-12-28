//! The page's layout, as v1's `App.tsx` drew it: the app bar, the Output pane and the worksheet
//! (v1's `WorksheetPane.tsx`), the super calculator beside them when it is open, and the status
//! bar; with the keyboard shortcuts, the page's title and the results that follow their data.

use std::any::Any;
use std::rc::Rc;

use js_sys::Function;
use leptos::html;
use leptos::prelude::*;
use statlab_report::i18n::{strings as ui, translate};
use wasm_bindgen::prelude::*;

use super::app::{App, undo_keys};
use super::{get, t};

/// Whether a drag carries files (v1's `carriesFiles`).
fn carries_files(event: &web_sys::DragEvent) -> bool {
    event.data_transfer().is_some_and(|transfer| transfer.types().iter().any(|kind| kind.as_string().as_deref() == Some("Files")))
}

/// Draw the app in `parent`; what keeps it there.
pub(crate) fn mount(app: App, parent: web_sys::HtmlElement) -> Box<dyn Any> {
    let lang = app.lang;
    let sim = super::app::host();
    let (app_bar, status_bar, output, grid, pad, project) =
        (super::app::host(), super::app::host(), super::app::host(), super::app::host(), super::app::host(), super::app::host());
    let (shell_project, shell_update, shell_listeners, mac) =
        app.with_shell(|shell| (shell.project, shell.update, shell.listeners.clone(), shell.mac));
    let id_base: &'static str = app.with_shell(|shell| {
        shell.next_id += 1;
        Box::leak(format!("shell{}", shell.next_id).into_boxed_str())
    });
    let title_id = format!("{id_base}-worksheet");
    let dropping = RwSignal::new(false);
    let share = super::splitter::share();
    let commit = app.env.with_value(|env| env.commit.clone());
    let worksheet_title = title_id.clone();
    let grid_title = title_id.clone();
    let handle = leptos::mount::mount_to(parent, move || {
        // A chosen command runs once the menu bar has given focus back to its menu, so a dialog it
        // opens remembers that menu as where focus returns, and keeps focus itself.
        let on_select = UnsyncCallback::new(move |id: String| {
            leptos::prelude::set_timeout(move || app.command(&id), std::time::Duration::ZERO);
        });
        let updates = app.env.with_value(|env| env.updates.clone());
        let call = move |name: &'static str| {
            let updates = updates.clone();
            let function = Closure::<dyn Fn()>::new(move || {
                if let Ok(method) = get(&updates, name).dyn_into::<Function>() {
                    _ = method.call0(&updates);
                }
            });
            function.into_js_value().unchecked_into::<Function>()
        };
        let (check, apply) = (call("check"), call("apply"));
        view! {
            <div class="app">
                <div class="shell-part" node_ref=app_bar>
                    {super::app_bar(lang, shell_project, mac, id_base, on_select, shell_listeners)}
                </div>
                <main class=move || {
                    let mut class = String::from("workspace");
                    if app.ws_open.get() {
                        class.push_str(" workspace--with-project");
                    }
                    if app.pad.with(|(open, _)| *open) {
                        class.push_str(" workspace--with-pad");
                    }
                    if app.sim.with(|(open, _)| *open) {
                        class.push_str(" workspace--with-sim");
                    }
                    class
                } style=super::splitter::rows(share)>
                    <div class="shell-part" node_ref=output></div>
                    {super::splitter::view(app, share)}
                    <section
                        class=move || if dropping.get() { "pane pane--dropping" } else { "pane" }
                        aria-labelledby=worksheet_title.clone()
                        on:dragover=move |event: web_sys::DragEvent| {
                            if !carries_files(&event) {
                                return;
                            }
                            event.prevent_default();
                            if let Some(transfer) = event.data_transfer() {
                                transfer.set_drop_effect("copy");
                            }
                            dropping.set(true);
                        }
                        on:dragleave=move |event: web_sys::DragEvent| {
                            let section = event.current_target().and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                            let related = event.related_target().and_then(|target| target.dyn_into::<web_sys::Node>().ok());
                            if !section.is_some_and(|section| section.contains(related.as_ref())) {
                                dropping.set(false);
                            }
                        }
                        on:drop=move |event: web_sys::DragEvent| {
                            if !carries_files(&event) {
                                return;
                            }
                            event.prevent_default();
                            dropping.set(false);
                            if let Some(file) = event.data_transfer().and_then(|transfer| transfer.files()).and_then(|files| files.get(0)) {
                                super::project::open_file(app, file, JsValue::NULL);
                            }
                        }
                    >
                        <header class="pane__header">
                            <h2 id=title_id.clone() class="pane__title">{t(ui::worksheet, lang)}</h2>
                            <p class="pane__note">{move || translate(&ui::worksheetHint, lang.get(), &[("undo", undo_keys(mac))])}</p>
                            <p class="pane__notice" role="status">{move || app.notice.get()}</p>
                        </header>
                        <div class="pane__body pane__body--grid">
                            <div class="shell-part" node_ref=grid></div>
                            {move || dropping.get().then(|| view! { <div class="pane__drop" aria-hidden="true">{t(ui::dropHint, lang)}</div> })}
                        </div>
                    </section>
                    <div class="shell-part" node_ref=project></div>
                    <div class="shell-part" node_ref=pad></div>
                    <div class="shell-part" node_ref=sim></div>
                </main>
                <div class="shell-part" node_ref=status_bar>
                    {super::status_bar(lang, shell_update, commit.clone(), check, apply, on_select)}
                </div>
            </div>
        }
    });
    let mut parts: Vec<Box<dyn Any>> = vec![Box::new(handle)];
    if let Some(parent) = output.get_untracked() {
        parts.push(super::output::mount(app, parent.into()));
    }
    if let Some(parent) = grid.get_untracked() {
        parts.push(super::grid::mount(app, parent.into(), grid_title));
    }
    // The super calculator, while it is open; asked for again, it takes focus.
    let calc: StoredValue<Option<super::super_calc::CalcPad>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let (open, _) = app.pad.get();
        let Some(parent) = pad.get() else { return };
        let mounted = calc.with_value(Option::is_some);
        if open && !mounted {
            let next = super::super_calc::mount(app, parent.into());
            calc.set_value(Some(next));
        } else if open {
            calc.with_value(|pad| pad.as_ref().map(super::super_calc::CalcPad::focus));
        } else if mounted {
            let closed = calc.try_update_value(Option::take).flatten();
            if let Some(mut closed) = closed {
                closed.unmount();
            }
        }
    });
    // Help › Simulators' panel, likewise.
    let simulators: StoredValue<Option<super::simulators::Panel>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let (open, _) = app.sim.get();
        let Some(parent) = sim.get() else { return };
        let mounted = simulators.with_value(Option::is_some);
        if open && !mounted {
            let next = super::simulators::mount(app, parent.into());
            simulators.set_value(Some(next));
        } else if open {
            simulators.with_value(|panel| panel.as_ref().map(super::simulators::Panel::focus));
        } else if mounted && let Some(mut closed) = simulators.try_update_value(Option::take).flatten() {
            closed.unmount();
        }
    });
    // The project workspace's pane, while it is open. Closing it puts focus back on the Output pane
    // when focus was inside it.
    let workspace_pane: StoredValue<Option<Box<dyn Any>>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let open = app.ws_open.get();
        let Some(parent) = project.get() else { return };
        let mounted = workspace_pane.with_value(Option::is_some);
        if open && !mounted {
            let next = super::workspace::mount(app, parent.clone().into());
            workspace_pane.set_value(Some(next));
        } else if !open && mounted {
            let parent: web_sys::Node = parent.into();
            let had_focus = document().active_element().is_some_and(|active| parent.contains(Some(&active)));
            drop(workspace_pane.try_update_value(Option::take).flatten());
            if had_focus
                && let Some(title) = document().query_selector(".output").ok().flatten()
                && let Ok(title) = title.dyn_into::<web_sys::HtmlElement>()
            {
                _ = title.focus();
            }
        }
    });
    // The page's title and the app bar show the project's name and whether it has unsaved work.
    Effect::new(move |_| {
        let name = app.project.with(|project| project.as_ref().map(|project| project.name.clone()));
        let dirty = app.project.with(|project| {
            project.as_ref().is_some_and(|project| {
                !std::sync::Arc::ptr_eq(&project.saved.0, &app.sheet.get()) || project.saved.1 != app.output.with(|output| output.revision)
            })
        });
        app.with_shell(|shell| shell.set_project(name, dirty));
    });
    let stop_updates = super::app::follow_updates(app, shell_update);
    // Keyboard shortcuts call the commands; undo and redo reach the worksheet from anywhere but a
    // text field.
    let keys = super::listen_keys(mac, Rc::new(move |id: &str| app.command(id)), Rc::new(move || app.undo()), Rc::new(move || app.redo()));
    parts.push(Box::new(keys));
    parts.push(Box::new(super::live::watch(app)));
    struct Stop(Option<Function>);
    impl Drop for Stop {
        fn drop(&mut self) {
            if let Some(stop) = self.0.take() {
                _ = stop.call0(&JsValue::NULL);
            }
        }
    }
    parts.push(Box::new(Stop(stop_updates)));
    parts.push(Box::new(calc));
    parts.push(Box::new(simulators));
    parts.push(Box::new(workspace_pane));
    Box::new(parts)
}

/// Leave the cell editor so the value being typed is part of what gets saved (v1's
/// `commitPendingEdit`).
pub(crate) fn commit_pending_edit() {
    if let Some(active) = document().active_element()
        && let Ok(input) = active.dyn_into::<web_sys::HtmlInputElement>()
        && input.class_list().contains("ws__editor")
    {
        _ = input.blur();
    }
}

#[allow(dead_code)]
fn unused(_: NodeRef<html::Div>) {}
