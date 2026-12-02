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
    en: 'Choose an analysis from the Stat or Graph menu. Its results will appear here.',
    es: 'Elige un análisis en el menú Estadísticas o Gráfica. Sus resultados aparecerán aquí.',
  },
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

  dataStaysLocal: {
    en: 'Your data stays on this computer. Nothing is uploaded.',
    es: 'Tus datos se quedan en esta computadora. No se sube nada.',
  },
  build: { en: 'Build {commit}', es: 'Versión {commit}' },
} satisfies Record<string, Localized>
