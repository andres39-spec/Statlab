// A command's name as its dialog, its results and the log give it: the menu label without its "…".
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { allLeaves, type CommandId } from './menus'

const LEAVES = new Map(allLeaves())
/** Titles for commands whose menu label only makes sense inside its submenu. */
const TITLES: Partial<Record<CommandId, Localized>> = { 'stat.quality.capability.normal': ui.capNormalTitle }

export function commandTitle(id: CommandId): Localized {
  const label = TITLES[id] ?? LEAVES.get(id)?.label ?? { en: id, es: id }
  return { en: label.en.replace(/…$/, ''), es: label.es.replace(/…$/, '') }
}
