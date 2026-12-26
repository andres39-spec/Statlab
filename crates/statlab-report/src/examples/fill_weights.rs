//! Example 4: is a two-head filler on target, and do its heads fill alike? Descriptive statistics,
//! a boxplot, Grubbs' and Dixon's outlier tests, a 1-sample Z test of each head against the target with the filler's known standard
//! deviation, Head 1's moving average, EWMA and CUSUM charts against the target and its Pre-Control against the label's limits, a 2-sample t test between the heads, the equivalence tests of Head 2 against the target
//! and of the two heads, the Wilcoxon and Mann-Whitney tests of their
//! medians, the bootstrap and randomization test, and the tests of their spread: each head's
//! standard deviation against the filler's, and the two heads' against each other.

use statlab_data::json::Js;
use statlab_data::worksheet::ColumnType;

use super::data::{FILL_HEAD_1, FILL_HEAD_2, numbers};
use super::example::{ColumnValues, Example, ExampleColumn, list, names, number, number_cells, object, step, text};
use super::notes::filler as N;
use crate::i18n::Localized;

/// The weight the line aims at, g.
pub const TARGET: f64 = 502.0;
/// The filler's standard deviation, known from the checkweigher's long record, g.
pub const SIGMA: f64 = 1.5;

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

fn numeric(key: &'static str, name: Localized, values: &str) -> ExampleColumn {
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(number_cells(numbers(values)))), formula: None }
}

pub fn fill_weights() -> Example {
    Example {
        id: "fill-weights",
        file: named("fill-weights", "pesos-de-llenado"),
        title: named("Fill weights on a two-head filler", "Pesos de llenado en una llenadora de dos cabezales"),
        summary: named(
            "Is the filler on target, and do its two heads fill alike? 30 jars of coffee from each head: descriptive statistics, a boxplot, Grubbs’ and Dixon’s outlier tests, a 1-sample Z test of each head against the 502 g target, Head 1’s moving average, EWMA and CUSUM charts and Pre-Control, a 2-sample t test between the heads, equivalence tests, the Wilcoxon and Mann-Whitney tests of their medians, bootstraps and a randomization test, and the tests of their spread.",
            "¿La llenadora está en su objetivo y sus dos cabezales llenan igual? 30 frascos de café de cada cabezal: estadística descriptiva, una gráfica de caja, las pruebas de valores atípicos de Grubbs y de Dixon, una prueba Z de 1 muestra de cada cabezal contra el objetivo de 502 g, las gráficas de promedio móvil, EWMA y CUSUM y el precontrol del cabezal 1, una prueba t de 2 muestras entre los cabezales, pruebas de equivalencia, las pruebas de Wilcoxon y de Mann-Whitney de sus medianas, bootstraps y una prueba de aleatorización, y las pruebas de su dispersión.",
        ),
        columns: vec![
            numeric("head1", named("Head 1", "Cabezal 1"), FILL_HEAD_1),
            numeric("head2", named("Head 2", "Cabezal 2"), FILL_HEAD_2),
        ],
        givens: &["500", "502", "1.5"],
        items: vec![
            N::intro,
            step("stat.basic.descriptive", |c, _| object([("columns", names(c, ["head1", "head2"]))])),
            N::descriptive,
            step("graph.boxplot", |c, _| object([("columns", names(c, ["head1", "head2"]))])),
            N::boxplot,
            step("stat.basic.outlier", |c, _| object([("columns", names(c, ["head1", "head2"]))])),
            N::outlier,
            step("stat.basic.outlier", |c, _| object([("columns", names(c, ["head1", "head2"])), ("method", text("r22"))])),
            N::dixon,
            step("stat.basic.one-z", |c, _| {
                object([("columns", names(c, ["head1", "head2"])), ("sigma", number(SIGMA)), ("hypothesized", number(TARGET))])
            }),
            N::oneZ,
            step("stat.power.one-z", |_, _| {
                object([
                    ("sizes", list([number(30.0)])),
                    ("differences", list([number(0.5), number(1.0)])),
                    ("powers", list([])),
                    ("sigma", number(SIGMA)),
                ])
            }),
            N::powerOneZ,
            step("stat.control-charts.time-weighted.moving-average", |c, _| {
                object([("columns", names(c, ["head1"])), ("target", number(TARGET)), ("sigma", number(SIGMA)), ("span", number(5.0))])
            }),
            N::movingAverage,
            step("stat.control-charts.time-weighted.ewma", |c, _| {
                object([
                    ("columns", names(c, ["head1"])),
                    ("target", number(TARGET)),
                    ("sigma", number(SIGMA)),
                    ("lambda", number(0.1)),
                    ("width", number(2.7)),
                ])
            }),
            N::ewma,
            step("stat.control-charts.time-weighted.cusum", |c, _| {
                object([("columns", names(c, ["head1"])), ("target", number(TARGET)), ("sigma", number(SIGMA))])
            }),
            N::cusum,
            step("stat.dominant-cause.pre-control", |c, _| {
                object([("column", text(c("head1"))), ("lsl", number(497.0)), ("usl", number(507.0))])
            }),
            N::preControl,
            step("stat.basic.two-t", |c, _| object([("first", text(c("head1"))), ("second", text(c("head2")))])),
            N::twoT,
            step("stat.power.two-t", |_, _| {
                object([
                    ("sizes", list([])),
                    ("differences", list([number(0.5), number(1.0)])),
                    ("powers", list([number(0.9)])),
                    ("sigma", number(SIGMA)),
                ])
            }),
            N::powerTwoT,
            step("stat.equivalence.one-sample", |c, _| {
                object([("column", text(c("head2"))), ("target", number(TARGET)), ("lower", number(-1.0)), ("upper", number(1.0))])
            }),
            N::equivalenceOne,
            step("stat.equivalence.two-sample", |c, _| {
                object([("test", text(c("head2"))), ("reference", text(c("head1"))), ("lower", number(-1.0)), ("upper", number(1.0))])
            }),
            N::equivalenceTwo,
            step("stat.nonparametrics.wilcoxon", |c, _| {
                object([("columns", names(c, ["head1", "head2"])), ("hypothesized", number(TARGET))])
            }),
            N::wilcoxon,
            step("stat.nonparametrics.mann-whitney", |c, _| object([("first", text(c("head1"))), ("second", text(c("head2")))])),
            N::mannWhitney,
            step("stat.resampling.bootstrap-two", |c, _| {
                object([("first", text(c("head1"))), ("second", text(c("head2"))), ("statistic", text("median"))])
            }),
            N::bootstrapTwo,
            step("stat.resampling.randomization", |c, _| object([("first", text(c("head1"))), ("second", text(c("head2")))])),
            N::randomization,
            step("stat.basic.one-variance", |c, _| object([("columns", names(c, ["head1", "head2"])), ("hypothesized", number(SIGMA))])),
            N::oneVariance,
            step("stat.resampling.bootstrap-one", |c, _| object([("columns", names(c, ["head1", "head2"])), ("statistic", text("stdev"))])),
            N::bootstrapOne,
            step("stat.power.one-variance", |_, _| {
                object([
                    ("sizes", list([number(30.0)])),
                    ("ratios", list([number(1.25), number(1.5)])),
                    ("powers", list([])),
                    ("alternative", text("greater")),
                ])
            }),
            N::powerOneVariance,
            step("stat.basic.two-variances", |c, _| object([("first", text(c("head1"))), ("second", text(c("head2")))])),
            N::twoVariances,
            step("stat.power.two-variances", |_, _| {
                object([("sizes", list([number(30.0)])), ("ratios", list([])), ("powers", list([number(0.8)])), ("method", text("levene"))])
            }),
            N::powerTwoVariances,
            step("stat.power.tolerance-intervals", |_, _| {
                object([("coverage", number(95.0)), ("sizes", list([number(30.0), number(100.0)]))])
            }),
            N::toleranceIntervals,
            step("stat.quality.tolerance-intervals", |c, _| {
                object([("columns", names(c, ["head1", "head2"])), ("coverage", number(95.0)), ("confidence", number(95.0))])
            }),
            N::toleranceInterval,
            step("assistant.tests", |c, _| {
                let settings = object([("first", text(c("head1"))), ("second", text(c("head2")))]);
                object([
                    ("analysis", object([("command", text("stat.basic.two-t")), ("settings", settings)])),
                    ("difference", number(1.0)),
                    ("inOrder", Js::Bool(true)),
                ])
            }),
            N::reportCard,
            N::conclusion,
        ],
    }
}
