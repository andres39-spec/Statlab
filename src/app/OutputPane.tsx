import { useLayoutEffect, useRef } from 'react'
import { formulaLink } from './formulaLinks'
import { learnLink } from './learnLinks'
import type { OutputPane as RustOutputPane } from './shell'
import { useMounted } from './useMounted'
import type { Regional } from '../data/regional'
import { useI18n } from '../i18n/context'
import { isLang } from '../i18n/i18n'
import type { NoteEntry, OutputEntry } from '../output/entries'
import type { Freshness } from './useLiveResults'

export type { NewOutputEntry, OutputEntry } from '../output/entries'

interface OutputPaneProps {
  entries: readonly OutputEntry[]
  regional: Regional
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

/** Each entry as the JSON the Rust pane reads, written once per entry object. */
const entryJson = new WeakMap<OutputEntry, string>()
function toJson(entry: OutputEntry): string {
  let json = entryJson.get(entry)
  if (json === undefined) {
    // A planned notice names menu nodes; the pane needs only their ids and labels.
    json = JSON.stringify(
      entry.kind === 'planned'
        ? { ...entry, trail: entry.trail.map(({ id, label }) => ({ id, label })), leaf: { phase: entry.leaf.phase } }
        : entry,
    )
    entryJson.set(entry, json)
  }
  return json
}

/**
 * Running log of results, notes and actions, saved with the project. Entries keep their text in
 * both languages, so switching language re-translates the whole log. Since R10 the pane is the
 * Rust shell's (crates/statlab-web/src/ui/output.rs); the page keeps the log until R10 moves its
 * state into Rust.
 */
export function OutputPane(props: OutputPaneProps) {
  const { shell } = useI18n()
  const latest = useRef(props)
  useLayoutEffect(() => {
    latest.current = props
  })
  const pane = useRef<RustOutputPane | null>(null)
  const host = useMounted((parent) => {
    const mounted = shell.mountOutput(parent, latest.current.regional, {
      clear: () => latest.current.onClear(),
      remove: (id: string) => latest.current.onRemove(id),
      undoRemove: () => latest.current.onUndoRemove(),
      dismissRemoved: () => latest.current.onDismissRemoved(),
      addNote: (text: string) => latest.current.onAddNote(text),
      editNote: (id: string, text: string) => latest.current.onEditNote(id, text),
      update: (id: string) => latest.current.onUpdate(id),
      followChange: (follow: boolean) => latest.current.onFollowChange(follow),
      learnLink: (tool: string, lang: string) => (isLang(lang) ? learnLink(tool, lang) : undefined),
      formulaLink: (tool: string, lang: string) => (isLang(lang) ? formulaLink(tool, lang) : undefined),
    })
    pane.current = mounted
    const { entries, freshness, removedCount, follow } = latest.current
    mounted.setEntries(entries.map(toJson))
    mounted.setFreshness(JSON.stringify([...freshness]))
    mounted.setRemoved(removedCount)
    mounted.setFollow(follow)
    return {
      unmount: () => {
        pane.current = null
        mounted.free()
      },
    }
  })
  const { entries, freshness, removedCount, follow, regional, fromTop = 0 } = props
  useLayoutEffect(() => pane.current?.setEntries(entries.map(toJson)), [entries])
  useLayoutEffect(() => pane.current?.setFreshness(JSON.stringify([...freshness])), [freshness])
  useLayoutEffect(() => pane.current?.setRemoved(removedCount), [removedCount])
  useLayoutEffect(() => pane.current?.setFollow(follow), [follow])
  useLayoutEffect(() => pane.current?.setRegional(regional), [regional])
  useLayoutEffect(() => {
    if (fromTop) pane.current?.showFromTop()
  }, [fromTop])

  return <div className="shell-part" ref={host} />
}

export type { NoteEntry }
