//! Tally, Cross tabulation and chi-square, and the chi-square goodness-of-fit test: the Show-code
//! Python against the Rust engine on the reference cases, seeded random tables (text or numbers as
//! categories, with frequencies or raw rows, missing values, every option) and the edges: counts
//! near 1e14, a zero cell, a single row, a 2 × 2 table with p far below 1e-50.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("tables: the reference cases", references),
    ("tables: 60 seeded random tables", random_tables),
    ("tables: counts near 1e14, a zero cell, one row, tiny p-values", edges),
];

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// A factor's level indices as a column of numbers, which sort in the same order.
fn levels(name: &str, factor: &Value) -> Column {
    numeric(name, values_of(&factor["of"]))
}

/// The cross tabulation with every table shown, and each kind of percents in turn.
fn cross(referee: &mut Referee, columns: Vec<Column>, frequencies: bool, label: &str) -> Result<bool> {
    let mut compared = true;
    for (k, percents) in ["none", "row", "column", "total"].into_iter().enumerate() {
        let settings = json!({
            "rowVariable": 0,
            "columnVariable": 1,
            "frequencies": if frequencies { 2 } else { -1 },
            "percents": percents,
            "expected": true,
            "contributions": k % 2 == 0,
            "residuals": k != 1,
        });
        compared &= same(referee, "stat.tables.cross-tabulation", columns.clone(), &settings, &format!("{label}, percents {percents}"))?;
    }
    Ok(compared)
}

fn tally(referee: &mut Referee, columns: Vec<Column>, label: &str) -> Result<bool> {
    let all: Vec<usize> = (0..columns.len()).collect();
    let mut compared = true;
    for (percents, cumulative) in [(true, true), (false, false), (true, false)] {
        let settings = json!({ "columns": all, "percents": percents, "cumulative": cumulative });
        compared &= same(referee, "stat.tables.tally", columns.clone(), &settings, &format!("{label}, {percents} {cumulative}"))?;
    }
    Ok(compared)
}

/// The goodness-of-fit test: the data in column 0, the proportions (if any) in column 1, the
/// category names (if any) in column 2.
fn fit(referee: &mut Referee, columns: Vec<Column>, summarized: bool, test: &str, label: &str) -> Result<bool> {
    let names = summarized && columns.len() > 2;
    let settings = json!({
        "column": 0,
        "summarized": summarized,
        "names": if names { 2 } else { -1 },
        "test": test,
        "proportions": if test == "equal" { -1 } else { 1 },
    });
    same(referee, "stat.tables.chi-square-fit", columns, &settings, label)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("tables-tests.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let compared = match case["command"].as_str().unwrap_or_default() {
            "tally" => {
                let columns = input["columns"].as_array().ok_or("no columns")?;
                tally(referee, columns.iter().enumerate().map(|(i, factor)| levels(&format!("C{}", i + 1), factor)).collect(), label)?
            }
            "cross-tabulation" => {
                let mut columns = vec![levels("Rows", &input["rows"]), levels("Columns", &input["columns"])];
                let frequencies = input["frequencies"].is_array();
                if frequencies {
                    columns.push(numeric("Count", values_of(&input["frequencies"])));
                }
                cross(referee, columns, frequencies, label)?
            }
            "chi-square-fit" => {
                let summarized = input["counts"].is_array();
                let data =
                    if summarized { numeric("Observed", values_of(&input["counts"])) } else { levels("Category", &input["categories"]) };
                let mut columns = vec![data];
                let test = input["test"].as_str().unwrap_or("equal");
                columns.push(numeric("Proportion", values_of(&input["proportions"])));
                fit(referee, columns, summarized, test, label)?
            }
            other => return Err(format!("{label}: unknown command {other}")),
        };
        let refused = ["A single row, no test", "One category, no test"];
        if !compared && !refused.contains(&label) {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// A category column of `rows` values from `count` categories, as text or numbers, a few missing.
fn categories(random: &mut impl Random, name: &str, rows: usize, count: usize, weights: &[f64]) -> Column {
    let total: f64 = weights.iter().sum();
    let as_text = random.next() < 0.5;
    let pick = |random: &mut dyn FnMut() -> f64| {
        let mut target = random() * total;
        for (i, &w) in weights.iter().enumerate() {
            target -= w;
            if target < 0.0 {
                return i;
            }
        }
        count - 1
    };
    let mut next = || random.next();
    let values: Vec<Option<usize>> = (0..rows).map(|_| if next() < 0.04 { None } else { Some(pick(&mut next)) }).collect();
    if as_text {
        let words = ["Scratch", "Dent", "Flash", "Void", "Short", "Burn", "Warp", "Crack"];
        text(name, values.into_iter().map(|v| v.map(|i| format!("{} {}", words[i % words.len()], i / words.len()))).collect())
    } else {
        numeric(name, values.into_iter().map(|v| v.map(|i| 1.5 * i as f64 - 2.0)).collect())
    }
}

fn random_tables(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    let (mut runs, mut compared) = (0, 0);
    for k in 0..60 {
        let r = 1 + (random.next() * 5.0).floor() as usize;
        let c = 1 + (random.next() * 5.0).floor() as usize;
        let row_weights: Vec<f64> = (0..r).map(|_| 0.2 + random.next()).collect();
        let column_weights: Vec<f64> = (0..c).map(|_| 0.2 + random.next()).collect();
        let label = format!("case {k}: {r} × {c}");
        runs += 3;
        if random.next() < 0.5 {
            // Raw rows, each counted once.
            let rows = 10 + (random.next() * 200.0).floor() as usize;
            let a = categories(&mut random, "A", rows, r, &row_weights);
            let b = categories(&mut random, "B", rows, c, &column_weights);
            compared += usize::from(cross(referee, vec![a.clone(), b.clone()], false, &label)?);
            compared += usize::from(tally(referee, vec![a.clone(), b], &label)?);
            compared += usize::from(fit(referee, vec![a, numeric("P", vec![])], false, "equal", &format!("{label}, fit"))?);
        } else {
            // Already counted: one row per cell, with frequencies, some of them 0 or missing.
            let scale = if random.next() < 0.2 { 1e9 } else { 30.0 };
            let mut a = Vec::new();
            let mut b = Vec::new();
            let mut f = Vec::new();
            for (i, &row_weight) in row_weights.iter().enumerate() {
                for (j, &column_weight) in column_weights.iter().enumerate() {
                    a.push(Some(i as f64));
                    b.push(Some(j as f64));
                    let count = (row_weight * column_weight * scale * (0.5 + random.next())).round();
                    f.push(if random.next() < 0.03 { None } else { Some(count) });
                }
            }
            let columns = vec![numeric("A", a), numeric("B", b), numeric("Count", f.clone())];
            compared += usize::from(cross(referee, columns.clone(), true, &label)?);
            compared += usize::from(tally(referee, columns[..2].to_vec(), &label)?);
            // The counts against historical ones, with names.
            let historical: Vec<Option<f64>> = f.iter().map(|_| Some((1.0 + random.next() * 9.0).round())).collect();
            let names = text("Name", (0..f.len()).map(|i| Some(format!("Cell {i}"))).collect());
            let test = if random.next() < 0.5 { "historical" } else { "equal" };
            let fit_columns = vec![numeric("Observed", f), numeric("History", historical), names];
            compared += usize::from(fit(referee, fit_columns, true, test, &format!("{label}, fit"))?);
        }
    }
    if compared * 10 < runs * 8 {
        return Err(format!("only {compared} of {runs} runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let cell = |counts: [f64; 4]| {
        vec![
            numeric("A", [0.0, 0.0, 1.0, 1.0].map(Some).to_vec()),
            numeric("B", [0.0, 1.0, 0.0, 1.0].map(Some).to_vec()),
            numeric("Count", counts.map(Some).to_vec()),
        ]
    };
    let tables = [
        ("counts near 1e14", [1e14 + 3.0, 1e14 - 1.0, 1e14 - 5.0, 1e14 + 7.0]),
        ("a zero cell", [12.0, 0.0, 5.0, 9.0]),
        ("p far below 1e-50", [900.0, 10.0, 12.0, 880.0]),
        ("Fisher's tails at 40 million", [2e7 + 3000.0, 2e7, 2e7, 2e7 + 1000.0]),
        ("every count in one cell", [25.0, 0.0, 0.0, 0.0]),
    ];
    for (label, counts) in tables {
        cross(referee, cell(counts), true, label)?;
    }
    let one_row = vec![numeric("A", vec![Some(1.0); 4]), numeric("B", [1.0, 2.0, 2.0, 1.0].map(Some).to_vec())];
    cross(referee, one_row, false, "a single row")?;
    let near = vec![
        numeric("Observed", [1e14 + 1.0, 1e14 - 1.0, 1e14 + 3.0].map(Some).to_vec()),
        numeric("History", [1.0, 1.0, 1.0000001].map(Some).to_vec()),
    ];
    fit(referee, near.clone(), true, "historical", "a fit near 1e14, historical")?;
    fit(referee, near, true, "equal", "a fit near 1e14, equal")?;
    let specific = vec![
        numeric("Observed", [315.0, 108.0, 101.0, 32.0].map(Some).to_vec()),
        numeric("Proportion", [0.5625, 0.1875, 0.1875, 0.0625].map(Some).to_vec()),
        text("Pea", ["Round yellow", "Round green", "Wrinkled yellow", "Wrinkled green"].map(|s| Some(s.to_owned())).to_vec()),
    ];
    fit(referee, specific, true, "specific", "Mendel's peas with names")?;
    Ok(())
}
