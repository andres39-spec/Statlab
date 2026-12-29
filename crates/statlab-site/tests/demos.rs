//! The Learn pages' interactive demos, as v1's `src/site/demos.test.ts` checked them.

use serde_json::{Value, json};
use statlab_site::Lang;
use statlab_site::demos::{DEMO_TYPES, DemoView, Slider, Values, format_list, format_points, parse_demo, render_demo};
use std::collections::BTreeMap;

fn examples() -> Vec<(&'static str, Value)> {
    vec![
        (
            "control-shift",
            json!({ "type": "control-shift", "title": "Fill weight after a change", "mean": 500, "sigma": 1.2, "unit": "g" }),
        ),
        ("xbar-subgroup", json!({ "type": "xbar-subgroup", "title": "Subgroup size and the Xbar chart" })),
        ("capability", json!({ "type": "capability", "title": "Shaft diameter", "lsl": 24.95, "usl": 25.05, "unit": "mm" })),
        ("normal-area", json!({ "type": "normal-area", "title": "Area under the normal curve" })),
        ("sample-means", json!({ "type": "sample-means", "title": "Means of samples from a skewed population", "unit": "min" })),
        ("correlation", json!({ "type": "correlation", "title": "Correlation and the least-squares line" })),
    ]
}

fn html(spec: &Value, lang: Lang, id: &str) -> String {
    render_demo(&spec.to_string(), lang, id).unwrap_or_else(|error| panic!("{}: {spec}", error.0)).0
}

fn fails(text: &str, message: &str) {
    let error = parse_demo(text).err().unwrap_or_else(|| panic!("{text} parsed")).0;
    assert!(error.contains(message), "{error} lacks {message}");
}

#[test]
fn parse_demo_knows_every_type() {
    let examples = examples();
    assert_eq!(DEMO_TYPES.to_vec(), examples.iter().map(|(kind, _)| *kind).collect::<Vec<_>>());
    for (_, spec) in examples {
        assert!(!parse_demo(&spec.to_string()).unwrap().title.is_empty());
    }
}

#[test]
fn parse_demo_explains_what_is_wrong_with_a_demo_block() {
    let json = |spec: Value| spec.to_string();
    fails("{oops", "not valid JSON");
    fails("[1]", "must be a JSON object");
    fails(&json(json!({ "type": "spinner", "title": "T" })), &format!("\"type\" must be one of {}", DEMO_TYPES.join(", ")));
    fails(&json(json!({ "type": "capability" })), "\"title\" is required");
    fails(
        &json(json!({ "type": "capability", "title": "T", "lsI": 1 })),
        "unknown setting \"lsI\" for a capability demo; the settings are",
    );
    fails(&json(json!({ "type": "capability", "title": "T", "lsl": 10, "usl": 9 })), "\"lsl\" must be less than \"usl\"");
    fails(&json(json!({ "type": "capability", "title": "T", "lsl": 9, "usl": 11, "mean": 12 })), "\"mean\" must be a number from 9 to 11");
    fails(&json(json!({ "type": "capability", "title": "T", "sigma": -1 })), "\"sigma\" must be a number more than 0");
    fails(&json(json!({ "type": "control-shift", "title": "T", "shift": 4 })), "\"shift\" must be a number from -3 to 3 in steps of 0.1");
    fails(
        &json(json!({ "type": "control-shift", "title": "T", "shift": 1.25 })),
        "\"shift\" must be a number from -3 to 3 in steps of 0.1",
    );
    fails(
        &json(json!({ "type": "control-shift", "title": "T", "drift": 0.015 })),
        "\"drift\" must be a number from 0 to 0.2 in steps of 0.01",
    );
    fails(&json(json!({ "type": "control-shift", "title": "T", "seed": 1.5 })), "\"seed\" must be a whole number from 0 to 4294967295");
    fails(&json(json!({ "type": "control-shift", "title": "T", "unit": 3 })), "\"unit\" must be text");
    fails(&json(json!({ "type": "xbar-subgroup", "title": "T", "n": 11 })), "\"n\" must be a whole number from 2 to 10");
    fails(&json(json!({ "type": "xbar-subgroup", "title": "T", "shift": 0 })), "\"shift\" must not be 0");
    fails(&json(json!({ "type": "normal-area", "title": "T", "lower": 2, "upper": 1 })), "\"lower\" must not be more than \"upper\"");
    fails(&json(json!({ "type": "normal-area", "title": "T", "min": 5, "max": 1 })), "\"min\" must be less than \"max\"");
    fails(&json(json!({ "type": "sample-means", "title": "T", "n": 0 })), "\"n\" must be a whole number from 1 to 50");
    fails(&json(json!({ "type": "correlation", "title": "T", "r": 1 })), "\"r\" must be a number from -0.95 to 0.95 in steps of 0.05");
    fails(&json(json!({ "type": "correlation", "title": "T", "r": 0.82 })), "\"r\" must be a number from -0.95 to 0.95 in steps of 0.05");
    fails(
        &json(json!({ "type": "normal-area", "title": "T", "lower": -1.9600001 })),
        "\"lower\" has more decimals than its slider can show",
    );
}

fn start(spec: Value) -> BTreeMap<&'static str, Slider> {
    parse_demo(&spec.to_string()).unwrap().sliders(Lang::En).into_iter().map(|s| (s.name, s)).collect()
}

#[test]
fn every_slider_starts_exactly_where_the_settings_put_it_with_finer_steps_when_they_need_them() {
    let z = start(json!({ "type": "normal-area", "title": "T", "lower": -1.96, "upper": 1.96 }));
    assert_eq!([z["lower"].value, z["upper"].value, z["lower"].step], [-1.96, 1.96, 0.02]);
    assert!(
        html(&json!({ "type": "normal-area", "title": "T", "lower": -1.96, "upper": 1.96 }), Lang::En, "d")
            .contains("P(−1.96 ≤ X ≤ 1.96) = 0.9500 (95.00%)")
    );
    // The default bounds (mean ± sd) and mean sit on the grid from min = mean − 4 sd, whatever the sd.
    let odd = start(json!({ "type": "normal-area", "title": "T", "mean": 500, "sd": 1.23 }));
    assert_eq!([odd["mean"].value, odd["sd"].value, odd["lower"].value, odd["upper"].value], [500.0, 1.23, 498.77, 501.23]);
    // The default mean (the middle of the specification) and σ (tolerance/8, Cp = 1.33) for an awkward tolerance.
    let cap = start(json!({ "type": "capability", "title": "T", "lsl": 0, "usl": 0.13 }));
    assert_eq!([cap["mean"].value, cap["sigma"].value], [0.065, 0.01625]);
    let given = start(json!({ "type": "capability", "title": "T", "lsl": 24.95, "usl": 25.05, "mean": 25.0137, "sigma": 0.0125 }));
    assert_eq!(given["mean"].value, 25.0137);
    for slider in z.values().chain(odd.values()).chain(cap.values()).chain(given.values()) {
        assert!((slider.max - slider.min) / slider.step <= 5000.0, "{}", slider.name);
    }
}

#[test]
fn a_normal_area_demo_shows_its_mean_and_bounds_with_the_decimals_of_their_slider() {
    let spec = json!({ "type": "normal-area", "title": "T", "mean": 500, "sd": 1.2, "lower": 498, "upper": 502, "min": 495, "max": 505, "unit": "g" });
    assert!(
        html(&spec, Lang::En, "d")
            .contains("For a normal distribution with mean 500.0 g and σ = 1.200 g, P(498.0 ≤ X ≤ 502.0) = 0.9044 (90.44%).")
    );
}

#[test]
fn render_demo_draws_every_type_in_both_languages_with_sliders_a_summary_and_no_nan() {
    for (kind, spec) in examples() {
        for lang in [Lang::En, Lang::Es] {
            let (out, title) = render_demo(&spec.to_string(), lang, "demo-1").unwrap();
            assert_eq!(title, spec["title"].as_str().unwrap());
            let head = format!("<figure class=\"demo demo--{kind}\" id=\"demo-1\" data-lang=\"{}\" data-demo=\"", lang.code());
            assert!(out.starts_with(&head), "{}", &out[..200]);
            let rest = &out[head.len()..];
            assert!(rest.find("\">").is_some_and(|end| end > 0 && !rest[..end].contains('"')));
            for part in [
                "<svg class=\"chart__svg\"",
                "role=\"img\" aria-labelledby=\"demo-1-chart\" aria-describedby=\"demo-1-summary\"",
                "<p class=\"demo__summary\" id=\"demo-1-summary\" aria-live=\"polite\">",
                "<div class=\"demo__controls\" role=\"group\"",
            ] {
                assert!(out.contains(part), "{kind}: {part}");
            }
            let controls = &out[out.find("<div class=\"demo__controls\"").unwrap()..];
            assert!(controls[..controls.find('>').unwrap()].ends_with(" hidden"));
            let ranges = out.matches("<input type=\"range\"").count();
            assert_eq!(ranges, out.matches("<output ").count());
            assert_eq!(ranges, out.matches("<label for=\"demo-1-").count());
            for word in ["NaN", "undefined", "Infinity"] {
                assert!(!out.contains(word), "{kind}: {word}");
            }
        }
    }
}

#[test]
fn render_demo_labels_the_controls_and_values_in_the_page_language() {
    let spec = &examples()[0].1;
    let (en, es) = (html(spec, Lang::En, "d"), html(spec, Lang::Es, "d"));
    assert!(en.contains(">Mean shift</label>"));
    assert!(es.contains(">Desplazamiento de la media</label>"));
    assert!(en.contains("UCL="));
    for part in ["LCS=", "LCI=", ">Restablecer</button>", "aria-label=\"Ajustes de la demostración\""] {
        assert!(es.contains(part), "{part}");
    }
}

#[test]
fn render_demo_gives_each_slider_its_range_step_value_and_a_readable_value_with_units() {
    let out = html(&json!({ "type": "control-shift", "title": "T", "shift": 1.5 }), Lang::En, "d");
    assert!(out.contains(
        "<input type=\"range\" id=\"d-shift\" name=\"shift\" min=\"-3\" max=\"3\" step=\"0.1\" value=\"1.5\" aria-valuetext=\"+1.5σ\">"
    ));
    assert!(out.contains("<output for=\"d-shift\" id=\"d-shift-value\" aria-live=\"off\">+1.5σ</output>"));
}

#[test]
fn render_demo_renders_the_same_markup_every_time() {
    for (_, spec) in examples() {
        assert_eq!(html(&spec, Lang::En, "x"), html(&spec, Lang::En, "x"));
    }
}

#[test]
fn render_demo_escapes_text() {
    let out = html(&json!({ "type": "normal-area", "title": "A < B & \"C\"", "unit": "<mm>" }), Lang::En, "d");
    assert!(out.contains("A &lt; B &amp; &quot;C&quot;"));
    assert!(!out.contains("<mm>"));
}

fn view(spec: Value, values: &[(&str, f64)], lang: Lang) -> DemoView {
    let demo = parse_demo(&spec.to_string()).unwrap();
    let mut all: Values = demo.sliders(lang).into_iter().map(|s| (s.name.to_owned(), s.value)).collect();
    for (name, value) in values {
        all.insert((*name).to_owned(), *value);
    }
    demo.view(&all, lang, "d").unwrap_or_else(|error| panic!("{}", error.0))
}

fn stat(view: &DemoView, label: &str) -> Option<String> {
    view.stats.iter().find(|s| s.label == label).map(|s| s.value.clone())
}

/// Whether `text` has `prefix` followed by a list of point numbers (digits, dashes, commas, spaces
/// and "and") and a full stop.
fn names_points(text: &str, prefix: &str) -> bool {
    text.match_indices(prefix).any(|(at, _)| {
        let rest = &text[at + prefix.len()..];
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        rest.find('.').is_some_and(|end| {
            end > 0 && rest[..end].replace("and", "").chars().all(|c| c.is_ascii_digit() || matches!(c, '–' | ',' | ' '))
        })
    })
}

#[test]
fn control_shift_the_default_process_is_stable_and_a_shift_fires_the_tests_on_the_new_points() {
    let spec = || json!({ "type": "control-shift", "title": "T" });
    assert!(view(spec(), &[], Lang::En).summary.contains("No test fires"));
    let shifted = view(spec(), &[("shift", 2.0)], Lang::En);
    let summary = &shifted.summary;
    assert!(names_points(summary, "Test 1 (a point beyond a control limit) fires on point"), "{summary}");
    assert!(!names_points(summary, "Test 3"), "{summary}");
    assert!(names_points(summary, "Test 2 (9 points in a row on one side of the center line) fires on points "), "{summary}");
    assert!(shifted.svg.contains("class=\"c-flag\""));
    assert!(shifted.svg.contains("class=\"c-flag c-flag--pattern\""));
    assert!(
        view(spec(), &[("shift", 2.0)], Lang::Es)
            .summary
            .contains("La prueba 2 (9 puntos seguidos del mismo lado de la línea central) se activa en los puntos")
    );
    assert!(view(spec(), &[], Lang::Es).summary.contains("Ninguna prueba se activa"));
}

#[test]
fn xbar_subgroup_larger_subgroups_tighten_the_limits_and_catch_the_shift() {
    let spec = || json!({ "type": "xbar-subgroup", "title": "T" });
    assert!(view(spec(), &[("n", 2.0)], Lang::En).summary.contains("0 of the 10 subgroups after the shift fall beyond a limit"));
    let ten = view(spec(), &[("n", 10.0)], Lang::En);
    assert!(ten.summary.contains("6 of the 10 subgroups after the shift fall beyond a limit"));
    assert!(ten.summary.contains("56% chance"));
    assert_eq!(stat(&ten, "A₂").as_deref(), Some("0.308"));
    assert!(view(spec(), &[("n", 10.0)], Lang::Es).summary.contains("6 de los 10 subgrupos después del cambio caen fuera de un límite"));
}

/// The heights of a chart's points of a class, and of its limits, as drawn (down the page).
fn heights(svg: &str, class: &str) -> Vec<f64> {
    let circle = format!("<circle class=\"{class}\"");
    svg.split(&circle).skip(1).map(|rest| rest.split("cy=\"").nth(1).unwrap().split('"').next().unwrap().parse().unwrap()).collect()
}

fn limits(svg: &str) -> [f64; 2] {
    let drawn: Vec<f64> = svg
        .split("<path class=\"c-limit\" d=\"M")
        .skip(1)
        .map(|rest| rest.split('H').next().unwrap().split(' ').nth(1).unwrap().parse().unwrap())
        .collect();
    drawn.try_into().unwrap()
}

#[test]
fn only_points_seen_past_a_limit_are_red_wherever_the_sliders_are() {
    let past = |y: f64, [ucl, lcl]: [f64; 2]| y < ucl || y > lcl;
    // The articles' subgroup chart at every size: each red point is drawn past a limit by enough
    // to see, a third of its own width, and no other point is.
    let spec = || json!({ "type": "xbar-subgroup", "title": "T", "mean": 25, "sigma": 0.01, "shift": 1, "unit": "mm" });
    for n in 2..=10 {
        let svg = view(spec(), &[("n", f64::from(n))], Lang::En).svg;
        let at = limits(&svg);
        for y in heights(&svg, "c-out") {
            assert!(y < at[0] - 1.0 || y > at[1] + 1.0, "n = {n}: {y} against {at:?}");
        }
        assert!(heights(&svg, "c-point").iter().all(|y| !past(*y, at)), "n = {n}");
        assert!(heights(&svg, "c-pattern").is_empty());
    }
    let spec = || json!({ "type": "control-shift", "title": "T", "mean": 500, "sigma": 1.2, "unit": "g" });
    let mut patterns = 0;
    for shift in -6..=6 {
        for drift in 0..=4 {
            let settings = [("shift", f64::from(shift) / 2.0), ("drift", f64::from(drift) / 20.0)];
            let svg = view(spec(), &settings, Lang::En).svg;
            let at = limits(&svg);
            // Drawn heights are rounded to a tenth, so a point may share its limit's.
            assert!(heights(&svg, "c-out").iter().all(|y| *y <= at[0] || *y >= at[1]), "{settings:?}");
            assert!(heights(&svg, "c-point").iter().all(|y| !past(*y, at)), "{settings:?}");
            let inside = heights(&svg, "c-pattern");
            assert!(inside.iter().all(|y| !past(*y, at)), "{settings:?}");
            patterns += inside.len();
        }
    }
    assert!(patterns > 100);
}

#[test]
fn control_chart_demos_say_what_their_colors_mean() {
    for (kind, spec) in examples() {
        for lang in [Lang::En, Lang::Es] {
            let entries = html(&spec, lang, "d").matches("class=\"demo__dot ").count();
            assert_eq!(
                entries,
                [("control-shift", 2), ("xbar-subgroup", 1)].iter().find(|(k, _)| *k == kind).map_or(0, |(_, n)| *n),
                "{kind}"
            );
        }
    }
}

#[test]
fn capability_cp_and_cpk_from_the_process_pp_and_ppk_from_the_parts_ppm_from_the_normal_model() {
    let spec = || json!({ "type": "capability", "title": "T", "lsl": 9, "usl": 11 });
    let centered = view(spec(), &[("mean", 10.0), ("sigma", 0.25)], Lang::En);
    assert_eq!(stat(&centered, "Cp").as_deref(), Some("1.33"));
    assert_eq!(stat(&centered, "Cpk").as_deref(), Some("1.33"));
    assert_eq!(stat(&centered, "Expected PPM").as_deref(), Some("63.3"));
    let off = view(spec(), &[("mean", 10.5), ("sigma", 0.25)], Lang::En);
    assert_eq!(stat(&off, "Cpk").as_deref(), Some("0.67"));
    assert_eq!(stat(&off, "Expected PPM").as_deref(), Some("22,750"));
    assert!(off.summary.contains("Cpk is lower than Cp because the mean is 0.50 from the middle of the specification"));
    assert!(view(spec(), &[("mean", 10.0), ("sigma", 0.25)], Lang::Es).summary.contains("partes por millón"));
}

#[test]
fn normal_area_the_probability_between_the_bounds_with_z_scores() {
    let spec = || json!({ "type": "normal-area", "title": "T" });
    // A value is snapped to its slider's step before it is drawn (v1 drew it as given), so ±1.96
    // needs the finer step that a demo starting there gets.
    let fine = json!({ "type": "normal-area", "title": "T", "lower": -1.96, "upper": 1.96 });
    let v = view(fine, &[("mean", 0.0), ("sd", 1.0), ("lower", -1.96), ("upper", 1.96)], Lang::En);
    assert!(v.summary.contains("P(−1.96 ≤ X ≤ 1.96) = 0.9500 (95.00%)"), "{}", v.summary);
    assert!(v.svg.contains(">95.00%</text>"));
    assert!(view(spec(), &[("lower", 1.0), ("upper", -1.0)], Lang::En).summary.contains("P(−1.00 ≤ X ≤ 1.00) = 0.6827"));
    assert!(view(spec(), &[], Lang::Es).summary.contains("Para una distribución normal con media 0.00 y σ = 1.00"));
}

#[test]
fn sample_means_the_spread_of_the_means_follows_the_standard_error() {
    let spec = || json!({ "type": "sample-means", "title": "T" });
    assert!(view(spec(), &[("n", 4.0)], Lang::En).summary.contains("the standard error σ/√n = 10.0/√4 = 5.00"));
    assert!(view(spec(), &[("n", 25.0)], Lang::En).summary.contains("the standard error σ/√n = 10.0/√25 = 2.00"));
    assert!(view(spec(), &[("n", 25.0)], Lang::Es).summary.contains("el error estándar σ/√n = 10.0/√25 = 2.00"));
}

#[test]
fn correlation_r_and_r_squared_with_the_direction() {
    let spec = || json!({ "type": "correlation", "title": "T" });
    assert_eq!(
        view(spec(), &[("r", 0.8)], Lang::En).summary,
        "r = 0.80: as X increases, Y tends to increase. R² = 0.64, so the least-squares line explains 64% of the variation in Y."
    );
    assert!(view(spec(), &[("r", -0.5)], Lang::En).summary.contains("r = −0.50: as X increases, Y tends to decrease."));
    assert!(view(spec(), &[("r", 0.0)], Lang::En).summary.contains("r = 0.00: Y does not tend to rise or fall with X."));
    assert!(
        view(spec(), &[("r", 0.8)], Lang::Es)
            .summary
            .contains("R² = 0.64, así que la recta de mínimos cuadrados explica el 64% de la variación de Y.")
    );
}

#[test]
fn lists_are_joined_in_each_language() {
    let list = |items: &[&str], lang| format_list(&items.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), lang);
    assert_eq!(list(&["a"], Lang::En), "a");
    assert_eq!(list(&["a", "b"], Lang::En), "a and b");
    assert_eq!(list(&["a", "b", "c"], Lang::En), "a, b, and c");
    assert_eq!(list(&["a", "b", "c"], Lang::Es), "a, b y c");
}

#[test]
fn points_are_numbered_from_1_with_runs_shortened() {
    assert_eq!(format_points(&[4], Lang::En), "point 5");
    assert_eq!(format_points(&[4, 5], Lang::En), "points 5 and 6");
    assert_eq!(format_points(&[0, 4, 5, 6, 7, 9], Lang::En), "points 1, 5–8, and 10");
    assert_eq!(format_points(&[4], Lang::Es), "el punto 5");
    assert_eq!(format_points(&[0, 4, 5, 6], Lang::Es), "los puntos 1 y 5–7");
}
