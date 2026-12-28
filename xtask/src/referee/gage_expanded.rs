//! Expanded gage R&R: the Show-code Python, which makes each term's columns orthogonal to every
//! other's in NumPy, against the Rust engine's normal equations in double-double, on every reference
//! case, 40 seeded random studies (gages, stations and days beside parts and operators; crossed and
//! nested; random and fixed; balanced and with readings lost) and the edges: one operator, no
//! scatter at all, a term the study cannot tell apart, values near 1e±150 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("expanded gage R&R: the reference cases", references),
    ("expanded gage R&R: 40 seeded random studies", random),
    ("expanded gage R&R: one operator, refusals and far values", edges),
];

const COMMAND: &str = "stat.quality.gage.expanded";

/// A factor: its name for each reading, whether it is random, and the factors it is nested in.
struct Factor {
    values: Vec<Option<String>>,
    random: bool,
    nested: Vec<usize>,
}

/// A study: the parts first, then the operators when `operator` says so.
struct Study {
    y: Vec<Option<f64>>,
    factors: Vec<Factor>,
    operator: bool,
    process: Vec<usize>,
    terms: Vec<Vec<usize>>,
    /// α, the study variation, and the limits, tolerance and historical standard deviation.
    alpha: f64,
    multiplier: f64,
    limits: [Option<f64>; 4],
}

/// Whether both gave a result. They agree to 12 digits, or, for sums of squares, mean squares and
/// variances, to the rounding the readings' own squares leave in doubles (4ε of the total), since a
/// small mean square is a small difference of large readings to NumPy; every figure of a small
/// variance carries that share of it.
fn study(referee: &mut Referee, data: &Study, label: &str) -> Result<bool> {
    let present: Vec<f64> = data.y.iter().flatten().copied().collect();
    let (low, high) = present.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
    let (spread, size) = (high - low, low.abs().max(high.abs()));
    // The readings' own rounding, as a share of their spread.
    let blur = if spread > 0.0 { 8.0 * f64::EPSILON * size / spread } else { 1.0 };
    let mut columns = vec![numeric("Y", data.y.clone())];
    columns.extend(data.factors.iter().enumerate().map(|(f, factor)| text(&format!("F{}", f + 1), factor.values.clone())));
    let others = if data.operator { 2 } else { 1 };
    let nested: Vec<Value> = data
        .factors
        .iter()
        .enumerate()
        .flat_map(|(f, factor)| factor.nested.iter().map(move |&g| json!({ "factor": f + 1, "within": g + 1 })))
        .collect();
    let settings = json!({
        "part": 1,
        "operator": if data.operator { 2 } else { -1 },
        "factors": (others..data.factors.len()).map(|f| f + 1).collect::<Vec<_>>(),
        "column": 0,
        "fixed": (0..data.factors.len()).filter(|&f| !data.factors[f].random).map(|f| f + 1).collect::<Vec<_>>(),
        "process": data.process.iter().filter(|&&f| f > 0).map(|f| f + 1).collect::<Vec<_>>(),
        "nested": nested,
        "model": "chosen",
        "terms": data.terms.iter().map(|term| term.iter().map(|f| f + 1).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "alpha": data.alpha,
        "multiplier": data.multiplier,
        "lower": data.limits[0],
        "upper": data.limits[1],
        "tolerance": data.limits[2],
        "historical": data.limits[3],
    });
    let n = present.len() as f64;
    let squares = 1e-12f64.max(blur) * spread * spread;
    match referee.verdict(COMMAND, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let own = 1e-12f64.max(16.0 * blur) * a.abs().max(b.abs());
                    // A square keeps its digits down to the total's rounding.
                    let floor = if [".ss", ".ms", ".variance", ".estimate"].iter().any(|key| d.path.ends_with(key)) {
                        4.0 * f64::EPSILON * n * spread * spread + blur * squares
                    } else {
                        0.0
                    };
                    !super::within(a, b, own + floor)
                })
                .collect();
            none(&found, label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("gage-expanded.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let part = input["part"].as_u64().unwrap_or(0) as usize;
        let operator = input["operator"].as_u64().map(|f| f as usize);
        let count = input["factors"].as_array().map_or(0, Vec::len);
        // The parts first and the operators next, as the dialog asks for them.
        let mut order = vec![part];
        order.extend(operator);
        order.extend((0..count).filter(|&f| f != part && Some(f) != operator));
        let place = |f: usize| order.iter().position(|&g| g == f).unwrap_or(0);
        let places = |list: &Value| -> Vec<usize> {
            list.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|f| place(f as usize)).collect()
        };
        let factors = order
            .iter()
            .map(|&f| {
                let factor = &input["factors"][f];
                let level = |code: &Value| factor["levels"][code.as_u64().unwrap_or(0) as usize].as_str().map(str::to_owned);
                Factor {
                    values: factor["codes"].as_array().into_iter().flatten().map(level).collect(),
                    random: factor["random"] == json!(true),
                    nested: places(&factor["nested"]),
                }
            })
            .collect();
        let data = Study {
            y: input["y"].as_array().into_iter().flatten().map(Value::as_f64).collect(),
            factors,
            operator: operator.is_some(),
            process: places(&input["process"]),
            terms: input["terms"].as_array().into_iter().flatten().map(places).collect(),
            alpha: input["alpha"].as_f64().unwrap_or(0.05),
            multiplier: input["multiplier"].as_f64().unwrap_or(6.0),
            limits: ["lower", "upper", "tolerance", "historical"].map(|key| input[key].as_f64()),
        };
        if !study(referee, &data, label)? {
            return Err(format!("{label}: both engines refused it"));
        }
    }
    Ok(())
}

/// A normal draw from the sum of 12 uniforms.
fn normal(random: &mut impl Random) -> f64 {
    (0..12).map(|_| random.next()).sum::<f64>() - 6.0
}

fn whole(random: &mut impl Random, low: usize, high: usize) -> usize {
    low + (random.next() * (high - low + 1) as f64).floor() as usize
}

/// A seeded study of one of six designs, each cell read two or three times.
fn drawn(k: usize, random: &mut impl Random) -> (Study, String) {
    let (parts, operators, gages) = (whole(random, 3, 7), whole(random, 2, 3), whole(random, 2, 3));
    type Design = (&'static str, bool, Vec<usize>, Vec<(bool, Vec<usize>)>, Vec<usize>, Vec<Vec<usize>>);
    let two =
        |f: usize| -> Vec<Vec<usize>> { (0..f).map(|a| vec![a]).chain((0..f).flat_map(|a| (a + 1..f).map(move |b| vec![a, b]))).collect() };
    let (name, operator, sizes, factors, process, terms): Design = match k % 6 {
        0 => ("crossed", true, vec![parts, operators], vec![(true, vec![]); 2], vec![0], two(2)),
        1 => ("gages", true, vec![parts, operators, gages], vec![(true, vec![]); 3], vec![0], two(3)),
        2 => ("fixed gages", true, vec![parts, operators, gages], vec![(true, vec![]), (true, vec![]), (false, vec![])], vec![0], two(3)),
        // Each lab's operators are its own.
        3 => (
            "labs",
            true,
            vec![parts, operators, gages],
            vec![(true, vec![]), (true, vec![2]), (true, vec![])],
            vec![0],
            vec![vec![0], vec![2], vec![1], vec![0, 2], vec![0, 1]],
        ),
        // Parts from a mold's cavities, the cavities the process's own.
        4 => (
            "cavities",
            true,
            vec![parts, operators, gages],
            vec![(true, vec![2]), (true, vec![]), (false, vec![])],
            vec![0, 2],
            vec![vec![2], vec![0], vec![1], vec![1, 2], vec![0, 1]],
        ),
        _ => ("no operators", false, vec![parts, gages], vec![(true, vec![]); 2], vec![0], two(2)),
    };
    let trials = whole(random, 2, 3);
    let start = [0.0, 25.0, 3e3][k % 3];
    let decimals = 10f64.powi(whole(random, 2, 4) as i32);
    // Each combination of the levels of the factors a term varies over: effects by their codes.
    let effects: Vec<Vec<f64>> = terms
        .iter()
        .map(|term| {
            let size = if term == &vec![0] { 3.0 } else { [0.0, 0.3, 1.5][whole(random, 0, 2)] };
            (0..sizes.iter().product()).map(|_| size * normal(random)).collect()
        })
        .collect();
    let mut data = Study {
        y: Vec::new(),
        factors: factors.iter().map(|(random, nested)| Factor { values: Vec::new(), random: *random, nested: nested.clone() }).collect(),
        operator,
        process,
        terms: terms.clone(),
        alpha: [0.05, 0.25, 1.0][k % 3],
        multiplier: if k.is_multiple_of(5) { 5.15 } else { 6.0 },
        limits: match k % 4 {
            0 => [Some(start - 12.0), Some(start + 12.0), None, None],
            1 => [None, Some(start + 15.0), None, None],
            2 => [None, None, Some(20.0), Some(6.0)],
            _ => [None; 4],
        },
    };
    for cell in 0..sizes.iter().product() {
        let mut index = cell;
        let levels: Vec<usize> = sizes
            .iter()
            .map(|&size| {
                let level = index % size;
                index /= size;
                level
            })
            .collect();
        for _ in 0..trials {
            let mut truth = start;
            for (term, effects) in terms.iter().zip(&effects) {
                let over: Vec<usize> =
                    (0..sizes.len()).filter(|f| term.contains(f) || term.iter().any(|&g| factors[g].1.contains(f))).collect();
                truth += effects[over.iter().rev().fold(0, |at, &f| at * sizes[f] + levels[f])];
            }
            // Every other study loses a reading now and then.
            if k % 2 == 1 && random.next() < 0.06 {
                data.y.push(None);
            } else {
                data.y.push(Some(((truth + 0.5 * normal(random)) * decimals).round() / decimals));
            }
            for (f, factor) in data.factors.iter_mut().enumerate() {
                factor.values.push(Some(format!("L{}", levels[f] + 1)));
            }
        }
    }
    (data, format!("{name}, {sizes:?}, {trials} trials"))
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261227);
    let mut worked = 0;
    for k in 0..40 {
        let (data, name) = drawn(k, &mut random);
        worked += usize::from(study(referee, &data, &format!("random study {k} ({name})"))?);
    }
    if worked < 38 {
        return Err(format!("only {worked} of 40 studies could be worked"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let each = |levels: usize, of: &dyn Fn(usize) -> usize| (0..24).map(|i| Some(format!("{}", of(i) % levels + 1))).collect::<Vec<_>>();
    let bends = [0.0, 0.13, -0.08, 0.05, 0.11, -0.04, 0.02, -0.12, 0.07, 0.03, -0.06, 0.09];
    let y: Vec<f64> = (0..24).map(|i| 10.0 + 0.7 * (i / 6) as f64 + 0.2 * ((i / 2) % 3) as f64 + bends[(5 * i + i / 7) % 12]).collect();
    let make = |y: Vec<f64>, factors: Vec<Factor>, operator: bool, terms: &[&[usize]]| Study {
        y: y.into_iter().map(Some).collect(),
        factors,
        operator,
        process: vec![0],
        terms: terms.iter().map(|term| term.to_vec()).collect(),
        alpha: 0.05,
        multiplier: 6.0,
        limits: [None; 4],
    };
    let random_factor = |values: Vec<Option<String>>| Factor { values, random: true, nested: vec![] };
    let two = || vec![random_factor(each(4, &|i| i / 6)), random_factor(each(3, &|i| i / 2))];
    let must = |worked: bool, label: &str| if worked { Ok(()) } else { Err(format!("{label}: both engines refused it")) };
    let alone = || vec![random_factor(each(4, &|i| i / 6))];
    must(study(referee, &make(y.clone(), alone(), false, &[&[0]]), "one operator")?, "one operator")?;
    let crossed: &[&[usize]] = &[&[0], &[1], &[0, 1]];
    // Every repeat alike: no repeatability at all.
    let alike: Vec<f64> = y.chunks(2).flat_map(|pair| [pair[0]; 2]).collect();
    must(study(referee, &make(alike, two(), true, crossed), "every repeat alike")?, "every repeat alike")?;
    // A factor that is the parts again.
    let again = vec![random_factor(each(4, &|i| i / 6)), random_factor(each(4, &|i| 3 - i / 6))];
    if study(referee, &make(y.clone(), again, true, &[&[0], &[1]]), "operators that are the parts again")? {
        return Err("operators that are the parts again can't be told from them, so the study must be refused".to_owned());
    }
    // One reading of each part by each operator, with their interaction: no error left.
    let single = Study {
        y: y.iter().step_by(2).map(|&v| Some(v)).collect(),
        factors: two().into_iter().map(|factor| Factor { values: factor.values.into_iter().step_by(2).collect(), ..factor }).collect(),
        ..make(Vec::new(), Vec::new(), true, crossed)
    };
    if study(referee, &single, "one reading of each combination")? {
        return Err("one reading of each combination leaves no repeatability, so the study must be refused".to_owned());
    }
    for (scale, label) in [(1e150, "values near 1e150"), (1e-150, "values near 1e-150")] {
        must(study(referee, &make(y.iter().map(|v| v * scale).collect(), two(), true, crossed), label)?, label)?;
    }
    must(study(referee, &make(y.iter().map(|v| v + 1e9).collect(), two(), true, crossed), "a billion off")?, "a billion off")
}
