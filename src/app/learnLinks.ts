import links from 'virtual:learn-links'
import type { Lang } from '../i18n/i18n'

/** The Learn article about a menu tool, in the interface language (or English if it has none). */
export function learnLink(toolId: string, lang: Lang): { path: string; title: string } | undefined {
  const forTool = links[toolId]
  return forTool?.[lang] ?? forTool?.en
}
