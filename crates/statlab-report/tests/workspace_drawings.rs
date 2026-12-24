//! Every workspace tool's drawing over data at the edges: huge, tiny, negative, out-of-range and
//! fractional numbers in every number field, every choice, every box ticked. A drawing never writes
//! NaN or Infinity into its SVG, its tooltips or its alternative text, and never panics.

use statlab_data::json::Js;
use statlab_data::workspace::{FieldDef, FieldKind, Section, tools};
use statlab_report::charts::shapes::{APP_PALETTE, Drawing, Kind, drawing_to_svg};
use statlab_report::workspace::tool_drawing;

const EDGES: [f64; 10] = [1e308, -1e308, 5e-324, 0.0, -5.0, 11.0, 2.5, 1e15, -1e-300, 3.0];

fn value(field: &FieldDef, i: usize, n: usize) -> Option<Js> {
    let at = i + n;
    Some(match field.kind {
        FieldKind::Text | FieldKind::LongText => Js::String(format!("{} {at}", field.key)),
        FieldKind::Date => Js::String(["2027-01-04", "2026-12-31", "1900-01-01", "9999-12-31", "not a date"][at % 5].into()),
        FieldKind::Number => Js::Number(EDGES[at % EDGES.len()]),
        FieldKind::Check => Js::Bool(at.is_multiple_of(2)),
        FieldKind::Choice(options) => Js::String(options[at % options.len()].0.into()),
        FieldKind::Computed(_) => return None,
    })
}

fn fields(fields: &[FieldDef], i: usize, n: usize) -> Vec<(String, Js)> {
    fields.iter().filter_map(|field| value(field, i, n).map(|v| (field.key.to_owned(), v))).collect()
}

/// A tool's data with every field filled from the edges, shifted by `n`, and `rows` rows a table.
fn data(sections: &[Section], n: usize, rows: usize) -> Js {
    let mut all = Vec::new();
    for section in sections {
        match section {
            Section::Fields { fields: list, .. } => all.extend(fields(list, 0, n)),
            Section::Table(table) => {
                let items = (0..rows).map(|i| Js::Object(fields(table.columns, i, n))).collect();
                all.push((table.key.to_owned(), Js::Array(items)));
            }
        }
    }
    Js::Object(all)
}

fn finite(drawing: &Drawing) -> bool {
    let ok = |x: &f64| x.is_finite();
    drawing.shapes.iter().all(|shape| match &shape.kind {
        Kind::Line { x1, y1, x2, y2, width, .. } => [x1, y1, x2, y2, width].into_iter().all(ok),
        Kind::Rect { x, y, w, h, width, .. } => [x, y, w, h, width].into_iter().all(ok),
        Kind::Polygon { points, width, .. } | Kind::Path { points, width, .. } => {
            ok(width) && points.iter().all(|p| p[0].is_finite() && p[1].is_finite())
        }
        Kind::Circle { cx, cy, r, width, .. } => [cx, cy, r, width].into_iter().all(ok),
        Kind::Text { x, y, size, rotate, .. } => {
            ok(x) && ok(y) && size.is_none_or(|s| s.is_finite()) && rotate.is_none_or(|r| r.is_finite())
        }
    })
}

#[test]
fn no_drawing_writes_nan_or_infinity() {
    let mut failures = Vec::new();
    for def in tools() {
        for n in 0..EDGES.len() {
            for rows in [1, 4] {
                let data = data(def.sections, n, rows);
                for lang in ["en", "es"] {
                    let Some(drawing) = tool_drawing(def.kind, &data, lang) else { continue };
                    let svg = drawing_to_svg(&drawing, &APP_PALETTE);
                    let words: Vec<&str> = std::iter::once(drawing.label.as_str())
                        .chain(drawing.shapes.iter().filter_map(|shape| shape.tip.as_deref()))
                        .chain(drawing.shapes.iter().filter_map(|shape| match &shape.kind {
                            Kind::Text { text, .. } => Some(text.as_str()),
                            _ => None,
                        }))
                        .collect();
                    let bad_word = words.iter().find(|w| {
                        w.split(|c: char| !c.is_alphanumeric()).any(|token| matches!(token, "NaN" | "Infinity" | "inf" | "infinity"))
                    });
                    if !finite(&drawing) || svg.contains("NaN") || svg.contains("Infinity") || bad_word.is_some() {
                        failures.push(format!("{} (edge {n}, {rows} rows, {lang}): {:?}", def.kind, bad_word));
                    }
                }
            }
        }
    }
    failures.dedup_by(|a, b| a.split(' ').next() == b.split(' ').next());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
