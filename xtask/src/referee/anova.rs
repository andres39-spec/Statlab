//! One-way ANOVA: the Show-code Python against the Rust engine on the reference cases, seeded random
//! worksheets (a response with a factor column, or one column per level, every comparison), and
//! the edges where a level has one value or none.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Difference, Referee, Test, Verdict, none, numeric, reference, sheet, texts, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("one-way ANOVA: the reference cases", references),
    ("one-way ANOVA: 60 seeded random worksheets, every comparison", random_worksheets),
    ("one-way ANOVA: levels of one value or none, nothing varies, levels far apart, text levels", edges),
];

/// The pair a path such as `result.comparisons[1].pairs[3].upper` names, in the Python's result.
fn pair_of<'a>(python: &'a Value, path: &str) -> Option<&'a Value> {
    let index = |key: &str| -> Option<usize> {
        let start = path.find(key)? + key.len();
        path[start..].split(']').next()?.parse().ok()
    };
    let result = python.get("result").unwrap_or(python);
    result.get("comparisons")?.get(index("comparisons[")?)?.get("pairs")?.get(index("pairs[")?)
}

/// The differences left once the Show-code Python is allowed what SciPy's `studentized_range`
/// loses, which the engine (its own integration, held to mpmath within about 1e-15) does not. Its
/// upper tail is 1 minus its distribution function, so Tukey's and Games-Howell's adjusted p-values
/// are off by up to about 1.3e-12 (at p ≈ 1e-4 with 16 degrees of freedom); its quantile, the
/// critical value, by about 7.5e-14 of itself, which moves an interval's end by that much of the
/// half-width, an end that can cancel to far less than the difference and half-width it adds; and
/// its distribution function, Fisher's simultaneous confidence, by a few 1e-15. With 2 levels both
/// take Student's t, exactly; Fisher's own intervals and p-values are Student's t too.
pub(super) fn scipy_slack(python: &Value, found: Vec<Difference>) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|difference| {
            let (Some(a), Some(b)) = (difference.python.as_f64(), difference.rust.as_f64()) else { return true };
            let off = (a - b).abs();
            let path = &difference.path;
            if !path.contains(".comparisons[") {
                return true;
            }
            if path.ends_with(".confidence") {
                return off > 5e-14;
            }
            // Both integrate the studentized range's upper tail itself, so a p-value keeps its
            // digits however small: 5e-12 of it below 1, and within 1e-9 of it in the far tail.
            if path.contains(".pairs[") && path.ends_with(".p") {
                return off > (1e-9 * a.abs().max(b.abs())).min(5e-12) + 1e-300;
            }
            if path.ends_with(".lower") || path.ends_with(".upper") {
                let scale = pair_of(python, path).map_or(0.0, |pair| {
                    let get = |key: &str| pair[key].as_f64().unwrap_or(0.0);
                    get("diff").abs() + (get("upper") - get("lower")).abs() / 2.0
                });
                return off > 1e-12 * scale;
            }
            true
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree beyond SciPy's slack.
fn same(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict("stat.anova.one-way", &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) if found.is_empty() => Ok(true),
        Verdict::Differ(found) => {
            // The Python's own result, for the pairs whose interval ends the slack measures.
            let (python, _) = referee.compare("stat.anova.one-way", &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
            none(&scipy_slack(&python, found), label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// NIST's SmLs rule (as the engine's tests read it): treatment 1 centred on .4, the even ones on
/// .3, the other odd ones on .5, each its centre and then `replicates` pairs 0.1 below and above.
fn smls(level: &Value) -> Vec<Option<f64>> {
    let lead = level["lead"].as_str().unwrap_or("0");
    let replicates = level["replicates"].as_u64().unwrap_or(0);
    let t = level["treatment"].as_u64().unwrap_or(0) + 1;
    let centre = if t == 1 {
        4
    } else if t.is_multiple_of(2) {
        3
    } else {
        5
    };
    let value = |digit: u64| format!("{lead}.{digit}").parse::<f64>().ok();
    let mut values = vec![value(centre)];
    for _ in 0..replicates {
        values.push(value(centre - 1));
        values.push(value(centre + 1));
    }
    values
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("anova-tests.json")?;
    let datasets = &refs["datasets"];
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let columns: Vec<Column> = input["levels"]
            .as_array()
            .ok_or("no levels")?
            .iter()
            .enumerate()
            .map(|(index, level)| {
                let values = match level {
                    Value::String(name) => values_of(&datasets[name.as_str()]),
                    Value::Object(_) => smls(level),
                    _ => values_of(level),
                };
                numeric(&format!("Level {}", index + 1), values)
            })
            .collect();
        let settings = json!({
            "columns": (0..columns.len()).collect::<Vec<_>>(),
            "factor": -1,
            "equalVariances": input["equalVariances"],
            "level": input["level"],
            "comparisons": input["comparisons"],
        });
        if !same(referee, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// Seeded levels: 2 to 7 of them, 1 to 14 values each around means a little apart, with spreads
/// that differ now and then, values rounded or offset far from 0, a few missing.
fn levels(random: &mut impl Random) -> Vec<Vec<Option<f64>>> {
    let count = 2 + (random.next() * 6.0).floor() as usize;
    let offset = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 0.0 };
    let step = [0.0, 0.2, 0.5, 1.5][(random.next() * 4.0).floor() as usize];
    let uneven = random.next() < 0.4;
    let round = random.next() < 0.3;
    (0..count)
        .map(|level| {
            let size = 1 + (random.next() * 14.0).floor() as usize;
            let spread = if uneven { 0.2 + random.next() * 3.0 } else { 1.0 };
            (0..size)
                .map(|_| {
                    if random.next() < 0.05 {
                        return None;
                    }
                    let draw: f64 = (0..3).map(|_| random.next()).sum::<f64>() - 1.5;
                    let value = level as f64 * step + spread * draw;
                    Some(offset + if round { (value * 10.0).round() / 10.0 } else { value })
                })
                .collect()
        })
        .collect()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    let mut compared = 0;
    for k in 0..60 {
        let levels = levels(&mut random);
        let equal = k % 3 != 2;
        let comparisons: Vec<&str> = if equal {
            [vec!["tukey"], vec!["fisher"], vec!["tukey", "fisher"], vec![]][(k / 3) % 4].clone()
        } else {
            vec!["games-howell"]
        };
        let level = [0.95, 0.9, 0.99, 0.8][(k / 2) % 4];
        let label = format!("case {k}: {} levels, {comparisons:?}, {level}", levels.len());
        let (columns, factor) = if k % 2 == 0 {
            let columns: Vec<Column> =
                levels.iter().enumerate().map(|(i, values)| numeric(&format!("L{}", i + 1), values.clone())).collect();
            (columns, -1)
        } else {
            // One response column and a text factor, its levels in the order they first appear.
            let rows: Vec<(String, Option<f64>)> = levels
                .iter()
                .enumerate()
                .flat_map(|(i, values)| values.iter().map(move |&value| (format!("Line {}", i + 1), value)))
                .collect();
            // Shuffle the rows, so that the levels are not in blocks.
            let mut keyed: Vec<(f64, (String, Option<f64>))> = rows.into_iter().map(|row| (random.next(), row)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            let rows: Vec<(String, Option<f64>)> = keyed.into_iter().map(|(_, row)| row).collect();
            let response = numeric("Response", rows.iter().map(|(_, value)| *value).collect());
            let names: Vec<Option<&str>> = rows.iter().map(|(name, _)| Some(name.as_str())).collect();
            (vec![response, texts("Line", &names)], 1)
        };
        let settings = json!({
            "columns": if factor < 0 { (0..columns.len()).collect::<Vec<_>>() } else { vec![0] },
            "factor": factor,
            "equalVariances": equal,
            "level": level,
            "comparisons": comparisons,
        });
        compared += usize::from(same(referee, columns, &settings, &label)?);
    }
    if compared < 50 {
        return Err(format!("only {compared} of 60 runs gave results"));
    }
    Ok(())
}

/// A level's values, a missing value as None.
type Values<'a> = &'a [Option<f64>];

fn edges(referee: &mut Referee) -> Result<()> {
    let cases: [(&str, &[Values]); 13] = [
        ("no levels with values", &[&[], &[None]]),
        ("one level with values", &[&[Some(1.0), Some(2.0)], &[None]]),
        ("one value per level", &[&[Some(1.0)], &[Some(2.0)], &[Some(4.0)]]),
        ("a level of one value", &[&[Some(1.0), Some(2.0), Some(1.5)], &[Some(3.0)], &[Some(2.0), Some(2.5)]]),
        ("no spread within the levels", &[&[Some(5.0); 3], &[Some(6.0); 2], &[Some(5.0); 2]]),
        ("nothing varies", &[&[Some(5.0); 2], &[Some(5.0); 3]]),
        ("two levels", &[&[Some(1.0), Some(2.0), Some(3.0)], &[Some(2.5), Some(3.5), Some(4.5), Some(4.0)]]),
        (
            "values near 1e12",
            &[&[Some(1e12 + 0.1), Some(1e12 + 0.3)], &[Some(1e12 + 0.2), Some(1e12 + 0.6)], &[Some(1e12), Some(1e12 + 0.1)]],
        ),
        // Values whose squares overflow or fall into the subnormals, worked in units of a power of two.
        (
            "values near 1e160",
            &[
                &[Some(1.2e160), Some(3.4e160), Some(2.2e160)],
                &[Some(5.1e160), Some(4.0e160), Some(2.7e160)],
                &[Some(3.3e160), Some(1.9e160), Some(6.0e160), Some(2.5e160)],
            ],
        ),
        (
            "values near 1e-170",
            &[
                &[Some(1.2e-170), Some(3.4e-170), Some(2.2e-170)],
                &[Some(5.1e-170), Some(4.0e-170), Some(2.7e-170)],
                &[Some(3.3e-170), Some(1.9e-170), Some(6.0e-170), Some(2.5e-170)],
            ],
        ),
        (
            "values near 1e78",
            &[
                &[Some(1.2e78), Some(3.4e78), Some(2.2e78)],
                &[Some(5.1e78), Some(4.0e78), Some(2.7e78)],
                &[Some(3.3e78), Some(1.9e78), Some(6.0e78), Some(2.5e78)],
            ],
        ),
        // Levels far apart: Tukey's and Games-Howell's p-values far in the studentized range's tail.
        (
            "levels far apart",
            &[
                &[Some(10.1), Some(9.8), Some(10.3), Some(10.0), Some(9.9), Some(10.2), Some(10.1)],
                &[Some(14.2), Some(13.9), Some(14.4), Some(14.0), Some(14.1), Some(13.8), Some(14.3)],
                &[Some(11.0), Some(11.3), Some(10.9), Some(11.2), Some(11.1), Some(10.8), Some(11.4)],
            ],
        ),
        (
            "values near 1e-82",
            &[
                &[Some(1.2e-82), Some(3.4e-82), Some(2.2e-82)],
                &[Some(5.1e-82), Some(4.0e-82), Some(2.7e-82)],
                &[Some(3.3e-82), Some(1.9e-82), Some(6.0e-82), Some(2.5e-82)],
            ],
        ),
    ];
    for (label, levels) in cases {
        let columns = || levels.iter().enumerate().map(|(i, values)| numeric(&format!("L{}", i + 1), values.to_vec())).collect::<Vec<_>>();
        let all: Vec<usize> = (0..levels.len()).collect();
        for (equal, comparisons) in [(true, json!(["tukey", "fisher"])), (false, json!(["games-howell"]))] {
            let settings = json!({ "columns": all, "factor": -1, "equalVariances": equal, "level": 0.95, "comparisons": comparisons });
            same(referee, columns(), &settings, &format!("{label}, equal variances {equal}"))?;
        }
    }
    // Numbers as the factor's levels, sorted as numbers; a level with no response is left out.
    let response = numeric("Response", vec![Some(3.1), Some(2.0), Some(4.2), Some(2.4), None, Some(3.6), Some(2.2), Some(4.0)]);
    let factor = numeric("Speed", vec![Some(20.0), Some(10.0), Some(30.0), Some(10.0), Some(40.0), Some(20.0), Some(10.0), Some(30.0)]);
    let settings = json!({ "columns": [0], "factor": 1, "equalVariances": true, "level": 0.95, "comparisons": ["tukey"] });
    same(referee, vec![response, factor], &settings, "a numeric factor")?;
    Ok(())
}
