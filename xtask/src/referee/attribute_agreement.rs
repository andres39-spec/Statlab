//! Attribute agreement analysis: the Show-code Python against the Rust engine on the reference
//! cases (the textile study ordered, unordered and without its standard, pass and fail studies at
//! several levels, one trial, one appraiser, perfect agreement and 120 samples), seeded random
//! studies (1 to 4 appraisers, 1 to 3 trials, 2 to 6 categories as text or numbers, with and
//! without a standard, ordered or not, rows in any order) and the edges: an appraiser who gives
//! one answer to everything, one category in all (which the builder refuses), an unbalanced study, a standard that changes
//! within a sample, a sample with no standard, and missing cells.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use statlab_data::worksheet::Value as Cell;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("attribute agreement: the reference cases", references),
    ("attribute agreement: 40 seeded random studies", random_studies),
    ("attribute agreement: one answer, one category, unbalanced, inconsistent standards, gaps", edges),
];

/// A study as rows: each rating's sample, appraiser and category, and each sample's standard.
struct Study {
    /// ratings[a][s][t], a category's number.
    ratings: Vec<Vec<Vec<usize>>>,
    standard: Option<Vec<usize>>,
    ordered: bool,
    level: f64,
    /// Whether the categories are written as numbers (1, 2, …) rather than text.
    numbers: bool,
}

const NAMES: [&str; 7] = ["Accept", "Rework", "Reject", "Scrap", "Hold", "Return", "Unknown"];

fn label(study: &Study, category: usize) -> Value {
    if study.numbers {
        json!(category as f64 + 1.0)
    } else {
        json!(NAMES.get(category).map_or_else(|| format!("C{category}"), |n| (*n).to_owned()))
    }
}

fn cell(study: &Study, category: usize) -> (Option<f64>, Option<String>) {
    match label(study, category) {
        Value::Number(n) => (n.as_f64(), None),
        Value::String(s) => (None, Some(s)),
        _ => (None, None),
    }
}

/// The study's worksheet: Sample, Appraiser, Rating and, with a standard, Standard; the rows in
/// the order `order` gives them, or appraiser by appraiser.
fn columns(study: &Study, order: Option<&mut dyn Random>) -> Vec<statlab_data::worksheet::Column> {
    let mut rows: Vec<(usize, usize, usize)> = Vec::new();
    for (a, samples) in study.ratings.iter().enumerate() {
        for (s, trials) in samples.iter().enumerate() {
            for &category in trials {
                rows.push((s, a, category));
            }
        }
    }
    if let Some(random) = order {
        let mut keyed: Vec<(f64, (usize, usize, usize))> = rows.into_iter().map(|row| (random.next(), row)).collect();
        keyed.sort_by(|x, y| x.0.total_cmp(&y.0));
        rows = keyed.into_iter().map(|(_, row)| row).collect();
    }
    let category_column = |name: &str, values: Vec<usize>| {
        if study.numbers {
            numeric(name, values.iter().map(|&c| cell(study, c).0).collect())
        } else {
            text(name, values.iter().map(|&c| cell(study, c).1).collect())
        }
    };
    let mut columns = vec![
        numeric("Sample", rows.iter().map(|row| Some(row.0 as f64 + 1.0)).collect()),
        text("Appraiser", rows.iter().map(|row| Some(format!("Appraiser {}", row.1 + 1))).collect()),
        category_column("Rating", rows.iter().map(|row| row.2).collect()),
    ];
    if let Some(standard) = &study.standard {
        columns.push(category_column("Standard", rows.iter().map(|row| standard[row.0]).collect()));
    }
    columns
}

fn settings(study: &Study) -> Value {
    json!({
        "rating": 2, "sample": 0, "appraiser": 1, "standard": if study.standard.is_some() { 3 } else { -1 },
        "ordered": study.ordered, "level": study.level,
    })
}

/// Whether both gave a result; an error if they disagree.
fn agree(referee: &mut Referee, columns: Vec<statlab_data::worksheet::Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict("stat.quality.attribute-agreement", &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn run(referee: &mut Referee, study: &Study, order: Option<&mut dyn Random>, label: &str) -> Result<bool> {
    agree(referee, columns(study, order), &settings(study), label)
}

fn indices(value: &Value) -> Option<Vec<usize>> {
    value.as_array()?.iter().map(|v| v.as_u64().map(|v| v as usize)).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("attribute-agreement.json")?;
    for (i, case) in refs["cases"].as_array().ok_or("no attribute agreement cases")?.iter().enumerate() {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let ratings: Vec<Vec<Vec<usize>>> = input["ratings"]
            .as_array()
            .ok_or("no ratings")?
            .iter()
            .map(|samples| samples.as_array().map(|samples| samples.iter().filter_map(indices).collect()).unwrap_or_default())
            .collect();
        let study = Study {
            ratings,
            standard: indices(&input["standard"]),
            ordered: input["ordered"] == true,
            level: input["level"].as_f64().unwrap_or(0.95),
            numbers: input["ordered"] == true || i % 2 == 0,
        };
        if !run(referee, &study, None, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn random_studies(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261221);
    let mut ran = 0;
    for k in 0..40 {
        let appraisers = 1 + (random.next() * 4.0).floor() as usize;
        let samples = 5 + (random.next() * 40.0).floor() as usize;
        let trials = 1 + (random.next() * 3.0).floor() as usize;
        let categories = 2 + (random.next() * 5.0).floor() as usize;
        let ordered = k % 3 != 1;
        // A single appraiser's single trial has nothing to compare without the standard.
        let with_standard = k % 4 != 2 || (appraisers == 1 && trials == 1);
        let level = [0.9, 0.95, 0.99, 0.8][k % 4];
        let truth: Vec<usize> = (0..samples).map(|_| (random.next() * categories as f64).floor() as usize).collect();
        // Each appraiser's skill: the chance of the true category, else a neighbour (ordered) or any.
        let ratings: Vec<Vec<Vec<usize>>> = (0..appraisers)
            .map(|_| {
                let skill = 0.5 + random.next() * 0.5;
                truth
                    .iter()
                    .map(|&true_category| {
                        (0..trials)
                            .map(|_| {
                                if random.next() < skill {
                                    true_category
                                } else if ordered {
                                    let up = random.next() < 0.5;
                                    if up { (true_category + 1).min(categories - 1) } else { true_category.saturating_sub(1) }
                                } else {
                                    (random.next() * categories as f64).floor() as usize
                                }
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let study = Study { ratings, standard: with_standard.then_some(truth), ordered, level, numbers: k % 2 == 0 };
        let order = (k % 3 == 0).then_some(&mut random as &mut dyn Random);
        ran += usize::from(run(referee, &study, order, &format!("random agreement study {k}"))?);
    }
    if ran < 35 {
        return Err(format!("only {ran} of 40 random agreement studies could be worked out"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let truth: Vec<usize> = (0..12).map(|s| s % 3).collect();
    let good: Vec<Vec<usize>> = truth.iter().map(|&c| vec![c, c]).collect();
    let study = |ratings: Vec<Vec<Vec<usize>>>, standard: Option<Vec<usize>>, ordered: bool, numbers: bool| Study {
        ratings,
        standard,
        ordered,
        level: 0.95,
        numbers,
    };
    // Worked out by both.
    let worked: Vec<(&str, Study)> = vec![
        (
            "an appraiser who gives one answer to everything",
            study(vec![good.clone(), vec![vec![1, 1]; 12]], Some(truth.clone()), true, true),
        ),
        (
            "one appraiser, one trial, against a standard",
            study(vec![truth.iter().map(|&c| vec![(c + s_shift(c)) % 3]).collect()], Some(truth.clone()), false, false),
        ),
        ("every rating the standard", study(vec![good.clone(), good.clone(), good.clone()], Some(truth.clone()), true, false)),
        (
            "one category in the ratings, two in the standard",
            study(vec![vec![vec![0, 0]; 12]], Some(truth.iter().map(|&c| c.min(1)).collect()), false, true),
        ),
    ];
    for (label, study) in worked {
        if !run(referee, &study, None, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    // Refused by both.
    // What the dialog's builder refuses before either engine runs: one category in all, one
    // appraiser's single trial with no standard (nothing to compare), an unbalanced study, a
    // standard that changes within a sample and a sample with no standard.
    let mut refused: Vec<(&str, Vec<statlab_data::worksheet::Column>)> = vec![
        ("one category in all", columns(&study(vec![vec![vec![0, 0]; 12]; 2], None, false, false), None)),
        ("one appraiser, one trial, no standard", columns(&study(vec![truth.iter().map(|&c| vec![c]).collect()], None, false, true), None)),
        ("an unbalanced study", {
            let mut ratings = vec![good.clone(), good.clone()];
            ratings[1][3] = vec![0];
            columns(&study(ratings, Some(truth.clone()), false, false), None)
        }),
    ];
    for (label, change) in [("a standard that changes within a sample", Some(2.0)), ("a sample with no standard", None)] {
        let mut columns = columns(&study(vec![good.clone(), good.clone()], Some(truth.clone()), false, true), None);
        // The first row's sample: change its standard there, or clear it on every row of it.
        let first = columns[0].values[0].clone();
        for row in 0..columns[0].values.len() {
            if columns[0].values[row] == first && (change.is_none() || row == 0) {
                columns[3].values[row] = change.map(Cell::Number);
            }
        }
        refused.push((label, columns));
    }
    for (label, columns) in refused {
        let standard = if columns.len() > 3 { 3 } else { -1 };
        let settings = json!({ "rating": 2, "sample": 0, "appraiser": 1, "standard": standard, "ordered": false, "level": 0.95 });
        let built = statlab_report::scripts::analyses::build(
            "stat.quality.attribute-agreement",
            &sheet(columns),
            &settings,
            statlab_data::regional::DEFAULT_REGIONAL,
            &statlab_data::collate::natural_compare,
        );
        if built.is_ok() {
            return Err(format!("{label}: the builder took it"));
        }
    }
    // Missing cells: a rating with no sample, appraiser or category is left out alike.
    let mut columns = columns(&study(vec![good.clone(), good], Some(truth), true, true), None);
    for column in &mut columns {
        column.values.push(None);
    }
    columns[0].values.push(Some(Cell::Number(1.0)));
    columns[1].values.push(None);
    columns[2].values.push(Some(Cell::Number(2.0)));
    columns[3].values.push(Some(Cell::Number(1.0)));
    let settings = json!({ "rating": 2, "sample": 0, "appraiser": 1, "standard": 3, "ordered": true, "level": 0.9 });
    if !agree(referee, columns, &settings, "missing cells")? {
        return Err("missing cells: both engines refused it".to_owned());
    }
    Ok(())
}

/// A rating one category off for every third sample.
fn s_shift(category: usize) -> usize {
    usize::from(category == 1)
}
