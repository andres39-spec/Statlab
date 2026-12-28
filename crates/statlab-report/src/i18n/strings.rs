//! Interface text outside the menus: v1's `ui` (`src/i18n/strings.ts`), key for key, with its
//! names, so the two read side by side. Menu labels live next to the menus.
#![allow(non_upper_case_globals)]

use super::Localized;

pub const appName: Localized = Localized { en: "StatLab", es: "StatLab" };
pub const appEdition: Localized = Localized { en: "SPC", es: "SPC" };
pub const mainMenu: Localized = Localized { en: "Main menu", es: "Menú principal" };
pub const language: Localized = Localized { en: "Language", es: "Idioma" };
pub const phaseComing: Localized = Localized { en: "coming in phase {phase}", es: "llega en la fase {phase}" };
pub const laterBadge: Localized = Localized { en: "Later", es: "Después" };
pub const laterComing: Localized = Localized { en: "coming in a later release", es: "llega en una versión posterior" };
pub const output: Localized = Localized { en: "Output", es: "Resultados" };
pub const outputEmpty: Localized = Localized {
    en: "Choose an analysis from the Stat or Graph menu. Its results will appear here. New to StatLab? Open Help › How to use StatLab.",
    es: "Elige un análisis en el menú Estadísticas o Gráfica. Sus resultados aparecerán aquí. ¿Es tu primera vez? Abre Ayuda › Cómo usar StatLab.",
};
pub const guideTitle: Localized = Localized { en: "How to use StatLab", es: "Cómo usar StatLab" };
pub const guideContents: Localized = Localized { en: "Contents", es: "Contenido" };
pub const clearOutput: Localized = Localized { en: "Clear", es: "Limpiar" };
pub const clearOutputTitle: Localized = Localized { en: "Remove everything from the output", es: "Quitar todo de los resultados" };
pub const followData: Localized = Localized { en: "Auto-update", es: "Autoactualizar" };
pub const followDataTitle: Localized = Localized {
    en: "Run results again by themselves when their data change",
    es: "Vuelve a calcular los resultados solos cuando cambian sus datos",
};
pub const addNote: Localized = Localized { en: "Add note", es: "Agregar nota" };
pub const addNoteTitle: Localized = Localized {
    en: "Write a note in the output, for yourself or a coworker",
    es: "Escribe una nota en los resultados, para ti o para un compañero",
};
pub const note: Localized = Localized { en: "Note", es: "Nota" };
pub const noteLabel: Localized = Localized { en: "Note text", es: "Texto de la nota" };
pub const notePlaceholder: Localized = Localized {
    en: "What you checked, decided or want a coworker to look at…",
    es: "Lo que revisaste, decidiste o quieres que un compañero revise…",
};
pub const noteSave: Localized = Localized { en: "Save note", es: "Guardar nota" };
pub const noteCancel: Localized = Localized { en: "Cancel", es: "Cancelar" };
pub const noteEdit: Localized = Localized { en: "Edit", es: "Editar" };
pub const noteEdited: Localized = Localized { en: "edited", es: "editada" };
pub const noteHint: Localized = Localized { en: "{keys} saves the note.", es: "{keys} guarda la nota." };
pub const removeEntry: Localized = Localized { en: "Remove “{title}” from the output", es: "Quitar “{title}” de los resultados" };
pub const removedOne: Localized = Localized { en: "Removed 1 item from the output.", es: "Se quitó 1 elemento de los resultados." };
pub const removedMany: Localized =
    Localized { en: "Removed {count} items from the output.", es: "Se quitaron {count} elementos de los resultados." };
pub const undoRemove: Localized = Localized { en: "Undo", es: "Deshacer" };
pub const dismiss: Localized = Localized { en: "Dismiss", es: "Descartar" };
pub const entryBy: Localized = Localized { en: "by {name}", es: "por {name}" };
pub const entryUpdated: Localized = Localized { en: "updated {when}", es: "actualizado {when}" };
pub const notBuilt: Localized = Localized { en: "This tool is not built yet.", es: "Esta herramienta aún no está lista." };
pub const plannedFor: Localized = Localized { en: "It is planned for phase {phase}.", es: "Está prevista para la fase {phase}." };
pub const plannedLater: Localized =
    Localized { en: "It is planned for a later release.", es: "Está prevista para una versión posterior." };
pub const worksheet: Localized = Localized { en: "Worksheet", es: "Hoja de trabajo" };
pub const worksheetHint: Localized = Localized {
    en: "Type or paste data from Excel. Enter moves down; Tab moves right while typing; {undo} undoes.",
    es: "Escribe o pega datos desde Excel. Enter baja; Tab va a la derecha al escribir; {undo} deshace.",
};
pub const convertedToText: Localized = Localized {
    en: "{column} now holds text, so it became a text column. {undo} undoes this.",
    es: "{column} ahora contiene texto, así que pasó a ser una columna de texto. {undo} lo deshace.",
};
pub const duplicateName: Localized =
    Localized { en: "Another column is already named “{name}”.", es: "Ya hay otra columna llamada “{name}”." };
pub const row: Localized = Localized { en: "Row", es: "Fila" };
pub const columnNames: Localized = Localized { en: "Column names", es: "Nombres de columna" };
pub const columnNameOf: Localized = Localized { en: "Name of {column}", es: "Nombre de {column}" };
pub const untitled: Localized = Localized { en: "Untitled", es: "Sin título" };
pub const unsavedChanges: Localized = Localized { en: "unsaved changes", es: "cambios sin guardar" };
pub const fileKindProject: Localized = Localized { en: "StatLab project", es: "Proyecto de StatLab" };
pub const fileKindRecipe: Localized = Localized { en: "StatLab recipe or AI project", es: "Receta de StatLab o proyecto de IA" };
pub const fileKindData: Localized = Localized { en: "Data files (CSV, TXT, Excel)", es: "Archivos de datos (CSV, TXT, Excel)" };
pub const fileKindCsv: Localized = Localized { en: "CSV file", es: "Archivo CSV" };
pub const fileKindXlsx: Localized = Localized { en: "Excel workbook", es: "Libro de Excel" };
pub const dropHint: Localized = Localized { en: "Drop the file to open or import it", es: "Suelta el archivo para abrirlo o importarlo" };
pub const logNewTitle: Localized = Localized { en: "New project", es: "Proyecto nuevo" };
pub const logNew: Localized = Localized {
    en: "Started a new project with an empty worksheet. {undo} brings back the previous worksheet.",
    es: "Se empezó un proyecto nuevo con una hoja de trabajo vacía. {undo} recupera la hoja anterior.",
};
pub const logOpenTitle: Localized = Localized { en: "Open project", es: "Abrir proyecto" };
pub const logOpened: Localized = Localized {
    en: "Opened {name}: {columns} columns, {rows} rows and {results} items of output.",
    es: "Se abrió {name}: {columns} columnas, {rows} filas y {results} elementos de resultados.",
};
pub const logOpenedBy: Localized = Localized {
    en: "Opened {name}, last saved by {by} on {when}: {columns} columns, {rows} rows and {results} items of output.",
    es: "Se abrió {name}, guardado por última vez por {by} el {when}: {columns} columnas, {rows} filas y {results} elementos de resultados.",
};
pub const logSkipped: Localized = Localized {
    en: "{count} items of output in {name} could not be read and were left out. They may come from a newer version of StatLab: reload this page and open the file again.",
    es: "{count} elementos de resultados de {name} no se pudieron leer y se omitieron. Puede que vengan de una versión más nueva de StatLab: recarga esta página y vuelve a abrir el archivo.",
};
pub const logCopyTitle: Localized = Localized { en: "Download a copy to share", es: "Descargar una copia para compartir" };
pub const logCopied: Localized = Localized {
    en: "Downloaded {name}, with the worksheet, the output and the project details. Send it to a coworker: they open it with File › Open project, add to it, save it and send it back.",
    es: "Se descargó {name}, con la hoja de trabajo, los resultados y los datos del proyecto. Envíalo a un compañero: lo abre con Archivo › Abrir proyecto, agrega lo suyo, lo guarda y te lo devuelve.",
};
pub const logSaveTitle: Localized = Localized { en: "Save project", es: "Guardar proyecto" };
pub const logSaved: Localized = Localized { en: "Saved {name}.", es: "Se guardó {name}." };
pub const logSavedDownload: Localized = Localized {
    en: "Saved {name} to your downloads folder. This browser cannot save over a file, so each save downloads a new copy.",
    es: "Se guardó {name} en tu carpeta de descargas. Este navegador no puede guardar sobre un archivo, así que cada vez descarga una copia nueva.",
};
pub const logImportTitle: Localized = Localized { en: "Import data", es: "Importar datos" };
pub const logImported: Localized =
    Localized { en: "Imported {name}: {columns} columns, {rows} rows.", es: "Se importó {name}: {columns} columnas, {rows} filas." };
pub const logExportTitle: Localized = Localized { en: "Export data", es: "Exportar datos" };
pub const logExported: Localized = Localized { en: "Exported {name}.", es: "Se exportó {name}." };
pub const logExportedDownload: Localized =
    Localized { en: "Exported {name} to your downloads folder.", es: "Se exportó {name} a tu carpeta de descargas." };
pub const errorNotProject: Localized =
    Localized { en: "{name} is not a StatLab project file.", es: "{name} no es un archivo de proyecto de StatLab." };
pub const errorNewerProject: Localized = Localized {
    en: "{name} was saved by a newer version of StatLab. Reload this page to get the latest version, then open it again.",
    es: "{name} se guardó con una versión más nueva de StatLab. Recarga esta página para obtener la última versión y vuelve a abrirlo.",
};
pub const unsavedTitle: Localized = Localized { en: "Save your changes?", es: "¿Guardar los cambios?" };
pub const unsavedOpen: Localized = Localized {
    en: "Opening a project replaces the worksheet, the output and the project details. Save the work in {name} first?",
    es: "Abrir un proyecto reemplaza la hoja de trabajo, los resultados y los datos del proyecto. ¿Guardar antes el trabajo de {name}?",
};
pub const unsavedNew: Localized = Localized {
    en: "A new project starts with an empty worksheet and output. Save the work in {name} first?",
    es: "Un proyecto nuevo empieza con la hoja de trabajo y los resultados vacíos. ¿Guardar antes el trabajo de {name}?",
};
pub const unsavedSave: Localized = Localized { en: "Save", es: "Guardar" };
pub const unsavedDiscard: Localized = Localized { en: "Don’t save", es: "No guardar" };
pub const unsavedCancel: Localized = Localized { en: "Cancel", es: "Cancelar" };
pub const detailsTitle: Localized = Localized { en: "Project details", es: "Datos del proyecto" };
pub const detailsProjectTitle: Localized = Localized { en: "Project title", es: "Título del proyecto" };
pub const detailsProjectTitleHint: Localized = Localized {
    en: "Heads the report, such as “Line 3 bore diameter study”.",
    es: "Encabeza el informe, por ejemplo “Estudio del diámetro de barreno de la línea 3”.",
};
pub const detailsDescription: Localized = Localized { en: "Description", es: "Descripción" };
pub const detailsDescriptionHint: Localized = Localized {
    en: "The problem, the goal or anything a coworker should know first.",
    es: "El problema, la meta o lo que un compañero deba saber primero.",
};
pub const detailsAuthor: Localized = Localized { en: "Your name", es: "Tu nombre" };
pub const detailsAuthorHint: Localized = Localized {
    en: "Signs the results and notes you add and the projects you save, so coworkers can tell who did what. Kept in this browser.",
    es: "Firma los resultados y notas que agregas y los proyectos que guardas, para que tus compañeros sepan quién hizo qué. Se guarda en este navegador.",
};
pub const detailsSave: Localized = Localized { en: "Save details", es: "Guardar datos" };
pub const detailsCancel: Localized = Localized { en: "Cancel", es: "Cancelar" };
pub const logDetailsTitle: Localized = Localized { en: "Project details", es: "Datos del proyecto" };
pub const logDetails: Localized = Localized { en: "Updated the project details.", es: "Se actualizaron los datos del proyecto." };
pub const errorDamagedProject: Localized =
    Localized { en: "{name} is damaged and could not be opened.", es: "{name} está dañado y no se pudo abrir." };
pub const errorRead: Localized = Localized { en: "Could not read {name}.", es: "No se pudo leer {name}." };
pub const errorSave: Localized = Localized {
    en: "Could not save {name}. Check that the folder can be written to.",
    es: "No se pudo guardar {name}. Revisa que se pueda escribir en la carpeta.",
};
pub const errorUnsupported: Localized = Localized {
    en: "{name} is not a file StatLab can open. Use a StatLab project, or a CSV, TSV, TXT or Excel (.xlsx) file.",
    es: "{name} no es un archivo que StatLab pueda abrir. Usa un proyecto de StatLab o un archivo CSV, TSV, TXT o Excel (.xlsx).",
};
pub const errorLegacyXls: Localized = Localized {
    en: "{name} is an old Excel file (.xls). Open it in Excel, save it as .xlsx, and import that.",
    es: "{name} es un archivo antiguo de Excel (.xls). Ábrelo en Excel, guárdalo como .xlsx e importa ese.",
};
pub const errorEmptyExport: Localized = Localized {
    en: "The worksheet is empty, so there is nothing to export.",
    es: "La hoja de trabajo está vacía; no hay nada que exportar.",
};
pub const importTitle: Localized = Localized { en: "Import data", es: "Importar datos" };
pub const importSheet: Localized = Localized { en: "Sheet", es: "Hoja" };
pub const importDelimiter: Localized = Localized { en: "Delimiter", es: "Delimitador" };
pub const delimiterComma: Localized = Localized { en: "Comma (,)", es: "Coma (,)" };
pub const delimiterSemicolon: Localized = Localized { en: "Semicolon (;)", es: "Punto y coma (;)" };
pub const delimiterTab: Localized = Localized { en: "Tab", es: "Tabulador" };
pub const delimiterPipe: Localized = Localized { en: "Vertical bar (|)", es: "Barra vertical (|)" };
pub const importDecimal: Localized = Localized { en: "Decimal separator", es: "Separador decimal" };
pub const importDecimalGuess: Localized = Localized {
    en: "No number in this file shows whether it uses a decimal point or a decimal comma (each, like 1,234, has three digits after its separator), so the choice below follows this computer's language. Check the preview: a wrong choice reads every such number a thousand times too large or too small.",
    es: "Ningún número de este archivo muestra si usa punto o coma decimal (cada uno, como 1,234, tiene tres dígitos después del separador), así que la opción de abajo sigue el idioma de esta computadora. Revisa la vista previa: una opción equivocada lee cada uno de esos números mil veces más grande o más pequeño.",
};
pub const decimalPoint: Localized = Localized { en: "Point (1.5)", es: "Punto (1.5)" };
pub const decimalComma: Localized = Localized { en: "Comma (1,5)", es: "Coma (1,5)" };
pub const importDates: Localized = Localized { en: "Dates", es: "Fechas" };
pub const dateDmy: Localized = Localized { en: "Day/month/year", es: "Día/mes/año" };
pub const dateMdy: Localized = Localized { en: "Month/day/year", es: "Mes/día/año" };
pub const dateYmd: Localized = Localized { en: "Year-month-day", es: "Año-mes-día" };
pub const importHeader: Localized = Localized { en: "First row has column names", es: "La primera fila tiene los nombres de columna" };
pub const importWhere: Localized = Localized { en: "Put the data", es: "Dónde poner los datos" };
pub const importReplace: Localized = Localized { en: "Replace the worksheet", es: "Reemplazar la hoja de trabajo" };
pub const importAppend: Localized = Localized { en: "Add after the current columns", es: "Agregar después de las columnas actuales" };
pub const importPreview: Localized =
    Localized { en: "Preview of the first {count} rows", es: "Vista previa de las primeras {count} filas" };
pub const importSummary: Localized = Localized { en: "{rows} rows × {columns} columns", es: "{rows} filas × {columns} columnas" };
pub const importEmpty: Localized = Localized { en: "This file has no data to import.", es: "Este archivo no tiene datos para importar." };
pub const importButton: Localized = Localized { en: "Import", es: "Importar" };
pub const cancel: Localized = Localized { en: "Cancel", es: "Cancelar" };
pub const close: Localized = Localized { en: "Close", es: "Cerrar" };
pub const ok: Localized = Localized { en: "OK", es: "Aceptar" };
pub const worksheetEmpty: Localized = Localized { en: "The worksheet has no data yet.", es: "La hoja de trabajo todavía no tiene datos." };
pub const fieldColumn: Localized = Localized { en: "Column", es: "Columna" };
pub const fieldColumns: Localized = Localized { en: "Columns", es: "Columnas" };
pub const severalHint: Localized =
    Localized { en: "Hold Ctrl (⌘ on a Mac) or Shift to choose several.", es: "Mantén Ctrl (⌘ en Mac) o Shift para elegir varias." };
pub const newColumn: Localized = Localized { en: "New column ({label})", es: "Columna nueva ({label})" };
pub const storeIn: Localized = Localized { en: "Store the result in", es: "Guardar el resultado en" };
pub const newColumnName: Localized = Localized { en: "Name of the new column (optional)", es: "Nombre de la columna nueva (opcional)" };
pub const none: Localized = Localized { en: "(none)", es: "(ninguna)" };
pub const ascending: Localized = Localized { en: "Ascending", es: "Ascendente" };
pub const descending: Localized = Localized { en: "Descending", es: "Descendente" };
pub const order: Localized = Localized { en: "Order", es: "Orden" };
pub const sortColumns: Localized = Localized { en: "Columns to sort", es: "Columnas a ordenar" };
pub const sortBy: Localized = Localized { en: "Sort by", es: "Ordenar por" };
pub const sortThenBy: Localized = Localized { en: "Then by", es: "Luego por" };
pub const logSorted: Localized = Localized { en: "Sorted {count} columns by {keys}.", es: "Se ordenaron {count} columnas por {keys}." };
pub const logSortedOne: Localized = Localized { en: "Sorted 1 column by {keys}.", es: "Se ordenó 1 columna por {keys}." };
pub const subsetAction: Localized = Localized { en: "What to do", es: "Qué hacer" };
pub const keepRows: Localized = Localized { en: "Keep these rows, delete the rest", es: "Conservar estas filas y eliminar el resto" };
pub const deleteTheseRows: Localized = Localized { en: "Delete these rows", es: "Eliminar estas filas" };
pub const subsetBy: Localized = Localized { en: "Choose rows by", es: "Elegir filas por" };
pub const byCondition: Localized = Localized { en: "A condition", es: "Una condición" };
pub const byRowNumbers: Localized = Localized { en: "Row numbers", es: "Números de fila" };
pub const condition: Localized = Localized { en: "Condition", es: "Condición" };
pub const conditionHint: Localized = Localized {
    en: "A formula that is true for the rows you mean. For example: 'Diameter' > 10.5 AND Line = \"A\"",
    es: "Una fórmula que sea verdadera para las filas que quieres. Por ejemplo: 'Diámetro' > 10.5 AND Línea = \"A\"",
};
pub const rowNumbers: Localized = Localized { en: "Rows", es: "Filas" };
pub const rowNumbersHint: Localized = Localized { en: "For example: 1:10, 15, 20:25", es: "Por ejemplo: 1:10, 15, 20:25" };
pub const badRowNumbers: Localized = Localized { en: "Write row numbers like 1:10, 15.", es: "Escribe números de fila como 1:10, 15." };
pub const conditionNotLogical: Localized = Localized {
    en: "The condition must be true or false for each row, for example a comparison such as C1 > 5.",
    es: "La condición debe ser verdadera o falsa en cada fila, por ejemplo una comparación como C1 > 5.",
};
pub const subsetPreview: Localized = Localized { en: "Keeps {kept} of {total} rows.", es: "Conserva {kept} de {total} filas." };
pub const logSubset: Localized = Localized { en: "Kept {kept} of {total} rows.", es: "Se conservaron {kept} de {total} filas." };
pub const stackColumns: Localized = Localized { en: "Columns to stack", es: "Columnas a apilar" };
pub const stackedName: Localized = Localized { en: "Name of the stacked column", es: "Nombre de la columna apilada" };
pub const stackedDefault: Localized = Localized { en: "Stacked", es: "Apilada" };
pub const keepSources: Localized =
    Localized { en: "Also store which column each value came from", es: "Guardar también de qué columna viene cada valor" };
pub const sourcesName: Localized = Localized { en: "Name of that column", es: "Nombre de esa columna" };
pub const sourcesDefault: Localized = Localized { en: "Source", es: "Origen" };
pub const logStacked: Localized =
    Localized { en: "Stacked {count} columns into {target}.", es: "Se apilaron {count} columnas en {target}." };
pub const logStackedOne: Localized = Localized { en: "Stacked 1 column into {target}.", es: "Se apiló 1 columna en {target}." };
pub const unstackValues: Localized = Localized { en: "Column to unstack", es: "Columna a desapilar" };
pub const unstackBy: Localized = Localized { en: "Groups (subscripts)", es: "Grupos (subíndices)" };
pub const unstackHint: Localized =
    Localized { en: "Each value in this column becomes a new column.", es: "Cada valor de esta columna se vuelve una columna nueva." };
pub const logUnstacked: Localized =
    Localized { en: "Unstacked {source} into {count} columns.", es: "Se desapiló {source} en {count} columnas." };
pub const logUnstackedOne: Localized = Localized { en: "Unstacked {source} into 1 column.", es: "Se desapiló {source} en 1 columna." };
pub const recodeFrom: Localized = Localized { en: "Current value", es: "Valor actual" };
pub const recodeTo: Localized = Localized { en: "New value", es: "Valor nuevo" };
pub const recodeRule: Localized = Localized { en: "Rule {number}", es: "Regla {number}" };
pub const recodeHint: Localized = Localized {
    en: "A value, a range such as 1:5, or * for missing. Values no rule matches stay as they are.",
    es: "Un valor, un rango como 1:5, o * para faltante. Los valores sin regla se quedan como están.",
};
pub const addRule: Localized = Localized { en: "Add a rule", es: "Agregar regla" };
pub const resultWhere: Localized = Localized { en: "Put the result", es: "Dónde poner el resultado" };
pub const inNewColumn: Localized = Localized { en: "In a new column", es: "En una columna nueva" };
pub const replaceOriginal: Localized = Localized { en: "Replace the original column", es: "Reemplazar la columna original" };
pub const codedSuffix: Localized = Localized { en: "coded", es: "recod" };
pub const logRecoded: Localized = Localized { en: "Recoded {source} into {target}.", es: "Se recodificó {source} en {target}." };
pub const changeTo: Localized = Localized { en: "Change to", es: "Cambiar a" };
pub const typeNumeric: Localized = Localized { en: "Numbers", es: "Números" };
pub const typeText: Localized = Localized { en: "Text", es: "Texto" };
pub const typeDate: Localized = Localized { en: "Dates and times", es: "Fechas y horas" };
pub const currentType: Localized = Localized { en: "Now holds: {type}", es: "Ahora contiene: {type}" };
pub const changeTypeHint: Localized = Localized {
    en: "Dates become day numbers as in Excel (46358.5 is 2 Dec 2026 at 12:00), and back.",
    es: "Las fechas se vuelven números de día como en Excel (46358.5 es el 2 dic 2026 a las 12:00), y al revés.",
};
pub const logChangedType: Localized = Localized { en: "Changed {column} to {type}.", es: "Se cambió {column} a {type}." };
pub const logChangedTypeFailed: Localized = Localized {
    en: "Changed {column} to {type}. {failed} values could not be read and are now missing.",
    es: "Se cambió {column} a {type}. {failed} valores no se pudieron leer y ahora faltan.",
};
pub const logChangedTypeFailedOne: Localized = Localized {
    en: "Changed {column} to {type}. 1 value could not be read and is now missing.",
    es: "Se cambió {column} a {type}. 1 valor no se pudo leer y ahora falta.",
};
pub const extractPart: Localized = Localized { en: "Extract", es: "Extraer" };
pub const noDateColumns: Localized = Localized { en: "No column holds dates.", es: "Ninguna columna contiene fechas." };
pub const partYear: Localized = Localized { en: "Year", es: "Año" };
pub const partQuarter: Localized = Localized { en: "Quarter", es: "Trimestre" };
pub const partMonth: Localized = Localized { en: "Month", es: "Mes" };
pub const partDay: Localized = Localized { en: "Day of the month", es: "Día del mes" };
pub const partWeekday: Localized = Localized { en: "Day of the week (Monday = 1)", es: "Día de la semana (lunes = 1)" };
pub const partWeek: Localized = Localized { en: "Week of the year (ISO)", es: "Semana del año (ISO)" };
pub const partHour: Localized = Localized { en: "Hour", es: "Hora" };
pub const partMinute: Localized = Localized { en: "Minute", es: "Minuto" };
pub const partSecond: Localized = Localized { en: "Second", es: "Segundo" };
pub const partDate: Localized = Localized { en: "Date without the time", es: "Fecha sin la hora" };
pub const partNames: Localized = Localized {
    en: "year,quarter,month,day,weekday,week,hour,minute,second,date",
    es: "año,trimestre,mes,día,díasem,semana,hora,minuto,segundo,fecha",
};
pub const logExtracted: Localized =
    Localized { en: "Extracted {part} from {source} into {target}.", es: "Se extrajo {part} de {source} en {target}." };
pub const formula: Localized = Localized { en: "Formula", es: "Fórmula" };
pub const formulaHint: Localized = Localized {
    en: "Decimals use a point (2.5). Separate a function's values with , or ;. See Help › How to use StatLab › Formula reference.",
    es: "Los decimales llevan punto (2.5). Separa los valores de una función con , o ;. Consulta Ayuda › Cómo usar StatLab › Referencia de fórmulas.",
};
pub const insertColumn: Localized = Localized { en: "Insert a column", es: "Insertar una columna" };
pub const insertFunction: Localized = Localized { en: "Insert a function", es: "Insertar una función" };
pub const insert: Localized = Localized { en: "Insert", es: "Insertar" };
pub const preview: Localized = Localized { en: "Preview", es: "Vista previa" };
pub const previewValues: Localized = Localized { en: "{type}, {count} values: {sample}", es: "{type}, {count} valores: {sample}" };
pub const previewValue: Localized = Localized { en: "{type}, a single value: {sample}", es: "{type}, un solo valor: {sample}" };
pub const previewAt: Localized = Localized { en: "{message} (at character {position})", es: "{message} (en el carácter {position})" };
pub const logCalculated: Localized = Localized { en: "Stored {formula} in {target}.", es: "Se guardó {formula} en {target}." };
pub const formulaEmpty: Localized = Localized { en: "Write a formula.", es: "Escribe una fórmula." };
pub const formulaUnexpected: Localized = Localized { en: "Unexpected “{detail}”.", es: "No se esperaba “{detail}”." };
pub const formulaUnexpectedEnd: Localized = Localized { en: "The formula ends too soon.", es: "La fórmula termina antes de tiempo." };
pub const formulaUnclosed: Localized = Localized { en: "A parenthesis is not closed.", es: "Falta cerrar un paréntesis." };
pub const formulaUnterminated: Localized = Localized { en: "Quotes are not closed.", es: "Faltan cerrar unas comillas." };
pub const formulaUnknownColumn: Localized =
    Localized { en: "There is no column named “{detail}”.", es: "No hay ninguna columna llamada “{detail}”." };
pub const formulaUnknownFunction: Localized =
    Localized { en: "There is no function called {detail}.", es: "No existe la función {detail}." };
pub const formulaArguments: Localized =
    Localized { en: "{detail} has the wrong number of values.", es: "{detail} tiene un número incorrecto de valores." };
pub const formulaNeedsNumbers: Localized =
    Localized { en: "{detail} works with numbers only.", es: "{detail} solo funciona con números." };
pub const formulaNeedsText: Localized = Localized { en: "{detail} works with text only.", es: "{detail} solo funciona con texto." };
pub const formulaNeedsDates: Localized = Localized { en: "{detail} works with dates only.", es: "{detail} solo funciona con fechas." };
pub const formulaCannotCompare: Localized = Localized {
    en: "Text cannot be compared with numbers or dates ({detail}).",
    es: "No se puede comparar texto con números o fechas ({detail}).",
};
pub const formulaIfTypes: Localized = Localized {
    en: "Both results of {detail} must be the same kind: numbers, text or dates.",
    es: "Los dos resultados de {detail} deben ser del mismo tipo: números, texto o fechas.",
};
pub const formulaTooComplex: Localized = Localized {
    en: "The formula is too long or nested too deeply (at most 100 parentheses inside each other and about 500 terms). Split it into steps, or use SUM over a column.",
    es: "La fórmula es demasiado larga o está anidada demasiado (a lo más 100 paréntesis uno dentro de otro y unos 500 términos). Divídela en pasos, o usa SUM sobre una columna.",
};
pub const formulaReservedName: Localized = Localized {
    en: "{detail} is the name of a function or keyword. Give the variable another name.",
    es: "{detail} es el nombre de una función o palabra clave. Ponle otro nombre a la variable.",
};
pub const formulaUnknownName: Localized = Localized {
    en: "There is no column or variable named “{detail}”.",
    es: "No hay ninguna columna ni variable llamada “{detail}”.",
};
pub const superCalculator: Localized = Localized { en: "Super calculator", es: "Supercalculadora" };
pub const padExpression: Localized = Localized { en: "Expression", es: "Expresión" };
pub const padHint: Localized = Localized {
    en: "For example NORMINV(0.975), MEAN(C1) or x = 2.5. Enter calculates; ↑ and ↓ bring back earlier lines.",
    es: "Por ejemplo NORMINV(0.975), MEAN(C1) o x = 2.5. Enter calcula; ↑ y ↓ recuperan líneas anteriores.",
};
pub const padReference: Localized = Localized { en: "Formula reference", es: "Referencia de fórmulas" };
pub const padHistory: Localized = Localized { en: "Calculations", es: "Cálculos" };
pub const padEmpty: Localized = Localized {
    en: "Answers appear here. The calculator reads the worksheet but never changes it.",
    es: "Las respuestas aparecen aquí. La calculadora lee la hoja de trabajo, pero nunca la cambia.",
};
pub const padVariables: Localized = Localized { en: "Variables", es: "Variables" };
pub const padClear: Localized = Localized { en: "Clear", es: "Limpiar" };
pub const padClearLabel: Localized = Localized { en: "Clear calculations and variables", es: "Limpiar cálculos y variables" };
pub const padClose: Localized = Localized { en: "Close the super calculator", es: "Cerrar la supercalculadora" };
pub const padCopy: Localized = Localized { en: "Copy", es: "Copiar" };
pub const padCopyLabel: Localized = Localized { en: "Copy the answer to {input}", es: "Copiar la respuesta de {input}" };
pub const padCopied: Localized = Localized { en: "Copied", es: "Copiado" };
pub const padCopyFailed: Localized = Localized { en: "This browser did not allow copying.", es: "Este navegador no permitió copiar." };
pub const padValues: Localized = Localized { en: "{count} values: {sample}", es: "{count} valores: {sample}" };
pub const padValueOne: Localized = Localized { en: "1 value: {sample}", es: "1 valor: {sample}" };
pub const padColumn: Localized = Localized { en: "{count} values", es: "{count} valores" };
pub const padColumnOne: Localized = Localized { en: "1 value", es: "1 valor" };
pub const patternFirst: Localized = Localized { en: "From", es: "Desde" };
pub const patternLast: Localized = Localized { en: "To", es: "Hasta" };
pub const patternStep: Localized = Localized { en: "In steps of", es: "En pasos de" };
pub const patternEach: Localized = Localized { en: "Repeat each value (times)", es: "Repetir cada valor (veces)" };
pub const patternList: Localized = Localized { en: "Repeat the whole list (times)", es: "Repetir toda la lista (veces)" };
pub const patternInvalid: Localized = Localized {
    en: "These values never reach the end, or make more than a million values.",
    es: "Con estos valores nunca se llega al final, o se generan más de un millón de valores.",
};
pub const patternPreview: Localized = Localized { en: "{count} values: {sample}", es: "{count} valores: {sample}" };
pub const patternPreviewOne: Localized = Localized { en: "1 value: {sample}", es: "1 valor: {sample}" };
pub const logPattern: Localized = Localized { en: "Stored {count} values in {target}.", es: "Se guardaron {count} valores en {target}." };
pub const logPatternOne: Localized = Localized { en: "Stored 1 value in {target}.", es: "Se guardó 1 valor en {target}." };
pub const logInsertedRows: Localized =
    Localized { en: "Inserted {count} empty rows before row {row}.", es: "Se insertaron {count} filas vacías antes de la fila {row}." };
pub const logInsertedRow: Localized =
    Localized { en: "Inserted an empty row before row {row}.", es: "Se insertó una fila vacía antes de la fila {row}." };
pub const logDeletedRows: Localized = Localized { en: "Deleted rows {first} to {last}.", es: "Se eliminaron las filas {first} a {last}." };
pub const logDeletedRow: Localized = Localized { en: "Deleted row {first}.", es: "Se eliminó la fila {first}." };
pub const logInsertedColumns: Localized =
    Localized { en: "Inserted {count} empty columns before {column}.", es: "Se insertaron {count} columnas vacías antes de {column}." };
pub const logInsertedColumn: Localized =
    Localized { en: "Inserted an empty column before {column}.", es: "Se insertó una columna vacía antes de {column}." };
pub const logDeletedColumns: Localized =
    Localized { en: "Deleted columns {first} to {last}.", es: "Se eliminaron las columnas {first} a {last}." };
pub const logDeletedColumn: Localized = Localized { en: "Deleted column {first}.", es: "Se eliminó la columna {first}." };
pub const analysisRunning: Localized = Localized { en: "Calculating…", es: "Calculando…" };
pub const resultChanged: Localized = Localized { en: "Its data changed since this ran.", es: "Sus datos cambiaron desde que se calculó." };
pub const resultUpdate: Localized = Localized { en: "Update", es: "Actualizar" };
pub const resultUpdateTitle: Localized = Localized {
    en: "Run “{title}” again on the data as they are now",
    es: "Volver a calcular “{title}” con los datos como están ahora",
};
pub const resultUpdating: Localized = Localized { en: "Updating with the changed data…", es: "Actualizando con los datos nuevos…" };
pub const resultMissing: Localized = Localized {
    en: "This result can’t follow its data: no column is named {columns} now. Give a column that name again, or run the analysis again from its menu.",
    es: "Este resultado no puede seguir a sus datos: ya ninguna columna se llama {columns}. Vuelve a darle ese nombre a una columna o ejecuta el análisis de nuevo desde su menú.",
};
pub const resultInvalid: Localized = Localized {
    en: "This result can’t follow its data: StatLab can’t read the settings it ran with.",
    es: "Este resultado no puede seguir a sus datos: StatLab no puede leer la configuración con la que se calculó.",
};
pub const analysisStartFailed: Localized = Localized {
    en: "The analysis engine could not start ({message}). Check your connection and try again: StatLab needs to be online the first time to keep the engine for offline use.",
    es: "El motor de análisis no pudo iniciar ({message}). Revisa tu conexión e inténtalo de nuevo: StatLab necesita estar en línea la primera vez para guardar el motor y usarlo sin conexión.",
};
pub const reportDidNotFinish: Localized = Localized { en: "did not finish", es: "no terminó" };
pub const reportDidNotFinishText: Localized =
    Localized { en: "This analysis did not finish, so it has no result.", es: "Este análisis no terminó, así que no tiene resultado." };
pub const analysisPythonFailed: Localized =
    Localized { en: "The engine reported an error: {message}", es: "El motor informó un error: {message}" };
pub const analysisInterrupted: Localized = Localized {
    en: "The project was saved while this analysis was still running, so it has no result. Run it again from the Stat menu.",
    es: "El proyecto se guardó mientras este análisis seguía en curso, así que no tiene resultado. Vuelve a ejecutarlo desde el menú Estadísticas.",
};
pub const analysisBadResult: Localized = Localized {
    en: "The analysis returned a result StatLab could not read.",
    es: "El análisis devolvió un resultado que StatLab no pudo leer.",
};
pub const showCode: Localized = Localized { en: "Show code", es: "Mostrar código" };
pub const hideCode: Localized = Localized { en: "Hide code", es: "Ocultar código" };
pub const copyCode: Localized = Localized { en: "Copy code", es: "Copiar código" };
pub const codeCopied: Localized = Localized { en: "Copied", es: "Copiado" };
pub const codeCopyFailed: Localized = Localized { en: "Could not copy the code.", es: "No se pudo copiar el código." };
pub const downloadNotebook: Localized = Localized { en: "Download notebook", es: "Descargar notebook" };
pub const downloadNotebookTitle: Localized = Localized {
    en: "Save the code as a Jupyter notebook (.ipynb), to run in Jupyter, VS Code or Google Colab",
    es: "Guarda el código como notebook de Jupyter (.ipynb), para correrlo en Jupyter, VS Code o Google Colab",
};
pub const downloadCode: Localized = Localized { en: "Download .py", es: "Descargar .py" };
pub const codeNote: Localized = Localized {
    en: "The Python that produced these results, with your data written in. It runs as is with Python 3 and NumPy.",
    es: "El código de Python que produjo estos resultados, con tus datos incluidos. Funciona tal cual con Python 3 y NumPy.",
};
pub const codeLabel: Localized = Localized { en: "Python code", es: "Código de Python" };
pub const codeLanguage: Localized = Localized { en: "Language of the code", es: "Lenguaje del código" };
pub const rustNote: Localized = Localized {
    en: "The Rust that computed these results: a program that runs StatLab's engine on your data again, then the engine's own source for this analysis.",
    es: "El código de Rust que calculó estos resultados: un programa que vuelve a correr el motor de StatLab con tus datos y, después, el código fuente del motor para este análisis.",
};
pub const rustLabel: Localized = Localized { en: "Rust code", es: "Código de Rust" };
pub const downloadRust: Localized = Localized { en: "Download main.rs", es: "Descargar main.rs" };
pub const rustNoProgram: Localized = Localized {
    en: "The worksheet no longer holds the data of this result as it was, so its program can't be written. Run the analysis again to see it.",
    es: "La hoja ya no tiene los datos de este resultado tal como eran, así que no se puede escribir su programa. Vuelve a correr el análisis para verlo.",
};
pub const rustSources: Localized = Localized { en: "The engine's source", es: "El código fuente del motor" };
pub const rustLoading: Localized = Localized { en: "Loading…", es: "Cargando…" };
pub const rustLoadFailed: Localized = Localized {
    en: "This file couldn't be loaded. Connect to the internet and open it again.",
    es: "No se pudo cargar este archivo. Conéctate a internet y vuelve a abrirlo.",
};
pub const explainTitle: Localized = Localized { en: "The details", es: "Los detalles" };
pub const plainTitle: Localized = Localized { en: "In plain words", es: "En palabras sencillas" };
pub const learnMore: Localized = Localized { en: "Learn more:", es: "Aprende más:" };
pub const learnAboutTool: Localized = Localized { en: "Read about this tool:", es: "Lee sobre esta herramienta:" };
pub const opensInNewTab: Localized = Localized { en: "(opens in a new tab)", es: "(se abre en una pestaña nueva)" };
pub const dialogLearn: Localized = Localized { en: "Learn about this tool", es: "Aprende sobre esta herramienta" };
pub const formulasLink: Localized = Localized { en: "Formulas", es: "Fórmulas" };
pub const normalityVariable: Localized = Localized { en: "Variable", es: "Variable" };
pub const graphSeries: Localized = Localized { en: "Series", es: "Series" };
pub const graphWhiskers: Localized = Localized { en: "Whiskers", es: "Bigotes" };
pub const ccTest1: Localized = Localized {
    en: "1 point more than 3 standard deviations from the center line",
    es: "1 punto a más de 3 desviaciones estándar de la línea central",
};
pub const ccTest2: Localized =
    Localized { en: "9 points in a row on the same side of the center line", es: "9 puntos seguidos del mismo lado de la línea central" };
pub const ccTest3: Localized = Localized {
    en: "7 points in a row, all rising or all falling (6 steps the same way)",
    es: "7 puntos seguidos, todos subiendo o todos bajando (6 pasos en el mismo sentido)",
};
pub const ccTest4: Localized = Localized {
    en: "15 points in a row, alternating up and down (14 steps)",
    es: "15 puntos seguidos, alternando arriba y abajo (14 pasos)",
};
pub const ccTest5: Localized = Localized {
    en: "2 out of 3 points more than 2 standard deviations from the center line (same side)",
    es: "2 de 3 puntos a más de 2 desviaciones estándar de la línea central (del mismo lado)",
};
pub const ccTest6: Localized = Localized {
    en: "4 out of 5 points more than 1 standard deviation from the center line (same side)",
    es: "4 de 5 puntos a más de 1 desviación estándar de la línea central (del mismo lado)",
};
pub const ccTest7: Localized = Localized {
    en: "15 points in a row within 1 standard deviation of the center line (either side)",
    es: "15 puntos seguidos a menos de 1 desviación estándar de la línea central (de cualquier lado)",
};
pub const ccTest8: Localized = Localized {
    en: "8 points in a row more than 1 standard deviation from the center line (either side)",
    es: "8 puntos seguidos a más de 1 desviación estándar de la línea central (de cualquier lado)",
};
pub const ccTestNumber: Localized = Localized { en: "Test {test}", es: "Prueba {test}" };
pub const reportTitle: Localized = Localized { en: "Report", es: "Reporte" };
pub const reportUntitled: Localized = Localized { en: "StatLab report", es: "Reporte de StatLab" };
pub const reportContents: Localized = Localized { en: "What goes in the report", es: "Qué lleva el reporte" };
pub const reportPreview: Localized = Localized { en: "Report preview", es: "Vista previa del reporte" };
pub const reportCover: Localized =
    Localized { en: "Cover: title, description and authors", es: "Portada: título, descripción y autores" };
pub const reportData: Localized = Localized { en: "Data ({columns}, {rows})", es: "Datos ({columns}, {rows})" };
pub const reportColumns: Localized = Localized { en: "{count} columns", es: "{count} columnas" };
pub const reportColumnsOne: Localized = Localized { en: "1 column", es: "1 columna" };
pub const reportRows: Localized = Localized { en: "{count} rows", es: "{count} filas" };
pub const reportRowsOne: Localized = Localized { en: "1 row", es: "1 fila" };
pub const reportDataHeading: Localized = Localized { en: "Data", es: "Datos" };
pub const reportDataCut: Localized = Localized {
    en: "The first {shown} of {total} rows. The full data are in the project file, and in data.csv in the ZIP download.",
    es: "Las primeras {shown} de {total} filas. Los datos completos están en el archivo de proyecto y en data.csv dentro de la descarga ZIP.",
};
pub const reportTable: Localized = Localized { en: "Table", es: "Tabla" };
pub const reportTables: Localized = Localized { en: "Tables", es: "Tablas" };
pub const reportGraphs: Localized = Localized { en: "Graphs", es: "Gráficas" };
pub const reportCode: Localized = Localized { en: "Python code", es: "Código de Python" };
pub const reportPreparedBy: Localized = Localized { en: "Prepared by {names} · {date}", es: "Preparado por {names} · {date}" };
pub const reportPrepared: Localized = Localized { en: "Prepared {date}", es: "Preparado el {date}" };
pub const reportProjectFile: Localized = Localized { en: "Project file: {name}", es: "Archivo de proyecto: {name}" };
pub const reportMadeWith: Localized = Localized {
    en: "Made with StatLab (statlab.cc), free software provided as is, without warranty. Check important results independently.",
    es: "Hecho con StatLab (statlab.cc), software gratuito que se ofrece tal cual, sin garantía. Verifica de forma independiente los resultados importantes.",
};
pub const reportPage: Localized = Localized { en: "Page {page} of {pages}", es: "Página {page} de {pages}" };
pub const reportPaper: Localized = Localized { en: "Paper size (PDF and printing)", es: "Tamaño de papel (PDF e impresión)" };
pub const reportPaperAuto: Localized = Localized { en: "Automatic ({size})", es: "Automático ({size})" };
pub const reportPaperLetter: Localized = Localized { en: "Letter", es: "Carta" };
pub const reportPaperA4: Localized = Localized { en: "A4", es: "A4" };
pub const reportDownload: Localized = Localized { en: "Download the report", es: "Descargar el reporte" };
pub const reportPdf: Localized = Localized { en: "PDF", es: "PDF" };
pub const reportHtml: Localized = Localized { en: "Web page (HTML)", es: "Página web (HTML)" };
pub const reportMarkdown: Localized = Localized { en: "Markdown", es: "Markdown" };
pub const reportZip: Localized = Localized { en: "Everything (ZIP)", es: "Todo (ZIP)" };
pub const reportZipTitle: Localized = Localized {
    en: "The report as PDF, HTML and Markdown, with every graph, table, the data, the Python code and the project file.",
    es: "El reporte en PDF, HTML y Markdown, con cada gráfica, tabla, los datos, el código de Python y el archivo de proyecto.",
};
pub const reportPrint: Localized = Localized { en: "Print…", es: "Imprimir…" };
pub const reportReset: Localized = Localized { en: "Back to the defaults", es: "Volver a lo predeterminado" };
pub const reportNothing: Localized =
    Localized { en: "Nothing is ticked yet: choose what goes in the report.", es: "No hay nada marcado: elige qué lleva el reporte." };
pub const reportItemFiles: Localized = Localized { en: "Files", es: "Archivos" };
pub const reportDownloadItem: Localized = Localized { en: "Download {what} as {format}", es: "Descargar {what} como {format}" };
pub const reportGraphOf: Localized = Localized { en: "{graph} ({title})", es: "{graph} ({title})" };
pub const reportTableOf: Localized = Localized { en: "the table of {title}", es: "la tabla de {title}" };
pub const reportTableNamed: Localized = Localized { en: "{table} ({title})", es: "{table} ({title})" };
pub const reportCodeOf: Localized = Localized { en: "the Python code of {title}", es: "el código de Python de {title}" };
pub const reportTheData: Localized = Localized { en: "the data", es: "los datos" };
pub const reportBusy: Localized = Localized { en: "Preparing {name}…", es: "Preparando {name}…" };
pub const reportDone: Localized = Localized { en: "Downloaded {name}.", es: "Se descargó {name}." };
pub const reportFailed: Localized = Localized { en: "Could not make {name}: {message}", es: "No se pudo hacer {name}: {message}" };
pub const reportPdfNote: Localized = Localized {
    en: "The PDF uses a standard font, so letters outside Western European alphabets show as ?. The HTML report shows every alphabet.",
    es: "El PDF usa una fuente estándar, así que las letras fuera de los alfabetos de Europa occidental aparecen como ?. El reporte HTML muestra cualquier alfabeto.",
};
pub const reportSettingsSaved: Localized =
    Localized { en: "Your choices are saved with the project.", es: "Tus elecciones se guardan con el proyecto." };
pub const dataStaysLocal: Localized = Localized {
    en: "Your data stays on this computer. Nothing is uploaded.",
    es: "Tus datos se quedan en esta computadora. No se sube nada.",
};
pub const build: Localized = Localized { en: "Build {commit}", es: "Versión {commit}" };
pub const updateReady: Localized = Localized { en: "A new version of StatLab is ready.", es: "Hay una versión nueva de StatLab." };
pub const updateReload: Localized = Localized { en: "Reload", es: "Recargar" };
pub const updateReloadTitle: Localized = Localized {
    en: "Reload into the new version. Your worksheet and output are kept.",
    es: "Recarga con la versión nueva. Tu hoja de trabajo y tus resultados se conservan.",
};
pub const updateCheck: Localized = Localized { en: "Check for updates", es: "Buscar actualizaciones" };
pub const updateCheckTitle: Localized = Localized {
    en: "Ask statlab.cc whether a newer version of StatLab is out",
    es: "Pregunta a statlab.cc si hay una versión más nueva de StatLab",
};
pub const updateChecking: Localized = Localized { en: "Checking for updates…", es: "Buscando actualizaciones…" };
pub const updateDownloading: Localized = Localized { en: "Downloading the new version…", es: "Descargando la versión nueva…" };
pub const updateLatest: Localized = Localized { en: "StatLab is up to date.", es: "StatLab está al día." };
pub const openingCommand: Localized = Localized { en: "Opening {name}…", es: "Abriendo {name}…" };
pub const openingMore: Localized = Localized { en: "One moment…", es: "Un momento…" };
pub const openingFailed: Localized = Localized {
    en: "Couldn’t reach statlab.cc. StatLab keeps trying, and opens this as soon as you’re online.",
    es: "No se pudo conectar con statlab.cc. StatLab sigue intentando y abrirá esto en cuanto tengas conexión.",
};
pub const updateFailed: Localized = Localized {
    en: "Couldn’t reach statlab.cc. Try again when you’re online.",
    es: "No se pudo conectar con statlab.cc. Inténtalo de nuevo cuando tengas conexión.",
};
pub const capNormalTitle: Localized = Localized { en: "Normal capability analysis", es: "Análisis de capacidad normal" };
pub const capNonnormalTitle: Localized = Localized { en: "Nonnormal capability analysis", es: "Análisis de capacidad no normal" };
pub const capAutomatedTitle: Localized = Localized { en: "Automated capability analysis", es: "Análisis de capacidad automatizado" };
pub const capNonparametricTitle: Localized =
    Localized { en: "Nonparametric capability analysis", es: "Análisis de capacidad no paramétrica" };
pub const capBetweenWithinTitle: Localized =
    Localized { en: "Between/within capability analysis", es: "Análisis de capacidad entre/dentro" };
pub const capBatchTitle: Localized = Localized { en: "Batch capability analysis", es: "Análisis de capacidad por lotes" };
pub const capBinomialTitle: Localized = Localized { en: "Binomial capability analysis", es: "Análisis de capacidad binomial" };
pub const capPoissonTitle: Localized = Localized { en: "Poisson capability analysis", es: "Análisis de capacidad de Poisson" };
pub const distNormal: Localized = Localized { en: "Normal", es: "Normal" };
pub const distLognormal: Localized = Localized { en: "Lognormal", es: "Lognormal" };
pub const distExponential: Localized = Localized { en: "Exponential", es: "Exponencial" };
pub const distWeibull: Localized = Localized { en: "Weibull", es: "Weibull" };
pub const distGamma: Localized = Localized { en: "Gamma", es: "Gamma" };
pub const distBeta: Localized = Localized { en: "Beta", es: "Beta" };
pub const distUniform: Localized = Localized { en: "Uniform", es: "Uniforme" };
pub const distT: Localized = Localized { en: "t", es: "t" };
pub const distChiSquare: Localized = Localized { en: "Chi-square", es: "Chi-cuadrada" };
pub const distF: Localized = Localized { en: "F", es: "F" };
pub const distBinomial: Localized = Localized { en: "Binomial", es: "Binomial" };
pub const distPoisson: Localized = Localized { en: "Poisson", es: "Poisson" };
pub const distInteger: Localized = Localized { en: "Integer (whole numbers equally likely)", es: "Entera (enteros igualmente probables)" };
pub const distIntegerShort: Localized = Localized { en: "Integer", es: "Entera" };
pub const paramMean: Localized = Localized { en: "Mean", es: "Media" };
pub const paramSd: Localized = Localized { en: "Standard deviation", es: "Desviación estándar" };
pub const paramLocation: Localized = Localized { en: "Location", es: "Ubicación" };
pub const paramScale: Localized = Localized { en: "Scale", es: "Escala" };
pub const paramShape: Localized = Localized { en: "Shape", es: "Forma" };
pub const paramThreshold: Localized = Localized { en: "Threshold", es: "Umbral" };
pub const paramA: Localized = Localized { en: "First shape", es: "Primera forma" };
pub const paramB: Localized = Localized { en: "Second shape", es: "Segunda forma" };
pub const paramLower: Localized = Localized { en: "Lower end", es: "Extremo inferior" };
pub const paramUpper: Localized = Localized { en: "Upper end", es: "Extremo superior" };
pub const paramDf: Localized = Localized { en: "Degrees of freedom", es: "Grados de libertad" };
pub const paramDf1: Localized = Localized { en: "Numerator degrees of freedom", es: "Grados de libertad del numerador" };
pub const paramDf2: Localized = Localized { en: "Denominator degrees of freedom", es: "Grados de libertad del denominador" };
pub const paramTrials: Localized = Localized { en: "Number of trials", es: "Número de ensayos" };
pub const paramProbability: Localized = Localized { en: "Event probability", es: "Probabilidad del evento" };
pub const paramMinimum: Localized = Localized { en: "Minimum", es: "Mínimo" };
pub const paramMaximum: Localized = Localized { en: "Maximum", es: "Máximo" };
pub const distHintLognormal: Localized = Localized {
    en: "Location and scale are the mean and standard deviation of ln(x − threshold). The threshold is the lowest possible value, usually 0.",
    es: "La ubicación y la escala son la media y la desviación estándar de ln(x − umbral). El umbral es el valor más bajo posible, normalmente 0.",
};
pub const distHintExponential: Localized = Localized {
    en: "The scale is the mean above the threshold (1 / rate), such as the mean time between failures.",
    es: "La escala es la media arriba del umbral (1 / tasa), como el tiempo medio entre fallas.",
};
pub const distHintWeibull: Localized = Localized {
    en: "Shape below 1: failures fall over time; 1: constant (exponential); above 1: wear-out. The scale is the life by which 63.2% have failed.",
    es: "Forma menor que 1: las fallas bajan con el tiempo; 1: constantes (exponencial); mayor que 1: desgaste. La escala es la vida a la que ha fallado el 63.2%.",
};
pub const distHintGamma: Localized =
    Localized { en: "The mean is shape × scale above the threshold.", es: "La media es forma × escala arriba del umbral." };
pub const distHintBeta: Localized = Localized {
    en: "Values between 0 and 1, such as proportions; the mean is a / (a + b).",
    es: "Valores entre 0 y 1, como proporciones; la media es a / (a + b).",
};
pub const distHintBinomial: Localized = Localized {
    en: "The number of events, such as defective parts, in a fixed number of trials.",
    es: "El número de eventos, como piezas defectuosas, en un número fijo de ensayos.",
};
pub const distHintPoisson: Localized = Localized {
    en: "Counts of events, such as defects per unit, with this mean.",
    es: "Conteos de eventos, como defectos por unidad, con esta media.",
};
pub const distHintInteger: Localized = Localized {
    en: "Every whole number from the minimum to the maximum, like a die.",
    es: "Cada entero del mínimo al máximo, como un dado.",
};
pub const distribution: Localized = Localized { en: "Distribution", es: "Distribución" };
pub const paramPositive: Localized = Localized { en: "{label} must be greater than 0.", es: "{label}: debe ser mayor que 0." };
pub const paramProbabilityRange: Localized = Localized { en: "{label} goes from 0 to 1.", es: "{label}: va de 0 a 1." };
pub const paramCount: Localized =
    Localized { en: "{label} must be a whole number, 0 or more.", es: "{label}: debe ser un entero, 0 o más." };
pub const paramWhole: Localized = Localized { en: "{label} must be a whole number.", es: "{label}: debe ser un entero." };
pub const paramReal: Localized = Localized { en: "{label} must be a number.", es: "{label}: debe ser un número." };
pub const paramUniformOrder: Localized =
    Localized { en: "The lower end must be below the upper end.", es: "El extremo inferior debe ser menor que el superior." };
pub const paramIntegerOrder: Localized =
    Localized { en: "The minimum can’t be above the maximum.", es: "El mínimo no puede ser mayor que el máximo." };
pub const randomRows: Localized = Localized { en: "Rows", es: "Filas" };
pub const randomColumns: Localized = Localized { en: "Columns", es: "Columnas" };
pub const randomName: Localized = Localized { en: "Name of the new columns (optional)", es: "Nombre de las columnas nuevas (opcional)" };
pub const randomNameHint: Localized =
    Localized { en: "Several columns are numbered: Weight 1, Weight 2…", es: "Varias columnas se numeran: Peso 1, Peso 2…" };
pub const randomSeed: Localized = Localized { en: "Seed", es: "Semilla" };
pub const randomSeedHint: Localized = Localized {
    en: "The same seed and settings make the same values again. A new seed is chosen each time the dialog opens; the log keeps it.",
    es: "La misma semilla y los mismos ajustes vuelven a dar los mismos valores. Se elige una semilla nueva cada vez que se abre el diálogo; el registro la guarda.",
};
pub const randomSizeInvalid: Localized = Localized {
    en: "Enter whole numbers of rows and columns, 1 or more, up to {max} values in all.",
    es: "Escribe números enteros de filas y columnas, 1 o más, hasta {max} valores en total.",
};
pub const randomTooLarge: Localized = Localized {
    en: "These parameters are too large to draw values from.",
    es: "Estos parámetros son demasiado grandes para generar valores.",
};
pub const randomSeedInvalid: Localized =
    Localized { en: "The seed is a whole number from 1 to {max}.", es: "La semilla es un entero de 1 a {max}." };
pub const randomPreview: Localized = Localized { en: "First values: {sample}", es: "Primeros valores: {sample}" };
pub const logRandom: Localized = Localized {
    en: "Stored {rows} random values in {target}. {distribution}; seed {seed}.",
    es: "Se guardaron {rows} valores aleatorios en {target}. {distribution}; semilla {seed}.",
};
pub const logRandomColumns: Localized = Localized {
    en: "Stored {columns} columns of {rows} random values in {first} to {last}. {distribution}; seed {seed}.",
    es: "Se guardaron {columns} columnas de {rows} valores aleatorios en {first} a {last}. {distribution}; semilla {seed}.",
};
pub const probCalculate: Localized = Localized { en: "Calculate", es: "Calcular" };
pub const probDensity: Localized = Localized { en: "Probability density, f(x)", es: "Densidad de probabilidad, f(x)" };
pub const probMass: Localized = Localized { en: "Probability, P(X = x)", es: "Probabilidad, P(X = x)" };
pub const probCumulative: Localized = Localized { en: "Cumulative probability, P(X ≤ x)", es: "Probabilidad acumulada, P(X ≤ x)" };
pub const probInverse: Localized =
    Localized { en: "Inverse cumulative probability: x from P(X ≤ x)", es: "Probabilidad acumulada inversa: x a partir de P(X ≤ x)" };
pub const probInput: Localized = Localized { en: "Input", es: "Entrada" };
pub const probTyped: Localized = Localized { en: "Values typed here", es: "Valores escritos aquí" };
pub const probColumn: Localized =
    Localized { en: "A column, with the results in a new column", es: "Una columna, con los resultados en una columna nueva" };
pub const probValuesX: Localized = Localized { en: "Values of x", es: "Valores de x" };
pub const probValuesP: Localized = Localized { en: "Probabilities", es: "Probabilidades" };
pub const probValuesHint: Localized =
    Localized { en: "One or more, separated by spaces, such as 1.96 2.58.", es: "Uno o más, separados por espacios, como 1,96 2,58." };
pub const probValuesInvalid: Localized =
    Localized { en: "Enter one or more numbers, separated by spaces.", es: "Escribe uno o más números, separados por espacios." };
pub const probProbabilitiesInvalid: Localized = Localized { en: "Probabilities go from 0 to 1.", es: "Las probabilidades van de 0 a 1." };
pub const probInputColumn: Localized = Localized { en: "Input column", es: "Columna de entrada" };
pub const probNoColumns: Localized = Localized { en: "The worksheet has no numeric column.", es: "La hoja no tiene columnas numéricas." };
pub const probColumnDensity: Localized = Localized { en: "Density of {name}", es: "Densidad de {name}" };
pub const probColumnMass: Localized = Localized { en: "Probability of {name}", es: "Probabilidad de {name}" };
pub const probColumnCumulative: Localized = Localized { en: "Cumulative probability of {name}", es: "Probabilidad acumulada de {name}" };
pub const probColumnInverse: Localized = Localized { en: "Inverse of {name}", es: "Inversa de {name}" };
pub const probResultDensity: Localized = Localized { en: "f({x}) = {value}", es: "f({x}) = {value}" };
pub const probResultMass: Localized = Localized { en: "P(X = {x}) = {value}", es: "P(X = {x}) = {value}" };
pub const probResultCumulative: Localized = Localized { en: "P(X ≤ {x}) = {value}", es: "P(X ≤ {x}) = {value}" };
pub const probResultInverse: Localized = Localized { en: "x = {value} for P(X ≤ x) = {p}", es: "x = {value} para P(X ≤ x) = {p}" };
pub const probResultInverseDiscrete: Localized = Localized {
    en: "x = {value} is the smallest x with P(X ≤ x) ≥ {p}; P(X ≤ {value}) = {reached}",
    es: "x = {value} es el menor x con P(X ≤ x) ≥ {p}; P(X ≤ {value}) = {reached}",
};
pub const probResultNone: Localized = Localized { en: "no value for {x}", es: "sin valor para {x}" };
pub const logProbability: Localized = Localized { en: "{distribution}: {results}.", es: "{distribution}: {results}." };
pub const logProbabilityColumn: Localized = Localized {
    en: "Stored the {what} of {source} in {target}. {distribution}.",
    es: "Se guardó {what} de {source} en {target}. {distribution}.",
};
pub const probWhatDensity: Localized = Localized { en: "probability density", es: "la densidad de probabilidad" };
pub const probWhatMass: Localized = Localized { en: "probability", es: "la probabilidad" };
pub const probWhatCumulative: Localized = Localized { en: "cumulative probability", es: "la probabilidad acumulada" };
pub const probWhatInverse: Localized = Localized { en: "inverse cumulative probability", es: "la probabilidad acumulada inversa" };

/// Every string, by its key, in v1's order.
pub const UI: &[(&str, Localized)] = &[
    ("appName", appName),
    ("appEdition", appEdition),
    ("mainMenu", mainMenu),
    ("language", language),
    ("phaseComing", phaseComing),
    ("laterBadge", laterBadge),
    ("laterComing", laterComing),
    ("output", output),
    ("outputEmpty", outputEmpty),
    ("guideTitle", guideTitle),
    ("guideContents", guideContents),
    ("clearOutput", clearOutput),
    ("clearOutputTitle", clearOutputTitle),
    ("followData", followData),
    ("followDataTitle", followDataTitle),
    ("addNote", addNote),
    ("addNoteTitle", addNoteTitle),
    ("note", note),
    ("noteLabel", noteLabel),
    ("notePlaceholder", notePlaceholder),
    ("noteSave", noteSave),
    ("noteCancel", noteCancel),
    ("noteEdit", noteEdit),
    ("noteEdited", noteEdited),
    ("noteHint", noteHint),
    ("removeEntry", removeEntry),
    ("removedOne", removedOne),
    ("removedMany", removedMany),
    ("undoRemove", undoRemove),
    ("dismiss", dismiss),
    ("entryBy", entryBy),
    ("entryUpdated", entryUpdated),
    ("notBuilt", notBuilt),
    ("plannedFor", plannedFor),
    ("plannedLater", plannedLater),
    ("worksheet", worksheet),
    ("worksheetHint", worksheetHint),
    ("convertedToText", convertedToText),
    ("duplicateName", duplicateName),
    ("row", row),
    ("columnNames", columnNames),
    ("columnNameOf", columnNameOf),
    ("untitled", untitled),
    ("unsavedChanges", unsavedChanges),
    ("fileKindProject", fileKindProject),
    ("fileKindRecipe", fileKindRecipe),
    ("fileKindData", fileKindData),
    ("fileKindCsv", fileKindCsv),
    ("fileKindXlsx", fileKindXlsx),
    ("dropHint", dropHint),
    ("logNewTitle", logNewTitle),
    ("logNew", logNew),
    ("logOpenTitle", logOpenTitle),
    ("logOpened", logOpened),
    ("logOpenedBy", logOpenedBy),
    ("logSkipped", logSkipped),
    ("logCopyTitle", logCopyTitle),
    ("logCopied", logCopied),
    ("logSaveTitle", logSaveTitle),
    ("logSaved", logSaved),
    ("logSavedDownload", logSavedDownload),
    ("logImportTitle", logImportTitle),
    ("logImported", logImported),
    ("logExportTitle", logExportTitle),
    ("logExported", logExported),
    ("logExportedDownload", logExportedDownload),
    ("errorNotProject", errorNotProject),
    ("errorNewerProject", errorNewerProject),
    ("unsavedTitle", unsavedTitle),
    ("unsavedOpen", unsavedOpen),
    ("unsavedNew", unsavedNew),
    ("unsavedSave", unsavedSave),
    ("unsavedDiscard", unsavedDiscard),
    ("unsavedCancel", unsavedCancel),
    ("detailsTitle", detailsTitle),
    ("detailsProjectTitle", detailsProjectTitle),
    ("detailsProjectTitleHint", detailsProjectTitleHint),
    ("detailsDescription", detailsDescription),
    ("detailsDescriptionHint", detailsDescriptionHint),
    ("detailsAuthor", detailsAuthor),
    ("detailsAuthorHint", detailsAuthorHint),
    ("detailsSave", detailsSave),
    ("detailsCancel", detailsCancel),
    ("logDetailsTitle", logDetailsTitle),
    ("logDetails", logDetails),
    ("errorDamagedProject", errorDamagedProject),
    ("errorRead", errorRead),
    ("errorSave", errorSave),
    ("errorUnsupported", errorUnsupported),
    ("errorLegacyXls", errorLegacyXls),
    ("errorEmptyExport", errorEmptyExport),
    ("importTitle", importTitle),
    ("importSheet", importSheet),
    ("importDelimiter", importDelimiter),
    ("delimiterComma", delimiterComma),
    ("delimiterSemicolon", delimiterSemicolon),
    ("delimiterTab", delimiterTab),
    ("delimiterPipe", delimiterPipe),
    ("importDecimal", importDecimal),
    ("importDecimalGuess", importDecimalGuess),
    ("decimalPoint", decimalPoint),
    ("decimalComma", decimalComma),
    ("importDates", importDates),
    ("dateDmy", dateDmy),
    ("dateMdy", dateMdy),
    ("dateYmd", dateYmd),
    ("importHeader", importHeader),
    ("importWhere", importWhere),
    ("importReplace", importReplace),
    ("importAppend", importAppend),
    ("importPreview", importPreview),
    ("importSummary", importSummary),
    ("importEmpty", importEmpty),
    ("importButton", importButton),
    ("cancel", cancel),
    ("close", close),
    ("ok", ok),
    ("worksheetEmpty", worksheetEmpty),
    ("fieldColumn", fieldColumn),
    ("fieldColumns", fieldColumns),
    ("severalHint", severalHint),
    ("newColumn", newColumn),
    ("storeIn", storeIn),
    ("newColumnName", newColumnName),
    ("none", none),
    ("ascending", ascending),
    ("descending", descending),
    ("order", order),
    ("sortColumns", sortColumns),
    ("sortBy", sortBy),
    ("sortThenBy", sortThenBy),
    ("logSorted", logSorted),
    ("logSortedOne", logSortedOne),
    ("subsetAction", subsetAction),
    ("keepRows", keepRows),
    ("deleteTheseRows", deleteTheseRows),
    ("subsetBy", subsetBy),
    ("byCondition", byCondition),
    ("byRowNumbers", byRowNumbers),
    ("condition", condition),
    ("conditionHint", conditionHint),
    ("rowNumbers", rowNumbers),
    ("rowNumbersHint", rowNumbersHint),
    ("badRowNumbers", badRowNumbers),
    ("conditionNotLogical", conditionNotLogical),
    ("subsetPreview", subsetPreview),
    ("logSubset", logSubset),
    ("stackColumns", stackColumns),
    ("stackedName", stackedName),
    ("stackedDefault", stackedDefault),
    ("keepSources", keepSources),
    ("sourcesName", sourcesName),
    ("sourcesDefault", sourcesDefault),
    ("logStacked", logStacked),
    ("logStackedOne", logStackedOne),
    ("unstackValues", unstackValues),
    ("unstackBy", unstackBy),
    ("unstackHint", unstackHint),
    ("logUnstacked", logUnstacked),
    ("logUnstackedOne", logUnstackedOne),
    ("recodeFrom", recodeFrom),
    ("recodeTo", recodeTo),
    ("recodeRule", recodeRule),
    ("recodeHint", recodeHint),
    ("addRule", addRule),
    ("resultWhere", resultWhere),
    ("inNewColumn", inNewColumn),
    ("replaceOriginal", replaceOriginal),
    ("codedSuffix", codedSuffix),
    ("logRecoded", logRecoded),
    ("changeTo", changeTo),
    ("typeNumeric", typeNumeric),
    ("typeText", typeText),
    ("typeDate", typeDate),
    ("currentType", currentType),
    ("changeTypeHint", changeTypeHint),
    ("logChangedType", logChangedType),
    ("logChangedTypeFailed", logChangedTypeFailed),
    ("logChangedTypeFailedOne", logChangedTypeFailedOne),
    ("extractPart", extractPart),
    ("noDateColumns", noDateColumns),
    ("partYear", partYear),
    ("partQuarter", partQuarter),
    ("partMonth", partMonth),
    ("partDay", partDay),
    ("partWeekday", partWeekday),
    ("partWeek", partWeek),
    ("partHour", partHour),
    ("partMinute", partMinute),
    ("partSecond", partSecond),
    ("partDate", partDate),
    ("partNames", partNames),
    ("logExtracted", logExtracted),
    ("formula", formula),
    ("formulaHint", formulaHint),
    ("insertColumn", insertColumn),
    ("insertFunction", insertFunction),
    ("insert", insert),
    ("preview", preview),
    ("previewValues", previewValues),
    ("previewValue", previewValue),
    ("previewAt", previewAt),
    ("logCalculated", logCalculated),
    ("formulaEmpty", formulaEmpty),
    ("formulaUnexpected", formulaUnexpected),
    ("formulaUnexpectedEnd", formulaUnexpectedEnd),
    ("formulaUnclosed", formulaUnclosed),
    ("formulaUnterminated", formulaUnterminated),
    ("formulaUnknownColumn", formulaUnknownColumn),
    ("formulaUnknownFunction", formulaUnknownFunction),
    ("formulaArguments", formulaArguments),
    ("formulaNeedsNumbers", formulaNeedsNumbers),
    ("formulaNeedsText", formulaNeedsText),
    ("formulaNeedsDates", formulaNeedsDates),
    ("formulaCannotCompare", formulaCannotCompare),
    ("formulaIfTypes", formulaIfTypes),
    ("formulaReservedName", formulaReservedName),
    ("formulaTooComplex", formulaTooComplex),
    ("formulaUnknownName", formulaUnknownName),
    ("superCalculator", superCalculator),
    ("padExpression", padExpression),
    ("padHint", padHint),
    ("padReference", padReference),
    ("padHistory", padHistory),
    ("padEmpty", padEmpty),
    ("padVariables", padVariables),
    ("padClear", padClear),
    ("padClearLabel", padClearLabel),
    ("padClose", padClose),
    ("padCopy", padCopy),
    ("padCopyLabel", padCopyLabel),
    ("padCopied", padCopied),
    ("padCopyFailed", padCopyFailed),
    ("padValues", padValues),
    ("padValueOne", padValueOne),
    ("padColumn", padColumn),
    ("padColumnOne", padColumnOne),
    ("patternFirst", patternFirst),
    ("patternLast", patternLast),
    ("patternStep", patternStep),
    ("patternEach", patternEach),
    ("patternList", patternList),
    ("patternInvalid", patternInvalid),
    ("patternPreview", patternPreview),
    ("patternPreviewOne", patternPreviewOne),
    ("logPattern", logPattern),
    ("logPatternOne", logPatternOne),
    ("logInsertedRows", logInsertedRows),
    ("logInsertedRow", logInsertedRow),
    ("logDeletedRows", logDeletedRows),
    ("logDeletedRow", logDeletedRow),
    ("logInsertedColumns", logInsertedColumns),
    ("logInsertedColumn", logInsertedColumn),
    ("logDeletedColumns", logDeletedColumns),
    ("logDeletedColumn", logDeletedColumn),
    ("analysisRunning", analysisRunning),
    ("resultChanged", resultChanged),
    ("resultUpdate", resultUpdate),
    ("resultUpdateTitle", resultUpdateTitle),
    ("resultUpdating", resultUpdating),
    ("resultMissing", resultMissing),
    ("resultInvalid", resultInvalid),
    ("analysisStartFailed", analysisStartFailed),
    ("reportDidNotFinish", reportDidNotFinish),
    ("reportDidNotFinishText", reportDidNotFinishText),
    ("analysisPythonFailed", analysisPythonFailed),
    ("analysisInterrupted", analysisInterrupted),
    ("analysisBadResult", analysisBadResult),
    ("showCode", showCode),
    ("hideCode", hideCode),
    ("copyCode", copyCode),
    ("codeCopied", codeCopied),
    ("codeCopyFailed", codeCopyFailed),
    ("downloadNotebook", downloadNotebook),
    ("downloadNotebookTitle", downloadNotebookTitle),
    ("downloadCode", downloadCode),
    ("codeNote", codeNote),
    ("codeLabel", codeLabel),
    ("codeLanguage", codeLanguage),
    ("rustNote", rustNote),
    ("rustLabel", rustLabel),
    ("downloadRust", downloadRust),
    ("rustNoProgram", rustNoProgram),
    ("rustSources", rustSources),
    ("rustLoading", rustLoading),
    ("rustLoadFailed", rustLoadFailed),
    ("explainTitle", explainTitle),
    ("plainTitle", plainTitle),
    ("learnMore", learnMore),
    ("learnAboutTool", learnAboutTool),
    ("opensInNewTab", opensInNewTab),
    ("dialogLearn", dialogLearn),
    ("formulasLink", formulasLink),
    ("normalityVariable", normalityVariable),
    ("graphSeries", graphSeries),
    ("graphWhiskers", graphWhiskers),
    ("ccTest1", ccTest1),
    ("ccTest2", ccTest2),
    ("ccTest3", ccTest3),
    ("ccTest4", ccTest4),
    ("ccTest5", ccTest5),
    ("ccTest6", ccTest6),
    ("ccTest7", ccTest7),
    ("ccTest8", ccTest8),
    ("ccTestNumber", ccTestNumber),
    ("reportTitle", reportTitle),
    ("reportUntitled", reportUntitled),
    ("reportContents", reportContents),
    ("reportPreview", reportPreview),
    ("reportCover", reportCover),
    ("reportData", reportData),
    ("reportColumns", reportColumns),
    ("reportColumnsOne", reportColumnsOne),
    ("reportRows", reportRows),
    ("reportRowsOne", reportRowsOne),
    ("reportDataHeading", reportDataHeading),
    ("reportDataCut", reportDataCut),
    ("reportTable", reportTable),
    ("reportTables", reportTables),
    ("reportGraphs", reportGraphs),
    ("reportCode", reportCode),
    ("reportPreparedBy", reportPreparedBy),
    ("reportPrepared", reportPrepared),
    ("reportProjectFile", reportProjectFile),
    ("reportMadeWith", reportMadeWith),
    ("reportPage", reportPage),
    ("reportPaper", reportPaper),
    ("reportPaperAuto", reportPaperAuto),
    ("reportPaperLetter", reportPaperLetter),
    ("reportPaperA4", reportPaperA4),
    ("reportDownload", reportDownload),
    ("reportPdf", reportPdf),
    ("reportHtml", reportHtml),
    ("reportMarkdown", reportMarkdown),
    ("reportZip", reportZip),
    ("reportZipTitle", reportZipTitle),
    ("reportPrint", reportPrint),
    ("reportReset", reportReset),
    ("reportNothing", reportNothing),
    ("reportItemFiles", reportItemFiles),
    ("reportDownloadItem", reportDownloadItem),
    ("reportGraphOf", reportGraphOf),
    ("reportTableOf", reportTableOf),
    ("reportTableNamed", reportTableNamed),
    ("reportCodeOf", reportCodeOf),
    ("reportTheData", reportTheData),
    ("reportBusy", reportBusy),
    ("reportDone", reportDone),
    ("reportFailed", reportFailed),
    ("reportPdfNote", reportPdfNote),
    ("reportSettingsSaved", reportSettingsSaved),
    ("dataStaysLocal", dataStaysLocal),
    ("build", build),
    ("updateReady", updateReady),
    ("updateReload", updateReload),
    ("updateReloadTitle", updateReloadTitle),
    ("updateCheck", updateCheck),
    ("updateCheckTitle", updateCheckTitle),
    ("updateChecking", updateChecking),
    ("updateDownloading", updateDownloading),
    ("updateLatest", updateLatest),
    ("updateFailed", updateFailed),
    ("capNormalTitle", capNormalTitle),
    ("capNonnormalTitle", capNonnormalTitle),
    ("capAutomatedTitle", capAutomatedTitle),
    ("capNonparametricTitle", capNonparametricTitle),
    ("capBetweenWithinTitle", capBetweenWithinTitle),
    ("capBatchTitle", capBatchTitle),
    ("capBinomialTitle", capBinomialTitle),
    ("capPoissonTitle", capPoissonTitle),
    ("distNormal", distNormal),
    ("distLognormal", distLognormal),
    ("distExponential", distExponential),
    ("distWeibull", distWeibull),
    ("distGamma", distGamma),
    ("distBeta", distBeta),
    ("distUniform", distUniform),
    ("distT", distT),
    ("distChiSquare", distChiSquare),
    ("distF", distF),
    ("distBinomial", distBinomial),
    ("distPoisson", distPoisson),
    ("distInteger", distInteger),
    ("distIntegerShort", distIntegerShort),
    ("paramMean", paramMean),
    ("paramSd", paramSd),
    ("paramLocation", paramLocation),
    ("paramScale", paramScale),
    ("paramShape", paramShape),
    ("paramThreshold", paramThreshold),
    ("paramA", paramA),
    ("paramB", paramB),
    ("paramLower", paramLower),
    ("paramUpper", paramUpper),
    ("paramDf", paramDf),
    ("paramDf1", paramDf1),
    ("paramDf2", paramDf2),
    ("paramTrials", paramTrials),
    ("paramProbability", paramProbability),
    ("paramMinimum", paramMinimum),
    ("paramMaximum", paramMaximum),
    ("distHintLognormal", distHintLognormal),
    ("distHintExponential", distHintExponential),
    ("distHintWeibull", distHintWeibull),
    ("distHintGamma", distHintGamma),
    ("distHintBeta", distHintBeta),
    ("distHintBinomial", distHintBinomial),
    ("distHintPoisson", distHintPoisson),
    ("distHintInteger", distHintInteger),
    ("distribution", distribution),
    ("paramPositive", paramPositive),
    ("paramProbabilityRange", paramProbabilityRange),
    ("paramCount", paramCount),
    ("paramWhole", paramWhole),
    ("paramReal", paramReal),
    ("paramUniformOrder", paramUniformOrder),
    ("paramIntegerOrder", paramIntegerOrder),
    ("randomRows", randomRows),
    ("randomColumns", randomColumns),
    ("randomName", randomName),
    ("randomNameHint", randomNameHint),
    ("randomSeed", randomSeed),
    ("randomSeedHint", randomSeedHint),
    ("randomSizeInvalid", randomSizeInvalid),
    ("randomTooLarge", randomTooLarge),
    ("randomSeedInvalid", randomSeedInvalid),
    ("randomPreview", randomPreview),
    ("logRandom", logRandom),
    ("logRandomColumns", logRandomColumns),
    ("probCalculate", probCalculate),
    ("probDensity", probDensity),
    ("probMass", probMass),
    ("probCumulative", probCumulative),
    ("probInverse", probInverse),
    ("probInput", probInput),
    ("probTyped", probTyped),
    ("probColumn", probColumn),
    ("probValuesX", probValuesX),
    ("probValuesP", probValuesP),
    ("probValuesHint", probValuesHint),
    ("probValuesInvalid", probValuesInvalid),
    ("probProbabilitiesInvalid", probProbabilitiesInvalid),
    ("probInputColumn", probInputColumn),
    ("probNoColumns", probNoColumns),
    ("probColumnDensity", probColumnDensity),
    ("probColumnMass", probColumnMass),
    ("probColumnCumulative", probColumnCumulative),
    ("probColumnInverse", probColumnInverse),
    ("probResultDensity", probResultDensity),
    ("probResultMass", probResultMass),
    ("probResultCumulative", probResultCumulative),
    ("probResultInverse", probResultInverse),
    ("probResultInverseDiscrete", probResultInverseDiscrete),
    ("probResultNone", probResultNone),
    ("logProbability", logProbability),
    ("logProbabilityColumn", logProbabilityColumn),
    ("probWhatDensity", probWhatDensity),
    ("probWhatMass", probWhatMass),
    ("probWhatCumulative", probWhatCumulative),
    ("probWhatInverse", probWhatInverse),
];
