//! Mixed effects model: the Show-code Python, which works the cross products exactly in fractions
//! and then fits the likelihood in NumPy's doubles, against the Rust engine's double-double Newton
//! steps, on every reference case, 40 seeded random studies (blocks, repeated batches, nested lots,
//! two random factors and split plots; balanced or not, by REML and ML, with both kinds of tests,
//! covariates, missing values and rows to predict, some at new levels) and the edges: a variance at
//! 0, a term the data cannot support, values near 1e±150 and a billion off.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;

use super::{Referee, Verdict, none, numeric, reference, sheet, text};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("mixed effects model: the reference cases", references),
    ("mixed effects model: 40 seeded random studies", random),
    ("mixed effects model: a variance at 0, refusals and far values", edges),
];

const COMMAND: &str = "stat.anova.mixed";

/// A factor: its name for each row, whether it is random, and the factors it is nested in.
struct Factor {
    values: Vec<Option<String>>,
    random: bool,
    nested: Vec<usize>,
}

struct Data {
    y: Vec<Option<f64>>,
    covariates: Vec<Vec<Option<f64>>>,
    factors: Vec<Factor>,
    /// The terms, by the covariates' and then the factors' places.
    terms: Vec<Vec<usize>>,
}

struct Options<'a> {
    method: &'a str,
    test: &'a str,
    level: f64,
}

/// Values in the response's units, which cancel toward 0 where bounds straddle it.
fn in_response_units(path: &str) -> bool {
    const KEYS: [&str; 13] =
        ["fit", "residual", "lower", "upper", "piLower", "piUpper", "mean", "diff", "coef", "effect", "marginal", "value", "standardized"];
    KEYS.iter().any(|key| path.ends_with(&format!(".{key}")))
        || [".fits[", ".residuals[", ".marginal[", ".standardized["].iter().any(|key| path.contains(key))
}

/// Whether both engines gave a result. The two agree within 1e-10 of each value, or of the
/// response's spread where a value cancels: the optimum is where the likelihood's gradient crosses
/// 0, which the Python finds in doubles, so it leaves the variances about ε over the curvature off,
/// and tails and small differences carry a few times that.
fn fit(referee: &mut Referee, data: &Data, options: &Options, label: &str) -> Result<bool> {
    let present: Vec<f64> = data.y.iter().flatten().copied().collect();
    let (low, high) = present.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
    let floor = 1e-10 * (high - low) + 4.0 * f64::EPSILON * low.abs().max(high.abs());
    let c = data.covariates.len();
    let mut columns: Vec<Column> = vec![numeric("Y", data.y.clone())];
    columns.extend(data.covariates.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    // The fixed factors first, as the dialog lists them.
    let mut order: Vec<usize> = (0..data.factors.len()).collect();
    order.sort_by_key(|&f| data.factors[f].random);
    let column_of = |place: usize| 1 + if place < c { place } else { c + order.iter().position(|&f| f == place - c).unwrap_or(0) };
    columns.extend(order.iter().map(|&f| text(&format!("F{}", f + 1), data.factors[f].values.clone())));
    let of =
        |random: bool| -> Vec<usize> { order.iter().filter(|&&f| data.factors[f].random == random).map(|&f| column_of(c + f)).collect() };
    let nested: Vec<Value> = data
        .factors
        .iter()
        .enumerate()
        .flat_map(|(f, factor)| factor.nested.iter().map(move |&g| (f, g)))
        .map(|(f, g)| json!({ "factor": column_of(c + f), "within": column_of(c + g) }))
        .collect();
    let settings = json!({
        "response": 0,
        "fixed": of(false),
        "random": of(true),
        "covariates": (1..=c).collect::<Vec<_>>(),
        "nested": nested,
        "model": "chosen",
        "terms": data.terms.iter().map(|term| term.iter().map(|&f| column_of(f)).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "method": options.method,
        "test": options.test,
        "means": true,
        "comparisons": true,
        "level": options.level,
        "residuals": true,
        "predict": true,
    });
    match referee.verdict(COMMAND, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    let own = 1e-10 * a.abs().max(b.abs());
                    // R² is 1 less a ratio near 1 when the fits hardly leave the mean.
                    let floor = if d.path.contains("standardized") {
                        1e-10
                    } else if d.path.contains("rSquared") {
                        1e-13
                    } else if in_response_units(&d.path) {
                        floor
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

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("mixed-model.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let mut y = floats(&input["y"]);
        let mut covariates: Vec<Vec<Option<f64>>> = input["continuous"].as_array().into_iter().flatten().map(floats).collect();
        let named = |factor: &Value, codes: &Value| -> Vec<Option<String>> {
            let level =
                |code: &Value| code.as_u64().map_or("new", |code| factor["levels"][code as usize].as_str().unwrap_or_default()).to_owned();
            codes.as_array().into_iter().flatten().map(|code| Some(level(code))).collect()
        };
        let mut factors: Vec<Factor> = input["factors"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|factor| Factor {
                values: named(factor, &factor["codes"]),
                random: factor["random"].as_bool() == Some(true),
                nested: serde_json::from_value(factor["nested"].clone()).unwrap_or_default(),
            })
            .collect();
        // The rows to predict go below the data, with no response.
        let predict = &input["predict"];
        for (to, from) in covariates.iter_mut().zip(predict["continuous"].as_array().into_iter().flatten()) {
            to.extend(floats(from));
        }
        for (f, codes) in predict["factors"].as_array().into_iter().flatten().enumerate() {
            factors[f].values.extend(named(&input["factors"][f], codes));
        }
        y.resize(factors[0].values.len(), None);
        let data =
            Data { y, covariates, factors, terms: serde_json::from_value(input["terms"].clone()).map_err(|error| error.to_string())? };
        let options = Options {
            method: input["method"].as_str().unwrap_or_default(),
            test: input["test"].as_str().unwrap_or_default(),
            level: input["level"].as_f64().unwrap_or(0.95),
        };
        if !fit(referee, &data, &options, label)? {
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

/// A design: its factors' levels, how often each cell is run, whether each factor is random and what
/// it is nested in, its terms and its name.
type Design = (Vec<usize>, usize, Vec<(bool, Vec<usize>)>, Vec<Vec<usize>>, &'static str);

/// A seeded study of one of five designs.
fn study(k: usize, random: &mut impl Random) -> (Data, String) {
    let kind = k % 5;
    let (a, b) = (whole(random, 2, 4), whole(random, 3, 7));
    // Each design's cells, as the levels of its factors, and how often each is run.
    let (sizes, runs, factors, terms, name): Design = match kind {
        0 => (vec![a, b], 1, vec![(false, vec![]), (true, vec![])], vec![vec![0], vec![1]], "blocks"),
        1 => {
            (vec![a, b], whole(random, 2, 3), vec![(false, vec![]), (true, vec![])], vec![vec![0], vec![1], vec![0, 1]], "repeated batches")
        }
        2 => (vec![a, b], whole(random, 2, 4), vec![(false, vec![]), (true, vec![0])], vec![vec![0], vec![1]], "nested lots"),
        3 => (
            vec![b, whole(random, 3, 5)],
            2,
            vec![(true, vec![]), (true, vec![])],
            vec![vec![0], vec![1], vec![0, 1]],
            "two random factors",
        ),
        _ => (
            vec![a, whole(random, 2, 3), b],
            1,
            vec![(false, vec![]), (false, vec![]), (true, vec![])],
            vec![vec![0], vec![1], vec![2], vec![0, 1], vec![0, 2]],
            "a split plot",
        ),
    };
    let covariate = k % 4 == 1;
    let spread = [0.05, 1.0, 4.0][whole(random, 0, 2)];
    let start = [0.0, 50.0, 2e4][k % 3];
    let decimals = 10f64.powi(whole(random, 2, 4) as i32);
    let mut drawn: Vec<Vec<f64>> = Vec::new();
    // Each term's effects, one for each combination of its factors' levels.
    let cells: usize = sizes.iter().product();
    for term in &terms {
        let count = if kind == 2 && term == &vec![1] { cells } else { term.iter().map(|&f| sizes[f]).product() };
        let size = if term.iter().any(|&f| factors[f].0) { spread * random.next() } else { 2.0 };
        drawn.push((0..count).map(|_| size * normal(random)).collect());
    }
    let mut data = Data {
        y: Vec::new(),
        covariates: vec![Vec::new(); usize::from(covariate)],
        factors: factors.into_iter().map(|(random, nested)| Factor { values: Vec::new(), random, nested }).collect(),
        terms: terms.clone(),
    };
    for cell in 0..cells {
        let mut index = cell;
        let levels: Vec<usize> = sizes
            .iter()
            .map(|&size| {
                let level = index % size;
                index /= size;
                level
            })
            .collect();
        // Unbalanced now and then: a run lost, or a cell of repeats with one run more.
        let extra = random.next();
        let runs = if k.is_multiple_of(3) {
            runs
        } else if extra < 0.1 && (runs > 1 || kind == 4) {
            runs - 1
        } else if extra > 0.9 && runs > 1 {
            runs + 1
        } else {
            runs
        };
        for _ in 0..runs {
            let mut truth = start;
            for (term, effects) in terms.iter().zip(&drawn) {
                let at = if kind == 2 && term == &vec![1] { cell } else { term.iter().rev().fold(0, |at, &f| at * sizes[f] + levels[f]) };
                truth += effects[at];
            }
            if covariate {
                let x = (random.next() * 1000.0).round() / 100.0;
                truth += 0.4 * x;
                data.covariates[0].push(Some(x));
            }
            data.y.push(Some(((truth + normal(random)) * decimals).round() / decimals));
            for (f, factor) in data.factors.iter_mut().enumerate() {
                factor.values.push(Some(format!("L{}", levels[f] + 1)));
            }
        }
    }
    if k % 7 == 3 {
        data.y[4] = None;
        data.factors[0].values[6] = None;
    }
    // Rows to predict: known levels, and a new level of the last random factor.
    for i in 0..k % 3 {
        data.y.push(None);
        for column in &mut data.covariates {
            column.push(Some(5.5 + 8.0 * i as f64));
        }
        for factor in &mut data.factors {
            factor.values.push(Some(if factor.random && i == 1 { "Z9".to_owned() } else { "L2".to_owned() }));
        }
    }
    // The covariate comes first in the terms.
    if covariate {
        data.terms = [vec![0]].into_iter().chain(terms.iter().map(|term| term.iter().map(|f| f + 1).collect())).collect();
    }
    (data, format!("{name}, {sizes:?}, {runs} runs"))
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261226);
    let mut fitted = 0;
    for k in 0..40 {
        let (data, name) = study(k, &mut random);
        let options = Options {
            method: if k % 4 == 3 { "ml" } else { "reml" },
            test: if k % 2 == 0 { "kenwardRoger" } else { "satterthwaite" },
            level: [0.95, 0.9, 0.99][k % 3],
        };
        fitted += usize::from(fit(referee, &data, &options, &format!("random study {k} ({name}, {}, {})", options.method, options.test))?);
    }
    if fitted < 38 {
        return Err(format!("only {fitted} of 40 studies could be fitted"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    let treatment = names(&["A", "A", "A", "A", "A", "A", "B", "B", "B", "B", "B", "B"]);
    let batch = names(&["1", "1", "2", "2", "3", "3", "1", "1", "2", "2", "3", "3"]);
    let y = [10.1, 12.3, 11.9, 9.8, 12.2, 10.4, 13.0, 14.9, 15.2, 12.7, 14.8, 13.1];
    let data = |y: Vec<f64>, terms: &[&[usize]]| Data {
        y: y.into_iter().map(Some).collect(),
        covariates: vec![],
        factors: vec![
            Factor { values: treatment.clone(), random: false, nested: vec![] },
            Factor { values: batch.clone(), random: true, nested: vec![] },
        ],
        terms: terms.iter().map(|term| term.to_vec()).collect(),
    };
    let usual = Options { method: "reml", test: "kenwardRoger", level: 0.95 };
    let must = |fitted: bool, label: &str| if fitted { Ok(()) } else { Err(format!("{label}: both engines refused it")) };
    must(fit(referee, &data(y.to_vec(), &[&[0], &[1], &[0, 1]]), &usual, "both variances at 0")?, "both variances at 0")?;
    must(fit(referee, &data(y.to_vec(), &[&[1]]), &usual, "a random term alone")?, "a random term alone")?;
    // Rows that repeat exactly leave no error, and a term of single rows is the error itself.
    let flat: Vec<f64> = (0..12).map(|i| f64::from(i / 2)).collect();
    if fit(referee, &data(flat, &[&[0], &[1], &[0, 1]]), &usual, "repeats that agree")? {
        return Err("repeats that agree leave no error, so the model must be refused".to_owned());
    }
    for (scale, label) in [(1e150, "values near 1e150"), (1e-150, "values near 1e-150")] {
        let steady: Vec<f64> = y.iter().zip([0.0, 0.0, 6.0, 6.0, -4.0, -4.0].iter().cycle()).map(|(v, b)| (v + b) * scale).collect();
        must(fit(referee, &data(steady, &[&[0], &[1]]), &usual, label)?, label)?;
    }
    let far: Vec<f64> = y.iter().zip([0.0, 0.0, 6.0, 6.0, -4.0, -4.0].iter().cycle()).map(|(v, b)| v + b + 1e9).collect();
    must(fit(referee, &data(far, &[&[0], &[1]]), &usual, "a billion off")?, "a billion off")
}
