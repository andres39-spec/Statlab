// The words of the command line (src/node/cli.ts): its help, its messages and its errors. They are
// bundled with the command line, never with the app.
import type { Localized } from './i18n'

export const cli = {
  cliHelp: {
    en: `StatLab {version}: runs StatLab recipes on data files and writes the reports, on your computer.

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
  claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab.tgz mcp
  codex mcp add statlab -- npx -y https://statlab.cc/cli/statlab.tgz mcp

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
The data never leaves your computer. The first run downloads the Python packages StatLab uses
(NumPy and SciPy, checked against Pyodide's lock file) into {cache};
set STATLAB_CACHE to keep them elsewhere.
More: https://statlab.cc/learn/recipes/`,
    es: `StatLab {version}: ejecuta recetas de StatLab sobre archivos de datos y escribe los reportes, en tu computadora.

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
  claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab.tgz mcp --lang es
  codex mcp add statlab -- npx -y https://statlab.cc/cli/statlab.tgz mcp --lang es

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
Los datos nunca salen de tu computadora. La primera ejecución descarga los paquetes de Python que usa StatLab
(NumPy y SciPy, verificados contra el archivo de bloqueo de Pyodide) en {cache};
define STATLAB_CACHE para guardarlos en otro lugar.
Más: https://statlab.cc/es/aprende/recetas/`,
  },
  cliVersion: { en: 'StatLab command line {version} (build {build})', es: 'Línea de comandos de StatLab {version} (compilación {build})' },
  cliHelpHint: { en: 'Run “statlab help” to see how to use it.', es: 'Ejecuta “statlab help” para ver cómo se usa.' },

  // ---- Reading the command ----
  cliUnknownCommand: { en: 'There is no command “{command}”.', es: 'No hay un comando “{command}”.' },
  cliNoCommand: { en: 'Name a command: run, check, ai-file or mcp.', es: 'Indica un comando: run, check, ai-file o mcp.' },
  cliUnknownOption: { en: 'There is no option “{option}”.', es: 'No hay una opción “{option}”.' },
  cliOptionValue: { en: 'The option {option} needs a value.', es: 'La opción {option} necesita un valor.' },
  cliNeedsFiles: {
    en: '“statlab {command}” needs a recipe file, and a data file unless the recipe brings its own data.',
    es: '“statlab {command}” necesita un archivo de receta, y un archivo de datos salvo que la receta traiga sus propios datos.',
  },
  cliExtraArgument: { en: 'Unexpected argument “{argument}”.', es: 'Argumento inesperado: “{argument}”.' },
  cliBadLang: { en: 'The language must be en or es, not “{value}”.', es: 'El idioma debe ser en o es, no “{value}”.' },
  cliBadPaper: { en: 'The paper size must be letter or a4, not “{value}”.', es: 'El tamaño de papel debe ser letter o a4, no “{value}”.' },
  cliBadLocale: { en: '“{value}” isn’t a locale such as en-US or es-MX.', es: '“{value}” no es un locale como en-US o es-MX.' },
  cliBadOutput: {
    en: 'StatLab can’t write “{file}”: name a .pdf, .html, .md, .zip, .statlab or .ipynb file.',
    es: 'StatLab no puede escribir “{file}”: indica un archivo .pdf, .html, .md, .zip, .statlab o .ipynb.',
  },
  cliAiOutput: {
    en: 'The file for AI assistants is Markdown, so “{file}” should end in .md.',
    es: 'El archivo para asistentes de IA es Markdown, así que “{file}” debe terminar en .md.',
  },
  cliOutputIsInput: {
    en: 'Writing “{file}” would replace one of the files StatLab reads. Choose another name.',
    es: 'Escribir “{file}” reemplazaría uno de los archivos que StatLab lee. Elige otro nombre.',
  },
  cliNotForCommand: { en: 'The option {option} isn’t used by “statlab {command}”.', es: 'La opción {option} no se usa con “statlab {command}”.' },

  // ---- Reading the files ----
  cliCantRead: { en: 'StatLab couldn’t read “{file}” ({detail}).', es: 'StatLab no pudo leer “{file}” ({detail}).' },
  cliCantWrite: { en: 'StatLab couldn’t write “{file}” ({detail}).', es: 'StatLab no pudo escribir “{file}” ({detail}).' },
  cliDataKind: {
    en: 'StatLab reads data from .csv, .tsv, .txt and .xlsx files and .statlab projects, not “{file}”.',
    es: 'StatLab lee datos de archivos .csv, .tsv, .txt y .xlsx y de proyectos .statlab, no “{file}”.',
  },
  cliNoSheet: { en: 'The workbook has no sheet named “{sheet}”. Its sheets: {sheets}.', es: 'El libro no tiene una hoja llamada “{sheet}”. Sus hojas: {sheets}.' },
  cliSheetOption: { en: 'Only Excel workbooks have sheets, and “{file}” isn’t one.', es: 'Solo los libros de Excel tienen hojas, y “{file}” no es uno.' },
  cliNewerProject: {
    en: '{name} was saved by a newer version of StatLab. Update the command line (npm install -g https://statlab.cc/cli/statlab.tgz) and try again.',
    es: '{name} se guardó con una versión más nueva de StatLab. Actualiza la línea de comandos (npm install -g https://statlab.cc/cli/statlab.tgz) y vuelve a intentarlo.',
  },
  cliRecipeProblem: { en: '{file} isn’t a recipe StatLab can run. {problem}', es: '{file} no es una receta que StatLab pueda ejecutar. {problem}' },
  cliRecipeIsProject: {
    en: 'It’s a StatLab project: give it as the data file, after the recipe.',
    es: 'Es un proyecto de StatLab: dalo como archivo de datos, después de la receta.',
  },
  cliRecipeNewer: {
    en: 'It needs a newer StatLab (recipe version {version}). Update the command line: npm install -g https://statlab.cc/cli/statlab.tgz',
    es: 'Necesita un StatLab más nuevo (receta versión {version}). Actualiza la línea de comandos: npm install -g https://statlab.cc/cli/statlab.tgz',
  },
  cliNeedsData: {
    en: '{file} brings no data of its own: give a data file after it.',
    es: '{file} no trae datos propios: da un archivo de datos después de ella.',
  },
  cliDataTwice: {
    en: '{file} brings its own data, so it takes no data file.',
    es: '{file} trae sus propios datos, así que no lleva archivo de datos.',
  },
  cliRecipeData: { en: 'the recipe’s data', es: 'los datos de la receta' },
  cliDataProblems: { en: 'The recipe’s data has problems:', es: 'Los datos de la receta tienen problemas:' },
  cliDataRowsOne: { en: '{file}: 1 row of {columns}', es: '{file}: 1 fila de {columns}' },
  cliDataRows: { en: '{file}: {rows} rows of {columns}', es: '{file}: {rows} filas de {columns}' },
  cliNoColumns: { en: '{file} holds no data.', es: '{file} no tiene datos.' },

  // ---- Checking and running ----
  cliRecipe: { en: 'Recipe {name}', es: 'Receta {name}' },
  cliUnnamedRecipe: { en: 'Recipe from {file}', es: 'Receta de {file}' },
  cliStepsReadyOne: { en: 'The step is ready.', es: 'El paso está listo.' },
  cliStepsReady: { en: 'All {count} steps are ready.', es: 'Los {count} pasos están listos.' },
  cliStepsSome: { en: '{ready} of {count} steps are ready.', es: '{ready} de {count} pasos están listos.' },
  cliNoAnalyses: { en: 'The recipe has no analyses to run, only data or notes.', es: 'La receta no tiene análisis por ejecutar, solo datos o notas.' },
  cliNote: { en: 'Note', es: 'Nota' },
  cliNothingRan: {
    en: 'Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again.',
    es: 'No se ejecutó nada. Corrige los pasos marcados con ✕ en la receta, o los datos, y vuelve a intentarlo.',
  },
  cliDownloading: {
    en: 'Downloading the Python packages StatLab uses, this time only…',
    es: 'Descargando los paquetes de Python que usa StatLab, solo esta vez…',
  },
  cliDownloadFailed: {
    en: 'StatLab couldn’t download the Python packages it uses ({detail}). Check the internet connection, or set STATLAB_CACHE to a folder that already holds them.',
    es: 'StatLab no pudo descargar los paquetes de Python que usa ({detail}). Revisa la conexión a internet, o define STATLAB_CACHE con una carpeta que ya los tenga.',
  },
  cliStarting: { en: 'Starting Python…', es: 'Iniciando Python…' },
  cliEngineFailed: { en: 'StatLab couldn’t start Python ({detail}).', es: 'StatLab no pudo iniciar Python ({detail}).' },
  cliFailedSome: {
    en: '{failed} of {count} analyses failed; the report says why.',
    es: '{failed} de {count} análisis fallaron; el reporte dice por qué.',
  },
  cliWrote: { en: 'Wrote {file}', es: 'Se escribió {file}' },

  // ---- statlab mcp: what its tools answer ----
  mcpStarted: {
    en: 'StatLab’s MCP server is running: an AI app talks to it on this terminal’s input and output. Stop it with Ctrl+C.',
    es: 'El servidor MCP de StatLab está en marcha: una app de IA le habla por la entrada y salida de esta terminal. Detenlo con Ctrl+C.',
  },
  mcpArgument: { en: '“{name}” must be {expected}.', es: '“{name}” debe ser {expected}.' },
  mcpNeedRecipe: {
    en: 'Give the recipe as "recipe" (the JSON object, or its text) or as "recipe_file" (the path of a .json file).',
    es: 'Da la receta como "recipe" (el objeto JSON, o su texto) o como "recipe_file" (la ruta de un archivo .json).',
  },
  mcpReport: { en: 'What the report says (graphs by their titles):', es: 'Lo que dice el reporte (las gráficas por su título):' },
  mcpCut: {
    en: '[The report goes on; the files written hold all of it.]',
    es: '[El reporte sigue; los archivos escritos lo tienen completo.]',
  },
  mcpFile: { en: '{file}: {rows} rows', es: '{file}: {rows} filas' },
} satisfies Record<string, Localized>
