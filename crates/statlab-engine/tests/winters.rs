//! Winters' method (P9), held to scripts/references/winters.py (mpmath at 40 digits): the Learn
//! article's compressor shipments, the e-Handbook's quarterly sales (section 6.4.3.6), the coffee
//! roastery of Help › Examples, seeded random series and the edges; the optimal weights to SciPy's
//! L-BFGS-B, more loosely, since both sides solve by iteration.

use serde_json::{Value, json};
use statlab_engine::winters::{WintersInput, winters};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/winters.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

/// The largest difference between what the engine gives and what the reference expects, relative
/// to the larger of the expected value and `floor` (`largest`, the values' size, for a residual),
/// over every value the reference gives.
fn worst(path: &str, got: &Value, expected: &Value, floor: f64, largest: f64, additive: bool, out: &mut (f64, String)) {
    match expected {
        Value::Object(map) => {
            for (key, value) in map {
                worst(&format!("{path}.{key}"), &got[key.as_str()], value, floor, largest, additive, out);
            }
        }
        Value::Array(items) => {
            if got.as_array().map(Vec::len) != Some(items.len()) {
                *out = (f64::INFINITY, format!("{path}: {} items against {}", got.as_array().map_or(0, Vec::len), items.len()));
                return;
            }
            for (i, item) in items.iter().enumerate() {
                worst(&format!("{path}[{i}]"), &got[i], item, floor, largest, additive, out);
            }
        }
        Value::Number(number) => {
            let want = number.as_f64().unwrap();
            let Some(have) = got.as_f64() else {
                *out = (f64::INFINITY, format!("{path}: missing, expected {want}"));
                return;
            };
            // A residual, a trend and an additive seasonal component are differences of numbers the
            // size of the values, so they are held to the values' size.
            // (A multiplicative seasonal component is a ratio near 1, held to its own size.)
            let differences: &[&str] = if additive { &["residuals", "trend", "seasonal"] } else { &["residuals", "trend"] };
            let floor = if differences.iter().any(|key| path.contains(key)) { floor.max(largest) } else { floor };
            let gap = (have - want).abs() / want.abs().max(floor).max(1e-300);
            if gap > out.0 {
                *out = (gap, format!("{path}: {have} against {want}"));
            }
        }
        Value::Null if !got.is_null() => *out = (f64::INFINITY, format!("{path}: {got} where the reference has none")),
        _ => {}
    }
}

fn run(input: &Value) -> Value {
    let input: WintersInput = serde_json::from_value(input.clone()).unwrap();
    winters(&input).unwrap()
}

/// The largest absolute value in the case's series.
fn largest(case: &Value) -> f64 {
    case["input"]["values"].as_array().unwrap().iter().filter_map(Value::as_f64).fold(0.0, |m, v| m.max(v.abs()))
}

#[test]
fn matches_the_reference_cases() {
    let cases = cases();
    assert!(cases.len() >= 30);
    for case in cases.iter().filter(|case| case["optimize"] != json!(true)) {
        let name = case["name"].as_str().unwrap();
        let got = run(&case["input"]);
        // A number near 0 is held to the size of the values. A billion off, the multiplicative
        // model, which cannot be shifted, divides by seasonal indices within 1e-7 of 1 each period,
        // and keeps about 8 digits of its errors: as many as doubles allow.
        let size = largest(case);
        let (floor, tolerance) = if name.contains("billion off, multiplicative") { (size * 1e-6, 1e-7) } else { (size * 1e-12, 1e-12) };
        let mut out = (0.0, String::new());
        worst("", &got, &case["output"], floor, size, case["input"]["model"] == json!("additive"), &mut out);
        assert!(out.0 < tolerance, "{name}: {}", out.1);
    }
}

#[test]
fn finds_the_optimal_weights() {
    let cases = cases();
    let optimized: Vec<&Value> = cases.iter().filter(|case| case["optimize"] == json!(true)).collect();
    assert!(optimized.len() >= 4);
    for case in optimized {
        let name = case["name"].as_str().unwrap();
        let mut input = case["input"].clone();
        input["optimize"] = json!(true);
        let got = run(&input);
        let want = &case["output"];
        for key in ["level", "trend", "seasonal"] {
            let (have, expected) = (got["weights"][key].as_f64().unwrap(), want["weights"][key].as_f64().unwrap());
            assert!((have - expected).abs() < 1e-5, "{name}: the {key} weight {have} against {expected}");
        }
        // The sum of squares is flat at its least: the engine's is the reference's to 10 digits, or less.
        let (have, expected) = (got["accuracy"]["msd"].as_f64().unwrap(), want["accuracy"]["msd"].as_f64().unwrap());
        assert!(have <= expected * (1.0 + 1e-10), "{name}: MSD {have} against {expected}");
        assert!((have - expected).abs() <= 1e-9 * expected, "{name}: MSD {have} against {expected}");
    }
}

#[test]
fn works_in_units_of_a_power_of_two() {
    // The same series scaled by 2^±600 gives the same results scaled, digit for digit.
    let values = [438.0, 592.0, 687.0, 351.0, 506.0, 684.0, 751.0, 428.0, 522.0, 699.0, 850.0, 446.0];
    for model in ["multiplicative", "additive"] {
        let base = run(&json!({ "values": values, "length": 4, "model": model, "forecasts": 4 }));
        for k in [-600, 600] {
            let scale = 2f64.powi(k);
            let scaled: Vec<f64> = values.iter().map(|v| v * scale).collect();
            let got = run(&json!({ "values": scaled, "length": 4, "model": model, "forecasts": 4 }));
            for key in ["level", "fits", "residuals"] {
                for (a, b) in got[key].as_array().unwrap().iter().zip(base[key].as_array().unwrap()) {
                    assert_eq!(a.as_f64().unwrap(), b.as_f64().unwrap() * scale, "{model} {key} at 2^{k}");
                }
            }
            assert_eq!(got["accuracy"]["mape"], base["accuracy"]["mape"]);
            assert_eq!(got["forecasts"][3]["upper"].as_f64().unwrap(), base["forecasts"][3]["upper"].as_f64().unwrap() * scale);
        }
    }
}

#[test]
fn runs_as_a_command() {
    let text = statlab_engine::run("stat.time-series.winters", r#"{"values": [1, 2, 3, 2, 2, 3, 4, 3], "length": 4, "model": "additive"}"#)
        .unwrap();
    let out: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(out["n"], 8);
    assert!(statlab_engine::COMMANDS.contains(&"stat.time-series.winters"));
}

#[test]
fn refuses_what_it_cannot_work_with() {
    let refuse = |input: Value, words: &str| {
        let input: WintersInput = serde_json::from_value(input).unwrap();
        let message = winters(&input).unwrap_err().to_string();
        assert!(message.contains(words), "{message}");
    };
    let base = |extra: Value| {
        let mut v = json!({ "values": [10, 14, 9, 12, 17, 11, 13, 19], "length": 4 });
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    refuse(base(json!({ "model": "both" })), "multiplicative or additive");
    refuse(base(json!({ "length": 1 })), "2 or more");
    refuse(base(json!({ "level": 1.5 })), "between 0 and 1");
    refuse(base(json!({ "seasonal": -0.1 })), "between 0 and 1");
    refuse(base(json!({ "confidence": 1.0 })), "between 0 and 100%");
    refuse(base(json!({ "forecasts": 10_001 })), "at most 10000 forecasts");
    refuse(base(json!({ "values": [10, null, 9, 12, 17, 11, 13, 19] })), "row 2 is empty");
    refuse(base(json!({ "values": [10, 14, 9, 12, 17, 11, 13] })), "two full seasons: 8 values");
    refuse(base(json!({ "values": [10, 14, 9, 0, 17, 11, 13, 19] })), "row 4 is not");
    refuse(base(json!({ "origin": 9 })), "from 1 to 8");
    refuse(base(json!({ "origin": 0 })), "from 1 to 8");
    refuse(base(json!({ "values": [400, 300, 200, 100, 1, 1, 1, 1] })), "falls to 0 or below");
    // Empty cells after the last value are left off, and an additive model takes 0 and below.
    let out = run(&base(json!({ "values": [10, 14, 9, 12, 17, 11, 13, 19, null, null], "model": "additive" })));
    assert_eq!(out["n"], 8);
    let out = run(&base(json!({ "values": [0, -4, 9, 12, 17, -11, 13, 19], "model": "additive" })));
    assert!(out["accuracy"]["mape"].as_f64().is_some());
}

/// The Learn article's compressor shipments (content/learn/*/winters-method.md), to every digit it
/// prints.
#[test]
fn reproduces_the_learn_article() {
    let shipments = json!([438, 592, 687, 351, 506, 684, 751, 428, 522, 699, 850, 446, 551, 747, 898, 483, 610, 806, 951, 502]);
    let at = |x: &Value, digits: i32| {
        let scale = 10f64.powi(digits);
        (x.as_f64().unwrap() * scale).round() / scale
    };
    let out = run(&json!({ "values": shipments, "length": 4, "model": "multiplicative", "forecasts": 4 }));
    assert_eq!((at(&out["initial"]["level"], 1), at(&out["initial"]["trend"], 1)), (558.5, -16.6));
    let indices: Vec<f64> = out["initial"]["seasonal"].as_array().unwrap().iter().map(|s| at(s, 4)).collect();
    assert_eq!(indices, [0.8631, 1.1390, 1.3098, 0.6876]);
    // The first update.
    assert_eq!(at(&out["fits"][0], 1), 467.7);
    assert_eq!(at(&out["level"][0], 2), 535.01);
    assert_eq!(at(&out["trend"][0], 2), -17.98);
    assert_eq!(at(&out["seasonal"][0], 4), 0.8542);
    let fits: Vec<f64> = out["fits"].as_array().unwrap().iter().map(|f| at(f, 1)).collect();
    assert_eq!(
        fits,
        [
            467.7, 588.9, 654.5, 335.4, 406.9, 556.6, 665.0, 355.0, 472.7, 645.3, 754.2, 415.2, 538.7, 729.4, 855.4, 462.6, 594.4, 808.7,
            949.8, 508.9
        ]
    );
    let acc = &out["accuracy"];
    assert_eq!((at(&acc["mape"], 2), at(&acc["mad"], 2), at(&acc["msd"], 1)), (6.82, 40.77, 2970.9));
    assert_eq!((at(&out["final"]["level"], 2), at(&out["final"]["trend"], 2)), (697.18, 12.34));
    let last: Vec<f64> = out["final"]["seasonal"].as_array().unwrap().iter().map(|s| at(s, 4)).collect();
    assert_eq!(last, [0.9075, 1.1993, 1.3845, 0.7263]);
    assert_eq!(at(&out["deltaW"], 2), 40.79);
    let forecasts: Vec<[f64; 3]> =
        out["forecasts"].as_array().unwrap().iter().map(|f| [at(&f["forecast"], 1), at(&f["lower"], 1), at(&f["upper"], 1)]).collect();
    assert_eq!(forecasts, [[643.9, 543.9, 743.8], [865.8, 763.7, 967.8], [1016.5, 912.3, 1120.8], [542.3, 435.6, 648.9]]);
    // The weights searched for, and the additive form's MAPE.
    let searched = run(&json!({ "values": shipments, "length": 4, "model": "multiplicative", "forecasts": 4, "optimize": true }));
    let w = &searched["weights"];
    assert_eq!((at(&w["level"], 3), at(&w["trend"], 3), at(&w["seasonal"], 3)), (0.818, 0.207, 0.0));
    assert_eq!(at(&searched["accuracy"]["msd"], 1), 794.6);
    let forecasts: Vec<f64> = searched["forecasts"].as_array().unwrap().iter().map(|f| at(&f["forecast"], 1)).collect();
    assert_eq!(forecasts, [639.7, 855.5, 996.8, 530.1]);
    let additive = run(&json!({ "values": shipments, "length": 4, "model": "additive" }));
    assert_eq!(at(&additive["accuracy"]["mape"], 2), 8.08);
}

/// The sum of squared one-step errors, worked out here on its own in the data's units: the
/// engine's starting values (from its output) and the recursions as Winters gives them.
fn independent_sse(ys: &[f64], p: usize, multiplicative: bool, initial: &Value, w: [f64; 3]) -> f64 {
    let (mut l, mut t) = (initial["level"].as_f64().unwrap(), initial["trend"].as_f64().unwrap());
    let mut s: Vec<f64> = initial["seasonal"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
    let mut total = 0.0;
    for (i, &y) in ys.iter().enumerate() {
        let si = s[i % p];
        let (fit, nl, ns);
        if multiplicative {
            fit = (l + t) * si;
            nl = w[0] * y / si + (1.0 - w[0]) * (l + t);
            ns = w[2] * y / nl + (1.0 - w[2]) * si;
        } else {
            fit = l + t + si;
            nl = w[0] * (y - si) + (1.0 - w[0]) * (l + t);
            ns = w[2] * (y - nl) + (1.0 - w[2]) * si;
        }
        t = w[1] * (nl - l) + (1.0 - w[1]) * t;
        l = nl;
        s[i % p] = ns;
        total += (y - fit) * (y - fit);
    }
    if total.is_finite() { total } else { f64::INFINITY }
}

/// Nelder and Mead's simplex on θ ∈ ℝ³ with each weight sin²θ, so every point of [0, 1]³ is
/// reachable with no bound to hold, from 24 seeded starts: a search that shares nothing with the
/// engine's.
fn independent_least(f: &dyn Fn([f64; 3]) -> f64, seed: u64) -> f64 {
    let map = |x: [f64; 3]| x.map(|t: f64| t.sin() * t.sin());
    let g = |x: [f64; 3]| f(map(x));
    let mut state = seed;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut best = f64::INFINITY;
    for _ in 0..24 {
        let x0 = [0, 1, 2].map(|_| next() * std::f64::consts::FRAC_PI_2);
        let mut simplex = vec![x0];
        for i in 0..3 {
            let mut x = x0;
            x[i] += 0.3;
            simplex.push(x);
        }
        let mut values: Vec<f64> = simplex.iter().map(|x| g(*x)).collect();
        for _ in 0..3000 {
            let mut order: Vec<usize> = (0..4).collect();
            order.sort_by(|&i, &j| values[i].total_cmp(&values[j]));
            simplex = order.iter().map(|&i| simplex[i]).collect();
            values = order.iter().map(|&i| values[i]).collect();
            let c = [0, 1, 2].map(|j| (simplex[0][j] + simplex[1][j] + simplex[2][j]) / 3.0);
            let at = |k: f64, x: [f64; 3]| [0, 1, 2].map(|j| c[j] + k * (x[j] - c[j]));
            let r = at(-1.0, simplex[3]);
            let fr = g(r);
            if fr < values[0] {
                let e = at(-2.0, simplex[3]);
                let fe = g(e);
                (simplex[3], values[3]) = if fe < fr { (e, fe) } else { (r, fr) };
            } else if fr < values[2] {
                (simplex[3], values[3]) = (r, fr);
            } else {
                let x = at(0.5, simplex[3]);
                let fx = g(x);
                if fx < values[3] {
                    (simplex[3], values[3]) = (x, fx);
                } else {
                    for i in 1..4 {
                        simplex[i] = [0, 1, 2].map(|j| simplex[0][j] + 0.5 * (simplex[i][j] - simplex[0][j]));
                        values[i] = g(simplex[i]);
                    }
                }
            }
        }
        best = best.min(values.iter().copied().fold(f64::INFINITY, f64::min));
    }
    best
}

/// The gate review's two series, where a simplex held inside the cube stopped on a face: the level's
/// weight at 0, where the trend's has no effect, and the trend's at 0 short of 1.
#[test]
fn finds_weights_a_held_simplex_missed() {
    let a = [
        113.9557, 109.0137, 112.5486, 114.3191, 114.2105, 109.8336, 115.5515, 115.0068, 118.3974, 110.7894, 122.5862, 115.1422, 117.7502,
        116.6165, 117.8906, 118.1997, 120.666, 110.7506, 120.5538, 119.228, 122.1132, 119.7242,
    ];
    let b = [
        87.7183, 134.264, 100.265, 123.1474, 75.6069, 91.6064, 88.7902, 119.6164, 98.2693, 124.3819, 91.2557, 138.105, 105.2808, 125.2414,
        80.9182, 95.2225, 89.1557, 126.1303, 103.7386, 126.4041, 98.3581, 145.0027, 114.4093, 138.618, 82.0809, 100.2339, 94.5129,
        133.3396, 106.8967, 136.3819, 101.3529, 148.0208, 115.8412, 141.6344, 87.1301,
    ];
    for (values, p, model, want, msd) in
        [(&a[..], 4, "additive", [0.00856, 1.0, 0.0], 3.7128), (&b[..], 10, "multiplicative", [0.00541, 1.0, 0.0], 91.2239 / 35.0)]
    {
        let out = run(&json!({ "values": values, "length": p, "model": model, "optimize": true }));
        let w = &out["weights"];
        let got = [w["level"].as_f64().unwrap(), w["trend"].as_f64().unwrap(), w["seasonal"].as_f64().unwrap()];
        for i in 0..3 {
            assert!((got[i] - want[i]).abs() < 5e-5, "{model}: {got:?} against {want:?}");
        }
        let have = out["accuracy"]["msd"].as_f64().unwrap();
        assert!(have < msd * (1.0 + 1e-4), "{model}: MSD {have} against {msd}");
    }
}

/// On seeded random series of both models and several seasonal lengths, no search of its own finds
/// a sum of squared errors below the engine's by more than rounding.
#[test]
fn no_search_beats_the_optimal_weights() {
    let mut state: u64 = 20261225;
    let mut uniform = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    for k in 0..40 {
        let p = [2, 3, 4, 5, 7, 10, 12, 4][k % 8];
        let multiplicative = k % 2 == 0;
        let n = p * (2 + (uniform() * 4.0) as usize) + (uniform() * p as f64) as usize;
        let pattern: Vec<f64> = (0..p).map(|_| 0.7 + 0.6 * uniform()).collect();
        let (base, slope, noise) = (50.0 + 100.0 * uniform(), 2.0 * uniform() - 0.6, 0.02 + 0.1 * uniform());
        let ys: Vec<f64> = (0..n)
            .map(|t| {
                let level = base + slope * t as f64;
                let e = noise * level * (uniform() + uniform() + uniform() - 1.5);
                let y = if multiplicative { level * pattern[t % p] + e } else { level + 20.0 * (pattern[t % p] - 1.0) + e };
                (y.abs().max(1.0) * 1e4).round() / 1e4
            })
            .collect();
        let model = if multiplicative { "multiplicative" } else { "additive" };
        let out = run(&json!({ "values": ys, "length": p, "model": model, "optimize": true }));
        let w = &out["weights"];
        let weights = [w["level"].as_f64().unwrap(), w["trend"].as_f64().unwrap(), w["seasonal"].as_f64().unwrap()];
        let f = |w: [f64; 3]| independent_sse(&ys, p, multiplicative, &out["initial"], w);
        let engine = f(weights);
        let other = independent_least(&f, k as u64 + 1);
        assert!(
            engine <= other * (1.0 + 1e-9) + 1e-12,
            "series {k} ({model}, p = {p}, n = {n}): {weights:?} gives {engine}, a search finds {other}"
        );
    }
}
