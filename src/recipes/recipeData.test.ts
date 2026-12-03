// A recipe can bring its own data: the worksheet a project starts from, written by an AI assistant
// from what the person gave it. Every value is checked against its column's type, and every
// problem is named by column and row, so the assistant can fix exactly that.
import { describe, expect, it } from 'vitest'
import { dataProblemText, MAX_DATA_COLUMNS, prepareRecipe, readRecipeData, recipeDataOf, type DataProblem } from './recipeData'

const text = (problem: DataProblem, lang: 'en' | 'es' = 'en') => {
  const { text: words, vars = {} } = dataProblemText(problem)
  return words[lang].replace(/\{(\w+)\}/g, (_, key: string) => vars[key] ?? `{${key}}`)
}

const problemsOf = (data: unknown) => {
  const read = readRecipeData(data)
  if (!('problems' in read)) throw new Error('read without problems')
  return read.problems
}

describe('reading a recipe’s data', () => {
  it('makes a worksheet of typed columns, with null for a missing value', () => {
    const read = readRecipeData({
      columns: [
        { name: 'Diameter', type: 'numeric', values: [25.012, 24.998, null, 25.003] },
        { name: ' Shift ', type: 'text', values: ['A', 'B', null, 'A'] },
        { name: 'Made', type: 'date', values: ['2026-03-01', '2026-03-01 14:30', '2026-03-02T06:05:09', null] },
      ],
    })
    expect(read).toEqual({
      worksheet: {
        columns: [
          { name: 'Diameter', type: 'numeric', values: [25.012, 24.998, null, 25.003] },
          { name: 'Shift', type: 'text', values: ['A', 'B', null, 'A'] },
          { name: 'Made', type: 'date', values: [Date.UTC(2026, 2, 1), Date.UTC(2026, 2, 1, 14, 30), Date.UTC(2026, 2, 2, 6, 5, 9), null] },
        ],
      },
    })
  })

  it('takes what can only mean one thing: numbers written as text, numbers in a text column, an empty cell', () => {
    const read = readRecipeData({
      columns: [
        { name: 'Width', type: 'numeric', values: ['10.5', '-2e-3', '', 7] },
        { name: 'Operator', type: 'text', values: [1, 2, '', 'Ana'] },
        { name: 'Day', type: 'date', values: ['', '2026-01-31'] },
      ],
    })
    expect(read).toEqual({
      worksheet: {
        columns: [
          { name: 'Width', type: 'numeric', values: [10.5, -0.002, null, 7] },
          { name: 'Operator', type: 'text', values: ['1', '2', null, 'Ana'] },
          { name: 'Day', type: 'date', values: [null, Date.UTC(2026, 0, 31)] },
        ],
      },
    })
  })

  it('names each value that does not fit its column, by column and row', () => {
    expect(
      problemsOf({
        columns: [
          { name: 'Width', type: 'numeric', values: [10.5, '10,5', 'n/a', true, Infinity] },
          { name: 'Day', type: 'date', values: ['2026-02-30', '03/04/2026', 45000] },
          { name: 'Shift', type: 'text', values: ['A', { shift: 'B' }] },
        ],
      }),
    ).toEqual([
      { kind: 'value', column: 1, name: 'Width', row: 2, expected: 'numeric' },
      { kind: 'value', column: 1, name: 'Width', row: 3, expected: 'numeric' },
      { kind: 'value', column: 1, name: 'Width', row: 4, expected: 'numeric' },
      { kind: 'value', column: 1, name: 'Width', row: 5, expected: 'numeric' },
      { kind: 'value', column: 2, name: 'Day', row: 1, expected: 'date' },
      { kind: 'value', column: 2, name: 'Day', row: 2, expected: 'date' },
      { kind: 'value', column: 2, name: 'Day', row: 3, expected: 'date' },
      { kind: 'value', column: 3, name: 'Shift', row: 2, expected: 'text' },
    ])
  })

  it('stops listing a column’s values after a few, and counts the rest', () => {
    const problems = problemsOf({ columns: [{ name: 'Width', type: 'numeric', values: Array.from({ length: 50 }, () => 'x') }] })
    expect(problems).toHaveLength(6)
    expect(problems.at(-1)).toEqual({ kind: 'more-values', column: 1, name: 'Width', count: 45 })
  })

  it('checks every column’s name, type and values', () => {
    expect(
      problemsOf({
        columns: [
          { name: 'Width', type: 'numeric', values: [1] },
          { name: 'width', type: 'numeric', values: [2] },
          { name: '', type: 'numeric', values: [3] },
          { type: 'text', values: ['a'] },
          { name: 'Size', type: 'number', values: [4] },
          { name: 'Count', type: 'numeric', values: 5 },
          { name: 'Extra', type: 'numeric', values: [6], unit: 'mm' },
          'Lot',
        ],
      }),
    ).toEqual([
      { kind: 'duplicate-name', column: 2, name: 'width' },
      { kind: 'column-name', column: 3 },
      { kind: 'column-name', column: 4 },
      { kind: 'column-type', column: 5, name: 'Size' },
      { kind: 'column-values', column: 6, name: 'Count' },
      { kind: 'column-key', column: 7, name: 'Extra', key: 'unit' },
      { kind: 'column-object', column: 8 },
    ])
  })

  it('needs a list of columns, and not too many', () => {
    expect(problemsOf(null)).toEqual([{ kind: 'data-object' }])
    expect(problemsOf([{ name: 'A', type: 'numeric', values: [1] }])).toEqual([{ kind: 'data-object' }])
    expect(problemsOf({ columns: [] })).toEqual([{ kind: 'no-columns' }])
    expect(problemsOf({ columns: [{ name: 'A', type: 'numeric', values: [1] }], rows: 1 })).toEqual([{ kind: 'data-key', key: 'rows' }])
    const many = Array.from({ length: MAX_DATA_COLUMNS + 1 }, (_, index) => ({ name: `C${index + 1}`, type: 'numeric', values: [] }))
    expect(problemsOf({ columns: many })).toEqual([{ kind: 'too-many-columns', max: String(MAX_DATA_COLUMNS) }])
  })

  it('puts each problem in words, in either language', () => {
    expect(text({ kind: 'value', column: 2, name: 'Day', row: 3, expected: 'date' })).toBe(
      'Column 2 (“Day”), row 3: a date column takes dates written as "YYYY-MM-DD" or "YYYY-MM-DD HH:MM", or null when missing.',
    )
    expect(text({ kind: 'value', column: 1, name: 'Width', row: 2, expected: 'numeric' }, 'es')).toBe(
      'Columna 1 (“Width”), fila 2: una columna numérica lleva números, o null cuando falta el valor.',
    )
    expect(text({ kind: 'duplicate-name', column: 2, name: 'width' })).toBe('Column 2: another column is already named “width” (names are unique, ignoring case).')
    expect(text({ kind: 'more-values', column: 1, name: 'Width', count: 45 })).toBe('Column 1 (“Width”): 45 more values like these.')
    expect(text({ kind: 'data-object' })).toBe('"data" must be { "columns": [ … ] }.')
  })

  it('finds the data in a recipe, if it has any', () => {
    expect(recipeDataOf({ name: '', description: '', steps: [] })).toBeNull()
    expect(recipeDataOf({ name: '', description: '', steps: [], data: { columns: [{ name: 'A', type: 'numeric', values: [1] }] } })).toEqual({
      worksheet: { columns: [{ name: 'A', type: 'numeric', values: [1] }] },
    })
  })
})

describe('preparing a recipe to run', () => {
  const current = { columns: [{ name: 'Bore', type: 'numeric' as const, values: [1, 2, 3] }] }
  const steps = [{ note: 'Shape first.' }, { command: 'graph.histogram', settings: { columns: ['Diameter'] } }]

  it('checks the steps against the recipe’s own data, when it brings some', () => {
    const prepared = prepareRecipe({ name: 'Shafts', description: '', steps, data: { columns: [{ name: 'Diameter', type: 'numeric', values: [25, 25.1] }] } }, current)
    expect(prepared.data).toEqual({ columns: [{ name: 'Diameter', type: 'numeric', values: [25, 25.1] }] })
    expect(prepared.worksheet).toBe(prepared.data)
    expect(prepared.dataProblems).toEqual([])
    expect(prepared.checks.map((check) => check.ok)).toEqual([true, true])
    expect(prepared.counts).toEqual({ commands: 1, ready: 1, notes: 1 })
  })

  it('checks them against the worksheet as it is, when it brings none', () => {
    const prepared = prepareRecipe({ name: '', description: '', steps }, current)
    expect(prepared.data).toBeNull()
    expect(prepared.worksheet).toBe(current)
    expect(prepared.counts).toEqual({ commands: 1, ready: 0, notes: 1 })
  })

  it('says what is wrong with its data, and checks the steps against nothing', () => {
    const prepared = prepareRecipe({ name: '', description: '', steps, data: { columns: [] } }, current)
    expect(prepared.data).toBeNull()
    expect(prepared.dataProblems).toEqual([{ kind: 'no-columns' }])
    expect(prepared.worksheet).toEqual({ columns: [] })
  })
})
