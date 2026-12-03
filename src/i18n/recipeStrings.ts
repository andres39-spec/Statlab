// The words of recipes: File › Run recipe and Save recipe, what a recipe step can get wrong, and
// the file for AI assistants; and of Help › Examples. They load with those dialogs, not with the app.
import type { Localized } from './i18n'

export const recipes = {
  // ---- Reading a recipe ----
  recipeEmpty: { en: 'Paste a recipe, or open a recipe file.', es: 'Pega una receta o abre un archivo de receta.' },
  recipeJson: {
    en: 'StatLab couldn’t read this as a recipe: the JSON has a mistake ({detail}).',
    es: 'StatLab no pudo leer esto como receta: el JSON tiene un error ({detail}).',
  },
  recipeShape: {
    en: 'This isn’t a recipe: a recipe is an object with a list of "steps".',
    es: 'Esto no es una receta: una receta es un objeto con una lista de pasos ("steps").',
  },
  recipeProject: {
    en: 'This is a StatLab project, not a recipe: open it with File › Open project.',
    es: 'Esto es un proyecto de StatLab, no una receta: ábrelo con Archivo › Abrir proyecto.',
  },
  recipeNewer: {
    en: 'This recipe needs a newer StatLab (recipe version {version}). Reload the page to update StatLab.',
    es: 'Esta receta necesita un StatLab más nuevo (receta versión {version}). Recarga la página para actualizar StatLab.',
  },
  recipeNoSteps: { en: 'The recipe has no steps.', es: 'La receta no tiene pasos.' },
  recipeTooMany: { en: 'A recipe has at most {max} steps.', es: 'Una receta tiene como máximo {max} pasos.' },

  // ---- What a step can get wrong ----
  recipeNoCommand: {
    en: 'A step needs a "command": the id of a StatLab command, such as "graph.histogram".',
    es: 'Cada paso necesita un "command": el identificador de un comando de StatLab, como "graph.histogram".',
  },
  recipeUnknownCommand: { en: '“{command}” is not a StatLab command.', es: '“{command}” no es un comando de StatLab.' },
  recipePlanned: {
    en: '“{command}” is planned for phase {phase}; StatLab can’t run it yet.',
    es: '“{command}” llega en la fase {phase}; StatLab todavía no lo puede ejecutar.',
  },
  recipeNotAnalysis: {
    en: '“{command}” is a menu command, not an analysis: recipes run the Stat and Graph commands.',
    es: '“{command}” es un comando del menú, no un análisis: las recetas ejecutan los comandos de los menús Estadísticas y Gráfica.',
  },
  recipeStepKey: {
    en: 'A step takes "command" and "settings", or "note" alone, not “{key}”.',
    es: 'Un paso lleva "command" y "settings", o solo "note", no “{key}”.',
  },
  recipeNoteText: {
    en: '"note" must be text, up to 100,000 characters.',
    es: '"note" debe ser texto, de hasta 100 000 caracteres.',
  },
  recipeNoColumn: { en: 'The worksheet has no column named {names}.', es: 'La hoja no tiene una columna llamada {names}.' },
  recipeNoColumns: { en: 'The worksheet has no columns named {names}.', es: 'La hoja no tiene columnas llamadas {names}.' },
  recipeSettingExpected: { en: '“{path}” must be {expected}.', es: '“{path}” debe ser {expected}.' },
  recipeSettingMissing: { en: '“{path}” is missing: it takes {expected}.', es: 'Falta “{path}”: lleva {expected}.' },
  recipeSettingUnknown: { en: '“{path}” is not a setting of this command.', es: '“{path}” no es una opción de este comando.' },
  recipeSettingsObject: {
    en: '"settings" must be an object with the command’s settings, such as { "columns": ["Diameter"] }.',
    es: '"settings" debe ser un objeto con las opciones del comando, como { "columns": ["Diámetro"] }.',
  },
  recipeRules: { en: 'These settings don’t go together.', es: 'Estas opciones no van juntas.' },

  // ---- What a recipe's data can get wrong ----
  dataObject: { en: '"data" must be { "columns": [ … ] }.', es: '"data" debe ser { "columns": [ … ] }.' },
  dataKey: { en: '"data" takes "columns" only, not “{key}”.', es: '"data" lleva solo "columns", no “{key}”.' },
  dataNoColumns: { en: '"data" has no columns.', es: '"data" no tiene columnas.' },
  dataTooManyColumns: { en: '"data" has more than {max} columns.', es: '"data" tiene más de {max} columnas.' },
  dataTooManyValues: {
    en: '"data" has more than {max} values: open data this large in StatLab first, and run a recipe without "data" on it.',
    es: '"data" tiene más de {max} valores: abre primero en StatLab datos tan grandes y ejecuta sobre ellos una receta sin "data".',
  },
  dataColumnObject: {
    en: 'Column {column} must be { "name": …, "type": …, "values": [ … ] }.',
    es: 'La columna {column} debe ser { "name": …, "type": …, "values": [ … ] }.',
  },
  dataColumnKey: {
    en: 'Column {column} (“{name}”) takes "name", "type" and "values" only, not “{key}”.',
    es: 'La columna {column} (“{name}”) lleva solo "name", "type" y "values", no “{key}”.',
  },
  dataColumnName: {
    en: 'Column {column} needs a "name": text of 1 to {max} characters.',
    es: 'La columna {column} necesita un nombre ("name"): texto de 1 a {max} caracteres.',
  },
  dataDuplicateName: {
    en: 'Column {column}: another column is already named “{name}” (names are unique, ignoring case).',
    es: 'Columna {column}: otra columna ya se llama “{name}” (los nombres no se repiten, sin distinguir mayúsculas).',
  },
  dataColumnType: {
    en: 'Column {column} (“{name}”): "type" must be "numeric", "text" or "date".',
    es: 'Columna {column} (“{name}”): "type" debe ser "numeric", "text" o "date".',
  },
  dataColumnValues: {
    en: 'Column {column} (“{name}”): "values" must be a list, one value per row.',
    es: 'Columna {column} (“{name}”): "values" debe ser una lista, un valor por fila.',
  },
  dataValue: { en: 'Column {column} (“{name}”), row {row}:', es: 'Columna {column} (“{name}”), fila {row}:' },
  dataExpectNumeric: {
    en: 'a numeric column takes numbers, or null when missing.',
    es: 'una columna numérica lleva números, o null cuando falta el valor.',
  },
  dataExpectText: { en: 'a text column takes text, or null when missing.', es: 'una columna de texto lleva texto, o null cuando falta el valor.' },
  dataExpectDate: {
    en: 'a date column takes dates written as "YYYY-MM-DD" or "YYYY-MM-DD HH:MM", or null when missing.',
    es: 'una columna de fecha lleva fechas escritas como "AAAA-MM-DD" o "AAAA-MM-DD HH:MM", o null cuando falta el valor.',
  },
  dataMoreValues: { en: 'Column {column} (“{name}”): {count} more values like these.', es: 'Columna {column} (“{name}”): {count} valores más como estos.' },

  // ---- File › Run recipe ----
  runRecipeIntro: {
    en: 'Paste a recipe or a project an AI assistant wrote for you (its whole answer will do), or open the file. StatLab checks every step before it runs anything.',
    es: 'Pega una receta o un proyecto que te escribió un asistente de IA (sirve su respuesta completa), o abre el archivo. StatLab revisa cada paso antes de ejecutar nada.',
  },
  runRecipeData: { en: 'Data', es: 'Datos' },
  runRecipeDataRowsOne: { en: '1 row', es: '1 fila' },
  runRecipeDataRows: { en: '{rows} rows', es: '{rows} filas' },
  runRecipeNewProject: {
    en: 'This recipe brings its own data, so running it starts a new project with them. If you have unsaved work, StatLab first asks whether to save it.',
    es: 'Esta receta trae sus propios datos, así que al ejecutarla empieza un proyecto nuevo con ellos. Si tienes trabajo sin guardar, StatLab primero pregunta si quieres guardarlo.',
  },
  runRecipeDataProblems: {
    en: 'The recipe’s data has problems, so nothing can run yet. Ask whoever wrote it to fix these:',
    es: 'Los datos de la receta tienen problemas, así que todavía no se puede ejecutar nada. Pide a quien la escribió que corrija esto:',
  },
  runRecipeNote: { en: 'Note', es: 'Nota' },
  runRecipeStart: { en: 'Start the project', es: 'Empezar el proyecto' },
  runRecipeStartOne: { en: 'Start the project and run 1 step', es: 'Empezar el proyecto y ejecutar 1 paso' },
  runRecipeStartAll: { en: 'Start the project and run {count} steps', es: 'Empezar el proyecto y ejecutar {count} pasos' },
  runRecipeStartSome: { en: 'Start the project and run {ready} of {count} steps', es: 'Empezar el proyecto y ejecutar {ready} de {count} pasos' },
  runRecipeText: { en: 'Recipe', es: 'Receta' },
  runRecipeOpen: { en: 'Open a recipe file…', es: 'Abrir un archivo de receta…' },
  runRecipeFileKind: { en: 'StatLab recipe', es: 'Receta de StatLab' },
  runRecipeTextKind: { en: 'Text or Markdown', es: 'Texto o Markdown' },
  runRecipeTooBig: { en: 'This file is too large to be a recipe.', es: 'Este archivo es demasiado grande para ser una receta.' },
  runRecipeUnreadable: { en: 'StatLab couldn’t read this file.', es: 'StatLab no pudo leer este archivo.' },
  runRecipeSteps: { en: 'Steps', es: 'Pasos' },
  runRecipeStepsNamed: { en: 'Steps of “{name}”', es: 'Pasos de “{name}”' },
  runRecipeSummary: { en: '{ready} of {count} steps ready to run.', es: '{ready} de {count} pasos listos para ejecutarse.' },
  runRecipeStepReady: { en: 'ready', es: 'lista' },
  runRecipeStepProblem: { en: 'can’t run', es: 'no se puede ejecutar' },
  runRecipeUnnamedStep: { en: 'Step {number}', es: 'Paso {number}' },
  runRecipeRunOne: { en: 'Run 1 step', es: 'Ejecutar 1 paso' },
  runRecipeRunAll: { en: 'Run {count} steps', es: 'Ejecutar {count} pasos' },
  runRecipeRunSome: { en: 'Run {ready} of {count} steps', es: 'Ejecutar {ready} de {count} pasos' },
  runRecipeLogStartedOne: {
    en: 'Started a new project with the data the recipe{name} brings: 1 row.',
    es: 'Se empezó un proyecto nuevo con los datos que trae la receta{name}: 1 fila.',
  },
  runRecipeLogStarted: {
    en: 'Started a new project with the data the recipe{name} brings: {rows} rows.',
    es: 'Se empezó un proyecto nuevo con los datos que trae la receta{name}: {rows} filas.',
  },
  runRecipeLogOne: { en: 'Ran the recipe{name}: 1 step.', es: 'Se ejecutó la receta{name}: 1 paso.' },
  runRecipeLogAll: { en: 'Ran the recipe{name}: {count} steps.', es: 'Se ejecutó la receta{name}: {count} pasos.' },
  runRecipeLogSome: {
    en: 'Ran {ready} of the {count} steps of the recipe{name}; the others had problems and did not run.',
    es: 'Se ejecutaron {ready} de los {count} pasos de la receta{name}; los demás tenían problemas y no se ejecutaron.',
  },

  // ---- File › Save recipe ----
  saveRecipeIntro: {
    en: 'A recipe keeps the commands and settings of the results you choose, with columns by name, so you can run them again on new data with File › Run recipe.',
    es: 'Una receta guarda los comandos y opciones de los resultados que elijas, con las columnas por nombre, para volver a ejecutarlos con datos nuevos con Archivo › Ejecutar receta.',
  },
  saveRecipeName: { en: 'Name', es: 'Nombre' },
  saveRecipeDefaultName: { en: 'Recipe', es: 'Receta' },
  saveRecipeResults: { en: 'Results', es: 'Resultados' },
  saveRecipeNone: {
    en: 'There are no results to save yet: run an analysis from the Stat or Graph menu first.',
    es: 'Todavía no hay resultados que guardar: primero ejecuta un análisis desde el menú Estadísticas o Gráfica.',
  },
  saveRecipeOld: {
    en: 'Results made before StatLab kept their settings can’t go in a recipe, so they aren’t listed.',
    es: 'Los resultados hechos antes de que StatLab guardara sus opciones no pueden ir en una receta, así que no aparecen.',
  },
  saveRecipePreview: { en: 'The recipe', es: 'La receta' },
  saveRecipeSave: { en: 'Save', es: 'Guardar' },
  saveRecipeSaved: { en: 'Saved the recipe as {name}.', es: 'Se guardó la receta como {name}.' },
  saveRecipeDownloaded: { en: 'Downloaded the recipe as {name}.', es: 'Se descargó la receta como {name}.' },
  saveRecipeFailed: { en: 'StatLab couldn’t save the recipe.', es: 'StatLab no pudo guardar la receta.' },
  recipeCopy: { en: 'Copy', es: 'Copiar' },
  recipeCopied: { en: 'Copied.', es: 'Copiado.' },
  recipeCopyFailed: { en: 'The browser didn’t allow copying; use Download instead.', es: 'El navegador no permitió copiar; usa Descargar.' },

  // ---- Help › StatLab for AI assistants ----
  aiDialogIntro: {
    en: 'Download a file that lets an AI assistant set up a whole project for you. Give it the file and say what you want to find out: it asks you a few questions and for your data, then writes a project that StatLab opens with File › Open project…, with notes and analyses, ready for File › Report. If your worksheet has data, the file names its columns, so the assistant can also write a recipe for them. Every number still comes from StatLab.',
    es: 'Descarga un archivo con el que un asistente de IA te arma un proyecto completo. Dale el archivo y dile qué quieres averiguar: te hace unas cuantas preguntas y te pide tus datos, y luego escribe un proyecto que StatLab abre con Archivo › Abrir proyecto…, con notas y análisis, listo para Archivo › Reporte. Si tu hoja tiene datos, el archivo nombra sus columnas para que el asistente también pueda escribir una receta para ellas. Todos los números siguen saliendo de StatLab.',
  },
  aiDialogPrivacy: {
    en: 'The file holds no values from your worksheet unless you add summary statistics below. Data you give an AI assistant go to the company that runs it, so whether you may share them (or even column names) is up to your organization’s rules.',
    es: 'El archivo no lleva valores de tu hoja, salvo que agregues abajo las estadísticas de resumen. Los datos que le das a un asistente de IA van a la empresa que lo opera, así que si puedes compartirlos (o aunque sea los nombres de las columnas) depende de las reglas de tu organización.',
  },
  aiDialogStatistics: {
    en: 'Add each column’s summary statistics (mean, standard deviation, minimum and maximum; distinct values; first and last date)',
    es: 'Agregar las estadísticas de resumen de cada columna (media, desviación estándar, mínimo y máximo; valores distintos; primera y última fecha)',
  },
  aiDialogDownload: { en: 'Download', es: 'Descargar' },
  aiFileName: { en: 'statlab-for-ai-assistants.md', es: 'statlab-para-asistentes-de-ia.md' },

  // ---- The file for AI assistants ----
  aiWorksheetSize: { en: '{columns} columns, {rows} rows', es: '{columns} columnas, {rows} filas' },
  aiTypeNumeric: { en: 'numeric', es: 'numérica' },
  aiTypeText: { en: 'text', es: 'texto' },
  aiTypeDate: { en: 'date/time', es: 'fecha/hora' },
  aiNoName: { en: '(no name)', es: '(sin nombre)' },
  aiValues: { en: '{count} values, {missing} missing', es: '{count} valores, {missing} faltantes' },
  aiNumericStatistics: {
    en: 'mean {mean}, standard deviation {sd}, minimum {min}, maximum {max}',
    es: 'media {mean}, desviación estándar {sd}, mínimo {min}, máximo {max}',
  },
  aiTextStatistics: { en: '{count} distinct values', es: '{count} valores distintos' },
  aiDateStatistics: { en: 'from {first} to {last}', es: 'de {first} a {last}' },
  aiRequired: { en: 'required', es: 'obligatoria' },
  aiDefault: { en: 'default {value}', es: 'predeterminado {value}' },
  aiLearnMore: { en: 'Learn more', es: 'Más información' },
  aiRules: { en: 'Rules: {rules}', es: 'Reglas: {rules}' },
  aiKindReal: { en: 'any number', es: 'cualquier número' },
  aiKindPositive: { en: 'positive', es: 'positivo' },
  aiKindProbability: { en: 'between 0 and 1', es: 'entre 0 y 1' },
  aiKindCount: { en: 'whole number ≥ 0', es: 'entero ≥ 0' },
  aiKindWhole: { en: 'whole number', es: 'entero' },
  aiPlannedGroup: { en: '{menu}, phase {phase}: {commands}', es: '{menu}, fase {phase}: {commands}' },

  // ---- Help › Examples ----
  examplesIntro: {
    en: 'Three finished projects that together use every tool StatLab has today. Between the results, notes explain each step: why it comes next and what it shows. Open one to explore it and change it, or read its report. As StatLab gains tools, the examples grow to show them.',
    es: 'Tres proyectos terminados que juntos usan todas las herramientas que StatLab tiene hoy. Entre los resultados, unas notas explican cada paso: por qué sigue y qué muestra. Abre uno para explorarlo y cambiarlo, o lee su reporte. Conforme StatLab gane herramientas, los ejemplos crecerán para mostrarlas.',
  },
  examplesOpen: { en: 'Open in StatLab', es: 'Abrir en StatLab' },
  examplesOpening: { en: 'Opening…', es: 'Abriendo…' },
  examplesPdf: { en: 'Report (PDF)', es: 'Reporte (PDF)' },
  examplesWeb: { en: 'Report (web page)', es: 'Reporte (página web)' },
  examplesTools: { en: 'The {count} tools it uses', es: 'Las {count} herramientas que usa' },
  examplesFailed: {
    en: 'StatLab couldn’t download this example ({detail}). The examples need an internet connection.',
    es: 'StatLab no pudo descargar este ejemplo ({detail}). Los ejemplos necesitan conexión a internet.',
  },
} satisfies Record<string, Localized>
