//! The settings of the test plans, the warranty analysis and the stability study (P11): their
//! defaults, the shapes `settings.rs` reads them with and the rules their dialogs keep.

use crate::json::Js;
use crate::shape::{Shape, choice, list, nullable, num_from, whole};

/// The kinds of test plan.
pub const PLANS: &[&str] = &["demonstration", "estimation", "accelerated"];
/// The distributions of a test plan.
pub const PLAN_FAMILIES: &[&str] =
    &["weibull", "exponential", "lognormal", "loglogistic", "normal", "logistic", "smallest-extreme", "largest-extreme"];
/// What a demonstration shows.
pub const PLAN_GOALS: &[&str] = &["reliability", "percentile", "mean", "scale"];
/// How the life and the stress go together.
pub const RELATIONS: &[&str] = &["arrhenius", "inverse", "log", "linear"];
/// The life distributions of a warranty analysis.
pub const WARRANTY_FAMILIES: &[&str] = &["weibull", "exponential", "lognormal", "loglogistic"];
/// What a period is, in words.
pub const PERIODS: &[&str] = &["period", "day", "week", "month", "quarter", "year"];
/// Which way a stability study's response is known to go.
pub const CHANGES: &[&str] = &["either", "falls", "rises"];
/// The most columns of returns, and periods to come.
pub const MOST_PERIODS: usize = 240;
/// The most ages to give the share returned at.
pub const MOST_AGES: usize = 50;
/// The most rows of a plan's table.
pub const PLAN_ROWS: usize = 100;

fn s(text: &str) -> Js {
    Js::String(text.to_owned())
}

fn field<'a>(settings: &'a Js, key: &str) -> &'a Js {
    settings.get(key).unwrap_or(&Js::Null)
}

fn n(settings: &Js, key: &str) -> f64 {
    match field(settings, key) {
        Js::Number(x) => *x,
        _ => f64::NAN,
    }
}

fn word<'a>(settings: &'a Js, key: &str) -> &'a str {
    match field(settings, key) {
        Js::String(text) => text,
        _ => "",
    }
}

fn numbers(settings: &Js, key: &str) -> Vec<f64> {
    items(settings, key).iter().map(|v| if let Js::Number(x) = v { *x } else { f64::NAN }).collect()
}

fn items<'a>(settings: &'a Js, key: &str) -> &'a [Js] {
    match field(settings, key) {
        Js::Array(items) => items,
        _ => &[],
    }
}

/// The settings a recipe may leave out, for each command of this family.
pub fn defaults(id: &str) -> Vec<(&'static str, Js)> {
    let none = || Js::Array(vec![]);
    match id {
        "stat.reliability.test-plans" => vec![
            ("shape", Js::Null),
            ("level", Js::Number(95.0)),
            ("sizes", none()),
            ("goal", s("reliability")),
            ("value", Js::Null),
            ("at", Js::Null),
            ("failures", Js::Array(vec![Js::Number(0.0)])),
            ("times", none()),
            ("target", s("percentile")),
            ("targetAt", Js::Null),
            ("planning", s("parameters")),
            ("scale", Js::Null),
            ("known", Js::Bool(false)),
            ("points", none()),
            ("censor", s("none")),
            ("stops", none()),
            ("precisions", none()),
            ("bound", s("lower")),
            ("sides", s("two")),
            ("relation", s("arrhenius")),
            ("design", Js::Null),
            ("stresses", none()),
            ("slope", Js::Null),
            ("allocation", s("optimal")),
            ("weights", none()),
        ],
        "stat.reliability.warranty" => vec![
            ("cells", s("age")),
            ("shipments", Js::Null),
            ("returns", none()),
            ("start", Js::Null),
            ("end", Js::Null),
            ("frequency", Js::Null),
            ("family", s("weibull")),
            ("given", Js::Bool(false)),
            ("shape", Js::Null),
            ("scale", Js::Null),
            ("warranty", Js::Null),
            ("ages", none()),
            ("periods", Js::Number(5.0)),
            ("production", none()),
            ("cost", Js::Null),
            ("level", Js::Number(95.0)),
            ("unit", s("period")),
        ],
        "stat.reliability.stability" => vec![
            ("batch", Js::Null),
            ("batches", s("fixed")),
            ("lower", Js::Null),
            ("upper", Js::Null),
            ("change", s("either")),
            ("percent", Js::Null),
            ("level", Js::Number(95.0)),
            ("alpha", Js::Number(0.25)),
            ("unit", s("month")),
            ("residuals", Js::Bool(false)),
        ],
        _ => vec![],
    }
}

/// The shape of a command's settings.
pub fn shape(id: &str) -> Option<Shape> {
    let any = || num_from(-1e300, 1e300);
    let positive = || num_from(0.0, 1e300);
    Some(match id {
        "stat.reliability.test-plans" => Shape::Obj(vec![
            ("plan", choice(PLANS)),
            ("family", choice(PLAN_FAMILIES)),
            ("shape", nullable(positive())),
            ("level", num_from(50.0, 99.99)),
            ("sizes", list(whole(1.0, 1e9), 0, PLAN_ROWS)),
            ("goal", choice(PLAN_GOALS)),
            ("value", nullable(any())),
            ("at", nullable(num_from(0.0, 100.0))),
            ("failures", list(whole(0.0, 1000.0), 0, PLAN_ROWS)),
            ("times", list(any(), 0, PLAN_ROWS)),
            ("target", choice(&["percentile", "reliability"])),
            ("targetAt", nullable(any())),
            ("planning", choice(&["parameters", "percentiles", "percentile"])),
            ("scale", nullable(any())),
            ("known", Shape::Bool),
            ("points", list(Shape::Obj(vec![("percent", num_from(0.0, 100.0)), ("time", any()), ("stress", nullable(any()))]), 0, 2)),
            ("censor", choice(&["none", "time", "percent", "inspections"])),
            ("stops", list(any(), 0, 50)),
            ("precisions", list(positive(), 0, PLAN_ROWS)),
            ("bound", choice(&["lower", "upper"])),
            ("sides", choice(&["one", "two"])),
            ("relation", choice(RELATIONS)),
            ("design", nullable(any())),
            ("stresses", list(any(), 0, 10)),
            ("slope", nullable(any())),
            ("allocation", choice(&["optimal", "equal", "given"])),
            ("weights", list(positive(), 0, 10)),
        ]),
        "stat.reliability.warranty" => Shape::Obj(vec![
            ("layout", choice(&["triangle", "intervals"])),
            ("cells", choice(&["age", "calendar"])),
            ("shipments", Shape::OptionalColumn),
            ("returns", list(Shape::Column, 0, MOST_PERIODS)),
            ("start", Shape::OptionalColumn),
            ("end", Shape::OptionalColumn),
            ("frequency", Shape::OptionalColumn),
            ("family", choice(WARRANTY_FAMILIES)),
            ("given", Shape::Bool),
            ("shape", nullable(positive())),
            ("scale", nullable(positive())),
            ("warranty", nullable(positive())),
            ("ages", list(positive(), 0, MOST_AGES)),
            ("periods", whole(0.0, MOST_PERIODS as f64)),
            ("production", list(num_from(0.0, 1e12), 0, MOST_PERIODS)),
            ("cost", nullable(positive())),
            ("level", num_from(50.0, 99.99)),
            ("unit", choice(PERIODS)),
        ]),
        "stat.reliability.stability" => Shape::Obj(vec![
            ("response", Shape::Column),
            ("time", Shape::Column),
            ("batch", Shape::OptionalColumn),
            ("batches", choice(&["fixed", "random"])),
            ("lower", nullable(any())),
            ("upper", nullable(any())),
            ("change", choice(CHANGES)),
            ("percent", nullable(num_from(50.0, 99.9999))),
            ("level", num_from(50.0, 99.99)),
            ("alpha", num_from(0.0, 1.0)),
            ("unit", choice(PERIODS)),
            ("residuals", Shape::Bool),
        ]),
        _ => return None,
    })
}

/// Whether a command's settings keep the rules its dialog does.
pub fn valid(id: &str, settings: &Js) -> bool {
    match id {
        "stat.reliability.test-plans" => plan_ok(settings),
        "stat.reliability.warranty" => warranty_ok(settings),
        "stat.reliability.stability" => stability_ok(settings),
        _ => true,
    }
}

/// Whether a family takes the logarithm of the life, so that its times are above 0.
pub fn is_log(family: &str) -> bool {
    matches!(family, "weibull" | "exponential" | "lognormal" | "loglogistic")
}

/// A test plan with what its kind needs: one of sizes and times (or precisions) given, times above 0
/// where the logarithm is taken, percents strictly between 0 and 100, a shape above 0.
fn plan_ok(settings: &Js) -> bool {
    let log = is_log(word(settings, "family"));
    let time = |t: f64| t.is_finite() && (!log || t > 0.0);
    let share = |p: f64| p > 0.0 && p < 100.0;
    let shaped = word(settings, "family") == "exponential" || n(settings, "shape") > 0.0;
    let one_of = |a: usize, b: usize| (a == 0) != (b == 0);
    let sizes = numbers(settings, "sizes");
    if word(settings, "plan") == "demonstration" {
        let (times, failures) = (numbers(settings, "times"), numbers(settings, "failures"));
        return shaped
            && time(n(settings, "value"))
            && (!matches!(word(settings, "goal"), "reliability" | "percentile") || share(n(settings, "at")))
            && one_of(sizes.len(), times.len())
            && times.iter().all(|t| time(*t))
            && !failures.is_empty()
            && failures.len() * (sizes.len() + times.len()) <= PLAN_ROWS;
    }
    let accelerated = word(settings, "plan") == "accelerated";
    let precisions = numbers(settings, "precisions");
    let stops = numbers(settings, "stops");
    let points = items(settings, "points");
    let points_ok = points.iter().all(|p| share(n(p, "percent")) && time(n(p, "time")) && (!accelerated || n(p, "stress").is_finite()));
    let ends = match word(settings, "censor") {
        "none" => true,
        "percent" => !accelerated && stops.len() == 1 && share(stops[0]),
        "time" => {
            (stops.len() == 1 || (accelerated && stops.len() == numbers(settings, "stresses").len())) && stops.iter().all(|t| time(*t))
        }
        _ => !stops.is_empty() && stops.iter().all(|t| time(*t)) && stops.windows(2).all(|pair| pair[0] < pair[1]),
    };
    let target = if word(settings, "target") == "percentile" { share(n(settings, "targetAt")) } else { time(n(settings, "targetAt")) };
    let shared = one_of(sizes.len(), precisions.len()) && precisions.iter().all(|d| *d > 0.0) && points_ok && ends && target;
    if accelerated {
        let stresses = numbers(settings, "stresses");
        let weights = numbers(settings, "weights");
        return shared
            && shaped
            && stresses.len() >= 2
            && (points.len() == 2 || (points.len() == 1 && n(settings, "slope").is_finite()))
            && n(settings, "design").is_finite()
            && (word(settings, "allocation") != "given"
                || (weights.len() == stresses.len() && weights.iter().filter(|w| **w > 0.0).count() >= 2));
    }
    shared
        && match word(settings, "planning") {
            "percentiles" => points.len() == 2 && word(settings, "family") != "exponential",
            "percentile" => points.len() == 1 && shaped,
            _ => shaped && time(n(settings, "scale")),
        }
}

/// A warranty analysis with the columns its layout needs, the parameters it is given above 0, and a
/// warranty and ages above 0. The absent columns are -1.
fn warranty_ok(settings: &Js) -> bool {
    let chosen = |key: &str| n(settings, key) >= 0.0;
    let shaped = word(settings, "family") == "exponential" || n(settings, "shape") > 0.0;
    let columns = if word(settings, "layout") == "triangle" {
        chosen("shipments") && !items(settings, "returns").is_empty()
    } else {
        chosen("start") && chosen("end")
    };
    columns
        && (field(settings, "given") != &Js::Bool(true) || (n(settings, "scale") > 0.0 && shaped))
        && (field(settings, "warranty") == &Js::Null || n(settings, "warranty") > 0.0)
        && numbers(settings, "ages").iter().all(|age| *age > 0.0)
}

/// A stability study with a limit, or two in order, and, for random batches, their column and the
/// percent of the units to keep inside.
fn stability_ok(settings: &Js) -> bool {
    let (lower, upper) = (n(settings, "lower"), n(settings, "upper"));
    let random = word(settings, "batches") == "random";
    (lower.is_finite() || upper.is_finite())
        && (lower.is_nan() || upper.is_nan() || lower < upper)
        && (field(settings, "percent") == &Js::Null || n(settings, "percent") > 50.0)
        && (!random || (n(settings, "batch") >= 0.0 && n(settings, "percent") > 50.0))
        && n(settings, "response") != n(settings, "time")
}
