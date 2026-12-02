import { useLayoutEffect, useMemo, useRef, useState } from 'react'
import { columnLabel, displayValue } from '../data/format'
import { evaluateFormula, FORMULA_FUNCTIONS } from '../data/formula'
import { storeColumn } from '../data/operations'
import { usedColumnCount } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { plural } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formulaMessage } from './formulaMessages'
import { columnReference, columnTitle, typeLabel, usedColumns } from './columns'
import { Field, ToolDialog, type ToolProps } from './ToolDialog'

const FUNCTIONS = [...FORMULA_FUNCTIONS].sort()
const NEW = -1

/** Calc › Calculator: a formula over columns, stored in a new or existing column. */
export function CalculatorTool({ title, worksheet, regional, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const columns = usedColumns(worksheet)
  const nextColumn = usedColumnCount(worksheet)
  const [formula, setFormula] = useState('')
  const [store, setStore] = useState(NEW)
  const [name, setName] = useState('')
  const [pickColumn, setPickColumn] = useState(columns[0] ?? 0)
  const [pickFunction, setPickFunction] = useState('MEAN')
  const editor = useRef<HTMLTextAreaElement>(null)
  /** Where to put the caret after an insertion, once React has rendered the new text. */
  const caret = useRef<number | null>(null)

  const outcome = useMemo(() => (formula.trim() === '' ? null : evaluateFormula(formula, worksheet)), [formula, worksheet])

  useLayoutEffect(() => {
    const at = caret.current
    if (at === null || !editor.current) return
    caret.current = null
    editor.current.focus()
    editor.current.setSelectionRange(at, at)
  }, [formula])

  const insert = (text: string) => {
    const field = editor.current
    const start = field?.selectionStart ?? formula.length
    const end = field?.selectionEnd ?? formula.length
    caret.current = start + text.length
    setFormula(formula.slice(0, start) + text + formula.slice(end))
  }

  const preview = (() => {
    if (!outcome) return ''
    if ('error' in outcome) return formulaMessage(outcome.error, t)
    const { type, values } = outcome.result
    const sample = values
      .slice(0, 8)
      .map((value) => displayValue(value, type, regional) || '""')
      .join(', ')
    return t(plural(values.length, ui.previewValue, ui.previewValues), {
      type: typeLabel(type, t),
      count: new Intl.NumberFormat(lang).format(values.length),
      sample: values.length > 8 ? `${sample}, …` : sample,
    })
  })()
  const valid = outcome !== null && 'result' in outcome

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={valid}
      onSubmit={() => {
        if (!outcome || !('result' in outcome)) return
        const target = store === NEW ? nextColumn : store
        const { type, values } = outcome.result
        onApply(
          (ws) => storeColumn(ws, target, { name: store === NEW ? name.trim() : (ws.columns[target]?.name ?? ''), type, values }),
          { text: ui.logCalculated, vars: { formula: formula.trim(), target: columnLabel(target) } },
        )
      }}
    >
      <div className="tool__row">
        <Field label={t(ui.storeIn)}>
          {(id) => (
            <select id={id} value={store} onChange={(event) => setStore(Number(event.target.value))}>
              <option value={NEW}>{t(ui.newColumn, { label: columnLabel(nextColumn) })}</option>
              {columns.map((index) => (
                <option key={index} value={index}>
                  {columnTitle(worksheet, index)}
                </option>
              ))}
            </select>
          )}
        </Field>
        {store === NEW && (
          <Field label={t(ui.newColumnName)}>{(id) => <input id={id} value={name} onChange={(event) => setName(event.target.value)} />}</Field>
        )}
      </div>

      <Field label={t(ui.formula)} hint={t(ui.formulaHint)} className="field--wide">
        {(id, describedBy) => (
          <textarea
            id={id}
            ref={editor}
            data-autofocus
            aria-describedby={describedBy}
            className="tool__code"
            rows={3}
            spellCheck={false}
            autoCapitalize="off"
            autoComplete="off"
            value={formula}
            onChange={(event) => setFormula(event.target.value)}
            onKeyDown={(event) => {
              // Enter runs the formula, as in the other dialogs; Shift+Enter starts a new line.
              if (event.key === 'Enter' && !event.shiftKey && !event.nativeEvent.isComposing) {
                event.preventDefault()
                event.currentTarget.form?.requestSubmit()
              }
            }}
          />
        )}
      </Field>

      <div className="tool__row">
        {columns.length > 0 && (
          <div className="tool__insert">
            <Field label={t(ui.insertColumn)}>
              {(id) => (
                <select id={id} value={pickColumn} onChange={(event) => setPickColumn(Number(event.target.value))}>
                  {columns.map((index) => (
                    <option key={index} value={index}>
                      {columnTitle(worksheet, index)}
                    </option>
                  ))}
                </select>
              )}
            </Field>
            <button
              type="button"
              className="button"
              aria-label={`${t(ui.insert)} ${columnTitle(worksheet, pickColumn)}`}
              onClick={() => insert(columnReference(worksheet, pickColumn))}
            >
              {t(ui.insert)}
            </button>
          </div>
        )}
        <div className="tool__insert">
          <Field label={t(ui.insertFunction)}>
            {(id) => (
              <select id={id} value={pickFunction} onChange={(event) => setPickFunction(event.target.value)}>
                {FUNCTIONS.map((fn) => (
                  <option key={fn} value={fn}>
                    {fn}
                  </option>
                ))}
              </select>
            )}
          </Field>
          <button type="button" className="button" aria-label={`${t(ui.insert)} ${pickFunction}`} onClick={() => insert(`${pickFunction}(`)}>
            {t(ui.insert)}
          </button>
        </div>
      </div>

      <div className="tool__preview-box">
        <span className="field__label">{t(ui.preview)}</span>
        <p className={`tool__preview${outcome && 'error' in outcome ? ' tool__preview--error' : ''}`} role="status">
          {preview}
        </p>
      </div>
    </ToolDialog>
  )
}
