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
  recipeStepKey: { en: 'A step takes "command" and "settings" only, not “{key}”.', es: 'Un paso lleva solo "command" y "settings", no “{key}”.' },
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

  // ---- File › Run recipe ----
  runRecipeIntro: {
    en: 'Paste a recipe, or an AI assistant’s whole answer, or open a recipe file. StatLab checks every step against the worksheet before it runs anything.',
    es: 'Pega una receta, o la respuesta completa de un asistente de IA, o abre un archivo de receta. StatLab revisa cada paso con la hoja antes de ejecutar nada.',
  },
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
    en: 'Download a file that teaches an AI assistant to use StatLab: every command and its settings, the recipe format, and your worksheet’s column names and types. Give it to the assistant with your question; it answers with a recipe that you paste into File › Run recipe. Every number still comes from StatLab.',
    es: 'Descarga un archivo que enseña a un asistente de IA a usar StatLab: cada comando y sus opciones, el formato de las recetas, y los nombres y tipos de las columnas de tu hoja. Dáselo al asistente con tu pregunta; te responde con una receta que pegas en Archivo › Ejecutar receta. Todos los números siguen saliendo de StatLab.',
  },
  aiDialogPrivacy: {
    en: 'The file holds no values from your worksheet unless you add summary statistics below. Whether you may share even column names with an AI service is up to your organization’s rules.',
    es: 'El archivo no lleva valores de tu hoja, salvo que agregues abajo las estadísticas de resumen. Si puedes compartir aunque sea los nombres de las columnas con un servicio de IA depende de las reglas de tu organización.',
  },
  aiDialogStatistics: {
    en: 'Add each column’s summary statistics (mean, standard deviation, minimum and maximum; distinct values; first and last date)',
    es: 'Agregar las estadísticas de resumen de cada columna (media, desviación estándar, mínimo y máximo; valores distintos; primera y última fecha)',
  },
  aiDialogDownload: { en: 'Download', es: 'Descargar' },
  aiFileName: { en: 'statlab-for-ai-assistants.md', es: 'statlab-para-asistentes-de-ia.md' },

  // ---- The file for AI assistants ----
  aiTitle: { en: 'StatLab for AI assistants', es: 'StatLab para asistentes de IA' },
  aiIntro: {
    en: 'This file teaches an AI assistant to answer questions about data in StatLab SPC with a recipe: a list of StatLab commands that StatLab runs on your worksheet. Give it to the assistant along with your question. Made by StatLab SPC (build {build}) on {date}.',
    es: 'Este archivo enseña a un asistente de IA a responder preguntas sobre datos en StatLab SPC con una receta: una lista de comandos de StatLab que StatLab ejecuta en tu hoja. Dáselo al asistente junto con tu pregunta. Hecho por StatLab SPC (versión {build}) el {date}.',
  },
  aiForAssistant: { en: 'For the assistant', es: 'Para el asistente' },
  aiAssistantIntro: {
    en: 'The person who gave you this file uses StatLab SPC, a free statistics app for quality work that runs in their browser (https://statlab.cc). Their data stay in StatLab: you see only what “The worksheet” below says about them. When they ask for an analysis:',
    es: 'La persona que te dio este archivo usa StatLab SPC, una aplicación gratuita de estadística para calidad que funciona en su navegador (https://statlab.cc). Sus datos se quedan en StatLab: solo ves lo que dice de ellos “La hoja” más abajo. Cuando te pida un análisis:',
  },
  aiDo1: {
    en: 'Answer with a recipe in one ```json code block, using only the commands and settings in this file.',
    es: 'Responde con una receta en un solo bloque de código ```json, usando solo los comandos y opciones de este archivo.',
  },
  aiDo2: { en: 'Name the columns exactly as “The worksheet” lists them.', es: 'Nombra las columnas exactamente como las lista “La hoja”.' },
  aiDo3: {
    en: 'Give every required setting; leave out the others when their default suits.',
    es: 'Da todas las opciones obligatorias; omite las demás cuando su valor predeterminado sirva.',
  },
  aiDo4: {
    en: 'After the block, say in a few sentences what each step shows and what to look for in its result.',
    es: 'Después del bloque, explica en pocas frases qué muestra cada paso y qué buscar en su resultado.',
  },
  aiDo5: {
    en: 'Don’t state results: StatLab computes them with its own tested code, and you haven’t seen them. If the person pastes results back, help them read them.',
    es: 'No des resultados: StatLab los calcula con su propio código probado y tú no los has visto. Si la persona te pega los resultados, ayúdale a interpretarlos.',
  },
  aiDo6: {
    en: 'If StatLab can’t do something yet, say so (see “Not in StatLab yet”) rather than inventing a command or a setting.',
    es: 'Si StatLab todavía no puede hacer algo, dilo (ver “Todavía no está en StatLab”) en lugar de inventar un comando o una opción.',
  },
  aiDo7: {
    en: 'If the data need preparing first (a calculated column, stacked columns, a subset), say which Data or Calc menu command to use, then give the recipe for the prepared columns.',
    es: 'Si primero hay que preparar los datos (una columna calculada, columnas apiladas, un subconjunto), di qué comando de los menús Datos o Calc usar y luego da la receta para las columnas preparadas.',
  },
  aiAssistantRun: {
    en: 'The person runs the recipe with File › Run recipe: they paste your whole answer, and StatLab takes the JSON block, checks each step against the worksheet and names anything wrong, so they can send it back to you to fix.',
    es: 'La persona ejecuta la receta con Archivo › Ejecutar receta: pega tu respuesta completa, y StatLab toma el bloque JSON, revisa cada paso con la hoja y nombra lo que esté mal, para que te lo devuelva y lo corrijas.',
  },
  aiWorksheet: { en: 'The worksheet', es: 'La hoja' },
  aiWorksheetSize: { en: 'Columns: {columns}. Rows: {rows}.', es: 'Columnas: {columns}. Filas: {rows}.' },
  aiWorksheetEmpty: {
    en: 'The worksheet is empty: ask the person to type, paste or import their data into StatLab first, then to make this file again.',
    es: 'La hoja está vacía: pide a la persona que primero escriba, pegue o importe sus datos en StatLab y que vuelva a crear este archivo.',
  },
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
  aiNoStatistics: {
    en: 'The person chose not to include summary statistics of the columns.',
    es: 'La persona eligió no incluir estadísticas de resumen de las columnas.',
  },
  aiFormat: { en: 'Recipe format', es: 'Formato de la receta' },
  aiExampleName: { en: 'Example', es: 'Ejemplo' },
  aiFormat1: { en: '"format" and "version" are as shown; "name" is optional.', es: '"format" y "version" van como se muestra; "name" es opcional.' },
  aiFormat2: {
    en: 'Each step has a "command", an id from “Commands”, and its "settings". A recipe has at most {max} steps, which run in order.',
    es: 'Cada paso tiene un "command", un identificador de “Comandos”, y sus opciones ("settings"). Una receta tiene como máximo {max} pasos, que se ejecutan en orden.',
  },
  aiFormat3: {
    en: 'A column is named as in the worksheet, in any case; a column without a name is C1, C2… by its place.',
    es: 'Una columna se nombra como en la hoja, sin importar mayúsculas; una columna sin nombre es C1, C2… según su lugar.',
  },
  aiFormat4: {
    en: 'A setting left out takes its default. An object or a list replaces its default as a whole.',
    es: 'Una opción omitida toma su valor predeterminado. Un objeto o una lista reemplaza completo a su valor predeterminado.',
  },
  aiFormat5: {
    en: 'Numbers are JSON numbers, with a decimal point; percents are written as percents (95, not 0.95).',
    es: 'Los números son números JSON, con punto decimal; los porcentajes se escriben como porcentajes (95, no 0.95).',
  },
  aiFormat6: {
    en: 'Each step adds a result to StatLab’s output, which runs again when its data change. File › Save recipe writes the recipe of results already made.',
    es: 'Cada paso agrega un resultado a la salida de StatLab, que se vuelve a calcular cuando cambian sus datos. Archivo › Guardar receta escribe la receta de resultados ya hechos.',
  },
  aiCommands: { en: 'Commands', es: 'Comandos' },
  aiCommandsIntro: {
    en: 'Each command lists its settings: the name, the values it takes, then whether it is required or its default, and a note. In the values, "column name" is a column of the worksheet, [x, …] is a list and null means none.',
    es: 'Cada comando lista sus opciones: el nombre, los valores que acepta, luego si es obligatoria o su valor predeterminado, y una nota. En los valores, "column name" es una columna de la hoja, [x, …] es una lista y null significa ninguno.',
  },
  aiRequired: { en: 'required', es: 'obligatoria' },
  aiDefault: { en: 'default {value}', es: 'predeterminado {value}' },
  aiLearnMore: { en: 'Learn more', es: 'Más información' },
  aiRules: { en: 'Rules: {rules}', es: 'Reglas: {rules}' },
  aiTests: { en: 'Tests for special causes', es: 'Pruebas de causas especiales' },
  aiTestsIntro: {
    en: 'Control charts run the tests listed in "tests", by number. Tests 5 to 8 apply only to charts of means and of individual values.',
    es: 'Las gráficas de control aplican las pruebas listadas en "tests", por número. Las pruebas 5 a 8 solo se aplican a las gráficas de medias y de valores individuales.',
  },
  aiDistributions: { en: 'Distributions', es: 'Distribuciones' },
  aiDistributionsIntro: {
    en: 'For "distributions" in graph.distribution: each id with its parameters, in the order "values" takes them.',
    es: 'Para "distributions" en graph.distribution: cada identificador con sus parámetros, en el orden en que los toma "values".',
  },
  aiKindReal: { en: 'any number', es: 'cualquier número' },
  aiKindPositive: { en: 'positive', es: 'positivo' },
  aiKindProbability: { en: 'between 0 and 1', es: 'entre 0 y 1' },
  aiKindCount: { en: 'whole number ≥ 0', es: 'entero ≥ 0' },
  aiKindWhole: { en: 'whole number', es: 'entero' },
  aiPlanned: { en: 'Not in StatLab yet', es: 'Todavía no está en StatLab' },
  aiPlannedIntro: {
    en: 'These menu commands are planned for later phases; recipes can’t run them yet:',
    es: 'Estos comandos del menú llegan en fases posteriores; las recetas todavía no pueden ejecutarlos:',
  },
  aiPlannedGroup: { en: '{menu}, phase {phase}: {commands}', es: '{menu}, fase {phase}: {commands}' },
  aiByHand: {
    en: 'The Data and Calc menus (sorting, subsets, stacking, recoding, the calculator, random data) change the worksheet by hand; recipes don’t run them.',
    es: 'Los menús Datos y Calc (ordenar, subconjuntos, apilar, recodificar, la calculadora, datos aleatorios) cambian la hoja a mano; las recetas no los ejecutan.',
  },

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
