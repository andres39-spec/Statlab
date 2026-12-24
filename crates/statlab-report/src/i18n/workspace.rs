//! The words of the project workspace (P4): its pane, the New workspace and Tollgate review dialogs,
//! the tool editor and the Output pane's phase picker. The roadmaps' and tools' own words live with
//! their definitions in statlab-data's `workspace`.
#![allow(non_upper_case_globals)]

use super::Localized;

const fn w(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

// ---- The pane ---------------------------------------------------------------------------------

pub const paneTitle: Localized = w("Project workspace", "Espacio de trabajo del proyecto");
pub const paneClose: Localized = w("Hide the workspace", "Ocultar el espacio de trabajo");
pub const panePhases: Localized = w("Phases of {roadmap}", "Fases de {roadmap}");
pub const phaseCurrent: Localized = w("current", "actual");
pub const phasePassed: Localized = w("passed", "aprobada");
pub const phaseOpen: Localized = w("open", "abierta");
pub const phaseStep: Localized = w("Phase {n} of {count}, {status}", "Fase {n} de {count}, {status}");
pub const tollgate: Localized = w("Tollgate: {output}", "Revisión de fase: {output}");
pub const reviewButton: Localized = w("Tollgate review…", "Revisión de fase…");
pub const passedBy: Localized = w("Passed on {date} by {name}.", "Aprobada el {date} por {name}.");
pub const passedOn: Localized = w("Passed on {date}.", "Aprobada el {date}.");
pub const passedPlain: Localized = w("This phase has passed its review.", "Esta fase aprobó su revisión.");
pub const allPassed: Localized =
    w("Every phase has passed its review: the project is done.", "Todas las fases aprobaron su revisión: el proyecto terminó.");
pub const tools: Localized = w("Tools", "Herramientas");
pub const noTools: Localized = w("No tools in this phase yet.", "Aún no hay herramientas en esta fase.");
pub const addTool: Localized = w("Tool to add", "Herramienta para agregar");
pub const add: Localized = w("Add", "Agregar");
pub const usualTools: Localized = w("Usual in this phase", "Habituales en esta fase");
pub const removeTool: Localized = w("Remove “{title}”", "Quitar “{title}”");
pub const removedTool: Localized = w("Removed “{title}”.", "Se quitó “{title}”.");
pub const analyses: Localized = w("Analyses", "Análisis");
pub const noAnalyses: Localized = w(
    "None attached yet. An analysis run while this phase is current is attached to it; the Output pane can attach any other.",
    "Aún no hay ninguno. Un análisis que se corre mientras esta fase es la actual queda en ella; el panel de resultados puede agregar cualquier otro.",
);
pub const showEntry: Localized = w("Show “{title}” in the output", "Mostrar “{title}” en los resultados");
pub const suggested: Localized = w("Suggested analyses", "Análisis sugeridos");
/// When a project is opened whose workspace could not be read
/// ([`statlab_data::workspace::WorkspaceLoss::lost`]): saving it would lose it.
pub const workspaceLost: Localized = w(
    "The project workspace in {name} could not be read and was left out. It may come from a newer version of StatLab: reload this page and open the file again before you save it.",
    "El espacio de trabajo del proyecto en {name} no se pudo leer y se omitió. Puede que venga de una versión más nueva de StatLab: recarga esta página y vuelve a abrir el archivo antes de guardarlo.",
);
/// When some of its tools could not be read ([`statlab_data::workspace::WorkspaceLoss::tools`]).
pub const toolsSkipped: Localized = w(
    "Some tools of the project workspace in {name} could not be read and were left out ({count}). They may come from a newer version of StatLab: reload this page and open the file again before you save it.",
    "Algunas herramientas del espacio de trabajo del proyecto en {name} no se pudieron leer y se omitieron ({count}). Puede que vengan de una versión más nueva de StatLab: recarga esta página y vuelve a abrir el archivo antes de guardarlo.",
);
pub const noWorkspace: Localized = w(
    "This project has no workspace yet. Choose Project › New workspace to pick a roadmap.",
    "Este proyecto aún no tiene espacio de trabajo. Elige Proyecto › Nuevo espacio de trabajo para escoger una hoja de ruta.",
);

// ---- New workspace ----------------------------------------------------------------------------

pub const newTitle: Localized = w("New workspace", "Nuevo espacio de trabajo");
pub const newIntro: Localized = w(
    "Choose the roadmap the project follows. Each phase ends in a tollgate review, and the tools and analyses you use are kept in the phase they serve, in the project file.",
    "Elige la hoja de ruta que sigue el proyecto. Cada fase termina en una revisión, y las herramientas y los análisis que uses quedan en la fase a la que sirven, dentro del archivo del proyecto.",
);
pub const newForTool: Localized = w(
    "Tools live in the phases of a workspace, so choose a roadmap first; then “{tool}” opens in its first phase.",
    "Las herramientas viven en las fases de un espacio de trabajo, así que primero elige una hoja de ruta; luego “{tool}” se abre en su primera fase.",
);
pub const roadmap: Localized = w("Roadmap", "Hoja de ruta");
pub const roadmapPhases: Localized = w("Phases: {phases}.", "Fases: {phases}.");
pub const create: Localized = w("Create", "Crear");
pub const replaceWarning: Localized = w(
    "This project already has a {roadmap} workspace with {tools}. The new one replaces it, with its tools and reviews; the analyses in the Output pane stay.",
    "Este proyecto ya tiene un espacio de trabajo {roadmap} con {tools}. El nuevo lo reemplaza, con sus herramientas y revisiones; los análisis del panel de resultados se quedan.",
);
pub const toolCountOne: Localized = w("1 tool", "1 herramienta");
pub const toolCountMany: Localized = w("{count} tools", "{count} herramientas");
pub const replace: Localized = w("Replace it", "Reemplazarlo");

// ---- The tool editor --------------------------------------------------------------------------

pub const toolName: Localized = w("Title", "Título");
pub const toolNameHint: Localized = w(
    "How the workspace and the reports name this {tool}.",
    "Cómo nombran el espacio de trabajo y los reportes esta herramienta ({tool}).",
);
pub const addRow: Localized = w("Add row", "Agregar fila");
pub const rowNumber: Localized = w("Row", "Fila");
pub const rowActions: Localized = w("Move or remove", "Mover o quitar");
pub const cell: Localized = w("{column}, row {n}", "{column}, fila {n}");
pub const moveUp: Localized = w("Move row {n} up", "Subir la fila {n}");
pub const moveDown: Localized = w("Move row {n} down", "Bajar la fila {n}");
pub const removeRow: Localized = w("Remove row {n}", "Quitar la fila {n}");
pub const noRows: Localized = w("No rows yet.", "Aún no hay filas.");
pub const notNumber: Localized = w("Type a number, or leave it blank.", "Escribe un número o déjalo vacío.");
/// Under a number a field does not take ([`statlab_data::workspace::FieldDef::is_invalid`]): its
/// hint says which numbers it takes.
pub const outOfRange: Localized = w(
    "This number is outside what the field takes (see its hint), so it is left out of what the tool works out.",
    "Este número está fuera de lo que admite el campo (ve su ayuda), así que no se toma en cuenta en lo que calcula la herramienta.",
);
/// Above a tool whose data holds such numbers: {count} of them.
pub const invalidCount: Localized = w(
    "{count} numbers here are outside what their fields take and are left out of the results.",
    "{count} números aquí están fuera de lo que admiten sus campos y no se toman en cuenta en los resultados.",
);
pub const choose: Localized = w("Choose…", "Elige…");
pub const computedNone: Localized = w("—", "—");
pub const totals: Localized = w("Totals of {table}", "Totales de {table}");
pub const drawing: Localized = w("Drawing", "Dibujo");
pub const done: Localized = w("Done", "Listo");
pub const savedNote: Localized =
    w("Changes are kept as you type, with the project.", "Los cambios se guardan mientras escribes, con el proyecto.");

// ---- Tollgate review --------------------------------------------------------------------------

pub const reviewTitle: Localized = w("Tollgate review: {phase}", "Revisión de fase: {phase}");
pub const reviewApproves: Localized = w("The review approves: {output}.", "La revisión aprueba: {output}.");
pub const checklist: Localized = w("Before the phase passes", "Antes de aprobar la fase");
pub const notes: Localized = w("Notes", "Notas");
pub const notesHint: Localized =
    w("What was decided, what is still open and who agreed.", "Qué se decidió, qué sigue pendiente y quién estuvo de acuerdo.");
pub const reviewer: Localized = w("Reviewer", "Revisor");
pub const reviewDate: Localized = w("Date", "Fecha");
pub const unticked: Localized =
    w("{count} of {total} questions are not ticked yet.", "{count} de {total} preguntas aún no están marcadas.");
pub const save: Localized = w("Save", "Guardar");
pub const pass: Localized = w("Pass the phase", "Aprobar la fase");
pub const reopen: Localized = w("Reopen the phase", "Reabrir la fase");
pub const cancel: Localized = w("Cancel", "Cancelar");

// ---- The Output pane --------------------------------------------------------------------------

pub const entryPhase: Localized = w("Phase", "Fase");
pub const entryPhaseFor: Localized = w("Phase of “{title}”", "Fase de “{title}”");
pub const noPhase: Localized = w("No phase", "Sin fase");
