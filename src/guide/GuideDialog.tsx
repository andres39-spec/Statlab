import { useEffect, useMemo, useRef, type MouseEvent } from 'react'
import { Dialog } from '../app/Dialog'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import guideEn from './guide.en.md?raw'
import guideEs from './guide.es.md?raw'
import { renderGuide } from './render'

const findHeading = (root: HTMLElement | null, id: string) => root?.querySelector<HTMLElement>(`#${CSS.escape(id)}`)

interface GuideDialogProps {
  /** Section to open at, such as "shortcuts". */
  section?: string
  onClose: () => void
}

/** The how-to-use guide, in the interface language, with a table of contents. */
export function GuideDialog({ section, onClose }: GuideDialogProps) {
  const { t, lang } = useI18n()
  const contentRef = useRef<HTMLElement>(null)
  const { html, sections } = useMemo(() => renderGuide(lang === 'es' ? guideEs : guideEn), [lang])

  /** Scroll a section into view and move focus to its heading, for keyboard and screen-reader users. */
  const goTo = (id: string) => {
    const heading = findHeading(contentRef.current, id)
    heading?.scrollIntoView?.({ block: 'start' })
    heading?.focus({ preventScroll: true })
  }

  // Open at the requested section (and again after a language switch re-renders the text).
  useEffect(() => {
    if (section) findHeading(contentRef.current, `guide-${section}`)?.scrollIntoView?.({ block: 'start' })
  }, [section, html])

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
          ref={contentRef}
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
