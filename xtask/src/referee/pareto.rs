//! The Pareto chart: the Show-code Python against the Rust engine, on the reference datasets and on
//! seeded random ones (v1's `pareto.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::Worksheet;

use super::{Referee, Test, check, numbers, numeric, reference, sheet, strings_of, text, texts, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("pareto: the reference cases", references),
    ("pareto: 100 seeded random worksheets", random_worksheets),
    ("pareto: a tie that only exact numbers keep", exact_tie),
    ("pareto: exactly at the threshold for combining", threshold),
    ("pareto: labels that were cut in the middle of a character", replaced),
    ("pareto: an empty column, and every count zero", edges),
];

const ID: &str = "stat.quality.pareto";

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("quality-tools.json")?;
    for case in refs["pareto"].as_array().ok_or("no pareto cases")? {
        let data = &case["data"];
        let mut columns = vec![text("Defect", strings_of(&data["defects"]))];
        let mut settings = json!({ "defects": 0, "frequencies": -1, "by": -1, "combine": case["settings"]["combine"] });
        if data["frequencies"].is_array() {
            columns.push(numeric("Count", values_of(&data["frequencies"])));
            settings["frequencies"] = json!(columns.len() - 1);
        }
        if data["by"].is_array() {
            columns.push(text("Shift", strings_of(&data["by"])));
            settings["by"] = json!(columns.len() - 1);
        }
        referee.agree(ID, &sheet(columns), &settings, case["name"].as_str().unwrap_or_default())?;
    }
    Ok(())
}

/// A worksheet of random defects, frequencies and shifts, with blanks, zeros, negatives and
/// missing values.
fn random_case(random: &mut SeededRandom) -> (Worksheet, Value) {
    fn pick<'a>(random: &mut SeededRandom, items: &[&'a str]) -> &'a str {
        items[(random.next() * items.len() as f64).floor() as usize]
    }
    let rows = (random.next() * 400.0).floor() as usize;
    let labels = ["Scratch", "Dent", "Burr", "Warp", "Stain", "Crack", "Porosity", "Gap", "Paint run", " Label ", ""];
    let defects = (0..rows).map(|_| if random.next() < 0.05 { None } else { Some(pick(random, &labels).to_owned()) }).collect();
    let mut columns = vec![text("Defect", defects)];
    let combine = if random.next() < 0.2 {
        Value::Null
    } else {
        let choice = (random.next() * 6.0).floor() as usize;
        json!([0.001, 50.0, 80.0, 95.0, 99.999, -1.0].get(choice).copied().filter(|&c| c >= 0.0).unwrap_or_else(|| random.next() * 100.0))
    };
    let mut settings = json!({ "defects": 0, "frequencies": -1, "by": -1, "combine": combine });
    if random.next() < 0.6 {
        let counts = (0..rows)
            .map(|_| {
                let u = random.next();
                if u < 0.05 {
                    None
                } else if u < 0.1 {
                    Some(-random.next() * 10.0)
                } else if u < 0.15 {
                    Some(0.0)
                } else if u < 0.5 {
                    Some((random.next() * 50.0).floor())
                } else {
                    Some(random.next() * 10f64.powi((random.next() * 12.0).floor() as i32 - 4))
                }
            })
            .collect();
        columns.push(numeric("Count", counts));
        settings["frequencies"] = json!(1);
    }
    if random.next() < 0.4 {
        let shifts = (0..rows).map(|_| if random.next() < 0.05 { None } else { Some(pick(random, &["A", "B", "C"]).to_owned()) }).collect();
        columns.push(text("Shift", shifts));
        settings["by"] = json!(columns.len() - 1);
    }
    (sheet(columns), settings)
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261205);
    for k in 0..100 {
        let (worksheet, settings) = random_case(&mut random);
        referee.agree(ID, &worksheet, &settings, &format!("case {k}"))?;
    }
    Ok(())
}

fn exact_tie(referee: &mut Referee) -> Result<()> {
    // B's count equals A's two counts added, so both engines must read each number exactly.
    let worksheet = sheet(vec![
        texts("Defect", &[Some("B"), Some("A"), Some("A")]),
        numbers("N", &[7.280_753_616_321_760_5, 2.91, 4.370_753_616_321_76]),
    ]);
    let python = referee.agree(ID, &worksheet, &json!({ "defects": 0, "frequencies": 1, "by": -1, "combine": null }), "tie")?;
    let first = &python["groups"][0]["bars"][0]["label"];
    check(first == "B", || format!("the first bar is {first}"))
}

fn threshold(referee: &mut Referee) -> Result<()> {
    for combine in [49, 50, 75] {
        let worksheet = sheet(vec![texts("Defect", &[Some("A"), Some("B"), Some("C"), Some("D")]), numbers("N", &[5.0; 4])]);
        referee.agree(ID, &worksheet, &json!({ "defects": 0, "frequencies": 1, "by": -1, "combine": combine }), &format!("{combine}"))?;
    }
    Ok(())
}

// LEFT("😀 Dent", 1) keeps half of a surrogate pair, which is not valid text; the worksheet reads it
// as U+FFFD (Rust text cannot hold half a pair), and the two halves make one bar.
fn replaced(referee: &mut Referee) -> Result<()> {
    let worksheet = sheet(vec![texts("Defect", &[Some("\u{fffd}"), Some("😀 Dent"), Some("\u{fffd}"), Some("x\u{fffd}")])]);
    let python = referee.agree(ID, &worksheet, &json!({ "defects": 0, "frequencies": -1, "by": -1, "combine": null }), "halves")?;
    let labels: Vec<&str> = python["groups"][0]["bars"]
        .as_array()
        .map(|bars| bars.iter().filter_map(|bar| bar["label"].as_str()).collect())
        .unwrap_or_default();
    check(labels == ["\u{fffd}", "😀 Dent", "x\u{fffd}"], || format!("the bars are {labels:?}"))
}

fn edges(referee: &mut Referee) -> Result<()> {
    let cases = [sheet(vec![text("Defect", vec![])]), sheet(vec![texts("Defect", &[Some("A"), Some("B")]), numbers("N", &[0.0, 0.0])])];
    for worksheet in cases {
        let frequencies = if worksheet.columns.len() > 1 { 1 } else { -1 };
        let settings = json!({ "defects": 0, "frequencies": frequencies, "by": -1, "combine": 95 });
        referee.agree(ID, &worksheet, &settings, "edge")?;
    }
    Ok(())
}
