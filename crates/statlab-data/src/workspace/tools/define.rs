//! The workspace's Define tools: what the project is for, who it serves and how it is planned.

use super::super::{Words, data_of, num, rows, txt};
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
use crate::js;
use crate::json::Js;

/// The gap between the baseline and the goal, in the metric's own units.
fn gap(data: &Js, _: &Js) -> Option<f64> {
    Some(num(data, "goal")? - num(data, "baseline")?)
}

/// The share of the baseline the goal closes, in percent.
fn gap_percent(data: &Js, _: &Js) -> Option<f64> {
    let (baseline, goal) = (num(data, "baseline")?, num(data, "goal")?);
    (baseline != 0.0).then(|| 100.0 * (goal - baseline) / baseline.abs())
}

/// The team rows with something typed in them; `None` (left out) when there are none, so a new
/// charter's three empty rows count no one.
fn team_size(data: &Js, _: &Js) -> Option<f64> {
    let filled =
        rows(data, "team").iter().filter(|row| ["name", "role", "area"].iter().any(|key| !txt(row, key).trim().is_empty())).count();
    (filled > 0).then_some(filled as f64)
}

/// An object of the given fields, for seeds.
fn object(fields: Vec<(&str, Js)>) -> Js {
    Js::Object(fields.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

/// Rows padded with empty ones up to `least`, since a seeded table does not get its starting rows.
pub(crate) fn padded(mut rows: Vec<Js>, least: usize) -> Vec<Js> {
    while rows.len() < least {
        rows.push(Js::Object(Vec::new()));
    }
    rows
}

/// The day number (days since 1970-01-01) of a date written YYYY-MM-DD, as the date picker writes
/// it; `None` for anything else, including days a month does not have (2027-02-30).
pub fn day_number(text: &str) -> Option<i64> {
    let text = text.trim();
    let bytes = text.as_bytes();
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' || !digits(0..4) || !digits(5..7) || !digits(8..10) {
        return None;
    }
    let (year, month, day): (i64, i64, i64) = (text[0..4].parse().ok()?, text[5..7].parse().ok()?, text[8..10].parse().ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let days = js::days_from_civil(year, month, day);
    (js::civil_from_days(days) == (year, month, day)).then_some(days)
}

/// The calendar days from a start date to an end date, both counted; `None` when either is missing
/// or the end comes first.
fn span_days(start: &str, end: &str) -> Option<f64> {
    let (start, end) = (day_number(start)?, day_number(end)?);
    (end >= start).then(|| (end - start + 1) as f64)
}

// Voice of the customer.

const PRIORITIES: &[(&str, Words)] =
    &[("high", Words::new("High", "Alta")), ("medium", Words::new("Medium", "Media")), ("low", Words::new("Low", "Baja"))];

/// How many voices are of high priority.
fn high_priority(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "voices").iter().filter(|row| txt(row, "priority") == "high").count() as f64)
}

// CTQ tree.

/// The width between a requirement's limits, when both are given and in order.
fn tolerance(row: &Js, _: &Js) -> Option<f64> {
    let (lower, upper) = (num(row, "lower")?, num(row, "upper")?);
    (upper >= lower).then_some(upper - lower)
}

/// A CTQ tree's first rows: each need the voice-of-the-customer tools found, with the CTQ it
/// became.
fn ctq_seed(workspace: &Js) -> Js {
    let mut found = Vec::new();
    for data in data_of(workspace, "voc") {
        for voice in rows(data, "voices") {
            let (need, ctq) = (txt(voice, "need").trim(), txt(voice, "ctq").trim());
            if !need.is_empty() || !ctq.is_empty() {
                found.push(super::super::row(&[("need", need), ("ctq", ctq)]));
            }
        }
    }
    object(vec![("rows", Js::Array(padded(found, 4)))])
}

// Stakeholders.

const ATTITUDES: &[(&str, Words)] = &[
    ("opposed", Words::new("Opposed", "En contra")),
    ("doubtful", Words::new("Doubtful", "Con dudas")),
    ("neutral", Words::new("Neutral", "Neutral")),
    ("supportive", Words::new("Supportive", "A favor")),
    ("champion", Words::new("Champion", "Impulsor")),
];

/// An attitude's place on the scale, from −2 (opposed) to 2 (champion).
pub fn attitude_score(id: &str) -> Option<f64> {
    ATTITUDES.iter().position(|(option, _)| *option == id).map(|k| k as f64 - 2.0)
}

/// How far a stakeholder's attitude must move, in steps of the scale: wanted less current.
fn attitude_gap(row: &Js, _: &Js) -> Option<f64> {
    Some(attitude_score(txt(row, "wanted"))? - attitude_score(txt(row, "current"))?)
}

/// A score from 1 to 5, or `None` outside it.
fn score(row: &Js, key: &str) -> Option<f64> {
    num(row, key).filter(|x| (1.0..=5.0).contains(x))
}

/// A stakeholder's priority: impact × influence, from 1 to 25.
fn stakeholder_priority(row: &Js, _: &Js) -> Option<f64> {
    Some(score(row, "impact")? * score(row, "influence")?)
}

// RACI.

/// The people's columns of a RACI chart, in order.
pub const PEOPLE: [&str; 8] = ["p1", "p2", "p3", "p4", "p5", "p6", "p7", "p8"];
/// The fields that name them.
pub const PEOPLE_NAMES: [&str; 8] = ["person1", "person2", "person3", "person4", "person5", "person6", "person7", "person8"];

const RACI: &[(&str, Words)] = &[
    ("R", Words::new("R: does the work", "R: hace el trabajo")),
    ("A", Words::new("A: answers for it", "A: rinde cuentas")),
    ("C", Words::new("C: is consulted", "C: es consultado")),
    ("I", Words::new("I: is informed", "I: es informado")),
];

/// A task's problems: how far its A's are from exactly one, and one more when no one is R. A row
/// with no task and no letters has none to count.
fn raci_problems(row: &Js, _: &Js) -> Option<f64> {
    let letters: Vec<&str> = PEOPLE.iter().map(|key| txt(row, key)).collect();
    if txt(row, "task").trim().is_empty() && letters.iter().all(|letter| letter.is_empty()) {
        return None;
    }
    let accountable = letters.iter().filter(|letter| **letter == "A").count() as f64;
    let responsible = letters.iter().filter(|letter| **letter == "R").count();
    Some((accountable - 1.0).abs() + if responsible == 0 { 1.0 } else { 0.0 })
}

/// How many tasks have a problem.
fn raci_tasks_with_problems(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "tasks").iter().filter(|row| raci_problems(row, data).is_some_and(|n| n > 0.0)).count() as f64)
}

// Financial benefits.

const BENEFIT_KINDS: &[(&str, Words)] = &[
    ("hard", Words::new("Hard: shows in the accounts", "Duro: se ve en las cuentas")),
    ("soft", Words::new("Soft: real but not booked", "Blando: real pero no contabilizado")),
];

/// A line's saving a year: its cost before less its cost after.
fn saving(row: &Js, _: &Js) -> Option<f64> {
    Some(num(row, "baseline")? - num(row, "expected")?)
}

fn savings_of(data: &Js, kind: &str) -> f64 {
    rows(data, "lines").iter().filter(|row| txt(row, "category") == kind).filter_map(|row| saving(row, data)).sum()
}

fn hard_savings(data: &Js, _: &Js) -> Option<f64> {
    Some(savings_of(data, "hard"))
}

fn soft_savings(data: &Js, _: &Js) -> Option<f64> {
    Some(savings_of(data, "soft"))
}

fn one_time_costs(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "lines").iter().filter_map(|row| num(row, "oneTime")).sum())
}

/// The months the hard savings take to pay back the one-time costs; `None` when there are no hard
/// savings to pay them.
fn payback_months(data: &Js, _: &Js) -> Option<f64> {
    let hard = savings_of(data, "hard");
    (hard > 0.0).then(|| 12.0 * one_time_costs(data, data).unwrap_or(0.0) / hard)
}

/// The first year's net: hard savings less the one-time costs.
fn first_year_net(data: &Js, _: &Js) -> Option<f64> {
    Some(savings_of(data, "hard") - one_time_costs(data, data).unwrap_or(0.0))
}

// Project plan.

/// A task's calendar days, its start and end both counted.
fn task_days(row: &Js, _: &Js) -> Option<f64> {
    span_days(txt(row, "start"), txt(row, "end"))
}

/// The plan's share done, each task weighed by its days: Σ days · done / Σ days, over the tasks
/// with dates; a dated task with no percent done counts as 0% done.
fn plan_done(data: &Js, _: &Js) -> Option<f64> {
    let (mut weighed, mut days) = (0.0, 0.0);
    for row in rows(data, "tasks") {
        if let Some(length) = task_days(row, data) {
            let done = num(row, "done").unwrap_or(0.0);
            weighed += length * done.clamp(0.0, 100.0);
            days += length;
        }
    }
    (days > 0.0).then(|| weighed / days)
}

/// The plan's calendar days, from the earliest start to the latest end, both counted.
fn plan_span(data: &Js, _: &Js) -> Option<f64> {
    let dated: Vec<(i64, i64)> = rows(data, "tasks")
        .iter()
        .filter_map(|row| Some((day_number(txt(row, "start"))?, day_number(txt(row, "end"))?)))
        .filter(|(start, end)| end >= start)
        .collect();
    let first = dated.iter().map(|(start, _)| *start).min()?;
    let last = dated.iter().map(|(_, end)| *end).max()?;
    Some((last - first + 1) as f64)
}

// Action plan.

const STATUSES: &[(&str, Words)] =
    &[("open", Words::new("Open", "Abierta")), ("doing", Words::new("In progress", "En curso")), ("done", Words::new("Done", "Hecha"))];

/// The actions written down.
fn actions_named(data: &Js) -> impl Iterator<Item = &Js> {
    rows(data, "actions").iter().filter(|row| !txt(row, "action").trim().is_empty())
}

fn actions_count(data: &Js, _: &Js) -> Option<f64> {
    Some(actions_named(data).count() as f64)
}

fn actions_done(data: &Js, _: &Js) -> Option<f64> {
    Some(actions_named(data).filter(|row| txt(row, "status") == "done").count() as f64)
}

/// The share of the actions written down that are done, in percent.
fn actions_done_percent(data: &Js, _: &Js) -> Option<f64> {
    let all = actions_named(data).count();
    (all > 0).then(|| 100.0 * actions_done(data, data).unwrap_or(0.0) / all as f64)
}

pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        kind: "charter",
        name: Words::new("Project charter", "Acta del proyecto"),
        family: super::Family::Define,
        purpose: Words::new(
            "States the problem, the goal and its metric, the scope and the team, so everyone works on the same thing and the sponsor can approve it.",
            "Plantea el problema, la meta y su métrica, el alcance y el equipo, para que todos trabajen en lo mismo y el patrocinador lo apruebe.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("The case", "El caso")),
                fields: &[
                    hinted(
                        "problem",
                        "Problem statement",
                        "Planteamiento del problema",
                        FieldKind::LongText,
                        Words::new(
                            "What is wrong, where, since when and how big, in numbers; no causes and no solutions yet.",
                            "Qué está mal, dónde, desde cuándo y de qué tamaño, en números; todavía sin causas ni soluciones.",
                        ),
                    ),
                    field("businessCase", "Business case", "Justificación del negocio", FieldKind::LongText),
                    field("goalStatement", "Goal statement", "Enunciado de la meta", FieldKind::LongText),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("The metric", "La métrica")),
                fields: &[
                    field("metric", "Primary metric", "Métrica principal", FieldKind::Text),
                    field("unit", "Unit", "Unidad", FieldKind::Text),
                    field("baseline", "Baseline", "Línea base", FieldKind::Number),
                    field("goal", "Goal", "Meta", FieldKind::Number),
                    field("gap", "Change to reach the goal", "Cambio para llegar a la meta", FieldKind::Computed(gap)),
                    field("gapPercent", "Change, % of the baseline", "Cambio, % de la línea base", FieldKind::Computed(gap_percent)),
                    field("secondary", "Secondary (guard) metrics", "Métricas secundarias (de resguardo)", FieldKind::LongText),
                ],
            },
            Section::Fields {
                heading: Some(Words::new("Scope and dates", "Alcance y fechas")),
                fields: &[
                    field("inScope", "In scope", "Dentro del alcance", FieldKind::LongText),
                    field("outOfScope", "Out of scope", "Fuera del alcance", FieldKind::LongText),
                    field("start", "Start", "Inicio", FieldKind::Date),
                    field("end", "Target finish", "Fin previsto", FieldKind::Date),
                    field("sponsor", "Sponsor", "Patrocinador", FieldKind::Text),
                    field("leader", "Project leader", "Líder del proyecto", FieldKind::Text),
                    field("teamSize", "Team members", "Integrantes del equipo", FieldKind::Computed(team_size)),
                ],
            },
            Section::Table(TableDef {
                key: "team",
                label: Words::new("Team", "Equipo"),
                columns: &[
                    field("name", "Name", "Nombre", FieldKind::Text),
                    field("role", "Role", "Rol", FieldKind::Text),
                    field("area", "Area", "Área", FieldKind::Text),
                ],
                start_rows: 3,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "project-charter",
    },
    ToolDef {
        kind: "sipoc",
        name: Words::new("SIPOC", "SIPOC"),
        family: super::Family::Define,
        purpose: Words::new(
            "Maps the process at a high level: its suppliers, inputs, five to seven steps, outputs and customers, so the team agrees where it starts and ends.",
            "Mapea el proceso a alto nivel: sus proveedores, entradas, cinco a siete pasos, salidas y clientes, para que el equipo acuerde dónde empieza y dónde termina.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[
                    field("process", "Process", "Proceso", FieldKind::Text),
                    field("starts", "Starts when", "Empieza cuando", FieldKind::Text),
                    field("ends", "Ends when", "Termina cuando", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "rows",
                label: Words::new("Suppliers, inputs, steps, outputs and customers", "Proveedores, entradas, pasos, salidas y clientes"),
                columns: &[
                    field("supplier", "Supplier", "Proveedor", FieldKind::Text),
                    field("input", "Input", "Entrada", FieldKind::Text),
                    field("step", "Process step", "Paso del proceso", FieldKind::Text),
                    field("output", "Output", "Salida", FieldKind::Text),
                    field("customer", "Customer", "Cliente", FieldKind::Text),
                ],
                start_rows: 5,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "sipoc-diagram",
    },
    ToolDef {
        kind: "voc",
        name: Words::new("Voice of the customer", "Voz del cliente"),
        family: super::Family::Define,
        purpose: Words::new(
            "Collects what customers say in their own words and turns each comment into a need and a requirement the process can measure.",
            "Reúne lo que dicen los clientes con sus propias palabras y convierte cada comentario en una necesidad y en un requisito que el proceso puede medir.",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("How we listened", "Cómo escuchamos")),
                fields: &[
                    hinted(
                        "sources",
                        "Sources",
                        "Fuentes",
                        FieldKind::LongText,
                        Words::new(
                            "Interviews, surveys, complaints, returns, visits, warranty claims: who was asked, how many and when.",
                            "Entrevistas, encuestas, quejas, devoluciones, visitas, garantías: a quién se preguntó, cuántos y cuándo.",
                        ),
                    ),
                    field("highPriority", "Voices of high priority", "Voces de prioridad alta", FieldKind::Computed(high_priority)),
                ],
            },
            Section::Table(TableDef {
                key: "voices",
                label: Words::new("What customers said", "Lo que dijeron los clientes"),
                columns: &[
                    field("segment", "Customer segment", "Segmento de clientes", FieldKind::Text),
                    hinted(
                        "verbatim",
                        "What they said, word for word",
                        "Lo que dijeron, palabra por palabra",
                        FieldKind::LongText,
                        Words::new("Their words, not ours.", "Sus palabras, no las nuestras."),
                    ),
                    field("need", "The need behind it", "La necesidad detrás", FieldKind::Text),
                    hinted(
                        "ctq",
                        "Critical to quality (CTQ)",
                        "Crítico para la calidad (CTQ)",
                        FieldKind::Text,
                        Words::new("A requirement we can measure, with its target.", "Un requisito que podamos medir, con su objetivo."),
                    ),
                    field("priority", "Priority", "Prioridad", FieldKind::Choice(PRIORITIES)),
                ],
                start_rows: 4,
                totals: &[],
            }),
        ],
        seed: None,
        learn: "voice-of-the-customer",
    },
    ToolDef {
        kind: "ctq-tree",
        name: Words::new("CTQ tree", "Árbol CTQ"),
        family: super::Family::Define,
        purpose: Words::new(
            "Breaks each customer need into its drivers and each driver into requirements with a measure, a target and limits, so a vague need becomes numbers.",
            "Desglosa cada necesidad del cliente en sus impulsores y cada impulsor en requisitos con una medida, un objetivo y límites, para que una necesidad vaga se vuelva números.",
        ),
        sections: &[
            Section::Fields { heading: None, fields: &[field("product", "Product or service", "Producto o servicio", FieldKind::Text)] },
            Section::Table(TableDef {
                key: "rows",
                label: Words::new("Needs, drivers and requirements", "Necesidades, impulsores y requisitos"),
                columns: &[
                    hinted(
                        "need",
                        "Need",
                        "Necesidad",
                        FieldKind::Text,
                        Words::new("Repeat it on each of its rows.", "Repítala en cada una de sus filas."),
                    ),
                    field("driver", "Driver", "Impulsor", FieldKind::Text),
                    field("ctq", "Requirement (CTQ)", "Requisito (CTQ)", FieldKind::Text),
                    field("measure", "Measure and unit", "Medida y unidad", FieldKind::Text),
                    field("target", "Target", "Objetivo", FieldKind::Number),
                    field("lower", "Lower limit", "Límite inferior", FieldKind::Number),
                    field("upper", "Upper limit", "Límite superior", FieldKind::Number),
                    field("tolerance", "Tolerance", "Tolerancia", FieldKind::Computed(tolerance)),
                ],
                start_rows: 4,
                totals: &[],
            }),
        ],
        seed: Some(ctq_seed),
        learn: "ctq-tree",
    },
    ToolDef {
        kind: "stakeholders",
        name: Words::new("Stakeholder analysis", "Análisis de partes interesadas"),
        family: super::Family::Define,
        purpose: Words::new(
            "Lists the people the project touches, how much it affects them and how much they can help or block it, where they stand and how to bring them along.",
            "Enumera a las personas que el proyecto toca, cuánto las afecta y cuánto pueden ayudarlo o frenarlo, dónde están y cómo sumarlas.",
        ),
        sections: &[Section::Table(TableDef {
            key: "people",
            label: Words::new("Stakeholders", "Partes interesadas"),
            columns: &[
                field("name", "Name or group", "Nombre o grupo", FieldKind::Text),
                field("role", "Role", "Rol", FieldKind::Text),
                hinted(
                    "impact",
                    "Impact on them",
                    "Impacto en ellos",
                    FieldKind::Number,
                    Words::new(
                        "How much the project changes their work: 1 (little) to 5 (a lot).",
                        "Cuánto cambia el proyecto su trabajo: 1 (poco) a 5 (mucho).",
                    ),
                ),
                hinted(
                    "influence",
                    "Influence",
                    "Influencia",
                    FieldKind::Number,
                    Words::new(
                        "How much they can help or block it: 1 (little) to 5 (a lot).",
                        "Cuánto pueden ayudarlo o frenarlo: 1 (poco) a 5 (mucho).",
                    ),
                ),
                field(
                    "priority",
                    "Priority (impact × influence)",
                    "Prioridad (impacto × influencia)",
                    FieldKind::Computed(stakeholder_priority),
                ),
                field("current", "Where they stand now", "Dónde están ahora", FieldKind::Choice(ATTITUDES)),
                field("wanted", "Where we need them", "Dónde los necesitamos", FieldKind::Choice(ATTITUDES)),
                hinted(
                    "gap",
                    "Steps to move",
                    "Pasos por mover",
                    FieldKind::Computed(attitude_gap),
                    Words::new("Steps on the scale from opposed to champion.", "Pasos en la escala de en contra a impulsor."),
                ),
                field("plan", "How we bring them along", "Cómo los sumamos", FieldKind::LongText),
            ],
            start_rows: 4,
            totals: &[],
        })],
        seed: None,
        learn: "stakeholder-analysis",
    },
    ToolDef {
        kind: "raci",
        name: Words::new("RACI chart", "Matriz RACI"),
        family: super::Family::Define,
        purpose: Words::new(
            "Says for each task who does the work (R), the one person who answers for it (A), who is consulted (C) and who is kept informed (I).",
            "Dice para cada tarea quién hace el trabajo (R), la única persona que rinde cuentas (A), a quién se consulta (C) y a quién se mantiene informado (I).",
        ),
        sections: &[
            Section::Fields {
                heading: Some(Words::new("People, one for each column", "Personas, una por columna")),
                fields: &[
                    field("person1", "Person 1", "Persona 1", FieldKind::Text),
                    field("person2", "Person 2", "Persona 2", FieldKind::Text),
                    field("person3", "Person 3", "Persona 3", FieldKind::Text),
                    field("person4", "Person 4", "Persona 4", FieldKind::Text),
                    field("person5", "Person 5", "Persona 5", FieldKind::Text),
                    field("person6", "Person 6", "Persona 6", FieldKind::Text),
                    field("person7", "Person 7", "Persona 7", FieldKind::Text),
                    field("person8", "Person 8", "Persona 8", FieldKind::Text),
                ],
            },
            Section::Table(TableDef {
                key: "tasks",
                label: Words::new("Tasks", "Tareas"),
                columns: &[
                    field("task", "Task or decision", "Tarea o decisión", FieldKind::Text),
                    field("p1", "Person 1", "Persona 1", FieldKind::Choice(RACI)),
                    field("p2", "Person 2", "Persona 2", FieldKind::Choice(RACI)),
                    field("p3", "Person 3", "Persona 3", FieldKind::Choice(RACI)),
                    field("p4", "Person 4", "Persona 4", FieldKind::Choice(RACI)),
                    field("p5", "Person 5", "Persona 5", FieldKind::Choice(RACI)),
                    field("p6", "Person 6", "Persona 6", FieldKind::Choice(RACI)),
                    field("p7", "Person 7", "Persona 7", FieldKind::Choice(RACI)),
                    field("p8", "Person 8", "Persona 8", FieldKind::Choice(RACI)),
                    hinted(
                        "problems",
                        "Problems",
                        "Problemas",
                        FieldKind::Computed(raci_problems),
                        Words::new(
                            "0 when the task has exactly one A and at least one R.",
                            "0 cuando la tarea tiene exactamente una A y al menos una R.",
                        ),
                    ),
                ],
                start_rows: 5,
                totals: &[(Words::new("Tasks with a problem", "Tareas con algún problema"), raci_tasks_with_problems)],
            }),
        ],
        seed: None,
        learn: "raci-chart",
    },
    ToolDef {
        kind: "benefits",
        name: Words::new("Financial benefits", "Beneficios financieros"),
        family: super::Family::Define,
        purpose: Words::new(
            "Puts a value on the project, line by line: what each cost is now, what it will be, the saving a year, the one-time costs and how soon they pay back.",
            "Pone valor al proyecto, línea por línea: cuánto cuesta cada cosa hoy, cuánto costará, el ahorro al año, los costos únicos y en cuánto tiempo se recuperan.",
        ),
        sections: &[
            Section::Fields {
                heading: None,
                fields: &[hinted(
                    "currency",
                    "Currency",
                    "Moneda",
                    FieldKind::Text,
                    Words::new("Costs and savings are a year's, in this currency.", "Los costos y ahorros son de un año, en esta moneda."),
                )],
            },
            Section::Table(TableDef {
                key: "lines",
                label: Words::new("Savings by line", "Ahorros por línea"),
                columns: &[
                    field("category", "Kind", "Tipo", FieldKind::Choice(BENEFIT_KINDS)),
                    field("description", "Description", "Descripción", FieldKind::Text),
                    field("baseline", "Cost a year now", "Costo al año hoy", FieldKind::Number),
                    field("expected", "Cost a year after", "Costo al año después", FieldKind::Number),
                    field("saving", "Saving a year", "Ahorro al año", FieldKind::Computed(saving)),
                    field("oneTime", "One-time cost", "Costo único", FieldKind::Number),
                ],
                start_rows: 3,
                totals: &[
                    (Words::new("Hard savings a year", "Ahorros duros al año"), hard_savings),
                    (Words::new("Soft savings a year", "Ahorros blandos al año"), soft_savings),
                    (Words::new("One-time costs", "Costos únicos"), one_time_costs),
                ],
            }),
            Section::Fields {
                heading: Some(Words::new("Payback and approval", "Recuperación y aprobación")),
                fields: &[
                    hinted(
                        "payback",
                        "Payback, months",
                        "Recuperación, meses",
                        FieldKind::Computed(payback_months),
                        Words::new(
                            "The one-time costs over the hard savings a month; soft savings are left out.",
                            "Los costos únicos entre los ahorros duros de un mes; los ahorros blandos no cuentan.",
                        ),
                    ),
                    field("firstYear", "First year's net", "Neto del primer año", FieldKind::Computed(first_year_net)),
                    field("approvedBy", "Checked by (finance)", "Revisado por (finanzas)", FieldKind::Text),
                    field("approvedAt", "Checked on", "Revisado el", FieldKind::Date),
                    field("notes", "Assumptions", "Supuestos", FieldKind::LongText),
                ],
            },
        ],
        seed: None,
        learn: "financial-benefits",
    },
    ToolDef {
        kind: "plan",
        name: Words::new("Project plan (Gantt)", "Plan del proyecto (Gantt)"),
        family: super::Family::Define,
        purpose: Words::new(
            "Lays the project's tasks along the calendar, each with its owner, its dates and how much is done, so delays show early.",
            "Ordena las tareas del proyecto en el calendario, cada una con su responsable, sus fechas y cuánto lleva hecho, para que los retrasos se vean pronto.",
        ),
        sections: &[
            Section::Table(TableDef {
                key: "tasks",
                label: Words::new("Tasks", "Tareas"),
                columns: &[
                    field("task", "Task", "Tarea", FieldKind::Text),
                    field("phase", "Phase", "Fase", FieldKind::Text),
                    field("owner", "Owner", "Responsable", FieldKind::Text),
                    field("start", "Start", "Inicio", FieldKind::Date),
                    field("end", "End", "Fin", FieldKind::Date),
                    field("days", "Days", "Días", FieldKind::Computed(task_days)),
                    hinted("done", "Done, %", "Hecho, %", FieldKind::Number, Words::new("From 0 to 100.", "De 0 a 100.")),
                ],
                start_rows: 5,
                totals: &[],
            }),
            Section::Fields {
                heading: Some(Words::new("Progress", "Avance")),
                fields: &[
                    hinted(
                        "overallDone",
                        "Done overall, %",
                        "Hecho en total, %",
                        FieldKind::Computed(plan_done),
                        Words::new("Each task weighed by its days.", "Cada tarea pesa según sus días."),
                    ),
                    field(
                        "span",
                        "Calendar days, first start to last end",
                        "Días de calendario, del primer inicio al último fin",
                        FieldKind::Computed(plan_span),
                    ),
                ],
            },
        ],
        seed: None,
        learn: "project-plan-gantt",
    },
    ToolDef {
        kind: "action-plan",
        name: Words::new("Action plan", "Plan de acción"),
        family: super::Family::Define,
        purpose: Words::new(
            "Keeps the actions agreed, each with one owner, a due date and its status, so nothing agreed is forgotten.",
            "Guarda las acciones acordadas, cada una con un responsable, una fecha y su estado, para que nada de lo acordado se olvide.",
        ),
        sections: &[Section::Table(TableDef {
            key: "actions",
            label: Words::new("Actions", "Acciones"),
            columns: &[
                field("action", "Action", "Acción", FieldKind::Text),
                field("owner", "Owner", "Responsable", FieldKind::Text),
                field("due", "Due", "Fecha límite", FieldKind::Date),
                field("status", "Status", "Estado", FieldKind::Choice(STATUSES)),
                field("notes", "Notes", "Notas", FieldKind::LongText),
            ],
            start_rows: 5,
            totals: &[
                (Words::new("Actions", "Acciones"), actions_count),
                (Words::new("Done", "Hechas"), actions_done),
                (Words::new("Done, %", "Hechas, %"), actions_done_percent),
            ],
        })],
        seed: None,
        learn: "action-plan",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;
    use crate::workspace::{add_tool, new_workspace, update_tool, with_field, workspace_tools};

    fn js(text: &str) -> Js {
        parse(text).unwrap()
    }

    #[test]
    fn dates_are_read_as_the_date_picker_writes_them() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("1970-01-02"), Some(1));
        // 2000 is a leap year: 2000-03-01 is day 11017 (30 years of 365 days and 7 leap days to
        // 2000-01-01 is 10957, then 31 + 29 days).
        assert_eq!(day_number("2000-03-01"), Some(10957 + 60));
        assert_eq!(day_number(" 2027-02-28 "), Some(day_number("2027-03-01").unwrap() - 1));
        for bad in ["2027-02-29", "2027-13-01", "2027-00-10", "2027-1-5", "27-01-05", "2027/01/05", "", "soon", "2027-01-32"] {
            assert_eq!(day_number(bad), None, "{bad}");
        }
        assert_eq!(day_number("2028-02-29").map(|d| d - day_number("2028-02-28").unwrap()), Some(1));
    }

    #[test]
    fn voc_counts_its_voices_of_high_priority() {
        let data = js(r#"{"voices":[{"priority":"high"},{"priority":"low"},{"priority":"high"},{"priority":""}]}"#);
        // Two of the four are high.
        assert_eq!(high_priority(&data, &data), Some(2.0));
        assert_eq!(high_priority(&js("{}"), &js("{}")), Some(0.0));
    }

    #[test]
    fn a_requirement_s_tolerance_is_its_upper_less_its_lower_limit() {
        // 505 − 498.5 = 6.5.
        assert_eq!(tolerance(&js(r#"{"lower":498.5,"upper":505}"#), &Js::Null), Some(6.5));
        assert_eq!(tolerance(&js(r#"{"lower":5,"upper":5}"#), &Js::Null), Some(0.0));
        assert_eq!(tolerance(&js(r#"{"lower":6,"upper":5}"#), &Js::Null), None, "limits out of order");
        assert_eq!(tolerance(&js(r#"{"upper":5}"#), &Js::Null), None);
    }

    #[test]
    fn a_ctq_tree_starts_from_the_voices_needs() {
        let workspace = new_workspace("dmaic").unwrap();
        let (workspace, id) = add_tool(&workspace, "voc", "define", "", "").unwrap();
        let workspace = update_tool(&workspace, &id, |tool| {
            with_field(
                tool,
                "data",
                js(r#"{"sources":"","voices":[
                    {"segment":"Retail","verbatim":"Jars are half empty","need":"Full jars","ctq":"Fill weight ≥ 500 g","priority":"high"},
                    {"segment":"","verbatim":"","need":"","ctq":"","priority":""},
                    {"segment":"Retail","verbatim":"Lids leak","need":"No leaks","ctq":"","priority":"medium"}]}"#),
            )
        });
        let (workspace, tree) = add_tool(&workspace, "ctq-tree", "define", "", "").unwrap();
        let data =
            workspace_tools(&workspace).iter().find(|tool| crate::json::text(tool.get("id")) == Some(&tree)).unwrap().get("data").unwrap();
        let seeded = rows(data, "rows");
        assert_eq!(seeded.len(), 4, "two needs and two empty rows");
        assert_eq!((txt(&seeded[0], "need"), txt(&seeded[0], "ctq")), ("Full jars", "Fill weight ≥ 500 g"));
        assert_eq!((txt(&seeded[1], "need"), txt(&seeded[1], "ctq")), ("No leaks", ""));
        assert_eq!(seeded[2].get("target"), Some(&Js::Null));
        // With no voices, the four starting rows.
        let (workspace, tree) = add_tool(&new_workspace("dmaic").unwrap(), "ctq-tree", "define", "", "").unwrap();
        assert_eq!(rows(workspace_tools(&workspace)[0].get("data").unwrap(), "rows").len(), 4, "{tree}");
    }

    #[test]
    fn a_stakeholder_s_priority_and_the_steps_their_attitude_must_move() {
        // Impact 4 × influence 5 = 20; from doubtful (−1) to champion (2) is 3 steps.
        let row = js(r#"{"impact":4,"influence":5,"current":"doubtful","wanted":"champion"}"#);
        assert_eq!(stakeholder_priority(&row, &Js::Null), Some(20.0));
        assert_eq!(attitude_gap(&row, &Js::Null), Some(3.0));
        // From supportive (1) back to neutral (0) is −1: they may stay where they are.
        assert_eq!(attitude_gap(&js(r#"{"current":"supportive","wanted":"neutral"}"#), &Js::Null), Some(-1.0));
        assert_eq!(attitude_gap(&js(r#"{"current":"supportive","wanted":""}"#), &Js::Null), None);
        assert_eq!(stakeholder_priority(&js(r#"{"impact":6,"influence":5}"#), &Js::Null), None, "scores run from 1 to 5");
        assert_eq!(stakeholder_priority(&js(r#"{"impact":1,"influence":1}"#), &Js::Null), Some(1.0));
        assert_eq!(attitude_score("opposed"), Some(-2.0));
        assert_eq!(attitude_score("champion"), Some(2.0));
    }

    #[test]
    fn a_raci_task_needs_one_a_and_at_least_one_r() {
        let problems = |text: &str| raci_problems(&js(text), &Js::Null);
        assert_eq!(problems(r#"{"task":"Measure","p1":"A","p2":"R","p3":"C"}"#), Some(0.0));
        // An A who also does the work still needs an R beside: 0 for the A, 1 for no R.
        assert_eq!(problems(r#"{"task":"Approve","p1":"A","p2":"I"}"#), Some(1.0));
        // Two A's and no R: |2 − 1| + 1 = 2.
        assert_eq!(problems(r#"{"task":"Buy","p1":"A","p2":"A","p3":"C"}"#), Some(2.0));
        // No A, two R's: |0 − 1| = 1.
        assert_eq!(problems(r#"{"task":"Train","p4":"R","p8":"R"}"#), Some(1.0));
        // A task with no letters: no A and no R.
        assert_eq!(problems(r#"{"task":"Report"}"#), Some(2.0));
        assert_eq!(problems(r#"{"task":"  ","p1":""}"#), None, "an empty row has nothing to check");
        let data = js(r#"{"tasks":[{"task":"Measure","p1":"A","p2":"R"},{"task":"Buy","p1":"A","p2":"A"},{"task":""},{"task":"Report"}]}"#);
        // "Buy" and "Report" have problems; the empty row does not count.
        assert_eq!(raci_tasks_with_problems(&data, &data), Some(2.0));
    }

    #[test]
    fn benefits_add_up_and_pay_back() {
        let data = js(r#"{"lines":[
            {"category":"hard","baseline":120000,"expected":80000,"oneTime":30000},
            {"category":"hard","baseline":20000,"expected":12000,"oneTime":6000},
            {"category":"soft","baseline":15000,"expected":5000,"oneTime":null},
            {"category":"","baseline":1000,"expected":0,"oneTime":0},
            {"category":"hard","baseline":null,"expected":500}]}"#);
        // Savings 40000, 8000, 10000 and 1000; the last line has no baseline.
        assert_eq!(saving(&rows(&data, "lines")[0], &data), Some(40000.0));
        assert_eq!(saving(&rows(&data, "lines")[4], &data), None);
        // Hard 40000 + 8000 = 48000; soft 10000; the uncategorized line is in neither.
        assert_eq!(hard_savings(&data, &data), Some(48000.0));
        assert_eq!(soft_savings(&data, &data), Some(10000.0));
        // One-time 30000 + 6000 + 0 = 36000.
        assert_eq!(one_time_costs(&data, &data), Some(36000.0));
        // Payback 12 · 36000 / 48000 = 9 months; first year 48000 − 36000 = 12000.
        assert_eq!(payback_months(&data, &data), Some(9.0));
        assert_eq!(first_year_net(&data, &data), Some(12000.0));
        let soft_only = js(r#"{"lines":[{"category":"soft","baseline":10,"expected":5,"oneTime":100}]}"#);
        assert_eq!(payback_months(&soft_only, &soft_only), None, "soft savings never pay back cash");
        // A line whose cost rises is a negative saving: −5 + 0 one-time, so no payback.
        let worse = js(r#"{"lines":[{"category":"hard","baseline":10,"expected":15,"oneTime":0}]}"#);
        assert_eq!(payback_months(&worse, &worse), None);
        assert_eq!(first_year_net(&worse, &worse), Some(-5.0));
    }

    #[test]
    fn a_charter_counts_only_the_team_rows_with_someone_in_them() {
        // A new charter's three empty rows count no one, so the field is left out.
        let empty = crate::workspace::empty_data(crate::workspace::tool("charter").unwrap());
        assert_eq!(team_size(&empty, &empty), None);
        // Ana, a row with only a role, and two blank rows (one of spaces): 2.
        let data = js(r#"{"team":[{"name":"Ana"},{"name":"","role":"Operator"},{"name":"","role":"","area":""},{"name":"  "}]}"#);
        assert_eq!(team_size(&data, &data), Some(2.0));
    }

    #[test]
    fn a_plan_counts_days_and_weighs_its_progress_by_them() {
        let data = js(r#"{"tasks":[
            {"task":"Charter","start":"2027-01-04","end":"2027-01-15","done":100},
            {"task":"Measure","start":"2027-01-18","end":"2027-02-05","done":40},
            {"task":"Analyze","start":"2027-02-08","end":"2027-02-19","done":null},
            {"task":"Backwards","start":"2027-03-10","end":"2027-03-01","done":50},
            {"task":"Undated","start":"","end":"","done":10}]}"#);
        let tasks = rows(&data, "tasks");
        // 4 to 15 January, both counted: 12 days; 18 January to 5 February: 14 + 5 = 19 days.
        assert_eq!(task_days(&tasks[0], &data), Some(12.0));
        assert_eq!(task_days(&tasks[1], &data), Some(19.0));
        assert_eq!(task_days(&tasks[3], &data), None);
        // Analyze, 8 to 19 February, 12 days, has no percent yet: it counts as 0% done, not as left
        // out. (12 · 100 + 19 · 40 + 12 · 0) / (12 + 19 + 12) = 1960 / 43.
        assert_eq!(plan_done(&data, &data), Some(1960.0 / 43.0));
        // 4 January to 19 February: 28 + 19 = 47 days; the backwards task does not count.
        assert_eq!(plan_span(&data, &data), Some(47.0));
        let none = js(r#"{"tasks":[{"task":"x","start":"","end":"","done":5}]}"#);
        assert_eq!(plan_done(&none, &none), None);
        assert_eq!(plan_span(&none, &none), None);
        // A percent past 100 counts as 100: (2 · 100) / 2.
        let over = js(r#"{"tasks":[{"start":"2027-01-01","end":"2027-01-02","done":150}]}"#);
        assert_eq!(plan_done(&over, &over), Some(100.0));
    }

    #[test]
    fn an_action_plan_counts_what_is_done() {
        let data = js(r#"{"actions":[
            {"action":"Fix the guard","status":"done"},
            {"action":"Train shift B","status":"doing"},
            {"action":"Order sensors","status":"done"},
            {"action":"Update the SOP","status":"open"},
            {"action":"","status":"done"}]}"#);
        // Four actions written down, two done: 50%.
        assert_eq!(actions_count(&data, &data), Some(4.0));
        assert_eq!(actions_done(&data, &data), Some(2.0));
        assert_eq!(actions_done_percent(&data, &data), Some(50.0));
        assert_eq!(actions_done_percent(&js("{}"), &js("{}")), None);
    }
}
