//! NumPy's default generator draw for draw against scripts/references/resampling.py, which records
//! `numpy.random.default_rng(seed)`'s pool, raw outputs, bounded integers (n from 1 to 2³²) and
//! permutations for seeds from 0 to 2⁵³ − 1.

use serde_json::Value;
use statlab_core::numpy_random::{NumpyRandom, seed_pool};

fn generator() -> Vec<Value> {
    let path = format!("{}/../../src/analyses/references/resampling.json", env!("CARGO_MANIFEST_DIR"));
    let all: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    all["generator"].as_array().unwrap().clone()
}

fn whole(values: &Value) -> Vec<u64> {
    values.as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect()
}

#[test]
fn reproduces_numpy_draw_for_draw() {
    let cases = generator();
    assert_eq!(cases.len(), 5);
    for case in cases {
        let seed = u128::from(case["seed"].as_u64().unwrap());
        assert_eq!(seed_pool(seed).map(u64::from).to_vec(), whole(&case["pool"]), "pool of {seed}");
        let mut rng = NumpyRandom::new(seed);
        let raw: Vec<String> = (0..3).map(|_| rng.next_u64().to_string()).collect();
        let expected: Vec<String> = case["raw"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect();
        assert_eq!(raw, expected, "raw outputs of {seed}");
        let mut drawn = Vec::new();
        for n in [1u64, 2, 7, 20, 1000, (1 << 31) + 3, 1 << 32] {
            drawn.extend((0..5).map(|_| rng.below(n)));
        }
        assert_eq!(drawn, whole(&case["integers"]), "integers of {seed}");
        for (size, key) in [(10u64, "permutation10"), (37, "permutation37")] {
            let mut order: Vec<u64> = (0..size).collect();
            rng.shuffle(&mut order);
            assert_eq!(order, whole(&case[key]), "{key} of {seed}");
        }
    }
}
