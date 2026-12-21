//! Best subsets: the Show-code Python, which fits every subset exactly in fractions, against the
//! Rust engine's double-double ranking and refits, on the reference cases (Hald's cement every way,
//! the wrinkle study, an aliased predictor, too few rows, an exact plane, values near 1e200 and a
//! flat response), seeded random data sets (two to seven predictors, some in every model, one to
//! three models of each size, related predictors and missing cells) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("best subsets: the reference cases", references),
    ("best subsets: 30 seeded random data sets", random),
    ("best subsets: missing cells, one predictor, far values", edges),
];

const COMMAND: &str = "stat.regression.best-subsets";

/// Whether both engines gave a result; an error if they disagree.
fn fit(
    referee: &mut Referee,
    y: Vec<Option<f64>>,
    free: Vec<Vec<Option<f64>>>,
    always: Vec<Vec<Option<f64>>>,
    best: usize,
    label: &str,
) -> Result<bool> {
    let mut columns: Vec<Column> = vec![numeric("Y", y)];
    let free_at: Vec<usize> = (0..free.len()).map(|i| 1 + i).collect();
    columns.extend(free.into_iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values)));
    let always_at: Vec<usize> = (0..always.len()).map(|i| columns.len() + i).collect();
    columns.extend(always.into_iter().enumerate().map(|(i, values)| numeric(&format!("A{}", i + 1), values)));
    let settings = json!({ "response": 0, "free": free_at, "always": always_at, "best": best });
    match referee.verdict(COMMAND, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn columns(value: &Value) -> Vec<Vec<Option<f64>>> {
    value.as_array().into_iter().flatten().map(floats).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("fit-regression.json")?;
    let cases = refs["bestSubsets"].as_array().ok_or("no best subsets cases")?;
    for case in cases {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let best = input["best"].as_u64().unwrap_or(1) as usize;
        if !fit(referee, floats(&input["y"]), columns(&input["free"]), columns(&input["always"]), best, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    if cases.len() < 9 {
        return Err(format!("only {} best subsets reference cases", cases.len()));
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    for k in 0..30 {
        let free = 2 + (random.next() * 6.0).floor() as usize;
        let always = if k % 4 == 1 { 1 } else { 0 };
        let best = 1 + (random.next() * 3.0).floor() as usize;
        let n = free + always + 3 + (random.next() * 30.0).floor() as usize;
        let decimals = [0, 1, 2, 3][(random.next() * 4.0).floor() as usize];
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let effects: Vec<f64> = (0..free + always).map(|j| if j % 3 == 2 { 0.0 } else { (random.next() - 0.5) * 6.0 }).collect();
        let noise = [0.05, 1.0, 4.0][(random.next() * 3.0).floor() as usize];
        let start = [0.0, 50.0, 1e3][(random.next() * 3.0).floor() as usize];
        let mut x: Vec<Vec<Option<f64>>> = vec![Vec::new(); free + always];
        let mut y = Vec::new();
        for i in 0..n {
            let mut row: Vec<f64> = (0..free + always).map(|_| (random.next() * 10.0 * 100.0).round() / 100.0).collect();
            // Related predictors: the second moves with the first.
            if k % 3 == 0 {
                row[1] = row[0] + 0.3 * normal(&mut random);
            }
            let truth = 20.0 + row.iter().zip(&effects).map(|(v, b)| v * b).sum::<f64>();
            y.push(Some(round(truth + noise * normal(&mut random))));
            for (j, value) in row.iter().enumerate() {
                x[j].push(Some(start + value));
            }
            if k % 7 == 4 && i % 6 == 1 {
                if i % 2 == 0 {
                    y[i] = None;
                } else {
                    x[0][i] = None;
                }
            }
        }
        let always_columns = x.split_off(free);
        let label = format!("random best subsets {k} ({free} free, {always} always, best {best}, {n} rows)");
        if !fit(referee, y, x, always_columns, best, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let y = [3.1, 4.2, 6.8, 7.1, 9.9, 10.2, 13.0, 15.1];
    let x1 = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0];
    // One free predictor.
    fit(referee, some(&y), vec![some(&x1)], vec![], 1, "one free predictor")?;
    // A predictor in every model that is a free one's double: the free one is left out wherever it is.
    let double: Vec<f64> = x1.iter().map(|v| 2.0 * v).collect();
    fit(referee, some(&y), vec![some(&x1), some(&x2)], vec![some(&double)], 2, "a free predictor aliased with one in every model")?;
    // Values near 1e-150.
    let tiny = |values: &[f64]| values.iter().map(|v| Some(v * 1e-150)).collect::<Vec<_>>();
    fit(referee, tiny(&y), vec![tiny(&x1), tiny(&x2)], vec![], 2, "values near 1e-150")?;
    // Too few rows for any subset: both refuse it.
    if fit(referee, some(&y[..2]), vec![some(&x1[..2]), some(&x2[..2])], vec![], 1, "two rows")? {
        return Err("two rows: a fit with no error degrees of freedom was not refused".to_owned());
    }
    Ok(())
}
