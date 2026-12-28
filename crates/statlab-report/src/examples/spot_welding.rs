//! Example 5: which settings make the strongest spot weld? A 2³ factorial with two replicates
//! (the Learn articles' welding experiment): the main effects plot of current, weld time and
//! electrode force, the interaction plot of each pair, the general linear model of the full factorial, the factorial analysis with each day a block and its effects plots, and a Friedman test of the 8 settings, each
//! welded once a day on two days; a central composite design about the best corner, whose fitted
//! surface finds the strongest current and weld time; a Taguchi L9 of current, weld time and force
//! welded on new and worn tips, to find settings that stay strong as the tips wear; then a 2×2 crossover trial of new electrode caps on the 8 weld
//! guns, tested for equivalence with the current caps; and a nested gage R&R study of the pull
//! tester, since a pull test destroys the weld it measures; and, once welds begin to fail the peel test in
//! production, a dominant-cause search: paired comparisons of passed and failed welds, a product/process
//! search of the controller's logs, a B vs C test of new caps and an end-count test of two weld schedules;
//! then a definitive screening design of seven settings on a new steel and a split-plot trial of two caps.

use statlab_data::worksheet::ColumnType;

use super::example::{ColumnValues, Example, ExampleColumn, list, names, number, number_cells, object, step, text, text_cells};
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

/// Each run's peel tests that tore the button out of the sheet rather than pulling it whole, out
/// of 20 coupons a weld, in the order of `RUNS`, the two days' welds.
const PEEL_FAILURES: [[f64; 2]; 8] = [[8.0, 9.0], [9.0, 10.0], [5.0, 6.0], [7.0, 6.0], [3.0, 2.0], [3.0, 4.0], [1.0, 1.0], [1.0, 2.0]];

/// A weld's peel failures, found by its run's settings.
fn peel_failures(run: &Run, rep: usize) -> f64 {
    let index = RUNS.iter().position(|r| r.0 == run.0 && r.1 == run.1 && r.2 == run.2).unwrap_or(0);
    PEEL_FAILURES[index][rep]
}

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

/// The pull tester's study: 3 technicians, each testing 5 coupons of their own, each coupon holding
/// 2 welds made side by side, as alike as two welds can be; each weld's strength (kN). (A weld of
/// 6.28 kN is a reading, not τ.)
#[allow(clippy::approx_constant)]
const PULL_STUDY: [[[f64; 2]; 5]; 3] = [
    [[6.35, 6.49], [6.52, 6.57], [5.89, 6.16], [6.30, 6.28], [6.30, 6.18]],
    [[6.13, 5.99], [5.95, 5.84], [5.37, 5.46], [6.61, 6.75], [6.20, 6.23]],
    [[6.99, 6.96], [6.39, 6.46], [6.19, 6.14], [5.80, 5.85], [6.54, 6.72]],
];

/// The follow-up response surface: a rotatable central composite design of current (kA) and weld
/// time (cycles) about 10.5 kA and 17 cycles at 2.5 kN, its 4 corners, 4 axial points at α = √2
/// and 5 center points, with each weld's strength (kN).
const SURFACE: [(f64, f64, f64); 13] = [
    (9.5, 14.0, 6.38),
    (11.5, 14.0, 7.12),
    (9.5, 20.0, 6.99),
    (11.5, 20.0, 7.11),
    (9.09, 17.0, 6.52),
    (11.91, 17.0, 7.05),
    (10.5, 12.76, 6.86),
    (10.5, 21.24, 7.13),
    (10.5, 17.0, 7.31),
    (10.5, 17.0, 7.47),
    (10.5, 17.0, 7.35),
    (10.5, 17.0, 7.49),
    (10.5, 17.0, 7.40),
];

/// The response surface's columns: current, weld time and strength, a row per weld.
fn surface() -> Vec<ExampleColumn> {
    vec![
        numeric("rsmCurrent", named("CCD current", "Corriente DCC"), SURFACE.iter().map(|run| run.0).collect()),
        numeric("rsmTime", named("CCD time", "Tiempo DCC"), SURFACE.iter().map(|run| run.1).collect()),
        numeric("rsmStrength", named("CCD strength", "Resistencia DCC"), SURFACE.iter().map(|run| run.2).collect()),
    ]
}

/// The robust-design trial: an L9 orthogonal array of current (kA), weld time (cycles) and
/// electrode force (kN), each run welded with new tips, tips after 2000 welds and tips after 4000
/// welds, the wear the line cannot control; each weld's strength (kN). (A weld of 6.28 kN is a
/// reading, not τ.)
#[allow(clippy::approx_constant)]
const ROBUST: [(f64, f64, f64, [f64; 3]); 9] = [
    (9.5, 14.0, 2.0, [6.33, 5.89, 5.45]),
    (9.5, 17.0, 2.5, [6.60, 6.37, 6.00]),
    (9.5, 20.0, 3.0, [6.28, 6.07, 5.69]),
    (10.5, 14.0, 2.5, [6.92, 6.73, 6.48]),
    (10.5, 17.0, 3.0, [7.00, 6.79, 6.63]),
    (10.5, 20.0, 2.0, [7.27, 7.09, 6.78]),
    (11.5, 14.0, 3.0, [6.67, 6.54, 6.25]),
    (11.5, 17.0, 2.0, [7.25, 6.97, 6.62]),
    (11.5, 20.0, 2.5, [7.15, 6.90, 6.68]),
];

/// The robust-design trial's columns: its three settings and the strength with each tip wear.
fn robust() -> Vec<ExampleColumn> {
    vec![
        numeric("tagCurrent", named("L9 current", "Corriente L9"), ROBUST.iter().map(|run| run.0).collect()),
        numeric("tagTime", named("L9 time", "Tiempo L9"), ROBUST.iter().map(|run| run.1).collect()),
        numeric("tagForce", named("L9 force", "Fuerza L9"), ROBUST.iter().map(|run| run.2).collect()),
        numeric("tagNew", named("New tips", "Puntas nuevas"), ROBUST.iter().map(|run| run.3[0]).collect()),
        numeric("tagWorn", named("Tips at 2000", "Puntas a 2000"), ROBUST.iter().map(|run| run.3[1]).collect()),
        numeric("tagWorn2", named("Tips at 4000", "Puntas a 4000"), ROBUST.iter().map(|run| run.3[2]).collect()),
    ]
}

/// The pull study's columns: the technician, the coupon (1 to 15, each tested by one technician
/// only) and the strength, a row per weld.
fn pull_study() -> Vec<ExampleColumn> {
    let rows = 0..PULL_STUDY.len() * 5 * 2;
    vec![
        ExampleColumn {
            key: "technician",
            name: named("Technician", "Técnico"),
            kind: ColumnType::Text,
            values: Some(ColumnValues::Same(text_cells(rows.clone().map(|row| ["A", "B", "C"][row / 10])))),
            formula: None,
        },
        numeric("coupon", named("Coupon", "Probeta"), rows.map(|row| (row / 2 + 1) as f64).collect()),
        numeric("pullStrength", named("Pull test", "Prueba de tensión"), PULL_STUDY.iter().flatten().flatten().copied().collect()),
    ]
}

/// The dominant-cause search in production, once some welds began to fail the peel test: 8 welds
/// that passed and 8 that failed, the first 8 rows good, each with what was measured on it (button
/// diameter and indentation in mm, the sheets' gap in mm, the coating in µm) and what the controller
/// logged while it was made (the cap's welds since it was changed, the current in kA, the cooling
/// water in °C, the squeeze time in cycles).
const SEARCH: [[f64; 16]; 8] = [
    [6.1, 6.4, 5.9, 6.3, 6.0, 6.6, 6.2, 5.8, 5.2, 5.6, 4.9, 5.5, 5.0, 5.7, 5.3, 5.9],
    [0.18, 0.22, 0.15, 0.20, 0.17, 0.25, 0.19, 0.21, 0.16, 0.23, 0.19, 0.14, 0.21, 0.18, 0.24, 0.20],
    [0.10, 0.05, 0.12, 0.08, 0.15, 0.06, 0.09, 0.11, 0.14, 0.18, 0.09, 0.22, 0.16, 0.12, 0.25, 0.19],
    [10.2, 9.6, 11.1, 10.5, 9.9, 10.8, 10.1, 9.4, 10.6, 9.8, 10.9, 10.3, 9.5, 11.0, 10.0, 10.4],
    [120.0, 340.0, 80.0, 510.0, 260.0, 190.0, 430.0, 60.0, 1480.0, 1210.0, 890.0, 1650.0, 480.0, 1320.0, 1050.0, 1390.0],
    [10.02, 9.97, 10.05, 9.99, 10.01, 9.96, 10.03, 10.00, 9.98, 10.04, 9.95, 10.02, 10.00, 9.97, 10.06, 9.99],
    [22.1, 23.4, 21.8, 24.0, 22.7, 23.1, 21.5, 22.9, 24.2, 23.0, 25.1, 22.4, 24.8, 23.7, 25.6, 22.0],
    [30.0, 30.0, 32.0, 30.0, 31.0, 30.0, 32.0, 31.0, 31.0, 30.0, 30.0, 32.0, 30.0, 31.0, 30.0, 32.0],
];

/// A weld's verdict in the peel test: passed or failed.
fn verdicts(lang: Lang) -> [&'static str; 2] {
    match lang {
        Lang::En => ["Pass", "Fail"],
        Lang::Es => ["Pasa", "Falla"],
    }
}

/// The two weld schedules: a single pulse, and the current ramped up over the first cycles.
fn schedules(lang: Lang) -> [&'static str; 2] {
    match lang {
        Lang::En => ["Single pulse", "Upslope"],
        Lang::Es => ["Pulso único", "Rampa"],
    }
}

/// The strength (kN) of 10 welds made with each schedule, at worn caps' end of life, single pulse
/// first.
const SCHEDULES: [[f64; 10]; 2] =
    [[6.02, 6.15, 5.88, 6.21, 5.95, 6.08, 6.30, 5.91, 6.12, 6.04], [6.27, 6.41, 6.19, 6.52, 6.33, 6.12, 6.45, 6.36, 6.25, 6.60]];

/// The dominant-cause search's columns: the 16 welds' measurements, logs and verdicts; three welds'
/// button diameters with new caps (B) and three with caps at their change (C); and the schedules'
/// welds stacked, with the schedule of each.
fn search() -> Vec<ExampleColumn> {
    const NAMES: [(&str, Localized); 8] = [
        ("button", Localized { en: "Button diameter", es: "Diámetro del botón" }),
        ("indent", Localized { en: "Indentation", es: "Indentación" }),
        ("gap", Localized { en: "Sheet gap", es: "Separación de láminas" }),
        ("coating", Localized { en: "Coating", es: "Recubrimiento" }),
        ("capAge", Localized { en: "Cap age", es: "Edad del capuchón" }),
        ("loggedCurrent", Localized { en: "Current as logged", es: "Corriente registrada" }),
        ("water", Localized { en: "Cooling water", es: "Agua de enfriamiento" }),
        ("squeeze", Localized { en: "Squeeze time", es: "Tiempo de presión" }),
    ];
    let mut columns: Vec<ExampleColumn> =
        NAMES.iter().zip(SEARCH).map(|(&(key, name), values)| numeric(key, name, values.to_vec())).collect();
    columns.push(ExampleColumn {
        key: "peel",
        name: named("Peel test", "Prueba de pelado"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| {
            let [pass, fail] = verdicts(lang);
            text_cells((0..16).map(move |row| if row < 8 { pass } else { fail }))
        }))),
        formula: None,
    });
    columns.push(numeric("newCaps", named("New caps", "Capuchones nuevos"), vec![6.5, 6.3, 6.6]));
    columns.push(numeric("oldCaps", named("Caps at change", "Capuchones al cambio"), vec![5.4, 5.8, 5.6]));
    columns.push(ExampleColumn {
        key: "schedule",
        name: named("Schedule", "Programa"),
        kind: ColumnType::Text,
        values: Some(ColumnValues::ByLang(Box::new(|lang| {
            let [single, upslope] = schedules(lang);
            text_cells((0..20).map(move |row| if row < 10 { single } else { upslope }))
        }))),
        formula: None,
    });
    columns.push(numeric(
        "scheduleStrength",
        named("Schedule trial", "Prueba de programas"),
        SCHEDULES.iter().flatten().copied().collect(),
    ));
    columns
}

// P11: a definitive screening design and a split-plot design.

/// The screen of a new coated steel: a definitive screening design of seven settings in 17 runs,
/// each setting at its low, middle or high level (−1, 0 or 1), and the weld's nugget (mm).
const SCREEN: [([i8; 7], f64); 17] = [
    ([0, 1, 1, 1, 1, 1, 1], 7.28),
    ([0, -1, -1, -1, -1, -1, -1], 6.59),
    ([-1, 0, -1, -1, 1, -1, 1], 5.77),
    ([1, 0, 1, 1, -1, 1, -1], 7.06),
    ([-1, 1, 0, -1, -1, 1, -1], 6.47),
    ([1, -1, 0, 1, 1, -1, 1], 7.02),
    ([-1, 1, 1, 0, -1, -1, 1], 6.61),
    ([1, -1, -1, 0, 1, 1, -1], 6.79),
    ([-1, -1, 1, 1, 0, -1, -1], 5.2),
    ([1, 1, -1, -1, 0, 1, 1], 7.08),
    ([-1, 1, -1, 1, 1, 0, -1], 6.25),
    ([1, -1, 1, -1, -1, 0, 1], 6.95),
    ([-1, -1, 1, -1, 1, 1, 0], 5.25),
    ([1, 1, -1, 1, -1, -1, 0], 7.19),
    ([-1, -1, -1, 1, -1, 1, 1], 5.32),
    ([1, 1, 1, -1, 1, -1, -1], 7.4),
    ([0, 0, 0, 0, 0, 0, 0], 7.01),
];

/// The seven settings' names and their low and high levels.
const SCREENED: [(&str, Localized, f64, f64); 7] = [
    ("scrCurrent", Localized { en: "New steel current", es: "Corriente acero nuevo" }, 9.0, 12.0),
    ("scrTime", Localized { en: "New steel time", es: "Tiempo acero nuevo" }, 12.0, 20.0),
    ("scrForce", Localized { en: "New steel force", es: "Fuerza acero nuevo" }, 2.5, 4.5),
    ("scrSqueeze", Localized { en: "New steel squeeze", es: "Presión acero nuevo" }, 10.0, 30.0),
    ("scrHold", Localized { en: "New steel hold", es: "Sostenimiento acero nuevo" }, 5.0, 15.0),
    ("scrUpslope", Localized { en: "New steel upslope", es: "Rampa acero nuevo" }, 0.0, 6.0),
    ("scrWater", Localized { en: "New steel cooling", es: "Enfriamiento acero nuevo" }, 4.0, 8.0),
];

/// The cap trial, a split plot: eight times a pair of caps was fitted, with a 6 or an 8 mm face, and
/// four coupons welded before it was changed, at 9.5 and 10.5 kA for 14 cycles, then for 20; each
/// weld's strength (kN).
const FACES: [(f64, [f64; 4]); 8] = [
    (6.0, [6.24, 6.35, 6.43, 6.69]),
    (8.0, [6.68, 6.92, 6.73, 7.14]),
    (8.0, [6.34, 6.86, 6.6, 7.09]),
    (6.0, [6.59, 6.54, 6.72, 6.84]),
    (6.0, [6.25, 6.3, 6.12, 6.55]),
    (8.0, [6.31, 6.82, 6.57, 7.11]),
    (6.0, [6.14, 6.51, 6.25, 6.45]),
    (8.0, [6.54, 6.84, 6.78, 6.98]),
];

/// The two trials' columns.
fn screen_and_faces() -> Vec<ExampleColumn> {
    let mut columns: Vec<ExampleColumn> = SCREENED
        .iter()
        .enumerate()
        .map(|(j, (key, name, low, high))| {
            numeric(key, *name, SCREEN.iter().map(|run| (low + high) / 2.0 + f64::from(run.0[j]) * (high - low) / 2.0).collect())
        })
        .collect();
    columns.push(numeric("scrNugget", named("Nugget", "Botón fundido"), SCREEN.iter().map(|run| run.1).collect()));
    let welds = |value: fn(usize, usize) -> f64| (0..32).map(|i| value(i / 4, i % 4)).collect::<Vec<f64>>();
    columns.push(numeric("fitting", named("Cap fitting", "Montaje de capuchones"), welds(|fitting, _| fitting as f64 + 1.0)));
    columns.push(numeric("face", named("Cap face", "Cara del capuchón"), welds(|fitting, _| FACES[fitting].0)));
    columns.push(numeric("faceCurrent", named("Trial current", "Corriente de prueba"), welds(|_, weld| [9.5, 10.5][weld % 2])));
    columns.push(numeric("faceTime", named("Trial time", "Tiempo de prueba"), welds(|_, weld| [14.0, 20.0][weld / 2])));
    columns.push(numeric("faceStrength", named("Trial strength", "Resistencia de prueba"), welds(|fitting, weld| FACES[fitting].1[weld])));
    columns
}

pub fn spot_welding() -> Example {
    Example {
        id: "spot-welding",
        file: named("spot-welding", "soldadura-por-puntos"),
        title: named("Settings for a spot weld", "Ajustes de una soldadura por puntos"),
        summary: named(
            "Which current, weld time and electrode force make the strongest weld? A 2³ factorial with two welds per run: the main effects plot shows what each setting does, and the interaction plot which settings depend on each other, the general linear model how sure each effect is, the Friedman test whether the 8 settings differ, day by day, a Taguchi design which settings stay strong as the electrode tips wear, a crossover trial whether new electrode caps weld as strongly as the current ones, a nested gage study whether the pull tester, which destroys each weld it measures, is good enough, and a dominant-cause search why some welds fail the peel test in production.",
            "¿Qué corriente, tiempo de soldadura y fuerza del electrodo dan la soldadura más fuerte? Un factorial 2³ con dos soldaduras por corrida: la gráfica de efectos principales muestra qué hace cada ajuste, la gráfica de interacción qué ajustes dependen entre sí, el modelo lineal general qué tan seguro es cada efecto, la prueba de Friedman si los 8 ajustes difieren, día por día, un diseño de Taguchi qué ajustes siguen fuertes cuando se gastan las puntas del electrodo, un ensayo cruzado si los capuchones de electrodo nuevos sueldan tan fuerte como los actuales, un estudio anidado del sistema de medición si la máquina de tensión, que destruye cada soldadura que mide, es suficientemente buena, y una búsqueda de la causa dominante por qué algunas soldaduras fallan la prueba de pelado en producción.",
        ),
        columns: vec![
            column("current", named("Current", "Corriente"), |run, _| run.0),
            column("time", named("Weld time", "Tiempo de soldadura"), |run, _| run.1),
            column("force", named("Force", "Fuerza"), |run, _| run.2),
            // The force the controller logged at each weld: three welds drifted off their setting.
            column("loggedForce", named("Force as logged", "Fuerza registrada"), |run, rep| match (run.0, run.1, run.2, rep) {
                (8.0, 16.0, 3.5, 0) => 3.46,
                (8.0, 10.0, 3.5, 1) => 3.42,
                (10.0, 16.0, 2.5, 1) => 2.58,
                _ => run.2,
            }),
            column("strength", named("Strength", "Resistencia"), |run, rep| if rep == 0 { run.3 } else { run.4 }),
            column("peelTests", named("Peel tests", "Pruebas de pelado"), |_, _| 20.0),
            column("peelFailures", named("Peel failures", "Fallas de pelado"), peel_failures),
            settings(),
            column("day", named("Day", "Día"), |_, rep| (rep + 1) as f64),
        ]
        .into_iter()
        .chain(cap_trial())
        .chain(pull_study())
        .chain(surface())
        .chain(robust())
        .chain(search())
        .chain(screen_and_faces())
        .collect(),
        givens: &[
            "2", "8", "10", "16", "2.5", "3.5", "4.5", "8.5", "15", "10.5", "17", "4", "9.5", "11.5", "14", "20", "5", "13", "3", "9",
            "2000", "4000", "3.42", "3.46", "2.58",
            // The current of the largest nugget at 20 cycles, from the screening's coefficients: the
            // coded −(0.615714 − 0.220833)/(2·−0.505714) = 0.39, 10.5 + 1.5·0.39 kA.
            "11.1",
        ],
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
            step("stat.anova.glm", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("factors", names(c, ["current", "time", "force"])),
                    ("covariates", statlab_data::json::Js::Array(vec![])),
                    ("model", text("full")),
                ])
            }),
            N::glm,
            step("stat.doe.factorial.analyze", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("factors", names(c, ["current", "time", "force"])),
                    ("blocks", text(c("day"))),
                    ("order", number(3.0)),
                ])
            }),
            N::factorial,
            step("stat.doe.factorial.binary", |c, _| {
                object([
                    ("response", text(c("peelFailures"))),
                    ("trials", text(c("peelTests"))),
                    ("factors", names(c, ["current", "time", "force"])),
                    ("blocks", text(c("day"))),
                    ("order", number(1.0)),
                ])
            }),
            N::binary,
            step("stat.doe.factorial.analyze", |c, _| {
                object([
                    ("response", text(c("strength"))),
                    ("factors", names(c, ["current", "time", "loggedForce"])),
                    (
                        "levels",
                        statlab_data::json::Js::Array(vec![
                            statlab_data::json::Js::Null,
                            statlab_data::json::Js::Null,
                            statlab_data::json::Js::Array(vec![number(2.5), number(3.5)]),
                        ]),
                    ),
                    ("blocks", text(c("day"))),
                    ("order", number(3.0)),
                ])
            }),
            N::botched,
            step("graph.3d.wireframe", |c, _| object([("z", text(c("strength"))), ("y", text(c("time"))), ("x", text(c("current")))])),
            N::wireframe,
            step("stat.nonparametrics.friedman", |c, _| {
                object([("column", text(c("strength"))), ("treatment", text(c("setting"))), ("block", text(c("day")))])
            }),
            N::friedman,
            step("stat.doe.response-surface.analyze", |c, _| {
                object([
                    ("response", text(c("rsmStrength"))),
                    ("factors", names(c, ["rsmCurrent", "rsmTime"])),
                    ("blocks", statlab_data::json::Js::Null),
                    ("model", text("full")),
                ])
            }),
            N::surface,
            step("graph.3d.contour", |c, _| {
                object([("z", text(c("rsmStrength"))), ("y", text(c("rsmTime"))), ("x", text(c("rsmCurrent")))])
            }),
            N::contour,
            step("graph.3d.surface", |c, _| {
                object([("z", text(c("rsmStrength"))), ("y", text(c("rsmTime"))), ("x", text(c("rsmCurrent")))])
            }),
            step("stat.doe.taguchi.analyze", |c, _| {
                object([
                    ("responses", names(c, ["tagNew", "tagWorn", "tagWorn2"])),
                    ("factors", names(c, ["tagCurrent", "tagTime", "tagForce"])),
                    ("signal", text("larger")),
                ])
            }),
            N::taguchi,
            step("stat.power.factorial", |_, _| {
                object([
                    ("factors", number(3.0)),
                    ("corners", number(8.0)),
                    ("order", number(2.0)),
                    ("replicates", list([number(1.0), number(2.0), number(3.0)])),
                    ("effects", list([number(0.3), number(0.5)])),
                    ("powers", list([])),
                    ("centers", number(0.0)),
                    ("blocks", statlab_data::json::Js::Bool(true)),
                    ("curvature", statlab_data::json::Js::Bool(true)),
                    ("sigma", number(0.19)),
                    ("alpha", number(0.05)),
                ])
            }),
            N::powerFactorial,
            step("stat.power.plackett-burman", |_, _| {
                object([
                    ("factors", number(7.0)),
                    ("corners", number(12.0)),
                    ("replicates", list([])),
                    ("effects", list([number(0.3), number(0.4)])),
                    ("powers", list([number(0.8), number(0.9)])),
                    ("centers", number(2.0)),
                    ("blocks", statlab_data::json::Js::Bool(false)),
                    ("curvature", statlab_data::json::Js::Bool(true)),
                    ("sigma", number(0.19)),
                    ("alpha", number(0.05)),
                ])
            }),
            N::powerScreen,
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
            step("stat.quality.gage.nested", |c, _| {
                object([
                    ("part", text(c("coupon"))),
                    ("operator", text(c("technician"))),
                    ("column", text(c("pullStrength"))),
                    ("multiplier", number(6.0)),
                    ("lower", number(4.5)),
                    ("upper", number(8.5)),
                    ("tolerance", statlab_data::json::Js::Null),
                    ("historical", statlab_data::json::Js::Null),
                ])
            }),
            N::gageNested,
            step("stat.dominant-cause.paired-comparisons", |c, lang| {
                object([
                    ("columns", names(c, ["button", "indent", "gap", "coating"])),
                    ("status", text(c("peel"))),
                    ("good", text(verdicts(lang)[0])),
                ])
            }),
            N::pairedComparisons,
            step("stat.dominant-cause.product-process-search", |c, lang| {
                object([
                    ("columns", names(c, ["capAge", "loggedCurrent", "water", "squeeze"])),
                    ("status", text(c("peel"))),
                    ("good", text(verdicts(lang)[0])),
                ])
            }),
            N::processSearch,
            step("stat.dominant-cause.b-vs-c", |c, _| {
                object([("better", text(c("newCaps"))), ("current", text(c("oldCaps"))), ("direction", text("higher"))])
            }),
            N::bVsC,
            step("stat.dominant-cause.end-count", |c, _| {
                object([
                    ("first", statlab_data::json::Js::Null),
                    ("second", statlab_data::json::Js::Null),
                    ("samples", text(c("scheduleStrength"))),
                    ("groups", text(c("schedule"))),
                ])
            }),
            N::endCount,
            // P11: a definitive screening design and a split-plot design.
            step("stat.doe.screening.analyze", |c, _| {
                object([
                    ("response", text(c("scrNugget"))),
                    ("factors", names(c, ["scrCurrent", "scrTime", "scrForce", "scrSqueeze", "scrHold", "scrUpslope", "scrWater"])),
                ])
            }),
            N::screening,
            step("stat.doe.factorial.analyze-split-plot", |c, _| {
                object([
                    ("response", text(c("faceStrength"))),
                    ("hard", names(c, ["face"])),
                    ("easy", names(c, ["faceCurrent", "faceTime"])),
                    ("plots", text(c("fitting"))),
                ])
            }),
            N::splitPlot,
            // P11: the cap trial's guns as a sample of every gun.
            step("stat.anova.mixed", |c, _| {
                object([
                    ("response", text(c("capStrength"))),
                    ("fixed", names(c, ["cap", "period"])),
                    ("random", names(c, ["gun"])),
                    ("model", text("main")),
                ])
            }),
            N::mixedModel,
            N::conclusion,
        ],
    }
}
