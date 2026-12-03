import { formatValue } from '../data/format'
import type { Calculation, FormulaValue, FormulaVariables } from '../data/formula'
import type { Regional } from '../data/regional'

/**
 * The super calculator's memory: the lines worked out so far and the variables
 * they stored, including `ans`, the last answer. Kept in the browser between
 * visits; none of it touches the worksheet.
 */
export interface PadEntry {
  id: number
  input: string
  name: string | null
  value: FormulaValue
}

export interface PadState {
  entries: readonly PadEntry[]
  variables: FormulaVariables
}

export const EMPTY_PAD: PadState = { entries: [], variables: {} }
export const PAD_STORAGE_KEY = 'statlab.calculator'
/** The oldest lines go once the history is this long. */
export const MAX_ENTRIES = 200

/** Set a variable, replacing one whose name differs only in case. */
function withVariable(variables: FormulaVariables, name: string, value: FormulaValue): FormulaVariables {
  const rest = Object.entries(variables).filter(([key]) => key.toLowerCase() !== name.toLowerCase())
  return Object.fromEntries([...rest, [name, value]])
}

/** Add a worked-out line: it joins the history, sets `ans`, and stores its variable if it names one. */
export function addCalculation(state: PadState, input: string, { name, value }: Calculation): PadState {
  const id = (state.entries[state.entries.length - 1]?.id ?? 0) + 1
  const entries = [...state.entries, { id, input: input.trim(), name, value }].slice(-MAX_ENTRIES)
  const named = name === null ? state.variables : withVariable(state.variables, name, value)
  return { entries, variables: withVariable(named, 'ans', value) }
}

/** The text a Copy button puts on the clipboard: every value in full, one per line, ready to paste into a column. */
export const copyText = ({ type, values }: FormulaValue, regional: Regional): string =>
  values.map((value) => formatValue(value, type, regional)).join('\n')

const isValue = (value: unknown): value is FormulaValue => {
  if (typeof value !== 'object' || value === null) return false
  const { type, values, scalar } = value as Partial<FormulaValue>
  return (
    (type === 'numeric' || type === 'text' || type === 'date') &&
    typeof scalar === 'boolean' &&
    Array.isArray(values) &&
    values.every((v) => v === null || typeof v === 'string' || (typeof v === 'number' && Number.isFinite(v)))
  )
}

/** Read the saved pad, ignoring anything malformed. */
export function parsePad(text: string | null): PadState {
  if (!text) return EMPTY_PAD
  try {
    const data = JSON.parse(text) as { entries?: unknown; variables?: unknown }
    const entries = Array.isArray(data.entries)
      ? data.entries.filter(
          (e): e is PadEntry =>
            typeof e === 'object' &&
            e !== null &&
            typeof e.id === 'number' &&
            typeof e.input === 'string' &&
            (e.name === null || typeof e.name === 'string') &&
            isValue(e.value),
        )
      : []
    const variables =
      typeof data.variables === 'object' && data.variables !== null
        ? Object.fromEntries(Object.entries(data.variables).filter(([, value]) => isValue(value)))
        : {}
    return { entries: entries.slice(-MAX_ENTRIES), variables }
  } catch {
    return EMPTY_PAD
  }
}

export function loadPad(): PadState {
  try {
    return parsePad(localStorage.getItem(PAD_STORAGE_KEY))
  } catch {
    return EMPTY_PAD // Storage can be blocked (private windows, site policies).
  }
}

export function savePad(state: PadState): void {
  try {
    if (state.entries.length === 0 && Object.keys(state.variables).length === 0) localStorage.removeItem(PAD_STORAGE_KEY)
    else localStorage.setItem(PAD_STORAGE_KEY, JSON.stringify(state))
  } catch {
    // Full or blocked storage: the pad still works, it just won't be there next visit.
  }
}
