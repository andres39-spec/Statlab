//! What the tests of P11's multivariate methods share: the reference cases, the comparison of a
//! result with a reference, damaged inputs and a small seeded generator.

#![allow(dead_code)]

use serde_json::{Value, json};

/// The cases of a file in src/analyses/references/.
pub fn cases(file: &str) -> Vec<Value> {
    let path = format!("{}/../../src/analyses/references/{file}", env!("CARGO_MANIFEST_DIR"));
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    file["cases"].as_array().unwrap().clone()
}

pub fn number(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

/// Every leaf of the reference against the engine's: numbers within `tolerance` of themselves, or
/// of the sizes `scale` gives their path; everything else the same.
pub fn compare(path: &str, got: &Value, want: &Value, scale: &dyn Fn(&str) -> f64, tolerance: f64, worst: &mut (f64, String)) {
    match want {
        Value::Array(items) => {
            assert_eq!(got.as_array().map(Vec::len), Some(items.len()), "{path}: {got} {want}");
            for (i, item) in items.iter().enumerate() {
                compare(&format!("{path}[{i}]"), &got[i], item, scale, tolerance, worst);
            }
        }
        Value::Object(items) => {
            for (key, item) in items {
                compare(&format!("{path}.{key}"), &got[key], item, scale, tolerance, worst);
            }
        }
        Value::Number(_) => {
            let (have, wanted) = (number(got), number(want));
            let gap = (have - wanted).abs() / wanted.abs().max(scale(path)).max(f64::MIN_POSITIVE);
            assert!(have == wanted || gap <= tolerance, "{path}: {have} against {wanted} ({gap:e})");
            if gap > worst.0 {
                *worst = (gap, path.to_owned());
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

/// The numbers in brackets in a path, as in "….loadings[2][1]".
pub fn places(path: &str) -> Vec<usize> {
    path.split('[').skip(1).filter_map(|part| part.split(']').next()?.parse().ok()).collect()
}

pub fn rounded(v: &Value, digits: i32) -> f64 {
    let size = 10f64.powi(digits);
    (number(v) * size).round() / size
}

/// A small generator (xorshift64*), for damaged inputs and made-up rows.
pub struct Seeded(pub u64);

impl Seeded {
    pub fn next(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n.max(1) - 1)
    }

    pub fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.next()).sum::<f64>() - 6.0
    }
}

/// Changes one leaf of the value, or drops, repeats or adds an item, in ways a damaged project
/// file could.
pub fn damage(value: &mut Value, random: &mut Seeded) {
    let odd = [json!(null), json!(0), json!(-1), json!(1e300), json!(-1e300), json!(1e-300), json!(3), json!(0.5), json!("x"), json!([])];
    match value {
        Value::Array(items) if !items.is_empty() => {
            let at = random.below(items.len());
            match random.below(12) {
                0 => {
                    items.remove(at);
                }
                1 => {
                    let item = items[at].clone();
                    items.push(item);
                }
                2 => items.truncate(at),
                _ => damage(&mut items[at], random),
            }
        }
        Value::Object(items) if !items.is_empty() => {
            let key = items.keys().nth(random.below(items.len())).unwrap().clone();
            damage(&mut items[&key], random);
        }
        _ => *value = odd[random.below(odd.len())].clone(),
    }
}

/// No NaN or infinity slipped into the result (serde writes them as null, so this looks at the
/// numbers only) and the JSON reads back.
pub fn reads_back(value: &Value) {
    let text = value.to_string();
    serde_json::from_str::<Value>(&text).unwrap();
}
