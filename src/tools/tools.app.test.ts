// The Data and Calc dialogs, opened from the app's menus on a worksheet, as a person opens them.
import { screen, waitFor, within } from '@testing-library/dom'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Range, Worksheet } from '../data/worksheet'
import { renderApp } from '../test/renderApp'
import { randomColumns } from './probability'
import { normalPdf } from '../data/distributions'

type ToolId = keyof typeof MENU

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const day = (y: number, m: number, d: number) => Date.UTC(y, m - 1, d)

// jsdom has no layout; give the grid a viewport so it draws its cells.
beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get: () => 900 })
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', { configurable: true, get: () => 400 })
})
afterAll(() => {
  Reflect.deleteProperty(HTMLElement.prototype, 'clientWidth')
  Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight')
})

const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, null, 10.0] },
    { name: 'Line', type: 'text', values: ['B', 'A', 'B', 'A'] },
    { name: 'When', type: 'date', values: [day(2026, 12, 2), day(2026, 12, 3), day(2026, 12, 4), day(2027, 1, 4)] },
  ],
}

/** Where each tool is in the menus. */
const MENU = {
  'data.sort': ['Data', 'Sort…'],
  'data.subset': ['Data', 'Subset worksheet…'],
  'data.stack': ['Data', 'Stack columns…'],
  'data.unstack': ['Data', 'Unstack column…'],
  'data.recode': ['Data', 'Recode values…'],
  'data.change-type': ['Data', 'Change data type…'],
  'data.extract-date': ['Data', 'Extract from date/time…'],
  'calc.calculator': ['Calc', 'Calculator…'],
  'calc.patterned': ['Calc', 'Make patterned data…'],
  'calc.random': ['Calc', 'Random data…'],
  'calc.distributions': ['Calc', 'Probability distributions…'],
} as const

const dialog = () => screen.getByRole('dialog')
const status = () => within(dialog()).getByRole('status').textContent

/** The text of the last Output entry, without its title. */
function lastLog(): string {
  const entries = within(screen.getByRole('log')).queryAllByRole('article')
  const entry = entries.at(-1)
  if (!entry) return ''
  return (entry.textContent ?? '').slice(entry.querySelector('header')?.textContent?.length ?? 0)
}

/**
 * Open a tool from the menus on `worksheet` with `selection` selected; `applied()` waits for the change
 * it applied and returns the worksheet and its Output line in English.
 */
async function open(id: ToolId, worksheet: Worksheet = sheet, selection: Range = { top: 0, left: 0, bottom: 0, right: 0 }) {
  const saves: Worksheet[] = []
  const store: WorksheetStore = { load: async () => worksheet, save: async (saved) => void saves.push(saved) }
  const { user } = renderApp({ store, regional: MX })
  const grid = () => screen.getByRole('grid', { name: 'Worksheet' })
  const cell = (row: number, col: number) => grid().querySelector<HTMLElement>(`[data-row="${row}"][data-col="${col}"]`)
  await waitFor(() => expect(cell(selection.top, selection.left)?.textContent).toBeTruthy())
  await user.click(cell(selection.top, selection.left)!)
  if (selection.bottom !== selection.top || selection.right !== selection.left) {
    await user.keyboard('{Shift>}')
    await user.click(cell(selection.bottom, selection.right)!)
    await user.keyboard('{/Shift}')
  }
  for (const name of MENU[id]) await user.click(screen.getByRole('menuitem', { name }))
  await screen.findByRole('dialog')
  const applied = async () => {
    await waitFor(() => expect(saves.length).toBeGreaterThan(0))
    return { worksheet: saves.at(-1)!, log: lastLog() }
  }
  /** The Output line of a result that left the worksheet alone, in a language. */
  const reported = async (lang: 'en' | 'es' = 'en') => {
    if (lang === 'es') await user.selectOptions(screen.getByRole('combobox', { name: 'Language' }), 'es')
    await waitFor(() => expect(lastLog()).not.toBe(''))
    return lastLog()
  }
  const ok = () => within(dialog()).getByRole('button', { name: 'OK' }) as HTMLButtonElement
  return { user, saves, applied, reported, ok }
}

const values = (ws: Worksheet) => ws.columns.map((c) => c.values)

describe('Sort', () => {
  it('sorts every column by the selected column, descending when asked', async () => {
    const { user, applied, ok } = await open('data.sort')
    expect(document.activeElement).toBe(within(dialog()).getByRole('listbox', { name: 'Columns to sort' }))
    expect(within(dialog()).getByRole('combobox', { name: 'Sort by' })).toHaveProperty('value', '0')
    await user.selectOptions(within(dialog()).getAllByRole('combobox', { name: 'Order' })[0], 'Descending')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(values(worksheet)[0]).toEqual([10.2, 10.0, 9.8, null])
    expect(values(worksheet)[1]).toEqual(['B', 'A', 'A', 'B'])
    expect(log).toBe('Sorted 3 columns by C1 Diameter ↓.')
  })

  it('breaks ties with a second key', async () => {
    const { user, applied, ok } = await open('data.sort', sheet, { top: 0, left: 1, bottom: 0, right: 1 })
    expect(within(dialog()).getByRole('combobox', { name: 'Sort by' })).toHaveProperty('value', '1')
    await user.selectOptions(within(dialog()).getAllByRole('combobox', { name: 'Then by' })[0], 'C1 Diameter')
    await user.click(ok())
    expect(values((await applied()).worksheet)[0]).toEqual([9.8, 10.0, 10.2, null])
  })
})

describe('Subset worksheet', () => {
  it('previews and keeps the rows a condition accepts', async () => {
    const { user, applied, ok } = await open('data.subset')
    expect(document.activeElement).toBe(within(dialog()).getByRole('textbox', { name: 'Condition' }))
    expect(ok().disabled).toBe(true)
    await user.type(within(dialog()).getByRole('textbox', { name: 'Condition' }), 'Diameter >= 10 AND Line = "B"')
    await waitFor(() => expect(status()).toBe('Keeps 1 of 4 rows.'))
    await user.click(within(dialog()).getByRole('radio', { name: 'Delete these rows' }))
    await waitFor(() => expect(status()).toBe('Keeps 3 of 4 rows.'))
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(values(worksheet)[0]).toEqual([9.8, null, 10.0])
    expect(log).toBe('Kept 3 of 4 rows.')
  })

  it('says what is wrong with a condition', async () => {
    const { user, ok } = await open('data.subset')
    await user.type(within(dialog()).getByRole('textbox', { name: 'Condition' }), 'Diametr > 10')
    await waitFor(() => expect(status()).toBe('There is no column named “Diametr”. (at character 1)'))
    expect(ok().disabled).toBe(true)
    await user.clear(within(dialog()).getByRole('textbox', { name: 'Condition' }))
    await user.type(within(dialog()).getByRole('textbox', { name: 'Condition' }), 'Line')
    await waitFor(() => expect(status()).toMatch(/must be true or false/))
  })

  it('keeps rows by number', async () => {
    const { user, applied, ok } = await open('data.subset')
    await user.click(within(dialog()).getByRole('radio', { name: 'Row numbers' }))
    await user.type(within(dialog()).getByRole('textbox', { name: 'Rows' }), '2:3')
    await waitFor(() => expect(status()).toBe('Keeps 2 of 4 rows.'))
    await user.click(ok())
    expect(values((await applied()).worksheet)[1]).toEqual(['A', 'B'])
  })
})

describe('Stack and unstack', () => {
  it('stacks the chosen columns after the last one, with their sources', async () => {
    const wide: Worksheet = {
      columns: [
        { name: 'Before', type: 'numeric', values: [1, 2] },
        { name: 'After', type: 'numeric', values: [3, 4] },
      ],
    }
    const { user, applied, ok } = await open('data.stack', wide)
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns.slice(2)).toEqual([
      { name: 'Stacked', type: 'numeric', values: [1, 2, 3, 4] },
      { name: 'Source', type: 'text', values: ['Before', 'Before', 'After', 'After'] },
    ])
    expect(log).toBe('Stacked 2 columns into C3.')
  })

  it('unstacks by a text column, one new column per group', async () => {
    const { user, applied, ok } = await open('data.unstack')
    expect(within(dialog()).getByRole('combobox', { name: /Groups/ })).toHaveProperty('value', '1')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns.slice(3).map((c) => [c.name, c.values])).toEqual([
      ['Diameter_B', [10.2, null]],
      ['Diameter_A', [9.8, 10.0]],
    ])
    expect(log).toBe('Unstacked C1 Diameter into 2 columns.')
  })
})

describe('Recode values', () => {
  it('recodes into a new column named after the original', async () => {
    const { user, applied, ok } = await open('data.recode', sheet, { top: 0, left: 1, bottom: 0, right: 1 })
    expect(ok().disabled).toBe(true)
    await user.type(within(dialog()).getByRole('textbox', { name: 'Rule 1: Current value' }), 'A')
    await user.type(within(dialog()).getByRole('textbox', { name: 'Rule 1: New value' }), 'Line A')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Line_coded', type: 'text', values: ['B', 'Line A', 'B', 'Line A'] })
    expect(log).toBe('Recoded C2-T Line into C4.')
  })

  it('can replace the original column, and add rules', async () => {
    const { user, applied, ok } = await open('data.recode')
    await user.click(within(dialog()).getByRole('button', { name: 'Add a rule' }))
    await user.type(within(dialog()).getByRole('textbox', { name: 'Rule 4: Current value' }), '*')
    await user.type(within(dialog()).getByRole('textbox', { name: 'Rule 4: New value' }), '0')
    await user.click(within(dialog()).getByRole('radio', { name: 'Replace the original column' }))
    await user.click(ok())
    expect((await applied()).worksheet.columns[0]).toEqual({ name: 'Diameter', type: 'numeric', values: [10.2, 9.8, 0, 10.0] })
  })
})

describe('Change data type', () => {
  it('turns text into numbers and reports what could not be read', async () => {
    const ws: Worksheet = { columns: [{ name: 'Reading', type: 'text', values: ['1.5', 'n/a', '2'] }] }
    const { user, applied, ok } = await open('data.change-type', ws)
    expect(within(dialog()).getByText('Now holds: text')).toBeTruthy()
    expect(within(dialog()).getByRole('combobox', { name: 'Change to' })).toHaveProperty('value', 'numeric')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[0]).toEqual({ name: 'Reading', type: 'numeric', values: [1.5, null, 2] })
    expect(log).toBe('Changed C1-T Reading to numbers. 1 value could not be read and is now missing.')
  })
})

describe('Extract from date/time', () => {
  it('offers date columns only and names the result after the part', async () => {
    const { user, applied, ok } = await open('data.extract-date')
    const column = within(dialog()).getByRole('combobox', { name: 'Column' })
    expect(within(column).getAllByRole('option').map((o) => o.textContent)).toEqual(['C3-D When'])
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Extract' }), 'Week of the year (ISO)')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({ name: 'When_week', type: 'numeric', values: [49, 49, 49, 1] })
    expect(log).toBe('Extracted week of the year (iso) from C3-D When into C4.')
  })

  it('explains when there are no dates', async () => {
    const { ok } = await open('data.extract-date', { columns: [sheet.columns[0]] })
    expect(within(dialog()).getByText('No column holds dates.')).toBeTruthy()
    expect(ok().disabled).toBe(true)
  })
})

describe('Make patterned data', () => {
  it('previews and stores the pattern in the next empty column', async () => {
    const { user, applied, ok } = await open('calc.patterned')
    const field = (name: string) => within(dialog()).getByRole('textbox', { name })
    await user.clear(field('To'))
    await user.type(field('To'), '3')
    await user.clear(field('Repeat each value (times)'))
    await user.type(field('Repeat each value (times)'), '2')
    await waitFor(() => expect(status()).toBe('6 values: 1, 1, 2, 2, 3, 3'))
    await user.type(field('Name of the new column (optional)'), 'Part')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Part', type: 'numeric', values: [1, 1, 2, 2, 3, 3] })
    expect(log).toBe('Stored 6 values in C4.')
  })

  it('refuses a pattern that never ends', async () => {
    const { user, ok } = await open('calc.patterned')
    await user.clear(within(dialog()).getByRole('textbox', { name: 'In steps of' }))
    await user.type(within(dialog()).getByRole('textbox', { name: 'In steps of' }), '0')
    await waitFor(() => expect(status()).toMatch(/never reach the end/))
    expect(ok().disabled).toBe(true)
  })
})

describe('Calculator', () => {
  const formula = () => within(dialog()).getByRole('textbox', { name: 'Formula' }) as HTMLTextAreaElement

  it('previews the result and stores it in a new named column', async () => {
    const { user, applied, ok } = await open('calc.calculator')
    expect(document.activeElement).toBe(formula())
    expect(ok().disabled).toBe(true)
    await user.type(formula(), 'Diameter * 2')
    await waitFor(() => expect(status()).toBe('Numbers, 4 values: 20.4, 19.6, *, 20'))
    await user.type(within(dialog()).getByRole('textbox', { name: 'Name of the new column (optional)' }), 'Double')
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Double', type: 'numeric', values: [20.4, 19.6, null, 20] })
    expect(log).toBe('Stored Diameter * 2 in C4.')
  })

  it('inserts columns and functions at the cursor', async () => {
    const { user } = await open('calc.calculator')
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Insert a function' }), 'STDEV')
    await user.click(within(dialog()).getByRole('button', { name: 'Insert STDEV' }))
    expect(formula().value).toBe('STDEV(')
    expect(document.activeElement).toBe(formula())
    await user.click(within(dialog()).getByRole('button', { name: 'Insert C1 Diameter' }))
    await user.keyboard(')')
    expect(formula().value).toBe("STDEV('Diameter')")
    await waitFor(() => expect(status()).toBe('Numbers, a single value: 0.2'))
  })

  it('shows errors in place of the preview, and Enter runs a valid formula', async () => {
    const { user, applied, ok } = await open('calc.calculator')
    await user.type(formula(), 'UPPER(Line) & "-" & (')
    await waitFor(() => expect(status()).toBe('The formula ends too soon. (at character 22)'))
    expect(ok().disabled).toBe(true)
    await user.type(formula(), 'Diameter)') // & turns numbers into text.
    await waitFor(() => expect(status()).toBe('Text, 4 values: B-10.2, A-9.8, "", A-10'))
    await user.clear(formula())
    await user.type(formula(), 'UPPER(Diameter)')
    await waitFor(() => expect(status()).toBe('UPPER works with text only. (at character 1)'))
    await user.clear(formula())
    await user.type(formula(), 'YEAR(When){Enter}')
    expect((await applied()).worksheet.columns[3].values).toEqual([2026, 2026, 2026, 2027])
  })

  it('can overwrite an existing column, keeping its name', async () => {
    const { user, applied } = await open('calc.calculator')
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Store the result in' }), 'C1 Diameter')
    expect(within(dialog()).queryByRole('textbox', { name: 'Name of the new column (optional)' })).toBeNull()
    await user.type(formula(), 'ROUND(Diameter, 0){Enter}')
    expect((await applied()).worksheet.columns[0]).toEqual({ name: 'Diameter', type: 'numeric', values: [10, 10, null, 10] })
  })
})

it('closes on Cancel without changing anything', async () => {
  const { user, saves } = await open('data.sort')
  await user.click(within(dialog()).getByRole('button', { name: 'Cancel' }))
  expect(screen.queryByRole('dialog')).toBeNull()
  await new Promise((resolve) => setTimeout(resolve, 400))
  expect(saves).toEqual([])
  expect(lastLog()).toBe('')
})

describe('Random data', () => {
  const field = (name: string) => within(dialog()).getByRole('textbox', { name }) as HTMLInputElement

  it('fills a column as long as the worksheet from the standard normal, recording the seed', async () => {
    const { user, applied, ok } = await open('calc.random')
    expect(field('Rows').value).toBe('4')
    await user.clear(field('Seed'))
    await user.type(field('Seed'), '2026')
    const expected = randomColumns('normal', [0, 1], 2026, 4, 1)![0]
    await waitFor(() => expect(status()).toBe(`First values: ${expected.map((x) => String(Number(x.toPrecision(12)))).join(', ')}`))
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({ name: '', type: 'numeric', values: expected })
    expect(log).toBe('Stored 4 random values in C4. Normal, mean = 0, standard deviation = 1; seed 2026.')
  })

  it('makes several numbered columns from another distribution', async () => {
    const { user, applied, ok } = await open('calc.random')
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Distribution' }), 'weibull')
    expect(within(dialog()).getByText(/The scale is the life by which 63.2% have failed/)).toBeTruthy()
    await user.clear(field('Shape'))
    await user.type(field('Shape'), '1.5')
    await user.clear(field('Scale'))
    await user.type(field('Scale'), '100')
    await user.clear(field('Rows'))
    await user.type(field('Rows'), '3')
    await user.clear(field('Columns'))
    await user.type(field('Columns'), '2')
    await user.type(field('Name of the new columns (optional)'), 'Life')
    await user.clear(field('Seed'))
    await user.type(field('Seed'), '7')
    await user.click(ok())
    const { worksheet, log } = await applied()
    const expected = randomColumns('weibull', [1.5, 100, 0], 7, 3, 2)!
    expect(worksheet.columns.slice(3)).toEqual([
      { name: 'Life 1', type: 'numeric', values: expected[0] },
      { name: 'Life 2', type: 'numeric', values: expected[1] },
    ])
    expect(log).toBe('Stored 2 columns of 3 random values in C4 to C5. Weibull, shape = 1.5, scale = 100; seed 7.')
  })

  it('refuses parameters, sizes and seeds out of range', async () => {
    const { user, ok } = await open('calc.random')
    await user.clear(field('Standard deviation'))
    await user.type(field('Standard deviation'), '0')
    await waitFor(() => expect(status()).toBe('Standard deviation must be greater than 0.'))
    expect(field('Standard deviation').getAttribute('aria-invalid')).toBe('true')
    expect(ok().disabled).toBe(true)
    await user.clear(field('Standard deviation'))
    await user.type(field('Standard deviation'), '2')
    await user.clear(field('Rows'))
    await user.type(field('Rows'), '2000000')
    await waitFor(() => expect(status()).toMatch(/up to 1,000,000 values/))
    await user.clear(field('Rows'))
    await user.type(field('Rows'), '10')
    await user.clear(field('Seed'))
    await user.type(field('Seed'), '0')
    await waitFor(() => expect(status()).toBe('The seed is a whole number from 1 to 4294967295.'))
    expect(ok().disabled).toBe(true)
  })
  it('says when parameters are too large to draw from, rather than drawing wrong values', async () => {
    const { user, ok } = await open('calc.random')
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Distribution' }), 'poisson')
    await user.clear(field('Mean'))
    await user.type(field('Mean'), '1000000000')
    await waitFor(() => expect(status()).toBe('These parameters are too large to draw values from.'))
    expect(ok().disabled).toBe(true)
    await user.clear(field('Mean'))
    await user.type(field('Mean'), '1000000')
    expect(ok().disabled).toBe(false)
  })
})

describe('Probability distributions', () => {
  const field = (name: string) => within(dialog()).getByRole('textbox', { name }) as HTMLInputElement

  it('reports cumulative probabilities of typed values without changing the worksheet', async () => {
    const { user, saves, reported, ok } = await open('calc.distributions')
    expect(within(dialog()).getByRole('radio', { name: 'Cumulative probability, P(X ≤ x)' })).toHaveProperty('checked', true)
    expect(ok().disabled).toBe(true)
    await user.type(field('Values of x'), '1.96 3')
    await waitFor(() => expect(status()).toBe('P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968'))
    await user.click(ok())
    expect(await reported()).toBe('Normal, mean = 0, standard deviation = 1: P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968.')
    expect(saves).toEqual([])
    expect(await reported('es')).toBe('Normal, media = 0, desviación estándar = 1: P(X ≤ 1.96) = 0.975002104852; P(X ≤ 3) = 0.998650101968.')
  })

  it('gives the smallest count that reaches a probability for a discrete distribution', async () => {
    const { user, reported, ok } = await open('calc.distributions')
    await user.selectOptions(within(dialog()).getByRole('combobox', { name: 'Distribution' }), 'binomial')
    expect(within(dialog()).getByRole('radio', { name: 'Probability, P(X = x)' })).toBeTruthy()
    await user.click(within(dialog()).getByRole('radio', { name: 'Inverse cumulative probability: x from P(X ≤ x)' }))
    await user.clear(field('Event probability'))
    await user.type(field('Event probability'), '0.3')
    await user.type(field('Probabilities'), '0.5')
    await user.click(ok())
    expect(await reported()).toBe('Binomial, number of trials = 10, event probability = 0.3: x = 3 is the smallest x with P(X ≤ x) ≥ 0.5; P(X ≤ 3) = 0.6496107184.')
  })

  it('refuses probabilities outside 0 to 1 for the inverse', async () => {
    const { user, ok } = await open('calc.distributions')
    await user.click(within(dialog()).getByRole('radio', { name: 'Inverse cumulative probability: x from P(X ≤ x)' }))
    await user.type(field('Probabilities'), '0.5 1.5')
    await waitFor(() => expect(status()).toBe('Probabilities go from 0 to 1.'))
    expect(ok().disabled).toBe(true)
  })

  it('stores the density of every value in a column in a new column', async () => {
    const { user, applied, ok } = await open('calc.distributions')
    await user.click(within(dialog()).getByRole('radio', { name: 'Probability density, f(x)' }))
    await user.clear(field('Mean'))
    await user.type(field('Mean'), '10')
    await user.clear(field('Standard deviation'))
    await user.type(field('Standard deviation'), '0.2')
    await user.click(within(dialog()).getByRole('radio', { name: 'A column, with the results in a new column' }))
    expect(within(dialog()).getByRole('combobox', { name: 'Input column' })).toHaveProperty('value', '0')
    expect(field('Name of the new column (optional)').placeholder).toBe('Density of Diameter')
    await waitFor(() => expect(status()).toMatch(/^Numbers, 4 values: /))
    await user.click(ok())
    const { worksheet, log } = await applied()
    expect(worksheet.columns[3]).toEqual({
      name: 'Density of Diameter',
      type: 'numeric',
      values: [normalPdf(10.2, 10, 0.2), normalPdf(9.8, 10, 0.2), null, normalPdf(10, 10, 0.2)],
    })
    expect(log).toBe('Stored the probability density of Diameter in C4. Normal, mean = 10, standard deviation = 0.2.')
  })
})

describe('Links to learn about each tool', () => {
  const ids: ToolId[] = ['data.sort', 'data.subset', 'data.stack', 'data.unstack', 'data.recode', 'data.change-type', 'data.extract-date', 'calc.calculator', 'calc.patterned', 'calc.random', 'calc.distributions']

  it.each(ids)('%s links to its Learn article, in a new tab', async (id) => {
    await open(id)
    // Data and Calc tools have no formulas page section, so the lesson is the only link.
    const [link, ...others] = within(dialog()).getAllByRole('link')
    expect(others).toEqual([])
    expect(link.textContent).toBe('Learn about this tool (opens in a new tab)')
    expect(link.getAttribute('href')).toMatch(/^\/learn\/[a-z0-9-]+\/$/)
    expect(link.getAttribute('target')).toBe('_blank')
  })
})
