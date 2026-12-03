import type { FormulaError, FormulaErrorCode } from '../data/formula'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'

const MESSAGES: Record<FormulaErrorCode, Localized> = {
  empty: ui.formulaEmpty,
  unexpected: ui.formulaUnexpected,
  'unexpected-end': ui.formulaUnexpectedEnd,
  unclosed: ui.formulaUnclosed,
  'unterminated-text': ui.formulaUnterminated,
  'unknown-column': ui.formulaUnknownColumn,
  'unknown-function': ui.formulaUnknownFunction,
  arguments: ui.formulaArguments,
  'needs-numbers': ui.formulaNeedsNumbers,
  'needs-text': ui.formulaNeedsText,
  'needs-dates': ui.formulaNeedsDates,
  'cannot-compare': ui.formulaCannotCompare,
  'if-types': ui.formulaIfTypes,
  'reserved-name': ui.formulaReservedName,
  'unknown-name': ui.formulaUnknownName,
}

/** A formula error in words, with where it is: "There is no column named “Diametr”. (at character 1)" */
export function formulaMessage(error: FormulaError, t: (text: Localized, vars?: Record<string, string>) => string): string {
  const message = t(MESSAGES[error.code], { detail: error.detail ?? '' })
  return error.code === 'empty' ? message : t(ui.previewAt, { message, position: String(error.position + 1) })
}
