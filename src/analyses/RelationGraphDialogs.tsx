// Graph › Scatterplot, Matrix plot and Bubble plot: graphs of two or more numeric columns against
// each other, optionally marked by the groups of another column.
import { useState, type ReactNode } from 'react'
import type { Localized } from '../i18n/i18n'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { usedColumns } from '../tools/columns'
import { ColumnList, ColumnSelect, Empty, ToolDialog } from '../tools/ToolDialog'
import { variableName } from './descriptive'
import { groupCount, initialColumns, numericColumns } from './dialogColumns'
import { bubbleScript, matrixScript, MAX_BUBBLE_GROUPS, MAX_GROUPS, MAX_MATRIX, readBubble, readMatrix, readScatter, scatterScript } from './relationGraphs'
import type { ScatterLine } from './relationGraphsResult'
import type { AnalysisProps } from './types'

/** Radio buttons for one of a few choices. */
function Radios<T extends string>({ name, label, options, value, onChange }: { name: string; label: string; options: { value: T; label: Localized }[]; value: T; onChange: (value: T) => void }) {
  const { t } = useI18n()
  return (
    <fieldset className="field field--radios">
      <legend className="field__label">{label}</legend>
      {options.map((option) => (
        <label key={option.value}>
          <input type="radio" name={name} checked={value === option.value} onChange={() => onChange(option.value)} />
          {t(option.label)}
        </label>
      ))}
    </fieldset>
  )
}

/** The group column, with its limit on the number of groups. */
function GroupSelect({ worksheet, exclude, value, onChange, max, hint }: Pick<AnalysisProps, 'worksheet'> & { exclude: readonly number[]; value: number; onChange: (column: number) => void; max: number; hint: string }) {
  const { t } = useI18n()
  const groups = groupCount(worksheet, value)
  return (
    <ColumnSelect
      label={t(dialogs.graphGroups)}
      worksheet={worksheet}
      columns={usedColumns(worksheet).filter((index) => !exclude.includes(index))}
      value={value}
      onChange={onChange}
      allowNone
      hint={groups > max ? t(dialogs.graphTooManyGroups, { name: variableName(worksheet, value), count: String(groups), max: String(max) }) : hint}
    />
  )
}

/** The form, or a note when the worksheet has too few numeric columns. */
function NumericForm({ count, need, children }: { count: number; need: number; children: ReactNode }) {
  const { t } = useI18n()
  return count < need ? <Empty text={count === 0 ? t(dialogs.analysisNoNumeric) : t(dialogs.graphNeedColumns, { n: String(need) })} /> : <>{children}</>
}

/** The numeric column other than `not` to start with: the first selected one, else the first. */
const another = (numeric: readonly number[], not: readonly number[], preferred: readonly number[]) => preferred.find((index) => !not.includes(index)) ?? numeric.find((index) => !not.includes(index)) ?? -1

const LINES: { value: ScatterLine; label: Localized }[] = [
  { value: 'none', label: dialogs.graphLineNone },
  { value: 'linear', label: dialogs.graphLineLinear },
  { value: 'connect', label: dialogs.graphLineConnect },
]

/** Graph › Scatterplot: one or more Y columns, each against one X column. */
export function ScatterplotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  // With two columns selected, the second is Y against the first, as they usually sit.
  const start = initialColumns(numeric, selection)
  const [x, setX] = useState(() => (start.length >= 2 ? start[0] : another(numeric, [], start)))
  const [ys, setYs] = useState(() => (start.length >= 2 ? start.slice(1) : [another(numeric, [x], start)].filter((index) => index >= 0)))
  const [group, setGroup] = useState(-1)
  const [line, setLine] = useState<ScatterLine>('none')
  const yChoices = numeric.filter((index) => index !== x)
  const chosenYs = ys.filter((index) => index !== x)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosenYs.length > 0 && x >= 0 && groupCount(worksheet, group) <= MAX_GROUPS}
      onSubmit={() => {
        const { script, meta } = scatterScript(worksheet, { ys: chosenYs, x, group, line }, regional)
        onRun({ script, fileName: 'scatterplot.py', read: (value) => readScatter(value, meta) })
      }}
    >
      <NumericForm count={numeric.length} need={2}>
        <ColumnList label={t(dialogs.graphYVariables)} worksheet={worksheet} columns={yChoices} value={chosenYs} onChange={setYs} hint={t(dialogs.graphYHint)} />
        <ColumnSelect label={t(dialogs.graphXVariable)} worksheet={worksheet} columns={numeric} value={x} onChange={setX} />
        <GroupSelect worksheet={worksheet} exclude={[...chosenYs, x]} value={group} onChange={setGroup} max={MAX_GROUPS} hint={t(dialogs.graphColorGroupsHint)} />
        <Radios name="scatter-line" label={t(dialogs.graphLine)} options={LINES} value={line} onChange={setLine} />
      </NumericForm>
    </ToolDialog>
  )
}

/** Graph › Matrix plot: every pair of 2 to 10 columns. */
export function MatrixPlotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const [chosen, setChosen] = useState(() => {
    const selected = initialColumns(numeric, selection)
    return selected.length >= 2 ? selected : numeric.length <= MAX_MATRIX ? numeric : []
  })
  const [group, setGroup] = useState(-1)
  const [layout, setLayout] = useState<'full' | 'lower'>('full')
  const [lines, setLines] = useState(false)
  const tooMany = chosen.length > MAX_MATRIX
  const max = String(MAX_MATRIX)
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={chosen.length >= 2 && !tooMany && groupCount(worksheet, group) <= MAX_GROUPS}
      onSubmit={() => {
        const { script, meta } = matrixScript(worksheet, { columns: chosen, group, layout, line: lines }, regional)
        onRun({ script, fileName: 'matrix_plot.py', read: (value) => readMatrix(value, meta) })
      }}
    >
      <NumericForm count={numeric.length} need={2}>
        <ColumnList
          label={t(dialogs.analysisVariables)}
          worksheet={worksheet}
          columns={numeric}
          value={chosen}
          onChange={setChosen}
          hint={tooMany ? t(dialogs.graphMatrixTooMany, { max }) : t(dialogs.graphMatrixHint, { max })}
          invalid={tooMany}
        />
        <GroupSelect worksheet={worksheet} exclude={chosen} value={group} onChange={setGroup} max={MAX_GROUPS} hint={t(dialogs.graphColorGroupsHint)} />
        <Radios
          name="matrix-layout"
          label={t(dialogs.graphMatrixLayout)}
          options={[
            { value: 'full', label: dialogs.graphMatrixFull },
            { value: 'lower', label: dialogs.graphMatrixLower },
          ]}
          value={layout}
          onChange={setLayout}
        />
        <label className="field field--check">
          <input type="checkbox" checked={lines} onChange={(event) => setLines(event.target.checked)} />
          <span>{t(dialogs.graphMatrixLines)}</span>
        </label>
      </NumericForm>
    </ToolDialog>
  )
}

/** Graph › Bubble plot: Y against X, with each bubble's area proportional to a third column. */
export function BubblePlotDialog({ title, worksheet, selection, regional, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = numericColumns(worksheet)
  const start = initialColumns(numeric, selection)
  // Selected columns fill X, Y and size in that order.
  const [x, setX] = useState(() => another(numeric, [], start))
  const [y, setY] = useState(() => another(numeric, [x], start))
  const [size, setSize] = useState(() => another(numeric, [x, y], start))
  const [group, setGroup] = useState(-1)
  const [label, setLabel] = useState(-1)
  const ready = x >= 0 && y >= 0 && size >= 0 && new Set([x, y, size]).size === 3
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={ready && groupCount(worksheet, group) <= MAX_BUBBLE_GROUPS}
      onSubmit={() => {
        const { script, meta } = bubbleScript(worksheet, { y, x, size, group, label }, regional)
        onRun({ script, fileName: 'bubble_plot.py', read: (value) => readBubble(value, meta) })
      }}
    >
      <NumericForm count={numeric.length} need={3}>
        <ColumnSelect label={t(dialogs.graphYVariable)} worksheet={worksheet} columns={numeric.filter((index) => index !== x && index !== size)} value={y} onChange={setY} />
        <ColumnSelect label={t(dialogs.graphXVariable)} worksheet={worksheet} columns={numeric.filter((index) => index !== y && index !== size)} value={x} onChange={setX} />
        <ColumnSelect label={t(dialogs.graphBubbleSize)} worksheet={worksheet} columns={numeric.filter((index) => index !== x && index !== y)} value={size} onChange={setSize} hint={t(dialogs.graphBubbleSizeHint)} />
        <GroupSelect
          worksheet={worksheet}
          exclude={[x, y, size]}
          value={group}
          onChange={setGroup}
          max={MAX_BUBBLE_GROUPS}
          hint={t(dialogs.graphBubbleGroupsHint, { max: String(MAX_BUBBLE_GROUPS) })}
        />
        <ColumnSelect label={t(dialogs.graphBubbleLabel)} worksheet={worksheet} columns={usedColumns(worksheet)} value={label} onChange={setLabel} allowNone hint={t(dialogs.graphBubbleLabelHint)} />
      </NumericForm>
    </ToolDialog>
  )
}
