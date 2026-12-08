import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, expect, it, vi } from 'vitest'
import { App } from '../app/App'
import type { WorksheetStore } from '../data/storage'
import { I18nProvider } from '../i18n/I18nProvider'

const noStore: WorksheetStore = { load: async () => null, save: async () => {} }

function setup() {
  const user = userEvent.setup()
  render(
    <I18nProvider>
      <App store={noStore} regional={{ decimal: '.', dateOrder: 'dmy' }} />
    </I18nProvider>,
  )
  return { user }
}

const openHelp = async (user: ReturnType<typeof userEvent.setup>, item: string) => {
  await user.click(screen.getByRole('menuitem', { name: 'Help' }))
  await user.click(screen.getByRole('menuitem', { name: item }))
  return screen.findByRole('dialog', { name: /How to use StatLab|Cómo usar StatLab/ })
}

describe('Help', () => {
  it('opens the guide with a table of contents and the full text', async () => {
    const { user } = setup()
    const dialog = await openHelp(user, 'How to use StatLab')
    const toc = within(dialog).getByRole('navigation', { name: 'Contents' })
    const entries = within(toc).getAllByRole('link').map((link) => link.textContent)
    expect(entries).toContain('The worksheet')
    expect(entries).toContain('Keyboard shortcuts')
    expect(within(dialog).getByRole('heading', { level: 2, name: 'Importing data' })).toBeTruthy()
    expect(within(dialog).getByRole('heading', { level: 3, name: 'The import dialog' })).toBeTruthy()
  })

  it('moves focus to a section chosen in the table of contents', async () => {
    const { user } = setup()
    const dialog = await openHelp(user, 'How to use StatLab')
    await user.click(within(dialog).getByRole('link', { name: 'Saving your work' }))
    expect(document.activeElement).toBe(within(dialog).getByRole('heading', { level: 2, name: 'Saving your work' }))
  })

  it('opens at the shortcuts, and in Spanish when the interface is in Spanish', async () => {
    const { user } = setup()
    await user.selectOptions(screen.getByRole('combobox', { name: 'Language' }), 'es')
    await user.click(screen.getByRole('menuitem', { name: 'Ayuda' }))
    await user.click(screen.getByRole('menuitem', { name: 'Atajos de teclado' }))
    const dialog = await screen.findByRole('dialog', { name: 'Cómo usar StatLab' })
    expect(within(dialog).getByRole('heading', { level: 2, name: 'Atajos de teclado' }).id).toBe('guide-shortcuts')
    expect(within(dialog).getByRole('cell', { name: 'Guardar proyecto' })).toBeTruthy()
  })

  it('scrolls to the section the Help menu asked for', async () => {
    // jsdom has no scrolling: record what the guide asks to bring into view.
    const scrolled: Element[] = []
    const scrollIntoView = vi.fn(function (this: Element) {
      scrolled.push(this)
    })
    Object.defineProperty(Element.prototype, 'scrollIntoView', { value: scrollIntoView, configurable: true })
    try {
      const { user } = setup()
      const dialog = await openHelp(user, 'Keyboard shortcuts')
      expect(scrolled).toContain(within(dialog).getByRole('heading', { level: 2, name: 'Keyboard shortcuts' }))
    } finally {
      delete (Element.prototype as { scrollIntoView?: unknown }).scrollIntoView
    }
  })

  it('closes with the close button', async () => {
    const { user } = setup()
    const dialog = await openHelp(user, 'About StatLab')
    expect(within(dialog).getByRole('link', { name: 'github.com/andres39-spec/Statlab' }).getAttribute('target')).toBe('_blank')
    await user.click(within(dialog).getByRole('button', { name: 'Close' }))
    expect(screen.queryByRole('dialog')).toBeNull()
  })
})
