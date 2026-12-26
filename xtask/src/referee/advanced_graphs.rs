//! The heatmap, the correlogram and Tabulated statistics (P10): the Show-code Python against the
//! Rust engine on the reference cases, seeded random worksheets (categories as text or numbers,
//! missing values, every statistic, order and scale, repeated and tied values) and the edges:
//! values near 1e±150 and a billion off, one category, cells with a single value, columns that do
//! not vary, |r| = 1.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("advanced graphs: the reference cases", references),
    ("advanced graphs: 60 seeded random heatmaps", random_heatmaps),
    ("advanced graphs: 40 seeded random correlograms", random_correlograms),
    ("advanced graphs: 50 seeded random tabulated statistics", random_tabulated),
    ("advanced graphs: the edges", edges),
];

const HEATMAP: &str = "graph.advanced.heatmap";
const CORRELOGRAM: &str = "graph.advanced.correlogram";
const TABULATED: &str = "stat.tables.tabulated";
const STATISTICS: [&str; 7] = ["mean", "median", "sum", "count", "minimum", "maximum", "stdev"];
const ORDERS: [&str; 4] = ["data", "natural", "mean", "cluster"];
const EVERY: [&str; 14] = [
    "count",
    "missing",
    "sum",
    "mean",
    "stdev",
    "variance",
    "minimum",
    "q1",
    "median",
    "q3",
    "maximum",
    "rowPercent",
    "columnPercent",
    "totalPercent",
];

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: &[Column], settings: &Value, label: &str) -> Result<bool> {
    match referee.verdict(command, &sheet(columns.to_vec()), settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// A factor's level indices as a column of numbers, which sort in the same order.
fn levels(name: &str, factor: &Value) -> Column {
    numeric(name, values_of(&factor["of"]))
}

fn heatmap_settings(input: &Value, value: i64) -> Value {
    let order = |key: &str| input[key].as_str().map_or("natural", |order| if order == "given" { "natural" } else { order }).to_owned();
    json!({
        "rowVariable": 0, "columnVariable": 1, "value": value, "statistic": input["statistic"],
        "rowOrder": order("rowOrder"), "columnOrder": order("columnOrder"),
        "scale": if input["center"].is_null() { "sequential" } else { "diverging" },
        "center": input["center"], "low": input["low"], "high": input["high"], "show": true,
    })
}

fn references(referee: &mut Referee) -> Result<()> {
    let empty = Vec::new();
    for case in reference("heatmap.json")?["cases"].as_array().unwrap_or(&empty) {
        let (name, input) = (case["name"].as_str().unwrap_or("a case"), &case["input"]);
        let mut columns = vec![levels("Row", &input["rows"]), levels("Column", &input["columns"])];
        let counted = input["values"].is_null();
        if !counted {
            columns.push(numeric("Value", values_of(&input["values"])));
        }
        if !same(referee, HEATMAP, &columns, &heatmap_settings(input, if counted { -1 } else { 2 }), name)? {
            return Err(format!("{name}: both engines refused it"));
        }
    }
    for case in reference("correlation-map.json")?["cases"].as_array().unwrap_or(&empty) {
        let (name, input) = (case["name"].as_str().unwrap_or("a case"), &case["input"]);
        let columns: Vec<Column> = input["columns"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .enumerate()
            .map(|(i, values)| numeric(&format!("C{i}"), values_of(values)))
            .collect();
        let settings = json!({
            "columns": (0..columns.len()).collect::<Vec<_>>(), "method": input["method"], "level": input["level"],
            "order": input["order"], "shape": "triangle",
        });
        if !same(referee, CORRELOGRAM, &columns, &settings, name)? {
            return Err(format!("{name}: both engines refused it"));
        }
    }
    for case in reference("tabulated.json")?["cases"].as_array().unwrap_or(&empty) {
        let name = case["name"].as_str().unwrap_or("a case");
        let mut columns: Vec<Column> =
            case["factors"].as_array().unwrap_or(&empty).iter().enumerate().map(|(f, factor)| levels(&format!("F{f}"), factor)).collect();
        let factors = columns.len();
        columns.extend(
            case["variables"]
                .as_array()
                .unwrap_or(&empty)
                .iter()
                .enumerate()
                .map(|(v, values)| numeric(&format!("V{v}"), values_of(values))),
        );
        if !same(referee, TABULATED, &columns, &tabulated_settings(factors, columns.len(), &EVERY), name)? {
            return Err(format!("{name}: both engines refused it"));
        }
    }
    Ok(())
}

/// Settings for factors in the first columns and variables in the rest.
fn tabulated_settings(factors: usize, columns: usize, statistics: &[&str]) -> Value {
    let factor = |f: usize| if f < factors { f as i64 } else { -1 };
    json!({
        "rowVariable": 0, "columnVariable": factor(1), "layerVariable": factor(2),
        "columns": (factors..columns).collect::<Vec<_>>(), "statistics": statistics,
    })
}

/// A column of categories, as text or numbers, a few missing.
fn categories(random: &mut impl Random, name: &str, rows: usize, count: usize) -> Column {
    let as_text = random.next() < 0.5;
    let picks: Vec<Option<usize>> =
        (0..rows).map(|_| (random.next() >= 0.04).then(|| (random.next() * count as f64).floor() as usize)).collect();
    if as_text {
        text(name, picks.into_iter().map(|pick| pick.map(|i| format!("Press {}", (i * 7) % count + 1))).collect())
    } else {
        numeric(name, picks.into_iter().map(|pick| pick.map(|i| i as f64 * 0.5 - 1.0)).collect())
    }
}

/// Numbers with a level, a spread and a number of decimals, some missing.
fn values(random: &mut impl Random, rows: usize, level: f64, spread: f64, decimals: i32) -> Vec<Option<f64>> {
    let unit = 10f64.powi(decimals);
    (0..rows)
        .map(|_| {
            let value = level + spread * (random.next() + random.next() + random.next() - 1.5);
            (random.next() >= 0.05).then(|| (value * unit).round() / unit)
        })
        .collect()
}

fn pick<'a>(random: &mut impl Random, from: &[&'a str]) -> &'a str {
    from[(random.next() * from.len() as f64).floor() as usize]
}

fn random_heatmaps(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261225);
    let mut compared = 0;
    for k in 0..60 {
        let (r, c) = (1 + (random.next() * 9.0) as usize, 1 + (random.next() * 9.0) as usize);
        let rows = 5 + (random.next() * 200.0) as usize;
        let level = [0.0, 50.0, 1e6][(random.next() * 3.0) as usize];
        let decimals = (random.next() * 4.0) as i32;
        let columns = [
            categories(&mut random, "Press", rows, r),
            categories(&mut random, "Day", rows, c),
            numeric("Scrap", values(&mut random, rows, level, 10.0, decimals)),
        ];
        let diverging = random.next() < 0.4;
        let capped = random.next() < 0.3;
        let settings = json!({
            "rowVariable": 0, "columnVariable": 1, "value": if random.next() < 0.15 { -1 } else { 2 },
            "statistic": pick(&mut random, &STATISTICS), "rowOrder": pick(&mut random, &ORDERS), "columnOrder": pick(&mut random, &ORDERS),
            "scale": if diverging { "diverging" } else { "sequential" }, "center": if diverging { json!(level) } else { Value::Null },
            "low": if capped { json!(level - 3.0) } else { Value::Null }, "high": if capped { json!(level + 4.5) } else { Value::Null },
            "show": random.next() < 0.5,
        });
        compared += usize::from(same(referee, HEATMAP, &columns, &settings, &format!("heatmap {k}: {settings}"))?);
    }
    if compared < 54 { Err(format!("only {compared} of 60 heatmaps gave results")) } else { Ok(()) }
}

fn random_correlograms(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261226);
    let mut compared = 0;
    for k in 0..40 {
        let count = 2 + (random.next() * 9.0) as usize;
        let rows = 3 + (random.next() * 60.0) as usize;
        let shared = values(&mut random, rows, 0.0, 10.0, 3);
        let columns: Vec<Column> = (0..count)
            .map(|i| {
                let share = random.next() * 2.0 - 1.0;
                let own = values(&mut random, rows, 0.0, 10.0, 3);
                let digits = [1.0, 10.0, 100.0][(random.next() * 3.0) as usize];
                let mixed = own.iter().zip(&shared).map(|(own, shared)| {
                    own.map(|own| ((20.0 + share * shared.unwrap_or(0.0) + (1.0 - share.abs()) * own) * digits).round() / digits)
                });
                numeric(&format!("X{i}"), mixed.collect())
            })
            .collect();
        let level = [0.9, 0.95, 0.99][(random.next() * 3.0) as usize];
        let settings = json!({
            "columns": (0..count).collect::<Vec<_>>(), "method": pick(&mut random, &["pearson", "spearman"]),
            "level": level, "order": pick(&mut random, &["given", "cluster"]),
            "shape": pick(&mut random, &["triangle", "square"]),
        });
        compared +=
            usize::from(same(referee, CORRELOGRAM, &columns, &settings, &format!("correlogram {k}: {count} columns, {rows} rows"))?);
    }
    if compared < 36 { Err(format!("only {compared} of 40 correlograms gave results")) } else { Ok(()) }
}

fn random_tabulated(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let mut compared = 0;
    for k in 0..50 {
        let factors = 1 + (random.next() * 3.0) as usize;
        let rows = 4 + (random.next() * 150.0) as usize;
        let mut columns: Vec<Column> = (0..factors)
            .map(|f| {
                let count = 1 + (random.next() * 4.0) as usize;
                categories(&mut random, &format!("F{f}"), rows, count)
            })
            .collect();
        for v in 0..1 + (random.next() * 2.0) as usize {
            let level = [0.0, 100.0, 1e9][(random.next() * 3.0) as usize];
            columns.push(numeric(&format!("V{v}"), values(&mut random, rows, level, 5.0, 2)));
        }
        let mut chosen: Vec<&str> = EVERY.into_iter().filter(|_| random.next() < 0.5).collect();
        if chosen.is_empty() {
            chosen.push("mean");
        }
        let settings = tabulated_settings(factors, columns.len(), &chosen);
        compared += usize::from(same(referee, TABULATED, &columns, &settings, &format!("tabulated {k}: {settings}"))?);
    }
    if compared < 40 { Err(format!("only {compared} of 50 tables gave results")) } else { Ok(()) }
}

fn edges(referee: &mut Referee) -> Result<()> {
    let grid = |scale: f64, shift: f64| {
        let base = [1.0, 2.5, -3.0, 4.25, 0.5, 7.0, 2.0, 2.0, 9.5, -1.5, 3.0, 6.0];
        [
            numeric("Row", (0..12).map(|i| Some(f64::from(i / 4))).collect()),
            numeric("Column", (0..12).map(|i| Some(f64::from(i % 4))).collect()),
            numeric("Value", base.iter().map(|v| Some(v * scale + shift)).collect()),
        ]
    };
    for (label, scale, shift) in
        [("near 1e150", 1e150, 0.0), ("near 1e-150", 1e-150, 0.0), ("a billion off", 1e-3, 1e9), ("all alike", 0.0, 7.0)]
    {
        for center in [Value::Null, json!(shift)] {
            let input = json!({ "statistic": "mean", "rowOrder": "cluster", "columnOrder": "cluster", "center": center });
            if !same(referee, HEATMAP, &grid(scale, shift), &heatmap_settings(&input, 2), &format!("a heatmap {label}"))? {
                return Err(format!("a heatmap {label}: both engines refused it"));
            }
        }
        same(referee, TABULATED, &grid(scale, shift), &tabulated_settings(2, 3, &EVERY), &format!("tables {label}"))?;
        same(referee, TABULATED, &grid(scale, shift), &tabulated_settings(1, 3, &EVERY), &format!("one factor {label}"))?;
        let settings = json!({ "columns": [0, 1, 2], "method": "pearson", "level": 0.95, "order": "cluster", "shape": "square" });
        same(referee, CORRELOGRAM, &grid(scale, shift), &settings, &format!("a correlogram {label}"))?;
    }
    // Single values have no standard deviation, so both refuse.
    let input = json!({ "statistic": "stdev" });
    if same(referee, HEATMAP, &grid(1.0, 0.0), &heatmap_settings(&input, 2), "standard deviations of single values")? {
        return Err("standard deviations of single values: a result".to_owned());
    }
    // A perfect line either way, a column that does not vary, and one with two values.
    let line = [
        numeric("X", (0..9).map(|i| Some(f64::from(i))).collect()),
        numeric("Up", (0..9).map(|i| Some(f64::from(i) * 3.0 + 1.0)).collect()),
        numeric("Down", (0..9).map(|i| Some(f64::from(-i))).collect()),
        numeric("Flat", vec![Some(4.0); 9]),
        numeric("Two", (0..9).map(|i| (i < 2).then(|| f64::from(i))).collect()),
    ];
    for method in ["pearson", "spearman"] {
        for order in ["given", "cluster"] {
            let settings = json!({ "columns": [0, 1, 2, 3, 4], "method": method, "level": 0.99, "order": order, "shape": "triangle" });
            if !same(referee, CORRELOGRAM, &line, &settings, &format!("perfect lines, {method} {order}"))? {
                return Err("perfect lines: both engines refused them".to_owned());
            }
        }
    }
    Ok(())
}
