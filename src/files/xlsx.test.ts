import writeExcelFile from 'write-excel-file/universal'
import { describe, expect, it } from 'vitest'
import { emptyWorksheet, type Worksheet } from '../data/worksheet'
import { importRows } from './importData'
import { readWorkbook, worksheetToXlsx, XLSX_FORMATS } from './xlsx'

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.5, null, -0.000123, 1234567.891] },
    { name: 'Line', type: 'text', values: ['A', 'Línea B', null, '42'] },
    { name: 'When', type: 'date', values: [Date.UTC(2026, 11, 2), Date.UTC(2026, 11, 2, 8, 5, 9), null, Date.UTC(1999, 0, 31)] },
    // Lot numbers stored as text keep their leading zeros.
    { name: 'Lot', type: 'text', values: ['0012', '0013', null, '0100'] },
  ],
}

describe('Excel workbooks', () => {
  it('round-trip a worksheet: numbers, text, dates with times and missing cells', async () => {
    const blob = await worksheetToXlsx(ws)
    const sheets = await readWorkbook(blob)
    expect(sheets.map((s) => s.name)).toEqual(['Data'])
    expect(sheets[0].rows[0]).toEqual(['Diameter', 'Line', 'When', 'Lot'])
    expect(sheets[0].textColumns).toEqual([1, 3])

    const { rows, textColumns } = sheets[0]
    const { worksheet } = importRows(emptyWorksheet(), rows, { header: true, ...XLSX_FORMATS, mode: 'replace', textColumns })
    // Text that looks like a number stays text because the column holds text.
    expect(worksheet).toEqual(ws)
  })

  it('lists every sheet in a workbook', async () => {
    const blob = await writeExcelFile([
      { sheet: 'Line 1', data: [['x'], [1]] },
      { sheet: 'Line 2', data: [['y'], [2]] },
    ]).toBlob()
    const sheets = await readWorkbook(blob)
    expect(sheets).toEqual([
      { name: 'Line 1', rows: [['x'], ['1']], textColumns: [] },
      { name: 'Line 2', rows: [['y'], ['2']], textColumns: [] },
    ])
  })

  it('reads true/false cells as text', async () => {
    const blob = await writeExcelFile([[{ value: 'Pass' }], [{ value: true, type: Boolean }]]).toBlob()
    const [sheet] = await readWorkbook(blob)
    expect(sheet.rows).toEqual([['Pass'], ['TRUE']])
  })
})
