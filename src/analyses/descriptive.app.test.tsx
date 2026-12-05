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
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, null, 10] },
    { name: 'Line', type: 'text', values: ['A', 'B', 'A', 'B'] },
    { name: 'Width', type: 'numeric', values: [4, 5] },
  ],
}

/** An engine whose worker answers when the test says so. */
function controlledEngine() {
  const requests: EngineRequest[] = []
  let worker: WorkerLike | null = null
  const engine = createEngine(() => {
    worker = {
      onmessage: null,
      onerror: null,
      postMessage: (request) => requests.push(request),
      terminate: () => {},
    }
    return worker
  })
  const reply = (message: EngineMessage) => worker?.onmessage?.({ data: message } as MessageEvent<EngineMessage>)
  const lastRun = () => requests.filter((request) => request.type === 'run').at(-1) as Extract<EngineRequest, { type: 'run' }>
  return { engine, requests, reply, lastRun }
}

async function setup() {
  const user = userEvent.setup()
  const control = controlledEngine()
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={MX} engine={control.engine} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('10.2'))
  for (const name of ['Stat', 'Basic Statistics', 'Descriptive statistics']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const dialog = await screen.findByRole('dialog', { name: 'Descriptive statistics' })
  return { user, dialog, ...control }
}

const output = () => screen.getByRole('log', { name: 'Output' })
const stats = (value: number) => ({ N: 3, 'N*': 1, Mean: value, 'SE Mean': 0.1155, StDev: 0.2, Minimum: 9.8, Q1: 9.8, Median: 10, Q3: 10.2, Maximum: 10.2 })

describe('Stat › Basic Statistics › Descriptive statistics', () => {
  it('starts Python as the dialog opens, offering only numeric columns', async () => {
    const { dialog, requests } = await setup()
    expect(requests).toEqual([{ type: 'start' }])
    const list = within(dialog).getByRole('listbox', { name: 'Variables' })
    expect(within(list).getAllByRole('option').map((option) => option.textContent)).toEqual(['C1 Diameter', 'C3 Width'])
    // The worksheet's selection starts in C1, so the dialog starts with it.
    expect(within(list).getAllByRole('option', { selected: true }).map((option) => option.textContent)).toEqual(['C1 Diameter'])
    await userEvent.deselectOptions(list, ['C1 Diameter'])
    expect(within(dialog).getByRole('button', { name: 'OK' })).toHaveProperty('disabled', true)
    // The footer links to the lesson and to the formulas, each in a new tab.
    expect(within(dialog).getAllByRole('link').map((link) => [link.textContent, link.getAttribute('href'), link.getAttribute('target')])).toEqual([
      ['Learn about this tool (opens in a new tab)', '/learn/descriptive-statistics/', '_blank'],
      ['Formulas (opens in a new tab)', '/learn/formulas/#descriptive-statistics', '_blank'],
    ])
  })

  it('runs the analysis, then shows the statistics and the code that produced them', async () => {
    const { user, dialog, reply, lastRun } = await setup()
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C1 Diameter'])
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    expect(screen.queryByRole('dialog')).toBeNull()

    const entry = within(output()).getByRole('article')
    expect(entry.getAttribute('aria-busy')).toBe('true')
    expect(within(entry).getByText(/^Starting the Python engine/)).toBeTruthy()
    const run = lastRun()
    expect(run.script.packages).toEqual(['numpy'])
    expect(run.script.code).toContain('"Diameter": [\n        10.2, 9.8, nan, 10,\n    ],')

    reply({ type: 'done', id: run.id, outcome: { value: { Diameter: stats(10) }, stdout: '' } })
    const table = await within(entry).findByRole('table')
    expect(entry.getAttribute('aria-busy')).toBe('false')
    expect(within(table).getAllByRole('columnheader').map((cell) => cell.textContent)).toEqual([
      'Variable', 'N', 'N*', 'Mean', 'SE Mean', 'StDev', 'Minimum', 'Q1', 'Median', 'Q3', 'Maximum',
    ])
    const [, row] = within(table).getAllByRole('row')
    expect(within(row).getAllByRole('cell').map((cell) => cell.textContent)).toEqual(['3', '1', '10.000', '0.116', '0.200', '9.800', '9.800', '10.000', '10.200', '10.200'])
    expect(within(row).getByRole('rowheader').textContent).toBe('Diameter')

    await user.click(within(entry).getByRole('button', { name: 'Show code' }))
    expect(within(entry).getByLabelText('Python code').textContent).toBe(run.script.code)
    await user.click(within(entry).getByRole('button', { name: 'Copy code' }))
    expect(await navigator.clipboard.readText()).toBe(run.script.code)
    expect(screen.getByText('Python: ready')).toBeTruthy()
  })

  it('says what the results mean, defines each statistic and links to the lesson', async () => {
    const { user, dialog, reply, lastRun } = await setup()
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    reply({ type: 'done', id: lastRun().id, outcome: { value: { Diameter: stats(10) }, stdout: '' } })
    const entry = within(output()).getByRole('article')
    await within(entry).findByRole('table')

    // Open at first: the reading in words, with the region's numbers.
    const reading = within(entry).getByText('What these results say').closest('details')!
    expect(reading.open).toBe(true)
    expect(reading.textContent).toContain('Diameter has 3 values. 1 empty cell was left out. The mean (average) is 10.000')
    expect(reading.textContent).toContain('the t value for 2 degrees of freedom')

    // The glossary starts closed, and stays the way the reader leaves it for the next results.
    const glossary = within(entry).getByText('What each statistic means').closest('details')!
    expect(glossary.open).toBe(false)
    await user.click(within(glossary).getByText('What each statistic means'))
    expect(glossary.open).toBe(true)
    expect(within(glossary).getByText('SE Mean').nextElementSibling?.textContent).toMatch(/^standard error of the mean/)
    expect(localStorage.getItem('statlab.open.glossary')).toBe('1')

    const plot = within(entry).getByRole('img', { name: /^Summary plot of Diameter: minimum 9.800, Q1 9.800, median 10.000/ })
    expect(plot.tagName.toLowerCase()).toBe('svg')

    const [lesson, formulas] = within(entry).getAllByRole('link', { name: /\(opens in a new tab\)$/ })
    expect(lesson.getAttribute('href')).toBe('/learn/descriptive-statistics/')
    expect(lesson.getAttribute('target')).toBe('_blank')
    expect(formulas.textContent).toBe('Formulas (opens in a new tab)')
    expect(formulas.getAttribute('href')).toBe('/learn/formulas/#descriptive-statistics')
    expect(formulas.getAttribute('target')).toBe('_blank')
  })

  it('starts from the selected columns', async () => {
    const user = userEvent.setup()
    const { engine } = controlledEngine()
    render(
      <I18nProvider>
        <App store={{ load: async () => start, save: async () => {} }} regional={MX} engine={engine} />
      </I18nProvider>,
    )
    const grid = await screen.findByRole('grid', { name: 'Worksheet' })
    await waitFor(() => expect(grid.querySelector('[data-row="0"][data-col="2"]')?.textContent).toBe('4'))
    await user.click(grid.querySelector<HTMLElement>('[data-row="0"][data-col="2"]')!)
    for (const name of ['Stat', 'Basic Statistics', 'Descriptive statistics']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
    const dialog = await screen.findByRole('dialog', { name: 'Descriptive statistics' })
    const chosen = within(dialog).getAllByRole('option', { selected: true })
    expect(chosen.map((option) => option.textContent)).toEqual(['C3 Width'])
  })

  it('says what went wrong when Python cannot start or the script fails', async () => {
    const { user, dialog, reply, lastRun } = await setup()
    await user.selectOptions(within(dialog).getByRole('listbox', { name: 'Variables' }), ['C1 Diameter', 'C3 Width'])
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    reply({ type: 'error', id: lastRun().id, message: 'ValueError: bad input' })
    expect((await within(output()).findByRole('alert')).textContent).toBe('The engine reported an error: ValueError: bad input')

    for (const name of ['Stat', 'Basic Statistics', 'Descriptive statistics']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
    const again = await screen.findByRole('dialog', { name: 'Descriptive statistics' })
    await user.selectOptions(within(again).getByRole('listbox', { name: 'Variables' }), ['C1 Diameter'])
    await user.click(within(again).getByRole('button', { name: 'OK' }))
    reply({ type: 'failed', message: 'Failed to fetch' })
    await waitFor(() => expect(within(output()).getAllByRole('alert')).toHaveLength(2))
    expect(within(output()).getAllByRole('alert')[1].textContent).toMatch(/^The analysis engine could not start \(Failed to fetch\)/)
    expect(screen.getByText('Python: could not start')).toBeTruthy()
  })
})
