import { useMemo, type ComponentType } from 'react'
import { formulaLink } from '../app/formulaLinks'
import { learnLink } from '../app/learnLinks'
import type { CommandId } from '../app/menus'
import { useI18n } from '../i18n/context'
import { CalculatorTool } from './CalculatorTool'
import { ProbabilityTool, RandomDataTool } from './DistributionTools'
import { ChangeTypeTool, ExtractDateTool, PatternTool, RecodeTool, SortTool, StackTool, SubsetTool, UnstackTool } from './DataTools'
import { DialogHelpContext } from './dialogHelp'
import type { ToolProps } from './ToolDialog'

/** The Data and Calc commands that open a dialog, and the dialog each opens. */
const TOOLS = {
  'data.sort': SortTool,
  'data.subset': SubsetTool,
  'data.stack': StackTool,
  'data.unstack': UnstackTool,
  'data.recode': RecodeTool,
  'data.change-type': ChangeTypeTool,
  'data.extract-date': ExtractDateTool,
  'calc.calculator': CalculatorTool,
  'calc.patterned': PatternTool,
  'calc.random': RandomDataTool,
  'calc.distributions': ProbabilityTool,
} satisfies Partial<Record<CommandId, ComponentType<ToolProps>>>

export type ToolId = keyof typeof TOOLS

/** Shows one tool's dialog, with links to learn about it. The app loads this module, and the tools with it, on first use. */
export function ToolHost({ id, ...props }: ToolProps & { id: ToolId }) {
  const { lang } = useI18n()
  const Tool: ComponentType<ToolProps> = TOOLS[id]
  const help = useMemo(() => ({ learn: learnLink(id, lang), formulas: formulaLink(id, lang) }), [id, lang])
  return (
    <DialogHelpContext.Provider value={help}>
      <Tool {...props} />
    </DialogHelpContext.Provider>
  )
}
