//! Graph › Scatterplot, Matrix plot and Bubble plot: the Show-code Python against the Rust engine,
//! on the reference datasets and on seeded random ones (v1's `relationGraphs.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Referee, Test, cell_number, group_column, numbers, numeric, reference, sheet, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("scatterplot: NIST's Norris data and the feed and roughness data", scatter_references),
    ("scatterplot: 100 seeded random worksheets, with and without groups", scatter_random),
    ("scatterplot: empty, single, constant and vertical data", scatter_edges),
    ("matrix plot: the molding records", matrix_references),
    ("matrix plot: 100 seeded random worksheets, with and without groups and lines", matrix_random),
    ("matrix plot: empty, single and constant columns", matrix_edges),
    ("bubble plot: the presses", bubble_references),
    ("bubble plot: 100 seeded random worksheets, with and without groups", bubble_random),
    ("bubble plot: empty and all-negative sizes", bubble_edges),
];

fn agree(referee: &mut Referee, id: &str, worksheet: &Worksheet, settings: Value, label: &str) -> Result<()> {
    referee.agree(id, worksheet, &settings, label).map(drop)
}

/// A column that follows another along a line, with noise, a large offset or none.
fn related(random: &mut SeededRandom, x: &Column) -> Vec<Option<f64>> {
    let a = (random.next() - 0.5) * 10f64.powi((random.next() * 7.0).floor() as i32);
    let b = (random.next() - 0.5) * 4.0;
    let noise = [0.0, 1e-9, 0.1, 10.0][(random.next() * 4.0).floor() as usize];
    x.values
        .iter()
        .map(|cell| match cell_number(cell) {
            Some(v) if random.next() >= 0.05 => Some(a + b * v + noise * (random.next() - 0.5)),
            _ => None,
        })
        .collect()
}

/// A random worksheet: two to four columns, some following the first, half with a group column;
/// how many columns before the group, and the group's index or −1.
fn worksheet(random: &mut SeededRandom) -> (Worksheet, usize, i64) {
    let first = numeric("X", random_values(random));
    let count = 2 + (random.next() * 3.0).floor() as usize;
    let mut columns = vec![first];
    for i in 1..count {
        let values = if random.next() < 0.5 { related(random, &columns[0]) } else { random_values(random) };
        columns.push(numeric(&format!("V{i}"), values));
    }
    let rows = columns.iter().map(|column| column.values.len()).max().unwrap_or(0);
    let grouped = random.next() < 0.5;
    if grouped {
        columns.push(group_column(random, rows, &["B", "a", "C", "b10"]));
    }
    (sheet(columns), count, if grouped { count as i64 } else { -1 })
}

fn scatter_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("graph-statistics.json")?;
    for name in ["norris", "feed"] {
        let data = &refs["regression"][name];
        let worksheet = sheet(vec![numeric("y", values_of(&data["y"])), numeric("x", values_of(&data["x"]))]);
        agree(referee, "graph.scatterplot", &worksheet, json!({ "ys": [0], "x": 1, "group": -1, "line": "linear" }), name)?;
    }
    Ok(())
}

fn scatter_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261213);
    for k in 0..100 {
        let (worksheet, count, group) = worksheet(&mut random);
        let ys: Vec<usize> = (1..count).collect();
        let line = ["none", "linear", "connect"][(random.next() * 3.0).floor() as usize];
        agree(referee, "graph.scatterplot", &worksheet, json!({ "ys": ys, "x": 0, "group": group, "line": line }), &format!("case {k}"))?;
    }
    Ok(())
}

fn scatter_edges(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![
        numeric("A", vec![]),
        numbers("B", &[5.0]),
        numbers("C", &[3.0, 3.0, 3.0]),
        numbers("D", &[1.0, 2.0, 3.0]),
        numeric("E", vec![None, Some(2.0), None, Some(4.0)]),
    ]);
    for x in 0..5 {
        let settings = json!({ "ys": [0, 1, 2, 3, 4], "x": x, "group": -1, "line": "linear" });
        agree(referee, "graph.scatterplot", &worksheet, settings, &format!("x {x}"))?;
    }
    Ok(())
}

fn matrix_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("graph-statistics.json")?;
    let columns = refs["correlation"]["molding"]["columns"].as_object().ok_or("no columns")?;
    let worksheet = sheet(columns.iter().map(|(name, values)| numeric(name, values_of(values))).collect());
    for line in [false, true] {
        let settings = json!({ "columns": [0, 1, 2, 3], "group": -1, "layout": "full", "line": line });
        agree(referee, "graph.matrix", &worksheet, settings, &format!("line {line}"))?;
    }
    Ok(())
}

fn matrix_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    for k in 0..100 {
        let (worksheet, count, group) = worksheet(&mut random);
        let line = random.next() < 0.5;
        let settings = json!({ "columns": (0..count).collect::<Vec<_>>(), "group": group, "layout": "lower", "line": line });
        agree(referee, "graph.matrix", &worksheet, settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn matrix_edges(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![
        numeric("A", vec![]),
        numbers("B", &[5.0]),
        numbers("C", &[3.0, 3.0, 3.0]),
        numbers("D", &[1.0, 2.0, 3.0]),
        numbers("G", &[1.0, 2.0, 1.0]),
    ]);
    for group in [-1, 4] {
        let settings = json!({ "columns": [0, 1, 2, 3], "group": group, "layout": "full", "line": true });
        agree(referee, "graph.matrix", &worksheet, settings, &format!("group {group}"))?;
    }
    Ok(())
}

fn bubble_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("graph-statistics.json")?;
    let presses = &refs["correlation"]["presses"]["columns"];
    let with = |name: &str, extra: [Option<f64>; 2]| {
        let mut values = values_of(&presses[name]);
        values.extend(extra);
        numeric(name, values)
    };
    let worksheet =
        sheet(vec![with("Age", [Some(9.0), None]), with("Downtime", [Some(7.0), Some(3.0)]), with("Output", [Some(-5.0), Some(10.0)])]);
    agree(referee, "graph.bubble", &worksheet, json!({ "y": 1, "x": 0, "size": 2, "group": -1, "label": -1 }), "presses")
}

fn bubble_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    for k in 0..100 {
        let (worksheet, count, group) = worksheet(&mut random);
        // With a group column and no rows, v1's Python stops (np.array([]) is a float array, which
        // `&` refuses); the dialogs only offer columns that hold values, so no one meets it.
        let y = if random.next() < 0.5 { 1 } else { 0 };
        let label = if random.next() < 0.3 { 0 } else { -1 };
        let size = count - 1;
        if group >= 0 && [0, y, size].iter().all(|&i| worksheet.columns[i].values.is_empty()) {
            continue;
        }
        let settings = json!({ "y": y, "x": 0, "size": size, "group": group, "label": label });
        agree(referee, "graph.bubble", &worksheet, settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn bubble_edges(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![numeric("A", vec![]), numbers("B", &[1.0, 2.0]), numbers("S", &[-1.0, -2.0]), numbers("Z", &[0.0, 0.0])]);
    for (y, x, size) in [(0, 0, 0), (1, 1, 2), (1, 1, 3)] {
        let settings = json!({ "y": y, "x": x, "size": size, "group": -1, "label": -1 });
        agree(referee, "graph.bubble", &worksheet, settings, &format!("{y} {x} {size}"))?;
    }
    Ok(())
}
