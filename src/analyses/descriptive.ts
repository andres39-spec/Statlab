import type { Regional } from '../data/regional'
import { uniqueName, type CellValue, type Worksheet } from '../data/worksheet'
import type { PythonScript } from '../engine/protocol'

/** The conventional default statistics, in the usual order. */
export const STATISTICS = ['N', 'N*', 'Mean', 'SE Mean', 'StDev', 'Minimum', 'Q1', 'Median', 'Q3', 'Maximum'] as const
export type Statistic = (typeof STATISTICS)[number]

/** A column as the analysis names it, and how many decimals its data have (results show two more). */
export interface DescriptiveVariable {
  name: string
  decimals: number
}

export interface DescriptiveRow extends DescriptiveVariable {
  /** null where a statistic is undefined, such as the standard deviation of one value. */
  stats: Record<Statistic, number | null>
}

export interface DescriptiveResult {
  kind: 'descriptive'
  rows: DescriptiveRow[]
}

/** A column's name, or C1, C2… for an unnamed one (C2_2 if another column is already named C2). */
export function variableName(worksheet: Worksheet, index: number): string {
  const name = worksheet.columns[index]?.name
  if (name) return name
  const taken = new Set(worksheet.columns.map((column) => column.name.toLowerCase()).filter(Boolean))
  return uniqueName(`C${index + 1}`, taken)
}

/** Decimals of a number written to 6 significant digits: 9.85 has 2, 1/3 has 6, 1e-7 has 7. */
function decimalsOf(value: number): number {
  const [mantissa, exponent] = String(Number(value.toPrecision(6))).split('e')
  const decimals = mantissa.split('.')[1]?.length ?? 0
  return Math.max(0, decimals - Number(exponent ?? 0))
}

/** The most decimals any value has (at 6 significant digits), up to 10. */
export function dataDecimals(values: readonly CellValue[]): number {
  let most = 0
  for (const value of values) if (typeof value === 'number' && Number.isFinite(value)) most = Math.max(most, decimalsOf(value))
  return Math.min(most, 10)
}

/** A cell as the Rust engine reads it: a finite number, or null for what the script writes as nan. */
export const finiteOrNull = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? value : null)

/** The variables the script starts with, as plain data: the Rust engine's input (crates/statlab-engine/src/descriptive.rs). */
export interface DescriptiveInput {
  columns: { name: string; values: (number | null)[] }[]
}

/** A number as Python reads it back exactly: JavaScript's shortest round-trip form, or nan. */
const pythonNumber = (value: CellValue) => (typeof value === 'number' && Number.isFinite(value) ? String(value) : 'nan')

/** A Python list literal of a column's values, ten to a line. */
export function pythonValues(values: readonly CellValue[]): string {
  const lines: string[] = []
  for (let i = 0; i < values.length; i += 10) lines.push(`        ${values.slice(i, i + 10).map(pythonNumber).join(', ')},`)
  return lines.join('\n')
}

const CODE = (columns: string) => `# Descriptive statistics, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 and NumPy.
import numpy as np

nan = float("nan")

# The columns analyzed; nan marks a missing value (*).
columns = {
${columns}
}


def describe(values):
    """Counts, mean, standard error of the mean, standard deviation, quartiles and extremes."""
    x = np.array(values, dtype=float)
    data = x[~np.isnan(x)]
    n = data.size
    stats = {"N": n, "N*": x.size - n}
    if n == 0:
        return stats | dict.fromkeys(["Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"], nan)
    # A second pass corrects the rounding of the first, for data with many significant digits.
    mean = data.mean()
    mean += (data - mean).mean()
    # Sample standard deviation, with n - 1 in the denominator.
    stdev = np.sqrt(np.sum((data - mean) ** 2) / (n - 1)) if n > 1 else nan
    # Quartiles at rank (n + 1)p of the sorted data, interpolating between neighbours
    # (definition 6 of Hyndman and Fan, 1996; NIST/SEMATECH e-Handbook, section 7.2.6.2).
    q1, median, q3 = np.quantile(data, [0.25, 0.5, 0.75], method="weibull")
    return stats | {
        "Mean": mean,
        "SE Mean": stdev / np.sqrt(n),
        "StDev": stdev,
        "Minimum": data.min(),
        "Q1": q1,
        "Median": median,
        "Q3": q3,
        "Maximum": data.max(),
    }


result = {name: describe(values) for name, values in columns.items()}

# The table StatLab shows, at full precision.
statistics = ["N", "N*", "Mean", "SE Mean", "StDev", "Minimum", "Q1", "Median", "Q3", "Maximum"]
print("Variable".ljust(16) + "".join(name.rjust(12) for name in statistics))
for name, stats in result.items():
    print(name[:15].ljust(16) + "".join(f"{stats[s]:12.6g}" for s in statistics))
`

/** The Python that computes descriptive statistics of numeric columns, with their data written in, and the same data for the Rust engine. */
export function descriptiveScript(
  worksheet: Worksheet,
  columns: readonly number[],
): { script: PythonScript; variables: DescriptiveVariable[]; input: DescriptiveInput } {
  const variables = columns.map((index) => ({ name: variableName(worksheet, index), decimals: dataDecimals(worksheet.columns[index]?.values ?? []) }))
  const literal = columns
    .map((index, i) => `    ${JSON.stringify(variables[i].name)}: [\n${pythonValues(worksheet.columns[index]?.values ?? [])}\n    ],`)
    .join('\n')
  const input = { columns: columns.map((index, i) => ({ name: variables[i].name, values: (worksheet.columns[index]?.values ?? []).map(finiteOrNull) })) }
  return { script: { code: CODE(literal), packages: ['numpy'] }, variables, input }
}

const isStatValue = (value: unknown): value is number | null => value === null || (typeof value === 'number' && Number.isFinite(value))

/** The engine's result as rows, one per variable; null if it is not what the script returns. */
export function readDescriptive(value: unknown, variables: readonly DescriptiveVariable[]): DescriptiveResult | null {
  if (typeof value !== 'object' || value === null) return null
  const byName = value as Record<string, unknown>
  const rows: DescriptiveRow[] = []
  for (const variable of variables) {
    const stats = byName[variable.name]
    if (typeof stats !== 'object' || stats === null) return null
    const record = stats as Record<string, unknown>
    if (!STATISTICS.every((statistic) => isStatValue(record[statistic]))) return null
    rows.push({ ...variable, stats: Object.fromEntries(STATISTICS.map((s) => [s, record[s]])) as DescriptiveRow['stats'] })
  }
  return { kind: 'descriptive', rows }
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

/** Whether a value read from a project file is a complete descriptive result. */
export function isDescriptiveResult(value: unknown): value is DescriptiveResult {
  if (!isRecord(value) || value.kind !== 'descriptive' || !Array.isArray(value.rows)) return false
  return value.rows.every(
    (row: unknown) =>
      isRecord(row) &&
      typeof row.name === 'string' &&
      Number.isInteger(row.decimals) &&
      (row.decimals as number) >= 0 &&
      (row.decimals as number) <= 10 &&
      isRecord(row.stats) &&
      STATISTICS.every((statistic) => isStatValue((row.stats as Record<string, unknown>)[statistic])),
  )
}

/** Significant digits for values too large or too small for fixed decimals. */
const FALLBACK_DIGITS = 6

/**
 * A statistic as the results table shows it: counts as whole numbers; others with two more
 * decimals than the data, or 6 significant digits if that would show 0 or a huge number.
 */
export function formatStatistic(value: number | null, statistic: Statistic, decimals: number, regional: Regional): string {
  if (value === null) return '*'
  let text: string
  if (statistic === 'N' || statistic === 'N*') text = String(value)
  else {
    const fixed = value.toFixed(decimals + 2)
    text = Math.abs(value) >= 1e15 || (value !== 0 && Number(fixed) === 0) ? String(Number(value.toPrecision(FALLBACK_DIGITS))) : fixed
  }
  return regional.decimal === ',' ? text.replace('.', ',') : text
}
