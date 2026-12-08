import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { StrictMode, useState } from 'react'
import { describe, expect, it } from 'vitest'
import { I18nProvider } from '../i18n/I18nProvider'
import { Dialog } from './Dialog'

function Harness() {
  const [open, setOpen] = useState(false)
  return (
    <I18nProvider>
      <button type="button" onClick={() => setOpen(true)}>
        Open
      </button>
      {open && (
        <Dialog title="Example" onClose={() => setOpen(false)}>
          <p>Body</p>
        </Dialog>
      )}
    </I18nProvider>
  )
}

describe('Dialog', () => {
  it('is a labelled modal dialog', async () => {
    const user = userEvent.setup()
    render(<Harness />)
    await user.click(screen.getByRole('button', { name: 'Open' }))
    const dialog = screen.getByRole('dialog', { name: 'Example' })
    expect(dialog.hasAttribute('open')).toBe(true)
  })

  it('returns focus to where it was when it closes', async () => {
    const user = userEvent.setup()
    render(<Harness />)
    const opener = screen.getByRole('button', { name: 'Open' })
    await user.click(opener)
    await user.click(screen.getByRole('button', { name: 'Close' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(document.activeElement).toBe(opener)
  })

  it('closes on Escape (the cancel event)', async () => {
    const user = userEvent.setup()
    render(<Harness />)
    const opener = screen.getByRole('button', { name: 'Open' })
    await user.click(opener)
    screen.getByRole('button', { name: 'Close' }).focus() // As the browser does on opening a modal.
    screen.getByRole('dialog').dispatchEvent(new Event('cancel', { cancelable: true }))
    expect(await screen.findByRole('button', { name: 'Open' })).toBe(document.activeElement)
    expect(screen.queryByRole('dialog')).toBeNull()
  })

  it('shows its footer only when it has one, and follows a new title', async () => {
    const user = userEvent.setup()
    function Changing() {
      const [step, setStep] = useState(1)
      return (
        <I18nProvider>
          <Dialog
            title={`Step ${step}`}
            onClose={() => {}}
            footer={step === 1 ? <button type="button" onClick={() => setStep(2)}>Next</button> : undefined}
          >
            <p>Body</p>
          </Dialog>
        </I18nProvider>
      )
    }
    render(<Changing />)
    const dialog = screen.getByRole('dialog', { name: 'Step 1' })
    const footer = dialog.querySelector('.dialog__footer')
    expect(footer?.hasAttribute('hidden')).toBe(false)
    await user.click(screen.getByRole('button', { name: 'Next' }))
    expect(screen.getByRole('dialog', { name: 'Step 2' })).toBe(dialog)
    expect(footer?.hasAttribute('hidden')).toBe(true)
    expect(screen.queryByRole('button', { name: 'Next' })).toBeNull()
  })

  it('starts in the field marked data-autofocus, or else the first field, when asked', () => {
    const { unmount } = render(
      <I18nProvider>
        <Dialog title="Marked" onClose={() => {}} focusField>
          <input aria-label="First" />
          <input aria-label="Marked field" data-autofocus />
        </Dialog>
      </I18nProvider>,
    )
    expect(document.activeElement).toBe(screen.getByRole('textbox', { name: 'Marked field' }))
    unmount()
    render(
      <I18nProvider>
        <Dialog title="Plain" onClose={() => {}} focusField>
          <select aria-label="Choice" />
          <input aria-label="Second" />
        </Dialog>
      </I18nProvider>,
    )
    expect(document.activeElement).toBe(screen.getByRole('combobox', { name: 'Choice' }))
  })

  it('opens one dialog under StrictMode, and leaves none behind once closed', async () => {
    const user = userEvent.setup()
    render(
      <StrictMode>
        <Harness />
      </StrictMode>,
    )
    await user.click(screen.getByRole('button', { name: 'Open' }))
    expect(document.querySelectorAll('dialog')).toHaveLength(1)
    expect(screen.getByRole('dialog', { name: 'Example' }).textContent).toContain('Body')
    await user.click(screen.getByRole('button', { name: 'Close' }))
    expect(document.querySelectorAll('dialog')).toHaveLength(0)
  })
})
