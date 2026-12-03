// Settings shapes describe themselves, for the recipe documentation and the file for AI assistants,
// and say where a value is wrong, so a recipe written by hand or by an assistant gets a useful
// message instead of a bare refusal.
import { describe, expect, it } from 'vitest'
import { BAD, bool, choice, column, columns, list, literal, nullable, num, obj, optionalColumn, percent, tagged, text, type Problem } from './shape'

const find = (name: string) => ['Diameter', 'Line', 'Day'].indexOf(name)

function check<T>(shape: { read: (value: unknown, find: (name: string) => number, report?: (problem: Problem) => void) => T | typeof BAD }, value: unknown) {
  const problems: Problem[] = []
  const read = shape.read(value, find, (problem) => problems.push(problem))
  return { read, problems }
}

describe('shape documentation', () => {
  it('describes each kind of value', () => {
    expect(bool.doc()).toBe('true | false')
    expect(num().doc()).toBe('number')
    expect(num({ min: 0 }).doc()).toBe('number ≥ 0')
    expect(num({ min: 1, max: 8, integer: true }).doc()).toBe('whole number from 1 to 8')
    expect(percent({ min: 1, max: 99.99 }).doc()).toBe('percent from 1 to 99.99')
    expect(text().doc()).toBe('text')
    expect(choice(['two', 'lower']).doc()).toBe('"two" | "lower"')
    expect(choice([2, 3]).doc()).toBe('2 | 3')
    expect(literal('number').doc()).toBe('"number"')
    expect(nullable(num()).doc()).toBe('number | null')
    expect(column.doc()).toBe('column name')
    expect(optionalColumn.doc()).toBe('column name | null')
    expect(columns().doc()).toBe('[column name, …] (1 or more)')
    expect(list(num(), { max: 8 }).doc()).toBe('[number, …] (up to 8)')
    expect(columns(2, 10).doc()).toBe('[column name, …] (2 to 10)')
  })

  it('lays out objects and their variants one field to a line', () => {
    const subgroup = tagged<{ kind: 'number'; value: number } | { kind: 'column'; column: number }>('kind', {
      number: obj({ kind: literal('number'), value: num({ min: 0 }) }),
      column: obj({ kind: literal('column'), column }),
    })
    expect(subgroup.doc()).toBe('{ "kind": "number", "value": number ≥ 0 } | { "kind": "column", "column": column name }')
    const shape = obj({ columns: columns(), subgroup, historical: obj({ mean: nullable(num()) }) })
    expect(shape.doc()).toBe(
      [
        '{',
        '  "columns": [column name, …] (1 or more),',
        '  "subgroup": { "kind": "number", "value": number ≥ 0 } | { "kind": "column", "column": column name },',
        '  "historical": { "mean": number | null }',
        '}',
      ].join('\n'),
    )
    expect(Object.keys(shape.fields)).toEqual(['columns', 'subgroup', 'historical'])
  })
})

describe('problems in a value', () => {
  const shape = obj({
    columns: columns(),
    tests: list(num({ min: 1, max: 8, integer: true }), { max: 8 }),
    sigma: choice(['rbar', 'sbar']),
    subgroup: tagged<{ kind: 'number'; value: number } | { kind: 'column'; column: number }>('kind', {
      number: obj({ kind: literal('number'), value: num({ min: 0 }) }),
      column: obj({ kind: literal('column'), column }),
    }),
  })
  const good = { columns: ['Diameter'], tests: [1, 2], sigma: 'rbar', subgroup: { kind: 'number', value: 5 } }

  it('reads a good value without problems', () => {
    expect(check(shape, good)).toEqual({ read: { columns: [0], tests: [1, 2], sigma: 'rbar', subgroup: { kind: 'number', value: 5 } }, problems: [] })
  })

  it('names a missing field, an unknown one and a wrong value by their path', () => {
    const { columns: _, ...noColumns } = good
    expect(check(shape, noColumns).problems).toEqual([{ path: 'columns', kind: 'missing', expected: '[column name, …] (1 or more)' }])
    expect(check(shape, { ...good, colour: 'red' }).problems).toEqual([{ path: 'colour', kind: 'unknown' }])
    expect(check(shape, { ...good, tests: [1, 9] }).problems).toEqual([{ path: 'tests[1]', kind: 'expected', expected: 'whole number from 1 to 8' }])
    expect(check(shape, { ...good, sigma: 'pooled' }).problems).toEqual([{ path: 'sigma', kind: 'expected', expected: '"rbar" | "sbar"' }])
    expect(check(shape, { ...good, subgroup: { kind: 'number', value: -1 } }).problems).toEqual([{ path: 'subgroup.value', kind: 'expected', expected: 'number ≥ 0' }])
    expect(check(shape, { ...good, subgroup: { kind: 'size', value: 5 } }).problems).toEqual([
      { path: 'subgroup', kind: 'expected', expected: '{ "kind": "number", "value": number ≥ 0 } | { "kind": "column", "column": column name }' },
    ])
    expect(check(shape, { ...good, columns: [] }).problems).toEqual([{ path: 'columns', kind: 'expected', expected: '[column name, …] (1 or more)' }])
    expect(check(shape, 'Diameter').problems).toEqual([{ path: '', kind: 'expected', expected: shape.doc() }])
  })

  it('reports every problem, not only the first', () => {
    const { read, problems } = check(shape, { columns: ['Diameter'], tests: 'all', sigma: 'rbar', subgroup: { kind: 'number', value: 5 }, extra: 1 })
    expect(read).toBe(BAD)
    expect(problems.map((problem) => problem.path)).toEqual(['extra', 'tests'])
  })

  it('reads as before when nobody listens for problems', () => {
    expect(shape.read({ ...good, sigma: 'pooled' }, find)).toBe(BAD)
    expect(shape.read(good, find)).not.toBe(BAD)
  })
})
