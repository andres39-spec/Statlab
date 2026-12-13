//! The views and drawings of Graph › Bar chart and Graph › Pie chart, as v1's
//! `src/analyses/categoryGraphs.test.ts` checked them, from results built here (their numbers are
//! held to Freedman, Pisani and Purves's Berkeley table and Montgomery's etch rates in
//! `category_graphs` of statlab-engine).

mod common;

use common::{Graph, checks, en, es, with};
use serde_json::{Value, json};
use statlab_report::charts::shapes::{Anchor, CATEGORY_FILLS, ColorRole, Kind, Shape};
use std::f64::consts::PI;

fn fills(graph: &Graph, part: &str) -> Vec<Option<ColorRole>> {
    graph
        .shapes(part)
        .iter()
        .map(|shape| match &shape.kind {
            Kind::Rect { fill, .. } | Kind::Circle { fill, .. } => *fill,
            Kind::Polygon { fill, .. } => Some(*fill),
            _ => None,
        })
        .collect()
}

/// A rectangle's (x, y, w, h).
fn rects(graph: &Graph, part: &str) -> Vec<(f64, f64, f64, f64)> {
    graph
        .shapes(part)
        .iter()
        .map(|shape| match shape.kind {
            Kind::Rect { x, y, w, h, .. } => (x, y, w, h),
            _ => panic!("{shape:?}"),
        })
        .collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 5e-7
}

fn base() -> Value {
    json!({ "kind": "bar-chart", "layout": "cluster", "percent": "none", "order": "alphabetical", "labels": true, "decimals": 0, "inner": null, "percents": null, "n": null, "missing": 0 })
}

fn counts() -> Value {
    with(
        &base(),
        json!({ "bars": "counts", "stat": null, "yNames": [], "categoryNames": ["Defect"], "order": "decreasing", "outer": ["Scratch", "Dent", "Burr"], "values": [[12], [7], [3]], "missing": 1 }),
    )
}

/// Montgomery, Design and Analysis of Experiments, 8th ed., Table 3.1: the etch rate's average at
/// each RF power.
fn etch() -> Value {
    with(
        &base(),
        json!({ "bars": "function", "stat": "mean", "yNames": ["Etch rate"], "categoryNames": ["Power"], "outer": ["160", "180", "200", "220"], "values": [[551.2], [587.4], [625.4], [707]], "n": [[5], [5], [5], [5]] }),
    )
}

/// Freedman, Pisani and Purves, Statistics, ch. 2 §4: 3,738 of 8,442 men and 1,494 of 4,321
/// women admitted.
fn admissions() -> Value {
    with(
        &base(),
        json!({
            "bars": "counts", "stat": null, "yNames": [], "categoryNames": ["Sex", "Decision"], "layout": "stack", "percent": "category",
            "outer": ["Men", "Women"], "inner": ["Admitted", "Rejected"],
            "values": [[3738, 4704], [1494, 2827]],
            "percents": [[3738.0 / 8442.0 * 100.0, 4704.0 / 8442.0 * 100.0], [1494.0 / 4321.0 * 100.0, 2827.0 / 4321.0 * 100.0]],
        }),
    )
}

#[test]
fn the_bar_chart_passes_the_project_file_check_when_whole_and_only_then() {
    for result in [counts(), etch(), admissions()] {
        assert!(checks(&result), "{result}");
    }
    assert!(!checks(&with(&counts(), json!({ "values": [[12], [7]] }))));
    assert!(!checks(&with(&etch(), json!({ "n": [[5], [5], [5], [-1]] }))));
    assert!(!checks(&with(&admissions(), json!({ "percents": [[44, 56]] }))));
    assert!(!checks(&with(&counts(), json!({ "layout": "overlap" }))));
}

#[test]
fn the_bar_chart_counts_the_rows_of_each_category_and_names_the_tallest_and_shortest_bars() {
    let shown = en(&counts());
    assert_eq!(shown.tables[0].head, ["Defect", "Count"]);
    assert_eq!(shown.tables[0].rows, [["Scratch", "12"], ["Dent", "7"], ["Burr", "3"]]);
    assert_eq!(
        shown.explain,
        [
            "The chart counts 22 rows in 3 categories of Defect.",
            "The tallest bar is Scratch, at 12; the shortest is Burr, at 3.",
            "1 row without a category was left out."
        ]
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Bar chart of Defect");
    // One series: outlined bars in the box colors, no legend, the value above each bar.
    assert_eq!(fills(graph, "bar"), [Some(ColorRole::BoxFill); 3]);
    assert!(graph.shapes("legend").is_empty());
    assert_eq!(graph.texts("bar-value"), ["12", "7", "3"]);
    assert_eq!(graph.shapes("bar")[0].tip.as_deref(), Some("Scratch: 12"));
    assert_eq!(graph.label, "Bar chart of Defect. Scratch 12; Dent 7; Burr 3.");
    // Bars stand on zero, in the order given, the tallest the tallest.
    let bars = rects(graph, "bar");
    let foot = bars[0].1 + bars[0].3;
    assert!(bars.iter().all(|bar| bar.1 + bar.3 == foot));
    assert!(close(bars[0].3 / bars[2].3, 12.0 / 3.0));
    assert!(bars[0].0 < bars[1].0);
    assert_eq!(shown.glossary, ["bar chart"]);
}

#[test]
fn the_bar_chart_shows_a_statistic_of_a_variable_with_the_number_of_values_behind_each_bar() {
    let shown = en(&etch());
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Bar chart of Mean of Etch rate by Power");
    assert_eq!(shown.tables[0].head, ["Power", "Mean", "N"]);
    assert_eq!(shown.tables[0].rows[3], ["220", "707.00", "5"]);
    assert_eq!(shown.explain[0], "The tallest bar is 220, at 707.00; the shortest is 160, at 551.20.");
    // A mean's bar hides the spread of the values behind it.
    assert!(shown.explain[1].contains("spread"), "{}", shown.explain[1]);
    assert_eq!(graph.shapes("bar")[0].tip.as_deref(), Some("160: 551.20, from 5 values"));
    assert_eq!(graph.texts("y-title"), ["Mean of Etch rate"]);
    // In Spanish, with a decimal comma.
    let spanish = es(&etch());
    assert_eq!(spanish.graphs[0].title, "Gráfica de barras de Media de Etch rate por Power");
    assert_eq!(spanish.tables[0].rows[0], ["160", "551,20", "5"]);
}

#[test]
fn the_bar_chart_stacks_a_second_category_with_colors_and_a_legend_as_percents_within_each_bar() {
    let shown = en(&admissions());
    assert_eq!(shown.tables[0].head, ["Sex", "Decision", "Count", "Percent within Sex"]);
    assert_eq!(
        shown.tables[0].rows,
        [
            ["Men", "Admitted", "3738", "44.3%"],
            ["Men", "Rejected", "4704", "55.7%"],
            ["Women", "Admitted", "1494", "34.6%"],
            ["Women", "Rejected", "2827", "65.4%"]
        ]
    );
    assert_eq!(shown.explain[0], "The chart counts 12763 rows in 2 categories of Sex.");
    assert_eq!(shown.explain[1], "The largest share is Women, Rejected, at 65.4%; the smallest is Women, Admitted, at 34.6%.");
    let graph = &shown.graphs[0];
    assert_eq!(graph.texts("subtitle"), ["Percent within each Sex"]);
    // Each series keeps its color in every bar, in the fixed order; the legend names them.
    let (first, second) = (Some(CATEGORY_FILLS[0]), Some(CATEGORY_FILLS[1]));
    assert_eq!(fills(graph, "bar"), [first, second, first, second]);
    assert_eq!(fills(graph, "legend"), [first, second]);
    assert_eq!(graph.texts("legend-title"), ["Decision"]);
    // Every stack reaches 100%: the two segments of a bar meet, with a 2-pixel gap between them.
    let bars = rects(graph, "bar");
    let (admitted, rejected) = (bars[0], bars[1]);
    assert!(close(admitted.1 - (rejected.1 + rejected.3), 2.0));
    assert_eq!(graph.texts("bar-value"), ["44.3%", "55.7%", "34.6%", "65.4%"]);
    assert_eq!(graph.shapes("bar")[0].tip.as_deref(), Some("Men, Admitted: 44.3% (3738)"));
    assert_eq!(graph.key.as_deref(), Some("Each stacked bar is a category’s total, split by Decision."));
    assert_eq!(shown.glossary, ["bar chart", "stacked bars", "percent within a category"]);
}

#[test]
fn the_bar_chart_reads_stacks_by_their_totals() {
    let shown = en(&with(&admissions(), json!({ "percent": "none", "percents": null })));
    assert_eq!(shown.explain[1], "The tallest stack is Men, at 8442; the shortest is Women, at 4321.");
    let bars = rects(&shown.graphs[0], "bar");
    // Each stack's height is its total: the men's is 8442 / 4321 times the women's (less the gaps).
    let height = |a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)| a.1 + a.3 - b.1 + 2.0;
    assert!(close(height(bars[0], bars[1]) / height(bars[2], bars[3]), 8442.0 / 4321.0));
}

#[test]
fn the_bar_chart_draws_no_chart_when_a_second_category_has_more_values_than_there_are_colors() {
    let inner = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let result = with(
        &admissions(),
        json!({ "layout": "cluster", "percent": "none", "inner": inner, "values": [vec![1; 8], vec![2; 8]], "percents": null }),
    );
    let shown = en(&result);
    assert!(shown.graphs.is_empty());
    assert_eq!(shown.tables[0].rows.len(), 16);
    assert!(shown.explain.last().unwrap().contains("Decision has 8 values"));
}

#[test]
fn the_bar_chart_says_so_when_there_is_nothing_to_draw() {
    let shown = en(&with(&counts(), json!({ "outer": [], "values": [], "missing": 4 })));
    assert!(shown.graphs.is_empty());
    assert_eq!(
        shown.explain,
        ["There are no bars to draw: no row has a value for every category variable.", "4 rows without a category were left out."]
    );
}

#[test]
fn the_bar_chart_draws_negative_values_below_a_zero_line() {
    let result = with(
        &base(),
        json!({ "bars": "table", "stat": null, "yNames": ["Change"], "categoryNames": ["Line"], "outer": ["L1", "L2"], "values": [[4], [-2]] }),
    );
    let shown = en(&result);
    let graph = &shown.graphs[0];
    assert_eq!(graph.shapes("zero").len(), 1);
    let bars = rects(graph, "bar");
    assert!(close(bars[0].1 + bars[0].3, bars[1].1));
}

/// The Learn article's scrap costs: 41,400 USD, short shots 43.5%, the three smallest 10.6% as
/// Other.
fn scrap() -> Value {
    let categories: Vec<Value> = [
        ("Short shots", 18000),
        ("Flash", 9600),
        ("Sink marks", 6200),
        ("Contamination", 3200),
        ("Warp", 1900),
        ("Burn marks", 1500),
        ("Color streaks", 1000),
    ]
    .iter()
    .map(|(label, count)| json!({ "label": label, "count": count, "percent": f64::from(*count) / 41400.0 * 100.0 }))
    .collect();
    let slice = |label: Value, count: i32, combined: u32| json!({ "label": label, "count": count, "percent": f64::from(count) / 41400.0 * 100.0, "combined": combined });
    json!({
        "kind": "pie-chart", "pies": "table", "categoryName": "Defect", "byName": null, "order": "decreasing", "combine": 5, "labels": "percent", "decimals": 0, "missingBy": 0,
        "charts": [{
            "variable": "Scrap cost", "group": null, "total": 41400, "missing": 0, "categories": categories,
            "slices": [slice(json!("Short shots"), 18000, 0), slice(json!("Flash"), 9600, 0), slice(json!("Sink marks"), 6200, 0), slice(json!("Contamination"), 3200, 0), slice(Value::Null, 4400, 3)],
        }],
    })
}

fn pie(group: &str, counts: &[(&str, i32)]) -> Value {
    let total: i32 = counts.iter().map(|(_, count)| count).sum();
    let categories: Vec<Value> = counts
        .iter()
        .map(|(label, count)| json!({ "label": label, "count": count, "percent": f64::from(*count) / f64::from(total) * 100.0 }))
        .collect();
    let slices: Vec<Value> = categories.iter().map(|category| with(category, json!({ "combined": 0 }))).collect();
    json!({ "variable": "Major", "group": group, "total": total, "missing": 0, "categories": categories, "slices": slices })
}

/// Freedman, Pisani and Purves's applicants to the six majors, by sex.
fn by_sex() -> Value {
    let charts = [
        pie("Men", &[("A", 825), ("B", 560), ("C", 325), ("D", 417), ("E", 191), ("F", 373)]),
        pie("Women", &[("C", 593), ("D", 375), ("E", 393), ("F", 341), ("G", 25)]),
    ];
    with(
        &scrap(),
        json!({ "pies": "counts", "categoryName": null, "byName": "Sex", "order": "alphabetical", "combine": null, "labels": "both", "missingBy": 2, "charts": charts }),
    )
}

#[test]
fn the_pie_chart_passes_the_project_file_check_when_whole_and_only_then() {
    assert!(checks(&scrap()));
    assert!(checks(&by_sex()));
    assert!(!checks(&with(&scrap(), json!({ "combine": 0 }))));
    let negative = with(&scrap()["charts"][0], json!({ "slices": [{ "label": "A", "count": -1, "percent": 1, "combined": 0 }] }));
    assert!(!checks(&with(&scrap(), json!({ "charts": [negative] }))));
}

#[test]
fn the_pie_chart_names_the_largest_slices_and_what_other_combines() {
    let shown = en(&scrap());
    assert_eq!(shown.tables[0].head, ["Defect", "Scrap cost", "Percent"]);
    assert_eq!(shown.tables[0].rows[0], ["Short shots", "18000", "43.5%"]);
    assert_eq!(shown.tables[0].rows.len(), 7);
    assert_eq!(
        shown.explain,
        [
            "Short shots is the largest slice, 43.5% of the total of 41400. Together, Short shots and Flash make up 66.7%. Other combines Warp, Burn marks and Color streaks: 10.6% together."
        ]
    );
    let graph = &shown.graphs[0];
    assert_eq!(graph.title, "Pie chart of Scrap cost");
    assert_eq!(graph.texts("subtitle"), ["Total 41400"]);
    // Categories in the fixed color order; Other in neutral grey.
    let mut expected: Vec<_> = CATEGORY_FILLS[..4].iter().map(|role| Some(*role)).collect();
    expected.push(Some(ColorRole::Muted));
    assert_eq!(fills(graph, "slice"), expected);
    let labels = graph.texts("slice-label");
    assert!(labels.contains(&"Short shots 43.5%".to_owned()), "{labels:?}");
    assert!(labels.contains(&"Other (3 categories) 10.6%".to_owned()), "{labels:?}");
    assert_eq!(graph.shapes("leader").len(), 5);
    assert_eq!(graph.label, "Pie chart of Scrap cost. Short shots 43.5%; Flash 23.2%; Sink marks 15.0%; Contamination 7.7%; Other 10.6%.");
    assert_eq!(graph.key.as_deref(), Some("The grey slice, Other, combines the smallest categories."));
    assert_eq!(shown.glossary, ["pie chart", "Other"]);
}

#[test]
fn the_pie_chart_draws_slices_from_12_oclock_clockwise_each_angle_in_proportion_to_its_share() {
    let shown = en(&scrap());
    let graph = &shown.graphs[0];
    let polygons: Vec<&Vec<[f64; 2]>> = graph
        .shapes("slice")
        .iter()
        .map(|shape| match &shape.kind {
            Kind::Polygon { points, .. } => points,
            _ => panic!("{shape:?}"),
        })
        .collect();
    let [cx, cy] = polygons[0][0];
    let angle = |[x, y]: [f64; 2]| ((x - cx).atan2(cy - y) + 2.0 * PI) % (2.0 * PI);
    // The first slice starts straight up and ends at 43.5% of the turn.
    assert!(close(angle(polygons[0][1]), 0.0));
    assert!(close(angle(*polygons[0].last().unwrap()) / (2.0 * PI), 18000.0 / 41400.0));
    // The last ends where the first began.
    assert!(close(angle(*polygons[4].last().unwrap()) / (2.0 * PI) % 1.0, 0.0));
    // Labels never overlap: on each side they are a line apart.
    let labels: Vec<&Shape> = graph.shapes("slice-label");
    for side in [Anchor::Start, Anchor::End] {
        let mut ys: Vec<f64> = labels
            .iter()
            .filter_map(|shape| match shape.kind {
                Kind::Text { y, anchor, .. } if anchor == Some(side) => Some(y),
                _ => None,
            })
            .collect();
        ys.sort_by(f64::total_cmp);
        for pair in ys.windows(2) {
            assert!(pair[1] - pair[0] >= 12.0 * 1.25 - 1e-9, "{ys:?}");
        }
    }
}

#[test]
fn the_pie_chart_gives_a_category_the_same_color_in_every_pie_and_labels_counts_and_percents() {
    let shown = en(&by_sex());
    let titles: Vec<_> = shown.graphs.iter().map(|graph| graph.title.as_str()).collect();
    assert_eq!(titles, ["Pie chart of Major, Sex = Men", "Pie chart of Major, Sex = Women"]);
    assert_eq!(shown.captions, [Some("Pie chart of Major, Sex = Men".to_owned()), Some("Pie chart of Major, Sex = Women".to_owned())]);
    let roles = |range: std::ops::Range<usize>| CATEGORY_FILLS[range].iter().map(|role| Some(*role)).collect::<Vec<_>>();
    assert_eq!(fills(&shown.graphs[0], "slice"), roles(0..6));
    // C to F keep the colors they have among the men; G, new, takes the next one.
    assert_eq!(fills(&shown.graphs[1], "slice"), roles(2..7));
    assert!(shown.graphs[0].texts("slice-label").contains(&"A 825 (30.7%)".to_owned()));
    assert_eq!(shown.explain[0], "Major, Sex = Men: A is the largest slice, 30.7% of the total of 2691. Together, A and B make up 51.5%.");
    assert!(shown.explain[1].starts_with("Major, Sex = Women: C is the largest slice, 34.3% of the total of 1727."));
    assert_eq!(shown.explain.len(), 4);
    assert_eq!(shown.explain[2], "2 rows without a value of Sex were left out.");
    assert!(shown.explain[3].to_lowercase().contains("compare"), "{}", shown.explain[3]);
}

#[test]
fn the_pie_chart_says_when_one_category_is_more_than_half_in_spanish_with_a_decimal_comma() {
    let chart = with(&pie("A", &[("Sí", 3), ("No", 1)]), json!({ "group": null, "variable": "Respuesta" }));
    let shown = es(&with(&by_sex(), json!({ "byName": null, "missingBy": 0, "charts": [chart] })));
    assert_eq!(shown.explain[0], "Sí por sí sola es más de la mitad del total de 4: 75,0%.");
    assert!(shown.graphs[0].texts("slice-label").contains(&"Sí 3 (75,0%)".to_owned()));
}

#[test]
fn the_pie_chart_draws_one_category_as_a_whole_circle_and_nothing_for_an_empty_pie() {
    let chart = with(&pie("A", &[("Pass", 12)]), json!({ "group": null }));
    let one = with(&by_sex(), json!({ "byName": null, "missingBy": 0, "charts": [chart.clone()] }));
    let shown = en(&one);
    let slices = shown.graphs[0].shapes("slice");
    assert_eq!(slices.len(), 1);
    assert!(matches!(slices[0].kind, Kind::Circle { .. }));
    let empty = with(&one, json!({ "charts": [with(&chart, json!({ "total": 0, "categories": [], "slices": [], "missing": 3 }))] }));
    let shown = en(&empty);
    assert!(shown.graphs.is_empty());
    assert_eq!(
        shown.explain,
        ["There is nothing to draw: no row has a category and a value above zero. 3 rows without a category were left out."]
    );
}

#[test]
fn the_pie_chart_draws_counts_past_where_2_pi_times_them_overflows() {
    // 2π times 9e307 is past the largest double; the sweep once came out infinite and drew points for
    // ever (the R10 gate review, in v1 too).
    let slices = |values: &[(&str, f64)]| -> (Vec<Value>, Vec<Value>) {
        let total: f64 = values.iter().map(|(_, count)| count).sum();
        let categories: Vec<Value> =
            values.iter().map(|(label, count)| json!({ "label": label, "count": count, "percent": count / total * 100.0 })).collect();
        let slices = categories.iter().map(|category| with(category, json!({ "combined": 0 }))).collect();
        (categories, slices)
    };
    let (categories, slices) = slices(&[("A", 9e307), ("B", 3e307)]);
    let chart = json!({ "variable": "Major", "group": null, "total": 1.2e308, "missing": 0, "categories": categories, "slices": slices });
    let shown = en(&with(&by_sex(), json!({ "byName": null, "missingBy": 0, "charts": [chart] })));
    let polygons: Vec<&Vec<[f64; 2]>> = shown.graphs[0]
        .shapes("slice")
        .iter()
        .map(|shape| match &shape.kind {
            Kind::Polygon { points, .. } => points,
            _ => panic!("{shape:?}"),
        })
        .collect();
    assert_eq!(polygons.len(), 2);
    let [cx, cy] = polygons[0][0];
    let angle = |[x, y]: [f64; 2]| ((x - cx).atan2(cy - y) + 2.0 * PI) % (2.0 * PI);
    assert!(close(angle(*polygons[0].last().unwrap()) / (2.0 * PI), 0.75));
    assert!(polygons.iter().all(|points| points.len() < 200 && points.iter().flatten().all(|v| v.is_finite())));
}
