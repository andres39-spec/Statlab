//! Example 4: is a two-head filler on target, and do its heads fill alike? Descriptive statistics,
//! a boxplot, a 1-sample Z test of each head against the target with the filler's known standard
//! deviation, and a 2-sample t test between the heads.

use statlab_data::worksheet::ColumnType;

use super::data::{FILL_HEAD_1, FILL_HEAD_2, numbers};
use super::example::{ColumnValues, Example, ExampleColumn, names, number, number_cells, object, step, text};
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
            "Is the filler on target, and do its two heads fill alike? 30 jars of coffee from each head: descriptive statistics, a boxplot, a 1-sample Z test of each head against the 502 g target, and a 2-sample t test between the heads.",
            "¿La llenadora está en su objetivo y sus dos cabezales llenan igual? 30 frascos de café de cada cabezal: estadística descriptiva, una gráfica de caja, una prueba Z de 1 muestra de cada cabezal contra el objetivo de 502 g y una prueba t de 2 muestras entre los cabezales.",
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
            step("stat.basic.one-z", |c, _| {
                object([("columns", names(c, ["head1", "head2"])), ("sigma", number(SIGMA)), ("hypothesized", number(TARGET))])
            }),
            N::oneZ,
            step("stat.basic.two-t", |c, _| object([("first", text(c("head1"))), ("second", text(c("head2")))])),
            N::twoT,
            N::conclusion,
        ],
    }
}
