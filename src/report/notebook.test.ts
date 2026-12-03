import { describe, expect, it } from 'vitest'
import { notebook, notebookName } from './notebook'

const script = '# Histogram, as computed by StatLab (https://statlab.cc).\nimport numpy as np\n\nvalues = [1, 2, 3]\nresult = {"n": len(values)}\n'

describe('notebooks', () => {
  it('are nbformat 4.5 files whose code cells hold each script exactly', () => {
    const file = JSON.parse(notebook([{ title: 'Histogram', author: 'Ana', when: '2026-12-03T15:00:00Z', code: script }], 'en'))
    expect(file.nbformat).toBe(4)
    expect(file.nbformat_minor).toBe(5)
    expect(file.metadata.kernelspec).toEqual({ name: 'python3', display_name: 'Python 3', language: 'python' })
    expect(file.cells.map((cell: { cell_type: string }) => cell.cell_type)).toEqual(['markdown', 'code', 'code'])
    const [intro, code, result] = file.cells
    expect(intro.source.join('')).toMatch(/^# Histogram\n\nby Ana · December 3, 2026 at \d+:00 [AP]M\n\nMade with StatLab \(https:\/\/statlab\.cc\)\./)
    expect(code.source.join('')).toBe(script)
    expect(code.source.every((line: string, i: number, all: string[]) => i === all.length - 1 || line.endsWith('\n'))).toBe(true)
    expect(code).toMatchObject({ execution_count: null, outputs: [], metadata: {} })
    expect(result.source).toEqual(['result'])
    // Every cell has its own id, as nbformat 4.5 asks.
    const ids = file.cells.map((cell: { id: string }) => cell.id)
    expect(new Set(ids).size).toBe(ids.length)
    expect(ids.every((id: string) => /^[a-zA-Z0-9_-]{1,64}$/.test(id))).toBe(true)
  })

  it('give each of several results its own heading, in the interface language', () => {
    const file = JSON.parse(
      notebook(
        [
          { title: 'Histograma', when: '2026-12-03T15:00:00Z', code: 'result = 1' },
          { title: 'Gráfica de caja', author: 'Luis', when: '2026-12-03T16:00:00Z', code: 'result = 2' },
        ],
        'es',
        'Línea 3',
      ),
    )
    const markdown = file.cells.filter((cell: { cell_type: string }) => cell.cell_type === 'markdown').map((cell: { source: string[] }) => cell.source.join(''))
    expect(markdown[0]).toMatch(/^# Línea 3\n\nHecho con StatLab/)
    expect(markdown[1]).toMatch(/^## Histograma\n\n3 de diciembre de 2026/)
    expect(markdown[2]).toMatch(/^## Gráfica de caja\n\npor Luis · 3 de diciembre de 2026/)
    expect(file.cells).toHaveLength(7)
  })

  it('are named after the script', () => {
    expect(notebookName('xbar_r_chart.py')).toBe('xbar_r_chart.ipynb')
  })
})
