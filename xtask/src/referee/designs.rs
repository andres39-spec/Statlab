//! Analyze screening design and Analyze split-plot design (P11): their Show-code Python, which
//! chooses and fits the terms in exact fractions, against the Rust engine's double-double, on the
//! reference cases a dialog can ask for, seeded random designs (definitive screening and
//! Plackett-Burman designs with every way to choose the terms; split-plot designs with factors of
//! two to four levels, blocks and one or two hard factors) and the edges.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::doe_definitive::{Definitive, definitive_runs};
use statlab_data::doe_design::plackett_burman;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::factorial::factorial_terms;
use statlab_report::scripts::screening::{TERM_SETS, screening_terms};

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("designs: analyze screening design, the reference cases", screening_references),
    ("designs: analyze screening design, 40 seeded random designs", screening_random),
    ("designs: analyze screening design, edges", screening_edges),
    ("designs: analyze split-plot design, the reference cases", split_plot_references),
    ("designs: analyze split-plot design, 40 seeded random designs", split_plot_random),
    ("designs: analyze split-plot design, edges", split_plot_edges),
];

const SCREENING: &str = "stat.doe.screening.analyze";
const SPLIT_PLOT: &str = "stat.doe.factorial.analyze-split-plot";

/// Values in the response's units, which cancel toward 0 where the runs lie close to the model or a
/// term does nothing.
fn in_response_units(path: &str) -> bool {
    ["coefficient", "effect", "fit", "residual", "se", "me", "sme", "pse", "s", "sWhole", "mean"]
        .iter()
        .any(|key| path.ends_with(&format!(".{key}")))
        || path.contains("fits[")
        || path.contains("residuals[")
}

/// Sums of squares, mean squares and variances, in the response's units squared.
fn in_squared_units(path: &str) -> bool {
    ["ss", "ms", "press", "variance", "varianceWhole", "varianceWholeRaw"].iter().any(|key| path.ends_with(&format!(".{key}")))
}

/// Whether both engines gave a result; an error if they disagree beyond what exact fractions
/// against double-double allow.
fn agree(referee: &mut Referee, command: &str, worksheet: &Worksheet, settings: &Value, scale: f64, label: &str) -> Result<bool> {
    read(command, worksheet, settings, label)?;
    match referee.verdict(command, worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let floor = if in_response_units(&d.path) {
                        1e-13 * scale
                    } else if in_squared_units(&d.path) {
                        1e-26 * scale * scale
                    } else if d.path.contains("tandardized") || d.path.ends_with(".t") || d.path.ends_with(".f") {
                        1e-10
                    } else if ["aicc", "bic", "cp"].iter().any(|key| d.path.ends_with(&format!(".{key}"))) {
                        // Logarithms and a ratio of sums of squares less n, which pass through 0.
                        1e-10
                    } else {
                        return true;
                    };
                    !super::within(a, b, floor)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// The engine's result read as the app reads it, into a result it can show.
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    let Ok(run) = analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare) else { return Ok(()) };
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(()) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

fn numbers(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn largest(y: &[Option<f64>]) -> f64 {
    y.iter().flatten().fold(0.0f64, |most, v| most.max(v.abs()))
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn pick<T: Copy>(random: &mut impl Random, of: &[T]) -> T {
    of[(random.next() * of.len() as f64).floor() as usize]
}

// ---- Analyze screening design -------------------------------------------------------------------

/// A screening design's data: the response, each factor's coded settings with its levels (none for a
/// text factor), and the blocks.
struct Screen {
    y: Vec<Option<f64>>,
    codes: Vec<Vec<Option<f64>>>,
    ranges: Vec<Option<[f64; 2]>>,
    blocks: Option<Vec<Option<f64>>>,
}

/// How the terms are chosen.
struct Choice<'a> {
    terms: &'a str,
    method: &'a str,
    enter: Option<f64>,
    remove: Option<f64>,
    hierarchical: bool,
    alpha: f64,
}

fn screen(referee: &mut Referee, data: &Screen, how: &Choice, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    for (j, (codes, range)) in data.codes.iter().zip(&data.ranges).enumerate() {
        let name = format!("F{}", j + 1);
        columns.push(match range {
            Some([low, high]) => {
                let value = |code: f64| match code {
                    -1.0 => *low,
                    1.0 => *high,
                    code => (low + high) / 2.0 + code * (high - low) / 2.0,
                };
                numeric(&name, codes.iter().map(|code| code.map(value)).collect())
            }
            None => text(&name, codes.iter().map(|code| code.map(|code| (if code < 0.0 { "Lo" } else { "Up" }).to_owned())).collect()),
        });
    }
    let blocks = data.blocks.as_ref().map_or(-1, |values| {
        columns.push(numeric("Block", values.clone()));
        columns.len() as i64 - 1
    });
    let settings = json!({
        "response": 0,
        "factors": (1..=data.codes.len()).collect::<Vec<_>>(),
        "levels": data.ranges,
        "blocks": blocks,
        "terms": how.terms,
        "selection": how.method,
        "alphaEnter": how.enter,
        "alphaRemove": how.remove,
        "hierarchical": how.hierarchical,
        "alpha": how.alpha,
        "residuals": true,
    });
    agree(referee, SCREENING, &sheet(columns), &settings, largest(&data.y), label)
}

fn screening_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("definitive-screening.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let codes: Vec<Vec<Option<f64>>> = input["factors"].as_array().into_iter().flatten().map(numbers).collect();
        let ranges = (0..codes.len())
            .map(|j| {
                let range = &input["ranges"][j];
                Some([range[0].as_f64().unwrap_or(-1.0), range[1].as_f64().unwrap_or(1.0)])
            })
            .collect();
        let middles: Vec<bool> = codes.iter().map(|own| own.iter().flatten().any(|v| v.abs() != 1.0)).collect();
        let mut terms: Vec<Vec<usize>> = serde_json::from_value(input["terms"].clone()).map_err(|error| error.to_string())?;
        terms.sort_unstable();
        let set = TERM_SETS.iter().find(|set| {
            let mut own = screening_terms(set, &middles);
            own.sort_unstable();
            own == terms
        });
        let Some(set) = set else { continue };
        let data = Screen {
            y: numbers(&input["y"]),
            codes,
            ranges,
            blocks: input["blocks"].as_array().map(|blocks| blocks.iter().map(|b| b.as_f64().map(|b| b + 1.0)).collect()),
        };
        let selection = &input["selection"];
        let how = Choice {
            terms: set,
            method: selection["method"].as_str().unwrap_or("none"),
            enter: selection["alphaEnter"].as_f64(),
            remove: selection["alphaRemove"].as_f64(),
            hierarchical: selection["hierarchical"].as_bool().unwrap_or(true),
            alpha: input["alpha"].as_f64().unwrap_or(0.05),
        };
        if !screen(referee, &data, &how, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 15 { Err(format!("only {checked} reference cases are a dialog's")) } else { Ok(()) }
}

/// A seeded design with a few real effects: definitive for even `n`, Plackett-Burman for odd.
fn random_screen(random: &mut impl Random, n: usize) -> (Screen, String) {
    let definitive = n % 3 != 2;
    let k = if definitive { 4 + n % 5 } else { 5 + n % 7 };
    let ranges: Vec<Option<[f64; 2]>> = (0..k)
        .map(|j| if n % 5 == 4 && j == 1 { None } else { Some([[10.0, 20.0], [0.5, 1.5], [150.0, 175.0], [-1.0, 1.0]][j % 4]) })
        .collect();
    let (rows, block_of): (Vec<Vec<i8>>, Vec<usize>) = if definitive {
        let plan = Definitive {
            numeric: ranges.iter().map(Option::is_some).collect::<Vec<_>>(),
            fake_pairs: usize::from(n.is_multiple_of(2)),
            blocks: 1,
            centers: 1 + n % 3,
            randomize: false,
            seed: 1,
        };
        let runs = definitive_runs(&plan).expect("a definitive screening design");
        (runs.iter().map(|run| run.levels.clone()).collect(), runs.iter().map(|run| run.block).collect())
    } else {
        let design = plackett_burman(if n.is_multiple_of(2) { 12 } else { 20 }).expect("a Plackett-Burman design");
        let rows: Vec<Vec<i8>> = design.into_iter().map(|row| row[..k].to_vec()).collect();
        let half = rows.len() / 2;
        let blocks = (0..rows.len()).map(|i| usize::from(n % 4 == 1 && i >= half)).collect();
        (rows, blocks)
    };
    let decimals = 10f64.powi(pick(random, &[0, 1, 2, 3]));
    let noise = pick(random, &[0.1, 0.7, 2.0]);
    let start = [0.0, 100.0, 1e4][n % 3];
    let big: Vec<f64> = (0..k).map(|j| if j < 3 { 3.0 + 2.0 * random.next() } else { 0.3 * random.next() }).collect();
    let y: Vec<Option<f64>> = rows
        .iter()
        .map(|row| {
            let main: f64 = row.iter().zip(&big).map(|(&x, b)| f64::from(x) * b).sum();
            let more = 2.5 * f64::from(row[0] * row[1]) - 3.0 * f64::from(row[0] * row[0]);
            Some(((start + main + more + noise * normal(random)) * decimals).round() / decimals)
        })
        .collect();
    let mut codes: Vec<Vec<Option<f64>>> = (0..k).map(|j| rows.iter().map(|row| Some(f64::from(row[j]))).collect()).collect();
    if n % 7 == 3 {
        codes[2][3] = None;
    }
    // A run off its level, in the factors with levels in numbers.
    if n % 8 == 5
        && let Some(code) = codes[0][2].as_mut()
    {
        *code *= 0.9;
    }
    let blocks = block_of.iter().any(|&b| b > 0).then(|| block_of.iter().map(|&b| Some(b as f64 + 1.0)).collect());
    let kind = if definitive { "definitive" } else { "Plackett-Burman" };
    let label = format!("random {kind} design {n} ({k} factors in {} runs)", rows.len());
    (Screen { y, codes, ranges, blocks }, label)
}

fn screening_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270104);
    let mut fitted = 0;
    for n in 0..40 {
        let (data, label) = random_screen(&mut random, n);
        let method = ["forwardAicc", "stepwise", "forward", "forwardBic", "backward", "none"][n % 6];
        // Backward elimination and every term at once need more runs than terms.
        let terms = if matches!(method, "backward" | "none") { "linear" } else { ["quadratic", "interactions", "squares"][n % 3] };
        let how = Choice {
            terms,
            method,
            enter: if n % 4 == 1 { Some(0.05) } else { None },
            remove: if n % 4 == 1 { Some(0.1) } else { None },
            hierarchical: n % 5 != 3,
            alpha: [0.05, 0.1, 0.01][n % 3],
        };
        fitted += usize::from(screen(referee, &data, &how, &format!("{label}, {terms} by {method}"))?);
    }
    if fitted < 35 { Err(format!("only {fitted} of 40 random designs were fitted")) } else { Ok(()) }
}

fn screening_edges(referee: &mut Referee) -> Result<()> {
    let plan = Definitive { numeric: vec![true; 5], fake_pairs: 0, blocks: 1, centers: 1, randomize: false, seed: 1 };
    let rows: Vec<Vec<i8>> = definitive_runs(&plan).expect("a definitive screening design").iter().map(|run| run.levels.clone()).collect();
    let data = |value: &dyn Fn(&[i8], usize) -> f64| Screen {
        y: rows.iter().enumerate().map(|(i, row)| Some(value(row, i))).collect(),
        codes: (0..5).map(|j| rows.iter().map(|row| Some(f64::from(row[j]))).collect()).collect(),
        ranges: vec![Some([1.0, 3.0]); 5],
        blocks: None,
    };
    let how = |method: &'static str| Choice { terms: "quadratic", method, enter: None, remove: None, hierarchical: true, alpha: 0.05 };
    let line = |row: &[i8]| 5.0 + 2.0 * f64::from(row[0]) - 1.5 * f64::from(row[1]) + 0.75 * f64::from(row[0] * row[1]);
    let wobble = [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.05, 0.35, -0.3, 0.1, -0.05, 0.2];
    screen(referee, &data(&|row, _| line(row)), &how("forwardAicc"), "an exact fit")?;
    screen(referee, &data(&|row, _| line(row)), &how("stepwise"), "an exact fit stepwise")?;
    screen(referee, &data(&|_, _| 7.5), &how("forwardAicc"), "a flat response")?;
    screen(referee, &data(&|row, i| line(row) + wobble[i]), &how("backward"), "backward with more terms than runs")?;
    for (scale, shift, label) in [(1e200, 0.0, "near 1e200"), (1e-200, 0.0, "near 1e-200"), (1.0, 1e9, "a billion off")] {
        if !screen(referee, &data(&|row, i| shift + scale * (line(row) + wobble[i])), &how("forwardAicc"), label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

// ---- Analyze split-plot design ------------------------------------------------------------------

/// A split-plot design's data: the response, each factor's level and its levels' values, the whole
/// plots (none: from the hard factors' settings) and the blocks.
struct Split {
    y: Vec<Option<f64>>,
    codes: Vec<Vec<Option<usize>>>,
    values: Vec<Vec<f64>>,
    hard: usize,
    plots: Option<Vec<usize>>,
    blocks: Option<Vec<usize>>,
}

fn split(referee: &mut Referee, data: &Split, order: usize, alpha: f64, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    for (j, (codes, values)) in data.codes.iter().zip(&data.values).enumerate() {
        let name = format!("F{}", j + 1);
        // Levels without values are words.
        columns.push(if values.is_empty() {
            text(&name, codes.iter().map(|code| code.map(|code| format!("L{}", code + 1))).collect())
        } else {
            numeric(&name, codes.iter().map(|code| code.map(|code| values[code])).collect())
        });
    }
    let mut extra = |name: &str, values: &Option<Vec<usize>>| {
        values.as_ref().map_or(-1, |values| {
            columns.push(numeric(name, values.iter().map(|&v| Some(v as f64 + 1.0)).collect()));
            columns.len() as i64 - 1
        })
    };
    let (plots, blocks) = (extra("WP", &data.plots), extra("Block", &data.blocks));
    let k = data.codes.len();
    let settings = json!({
        "response": 0,
        "hard": (1..=data.hard).collect::<Vec<_>>(),
        "easy": (data.hard + 1..=k).collect::<Vec<_>>(),
        "plots": plots,
        "blocks": blocks,
        "order": order,
        "alpha": alpha,
        "residuals": true,
    });
    agree(referee, SPLIT_PLOT, &sheet(columns), &settings, largest(&data.y), label)
}

fn split_plot_references(referee: &mut Referee) -> Result<()> {
    let refs = reference("split-plot.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let factors = input["factors"].as_array().ok_or("no factors")?;
        let whole = |value: &Value| -> Vec<usize> {
            value.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|v| v as usize).collect()
        };
        let mut terms: Vec<Vec<usize>> = serde_json::from_value(input["terms"].clone()).map_err(|error| error.to_string())?;
        terms.sort_unstable();
        let order = (1..=factors.len()).find(|&order| {
            let mut own = factorial_terms(factors.len(), order);
            own.sort_unstable();
            own == terms
        });
        let Some(order) = order else { continue };
        let data = Split {
            y: numbers(&input["y"]),
            codes: factors.iter().map(|f| whole(&f["codes"]).into_iter().map(Some).collect()).collect(),
            values: factors.iter().map(|f| f["range"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect()).collect(),
            hard: factors.iter().filter(|f| f["hard"].as_bool() == Some(true)).count(),
            plots: Some(whole(&input["plots"])),
            blocks: input["blocks"].is_array().then(|| whole(&input["blocks"])),
        };
        let alpha = input["alpha"].as_f64().unwrap_or(0.05);
        if !split(referee, &data, order, alpha, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 11 { Err(format!("only {checked} reference cases have every term up to an order")) } else { Ok(()) }
}

/// A balanced split-plot design: every combination of the hard factors' levels a whole plot, in each
/// replicate, with every combination of the easy ones in it.
fn random_split(random: &mut impl Random, n: usize) -> Split {
    let hard = 1 + n % 2;
    let easy = 1 + n % 3;
    let levels: Vec<usize> = (0..hard + easy).map(|j| if n % 4 == 3 && j != 1 { 3 } else { 2 }).collect();
    let combos = |of: &[usize]| -> Vec<Vec<usize>> {
        of.iter().fold(vec![Vec::new()], |all, &count| {
            all.iter().flat_map(|row: &Vec<usize>| (0..count).map(move |level| [row.clone(), vec![level]].concat())).collect()
        })
    };
    // Four runs are the fewest a design may have.
    let replicates = if hard + easy == 2 { 2 } else { 1 } + (n / 2) % 3;
    let blocked = n % 5 == 2 && replicates > 1;
    let mut data = Split {
        y: Vec::new(),
        codes: vec![Vec::new(); levels.len()],
        values: levels
            .iter()
            .enumerate()
            .map(|(j, &count)| if j % 3 == 2 { Vec::new() } else { (0..count).map(|l| 10.0 * j as f64 + 2.5 * l as f64).collect() })
            .collect(),
        hard,
        plots: (n % 4 != 1 || !blocked).then(Vec::new),
        blocks: blocked.then(Vec::new),
    };
    let decimals = 10f64.powi(pick(random, &[1, 2, 3]));
    let (spread, noise) = (pick(random, &[0.0, 0.5, 2.0]), pick(random, &[0.2, 1.0]));
    let start = [0.0, 50.0, 1e4][n % 3];
    let slopes: Vec<f64> = levels.iter().map(|_| 4.0 * random.next() - 2.0).collect();
    let mut plot = 0;
    for replicate in 0..replicates {
        for whole in combos(&levels[..hard]) {
            let own = spread * normal(random);
            for sub in combos(&levels[hard..]) {
                let row = [whole.clone(), sub].concat();
                let main: f64 = row.iter().zip(&slopes).map(|(&level, slope)| level as f64 * slope).sum();
                let truth = start + main + 0.8 * (row[0] * row[hard]) as f64 + own + noise * normal(random);
                data.y.push(Some((truth * decimals).round() / decimals));
                row.iter().enumerate().for_each(|(j, &level)| data.codes[j].push(Some(level)));
                if let Some(plots) = &mut data.plots {
                    plots.push(plot);
                }
                if let Some(blocks) = &mut data.blocks {
                    blocks.push(replicate);
                }
            }
            plot += 1;
        }
    }
    // A run missing makes its whole plot short, so the engines refuse it alike.
    if n % 13 == 12 {
        data.y[1] = None;
    }
    data
}

fn split_plot_random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20270105);
    let mut fitted = 0;
    for n in 0..40 {
        let data = random_split(&mut random, n);
        let k = data.codes.len();
        let order = [2, k, 1][n % 3].min(k);
        let label = format!("random split-plot {n} ({} runs, {} hard of {k} factors, order {order})", data.y.len(), data.hard);
        fitted += usize::from(split(referee, &data, order, [0.05, 0.1, 0.01][n % 3], &label)?);
    }
    if fitted < 35 { Err(format!("only {fitted} of 40 random designs were fitted")) } else { Ok(()) }
}

fn split_plot_edges(referee: &mut Referee) -> Result<()> {
    let data = |value: &dyn Fn(usize, usize, usize) -> f64| {
        let mut data = Split {
            y: Vec::new(),
            codes: vec![Vec::new(); 2],
            values: vec![vec![170.0, 190.0], vec![1.0, 2.0, 4.0]],
            hard: 1,
            plots: Some(Vec::new()),
            blocks: None,
        };
        for plot in 0..6 {
            for sub in 0..3 {
                data.y.push(Some(value(plot, plot % 2, sub)));
                data.codes[0].push(Some(plot % 2));
                data.codes[1].push(Some(sub));
                data.plots.get_or_insert_default().push(plot);
            }
        }
        data
    };
    let wobble =
        |plot: usize, sub: usize| [0.3, -0.1, 0.2, -0.4, 0.1, 0.0, -0.2, 0.25, -0.15, 0.05, 0.35, -0.3, 0.1][(plot * 3 + sub) % 13];
    let line = |hard: usize, sub: usize| 5.0 + 2.0 * hard as f64 - 1.5 * sub as f64;
    split(referee, &data(&|_, hard, sub| line(hard, sub)), 2, 0.05, "an exact fit")?;
    split(referee, &data(&|_, _, _| 7.5), 2, 0.05, "a flat response")?;
    // Whole plots with no scatter of their own, and runs with none.
    split(referee, &data(&|plot, hard, sub| line(hard, sub) + plot as f64), 2, 0.05, "no scatter within the whole plots")?;
    for (scale, shift, label) in [(1e200, 0.0, "near 1e200"), (1e-200, 0.0, "near 1e-200"), (1.0, 1e9, "a billion off")] {
        let y = data(&|plot, hard, sub| shift + scale * (line(hard, sub) + wobble(plot, sub)));
        if !split(referee, &y, 2, 0.05, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}
