//! Graph › Probability plot against src/analyses/references/probability-plot.json
//! (scripts/references/probabilityPlot.py): SciPy's fits, the Weibull fit to 30 digits, Lawless's
//! ball bearings, as src/analyses/probabilityPlot.python.test.ts checks them.

use serde_json::Value;
use statlab_engine::probability_plot::{PlotColumn, PlotOutput, ProbabilityPlotInput, probability_plot};

const REFERENCES: &str = include_str!("../../../src/analyses/references/probability-plot.json");

fn near(actual: f64, expected: f64, tolerance: f64, what: &str) {
    assert!((actual - expected).abs() <= tolerance * expected.abs().max(1.0), "{what}: {actual} vs {expected}");
}

fn plot(values: Vec<Option<f64>>, distribution: &str, level: f64) -> PlotOutput {
    let input = ProbabilityPlotInput {
        columns: vec![PlotColumn { name: "Data".to_owned(), values }],
        distribution: distribution.to_owned(),
        level,
    };
    probability_plot(&input).unwrap().0.remove(0).1
}

#[test]
fn reproduces_every_reference_case() {
    let references: Value = serde_json::from_str(REFERENCES).unwrap();
    let cases = references["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 8);
    for case in cases {
        let name = format!("{} {}", case["name"].as_str().unwrap(), case["distribution"].as_str().unwrap());
        let values = case["data"].as_array().unwrap().iter().map(Value::as_f64).collect();
        let distribution = case["distribution"].as_str().unwrap();
        let found = plot(values, distribution, 0.95);
        assert_eq!(found.n as u64, case["N"].as_u64().unwrap(), "{name}: N");
        assert_eq!(found.missing as u64, case["N*"].as_u64().unwrap(), "{name}: N*");
        assert_eq!(found.problem, None, "{name}");
        let sorted: Vec<f64> = serde_json::from_value(case["sorted"].clone()).unwrap();
        assert_eq!(found.sorted, sorted, "{name}: sorted");
        for (i, p) in case["percent"].as_array().unwrap().iter().enumerate() {
            near(found.percent[i], p.as_f64().unwrap(), 1e-12, &format!("{name}: percent {i}"));
        }
        // The Weibull shape is found by root finding, to about 1e-14.
        let tolerance = if distribution == "weibull" { 1e-10 } else { 1e-12 };
        for (i, p) in case["params"].as_array().unwrap().iter().enumerate() {
            near(found.params[i], p.as_f64().unwrap(), tolerance, &format!("{name}: parameter {i}"));
        }
        near(found.ad.unwrap(), case["ad"].as_f64().unwrap(), tolerance, &format!("{name}: AD"));
        match case["p"].as_f64() {
            None => assert_eq!(found.p, None, "{name}: p"),
            Some(p) => near(found.p.unwrap(), p, 1e-9, &format!("{name}: p")),
        }
        for row in case["percentiles"].as_array().unwrap() {
            let row: [f64; 4] = serde_json::from_value(row.clone()).unwrap();
            let got = found.percentiles.iter().find(|entry| entry[0] == row[0]).unwrap();
            for j in 1..4 {
                near(got[j], row[j], tolerance, &format!("{name}: {}th percentile [{j}]", row[0]));
            }
        }
        // The fitted line runs from the 0.0003rd to the 99.9997th percent, through the median at 50.
        let line = found.line.as_ref().unwrap();
        assert_eq!(line.percent.len(), 181);
        assert_eq!(line.percent[90], 50.0);
        assert!(line.lower.iter().zip(&line.fit).zip(&line.upper).all(|((a, b), c)| a < b && b < c), "{name}: the interval holds the line");
    }
}

#[test]
fn reproduces_lawless_ball_bearings() {
    // Lawless (2003), section 5.2: u = 4.405, b = 0.476 for Lieblein and Zelen's ball bearings.
    let references: Value = serde_json::from_str(REFERENCES).unwrap();
    let bearings = references["cases"].as_array().unwrap().iter().find(|case| case["name"] == "Bearings").unwrap();
    let values = bearings["data"].as_array().unwrap().iter().map(Value::as_f64).collect();
    let weibull = plot(values, "weibull", 0.95);
    assert!((weibull.params[1].ln() - 4.405).abs() < 5e-4);
    assert!((1.0 / weibull.params[0] - 0.476).abs() < 5e-4);
}

#[test]
fn says_why_there_is_no_fit() {
    let zero = plot(vec![Some(3.0), Some(0.0), Some(5.0), Some(7.0)], "weibull", 0.95);
    assert_eq!(zero.problem, Some("nonpositive"));
    assert_eq!(zero.sorted, vec![0.0, 3.0, 5.0, 7.0]);
    assert!(zero.line.is_none());
    assert_eq!(plot(vec![Some(4.0); 3], "normal", 0.95).problem, Some("few"));
    let one = plot(vec![Some(4.0), None], "exponential", 0.95);
    assert_eq!((one.problem, one.n, one.missing), (Some("few"), 1, 1));
}

#[test]
fn narrows_the_interval_at_a_lower_level() {
    let data: Vec<Option<f64>> = [12.5, 3.1, 41.0, 7.7, 22.4, 1.9, 15.2, 30.8, 5.5, 9.0].into_iter().map(Some).collect();
    let wide = plot(data.clone(), "lognormal", 0.99).percentiles[0];
    let narrow = plot(data, "lognormal", 0.90).percentiles[0];
    assert_eq!(narrow[1], wide[1]);
    assert!(narrow[2] > wide[2] && narrow[3] < wide[3]);
}
