//! Ordinal and nominal logistic regression (P11): the Show-code Python, NumPy's Newton steps on
//! columns made orthogonal in exact fractions with SciPy's linear program to settle whether a
//! finite fit exists, against the Rust engine's double-double fit and its certificate, on the
//! reference cases whose terms are one of the dialog's models, seeded random data (one part a row
//! and counts, every link, order and reference event, one to two continuous predictors, none or one
//! categorical, every model, missing cells) and the edges: categories separated and nearly so, an
//! aliased predictor, a level seen once, a hundred million parts a row, predictors a billion off
//! and near 1e±150, bad frequencies; with predictions at the rows with no response, on the cases
//! and the random data sets.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::worksheet::Column;
use statlab_report::scripts::fit_regression::model_terms;

use super::{Difference, Referee, differences, none, numeric, reference, sheet, text, within};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("ordinal and nominal logistic regression: the reference cases", references),
    ("ordinal and nominal logistic regression: 48 seeded random data sets", random),
    ("ordinal and nominal logistic regression: separation, aliasing, far values, refusals", edges),
];

/// One data set: each row's category, how many observations it stands for, the continuous
/// predictors and the categorical ones (each row's level by name).
#[derive(Clone)]
struct Data {
    ordinal: bool,
    y: Vec<Option<String>>,
    frequencies: Option<Vec<Option<f64>>>,
    /// The categories from the first to the last (ordinal), or none for their natural order.
    order: Option<Vec<String>>,
    /// The reference event (nominal), or none for the last.
    reference: Option<String>,
    continuous: Vec<Vec<Option<f64>>>,
    categorical: Vec<Vec<Option<String>>>,
    link: &'static str,
}

/// What a number is held to beyond 12 significant digits of itself, with why; `at` is the Python's
/// result, for the standard error beside a coefficient.
fn allowed(at: &Value, d: &Difference) -> bool {
    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return false };
    let size = a.abs().max(b.abs());
    let ends = |keys: &[&str]| keys.iter().any(|key| d.path.ends_with(key));
    // The coefficient's own standard error is its scale: one near 0 is a difference of larger
    // sums, right to 1e-12 of that error, and its z to 1e-12 beyond its own digits.
    if d.path.ends_with(".coef") {
        let pointer = d.path["result".len()..].replace('[', ".").replace(']', "").replace('.', "/");
        let se = at.pointer(&format!("{}/se", pointer.trim_end_matches("/coef"))).and_then(Value::as_f64).unwrap_or(0.0);
        return within(a, b, 1e-12 * se.max(size));
    }
    // A χ², and G, the difference of two log-likelihoods: right to 1e-10 of itself, and to 1e-11
    // where it is 0 in exact arithmetic (a model as large as its table, or a symmetric one). A
    // p-value moves with its χ² by about χ²/2 of itself, near its |ln p|.
    let chi = |bound: f64| within(a, b, bound * size + 1e-11);
    if ends(&[".chi", ".wald", ".lr"]) {
        return chi(1e-10);
    }
    if ends(&[".p", ".waldP", ".lrP"]) {
        // With 1 degree of freedom, a χ² of rounding for one of 0 leaves the p-value √χ² from 1.
        return within(a, b, 1e-10 * size * (1.0 + size.ln().abs())) || a.min(b) > 1.0 - 1e-5;
    }
    if ends(&[".z"]) {
        return within(a, b, 1e-12 * size.max(1.0));
    }
    // A chance is the exponential of its linear predictor, whose last place moves it by about
    // |ln p| units of its own.
    if d.path.contains(".chances[") {
        return within(a, b, 1e-13 * size * (1.0 + size.ln().abs()));
    }
    // McFadden's R² is 1 less a ratio near 1.
    ends(&[".rSquared"]) && within(a, b, 1e-13)
}

/// Whether both engines gave a result; an error if they disagree.
fn fit(referee: &mut Referee, data: &Data, model: &str, level: f64, label: &str) -> Result<bool> {
    let mut columns: Vec<Column> = vec![text("Y", data.y.clone())];
    let continuous: Vec<usize> = (0..data.continuous.len()).map(|i| 1 + i).collect();
    columns.extend(data.continuous.iter().enumerate().map(|(i, values)| numeric(&format!("X{}", i + 1), values.clone())));
    let categorical: Vec<usize> = (0..data.categorical.len()).map(|i| columns.len() + i).collect();
    columns.extend(data.categorical.iter().enumerate().map(|(i, values)| text(&format!("G{}", i + 1), values.clone())));
    let frequencies = data.frequencies.as_ref().map_or(-1, |values| {
        columns.push(numeric("N", values.clone()));
        columns.len() as i64 - 1
    });
    let mut settings = json!({
        "response": 0, "frequencies": frequencies, "continuous": continuous, "categorical": categorical,
        "model": model, "level": level, "predict": true,
    });
    let command = if data.ordinal {
        settings["order"] = json!(data.order);
        settings["link"] = json!(data.link);
        "stat.regression.ordinal-logistic"
    } else {
        settings["reference"] = json!(data.reference);
        "stat.regression.nominal-logistic"
    };
    match referee.both(command, &sheet(columns), &settings).map_err(|error| format!("{label}: {error}"))? {
        (Err(_), Err(_)) => Ok(false),
        (Err(error), Ok(_)) => Err(format!("{label}: the Python alone refused it: {error}")),
        (Ok(_), Err(error)) => Err(format!("{label}: the Rust alone refused it: {error}")),
        (Ok(python), Ok(rust)) => {
            let found: Vec<_> = differences(&python, &rust, 12).into_iter().filter(|d| !allowed(&python, d)).collect();
            none(&found, label).map(|()| true)
        }
    }
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// The model whose terms these are, if they are one of the dialog's.
fn model_of(terms: &Value, continuous: usize, categorical: usize) -> Option<&'static str> {
    let terms: Vec<Vec<usize>> = serde_json::from_value(terms.clone()).ok()?;
    ["linear", "interactions", "quadratic"].into_iter().find(|model| model_terms(model, continuous, categorical).as_ref() == Some(&terms))
}

/// The k-th category or level by name, in natural order.
fn named(k: u64) -> String {
    format!("K{k:02}")
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("category-regression.json")?;
    let mut checked = 0;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let label = case["name"].as_str().unwrap_or_default();
        let input = &case["input"];
        let names = |codes: &Value| -> Vec<Option<String>> {
            codes.as_array().into_iter().flatten().map(|code| code.as_u64().map(named)).collect()
        };
        let mut continuous: Vec<Vec<Option<f64>>> = input["continuous"].as_array().into_iter().flatten().map(floats).collect();
        let mut categorical: Vec<Vec<Option<String>>> =
            input["categorical"].as_array().into_iter().flatten().map(|factor| names(&factor["codes"])).collect();
        let Some(model) = model_of(&input["terms"], continuous.len(), categorical.len()) else { continue };
        // The new settings the case predicts at, as rows with no response.
        let mut y = names(&input["y"]);
        let predict = &input["predict"];
        for (j, column) in continuous.iter_mut().enumerate() {
            column.extend(floats(&predict["continuous"][j]));
        }
        for (j, column) in categorical.iter_mut().enumerate() {
            column.extend(names(&predict["categorical"][j]));
        }
        let rows = continuous.iter().map(Vec::len).chain(categorical.iter().map(Vec::len)).max().unwrap_or(0);
        y.resize(rows, None);
        let data = Data {
            ordinal: case["kind"] == "ordinal",
            y,
            frequencies: input["frequencies"].is_array().then(|| {
                let mut values = floats(&input["frequencies"]);
                values.resize(rows, None);
                values
            }),
            order: None,
            reference: input["reference"].as_u64().map(named),
            continuous,
            categorical,
            link: match input["link"].as_str() {
                Some("normit") => "normit",
                Some("gompit") => "gompit",
                _ => "logit",
            },
        };
        if !fit(referee, &data, model, input["level"].as_f64().unwrap_or(0.95), label)? {
            return Err(format!("{label}: both engines refused it"));
        }
        checked += 1;
    }
    if checked < 20 {
        return Err(format!("only {checked} reference cases have a dialog's model"));
    }
    Ok(())
}

fn random(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261226);
    const LEVELS: [&str; 3] = ["North", "East", "South"];
    const GRADES: [&str; 5] = ["Good", "Fair", "Poor", "Bad", "Awful"];
    let mut fitted = 0;
    for k in 0..48 {
        let ordinal = k % 2 == 0;
        let model = ["linear", "linear", "interactions", "quadratic"][(k / 2) % 4];
        let c = 1 + (random.next() * 2.0).floor() as usize;
        let g = usize::from(random.next() < 0.5);
        let levels = 2 + (random.next() * 2.0).floor() as usize;
        let categories = 3 + (random.next() * 3.0).floor() as usize;
        let counted = k % 4 < 2;
        let settings = 8 + (random.next() * 8.0).floor() as usize;
        let n = if counted { settings * categories } else { 80 + (random.next() * 60.0).floor() as usize };
        let link = ["logit", "normit", "gompit"][(k / 2) % 3];
        let starts: Vec<f64> = (0..c).map(|_| [0.0, -5.0, 100.0][(random.next() * 3.0).floor() as usize]).collect();
        let slopes: Vec<f64> = (0..c).map(|_| (random.next() - 0.5) * 0.7).collect();
        let shift = random.next() - 0.5;
        let mut data = Data {
            ordinal,
            y: Vec::new(),
            frequencies: counted.then(Vec::new),
            order: (ordinal && k % 6 != 4).then(|| GRADES[..categories].iter().map(|&name| name.to_owned()).collect()),
            reference: (!ordinal && k % 6 != 5).then(|| GRADES[k % 3].to_owned()),
            continuous: vec![Vec::new(); c],
            categorical: vec![Vec::new(); g],
            link,
        };
        let mut x = vec![0.0; c];
        for i in 0..n {
            let category = i % categories;
            // The counted data give a row to each category of a setting.
            if !counted || category == 0 {
                x = (0..c).map(|_| (random.next() * 10.0 * 100.0).round() / 100.0).collect();
            }
            let group = if counted { i / categories } else { i } % levels;
            let eta =
                x.iter().zip(&slopes).map(|(x, slope)| slope * (x - 5.0)).sum::<f64>() + if g > 0 { shift * group as f64 } else { 0.0 };
            // How the category's chance moves with the setting: enough for either model to follow.
            let weight = |q: usize| (eta * (q as f64 - 1.0) * 0.6 - 0.15 * (q as f64 - 1.0).powi(2)).exp();
            let total: f64 = (0..categories).map(weight).sum();
            if counted {
                data.y.push(Some(GRADES[category].to_owned()));
                let mean = 24.0 * weight(category) / total;
                if let Some(frequencies) = data.frequencies.as_mut() {
                    frequencies.push(Some((mean * (0.6 + 0.8 * random.next())).round()));
                }
            } else {
                let mut left = random.next() * total;
                let drawn = (0..categories).find(|&q| {
                    left -= weight(q);
                    left < 0.0
                });
                data.y.push(Some(GRADES[drawn.unwrap_or(categories - 1)].to_owned()));
            }
            for (j, value) in x.iter().enumerate() {
                data.continuous[j].push(Some(starts[j] + value));
            }
            if g > 0 {
                data.categorical[0].push(Some(LEVELS[group].to_owned()));
            }
            if k % 7 == 3 && i % 9 == 4 {
                match i % 2 {
                    0 => data.y[i] = None,
                    _ => data.continuous[0][i] = None,
                }
            }
        }
        // New settings to predict at: rows with every predictor but no response.
        for i in 0..1 + k % 3 {
            data.y.push(None);
            for (j, column) in data.continuous.iter_mut().enumerate() {
                column.push(Some(starts[j] + (random.next() * 1200.0).round() / 100.0 - 1.0));
            }
            if g > 0 {
                data.categorical[0].push(Some(LEVELS[i % levels].to_owned()));
            }
            if let Some(frequencies) = data.frequencies.as_mut() {
                frequencies.push(None);
            }
        }
        let level = [0.95, 0.9, 0.99][k % 3];
        let kind = if ordinal { "ordinal" } else { "nominal" };
        let label = format!("random fit {k} ({kind}, {model}, {link}, {categories} categories, {c} continuous, {g} categorical)");
        // A random data set can separate its categories; then both engines must refuse it alike.
        fitted += usize::from(fit(referee, &data, model, level, &label)?);
    }
    if fitted < 40 {
        return Err(format!("only {fitted} of the random data sets could be fitted"));
    }
    Ok(())
}

fn edges(referee: &mut Referee) -> Result<()> {
    let some = |values: &[f64]| values.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let names = |values: &[&str]| values.iter().map(|&v| Some(v.to_owned())).collect::<Vec<_>>();
    let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
    let data = |ordinal: bool, y: &[&str], x: &[f64]| Data {
        ordinal,
        y: names(y),
        frequencies: None,
        order: None,
        reference: None,
        continuous: vec![some(x)],
        categorical: vec![],
        link: "logit",
    };
    let apart = ["A", "A", "A", "A", "B", "B", "B", "B", "C", "C", "C", "C"];
    let mixed = ["A", "A", "B", "A", "B", "A", "C", "B", "C", "B", "A", "C"];
    let nearly = ["A", "A", "A", "B", "B", "B", "B", "B", "C", "C", "C", "C"];
    for ordinal in [true, false] {
        let kind = if ordinal { "ordinal" } else { "nominal" };
        let refused = |fitted: bool, what: &str| if fitted { Err(format!("{kind}, {what}: not refused")) } else { Ok(()) };
        let accepted = |fitted: bool, what: &str| if fitted { Ok(()) } else { Err(format!("{kind}, {what}: refused")) };
        // Categories the predictor separates completely, and nearly (they share the value 4).
        refused(fit(referee, &data(ordinal, &apart, &x), "linear", 0.95, "separated categories")?, "separated categories")?;
        let mut tied = x;
        tied[3] = 3.0;
        refused(fit(referee, &data(ordinal, &nearly, &tied), "linear", 0.95, "nearly separated")?, "nearly separated")?;
        // Every link with overlap.
        for link in if ordinal { &["logit", "normit", "gompit"][..] } else { &["logit"][..] } {
            let mut some_link = data(ordinal, &mixed, &x);
            some_link.link = link;
            let label = format!("{kind} overlapping categories, {link}");
            accepted(fit(referee, &some_link, "linear", 0.95, &label)?, &label)?;
        }
        // A predictor that is the sum of two others is left out, and a constant one.
        let x2 = [2.0, 1.0, 4.0, 3.0, 6.0, 5.0, 8.0, 9.0, 7.0, 10.0, 3.0, 5.0];
        let sum: Vec<f64> = x.iter().zip(&x2).map(|(a, b)| a + b).collect();
        let mut aliased = data(ordinal, &mixed, &x);
        aliased.continuous.extend([some(&x2), some(&sum), some(&[7.0; 12])]);
        accepted(fit(referee, &aliased, "linear", 0.95, &format!("{kind}, an aliased predictor"))?, "an aliased predictor")?;
        // A level seen once separates its category, so there is no fit.
        let mut once = data(ordinal, &mixed, &x);
        once.categorical = vec![names(&["L", "L", "M", "M", "L", "M", "L", "M", "L", "M", "L", "N"])];
        refused(fit(referee, &once, "linear", 0.95, "a level seen once")?, "a level seen once")?;
        // Counts near a hundred million a row, and a predictor a billion off or near 1e±150.
        let counts = [9e7, 3e7, 1e7, 7e7, 4e7, 2e7, 4e7, 5e7, 4e7, 1e7, 4e7, 8e7];
        for (what, shift, scale) in
            [("counts near a hundred million", 0.0, 1.0), ("a billion off", 1e9, 1.0), ("1e150", 0.0, 1e150), ("1e-150", 0.0, 1e-150)]
        {
            let settings: Vec<f64> = (0..12).map(|i| shift + scale * f64::from(i / 3)).collect();
            let mut large = data(ordinal, &["A", "B", "C"].repeat(4), &settings);
            large.frequencies = Some(some(&counts));
            accepted(fit(referee, &large, "linear", 0.95, &format!("{kind}, {what}"))?, what)?;
        }
        // Frequencies that are not whole numbers, or below 0, are refused; a 0 leaves its row out.
        for bad in [1.5, -1.0] {
            let mut wrong = data(ordinal, &mixed, &x);
            wrong.frequencies = Some(some(&[2.0, 1.0, bad, 3.0, 2.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 3.0]));
            refused(fit(referee, &wrong, "linear", 0.95, "a bad frequency")?, "a bad frequency")?;
        }
        let mut zero = data(ordinal, &mixed, &x);
        zero.frequencies = Some(some(&[2.0, 1.0, 0.0, 3.0, 2.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 3.0]));
        accepted(fit(referee, &zero, "linear", 0.95, "a frequency of 0")?, "a frequency of 0")?;
        // Twenty categories, the most allowed.
        let many: Vec<String> = (0..20 * 12).map(|i| named((i * 7 % 20) as u64)).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let settings: Vec<f64> = (0..20 * 12).map(|i| f64::from(i * i % 17)).collect();
        accepted(fit(referee, &data(ordinal, &many, &settings), "linear", 0.95, "twenty categories")?, "twenty categories")?;
    }
    Ok(())
}
