import { useCallback, useEffect, useRef, useState } from 'react'
import { canRedo, canUndo, createHistory, push, redo, undo, type History } from '../data/history'
import type { WorksheetStore } from '../data/storage'
import { emptyWorksheet, type EditResult, type Worksheet } from '../data/worksheet'

const SAVE_DELAY_MS = 300

/**
 * The open worksheet with undo/redo, restored from `store` on load and saved back
 * shortly after every change (and right away when the page is hidden or closed).
 */
export function useWorksheet(store: WorksheetStore) {
  const [history, setHistoryState] = useState<History<Worksheet>>(() => createHistory(emptyWorksheet()))
  // Edits read and write through the ref so several in one event see each other.
  const historyRef = useRef(history)
  const touched = useRef(false)

  const setHistory = useCallback((next: History<Worksheet>) => {
    historyRef.current = next
    setHistoryState(next)
  }, [])

  // Restore the last worksheet, unless the user has already started typing.
  useEffect(() => {
    let cancelled = false
    void store.load().then((saved) => {
      if (!cancelled && saved && !touched.current) setHistory(createHistory(saved))
    })
    return () => {
      cancelled = true
    }
  }, [store, setHistory])

  // Save after a short pause, and immediately when the page goes away.
  const present = history.present
  useEffect(() => {
    if (!touched.current) return
    const timer = window.setTimeout(() => void store.save(present), SAVE_DELAY_MS)
    const flush = () => {
      window.clearTimeout(timer)
      if (store.flush) store.flush(present)
      else void store.save(present)
    }
    // Switching tabs or minimizing hides the page; a reload or close fires pagehide while
    // the page is still visible, so pagehide saves unconditionally.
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
  }, [present, store])

  const edit = useCallback(
    (change: (worksheet: Worksheet) => EditResult): EditResult => {
      const result = change(historyRef.current.present)
      if (result.worksheet !== historyRef.current.present) {
        touched.current = true
        setHistory(push(historyRef.current, result.worksheet))
      }
      return result
    },
    [setHistory],
  )

  const undoEdit = useCallback(() => {
    touched.current = true
    setHistory(undo(historyRef.current))
  }, [setHistory])

  const redoEdit = useCallback(() => {
    touched.current = true
    setHistory(redo(historyRef.current))
  }, [setHistory])

  /** The current worksheet, including edits made earlier in the same event. */
  const getWorksheet = useCallback(() => historyRef.current.present, [])

  return {
    worksheet: present,
    getWorksheet,
    edit,
    undo: undoEdit,
    redo: redoEdit,
    canUndo: canUndo(history),
    canRedo: canRedo(history),
  }
}

export type WorksheetState = ReturnType<typeof useWorksheet>
