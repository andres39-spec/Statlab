import { describe, expect, it } from 'vitest'
import { calculate, evaluateFormula, type FormulaResult, type FormulaValue } from './formula'
import type { Worksheet } from './worksheet'

const day = (y: number, m: number, d: number) => Date.UTC(y, m - 1, d)

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [1, 2, 3] },
    { name: 'Line', type: 'text', values: ['A', 'B', 'A'] },
    { name: 'When', type: 'date', values: [day(2026, 12, 1), day(2026, 12, 2), null] },
    { name: 'Gaps', type: 'numeric', values: [5, null, 7] },
    { name: 'Lot code', type: 'text', values: [' x1 ', 'y2', null] },
  ],
}

function run(text: string, worksheet: Worksheet = ws): FormulaResult {
  const outcome = evaluateFormula(text, worksheet)
  if ('error' in outcome) throw new Error(`${text}: ${JSON.stringify(outcome.error)}`)
  return outcome.result
}
const values = (text: string, worksheet?: Worksheet) => run(text, worksheet).values
const error = (text: string) => {
  const outcome = evaluateFormula(text, ws)
  if (!('error' in outcome)) throw new Error(`${text} should fail`)
  return outcome.error
}

describe('arithmetic', () => {
  it.each([
    ['1 + 2 * 3', 7],
    ['(1 + 2) * 3', 9],
    ['7 / 2', 3.5],
    ['2 ^ 3', 8],
    ['2 ** 3', 8],
    ['2 ^ 3 ^ 2', 512], // Right-associative.
    ['-2 ^ 2', -4], // Powers bind tighter than a leading minus, as in mathematics.
    ['--3', 3],
    ['1e3 + .5', 1000.5],
  ])('%s = %d', (text, expected) => {
    expect(values(text)).toEqual([expected])
  })

  it('gives missing for undefined results: division by zero, square root of a negative, log of zero', () => {
    expect(values('1 / 0')).toEqual([null])
    expect(values('SQRT(-1)')).toEqual([null])
    expect(values('LN(0)')).toEqual([null])
  })
})

describe('columns', () => {
  it('refer to columns by label, quoted name or bare name, ignoring case', () => {
    expect(values('C1 * 2')).toEqual([2, 4, 6])
    expect(values('c1 * 2')).toEqual([2, 4, 6])
    expect(values("'Diameter' + 1")).toEqual([2, 3, 4])
    expect(values('diameter + 1')).toEqual([2, 3, 4])
    expect(values("LEN('Lot code')")).toEqual([4, 2, null])
  })

  it('carry missing values through, and * writes one', () => {
    expect(values('Gaps * 2')).toEqual([10, null, 14])
    expect(values('IF(C1 > 1, C1, *)')).toEqual([null, 2, 3])
  })

  it('treat a column with no data as all missing', () => {
    expect(values('C1 + C9')).toEqual([null, null, null])
  })
})

describe('comparisons and logic', () => {
  it('store true and false as 1 and 0', () => {
    const result = run('C1 >= 2')
    expect(result).toEqual({ type: 'numeric', values: [0, 1, 1] })
  })

  it('compare text exactly, with = or ==, <> or !=', () => {
    expect(values('Line = "A"')).toEqual([1, 0, 1])
    expect(values('Line == "A"')).toEqual([1, 0, 1])
    expect(values('Line <> "A"')).toEqual([0, 1, 0])
    expect(values('Line != "A"')).toEqual([0, 1, 0])
  })

  it('combine with AND, OR and NOT, or && || !', () => {
    expect(values('C1 > 1 AND Line = "A"')).toEqual([0, 0, 1])
    expect(values('C1 > 1 && Line = "A"')).toEqual([0, 0, 1])
    expect(values('C1 = 1 OR Line = "B"')).toEqual([1, 1, 0])
    expect(values('NOT (C1 = 1)')).toEqual([0, 1, 1])
    expect(values('!(C1 = 1)')).toEqual([0, 1, 1])
  })
})

describe('text', () => {
  it('joins with &, converting numbers', () => {
    expect(run('Line & "-" & C1')).toEqual({ type: 'text', values: ['A-1', 'B-2', 'A-3'] })
  })

  it.each([
    ['UPPER("abc")', 'ABC'],
    ['LOWER("ABC")', 'abc'],
    ['LEFT("Diameter", 3)', 'Dia'],
    ['RIGHT("Diameter", 3)', 'ter'],
    ['MID("Diameter", 2, 3)', 'iam'],
    ['TRIM("  a b  ")', 'a b'],
    ['CONCATENATE("a", 1, "b")', 'a1b'],
    ['TEXT(2.5)', '2.5'],
  ])('%s = %s', (text, expected) => {
    expect(values(text)).toEqual([expected])
  })

  it('reads numbers from text', () => {
    expect(values('VALUE("2,5") + VALUE("1.5")')).toEqual([4])
    expect(values('VALUE("n/a")')).toEqual([null])
  })
})

describe('dates', () => {
  it('take date parts', () => {
    expect(values('YEAR(When)')).toEqual([2026, 2026, null])
    expect(values('MONTH(When) * 100 + DAY(When)')).toEqual([1201, 1202, null])
    expect(values('WEEKDAY(DATE(2026, 12, 2))')).toEqual([3]) // A Wednesday; Monday is 1.
  })

  it('add days to a date, and subtract dates in days', () => {
    expect(run('When + 1')).toEqual({ type: 'date', values: [day(2026, 12, 2), day(2026, 12, 3), null] })
    expect(values('When - DATE(2026, 11, 30)')).toEqual([1, 2, null])
  })
})

describe('column functions', () => {
  it('take the minimum and maximum of long columns (spreading them into Math.min overflowed until R5)', () => {
    const long: Worksheet = { columns: [{ name: '', type: 'numeric', values: Array.from({ length: 200_000 }, (_, i) => i) }] }
    expect(values('MAX(C1) - MIN(C1)', long)).toEqual([199_999])
  })

  it('reduce a column to one value, which then applies to every row', () => {
    expect(values('MEAN(C1)')).toEqual([2])
    expect(values('C1 - MEAN(C1)')).toEqual([-1, 0, 1])
  })

  it('skip missing values', () => {
    expect(values('MEAN(Gaps)')).toEqual([6])
    expect(values('N(Gaps)')).toEqual([2])
    expect(values('NMISS(Gaps)')).toEqual([1])
    expect(values('COUNT(Gaps)')).toEqual([3])
  })

  it.each([
    ['SUM', 15],
    ['MIN', 1],
    ['MAX', 5],
    ['RANGE', 4],
    ['MEDIAN', 3],
  ])('%s', (name, expected) => {
    const sheet: Worksheet = { columns: [{ name: '', type: 'numeric', values: [5, 1, 3, 2, 4] }] }
    expect(values(`${name}(C1)`, sheet)).toEqual([expected])
  })

  it('gives no median when a value is NaN, which has no place in the order', () => {
    const sheet: Worksheet = { columns: [{ name: '', type: 'numeric', values: [4, 1, 3, 2] }] }
    expect(values('MEDIAN(IF(C1 > 2, C1, MOD(1e400, 2)))', sheet)).toEqual([null])
  })

  it('takes the median of an even count as the mean of the middle two', () => {
    const sheet: Worksheet = { columns: [{ name: '', type: 'numeric', values: [4, 1, 3, 2] }] }
    expect(values('MEDIAN(C1)', sheet)).toEqual([2.5])
  })

  it('computes the sample standard deviation (n - 1)', () => {
    // 2, 4, 4, 4, 5, 5, 7, 9: squared deviations from the mean 5 sum to 32, so s = sqrt(32 / 7).
    const sheet: Worksheet = { columns: [{ name: '', type: 'numeric', values: [2, 4, 4, 4, 5, 5, 7, 9] }] }
    expect(values('STDEV(C1)', sheet)[0]).toBeCloseTo(Math.sqrt(32 / 7), 12)
  })
})

/**
 * NIST Statistical Reference Datasets, univariate summary statistics: NumAcc1 to NumAcc4
 * (https://www.itl.nist.gov/div898/strd/univ/). Certified mean and standard deviation.
 * The Validation plan requires a log relative error (LRE) of at least 6.
 */
describe('NIST StRD univariate accuracy', () => {
  const alternating = (first: number, low: number, high: number) => [
    first,
    ...Array.from({ length: 1000 }, (_, i) => (i % 2 === 0 ? low : high)),
  ]
  const datasets: [string, number[], number, number][] = [
    ['NumAcc1', [10000001, 10000003, 10000002], 10000002, 1],
    ['NumAcc2', alternating(1.2, 1.1, 1.3), 1.2, 0.1],
    ['NumAcc3', alternating(1000000.2, 1000000.1, 1000000.3), 1000000.2, 0.1],
    ['NumAcc4', alternating(10000000.2, 10000000.1, 10000000.3), 10000000.2, 0.1],
  ]
  const lre = (computed: number, certified: number) => -Math.log10(Math.abs(computed - certified) / Math.abs(certified))

  it.each(datasets)('%s', (_name, data, mean, sd) => {
    const sheet: Worksheet = { columns: [{ name: '', type: 'numeric', values: data }] }
    const [computedMean] = values('MEAN(C1)', sheet) as number[]
    const [computedSd] = values('STDEV(C1)', sheet) as number[]
    expect(computedMean === mean || lre(computedMean, mean) >= 6).toBe(true)
    expect(computedSd === sd || lre(computedSd, sd) >= 6).toBe(true)
  })
})

describe('row functions', () => {
  it.each([
    ['ABS(-2)', 2],
    ['SQRT(16)', 4],
    ['EXP(0)', 1],
    ['LN(EXP(2))', 2],
    ['LOG10(1000)', 3],
    ['LOG(100)', 2],
    ['ROUND(2.5)', 3],
    ['ROUND(-2.5)', -3],
    ['ROUND(1.005, 2)', 1.01],
    ['ROUND(1234, -2)', 1200],
    ['ROUND(C1 / 3; 2)', 0.33],
    ['MOD(-7, 3)', 2],
    ['SIGN(-4)', -1],
    ['FLOOR(2.7)', 2],
    ['CEILING(2.1)', 3],
  ])('%s = %d', (text, expected) => {
    expect(values(text)[0]).toBeCloseTo(expected, 12)
  })

  it('knows pi, with or without parentheses', () => {
    expect(values('PI()')[0]).toBeCloseTo(Math.PI, 15)
    expect(values('2 * pi')[0]).toBeCloseTo(2 * Math.PI, 15)
  })

  it('checks for missing values', () => {
    expect(values('ISMISSING(Gaps)')).toEqual([0, 1, 0])
  })
})

describe('probability distributions', () => {
  // Accuracy is tested in distributions.test.ts; these check that formulas reach the functions.
  it('work row by row, with an optional mean and standard deviation for the normal', () => {
    expect(values('NORMCDF(1.96)')[0]).toBeCloseTo(0.9750021048517795, 15)
    expect(values('NORMINV(0.975, 10, 2)')[0]).toBeCloseTo(13.919927969080108, 12)
    const cdf = values('NORMCDF(Diameter, 2, 1)') as number[]
    expect(cdf[0]).toBeCloseTo(0.15865525393145707, 15)
    expect(cdf[1]).toBe(0.5)
    expect(cdf[2]).toBeCloseTo(0.8413447460685429, 15)
    expect(values('ROUND(TINV(0.975, 10), 3)')).toEqual([2.228])
    expect(values('ROUND(CHISQINV(0.95, 10), 3)')).toEqual([18.307])
    expect(values('ROUND(FINV(0.95, 3, 10), 3)')).toEqual([3.708])
    expect(values('BINOMCDF(2, 10, 0.1)')[0]).toBeCloseTo(0.9298091736, 15)
    expect(values('POISSONPDF(0, 2)')[0]).toBeCloseTo(Math.exp(-2), 15)
  })

  it('accept the Excel spellings NORMSDIST and NORMSINV', () => {
    expect(values('NORMSDIST(0)')).toEqual([0.5])
    expect(values('NORMSINV(0.5)')).toEqual([0])
  })

  it('give missing for parameters outside their range, and carry missing values through', () => {
    expect(values('NORMINV(1.5)')).toEqual([null])
    expect(values('TCDF(1, -1)')).toEqual([null])
    expect(values('NORMCDF(Gaps, 6, 1)')).toEqual([expect.closeTo(0.15865525393145707, 15), null, expect.closeTo(0.8413447460685429, 15)])
  })

  it('check how many arguments they get', () => {
    expect(error('TCDF(1)')).toEqual({ code: 'arguments', position: 0, detail: 'TCDF' })
    expect(error('NORMCDF(1, 2, 3, 4)')).toEqual({ code: 'arguments', position: 0, detail: 'NORMCDF' })
    expect(error('NORMCDF(Line)')).toEqual({ code: 'needs-numbers', position: 0, detail: 'NORMCDF' })
  })

  it('count with FACT and COMBIN', () => {
    expect(values('FACT(5)')).toEqual([120])
    expect(values('COMBIN(52, 5)')).toEqual([2598960])
    expect(values('FACT(-1)')).toEqual([null])
  })
})

describe('calculate, for the super calculator', () => {
  const number = (x: number): FormulaValue => ({ type: 'numeric', values: [x], scalar: true })
  const calc = (input: string, variables: Record<string, FormulaValue> = {}) => {
    const outcome = calculate(input, ws, variables)
    if ('error' in outcome) throw new Error(`${input}: ${JSON.stringify(outcome.error)}`)
    return outcome.calculation
  }
  const failure = (input: string, variables: Record<string, FormulaValue> = {}) => {
    const outcome = calculate(input, ws, variables)
    if (!('error' in outcome)) throw new Error(`${input} should fail`)
    return outcome.error
  }

  it('gives a single value for a constant and a column for a column formula', () => {
    expect(calc('1 + 2')).toEqual({ name: null, value: number(3) })
    expect(calc('MEAN(Diameter)')).toEqual({ name: null, value: number(2) })
    expect(calc('Diameter * 2')).toEqual({ name: null, value: { type: 'numeric', values: [2, 4, 6], scalar: false } })
    expect(calc('UPPER(Line)').value).toEqual({ type: 'text', values: ['A', 'B', 'A'], scalar: false })
  })

  it('stores a result in a variable with =, := or LET', () => {
    expect(calc('x = 2 + 3')).toEqual({ name: 'x', value: number(5) })
    expect(calc('Total := SUM(Diameter)')).toEqual({ name: 'Total', value: number(6) })
    expect(calc('let k1 = 4')).toEqual({ name: 'k1', value: number(4) })
    expect(calc('ratio=1/4')).toEqual({ name: 'ratio', value: number(0.25) })
  })

  it('reads variables by name, ignoring case', () => {
    expect(calc('X * 2 + ans', { x: number(5), ans: number(1) }).value).toEqual(number(11))
  })

  it('lets a variable shadow a bare column name, while quotes and labels still reach the column', () => {
    const variables = { diameter: number(10) }
    expect(calc('Diameter + 1', variables).value).toEqual(number(11))
    expect(calc("'Diameter' + 1", variables).value.values).toEqual([2, 3, 4])
    expect(calc('C1 + 1', variables).value.values).toEqual([2, 3, 4])
  })

  it('lets a variable hold a column, which column functions then read', () => {
    const d = calc('Diameter - 1').value
    expect(calc('MEAN(d)', { d }).value).toEqual(number(1))
    expect(calc('d * 2', { d }).value).toEqual({ type: 'numeric', values: [0, 2, 4], scalar: false })
    const long: FormulaValue = { type: 'numeric', values: [1, 2, 3, 4, 5], scalar: false }
    expect(calc('long + Diameter', { long }).value.values).toEqual([2, 4, 6, null, null])
  })

  it('compares with == at the start of a line, and with = after a column label or TRUE', () => {
    expect(calc('x == 5', { x: number(5) }).value).toEqual(number(1))
    expect(calc('C1 = 2').value.values).toEqual([0, 1, 0])
    expect(calc('TRUE = 1').value).toEqual(number(1))
  })

  it('refuses to store in the name of a function, a keyword or ans', () => {
    expect(failure('mean = 2')).toEqual({ code: 'reserved-name', position: 0, detail: 'mean' })
    expect(failure('  ANS := 2')).toEqual({ code: 'reserved-name', position: 2, detail: 'ANS' })
    expect(failure('and = 1')).toEqual({ code: 'reserved-name', position: 0, detail: 'and' })
    expect(failure('let pi = 3')).toEqual({ code: 'reserved-name', position: 4, detail: 'pi' })
  })

  it('names an unknown word as a column or variable, and points at errors in the whole line', () => {
    expect(failure('y + 1')).toEqual({ code: 'unknown-name', position: 0, detail: 'y' })
    expect(failure('x = 1 +')).toEqual({ code: 'unexpected-end', position: 7 })
    expect(failure('x = ')).toEqual({ code: 'empty', position: 4 })
    expect(failure("'y' + 1")).toEqual({ code: 'unknown-column', position: 0, detail: 'y' })
  })

  it('leaves evaluateFormula without variables', () => {
    expect(error('ans + 1')).toEqual({ code: 'unknown-column', position: 0, detail: 'ans' })
  })
})

describe('errors point at the problem', () => {
  it.each([
    ['', { code: 'empty', position: 0 }],
    ['1 +', { code: 'unexpected-end', position: 3 }],
    ['(1 + 2', { code: 'unclosed', position: 0 }],
    ['MEAN(C1', { code: 'unclosed', position: 4 }],
    ['1 2', { code: 'unexpected', position: 2, detail: '2' }],
    ['"abc', { code: 'unterminated-text', position: 0 }],
    ['Diametr + 1', { code: 'unknown-column', position: 0, detail: 'Diametr' }],
    ["'Width' + 1", { code: 'unknown-column', position: 0, detail: 'Width' }],
    ['FOO(1)', { code: 'unknown-function', position: 0, detail: 'FOO' }],
    ['SQRT(1, 2)', { code: 'arguments', position: 0, detail: 'SQRT' }],
    ['"a" * 2', { code: 'needs-numbers', position: 4, detail: '*' }],
    ['UPPER(C1)', { code: 'needs-text', position: 0, detail: 'UPPER' }],
    ['YEAR(C1)', { code: 'needs-dates', position: 0, detail: 'YEAR' }],
    ['Line < C1', { code: 'cannot-compare', position: 5, detail: '<' }],
    ['IF(C1 > 1, "x", 2)', { code: 'if-types', position: 0, detail: 'IF' }],
  ])('%j', (text, expected) => {
    expect(error(text)).toEqual(expected)
  })
})
