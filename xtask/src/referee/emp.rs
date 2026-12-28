//! EMP crossed: the Show-code Python against the Rust engine on the reference cases, seeded random
//! studies (both methods, two to four operators, two to ten trials so the repeatability chart takes
//! ranges and standard deviations, a given increment now and then, rows in any order) and the
//! edges: two operators, a gage with no error, parts that are all alike, an unbalanced study, and
//! values far from 0.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, texts};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("EMP crossed: the reference cases", references),
    ("EMP crossed: 40 seeded random studies, both methods", random_studies),
    ("EMP crossed: two operators, no gage error, alike parts, unbalanced, values far from 0", edges),
];

/// A study: each part's readings by each operator, in trial order.
type Cells = Vec<Vec<Vec<f64>>>;

/// The study as worksheet rows, part, operator and reading, in the order `order` gives (an index
/// into the rows by part, then operator, then trial).
fn columns(cells: &Cells, order: &[usize]) -> Vec<Column> {
    let mut rows: Vec<(usize, usize, f64)> = Vec::new();
    for (part, by_operator) in cells.iter().enumerate() {
        for (operator, trials) in by_operator.iter().enumerate() {
            rows.extend(trials.iter().map(|&value| (part, operator, value)));
        }
    }
    let rows: Vec<(usize, usize, f64)> = order.iter().map(|&index| rows[index]).collect();
    let names: Vec<String> = rows.iter().map(|&(_, operator, _)| format!("Op {}", operator + 1)).collect();
    vec![
        numeric("Part", rows.iter().map(|&(part, _, _)| Some((part + 1) as f64)).collect()),
        texts("Operator", &names.iter().map(|name| Some(name.as_str())).collect::<Vec<_>>()),
        numeric("Reading", rows.iter().map(|&(_, _, value)| Some(value)).collect()),
    ]
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, cells: &Cells, order: &[usize], input: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns(cells, order));
    let settings = json!({
        "part": 0,
        "operator": 1,
        "column": 2,
        "method": input["method"],
        "alpha": input["alpha"],
        "decision": input["decision"],
        "increment": input["increment"],
    });
    match referee.verdict("stat.quality.gage.emp", &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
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
    let refs = reference("emp-crossed.json")?;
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
    let mut random = create_random(20261220);
    let mut compared = 0;
    for k in 0..40 {
        let parts = 2 + (random.next() * 11.0).floor() as usize;
        let operators = 2 + (random.next() * 3.0).floor() as usize;
        let trials = if k % 8 == 5 { 9 + (random.next() * 2.0).floor() as usize } else { 2 + (random.next() * 3.0).floor() as usize };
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
        let method = if k % 2 == 1 { "xbarR" } else { "anova" };
        let input = json!({
            "method": method,
            "alpha": ([0.05, 0.25, 0.1])[k % 3],
            "decision": ([0.05, 0.01, 0.1, 0.001])[k % 4],
            "increment": if k % 5 == 2 { json!(10f64.powi(-decimals)) } else if k % 5 == 4 { json!(0.5) } else { json!(null) },
        });
        let label = format!("case {k}: {parts} parts × {operators} operators × {trials} trials, {method}");
        compared += usize::from(same(referee, &cells, &order, &input, &label)?);
    }
    if compared < 36 {
        return Err(format!("only {compared} of 40 runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let input = |method: &str| json!({ "method": method, "alpha": 0.05, "decision": 0.05, "increment": null });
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
        ("two operators", base.iter().map(|p| p[..2].to_vec()).collect()),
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
