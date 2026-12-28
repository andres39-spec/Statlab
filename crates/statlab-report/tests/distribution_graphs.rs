//! The views and drawings of Graph › Distribution plot and Graph › Probability plot, as v1's
//! `src/analyses/distributionGraphs.test.ts` checked them, from results built here (their numbers
//! are held to the references in `distribution_plot` and `probability_plot` of statlab-engine).

mod common;

use common::{checks, en, es, point, view, with};
use serde_json::{Value, json};
use statlab_core::distributions::{binomial_pdf, normal_inv, normal_pdf};
use statlab_report::charts::shapes::{ColorRole, Kind};
use statlab_report::i18n::Lang;
use statlab_report::scripts::probability_plot::TABLE_PERCENTS;
use statlab_report::views::distribution_plot::format_probability;

fn normal_curve() -> Value {
    let (mean, sd) = (0.0, 1.0);
    let mut x: Vec<f64> = (0..401).map(|i| mean + sd * (-4.0 + 8.0 * f64::from(i) / 400.0)).collect();
    // The cuts are in the grid, as the Python puts them there.
    x.push(mean - 1.96 * sd);
    x.push(mean + 1.96 * sd);
    x.sort_by(f64::total_cmp);
    let y: Vec<f64> = x.iter().map(|v| normal_pdf(*v, mean, sd).unwrap()).collect();
    json!({ "id": "normal", "values": [mean, sd], "discrete": false, "x": x, "y": y, "mean": mean, "sd": sd })
}

fn both() -> Value {
    json!({ "kind": "distribution-plot", "curves": [normal_curve()],
        "shade": { "by": "x", "area": "both", "values": [-1.96, 1.96], "cuts": [-1.96, 1.96], "probability": 0.0499957902964, "pieces": [0.0249978951482, 0.0249978951482] } })
}

fn first_curve(change: Value) -> Value {
    with(&both(), json!({ "curves": [with(&normal_curve(), change)] }))
}

#[test]
fn the_distribution_plot_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&both()));
    assert!(!checks(&with(&both(), json!({ "shade": with(&both()["shade"], json!({ "cuts": [] })) }))));
    assert!(!checks(&first_curve(json!({ "id": "cauchy" }))));
    assert!(!checks(&with(&both(), json!({ "curves": [] }))));
    // A normal curve saved with its mean alone once drew "standard deviation = NaN" or threw.
    assert!(!checks(&first_curve(json!({ "values": [0] }))));
    assert!(!checks(&first_curve(json!({ "values": [0, 1, 2] }))));
}

#[test]
fn the_distribution_plot_shades_both_tails_labels_the_cuts_and_gives_each_tails_probability() {
    let shown = en(&both());
    assert_eq!(shown.tables[0].rows, [["Normal, mean = 0, standard deviation = 1", "0", "1"]]);
    assert_eq!(shown.captions[1].as_deref(), Some("Shaded area"));
    assert_eq!(shown.tables[1].rows, [["P(X ≤ -1.96)", "0.0250"], ["P(X ≥ 1.96)", "0.0250"], ["Both tails", "0.0500"]]);
    assert_eq!(
        shown.explain[1],
        "The shaded area is the probability of a value of -1.96 or less, or of 1.96 or more: 0.0500 in all, 0.0250 in the left tail and 0.0250 in the right."
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("shaded").len(), 2);
    assert_eq!(graph.shapes("cut").len(), 2);
    assert_eq!(graph.texts("cut-label"), ["-1.96", "1.96"]);
    assert_eq!(graph.texts("probability"), ["0.0250", "0.0250"]);
    assert_eq!(graph.texts("subtitle"), ["Normal, mean = 0, standard deviation = 1"]);
    assert!(graph.label.contains("P(X ≤ -1.96) = 0.0250"), "{}", graph.label);
    // The shaded tails lie outside the cuts, under the curve.
    let xs = |shape: &&statlab_report::charts::shapes::Shape| match &shape.kind {
        Kind::Polygon { points, .. } => points.iter().map(|p| p[0]).collect::<Vec<_>>(),
        _ => panic!("{shape:?}"),
    };
    let cut_x = |shape: &&statlab_report::charts::shapes::Shape| match shape.kind {
        Kind::Line { x1, .. } => x1,
        _ => panic!("{shape:?}"),
    };
    let (shaded, cuts) = (graph.shapes("shaded"), graph.shapes("cut"));
    assert!((xs(&shaded[0]).into_iter().fold(f64::NEG_INFINITY, f64::max) - cut_x(&cuts[0])).abs() < 5e-7);
    assert!((xs(&shaded[1]).into_iter().fold(f64::INFINITY, f64::min) - cut_x(&cuts[1])).abs() < 5e-7);
}

#[test]
fn the_distribution_plot_names_the_cut_for_a_probability_and_draws_counts_as_bars_with_the_tail_highlighted() {
    let x: Vec<f64> = (0..11).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|k| binomial_pdf(*k, 10.0, 0.3).unwrap()).collect();
    let result = json!({ "kind": "distribution-plot",
        "curves": [{ "id": "binomial", "values": [10, 0.3], "discrete": true, "x": x, "y": y, "mean": 3, "sd": 2.1_f64.sqrt() }],
        "shade": { "by": "probability", "area": "right", "values": [0.05], "cuts": [6], "probability": 0.0473489874, "pieces": [0.0473489874] } });
    let shown = en(&result);
    assert_eq!(
        shown.explain[1],
        "The right tail with probability 0.0500 starts at 6: P(X ≥ 6) = 0.0473. Counts go in whole steps, so a tail rarely holds exactly the probability asked for: each tail is the largest one that does not exceed its share."
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("shaded").len(), 5);
    assert_eq!(graph.shapes("bar").len(), 6);
    assert_eq!(graph.shapes("bar")[0].tip.as_deref(), Some("P(X = 0) = 0.0282"));
    // The shaded bars are solid, the others lightly filled.
    assert!(graph.shapes("shaded").iter().all(|shape| matches!(shape.kind, Kind::Rect { fill: Some(ColorRole::Box), .. })));
    assert!(graph.shapes("bar").iter().all(|shape| matches!(shape.kind, Kind::Rect { fill: Some(ColorRole::BoxFill), .. })));
    assert!(graph.key.as_deref().unwrap().contains("Each bar shows the probability of that value."));
    assert_eq!(shown.glossary, ["Probability", "Tail"]);
}

#[test]
fn the_distribution_plot_overlays_several_distributions_with_a_key_and_stars_a_mean_that_does_not_exist() {
    let t1 = json!({ "id": "t", "values": [1], "discrete": false, "x": [-5, 0, 5], "y": [0.012, std::f64::consts::FRAC_1_PI, 0.012], "mean": null, "sd": null });
    let shown = en(&json!({ "kind": "distribution-plot", "curves": [normal_curve(), t1], "shade": null }));
    assert_eq!(shown.tables.len(), 1);
    assert_eq!(shown.tables[0].rows[1], ["t, degrees of freedom = 1", "*", "*"]);
    assert!(shown.explain[0].contains("The graph overlays 2 distributions"));
    assert!(shown.explain[0].contains("A mean or standard deviation shown as * does not exist"));
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("legend").len(), 2);
    assert!(graph.drawing.height > 380.0);
    assert!(graph.shapes("subtitle").is_empty());
}

#[test]
fn the_distribution_plot_speaks_spanish_with_decimal_commas() {
    let middle =
        with(&both(), json!({ "shade": with(&both()["shade"], json!({ "area": "middle", "probability": 0.95, "pieces": [0.95] })) }));
    let shown = es(&middle);
    assert_eq!(shown.tables[1].rows, [["P(-1,96 ≤ X ≤ 1,96)", "0,9500"]]);
    assert_eq!(shown.explain[1], "El área sombreada es la probabilidad de un valor de -1,96 a 1,96: P(-1,96 ≤ X ≤ 1,96) = 0,9500.");
}

#[test]
fn small_probabilities_are_written_with_significant_digits() {
    assert_eq!(format_probability(0.000287, point()), "0.000287");
    assert_eq!(format_probability(2.87e-9, point()), "2.87e-9");
    assert_eq!(format_probability(0.999999, point()), ">0.9999");
    assert_eq!(format_probability(0.0, point()), "0");
}

/// A column as the Python returns it, for a fitted Weibull or normal.
fn column(name: &str, sorted: &[f64], line: &dyn Fn(f64) -> f64, params: &[f64], ad: f64, p: Value) -> Value {
    let n = sorted.len() as f64;
    let line_percents: Vec<f64> = (0..181).map(|i| 100.0 * (0.5 + 0.5 * ((-4.5 + f64::from(i) * 0.05) * 0.8).tanh())).collect();
    let map = |scale: f64| line_percents.iter().map(|q| line(*q) * scale).collect::<Vec<_>>();
    let percentiles: Vec<Value> = TABLE_PERCENTS
        .iter()
        .map(
            |percent| json!({ "percent": percent, "value": line(*percent), "lower": line(*percent) * 0.8, "upper": line(*percent) * 1.25 }),
        )
        .collect();
    json!({
        "name": name, "decimals": 1, "n": sorted.len(), "missing": 1, "problem": null, "params": params, "ad": ad, "p": p, "sorted": sorted,
        "percent": (0..sorted.len()).map(|i| 100.0 * (i as f64 + 1.0 - 0.3) / (n + 0.4)).collect::<Vec<_>>(),
        "line": { "percent": line_percents, "fit": map(1.0), "lower": map(0.8), "upper": map(1.25) },
        "percentiles": percentiles,
    })
}

fn weibull_line(p: f64) -> f64 {
    100.0 * (-(-p / 100.0).ln_1p()).powf(1.0 / 2.0)
}

fn weibull() -> Value {
    let bad = with(
        &column("Bad", &[0.0, 3.0, 5.0], &weibull_line, &[], 0.0, Value::Null),
        json!({ "problem": "nonpositive", "params": [], "ad": null, "line": null, "percentiles": [] }),
    );
    json!({ "kind": "probability-plot", "distribution": "weibull", "level": 95, "columns": [
        column("Hours", &[12.0, 30.0, 45.0, 60.0, 80.0, 95.0, 110.0, 140.0, 170.0, 230.0], &weibull_line, &[2.0, 100.0], 0.214, Value::Null),
        bad,
    ] })
}

#[test]
fn the_probability_plot_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&weibull()));
    assert!(!checks(&with(&weibull(), json!({ "distribution": "gamma" }))));
    assert!(!checks(&with(&weibull(), json!({ "columns": [with(&weibull()["columns"][0], json!({ "params": [2] }))] }))));
}

#[test]
fn the_probability_plot_tabulates_a_weibull_fit_without_a_p_value_on_log_axes_with_the_confidence_band() {
    let shown = en(&weibull());
    assert_eq!(shown.tables.len(), 2);
    assert_eq!(shown.captions[0].as_deref(), Some("Fitted Weibull distribution"));
    assert_eq!(shown.tables[0].head, ["Variable", "N", "N*", "Shape", "Scale", "AD"]);
    assert_eq!(shown.tables[0].rows, [["Hours", "10", "1", "2.0000", "100.000", "0.214"], ["Bad", "3", "1", "*", "*", "*"]]);
    assert_eq!(shown.captions[1].as_deref(), Some("Fitted percentiles of Hours, with 95% confidence intervals"));
    assert_eq!(shown.tables[1].head, ["Percent", "Percentile", "Lower", "Upper"]);
    assert_eq!(shown.tables[1].rows[2], ["10", "32.459", "25.967", "40.574"]);
    assert_eq!(shown.graphs.len(), 1);
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("point").len(), 10);
    for part in ["fit", "lower", "upper"] {
        assert!(!graph.shapes(part).is_empty(), "{part}");
    }
    // Values on a log scale: 1-2-5 ticks; percents on the Weibull scale.
    let (x_ticks, y_ticks) = (graph.texts("x-tick"), graph.texts("y-tick"));
    for tick in ["10", "20", "50", "100", "200"] {
        assert!(x_ticks.contains(&tick.to_owned()), "{tick}: {x_ticks:?}");
    }
    for tick in ["1", "10", "50", "90", "99"] {
        assert!(y_ticks.contains(&tick.to_owned()), "{tick}: {y_ticks:?}");
    }
    // Every line stays inside the plot.
    for shape in &graph.drawing.shapes {
        if let Kind::Path { points, .. } = &shape.kind {
            assert!(points.iter().all(|p| p[0] >= 0.0));
        }
    }
    for words in [
        "For the 10 values of Hours, the fitted Weibull distribution has shape 2.0000 and scale 100.000.",
        "StatLab gives the Anderson-Darling statistic (0.214) without a p-value",
        "By the fit, 10% of values fall below 32.459 and half below 83.255",
    ] {
        assert!(shown.explain[0].contains(words), "{words}\n{}", shown.explain[0]);
    }
    assert_eq!(
        shown.explain[1],
        "Bad has values at or below 0, which a Weibull distribution cannot produce, so it was not fitted. Try the normal distribution, or shift the values above 0 with Calc › Calculator."
    );
    assert_eq!(shown.glossary, ["Weibull", "AD", "Percentile", "Confidence interval", "Plotting position"]);
}

#[test]
fn the_probability_plot_gives_the_normals_p_value_and_leaves_the_band_out_without_a_confidence_level() {
    let normal_line = |p: f64| 410.8 + 7.51 * normal_inv(p / 100.0, 0.0, 1.0).unwrap();
    let tensile = [398.0, 400.0, 406.0, 406.0, 409.0, 409.0, 414.0, 414.0, 415.0, 417.0, 420.0, 422.0];
    let result = json!({ "kind": "probability-plot", "distribution": "normal", "level": null, "columns": [
        column("Tensile", &tensile, &normal_line, &[410.8, 7.51], 0.198, json!({ "value": 0.858, "bound": null })),
    ] });
    let shown = view(&result, point(), Lang::Es);
    assert_eq!(shown.captions[0].as_deref(), Some("Distribución normal ajustada"));
    assert_eq!(shown.tables[0].head, ["Variable", "N", "N*", "Media", "Desv. est.", "AD", "Valor p"]);
    assert_eq!(shown.tables[0].rows[0].last().unwrap(), "0.858");
    assert_eq!(shown.tables[1].head, ["Porcentaje", "Percentil"]);
    let graph = &shown.graphs[0];
    assert!(graph.shapes("lower").is_empty());
    assert_eq!(graph.shapes("fit").len(), 1);
    assert!(shown.explain[0].contains("El valor p de Anderson-Darling es 0.858, mayor que 0,05"), "{}", shown.explain[0]);
    assert!(shown.explain[0].contains("Con menos de 20 valores"));
}
