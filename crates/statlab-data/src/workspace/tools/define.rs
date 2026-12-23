//! The workspace's Define tools: what the project is for, who it serves and how it is planned.

use super::super::{Words, num, rows};
use super::{FieldKind, Section, TableDef, ToolDef, field, hinted};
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

fn team_size(data: &Js, _: &Js) -> Option<f64> {
    Some(rows(data, "team").len() as f64)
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
];
