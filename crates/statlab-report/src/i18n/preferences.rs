//! The words of preferences, dialogs that remember and the command history (P10).
#![allow(non_upper_case_globals)]

use super::Localized;

const fn w(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

// ---- Dialogs that remember --------------------------------------------------------------------

pub const reset: Localized = w("Reset", "Restablecer");
pub const resetTitle: Localized = w("Put back the settings this dialog starts with", "Volver a los ajustes con que empieza este diálogo");
pub const update: Localized = w("Update result", "Actualizar resultado");
pub const addNew: Localized = w("Add as new result", "Agregar como resultado nuevo");
pub const editSettings: Localized = w("Edit settings…", "Editar ajustes…");
pub const editSettingsOf: Localized = w("Edit the settings of {title}", "Editar los ajustes de {title}");
pub const missingColumns: Localized = w(
    "This result reads columns the worksheet no longer has ({columns}), so the dialog starts from its usual settings.",
    "Este resultado lee columnas que la hoja de trabajo ya no tiene ({columns}), así que el diálogo empieza con sus ajustes habituales.",
);
pub const unreadSettings: Localized = w(
    "StatLab cannot use this result’s saved settings, so the dialog starts from its usual ones.",
    "StatLab no puede usar los ajustes guardados de este resultado, así que el diálogo empieza con los habituales.",
);
pub const edited: Localized = w("The result was updated with its new settings.", "El resultado se actualizó con sus ajustes nuevos.");

// ---- File › Preferences -----------------------------------------------------------------------

pub const preferencesTitle: Localized = w("Preferences", "Preferencias");
pub const groupLook: Localized = w("Language and appearance", "Idioma y apariencia");
pub const language: Localized = w("Language", "Idioma");
pub const theme: Localized = w("Theme", "Tema");
pub const themeSystem: Localized = w("As your system", "Como el sistema");
pub const themeLight: Localized = w("Light", "Claro");
pub const themeDark: Localized = w("Dark", "Oscuro");
pub const textSize: Localized = w("Text size", "Tamaño del texto");
pub const groupWriting: Localized = w("Numbers and dates", "Números y fechas");
pub const decimal: Localized = w("Decimal separator", "Separador decimal");
pub const dates: Localized = w("Order of dates", "Orden de las fechas");
pub const byBrowser: Localized = w("As your browser: {choice}", "Como el navegador: {choice}");
pub const groupDialogs: Localized = w("What dialogs offer", "Lo que ofrecen los diálogos");
pub const welcome: Localized =
    w("Show the welcome page each time StatLab opens", "Mostrar la página de bienvenida cada vez que se abre StatLab");
pub const remember: Localized = w("Remember each dialog’s last settings", "Recordar los últimos ajustes de cada diálogo");
pub const rememberHint: Localized = w(
    "A command opens with the settings it last ran with in this project, while its columns are there.",
    "Un comando se abre con los ajustes con que se ejecutó por última vez en este proyecto, mientras sus columnas estén.",
);
pub const level: Localized = w("Confidence level", "Nivel de confianza");
pub const offersHint: Localized = w(
    "What a dialog offers first. Results and recipes keep the level they have.",
    "Lo que un diálogo ofrece primero. Los resultados y las recetas conservan el nivel que tienen.",
);
pub const tests: Localized =
    w("Tests for special causes, ticked in a new control chart", "Pruebas de causas especiales, marcadas en una gráfica de control nueva");
pub const groupReports: Localized = w("Reports and notes", "Reportes y notas");
pub const paper: Localized = w("Paper size", "Tamaño del papel");
pub const paperAuto: Localized = w("As your region", "Según la región");
pub const paperHint: Localized =
    w("For the reports of projects that do not choose their own.", "Para los reportes de los proyectos que no eligen el suyo.");
pub const keptHere: Localized = w(
    "Preferences stay in this browser. They are not part of the project file.",
    "Las preferencias se quedan en este navegador. No forman parte del archivo del proyecto.",
);
pub const resetPreferencesTitle: Localized = w(
    "Put back what StatLab starts with, except the language and your name",
    "Volver a lo que StatLab trae de inicio, salvo el idioma y tu nombre",
);
pub const save: Localized = w("Save", "Guardar");

// ---- File › Command history -------------------------------------------------------------------

pub const historyIntro: Localized = w(
    "What you ran since you opened this project, in order. Tick the commands to run them again on the worksheet as it is now, or to save them as a recipe: a script that repeats this work on new data.",
    "Lo que ejecutaste desde que abriste este proyecto, en orden. Marca los comandos para volver a ejecutarlos en la hoja de trabajo como está ahora, o para guardarlos como receta: un guion que repite este trabajo con datos nuevos.",
);
pub const historyEmpty: Localized = w(
    "Nothing yet. The commands you run from the Data, Calc, Stat and Graph menus are listed here.",
    "Todavía nada. Aquí aparecen los comandos que ejecutas en los menús Datos, Calc, Estadísticas y Gráfica.",
);
pub const historyCommands: Localized = w("Commands", "Comandos");
pub const historyAll: Localized = w("Tick all", "Marcar todos");
pub const historyNone: Localized = w("Tick none", "No marcar ninguno");
pub const historyByHandOne: Localized = w("1 change made by hand in the worksheet", "1 cambio hecho a mano en la hoja de trabajo");
pub const historyByHand: Localized =
    w("{count} changes made by hand in the worksheet", "{count} cambios hechos a mano en la hoja de trabajo");
pub const historyNotStep: Localized = w("not in a script", "no entra en un guion");
pub const historyUndone: Localized = w("undone", "deshecho");
pub const historyReplaced: Localized = w("its settings were changed later", "sus ajustes se cambiaron después");
pub const historyLeavesOut: Localized = w(
    "A script leaves out what was typed, pasted, imported, or inserted and deleted as rows and columns, and the designs and run sheets you created. If later commands need those columns, make sure the worksheet has them before you run the script.",
    "Un guion no incluye lo que se escribió, pegó o importó, las filas y columnas que se insertaron o eliminaron, ni los diseños y hojas de corridas que creaste. Si los comandos siguientes necesitan esas columnas, asegúrate de que la hoja de trabajo las tenga antes de ejecutar el guion.",
);
pub const historyTooMany: Localized = w(
    "A recipe holds up to {max} commands and {count} are ticked. Untick some.",
    "Una receta admite hasta {max} comandos y hay {count} marcados. Desmarca algunos.",
);
pub const historyRunOne: Localized = w("Run 1 command again", "Volver a ejecutar 1 comando");
pub const historyRun: Localized = w("Run {count} commands again", "Volver a ejecutar {count} comandos");
pub const historyRunNone: Localized = w("Run again", "Volver a ejecutar");
pub const historySave: Localized = w("Save as recipe…", "Guardar como receta…");
pub const historyLogOne: Localized = w("Ran 1 command again.", "Se volvió a ejecutar 1 comando.");
pub const historyLog: Localized = w("Ran {count} commands again.", "Se volvieron a ejecutar {count} comandos.");
