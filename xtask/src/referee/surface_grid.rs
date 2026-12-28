//! Graph › 3D plots › Contour plot, 3D surface plot and 3D wireframe plot: the Show-code Python,
//! which builds the grid with `math.fsum` as the engine does, against the Rust engine, on the
//! reference datasets, seeded random grids (with repeats and missing values) and scattered rows,
//! and the edges: a flat response, two values of each setting, values near 1e±200, a billion off,
//! more than 101 values of X and the refusals.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("contour, surface and wireframe plots: the reference datasets", references),
    ("contour, surface and wireframe plots: 40 seeded grids and scattered rows", random),
    ("contour, surface and wireframe plots: flat, far and refused data", edges),
];

const COMMANDS: [&str; 3] = ["graph.3d.contour", "graph.3d.surface", "graph.3d.wireframe"];

/// The rows of one plot.
struct Data {
    x: Vec<Option<f64>>,
    y: Vec<Option<f64>>,
    z: Vec<Option<f64>>,
}

/// Whether both engines drew it; an error if they disagree past a few units in the last place of
/// the largest |Z| (a mesh node's weighted mean, whose sums are correctly rounded in both, can
/// still part in its last bit where the weights round differently).
fn plot(referee: &mut Referee, command: &str, data: &Data, mesh: usize, levels: usize, label: &str) -> Result<bool> {
    let scale = data.z.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()));
    let columns = vec![numeric("Z", data.z.clone()), numeric("Y", data.y.clone()), numeric("X", data.x.clone())];
    let settings = json!({ "z": 0, "y": 1, "x": 2, "mesh": mesh, "levels": levels });
    let worksheet = sheet(columns);
    read(command, &worksheet, &settings, label)?;
    match referee.verdict(command, &worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    // The levels, the nodes and the rows are the same doubles in both.
                    let exact = [".levels[", ".xs[", ".ys[", ".points["].iter().any(|key| d.path.contains(key));
                    exact || !super::within(a, b, 8.0 * f64::EPSILON * scale)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &statlab_data::worksheet::Worksheet, settings: &Value, label: &str) -> Result<()> {
    let run =
        analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn column(value: &Value) -> Vec<Option<f64>> {
    value.as_array().into_iter().flatten().map(Value::as_f64).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("surface-plots.json")?;
    let datasets = &refs["datasets"];
    let cases = refs["cases"].as_array().ok_or("no cases")?;
    for (k, case) in cases.iter().enumerate() {
        let label = case["name"].as_str().unwrap_or_default();
        let set = &datasets[case["dataset"].as_str().unwrap_or_default()];
        let data = Data { x: column(&set["x"]), y: column(&set["y"]), z: column(&set["z"]) };
        let mesh = case["mesh"].as_u64().unwrap_or(25) as usize;
        let levels = case["levels"].as_u64().unwrap_or(0) as usize;
        let command = COMMANDS[k % COMMANDS.len()];
        let levels = if command == "graph.3d.wireframe" { 0 } else { levels };
        if !plot(referee, command, &data, mesh, levels, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    if cases.len() < 10 {
        return Err(format!("only {} reference cases", cases.len()));
    }
    Ok(())
}

/// Values as a person types them: rounded to a few decimals.
fn typed(value: f64, decimals: i32) -> f64 {
    (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals)
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261230);
    for n in 0..40 {
        let decimals = [1, 2, 3][n % 3];
        let center = [0.0, 50.0, 1e4, -3.0][n % 4];
        let bend = (random.next() - 0.5) * 4.0;
        let truth = |x: f64, y: f64, random: &mut dyn Random| center + 2.0 * x - y + bend * x * y - x * x + 0.3 * (random.next() - 0.5);
        let mut data = Data { x: Vec::new(), y: Vec::new(), z: Vec::new() };
        let grid = n % 2 == 0;
        if grid {
            // A grid of 2 to 8 values of X by 2 to 8 of Y, some pairings measured twice, rows out of order.
            let (nx, ny) = (2 + n % 7, 2 + (n / 2) % 7);
            let repeats = 1 + n % 3;
            let mut rows = Vec::new();
            for i in 0..nx {
                for j in 0..ny {
                    let times = if (i + j) % 2 == 0 { repeats } else { 1 };
                    for _ in 0..times {
                        let (x, y) = (i as f64 * 0.5 + 10.0, j as f64 * 1.25 - 2.0);
                        rows.push((x, y, typed(truth(x - 10.0, y, &mut random), decimals)));
                    }
                }
            }
            let mut order: Vec<usize> = (0..rows.len()).collect();
            for i in (1..order.len()).rev() {
                order.swap(i, (random.next() * (i + 1) as f64).floor() as usize);
            }
            for k in order {
                data.x.push(Some(rows[k].0));
                data.y.push(Some(rows[k].1));
                data.z.push(Some(rows[k].2));
            }
        } else {
            // 5 to 40 scattered rows, a few on the same spot.
            let count = 5 + n % 36;
            for k in 0..count {
                let (x, y) = if k > 2 && k % 7 == 0 {
                    (data.x[0].unwrap_or(0.0), data.y[0].unwrap_or(0.0))
                } else {
                    (typed(random.next() * 4.0 - 2.0, 2), typed(random.next() * 3.0, 2))
                };
                data.x.push(Some(x));
                data.y.push(Some(y));
                data.z.push(Some(typed(truth(x, y, &mut random), decimals)));
            }
        }
        if n % 5 == 3 {
            data.z[1] = None;
            data.x.push(Some(1.0));
            data.y.push(None);
            data.z.push(Some(5.0));
        }
        let command = COMMANDS[n % 3];
        let mesh = [25, 2, 10, 51, 100][n % 5];
        let levels = if command == "graph.3d.wireframe" { 0 } else { n % 7 };
        let label = format!(
            "random {n} ({}, {} rows, {command}, mesh {mesh}, {levels} levels)",
            if grid { "grid" } else { "scattered" },
            data.z.len()
        );
        if !plot(referee, command, &data, mesh, levels, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let grid = |z: &[f64]| Data {
        x: [1.0, 2.0, 3.0, 1.0, 2.0, 3.0].map(Some).to_vec(),
        y: [5.0, 5.0, 5.0, 7.0, 7.0, 7.0].map(Some).to_vec(),
        z: z.iter().map(|&v| Some(v)).collect(),
    };
    let scattered = |z: &[f64]| Data {
        x: [0.0, 1.0, 0.3, 0.8, 0.5].map(Some).to_vec(),
        y: [0.0, 0.2, 1.0, 0.9, 0.4].map(Some).to_vec(),
        z: z.iter().map(|&v| Some(v)).collect(),
    };
    let base = [3.1, 4.7, 2.2, 5.9, 6.4, 1.8];
    for command in COMMANDS {
        let levels = if command == "graph.3d.wireframe" { 0 } else { 4 };
        plot(referee, command, &grid(&[7.5; 6]), 25, levels, &format!("{command}: a flat grid"))?;
        plot(referee, command, &scattered(&[2.0; 5]), 12, 0, &format!("{command}: flat scattered rows"))?;
        for (scale, shift, what) in [(1e200, 0.0, "near 1e200"), (1e-200, 0.0, "near 1e-200"), (1.0, 1e9, "a billion off")] {
            let z: Vec<f64> = base.iter().map(|v| v * scale + shift).collect();
            for (data, kind) in [(grid(&z), "grid"), (scattered(&z[..5]), "scattered")] {
                let label = format!("{command}: a {kind} {what}");
                if !plot(referee, command, &data, 7, 0, &label)? {
                    return Err(format!("{label}: both engines refused it"));
                }
            }
        }
        // 102 values of X: too many for a grid, so it is spread over the mesh.
        let wide = Data {
            x: (0..102).map(|i| Some(f64::from(i))).collect(),
            y: (0..102).map(|i| Some(f64::from(i % 3))).collect(),
            z: (0..102).map(|i| Some(f64::from(i * i % 17))).collect(),
        };
        plot(referee, command, &wide, 20, 0, &format!("{command}: 102 values of X"))?;
        // Refused by both: two rows, one value of Y, and an infinite range.
        let refused = [
            Data { x: vec![Some(1.0), Some(2.0)], y: vec![Some(1.0), Some(2.0)], z: vec![Some(1.0), Some(2.0)] },
            Data { x: vec![Some(1.0), Some(2.0), Some(3.0)], y: vec![Some(4.0); 3], z: vec![Some(1.0), Some(2.0), Some(3.0)] },
            Data {
                x: vec![Some(-1e308), Some(1e308), Some(0.0)],
                y: vec![Some(0.0), Some(1.0), Some(2.0)],
                z: vec![Some(1.0), Some(2.0), Some(3.0)],
            },
        ];
        for (k, data) in refused.iter().enumerate() {
            if plot(referee, command, data, 25, 0, &format!("{command}: refused case {k}"))? {
                return Err(format!("{command}: refused case {k} was drawn"));
            }
        }
    }
    Ok(())
}
