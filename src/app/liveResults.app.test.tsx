// Results that follow their data: after an edit, a result whose columns changed runs again in
// place (or offers Update when auto-update is off), and says when a column it needs is gone.
import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { createEngine, type WorkerLike } from '../engine/engine'
import type { EngineMessage, EngineRequest } from '../engine/protocol'
import { I18nProvider } from '../i18n/I18nProvider'
import type { SessionStore } from '../output/session'
import { App } from './App'

const US: Regional = { decimal: '.', dateOrder: 'mdy' }

beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get: () => 900 })
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', { configurable: true, get: () => 400 })
})
afterAll(() => {
  Reflect.deleteProperty(HTMLElement.prototype, 'clientWidth')
  Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight')
})
afterEach(() => vi.restoreAllMocks())

/** Files the app hands the browser to download. */
function captureDownloads() {
  const blobs = new Map<string, Blob>()
  const downloads: { name: string; blob: Blob }[] = []
  vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => {
    const url = `blob:test/${blobs.size}`
    blobs.set(url, blob as Blob)
    return url
  })
  vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {})
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    const blob = blobs.get(this.getAttribute('href') ?? '')
    if (blob) downloads.push({ name: this.download, blob })
  })
  return downloads
}

const start: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, 10] },
    { name: 'Width', type: 'numeric', values: [4, 5, 6] },
  ],
}

async function setup(follow: boolean) {
  const user = userEvent.setup()
  const requests: EngineRequest[] = []
  let worker: WorkerLike | null = null
  const engine = createEngine(() => {
    worker = { onmessage: null, onerror: null, postMessage: (request) => requests.push(request), terminate: () => {} }
    return worker
  })
  const reply = (message: EngineMessage) => worker?.onmessage?.({ data: message } as MessageEvent<EngineMessage>)
  // Descriptive statistics runs in the Rust engine; Show code keeps its Python.
  const runs = () => requests.filter((request): request is Extract<EngineRequest, { type: 'rust' }> => request.type === 'rust')
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  const saved: unknown[] = []
  const session: SessionStore = { load: async () => null, save: async (value) => void saved.push(value) }
  render(
    <I18nProvider>
      <App store={store} session={session} regional={US} engine={engine} follow={follow} />
    </I18nProvider>,
  )
  const grid = screen.getByRole('grid', { name: 'Worksheet' })
  const cell = (row: number, col: number) => grid.querySelector(`[data-row="${row}"][data-col="${col}"]`) as HTMLElement
  await waitFor(() => expect(cell(0, 0)?.textContent).toBe('10.2'))
  // Descriptive statistics of Diameter, the cursor's column.
  for (const name of ['Stat', 'Basic Statistics', 'Descriptive statistics']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: 'Descriptive statistics' })
  await user.click(within(dialog).getByRole('button', { name: 'OK' }))
  const first = runs()[0]
  reply({ type: 'done', id: first.id, outcome: { value: { Diameter: stats(10) }, stdout: '' } })
  const entry = within(screen.getByRole('log', { name: 'Output' })).getByRole('article')
  await within(entry).findByRole('table')
  return { user, entry, cell, reply, runs, saved }
}

const stats = (mean: number) => ({ N: 3, 'N*': 0, Mean: mean, 'SE Mean': 0.1155, StDev: 0.2, Minimum: 9.8, Q1: 9.8, Median: 10, Q3: 10.2, Maximum: 10.2 })
const meanCell = (entry: HTMLElement) => within(within(entry).getByRole('table')).getAllByRole('row')[1].querySelectorAll('td')[2].textContent

describe('results that follow their data', () => {
  it('run again by themselves when a value they use changes, keeping the old result until the new one arrives', async () => {
    const { user, entry, cell, reply, runs, saved } = await setup(true)
    expect(meanCell(entry)).toBe('10.000')
    // Another column changes: nothing to do.
    await user.click(cell(0, 1))
    await user.keyboard('40{Enter}')
    await new Promise((resolve) => setTimeout(resolve, 700))
    expect(runs()).toHaveLength(1)

    await user.click(cell(2, 0))
    await user.keyboard('16{Enter}')
    await waitFor(() => expect(runs()).toHaveLength(2), { timeout: 3000 })
    const again = runs()[1]
    expect(again.call.input).toEqual({ columns: [{ name: 'Diameter', values: [10.2, 9.8, 16] }] })
    // While it runs, the old result stays, marked as updating.
    expect(within(entry).getByText('Updating with the changed data…')).toBeTruthy()
    expect(entry.getAttribute('aria-busy')).toBe('true')
    expect(meanCell(entry)).toBe('10.000')

    reply({ type: 'done', id: again.id, outcome: { value: { Diameter: stats(12) }, stdout: '' } })
    await waitFor(() => expect(meanCell(entry)).toBe('12.000'))
    expect(within(entry).queryByText('Updating with the changed data…')).toBeNull()
    expect(within(entry).getByText(/· updated /)).toBeTruthy()
    // Show code shows the script that made the new result.
    await user.click(within(entry).getByRole('button', { name: 'Show code' }))
    const code = within(entry).getByLabelText('Python code').textContent!
    expect(code).toContain('10.2, 9.8, 16,')
    // So does the notebook.
    const downloads = captureDownloads()
    await user.click(within(entry).getByRole('button', { name: 'Download notebook' }))
    // The notebook writer loads on first use, which can take a moment when the whole suite runs.
    await waitFor(() => expect(downloads.map((d) => d.name)).toEqual(['descriptive_statistics.ipynb']), { timeout: 5000 })
    const cells = JSON.parse(await downloads[0].blob.text()).cells as { source: string[] }[]
    expect(cells[0].source.join('')).toMatch(/^# Descriptive statistics\n/)
    expect(cells[1].source.join('')).toBe(code)
    // The project keeps what it needs to run the result again.
    await waitFor(() => expect(JSON.stringify(saved.at(-1))).toContain('"source":{"settings":{"columns":["Diameter"]}'))
  })

  it('offer Update instead when auto-update is off, and say when a column they need is gone', async () => {
    const { user, entry, cell, reply, runs } = await setup(false)
    expect(screen.getByRole('checkbox', { name: 'Auto-update' })).toHaveProperty('checked', false)
    await user.click(cell(1, 0))
    await user.keyboard('11{Enter}')
    const update = await within(entry).findByRole('button', { name: 'Update' }, { timeout: 3000 })
    expect(within(entry).getByText(/Its data changed since this ran\./)).toBeTruthy()
    expect(runs()).toHaveLength(1)
    await user.click(update)
    await waitFor(() => expect(runs()).toHaveLength(2))
    reply({ type: 'done', id: runs()[1].id, outcome: { value: { Diameter: stats(10.4) }, stdout: '' } })
    await waitFor(() => expect(meanCell(entry)).toBe('10.400'))
    await waitFor(() => expect(within(entry).queryByRole('button', { name: 'Update' })).toBeNull(), { timeout: 3000 })

    // Renaming the column leaves the result on its old data, and says why.
    await user.click(cell(0, 0))
    await user.keyboard('{ArrowUp}Dia{Enter}')
    expect(cell(-1, 0).textContent).toBe('Dia')
    await within(entry).findByText(/no column is named “Diameter” now/, undefined, { timeout: 3000 })
    expect(meanCell(entry)).toBe('10.400')

    // Turning auto-update on runs nothing that cannot run.
    await user.click(screen.getByRole('checkbox', { name: 'Auto-update' }))
    await new Promise((resolve) => setTimeout(resolve, 700))
    expect(runs()).toHaveLength(2)
  })
})
