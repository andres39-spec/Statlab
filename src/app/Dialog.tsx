import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import { useI18n } from '../i18n/context'
import type { DialogFrame } from './shell'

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
 * A modal dialog on the native <dialog> element: the browser keeps focus inside, makes the page
 * behind it inert, closes it with Escape, and returns focus to where it was. Mount it to open it;
 * unmount it to close it. The frame (title, Close button, focus) is Rust's since R8
 * (crates/statlab-web/src/ui/dialog.rs); React draws the body and the footer into it.
 */
export function Dialog({ title, onClose, children, footer, className = '', focusField = false }: DialogProps) {
  const { shell } = useI18n()
  const [frame, setFrame] = useState<DialogFrame | null>(null)
  const closeRef = useRef(onClose)
  useLayoutEffect(() => {
    closeRef.current = onClose
  })

  useLayoutEffect(() => {
    const opened = shell.openDialog(title, className, () => closeRef.current())
    // eslint-disable-next-line react-hooks/set-state-in-effect -- the frame exists only once it opens.
    setFrame(opened)
    return () => {
      opened.close()
      opened.free()
    }
    // Runs once, on opening: rerunning would close and reopen the dialog.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const hasFooter = Boolean(footer)
  useLayoutEffect(() => {
    frame?.setTitle(title)
    frame?.showFooter(hasFooter)
  }, [frame, title, hasFooter])

  useEffect(() => {
    if (frame && focusField) frame.focusField()
    // Once the body is drawn.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [frame])

  if (!frame) return null
  return (
    <>
      {createPortal(children, frame.body)}
      {hasFooter && createPortal(footer, frame.footer)}
    </>
  )
}
