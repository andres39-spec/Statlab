import { useState } from 'react'
import { useI18n } from '../i18n/context'
import { dialogs } from '../i18n/dialogStrings'
import { ui } from '../i18n/strings'
import { ColumnSelect, Empty, ToolDialog } from '../tools/ToolDialog'
import { NORMALITY_TESTS, normalityScript, readNormality, type NormalityTest } from './normality'
import { TEST_NAME } from './normalityView'
import type { AnalysisProps } from './types'

/** Stat › Basic Statistics › Normality test: one numeric column and the test to run. */
export function NormalityDialog({ title, worksheet, selection, onRun, onClose }: AnalysisProps) {
  const { t } = useI18n()
  const numeric = worksheet.columns.flatMap((column, index) => (column.type === 'numeric' && column.values.length > 0 ? [index] : []))
  const [column, setColumn] = useState(numeric.find((index) => index >= selection.left && index <= selection.right) ?? numeric[0] ?? -1)
  const [test, setTest] = useState<NormalityTest>('ad')

  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit={column >= 0}
      onSubmit={() => {
        const { script, meta } = normalityScript(worksheet, column, test)
        onRun({ script, fileName: 'normality_test.py', read: (value) => readNormality(value, meta) })
      }}
    >
      {numeric.length === 0 ? (
        <Empty text={t(dialogs.analysisNoNumeric)} />
      ) : (
        <>
          <ColumnSelect label={t(ui.normalityVariable)} worksheet={worksheet} columns={numeric} value={column} onChange={setColumn} />
          <fieldset className="field field--radios">
            <legend className="field__label">{t(dialogs.normalityTest)}</legend>
            {NORMALITY_TESTS.map((choice) => (
              <label key={choice}>
                <input type="radio" name="normality-test" checked={test === choice} onChange={() => setTest(choice)} />
                {t(TEST_NAME[choice])}
              </label>
            ))}
          </fieldset>
        </>
      )}
    </ToolDialog>
  )
}
