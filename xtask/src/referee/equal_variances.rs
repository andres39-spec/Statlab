//! The test for equal variances: the Show-code Python against the Rust engine on the reference
//! cases, seeded random worksheets (a response with a factor column, or one column per level, both
//! methods) and the edges where a level has too few values or no spread.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Difference, Referee, Test, Verdict, none, numeric, reference, sheet, texts, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("test for equal variances: the reference cases", references),
    ("test for equal variances: 60 seeded random worksheets, both methods", random_worksheets),
    ("test for equal variances: levels of one value, no spread, values near 1e12", edges),
];

/// The differences left once the Show-code Python is allowed what SciPy's `studentized_range`
/// loses at infinite degrees of freedom, which the engine (its own integration, held to mpmath)
/// does not. The multiple comparisons test's p-value is its upper tail, 1 minus its distribution
/// function, so off by up to a few 1e-12; the intervals take its quantile, off by about 7.5e-14 of
/// itself, which moves their ends by less than 1e-12 of themselves. With two levels both take the
/// normal distribution, exactly.
fn scipy_slack(found: Vec<Difference>) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|difference| {
            let (Some(a), Some(b)) = (difference.python.as_f64(), difference.rust.as_f64()) else { return true };
            let off = (a - b).abs();
            let path = &difference.path;
            if path.ends_with(".mc.p") {
                return off > 5e-12;
            }
            if path.ends_with(".mcLower") || path.ends_with(".mcUpper") {
                return off > 1e-12 * b.abs();
            }
            true
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree beyond SciPy's slack.
fn same(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict("stat.anova.equal-variances", &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&scipy_slack(found), label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("equal-variances.json")?;
    let datasets = &refs["datasets"];
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let name = input["levels"].as_str().ok_or("no dataset")?;
        let columns: Vec<Column> = datasets[name]
            .as_array()
            .ok_or("no levels")?
            .iter()
            .enumerate()
            .map(|(index, level)| numeric(&format!("Level {}", index + 1), values_of(level)))
            .collect();
        let settings = json!({
            "columns": (0..columns.len()).collect::<Vec<_>>(),
            "factor": -1,
            "level": input["level"],
            "normal": input["normal"],
        });
        if !same(referee, columns, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// Seeded levels: 2 to 7 of them, 2 to 25 values each, with spreads that differ now and then by up
/// to 20 times, heavy tails now and then, values rounded or offset far from 0, a few missing.
fn levels(random: &mut impl Random) -> Vec<Vec<Option<f64>>> {
    let count = 2 + (random.next() * 6.0).floor() as usize;
    let offset = if random.next() < 0.2 { 10f64.powi((random.next() * 9.0).floor() as i32) } else { 0.0 };
    let uneven = random.next() < 0.5;
    let heavy = random.next() < 0.3;
    let round = random.next() < 0.3;
    (0..count)
        .map(|level| {
            let size = 2 + (random.next() * 24.0).floor() as usize;
            let spread = if uneven { 0.2 + random.next() * 4.0 } else { 1.0 };
            (0..size)
                .map(|_| {
                    if random.next() < 0.04 {
                        return None;
                    }
                    let mut draw: f64 = (0..3).map(|_| random.next()).sum::<f64>() - 1.5;
                    if heavy && random.next() < 0.1 {
                        draw *= 6.0;
                    }
                    let value = level as f64 * 0.3 + spread * draw;
                    Some(offset + if round { (value * 10.0).round() / 10.0 } else { value })
                })
                .collect()
        })
        .collect()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261215);
    let mut compared = 0;
    for k in 0..60 {
        let levels = levels(&mut random);
        let normal = k % 3 == 2;
        let level = [0.95, 0.9, 0.99, 0.8][(k / 2) % 4];
        let label = format!("case {k}: {} levels, normal {normal}, {level}", levels.len());
        let (columns, factor) = if k % 2 == 0 {
            let columns: Vec<Column> =
                levels.iter().enumerate().map(|(i, values)| numeric(&format!("L{}", i + 1), values.clone())).collect();
            (columns, -1)
        } else {
            let rows: Vec<(String, Option<f64>)> = levels
                .iter()
                .enumerate()
                .flat_map(|(i, values)| values.iter().map(move |&value| (format!("Head {}", i + 1), value)))
                .collect();
            let mut keyed: Vec<(f64, (String, Option<f64>))> = rows.into_iter().map(|row| (random.next(), row)).collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            let rows: Vec<(String, Option<f64>)> = keyed.into_iter().map(|(_, row)| row).collect();
            let response = numeric("Response", rows.iter().map(|(_, value)| *value).collect());
            let names: Vec<Option<&str>> = rows.iter().map(|(name, _)| Some(name.as_str())).collect();
            (vec![response, texts("Head", &names)], 1)
        };
        let settings = json!({
            "columns": if factor < 0 { (0..columns.len()).collect::<Vec<_>>() } else { vec![0] },
            "factor": factor,
            "level": level,
            "normal": normal,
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
    let cases: [(&str, &[Values]); 11] = [
        ("one level with values", &[&[Some(1.0), Some(2.0)], &[None]]),
        ("a level of one value", &[&[Some(1.0), Some(2.0), Some(1.5)], &[Some(3.0)]]),
        ("a level with no spread", &[&[Some(5.0); 3], &[Some(6.0), Some(6.5), Some(7.0)], &[Some(5.0), Some(5.5)]]),
        ("nothing varies", &[&[Some(5.0); 2], &[Some(5.0); 3]]),
        ("levels of two values", &[&[Some(1.0), Some(2.0)], &[Some(2.0), Some(4.0)], &[Some(1.0), Some(1.5)]]),
        ("levels of four values", &[&[Some(1.0), Some(2.0), Some(4.0), Some(3.0)], &[Some(2.0), Some(9.0), Some(4.0), Some(5.0)]]),
        (
            "values near 1e12",
            &[&[Some(1e12 + 0.1), Some(1e12 + 0.3), Some(1e12 + 0.25)], &[Some(1e12 + 0.2), Some(1e12 + 0.6), Some(1e12 + 1.0)]],
        ),
        // Values whose fourth powers overflow or fall into the subnormals, worked in units of a power of two.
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
            "values near 1e80",
            &[
                &[Some(1.2e80), Some(3.4e80), Some(2.2e80)],
                &[Some(5.1e80), Some(4.0e80), Some(2.7e80)],
                &[Some(3.3e80), Some(1.9e80), Some(6.0e80), Some(2.5e80)],
            ],
        ),
        (
            "values near 1e-80",
            &[
                &[Some(1.2e-80), Some(3.4e-80), Some(2.2e-80)],
                &[Some(5.1e-80), Some(4.0e-80), Some(2.7e-80)],
                &[Some(3.3e-80), Some(1.9e-80), Some(6.0e-80), Some(2.5e-80)],
            ],
        ),
    ];
    for (label, levels) in cases {
        let columns = || levels.iter().enumerate().map(|(i, values)| numeric(&format!("L{}", i + 1), values.to_vec())).collect::<Vec<_>>();
        let all: Vec<usize> = (0..levels.len()).collect();
        for normal in [false, true] {
            let settings = json!({ "columns": all, "factor": -1, "level": 0.95, "normal": normal });
            same(referee, columns(), &settings, &format!("{label}, normal {normal}"))?;
        }
    }
    Ok(())
}
