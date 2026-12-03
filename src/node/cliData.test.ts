// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { DEFAULT_REGIONAL, regionalFor } from '../data/regional'
import { projectToJson } from '../files/project'
import { worksheetToXlsx } from '../files/xlsx'
import { DEFAULT_REPORT } from '../report/settings'
import { readDataFile, type DataFile } from './cliData'

const encode = (text: string) => new TextEncoder().encode(text)

async function read(name: string, bytes: Uint8Array, options: { sheet?: string; header?: boolean; locale?: string } = {}): Promise<DataFile> {
  const result = await readDataFile(name, bytes, { regional: options.locale ? regionalFor(options.locale) : DEFAULT_REGIONAL, sheet: options.sheet, header: options.header })
  if ('error' in result) throw new Error(`Expected data, got ${JSON.stringify(result.error)}`)
  return result
}

describe('readDataFile', () => {
  it('reads a CSV file with column names', async () => {
    const { worksheet, project } = await read('lot.csv', encode('Diameter,Shift,Date\n25.012,A,2026-11-30\n24.998,B,2026-12-01\n'))
    expect(project).toBeUndefined()
    expect(worksheet.columns.map((column) => [column.name, column.type])).toEqual([
      ['Diameter', 'numeric'],
      ['Shift', 'text'],
      ['Date', 'date'],
    ])
    expect(worksheet.columns[0].values).toEqual([25.012, 24.998])
  })

  it('detects semicolons and decimal commas, whatever the locale', async () => {
    const { worksheet } = await read('lote.csv', encode('Diámetro;Turno\n25,01;A\n24,9985;B\n'), { locale: 'en-US' })
    expect(worksheet.columns[0]).toMatchObject({ name: 'Diámetro', type: 'numeric', values: [25.01, 24.9985] })
  })

  it('reads Excel’s Unicode text: UTF-16 with tabs', async () => {
    const text = '﻿Part\tLength\nA-1\t10.5\nA-2\t10.25\n'
    const bytes = new Uint8Array(text.length * 2)
    for (let i = 0; i < text.length; i++) {
      bytes[i * 2] = text.charCodeAt(i) & 0xff
      bytes[i * 2 + 1] = text.charCodeAt(i) >> 8
    }
    const { worksheet } = await read('parts.txt', bytes)
    expect(worksheet.columns.map((column) => column.name)).toEqual(['Part', 'Length'])
    expect(worksheet.columns[1].values).toEqual([10.5, 10.25])
  })

  it('takes the first row as data when it holds numbers, or when told to', async () => {
    const detected = await read('values.csv', encode('1.5\n2.5\n3.5\n'))
    expect(detected.worksheet.columns[0]).toMatchObject({ name: '', values: [1.5, 2.5, 3.5] })
    const told = await read('values.csv', encode('a,b\nc,d\n'), { header: false })
    expect(told.worksheet.columns[0].values).toEqual(['a', 'c'])
  })

  it('reads an Excel workbook’s first sheet, or the one named', async () => {
    const blob = await worksheetToXlsx({ columns: [{ name: 'Weight', type: 'numeric', values: [1.25, 2.5] }] })
    const bytes = new Uint8Array(await blob.arrayBuffer())
    expect((await read('w.xlsx', bytes)).worksheet.columns[0]).toMatchObject({ name: 'Weight', values: [1.25, 2.5] })
    expect((await read('w.xlsx', bytes, { sheet: 'Data' })).worksheet.columns[0].name).toBe('Weight')
    expect(await readDataFile('w.xlsx', bytes, { regional: DEFAULT_REGIONAL, sheet: 'Lot 2' })).toEqual({ error: { kind: 'no-sheet', sheet: 'Lot 2', sheets: ['Data'] } })
  })

  it('opens a project, keeping its results', async () => {
    const text = projectToJson(
      {
        worksheet: { columns: [{ name: 'X', type: 'numeric', values: [1, 2] }] },
        info: { title: 'Line 3', description: '' },
        output: [{ id: 'e-1', createdAt: '2026-12-03T12:00:00.000Z', kind: 'note', text: 'Started.' }],
        report: DEFAULT_REPORT,
      },
      { savedBy: '', app: 'test' },
    )
    const { worksheet, project } = await read('line3.statlab', encode(text))
    expect(worksheet.columns[0].values).toEqual([1, 2])
    expect(project?.info.title).toBe('Line 3')
    expect(project?.output).toHaveLength(1)
    expect(await readDataFile('line3.statlab', encode('{"format":"other"}'), { regional: DEFAULT_REGIONAL })).toEqual({ error: { kind: 'project', error: 'not-a-project' } })
  })

  it('names what it can’t read', async () => {
    expect(await readDataFile('report.pdf', encode('%PDF'), { regional: DEFAULT_REGIONAL })).toEqual({ error: { kind: 'data-kind' } })
    expect(await readDataFile('lot.csv', encode('a\n1\n'), { regional: DEFAULT_REGIONAL, sheet: 'Data' })).toEqual({ error: { kind: 'sheet-option' } })
    expect(await readDataFile('w.xlsx', encode('not a zip'), { regional: DEFAULT_REGIONAL })).toMatchObject({ error: { kind: 'unreadable' } })
  })
})
