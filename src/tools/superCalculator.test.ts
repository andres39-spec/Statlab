import { screen, waitFor, within } from '@testing-library/dom'
import userEvent from '@testing-library/user-event'
import { renderApp } from '../test/renderApp'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { FormulaValue } from '../data/formula'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const number = (x: number): FormulaValue => ({ type: 'numeric', values: [x], scalar: true })

// The pad's memory (each line, ans, the limit, copying and reading back what it saved) is held by
// calc_pad.rs's native tests.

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
  renderApp({ store, regional: MX })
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

  it('takes focus back when asked for again while open, and still closes', async () => {
    const { user } = await setup()
    const { input } = await openPad(user)
    const cell = screen.getByRole('grid', { name: 'Worksheet' }).querySelector<HTMLElement>('[data-row="1"][data-col="0"]')!
    for (let time = 0; time < 3; time++) {
      await user.click(cell)
      await user.keyboard('{Control>}k{/Control}')
      await waitFor(() => expect(document.activeElement).toBe(input))
    }
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('complementary', { name: 'Super calculator' })).toBeNull()
    await openPad(user)
  })

  it('closes straight after copying an answer, when the note would have gone', async () => {
    const { user } = await setup()
    const { pad, input } = await openPad(user)
    await user.type(input, '2+3{Enter}')
    await user.click(within(pad).getByRole('button', { name: 'Copy the answer to 2+3' }))
    await user.click(within(pad).getByRole('button', { name: 'Close the super calculator' }))
    expect(screen.queryByRole('complementary', { name: 'Super calculator' })).toBeNull()
    // The note's timer fires after the pad has gone.
    await new Promise((resolve) => setTimeout(resolve, 2200))
    expect((await openPad(user)).pad).toBeTruthy()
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
    expect(JSON.parse(localStorage.getItem('statlab.calculator')!).variables.k).toEqual(number(7))

    await user.keyboard('{Escape}')
    expect(screen.queryByRole('complementary', { name: 'Super calculator' })).toBeNull()
    expect(document.activeElement?.closest('[role="grid"]')).not.toBeNull()

    const again = await openPad(user)
    expect(answers(again.pad)).toEqual(['= 7'])
    await user.click(within(again.pad).getByRole('button', { name: 'Clear calculations and variables' }))
    expect(answers(again.pad)).toEqual([])
    expect(localStorage.getItem('statlab.calculator')).toBeNull()
  })
})
