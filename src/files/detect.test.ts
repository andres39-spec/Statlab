import { describe, expect, it } from 'vitest'
import { parseDelimited } from '../data/delimited'
import { decodeText, detectDateOrder, detectDecimal, detectDelimiter, detectRegional } from './detect'

const parseWith = (delimiter: string, text: string) => parseDelimited(text, delimiter)

describe('detectDelimiter', () => {
  it.each([
    ['commas', 'a,b,c\n1,2,3\n', ','],
    ['semicolons from Spanish-language Excel', 'Diámetro;Línea\n10,02;A\n10,05;B', ';'],
    ['semicolons around decimal commas', '1,5;2,3\n1,7;2,4\n1,9;2,8', ';'],
    ['tabs', 'a\tb\n1\t2', '\t'],
    ['vertical bars', 'a|b\n1|2', '|'],
    ['commas, ignoring semicolons inside quotes', '"a;b",c\n"d;e",f', ','],
  ] as const)('finds %s', (_label, text, delimiter) => {
    expect(detectDelimiter(text)).toBe(delimiter)
  })

  it('reads a single column of numbers as one column', () => {
    expect(detectDelimiter('value\n1\n2')).not.toBe('\n')
    expect(parseWith(detectDelimiter('value\n1\n2'), 'value\n1\n2')).toEqual([['value'], ['1'], ['2']])
  })

  it('does not split a single column of decimal commas from Spanish-language Excel', () => {
    const text = 'Diámetro\n10,02\n10,05'
    expect(parseWith(detectDelimiter(text), text)).toEqual([['Diámetro'], ['10,02'], ['10,05']])
  })

  it('keeps a comma-separated file of integers in columns, even where the locale writes 1,5', () => {
    const text = 'a,b\n1,2\n3,4'
    expect(detectDelimiter(text, ',')).toBe(',')
  })

  it('lets the locale settle a headerless file that reads both ways', () => {
    const text = '1,25\n3,75'
    expect(detectDelimiter(text)).toBe(',')
    expect(parseWith(detectDelimiter(text, ','), text)).toEqual([['1,25'], ['3,75']])
  })
})

describe('detectDecimal', () => {
  it('follows the cells that can only be read one way', () => {
    expect(detectDecimal([['1,5', '2,25'], ['3,0', '4']], '.')).toBe(',')
    expect(detectDecimal([['1.5', '2,000.5']], ',')).toBe('.')
  })

  it('goes with the majority', () => {
    expect(detectDecimal([['1,5'], ['2,5'], ['3.5']], '.')).toBe(',')
  })

  it('falls back when every number fits both readings', () => {
    expect(detectDecimal([['1,234', '5']], '.')).toBe('.')
    expect(detectDecimal([['1,234', '5']], ',')).toBe(',')
  })
})

describe('detectDateOrder', () => {
  it('reads the order from days above 12', () => {
    expect(detectDateOrder([['25/12/2026'], ['01/02/2026']], 'mdy')).toBe('dmy')
    expect(detectDateOrder([['12/25/2026'], ['01/02/2026']], 'dmy')).toBe('mdy')
  })

  it('falls back when no date settles it', () => {
    expect(detectDateOrder([['01/02/2026'], ['2026-12-25']], 'mdy')).toBe('mdy')
    expect(detectDateOrder([['01/02/2026']], 'dmy')).toBe('dmy')
  })
})

describe('detectRegional', () => {
  it('combines both detections', () => {
    expect(detectRegional([['1,5', '25/12/2026']], { decimal: '.', dateOrder: 'mdy' })).toEqual({
      decimal: ',',
      dateOrder: 'dmy',
    })
  })
})

const bytes = (...values: number[]) => new Uint8Array(values)
const latin1 = (text: string) => Uint8Array.from(text, (ch) => ch.charCodeAt(0))

describe('decodeText', () => {
  it('reads UTF-8, dropping a byte-order mark', () => {
    const utf8 = new TextEncoder().encode('﻿Línea;Diámetro')
    expect(decodeText(utf8)).toEqual({ text: 'Línea;Diámetro', encoding: 'utf-8' })
  })

  it('reads Windows-1252, which Excel uses for plain "CSV" on Windows', () => {
    expect(decodeText(latin1('Línea;Diámetro\r\nA;10,5'))).toEqual({
      text: 'Línea;Diámetro\r\nA;10,5',
      encoding: 'windows-1252',
    })
  })

  it('reads UTF-16 with a byte-order mark, as Excel writes "Unicode Text"', () => {
    expect(decodeText(bytes(0xff, 0xfe, 0x41, 0x00, 0x09, 0x00, 0xed, 0x00))).toEqual({ text: 'A\tí', encoding: 'utf-16le' })
    expect(decodeText(bytes(0xfe, 0xff, 0x00, 0x41))).toEqual({ text: 'A', encoding: 'utf-16be' })
  })
})
