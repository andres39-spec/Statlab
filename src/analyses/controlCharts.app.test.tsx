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

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }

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
    { name: 'Width', type: 'numeric', values: [10, 10.1, 9.9, 10.5, 10, 10.1, 9.9, 10] },
    { name: 'Phase', type: 'text', values: ['A', 'A', 'A', 'A', 'B', 'B', 'B', 'B'] },
  ],
}

function controlledEngine() {
  const requests: EngineRequest[] = []
  let worker: WorkerLike | null = null
  const engine = createEngine(() => {
    worker = { onmessage: null, onerror: null, postMessage: (request) => requests.push(request), terminate: () => {} }
    return worker
  })
  const reply = (message: EngineMessage) => worker?.onmessage?.({ data: message } as MessageEvent<EngineMessage>)
  const lastRust = () => requests.filter((request) => request.type === 'rust').at(-1) as Extract<EngineRequest, { type: 'rust' }>
  return { engine, reply, lastRust, requests }
}

async function openIMR() {
  const user = userEvent.setup()
  const control = controlledEngine()
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={MX} engine={control.engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('10'))
  for (const name of ['Stat', 'Control Charts', 'Variables charts for individuals', 'I-MR chart']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: 'I-MR chart' })
  return { user, dialog, ...control }
}

const flat = (value: number) => Array<number>(8).fill(value)
const answer = {
  Width: {
    N: 8,
    'N*': 0,
    sizes: null,
    stages: [
      { start: 0, mean: 10, sigma: 0.1 },
      { start: 4, mean: 10, sigma: 0.1 },
    ],
    panels: {
      i: { values: start.columns[0].values, center: flat(10), ucl: flat(10.3), lcl: flat(9.7), tests: { 1: [3] } },
      mr: { values: [null, 0.1, 0.2, 0.6, null, 0.1, 0.2, 0.1], center: [null, ...flat(0.1).slice(1)], ucl: [null, ...flat(0.3).slice(1)], lcl: [null, ...flat(0).slice(1)], tests: { 1: [3] } },
    },
  },
}

describe('Stat › Control Charts › I-MR chart', () => {
  it('offers the tests each chart runs, with test 1 chosen, and checks the known values against the stages', async () => {
    const { user, dialog } = await openIMR()
    const tests = within(dialog).getByRole('group', { name: 'Tests for special causes' })
    const boxes = within(tests).getAllByRole('checkbox')
    expect(boxes).toHaveLength(8)
    expect(boxes.map((box) => (box as HTMLInputElement).checked)).toEqual([true, false, false, false, false, false, false, false])
    expect(within(tests).getByLabelText('Test 2: 9 points in a row on the same side of the center line')).toBeTruthy()

    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const mean = within(dialog).getByRole('textbox', { name: 'Mean' })
    await user.type(mean, 'ten')
    expect(mean.getAttribute('aria-invalid')).toBe('true')
    expect(ok).toHaveProperty('disabled', true)

    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Stages (optional)' }), 'C2-T Phase')
    await user.clear(mean)
    await user.type(mean, '10 10 10')
    expect(within(dialog).getByText('Give one value, or one for each of the 2 stages.')).toBeTruthy()
    expect(ok).toHaveProperty('disabled', true)
    await user.clear(mean)
    await user.type(mean, '10 *')
    expect(mean.getAttribute('aria-invalid')).toBeNull()
    expect(ok).toHaveProperty('disabled', false)
  })

  it('runs the chart and shows the limits, the failing point and the graph', async () => {
    const { user, dialog, reply, lastRust, requests } = await openIMR()
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Stages (optional)' }), 'C2-T Phase')
    await user.click(within(dialog).getByLabelText('Test 2: 9 points in a row on the same side of the center line'))
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust']) // Python is not loaded for it.
    expect(run.call).toEqual({
      command: 'stat.control-charts.individuals.i-mr',
      input: {
        chart: 'i-mr',
        charts: [{ name: 'Width', values: start.columns[0].values, stages: [0, 4] }],
        tests: [
          [1, 3],
          [2, 9],
        ],
        sigma: 'pooled', // the dialog's default; individuals charts do not use it
        historical: { mean: [null], sigma: [null] },
      },
    })
    reply({ type: 'done', id: run.id, outcome: { value: { Width: { ...answer.Width, panels: { i: { ...answer.Width.panels.i, tests: { 1: [3], 2: [] } }, mr: { ...answer.Width.panels.mr, tests: { 1: [3], 2: [] } } } } }, stdout: '' } })

    const entry = within(screen.getByRole('log', { name: 'Output' })).getByRole('article')
    const limits = await within(entry).findByRole('table', { name: 'Control limits' })
    expect(within(limits).getAllByRole('row')).toHaveLength(5)
    expect(within(entry).getAllByRole('img', { name: /I-MR chart of Width/ }).length).toBeGreaterThan(0)
    expect(entry.textContent).toContain('On the I chart of Width, 1 point fails a test for special causes: observation 4 (test 1).')
  })
})
