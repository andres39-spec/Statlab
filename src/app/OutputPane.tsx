import { useEffect, useId, useRef, useState, type ReactNode } from 'react'
import { AnalysisOutput, LearnLink } from '../analyses/AnalysisOutput'
import type { Regional } from '../data/regional'
import type { EngineState } from '../engine/engine'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import type { NoteEntry, OutputEntry } from '../output/entries'
import { isMac } from './shortcuts'
import type { Freshness } from './useLiveResults'

export type { NewOutputEntry, OutputEntry } from '../output/entries'

interface OutputPaneProps {
  entries: readonly OutputEntry[]
  regional: Regional
  /** Whether Python is ready, to say what a running analysis waits for. */
  engineState: EngineState
  /** How many entries the last removal took out, while Undo can put them back. */
  removedCount: number
  onClear: () => void
  onRemove: (id: string) => void
  onUndoRemove: () => void
  onDismissRemoved: () => void
  onAddNote: (text: string) => void
  onEditNote: (id: string, text: string) => void
  /** Results that no longer match their data, by entry id. */
  freshness: ReadonlyMap<string, Freshness>
  onUpdate: (id: string) => void
  /** Whether results run again by themselves when their data change. */
  follow: boolean
  onFollowChange: (follow: boolean) => void
  /** Changes to show the log from its first entry, as after opening an example. */
  fromTop?: number
}

/** Ctrl+Enter (⌘+Return on a Mac) saves a note; Enter alone starts a new line. */
const isSaveKey = (event: React.KeyboardEvent) => event.key === 'Enter' && (event.ctrlKey || event.metaKey)

/** Writing a new note or changing one. */
function NoteEditor({ initial, onSave, onCancel }: { initial: string; onSave: (text: string) => void; onCancel: () => void }) {
  const { t } = useI18n()
  const [text, setText] = useState(initial)
  const hintId = useId()
  const ref = useRef<HTMLTextAreaElement>(null)
  useEffect(() => {
    const field = ref.current
    if (!field) return
    field.focus()
    field.setSelectionRange(field.value.length, field.value.length)
  }, [])
  const save = () => {
    if (text.trim()) onSave(text.trim())
  }
  return (
    <form
      className="note-editor"
      onSubmit={(event) => {
        event.preventDefault()
        save()
      }}
    >
      <textarea
        ref={ref}
        className="note-editor__text"
        aria-label={t(ui.noteLabel)}
        aria-describedby={hintId}
        placeholder={t(ui.notePlaceholder)}
        value={text}
        rows={3}
        maxLength={20_000}
        onChange={(event) => setText(event.target.value)}
        onKeyDown={(event) => {
          if (isSaveKey(event)) {
            event.preventDefault()
            save()
          } else if (event.key === 'Escape') {
            event.preventDefault()
            onCancel()
          }
        }}
      />
      <div className="note-editor__actions">
        <span id={hintId} className="note-editor__hint">
          {t(ui.noteHint, { keys: isMac ? '⌘+Return' : 'Ctrl+Enter' })}
        </span>
        <button type="button" className="button" onClick={onCancel}>
          {t(ui.noteCancel)}
        </button>
        <button type="submit" className="button button--primary" disabled={!text.trim()}>
          {t(ui.noteSave)}
        </button>
      </div>
    </form>
  )
}

/**
 * Running log of results, notes and actions, saved with the project. Entries keep their
 * text in both languages, so switching language re-translates the whole log.
 */
export function OutputPane({
  entries,
  regional,
  engineState,
  removedCount,
  onClear,
  onRemove,
  onUndoRemove,
  onDismissRemoved,
  onAddNote,
  onEditNote,
  freshness,
  onUpdate,
  follow,
  onFollowChange,
  fromTop = 0,
}: OutputPaneProps) {
  const { t, lang } = useI18n()
  const titleId = useId()
  const bodyRef = useRef<HTMLDivElement>(null)
  const undoRef = useRef<HTMLButtonElement>(null)
  const [composing, setComposing] = useState(false)
  const [editing, setEditing] = useState<string | null>(null)

  // Keep the newest entry, or the note being written, in view.
  useEffect(() => {
    const body = bodyRef.current
    if (body) body.scrollTop = body.scrollHeight
  }, [entries.length, composing])

  // Or start from the first entry, to read a project from its beginning (after the effect above).
  useEffect(() => {
    if (fromTop && bodyRef.current) bodyRef.current.scrollTop = 0
  }, [fromTop])

  // The Remove button that had focus is gone: offer Undo in its place.
  const hadRemoved = useRef(false)
  useEffect(() => {
    if (removedCount > 0 && !hadRemoved.current) undoRef.current?.focus()
    hadRemoved.current = removedCount > 0
  }, [removedCount])

  const when = (iso: string) => {
    const date = new Date(iso)
    return Number.isNaN(date.getTime()) ? '' : new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(date)
  }

  const titleOf = (entry: OutputEntry) =>
    entry.kind === 'planned' ? entry.trail.map((node) => t(node.label)).join(' › ') : entry.kind === 'note' ? t(ui.note) : t(entry.title)

  /** Who added an entry and when; shown for results, notes and anything a named person did. */
  const meta = (entry: OutputEntry) => {
    if (entry.kind === 'planned' || (entry.kind === 'message' && !entry.author)) return null
    const parts = [entry.author ? t(ui.entryBy, { name: entry.author }) : '', when(entry.createdAt)]
    if (entry.kind === 'note' && entry.editedAt) parts.push(t(ui.noteEdited))
    if (entry.kind === 'analysis' && entry.updatedAt) parts.push(t(ui.entryUpdated, { when: when(entry.updatedAt) }))
    return <p className="output__meta">{parts.filter(Boolean).join(' · ')}</p>
  }

  const body = (entry: OutputEntry): ReactNode => {
    switch (entry.kind) {
      case 'planned':
        return (
          <>
            <p className="output__text">
              {t(ui.notBuilt)}{' '}
              {!entry.leaf.phase || entry.leaf.phase === 'Later' ? t(ui.plannedLater) : t(ui.plannedFor, { phase: entry.leaf.phase })}
            </p>
            <LearnLink tool={entry.trail.map((node) => node.id).join('.')} lead={ui.learnAboutTool} />
          </>
        )
      case 'analysis':
        return (
          <AnalysisOutput
            analysis={entry.analysis}
            title={t(entry.title)}
            author={entry.author}
            when={entry.updatedAt ?? entry.createdAt}
            status={entry.status}
            code={entry.code}
            fileName={entry.fileName}
            regional={regional}
            engineState={engineState}
            freshness={freshness.get(entry.id)}
            onUpdate={() => onUpdate(entry.id)}
          />
        )
      case 'note':
        return editing === entry.id ? (
          <NoteEditor
            initial={entry.text}
            onSave={(text) => {
              onEditNote(entry.id, text)
              setEditing(null)
            }}
            onCancel={() => setEditing(null)}
          />
        ) : (
          <>
            <p className="output__note">{entry.text}</p>
            <button type="button" className="link-button output__edit" onClick={() => setEditing(entry.id)}>
              {t(ui.noteEdit)}
            </button>
          </>
        )
      case 'message':
        return <p className="output__text">{t(entry.text, entry.vars)}</p>
    }
  }

  const tone = (entry: OutputEntry) =>
    entry.kind === 'message' ? ` output__entry--${entry.tone}` : entry.kind === 'note' ? ' output__entry--note' : ''

  return (
    <section className="pane" aria-labelledby={titleId}>
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.output)}
        </h2>
        <span className="pane__actions">
          <label className="pane__toggle" title={t(ui.followDataTitle)}>
            <input type="checkbox" checked={follow} onChange={(event) => onFollowChange(event.target.checked)} />
            {t(ui.followData)}
          </label>
          <button type="button" className="pane__action" title={t(ui.addNoteTitle)} onClick={() => setComposing(true)} disabled={composing}>
            {t(ui.addNote)}
          </button>
          <button type="button" className="pane__action" title={t(ui.clearOutputTitle)} onClick={onClear} disabled={entries.length === 0}>
            {t(ui.clearOutput)}
          </button>
        </span>
      </header>
      <div className="output__undo" role="status">
        {removedCount > 0 && (
          <>
            <span>{removedCount === 1 ? t(ui.removedOne) : t(ui.removedMany, { count: String(removedCount) })}</span>
            <button ref={undoRef} type="button" className="link-button" onClick={onUndoRemove}>
              {t(ui.undoRemove)}
            </button>
            <button type="button" className="output__dismiss" aria-label={t(ui.dismiss)} onClick={onDismissRemoved}>
              ×
            </button>
          </>
        )}
      </div>
      <div ref={bodyRef} className="pane__body output" role="log" aria-labelledby={titleId} tabIndex={0}>
        {entries.length === 0 && !composing ? (
          <p className="output__empty">{t(ui.outputEmpty)}</p>
        ) : (
          entries.map((entry) => (
            <article
              key={entry.id}
              className={`output__entry${tone(entry)}`}
              aria-busy={entry.kind === 'analysis' && (entry.status.state === 'running' || freshness.get(entry.id)?.state === 'updating')}
            >
              <header className="output__head">
                <h3 className="output__title">{titleOf(entry)}</h3>
                <button
                  type="button"
                  className="output__remove"
                  aria-label={t(ui.removeEntry, { title: titleOf(entry) })}
                  title={t(ui.removeEntry, { title: titleOf(entry) })}
                  onClick={() => onRemove(entry.id)}
                />
              </header>
              {meta(entry)}
              {body(entry)}
            </article>
          ))
        )}
        {composing && (
          <article className="output__entry output__entry--note">
            <h3 className="output__title">{t(ui.note)}</h3>
            <NoteEditor
              initial=""
              onSave={(text) => {
                onAddNote(text)
                setComposing(false)
              }}
              onCancel={() => setComposing(false)}
            />
          </article>
        )}
      </div>
    </section>
  )
}

export type { NoteEntry }
