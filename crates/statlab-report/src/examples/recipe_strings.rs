//! The words of recipes and of Help › Examples: v1's `recipes` (`src/i18n/recipeStrings.ts`), key
//! for key, with its names; `src/recipes/aiFile.differential.test.ts` held it to the TypeScript.
#![allow(non_upper_case_globals)]

use crate::i18n::Localized;

// ---- Reading a recipe ----

pub const recipeEmpty: Localized =
    Localized { en: "Paste a recipe, or open a recipe file.", es: "Pega una receta o abre un archivo de receta." };
pub const recipeJson: Localized = Localized {
    en: "StatLab couldn’t read this as a recipe: the JSON has a mistake ({detail}).",
    es: "StatLab no pudo leer esto como receta: el JSON tiene un error ({detail}).",
};
pub const recipeShape: Localized = Localized {
    en: "This isn’t a recipe: a recipe is an object with a list of \"steps\".",
    es: "Esto no es una receta: una receta es un objeto con una lista de pasos (\"steps\").",
};
pub const recipeProject: Localized = Localized {
    en: "This is a StatLab project, not a recipe: open it with File › Open project.",
    es: "Esto es un proyecto de StatLab, no una receta: ábrelo con Archivo › Abrir proyecto.",
};
pub const recipeNewer: Localized = Localized {
    en: "This recipe needs a newer StatLab (recipe version {version}). Reload the page to update StatLab.",
    es: "Esta receta necesita un StatLab más nuevo (receta versión {version}). Recarga la página para actualizar StatLab.",
};
pub const recipeNoSteps: Localized = Localized { en: "The recipe has no steps.", es: "La receta no tiene pasos." };
pub const recipeTooMany: Localized =
    Localized { en: "A recipe has at most {max} steps.", es: "Una receta tiene como máximo {max} pasos." };

// ---- What a step can get wrong ----

pub const recipeNoCommand: Localized = Localized {
    en: "A step needs a \"command\": the id of a StatLab command, such as \"graph.histogram\".",
    es: "Cada paso necesita un \"command\": el identificador de un comando de StatLab, como \"graph.histogram\".",
};
pub const recipeUnknownCommand: Localized =
    Localized { en: "“{command}” is not a StatLab command.", es: "“{command}” no es un comando de StatLab." };
pub const recipePlanned: Localized = Localized {
    en: "“{command}” is planned for phase {phase}; StatLab can’t run it yet.",
    es: "“{command}” llega en la fase {phase}; StatLab todavía no lo puede ejecutar.",
};
pub const recipeNotAnalysis: Localized = Localized {
    en: "“{command}” is a menu command recipes cannot run: they run the Stat and Graph commands and most of the Data and Calc ones.",
    es: "“{command}” es un comando del menú que las recetas no pueden ejecutar: ejecutan los comandos de los menús Estadísticas y Gráfica y casi todos los de Datos y Calc.",
};
pub const recipeStepKey: Localized = Localized {
    en: "A step takes \"command\" and \"settings\", or \"note\" alone, not “{key}”.",
    es: "Un paso lleva \"command\" y \"settings\", o solo \"note\", no “{key}”.",
};
pub const recipeNoteText: Localized =
    Localized { en: "\"note\" must be text, up to 100,000 characters.", es: "\"note\" debe ser texto, de hasta 100 000 caracteres." };
pub const recipeNoColumn: Localized =
    Localized { en: "The worksheet has no column named {names}.", es: "La hoja no tiene una columna llamada {names}." };
pub const recipeNoColumns: Localized =
    Localized { en: "The worksheet has no columns named {names}.", es: "La hoja no tiene columnas llamadas {names}." };
pub const recipeSettingExpected: Localized = Localized { en: "“{path}” must be {expected}.", es: "“{path}” debe ser {expected}." };
pub const recipeSettingMissing: Localized =
    Localized { en: "“{path}” is missing: it takes {expected}.", es: "Falta “{path}”: lleva {expected}." };
pub const recipeSettingUnknown: Localized =
    Localized { en: "“{path}” is not a setting of this command.", es: "“{path}” no es una opción de este comando." };
pub const recipeSettingsObject: Localized = Localized {
    en: "\"settings\" must be an object with the command’s settings, such as { \"columns\": [\"Diameter\"] }.",
    es: "\"settings\" debe ser un objeto con las opciones del comando, como { \"columns\": [\"Diámetro\"] }.",
};
pub const recipeRules: Localized = Localized { en: "These settings don’t go together.", es: "Estas opciones no van juntas." };

// ---- What a Data or Calc step cannot do (P10) ----

pub const recipeNotOnSheet: Localized = Localized {
    en: "This step names a column the worksheet does not have.",
    es: "Este paso nombra una columna que la hoja de trabajo no tiene.",
};
pub const recipeFormula: Localized = Localized { en: "The formula has a mistake: {problem}", es: "La fórmula tiene un error: {problem}" };
pub const recipeConditionOrRows: Localized =
    Localized { en: "Give either “condition” or “rows”, and not both.", es: "Escribe “condition” o “rows”, y no los dos." };
pub const recipeSameColumn: Localized =
    Localized { en: "“values” and “by” must be different columns.", es: "“values” y “by” deben ser columnas distintas." };
pub const recipeNoDates: Localized =
    Localized { en: "The column holds no dates; change its type first.", es: "La columna no tiene fechas; cambia antes su tipo." };
pub const recipeNoNumbers: Localized =
    Localized { en: "The column holds no numbers; change its type first.", es: "La columna no tiene números; cambia antes su tipo." };
pub const recipePattern: Localized = Localized {
    en: "The pattern makes no values, or more than {max}: check “first”, “last” and “step”.",
    es: "El patrón no produce valores, o produce más de {max}: revisa “first”, “last” y “step”.",
};
pub const recipeTooManyValues: Localized = Localized {
    en: "“rows” times “columns” may be at most {max}.",
    es: "“rows” por “columns” puede ser como máximo {max}.",
};
pub const recipeParameters: Localized = Localized {
    en: "The distribution does not take these “values” as its parameters, or they are too large to draw from.",
    es: "La distribución no admite estos “values” como parámetros, o son demasiado grandes para generar valores.",
};

// ---- What a recipe's data can get wrong ----

pub const dataObject: Localized =
    Localized { en: "\"data\" must be { \"columns\": [ … ] }.", es: "\"data\" debe ser { \"columns\": [ … ] }." };
pub const dataKey: Localized =
    Localized { en: "\"data\" takes \"columns\" only, not “{key}”.", es: "\"data\" lleva solo \"columns\", no “{key}”." };
pub const dataNoColumns: Localized = Localized { en: "\"data\" has no columns.", es: "\"data\" no tiene columnas." };
pub const dataTooManyColumns: Localized =
    Localized { en: "\"data\" has more than {max} columns.", es: "\"data\" tiene más de {max} columnas." };
pub const dataTooManyValues: Localized = Localized {
    en: "\"data\" has more than {max} values: open data this large in StatLab first, and run a recipe without \"data\" on it.",
    es: "\"data\" tiene más de {max} valores: abre primero en StatLab datos tan grandes y ejecuta sobre ellos una receta sin \"data\".",
};
pub const dataColumnObject: Localized = Localized {
    en: "Column {column} must be { \"name\": …, \"type\": …, \"values\": [ … ] }.",
    es: "La columna {column} debe ser { \"name\": …, \"type\": …, \"values\": [ … ] }.",
};
pub const dataColumnKey: Localized = Localized {
    en: "Column {column} (“{name}”) takes \"name\", \"type\" and \"values\" only, not “{key}”.",
    es: "La columna {column} (“{name}”) lleva solo \"name\", \"type\" y \"values\", no “{key}”.",
};
pub const dataColumnName: Localized = Localized {
    en: "Column {column} needs a \"name\": text of 1 to {max} characters.",
    es: "La columna {column} necesita un nombre (\"name\"): texto de 1 a {max} caracteres.",
};
pub const dataDuplicateName: Localized = Localized {
    en: "Column {column}: another column is already named “{name}” (names are unique, ignoring case).",
    es: "Columna {column}: otra columna ya se llama “{name}” (los nombres no se repiten, sin distinguir mayúsculas).",
};
pub const dataColumnType: Localized = Localized {
    en: "Column {column} (“{name}”): \"type\" must be \"numeric\", \"text\" or \"date\".",
    es: "Columna {column} (“{name}”): \"type\" debe ser \"numeric\", \"text\" o \"date\".",
};
pub const dataColumnValues: Localized = Localized {
    en: "Column {column} (“{name}”): \"values\" must be a list, one value per row.",
    es: "Columna {column} (“{name}”): \"values\" debe ser una lista, un valor por fila.",
};
pub const dataValue: Localized =
    Localized { en: "Column {column} (“{name}”), row {row}:", es: "Columna {column} (“{name}”), fila {row}:" };
pub const dataExpectNumeric: Localized = Localized {
    en: "a numeric column takes numbers, or null when missing.",
    es: "una columna numérica lleva números, o null cuando falta el valor.",
};
pub const dataExpectText: Localized = Localized {
    en: "a text column takes text, or null when missing.",
    es: "una columna de texto lleva texto, o null cuando falta el valor.",
};
pub const dataExpectDate: Localized = Localized {
    en: "a date column takes dates written as \"YYYY-MM-DD\" or \"YYYY-MM-DD HH:MM\", or null when missing.",
    es: "una columna de fecha lleva fechas escritas como \"AAAA-MM-DD\" o \"AAAA-MM-DD HH:MM\", o null cuando falta el valor.",
};
pub const dataMoreValues: Localized = Localized {
    en: "Column {column} (“{name}”): {count} more values like these.",
    es: "Columna {column} (“{name}”): {count} valores más como estos.",
};

// ---- File › Run recipe ----

pub const runRecipeIntro: Localized = Localized {
    en: "Paste a recipe or a project an AI assistant wrote for you (its whole answer will do), or open the file. StatLab checks every step before it runs anything.",
    es: "Pega una receta o un proyecto que te escribió un asistente de IA (sirve su respuesta completa), o abre el archivo. StatLab revisa cada paso antes de ejecutar nada.",
};
pub const runRecipeData: Localized = Localized { en: "Data", es: "Datos" };
pub const runRecipeDataRowsOne: Localized = Localized { en: "1 row", es: "1 fila" };
pub const runRecipeDataRows: Localized = Localized { en: "{rows} rows", es: "{rows} filas" };
pub const runRecipeNewProject: Localized = Localized {
    en: "This recipe brings its own data, so running it starts a new project with them. If you have unsaved work, StatLab first asks whether to save it.",
    es: "Esta receta trae sus propios datos, así que al ejecutarla empieza un proyecto nuevo con ellos. Si tienes trabajo sin guardar, StatLab primero pregunta si quieres guardarlo.",
};
pub const runRecipeDataProblems: Localized = Localized {
    en: "The recipe’s data has problems, so nothing can run yet. Ask whoever wrote it to fix these:",
    es: "Los datos de la receta tienen problemas, así que todavía no se puede ejecutar nada. Pide a quien la escribió que corrija esto:",
};
pub const runRecipeNote: Localized = Localized { en: "Note", es: "Nota" };
pub const runRecipeStart: Localized = Localized { en: "Start the project", es: "Empezar el proyecto" };
pub const runRecipeStartOne: Localized = Localized { en: "Start the project and run 1 step", es: "Empezar el proyecto y ejecutar 1 paso" };
pub const runRecipeStartAll: Localized =
    Localized { en: "Start the project and run {count} steps", es: "Empezar el proyecto y ejecutar {count} pasos" };
pub const runRecipeStartSome: Localized =
    Localized { en: "Start the project and run {ready} of {count} steps", es: "Empezar el proyecto y ejecutar {ready} de {count} pasos" };
pub const runRecipeText: Localized = Localized { en: "Recipe", es: "Receta" };
pub const runRecipeOpen: Localized = Localized { en: "Open a recipe file…", es: "Abrir un archivo de receta…" };
pub const runRecipeFileKind: Localized = Localized { en: "StatLab recipe", es: "Receta de StatLab" };
pub const runRecipeTextKind: Localized = Localized { en: "Text or Markdown", es: "Texto o Markdown" };
pub const runRecipeTooBig: Localized =
    Localized { en: "This file is too large to be a recipe.", es: "Este archivo es demasiado grande para ser una receta." };
pub const runRecipeUnreadable: Localized = Localized { en: "StatLab couldn’t read this file.", es: "StatLab no pudo leer este archivo." };
pub const runRecipeSteps: Localized = Localized { en: "Steps", es: "Pasos" };
pub const runRecipeStepsNamed: Localized = Localized { en: "Steps of “{name}”", es: "Pasos de “{name}”" };
pub const runRecipeSummary: Localized =
    Localized { en: "{ready} of {count} steps ready to run.", es: "{ready} de {count} pasos listos para ejecutarse." };
pub const runRecipeStepReady: Localized = Localized { en: "ready", es: "lista" };
pub const runRecipeStepProblem: Localized = Localized { en: "can’t run", es: "no se puede ejecutar" };
pub const runRecipeUnnamedStep: Localized = Localized { en: "Step {number}", es: "Paso {number}" };
pub const runRecipeRunOne: Localized = Localized { en: "Run 1 step", es: "Ejecutar 1 paso" };
pub const runRecipeRunAll: Localized = Localized { en: "Run {count} steps", es: "Ejecutar {count} pasos" };
pub const runRecipeRunSome: Localized = Localized { en: "Run {ready} of {count} steps", es: "Ejecutar {ready} de {count} pasos" };
pub const runRecipeLogStartedOne: Localized = Localized {
    en: "Started a new project with the data the recipe{name} brings: 1 row.",
    es: "Se empezó un proyecto nuevo con los datos que trae la receta{name}: 1 fila.",
};
pub const runRecipeLogStarted: Localized = Localized {
    en: "Started a new project with the data the recipe{name} brings: {rows} rows.",
    es: "Se empezó un proyecto nuevo con los datos que trae la receta{name}: {rows} filas.",
};
pub const runRecipeLogOne: Localized = Localized { en: "Ran the recipe{name}: 1 step.", es: "Se ejecutó la receta{name}: 1 paso." };
pub const runRecipeLogAll: Localized =
    Localized { en: "Ran the recipe{name}: {count} steps.", es: "Se ejecutó la receta{name}: {count} pasos." };
pub const runRecipeLogSome: Localized = Localized {
    en: "Ran {ready} of the {count} steps of the recipe{name}; the others had problems and did not run.",
    es: "Se ejecutaron {ready} de los {count} pasos de la receta{name}; los demás tenían problemas y no se ejecutaron.",
};

// ---- File › Save recipe ----

pub const saveRecipeIntro: Localized = Localized {
    en: "A recipe keeps the commands and settings of the results you choose, with columns by name, so you can run them again on new data with File › Run recipe.",
    es: "Una receta guarda los comandos y opciones de los resultados que elijas, con las columnas por nombre, para volver a ejecutarlos con datos nuevos con Archivo › Ejecutar receta.",
};
pub const saveRecipeName: Localized = Localized { en: "Name", es: "Nombre" };
pub const saveRecipeDefaultName: Localized = Localized { en: "Recipe", es: "Receta" };
pub const saveRecipeResults: Localized = Localized { en: "Results", es: "Resultados" };
pub const saveRecipeNone: Localized = Localized {
    en: "There are no results to save yet: run an analysis from the Stat or Graph menu first.",
    es: "Todavía no hay resultados que guardar: primero ejecuta un análisis desde el menú Estadísticas o Gráfica.",
};
pub const saveRecipeOld: Localized = Localized {
    en: "Results made before StatLab kept their settings can’t go in a recipe, so they aren’t listed.",
    es: "Los resultados hechos antes de que StatLab guardara sus opciones no pueden ir en una receta, así que no aparecen.",
};
pub const saveRecipePreview: Localized = Localized { en: "The recipe", es: "La receta" };
pub const saveRecipeSave: Localized = Localized { en: "Save", es: "Guardar" };
pub const saveRecipeSaved: Localized = Localized { en: "Saved the recipe as {name}.", es: "Se guardó la receta como {name}." };
pub const saveRecipeDownloaded: Localized = Localized { en: "Downloaded the recipe as {name}.", es: "Se descargó la receta como {name}." };
pub const saveRecipeFailed: Localized = Localized { en: "StatLab couldn’t save the recipe.", es: "StatLab no pudo guardar la receta." };
pub const recipeCopy: Localized = Localized { en: "Copy", es: "Copiar" };
pub const recipeCopied: Localized = Localized { en: "Copied.", es: "Copiado." };
pub const recipeCopyFailed: Localized =
    Localized { en: "The browser didn’t allow copying; use Download instead.", es: "El navegador no permitió copiar; usa Descargar." };

// ---- Assistant › Don’t know where to start? ----

pub const aiDialogIntro: Localized = Localized {
    en: "Tell an AI such as ChatGPT, Claude or Gemini what is going wrong, in your own words. It asks you a few questions and prepares a whole project for you to open in StatLab.",
    es: "Cuéntale a una IA como ChatGPT, Claude o Gemini qué está fallando, con tus propias palabras. Te hace unas cuantas preguntas y te prepara un proyecto completo para abrirlo en StatLab.",
};
pub const aiDialogStep1: Localized = Localized {
    en: "Download the file below. It teaches the AI how StatLab works.",
    es: "Descarga el archivo de abajo. Le enseña a la IA cómo funciona StatLab.",
};
pub const aiDialogStep2: Localized = Localized {
    en: "Attach it in a chat with the AI and say what you want to find out, such as “customers complain about leaking parts”. Then answer its questions and give it your data.",
    es: "Adjúntalo en un chat con la IA y dile qué quieres averiguar, como “los clientes se quejan de piezas que gotean”. Luego contesta sus preguntas y dale tus datos.",
};
pub const aiDialogStep3: Localized = Localized {
    en: "Bring back what it writes: open its file with File › Open project, or paste its answer into File › Run recipe.",
    es: "Trae lo que escriba: abre su archivo con Archivo › Abrir proyecto, o pega su respuesta en Archivo › Ejecutar receta.",
};
pub const aiDialogNumbers: Localized = Localized {
    en: "Every number still comes from StatLab. If you would rather not use an AI, choose what you want to do from the Assistant menu: StatLab itself asks you the questions, and your data stay on this device.",
    es: "Todos los números siguen saliendo de StatLab. Si prefieres no usar una IA, elige lo que quieres hacer en el menú Asistente: StatLab mismo te hace las preguntas y tus datos se quedan en este dispositivo.",
};
pub const aiDialogPrivacy: Localized = Localized {
    en: "If your worksheet has data, the file names its columns; it holds no values unless you add summary statistics below. Data you give an AI assistant go to the company that runs it, so whether you may share them (or even column names) is up to your organization’s rules.",
    es: "Si tu hoja tiene datos, el archivo nombra sus columnas; no lleva valores, salvo que agregues abajo las estadísticas de resumen. Los datos que le das a un asistente de IA van a la empresa que lo opera, así que si puedes compartirlos (o aunque sea los nombres de las columnas) depende de las reglas de tu organización.",
};
pub const aiDialogStatistics: Localized = Localized {
    en: "Add each column’s summary statistics (mean, standard deviation, minimum and maximum; distinct values; first and last date)",
    es: "Agregar las estadísticas de resumen de cada columna (media, desviación estándar, mínimo y máximo; valores distintos; primera y última fecha)",
};
pub const aiDialogDownload: Localized = Localized { en: "Download", es: "Descargar" };
pub const aiFileName: Localized = Localized { en: "statlab-for-ai-assistants.md", es: "statlab-para-asistentes-de-ia.md" };

// ---- The file for AI assistants ----

pub const aiWorksheetSize: Localized = Localized { en: "{columns} columns, {rows} rows", es: "{columns} columnas, {rows} filas" };
pub const aiTypeNumeric: Localized = Localized { en: "numeric", es: "numérica" };
pub const aiTypeText: Localized = Localized { en: "text", es: "texto" };
pub const aiTypeDate: Localized = Localized { en: "date/time", es: "fecha/hora" };
pub const aiNoName: Localized = Localized { en: "(no name)", es: "(sin nombre)" };
pub const aiValues: Localized = Localized { en: "{count} values, {missing} missing", es: "{count} valores, {missing} faltantes" };
pub const aiNumericStatistics: Localized = Localized {
    en: "mean {mean}, standard deviation {sd}, minimum {min}, maximum {max}",
    es: "media {mean}, desviación estándar {sd}, mínimo {min}, máximo {max}",
};
pub const aiTextStatistics: Localized = Localized { en: "{count} distinct values", es: "{count} valores distintos" };
pub const aiDateStatistics: Localized = Localized { en: "from {first} to {last}", es: "de {first} a {last}" };
pub const aiRequired: Localized = Localized { en: "required", es: "obligatoria" };
pub const aiDefault: Localized = Localized { en: "default {value}", es: "predeterminado {value}" };
pub const aiLearnMore: Localized = Localized { en: "Learn more", es: "Más información" };
pub const aiRules: Localized = Localized { en: "Rules: {rules}", es: "Reglas: {rules}" };
pub const aiKindReal: Localized = Localized { en: "any number", es: "cualquier número" };
pub const aiKindPositive: Localized = Localized { en: "positive", es: "positivo" };
pub const aiKindProbability: Localized = Localized { en: "between 0 and 1", es: "entre 0 y 1" };
pub const aiKindCount: Localized = Localized { en: "whole number ≥ 0", es: "entero ≥ 0" };
pub const aiKindWhole: Localized = Localized { en: "whole number", es: "entero" };
pub const aiPlannedGroup: Localized = Localized { en: "{menu}, phase {phase}: {commands}", es: "{menu}, fase {phase}: {commands}" };

// ---- Help › Examples ----

pub const examplesIntro: Localized = Localized {
    en: "Finished projects that together use every tool StatLab has today. Between the results, notes explain each step: why it comes next and what it shows. Open one to explore it and change it, or read its report. As StatLab gains tools, the examples grow to show them.",
    es: "Proyectos terminados que juntos usan todas las herramientas que StatLab tiene hoy. Entre los resultados, unas notas explican cada paso: por qué sigue y qué muestra. Abre uno para explorarlo y cambiarlo, o lee su reporte. Conforme StatLab gane herramientas, los ejemplos crecerán para mostrarlas.",
};
pub const examplesOpen: Localized = Localized { en: "Open in StatLab", es: "Abrir en StatLab" };
pub const examplesOpening: Localized = Localized { en: "Opening…", es: "Abriendo…" };
pub const examplesPdf: Localized = Localized { en: "Report (PDF)", es: "Reporte (PDF)" };
pub const examplesWeb: Localized = Localized { en: "Report (web page)", es: "Reporte (página web)" };
pub const examplesTools: Localized = Localized { en: "The {count} tools it uses", es: "Las {count} herramientas que usa" };
pub const examplesFailed: Localized = Localized {
    en: "StatLab couldn’t download this example ({detail}). The examples need an internet connection.",
    es: "StatLab no pudo descargar este ejemplo ({detail}). Los ejemplos necesitan conexión a internet.",
};

/// Every string, in v1's order.
pub const RECIPES: &[(&str, Localized)] = &[
    ("recipeEmpty", recipeEmpty),
    ("recipeJson", recipeJson),
    ("recipeShape", recipeShape),
    ("recipeProject", recipeProject),
    ("recipeNewer", recipeNewer),
    ("recipeNoSteps", recipeNoSteps),
    ("recipeTooMany", recipeTooMany),
    ("recipeNoCommand", recipeNoCommand),
    ("recipeUnknownCommand", recipeUnknownCommand),
    ("recipePlanned", recipePlanned),
    ("recipeNotAnalysis", recipeNotAnalysis),
    ("recipeStepKey", recipeStepKey),
    ("recipeNoteText", recipeNoteText),
    ("recipeNoColumn", recipeNoColumn),
    ("recipeNoColumns", recipeNoColumns),
    ("recipeSettingExpected", recipeSettingExpected),
    ("recipeSettingMissing", recipeSettingMissing),
    ("recipeSettingUnknown", recipeSettingUnknown),
    ("recipeSettingsObject", recipeSettingsObject),
    ("recipeRules", recipeRules),
    ("dataObject", dataObject),
    ("dataKey", dataKey),
    ("dataNoColumns", dataNoColumns),
    ("dataTooManyColumns", dataTooManyColumns),
    ("dataTooManyValues", dataTooManyValues),
    ("dataColumnObject", dataColumnObject),
    ("dataColumnKey", dataColumnKey),
    ("dataColumnName", dataColumnName),
    ("dataDuplicateName", dataDuplicateName),
    ("dataColumnType", dataColumnType),
    ("dataColumnValues", dataColumnValues),
    ("dataValue", dataValue),
    ("dataExpectNumeric", dataExpectNumeric),
    ("dataExpectText", dataExpectText),
    ("dataExpectDate", dataExpectDate),
    ("dataMoreValues", dataMoreValues),
    ("runRecipeIntro", runRecipeIntro),
    ("runRecipeData", runRecipeData),
    ("runRecipeDataRowsOne", runRecipeDataRowsOne),
    ("runRecipeDataRows", runRecipeDataRows),
    ("runRecipeNewProject", runRecipeNewProject),
    ("runRecipeDataProblems", runRecipeDataProblems),
    ("runRecipeNote", runRecipeNote),
    ("runRecipeStart", runRecipeStart),
    ("runRecipeStartOne", runRecipeStartOne),
    ("runRecipeStartAll", runRecipeStartAll),
    ("runRecipeStartSome", runRecipeStartSome),
    ("runRecipeText", runRecipeText),
    ("runRecipeOpen", runRecipeOpen),
    ("runRecipeFileKind", runRecipeFileKind),
    ("runRecipeTextKind", runRecipeTextKind),
    ("runRecipeTooBig", runRecipeTooBig),
    ("runRecipeUnreadable", runRecipeUnreadable),
    ("runRecipeSteps", runRecipeSteps),
    ("runRecipeStepsNamed", runRecipeStepsNamed),
    ("runRecipeSummary", runRecipeSummary),
    ("runRecipeStepReady", runRecipeStepReady),
    ("runRecipeStepProblem", runRecipeStepProblem),
    ("runRecipeUnnamedStep", runRecipeUnnamedStep),
    ("runRecipeRunOne", runRecipeRunOne),
    ("runRecipeRunAll", runRecipeRunAll),
    ("runRecipeRunSome", runRecipeRunSome),
    ("runRecipeLogStartedOne", runRecipeLogStartedOne),
    ("runRecipeLogStarted", runRecipeLogStarted),
    ("runRecipeLogOne", runRecipeLogOne),
    ("runRecipeLogAll", runRecipeLogAll),
    ("runRecipeLogSome", runRecipeLogSome),
    ("saveRecipeIntro", saveRecipeIntro),
    ("saveRecipeName", saveRecipeName),
    ("saveRecipeDefaultName", saveRecipeDefaultName),
    ("saveRecipeResults", saveRecipeResults),
    ("saveRecipeNone", saveRecipeNone),
    ("saveRecipeOld", saveRecipeOld),
    ("saveRecipePreview", saveRecipePreview),
    ("saveRecipeSave", saveRecipeSave),
    ("saveRecipeSaved", saveRecipeSaved),
    ("saveRecipeDownloaded", saveRecipeDownloaded),
    ("saveRecipeFailed", saveRecipeFailed),
    ("recipeCopy", recipeCopy),
    ("recipeCopied", recipeCopied),
    ("recipeCopyFailed", recipeCopyFailed),
    ("aiDialogIntro", aiDialogIntro),
    ("aiDialogPrivacy", aiDialogPrivacy),
    ("aiDialogStatistics", aiDialogStatistics),
    ("aiDialogDownload", aiDialogDownload),
    ("aiFileName", aiFileName),
    ("aiWorksheetSize", aiWorksheetSize),
    ("aiTypeNumeric", aiTypeNumeric),
    ("aiTypeText", aiTypeText),
    ("aiTypeDate", aiTypeDate),
    ("aiNoName", aiNoName),
    ("aiValues", aiValues),
    ("aiNumericStatistics", aiNumericStatistics),
    ("aiTextStatistics", aiTextStatistics),
    ("aiDateStatistics", aiDateStatistics),
    ("aiRequired", aiRequired),
    ("aiDefault", aiDefault),
    ("aiLearnMore", aiLearnMore),
    ("aiRules", aiRules),
    ("aiKindReal", aiKindReal),
    ("aiKindPositive", aiKindPositive),
    ("aiKindProbability", aiKindProbability),
    ("aiKindCount", aiKindCount),
    ("aiKindWhole", aiKindWhole),
    ("aiPlannedGroup", aiPlannedGroup),
    ("examplesIntro", examplesIntro),
    ("examplesOpen", examplesOpen),
    ("examplesOpening", examplesOpening),
    ("examplesPdf", examplesPdf),
    ("examplesWeb", examplesWeb),
    ("examplesTools", examplesTools),
    ("examplesFailed", examplesFailed),
];
