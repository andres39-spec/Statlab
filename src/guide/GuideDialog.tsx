import { useLayoutEffect, useRef } from 'react'
import { useI18n } from '../i18n/context'
// The guide in each language, rendered from guide.<lang>.md by Rust as the app is built
// (crates/statlab-site/src/guide.rs, written by `cargo xtask wasm`).
import guideEn from '../app/rust/guide.en.json'
import guideEs from '../app/rust/guide.es.json'

interface GuideDialogProps {
  /** Section to open at, such as "shortcuts". */
  section?: string
  onClose: () => void
}

/**
 * The how-to-use guide, in the interface language, with a table of contents. Since R10 it is the
 * Rust shell's (crates/statlab-web/src/ui/guide.rs); the page hands it the guide's text until R10
 * moves the page's state into Rust.
 */
export function GuideDialog({ section, onClose }: GuideDialogProps) {
  const { shell } = useI18n()
  const close = useRef(onClose)
  useLayoutEffect(() => {
    close.current = onClose
  })
  useLayoutEffect(() => {
    const mounted = shell.openGuide(section, { en: guideEn, es: guideEs }, () => close.current())
    return () => {
      mounted.unmount()
      mounted.free()
    }
  }, [shell, section])
  return null
}
