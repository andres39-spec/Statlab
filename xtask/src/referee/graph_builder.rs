//! The Graph builder (P10): the Show-code Python against the Rust engine on the reference cases,
//! seeded random worksheets (every kind of picture and statistic, one to three Y columns, factors as
//! text or numbers, missing values, filters, columns laid together, shared and free scales) and the
//! edges: values near 1e149 and 1e-150 and a billion off, groups of one value and of no spread, an exact
//! line, more panels than fit and enough points to thin.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("graph builder: the reference cases", references),
    ("graph builder: 90 seeded random pictures", random_pictures),
    ("graph builder: the edges", edges),
];

const COMMAND: &str = "graph.builder";
const KINDS: [&str; 10] = ["histogram", "dotplot", "boxplot", "individual", "interval", "bar", "scatter", "series", "means", "map"];
const STATISTICS: [&str; 7] = ["mean", "median", "sum", "count", "minimum", "maximum", "stdev"];

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, columns: &[Column], settings: &Value, label: &str) -> Result<bool> {
    match referee.verdict(COMMAND, &sheet(columns.to_vec()), settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn settings(kind: &str, change: Value) -> Value {
    let mut out = json!({
        "type": kind, "ys": [], "x": -1, "color": -1, "panel": -1, "size": -1, "statistic": "mean", "overlay": false, "connect": false,
        "means": true, "fit": true, "shared": true, "filter": null, "title": "",
    });
    for (key, value) in change.as_object().into_iter().flatten() {
        out[key] = value.clone();
    }
    out
}

fn references(referee: &mut Referee) -> Result<()> {
    let empty = Vec::new();
    let mut compared = 0;
    for case in reference("graph-builder.json")?["cases"].as_array().unwrap_or(&empty) {
        let (name, input) = (case["name"].as_str().unwrap_or("a case"), &case["input"]);
        // Columns laid end to end are the builder's own work: the random pictures hold them.
        let rows = |values: &Value| values.as_array().map_or(0, Vec::len);
        if rows(&input["ys"][0]) as u64 > input["span"].as_u64().unwrap_or(u64::MAX) {
            continue;
        }
        let mut columns: Vec<Column> = Vec::new();
        let ys: Vec<usize> = input["ys"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|values| {
                columns.push(numeric(&format!("Y{}", columns.len()), values_of(values)));
                columns.len() - 1
            })
            .collect();
        let mut add = |name: &str, values: &Value| {
            if values.is_null() {
                return -1;
            }
            columns.push(numeric(name, values_of(values)));
            columns.len() as i64 - 1
        };
        let x = if input["across"].is_null() { add("X", &input["x"]["of"]) } else { add("X", &input["across"]) };
        let (color, panel) = (add("Color", &input["color"]["of"]), add("Panel", &input["panel"]["of"]));
        let size = add("Size", &input["size"]);
        let kind = input["kind"].as_str().unwrap_or_default();
        let change = json!({
            "ys": ys, "x": x, "color": color, "panel": panel, "size": size, "statistic": input["statistic"], "shared": input["shared"],
        });
        if !same(referee, &columns, &settings(kind, change), name)? {
            return Err(format!("{name}: both engines refused it"));
        }
        compared += 1;
    }
    if compared < 30 { Err(format!("only {compared} reference cases compared")) } else { Ok(()) }
}

/// A factor as text or numbers, a few missing.
fn factor(random: &mut impl Random, name: &str, rows: usize, count: usize) -> Column {
    let as_text = random.next() < 0.5;
    let picks: Vec<Option<usize>> =
        (0..rows).map(|_| (random.next() >= 0.03).then(|| (random.next() * count as f64).floor() as usize)).collect();
    if as_text {
        text(name, picks.into_iter().map(|pick| pick.map(|i| format!("Line {}", (i * 3) % 17 + 1))).collect())
    } else {
        numeric(name, picks.into_iter().map(|pick| pick.map(|i| i as f64 * 0.5 + 1.0)).collect())
    }
}

fn values(random: &mut impl Random, rows: usize, level: f64, spread: f64, decimals: i32) -> Vec<Option<f64>> {
    let unit = 10f64.powi(decimals);
    (0..rows)
        .map(|_| {
            let value = level + spread * (random.next() + random.next() + random.next() - 1.5);
            (random.next() >= 0.04).then(|| (value * unit).round() / unit)
        })
        .collect()
}

fn random_pictures(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261228);
    let mut compared = 0;
    for k in 0..90 {
        let kind = KINDS[k % KINDS.len()];
        let rows = 6 + (random.next() * 200.0) as usize;
        let count = 1 + (random.next() * 3.0) as usize;
        let mut columns: Vec<Column> = (0..count)
            .map(|i| {
                let level = [0.0, 80.0, 1e6][(random.next() * 3.0) as usize];
                let (spread, decimals) = (1.0 + random.next() * 20.0, (random.next() * 4.0) as i32);
                numeric(&format!("Y{i}"), values(&mut random, rows, level, spread, decimals))
            })
            .collect();
        let mut add = |column: Column| {
            columns.push(column);
            columns.len() as i64 - 1
        };
        let some = |random: &mut dyn FnMut() -> f64, share: f64| random() < share;
        let summary = matches!(kind, "bar" | "means" | "map");
        let x = match kind {
            "histogram" => -1,
            "scatter" => add(numeric("X", values(&mut random, rows, 10.0, 6.0, 1))),
            "bar" | "means" | "map" => {
                let levels = 1 + (random.next() * 6.0) as usize;
                add(factor(&mut random, "X", rows, levels))
            }
            _ if some(&mut || random.next(), 0.6) => {
                let levels = 1 + (random.next() * 6.0) as usize;
                add(factor(&mut random, "X", rows, levels))
            }
            _ => -1,
        };
        let overlay = count > 1 && kind != "map" && random.next() < 0.3;
        let color = if kind == "map" || (!overlay && random.next() < 0.5) {
            let levels = 1 + (random.next() * 4.0) as usize;
            add(factor(&mut random, "Color", rows, levels))
        } else {
            -1
        };
        let panel = if random.next() < 0.5 {
            let levels = 1 + (random.next() * 5.0) as usize;
            add(factor(&mut random, "Panel", rows, levels))
        } else {
            -1
        };
        let size =
            if kind == "scatter" && random.next() < 0.3 { add(numeric("Size", values(&mut random, rows, 50.0, 20.0, 0))) } else { -1 };
        let kept = add(numeric("Order", (0..rows).map(|i| Some(i as f64)).collect()));
        let filter = if random.next() < 0.3 {
            json!({ "column": kept, "levels": null, "low": (rows / 5) as f64, "high": if random.next() < 0.5 { json!(rows as f64 * 0.9) } else { Value::Null } })
        } else {
            Value::Null
        };
        let counted = summary && random.next() < 0.25;
        let statistic = if counted {
            "count"
        } else if summary {
            STATISTICS[(random.next() * 7.0) as usize]
        } else {
            "mean"
        };
        let ys: Vec<usize> = if counted { Vec::new() } else { (0..count).collect() };
        let settings = settings(
            kind,
            json!({
                "ys": ys, "x": x, "color": color, "panel": panel, "size": size, "statistic": statistic,
                "overlay": overlay && !counted, "shared": random.next() < 0.6, "filter": filter,
            }),
        );
        compared += usize::from(same(referee, &columns, &settings, &format!("picture {k}, {rows} rows: {settings}"))?);
    }
    if compared < 80 { Err(format!("only {compared} of 90 pictures gave results")) } else { Ok(()) }
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base = [1.0, 2.5, -3.0, 4.25, 0.5, 7.0, 2.0, 2.0, 9.5, -1.5, 3.0, 6.0];
    for (label, scale, shift) in
        [("near 1e149", 1e149, 0.0), ("near 1e-150", 1e-150, 0.0), ("a billion off", 1e-3, 1e9), ("all alike", 0.0, 7.0)]
    {
        let columns = [
            numeric("Y", base.iter().map(|v| Some(v * scale + shift)).collect()),
            numeric("X", (0..12).map(|i| Some(f64::from(i % 3))).collect()),
            numeric("Color", (0..12).map(|i| Some(f64::from(i / 6))).collect()),
        ];
        for kind in KINDS {
            let x = if kind == "histogram" { -1 } else { 1 };
            let change = json!({ "ys": [0], "x": x, "color": 2 });
            if !same(referee, &columns, &settings(kind, change), &format!("a {kind} {label}"))? {
                return Err(format!("a {kind} {label}: both engines refused it"));
            }
        }
    }
    // Groups of one value and of no spread, and points on a line exactly.
    let few = [
        numeric("Y", [1.5, 2.5, 4.0, 3.0, 3.0, 3.0].map(Some).to_vec()),
        numeric("Group", [0.0, 0.0, 1.0, 2.0, 2.0, 2.0].map(Some).to_vec()),
        numeric("Line", [3.0, 5.0, 8.0, 6.0, 6.0, 6.0].map(Some).to_vec()),
    ];
    for kind in ["boxplot", "interval", "means", "bar", "individual"] {
        same(referee, &few, &settings(kind, json!({ "ys": [0], "x": 1 })), &format!("small groups, {kind}"))?;
    }
    same(referee, &few, &settings("scatter", json!({ "ys": [0], "x": 2 })), "points on a line")?;
    // Thirty panels, of which 24 fit, and enough points to thin them.
    let mut random = create_random(20261229);
    let many = [
        numeric("Y", values(&mut random, 9000, 50.0, 8.0, 3)),
        numeric("X", values(&mut random, 9000, 20.0, 5.0, 3)),
        numeric("Cavity", (0..9000).map(|i| Some(f64::from(i % 30))).collect()),
    ];
    for (kind, change) in [
        ("histogram", json!({ "ys": [0], "panel": 2 })),
        ("scatter", json!({ "ys": [0], "x": 1 })),
        ("series", json!({ "ys": [0] })),
        ("boxplot", json!({ "ys": [0], "x": 2 })),
        ("dotplot", json!({ "ys": [0] })),
    ] {
        if !same(referee, &many, &settings(kind, change), &format!("9,000 rows, {kind}"))? {
            return Err(format!("9,000 rows, {kind}: both engines refused it"));
        }
    }
    // Both refuse what cannot be drawn.
    if same(referee, &many, &settings("individual", json!({ "ys": [0] })), "too many values")? {
        return Err("9,000 individual values were drawn".into());
    }
    Ok(())
}
