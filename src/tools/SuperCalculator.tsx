import { useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { displayValue } from '../data/format'
import { calculate, type FormulaValue } from '../data/formula'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { plural } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { addCalculation, copyText, EMPTY_PAD, loadPad, savePad, type PadEntry, type PadState } from './calcPad'
import { formulaMessage } from './formulaMessages'

interface SuperCalculatorProps {
  worksheet: Worksheet
  regional: Regional
  /** Changes each time the calculator is asked for again (Ctrl+K), to bring focus back to its input. */
  focusRequest: number
  onClose: () => void
  /** Open the user guide at a section. */
  onOpenGuide: (section: string) => void
}

/** How many values of a column answer to show. */
const SAMPLE = 8

/**
 * Calc › Super calculator: a panel beside the worksheet for quick answers. Each
 * line is a formula in the Calculator's language, with probability functions,
 * variables (x = 2.5) and `ans`. It reads columns but never changes them, and
 * keeps its history and variables in the browser.
 */
export function SuperCalculator({ worksheet, regional, focusRequest, onClose, onOpenGuide }: SuperCalculatorProps) {
  const { t, lang } = useI18n()
  const titleId = useId()
  const inputId = useId()
  const previewId = useId()
  const hintId = useId()
  const variablesId = useId()
  const [pad, setPad] = useState<PadState>(loadPad)
  const [input, setInput] = useState('')
  /** Set once Enter is pressed on a line with an error, so the error is announced. */
  const [attempted, setAttempted] = useState(false)
  /** Position in the history while ↑ and ↓ bring back earlier lines, and the line being written before that. */
  const recall = useRef<{ index: number; draft: string } | null>(null)
  const [copied, setCopied] = useState<{ id: number; ok: boolean } | null>(null)
  const field = useRef<HTMLInputElement>(null)
  const log = useRef<HTMLDivElement>(null)
  const caret = useRef<number | null>(null)

  const outcome = useMemo(
    () => (input.trim() === '' ? null : calculate(input, worksheet, pad.variables)),
    [input, worksheet, pad.variables],
  )

  useEffect(() => savePad(pad), [pad])

  // Focus the input on opening and whenever the calculator is asked for again; give focus back on closing.
  useEffect(() => {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
    return () => {
      if (previous?.isConnected && !previous.closest('.calcpad')) previous.focus()
    }
  }, [])
  useEffect(() => field.current?.focus(), [focusRequest])

  // Keep the newest answer in view.
  useEffect(() => {
    if (log.current) log.current.scrollTop = log.current.scrollHeight
  }, [pad.entries.length])

  useEffect(() => {
    if (!copied) return
    const timer = setTimeout(() => setCopied(null), 2000)
    return () => clearTimeout(timer)
  }, [copied])

  useLayoutEffect(() => {
    const at = caret.current
    if (at === null || !field.current) return
    caret.current = null
    field.current.focus()
    field.current.setSelectionRange(at, at)
  }, [input])

  const number = (count: number) => new Intl.NumberFormat(lang).format(count)
  const show = (value: FormulaValue) => {
    if (value.scalar) return displayValue(value.values[0] ?? null, value.type, regional)
    const sample = value.values
      .slice(0, SAMPLE)
      .map((v) => displayValue(v, value.type, regional) || '""')
      .join(', ')
    return t(plural(value.values.length, ui.padValueOne, ui.padValues), {
      count: number(value.values.length),
      sample: value.values.length > SAMPLE ? `${sample}, …` : sample,
    })
  }
  const showShort = (value: FormulaValue) =>
    value.scalar ? show(value) : t(plural(value.values.length, ui.padColumnOne, ui.padColumn), { count: number(value.values.length) })

  const edit = (text: string) => {
    setInput(text)
    setAttempted(false)
    recall.current = null
  }

  const submit = () => {
    if (!outcome) return
    if ('error' in outcome) {
      setAttempted(true)
      return
    }
    setPad((current) => addCalculation(current, input, outcome.calculation))
    edit('')
  }

  const browse = (step: -1 | 1) => {
    const { entries } = pad
    if (entries.length === 0) return
    const at = recall.current ?? { index: entries.length, draft: input }
    const index = Math.min(Math.max(at.index + step, 0), entries.length)
    recall.current = index === entries.length ? null : { index, draft: at.draft }
    setInput(index === entries.length ? at.draft : entries[index].input)
    setAttempted(false)
  }

  const insert = (text: string) => {
    const start = field.current?.selectionStart ?? input.length
    const end = field.current?.selectionEnd ?? input.length
    caret.current = start + text.length
    edit(input.slice(0, start) + text + input.slice(end))
  }

  const copy = async (entry: PadEntry) => {
    try {
      await navigator.clipboard.writeText(copyText(entry.value, regional))
      setCopied({ id: entry.id, ok: true })
    } catch {
      setCopied({ id: entry.id, ok: false })
    }
  }

  const error = outcome && 'error' in outcome ? formulaMessage(outcome.error, t) : null
  const preview = outcome && 'calculation' in outcome ? `= ${show(outcome.calculation.value)}` : (error ?? '')
  const variables = Object.entries(pad.variables).sort(([a], [b]) => (a === 'ans' ? -1 : b === 'ans' ? 1 : a.localeCompare(b)))

  return (
    <aside
      className="pane calcpad"
      aria-labelledby={titleId}
      onKeyDown={(event) => {
        if (event.key === 'Escape' && !event.defaultPrevented) {
          event.preventDefault()
          onClose()
        }
      }}
    >
      <header className="pane__header">
        <h2 id={titleId} className="pane__title">
          {t(ui.superCalculator)}
        </h2>
        <button
          type="button"
          className="pane__action"
          aria-label={t(ui.padClearLabel)}
          disabled={pad.entries.length === 0 && variables.length === 0}
          onClick={() => {
            setPad(EMPTY_PAD)
            field.current?.focus()
          }}
        >
          {t(ui.padClear)}
        </button>
        <button type="button" className="calcpad__close" aria-label={t(ui.padClose)} onClick={onClose}>
          ×
        </button>
      </header>

      <div ref={log} className="pane__body calcpad__body">
        <div role="log" aria-label={t(ui.padHistory)} className="calcpad__log">
          {pad.entries.length === 0 ? (
            <p className="output__empty">{t(ui.padEmpty)}</p>
          ) : (
            <ol className="calcpad__entries">
              {pad.entries.map((entry) => (
                <li key={entry.id} className="calcpad__entry">
                  <code className="calcpad__line">{entry.input}</code>
                  <div className="calcpad__answer">
                    <span className="calcpad__value">= {show(entry.value)}</span>
                    <button
                      type="button"
                      className="calcpad__copy"
                      aria-label={t(ui.padCopyLabel, { input: entry.input })}
                      onClick={() => void copy(entry)}
                    >
                      {copied?.id === entry.id && copied.ok ? t(ui.padCopied) : t(ui.padCopy)}
                    </button>
                  </div>
                </li>
              ))}
            </ol>
          )}
        </div>

        {variables.length > 0 && (
          <section className="calcpad__variables" aria-labelledby={variablesId}>
            <h3 id={variablesId} className="calcpad__heading">
              {t(ui.padVariables)}
            </h3>
            <ul className="calcpad__vars">
              {variables.map(([name, value]) => (
                <li key={name} className="calcpad__var">
                  <button type="button" className="calcpad__name" aria-label={`${t(ui.insert)} ${name}`} onClick={() => insert(name)}>
                    {name}
                  </button>
                  <span className="calcpad__var-value"> = {showShort(value)}</span>
                </li>
              ))}
            </ul>
          </section>
        )}
      </div>

      <form
        className="calcpad__form"
        onSubmit={(event) => {
          event.preventDefault()
          submit()
        }}
      >
        <label htmlFor={inputId} className="field__label">
          {t(ui.padExpression)}
        </label>
        <input
          ref={field}
          id={inputId}
          className="calcpad__input tool__code"
          aria-describedby={`${previewId} ${hintId}`}
          aria-invalid={attempted && error !== null}
          spellCheck={false}
          autoCapitalize="off"
          autoComplete="off"
          enterKeyHint="done"
          value={input}
          onChange={(event) => edit(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
              event.preventDefault()
              browse(event.key === 'ArrowUp' ? -1 : 1)
            }
          }}
        />
        {attempted && error ? (
          <p id={previewId} className="calcpad__preview tool__preview--error" role="alert">
            {error}
          </p>
        ) : (
          <p id={previewId} className={`calcpad__preview${error ? ' calcpad__preview--muted' : ''}`}>
            {preview}
          </p>
        )}
        <p id={hintId} className="field__hint">
          {t(ui.padHint)}{' '}
          <button type="button" className="link-button" onClick={() => onOpenGuide('formulas')}>
            {t(ui.padReference)}
          </button>
        </p>
      </form>

      <p className="sr-only" role="status">
        {copied ? t(copied.ok ? ui.padCopied : ui.padCopyFailed) : ''}
      </p>
    </aside>
  )
}
