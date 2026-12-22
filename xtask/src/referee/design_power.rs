//! Stat › Power and Sample Size for 2-level factorial and Plackett-Burman designs: the Show-code
//! Python (SciPy's noncentral t, by quadrature in logarithms as the tests' power, and brentq)
//! against the Rust engine on the reference cases, seeded random designs (full and fractional
//! factorials of every order, Plackett-Burman designs, center points, blocks, the curvature term,
//! levels of 1% to 20%, solving for power, replicates or effects) and the edges: no error left, a
//! target below α, effects far past the scatter and far below it, and settings both refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::doe_design::{PB_RUNS, TwoLevel};

use super::{Referee, Test, Verdict, none, reference, sheet};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("design power: the reference cases", references),
    ("design power: 40 seeded random designs", random_settings),
    ("design power: no error left, targets out of reach, refusals", edges),
];

/// The command and its settings for an engine input of corner points and model terms: a
/// Plackett-Burman design when the corner points are one of its sizes, else the factorial whose
/// factors and order estimate that many terms.
fn settings(input: &Value) -> Result<(&'static str, Value)> {
    let corners = input["corners"].as_u64().ok_or("no corner points")? as usize;
    let terms = input["terms"].as_u64().ok_or("no terms")? as usize;
    let mut s = json!({
        "replicates": input["replicates"], "effects": input["effects"], "powers": input["powers"],
        "centers": input["centers"], "blocks": input["blocks"], "curvature": input["curvature"],
        "sigma": input["sigma"], "alpha": input["alpha"], "corners": corners,
    });
    if PB_RUNS.contains(&corners) {
        s["factors"] = json!(terms);
        return Ok(("plackett-burman", s));
    }
    for k in 2..=15 {
        let Some(design) = TwoLevel::of(k, corners) else { continue };
        if let Some(order) = (1..=k).find(|&order| design.model_terms(order) == terms) {
            s["factors"] = json!(k);
            s["order"] = json!(order);
            return Ok(("factorial", s));
        }
    }
    Err(format!("no factorial of {corners} corner points estimates {terms} terms"))
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, command: &str, settings: &Value, label: &str) -> Result<bool> {
    let id = format!("stat.power.{command}");
    match referee.verdict(&id, &sheet(vec![]), settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => none(&found, label).map(|()| true),
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("design-power.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["label"].as_str().unwrap_or_default();
        let (command, settings) = settings(&case["input"]).map_err(|error| format!("{label}: {error}"))?;
        if !same(referee, command, &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn pick<'a, T>(random: &mut impl Random, items: &'a [T]) -> &'a T {
    &items[((random.next() * items.len() as f64) as usize).min(items.len() - 1)]
}

/// A number with a few significant digits, between `lo` and `hi`.
fn between(random: &mut impl Random, lo: f64, hi: f64) -> f64 {
    let x = lo + (hi - lo) * random.next();
    (x * 1000.0).round() / 1000.0
}

fn random_settings(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261222);
    for i in 0..40 {
        let factorial = i % 2 == 0;
        let mut s = json!({
            "centers": *pick(&mut random, &[0.0, 0.0, 1.0, 3.0, 6.0]),
            "blocks": random.next() < 0.3,
            "curvature": random.next() < 0.8,
            "alpha": *pick(&mut random, &[0.01, 0.05, 0.1, 0.2]),
            "sigma": between(&mut random, 0.1, 10.0),
        });
        let (command, k) = if factorial {
            let k = 2 + (random.next() * 6.0) as usize;
            let choices = TwoLevel::run_choices(k);
            let corners = *pick(&mut random, &choices);
            let order = 1 + (random.next() * k.min(3) as f64) as usize;
            s["corners"] = json!(corners);
            s["order"] = json!(order);
            ("factorial", k)
        } else {
            let corners = *pick(&mut random, &PB_RUNS);
            let k = 2 + (random.next() * (corners - 2) as f64) as usize;
            s["corners"] = json!(corners);
            ("plackett-burman", k)
        };
        s["factors"] = json!(k);
        let sigma = s["sigma"].as_f64().unwrap_or(1.0);
        let replicates = vec![1.0 + (random.next() * 3.0).floor(), 2.0 + (random.next() * 6.0).floor()];
        let effects = vec![sigma * between(&mut random, 0.2, 3.0), sigma * between(&mut random, 0.5, 2.0)];
        let powers = vec![between(&mut random, 0.5, 0.95), between(&mut random, 0.3, 0.99)];
        let empty: Vec<f64> = Vec::new();
        let (replicates, effects, powers) = match i / 2 % 3 {
            0 => (replicates, effects, empty),
            1 => (empty, effects, powers),
            _ => (replicates, empty, powers),
        };
        s["replicates"] = json!(replicates);
        s["effects"] = json!(effects);
        s["powers"] = json!(powers);
        let label = format!("random {i}: {command} {s}");
        if !same(referee, command, &s, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base = |extra: Value| {
        let mut s = json!({ "centers": 0, "blocks": false, "curvature": true, "sigma": 1, "alpha": 0.05, "powers": [] });
        for (key, value) in extra.as_object().into_iter().flatten() {
            s[key] = value.clone();
        }
        s
    };
    let ok = [
        // A full model of 2³ in one copy leaves nothing for the error; with a second copy, 7.
        ("factorial", base(json!({ "factors": 3, "corners": 8, "order": 3, "replicates": [1, 2], "effects": [1, 3] }))),
        // A target below the level, and one that needs more copies than the search allows.
        (
            "factorial",
            base(json!({ "factors": 3, "corners": 8, "order": 2, "replicates": [], "effects": [1e-4, 2], "powers": [0.03, 0.9] })),
        ),
        ("factorial", base(json!({ "factors": 2, "corners": 4, "order": 1, "replicates": [1, 2], "effects": [], "powers": [0.04, 0.99] }))),
        ("factorial", base(json!({ "factors": 15, "corners": 16, "order": 1, "replicates": [1, 50], "effects": [0.5, 40] }))),
        ("factorial", base(json!({ "factors": 6, "corners": 64, "order": 6, "replicates": [1, 2], "effects": [1] }))),
        ("plackett-burman", base(json!({ "factors": 47, "corners": 48, "replicates": [1, 2], "effects": [1e6, 0.01] }))),
        ("plackett-burman", base(json!({ "factors": 11, "corners": 12, "replicates": [1000000], "effects": [], "powers": [0.5] }))),
        (
            "plackett-burman",
            base(
                json!({ "factors": 5, "corners": 12, "replicates": [], "effects": [3], "powers": [0.999999], "centers": 10, "blocks": true }),
            ),
        ),
    ];
    for (command, s) in ok {
        let label = format!("{command} {s}");
        if !same(referee, command, &s, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    let refused = [
        ("factorial", base(json!({ "factors": 3, "corners": 8, "order": 2, "replicates": [2], "effects": [1], "powers": [0.8] }))),
        ("factorial", base(json!({ "factors": 3, "corners": 8, "order": 2, "replicates": [2], "effects": [0] }))),
        ("factorial", base(json!({ "factors": 3, "corners": 8, "order": 2, "replicates": [2], "effects": [1], "sigma": 0 }))),
        ("plackett-burman", base(json!({ "factors": 5, "corners": 12, "replicates": [0], "effects": [1] }))),
    ];
    for (command, s) in refused {
        let label = format!("{command} {s}");
        if same(referee, command, &s, &label)? {
            return Err(format!("{label}: both engines gave a result"));
        }
    }
    Ok(())
}
