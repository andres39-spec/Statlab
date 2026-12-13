//! Graph › Histogram, Boxplot, Individual value plot and Time series plot: the Show-code Python
//! against the Rust engine, on the reference datasets and on seeded random ones (v1's
//! `graphs.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::graphical_summary::edge_columns;
use super::{Referee, Test, differences, group_column, none, numbers, numeric, reference, shape_agree, sheet, symmetric, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("core graphs: the reference datasets", references),
    ("core graphs: symmetric data, whose skewness is about 0", symmetric_data),
    ("core graphs: 100 seeded random worksheets, with and without groups", random_worksheets),
    ("core graphs: empty, single, constant and coarse columns", edges),
];

const GRAPHS: [&str; 4] = ["graph.histogram", "graph.boxplot", "graph.individual-value", "graph.time-series"];

/// Each graph's settings for these columns, the group or stamp column being `extra` (or −1).
fn settings(graph: &str, columns: &[usize], extra: i64, flag: bool) -> Value {
    match graph {
        "graph.histogram" => json!({ "columns": columns, "fit": flag }),
        "graph.time-series" => json!({ "columns": columns, "stamp": extra, "overlay": flag }),
        _ => json!({ "columns": columns, "group": extra, "showMean": flag }),
    }
}

fn compare(
    referee: &mut Referee,
    graph: &str,
    worksheet: &Worksheet,
    columns: &[usize],
    extra: i64,
    flag: bool,
    label: &str,
) -> Result<()> {
    let (python, rust) = referee.both(graph, worksheet, &settings(graph, columns, extra, flag))?;
    let python = python.map_err(|error| format!("{graph}, {label}: the Python stopped: {error}"))?;
    let rust = rust.map_err(|error| format!("{graph}, {label}: the Rust stopped: {error}"))?;
    none(&shape_agree(differences(&python, &rust, 12)), &format!("{graph}, {label}"))
}

fn all(referee: &mut Referee, columns: Vec<Column>, label: &str) -> Result<()> {
    let indexes: Vec<usize> = (0..columns.len()).collect();
    let worksheet = sheet(columns);
    for graph in GRAPHS {
        compare(referee, graph, &worksheet, &indexes, -1, true, label)?;
    }
    Ok(())
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("normality.json")?;
    let columns =
        refs["cases"].as_object().ok_or("no cases")?.iter().map(|(name, case)| numeric(name, values_of(&case["values"]))).collect();
    all(referee, columns, "references")
}

fn symmetric_data(referee: &mut Referee) -> Result<()> {
    all(referee, symmetric().iter().enumerate().map(|(i, values)| numbers(&format!("S{i}"), values)).collect(), "symmetric")
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    for graph in GRAPHS {
        let mut random = create_random(20261210);
        for k in 0..100 {
            let count = 1 + (random.next() * 3.0).floor() as usize;
            let names = ["Length", "Width", "", "Length"];
            let mut columns: Vec<_> = (0..count)
                .map(|_| {
                    let name = names[(random.next() * names.len() as f64).floor() as usize];
                    numeric(name, random_values(&mut random))
                })
                .collect();
            let rows = columns.iter().map(|column| column.values.len()).max().unwrap_or(0);
            let grouped = random.next() < 0.5;
            if grouped {
                columns.push(group_column(&mut random, rows, &["B", "a", "C", "b10", "b9"]));
            }
            let flag = random.next() < 0.5;
            let worksheet = sheet(columns);
            let indexes: Vec<usize> = (0..count).collect();
            compare(referee, graph, &worksheet, &indexes, if grouped { count as i64 } else { -1 }, flag, &format!("case {k}"))?;
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    all(referee, edge_columns(), "edges")
}
