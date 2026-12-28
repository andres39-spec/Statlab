//! What a result says when it may be wrong (the P11 gate review): whole analyses, from the worksheet
//! to In plain words, on data where a confident verdict would mislead. Here because this crate has
//! both the engine and the views.

#[path = "../../statlab-report/tests/common/mod.rs"]
mod common;

use common::{build, checks, read, sheet};
use serde_json::{Value, json};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_report::i18n::Lang;
use statlab_report::views::plain::check;
use statlab_report::views::test_result::render;

/// The result of a command, and its text in each language after the plain words' rules have passed.
fn told(id: &str, columns: Value, settings: Value) -> (Value, [String; 2]) {
    let run = build(id, &sheet(json!({ "columns": columns })), settings);
    let engine = &run["rust"];
    let output = statlab_engine::run(engine["command"].as_str().unwrap(), &engine["input"].to_string()).unwrap();
    let output: Value = serde_json::from_str(&output).unwrap();
    let result = read(id, &run["meta"], &output).unwrap_or_else(|| panic!("no result from {output}"));
    assert!(checks(&result));
    let text = [Lang::En, Lang::Es].map(|lang| {
        let texts = |key: &str| render(result[key].as_array().unwrap(), result["decimals"].as_f64().unwrap(), DEFAULT_REGIONAL, lang);
        let plain = texts("plain");
        check(&plain, lang).unwrap_or_else(|error| panic!("{error}\n{plain:#?}"));
        let all = [texts("readings"), plain, texts("details")].concat().join("\n");
        assert!(!all.contains('{'), "{all}");
        all
    });
    (output, text)
}

fn column(name: &str, values: &[f64]) -> Value {
    json!({ "name": name, "type": "numeric", "values": values })
}

/// Seeded values without any effect, to two decimals: sums of 12 uniform draws (xorshift64).
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.uniform()).sum::<f64>() - 6.0
    }
}

fn noise(rng: &mut Noise, n: usize) -> Vec<f64> {
    (0..n).map(|_| ((50.0 + rng.normal()) * 100.0).round() / 100.0).collect()
}

#[test]
fn a_split_plot_says_when_its_whole_plots_are_a_guess() {
    // Six setups of the oven, three at each temperature, four runs in each.
    let of = |f: &dyn Fn(usize) -> f64| (0..24).map(f).collect::<Vec<f64>>();
    let plot = of(&|i| (i / 4 + 1) as f64);
    let y = of(&|i| 50.0 + [2.0, -1.0, -3.0, 1.5, 0.5, 3.0][i / 4] + (i % 2) as f64 + 0.1 * ((i * 7 % 5) as f64));
    let columns = json!([
        column("Thickness", &y),
        column("Oven", &of(&|i| [180.0, 200.0][i / 4 % 2])),
        column("Speed", &of(&|i| [10.0, 20.0][i % 2])),
        column("Gap", &of(&|i| [1.0, 2.0][i / 2 % 2])),
        column("Whole plot", &plot),
    ]);
    let settings = |plots: i64| json!({ "response": 0, "hard": [1], "easy": [2, 3], "plots": plots, "blocks": -1, "order": 1, "alpha": 0.05, "residuals": false });
    let id = "stat.doe.factorial.analyze-split-plot";
    let (output, [en, es]) = told(id, columns.clone(), settings(-1));
    assert_eq!(output["wholePlots"], json!(2));
    assert!(en.contains("If any of them was set up more than once, choose the column with the whole plots"), "{en}");
    assert!(en.contains("One thing to check first"), "{en}");
    assert!(es.contains("Algo por comprobar primero"), "{es}");
    let (output, [en, es]) = told(id, columns, settings(4));
    assert_eq!(output["wholePlots"], json!(6));
    assert!(!en.contains("One thing to check first") && !en.contains("worked out from the settings"), "{en}");
    assert!(!es.contains("Algo por comprobar primero"), "{es}");
}

#[test]
fn a_search_among_many_terms_names_suspects_not_findings() {
    let cases: Value = serde_json::from_str(include_str!("../../../src/analyses/references/definitive-screening.json")).unwrap();
    let case = cases["cases"].as_array().unwrap().iter().find(|case| case["name"] == "Noise alone by AICc").unwrap();
    let factors: Vec<Vec<f64>> = serde_json::from_value(case["input"]["factors"].clone()).unwrap();
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 11);
    let mut suspected = 0;
    for _ in 0..12 {
        let mut columns = vec![column("Yield", &noise(&mut rng, factors[0].len()))];
        columns.extend(factors.iter().enumerate().map(|(j, factor)| column(&format!("F{}", j + 1), factor)));
        let (_, [en, es]) = told(
            "stat.doe.screening.analyze",
            Value::Array(columns),
            json!({
                "response": 0, "factors": [1, 2, 3, 4, 5, 6], "levels": [null, null, null, null, null, null], "blocks": -1,
                "terms": "quadratic", "selection": "forwardAicc", "alphaEnter": null, "alphaRemove": null, "hierarchical": true,
                "alpha": 0.05, "residuals": false,
            }),
        );
        assert!(!en.contains("good reason to conclude") && !es.contains("buenas razones para concluir"), "{en}\n{es}");
        suspected += usize::from(en.contains("They are suspects, not findings"));
    }
    // About half of such searches keep something, though nothing matters.
    assert!((2..=10).contains(&suspected), "{suspected}");
}

#[test]
fn a_model_chosen_step_by_step_is_not_called_proven() {
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 5);
    let x: Vec<Vec<f64>> = (0..6).map(|_| noise(&mut rng, 30)).collect();
    let y: Vec<f64> = x[0].iter().zip(noise(&mut rng, 30)).map(|(x, e)| 2.0 * x + e).collect();
    let mut columns = vec![column("Strength", &y)];
    columns.extend(x.iter().enumerate().map(|(j, x)| column(&format!("X{}", j + 1), x)));
    let settings = |selection: &str| {
        json!({
            "response": 0, "continuous": [1, 2, 3, 4, 5, 6], "categorical": [], "model": "linear", "weights": -1, "level": 0.95,
            "selection": selection, "alphaEnter": null, "alphaRemove": null, "hierarchical": true, "residuals": false, "predict": false,
        })
    };
    let id = "stat.regression.fit";
    let (_, [en, es]) = told(id, json!(columns), settings("stepwise"));
    assert!(en.contains("Take them as the likeliest suspects until new rows agree"), "{en}");
    assert!(es.contains("sospechosos más probables"), "{es}");
    let (_, [en, _]) = told(id, json!(columns), settings("none"));
    assert!(en.contains("good reason to conclude that at least one of them"), "{en}");
}

#[test]
fn factor_analysis_says_when_the_columns_do_not_move_together() {
    let settings = json!({
        "columns": [0, 1, 2, 3, 4, 5], "source": "data", "n": null, "matrix": "correlation", "method": "principal", "factors": 2,
        "rotation": "varimax", "gamma": null, "normalize": true, "sort": false, "residuals": false, "scores": false,
    });
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 3);
    let mut x: Vec<Vec<f64>> = (0..6).map(|_| noise(&mut rng, 40)).collect();
    let named = |x: &[Vec<f64>]| Value::Array(x.iter().enumerate().map(|(j, x)| column(&format!("Q{}", j + 1), x)).collect());
    let (output, [en, es]) = told("stat.multivariate.factor", named(&x), settings.clone());
    assert!(output["sphericity"]["p"].as_f64().unwrap() > 0.05, "{output}");
    assert!(en.contains("do not build on the groups below") && !en.contains("give each factor a name"), "{en}");
    assert!(es.contains("no te apoyes en los grupos de abajo"), "{es}");
    // The same rows with the first cause shared by three of the columns.
    let shared = x[0].clone();
    for column in &mut x[1..3] {
        for (v, s) in column.iter_mut().zip(&shared) {
            *v = (100.0 * (*v + 2.0 * s)).round() / 100.0;
        }
    }
    let (output, [en, _]) = told("stat.multivariate.factor", named(&x), settings);
    assert!(output["sphericity"]["p"].as_f64().unwrap() < 1e-6, "{output}");
    assert!(!en.contains("do not build on the groups below"), "{en}");
}

#[test]
fn a_shelf_life_from_random_batches_promises_no_5_in_100() {
    let (mut y, mut time, mut batch) = (Vec::new(), Vec::new(), Vec::new());
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 8);
    for b in 0..6 {
        for t in [0.0, 3.0, 6.0, 9.0, 12.0, 18.0, 24.0] {
            y.push(102.0 + [0.4, -0.3, 0.1, 0.6, -0.5, -0.2][b] - 0.15 * t + 0.3 * (noise(&mut rng, 1)[0] - 50.0));
            time.push(t);
            batch.push(b as f64 + 1.0);
        }
    }
    let settings = |batches: &str, percent: Value| {
        json!({
            "response": 0, "time": 1, "batch": 2, "batches": batches, "lower": 95, "upper": null, "change": "either", "percent": percent,
            "level": 95, "alpha": 0.25, "unit": "month", "residuals": false,
        })
    };
    let columns = json!([column("Assay", &y), column("Month", &time), column("Batch", &batch)]);
    let (_, [en, es]) = told("stat.reliability.stability", columns.clone(), settings("random", json!(95)));
    assert!(en.contains("about 7 to 10 times in 100") && !en.contains("would come out too long only"), "{en}");
    assert!(es.contains("unas 7 a 10 veces de cada 100"), "{es}");
    let (_, [en, _]) = told("stat.reliability.stability", columns, settings("fixed", Value::Null));
    assert!(en.contains("would come out too long only"), "{en}");
}

#[test]
fn a_coarse_gauge_does_not_rule_out_a_bell() {
    let id = "stat.quality.capability.automated";
    let settings = json!({
        "layout": "column", "columns": [0], "subgroup": { "kind": "number", "value": 1 }, "lsl": 24.992, "usl": 25.008, "alpha": 0.05,
        "confidence": 0.95,
    });
    // Diameters that vary by 0.002 mm, written down to 0.001: the plain test fails nearly all of them.
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 24);
    let (mut plain_test, mut kept) = (0, 0);
    for _ in 0..20 {
        let values: Vec<f64> = (0..150).map(|_| ((25.0 + 0.002 * rng.normal()) * 1000.0).round() / 1000.0).collect();
        let (output, [en, es]) = told(id, json!([column("Diameter", &values)]), settings.clone());
        if output["rounded"].is_null() {
            plain_test += 1;
        } else if output["chosen"] == json!("normal") {
            kept += 1;
            assert!(en.contains("recorded in steps of 0.001, so many of them are exactly alike"), "{en}");
            assert!(es.contains("registrados en pasos de 0.001"), "{es}");
        } else if output["chosen"] == json!("nonparametric") {
            assert!(en.contains("One caution: the values are recorded in steps of 0.001"), "{en}");
        }
    }
    assert!(plain_test <= 6 && plain_test + kept >= 17, "{plain_test} pass as they are and {kept} as rounded values");
    // Two clusters recorded in the same steps are no bell, however they are rounded.
    let values: Vec<f64> = (0..150).map(|i| ((24.996 + 0.008 * (i % 2) as f64 + 0.001 * rng.normal()) * 1000.0).round() / 1000.0).collect();
    let (output, _) = told(id, json!([column("Diameter", &values)]), settings);
    assert_eq!(output["rounded"]["passes"], json!(false), "{output}");
}

#[test]
fn two_gauges_that_agree_are_seldom_called_different() {
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 5);
    let (mut told_apart, mut near) = (0, 0);
    for _ in 0..200 {
        let parts: Vec<f64> = (0..8).map(|_| 10.0 * rng.uniform()).collect();
        let [first, second] = [0, 1].map(|_| parts.iter().map(|v| v + 0.3 * rng.normal()).collect::<Vec<f64>>());
        let (_, [en, _]) = told(
            "stat.regression.orthogonal",
            json!([column("New", &first), column("Old", &second)]),
            json!({
                "response": [0], "predictor": [1], "ratio": 1, "compare": true, "at": [], "level": 0.95, "leastSquares": false,
                "residuals": false,
            }),
        );
        told_apart += usize::from(en.contains("The data give good reason to conclude"));
        near += usize::from(en.contains("There is a hint that the two read differently"));
    }
    // 5% of them, give or take 3 standard errors; the normal distribution would give 35.
    assert!((1..=20).contains(&told_apart) && near > 0, "{told_apart} of 200 told apart, {near} near");
}

#[test]
fn an_unusual_level_does_not_reject_more_easily_than_a_looser_one() {
    // 25 values of a series whose approximate p-value and critical values part: at every level the
    // verdict keeps the order of the levels, and the words follow the verdict.
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 77);
    let mut parted = 0;
    for _ in 0..150 {
        let mut level = 0.0;
        let values: Vec<f64> = (0..25)
            .map(|_| {
                level = 0.5 * level + rng.normal();
                level
            })
            .collect();
        let mut before = false;
        for alpha in [0.005, 0.01, 0.02, 0.05, 0.06, 0.09, 0.1, 0.15] {
            let settings = json!({ "column": 0, "terms": "constant", "choice": "aic", "lags": 1, "difference": 0, "alpha": alpha });
            let (output, [en, _]) = told("stat.time-series.dickey-fuller", json!([column("Level", &values)]), settings);
            let rejected = output["rejected"] == json!(true);
            assert!(rejected || !before, "rejected at a stricter level than {alpha}: {output}");
            before = rejected;
            if (output["p"].as_f64().unwrap() < alpha) != rejected {
                parted += 1;
                assert!(en.contains("the limit worked out for a series of this length"), "{en}");
            }
        }
    }
    assert!(parted > 0);
}

#[test]
fn a_drift_left_out_is_named() {
    // Wear that adds up, about 0.9 a period, fitted without a constant: only a seasonal pair at the
    // edge, one that carries each change on whole and one that averages them, can follow it.
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 3);
    let mut level = 100.0;
    let values: Vec<f64> = (0..200)
        .map(|_| {
            level += rng.normal() - 0.9;
            (level * 100.0).round() / 100.0
        })
        .collect();
    let settings = |constant: bool| {
        json!({
            "column": 0, "ar": 0, "difference": 1, "ma": 0, "seasonalAr": 1, "seasonalDifference": 0, "seasonalMa": 1, "period": 4,
            "constant": constant, "method": "likelihood", "start": null, "forecasts": 0, "origin": null, "confidence": 0.95, "residuals": false,
        })
    };
    let id = "stat.time-series.arima";
    let (output, [en, es]) = told(id, json!([column("Wear", &values)]), settings(false));
    assert!(output["roots"]["sar"].as_f64().unwrap() > 0.99, "{}", output["roots"]);
    assert!(!en.contains("one seasonal difference more"), "{en}");
    assert!(en.contains("Run it again with a constant and compare"), "{en}");
    assert!(es.contains("Córrelo de nuevo con una constante y compara"), "{es}");
    let (_, [en, _]) = told(id, json!([column("Wear", &values)]), settings(true));
    assert!(!en.contains("Run it again with a constant"), "{en}");
}

fn classes(name: &str, values: &[&str]) -> Value {
    json!({ "name": name, "type": "text", "values": values })
}

fn grown(columns: &Value, change: Value) -> (Value, [String; 2]) {
    let mut settings = json!({
        "response": 0, "classes": false, "continuous": (1..columns.as_array().unwrap().len()).collect::<Vec<_>>(), "categorical": [],
        "prior": "data", "priors": null, "maxDepth": null, "minSplit": 10, "minLeaf": 3, "validation": "folds", "folds": 10, "share": 0.3,
        "groups": -1, "seed": 1, "size": "one-se", "leaves": null,
    });
    change.as_object().unwrap().iter().for_each(|(key, value)| settings[key] = value.clone());
    told("stat.predictive.decision-tree", columns.clone(), settings)
}

fn forest(columns: &Value, change: Value) -> (Value, [String; 2]) {
    let mut settings = json!({
        "response": 0, "classes": false, "event": "", "continuous": (1..columns.as_array().unwrap().len()).collect::<Vec<_>>(),
        "categorical": [], "groups": -1, "trees": 200, "tries": null, "minLeaf": null, "prior": "data", "validation": "oob", "folds": 10,
        "share": 0.3, "seed": 1,
    });
    change.as_object().unwrap().iter().for_each(|(key, value)| settings[key] = value.clone());
    told("stat.predictive.random-forest", columns.clone(), settings)
}

/// 400 castings, about 30 of which leak, more of them the higher the pressure.
fn leaks() -> Value {
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 7);
    let pressure: Vec<f64> = (0..400).map(|_| ((50.0 + 5.0 * rng.normal()) * 10.0).round() / 10.0).collect();
    let state: Vec<&str> =
        pressure.iter().map(|p| if rng.uniform() < 1.0 / (1.0 + (-(p - 60.0) / 3.0).exp()) { "Leak" } else { "Good" }).collect();
    json!([classes("State", &state), column("Pressure", &pressure), column("Hour", &noise(&mut rng, 400))])
}

#[test]
fn a_tree_of_noise_offers_no_rules() {
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 12);
    let (mut asked, mut offered) = (0, 0);
    for seed in 0..60 {
        // As many of each class, and columns that say nothing: the hardest case.
        let y: Vec<&str> = (0..80).map(|i| ["Good", "Bad"][i * 7 % 80 / 40]).collect();
        let mut columns = vec![classes("Part", &y)];
        columns.extend((0..5).map(|j| column(&format!("X{j}"), &noise(&mut rng, 80))));
        let (output, [en, es]) = grown(&Value::Array(columns), json!({ "size": "smallest", "seed": seed }));
        if output["nodes"].as_array().unwrap().len() == 1 {
            continue;
        }
        asked += 1;
        let sold = en.contains("for you to use");
        offered += usize::from(sold);
        assert_eq!(sold, en.contains("take the rule that matters most"), "{en}");
        assert_eq!(sold, es.contains("para que las uses"), "{es}");
        assert_eq!(sold, es.contains("toma la regla que más te importe"), "{es}");
        if !sold {
            let first = |text: &str, start: &str| assert!(text.lines().any(|line| line.starts_with(start)), "{text}");
            first(&en, "The short answer: ");
            first(&es, "La respuesta corta: ");
        }
    }
    assert!(asked >= 25 && offered <= 4, "{offered} of {asked}");
}

#[test]
fn classes_counted_alike_are_told_by_their_rows() {
    let columns = leaks();
    for change in [json!({ "prior": "equal" }), json!({ "prior": "given", "priors": [3.0, 1.0] })] {
        let (output, [en, es]) = grown(&columns, change);
        let judged = &output["tested"]["table"];
        let good = judged[0][0].as_f64().unwrap() + judged[0][1].as_f64().unwrap();
        assert!(en.contains(&format!("always answering Good would be right {good} times")), "{en}");
        assert!(en.contains(&format!("the rarest answer, it caught {}", judged[1][1])), "{en}");
        // Each rule gives how many of the rows like that were what it answers.
        let mut told = 0;
        for node in output["nodes"].as_array().unwrap().iter().filter(|node| node["question"].is_null()) {
            let own = &node["counts"][node["class"].as_u64().unwrap() as usize];
            told += usize::from(en.contains(&format!("{own} of the {} rows like that were", node["count"])));
            told += usize::from(es.contains(&format!("eran {own} de las {} filas así", node["count"])));
        }
        assert!(told >= 4, "{en}");
        // One column never asked about, in the singular.
        assert!(es.contains("Nunca pregunta por Hour, que no aportó nada que pudiera usar"), "{es}");
    }
    let (_, [en, es]) = forest(&columns, json!({ "prior": "equal", "minLeaf": 20, "event": "Leak" }));
    assert!(en.contains("score for Leak") && en.contains("A score is not how often that happens"), "{en}");
    assert!(es.contains("puntuación de los árboles para Leak") && !es.contains("la probabilidad de Leak"), "{es}");
    assert!(!en.contains("the chance of Leak") && en.contains("always answering Good would be right"), "{en}");
}

#[test]
fn a_tree_judged_on_one_batch_is_not_sold() {
    // Four batches, one of them held back: how far batches differ cannot be told.
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 4);
    let batch: Vec<f64> = (0..80).map(|i| (i / 20 + 1) as f64).collect();
    let x = noise(&mut rng, 80);
    let y: Vec<f64> = x.iter().map(|x| if *x > 50.0 { 12.0 } else { 10.0 } + 0.3 * rng.normal()).collect();
    let columns = json!([column("Strength", &y), column("Pressure", &x), column("Batch", &batch)]);
    let change = json!({ "continuous": [1], "groups": 2, "validation": "held", "share": 0.2, "folds": 3 });
    let (output, [en, es]) = grown(&columns, change);
    assert_eq!(output["gain"]["error"], Value::Null, "{output}");
    assert!(!en.contains("for you to use") && !es.contains("para que las uses"), "{en}\n{es}");
}

#[test]
fn a_step_is_not_a_peak() {
    // Pressures below 58 leak, and nothing else.
    let mut rng = Noise(0x9e37_79b9_7f4a_7c15 ^ 58);
    let pressure = |rng: &mut Noise| -> Vec<f64> { (0..200).map(|_| ((60.0 + 5.0 * rng.normal()) * 10.0).round() / 10.0).collect() };
    for _ in 0..8 {
        let of = pressure(&mut rng);
        let state: Vec<&str> = of.iter().map(|p| if (*p < 58.0) != (rng.uniform() < 0.1) { "Leak" } else { "Good" }).collect();
        let columns = json!([classes("State", &state), column("Pressure", &of), column("Hour", &noise(&mut rng, 200))]);
        let (_, [en, es]) = forest(&columns, json!({ "event": "Leak" }));
        assert!(en.contains("the chance of Leak falls from") && !en.contains("does not simply rise or fall with Pressure"), "{en}");
        assert!(es.contains("la probabilidad de Leak baja") && !es.contains("no sube ni baja sin más con Pressure"), "{es}");
    }
    // A true peak stays one.
    let of = pressure(&mut rng);
    let y: Vec<f64> = of.iter().map(|p| 20.0 - (p - 60.0).abs() + 0.5 * rng.normal()).collect();
    let (_, [en, _]) = forest(&json!([column("Strength", &y), column("Pressure", &of)]), json!({}));
    assert!(en.contains("does not simply rise or fall with Pressure"), "{en}");
}
