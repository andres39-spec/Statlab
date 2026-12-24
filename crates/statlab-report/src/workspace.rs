//! The project workspace's outputs (P4): each tool's drawing, family by family, and the storyboard
//! report that tells the whole project phase by phase.

pub mod decisions;
pub mod define;
pub mod ideas;
pub mod improve;
pub mod lean;
pub mod lock;
pub mod maps;
pub mod risk;
pub mod storyboard;

use crate::charts::shapes::{Drawing, Kind, Shape};
use statlab_data::json::Js;
use statlab_data::workspace::{Family, tool};

/// A count with its noun in the right number: "1 feature", "2 features"; "1 característica",
/// "2 características". `en` and `es` are each the singular and the plural.
pub(crate) fn count_of(lang: &str, n: usize, en: (&str, &str), es: (&str, &str)) -> String {
    let (one, many) = if lang == "es" { es } else { en };
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A tool's drawing (a fishbone, a process map, a Gantt chart…), or `None` for a tool that is a
/// form and its tables only. `lang` is "en" or "es".
pub fn tool_drawing(kind: &str, data: &Js, lang: &str) -> Option<Drawing> {
    let mut drawing = match tool(kind)?.family {
        Family::Define => define::draw(kind, data, lang),
        Family::Maps => maps::draw(kind, data, lang),
        Family::Ideas => ideas::draw(kind, data, lang),
        Family::Risk => risk::draw(kind, data, lang),
        Family::Decisions => decisions::draw(kind, data, lang),
        Family::Lean => lean::draw(kind, data, lang),
        Family::Improve => improve::draw(kind, data, lang),
    }?;
    // A mark placed by a number past the largest double (a total of 1e308 and 1e308) has no place
    // on the page: it is left out rather than written as NaN into the SVG and the PDF.
    drawing.shapes.retain(is_placed);
    (drawing.width.is_finite() && drawing.height.is_finite()).then_some(drawing)
}

/// What a drawing writes for a number it cannot show, as a total past the largest double.
pub(crate) const NO_VALUE: &str = "—";

/// Whether every number that places and sizes a shape is finite.
fn is_placed(shape: &Shape) -> bool {
    let all = |values: &[f64]| values.iter().all(|x| x.is_finite());
    match &shape.kind {
        Kind::Line { x1, y1, x2, y2, width, .. } => all(&[*x1, *y1, *x2, *y2, *width]),
        Kind::Rect { x, y, w, h, width, .. } => all(&[*x, *y, *w, *h, *width]),
        Kind::Polygon { points, width, .. } | Kind::Path { points, width, .. } => {
            width.is_finite() && points.iter().all(|point| all(point))
        }
        Kind::Circle { cx, cy, r, width, .. } => all(&[*cx, *cy, *r, *width]),
        Kind::Text { x, y, size, rotate, .. } => all(&[*x, *y, size.unwrap_or(0.0), rotate.unwrap_or(0.0)]),
    }
}
