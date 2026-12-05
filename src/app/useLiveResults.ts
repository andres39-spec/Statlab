import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { dataFingerprint } from '../analyses/source'
import { runIn, type AnalysisStatus } from '../analyses/types'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { EngineError, type Engine } from '../engine/engine'
import type { OutputEntry } from '../output/entries'

/** Whether a result still matches its data; results that do are not in the map. */
export type Freshness =
  /** Its data changed; Update runs it again. */
  | { state: 'changed' }
  | { state: 'updating' }
  /** Columns it reads were renamed or deleted. */
  | { state: 'missing'; columns: string[] }
  /** Its saved settings are not ones this StatLab can run. */
  | { state: 'invalid' }

/** How long the worksheet must stay still before results are checked, so typing does not rerun on every key. */
export const CHECK_DELAY_MS = 500

export const FOLLOW_STORAGE_KEY = 'statlab.followData'

/** Whether results run again by themselves when their data change: on unless the user turned it off in this browser. */
export function useFollowData(initial?: boolean) {
  const [follow, setFollowState] = useState(() => {
    if (initial !== undefined) return initial
    try {
      return localStorage.getItem(FOLLOW_STORAGE_KEY) !== 'off'
    } catch {
      return true
    }
  })
  const setFollow = useCallback((on: boolean) => {
    setFollowState(on)
    try {
      if (on) localStorage.removeItem(FOLLOW_STORAGE_KEY)
      else localStorage.setItem(FOLLOW_STORAGE_KEY, 'off')
    } catch {
      // Storage blocked: the choice lasts until the page closes.
    }
  }, [])
  return [follow, setFollow] as const
}

interface LiveOptions {
  entries: readonly OutputEntry[]
  worksheet: Worksheet
  regional: Regional
  engine: Engine
  update: (id: string, change: (entry: OutputEntry) => OutputEntry) => void
  /** Run changed results again without being asked. */
  follow: boolean
}

/**
 * Keeps results in step with the worksheet. After each pause in editing, every result that knows
 * its settings compares its data's fingerprint with the columns it reads; one whose data changed
 * runs again in place (when `follow` is on, or when the user presses Update), keeping its old
 * result on show until the new one arrives.
 */
export function useLiveResults({ entries, worksheet, regional, engine, update, follow }: LiveOptions) {
  const [freshness, setFreshness] = useState<ReadonlyMap<string, Freshness>>(() => new Map())
  const updating = useRef(new Set<string>())
  /** Results whose saved settings this StatLab cannot read: they never will be. */
  const invalid = useRef(new Set<string>())
  const latest = useRef({ entries, worksheet, regional })
  useLayoutEffect(() => {
    latest.current = { entries, worksheet, regional }
  })

  const mark = useCallback((id: string, state: Freshness | null) => {
    setFreshness((previous) => {
      const next = new Map(previous)
      if (state) next.set(id, state)
      else next.delete(id)
      return next
    })
  }, [])

  const rerunEntry = useCallback(
    async (id: string) => {
      const entry = latest.current.entries.find((item) => item.id === id)
      if (updating.current.has(id) || !entry || entry.kind !== 'analysis' || !entry.source) return
      updating.current.add(id)
      mark(id, { state: 'updating' })
      try {
        const { rerun } = await import('../analyses/commands')
        const { worksheet: now, regional: formats } = latest.current
        const outcome = rerun(entry.analysis, entry.source, now, formats)
        if ('missing' in outcome) return mark(id, { state: 'missing', columns: outcome.missing })
        if ('invalid' in outcome) {
          invalid.current.add(id)
          return mark(id, { state: 'invalid' })
        }
        const { run } = outcome
        let status: AnalysisStatus
        try {
          const result = run.read((await runIn(engine, run)).value)
          status = result ? { state: 'done', result } : { state: 'failed', reason: 'result', message: '' }
        } catch (error) {
          status = {
            state: 'failed',
            reason: error instanceof EngineError ? error.reason : 'python',
            message: error instanceof Error ? error.message : String(error),
          }
        }
        update(id, (item) =>
          item.kind === 'analysis' ? { ...item, code: run.script.code, fileName: run.fileName, source: run.source, status, updatedAt: new Date().toISOString() } : item,
        )
        mark(id, null)
      } catch {
        // The commands could not load (offline before they were cached): leave it for Update.
        mark(id, { state: 'changed' })
      } finally {
        updating.current.delete(id)
      }
    },
    [engine, update, mark],
  )

  useEffect(() => {
    const timer = setTimeout(() => {
      const next = new Map<string, Freshness>()
      for (const entry of entries) {
        if (entry.kind !== 'analysis' || !entry.source || entry.status.state === 'running') continue
        if (updating.current.has(entry.id)) {
          next.set(entry.id, { state: 'updating' })
          continue
        }
        const now = dataFingerprint(worksheet, entry.source.columns)
        if ('missing' in now) next.set(entry.id, { state: 'missing', columns: now.missing })
        else if (now.data !== entry.source.data) {
          if (invalid.current.has(entry.id)) next.set(entry.id, { state: 'invalid' })
          else if (follow) {
            next.set(entry.id, { state: 'updating' })
            void rerunEntry(entry.id)
          } else next.set(entry.id, { state: 'changed' })
        }
      }
      setFreshness(next)
    }, CHECK_DELAY_MS)
    return () => clearTimeout(timer)
  }, [entries, worksheet, follow, rerunEntry])

  return { freshness, rerunEntry }
}
