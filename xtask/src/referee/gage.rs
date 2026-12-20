//! Crossed and nested gage R&R: the Show-code Python against the Rust engine on the reference
//! cases, seeded random studies (both methods, one to four operators, with specification limits, a
//! tolerance or a historical standard deviation, rows in any order; nested ones with two to five
//! operators, parts numbered through or again for each operator) and the edges: an unbalanced
//! study, one part, a gage with no error, and values far from 0. The gage run chart likewise, on
//! its reference cases, seeded random studies (unbalanced ones and missing cells among them) and
//! its edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, texts};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("gage R&R (crossed): the reference cases", references),
    ("gage R&R (crossed): 60 seeded random studies, both methods", random_studies),
    ("gage R&R (crossed): unbalanced, one part, no gage error, values far from 0", edges),
    ("gage R&R (nested): the reference cases", nested_references),
    ("gage R&R (nested): 40 seeded random studies", nested_random),
    ("gage R&R (nested): unbalanced, one operator, no gage error, values far from 0", nested_edges),
    ("gage run chart: the reference cases", run_references),
    ("gage run chart: 40 seeded random studies, balanced or not", run_random),
    ("gage run chart: one part, single readings, no spread, values far from 0", run_edges),
];

/// A study: each part's readings by each operator, in trial order.
type Cells = Vec<Vec<Vec<f64>>>;

/// The study as worksheet rows, part, operator and reading, in the order `order` gives (an index
/// into the rows by part, then operator, then trial); one operator's study has no operator column.
fn columns(cells: &Cells, order: &[usize]) -> Vec<Column> {
    let mut rows: Vec<(usize, usize, f64)> = Vec::new();
    for (part, by_operator) in cells.iter().enumerate() {
        for (operator, trials) in by_operator.iter().enumerate() {
            rows.extend(trials.iter().map(|&value| (part, operator, value)));
        }
    }
    let rows: Vec<(usize, usize, f64)> = order.iter().map(|&index| rows[index]).collect();
    let operators = cells.first().map_or(0, Vec::len);
    let names: Vec<String> = rows.iter().map(|&(_, operator, _)| format!("Op {}", operator + 1)).collect();
    let mut columns = vec![numeric("Part", rows.iter().map(|&(part, _, _)| Some((part + 1) as f64)).collect())];
    if operators > 1 {
        columns.push(texts("Operator", &names.iter().map(|name| Some(name.as_str())).collect::<Vec<_>>()));
    }
    columns.push(numeric("Reading", rows.iter().map(|&(_, _, value)| Some(value)).collect()));
    columns
}

fn settings(operators: usize, input: &Value) -> Value {
    let one = operators <= 1;
    json!({
        "part": 0,
        "operator": if one { -1 } else { 1 },
        "column": if one { 1 } else { 2 },
        "method": input["method"],
        "alpha": input["alpha"],
        "multiplier": input["multiplier"],
        "lower": input["lower"],
        "upper": input["upper"],
        "tolerance": input["tolerance"],
        "historical": input["historical"],
    })
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, cells: &Cells, order: &[usize], input: &Value, label: &str) -> Result<bool> {
    let operators = cells.first().map_or(0, Vec::len);
    let worksheet = sheet(columns(cells, order));
    match referee
        .verdict("stat.quality.gage.crossed", &worksheet, &settings(operators, input))
        .map_err(|error| format!("{label}: {error}"))?
    {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn cells_of(value: &Value) -> Result<Cells> {
    let read = |value: &Value| -> Option<Cells> {
        value
            .as_array()?
            .iter()
            .map(|part| part.as_array()?.iter().map(|trials| trials.as_array()?.iter().map(Value::as_f64).collect()).collect())
            .collect()
    };
    read(value).ok_or_else(|| "a dataset that is not parts of operators of trials".to_owned())
}

fn count(cells: &Cells) -> usize {
    cells.iter().flatten().map(Vec::len).sum()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-rr.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let cells = cells_of(&refs["datasets"][input["cells"].as_str().ok_or("no dataset")?])?;
        let order: Vec<usize> = (0..count(&cells)).collect();
        if !same(referee, &cells, &order, input, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random_studies(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261219);
    let mut compared = 0;
    for k in 0..60 {
        let parts = 2 + (random.next() * 11.0).floor() as usize;
        let operators = 1 + (random.next() * 4.0).floor() as usize;
        let trials = 2 + (random.next() * 3.0).floor() as usize;
        let centre = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 10.0 };
        let (part_sd, operator_sd, inter_sd, repeat_sd) = (
            random.next() * 2.0,
            random.next() * 0.3,
            if random.next() < 0.4 { random.next() * 0.3 } else { 0.0 },
            0.02 + random.next() * 0.3,
        );
        let decimals = [1, 2, 3, 6][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let part_effects: Vec<f64> = (0..parts).map(|_| part_sd * normal(&mut random)).collect();
        let operator_effects: Vec<f64> = (0..operators).map(|_| operator_sd * normal(&mut random)).collect();
        let cells: Cells = part_effects
            .iter()
            .map(|&p| {
                operator_effects
                    .iter()
                    .map(|&o| {
                        let po = inter_sd * normal(&mut random);
                        (0..trials).map(|_| round(centre + p + o + po + repeat_sd * normal(&mut random))).collect()
                    })
                    .collect()
            })
            .collect();
        // The rows in a random order now and then, as a study is often written down.
        let mut order: Vec<usize> = (0..count(&cells)).collect();
        if k % 3 == 1 {
            let mut keyed: Vec<(f64, usize)> = order.iter().map(|&index| (random.next(), index)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            order = keyed.into_iter().map(|(_, index)| index).collect();
        }
        let method = if operators > 1 && k % 2 == 1 { "xbarR" } else { "anova" };
        let (lower, upper, tolerance, historical) = match k % 5 {
            0 => (json!(null), json!(null), json!(null), json!(null)),
            1 => (json!(centre - 3.0), json!(centre + 3.0), json!(null), json!(null)),
            2 => (json!(centre - 4.0), json!(null), json!(null), json!(1.5)),
            3 => (json!(null), json!(null), json!(5.0), json!(0.01)),
            _ => (json!(null), json!(centre + 2.5), json!(null), json!(null)),
        };
        let input = json!({
            "method": method,
            "alpha": ([0.05, 0.25, 0.1])[k % 3],
            "multiplier": if k % 4 == 3 { 5.15 } else { 6.0 },
            "lower": lower,
            "upper": upper,
            "tolerance": tolerance,
            "historical": historical,
        });
        let label = format!("case {k}: {parts} parts × {operators} operators × {trials} trials, {method}");
        compared += usize::from(same(referee, &cells, &order, &input, &label)?);
    }
    if compared < 55 {
        return Err(format!("only {compared} of 60 runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let input = |method: &str| json!({ "method": method, "alpha": 0.05, "multiplier": 6, "lower": null, "upper": null, "tolerance": null, "historical": null });
    let base: Cells = vec![
        vec![vec![1.2, 1.3], vec![1.25, 1.2], vec![1.3, 1.35]],
        vec![vec![2.4, 2.45], vec![2.5, 2.4], vec![2.45, 2.5]],
        vec![vec![3.1, 3.2], vec![3.15, 3.1], vec![3.3, 3.2]],
        vec![vec![1.9, 1.95], vec![2.0, 1.9], vec![1.95, 2.05]],
    ];
    let scaled = |scale: f64| -> Cells { base.iter().map(|p| p.iter().map(|o| o.iter().map(|v| v * scale).collect()).collect()).collect() };
    let mut unbalanced = base.clone();
    unbalanced[2][1].push(3.12);
    let cases: Vec<(&str, Cells)> = vec![
        ("a balanced study", base.clone()),
        ("an unbalanced study", unbalanced),
        ("one part", vec![base[0].clone()]),
        (
            "a gage with no error",
            vec![vec![vec![1.0, 1.0], vec![1.0, 1.0]], vec![vec![2.0, 2.0], vec![2.0, 2.0]], vec![vec![4.0, 4.0], vec![4.0, 4.0]]],
        ),
        ("parts that are all alike", vec![vec![vec![1.0, 1.1], vec![1.05, 1.0]], vec![vec![1.0, 1.1], vec![1.05, 1.0]]]),
        ("values near 1e160", scaled(1e160)),
        ("values near 1e-170", scaled(1e-170)),
        ("values a billion off", base.iter().map(|p| p.iter().map(|o| o.iter().map(|v| v + 1e9).collect()).collect()).collect()),
    ];
    for (label, cells) in cases {
        let order: Vec<usize> = (0..count(&cells)).collect();
        for method in ["anova", "xbarR"] {
            same(referee, &cells, &order, &input(method), &format!("{label}, {method}"))?;
        }
    }
    Ok(())
}

/// A nested study's rows, operator, part and reading, in the order `order` gives (an index into the
/// rows by operator, then part, then trial); `through` numbers the parts 1 to o·p, else 1 to p again
/// for each operator, which is the same study since a part belongs to one operator.
fn nested_columns(cells: &Cells, order: &[usize], through: bool) -> Vec<Column> {
    let mut rows: Vec<(usize, usize, f64)> = Vec::new();
    let mut numbered = 0;
    for (operator, parts) in cells.iter().enumerate() {
        for (part, trials) in parts.iter().enumerate() {
            numbered += 1;
            let name = if through { numbered } else { part + 1 };
            rows.extend(trials.iter().map(|&value| (operator, name, value)));
        }
    }
    let rows: Vec<(usize, usize, f64)> = order.iter().map(|&index| rows[index]).collect();
    let names: Vec<String> = rows.iter().map(|&(operator, _, _)| format!("Op {}", operator + 1)).collect();
    vec![
        texts("Operator", &names.iter().map(|name| Some(name.as_str())).collect::<Vec<_>>()),
        numeric("Part", rows.iter().map(|&(_, part, _)| Some(part as f64)).collect()),
        numeric("Reading", rows.iter().map(|&(_, _, value)| Some(value)).collect()),
    ]
}

/// Whether both gave a nested study's result; an error if they disagree.
fn nested_same(referee: &mut Referee, cells: &Cells, order: &[usize], through: bool, input: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(nested_columns(cells, order, through));
    let settings = json!({
        "part": 1,
        "operator": 0,
        "column": 2,
        "multiplier": input["multiplier"],
        "lower": input["lower"],
        "upper": input["upper"],
        "tolerance": input["tolerance"],
        "historical": input["historical"],
    });
    match referee.verdict("stat.quality.gage.nested", &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn nested_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-rr.json")?;
    for (k, case) in refs["nestedCases"].as_array().ok_or("no nested cases")?.iter().enumerate() {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let cells = cells_of(&refs["nestedDatasets"][input["cells"].as_str().ok_or("no dataset")?])?;
        let order: Vec<usize> = (0..count(&cells)).collect();
        if !nested_same(referee, &cells, &order, k % 2 == 0, input, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn nested_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261220);
    let mut compared = 0;
    for k in 0..40 {
        let operators = 2 + (random.next() * 4.0).floor() as usize;
        let parts = 2 + (random.next() * 7.0).floor() as usize;
        let trials = 2 + (random.next() * 3.0).floor() as usize;
        let centre = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 50.0 };
        let (operator_sd, part_sd, repeat_sd) = (random.next() * 0.8, random.next() * 3.0, 0.05 + random.next() * 0.5);
        let decimals = [1, 2, 3, 6][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let cells: Cells = (0..operators)
            .map(|_| {
                let o = operator_sd * normal(&mut random);
                (0..parts)
                    .map(|_| {
                        let p = part_sd * normal(&mut random);
                        (0..trials).map(|_| round(centre + o + p + repeat_sd * normal(&mut random))).collect()
                    })
                    .collect()
            })
            .collect();
        let mut order: Vec<usize> = (0..count(&cells)).collect();
        if k % 3 == 1 {
            let mut keyed: Vec<(f64, usize)> = order.iter().map(|&index| (random.next(), index)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            order = keyed.into_iter().map(|(_, index)| index).collect();
        }
        let (lower, upper, tolerance, historical) = match k % 5 {
            0 => (json!(null), json!(null), json!(null), json!(null)),
            1 => (json!(centre - 6.0), json!(centre + 6.0), json!(null), json!(null)),
            2 => (json!(centre - 8.0), json!(null), json!(null), json!(4.0)),
            3 => (json!(null), json!(null), json!(10.0), json!(0.01)),
            _ => (json!(null), json!(centre + 5.0), json!(null), json!(null)),
        };
        let input = json!({
            "multiplier": if k % 4 == 3 { 5.15 } else { 6.0 },
            "lower": lower,
            "upper": upper,
            "tolerance": tolerance,
            "historical": historical,
        });
        let label = format!("nested case {k}: {operators} operators × {parts} parts × {trials} trials");
        compared += usize::from(nested_same(referee, &cells, &order, k % 2 == 0, &input, &label)?);
    }
    if compared < 38 {
        return Err(format!("only {compared} of 40 nested runs gave results"));
    }
    Ok(())
}

fn nested_edges(referee: &mut Referee) -> Result<()> {
    let input = json!({ "multiplier": 6, "lower": null, "upper": null, "tolerance": null, "historical": null });
    let base: Cells = vec![
        vec![vec![1.2, 1.3], vec![2.4, 2.45], vec![3.1, 3.2]],
        vec![vec![1.25, 1.2], vec![2.5, 2.4], vec![3.15, 3.1]],
        vec![vec![1.3, 1.35], vec![2.45, 2.5], vec![3.3, 3.2]],
    ];
    let map =
        |f: &dyn Fn(f64) -> f64| -> Cells { base.iter().map(|o| o.iter().map(|p| p.iter().map(|&v| f(v)).collect()).collect()).collect() };
    let mut unbalanced = base.clone();
    unbalanced[1][2].push(3.12);
    let mut fewer = base.clone();
    fewer[2].pop();
    let cases: Vec<(&str, Cells)> = vec![
        ("a balanced study", base.clone()),
        ("a part measured three times", unbalanced),
        ("an operator with fewer parts", fewer),
        ("one operator", vec![base[0].clone()]),
        ("one part each", base.iter().map(|o| vec![o[0].clone()]).collect()),
        ("a gage with no error", vec![vec![vec![1.0, 1.0], vec![2.0, 2.0]], vec![vec![3.0, 3.0], vec![4.0, 4.0]]]),
        ("values near 1e160", map(&|v| v * 1e160)),
        ("values near 1e-170", map(&|v| v * 1e-170)),
        ("values a billion off", map(&|v| v + 1e9)),
    ];
    for (label, cells) in cases {
        let order: Vec<usize> = (0..count(&cells)).collect();
        for through in [true, false] {
            nested_same(
                referee,
                &cells,
                &order,
                through,
                &input,
                &format!("{label}, parts numbered {}", if through { "through" } else { "again" }),
            )?;
        }
    }
    Ok(())
}

/// Whether both gave the same run chart; an error if they disagree.
fn run_same(referee: &mut Referee, cells: &Cells, order: &[usize], label: &str) -> Result<bool> {
    let operators = cells.first().map_or(0, Vec::len);
    let worksheet = sheet(columns(cells, order));
    let one = operators <= 1;
    let settings = json!({ "part": 0, "operator": if one { -1 } else { 1 }, "column": if one { 1 } else { 2 } });
    match referee.verdict("stat.quality.gage.run-chart", &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn run_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-rr.json")?;
    for case in refs["runCases"].as_array().ok_or("no run chart cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let cells = cells_of(&case["cells"])?;
        let order: Vec<usize> = (0..count(&cells)).collect();
        if !run_same(referee, &cells, &order, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn run_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261221);
    for k in 0..40 {
        let parts = 1 + (random.next() * 12.0).floor() as usize;
        let operators = 1 + (random.next() * 4.0).floor() as usize;
        let trials = 1 + (random.next() * 4.0).floor() as usize;
        let centre = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 10.0 };
        let decimals = [1, 2, 3, 6][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let (part_sd, operator_sd, repeat_sd) = (random.next() * 2.0, random.next() * 0.3, 0.02 + random.next() * 0.3);
        let operator_effects: Vec<f64> = (0..operators).map(|_| operator_sd * normal(&mut random)).collect();
        let mut cells: Cells = (0..parts)
            .map(|_| {
                let p = part_sd * normal(&mut random);
                operator_effects
                    .iter()
                    .map(|&o| (0..trials).map(|_| round(centre + p + o + repeat_sd * normal(&mut random))).collect())
                    .collect()
            })
            .collect();
        // Every third study unbalanced: a reading more here, one fewer there.
        if k % 3 == 2 {
            for row in &mut cells {
                for trials in row.iter_mut() {
                    if random.next() < 0.3 {
                        trials.push(round(centre + repeat_sd * normal(&mut random)));
                    } else if random.next() < 0.2 && trials.len() > 1 {
                        trials.pop();
                    }
                }
            }
        }
        let mut order: Vec<usize> = (0..count(&cells)).collect();
        if k % 4 == 1 {
            let mut keyed: Vec<(f64, usize)> = order.iter().map(|&index| (random.next(), index)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            order = keyed.into_iter().map(|(_, index)| index).collect();
        }
        if !run_same(referee, &cells, &order, &format!("random run chart {k}"))? {
            return Err(format!("random run chart {k}: both engines refused it"));
        }
    }
    Ok(())
}

fn run_edges(referee: &mut Referee) -> Result<()> {
    let base: Cells = vec![
        vec![vec![1.2, 1.3], vec![1.25, 1.2], vec![1.3, 1.35]],
        vec![vec![2.4, 2.45], vec![2.5, 2.4], vec![2.45, 2.5]],
        vec![vec![3.1, 3.2], vec![3.15, 3.1], vec![3.3, 3.2]],
    ];
    let map =
        |f: &dyn Fn(f64) -> f64| -> Cells { base.iter().map(|o| o.iter().map(|p| p.iter().map(|&v| f(v)).collect()).collect()).collect() };
    let cases: Vec<(&str, Cells)> = vec![
        ("one part", vec![base[0].clone()]),
        ("one reading", vec![vec![vec![4.2]]]),
        ("single readings", base.iter().map(|o| o.iter().map(|p| vec![p[0]]).collect()).collect()),
        ("no spread", vec![vec![vec![5.0, 5.0], vec![5.0, 5.0]], vec![vec![5.0, 5.0], vec![5.0, 5.0]]]),
        ("one operator", base.iter().map(|o| vec![o[0].clone()]).collect()),
        ("values near 1e160", map(&|v| v * 1e160)),
        ("values near 1e-170", map(&|v| v * 1e-170)),
        ("values a billion off", map(&|v| v + 1e9)),
        ("negative values", map(&|v| -v)),
    ];
    for (label, cells) in cases {
        let order: Vec<usize> = (0..count(&cells)).collect();
        if !run_same(referee, &cells, &order, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}
