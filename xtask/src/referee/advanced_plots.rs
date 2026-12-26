//! Graph › Advanced plots › Parallel coordinates plot, Binned scatterplot and Wafer plot (P10): the
//! Show-code Python against the Rust engine, on the reference cases, seeded random worksheets with
//! missing values, and the edges: flat columns, values near 1e±140, a billion off and the refusals.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, Verdict, none, numbers, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("parallel coordinates plot: the reference cases", parallel_references),
    ("parallel coordinates plot: 40 seeded worksheets", parallel_random),
    ("binned scatterplot: the reference cases", binned_references),
    ("binned scatterplot: 40 seeded worksheets", binned_random),
    ("wafer plot: the reference cases", wafer_references),
    ("wafer plot: 40 seeded wafers", wafer_random),
    ("parallel, binned and wafer plots: far, flat and refused data", edges),
];

const PARALLEL: &str = "graph.advanced.parallel";
const BINNED: &str = "graph.advanced.binned-scatterplot";
const WAFER: &str = "graph.advanced.wafer";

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

/// Whether both engines drew it; an error where they disagree to 12 digits, but for what `rounding`
/// lets through: values that are small differences of large ones.
fn drawn(
    referee: &mut Referee,
    command: &str,
    columns: Vec<Column>,
    settings: &Value,
    label: &str,
    rounding: impl Fn(&str, f64, f64) -> bool,
) -> Result<bool> {
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<Difference> = found
                .into_iter()
                .filter(|d| match (d.python.as_f64(), d.rust.as_f64()) {
                    (Some(a), Some(b)) => !rounding(&d.path, a, b),
                    _ => true,
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn values(value: &Value) -> Vec<Option<f64>> {
    value.as_array().into_iter().flatten().map(Value::as_f64).collect()
}

/// The largest size of a column's values.
fn largest(values: &[Option<f64>]) -> f64 {
    values.iter().flatten().fold(0.0, |most, v| most.max(v.abs()))
}

/// A column of names from places in a list.
fn named(name: &str, places: &Value, prefix: &str) -> Column {
    text(name, places.as_array().into_iter().flatten().map(|v| v.as_u64().map(|k| format!("{prefix}{k}"))).collect())
}

/// The plot of a list of axes: the settings the dialog sends, and the slack its places on the axes,
/// correlations and means take: the rounding of the values themselves against their spread.
fn parallel(referee: &mut Referee, input: &Value, label: &str) -> Result<bool> {
    let axes = input["axes"].as_array().ok_or("no axes")?;
    let data: Vec<Vec<Option<f64>>> = axes.iter().map(|axis| values(&axis["values"])).collect();
    let mut columns: Vec<Column> = data.iter().enumerate().map(|(k, v)| numeric(&format!("X{k}"), v.clone())).collect();
    let flipped: Vec<usize> = (0..axes.len()).filter(|&k| axes[k]["flipped"] == json!(true)).collect();
    let grouped = input["groups"].is_array();
    if grouped {
        columns.push(named("Group", &input["groups"], "g"));
    }
    let settings = json!({
        "columns": (0..axes.len()).collect::<Vec<_>>(), "scale": input["scale"], "flipped": flipped,
        "group": if grouped { axes.len() as i64 } else { -1 },
        "top": input["top"].as_u64().map(|k| format!("g{k}")),
    });
    // An axis's values are exact to an ulp of the largest; what is worked from their differences
    // keeps that much of the spread.
    let relative = data
        .iter()
        .map(|column| {
            let held: Vec<f64> = column.iter().flatten().copied().collect();
            let spread = held.iter().fold(f64::MIN, |a, &b| a.max(b)) - held.iter().fold(f64::MAX, |a, &b| a.min(b));
            if spread > 0.0 { largest(column) / spread * f64::EPSILON } else { 0.0 }
        })
        .fold(1e-15, f64::max);
    drawn(referee, PARALLEL, columns, &settings, label, |path, a, b| {
        let place = [".at[", ".r", ".shown"].iter().any(|key| path.contains(key));
        place && (a - b).abs() <= 64.0 * relative
    })
}

fn parallel_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("parallel-coordinates.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        if !parallel(referee, &case["input"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// Values as a person types them: rounded to a few decimals.
fn typed(value: f64, decimals: i32) -> f64 {
    (value * 10f64.powi(decimals)).round() / 10f64.powi(decimals)
}

/// A normal draw by the sum of twelve uniforms, enough for a scatter.
fn scatter(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn parallel_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270104);
    for n in 0..40 {
        let (axes, rows, groups) = (2 + n % 7, 4 + (n * 13) % 90, n % 5);
        let scale = ["range", "z", "common"][n % 3];
        let group_of: Vec<usize> =
            (0..rows).map(|i| if i < groups { i } else { (random.next() * groups.max(1) as f64) as usize }).collect();
        let hidden: Vec<f64> = (0..rows).map(|i| scatter(&mut random) + 1.5 * (group_of[i] % 3) as f64).collect();
        let mut input = Vec::new();
        for k in 0..axes {
            let weight = [1.0, -0.8, 0.0, 0.4][k % 4];
            let (center, spread) = [(10.0, 1.0), (250.0, 12.0), (0.0, 0.05)][(k + n) % 3];
            let column: Vec<Value> = (0..rows)
                .map(|i| {
                    let v = typed(center + spread * (weight * hidden[i] + 0.6 * scatter(&mut random)), 3);
                    if n % 4 == 1 && random.next() < 0.1 && i > 1 { Value::Null } else { json!(v) }
                })
                .collect();
            input.push(json!({ "values": column, "flipped": (k + n) % 5 == 2 }));
        }
        let top = if groups > 0 && n % 2 == 0 { json!(n % groups) } else { Value::Null };
        let groups_of = if groups > 0 { json!(group_of) } else { Value::Null };
        let label = format!("random {n} ({axes} axes, {rows} rows, {groups} groups, {scale})");
        if !parallel(referee, &json!({ "axes": input, "scale": scale, "groups": groups_of, "top": top }), &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// The bins of X and Y by a case's settings.
fn binned(referee: &mut Referee, x: &[Option<f64>], y: &[Option<f64>], settings: &Value, label: &str) -> Result<bool> {
    let mut settings = settings.clone();
    settings["x"] = json!(0);
    settings["y"] = json!(1);
    if settings.get("scale").is_none() {
        settings["scale"] = json!("log");
    }
    let (across, up) = (largest(x), largest(y));
    let columns = vec![numeric("X", x.to_vec()), numeric("Y", y.to_vec())];
    drawn(referee, BINNED, columns, &settings, label, |path, a, b| {
        let off = (a - b).abs();
        // The line's intercept and slope and the strips' means and errors are sums that cancel.
        let intercept = path.contains("intercept") && off <= 1e-13 * a.abs().max(b.abs()).max(up);
        let held = (path.contains(".r") || path.contains("slope")) && off <= 1e-13 * (1.0 + a.abs());
        let mean = (path.contains("mean") || path.contains(".y")) && off <= 16.0 * f64::EPSILON * up;
        intercept || held || mean || (path.contains(".x") && off <= 16.0 * f64::EPSILON * across)
    })
}

fn binned_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("binned-scatterplot.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let data = match case["dataset"].as_str() {
            Some(name) => &refs["datasets"][name],
            None => case,
        };
        if !binned(referee, &values(&data["x"]), &values(&data["y"]), &case["settings"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn binned_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270105);
    for n in 0..40 {
        let rows = [12, 60, 400, 1500][n % 4];
        let (center, spread) = [(31.0, 2.0), (0.0, 1.0), (5000.0, 80.0)][n % 3];
        let slope = [0.8, -1.5, 0.0][(n / 2) % 3];
        let decimals = [1, 2, 4][n % 3];
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for i in 0..rows {
            let u = scatter(&mut random);
            x.push(Some(typed(center + spread * u, decimals)));
            y.push((n % 6 != 5 || i % 9 != 4).then(|| typed(slope * u + 0.7 * scatter(&mut random), 3)));
        }
        let (shape, rule) = (["rectangles", "hexagons"][n % 2], ["auto", "count", "width"][(n / 3) % 3]);
        let mut settings = json!({
            "shape": shape, "rule": rule, "xBins": null, "yBins": null,
            "xWidth": null, "yWidth": null, "xStart": null, "yStart": null, "means": n % 3 != 1,
        });
        match settings["rule"].as_str() {
            Some("count") => {
                settings["xBins"] = json!(1 + n % 30);
                settings["yBins"] = json!(2 + n % 17);
            }
            Some("width") => {
                settings["xWidth"] = json!(typed(spread * 0.4, 2));
                settings["yWidth"] = json!(0.3);
                if n % 2 == 0 {
                    settings["xStart"] = json!(typed(center + 0.1 * spread, 1));
                }
            }
            _ => {}
        }
        let label = format!("random {n} ({rows} rows, {}, {})", settings["shape"], settings["rule"]);
        if !binned(referee, &x, &y, &settings, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// The map of a case's sites, by the settings the dialog sends.
fn wafer(referee: &mut Referee, input: &Value, label: &str) -> Result<bool> {
    let by_code = input["codes"].is_array();
    let (x, y) = (values(&input["x"]), values(&input["y"]));
    let mut columns = vec![numeric("X", x), numeric("Y", y)];
    let mut size = 0.0;
    let mut pass = Value::Null;
    if by_code {
        columns.push(named("Bin", &input["codes"], "c"));
        let passing: Vec<String> = input["passes"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, good)| **good == json!(true))
            .map(|(k, _)| format!("c{k}"))
            .collect();
        pass = json!(passing.join("; "));
    } else {
        let measured = values(&input["values"]);
        size = largest(&measured);
        columns.push(numeric("Value", measured));
    }
    let wafers = input["wafers"].is_array();
    if wafers {
        columns.push(named("Wafer", &input["wafers"], "W"));
    }
    let settings = json!({
        "x": 0, "y": 1, "measure": if by_code { "code" } else { "value" }, "value": 2, "pass": pass, "wafer": if wafers { 3 } else { -1 },
        "layout": input["layout"], "diameter": input["diameter"], "notch": "bottom", "exclusion": input["exclusion"], "rings": input["rings"],
        "scale": "sequential", "target": null, "smooth": input["smooth"],
    });
    drawn(referee, WAFER, columns, &settings, label, |path, a, b| {
        let off = (a - b).abs();
        // The patterns and the means are worked from the values' departures, exact to their rounding;
        // the direction of a tilt and the tests from ratios of those.
        let level = ["shading", "mean", "value", "size", "sd", "bySigma", "byRange"].iter().any(|key| path.contains(key));
        (level && off <= 64.0 * f64::EPSILON * size.max(if path.contains("by") { 100.0 } else { 0.0 }))
            || (path.contains("direction") && off <= 1e-8)
            || ((path.ends_with(".f") || path.ends_with(".p")) && off <= 1e-9 * a.abs().max(b.abs()))
    })
}

fn wafer_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("wafer-plot.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        if !wafer(referee, &case["input"], label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn wafer_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270106);
    for n in 0..40 {
        let by_code = n % 3 == 2;
        let wafers = [0, 0, 3, 5][n % 4];
        let step = [15.0, 20.0, 31.5, 40.0][n % 4];
        let (bowl, tilt) = ([-2.0, 0.0, 1.0][n % 3], [0.0, 1.5][n % 2]);
        let (mut x, mut y, mut held, mut names) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for w in 0..wafers.max(1) {
            for i in -6..=6 {
                for j in -6..=6 {
                    let (a, b) = (f64::from(i) * step, f64::from(j) * step);
                    let r = a.hypot(b) / 100.0;
                    if r > 0.97 || (n % 7 == 3 && random.next() < 0.05) {
                        continue;
                    }
                    x.push(a);
                    y.push(b);
                    names.push(w);
                    held.push(if by_code {
                        let bad = random.next() < 0.08 + if r > 0.7 { 0.25 } else { 0.0 };
                        json!(if bad { 1 + usize::from(random.next() < 0.3) } else { 0 })
                    } else if n % 5 == 1 && random.next() < 0.04 {
                        Value::Null
                    } else {
                        json!(typed(100.0 + bowl * r * r + tilt * a / 100.0 + 0.4 * scatter(&mut random), 2))
                    });
                }
            }
        }
        let exclusion = [0.0, 5.0, 12.5][n % 3];
        let input = json!({
            "x": x, "y": y, "values": if by_code { Value::Null } else { json!(held) }, "codes": if by_code { json!(held) } else { Value::Null },
            "passes": [true, false, false], "wafers": if wafers > 0 { json!(names) } else { Value::Null },
            "layout": if n % 8 < 4 { "each" } else { "stack" }, "diameter": if n % 5 == 0 { Value::Null } else { json!(200) },
            "exclusion": exclusion, "rings": 1 + n % 6, "smooth": !by_code && n % 4 == 0,
        });
        let label = format!("random {n} ({} rows, {wafers} wafers, {})", x.len(), if by_code { "codes" } else { "values" });
        if !wafer(referee, &input, &label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let quiet = |_: &str, _: f64, _: f64| false;
    let automatic = json!({
        "shape": "rectangles", "rule": "auto", "xBins": null, "yBins": null, "xWidth": null, "yWidth": null, "xStart": null, "yStart": null,
        "means": true, "scale": "linear", "x": 0, "y": 1,
    });
    // Refused by both: an axis with no value, X all alike, bins too narrow, and two sites.
    let empty = vec![numbers("A", &[1.0, 2.0]), numeric("B", vec![None, None])];
    let settings = json!({ "columns": [0, 1], "scale": "range", "flipped": [], "group": -1, "top": null });
    let mut refused = vec![(PARALLEL, empty, settings, "an axis with no value")];
    refused.push((BINNED, vec![numbers("X", &[3.0; 4]), numbers("Y", &[1.0, 2.0, 3.0, 4.0])], automatic.clone(), "X all alike"));
    let mut narrow = automatic;
    narrow["rule"] = json!("width");
    narrow["xWidth"] = json!(0.001);
    narrow["yWidth"] = json!(1);
    refused.push((BINNED, vec![numbers("X", &[1.0, 2.0, 3.0]), numbers("Y", &[1.0, 2.0, 3.0])], narrow, "bins too narrow"));
    let map = json!({
        "x": 0, "y": 1, "measure": "value", "value": 2, "pass": null, "wafer": -1, "layout": "each", "diameter": null, "notch": "bottom",
        "exclusion": 0, "rings": 3, "scale": "sequential", "target": null, "smooth": false,
    });
    let sites = |x: &[f64]| vec![numbers("X", x), numbers("Y", &vec![0.0; x.len()]), numbers("Z", &vec![1.0; x.len()])];
    refused.push((WAFER, sites(&[0.0, 10.0]), map.clone(), "two sites"));
    refused.push((WAFER, sites(&[0.0, 10.0, 200.0]), map.clone(), "a site past 300 mm"));
    let mut small = map;
    small["diameter"] = json!(50);
    refused.push((WAFER, sites(&[0.0, 10.0, 30.0]), small, "a site outside the diameter"));
    for (command, columns, settings, what) in refused {
        let label = format!("{command}: {what}");
        if drawn(referee, command, columns, &settings, &label, quiet)? {
            return Err(format!("{label} was drawn"));
        }
    }
    Ok(())
}
