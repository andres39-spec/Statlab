// The dialog frame (crates/statlab-web/src/ui/dialog.rs), on the app's own dialogs: a labelled modal
// that gives focus back when it closes, closes on Escape, starts in its first field when asked, and
// leaves nothing behind.
import { screen, within } from '@testing-library/dom'
import { describe, expect, it } from 'vitest'
import { renderApp } from '../test/renderApp'

const choose = async (user: ReturnType<typeof renderApp>['user'], ...names: string[]) => {
  for (const name of names) await user.click(screen.getByRole('menuitem', { name: new RegExp(`^${name}`) }))
}

describe('Dialogs', () => {
  it('are labelled modal dialogs, one at a time, that leave nothing behind once closed', async () => {
    const { user } = renderApp()
    await choose(user, 'Help', 'Examples')
    const dialog = await screen.findByRole('dialog', { name: 'Examples' })
    expect(dialog.hasAttribute('open')).toBe(true)
    expect(document.querySelectorAll('dialog')).toHaveLength(1)
    await user.click(dialog.querySelector<HTMLElement>('.dialog__close')!)
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.querySelectorAll('dialog')).toHaveLength(0)
  })

  it('give focus back to where it was when they close', async () => {
    const { user } = renderApp()
    await choose(user, 'File', 'Project details')
    const dialog = await screen.findByRole('dialog', { name: 'Project details' })
    const opener = screen.getByRole('menuitem', { name: 'File' })
    await user.click(dialog.querySelector<HTMLElement>('.dialog__close')!)
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(opener)
  })

  it('close on Escape (the cancel event)', async () => {
    const { user } = renderApp()
    await choose(user, 'Help', 'Examples')
    const dialog = await screen.findByRole('dialog', { name: 'Examples' })
    dialog.dispatchEvent(new Event('cancel', { cancelable: true }))
    await new Promise((resolve) => setTimeout(resolve, 0))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Help' }))
  })

  it('start in their first field when asked, and show a footer only when they have one', async () => {
    const { user } = renderApp()
    await choose(user, 'File', 'Project details')
    const details = await screen.findByRole('dialog', { name: 'Project details' })
    expect(document.activeElement).toBe(within(details).getAllByRole('textbox')[0])
    expect(details.querySelector('footer')?.hasAttribute('hidden')).toBe(false)
    await user.click(details.querySelector<HTMLElement>('.dialog__close')!)
    await choose(user, 'Help', 'How to use StatLab')
    const guide = await screen.findByRole('dialog', { name: /How to use StatLab/ })
    expect(guide.querySelector('footer')?.hasAttribute('hidden')).toBe(true)
  })
})
