import { columnLabel } from '../data/format'
import { usedColumnCount, type ColumnType, type Worksheet } from '../data/worksheet'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'

/** Columns that hold data or a name. */
export const usedColumns = (worksheet: Worksheet) => Array.from({ length: usedColumnCount(worksheet) }, (_, i) => i)

/** "C2-T Line": the label, then the name if there is one. */
export const columnTitle = (worksheet: Worksheet, index: number) => {
  const column = worksheet.columns[index]
  return `${columnLabel(index, column)}${column?.name ? ` ${column.name}` : ''}`
}

/** The kinds of data a column holds, in the order the dialogs list them. */
export const TYPE_LABELS: readonly [ColumnType, Localized][] = [
  ['numeric', ui.typeNumeric],
  ['text', ui.typeText],
  ['date', ui.typeDate],
]

/** "Numbers", "Text" or "Dates and times". */
export const typeLabel = (type: ColumnType, t: (text: Localized) => string) => t(TYPE_LABELS.find(([value]) => value === type)?.[1] ?? ui.typeText)

/** "numbers", "text" or "dates and times", to use inside a sentence. */
export const typeName = (type: ColumnType, t: (text: Localized) => string) => typeLabel(type, t).toLowerCase()

/** How the calculator refers to a column: its quoted name ('Wall thickness'), or C3 if it has none. */
export function columnReference(worksheet: Worksheet, index: number): string {
  const name = worksheet.columns[index]?.name
  return name ? `'${name.replaceAll("'", "''")}'` : `C${index + 1}`
}
