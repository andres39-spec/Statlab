import { useLayoutEffect, useRef } from 'react'
import { formulaLink } from '../app/formulaLinks'
import { learnLink } from '../app/learnLinks'
import type { CommandId } from '../app/menus'
import { useI18n } from '../i18n/context'
import type { Lang } from '../i18n/i18n'
import { analysisRun } from './commands'
import type { AnalysisId, AnalysisProps } from './types'

export type { AnalysisId }

/**
 * Shows one analysis dialog, with links to learn about it. The dialogs are Rust's since R10
 * (crates/statlab-web/src/ui/analyses.rs and the *_dialogs.rs beside it); until the worksheet's
 * state moves into Rust, the page keeps it, and the dialog hands back its settings as JSON, in v1's
 * shapes, from which the page builds the run. It opens on the worksheet as it was when the command
 * was chosen, as a modal dialog keeps it.
 */
export function AnalysisHost({ id, title, worksheet, regional, selection, onRun, onClose }: AnalysisProps & { id: AnalysisId }) {
  const { shell } = useI18n()
  const latest = useRef({ onRun, onClose })
  useLayoutEffect(() => {
    latest.current = { onRun, onClose }
  })

  useLayoutEffect(() => {
    const mounted = shell.openTool(id, title, worksheet, regional, selection, {
      // eslint-disable-next-line @typescript-eslint/no-unsafe-argument -- the settings of `id`'s shape, as the Rust dialog wrote them
      run: (settings: string) => latest.current.onRun(analysisRun(id, worksheet, JSON.parse(settings), regional)),
      close: () => latest.current.onClose(),
      learnLink: (tool: CommandId, lang: Lang) => learnLink(tool, lang),
      formulaLink: (tool: CommandId, lang: Lang) => formulaLink(tool, lang),
    })
    return () => {
      mounted?.unmount()
      mounted?.free()
    }
    // Opens once: the dialog keeps what it was opened with, as v1's did while it was open.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  return null
}
