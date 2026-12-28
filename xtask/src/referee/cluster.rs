//! Cluster observations and Cluster variables (P9): the Show-code Python against the Rust engine,
//! on the reference cases, seeded random worksheets (every distance and linkage, standardized or
//! not, by a number of clusters or a similarity level, with labels and missing values) and the
//! edges (identical rows, one row per cluster, values near 1e±150 and a billion off).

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
    ("Cluster observations and variables: the reference cases", references),
    ("Cluster observations and variables: 80 seeded random worksheets", random),
    ("Cluster observations and variables: the edges", edges),
];

const OBSERVATIONS: &str = "stat.multivariate.cluster-observations";
const VARIABLES: &str = "stat.multivariate.cluster-variables";
const DISTANCES: [&str; 5] = ["euclidean", "squaredEuclidean", "manhattan", "pearson", "squaredPearson"];
const LINKAGES: [&str; 7] = ["single", "complete", "average", "centroid", "median", "mcquitty", "ward"];

/// Whether both engines gave a result; an error if they disagree beyond rounding. Distances, sums
/// of squares and distances from centroids are held to 12 digits of the largest distance between
/// two items (centroid and median linkage subtract, so a small join carries the rounding of the
/// large ones); centroids and means to 12 digits of the data's size; similarities to 1e-9 on their
/// scale of 100.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    let output = read(command, &worksheet, settings, label)?;
    let dmax = output.as_ref().and_then(|o| o["dMax"].as_f64()).unwrap_or(0.0).abs();
    let standardized = settings["standardize"].as_bool() == Some(true);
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
                    let path = d.path.as_str();
                    let allowed = if path.contains("similarity") {
                        1e-9
                    } else if path.contains("correlations") {
                        1e-12
                    } else if ["centroids", "grand", "means", "grandMeans", "sds"].iter().any(|key| path.contains(key)) {
                        1e-12 * size.max(if standardized && !path.contains("eans") && !path.contains("sds") { 1.0 } else { scale })
                    } else {
                        // Distances: the joins, dMax, the distances between centroids, the sums of
                        // squares and the distances from the centroids.
                        let wss = path.contains("wss");
                        1e-12 * size.max(if wss { dmax * dmax.max(1.0) } else { dmax })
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
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<Option<Value>> {
    let run =
        analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(None) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(serde_json::from_str(&output).ok()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// The columns as a worksheet, with a column of labels for observations, and the dialog's settings.
fn study(command: &str, data: &[Vec<Option<f64>>], options: &Value) -> (Vec<Column>, Value) {
    let mut columns: Vec<Column> = data.iter().enumerate().map(|(j, values)| numeric(&format!("X{}", j + 1), values.clone())).collect();
    let rows = data.iter().map(Vec::len).max().unwrap_or(0);
    let picked: Vec<usize> = (0..data.len()).collect();
    let get = |key: &str, default: Value| options.get(key).cloned().unwrap_or(default);
    let settings = if command == OBSERVATIONS {
        columns.push(text("Item", (0..rows).map(|i| Some(format!("P{:02}", i + 1))).collect()));
        json!({
            "columns": picked, "labels": data.len(), "standardize": get("standardize", json!(false)),
            "distance": get("distance", json!("euclidean")), "linkage": get("linkage", json!("single")),
            "partition": get("partition", json!("clusters")), "clusters": get("clusters", json!(1)),
            "similarity": get("similarity", Value::Null),
        })
    } else {
        json!({
            "columns": picked, "distance": get("distance", json!("correlation")), "linkage": get("linkage", json!("single")),
            "partition": get("partition", json!("clusters")), "clusters": get("clusters", json!(1)),
            "similarity": get("similarity", Value::Null),
        })
    };
    (columns, settings)
}

fn columns_of(input: &Value) -> Vec<Vec<Option<f64>>> {
    input["columns"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|column| column.as_array().into_iter().flatten().map(Value::as_f64).collect())
        .collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("cluster.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let command = match case["command"].as_str() {
            Some("observations") => OBSERVATIONS,
            Some("variables") => VARIABLES,
            _ => continue,
        };
        let input = &case["input"];
        let data = columns_of(input);
        // The dialog takes 2 to 50 columns.
        if !(2..=50).contains(&data.len()) {
            continue;
        }
        let (columns, settings) = study(command, &data, input);
        if check(referee, command, columns, &settings, label)? {
            checked += 1;
        }
    }
    if checked < 60 {
        return Err(format!("only {checked} reference cases were checked"));
    }
    Ok(())
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// Rows drawn about a few centers, each column in its own units, rounded to its decimals, with a
/// cell left out now and then.
fn draw(random: &mut impl Random, rows: usize, p: usize, groups: usize, missing: bool) -> Vec<Vec<Option<f64>>> {
    let units: Vec<(f64, f64, i32)> =
        (0..p).map(|j| [(10.0, 1.0, 2), (0.05, 0.004, 4), (400.0, 25.0, 1), (-3.0, 0.5, 3)][(j + groups) % 4]).collect();
    let centers: Vec<Vec<f64>> = (0..groups).map(|_| (0..p).map(|_| 3.0 * normal(random)).collect()).collect();
    let mut data = vec![Vec::with_capacity(rows); p];
    for i in 0..rows {
        let g = i % groups;
        for (j, column) in data.iter_mut().enumerate() {
            let (mean, sd, decimals) = units[j];
            let x = mean + sd * (centers[g][j] + normal(random));
            let factor = 10f64.powi(decimals);
            let value = (x * factor).round() / factor;
            column.push(if missing && random.next() < 0.03 { None } else { Some(value) });
        }
    }
    data
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261225);
    let mut checked = 0;
    for n in 0..80 {
        let variables = n % 4 == 3;
        let command = if variables { VARIABLES } else { OBSERVATIONS };
        let linkage = LINKAGES[n % 7];
        let p = 2 + (random.next() * if variables { 7.0 } else { 5.0 }).floor() as usize;
        let rows = 6 + (random.next() * 40.0).floor() as usize;
        let data = draw(&mut random, rows, p, 2 + n % 3, n % 5 == 1);
        let by_similarity = n % 6 == 2;
        let options = if variables {
            json!({
                "distance": if n % 8 == 3 { "absolute" } else { "correlation" }, "linkage": linkage,
                "partition": if by_similarity { "similarity" } else { "clusters" },
                "clusters": 1 + n % p, "similarity": if by_similarity { json!(70) } else { Value::Null },
            })
        } else {
            json!({
                "standardize": n % 3 != 0, "distance": DISTANCES[(n / 7) % 5], "linkage": linkage,
                "partition": if by_similarity { "similarity" } else { "clusters" },
                "clusters": 1 + n % 5, "similarity": if by_similarity { json!(60 + (n % 4) * 10) } else { Value::Null },
            })
        };
        let (columns, settings) = study(command, &data, &options);
        if check(referee, command, columns, &settings, &format!("random worksheet {n}"))? {
            checked += 1;
        }
    }
    if checked < 75 {
        return Err(format!("only {checked} random worksheets were checked"));
    }
    Ok(())
}

/// A worksheet's numeric columns, each cell a number or missing.
type Data = Vec<Vec<Option<f64>>>;

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let base = [[1.2, 1.9, 3.1, 4.4, 5.0, 6.8, 7.1], [0.4, 0.3, 0.9, 0.7, 1.6, 1.1, 1.9]];
    let shifted = |offset: f64, factor: f64| {
        base.iter().map(|c| some(&c.iter().map(|v| offset + factor * v).collect::<Vec<_>>())).collect::<Vec<_>>()
    };
    let cases: Vec<(&str, &str, Data, Value)> = vec![
        (
            "identical observations",
            OBSERVATIONS,
            vec![some(&[1.0, 1.0, 2.0, 2.0, 5.0]), some(&[3.0, 3.0, 4.0, 4.0, 1.0])],
            json!({ "clusters": 2 }),
        ),
        ("one row per cluster", OBSERVATIONS, shifted(0.0, 1.0), json!({ "clusters": 7, "linkage": "average" })),
        ("two observations", OBSERVATIONS, vec![some(&[1.0, 2.0]), some(&[5.0, 3.0])], json!({ "linkage": "ward" })),
        ("a billion off", OBSERVATIONS, shifted(1e9, 1.0), json!({ "standardize": true, "linkage": "centroid", "clusters": 3 })),
        ("near 1e150", OBSERVATIONS, shifted(0.0, 1e150), json!({ "linkage": "ward", "distance": "squaredEuclidean", "clusters": 2 })),
        ("near 1e-150", OBSERVATIONS, shifted(0.0, 1e-150), json!({ "linkage": "median", "distance": "manhattan", "clusters": 2 })),
        (
            "Pearson distance",
            OBSERVATIONS,
            shifted(0.0, 1.0),
            json!({ "distance": "squaredPearson", "linkage": "mcquitty", "clusters": 3 }),
        ),
        (
            "a constant column, standardized",
            OBSERVATIONS,
            vec![some(&[1.0, 2.0, 3.0]), some(&[4.0, 4.0, 4.0])],
            json!({ "standardize": true }),
        ),
        ("a constant column, unstandardized", OBSERVATIONS, vec![some(&[1.0, 2.0, 3.0]), some(&[4.0, 4.0, 4.0])], json!({ "clusters": 2 })),
        (
            "missing values",
            OBSERVATIONS,
            vec![vec![Some(1.0), None, Some(3.0), Some(4.5), Some(9.0)], vec![Some(2.0), Some(2.0), None, Some(5.0), Some(8.0)]],
            json!({ "clusters": 2 }),
        ),
        ("similarity 100", OBSERVATIONS, shifted(0.0, 1.0), json!({ "partition": "similarity", "similarity": 100 })),
        ("similarity below 0", OBSERVATIONS, shifted(0.0, 1.0), json!({ "partition": "similarity", "similarity": -50, "linkage": "ward" })),
        ("variables a billion off", VARIABLES, shifted(1e9, 1.0), json!({ "linkage": "average" })),
        ("variables near 1e-150", VARIABLES, shifted(0.0, 1e-150), json!({ "distance": "absolute" })),
        ("two variables, two rows", VARIABLES, vec![some(&[1.0, 2.0]), some(&[5.0, 3.0])], json!({})),
        ("a constant variable", VARIABLES, vec![some(&[1.0, 2.0, 3.0]), some(&[4.0, 4.0, 4.0])], json!({})),
        (
            "identical variables",
            VARIABLES,
            vec![some(&[1.0, 2.0, 4.0]), some(&[1.0, 2.0, 4.0]), some(&[3.0, 1.0, 2.0])],
            json!({ "clusters": 2, "linkage": "ward" }),
        ),
    ];
    // Many repeated rows from four points, by each linkage: the ties the closest pair's search
    // keeps in order.
    let repeats: Data = (0..2).map(|c| some(&(0..80).map(|i: usize| ((i * 7 + c * 3) % 4) as f64 * 0.5).collect::<Vec<_>>())).collect();
    let mut cases = cases;
    for linkage in ["single", "complete", "average", "centroid", "median", "mcquitty", "ward"] {
        cases.push(("many repeated rows", OBSERVATIONS, repeats.clone(), json!({ "linkage": linkage, "clusters": 3 })));
    }
    for (label, command, data, options) in cases {
        let (columns, settings) = study(command, &data, &options);
        check(referee, command, columns, &settings, label)?;
    }
    Ok(())
}
