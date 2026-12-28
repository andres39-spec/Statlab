//! The Assistant's report cards (P10): the builder. A card runs commands StatLab already has on the
//! data behind a result, so its Python is theirs: each command's Show code becomes a function
//! (`shape(values)`, `chart(values)`, `power(sigma, …)`), and the card's own few lines
//! (`assistant_python.rs`) weigh their answers as `statlab-engine`'s `assistant.rs` does. The
//! engine's input holds the same commands with the same inputs. `assistant_card.rs` reads the
//! engine's answer into a result.

use std::collections::HashSet;

use serde_json::{Map, Value, json};
use statlab_data::json::{Js, from_serde, stringify, to_serde};
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Column, ColumnType, Value as Cell, Worksheet};

use super::analyses::build;
use super::assistant_python as python;
use super::basic_tests::label;
use super::descriptive::{data_decimals, variable_name};
use super::{Built, Natural, PythonScript, finite, json_text, py_bool, values_of};

/// One of the engine's commands as a card runs it: its place in the engine's input, and its
/// Python as a function.
struct Section {
    key: &'static str,
    command: String,
    input: Value,
    function: String,
    packages: Vec<&'static str>,
}

/// A card being built.
struct Builder<'a> {
    worksheet: &'a Worksheet,
    regional: Regional,
    natural: Natural<'a>,
    sections: Vec<Section>,
    samples: Option<Vec<Vec<f64>>>,
    options: Map<String, Value>,
    /// Python lines for what the checks need to know, besides the samples.
    known: Vec<String>,
    meta: Map<String, Value>,
}

/// A numeric column of its own small worksheet.
fn numeric(name: &str, values: &[f64]) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Numeric, values: values.iter().map(|x| Some(Cell::Number(*x))).collect() }
}

/// Values to build a command on whose data a check fills in later.
const PLACEHOLDER: [f64; 5] = [1.0, 2.0, 4.0, 3.0, 5.0];

/// Where the assignment `name = …` of a script's outermost level starts and ends, its brackets closed.
fn assignment(code: &str, name: &str) -> Option<(usize, usize)> {
    let lead = format!("{name} = ");
    let start = if code.starts_with(&lead) { 0 } else { code.find(&format!("\n{lead}"))? + 1 };
    let (mut depth, mut quote, mut escaped, mut comment) = (0i32, None, false, false);
    for (at, c) in code[start..].char_indices() {
        if comment {
            if c != '\n' {
                continue;
            }
            comment = false;
        }
        if let Some(q) = quote {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '#' => comment = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '\n' if depth <= 0 => return Some((start, start + at + 1)),
            _ => {}
        }
    }
    Some((start, code.len()))
}

/// A command's Show code as a function: its data and settings the variables it starts with, those in
/// `parameters` taken from the caller instead, each as an expression of the function's arguments,
/// and nothing printed or drawn.
fn function(name: &str, code: &str, parameters: &[(&str, &str)], arguments: &str) -> Result<String, String> {
    let mut code = code.to_owned();
    if let Some(end) = code.find("\ntry:\n    import matplotlib") {
        code.truncate(end + 1);
    }
    let mut given = String::new();
    for (variable, expression) in parameters {
        let (start, end) = assignment(&code, variable).ok_or_else(|| format!("The Python of {name} has no {variable}."))?;
        code.replace_range(start..end, "");
        if variable != expression {
            given.push_str(&format!("{variable} = {expression}\n"));
        }
    }
    let title = code.lines().next().and_then(|line| line.strip_prefix("# ")).and_then(|line| line.split(", as computed by").next());
    let title = title.unwrap_or(name).replace('"', "'");
    let body = code.lines().skip_while(|line| line.starts_with('#')).collect::<Vec<_>>().join("\n");
    let mut out = format!("def {name}({arguments}):\n    \"\"\"{title}, as its own Show code works it out.\"\"\"\n");
    out.push_str("    print = lambda *args, **kwargs: None  # only the result is wanted here\n");
    for line in format!("{given}{}\nreturn result", body.trim_matches('\n')).lines() {
        if line.trim().is_empty() {
            out.push('\n');
        } else {
            out.push_str(&format!("    {line}\n"));
        }
    }
    Ok(out)
}

/// A list of numbers in Python, wrapped to lines.
fn python_list(values: &[f64], indent: &str) -> String {
    let texts: Vec<String> = values.iter().map(|x| statlab_data::js::number_to_string(*x)).collect();
    let mut out = String::from("[\n");
    for line in texts.chunks(10) {
        out.push_str(&format!("{indent}    {},\n", line.join(", ")));
    }
    out.push_str(&format!("{indent}]"));
    out
}

/// A setting as Python writes it.
fn python_value(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Bool(b) => py_bool(*b).to_owned(),
        Value::String(text) => json_text(text),
        Value::Array(items) => format!("[{}]", items.iter().map(python_value).collect::<Vec<_>>().join(", ")),
        Value::Number(_) => value.as_f64().map_or_else(|| "None".to_owned(), statlab_data::js::number_to_string),
        Value::Object(_) => "None".to_owned(),
    }
}

impl<'a> Builder<'a> {
    /// Add a command on a worksheet, its settings as a recipe writes them.
    fn section(
        &mut self,
        key: &'static str,
        command: &str,
        worksheet: &Worksheet,
        settings: Value,
        parameters: &[(&str, &str)],
        arguments: &str,
    ) -> Result<(), String> {
        let step = json!({ "command": command, "settings": settings });
        let settings = match check_step(&from_serde(&step), worksheet) {
            StepCheck::Analysis { settings, .. } => to_serde(&settings),
            other => return Err(format!("The report card could not set up {command}: {other:?}")),
        };
        self.add(key, command, worksheet, &settings, parameters, arguments)
    }

    /// Add a command with settings already read.
    fn add(
        &mut self,
        key: &'static str,
        command: &str,
        worksheet: &Worksheet,
        settings: &Value,
        parameters: &[(&str, &str)],
        arguments: &str,
    ) -> Result<(), String> {
        let (built, command) = build(command, worksheet, settings, self.regional, self.natural)?;
        self.place(key, command, built.input, &built.script, parameters, arguments)
    }

    fn place(
        &mut self,
        key: &'static str,
        command: String,
        input: Value,
        script: &PythonScript,
        parameters: &[(&str, &str)],
        arguments: &str,
    ) -> Result<(), String> {
        // Whole numbers are written whole, as the app sends every command's input.
        let input = to_serde(&statlab_data::json::parse(&stringify(&from_serde(&input))).unwrap_or(Js::Null));
        let function = function(key, &script.code, parameters, arguments)?;
        self.sections.push(Section { key, command, input, function, packages: script.packages.clone() });
        Ok(())
    }

    /// What the checks need to know: for the engine under `key`, for the Python under `name`.
    fn option(&mut self, key: &str, name: &str, value: Value) {
        self.known.push(format!("{name} = {}", python_value(&value)));
        self.options.insert(key.to_owned(), value);
    }

    // ---- The commands the checks share ------------------------------------------------------

    fn shape(&mut self) -> Result<(), String> {
        let ws = Worksheet { columns: vec![numeric("values", &PLACEHOLDER)] };
        self.section("shape", "stat.basic.normality", &ws, json!({ "column": "values", "test": "ad" }), &[("values", "values")], "values")
    }

    fn outliers(&mut self) -> Result<(), String> {
        let ws = Worksheet { columns: vec![numeric("values", &PLACEHOLDER)] };
        let settings = json!({ "columns": ["values"], "method": "grubbs" });
        self.section("outliers", "stat.basic.outlier", &ws, settings, &[("columns", "columns")], "columns")
    }

    fn runs(&mut self) -> Result<(), String> {
        let ws = Worksheet { columns: vec![numeric("values", &PLACEHOLDER)] };
        self.section("runs", "stat.nonparametrics.runs", &ws, json!({ "columns": ["values"] }), &[("columns", "samples")], "samples")
    }

    fn memory(&mut self) -> Result<(), String> {
        let ws = Worksheet { columns: vec![numeric("values", &PLACEHOLDER)] };
        self.section(
            "memory",
            "stat.time-series.autocorrelation",
            &ws,
            json!({ "column": "values" }),
            &[("values", "values"), ("lags", "1")],
            "values",
        )?;
        if let Some(section) = self.sections.last_mut() {
            section.input["lags"] = json!(1);
        }
        Ok(())
    }

    /// The individuals chart of one sample at a time.
    fn individuals(&mut self) -> Result<(), String> {
        let ws = Worksheet { columns: vec![numeric("values", &PLACEHOLDER)] };
        let charts = r#"{"values": {"stages": [0], "values": values}}"#;
        let settings = json!({ "columns": ["values"] });
        self.section("chart", "stat.control-charts.individuals.i-mr", &ws, settings, &[("charts", charts)], "values")
    }

    /// The order checks: an individuals chart and a runs test of each sample.
    fn order(&mut self, in_order: bool) -> Result<(), String> {
        self.option("inOrder", "in_order", json!(in_order));
        if in_order {
            self.individuals()?;
            self.runs()?;
        }
        Ok(())
    }

    // ---- Areas --------------------------------------------------------------------------------

    /// Each sample's values with the worksheet row of each, from the levels an inner builder found:
    /// a column each, or one column told apart by another.
    fn rows_of(&self, columns: &[usize], values: Option<usize>, groups: Option<usize>, names: &[String]) -> Vec<Vec<usize>> {
        if let (Some(values), Some(groups)) = (values, groups) {
            let cells = values_of(self.worksheet, values);
            let labels = values_of(self.worksheet, groups);
            return names
                .iter()
                .map(|name| {
                    (0..cells.len())
                        .filter(|&row| finite(&cells[row]).is_some() && labels.get(row).and_then(label).as_ref() == Some(name))
                        .map(|row| row + 1)
                        .collect()
                })
                .collect();
        }
        columns
            .iter()
            .map(|&column| {
                let cells = values_of(self.worksheet, column);
                (0..cells.len()).filter(|&row| finite(&cells[row]).is_some()).map(|row| row + 1).collect()
            })
            .collect()
    }

    fn tests(&mut self, command: &str, s: &Value, difference: &Value, in_order: bool) -> Result<Vec<&'static str>, String> {
        if s.get("summary").is_some_and(|summary| !summary.is_null()) {
            return Err("The report card checks the values themselves, so it needs them in columns rather than summarized.".to_owned());
        }
        if s["columns"].as_array().is_some_and(|columns| columns.len() > 1)
            && !matches!(command, "stat.anova.one-way" | "stat.anova.equal-variances")
        {
            return Err("The report card checks one column at a time for this test.".to_owned());
        }
        let test = command.rsplit('.').next().unwrap_or_default().to_owned();
        self.add("analysis", command, self.worksheet, s, &[], "")?;
        let (built, _) = build(command, self.worksheet, s, self.regional, self.natural)?;
        let names: Vec<String> =
            built.meta["names"].as_array().into_iter().flatten().map(|name| name.as_str().unwrap_or_default().to_owned()).collect();
        self.meta.insert("names".to_owned(), json!(names));
        self.meta.insert("test".to_owned(), json!(test));
        self.option("test", "test", json!(test));
        let level = s["level"].as_f64().unwrap_or(0.95);
        // 1 − 0.95 is 0.050000000000000044: the level's own α, to 12 digits.
        let alpha = statlab_data::js::number(&statlab_data::js::to_precision(1.0 - level, 12));
        let alternative = s.get("alternative").cloned().unwrap_or(Value::Null);
        self.meta.insert("alternative".to_owned(), alternative.clone());
        self.option("alternative", "alternative", alternative.clone());
        self.option("alpha", "alpha", json!(alpha));
        self.option("hypothesized", "hypothesized", s.get("hypothesized").cloned().unwrap_or(json!(0)));
        self.option("difference", "difference", difference.clone());
        let column = |key: &str| s[key].as_f64().filter(|index| *index >= 0.0).map(|index| index as usize);
        let input = built.input;
        let present = |values: &Value| -> Vec<f64> { values.as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
        let means = matches!(test.as_str(), "one-t" | "two-t" | "paired-t" | "one-way");
        let spreads = matches!(test.as_str(), "one-variance" | "two-variances" | "equal-variances");
        if means || spreads {
            let columns: Vec<usize> =
                s["columns"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|index| index as usize).collect();
            let (samples, rows): (Vec<Vec<f64>>, Vec<Vec<usize>>) = match test.as_str() {
                "paired-t" => {
                    let (a, b) = (column("first").unwrap_or(0), column("second").unwrap_or(0));
                    let (first, second) = (values_of(self.worksheet, a), values_of(self.worksheet, b));
                    let pairs = first.iter().zip(second).enumerate();
                    let kept: Vec<(usize, f64)> = pairs.filter_map(|(row, (a, b))| Some((row + 1, less(finite(a)?, finite(b)?)))).collect();
                    (vec![kept.iter().map(|(_, d)| *d).collect()], vec![kept.iter().map(|(row, _)| *row).collect()])
                }
                "two-t" | "two-variances" => {
                    let samples = vec![present(&input["first"]["values"]), present(&input["second"]["values"])];
                    let columns: Vec<usize> = [column("first"), column("second")].into_iter().flatten().collect();
                    (samples, self.rows_of(&columns, column("samples"), column("groups"), &names))
                }
                "one-t" | "one-variance" => (vec![present(&input["samples"][0]["values"])], self.rows_of(&columns, None, None, &names)),
                _ => {
                    let samples = input["levels"].as_array().into_iter().flatten().map(present).collect();
                    let values = columns.first().copied();
                    (samples, self.rows_of(&columns, column("factor").and(values), column("factor"), &names))
                }
            };
            let matched = rows.len() == samples.len() && rows.iter().zip(&samples).all(|(rows, values)| rows.len() == values.len());
            self.meta.insert("rows".to_owned(), if matched { json!(rows) } else { Value::Null });
            let cells: Vec<CellValue> = samples.iter().flatten().map(|x| Some(Cell::Number(*x))).collect();
            self.meta.insert("decimals".to_owned(), json!(data_decimals(&cells)));
            self.samples = Some(samples);
            self.outliers()?;
            self.shape()?;
            self.order(in_order)?;
        }
        if means {
            let pooled = match test.as_str() {
                "two-t" => s["pooled"] == json!(true),
                "one-way" => s["equalVariances"] == json!(true),
                _ => false,
            };
            self.option("pooled", "pooled", json!(pooled));
            self.meta.insert("pooled".to_owned(), json!(pooled));
            if matches!(test.as_str(), "two-t" | "one-way") {
                let ws = Worksheet { columns: vec![numeric("a", &PLACEHOLDER), numeric("b", &PLACEHOLDER)] };
                let settings = json!({ "columns": ["a", "b"] });
                self.section(
                    "spread",
                    "stat.anova.equal-variances",
                    &ws,
                    settings,
                    &[("levels", "levels"), ("names", "[str(i) for i in range(len(levels))]")],
                    "levels",
                )?;
            }
            let mut settings = json!({ "sizes": [2], "differences": [1], "powers": [], "sigma": 1, "alpha": alpha });
            if test == "one-way" {
                settings["levels"] = json!(self.samples.as_ref().map_or(2, Vec::len));
            } else {
                settings["alternative"] = alternative;
            }
            let parameters = [("sizes", "sizes"), ("effects", "effects"), ("powers", "powers"), ("sigma", "sigma")];
            let empty = Worksheet { columns: Vec::new() };
            self.section("power", &format!("stat.power.{test}"), &empty, settings, &parameters, "sigma, sizes, effects, powers")?;
            return Ok(vec![python::TESTS, python::MEANS]);
        }
        if spreads {
            let normal = s.get("normal") == Some(&json!(true));
            self.option("normal", "normal_method", json!(normal));
            return Ok(vec![python::TESTS, python::SPREADS]);
        }
        Ok(match test.as_str() {
            "one-proportion" | "two-proportions" => {
                let single = test == "one-proportion";
                self.option("exact", "exact", json!(single && s["method"] == json!("exact")));
                let base = if single { "hypothesized" } else { "baseline" };
                let mut settings = json!({ "sizes": [2], "proportions": [0.5], "powers": [], "alternative": alternative, "alpha": alpha });
                settings[base] = json!(0.25);
                let parameters = [("sizes", "sizes"), ("effects", "effects"), ("powers", "powers"), (base, "hypothesized")];
                let empty = Worksheet { columns: Vec::new() };
                let arguments = "hypothesized, sizes, effects, powers";
                self.section("power", &format!("stat.power.{test}"), &empty, settings, &parameters, arguments)?;
                self.meta.insert("event".to_owned(), built.meta["event"].clone());
                vec![python::TESTS, python::SHARES]
            }
            "one-poisson" | "two-poisson" => vec![python::TESTS, python::RATES],
            _ => vec![python::TABLE],
        })
    }

    fn capability(&mut self, command: &str, s: &Value, in_order: bool) -> Result<Vec<&'static str>, String> {
        let kind = command.rsplit('.').next().unwrap_or_default();
        self.add("analysis", command, self.worksheet, s, &[], "")?;
        let (built, _) = build(command, self.worksheet, s, self.regional, self.natural)?;
        self.meta.insert("name".to_owned(), built.meta["name"].clone());
        self.meta.insert("decimals".to_owned(), built.meta["decimals"].clone());
        self.option("inOrder", "in_order", json!(in_order));
        if matches!(kind, "binomial" | "poisson") {
            return Ok(vec![python::RATE_CAPABILITY]);
        }
        let normal = kind == "normal";
        let numbers = |values: &Value| -> Vec<f64> { values.as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
        let subgroups: Vec<Vec<f64>> = built.input["subgroups"].as_array().into_iter().flatten().map(numbers).collect();
        let grouped = normal && subgroups.iter().any(|subgroup| subgroup.len() > 1);
        let values: Vec<f64> = if normal { subgroups.concat() } else { numbers(&built.input["values"]) };
        if values.is_empty() {
            return Err("The report card needs at least one value.".to_owned());
        }
        self.option("normal", "normal", json!(normal));
        self.option("subgroups", "subgroups", if grouped { json!(subgroups.len()) } else { Value::Null });
        for key in ["lsl", "usl", "target"] {
            self.option(key, key, s.get(key).cloned().unwrap_or(Value::Null));
        }
        let ws = subgrouped(if grouped { &subgroups } else { &[] }, &values);
        if normal {
            let largest = subgroups.iter().map(Vec::len).max().unwrap_or(1);
            let chart = match (grouped, largest <= 8) {
                (false, _) => "stat.control-charts.individuals.i-mr",
                (true, true) => "stat.control-charts.subgroups.xbar-r",
                (true, false) => "stat.control-charts.subgroups.xbar-s",
            };
            self.section("chart", chart, &ws, subgrouped_settings(grouped), &[], "")?;
            self.shape()?;
        } else {
            self.runs()?;
        }
        self.section("resolution", "stat.quality.chunky-data", &ws, subgrouped_settings(grouped), &[], "")?;
        self.samples = Some(vec![values]);
        Ok(vec![python::CAPABILITY])
    }

    fn control_charts(&mut self, command: &str, s: &Value) -> Result<Vec<&'static str>, String> {
        let kind = command.rsplit('.').next().unwrap_or_default().to_owned();
        let one = "The report card checks one column at a time for a control chart.";
        let (built, _) = build(command, self.worksheet, s, self.regional, self.natural)?;
        let charts = built.input["charts"].as_array().cloned().unwrap_or_default();
        if charts.len() > 1 {
            return Err(one.to_owned());
        }
        self.add("analysis", command, self.worksheet, s, &[], "")?;
        let chart = charts.first().cloned().unwrap_or(Value::Null);
        let name = built.meta["charts"][0]["name"].as_str().or_else(|| built.meta["name"].as_str());
        self.meta.insert("name".to_owned(), json!(name));
        self.meta.insert("kind".to_owned(), json!(kind));
        self.option("kind", "kind", json!(kind));
        let numbers = |values: &Value| -> Vec<f64> { values.as_array().into_iter().flatten().filter_map(Value::as_f64).collect() };
        let some = |values: &[f64]| if values.is_empty() { Err("The report card needs at least one value.".to_owned()) } else { Ok(()) };
        match kind.as_str() {
            "i-mr" => {
                let values = numbers(&chart["values"]);
                some(&values)?;
                let ws = subgrouped(&[], &values);
                self.shape()?;
                self.section("resolution", "stat.quality.chunky-data", &ws, subgrouped_settings(false), &[], "")?;
                self.memory()?;
                self.samples = Some(vec![values]);
                Ok(vec![python::INDIVIDUALS])
            }
            "xbar-r" | "xbar-s" => {
                let subgroups: Vec<Vec<f64>> = chart["subgroups"].as_array().into_iter().flatten().map(numbers).collect();
                let subgroups: Vec<Vec<f64>> = subgroups.into_iter().filter(|subgroup| !subgroup.is_empty()).collect();
                let values = subgroups.concat();
                some(&values)?;
                let ws = subgrouped(&subgroups, &values);
                let mut settings = subgrouped_settings(true);
                self.section("resolution", "stat.quality.chunky-data", &ws, settings.clone(), &[], "")?;
                settings["within"] = json!(if kind == "xbar-r" { "r" } else { "s" });
                self.section("between", "stat.control-charts.subgroups.i-mr-r-s", &ws, settings, &[], "")?;
                self.memory()?;
                Ok(vec![python::SUBGROUPS])
            }
            "g" => Ok(vec![python::COUNTS]),
            _ => {
                // The counts and their sample sizes, a sample a row; a C chart's areas of opportunity are all one.
                let source = if chart.is_null() { &built.input } else { &chart };
                let counts = source["counts"].as_array().cloned().unwrap_or_default();
                let sizes = source["sizes"].as_array().cloned().unwrap_or_default();
                let mut kept: (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
                for (i, count) in counts.iter().enumerate() {
                    let size = if sizes.is_empty() { Some(1.0) } else { sizes.get(i).and_then(Value::as_f64) };
                    if let (Some(count), Some(size)) = (count.as_f64(), size) {
                        kept.0.push(count);
                        kept.1.push(size);
                    }
                }
                some(&kept.0)?;
                self.option("events", "events", json!(kept.0.iter().sum::<f64>()));
                self.option("samples", "counted", json!(kept.0.len()));
                if !kind.starts_with("laney") {
                    let ws = Worksheet { columns: vec![numeric("counts", &kept.0), numeric("sizes", &kept.1)] };
                    let laney = if matches!(kind.as_str(), "p" | "np") { "laney-p" } else { "laney-u" };
                    let settings = json!({ "columns": ["counts"], "subgroup": { "kind": "column", "column": "sizes" } });
                    self.section("scatter", &format!("stat.control-charts.attributes.{laney}"), &ws, settings, &[], "")?;
                }
                Ok(vec![python::COUNTS])
            }
        }
    }

    fn msa(&mut self, command: &str, s: &Value) -> Result<Vec<&'static str>, String> {
        let kind = command.rsplit('.').next().unwrap_or_default().to_owned();
        self.meta.insert("kind".to_owned(), json!(kind));
        let column = |key: &str| s[key].as_f64().filter(|index| *index >= 0.0).map(|index| index as usize);
        let limits = s.get("upper").and_then(Value::as_f64).zip(s.get("lower").and_then(Value::as_f64));
        let tolerance = s.get("tolerance").and_then(Value::as_f64).or(limits.map(|(upper, lower)| less(upper, lower)));
        if kind == "attribute-agreement" {
            self.add("analysis", command, self.worksheet, s, &[], "")?;
            let ratings = &self.sections[0].input["ratings"];
            let mut counts = std::collections::BTreeMap::new();
            for rating in ratings.as_array().into_iter().flatten().flat_map(Value::as_array).flatten().flat_map(Value::as_array).flatten() {
                *counts.entry(rating.as_u64().unwrap_or(0)).or_insert(0usize) += 1;
            }
            let total: usize = counts.values().sum();
            let categories = self.sections[0].input["categories"].as_u64().unwrap_or(0) as usize;
            let rarest = if counts.len() < categories { 0 } else { counts.values().copied().min().unwrap_or(0) };
            self.option("rarest", "rarest", json!(rarest as f64 / total.max(1) as f64));
            self.option("standard", "standard", json!(column("standard").is_some()));
            return Ok(vec![python::AGREEMENT]);
        }
        let readings = column("column").unwrap_or(0);
        self.meta.insert("name".to_owned(), json!(variable_name(self.worksheet, readings)));
        self.meta.insert("decimals".to_owned(), json!(data_decimals(values_of(self.worksheet, readings))));
        if kind == "linearity-bias" {
            self.add("analysis", command, self.worksheet, s, &[], "")?;
            return Ok(vec![python::LINEARITY]);
        }
        let values: Vec<f64> = values_of(self.worksheet, readings).iter().filter_map(finite).collect();
        if values.is_empty() {
            return Err("The report card needs at least one value.".to_owned());
        }
        let ws = subgrouped(&[], &values);
        self.section("resolution", "stat.quality.chunky-data", &ws, subgrouped_settings(false), &[], "")?;
        self.option("tolerance", "tolerance", json!(tolerance));
        if kind == "type-1" {
            self.add("analysis", command, self.worksheet, s, &[], "")?;
            self.option("resolution", "known_step", s.get("resolution").cloned().unwrap_or(Value::Null));
            let cells = values_of(self.worksheet, readings);
            let rows: Vec<usize> = (0..cells.len()).filter(|&row| finite(&cells[row]).is_some()).map(|row| row + 1).collect();
            self.meta.insert("rows".to_owned(), json!([rows]));
            self.meta.insert("names".to_owned(), json!([variable_name(self.worksheet, readings)]));
            self.samples = Some(vec![values]);
            self.outliers()?;
            self.order(true)?;
            return Ok(vec![python::STEP, python::TYPE_ONE]);
        }
        // Crossed or nested: a nested study's parts belong to one operator each, so a part number two
        // operators both used names two parts.
        let (part, operator) = (column("part").unwrap_or(0), column("operator"));
        let nested = kind == "nested";
        let mut study = self.worksheet.clone();
        if let (true, Some(operator)) = (nested, operator) {
            let labels: Vec<CellValue> = values_of(self.worksheet, part)
                .iter()
                .enumerate()
                .map(|(row, cell)| {
                    let by = values_of(self.worksheet, operator).get(row).and_then(label)?;
                    Some(Cell::Text(format!("{by} · {}", label(cell)?)))
                })
                .collect();
            study.columns[part] = Column { name: study.columns[part].name.clone(), kind: ColumnType::Text, values: labels };
        }
        let settings = json!({ "part": part, "operator": operator.map_or(-1, |index| index as i64), "column": readings });
        self.add("run", "stat.quality.gage.run-chart", &study, &settings, &[], "")?;
        let cells = self.sections.last().map(|section| section.input["cells"].clone()).unwrap_or(Value::Null);
        let counts: Vec<usize> =
            cells.as_array().into_iter().flatten().flat_map(Value::as_array).flatten().filter_map(Value::as_array).map(Vec::len).collect();
        let counts: Vec<usize> = counts.into_iter().filter(|count| !nested || *count > 0).collect();
        self.option("fewest", "fewest", json!(counts.iter().min().copied().unwrap_or(0)));
        self.option("most", "most", json!(counts.iter().max().copied().unwrap_or(0)));
        self.section("readings", "stat.basic.descriptive", &ws, json!({ "columns": ["values"] }), &[], "")?;
        // The study itself says whether it takes the process's known spread, which it does when that
        // is at least the gauge's own; a study it would refuse has another check to stop it.
        let sound = counts.len() > 1 && counts[0] > 1 && counts.iter().all(|count| *count == counts[0]);
        let known = sound && s.get("historical").is_some_and(Value::is_number);
        if known {
            self.add("study", command, self.worksheet, s, &[], "")?;
        }
        self.option("known", "known", json!(known));
        Ok(vec![python::STEP, python::GAGE])
    }

    fn regression(&mut self, command: &str, s: &Value, in_order: bool) -> Result<Vec<&'static str>, String> {
        let kind = command.rsplit('.').next().unwrap_or_default().to_owned();
        self.add("analysis", command, self.worksheet, s, &[], "")?;
        let (built, _) = build(command, self.worksheet, s, self.regional, self.natural)?;
        let line = kind == "fitted-line";
        let least_squares = line || kind == "fit";
        self.meta.insert("kind".to_owned(), json!(kind));
        self.meta.insert("rows".to_owned(), json!([built.input["rows"]]));
        self.meta.insert("decimals".to_owned(), built.meta["decimals"].clone());
        let names = if line { json!([built.meta["predictor"]]) } else { built.meta["continuous"].clone() };
        self.meta.insert("predictors".to_owned(), names);
        self.option("leastSquares", "least_squares", json!(least_squares));
        self.option("line", "line", json!(line));
        self.option("inOrder", "in_order", json!(in_order));
        let count = |key: &str| built.input[key].as_array().map_or(0, Vec::len);
        self.option("continuous", "continuous", json!(count("continuous")));
        self.option("categorical", "categorical", json!(count("categorical")));
        let plain = |settings: &mut Value| {
            for (key, value) in [("residuals", json!(false)), ("predict", json!(false))] {
                settings[key] = value;
            }
            if kind == "fit" {
                settings["selection"] = json!("none");
                settings["alphaEnter"] = Value::Null;
                settings["alphaRemove"] = Value::Null;
            }
        };
        // The squares of the predictors with three settings or more, after the model's own terms.
        let squares: Vec<usize> = if kind == "fit" {
            let continuous = built.input["continuous"].as_array().cloned().unwrap_or_default();
            let settings = |values: &Value| {
                values.as_array().into_iter().flatten().filter_map(Value::as_f64).map(f64::to_bits).collect::<HashSet<_>>().len()
            };
            (0..continuous.len()).filter(|&k| settings(&continuous[k]) >= 3).collect()
        } else {
            Vec::new()
        };
        let curved = s["model"] != json!("linear") && (line || s["model"] == json!("quadratic"));
        self.option("curved", "curved", json!(curved));
        if least_squares && !curved {
            if line {
                let mut quadratic = s.clone();
                quadratic["model"] = json!("quadratic");
                quadratic["predict"] = json!([]);
                self.add("curvature", command, self.worksheet, &quadratic, &[], "")?;
            } else {
                let mut settings = s.clone();
                plain(&mut settings);
                let (built, id) = build(command, self.worksheet, &settings, self.regional, self.natural)?;
                let mut input = built.input;
                let mut terms = input["terms"].as_array().cloned().unwrap_or_default();
                self.option("firstSquare", "first_square", json!(terms.len()));
                self.option("squares", "squares", json!(squares));
                terms.extend(squares.iter().map(|k| json!([k, k])));
                let written = python_value(&json!(terms));
                input["terms"] = json!(terms);
                self.place("curvature", id, input, &built.script, &[("terms", &written)], "")?;
            }
        } else if !line {
            self.option("firstSquare", "first_square", json!(0));
            self.option("squares", "squares", json!([]));
        }
        if !line {
            let chosen = s.get("selection").is_some_and(|selection| selection != &json!("none"));
            let separate = s["model"] != json!("linear") || chosen;
            self.option("separateMain", "separate_main", json!(separate));
            if separate {
                let mut settings = s.clone();
                plain(&mut settings);
                settings["model"] = json!("linear");
                self.add("main", command, self.worksheet, &settings, &[], "")?;
            }
        }
        if least_squares {
            let ws = Worksheet { columns: vec![numeric("a", &PLACEHOLDER), numeric("b", &PLACEHOLDER)] };
            let settings = json!({ "columns": ["a", "b"], "method": "spearman" });
            self.section("fan", "stat.basic.correlation", &ws, settings, &[("columns", "columns")], "columns")?;
            if in_order {
                self.memory()?;
            }
        }
        Ok(vec![python::REGRESSION])
    }

    fn doe(&mut self, command: &str, s: &Value, difference: &Value) -> Result<Vec<&'static str>, String> {
        let factorial = command == "stat.doe.factorial.analyze";
        self.add("analysis", command, self.worksheet, s, &[], "")?;
        let (built, _) = build(command, self.worksheet, s, self.regional, self.natural)?;
        self.meta.insert("rows".to_owned(), json!([built.input["rows"]]));
        self.meta.insert("decimals".to_owned(), built.meta["decimals"].clone());
        let names: Vec<Value> = built.meta["factors"].as_array().into_iter().flatten().map(|factor| factor["name"].clone()).collect();
        self.meta.insert("predictors".to_owned(), json!(names));
        self.option("factorial", "factorial", json!(factorial));
        self.option("difference", "difference", difference.clone());
        self.option("terms", "terms", built.input["terms"].clone());
        // Runs at the same settings in the same block as an earlier one.
        let runs = built.input["y"].as_array().map_or(0, Vec::len);
        let mut seen = HashSet::new();
        let repeats = (0..runs)
            .filter(|&run| {
                let mut key: Vec<u64> = built.input["factors"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|factor| (factor[run].as_f64().unwrap_or(0.0) + 0.0).to_bits())
                    .collect();
                key.push(built.input["blocks"][run].as_u64().unwrap_or(0));
                !seen.insert(key)
            })
            .count();
        self.option("repeats", "repeats", json!(repeats));
        if factorial {
            let (mut lows, mut highs) = (Vec::new(), Vec::new());
            for coded in built.input["factors"].as_array().into_iter().flatten() {
                let side = |low: bool| {
                    let codes = coded.as_array().into_iter().flatten().filter_map(Value::as_f64);
                    codes.filter(|code| if low { *code < 0.0 } else { *code > 0.0 }).count()
                };
                lows.push(side(true));
                highs.push(side(false));
            }
            self.option("lows", "lows", json!(lows));
            self.option("highs", "highs", json!(highs));
            let settings =
                json!({ "factors": 2, "corners": 4, "order": 1, "replicates": [1], "effects": [1], "sigma": 1, "alpha": s["alpha"] });
            let parameters = [("corners", "corners"), ("terms", "terms"), ("sigma", "sigma"), ("effects", "effects")];
            let empty = Worksheet { columns: Vec::new() };
            self.section("power", "stat.power.factorial", &empty, settings, &parameters, "corners, terms, sigma, effects")?;
        }
        Ok(vec![python::DOE])
    }

    fn graphs(&mut self, command: &str, s: &Value) -> Result<Vec<&'static str>, String> {
        // The data must be what the graph takes, by its own builder.
        build(command, self.worksheet, s, self.regional, self.natural)?;
        let indices = |key: &str| -> Vec<usize> {
            s[key].as_array().into_iter().flatten().filter_map(Value::as_u64).map(|index| index as usize).collect()
        };
        let ws = self.worksheet;
        let mut samples: Vec<Vec<f64>> = Vec::new();
        let (mut rows, mut missing, mut repeated) = (0usize, 0usize, 0usize);
        let repeats = |points: &[(u64, u64)]| {
            let mut seen = HashSet::new();
            points.iter().filter(|point| !seen.insert(**point)).count()
        };
        if command == "graph.scatterplot" {
            let xs = values_of(ws, s["x"].as_u64().unwrap_or(0) as usize);
            for y in indices("ys") {
                let ys = values_of(ws, y);
                let n = xs.len().max(ys.len());
                let point = |row: usize| Some((xs.get(row).and_then(finite)?, ys.get(row).and_then(finite)?));
                let points: Vec<(f64, f64)> = (0..n).filter_map(point).collect();
                rows += n;
                missing += n - points.len();
                repeated = repeated.max(repeats(&points.iter().map(|(x, y)| (x.to_bits(), y.to_bits())).collect::<Vec<_>>()));
                samples.push(points.into_iter().map(|(_, y)| y).collect());
            }
        } else {
            let group = s.get("groups").or_else(|| s.get("group")).and_then(Value::as_f64).filter(|index| *index >= 0.0);
            let group = if command == "graph.matrix" { None } else { group };
            for index in indices("columns") {
                let cells = values_of(ws, index);
                rows += cells.len();
                missing += cells.iter().filter(|cell| finite(cell).is_none()).count();
                let mut groups: Vec<(Option<String>, Vec<f64>)> = Vec::new();
                for (row, cell) in cells.iter().enumerate() {
                    let Some(x) = finite(cell) else { continue };
                    let name = group.and_then(|g| values_of(ws, g as usize).get(row).and_then(label));
                    match groups.iter_mut().find(|(known, _)| *known == name) {
                        Some((_, values)) => values.push(x),
                        None => groups.push((name, vec![x])),
                    }
                }
                for (_, values) in &groups {
                    if command != "graph.time-series" {
                        repeated = repeated.max(repeats(&values.iter().map(|x| (x.to_bits(), 0)).collect::<Vec<_>>()));
                    }
                }
                samples.extend(groups.into_iter().map(|(_, values)| values));
            }
        }
        if samples.is_empty() {
            return Err("The report card needs at least one value.".to_owned());
        }
        self.samples = Some(samples);
        self.option("rows", "rows", json!(rows));
        self.option("missing", "missing", json!(missing));
        self.option("repeated", "repeated", json!(repeated));
        Ok(vec![python::GRAPHS])
    }
}

/// a − b as the two are written, in decimal, so 25.3 − 25.1 is 0.2.
fn less(a: f64, b: f64) -> f64 {
    let decimals = data_decimals(&[Some(Cell::Number(a)), Some(Cell::Number(b))]);
    if decimals < 15 && (a - b).abs() < 1e15 { statlab_data::js::number(&statlab_data::js::to_fixed(a - b, decimals)) } else { a - b }
}

/// Values in one column and, where there are subgroups, each one's number in another.
fn subgrouped(subgroups: &[Vec<f64>], values: &[f64]) -> Worksheet {
    let mut columns = vec![numeric("values", values)];
    if !subgroups.is_empty() {
        let numbers: Vec<f64> = subgroups.iter().enumerate().flat_map(|(i, subgroup)| vec![(i + 1) as f64; subgroup.len()]).collect();
        columns.push(numeric("subgroup", &numbers));
    }
    Worksheet { columns }
}

fn subgrouped_settings(grouped: bool) -> Value {
    if grouped {
        json!({ "columns": ["values"], "subgroup": { "kind": "column", "column": "subgroup" } })
    } else {
        json!({ "columns": ["values"] })
    }
}

/// A report card: its Python, what its result is read with, and the engine's input.
pub fn assistant_script(area: &str, worksheet: &Worksheet, s: &Value, regional: Regional, natural: Natural) -> Result<Built, String> {
    let command = s["analysis"]["command"].as_str().ok_or("The report card needs the analysis it checks.")?;
    let settings = &s["analysis"]["settings"];
    let difference = s.get("difference").cloned().unwrap_or(Value::Null);
    let in_order = s.get("inOrder") == Some(&json!(true));
    let mut card = Builder {
        worksheet,
        regional,
        natural,
        sections: Vec::new(),
        samples: None,
        options: Map::new(),
        known: Vec::new(),
        meta: Map::new(),
    };
    card.known.push(format!("command = {}", json_text(command)));
    let parts = match area {
        "assistant.tests" => card.tests(command, settings, &difference, in_order)?,
        "assistant.capability" => card.capability(command, settings, in_order)?,
        "assistant.control-charts" => card.control_charts(command, settings)?,
        "assistant.msa" => card.msa(command, settings)?,
        "assistant.regression" => card.regression(command, settings, in_order)?,
        "assistant.doe" => card.doe(command, settings, &difference)?,
        "assistant.graphs" => card.graphs(command, settings)?,
        _ => return Err(format!("Unknown analysis: {area}")),
    };
    card.meta.insert("command".to_owned(), json!(command));
    if !card.meta.contains_key("decimals") {
        card.meta.insert("decimals".to_owned(), json!(2));
    }
    let mut packages: Vec<&'static str> = Vec::new();
    for package in card.sections.iter().flat_map(|section| section.packages.iter().copied()) {
        if !packages.contains(&package) {
            packages.push(package);
        }
    }
    let mut code = String::from(
        "# Report card, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy: each function below is the Show code of the\n# command it names, and the lines after them weigh what they find.\nimport math\n",
    );
    if parts.iter().any(|part| *part == python::REGRESSION || *part == python::DOE) {
        code.push_str("\nfrom scipy import special, stats\n");
    }
    for section in &card.sections {
        code.push_str(&format!("\n\n{}", section.function));
    }
    code.push_str(&format!("\n\n{}\n", python::HELPERS.trim_matches('\n')));
    code.push_str("\n\n# What the checks need to know of the analysis and its data.\n");
    code.push_str(&card.known.join("\n"));
    code.push('\n');
    if let Some(samples) = &card.samples {
        let lists: Vec<String> = samples.iter().map(|values| format!("    {},\n", python_list(values, "    "))).collect();
        code.push_str(&format!("samples = [\n{}]\n", lists.concat()));
    }
    for part in &parts {
        code.push_str(part);
    }
    code.push_str(python::RESULT);
    let sections: Map<String, Value> = card
        .sections
        .iter()
        .map(|section| (section.key.to_owned(), json!({ "command": section.command, "input": section.input })))
        .collect();
    let input = json!({
        "command": command,
        "options": card.options,
        "samples": card.samples.unwrap_or_default(),
        "sections": sections,
    });
    Ok(Built { script: PythonScript { code, packages }, meta: Value::Object(card.meta), input })
}
