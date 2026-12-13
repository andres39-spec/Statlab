//! Graph › Dotplot and Graph › Interval plot: the Show-code Python against the Rust engine, on the
//! reference datasets and on seeded random ones with every interval setting (v1's
//! `spreadGraphs.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::graphical_summary::edge_columns;
use super::{Referee, Test, group_column, numbers, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("dotplot: the reference datasets", dotplot_references),
    ("dotplot: 100 seeded random worksheets, with and without groups", dotplot_random),
    ("dotplot: empty, single, constant and coarse columns", dotplot_edges),
    ("dotplot: values far from 0, millisecond timestamps and 1e15", dotplot_far),
    ("interval plot: the reference groups, pooled or not, at 90, 95 and 99%", interval_references),
    ("interval plot: 100 seeded random worksheets, with every setting", interval_random),
    ("interval plot: empty, single, constant and coarse columns", interval_edges),
];

fn dotplot(referee: &mut Referee, worksheet: &Worksheet, columns: &[usize], group: i64, label: &str) -> Result<()> {
    referee.agree("graph.dotplot", worksheet, &json!({ "columns": columns, "group": group }), label).map(drop)
}

fn interval(referee: &mut Referee, worksheet: &Worksheet, columns: &[usize], group: i64, settings: Value, label: &str) -> Result<()> {
    let mut settings = settings;
    settings["columns"] = json!(columns);
    settings["group"] = json!(group);
    referee.agree("graph.interval", worksheet, &settings, label).map(drop)
}

/// A random worksheet: one to three columns of varied values, half of them with a group column;
/// the columns chosen and the group's index, or −1.
pub fn worksheet(random: &mut SeededRandom) -> (Worksheet, Vec<usize>, i64) {
    let count = 1 + (random.next() * 3.0).floor() as usize;
    let names = ["Length", "Width", "", "Length"];
    let mut columns: Vec<Column> = (0..count)
        .map(|_| {
            let name = names[(random.next() * names.len() as f64).floor() as usize];
            numeric(name, random_values(random))
        })
        .collect();
    let rows = columns.iter().map(|column| column.values.len()).max().unwrap_or(0);
    let grouped = random.next() < 0.5;
    if grouped {
        columns.push(group_column(random, rows, &["B", "a", "C", "b10", "b9"]));
    }
    (sheet(columns), (0..count).collect(), if grouped { count as i64 } else { -1 })
}

fn dotplot_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("graph-statistics.json")?;
    for name in ["cycle", "wide"] {
        dotplot(referee, &sheet(vec![numeric("X", values_of(&refs["dotplot"][name]["values"]))]), &[0], -1, name)?;
    }
    Ok(())
}

fn dotplot_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261211);
    for k in 0..100 {
        let (worksheet, chosen, group) = worksheet(&mut random);
        dotplot(referee, &worksheet, &chosen, group, &format!("case {k}"))?;
    }
    Ok(())
}

fn dotplot_edges(referee: &mut Referee) -> Result<()> {
    let edges = edge_columns();
    let count = edges.len();
    let names: Vec<String> = edges.iter().map(|column| column.name.clone()).collect();
    let worksheet = sheet(edges);
    for (i, name) in names.iter().enumerate() {
        dotplot(referee, &worksheet, &[i], -1, name)?;
    }
    dotplot(referee, &worksheet, &(0..count).collect::<Vec<_>>(), -1, "all")
}

// Values more than 2^31 widths from 0, which v1's Python once stacked as int32 (Pyodide's default
// int): every one of them landed in a single stack.
fn dotplot_far(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![
        numbers("Stamp", &[1700000000123.0, 1700000000456.0, 1700000000789.0, 1700000001500.0, 1700000002999.0]),
        numbers("Big", &[1e15 + 1.0, 1e15 + 2.0, 1e15 + 3.0, 1e15 + 5.0]),
    ]);
    for i in [0, 1] {
        dotplot(referee, &worksheet, &[i], -1, &format!("column {i}"))?;
    }
    Ok(())
}

fn interval_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("graph-statistics.json")?;
    for name in ["etch", "hardness"] {
        let groups = refs["interval"][name]["groups"].as_object().ok_or("no groups")?;
        let mut values = Vec::new();
        let mut labels = Vec::new();
        for (label, group) in groups {
            for value in values_of(group) {
                values.push(value);
                labels.push(Some(label.clone()));
            }
        }
        let worksheet = sheet(vec![numeric("Y", values), text("G", labels)]);
        for level in [90, 95, 99] {
            for pooled in [false, true] {
                let settings = json!({ "bars": "ci", "level": level, "pooled": pooled, "showData": true });
                interval(referee, &worksheet, &[0], 1, settings, &format!("{name}, {level}, {pooled}"))?;
            }
        }
        let settings = json!({ "bars": "se", "level": 95, "pooled": false, "showData": false });
        interval(referee, &worksheet, &[0], 1, settings, &format!("{name}, se"))?;
    }
    Ok(())
}

fn interval_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261212);
    for k in 0..100 {
        let (worksheet, chosen, group) = worksheet(&mut random);
        let bars = if random.next() < 0.75 { "ci" } else { "se" };
        let level = [80.0, 90.0, 95.0, 99.0, 99.9, 99.99][(random.next() * 6.0).floor() as usize];
        let pooled = random.next() < 0.5;
        let show_data = random.next() < 0.5;
        let settings = json!({ "bars": bars, "level": level, "pooled": pooled, "showData": show_data });
        interval(referee, &worksheet, &chosen, group, settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn interval_edges(referee: &mut Referee) -> Result<()> {
    let mut columns = edge_columns();
    let count = columns.len();
    columns.push(numbers("G", &[1.0, 1.0, 2.0, 2.0, 2.0, 1.0]));
    let worksheet = sheet(columns);
    let chosen: Vec<usize> = (0..count).collect();
    for pooled in [false, true] {
        let settings = json!({ "bars": "ci", "level": 95, "pooled": pooled, "showData": true });
        interval(referee, &worksheet, &chosen, count as i64, settings, &format!("pooled {pooled}"))?;
    }
    let settings = json!({ "bars": "se", "level": 95, "pooled": false, "showData": true });
    interval(referee, &worksheet, &chosen, -1, settings, "se")
}
