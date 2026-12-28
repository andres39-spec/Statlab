//! The attribute gage study (analytic method): the Show-code Python against the Rust engine on the
//! reference cases (as counts a row a part, and as each check's answer a row a check), seeded
//! random studies (either limit, either test, 5 to 12 parts, equal and unequal checks, rows in any
//! order) and the edges: references a billion off, near 1e-150 and 1e150, negative, two parts of
//! one reference, a part accepted exactly half the time, missing cells, and answers in other cases.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("attribute gage study: the reference cases, summarized and raw", references),
    ("attribute gage study: 40 seeded random studies", random_studies),
    ("attribute gage study: values far from 1, ties, halves, gaps, answers in other cases", edges),
];

/// A study as the engine takes it.
struct Study {
    references: Vec<f64>,
    accepted: Vec<f64>,
    trials: Vec<f64>,
    limit: f64,
    side: &'static str,
    method: &'static str,
}

/// Whether both gave a result; an error if they disagree.
fn agree(referee: &mut Referee, columns: Vec<statlab_data::worksheet::Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict("stat.quality.gage.attribute", &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn settings(study: &Study, data: &str, trials: Option<f64>, accept: &str) -> Value {
    json!({
        "part": 0, "reference": 1, "column": 2, "data": data, "trials": trials, "accept": accept,
        "side": study.side, "limit": study.limit, "method": study.method,
    })
}

/// The study as counts, a row a part (only when every part had the same number of checks).
fn summarized(referee: &mut Referee, study: &Study, label: &str) -> Result<Option<bool>> {
    if study.trials.iter().any(|&t| t != study.trials[0]) {
        return Ok(None);
    }
    let parts = (1..=study.references.len()).map(|i| Some(i as f64)).collect();
    let columns = vec![
        numeric("Part", parts),
        numeric("Reference", study.references.iter().map(|&v| Some(v)).collect()),
        numeric("Accepted", study.accepted.iter().map(|&v| Some(v)).collect()),
    ];
    agree(referee, columns, &settings(study, "summarized", Some(study.trials[0]), ""), &format!("{label} (summarized)")).map(Some)
}

/// The study as each check's answer, a row a check, in the order `order` gives the rows.
fn raw(referee: &mut Referee, study: &Study, order: Option<&mut dyn Random>, label: &str) -> Result<bool> {
    let mut rows: Vec<(String, f64, &str)> = Vec::new();
    for (j, (&reference, (&accepted, &trials))) in study.references.iter().zip(study.accepted.iter().zip(&study.trials)).enumerate() {
        for check in 0..trials as usize {
            rows.push((format!("P{}", j + 1), reference, if (check as f64) < accepted { "Pass" } else { "Fail" }));
        }
    }
    if let Some(random) = order {
        let mut keyed: Vec<(f64, (String, f64, &str))> = rows.into_iter().map(|row| (random.next(), row)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        rows = keyed.into_iter().map(|(_, row)| row).collect();
    }
    let columns = vec![
        text("Part", rows.iter().map(|row| Some(row.0.clone())).collect()),
        numeric("Reference", rows.iter().map(|row| Some(row.1)).collect()),
        text("Answer", rows.iter().map(|row| Some(row.2.to_owned())).collect()),
    ];
    agree(referee, columns, &settings(study, "raw", None, "pass"), &format!("{label} (raw)"))
}

fn floats(value: &Value) -> Vec<f64> {
    value.as_array().map(|values| values.iter().filter_map(Value::as_f64).collect()).unwrap_or_default()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("attribute-gage.json")?;
    for case in refs["cases"].as_array().ok_or("no attribute gage cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let study = Study {
            references: floats(&input["references"]),
            accepted: floats(&input["accepted"]),
            trials: floats(&input["trials"]),
            limit: input["limit"].as_f64().ok_or("no limit")?,
            side: if input["side"] == "upper" { "upper" } else { "lower" },
            method: if input["method"] == "regression" { "regression" } else { "aiag" },
        };
        if summarized(referee, &study, label)? == Some(false) || !raw(referee, &study, None, label)? {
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
    let mut ran = 0;
    for k in 0..40 {
        let parts = 5 + (random.next() * 8.0).floor() as usize;
        let limit = [10.0, 0.25, 25.0, 1500.0][(random.next() * 4.0).floor() as usize];
        let width = limit * [0.001, 0.01, 0.05][(random.next() * 3.0).floor() as usize];
        let bias = width * (random.next() - 0.5) * 0.4;
        let upper = k % 2 == 1;
        let method = if k % 3 == 0 { "regression" } else { "aiag" };
        let step = 2.0 * width / parts as f64;
        let decimals = 6;
        let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
        let mut study = Study {
            references: Vec::new(),
            accepted: Vec::new(),
            trials: Vec::new(),
            limit,
            side: if upper { "upper" } else { "lower" },
            method,
        };
        for j in 0..parts {
            let reference = round(limit - width + step * (j as f64 + 0.5) + step * 0.2 * normal(&mut random) / 3.0);
            let trials = if k % 4 == 3 { 10.0 + (random.next() * 15.0).floor() } else { 20.0 };
            // The chance of acceptance: rising through the limit less the bias for a lower limit,
            // falling for an upper one; the gray zone about a third of the range wide.
            let z = (reference - (limit - bias)) / (width / 3.0);
            let chance = statlab_core::scipy::ndtr(if upper { -z } else { z });
            let accepted = (0..trials as usize).filter(|_| random.next() < chance).count() as f64;
            study.references.push(reference);
            study.accepted.push(accepted);
            study.trials.push(trials);
        }
        let label = format!("random attribute study {k}");
        let summarized = summarized(referee, &study, &label)?;
        let raw = raw(referee, &study, (k % 2 == 0).then_some(&mut random as &mut dyn Random), &label)?;
        if summarized.is_some_and(|ok| ok != raw) {
            return Err(format!("{label}: summarized and raw data disagree on whether it can be worked out"));
        }
        ran += usize::from(raw);
    }
    if ran < 30 {
        return Err(format!("only {ran} of 40 random attribute studies could be worked out"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base = [9.9735, 9.975, 9.9765, 9.978, 9.9795, 9.981, 9.9825, 9.984];
    let accepted = [0.0, 1.0, 3.0, 7.0, 9.0, 17.0, 19.0, 20.0];
    let study = |references: Vec<f64>, accepted: &[f64], limit: f64, method: &'static str| Study {
        trials: vec![20.0; references.len()],
        references,
        accepted: accepted.to_vec(),
        limit,
        side: "lower",
        method,
    };
    let scaled = |factor: f64| base.iter().map(|&v| v * factor).collect::<Vec<_>>();
    let shifted = |shift: f64| base.iter().map(|&v| v + shift).collect::<Vec<_>>();
    let cases: Vec<(&str, Study)> = vec![
        ("references a billion off", study(shifted(1e9), &accepted, 9.98 + 1e9, "aiag")),
        ("references near 1e-150", study(scaled(1e-150), &accepted, 9.98e-150, "regression")),
        ("references near 1e150", study(scaled(1e150), &accepted, 9.98e150, "aiag")),
        (
            "negative references at an upper limit",
            Study { side: "upper", ..study(base.iter().map(|&v| -v).collect(), &accepted, -9.98, "regression") },
        ),
        (
            "two parts of one reference",
            study(vec![1.0, 2.0, 3.0, 3.0, 4.0, 5.0, 6.0], &[0.0, 4.0, 9.0, 11.0, 15.0, 18.0, 20.0], 3.2, "regression"),
        ),
        ("a part accepted exactly half the time", study(base.to_vec(), &[0.0, 1.0, 4.0, 10.0, 10.0, 16.0, 19.0, 20.0], 9.98, "aiag")),
        (
            "several never and always parts",
            study(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0], &[0.0, 0.0, 0.0, 3.0, 10.0, 17.0, 20.0, 20.0, 20.0], 5.0, "aiag"),
        ),
        ("no part never accepted", study(vec![1.0, 2.0, 3.0, 4.0, 5.0], &[2.0, 6.0, 11.0, 15.0, 20.0], 3.0, "regression")),
    ];
    for (label, study) in cases {
        if summarized(referee, &study, label)? == Some(false) || !raw(referee, &study, None, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    // Missing cells: a part with no reference and a count with none are left out alike.
    let mut references: Vec<Option<f64>> = base.iter().map(|&v| Some(v)).collect();
    let mut counts: Vec<Option<f64>> = accepted.iter().map(|&v| Some(v)).collect();
    references.push(None);
    counts.push(Some(5.0));
    references.push(Some(9.99));
    counts.push(None);
    let columns = vec![
        numeric("Part", (1..=10).map(|i| Some(f64::from(i))).collect()),
        numeric("Reference", references),
        numeric("Accepted", counts),
    ];
    let blank = study(base.to_vec(), &accepted, 9.98, "aiag");
    if !agree(referee, columns, &settings(&blank, "summarized", Some(20.0), ""), "missing cells")? {
        return Err("missing cells: both engines refused it".to_owned());
    }
    // Answers written in other cases, with blank checks left out.
    let mut parts = Vec::new();
    let mut refs = Vec::new();
    let mut answers = Vec::new();
    for (j, (&reference, &passes)) in base.iter().zip(&accepted).enumerate() {
        for check in 0..21 {
            parts.push(Some(format!("Shaft {}", j + 1)));
            refs.push(Some(reference));
            answers.push(match check {
                20 => None,
                c if (c as f64) < passes => Some(" GO ".to_owned()),
                _ => Some("no-go".to_owned()),
            });
        }
    }
    let columns = vec![text("Part", parts), numeric("Reference", refs), text("Answer", answers)];
    if !agree(referee, columns, &settings(&blank, "raw", None, "go"), "answers in other cases")? {
        return Err("answers in other cases: both engines refused it".to_owned());
    }
    Ok(())
}
