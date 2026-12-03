import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { App } from '../app/App'
import type { FormulaValue } from '../data/formula'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { I18nProvider } from '../i18n/I18nProvider'
import { addCalculation, copyText, EMPTY_PAD, MAX_ENTRIES, PAD_STORAGE_KEY, parsePad } from './calcPad'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const DE: Regional = { decimal: ',', dateOrder: 'dmy' }
const number = (x: number): FormulaValue => ({ type: 'numeric', values: [x], scalar: true })

describe('the calculator pad’s memory', () => {
  it('keeps each line, sets ans, and stores named results', () => {
    let pad = addCalculation(EMPTY_PAD, ' 1 + 1 ', { name: null, value: number(2) })
    pad = addCalculation(pad, 'x = ans * 3', { name: 'x', value: number(6) })
    expect(pad.entries.map((e) => [e.id, e.input, e.name])).toEqual([
      [1, '1 + 1', null],
      [2, 'x = ans * 3', 'x'],
    ])
    expect(pad.variables).toEqual({ x: number(6), ans: number(6) })
  })

  it('replaces a variable whose name differs only in case', () => {
    const pad = addCalculation({ entries: [], variables: { Rate: number(1) } }, 'RATE = 2', { name: 'RATE', value: number(2) })
    expect(Object.keys(pad.variables).sort()).toEqual(['RATE', 'ans'])
  })

  it('forgets the oldest lines past the limit', () => {
    let pad = EMPTY_PAD
    for (let i = 0; i < MAX_ENTRIES + 5; i++) pad = addCalculation(pad, String(i), { name: null, value: number(i) })
    expect(pad.entries).toHaveLength(MAX_ENTRIES)
    expect(pad.entries[0].input).toBe('5')
    expect(pad.entries[MAX_ENTRIES - 1].id).toBe(MAX_ENTRIES + 5)
  })

  it('copies every value in full, one per line, in the regional format', () => {
    expect(copyText(number(1 / 3), DE)).toBe('0,333333333333333')
    expect(copyText({ type: 'numeric', values: [1.5, null, 2], scalar: false }, MX)).toBe('1.5\n*\n2')
  })

  it('reads back what it saved, and ignores anything malformed', () => {
    const pad = addCalculation(EMPTY_PAD, 'x = 2', { name: 'x', value: number(2) })
    expect(parsePad(JSON.stringify(pad))).toEqual(pad)
    expect(parsePad('{not json')).toEqual(EMPTY_PAD)
    expect(parsePad(null)).toEqual(EMPTY_PAD)
    expect(
      parsePad(JSON.stringify({ entries: [{ id: 1, input: '1', name: null, value: { type: 'numeric', values: ['NaN'] } }], variables: { y: 5 } })),
    ).toEqual(EMPTY_PAD)
  })
})

// jsdom has no layout; give the grid a viewport so the virtualizer renders cells.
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
    { name: 'Diameter', type: 'numeric', values: [10.2, 9.8, 10.1] },
    { name: 'Line', type: 'text', values: ['A', 'B', 'A'] },
  ],
}

async function setup() {
  const user = userEvent.setup()
  const store: WorksheetStore = { load: async () => start, save: async () => {} }
  render(
    <I18nProvider>
      <App store={store} regional={MX} />
    </I18nProvider>,
  )
  await waitFor(() => expect(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="0"][data-col="0"]')?.textContent).toBe('10.2'))
  return { user }
}

async function openPad(user: ReturnType<typeof userEvent.setup>) {
  for (const name of ['Calc', 'Super calculator']) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
  const pad = await screen.findByRole('complementary', { name: 'Super calculator' })
  return { pad, input: within(pad).getByRole('textbox', { name: 'Expression' }) }
}

const answers = (pad: HTMLElement) =>
  within(within(pad).getByRole('log', { name: 'Calculations' }))
    .queryAllByRole('listitem')
    .map((item) => item.querySelector('.calcpad__value')?.textContent)

describe('Calc › Super calculator', () => {
  it('opens beside the worksheet with the cursor in its input, and works out each line on Enter', async () => {
    const { user } = await setup()
    const { pad, input } = await openPad(user)
    expect(document.activeElement).toBe(input)

    await user.type(input, 'NORMINV(0.975)')
    expect(within(pad).getByText('= 1.95996398454')).toBeTruthy()
    await user.keyboard('{Enter}')
    expect(input).toHaveProperty('value', '')
    expect(answers(pad)).toEqual(['= 1.95996398454'])

    await user.type(input, 'ans * 2{Enter}')
    expect(answers(pad)).toEqual(['= 1.95996398454', '= 3.91992796908'])
  })

  it('reads columns, keeps variables, and leaves the worksheet alone', async () => {
    const { user } = await setup()
    const { pad, input } = await openPad(user)
    await user.type(input, 'm = MEAN(Diameter){Enter}')
    await user.type(input, 'Diameter - m{Enter}')
    expect(answers(pad)).toEqual(['= 10.0333333333', '= 3 values: 0.166666666667, -0.233333333333, 0.0666666666667'])

    const variables = within(pad).getByRole('region', { name: 'Variables' })
    expect(within(variables).getAllByRole('listitem').map((item) => item.textContent)).toEqual(['ans = 3 values', 'm = 10.0333333333'])
    await user.click(within(variables).getByRole('button', { name: 'Insert m' }))
    expect(input).toHaveProperty('value', 'm')
    expect(document.activeElement).toBe(input)

    // Nothing was written to the worksheet, and there is nothing to undo.
    const grid = screen.getByRole('grid', { name: 'Worksheet' })
    expect(grid.querySelector('[data-row="0"][data-col="2"]')?.textContent).toBe('')
    expect(within(screen.getByRole('log', { name: 'Output' })).queryAllByRole('article')).toHaveLength(0)
  })

  it('shows what is wrong on Enter, and keeps the line to fix', async () => {
    const { user } = await setup()
    const { pad, input } = await openPad(user)
    await user.type(input, 'mean = 2{Enter}')
    expect(within(pad).getByRole('alert').textContent).toBe(
      'mean is the name of a function or keyword. Give the variable another name. (at character 1)',
    )
    expect(input).toHaveProperty('value', 'mean = 2')
    expect(input.getAttribute('aria-invalid')).toBe('true')

    await user.clear(input)
    await user.type(input, 'y + 1{Enter}')
    expect(within(pad).getByRole('alert').textContent).toBe('There is no column or variable named “y”. (at character 1)')
    expect(answers(pad)).toEqual([])
  })

  it('brings back earlier lines with the arrow keys', async () => {
    const { user } = await setup()
    const { input } = await openPad(user)
    await user.type(input, '1 + 1{Enter}2 + 2{Enter}draft')
    await user.keyboard('{ArrowUp}')
    expect(input).toHaveProperty('value', '2 + 2')
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(input).toHaveProperty('value', '1 + 1')
    await user.keyboard('{ArrowDown}{ArrowDown}')
    expect(input).toHaveProperty('value', 'draft')
  })

  it('copies an answer in full', async () => {
    const { user } = await setup()
    const { pad, input } = await openPad(user)
    await user.type(input, '1/3{Enter}')
    await user.click(within(pad).getByRole('button', { name: 'Copy the answer to 1/3' }))
    expect(await navigator.clipboard.readText()).toBe('0.333333333333333')
    expect(within(pad).getByRole('status').textContent).toBe('Copied')
  })

  it('opens with Ctrl+K, closes with Escape, and remembers its lines for next time', async () => {
    const { user } = await setup()
    const cell = screen.getByRole('grid', { name: 'Worksheet' }).querySelector<HTMLElement>('[data-row="1"][data-col="0"]')!
    await user.click(cell)
    await user.keyboard('{Control>}k{/Control}')
    const pad = await screen.findByRole('complementary', { name: 'Super calculator' })
    const input = within(pad).getByRole('textbox', { name: 'Expression' })
    expect(document.activeElement).toBe(input)
    await user.type(input, 'k = 7{Enter}')
    expect(JSON.parse(localStorage.getItem(PAD_STORAGE_KEY)!).variables.k).toEqual(number(7))

    await user.keyboard('{Escape}')
    expect(screen.queryByRole('complementary', { name: 'Super calculator' })).toBeNull()
    expect(document.activeElement?.closest('[role="grid"]')).not.toBeNull()

    const again = await openPad(user)
    expect(answers(again.pad)).toEqual(['= 7'])
    await user.click(within(again.pad).getByRole('button', { name: 'Clear calculations and variables' }))
    expect(answers(again.pad)).toEqual([])
    expect(localStorage.getItem(PAD_STORAGE_KEY)).toBeNull()
  })
})
