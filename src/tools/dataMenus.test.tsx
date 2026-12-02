import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { App } from '../app/App'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { I18nProvider } from '../i18n/I18nProvider'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }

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
  await waitFor(() => expect(text(0, 0)).toBe('10.2'))
  return { user }
}

const grid = () => screen.getByRole('grid', { name: 'Worksheet' })
const at = (row: number, col: number) => {
  const element = grid().querySelector<HTMLElement>(`[data-row="${row}"][data-col="${col}"]`)
  if (!element) throw new Error(`No rendered cell at row ${row}, column ${col}`)
  return element
}
const text = (row: number, col: number) => at(row, col).textContent
const columnText = (col: number, rows = 3) => Array.from({ length: rows }, (_, row) => text(row, col))
const lastLogEntry = () => {
  const entries = within(screen.getByRole('log', { name: 'Output' })).getAllByRole('article')
  return entries[entries.length - 1].textContent
}

async function choose(user: ReturnType<typeof userEvent.setup>, ...path: string[]) {
  for (const name of path) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
}

describe('Data and Calc menus', () => {
  it('runs the calculator from the menu as one undo step, and logs it', async () => {
    const { user } = await setup()
    await choose(user, 'Calc', 'Calculator')
    const dialog = await screen.findByRole('dialog', { name: 'Calculator' })
    await user.type(within(dialog).getByRole('textbox', { name: 'Formula' }), "'Diameter' - 10")
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))

    expect(screen.queryByRole('dialog')).toBeNull()
    expect(columnText(2)).toEqual(['0.2', '-0.2', '0.1'])
    expect(lastLogEntry()).toBe("CalculatorStored 'Diameter' - 10 in C3.")

    await user.keyboard('{Control>}z{/Control}')
    expect(columnText(2)).toEqual(['', '', ''])
  })

  it('inserts and deletes the selected rows and columns', async () => {
    const { user } = await setup()
    await user.click(at(1, 0))
    await user.keyboard('{Shift>}{ArrowDown}{/Shift}')
    await choose(user, 'Data', 'Insert rows')
    expect(columnText(0, 5)).toEqual(['10.2', '*', '*', '9.8', '10.1'])
    expect(lastLogEntry()).toContain('Inserted 2 empty rows before row 2.')

    await choose(user, 'Data', 'Delete rows')
    expect(columnText(0)).toEqual(['10.2', '9.8', '10.1'])

    await user.click(at(0, 0))
    await choose(user, 'Data', 'Delete columns')
    expect(columnText(0)).toEqual(['A', 'B', 'A'])
    expect(lastLogEntry()).toContain('Deleted column C1.')

    await choose(user, 'Data', 'Insert columns')
    expect(columnText(1)).toEqual(['A', 'B', 'A'])
  })

  it('starts a dialog from the selected column', async () => {
    const { user } = await setup()
    await user.click(at(0, 1))
    await choose(user, 'Data', 'Sort')
    const dialog = await screen.findByRole('dialog', { name: 'Sort' })
    expect(within(dialog).getByRole('combobox', { name: 'Sort by' })).toHaveProperty('value', '1')
    await user.click(within(dialog).getByRole('button', { name: 'OK' }))
    expect(columnText(1)).toEqual(['A', 'A', 'B'])
    expect(columnText(0)).toEqual(['10.2', '10.1', '9.8'])
  })
})
