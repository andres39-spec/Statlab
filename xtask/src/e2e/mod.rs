//! `cargo xtask e2e [filter…]`: the end-to-end tests. They serve the built site (`cargo xtask
//! build` first) as Cloudflare does, start Chromium headless, and run each test in a browser context
//! of its own, as a fresh visitor, several at a time. A filter runs only the tests whose names
//! contain it.

pub(crate) mod cdp;
mod page;
mod plant_floor;
mod power;

// P10: heatmap, correlogram and tabulated statistics.
mod advanced_graphs;
mod analyses;
mod anom;
mod anova;
mod app;
mod assistant;
mod association;
mod autosave;
mod basic;
mod brushing;
mod calc;
mod capability_more;
mod correlogram;
mod demos;
mod designs;
mod dialogs;
mod dominant_cause;
mod end_count;
mod engine;
mod equal_variances;
mod equivalence;
mod factor_plots;
mod files;
mod first;
mod gage;
mod graph_builder;
mod graphs;
// P10: the parallel coordinates, binned scatter and wafer plots.
mod advanced_plots;
mod grid;
mod hazard;
mod learning;
mod live;
// P11: ordinal and nominal logistic regression, Dunnett and Hsu MCB.
mod logits;
mod means;
mod menubar;
// P11: the mixed effects model and the expanded gage R&R.
mod mixed;
// P9: principal components and item analysis.
mod multivariate_pca_item;
// P11: MANOVA and the multivariate methods.
mod multi;
// P12: the decision tree.
mod decision_tree;
// P12: the random forest.
// P12: gradient boosting.
mod gradient_boosting;
// P12: model comparison.
mod model_comparison;
mod nonparametrics;
mod pre_control_oee;
mod random_forest;
// P9: trend analysis and decomposition.
// P9: cluster observations and cluster variables.
mod cluster;
// P9: moving average, single and double exponential smoothing.
mod projects;
mod quality;
mod rare_multivariate;
mod recipes;
mod regression;
// P11: nonlinear, orthogonal and partial least squares regression.
mod curves;
// P10: dialogs that remember and Edit settings.
mod history;
mod preferences;
mod remember;
mod resampling;
mod shell;
mod simulators;
mod smoothing;
mod special_charts;
mod tables;
mod time_series_trend;
mod time_weighted;
mod tolerance_sampling;
mod tools;
mod updates;
mod variation;
mod vda5_acceptance;
mod workspace;
// P9: Winters' method.
mod winters;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
mod arima;
// P11: the distribution analysis of life data.
mod life_distribution;
// P11: accelerated life testing, regression with life data and probit analysis.
mod accel;
// P11: test plans, warranty analysis and the stability study.
mod plans;
// P11: distribution identification, Johnson and automated capability.
mod fields;
mod fits;

use std::net::TcpListener;
use std::panic::AssertUnwindSafe;
use std::sync::Mutex;
use std::time::Instant;

pub use page::{El, Name, Page, Setup};

use crate::Result;
use crate::build::DIST;

/// What a test gets: the browser's address and the site's.
pub struct Site {
    address: String,
    base: String,
}

impl Site {
    /// A new page of the site, as a fresh visitor opens it.
    pub fn open(&self, setup: Setup) -> Result<Page> {
        Page::open(&self.address, &self.base, setup)
    }
}

/// The text of a worksheet cell (rows and columns from 0), once the grid draws it.
pub fn cell(page: &mut Page, row: usize, col: usize) -> Result<String> {
    let grid = page.find(None, "grid", Name::Is("Worksheet"))?;
    match page.css_one(Some(grid), &format!("[data-row=\"{row}\"][data-col=\"{col}\"]"))? {
        Some(cell) => page.text(cell),
        None => Err(format!("no cell at row {row}, column {col}")),
    }
}

/// A column's first `rows` cells.
pub fn column(page: &mut Page, col: usize, rows: usize) -> Result<Vec<String>> {
    (0..rows).map(|row| cell(page, row, col)).collect()
}

/// Wait until a column's first cells read as given.
pub fn wait_column(page: &mut Page, col: usize, expected: &[&str]) -> Result<()> {
    let expected: Vec<String> = expected.iter().map(|text| (*text).to_owned()).collect();
    let rows = expected.len();
    page.wait_eq(expected, |page| column(page, col, rows))
}

/// The worksheet's cell element.
pub fn cell_el(page: &mut Page, row: usize, col: usize) -> Result<El> {
    let grid = page.find(None, "grid", Name::Is("Worksheet"))?;
    page.css_one(Some(grid), &format!("[data-row=\"{row}\"][data-col=\"{col}\"]"))?
        .ok_or_else(|| format!("no cell at row {row}, column {col}"))
}

/// The Output pane, in either language.
pub fn output(page: &mut Page) -> Result<El> {
    let logs = page.all_named(None, "log", Name::Any)?;
    logs.into_iter()
        .find(|(_, name)| name == "Output" || name == "Resultados")
        .map(|(log, _)| log)
        .ok_or_else(|| "no Output pane".to_owned())
}

/// The Output pane's entries.
pub fn entries(page: &mut Page) -> Result<Vec<El>> {
    let log = output(page)?;
    page.all(Some(log), "article", Name::Any)
}

/// The text of the Output pane's last entry.
pub fn last_entry(page: &mut Page) -> Result<String> {
    let entries = entries(page)?;
    match entries.last() {
        Some(entry) => page.text(*entry),
        None => Ok(String::new()),
    }
}

/// The engine requests the page has sent (`{ type: "rust", id, call: { command, input } }`).
pub fn requests(page: &mut Page) -> Result<Vec<serde_json::Value>> {
    Ok(page.eval("e2e.requests")?.as_array().cloned().unwrap_or_default())
}

/// The last engine request's call.
pub fn last_call(page: &mut Page) -> Result<serde_json::Value> {
    requests(page)?.last().map(|request| request["call"].clone()).ok_or_else(|| "no engine request".to_owned())
}

/// Open a Stat or Graph command's dialog from the menus, each item by the start of its name.
pub fn open_dialog(page: &mut Page, path: &[&str], title: &str) -> Result<El> {
    page.menu(path)?;
    page.find(None, "dialog", Name::Is(title))
}

/// Click a button in an element by its name.
pub fn press_button(page: &mut Page, root: Option<El>, name: &str) -> Result<()> {
    let button = page.find(root, "button", Name::Is(name))?;
    page.click(button)
}

/// Type into a text field found by its name.
pub fn type_into(page: &mut Page, root: El, name: &str, text: &str) -> Result<El> {
    let field = page.find(Some(root), "textbox", Name::Is(name))?;
    page.fill(field, text)?;
    Ok(field)
}

/// The Output pane's only entry once the engine has answered (no longer busy).
pub fn finished_entry(page: &mut Page) -> Result<El> {
    let mut found = None;
    page.wait_for("the analysis to finish", |page| {
        let entries = entries(page)?;
        let Some(last) = entries.last() else { return Ok(false) };
        found = Some(*last);
        Ok(page.attr(*last, "aria-busy")?.as_deref() != Some("true"))
    })?;
    found.ok_or_else(|| "no entry".to_owned())
}

/// A record autosave last stored in IndexedDB (`worksheet` or `session`), as JSON text
/// (localStorage keeps a backup only until that write ends).
pub fn stored(page: &mut Page, key: &str) -> Result<String> {
    let saved = page.eval(&format!(
        "new Promise((done) => {{ const open = indexedDB.open('statlab'); \
         open.onerror = () => done(''); \
         open.onsuccess = () => {{ try {{ const read = open.result.transaction('autosave').objectStore('autosave').get('{key}'); \
         read.onsuccess = () => {{ open.result.close(); const value = read.result ?? ''; done(typeof value === 'string' ? value : JSON.stringify(value)) }}; \
         read.onerror = () => done('') }} catch {{ done('') }} }} }})"
    ))?;
    Ok(saved.as_str().unwrap_or_default().to_owned())
}

/// The project's session as autosave last stored it.
pub fn stored_session(page: &mut Page) -> Result<String> {
    stored(page, "session")
}

/// The text of a table's rows, each row's cells joined.
pub fn rows(page: &mut Page, table: El) -> Result<Vec<String>> {
    let rows = page.all(Some(table), "row", Name::Any)?;
    page.texts(&rows)
}

/// Whether `actual` has everything `expected` has, as Vitest's `toMatchObject`: objects may have
/// more keys, arrays match element by element.
pub fn matches(actual: &serde_json::Value, expected: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (actual, expected) {
        (Value::Object(actual), Value::Object(expected)) => {
            expected.iter().all(|(key, value)| actual.get(key).is_some_and(|found| matches(found, value)))
        }
        (Value::Array(actual), Value::Array(expected)) => {
            actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, e)| matches(a, e))
        }
        (Value::Number(a), Value::Number(e)) => a.as_f64() == e.as_f64(),
        _ => actual == expected,
    }
}

/// Fail unless `actual` matches `expected` as `matches` does.
pub fn assert_matches(actual: &serde_json::Value, expected: &serde_json::Value) -> Result<()> {
    if matches(actual, expected) { Ok(()) } else { Err(format!("{actual}\ndoes not match\n{expected}")) }
}

/// A first visit in the United States: decimal points and dates month first.
pub fn us() -> Setup {
    Setup::default()
}

/// A first visit in Mexico with the interface in English: decimal points and dates day first.
pub fn mx() -> Setup {
    Setup::default().locale("es-MX").store("statlab.lang", "en")
}

/// A first visit in Spain with the interface in English: decimal commas and dates day first.
pub fn es() -> Setup {
    Setup::default().locale("es-ES").store("statlab.lang", "en")
}

pub type Test = (&'static str, fn(&Site) -> Result<()>);

fn tests() -> Vec<Test> {
    let mut tests = Vec::new();
    tests.extend_from_slice(app::TESTS);
    tests.extend_from_slice(menubar::TESTS);
    tests.extend_from_slice(dialogs::TESTS);
    tests.extend_from_slice(calc::TESTS);
    tests.extend_from_slice(grid::TESTS);
    tests.extend_from_slice(analyses::TESTS);
    tests.extend_from_slice(means::TESTS);
    tests.extend_from_slice(basic::TESTS);
    tests.extend_from_slice(brushing::TESTS);
    tests.extend_from_slice(association::TESTS);
    tests.extend_from_slice(regression::TESTS);
    // P11: ordinal and nominal logistic regression, Dunnett and Hsu MCB.
    tests.extend_from_slice(logits::TESTS);
    // P11: the mixed effects model and the expanded gage R&R.
    tests.extend_from_slice(mixed::TESTS);
    tests.extend_from_slice(curves::TESTS);
    // P10: dialogs that remember and Edit settings.
    tests.extend_from_slice(remember::TESTS);
    tests.extend_from_slice(preferences::TESTS);
    tests.extend_from_slice(history::TESTS);
    tests.extend_from_slice(special_charts::TESTS);
    tests.extend_from_slice(rare_multivariate::TESTS);
    tests.extend_from_slice(capability_more::TESTS);
    tests.extend_from_slice(tolerance_sampling::TESTS);
    tests.extend_from_slice(vda5_acceptance::TESTS);
    tests.extend_from_slice(dominant_cause::TESTS);
    tests.extend_from_slice(variation::TESTS);
    tests.extend_from_slice(pre_control_oee::TESTS);
    // P9: trend analysis and decomposition.
    tests.extend_from_slice(time_series_trend::TESTS);
    // P9: cluster observations and cluster variables.
    tests.extend_from_slice(cluster::TESTS);
    // P9: principal components and item analysis.
    tests.extend_from_slice(multivariate_pca_item::TESTS);
    // P11: MANOVA and the multivariate methods.
    tests.extend_from_slice(multi::TESTS);
    // P12: the decision tree.
    tests.extend_from_slice(decision_tree::TESTS);
    // P12: the random forest.
    tests.extend_from_slice(random_forest::TESTS);
    // P12: gradient boosting.
    tests.extend_from_slice(gradient_boosting::TESTS);
    // P12: model comparison.
    tests.extend_from_slice(model_comparison::TESTS);
    // P9: moving average, single and double exponential smoothing.
    tests.extend_from_slice(smoothing::TESTS);
    tests.extend_from_slice(end_count::TESTS);
    // P11: Cox regression and repairable systems.
    tests.extend_from_slice(hazard::TESTS);
    tests.extend_from_slice(time_weighted::TESTS);
    tests.extend_from_slice(correlogram::TESTS);
    // P9: Winters' method.
    tests.extend_from_slice(winters::TESTS);
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    tests.extend_from_slice(arima::TESTS);
    // P11: the distribution analysis of life data.
    tests.extend_from_slice(life_distribution::TESTS);
    // P11: accelerated life testing, regression with life data and probit analysis.
    tests.extend_from_slice(accel::TESTS);
    // P11: test plans, warranty analysis and the stability study.
    tests.extend_from_slice(plans::TESTS);
    // P11: distribution identification, Johnson and automated capability.
    tests.extend_from_slice(fields::TESTS);
    tests.extend_from_slice(fits::TESTS);
    tests.extend_from_slice(assistant::TESTS);
    tests.extend_from_slice(anom::TESTS);
    tests.extend_from_slice(equal_variances::TESTS);
    tests.extend_from_slice(gage::TESTS);
    tests.extend_from_slice(factor_plots::TESTS);
    tests.extend_from_slice(tables::TESTS);
    tests.extend_from_slice(nonparametrics::TESTS);
    tests.extend_from_slice(resampling::TESTS);
    tests.extend_from_slice(equivalence::TESTS);
    tests.extend_from_slice(plant_floor::TESTS);
    tests.extend_from_slice(power::TESTS);
    tests.extend_from_slice(anova::TESTS);
    tests.extend_from_slice(graphs::TESTS);
    tests.extend_from_slice(graph_builder::TESTS);
    tests.extend_from_slice(advanced_graphs::TESTS);
    tests.extend_from_slice(advanced_plots::TESTS);
    tests.extend_from_slice(quality::TESTS);
    tests.extend_from_slice(live::TESTS);
    tests.extend_from_slice(recipes::TESTS);
    tests.extend_from_slice(files::TESTS);
    tests.extend_from_slice(first::TESTS);
    tests.extend_from_slice(projects::TESTS);
    tests.extend_from_slice(workspace::TESTS);
    tests.extend_from_slice(tools::TESTS);
    tests.extend_from_slice(designs::TESTS);
    tests.extend_from_slice(autosave::TESTS);
    tests.extend_from_slice(demos::TESTS);
    tests.extend_from_slice(learning::TESTS);
    tests.extend_from_slice(simulators::TESTS);
    tests.extend_from_slice(engine::TESTS);
    tests.extend_from_slice(shell::TESTS);
    tests.extend_from_slice(updates::TESTS);
    tests
}

pub fn e2e(args: &[String]) -> Result<()> {
    let dist = crate::root().join(DIST);
    if !dist.join("index.html").is_file() {
        return Err("dist/ has no site: run cargo xtask build first.".to_owned());
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|error| error.to_string())?;
    let base = format!("http://127.0.0.1:{}", listener.local_addr().map_err(|error| error.to_string())?.port());
    std::thread::spawn(move || crate::serve::listen(&listener, &dist));
    let browser = cdp::Browser::launch()?;
    let site = Site { address: browser.address.clone(), base };

    let chosen: Vec<Test> =
        tests().into_iter().filter(|(name, _)| args.is_empty() || args.iter().any(|arg| name.contains(arg.as_str()))).collect();
    if chosen.is_empty() {
        return Err("No end-to-end test matches.".to_owned());
    }
    let threads = std::env::var("STATLAB_E2E_THREADS").ok().and_then(|value| value.parse().ok()).unwrap_or(4usize).max(1);
    let queue = Mutex::new(chosen.iter().collect::<Vec<_>>());
    let failures = Mutex::new(Vec::new());
    let start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some((name, test)) = queue.lock().map(|mut queue| queue.pop()).ok().flatten() {
                    let began = Instant::now();
                    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| test(&site))).unwrap_or_else(|panic| {
                        Err(panic
                            .downcast_ref::<String>()
                            .cloned()
                            .or(panic.downcast_ref::<&str>().map(|text| (*text).to_owned()))
                            .unwrap_or_default())
                    });
                    let took = began.elapsed().as_millis();
                    match outcome {
                        Ok(()) => println!("ok {name} ({took} ms)"),
                        Err(error) => {
                            println!("FAILED {name} ({took} ms): {error}");
                            if let Ok(mut failures) = failures.lock() {
                                failures.push(*name);
                            }
                        }
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap_or_default();
    println!("{} end-to-end tests, {} failed, in {:.1} s.", chosen.len(), failures.len(), start.elapsed().as_secs_f64());
    drop(browser);
    if failures.is_empty() { Ok(()) } else { Err(format!("Failed: {}", failures.join(", "))) }
}
