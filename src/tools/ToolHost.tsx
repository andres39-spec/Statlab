import { useLayoutEffect, useRef } from 'react'
import { formulaLink } from '../app/formulaLinks'
import { learnLink } from '../app/learnLinks'
import type { CommandId } from '../app/menus'
import type { Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import type { Lang } from '../i18n/i18n'
import type { LogText, ToolProps } from './ToolDialog'

/** The Data and Calc commands that open a dialog. */
const TOOL_IDS = [
  'data.sort',
  'data.subset',
  'data.stack',
  'data.unstack',
  'data.recode',
  'data.change-type',
  'data.extract-date',
  'calc.calculator',
  'calc.patterned',
  'calc.random',
  'calc.distributions',
] as const satisfies readonly CommandId[]

export type ToolId = (typeof TOOL_IDS)[number]

/**
 * Shows one tool's dialog, with links to learn about it. The dialogs are Rust's since R10
 * (crates/statlab-web/src/ui/tools.rs, data_tools.rs and calc_tools.rs); until the worksheet's
 * state moves into Rust, the page keeps it, and the dialog hands back its change as a function of
 * the worksheet. It opens on the worksheet as it was when the command was chosen, as a modal dialog
 * keeps it.
 */
export function ToolHost({ id, title, worksheet, regional, selection, onApply, onReport, onClose }: ToolProps & { id: ToolId }) {
  const { shell } = useI18n()
  const latest = useRef({ onApply, onReport, onClose })
  useLayoutEffect(() => {
    latest.current = { onApply, onReport, onClose }
  })

  useLayoutEffect(() => {
    const mounted = shell.openTool(id, title, worksheet, regional, selection, {
      apply: (change: (worksheet: Worksheet) => Worksheet, log: LogText) => latest.current.onApply(change, log),
      report: (log: LogText) => latest.current.onReport(log),
      close: () => latest.current.onClose(),
      learnLink: (tool: CommandId, lang: Lang) => learnLink(tool, lang),
      formulaLink: (tool: CommandId, lang: Lang) => formulaLink(tool, lang),
    })
    return () => {
      mounted.unmount()
      mounted.free()
    }
    // Opens once: the dialog keeps what it was opened with, as v1's did while it was open.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  return null
}
