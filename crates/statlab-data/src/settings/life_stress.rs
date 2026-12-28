//! The settings of the reliability commands that relate life or strength to a stress (P11):
//! accelerated life testing, regression with life data and probit analysis, with the rules their
//! dialogs keep.

use super::{MANY, REGRESSION_MODELS, field, is_column, items, maybe, means_level, n, obj, word};
use crate::json::Js;
use crate::recipe::s;
use crate::shape::{Shape, choice, columns, list, nullable, num, num_from};

/// The distributions of a life; probit analysis takes all but the exponential.
pub const LIFE_FAMILIES: &[&str] =
    &["weibull", "lognormal", "exponential", "loglogistic", "normal", "logistic", "smallest-extreme", "largest-extreme"];
/// How life goes with a stress.
pub const STRESS_RELATIONS: &[&str] = &["arrhenius", "inverse", "power", "linear"];
/// The most conditions of use, percents or times asked for.
const MOST_ASKED: usize = 50;

/// Where the lives are.
fn life_fields() -> Vec<(&'static str, Shape)> {
    vec![
        ("times", Shape::Column),
        ("ends", Shape::OptionalColumn),
        ("status", Shape::OptionalColumn),
        ("failed", nullable(Shape::Text(200))),
        ("frequency", Shape::OptionalColumn),
        ("family", choice(LIFE_FAMILIES)),
    ]
}

/// What the fit is asked for.
fn asked_fields() -> Vec<(&'static str, Shape)> {
    vec![
        ("given", nullable(num_from(0.0, 1e12))),
        ("percents", list(num_from(0.0, 100.0), 0, MOST_ASKED)),
        ("survivalAt", list(num(), 0, MOST_ASKED)),
        ("level", means_level()),
        ("residuals", Shape::Bool),
    ]
}

pub(super) fn shape(id: &str) -> Option<Shape> {
    let mut fields = life_fields();
    match id {
        "stat.reliability.accelerated-life" => {
            fields.extend([
                ("stress", Shape::Column),
                ("relation", choice(STRESS_RELATIONS)),
                ("stress2", Shape::OptionalColumn),
                ("relation2", choice(STRESS_RELATIONS)),
                ("interaction", Shape::Bool),
                ("design", list(num(), 0, MOST_ASKED)),
                ("design2", list(num(), 0, MOST_ASKED)),
            ]);
            fields.extend(asked_fields());
        }
        "stat.reliability.life-regression" => {
            fields.extend([
                ("continuous", columns(0, MANY)),
                ("categorical", columns(0, MANY)),
                ("model", choice(REGRESSION_MODELS)),
                ("predict", Shape::Bool),
            ]);
            fields.extend(asked_fields());
        }
        "stat.reliability.probit" => {
            fields = vec![
                ("response", Shape::Column),
                ("trials", Shape::OptionalColumn),
                ("event", nullable(Shape::Text(200))),
                ("stress", Shape::Column),
                ("group", Shape::OptionalColumn),
                ("family", choice(&LIFE_FAMILIES.iter().copied().filter(|&f| f != "exponential").collect::<Vec<_>>())),
                ("natural", num_from(0.0, 1.0)),
                ("estimateNatural", Shape::Bool),
                ("percents", list(num_from(0.0, 100.0), 0, MOST_ASKED)),
                ("stresses", list(num(), 0, MOST_ASKED)),
                ("level", means_level()),
            ];
        }
        _ => return None,
    }
    Some(obj(fields))
}

/// The columns given among some settings, none of them twice.
fn apart(s: &Js, keys: &[&str], lists: &[&str]) -> bool {
    let mut chosen: Vec<f64> = keys.iter().filter(|key| is_column(s, key)).map(|key| n(s, key)).collect();
    chosen.extend(lists.iter().flat_map(|key| items(s, key)).filter_map(maybe));
    let count = chosen.len();
    chosen.sort_by(f64::total_cmp);
    chosen.dedup();
    chosen.len() == count
}

fn numbers(s: &Js, key: &str) -> Vec<f64> {
    items(s, key).iter().filter_map(maybe).collect()
}

/// Whether a distribution takes times (or stresses) above 0.
fn of_logs(s: &Js) -> bool {
    matches!(word(s, "family"), "weibull" | "lognormal" | "exponential" | "loglogistic")
}

/// Percents strictly between 0 and 100, times above 0 where the distribution needs them, a shape or
/// scale given above 0 (the exponential's is always 1), and the lives' ends or statuses, not both.
fn life_ok(s: &Js) -> bool {
    let given = maybe(field(s, "given"));
    numbers(s, "percents").iter().all(|&p| p > 0.0 && p < 100.0)
        && (!of_logs(s) || numbers(s, "survivalAt").iter().all(|&t| t > 0.0))
        && given.is_none_or(|v| v > 0.0 && word(s, "family") != "exponential")
        && !(is_column(s, "ends") && is_column(s, "status"))
}

/// The values of a stress in use where its relation can take them.
fn design_ok(s: &Js, relation: &str, design: &str) -> bool {
    let least = match word(s, relation) {
        "arrhenius" | "inverse" => -273.15,
        "power" => 0.0,
        _ => f64::NEG_INFINITY,
    };
    numbers(s, design).iter().all(|&v| v > least)
}

pub(super) fn valid(id: &str, s: &Js) -> bool {
    let life = ["times", "ends", "status", "frequency"];
    match id {
        "stat.reliability.accelerated-life" => {
            let two = is_column(s, "stress2");
            let same = items(s, "design").len() == items(s, "design2").len();
            life_ok(s)
                && apart(s, &[&life[..], &["stress", "stress2"]].concat(), &[])
                && design_ok(s, "relation", "design")
                && if two { same && design_ok(s, "relation2", "design2") } else { items(s, "design2").is_empty() }
        }
        "stat.reliability.life-regression" => {
            life_ok(s)
                && apart(s, &life, &["continuous", "categorical"])
                && items(s, "continuous").len() + items(s, "categorical").len() > 0
        }
        "stat.reliability.probit" => {
            apart(s, &["response", "trials", "stress", "group"], &[])
                && n(s, "natural") < 1.0
                && numbers(s, "percents").iter().all(|&p| p > 0.0 && p < 100.0)
                && (!of_logs(s) || numbers(s, "stresses").iter().all(|&t| t >= 0.0))
        }
        _ => true,
    }
}

/// What a recipe may leave out.
pub(crate) fn defaults(id: &str) -> Vec<(&'static str, Js)> {
    let none = || Js::Array(Vec::new());
    let asked = |percents: &[f64]| Js::Array(percents.iter().map(|&p| Js::Number(p)).collect());
    let mut fields =
        vec![("ends", Js::Null), ("status", Js::Null), ("failed", Js::Null), ("frequency", Js::Null), ("family", s("weibull"))];
    let fit = [
        ("given", Js::Null),
        ("percents", asked(&[1.0, 5.0, 10.0, 50.0])),
        ("survivalAt", none()),
        ("level", Js::Number(95.0)),
        ("residuals", Js::Bool(true)),
    ];
    match id {
        "stat.reliability.accelerated-life" => {
            fields.extend([
                ("relation", s("arrhenius")),
                ("stress2", Js::Null),
                ("relation2", s("power")),
                ("interaction", Js::Bool(false)),
                ("design", none()),
                ("design2", none()),
            ]);
            fields.extend(fit);
        }
        "stat.reliability.life-regression" => {
            fields.extend([("continuous", none()), ("categorical", none()), ("model", s("linear")), ("predict", Js::Bool(false))]);
            fields.extend(fit);
        }
        "stat.reliability.probit" => {
            return vec![
                ("trials", Js::Null),
                ("event", Js::Null),
                ("group", Js::Null),
                ("family", s("normal")),
                ("natural", Js::Number(0.0)),
                ("estimateNatural", Js::Bool(false)),
                ("percents", asked(&[1.0, 5.0, 10.0, 50.0])),
                ("stresses", none()),
                ("level", Js::Number(95.0)),
            ];
        }
        _ => return Vec::new(),
    }
    fields
}
