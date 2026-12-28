//! The words of selecting points in graphs (P10): the toggle on a graph, its points as a screen
//! reader hears them, and the panel with what can be done with the rows selected.
#![allow(non_upper_case_globals)]

use super::Localized;

const fn w(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

// ---- On a graph -------------------------------------------------------------------------------

pub const selectPoints: Localized = w("Select points", "Seleccionar puntos");
pub const selectPointsTitle: Localized = w(
    "Click or drag over points to mark their rows in every graph and in the worksheet",
    "Haz clic o arrastra sobre los puntos para marcar sus filas en todas las gráficas y en la hoja de trabajo",
);
/// The list of a graph's points, for screen readers.
pub const pointsOf: Localized = w("Points of {title}", "Puntos de {title}");
pub const howTo: Localized = w(
    "Click a point or drag a box around several; Shift adds to the selection. From the keyboard, the arrow keys go from point to point, Space selects or releases one, Shift with an arrow selects on the way, Ctrl+A selects them all and Escape clears.",
    "Haz clic en un punto o arrastra un recuadro alrededor de varios; con Mayús se suman a la selección. Con el teclado, las flechas van de punto en punto, la barra espaciadora selecciona o suelta uno, Mayús con una flecha selecciona al pasar, Ctrl+A los selecciona todos y Escape los suelta.",
);
pub const pointRow: Localized = w("Row {row}: {values}", "Fila {row}: {values}");
pub const pointRows: Localized = w("Rows {rows}", "Filas {rows}");
pub const pointsHere: Localized = w("{count} points here, rows {rows}", "{count} puntos aquí, filas {rows}");
pub const pointNoRow: Localized = w("A point with no row in the worksheet", "Un punto sin fila en la hoja de trabajo");
pub const andMore: Localized = w("{rows} and {count} more", "{rows} y {count} más");
pub const rowRange: Localized = w("{first} to {last}", "{first} a {last}");
pub const notCurrent: Localized = w(
    "The worksheet has changed since this result was computed, so its points no longer match the rows. Update the result, then select its points.",
    "La hoja de trabajo cambió desde que se calculó este resultado, así que sus puntos ya no corresponden a las filas. Actualiza el resultado y luego selecciona sus puntos.",
);
pub const noRows: Localized = w(
    "StatLab cannot tell which rows of the worksheet these points come from, so they cannot be selected.",
    "StatLab no puede saber de qué filas de la hoja de trabajo vienen estos puntos, así que no se pueden seleccionar.",
);

// ---- The panel --------------------------------------------------------------------------------

pub const panelTitle: Localized = w("Rows selected in the graphs", "Filas seleccionadas en las gráficas");
pub const selectedOne: Localized = w(
    "1 row selected; it is marked in the worksheet and in every graph of it.",
    "1 fila seleccionada; está marcada en la hoja de trabajo y en todas sus gráficas.",
);
pub const selectedMany: Localized = w(
    "{count} rows selected; they are marked in the worksheet and in every graph of them.",
    "{count} filas seleccionadas; están marcadas en la hoja de trabajo y en todas sus gráficas.",
);
pub const goneChanged: Localized = w(
    "The selection of {count} was cleared: the data its graph was drawn from changed, so its rows may no longer be the same ones.",
    "Se quitó la selección de {count}: cambiaron los datos con los que se dibujó su gráfica, así que sus filas quizá ya no sean las mismas.",
);
pub const rowsOne: Localized = w("1 row", "1 fila");
pub const rowsMany: Localized = w("{count} rows", "{count} filas");
pub const markIn: Localized = w("Mark them in", "Marcarlas en");
pub const newColumn: Localized = w("A new column", "Una columna nueva");
pub const columnName: Localized = w("Its name", "Su nombre");
pub const defaultName: Localized = w("Selected", "Seleccionada");
pub const mark: Localized = w("Mark", "Marcar");
pub const marked: Localized = w(
    "{rows} marked with 1 in {column}; the others have 0. {undo} takes it back.",
    "{rows} con 1 en {column}; las demás tienen 0. {undo} lo deshace.",
);
pub const markedToo: Localized = w(
    "{rows} marked with 1 in {column}, beside the ones it had. {undo} takes it back.",
    "{rows} con 1 en {column}, junto a las que ya tenía. {undo} lo deshace.",
);
pub const showOnly: Localized = w("Keep only these rows", "Conservar solo estas filas");
pub const showOnlyTitle: Localized = w(
    "Take every other row out of the worksheet, as Data › Subset worksheet does; {undo} brings them back",
    "Quita de la hoja de trabajo todas las demás filas, como Datos › Subconjunto de la hoja; {undo} las recupera",
);
pub const kept: Localized = w(
    "The worksheet now holds only {rows}. {undo} brings the others back.",
    "La hoja de trabajo ahora tiene solo {rows}. {undo} recupera las demás.",
);
pub const clear: Localized = w("Clear the selection", "Quitar la selección");
pub const columnsShown: Localized = w("Columns to list", "Columnas que se muestran");
pub const row: Localized = w("Row", "Fila");
pub const goToRow: Localized = w("Show row {row} in the worksheet", "Mostrar la fila {row} en la hoja de trabajo");
pub const moreRows: Localized = w("and {count} more", "y {count} más");
/// A row's number in the worksheet, for screen readers.
pub const rowSelected: Localized = w("{row}, selected in a graph", "{row}, seleccionada en una gráfica");

// ---- The bar between the panes ------------------------------------------------------------------

pub const splitter: Localized = w("Height of the Output pane", "Altura del panel de Resultados");
pub const splitterTitle: Localized = w(
    "Drag to share the height between the results and the worksheet; double-click to put it back",
    "Arrastra para repartir la altura entre los resultados y la hoja de trabajo; doble clic para volver a la de siempre",
);
pub const splitterValue: Localized = w("{share}% of the height", "{share}% de la altura");

// ---- What a dialog needs --------------------------------------------------------------------------

pub const required: Localized = w("(required)", "(obligatorio)");
pub const requiredWaits: Localized = w(
    "Something is missing: fill in the required fields and see the notes under the others",
    "Falta algo: llena los campos obligatorios y mira las notas bajo los demás",
);
