import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { App } from '../app/App'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import { I18nProvider } from '../i18n/I18nProvider'
import { parseProject, projectToJson } from './project'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const noStore: WorksheetStore = { load: async () => null, save: async () => {} }

beforeAll(() => {
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', { configurable: true, get: () => 900 })
  Object.defineProperty(HTMLElement.prototype, 'clientHeight', { configurable: true, get: () => 400 })
})
afterAll(() => {
  Reflect.deleteProperty(HTMLElement.prototype, 'clientWidth')
  Reflect.deleteProperty(HTMLElement.prototype, 'clientHeight')
})
afterEach(() => {
  vi.restoreAllMocks()
  document.title = ''
})

function setup() {
  const user = userEvent.setup()
  render(
    <I18nProvider>
      <App store={noStore} regional={MX} />
    </I18nProvider>,
  )
  return { user }
}

/** The next file input the app opens returns these files (jsdom has no file picker). */
function chooseFiles(...files: File[]) {
  vi.spyOn(HTMLInputElement.prototype, 'click').mockImplementation(function (this: HTMLInputElement) {
    if (this.type !== 'file') return
    Object.defineProperty(this, 'files', { value: files, configurable: true })
    this.dispatchEvent(new Event('change'))
  })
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

async function choose(user: ReturnType<typeof userEvent.setup>, ...path: (string | RegExp)[]) {
  for (const name of path) await user.click(screen.getByRole('menuitem', { name }))
}

const log = () => screen.getByRole('log', { name: 'Output' })
const lastLogEntry = () => within(log()).getAllByRole('article').at(-1)?.textContent ?? ''
const cell = (row: number, col: number) =>
  screen.getByRole('grid', { name: 'Worksheet' }).querySelector(`[data-row="${row}"][data-col="${col}"]`)?.textContent

const latin1 = (text: string) => Uint8Array.from(text, (ch) => ch.charCodeAt(0))
const spanishCsv = () => new File([latin1('Diámetro;Línea\r\n10,02;A\r\n10,05;B\r\n')], 'medidas.csv', { type: 'text/csv' })

async function importSpanishCsv(user: ReturnType<typeof userEvent.setup>) {
  chooseFiles(spanishCsv())
  await choose(user, 'File', 'Import data…')
  const dialog = await screen.findByRole('dialog', { name: 'Import data: medidas.csv' })
  await user.click(within(dialog).getByRole('button', { name: 'Import' }))
}

describe('File menu', () => {
  it('imports a semicolon CSV from Spanish-language Excel, detecting its layout', async () => {
    const { user } = setup()
    chooseFiles(spanishCsv())
    await choose(user, 'File', 'Import data…')
    const dialog = await screen.findByRole('dialog', { name: 'Import data: medidas.csv' })
    expect(within(dialog).getByRole('combobox', { name: 'Delimiter' })).toHaveProperty('value', ';')
    expect(within(dialog).getByRole('combobox', { name: 'Decimal separator' })).toHaveProperty('value', ',')
    expect(within(dialog).getByRole('checkbox', { name: 'First row has column names' })).toHaveProperty('checked', true)
    expect(within(dialog).getByText('2 rows × 2 columns')).toBeTruthy()
    // Windows-1252 accents decoded, and the preview shows names and values as the worksheet will.
    expect(within(dialog).getByRole('columnheader', { name: 'Diámetro' })).toBeTruthy()
    expect(within(dialog).getByRole('cell', { name: '10.02' })).toBeTruthy()

    await user.click(within(dialog).getByRole('button', { name: 'Import' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect([cell(-1, 0), cell(-1, 1), cell(0, 0), cell(1, 1)]).toEqual(['Diámetro', 'Línea', '10.02', 'B'])
    expect(lastLogEntry()).toContain('Imported medidas.csv: 2 columns, 2 rows.')
  })

  it('lets the import be cancelled', async () => {
    const { user } = setup()
    chooseFiles(spanishCsv())
    await choose(user, 'File', 'Import data…')
    const dialog = await screen.findByRole('dialog')
    await user.click(within(dialog).getByRole('button', { name: 'Cancel' }))
    expect(screen.queryByRole('dialog')).toBeNull()
    expect(cell(-1, 0)).toBe('')
  })

  it('saves the project as a download where the browser cannot save over files', async () => {
    const { user } = setup()
    await importSpanishCsv(user)
    const downloads = captureDownloads()
    await choose(user, 'File', 'Save project')
    await waitFor(() => expect(downloads).toHaveLength(1))
    expect(downloads[0].name).toBe('Untitled.statlab')
    const saved = parseProject(await downloads[0].blob.text())
    expect('worksheet' in saved && saved.worksheet.columns.map((c) => c.name)).toEqual(['Diámetro', 'Línea'])
    expect(lastLogEntry()).toContain('Saved Untitled.statlab to your downloads folder.')
    expect(screen.getByText('Untitled.statlab')).toBeTruthy()
    expect(document.title).toBe('Untitled.statlab — StatLab SPC')
  })

  it('saves with Ctrl+S', async () => {
    const { user } = setup()
    const downloads = captureDownloads()
    await user.keyboard('{Control>}s{/Control}')
    await waitFor(() => expect(downloads.map((d) => d.name)).toEqual(['Untitled.statlab']))
  })

  it('opens a project, then marks unsaved changes after an edit', async () => {
    const { user } = setup()
    const worksheet: Worksheet = {
      columns: [
        { name: 'Width', type: 'numeric', values: [4.2, 4.4, 4.1] },
        { name: 'Line', type: 'text', values: ['A', 'B', 'A'] },
      ],
    }
    chooseFiles(new File([projectToJson(worksheet)], 'line-3.statlab'))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(lastLogEntry()).toContain('Opened line-3.statlab: 2 columns, 3 rows.'))
    expect([cell(-1, 0), cell(2, 0)]).toEqual(['Width', '4.1'])
    expect(document.title).toBe('line-3.statlab — StatLab SPC')

    await user.click(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="3"][data-col="0"]') as Element)
    await user.keyboard('4.3{Enter}')
    expect(document.title).toBe('• line-3.statlab — StatLab SPC')
    expect(screen.getByText(/unsaved changes/)).toBeTruthy()
  })

  it('reports a file that is not a project', async () => {
    const { user } = setup()
    chooseFiles(new File(['{"hello":"world"}'], 'notes.statlab'))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(lastLogEntry()).toContain('notes.statlab is not a StatLab project file.'))
  })

  it('explains what to do with an old .xls file', async () => {
    const { user } = setup()
    chooseFiles(new File([new Uint8Array([0xd0, 0xcf, 0x11, 0xe0])], 'old.xls'))
    await choose(user, 'File', 'Import data…')
    await waitFor(() => expect(lastLogEntry()).toContain('old.xls is an old Excel file (.xls)'))
  })

  it('exports CSV in the regional convention, readable by Excel', async () => {
    const { user } = setup()
    await importSpanishCsv(user)
    const downloads = captureDownloads()
    await choose(user, 'File', 'Export data', 'CSV file…')
    await waitFor(() => expect(downloads).toHaveLength(1))
    expect(downloads[0].name).toBe('Untitled.csv')
    const bytes = new Uint8Array(await downloads[0].blob.arrayBuffer())
    expect([...bytes.slice(0, 3)]).toEqual([0xef, 0xbb, 0xbf]) // UTF-8 byte-order mark, for Excel.
    expect(new TextDecoder().decode(bytes)).toBe('Diámetro,Línea\r\n10.02,A\r\n10.05,B\r\n')
  })

  it('refuses to export an empty worksheet', async () => {
    const { user } = setup()
    const downloads = captureDownloads()
    await choose(user, 'File', 'Export data', 'Excel workbook (.xlsx)…')
    await waitFor(() => expect(lastLogEntry()).toContain('The worksheet is empty'))
    expect(downloads).toHaveLength(0)
  })

  it('opens the import dialog for a file dropped on the worksheet', async () => {
    setup()
    const pane = screen.getByRole('region', { name: 'Worksheet' })
    const dataTransfer = { types: ['Files'], files: [spanishCsv()], dropEffect: 'none' }
    fireEvent.dragOver(pane, { dataTransfer })
    expect(screen.getByText('Drop the file to open or import it')).toBeTruthy()
    fireEvent.drop(pane, { dataTransfer })
    expect(await screen.findByRole('dialog', { name: 'Import data: medidas.csv' })).toBeTruthy()
  })
})
