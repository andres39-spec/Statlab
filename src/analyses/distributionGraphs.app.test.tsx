import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { App } from '../app/App'
import { normalPdf } from '../data/distributions'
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

const start: Worksheet = { columns: [{ name: 'Hours', type: 'numeric', values: [120, 85, 240, 160, 60, null] }] }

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
  const lastRust = () => requests.filter((request) => request.type === 'rust').at(-1) as Extract<EngineRequest, { type: 'rust' }>
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={US} engine={engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('120'))
  for (const name of path) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: dialogName })
  return { user, dialog, reply, lastRun, lastRust, requests }
}

const entry = () => within(screen.getByRole('log', { name: 'Output' })).getByRole('article')

describe('Graph › Probability plot', () => {
  it('fits a Weibull without intervals and shows the fit', async () => {
    const { user, dialog, reply, lastRust, requests } = await open(['Graph', 'Probability plot'], 'Probability plot')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Distribution' }), 'weibull')
    expect(dialog.textContent).toContain('Fits only values above 0, and plots them on a log scale.')
    const level = within(dialog).getByRole('textbox', { name: 'Confidence level (%)' })
    await user.clear(level)
    await user.type(level, '40')
    expect(ok).toHaveProperty('disabled', true)
    await user.click(within(dialog).getByRole('checkbox', { name: 'Confidence intervals for the percentiles' }))
    expect(within(dialog).queryByRole('textbox', { name: 'Confidence level (%)' })).toBeNull()
    await user.click(ok)

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust']) // Python is not loaded for it.
    expect(run.call).toEqual({ command: 'graph.probability', input: { columns: [{ name: 'Hours', values: [120, 85, 240, 160, 60, null] }], distribution: 'weibull', level: 0.95 } })
    const percent = [12.96, 31.48, 50, 68.52, 87.04]
    const line = { percent: [1, 50, 99], fit: [20, 140, 330], lower: [10, 120, 250], upper: [40, 165, 440] }
    const percentiles = [1, 5, 10, 50, 90, 95, 99].map((p) => [p, p * 3, p * 2, p * 4])
    const value = { Hours: { N: 5, 'N*': 1, sorted: [60, 85, 120, 160, 240], percent, problem: null, params: [2.1, 150.2], ad: 0.18, p: null, bound: null, line, percentiles } }
    reply({ type: 'done', id: run.id, outcome: { value, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Fitted Weibull distribution' })
    expect(within(table).getAllByRole('row').map((row) => row.textContent)).toEqual(['VariableNN*ShapeScaleAD', 'Hours512.1000150.200.180'])
    expect(within(entry()).getByRole('table', { name: 'Fitted percentiles of Hours' })).toBeTruthy()
    expect(within(entry()).getAllByRole('img', { name: /Probability plot of Hours: 5 values against a fitted Weibull distribution/ }).length).toBeGreaterThan(0)
  })
})

describe('Graph › Distribution plot', () => {
  it('compares up to four distributions, and shades an area of one', async () => {
    const { user, dialog, reply, lastRust, requests } = await open(['Graph', 'Distribution plot'], 'Distribution plot')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const add = within(dialog).getByRole('button', { name: 'Add a distribution to compare' })
    await user.click(add)
    expect(within(dialog).getByRole('group', { name: 'Distribution 2' })).toBeTruthy()
    expect(within(dialog).queryByRole('combobox', { name: 'Shade an area' })).toBeNull()
    expect(dialog.textContent).toContain('To shade an area, plot a single distribution.')
    await user.click(add)
    await user.click(add)
    expect(within(dialog).queryByRole('button', { name: 'Add a distribution to compare' })).toBeNull()
    for (const n of [4, 3, 2]) await user.click(within(dialog).getByRole('button', { name: `Remove distribution ${n}` }))

    const sd = within(dialog).getByRole('textbox', { name: 'Standard deviation' })
    await user.clear(sd)
    await user.type(sd, '0')
    expect(ok).toHaveProperty('disabled', true)
    expect(within(dialog).getByRole('status').textContent).toBe('Standard deviation must be greater than 0.')
    await user.clear(sd)
    await user.type(sd, '15')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Shade an area' }), 'middle')
    await user.type(within(dialog).getByRole('textbox', { name: 'Mean' }), '0')
    await user.click(within(dialog).getByRole('radio', { name: 'Values of x' }))
    await user.type(within(dialog).getByRole('textbox', { name: 'Lower x value' }), '120')
    await user.type(within(dialog).getByRole('textbox', { name: 'Upper x value' }), '80')
    expect(ok).toHaveProperty('disabled', true)
    expect(within(dialog).getByRole('status').textContent).toBe('The lower x value must be below the upper one.')
    await user.click(within(dialog).getByRole('radio', { name: 'Its probability' }))
    const probability = within(dialog).getByRole('textbox', { name: 'Probability' })
    await user.clear(probability)
    await user.type(probability, '0.95')
    await user.click(ok)

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust']) // Python is not loaded for it.
    expect(run.call).toEqual({
      command: 'graph.distribution',
      input: { distributions: [{ name: 'normal', parameters: [0, 15] }], shade: { by: 'probability', area: 'middle', values: [0.95] } },
    })
    const x = Array.from({ length: 41 }, (_, i) => -60 + 3 * i)
    const curve = { discrete: false, x, y: x.map((v) => normalPdf(v, 0, 15)), mean: 0, sd: 15 }
    reply({ type: 'done', id: run.id, outcome: { value: { curves: [curve], shade: { cuts: [-29.399, 29.399], probability: 0.95, pieces: [0.95] } }, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Shaded area' })
    expect(within(table).getAllByRole('row').map((row) => row.textContent)).toEqual(['AreaProbability', 'P(-29.399 ≤ X ≤ 29.399)0.9500'])
    expect(entry().textContent).toContain('The middle area with probability 0.9500 runs from -29.399 to 29.399')
  })
})
