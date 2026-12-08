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

const start: Worksheet = {
  columns: [
    { name: 'Cycle', type: 'numeric', values: [14.2, 13.8, 14.5, 14.1, 15.2, 15.0, 15.3, 15.1] },
    { name: 'Defect', type: 'text', values: ['Scratch', 'Dent', 'Scratch', 'Burr', 'Scratch', 'Dent', null, 'Scratch'] },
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
  const lastRust = () => requests.filter((request) => request.type === 'rust').at(-1) as Extract<EngineRequest, { type: 'rust' }>
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={US} engine={engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('14.2'))
  for (const name of path) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: dialogName })
  return { user, dialog, reply, lastRust, requests }
}

const entry = () => within(screen.getByRole('log', { name: 'Output' })).getByRole('article')

describe('Stat › Quality Tools', () => {
  it('runs a run chart of single values, offering means or medians only for subgroups', async () => {
    const { user, dialog, reply, lastRust, requests } = await open(['Stat', 'Quality Tools', 'Run chart'], 'Run chart')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const size = within(dialog).getByRole('textbox', { name: 'Subgroup size' })
    expect(size).toHaveProperty('value', '1')
    expect(within(dialog).queryByRole('group', { name: 'Each subgroup’s point' })).toBeNull()
    await user.clear(size)
    expect(ok).toHaveProperty('disabled', true)
    await user.type(size, '2')
    expect(within(dialog).getByRole('group', { name: 'Each subgroup’s point' })).toBeTruthy()
    await user.clear(size)
    await user.type(size, '1')
    await user.click(ok)

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust'])
    expect(run.call).toEqual({ command: 'stat.quality.run-chart', input: { charts: [{ name: 'Cycle', values: start.columns[0].values }], plot: 'mean' } })
    const about = { runs: 2, expected: 5, above: 4, below: 4, on_median: 0, longest: 4, first: 0, last: 3, z: -2.29, clustering: 0.011, mixtures: 0.989 }
    const updown = { runs: 5, expected: 5, flat: 0, longest: 2, first: 1, last: 2, z: 0, trends: 0.5, oscillation: 0.5 }
    reply({ type: 'done', id: run.id, outcome: { value: { Cycle: { N: 8, 'N*': 0, points: start.columns[0].values, median: 14.75, about, updown } }, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Runs about the median' })
    expect(within(table).getAllByRole('row')[1].textContent).toBe('Cycle814.7502' + '5.00040.0110.989')
    expect(within(entry()).getAllByRole('img', { name: /Run chart of Cycle/ }).length).toBeGreaterThan(0)
  })

  it('runs a Pareto chart of a text column in Rust, combining after a valid percent, and shows its Python', async () => {
    const { user, dialog, reply, lastRust, requests } = await open(['Stat', 'Quality Tools', 'Pareto chart'], 'Pareto chart')
    expect(within(dialog).getByRole('combobox', { name: 'Defects or categories' })).toHaveProperty('value', '1')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const percent = within(dialog).getByRole('textbox', { name: 'After this cumulative percent' })
    expect(percent).toHaveProperty('value', '95')
    await user.clear(percent)
    await user.type(percent, '100')
    expect(ok).toHaveProperty('disabled', true)
    await user.click(within(dialog).getByRole('checkbox', { name: 'Combine the smallest categories into Other' }))
    expect(within(dialog).queryByRole('textbox', { name: 'After this cumulative percent' })).toBeNull()
    expect(ok).toHaveProperty('disabled', false)
    await user.click(ok)

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust'])
    expect(run.call).toEqual({
      command: 'stat.quality.pareto',
      input: { defects: ['Scratch', 'Dent', 'Scratch', 'Burr', 'Scratch', 'Dent', null, 'Scratch'], frequencies: null, groups: null, combine: null },
    })
    const bars = [
      { label: 'Scratch', count: 4, percent: 57.14, cumulative: 57.14, combined: 0 },
      { label: 'Dent', count: 2, percent: 28.57, cumulative: 85.71, combined: 0 },
      { label: 'Burr', count: 1, percent: 14.29, cumulative: 100, combined: 0 },
    ]
    reply({ type: 'done', id: run.id, outcome: { value: { groups: [{ name: null, total: 7, missing: 1, bars }], missing_by: 0 }, stdout: '' } })
    const table = await within(entry()).findByRole('table')
    expect(within(table).getAllByRole('row').map((row) => row.textContent)).toEqual(['CategoryCountPercentCum %', 'Scratch457.1%57.1%', 'Dent228.6%85.7%', 'Burr114.3%100.0%'])
    expect(within(entry()).getAllByRole('img', { name: /Pareto chart of Defect/ }).length).toBeGreaterThan(0)
    await user.click(within(entry()).getByRole('button', { name: 'Show code' }))
    const code = within(entry()).getByLabelText('Python code').textContent
    expect(code).toContain('combine = None')
    expect(code).toContain('defects = [\n    "Scratch", "Dent", "Scratch", "Burr", "Scratch", "Dent",\n    None, "Scratch",\n]')
  })

  it('draws a cause-and-effect diagram from the usual six branches and the columns chosen', async () => {
    const { user, dialog, reply, lastRust } = await open(['Stat', 'Quality Tools', 'Cause-and-effect'], 'Cause-and-effect diagram')
    expect(within(dialog).getByRole('textbox', { name: 'Branch 1' })).toHaveProperty('value', 'Personnel')
    expect(within(dialog).getByRole('textbox', { name: 'Branch 6' })).toHaveProperty('value', 'Environment')
    await user.type(within(dialog).getByRole('textbox', { name: 'Effect (the problem)' }), 'Late orders')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Causes of branch 1' }), '1')
    await user.click(within(dialog).getByRole('button', { name: 'Add a branch' }))
    await user.type(within(dialog).getByRole('textbox', { name: 'Branch 7' }), 'Suppliers')
    await user.click(within(dialog).getByRole('checkbox', { name: 'Leave out branches without causes' }))
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRust()
    const empty = (label: string) => ({ label, cells: [] })
    expect(run.call).toEqual({
      command: 'stat.quality.cause-effect',
      input: {
        effect: 'Late orders',
        branches: [
          { label: 'Personnel', cells: start.columns[1].values },
          ...['Machines', 'Materials', 'Methods', 'Measurements', 'Environment', 'Suppliers'].map(empty),
        ],
        drop_empty: true,
      },
    })
    reply({ type: 'done', id: run.id, outcome: { value: { effect: 'Late orders', branches: [{ label: 'Personnel', causes: ['Scratch', 'Dent', 'Burr'] }] }, stdout: '' } })
    expect((await within(entry()).findAllByRole('img', { name: /Cause-and-effect diagram for Late orders/ })).length).toBeGreaterThan(0)
    expect(entry().textContent).toContain('The diagram lists 3 possible causes of Late orders on 1 branch.')
  })

  it('keeps the branches added once there are twelve and the add button goes', async () => {
    const { user, dialog, lastRust } = await open(['Stat', 'Quality Tools', 'Cause-and-effect'], 'Cause-and-effect diagram')
    const add = within(dialog).getByRole('button', { name: 'Add a branch' })
    for (let n = 7; n <= 12; n++) await user.click(add)
    expect(within(dialog).queryByRole('button', { name: 'Add a branch' })).toBeNull()
    await user.type(within(dialog).getByRole('textbox', { name: 'Branch 12' }), 'Last')
    await user.type(within(dialog).getByRole('textbox', { name: 'Effect (the problem)' }), 'Late orders')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    const branches = (lastRust().call.input as { branches: { label: string }[] }).branches
    // The six empty branches added are left out of the engine's input, as v1's builder leaves them.
    expect(branches.map((branch) => branch.label)).toEqual(['Personnel', 'Machines', 'Materials', 'Methods', 'Measurements', 'Environment', 'Last'])
  })

  it('checks the data with a typed increment, refusing one that is not above zero', async () => {
    const { user, dialog, reply, lastRust } = await open(['Stat', 'Quality Tools', 'Chunky-data'], 'Chunky-data check')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const increment = within(dialog).getByRole('textbox', { name: 'Measurement increment (optional)' })
    await user.type(increment, '0')
    expect(increment.getAttribute('aria-invalid')).toBe('true')
    expect(ok).toHaveProperty('disabled', true)
    await user.clear(increment)
    await user.type(increment, '0.1')
    await user.click(ok)

    const run = lastRust()
    expect(run.call).toEqual({ command: 'stat.quality.chunky-data', input: { charts: [{ name: 'Cycle', values: start.columns[0].values }], increment: 0.1 } })
    const ranges = [null, 0.4, 0.7, 0.4, 1.1, 0.2, 0.3, 0.2]
    const value = {
      Cycle: {
        N: 8,
        'N*': 0,
        increment: 0.1,
        distinct: 8,
        ranges,
        center: ranges.map((r) => (r === null ? null : 0.471)),
        ucl: ranges.map((r) => (r === null ? null : 1.54)),
        lcl: ranges.map(() => null),
        sigma: 0.418,
        limits: [{ n: 2, ranges: 7, zeros: 0, center: 0.471, ucl: 1.54, lcl: null, values: 16, verdict: 'adequate' }],
      },
    }
    reply({ type: 'done', id: run.id, outcome: { value, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Possible values within the limits' })
    expect(within(table).getAllByRole('row')[1].textContent).toBe('Cyclemoving ranges70*1.54016adequate')
    expect(entry().textContent).toContain('With the increment you gave, 0.1,')
  })
})
