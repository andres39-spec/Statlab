//! One-way ANOVA's comparisons with a control (Dunnett's) and with the best (Hsu's): the Show-code
//! Python, its double integral by Gauss-Legendre points in NumPy, against the Rust engine's own
//! integration, on the reference cases, seeded random worksheets and the edges. And the general linear
//! model's comparisons of a factor's fitted means with a control's, the correlations' products in
//! Python's fractions against the engine's double-double, on its own reference cases, seeded random
//! designs and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Difference, Referee, Test, Verdict, differences, none, numeric, reference, sheet, text, texts, values_of};
use crate::Result;

const COMMAND: &str = "stat.anova.one-way";

pub const TESTS: &[Test] = &[
    ("Dunnett's and Hsu's comparisons: the reference cases", references),
    ("Dunnett's and Hsu's comparisons: 60 seeded random worksheets, every alternative and best", random_worksheets),
    ("Dunnett's and Hsu's comparisons: levels of one value or none, no spread, values far off, refusals", edges),
    ("Dunnett's comparisons of fitted means: the reference cases", model_references),
    ("Dunnett's comparisons of fitted means: 45 seeded random designs", model_designs),
    ("Dunnett's comparisons of fitted means: two levels, an empty cell, no spread, values far off", model_edges),
];

/// The differences left once an interval's end, a sum of the difference and the half-width that may
/// cancel, is held to 1e-12 of what it adds.
fn past_cancelling(python: &Value, found: Vec<Difference>) -> Vec<Difference> {
    let result = python.get("result").unwrap_or(python);
    found
        .into_iter()
        .filter(|difference| {
            let (Some(a), Some(b)) = (difference.python.as_f64(), difference.rust.as_f64()) else { return true };
            let Some((row, end)) = difference.path.rsplit_once('.') else { return true };
            if !matches!(end, "lower" | "upper") {
                return true;
            }
            let pointer = row.trim_start_matches("result").replace(['.', '['], "/").replace(']', "");
            let size = result.pointer(&pointer).map_or(0.0, |row| {
                ["diff", "lower", "upper"].iter().filter_map(|key| row[*key].as_f64()).map(f64::abs).fold(0.0, f64::max)
            });
            (a - b).abs() > 1e-12 * size
        })
        .collect()
}

/// Whether both gave a result; an error if they disagree.
fn same(referee: &mut Referee, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let worksheet = sheet(columns);
    match referee.verdict(COMMAND, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) if found.is_empty() => Ok(true),
        Verdict::Differ(found) => {
            let (python, _) = referee.compare(COMMAND, &worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
            none(&past_cancelling(&python, found), label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// One column per level, with the control by its name.
fn unstacked(levels: &[Vec<Option<f64>>]) -> Vec<Column> {
    levels.iter().enumerate().map(|(i, values)| numeric(&format!("L{}", i + 1), values.clone())).collect()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("dunnett-tests.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let levels: Vec<Vec<Option<f64>>> = input["levels"].as_array().ok_or("no levels")?.iter().map(values_of).collect();
        let settings = json!({
            "columns": (0..levels.len()).collect::<Vec<_>>(),
            "factor": -1,
            "equalVariances": true,
            "level": input["level"],
            "comparisons": input["comparisons"],
            "control": format!("L{}", input["control"].as_u64().unwrap_or(0) + 1),
            "alternative": input["alternative"],
            "best": input["best"],
        });
        if !same(referee, unstacked(&levels), &settings, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let mut compared = 0;
    for k in 0..60 {
        let count = 2 + (random.next() * 6.0).floor() as usize;
        let offset = if random.next() < 0.2 { 10f64.powi((random.next() * 7.0).floor() as i32) } else { 0.0 };
        let step = [0.0, 0.3, 0.8, 4.0][k % 4];
        let balanced = random.next() < 0.3;
        let levels: Vec<Vec<Option<f64>>> = (0..count)
            .map(|level| {
                let size = if balanced { 5 } else { 1 + (random.next() * 12.0).floor() as usize };
                (0..size)
                    .map(|_| {
                        let draw: f64 = (0..3).map(|_| random.next()).sum::<f64>() - 1.5;
                        let missing = !balanced && random.next() < 0.05;
                        (!missing).then_some(offset + ((level as f64 * step + 2.0 * draw) * 100.0).round() / 100.0)
                    })
                    .collect()
            })
            .collect();
        let control = (random.next() * count as f64).floor() as usize;
        let level = [0.95, 0.9, 0.99, 0.8, 0.5][k % 5];
        let comparisons: &[&str] = [&["dunnett"][..], &["hsu"], &["dunnett", "hsu"], &["tukey", "dunnett"]][(k / 2) % 4];
        let alternative = ["not-equal", "greater", "less"][k % 3];
        let best = ["largest", "smallest"][(k / 3) % 2];
        let mut settings =
            json!({ "equalVariances": true, "level": level, "comparisons": comparisons, "alternative": alternative, "best": best });
        let columns = if k % 2 == 0 {
            settings["columns"] = json!((0..count).collect::<Vec<_>>());
            settings["factor"] = json!(-1);
            settings["control"] = json!(format!("L{}", control + 1));
            unstacked(&levels)
        } else {
            // One response column, its rows dealt out level by level, with a text factor.
            let longest = levels.iter().map(Vec::len).max().unwrap_or(0);
            let rows: Vec<(String, Option<f64>)> = (0..longest)
                .flat_map(|row| {
                    levels.iter().enumerate().filter_map(move |(i, values)| Some((format!("Line {}", i + 1), *values.get(row)?)))
                })
                .collect();
            let names: Vec<Option<&str>> = rows.iter().map(|(name, _)| Some(name.as_str())).collect();
            settings["columns"] = json!([0]);
            settings["factor"] = json!(1);
            settings["control"] = json!(format!("Line {}", control + 1));
            vec![numeric("Response", rows.iter().map(|(_, value)| *value).collect()), texts("Line", &names)]
        };
        compared += usize::from(same(referee, columns, &settings, &format!("case {k}: {count} levels, {settings}"))?);
    }
    if compared < 50 {
        return Err(format!("only {compared} of 60 runs gave results"));
    }
    Ok(())
}

type Edge<'a> = (&'a str, Vec<Vec<Option<f64>>>, bool);

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&value| Some(value)).collect::<Vec<_>>();
    let a = [1.2, 3.4, 2.2];
    let (b, c) = ([5.1, 4.0, 2.7], [3.3, 1.9, 6.0, 2.5]);
    let scaled = |scale: f64| [&a[..], &b, &c].map(|level| some(&level.iter().map(|v| v * scale).collect::<Vec<_>>())).to_vec();
    let cases: Vec<Edge> = vec![
        ("one value per level", vec![some(&[1.0]), some(&[2.0]), some(&[4.0])], true),
        ("no spread within the levels", vec![some(&[5.0, 5.0]), some(&[6.0, 6.0]), some(&[5.0])], true),
        ("a level with no values", vec![some(&a), some(&b), vec![None, None], some(&c)], true),
        ("the control has no values", vec![vec![None], some(&a), some(&b)], false),
        ("one level with values", vec![some(&a), vec![None]], false),
        ("two levels", vec![some(&a), some(&c)], true),
        ("two means tie at the top", vec![some(&[1.0, 3.0]), some(&[1.0, 3.0]), some(&[-9.0, -11.0])], true),
        ("levels far apart", vec![some(&[10.1, 9.8, 10.3, 10.0]), some(&[14.2, 13.9, 14.4, 14.0]), some(&[31.0, 31.3, 30.9, 31.2])], true),
        ("sizes far apart", vec![some(&a), (0..400).map(|i| Some(f64::from(i % 7))).collect(), some(&[2.0, 5.0])], true),
        ("a billion off", vec![some(&a.map(|v| 1e9 + v)), some(&b.map(|v| 1e9 + v)), some(&c.map(|v| 1e9 + v))], true),
        ("values near 1e160", scaled(1e160), true),
        ("values near 1e-170", scaled(1e-170), true),
    ];
    for (label, levels, answered) in cases {
        for (alternative, best) in [("not-equal", "largest"), ("greater", "smallest"), ("less", "largest")] {
            let settings = json!({
                "columns": (0..levels.len()).collect::<Vec<_>>(), "factor": -1, "equalVariances": true, "level": 0.95,
                "comparisons": ["dunnett", "hsu"], "control": null, "alternative": alternative, "best": best,
            });
            if same(referee, unstacked(&levels), &settings, &format!("{label}, {alternative}, {best}"))? != answered {
                return Err(format!("{label}: answered {}", !answered));
            }
        }
    }
    Ok(())
}

/// The general linear model with Dunnett's comparisons, on the response, the covariates and each
/// factor's levels by name; whether the engine gives them exactly, or none when it gives no
/// comparisons at all. The rest of the model has its own tests: only the comparisons are held here.
fn same_model(
    referee: &mut Referee,
    y: &[Option<f64>],
    covariates: &[Vec<f64>],
    factors: &[Vec<String>],
    settings: &Value,
    label: &str,
) -> Result<Option<bool>> {
    const COMMAND: &str = "stat.anova.glm";
    let mut columns = vec![numeric("Y", y.to_vec())];
    columns.extend(covariates.iter().enumerate().map(|(i, x)| numeric(&format!("X{i}"), x.iter().copied().map(Some).collect())));
    let first = columns.len();
    columns.extend(factors.iter().enumerate().map(|(i, levels)| text(&format!("F{i}"), levels.iter().cloned().map(Some).collect())));
    let mut given = json!({
        "response": 0, "factors": (first..columns.len()).collect::<Vec<_>>(), "covariates": (1..first).collect::<Vec<_>>(),
        "model": "main", "means": false, "comparisons": false, "level": 0.95, "residuals": false, "predict": false,
    });
    for (key, value) in settings.as_object().ok_or("no settings")? {
        given[key] = value.clone();
    }
    given["controlFactor"] = json!(first as u64 + given["controlFactor"].as_u64().unwrap_or(0));
    let worksheet = sheet(columns);
    let (python, rust) = match referee.both(COMMAND, &worksheet, &given).map_err(|error| format!("{label}: {error}"))? {
        (Ok(python), Ok(rust)) => (python, rust),
        (Err(_), Err(_)) => return Ok(None),
        (python, rust) => return Err(format!("{label}: Python {:?} Rust {:?}", python.err(), rust.err())),
    };
    let found = differences(&python, &rust, 12).into_iter().filter(|difference| difference.path.contains("dunnett")).collect();
    none(&past_cancelling(&python, found), label)?;
    Ok(python.get("result").unwrap_or(&python)["dunnett"]["exact"].as_bool())
}

/// Each row's level by name, from its codes.
fn named(levels: &Value, codes: &Value) -> Vec<String> {
    let name = |code: &Value| levels[code.as_u64().unwrap_or(0) as usize].as_str().unwrap_or_default().to_owned();
    codes.as_array().into_iter().flatten().map(name).collect()
}

fn model_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("glm-dunnett.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let covariates: Vec<Vec<f64>> = serde_json::from_value(input["continuous"].clone()).map_err(|error| error.to_string())?;
        let factors: Vec<Vec<String>> =
            input["categorical"].as_array().into_iter().flatten().map(|factor| named(&factor["levels"], &factor["codes"])).collect();
        let control = &input["control"];
        let factor = control["factor"].as_u64().unwrap_or(0) as usize;
        let settings = json!({
            "model": if input["terms"].as_array().is_some_and(|terms| terms.len() == covariates.len() + factors.len()) { "main" } else { "full" },
            "level": input["level"],
            "controlFactor": factor,
            "control": input["categorical"][factor]["levels"][control["level"].as_u64().unwrap_or(0) as usize],
            "alternative": control["alternative"],
        });
        let exact = same_model(referee, &values_of(&input["y"]), &covariates, &factors, &settings, label)?;
        if exact != case["output"]["exact"].as_bool() {
            return Err(format!("{label}: exact is {exact:?}"));
        }
    }
    Ok(())
}

fn model_designs(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270102);
    let (mut exact, mut without) = (0, 0);
    for k in 0..45 {
        let mut whole = |most: usize| (random.next() * most as f64).floor() as usize;
        // Balanced designs, one factor alone of any sizes, a covariate beside few levels, and beside
        // too many of them for an exact answer.
        let (balanced, covariates) = [(true, 0), (false, 0), (false, 1), (true, 1)][k % 4];
        let factors = [1 + whole(2), 1, 1 + whole(2), 1][k % 4];
        let (fewest, most) = [(2, 5), (2, 7), (2, 4), (5, 7)][k % 4];
        let levels: Vec<usize> = (0..factors).map(|_| fewest + whole(most - fewest + 1)).collect();
        let replicates = 2 + whole(2);
        let cells: Vec<Vec<usize>> = (0..levels.iter().product::<usize>())
            .map(|cell| {
                let mut index = cell;
                levels
                    .iter()
                    .map(|&count| {
                        let level = index % count;
                        index /= count;
                        level
                    })
                    .collect()
            })
            .collect();
        let rows: Vec<Vec<usize>> =
            cells.iter().flat_map(|cell| vec![cell.clone(); if balanced { replicates } else { replicates + whole(3) }]).collect();
        let x: Vec<Vec<f64>> =
            (0..covariates).map(|_| rows.iter().map(|row| (whole(400) + 60 * row[0]) as f64 / 100.0).collect()).collect();
        let y: Vec<Option<f64>> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let truth = 20.0 + 1.3 * row[0] as f64 + row.iter().sum::<usize>() as f64 + x.iter().map(|x| 2.0 * x[i]).sum::<f64>();
                Some(((truth * 100.0) + whole(300) as f64).round() / 100.0)
            })
            .collect();
        let names: Vec<Vec<String>> = (0..factors).map(|f| rows.iter().map(|row| format!("Level {}", row[f] + 1)).collect()).collect();
        let factor = whole(factors);
        let (model, level) = (["main", "twoWay", "full"][k % 3], [0.95, 0.9, 0.99, 0.6][whole(4)]);
        let (control, way) = (format!("Level {}", 1 + whole(levels[factor])), ["not-equal", "greater", "less"][whole(3)]);
        let settings = json!({ "model": model, "level": level, "controlFactor": factor, "control": control, "alternative": way });
        match same_model(referee, &y, &x, &names, &settings, &format!("design {k}: {levels:?}, {covariates} covariates, {settings}"))? {
            Some(true) => exact += 1,
            Some(false) => without += 1,
            None => {}
        }
    }
    if exact < 25 || without < 8 {
        return Err(format!("{exact} designs with an exact answer and {without} without"));
    }
    Ok(())
}

/// A model's response, covariates, factors and settings, and whether its comparisons are exact.
type ModelEdge<'a> = (&'a str, Vec<Option<f64>>, Vec<Vec<f64>>, Vec<Vec<String>>, Value, Option<bool>);

fn model_edges(referee: &mut Referee) -> Result<()> {
    let of = |codes: &[usize], names: [&str; 3]| codes.iter().map(|&code| names[code].to_owned()).collect::<Vec<_>>();
    let codes = [0, 0, 0, 1, 1, 1, 2, 2, 2, 0, 1, 2];
    let factor = of(&codes, ["a", "b", "c"]);
    let y = [10.1, 9.8, 10.6, 12.0, 11.7, 12.9, 11.2, 10.4, 10.9, 10.0, 12.2, 11.5];
    let x = [1.2, 2.3, 3.1, 1.8, 2.9, 3.3, 1.1, 2.2, 3.4, 2.0, 2.4, 2.8];
    // The control between the others along a covariate, so its differences correlate below 0.
    let between: Vec<f64> = codes.iter().zip(x).map(|(&code, x)| 20.0 * code as f64 + x).collect();
    let empty = of(&[0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0], ["p", "q", "r"]);
    let all = |scale: f64, off: f64| y.iter().map(|v| Some(off + scale * v)).collect::<Vec<_>>();
    let settings = |control: &str, alternative: &str| json!({ "controlFactor": 0, "control": control, "alternative": alternative });
    let cases: Vec<ModelEdge> = vec![
        ("the first level by default", all(1.0, 0.0), vec![], vec![factor.clone()], json!({ "controlFactor": 0 }), Some(true)),
        ("a covariate", all(1.0, 0.0), vec![x.to_vec()], vec![factor.clone()], settings("b", "less"), Some(true)),
        (
            "the control between, two-sided",
            all(1.0, 0.0),
            vec![between.clone()],
            vec![factor.clone()],
            settings("b", "not-equal"),
            Some(true),
        ),
        ("the control between, one-sided", all(1.0, 0.0), vec![between], vec![factor.clone()], settings("b", "greater"), Some(false)),
        (
            "no spread",
            codes.iter().map(|&code| Some(code as f64)).collect(),
            vec![],
            vec![factor.clone()],
            settings("a", "greater"),
            Some(true),
        ),
        ("a flat response", vec![Some(5.0); 12], vec![], vec![factor.clone()], settings("a", "not-equal"), Some(true)),
        ("a billion off", all(1.0, 1e9), vec![x.to_vec()], vec![factor.clone()], settings("c", "not-equal"), Some(true)),
        ("values near 1e160", all(1e160, 0.0), vec![], vec![factor.clone()], settings("c", "not-equal"), Some(true)),
        ("values near 1e-170", all(1e-170, 0.0), vec![], vec![factor.clone()], settings("c", "less"), Some(true)),
        (
            "a combination never run",
            all(1.0, 0.0),
            vec![],
            vec![factor, empty],
            json!({ "controlFactor": 0, "control": "a", "model": "full" }),
            None,
        ),
        ("two levels", all(1.0, 0.0), vec![x.to_vec()], vec![of(&codes, ["a", "b", "b"])], settings("b", "greater"), Some(true)),
    ];
    for (label, y, x, factors, settings, expected) in cases {
        let exact = same_model(referee, &y, &x, &factors, &settings, label)?;
        if exact != expected {
            return Err(format!("{label}: exact is {exact:?}"));
        }
    }
    Ok(())
}
