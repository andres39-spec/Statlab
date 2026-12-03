import { useContext, useId, type ReactNode } from 'react'
import { Dialog } from '../app/Dialog'
import type { Regional } from '../data/regional'
import type { Range, Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { columnTitle } from './columns'
import { DialogHelpContext } from './dialogHelp'
import { ui } from '../i18n/strings'

/** A log line for the Results pane, kept in both languages. */
export interface LogText {
  text: Localized
  vars?: Record<string, string>
}

/** What every Data and Calc dialog receives. */
export interface ToolProps {
  title: string
  worksheet: Worksheet
  regional: Regional
  /** The worksheet selection when the tool was opened, to start from. */
  selection: Range
  /** Apply the change as one undo step and log it. */
  onApply: (change: (worksheet: Worksheet) => Worksheet, log: LogText) => void
  /** Log a result that leaves the worksheet as it is. */
  onReport: (log: LogText) => void
  onClose: () => void
}

/** The links in a dialog's footer to its tool's Learn article and formulas, each in a new tab. */
function HelpLinks() {
  const { t } = useI18n()
  const { learn, formulas } = useContext(DialogHelpContext)
  if (!learn && !formulas) return null
  const newTab = <span className="sr-only"> {t(ui.opensInNewTab)}</span>
  return (
    <p className="dialog__help">
      {learn && (
        <a href={learn.path} target="_blank" rel="noopener">
          {t(ui.dialogLearn)}
          {newTab}
        </a>
      )}
      {formulas && (
        <a href={formulas} target="_blank" rel="noopener">
          {t(ui.formulasLink)}
          {newTab}
        </a>
      )}
    </p>
  )
}

/** A dialog holding a form: Enter submits; the footer has the links to learn about the tool, then Cancel and OK. */
export function ToolDialog({
  title,
  onClose,
  onSubmit,
  canSubmit,
  wide = false,
  submitLabel,
  children,
}: {
  title: string
  onClose: () => void
  onSubmit: () => void
  canSubmit: boolean
  wide?: boolean
  /** The submit button's words, when OK would not say what it does. */
  submitLabel?: string
  children: ReactNode
}) {
  const { t } = useI18n()
  const formId = useId()
  return (
    <Dialog
      title={title}
      onClose={onClose}
      className={wide ? 'dialog--wide' : ''}
      focusField
      footer={
        <>
          <HelpLinks />
          <button type="button" className="button" onClick={onClose}>
            {t(ui.cancel)}
          </button>
          <button type="submit" form={formId} className="button button--primary" disabled={!canSubmit}>
            {submitLabel ?? t(ui.ok)}
          </button>
        </>
      }
    >
      <form
        id={formId}
        className="tool"
        onSubmit={(event) => {
          event.preventDefault()
          if (canSubmit) onSubmit()
        }}
      >
        {children}
      </form>
    </Dialog>
  )
}

/** A labelled control with an optional hint, linked for screen readers. */
export function Field({
  label,
  hint,
  className = '',
  children,
}: {
  label: string
  hint?: string
  className?: string
  children: (id: string, describedBy: string | undefined) => ReactNode
}) {
  const id = useId()
  const hintId = `${id}-hint`
  return (
    <div className={`field ${className}`}>
      <label htmlFor={id} className="field__label">
        {label}
      </label>
      {children(id, hint ? hintId : undefined)}
      {hint && (
        <span id={hintId} className="field__hint">
          {hint}
        </span>
      )}
    </div>
  )
}

/** One column from a list; -1 stands for "(none)" when `allowNone` is set. */
export function ColumnSelect({
  label,
  worksheet,
  columns,
  value,
  onChange,
  allowNone = false,
  hint,
}: {
  label: string
  worksheet: Worksheet
  columns: readonly number[]
  value: number
  onChange: (column: number) => void
  allowNone?: boolean
  hint?: string
}) {
  const { t } = useI18n()
  return (
    <Field label={label} hint={hint}>
      {(id, describedBy) => (
        <select id={id} aria-describedby={describedBy} value={value} onChange={(event) => onChange(Number(event.target.value))}>
          {allowNone && <option value={-1}>{t(ui.none)}</option>}
          {columns.map((index) => (
            <option key={index} value={index}>
              {columnTitle(worksheet, index)}
            </option>
          ))}
        </select>
      )}
    </Field>
  )
}

/** Several columns, as a native multi-select list. */
export function ColumnList({
  label,
  worksheet,
  columns,
  value,
  onChange,
  hint,
  invalid = false,
}: {
  label: string
  worksheet: Worksheet
  columns: readonly number[]
  value: readonly number[]
  onChange: (columns: number[]) => void
  /** In place of the usual "hold Ctrl to choose several". */
  hint?: string
  /** Marks the choice as one that cannot run, with the hint saying why. */
  invalid?: boolean
}) {
  const { t } = useI18n()
  return (
    <Field label={label} hint={hint ?? t(ui.severalHint)} className={invalid ? 'field--error' : ''}>
      {(id, describedBy) => (
        <select
          id={id}
          multiple
          aria-invalid={invalid || undefined}
          size={Math.min(8, Math.max(3, columns.length))}
          aria-describedby={describedBy}
          value={value.map(String)}
          onChange={(event) => onChange(Array.from(event.target.selectedOptions, (option) => Number(option.value)))}
        >
          {columns.map((index) => (
            <option key={index} value={index}>
              {columnTitle(worksheet, index)}
            </option>
          ))}
        </select>
      )}
    </Field>
  )
}

/** A short message in place of the form, when there is nothing to work on. */
export const Empty = ({ text }: { text: string }) => <p className="tool__empty">{text}</p>
