//! P11's designed experiments: Stat › DOE › Optimal design, Screening design › Create definitive
//! screening design and Analyze screening design, and Factorial design › Create split-plot design and
//! Analyze split-plot design, from their menus as a person opens them. The designs' numbers are worked
//! out by hand, the analyses' those of the Learn articles, held by `scripts/references/`.

use serde_json::{Value, json};

use super::tools::{norm, open_at};
use super::{Name, Site, Test, cell, finished_entry, last_call, mx, open_dialog, press_button};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("designs: an optimal design of four runs is the 2x2 factorial, and a forbidden corner moves one", optimal),
    ("designs: a definitive screening design in the standard order, then a factor of two levels", definitive),
    ("designs: a split plot of three factors, one hard to change, shuffled twice", split_plot),
    ("designs: the Learn article's battery tabs, refusing one factor", screening_runs),
    ("designs: the Learn article's powder coating, refusing no easy factor", split_plot_runs),
];

const OPTIMAL: [&str; 3] = ["Stat", "DOE", "Optimal design"];

fn optimal(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &OPTIMAL)?;
    tool.click("radio", "Factors I describe here")?;
    tool.fill("Number of factors", "2")?;
    tool.fill("Factor 1: name", "Temp")?;
    tool.fill("Factor 1: levels", "160; 160")?;
    tool.wait_status(
        "Factor 1 needs a name no other factor has and at least two different levels (at most 200), separated by semicolons.",
    )?;
    assert!(tool.ok_disabled()?);
    tool.fill("Factor 1: levels", "160:200/20")?;
    tool.fill("Factor 2: name", "Time")?;
    tool.fill("Factor 2: levels", "10; 20")?;
    tool.click("radio", "Linear: each factor's own effect")?;
    tool.fill("Runs to choose", "2")?;
    tool.wait_status("Give a whole number of runs from 3 to 500: the model has 3 coefficients.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Runs to choose", "4")?;
    tool.click("checkbox", "Shuffle the runs to do")?;
    tool.page.shot("designs-optimal")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    // The four corners: X'X = 4I, so |X'X| = 64 and every efficiency is 100%, and the leverages are
    // 3/4. The mean of x'(X'X)^-1 x over the six settings is (1 + 2/3 + 1)/4 = 2/3.
    for expected in [
        "Created a D-optimal design: 4 runs for 3 coefficients",
        "|X′X| = 64, D-efficiency 100%, A-efficiency 100%, G-efficiency 100%, condition number 1, average leverage 0.75 (largest 0.75), \
         mean prediction variance 0.666667",
    ] {
        assert!(log.contains(expected), "{expected} in {log}");
    }
    assert_eq!([&worksheet[5]["name"], &worksheet[6]["name"]], [&json!("Temp"), &json!("Time")]);
    let mut corners = pairs(&worksheet, 5, 6);
    corners.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(corners, [(160.0, 10.0), (160.0, 20.0), (200.0, 10.0), (200.0, 20.0)]);

    // Without the hottest, longest corner the best four runs leave it out.
    let mut tool = open_at(site, &OPTIMAL)?;
    tool.click("radio", "Factors I describe here")?;
    tool.fill("Number of factors", "2")?;
    tool.fill("Factor 1: name", "Temp")?;
    tool.fill("Factor 1: levels", "160; 180; 200")?;
    tool.fill("Factor 2: name", "Time")?;
    tool.fill("Factor 2: levels", "10; 20")?;
    tool.fill("Only settings where (optional)", "'Temp' + 2 * 'Time' <= 230")?;
    tool.click("radio", "Linear: each factor's own effect")?;
    tool.fill("Runs to choose", "4")?;
    tool.ok()?;
    let (worksheet, _) = tool.applied()?;
    let runs = pairs(&worksheet, 5, 6);
    assert_eq!(runs.len(), 4);
    assert!(runs.iter().all(|(temp, time)| temp + 2.0 * time <= 230.0), "{runs:?}");
    assert!(runs.contains(&(200.0, 10.0)) && runs.contains(&(160.0, 10.0)), "{runs:?}");
    tool.page.no_errors()
}

/// Two columns' values, row by row.
fn pairs(worksheet: &Value, a: usize, b: usize) -> Vec<(f64, f64)> {
    let column = |j: usize| worksheet[j]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect::<Vec<f64>>();
    column(a).into_iter().zip(column(b)).collect()
}

fn definitive(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Stat", "DOE", "Screening design", "Create definitive screening design"])?;
    assert_eq!(tool.value("textbox", "Number of factors")?, "6");
    let analyze = "When the runs are done, analyze them with Stat › DOE › Screening design › Analyze screening design.";
    let clear = "No main effect is mixed with another or with any two-factor interaction or square; the interactions and squares are \
                 partly mixed with each other.";
    tool.wait_status(&format!(
        "17 runs, in 1 block: 8 pairs of opposite runs, and 1 with every number halfway. The constant, the blocks and the main effects \
         leave 10 degrees of freedom for the error and the terms chosen after them. {clear} {analyze}"
    ))?;
    tool.fill("Factor 1: name", "Power")?;
    tool.fill("Factor 1: low", "320")?;
    tool.fill("Factor 1: high", "320")?;
    tool.wait_status("Factor 1 needs a name no other factor has and two different levels: two numbers, or two words.")?;
    assert!(tool.ok_disabled()?);
    tool.fill("Factor 1: high", "400")?;
    tool.click("checkbox", "Randomize the runs within each block")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert_eq!(log, "Created a definitive screening design: 6 factors, 17 runs, 1 block, in columns C4 to C13, in standard order.");
    let coded = |codes: [i32; 17], middle: f64, half: f64| norm(&json!(codes.map(|code| middle + half * f64::from(code))));
    assert_eq!(worksheet[7]["name"], json!("Power"));
    // The design of the Learn article's battery tabs, whose first two factors these are.
    assert_eq!(norm(&worksheet[7]["values"]), coded([0, 0, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, -1, 1, 0], 360.0, 40.0));
    assert_eq!(norm(&worksheet[8]["values"]), coded([1, -1, 0, 0, 1, -1, 1, -1, -1, 1, 1, -1, -1, 1, -1, 1, 0], 0.0, 1.0));

    // With a factor of two levels, the center runs come in pairs: 16 + 2.
    let mut tool = open_at(site, &["Stat", "DOE", "Screening design", "Create definitive screening design"])?;
    tool.click("checkbox", "Factor 6: only its two levels, nothing in between")?;
    tool.wait_status(&format!(
        "18 runs, in 1 block: 8 pairs of opposite runs, and 2 with every number halfway. The constant, the blocks and the main effects \
         leave 11 degrees of freedom for the error and the terms chosen after them. With factors of two levels, a main effect can be \
         slightly mixed with another main effect, but still not with any interaction or square. {analyze}"
    ))?;
    assert_eq!(tool.value("textbox", "Pairs of center runs in each block")?, "1");
    tool.page.shot("designs-definitive")?;
    tool.ok()?;
    let (worksheet, _) = tool.applied()?;
    let last: Vec<f64> = worksheet[12]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    assert_eq!((last.len(), last.iter().sum::<f64>()), (18, 0.0));
    assert!(last.iter().all(|x| x.abs() == 1.0), "{last:?}");
    tool.page.no_errors()
}

fn split_plot(site: &Site) -> Result<()> {
    let mut tool = open_at(site, &["Stat", "DOE", "Factorial design", "Create split-plot design"])?;
    let analyze = "When the runs are done, analyze them with Stat › DOE › Factorial design › Analyze split-plot design.";
    let left = "The whole plots leave 6 degrees of freedom to judge the hard factors by, with a model up to two-factor interactions.";
    tool.wait_status(&format!(
        "32 runs in 8 whole plots of 4, in 1 block. Set A once for each whole plot and do its 4 runs before setting it again. {left} {analyze}"
    ))?;
    tool.fill("Factor 1: name", "Oven")?;
    tool.fill("Factor 1: low", "170")?;
    tool.fill("Factor 1: high", "190")?;
    tool.fill("Times each whole plot is set up", "1")?;
    tool.wait_status(&format!(
        "8 runs in 2 whole plots of 4, in 1 block. Set Oven once for each whole plot and do its 4 runs before setting it again. The whole \
         plots leave nothing to judge the hard factors by, with a model up to two-factor interactions: set each up more times if you need \
         to know whether they matter. {analyze}"
    ))?;
    tool.fill("Times each whole plot is set up", "4")?;
    tool.page.shot("designs-split-plot")?;
    tool.ok()?;
    let (worksheet, log) = tool.applied()?;
    assert!(
        log.starts_with(
            "Created a split-plot design: 3 factors, 1 hard to change, 32 runs in 8 whole plots, 1 block, in columns C4 to C10, the whole \
             plots and the runs within them shuffled (seed "
        ),
        "{log}"
    );
    let names: Vec<&Value> = (3..10).map(|j| &worksheet[j]["name"]).collect();
    let expected = ["Std order", "Run order", "Blocks", "Whole plot", "Oven", "B", "C"].map(|name| json!(name));
    assert_eq!(names, expected.iter().collect::<Vec<_>>());
    let column = |j: usize| worksheet[j]["values"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect::<Vec<f64>>();
    let (plots, oven, b, c) = (column(6), column(7), column(8), column(9));
    // Each whole plot keeps its oven and holds the four settings of the easy factors once; four of the
    // eight are at each temperature.
    for plot in 1..=8 {
        let rows: Vec<usize> = (0..32).filter(|&i| plots[i] == f64::from(plot)).collect();
        assert_eq!((rows.len(), rows[3] - rows[0]), (4, 3));
        assert!(rows.iter().all(|&i| oven[i] == oven[rows[0]]));
        let mut settings: Vec<(f64, f64)> = rows.iter().map(|&i| (b[i], c[i])).collect();
        settings.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(settings, [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]);
    }
    assert_eq!(oven.iter().filter(|&&x| x == 190.0).count(), 16);
    tool.page.no_errors()
}

/// One of the reference file's inputs, a column's worth at a time.
fn reference(file: &str, name: &str) -> Value {
    let file: Value = serde_json::from_str(file).unwrap();
    let cases = file["cases"].as_array().unwrap();
    cases.iter().find(|case| case["name"].as_str().is_some_and(|own| own.starts_with(name))).unwrap()["input"].clone()
}

fn screening_runs(site: &Site) -> Result<()> {
    let tabs = reference(include_str!("../../../src/analyses/references/definitive-screening.json"), "The Learn article's battery tabs");
    let names = ["Power", "Speed", "Focus", "Gas", "Clamp", "Wobble"];
    let mut columns = vec![json!({ "name": "Force", "type": "numeric", "values": tabs["y"] })];
    for (j, name) in names.iter().enumerate() {
        let (low, high) = (tabs["ranges"][j][0].as_f64().unwrap(), tabs["ranges"][j][1].as_f64().unwrap());
        let level = |code: &Value| [low, (low + high) / 2.0, high][(code.as_f64().unwrap() + 1.0) as usize];
        let values: Vec<f64> = tabs["factors"][j].as_array().unwrap().iter().map(level).collect();
        columns.push(json!({ "name": name, "type": "numeric", "values": values }));
    }
    let mut page = site.open(mx().worksheet(Value::Array(columns)))?;
    page.wait_eq("39.1".to_owned(), |page| cell(page, 0, 0))?;
    let menu = ["Stat", "DOE", "Screening design", "Analyze screening design"];
    let dialog = open_dialog(&mut page, &menu, "Analyze screening design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let factors = page.find(Some(dialog), "listbox", Name::Is("Factors"))?;
    page.pick_options(factors, &["C2 Power"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose from 2 to 47 factors.")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    page.pick_options(factors, &["C3 Speed", "C4 Focus", "C5 Gas", "C6 Clamp", "C7 Wobble"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.shot("designs-screening-dialog")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.shot("designs-screening")?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.screening.analyze");
    assert_eq!(norm(&call["input"]["factors"]), norm(&tabs["factors"]));
    // The Learn article's model: power, speed, focus, focus squared and power by speed.
    let text = page.text(entry)?;
    for expected in ["Power*Speed", "Focus*Focus", "10.0286", "-6.71429", "3.42857", "99.45%", "Pareto chart of the standardized effects"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}

fn split_plot_runs(site: &Site) -> Result<()> {
    let coating = reference(include_str!("../../../src/analyses/references/split-plot.json"), "The Learn article's powder coating");
    let mut columns = vec![json!({ "name": "Adhesion", "type": "numeric", "values": coating["y"] })];
    for (j, (name, levels)) in [("Oven", [170, 190]), ("Voltage", [60, 90]), ("Film", [50, 80])].into_iter().enumerate() {
        let codes = coating["factors"][j]["codes"].as_array().unwrap();
        let values: Vec<i32> = codes.iter().map(|code| levels[code.as_u64().unwrap() as usize]).collect();
        columns.push(json!({ "name": name, "type": "numeric", "values": values }));
    }
    columns.push(json!({ "name": "Whole plot", "type": "numeric", "values": (0..32).map(|i| i / 4 + 1).collect::<Vec<i32>>() }));
    let mut page = site.open(mx().worksheet(Value::Array(columns)))?;
    page.wait_eq("9.43".to_owned(), |page| cell(page, 0, 0))?;
    let menu = ["Stat", "DOE", "Factorial design", "Analyze split-plot design"];
    let dialog = open_dialog(&mut page, &menu, "Analyze split-plot design")?;
    let ok = page.find(Some(dialog), "button", Name::Is("OK"))?;
    let plots = page.find(Some(dialog), "combobox", Name::Is("Whole plots (optional)"))?;
    // The column StatLab's own designs name so is chosen from the start.
    assert_eq!(page.prop(plots, "value")?, "4");
    let hard = page.find(Some(dialog), "listbox", Name::Is("Hard-to-change factors"))?;
    page.pick_options(hard, &["C2 Oven"], true)?;
    page.wait_for("the message", |page| Ok(page.text(dialog)?.contains("Choose at least one easy-to-change factor")))?;
    assert_eq!(page.prop(ok, "disabled")?, true);
    let easy = page.find(Some(dialog), "listbox", Name::Is("Easy-to-change factors"))?;
    page.pick_options(easy, &["C3 Voltage", "C4 Film"], true)?;
    page.wait_eq(json!(false), |page| page.prop(ok, "disabled"))?;
    page.shot("designs-split-plot-dialog")?;
    press_button(&mut page, Some(dialog), "OK")?;
    let entry = finished_entry(&mut page)?;
    page.shot("designs-split-plot-result")?;
    let call = last_call(&mut page)?;
    assert_eq!(call["command"], "stat.doe.factorial.analyze-split-plot");
    assert_eq!(norm(&call["input"]["plots"]), norm(&coating["plots"]));
    // The oven against the loads (F 2.59, p 0.158), the voltage and the film within them.
    let text = page.text(entry)?;
    for expected in ["Oven*Voltage", "0.925", "0.158", "2.59", "101.41", "61.81"] {
        assert!(text.contains(expected), "{expected} in {text}");
    }
    page.no_errors()
}
