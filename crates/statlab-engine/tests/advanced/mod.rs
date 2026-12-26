//! What the tests of P10's heatmap, correlogram and tabulated statistics share.

use serde_json::Value;

pub fn references(name: &str) -> Value {
    let path = format!("{}/../../src/analyses/references/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

pub fn engine(command: &str, input: &Value) -> Result<Value, String> {
    statlab_engine::run(command, &input.to_string()).map(|out| serde_json::from_str(&out).unwrap()).map_err(|e| e.to_string())
}

/// Numbers within `relative` of the expected one or `absolute`, everything else equal.
pub fn agree(actual: &Value, expected: &Value, path: &str, relative: f64, absolute: f64) {
    match (actual, expected) {
        (Value::Number(a), Value::Number(e)) => {
            let (a, e) = (a.as_f64().unwrap(), e.as_f64().unwrap());
            assert!((a - e).abs() <= (relative * e.abs()).max(absolute), "{path}: {a} against {e}");
        }
        (Value::Array(a), Value::Array(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {actual} against {expected}");
            for (i, (a, e)) in a.iter().zip(e).enumerate() {
                agree(a, e, &format!("{path}[{i}]"), relative, absolute);
            }
        }
        (Value::Object(a), Value::Object(e)) => {
            assert_eq!(a.len(), e.len(), "{path}: {actual} against {expected}");
            for (key, e) in e {
                agree(&a[key], e, &format!("{path}.{key}"), relative, absolute);
            }
        }
        _ => assert_eq!(actual, expected, "{path}"),
    }
}
