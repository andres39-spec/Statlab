//! The axes and the shapes' SVG, as v1's `src/charts/axes.test.ts` checked them.

use statlab_report::charts::axes::{AxisSpec, Decimal, FrameOptions, Tick, clip, format_tick, frame, nice_ticks, pow10};
use statlab_report::charts::shapes::{ColorRole, Drawing, Kind, PRINT_PALETTE, Shape, drawing_to_svg, stack_drawings};

fn texts(shapes: &[Shape], part: &str) -> Vec<String> {
    shapes
        .iter()
        .filter(|shape| shape.is_part(part))
        .filter_map(|shape| if let Kind::Text { text, .. } = &shape.kind { Some(text.clone()) } else { None })
        .collect()
}

#[test]
fn picks_round_ticks_whole_ones_for_counts() {
    assert_eq!(nice_ticks(0.0, 7.0, 5.0, false).ticks, [0.0, 2.0, 4.0, 6.0, 8.0]);
    let counts = nice_ticks(0.0, 2.0, 5.0, true);
    assert_eq!((counts.ticks, counts.step, counts.decimals), (vec![0.0, 1.0, 2.0], 1.0, 0));
    let tenths = nice_ticks(9.81, 10.23, 5.0, false);
    assert_eq!((tenths.ticks, tenths.decimals), (vec![9.8, 9.9, 10.0, 10.1, 10.2, 10.3], 1));
    assert!(nice_ticks(4.0, 4.0, 5.0, false).ticks[0] < 4.0);
}

#[test]
fn ends_on_values_a_unit_apart_tiny_ranges_subnormals_and_nan() {
    assert!(nice_ticks(999_999_999_999.999_8, 1e12, 7.0, false).ticks.len() < 10);
    let tiny = nice_ticks(1e-150, 3e-150, 5.0, false);
    assert_eq!((tiny.ticks, tiny.decimals), (vec![0.0], 100));
    assert!(!nice_ticks(5e-324, 5e-324, 5.0, false).ticks.is_empty());
    assert!(nice_ticks(f64::NAN, 1.0, 5.0, false).ticks.is_empty());
    // A range the wrong way round recursed until the stack ran out; a huge count ran out of memory.
    let (turned, right) = (nice_ticks(5.0, -1e20, 5.0, false), nice_ticks(-1e20, 5.0, 5.0, false));
    assert_eq!((turned.ticks, turned.decimals), (right.ticks, right.decimals));
    assert!(!nice_ticks(1.7e308, -1.7e308, 5.0, false).ticks.is_empty());
    assert_eq!(nice_ticks(0.0, 1.0, 1e300, false).ticks.len(), 101);
    let few = nice_ticks(0.0, 7.0, -1.0, false);
    assert_eq!((few.ticks, few.decimals), (vec![0.0, 10.0], 0));
    // Widening the largest double, or spanning all of them, overflowed to ∞ and left no ticks at all.
    assert!(!nice_ticks(f64::MAX, f64::MAX, 5.0, false).ticks.is_empty());
    assert!(!nice_ticks(-f64::MAX, f64::MAX, 5.0, false).ticks.is_empty());
    assert_eq!(format_tick(0.1 + 0.2, 1, Decimal::Comma), "0,3");
    assert_eq!(format_tick(-0.0, 0, Decimal::Point), "0");
}

#[test]
fn maps_values_into_the_plot_area_with_counts_starting_at_zero() {
    let counts = AxisSpec::Linear { lo: 0.0, hi: 9.0, pad: None, zero: true, integer: true };
    let f = frame(&FrameOptions::new(
        500.0,
        300.0,
        12.0,
        AxisSpec::Linear { lo: 10.0, hi: 20.0, pad: None, zero: false, integer: false },
        counts,
        Decimal::Point,
    ));
    assert_eq!(f.y(0.0), f.bottom);
    assert!(f.y(9.0) > f.top - 0.01);
    assert!(f.x(10.0) > f.left);
    assert!(f.x(20.0) < f.right);
    assert_eq!(texts(&f.shapes, "y-tick"), ["0", "2", "4", "6", "8"]);
    // Every x tick lies inside the plot area.
    for shape in f.shapes.iter().filter(|shape| shape.is_part("x-tick")) {
        let Kind::Text { x, .. } = shape.kind else { panic!("{shape:?}") };
        assert!(x >= f.left - 0.01);
    }
}

#[test]
fn gives_each_group_a_band_clipping_long_names_and_titles_the_axes() {
    let mut options = FrameOptions::new(
        300.0,
        200.0,
        12.0,
        AxisSpec::Band { labels: vec!["Bore".into(), "A very long column name indeed".into()] },
        AxisSpec::Linear { lo: 1.0, hi: 2.0, pad: None, zero: false, integer: false },
        Decimal::Comma,
    );
    options.title = Some("Boxplot of Bore, Shaft".into());
    options.x_title = Some("Column".into());
    options.y_title = Some("Data".into());
    let f = frame(&options);
    assert!((f.x_band - (f.right - f.left) / 2.0).abs() < 0.005);
    assert!((f.x(0.0) - (f.left + f.x_band / 2.0)).abs() < 0.005);
    let names = texts(&f.shapes, "x-tick");
    assert_eq!(names[0], "Bore");
    assert!(names[1].ends_with('…'), "{names:?}");
    assert!(texts(&f.shapes, "y-tick").iter().any(|label| label.contains(',')));
    assert_eq!(texts(&f.shapes, "title"), ["Boxplot of Bore, Shaft"]);
    let y_title = f.shapes.iter().find(|shape| shape.is_part("y-title")).unwrap();
    assert!(matches!(&y_title.kind, Kind::Text { text, rotate: Some(r), .. } if text == "Data" && *r == -90.0));
    assert_eq!(clip("abc", 100.0, 12.0), "abc");
}

#[test]
fn places_custom_ticks_such_as_percents_on_a_probability_scale() {
    let ticks = vec![Tick { at: -3.0, label: "0.1".into() }, Tick { at: 0.0, label: "50".into() }];
    let f = frame(&FrameOptions::new(
        400.0,
        300.0,
        12.0,
        AxisSpec::Linear { lo: 0.0, hi: 1.0, pad: None, zero: false, integer: false },
        AxisSpec::Custom { lo: -2.0, hi: 2.0, ticks },
        Decimal::Point,
    ));
    assert_eq!(texts(&f.shapes, "y-tick"), ["50"]);
}

fn drawing() -> Drawing {
    let mut circle = Shape::circle(10.0, 10.0, 3.0, Some(ColorRole::Point), ColorRole::Paper, 1.0);
    circle.tip = Some("Row 3: 4 < 5".into());
    let mut up = Shape::text(5.0, 25.0, "Up", ColorRole::Text);
    if let Kind::Text { rotate, size, .. } = &mut up.kind {
        *rotate = Some(-90.0);
        *size = Some(10.0);
    }
    Drawing {
        width: 100.0,
        height: 50.0,
        label: "Test".into(),
        font_size: 12.0,
        shapes: vec![
            circle,
            Shape::path(vec![[0.0, 0.0], [10.0, 5.0], [20.0, 0.0]], ColorRole::Curve, 2.0).dash(true),
            up,
            Shape::rect(1.0, 2.0, 3.0, 4.0, None, ColorRole::Axis, 1.0),
        ],
    }
}

/// The value of the first `name="…"` attribute of the first `<tag` element.
fn attribute<'a>(svg: &'a str, tag: &str, name: &str) -> &'a str {
    let element = &svg[svg.find(&format!("<{tag}")).unwrap()..];
    let element = &element[..element.find('>').unwrap()];
    let at = element.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("{name} in {element}")) + name.len() + 3;
    &element[at..at + element[at..].find('"').unwrap()]
}

#[test]
fn writes_circles_open_paths_dashes_tooltips_and_rotated_text_as_svg() {
    let svg = drawing_to_svg(&drawing(), &PRINT_PALETTE);
    assert_eq!(attribute(&svg, "circle", "fill"), PRINT_PALETTE.color(ColorRole::Point));
    assert!(svg.contains("<title>Row 3: 4 &lt; 5</title>"), "{svg}");
    let path = &svg[svg.find("<path").unwrap()..];
    assert_eq!(attribute(path, "path", "fill"), "none");
    assert_eq!(attribute(path, "path", "stroke-dasharray"), "5 4");
    assert_eq!(attribute(&svg, "text", "transform"), "rotate(-90 5 25)");
    assert_eq!(attribute(&svg, "rect", "fill"), "none");
}

#[test]
fn stacks_drawings_moving_every_kind_of_shape_down() {
    let stacked = stack_drawings(&[drawing(), drawing()], "Both").unwrap();
    assert_eq!(stacked.height, 100.0);
    let second = &stacked.shapes[4..];
    assert!(matches!(second[0].kind, Kind::Circle { cy, .. } if cy == 60.0));
    assert!(matches!(&second[1].kind, Kind::Path { points, .. } if *points == [[0.0, 50.0], [10.0, 55.0], [20.0, 50.0]]));
    assert!(matches!(second[2].kind, Kind::Text { y, .. } if y == 75.0));
}

#[test]
fn powers_of_ten_are_v8s() {
    // Node 22: 10 ** -4 is 0.00009999999999999999, a unit below fdlibm's 0.0001.
    assert_eq!(pow10(-4.0), 0.000_099_999_999_999_999_99);
    assert_eq!(pow10(-4.0).to_bits() + 1, 1e-4_f64.to_bits());
    assert_eq!(pow10(2.0), 100.0);
    assert_eq!(pow10(0.5), 10f64.sqrt());
}
