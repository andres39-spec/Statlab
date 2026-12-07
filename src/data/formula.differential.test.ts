// @vitest-environment node
//
// The differential check for the formula language's Rust (crates/statlab-data, R5): every formula
// in v1's own tests, and seeded random formulas built from every function, operator and kind of
// name, broken ones among them, run in v1's TypeScript and in the Rust on seeded random worksheets
// and must give the same values, to the last bit, or the same error at the same place.
import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { differences, runData } from '../node/rustData'
import { calculate, evaluateFormula, FORMULA_FUNCTIONS, isReservedName, type FormulaValue } from './formula'
import { DISTRIBUTION_FUNCTIONS } from './distributions'
import { createRandom, type Random } from './random'
import { anyNumber, anyTimestamp, int, pick, randomWorksheet, typedText } from './differentialInputs'
import type { Worksheet } from './worksheet'

const SEED = Number(process.env.SEED ?? 20261207)

/**
 * The same outcome. Written differences: the platform's math library (see PLATFORM_MATH), and where a formula has an unexpected character beyond
 * U+FFFF (an emoji), v1's error detail is the first half of its UTF-16 pair, a lone surrogate no
 * Rust string can hold, and the Rust's is the whole character, at the same position.
 */
function same(label: string, typescript: unknown, rust: unknown) {
  const error = (outcome: unknown) => (outcome as { error?: { detail?: string } }).error
  const [t, r] = [error(typescript), error(rust)]
  if (t?.detail?.length === 1 && /^[\uD800-\uDBFF]$/.test(t.detail) && r?.detail?.length === 2 && r.detail[0] === t.detail) {
    typescript = { error: { ...t, detail: r.detail } }
  }
  expect(differences(typescript, rust, '', PLATFORM_MATH.test(label) ? 12 : Infinity), label).toEqual([])
}

/**
 * Formulas whose last bit depends on the platform's math library agree to 12 significant digits
 * (CLAUDE.md's differential standard) rather than to the last bit. V8's Math.sin, Math.cos,
 * Math.log, Math.log10 and Math.pow (so ^ and **) are not the libm crate's (FreeBSD's msun, which
 * the Rust's WebAssembly uses, as Firefox does for v1): they part in the last bit on about 1%, 0.7%,
 * 0.3%, 3% and some 1% of arguments (sin 24, cos 0.1, ln 14, log10 1/7, 7.8305 ** 21.345), and not
 * always toward the exact value, so v1 itself differs by browser there. EXP, TAN, ASIN, ACOS, ATAN
 * and SQRT agree to the bit on 12,000 arguments. The distribution functions use pow, exp and ln
 * throughout, and are held to the TypeScript point by point in distributions.differential.test.ts.
 * Every other formula agrees to the last bit.
 */
const PLATFORM_MATH = new RegExp(`\\^|\\*\\*|\\b(?:sin|cos|ln|log|log10|logten|${Object.keys(DISTRIBUTION_FUNCTIONS).join('|')})\\s*\\(`, 'i')

const day = (y: number, m: number, d: number) => Date.UTC(y, m - 1, d)

/** The worksheet of v1's formula tests. */
const TEST_SHEET: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [1, 2, 3] },
    { name: 'Line', type: 'text', values: ['A', 'B', 'A'] },
    { name: 'When', type: 'date', values: [day(2026, 12, 1), day(2026, 12, 2), null] },
    { name: 'Gaps', type: 'numeric', values: [5, null, 7] },
    { name: 'Lot code', type: 'text', values: [' x1 ', 'y2', null] },
  ],
}

/** Every string literal in v1's formula tests: the formulas, and the rest as text that should fail. */
function testLiterals(): string[] {
  const source = readFileSync(new URL('./formula.test.ts', import.meta.url), 'utf8')
  const literals = new Set<string>()
  for (const match of source.matchAll(/'((?:[^'\\\n]|\\.)*)'|"((?:[^"\\\n]|\\.)*)"|`([^`$\\]*)`/g)) {
    const raw = match[1] ?? match[2] ?? match[3]
    literals.add(raw.replace(/\\(.)/g, (_, ch: string) => ({ n: '\n', t: '\t' })[ch] ?? ch))
  }
  return [...literals]
}

const NAMES = ['Width', 'width', 'Line', "'Lot code'", "'Width_2'", 'Width_2', 'C1', 'c2', 'C3', 'C4', 'C5', 'C9', 'Diameter', 'gaps', "'When'", 'ans', 'x', 'X', 'total']
const WORDS = ['TRUE', 'false', '*', 'NOT', 'AND', 'ans']
const OPERATORS = ['+', '-', '*', '/', '^', '**', '&', '=', '==', '<>', '!=', '<', '<=', '>', '>=', 'AND', 'OR', '&&', '||', 'and']
const EXTRA_FUNCTIONS = ['LOG', 'ceil', 'Average', 'STD', 'LENGTH', 'SUBSTRING', 'NORMSDIST', 'NOSUCH', 'c1']

function literal(random: Random): string {
  const kind = random.next()
  if (kind < 0.5) {
    const x = Math.abs(anyNumber(random))
    return pick(random, [String(x), String(int(random, 0, 20)), String(int(random, 0, 3)), '0.5', '.5', '1e3', '2E-2', '1.', '7', '1e400', 'MOD(1e400, 2)'])
  }
  if (kind < 0.8) return `"${pick(random, ['A', 'B', 'a', 'Line 2', 'Line 10', '', 'x1', ' x1 ', '2026-12-01', '12/1/2026', '3.5', 'ß', 'É', 'Ab😀', 'say ""hi""'])}"`
  return pick(random, WORDS)
}

function expression(random: Random, depth: number): string {
  const kind = random.next()
  if (depth <= 0 || kind < 0.3) return random.next() < 0.5 ? literal(random) : pick(random, NAMES)
  if (kind < 0.42) return `${pick(random, ['-', '+', '!', 'NOT ', '--'])}${expression(random, depth - 1)}`
  if (kind < 0.7) return `${expression(random, depth - 1)} ${pick(random, OPERATORS)} ${expression(random, depth - 1)}`
  if (kind < 0.78) return `(${expression(random, depth - 1)})`
  const name = random.next() < 0.93 ? pick(random, FORMULA_FUNCTIONS) : pick(random, EXTRA_FUNCTIONS)
  const counts = ARGUMENT_COUNTS.get(name)
  const count = counts && random.next() < 0.85 ? pick(random, counts) : pick(random, [0, 1, 1, 2, 2, 3, 4, 5])
  const args = Array.from({ length: count }, () => expression(random, depth - 1))
  return `${random.next() < 0.2 ? name.toLowerCase() : name}(${args.join(pick(random, [', ', ',', '; ']))})`
}

/** The argument counts each function takes, found by asking v1. */
const ARGUMENT_COUNTS = new Map(
  FORMULA_FUNCTIONS.map((name) => {
    const counts = [0, 1, 2, 3, 4, 5].filter((count) => {
      const outcome = evaluateFormula(`${name}(${Array(count).fill('1').join(', ')})`, { columns: [] })
      return !('error' in outcome && outcome.error.code === 'arguments')
    })
    return [name, counts.length ? counts : [1]]
  }),
)

/** A random formula, now and then broken: cut short, with a stray character, or unbalanced. */
function formula(random: Random): string {
  const text = expression(random, int(random, 1, 4))
  const characters = Array.from(text) // Cut between characters, never inside an emoji's UTF-16 pair.
  const damage = random.next()
  if (damage < 0.06) return characters.slice(0, int(random, 0, characters.length)).join('')
  if (damage < 0.1) {
    const at = int(random, 0, characters.length)
    return characters.slice(0, at).join('') + pick(random, ['(', ')', ',', '"', "'", '#', '@', '$', '😀', '=', ' ', '\t', '١']) + characters.slice(at).join('')
  }
  if (damage < 0.12) return typedText(random)
  return text
}

/** A worksheet for formulas: random columns, or v1's test worksheet. */
const sheet = (random: Random): Worksheet => (random.next() < 0.3 ? TEST_SHEET : randomWorksheet(random))

describe('formulas', () => {
  it('lists the same functions and reserves the same names', () => {
    same('functions', FORMULA_FUNCTIONS, runData('formula.functions', {}))
    const names = [...FORMULA_FUNCTIONS, ...EXTRA_FUNCTIONS, ...NAMES, ...WORDS, 'let', 'C10', 'c0', 'True', 'Ans', 'and', 'Diameter', '', 'mean', 'ﬁ']
    for (const name of names) same(`isReservedName ${name}`, isReservedName(name), runData('formula.isReservedName', { name }))
  })

  it("agrees on every formula in v1's tests", () => {
    const random = createRandom(SEED + 10)
    for (const text of testLiterals()) {
      for (const worksheet of [TEST_SHEET, randomWorksheet(random)]) {
        same(`evaluate ${JSON.stringify(text)}`, evaluateFormula(text, worksheet), runData('formula.evaluate', { text, worksheet }))
      }
    }
  }, 120_000)

  // The gate review's case: a NaN (MOD of an infinity) among many values given to a function that
  // sorts, which crashed the Rust's sort and left v1's answer to where its sort put the NaN.
  it('agrees on MEDIAN with NaN among the values, at many lengths', () => {
    const random = createRandom(SEED + 13)
    for (let k = 0; k < 300; k++) {
      const n = int(random, 2, 4000)
      const worksheet: Worksheet = {
        columns: [
          { name: 'A', type: 'numeric', values: Array.from({ length: n }, () => anyNumber(random)) },
          { name: 'B', type: 'numeric', values: Array.from({ length: n }, () => random.next()) },
        ],
      }
      const p = pick(random, [0, 0.5, 0.99, 0.999, 1])
      for (const text of [`MEDIAN(IF(B > ${p}, A, MOD(1e400, 2)))`, `MEDIAN(A) + MEDIAN(IF(B < ${p}, -A, 0/0))`, `MEDIAN(B * 1e400 - B * 1e400)`]) {
        same(`evaluate ${text} on ${n} rows`, evaluateFormula(text, worksheet), runData('formula.evaluate', { text, worksheet }))
      }
    }
  }, 300_000)

  it('agrees on 50,000 seeded random formulas, broken ones among them', () => {
    const random = createRandom(SEED + 11)
    let results = 0
    for (let k = 0; k < 50_000; k++) {
      const text = formula(random)
      const worksheet = sheet(random)
      const outcome = evaluateFormula(text, worksheet)
      if ('result' in outcome) results++
      same(`evaluate ${JSON.stringify(text)}`, outcome, runData('formula.evaluate', { text, worksheet }))
    }
    expect(results, 'formulas that give values, not errors').toBeGreaterThan(12_000)
  }, 300_000)
})

describe('the super calculator', () => {
  const value = (random: Random): FormulaValue => {
    const type = pick(random, ['numeric', 'numeric', 'text', 'date'] as const)
    const scalar = random.next() < 0.5
    const values = Array.from({ length: scalar ? 1 : int(random, 0, 6) }, () => {
      if (random.next() < 0.15) return null
      if (type === 'numeric') return anyNumber(random)
      if (type === 'date') return anyTimestamp(random)
      return pick(random, ['A', 'B', 'Line 2', '', 'x1'])
    })
    return { type, values, scalar }
  }

  it('agrees on 10,000 seeded random lines, with and without variables and assignments', () => {
    const random = createRandom(SEED + 12)
    for (let k = 0; k < 10_000; k++) {
      const variables: Record<string, FormulaValue> = {}
      for (const name of ['x', 'ANS', 'Width', 'total', 'Ab']) if (random.next() < 0.4) variables[name] = value(random)
      const prefix = pick(random, ['', '', '', 'x = ', 'y := ', 'let total = ', 'LET Width=', ' Ab :=', 'mean = ', 'C1 = ', 'true = ', 'x == ', 'é = ', '1x = ', 'ans = '])
      const input = prefix + formula(random)
      const worksheet = sheet(random)
      same(
        `calculate ${JSON.stringify(input)}`,
        calculate(input, worksheet, variables),
        runData('formula.calculate', { input, worksheet, variables: Object.entries(variables) }),
      )
    }
  }, 300_000)
})
