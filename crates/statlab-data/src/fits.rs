//! The settings of individual distribution identification, the Johnson transformation and automated
//! capability (P11): their shapes, what a recipe may leave out and the rules their dialogs make.

use crate::json::Js;
use crate::shape::{Shape, choice, columns, list, literal, nullable, num, num_from};

/// The distributions an identification fits, and its two transformations, in the dialog's order.
pub const FAMILIES: &[&str] = &[
    "normal",
    "lognormal",
    "lognormal3",
    "exponential",
    "exponential2",
    "weibull",
    "weibull3",
    "smallest-extreme",
    "largest-extreme",
    "gamma",
    "gamma3",
    "logistic",
    "loglogistic",
    "loglogistic3",
    "box-cox",
    "johnson",
];

/// The percentiles an identification gives unless others are asked for: the median, the ends that
/// a normal's mean ± 3 standard deviations stand for, and those that leave out 1 value in 200.
pub const PERCENTS: &[f64] = &[0.135, 0.5, 50.0, 99.5, 99.865];
pub const MOST_PERCENTS: usize = 50;
const MANY: usize = 100;

fn word<'a>(s: &'a Js, key: &str) -> &'a str {
    match s.get(key) {
        Some(Js::String(text)) => text,
        _ => "",
    }
}

fn number(s: &Js, key: &str) -> Option<f64> {
    match s.get(key) {
        Some(Js::Number(x)) => Some(*x),
        _ => None,
    }
}

fn items<'a>(s: &'a Js, key: &str) -> &'a [Js] {
    match s.get(key) {
        Some(Js::Array(items)) => items,
        _ => &[],
    }
}

fn once(items: &[Js]) -> bool {
    items.iter().enumerate().all(|(i, item)| !items[..i].contains(item))
}

/// The settings of one of these commands; none for another.
pub fn shape(id: &str) -> Option<Shape> {
    let confidence = ("confidence", Shape::Percent { min: 50.0, max: 99.99 });
    Some(Shape::Obj(match id {
        "stat.quality.distribution-id" => vec![
            ("columns", columns(1, MANY)),
            ("families", list(choice(FAMILIES), 1, FAMILIES.len())),
            ("percents", list(num_from(0.0, 100.0), 0, MOST_PERCENTS)),
            confidence,
            ("lambda", choice(&["rounded", "optimal"])),
            ("criterion", num_from(0.0, 1.0)),
        ],
        "stat.quality.johnson" => vec![("columns", columns(1, MANY)), ("criterion", num_from(0.0, 1.0)), ("store", Shape::Bool)],
        "stat.quality.capability.automated" => vec![
            ("layout", choice(&["column", "rows"])),
            ("columns", columns(1, MANY)),
            (
                "subgroup",
                Shape::Tagged {
                    key: "kind",
                    variants: vec![
                        ("number", Shape::Obj(vec![("kind", literal("number")), ("value", num_from(1.0, 1e9))])),
                        ("column", Shape::Obj(vec![("kind", literal("column")), ("column", Shape::Column)])),
                    ],
                },
            ),
            ("lsl", nullable(num())),
            ("usl", nullable(num())),
            ("alpha", num_from(0.001, 0.5)),
            confidence,
        ],
        _ => return None,
    }))
}

/// What a recipe's step may leave out.
pub fn defaults(id: &str) -> Vec<(&'static str, Js)> {
    let s = |text: &str| Js::String(text.to_owned());
    match id {
        "stat.quality.distribution-id" => vec![
            ("families", Js::Array(FAMILIES.iter().map(|id| s(id)).collect())),
            ("percents", Js::Array(PERCENTS.iter().map(|p| Js::Number(*p)).collect())),
            ("confidence", Js::Number(95.0)),
            ("lambda", s("rounded")),
            ("criterion", Js::Number(0.1)),
        ],
        "stat.quality.johnson" => vec![("criterion", Js::Number(0.1)), ("store", Js::Bool(false))],
        "stat.quality.capability.automated" => {
            vec![
                ("layout", s("column")),
                ("lsl", Js::Null),
                ("usl", Js::Null),
                ("alpha", Js::Number(0.05)),
                ("confidence", Js::Number(95.0)),
            ]
        }
        _ => Vec::new(),
    }
}

/// The rules beyond the shape; none for another command.
pub fn ok(id: &str, s: &Js) -> Option<bool> {
    let inside = |value: Option<f64>, from: f64, to: f64| value.is_some_and(|v| v > from && v < to);
    Some(match id {
        "stat.quality.distribution-id" => {
            once(items(s, "columns"))
                && once(items(s, "families"))
                && items(s, "percents").iter().all(|p| matches!(p, Js::Number(p) if *p > 0.0 && *p < 100.0))
                && inside(number(s, "criterion"), 0.0, 1.0)
        }
        "stat.quality.johnson" => once(items(s, "columns")) && inside(number(s, "criterion"), 0.0, 1.0),
        "stat.quality.capability.automated" => {
            let limits = match (number(s, "lsl"), number(s, "usl")) {
                (Some(l), Some(u)) => l < u,
                (l, u) => l.is_some() || u.is_some(),
            };
            let count = items(s, "columns").len();
            let grouped = match s.get("subgroup") {
                Some(subgroup) if word(subgroup, "kind") == "column" => subgroup.get("column") != items(s, "columns").first(),
                Some(subgroup) => number(subgroup, "value").is_some_and(|v| v >= 1.0 && v.fract() == 0.0),
                None => false,
            };
            limits && once(items(s, "columns")) && if word(s, "layout") == "rows" { count >= 2 } else { count == 1 && grouped }
        }
        _ => return None,
    })
}
