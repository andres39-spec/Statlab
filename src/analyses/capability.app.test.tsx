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
  columns: [{ name: 'Bore', type: 'numeric', values: [10.1, 10.3, 9.9, 10.0, 10.2, 10.4, 9.8, 10.1, 10.0, 10.2] }],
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

async function openNormal() {
  const user = userEvent.setup()
  const control = controlledEngine()
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={MX} engine={control.engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('10.1'))
  for (const name of ['Stat', 'Quality Tools', 'Capability analysis', 'Normal']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: 'Normal capability analysis' })
  return { user, dialog, ...control }
}

const answer = {
  N: 10,
  'N*': 0,
  subgroups: 5,
  individuals: false,
  mean: 10.1,
  sigma: { within: 0.15, overall: 0.18 },
  dof: { within: 5, overall: 9 },
  indices: { Cp: 1.33, CPL: 1.56, CPU: 1.11, Cpk: 1.11, Pp: 1.11, PPL: 1.3, PPU: 0.93, Ppk: 0.93, Cpm: null },
  intervals: null,
  z: { within: { bench: null, lsl: null, usl: null }, overall: { bench: null, lsl: null, usl: null } },
  ppm: { observed: { below: 0, above: 100000, total: 100000 }, within: { below: 1.5, above: 420, total: 421.5 }, overall: { below: 46, above: 2700, total: 2746 } },
  bins: { edges: [9.8, 10, 10.2, 10.4, 10.6], counts: [2, 3, 3, 2] },
}

describe('Stat › Quality Tools › Capability analysis › Normal', () => {
  it('asks for a column, a subgroup size and at least one specification limit, in order', async () => {
    const { user, dialog } = await openNormal()
    const ok = within(dialog).getByRole('button', { name: 'OK' })
    expect(within(dialog).getByRole('combobox', { name: 'Variable' })).toHaveProperty('value', '0')
    expect(within(dialog).getByText('Enter at least one specification limit.')).toBeTruthy()
    expect(ok).toHaveProperty('disabled', true)

    await user.type(within(dialog).getByRole('textbox', { name: 'Subgroup size' }), '2')
    const lsl = within(dialog).getByRole('textbox', { name: 'Lower specification limit' })
    const usl = within(dialog).getByRole('textbox', { name: 'Upper specification limit' })
    await user.type(lsl, '11')
    await user.type(usl, '10.5')
    expect(within(dialog).getByText('The lower limit must be below the upper limit.')).toBeTruthy()
    expect(ok).toHaveProperty('disabled', true)
    await user.clear(lsl)
    await user.type(lsl, 'nine')
    expect(lsl.getAttribute('aria-invalid')).toBe('true')
    await user.clear(lsl)
    await user.type(lsl, '9.5')
    expect(ok).toHaveProperty('disabled', false)

    // Intervals need a level from 50 to 99.9.
    await user.click(within(dialog).getByRole('checkbox', { name: 'Confidence intervals for the indices' }))
    const level = within(dialog).getByRole('textbox', { name: 'Confidence level (%)' })
    expect(level).toHaveProperty('value', '95')
    await user.clear(level)
    await user.type(level, '100')
    expect(ok).toHaveProperty('disabled', true)
    await user.clear(level)
    await user.type(level, '90')
    expect(ok).toHaveProperty('disabled', false)
    // The capability summary's tests are not offered here.
    expect(within(dialog).queryByRole('group', { name: 'Tests for special causes' })).toBeNull()
  })

  it('runs the analysis and shows the indices, the parts per million and the histogram', async () => {
    const { user, dialog, reply, lastRust, requests } = await openNormal()
    await user.type(within(dialog).getByRole('textbox', { name: 'Subgroup size' }), '2')
    await user.type(within(dialog).getByRole('textbox', { name: 'Lower specification limit' }), '9.5')
    await user.type(within(dialog).getByRole('textbox', { name: 'Upper specification limit' }), '10.6')
    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Subgroups of 2 or more values' }), 'rbar')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    const run = lastRust()
    expect(requests.map((request) => request.type)).toEqual(['rust']) // Python is not loaded for it.
    expect(run.call.command).toBe('stat.quality.capability.normal')
    expect(run.call.input).toMatchObject({ name: 'Bore', lsl: 9.5, usl: 10.6, target: null, method: 'rbar', confidence: null, summary: null })
    expect((run.call.input as { subgroups: number[][] }).subgroups[0]).toEqual([10.1, 10.3])
    reply({ type: 'done', id: run.id, outcome: { value: answer, stdout: '' } })

    const entry = within(screen.getByRole('log', { name: 'Output' })).getByRole('article')
    const potential = await within(entry).findByRole('table', { name: 'Potential (within) capability' })
    expect(within(potential).getAllByRole('row').map((row) => row.textContent)).toContain('Cpk1.11')
    expect(within(entry).getByRole('table', { name: 'Performance (parts per million)' })).toBeTruthy()
    expect(within(entry).getAllByRole('img', { name: /Capability histogram of Bore/ }).length).toBeGreaterThan(0)
    expect(entry.textContent).toContain('1 of the 10 values is outside the specification (100000 PPM).')
  })

  it('runs in Rust without starting Python, and says what went wrong when the engine reports an error', async () => {
    const { user, dialog, reply, lastRust, requests } = await openNormal()
    expect(requests).toEqual([])
    await user.type(within(dialog).getByRole('textbox', { name: 'Subgroup size' }), '2')
    await user.type(within(dialog).getByRole('textbox', { name: 'Upper specification limit' }), '10.6')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    const output = within(screen.getByRole('log', { name: 'Output' }))
    reply({ type: 'error', id: lastRust().id, message: 'The input is not what this command takes' })
    expect((await output.findByRole('alert')).textContent).toBe('The engine reported an error: The input is not what this command takes')
    expect(requests.some((request) => request.type === 'start' || request.type === 'run')).toBe(false)
  })
})
