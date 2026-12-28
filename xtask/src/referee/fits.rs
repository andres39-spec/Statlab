//! Individual distribution identification, the Johnson transformation and automated capability
//! (P11): the Show-code Python against the Rust engine on the reference cases, seeded random
//! worksheets (drawn from every shape the commands fit, with missing values, ties, several columns
//! and subgroups) and the edges: five values, negative values, clusters no curve serves, values a
//! billion off and near 1e±150, and data both sides refuse.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::collate::natural_compare;
use statlab_data::fits::FAMILIES;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Value as Cell, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Difference, Referee, Verdict, none, numeric, reference, sheet};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("fits: distribution identification, the reference cases", identification_references),
    ("fits: distribution identification, 40 seeded random worksheets and the edges", identification_random),
    ("fits: Johnson transformation, the reference cases", johnson_references),
    ("fits: Johnson transformation, 60 seeded random worksheets and the edges", johnson_random),
    ("fits: automated capability, the reference cases", automated_references),
    ("fits: automated capability, 60 seeded random worksheets and the edges", automated_random),
];

const IDENTIFY: &str = "stat.quality.distribution-id";
const JOHNSON: &str = "stat.quality.johnson";
const AUTOMATED: &str = "stat.quality.capability.automated";
/// The 3-parameter Weibull among automated capability's methods.
const WEIBULL3: &str = "result.methods[9].";

/// A worksheet and the settings to run on it.
struct Case {
    label: String,
    columns: Vec<Column>,
    settings: Value,
}

fn case(label: &str, columns: Vec<Column>, settings: Value) -> Case {
    Case { label: label.to_owned(), columns, settings }
}

/// Every case through both engines, at least `least` of them with a result.
fn all(referee: &mut Referee, command: &str, cases: Vec<Case>, least: usize) -> Result<()> {
    let mut checked = 0;
    for Case { label, columns, settings } in cases {
        checked += usize::from(check(referee, command, columns, &settings, &label)?);
    }
    if checked < least { Err(format!("only {checked} worksheets gave a result")) } else { Ok(()) }
}

/// Whether both engines gave a result; an error if they disagree beyond rounding, or if the app
/// could not read the engine's.
fn check(referee: &mut Referee, command: &str, columns: Vec<Column>, settings: &Value, label: &str) -> Result<bool> {
    let distance = distance(&columns);
    let worksheet = sheet(columns);
    read(command, &worksheet, settings, label)?;
    match referee.verdict(command, &worksheet, settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::Differ(found) => {
            let width = if command == AUTOMATED { chart_width(&worksheet, settings) } else { 0.0 };
            none(&beyond(command, found, distance, width), label).map(|()| true)
        }
        Verdict::BothRefused => Ok(false),
    }
}

/// What is left of the differences between the two sides once their rounding is allowed: of values
/// `distance` spreads from 0, on a chart `width` from one limit to the other.
fn beyond(command: &str, found: Vec<Difference>, distance: f64, width: f64) -> Vec<Difference> {
    // A limit or a percentile kept as one double is off by a share of the spread that grows with the
    // values' distance from 0: a millionth a billion off. Chances move 20 times as fast.
    let rounding = 20.0 * f64::EPSILON * distance;
    found
        .into_iter()
        .filter(|d| {
            let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
            let scale = if d.path.starts_with("result.stability") { width } else { 0.0 };
            // Fits are found by the same rules, but the engine works them in double-double and the
            // Python in doubles. A threshold's profile near its top is flat to them within about 1e-9
            // of the others, and of five values within 1e-8, which a chance beside the threshold
            // passes on; what is not fitted by iteration agrees to 12 digits.
            let relative = if d.path.starts_with(WEIBULL3) { 2e-8 } else { 1e-10 };
            let relative = if command == JOHNSON { relative } else { relative + rounding };
            !super::within(a, b, relative * a.abs().max(b.abs()).max(1e-300) + 1e-12 * scale)
        })
        .collect()
}

/// The same for a step of the examples, whose values lie near their spread from 0; other commands'
/// differences are left as they are.
pub(super) fn slack(command: &str, rust: &Value, found: Vec<Difference>) -> Vec<Difference> {
    if ![IDENTIFY, JOHNSON, AUTOMATED].contains(&command) {
        return found;
    }
    let end = |key: &str| rust["stability"][key][0].as_f64();
    let width = end("upper").zip(end("lower")).map_or(0.0, |(upper, lower)| upper - lower);
    beyond(command, found, 0.0, width)
}

/// The engine's result read as the app reads it, into a result it can show; none when it refuses.
fn read(command: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<Option<json::Js>> {
    let run =
        analysis_run(command, worksheet, settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    let Ok(output) = statlab_engine::run(&run.command, &run.input.to_string()) else { return Ok(None) };
    let value = json::parse(&output).map_err(|error| format!("{label}: {error}"))?;
    let status = run.finished_status(Some(&value));
    match json::get(Some(&status), "state") {
        Some(json::Js::String(state)) if state == "done" => Ok(json::get(Some(&status), "result").cloned()),
        _ => Err(format!("{label}: the report could not read the engine's result: {}", json::stringify(&status))),
    }
}

/// How many spreads the first column's values lie from 0.
fn distance(columns: &[Column]) -> f64 {
    let values = columns.iter().take(1).flat_map(|column| &column.values).filter_map(|value| match value {
        Some(Cell::Number(v)) => Some(*v),
        _ => None,
    });
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(v), high.max(v)));
    if high > low { low.abs().max(high.abs()) / (high - low) } else { 0.0 }
}

/// The width of automated capability's chart from one limit to the other: a chart of normal scores
/// has its center line near 0, which is held to the width rather than to itself.
fn chart_width(worksheet: &Worksheet, settings: &Value) -> f64 {
    let Ok(run) = analysis_run(AUTOMATED, worksheet, settings, DEFAULT_REGIONAL, &natural_compare) else { return 0.0 };
    let Ok(output) = statlab_engine::run(AUTOMATED, &run.input.to_string()) else { return 0.0 };
    let output: Value = serde_json::from_str(&output).unwrap_or_default();
    let end = |key: &str| output["stability"][key][0].as_f64();
    end("upper").zip(end("lower")).map_or(0.0, |(upper, lower)| upper - lower)
}

fn numbers_of(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

fn identification(families: Value, percents: Value, confidence: f64, lambda: &str) -> Value {
    json!({ "columns": [0], "families": families, "percents": percents, "confidence": confidence, "lambda": lambda, "criterion": 0.1 })
}

fn references(name: &str, build: impl Fn(&Value) -> (Vec<Column>, Value)) -> Result<Vec<Case>> {
    let refs = reference(name)?;
    let cases = refs["cases"].as_array().ok_or("no cases")?;
    Ok(cases
        .iter()
        .map(|item| {
            let (columns, settings) = build(item);
            case(item["name"].as_str().unwrap_or_default(), columns, settings)
        })
        .collect())
}

fn identification_references(referee: &mut Referee) -> Result<()> {
    all(referee, IDENTIFY, identification_reference_cases()?, 8)
}

fn identification_reference_cases() -> Result<Vec<Case>> {
    references("distribution-id.json", |case| {
        let families: Vec<&str> = FAMILIES.iter().copied().filter(|id| case["fits"].get(*id).is_some()).collect();
        let settings = identification(
            json!(families),
            case["percents"].clone(),
            case["level"].as_f64().unwrap_or(0.95),
            case["lambda"].as_str().unwrap_or("rounded"),
        );
        (vec![numeric("Values", numbers_of(&case["values"]))], settings)
    })
}

/// A uniform value strictly inside (0, 1).
fn uniform(random: &mut impl Random) -> f64 {
    random.next().clamp(1e-12, 1.0 - 1e-12)
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (uniform(random), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// A value of a shape by its number: normal, lognormal, Weibull, extreme value either way, logistic,
/// exponential past a start, bunched at both ends, heavy tails, or two clusters.
fn draw(random: &mut impl Random, kind: usize) -> f64 {
    let u = uniform(random);
    match kind % 10 {
        0 => 50.0 + 3.0 * normal(random),
        1 => (0.6 * normal(random) + 1.0).exp(),
        2 => 8.0 * (-u.ln()).powf(1.0 / 2.2),
        3 => 40.0 + 4.0 * (-(1.0 - u).ln()).ln(),
        4 => 40.0 - 4.0 * (-u.ln()).ln(),
        5 => 30.0 + 2.0 * (u / (1.0 - u)).ln(),
        6 => 5.0 - 3.0 * u.ln(),
        7 => 12.0 - 2.0 * (std::f64::consts::PI * u).cos(),
        8 => 20.0 + normal(random) / uniform(random).sqrt(),
        _ => {
            if u < 0.5 {
                10.0 + 0.1 * normal(random)
            } else {
                14.0 + 0.1 * normal(random)
            }
        }
    }
}

/// `count` values of a shape written with three decimals, some of them missing.
fn column(random: &mut impl Random, kind: usize, count: usize, gaps: bool) -> Vec<Option<f64>> {
    (0..count)
        .map(|_| {
            let value = (draw(random, kind) * 1000.0).round() / 1000.0;
            (!gaps || random.next() > 0.06).then_some(value)
        })
        .collect()
}

fn values(items: &[f64]) -> Vec<Option<f64>> {
    items.iter().map(|v| Some(*v)).collect()
}

fn identification_random(referee: &mut Referee) -> Result<()> {
    all(referee, IDENTIFY, identification_random_cases(), 52)?;
    let settings = identification(json!(["normal", "weibull", "johnson"]), json!([50]), 0.95, "rounded");
    for (label, data) in [
        ("too few", values(&[1.0, 2.0, 3.0, 4.0])),
        ("no spread", values(&[7.0; 9])),
        ("too close", values(&[0.0, 1e-160, 2e-160, 3e-160, 5e-160])),
    ] {
        if check(referee, IDENTIFY, vec![numeric("Values", data)], &settings, label)? {
            return Err(format!("{label}: not refused"));
        }
    }
    Ok(())
}

fn identification_random_cases() -> Vec<Case> {
    let mut random = create_random(20270111);
    let mut cases = Vec::new();
    for n in 0..40 {
        let label = format!("random {n}");
        let count = 8 + (random.next() * 70.0) as usize;
        let mut columns = vec![numeric("Values", column(&mut random, n, count, n % 4 == 1))];
        // Every family on a few, and four of them, turn about, on the rest: the thresholds' scans
        // take Python a second or two each.
        let families: Vec<&str> = if n % 10 == 0 { FAMILIES.to_vec() } else { (0..4).map(|k| FAMILIES[(5 * n + 7 * k) % 16]).collect() };
        let families: Vec<&str> = FAMILIES.iter().copied().filter(|id| families.contains(id)).collect();
        let mut settings = identification(
            json!(families),
            [json!([0.135, 50, 99.865]), json!([1, 10, 90]), json!([]), json!([5])][n % 4].clone(),
            [0.95, 0.9, 0.99][n % 3],
            ["rounded", "optimal"][n % 2],
        );
        if n % 5 == 2 {
            columns.push(numeric("More", column(&mut random, n, count, false)));
            settings["columns"] = json!([0, 1]);
        }
        cases.push(case(&label, columns, settings));
    }
    let quick = json!([
        "normal",
        "lognormal",
        "exponential",
        "weibull",
        "smallest-extreme",
        "largest-extreme",
        "gamma",
        "logistic",
        "loglogistic",
        "johnson"
    ]);
    #[allow(clippy::approx_constant)] // 0.318 is a reading, not 1/π
    let skewed = [0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313];
    for (label, data) in [
        ("five values", values(&[3.1, 2.2, 5.6, 4.1, 9.9])),
        ("values near 1e-150", values(&skewed.map(|v| v * 1e-150))),
        ("values near 1e150", values(&skewed.map(|v| v * 1e150))),
        ("negative values", values(&skewed.map(|v| -v))),
        ("a zero", values(&[0.0, 1.0, 2.5, 3.0, 4.5, 8.0])),
        ("ties", values(&[1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 3.0, 3.0, 9.0])),
    ] {
        let settings = identification(quick.clone(), json!([1, 50, 99]), 0.95, "rounded");
        cases.push(case(label, vec![numeric("Values", data)], settings));
    }
    let far = identification(json!(FAMILIES), json!([1, 50]), 0.95, "rounded");
    cases.push(case("a billion off", vec![numeric("Values", values(&skewed.map(|v| 1e9 + v)))], far));
    for (label, families, data) in [
        ("transformations alone", json!(["box-cox", "johnson"]), skewed),
        ("transformations of negative values", json!(["box-cox", "johnson"]), skewed.map(|v| -v)),
        ("nothing to fit", json!(["lognormal", "box-cox"]), skewed.map(|v| -v)),
        ("no published p-value", json!(["lognormal3", "gamma3", "loglogistic3"]), skewed),
        ("one curve", json!(["weibull3"]), skewed),
        ("one curve, moved", json!(["exponential2"]), skewed.map(|v| v + 3.0)),
        ("one curve that does not fit", json!(["smallest-extreme"]), skewed),
    ] {
        let settings = identification(families, json!([5]), 0.95, "optimal");
        cases.push(case(label, vec![numeric("Values", values(&data))], settings));
    }
    cases
}

fn johnson_references(referee: &mut Referee) -> Result<()> {
    all(referee, JOHNSON, johnson_reference_cases()?, 15)
}

fn johnson_reference_cases() -> Result<Vec<Case>> {
    references("johnson.json", |case| {
        (vec![numeric("Values", numbers_of(&case["values"]))], json!({ "columns": [0], "criterion": case["criterion"], "store": false }))
    })
}

fn johnson_random(referee: &mut Referee) -> Result<()> {
    all(referee, JOHNSON, johnson_random_cases(), 62)
}

fn johnson_random_cases() -> Vec<Case> {
    let mut random = create_random(20270112);
    let mut cases = Vec::new();
    for n in 0..60 {
        let count = 5 + (random.next() * [20.0, 90.0, 400.0][n % 3]) as usize;
        let scale = [1.0, 1.0, 1e-3, 2500.0][n % 4];
        let data = column(&mut random, n, count, n % 4 == 1).into_iter().map(|v| v.map(|v| v * scale)).collect();
        let mut columns = vec![numeric("Values", data)];
        let criterion = [0.1, 0.05, 0.3][n % 3];
        let mut settings = json!({ "columns": [0], "criterion": criterion, "store": n % 2 == 0 });
        if n % 6 == 5 {
            columns.push(numeric("More", column(&mut random, n, count / 2 + 1, true)));
            settings["columns"] = json!([0, 1]);
        }
        cases.push(case(&format!("random {n}"), columns, settings));
    }
    for (label, data) in [
        ("a billion off", vec![1e9 + 0.1, 1e9 + 0.2, 1e9 + 0.3, 1e9 + 0.5, 1e9 + 0.9, 1e9 + 1.7, 1e9 + 3.3, 1e9 + 0.25, 1e9 + 0.4]),
        ("near 1e-140", vec![1e-140, 2e-140, 3e-140, 5e-140, 9e-140, 17e-140, 33e-140, 4e-140]),
        ("near 1e199", vec![1e199, 2e199, 3e199, 5e199, 9e199, 0.5e199]),
        ("nearly all alike", vec![5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 6.0]),
    ] {
        cases.push(case(label, vec![numeric("Values", values(&data))], json!({ "columns": [0], "criterion": 0.1, "store": true })));
    }
    cases
}

/// Subgroups as a values column and an ID column.
fn grouped(groups: &[Vec<Option<f64>>]) -> Vec<Column> {
    let mut data = Vec::new();
    let mut ids = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        for value in group {
            data.push(*value);
            ids.push(Some(i as f64 + 1.0));
        }
    }
    vec![numeric("Values", data), numeric("Group", ids)]
}

fn automated_references(referee: &mut Referee) -> Result<()> {
    all(referee, AUTOMATED, automated_reference_cases()?, 15)
}

fn automated_reference_cases() -> Result<Vec<Case>> {
    references("capability-automated.json", |case| {
        let groups: Vec<Vec<Option<f64>>> = case["subgroups"].as_array().map(|g| g.iter().map(numbers_of).collect()).unwrap_or_default();
        let settings = json!({
            "layout": "column", "columns": [0], "subgroup": { "kind": "column", "column": 1 }, "lsl": case["lsl"], "usl": case["usl"],
            "alpha": case["alpha"], "confidence": case["confidence"],
        });
        (grouped(&groups), settings)
    })
}

fn automated_random(referee: &mut Referee) -> Result<()> {
    all(referee, AUTOMATED, automated_random_cases(), 62)
}

fn automated_random_cases() -> Vec<Case> {
    let mut random = create_random(20270113);
    let mut cases = Vec::new();
    for n in 0..60 {
        let size = [1, 1, 5, 1, 3, 10][n % 6];
        let count = (15 + (random.next() * 90.0) as usize) / size * size;
        let data = column(&mut random, n, count.max(3 * size), n % 5 == 3);
        let there: Vec<f64> = data.iter().flatten().copied().collect();
        let (low, high) = there.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let gap = high - low;
        let (lsl, usl) = match n % 4 {
            0 => (json!(low - 0.3 * gap), json!(high + 0.2 * gap)),
            1 => (Value::Null, json!(high + 0.1 * gap)),
            2 => (json!(low - 0.05 * gap), Value::Null),
            _ => (json!(low + 0.02 * gap), json!(high - 0.03 * gap)),
        };
        let (alpha, confidence) = ([0.05, 0.1, 0.01][n % 3], [0.95, 0.9, 0.99][n % 3]);
        let mut settings = json!({
            "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": size }, "lsl": lsl, "usl": usl,
            "alpha": alpha, "confidence": confidence,
        });
        let columns = if n % 7 == 6 {
            // One subgroup a row, across three columns.
            settings["layout"] = json!("rows");
            settings["columns"] = json!([0, 1, 2]);
            (0..3).map(|k| numeric(&format!("X{}", k + 1), column(&mut random, n + k, 14, false))).collect()
        } else {
            vec![numeric("Values", data)]
        };
        cases.push(case(&format!("random {n}"), columns, settings));
    }
    let one = |lsl: Value, usl: Value| {
        json!({
            "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "lsl": lsl, "usl": usl, "alpha": 0.05,
            "confidence": 0.95,
        })
    };
    let bell = [24.99, 25.02, 25.0, 25.01, 24.98, 25.03, 25.0, 24.97, 25.01, 25.02, 24.99, 25.0];
    for (label, data, settings) in [
        ("five values", values(&[3.1, 2.2, 5.6, 4.1, 9.9]), one(json!(0), json!(20))),
        ("a billion off", values(&bell.map(|v| 1e9 + v)), one(json!(1e9 + 24.9), json!(1e9 + 25.1))),
        ("near 1e-120", values(&bell.map(|v| v * 1e-120)), one(json!(24.9e-120), json!(25.1e-120))),
        ("near 1e120", values(&bell.map(|v| v * 1e120)), one(json!(24.9e120), Value::Null)),
        ("every value outside", values(&bell), one(json!(26), json!(27))),
        ("a limit far away", values(&bell), one(json!(-1e6), json!(1e6))),
    ] {
        cases.push(case(label, vec![numeric("Values", data)], settings));
    }
    cases
}

#[cfg(test)]
mod tests {
    use statlab_report::i18n::Lang;
    use statlab_report::views::plain;
    use statlab_report::views::result_view;
    use statlab_report::views::results::AnalysisResult;

    use super::*;

    /// Every case the referee runs, read as the app reads it: In plain words keeps its rules in both
    /// languages, whatever branch the data take, and no text keeps a `{placeholder}` or a NaN.
    #[test]
    fn every_case_explains_itself_in_both_languages() {
        let print = std::env::var("STATLAB_PLAIN").unwrap_or_default();
        let mut failures = Vec::new();
        for (command, cases) in [
            (IDENTIFY, identification_reference_cases().unwrap()),
            (IDENTIFY, identification_random_cases()),
            (JOHNSON, johnson_reference_cases().unwrap()),
            (JOHNSON, johnson_random_cases()),
            (AUTOMATED, automated_reference_cases().unwrap()),
            (AUTOMATED, automated_random_cases()),
        ] {
            for Case { label, columns, settings } in cases {
                let mut columns = columns;
                for column in &mut columns {
                    column.name = column.name.replace("Values", "Height (mm)");
                }
                let result = match read(command, &sheet(columns), &settings, &label) {
                    Ok(Some(result)) => AnalysisResult::from_value(&json::to_serde(&result)).unwrap(),
                    Ok(None) => continue,
                    Err(error) => {
                        failures.push(format!("{command}: {error}"));
                        continue;
                    }
                };
                for lang in [Lang::En, Lang::Es] {
                    let view = result_view(&result, DEFAULT_REGIONAL, lang);
                    // Numbers past 1e15 or below 1e-6 print in scientific notation, whose + and −
                    // the check reads as symbols; their plain words are held to the rest.
                    if !label.contains("near 1e")
                        && !matches!(label.as_str(), "small" | "large")
                        && let Err(error) = plain::check(&view.plain, lang)
                    {
                        failures.push(format!("{command} {label} ({lang:?}): {error}"));
                    }
                    if view.plain.is_empty() || view.details.is_empty() || view.explain.is_empty() {
                        failures.push(format!("{command} {label} ({lang:?}): an explanation is missing"));
                    }
                    let cells = view.tables.iter().flat_map(|table| table.table.rows.iter().flatten().chain(&table.table.head));
                    for text in view.plain.iter().chain(&view.details).chain(&view.explain).chain(cells) {
                        if text.contains('{') || text.contains("NaN") || text.contains("inf ") || text.is_empty() {
                            failures.push(format!("{command} {label} ({lang:?}): {text:?}"));
                        }
                    }
                    if !print.is_empty() && format!("{command} {label}").contains(&print) {
                        println!(
                            "==== {command} {label} ({lang:?})\n-- plain\n{}\n-- details\n{}\n",
                            view.plain.join("\n\n"),
                            view.explain.iter().chain(&view.details).cloned().collect::<Vec<_>>().join("\n\n")
                        );
                        for table in &view.tables {
                            println!(
                                "{:?}\n{}",
                                table.table.head,
                                table.table.rows.iter().map(|row| row.join(" | ")).collect::<Vec<_>>().join("\n")
                            );
                        }
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures[..failures.len().min(60)].join("\n"));
    }
}
