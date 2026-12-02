import { describe, expect, it } from 'vitest'
import type { Worksheet } from '../data/worksheet'
import { parseProject, projectToJson } from './project'

const ws: Worksheet = {
  columns: [
    { name: 'Diameter', type: 'numeric', values: [10.02, null, 10.05] },
    { name: 'Line', type: 'text', values: ['A'] },
  ],
}

describe('project files', () => {
  it('round-trip the worksheet', () => {
    const json = projectToJson(ws, new Date(Date.UTC(2026, 11, 2, 9)))
    const data = JSON.parse(json)
    expect(data).toMatchObject({ format: 'statlab-project', version: 1, savedAt: '2026-12-02T09:00:00.000Z' })
    expect(parseProject(json)).toEqual({ worksheet: ws })
  })

  it.each([
    ['text that is not JSON', 'Diameter,Line\n1,A', 'not-a-project'],
    ['JSON that is not a project', '{"hello":"world"}', 'not-a-project'],
    ['a project from a newer version', '{"format":"statlab-project","version":2}', 'newer-version'],
    ['a project with a damaged worksheet', '{"format":"statlab-project","version":1,"worksheet":{"version":1,"columns":[{"name":"x","type":"numeric","values":["?"]}]}}', 'damaged'],
  ])('reject %s', (_label, text, error) => {
    expect(parseProject(text)).toEqual({ error })
  })
})
