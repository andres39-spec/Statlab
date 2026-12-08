import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import { I18nProvider } from '../i18n/I18nProvider'
import { LANG_STORAGE_KEY } from '../i18n/i18n'
import { App } from './App'
import type { AppUpdate, UpdateStatus } from './serviceWorker'

function setup() {
  const user = userEvent.setup()
  render(
    <I18nProvider>
      <App />
    </I18nProvider>,
  )
  return { user }
}

const outputLog = () => screen.getByRole('log', { name: 'Output' })

describe('App', () => {
  it('shows the menu bar, an empty output pane and the worksheet', () => {
    setup()
    const menubar = screen.getByRole('menubar', { name: 'Main menu' })
    expect(within(menubar).getAllByRole('menuitem').map((el) => el.textContent)).toEqual(['File', 'Data', 'Calc', 'Stat', 'Graph', 'Help'])
    expect(within(outputLog()).getByText(/Choose an analysis/)).toBeTruthy()
    expect(screen.getByRole('grid', { name: 'Worksheet' })).toBeTruthy()
    expect(screen.getByRole('heading', { level: 1 }).textContent).toContain('StatLab')
  })

  it('logs a chosen command with its menu path and planned phase', async () => {
    const { user } = setup()
    await user.click(screen.getByRole('menuitem', { name: 'Graph' }))
    await user.click(screen.getByRole('menuitem', { name: /^Graph builder/ }))

    const log = outputLog()
    expect(within(log).getByRole('heading', { level: 3 }).textContent).toBe('Graph › Graph builder')
    expect(log.textContent).toContain('It is planned for phase P10.')
    const lesson = within(log).getByRole('link', { name: /\(opens in a new tab\)$/ })
    expect(lesson.getAttribute('href')).toMatch(/^\/learn\/[a-z0-9-]+\/$/)
    expect(log.textContent).toContain('Read about this tool:')

    await user.click(screen.getByRole('button', { name: 'Clear' }))
    expect(within(outputLog()).getByText(/Choose an analysis/)).toBeTruthy()
  })

  it('switches the whole interface to Spanish and remembers the choice', async () => {
    const { user } = setup()
    await user.click(screen.getByRole('menuitem', { name: 'Graph' }))
    await user.click(screen.getByRole('menuitem', { name: /^Graph builder/ }))

    await user.selectOptions(screen.getByRole('combobox', { name: 'Language' }), 'es')

    expect(document.documentElement.lang).toBe('es')
    expect(localStorage.getItem(LANG_STORAGE_KEY)).toBe('es')
    expect(screen.getByRole('menuitem', { name: 'Estadísticas' })).toBeTruthy()
    expect(screen.getByRole('combobox', { name: 'Idioma' })).toBeTruthy()
    const log = screen.getByRole('log', { name: 'Resultados' })
    expect(within(log).getByRole('heading', { level: 3 }).textContent).toBe('Gráfica › Generador de gráficas')
    expect(log.textContent).toContain('Está prevista para la fase P10.')
  })
})

describe('App updates', () => {
  function fakeUpdates(initial: UpdateStatus = 'idle') {
    const listeners = new Set<() => void>()
    const updates = {
      status: initial,
      applied: 0,
      checked: 0,
      subscribe(listener: () => void) {
        listeners.add(listener)
        return () => listeners.delete(listener)
      },
      check() {
        updates.checked++
      },
      apply() {
        updates.applied++
      },
      become(status: UpdateStatus) {
        updates.status = status
        listeners.forEach((listener) => listener())
      },
    }
    return updates
  }

  /** The Rust status bar draws a change a moment after it. */
  const drawn = () => act(() => new Promise((resolve) => setTimeout(resolve, 0)))

  function renderWith(updates: AppUpdate) {
    render(
      <I18nProvider>
        <App updates={updates} />
      </I18nProvider>,
    )
    return document.querySelector('.statusbar__update')!
  }

  it('offers a downloaded new version in the status bar, and switches to it on request', async () => {
    const user = userEvent.setup()
    const updates = fakeUpdates()
    const status = renderWith(updates)
    expect(screen.queryByRole('button', { name: 'Reload' })).toBeNull()
    act(() => updates.become('ready'))
    await drawn()
    expect(status.getAttribute('role')).toBe('status')
    expect(status.textContent).toContain('A new version of StatLab is ready.')
    expect(screen.queryByRole('button', { name: 'Check for updates' })).toBeNull()
    await user.click(screen.getByRole('button', { name: 'Reload' }))
    expect(updates.applied).toBe(1)
  })

  it('checks for updates on request and says how it went', async () => {
    const user = userEvent.setup()
    const updates = fakeUpdates()
    const status = renderWith(updates)
    const button = await screen.findByRole('button', { name: 'Check for updates' })
    expect(button.getAttribute('title')).toBe('Ask statlab.cc whether a newer version of StatLab is out')
    await user.click(button)
    expect(updates.checked).toBe(1)

    act(() => updates.become('checking'))
    await drawn()
    expect(status.textContent).toBe('Checking for updates…')
    expect(button.getAttribute('aria-disabled')).toBe('true')
    act(() => updates.become('downloading'))
    await drawn()
    expect(status.textContent).toBe('Downloading the new version…')
    act(() => updates.become('latest'))
    await drawn()
    expect(status.textContent).toBe('StatLab is up to date.')
    expect(button.getAttribute('aria-disabled')).toBe('false')
    act(() => updates.become('failed'))
    await drawn()
    expect(status.textContent).toBe('Couldn’t reach statlab.cc. Try again when you’re online.')
  })

  it('has nothing to check without a service worker', () => {
    const status = renderWith(fakeUpdates('off'))
    expect(screen.queryByRole('button', { name: 'Check for updates' })).toBeNull()
    expect(status.textContent).toBe('')
  })
})

describe('App learn articles', () => {
  it('opens the Learn articles in a new tab, in the interface language', async () => {
    const open = vi.spyOn(window, 'open').mockReturnValue(null)
    const { user } = setup()
    await user.click(screen.getByRole('menuitem', { name: 'Help' }))
    await user.click(screen.getByRole('menuitem', { name: 'Learn statistics (articles)' }))
    expect(open).toHaveBeenCalledWith('/learn/', '_blank', 'noopener')
    open.mockRestore()
  })
})

describe('App output across visits', () => {
  it('brings back the last visit’s output and saves new notes', async () => {
    const user = userEvent.setup()
    const saved: unknown[] = []
    const session = {
      load: async () => ({
        info: { title: '', description: '' },
        output: [{ id: 'e-1', createdAt: '2026-12-01T10:00:00.000Z', kind: 'note' as const, text: 'From yesterday' }],
        report: { toggled: [], paper: 'auto' as const },
      }),
      save: async (value: unknown) => {
        saved.push(value)
      },
    }
    render(
      <I18nProvider>
        <App store={{ load: async () => null, save: async () => {} }} session={session} />
      </I18nProvider>,
    )
    expect(await within(outputLog()).findByText('From yesterday')).toBeTruthy()
    await user.click(screen.getByRole('button', { name: 'Add note' }))
    await user.type(screen.getByRole('textbox', { name: 'Note text' }), 'And today{Control>}{Enter}{/Control}')
    await vi.waitFor(() => expect(saved.length).toBeGreaterThan(0))
    expect((saved.at(-1) as { output: { text: string }[] }).output.map((entry) => entry.text)).toEqual(['From yesterday', 'And today'])
  })
})
