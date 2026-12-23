//! The P8b charts: Laney P′ and U′, Z-MR, I-MR-R/S and zone, held to the Learn articles' worked
//! examples and to the reference cases of scripts/references/specialCharts.py.

use serde_json::{Value, json};
use statlab_engine::run;

fn chart(command: &str, input: Value) -> Value {
    serde_json::from_str(&run(command, &input.to_string()).unwrap_or_else(|e| panic!("{command}: {e:?}"))).unwrap()
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn near(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: {a} against {b}");
}

fn panel<'a>(out: &'a Value, name: &str) -> &'a Value {
    out["panels"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap()
}

fn hits(p: &Value, test: u64) -> Vec<u64> {
    p["tests"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["test"] == test)
        .map_or(Vec::new(), |t| t["points"].as_array().unwrap().iter().map(|i| i.as_u64().unwrap()).collect())
}

fn beyond(p: &Value) -> Vec<usize> {
    let v = p["values"].as_array().unwrap();
    (0..v.len()).filter(|&i| v[i].is_number() && (f(&v[i]) > f(&p["upper"][i]) || f(&v[i]) < f(&p["lower"][i]))).collect()
}

#[test]
fn the_learn_articles_examples() {
    // Laney P′: abandoned calls on 20 weekdays.
    let calls = [1950, 3088, 3044, 1900, 3182, 3093, 2248, 1850, 2659, 1922, 3012, 1976, 2010, 2469, 2785, 2325, 2832, 1944, 2651, 2670];
    let abandoned = [99, 145, 189, 110, 194, 194, 144, 137, 175, 83, 203, 99, 144, 171, 302, 181, 128, 88, 176, 184];
    let out = chart(
        "stat.control-charts.attributes.laney-p",
        json!({ "chart": "laney-p", "counts": abandoned, "sizes": calls, "tests": [[1, 3]] }),
    );
    near(f(&out["rate"]), 3146.0 / 49610.0, 1e-15, "p̄");
    near(f(&out["averageMovingRange"]), 2.818, 0.0005, "MR̄_z");
    near(f(&out["sigmaZ"]), 2.497, 0.0005, "σ_z");
    let p = panel(&out, "p");
    near(f(&p["lower"][0]), 0.0221, 0.00005, "LCL₁");
    near(f(&p["upper"][0]), 0.1048, 0.00005, "UCL₁");
    near(f(&p["upper"][14]), 0.0980, 0.00005, "UCL₁₅");
    assert_eq!(beyond(p), vec![14]);
    assert_eq!(hits(p, 1), vec![14]);
    let z: Vec<f64> = out["zScores"].as_array().unwrap().iter().map(f).collect();
    near(z.iter().copied().fold(f64::INFINITY, f64::min), -3.98, 0.005, "smallest z");
    near(z.iter().copied().fold(f64::NEG_INFINITY, f64::max), 9.75, 0.005, "largest z");
    // Without day 15, p̄ = 0.0607 and σ_z = 2.00.
    let (mut c, mut a) = (calls.to_vec(), abandoned.to_vec());
    c.remove(14);
    a.remove(14);
    let out = chart("stat.control-charts.attributes.laney-p", json!({ "chart": "laney-p", "counts": a, "sizes": c }));
    near(f(&out["rate"]), 0.0607, 0.00005, "p̄ without day 15");
    near(f(&out["sigmaZ"]), 2.00, 0.005, "σ_z without day 15");

    // Laney U′: label defects per 1,000 bottles.
    let n = [61, 55, 55, 58, 44, 46, 43, 39, 49, 52, 62, 41, 62, 55, 49, 46, 55, 49, 44, 62];
    let defects = [144, 211, 173, 127, 135, 160, 140, 139, 161, 212, 222, 239, 142, 118, 129, 126, 188, 125, 125, 162];
    let out =
        chart("stat.control-charts.attributes.laney-u", json!({ "chart": "laney-u", "counts": defects, "sizes": n, "tests": [[1, 3]] }));
    near(f(&out["rate"]), 3178.0 / 1027.0, 1e-15, "ū");
    near(f(&out["averageMovingRange"]), 3.149, 0.0005, "MR̄_z");
    near(f(&out["sigmaZ"]), 2.79, 0.005, "σ_z");
    let u = panel(&out, "u");
    near(f(&u["lower"][0]), 1.21, 0.005, "LCL₁");
    near(f(&u["upper"][0]), 4.98, 0.005, "UCL₁");
    near(f(&u["upper"][11]), 5.39, 0.005, "UCL₁₂");
    assert_eq!(beyond(u), vec![11]);
    let (mut nn, mut dd) = (n.to_vec(), defects.to_vec());
    nn.remove(11);
    dd.remove(11);
    let out = chart("stat.control-charts.attributes.laney-u", json!({ "chart": "laney-u", "counts": dd, "sizes": nn }));
    near(f(&out["rate"]), 2.981, 0.0005, "ū without day 12");
    near(f(&out["sigmaZ"]), 2.21, 0.005, "σ_z without day 12");

    // Z-MR: fill volumes of three bottle sizes, with known means and standard deviations.
    let volumes = [
        1005.6, 1006.7, 1003.5, 1002.7, 1000.0, 1007.4, 252.0, 252.2, 251.2, 253.2, 252.9, 251.9, 251.4, 504.5, 503.8, 505.1, 504.1, 506.0,
        504.5, 1007.4, 1012.1, 1006.4, 1004.3, 1009.2,
    ];
    let sizes = ["1 L"; 6].into_iter().chain(["250 mL"; 7]).chain(["500 mL"; 6]).chain(["1 L"; 5]).collect::<Vec<_>>();
    let mu: Vec<f64> = sizes
        .iter()
        .map(|s| match *s {
            "1 L" => 1005.0,
            "250 mL" => 252.0,
            _ => 503.0,
        })
        .collect();
    let sd: Vec<f64> = sizes
        .iter()
        .map(|s| match *s {
            "1 L" => 2.5,
            "250 mL" => 1.0,
            _ => 1.6,
        })
        .collect();
    let tests: Vec<[u32; 2]> = vec![[1, 3], [2, 9], [3, 6], [4, 14], [5, 2], [6, 4], [7, 15], [8, 8]];
    let out = chart(
        "stat.control-charts.individuals.z-mr",
        json!({ "chart": "z-mr", "values": volumes, "parts": sizes, "knownMeans": mu, "knownSigmas": sd, "tests": tests }),
    );
    let zp = panel(&out, "z");
    let printed = [
        0.24, 0.68, -0.6, -0.92, -2.0, 0.96, 0.0, 0.2, -0.8, 1.2, 0.9, -0.1, -0.6, 0.94, 0.5, 1.31, 0.69, 1.88, 0.94, 0.96, 2.84, 0.56,
        -0.28, 1.68,
    ];
    for (i, z) in printed.iter().enumerate() {
        near(f(&zp["values"][i]), *z, 0.005, "z");
    }
    assert!(beyond(zp).is_empty());
    assert_eq!(hits(zp, 2), vec![21]);
    let mrp = panel(&out, "mr");
    near(f(&mrp["upper"][1]), 3.686, 0.0005, "MR chart's UCL");
    near(f(&mrp["center"][1]), 1.128, 0.0005, "MR chart's center");
    near(f(&mrp["values"][4]), 1.08, 0.005, "MR₅");
    assert!(beyond(mrp).is_empty());

    // I-MR-R/S: 20 rolls of film, 5 readings each, built from the means and ranges printed.
    let means = [
        49.3, 49.0, 51.92, 50.8, 47.92, 50.14, 49.04, 50.3, 48.6, 49.98, 50.72, 51.18, 50.6, 50.06, 47.92, 53.1, 48.12, 51.46, 49.74, 48.76,
    ];
    let ranges = [2.2, 2.9, 2.5, 2.0, 1.7, 2.7, 1.4, 2.6, 1.0, 2.5, 3.2, 3.0, 3.5, 2.5, 2.5, 1.1, 1.2, 2.8, 0.8, 2.9];
    let rolls: Vec<Vec<f64>> = means.iter().zip(&ranges).map(|(m, r)| vec![m - r / 2.0, m + r / 2.0, *m, *m, *m]).collect();
    let out = chart("stat.control-charts.subgroups.i-mr-r-s", json!({ "chart": "i-mr-r-s", "subgroups": rolls, "tests": [[1, 3]] }));
    near(f(&out["mean"]), 49.933, 0.0005, "x̄̄");
    near(f(&out["averageMovingRange"]), 1.871, 0.0005, "MR̄");
    near(f(&out["sigmaMeans"]), 1.658, 0.0005, "σ̂_x̄");
    near(f(&out["sigmaWithin"]), 0.967, 0.0005, "σ̂_within");
    near(f(&out["sigmaBetween"]), 1.600, 0.0005, "σ̂_between");
    near(f(&out["sigmaTotal"]), 1.870, 0.0005, "σ̂_total");
    let ip = panel(&out, "i");
    near(f(&ip["upper"][0]), 54.91, 0.005, "I chart's UCL");
    near(f(&ip["lower"][0]), 44.96, 0.005, "I chart's LCL");
    near(f(&panel(&out, "mr")["upper"][1]), 6.11, 0.005, "MR chart's UCL");
    let rp = panel(&out, "r");
    near(f(&rp["upper"][0]), 4.76, 0.005, "R chart's UCL");
    near(f(&rp["center"][0]), 2.25, 0.0005, "R̄");
    assert_eq!(f(&rp["lower"][0]), 0.0);
    for name in ["i", "mr", "r"] {
        assert!(beyond(panel(&out, name)).is_empty(), "{name}");
    }

    // Zone: 20 subgroups of 4 loaves, R̄ = 12.0 g, built from the means printed.
    let loaves = [
        501.25, 501.75, 500.5, 499.0, 499.25, 501.0, 498.0, 500.5, 499.5, 505.25, 498.25, 503.5, 499.0, 496.5, 509.25, 503.25, 503.5,
        503.25, 505.75, 506.25,
    ];
    let groups: Vec<Vec<f64>> = loaves.iter().map(|m| vec![m - 6.0, m + 6.0, *m, *m]).collect();
    let out = chart("stat.control-charts.subgroups.zone", json!({ "chart": "zone", "subgroups": groups, "sigmaMethod": "rbar" }));
    near(f(&out["mean"]), 501.725, 1e-9, "x̄̄");
    let xp = panel(&out, "xbar");
    near(f(&xp["upper"][0]), 510.47, 0.006, "UCL");
    near(f(&xp["lower"][0]), 492.98, 0.006, "LCL");
    let scores: Vec<f64> = out["scores"].as_array().unwrap().iter().map(f).collect();
    assert_eq!(scores, vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.0, 0.0, 2.0, 4.0, 4.0, 4.0, 4.0, 6.0, 8.0]);
    assert_eq!(out["signals"], json!([19]));
    assert_eq!(out["zones"][14], json!(3));
}

#[test]
fn refusals() {
    for (command, input) in [
        ("stat.control-charts.attributes.laney-p", json!({ "chart": "laney-p", "counts": [0, 0, 0], "sizes": [10, 10, 10] })),
        ("stat.control-charts.attributes.laney-p", json!({ "chart": "laney-p", "counts": [11, 1], "sizes": [10, 10] })),
        ("stat.control-charts.attributes.laney-u", json!({ "chart": "laney-p", "counts": [1, 2], "sizes": [10, 10] })),
        ("stat.control-charts.individuals.z-mr", json!({ "chart": "z-mr", "values": [1, 2, 3], "parts": ["a", "b", "c"] })),
        (
            "stat.control-charts.individuals.z-mr",
            json!({ "chart": "z-mr", "values": [-1, 2, 3], "parts": ["a", "a", "a"], "sigmaBy": "relative" }),
        ),
        ("stat.control-charts.subgroups.i-mr-r-s", json!({ "chart": "i-mr-r-s", "subgroups": [[1], [2], [3]] })),
        ("stat.control-charts.subgroups.zone", json!({ "chart": "zone", "subgroups": [[1, 2], [3, 4]], "weights": [0, 2, 1, 8] })),
    ] {
        assert!(run(command, &input.to_string()).is_err(), "{input}");
    }
}

/// Each value of `want` against `out`: numbers within 1e-13 of the case's scale, everything else
/// equal; keys `want` lacks are not compared.
fn compare(name: &str, path: &str, want: &Value, out: &Value, scale: f64) {
    match (want, out) {
        (Value::Object(w), Value::Object(o)) => {
            for (key, value) in w {
                compare(name, &format!("{path}.{key}"), value, o.get(key).unwrap_or(&Value::Null), scale);
            }
        }
        (Value::Array(w), Value::Array(o)) => {
            assert_eq!(w.len(), o.len(), "{name}: {path}");
            for (i, (w, o)) in w.iter().zip(o).enumerate() {
                compare(name, &format!("{path}[{i}]"), w, o, scale);
            }
        }
        (Value::Number(w), Value::Number(o)) => {
            let (w, o) = (w.as_f64().unwrap(), o.as_f64().unwrap());
            assert!((w - o).abs() <= 1e-13 * scale.max(w.abs()), "{name}: {path} {o} against {w}");
        }
        _ => assert_eq!(want, out, "{name}: {path}"),
    }
}

/// The largest number in a value, ignoring the panels of z-scores, whose own scale is 1.
fn largest(value: &Value) -> f64 {
    match value {
        Value::Number(n) => n.as_f64().unwrap_or(0.0).abs(),
        Value::Array(items) => items.iter().map(largest).fold(0.0, f64::max),
        Value::Object(map) => map.values().map(largest).fold(0.0, f64::max),
        _ => 0.0,
    }
}

#[test]
fn every_reference_case() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/special-charts.json")).unwrap();
    let refs: Value = serde_json::from_str(&text).unwrap();
    let cases = refs["cases"].as_array().unwrap();
    assert!(cases.len() >= 40);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let input = &case["input"];
        let command = match input["chart"].as_str().unwrap() {
            "laney-p" | "laney-u" => "attributes",
            "z-mr" => "individuals",
            _ => "subgroups",
        };
        let out = chart(&format!("stat.control-charts.{command}.{}", input["chart"].as_str().unwrap()), input.clone());
        let want = &case["output"];
        // Each panel against its own scale, the rest against the summary's.
        for (w, o) in want["panels"].as_array().unwrap().iter().zip(out["panels"].as_array().unwrap()) {
            compare(name, "panel", w, o, largest(&w["values"]).max(largest(&w["upper"])));
        }
        let mut rest = want.clone();
        rest.as_object_mut().unwrap().remove("panels");
        let scale = largest(&rest["groups"]).max(largest(&rest["mean"])).max(largest(&rest["rate"])).max(1.0);
        compare(name, "", &rest, &out, scale);
    }
}
