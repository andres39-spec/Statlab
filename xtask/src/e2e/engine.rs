//! The engine's worker as the app uses it (statlab-web's `ui/engine.rs`, v1's `engine.ts`): made
//! when an analysis first needs it, each answer matched to its request, a crashed worker replaced,
//! and a worker the Rust engine stopped in replaced with what it had not answered (v1's
//! src/engine/engine.test.ts, which ran it on a stand-in worker; here the worker is the page's own,
//! with answers and crashes sent as the worker would send them).

use serde_json::{Value, json};

use super::{Name, Page, Setup, Site, Test, entries, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("engine: start its worker only when an analysis first needs it, and keep it", starts_when_needed),
    ("engine: match each answer to its request", matches_answers),
    ("engine: say when the engine could not load", could_not_load),
    ("engine: fail every waiting run when the worker crashes, and start a new worker next time", crash),
    ("engine: replace a worker the engine stopped, sending it what is still waiting", restart),
    ("engine: ignore what a replaced worker still sends", stale),
];

fn sheet() -> Value {
    json!([{ "name": "Diameter", "type": "numeric", "values": [10.2, 9.8, 10] }])
}

fn open(site: &Site) -> Result<Page> {
    let mut page = site.open(Setup::default().worksheet(sheet()))?;
    page.wait_eq("10.2".to_owned(), |page| super::cell(page, 0, 0))?;
    Ok(page)
}

/// Run Descriptive statistics on C1 and wait for its entry: the n-th.
fn run(page: &mut Page, n: usize) -> Result<()> {
    let dialog = open_dialog(page, &["Stat", "Basic Statistics", "Descriptive statistics"], "Descriptive statistics")?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    if page.selected(list)?.is_empty() {
        page.pick_options(list, &["C1 Diameter"], true)?;
    }
    press_button(page, Some(dialog), "OK")?;
    page.wait_for("the dialog to close", |page| Ok(page.query(None, "dialog", Name::Any)?.is_none()))?;
    page.wait_eq(n, |page| Ok(entries(page)?.len()))
}

/// Each entry's state: "busy", "table" (a result), or the text of its alert.
fn states(page: &mut Page) -> Result<Vec<String>> {
    let mut states = Vec::new();
    for entry in entries(page)? {
        states.push(if page.attr(entry, "aria-busy")?.as_deref() == Some("true") {
            "busy".to_owned()
        } else if let Some(alert) = page.query(Some(entry), "alert", Name::Any)? {
            page.text(alert)?
        } else if page.query(Some(entry), "table", Name::Any)?.is_some() {
            "table".to_owned()
        } else {
            page.text(entry)?
        });
    }
    Ok(states)
}

fn wait_states(page: &mut Page, expected: &[&str]) -> Result<()> {
    let expected: Vec<String> = expected.iter().map(|state| (*state).to_owned()).collect();
    page.wait_eq(expected, states)
}

/// The workers made so far, whether each was terminated, and the ids of the requests sent.
fn workers(page: &mut Page) -> Result<(Vec<bool>, Vec<u64>)> {
    let terminated = page.eval("e2e.workers.map((worker) => worker.terminated)")?;
    let ids = page.eval("e2e.requests.map((request) => request.id)")?;
    Ok((serde_json::from_value(terminated).map_err(|e| e.to_string())?, serde_json::from_value(ids).map_err(|e| e.to_string())?))
}

fn starts_when_needed(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.settle()?;
    assert_eq!(workers(&mut page)?, (vec![], vec![]));
    run(&mut page, 1)?;
    wait_states(&mut page, &["table"])?;
    run(&mut page, 2)?;
    wait_states(&mut page, &["table", "table"])?;
    assert_eq!(workers(&mut page)?, (vec![false], vec![1, 2]));
    page.no_errors()
}

fn matches_answers(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.eval("e2e.hold = true")?;
    run(&mut page, 1)?;
    run(&mut page, 2)?;
    // The second request is answered first, with the error a command can give.
    page.eval("e2e.reply(0, { type: 'error', id: 2, message: 'The Rust engine has no command named b.' })")?;
    wait_states(&mut page, &["busy", "The engine reported an error: The Rust engine has no command named b."])?;
    page.eval("e2e.release()")?;
    wait_states(&mut page, &["table", "The engine reported an error: The Rust engine has no command named b."])?;
    page.no_errors()
}

fn could_not_load(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.eval("e2e.hold = true")?;
    run(&mut page, 1)?;
    page.eval("e2e.reply(0, { type: 'error', id: 1, message: 'Failed to fetch', start: true })")?;
    wait_states(
        &mut page,
        &[
            "The analysis engine could not start (Failed to fetch). Check your connection and try again: StatLab needs to be online the first time to keep the engine for offline use.",
        ],
    )?;
    assert_eq!(workers(&mut page)?.0, [false]);
    page.no_errors()
}

fn crash(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.eval("e2e.hold = true")?;
    run(&mut page, 1)?;
    run(&mut page, 2)?;
    page.eval("e2e.crash(0, 'out of memory')")?;
    let failed = "The analysis engine could not start (out of memory). Check your connection and try again: StatLab needs to be online the first time to keep the engine for offline use.";
    wait_states(&mut page, &[failed, failed])?;
    assert_eq!(workers(&mut page)?.0, [true]);
    page.eval("e2e.held.length = 0; e2e.hold = false")?;
    run(&mut page, 3)?;
    wait_states(&mut page, &[failed, failed, "table"])?;
    assert_eq!(workers(&mut page)?, (vec![true, false], vec![1, 2, 3]));
    page.no_errors()
}

fn restart(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.eval("e2e.hold = true")?;
    run(&mut page, 1)?;
    run(&mut page, 2)?;
    page.eval("e2e.reply(0, { type: 'error', id: 1, message: 'unreachable', restart: true })")?;
    wait_states(&mut page, &["The engine reported an error: unreachable", "busy"])?;
    // The new worker gets request 2 again.
    assert_eq!(workers(&mut page)?, (vec![true, false], vec![1, 2, 2]));
    page.eval("e2e.release()")?;
    wait_states(&mut page, &["The engine reported an error: unreachable", "table"])?;
    page.no_errors()
}

fn stale(site: &Site) -> Result<()> {
    let mut page = open(site)?;
    page.eval("e2e.hold = true")?;
    run(&mut page, 1)?;
    run(&mut page, 2)?;
    page.eval("e2e.reply(0, { type: 'error', id: 1, message: 'unreachable', restart: true })")?;
    page.wait_eq(2, |page| Ok(page.eval("e2e.workers.length")?.as_u64().unwrap_or(0)))?;
    page.eval("e2e.reply(0, { type: 'error', id: 2, message: 'stale' })")?;
    page.settle()?;
    wait_states(&mut page, &["The engine reported an error: unreachable", "busy"])?;
    page.eval("e2e.release()")?;
    wait_states(&mut page, &["The engine reported an error: unreachable", "table"])?;
    page.no_errors()
}
