import { useEffect, useId, useRef } from 'react'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import type { MenuLeaf, MenuNode } from './menus'

export interface OutputEntry {
  id: number
  leaf: MenuLeaf
  /** Menus leading to the command, top menu first, ending with the command itself. */
  trail: readonly MenuNode[]
}

interface OutputPaneProps {
  entries: readonly OutputEntry[]
  onClear: () => void
}

/** Running log of results. Until analyses exist, each entry says when the tool arrives. */
export function OutputPane({ entries, onClear }: OutputPaneProps) {
  const { t } = useI18n()
  const titleId = useId()
  const bodyRef = useRef<HTMLDivElement>(null)

  // Keep the newest result in view.
  useEffect(() => {
    const body = bodyRef.current
    if (body) body.scrollTop = body.scrollHeight
  }, [entries.length])

  return (
    <section className="pane" aria-labelledby={titleId}>
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.output)}
        </h2>
        <button type="button" className="pane__action" onClick={onClear} disabled={entries.length === 0}>
          {t(ui.clearOutput)}
        </button>
      </header>
      <div ref={bodyRef} className="pane__body output" role="log" aria-labelledby={titleId} tabIndex={0}>
        {entries.length === 0 ? (
          <p className="output__empty">{t(ui.outputEmpty)}</p>
        ) : (
          entries.map(({ id, leaf, trail }) => (
            <article key={id} className="output__entry">
              <h3 className="output__title">{trail.map((node) => t(node.label)).join(' › ')}</h3>
              <p className="output__text">
                {t(ui.notBuilt)}{' '}
                {leaf.phase === 'Later' ? t(ui.plannedLater) : t(ui.plannedFor, { phase: leaf.phase })}
              </p>
            </article>
          ))
        )}
      </div>
    </section>
  )
}
