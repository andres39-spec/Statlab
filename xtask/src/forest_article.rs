//! The Learn article on random forests, held to the engine: every number it prints about its example
//! comes out of StatLab's own forests on the records of Help › Examples › Which castings will leak?,
//! read from the article itself in both languages.

use serde_json::{Value, json};
use statlab_data::worksheet;
use statlab_report::examples::build::example_worksheet;
use statlab_report::examples::examples;
use statlab_report::i18n::Lang;
use statlab_report::views::results::AnalysisResult;

/// A forest of the porosity with `tries` predictors tried at each split, whole melts drawn together.
fn forest(tries: Option<usize>) -> Value {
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
    let columns = ["Pressure MPa", "Metal °C", "Die °C", "Speed m/s", "Dwell s", "Humidity %"].map(numbers);
    let input = json!({
        "classes": null, "event": null, "response": numbers("Porosity %"),
        "numbers": columns,
        "categories": [{ "codes": cavities, "levels": 4 }], "groups": melts, "trees": 300, "tries": tries, "minLeaf": null,
        "prior": "data", "validation": "oob", "folds": 10, "share": 0.3, "seed": 1,
    });
    serde_json::from_str(&statlab_engine::run("stat.predictive.random-forest", &input.to_string()).unwrap()).unwrap()
}

fn article(lang: &str) -> String {
    std::fs::read_to_string(format!("{}/../content/learn/{lang}/random-forest.md", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

/// The article's charts, by order.
fn charts(text: &str) -> Vec<Value> {
    text.split("```chart\n").skip(1).map(|rest| serde_json::from_str(rest.split("\n```").next().unwrap()).unwrap()).collect()
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn close(ours: f64, printed: f64, decimals: i32, what: &str) {
    assert!((ours - printed).abs() <= 0.5 * 10f64.powi(-decimals) + 1e-12, "{what}: {ours} where the article prints {printed}");
}

#[test]
fn prints_the_forests_own_numbers() {
    let forests: Vec<Value> = (1..=7).map(|tries| forest(Some(tries))).collect();
    let usual = forest(None);
    assert_eq!(usual["tries"], json!(2));
    for lang in ["en", "es"] {
        let text = article(lang);
        let charts = charts(&text);
        // The error as trees are added, with 2 inputs tried and with all 7.
        let at: Vec<f64> = charts[0]["x"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().parse().unwrap()).collect();
        for (series, tries) in [(0, 2), (1, 7)] {
            let curve = &forests[tries - 1]["curve"];
            for (k, trees) in at.iter().enumerate() {
                let place = curve["trees"].as_array().unwrap().iter().position(|t| f(t) == *trees).expect("a point of the curve");
                close(f(&curve["errors"][place]), f(&charts[0]["series"][series]["y"][k]), 4, "the error by trees");
            }
        }
        // The error by the inputs tried.
        let row = text.lines().find(|line| line.starts_with("| OOB RMSE") || line.starts_with("| RMSE OOB")).unwrap();
        let printed: Vec<f64> = row.split('|').filter_map(|cell| cell.trim().parse().ok()).collect();
        assert_eq!(printed.len(), 7);
        for (forest, printed) in forests.iter().zip(&printed) {
            close(f(&forest["outOfBag"]["rmse"]), *printed, 3, "the error by inputs tried");
        }
        // The importances: pressure, speed, cavity, metal, dwell, die, humidity.
        for (k, j) in [0, 3, 6, 1, 4, 2, 5].into_iter().enumerate() {
            close(100.0 * f(&usual["importance"][j]["value"]), f(&charts[1]["values"][k]), 1, "an importance");
            assert_eq!(usual["importance"][j]["useful"], json!(k < 5));
        }
        // What the text says of the usual forest, and of the best.
        for (ours, printed, decimals) in [
            (f(&usual["outOfBag"]["rmse"]), "0.312", 3),
            (f(&usual["outOfBag"]["r2"]), "0.828", 3),
            (f(&usual["own"]["r2"]), "0.922", 3),
            (f(&usual["alone"]), "0.521", 3),
            (100.0 * f(&usual["outShare"]), "36.7%", 1),
            (f(&forests[4]["outOfBag"]["r2"]), "0.898", 3),
            (f(&usual["guess"]), "1.45%", 2),
            (f(&usual["simple"]["rmse"]), "0.75%", 2),
            (100.0 * f(&usual["importance"][1]["error"]), "0.6", 1),
            (100.0 * f(&usual["importance"][5]["error"]), "0.3", 1),
        ] {
            assert!(text.contains(printed), "{lang}: {printed}");
            close(ours, printed.trim_end_matches('%').parse().unwrap(), decimals, "the text");
        }
        // The pressure's cliff between 61 and 62 MPa.
        let pressure = usual["dependence"].as_array().unwrap().iter().find(|d| d["predictor"] == json!(0)).unwrap();
        let line = |at: f64| f(&pressure["lines"][0][pressure["at"].as_array().unwrap().iter().position(|v| f(v) == at).unwrap()]);
        assert!(line(61.0) - line(62.0) > 0.8 * (line(57.0) - line(90.0)), "{} {}", line(61.0), line(62.0));
    }
}

/// The single tree the article sets beside the forest.
#[test]
fn sets_the_decision_tree_of_the_example_beside_it() {
    let example = examples().into_iter().find(|example| example.id == "leaky-castings").unwrap();
    let built = crate::build::run_example(&example, Lang::En).unwrap();
    let output = statlab_data::json::to_serde(&built.content.output);
    let tree = output
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["analysis"] == json!("stat.predictive.decision-tree"))
        .nth(1)
        .expect("the tree of the porosity");
    let result = AnalysisResult::from_value(&tree["status"]["result"]).unwrap();
    let shown = crate::example_notes::view_numbers(&result, Lang::En);
    assert!(shown.contains(&87.8) && shown.contains(&5.0), "the tree's R² and leaves");
    for lang in ["en", "es"] {
        assert!(article(lang).contains("0.878"));
    }
}
