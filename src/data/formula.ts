import { DISTRIBUTION_FUNCTIONS, type DistributionFunction } from './distributions'
import { formatDate, formatNumber } from './format'
import { parseNumber } from './parse'
import type { CellValue, ColumnType, Worksheet } from './worksheet'

/**
 * The Calc › Calculator formula language, in the conventional column-formula style, with Excel spellings
 * accepted: C1 or 'Column name' (or a bare name without spaces), "text", numbers
 * with a decimal point, + - * / ^ (or **), & to join text, = == <> != < <= > >=,
 * AND OR NOT (or && || !), * for a missing value, and functions such as MEAN(C1),
 * IF(cond, a, b) and ROUND(x, 2). Arguments are separated by , or ;.
 *
 * Formulas work row by row over the columns they name. Column functions (MEAN,
 * STDEV, N...) reduce a column to one value that then applies to every row.
 * Missing values carry through; undefined results (1/0, SQRT(-1)) are missing.
 *
 * `calculate` adds what the super calculator needs: variables (x = 2.5, or
 * x := 2.5, or LET x = 2.5), read back by name, and `ans` for the last answer.
 */

export type FormulaErrorCode =
  | 'empty'
  | 'unexpected'
  | 'unexpected-end'
  | 'unclosed'
  | 'unterminated-text'
  | 'unknown-column'
  | 'unknown-function'
  | 'arguments'
  | 'needs-numbers'
  | 'needs-text'
  | 'needs-dates'
  | 'cannot-compare'
  | 'if-types'
  | 'reserved-name'
  | 'unknown-name'

export interface FormulaError {
  code: FormulaErrorCode
  /** 0-based character position in the formula. */
  position: number
  /** The token, column or function the error is about. */
  detail?: string
}

/** What a formula produced: one value per row, or a single value for a constant. */
export interface FormulaResult {
  type: ColumnType
  values: CellValue[]
}

/** A calculated value, kept in a variable: one value (scalar) or a column of them. */
export interface FormulaValue extends FormulaResult {
  scalar: boolean
}

/** Variables by name; names ignore case. */
export type FormulaVariables = Readonly<Record<string, FormulaValue>>

class Failure extends Error {
  readonly error: FormulaError
  constructor(error: FormulaError) {
    super(error.code)
    this.error = error
  }
}
const fail = (code: FormulaErrorCode, position: number, detail?: string): never => {
  throw new Failure(detail === undefined ? { code, position } : { code, position, detail })
}

// ---- Tokens ------------------------------------------------------------------------

type TokenType = 'number' | 'text' | 'label' | 'name' | 'word' | 'op' | 'end'
interface Token {
  type: TokenType
  value: string
  position: number
}

const OPERATORS = ['**', '==', '<>', '!=', '<=', '>=', '&&', '||', '+', '-', '*', '/', '^', '&', '=', '<', '>', '(', ')', ',', ';', '!']
const NUMBER = /^(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/
const WORD = /^[\p{L}_][\p{L}\p{N}_]*/u

function quoted(text: string, start: number, quote: string): [string, number] {
  let value = ''
  let i = start + 1
  while (i < text.length) {
    if (text[i] === quote) {
      if (text[i + 1] !== quote) return [value, i + 1]
      value += quote // Doubled quote inside: one literal quote.
      i += 2
    } else {
      value += text[i++]
    }
  }
  return fail('unterminated-text', start)
}

function tokenize(text: string): Token[] {
  const tokens: Token[] = []
  let i = 0
  while (i < text.length) {
    const ch = text[i]
    if (/\s/.test(ch)) {
      i++
      continue
    }
    const rest = text.slice(i)
    const number = NUMBER.exec(rest)
    if (number) {
      tokens.push({ type: 'number', value: number[0], position: i })
      i += number[0].length
      continue
    }
    if (ch === '"' || ch === "'") {
      const [value, end] = quoted(text, i, ch)
      tokens.push({ type: ch === '"' ? 'text' : 'name', value, position: i })
      i = end
      continue
    }
    const word = WORD.exec(rest)
    if (word) {
      tokens.push({ type: /^c\d+$/i.test(word[0]) ? 'label' : 'word', value: word[0], position: i })
      i += word[0].length
      continue
    }
    const op = OPERATORS.find((candidate) => rest.startsWith(candidate))
    if (!op) fail('unexpected', i, ch)
    tokens.push({ type: 'op', value: op as string, position: i })
    i += (op as string).length
  }
  tokens.push({ type: 'end', value: '', position: text.length })
  return tokens
}

// ---- Syntax tree --------------------------------------------------------------------

type Node =
  | { kind: 'literal'; value: Vec; position: number }
  | { kind: 'column'; index: number; position: number }
  | { kind: 'unary'; op: string; arg: Node; position: number }
  | { kind: 'binary'; op: string; left: Node; right: Node; position: number }
  | { kind: 'call'; name: string; args: Node[]; position: number }

function parse(tokens: Token[], worksheet: Worksheet, variables?: FormulaVariables): Node {
  let i = 0
  const peek = () => tokens[i]
  const isOp = (...ops: string[]) => peek().type === 'op' && ops.includes(peek().value)
  const isWord = (word: string) => peek().type === 'word' && peek().value.toUpperCase() === word

  const columnIndex = (name: string) => worksheet.columns.findIndex((c) => c.name !== '' && c.name.toLowerCase() === name.toLowerCase())
  const columnByName = (name: string, position: number): Node => {
    const index = columnIndex(name)
    if (index < 0) fail('unknown-column', position, name)
    return { kind: 'column', index, position }
  }
  /** A bare word: a variable, else a column, else pi. */
  const named = (name: string, position: number): Node => {
    const variable = variables && findVariable(variables, name)
    if (variable) return { kind: 'literal', value: variableVec(variable), position }
    if (columnIndex(name) < 0) {
      if (name.toUpperCase() === 'PI') return { kind: 'literal', value: scalar('number', Math.PI), position }
      if (variables) fail('unknown-name', position, name)
    }
    return columnByName(name, position)
  }

  const binaryLoop = (next: () => Node, match: () => string | null): Node => {
    let left = next()
    for (let op = match(); op; op = match()) {
      const position = peek().position
      i++
      left = { kind: 'binary', op, left, right: next(), position }
    }
    return left
  }

  const or = (): Node => binaryLoop(and, () => (isWord('OR') || isOp('||') ? 'or' : null))
  const and = (): Node => binaryLoop(not, () => (isWord('AND') || isOp('&&') ? 'and' : null))
  const not = (): Node => {
    if (isWord('NOT') || isOp('!')) {
      const position = peek().position
      i++
      return { kind: 'unary', op: 'not', arg: not(), position }
    }
    return comparison()
  }
  const comparison = (): Node => {
    const left = concat()
    if (isOp('=', '==', '<>', '!=', '<', '<=', '>', '>=')) {
      const token = tokens[i++]
      const op = token.value === '==' ? '=' : token.value === '!=' ? '<>' : token.value
      return { kind: 'binary', op, left, right: concat(), position: token.position }
    }
    return left
  }
  const concat = (): Node => binaryLoop(additive, () => (isOp('&') ? '&' : null))
  const additive = (): Node => binaryLoop(multiplicative, () => (isOp('+', '-') ? peek().value : null))
  const multiplicative = (): Node => binaryLoop(unary, () => (isOp('*', '/') ? peek().value : null))
  const unary = (): Node => {
    if (isOp('-', '+')) {
      const token = tokens[i++]
      return { kind: 'unary', op: token.value, arg: unary(), position: token.position }
    }
    return power()
  }
  const power = (): Node => {
    const base = primary()
    if (isOp('^', '**')) {
      const position = tokens[i++].position
      return { kind: 'binary', op: '^', left: base, right: unary(), position }
    }
    return base
  }
  const primary = (): Node => {
    const token = tokens[i]
    switch (token.type) {
      case 'number':
        i++
        return { kind: 'literal', value: scalar('number', Number(token.value)), position: token.position }
      case 'text':
        i++
        return { kind: 'literal', value: scalar('text', token.value), position: token.position }
      case 'label':
        i++
        return { kind: 'column', index: Number(token.value.slice(1)) - 1, position: token.position }
      case 'name':
        i++
        return columnByName(token.value, token.position)
      case 'end':
        return fail('unexpected-end', token.position)
      case 'word': {
        i++
        if (isOp('(')) {
          const name = token.value.toUpperCase()
          if (!FUNCTIONS[ALIASES[name] ?? name]) fail('unknown-function', token.position, token.value)
          const open = peek().position
          i++
          const args: Node[] = []
          if (!isOp(')')) {
            args.push(or())
            while (isOp(',', ';')) {
              i++
              args.push(or())
            }
          }
          if (!isOp(')')) fail(peek().type === 'end' ? 'unclosed' : 'unexpected', peek().type === 'end' ? open : peek().position, peek().value || undefined)
          i++
          return { kind: 'call', name: ALIASES[name] ?? name, args, position: token.position }
        }
        const upper = token.value.toUpperCase()
        if (upper === 'TRUE' || upper === 'FALSE') return { kind: 'literal', value: scalar('bool', upper === 'TRUE'), position: token.position }
        return named(token.value, token.position)
      }
      case 'op':
        if (token.value === '*') {
          i++
          return { kind: 'literal', value: scalar('missing', null), position: token.position }
        }
        if (token.value === '(') {
          i++
          const inner = or()
          if (!isOp(')')) fail(peek().type === 'end' ? 'unclosed' : 'unexpected', peek().type === 'end' ? token.position : peek().position, peek().value || undefined)
          i++
          return inner
        }
    }
    return fail('unexpected', token.position, token.value)
  }

  if (tokens[0].type === 'end') fail('empty', 0)
  const tree = or()
  if (peek().type !== 'end') fail('unexpected', peek().position, peek().value)
  return tree
}

// ---- Values -------------------------------------------------------------------------

type Kind = 'number' | 'text' | 'date' | 'bool' | 'missing'
type Scalar = number | string | boolean | null
/** A value per row, or one value for every row (scalar). */
interface Vec {
  kind: Kind
  scalar: boolean
  values: Scalar[]
}

const scalar = (kind: Kind, value: Scalar): Vec => ({ kind, scalar: true, values: [value] })
const DAY_MS = 86_400_000

const at = (v: Vec, row: number): Scalar => (v.scalar ? v.values[0] : (v.values[row] ?? null))
const isNumeric = (v: Vec) => v.kind === 'number' || v.kind === 'bool' || v.kind === 'missing'
const asNumber = (value: Scalar): number | null =>
  typeof value === 'number' ? value : typeof value === 'boolean' ? (value ? 1 : 0) : null
const finite = (x: number | null): number | null => (x !== null && Number.isFinite(x) ? x : null)

interface Context {
  rows: number
  worksheet: Worksheet
}

/** Apply `fn` row by row over the arguments; the result is scalar when every argument is. */
function rowwise(ctx: Context, kind: Kind, args: Vec[], fn: (...values: Scalar[]) => Scalar): Vec {
  const isScalar = args.every((a) => a.scalar)
  const length = isScalar ? 1 : ctx.rows
  const values: Scalar[] = new Array(length)
  for (let r = 0; r < length; r++) values[r] = fn(...args.map((a) => at(a, r)))
  return { kind, scalar: isScalar, values }
}

const needNumbers = (args: Vec[], position: number, detail: string) => {
  if (!args.every(isNumeric)) fail('needs-numbers', position, detail)
}

/** A numeric function of one value; missing in, missing out. */
const math1 = (fn: (x: number) => number): FunctionSpec => ({
  min: 1,
  max: 1,
  run: (ctx, [x], position, name) => {
    needNumbers([x], position, name)
    return rowwise(ctx, 'number', [x], (v) => {
      const n = asNumber(v)
      return n === null ? null : finite(fn(n))
    })
  },
})

/** All non-missing values of the arguments, for column functions. */
function collect(args: Vec[], ctx: Context): Scalar[] {
  const out: Scalar[] = []
  for (const a of args) {
    const length = a.scalar ? 1 : ctx.rows
    for (let r = 0; r < length; r++) {
      const v = at(a, r)
      if (v !== null) out.push(v)
    }
  }
  return out
}

/** Neumaier's compensated sum, accurate for long columns of large, close values. */
function sum(values: readonly number[]): number {
  let total = 0
  let compensation = 0
  for (const x of values) {
    const t = total + x
    compensation += Math.abs(total) >= Math.abs(x) ? total - t + x : x - t + total
    total = t
  }
  return total + compensation
}

const mean = (values: readonly number[]) => sum(values) / values.length

/** Sample variance by the corrected two-pass algorithm (Chan, Golub and LeVeque). */
function variance(values: readonly number[]): number | null {
  const n = values.length
  if (n < 2) return null
  const m = mean(values)
  const deviations = values.map((x) => x - m)
  const d = sum(deviations)
  return (sum(deviations.map((x) => x * x)) - (d * d) / n) / (n - 1)
}

// Folds, since spreading a long column into Math.min(...values) overflows the call stack.
const smallest = (values: readonly number[]) => values.reduce((m, x) => Math.min(m, x), Infinity)
const largest = (values: readonly number[]) => values.reduce((m, x) => Math.max(m, x), -Infinity)

function median(values: readonly number[]): number | null {
  if (values.length === 0) return null
  const sorted = [...values].sort((a, b) => a - b)
  const mid = sorted.length >> 1
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2
}

/** A column function over numbers (or dates for MIN, MAX and RANGE). */
const aggregate = (fn: (values: number[]) => number | null, allowDates = false, dateResult = false): FunctionSpec => ({
  min: 1,
  max: Infinity,
  run: (ctx, args, position, name) => {
    const dates = args.some((a) => a.kind === 'date')
    if (!args.every((a) => isNumeric(a) || (allowDates && a.kind === 'date'))) fail('needs-numbers', position, name)
    const numbers = collect(args, ctx).map(asNumber).filter((x): x is number => x !== null)
    const result = numbers.length ? finite(fn(numbers)) : null
    return scalar(dates && dateResult ? 'date' : 'number', result)
  },
})

/** Round half away from zero to `digits` decimals, decimally: ROUND(1.005, 2) is 1.01. */
function round(x: number, digits: number): number {
  const shift = (value: number, by: number) => {
    const [mantissa, exponent] = value.toExponential().split('e')
    return Number(`${mantissa}e${Number(exponent) + by}`)
  }
  return Math.sign(x) * shift(Math.round(shift(Math.abs(x), digits)), -digits)
}

const toText = (v: Scalar, kind: Kind): string | null => {
  if (v === null) return null
  if (typeof v === 'string') return v
  if (typeof v === 'boolean') return v ? 'TRUE' : 'FALSE'
  return kind === 'date' ? formatDate(v, { decimal: '.', dateOrder: 'ymd' }) : formatNumber(v, { decimal: '.', dateOrder: 'ymd' })
}

const needText = (args: Vec[], position: number, name: string) => {
  if (!args.every((a) => a.kind === 'text' || a.kind === 'missing')) fail('needs-text', position, name)
}

const text1 = (fn: (s: string, ...rest: number[]) => string | number, extra = 0): FunctionSpec => ({
  min: 1,
  max: 1 + extra,
  run: (ctx, args, position, name) => {
    needText([args[0]], position, name)
    needNumbers(args.slice(1), position, name)
    const kind = typeof fn('', 0, 0) === 'number' ? 'number' : 'text'
    return rowwise(ctx, kind, args, (s, ...rest) => {
      const numbers = rest.map(asNumber)
      if (s === null || numbers.some((n) => n === null)) return null
      const out = fn(String(s), ...(numbers as number[]))
      return out === '' ? null : out
    })
  },
})

const datePart = (fn: (d: Date) => number): FunctionSpec => ({
  min: 1,
  max: 1,
  run: (ctx, [x], position, name) => {
    if (x.kind !== 'date' && x.kind !== 'missing') fail('needs-dates', position, name)
    return rowwise(ctx, 'number', [x], (v) => (typeof v === 'number' ? fn(new Date(v)) : null))
  },
})

interface FunctionSpec {
  min: number
  max: number
  run: (ctx: Context, args: Vec[], position: number, name: string) => Vec
}

/** A probability function, row by row; missing optional arguments take their defaults. */
const distribution = ({ required, defaults, fn }: DistributionFunction): FunctionSpec => ({
  min: required,
  max: required + defaults.length,
  run: (ctx, args, position, name) => {
    needNumbers(args, position, name)
    return rowwise(ctx, 'number', args, (...values) => {
      const numbers = values.map(asNumber)
      if (numbers.some((n) => n === null)) return null
      const full = [...(numbers as number[]), ...defaults.slice(numbers.length - required)]
      return finite(fn(...full))
    })
  },
})

const FUNCTIONS: Record<string, FunctionSpec> = {
  // Row by row
  ABS: math1(Math.abs),
  SQRT: math1((x) => (x < 0 ? NaN : Math.sqrt(x))),
  EXP: math1(Math.exp),
  LN: math1((x) => (x <= 0 ? NaN : Math.log(x))),
  LOG10: math1((x) => (x <= 0 ? NaN : Math.log10(x))),
  SIN: math1(Math.sin),
  COS: math1(Math.cos),
  TAN: math1(Math.tan),
  ASIN: math1(Math.asin),
  ACOS: math1(Math.acos),
  ATAN: math1(Math.atan),
  SIGN: math1(Math.sign),
  FLOOR: math1(Math.floor),
  CEILING: math1(Math.ceil),
  ROUND: {
    min: 1,
    max: 2,
    run: (ctx, args, position, name) => {
      needNumbers(args, position, name)
      return rowwise(ctx, 'number', args, (x, d = 0) => {
        const [n, digits] = [asNumber(x), asNumber(d)]
        return n === null || digits === null ? null : finite(round(n, Math.trunc(digits)))
      })
    },
  },
  MOD: {
    min: 2,
    max: 2,
    run: (ctx, args, position, name) => {
      needNumbers(args, position, name)
      return rowwise(ctx, 'number', args, (a, b) => {
        const [x, y] = [asNumber(a), asNumber(b)]
        return x === null || y === null || y === 0 ? null : x - y * Math.floor(x / y)
      })
    },
  },
  PI: { min: 0, max: 0, run: () => scalar('number', Math.PI) },
  ISMISSING: { min: 1, max: 1, run: (ctx, [x]) => rowwise(ctx, 'bool', [x], (v) => v === null) },
  IF: {
    min: 3,
    max: 3,
    run: (ctx, [condition, a, b], position, name) => {
      if (!isNumeric(condition)) fail('needs-numbers', position, name)
      const kinds = [a.kind, b.kind].filter((k) => k !== 'missing').map((k) => (k === 'bool' ? 'number' : k))
      if (kinds.length === 2 && kinds[0] !== kinds[1]) fail('if-types', position, name)
      const kind = (kinds[0] as Kind | undefined) ?? 'number'
      return rowwise(ctx, kind, [condition, a, b], (c, x, y) => {
        const n = asNumber(c)
        return n === null ? null : n !== 0 ? x : y
      })
    },
  },

  // Column functions
  MEAN: aggregate(mean),
  MEDIAN: aggregate(median),
  STDEV: aggregate((values) => {
    const v = variance(values)
    return v === null ? null : Math.sqrt(Math.max(v, 0))
  }),
  SUM: aggregate(sum),
  MIN: aggregate(smallest, true, true),
  MAX: aggregate(largest, true, true),
  RANGE: {
    min: 1,
    max: Infinity,
    run: (ctx, args, position, name) => {
      const result = aggregate((values) => largest(values) - smallest(values), true).run(ctx, args, position, name)
      // A range of dates is a number of days.
      const days = args.some((a) => a.kind === 'date')
      const value = result.values[0] as number | null
      return scalar('number', days && value !== null ? value / DAY_MS : value)
    },
  },
  N: { min: 1, max: Infinity, run: (ctx, args) => scalar('number', collect(args, ctx).length) },
  COUNT: {
    min: 1,
    max: Infinity,
    run: (ctx, args) => scalar('number', args.reduce((total, a) => total + (a.scalar ? 1 : ctx.rows), 0)),
  },
  NMISS: {
    min: 1,
    max: Infinity,
    run: (ctx, args) => {
      const total = args.reduce((n, a) => n + (a.scalar ? 1 : ctx.rows), 0)
      return scalar('number', total - collect(args, ctx).length)
    },
  },

  // Text
  UPPER: text1((s) => s.toUpperCase()),
  LOWER: text1((s) => s.toLowerCase()),
  TRIM: text1((s) => s.trim()),
  LEN: text1((s) => s.length),
  LEFT: text1((s, n) => s.slice(0, Math.max(0, n)), 1),
  RIGHT: text1((s, n) => (n <= 0 ? '' : s.slice(-n)), 1),
  MID: text1((s, start, length) => s.slice(Math.max(0, start - 1), Math.max(0, start - 1) + Math.max(0, length)), 2),
  CONCATENATE: {
    min: 1,
    max: Infinity,
    run: (ctx, args) =>
      rowwise(ctx, 'text', args, (...values) => {
        const parts = values.map((v, i) => toText(v, args[i].kind))
        return parts.some((p) => p === null) ? null : parts.join('')
      }),
  },
  TEXT: { min: 1, max: 1, run: (ctx, [x]) => rowwise(ctx, 'text', [x], (v) => toText(v, x.kind)) },
  VALUE: {
    min: 1,
    max: 1,
    run: (ctx, [x], position, name) => {
      needText([x], position, name)
      return rowwise(ctx, 'number', [x], (v) => (typeof v === 'string' ? parseNumber(v, '.') : null))
    },
  },

  // Dates
  YEAR: datePart((d) => d.getUTCFullYear()),
  MONTH: datePart((d) => d.getUTCMonth() + 1),
  DAY: datePart((d) => d.getUTCDate()),
  HOUR: datePart((d) => d.getUTCHours()),
  MINUTE: datePart((d) => d.getUTCMinutes()),
  SECOND: datePart((d) => d.getUTCSeconds()),
  WEEKDAY: datePart((d) => ((d.getUTCDay() + 6) % 7) + 1),
  DATE: {
    min: 3,
    max: 3,
    run: (ctx, args, position, name) => {
      needNumbers(args, position, name)
      return rowwise(ctx, 'date', args, (y, m, d) => {
        const [year, month, dayOfMonth] = [asNumber(y), asNumber(m), asNumber(d)]
        if (year === null || month === null || dayOfMonth === null) return null
        const date = new Date(0)
        date.setUTCFullYear(year, month - 1, dayOfMonth)
        const valid = date.getUTCMonth() === month - 1 && date.getUTCDate() === dayOfMonth
        return valid ? date.getTime() : null
      })
    },
  },

  // Probability distributions, factorials and combinations
  ...Object.fromEntries(Object.entries(DISTRIBUTION_FUNCTIONS).map(([name, spec]) => [name, distribution(spec)])),
}

const ALIASES: Record<string, string> = {
  LOG: 'LOG10',
  LOGTEN: 'LOG10',
  CEIL: 'CEILING',
  AVERAGE: 'MEAN',
  STD: 'STDEV',
  LENGTH: 'LEN',
  SUBSTRING: 'MID',
  NORMSDIST: 'NORMCDF',
  NORMSINV: 'NORMINV',
}

/** Function names the calculator offers, for its list. */
export const FORMULA_FUNCTIONS = Object.keys(FUNCTIONS)

// ---- Evaluation ---------------------------------------------------------------------

function columnVec(worksheet: Worksheet, index: number): Vec {
  const column = worksheet.columns[index]
  if (!column) return { kind: 'missing', scalar: false, values: [] }
  const kind: Kind = column.type === 'numeric' ? 'number' : column.type
  return { kind, scalar: false, values: column.values as Scalar[] }
}

const COMPARE: Record<string, (c: number) => boolean> = {
  '=': (c) => c === 0,
  '<>': (c) => c !== 0,
  '<': (c) => c < 0,
  '<=': (c) => c <= 0,
  '>': (c) => c > 0,
  '>=': (c) => c >= 0,
}

function evaluate(node: Node, ctx: Context): Vec {
  switch (node.kind) {
    case 'literal':
      return node.value
    case 'column':
      return columnVec(ctx.worksheet, node.index)
    case 'unary': {
      const arg = evaluate(node.arg, ctx)
      if (node.op === 'not') {
        needNumbers([arg], node.position, 'NOT')
        return rowwise(ctx, 'bool', [arg], (v) => {
          const n = asNumber(v)
          return n === null ? null : n === 0
        })
      }
      needNumbers([arg], node.position, node.op)
      return rowwise(ctx, 'number', [arg], (v) => {
        const n = asNumber(v)
        return n === null ? null : node.op === '-' ? -n : n
      })
    }
    case 'call': {
      const spec = FUNCTIONS[node.name]
      if (node.args.length < spec.min || node.args.length > spec.max) fail('arguments', node.position, node.name)
      return spec.run(ctx, node.args.map((arg) => evaluate(arg, ctx)), node.position, node.name)
    }
    case 'binary':
      return binary(node.op, evaluate(node.left, ctx), evaluate(node.right, ctx), node.position, ctx)
  }
}

function binary(op: string, a: Vec, b: Vec, position: number, ctx: Context): Vec {
  if (op === '&') {
    return rowwise(ctx, 'text', [a, b], (x, y) => {
      const [s, t] = [toText(x, a.kind), toText(y, b.kind)]
      return s === null || t === null ? null : s + t
    })
  }
  if (op === 'and' || op === 'or') {
    needNumbers([a, b], position, op.toUpperCase())
    return rowwise(ctx, 'bool', [a, b], (x, y) => {
      const [p, q] = [asNumber(x), asNumber(y)]
      if (p === null || q === null) return null
      return op === 'and' ? p !== 0 && q !== 0 : p !== 0 || q !== 0
    })
  }
  if (op in COMPARE) {
    const kinds = new Set([a.kind, b.kind].filter((k) => k !== 'missing').map((k) => (k === 'bool' ? 'number' : k)))
    if (kinds.size > 1) fail('cannot-compare', position, op)
    const test = COMPARE[op]
    return rowwise(ctx, 'bool', [a, b], (x, y) => {
      if (x === null || y === null) return null
      if (typeof x === 'string' && typeof y === 'string') return test(x === y ? 0 : x.localeCompare(y))
      const [p, q] = [asNumber(x), asNumber(y)]
      return p === null || q === null ? null : test(p - q)
    })
  }

  // Arithmetic, with dates: date ± days, date - date in days.
  const isDate = (v: Vec) => v.kind === 'date'
  const numericOr = (v: Vec, allowDate: boolean) => isNumeric(v) || (allowDate && isDate(v))
  let kind: Kind = 'number'
  let scale: (x: number) => number = (x) => x
  if (op === '+' && (isDate(a) || isDate(b))) {
    if (isDate(a) && isDate(b)) fail('needs-numbers', position, op)
    kind = 'date'
  } else if (op === '-' && isDate(a)) {
    kind = isDate(b) ? 'number' : 'date'
    if (isDate(b)) scale = (ms) => ms / DAY_MS
  }
  if (!numericOr(a, op === '+' || op === '-') || !numericOr(b, op === '+' || (op === '-' && isDate(a)))) {
    fail('needs-numbers', position, op)
  }
  // Day counts added to or taken from a date are in days.
  const daysToMs = (v: Vec, x: number) => (kind === 'date' && !isDate(v) ? x * DAY_MS : x)
  return rowwise(ctx, kind, [a, b], (x, y) => {
    const [p, q] = [asNumber(x), asNumber(y)]
    if (p === null || q === null) return null
    const [l, r] = [daysToMs(a, p), daysToMs(b, q)]
    switch (op) {
      case '+':
        return finite(l + r)
      case '-':
        return finite(scale(l - r))
      case '*':
        return finite(l * r)
      case '/':
        return r === 0 ? null : finite(l / r)
      default:
        return finite(l ** r)
    }
  })
}

/** The lengths of the columns (and column variables) a formula reads, to know how many rows it covers. */
function referencedLengths(node: Node, worksheet: Worksheet, out: number[] = []): number[] {
  if (node.kind === 'column') out.push(worksheet.columns[node.index]?.values.length ?? 0)
  else if (node.kind === 'literal' && !node.value.scalar) out.push(node.value.values.length)
  else if (node.kind === 'unary') referencedLengths(node.arg, worksheet, out)
  else if (node.kind === 'binary') referencedLengths(node.right, worksheet, referencedLengths(node.left, worksheet, out))
  else if (node.kind === 'call') node.args.forEach((arg) => referencedLengths(arg, worksheet, out))
  return out
}

/** Parse and evaluate; throws Failure. */
function run(text: string, worksheet: Worksheet, variables?: FormulaVariables): FormulaValue {
  const tree = parse(tokenize(text), worksheet, variables)
  const rows = Math.max(1, ...referencedLengths(tree, worksheet))
  const vec = evaluate(tree, { rows, worksheet })
  const values = vec.scalar ? [vec.values[0]] : vec.values.slice(0, rows)
  const type: ColumnType = vec.kind === 'text' ? 'text' : vec.kind === 'date' ? 'date' : 'numeric'
  const cells: CellValue[] = values.map((v) => {
    if (v === null || v === undefined) return null
    if (typeof v === 'boolean') return v ? 1 : 0
    if (typeof v === 'string') return v === '' ? null : v
    return Number.isFinite(v) ? v : null
  })
  return { type, values: cells, scalar: vec.scalar }
}

/** Evaluate a formula against the worksheet. */
export function evaluateFormula(text: string, worksheet: Worksheet): { result: FormulaResult } | { error: FormulaError } {
  try {
    const { type, values } = run(text, worksheet)
    return { result: { type, values } }
  } catch (caught) {
    if (caught instanceof Failure) return { error: caught.error }
    throw caught
  }
}

// ---- Variables, for the super calculator ---------------------------------------------

const findVariable = (variables: FormulaVariables, name: string): FormulaValue | undefined => {
  const key = Object.keys(variables).find((k) => k.toLowerCase() === name.toLowerCase())
  return key === undefined ? undefined : variables[key]
}

const variableVec = ({ type, values, scalar: isScalar }: FormulaValue): Vec => ({
  kind: type === 'numeric' ? 'number' : type,
  scalar: isScalar,
  values: isScalar ? [values[0] ?? null] : (values as Scalar[]),
})

/** `name =`, `name :=` or `LET name =` at the start of a line; a lone = only, since == compares. */
const ASSIGNMENT = /^(\s*(?:let\s+)?)([\p{L}_][\p{L}\p{N}_]*)\s*(?::=|=(?!=))\s*/iu
/** Lines that start like this compare instead: C1 = 5 is a test on the column. */
const COMPARES = /^(c\d+|true|false)$/i
const KEYWORDS = new Set(['AND', 'OR', 'NOT', 'ANS'])

/** Whether a name is taken by a function, a keyword or `ans`, so a variable cannot use it. */
export const isReservedName = (name: string) => {
  const upper = name.toUpperCase()
  return KEYWORDS.has(upper) || upper in FUNCTIONS || upper in ALIASES || COMPARES.test(name)
}

export interface Calculation {
  /** The variable the result was stored in, if the line named one. */
  name: string | null
  value: FormulaValue
}

/**
 * Evaluate one line of the super calculator: a formula, or `name = formula` to
 * store the result in a variable. Variables shadow bare column names; quoted
 * names and labels such as C1 always mean columns. The worksheet never changes.
 */
export function calculate(input: string, worksheet: Worksheet, variables: FormulaVariables): { calculation: Calculation } | { error: FormulaError } {
  const match = ASSIGNMENT.exec(input)
  const assigns = match !== null && !COMPARES.test(match[2])
  const offset = assigns ? match[0].length : 0
  try {
    if (assigns && isReservedName(match[2])) fail('reserved-name', match[1].length, match[2])
    const value = run(input.slice(offset), worksheet, variables)
    return { calculation: { name: assigns ? match[2] : null, value } }
  } catch (caught) {
    if (!(caught instanceof Failure)) throw caught
    const error = caught.error
    return { error: error.code === 'reserved-name' ? error : { ...error, position: error.position + offset } }
  }
}
