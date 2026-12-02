import { describe, expect, it } from 'vitest'
import { downloadName } from './fileAccess'

describe('downloadName', () => {
  it('drops accents, since some browsers rename downloads with non-ASCII names to "download"', () => {
    expect(downloadName('Sin título.statlab')).toBe('Sin titulo.statlab')
    expect(downloadName('Medición línea 3.csv')).toBe('Medicion linea 3.csv')
  })

  it('replaces characters that cannot be in a file name, or still are not ASCII', () => {
    expect(downloadName('a/b\\c:d*e?f"g<h>i|j.csv')).toBe('a_b_c_d_e_f_g_h_i_j.csv')
    expect(downloadName('線 1.xlsx')).toBe('_ 1.xlsx')
  })

  it('leaves plain names alone', () => {
    expect(downloadName('line-3_v2.statlab')).toBe('line-3_v2.statlab')
  })
})
