//! The Pareto chart against the reference values v1's Python passes
//! (src/analyses/references/quality-tools.json, from scripts/references/qualityTools.py).

use serde_json::Value;
use statlab_engine::pareto::{ParetoInput, pareto_chart};

fn references() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/quality-tools.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the reference file")).expect("JSON")
}

/// Equal to 12 significant digits.
fn near(got: Option<f64>, want: &Value, what: &str) {
    match (got, want.as_f64()) {
        (None, None) => {}
        (Some(got), Some(want)) => assert!((got - want).abs() <= 1e-12 * want.abs().max(1e-300), "{what}: {got} != {want}"),
        _ => panic!("{what}: {got:?} != {want}"),
    }
}

fn strings(value: &Value) -> Option<Vec<Option<String>>> {
    value.as_array().map(|items| items.iter().map(|item| item.as_str().map(str::to_owned)).collect())
}

#[test]
fn reproduces_every_reference_case() {
    let references = references();
    let cases = references["pareto"].as_array().expect("pareto cases");
    assert!(cases.len() >= 7);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let data = &case["data"];
        let input = ParetoInput {
            defects: strings(&data["defects"]).unwrap(),
            frequencies: data["frequencies"].as_array().map(|items| items.iter().map(Value::as_f64).collect()),
            groups: strings(&data["by"]),
            combine: case["settings"]["combine"].as_f64(),
        };
        let output = pareto_chart(&input);
        let expected = &case["expected"];
        assert_eq!(output.missing_by as u64, expected["byMissing"].as_u64().unwrap(), "{name}");
        let want_groups = expected["groups"].as_array().unwrap();
        assert_eq!(output.groups.len(), want_groups.len(), "{name}");
        for (group, want) in output.groups.iter().zip(want_groups) {
            assert_eq!(group.name.as_deref(), want["name"].as_str(), "{name}");
            assert_eq!(group.missing as u64, want["missing"].as_u64().unwrap(), "{name}");
            near(Some(group.total), &want["total"], &format!("{name} total"));
            let want_bars = want["bars"].as_array().unwrap();
            assert_eq!(group.bars.len(), want_bars.len(), "{name}");
            for (bar, want) in group.bars.iter().zip(want_bars) {
                let what = format!("{name} {:?}", bar.label);
                assert_eq!(bar.label.as_deref(), want["label"].as_str(), "{what}");
                assert_eq!(bar.combined as u64, want["combined"].as_u64().unwrap(), "{what}");
                near(Some(bar.count), &want["count"], &format!("{what} count"));
                near(bar.percent, &want["percent"], &format!("{what} percent"));
                near(bar.cumulative, &want["cumulative"], &format!("{what} cumulative"));
            }
        }
    }
}

#[test]
fn gives_no_percents_when_every_count_is_zero() {
    let input = ParetoInput {
        defects: vec![Some("A".into()), Some("B".into())],
        frequencies: Some(vec![Some(0.0), Some(0.0)]),
        groups: None,
        combine: Some(95.0),
    };
    let group = &pareto_chart(&input).groups[0];
    assert_eq!(group.total, 0.0);
    let bars: Vec<_> = group.bars.iter().map(|bar| (bar.label.as_deref(), bar.percent, bar.cumulative)).collect();
    assert_eq!(bars, [(Some("A"), None, None), (Some("B"), None, None)]);
}

#[test]
fn writes_the_result_as_the_python_script_does() {
    let json = statlab_engine::run(
        "stat.quality.pareto",
        r#"{"defects": ["A", null, "B", "A"], "frequencies": null, "groups": null, "combine": null}"#,
    )
    .unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "groups": [{
                "name": null, "total": 3.0, "missing": 1,
                "bars": [
                    {"label": "A", "count": 2.0, "percent": 200.0 / 3.0, "cumulative": 200.0 / 3.0, "combined": 0},
                    {"label": "B", "count": 1.0, "percent": 100.0 / 3.0, "cumulative": 100.0, "combined": 0},
                ],
            }],
            "missing_by": 0,
        })
    );
}

/// A category whose share reaches the threshold exactly is not yet past it: with four equal
/// counts and 50%, the third bar is still drawn, and the last one is never combined alone.
#[test]
fn combines_only_past_the_threshold() {
    let input = ParetoInput {
        defects: ["A", "B", "C", "D"].iter().map(|label| Some((*label).to_owned())).collect(),
        frequencies: Some(vec![Some(5.0); 4]),
        groups: None,
        combine: Some(50.0),
    };
    let bars: Vec<_> = pareto_chart(&input).groups[0].bars.iter().map(|bar| (bar.label.clone(), bar.combined)).collect();
    let want: Vec<_> = ["A", "B", "C", "D"].iter().map(|label| (Some((*label).to_owned()), 0)).collect();
    assert_eq!(bars, want);

    let input = ParetoInput { combine: Some(49.0), ..input };
    let bars: Vec<_> = pareto_chart(&input).groups[0].bars.iter().map(|bar| (bar.label.clone(), bar.combined)).collect();
    assert_eq!(bars, [(Some("A".to_owned()), 0), (Some("B".to_owned()), 0), (None, 2)]);
}

/// Numbers in the engine's JSON are read exactly as JavaScript wrote them: shortest round-trip
/// decimals that serde_json's default fast parser can read 1 ulp off, which can break a tie.
#[test]
fn reads_numbers_exactly() {
    for text in ["3577.0184593862186", "7.2807536163217605", "4.37075361632176", "2.2250738585072014e-308", "1.7976931348623157e308"] {
        let parsed: f64 = serde_json::from_str(text).unwrap();
        assert_eq!(parsed.to_bits(), text.parse::<f64>().unwrap().to_bits(), "{text}");
    }
    // B's count equals A's two counts added in order, so Python keeps B first (a stable sort).
    let json = statlab_engine::run(
        "stat.quality.pareto",
        r#"{"defects": ["B", "A", "A"], "frequencies": [7.2807536163217605, 2.91, 4.37075361632176], "groups": null, "combine": null}"#,
    )
    .unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["groups"][0]["bars"][0]["label"], "B");
}
