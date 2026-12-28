//! `cargo xtask referee [filter…]`: Python as the referee (see "Validation plan" in CLAUDE.md).
//! Every Stat and Graph command's Show-code Python, as statlab-report's builders write it, runs in
//! CPython with the NumPy and SciPy of `scripts/references/requirements.txt` (the versions v1's
//! engine ran in Pyodide), and must give the Rust engine's numbers to 12 significant digits, on the
//! reference datasets and on seeded random worksheets: the differential tests of R0 to R4, which
//! ran the Python in Pyodide, translated. A filter runs only the tests whose names contain it.
//!
//! The Python is `STATLAB_PYTHON`, else `python3`; it runs `scripts/references/referee.py`, one
//! process for each of `STATLAB_REFEREE_THREADS` threads (as many as the machine has cores).
//! The tests named `references: …` run each script of `scripts/references/` and check that it still
//! writes its reference file byte for byte (`references.rs`).

mod anom;
mod anova;
mod association;
mod attribute_agreement;
mod attribute_gage;
mod basic_tests;
mod best_subsets;
mod binary_factorial;
mod capability;
mod capability_more;
mod category_graphs;
mod category_regression;
mod control_charts;
mod descriptive;
mod design_power;
mod distribution_plot;
mod dominant_cause;
mod dunnett;
mod emp;
mod end_count;
mod equal_variances;
mod equivalence;
mod examples;
mod factor_plots;
mod factorial;
mod fit_regression;
mod gage;
mod gage_accuracy;
mod general_linear_model;
mod glm;
mod graphical_summary;
mod graphs;
mod means_tests;
mod mixture;
mod nonparametrics;
mod normality;
mod optimizer;
mod pareto;
mod power;
mod pre_control_oee;
// P9: trend analysis and decomposition.
// P9: the correlograms.
mod correlogram;
// P9: principal components and item analysis.
mod multivariate_pca_item;
// P11: MANOVA and the multivariate methods.
mod multi;
// P12: the decision tree.
mod decision_tree;
// P12: gradient boosting.
mod gradient_boosting;
// P12: model comparison.
mod model_comparison;
mod probability_plot;
mod quality_tools;
mod rare_multivariate;
// P12: the random forest.
mod random_forest;
mod references;
mod regression;
mod relation_graphs;
mod resampling;
mod response_surface;
mod sample_size;
mod special_charts;
mod spread_graphs;
mod surface_grid;
// P10: the parallel coordinates, binned scatter and wafer plots.
mod advanced_plots;
mod tables;
mod taguchi;
mod time_series_trend;
mod time_weighted;
mod tolerance_sampling;
mod vda5_acceptance;
// P5: the multi-vari and variability charts, the measurement agreement plot and the tolerance parallelogram.
mod advanced_graphs;
mod agreement_tolerance;
mod multi_vari;
// P9: cluster observations and cluster variables.
mod cluster;
mod graph_builder;
// P9: moving average, single and double exponential smoothing.
mod smoothing;
// P9: Winters' method.
mod winters;
// P11: the mixed effects model.
mod gage_expanded;
mod mixed_model;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
mod arima;
mod dickey_fuller;
// P11: Cox regression and repairable systems.
mod cox;
mod repairable;
// P11: the distribution analysis of life data.
mod life_distribution;
// P11: accelerated life testing, regression with life data and probit analysis.
mod life_stress;
// P11: test plans, warranty analysis and the stability study.
mod reliability_plans;
// P11: distribution identification, Johnson and automated capability.
mod fits;
// P10: the Assistant's report cards.
pub mod assistant;
// P11: screening and split-plot designs.
mod designs;
// P11: nonlinear, orthogonal and partial least squares regression.
mod nonlinear;
mod orthogonal;
mod partial_least_squares;

use std::io::{BufRead, BufReader, Write};
use std::panic::AssertUnwindSafe;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::Mutex;
use std::time::Instant;

use serde_json::{Value, json};
use statlab_core::random::Random;
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{CellValue, Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::scripts::analyses::build;

use crate::Result;

/// What a script or the engine gave: its result as JSON, or the error it stopped with.
pub type Outcome = std::result::Result<Value, String>;

/// NumPy's SIMD code paths that a machine may or may not have. Its exp, log, sin and the like part from
/// glibc's in the last bit on each (AVX2 and AVX-512 differently), and GitHub's runners come both with
/// and without AVX-512, so the same commit passed on one and failed on the other (d3(3) of
/// numerics.json moved by 10 units in the last place). Turned off, NumPy runs its baseline code, the
/// same on every x86-64 machine, with glibc's libm, as the engine's native tests do.
const NUMPY_SIMD_OFF: &str = "X86_V3 X86_V4 AVX512_ICL AVX512_SPR AVX512F AVX512_SKX AVX512_CLX AVX512_CNL AVX2 FMA3 F16C AVX";

/// `program` with the flags and environment every referee run of Python takes.
pub fn python(program: &str) -> Command {
    let mut command = Command::new(program);
    command.args(["-I", "-W", "ignore"]).env("NPY_DISABLE_CPU_FEATURES", NUMPY_SIMD_OFF);
    command
}

/// A CPython process running `scripts/references/referee.py`.
struct Python {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Python {
    fn start() -> Result<Python> {
        let program = std::env::var("STATLAB_PYTHON").unwrap_or_else(|_| "python3".to_owned());
        let script = crate::root().join("scripts/references/referee.py");
        let mut child = python(&program)
            .arg(&script)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("{program}: {error} (set STATLAB_PYTHON to a Python with scripts/references/requirements.txt)"))?;
        let input = child.stdin.take().ok_or("no stdin")?;
        let mut output = BufReader::new(child.stdout.take().ok_or("no stdout")?);
        let mut line = String::new();
        output.read_line(&mut line).map_err(|error| error.to_string())?;
        let versions: Value =
            serde_json::from_str(&line).map_err(|_| format!("{program} could not start the referee (does it have NumPy and SciPy?)"))?;
        for (package, pinned) in pinned()? {
            let found = versions[package.as_str()].as_str().unwrap_or_default();
            if found != pinned {
                return Err(format!(
                    "{program} has {package} {found}, not {pinned}: install scripts/references/requirements.txt and set STATLAB_PYTHON"
                ));
            }
        }
        Ok(Python { child, input, output })
    }

    /// Run a script and give back its `result`, or its error.
    fn run(&mut self, code: &str) -> Result<Outcome> {
        let request = json!({ "code": code }).to_string();
        writeln!(self.input, "{request}").and_then(|()| self.input.flush()).map_err(|error| format!("the referee stopped: {error}"))?;
        let mut line = String::new();
        if self.output.read_line(&mut line).map_err(|error| error.to_string())? == 0 {
            return Err("the referee stopped".to_owned());
        }
        let mut answer: Value = serde_json::from_str(&line).map_err(|error| format!("the referee's answer: {error}"))?;
        Ok(match answer.get_mut("value") {
            Some(value) => Ok(value.take()),
            None => Err(answer["error"].as_str().unwrap_or_default().to_owned()),
        })
    }
}

impl Drop for Python {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// NumPy's and SciPy's versions in `scripts/references/requirements.txt`.
fn pinned() -> Result<Vec<(String, String)>> {
    let path = crate::root().join("scripts/references/requirements.txt");
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(text
        .lines()
        .filter_map(|line| line.split_once("=="))
        .filter(|(package, _)| matches!(*package, "numpy" | "scipy"))
        .map(|(package, version)| (package.to_owned(), version.trim().to_owned()))
        .collect())
}

/// What a test gets: its thread's Python.
pub struct Referee {
    python: Option<Python>,
}

impl Referee {
    /// Run a Python script.
    pub fn python(&mut self, code: &str) -> Result<Outcome> {
        if self.python.is_none() {
            self.python = Some(Python::start()?);
        }
        self.python.as_mut().ok_or("no Python")?.run(code)
    }

    /// The command's run on this worksheet with these settings (v1's `COMMANDS[id].build`, with the
    /// regional settings `.` and month first), through both engines.
    pub fn both(&mut self, id: &str, worksheet: &Worksheet, settings: &Value) -> Result<(Outcome, Outcome)> {
        let (built, command) = build(id, worksheet, settings, DEFAULT_REGIONAL, &natural_compare)?;
        let python = self.python(&built.script.code)?;
        let rust = rust(&command, &built.input);
        Ok((python, rust))
    }

    /// Where the two engines' results disagree beyond 12 significant digits, with the Python's
    /// result; an error from either engine fails the test.
    pub fn compare(&mut self, id: &str, worksheet: &Worksheet, settings: &Value) -> Result<(Value, Vec<Difference>)> {
        let (python, rust) = self.both(id, worksheet, settings)?;
        let python = python.map_err(|error| format!("the Python stopped: {error}"))?;
        let rust = rust.map_err(|error| format!("the Rust stopped: {error}"))?;
        let found = differences(&python, &rust, 12);
        Ok((python, found))
    }

    /// Where the two engines disagree, or that both refused the data; one refusing it alone is a
    /// difference at `error`.
    pub fn verdict(&mut self, id: &str, worksheet: &Worksheet, settings: &Value) -> Result<Verdict> {
        Ok(match self.both(id, worksheet, settings)? {
            (Err(_), Err(_)) => Verdict::BothRefused,
            (Err(error), Ok(_)) => {
                Verdict::Differ(vec![Difference { path: "error".to_owned(), python: json!(error), rust: json!("a result") }])
            }
            (Ok(_), Err(error)) => {
                Verdict::Differ(vec![Difference { path: "error".to_owned(), python: json!("a result"), rust: json!(error) }])
            }
            (Ok(python), Ok(rust)) => Verdict::Differ(differences(&python, &rust, 12)),
        })
    }

    /// `compare`, and fail where they disagree.
    pub fn agree(&mut self, id: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<Value> {
        let (python, found) = self.compare(id, worksheet, settings).map_err(|error| format!("{label}: {error}"))?;
        none(&found, label)?;
        Ok(python)
    }
}

/// What the two engines did with the same run.
pub enum Verdict {
    Differ(Vec<Difference>),
    BothRefused,
}

/// The Rust engine's result for a command and its input, sent as the app sends it: through
/// JavaScript's `JSON.stringify`, which writes 1.0 as 1 and −0 as 0.
pub fn rust(command: &str, input: &Value) -> Outcome {
    match statlab_engine::run(command, &json::stringify(&json::from_serde(input))) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| error.to_string()),
        Err(error) => Err(error.to_string()),
    }
}

/// A place where the two results disagree: its path in the result, and each engine's value there.
#[derive(Debug)]
pub struct Difference {
    pub path: String,
    pub python: Value,
    pub rust: Value,
}

/// Numbers agree when they differ by at most this share of the larger, 10^-digits.
/// Whether `a` and `b` are within `bound` of each other; a NaN anywhere is not.
pub fn within(a: f64, b: f64, bound: f64) -> bool {
    (a - b).abs() <= bound
}

pub fn agree(a: f64, b: f64, digits: i32) -> bool {
    a == b || (a.is_finite() && b.is_finite() && (a - b).abs() <= 10f64.powi(-digits) * a.abs().max(b.abs()))
}

/// Every place where `rust` differs from `python`: numbers that do not agree to `digits`
/// significant digits, and anything else that is not the same (types, text, nulls, list lengths,
/// object keys, in any order).
pub fn differences(python: &Value, rust: &Value, digits: i32) -> Vec<Difference> {
    let mut found = Vec::new();
    walk(python, rust, digits, "result", &mut found);
    found
}

fn walk(python: &Value, rust: &Value, digits: i32, path: &str, found: &mut Vec<Difference>) {
    let mut differ =
        |path: String, python: &Value, rust: &Value| found.push(Difference { path, python: python.clone(), rust: rust.clone() });
    match (python, rust) {
        (Value::Number(a), Value::Number(b)) => {
            if !agree(a.as_f64().unwrap_or(f64::NAN), b.as_f64().unwrap_or(f64::NAN), digits) {
                differ(path.to_owned(), python, rust);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                differ(format!("{path}.length"), &json!(a.len()), &json!(b.len()));
                return;
            }
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                walk(x, y, digits, &format!("{path}[{i}]"), found);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let mut keys: Vec<&String> = a.keys().chain(b.keys()).collect();
            keys.sort();
            keys.dedup();
            for key in keys {
                match (a.get(key), b.get(key)) {
                    (Some(x), Some(y)) => walk(x, y, digits, &format!("{path}.{key}"), found),
                    (x, y) => found.push(Difference {
                        path: format!("{path}.{key}"),
                        python: x.cloned().unwrap_or(Value::Null),
                        rust: y.cloned().unwrap_or(Value::Null),
                    }),
                }
            }
        }
        _ => {
            if python != rust {
                differ(path.to_owned(), python, rust);
            }
        }
    }
}

/// Fail with the first few differences, if there are any.
pub fn none(found: &[Difference], label: &str) -> Result<()> {
    if found.is_empty() {
        return Ok(());
    }
    let shown: Vec<String> = found.iter().take(5).map(|d| format!("{}: Python {} Rust {}", d.path, d.python, d.rust)).collect();
    Err(format!("{label}: {} differences: {}", found.len(), shown.join("; ")))
}

/// Fail unless a condition holds.
pub fn check(condition: bool, what: impl FnOnce() -> String) -> Result<()> {
    if condition { Ok(()) } else { Err(what()) }
}

/// Symmetric datasets, whose skewness (and, for some, kurtosis) cancel to about 0: there the two
/// results agree only to within a few ulps of the terms they cancel, not to 12 significant digits of
/// what is left (see `shape_agree`).
pub fn symmetric() -> Vec<Vec<f64>> {
    vec![
        vec![0.0015, 0.0025, 0.0035, 0.0045, 0.0055, 0.0065],
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        vec![-3.0, -1.0, 0.0, 1.0, 3.0],
        (0..41).map(|i| ((24.9 + f64::from(i) * 0.005) * 1000.0).round() / 1000.0).collect(),
        vec![7.1, 7.3, 7.3, 7.5, 7.5, 7.5, 7.7, 7.7, 7.9],
    ]
}

/// Skewness and kurtosis agree within 1e-12 of 0 rather than to 12 significant digits. They are
/// means of standardized cubes and fourth powers, z³ and z⁴, terms of order 1 that cancel on
/// symmetric data to about 1e-16; the Rust's `powf` and CPython's `pow` can differ in the last bit
/// of each term, which leaves the two results a few ulps of the terms apart, as large a share of
/// what is left as you like. 1e-12 is 10,000 ulps of a term: the error of 10,000 values whose cubes
/// each round the other way, far beyond what any sample here gives, and far below the 2 decimals
/// the app shows.
pub fn shape_agree(found: Vec<Difference>) -> Vec<Difference> {
    found
        .into_iter()
        .filter(|d| {
            let shape = d.path.ends_with(".Skewness") || d.path.ends_with(".Kurtosis");
            !(shape && matches!((d.python.as_f64(), d.rust.as_f64()), (Some(a), Some(b)) if (a - b).abs() <= 1e-12))
        })
        .collect()
}

/// A numeric column.
pub fn numeric(name: &str, values: Vec<Option<f64>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Numeric, values: values.into_iter().map(|v| v.map(Cell::Number)).collect() }
}

/// A numeric column with no missing values.
pub fn numbers(name: &str, values: &[f64]) -> Column {
    numeric(name, values.iter().map(|&v| Some(v)).collect())
}

/// A text column.
pub fn text(name: &str, values: Vec<Option<String>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Text, values: values.into_iter().map(|v| v.map(Cell::Text)).collect() }
}

/// A text column from string slices.
pub fn texts(name: &str, values: &[Option<&str>]) -> Column {
    text(name, values.iter().map(|v| v.map(str::to_owned)).collect())
}

/// A date column of UTC timestamps.
pub fn dates(name: &str, values: Vec<Option<f64>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Date, values: values.into_iter().map(|v| v.map(Cell::Number)).collect() }
}

/// A group column of a few labels, numbers or text, with some rows left without one.
pub fn group_column(random: &mut impl Random, rows: usize, labels: &[&str]) -> Column {
    if random.next() < 0.5 {
        let values =
            (0..rows)
                .map(|_| {
                    if random.next() < 0.1 { None } else { Some(labels[(random.next() * labels.len() as f64).floor() as usize].to_owned()) }
                })
                .collect();
        text("Machine", values)
    } else {
        let numbers = [3.0, 1.0, 2.5, -1.0];
        let values = (0..rows)
            .map(|_| if random.next() < 0.1 { None } else { Some(numbers[(random.next() * numbers.len() as f64).floor() as usize]) })
            .collect();
        numeric("Shift", values)
    }
}

/// A worksheet of these columns.
pub fn sheet(columns: Vec<Column>) -> Worksheet {
    Worksheet { columns }
}

/// A cell's number, or none.
pub fn cell_number(cell: &CellValue) -> Option<f64> {
    match cell {
        Some(Cell::Number(value)) => Some(*value),
        _ => None,
    }
}

/// Values read from a reference file's JSON (numbers, and null for missing).
pub fn values_of(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Text read from a reference file's JSON (strings, and null for missing).
pub fn strings_of(value: &Value) -> Vec<Option<String>> {
    value.as_array().map(|items| items.iter().map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// A reference file of `src/analyses/references/`.
pub fn reference(name: &str) -> Result<Value> {
    let path = crate::root().join("src/analyses/references").join(name);
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
}

/// NIST's univariate datasets (`src/analyses/references/nist/*.dat`), by name.
pub fn nist_univariate() -> Result<Vec<(String, Vec<f64>)>> {
    let dir = crate::root().join("src/analyses/references/nist");
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .map_err(|error| format!("{}: {error}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "dat"))
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let lines: Vec<&str> = text.lines().collect();
            let data = lines.iter().find(|line| line.trim_start().starts_with("Data") && line.contains("lines")).ok_or("no data lines")?;
            let bounds: Vec<usize> = data.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
            let (first, last) = (bounds[0], bounds[1]);
            let values = lines[first - 1..last]
                .iter()
                .map(|line| line.trim().parse::<f64>().map_err(|error| error.to_string()))
                .collect::<Result<_>>()?;
            Ok((path.file_stem().and_then(|stem| stem.to_str()).unwrap_or_default().to_owned(), values))
        })
        .collect()
}

pub type Test = (&'static str, fn(&mut Referee) -> Result<()>);

fn tests() -> Vec<Test> {
    // The reference scripts first: the control charts' takes minutes.
    let mut tests = references::TESTS.to_vec();
    tests.extend_from_slice(descriptive::TESTS);
    tests.extend_from_slice(normality::TESTS);
    tests.extend_from_slice(means_tests::TESTS);
    tests.extend_from_slice(basic_tests::TESTS);
    tests.extend_from_slice(association::TESTS);
    tests.extend_from_slice(anova::TESTS);
    tests.extend_from_slice(anom::TESTS);
    tests.extend_from_slice(equal_variances::TESTS);
    tests.extend_from_slice(factor_plots::TESTS);
    tests.extend_from_slice(tables::TESTS);
    tests.extend_from_slice(nonparametrics::TESTS);
    tests.extend_from_slice(equivalence::TESTS);
    tests.extend_from_slice(power::TESTS);
    tests.extend_from_slice(design_power::TESTS);
    tests.extend_from_slice(sample_size::TESTS);
    tests.extend_from_slice(resampling::TESTS);
    tests.extend_from_slice(gage::TESTS);
    tests.extend_from_slice(gage_accuracy::TESTS);
    tests.extend_from_slice(attribute_gage::TESTS);
    tests.extend_from_slice(attribute_agreement::TESTS);
    tests.extend_from_slice(emp::TESTS);
    tests.extend_from_slice(regression::TESTS);
    tests.extend_from_slice(fit_regression::TESTS);
    tests.extend_from_slice(general_linear_model::TESTS);
    tests.extend_from_slice(optimizer::TESTS);
    tests.extend_from_slice(factorial::TESTS);
    tests.extend_from_slice(binary_factorial::TESTS);
    // P11: screening and split-plot designs.
    tests.extend_from_slice(designs::TESTS);
    tests.extend_from_slice(response_surface::TESTS);
    tests.extend_from_slice(mixture::TESTS);
    tests.extend_from_slice(taguchi::TESTS);
    tests.extend_from_slice(time_weighted::TESTS);
    tests.extend_from_slice(special_charts::TESTS);
    tests.extend_from_slice(rare_multivariate::TESTS);
    tests.extend_from_slice(best_subsets::TESTS);
    tests.extend_from_slice(glm::TESTS);
    tests.extend_from_slice(category_regression::TESTS);
    tests.extend_from_slice(dunnett::TESTS);
    tests.extend_from_slice(graphical_summary::TESTS);
    tests.extend_from_slice(graphs::TESTS);
    tests.extend_from_slice(spread_graphs::TESTS);
    tests.extend_from_slice(relation_graphs::TESTS);
    tests.extend_from_slice(surface_grid::TESTS);
    tests.extend_from_slice(advanced_graphs::TESTS);
    tests.extend_from_slice(advanced_plots::TESTS);
    tests.extend_from_slice(graph_builder::TESTS);
    tests.extend_from_slice(category_graphs::TESTS);
    tests.extend_from_slice(pareto::TESTS);
    tests.extend_from_slice(quality_tools::TESTS);
    tests.extend_from_slice(control_charts::TESTS);
    tests.extend_from_slice(capability::TESTS);
    tests.extend_from_slice(capability_more::TESTS);
    tests.extend_from_slice(tolerance_sampling::TESTS);
    tests.extend_from_slice(vda5_acceptance::TESTS);
    tests.extend_from_slice(multi_vari::TESTS);
    // P9: cluster observations and cluster variables.
    tests.extend_from_slice(cluster::TESTS);
    tests.extend_from_slice(agreement_tolerance::TESTS);
    tests.extend_from_slice(pre_control_oee::TESTS);
    tests.extend_from_slice(correlogram::TESTS);
    // P9: principal components and item analysis.
    tests.extend_from_slice(multivariate_pca_item::TESTS);
    // P11: MANOVA and the multivariate methods.
    tests.extend_from_slice(multi::TESTS);
    // P12: the decision tree.
    tests.extend_from_slice(decision_tree::TESTS);
    // P12: the random forest.
    tests.extend_from_slice(random_forest::TESTS);
    // P12: gradient boosting.
    tests.extend_from_slice(gradient_boosting::TESTS);
    // P12: model comparison.
    tests.extend_from_slice(model_comparison::TESTS);
    // P9: Winters' method.
    tests.extend_from_slice(winters::TESTS);
    // P11: the mixed effects model.
    tests.extend_from_slice(mixed_model::TESTS);
    tests.extend_from_slice(gage_expanded::TESTS);
    // P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
    tests.extend_from_slice(arima::TESTS);
    tests.extend_from_slice(dickey_fuller::TESTS);
    // P11: Cox regression and repairable systems.
    tests.extend_from_slice(cox::TESTS);
    tests.extend_from_slice(repairable::TESTS);
    // P11: the distribution analysis of life data.
    tests.extend_from_slice(life_distribution::TESTS);
    // P11: accelerated life testing, regression with life data and probit analysis.
    tests.extend_from_slice(life_stress::TESTS);
    // P11: test plans, warranty analysis and the stability study.
    tests.extend_from_slice(reliability_plans::TESTS);
    // P11: distribution identification, Johnson and automated capability.
    tests.extend_from_slice(fits::TESTS);
    tests.extend_from_slice(assistant::TESTS);
    tests.extend_from_slice(end_count::TESTS);
    tests.extend_from_slice(probability_plot::TESTS);
    tests.extend_from_slice(distribution_plot::TESTS);
    tests.extend_from_slice(examples::TESTS);
    // P5's dominant-cause tools.
    tests.extend_from_slice(dominant_cause::TESTS);
    // P9: trend analysis and decomposition.
    tests.extend_from_slice(time_series_trend::TESTS);
    // P9: moving average, single and double exponential smoothing.
    tests.extend_from_slice(smoothing::TESTS);
    // P11: nonlinear, orthogonal and partial least squares regression.
    tests.extend_from_slice(nonlinear::TESTS);
    tests.extend_from_slice(orthogonal::TESTS);
    tests.extend_from_slice(partial_least_squares::TESTS);
    tests
}

pub fn referee(args: &[String]) -> Result<()> {
    let chosen: Vec<Test> =
        tests().into_iter().filter(|(name, _)| args.is_empty() || args.iter().any(|arg| name.contains(arg.as_str()))).collect();
    if chosen.is_empty() {
        return Err("No referee test matches.".to_owned());
    }
    // Start one Python first, so a missing or wrong one says so once.
    drop(Python::start()?);
    let cores = std::thread::available_parallelism().map(usize::from).unwrap_or(4);
    let threads = std::env::var("STATLAB_REFEREE_THREADS").ok().and_then(|value| value.parse().ok()).unwrap_or(cores).max(1);
    let queue = Mutex::new(chosen.iter().rev().collect::<Vec<_>>());
    let failures = Mutex::new(Vec::new());
    let start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let mut referee = Referee { python: None };
                while let Some((name, test)) = queue.lock().map(|mut queue| queue.pop()).ok().flatten() {
                    let began = Instant::now();
                    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| test(&mut referee))).unwrap_or_else(|panic| {
                        Err(panic
                            .downcast_ref::<String>()
                            .cloned()
                            .or(panic.downcast_ref::<&str>().map(|text| (*text).to_owned()))
                            .unwrap_or_default())
                    });
                    let took = began.elapsed().as_millis();
                    match outcome {
                        Ok(()) => println!("ok {name} ({took} ms)"),
                        Err(error) => {
                            println!("FAILED {name} ({took} ms): {error}");
                            // A test that failed may have left its Python mid-answer.
                            referee.python = None;
                            if let Ok(mut failures) = failures.lock() {
                                failures.push(*name);
                            }
                        }
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap_or_default();
    println!("{} referee tests, {} failed, in {:.1} s.", chosen.len(), failures.len(), start.elapsed().as_secs_f64());
    if failures.is_empty() { Ok(()) } else { Err(format!("Failed: {}", failures.join(", "))) }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{agree, differences, shape_agree};

    #[test]
    fn numbers_agree_to_12_significant_digits() {
        assert!(agree(1.0, 1.0 + 1e-13, 12));
        assert!(!agree(1.0, 1.0 + 1e-11, 12));
        assert!(agree(0.0, 0.0, 12) && agree(-0.0, 0.0, 12));
        assert!(!agree(0.0, 1e-300, 12));
        assert!(!agree(f64::NAN, f64::NAN, 12));
    }

    #[test]
    fn differences_finds_every_kind() {
        let python = json!({ "a": [1, 2.0, null], "b": "x", "c": { "d": 3 }, "only": 1 });
        let rust = json!({ "a": [1.0, 2.0 + 1e-9, 0], "b": "y", "c": { "d": 3.0 }, "extra": true });
        let paths: Vec<String> = differences(&python, &rust, 12).into_iter().map(|d| d.path).collect();
        assert_eq!(paths, ["result.a[1]", "result.a[2]", "result.b", "result.extra", "result.only"]);
        assert_eq!(differences(&json!([1, 2]), &json!([1]), 12)[0].path, "result.length");
        assert!(differences(&json!({ "x": [1, { "y": null }] }), &json!({ "x": [1.0, { "y": null }] }), 12).is_empty());
    }

    #[test]
    fn skewness_and_kurtosis_agree_near_0() {
        let found = differences(
            &json!({ "X": { "Skewness": 1e-15, "Kurtosis": 2e-13, "Mean": 1e-15 } }),
            &json!({ "X": { "Skewness": -3e-15, "Kurtosis": 0, "Mean": -3e-15 } }),
            12,
        );
        let left: Vec<String> = shape_agree(found).into_iter().map(|d| d.path).collect();
        assert_eq!(left, ["result.X.Mean"]);
    }
}
