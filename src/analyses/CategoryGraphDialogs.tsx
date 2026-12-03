// Graph › Bar chart and Pie chart: counts, totals or other statistics by category.
import { useState } from 'react'
import { parseNumber } from '../data/parse'
import type { Worksheet } from '../data/worksheet'
import type { Localized } from '../i18n/i18n'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, Field, ToolDialog } from '../tools/ToolDialog'
import { ADDITIVE_STATS, BAR_STATS, MAX_NAMED_SLICES, type BarLayout, type BarPercent, type BarSource, type BarStat, type CategoryOrder, type PieLabels, type PieSource } from './categoryGraphsResult'
import { analysisRun, MAX_BAR_VARIABLES, MAX_PIES, validBarChart } from './commands'
import { variableName } from './descriptive'
import { groupCount, numericColumns } from './dialogColumns'
import { Radios } from './RelationGraphDialogs'
import type { AnalysisProps } from './types'

/** The most pies a By column may ask for. */
export const MAX_PIE_GROUPS = 24

const STAT_LABELS: Record<BarStat, Localized> = {
  sum: dialogs.barStatSum,
  mean: dialogs.barStatMean,
  median: dialogs.barStatMedian,
  minimum: dialogs.barStatMinimum,
  maximum: dialogs.barStatMaximum,
  stdev: dialogs.barStatStdev,
  count: dialogs.barStatCount,
  missing: dialogs.barStatMissing,
}

const ORDERS: { value: CategoryOrder; label: Localized }[] = [
  { value: 'alphabetical', label: dialogs.categoryOrderAlphabetical },
  { value: 'worksheet', label: dialogs.categoryOrderWorksheet },
  { value: 'increasing', label: dialogs.categoryOrderIncreasing },
  { value: 'decreasing', label: dialogs.categoryOrderDecreasing },
]

/** A choice from a short list, as a drop-down. */
function Choice<T extends string>({ label, options, value, onChange, hint }: { label: string; options: { value: T; label: Localized }[]; value: T; onChange: (value: T) => void; hint?: string }) {
  const { t } = useI18n()
  return (
    <Field label={label} hint={hint}>
      {(id, describedBy) => (
        <select id={id} aria-describedby={describedBy} value={value} onChange={(event) => onChange(event.target.value as T)}>
          {options.map((option) => (
            <option key={option.value} value={option.value}>
              {t(option.label)}
            </option>
          ))}
        </select>
      )}
    </Field>
  )
}

/** The columns selected in the worksheet. */
const selectedColumns = (worksheet: Worksheet, selection: AnalysisProps['selection']) => usedColumns(worksheet).filter((index) => index >= selection.left && index <= selection.right)
const isText = (worksheet: Worksheet, index: number) => worksheet.columns[index]?.type === 'text'

/** Graph › Bar chart. */
export function BarChartDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const used = usedColumns(worksheet)
  const numeric = numericColumns(worksheet)
  const selected = selectedColumns(worksheet, selection)
  // Selected numbers start as a table of values, by the first text column; otherwise count the
  // selected (or first) text column.
  const selectedNumbers = selected.filter((index) => numeric.includes(index))
  const firstText = selected.find((index) => isText(worksheet, index)) ?? used.find((index) => isText(worksheet, index))
  const [bars, setBars] = useState<BarSource>(selectedNumbers.length > 0 ? 'table' : 'counts')
  const [ys, setYs] = useState<number[]>(selectedNumbers.slice(0, MAX_BAR_VARIABLES))
  const [stat, setStat] = useState<BarStat>('mean')
  const [first, setFirst] = useState(firstText ?? (selectedNumbers.length ? -1 : (selected[0] ?? used[0] ?? -1)))
  const [second, setSecond] = useState(-1)
  const [layout, setLayout] = useState<BarLayout>('cluster')
  const [percent, setPercent] = useState<BarPercent>('none')
  const [order, setOrder] = useState<CategoryOrder>('alphabetical')
  const [labels, setLabels] = useState(false)

  const counts = bars === 'counts'
  const chosenYs = counts ? [] : ys.filter((index) => numeric.includes(index) && index !== first && index !== second)
  const severalYs = chosenYs.length > 1
  const groups = severalYs ? -1 : second
  const categories = [first, groups].filter((index) => index >= 0)
  const twoLevels = categories.length === 2 || (severalYs && (first >= 0 || bars === 'table'))
  const adds = bars !== 'function' || ADDITIVE_STATS.includes(stat)
  const shownPercent: BarPercent = !adds || (percent === 'category' && !twoLevels) ? 'none' : percent
  const tooManyYs = chosenYs.length > MAX_BAR_VARIABLES
  const groupValues = groupCount(worksheet, groups)
  const tooManyGroups = groupValues > MAX_NAMED_SLICES
  const settings = { bars, ys: chosenYs, stat, categories, layout, percent: shownPercent, order, labels }
  const ready = (counts ? first >= 0 : chosenYs.length > 0) && !tooManyYs && !tooManyGroups && validBarChart(settings)

  const percentOptions: { value: BarPercent; label: Localized }[] = [
    { value: 'none', label: dialogs.barPercentNone },
    ...(adds ? [{ value: 'total' as const, label: dialogs.barPercentTotal }] : []),
    ...(adds && twoLevels ? [{ value: 'category' as const, label: dialogs.barPercentCategory }] : []),
  ]
  const max = String(MAX_BAR_VARIABLES)
  return (
    <ToolDialog title={title} onClose={onClose} wide canSubmit={ready} onSubmit={() => onRun(analysisRun('graph.bar', worksheet, settings, regional))}>
      {used.length === 0 ? (
        <Empty text={t(dialogs.qtNoColumns)} />
      ) : (
        <>
          <Radios
            name="bar-shows"
            label={t(dialogs.barShows)}
            options={[
              { value: 'counts', label: dialogs.barCounts },
              { value: 'function', label: dialogs.barFunction },
              { value: 'table', label: dialogs.barTable },
            ]}
            value={bars}
            onChange={setBars}
          />
          {!counts &&
            (numeric.length === 0 ? (
              <Empty text={t(dialogs.analysisNoNumeric)} />
            ) : (
              <>
                <ColumnList
                  label={t(bars === 'table' ? dialogs.barValues : dialogs.analysisVariables)}
                  worksheet={worksheet}
                  columns={numeric.filter((index) => index !== first && index !== second)}
                  value={chosenYs}
                  onChange={setYs}
                  hint={tooManyYs ? t(dialogs.barTooManyVariables, { max }) : t(bars === 'table' ? dialogs.barValuesHint : dialogs.barVariablesHint, { max })}
                  invalid={tooManyYs}
                />
                {bars === 'function' && <Choice label={t(dialogs.barStat)} options={BAR_STATS.map((value) => ({ value, label: STAT_LABELS[value] }))} value={stat} onChange={setStat} />}
              </>
            ))}
          <ColumnSelect
            label={t(dialogs.barCategory)}
            worksheet={worksheet}
            columns={used.filter((index) => !chosenYs.includes(index) && index !== second)}
            value={first}
            onChange={setFirst}
            allowNone={!counts}
            hint={t(counts ? dialogs.barCategoryHint : bars === 'table' ? dialogs.barCategoryRows : dialogs.barCategoryOptional)}
          />
          {!severalYs && (first >= 0 || counts) && (
            <ColumnSelect
              label={t(dialogs.barGroups)}
              worksheet={worksheet}
              columns={used.filter((index) => !chosenYs.includes(index) && index !== first)}
              value={second}
              onChange={setSecond}
              allowNone
              hint={tooManyGroups ? t(dialogs.barTooManyGroups, { name: variableName(worksheet, groups), count: String(groupValues), max: String(MAX_NAMED_SLICES) }) : t(dialogs.barGroupsHint)}
            />
          )}
          {severalYs && <p className="field__hint">{t(dialogs.barGroupsYs)}</p>}
          {twoLevels && (
            <Radios
              name="bar-layout"
              label={t(dialogs.barLayout)}
              options={[
                { value: 'cluster', label: dialogs.barCluster },
                { value: 'stack', label: dialogs.barStack },
              ]}
              value={layout}
              onChange={setLayout}
            />
          )}
          <Choice label={t(dialogs.barPercent)} options={percentOptions} value={shownPercent} onChange={setPercent} hint={adds ? undefined : t(dialogs.barPercentHint)} />
          <Choice label={t(dialogs.categoryOrder)} options={ORDERS} value={order} onChange={setOrder} />
          <label className="field field--check">
            <input type="checkbox" checked={labels} onChange={(event) => setLabels(event.target.checked)} />
            <span>{t(dialogs.barLabels)}</span>
          </label>
        </>
      )}
    </ToolDialog>
  )
}

/** Graph › Pie chart. */
export function PieChartDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const used = usedColumns(worksheet)
  const numeric = numericColumns(worksheet)
  const selected = selectedColumns(worksheet, selection)
  const selectedNumbers = selected.filter((index) => numeric.includes(index))
  const firstText = selected.find((index) => isText(worksheet, index)) ?? used.find((index) => isText(worksheet, index))
  // Selected numbers start as a table of values labelled by the first text column.
  const [pies, setPies] = useState<PieSource>(selectedNumbers.length > 0 && firstText !== undefined ? 'table' : 'counts')
  const [columns, setColumns] = useState<number[]>(() =>
    selectedNumbers.length > 0 && firstText !== undefined ? selectedNumbers.slice(0, MAX_PIES) : [firstText ?? selected[0] ?? used[0]].filter((index) => index !== undefined),
  )
  const [labelColumn, setLabelColumn] = useState(firstText ?? -1)
  const [by, setBy] = useState(-1)
  const [order, setOrder] = useState<CategoryOrder>('decreasing')
  const [combine, setCombine] = useState(false)
  const [combineText, setCombineText] = useState('5')
  const [labels, setLabels] = useState<PieLabels>('percent')

  const table = pies === 'table'
  const choices = (table ? numeric : used).filter((index) => index !== by && (!table || index !== labelColumn))
  const chosen = columns.filter((index) => choices.includes(index))
  const tooMany = chosen.length > MAX_PIES
  const groups = groupCount(worksheet, by)
  const tooManyGroups = groups > MAX_PIE_GROUPS
  const percent = parseNumber(combineText, regional.decimal)
  const combineOk = !combine || (percent !== null && percent > 0 && percent < 100)
  const ready = chosen.length > 0 && !tooMany && !tooManyGroups && combineOk && (!table || labelColumn >= 0)
  const max = String(MAX_PIES)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      wide
      canSubmit={ready}
      onSubmit={() =>
        onRun(analysisRun('graph.pie', worksheet, { pies, columns: chosen, categories: table ? labelColumn : -1, by, order, combine: combine ? percent : null, labels }, regional))
      }
    >
      {used.length === 0 ? (
        <Empty text={t(dialogs.qtNoColumns)} />
      ) : (
        <>
          <Radios
            name="pie-shows"
            label={t(dialogs.pieShows)}
            options={[
              { value: 'counts', label: dialogs.barCounts },
              { value: 'table', label: dialogs.barTable },
            ]}
            value={pies}
            onChange={setPies}
          />
          {table && numeric.length === 0 ? (
            <Empty text={t(dialogs.analysisNoNumeric)} />
          ) : (
            <ColumnList
              label={t(table ? dialogs.barValues : dialogs.pieColumns)}
              worksheet={worksheet}
              columns={choices}
              value={chosen}
              onChange={setColumns}
              hint={tooMany ? t(dialogs.pieTooManyColumns, { max }) : t(table ? dialogs.pieValuesHint : dialogs.pieColumnsHint, { max })}
              invalid={tooMany}
            />
          )}
          {table && (
            <ColumnSelect
              label={t(dialogs.pieLabelColumn)}
              worksheet={worksheet}
              columns={used.filter((index) => !chosen.includes(index) && index !== by)}
              value={labelColumn}
              onChange={setLabelColumn}
              allowNone
              hint={t(dialogs.pieLabelColumnHint)}
            />
          )}
          <ColumnSelect
            label={t(dialogs.qtBy)}
            worksheet={worksheet}
            columns={used.filter((index) => !chosen.includes(index) && index !== labelColumn)}
            value={by}
            onChange={setBy}
            allowNone
            hint={tooManyGroups ? t(dialogs.pieTooManyGroups, { name: variableName(worksheet, by), count: String(groups), max: String(MAX_PIE_GROUPS) }) : t(dialogs.pieByHint)}
          />
          <Choice label={t(dialogs.categoryOrder)} options={ORDERS} value={order} onChange={setOrder} />
          <fieldset className="field field--radios">
            <label>
              <input type="checkbox" checked={combine} onChange={(event) => setCombine(event.target.checked)} />
              {t(dialogs.pieCombine)}
            </label>
            {combine && (
              <Field label={t(dialogs.pieCombineUnder)} hint={combineOk ? t(dialogs.pieCombineHint) : t(dialogs.qtCombineInvalid)} className={`field--nested${combineOk ? '' : ' field--error'}`}>
                {(id, describedBy) => (
                  <input id={id} inputMode="decimal" aria-describedby={describedBy} aria-invalid={combineOk ? undefined : true} value={combineText} onChange={(event) => setCombineText(event.target.value)} />
                )}
              </Field>
            )}
          </fieldset>
          <Choice
            label={t(dialogs.pieLabels)}
            options={[
              { value: 'percent', label: dialogs.pieLabelsPercent },
              { value: 'count', label: dialogs.pieLabelsCount },
              { value: 'both', label: dialogs.pieLabelsBoth },
            ]}
            value={labels}
            onChange={setLabels}
          />
        </>
      )}
    </ToolDialog>
  )
}
