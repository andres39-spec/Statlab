//! The Assistant's report cards (P10): `assistant.<area>` checks the data behind another command's
//! result. A card's settings hold that command as a recipe step would (its id and its settings), so
//! the card runs again when the data change and works in recipes, plus what only the person knows:
//! the difference that would matter and whether the rows are in time order.

use crate::json::Js;
use crate::settings::valid;
use crate::shape::{Shape, nullable, num_from};

/// The areas of the Assistant, each with the commands its report card checks.
pub const AREAS: &[(&str, &[&str])] = &[
    (
        "assistant.msa",
        &[
            "stat.quality.gage.crossed",
            "stat.quality.gage.nested",
            "stat.quality.gage.type-1",
            "stat.quality.gage.linearity-bias",
            "stat.quality.attribute-agreement",
        ],
    ),
    (
        "assistant.capability",
        &[
            "stat.quality.capability.normal",
            "stat.quality.capability.nonnormal",
            "stat.quality.capability.binomial",
            "stat.quality.capability.poisson",
        ],
    ),
    (
        "assistant.graphs",
        &["graph.histogram", "graph.boxplot", "graph.individual-value", "graph.time-series", "graph.scatterplot", "graph.matrix"],
    ),
    (
        "assistant.tests",
        &[
            "stat.basic.one-t",
            "stat.basic.two-t",
            "stat.basic.paired-t",
            "stat.anova.one-way",
            "stat.basic.one-variance",
            "stat.basic.two-variances",
            "stat.anova.equal-variances",
            "stat.basic.one-proportion",
            "stat.basic.two-proportions",
            "stat.basic.one-poisson",
            "stat.basic.two-poisson",
            "stat.tables.cross-tabulation",
        ],
    ),
    (
        "assistant.regression",
        &["stat.regression.fitted-line", "stat.regression.fit", "stat.regression.binary-logistic", "stat.regression.poisson"],
    ),
    ("assistant.doe", &["stat.doe.factorial.analyze", "stat.doe.response-surface.analyze"]),
    (
        "assistant.control-charts",
        &[
            "stat.control-charts.individuals.i-mr",
            "stat.control-charts.subgroups.xbar-r",
            "stat.control-charts.subgroups.xbar-s",
            "stat.control-charts.attributes.p",
            "stat.control-charts.attributes.np",
            "stat.control-charts.attributes.c",
            "stat.control-charts.attributes.u",
            "stat.control-charts.attributes.laney-p",
            "stat.control-charts.attributes.laney-u",
            "stat.control-charts.rare-events.g",
        ],
    ),
];

/// The commands whose report card weighs a difference that matters: those with a power calculation.
pub const WITH_DIFFERENCE: &[&str] = &[
    "stat.basic.one-t",
    "stat.basic.two-t",
    "stat.basic.paired-t",
    "stat.anova.one-way",
    "stat.basic.one-proportion",
    "stat.basic.two-proportions",
    "stat.doe.factorial.analyze",
];

/// The commands an area's report card checks; none for an id that is not a card.
pub fn commands_of(id: &str) -> Option<&'static [&'static str]> {
    AREAS.iter().find(|(area, _)| *area == id).map(|(_, commands)| *commands)
}

/// The area whose card checks a command.
pub fn area_of(command: &str) -> Option<&'static str> {
    AREAS.iter().find(|(_, commands)| commands.contains(&command)).map(|(area, _)| *area)
}

/// Whether the card of an area asks for the difference that would matter.
fn asks_difference(id: &str) -> bool {
    matches!(id, "assistant.tests" | "assistant.doe")
}

/// Whether the card of an area asks if the rows are in time order.
fn asks_order(id: &str) -> bool {
    matches!(id, "assistant.tests" | "assistant.regression" | "assistant.capability")
}

/// The settings of a report card.
pub fn shape(id: &str) -> Option<Shape> {
    let mut fields = vec![("analysis", Shape::Step(commands_of(id)?))];
    if asks_difference(id) {
        fields.push(("difference", nullable(num_from(0.0, f64::INFINITY))));
    }
    if asks_order(id) {
        fields.push(("inOrder", Shape::Bool));
    }
    Some(Shape::Obj(fields))
}

/// What a card's step in a recipe may leave out. A capability study is read as made in the order of
/// its rows, as its own estimate of the spread already does; the others say so when they are.
pub fn defaults(id: &str) -> Vec<(&'static str, Js)> {
    let mut defaults = Vec::new();
    if asks_difference(id) {
        defaults.push(("difference", Js::Null));
    }
    if asks_order(id) {
        defaults.push(("inOrder", Js::Bool(id == "assistant.capability")));
    }
    defaults
}

/// The rules a card's dialog makes: the analysis one it could run, and a difference above 0 only
/// where the card weighs one.
pub fn ok(s: &Js) -> bool {
    let analysis = s.get("analysis");
    let Some(Js::String(command)) = analysis.and_then(|step| step.get("command")) else { return false };
    let Some(settings) = analysis.and_then(|step| step.get("settings")) else { return false };
    let difference = match s.get("difference") {
        Some(Js::Number(x)) => *x > 0.0 && WITH_DIFFERENCE.contains(&command.as_str()),
        _ => true,
    };
    difference && valid(command, settings)
}
