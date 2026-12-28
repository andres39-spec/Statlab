//! The Learn article on automated model comparison, held to the engine: every number it prints about
//! its example comes out of StatLab's own comparison on the records of Help › Examples › Which
//! castings will leak?, read from the article itself in both languages.

use serde_json::{Value, json};
use statlab_data::worksheet;
use statlab_report::examples::build::example_worksheet;
use statlab_report::examples::examples;
use statlab_report::i18n::Lang;

/// The porosity compared on whole melts, as the example's first comparison.
fn comparison() -> Value {
    let example = examples().into_iter().find(|example| example.id == "leaky-castings").unwrap();
    let (sheet, _) = example_worksheet(&example, Lang::En).unwrap();
    let cells = |name: &str| &sheet.columns.iter().find(|column| column.name == name).unwrap().values;
    let numbers = |name: &str| -> Vec<Option<f64>> {
        cells(name).iter().map(|cell| if let Some(worksheet::Value::Number(v)) = cell { Some(*v) } else { None }).collect()
    };
    let cavities: Vec<usize> = cells("Cavity")
        .iter()
        .map(|cell| {
            let Some(worksheet::Value::Text(name)) = cell else { panic!("a cavity") };
            ["A", "B", "C", "D"].iter().position(|known| known == name).unwrap()
        })
        .collect();
    let melts: Vec<usize> = numbers("Melt").into_iter().map(|melt| melt.unwrap() as usize - 1).collect();
    let mut predictors: Vec<Value> = ["Pressure MPa", "Metal °C", "Die °C", "Speed m/s", "Dwell s", "Humidity %"]
        .iter()
        .map(|name| json!({ "values": numbers(name) }))
        .collect();
    predictors.push(json!({ "codes": cavities, "levels": 4 }));
    let input = json!({
        "numbers": numbers("Porosity %"), "predictors": predictors, "groups": melts,
        "candidates": ["linear", "interactions", "quadratic", "tree", "forest", "boosting"],
        "measure": "loss", "folds": 10, "alpha": 0.05, "seed": 1,
    });
    serde_json::from_str(&statlab_engine::run("stat.predictive.model-comparison", &input.to_string()).unwrap()).unwrap()
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn close(ours: f64, printed: f64, decimals: i32, what: &str) {
    assert!((ours - printed).abs() <= 0.5 * 10f64.powi(-decimals) + 1e-12, "{what}: {ours} where the article prints {printed}");
}

#[test]
fn prints_the_comparisons_own_numbers() {
    let result = comparison();
    assert_eq!(result["n"], json!(380));
    let candidates = result["candidates"].as_array().unwrap();
    let kinds: Vec<&str> = candidates.iter().map(|c| c["kind"].as_str().unwrap()).collect();
    assert_eq!(kinds, ["guess", "linear", "interactions", "quadratic", "tree", "forest", "boosting"]);
    assert_eq!((&result["best"], &result["suggested"]), (&json!(6), &json!(4)));
    assert_eq!((&candidates[4]["size"], &candidates[6]["size"]), (&json!(5), &json!(49)));
    let (tree, boosting) = (&candidates[4], &candidates[6]);
    for lang in ["en", "es"] {
        let text = std::fs::read_to_string(format!("{}/../content/learn/{lang}/automated-model-comparison.md", env!("CARGO_MANIFEST_DIR")))
            .unwrap();
        // The table: R² on its own rows, held out, the RMSE and the folds' lowest and highest.
        let rows: Vec<&str> = text.lines().skip_while(|line| !line.starts_with("| --- |")).skip(1).take(7).collect();
        let chart = text.split("```chart\n").nth(1).unwrap().split("\n```").next().unwrap();
        let chart: Value = serde_json::from_str(chart).unwrap();
        for (k, (row, c)) in rows.iter().zip(candidates).enumerate() {
            let cells: Vec<f64> = row.split('|').filter_map(|cell| cell.trim().replace('−', "-").parse().ok()).collect();
            let folds: Vec<f64> = c["folds"].as_array().unwrap().iter().map(f).collect();
            close(f(&c["own"]["r2"]), cells[0], 3, "R² on its own rows");
            close(f(&c["held"]["r2"]), cells[1], 3, "R² held out");
            close(f(&c["held"]["rmse"]), cells[2], 3, "the RMSE");
            let range: Vec<f64> = row.split('|').nth(5).unwrap().split_whitespace().filter_map(|word| word.parse().ok()).collect();
            close(folds.iter().copied().fold(f64::INFINITY, f64::min), range[0], 2, "the lowest fold");
            close(folds.iter().copied().fold(0.0, f64::max), range[1], 2, "the highest fold");
            let dots = chart["groups"][k]["values"].as_array().unwrap();
            assert_eq!(dots.len(), folds.len());
            for (ours, printed) in folds.iter().zip(dots) {
                close(*ours, f(printed), 3, "a fold");
            }
        }
        // What the text says of the best, of the tree and of the rest.
        assert_eq!(tree["best"]["better"], json!(3));
        for (ours, printed, decimals) in [
            (f(&tree["best"]["t"]), "t = 1.19", 2),
            (f(&tree["best"]["adjusted"]), "p = 0.241", 3),
            (f(&result["picked"]["loss"]), "0.255", 3),
            (f(&tree["held"]["rmse"]) - f(&boosting["held"]["rmse"]), "0.013", 3),
        ] {
            assert!(text.contains(printed), "{lang}: {printed}");
            close(ours, printed.rsplit(' ').next().unwrap().parse().unwrap(), decimals, printed);
        }
        assert_eq!((&result["picked"]["picks"][4], &result["units"]), (&json!(10), &json!(38)));
        assert!(text.contains("0.001") && text.contains("38 "));
        for k in [1, 2, 3, 5] {
            assert_eq!(candidates[k]["best"]["better"], json!(0));
            assert!(f(&candidates[k]["best"]["adjusted"]) < 0.001);
        }
    }
}
