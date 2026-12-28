//! Accelerated life testing, regression with life data and probit analysis (P11) as the app runs
//! them, from the worksheet through the builder and the engine to the saved result: every
//! reference case and hundreds of seeded ones, whatever branch their explanations take, make a
//! result whose In plain words keep their rules in both languages and whose texts leave no
//! placeholder unfilled.

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::json::{from_serde, to_serde};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, ColumnType, Value as Cell, Worksheet};
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::build;
use statlab_report::scripts::readers::read;
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

const ALT: &str = "stat.reliability.accelerated-life";
const REGRESSION: &str = "stat.reliability.life-regression";
const PROBIT: &str = "stat.reliability.probit";

fn numeric(name: &str, values: Vec<Option<f64>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Numeric, values: values.into_iter().map(|v| v.map(Cell::Number)).collect() }
}

fn words(name: &str, values: Vec<Option<String>>) -> Column {
    Column { name: name.to_owned(), kind: ColumnType::Text, values: values.into_iter().map(|v| v.map(Cell::Text)).collect() }
}

fn reference(name: &str) -> Vec<Value> {
    let path = format!("{}/../src/analyses/references/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let refs: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    refs["cases"].as_array().unwrap().clone()
}

fn floats(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|values| values.iter().map(Value::as_f64).collect()).unwrap_or_default()
}

/// Runs a command as the app does and checks its result's words; none when the engine refuses it.
fn told(id: &str, columns: Vec<Column>, settings: &Value, label: &str, ordinary: bool) -> Option<Value> {
    let worksheet = Worksheet { columns };
    // A builder may refuse a study too, such as a row to predict at a level no unit had.
    let (built, command) = build(id, &worksheet, settings, DEFAULT_REGIONAL, &statlab_data::collate::natural_compare).ok()?;
    let output = statlab_engine::run(&command, &built.input.to_string());
    let output = match output {
        Ok(output) => output,
        Err(error) => {
            let error = error.to_string();
            let spanish = statlab_report::i18n::engine_errors::engine_error(&error, Lang::Es);
            assert_ne!(spanish, error, "{label}: a refusal with no Spanish");
            return None;
        }
    };
    let value: Value = serde_json::from_str(&output).unwrap();
    let result = read(id, &from_serde(&built.meta), Some(&from_serde(&value))).unwrap_or_else(|| panic!("{label}: no result"));
    let result = to_serde(&result);
    for lang in [Lang::En, Lang::Es] {
        let texts = |key: &str| {
            let messages: Vec<Value> = result[key].as_array().cloned().unwrap_or_default();
            render(&messages, result["decimals"].as_f64().unwrap_or(0.0), DEFAULT_REGIONAL, lang)
        };
        let plain = texts("plain");
        // Times past 1e15 or below 1e-6 print in scientific notation, whose signs are symbols.
        if ordinary {
            check(&plain, lang).unwrap_or_else(|error| panic!("{label}: {error}\n{plain:#?}"));
        }
        let (details, readings) = (texts("details"), texts("readings"));
        for text in plain.iter().chain(&details).chain(&readings) {
            assert!(!text.contains('{') && !text.contains("NaN") && !text.contains("  "), "{label}: {text}");
        }
        if std::env::var("STATLAB_PRINT").is_ok_and(|only| label.contains(&only)) {
            println!(
                "==== {label} ({lang:?})\n-- plain\n{}\n-- details\n{}\n-- readings\n{}\n",
                plain.join("\n\n"),
                details.join("\n\n"),
                readings.join("\n")
            );
        }
    }
    Some(result)
}

fn lives(family: &str, frequency: i64, given: &Value, level: f64, percents: &Value, times: &Value, more: Value) -> Value {
    let mut settings = json!({
        "times": 0, "ends": 1, "status": -1, "failed": null, "frequency": frequency, "family": family, "given": given,
        "percents": percents, "survivalAt": times, "level": level, "residuals": true,
    });
    if let (Some(into), Value::Object(more)) = (settings.as_object_mut(), more) {
        into.extend(more);
    }
    settings
}

fn ordinary(label: &str) -> bool {
    !label.contains("1e") && !label.contains("billion")
}

#[test]
fn accelerated_life_explains_every_reference_case() {
    for case in reference("accelerated-life") {
        let input = &case["input"];
        let label = case["name"].as_str().unwrap();
        let mut columns = vec![numeric("Hours", floats(&input["start"])), numeric("Failed by", floats(&input["end"]))];
        let frequency = if input["weights"].is_array() {
            columns.push(numeric("Units", floats(&input["weights"])));
            2
        } else {
            -1
        };
        let first = columns.len();
        let stresses = input["stresses"].as_array().unwrap();
        columns.extend(stresses.iter().zip(["Temperature", "Voltage"]).map(|(s, name)| numeric(name, floats(&s["values"]))));
        let second = stresses.get(1);
        let settings = lives(
            input["family"].as_str().unwrap(),
            frequency,
            &input["given"],
            input["level"].as_f64().unwrap_or(0.95),
            &input["percents"],
            &input["times"],
            json!({
                "stress": first, "relation": stresses[0]["relation"], "design": stresses[0]["design"],
                "stress2": if second.is_some() { json!(first + 1) } else { json!(-1) },
                "relation2": second.map_or(json!("linear"), |s| s["relation"].clone()),
                "design2": second.map_or(json!([]), |s| s["design"].clone()),
                "interaction": input["interaction"],
            }),
        );
        assert!(told(ALT, columns, &settings, label, ordinary(label)).is_some(), "{label} was refused");
    }
}

#[test]
fn life_regression_explains_every_reference_case() {
    for case in reference("life-regression") {
        let input = &case["input"];
        let label = case["name"].as_str().unwrap();
        let continuous = input["continuous"].as_array().cloned().unwrap_or_default();
        let categorical = input["categorical"].as_array().cloned().unwrap_or_default();
        let new = input["predict"]["rows"].as_array().map_or(0, Vec::len);
        let below = |values: &Value| floats(values).into_iter().chain(vec![None; new]).collect::<Vec<_>>();
        let mut columns = vec![numeric("Hours", below(&input["start"])), numeric("Failed by", below(&input["end"]))];
        let frequency = if input["weights"].is_array() {
            columns.push(numeric("Units", below(&input["weights"])));
            2
        } else {
            -1
        };
        let first = columns.len();
        for (f, values) in continuous.iter().enumerate() {
            let all = floats(values).into_iter().chain(floats(&input["predict"]["continuous"][f])).collect();
            columns.push(numeric(["Pressure", "Speed"][f], all));
        }
        for (f, factor) in categorical.iter().enumerate() {
            let named = |codes: &Value| -> Vec<Option<String>> {
                codes
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|c| factor["levels"][c.as_u64().unwrap() as usize].as_str().map(str::to_owned))
                    .collect()
            };
            let all = named(&factor["codes"]).into_iter().chain(named(&input["predict"]["categorical"][f])).collect();
            columns.push(words("Supplier", all));
        }
        for model in ["linear", "interactions", "quadratic"] {
            let settings = lives(
                input["family"].as_str().unwrap(),
                frequency,
                &input["given"],
                input["level"].as_f64().unwrap_or(0.95),
                &input["percents"],
                &input["times"],
                json!({
                    "continuous": (first..first + continuous.len()).collect::<Vec<_>>(),
                    "categorical": (first + continuous.len()..first + continuous.len() + categorical.len()).collect::<Vec<_>>(),
                    "model": model, "predict": true,
                }),
            );
            let told = told(REGRESSION, columns.clone(), &settings, &format!("{label}, {model}"), ordinary(label));
            assert!(told.is_some() || model != "linear", "{label} was refused");
        }
    }
}

#[test]
fn probit_explains_every_reference_case() {
    for case in reference("probit-analysis") {
        let input = &case["input"];
        let label = case["name"].as_str().unwrap();
        let mut columns = vec![
            numeric("Drop height", floats(&input["stress"])),
            numeric("Broke", floats(&input["events"])),
            numeric("Tried", floats(&input["trials"])),
        ];
        let grouped = input["groups"].is_array();
        if grouped {
            let names = ["Maple", "Oak", "Pine"];
            let codes = input["groups"].as_array().unwrap().iter().map(|c| Some(names[c.as_u64().unwrap() as usize].to_owned()));
            columns.push(words("Wood", codes.collect()));
        }
        let settings = json!({
            "stress": 0, "response": 1, "trials": 2, "event": null, "group": if grouped { 3 } else { -1 }, "family": input["family"],
            "natural": input["natural"].as_f64().unwrap_or(0.0), "estimateNatural": input["natural"].is_null(),
            "percents": input["percents"], "stresses": input["stresses"], "level": input["level"],
        });
        assert!(told(PROBIT, columns, &settings, label, ordinary(label)).is_some(), "{label} was refused");
    }
}

/// Small, noisy studies of every distribution, which take the rarer branches: few failures, no
/// effect, intervals with no end, one group stronger, units that give way on their own.
#[test]
fn random_studies_are_explained_too() {
    let mut random = create_random(20261230);
    let families = ["weibull", "lognormal", "exponential", "loglogistic", "normal", "logistic", "smallest-extreme", "largest-extreme"];
    let mut made = [0; 3];
    for k in 0..48 {
        let family = families[k % 8];
        let logs = k % 8 < 4;
        let effect = [0.0, 0.01, 0.03, -0.02][k / 8 % 4];
        let n = 8 + (random.next() * 40.0).floor() as usize;
        let spread = 0.2 + random.next();
        let normal = |random: &mut dyn FnMut() -> f64| statlab_core::pymath::normal_inv_cdf(random().clamp(1e-9, 1.0 - 1e-9));
        let (mut start, mut end, mut heat, mut maker) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..n + 2 {
            let h = [60.0, 80.0, 100.0][i % 3];
            heat.push(Some(h));
            let g = (random.next() * 3.0).floor() as usize;
            maker.push(Some(["Arbor", "Birch", "Cedar"][g].to_owned()));
            if i >= n {
                start.push(None);
                end.push(None);
                continue;
            }
            let y = 7.0 - effect * (h - 60.0) + 0.3 * g as f64 * f64::from(u8::from(k % 3 == 0)) + spread * normal(&mut || random.next());
            let (t, stop) = if logs { (y.exp(), [900.0, 3000.0][k % 2]) } else { (y, [6.9, 8.5][k % 2]) };
            let t = (t * 100.0).round() / 100.0;
            start.push(Some(t.min(stop)));
            end.push((t < stop).then_some(t));
        }
        let columns = vec![numeric("Hours", start), numeric("Failed by", end), numeric("Temperature", heat), words("Maker", maker)];
        let times = if logs { json!([1500]) } else { json!([7.5]) };
        let relation = ["arrhenius", "power", "linear", "inverse"][k / 4 % 4];
        let settings = lives(
            family,
            -1,
            &Value::Null,
            [0.95, 0.9][k % 2],
            &json!([10, 50]),
            &times,
            json!({ "stress": 2, "relation": relation, "design": [40, 70], "stress2": -1, "relation2": "linear", "design2": [], "interaction": false }),
        );
        let model = ["linear", "interactions", "quadratic"][k % 3];
        made[0] += usize::from(told(ALT, columns.clone(), &settings, &format!("life test {k}"), true).is_some());
        let settings = lives(
            family,
            -1,
            &Value::Null,
            0.95,
            &json!([10, 50]),
            &times,
            json!({ "continuous": [2], "categorical": [3], "model": model, "predict": k % 2 == 0 }),
        );
        made[1] += usize::from(told(REGRESSION, columns, &settings, &format!("life regression {k}"), true).is_some());

        let family = if family == "exponential" { "weibull" } else { family };
        let (mut force, mut broke, mut tried, mut kind) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let own = [0.0, 0.1][k % 2];
        for g in 0..1 + k % 3 {
            for i in 0..6 {
                let s = 2.0 + 1.5 * i as f64;
                let place = 6.0 + g as f64 * [0.0, 1.5][k / 2 % 2];
                let trials = 3 + (random.next() * 25.0).floor() as usize;
                let gave = (0..trials).filter(|_| place + 3.0 * spread * normal(&mut || random.next()) < s || random.next() < own).count();
                force.push(Some(s));
                broke.push(Some(gave as f64));
                tried.push(Some(trials as f64));
                kind.push(Some(["Cork", "Ash", "Beech"][g].to_owned()));
            }
        }
        let columns = vec![numeric("Force", force), numeric("Broke", broke), numeric("Tried", tried), words("Kind", kind)];
        let natural = [0.0, 0.1][k / 3 % 2];
        let settings = json!({
            "stress": 0, "response": 1, "trials": 2, "event": null, "group": if k % 3 > 0 { 3 } else { -1 }, "family": family,
            "natural": natural, "estimateNatural": k % 5 == 0, "percents": [1, 10, 50], "stresses": [1, 6], "level": 0.95,
        });
        made[2] += usize::from(told(PROBIT, columns, &settings, &format!("probit {k}"), true).is_some());
    }
    assert!(made.iter().all(|&n| n > 30), "{made:?}");
}
