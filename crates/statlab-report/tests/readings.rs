//! The descriptive statistics read in words, the summary plot and the control charts' subgroups, as
//! v1's `src/analyses/explain.test.ts`, `src/charts/summaryPlot.test.ts` and
//! `src/analyses/controlData.test.ts` checked them.

use statlab_data::regional::{DEFAULT_REGIONAL, DateOrder, Decimal as Mark, Regional};
use statlab_data::worksheet::{Column, ColumnType, Value, Worksheet};
use statlab_report::charts::axes::Decimal;
use statlab_report::charts::shapes::{APP_PALETTE, PRINT_PALETTE};
use statlab_report::charts::summary_plot::{FiveNumbers, axis_ticks, summary_plot};
use statlab_report::i18n::{Lang, translate};
use statlab_report::scripts::control_data::{Stage, SubgroupSpec, attribute_sizes, column_subgroups, row_subgroups, stages_of};
use statlab_report::views::explain::{explain_descriptive, unusual_values};
use statlab_report::views::results::{DescriptiveRow, Stats};

// ---- Descriptive statistics in words ---------------------------------------------------------

const POINT: Regional = Regional { decimal: Mark::Point, date_order: DateOrder::Mdy };
const COMMA: Regional = Regional { decimal: Mark::Comma, date_order: DateOrder::Dmy };

fn stats(pairs: &[(&str, Option<f64>)]) -> Stats {
    pairs.iter().map(|(key, value)| ((*key).to_owned(), *value)).collect()
}

/// 20.01, 20.03, 20.02, 20.05, 20.00: statistics from NumPy, as the engine computes them.
fn bore() -> DescriptiveRow {
    DescriptiveRow {
        name: "Bore".into(),
        decimals: 2.0,
        stats: stats(&[
            ("N", Some(5.0)),
            ("N*", Some(1.0)),
            ("Mean", Some(20.022)),
            ("SE Mean", Some(0.008602325267042691)),
            ("StDev", Some(0.01923538406167149)),
            ("Minimum", Some(20.0)),
            ("Q1", Some(20.005)),
            ("Median", Some(20.02)),
            ("Q3", Some(20.04)),
            ("Maximum", Some(20.05)),
        ]),
    }
}

fn with(mut row: DescriptiveRow, decimals: f64, changes: &[(&str, Option<f64>)]) -> DescriptiveRow {
    row.decimals = decimals;
    for (key, value) in changes {
        row.stats.insert((*key).to_owned(), *value);
    }
    row
}

fn words(row: &DescriptiveRow, regional: Regional, lang: Lang) -> Vec<String> {
    explain_descriptive(row, regional)
        .iter()
        .map(|s| translate(&s.text, lang, &s.vars.iter().map(|(k, v)| (*k, v.as_str())).collect::<Vec<_>>()))
        .collect()
}

fn english(row: &DescriptiveRow) -> Vec<String> {
    words(row, POINT, Lang::En)
}

#[test]
fn reads_the_counts_center_spread_and_a_95_percent_interval_for_the_mean() {
    assert_eq!(
        english(&bore()),
        [
            "Bore has 5 values.",
            "1 empty cell was left out.",
            "The mean (average) is 20.0220 and the median (middle value) is 20.0200.",
            "With fewer than 10 values, the shape of the data is hard to judge.",
            "A typical value lies about 0.0192 from the mean (the standard deviation). The middle half of the values lies between 20.0050 and 20.0400 (Q1 and Q3), and all of them between 20.0000 and 20.0500.",
            // t(0.975, 4) = 2.776 (NIST/SEMATECH e-Handbook, table 1.3.6.7.2): 20.022 ± 2.776 × 0.0086023.
            "If these values are a random sample from a stable process, the process mean is between 19.9981 and 20.0459 with 95% confidence: the mean ± 2.776 × SE Mean, where 2.776 is the t value for 4 degrees of freedom.",
        ]
    );
}

#[test]
fn writes_numbers_the_way_the_region_does() {
    assert_eq!(words(&bore(), COMMA, Lang::En)[2], "The mean (average) is 20,0220 and the median (middle value) is 20,0200.");
}

#[test]
fn says_which_way_the_data_lean_when_the_mean_and_median_are_far_apart() {
    let lean = |mean: f64, median: f64| {
        let row = with(
            bore(),
            0.0,
            &[
                ("N", Some(30.0)),
                ("N*", Some(0.0)),
                ("Q1", Some(9.0)),
                ("Q3", Some(14.0)),
                ("Minimum", Some(7.0)),
                ("Maximum", Some(19.0)),
                ("Mean", Some(mean)),
                ("Median", Some(median)),
                ("StDev", Some(3.0)),
            ],
        );
        english(&row)[2].clone()
    };
    assert!(lean(12.0, 10.0).contains("lean to the right")); // 3 × (12 − 10) / 3 = 2 > 0.5
    assert!(lean(10.0, 12.0).contains("lean to the left"));
    assert!(lean(10.4, 10.0).contains("spread about evenly")); // 0.4 < 0.5
}

#[test]
fn flags_a_maximum_or_minimum_beyond_the_fences() {
    let changes = [
        ("N", Some(20.0)),
        ("Q1", Some(10.0)),
        ("Q3", Some(12.0)),
        ("Median", Some(11.0)),
        ("Mean", Some(11.5)),
        ("StDev", Some(2.0)),
        ("Minimum", Some(9.0)),
        ("Maximum", Some(20.0)),
    ];
    let row = with(bore(), 0.0, &changes);
    let unusual = unusual_values(&row.stats);
    assert_eq!((unusual.high, unusual.low), (Some(15.0), None));
    assert!(english(&row).join(" ").contains("the maximum, 20.00, is beyond Q3 + 1.5 × IQR = 15.00"));
    let row = with(row, 0.0, &[("Minimum", Some(6.9)), ("Maximum", Some(14.0))]);
    let unusual = unusual_values(&row.stats);
    assert_eq!((unusual.high, unusual.low), (None, Some(7.0)));
}

#[test]
fn handles_one_value_equal_values_and_an_empty_column() {
    let one = with(
        bore(),
        2.0,
        &[
            ("N", Some(1.0)),
            ("N*", Some(0.0)),
            ("StDev", None),
            ("SE Mean", None),
            ("Q1", Some(20.0)),
            ("Q3", Some(20.0)),
            ("Minimum", Some(20.0)),
            ("Maximum", Some(20.0)),
        ],
    );
    assert_eq!(
        english(&one),
        [
            "Bore has 1 value.",
            "The mean (average) is 20.0220 and the median (middle value) is 20.0200.",
            "With fewer than 10 values, the shape of the data is hard to judge.",
            "With a single value there is no spread to measure, so the standard deviation shows *.",
        ]
    );
    let same = with(
        bore(),
        2.0,
        &[
            ("StDev", Some(0.0)),
            ("SE Mean", Some(0.0)),
            ("Minimum", Some(20.0)),
            ("Maximum", Some(20.0)),
            ("Q1", Some(20.0)),
            ("Q3", Some(20.0)),
        ],
    );
    assert!(english(&same).contains(&"All the values are the same: there is no spread.".to_owned()));
    let empty = with(bore(), 2.0, &[("N", Some(0.0)), ("N*", Some(3.0))]);
    assert_eq!(english(&empty), ["Bore has no values to describe.", "3 empty cells were left out."]);
}

#[test]
fn has_every_sentence_in_spanish_too() {
    let spanish = words(&bore(), POINT, Lang::Es);
    assert_eq!(spanish[0], "Bore tiene 5 valores.");
    assert!(spanish.last().unwrap().contains("entre 19.9981 y 20.0459 con 95% de confianza"));
}

// ---- The summary plot ------------------------------------------------------------------------

const BORE: FiveNumbers =
    FiveNumbers { min: Some(20.0), q1: Some(20.005), median: Some(20.02), q3: Some(20.04), max: Some(20.05), mean: Some(20.022) };

/// The value of an attribute on each element marked `data-part="{part}"`, in order.
fn attribute(svg: &str, part: &str, name: &str) -> Vec<String> {
    let marker = format!("data-part=\"{part}\"");
    let mut out = Vec::new();
    for (at, _) in svg.match_indices(&marker) {
        let start = svg[..at].rfind('<').unwrap();
        let end = at + svg[at..].find('>').unwrap();
        let tag = &svg[start..end];
        let key = format!(" {name}=\"");
        if let Some(from) = tag.find(&key) {
            let value = &tag[from + key.len()..];
            out.push(value[..value.find('"').unwrap()].to_owned());
        }
    }
    out
}

fn numbers(svg: &str, part: &str, name: &str) -> Vec<f64> {
    attribute(svg, part, name).iter().map(|value| value.parse().unwrap()).collect()
}

fn plot(stats: &FiveNumbers, name: &str, label: &str, decimal: Decimal) -> String {
    summary_plot(stats, name, label, decimal, &PRINT_PALETTE).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn the_summary_plot_picks_round_ticks_that_cover_the_data() {
    assert_eq!(axis_ticks(20.0, 20.05), (vec![20.0, 20.01, 20.02, 20.03, 20.04, 20.05], 2));
    assert_eq!(axis_ticks(3.0, 97.0), (vec![0.0, 20.0, 40.0, 60.0, 80.0, 100.0], 0));
    assert_eq!(axis_ticks(-0.3, 0.45).0, [-0.4, -0.2, 0.0, 0.2, 0.4, 0.6]);
    assert_eq!(axis_ticks(5.0, 5.0).0, [4.0, 4.5, 5.0, 5.5, 6.0]);
}

#[test]
fn the_summary_plot_draws_the_box_the_median_the_mean_and_whiskers_to_the_extremes() {
    let svg = plot(&BORE, "Bore", "Summary plot of Bore", Decimal::Point);
    let x = |value: f64| 16.0 + ((value - 20.0) / 0.05) * (400.0 - 32.0);
    let (box_x, box_width) = (numbers(&svg, "box", "x")[0], numbers(&svg, "box", "width")[0]);
    assert!(close(box_x, x(20.005)), "{box_x}");
    assert!(close(box_x + box_width, x(20.04)));
    assert!(close(numbers(&svg, "median", "x1")[0], x(20.02)));
    assert!(close(numbers(&svg, "whisker", "x1")[0], x(20.0)));
    assert!(close(numbers(&svg, "whisker", "x2")[1], x(20.05)));
    assert!(svg.contains("data-part=\"mean\""));
}

#[test]
fn the_summary_plot_labels_the_axis_the_way_the_region_writes_numbers() {
    let svg = plot(&BORE, "Bore", "Summary plot of Bore", Decimal::Comma);
    let labels: Vec<&str> = svg
        .match_indices("data-part=\"tick\"")
        .map(|(at, _)| {
            let text = &svg[at + svg[at..].find('>').unwrap() + 1..];
            &text[..text.find('<').unwrap()]
        })
        .collect();
    assert_eq!(labels, ["20,00", "20,01", "20,02", "20,03", "20,04", "20,05"]);
    assert!(svg.contains(">Bore</text>"));
}

#[test]
fn the_summary_plot_is_a_labelled_image_safe_for_any_column_name() {
    let svg = plot(&BORE, "A<B & \"C\"", "Plot of A<B", Decimal::Point);
    assert!(svg.starts_with("<svg"));
    let open = &svg[..svg.find('>').unwrap()];
    assert!(open.contains(r#"role="img""#));
    assert!(open.contains(r#"aria-label="Plot of A&lt;B""#));
    assert!(open.contains(r#"xmlns="http://www.w3.org/2000/svg""#));
    assert!(svg.contains("<title>Plot of A&lt;B</title>"));
    assert!(svg.contains("A&lt;B &amp; &quot;C&quot;") || svg.contains("A&lt;B &amp; \"C\""));
    assert!(!svg.contains("A<B"));
}

#[test]
fn the_summary_plot_uses_the_app_colors_on_screen_and_fixed_colors_in_files() {
    assert!(summary_plot(&BORE, "Bore", "x", Decimal::Point, &APP_PALETTE).unwrap().contains("var(--accent)"));
    assert!(!plot(&BORE, "Bore", "x", Decimal::Point).contains("var("));
}

#[test]
fn the_summary_plot_draws_a_single_value_as_a_point_and_nothing_without_the_statistics() {
    let five = Some(5.0);
    let one = FiveNumbers { min: five, q1: five, median: five, q3: five, max: five, mean: five };
    assert_eq!(numbers(&plot(&one, "x", "x", Decimal::Point), "box", "width")[0], 0.0);
    assert!(summary_plot(&FiveNumbers { q1: None, ..BORE }, "x", "x", Decimal::Point, &PRINT_PALETTE).is_none());
}

// ---- Control charts' subgroups ---------------------------------------------------------------

fn sheet() -> Worksheet {
    let n = |values: &[Option<f64>]| values.iter().map(|value| value.map(Value::Number)).collect();
    let t = |values: &[&str]| values.iter().map(|value| Some(Value::Text((*value).into()))).collect();
    let column = |name: &str, kind, values| Column { name: name.into(), kind, values };
    Worksheet {
        columns: vec![
            column("Width", ColumnType::Numeric, n(&[Some(1.0), Some(2.0), Some(3.0), Some(4.0), None, Some(6.0), Some(7.0)])),
            column("Lot", ColumnType::Text, t(&["A", "A", "B", "B", "B", "A", "A"])),
            column("Phase", ColumnType::Text, t(&["Before", "Before", "Before", "After", "After", "After", "After"])),
            column("X2", ColumnType::Numeric, n(&[Some(10.0), Some(20.0), Some(30.0)])),
            column("Size", ColumnType::Numeric, n(&[Some(50.0), None, Some(40.0)])),
        ],
    }
}

fn values(subgroups: &[Vec<Option<Value>>]) -> Vec<Vec<Option<f64>>> {
    subgroups
        .iter()
        .map(|group| group.iter().map(|value| value.as_ref().map(|v| if let Value::Number(x) = v { *x } else { f64::NAN })).collect())
        .collect()
}

#[test]
fn splits_a_column_into_subgroups_of_a_fixed_size_keeping_a_short_last_one() {
    let data = column_subgroups(&sheet(), 0, SubgroupSpec::Number(3.0), DEFAULT_REGIONAL);
    assert_eq!(values(&data.subgroups), [vec![Some(1.0), Some(2.0), Some(3.0)], vec![Some(4.0), None, Some(6.0)], vec![Some(7.0)]]);
    assert_eq!(data.rows, [[1, 3], [4, 6], [7, 7]]);
    assert_eq!(data.labels, None);
}

#[test]
fn starts_a_new_subgroup_wherever_the_id_changes_even_back_to_an_earlier_id() {
    let data = column_subgroups(&sheet(), 0, SubgroupSpec::Column(1), DEFAULT_REGIONAL);
    assert_eq!(values(&data.subgroups), [vec![Some(1.0), Some(2.0)], vec![Some(3.0), Some(4.0), None], vec![Some(6.0), Some(7.0)]]);
    assert_eq!(data.labels, Some(vec!["A".to_owned(), "B".to_owned(), "A".to_owned()]));
    assert_eq!(data.rows, [[1, 2], [3, 5], [6, 7]]);
}

#[test]
fn takes_one_subgroup_per_row_across_columns_as_long_as_the_longest_column() {
    let data = row_subgroups(&sheet(), &[0, 3]);
    assert_eq!(
        values(&data.subgroups[..4]),
        [vec![Some(1.0), Some(10.0)], vec![Some(2.0), Some(20.0)], vec![Some(3.0), Some(30.0)], vec![Some(4.0), None]]
    );
    assert_eq!(data.subgroups.len(), 7);
}

#[test]
fn starts_a_stage_wherever_the_stage_column_changes_read_at_each_points_first_row() {
    let stage = |start, name: &str| Stage { start, name: name.into() };
    assert_eq!(stages_of(&sheet(), Some(2), &[1, 4, 6], DEFAULT_REGIONAL), [stage(0, "Before"), stage(1, "After")]);
    assert_eq!(stages_of(&sheet(), Some(2), &[1, 2, 3, 4, 5, 6, 7], DEFAULT_REGIONAL), [stage(0, "Before"), stage(3, "After")]);
    assert!(stages_of(&sheet(), None, &[1, 2], DEFAULT_REGIONAL).is_empty());
}

#[test]
fn gives_every_row_the_same_size_or_each_row_its_own_from_a_column() {
    assert_eq!(attribute_sizes(&sheet(), 3, SubgroupSpec::Number(50.0)), [Some(50.0); 3]);
    assert_eq!(attribute_sizes(&sheet(), 4, SubgroupSpec::Column(4)), [Some(50.0), None, Some(40.0), None]);
}
