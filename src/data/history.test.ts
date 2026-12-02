import { describe, expect, it } from 'vitest'
import { canRedo, canUndo, createHistory, HISTORY_LIMIT, push, redo, undo } from './history'

describe('history', () => {
  it('undoes and redoes in order', () => {
    let h = createHistory('a')
    h = push(h, 'b')
    h = push(h, 'c')
    expect(canUndo(h)).toBe(true)
    h = undo(h)
    expect(h.present).toBe('b')
    h = undo(h)
    expect(h.present).toBe('a')
    expect(canUndo(h)).toBe(false)
    expect(undo(h)).toBe(h)
    h = redo(h)
    expect(h.present).toBe('b')
    expect(canRedo(h)).toBe(true)
  })

  it('drops the redo branch on a new change', () => {
    let h = push(push(createHistory('a'), 'b'), 'c')
    h = push(undo(h), 'd')
    expect(canRedo(h)).toBe(false)
    expect(undo(h).present).toBe('b')
  })

  it('ignores a change to the same value', () => {
    const h = createHistory('a')
    expect(push(h, 'a')).toBe(h)
  })

  it(`keeps at most ${HISTORY_LIMIT} undo steps`, () => {
    let h = createHistory(0)
    for (let i = 1; i <= HISTORY_LIMIT + 10; i++) h = push(h, i)
    expect(h.past).toHaveLength(HISTORY_LIMIT)
    expect(h.past[0]).toBe(10)
  })
})
