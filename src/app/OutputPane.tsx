import { useEffect, useId, useRef } from 'react'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { MenuLeaf, MenuNode } from './menus'

export type OutputEntry =
  | {
      id: number
      kind: 'planned'
      leaf: MenuLeaf
      /** Menus leading to the command, top menu first, ending with the command itself. */
      trail: readonly MenuNode[]
    }
  | {
      id: number
      kind: 'message'
      title: Localized
      text: Localized
      vars?: Record<string, string>
      tone: 'info' | 'error'
    }

/** An entry to add to the log; the log assigns its id. */
export type NewOutputEntry = Omit<Extract<OutputEntry, { kind: 'planned' }>, 'id'> | Omit<Extract<OutputEntry, { kind: 'message' }>, 'id'>

interface OutputPaneProps {
  entries: readonly OutputEntry[]
  onClear: () => void
}

/**
 * Running log of results and actions. Entries keep their text in both languages,
 * so switching language re-translates the whole log.
 */
export function OutputPane({ entries, onClear }: OutputPaneProps) {
  const { t } = useI18n()
  const titleId = useId()
  const bodyRef = useRef<HTMLDivElement>(null)

  // Keep the newest entry in view.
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
          entries.map((entry) =>
            entry.kind === 'planned' ? (
              <article key={entry.id} className="output__entry">
                <h3 className="output__title">{entry.trail.map((node) => t(node.label)).join(' › ')}</h3>
                <p className="output__text">
                  {t(ui.notBuilt)}{' '}
                  {!entry.leaf.phase || entry.leaf.phase === 'Later'
                    ? t(ui.plannedLater)
                    : t(ui.plannedFor, { phase: entry.leaf.phase })}
                </p>
              </article>
            ) : (
              <article key={entry.id} className={`output__entry output__entry--${entry.tone}`}>
                <h3 className="output__title">{t(entry.title)}</h3>
                <p className="output__text">{t(entry.text, entry.vars)}</p>
              </article>
            ),
          )
        )}
      </div>
    </section>
  )
}
