//! Correspondence analysis (P11), held to scripts/references/correspondence.py (exact fractions and
//! mpmath's singular value decomposition at 50 digits): Greenacre's smoking example, the Learn
//! article's defects by casting cell, supplementary points, rows of data with and without
//! frequencies, odd sizes and the multiple analysis, with the refusals; then the article's own
//! digits, damaged inputs and the largest ones.

mod multi_support;

use multi_support::{Seeded, cases, compare, damage, number, places, reads_back, rounded};
use serde_json::{Value, json};
use statlab_engine::correspondence::{CorrespondenceInput, correspondence};

fn run(input: &Value) -> Result<Value, String> {
    let input: CorrespondenceInput = serde_json::from_value(input.clone()).map_err(|e| e.to_string())?;
    correspondence(&input).map_err(|e| e.to_string())
}

#[test]
fn matches_the_reference_cases() {
    let mut checked = 0;
    let mut worst = (0.0, String::new());
    for case in cases("correspondence.json") {
        let name = case["name"].as_str().unwrap();
        if let Some(why) = case.get("refused") {
            let error = run(&case["input"]).expect_err(name);
            assert!(error.contains(why.as_str().unwrap()), "{name}: {error}");
            continue;
        }
        let got = run(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let want = &case["output"];
        // A coordinate that cancels to 0 is held against its axis's spread, and what is a share of
        // 1 against 1.
        let scale = |path: &str| -> f64 {
            let axis = |k: usize| number(&want["axes"][k]["inertia"]).sqrt();
            let last = places(path).last().copied().unwrap_or(0);
            if path.contains(".coordinates[") {
                axis(last)
            } else if [".standard[", ".correlations[", ".contributions[", ".residuals["].iter().any(|part| path.contains(part)) {
                1.0
            } else {
                0.0
            }
        };
        let mut own = (0.0, String::new());
        compare(name, &got, want, &scale, 1e-13, &mut own);
        if own.0 > worst.0 {
            worst = own;
        }
        checked += 1;
    }
    assert!(checked >= 20, "{checked}");
    println!("worst: {worst:?}");
}

/// Every digit the Learn article prints of its defects by casting cell.
#[test]
fn reproduces_the_learn_article() {
    let case = cases("correspondence.json").into_iter().find(|case| case["name"] == "The Learn article: defects by casting cell").unwrap();
    let got = run(&case["input"]).unwrap();
    assert_eq!((number(&got["n"]), rounded(&got["chiSquare"], 2), number(&got["df"])), (389.0, 73.46, 12.0));
    assert!(number(&got["p"]) < 0.001);
    assert_eq!(rounded(&got["inertia"], 4), 0.1888);
    let mut running = 0.0;
    for (axis, (inertia, share, so_far)) in
        got["axes"].as_array().unwrap().iter().zip([(0.1284, 68.0, 68.0), (0.0583, 30.9, 98.9), (0.0021, 1.1, 100.0)])
    {
        running += number(&axis["share"]);
        assert_eq!(
            (rounded(&axis["inertia"], 4), rounded(&json!(100.0 * number(&axis["share"])), 1), rounded(&json!(100.0 * running), 1)),
            (inertia, share, so_far)
        );
    }
    let two = |points: &Value| -> Vec<(f64, f64)> {
        points.as_array().unwrap().iter().map(|p| (rounded(&p["coordinates"][0], 3), rounded(&p["coordinates"][1], 3))).collect()
    };
    println!("{:?}\n{:?}", two(&got["rows"]), two(&got["columns"]));
    // The article's signs are its own; StatLab turns each axis toward the row that makes most of it.
    let sign =
        |k: usize| if [number(&got["rows"][3]["coordinates"][0]), number(&got["rows"][0]["coordinates"][1])][k] > 0.0 { 1.0 } else { -1.0 };
    let signed = |points: Vec<(f64, f64)>| -> Vec<(f64, f64)> { points.into_iter().map(|(a, b)| (a * sign(0), b * sign(1))).collect() };
    assert_eq!(signed(two(&got["rows"])), [(-0.095, 0.333), (0.351, -0.029), (-0.496, -0.274), (0.602, -0.264), (-0.043, 0.011)]);
    assert_eq!(signed(two(&got["columns"])), [(-0.153, 0.180), (0.083, 0.278), (0.554, -0.219), (-0.447, -0.280)]);
    let made = number(&got["rows"][2]["contributions"][0]) + number(&got["rows"][3]["contributions"][0]);
    assert_eq!(rounded(&json!(100.0 * made), 0), 77.0);
    assert_eq!((rounded(&got["residuals"][2][3], 2), rounded(&got["residuals"][3][2], 2)), (4.28, 3.92));
    assert_eq!((rounded(&got["expected"][2][3], 1), rounded(&got["expected"][3][2], 1)), (21.3, 11.0));
}

/// A row given as supplementary beside its double moves nothing and lands where its double is.
#[test]
fn a_supplementary_double_lands_on_its_row() {
    let base = json!({
        "analysis": "simple", "rowNames": ["a", "b", "c", "b again"], "columnNames": ["x", "y", "z"], "extraRows": [3], "components": 2,
        "counts": [[12, 5, 3], [4, 9, 4], [7, 6, 20], [4, 9, 4]],
    });
    let got = run(&base).unwrap();
    let (row, double) = (&got["rows"][1], &got["extraRows"][0]);
    for key in ["coordinates", "standard", "correlations"] {
        for k in 0..2 {
            assert!((number(&row[key][k]) - number(&double[key][k])).abs() < 1e-14, "{key}: {row} {double}");
        }
    }
    let mut without = base.clone();
    for key in ["rowNames", "counts"] {
        without[key].as_array_mut().unwrap().pop();
    }
    without["extraRows"] = json!([]);
    assert_eq!(run(&without).unwrap()["axes"], got["axes"]);
}

#[test]
fn takes_damaged_input_without_a_panic() {
    let cases = cases("correspondence.json");
    let mut random = Seeded(0x5EED_CA11);
    let mut given = 0;
    for round in 0..3000 {
        let mut input = cases[round % cases.len()]["input"].clone();
        if round % 2 == 0 {
            for _ in 0..1 + random.below(3) {
                damage(&mut input, &mut random);
            }
        } else {
            // A cell or a code or two alone, so that the rest still holds together.
            let odd = [json!(null), json!(0), json!(1), json!(1e300), json!(1e-300), json!(1e15), json!(0.5)];
            for _ in 0..1 + random.below(2) {
                let list = if let Some(rows) = input["counts"].as_array_mut() {
                    let at = random.below(rows.len());
                    &mut rows[at]
                } else if input["frequencies"].is_array() {
                    &mut input["frequencies"]
                } else if input["rowCodes"].is_array() {
                    &mut input["rowCodes"]
                } else {
                    &mut input["variables"][0]["codes"]
                };
                let at = random.below(list.as_array().map_or(1, Vec::len));
                list[at] = odd[random.below(odd.len())].clone();
            }
        }
        if let Ok(result) = run(&input) {
            reads_back(&result);
            given += 1;
        }
    }
    assert!(given > 300, "{given}");
}

/// The largest table and the most categories in a few seconds.
#[test]
fn takes_the_largest_inputs() {
    let mut random = Seeded(7);
    let names = |n: usize| (0..n).map(|i| format!("k{i}")).collect::<Vec<_>>();
    let counts: Vec<Vec<f64>> = (0..100).map(|_| (0..100).map(|_| random.below(50) as f64).collect()).collect();
    let table = json!({ "analysis": "simple", "rowNames": names(100), "columnNames": names(100), "counts": counts, "components": 5 });
    let start = std::time::Instant::now();
    let got = run(&table).unwrap();
    println!("100 by 100: {:?}", start.elapsed());
    let share: f64 = got["axes"].as_array().unwrap().iter().map(|axis| number(&axis["share"])).sum();
    assert!((share - 1.0).abs() < 1e-14, "{share}");
    let variables: Vec<Value> = (0..20)
        .map(|v| {
            let codes: Vec<usize> = (0..20_000).map(|_| random.below(5)).collect();
            json!({ "name": format!("Q{v}"), "levels": names(5), "codes": codes })
        })
        .collect();
    let start = std::time::Instant::now();
    let got = run(&json!({ "analysis": "multiple", "variables": variables, "components": 5 })).unwrap();
    println!("20 variables of 5 categories, 20,000 rows: {:?}", start.elapsed());
    assert_eq!(got["axes"].as_array().unwrap().len(), 80);
}
