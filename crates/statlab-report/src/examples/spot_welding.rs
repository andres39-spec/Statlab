//! Example 5: which settings make the strongest spot weld? A 2³ factorial with two replicates
//! (the Learn articles' welding experiment): the main effects plot of current, weld time and
//! electrode force, the interaction plot of each pair, and a Friedman test of the 8 settings, each
//! welded once a day on two days; then a 2×2 crossover trial of new electrode caps on the 8 weld
//! guns, tested for equivalence with the current caps.

use statlab_data::worksheet::ColumnType;

use super::example::{ColumnValues, Example, ExampleColumn, names, number, number_cells, object, step, text, text_cells};
use super::notes::welding as N;
use crate::i18n::{Lang, Localized};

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

/// Each weld's run of the design, 1 to 8, as the treatment the Friedman test compares.
fn settings() -> ExampleColumn {
    let values: Vec<f64> = (1..=RUNS.len()).flat_map(|run| [run as f64; 2]).collect();
    ExampleColumn {
        key: "setting",
        name: named("Setting", "Ajuste"),
        kind: ColumnType::Numeric,
        values: Some(ColumnValues::Same(number_cells(values))),
        formula: None,
    }
}

/// The electrode cap trial, a 2×2 crossover: each of 8 weld guns welded one test coupon with the
/// current caps and one with the new ones, guns 1 to 4 the current caps first and guns 5 to 8 the new
/// ones first; each gun's strength (kN) in the first and second period.
const CAP_TRIAL: [(f64, f64); 8] =
    [(6.12, 6.05), (5.88, 5.95), (6.31, 6.18), (6.02, 6.10), (5.97, 6.08), (6.25, 6.21), (5.84, 5.99), (6.14, 6.07)];

/// The caps' names: the current ones and the new ones.
fn caps(lang: Lang) -> [&'static str; 2] {
    match lang {
        Lang::En => ["Current", "New"],
        Lang::Es => ["Actual", "Nuevo"],
    }
}

fn numeric(key: &'static str, name: Localized, values: Vec<f64>) -> ExampleColumn {
    ExampleColumn { key, name, kind: ColumnType::Numeric, values: Some(ColumnValues::Same(number_cells(values))), formula: None }
}

/// The cap trial's columns: the gun, the period, the cap and the strength, a row per weld.
fn cap_trial() -> Vec<ExampleColumn> {
    let rows = 0..2 * CAP_TRIAL.len();
    vec![
        numeric("gun", named("Gun", "Pistola"), rows.clone().map(|row| (row / 2 + 1) as f64).collect()),
        numeric("period", named("Period", "Periodo"), rows.clone().map(|row| (row % 2 + 1) as f64).collect()),
        ExampleColumn {
            key: "cap",
            name: named("Cap", "Capuchón"),
            kind: ColumnType::Text,
            values: Some(ColumnValues::ByLang(Box::new(|lang| {
                let [current, new] = caps(lang);
                // Guns 1 to 4 weld with the current caps first, guns 5 to 8 with the new ones.
                text_cells((0..2 * CAP_TRIAL.len()).map(move |row| if (row / 2 < 4) == (row % 2 == 0) { current } else { new }))
            }))),
            formula: None,
        },
        numeric(
            "capStrength",
            named("Cap trial", "Prueba de capuchones"),
            CAP_TRIAL.iter().flat_map(|&(first, second)| [first, second]).collect(),
        ),
    ]
}

pub fn spot_welding() -> Example {
    Example {
        id: "spot-welding",
        file: named("spot-welding", "soldadura-por-puntos"),
        title: named("Settings for a spot weld", "Ajustes de una soldadura por puntos"),
        summary: named(
            "Which current, weld time and electrode force make the strongest weld? A 2³ factorial with two welds per run: the main effects plot shows what each setting does, and the interaction plot which settings depend on each other, the Friedman test whether the 8 settings differ, day by day, and a crossover trial whether new electrode caps weld as strongly as the current ones.",
            "¿Qué corriente, tiempo de soldadura y fuerza del electrodo dan la soldadura más fuerte? Un factorial 2³ con dos soldaduras por corrida: la gráfica de efectos principales muestra qué hace cada ajuste, la gráfica de interacción qué ajustes dependen entre sí, la prueba de Friedman si los 8 ajustes difieren, día por día, y un ensayo cruzado si los capuchones de electrodo nuevos sueldan tan fuerte como los actuales.",
        ),
        columns: vec![
            column("current", named("Current", "Corriente"), |run, _| run.0),
            column("time", named("Weld time", "Tiempo de soldadura"), |run, _| run.1),
            column("force", named("Force", "Fuerza"), |run, _| run.2),
            column("strength", named("Strength", "Resistencia"), |run, rep| if rep == 0 { run.3 } else { run.4 }),
            settings(),
            column("day", named("Day", "Día"), |_, rep| (rep + 1) as f64),
        ]
        .into_iter()
        .chain(cap_trial())
        .collect(),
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
            step("stat.nonparametrics.friedman", |c, _| {
                object([("column", text(c("strength"))), ("treatment", text(c("setting"))), ("block", text(c("day")))])
            }),
            N::friedman,
            step("stat.equivalence.crossover", |c, lang| {
                object([
                    ("column", text(c("capStrength"))),
                    ("subject", text(c("gun"))),
                    ("period", text(c("period"))),
                    ("treatment", text(c("cap"))),
                    ("testLevel", text(caps(lang)[1])),
                    ("lower", number(-0.2)),
                    ("upper", number(0.2)),
                ])
            }),
            N::crossover,
            N::conclusion,
        ],
    }
}
