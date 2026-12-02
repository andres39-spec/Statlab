import { useEffect, useId, useRef, type ReactNode } from 'react'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'

interface DialogProps {
  title: string
  onClose: () => void
  children: ReactNode
  footer?: ReactNode
  className?: string
  /** Start in the field marked data-autofocus, or else the first field, instead of on the Close button. */
  focusField?: boolean
}

/**
 * A modal dialog on the native <dialog> element: the browser keeps focus inside,
 * makes the page behind it inert, closes it with Escape, and returns focus to
 * where it was. Mount it to open it; unmount it to close it.
 */
export function Dialog({ title, onClose, children, footer, className = '', focusField = false }: DialogProps) {
  const { t } = useI18n()
  const ref = useRef<HTMLDialogElement>(null)
  const titleId = useId()

  useEffect(() => {
    const dialog = ref.current
    // The browser would return focus here itself, but React removes the dialog
    // before closing it, so focus would fall to the page body instead.
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
    if (dialog && !dialog.open) dialog.showModal()
    if (dialog && focusField) {
      const body = dialog.querySelector('.dialog__body')
      const field =
        body?.querySelector<HTMLElement>('[data-autofocus]') ?? body?.querySelector<HTMLElement>('input, select, textarea, button')
      field?.focus()
    }
    return () => {
      dialog?.close()
      if (previous?.isConnected) previous.focus()
    }
    // Runs once, on opening: rerunning would close and reopen the dialog.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  return (
    <dialog
      ref={ref}
      className={`dialog ${className}`}
      aria-labelledby={titleId}
      onCancel={(event) => {
        // Escape: let the owner unmount the dialog instead of the browser closing it underneath React.
        event.preventDefault()
        onClose()
      }}
    >
      <header className="dialog__header">
        <h2 id={titleId} className="dialog__title">
          {title}
        </h2>
        <button type="button" className="dialog__close" aria-label={t(ui.close)} onClick={onClose}>
          ×
        </button>
      </header>
      <div className="dialog__body">{children}</div>
      {footer && <footer className="dialog__footer">{footer}</footer>}
    </dialog>
  )
}
