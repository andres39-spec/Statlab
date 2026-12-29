//! The Learn site's articles, Markdown, charts and pages, as v1's `src/site/site.test.ts` checked
//! them.

use serde_json::{Value, json};
use statlab_site::Lang;
use statlab_site::articles::{Article, Library, check_articles, parse_article, tool_links};
use statlab_site::charts::{CHART_TYPES, draw_chart, render_chart};
use statlab_site::markdown::{Faq, RenderOptions, anchor_for, render_article};
use statlab_site::site::{ArticleSource, Site, build_site};

/// An article's front matter, with these fields in place of the defaults.
fn front(fields: &[(&str, &str)]) -> String {
    let mut all = vec![
        ("title", "Xbar-R chart: how to make and read one"),
        ("description", "What an Xbar-R chart shows and how to read it."),
        ("slug", "xbar-r-chart"),
        ("category", "control-charts"),
        ("tools", "stat.control-charts.subgroups.xbar-r"),
        ("related", ""),
        ("updated", "2026-12-02"),
    ];
    for (key, value) in fields {
        match all.iter_mut().find(|(k, _)| k == key) {
            Some(field) => field.1 = value,
            None => all.push((key, value)),
        }
    }
    let lines: Vec<String> = all.iter().map(|(k, v)| format!("{k}: {v}")).collect();
    format!("---\n{}\n---\n", lines.join("\n"))
}

fn error(id: &str, lang: Lang, text: &str) -> String {
    parse_article(id, lang, text).unwrap_err().0
}

#[test]
fn parse_article_reads_the_front_matter_keeping_colons_in_the_title_and_the_body() {
    let article = parse_article("xbar-r-chart", Lang::En, &format!("{}\nBody text.\n", front(&[("related", "a, b ,c")]))).unwrap();
    assert_eq!(article.title, "Xbar-R chart: how to make and read one");
    assert_eq!(article.slug, "xbar-r-chart");
    assert_eq!(article.category, "control-charts");
    assert_eq!(article.tools, ["stat.control-charts.subgroups.xbar-r"]);
    assert_eq!(article.related, ["a", "b", "c"]);
    assert_eq!(article.body, "Body text.");
}

#[test]
fn parse_article_accepts_windows_line_endings() {
    let text = front(&[]).replace('\n', "\r\n") + "Body";
    assert_eq!(parse_article("x", Lang::En, &text).unwrap().body, "Body");
}

#[test]
fn parse_article_names_the_file_and_the_problem() {
    assert!(error("x", Lang::Es, "No front matter").contains("content/learn/es/x.md: missing front matter"));
    assert!(error("x", Lang::En, &front(&[("category", "cooking")])).contains("unknown category \"cooking\""));
    assert!(error("x", Lang::En, &front(&[("slug", "Not A Slug")])).contains("slug \"Not A Slug\""));
    assert!(error("x", Lang::En, &front(&[("updated", "today")])).contains("\"updated\" must be YYYY-MM-DD"));
    assert!(error("x", Lang::En, &front(&[("title", "")])).contains("\"title\" is empty"));
}

fn article(id: &str, lang: Lang) -> Article {
    parse_article(id, lang, &front(&[("slug", id), ("tools", "")])).unwrap()
}

#[test]
fn check_articles_accepts_a_complete_set() {
    let spanish = Article { slug: "a-es".into(), ..article("a", Lang::Es) };
    assert_eq!(check_articles(&[article("a", Lang::En), spanish]), Vec::<String>::new());
}

#[test]
fn check_articles_finds_missing_translations_clashing_slugs_unknown_tools_and_broken_related_ids() {
    let problems = check_articles(&[
        Article { related: vec!["nope".into(), "a".into()], ..article("a", Lang::En) },
        article("a", Lang::Es),
        Article { slug: "a".into(), tools: vec!["stat.nothing".into()], ..article("b", Lang::En) },
    ]);
    assert_eq!(
        problems,
        [
            "b: missing the es version",
            "en/b: slug \"a\" is also used by a",
            "en/a: related article \"nope\" does not exist",
            "en/a: lists itself as related",
            "en/b: unknown tool \"stat.nothing\"",
        ]
    );
}

#[test]
fn the_library_orders_a_language_by_category_topic_guides_first_then_by_title() {
    let descriptive = vec!["stat.basic.descriptive".to_owned()];
    let library = Library::new(vec![
        Article { category: "capability".into(), title: "Z".into(), ..article("z", Lang::En) },
        Article { category: "spc".into(), title: "Tool".into(), tools: descriptive.clone(), ..article("t", Lang::En) },
        Article { category: "spc".into(), title: "Guide".into(), ..article("g", Lang::En) },
        Article { category: "spc".into(), title: "Another tool".into(), tools: descriptive, ..article("a", Lang::En) },
    ]);
    let ids: Vec<&str> = library.in_lang(Lang::En).iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["g", "a", "t", "z"]);
}

#[test]
fn tool_links_link_each_tool_in_each_language_to_the_article_that_covers_it_most_closely() {
    let (tool, other) = ("stat.control-charts.subgroups.xbar-r", "stat.control-charts.subgroups.xbar-s");
    let read = |id: &str, lang: Lang, tools: &str, title: &str| {
        parse_article(id, lang, &front(&[("slug", id), ("tools", tools), ("title", title)])).unwrap()
    };
    let links = tool_links(&[
        read("subgroup-charts", Lang::En, &format!("{tool}, {other}"), "Subgroup charts"),
        read("xbar-r-chart", Lang::En, tool, "Xbar-R chart"),
        read("xbar-r-chart", Lang::Es, tool, "Gráfica Xbar-R"),
    ]);
    let of = |id: &str| -> Vec<(Lang, String, String)> {
        links.iter().find(|(t, _)| t == id).unwrap().1.iter().map(|(lang, link)| (*lang, link.path.clone(), link.title.clone())).collect()
    };
    assert_eq!(
        of(tool),
        [
            (Lang::En, "/learn/xbar-r-chart/".to_owned(), "Xbar-R chart".to_owned()),
            (Lang::Es, "/es/aprende/xbar-r-chart/".to_owned(), "Gráfica Xbar-R".to_owned())
        ]
    );
    assert_eq!(of(other), [(Lang::En, "/learn/subgroup-charts/".to_owned(), "Subgroup charts".to_owned())]);
}

fn render(markdown: &str, lang: Lang) -> statlab_site::markdown::RenderedArticle {
    let resolve = |id: &str| (id == "what-is-spc").then(|| "/learn/what-is-spc/".to_owned());
    let title_of = |_: &str| None;
    render_article(markdown, &RenderOptions { lang, resolve: &resolve, title_of: &title_of })
}

#[test]
fn render_article_resolves_learn_and_app_links_in_the_article_language() {
    let rendered = render("See [SPC](learn:what-is-spc#why) and [open StatLab](app:).", Lang::En);
    assert!(rendered.html.contains("<a href=\"/learn/what-is-spc/#why\">SPC</a>"), "{}", rendered.html);
    assert!(rendered.html.contains("<a href=\"/\">open StatLab</a>"));
    assert_eq!(rendered.links, ["what-is-spc"]);
}

#[test]
fn render_article_reports_broken_links_and_charts_together() {
    let markdown = ["[x](learn:missing)", "[y](other.html)", "```chart", "{\"type\": \"pie\"}", "```", "Text after."].join("\n");
    let rendered = render(&markdown, Lang::En);
    assert_eq!(
        rendered.problems,
        [
            "link to unknown article \"missing\"".to_owned(),
            "link \"other.html\" must be learn:<id>, app:, https:// or #anchor".to_owned(),
            format!("chart 1: \"type\" must be one of {}", CHART_TYPES.join(", ")),
        ]
    );
    assert!(rendered.html.contains("Text after."));
}

#[test]
fn render_article_renders_formulas_charts_and_scrollable_tables_and_anchors_headings() {
    let markdown = [
        "## Cómo funciona",
        "```formula",
        "UCL = x̄ + A₂R̄ < 3",
        "```",
        "```chart",
        "{\"type\": \"run\", \"title\": \"Run chart\", \"y\": [1, 2, 3]}",
        "```",
        "| a | b |",
        "| - | - |",
        "| 1 | 2 |",
    ]
    .join("\n");
    let html = render(&markdown, Lang::Es).html;
    for part in [
        "<h2 id=\"como-funciona\">Cómo funciona</h2>",
        "<div class=\"formula\"><code>UCL = x̄ + A₂R̄ &lt; 3</code></div>",
        "<figure class=\"chart\"><svg",
        "<figcaption>Run chart</figcaption>",
        "<div class=\"table-wrap\"><table>",
    ] {
        assert!(html.contains(part), "{part}\n{html}");
    }
}

#[test]
fn render_article_says_once_what_an_orange_point_means() {
    let chart = "```chart\n{\"type\": \"control\", \"title\": \"T\", \"y\": [1, 2, 3], \"center\": 2, \"ucl\": 9, \"lcl\": 0, \"flags\": [null, null, \"2\"]}\n```\n\n";
    let html = render(&chart.repeat(2), Lang::Es).html;
    assert_eq!(count(&html, "class=\"demo__key\""), 1);
    assert!(html.contains("Naranja: dentro de los límites"));
    assert!(!render("```chart\n{\"type\": \"run\", \"title\": \"T\", \"y\": [1, 2]}\n```", Lang::En).html.contains("demo__key"));
}

#[test]
fn render_article_renders_demos_numbered_on_the_page_and_reports_bad_ones() {
    let block = |spec: Value| format!("```demo\n{spec}\n```");
    let markdown = [
        block(json!({ "type": "normal-area", "title": "Area" })),
        block(json!({ "type": "spinner", "title": "T" })),
        block(json!({ "type": "control-shift", "title": "T", "shift": 5 })),
        block(json!({ "type": "correlation", "title": "r", "r": 0.8 })),
    ]
    .join("\n\n");
    let rendered = render(&markdown, Lang::En);
    assert_eq!(rendered.demos, 2);
    assert!(rendered.html.contains("<figure class=\"demo demo--normal-area\" id=\"demo-1\""));
    assert!(rendered.html.contains("<figure class=\"demo demo--correlation\" id=\"demo-4\""));
    assert_eq!(
        rendered.problems,
        [
            "demo 2: \"type\" must be one of control-shift, xbar-subgroup, capability, normal-area, sample-means, correlation",
            "demo 3: \"shift\" must be a number from -3 to 3 in steps of 0.1",
        ]
    );
}

#[test]
fn render_article_collects_the_frequently_asked_questions_as_plain_text() {
    let markdown = [
        "Intro.",
        "## Frequently asked questions",
        "### Why n − 1?",
        "Because the mean is **estimated**.",
        "",
        "Second paragraph.",
        "### What is SE Mean?",
        "The standard error.",
        "## Later section",
        "Not an answer.",
    ]
    .join("\n");
    assert_eq!(
        render(&markdown, Lang::En).faq,
        [
            Faq { question: "Why n − 1?".into(), answer: "Because the mean is estimated. Second paragraph.".into() },
            Faq { question: "What is SE Mean?".into(), answer: "The standard error.".into() },
        ]
    );
}

#[test]
fn anchors_are_readable() {
    assert_eq!(anchor_for("Errores comunes"), "errores-comunes");
    assert_eq!(anchor_for("X̄ and R: <em>why</em>?"), "x-and-r-why");
}

fn svg_in(spec: &Value, lang: Lang) -> String {
    render_chart(&spec.to_string(), lang, "c1").unwrap_or_else(|error| panic!("{}: {spec}", error.0)).0
}

fn svg(spec: Value) -> String {
    svg_in(&spec, Lang::En)
}

fn fails(spec: Value, message: &str) {
    let error = render_chart(&spec.to_string(), Lang::En, "c1").unwrap_err().0;
    assert!(error.contains(message), "{error} lacks {message}");
}

fn count(text: &str, pattern: &str) -> usize {
    text.matches(pattern).count()
}

/// The value of `name` in each element that has `marker` in its opening tag.
fn attributes_where(svg: &str, marker: &str, name: &str) -> Vec<String> {
    svg.split('<')
        .filter(|element| element.contains(marker))
        .map(|element| {
            let tag = &element[..element.find('>').unwrap_or(element.len())];
            let at = tag.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("{name} in {tag}")) + name.len() + 3;
            tag[at..at + tag[at..].find('"').unwrap()].to_owned()
        })
        .collect()
}

/// The text of each element that has `marker` in its opening tag.
fn texts_where(svg: &str, marker: &str) -> Vec<String> {
    svg.split('<').filter(|element| element.contains(marker)).map(|element| element[element.find('>').unwrap() + 1..].to_owned()).collect()
}

#[test]
fn render_chart_draws_a_control_chart_with_points_beyond_the_limits_in_red() {
    let out = svg(json!({ "type": "control", "title": "I chart", "y": [10, 11, 15, 10, 4], "center": 10, "ucl": 14, "lcl": 6 }));
    assert!(out.contains("<title id=\"c1\">I chart</title>"));
    assert!(out.contains("role=\"img\""));
    assert_eq!(count(&out, "class=\"c-out\""), 2);
    assert_eq!(count(&out, "class=\"c-point\""), 3);
    assert!(out.contains("UCL=14"));
    assert!(
        svg_in(&json!({ "type": "control", "title": "I", "y": [1, 2], "center": 1.5, "ucl": 3, "lcl": 0 }), Lang::Es).contains("LCS=3")
    );
}

#[test]
fn render_chart_accepts_limits_that_vary_from_point_to_point() {
    let out = svg(
        json!({ "type": "control", "title": "P chart", "y": [0.1, 0.3, 0.12], "center": 0.12, "ucl": [0.2, 0.25, 0.22], "lcl": [0.04, null, 0.02] }),
    );
    assert_eq!(count(&out, "class=\"c-out\""), 1);
}

#[test]
fn render_chart_draws_every_type() {
    let specs = [
        json!({ "type": "run", "title": "T", "y": [3, 1, 2, 5] }),
        json!({ "type": "histogram", "title": "T", "values": [1, 2, 2, 3, 3, 3, 4, 4, 5], "lsl": 0.5, "usl": 5.5, "target": 3 }),
        json!({ "type": "pareto", "title": "T", "categories": ["Scratch", "Dent", "Other"], "counts": [20, 8, 2] }),
        json!({ "type": "bar", "title": "T", "categories": ["A", "B"], "values": [3, -1] }),
        json!({ "type": "scatter", "title": "T", "x": [1, 2, 3], "y": [2, 4, 7], "fit": true }),
        json!({ "type": "lines", "title": "T", "x": ["Low", "High"], "series": [{ "name": "A", "y": [1, 2] }, { "name": "B", "y": [2, 1] }] }),
        json!({ "type": "boxplot", "title": "T", "groups": [{ "name": "A", "values": [1, 2, 3, 4, 5, 6, 60] }, { "name": "B", "values": [2, 3, 4] }] }),
        json!({ "type": "curve", "title": "T", "mean": 5, "sd": 2, "from": 3, "xMin": 0, "xMax": 12 }),
    ];
    for spec in &specs {
        let out = svg(spec.clone());
        let open = &out[..out.find('>').unwrap()];
        assert!(out.starts_with("<svg ") && open.contains("viewBox=\"0 0 640 "), "{open}");
        assert!(!out.contains("NaN"), "{spec}");
    }
    assert!(svg(specs[4].clone()).contains("class=\"c-fit\""));
    // A boxplot's outlier is not a point past a control limit, so it is not red.
    assert_eq!(count(&svg(specs[6].clone()), "class=\"c-outlier\""), 1);
    assert_eq!(count(&svg(specs[6].clone()), "class=\"c-out\""), 0);
}

#[test]
fn render_chart_draws_exactly_the_bins_an_article_asks_for_equal_from_the_minimum_to_the_maximum() {
    // Counts 3, 1, 2, 2 in four bins of width 1 from 0 to 4 (the maximum falls in the last bin).
    let out = svg(json!({ "type": "histogram", "title": "T", "values": [0, 0.2, 0.9, 1.5, 2.1, 2.9, 3.5, 4], "bins": 4 }));
    assert_eq!(count(&out, "class=\"c-bar\""), 4);
    let heights: Vec<f64> = attributes_where(&out, "class=\"c-bar\"", "height").iter().map(|h| h.parse().unwrap()).collect();
    assert!((heights[0] / heights[1] - 3.0).abs() < 0.05);
    assert!((heights[2] - heights[3]).abs() < 5e-6);
    assert!((heights[2] / heights[1] - 2.0).abs() < 0.05);
}

fn height(svg: &str) -> f64 {
    attributes_where(svg, "svg ", "viewBox")[0].split(' ').nth(3).unwrap().parse().unwrap()
}

#[test]
fn render_chart_makes_room_for_long_category_names() {
    // Few names go on lines of their own words; many are turned.
    let few = svg(
        json!({ "type": "pareto", "title": "T", "categories": ["Misaligned label on carton", "Short shot", "Flash", "Sink mark"], "counts": [9, 5, 1, 1] }),
    );
    assert!(!few.contains("rotate(-35") && few.contains(">carton</text>"), "{few}");
    assert_eq!(height(&few), 314.0);
    let names: Vec<String> = (0..9).map(|i| format!("Gauge calibration {i}")).collect();
    let many = svg(json!({ "type": "bar", "title": "T", "categories": names, "values": [9, 8, 7, 6, 5, 4, 3, 2, 1] }));
    assert!((340.0..420.0).contains(&height(&many)), "{}", height(&many));
    assert!(many.contains("rotate(-35"));
}

#[test]
fn render_chart_puts_the_points_of_lines_at_the_numbers_they_are_labelled_with() {
    let places = |x: Value| -> Vec<f64> {
        let y: Vec<usize> = (0..x.as_array().unwrap().len()).collect();
        let out = svg(json!({ "type": "lines", "title": "T", "x": x, "series": [{ "y": y }] }));
        attributes_where(&out, "c-series-point", "cx").iter().map(|v| v.parse().unwrap()).collect()
    };
    let at = places(json!(["10 MPa", "20 MPa", "50 MPa"]));
    assert!((at[2] - at[0] - 4.0 * (at[1] - at[0])).abs() < 0.5, "{at:?}");
    // Names, mixed units and numbers in no order stay one step apart.
    for x in [json!(["Low", "Middle", "High"]), json!(["10 s", "20 min", "50 h"]), json!(["10", "50", "20"])] {
        let at = places(x);
        assert!((at[2] - at[0] - 2.0 * (at[1] - at[0])).abs() < 0.3, "{at:?}");
    }
}

#[test]
fn render_chart_draws_the_lines_bars_are_judged_against() {
    let out = svg(
        json!({ "type": "bar", "title": "T", "categories": ["A", "B"], "values": [3, 5], "lines": [{ "value": 8, "label": "Takt 8 s" }] }),
    );
    assert_eq!(count(&out, "class=\"c-limit\""), 1);
    assert!(out.contains(">Takt 8 s</text>"));
    // The axis reaches the line, above every bar.
    let y: f64 = attributes_where(&out, "class=\"c-limit\"", "y1")[0].parse().unwrap();
    assert!((16.0..100.0).contains(&y), "{y}");
    fails(json!({ "type": "bar", "title": "T", "categories": ["A"], "values": [3], "lines": 8 }), "\"lines\" must be a list");
}

#[test]
fn render_chart_shows_a_fitted_line_whole_and_names_limits_as_asked() {
    // The line starts at -1.6, below the lowest point.
    let out = svg(json!({ "type": "scatter", "title": "T", "x": [0, 1, 2, 3, 10], "y": [0, 0, 0, 0, 10], "fit": true }));
    let path = &attributes_where(&out, "class=\"c-fit\"", "d")[0];
    let bottom: f64 = attributes_where(&out, "class=\"c-axis\"", "y1")[0].parse().unwrap();
    for point in path[1..].split('L') {
        let y: f64 = point.split(' ').nth(1).unwrap().parse().unwrap();
        assert!((16.0..=bottom).contains(&y), "{path} against {bottom}");
    }
    let out =
        svg(json!({ "type": "control", "title": "T", "y": [1, 2, 3], "center": 0.1, "ucl": 9, "lcl": 0, "limitNames": ["UDL", "LDL"] }));
    assert!(out.contains(">UDL=9</text>") && out.contains(">LDL=0</text>") && !out.contains("UCL"));
    // The center line and the lower limit nearly meet, but not their labels.
    let labels: Vec<f64> = attributes_where(&out, "class=\"c-limit-label\"", "y").iter().map(|y| y.parse().unwrap()).collect();
    assert!(labels.windows(2).all(|w| w[1] - w[0] >= 12.9), "{labels:?}");
}

#[test]
fn render_chart_explains_what_is_wrong_with_a_description() {
    assert!(render_chart("{oops", Lang::En, "c").is_err());
    fails(json!({ "type": "run", "y": [1, 2] }), "\"title\" is required");
    fails(json!({ "type": "control", "title": "T", "y": [1, 2] }), "\"center\" is required");
    fails(json!({ "type": "control", "title": "T", "y": [1, "x"], "center": 1 }), "\"y\" must be a list of at least 2 numbers");
    fails(json!({ "type": "pareto", "title": "T", "categories": ["a"], "counts": [1, 2] }), "same length");
    fails(json!({ "type": "scatter", "title": "T", "x": [1, 2], "y": [1, 2, 3] }), "same length");
}

#[test]
fn render_chart_escapes_text() {
    assert!(
        svg(json!({ "type": "bar", "title": "A < B & \"C\"", "categories": ["<x>"], "values": [1] }))
            .contains("A &lt; B &amp; &quot;C&quot;")
    );
}

#[test]
fn render_chart_labels_flagged_points_on_a_control_chart_and_splits_it_into_phases() {
    let out = svg(json!({
        "type": "control", "title": "I chart", "y": [10, 11, 9, 12, 13], "center": 10, "ucl": 14, "lcl": 6,
        "flags": [null, null, null, "2", "2,3"], "divider": 3, "phases": ["Baseline", "New"],
    }));
    // Both flagged points are inside the limits, so neither is red.
    assert_eq!(count(&out, "class=\"c-out\""), 0);
    assert_eq!(count(&out, "class=\"c-pattern\""), 2);
    assert_eq!(count(&out, "class=\"c-point\""), 3);
    for part in [">2,3</text>", "class=\"c-divider\"", ">Baseline</text>", ">New</text>"] {
        assert!(out.contains(part), "{part}");
    }
}

#[test]
fn render_chart_keeps_a_control_chart_axis_wide_enough_for_y_min_and_y_max() {
    let ticks = |spec: &Value| -> Vec<f64> {
        texts_where(&svg(spec.clone()), "class=\"c-tick\"")
            .into_iter()
            .zip(attributes_where(&svg(spec.clone()), "class=\"c-tick\"", "text-anchor"))
            .filter(|(_, anchor)| anchor == "end")
            .map(|(text, _)| text.parse().unwrap())
            .collect()
    };
    let base = json!({ "type": "control", "title": "I", "y": [10, 11, 9], "center": 10, "ucl": 12, "lcl": 8 });
    assert!(ticks(&base).into_iter().fold(f64::INFINITY, f64::min) > 5.0);
    let mut wide = base.clone();
    wide["yMin"] = json!(0);
    wide["yMax"] = json!(20);
    let wide = ticks(&wide);
    assert!(wide.iter().copied().fold(f64::INFINITY, f64::min) <= 0.0);
    assert!(wide.iter().copied().fold(f64::NEG_INFINITY, f64::max) >= 20.0);
}

#[test]
fn render_chart_draws_a_histogram_with_a_normal_curve_markers_and_a_least_x_range() {
    let values = [9.6, 9.8, 9.9, 10.0, 10.0, 10.1, 10.2, 10.4];
    let out = svg(
        json!({ "type": "histogram", "title": "T", "values": values, "normal": { "mean": 10, "sd": 0.25 }, "markers": [{ "value": 10, "label": "μ" }], "xMin": 9, "xMax": 11 }),
    );
    for part in ["class=\"c-curve\"", "class=\"c-marker\"", ">μ</text>", ">9.0</text>"] {
        assert!(out.contains(part), "{part}");
    }
    assert!(svg(json!({ "type": "histogram", "title": "T", "values": values, "normal": true })).contains("class=\"c-curve\""));
}

#[test]
fn render_chart_shades_the_area_under_a_normal_curve_and_labels_its_probability() {
    let out = svg(json!({ "type": "curve", "title": "T", "mean": 0, "sd": 1, "from": -1, "to": 1 }));
    assert!(out.contains("class=\"c-area\""));
    assert!(out.contains(">68.27%</text>"));
    assert_eq!(count(&out, "class=\"c-bound\""), 2);
    assert!(out.contains("Density"));
    assert!(svg(json!({ "type": "curve", "title": "T", "mean": 0, "sd": 1, "from": 1.96 })).contains(">2.50%</text>"));
    assert!(svg(json!({ "type": "curve", "title": "T", "mean": 0, "sd": 1, "to": -6 })).contains(">&lt;0.01%</text>"));
    assert!(svg_in(&json!({ "type": "curve", "title": "T", "mean": 10, "sd": 2 }), Lang::Es).contains("Densidad"));
}

#[test]
fn draw_chart_draws_from_an_object_and_can_point_to_a_description() {
    let spec = statlab_data::json::parse(r#"{"type": "run", "title": "T", "y": [1, 2]}"#).unwrap();
    let (out, _) = draw_chart(&spec, Lang::En, "c9", Some("summary-1")).unwrap();
    assert!(out.contains("aria-labelledby=\"c9\" aria-describedby=\"summary-1\""));
}

#[test]
fn render_chart_explains_what_is_wrong_with_the_newer_fields() {
    let control = |extra: Value| {
        let mut spec = json!({ "type": "control", "title": "T", "y": [1, 2, 3], "center": 2 });
        for (key, value) in extra.as_object().unwrap() {
            spec[key] = value.clone();
        }
        spec
    };
    fails(control(json!({ "flags": ["1"] })), "\"flags\" must be a list of 3 labels or nulls");
    fails(control(json!({ "divider": 3 })), "\"divider\" must be a whole number from 1 to 2");
    fails(control(json!({ "phases": ["A", "B"] })), "\"phases\" needs a \"divider\"");
    fails(control(json!({ "yMin": 5, "yMax": 1 })), "\"yMin\" must be less than \"yMax\"");
    fails(
        json!({ "type": "histogram", "title": "T", "values": [1, 2], "normal": { "mean": 1 } }),
        "\"normal\" needs a \"mean\" and a positive \"sd\"",
    );
    fails(json!({ "type": "curve", "title": "T", "mean": 0, "sd": 0 }), "\"sd\" must be a number more than zero");
    fails(json!({ "type": "curve", "title": "T", "sd": 1 }), "\"mean\" is required");
    fails(json!({ "type": "curve", "title": "T", "mean": 0, "sd": 1, "from": 2, "to": 1 }), "\"from\" must not be more than \"to\"");
}

fn source(lang: Lang, id: &str, text: String) -> ArticleSource {
    ArticleSource { lang, id: id.into(), text }
}

fn sources() -> Vec<ArticleSource> {
    vec![
        source(
            Lang::En,
            "what-is-spc",
            format!(
                "{}Intro.\n\n## Frequently asked questions\n\n### Is it hard?\n\nNo.",
                front(&[
                    ("title", "SPC explained"),
                    ("slug", "what-is-spc"),
                    ("category", "spc"),
                    ("tools", ""),
                    ("related", "xbar-r-chart")
                ])
            ),
        ),
        source(
            Lang::Es,
            "what-is-spc",
            format!(
                "{}Intro. [Gráfica](learn:xbar-r-chart)",
                front(&[
                    ("title", "CEP explicado"),
                    ("slug", "que-es-cep"),
                    ("category", "spc"),
                    ("tools", ""),
                    ("related", "xbar-r-chart")
                ])
            ),
        ),
        source(Lang::En, "xbar-r-chart", format!("{}See [SPC](learn:what-is-spc).", front(&[]))),
        source(
            Lang::Es,
            "xbar-r-chart",
            format!("{}Mira [CEP](learn:what-is-spc).", front(&[("slug", "grafica-xbarra-r"), ("title", "Gráfica Xbarra-R")])),
        ),
    ]
}

fn file<'a>(site: &'a Site, name: &str) -> &'a str {
    site.files.iter().find(|f| f.file_name == name).map_or("", |f| f.source.as_str())
}

fn site() -> Site {
    build_site(&sources(), &[], "/assets/learn.css", "2026-12-02", None)
}

#[test]
fn build_site_writes_a_page_per_article_and_language_the_hubs_404_sitemap_and_robots_txt() {
    let site = site();
    assert_eq!(site.problems, Vec::<String>::new());
    let mut names: Vec<&str> = site.files.iter().map(|f| f.file_name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "404.html",
            "es/aprende/grafica-xbarra-r/index.html",
            "es/aprende/index.html",
            "es/aprende/que-es-cep/index.html",
            "learn/index.html",
            "learn/what-is-spc/index.html",
            "learn/xbar-r-chart/index.html",
            "robots.txt",
            "sitemap.xml",
        ]
    );
}

#[test]
fn build_site_ends_every_page_with_the_licenses_and_a_disclaimer_in_its_language() {
    let site = site();
    assert!(file(&site, "learn/xbar-r-chart/index.html").contains("<a href=\"/licenses/\">Open-source licenses</a>"));
    assert!(file(&site, "learn/xbar-r-chart/index.html").contains("not professional advice"));
    assert!(file(&site, "es/aprende/index.html").contains("<a href=\"/licenses/\">Licencias de código abierto</a>"));
    assert!(file(&site, "es/aprende/index.html").contains("sin garantía"));
}

#[test]
fn build_site_links_each_page_to_its_translation_and_to_articles_in_its_own_language() {
    let site = site();
    let es = file(&site, "es/aprende/grafica-xbarra-r/index.html");
    for part in [
        "<html lang=\"es\">",
        "<link rel=\"canonical\" href=\"https://statlab.cc/es/aprende/grafica-xbarra-r/\">",
        "hreflang=\"en\" href=\"https://statlab.cc/learn/xbar-r-chart/\"",
        "hreflang=\"x-default\" href=\"https://statlab.cc/learn/xbar-r-chart/\"",
        "<a href=\"/es/aprende/que-es-cep/\">CEP</a>",
        "href=\"/learn/xbar-r-chart/\" hreflang=\"en\" lang=\"en\">English</a>",
    ] {
        assert!(es.contains(part), "{part}");
    }
}

#[test]
fn build_site_shows_where_each_tool_is_in_the_menus_and_whether_it_works_yet() {
    let site = site();
    let en = file(&site, "learn/xbar-r-chart/index.html");
    assert!(en.contains("Stat › Control Charts › Variables charts for subgroups › Xbar-R chart"));
    assert!(en.contains("Available now"));
    assert!(file(&site, "es/aprende/grafica-xbarra-r/index.html").contains("Disponible"));
    assert!(!file(&site, "learn/what-is-spc/index.html").contains("class=\"toolbox\""));
}

#[test]
fn build_site_describes_each_page_for_search_engines() {
    let site = site();
    let page = file(&site, "learn/what-is-spc/index.html");
    const OPEN: &str = "<script type=\"application/ld+json\">";
    let data: Vec<Value> =
        page.split(OPEN).skip(1).map(|rest| serde_json::from_str(&rest[..rest.find("</script>").unwrap()]).unwrap()).collect();
    let types: Vec<&str> = data.iter().map(|d| d["@type"].as_str().unwrap()).collect();
    assert_eq!(types, ["Article", "BreadcrumbList", "FAQPage"]);
    assert_eq!(
        data[2]["mainEntity"][0],
        json!({ "@type": "Question", "name": "Is it hard?", "acceptedAnswer": { "@type": "Answer", "text": "No." } })
    );
    assert!(page.contains("<title>SPC explained | StatLab</title>"));
    assert!(page.contains("<meta property=\"og:type\" content=\"article\">"));
}

#[test]
fn build_site_lists_every_page_in_the_sitemap_with_its_translations() {
    let site = site();
    let xml = file(&site, "sitemap.xml");
    assert!(xml.contains("<loc>https://statlab.cc/es/aprende/que-es-cep/</loc><lastmod>2026-12-02</lastmod>"));
    assert_eq!(count(xml, "<url>"), 7);
    assert!(file(&site, "robots.txt").contains("Sitemap: https://statlab.cc/sitemap.xml"));
}

#[test]
fn build_site_loads_the_demo_script_only_on_pages_with_a_demo() {
    let mut sources = sources();
    sources[2].text.push_str("\n\n```demo\n{\"type\": \"normal-area\", \"title\": \"Area\"}\n```");
    let site = build_site(&sources, &[], "/c.css", "2026-12-02", Some("/assets/learn-demos.js"));
    assert_eq!(site.problems, Vec::<String>::new());
    assert!(file(&site, "learn/xbar-r-chart/index.html").contains("<script type=\"module\" src=\"/assets/learn-demos.js\"></script>"));
    assert!(file(&site, "learn/xbar-r-chart/index.html").contains("<figure class=\"demo demo--normal-area\""));
    assert!(!file(&site, "learn/what-is-spc/index.html").contains("learn-demos"));
    assert!(!file(&site, "es/aprende/grafica-xbarra-r/index.html").contains("learn-demos"));
}

#[test]
fn build_site_reports_what_keeps_the_site_from_building() {
    let mut sources = sources();
    sources[3] = source(Lang::Es, "xbar-r-chart", format!("{}[x](learn:nope)", front(&[("slug", "g")])));
    let broken = build_site(&sources, &[], "/c.css", "2026-12-02", None);
    assert_eq!(broken.problems, ["es/xbar-r-chart: link to unknown article \"nope\""]);
}
