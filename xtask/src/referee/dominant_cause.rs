//! Components search, variables search and the concentration chart (P5): the Show-code Python
//! against the Rust engine, on the reference cases, seeded random searches (higher and lower
//! better, two to five readings a side, single and grouped swaps, capping runs, factorials of the
//! important ones) and concentration charts (zones with and without counts and areas, grids on the
//! data's range and on a given extent, exact and simulated p-values), and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("Dominant-cause tools: the reference cases", references),
    ("Dominant-cause tools: 120 seeded random searches and charts", random),
    ("Dominant-cause tools: the edges", edges),
];

const COMPONENTS: &str = "stat.dominant-cause.components-search";
const VARIABLES: &str = "stat.dominant-cause.variables-search";
const CONCENTRATION: &str = "stat.dominant-cause.concentration";

/// Whether both engines gave a result; an error if they disagree beyond rounding. The searches'
/// medians, ranges, limits and effects are in the data's units, held relative to the largest value
/// (a difference of values a billion off carries their rounding); every ratio, t and p-value relative
/// to itself. The concentration chart's counts are whole numbers and its shares exact ratios; its
/// p-values come from sums of probabilities, each term carrying its own rounding.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    let scale = worksheet
        .columns
        .iter()
        .flat_map(|column| column.values.iter())
        .filter_map(|cell| match cell {
            Some(statlab_data::worksheet::Value::Number(x)) => Some(x.abs()),
            _ => None,
        })
        .fold(0.0f64, f64::max);
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let size = a.abs().max(b.abs());
                    let relative = [".ratio", ".t", ".p", ".df", ".d2"].iter().any(|key| d.path.ends_with(key));
                    let allowed = if command == CONCENTRATION {
                        1e-11 * size.max(1e-300)
                    } else if relative {
                        1e-11 * size.max(1e-300)
                    } else {
                        1e-12 * scale.max(size)
                    };
                    !super::within(a, b, allowed)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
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

type Run = (Option<f64>, Option<String>, Option<f64>, Option<f64>);

/// A search's worksheet (stage, what was swapped, the two results) and settings.
fn search_case(runs: &[Run]) -> (Vec<Column>, Value) {
    let columns = vec![
        numeric("Stage", runs.iter().map(|r| r.0).collect()),
        text("Swapped", runs.iter().map(|r| r.1.clone()).collect()),
        numeric("Best", runs.iter().map(|r| r.2).collect()),
        numeric("Worst", runs.iter().map(|r| r.3).collect()),
    ];
    (columns, json!({ "stage": 0, "name": 1, "best": 2, "worst": 3 }))
}

fn search_command(kind: &str) -> &'static str {
    if kind == "variables" { VARIABLES } else { COMPONENTS }
}

/// Zones as text (or each row's zone missing), with optional counts and areas.
fn zones_case(
    zones: Vec<Option<String>>,
    counts: Option<Vec<Option<f64>>>,
    areas: Option<Vec<Option<f64>>>,
    sims: (u64, u64),
) -> (Vec<Column>, Value) {
    let mut columns = vec![text("Zone", zones)];
    let mut settings = json!({
        "layout": "zones", "zones": 0, "x": -1, "y": -1, "counts": -1, "areas": -1, "columns": 4, "rows": 3,
        "xFrom": null, "xTo": null, "yFrom": null, "yTo": null, "seed": sims.0, "simulations": sims.1,
    });
    if let Some(counts) = counts {
        settings["counts"] = json!(columns.len());
        columns.push(numeric("Count", counts));
    }
    if let Some(areas) = areas {
        settings["areas"] = json!(columns.len());
        columns.push(numeric("Area", areas));
    }
    (columns, settings)
}

/// Positions on a grid of `cells` (columns, rows), optionally with counts and the part's extent.
fn grid_case(
    xs: Vec<Option<f64>>,
    ys: Vec<Option<f64>>,
    cells: (usize, usize),
    counts: Option<Vec<Option<f64>>>,
    extent: Option<[f64; 4]>,
    sims: (u64, u64),
) -> (Vec<Column>, Value) {
    let mut columns = vec![numeric("X", xs), numeric("Y", ys)];
    let mut settings = json!({
        "layout": "grid", "zones": -1, "x": 0, "y": 1, "counts": -1, "areas": -1, "columns": cells.0, "rows": cells.1,
        "xFrom": null, "xTo": null, "yFrom": null, "yTo": null, "seed": sims.0, "simulations": sims.1,
    });
    if let Some(counts) = counts {
        settings["counts"] = json!(2);
        columns.push(numeric("Count", counts));
    }
    if let Some([x0, x1, y0, y1]) = extent {
        settings["xFrom"] = json!(x0);
        settings["xTo"] = json!(x1);
        settings["yFrom"] = json!(y0);
        settings["yTo"] = json!(y1);
    }
    (columns, settings)
}

fn floats(value: Option<&Value>) -> Option<Vec<Option<f64>>> {
    value.and_then(Value::as_array).map(|v| v.iter().map(Value::as_f64).collect())
}

fn references(referee: &mut Referee) -> Result<()> {
    let mut checked = 0;
    for case in reference("dominant-search.json")?["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let runs: Vec<Run> = case["input"]["runs"]
            .as_array()
            .ok_or("no runs")?
            .iter()
            .map(|r| (r["stage"].as_f64(), r["name"].as_str().map(str::to_owned), r["best"].as_f64(), r["worst"].as_f64()))
            .collect();
        let (columns, settings) = search_case(&runs);
        if check(referee, search_command(case["command"].as_str().unwrap_or_default()), columns, &settings, label)? {
            checked += 1;
        }
    }
    for case in reference("concentration-chart.json")?["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let sims = (input["seed"].as_u64().unwrap_or(1), input["simulations"].as_u64().unwrap_or(10000));
        let (columns, settings) = if input["layout"] == "zones" {
            let labels: Vec<String> =
                case["labels"].as_array().ok_or("no labels")?.iter().map(|l| l.as_str().unwrap_or("").to_owned()).collect();
            let zones =
                input["zones"]["of"].as_array().ok_or("no zones")?.iter().map(|z| z.as_u64().map(|i| labels[i as usize].clone())).collect();
            zones_case(zones, floats(input.get("counts")), floats(input.get("areas")), sims)
        } else {
            let extent = match (floats(input.get("xRange")), floats(input.get("yRange"))) {
                (Some(x), Some(y)) => Some([x[0].unwrap_or(0.0), x[1].unwrap_or(1.0), y[0].unwrap_or(0.0), y[1].unwrap_or(1.0)]),
                _ => None,
            };
            let cells = (input["columns"].as_u64().unwrap_or(1) as usize, input["rows"].as_u64().unwrap_or(1) as usize);
            grid_case(
                floats(input.get("x")).unwrap_or_default(),
                floats(input.get("y")).unwrap_or_default(),
                cells,
                floats(input.get("counts")),
                extent,
                sims,
            )
        };
        if check(referee, CONCENTRATION, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 25 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// A random search: `items` suspects, of which some matter and one may dominate, with `m`
/// readings a side, swapped one at a time or in halves, and a capping run of the important ones.
fn random_search(random: &mut impl Random, n: usize) -> Vec<Run> {
    let m = 2 + n % 4;
    let items = 3 + (random.next() * 8.0).floor() as usize;
    let (center, gap, noise) = ([50.0, 0.5, 2000.0][n % 3], [8.0, 0.2, 60.0][n % 3], [0.6, 0.015, 4.0][n % 3]);
    let decimals = [1, 3, 0][n % 3];
    let round = |value: f64| (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals);
    let higher = n % 2 == 0;
    let (good, bad) = if higher { (center + gap / 2.0, center - gap / 2.0) } else { (center - gap / 2.0, center + gap / 2.0) };
    // Each suspect's share of the gap: most none, one to four some, sometimes one all of it.
    let mut share = vec![0.0; items];
    let important = 1 + (random.next() * 4.0).floor() as usize;
    for k in 0..important.min(items) {
        share[(k * 3 + n) % items] = if important == 1 { 1.0 } else { 1.0 / important as f64 };
    }
    let mut runs: Vec<Run> =
        (0..m).map(|_| (Some(1.0), None, Some(round(good + noise * normal(random))), Some(round(bad + noise * normal(random))))).collect();
    let name = |i: usize| format!("S{}", i + 1);
    let swap = |members: &[usize], stage: f64, random: &mut dyn FnMut() -> f64| {
        let moved: f64 = members.iter().map(|&i| share[i]).sum::<f64>().min(1.0);
        let best = good + (bad - good) * moved;
        let worst = bad + (good - bad) * moved;
        let label = members.iter().map(|&i| name(i)).collect::<Vec<_>>().join(if n % 3 == 0 { " + " } else { ", " });
        (Some(stage), Some(label), Some(round(best + noise * random())), Some(round(worst + noise * random())))
    };
    let mut draw = || normal(random);
    if n % 5 == 4 && items >= 4 {
        let half = items / 2;
        let (first, second): (Vec<usize>, Vec<usize>) = ((0..half).collect(), (half..items).collect());
        runs.push(swap(&first, 2.0, &mut draw));
        runs.push(swap(&second, 2.0, &mut draw));
    }
    for i in 0..items {
        runs.push(swap(&[i], 2.0, &mut draw));
    }
    let chosen: Vec<usize> = (0..items).filter(|&i| share[i] > 0.0).collect();
    if n % 4 != 3 {
        runs.push(swap(&chosen, 3.0, &mut draw));
    }
    if n % 9 == 5 {
        runs[m].2 = None;
    }
    runs
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261225);
    let mut checked = 0;
    for n in 0..60 {
        let runs = random_search(&mut random, n);
        let (columns, settings) = search_case(&runs);
        let command = if n % 2 == 0 { COMPONENTS } else { VARIABLES };
        checked += usize::from(check(referee, command, columns, &settings, &format!("random search {n}"))?);
    }
    for n in 0..60 {
        let sims = (n as u64 + 1, [500u64, 2000, 10000][n % 3]);
        if n % 2 == 0 {
            let k = 2 + (random.next() * 12.0).floor() as usize;
            let weights: Vec<f64> = (0..k).map(|i| if i == n % k { 4.0 } else { 1.0 + random.next() }).collect();
            let total: f64 = weights.iter().sum();
            let defects = [8usize, 30, 120, 400][n % 4];
            let mut counts = vec![0.0; k];
            for _ in 0..defects {
                let mut u = random.next() * total;
                let mut zone = 0;
                while zone + 1 < k && u >= weights[zone] {
                    u -= weights[zone];
                    zone += 1;
                }
                counts[zone] += 1.0;
            }
            let names: Vec<Option<String>> = (0..k).map(|i| Some(format!("Zone {}", (b'A' + i as u8) as char))).collect();
            let areas = (n % 3 == 1).then(|| (0..k).map(|i| Some([1.0, 2.5, 0.5, 4.0][i % 4])).collect());
            let (columns, settings) = if n % 6 == 4 {
                // One row per defect.
                let rows: Vec<Option<String>> =
                    counts.iter().enumerate().flat_map(|(i, &c)| std::iter::repeat_n(names[i].clone(), c as usize)).collect();
                zones_case(rows, None, None, sims)
            } else {
                zones_case(names, Some(counts.into_iter().map(Some).collect()), areas, sims)
            };
            checked += usize::from(check(
                referee,
                CONCENTRATION,
                columns,
                &settings,
                &format!("random zones {n} ({k} zones, {defects} defects)"),
            )?);
        } else {
            let points = [12usize, 40, 150][n % 3];
            let (cx, cy) = (random.next(), random.next());
            let (mut xs, mut ys) = (Vec::new(), Vec::new());
            for i in 0..points {
                let near = i % 3 == 0;
                let x = if near { cx + 0.08 * normal(&mut random) } else { random.next() };
                let y = if near { cy + 0.08 * normal(&mut random) } else { random.next() };
                xs.push(Some((x * 1000.0).round() / 10.0));
                ys.push(Some((y * 500.0).round() / 10.0));
            }
            let cells = ([2, 3, 5, 4][n % 4], [2, 3, 1, 4][n % 4]);
            let extent = (n % 4 != 1).then_some([0.0, 100.0, 0.0, 50.0]);
            let counts = (n % 5 == 3).then(|| (0..points).map(|i| Some((1 + i % 3) as f64)).collect());
            let (columns, settings) = grid_case(xs, ys, cells, counts, extent, sims);
            checked += usize::from(check(
                referee,
                CONCENTRATION,
                columns,
                &settings,
                &format!("random grid {n} ({points} points, {}×{})", cells.0, cells.1),
            )?);
        }
    }
    if checked < 110 {
        return Err(format!("only {checked} of 120 random cases gave a result"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let base: [(f64, Option<&str>, f64, f64); 8] = [
        (1.0, None, 0.82, 0.31),
        (1.0, None, 0.79, 0.35),
        (1.0, None, 0.83, 0.33),
        (2.0, Some("A"), 0.63, 0.51),
        (2.0, Some("B"), 0.80, 0.34),
        (2.0, Some("C"), 0.62, 0.50),
        (2.0, Some("D"), 0.81, 0.33),
        (3.0, Some("A, C"), 0.34, 0.80),
    ];
    for (scale, shift, label) in
        [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off"), (1.0, 0.0, "plain")]
    {
        let runs: Vec<Run> =
            base.iter().map(|&(s, n, b, w)| (Some(s), n.map(str::to_owned), Some(shift + scale * b), Some(shift + scale * w))).collect();
        for command in [COMPONENTS, VARIABLES] {
            let (columns, settings) = search_case(&runs);
            check(referee, command, columns, &settings, &format!("search {label}"))?;
        }
    }
    // No noise in stage 1, stage 1 alone, a failing stage 1, too few readings.
    let cases: [(&str, Vec<Run>); 4] = [
        (
            "no noise",
            vec![
                (Some(1.0), None, Some(5.0), Some(3.0)),
                (Some(1.0), None, Some(5.0), Some(3.0)),
                (Some(2.0), Some("A".into()), Some(3.0), Some(5.0)),
            ],
        ),
        ("stage 1 alone", vec![(Some(1.0), None, Some(5.0), Some(3.0)), (Some(1.0), None, Some(5.2), Some(3.1))]),
        (
            "overlap",
            vec![
                (Some(1.0), None, Some(5.0), Some(4.9)),
                (Some(1.0), None, Some(4.0), Some(5.1)),
                (Some(2.0), Some("A".into()), Some(4.5), Some(4.6)),
            ],
        ),
        ("one reading", vec![(Some(1.0), None, Some(5.0), Some(3.0)), (Some(2.0), Some("A".into()), Some(3.0), Some(5.0))]),
    ];
    for (label, runs) in cases {
        let (columns, settings) = search_case(&runs);
        check(referee, COMPONENTS, columns, &settings, &format!("search: {label}"))?;
    }
    // Five important variables, and four with a combination missing.
    let mut many: Vec<Run> = (0..3).map(|i| (Some(1.0), None, Some(30.0 + 0.2 * i as f64), Some(20.0 - 0.2 * i as f64))).collect();
    for (i, name) in ["A", "B", "C", "D", "E", "F"].iter().enumerate() {
        let moved = if i < 5 { 2.5 } else { 0.0 };
        many.push((Some(2.0), Some((*name).into()), Some(30.0 - moved), Some(20.0 + moved)));
    }
    let (columns, settings) = search_case(&many);
    check(referee, VARIABLES, columns, &settings, "search: five important")?;
    many.retain(|run| run.1.as_deref() != Some("E"));
    let (columns, settings) = search_case(&many);
    check(referee, VARIABLES, columns, &settings, "search: four important")?;

    // The concentration chart: one zone, every defect in one zone, no defects, a billion off,
    // tiny and huge positions, and a grid of one cell.
    let z = |names: &[&str]| names.iter().map(|n| Some((*n).to_owned())).collect::<Vec<_>>();
    let (columns, settings) = zones_case(z(&["A", "B", "C"]), Some(vec![Some(0.0), Some(0.0), Some(7.0)]), None, (1, 1000));
    check(referee, CONCENTRATION, columns, &settings, "zones: all in one")?;
    let (columns, settings) = zones_case(z(&["A", "B"]), Some(vec![Some(0.0), Some(0.0)]), None, (1, 1000));
    check(referee, CONCENTRATION, columns, &settings, "zones: no defects")?;
    let (columns, settings) = zones_case(z(&["A"]), Some(vec![Some(5.0)]), None, (1, 1000));
    check(referee, CONCENTRATION, columns, &settings, "zones: one zone")?;
    let (columns, settings) = zones_case(
        z(&["A", "B", "C"]),
        Some(vec![Some(3.0), Some(4.0), Some(5.0)]),
        Some(vec![Some(1e-150), Some(2e-150), Some(1e-150)]),
        (1, 1000),
    );
    check(referee, CONCENTRATION, columns, &settings, "zones: areas near 1e-150")?;
    for (scale, shift, label) in [(1e150, 0.0, "near 1e150"), (1e-150, 0.0, "near 1e-150"), (1.0, 1e9, "a billion off")] {
        let xs: Vec<Option<f64>> = [0.1, 0.3, 0.35, 0.9, 0.95, 0.5, 0.52].iter().map(|v| Some(shift + scale * v)).collect();
        let ys: Vec<Option<f64>> = [0.2, 0.25, 0.8, 0.85, 0.9, 0.5, 0.1].iter().map(|v| Some(scale * v)).collect();
        let (columns, settings) = grid_case(xs.clone(), ys.clone(), (2, 2), None, None, (3, 1000));
        check(referee, CONCENTRATION, columns, &settings, &format!("grid {label}"))?;
        let (columns, settings) = grid_case(xs, ys, (3, 2), None, Some([shift, shift + scale, 0.0, scale]), (3, 1000));
        check(referee, CONCENTRATION, columns, &settings, &format!("grid {label}, given extent"))?;
    }
    let (columns, settings) = grid_case(vec![Some(1.0), Some(1.0)], vec![Some(2.0), Some(2.0)], (2, 2), None, None, (1, 1000));
    check(referee, CONCENTRATION, columns, &settings, "grid: every point in one place")?;
    Ok(())
}
