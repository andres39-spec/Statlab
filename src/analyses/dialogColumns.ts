// Column choices shared by the analysis dialogs.
import type { Range, Worksheet } from '../data/worksheet'

/** The numeric columns that hold data. */
export const numericColumns = (worksheet: Worksheet) => worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))

/** The numeric columns selected in the worksheet, or the only one there is. */
export function initialColumns(numeric: number[], selection: Range): number[] {
  const selected = numeric.filter((index) => index >= selection.left && index <= selection.right)
  return selected.length > 0 ? selected : numeric.length === 1 ? numeric : []
}
