// @vitest-environment node
// The site publishes the file for AI assistants, so someone who has never opened StatLab can give it
// to their assistant.
import { describe, expect, it } from 'vitest'
import { aiFilePath, aiFiles } from './examples'

describe('the published file for AI assistants', () => {
  it('is at /ai/ in each language, made with an empty worksheet', () => {
    const files = aiFiles({ app: 'abc1234', date: '2026-12-03' })
    expect(files.map((file) => [file.path, file.contentType])).toEqual([
      ['/ai/statlab-for-ai-assistants.md', 'text/markdown; charset=utf-8'],
      ['/ai/statlab-para-asistentes-de-ia.md', 'text/markdown; charset=utf-8'],
    ])
    const [en, es] = files.map((file) => String(file.body))
    expect(en.startsWith('# StatLab for AI assistants\n\nMade by StatLab SPC (build abc1234) on 2026-12-03.')).toBe(true)
    expect(en).toContain('StatLab hasn’t seen any data yet')
    expect(es.startsWith('# StatLab para asistentes de IA\n')).toBe(true)
    expect(aiFilePath('es')).toBe('/ai/statlab-para-asistentes-de-ia.md')
  })
})
