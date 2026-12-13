//! Graph › Bar chart and Graph › Pie chart: the Show-code Python against the Rust engine, on the
//! reference datasets and on seeded random ones with every setting (v1's
//! `categoryGraphs.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Referee, Test, numbers, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("bar chart: every reference case", bar_references),
    ("bar chart: 300 seeded random worksheets, with every kind of bar and setting", bar_random),
    ("bar chart: medians and standard deviations of large, tiny and offset values", bar_extremes),
    ("pie chart: 300 seeded random worksheets, with every setting", pie_random),
    ("pie chart: many small categories, which go into Other", pie_other),
];

const BAR_STATS: [&str; 8] = ["sum", "mean", "median", "minimum", "maximum", "stdev", "count", "missing"];
const BAR_LAYOUTS: [&str; 2] = ["cluster", "stack"];
const BAR_PERCENTS: [&str; 3] = ["none", "total", "category"];
const CATEGORY_ORDERS: [&str; 4] = ["alphabetical", "worksheet", "increasing", "decreasing"];

fn pick<T: Clone>(random: &mut SeededRandom, items: &[T]) -> T {
    items[(random.next() * items.len() as f64).floor() as usize].clone()
}

fn agree(referee: &mut Referee, id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    referee.agree(id, worksheet, settings, &format!("{label}: {settings}")).map(drop)
}

/// A category column of a few labels, numbers or text, with some rows left without one.
fn category_column(random: &mut SeededRandom, name: &str, rows: usize) -> Column {
    let is_text = random.next() < 0.6;
    let labels: Vec<&str> = if is_text {
        let lists: [&[&str]; 3] =
            [&["B", "a", "C", "b10", "b9"], &["Day", "Night"], &["L1", "L2", "L3", "L4", "L5", "L6", "L7", "L8", "L9", "L10", "L11"]];
        pick(random, &lists).to_vec()
    } else {
        Vec::new()
    };
    let length = (rows as i64 + (random.next() * 3.0).floor() as i64 - 1).max(0) as usize;
    if is_text {
        let values = (0..length).map(|_| if random.next() < 0.1 { None } else { Some(pick(random, &labels).to_owned()) }).collect();
        text(name, values)
    } else {
        let values = (0..length).map(|_| if random.next() < 0.1 { None } else { Some(pick(random, &[3.0, 1.0, 2.5, -1.0])) }).collect();
        numeric(name, values)
    }
}

/// Values of a table: counts and amounts, some negative or missing, or anything at all.
fn table_values(random: &mut SeededRandom, rows: usize) -> Vec<Option<f64>> {
    if random.next() < 0.3 {
        return random_values(random);
    }
    let scale = pick(random, &[1.0, 10.0, 1000.0, 0.01]);
    (0..rows).map(|_| if random.next() < 0.08 { None } else { Some(((random.next() - 0.1) * 100.0).round() * scale) }).collect()
}

/// A random worksheet: three value columns, then three category columns.
fn worksheet(random: &mut SeededRandom) -> Worksheet {
    let rows = pick(random, &[0, 1, 2, 5, 12, 40, 200]);
    let mut columns: Vec<Column> = ["Cost", "Hours", "Scrap"].iter().map(|name| numeric(name, table_values(random, rows))).collect();
    for name in ["Line", "Shift", "Area"] {
        columns.push(category_column(random, name, rows));
    }
    sheet(columns)
}

fn bar_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("category-graphs.json")?;
    for case in refs["bar"].as_array().ok_or("no bar cases")? {
        let input = &case["input"];
        let empty = Vec::new();
        let ys = input["ys"].as_array().unwrap_or(&empty);
        let categories = input["categories"].as_array().unwrap_or(&empty);
        let mut columns: Vec<Column> = ys.iter().map(|y| numeric(y[0].as_str().unwrap_or_default(), values_of(&y[1]))).collect();
        for category in categories {
            let labels = &category["labels"];
            let values: Vec<Option<String>> = match labels.get("runs").and_then(Value::as_array) {
                Some(runs) => runs
                    .iter()
                    .flat_map(|run| {
                        let label = run[0].as_str().map(str::to_owned);
                        std::iter::repeat_n(label, run[1].as_u64().unwrap_or(0) as usize)
                    })
                    .collect(),
                None => labels.as_array().unwrap_or(&empty).iter().map(|label| label.as_str().map(str::to_owned)).collect(),
            };
            columns.push(text(category["name"].as_str().unwrap_or_default(), values));
        }
        let or = |key: &str, default: &str| input[key].as_str().unwrap_or(default).to_owned();
        let settings = json!({
            "bars": input["bars"],
            "ys": (0..ys.len()).collect::<Vec<_>>(),
            "stat": or("stat", "sum"),
            "categories": (0..categories.len()).map(|i| ys.len() + i).collect::<Vec<_>>(),
            "layout": or("layout", "cluster"),
            "percent": or("percent", "none"),
            "order": or("order", "alphabetical"),
            "labels": true,
        });
        agree(referee, "graph.bar", &sheet(columns), &settings, case["name"].as_str().unwrap_or_default())?;
    }
    Ok(())
}

fn bar_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261216);
    for k in 0..300 {
        let worksheet = worksheet(&mut random);
        let bars = pick(&mut random, &["counts", "function", "table"]);
        let ys: Vec<usize> = if bars == "counts" { Vec::new() } else { (0..1 + (random.next() * 3.0).floor() as usize).collect() };
        let most = if bars == "counts" {
            2
        } else if ys.len() > 1 {
            1
        } else {
            2
        };
        let least = if bars == "counts" { 1 } else { 0 };
        let categories: Vec<usize> = (3..3 + least + (random.next() * (most - least + 1) as f64).floor() as usize).collect();
        let settings = json!({
            "bars": bars,
            "ys": ys,
            "stat": pick(&mut random, &BAR_STATS),
            "categories": categories,
            "layout": pick(&mut random, &BAR_LAYOUTS),
            "percent": pick(&mut random, &BAR_PERCENTS),
            "order": pick(&mut random, &CATEGORY_ORDERS),
            "labels": false,
        });
        agree(referee, "graph.bar", &worksheet, &settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn bar_extremes(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![
        numbers("Y", &[1e300, 3e300, 2e300, 1e-300, 3e-300, 2e-300, 1e8 + 0.01, 1e8 + 0.02, 1e8 + 0.04, 5.0, 5.0, 5.0]),
        text("G", ["a", "a", "a", "b", "b", "b", "c", "c", "c", "d", "d", "d"].iter().map(|g| Some((*g).to_owned())).collect()),
    ]);
    for stat in BAR_STATS {
        if stat == "sum" || stat == "mean" {
            continue; // 1e300 + 3e300 + 2e300 overflows in both, where Python raises
        }
        let settings = json!({ "bars": "function", "ys": [0], "stat": stat, "categories": [1], "layout": "cluster", "percent": "none", "order": "decreasing", "labels": false });
        agree(referee, "graph.bar", &worksheet, &settings, stat)?;
    }
    Ok(())
}

fn pie_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261217);
    for k in 0..300 {
        let worksheet = worksheet(&mut random);
        let pies = pick(&mut random, &["counts", "table"]);
        let count = 1 + (random.next() * 3.0).floor() as usize;
        let columns: Vec<usize> = if pies == "counts" { (3..3 + count).collect() } else { (0..count).collect() };
        let categories = if pies == "table" { pick(&mut random, &[3, 4, 5]) } else { -1 };
        let by = if random.next() < 0.4 { 5 } else { -1 };
        let order = pick(&mut random, &CATEGORY_ORDERS);
        let combine = pick(&mut random, &[None, None, Some(1), Some(5), Some(20), Some(50)]);
        let settings = json!({ "pies": pies, "columns": columns, "categories": categories, "by": by, "order": order, "combine": combine, "labels": "percent" });
        agree(referee, "graph.pie", &worksheet, &settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn pie_other(referee: &mut Referee) -> Result<()> {
    let labels: Vec<String> = (0..40).map(|i| format!("C{i}")).collect();
    let worksheet = sheet(vec![
        numbers("V", &(0..40).map(|i| f64::from(i % 7 + 1)).collect::<Vec<_>>()),
        text("L", labels.into_iter().map(Some).collect()),
    ]);
    for combine in [None, Some(2), Some(10)] {
        for order in CATEGORY_ORDERS {
            let settings = json!({ "pies": "table", "columns": [0], "categories": 1, "by": -1, "order": order, "combine": combine, "labels": "count" });
            agree(referee, "graph.pie", &worksheet, &settings, &format!("{combine:?} {order}"))?;
        }
    }
    Ok(())
}
