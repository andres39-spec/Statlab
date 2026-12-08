import { act, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { I18nProvider } from '../i18n/I18nProvider'
import { useWorksheet } from './useWorksheet'
import { WorksheetPane } from './WorksheetPane'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const ES: Regional = { decimal: ',', dateOrder: 'dmy' }

// jsdom has no layout; give the grid a viewport so the virtualizer renders cells.
beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get: () => 900 })
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', { configurable: true, get: () => 400 })
})
afterAll(() => {
  Reflect.deleteProperty(HTMLElement.prototype, 'clientWidth')
  Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight')
})

function memoryStore(initial: Worksheet | null = null) {
  const saves: Worksheet[] = []
  const store: WorksheetStore = {
    load: async () => initial,
    save: async (worksheet) => {
      saves.push(worksheet)
    },
  }
  return { store, saves }
}

/** Owns the worksheet state, as App does. */
function Harness({ store, regional }: { store: WorksheetStore; regional: Regional }) {
  const sheet = useWorksheet(store)
  return <WorksheetPane sheet={sheet} regional={regional} />
}

function setup({ store = memoryStore().store, regional = MX } = {}) {
  const user = userEvent.setup()
  const view = render(
    <I18nProvider>
      <Harness store={store} regional={regional} />
      <button type="button">After</button>
    </I18nProvider>,
  )
  return { user, view }
}

const grid = () => screen.getByRole('grid', { name: 'Worksheet' })
const at = (row: number, col: number) => {
  const element = grid().querySelector<HTMLElement>(`[data-row="${row}"][data-col="${col}"]`)
  if (!element) throw new Error(`No rendered cell at row ${row}, column ${col}`)
  return element
}
const text = (row: number, col: number) => at(row, col).textContent
const activeCell = () => {
  const id = grid().getAttribute('aria-activedescendant')
  const element = id ? document.getElementById(id) : null
  return element ? [Number(element.dataset.row), Number(element.dataset.col)] : null
}
const status = () => screen.getByRole('status').textContent

/**
 * Fire a clipboard event at the focused element, as browsers do for Ctrl+C, X or V
 * (user-event only simulates copy when page text is selected).
 */
function clipboard(type: 'copy' | 'cut' | 'paste', text = '') {
  const data = new Map([['text/plain', text]])
  const event = new Event(type, { bubbles: true, cancelable: true })
  Object.defineProperty(event, 'clipboardData', {
    value: { setData: (format: string, value: string) => data.set(format, value), getData: (format: string) => data.get(format) ?? '' },
  })
  act(() => {
    ;(document.activeElement ?? document.body).dispatchEvent(event)
  })
  return { handled: event.defaultPrevented, text: data.get('text/plain') }
}

describe('WorksheetPane', () => {
  it('is one tab stop with the current cell announced through aria-activedescendant', async () => {
    const { user } = setup()
    await user.tab()
    expect(document.activeElement).toBe(grid())
    expect(activeCell()).toEqual([0, 0])
    expect(at(0, 0).getAttribute('role')).toBe('gridcell')
    expect(at(-1, 0).getAttribute('role')).toBe('columnheader')
    await user.tab()
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'After' }))
  })

  it('types values; Enter moves down and numbers are typed by the column', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('10.5{Enter}11{Enter}*{Enter}12{Enter}')
    expect([text(0, 0), text(1, 0), text(2, 0), text(3, 0)]).toEqual(['10.5', '11', '*', '12'])
    expect(at(0, 0).className).toContain('ws__cell--num')
    expect(at(2, 0).className).toContain('ws__cell--missing')
    expect(activeCell()).toEqual([4, 0])
    expect(text(-2, 0)).toBe('C1')
  })

  it('reads decimal commas in a locale that uses them', async () => {
    const { user } = setup({ regional: ES })
    await user.click(at(0, 0))
    await user.keyboard('1,5{Enter}')
    expect(text(0, 0)).toBe('1,5')
    expect(text(-2, 0)).toBe('C1')
  })

  it('turns a numeric column into text when text is typed, says so, and undoes', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('1{Enter}2{Enter}n/a{Enter}')
    expect(text(-2, 0)).toBe('C1-T')
    expect(status()).toContain('C1 now holds text')
    await user.keyboard('{Control>}z{/Control}')
    expect(text(-2, 0)).toBe('C1')
    expect(text(2, 0)).toBe('')
    await user.keyboard('{Control>}y{/Control}')
    expect(text(2, 0)).toBe('n/a')
  })

  it('moves right with Tab while typing, and leaves the grid with Tab otherwise', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('a{Tab}b{Enter}')
    expect([text(0, 0), text(0, 1)]).toEqual(['a', 'b'])
    expect(activeCell()).toEqual([1, 1])
    await user.tab()
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'After' }))
  })

  it('edits in place with F2; Escape cancels', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('5{Enter}{ArrowUp}{F2}')
    const editor = screen.getByRole('textbox')
    expect((editor as HTMLInputElement).value).toBe('5')
    await user.keyboard('0{Escape}')
    expect(text(0, 0)).toBe('5')
    expect(document.activeElement).toBe(grid())
  })

  it('commits with an arrow key when typing over a cell, but moves the caret after F2', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('7{ArrowRight}')
    expect(text(0, 0)).toBe('7')
    expect(activeCell()).toEqual([0, 1])
    await user.keyboard('{ArrowLeft}{F2}{ArrowLeft}1{Enter}')
    expect(text(0, 0)).toBe('17')
  })

  it('names columns in the name row and refuses a duplicate name', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('{ArrowUp}Diameter{Enter}')
    expect(text(-1, 0)).toBe('Diameter')
    expect(activeCell()).toEqual([0, 0])
    await user.keyboard('{ArrowRight}{ArrowUp}diameter{Enter}')
    expect(text(-1, 1)).toBe('')
    expect(status()).toBe('Another column is already named “diameter”.')
  })

  it('pastes a block from Excel, using its header row as column names', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.paste('Diameter\tLine\r\n10.02\tA\r\n10.05\tB\r\n')
    expect([text(-1, 0), text(-1, 1)]).toEqual(['Diameter', 'Line'])
    expect([text(-2, 0), text(-2, 1)]).toEqual(['C1', 'C2-T'])
    expect([text(0, 0), text(1, 0), text(1, 1)]).toEqual(['10.02', '10.05', 'B'])
  })

  it('reads a pasted block in its own decimal convention', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    // From a Spanish-language Excel: 2,5 can only be a decimal comma, so 1,234 is 1.234, not 1234.
    await user.paste('1,234\r\n2,5')
    expect([text(0, 0), text(1, 0)]).toEqual(['1.234', '2.5'])
  })

  it('fills a selection with a single pasted value', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('{Shift>}{ArrowDown}{ArrowRight}{/Shift}')
    await user.paste('3')
    expect([text(0, 0), text(0, 1), text(1, 0), text(1, 1)]).toEqual(['3', '3', '3', '3'])
  })

  it('selects a range with Shift and copies it as tab-separated text, missing as blank', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.paste('1\t2\r\n*\t4')
    await user.keyboard('{Shift>}{ArrowDown}{ArrowRight}{/Shift}')
    expect(at(1, 1).getAttribute('aria-selected')).toBe('true')
    expect(at(2, 0).getAttribute('aria-selected')).toBe('false')
    expect(clipboard('copy')).toEqual({ handled: true, text: '1\t2\r\n\t4' })
  })

  it('clears the selection with Delete, and cut empties what it copies', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.paste('1\r\n2\r\n3')
    await user.keyboard('{Shift>}{ArrowDown}{/Shift}{Delete}')
    expect([text(0, 0), text(1, 0), text(2, 0)]).toEqual(['*', '*', '3'])
    expect(activeCell()).toEqual([1, 0]) // The moving end of the selection is the active cell.
    await user.keyboard('{ArrowDown}')
    expect(clipboard('cut').text).toBe('3')
    expect(text(2, 0)).toBe('')
  })

  it('handles the clipboard only while the grid has focus', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    expect(clipboard('copy').handled).toBe(true)
    const before = new Event('beforepaste', { cancelable: true, bubbles: true })
    grid().dispatchEvent(before)
    expect(before.defaultPrevented).toBe(true) // Lets Safari paste into a non-editable element.
    await user.click(screen.getByRole('button', { name: 'After' }))
    expect(clipboard('copy').handled).toBe(false)
    expect(clipboard('paste', '9').handled).toBe(false)
    expect(text(0, 0)).toBe('')
  })

  it('selects a whole column from its label and a range by dragging', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.paste('1\r\n2\r\n3')
    await user.click(at(-2, 0))
    expect([0, 1, 2].map((row) => at(row, 0).getAttribute('aria-selected'))).toEqual(['true', 'true', 'true'])
    await user.pointer([{ keys: '[MouseLeft>]', target: at(0, 1) }, { target: at(2, 2) }, { keys: '[/MouseLeft]' }])
    expect(at(1, 2).getAttribute('aria-selected')).toBe('true')
    expect(at(0, 0).getAttribute('aria-selected')).toBe('false')
  })

  it('restores the saved worksheet and autosaves changes', async () => {
    const saved: Worksheet = { columns: [{ name: 'Width', type: 'numeric', values: [4.2] }] }
    const { store, saves } = memoryStore(saved)
    const { user } = setup({ store })
    await waitFor(() => expect(text(0, 0)).toBe('4.2'))
    expect(text(-1, 0)).toBe('Width')
    expect(saves).toHaveLength(0) // Loading alone does not write anything back.
    await user.click(at(1, 0))
    await user.keyboard('4.4{Enter}')
    await waitFor(() => expect(saves.at(-1)?.columns[0].values).toEqual([4.2, 4.4]))
  })

  // ---- The Rust grid (R9): what v1's tests above did not cover ----

  it('types with AltGr (Ctrl+Alt), as a Spanish keyboard on Windows types @', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('{Control>}{Alt>}{AltGraph>}@{/AltGraph}{/Alt}{/Control}x{Enter}')
    expect(text(0, 0)).toBe('@x')
  })

  it('does not type on Ctrl+Alt without AltGr', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('{Control>}{Alt>}z{/Alt}{/Control}')
    expect(screen.queryByRole('textbox')).toBeNull()
    expect(text(0, 0)).toBe('')
  })

  it('lets an input method finish composing before Enter commits', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('a')
    const editor = screen.getByRole('textbox')
    const composing = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true, isComposing: true })
    act(() => {
      editor.dispatchEvent(composing)
    })
    expect(composing.defaultPrevented).toBe(false)
    expect(screen.getByRole('textbox')).toBe(editor)
    await user.keyboard('{Enter}')
    expect(text(0, 0)).toBe('a')
  })

  it('draws only the rows and columns in view of a large worksheet', async () => {
    const values = Array.from({ length: 100_000 }, (_, index) => index)
    const saved: Worksheet = { columns: Array.from({ length: 30 }, (_, index) => ({ name: `X${index}`, type: 'numeric', values })) }
    const { user } = setup({ store: memoryStore(saved).store })
    await waitFor(() => expect(text(0, 0)).toBe('0'))
    expect(grid().getAttribute('aria-rowcount')).toBe('100102')
    expect(grid().getAttribute('aria-colcount')).toBe('41')
    // 400 pixels tall and 900 wide: 15 rows and 9 columns in view, with 8 rows and 3 columns more.
    expect(grid().querySelectorAll('[role="gridcell"]')).toHaveLength(23 * 12)
    await user.click(at(0, 0))
    await user.keyboard('{Control>}{ArrowDown}{/Control}')
    expect(activeCell()).toEqual([99_999, 0])
    expect(text(99_999, 0)).toBe('99999')
    expect(grid().querySelector('[data-row="0"][data-col="0"]')).toBeNull()
  })

  it('shows numbers again in the conventions chosen', async () => {
    const saved: Worksheet = { columns: [{ name: 'Width', type: 'numeric', values: [4.25] }] }
    const { view } = setup({ store: memoryStore(saved).store })
    await waitFor(() => expect(text(0, 0)).toBe('4.25'))
    view.rerender(
      <I18nProvider>
        <Harness store={memoryStore(saved).store} regional={ES} />
        <button type="button">After</button>
      </I18nProvider>,
    )
    expect(text(0, 0)).toBe('4,25')
  })

  it('pages, jumps to the ends and extends a selection by page from the keyboard', async () => {
    const values = Array.from({ length: 100 }, (_, index) => index)
    const saved: Worksheet = { columns: ['A', 'B', 'C'].map((name) => ({ name, type: 'numeric', values })) }
    const { user } = setup({ store: memoryStore(saved).store })
    await waitFor(() => expect(text(0, 0)).toBe('0'))
    await user.click(at(5, 1))
    // 400 pixels tall: 16 rows of 24 pixels, less 3, make a page.
    await user.keyboard('{PageDown}')
    expect(activeCell()).toEqual([18, 1])
    await user.keyboard('{PageUp}')
    expect(activeCell()).toEqual([5, 1])
    await user.keyboard('{End}')
    expect(activeCell()).toEqual([5, 2])
    await user.keyboard('{Home}')
    expect(activeCell()).toEqual([5, 0])
    await user.keyboard('{Control>}{End}{/Control}')
    expect(activeCell()).toEqual([99, 2])
    await user.keyboard('{Control>}{Home}{/Control}')
    expect(activeCell()).toEqual([0, 0])
    await user.keyboard('{Shift>}{PageDown}{/Shift}')
    expect(activeCell()).toEqual([13, 0])
    expect([at(13, 0), at(14, 0)].map((cell) => cell.getAttribute('aria-selected'))).toEqual(['true', 'false'])
  })

  it('selects rows from their numbers, extends with Shift, and collapses with Escape', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.paste('1\t2\r\n3\t4\r\n5\t6\r\n7\t8')
    await user.click(at(1, -1))
    expect([at(1, 0), at(1, 1), at(0, 0)].map((cell) => cell.getAttribute('aria-selected'))).toEqual(['true', 'true', 'false'])
    await user.keyboard('{Shift>}')
    await user.click(at(2, -1))
    await user.keyboard('{/Shift}')
    expect([1, 2].map((row) => at(row, 1).getAttribute('aria-selected'))).toEqual(['true', 'true'])
    expect(at(3, 0).getAttribute('aria-selected')).toBe('false')
    await user.keyboard('{Escape}')
    expect(grid().querySelectorAll('[role="gridcell"][aria-selected="true"]')).toHaveLength(1)
  })

  it('edits a cell on a double click, and keeps what was typed on a double click inside the editor', async () => {
    const { user } = setup()
    await user.click(at(0, 0))
    await user.keyboard('abc{Enter}')
    await user.dblClick(at(0, 0))
    const editor = screen.getByRole<HTMLInputElement>('textbox')
    expect(editor.value).toBe('abc')
    await user.keyboard(' def')
    await user.dblClick(editor)
    expect(screen.getByRole<HTMLInputElement>('textbox').value).toBe('abc def')
    await user.keyboard('{Enter}')
    expect(text(0, 0)).toBe('abc def')
  })

  it('keeps an open editor and its text when the conventions change', async () => {
    const { user, view } = setup()
    await user.click(at(0, 0))
    await user.keyboard('1,5')
    view.rerender(
      <I18nProvider>
        <Harness store={memoryStore().store} regional={ES} />
        <button type="button">After</button>
      </I18nProvider>,
    )
    const editor = screen.getByRole<HTMLInputElement>('textbox')
    expect(editor.value).toBe('1,5')
    expect(document.activeElement).toBe(editor)
    await user.keyboard('{Enter}')
    expect(text(0, 0)).toBe('1,5')
  })

  it('pastes quoted cells, ragged rows and unpaired surrogates as written', async () => {
    const { store, saves } = memoryStore()
    const { user } = setup({ store })
    await user.click(at(0, 0))
    clipboard('paste', '"a\tb"\t"say ""hi"""\r\nx\r\ny\ud800z\t1')
    // A first row of text names the columns, as in v1; the short row is filled with a blank.
    expect([text(-1, 0), text(-1, 1)]).toEqual(['a\tb', 'say "hi"'])
    expect([text(0, 0), text(0, 1), text(1, 0), text(1, 1)]).toEqual(['x', '*', 'y\ufffdz', '1'])
    // The page keeps the unpaired surrogate the clipboard gave, as v1 did.
    await waitFor(() => expect(saves.at(-1)?.columns[0]).toMatchObject({ name: 'a\tb', values: ['x', 'y\ud800z'] }))
    await user.keyboard('{Shift>}{ArrowUp}{ArrowRight}{/Shift}')
    expect(clipboard('copy').text).toBe('"a\tb"\t"say ""hi"""\r\nx\t')
  })

  it('stops observing its size and the pointer once it leaves the page', async () => {
    const disconnect = vi.fn()
    vi.stubGlobal(
      'ResizeObserver',
      class {
        observe() {}
        unobserve() {}
        disconnect = disconnect
      },
    )
    const removed = vi.spyOn(window, 'removeEventListener')
    try {
      const { view } = setup()
      await act(async () => {}) // Leptos starts observing on the next tick.
      view.unmount()
      expect(disconnect).toHaveBeenCalled()
      expect(removed.mock.calls.some(([type]) => type === 'pointerup')).toBe(true)
    } finally {
      removed.mockRestore()
      vi.unstubAllGlobals()
    }
  })

  it('stops listening for the clipboard once it leaves the page', async () => {
    const { user, view } = setup()
    await user.click(at(0, 0))
    view.unmount()
    expect(document.querySelector('[role="grid"]')).toBeNull()
    expect(clipboard('copy').handled).toBe(false)
    expect(clipboard('paste', '9').handled).toBe(false)
  })
})

