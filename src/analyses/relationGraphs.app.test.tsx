// Graph › Dotplot, Interval plot, Scatterplot, Matrix plot and Bubble plot in the app: each dialog's
// choices reach the script, and the reply shows up in the Output pane.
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

const molding: Worksheet = {
  columns: [
    { name: 'Temp', type: 'numeric', values: [180, 190, 200, 210, 220, 230] },
    { name: 'Strength', type: 'numeric', values: [41.2, 43.9, 46.1, 47.8, 50.3, null] },
    { name: 'Mold', type: 'text', values: ['M1', 'M1', 'M1', 'M2', 'M2', 'M2'] },
    { name: 'Cost', type: 'numeric', values: [12, 15, 9, 20, 11, 14] },
  ],
}

async function open(path: string[], dialogName: string, start: Worksheet = molding) {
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
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe(start.columns[0].values[0]?.toString()))
  for (const name of path) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: dialogName })
  return { user, dialog, reply, lastRun, lastRust, requests }
}

const entry = () => within(screen.getByRole('log', { name: 'Output' })).getByRole('article')
const rowsOf = (table: HTMLElement) => within(table).getAllByRole('row').map((row) => row.textContent)
const fit = (r: number | null, intercept: number, slope: number) => ({ r, Intercept: intercept, Slope: slope, S: 0.4, 'R-sq': r === null ? null : r * r })

describe('Graph › Dotplot', () => {
  it('splits a variable by a group column and draws a row per group', async () => {
    const { user, dialog, reply, lastRust, requests } = await open(['Graph', 'Dotplot'], 'Dotplot')
    // The cursor's column, Temp, starts chosen; swap it for Strength.
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C2 Strength'])
    await user.deselectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C1 Temp'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups (optional)' }), 'C3-T Mold')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    // It runs in Rust, so Python is not loaded for it.
    expect(requests.map((request) => request.type)).toEqual(['rust'])
    const run = lastRust()
    expect(run.call.command).toBe('graph.dotplot')
    expect(run.call.input).toMatchObject({ rows: [{ variable: 'Strength', group: 'M1', values: [41.2, 43.9, 46.1] }, { variable: 'Strength', group: 'M2' }], decimals: 1 })
    const row = (n: number, centers: number[], counts: number[]) => ({ N: n, 'N*': 0, Mean: 45, StDev: 2, Minimum: 41.2, Median: 45, Maximum: 50.3, centers, counts })
    reply({ type: 'done', id: run.id, outcome: { value: { width: 0.2, rows: [row(3, [41.2, 44, 46.2], [1, 1, 1]), row(2, [47.8, 50.4], [1, 1])] }, stdout: '' } })
    const img = await within(entry()).findAllByRole('img', { name: /^Dotplot of Strength by Mold\. M1: 3 values/ })
    expect(img.length).toBeGreaterThan(0)
    expect(entry().textContent).toContain('Dots stack in intervals of 0.2, so values closer together than that can share a column.')
  })
})

describe('Graph › Interval plot', () => {
  it('offers pooling only with groups, checks the level and sends the choices', async () => {
    const { user, dialog, reply, lastRust } = await open(['Graph', 'Interval plot'], 'Interval plot')
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    // The cursor's column, Temp, starts chosen; swap it for Strength.
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C2 Strength'])
    await user.deselectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C1 Temp'])
    expect(within(dialog).queryByRole('checkbox', { name: /pooled standard deviation/ })).toBeNull()
    const level = within(dialog).getByRole('textbox', { name: 'Confidence level (%)' })
    await user.clear(level)
    await user.type(level, '100')
    expect(ok).toHaveProperty('disabled', true)
    await user.clear(level)
    await user.type(level, '90')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups (optional)' }), 'C3-T Mold')
    const pooled = within(dialog).getByRole('checkbox', { name: /Use the groups’ pooled standard deviation/ })
    expect(pooled.getAttribute('aria-describedby')).toBeTruthy()
    await user.click(pooled)
    await user.click(within(dialog).getByRole('checkbox', { name: 'Show the data' }))
    await user.click(ok)

    const run = lastRust()
    expect(run.call.command).toBe('graph.interval')
    expect(run.call.input).toMatchObject({ bars: 'ci', level: 90, pooled: true, show_data: true })
    const row = (n: number, mean: number, values: number[]) => ({ N: n, 'N*': 0, Mean: mean, StDev: 2, 'SE Mean': 1, DF: 3, Lower: mean - 2.35, Upper: mean + 2.35, values })
    reply({ type: 'done', id: run.id, outcome: { value: { rows: [row(3, 43.73, [41.2, 43.9, 46.1]), row(2, 49.05, [47.8, 50.3])], pooled: { Strength: { StDev: 1.9, DF: 3 } } }, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: '90% confidence intervals for the mean, with the pooled standard deviation' })
    expect(rowsOf(table)[1]).toBe('StrengthM13043.7302.0001.00041.38046.080')
    expect(rowsOf(within(entry()).getByRole('table', { name: 'Pooled standard deviation' }))).toEqual(['VariablePooled StDevDF', 'Strength1.9003'])
  })
})

describe('Graph › Scatterplot', () => {
  it('starts with Y against X, adds groups and lines, and shows each group’s fit', async () => {
    const { user, dialog, reply, lastRust } = await open(['Graph', 'Scatterplot'], 'Scatterplot')
    // The worksheet's cursor is on Temp, so Temp is X and the next column is Y.
    expect((within(dialog).getByRole('combobox', { name: 'X variable' }) as HTMLSelectElement).selectedOptions[0].textContent).toBe('C1 Temp')
    const ys = within(dialog).getByRole('listbox', { name: 'Y variables' }) as HTMLSelectElement
    expect(Array.from(ys.selectedOptions, (option) => option.textContent)).toEqual(['C2 Strength'])
    // X is not offered as a Y.
    expect(Array.from(ys.options, (option) => option.textContent)).toEqual(['C2 Strength', 'C4 Cost'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups (optional)' }), 'C3-T Mold')
    await user.click(within(dialog).getByRole('radio', { name: 'Least-squares line' }))
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRust()
    expect(run.call.command).toBe('graph.scatterplot')
    expect(run.call.input).toMatchObject({ line: 'linear', plots: [{ y: 'Strength', x: 'Temp', groups: [{ group: 'M1', x: [180, 190, 200] }, { group: 'M2' }] }] })
    const value = [{ 'N*': 1, groups: [{ x: [180, 190, 200], y: [41.2, 43.9, 46.1], fit: fit(0.998, -2.81, 0.245) }, { x: [210, 220], y: [47.8, 50.3], fit: fit(1, -4.7, 0.25) }] }]
    reply({ type: 'done', id: run.id, outcome: { value, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Correlation and least-squares line' })
    expect(rowsOf(table)[0]).toBe('YXMoldNrInterceptSlopeSR-sq')
    expect(rowsOf(table)[1]).toBe('StrengthTempM130.998-2.81000.245000.40099.6%')
    expect(entry().textContent).toContain('1 row was left out for a missing value.')
    expect(within(entry()).getAllByRole('img', { name: /^Scatterplot of Strength vs Temp by Mold: 5 points\./ }).length).toBeGreaterThan(0)
  })

  it('needs two numeric columns', async () => {
    const { dialog } = await open(['Graph', 'Scatterplot'], 'Scatterplot', { columns: [{ name: 'Temp', type: 'numeric', values: [1, 2] }] })
    expect(dialog.textContent).toContain('This graph needs at least 2 numeric columns with data.')
    expect(within(dialog).getByRole('button', { name: 'OK' })).toHaveProperty('disabled', true)
  })
})

describe('Graph › Matrix plot', () => {
  it('takes 2 to 10 columns, sends the layout and lines, and tabulates r', async () => {
    const wide: Worksheet = { columns: Array.from({ length: 11 }, (_, i) => ({ name: `X${i + 1}`, type: 'numeric' as const, values: [i, i + 1, i * 2] })) }
    const { user, dialog, reply, lastRust } = await open(['Graph', 'Matrix plot'], 'Matrix plot', wide)
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const list = within(dialog).getByRole('listbox', { name: 'Variables' })
    await user.selectOptions(list, wide.columns.map((column, i) => `C${i + 1} ${column.name}`))
    expect(ok).toHaveProperty('disabled', true)
    expect(dialog.textContent).toContain('Choose at most 10 columns.')
    expect(list.getAttribute('aria-invalid')).toBe('true')
    await user.deselectOptions(list, wide.columns.slice(3).map((column, i) => `C${i + 4} ${column.name}`))
    await user.click(within(dialog).getByRole('radio', { name: 'Each pair once (lower left)' }))
    await user.click(within(dialog).getByRole('checkbox', { name: 'Add least-squares lines' }))
    await user.click(ok)

    const run = lastRust()
    expect(run.call.command).toBe('graph.matrix')
    expect(run.call.input).toMatchObject({ columns: [{ name: 'X1', values: [0, 1, 0] }, { name: 'X2' }, { name: 'X3' }], groups: null, fit_lines: true })
    const r = [
      [1, 0.5, 0.9],
      [0.5, 1, 0.2],
      [0.9, 0.2, 1],
    ]
    const fits = [0, 1, 2].map((i) => [0, 1, 2].map((j) => (i === j ? null : [fit(r[i][j], 0, 1)])))
    reply({ type: 'done', id: run.id, outcome: { value: { r, N: r.map((row) => row.map(() => 3)), fits }, stdout: '' } })
    const table = await within(entry()).findByRole('table', { name: 'Pearson correlations (rows with both values)' })
    expect(rowsOf(table)).toEqual(['X1X2', 'X20.500', 'X30.9000.200'])
    expect(entry().textContent).toContain('X1 and X3 are the most closely related pair.')
    expect(within(entry()).getAllByRole('img', { name: /^Matrix plot of X1, X2, X3: 3 variables in 3 panels\./ }).length).toBeGreaterThan(0)
  })
})

describe('Graph › Bubble plot', () => {
  it('fills X, Y and size, limits groups to four and labels the bubbles', async () => {
    const plants: Worksheet = { ...molding, columns: [...molding.columns, { name: 'Plant', type: 'text', values: ['A', 'B', 'C', 'D', 'E', 'F'] }] }
    const { user, dialog, reply, lastRust } = await open(['Graph', 'Bubble plot'], 'Bubble plot', plants)
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    const chosen = (name: string) => (within(dialog).getByRole('combobox', { name }) as HTMLSelectElement).selectedOptions[0].textContent
    expect([chosen('X variable'), chosen('Y variable'), chosen('Bubble size')]).toEqual(['C1 Temp', 'C2 Strength', 'C4 Cost'])
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups (optional)' }), 'C5-T Plant')
    expect(dialog.textContent).toContain('Plant has 6 different values; a graph shows at most 4 groups.')
    expect(ok).toHaveProperty('disabled', true)
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Groups (optional)' }), 'C3-T Mold')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Bubble labels (optional)' }), 'C5-T Plant')
    await user.click(ok)

    const run = lastRust()
    expect(run.call.command).toBe('graph.bubble')
    expect(run.call.input).toMatchObject({ x: [180, 190, 200, 210, 220, 230], y: [41.2, 43.9, 46.1, 47.8, 50.3, null], groups: [0, 0, 0, 1, 1, 1] })
    const stats = { Mean: 1, StDev: 1, Minimum: 0, Maximum: 2 }
    const value = { rows: [0, 1, 2, 3, 4], x: [180, 190, 200, 210, 220], y: [41.2, 43.9, 46.1, 47.8, 50.3], size: [12, 15, 9, 20, 11], 'N*': 1, negative: 0, r: 0.998, stats: { x: stats, y: stats, size: stats } }
    reply({ type: 'done', id: run.id, outcome: { value, stdout: '' } })
    await within(entry()).findByRole('table', { name: 'The plotted bubbles' })
    expect(entry().textContent).toContain('The largest bubble is D (Cost 20) and the smallest C (Cost 9).')
  })
})
