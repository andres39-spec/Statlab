import { useMemo, useState } from 'react'
import { columnLabel, displayNumber } from '../data/format'
import { evaluateFormula } from '../data/formula'
import {
  changeColumnType,
  extractDatePart,
  filterRows,
  parseRowList,
  patternedValues,
  recodeColumn,
  sortRows,
  stackColumns,
  storeColumn,
  unstackColumn,
  type DatePart,
  type RecodeRule,
  type SortKey,
} from '../data/operations'
import { parseNumber } from '../data/parse'
import { rowCount, usedColumnCount, type ColumnType } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import { plural, type Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formulaMessage } from './formulaMessages'
import { columnTitle, TYPE_LABELS, typeName, usedColumns } from './columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog, type ToolProps } from './ToolDialog'

const inside = (index: number, columns: readonly number[]) => (columns.includes(index) ? index : (columns[0] ?? 0))
const count = (n: number, lang: string) => new Intl.NumberFormat(lang).format(n)

// ---- Sort -------------------------------------------------------------------------------

export function SortTool({ title, worksheet, selection, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const columns = usedColumns(worksheet)
  const [chosen, setChosen] = useState<number[]>(columns)
  const [keys, setKeys] = useState<SortKey[]>([
    { column: inside(selection.left, columns), descending: false },
    { column: -1, descending: false },
    { column: -1, descending: false },
  ])
  const active = keys.filter((key) => key.column >= 0)
  const setKey = (i: number, key: Partial<SortKey>) => setKeys(keys.map((k, j) => (j === i ? { ...k, ...key } : k)))

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={columns.length > 0 && chosen.length > 0 && active.length > 0}
      onSubmit={() =>
        onApply((ws) => sortRows(ws, chosen, active), {
          text: plural(chosen.length, ui.logSortedOne, ui.logSorted),
          vars: {
            count: count(chosen.length, lang),
            keys: active.map((k) => `${columnTitle(worksheet, k.column)} ${k.descending ? '↓' : '↑'}`).join(', '),
          },
        })
      }
    >
      {columns.length === 0 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <ColumnList label={t(ui.sortColumns)} worksheet={worksheet} columns={columns} value={chosen} onChange={setChosen} />
          {keys.map((key, i) => (
            <div className="tool__row" key={i}>
              <ColumnSelect
                label={t(i === 0 ? ui.sortBy : ui.sortThenBy)}
                worksheet={worksheet}
                columns={columns}
                value={key.column}
                allowNone={i > 0}
                onChange={(column) => setKey(i, { column })}
              />
              <Field label={t(ui.order)}>
                {(id) => (
                  <select id={id} value={key.descending ? 'desc' : 'asc'} onChange={(event) => setKey(i, { descending: event.target.value === 'desc' })}>
                    <option value="asc">{t(ui.ascending)}</option>
                    <option value="desc">{t(ui.descending)}</option>
                  </select>
                )}
              </Field>
            </div>
          ))}
        </>
      )}
    </ToolDialog>
  )
}

// ---- Subset ------------------------------------------------------------------------------

export function SubsetTool({ title, worksheet, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const [keep, setKeep] = useState(true)
  const [byCondition, setByCondition] = useState(true)
  const [condition, setCondition] = useState('')
  const [rows, setRows] = useState('')
  const total = rowCount(worksheet)

  // Which rows the choice matches, or a message saying why it cannot be used yet.
  const match = useMemo((): { matches: (row: number) => boolean } | { problem: string } | null => {
    if (byCondition) {
      if (condition.trim() === '') return null
      const outcome = evaluateFormula(condition, worksheet)
      if ('error' in outcome) return { problem: formulaMessage(outcome.error, t) }
      if (outcome.result.type !== 'numeric') return { problem: t(ui.conditionNotLogical) }
      const values = outcome.result.values
      const at = (row: number) => (values.length === 1 ? values[0] : values[row])
      return { matches: (row) => typeof at(row) === 'number' && at(row) !== 0 }
    }
    if (rows.trim() === '') return null
    const list = parseRowList(rows)
    if (!list) return { problem: t(ui.badRowNumbers) }
    const set = new Set(list)
    return { matches: (row) => set.has(row) }
  }, [byCondition, condition, rows, worksheet, t])

  const kept = match && 'matches' in match ? Array.from({ length: total }, (_, row) => match.matches(row) === keep).filter(Boolean).length : null

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={kept !== null}
      onSubmit={() => {
        if (!match || !('matches' in match)) return
        onApply((ws) => filterRows(ws, (row) => match.matches(row) === keep), {
          text: ui.logSubset,
          vars: { kept: count(kept ?? 0, lang), total: count(total, lang) },
        })
      }}
    >
      {total === 0 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.subsetBy)}</legend>
            <label>
              <input type="radio" checked={byCondition} onChange={() => setByCondition(true)} />
              {t(ui.byCondition)}
            </label>
            <label>
              <input type="radio" checked={!byCondition} onChange={() => setByCondition(false)} />
              {t(ui.byRowNumbers)}
            </label>
          </fieldset>
          {byCondition ? (
            <Field label={t(ui.condition)} hint={t(ui.conditionHint)} className="field--wide">
              {(id, describedBy) => (
                <input id={id} data-autofocus aria-describedby={describedBy} className="tool__code" value={condition} spellCheck={false} onChange={(event) => setCondition(event.target.value)} />
              )}
            </Field>
          ) : (
            <Field label={t(ui.rowNumbers)} hint={t(ui.rowNumbersHint)} className="field--wide">
              {(id, describedBy) => <input id={id} aria-describedby={describedBy} value={rows} onChange={(event) => setRows(event.target.value)} />}
            </Field>
          )}
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.subsetAction)}</legend>
            <label>
              <input type="radio" checked={keep} onChange={() => setKeep(true)} />
              {t(ui.keepRows)}
            </label>
            <label>
              <input type="radio" checked={!keep} onChange={() => setKeep(false)} />
              {t(ui.deleteTheseRows)}
            </label>
          </fieldset>
          <p className="tool__preview" role="status">
            {match && 'problem' in match
              ? match.problem
              : kept !== null
                ? t(ui.subsetPreview, { kept: count(kept, lang), total: count(total, lang) })
                : ''}
          </p>
        </>
      )}
    </ToolDialog>
  )
}

// ---- Stack and unstack ---------------------------------------------------------------------

export function StackTool({ title, worksheet, regional, selection, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const columns = usedColumns(worksheet)
  const selected = columns.filter((i) => i >= selection.left && i <= selection.right)
  const [chosen, setChosen] = useState<number[]>(selected.length > 1 ? selected : columns)
  const [name, setName] = useState(t(ui.stackedDefault))
  const [keepSources, setKeepSources] = useState(true)
  const [sourcesName, setSourcesName] = useState(t(ui.sourcesDefault))
  const target = usedColumnCount(worksheet)

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length > 0}
      onSubmit={() =>
        onApply(
          (ws) => stackColumns(ws, chosen, { target, subscripts: keepSources ? target + 1 : null, names: [name, sourcesName] }, regional),
          { text: plural(chosen.length, ui.logStackedOne, ui.logStacked), vars: { count: count(chosen.length, lang), target: columnLabel(target) } },
        )
      }
    >
      {columns.length === 0 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <ColumnList label={t(ui.stackColumns)} worksheet={worksheet} columns={columns} value={chosen} onChange={setChosen} />
          <Field label={t(ui.stackedName)}>{(id) => <input id={id} value={name} onChange={(event) => setName(event.target.value)} />}</Field>
          <label className="field field--check">
            <input type="checkbox" checked={keepSources} onChange={(event) => setKeepSources(event.target.checked)} />
            <span>{t(ui.keepSources)}</span>
          </label>
          {keepSources && (
            <Field label={t(ui.sourcesName)}>{(id) => <input id={id} value={sourcesName} onChange={(event) => setSourcesName(event.target.value)} />}</Field>
          )}
        </>
      )}
    </ToolDialog>
  )
}

export function UnstackTool({ title, worksheet, regional, selection, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const columns = usedColumns(worksheet)
  const [values, setValues] = useState(inside(selection.left, columns))
  const [by, setBy] = useState(() => columns.find((i) => i !== values && worksheet.columns[i]?.type === 'text') ?? columns.find((i) => i !== values) ?? 0)
  const at = usedColumnCount(worksheet)

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={columns.length > 1 && values !== by}
      onSubmit={() => {
        const groups = unstackColumn(worksheet, values, by, at, regional).columns.length - at
        onApply((ws) => unstackColumn(ws, values, by, at, regional), {
          text: plural(groups, ui.logUnstackedOne, ui.logUnstacked),
          vars: { source: columnTitle(worksheet, values), count: count(groups, lang) },
        })
      }}
    >
      {columns.length < 2 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <ColumnSelect label={t(ui.unstackValues)} worksheet={worksheet} columns={columns} value={values} onChange={setValues} />
          <ColumnSelect label={t(ui.unstackBy)} hint={t(ui.unstackHint)} worksheet={worksheet} columns={columns} value={by} onChange={setBy} />
        </>
      )}
    </ToolDialog>
  )
}

// ---- Recode ------------------------------------------------------------------------------

export function RecodeTool({ title, worksheet, regional, selection, onApply, onClose }: ToolProps) {
  const { t } = useI18n()
  const columns = usedColumns(worksheet)
  const [column, setColumn] = useState(inside(selection.left, columns))
  const [rules, setRules] = useState<RecodeRule[]>([
    { from: '', to: '' },
    { from: '', to: '' },
    { from: '', to: '' },
  ])
  const [replace, setReplace] = useState(false)
  const active = rules.filter((rule) => rule.from.trim() !== '')
  const setRule = (i: number, rule: Partial<RecodeRule>) => setRules(rules.map((r, j) => (j === i ? { ...r, ...rule } : r)))

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={columns.length > 0 && active.length > 0}
      onSubmit={() => {
        const target = replace ? column : usedColumnCount(worksheet)
        const base = worksheet.columns[column]?.name || columnLabel(column)
        onApply(
          (ws) => {
            const { worksheet: recoded } = recodeColumn(ws, column, active, target, regional)
            if (replace) return recoded
            return storeColumn(recoded, target, { ...recoded.columns[target], name: `${base}_${t(ui.codedSuffix)}` })
          },
          { text: ui.logRecoded, vars: { source: columnTitle(worksheet, column), target: columnLabel(target) } },
        )
      }}
    >
      {columns.length === 0 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <ColumnSelect label={t(ui.fieldColumn)} worksheet={worksheet} columns={columns} value={column} onChange={setColumn} />
          <table className="tool__rules">
            <caption className="field__hint">{t(ui.recodeHint)}</caption>
            <thead>
              <tr>
                <th scope="col">{t(ui.recodeFrom)}</th>
                <th scope="col">{t(ui.recodeTo)}</th>
              </tr>
            </thead>
            <tbody>
              {rules.map((rule, i) => (
                <tr key={i}>
                  <td>
                    <input
                      aria-label={`${t(ui.recodeRule, { number: String(i + 1) })}: ${t(ui.recodeFrom)}`}
                      value={rule.from}
                      onChange={(event) => setRule(i, { from: event.target.value })}
                    />
                  </td>
                  <td>
                    <input
                      aria-label={`${t(ui.recodeRule, { number: String(i + 1) })}: ${t(ui.recodeTo)}`}
                      value={rule.to}
                      onChange={(event) => setRule(i, { to: event.target.value })}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <button type="button" className="button" onClick={() => setRules([...rules, { from: '', to: '' }])}>
            {t(ui.addRule)}
          </button>
          <fieldset className="field field--radios">
            <legend className="field__label">{t(ui.resultWhere)}</legend>
            <label>
              <input type="radio" checked={!replace} onChange={() => setReplace(false)} />
              {t(ui.inNewColumn)}
            </label>
            <label>
              <input type="radio" checked={replace} onChange={() => setReplace(true)} />
              {t(ui.replaceOriginal)}
            </label>
          </fieldset>
        </>
      )}
    </ToolDialog>
  )
}

// ---- Change data type -----------------------------------------------------------------------

export function ChangeTypeTool({ title, worksheet, regional, selection, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const columns = usedColumns(worksheet)
  const [column, setColumn] = useState(inside(selection.left, columns))
  const current = worksheet.columns[column]?.type ?? 'numeric'
  const [to, setTo] = useState<ColumnType>(current === 'text' ? 'numeric' : 'text')

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={columns.length > 0 && to !== current}
      onSubmit={() => {
        const { failed } = changeColumnType(worksheet, column, to, regional)
        onApply((ws) => changeColumnType(ws, column, to, regional).worksheet, {
          text: failed ? plural(failed, ui.logChangedTypeFailedOne, ui.logChangedTypeFailed) : ui.logChangedType,
          vars: { column: columnTitle(worksheet, column), type: typeName(to, t), failed: count(failed, lang) },
        })
      }}
    >
      {columns.length === 0 ? (
        <Empty text={t(ui.worksheetEmpty)} />
      ) : (
        <>
          <ColumnSelect
            label={t(ui.fieldColumn)}
            hint={t(ui.currentType, { type: typeName(current, t) })}
            worksheet={worksheet}
            columns={columns}
            value={column}
            onChange={setColumn}
          />
          <Field label={t(ui.changeTo)} hint={t(ui.changeTypeHint)}>
            {(id, describedBy) => (
              <select id={id} aria-describedby={describedBy} value={to} onChange={(event) => setTo(TYPE_LABELS.find(([v]) => v === event.target.value)?.[0] ?? 'text')}>
                {TYPE_LABELS.map(([value, text]) => (
                  <option key={value} value={value} disabled={value === current}>
                    {t(text)}
                  </option>
                ))}
              </select>
            )}
          </Field>
        </>
      )}
    </ToolDialog>
  )
}

// ---- Extract from date/time ------------------------------------------------------------------

const PART_LABELS: [DatePart, Localized][] = [
  ['year', ui.partYear],
  ['quarter', ui.partQuarter],
  ['month', ui.partMonth],
  ['day', ui.partDay],
  ['weekday', ui.partWeekday],
  ['week', ui.partWeek],
  ['hour', ui.partHour],
  ['minute', ui.partMinute],
  ['second', ui.partSecond],
  ['date', ui.partDate],
]

export function ExtractDateTool({ title, worksheet, selection, onApply, onClose }: ToolProps) {
  const { t } = useI18n()
  const columns = usedColumns(worksheet).filter((i) => worksheet.columns[i]?.type === 'date')
  const [column, setColumn] = useState(inside(selection.left, columns))
  const [part, setPart] = useState<DatePart>('year')

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={columns.length > 0}
      onSubmit={() => {
        const target = usedColumnCount(worksheet)
        const partIndex = PART_LABELS.findIndex(([value]) => value === part)
        const shortName = t(ui.partNames).split(',')[partIndex]
        const base = worksheet.columns[column]?.name || columnLabel(column)
        onApply(
          (ws) => {
            const extracted = extractDatePart(ws, column, part, target)
            return storeColumn(extracted, target, { ...extracted.columns[target], name: `${base}_${shortName}` })
          },
          {
            text: ui.logExtracted,
            vars: { part: t(PART_LABELS[partIndex][1]).toLowerCase(), source: columnTitle(worksheet, column), target: columnLabel(target) },
          },
        )
      }}
    >
      {columns.length === 0 ? (
        <Empty text={t(ui.noDateColumns)} />
      ) : (
        <>
          <ColumnSelect label={t(ui.fieldColumn)} worksheet={worksheet} columns={columns} value={column} onChange={setColumn} />
          <Field label={t(ui.extractPart)}>
            {(id) => (
              <select id={id} value={part} onChange={(event) => setPart(PART_LABELS.find(([v]) => v === event.target.value)?.[0] ?? 'year')}>
                {PART_LABELS.map(([value, text]) => (
                  <option key={value} value={value}>
                    {t(text)}
                  </option>
                ))}
              </select>
            )}
          </Field>
        </>
      )}
    </ToolDialog>
  )
}

// ---- Make patterned data ----------------------------------------------------------------------

export function PatternTool({ title, worksheet, regional, onApply, onClose }: ToolProps) {
  const { t, lang } = useI18n()
  const [fields, setFields] = useState({ first: '1', last: '10', step: '1', each: '1', list: '1' })
  const [name, setName] = useState('')
  const read = (text: string) => parseNumber(text, regional.decimal)
  const [first, last, step, each, list] = [fields.first, fields.last, fields.step, fields.each, fields.list].map(read)
  const pattern =
    first === null || last === null || step === null || each === null || list === null
      ? null
      : patternedValues({ first, last, step, eachTimes: each, listTimes: list })
  const target = usedColumnCount(worksheet)
  const sample = pattern ? pattern.slice(0, 12).map((x) => displayNumber(x, regional)).join(', ') + (pattern.length > 12 ? ', …' : '') : ''

  const input = (key: keyof typeof fields, label: Localized) => (
    <Field label={t(label)}>
      {(id) => <input id={id} inputMode="decimal" value={fields[key]} onChange={(event) => setFields({ ...fields, [key]: event.target.value })} />}
    </Field>
  )

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={pattern !== null}
      onSubmit={() => {
        if (!pattern) return
        onApply((ws) => storeColumn(ws, target, { name, type: 'numeric', values: pattern }), {
          text: plural(pattern.length, ui.logPatternOne, ui.logPattern),
          vars: { count: count(pattern.length, lang), target: columnLabel(target) },
        })
      }}
    >
      <div className="tool__row">
        {input('first', ui.patternFirst)}
        {input('last', ui.patternLast)}
        {input('step', ui.patternStep)}
      </div>
      <div className="tool__row">
        {input('each', ui.patternEach)}
        {input('list', ui.patternList)}
      </div>
      <Field label={t(ui.newColumnName)}>{(id) => <input id={id} value={name} onChange={(event) => setName(event.target.value)} />}</Field>
      <p className="tool__preview" role="status">
        {pattern ? t(plural(pattern.length, ui.patternPreviewOne, ui.patternPreview), { count: count(pattern.length, lang), sample }) : t(ui.patternInvalid)}
      </p>
    </ToolDialog>
  )
}
