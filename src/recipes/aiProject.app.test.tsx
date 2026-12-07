// A whole project an AI assistant wrote as a recipe, opened in StatLab: File › Open (or a drop)
// shows it in Run recipe, and one click starts the project with its data, notes and analyses.
import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { App } from '../app/App'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { createEngine, type WorkerLike } from '../engine/engine'
import type { EngineRequest } from '../engine/protocol'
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
afterEach(() => vi.restoreAllMocks())

const PROJECT = {
  format: 'statlab-recipe',
  version: 2,
  name: 'Lathe 3 diameters',
  description: 'Are the shafts from lathe 3 within 25.00 ± 0.05 mm?',
  data: {
    columns: [
      { name: 'Diameter', type: 'numeric', values: [25.012, 24.998, 25.004, 25.021, null] },
      { name: 'Shift', type: 'text', values: ['A', 'B', 'A', 'B', 'A'] },
      { name: 'Measured', type: 'date', values: ['2026-12-01', '2026-12-01 14:30', '2026-12-02', '2026-12-02', '2026-12-03'] },
    ],
  },
  steps: [
    { note: 'Five shafts measured on the bench micrometer, one missing.' },
    { command: 'stat.basic.descriptive', settings: { columns: ['Diameter'] } },
  ],
}

/** An engine that records what it is asked to run, and never answers. */
function quietEngine() {
  const requests: EngineRequest[] = []
  const engine = createEngine((): WorkerLike => ({ onmessage: null, onerror: null, postMessage: (request) => requests.push(request), terminate: () => {} }))
  return { engine, requests }
}

function setup(start: Worksheet | null = null) {
  const user = userEvent.setup()
  const { engine, requests } = quietEngine()
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={US} engine={engine} />
    </I18nProvider>,
  )
  return { user, requests }
}

/** The next file input the app opens returns this file (jsdom has no file picker). */
function chooseFile(file: File) {
  vi.spyOn(HTMLInputElement.prototype, 'click').mockImplementation(function (this: HTMLInputElement) {
    if (this.type !== 'file') return
    Object.defineProperty(this, 'files', { value: [file], configurable: true })
    this.dispatchEvent(new Event('change'))
  })
}

async function choose(user: ReturnType<typeof userEvent.setup>, ...path: string[]) {
  for (const name of path) await user.click(screen.getByRole('menuitem', { name }))
}

const cell = (row: number, col: number) => screen.getByRole('grid', { name: 'Worksheet' }).querySelector(`[data-row="${row}"][data-col="${col}"]`)?.textContent
const entries = () => within(screen.getByRole('log', { name: 'Output' })).queryAllByRole('article').map((entry) => entry.textContent ?? '')
const asFile = (value: unknown, name = 'lathe-3.statlab.json') => new File([typeof value === 'string' ? value : JSON.stringify(value, null, 2)], name, { type: 'application/json' })

describe('a project an AI assistant wrote', () => {
  it('opens from File › Open in Run recipe, and starts the project with its data, notes and analyses', async () => {
    const { user, requests } = setup()
    chooseFile(asFile(PROJECT))
    await choose(user, 'File', 'Open project…')
    const dialog = await screen.findByRole('dialog', { name: 'Run recipe' }, { timeout: 5000 })
    expect(within(dialog).getByRole('textbox', { name: 'Recipe' })).toHaveProperty('value', JSON.stringify(PROJECT, null, 2))

    const data = within(dialog).getByRole('region', { name: 'Data' })
    expect(data.textContent).toContain('Diameter (numeric), Shift (text), Measured (date/time) · 5 rows')
    expect(data.textContent).toContain('starts a new project')
    const steps = within(dialog).getByRole('region', { name: 'Steps of “Lathe 3 diameters”' })
    expect(steps.textContent).toContain('Are the shafts from lathe 3 within 25.00 ± 0.05 mm?')
    expect(within(steps).getAllByRole('listitem').map((item) => item.textContent)).toEqual([
      '✎NoteFive shafts measured on the bench micrometer, one missing.',
      '✓Descriptive statistics, readyDiameter',
    ])

    await user.click(within(dialog).getByRole('button', { name: 'Start the project and run 1 step' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect([cell(-1, 0), cell(-1, 1), cell(-1, 2), cell(0, 0), cell(1, 1), cell(4, 0)]).toEqual(['Diameter', 'Shift', 'Measured', '25.012', 'B', '*'])
    expect(cell(1, 2)).toBe('12/01/2026 14:30')
    const log = entries()
    expect(log[0]).toContain('Started a new project with the data the recipe “Lathe 3 diameters” brings: 5 rows.')
    expect(log[1]).toContain('Ran the recipe “Lathe 3 diameters”: 1 step.')
    expect(log[2]).toContain('Five shafts measured on the bench micrometer, one missing.')
    expect(log[3]).toContain('Descriptive statistics')
    expect(log).toHaveLength(4)
    // The analysis runs on the recipe's data, in the Rust engine.
    const run = requests.find((request) => request.type === 'rust')
    expect(run?.type === 'rust' ? JSON.stringify(run.call.input) : '').toContain('25.012')

    // The project takes the recipe's name and description, ready for File › Report.
    await choose(user, 'File', 'Project details…')
    const details = await screen.findByRole('dialog', { name: 'Project details' }, { timeout: 5000 })
    expect(within(details).getByRole('textbox', { name: 'Project title' })).toHaveProperty('value', 'Lathe 3 diameters')
    expect(within(details).getByRole('textbox', { name: 'Description' })).toHaveProperty('value', PROJECT.description)
  })

  it('asks to save the work in progress before starting, and keeps it if cancelled', async () => {
    const start: Worksheet = { columns: [{ name: 'Old', type: 'numeric', values: [1, 2] }] }
    const { user } = setup(start)
    await waitFor(() => expect(cell(-1, 0)).toBe('Old'))
    // An assistant's whole answer, saved as a text file, will do.
    chooseFile(new File([`Here is your project:\n\n\`\`\`json\n${JSON.stringify(PROJECT)}\n\`\`\`\n`], 'answer.txt', { type: 'text/plain' }))
    await choose(user, 'File', 'Import data…')
    const dialog = await screen.findByRole('dialog', { name: 'Run recipe' }, { timeout: 5000 })
    await user.click(within(dialog).getByRole('button', { name: 'Start the project and run 1 step' }))
    const prompt = await screen.findByRole('dialog', { name: 'Save your changes?' })
    await user.click(within(prompt).getByRole('button', { name: 'Cancel' }))
    expect(cell(-1, 0)).toBe('Old')
    expect(entries()).toEqual([])
  })

  it('names what is wrong with its data and runs nothing', async () => {
    const { user } = setup()
    const broken = { ...PROJECT, data: { columns: [{ name: 'Diameter', type: 'numeric', values: [25.01, 'about 25', 24.99] }, { name: 'diameter', type: 'text', values: [] }] } }
    chooseFile(asFile(broken))
    await choose(user, 'File', 'Open project…')
    const dialog = await screen.findByRole('dialog', { name: 'Run recipe' }, { timeout: 5000 })
    const data = within(dialog).getByRole('region', { name: 'Data' })
    expect(within(data).getAllByRole('listitem').map((item) => item.textContent)).toEqual([
      'Column 1 (“Diameter”), row 2: a numeric column takes numbers, or null when missing.',
      'Column 2: another column is already named “diameter” (names are unique, ignoring case).',
    ])
    expect(within(dialog).queryByRole('region', { name: /Steps/ })).toBeNull()
    expect(within(dialog).getByRole('button', { name: 'Start the project' })).toHaveProperty('disabled', true)
  })

  it('runs a recipe without data on the worksheet, and names an untitled project after it', async () => {
    const { user } = setup({ columns: [{ name: 'Diameter', type: 'numeric', values: [25.01, 24.99] }] })
    await waitFor(() => expect(cell(-1, 0)).toBe('Diameter'))
    const { data: _data, ...recipe } = PROJECT
    await choose(user, 'File', 'Run recipe…')
    const dialog = await screen.findByRole('dialog', { name: 'Run recipe' }, { timeout: 5000 })
    await user.click(within(dialog).getByRole('textbox', { name: 'Recipe' }))
    await user.paste(JSON.stringify(recipe))
    expect(within(dialog).queryByRole('region', { name: 'Data' })).toBeNull()
    await user.click(within(dialog).getByRole('button', { name: 'Run 1 step' }))
    expect(cell(-1, 0)).toBe('Diameter')
    const log = entries()
    expect(log[0]).toContain('Ran the recipe “Lathe 3 diameters”: 1 step.')
    expect(log[1]).toContain('Five shafts measured')
    expect(log[2]).toContain('Descriptive statistics')
    await choose(user, 'File', 'Project details…')
    const details = await screen.findByRole('dialog', { name: 'Project details' }, { timeout: 5000 })
    expect(within(details).getByRole('textbox', { name: 'Project title' })).toHaveProperty('value', 'Lathe 3 diameters')
  })
})
