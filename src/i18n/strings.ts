import type { Localized } from './i18n'

/** Interface text outside the menus. Menu labels live next to the menus in app/menus.ts. */
export const ui = {
  appName: { en: 'StatLab', es: 'StatLab' },
  appEdition: { en: 'SPC', es: 'SPC' },
  mainMenu: { en: 'Main menu', es: 'Menú principal' },
  language: { en: 'Language', es: 'Idioma' },

  phaseComing: { en: 'coming in phase {phase}', es: 'llega en la fase {phase}' },
  laterBadge: { en: 'Later', es: 'Después' },
  laterComing: { en: 'coming in a later release', es: 'llega en una versión posterior' },

  output: { en: 'Output', es: 'Resultados' },
  outputEmpty: {
    en: 'Choose an analysis from the Stat or Graph menu. Its results will appear here. New to StatLab? Open Help › How to use StatLab.',
    es: 'Elige un análisis en el menú Estadísticas o Gráfica. Sus resultados aparecerán aquí. ¿Es tu primera vez? Abre Ayuda › Cómo usar StatLab.',
  },
  guideTitle: { en: 'How to use StatLab', es: 'Cómo usar StatLab' },
  guideContents: { en: 'Contents', es: 'Contenido' },
  clearOutput: { en: 'Clear', es: 'Limpiar' },
  notBuilt: { en: 'This tool is not built yet.', es: 'Esta herramienta aún no está lista.' },
  plannedFor: { en: 'It is planned for phase {phase}.', es: 'Está prevista para la fase {phase}.' },
  plannedLater: {
    en: 'It is planned for a later release.',
    es: 'Está prevista para una versión posterior.',
  },

  worksheet: { en: 'Worksheet', es: 'Hoja de trabajo' },
  worksheetHint: {
    en: 'Type or paste data from Excel. Enter moves down; Tab moves right while typing; {undo} undoes.',
    es: 'Escribe o pega datos desde Excel. Enter baja; Tab va a la derecha al escribir; {undo} deshace.',
  },
  convertedToText: {
    en: '{column} now holds text, so it became a text column. {undo} undoes this.',
    es: '{column} ahora contiene texto, así que pasó a ser una columna de texto. {undo} lo deshace.',
  },
  duplicateName: {
    en: 'Another column is already named “{name}”.',
    es: 'Ya hay otra columna llamada “{name}”.',
  },
  row: { en: 'Row', es: 'Fila' },
  columnNames: { en: 'Column names', es: 'Nombres de columna' },
  columnNameOf: { en: 'Name of {column}', es: 'Nombre de {column}' },

  // Project and files
  untitled: { en: 'Untitled', es: 'Sin título' },
  unsavedChanges: { en: 'unsaved changes', es: 'cambios sin guardar' },
  fileKindProject: { en: 'StatLab project', es: 'Proyecto de StatLab' },
  fileKindData: { en: 'Data files (CSV, TXT, Excel)', es: 'Archivos de datos (CSV, TXT, Excel)' },
  fileKindCsv: { en: 'CSV file', es: 'Archivo CSV' },
  fileKindXlsx: { en: 'Excel workbook', es: 'Libro de Excel' },
  dropHint: { en: 'Drop the file to open or import it', es: 'Suelta el archivo para abrirlo o importarlo' },

  logNewTitle: { en: 'New worksheet', es: 'Hoja de trabajo nueva' },
  logNew: {
    en: 'Started an empty worksheet. {undo} brings back the previous one.',
    es: 'Se empezó una hoja de trabajo vacía. {undo} recupera la anterior.',
  },
  logOpenTitle: { en: 'Open project', es: 'Abrir proyecto' },
  logOpened: { en: 'Opened {name}: {columns} columns, {rows} rows.', es: 'Se abrió {name}: {columns} columnas, {rows} filas.' },
  logSaveTitle: { en: 'Save project', es: 'Guardar proyecto' },
  logSaved: { en: 'Saved {name}.', es: 'Se guardó {name}.' },
  logSavedDownload: {
    en: 'Saved {name} to your downloads folder. This browser cannot save over a file, so each save downloads a new copy.',
    es: 'Se guardó {name} en tu carpeta de descargas. Este navegador no puede guardar sobre un archivo, así que cada vez descarga una copia nueva.',
  },
  logImportTitle: { en: 'Import data', es: 'Importar datos' },
  logImported: { en: 'Imported {name}: {columns} columns, {rows} rows.', es: 'Se importó {name}: {columns} columnas, {rows} filas.' },
  logExportTitle: { en: 'Export data', es: 'Exportar datos' },
  logExported: { en: 'Exported {name}.', es: 'Se exportó {name}.' },
  logExportedDownload: {
    en: 'Exported {name} to your downloads folder.',
    es: 'Se exportó {name} a tu carpeta de descargas.',
  },

  errorNotProject: { en: '{name} is not a StatLab project file.', es: '{name} no es un archivo de proyecto de StatLab.' },
  errorNewerProject: {
    en: '{name} was saved by a newer version of StatLab. Reload this page to get the latest version, then open it again.',
    es: '{name} se guardó con una versión más nueva de StatLab. Recarga esta página para obtener la última versión y vuelve a abrirlo.',
  },
  errorDamagedProject: { en: '{name} is damaged and could not be opened.', es: '{name} está dañado y no se pudo abrir.' },
  errorRead: { en: 'Could not read {name}.', es: 'No se pudo leer {name}.' },
  errorSave: {
    en: 'Could not save {name}. Check that the folder can be written to.',
    es: 'No se pudo guardar {name}. Revisa que se pueda escribir en la carpeta.',
  },
  errorUnsupported: {
    en: '{name} is not a file StatLab can open. Use a StatLab project, or a CSV, TSV, TXT or Excel (.xlsx) file.',
    es: '{name} no es un archivo que StatLab pueda abrir. Usa un proyecto de StatLab o un archivo CSV, TSV, TXT o Excel (.xlsx).',
  },
  errorLegacyXls: {
    en: '{name} is an old Excel file (.xls). Open it in Excel, save it as .xlsx, and import that.',
    es: '{name} es un archivo antiguo de Excel (.xls). Ábrelo en Excel, guárdalo como .xlsx e importa ese.',
  },
  errorEmptyExport: {
    en: 'The worksheet is empty, so there is nothing to export.',
    es: 'La hoja de trabajo está vacía; no hay nada que exportar.',
  },

  // Import dialog
  importTitle: { en: 'Import data', es: 'Importar datos' },
  importSheet: { en: 'Sheet', es: 'Hoja' },
  importDelimiter: { en: 'Delimiter', es: 'Delimitador' },
  delimiterComma: { en: 'Comma (,)', es: 'Coma (,)' },
  delimiterSemicolon: { en: 'Semicolon (;)', es: 'Punto y coma (;)' },
  delimiterTab: { en: 'Tab', es: 'Tabulador' },
  delimiterPipe: { en: 'Vertical bar (|)', es: 'Barra vertical (|)' },
  importDecimal: { en: 'Decimal separator', es: 'Separador decimal' },
  decimalPoint: { en: 'Point (1.5)', es: 'Punto (1.5)' },
  decimalComma: { en: 'Comma (1,5)', es: 'Coma (1,5)' },
  importDates: { en: 'Dates', es: 'Fechas' },
  dateDmy: { en: 'Day/month/year', es: 'Día/mes/año' },
  dateMdy: { en: 'Month/day/year', es: 'Mes/día/año' },
  dateYmd: { en: 'Year-month-day', es: 'Año-mes-día' },
  importHeader: { en: 'First row has column names', es: 'La primera fila tiene los nombres de columna' },
  importWhere: { en: 'Put the data', es: 'Dónde poner los datos' },
  importReplace: { en: 'Replace the worksheet', es: 'Reemplazar la hoja de trabajo' },
  importAppend: { en: 'Add after the current columns', es: 'Agregar después de las columnas actuales' },
  importPreview: { en: 'Preview of the first {count} rows', es: 'Vista previa de las primeras {count} filas' },
  importSummary: { en: '{rows} rows × {columns} columns', es: '{rows} filas × {columns} columnas' },
  importEmpty: { en: 'This file has no data to import.', es: 'Este archivo no tiene datos para importar.' },
  importButton: { en: 'Import', es: 'Importar' },
  cancel: { en: 'Cancel', es: 'Cancelar' },
  close: { en: 'Close', es: 'Cerrar' },

  dataStaysLocal: {
    en: 'Your data stays on this computer. Nothing is uploaded.',
    es: 'Tus datos se quedan en esta computadora. No se sube nada.',
  },
  build: { en: 'Build {commit}', es: 'Versión {commit}' },
} satisfies Record<string, Localized>
