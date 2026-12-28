//! The Assistant's report cards (P10), held to scripts/references/assistant.py: the numbers each
//! check quotes and the verdict it earns, worked out by mpmath from the data alone, on sets built to
//! pass and to fail; and what the engine refuses. How often good data are cautioned is measured
//! through the app's own builders, in `xtask/src/assistant_cards.rs`.

use serde_json::{Value, json};

fn cases() -> Vec<Value> {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/analyses/references/assistant.json")).unwrap();
    let file: Value = serde_json::from_str(&text).unwrap();
    file["cases"].as_array().unwrap().clone()
}

fn card(area: &str, input: &Value) -> Result<Value, String> {
    statlab_engine::run(area, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|error| error.to_string())
}

#[test]
fn gives_the_reference_numbers_and_verdicts() {
    let mut verdicts = std::collections::BTreeSet::new();
    for case in cases() {
        let label = case["label"].as_str().unwrap();
        let out = card(case["area"].as_str().unwrap(), &case["input"]).unwrap_or_else(|error| panic!("{label}: {error}"));
        for expected in case["checks"].as_array().unwrap() {
            let id = &expected["id"];
            let found = out["checks"].as_array().unwrap().iter().find(|check| check["id"] == *id);
            let found = found.unwrap_or_else(|| panic!("{label}: no check {id}"));
            for (key, want) in expected.as_object().unwrap() {
                let have = &found[key.as_str()];
                match (want.as_f64(), have.as_f64()) {
                    (Some(want), Some(have)) => {
                        // Twelve digits; a correlation near 0 is a difference of terms near 1.
                        let scale = if key == "r" { 1.0 } else { want.abs().max(1e-300) };
                        assert!((want - have).abs() <= 1e-12 * scale, "{label}, {id}: {key} {have} against {want}");
                    }
                    _ => assert_eq!(have, want, "{label}, {id}: {key}"),
                }
            }
            verdicts.insert(format!("{} {}", expected["id"].as_str().unwrap(), expected["verdict"].as_str().unwrap()));
        }
    }
    // Each kind of check passes on one set and not on another.
    for id in ["amount", "unusual", "shape", "order", "curvature", "fan", "limits", "memory"] {
        assert!(verdicts.contains(&format!("{id} good")), "{id} never passes");
        assert!(verdicts.contains(&format!("{id} caution")) || verdicts.contains(&format!("{id} stop")), "{id} never cautions");
    }
}

#[test]
fn refuses_what_no_card_can_check() {
    let error = card("assistant.tests", &json!({ "command": "stat.basic.one-t" })).unwrap_err();
    assert!(error.contains("analysis"), "{error}");
    let nested = json!({ "command": "stat.basic.one-t", "sections": { "analysis": { "command": "assistant.tests", "input": {} } } });
    assert!(card("assistant.tests", &nested).unwrap_err().contains("another report card"));
    assert!(card("assistant.nothing", &json!({ "command": "stat.basic.one-t" })).is_err());
}
