//! Charts as a list of simple shapes in a fixed coordinate box (y down, like SVG), from
//! `src/charts/shapes.ts`. One drawing becomes SVG for the screen and for files, and vector graphics
//! in PDF reports.

use serde::{Deserialize, Serialize};
use statlab_data::js;

/// Colors by role: CSS variables in the app (so dark mode follows), fixed colors in files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ColorRole {
    Box,
    BoxFill,
    Mean,
    Text,
    Muted,
    Axis,
    /// The background, for outlines that separate a mark from what is behind it.
    Paper,
    /// Light lines behind the data.
    Grid,
    /// Fitted curves and lines.
    Curve,
    /// Data points.
    Point,
    /// Further series, after the first (which uses `Box` and `Point`).
    Series2,
    Series3,
    Series4,
    Series5,
    Series6,
    Series7,
    /// Control charts: the center line, and the control limits with the points that fail a test.
    Center,
    Limit,
    /// A sequential ramp of one hue for magnitude, from the lowest band (Ramp1) to the highest
    /// (Ramp7): light to dark on a light background, dark to light on a dark one, so low values
    /// recede toward the background in both.
    Ramp1,
    Ramp2,
    Ramp3,
    Ramp4,
    Ramp5,
    Ramp6,
    Ramp7,
    /// A diverging ramp of two hues about a neutral middle (Div5): blue below, orange above, each
    /// arm receding to the middle, which sits near the background in light and dark alike.
    Div1,
    Div2,
    Div3,
    Div4,
    Div5,
    Div6,
    Div7,
    Div8,
    Div9,
    /// Dark in both modes, for text on the middle of the sequential ramp (Ramp4).
    RampInk,
}

/// A color for each role, in the order of `ColorRole`.
pub struct ChartPalette([&'static str; 35]);

impl ChartPalette {
    pub fn color(&self, role: ColorRole) -> &'static str {
        self.0[role as usize]
    }
}

/// Colors that tell series apart, in order.
pub const SERIES: [ColorRole; 4] = [ColorRole::Point, ColorRole::Series2, ColorRole::Series3, ColorRole::Series4];

/// Colors for categories that fill bars and slices, in a fixed order: seven, checked together for
/// color-blind separation and contrast in light and dark mode. More categories than these go into
/// Other, in a neutral color, rather than repeating a color.
pub const CATEGORY_FILLS: [ColorRole; 7] = [
    ColorRole::Point,
    ColorRole::Series2,
    ColorRole::Series3,
    ColorRole::Series4,
    ColorRole::Series5,
    ColorRole::Series6,
    ColorRole::Series7,
];

pub const APP_PALETTE: ChartPalette = ChartPalette([
    "var(--accent)",
    "var(--accent-soft)",
    "var(--danger)",
    "var(--text)",
    "var(--text-muted)",
    "var(--border)",
    "var(--surface)",
    "var(--chart-grid)",
    "var(--chart-curve)",
    "var(--accent)",
    "var(--chart-2)",
    "var(--chart-3)",
    "var(--chart-4)",
    "var(--chart-5)",
    "var(--chart-6)",
    "var(--chart-7)",
    "var(--chart-center)",
    "var(--danger)",
    "var(--chart-ramp-1)",
    "var(--chart-ramp-2)",
    "var(--chart-ramp-3)",
    "var(--chart-ramp-4)",
    "var(--chart-ramp-5)",
    "var(--chart-ramp-6)",
    "var(--chart-ramp-7)",
    "var(--chart-div-1)",
    "var(--chart-div-2)",
    "var(--chart-div-3)",
    "var(--chart-div-4)",
    "var(--chart-div-5)",
    "var(--chart-div-6)",
    "var(--chart-div-7)",
    "var(--chart-div-8)",
    "var(--chart-div-9)",
    "var(--chart-ramp-ink)",
]);

/// The sequential ramp, lowest first.
pub const RAMP: [ColorRole; 7] =
    [ColorRole::Ramp1, ColorRole::Ramp2, ColorRole::Ramp3, ColorRole::Ramp4, ColorRole::Ramp5, ColorRole::Ramp6, ColorRole::Ramp7];

/// The diverging ramp, lowest first: four steps, the neutral middle and four steps.
pub const DIVERGING: [ColorRole; 9] = [
    ColorRole::Div1,
    ColorRole::Div2,
    ColorRole::Div3,
    ColorRole::Div4,
    ColorRole::Div5,
    ColorRole::Div6,
    ColorRole::Div7,
    ColorRole::Div8,
    ColorRole::Div9,
];

/// The diverging ramp in seven steps (the wafer plot's), its middle and its ends the same.
pub const DIVERGING_7: [ColorRole; 7] =
    [ColorRole::Div1, ColorRole::Div3, ColorRole::Div4, ColorRole::Div5, ColorRole::Div6, ColorRole::Div7, ColorRole::Div9];

pub const PRINT_PALETTE: ChartPalette = ChartPalette([
    "#1f4fbf", "#e3eafa", "#b42318", "#1b1f24", "#57606b", "#b8bec7", "#ffffff", "#e8eaed", "#b42318", "#1f4fbf", "#c2410c", "#0d9488",
    "#7e22ce", "#a16207", "#db2777", "#65a30d", "#15803d", "#b42318", "#cce3fd", "#9dc8f7", "#6aabf1", "#338ced", "#2370cd", "#1757ac",
    "#0e3d7e", "#0e3d7e", "#2068c0", "#64a5ee", "#b3d3f8", "#eeefee", "#fac9ab", "#ec9259", "#bb4d14", "#722405", "#1b1f24",
]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Anchor {
    Start,
    Middle,
    End,
}

pub type Point = [f64; 2];

/// What a shape draws.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    Line {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: ColorRole,
        width: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dash: Option<bool>,
    },
    Rect {
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        fill: Option<ColorRole>,
        color: ColorRole,
        width: f64,
    },
    Polygon {
        points: Vec<Point>,
        fill: ColorRole,
        color: ColorRole,
        width: f64,
    },
    /// An open line through the points, such as a fitted curve or a series over time.
    Path {
        points: Vec<Point>,
        color: ColorRole,
        width: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dash: Option<bool>,
    },
    Circle {
        cx: f64,
        cy: f64,
        r: f64,
        fill: Option<ColorRole>,
        color: ColorRole,
        width: f64,
    },
    Text {
        x: f64,
        y: f64,
        text: String,
        color: ColorRole,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<Anchor>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bold: Option<bool>,
        /// Text size in drawing units, when not the drawing's own.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<f64>,
        /// -90 writes upward, as on a vertical axis.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rotate: Option<f64>,
    },
}

/// A data point a shape stands for: which one it is (its plot in the result, its series in the
/// plot and its place in the series, as `brush::rows` maps them to worksheet rows) and where it
/// sits in the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub plot: u32,
    pub series: u32,
    pub index: u32,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    /// Names a shape for tests and styling; it draws nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// What the mark shows, as a tooltip on screen (an SVG title); not drawn in PDFs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
    /// The data points it stands for, so they can be selected on screen: its own and, in a graph of
    /// many thousands, those hidden under it. For the screen only: never in a file or a saved result.
    #[serde(skip)]
    pub marks: Vec<Mark>,
    #[serde(flatten)]
    pub kind: Kind,
}

impl From<Kind> for Shape {
    fn from(kind: Kind) -> Shape {
        Shape { part: None, tip: None, marks: Vec::new(), kind }
    }
}

impl Shape {
    pub fn line(x1: f64, y1: f64, x2: f64, y2: f64, color: ColorRole, width: f64) -> Shape {
        Kind::Line { x1, y1, x2, y2, color, width, dash: None }.into()
    }
    pub fn rect(x: f64, y: f64, w: f64, h: f64, fill: Option<ColorRole>, color: ColorRole, width: f64) -> Shape {
        Kind::Rect { x, y, w, h, fill, color, width }.into()
    }
    pub fn polygon(points: Vec<Point>, fill: ColorRole, color: ColorRole, width: f64) -> Shape {
        Kind::Polygon { points, fill, color, width }.into()
    }
    pub fn path(points: Vec<Point>, color: ColorRole, width: f64) -> Shape {
        Kind::Path { points, color, width, dash: None }.into()
    }
    pub fn circle(cx: f64, cy: f64, r: f64, fill: Option<ColorRole>, color: ColorRole, width: f64) -> Shape {
        Kind::Circle { cx, cy, r, fill, color, width }.into()
    }
    pub fn text(x: f64, y: f64, text: impl Into<String>, color: ColorRole) -> Shape {
        Kind::Text { x, y, text: text.into(), color, anchor: None, bold: None, size: None, rotate: None }.into()
    }

    pub fn part(mut self, part: &str) -> Shape {
        self.part = Some(part.to_owned());
        self
    }
    pub fn tip(mut self, tip: impl Into<String>) -> Shape {
        self.tip = Some(tip.into());
        self
    }
    /// A tooltip when there is one, as `...(tip ? { tip } : {})` gives.
    pub fn maybe_tip(mut self, tip: Option<String>) -> Shape {
        self.tip = tip;
        self
    }
    /// A dashed line or path.
    pub fn dash(mut self, value: bool) -> Shape {
        if let Kind::Line { dash, .. } | Kind::Path { dash, .. } = &mut self.kind {
            *dash = Some(value);
        }
        self
    }
    pub fn anchor(mut self, value: Anchor) -> Shape {
        if let Kind::Text { anchor, .. } = &mut self.kind {
            *anchor = Some(value);
        }
        self
    }
    pub fn bold(mut self, value: bool) -> Shape {
        if let Kind::Text { bold, .. } = &mut self.kind {
            *bold = Some(value);
        }
        self
    }
    pub fn size(mut self, value: f64) -> Shape {
        if let Kind::Text { size, .. } = &mut self.kind {
            *size = Some(value);
        }
        self
    }
    pub fn rotate(mut self, value: f64) -> Shape {
        if let Kind::Text { rotate, .. } = &mut self.kind {
            *rotate = Some(value);
        }
        self
    }

    /// The data points it stands for, each the `index`th of `series`, at (x, y).
    pub fn stands_for(mut self, series: usize, points: impl IntoIterator<Item = (usize, f64, f64)>) -> Shape {
        let marks = points.into_iter().map(|(index, x, y)| Mark { plot: 0, series: series as u32, index: index as u32, x, y });
        self.marks.extend(marks);
        self
    }

    /// `shape.part === part`.
    pub fn is_part(&self, part: &str) -> bool {
        self.part.as_deref() == Some(part)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Drawing {
    pub width: f64,
    pub height: f64,
    /// What the drawing shows, for screen readers and as alternative text.
    pub label: String,
    /// Text size in drawing units.
    pub font_size: f64,
    pub shapes: Vec<Shape>,
}

impl Drawing {
    /// Its data points as those of the result's `plot`th plot (each drawing starts as the first).
    pub fn as_plot(mut self, plot: usize) -> Drawing {
        for mark in self.shapes.iter_mut().flat_map(|shape| &mut shape.marks) {
            mark.plot = plot as u32;
        }
        self
    }

    /// How many data points it stands for, and how many of them are drawn: fewer when a graph of
    /// many thousands leaves out those hidden under others.
    pub fn drawn(&self) -> (usize, usize) {
        self.shapes.iter().fold((0, 0), |(all, drawn), shape| {
            let here = shape.marks.len();
            let shown = match &shape.kind {
                Kind::Path { points, .. } => points.len().min(here),
                // A dot of a dotplot stands for the values its key says.
                _ if shape.is_part("dot") => here,
                _ => here.min(1),
            };
            (all + here, drawn + shown)
        })
    }
}

pub const FONT_FAMILY: &str = "system-ui, -apple-system, 'Segoe UI', Roboto, Arial, sans-serif";

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A number for SVG, at most two decimals.
pub fn n(value: f64) -> String {
    js::number_to_string(js::round(value * 100.0) / 100.0)
}

const DASH: &str = " stroke-dasharray=\"5 4\"";

fn stroke(p: &ChartPalette, color: ColorRole, width: f64) -> String {
    if width > 0.0 {
        let thickness = if width == 1.0 { String::new() } else { format!(" stroke-width=\"{}\"", n(width)) };
        format!(" stroke=\"{}\"{thickness}", p.color(color))
    } else {
        String::new()
    }
}

fn fill(p: &ChartPalette, role: Option<ColorRole>) -> String {
    format!(" fill=\"{}\"", role.map_or("none", |role| p.color(role)))
}

fn path_data(points: &[Point]) -> String {
    let mut d = String::new();
    for (i, [x, y]) in points.iter().enumerate() {
        d.push_str(&format!("{}{} {}", if i > 0 { "L" } else { "M" }, n(*x), n(*y)));
    }
    d
}

fn shape_to_svg(shape: &Shape, p: &ChartPalette) -> String {
    let part = shape.part.as_ref().filter(|part| !part.is_empty()).map_or(String::new(), |part| format!(" data-part=\"{part}\""));
    let dashed = |dash: &Option<bool>| if *dash == Some(true) { DASH } else { "" };
    let svg = match &shape.kind {
        Kind::Line { x1, y1, x2, y2, color, width, dash } => format!(
            "<line{part} x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"{}{}/>",
            n(*x1),
            n(*y1),
            n(*x2),
            n(*y2),
            stroke(p, *color, *width),
            dashed(dash)
        ),
        Kind::Rect { x, y, w, h, fill: role, color, width } => format!(
            "<rect{part} x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{}{}/>",
            n(*x),
            n(*y),
            n(*w),
            n(*h),
            fill(p, *role),
            stroke(p, *color, *width)
        ),
        Kind::Polygon { points, fill: role, color, width } => {
            format!("<path{part} d=\"{}Z\"{}{}/>", path_data(points), fill(p, Some(*role)), stroke(p, *color, *width))
        }
        Kind::Path { points, color, width, dash } => format!(
            "<path{part} d=\"{}\" fill=\"none\"{} stroke-linejoin=\"round\"{}/>",
            path_data(points),
            stroke(p, *color, *width),
            dashed(dash)
        ),
        Kind::Circle { cx, cy, r, fill: role, color, width } => {
            format!("<circle{part} cx=\"{}\" cy=\"{}\" r=\"{}\"{}{}/>", n(*cx), n(*cy), n(*r), fill(p, *role), stroke(p, *color, *width))
        }
        Kind::Text { x, y, text, color, anchor, bold, size, rotate } => {
            let anchor = match anchor {
                Some(Anchor::Middle) => " text-anchor=\"middle\"",
                Some(Anchor::End) => " text-anchor=\"end\"",
                _ => "",
            };
            let weight = if *bold == Some(true) { " font-weight=\"600\"" } else { "" };
            let size = match size {
                Some(size) if *size != 0.0 && !size.is_nan() => format!(" font-size=\"{}\"", n(*size)),
                _ => String::new(),
            };
            let rotate = match rotate {
                Some(angle) if *angle != 0.0 && !angle.is_nan() => {
                    format!(" transform=\"rotate({} {} {})\"", js::number_to_string(*angle), n(*x), n(*y))
                }
                _ => String::new(),
            };
            format!(
                "<text{part} x=\"{}\" y=\"{}\" fill=\"{}\"{anchor}{weight}{size}{rotate}>{}</text>",
                n(*x),
                n(*y),
                p.color(*color),
                escape(text)
            )
        }
    };
    match shape.tip.as_ref().filter(|tip| !tip.is_empty()) {
        Some(tip) => format!("<g><title>{}</title>{svg}</g>", escape(tip)),
        None => svg,
    }
}

/// The drawing as a standalone SVG image, labelled for screen readers.
pub fn drawing_to_svg(drawing: &Drawing, palette: &ChartPalette) -> String {
    let label = escape(&drawing.label);
    let (width, height) = (js::number_to_string(drawing.width), js::number_to_string(drawing.height));
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" width=\"{width}\" height=\"{height}\" role=\"img\" aria-label=\"{label}\" font-family=\"{}\" font-size=\"{}\"><title>{label}</title>",
        FONT_FAMILY.replace('"', "&quot;"),
        js::number_to_string(drawing.font_size)
    );
    for shape in &drawing.shapes {
        svg.push_str(&shape_to_svg(shape, palette));
    }
    svg.push_str("</svg>");
    svg
}

/// The shape moved right by dx and down by dy.
pub(crate) fn moved(shape: &Shape, dx: f64, dy: f64) -> Shape {
    let mut shape = shape.clone();
    for mark in &mut shape.marks {
        mark.x += dx;
        mark.y += dy;
    }
    match &mut shape.kind {
        Kind::Line { x1, y1, x2, y2, .. } => {
            *x1 += dx;
            *x2 += dx;
            *y1 += dy;
            *y2 += dy;
        }
        Kind::Polygon { points, .. } | Kind::Path { points, .. } => {
            for point in points {
                point[0] += dx;
                point[1] += dy;
            }
        }
        Kind::Circle { cx, cy, .. } => {
            *cx += dx;
            *cy += dy;
        }
        Kind::Rect { x, y, .. } | Kind::Text { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
    }
    shape
}

/// Drawings one under the other, as one: the summary plots of several columns in a single image.
pub fn stack_drawings(drawings: &[Drawing], label: &str) -> Option<Drawing> {
    match drawings {
        [] => None,
        [one] => Some(Drawing { label: label.to_owned(), ..one.clone() }),
        _ => {
            let mut top = 0.0;
            let mut shapes = Vec::new();
            let mut width = f64::NEG_INFINITY;
            for drawing in drawings {
                shapes.extend(drawing.shapes.iter().map(|shape| moved(shape, 0.0, top)));
                top += drawing.height;
                width = js::max(width, drawing.width);
            }
            Some(Drawing { width, height: top, label: label.to_owned(), font_size: drawings[0].font_size, shapes })
        }
    }
}
