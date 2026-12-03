import { describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import { DEFAULT_REGIONAL } from '../data/regional'
import { checkStep, recipeLog } from './recipe'
import { runSteps } from './runSteps'

const worksheet: Worksheet = {
  columns: [{ name: 'Diameter', type: 'numeric', values: [25.01, 24.99, 25.02, 25.0, 24.98] }],
}
const now = new Date('2026-12-03T10:00:00Z')

describe('running checked steps outside the app', () => {
  const ready = [checkStep({ command: 'graph.histogram', settings: { columns: ['diameter'] } }, worksheet), checkStep({ command: 'stat.basic.descriptive', settings: { columns: ['Diameter'] } }, worksheet)]

  it('makes an analysis entry for each step, in order, with its code, source and title', async () => {
    const scripts: string[] = []
    const entries = await runSteps(ready, {
      worksheet,
      regional: DEFAULT_REGIONAL,
      runScript: async (script) => {
        scripts.push(script.code)
        return { value: 'not a result', stdout: '' }
      },
      now: () => now,
      author: 'Ana',
    })
    expect(entries.map((entry) => entry.analysis)).toEqual(['graph.histogram', 'stat.basic.descriptive'])
    expect(entries.map((entry) => entry.title.en)).toEqual(['Histogram', 'Descriptive statistics'])
    expect(entries.map((entry) => entry.code)).toEqual(scripts)
    expect(entries[0].source?.columns).toEqual(['Diameter'])
    expect(entries[0]).toMatchObject({ kind: 'analysis', createdAt: now.toISOString(), author: 'Ana', status: { state: 'failed', reason: 'result' } })
    expect(new Set(entries.map((entry) => entry.id)).size).toBe(2)
  })

  it('records a Python error by its last line, and goes on with the next step', async () => {
    let calls = 0
    const entries = await runSteps(ready, {
      worksheet,
      regional: DEFAULT_REGIONAL,
      runScript: async () => {
        calls++
        throw new Error('Traceback (most recent call last):\n  File "<exec>", line 3\nValueError: too few values')
      },
      now: () => now,
    })
    expect(calls).toBe(2)
    expect(entries[0].status).toEqual({ state: 'failed', reason: 'python', message: 'ValueError: too few values' })
    expect(entries[0].author).toBeUndefined()
  })

  it('skips steps that did not pass their check', async () => {
    const steps = [...ready, checkStep({ command: 'graph.boxplot', settings: { columns: ['Bore'] } }, worksheet)]
    const entries = await runSteps(steps, { worksheet, regional: DEFAULT_REGIONAL, runScript: async () => ({ value: null, stdout: '' }), now: () => now })
    expect(entries).toHaveLength(2)
  })
})

describe('the log line of a recipe run', () => {
  it('names the recipe and counts its steps', () => {
    expect(recipeLog('Lot check', 3, 3)).toEqual({ text: expect.objectContaining({ en: 'Ran the recipe{name}: {count} steps.' }), vars: { count: '3', name: ' “Lot check”' } })
    expect(recipeLog('', 1, 1).vars).toEqual({ count: '1', name: '' })
    expect(recipeLog('X', 2, 5).vars).toEqual({ ready: '2', count: '5', name: ' “X”' })
  })
})
