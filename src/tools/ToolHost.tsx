import type { ComponentType } from 'react'
import type { CommandId } from '../app/menus'
import { CalculatorTool } from './CalculatorTool'
import { ProbabilityTool, RandomDataTool } from './DistributionTools'
import { ChangeTypeTool, ExtractDateTool, PatternTool, RecodeTool, SortTool, StackTool, SubsetTool, UnstackTool } from './DataTools'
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

/** Shows one tool's dialog. The app loads this module, and the tools with it, on first use. */
export function ToolHost({ id, ...props }: ToolProps & { id: ToolId }) {
  const Tool: ComponentType<ToolProps> = TOOLS[id]
  return <Tool {...props} />
}
