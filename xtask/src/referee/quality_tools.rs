//! Stat › Quality Tools › Run chart, Chunky-data check and Cause-and-effect diagram: the Show-code
//! Python against the Rust engine, on the reference datasets and on seeded random worksheets with
//! every layout and setting, agreeing to 12 significant digits or both refusing the data (v1's
//! `qualityTools.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Referee, Test, Verdict, check, dates, none, numbers, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("run chart: the reference datasets, with both plots", run_references),
    ("run chart: 100 seeded random worksheets, with every layout", run_random),
    ("run chart: long series, whose runs' variance needs exact whole numbers", run_long),
    ("chunky data: the reference datasets, with the increment found and given", chunky_references),
    ("chunky data: 100 seeded random worksheets, with every layout and increment", chunky_random),
    ("chunky data: the same increment in values far apart and the extreme doubles", chunky_extremes),
    ("run chart: refuses subgroup means whose sum overflows, as math.fsum raises", run_overflow),
    ("quality tools: only the last data of a repeated name", repeated_names),
    ("cause-and-effect: blanks, repeats, white space, quotes, numbers and dates", cause_effect),
];

/// The two engines agree, or both refused.
fn agree(referee: &mut Referee, id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    match referee.verdict(id, worksheet, settings)? {
        Verdict::Differ(found) => none(&found, label),
        Verdict::BothRefused => Ok(()),
    }
}

/// The two engines agree (and neither refused).
fn agree_strictly(referee: &mut Referee, id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    match referee.verdict(id, worksheet, settings)? {
        Verdict::Differ(found) => none(&found, label),
        Verdict::BothRefused => Err(format!("{label}: both refused")),
    }
}

/// The worksheet and layout of a reference case's data: `(worksheet, layout, columns, subgroup)`.
fn setup(data: &Value) -> (Worksheet, &'static str, Vec<usize>, Value) {
    if let Some(rows) = data["rows"].as_array() {
        let width = rows[0].as_array().map_or(0, Vec::len);
        let columns: Vec<Column> =
            (0..width).map(|j| numeric(&format!("X{}", j + 1), rows.iter().map(|row| row[j].as_f64()).collect())).collect();
        return (sheet(columns), "rows", (0..width).collect(), json!({ "kind": "number", "value": 1 }));
    }
    let mut columns = vec![numeric("Data", super::values_of(&data["values"]))];
    let subgroup = if data["ids"].is_array() {
        columns.push(numeric("ID", super::values_of(&data["ids"])));
        json!({ "kind": "column", "column": 1 })
    } else {
        json!({ "kind": "number", "value": data["size"].as_f64().unwrap_or(1.0) })
    };
    (sheet(columns), "column", vec![0], subgroup)
}

/// A random worksheet: one or two columns of varied values, by single values, subgroups of a size,
/// an ID column or rows: `(worksheet, layout, columns, subgroup)`.
fn worksheet(random: &mut SeededRandom, values: fn(&mut SeededRandom) -> Vec<Option<f64>>) -> (Worksheet, &'static str, Vec<usize>, Value) {
    let count = 1 + (random.next() * 2.0).floor() as usize;
    let mut columns: Vec<Column> = (0..count)
        .map(|j| {
            let name = ["Bore", "Gap", ""][(random.next() * 3.0).floor() as usize];
            let name = if name.is_empty() { format!("C{}", j + 1) } else { name.to_owned() };
            numeric(&name, values(random))
        })
        .collect();
    let rows = columns.iter().map(|column| column.values.len()).max().unwrap_or(0);
    let chosen: Vec<usize> = (0..count).collect();
    let pick = random.next();
    let mut layout = "column";
    let mut subgroup = json!({ "kind": "number", "value": 1 });
    if pick < 0.15 && count == 2 {
        layout = "rows";
    } else if pick < 0.5 {
        subgroup = json!({ "kind": "number", "value": 2 + (random.next() * 5.0).floor() as usize });
    } else if pick < 0.7 {
        let lot = (0..rows).map(|i| Some((i as f64 / (1.0 + (random.next() * 4.0).floor())).floor())).collect();
        columns.push(numeric("Lot", lot));
        subgroup = json!({ "kind": "column", "column": columns.len() - 1 });
    }
    (sheet(columns), layout, chosen, subgroup)
}

/// Values recorded to a step, as real measurements are, with missing ones; sometimes the
/// descriptive tests' wide values.
fn recorded(random: &mut SeededRandom) -> Vec<Option<f64>> {
    if random.next() < 0.3 {
        return random_values(random);
    }
    let step = [0.001, 0.01, 0.05, 0.5, 1.0, 10.0][(random.next() * 6.0).floor() as usize];
    let center = [0.0, 12.0, 250.0, -3.0, 1e6][(random.next() * 5.0).floor() as usize];
    let n = [0, 1, 2, 5, 12, 30, 80][(random.next() * 7.0).floor() as usize];
    let spread = 1.0 + (random.next() * 8.0).floor();
    (0..n)
        .map(|_| {
            if random.next() < 0.08 {
                None
            } else {
                Some(((center + ((random.next() * spread).floor() - spread / 2.0) * step) * 1e6).round() / 1e6)
            }
        })
        .collect()
}

fn run_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("quality-tools.json")?;
    for case in refs["runChart"].as_array().ok_or("no run charts")? {
        let (worksheet, layout, columns, subgroup) = setup(&case["data"]);
        for plot in ["mean", "median"] {
            let settings = json!({ "layout": layout, "columns": columns, "subgroup": subgroup, "plot": plot });
            agree_strictly(referee, "stat.quality.run-chart", &worksheet, &settings, &format!("{}, {plot}", case["name"]))?;
        }
    }
    Ok(())
}

fn run_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261209);
    for k in 0..100 {
        let (worksheet, layout, columns, subgroup) = worksheet(&mut random, recorded);
        let plot = if random.next() < 0.5 { "mean" } else { "median" };
        let settings = json!({ "layout": layout, "columns": columns, "subgroup": subgroup, "plot": plot });
        agree_strictly(referee, "stat.quality.run-chart", &worksheet, &settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn run_long(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(11);
    let values: Vec<f64> = (0..70_000).map(|_| (random.next() * 1000.0).round() / 10.0).collect();
    let settings = json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "plot": "mean" });
    agree_strictly(referee, "stat.quality.run-chart", &sheet(vec![numbers("X", &values)]), &settings, "70,000 values")
}

fn chunky_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("quality-tools.json")?;
    for case in refs["chunky"]["cases"].as_array().ok_or("no chunky cases")? {
        let (worksheet, layout, columns, subgroup) = setup(&case["data"]);
        for increment in [case["settings"]["increment"].clone(), Value::Null, json!(0.001), json!(0.2)] {
            let settings = json!({ "layout": layout, "columns": columns, "subgroup": subgroup, "increment": increment });
            agree_strictly(referee, "stat.quality.chunky-data", &worksheet, &settings, &format!("{}, {increment}", case["name"]))?;
        }
    }
    Ok(())
}

fn chunky_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261210);
    let mut refused = 0;
    for k in 0..100 {
        let (worksheet, layout, columns, subgroup) = worksheet(&mut random, recorded);
        let increment = if random.next() < 0.7 { None } else { Some([0.01, 0.5, 1e-12, 3.0][(random.next() * 4.0).floor() as usize]) };
        let settings = json!({ "layout": layout, "columns": columns, "subgroup": subgroup, "increment": increment });
        match referee.verdict("stat.quality.chunky-data", &worksheet, &settings)? {
            Verdict::BothRefused => refused += 1,
            Verdict::Differ(found) => none(&found, &format!("case {k}"))?,
        }
    }
    // Some limits too large to count their values in, which both refuse; most runs give checks.
    check(refused < 10, || format!("{refused} refused"))
}

fn chunky_extremes(referee: &mut Referee) -> Result<()> {
    let cases: [&[f64]; 10] = [
        &[1e30, 1e-12, 5.0],
        &[-0.0, 0.0, 0.5, -0.5],
        &[5e-324, 1e-323, 0.0],
        &[1.797_693_134_862_315_7e308, 1e308, 1e-300],
        &[0.1 + 0.2, 0.6, 1.25, 1.0 / 3.0],
        &[123456789012.5, 123456789012.25, 7e-8],
        &[-1e-5, 2.5e-6, 1e-6],
        &[-1e308, 1e308],
        &[-9e307, 9e307, 9e307],
        &[-1e308, 1e308, 0.0],
    ];
    let settings = json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "increment": null });
    for values in cases {
        agree(referee, "stat.quality.chunky-data", &sheet(vec![numbers("X", values)]), &settings, &format!("{values:?}"))?;
    }
    Ok(())
}

fn run_overflow(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![numbers("X", &[1e308, 1e308, 1.0, 2.0])]);
    let settings = json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 2 }, "plot": "mean" });
    check(matches!(referee.verdict("stat.quality.run-chart", &worksheet, &settings)?, Verdict::BothRefused), || {
        "means: not both refused".to_owned()
    })?;
    let settings = json!({ "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 2 }, "plot": "median" });
    agree_strictly(referee, "stat.quality.run-chart", &worksheet, &settings, "medians")
}

fn repeated_names(referee: &mut Referee) -> Result<()> {
    let settings = json!({ "layout": "column", "columns": [0, 1], "subgroup": { "kind": "number", "value": 1 }, "increment": 1e-12 });
    let worksheet = sheet(vec![numbers("X", &[0.0, 1e300, 0.0]), numbers("X", &[1.0, 2.0, 3.0])]);
    agree_strictly(referee, "stat.quality.chunky-data", &worksheet, &settings, "chunky")?;
    let settings = json!({ "layout": "column", "columns": [0, 1, 2], "subgroup": { "kind": "number", "value": 1 }, "plot": "mean" });
    let worksheet = sheet(vec![numbers("A", &[1.0, 2.0, 3.0]), numbers("B", &[4.0, 6.0, 5.0]), numbers("A", &[9.0, 7.0, 8.0, 1.0])]);
    agree_strictly(referee, "stat.quality.run-chart", &worksheet, &settings, "run chart")
}

/// Milliseconds since 1970 of a UTC date.
fn utc(year: i64, month: i64, day: i64) -> f64 {
    // Days from the civil date (Howard Hinnant's algorithm), month from 1.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    ((era * 146_097 + doe - 719_468) * 86_400_000) as f64
}

fn cause_effect(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(5);
    let words = [
        "Training",
        " Training",
        "New hire",
        "",
        "  ",
        "He said \"too hot\"",
        "a\nb",
        "back\\slash",
        "ñandú",
        " Fatigue\u{3000}",
        "\u{1c}Sep\u{1f}",
        "Wear",
    ];
    for k in 0..40 {
        let people = (0..(random.next() * 30.0).floor() as usize)
            .map(|_| if random.next() < 0.1 { None } else { Some(words[(random.next() * words.len() as f64).floor() as usize].to_owned()) })
            .collect();
        let temp = (0..(random.next() * 10.0).floor() as usize)
            .map(|_| if random.next() < 0.2 { None } else { Some((random.next() * 40.0).round() / 2.0) })
            .collect();
        let day = utc(2026, 12, 7);
        let columns = vec![
            text("People", people),
            numeric("Temp", temp),
            dates("When", vec![Some(day), None, Some(day), Some(utc(2025, 1, 1))]),
            text("Many", (0..260).map(|i| Some(format!("Cause {}", i % 230))).collect()),
        ];
        let effect = if random.next() < 0.2 { "" } else { "  Shaft too large " };
        let branches: Vec<Value> = [("Personnel", 0), ("", 1), (" Dates ", 2), ("Methods", -1), ("", -1), ("Many", 3)]
            .into_iter()
            .filter(|_| random.next() < 0.8)
            .map(|(label, column)| json!({ "label": label, "column": column }))
            .collect();
        let drop_empty = random.next() < 0.5;
        let settings = json!({ "effect": effect, "branches": branches, "dropEmpty": drop_empty });
        agree_strictly(referee, "stat.quality.cause-effect", &sheet(columns), &settings, &format!("case {k}"))?;
    }
    Ok(())
}
