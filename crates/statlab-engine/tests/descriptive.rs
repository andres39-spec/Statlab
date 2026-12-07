//! Descriptive statistics against NIST's certified values (StRD, univariate summary statistics, in
//! src/analyses/references/nist/), the e-Handbook's quartiles and the cases v1's tests hold the
//! Python to (src/analyses/descriptive.python.test.ts).

use serde_json::Value;
use statlab_engine::descriptive::{Statistics, describe};
use statlab_engine::run;

/// How many significant digits two numbers share (NIST's LRE).
fn digits(actual: f64, certified: f64) -> f64 {
    if actual == certified { 16.0 } else { -((actual - certified).abs() / certified.abs()).log10() }
}

/// A NIST StRD file: its data and its certified mean and standard deviation.
fn nist(name: &str) -> (Vec<f64>, f64, f64) {
    let path = format!("{}/../../src/analyses/references/nist/{name}.dat", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let header = lines.iter().find(|line| line.contains("Data            : lines")).unwrap();
    let numbers: Vec<usize> = header.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap()).collect();
    let (first, last) = (numbers[0], numbers[1]);
    let values = lines[first - 1..last].iter().map(|line| line.trim().parse().unwrap()).collect();
    let certified = |label: &str| -> f64 {
        let line = lines.iter().find(|line| line.contains(label)).unwrap();
        line.split(':').nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap()
    };
    (values, certified("ybar"), certified(" s:"))
}

#[test]
fn reproduces_nists_certified_mean_and_standard_deviation() {
    // As v1's: 13 digits but where no binary program can (NumAcc3 and NumAcc4 cannot store their
    // values exactly, and that rounding is already 1e-9 to 1e-8 of their spread).
    for (name, sd_digits) in [
        ("PiDigits", 13.0),
        ("Lottery", 13.0),
        ("Lew", 13.0),
        ("Mavro", 13.0),
        ("Michelso", 13.0),
        ("NumAcc1", 13.0),
        ("NumAcc2", 13.0),
        ("NumAcc3", 9.0),
        ("NumAcc4", 8.0),
    ] {
        let (values, mean, sd) = nist(name);
        let stats = describe(&values.iter().copied().map(Some).collect::<Vec<_>>());
        assert_eq!((stats.n, stats.missing), (values.len(), 0), "{name}");
        assert!(digits(stats.mean, mean) >= 13.0, "{name} mean {}", stats.mean);
        assert!(digits(stats.stdev, sd) >= sd_digits, "{name} sd {}", stats.stdev);
        assert_eq!(stats.minimum, values.iter().copied().fold(f64::INFINITY, f64::min), "{name}");
        assert_eq!(stats.maximum, values.iter().copied().fold(f64::NEG_INFINITY, f64::max), "{name}");
    }
}

#[test]
fn puts_quartiles_at_rank_n_plus_1_p() {
    // The e-Handbook's twelve resistivities (section 7.2.6.2): ranks 3.25, 6.5 and 9.75.
    let resistivity = [95.1772, 95.1567, 95.1937, 95.1959, 95.1442, 95.061, 95.1591, 95.1195, 95.1065, 95.0925, 95.199, 95.1682];
    let stats = describe(&resistivity.map(Some));
    assert!((stats.q1 - 95.10975).abs() < 1e-12 && (stats.median - 95.1579).abs() < 1e-12 && (stats.q3 - 95.189575).abs() < 1e-12);
    let stats = describe(&[8.0, 3.0, 5.0, 1.0, 7.0, 2.0, 6.0, 4.0].map(Some));
    assert_eq!((stats.q1, stats.median, stats.q3), (2.25, 4.5, 6.75));
}

#[test]
fn counts_missing_values_and_leaves_undefined_statistics_empty() {
    let stats = describe(&[Some(4.0), None, Some(f64::NAN)]);
    assert_eq!((stats.n, stats.missing, stats.mean, stats.minimum, stats.median), (1, 2, 4.0, 4.0, 4.0));
    assert!(stats.stdev.is_nan() && stats.se_mean.is_nan());
    let Statistics { n, missing, mean, .. } = describe(&[None]);
    assert_eq!((n, missing), (0, 1));
    assert!(mean.is_nan());
}

#[test]
fn answers_in_the_shape_of_v1s_result() {
    let output = run(
        "stat.basic.descriptive",
        r#"{"columns": [{"name": "A", "values": [1, 2, null]}, {"name": "B", "values": []}, {"name": "A", "values": [5]}]}"#,
    )
    .unwrap();
    let value: Value = serde_json::from_str(&output).unwrap();
    // A later column of the same name replaces the earlier, as in the Python dict.
    assert_eq!(value["A"]["N"], 1);
    assert_eq!(value["A"]["Mean"], 5.0);
    assert_eq!(value["A"]["StDev"], Value::Null);
    assert_eq!(value["B"]["N*"], 0);
    assert_eq!(value["B"]["Q1"], Value::Null);
    let keys: Vec<&String> = value["B"].as_object().unwrap().keys().collect();
    assert_eq!(keys.len(), 10);
}
