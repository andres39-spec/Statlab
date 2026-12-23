//! Stat › Quality Tools › Capability analysis against src/analyses/references/capability.json
//! (scripts/references/capability.py): Montgomery's piston rings as Minitab's help prints them,
//! the NIST/SEMATECH e-Handbook's example, and cases for every estimate of σ within, one-sided
//! limits, gaps, known values and intervals, as src/analyses/capability.python.test.ts checks them.

use serde_json::Value;
use statlab_engine::capability::{CapabilityInput, CapabilityOutput, Known, SummaryInput, capability_analysis};

const REFERENCES: &str = include_str!("../../../src/analyses/references/capability.json");

fn number(value: &Value) -> Option<f64> {
    value.as_f64()
}

fn numbers(value: &Value) -> Vec<Option<f64>> {
    value.as_array().unwrap().iter().map(number).collect()
}

/// Within 1e-10 of the larger (1e-12 near zero), or both missing, as the Python tests compare.
fn near(actual: f64, expected: &Value, what: &str) {
    match expected.as_f64() {
        None => assert!(actual.is_nan(), "{what}: {actual}, expected none"),
        Some(e) => assert!((actual - e).abs() <= 1e-10 * e.abs().max(1e-2), "{what}: {actual} vs {e}"),
    }
}

/// The subgroups of a case's data: by a size, by an ID column (each run of equal IDs), or by rows.
fn subgroups(data: &Value) -> Vec<Vec<Option<f64>>> {
    if let Some(rows) = data.get("rows") {
        return rows.as_array().unwrap().iter().map(numbers).collect();
    }
    let values = numbers(&data["values"]);
    if let Some(ids) = data.get("ids") {
        let ids = numbers(ids);
        let mut out: Vec<Vec<Option<f64>>> = Vec::new();
        for (row, value) in values.iter().enumerate() {
            if row == 0 || ids[row] != ids[row - 1] {
                out.push(Vec::new());
            }
            out.last_mut().unwrap().push(*value);
        }
        return out;
    }
    let size = data.get("size").and_then(Value::as_u64).unwrap_or(1) as usize;
    values.chunks(size).map(<[Option<f64>]>::to_vec).collect()
}

fn input_of(case: &Value) -> CapabilityInput {
    let given = &case["settings"];
    let summary = case
        .get("summary")
        .map(|summary| SummaryInput { chart: summary["charts"]["kind"].as_str().unwrap().to_owned(), tests: vec![(1, 3)] });
    CapabilityInput {
        name: "Data".to_owned(),
        subgroups: subgroups(&case["data"]),
        decimals: 3,
        lsl: given.get("lsl").and_then(number),
        usl: given.get("usl").and_then(number),
        target: given.get("target").and_then(number),
        method: case["result"]["method"].as_str().unwrap().to_owned(),
        unbiased: given.get("unbiased").and_then(Value::as_bool).unwrap_or(true),
        historical: Known { mean: given.get("mean").and_then(number), sigma: given.get("sigma").and_then(number) },
        tolerance: given.get("K").and_then(number).unwrap_or(6.0),
        confidence: given.get("level").and_then(number),
        sides: given.get("sides").and_then(Value::as_str).unwrap_or("two").to_owned(),
        summary,
    }
}

fn check(case: &Value, input: &CapabilityInput, result: &CapabilityOutput) {
    let name = case["name"].as_str().unwrap();
    let want = &case["result"];
    assert_eq!(result.n as u64, want["N"].as_u64().unwrap(), "{name}: N");
    assert_eq!(result.missing as u64, want["N*"].as_u64().unwrap(), "{name}: N*");
    assert_eq!(result.individuals, want["individuals"].as_bool().unwrap(), "{name}: individuals");
    near(result.mean, &want["mean"], &format!("{name}: mean"));
    near(result.sigma.within, &want["sigma"]["within"], &format!("{name}: σ within"));
    near(result.sigma.overall, &want["sigma"]["overall"], &format!("{name}: σ overall"));
    if input.historical.sigma.is_none() {
        near(result.dof.within, &want["dof"]["within"], &format!("{name}: ν within"));
    }
    near(result.dof.overall, &want["dof"]["overall"], &format!("{name}: ν overall"));
    let got = serde_json::to_value(result).unwrap();
    for (index, value) in want["indices"].as_object().unwrap() {
        near(got["indices"][index].as_f64().unwrap_or(f64::NAN), value, &format!("{name}: {index}"));
    }
    for key in ["observed", "within", "overall"] {
        for part in ["below", "above", "total"] {
            near(got["ppm"][key][part].as_f64().unwrap_or(f64::NAN), &want["ppm"][key][part], &format!("{name}: PPM {key} {part}"));
        }
    }
    for key in ["within", "overall"] {
        for part in ["bench", "lsl", "usl"] {
            near(got["z"][key][part].as_f64().unwrap_or(f64::NAN), &want["z"][key][part], &format!("{name}: Z {key} {part}"));
        }
    }
    match want.get("intervals") {
        Some(intervals) => {
            for (index, pair) in intervals.as_object().unwrap() {
                let found = &got["intervals"][index];
                if pair.is_null() {
                    assert!(found.is_null(), "{name}: {index} interval should be none");
                } else {
                    near(found[0].as_f64().unwrap_or(f64::NAN), &pair[0], &format!("{name}: {index} lower"));
                    near(found[1].as_f64().unwrap_or(f64::NAN), &pair[1], &format!("{name}: {index} upper"));
                }
            }
        }
        None => assert!(result.intervals.is_none(), "{name}: no intervals"),
    }
    // The histogram holds every value.
    assert_eq!(result.bins.counts.iter().sum::<u64>(), result.n as u64, "{name}: histogram");
    if let Some(reference) = case.get("summary") {
        let summary = result.summary.as_ref().expect("a summary");
        let charts = &reference["charts"];
        let top = if charts["kind"] == "i-mr" { "i" } else { "xbar" };
        let panel = &summary.panels.0.iter().find(|(statistic, _)| statistic == top).unwrap().1;
        for (i, value) in charts[top]["values"].as_array().unwrap().iter().enumerate() {
            near(panel.values[i], value, &format!("{name}: {top} point {}", i + 1));
        }
        assert!((summary.a2 - reference["normality"]["A2"].as_f64().unwrap()).abs() < 1e-9, "{name}: A²");
        assert!((summary.p - reference["normality"]["P"].as_f64().unwrap()).abs() < 1e-9, "{name}: P");
        assert_eq!(summary.sorted.len(), result.n, "{name}: sorted");
        assert_eq!(summary.last.start as u64, reference["last"]["start"].as_u64().unwrap(), "{name}: last start");
        let last: Vec<Vec<f64>> = serde_json::from_value(reference["last"]["subgroups"].clone()).unwrap();
        assert_eq!(summary.last.subgroups, last, "{name}: last subgroups");
    }
}

#[test]
fn reproduces_every_reference_case() {
    let references: Value = serde_json::from_str(REFERENCES).unwrap();
    let cases = references["cases"].as_array().unwrap();
    assert!(cases.len() >= 25);
    for case in cases {
        let input = input_of(case);
        let result = capability_analysis(&input).unwrap_or_else(|error| panic!("{}: {error}", case["name"]));
        check(case, &input, &result);
    }
}

#[test]
fn c4_prime_reaches_its_known_value_for_one_run_of_two() {
    // With one run of 2, √MSSD = |d|/√2, a half-normal multiple of σ with mean σ·√(2/π): the
    // unbiased σ divides by c4′(2) = √(2/π), so biased / unbiased must equal it.
    let mut input = input_of(&serde_json::json!({
        "settings": {"usl": 10.0},
        "data": {"values": [1.0, 3.0]},
        "result": {"method": "mssd"}
    }));
    let unbiased = capability_analysis(&input).unwrap().sigma.within;
    input.unbiased = false;
    let biased = capability_analysis(&input).unwrap().sigma.within;
    assert!((biased / unbiased - (2.0 / std::f64::consts::PI).sqrt()).abs() < 1e-12, "{}", biased / unbiased);
}

#[test]
fn refuses_where_python_raises() {
    let base = || {
        input_of(&serde_json::json!({
            "settings": {"lsl": 1.0, "usl": 9.0},
            "data": {"values": [4.0, 5.0, 6.0, 5.5, 4.5]},
            "result": {"method": "average-mr"}
        }))
    };
    // No limit at all: Python's min of no sides.
    let mut input = base();
    (input.lsl, input.usl) = (None, None);
    assert!(capability_analysis(&input).is_err());
    // A target but no limit: Python's min of no room, for Cpm.
    input.target = Some(5.0);
    assert!(capability_analysis(&input).is_err());
    // A target outside the limits: Cpm would be negative.
    let mut input = base();
    input.target = Some(9.5);
    assert!(capability_analysis(&input).unwrap_err().to_string().contains("outside the specification limits"));
    input.target = Some(9.0);
    assert!(capability_analysis(&input).is_ok());
    // Values whose squares overflow or underflow.
    let mut input = base();
    input.subgroups = vec![vec![Some(1e300)], vec![Some(2e300)], vec![Some(1.5e300)]];
    (input.lsl, input.usl) = (Some(0.0), Some(4e300));
    assert!(capability_analysis(&input).unwrap_err().to_string().contains("1e150"));
    // Everything there: a result.
    assert!(capability_analysis(&base()).is_ok());
}
