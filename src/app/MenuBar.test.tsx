import { fireEvent, render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import { I18nProvider } from '../i18n/I18nProvider'
import { MenuBar, type MenuBarProps } from './MenuBar'
import { command, leaf, SEP, submenu, type Submenu } from './menus'

const FIXTURE: Submenu[] = [
  submenu('stat', 'Stat', 'Estadísticas', [
    leaf('alpha', 'Alpha', 'Alfa', 'P11'),
    SEP,
    submenu('group', 'Group', 'Grupo', [leaf('beta', 'Beta', 'Beta', 'P2'), leaf('gamma', 'Gamma', 'Gamma', 'P3')]),
    leaf('delta', 'Delta', 'Delta', 'Later'),
  ]),
  submenu('graph', 'Graph', 'Gráfica', [
    leaf('histogram', 'Histogram', 'Histograma', 'P11'),
    command('save', 'Save', 'Guardar', { key: 's' }),
  ]),
]

function setup(props: Partial<MenuBarProps> = {}) {
  const onSelect = vi.fn<MenuBarProps['onSelect']>()
  const user = userEvent.setup()
  render(
    <I18nProvider>
      <MenuBar menus={FIXTURE} label="Main menu" onSelect={onSelect} {...props} />
      <button type="button">Elsewhere</button>
    </I18nProvider>,
  )
  return { user, onSelect }
}

const item = (name: string | RegExp) => screen.getByRole('menuitem', { name })
const focused = () => document.activeElement

describe('MenuBar', () => {
  it('is a single tab stop, on the first menu', async () => {
    const { user } = setup()
    expect(screen.getByRole('menubar', { name: 'Main menu' })).toBeTruthy()
    expect(item('Stat').tabIndex).toBe(0)
    expect(item('Graph').tabIndex).toBe(-1)
    await user.tab()
    expect(focused()).toBe(item('Stat'))
    await user.tab()
    expect(focused()).toBe(screen.getByRole('button', { name: 'Elsewhere' }))
  })

  it('moves between closed menus with the arrow keys and wraps', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowRight}')
    expect(focused()).toBe(item('Graph'))
    expect(item('Graph').tabIndex).toBe(0)
    expect(screen.queryByRole('menu')).toBeNull()
    await user.keyboard('{ArrowRight}')
    expect(focused()).toBe(item('Stat'))
    await user.keyboard('{ArrowLeft}')
    expect(focused()).toBe(item('Graph'))
  })

  it('opens a menu with ArrowDown and skips separators', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    expect(item('Stat').getAttribute('aria-expanded')).toBe('true')
    expect(screen.getByRole('menu', { name: 'Stat' })).toBeTruthy()
    expect(focused()).toBe(item(/^Alpha/))
    await user.keyboard('{ArrowDown}')
    expect(focused()).toBe(item('Group'))
    await user.keyboard('{ArrowUp}{ArrowUp}')
    expect(focused()).toBe(item(/^Delta/))
  })

  it('opens with Enter, and ArrowUp opens on the last item', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{Enter}')
    expect(focused()).toBe(item(/^Alpha/))
    await user.keyboard('{Escape}')
    expect(screen.queryByRole('menu')).toBeNull()
    expect(focused()).toBe(item('Stat'))
    await user.keyboard('{ArrowUp}')
    expect(focused()).toBe(item(/^Delta/))
  })

  it('opens a submenu with ArrowRight and closes it with ArrowLeft or Escape', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}{ArrowDown}{ArrowRight}')
    expect(item('Group').getAttribute('aria-expanded')).toBe('true')
    expect(focused()).toBe(item(/^Beta/))
    await user.keyboard('{ArrowLeft}')
    expect(screen.queryByRole('menu', { name: 'Group' })).toBeNull()
    expect(focused()).toBe(item('Group'))
    await user.keyboard('{Enter}')
    expect(focused()).toBe(item(/^Beta/))
    await user.keyboard('{Escape}')
    expect(focused()).toBe(item('Group'))
    expect(screen.getByRole('menu', { name: 'Stat' })).toBeTruthy()
  })

  it('moves to the next or previous menu from inside a menu', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}{ArrowRight}')
    expect(focused()).toBe(item(/^Histogram/))
    expect(screen.queryByRole('menu', { name: 'Stat' })).toBeNull()
    await user.keyboard('{ArrowLeft}')
    expect(focused()).toBe(item(/^Alpha/))
  })

  it('chooses a command with Enter, reports its menu trail and returns focus to the menu bar', async () => {
    const { user, onSelect } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}{ArrowDown}{ArrowRight}{ArrowDown}{Enter}')
    expect(onSelect).toHaveBeenCalledOnce()
    const [chosen, trail] = onSelect.mock.calls[0]
    expect(chosen.id).toBe('gamma')
    expect(trail.map((node) => node.id)).toEqual(['stat', 'group', 'gamma'])
    expect(screen.queryByRole('menu')).toBeNull()
    expect(focused()).toBe(item('Stat'))
  })

  it('jumps to an item by its first letter', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}d')
    expect(focused()).toBe(item(/^Delta/))
    await user.keyboard('g')
    expect(focused()).toBe(item('Group'))
  })

  it('closes when Tab moves focus out', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    await user.tab()
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('works with the mouse: click to open, hover to switch menus, click a command', async () => {
    const { user, onSelect } = setup()
    await user.click(item('Stat'))
    expect(screen.getByRole('menu', { name: 'Stat' })).toBeTruthy()
    await user.hover(item('Graph'))
    expect(screen.getByRole('menu', { name: 'Graph' })).toBeTruthy()
    expect(screen.queryByRole('menu', { name: 'Stat' })).toBeNull()
    await user.click(item(/^Histogram/))
    expect(onSelect).toHaveBeenCalledOnce()
    expect(onSelect.mock.calls[0][0].id).toBe('histogram')
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('opens a submenu after resting on it, and closes everything on an outside click', async () => {
    const { user } = setup()
    await user.click(item('Stat'))
    await user.hover(item('Group'))
    expect(await screen.findByRole('menu', { name: 'Group' })).toBeTruthy()
    await user.click(screen.getByRole('button', { name: 'Elsewhere' }))
    expect(screen.queryByRole('menu')).toBeNull()
  })

  it('ignores a menu opening under a resting pointer, so keyboard focus stays put', async () => {
    const { user } = setup()
    await user.tab()
    await user.keyboard('{ArrowDown}')
    // Browsers fire enter/over events, without movement, when an element appears under the pointer.
    fireEvent.pointerOver(item('Group'), { pointerType: 'mouse' })
    fireEvent.pointerEnter(item('Group'), { pointerType: 'mouse' })
    expect(focused()).toBe(item(/^Alpha/))
  })

  it('keeps a submenu open when the pointer crosses a sibling on the way into it', async () => {
    const { user } = setup()
    await user.click(item('Stat'))
    await user.hover(item('Group'))
    await screen.findByRole('menu', { name: 'Group' })
    await user.hover(item(/^Delta/))
    await user.hover(item(/^Beta/))
    await new Promise((resolve) => setTimeout(resolve, 300))
    expect(screen.getByRole('menu', { name: 'Group' })).toBeTruthy()
    expect(focused()).toBe(item(/^Beta/))
  })

  it('clicking an open menu closes it', async () => {
    const { user } = setup()
    await user.click(item('Stat'))
    await user.click(item('Stat'))
    expect(screen.queryByRole('menu')).toBeNull()
    expect(item('Stat').getAttribute('aria-expanded')).toBe('false')
  })

  it('clicking an open submenu closes it, and resting on it does not reopen it until the pointer moves on', async () => {
    const { user } = setup()
    await user.click(item('Stat'))
    await user.click(item('Group'))
    expect(item('Group').getAttribute('aria-expanded')).toBe('true')
    await user.click(item('Group'))
    expect(item('Group').getAttribute('aria-expanded')).toBe('false')
    expect(screen.queryByRole('menuitem', { name: /^Beta/ })).toBeNull()
    expect(item('Stat').getAttribute('aria-expanded')).toBe('true')
    await user.pointer({ target: item('Group'), coords: { x: 5, y: 5 } })
    await new Promise((resolve) => setTimeout(resolve, 250))
    expect(item('Group').getAttribute('aria-expanded')).toBe('false')
    await user.click(item('Group'))
    expect(item('Group').getAttribute('aria-expanded')).toBe('true')
  })

  it('shows the shortcut of a working command, and no phase', async () => {
    const { user, onSelect } = setup()
    await user.click(item('Graph'))
    const save = item('Save')
    expect(save.getAttribute('aria-keyshortcuts')).toBe('Control+S')
    expect(save.textContent).toBe('SaveCtrl+S')
    await user.click(save)
    expect(onSelect.mock.calls[0][0].id).toBe('save')
  })

  it('tells screen readers which phase brings each unbuilt command', async () => {
    const { user } = setup()
    await user.click(item('Stat'))
    expect(item('Alpha, coming in phase P11')).toBeTruthy()
    expect(item('Delta, coming in a later release')).toBeTruthy()
  })
})
