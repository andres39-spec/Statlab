// Graph › Bar chart and Pie chart in the app: each dialog's choices reach the script, and the reply
// shows up in the Output pane.
import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { App } from '../app/App'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { createEngine, type WorkerLike } from '../engine/engine'
import type { EngineMessage, EngineRequest } from '../engine/protocol'
import { I18nProvider } from '../i18n/I18nProvider'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }

beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get: () => 900 })
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', { configurable: true, get: () => 400 })
})
afterAll(() => {
  Reflect.deleteProperty(HTMLElement.prototype, 'clientWidth')
  Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight')
})

const scrap: Worksheet = {
  columns: [
    { name: 'Defect', type: 'text', values: ['Flash', 'Short shot', 'Flash', 'Sink mark', 'Flash', 'Short shot', null] },
    { name: 'Shift', type: 'text', values: ['Day', 'Day', 'Night', 'Night', 'Day', 'Night', 'Day'] },
    { name: 'Cost', type: 'numeric', values: [120, 340, 95, 60, 130, 310, 75] },
  ],
}

async function open(path: string[], dialogName: string) {
  const user = userEvent.setup()
  const requests: EngineRequest[] = []
  let worker: WorkerLike | null = null
  const engine = createEngine(() => {
    worker = { onmessage: null, onerror: null, postMessage: (request) => requests.push(request), terminate: () => {} }
    return worker
  })
  const reply = (message: EngineMessage) => worker?.onmessage?.({ data: message } as MessageEvent<EngineMessage>)
  const lastRun = () => requests.filter((request) => request.type === 'run').at(-1) as Extract<EngineRequest, { type: 'run' }>
  const store: WorksheetStore = { load: async () => scrap, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={US} engine={engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('Flash'))
  for (const name of path) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: dialogName })
  return { user, dialog, reply, lastRun }
}

const entry = () => within(screen.getByRole('log', { name: 'Output' })).getByRole('article')
const rowsOf = (table: HTMLElement) => within(table).getAllByRole('row').map((row) => row.textContent)
/** The script with its line breaks and indents as single spaces. */
const flat = (code: string) => code.replace(/\s+/g, ' ')

describe('Graph › Bar chart', () => {
  it('counts the cursor’s column of categories, stacked by a second one as percents', async () => {
    const { user, dialog, reply, lastRun } = await open(['Graph', 'Bar chart'], 'Bar chart')
    // The cursor sits in Defect, a text column, so the bars start as its counts.
    expect(within(dialog).getByRole('radio', { name: 'Counts of each category' })).toHaveProperty('checked', true)
    expect(within(dialog).getByRole('combobox', { name: 'Categories along the axis' })).toHaveProperty('value', '0')
    // Percents within a category need a second category.
    const show = within(dialog).getByRole('combobox', { name: 'Show' })
    expect(within(show).queryByRole('option', { name: 'Percent within each category' })).toBeNull()
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups within each category (optional)' }), 'C2-T Shift')
    await user.click(within(dialog).getByRole('radio', { name: 'Stacked' }))
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Show' }), 'Percent within each category')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Order of the categories' }), 'Decreasing size')
    await user.click(within(dialog).getByRole('checkbox', { name: 'Write each bar’s value on it' }))
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRun()
    expect(run.script.packages).toEqual([])
    expect(run.script.code).toContain('bars = "counts"')
    expect(run.script.code).toContain('layout = "stack"')
    expect(run.script.code).toContain('percent = "category"')
    expect(run.script.code).toContain('order = "decreasing"')
    expect(flat(run.script.code)).toContain('("Defect", [ "Flash", "Short shot", "Flash", "Sink mark", "Flash", "Short shot", None, ], [ "Flash", "Short shot", "Sink mark", ])')
    reply({
      type: 'done',
      id: run.id,
      outcome: {
        value: {
          outer: ['Flash', 'Short shot', 'Sink mark'],
          inner: ['Day', 'Night'],
          values: [
            [2, 1],
            [1, 1],
            [0, 1],
          ],
          percents: [
            [200 / 3, 100 / 3],
            [50, 50],
            [0, 100],
          ],
          n: null,
          missing: 1,
        },
        stdout: '',
      },
    })
    const img = await within(entry()).findByRole('img', { name: /^Bar chart of Defect, Shift\. Flash, Day 66\.7%; Flash, Night 33\.3%/ })
    expect(img).toBeTruthy()
    expect(rowsOf(within(entry()).getByRole('table'))[1]).toBe('FlashDay266.7%')
    expect(entry().textContent).toContain('1 row without a category was left out.')
    expect(entry().textContent).toContain('Each stacked bar is a category’s total, split by Shift.')
  })

  it('shows a statistic of a variable, and offers percents only for values that add up', async () => {
    const { user, dialog, reply, lastRun } = await open(['Graph', 'Bar chart'], 'Bar chart')
    await user.click(within(dialog).getByRole('radio', { name: 'A function of a variable' }))
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C3 Cost'])
    // The default statistic, the mean, does not add up: no percents.
    expect(within(dialog).getByRole('combobox', { name: 'Function' })).toHaveProperty('value', 'mean')
    expect(within(within(dialog).getByRole('combobox', { name: 'Show' })).getAllByRole('option').map((o) => o.textContent)).toEqual(['The values'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Function' }), 'Sum')
    expect(within(within(dialog).getByRole('combobox', { name: 'Show' })).getAllByRole('option').map((o) => o.textContent)).toEqual(['The values', 'Percent of all bars'])
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRun()
    expect(run.script.code).toContain('bars = "function"')
    expect(run.script.code).toContain('stat = "sum"')
    expect(flat(run.script.code)).toContain('ys = [ ("Cost", [ 120, 340, 95, 60, 130, 310, 75, ]), ]')
    reply({ type: 'done', id: run.id, outcome: { value: { outer: ['Flash', 'Short shot', 'Sink mark'], inner: null, values: [[345], [650], [60]], percents: null, n: [[3], [2], [1]], missing: 1 }, stdout: '' } })
    await within(entry()).findByRole('img', { name: /^Bar chart of Sum of Cost by Defect\. Flash 345; Short shot 650; Sink mark 60\.$/ })
    expect(entry().textContent).toContain('The tallest bar is Short shot, at 650; the shortest is Sink mark, at 60.')
    expect(entry().textContent).toContain('Some bars rest on only one or two values')
  })
})

describe('Graph › Pie chart', () => {
  it('adds up a column of values by a column of labels, one pie per shift, with Other', async () => {
    const { user, dialog, reply, lastRun } = await open(['Graph', 'Pie chart'], 'Pie chart')
    await user.click(within(dialog).getByRole('radio', { name: 'Values from a table' }))
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Values' }), ['C3 Cost'])
    expect(within(dialog).getByRole('combobox', { name: 'Categories' })).toHaveProperty('value', '0')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'By variable (optional)' }), 'C2-T Shift')
    await user.click(within(dialog).getByRole('checkbox', { name: 'Combine small slices into Other' }))
    const under = within(dialog).getByRole('textbox', { name: 'Slices under this percent' })
    await user.clear(under)
    await user.type(under, '100')
    // Under 100% would put everything into Other.
    expect(within(dialog).getByRole('button', { name: 'OK' })).toHaveProperty('disabled', true)
    await user.clear(under)
    await user.type(under, '10')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Slice labels' }), 'Name, value and percent')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRun()
    expect(run.script.code).toContain('pies = "table"')
    expect(run.script.code).toContain('combine = 10')
    expect(flat(run.script.code)).toContain('columns = [ ("Cost", [ 120, 340, 95, 60, 130, 310, 75, ]), ]')
    expect(flat(run.script.code)).toContain('by = ("Shift", [ "Day", "Day", "Night", "Night", "Day", "Night", "Day", ], [ "Day", "Night", ])')
    const pie = (group: string, categories: [string, number][], slices: [string | null, number, number][]) => {
      const total = categories.reduce((sum, [, count]) => sum + count, 0)
      return {
        variable: 'Cost',
        group,
        total,
        missing: group === 'Day' ? 1 : 0,
        categories: categories.map(([label, count]) => ({ label, count, percent: (100 * count) / total })),
        slices: slices.map(([label, count, combined]) => ({ label, count, percent: (100 * count) / total, combined })),
      }
    }
    reply({
      type: 'done',
      id: run.id,
      outcome: {
        value: {
          pies: [
            pie('Day', [['Short shot', 340], ['Flash', 250]], [['Short shot', 340, 0], ['Flash', 250, 0]]),
            pie('Night', [['Short shot', 310], ['Flash', 95], ['Sink mark', 60]], [['Short shot', 310, 0], ['Flash', 95, 0], ['Sink mark', 60, 0]]),
          ],
          missing_by: 0,
        },
        stdout: '',
      },
    })
    const pies = await within(entry()).findAllByRole('img', { name: /^Pie chart of Cost, Shift = / })
    expect(pies).toHaveLength(2)
    expect(pies[0].getAttribute('aria-label')).toBe('Pie chart of Cost, Shift = Day. Short shot 57.6%; Flash 42.4%.')
    expect(pies[1].textContent).toContain('Short shot 310 (66.7%)')
    expect(entry().textContent).toContain('Cost, Shift = Day: Short shot alone is more than half of the total of 590: 57.6%. 1 row without a category was left out.')
  })
})
