//! Graph › Dotplot, Interval plot, Scatterplot, Matrix plot and Bubble plot in the app: each
//! dialog's choices reach the engine, and its answer shows up in the Output pane (v1's
//! src/analyses/relationGraphs.app.test.ts and distributionGraphs.app.test.ts).

use serde_json::{Value, json};

use super::{El, Name, Page, Site, Test, assert_matches, cell, finished_entry, last_call, open_dialog, press_button, requests, rows, us};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("dotplot: splits a variable by a group column, a row per group", dotplot_groups),
    ("interval plot: offers pooling only with groups, checks the level, sends the choices", interval_plot),
    ("scatterplot: Y against X, groups and lines, each group's fit", scatterplot_groups),
    ("scatterplot: needs two numeric columns", scatterplot_needs_two),
    ("matrix plot: takes 2 to 10 columns, sends the layout and lines, tabulates r", matrix_plot),
    ("bubble plot: fills X, Y and size, limits groups to four, labels the bubbles", bubble_plot),
    ("probability plot: fits a Weibull without intervals and shows the fit", probability_plot),
    ("distribution plot: compares up to four distributions, and shades an area of one", distribution_plot),
    ("contour plot: fills X, Y and Z, checks the mesh and levels, draws a grid as it is", contour_plot),
    ("3D wireframe plot: has no contour levels, spreads scattered rows over the mesh", wireframe_plot),
];

fn molding() -> Vec<Value> {
    vec![
        json!({ "name": "Temp", "type": "numeric", "values": [180, 190, 200, 210, 220, 230] }),
        json!({ "name": "Strength", "type": "numeric", "values": [41.2, 43.9, 46.1, 47.8, 50.3, null] }),
        json!({ "name": "Mold", "type": "text", "values": ["M1", "M1", "M1", "M2", "M2", "M2"] }),
        json!({ "name": "Cost", "type": "numeric", "values": [12, 15, 9, 20, 11, 14] }),
    ]
}

fn open(site: &Site, path: &[&str], title: &str, columns: Vec<Value>) -> Result<(Page, El)> {
    let first = columns[0]["values"][0].to_string();
    let mut page = site.open(us().worksheet(json!(columns)))?;
    page.wait_eq(first, |page| cell(page, 0, 0))?;
    let dialog = open_dialog(&mut page, path, title)?;
    Ok((page, dialog))
}

/// Choose an option of a drop-down list by its text.
fn choose(page: &mut Page, dialog: El, list: &str, text: &str) -> Result<()> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    let value =
        page.call(el, "function(t){const o=[...this.options].find((o)=>o.textContent===t);return o?o.value:null}", &[json!(text)])?;
    page.select(el, value.as_str().ok_or_else(|| format!("no option {text:?} in {list}"))?)
}

fn chosen(page: &mut Page, dialog: El, list: &str) -> Result<String> {
    let el = page.find(Some(dialog), "combobox", Name::Is(list))?;
    Ok(page.selected(el)?.into_iter().next().unwrap_or_default())
}

fn dotplot_groups(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Dotplot"], "Dotplot", molding())?;
    // The cursor's column, Temp, starts chosen; swap it for Strength.
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C2 Strength"], true)?;
    page.pick_options(list, &["C1 Temp"], false)?;
    choose(&mut page, dialog, "Groups (optional)", "C3-T Mold")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(requests(&mut page)?.len(), 1);
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.dotplot");
    assert_matches(
        &call["input"],
        &json!({ "rows": [{ "variable": "Strength", "group": "M1", "values": [41.2, 43.9, 46.1] }, { "variable": "Strength", "group": "M2" }], "decimals": 1 }),
    )?;
    assert!(!page.all(Some(entry), "img", Name::Starts("Dotplot of Strength by Mold. M1: 3 values"))?.is_empty());
    let text = page.text(entry)?;
    assert!(text.contains("Dots stack in intervals of "), "{text}");
    page.no_errors()
}

fn interval_plot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Interval plot"], "Interval plot", molding())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    page.pick_options(list, &["C2 Strength"], true)?;
    page.pick_options(list, &["C1 Temp"], false)?;
    assert!(page.query(Some(dialog), "checkbox", Name::Has("pooled standard deviation"))?.is_none());
    let level = page.find(Some(dialog), "textbox", Name::Is("Confidence level (%)"))?;
    page.fill(level, "100")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    page.fill(level, "90")?;
    choose(&mut page, dialog, "Groups (optional)", "C3-T Mold")?;
    let pooled = page.find(Some(dialog), "checkbox", Name::Starts("Use the groups’ pooled standard deviation"))?;
    assert!(page.attr(pooled, "aria-describedby")?.is_some_and(|ids| !ids.is_empty()));
    page.click(pooled)?;
    let show = page.find(Some(dialog), "checkbox", Name::Is("Show the data"))?;
    page.click(show)?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.interval");
    assert_matches(&call["input"], &json!({ "bars": "ci", "level": 90, "pooled": true, "show_data": true }))?;
    // M1 is 41.2, 43.9 and 46.1: mean 43.733, StDev 2.454; with M2 (47.8, 50.3), the pooled StDev is
    // √((12.0467 + 3.125) / 3) = 2.249 on 3 degrees of freedom; SE Mean is M1's own,
    // 2.454 / √3, and the interval 43.733 ± t(0.95, 3) · 2.249 / √3 = ± 3.055.
    let table = page.find(Some(entry), "table", Name::Is("90% confidence intervals for the mean, with the pooled standard deviation"))?;
    assert_eq!(rows(&mut page, table)?[1], "StrengthM13043.7332.4541.41740.67846.789");
    let pooled = page.find(Some(entry), "table", Name::Is("Pooled standard deviation"))?;
    assert_eq!(rows(&mut page, pooled)?, ["VariablePooled StDevDF", "Strength2.2493"]);
    page.no_errors()
}

fn scatterplot_groups(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Scatterplot"], "Scatterplot", molding())?;
    // The worksheet's cursor is on Temp, so Temp is X and the next column is Y.
    assert_eq!(chosen(&mut page, dialog, "X variable")?, "C1 Temp");
    let ys = page.find(Some(dialog), "listbox", Name::Is("Y variables"))?;
    assert_eq!(page.selected(ys)?, ["C2 Strength"]);
    // X is not offered as a Y.
    assert_eq!(page.names(Some(ys), "option")?, ["C2 Strength", "C4 Cost"]);
    choose(&mut page, dialog, "Groups (optional)", "C3-T Mold")?;
    let line = page.find(Some(dialog), "radio", Name::Is("Least-squares line"))?;
    page.click(line)?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.scatterplot");
    assert_matches(
        &call["input"],
        &json!({ "line": "linear", "plots": [{ "y": "Strength", "x": "Temp", "groups": [{ "group": "M1", "x": [180, 190, 200] }, { "group": "M2" }] }] }),
    )?;
    let table = page.find(Some(entry), "table", Name::Is("Correlation and least-squares line"))?;
    let lines = rows(&mut page, table)?;
    assert_eq!(lines[0], "YXMoldNrInterceptSlopeSR-sq");
    // M1: slope 49 / 200 = 0.245, intercept 43.733 − 0.245 · 190 = −2.817, r = 49 / √(200 · 12.0467), S = √(0.0417 / 1).
    assert_eq!(lines[1], "StrengthTempM130.998-2.81670.245000.20499.7%");
    let text = page.text(entry)?;
    assert!(text.contains("1 row was left out for a missing value."), "{text}");
    assert!(!page.all(Some(entry), "img", Name::Starts("Scatterplot of Strength vs Temp by Mold: 5 points."))?.is_empty());
    page.no_errors()
}

fn scatterplot_needs_two(site: &Site) -> Result<()> {
    let (mut page, dialog) =
        open(site, &["Graph", "Scatterplot"], "Scatterplot", vec![json!({ "name": "Temp", "type": "numeric", "values": [1, 2] })])?;
    assert!(page.text(dialog)?.contains("This graph needs at least 2 numeric columns with data."));
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.no_errors()
}

fn matrix_plot(site: &Site) -> Result<()> {
    let wide: Vec<Value> =
        (0..11).map(|i| json!({ "name": format!("X{}", i + 1), "type": "numeric", "values": [i, i + 1, i * 2] })).collect();
    let (mut page, dialog) = open(site, &["Graph", "Matrix plot"], "Matrix plot", wide)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let list = page.find(Some(dialog), "listbox", Name::Is("Variables"))?;
    let all: Vec<String> = (0..11).map(|i| format!("C{} X{}", i + 1, i + 1)).collect();
    let names: Vec<&str> = all.iter().map(String::as_str).collect();
    page.pick_options(list, &names, true)?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    assert!(page.text(dialog)?.contains("Choose at most 10 columns."));
    assert_eq!(page.attr(list, "aria-invalid")?.as_deref(), Some("true"));
    page.pick_options(list, &names[3..], false)?;
    let layout = page.find(Some(dialog), "radio", Name::Is("Each pair once (lower left)"))?;
    page.click(layout)?;
    let lines = page.find(Some(dialog), "checkbox", Name::Is("Add least-squares lines"))?;
    page.click(lines)?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.matrix");
    assert_matches(
        &call["input"],
        &json!({ "columns": [{ "name": "X1", "values": [0, 1, 0] }, { "name": "X2" }, { "name": "X3" }], "groups": null, "fit_lines": true }),
    )?;
    // X1 is 0, 1, 0; X2 is 1, 2, 2; X3 is 2, 3, 4: r(X1, X2) = 0.5, r(X1, X3) = 0, r(X2, X3) = 0.866.
    let table = page.find(Some(entry), "table", Name::Is("Pearson correlations (rows with both values)"))?;
    assert_eq!(rows(&mut page, table)?, ["X1X2", "X20.500", "X30.0000.866"]);
    let text = page.text(entry)?;
    assert!(text.contains("X2 and X3 are the most closely related pair."), "{text}");
    assert!(!page.all(Some(entry), "img", Name::Starts("Matrix plot of X1, X2, X3: 3 variables in 3 panels."))?.is_empty());
    page.no_errors()
}

fn bubble_plot(site: &Site) -> Result<()> {
    let mut plants = molding();
    plants.push(json!({ "name": "Plant", "type": "text", "values": ["A", "B", "C", "D", "E", "F"] }));
    let (mut page, dialog) = open(site, &["Graph", "Bubble plot"], "Bubble plot", plants)?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let picked =
        [chosen(&mut page, dialog, "X variable")?, chosen(&mut page, dialog, "Y variable")?, chosen(&mut page, dialog, "Bubble size")?];
    assert_eq!(picked, ["C1 Temp", "C2 Strength", "C4 Cost"]);
    choose(&mut page, dialog, "Groups (optional)", "C5-T Plant")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Plant has 6 different values; a graph shows at most 4 groups.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    choose(&mut page, dialog, "Groups (optional)", "C3-T Mold")?;
    choose(&mut page, dialog, "Bubble labels (optional)", "C5-T Plant")?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.bubble");
    assert_matches(
        &call["input"],
        &json!({ "x": [180, 190, 200, 210, 220, 230], "y": [41.2, 43.9, 46.1, 47.8, 50.3, null], "groups": [0, 0, 0, 1, 1, 1] }),
    )?;
    page.find(Some(entry), "table", Name::Is("The plotted bubbles"))?;
    let text = page.text(entry)?;
    assert!(text.contains("The largest bubble is D (Cost 20) and the smallest C (Cost 9)."), "{text}");
    page.no_errors()
}

fn hours() -> Vec<Value> {
    vec![json!({ "name": "Hours", "type": "numeric", "values": [120, 85, 240, 160, 60, null] })]
}

fn probability_plot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Probability plot"], "Probability plot", hours())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let distribution = page.find(Some(dialog), "combobox", Name::Is("Distribution"))?;
    page.select(distribution, "weibull")?;
    page.wait_for("the note", |page| Ok(page.text(dialog)?.contains("Fits only values above 0, and plots them on a log scale.")))?;
    let level = page.find(Some(dialog), "textbox", Name::Is("Confidence level (%)"))?;
    page.fill(level, "40")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let intervals = page.find(Some(dialog), "checkbox", Name::Is("Confidence intervals for the percentiles"))?;
    page.click(intervals)?;
    page.wait_for("the level to go", |page| Ok(page.query(Some(dialog), "textbox", Name::Is("Confidence level (%)"))?.is_none()))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(requests(&mut page)?.len(), 1);
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "graph.probability", "input": { "columns": [{ "name": "Hours", "values": [120, 85, 240, 160, 60, null] }], "distribution": "weibull", "level": 0.95 } })
    );
    let table = page.find(Some(entry), "table", Name::Is("Fitted Weibull distribution"))?;
    let lines = rows(&mut page, table)?;
    assert_eq!(lines[0], "VariableNN*ShapeScaleAD");
    assert!(lines[1].starts_with("Hours51"), "{lines:?}");
    page.find(Some(entry), "table", Name::Is("Fitted percentiles of Hours"))?;
    assert!(
        !page.all(Some(entry), "img", Name::Has("Probability plot of Hours: 5 values against a fitted Weibull distribution"))?.is_empty()
    );
    page.no_errors()
}

fn distribution_plot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "Distribution plot"], "Distribution plot", hours())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let add = page.find(Some(dialog), "button", Name::Is("Add a distribution to compare"))?;
    page.click(add)?;
    page.find(Some(dialog), "group", Name::Is("Distribution 2"))?;
    assert!(page.query(Some(dialog), "combobox", Name::Is("Shade an area"))?.is_none());
    assert!(page.text(dialog)?.contains("To shade an area, plot a single distribution."));
    page.click(add)?;
    page.find(Some(dialog), "group", Name::Is("Distribution 3"))?;
    page.click(add)?;
    page.find(Some(dialog), "group", Name::Is("Distribution 4"))?;
    assert!(page.query(Some(dialog), "button", Name::Is("Add a distribution to compare"))?.is_none());
    for n in [4, 3, 2] {
        press_button(&mut page, Some(dialog), &format!("Remove distribution {n}"))?;
        page.wait_for("the distribution to go", |page| {
            Ok(page.query(Some(dialog), "group", Name::Is(&format!("Distribution {n}")))?.is_none())
        })?;
    }
    let sd = page.find(Some(dialog), "textbox", Name::Is("Standard deviation"))?;
    page.fill(sd, "0")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let status = page.find(Some(dialog), "status", Name::Any)?;
    page.wait_eq("Standard deviation must be greater than 0.".to_owned(), |page| page.text(status))?;
    page.fill(sd, "15")?;
    let shade = page.find(Some(dialog), "combobox", Name::Is("Shade an area"))?;
    page.select(shade, "middle")?;
    let mean = page.find(Some(dialog), "textbox", Name::Is("Mean"))?;
    page.fill(mean, "0")?;
    let by_x = page.find(Some(dialog), "radio", Name::Is("Values of x"))?;
    page.click(by_x)?;
    super::type_into(&mut page, dialog, "Lower x value", "120")?;
    super::type_into(&mut page, dialog, "Upper x value", "80")?;
    page.wait_eq(json!(true), |page| page.prop(ok, "disabled"))?;
    let status = page.find(Some(dialog), "status", Name::Any)?;
    page.wait_eq("The lower x value must be below the upper one.".to_owned(), |page| page.text(status))?;
    let by_p = page.find(Some(dialog), "radio", Name::Is("Its probability"))?;
    page.click(by_p)?;
    super::type_into(&mut page, dialog, "Probability", "0.95")?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    assert_eq!(requests(&mut page)?.len(), 1);
    assert_eq!(
        last_call(&mut page)?,
        json!({ "command": "graph.distribution", "input": { "distributions": [{ "name": "normal", "parameters": [0, 15] }], "shade": { "by": "probability", "area": "middle", "values": [0.95] } } })
    );
    // 15 · 1.959964 = 29.399.
    let table = page.find(Some(entry), "table", Name::Is("Shaded area"))?;
    assert_eq!(rows(&mut page, table)?, ["AreaProbability", "P(-29.399 ≤ X ≤ 29.399)0.9500"]);
    assert!(page.text(entry)?.contains("The middle area with probability 0.9500 runs from -29.399 to 29.399"));
    page.no_errors()
}

fn reactor() -> Vec<Value> {
    vec![
        json!({ "name": "Temp", "type": "numeric", "values": [150, 160, 170, 150, 160, 170] }),
        json!({ "name": "Time", "type": "numeric", "values": [20, 20, 20, 40, 40, 40] }),
        json!({ "name": "Yield", "type": "numeric", "values": [60, 70, 65, 72, 81, 74] }),
    ]
}

fn contour_plot(site: &Site) -> Result<()> {
    let (mut page, dialog) = open(site, &["Graph", "3D plots", "Contour plot"], "Contour plot", reactor())?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let picked = [
        chosen(&mut page, dialog, "X variable")?,
        chosen(&mut page, dialog, "Y variable")?,
        chosen(&mut page, dialog, "Z variable (the height)")?,
    ];
    assert_eq!(picked, ["C1 Temp", "C2 Time", "C3 Yield"]);
    let mesh = page.find(Some(dialog), "textbox", Name::Is("Mesh nodes along each axis"))?;
    assert_eq!(page.prop(mesh, "value")?, json!("25"));
    page.fill(mesh, "1")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a whole number from 2 to 100.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(mesh, "30")?;
    let levels = page.find(Some(dialog), "textbox", Name::Is("Contour levels"))?;
    page.fill(levels, "7")?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Type a whole number from 0 to 6.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.fill(levels, "2")?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.click(ok)?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.3d.contour");
    assert_matches(
        &call["input"],
        &json!({ "x": [150, 160, 170, 150, 160, 170], "y": [20, 20, 20, 40, 40, 40], "z": [60, 70, 65, 72, 81, 74], "mesh": 30, "levels": 2 }),
    )?;
    // Every pairing of three temperatures and two times: drawn as it is. Two levels split 60 to 81
    // evenly, at 67 and 74; the highest, 81, sits at 160 and 40, on the edge.
    let table = page.find(Some(entry), "table", Name::Is("Highest and lowest Yield"))?;
    assert_eq!(rows(&mut page, table)?, ["PointTempTimeYieldOn the edge", "Highest1604081Yes", "Lowest1502060Yes", "Difference**21"]);
    let levels = page.find(Some(entry), "table", Name::Is("Contour levels"))?;
    assert_eq!(rows(&mut page, levels)?, ["LevelYield", "167", "274"]);
    page.no_errors()
}

fn wireframe_plot(site: &Site) -> Result<()> {
    let mut columns = reactor();
    // A seventh row between the others: no longer a grid.
    for (k, value) in [155, 30, 77].into_iter().enumerate() {
        columns[k]["values"].as_array_mut().ok_or("no values")?.push(json!(value));
    }
    let (mut page, dialog) = open(site, &["Graph", "3D plots", "3D wireframe plot"], "3D wireframe plot", columns)?;
    assert!(page.query(Some(dialog), "textbox", Name::Is("Contour levels"))?.is_none());
    let mesh = page.find(Some(dialog), "textbox", Name::Is("Mesh nodes along each axis"))?;
    page.fill(mesh, "5")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "graph.3d.wireframe");
    assert_matches(&call["input"], &json!({ "mesh": 5, "levels": 0 }))?;
    let text = page.text(entry)?;
    assert!(text.contains("Rows spread over a mesh of 5 by 5"), "{text}");
    page.find(Some(entry), "table", Name::Is("Highest and lowest Yield"))?;
    page.no_errors()
}
