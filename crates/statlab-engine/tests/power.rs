//! Power and sample size against the reference values of scripts/references/powerSampleSize.py
//! (mpmath to 30 digits, checked there against Cohen's tables and SciPy), to 12 significant
//! digits: sizes exactly, effects and powers to 1e-12 of their value; and the noncentral t and F
//! distributions behind them.

use serde_json::{Value, json};

fn references() -> Value {
    let path = format!("{}/../../src/analyses/references/power-sample-size.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn run(command: &str, input: &Value) -> Value {
    let output = statlab_engine::run(&format!("stat.power.{command}"), &input.to_string()).unwrap();
    serde_json::from_str(&output).unwrap()
}

fn refuses(command: &str, input: Value) -> String {
    statlab_engine::run(&format!("stat.power.{command}"), &input.to_string()).unwrap_err().to_string()
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    if expected == 0.0 { actual.abs() < 1e-300 } else { (actual - expected).abs() <= tolerance * expected.abs() }
}

#[test]
fn every_reference_case_agrees_to_12_digits() {
    let references = references();
    for case in references["cases"].as_array().unwrap() {
        let label = case["label"].as_str().unwrap();
        let output = run(case["command"].as_str().unwrap(), &case["input"]);
        let (rows, expected) = (output["rows"].as_array().unwrap(), case["rows"].as_array().unwrap());
        assert_eq!(rows.len(), expected.len(), "{label}");
        for (index, (row, want)) in rows.iter().zip(expected).enumerate() {
            for key in ["size", "target"] {
                assert_eq!(row[key].as_f64(), want[key].as_f64(), "{label}[{index}].{key}");
            }
            for key in ["effect", "power"] {
                match (row[key].as_f64(), want[key].as_f64()) {
                    (Some(a), Some(e)) => assert!(close(a, e, 1e-12), "{label}[{index}].{key}: {a} against {e}"),
                    (a, e) => assert_eq!(a, e, "{label}[{index}].{key}"),
                }
            }
        }
    }
}

#[test]
fn reproduces_cohens_sample_sizes() {
    // Cohen (1988), Table 2.4.1: d = 0.5 at α = 0.05 two-sided and power 0.8 needs 64 a group.
    let output =
        run("two-t", &json!({"sizes": [], "effects": [0.5], "powers": [0.8], "sigma": 1, "alternative": "not-equal", "alpha": 0.05}));
    assert_eq!(output["solve"], "size");
    assert_eq!(output["rows"][0]["size"], 64.0);
    // Table 8.4.4: f = 0.25 with three groups needs 53 a group (Cohen prints 52, from his
    // approximation; the exact noncentral F gives power 0.7965 at 52 and 0.8035 at 53).
    let largest = 0.25 * 6f64.sqrt();
    let output = run("one-way", &json!({"sizes": [], "effects": [largest], "powers": [0.8], "levels": 3, "sigma": 1, "alpha": 0.05}));
    assert_eq!(output["rows"][0]["size"], 53.0);
}

#[test]
fn draws_a_curve_for_each_size_with_the_far_end_exact() {
    let output =
        run("two-t", &json!({"sizes": [10, 20], "effects": [], "powers": [0.8], "sigma": 1, "alternative": "less", "alpha": 0.05}));
    let curves = output["curves"].as_array().unwrap();
    assert_eq!(curves.len(), 2);
    for curve in curves {
        let effects = curve["effects"].as_array().unwrap();
        assert_eq!(effects.len(), 101);
        assert_eq!(effects[100], 0.0);
        // At no difference the power is α, on one side.
        assert!(close(curve["powers"][100].as_f64().unwrap(), 0.05, 1e-12));
    }
}

#[test]
fn refuses_what_it_cannot_work_out() {
    let base = || json!({"sizes": [10], "effects": [1], "powers": [], "sigma": 1, "alternative": "not-equal", "alpha": 0.05});
    let mut three = base();
    three["powers"] = json!([0.8]);
    assert_eq!(refuses("one-t", three), "Give values for two of sample sizes, effects and power values, and leave the third empty.");
    let mut small = base();
    small["sizes"] = json!([1]);
    assert_eq!(refuses("one-t", small), "Each sample size must be a whole number from 2 to 1,000,000,000.");
    let mut sigma = base();
    sigma["sigma"] = json!(0);
    assert_eq!(refuses("one-z", sigma), "The standard deviation must be above 0.");
    let mut alpha = base();
    alpha["alpha"] = json!(1);
    assert_eq!(refuses("one-z", alpha), "The significance level must be between 0 and 1.");
    let levels = json!({"sizes": [10], "effects": [1], "powers": [], "levels": 1, "sigma": 1, "alpha": 0.05});
    assert_eq!(refuses("one-way", levels), "The number of levels must be a whole number from 2 to 1000.");
}

#[test]
fn the_noncentral_t_and_f_agree_with_mpmath() {
    let references = references();
    for case in references["distributions"]["nct"].as_array().unwrap() {
        let (t, nu, lambda) = (case["t"].as_f64().unwrap(), case["nu"].as_f64().unwrap(), case["lambda"].as_f64().unwrap());
        let (sf, cdf) = (statlab_core::noncentral::nct_sf(t, nu, lambda), statlab_core::noncentral::nct_cdf(t, nu, lambda));
        assert!(close(sf, case["sf"].as_f64().unwrap(), 1e-12), "nct sf {case}: {sf}");
        assert!(close(cdf, case["cdf"].as_f64().unwrap(), 1e-12), "nct cdf {case}: {cdf}");
    }
    for case in references["distributions"]["ncf"].as_array().unwrap() {
        let at = |key: &str| case[key].as_f64().unwrap();
        let sf = statlab_core::noncentral::ncf_sf(at("f"), at("d1"), at("d2"), at("lambda"));
        assert!(close(sf, at("sf"), 1e-12), "ncf sf {case}: {sf}");
    }
}

/// The powers of one setting at each size and effect, as the Learn articles print them, to three
/// decimals.
fn powers(command: &str, mut input: Value, sizes: &[f64], effects: &[f64]) -> Vec<f64> {
    input["sizes"] = json!(sizes);
    input["effects"] = json!(effects);
    input["powers"] = json!([]);
    let output = run(command, &input);
    output["rows"].as_array().unwrap().iter().map(|row| (row["power"].as_f64().unwrap() * 1000.0).round() / 1000.0).collect()
}

/// The size and actual power for a target, as the Learn articles print them.
fn size_for(command: &str, mut input: Value, effect: f64, target: f64) -> (f64, f64) {
    input["sizes"] = json!([]);
    input["effects"] = json!([effect]);
    input["powers"] = json!([target]);
    let row = &run(command, &input)["rows"][0];
    (row["size"].as_f64().unwrap(), (row["power"].as_f64().unwrap() * 1000.0).round() / 1000.0)
}

#[test]
fn gives_the_learn_articles_worked_examples_to_the_digits_they_print() {
    let two = |sigma: f64| json!({"sigma": sigma, "alternative": "not-equal", "alpha": 0.05});
    // 1-sample Z: a filler at σ = 1.2 g, a 1.0 g shift.
    assert_eq!(size_for("one-z", two(1.2), 1.0, 0.9), (16.0, 0.915));
    assert_eq!(powers("one-z", two(1.2), &[15.0], &[1.0]), [0.898]);
    assert_eq!(size_for("one-z", json!({"sigma": 1.2, "alternative": "less", "alpha": 0.05}), -1.0, 0.9), (13.0, 0.913));
    assert_eq!(
        powers("one-z", two(1.2), &[8.0], &[0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0]),
        [0.091, 0.218, 0.424, 0.654, 0.838, 0.942, 0.985, 0.997]
    );
    // 1-sample t: coating thickness, σ = 2.5 µm, 2.0 µm off.
    assert_eq!(powers("one-t", two(2.5), &[13.0, 14.0, 15.0], &[2.0]), [0.754, 0.79, 0.821]);
    assert_eq!(powers("one-t", two(2.5), &[5.0, 10.0, 20.0, 25.0, 30.0], &[1.5]), [0.181, 0.396, 0.721, 0.821, 0.888]);
    // 2-sample t: two mills' tensile strength, σ = 4 MPa, 3 MPa apart.
    assert_eq!(size_for("two-t", two(4.0), 3.0, 0.9), (39.0, 0.905));
    assert_eq!(powers("two-t", two(4.0), &[38.0], &[3.0]), [0.897]);
    assert_eq!(powers("two-t", two(4.0), &[20.0], &[1.0, 2.0, 3.0, 4.0, 5.0]), [0.12, 0.338, 0.637, 0.869, 0.971]);
    // Paired t: two bore gauges, σ_d = 0.8 µm, a 0.6 µm bias; unpaired, σ = 1.5 µm.
    assert_eq!(powers("paired-t", two(0.8), &[14.0, 15.0, 16.0], &[0.6]), [0.737, 0.771, 0.801]);
    assert_eq!(size_for("two-t", two(1.5), 0.6, 0.8), (100.0, 0.804));
    assert_eq!(powers("paired-t", two(0.8), &[5.0, 10.0, 16.0, 20.0, 30.0], &[0.8]), [0.401, 0.803, 0.962, 0.989, 1.0]);
    // 1 proportion: a drop from 5% to 2% defective, by the normal approximation the article
    // draws as its smooth curve (its exact binomial sawtooth is the article's own).
    let one_p = json!({"hypothesized": 0.05, "alternative": "less", "alpha": 0.05});
    assert_eq!(size_for("one-proportion", one_p.clone(), 0.02, 0.8), (253.0, 0.802));
    assert_eq!(powers("one-proportion", one_p, &[200.0, 250.0, 255.0, 300.0], &[0.02]), [0.681, 0.796, 0.805, 0.875]);
    // 2 proportions: scrap from 6% to 3% (or 4%).
    let two_p = json!({"hypothesized": 0.06, "alternative": "not-equal", "alpha": 0.05});
    assert_eq!(size_for("two-proportions", two_p.clone(), 0.03, 0.8).0, 749.0);
    assert_eq!(size_for("two-proportions", two_p.clone(), 0.04, 0.8).0, 1863.0);
    assert_eq!(powers("two-proportions", two_p, &[100.0, 500.0, 1000.0, 1200.0], &[0.04]), [0.099, 0.306, 0.537, 0.613]);
    // 1 variance: a fixture to cut σ by 30%, one-sided; two-sided needs 46.
    let less = json!({"scale": "stdev", "alternative": "less", "alpha": 0.05});
    assert_eq!(powers("one-variance", less.clone(), &[35.0, 36.0, 37.0], &[0.7]), [0.887, 0.896, 0.905]);
    assert_eq!(size_for("one-variance", json!({"scale": "stdev", "alternative": "not-equal", "alpha": 0.05}), 0.7, 0.9).0, 46.0);
    assert_eq!(powers("one-variance", less, &[37.0], &[0.9, 0.8, 0.7, 0.6]), [0.2, 0.548, 0.905, 0.998]);
    // 2 variances: two molding machines, a ratio of 1.5 by the F test.
    let f = |alternative: &str| json!({"scale": "stdev", "method": "f", "alternative": alternative, "alpha": 0.05});
    assert_eq!(powers("two-variances", f("not-equal"), &[49.0, 50.0], &[1.5]), [0.794, 0.802]);
    assert_eq!(size_for("two-variances", f("greater"), 1.5, 0.8).0, 40.0);
    assert_eq!(size_for("two-variances", f("not-equal"), 1.25, 0.8).0, 160.0);
    assert_eq!(powers("two-variances", f("not-equal"), &[10.0], &[1.25, 1.5, 1.75, 2.0, 2.5]), [0.093, 0.201, 0.346, 0.496, 0.739]);
    // One-way ANOVA: four cavities, σ = 0.04 mm, the largest difference 0.06 mm.
    let anova = json!({"levels": 4, "sigma": 0.04, "alpha": 0.05});
    assert_eq!(powers("one-way", anova.clone(), &[10.0, 11.0], &[0.06]), [0.765, 0.812]);
    assert_eq!(powers("one-way", anova, &[4.0, 8.0, 12.0, 16.0, 20.0, 24.0], &[0.04]), [0.151, 0.316, 0.479, 0.623, 0.737, 0.823]);
}
