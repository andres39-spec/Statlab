//! The workspace's risk and control tools: the design and process FMEAs, the control plan and the
//! Monte Carlo simulation of a transfer function.
//!
//! The FMEAs rate each failure's severity, occurrence and detection from 1 to 10 and work out the
//! risk priority number (RPN = S·O·D) and an action priority, high, medium or low. The action
//! priority follows StatLab's own criteria, written for StatLab ([`action_priority`]): it does not
//! reproduce the AIAG-VDA FMEA handbook's action priority table, which is copyrighted (see Naming
//! and legal in CLAUDE.md); a team bound by that handbook loads its own licensed table.
//!
//! The tools feed each other: a new PFMEA takes the cause-and-effect matrix's highest-scoring inputs
//! as its causes, and a new control plan takes every PFMEA row with a cause as a characteristic to
//! control, with the PFMEA's controls as its control method.

use super::super::simulate::{self, Distribution};
use super::super::{Words, data_of, num, row, rows, seeded, txt};
use super::ideas;
use super::{Column, FieldKind, Section, TableDef, ToolDef, field, hinted, rating_1_to_10};
use crate::json::Js;

// ---- Ratings, RPN and action priority -----------------------------------------------------

/// A rating from 1 to 10 in a row, if a whole number in that range is there.
pub fn rating(row: &Js, key: &str) -> Option<u8> {
    num(row, key).filter(|x| x.fract() == 0.0 && (1.0..=10.0).contains(x)).map(|x| x as u8)
}

/// The action priority of a failure from its severity, occurrence and detection ratings: 3 high,
/// 2 medium, 1 low.
///
/// These are StatLab's own criteria, not the AIAG-VDA table. Each rule asks every rating to reach
/// a threshold, so the priority never falls when a rating rises:
///
/// High when the effect is severe and the failure is not well kept away or caught:
/// - S ≥ 9 (a safety or legal effect) with O ≥ 4 or D ≥ 7;
/// - S ≥ 7 (the main function lost) with O ≥ 6, or with O ≥ 4 and D ≥ 7;
/// - S ≥ 5 with O ≥ 8 and D ≥ 7 (a frequent failure that escapes).
///
/// Medium when it deserves a look:
/// - S ≥ 9 whatever the rest, since a safety or legal effect always deserves review;
/// - S ≥ 7 with O ≥ 3 or D ≥ 5;
/// - S ≥ 4 with O ≥ 6, or with O ≥ 4 and D ≥ 6;
/// - S ≥ 2 with O ≥ 7 and D ≥ 7.
///
/// Low otherwise.
pub fn action_priority(s: u8, o: u8, d: u8) -> u8 {
    let high = (s >= 9 && (o >= 4 || d >= 7)) || (s >= 7 && (o >= 6 || (o >= 4 && d >= 7))) || (s >= 5 && o >= 8 && d >= 7);
    let medium = s >= 9 || (s >= 7 && (o >= 3 || d >= 5)) || (s >= 4 && (o >= 6 || (o >= 4 && d >= 6))) || (s >= 2 && o >= 7 && d >= 7);
    if high {
        3
    } else if medium {
        2
    } else {
        1
    }
}

/// The revised ratings' columns.
const REVISED: [&str; 3] = ["severityAfter", "occurrenceAfter", "detectionAfter"];

/// Whether a row has been re-rated after its action: some revised rating typed, valid or not.
pub fn re_rated(row: &Js) -> bool {
    REVISED.iter().any(|key| num(row, key).is_some())
}

/// The three ratings of a row, before the action or after it. After it, a revised rating left blank
/// keeps the first one, as the column's hint says (blank when the action does not change it); with
/// none revised, there is nothing after. A revised rating outside 1 to 10 or not whole is invalid,
/// flagged, and leaves nothing after rather than being read as not revised.
fn ratings(row: &Js, after: bool) -> Option<(u8, u8, u8)> {
    let first = (rating(row, "severity")?, rating(row, "occurrence")?, rating(row, "detection")?);
    if !after {
        return Some(first);
    }
    if !re_rated(row) {
        return None;
    }
    let mut revised = [first.0, first.1, first.2];
    for (slot, key) in revised.iter_mut().zip(REVISED) {
        if num(row, key).is_some() {
            *slot = rating(row, key)?;
        }
    }
    Some((revised[0], revised[1], revised[2]))
}

/// The risk priority number S·O·D, from 1 to 1000.
pub fn rpn(row: &Js, _: &Js) -> Option<f64> {
    let (s, o, d) = ratings(row, false)?;
    Some(f64::from(s) * f64::from(o) * f64::from(d))
}

/// The action priority: 3 high, 2 medium, 1 low.
pub fn priority(row: &Js, _: &Js) -> Option<f64> {
    let (s, o, d) = ratings(row, false)?;
    Some(f64::from(action_priority(s, o, d)))
}

/// The RPN once the action is taken.
pub fn rpn_after(row: &Js, _: &Js) -> Option<f64> {
    let (s, o, d) = ratings(row, true)?;
    Some(f64::from(s) * f64::from(o) * f64::from(d))
}

/// The action priority once the action is taken.
pub fn priority_after(row: &Js, _: &Js) -> Option<f64> {
    let (s, o, d) = ratings(row, true)?;
    Some(f64::from(action_priority(s, o, d)))
}

fn highest_rpn(data: &Js, _: &Js) -> Option<f64> {
    rows(data, "rows").iter().filter_map(|row| rpn(row, data)).reduce(f64::max)
}

fn high_rows(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "rows").iter().filter(|row| priority(row, data) == Some(3.0)).count() as f64)
}

/// The rows whose priority after their action is still high: the rows the "Priority after" column
/// shows as high, so the count and the column agree.
fn high_rows_after(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "rows").iter().filter(|row| priority_after(row, data) == Some(3.0)).count() as f64)
}

/// The rows of high priority not yet re-rated after an action: no revised rating typed.
fn high_rows_not_re_rated(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "rows").iter().filter(|row| priority(row, data) == Some(3.0) && !re_rated(row)).count() as f64)
}

/// The action priority's codes in words.
pub const PRIORITY_CODES: &[(f64, Words)] =
    &[(3.0, Words::new("High", "Alta")), (2.0, Words::new("Medium", "Media")), (1.0, Words::new("Low", "Baja"))];

const SEVERITY_HINT: Words = Words::new(
    "How bad the effect is for whoever meets it, if the failure happens: 1 no one notices; 2 to 3 a minor flaw a few would notice; 4 to 6 a nuisance or a secondary function lost; 7 to 8 the main function lost or badly degraded; 9 to 10 a risk to someone's safety or a broken law or regulation.",
    "Qué tan grave es el efecto para quien lo sufre, si la falla ocurre: 1 nadie lo nota; 2 a 3 un defecto menor que pocos notarían; 4 a 6 una molestia o una función secundaria perdida; 7 a 8 la función principal perdida o muy degradada; 9 a 10 un riesgo para la seguridad de alguien o una ley o norma incumplida.",
);
const OCCURRENCE_HINT: Words = Words::new(
    "How often the cause is expected to happen, with today's prevention in place: 1 practically never, as the design or process rules it out; 2 to 3 rarely; 4 to 6 now and then; 7 to 8 often; 9 to 10 nearly every time.",
    "Con qué frecuencia se espera la causa, con la prevención actual: 1 prácticamente nunca, porque el diseño o el proceso la descartan; 2 a 3 rara vez; 4 a 6 de vez en cuando; 7 a 8 a menudo; 9 a 10 casi siempre.",
);
const DETECTION_HINT: Words = Words::new(
    "How likely the failure is to slip past today's checks before it reaches the customer: 1 sure to be caught, by a device that stops it automatically; 2 to 4 very likely caught; 5 to 6 may be caught; 7 to 8 unlikely to be caught; 9 to 10 no check at all, or none that could see it.",
    "Qué tan probable es que la falla pase los controles actuales antes de llegar al cliente: 1 seguro que se detecta, con un dispositivo que la detiene solo; 2 a 4 muy probable que se detecte; 5 a 6 puede detectarse; 7 a 8 poco probable que se detecte; 9 a 10 ningún control, o ninguno que pueda verla.",
);
const AFTER_HINT: Words = Words::new(
    "The rating once the action is in place; leave it blank if the action does not change it.",
    "La calificación una vez aplicada la acción; déjela en blanco si la acción no la cambia.",
);
const PRIORITY_HINT: Words = Words::new(
    "High: act now; medium: act or explain why not; low: act if it is cheap. Worked out from the ratings by StatLab's own criteria.",
    "Alta: actúe ya; media: actúe o explique por qué no; baja: actúe si es barato. Calculada con las calificaciones según criterios propios de StatLab.",
);

const MODE: Column = hinted(
    "mode",
    "Failure mode",
    "Modo de falla",
    FieldKind::Text,
    Words::new("How it could fail to do what it should.", "Cómo podría dejar de hacer lo que debe."),
);
const EFFECT: Column = field("effect", "Effect of the failure", "Efecto de la falla", FieldKind::Text);
const SEVERITY: Column = hinted("severity", "Severity (S)", "Severidad (S)", FieldKind::Number, SEVERITY_HINT).checked(rating_1_to_10);
const CAUSE: Column = field("cause", "Cause", "Causa", FieldKind::Text);
const PREVENTION: Column = hinted(
    "prevention",
    "Prevention controls",
    "Controles de prevención",
    FieldKind::Text,
    Words::new("What keeps the cause from happening today.", "Lo que hoy evita que ocurra la causa."),
);
const OCCURRENCE: Column =
    hinted("occurrence", "Occurrence (O)", "Ocurrencia (O)", FieldKind::Number, OCCURRENCE_HINT).checked(rating_1_to_10);
const DETECTION_CONTROL: Column = hinted(
    "detectionControl",
    "Detection controls",
    "Controles de detección",
    FieldKind::Text,
    Words::new("What catches the cause or the failure today.", "Lo que hoy detecta la causa o la falla."),
);
const DETECTION: Column = hinted("detection", "Detection (D)", "Detección (D)", FieldKind::Number, DETECTION_HINT).checked(rating_1_to_10);
const RPN: Column = hinted(
    "rpn",
    "RPN",
    "NPR",
    FieldKind::Computed(rpn),
    Words::new("Risk priority number, S × O × D, from 1 to 1000.", "Número de prioridad de riesgo, S × O × D, de 1 a 1000."),
);
const PRIORITY: Column =
    hinted("priority", "Action priority", "Prioridad de acción", FieldKind::Computed(priority), PRIORITY_HINT).coded(PRIORITY_CODES);
const ACTION: Column = field("action", "Recommended action", "Acción recomendada", FieldKind::Text);
const OWNER: Column = field("owner", "Owner", "Responsable", FieldKind::Text);
const DUE: Column = field("due", "Due", "Fecha límite", FieldKind::Date);
const TAKEN: Column = field("taken", "Action taken", "Acción tomada", FieldKind::Text);
const SEVERITY_AFTER: Column = hinted("severityAfter", "S after", "S después", FieldKind::Number, AFTER_HINT).checked(rating_1_to_10);
const OCCURRENCE_AFTER: Column = hinted("occurrenceAfter", "O after", "O después", FieldKind::Number, AFTER_HINT).checked(rating_1_to_10);
const DETECTION_AFTER: Column = hinted("detectionAfter", "D after", "D después", FieldKind::Number, AFTER_HINT).checked(rating_1_to_10);
const RPN_AFTER: Column = field("rpnAfter", "RPN after", "NPR después", FieldKind::Computed(rpn_after));
const PRIORITY_AFTER: Column =
    hinted("priorityAfter", "Priority after", "Prioridad después", FieldKind::Computed(priority_after), PRIORITY_HINT)
        .coded(PRIORITY_CODES);

const FMEA_TOTALS: &[(Words, super::Compute)] = &[
    (Words::new("Highest RPN", "NPR más alto"), highest_rpn),
    (Words::new("Rows of high priority", "Filas de prioridad alta"), high_rows),
    (Words::new("Rows still high after the actions", "Filas que siguen altas después de las acciones"), high_rows_after),
    (Words::new("High rows not yet re-rated", "Filas altas aún sin recalificar"), high_rows_not_re_rated),
];

const FMEA_HEADER: &[super::FieldDef] = &[
    field("team", "Team", "Equipo", FieldKind::Text),
    field("date", "Date", "Fecha", FieldKind::Date),
    field("revision", "Revision", "Revisión", FieldKind::Text),
];

// ---- Seeds -----------------------------------------------------------------------------------

/// The most causes a PFMEA takes from the cause-and-effect matrix.
pub const SEEDED_CAUSES: usize = 15;

/// A new PFMEA's rows: the last cause-and-effect matrix's scored inputs at or above the mean total
/// of the scored inputs ([`ideas::ce_top_inputs`], the same mean the matrix shows), highest first,
/// at most [`SEEDED_CAUSES`], each a cause with its step; an input not yet scored is not counted and
/// not seeded. Three empty rows when the workspace has no matrix with a scored input.
pub fn seed_pfmea(workspace: &Js) -> Js {
    let top = data_of(workspace, "ce-matrix").last().map(|matrix| ideas::ce_top_inputs(matrix)).unwrap_or_default();
    if top.is_empty() {
        return seeded("rows", vec![row(&[]), row(&[]), row(&[])]);
    }
    let rows = top.iter().take(SEEDED_CAUSES).map(|(step, cause, _)| row(&[("step", step), ("cause", cause)])).collect();
    seeded("rows", rows)
}

/// A new control plan: the last PFMEA's process as its part or process, and each of its rows with
/// a cause as a characteristic to control, its step, and its prevention and detection controls
/// joined as the control method.
pub fn seed_control_plan(workspace: &Js) -> Js {
    let Some(fmea) = data_of(workspace, "pfmea").last().copied() else {
        return seeded("rows", vec![row(&[]), row(&[]), row(&[])]);
    };
    let plan_rows: Vec<Js> = rows(fmea, "rows")
        .iter()
        .filter(|item| !txt(item, "cause").trim().is_empty())
        .map(|item| {
            let controls: Vec<&str> = [txt(item, "prevention"), txt(item, "detectionControl")]
                .into_iter()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .collect();
            let method = controls.join("; ");
            row(&[("step", txt(item, "step").trim()), ("characteristic", txt(item, "cause").trim()), ("controlMethod", &method)])
        })
        .collect();
    let plan_rows = if plan_rows.is_empty() { vec![row(&[]), row(&[]), row(&[])] } else { plan_rows };
    Js::Object(vec![("part".to_owned(), Js::String(txt(fmea, "process").trim().to_owned())), ("rows".to_owned(), Js::Array(plan_rows))])
}

/// A new simulation: 10,000 runs from seed 1 and three empty normal inputs.
pub fn seed_monte_carlo(_: &Js) -> Js {
    let input = || row(&[("distribution", "normal")]);
    Js::Object(vec![
        ("runs".to_owned(), Js::Number(simulate::DEFAULT_RUNS)),
        ("seed".to_owned(), Js::Number(simulate::DEFAULT_SEED)),
        ("inputs".to_owned(), Js::Array(vec![input(), input(), input()])),
    ])
}

// ---- The simulation's computed values --------------------------------------------------------

fn summary_value(data: &Js, pick: fn(&simulate::Summary) -> Option<f64>) -> Option<f64> {
    pick(&simulate::simulated(data).ok()?.summary)
}

fn sim_mean(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| Some(s.mean))
}
fn sim_sd(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| s.sd)
}
fn sim_low(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| Some(s.percentiles[0]))
}
fn sim_median(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| Some(s.percentiles[2]))
}
fn sim_high(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| Some(s.percentiles[4]))
}
fn sim_ppm_below(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, simulate::Summary::ppm_below)
}
fn sim_ppm_above(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, simulate::Summary::ppm_above)
}
fn sim_ppm(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, simulate::Summary::ppm_total)
}
fn sim_pp(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| s.pp)
}
fn sim_ppk(data: &Js, _: &Js) -> Option<f64> {
    summary_value(data, |s| s.ppk)
}
fn sim_missing(data: &Js, _: &Js) -> Option<f64> {
    Some(simulate::simulated(data).ok()?.missing as f64)
}

/// An input's share of the output's variance, in percent.
pub fn contribution(input: &Js, data: &Js) -> Option<f64> {
    let name = txt(input, "name").trim();
    let sim = simulate::simulated(data).ok()?;
    sim.contributions.iter().find(|c| c.name == name)?.percent
}

const DISTRIBUTIONS: &[(&str, Words)] = &[
    ("normal", Words::new("Normal", "Normal")),
    ("uniform", Words::new("Uniform", "Uniforme")),
    ("triangular", Words::new("Triangular", "Triangular")),
    ("lognormal", Words::new("Lognormal", "Lognormal")),
];

/// The distributions' ids, as the simulation reads them.
pub fn distribution_ids() -> impl Iterator<Item = (&'static str, Distribution)> {
    DISTRIBUTIONS.iter().filter_map(|(id, _)| Distribution::parse(id).map(|d| (*id, d)))
}

const STAGES: &[(&str, Words)] = &[
    ("prototype", Words::new("Prototype", "Prototipo")),
    ("pre-launch", Words::new("Pre-launch", "Prelanzamiento")),
    ("production", Words::new("Production", "Producción")),
];

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "dfmea",
        name: Words::new("Design FMEA", "AMEF de diseño"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Lists how each part of a design could fail, rates each failure's severity, occurrence and detection, and ranks the actions that lower the risk before the design is released.",
            "Enumera cómo podría fallar cada parte de un diseño, califica la severidad, la ocurrencia y la detección de cada falla, y ordena las acciones que bajan el riesgo antes de liberar el diseño.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("design", "Design or system", "Diseño o sistema", FieldKind::Text),
                    FMEA_HEADER[0],
                    FMEA_HEADER[1],
                    FMEA_HEADER[2],
                ],
            },
            Section::Table(TableDef {
                key: "rows",
                label: Words::new("Failure modes", "Modos de falla"),
                columns: &[
                    field("item", "Item", "Elemento", FieldKind::Text),
                    field("function", "Function", "Función", FieldKind::Text),
                    MODE,
                    EFFECT,
                    SEVERITY,
                    CAUSE,
                    PREVENTION,
                    OCCURRENCE,
                    DETECTION_CONTROL,
                    DETECTION,
                    RPN,
                    PRIORITY,
                    ACTION,
                    OWNER,
                    DUE,
                    TAKEN,
                    SEVERITY_AFTER,
                    OCCURRENCE_AFTER,
                    DETECTION_AFTER,
                    RPN_AFTER,
                    PRIORITY_AFTER,
                ],
                start_rows: 3,
                totals: FMEA_TOTALS,
            }),
        ],
        seed: None,
        learn: "fmea-explained",
    },
    ToolDef {
        kind: "pfmea",
        name: Words::new("Process FMEA", "AMEF de proceso"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Lists how each process step could fail, rates each failure's severity, occurrence and detection, and ranks the actions that lower the risk; it starts from the cause-and-effect matrix's top inputs.",
            "Enumera cómo podría fallar cada paso del proceso, califica la severidad, la ocurrencia y la detección de cada falla, y ordena las acciones que bajan el riesgo; parte de las entradas principales de la matriz causa-efecto.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[field("process", "Process", "Proceso", FieldKind::Text), FMEA_HEADER[0], FMEA_HEADER[1], FMEA_HEADER[2]],
            },
            Section::Table(TableDef {
                key: "rows",
                label: Words::new("Failure modes", "Modos de falla"),
                columns: &[
                    field("step", "Process step", "Paso del proceso", FieldKind::Text),
                    MODE,
                    EFFECT,
                    SEVERITY,
                    CAUSE,
                    PREVENTION,
                    OCCURRENCE,
                    DETECTION_CONTROL,
                    DETECTION,
                    RPN,
                    PRIORITY,
                    ACTION,
                    OWNER,
                    DUE,
                    TAKEN,
                    SEVERITY_AFTER,
                    OCCURRENCE_AFTER,
                    DETECTION_AFTER,
                    RPN_AFTER,
                    PRIORITY_AFTER,
                ],
                start_rows: 3,
                totals: FMEA_TOTALS,
            }),
        ],
        seed: Some(seed_pfmea),
        learn: "fmea-explained",
    },
    ToolDef {
        kind: "control-plan",
        name: Words::new("Control plan", "Plan de control"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Says how each key characteristic is kept in control: its specification, how it is measured, how often, the control method and what to do when it goes wrong; it starts from the PFMEA's causes and controls.",
            "Dice cómo se mantiene bajo control cada característica clave: su especificación, cómo se mide, con qué frecuencia, el método de control y qué hacer cuando algo sale mal; parte de las causas y los controles del AMEF de proceso.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("part", "Part or process", "Pieza o proceso", FieldKind::Text),
                    hinted(
                        "stage",
                        "Phase",
                        "Fase",
                        FieldKind::Choice(STAGES),
                        Words::new(
                            "Prototype while parts are built to learn, pre-launch during trial runs, production once the process runs for good.",
                            "Prototipo mientras se fabrican piezas para aprender, prelanzamiento en las corridas de prueba, producción cuando el proceso ya corre en firme.",
                        ),
                    ),
                    field("contact", "Key contact", "Contacto clave", FieldKind::Text),
                    field("date", "Date", "Fecha", FieldKind::Date),
                    field("revision", "Revision", "Revisión", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "rows",
                label: Words::new("Characteristics to control", "Características por controlar"),
                columns: &[
                    field("step", "Process step", "Paso del proceso", FieldKind::Text),
                    hinted(
                        "characteristic",
                        "Characteristic",
                        "Característica",
                        FieldKind::Text,
                        Words::new(
                            "A feature of the product, or a setting of the process that drives one.",
                            "Un rasgo del producto, o un ajuste del proceso que lo determina.",
                        ),
                    ),
                    field("spec", "Specification or tolerance", "Especificación o tolerancia", FieldKind::Text),
                    field("method", "Measurement method", "Método de medición", FieldKind::Text),
                    field("sampleSize", "Sample size", "Tamaño de muestra", FieldKind::Text),
                    field("frequency", "Frequency", "Frecuencia", FieldKind::Text),
                    hinted(
                        "controlMethod",
                        "Control method",
                        "Método de control",
                        FieldKind::Text,
                        Words::new(
                            "How it is kept in control: a control chart, an error-proofing device, a check sheet, a first-piece check.",
                            "Cómo se mantiene bajo control: una gráfica de control, un dispositivo a prueba de errores, una hoja de verificación, una revisión de primera pieza.",
                        ),
                    ),
                    hinted(
                        "reaction",
                        "Reaction plan",
                        "Plan de reacción",
                        FieldKind::Text,
                        Words::new(
                            "What to do with the process and with the parts already made when it goes out of control or out of specification.",
                            "Qué hacer con el proceso y con las piezas ya hechas cuando se sale de control o de especificación.",
                        ),
                    ),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
        ],
        seed: Some(seed_control_plan),
        learn: "control-plan",
    },
    ToolDef {
        kind: "monte-carlo",
        name: Words::new("Monte Carlo simulation", "Simulación de Monte Carlo"),
        family: super::Family::Risk,
        purpose: Words::new(
            "Draws each input of a formula from its own distribution thousands of times to show how the output varies, how often it falls outside its limits, and which inputs drive its spread.",
            "Extrae cada entrada de una fórmula de su propia distribución miles de veces para mostrar cómo varía la salida, con qué frecuencia cae fuera de sus límites y qué entradas explican su variación.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The transfer function", "La función de transferencia")),
                fields: &[
                    field("output", "Output", "Salida", FieldKind::Text),
                    field("unit", "Unit", "Unidad", FieldKind::Text),
                    hinted(
                        "formula",
                        "Formula",
                        "Fórmula",
                        FieldKind::Text,
                        Words::new(
                            "The output in terms of the inputs' names, as in the calculator: Housing - Shaft, or Length * Width * Height. Functions such as SQRT, EXP and IF work run by run.",
                            "La salida en términos de los nombres de las entradas, como en la calculadora: Alojamiento - Eje, o Largo * Ancho * Alto. Funciones como SQRT, EXP e IF trabajan corrida por corrida.",
                        ),
                    ),
                    field("lsl", "Lower specification limit", "Límite inferior de especificación", FieldKind::Number),
                    field("usl", "Upper specification limit", "Límite superior de especificación", FieldKind::Number),
                    hinted(
                        "runs",
                        "Runs",
                        "Corridas",
                        FieldKind::Number,
                        Words::new(
                            "How many times the inputs are drawn: 10 to 1,000,000; 10,000 when blank. More runs give steadier results, above all in the tails.",
                            "Cuántas veces se extraen las entradas: de 10 a 1 000 000; 10 000 si queda en blanco. Más corridas dan resultados más estables, sobre todo en las colas.",
                        ),
                    ),
                    hinted(
                        "seed",
                        "Seed",
                        "Semilla",
                        FieldKind::Number,
                        Words::new(
                            "A whole number from 1 to 4,294,967,295 (1 when blank): the same seed gives the same draws every time.",
                            "Un número entero de 1 a 4 294 967 295 (1 si queda en blanco): la misma semilla da las mismas extracciones cada vez.",
                        ),
                    ),
                ],
            },
            Section::Table(TableDef {
                key: "inputs",
                label: Words::new("Inputs", "Entradas"),
                columns: &[
                    hinted(
                        "name",
                        "Name",
                        "Nombre",
                        FieldKind::Text,
                        Words::new(
                            "The name the formula uses: letters, digits and _, starting with a letter.",
                            "El nombre que usa la fórmula: letras, dígitos y _, empezando con una letra.",
                        ),
                    ),
                    field("distribution", "Distribution", "Distribución", FieldKind::Choice(DISTRIBUTIONS)),
                    hinted(
                        "p1",
                        "Parameter 1",
                        "Parámetro 1",
                        FieldKind::Number,
                        Words::new(
                            "Normal: the mean. Uniform and triangular: the lowest value. Lognormal: the location, the mean of the value's natural logarithm.",
                            "Normal: la media. Uniforme y triangular: el valor más bajo. Lognormal: la ubicación, la media del logaritmo natural del valor.",
                        ),
                    ),
                    hinted(
                        "p2",
                        "Parameter 2",
                        "Parámetro 2",
                        FieldKind::Number,
                        Words::new(
                            "Normal: the standard deviation. Uniform: the highest value. Triangular: the most likely value. Lognormal: the scale, the standard deviation of the natural logarithm.",
                            "Normal: la desviación estándar. Uniforme: el valor más alto. Triangular: el valor más probable. Lognormal: la escala, la desviación estándar del logaritmo natural.",
                        ),
                    ),
                    hinted(
                        "p3",
                        "Parameter 3",
                        "Parámetro 3",
                        FieldKind::Number,
                        Words::new(
                            "Triangular: the highest value. Lognormal: the threshold, the smallest value possible (0 when blank). Not used by the normal and uniform.",
                            "Triangular: el valor más alto. Lognormal: el umbral, el menor valor posible (0 si queda en blanco). No lo usan la normal ni la uniforme.",
                        ),
                    ),
                    hinted(
                        "contribution",
                        "Share of the variation, %",
                        "Parte de la variación, %",
                        FieldKind::Computed(contribution),
                        Words::new(
                            "The input's squared correlation with the output, over the sum for all inputs: exact for a sum of independent inputs, a guide otherwise.",
                            "La correlación al cuadrado de la entrada con la salida, sobre la suma de todas las entradas: exacta para una suma de entradas independientes, una guía en otro caso.",
                        ),
                    ),
                ],
                start_rows: 3,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("The output's results", "Los resultados de la salida")),
                fields: &[
                    field("mean", "Mean", "Media", FieldKind::Computed(sim_mean)),
                    field("sd", "Standard deviation", "Desviación estándar", FieldKind::Computed(sim_sd)),
                    field("p00135", "0.135th percentile", "Percentil 0.135", FieldKind::Computed(sim_low)),
                    field("median", "Median", "Mediana", FieldKind::Computed(sim_median)),
                    field("p99865", "99.865th percentile", "Percentil 99.865", FieldKind::Computed(sim_high)),
                    field("ppmBelow", "PPM below the lower limit", "PPM debajo del límite inferior", FieldKind::Computed(sim_ppm_below)),
                    field("ppmAbove", "PPM above the upper limit", "PPM arriba del límite superior", FieldKind::Computed(sim_ppm_above)),
                    field("ppmTotal", "PPM outside the limits", "PPM fuera de los límites", FieldKind::Computed(sim_ppm)),
                    field("pp", "Pp", "Pp", FieldKind::Computed(sim_pp)),
                    field("ppk", "Ppk", "Ppk", FieldKind::Computed(sim_ppk)),
                    hinted(
                        "missing",
                        "Runs without a value",
                        "Corridas sin valor",
                        FieldKind::Computed(sim_missing),
                        Words::new(
                            "Runs where the formula gave no number, such as the square root of a negative; they are left out.",
                            "Corridas en que la fórmula no dio número, como la raíz cuadrada de un negativo; se dejan fuera.",
                        ),
                    ),
                ],
            },
        ],
        seed: Some(seed_monte_carlo),
        learn: "monte-carlo-simulation",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::{self, array, text};

    fn js(source: &str) -> Js {
        json::parse(source).unwrap()
    }

    #[test]
    fn rpn_and_priority_are_worked_out_from_the_ratings() {
        // S 8, O 5, D 6: RPN 8·5·6 = 240. Priority: S ≥ 7 with O ≥ 6? no; with O ≥ 4 and D ≥ 7? no
        // (D 6); S ≥ 5 with O ≥ 8? no: not high. Medium: S ≥ 7 with O ≥ 3: yes, so 2.
        let row = js(r#"{"severity":8,"occurrence":5,"detection":6}"#);
        assert_eq!(rpn(&row, &row), Some(240.0));
        assert_eq!(priority(&row, &row), Some(2.0));
        // S 9, O 4, D 2: RPN 72, but high (S ≥ 9 with O ≥ 4), where an RPN alone would rank it low.
        let row = js(r#"{"severity":9,"occurrence":4,"detection":2}"#);
        assert_eq!((rpn(&row, &row), priority(&row, &row)), (Some(72.0), Some(3.0)));
        // S 3, O 5, D 10: RPN 150; not high (S < 5); medium? S ≥ 4 rules fail, S ≥ 2 with O ≥ 7 fails: low.
        let row = js(r#"{"severity":3,"occurrence":5,"detection":10}"#);
        assert_eq!((rpn(&row, &row), priority(&row, &row)), (Some(150.0), Some(1.0)));
        // A rating missing, out of range or not whole gives nothing.
        for bad in [
            r#"{"severity":8,"occurrence":5}"#,
            r#"{"severity":11,"occurrence":5,"detection":6}"#,
            r#"{"severity":0,"occurrence":5,"detection":6}"#,
            r#"{"severity":8.5,"occurrence":5,"detection":6}"#,
        ] {
            let row = js(bad);
            assert_eq!((rpn(&row, &row), priority(&row, &row)), (None, None), "{bad}");
        }
    }

    #[test]
    fn the_ratings_after_the_action_keep_the_first_ones_where_blank() {
        // S 8, O 5, D 6 with O after 2: 8·2·6 = 96; priority: high no; medium S ≥ 7 with O ≥ 3? no
        // (O 2), with D ≥ 5? yes (D 6): 2.
        let row = js(r#"{"severity":8,"occurrence":5,"detection":6,"occurrenceAfter":2}"#);
        assert_eq!((rpn_after(&row, &row), priority_after(&row, &row)), (Some(96.0), Some(2.0)));
        // O after 2 and D after 3: 8·2·3 = 48, low (S ≥ 7 needs O ≥ 3 or D ≥ 5).
        let row = js(r#"{"severity":8,"occurrence":5,"detection":6,"occurrenceAfter":2,"detectionAfter":3}"#);
        assert_eq!((rpn_after(&row, &row), priority_after(&row, &row)), (Some(48.0), Some(1.0)));
        // Nothing revised: nothing after.
        let row = js(r#"{"severity":8,"occurrence":5,"detection":6}"#);
        assert_eq!((rpn_after(&row, &row), priority_after(&row, &row)), (None, None));
        // A revised rating out of range or not whole is invalid: nothing after, and it is flagged,
        // rather than read as not revised (which would have kept 8·5·6).
        let def = crate::workspace::tool("pfmea").unwrap();
        for bad in [0.0, 11.0, 2.5] {
            let row = js(&format!(r#"{{"severity":8,"occurrence":5,"detection":6,"occurrenceAfter":{bad},"detectionAfter":3}}"#));
            assert_eq!((rpn_after(&row, &row), priority_after(&row, &row)), (None, None), "{bad}");
            let data = Js::Object(vec![("rows".into(), Js::Array(vec![row]))]);
            let flagged: Vec<&str> = crate::workspace::invalid_entries(def, &data).iter().map(|e| e.field.key).collect();
            assert_eq!(flagged, ["occurrenceAfter"], "{bad}");
        }
    }

    #[test]
    fn the_action_priority_never_falls_when_a_rating_rises() {
        let mut counts = [0; 4];
        for s in 1..=10u8 {
            for o in 1..=10u8 {
                for d in 1..=10u8 {
                    let p = action_priority(s, o, d);
                    counts[p as usize] += 1;
                    if s < 10 {
                        assert!(action_priority(s + 1, o, d) >= p, "S {s}→{} O {o} D {d}", s + 1);
                    }
                    if o < 10 {
                        assert!(action_priority(s, o + 1, d) >= p, "S {s} O {o}→{} D {d}", o + 1);
                    }
                    if d < 10 {
                        assert!(action_priority(s, o, d + 1) >= p, "S {s} O {o} D {d}→{}", d + 1);
                    }
                }
            }
        }
        // All three levels are used, the corners as expected.
        assert!(counts[1] > 0 && counts[2] > 0 && counts[3] > 0, "{counts:?}");
        assert_eq!(counts.iter().sum::<i32>(), 1000);
        assert_eq!(action_priority(1, 1, 1), 1);
        assert_eq!(action_priority(10, 10, 10), 3);
        assert_eq!(action_priority(10, 1, 1), 2, "a safety effect always deserves review");
        assert_eq!(action_priority(1, 10, 10), 1, "an effect no one notices is low");
    }

    #[test]
    fn the_fmea_totals_count_its_rows() {
        // RPNs 8·5·6 = 240 (medium), 9·4·2 = 72 (high), 10·8·8 = 640 (high, after: 10·2·8 = 160, still
        // high: S ≥ 9 with D ≥ 7). Highest 640; high rows 2; still high after its action: the 640 row,
        // the one row whose priority after is high, so the count agrees with the column; the 9·4·2
        // row is high and not yet re-rated.
        let data = js(r#"{"rows":[{"severity":8,"occurrence":5,"detection":6},{"severity":9,"occurrence":4,"detection":2},
            {"severity":10,"occurrence":8,"detection":8,"occurrenceAfter":2},{}]}"#);
        assert_eq!(highest_rpn(&data, &data), Some(640.0));
        assert_eq!(high_rows(&data, &data), Some(2.0));
        assert_eq!(high_rows_after(&data, &data), Some(1.0));
        assert_eq!(high_rows_not_re_rated(&data, &data), Some(1.0));
        let shown = rows(&data, "rows").iter().filter(|row| priority_after(row, &data) == Some(3.0)).count();
        assert_eq!(high_rows_after(&data, &data), Some(shown as f64));
        // The priority columns write their codes as words.
        let column = PRIORITY_AFTER;
        assert_eq!(column.code_text(3.0, "en"), Some("High"));
        assert_eq!(PRIORITY.code_text(2.0, "es"), Some("Media"));
        assert_eq!(PRIORITY.code_text(1.0, "en"), Some("Low"));
        // Detection after 3 takes the last row to 10·2·3 = 60: S ≥ 9 with O ≥ 4 or D ≥ 7? no: medium.
        let data = js(r#"{"rows":[{"severity":10,"occurrence":8,"detection":8,"occurrenceAfter":2,"detectionAfter":3}]}"#);
        assert_eq!((high_rows(&data, &data), high_rows_after(&data, &data)), (Some(1.0), Some(0.0)));
        assert_eq!(highest_rpn(&js(r#"{"rows":[]}"#), &js("{}")), None);
    }

    fn workspace(tools: &str) -> Js {
        js(&format!(r#"{{"roadmap":"dmaic","current":"define","phases":[],"tools":[{tools}],"links":[]}}"#))
    }

    #[test]
    fn a_pfmea_starts_from_the_matrix_s_top_inputs() {
        // Weights 10 and 5. Totals: Temperature 10·9 + 5·3 = 105, Pressure 10·3 + 5·9 = 75, Operator
        // 10·1 + 5·1 = 15; Humidity is not scored, so it counts neither in the mean nor among the
        // causes: mean (105 + 75 + 15)/3 = 65, Temperature and Pressure.
        let ws = workspace(
            r#"{"id":"t1","kind":"ce-matrix","phase":"analyze","title":"","data":{
                "outputs":[{"output":"Strength","weight":10},{"output":"Look","weight":5}],
                "inputs":[{"step":"Machine","input":"Pressure","s1":3,"s2":9},{"step":"Machine","input":"Temperature","s1":9,"s2":3},
                          {"step":"Man","input":"Operator","s1":1,"s2":1},{"step":"Environment","input":"Humidity"},{"step":"x","input":" "}]}}"#,
        );
        let seed = seed_pfmea(&ws);
        let rows = array(seed.get("rows")).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!((text(rows[0].get("cause")), text(rows[0].get("step"))), (Some("Temperature"), Some("Machine")));
        assert_eq!(text(rows[1].get("cause")), Some("Pressure"));
        // No matrix: three empty rows.
        assert_eq!(array(seed_pfmea(&workspace("")).get("rows")).unwrap().len(), 3);
        // The matrix and the seed use one mean: an input at 50 among 100, 50 and 0 (mean 50) is
        // seeded, and blank rows do not drag the mean down to let more in.
        let ws = workspace(
            r#"{"id":"t1","kind":"ce-matrix","phase":"analyze","title":"","data":{
                "outputs":[{"output":"Fit","weight":10}],
                "inputs":[{"input":"A","s1":10},{"input":"B","s1":5},{"input":"C","s1":0},{"input":"D"},{"input":"E"},{"input":"F"}]}}"#,
        );
        let matrix = &data_of(&ws, "ce-matrix")[0];
        assert_eq!(ideas::ce_mean_total(matrix, matrix), Some(50.0));
        let seed = seed_pfmea(&ws);
        let causes: Vec<_> = array(seed.get("rows")).unwrap().iter().map(|row| text(row.get("cause")).unwrap()).collect();
        assert_eq!(causes, ["A", "B"]);
    }

    #[test]
    fn a_control_plan_starts_from_the_pfmea_s_causes() {
        let ws = workspace(
            r#"{"id":"t1","kind":"pfmea","phase":"improve","title":"","data":{"process":"Line 3 molding","rows":[
                {"step":"Molding","cause":"Barrel temperature","prevention":"Set point locked","detectionControl":"Hourly SPC"},
                {"step":"Molding","cause":" ","mode":"Short shot"},
                {"step":"Packing","cause":"Wrong label","prevention":"","detectionControl":"Scanner"}]}}"#,
        );
        let seed = seed_control_plan(&ws);
        assert_eq!(text(seed.get("part")), Some("Line 3 molding"));
        let rows = array(seed.get("rows")).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(text(rows[0].get("characteristic")), Some("Barrel temperature"));
        assert_eq!(text(rows[0].get("controlMethod")), Some("Set point locked; Hourly SPC"));
        assert_eq!((text(rows[1].get("step")), text(rows[1].get("controlMethod"))), (Some("Packing"), Some("Scanner")));
        assert_eq!(array(seed_control_plan(&workspace("")).get("rows")).unwrap().len(), 3);
    }

    #[test]
    fn the_simulation_s_fields_read_one_run() {
        // X ~ U(0, 10) alone, output X: the mean near 5, the share of the variation 100%, and with
        // limits 1 and 9 about 20% outside, 200,000 PPM (the share's standard error √(0.16/5000) =
        // 0.0057, held within 4, 0.023).
        let data =
            js(r#"{"formula":"X","runs":5000,"seed":3,"lsl":1,"usl":9,"inputs":[{"name":"X","distribution":"uniform","p1":0,"p2":10}]}"#);
        let inputs = array(data.get("inputs")).unwrap();
        assert!((sim_mean(&data, &data).unwrap() - 5.0).abs() < 0.2);
        assert_eq!(contribution(&inputs[0], &data), Some(100.0));
        assert!((sim_ppm(&data, &data).unwrap() - 200_000.0).abs() < 23_000.0);
        assert_eq!(sim_ppm(&data, &data), Some(sim_ppm_below(&data, &data).unwrap() + sim_ppm_above(&data, &data).unwrap()));
        assert_eq!(sim_missing(&data, &data), Some(0.0));
        assert!(sim_low(&data, &data) < sim_median(&data, &data) && sim_median(&data, &data) < sim_high(&data, &data));
        // Uniform: s = 10/√12 = 2.88675; Pp = 8/(6s) = 0.461880 within its sampling error.
        assert!((sim_pp(&data, &data).unwrap() - 8.0 / (6.0 * 10.0 / 12f64.sqrt())).abs() < 0.02);
        assert!(sim_ppk(&data, &data).unwrap() <= sim_pp(&data, &data).unwrap());
        assert!(sim_sd(&data, &data).is_some());
        // Nothing to simulate: no values.
        let empty = seed_monte_carlo(&Js::Null);
        assert_eq!((sim_mean(&empty, &empty), contribution(&inputs[0], &empty)), (None, None));
        assert_eq!(empty.get("runs"), Some(&Js::Number(10_000.0)));
        assert_eq!(distribution_ids().count(), 4);
    }
}
