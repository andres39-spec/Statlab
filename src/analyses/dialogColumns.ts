// Column choices shared by the analysis dialogs.
import type { Range, Worksheet } from '../data/worksheet'

/** The numeric columns that hold data. */
export const numericColumns = (worksheet: Worksheet) => worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))

/** The numeric columns selected in the worksheet, or the only one there is. */
export function initialColumns(numeric: number[], selection: Range): number[] {
  const selected = numeric.filter((index) => index >= selection.left && index <= selection.right)
  return selected.length > 0 ? selected : numeric.length === 1 ? numeric : []
}

/** How many groups a column splits the data into: its different values (0 for no column). */
export function groupCount(worksheet: Worksheet, column: number): number {
  if (column < 0) return 0
  return new Set(worksheet.columns[column]?.values.filter((value) => value !== null)).size
}
