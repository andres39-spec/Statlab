//! Nonlinear regression's explanations on data that take every branch of them (P11): In plain words
//! keeps its rules in both languages whatever the fit found, no text keeps a placeholder, and each
//! reading says what the data show.

use serde_json::{Value, json};
use statlab_data::json;
use statlab_data::worksheet::Worksheet;
use statlab_report::examples::build::example_regional;
use statlab_report::i18n::Lang;
use statlab_report::scripts::analyses::analysis_run;
use statlab_report::scripts::readers;
use statlab_report::views::plain::check;
use statlab_report::views::result_view;
use statlab_report::views::results::AnalysisResult;

use crate::plain_words::decimals;

/// A worksheet of these columns in this order: numbers, `null` for missing, or texts.
fn sheet_of(columns: &[(&str, Value)]) -> Worksheet {
    let columns: Vec<Value> = columns
        .iter()
        .map(|(name, values)| {
            let text = values.as_array().unwrap().iter().any(Value::is_string);
            json!({ "name": name, "type": if text { "text" } else { "numeric" }, "values": values })
        })
        .collect();
    serde_json::from_value(json!({ "columns": columns })).unwrap()
}

/// A worksheet written as `sheet!("name": values, …)`, its columns in the order written (a JSON
/// object would sort them by name).
macro_rules! sheet {
    ($($name:literal: $values:expr),+ $(,)?) => {
        sheet_of(&[$(($name, json!($values))),+])
    };
}

/// The result of a command on a worksheet, or why it was refused.
fn result(command: &str, worksheet: &Worksheet, settings: &Value) -> Result<Value, String> {
    let natural = |a: &str, b: &str| statlab_data::collate::natural_compare(a, b);
    let run = analysis_run(command, worksheet, settings, example_regional(Lang::En), &natural)?.to_json();
    let output = statlab_engine::run(command, &run["rust"]["input"].to_string()).map_err(|error| error.to_string())?;
    let output: Value = serde_json::from_str(&output).unwrap();
    let read = readers::read(command, &json::from_serde(&run["meta"]), Some(&json::from_serde(&output)));
    Ok(json::to_serde(&read.unwrap_or_else(|| panic!("{command}: no result from {output}"))))
}

/// A result's plain words, details and readings in one language, each checked.
fn told(result: &Value, lang: Lang, what: &str) -> [String; 3] {
    let view = result_view(&AnalysisResult::from_value(result).unwrap(), example_regional(lang), lang);
    let (plain, details) = (&view.plain, &view.details);
    check(plain, lang).unwrap_or_else(|error| panic!("{what}, {lang:?}: {error}\n{plain:#?}"));
    assert!(!details.is_empty() && !view.explain.is_empty(), "{what}");
    for text in plain.iter().chain(details).chain(&view.explain) {
        assert!(!["{", "NaN", "%%", ".."].iter().any(|odd| text.contains(odd)), "{what}, {lang:?}: {text}");
    }
    // Every decimal number In plain words quotes is one the result shows.
    let cells = view.tables.iter().flat_map(|table| table.table.rows.iter().flatten().chain(&table.table.head));
    let shown = decimals(&cells.chain(details).chain(&view.explain).cloned().collect::<Vec<_>>().join(" "));
    for number in plain.iter().flat_map(|text| decimals(text)) {
        assert!(shown.contains(&number) || number == "0.001" || number == "0,001", "{what}, {lang:?}: {number} is not shown\n{plain:#?}");
    }
    [plain.join("\n"), details.join("\n"), view.explain.join("\n")]
}

/// The two languages told; the English is given back.
fn both(command: &str, worksheet: &Worksheet, settings: &Value, what: &str) -> [String; 3] {
    let result = result(command, worksheet, settings).unwrap_or_else(|error| panic!("{what}: {error}"));
    told(&result, Lang::Es, what);
    told(&result, Lang::En, what)
}

fn nonlinear(curve: &str, formula: &str, parameters: Value, more: Value) -> Value {
    let mut settings = json!({
        "response": 1, "predictors": [0], "curve": curve, "formula": formula, "parameters": parameters, "method": "gauss-newton",
        "predict": [], "predictRows": false, "level": 0.95, "showCi": true, "showPi": true, "residuals": true,
    });
    settings.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    settings
}

#[test]
fn nonlinear_regression_explains_every_fit_it_can_give() {
    let id = "stat.regression.nonlinear";
    let x: Vec<f64> = (1..=16).map(f64::from).collect();
    let noise = [0.12, -0.2, 0.05, 0.21, -0.11, -0.04, 0.16, -0.19, 0.08, 0.02, -0.13, 0.17, -0.06, 0.1, -0.15, 0.03];
    let data = |curve: &dyn Fn(f64) -> f64, scale: f64| -> Vec<f64> {
        x.iter().zip(noise).map(|(&x, e)| (1000.0 * (curve(x) + scale * e)).round() / 1000.0).collect()
    };
    // Every curve of the catalog, on data of its own shape.
    let shapes: [(&str, &dyn Fn(f64) -> f64); 14] = [
        ("rise", &|x| 20.0 * (1.0 - (-0.25 * x).exp())),
        ("asymptotic", &|x| 20.0 - 14.0 * (-0.3 * x).exp()),
        ("decay", &|x| 30.0 * (-0.2 * x).exp()),
        ("double-decay", &|x| 30.0 * (-0.9 * x).exp() + 15.0 * (-0.08 * x).exp()),
        ("michaelis-menten", &|x| 20.0 * x / (4.0 + x)),
        ("power", &|x| 3.0 * x.powf(0.7)),
        ("shifted-power", &|x| 5.0 + 2.0 * x.powf(1.4)),
        ("logistic", &|x| 20.0 / (1.0 + (-(x - 8.0) / 1.5).exp())),
        ("logistic4", &|x| 4.0 + 16.0 / (1.0 + (-(x - 8.0) / 1.2).exp())),
        ("gompertz", &|x| 20.0 * (-(-0.4 * (x - 5.0)).exp()).exp()),
        ("weibull", &|x| 20.0 - 16.0 * (-(x / 7.0).powf(2.5)).exp()),
        ("hill", &|x| 20.0 * x.powi(3) / (7.0f64.powi(3) + x.powi(3))),
        ("gaussian", &|x| 20.0 * (-((x - 8.0) / 2.5).powi(2) / 2.0).exp()),
        ("lorentzian", &|x| 20.0 / (1.0 + ((x - 8.0) / 2.0).powi(2))),
    ];
    for (curve, shape) in shapes {
        let worksheet = sheet!("Hours": x, "Yield": data(shape, 0.5));
        let [plain, ..] = both(id, &worksheet, &nonlinear(curve, "", json!([]), json!({ "predict": [4.5, 30] })), curve);
        assert!(plain.contains("so the bend earns its place") || curve == "power" || curve == "shifted-power", "{curve}: {plain}");
        assert!(plain.contains("beyond"), "{curve}: {plain}");
    }

    // A straight line does as well: the bend is not worth it.
    let worksheet = sheet!("Hours": x, "Yield": data(&|x| 3.0 + 2.0 * x, 3.0));
    let [plain, ..] = both(id, &worksheet, &nonlinear("shifted-power", "", json!([]), json!({})), "nearly a line");
    assert!(plain.contains("do not call for a curve"), "{plain}");

    // A curve with no noise, and one with a parameter locked and another at its limit.
    let exact = sheet!("Hours": [0, 1, 2, 3, 4, 5], "Yield": [32, 16, 8, 4, 2, 1]);
    let [_, details, _] = both(id, &exact, &nonlinear("own", "a*2^(-b*x)", json!([]), json!({ "predict": [7] })), "exact points");
    assert!(details.contains("points lie on the curve"), "{details}");
    let worksheet = sheet!("Hours": x, "Yield": data(shapes[1].1, 1.0));
    let one = |name: &str, start: Value, lower: Value, upper: Value, locked: bool| json!({ "name": name, "start": start, "lower": lower, "upper": upper, "locked": locked });
    let null = || Value::Null;
    let locked = json!([one("θ1", json!(20), null(), null(), true), one("θ3", null(), json!(0.35), json!(2), false)]);
    let [plain, details, _] =
        both(id, &worksheet, &nonlinear("asymptotic", "", locked, json!({ "method": "levenberg-marquardt" })), "locked and at a limit");
    assert!(plain.contains("20") && details.contains("limit"), "{plain}\n{details}");
    let two = json!([one("θ1", null(), null(), json!(19), false), one("θ3", null(), json!(0.45), null(), false)]);
    both(id, &worksheet, &nonlinear("asymptotic", "", two, json!({})), "two at their limits");

    // Growth that has hardly begun to slow: the level has no upper limit, and next comes more data.
    let early = sheet!("Hours": x, "Yield": data(&|x| 60.0 * (1.0 - (-0.02 * x).exp()), 6.0));
    let [plain, _, readings] = both(id, &early, &nonlinear("rise", "", json!([]), json!({})), "too early");
    assert!(plain.contains("do not say how large it could be") && plain.contains("the numbers these data leave open"), "{plain}");
    assert!(readings.contains("limit"), "{readings}");

    // Repeats that show a lack of fit, and repeats that do not.
    let twice: Vec<f64> = (1..=8).flat_map(|i| [f64::from(i); 2]).collect();
    for (shape, said) in [(1.0, "lack of fit"), (0.0, "no evidence")] {
        let y: Vec<f64> = twice
            .iter()
            .zip(noise)
            .map(|(&x, e)| (1000.0 * (20.0 * (1.0 - (-0.4 * x).exp()) + shape * 2.0 * (1.6 * x).sin() + e)).round() / 1000.0)
            .collect();
        let worksheet = sheet!("Hours": twice, "Yield": y);
        let [.., readings] = both(id, &worksheet, &nonlinear("rise", "", json!([]), json!({})), said);
        assert!(readings.to_lowercase().contains("lack"), "{readings}");
    }

    // Several predictors, more than six parameters, rows to predict, and a row far off the curve.
    let z: Vec<f64> = x.iter().map(|x| (x * 7.0) % 5.0).collect();
    let mut y: Vec<Option<f64>> = x
        .iter()
        .zip(&z)
        .zip(noise)
        .map(|((x, z), e)| Some((1000.0 * (12.0 * (1.0 - (-0.3 * x).exp()) + 1.5 * z + e)).round() / 1000.0))
        .collect();
    y[6] = Some(3.0);
    let mut wide = [("Hours", json!(x)), ("Yield", json!(y)), ("Dose rate", json!(z))];
    for (column, value) in wide.iter_mut().zip([json!(20), null(), json!(2.5)]) {
        column.1.as_array_mut().unwrap().push(value);
    }
    let several = json!({ "predictors": [0, 2], "predictRows": true });
    let [plain, ..] = both(
        id,
        &sheet_of(&wide),
        &nonlinear("own", "level*(1 - exp(-rate*Hours)) + slope*'Dose rate'", json!([]), several.clone()),
        "two predictors",
    );
    assert!(plain.contains("row 7") && plain.contains("Dose rate"), "{plain}");
    wide[1].1[6] = json!(16.691);
    let many = "a + b*(1 - exp(-c*Hours)) + d*'Dose rate' + f*'Dose rate'^2 + g*'Dose rate'^3 + h*Hours*'Dose rate'";
    both(id, &sheet_of(&wide), &nonlinear("own", many, json!([]), several), "seven parameters");

    // Two numbers that trade off almost exactly.
    let short = sheet!("Hours": json!([1, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7]), "Yield": [2.12, 2.3, 2.55, 2.7, 2.93, 3.06, 3.31, 3.44]);
    let [plain, details, _] = both(id, &short, &nonlinear("michaelis-menten", "", json!([]), json!({})), "twins");
    assert!(details.contains("correlation"), "{plain}\n{details}");

    // From a start that leads to a hollow above another's: it says the other one is closer.
    let waves: Vec<f64> = x.iter().zip(noise).map(|(&x, e)| (1000.0 * (5.0 * (1.3 * x).sin() + e)).round() / 1000.0).collect();
    let worksheet = sheet!("Hours": x, "Yield": waves);
    let from = json!([one("a", json!(1), null(), null(), false), one("b", json!(0.4), null(), null(), false)]);
    let [plain, _, readings] = both(id, &worksheet, &nonlinear("own", "a*sin(b*x)", from, json!({})), "a hollow of its own");
    assert!(readings.contains("not the closest one"), "{readings}\n{plain}");
}

#[test]
fn orthogonal_regression_explains_every_line_it_can_give() {
    let id = "stat.regression.orthogonal";
    let settings = |response: Value, predictor: Value, ratio: Value, more: Value| -> Value {
        let mut settings = json!({
            "response": response, "predictor": predictor, "ratio": ratio, "compare": true, "at": [], "level": 0.95,
            "leastSquares": true, "residuals": true,
        });
        settings.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        settings
    };
    let sizes: Vec<f64> = (1..=16).map(|i| 5.0 * f64::from(i)).collect();
    let noise = |k: usize, i: usize| {
        let e = [0.12, -0.2, 0.05, 0.21, -0.11, -0.04, 0.16, -0.19, 0.08, 0.02, -0.13, 0.17, -0.06, 0.1, -0.15, 0.03];
        e[(i * (2 * k + 1) + 5 * k) % 16]
    };
    let read = |k: usize, line: &dyn Fn(f64) -> f64, scale: f64| -> Vec<f64> {
        sizes.iter().enumerate().map(|(i, &x)| (1000.0 * (line(x) + scale * noise(k, i))).round() / 1000.0).collect()
    };
    let caliper = |line: &dyn Fn(f64) -> f64| sheet!("Caliper": read(1, line, 1.0), "Micrometer": read(0, &|x| x, 1.0));
    let one = |more: Value| settings(json!([0]), json!([1]), json!(1), more);

    // The two read alike; one reads high by the same amount, or low; one grows with size.
    let [plain, details, _] = both(id, &caliper(&|x| x), &one(json!({ "at": [12.5, 200] })), "alike");
    assert!(plain.contains("no sign that the two read differently") && plain.contains("not proof"), "{plain}");
    assert!(details.contains("least squares") || details.contains("Least squares"), "{details}");
    for (offset, said) in [(0.6, "reads higher"), (-0.6, "reads lower")] {
        let [plain, ..] = both(id, &caliper(&|x| x + offset), &one(json!({})), said);
        assert!(plain.contains(said) && plain.contains("no sign that the gap changes with size"), "{plain}");
    }
    let [plain, ..] = both(id, &caliper(&|x| 1.05 * x - 0.4), &settings(json!([0]), json!([1]), json!(4), json!({})), "stretch");
    assert!(plain.contains("changes with size") && plain.contains("add 0.") && plain.contains("2 times as much"), "{plain}");
    let [plain, ..] = both(id, &caliper(&|x| 0.95 * x + 1.4), &one(json!({})), "shrink");
    assert!(plain.contains("changes with size") && plain.contains("take away"), "{plain}");
    // A line that starts apart but crosses the middle is told where it does, if anywhere.
    both(id, &caliper(&|x| 1.0022 * x - 0.094), &one(json!({})), "starts apart");

    // Reading down, or hardly at all.
    let [plain, ..] = both(id, &caliper(&|x| 90.0 - x), &one(json!({})), "falls");
    assert!(plain.contains("goes down when"), "{plain}");
    let loose = sheet!("Caliper": json!([3, 1, 4, 1.5, 5, 9, 2, 6]), "Micrometer": json!([2, 7, 1, 8, 2.5, 8, 1.8, 2]));
    let [plain, ..] = both(id, &loose, &one(json!({})), "weak");
    assert!(plain.contains("hardly show"), "{plain}");

    // Two different quantities, up and down, with noise and without, and few rows.
    let other = |more: Value| one(more);
    for (line, said) in [(&(|x: f64| 0.1 * x + 3.0) as &dyn Fn(f64) -> f64, "goes up by"), (&|x: f64| 9.0 - 0.1 * x, "goes down by")] {
        let [plain, ..] = both(id, &caliper(line), &other(json!({ "compare": false })), said);
        assert!(plain.contains(said) && !plain.contains("read alike"), "{plain}");
        let exact = sheet!("Caliper": sizes.iter().map(|&x| line(x)).collect::<Vec<_>>(), "Micrometer": sizes);
        let [plain, ..] = both(id, &exact, &other(json!({ "compare": false })), "exact");
        assert!(plain.contains("exactly on the line"), "{plain}");
    }
    let few = sheet!("Caliper": [10.02, 20.01, 30.05, 39.98, 50.03], "Micrometer": json!([10, 20.02, 30, 40.01, 50]));
    let [plain, ..] = both(id, &few, &one(json!({ "residuals": false, "leastSquares": false })), "few");
    assert!(plain.contains("With only 5 rows"), "{plain}");
    // Exact readings that agree, and that do not.
    for (line, said) in [(&(|x: f64| x) as &dyn Fn(f64) -> f64, "exactly"), (&|x: f64| 2.0 * x, "go up by 1 together")] {
        let exact = sheet!("Caliper": sizes.iter().map(|&x| line(x)).collect::<Vec<_>>(), "Micrometer": sizes);
        let [plain, ..] = both(id, &exact, &one(json!({})), "exact");
        assert!(plain.contains(said), "{plain}");
    }

    // Repeats: the ratio estimated from them, and given.
    let twice = sheet!(
        "Caliper 1": read(1, &|x| x, 2.0), "Caliper 2": read(2, &|x| x, 2.0),
        "Micrometer 1": read(3, &|x| x, 1.0), "Micrometer 2": read(4, &|x| x, 1.0),
    );
    let [plain, details, _] = both(id, &twice, &settings(json!([0, 1]), json!([2, 3]), Value::Null, json!({})), "repeats");
    assert!(plain.contains("repeated readings") && plain.contains("average of a part's readings"), "{plain}");
    assert!(details.contains("within"), "{details}");
    both(id, &twice, &settings(json!([0, 1]), json!([2]), json!(4), json!({})), "repeats of one");

    // A part far from the line, and several of them.
    for (rows, said) in [(vec![4], "it lies further"), (vec![2, 7, 12], "they lie further")] {
        let mut y = read(1, &|x| x, 0.2);
        for (k, &row) in rows.iter().enumerate() {
            y[row] += if k % 2 == 0 { 1.5 } else { -1.5 };
        }
        let [plain, ..] = both(id, &sheet!("Caliper": y, "Micrometer": read(0, &|x| x, 0.2)), &one(json!({})), said);
        assert!(plain.contains(said), "{plain}");
    }
}

#[test]
fn partial_least_squares_explains_every_model_it_can_give() {
    let id = "stat.regression.pls";
    let settings = |responses: Value, continuous: Value, more: Value| -> Value {
        let mut settings = json!({
            "responses": responses, "continuous": continuous, "categorical": [], "components": null, "validation": "one", "size": 5,
            "groups": -1, "predict": false, "level": 0.95, "listed": true, "residuals": true,
        });
        settings.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        settings
    };
    let n = 24;
    let noise = |k: usize, i: usize| {
        let x = (12.9898 * (i as f64 + 1.0) + 78.233 * (k as f64 + 1.0)).sin() * 43758.5453;
        x - x.floor() - 0.5
    };
    let round = |v: f64| (1000.0 * v).round() / 1000.0;
    // Two hidden causes behind six zones and a load.
    let (heat, load) = (|i: usize| 6.0 * noise(20, i), |i: usize| 3.0 * noise(21, i));
    let zone = |k: usize| -> Vec<f64> { (0..n).map(|i| round(200.0 + 4.0 * heat(i) + 0.8 * noise(k, i))).collect() };
    let flow = |scale: f64| -> Vec<f64> { (0..n).map(|i| round(11.0 + heat(i) - 0.7 * load(i) + scale * noise(9, i))).collect() };
    let motor: Vec<f64> = (0..n).map(|i| round(40.0 + 2.0 * load(i) + 0.3 * noise(8, i))).collect();
    let line: Vec<&str> = (0..n).map(|i| ["A", "B", "C"][i * 7 % 3]).collect();
    let batch: Vec<usize> = (0..n).map(|i| i / 4 + 1).collect();
    let noisy: Vec<f64> = (0..n).map(|i| round(5.0 + noise(32, i))).collect();
    let even: Vec<f64> = vec![7.0; n];
    let worksheet = |flow: Vec<f64>| {
        sheet!(
            "Flow": flow, "Gloss": noisy, "Zone 1": zone(1), "Zone 2": zone(2), "Zone 3": zone(3), "Motor": motor, "Line": line, "Batch": batch,
            "Vacuum": even,
        )
    };
    let plant = worksheet(flow(0.8));

    let [plain, details, readings] = both(id, &plant, &settings(json!([0]), json!([2, 3, 4, 5]), json!({})), "good");
    assert!(plain.contains("hid one row at a time") && plain.contains("takes away much of the doubt"), "{plain}");
    assert!(plain.contains("rise and fall together") && plain.contains("not proof that turning one column"), "{plain}");
    assert!(details.contains("NIPALS") && readings.contains("the largest R-sq(pred)"), "{details}\n{readings}");
    // Rows left out in runs and by batch, and none.
    let [plain, ..] = both(id, &plant, &settings(json!([0]), json!([2, 3, 4, 5]), json!({ "validation": "runs", "size": 6 })), "runs");
    assert!(plain.contains("in runs of 6"), "{plain}");
    let [plain, ..] =
        both(id, &plant, &settings(json!([0]), json!([2, 3, 4, 5]), json!({ "validation": "groups", "groups": 7 })), "groups");
    assert!(plain.contains("each Batch in turn"), "{plain}");
    let given = settings(json!([0]), json!([2, 3, 4, 5]), json!({ "validation": "none", "components": 1 }));
    let [plain, _, readings] = both(id, &plant, &given, "given");
    assert!(plain.contains("The rule uses one blend") && plain.contains("no rows were hidden"), "{plain}");
    assert!(readings.contains("No row was left out"), "{readings}");
    // Columns that say nothing, or a little.
    let [plain, ..] = both(id, &plant, &settings(json!([1]), json!([2, 3, 4, 5]), json!({ "predict": true })), "nothing");
    assert!(plain.contains("does as well") && plain.contains("do not predict with this rule"), "{plain}");
    let [plain, ..] = both(id, &worksheet(flow(16.0)), &settings(json!([0]), json!([2, 3, 4, 5]), json!({})), "a little");
    assert!(plain.contains("only somewhat") || plain.contains("does as well"), "{plain}");
    // Groups, a column that never changes, several responses, one predictor.
    let mixed = settings(json!([0, 1]), json!([2, 3, 4, 5, 8]), json!({ "categorical": [6] }));
    let [plain, details, _] = both(id, &plant, &mixed, "mixed");
    assert!(plain.contains("Vacuum had the same value in every row"), "{plain}");
    assert!(details.contains("several responses") && details.contains("categorical"), "{details}");
    both(id, &plant, &settings(json!([0]), json!([2]), json!({})), "one predictor");
    let grouped = settings(json!([0]), json!([]), json!({ "categorical": [6], "validation": "none" }));
    both(id, &worksheet((0..n).map(|i| round((i * 7 % 3) as f64 + 0.1 * noise(9, i))).collect()), &grouped, "groups alone");
    // A spectrum: 60 columns on 24 rows, their coefficients drawn as a line.
    let waves: Vec<String> = (0..60).map(|k| format!("{} nm", 1100 + 10 * k)).collect();
    let mut spectra = vec![("Flow", json!(flow(0.4))), ("Gloss", json!(noisy))];
    spectra.extend(waves.iter().enumerate().map(|(k, name)| {
        let (one, two) = ((k as f64 / 9.0).sin(), (k as f64 / 14.0).cos());
        (
            name.as_str(),
            json!((0..n).map(|i| round(100.0 + 5.0 * one * heat(i) + 5.0 * two * load(i) + 0.2 * noise(40 + k, i))).collect::<Vec<_>>()),
        )
    }));
    let spectra = sheet_of(&spectra);
    let all: Vec<usize> = (2..62).collect();
    let [plain, ..] = both(id, &spectra, &settings(json!([0, 1]), json!(all), json!({})), "a spectrum");
    assert!(plain.contains("60 columns together"), "{plain}");
    both(id, &spectra, &settings(json!([0]), json!(all), json!({ "validation": "none", "listed": false })), "a spectrum, no rows hidden");

    let five = sheet!(
        "A": flow(0.5), "B": flow(1.0), "C": flow(1.5), "D": flow(2.0), "E": noisy, "Zone 1": zone(1), "Zone 2": zone(2),
        "Zone 3": zone(3), "Motor": motor, "F": zone(4), "G": zone(5), "H": zone(6),
    );
    let [plain, ..] = both(id, &five, &settings(json!([0, 1, 2, 3, 4]), json!([5, 6, 7, 8, 9, 10, 11]), json!({})), "five responses");
    assert!(plain.contains("7 columns together") && plain.contains("The table gives the other responses"), "{plain}");

    // Rows with no response yet, near and far, a row that stands apart, and an exact rule.
    let mut y: Vec<Value> = flow(0.8).into_iter().map(Value::from).collect();
    y[5] = json!(round(y[5].as_f64().unwrap() + 4.0));
    let mut columns =
        [("Flow", json!(y)), ("Zone 1", json!(zone(1))), ("Zone 2", json!(zone(2))), ("Zone 3", json!(zone(3))), ("Motor", json!(motor))];
    for (name, values) in &mut columns {
        let own = values.as_array_mut().unwrap();
        for k in 0..6 {
            own.push(match *name {
                "Flow" => Value::Null,
                "Motor" => json!(40 + k),
                _ => json!(199 + k * if k == 5 { 20 } else { 1 }),
            });
        }
    }
    let ahead = sheet_of(&columns);
    let [plain, details, _] = both(id, &ahead, &settings(json!([0]), json!([1, 2, 3, 4]), json!({ "predict": true })), "predicted");
    assert!(plain.contains("For row 25, which has no Flow yet") && plain.contains("2 more rows"), "{plain}");
    assert!(plain.contains("Row 6 lands") && details.contains("new value"), "{plain}\n{details}");
    let exact = sheet!(
        "Flow": json!([5, 9, 7, 13, 11, 15, 3, null]), "Zone 1": [1, 2, 3, 4, 5, 6, 7, 9], "Zone 2": [4, 7, 4, 9, 6, 9, -4, 3], "Load": [1, 3, 2, 5, 4, 6, 0, 2]
    );
    let [plain, ..] = both(id, &exact, &settings(json!([0]), json!([3]), json!({ "predict": true, "validation": "none" })), "exact");
    assert!(plain.contains("exactly in every row") && plain.contains("the rule predicts 7"), "{plain}");
}
