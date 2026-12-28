//! The words of the Beta label and Help › Report a problem.
#![allow(non_upper_case_globals)]

use super::Localized;

const fn w(en: &'static str, es: &'static str) -> Localized {
    Localized { en, es }
}

pub const betaLabel: Localized = w("Beta", "Beta");
pub const betaTitle: Localized = w("Beta: what it means, and how to report a problem", "Beta: qué significa y cómo reportar un problema");
pub const button: Localized = w("Report a problem", "Reportar un problema");
pub const beta: Localized = w(
    "StatLab is in beta: it works and its numbers are checked against published answers, but you may still find mistakes. Before an important decision, check the result a second way, and tell us about anything that looks wrong.",
    "StatLab está en beta: funciona y sus números se comprueban con respuestas publicadas, pero todavía puedes encontrar errores. Antes de una decisión importante, comprueba el resultado por otro medio, y cuéntanos lo que te parezca mal.",
);
pub const what: Localized = w("What went wrong?", "¿Qué salió mal?");
pub const whatHint: Localized =
    w("What you did, what you expected and what happened instead.", "Qué hiciste, qué esperabas y qué pasó en su lugar.");
pub const sent: Localized = w("These details go with your report:", "Estos datos acompañan tu reporte:");
pub const details: Localized =
    w("Build: {build}\nBrowser: {browser}\nLanguage: {language}", "Versión: {build}\nNavegador: {browser}\nIdioma: {language}");
pub const privacy: Localized = w(
    "Nothing from your worksheet is included, and nothing is sent until you send it yourself. Reports on GitHub are public and need a free account, so leave out confidential data.",
    "No se incluye nada de tu hoja de trabajo, y nada se envía hasta que tú lo envíes. Los reportes en GitHub son públicos y piden una cuenta gratuita, así que no pongas datos confidenciales.",
);
pub const openGithub: Localized = w("Continue on GitHub", "Continuar en GitHub");
