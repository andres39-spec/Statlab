// The data behind a control chart, taken from the worksheet the way the dialog describes it:
// subgroups of a fixed size, subgroups marked by an ID column, or one subgroup per row across
// several columns; one value per row for individuals; counts with their subgroup sizes for
// attributes. Stages start wherever the stage column's value changes. Python gets the result
// written into its script, so Show code shows exactly what was charted.
import { displayValue } from '../data/format'
import type { Regional } from '../data/regional'
import type { CellValue, Column, Worksheet } from '../data/worksheet'

/** Subgroup size: a number of consecutive rows, or a column whose value changes where a new subgroup starts. */
export type SubgroupSpec = { kind: 'number'; value: number } | { kind: 'column'; column: number }

export interface Stage {
  /** The first point of the stage. */
  start: number
  name: string
}

export interface SubgroupData {
  /** Each subgroup's values, missing ones included. */
  subgroups: CellValue[][]
  /** Under each point: the subgroup's ID when an ID column marks them, otherwise null for 1, 2, 3… */
  labels: string[] | null
  /** The rows each subgroup came from (first and last, counting from 1), for tooltips. */
  rows: [number, number][]
}

const valueText = (column: Column | undefined, value: CellValue, regional: Regional) => (column ? (value === null ? '*' : displayValue(value, column.type, regional)) : '')

/** Same value, for marking where subgroups and stages start (missing equals missing). */
const same = (a: CellValue, b: CellValue) => a === b

/** Subgroups from one column: fixed-size runs of rows, or runs of equal IDs. */
export function columnSubgroups(worksheet: Worksheet, column: number, spec: SubgroupSpec, regional: Regional): SubgroupData {
  const values = worksheet.columns[column]?.values ?? []
  const subgroups: CellValue[][] = []
  const rows: [number, number][] = []
  if (spec.kind === 'number') {
    const size = Math.max(1, Math.floor(spec.value))
    for (let start = 0; start < values.length; start += size) {
      const end = Math.min(values.length, start + size)
      subgroups.push(values.slice(start, end))
      rows.push([start + 1, end])
    }
    return { subgroups, labels: null, rows }
  }
  const ids = worksheet.columns[spec.column]
  const idValues = ids?.values ?? []
  const labels: string[] = []
  for (let row = 0; row < values.length; row++) {
    const id = idValues[row] ?? null
    if (row === 0 || !same(id, idValues[row - 1] ?? null)) {
      subgroups.push([])
      rows.push([row + 1, row + 1])
      labels.push(valueText(ids, id, regional))
    }
    subgroups[subgroups.length - 1].push(values[row])
    rows[rows.length - 1][1] = row + 1
  }
  return { subgroups, labels, rows }
}

/** One subgroup per row, across several columns. */
export function rowSubgroups(worksheet: Worksheet, columns: readonly number[]): SubgroupData {
  const length = Math.max(0, ...columns.map((index) => worksheet.columns[index]?.values.length ?? 0))
  const subgroups: CellValue[][] = []
  const rows: [number, number][] = []
  for (let row = 0; row < length; row++) {
    subgroups.push(columns.map((index) => worksheet.columns[index]?.values[row] ?? null))
    rows.push([row + 1, row + 1])
  }
  return { subgroups, labels: null, rows }
}

/**
 * Stages from a column: a new stage wherever its value changes from one point to the next, read at
 * each point's first row. No column (-1) gives no stages.
 */
export function stagesOf(worksheet: Worksheet, column: number, firstRows: readonly number[], regional: Regional): Stage[] {
  const stage = column >= 0 ? worksheet.columns[column] : undefined
  if (!stage) return []
  const out: Stage[] = []
  let previous: CellValue | undefined
  firstRows.forEach((row, point) => {
    const value = stage.values[row - 1] ?? null
    if (point === 0 || !same(value, previous ?? null)) out.push({ start: point, name: valueText(stage, value, regional) })
    previous = value
  })
  return out
}

/** Subgroup sizes for P, NP and U charts: a number for every row, or a column (missing sizes stay missing). */
export function attributeSizes(worksheet: Worksheet, length: number, spec: SubgroupSpec): (number | null)[] {
  if (spec.kind === 'number') return new Array<number | null>(length).fill(spec.value)
  const values = worksheet.columns[spec.column]?.values ?? []
  return Array.from({ length }, (_, row) => {
    const value = values[row]
    return typeof value === 'number' && Number.isFinite(value) ? value : null
  })
}
