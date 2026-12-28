//! The expanded gage R&R (Stat › Quality Tools › Gage study › Expanded gage R&R) against
//! scripts/references/gageExpanded.py (exact fractions, from the definitions), the crossed and nested
//! studies' own numbers, and the Learn article's worked example.

use serde_json::{Value, json};
use statlab_engine::run;

fn call(command: &str, input: &Value) -> Result<Value, String> {
    run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

fn expanded(input: &Value) -> Result<Value, String> {
    call("stat.quality.gage.expanded", input)
}

/// Every number of the reference against the engine's, within 1e-13 of itself; a sum of squares,
/// mean square or variance within 4e-16 of the total's too, and F and p as far as that carries.
fn compare(at: &str, ours: &Value, theirs: &Value, relative: f64, floor: f64, worst: &mut Vec<(f64, String)>) {
    match theirs {
        Value::Object(fields) => {
            for (key, value) in fields {
                let floor = if matches!(key.as_str(), "ss" | "ms" | "variance" | "estimate") { floor } else { 0.0 };
                compare(&format!("{at}.{key}"), &ours[key], value, relative, floor, worst);
            }
        }
        Value::Array(items) => {
            assert_eq!(ours.as_array().map(Vec::len), Some(items.len()), "{at}: {ours} against {theirs}");
            for (i, value) in items.iter().enumerate() {
                compare(&format!("{at}[{i}]"), &ours[i], value, relative, floor, worst);
            }
        }
        Value::Number(number) => {
            let b = number.as_f64().unwrap();
            let a = ours.as_f64().unwrap_or_else(|| panic!("{at}: {ours} against {b}"));
            if (a - b).abs() > relative * b.abs() && (a - b).abs() > 4e-16 * floor {
                worst.push(((a - b).abs() / b.abs(), format!("{at}: {a:e} against {b:e}")));
            }
        }
        _ => assert_eq!(ours, theirs, "{at}"),
    }
}

#[test]
fn every_reference_case() {
    let path = std::env::var("EXPANDED_REFERENCE")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/gage-expanded.json").to_owned());
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut worst = Vec::new();
    for case in file["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = expanded(&case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        let total = case["expected"]["anova"].as_array().unwrap().last().unwrap()["ss"].as_f64().unwrap();
        compare(name, &out, &case["expected"], 1e-13, total, &mut worst);
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    assert!(
        worst.is_empty(),
        "{} off:\n{}",
        worst.len(),
        worst.iter().take(40).map(|w| format!("{:.1e} {}", w.0, w.1)).collect::<Vec<_>>().join("\n")
    );
}

fn near(at: &str, a: &Value, b: &Value, tolerance: f64) {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => assert!((x - y).abs() <= tolerance * y.abs().max(x.abs()), "{at}: {x:e} against {y:e}"),
        (None, None) => assert_eq!(a, b, "{at}"),
        _ => panic!("{at}: {a} against {b}"),
    }
}

/// A study's readings with their parts and operators: `cells[outer][inner][trial]`.
fn laid_out(cells: &Value, nested: bool, settings: &Value) -> Value {
    let (mut y, mut outer, mut inner) = (Vec::new(), Vec::new(), Vec::new());
    for (i, row) in cells.as_array().unwrap().iter().enumerate() {
        for (j, trials) in row.as_array().unwrap().iter().enumerate() {
            for v in trials.as_array().unwrap() {
                y.push(v.clone());
                outer.push(i);
                inner.push(j);
            }
        }
    }
    let names = |codes: &[usize]| (0..=codes.iter().copied().max().unwrap()).map(|i| i.to_string()).collect::<Vec<_>>();
    // A crossed study's cells are by part, a nested one's by operator.
    let (parts, operators) = if nested { (inner, outer) } else { (outer, inner) };
    let one = operators.iter().all(|&j| j == 0);
    let mut factors =
        vec![json!({ "levels": names(&parts), "codes": parts, "random": true, "nested": if nested { vec![1] } else { vec![] } })];
    if !one {
        factors.push(json!({ "levels": names(&operators), "codes": operators, "random": true, "nested": [] }));
    }
    let terms = if one {
        json!([[0]])
    } else if nested {
        json!([[0], [1]])
    } else {
        json!([[0], [1], [0, 1]])
    };
    let mut input = json!({ "y": y, "factors": factors, "part": 0, "operator": if one { Value::Null } else { json!(1) }, "process": [0], "terms": terms });
    for key in ["alpha", "multiplier", "lower", "upper", "tolerance", "historical"] {
        input[key] = settings.get(key).cloned().unwrap_or(json!(0.05));
    }
    input
}

/// A balanced crossed or nested study entered here gives the crossed and nested studies' numbers.
#[test]
fn the_crossed_and_nested_studies() {
    let file: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/gage-rr.json")).unwrap(),
    )
    .unwrap();
    let mut seen = 0;
    for (nested, cases, datasets) in [(false, "cases", "datasets"), (true, "nestedCases", "nestedDatasets")] {
        for case in file[cases].as_array().unwrap() {
            let mut input = case["input"].clone();
            if !nested && input["method"] != "anova" {
                continue;
            }
            if let Some(name) = input["cells"].as_str() {
                input["cells"] = file[datasets][name].clone();
            }
            let name = case["name"].as_str().unwrap();
            let theirs = call(if nested { "stat.quality.gage.nested" } else { "stat.quality.gage.crossed" }, &input).unwrap();
            let ours = expanded(&laid_out(&input["cells"], nested, &input)).unwrap_or_else(|e| panic!("{name}: {e}"));
            // Values a billion off keep fewer digits of their small mean squares in the two-way tables.
            let tolerance = 1e-11;
            for row in theirs["components"].as_array().unwrap() {
                let source = row["source"].as_str().unwrap();
                let mine = match source {
                    "operator" | "interaction" => ours["terms"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|r| r["term"] == json!(if source == "operator" { 1 } else { 2 }))
                        .unwrap(),
                    _ => ours["components"].as_array().unwrap().iter().find(|r| r["source"] == source).unwrap(),
                };
                for key in ["variance", "contribution", "stdev", "study", "studyPercent", "tolerancePercent"] {
                    let (a, b) = (mine[key].as_f64(), row[key].as_f64());
                    let floor = theirs["components"].as_array().unwrap().last().unwrap()[key].as_f64().unwrap_or(0.0).abs();
                    match (a, b) {
                        (Some(a), Some(b)) => {
                            assert!((a - b).abs() <= tolerance * b.abs() + 1e-15 * floor, "{name}, {source} {key}: {a:e} against {b:e}")
                        }
                        _ => assert_eq!(a, b, "{name}, {source} {key}"),
                    }
                }
            }
            assert_eq!(ours["ndc"], theirs["ndc"], "{name}");
            assert_eq!(ours["historicalUsed"], theirs["historicalUsed"], "{name}");
            for key in ["rBar", "rLower", "rUpper", "grand", "xLower", "xUpper"] {
                near(&format!("{name}, {key}"), &ours["charts"][key], &theirs["charts"][key], 4e-16);
            }
            assert_eq!(ours["charts"]["ranges"], theirs["charts"]["ranges"], "{name}");
            for key in ["partMeans", "operatorMeans"] {
                for (a, b) in ours["charts"][key].as_array().unwrap().iter().zip(theirs["charts"][key].as_array().unwrap()) {
                    near(&format!("{name}, {key}"), a, b, 4e-16);
                }
            }
            seen += 1;
        }
    }
    assert!(seen > 12, "{seen} studies");
}

/// The Learn article's dial gauges, to every digit it prints.
#[test]
fn the_learn_articles_example() {
    let file: Value = serde_json::from_str(
        &std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/gage-expanded.json")).unwrap(),
    )
    .unwrap();
    let case = file["cases"].as_array().unwrap().iter().find(|case| case["name"] == "dial gauges, every interaction").unwrap();
    let out = expanded(&case["input"]).unwrap();
    let shown = |v: &Value, places: usize| v.as_f64().map_or_else(|| "none".to_owned(), |v| format!("{v:.places$}"));
    let line = |row: &Value| {
        [row["df"].to_string(), shown(&row["ss"], 6), shown(&row["ms"], 7), shown(&row["f"], 2), shown(&row["p"], 3)].join(" ")
    };
    let rows = |table: &Value| table.as_array().unwrap().iter().map(line).collect::<Vec<_>>();
    assert_eq!(
        rows(&out["anova"]),
        [
            "4 0.029849 0.0074622 631.72 0.034",
            "1 0.000031 0.0000306 none none",
            "1 0.000511 0.0005112 43.14 0.118",
            "4 0.000017 0.0000042 0.33 0.843",
            "4 0.000081 0.0000202 1.61 0.328",
            "1 0.000004 0.0000042 0.34 0.593",
            "4 0.000050 0.0000125 0.86 0.503",
            "20 0.000290 0.0000145 none none",
            "39 0.030833 none none none",
        ]
    );
    assert_eq!(
        rows(&out["reduced"]),
        [
            "4 0.029849 0.0074622 556.78 0.000",
            "1 0.000031 0.0000306 2.29 0.140",
            "1 0.000511 0.0005112 38.14 0.000",
            "33 0.000442 0.0000134 none none",
            "39 0.030833 none none none",
        ]
    );
    let evaluated = |row: &Value| {
        [("variance", 7), ("contribution", 2), ("stdev", 5), ("studyPercent", 2), ("tolerancePercent", 2)]
            .map(|(key, places)| shown(&row[key], places))
            .join(" ")
    };
    let components: Vec<String> =
        out["components"].as_array().unwrap().iter().chain(out["terms"].as_array().unwrap()).map(evaluated).collect();
    assert_eq!(
        components,
        [
            "0.0000392 4.04 0.00626 20.09 18.77",
            "0.0000134 1.38 0.00366 11.75 10.98",
            "0.0000258 2.65 0.00507 16.29 15.22",
            "0.0009311 95.96 0.03051 97.96 91.54",
            "0.0009702 100.00 0.03115 100.00 93.45",
            "0.0009311 95.96 0.03051 97.96 91.54",
            "0.0000009 0.09 0.00093 2.98 2.78",
            "0.0000249 2.57 0.00499 16.02 14.97",
        ]
    );
    assert_eq!(out["ndc"], json!(6));
    let fixed = file["cases"].as_array().unwrap().iter().find(|case| case["name"] == "dial gauges, the only two there are").unwrap();
    let only = expanded(&fixed["input"]).unwrap();
    assert_eq!(
        (shown(&only["terms"][2]["variance"], 7), shown(&only["terms"][2]["studyPercent"], 2)),
        ("0.0000128".to_owned(), "11.55".to_owned())
    );
    assert_eq!(shown(&only["components"][0]["studyPercent"], 2), "16.80");
    let means = |factor: usize| out["means"][factor]["means"].as_array().unwrap().iter().map(|v| shown(v, 5)).collect::<Vec<_>>();
    assert_eq!(means(2), ["3.00235", "3.00950"]);
}

fn small() -> Value {
    json!({
        "y": [10.1, 10.2, 11.1, 11.3, 9.8, 10.0, 11.5, 11.4, 10.4, 10.3, 11.2, 11.6],
        "factors": [
            { "levels": ["1", "2", "3"], "codes": [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2], "random": true, "nested": [] },
            { "levels": ["A", "B"], "codes": [0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1], "random": true, "nested": [] },
        ],
        "part": 0, "operator": 1, "process": [0], "terms": [[0], [1], [0, 1]], "names": ["Part", "Operator", "Part*Operator"],
        "alpha": 0.05, "multiplier": 6.0, "lower": 9.0, "upper": 12.0, "tolerance": null, "historical": null,
    })
}

#[test]
fn refusals() {
    let refused = |change: &dyn Fn(&mut Value), words: &str| {
        let mut input = small();
        change(&mut input);
        let message = expanded(&input).unwrap_err();
        assert!(message.contains(words), "{message} against {words}");
    };
    assert!(expanded(&small()).is_ok());
    refused(&|v| v["part"] = json!(5), "must be among the study's factors");
    refused(&|v| v["operator"] = json!(0), "must be among the study's factors");
    refused(&|v| v["process"] = json!([9]), "must be among the study's factors");
    refused(&|v| v["factors"][0]["codes"][3] = json!(7), "a level of every factor");
    refused(&|v| v["factors"][0]["codes"] = json!([0]), "a level of every factor");
    refused(&|v| v["factors"][0]["nested"] = json!([0]), "nested in itself");
    refused(&|v| v["terms"] = json!([]), "from 1 to");
    refused(&|v| v["terms"] = json!([[1, 0], [0]]), "1 to 4 different factors");
    refused(&|v| v["terms"] = json!([[0], [0]]), "only once");
    refused(&|v| v["terms"] = json!([[1]]), "The parts must be among the study's terms");
    refused(
        &|v| {
            v["factors"][0]["nested"] = json!([1]);
        },
        "nested in make no interaction",
    );
    refused(&|v| v["factors"][1]["codes"] = json!(vec![0; 12]), "at least 2 levels");
    refused(&|v| v["alpha"] = json!(0.0), "significance level");
    refused(&|v| v["multiplier"] = json!(0.0), "study variation");
    // One reading of each combination leaves nothing for the repeatability.
    refused(
        &|v| {
            v["y"] = json!([10.1, 11.1, 9.8, 11.5, 10.4, 11.2]);
            v["factors"][0]["codes"] = json!([0, 0, 1, 1, 2, 2]);
            v["factors"][1]["codes"] = json!([0, 1, 0, 1, 0, 1]);
        },
        "leave no readings to measure the repeatability by",
    );
    // An operator to a part: the two can't be told apart.
    refused(
        &|v| {
            v["factors"][1] =
                json!({ "levels": ["A", "B", "C"], "codes": [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2], "random": true, "nested": [] });
            v["terms"] = json!([[0], [1]]);
        },
        "The term Operator can't be told from the terms before it",
    );
    refused(
        &|v| {
            let n = 1400;
            v["y"] = json!((0..n).map(|i| f64::from(i % 7)).collect::<Vec<_>>());
            v["factors"][0] = json!({ "levels": (0..700).map(|i| i.to_string()).collect::<Vec<_>>(), "codes": (0..n).map(|i| i / 2).collect::<Vec<_>>(), "random": true, "nested": [] });
            v["factors"][1]["codes"] = json!((0..n).map(|i| i % 2).collect::<Vec<_>>());
            v["terms"] = json!([[0], [1]]);
        },
        "more than 600 coefficients",
    );
}

/// Readings multiplied by powers of two give the same percentages, and every reading alike no error.
#[test]
fn far_values_and_no_scatter() {
    let base = expanded(&small()).unwrap();
    for power in [-600, 600] {
        let scale = 2f64.powi(power);
        let mut input = small();
        for v in input["y"].as_array_mut().unwrap() {
            *v = json!(v.as_f64().unwrap() * scale);
        }
        input["lower"] = json!(9.0 * scale);
        input["upper"] = json!(12.0 * scale);
        let out = expanded(&input).unwrap();
        for (a, b) in out["components"].as_array().unwrap().iter().zip(base["components"].as_array().unwrap()) {
            for key in ["contribution", "studyPercent", "tolerancePercent"] {
                assert_eq!(a[key], b[key], "{key} at 2^{power}");
            }
            assert_eq!(a["stdev"].as_f64().unwrap() / scale, b["stdev"].as_f64().unwrap());
        }
        for (a, b) in out["anova"].as_array().unwrap().iter().zip(base["anova"].as_array().unwrap()) {
            assert_eq!((&a["f"], &a["p"]), (&b["f"], &b["p"]));
        }
    }
    let mut flat = small();
    flat["y"] = json!(vec![0.1; 12]);
    let out = expanded(&flat);
    assert!(out.is_ok() || out.unwrap_err().contains("identical"));
}

/// Thousands of damaged inputs: an answer or a refusal, never a panic or a wait.
#[test]
fn damaged_inputs() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    let odd = [0.0, -0.0, 1e308, -1e308, 1e-308, 5e-324, 1e9, 1e9 + 1e-7, 0.1, 0.30000000000000004, 1.0, -1.0];
    let (mut fine, mut refused) = (0, 0);
    for round in 0..4000 {
        let n = 2 + next(24);
        let k = 1 + next(4);
        let y: Vec<f64> = (0..n)
            .map(|_| match round % 4 {
                0 => next(5) as f64,
                1 => 10.0 + next(1000) as f64 / 97.0,
                2 => odd[next(odd.len())],
                _ => (1e9 + next(1000) as f64 / 1000.0) * if next(9) == 0 { 1e-3 } else { 1.0 },
            })
            .collect();
        let factors: Vec<Value> = (0..k)
            .map(|f| {
                let levels = 1 + next(5);
                let past = next(12) == 0;
                let codes: Vec<usize> = (0..n).map(|_| next(if past { 7 } else { levels })).collect();
                let nested: Vec<usize> = if f > 0 && next(4) == 0 { vec![next(k)] } else { Vec::new() };
                json!({ "levels": (0..levels).map(|i| i.to_string()).collect::<Vec<_>>(), "codes": codes, "random": next(3) != 0, "nested": nested })
            })
            .collect();
        let mut terms: Vec<Vec<usize>> = (0..k).filter(|_| next(8) != 0).map(|f| vec![f]).collect();
        for a in 0..k {
            for b in a + 1..k {
                if next(3) == 0 {
                    terms.push(vec![a, b]);
                }
            }
        }
        let alpha = [0.05, 0.25, 1.0][next(3)];
        let limit = |v: usize| if v == 0 { Value::Null } else { json!(v as f64 * 3.0) };
        let input = json!({
            "y": y, "factors": factors, "part": 0, "operator": if k > 1 && next(3) > 0 { json!(1) } else { Value::Null },
            "process": if k > 2 && next(4) == 0 { json!([0, 2]) } else { json!([0]) }, "terms": terms,
            "alpha": alpha, "multiplier": 6.0, "lower": limit(next(3)), "upper": Value::Null,
            "tolerance": Value::Null, "historical": limit(next(4)),
        });
        match expanded(&input) {
            Ok(out) => {
                fine += 1;
                for row in out["components"].as_array().unwrap() {
                    assert!(row["variance"].as_f64().is_none_or(|v| v >= 0.0), "{input}");
                }
                for row in out["anova"].as_array().unwrap() {
                    assert!(row["p"].as_f64().is_none_or(|p| (0.0..=1.0).contains(&p)), "{input}");
                }
            }
            Err(message) => {
                refused += 1;
                assert!(!message.is_empty());
            }
        }
    }
    assert!(fine > 400 && refused > 400, "{fine} answered, {refused} refused");
}
