import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { useState } from 'react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { DescriptiveResult } from '../analyses/descriptive'
import { I18nProvider } from '../i18n/I18nProvider'
import type { OutputEntry } from '../output/entries'
import type { ReportInput } from './document'
import { ReportDialog } from './ReportDialog'
import { DEFAULT_REPORT, type ReportSettings } from './settings'

const result: DescriptiveResult = {
  kind: 'descriptive',
  rows: [{ name: 'Bore', decimals: 2, stats: { N: 5, 'N*': 0, Mean: 20.022, 'SE Mean': 0.0086, StDev: 0.0192, Minimum: 20, Q1: 20.005, Median: 20.02, Q3: 20.04, Maximum: 20.05 } }],
}
const at = '2026-12-02T15:30:00.000Z'
const entries: OutputEntry[] = [
  { id: 'm1', createdAt: at, kind: 'message', title: { en: 'Import', es: 'Importar' }, text: { en: 'Imported {name}.', es: 'Se importó {name}.' }, vars: { name: 'bore.csv' }, tone: 'info' },
  {
    id: 'a1',
    createdAt: at,
    author: 'Ana',
    kind: 'analysis',
    analysis: 'stat.basic.descriptive',
    title: { en: 'Descriptive statistics', es: 'Estadísticas descriptivas' },
    code: 'result = {}\n',
    fileName: 'descriptive.py',
    status: { state: 'done', result },
  },
  { id: 'n1', createdAt: at, author: 'Luis', kind: 'note', text: 'Bore is centred.' },
]

const input: Omit<ReportInput, 'now'> = {
  info: { title: 'Bore study', description: '' },
  entries,
  worksheet: { columns: [{ name: 'Bore', type: 'numeric', values: [20.01, 20.03, 20.02, 20.05, 20] }] },
  author: 'Ana',
  fileName: 'bore.statlab',
  regional: { decimal: '.', dateOrder: 'mdy' },
  lang: 'en',
}

function Harness({ onSettings }: { onSettings: (settings: ReportSettings) => void }) {
  const [settings, setSettings] = useState(DEFAULT_REPORT)
  return (
    <ReportDialog
      input={input}
      settings={settings}
      onChange={(next) => {
        setSettings(next)
        onSettings(next)
      }}
      projectFile={() => ({ name: 'bore.statlab', blob: new Blob(['{"format":"statlab"}'], { type: 'application/json' }) })}
      onClose={() => {}}
    />
  )
}

function setup() {
  const user = userEvent.setup()
  const onSettings = vi.fn()
  render(
    <I18nProvider>
      <Harness onSettings={onSettings} />
    </I18nProvider>,
  )
  return { user, onSettings, dialog: screen.getByRole('dialog', { name: 'Report' }) }
}

/** Collect downloads (jsdom cannot save files). */
function captureDownloads() {
  const blobs = new Map<string, Blob>()
  const downloads: { name: string; blob: Blob }[] = []
  vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => {
    const url = `blob:test/${blobs.size}`
    blobs.set(url, blob as Blob)
    return url
  })
  vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {})
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (this: HTMLAnchorElement) {
    const blob = blobs.get(this.getAttribute('href') ?? '')
    if (blob) downloads.push({ name: this.download, blob })
  })
  return downloads
}

const text = async (blob: Blob) => new TextDecoder('latin1').decode(await blob.arrayBuffer())
const preview = () => screen.getByTitle('Report preview').getAttribute('srcdoc') ?? ''

afterEach(() => {
  vi.restoreAllMocks()
})

describe('the Report dialog', () => {
  it('lists the pieces with their defaults and previews the report', () => {
    const { dialog } = setup()
    const box = (name: string | RegExp) => within(dialog).getByRole('checkbox', { name })
    expect((box(/^Cover/) as HTMLInputElement).checked).toBe(true)
    expect((box(/^Data \(1 column, 5 rows\)/) as HTMLInputElement).checked).toBe(true)
    expect((box(/^Import: Imported bore\.csv/) as HTMLInputElement).checked).toBe(false)
    expect((box('Descriptive statistics') as HTMLInputElement).checked).toBe(true)
    expect((box('Python code') as HTMLInputElement).checked).toBe(false)
    expect((box(/^Note: Bore is centred/) as HTMLInputElement).checked).toBe(true)
    expect(preview()).toContain('<h1>Bore study</h1>')
    expect(preview()).not.toContain('Python code')
  })

  it('updates the preview and saves the choices as they change', async () => {
    const { user, dialog, onSettings } = setup()
    await user.click(within(dialog).getByRole('checkbox', { name: 'Python code' }))
    expect(onSettings).toHaveBeenLastCalledWith({ toggled: ['a1#code'], paper: 'auto' })
    expect(preview()).toContain('<pre><code>result = {}')

    await user.click(within(dialog).getByRole('checkbox', { name: 'Descriptive statistics' }))
    expect((within(dialog).getByRole('checkbox', { name: 'Table' }) as HTMLInputElement).disabled).toBe(true)
    expect(preview()).not.toContain('Descriptive statistics')

    await user.selectOptions(within(dialog).getByRole('combobox', { name: 'Paper size (PDF and printing)' }), 'a4')
    expect(preview()).toContain('size: A4;')

    await user.click(within(dialog).getByRole('button', { name: 'Back to the defaults' }))
    expect(onSettings).toHaveBeenLastCalledWith({ toggled: [], paper: 'a4' })
    expect((within(dialog).getByRole('checkbox', { name: 'Descriptive statistics' }) as HTMLInputElement).checked).toBe(true)
  })

  it('says so and disables downloads when nothing is ticked', async () => {
    const { user, dialog } = setup()
    for (const name of [/^Cover/, /^Data/, 'Descriptive statistics', /^Note/]) await user.click(within(dialog).getByRole('checkbox', { name }))
    expect(preview()).toContain('Nothing is ticked yet')
    expect((within(dialog).getByRole('button', { name: 'PDF' }) as HTMLButtonElement).disabled).toBe(true)
  })

  it('downloads the whole report as PDF, HTML and Markdown', async () => {
    const downloads = captureDownloads()
    const { user, dialog } = setup()
    await user.click(within(dialog).getByRole('button', { name: 'PDF' }))
    await user.click(within(dialog).getByRole('button', { name: 'Web page (HTML)' }))
    await user.click(within(dialog).getByRole('button', { name: 'Markdown' }))
    await waitFor(() => expect(downloads.map((d) => d.name)).toEqual(['bore-study.pdf', 'bore-study.html', 'bore-study.md']))
    expect((await text(downloads[0].blob)).startsWith('%PDF-1.7')).toBe(true)
    expect(downloads[0].blob.type).toBe('application/pdf')
    expect(await text(downloads[1].blob)).toContain('<h1>Bore study</h1>')
    expect(await text(downloads[2].blob)).toContain('# Bore study')
    await waitFor(() => expect(within(dialog).getByRole('status').textContent).toBe('Downloaded bore-study.md.'))
  })

  it('downloads one piece at a time', async () => {
    const downloads = captureDownloads()
    const { user, dialog } = setup()
    await user.click(within(dialog).getByRole('button', { name: 'Download the table of Descriptive statistics as CSV' }))
    await user.click(within(dialog).getByRole('button', { name: 'Download Summary plot (Descriptive statistics) as SVG' }))
    await user.click(within(dialog).getByRole('button', { name: 'Download the Python code of Descriptive statistics as .py' }))
    await user.click(within(dialog).getByRole('button', { name: 'Download the Python code of Descriptive statistics as .ipynb' }))
    await user.click(within(dialog).getByRole('button', { name: 'Download the data as CSV' }))
    await waitFor(() => expect(downloads).toHaveLength(5))
    expect(downloads.map((d) => d.name)).toEqual(['01-descriptive-statistics.csv', '01-descriptive-statistics.svg', '01-descriptive-statistics.py', '01-descriptive-statistics.ipynb', 'bore-study-data.csv'])
    expect(await text(downloads[0].blob)).toContain('Variable,N,N*,Mean')
    expect(await text(downloads[1].blob)).toContain('<svg xmlns="http://www.w3.org/2000/svg"')
    expect(await text(downloads[2].blob)).toBe('result = {}\n')
    const cells = JSON.parse(await text(downloads[3].blob)).cells
    expect(cells.map((cell: { source: string[] }) => cell.source.join(''))).toEqual([expect.stringMatching(/^# Descriptive statistics\n/), 'result = {}\n', 'result'])
  })

  it('downloads everything as a ZIP with the project file', async () => {
    const downloads = captureDownloads()
    const { user, dialog } = setup()
    await user.click(within(dialog).getByRole('button', { name: 'Everything (ZIP)' }))
    await waitFor(() => expect(downloads.map((d) => d.name)).toEqual(['bore-study.zip']))
    const zip = await text(downloads[0].blob)
    for (const name of ['report.pdf', 'report.html', 'report.md', 'graphs/01-descriptive-statistics.svg', 'tables/01-descriptive-statistics.csv', 'code/01-descriptive-statistics.py', 'code/notebook.ipynb', 'data/data.csv', 'bore.statlab']) {
      expect(zip).toContain(name)
    }
    expect(zip).toContain('{"format":"statlab"}')
  })
})
