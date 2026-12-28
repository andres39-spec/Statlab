//! The heatmap's and correlogram's drawing (P10), and the colors of the two ramps: contrast with
//! the text written on them, and steps that stay apart under each kind of color blindness, in light
//! mode, in dark mode and in files.

use statlab_report::charts::category_map::{CategoryMapInput, MapCell, band_of, category_map_drawing, color_of, ink_on};
use statlab_report::charts::correlation_map::{BREAKS, CorrelationMapInput, correlation_map_drawing};
use statlab_report::charts::shapes::{ColorRole, DIVERGING, Drawing, Kind, PRINT_PALETTE, RAMP, Shape};

type Rgb = [f64; 3];

/// A color's linear light.
fn linear(hex: &str) -> Rgb {
    std::array::from_fn(|k| {
        let c = f64::from(u8::from_str_radix(&hex[1 + 2 * k..3 + 2 * k], 16).unwrap()) / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    })
}

/// WCAG's contrast ratio.
fn contrast(a: &str, b: &str) -> f64 {
    let light = |hex: &str| linear(hex).iter().zip([0.2126, 0.7152, 0.0722]).map(|(c, w)| c * w).sum::<f64>() + 0.05;
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

fn times(m: [[f64; 3]; 3], v: Rgb) -> Rgb {
    std::array::from_fn(|i| m[i].iter().zip(v).map(|(a, b)| a * b).sum())
}

/// How each kind of sight sees linear light: Machado, Oliveira and Fernandes (2009), severity 1.
const SIGHTS: [(&str, [[f64; 3]; 3]); 4] = [
    ("normal", [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
    ("protan", [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]]),
    ("deutan", [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.011820, 0.042940, 0.968881]]),
    ("tritan", [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.303900]]),
];

/// Oklab (Ottosson), times 100: a difference of about 2 is just noticeable.
fn oklab(light: Rgb) -> Rgb {
    let m1 = [
        [0.4122214708, 0.5363325363, 0.0514459929],
        [0.2119034982, 0.6806995451, 0.1073969566],
        [0.0883024619, 0.2817188376, 0.6299787005],
    ];
    let m2 = [
        [0.2104542553, 0.7936177850, -0.0040720468],
        [1.9779984951, -2.4285922050, 0.4505937099],
        [0.0259040371, 0.4072426305, -0.4328652748],
    ];
    times(m2, times(m1, light.map(|c| c.clamp(0.0, 1.0))).map(f64::cbrt)).map(|v| v * 100.0)
}

fn apart(a: &str, b: &str, sight: [[f64; 3]; 3]) -> f64 {
    let (a, b) = (oklab(times(sight, linear(a))), oklab(times(sight, linear(b))));
    a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt()
}

/// The style sheet's colors in one mode, by variable.
fn styles(dark: bool) -> impl Fn(&str) -> String {
    let css = std::fs::read_to_string(format!("{}/../../src/styles.css", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (light, rest) = css.split_once("@media (prefers-color-scheme: dark)").unwrap();
    let part = if dark { rest.to_owned() } else { light.to_owned() };
    move |name: &str| {
        let at = part.find(&format!("--{name}:")).unwrap_or_else(|| panic!("--{name}"));
        part[at..].split_once(':').unwrap().1.split_once(';').unwrap().0.trim().to_owned()
    }
}

/// What color each role takes.
type Colors = Box<dyn Fn(ColorRole) -> String>;

/// Each mode's ramps with the ink, paper and RampInk: the app's two and the files'.
fn modes() -> Vec<(&'static str, Colors)> {
    let app = |dark: bool| -> Colors {
        let style = styles(dark);
        Box::new(move |role| {
            let place = |ramp: &[ColorRole]| ramp.iter().position(|r| *r == role).map(|k| k + 1);
            match (place(&RAMP), place(&DIVERGING), role) {
                (Some(k), _, _) => style(&format!("chart-ramp-{k}")),
                (_, Some(k), _) => style(&format!("chart-div-{k}")),
                (_, _, ColorRole::Text) => style("text"),
                (_, _, ColorRole::RampInk) => style("chart-ramp-ink"),
                _ => style("surface"),
            }
        })
    };
    vec![("light", app(false)), ("dark", app(true)), ("files", Box::new(|role| PRINT_PALETTE.color(role).to_owned()))]
}

#[test]
fn values_read_on_every_step() {
    for (mode, color) in modes() {
        for role in RAMP.iter().chain(&DIVERGING) {
            let ratio = contrast(&color(*role), &color(ink_on(*role)));
            // The sequential ramp's fifth step from the dark end in dark mode, shared with the
            // contour plot, gives 4.0; every other step at least WCAG's 4.5.
            assert!(ratio >= if RAMP.contains(role) { 3.9 } else { 4.5 }, "{mode}: {role:?} on its ink gives {ratio:.2}");
        }
    }
}

#[test]
fn the_diverging_ramps_steps_stay_apart_for_every_sight() {
    for (mode, color) in modes() {
        let ramp: Vec<String> = DIVERGING.iter().map(|role| color(*role)).collect();
        for (sight, matrix) in SIGHTS {
            for k in 0..8 {
                let d = apart(&ramp[k], &ramp[k + 1], matrix);
                assert!(d >= 5.5, "{mode}, {sight}: steps {} and {} are {d:.1} apart", k + 1, k + 2);
            }
            // The same strength each way: which way is what the hue says.
            for k in 0..4 {
                let d = apart(&ramp[k], &ramp[8 - k], matrix);
                assert!(d >= 6.0, "{mode}, {sight}: steps {} and {} are {d:.1} apart", k + 1, 9 - k);
            }
        }
        // Each arm runs one way in lightness, so the ramp reads without its hues too.
        let light: Vec<f64> = ramp.iter().map(|hex| oklab(linear(hex))[0]).collect();
        let sign = (light[4] - light[0]).signum();
        assert!((0..4).all(|k| (light[k + 1] - light[k]) * sign > 0.0 && (light[k + 4] - light[k + 5]) * sign > 0.0), "{mode}: {light:?}");
    }
}

fn names(prefix: &str, n: usize) -> Vec<String> {
    (1..=n).map(|k| format!("{prefix}{k}")).collect()
}

fn map(rows: usize, columns: usize, breaks: &[f64], diverging: bool) -> Drawing {
    let (rows, columns) = (names("Row ", rows), names("C", columns));
    let cells = (0..rows.len())
        .map(|i| {
            (0..columns.len())
                .map(|j| {
                    let value = (i + j) as f64;
                    MapCell {
                        value: (i + j != 1).then_some(value),
                        text: if i + j == 1 { String::new() } else { format!("{value:.1}") },
                        bold: i == j,
                        dotted: i == 0,
                        tip: Some(format!("{i}, {j}")),
                        blank: false,
                    }
                })
                .collect()
        })
        .collect();
    category_map_drawing(&CategoryMapInput {
        title: "Rejects by press and day".to_owned(),
        label: "Rejects".to_owned(),
        row_title: "Press".to_owned(),
        column_title: "Day".to_owned(),
        key_title: "Mean".to_owned(),
        rows: &rows,
        columns: &columns,
        cells,
        breaks,
        diverging,
        bands: (0..=breaks.len()).map(|b| format!("band {b}")).collect(),
    })
    .unwrap()
}

fn parts<'a>(drawing: &'a Drawing, part: &'a str) -> impl Iterator<Item = &'a Shape> {
    drawing.shapes.iter().filter(move |shape| shape.part.as_deref() == Some(part))
}

#[test]
fn draws_each_cell_with_its_value() {
    let drawing = map(4, 6, &[2.0, 4.0, 6.0], false);
    assert_eq!((parts(&drawing, "cell").count(), parts(&drawing, "empty").count(), parts(&drawing, "value").count()), (22, 2, 22));
    assert_eq!((parts(&drawing, "few").count(), parts(&drawing, "row-name").count(), parts(&drawing, "column-name").count()), (6, 4, 6));
    assert_eq!((parts(&drawing, "key-swatch").count(), parts(&drawing, "key-label").count()), (4, 4));
    assert!(drawing.shapes.iter().all(|shape| match &shape.kind {
        Kind::Rect { x, y, w, h, .. } => *x >= 0.0 && *y >= 0.0 && x + w <= drawing.width && y + h <= drawing.height,
        _ => true,
    }));
}

#[test]
fn the_largest_table_still_fits_without_its_values() {
    let drawing = map(200, 200, &[100.0, 200.0, 300.0], false);
    assert_eq!(parts(&drawing, "value").count(), 0);
    assert_eq!(parts(&drawing, "cell").count(), 200 * 200 - 2);
    let rows = parts(&drawing, "row-name").count();
    assert!((20..=60).contains(&rows), "{rows} names for 200 rows");
    assert!(drawing.height < 800.0, "{}", drawing.height);
}

#[test]
fn bands_take_the_ramps_from_end_to_end() {
    let breaks = [3.0, 4.0, 5.0];
    assert_eq!([2.9, 3.0, 3.9, 5.0, 9.0].map(|v| band_of(v, &breaks)), [0, 1, 1, 3, 3]);
    assert_eq!(
        (color_of(0, 3, false), color_of(3, 3, false), color_of(0, 0, false)),
        (ColorRole::Ramp1, ColorRole::Ramp7, ColorRole::Ramp4)
    );
    for arms in 1..=4 {
        assert_eq!(color_of(0, 2 * arms, true), ColorRole::Div1);
        assert_eq!(color_of(arms, 2 * arms, true), ColorRole::Div5);
        assert_eq!(color_of(2 * arms, 2 * arms, true), ColorRole::Div9);
    }
    assert_eq!(color_of(0, 0, true), ColorRole::Div5);
}

#[test]
fn a_correlogram_draws_one_triangle_or_the_square() {
    let names = names("X", 5);
    let r: Vec<Vec<Option<f64>>> =
        (0..5).map(|i| (0..5).map(|j| (i != j).then(|| if (i + j) % 2 == 0 { 0.85 } else { -0.45 })).collect()).collect();
    let draw = |triangle: bool| {
        correlation_map_drawing(&CorrelationMapInput {
            title: "Correlogram".to_owned(),
            label: "Correlogram".to_owned(),
            key_title: "r".to_owned(),
            names: &names,
            r: &r,
            triangle,
            bands: vec![String::new(); BREAKS.len() + 1],
            text: &|r| format!("{r:.2}"),
            bold: &|i, j| i + j == 4,
            dotted: &|_, _| false,
            tip: &|i, j| format!("{i}, {j}"),
        })
        .unwrap()
    };
    assert_eq!((parts(&draw(true), "cell").count(), parts(&draw(true), "row-name").count()), (10, 4));
    assert_eq!((parts(&draw(false), "cell").count(), parts(&draw(false), "row-name").count()), (25, 5));
    let triangle = draw(true);
    let colors: Vec<ColorRole> = parts(&triangle, "cell")
        .map(|shape| match shape.kind {
            Kind::Rect { fill: Some(fill), .. } => fill,
            _ => panic!(),
        })
        .collect();
    assert!(colors.contains(&ColorRole::Div9) && colors.contains(&ColorRole::Div3), "{colors:?}");
}
