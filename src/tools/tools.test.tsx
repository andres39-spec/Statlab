import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import type { Range, Worksheet } from '../data/worksheet'
import { I18nProvider } from '../i18n/I18nProvider'
import { translate } from '../i18n/i18n'
import type { LogText } from './ToolDialog'
import { ToolHost, type ToolId } from './ToolHost'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const day = (y: number, m: number, d: number) => Date.UTC(y, m - 1, d)

const sheet: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, null, 10.0] },
    { name: 'Line', type: 'text', values: ['B', 'A', 'B', 'A'] },
    { name: 'When', type: 'date', values: [day(2026, 12, 2), day(2026, 12, 3), day(2026, 12, 4), day(2027, 1, 4)] },
  ],
}

/** Open a tool on `worksheet`; `applied()` runs the change it applied and returns the result and its log line in English. */
function open(id: ToolId, worksheet: Worksheet = sheet, selection: Range = { top: 0, left: 0, bottom: 0, right: 0 }) {
  const user = userEvent.setup()
  const onApply = vi.fn<(change: (ws: Worksheet) => Worksheet, log: LogText) => void>()
  const onClose = vi.fn()
  render(
    <I18nProvider>
      <ToolHost id={id} title="Tool" worksheet={worksheet} regional={MX} selection={selection} onApply={onApply} onClose={onClose} />
    </I18nProvider>,
  )
  const applied = () => {
    expect(onApply).toHaveBeenCalledTimes(1)
    const [change, log] = onApply.mock.calls[0]
    return { worksheet: change(worksheet), log: translate(log.text, 'en', log.vars) }
  }
  const ok = () => screen.getByRole('button', { name: 'OK' }) as HTMLButtonElement
  return { user, onApply, onClose, applied, ok }
}

const values = (ws: Worksheet) => ws.columns.map((c) => c.values)

describe('Sort', () => {
  it('sorts every column by the selected column, descending when asked', async () => {
    const { user, applied, ok } = open('data.sort')
    expect(document.activeElement).toBe(screen.getByRole('listbox', { name: 'Columns to sort' }))
    expect(screen.getByRole('combobox', { name: 'Sort by' })).toHaveProperty('value', '0')
    await user.selectOptions(screen.getAllByRole('combobox', { name: 'Order' })[0], 'Descending')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(values(worksheet)[0]).toEqual([10.2, 10.0, 9.8, null])
    expect(values(worksheet)[1]).toEqual(['B', 'A', 'A', 'B'])
    expect(log).toBe('Sorted 3 columns by C1 Diameter ↓.')
  })

  it('breaks ties with a second key', async () => {
    const { user, applied, ok } = open('data.sort', sheet, { top: 0, left: 1, bottom: 0, right: 1 })
    expect(screen.getByRole('combobox', { name: 'Sort by' })).toHaveProperty('value', '1')
    await user.selectOptions(screen.getAllByRole('combobox', { name: 'Then by' })[0], 'C1 Diameter')
    await user.click(ok())
    expect(values(applied().worksheet)[0]).toEqual([9.8, 10.0, 10.2, null])
  })
})

describe('Subset worksheet', () => {
  it('previews and keeps the rows a condition accepts', async () => {
    const { user, applied, ok } = open('data.subset')
    expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Condition' }))
    expect(ok().disabled).toBe(true)
    await user.type(screen.getByRole('textbox', { name: 'Condition' }), 'Diameter >= 10 AND Line = "B"')
    expect(screen.getByRole('status').textContent).toBe('Keeps 1 of 4 rows.')
    await user.click(screen.getByRole('radio', { name: 'Delete these rows' }))
    expect(screen.getByRole('status').textContent).toBe('Keeps 3 of 4 rows.')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(values(worksheet)[0]).toEqual([9.8, null, 10.0])
    expect(log).toBe('Kept 3 of 4 rows.')
  })

  it('says what is wrong with a condition', async () => {
    const { user, ok } = open('data.subset')
    await user.type(screen.getByRole('textbox', { name: 'Condition' }), 'Diametr > 10')
    expect(screen.getByRole('status').textContent).toBe('There is no column named “Diametr”. (at character 1)')
    expect(ok().disabled).toBe(true)
    await user.clear(screen.getByRole('textbox', { name: 'Condition' }))
    await user.type(screen.getByRole('textbox', { name: 'Condition' }), 'Line')
    expect(screen.getByRole('status').textContent).toMatch(/must be true or false/)
  })

  it('keeps rows by number', async () => {
    const { user, applied, ok } = open('data.subset')
    await user.click(screen.getByRole('radio', { name: 'Row numbers' }))
    await user.type(screen.getByRole('textbox', { name: 'Rows' }), '2:3')
    expect(screen.getByRole('status').textContent).toBe('Keeps 2 of 4 rows.')
    await user.click(ok())
    expect(values(applied().worksheet)[1]).toEqual(['A', 'B'])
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
    const { user, applied, ok } = open('data.stack', wide)
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns.slice(2)).toEqual([
      { name: 'Stacked', type: 'numeric', values: [1, 2, 3, 4] },
      { name: 'Source', type: 'text', values: ['Before', 'Before', 'After', 'After'] },
    ])
    expect(log).toBe('Stacked 2 columns into C3.')
  })

  it('unstacks by a text column, one new column per group', async () => {
    const { user, applied, ok } = open('data.unstack')
    expect(screen.getByRole('combobox', { name: /Groups/ })).toHaveProperty('value', '1')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns.slice(3).map((c) => [c.name, c.values])).toEqual([
      ['Diameter_B', [10.2, null]],
      ['Diameter_A', [9.8, 10.0]],
    ])
    expect(log).toBe('Unstacked C1 Diameter into 2 columns.')
  })
})

describe('Recode values', () => {
  it('recodes into a new column named after the original', async () => {
    const { user, applied, ok } = open('data.recode', sheet, { top: 0, left: 1, bottom: 0, right: 1 })
    expect(ok().disabled).toBe(true)
    await user.type(screen.getByRole('textbox', { name: 'Rule 1: Current value' }), 'A')
    await user.type(screen.getByRole('textbox', { name: 'Rule 1: New value' }), 'Line A')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Line_coded', type: 'text', values: ['B', 'Line A', 'B', 'Line A'] })
    expect(log).toBe('Recoded C2-T Line into C4.')
  })

  it('can replace the original column, and add rules', async () => {
    const { user, applied, ok } = open('data.recode')
    await user.click(screen.getByRole('button', { name: 'Add a rule' }))
    await user.type(screen.getByRole('textbox', { name: 'Rule 4: Current value' }), '*')
    await user.type(screen.getByRole('textbox', { name: 'Rule 4: New value' }), '0')
    await user.click(screen.getByRole('radio', { name: 'Replace the original column' }))
    await user.click(ok())
    expect(applied().worksheet.columns[0]).toEqual({ name: 'Diameter', type: 'numeric', values: [10.2, 9.8, 0, 10.0] })
  })
})

describe('Change data type', () => {
  it('turns text into numbers and reports what could not be read', async () => {
    const ws: Worksheet = { columns: [{ name: 'Reading', type: 'text', values: ['1.5', 'n/a', '2'] }] }
    const { user, applied, ok } = open('data.change-type', ws)
    expect(screen.getByText('Now holds: text')).toBeTruthy()
    expect(screen.getByRole('combobox', { name: 'Change to' })).toHaveProperty('value', 'numeric')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns[0]).toEqual({ name: 'Reading', type: 'numeric', values: [1.5, null, 2] })
    expect(log).toBe('Changed C1-T Reading to numbers. 1 value could not be read and is now missing.')
  })
})

describe('Extract from date/time', () => {
  it('offers date columns only and names the result after the part', async () => {
    const { user, applied, ok } = open('data.extract-date')
    const column = screen.getByRole('combobox', { name: 'Column' })
    expect(within(column).getAllByRole('option').map((o) => o.textContent)).toEqual(['C3-D When'])
    await user.selectOptions(screen.getByRole('combobox', { name: 'Extract' }), 'Week of the year (ISO)')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns[3]).toEqual({ name: 'When_week', type: 'numeric', values: [49, 49, 49, 1] })
    expect(log).toBe('Extracted week of the year (iso) from C3-D When into C4.')
  })

  it('explains when there are no dates', () => {
    const { ok } = open('data.extract-date', { columns: [sheet.columns[0]] })
    expect(screen.getByText('No column holds dates.')).toBeTruthy()
    expect(ok().disabled).toBe(true)
  })
})

describe('Make patterned data', () => {
  it('previews and stores the pattern in the next empty column', async () => {
    const { user, applied, ok } = open('calc.patterned')
    const field = (name: string) => screen.getByRole('textbox', { name })
    await user.clear(field('To'))
    await user.type(field('To'), '3')
    await user.clear(field('Repeat each value (times)'))
    await user.type(field('Repeat each value (times)'), '2')
    expect(screen.getByRole('status').textContent).toBe('6 values: 1, 1, 2, 2, 3, 3')
    await user.type(field('Name of the new column (optional)'), 'Part')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Part', type: 'numeric', values: [1, 1, 2, 2, 3, 3] })
    expect(log).toBe('Stored 6 values in C4.')
  })

  it('refuses a pattern that never ends', async () => {
    const { user, ok } = open('calc.patterned')
    await user.clear(screen.getByRole('textbox', { name: 'In steps of' }))
    await user.type(screen.getByRole('textbox', { name: 'In steps of' }), '0')
    expect(screen.getByRole('status').textContent).toMatch(/never reach the end/)
    expect(ok().disabled).toBe(true)
  })
})

describe('Calculator', () => {
  const formula = () => screen.getByRole('textbox', { name: 'Formula' }) as HTMLTextAreaElement

  it('previews the result and stores it in a new named column', async () => {
    const { user, applied, ok } = open('calc.calculator')
    expect(document.activeElement).toBe(formula())
    expect(ok().disabled).toBe(true)
    await user.type(formula(), 'Diameter * 2')
    expect(screen.getByRole('status').textContent).toBe('Numbers, 4 values: 20.4, 19.6, *, 20')
    await user.type(screen.getByRole('textbox', { name: 'Name of the new column (optional)' }), 'Double')
    await user.click(ok())
    const { worksheet, log } = applied()
    expect(worksheet.columns[3]).toEqual({ name: 'Double', type: 'numeric', values: [20.4, 19.6, null, 20] })
    expect(log).toBe('Stored Diameter * 2 in C4.')
  })

  it('inserts columns and functions at the cursor', async () => {
    const { user } = open('calc.calculator')
    await user.selectOptions(screen.getByRole('combobox', { name: 'Insert a function' }), 'STDEV')
    await user.click(screen.getByRole('button', { name: 'Insert STDEV' }))
    expect(formula().value).toBe('STDEV(')
    expect(document.activeElement).toBe(formula())
    await user.click(screen.getByRole('button', { name: 'Insert C1 Diameter' }))
    await user.keyboard(')')
    expect(formula().value).toBe("STDEV('Diameter')")
    expect(screen.getByRole('status').textContent).toBe('Numbers, a single value: 0.2')
  })

  it('shows errors in place of the preview, and Enter runs a valid formula', async () => {
    const { user, applied, ok } = open('calc.calculator')
    await user.type(formula(), 'UPPER(Line) & "-" & (')
    expect(screen.getByRole('status').textContent).toBe('The formula ends too soon. (at character 22)')
    expect(ok().disabled).toBe(true)
    await user.type(formula(), 'Diameter)') // & turns numbers into text.
    expect(screen.getByRole('status').textContent).toBe('Text, 4 values: B-10.2, A-9.8, "", A-10')
    await user.clear(formula())
    await user.type(formula(), 'UPPER(Diameter)')
    expect(screen.getByRole('status').textContent).toBe('UPPER works with text only. (at character 1)')
    await user.clear(formula())
    await user.type(formula(), 'YEAR(When){Enter}')
    expect(applied().worksheet.columns[3].values).toEqual([2026, 2026, 2026, 2027])
  })

  it('can overwrite an existing column, keeping its name', async () => {
    const { user, applied } = open('calc.calculator')
    await user.selectOptions(screen.getByRole('combobox', { name: 'Store the result in' }), 'C1 Diameter')
    expect(screen.queryByRole('textbox', { name: 'Name of the new column (optional)' })).toBeNull()
    await user.type(formula(), 'ROUND(Diameter, 0){Enter}')
    expect(applied().worksheet.columns[0]).toEqual({ name: 'Diameter', type: 'numeric', values: [10, 10, null, 10] })
  })
})

it('closes on Cancel without changing anything', async () => {
  const { user, onApply, onClose } = open('data.sort')
  await user.click(screen.getByRole('button', { name: 'Cancel' }))
  expect(onClose).toHaveBeenCalled()
  expect(onApply).not.toHaveBeenCalled()
})
