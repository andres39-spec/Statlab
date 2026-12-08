import { useEffect, useState, type MouseEvent } from 'react'
import { Dialog } from '../app/Dialog'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
// The guide in each language, rendered from guide.<lang>.md by Rust as the app is built
// (crates/statlab-site/src/guide.rs, written by `cargo xtask wasm`).
import guideEn from '../app/rust/guide.en.json'
import guideEs from '../app/rust/guide.es.json'

const findHeading = (root: HTMLElement | null, id: string) => root?.querySelector<HTMLElement>(`#${CSS.escape(id)}`)

interface GuideDialogProps {
  /** Section to open at, such as "shortcuts". */
  section?: string
  onClose: () => void
}

/** The how-to-use guide, in the interface language, with a table of contents. */
export function GuideDialog({ section, onClose }: GuideDialogProps) {
  const { t, lang } = useI18n()
  // A state rather than a ref: the content appears only once the dialog's frame has opened.
  const [content, setContent] = useState<HTMLElement | null>(null)
  const { html, sections } = lang === 'es' ? guideEs : guideEn

  /** Scroll a section into view and move focus to its heading, for keyboard and screen-reader users. */
  const goTo = (id: string) => {
    const heading = findHeading(content, id)
    heading?.scrollIntoView?.({ block: 'start' })
    heading?.focus({ preventScroll: true })
  }

  // Open at the requested section (and again after a language switch re-renders the text).
  useEffect(() => {
    if (section) findHeading(content, `guide-${section}`)?.scrollIntoView?.({ block: 'start' })
  }, [section, html, content])

  // Links inside the guide jump within it instead of changing the page address.
  const onLinkClick = (event: MouseEvent) => {
    const link = event.target instanceof Element ? event.target.closest('a') : null
    const href = link?.getAttribute('href')
    if (!href?.startsWith('#')) return
    event.preventDefault()
    goTo(href.slice(1))
  }

  return (
    <Dialog title={t(ui.guideTitle)} onClose={onClose} className="dialog--guide">
      <div className="guide">
        <nav className="guide__toc" aria-label={t(ui.guideContents)} onClick={onLinkClick}>
          <ol>
            {sections.map(({ id, title }) => (
              <li key={id}>
                <a href={`#${id}`}>{title}</a>
              </li>
            ))}
          </ol>
        </nav>
        <article
          ref={setContent}
          className="guide__content"
          tabIndex={0}
          aria-label={t(ui.guideTitle)}
          onClick={onLinkClick}
          // The guide is Markdown bundled with the app, not user input.
          dangerouslySetInnerHTML={{ __html: html }}
        />
      </div>
    </Dialog>
  )
}
