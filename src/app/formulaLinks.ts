import formulas from 'virtual:learn-formulas'
import type { Lang } from '../i18n/i18n'

/**
 * The section of the Learn formulas page that gives a tool's formulas, in the interface language
 * (or English), or undefined for a tool without formulas of its own. Only dialogs and results
 * import this, so the addresses load with them rather than with the app.
 */
export function formulaLink(toolId: string, lang: Lang): string | undefined {
  const forTool = formulas[toolId]
  return forTool?.[lang] ?? forTool?.en
}
