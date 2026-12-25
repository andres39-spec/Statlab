//! Graph › Advanced plots › Heatmap and Correlogram, and Stat › Tables › Tabulated statistics in the
//! app (P10), run in the engine's worker, with the numbers worked out by hand.

use serde_json::{Value, json};

use super::{El, Name, Page, Setup, Site, Test, assert_matches, cell, finished_entry, last_call, open_dialog, press_button, rows, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("advanced graphs: a heatmap by mean about a center, then of counts", heatmaps),
    ("advanced graphs: a heatmap in Spanish", heatmap_in_spanish),
    ("advanced graphs: a correlogram with Holm's p-values", correlogram),
    ("advanced graphs: tabulated statistics by one and two factors", tabulated),
];

/// Two presses on two days, two readings each: P1 averages 2 and 4, P2 averages 6 and 9.
fn presses() -> Vec<Value> {
    vec![
        json!({ "name": "Press", "type": "text", "values": ["P1", "P1", "P1", "P1", "P2", "P2", "P2", "P2"] }),
        json!({ "name": "Day", "type": "text", "values": ["Mon", "Mon", "Tue", "Tue", "Mon", "Mon", "Tue", "Tue"] }),
        json!({ "name": "Scrap", "type": "numeric", "values": [1, 3, 3, 5, 5, 7, 8, 10] }),
    ]
}

fn open(site: &Site, path: &[&str], title: &str, columns: Vec<Value>) -> Result<(Page, El)> {
    let first = columns[0]["values"][0].as_str().map_or_else(|| columns[0]["values"][0].to_string(), str::to_owned);
    let mut page = site.open(us().worksheet(json!(columns)))?;
    page.wait_eq(first, |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, path, title)?;
    Ok((page, dialog))
}

fn heatmaps(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Advanced plots", "Heatmap"], "Heatmap", presses())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The two columns of categories and the numbers start chosen.
    for (list, column) in [("For rows", "C1-T Press"), ("For columns", "C2-T Day"), ("Value (optional)", "C3 Scrap")] {
        let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
        assert_eq!(page.selected(el)?, [column], "{list}");
    }
    // The same column twice cannot run, nor a diverging scale with no center, nor crossed caps.
    let columns = page.find(Some(dialog), "combobox", Name::Is("For columns"))?;
    page.select(columns, "0")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose different columns.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.select(columns, "1")?;
    let diverging = page.find(Some(dialog), "radio", Name::Is("Two colors, above and below a center"))?;
    page.click(diverging)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let center = page.find(Some(dialog), "textbox", Name::Is("Center"))?;
    page.fill(center, "5")?;
    let low = page.find(Some(dialog), "textbox", Name::Starts("Lowest color"))?;
    let high = page.find(Some(dialog), "textbox", Name::Starts("Highest color"))?;
    page.fill(low, "8")?;
    page.fill(high, "3")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("The lowest must be below the highest.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(low, "")?;
    page.fill(high, "")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.advanced.heatmap");
    assert_matches(&call["input"], &json!({ "statistic": "mean", "center": 5, "low": null, "high": null }))?;
    let table = page.find(Some(entry), "table", Name::Is("Mean of Scrap by Press and Day"))?;
    let found = rows(&mut page, table)?;
    assert!(found.iter().any(|row| row.starts_with("P1") && row.contains('2') && row.contains('4') && row.contains('3')), "{found:?}");
    let table = page.find(Some(entry), "table", Name::Is("Highest and lowest cells"))?;
    let found = rows(&mut page, table)?;
    assert!(found[1].starts_with("HighestP2Tue9"), "{found:?}");
    assert!(found[2].starts_with("LowestP1Mon2"), "{found:?}");
    assert!(!page.all(Some(entry), "img", Name::Has("Mean of Scrap by Press and Day"))?.is_empty());

    // With no value, how many rows fall on each cell.
    let dialog = open_dialog(&mut page, &["Graph", "Advanced plots", "Heatmap"], "Heatmap")?;
    let value = page.find(Some(dialog), "combobox", Name::Is("Value (optional)"))?;
    page.select(value, "-1")?;
    page.wait_for("the statistic to go", |page| Ok(page.query(Some(dialog), "combobox", Name::Is("Statistic of each cell"))?.is_none()))?;
    press_button(&mut page, Some(dialog), "OK")?;
    finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["values"], Value::Null);
    page.no_errors()
}

fn heatmap_in_spanish(site: &Site) -> Result<()> {
    let mut page = site.open(Setup::default().locale("es-MX").store("statlab.lang", "es").worksheet(json!(presses())))?;
    page.wait_for("the worksheet", |page| Ok(!page.all(None, "gridcell", Name::Is("P1"))?.is_empty()))?;
    let dialog = open_dialog(&mut page, &["Gráfica", "Gráficas avanzadas", "Mapa de calor"], "Mapa de calor")?;
    press_button(&mut page, Some(dialog), "Aceptar")?;
    let entry = finished_entry(&mut page)?;
    let text = page.text(entry)?;
    for expected in ["Celdas más alta y más baja", "En palabras sencillas", "Los detalles"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

/// Up rises with X exactly, and Down falls: r = 1 and −1; Mixed barely follows any of them.
fn correlogram(site: &Site) -> Result<()> {
    let columns = vec![
        json!({ "name": "X", "type": "numeric", "values": [1, 2, 3, 4, 5, 6] }),
        json!({ "name": "Up", "type": "numeric", "values": [2, 4, 6, 8, 10, 12] }),
        json!({ "name": "Down", "type": "numeric", "values": [6, 5, 4, 3, 2, 1] }),
        json!({ "name": "Mixed", "type": "numeric", "values": [3, 1, 4, 4, 1, 3] }),
    ];
    let (mut page, dialog) = open(site, &["Graph", "Advanced plots", "Correlogram"], "Correlogram", columns)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // Every numeric column starts chosen; one alone has no pair.
    let list = page.find(Some(dialog), "listbox", Name::Any)?;
    for column in ["C2 Up", "C3 Down", "C4 Mixed"] {
        page.pick_options(list, &[column], false)?;
    }
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.pick_options(list, &["C1 X", "C2 Up", "C3 Down", "C4 Mixed"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    let square = page.find(Some(dialog), "radio", Name::Is("Full square"))?;
    page.click(square)?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.advanced.correlogram");
    assert_matches(&call["input"], &json!({ "method": "pearson", "level": 0.95, "order": "given" }))?;
    let table = page.find(Some(entry), "table", Name::Is("The pairs as a whole"))?;
    let found = rows(&mut page, table)?;
    // Six pairs, three of them exact lines; 6 × 0.05 = 0.3 expected by chance.
    assert!(found[1].starts_with("630.33"), "{found:?}");
    let text = page.text(entry)?;
    assert!(text.contains("Holm"), "{text}");
    page.no_errors()
}

fn tabulated(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Stat", "Tables", "Tabulated statistics"], "Tabulated statistics", presses())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.tables.tabulated");
    assert_eq!(call["input"]["statistics"], json!(["count", "mean", "stdev"]));
    let table = page.find(Some(entry), "table", Name::Is("Scrap by Press"))?;
    let found = rows(&mut page, table)?;
    // P1: 1, 3, 3, 5, mean 3 and s = √(8/3) = 1.63; all 8: mean 42/8 = 5.25.
    assert!(found[1].starts_with("P143") && found[1].contains("1.6"), "{found:?}");
    assert!(found[3].starts_with("All85.2") || found[3].starts_with("All85.3"), "{found:?}");

    // Every statistic off cannot run; then the minimum alone, by press and day.
    let dialog = open_dialog(&mut page, &["Stat", "Tables", "Tabulated statistics"], "Tabulated statistics")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    for name in ["Count (N)", "Mean", "Standard deviation"] {
        let tick = page.find(Some(dialog), "checkbox", Name::Is(name))?;
        page.click(tick)?;
    }
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one statistic.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let tick = page.find(Some(dialog), "checkbox", Name::Is("Minimum"))?;
    page.click(tick)?;
    let columns = page.find(Some(dialog), "combobox", Name::Is("For columns (optional)"))?;
    page.select(columns, "1")?;
    page.find(Some(dialog), "combobox", Name::Is("For layers (optional)"))?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["statistics"], json!(["minimum"]));
    let text = page.text(entry)?;
    assert!(text.contains("Minimum"), "{text}");
    page.no_errors()
}
