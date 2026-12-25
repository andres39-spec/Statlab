//! Graph › Advanced › Correlogram against scripts/references/correlationMap.py (mpmath at 40
//! digits: r, p, Fisher's interval, Holm's p-values from their definition, the critical |r| by root
//! finding and average linkage from its definition), the Learn article's painting line, and the
//! correlation command itself.

mod advanced;

use advanced::{agree, engine, references};
use serde_json::{Value, json};
use statlab_engine::correlation_map::{critical_r, holm};

fn correlogram(input: &Value) -> Result<Value, String> {
    engine("graph.advanced.correlogram", input)
}

#[test]
fn reproduce_the_reference_cases() {
    let refs = references("correlation-map");
    let cases = refs["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    for case in cases {
        let name = case["name"].as_str().unwrap();
        agree(&correlogram(&case["input"]).unwrap(), &case["expected"], name, 5e-13, 2e-15);
    }
}

#[test]
fn reproduce_the_learn_articles_painting_line() {
    let refs = references("correlation-map");
    let result = correlogram(&refs["cases"][0]["input"]).unwrap();
    let printed =
        ["0.11", "-0.20", "0.05", "0.15", "-0.70", "-0.58", "-0.45", "0.03", "-0.25", "0.84", "0.21", "0.53", "0.15", "0.38", "0.00"];
    for (pair, printed) in result["pairs"].as_array().unwrap().iter().zip(printed) {
        assert_eq!(format!("{:.2}", pair["r"].as_f64().unwrap()), printed, "{pair}");
        assert_eq!(format!("{:.3}", pair["critical"].as_f64().unwrap()), "0.361");
        // Significant exactly when |r| passes the critical value.
        assert_eq!(pair["p"].as_f64().unwrap() < 0.05, pair["r"].as_f64().unwrap().abs() > pair["critical"].as_f64().unwrap());
    }
    // Viscosity and adhesion, shop temperature and thickness, thickness and adhesion: p and Holm's p.
    for (at, p, holm) in [(11, "0.003", "0.032"), (6, "0.012", "0.135"), (13, "0.037", "0.370")] {
        let pair = &result["pairs"][at];
        assert_eq!(
            (format!("{:.3}", pair["p"].as_f64().unwrap()), format!("{:.3}", pair["holm"].as_f64().unwrap())),
            (p.into(), holm.into())
        );
    }
    assert_eq!(result["expected"], json!(0.75));
    assert_eq!((result["significant"].as_u64(), result["holmSignificant"].as_u64()), (Some(6), Some(4)));
}

#[test]
fn takes_the_correlation_commands_own_numbers() {
    let refs = references("correlation-map");
    for case in refs["cases"].as_array().unwrap() {
        let input = &case["input"];
        let map = correlogram(input).unwrap();
        let plain =
            engine("stat.basic.correlation", &json!({ "columns": input["columns"], "method": input["method"], "level": input["level"] }))
                .unwrap();
        for (pair, plain) in map["pairs"].as_array().unwrap().iter().zip(plain["pairs"].as_array().unwrap()) {
            for key in ["first", "second", "N", "r", "lower", "upper", "p"] {
                assert_eq!(pair[key], plain[key], "{key}");
            }
        }
    }
}

#[test]
fn holm_steps_down_and_never_turns_back() {
    assert_eq!(holm(&[0.01, 0.04, 0.03, 0.005]), [0.03, 0.06, 0.06, 0.02]);
    let with_none = holm(&[0.5, f64::NAN, 0.4]);
    assert!(with_none[1].is_nan());
    assert_eq!((with_none[0], with_none[2]), (0.8, 0.8));
    assert_eq!(holm(&[0.9, 0.9]), [1.0, 1.0]);
    assert!(holm(&[]).is_empty());
}

#[test]
fn a_critical_r_exists_at_every_size() {
    // Three rows: r = cos(π·α/2), from Student's t on one degree of freedom.
    assert!((critical_r(3, 0.05) - (std::f64::consts::PI * 0.025).cos()).abs() < 1e-14);
    assert!(critical_r(2, 0.05).is_nan());
    assert!((critical_r(1_000_000, 0.05) - 0.001_959_963).abs() < 1e-8);
}

#[test]
fn refuses_what_it_cannot_draw() {
    let of = |columns: Value| json!({ "columns": columns, "method": "pearson", "level": 0.95, "order": "given" });
    assert!(correlogram(&of(json!([[1.0, 2.0]]))).unwrap_err().contains("2 to 50 columns"));
    assert!(correlogram(&of(json!(vec![vec![1.0, 2.0]; 51]))).unwrap_err().contains("2 to 50 columns"));
    assert!(correlogram(&of(json!([[1.0, 1.0], [2.0, 3.0]]))).unwrap_err().contains("No pair of columns"));
}
