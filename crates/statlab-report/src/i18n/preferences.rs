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
pub const addNew: Localized = w("Add as new result", "Añadir como resultado nuevo");
pub const editSettings: Localized = w("Edit settings…", "Editar ajustes…");
pub const editSettingsOf: Localized = w("Edit the settings of {title}", "Editar los ajustes de {title}");
pub const missingColumns: Localized = w(
    "This result reads columns the worksheet no longer has ({columns}), so the dialog starts from its usual settings.",
    "Este resultado lee columnas que la hoja de datos ya no tiene ({columns}), así que el diálogo empieza con sus ajustes habituales.",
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
pub const resetPreferencesTitle: Localized =
    w("Put back what StatLab starts with, except the language and your name", "Volver a lo que StatLab trae de inicio, salvo el idioma y tu nombre");
pub const save: Localized = w("Save", "Guardar");
