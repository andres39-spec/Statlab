//! Example 5: which settings make the strongest spot weld? A 2³ factorial with two replicates
//! (the Learn articles' welding experiment): the main effects plot of current, weld time and
//! electrode force, and the interaction plot of each pair.

use statlab_data::worksheet::ColumnType;

use super::example::{ColumnValues, Example, ExampleColumn, names, number_cells, object, step};
use super::notes::welding as N;
use crate::i18n::Localized;

/// A run of the design: current (kA), weld time (cycles), electrode force (kN) and the two welds'
/// tensile-shear strength (kN).
type Run = (f64, f64, f64, f64, f64);

/// The 8 runs of the design, each welded twice.
const RUNS: [Run; 8] = [
    (8.0, 10.0, 2.5, 5.58, 5.60),
    (8.0, 10.0, 3.5, 5.06, 5.05),
    (8.0, 16.0, 2.5, 5.58, 5.83),
    (8.0, 16.0, 3.5, 4.81, 5.19),
    (10.0, 10.0, 2.5, 6.57, 6.19),
    (10.0, 10.0, 3.5, 6.06, 5.71),
    (10.0, 16.0, 2.5, 7.29, 7.43),
    (10.0, 16.0, 3.5, 7.09, 6.93),
];

fn named(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

/// One column of the 16 welds, the replicates of each run one after the other.
fn column(key: &'static str, name: Localized, value: fn(&Run, usize) -> f64) -> ExampleColumn {
    let values: Vec<f64> = RUNS.iter().flat_map(|run| [value(run, 0), value(run, 1)]).collect();
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(number_cells(values))), formula: None }
}

pub fn spot_welding() -> Example {
    Example {
        id: "spot-welding",
        file: named("spot-welding", "soldadura-por-puntos"),
        title: named("Settings for a spot weld", "Ajustes de una soldadura por puntos"),
        summary: named(
            "Which current, weld time and electrode force make the strongest weld? A 2³ factorial with two welds per run: the main effects plot shows what each setting does, and the interaction plot which settings depend on each other.",
            "¿Qué corriente, tiempo de soldadura y fuerza del electrodo dan la soldadura más fuerte? Un factorial 2³ con dos soldaduras por corrida: la gráfica de efectos principales muestra qué hace cada ajuste, y la gráfica de interacción qué ajustes dependen entre sí.",
        ),
        columns: vec![
            column("current", named("Current", "Corriente"), |run, _| run.0),
            column("time", named("Weld time", "Tiempo de soldadura"), |run, _| run.1),
            column("force", named("Force", "Fuerza"), |run, _| run.2),
            column("strength", named("Strength", "Resistencia"), |run, rep| if rep == 0 { run.3 } else { run.4 }),
        ],
        givens: &["2", "8", "10", "16", "2.5", "3.5"],
        items: vec![
            N::intro,
            step("stat.anova.main-effects", |c, _| {
                object([("columns", names(c, ["strength"])), ("factors", names(c, ["current", "time", "force"]))])
            }),
            N::mainEffects,
            step("stat.anova.interaction", |c, _| {
                object([
                    ("columns", names(c, ["strength"])),
                    ("factors", names(c, ["current", "time", "force"])),
                    ("full", statlab_data::json::Js::Bool(false)),
                ])
            }),
            N::interaction,
            N::conclusion,
        ],
    }
}
