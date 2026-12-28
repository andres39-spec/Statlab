//! Ordinal and nominal logistic regression against the reference values of
//! scripts/references/categoryRegression.py (mpmath to 50 digits): Agresti's mental impairment and
//! alligator data, Ashford's coal miners, the Learn articles' paint and fabric and seeded data;
//! hundreds of designs whose separation SciPy's linear program settled; binary logistic regression
//! with two categories; and the refusals.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_engine::run;

const SEPARATED: &str = "The predictors separate the categories";

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/category-regression.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn fitted(kind: &str, input: &Value) -> Result<Value, String> {
    run(&format!("stat.regression.{kind}-logistic"), &input.to_string())
        .map(|out| serde_json::from_str(&out).unwrap())
        .map_err(|e| e.to_string())
}

/// Every number within 1e-12 of the reference (relative). A coefficient, its z and a test's
/// chi-square near 0 are differences known to rounding: they are measured against the standard
/// error, 1 and 1; and a chi-square known to 1e-14 of itself moves a far tail by χ²·1e-14/2 of itself.
fn agree(rust: &Value, reference: &Value, path: &str, floor: f64) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let tail = path.ends_with(".p") || path.ends_with("P");
            let relative = if tail { 1e-10 } else { 1e-12 };
            assert!((a - b).abs() <= relative * b.abs() + floor, "{path}: Rust {a}, reference {b}, {:e} apart", (a - b).abs() / b.abs());
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), floor);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: keys {:?} against {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
            for (key, value) in b {
                let own = a.get(key).unwrap_or_else(|| panic!("{path}.{key}: missing"));
                let floor = match key.as_str() {
                    "coef" => 1e-13 * b.get("se").and_then(Value::as_f64).unwrap_or(0.0),
                    "z" | "chi" | "wald" | "lr" => 1e-13,
                    _ => 0.0,
                };
                agree(own, value, &format!("{path}.{key}"), floor);
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduce_the_reference_cases() {
    for case in references()["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let out = fitted(case["kind"].as_str().unwrap(), &case["input"]).unwrap_or_else(|e| panic!("{name}: {e}"));
        agree(&out, &case["output"], name, 0.0);
    }
}

#[test]
fn a_fit_is_refused_exactly_when_none_exists() {
    let mut wrong = Vec::new();
    let mut refused = 0;
    for (i, design) in references()["separation"].as_array().unwrap().iter().enumerate() {
        let kind = design["kind"].as_str().unwrap();
        let predictors = design["continuous"].as_array().unwrap().len();
        let links: &[&str] = if kind == "ordinal" { &["logit", "normit", "gompit"] } else { &[""] };
        for link in links {
            let mut input = json!({"y": design["y"], "categories": design["categories"], "continuous": design["continuous"],
                "terms": (0..predictors).map(|f| vec![f]).collect::<Vec<_>>()});
            if kind == "ordinal" {
                input["link"] = json!(link);
            } else {
                input["reference"] = design["reference"].clone();
            }
            let out = fitted(kind, &input);
            let separated = design["separated"].as_bool().unwrap();
            refused += usize::from(separated);
            match out {
                Ok(_) if !separated => {}
                Err(e) if separated && e.starts_with(SEPARATED) => {}
                other => wrong.push(format!("{i} {kind} {link}: separated {separated}, {:?}", other.map(|o| o["logLikelihood"].clone()))),
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
    assert!(refused > 300, "{refused}");
}

/// With one predictor and ordered categories, a finite fit exists exactly when some cut's
/// categories overlap: a seeded sweep of overlaps down to 10⁻¹¹ of the spacing, and of none.
#[test]
fn a_hair_of_overlap_is_enough() {
    let mut random = create_random(20261227);
    for round in 0..240 {
        let k = 2 + round % 4;
        let overlap = [0.0, 1e-2, 1e-4, 1e-6, 1e-8, 1e-10, 1e-11, -1e-9][round / 4 % 8];
        let cut = round % (k - 1);
        let (mut y, mut x) = (Vec::new(), Vec::new());
        for c in 0..k {
            for _ in 0..4 {
                y.push(c);
                x.push(c as f64 + 0.1 + 0.8 * random.next());
            }
        }
        // The last of one category stands this far past the first of the next.
        let edge = (cut + 1) as f64;
        y.push(cut);
        x.push(edge + overlap);
        y.push(cut + 1);
        x.push(edge);
        let flip = if round % 3 == 0 { -1.0 } else { 1.0 };
        let x: Vec<f64> = x.iter().map(|v| flip * v * 37.0).collect();
        for link in ["logit", "normit", "gompit"] {
            let out = fitted("ordinal", &json!({"y": y, "categories": k, "link": link, "continuous": [x], "terms": [[0]]}));
            match &out {
                Ok(out) if overlap > 0.0 => {
                    assert!(out["regression"]["lr"].as_f64().unwrap() > 0.0);
                    assert!(out["coefficients"][0]["se"].is_number());
                }
                Err(e) if overlap <= 0.0 && e.starts_with(SEPARATED) => {}
                other => panic!("round {round}, {link}, overlap {overlap:e}: {other:?}"),
            }
        }
        if k == 2 {
            let ordinal = fitted("ordinal", &json!({"y": y, "categories": k, "continuous": [x], "terms": [[0]]}));
            let nominal = fitted("nominal", &json!({"y": y, "categories": k, "reference": 1, "continuous": [x], "terms": [[0]]}));
            assert_eq!(ordinal.is_ok(), nominal.is_ok());
            if let (Ok(a), Ok(b)) = (ordinal, nominal) {
                agree(&a["coefficients"][0]["coef"], &b["logits"][0]["coefficients"][1]["coef"], "slope", 0.0);
            }
        }
    }
}

/// With two categories both are binary logistic regression with the first category the event.
#[test]
fn two_categories_are_binary_logistic_regression() {
    let mut random = create_random(7);
    for round in 0..60 {
        let n = 30 + round;
        let x: Vec<f64> = (0..n).map(|_| 10.0 * random.next()).collect();
        let codes: Vec<usize> = (0..n).map(|_| (3.0 * random.next()) as usize).collect();
        let events: Vec<usize> =
            x.iter().zip(&codes).map(|(v, &g)| usize::from(random.next() < 0.2 + 0.05 * v + 0.05 * g as f64)).collect();
        let shared = json!({"continuous": [x], "categorical": [{"levels": ["a", "b", "c"], "codes": codes}], "terms": [[0], [1]], "level": 0.9, "units": [2]});
        let with = |extra: Value| {
            let mut out = shared.clone();
            out.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            out
        };
        let y: Vec<usize> = events.iter().map(|e| 1 - e).collect();
        for link in ["logit", "normit", "gompit"] {
            let binary = run("stat.regression.binary-logistic", &with(json!({"y": events, "link": link})).to_string());
            let ordinal = fitted("ordinal", &with(json!({"y": y, "categories": 2, "link": link})));
            assert_eq!(binary.is_ok(), ordinal.is_ok(), "round {round} {link}: {:?}", ordinal.err());
            let Ok(binary) = binary else { continue };
            let binary: Value = serde_json::from_str(&binary).unwrap();
            let ordinal = ordinal.unwrap();
            // Fisher's scoring stops the normit and gompit within about 1e-10 of a standard error.
            let near = |a: &Value, b: &Value, what: &str| {
                let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
                assert!((a - b).abs() <= 1e-9 * b.abs().max(0.01), "round {round} {link} {what}: {a} against {b}");
            };
            for (i, c) in binary["coefficients"].as_array().unwrap().iter().enumerate() {
                let own = if i == 0 { &ordinal["constants"][0] } else { &ordinal["coefficients"][i - 1] };
                for key in ["coef", "se", "z", "p"] {
                    near(&own[key], &c[key], key);
                }
            }
            for (i, r) in binary["ratios"].as_array().unwrap().iter().enumerate() {
                for key in ["ratio", "lower", "upper"] {
                    near(&ordinal["ratios"][i][key], &r[key], key);
                }
            }
            for key in ["logLikelihood", "aic", "aicc", "bic"] {
                near(&ordinal[key], &binary[key], key);
            }
            near(&ordinal["association"]["somersD"], &json!(2.0 * binary["auc"].as_f64().unwrap() - 1.0), "Somers' D");
            for test in ["wald", "lr", "waldP", "lrP"] {
                near(&ordinal["regression"][test], &binary["regression"][test], test);
                near(&ordinal["terms"][1][test], &binary["terms"][1][test], test);
            }
            near(&ordinal["goodness"]["deviance"]["chi"], &binary["goodness"]["deviance"]["chi"], "deviance");
            near(&ordinal["goodness"]["pearson"]["chi"], &binary["goodness"]["pearson"]["chi"], "Pearson");
            assert!(ordinal["proportional"].is_null());
            if link == "logit" {
                let nominal = fitted("nominal", &with(json!({"y": y, "categories": 2, "reference": 1}))).unwrap();
                agree(&nominal["logits"][0]["coefficients"][1], &ordinal["coefficients"][0], "nominal", 1e-13);
                agree(&nominal["logits"][0]["ratios"], &ordinal["ratios"], "nominal ratios", 1e-13);
            }
        }
    }
}

fn printed(value: &Value, shown: f64, places: i32) {
    let value = value.as_f64().unwrap();
    let scale = 10f64.powi(places);
    assert!(((value * scale).round() - shown * scale).abs() < 0.5, "{value} is not {shown} to {places} places");
}

/// A table of counts as rows with frequencies.
fn table(xs: &[f64], counts: &[&[f64]]) -> Value {
    let k = counts[0].len();
    json!({
        "y": xs.iter().flat_map(|_| 0..k).collect::<Vec<_>>(),
        "categories": k,
        "frequencies": counts.iter().flat_map(|row| row.to_vec()).collect::<Vec<_>>(),
        "continuous": [xs.iter().flat_map(|x| vec![*x; k]).collect::<Vec<_>>()],
        "terms": [[0]],
    })
}

/// Every number the Learn articles print of their worked examples.
#[test]
fn reproduce_the_learn_articles() {
    // Paint finish by viscosity.
    let paint: [&[f64]; 5] = [&[29.0, 1.0, 0.0], &[23.0, 7.0, 0.0], &[19.0, 8.0, 3.0], &[10.0, 18.0, 2.0], &[6.0, 13.0, 11.0]];
    let xs = [18.0, 20.0, 22.0, 24.0, 26.0];
    let out = fitted("ordinal", &table(&xs, &paint)).unwrap();
    for (row, (coef, se, z)) in [(&out["constants"][0], (12.292, 1.864, 6.59)), (&out["constants"][1], (14.696, 1.997, 7.36))] {
        printed(&row["coef"], coef, 3);
        printed(&row["se"], se, 3);
        printed(&row["z"], z, 2);
    }
    let slope = &out["coefficients"][0];
    printed(&slope["coef"], -0.5370, 4);
    printed(&slope["se"], 0.0817, 4);
    printed(&slope["z"], -6.57, 2);
    let ratio = &out["ratios"][0];
    printed(&ratio["ratio"], 0.584, 3);
    printed(&ratio["lower"], 0.498, 3);
    printed(&ratio["upper"], 0.686, 3);
    printed(&out["logLikelihood"], -107.72, 2);
    printed(&out["nullLogLikelihood"], -137.74, 2);
    printed(&out["regression"]["lr"], 60.05, 2);
    printed(&out["goodness"]["pearson"]["chi"], 6.73, 2);
    printed(&out["goodness"]["pearson"]["p"], 0.458, 3);
    printed(&out["goodness"]["deviance"]["chi"], 7.43, 2);
    printed(&out["goodness"]["deviance"]["p"], 0.386, 3);
    assert_eq!(out["goodness"]["deviance"]["df"], 7);
    println!("{}", serde_json::to_string_pretty(&json!([out["association"], out["proportional"], out["fits"]])).unwrap());
    // The fabric's defects by loom speed.
    let fabric: [&[f64]; 4] = [&[24.0, 14.0, 2.0], &[22.0, 15.0, 3.0], &[17.0, 11.0, 12.0], &[9.0, 7.0, 24.0]];
    let mut input = table(&[20.0, 25.0, 30.0, 35.0], &fabric);
    input["reference"] = json!(0);
    input["units"] = json!([5]);
    let out = fitted("nominal", &input).unwrap();
    for (logit, constant, slope, ratio) in
        [(0, (-0.819, 0.958), (0.0151, 0.0361), (1.08, 0.76, 1.54)), (1, (-8.109, 1.521), (0.2586, 0.0497), (3.64, 2.24, 5.93))]
    {
        let l = &out["logits"][logit];
        printed(&l["coefficients"][0]["coef"], constant.0, 3);
        printed(&l["coefficients"][0]["se"], constant.1, 3);
        printed(&l["coefficients"][1]["coef"], slope.0, 4);
        printed(&l["coefficients"][1]["se"], slope.1, 4);
        printed(&l["ratios"][0]["ratio"], ratio.0, 2);
        printed(&l["ratios"][0]["lower"], ratio.1, 2);
        printed(&l["ratios"][0]["upper"], ratio.2, 2);
    }
    printed(&out["logLikelihood"], -150.10, 2);
    printed(&out["nullLogLikelihood"], -170.89, 2);
    printed(&out["regression"]["lr"], 41.60, 2);
    printed(&out["goodness"]["pearson"]["chi"], 0.88, 2);
    printed(&out["goodness"]["deviance"]["chi"], 0.86, 2);
    printed(&out["goodness"]["deviance"]["p"], 0.93, 2);
    println!("{}", serde_json::to_string_pretty(&json!([out["terms"], out["fits"]])).unwrap());
}

#[test]
fn refusals_say_why() {
    let base = json!({"y": [0, 1, 2, 0, 1, 2], "categories": 3, "continuous": [[1, 2, 3, 3, 1, 2]], "terms": [[0]]});
    let with = |key: &str, value: Value| {
        let mut out = base.clone();
        out[key] = value;
        out
    };
    assert!(fitted("ordinal", &base).is_ok());
    for (kind, input, why) in [
        ("ordinal", with("categories", json!(1)), "from 2 to 20 categories"),
        ("ordinal", with("categories", json!(4)), "Each category needs at least one observation."),
        ("ordinal", with("y", json!([0, 1, 5, 0, 1, 2])), "one of the categories"),
        ("ordinal", with("link", json!("log")), "The link must be logit, normit or gompit."),
        ("ordinal", with("reference", json!(0)), "takes no reference event"),
        ("nominal", with("reference", json!(3)), "The reference event must be one of the categories."),
        ("nominal", with("link", json!("logit")), "takes no link"),
        ("nominal", with("frequencies", json!([1, 1, 1, 1, 1, 0.5])), "The frequencies must be whole numbers"),
        ("nominal", with("frequencies", json!([1, 1, 0, 1, 1, 0])), "Each category needs at least one observation."),
        ("nominal", with("frequencies", json!([9e15, 1, 1, 1, 1, 9e15])), "There are too many observations."),
        ("nominal", with("continuous", json!([[4, 4, 4, 4, 4, 4]])), "None of the terms can be estimated"),
        ("ordinal", with("units", json!([0])), "step for its ratio"),
        ("ordinal", with("continuous", json!([[1, 2, 3]])), "the same number of values"),
        ("ordinal", with("terms", json!([])), "at least one term"),
        ("ordinal", with("continuous", json!([[1, 2, 3, 1, 2, 3]])), SEPARATED),
        ("nominal", with("continuous", json!([[1, 2, 3, 1, 2, 3]])), SEPARATED),
    ] {
        let error = fitted(kind, &input).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}

/// Damaged and random inputs never panic, and what is fitted has a gradient of 0: the fitted counts
/// of each category add up to the observed ones (the nominal model's constants' equations).
#[test]
fn random_inputs_are_fitted_or_refused() {
    let mut random = create_random(99);
    let mut fits = 0;
    for round in 0..3000 {
        let k = 2 + (random.next() * 5.0) as usize;
        let n = 3 + (random.next() * 25.0) as usize;
        let scale = 10f64.powi((random.next() * 40.0) as i32 - 20);
        let mut value = || match (random.next() * 12.0) as usize {
            0 => 0.0,
            1 => 1.0,
            2 => -1.0,
            _ => (random.next() * 8.0).round() * scale,
        };
        let x: Vec<f64> = (0..n).map(|_| value()).collect();
        let z: Vec<f64> = (0..n).map(|_| value()).collect();
        let y: Vec<usize> = (0..n).map(|_| (random.next() * k as f64) as usize).collect();
        let codes: Vec<usize> = (0..n).map(|_| (random.next() * 3.0) as usize).collect();
        let frequencies: Vec<f64> = (0..n).map(|_| (random.next() * 4.0).floor() * if round % 7 == 0 { 1e6 } else { 1.0 }).collect();
        let terms =
            [json!([[0]]), json!([[0], [1]]), json!([[0], [0, 0], [2]]), json!([[0], [2], [0, 2]]), json!([[2]])][round % 5].clone();
        let mut input = json!({"y": y, "categories": k, "frequencies": frequencies, "continuous": [x, z],
            "categorical": [{"levels": ["a", "b", "c"], "codes": codes}], "terms": terms,
            "predict": {"continuous": [[1.5 * scale], [0]], "categorical": [[1]], "rows": [1]}});
        let kind = if round % 2 == 0 { "ordinal" } else { "nominal" };
        if kind == "ordinal" {
            input["link"] = json!(["logit", "normit", "gompit"][round / 2 % 3]);
        }
        let Ok(out) = fitted(kind, &input) else { continue };
        fits += 1;
        if let (Some(rows), "nominal") = (out["fits"].as_array(), kind) {
            for c in 0..k {
                let seen = out["counts"][c].as_f64().unwrap();
                let fitted: f64 = rows
                    .iter()
                    .map(|row| {
                        let m: f64 = row["counts"].as_array().unwrap().iter().filter_map(Value::as_f64).sum();
                        m * row["chances"][c].as_f64().unwrap()
                    })
                    .sum();
                assert!((seen - fitted).abs() <= 1e-9 * seen.max(1.0), "round {round}: category {c} has {seen}, fitted {fitted}");
            }
        }
    }
    assert!(fits > 700, "{fits}");
}

/// Inputs with lists too long or too short, places that do not exist and values far out: a result or a
/// refusal, never a panic.
#[test]
fn damaged_inputs_are_answered() {
    let mut random = create_random(12);
    let mut answered = [0, 0];
    for round in 0..4000 {
        let mut input = json!({"y": [0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2], "categories": 3,
            "frequencies": [5.0, 2.0, 1.0, 4.0, 3.0, 2.0, 2.0, 4.0, 3.0, 1.0, 3.0, 6.0], "level": 0.95, "terms": [[0], [1]],
            "continuous": [[1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 4.5, 4.5, 4.5]],
            "categorical": [{"levels": ["a", "b"], "codes": [0, 0, 0, 1, 1, 1, 0, 1, 0, 0, 1, 1]}],
            "rows": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            "predict": {"continuous": [[1.5]], "categorical": [[1]], "rows": [13]}});
        for _ in 0..1 + (random.next() * 3.0) as usize {
            // Down to a list or a value at random.
            let mut at = &mut input;
            loop {
                let size = at.as_array().map_or_else(|| at.as_object().map_or(0, serde_json::Map::len), Vec::len);
                let pick = (random.next() * size as f64) as usize;
                if size == 0 || (at.is_array() && random.next() < 0.1) {
                    break;
                }
                at = if at.is_array() { &mut at[pick] } else { at.as_object_mut().unwrap().values_mut().nth(pick).unwrap() };
            }
            let mut one = |values: &[Value]| values[(random.next() * values.len() as f64) as usize].clone();
            if at.is_u64() {
                *at = one(&[json!(0), json!(1), json!(2), json!(3), json!(7), json!(97)]);
            } else if at.is_f64() {
                *at = one(&[json!(0.0), json!(-1.5), json!(0.5), json!(1e308), json!(5e-324), json!(1e-300), json!(1e9), json!(4.0)]);
            } else if let Some(list) = at.as_array_mut() {
                let more = list.last().cloned();
                match one(&[json!(0), json!(1), json!(2)]).as_u64() {
                    Some(0) => {
                        list.pop();
                    }
                    Some(1) => list.extend(more),
                    _ => list.clear(),
                }
            }
        }
        let kind = if round % 2 == 0 { "ordinal" } else { "nominal" };
        answered[usize::from(fitted(kind, &input).is_ok())] += 1;
    }
    assert!(answered[0] > 500 && answered[1] > 500, "{answered:?}");
}

/// A large worksheet and many categories take seconds in the tests' unoptimized build.
#[test]
fn large_data_are_fitted() {
    let mut random = create_random(5);
    let n = 4_000;
    let x: Vec<f64> = (0..n).map(|_| random.next()).collect();
    let z: Vec<f64> = (0..n).map(|_| random.next()).collect();
    for (kind, k) in [("ordinal", 20), ("nominal", 5)] {
        let y: Vec<usize> = x.iter().map(|v| ((0.2 * v + 0.8 * random.next()) * k as f64) as usize).collect();
        let out = fitted(kind, &json!({"y": y, "categories": k, "continuous": [x, z], "terms": [[0], [1]]})).unwrap();
        assert!(out["terms"][0]["waldP"].as_f64().unwrap() < 1e-6);
    }
}
