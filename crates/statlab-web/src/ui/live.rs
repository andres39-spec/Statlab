//! Results that follow their data, a translation of v1's `src/app/useLiveResults.ts`. After each
//! pause in editing, every result that knows its settings compares its data's fingerprint with the
//! columns it reads; one whose data changed runs again in place (when Follow data is on, or when
//! the user presses Update), keeping its old result on show until the new one arrives.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use leptos::prelude::*;
use statlab_data::json::{self, Js};
use statlab_data::source::data_fingerprint;
use statlab_report::scripts::analyses::{AnalysisRun, Rerun, rerun};

use super::app::{App, failed, fields, now_iso, text, with_field};

/// How long the worksheet must stay still before results are checked, so typing does not rerun on
/// every key.
const CHECK_DELAY_MS: u64 = 500;

/// Whether a result still matches its data; results that do are not in the map.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Freshness {
    /// Its data changed; Update runs it again.
    Changed,
    Updating,
    /// Columns it reads were renamed or deleted.
    Missing(Vec<String>),
    /// Its saved settings are not ones this StatLab can run.
    Invalid,
}

thread_local! {
    /// The results running again now, and those whose saved settings this StatLab cannot read.
    static UPDATING: RefCell<HashSet<String>> = RefCell::default();
    static INVALID: RefCell<HashSet<String>> = RefCell::default();
}

fn mark(app: App, id: &str, state: Option<Freshness>) {
    app.freshness.update(|freshness| match state {
        Some(state) => _ = freshness.insert(id.to_owned(), state),
        None => _ = freshness.remove(id),
    });
}

/// The text order of v1's Sort, for the reruns' builders.
fn natural() -> impl Fn(&str, &str) -> std::cmp::Ordering {
    super::sheet::natural_order()
}

/// The engine's command and input that computed a result, worked out again from its settings on the
/// worksheet as it is now: only while the result is up to date, so the input is the one it had.
pub(crate) fn engine_input(app: App, id: &str) -> Option<(String, serde_json::Value)> {
    if app.freshness.with_untracked(|freshness| freshness.contains_key(id)) {
        return None;
    }
    let entry = app.output.with_untracked(|output| output.entries.iter().find(|entry| json::text(entry.get("id")) == Some(id)).cloned())?;
    let source = entry.get("source")?;
    let analysis = json::text(entry.get("analysis"))?.to_owned();
    let settings = source.get("settings").cloned().unwrap_or(Js::Null);
    let worksheet = app.worksheet();
    // The data must be what the result was computed on, even before the next check marks it.
    let columns: Vec<String> = json::array(source.get("columns"))
        .unwrap_or_default()
        .iter()
        .filter_map(|name| json::text(Some(name)))
        .map(str::to_owned)
        .collect();
    if data_fingerprint(&worksheet, &columns).ok().as_deref() != json::text(source.get("data")) {
        return None;
    }
    match rerun(&analysis, &settings, &worksheet, app.regional.get_untracked(), &natural()) {
        Ok(Rerun::Run(run)) => Some((run.command, run.input)),
        _ => None,
    }
}

/// Run a result again on the worksheet as it is now.
pub(crate) fn rerun_entry(app: App, id: &str) {
    let entry = app.output.with_untracked(|output| output.entries.iter().find(|entry| json::text(entry.get("id")) == Some(id)).cloned());
    let Some(entry) = entry else { return };
    let source = entry.get("source").cloned();
    if UPDATING.with_borrow(|updating| updating.contains(id)) || json::text(entry.get("kind")) != Some("analysis") || source.is_none() {
        return;
    }
    let Some(source) = source else { return };
    UPDATING.with_borrow_mut(|updating| updating.insert(id.to_owned()));
    mark(app, id, Some(Freshness::Updating));
    let analysis = json::text(entry.get("analysis")).unwrap_or_default().to_owned();
    let order = natural();
    let settings = source.get("settings").cloned().unwrap_or(Js::Null);
    let outcome = rerun(&analysis, &settings, &app.worksheet(), app.regional.get_untracked(), &order);
    let done = |id: &str| UPDATING.with_borrow_mut(|updating| updating.remove(id));
    let run = match outcome {
        Ok(Rerun::Run(run)) => run,
        Ok(Rerun::Missing(columns)) => {
            done(id);
            return mark(app, id, Some(Freshness::Missing(columns)));
        }
        Ok(Rerun::Invalid) => {
            done(id);
            INVALID.with_borrow_mut(|invalid| invalid.insert(id.to_owned()));
            return mark(app, id, Some(Freshness::Invalid));
        }
        Err(_) => {
            done(id);
            return mark(app, id, Some(Freshness::Changed));
        }
    };
    let id = id.to_owned();
    compute(app, *run, move |finished| put(app, &id, &finished));
}

/// Run a result again with the settings its Edit settings dialog gave, in its place, keeping it on
/// show until the new one arrives; Undo puts the old one back. The Assistant's report card on it
/// checks it again as it now is, and both change at once.
pub(crate) fn edit_entry(app: App, id: &str, run: AnalysisRun) {
    app.ran_analysis(&run.id, &run.source, id);
    let updating = |id: &str| {
        UPDATING.with_borrow_mut(|updating| updating.insert(id.to_owned()));
        INVALID.with_borrow_mut(|invalid| invalid.remove(id));
        mark(app, id, Some(Freshness::Updating));
    };
    updating(id);
    let card = card_of(app, id, &run);
    let id = id.to_owned();
    match card {
        None => compute(app, run, move |finished| {
            app.keep_for_undo(&[&id]);
            put(app, &id, &finished);
        }),
        Some((card, Ok(check))) => {
            updating(&card);
            compute(app, *check, move |checked| {
                compute(app, run, move |finished| {
                    app.keep_for_undo(&[&id, &card]);
                    put(app, &id, &finished);
                    put(app, &card, &checked);
                });
            });
        }
        Some((card, Err(why))) => compute(app, run, move |finished| {
            app.keep_for_undo(&[&id, &card]);
            put(app, &id, &finished);
            // It can say nothing of the result as it is, and must not go on speaking of the old one.
            let status = fields(vec![("state", text("failed")), ("reason", text("python")), ("message", text(why))]);
            app.update(&card, |item| with_field(item, "status", status));
        }),
    }
}

/// The report card that checked a result as it was (the next one after it in Output), and the card's
/// run on the result as `run` makes it, or why it has none.
fn card_of(app: App, id: &str, run: &AnalysisRun) -> Option<(String, Result<Box<AnalysisRun>, String>)> {
    let (card, area, settings) = app.output.with_untracked(|output| {
        let at = output.entries.iter().position(|entry| json::text(entry.get("id")) == Some(id))?;
        let was = output.entries[at].get("source")?.get("settings")?;
        output.entries[at + 1..].iter().find_map(|entry| {
            let area = json::text(entry.get("analysis")).filter(|area| area.starts_with("assistant."))?;
            let settings = entry.get("source")?.get("settings")?;
            let step = settings.get("analysis")?;
            (json::text(step.get("command")) == Some(run.id.as_str()) && step.get("settings") == Some(was))
                .then(|| Some((json::text(entry.get("id"))?.to_owned(), area.to_owned(), settings.clone())))?
        })
    })?;
    let step = with_field(settings.get("analysis")?, "settings", run.source.get("settings")?.clone());
    let settings = with_field(&settings, "analysis", step);
    let check = match rerun(&area, &settings, &app.worksheet(), app.regional.get_untracked(), &natural()) {
        Ok(Rerun::Run(run)) => Ok(run),
        Ok(_) => Err(String::new()),
        Err(why) => Err(why),
    };
    Some((card, check))
}

/// An analysis the engine has answered, and the status its entry takes.
struct Finished {
    run: AnalysisRun,
    status: Js,
}

/// Run an analysis and hand on what it gives.
fn compute(app: App, run: AnalysisRun, then: impl FnOnce(Finished) + 'static) {
    let engine = app.env.with_value(|env| env.engine.clone());
    engine.run_rust(&run.command.clone(), &run.input.clone(), move |outcome| {
        let status = match outcome {
            Ok(value) => match run.read(Some(&value)) {
                Some(result) => fields(vec![("state", text("done")), ("result", result)]),
                None => fields(vec![("state", text("failed")), ("reason", text("result")), ("message", text(""))]),
            },
            Err(error) => failed(&error),
        };
        then(Finished { run, status });
    });
}

/// Put what an analysis gave in its entry's place.
fn put(app: App, id: &str, finished: &Finished) {
    app.update(id, |item| {
        if json::text(item.get("kind")) != Some("analysis") {
            return item.clone();
        }
        let item = with_field(item, "code", text(&finished.run.script.code));
        let item = with_field(&item, "fileName", text(finished.run.file_name));
        let item = with_field(&item, "source", finished.run.source.clone());
        let item = with_field(&item, "status", finished.status.clone());
        with_field(&item, "updatedAt", text(now_iso()))
    });
    mark(app, id, None);
    UPDATING.with_borrow_mut(|updating| updating.remove(id));
}

/// Check the results after each pause in editing; what keeps the check going.
pub(crate) fn watch(app: App) -> impl std::any::Any {
    let timer: Rc<RefCell<Option<TimeoutHandle>>> = Rc::default();
    let pending = Rc::clone(&timer);
    Effect::new(move |_| {
        app.output.track();
        app.sheet.track();
        let follow = app.follow.get();
        if let Some(previous) = pending.borrow_mut().take() {
            previous.clear();
        }
        let check = move || {
            let worksheet = app.worksheet();
            let mut next = HashMap::new();
            let mut reruns = Vec::new();
            app.output.with_untracked(|output| {
                for entry in &output.entries {
                    let (Some(id), Some(source)) = (json::text(entry.get("id")), entry.get("source")) else { continue };
                    if json::text(entry.get("kind")) != Some("analysis") || json::is(json::get(entry.get("status"), "state"), "running") {
                        continue;
                    }
                    if UPDATING.with_borrow(|updating| updating.contains(id)) {
                        next.insert(id.to_owned(), Freshness::Updating);
                        continue;
                    }
                    let columns: Vec<String> = json::array(source.get("columns"))
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|name| json::text(Some(name)))
                        .map(str::to_owned)
                        .collect();
                    match data_fingerprint(&worksheet, &columns) {
                        Err(missing) => _ = next.insert(id.to_owned(), Freshness::Missing(missing)),
                        Ok(data) if Some(data.as_str()) != json::text(source.get("data")) => {
                            if INVALID.with_borrow(|invalid| invalid.contains(id)) {
                                next.insert(id.to_owned(), Freshness::Invalid);
                            } else if follow {
                                next.insert(id.to_owned(), Freshness::Updating);
                                reruns.push(id.to_owned());
                            } else {
                                next.insert(id.to_owned(), Freshness::Changed);
                            }
                        }
                        Ok(_) => {}
                    }
                }
            });
            app.freshness.set(next);
            for id in reruns {
                rerun_entry(app, &id);
            }
        };
        *pending.borrow_mut() = set_timeout_with_handle(check, Duration::from_millis(CHECK_DELAY_MS)).ok();
    });
    struct Stop(Rc<RefCell<Option<TimeoutHandle>>>);
    impl Drop for Stop {
        fn drop(&mut self) {
            if let Some(timer) = self.0.borrow_mut().take() {
                timer.clear();
            }
        }
    }
    Stop(timer)
}
