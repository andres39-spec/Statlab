import { useCallback, useEffect, useRef, useState } from 'react'
import type { ReportSettings } from '../report/settings'
import { isSaved, newEntryId, saveEntries, type NewOutputEntry, type OutputEntry, type ProjectInfo } from './entries'
import { EMPTY_SESSION, type ProjectSession, type SessionStore } from './session'

const SAVE_DELAY_MS = 300

interface OutputState {
  entries: OutputEntry[]
  info: ProjectSession['info']
  report: ReportSettings
  /** Counts changes to what the project saves, to tell whether there are unsaved changes. */
  revision: number
  /** The entries last removed and where they were, for Undo. */
  removed: { entry: OutputEntry; index: number }[]
}

const INITIAL: OutputState = { ...stateOf(EMPTY_SESSION), revision: 0, removed: [] }

function stateOf(session: ProjectSession) {
  return { entries: [...session.output] as OutputEntry[], info: session.info, report: session.report }
}

/**
 * The Output pane's log, the project's details and its report settings: restored from `store`
 * on load and saved back shortly after every change, like the worksheet. `author` signs new
 * results and notes.
 */
export function useOutput(store: SessionStore, author: string) {
  const [state, setStateValue] = useState<OutputState>(INITIAL)
  // Changes read and write through the ref, so several in one event see each other.
  const stateRef = useRef(state)
  const touched = useRef(false)
  const authorRef = useRef(author)
  useEffect(() => {
    authorRef.current = author
  }, [author])

  const setState = useCallback((change: (previous: OutputState) => OutputState) => {
    const next = change(stateRef.current)
    stateRef.current = next
    setStateValue(next)
    return next
  }, [])

  /** A change to what the project saves. */
  const changeSaved = useCallback(
    (change: (previous: OutputState) => Omit<OutputState, 'revision'>) => {
      touched.current = true
      return setState((previous) => ({ ...change(previous), revision: previous.revision + 1 }))
    },
    [setState],
  )

  // Restore the last session's output, keeping anything logged before it loaded.
  useEffect(() => {
    let cancelled = false
    void store.load().then((saved) => {
      if (cancelled || !saved || touched.current) return
      setState((previous) => ({ ...previous, ...stateOf(saved), entries: [...saved.output, ...previous.entries] }))
    })
    return () => {
      cancelled = true
    }
  }, [store, setState])

  // Save after a short pause, and immediately when the page goes away.
  const { revision } = state
  useEffect(() => {
    if (!touched.current) return
    const session = (): ProjectSession => ({
      info: stateRef.current.info,
      output: saveEntries(stateRef.current.entries),
      report: stateRef.current.report,
    })
    const timer = window.setTimeout(() => void store.save(session()), SAVE_DELAY_MS)
    const flush = () => {
      window.clearTimeout(timer)
      if (store.flush) store.flush(session())
      else void store.save(session())
    }
    const onVisibility = () => {
      if (document.visibilityState === 'hidden') flush()
    }
    document.addEventListener('visibilitychange', onVisibility)
    window.addEventListener('pagehide', flush)
    return () => {
      window.clearTimeout(timer)
      document.removeEventListener('visibilitychange', onVisibility)
      window.removeEventListener('pagehide', flush)
    }
  }, [revision, store])

  /** Add an entry at the end; returns its id. */
  const log = useCallback(
    (entry: NewOutputEntry): string => {
      const name = authorRef.current.trim()
      const stamped = { ...entry, id: newEntryId(), createdAt: new Date().toISOString() } as OutputEntry
      // Only what the project keeps is signed: messages about this session's files are nobody's work.
      const full = name && isSaved(stamped) ? { ...stamped, author: name } : stamped
      const add = (previous: OutputState) => ({ ...previous, entries: [...previous.entries, full] })
      if (isSaved(full)) changeSaved(add)
      else setState(add)
      return full.id
    },
    [changeSaved, setState],
  )

  /** Change one entry, such as an analysis getting its result or a note being edited. */
  const update = useCallback(
    (id: string, change: (entry: OutputEntry) => OutputEntry) => {
      const entry = stateRef.current.entries.find((item) => item.id === id)
      if (!entry) return
      const apply = (previous: OutputState) => ({
        ...previous,
        entries: previous.entries.map((item) => (item.id === id ? change(item) : item)),
      })
      if (isSaved(entry)) changeSaved(apply)
      else setState(apply)
    },
    [changeSaved, setState],
  )

  const removeWhere = useCallback(
    (test: (entry: OutputEntry) => boolean) => {
      const { entries } = stateRef.current
      const removed = entries.flatMap((entry, index) => (test(entry) ? [{ entry, index }] : []))
      if (removed.length === 0) return
      const apply = (previous: OutputState) => ({ ...previous, entries: previous.entries.filter((entry) => !test(entry)), removed })
      if (removed.some(({ entry }) => isSaved(entry))) changeSaved(apply)
      else setState(apply)
    },
    [changeSaved, setState],
  )

  /** Remove one entry; Undo puts it back. */
  const remove = useCallback((id: string) => removeWhere((entry) => entry.id === id), [removeWhere])
  /** Remove every entry; Undo puts them back. */
  const clear = useCallback(() => removeWhere(() => true), [removeWhere])

  /** Put back what was last removed, where it was. */
  const undoRemove = useCallback(() => {
    const { removed } = stateRef.current
    if (removed.length === 0) return
    changeSaved((previous) => {
      const entries = [...previous.entries]
      for (const { entry, index } of removed) entries.splice(Math.min(index, entries.length), 0, entry)
      return { ...previous, entries, removed: [] }
    })
  }, [changeSaved])

  const dismissRemoved = useCallback(() => setState((previous) => ({ ...previous, removed: [] })), [setState])

  const setInfo = useCallback((info: ProjectInfo) => changeSaved((previous) => ({ ...previous, info })), [changeSaved])
  const setReport = useCallback((report: ReportSettings) => changeSaved((previous) => ({ ...previous, report })), [changeSaved])

  /** Start over with another project's output (opening a file, or a new project). Returns the new revision. */
  const replace = useCallback(
    (session: ProjectSession) => changeSaved(() => ({ ...stateOf(session), removed: [] })).revision,
    [changeSaved],
  )

  /** What the project saves, as it is right now. */
  const getSession = useCallback(
    (): ProjectSession => ({ info: stateRef.current.info, output: saveEntries(stateRef.current.entries), report: stateRef.current.report }),
    [],
  )
  const getRevision = useCallback(() => stateRef.current.revision, [])

  return {
    entries: state.entries,
    info: state.info,
    report: state.report,
    revision: state.revision,
    /** How many entries the last removal took out, while Undo can still put them back. */
    removedCount: state.removed.length,
    log,
    update,
    remove,
    clear,
    undoRemove,
    dismissRemoved,
    setInfo,
    setReport,
    replace,
    getSession,
    getRevision,
  }
}

export type Output = ReturnType<typeof useOutput>
