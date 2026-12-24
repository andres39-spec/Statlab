//! The storyboard report's words (P4): the headings and labels that tell a project with a
//! workspace phase by phase. Our own wording, in English and Spanish.

use super::Localized;

const fn l(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

/// The Report dialog's item that tells the project phase by phase.
pub const ITEM: Localized =
    l("Storyboard: the project phase by phase, with its tools", "Storyboard: el proyecto fase por fase, con sus herramientas");
/// The roadmap's heading.
pub const ROADMAP: Localized = l("Roadmap: {name}", "Hoja de ruta: {name}");
/// The summary table of the phases.
pub const PHASE: Localized = l("Phase", "Fase");
pub const STATUS: Localized = l("Status", "Estado");
pub const TOOLS: Localized = l("Tools", "Herramientas");
pub const ANALYSES: Localized = l("Analyses", "Análisis");
/// A phase's status.
pub const PASSED: Localized = l("Passed", "Aprobada");
pub const OPEN: Localized = l("Open", "Abierta");
pub const CURRENT: Localized = l("Open, the current phase", "Abierta, la fase actual");
pub const SIGNED_BY: Localized = l("signed off by {name}", "firmada por {name}");
/// A phase's heading: its place in the roadmap and its name.
pub const PHASE_HEADING: Localized = l("{number}. {name}", "{number}. {name}");
/// What the phase's tollgate approves.
pub const TOLLGATE: Localized = l("Tollgate: {text}", "Revisión de fase: {text}");
/// The checklist's table.
pub const CHECKLIST: Localized = l("Tollgate checklist", "Lista de la revisión de fase");
pub const DONE: Localized = l("Done", "Hecho");
pub const YES: Localized = l("Yes", "Sí");
pub const NO: Localized = l("No", "No");
/// The phase's notes.
pub const NOTES: Localized = l("Phase notes", "Notas de la fase");
/// A phase with nothing in it yet.
pub const NOTHING_YET: Localized = l("Nothing is recorded in this phase yet.", "Todavía no hay nada registrado en esta fase.");
/// A tool's kind and when it was last edited, under its title.
pub const EDITED: Localized = l("{kind} · last edited {date}", "{kind} · última edición: {date}");
/// The head of a tool's table of fields.
/// A number a field does not take (a rating of 11), as the storyboard writes it.
pub const INVALID: Localized = l("{value} (outside what this field takes)", "{value} (fuera de lo que admite este campo)");
pub const FIELD: Localized = l("Field", "Campo");
pub const VALUE: Localized = l("Value", "Valor");
/// Where the analyses and notes attached to no phase go.
pub const OUTSIDE: Localized = l("Outside the phases", "Fuera de las fases");
pub const OUTSIDE_TEXT: Localized =
    l("These analyses and notes are not attached to any phase.", "Estos análisis y notas no están asignados a ninguna fase.");
