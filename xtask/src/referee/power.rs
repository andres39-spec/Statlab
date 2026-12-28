//! Stat › Power and Sample Size for the tests: the Show-code Python (SciPy's distributions, its
//! noncentral t and F among them, and brentq) against the Rust engine on the reference cases,
//! seeded random settings (every test, alternative, level and scale, solving for power, sizes or
//! effects) and the edges: a large sample, a target out of reach, an effect on the wrong side,
//! and settings both refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Test, Verdict, none, reference, sheet};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("power: the reference cases", references),
    ("power: 90 seeded random settings", random_settings),
    ("power: large samples, targets out of reach, refusals", edges),
];

/// The settings of a power command from the engine's input, as the reference file writes it.
fn settings(command: &str, input: &Value) -> Value {
    let effects = match command {
        "one-proportion" | "two-proportions" => "proportions",
        "one-variance" | "two-variances" => "ratios",
        _ => "differences",
    };
    let mut s = json!({ "sizes": input["sizes"], "powers": input["powers"], "alpha": input["alpha"] });
    s[effects] = input["effects"].clone();
    match command {
        "one-proportion" => s["hypothesized"] = input["hypothesized"].clone(),
        "two-proportions" => s["baseline"] = input["hypothesized"].clone(),
        "one-variance" | "two-variances" => s["scale"] = input["scale"].clone(),
        _ => s["sigma"] = input["sigma"].clone(),
    }
    if command == "two-variances" {
        s["method"] = input["method"].clone();
    }
    if command == "one-way" {
        s["levels"] = input["levels"].clone();
    } else {
        s["alternative"] = input["alternative"].clone();
    }
    s
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, input: &Value, label: &str) -> Result<bool> {
    let id = format!("stat.power.{command}");
    match referee.verdict(&id, &sheet(vec![]), &settings(command, input)).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("power-sample-size.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["label"].as_str().unwrap_or_default();
        if !same(referee, case["command"].as_str().unwrap_or_default(), &case["input"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

const COMMANDS: &[&str] =
    &["one-z", "one-t", "two-t", "paired-t", "one-proportion", "two-proportions", "one-variance", "two-variances", "one-way"];

fn pick<'a, T>(random: &mut impl Random, items: &'a [T]) -> &'a T {
    &items[((random.next() * items.len() as f64) as usize).min(items.len() - 1)]
}

/// A number with a few significant digits, between `lo` and `hi`.
fn between(random: &mut impl Random, lo: f64, hi: f64) -> f64 {
    let x = lo + (hi - lo) * random.next();
    (x * 1000.0).round() / 1000.0
}

fn random_settings(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261214);
    for i in 0..90 {
        let command = COMMANDS[i % COMMANDS.len()];
        let alternative = *pick(&mut random, &["less", "not-equal", "greater"]);
        let alpha = *pick(&mut random, &[0.01, 0.05, 0.1, 0.2]);
        let solve = i / COMMANDS.len() % 3;
        let sign = if alternative == "less" { -1.0 } else { 1.0 };
        let mut input = json!({ "alternative": alternative, "alpha": alpha, "sigma": between(&mut random, 0.2, 5.0) });
        let effects: Vec<f64> = match command {
            "one-proportion" | "two-proportions" => {
                let base = between(&mut random, 0.05, 0.95);
                input["hypothesized"] = json!(base);
                let shift = between(&mut random, 0.02, 0.3);
                vec![(base + sign * shift).clamp(0.001, 0.999), (base + sign * shift / 2.0).clamp(0.001, 0.999)]
            }
            "one-variance" | "two-variances" => {
                input["scale"] = json!(*pick(&mut random, &["stdev", "variance"]));
                input["method"] = json!(*pick(&mut random, &["f", "levene"]));
                let r = between(&mut random, 1.2, 3.0);
                if alternative == "less" { vec![1.0 / r, 0.9] } else { vec![r, 1.1] }
            }
            "one-way" => {
                input["levels"] = json!(*pick(&mut random, &[2.0, 3.0, 5.0, 8.0]));
                vec![between(&mut random, 0.2, 3.0)]
            }
            _ => vec![sign * between(&mut random, 0.1, 3.0)],
        };
        let least = if matches!(command, "one-z" | "one-proportion" | "two-proportions") { 1.0 } else { 2.0 };
        let sizes = vec![least + (between(&mut random, 0.0, 80.0)).round(), (between(&mut random, 3.0, 400.0)).round()];
        let powers = vec![between(&mut random, 0.5, 0.95), between(&mut random, 0.3, 0.99)];
        let empty: Vec<f64> = Vec::new();
        let (sizes, effects, powers) = match solve {
            0 => (sizes, effects, empty),
            1 => (empty, effects, powers),
            _ => (sizes, empty, powers),
        };
        input["sizes"] = json!(sizes);
        input["effects"] = json!(effects);
        input["powers"] = json!(powers);
        let label = format!("random {i}: {command} {input}");
        if !same(referee, command, &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let ok = [
        ("one-z", json!({ "sizes": [1e8], "effects": [1e-4, 1e-3], "powers": [], "sigma": 1, "alternative": "not-equal", "alpha": 0.05 })),
        (
            "two-t",
            json!({ "sizes": [2, 3, 1e6], "effects": [0.002, 5], "powers": [], "sigma": 1, "alternative": "greater", "alpha": 0.05 }),
        ),
        ("one-t", json!({ "sizes": [30], "effects": [-3], "powers": [], "sigma": 1, "alternative": "greater", "alpha": 0.05 })),
        ("one-t", json!({ "sizes": [], "effects": [1e-5], "powers": [0.9], "sigma": 1, "alternative": "not-equal", "alpha": 0.05 })),
        (
            "one-proportion",
            json!({ "sizes": [5], "effects": [], "powers": [0.999], "hypothesized": 0.5, "alternative": "greater", "alpha": 0.05 }),
        ),
        (
            "one-proportion",
            json!({ "sizes": [10000], "effects": [], "powers": [0.8], "hypothesized": 0.001, "alternative": "not-equal", "alpha": 0.05 }),
        ),
        (
            "two-proportions",
            json!({ "sizes": [], "effects": [0.51], "powers": [0.8], "hypothesized": 0.5, "alternative": "not-equal", "alpha": 0.05 }),
        ),
        (
            "one-variance",
            json!({ "sizes": [2, 1000], "effects": [], "powers": [0.6, 0.99], "scale": "stdev", "alternative": "not-equal", "alpha": 0.05 }),
        ),
        (
            "two-variances",
            json!({ "sizes": [], "effects": [1.05, 20], "powers": [0.9], "scale": "variance", "method": "levene", "alternative": "greater", "alpha": 0.05 }),
        ),
        ("one-way", json!({ "sizes": [2, 500], "effects": [], "powers": [0.8], "levels": 1000, "sigma": 1, "alpha": 0.05 })),
        ("one-way", json!({ "sizes": [], "effects": [0.05, 10], "powers": [0.8], "levels": 2, "sigma": 1, "alpha": 0.05 })),
    ];
    for (command, input) in ok {
        let label = format!("{command} {input}");
        if !same(referee, command, &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    let refused = [
        ("one-z", json!({ "sizes": [10], "effects": [1], "powers": [0.8], "sigma": 1, "alternative": "greater", "alpha": 0.05 })),
        ("one-t", json!({ "sizes": [1], "effects": [1], "powers": [], "sigma": 1, "alternative": "greater", "alpha": 0.05 })),
        (
            "one-proportion",
            json!({ "sizes": [10], "effects": [1.5], "powers": [], "hypothesized": 0.5, "alternative": "greater", "alpha": 0.05 }),
        ),
        (
            "one-variance",
            json!({ "sizes": [10], "effects": [-1], "powers": [], "scale": "stdev", "alternative": "greater", "alpha": 0.05 }),
        ),
        ("one-way", json!({ "sizes": [10], "effects": [1], "powers": [], "levels": 1, "sigma": 1, "alpha": 0.05 })),
    ];
    for (command, input) in refused {
        let label = format!("{command} {input}");
        if same(referee, command, &input, &label)? {
            return Err(format!("{label}: both engines gave a result"));
        }
    }
    Ok(())
}
