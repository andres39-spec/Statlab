import { describe, expect, it } from 'vitest'
import { parseTsv, toTsv } from './tsv'

describe('parseTsv', () => {
  it('reads a block copied from Excel (CRLF, trailing newline)', () => {
    expect(parseTsv('Diameter\tLine\r\n10.02\tA\r\n10.05\tB\r\n')).toEqual([
      ['Diameter', 'Line'],
      ['10.02', 'A'],
      ['10.05', 'B'],
    ])
  })

  it('reads LF line endings and a single cell', () => {
    expect(parseTsv('1\n2\n3')).toEqual([['1'], ['2'], ['3']])
    expect(parseTsv('42')).toEqual([['42']])
  })

  it('keeps empty cells and pads ragged rows', () => {
    expect(parseTsv('1\t\t3\n4\n')).toEqual([
      ['1', '', '3'],
      ['4', '', ''],
    ])
  })

  it('unquotes cells with tabs, newlines and doubled quotes, as Excel writes them', () => {
    expect(parseTsv('"two\nlines"\t"a\tb"\t"5"" bolt"\n')).toEqual([['two\nlines', 'a\tb', '5" bolt']])
  })

  it('keeps a stray quote inside an unquoted cell', () => {
    expect(parseTsv('5" bolt\tx')).toEqual([['5" bolt', 'x']])
  })

  it('reads an unterminated quote literally instead of swallowing the rest', () => {
    expect(parseTsv('"abc\tdef\n1\t2')).toEqual([
      ['"abc', 'def'],
      ['1', '2'],
    ])
  })

  it('returns no rows for empty text', () => {
    expect(parseTsv('')).toEqual([])
  })
})

describe('toTsv', () => {
  it('joins cells with tabs and rows with CRLF', () => {
    expect(toTsv([
      ['a', 'b'],
      ['1', ''],
    ])).toBe('a\tb\r\n1\t')
  })

  it('quotes cells that need it, so parseTsv reads them back', () => {
    const rows = [['two\nlines', 'a\tb', '5" bolt', 'plain']]
    const text = toTsv(rows)
    expect(text).toBe('"two\nlines"\t"a\tb"\t"5"" bolt"\tplain')
    expect(parseTsv(text)).toEqual(rows)
  })
})
