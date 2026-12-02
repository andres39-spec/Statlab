import { act, render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it } from 'vitest'
import { I18nProvider } from '../i18n/I18nProvider'
import { LANG_STORAGE_KEY } from '../i18n/i18n'
import { App } from './App'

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
    await user.click(screen.getByRole('menuitem', { name: 'Stat' }))
    await user.click(screen.getByRole('menuitem', { name: 'Control Charts' }))
    await user.click(screen.getByRole('menuitem', { name: 'Variables charts for individuals' }))
    await user.click(screen.getByRole('menuitem', { name: /^I-MR chart/ }))

    const log = outputLog()
    expect(within(log).getByRole('heading', { level: 3 }).textContent).toBe(
      'Stat › Control Charts › Variables charts for individuals › I-MR chart',
    )
    expect(log.textContent).toContain('It is planned for phase P1.')

    await user.click(screen.getByRole('button', { name: 'Clear' }))
    expect(within(outputLog()).getByText(/Choose an analysis/)).toBeTruthy()
  })

  it('switches the whole interface to Spanish and remembers the choice', async () => {
    const { user } = setup()
    await user.click(screen.getByRole('menuitem', { name: 'Graph' }))
    await user.click(screen.getByRole('menuitem', { name: /^Histogram/ }))

    await user.selectOptions(screen.getByRole('combobox', { name: 'Language' }), 'es')

    expect(document.documentElement.lang).toBe('es')
    expect(localStorage.getItem(LANG_STORAGE_KEY)).toBe('es')
    expect(screen.getByRole('menuitem', { name: 'Estadísticas' })).toBeTruthy()
    expect(screen.getByRole('combobox', { name: 'Idioma' })).toBeTruthy()
    const log = screen.getByRole('log', { name: 'Resultados' })
    expect(within(log).getByRole('heading', { level: 3 }).textContent).toBe('Gráfica › Histograma')
    expect(log.textContent).toContain('Está prevista para la fase P1.')
  })
})

describe('App updates', () => {
  function fakeUpdates() {
    const listeners = new Set<() => void>()
    const updates = {
      available: false,
      applied: 0,
      subscribe(listener: () => void) {
        listeners.add(listener)
        return () => listeners.delete(listener)
      },
      apply() {
        updates.applied++
      },
      arrive() {
        updates.available = true
        listeners.forEach((listener) => listener())
      },
    }
    return updates
  }

  it('offers a downloaded new version in the status bar, and switches to it on request', async () => {
    const user = userEvent.setup()
    const updates = fakeUpdates()
    render(
      <I18nProvider>
        <App updates={updates} />
      </I18nProvider>,
    )
    expect(screen.queryByRole('button', { name: 'Reload' })).toBeNull()
    act(() => updates.arrive())
    expect(screen.getByText('A new version of StatLab is ready.', { exact: false }).getAttribute('role')).toBe('status')
    await user.click(screen.getByRole('button', { name: 'Reload' }))
    expect(updates.applied).toBe(1)
  })
})
