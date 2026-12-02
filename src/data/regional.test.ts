import { describe, expect, it } from 'vitest'
import { regionalFor } from './regional'

describe('regionalFor', () => {
  it.each([
    ['en-US', '.', 'mdy'],
    ['es-MX', '.', 'dmy'],
    ['es-ES', ',', 'dmy'],
    ['en-GB', '.', 'dmy'],
    ['de-DE', ',', 'dmy'],
    ['ja-JP', '.', 'ymd'],
  ] as const)('%s uses "%s" decimals and %s dates', (locale, decimal, dateOrder) => {
    expect(regionalFor(locale)).toEqual({ decimal, dateOrder })
  })

  it('falls back to US conventions for an unusable locale', () => {
    expect(regionalFor('not a locale')).toEqual({ decimal: '.', dateOrder: 'mdy' })
  })
})
