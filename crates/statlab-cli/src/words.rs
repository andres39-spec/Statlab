//! The words of the command line: its help, its messages and its errors (v1's
//! `src/i18n/cliStrings.ts`, key for key, with its names). Since R7 the command line runs every
//! analysis in Rust, so the words about downloading and starting Python are gone, and the help
//! says nothing is downloaded.
#![allow(non_upper_case_globals)]

use statlab_report::i18n::Localized;

pub const cliHelp: Localized = Localized {
    en: r#"StatLab {version}: runs StatLab recipes on data files and writes the reports, on your computer.

Usage:
  statlab run <recipe> [<data>] [options]    Run a recipe's steps on the data and write the report
  statlab check <recipe> [<data>] [options]  Check every step against the data, without running it
  statlab ai-file [<data>] [options]         Write the file for AI assistants, with the data's column names
  statlab mcp [options]                      Serve StatLab's tools to an AI app on this computer (MCP)
  statlab help                               Show this help
  statlab --version                          Show the version

A recipe is a .json file from File › Save recipe, or an AI assistant's answer. A recipe that
brings its own data (an AI assistant's project) needs no data file.
Data files: .csv, .tsv or .txt (the delimiter, decimal mark, dates and column names are detected),
.xlsx (the first sheet, or --sheet), or a .statlab project (its worksheet; run adds to its results).

To give an AI app StatLab's tools, add this command to it as an MCP server, such as:
  claude mcp add statlab -- npx -y {tarball} mcp
  codex mcp add statlab -- npx -y {tarball} mcp

Options:
  -o, --out <file>   A file to write; give it more than once for several. By its extension:
                     .pdf, .html or .md for the report, .zip for the report with its parts,
                     .statlab for the project, .ipynb for the results' Python code.
                     run writes <data name>.pdf when no --out is given (or <recipe name>.pdf
                     when the recipe brings its data); ai-file, {aiFile}.
  --title <text>     The report's title (by default, the recipe's name)
  --sheet <name>     The Excel sheet to read
  --header           The first row holds column names
  --no-header        The first row is data
  --lang <en|es>     The language of the report and of these messages
  --locale <tag>     Number and date formats, such as en-US or es-MX
  --paper <size>     letter or a4 (by default, from the locale)
  --statistics       ai-file: add each column's summary statistics
  -q, --quiet        Show only problems

Exit status: 0 when every step ran, 1 when a step or the recipe's data is not ready or a step
failed, 2 for any other problem.
The data never leaves your computer, and nothing is downloaded: every analysis runs here.
More: https://statlab.cc/learn/recipes/"#,
    es: r#"StatLab {version}: ejecuta recetas de StatLab sobre archivos de datos y escribe los reportes, en tu computadora.

Uso:
  statlab run <receta> [<datos>] [opciones]    Ejecuta los pasos de una receta sobre los datos y escribe el reporte
  statlab check <receta> [<datos>] [opciones]  Revisa cada paso contra los datos, sin ejecutarlo
  statlab ai-file [<datos>] [opciones]         Escribe el archivo para asistentes de IA, con los nombres de columna de los datos
  statlab mcp [opciones]                       Ofrece las herramientas de StatLab a una app de IA de esta computadora (MCP)
  statlab help                                 Muestra esta ayuda
  statlab --version                            Muestra la versión

Una receta es un archivo .json de Archivo › Guardar receta, o la respuesta de un asistente de IA. Una receta
que trae sus propios datos (el proyecto de un asistente de IA) no necesita archivo de datos.
Archivos de datos: .csv, .tsv o .txt (se detectan el delimitador, el separador decimal, las fechas y los nombres
de columna), .xlsx (la primera hoja, o --sheet) o un proyecto .statlab (su hoja de trabajo; run agrega a sus resultados).

Para darle las herramientas de StatLab a una app de IA, agrega este comando como servidor MCP, por ejemplo:
  claude mcp add statlab -- npx -y {tarball} mcp --lang es
  codex mcp add statlab -- npx -y {tarball} mcp --lang es

Opciones:
  -o, --out <archivo>  Un archivo por escribir; dalo más de una vez para varios. Según su extensión:
                       .pdf, .html o .md para el reporte, .zip para el reporte con sus partes,
                       .statlab para el proyecto, .ipynb para el código de Python de los resultados.
                       Sin --out, run escribe <nombre de los datos>.pdf (o <nombre de la receta>.pdf
                       si la receta trae sus datos); ai-file, {aiFile}.
  --title <texto>      El título del reporte (por omisión, el nombre de la receta)
  --sheet <nombre>     La hoja de Excel por leer
  --header             La primera fila tiene los nombres de columna
  --no-header          La primera fila son datos
  --lang <en|es>       El idioma del reporte y de estos mensajes
  --locale <etiqueta>  Formatos de números y fechas, como en-US o es-MX
  --paper <tamaño>     letter (carta) o a4 (por omisión, según el locale)
  --statistics         ai-file: agrega las estadísticas de resumen de cada columna
  -q, --quiet          Muestra solo los problemas

Estado de salida: 0 cuando todos los pasos se ejecutaron, 1 cuando un paso o los datos de la receta no están
listos o un paso falló, 2 para cualquier otro problema.
Los datos nunca salen de tu computadora, y no se descarga nada: cada análisis se ejecuta aquí.
Más: https://statlab.cc/es/aprende/recetas/"#,
};
pub const cliVersion: Localized = Localized {
    en: "StatLab command line {version} (build {build})",
    es: "Línea de comandos de StatLab {version} (compilación {build})",
};
pub const cliHelpHint: Localized =
    Localized { en: "Run “statlab help” to see how to use it.", es: "Ejecuta “statlab help” para ver cómo se usa." };
pub const cliUnknownCommand: Localized = Localized { en: "There is no command “{command}”.", es: "No hay un comando “{command}”." };
pub const cliNoCommand: Localized =
    Localized { en: "Name a command: run, check, ai-file or mcp.", es: "Indica un comando: run, check, ai-file o mcp." };
pub const cliUnknownOption: Localized = Localized { en: "There is no option “{option}”.", es: "No hay una opción “{option}”." };
pub const cliOptionValue: Localized = Localized { en: "The option {option} needs a value.", es: "La opción {option} necesita un valor." };
pub const cliNeedsFiles: Localized = Localized {
    en: "“statlab {command}” needs a recipe file, and a data file unless the recipe brings its own data.",
    es: "“statlab {command}” necesita un archivo de receta, y un archivo de datos salvo que la receta traiga sus propios datos.",
};
pub const cliExtraArgument: Localized =
    Localized { en: "Unexpected argument “{argument}”.", es: "Argumento inesperado: “{argument}”." };
pub const cliBadLang: Localized =
    Localized { en: "The language must be en or es, not “{value}”.", es: "El idioma debe ser en o es, no “{value}”." };
pub const cliBadPaper: Localized = Localized {
    en: "The paper size must be letter or a4, not “{value}”.",
    es: "El tamaño de papel debe ser letter o a4, no “{value}”.",
};
pub const cliBadLocale: Localized =
    Localized { en: "“{value}” isn’t a locale such as en-US or es-MX.", es: "“{value}” no es un locale como en-US o es-MX." };
pub const cliBadOutput: Localized = Localized {
    en: "StatLab can’t write “{file}”: name a .pdf, .html, .md, .zip, .statlab or .ipynb file.",
    es: "StatLab no puede escribir “{file}”: indica un archivo .pdf, .html, .md, .zip, .statlab o .ipynb.",
};
pub const cliAiOutput: Localized = Localized {
    en: "The file for AI assistants is Markdown, so “{file}” should end in .md.",
    es: "El archivo para asistentes de IA es Markdown, así que “{file}” debe terminar en .md.",
};
pub const cliOutputIsInput: Localized = Localized {
    en: "Writing “{file}” would replace one of the files StatLab reads. Choose another name.",
    es: "Escribir “{file}” reemplazaría uno de los archivos que StatLab lee. Elige otro nombre.",
};
pub const cliNotForCommand: Localized = Localized {
    en: "The option {option} isn’t used by “statlab {command}”.",
    es: "La opción {option} no se usa con “statlab {command}”.",
};
pub const cliCantRead: Localized =
    Localized { en: "StatLab couldn’t read “{file}” ({detail}).", es: "StatLab no pudo leer “{file}” ({detail})." };
pub const cliCantWrite: Localized =
    Localized { en: "StatLab couldn’t write “{file}” ({detail}).", es: "StatLab no pudo escribir “{file}” ({detail})." };
pub const cliDataKind: Localized = Localized {
    en: "StatLab reads data from .csv, .tsv, .txt and .xlsx files and .statlab projects, not “{file}”.",
    es: "StatLab lee datos de archivos .csv, .tsv, .txt y .xlsx y de proyectos .statlab, no “{file}”.",
};
pub const cliNoSheet: Localized = Localized {
    en: "The workbook has no sheet named “{sheet}”. Its sheets: {sheets}.",
    es: "El libro no tiene una hoja llamada “{sheet}”. Sus hojas: {sheets}.",
};
pub const cliSheetOption: Localized = Localized {
    en: "Only Excel workbooks have sheets, and “{file}” isn’t one.",
    es: "Solo los libros de Excel tienen hojas, y “{file}” no es uno.",
};
pub const cliNewerProject: Localized = Localized {
    en: "{name} was saved by a newer version of StatLab. Update the command line (npm install -g https://statlab.cc/cli/statlab.tgz) and try again.",
    es: "{name} se guardó con una versión más nueva de StatLab. Actualiza la línea de comandos (npm install -g https://statlab.cc/cli/statlab.tgz) y vuelve a intentarlo.",
};
pub const cliRecipeProblem: Localized = Localized {
    en: "{file} isn’t a recipe StatLab can run. {problem}",
    es: "{file} no es una receta que StatLab pueda ejecutar. {problem}",
};
pub const cliRecipeIsProject: Localized = Localized {
    en: "It’s a StatLab project: give it as the data file, after the recipe.",
    es: "Es un proyecto de StatLab: dalo como archivo de datos, después de la receta.",
};
pub const cliRecipeNewer: Localized = Localized {
    en: "It needs a newer StatLab (recipe version {version}). Update the command line: npm install -g https://statlab.cc/cli/statlab.tgz",
    es: "Necesita un StatLab más nuevo (receta versión {version}). Actualiza la línea de comandos: npm install -g https://statlab.cc/cli/statlab.tgz",
};
pub const cliNeedsData: Localized = Localized {
    en: "{file} brings no data of its own: give a data file after it.",
    es: "{file} no trae datos propios: da un archivo de datos después de ella.",
};
pub const cliDataTwice: Localized = Localized {
    en: "{file} brings its own data, so it takes no data file.",
    es: "{file} trae sus propios datos, así que no lleva archivo de datos.",
};
pub const cliRecipeData: Localized = Localized { en: "the recipe’s data", es: "los datos de la receta" };
pub const cliDataProblems: Localized =
    Localized { en: "The recipe’s data has problems:", es: "Los datos de la receta tienen problemas:" };
pub const cliDataRowsOne: Localized = Localized { en: "{file}: 1 row of {columns}", es: "{file}: 1 fila de {columns}" };
pub const cliDataRows: Localized = Localized { en: "{file}: {rows} rows of {columns}", es: "{file}: {rows} filas de {columns}" };
pub const cliDecimalGuessPoint: Localized = Localized {
    en: "{file}: no number shows whether it uses a decimal point or a decimal comma, so numbers such as 1,234 were read with a decimal point, as the locale writes them; if the file uses a decimal comma, run again with --locale es-ES (or another such locale).",
    es: "{file}: ningún número muestra si usa punto o coma decimal, así que números como 1,234 se leyeron con punto decimal, como los escribe el locale; si el archivo usa coma decimal, vuelve a ejecutar con --locale es-ES (u otro locale así).",
};
pub const cliDecimalGuessComma: Localized = Localized {
    en: "{file}: no number shows whether it uses a decimal point or a decimal comma, so numbers such as 1,234 were read with a decimal comma, as the locale writes them; if the file uses a decimal point, run again with --locale en-US (or another such locale).",
    es: "{file}: ningún número muestra si usa punto o coma decimal, así que números como 1,234 se leyeron con coma decimal, como los escribe el locale; si el archivo usa punto decimal, vuelve a ejecutar con --locale en-US (u otro locale así).",
};
pub const cliNoColumns: Localized = Localized { en: "{file} holds no data.", es: "{file} no tiene datos." };
pub const cliRecipe: Localized = Localized { en: "Recipe {name}", es: "Receta {name}" };
pub const cliUnnamedRecipe: Localized = Localized { en: "Recipe from {file}", es: "Receta de {file}" };
pub const cliStepsReadyOne: Localized = Localized { en: "The step is ready.", es: "El paso está listo." };
pub const cliStepsReady: Localized = Localized { en: "All {count} steps are ready.", es: "Los {count} pasos están listos." };
pub const cliStepsSome: Localized = Localized { en: "{ready} of {count} steps are ready.", es: "{ready} de {count} pasos están listos." };
pub const cliNoAnalyses: Localized = Localized {
    en: "The recipe has no analyses to run, only data or notes.",
    es: "La receta no tiene análisis por ejecutar, solo datos o notas.",
};
pub const cliNote: Localized = Localized { en: "Note", es: "Nota" };
pub const cliNothingRan: Localized = Localized {
    en: "Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again.",
    es: "No se ejecutó nada. Corrige los pasos marcados con ✕ en la receta, o los datos, y vuelve a intentarlo.",
};
pub const cliFailedSome: Localized = Localized {
    en: "{failed} of {count} analyses failed; the report says why.",
    es: "{failed} de {count} análisis fallaron; el reporte dice por qué.",
};
pub const cliWrote: Localized = Localized { en: "Wrote {file}", es: "Se escribió {file}" };
pub const mcpStarted: Localized = Localized {
    en: "StatLab’s MCP server is running: an AI app talks to it on this terminal’s input and output. Stop it with Ctrl+C.",
    es: "El servidor MCP de StatLab está en marcha: una app de IA le habla por la entrada y salida de esta terminal. Detenlo con Ctrl+C.",
};
pub const mcpArgument: Localized = Localized { en: "“{name}” must be {expected}.", es: "“{name}” debe ser {expected}." };
pub const mcpNeedRecipe: Localized = Localized {
    en: "Give the recipe as \"recipe\" (the JSON object, or its text) or as \"recipe_file\" (the path of a .json file).",
    es: "Da la receta como \"recipe\" (el objeto JSON, o su texto) o como \"recipe_file\" (la ruta de un archivo .json).",
};
pub const mcpReport: Localized =
    Localized { en: "What the report says (graphs by their titles):", es: "Lo que dice el reporte (las gráficas por su título):" };
pub const mcpCut: Localized = Localized {
    en: "[The report goes on; the files written hold all of it.]",
    es: "[El reporte sigue; los archivos escritos lo tienen completo.]",
};
pub const mcpFile: Localized = Localized { en: "{file}: {rows} rows", es: "{file}: {rows} filas" };

#[cfg(test)]
mod tests {
    use super::*;

    /// Every word of the command line, as `src/i18n/i18n.test.ts` checked v1's `cliStrings.ts`.
    const ALL: &[(&str, &Localized)] = &[
        ("cliHelp", &cliHelp),
        ("cliVersion", &cliVersion),
        ("cliHelpHint", &cliHelpHint),
        ("cliUnknownCommand", &cliUnknownCommand),
        ("cliNoCommand", &cliNoCommand),
        ("cliUnknownOption", &cliUnknownOption),
        ("cliOptionValue", &cliOptionValue),
        ("cliNeedsFiles", &cliNeedsFiles),
        ("cliExtraArgument", &cliExtraArgument),
        ("cliBadLang", &cliBadLang),
        ("cliBadPaper", &cliBadPaper),
        ("cliBadLocale", &cliBadLocale),
        ("cliBadOutput", &cliBadOutput),
        ("cliAiOutput", &cliAiOutput),
        ("cliOutputIsInput", &cliOutputIsInput),
        ("cliNotForCommand", &cliNotForCommand),
        ("cliCantRead", &cliCantRead),
        ("cliCantWrite", &cliCantWrite),
        ("cliDataKind", &cliDataKind),
        ("cliNoSheet", &cliNoSheet),
        ("cliSheetOption", &cliSheetOption),
        ("cliNewerProject", &cliNewerProject),
        ("cliRecipeProblem", &cliRecipeProblem),
        ("cliRecipeIsProject", &cliRecipeIsProject),
        ("cliRecipeNewer", &cliRecipeNewer),
        ("cliNeedsData", &cliNeedsData),
        ("cliDataTwice", &cliDataTwice),
        ("cliRecipeData", &cliRecipeData),
        ("cliDataProblems", &cliDataProblems),
        ("cliDataRowsOne", &cliDataRowsOne),
        ("cliDataRows", &cliDataRows),
        ("cliNoColumns", &cliNoColumns),
        ("cliDecimalGuessPoint", &cliDecimalGuessPoint),
        ("cliDecimalGuessComma", &cliDecimalGuessComma),
        ("cliRecipe", &cliRecipe),
        ("cliUnnamedRecipe", &cliUnnamedRecipe),
        ("cliStepsReadyOne", &cliStepsReadyOne),
        ("cliStepsReady", &cliStepsReady),
        ("cliStepsSome", &cliStepsSome),
        ("cliNoAnalyses", &cliNoAnalyses),
        ("cliNote", &cliNote),
        ("cliNothingRan", &cliNothingRan),
        ("cliFailedSome", &cliFailedSome),
        ("cliWrote", &cliWrote),
        ("mcpStarted", &mcpStarted),
        ("mcpArgument", &mcpArgument),
        ("mcpNeedRecipe", &mcpNeedRecipe),
        ("mcpReport", &mcpReport),
        ("mcpCut", &mcpCut),
        ("mcpFile", &mcpFile),
    ];

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('{').skip(1).filter_map(|rest| rest.split_once('}').map(|(name, _)| name)).collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn every_word_is_in_both_languages_with_the_same_placeholders() {
        let declared =
            include_str!("words.rs").lines().filter(|line| line.starts_with("pub const ") && line.contains(": Localized")).count();
        assert_eq!(ALL.len(), declared, "a word is missing from ALL");
        for (name, word) in ALL {
            assert!(!word.en.trim().is_empty() && !word.es.trim().is_empty(), "{name}");
            assert_eq!(placeholders(word.en), placeholders(word.es), "{name}");
        }
    }
}
