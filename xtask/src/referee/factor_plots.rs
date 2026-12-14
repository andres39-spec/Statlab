//! The main effects and interaction plots: the Show-code Python against the Rust engine on the
//! reference cases, seeded random experiments (numbers or text as levels, balanced or not, with
//! missing values) and the edges: a factor of one level, values near 1e15, a response with no rows.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Test, Verdict, none, numeric, reference, sheet, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("main effects and interaction plots: the reference cases", references),
    ("main effects and interaction plots: 40 seeded random experiments", random_experiments),
    ("main effects and interaction plots: one level, values near 1e15, empty responses", edges),
];

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

/// Both plots, and the interaction plot both ways round, on the responses and factors given.
fn both(referee: &mut Referee, columns: &[Column], responses: usize, factors: usize, label: &str) -> Result<usize> {
    let settings =
        json!({ "columns": (0..responses).collect::<Vec<_>>(), "factors": (responses..responses + factors).collect::<Vec<_>>() });
    let mut compared =
        usize::from(same(referee, "stat.anova.main-effects", columns.to_vec(), &settings, &format!("{label}, main effects"))?);
    if factors >= 2 {
        for full in [false, true] {
            let mut settings = settings.clone();
            settings["full"] = json!(full);
            compared += usize::from(same(
                referee,
                "stat.anova.interaction",
                columns.to_vec(),
                &settings,
                &format!("{label}, interaction, full {full}"),
            )?);
        }
    }
    Ok(compared)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("factor-plots.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let data = &refs["datasets"][case["dataset"].as_str().ok_or("no dataset")?];
        let responses = data["responses"].as_array().ok_or("no responses")?;
        let factors = data["factors"].as_array().ok_or("no factors")?;
        let mut columns: Vec<Column> =
            responses.iter().enumerate().map(|(i, values)| numeric(&format!("Y{}", i + 1), values_of(values))).collect();
        columns.extend(factors.iter().enumerate().map(|(i, factor)| numeric(&format!("F{}", i + 1), values_of(&factor["of"]))));
        let expected = 1 + if factors.len() >= 2 { 2 } else { 0 };
        let compared = both(referee, &columns, responses.len(), factors.len(), label)?;
        if compared != expected {
            return Err(format!("{label}: both engines refused {} of {expected} runs", expected - compared));
        }
    }
    Ok(())
}

/// A seeded experiment: 1 to 4 factors of 1 to 5 levels, as numbers or as text, each combination
/// run 1 to 3 times (or the same number of times), in random order, with 1 or 2 responses built
/// from the factors' effects and noise, offset far from 0 now and then, a few values missing.
fn experiment(random: &mut impl Random) -> (Vec<Column>, usize, usize) {
    let factors = 1 + (random.next() * 4.0).floor() as usize;
    let levels: Vec<usize> = (0..factors).map(|_| 1 + (random.next() * 5.0).floor() as usize).collect();
    let responses = 1 + usize::from(random.next() < 0.4);
    let balanced = random.next() < 0.5;
    let repeats = 1 + (random.next() * 3.0).floor() as usize;
    let offset = if random.next() < 0.2 { 10f64.powi((random.next() * 12.0).floor() as i32) } else { 0.0 };
    let effects: Vec<Vec<f64>> = levels.iter().map(|&count| (0..count).map(|_| random.next() * 4.0 - 2.0).collect()).collect();
    let mut rows: Vec<(f64, Vec<usize>)> = Vec::new();
    let cells: usize = levels.iter().product();
    for cell in 0..cells {
        let mut rest = cell;
        let at: Vec<usize> = levels
            .iter()
            .map(|&count| {
                let level = rest % count;
                rest /= count;
                level
            })
            .collect();
        let times = if balanced { repeats } else { (random.next() * 4.0).floor() as usize };
        for _ in 0..times {
            rows.push((random.next(), at.clone()));
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut columns: Vec<Column> = (0..responses)
        .map(|r| {
            let values = rows
                .iter()
                .map(|(_, at)| {
                    if random.next() < 0.05 {
                        return None;
                    }
                    let signal: f64 = at.iter().enumerate().map(|(f, &level)| effects[f][level] * (1.0 + r as f64)).sum();
                    Some(offset + signal + (random.next() - 0.5) * 2.0)
                })
                .collect();
            numeric(&format!("Y{}", r + 1), values)
        })
        .collect();
    for (f, &count) in levels.iter().enumerate() {
        let as_text = random.next() < 0.5;
        let name = format!("F{}", f + 1);
        let missing: Vec<bool> = rows.iter().map(|_| random.next() < 0.03).collect();
        if as_text {
            let values = rows
                .iter()
                .zip(&missing)
                .map(|((_, at), &gone)| (!gone).then(|| ["Low", "High", "Mid", "Top", "Base"][at[f] % count.max(1)].to_owned()))
                .collect();
            columns.push(text(&name, values));
        } else {
            let values = rows.iter().zip(&missing).map(|((_, at), &gone)| (!gone).then(|| 2.5 * at[f] as f64 + 8.0)).collect();
            columns.push(numeric(&name, values));
        }
    }
    (columns, responses, factors)
}

fn random_experiments(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261216);
    let mut compared = 0;
    let mut runs = 0;
    for k in 0..40 {
        let (columns, responses, factors) = experiment(&mut random);
        runs += 1 + if factors >= 2 { 2 } else { 0 };
        compared += both(referee, &columns, responses, factors, &format!("case {k}: {responses} responses, {factors} factors"))?;
    }
    if compared * 10 < runs * 9 {
        return Err(format!("only {compared} of {runs} runs gave results"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let near = |d: &[f64]| d.iter().map(|&d| Some(1e15 + d)).collect::<Vec<_>>();
    let cases: Vec<(&str, Vec<Column>, usize, usize)> = vec![
        (
            "a factor of one level",
            vec![
                numeric("Y", vec![Some(1.0), Some(2.0), Some(4.0)]),
                numeric("A", vec![Some(1.0); 3]),
                numeric("B", vec![Some(1.0), Some(2.0), Some(1.0)]),
            ],
            1,
            2,
        ),
        (
            "values near 1e15",
            vec![
                numeric("Y", near(&[0.125, 0.375, 1.5, 2.25, 0.5, 0.25, 3.0, 2.875])),
                numeric("A", [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0].map(Some).to_vec()),
                numeric("B", [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0].map(Some).to_vec()),
            ],
            1,
            2,
        ),
        (
            "a response with no values",
            vec![
                numeric("Y", vec![Some(1.0), Some(2.0), Some(3.0), Some(5.0)]),
                numeric("Empty", vec![None; 4]),
                numeric("A", [1.0, 1.0, 2.0, 2.0].map(Some).to_vec()),
                numeric("B", [1.0, 2.0, 1.0, 2.0].map(Some).to_vec()),
            ],
            2,
            2,
        ),
        (
            "an empty combination",
            vec![
                numeric("Y", [3.0, 4.0, 5.0, 6.0, 7.0].map(Some).to_vec()),
                numeric("A", [1.0, 1.0, 2.0, 2.0, 2.0].map(Some).to_vec()),
                numeric("B", [1.0, 2.0, 1.0, 1.0, 1.0].map(Some).to_vec()),
            ],
            1,
            2,
        ),
    ];
    for (label, columns, responses, factors) in cases {
        both(referee, &columns, responses, factors, label)?;
    }
    Ok(())
}
