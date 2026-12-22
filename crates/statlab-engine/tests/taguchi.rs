//! Analyze Taguchi design (P7h): the Learn article's crimped terminals (an L9 with three wire
//! lots, larger is better) to the digits it prints, and the reference cases of
//! scripts/references/taguchi.py (mpmath at 50 digits) in src/analyses/references/taguchi.json.

use serde_json::{Value, json};
use statlab_engine::taguchi::{TaguchiInput, analyze_taguchi};

fn l9_factors() -> Value {
    let l9 = [[0, 0, 0, 0], [0, 1, 1, 1], [0, 2, 2, 2], [1, 0, 1, 2], [1, 1, 2, 0], [1, 2, 0, 1], [2, 0, 2, 1], [2, 1, 0, 2], [2, 2, 1, 0]];
    json!((0..4).map(|j| json!({ "levels": 3, "of": l9.iter().map(|run| run[j]).collect::<Vec<_>>() })).collect::<Vec<_>>())
}

fn crimps() -> TaguchiInput {
    let lots = [
        [101.0, 112.0, 119.0],
        [110.0, 113.0, 118.0],
        [103.0, 111.0, 120.0],
        [112.0, 122.0, 131.0],
        [119.0, 124.0, 132.0],
        [119.0, 128.0, 134.0],
        [111.0, 123.0, 132.0],
        [124.0, 128.0, 134.0],
        [120.0, 129.0, 135.0],
    ];
    let responses: Vec<Vec<f64>> = (0..3).map(|j| lots.iter().map(|run| run[j]).collect()).collect();
    serde_json::from_value(json!({ "responses": responses, "factors": l9_factors(), "signal": "larger" })).unwrap()
}

fn round(x: f64, places: i32) -> f64 {
    let scale = 10f64.powi(places);
    (x * scale).round() / scale
}

#[test]
fn the_crimped_terminals_as_the_article_prints_them() {
    let out = analyze_taguchi(&crimps()).unwrap();
    assert_eq!(out.n, 9);
    let sn: Vec<f64> = out.runs.iter().map(|run| round(run.sn.unwrap(), 2)).collect();
    assert_eq!(sn, [40.82, 41.10, 40.88, 41.65, 41.91, 42.04, 41.66, 42.18, 42.11]);
    let means: Vec<f64> = out.runs.iter().map(|run| round(run.mean, 1)).collect();
    assert_eq!(means, [110.7, 113.7, 111.3, 121.7, 125.0, 127.0, 122.0, 128.7, 128.0]);
    let table = &out.characteristics[0];
    assert_eq!(table.kind, "sn");
    assert_eq!(round(table.grand, 2), 41.60);
    let levels: Vec<Vec<f64>> = table.levels.iter().map(|means| means.iter().map(|m| round(m.unwrap(), 2)).collect()).collect();
    assert_eq!(levels, [[40.93, 41.87, 41.98], [41.38, 41.73, 41.68], [41.68, 41.62, 41.49], [41.62, 41.60, 41.57]]);
    let delta: Vec<f64> = table.delta.iter().map(|d| round(d.unwrap(), 2)).collect();
    assert_eq!(delta, [1.05, 0.35, 0.19, 0.05]);
    assert_eq!(table.rank, [Some(1), Some(2), Some(3), Some(4)]);
    // The best levels: crimp height 3, strip length 2, press speed 1, anvil 1.
    assert_eq!(out.best.as_deref(), Some(&[2, 1, 0, 0][..]));
    // An L9 filled by four factors leaves no error: the model fits each run exactly, and its
    // prediction is the overall mean plus each factor's gain.
    let model = table.model.as_ref().unwrap();
    assert_eq!(model.df_error, 0);
    assert_eq!(model.s, None);
    let gains: f64 = (0..4).map(|f| table.levels[f][out.best.as_ref().unwrap()[f]].unwrap() - table.grand).sum();
    assert!((table.prediction.unwrap() - (table.grand + gains)).abs() < 1e-12);
    // Strip length's spread across wire lots by level: 9.7, 5.2 and 7.9 N.
    let sd = out.characteristics.iter().find(|c| c.kind == "sd").unwrap();
    let by_strip: Vec<f64> = sd.levels[1].iter().map(|m| round(m.unwrap(), 1)).collect();
    assert_eq!(by_strip, [9.7, 5.2, 7.9]);
}

#[test]
fn nominal_ratios_and_refusals() {
    let mut input = crimps();
    input.signal = serde_json::from_value(json!("nominal")).unwrap();
    let out = analyze_taguchi(&input).unwrap();
    let run = &out.runs[0];
    let expected = 10.0 * (run.mean * run.mean / (run.sd.unwrap() * run.sd.unwrap())).log10();
    assert!((run.sn.unwrap() - expected).abs() < 1e-12);
    input.signal = serde_json::from_value(json!("nominalSd")).unwrap();
    let out = analyze_taguchi(&input).unwrap();
    assert!((out.runs[0].sn.unwrap() + 20.0 * out.runs[0].sd.unwrap().log10()).abs() < 1e-12);
    // One response column gives no spread.
    input.responses.truncate(1);
    assert!(analyze_taguchi(&input).unwrap_err().to_string().contains("two response columns"));
    input.signal = serde_json::from_value(json!("smaller")).unwrap();
    let out = analyze_taguchi(&input).unwrap();
    assert!((out.runs[0].sn.unwrap() + 20.0 * 101f64.log10()).abs() < 1e-12);
    assert!(out.characteristics.iter().all(|c| c.kind != "sd"));
}

#[test]
fn a_zero_has_no_larger_is_better_ratio() {
    let mut input = crimps();
    input.responses[0][2] = Some(0.0);
    let out = analyze_taguchi(&input).unwrap();
    assert_eq!(out.runs[2].sn, None);
    assert_eq!(out.characteristics[0].n, 8);
    assert_eq!(out.characteristics[1].n, 9);
}

#[test]
fn far_values_keep_their_digits() {
    let base = analyze_taguchi(&crimps()).unwrap();
    for scale in [1e-150, 1e150] {
        let mut input = crimps();
        for column in &mut input.responses {
            for v in column.iter_mut() {
                *v = v.map(|v| v * scale);
            }
        }
        let out = analyze_taguchi(&input).unwrap();
        for (a, b) in out.runs.iter().zip(&base.runs) {
            // Scaling every value by c moves the larger-is-better ratio by 20 log₁₀(c).
            let moved = b.sn.unwrap() + 20.0 * scale.log10();
            assert!((a.sn.unwrap() - moved).abs() < 1e-11 * moved.abs().max(1.0), "{} {}", a.sn.unwrap(), moved);
            assert!((a.mean / (b.mean * scale) - 1.0).abs() < 1e-14);
        }
    }
}

/// Keys whose values have no units.
const PURE: [&str; 6] = ["t", "f", "p", "rSquared", "rSquaredAdj", "alpha"];

/// The engine against the reference within 1e-10 of each value, or, for values near 0, within
/// 1e-12 of the characteristic's largest value; for sums of squares, within 1e-11 of its spread
/// squared, or 1e-12 of its largest value times its spread: a run's ratio, near 180 dB for
/// values near a billion, is known only to its last place, so the sums of squares of ratios that
/// differ by 1e-7 keep only about 7 digits of the exact ones.
fn agree(rust: &Value, reference: &Value, path: &str, scale: (f64, f64), key: &str) {
    match (rust, reference) {
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            let floor = if ["seqSs", "ss", "ms"].contains(&key) {
                1e-11 * scale.1 * scale.1 + 1e-12 * scale.0 * scale.1
            } else if PURE.contains(&key) {
                1e-12
            } else {
                1e-12 * scale.0
            };
            assert!((a - b).abs() <= 1e-10 * b.abs() + floor, "{path}: Rust {a}, reference {b}");
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                agree(a, b, &format!("{path}[{i}]"), scale, key);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            for (k, b) in b {
                let a = a.get(k).unwrap_or(&Value::Null);
                agree(a, b, &format!("{path}.{k}"), scale, k);
            }
        }
        _ => assert_eq!(rust, reference, "{path}"),
    }
}

#[test]
fn reproduces_the_reference_cases() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/taguchi.json");
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 20);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let out = statlab_engine::run("stat.doe.taguchi.analyze", &case["input"].to_string()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let out: Value = serde_json::from_str(&out).unwrap();
        let expected = &case["output"];
        for key in ["N", "missing", "responses", "signal", "best"] {
            assert_eq!(out[key], expected[key], "{name}: {key}");
        }
        // Each run's ratio and mean, on the scale of the largest of each.
        let runs = expected["runs"].as_array().unwrap();
        for kind in ["sn", "mean", "sd"] {
            let values: Vec<f64> = runs.iter().filter_map(|run| run[kind].as_f64()).collect();
            let largest = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            for (i, (a, b)) in out["runs"].as_array().unwrap().iter().zip(runs).enumerate() {
                agree(&a[kind], &b[kind], &format!("{name}: runs[{i}].{kind}"), (largest, largest), kind);
            }
        }
        let characteristics = expected["characteristics"].as_array().unwrap();
        assert_eq!(out["characteristics"].as_array().unwrap().len(), characteristics.len(), "{name}");
        for (a, b) in out["characteristics"].as_array().unwrap().iter().zip(characteristics) {
            let kind = b["kind"].as_str().unwrap();
            let values: Vec<f64> = runs.iter().filter_map(|run| run[kind].as_f64()).collect();
            let largest = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let grand = b["grand"].as_f64().unwrap();
            let spread = values.iter().fold(0.0f64, |m, v| m.max((v - grand).abs())) * (values.len() as f64).sqrt();
            agree(a, b, &format!("{name}: {kind}"), (largest, spread), "");
        }
    }
}

/// The models of the means are fitted to each run's exact mean, so values a billion off keep the
/// sums of squares that the same values less a billion give (the gate review found about 8 digits
/// when the rounded means were fitted).
#[test]
fn means_a_billion_off_keep_their_sums_of_squares() {
    let mut near = crimps();
    let mut far = crimps();
    for (j, (a, b)) in near.responses.iter_mut().zip(far.responses.iter_mut()).enumerate() {
        for (i, (x, y)) in a.iter_mut().zip(b.iter_mut()).enumerate() {
            // Small values a billion off, whose difference from a billion is exact.
            let small = x.unwrap() * 1e-3 + 0.000123 * ((i * 3 + j) % 7) as f64;
            let big = 1e9 + small;
            *x = Some(big - 1e9);
            *y = Some(big);
        }
    }
    let ss = |input: &TaguchiInput| -> Vec<f64> {
        let out = serde_json::to_value(analyze_taguchi(input).unwrap()).unwrap();
        let mean = out["characteristics"].as_array().unwrap().iter().find(|c| c["kind"] == "mean").unwrap().clone();
        mean["model"]["anova"].as_array().unwrap().iter().map(|row| row["ss"].as_f64().unwrap()).collect()
    };
    let (a, b) = (ss(&near), ss(&far));
    for (x, y) in a.iter().zip(&b) {
        assert!((x - y).abs() <= 1e-11 * a.last().unwrap(), "{a:?} against {b:?}");
    }
}
