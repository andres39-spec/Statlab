import { describe, expect, it } from 'vitest'
import { parseDelimited, toDelimited } from './delimited'

describe('parseDelimited', () => {
  it('reads comma-separated text with CRLF and a trailing line break', () => {
    expect(parseDelimited('a,b\r\n1,2\r\n', ',')).toEqual([
      ['a', 'b'],
      ['1', '2'],
    ])
  })

  it('reads semicolon-separated text with decimal commas', () => {
    expect(parseDelimited('a;b\n1,5;2', ';')).toEqual([
      ['a', 'b'],
      ['1,5', '2'],
    ])
  })

  it('unquotes cells holding the delimiter, quotes and line breaks', () => {
    expect(parseDelimited('"Smith, J","say ""hi""","two\nlines"\n', ',')).toEqual([['Smith, J', 'say "hi"', 'two\nlines']])
  })

  it('accepts old Mac line endings (CR only)', () => {
    expect(parseDelimited('a,b\r1,2', ',')).toEqual([
      ['a', 'b'],
      ['1', '2'],
    ])
  })

  it('keeps blank lines inside the data as empty rows', () => {
    expect(parseDelimited('a\n\nb', ',')).toEqual([['a'], [''], ['b']])
  })
})

describe('toDelimited', () => {
  it('quotes only the cells that need it', () => {
    expect(toDelimited([['Smith, J', 'x;y', '5" bolt', 'plain']], ',')).toBe('"Smith, J",x;y,"5"" bolt",plain')
    expect(toDelimited([['Smith, J', 'x;y']], ';')).toBe('Smith, J;"x;y"')
  })

  it('round-trips through parseDelimited', () => {
    const rows = [
      ['a,b', 'c\nd', 'e"f'],
      ['', '1', '2'],
    ]
    expect(parseDelimited(toDelimited(rows, ','), ',')).toEqual(rows)
  })
})
