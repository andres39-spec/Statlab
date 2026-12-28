//! Components search, variables search and the concentration chart (P5) in the app, run in the
//! engine's worker, on the Learn articles' gear pumps and car doors and a grid worked out by hand.

use serde_json::json;

use super::{Name, Site, Test, finished_entry, last_call, mx, open_dialog, press_button, type_into};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("components search: the gear pumps' D/d 12.25 and limits 4.75848 to 4.88152 find the idler gear and end cover", components_runs),
    ("variables search: the same runs as settings read the same limits and factorial", variables_runs),
    ("concentration chart: the car doors by zone give chi-square 114 on 11 degrees of freedom", zones_runs),
    ("concentration chart: four defects on a grid of two cells give the exact p-value 0.625", grid_runs),
];

/// The gear pumps of the components search article: stage, part swapped, best and worst pump.
fn gear_pumps() -> serde_json::Value {
    let parts =
        ["", "", "", "Relief valve", "Shaft seal", "Idler gear", "End cover", "Housing", "Drive gear and shaft", "Idler gear + End cover"];
    json!([
        { "name": "Stage", "type": "numeric", "values": [1, 1, 1, 2, 2, 2, 2, 2, 2, 3] },
        { "name": "Part", "type": "text", "values": parts },
        { "name": "Best", "type": "numeric", "values": [4.82, 4.79, 4.83, 4.81, 4.80, 4.63, 4.53, 4.84, 4.79, 4.34] },
        { "name": "Worst", "type": "numeric", "values": [4.31, 4.35, 4.33, 4.34, 4.32, 4.51, 4.62, 4.30, 4.36, 4.80] },
    ])
}

fn search_runs(site: &Site, item: &str, title: &str, command: &str) -> Result<()> {
    let mut page = site.open(mx().worksheet(gear_pumps()))?;
    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", item], title)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    // The columns are picked in their order: stage, what was swapped, best and worst.
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], command);
    assert_eq!(call["input"]["runs"].as_array().map(Vec::len), Some(10));
    // D = 0.49, d = 0.04, D/d = 12.25; the half-width 2.776·0.04/1.8054 = 0.061515 sets the best
    // pump's limits 4.75848 to 4.88152 and the worst's 4.26848 to 4.39152.
    let text = page.text(entry)?;
    for expected in ["12.25", "4.75848", "4.88152", "4.26848", "4.39152", "Idler gear", "End cover"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn components_runs(site: &Site) -> Result<()> {
    search_runs(site, "Components search", "Components search", "stat.dominant-cause.components-search")
}

fn variables_runs(site: &Site) -> Result<()> {
    search_runs(site, "Variables search", "Variables search", "stat.dominant-cause.variables-search")
}

fn zones_runs(site: &Site) -> Result<()> {
    let zones: Vec<String> =
        ["Top", "Middle", "Bottom"].iter().flat_map(|row| (1..=4).map(move |column| format!("{row} {column}"))).collect();
    let counts = [8, 29, 33, 7, 5, 9, 11, 4, 3, 4, 5, 2];
    let mut page = site.open(mx().worksheet(json!([
        { "name": "Zone", "type": "text", "values": zones },
        { "name": "Inclusions", "type": "numeric", "values": counts },
    ])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "Concentration chart"], "Concentration chart")?;
    let counts_box = page.find(Some(dialog), "combobox", Name::Is("Counts (optional)"))?;
    page.select(counts_box, "1")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.dominant-cause.concentration");
    assert_eq!(call["input"]["layout"], "zones");
    // 120 inclusions in 12 equal zones expect 10 each: χ² = 114 on 11 degrees of freedom, and the
    // densest zones, Top 3 and Top 2, hold 51.67% of them on 16.67% of the door.
    let text = page.text(entry)?;
    for expected in ["114", "11", "Top 3", "Top 2"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn grid_runs(site: &Site) -> Result<()> {
    let mut page = site.open(mx().worksheet(json!([
        { "name": "x", "type": "numeric", "values": [0, 1, 1, 1] },
        { "name": "y", "type": "numeric", "values": [0, 0, 1, 1] },
    ])))?;
    let dialog = open_dialog(&mut page, &["Stat", "Dominant-Cause Tools", "Concentration chart"], "Concentration chart")?;
    let grid = page.find(Some(dialog), "radio", Name::Is("By position on a grid"))?;
    page.click(grid)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    type_into(&mut page, dialog, "Grid columns", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Grid columns", "2")?;
    type_into(&mut page, dialog, "Grid rows", "1")?;
    // An edge given alone is refused until its pair is given too.
    type_into(&mut page, dialog, "Part's left edge (optional)", "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    type_into(&mut page, dialog, "Part's right edge (optional)", "1")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["input"]["layout"], "grid");
    assert_eq!(call["input"]["columns"], 2.0);
    // The part's left and right edges as given; its bottom and top from the data.
    assert_eq!(call["input"]["xRange"], json!([0, 1]));
    assert_eq!(call["input"]["yRange"], serde_json::Value::Null);
    // One defect in the left cell and three in the right, 2 expected in each: χ² = 1, and the
    // tables at least as uneven, (0, 4), (1, 3), (3, 1) and (4, 0), have chance 10/16 = 0.625.
    let text = page.text(entry)?;
    for expected in ["0.625", "column 2, row 1"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
