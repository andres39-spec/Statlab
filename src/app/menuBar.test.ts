// The menu bar, the Rust shell's (crates/statlab-web/src/ui/menubar.rs), on the app's own menus:
// the WAI-ARIA menubar pattern with the keyboard and the mouse, as v1's React menu bar behaved.
import { fireEvent, screen } from '@testing-library/dom'
import userEvent from '@testing-library/user-event'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { Shell, type Mounted } from './rust/statlab_interface'

let mounted: Mounted | null = null
let shell: Shell | null = null

afterEach(() => {
  mounted?.unmount()
  mounted = null
  shell?.free()
  shell = null
  document.body.replaceChildren()
})

function setup() {
  const onCommand = vi.fn<(id: string) => void>()
  const user = userEvent.setup()
  const host = document.createElement('div')
  const elsewhere = document.createElement('button')
  elsewhere.type = 'button'
  elsewhere.textContent = 'Elsewhere'
  document.body.append(host, elsewhere)
  shell = new Shell()
  mounted = shell.mountAppBar(host, onCommand)
  return { user, onCommand }
}

const item = (name: string | RegExp) => screen.getByRole('menuitem', { name })
const focused = () => document.activeElement
/** The Rust menu bar draws a change a moment after it. */
const drawn = () => new Promise((resolve) => setTimeout(resolve, 0))

describe('MenuBar', () => {
  it('keeps working once the shell that mounted it is freed', async () => {
    const { user } = setup()
    shell?.free()
    shell = null
    await user.click(item('File'))
    await drawn()
    expect(item('File').getAttribute('aria-expanded')).toBe('true')
    expect(screen.getByRole('menu', { name: 'File' })).toBeTruthy()
  })

  it('is a single tab stop, on the first menu', async () => {
    const { user } = setup()
    expect(screen.getByRole('menubar', { name: 'Main menu' })).toBeTruthy()
    expect(item('File').tabIndex).toBe(0)
    expect(item('Data').tabIndex).toBe(-1)
    await user.tab()
    expect(focused()).toBe(item('File'))
    await user.tab()
    expect(focused()).toBe(screen.getByRole('combobox', { name: 'Language' }))
    await user.tab()
    expect(focused()).toBe(screen.getByRole('button', { name: 'Elsewhere' }))
  })

  it('moves between closed menus with the arrow keys and wraps', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowRight}')
    expect(focused()).toBe(item('Data'))
    expect(item('Data').tabIndex).toBe(0)
    expect(screen.queryByRole('menu')).toBeNull()
    await user.keyboard('{ArrowLeft}{ArrowLeft}')
    expect(focused()).toBe(item('Help'))
    await user.keyboard('{Home}')
    expect(focused()).toBe(item('File'))
    await user.keyboard('{End}')
    expect(focused()).toBe(item('Help'))
  })

  it('opens a menu with ArrowDown and skips separators', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    expect(item('File').getAttribute('aria-expanded')).toBe('true')
    expect(screen.getByRole('menu', { name: 'File' })).toBeTruthy()
    expect(focused()).toBe(item('New project'))
    await user.keyboard('{ArrowDown}')
    expect(focused()).toBe(item(/^Open project/))
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(focused()).toBe(item('Export data'))
    await user.keyboard('{Home}')
    expect(focused()).toBe(item('New project'))
    await user.keyboard('{End}')
    expect(focused()).toBe(item('Export data'))
  })

  it('opens with Enter, and ArrowUp opens on the last item', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{Enter}')
    expect(focused()).toBe(item('New project'))
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('menu')).toBeNull()
    expect(focused()).toBe(item('File'))
    await user.keyboard('{ArrowUp}')
    expect(focused()).toBe(item('Export data'))
  })

  it('opens a submenu with ArrowRight and closes it with ArrowLeft or Escape', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowUp}{ArrowRight}')
    expect(item('Export data').getAttribute('aria-expanded')).toBe('true')
    expect(focused()).toBe(item(/^CSV file/))
    await user.keyboard('{ArrowLeft}')
    expect(screen.queryByRole('menu', { name: 'Export data' })).toBeNull()
    expect(focused()).toBe(item('Export data'))
    await user.keyboard('{Enter}')
    expect(focused()).toBe(item(/^CSV file/))
    await user.keyboard('{Escape}')
    expect(focused()).toBe(item('Export data'))
    expect(screen.getByRole('menu', { name: 'File' })).toBeTruthy()
  })

  it('moves to the next or previous menu from inside a menu', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}{ArrowRight}')
    expect(focused()).toBe(item(/^Sort/))
    expect(screen.queryByRole('menu', { name: 'File' })).toBeNull()
    await user.keyboard('{ArrowLeft}')
    expect(focused()).toBe(item('New project'))
  })

  it('chooses a command with Enter, reports its id and returns focus to the menu bar', async () => {
    const { user, onCommand } = setup()
    await user.tab()
    await user.keyboard('{ArrowUp}{ArrowRight}{ArrowDown}{Enter}')
    expect(onCommand).toHaveBeenCalledExactlyOnceWith('file.export.xlsx')
    await drawn()
    expect(screen.queryByRole('menu')).toBeNull()
    expect(focused()).toBe(item('File'))
  })

  it('jumps to an item by its first letter', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}r')
    expect(focused()).toBe(item(/^Report/))
    await user.keyboard('r')
    expect(focused()).toBe(item(/^Run recipe/))
    await user.keyboard('e')
    expect(focused()).toBe(item('Export data'))
    await user.keyboard('{Escape}h')
    expect(focused()).toBe(item('Help'))
  })

  it('closes when Tab moves focus out', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    await user.tab()
    await drawn()
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('works with the mouse: click to open, hover to switch menus, click a command', async () => {
    const { user, onCommand } = setup()
    await user.click(item('File'))
    expect(screen.getByRole('menu', { name: 'File' })).toBeTruthy()
    await user.hover(item('Data'))
    expect(screen.getByRole('menu', { name: 'Data' })).toBeTruthy()
    expect(screen.queryByRole('menu', { name: 'File' })).toBeNull()
    await user.click(item(/^Sort/))
    expect(onCommand).toHaveBeenCalledExactlyOnceWith('data.sort')
    await drawn()
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('opens a submenu after resting on it, and closes everything on an outside click', async () => {
    const { user } = setup()
    await user.click(item('File'))
    await user.hover(item('Export data'))
    expect(await screen.findByRole('menu', { name: 'Export data' })).toBeTruthy()
    await user.click(screen.getByRole('button', { name: 'Elsewhere' }))
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('ignores a menu opening under a resting pointer, so keyboard focus stays put', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    // Browsers fire enter/over events, without movement, when an element appears under the pointer.
    fireEvent.pointerOver(item('Export data'), { pointerType: 'mouse' })
    fireEvent.pointerEnter(item('Export data'), { pointerType: 'mouse' })
    await drawn()
    expect(focused()).toBe(item('New project'))
  })

  it('keeps a submenu open when the pointer crosses a sibling on the way into it', async () => {
    const { user } = setup()
    await user.click(item('File'))
    await user.hover(item('Export data'))
    await screen.findByRole('menu', { name: 'Export data' })
    await user.hover(item(/^Import data/))
    await user.hover(item(/^CSV file/))
    await new Promise((resolve) => setTimeout(resolve, 300))
    expect(screen.getByRole('menu', { name: 'Export data' })).toBeTruthy()
    expect(focused()).toBe(item(/^CSV file/))
  })

  it('clicking an open menu closes it', async () => {
    const { user } = setup()
    await user.click(item('File'))
    await user.click(item('File'))
    expect(screen.queryByRole('menu')).toBeNull()
    expect(item('File').getAttribute('aria-expanded')).toBe('false')
  })

  it('clicking an open submenu closes it, and resting on it does not reopen it until the pointer moves on', async () => {
    const { user } = setup()
    await user.click(item('File'))
    await user.click(item('Export data'))
    expect(item('Export data').getAttribute('aria-expanded')).toBe('true')
    await user.click(item('Export data'))
    expect(item('Export data').getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('menuitem', { name: /^CSV file/ })).toBeNull()
    expect(item('File').getAttribute('aria-expanded')).toBe('true')
    await user.pointer({ target: item('Export data'), coords: { x: 5, y: 5 } })
    await new Promise((resolve) => setTimeout(resolve, 250))
    expect(item('Export data').getAttribute('aria-expanded')).toBe('false')
    await user.click(item('Export data'))
    expect(item('Export data').getAttribute('aria-expanded')).toBe('true')
  })

  it('shows the shortcut of a working command, and no phase', async () => {
    const { user, onCommand } = setup()
    await user.click(item('File'))
    const save = item('Save project')
    expect(save.getAttribute('aria-keyshortcuts')).toBe('Control+S')
    expect(save.textContent).toBe('Save projectCtrl+S')
    expect(item(/^Save project as/).getAttribute('aria-keyshortcuts')).toBe('Control+Shift+S')
    expect(item(/^Save project as/).textContent).toBe('Save project as…Ctrl+Shift+S')
    await user.click(save)
    expect(onCommand).toHaveBeenCalledExactlyOnceWith('file.save')
  })

  it('tells screen readers which phase brings each unbuilt command', async () => {
    const { user, onCommand } = setup()
    await user.click(item('Graph'))
    await user.click(item('Graph builder, coming in phase P10'))
    expect(onCommand).toHaveBeenCalledExactlyOnceWith('graph.builder')
    await user.click(item('Stat'))
    await user.click(item('Predictive Analytics'))
    expect(item('Decision tree, coming in a later release')).toBeTruthy()
  })

  it('speaks the chosen language, menus and phases included', async () => {
    const { user } = setup()
    await user.selectOptions(screen.getByRole('combobox', { name: 'Language' }), 'es')
    expect(screen.getByRole('menubar', { name: 'Menú principal' })).toBeTruthy()
    await user.click(item('Gráfica'))
    expect(item('Generador de gráficas, llega en la fase P10')).toBeTruthy()
    await user.hover(item('Estadísticas'))
    await user.click(item('Análisis predictivo'))
    expect(item('Árbol de decisión, llega en una versión posterior')).toBeTruthy()
    // Into the submenu, down past "Árbol", and back to it by typing "a".
    await user.keyboard('{ArrowRight}{ArrowDown}a')
    expect(focused()).toBe(item('Árbol de decisión, llega en una versión posterior'))
  })
})
