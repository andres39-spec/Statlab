import { fireEvent, screen, waitFor, within } from '@testing-library/dom'
import userEvent from '@testing-library/user-event'
import { renderApp } from '../test/renderApp'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { Regional } from '../data/regional'
import type { WorksheetStore } from '../data/storage'
import type { Worksheet } from '../data/worksheet'
import type { SavedEntry } from '../output/entries'
import type { SessionStore } from '../output/session'
import { DEFAULT_REPORT } from '../report/settings'
import { downloadName } from './fileAccess'
import { parseProject, projectToJson } from './project'

const MX: Regional = { decimal: '.', dateOrder: 'dmy' }
const noStore: WorksheetStore = { load: async () => null, save: async () => {} }
const noSession: SessionStore = { load: async () => null, save: async () => {} }

/** A project file as another computer would have saved it. */
const projectFile = (worksheet: Worksheet, output: SavedEntry[] = [], savedBy = '', title = '') =>
  projectToJson(
    { worksheet, info: { title, description: '' }, output, report: DEFAULT_REPORT },
    { now: new Date(Date.UTC(2026, 11, 1, 15, 30)), savedBy, app: 'test' },
  )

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

function setup({ author = '' } = {}) {
  const user = userEvent.setup()
  renderApp({ store: noStore, session: noSession, author, regional: MX })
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

  it('drops accents from a download’s name as v1 did, the spacing ones too', async () => {
    const { user } = setup()
    const name = 'Línea ^3`´·¸ \u02c6x \u0483線.statlab'
    chooseFiles(new File([projectFile({ columns: [{ name: 'W', type: 'numeric', values: [1] }] })], name))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(lastLogEntry()).toContain('Opened'))
    const downloads = captureDownloads()
    await choose(user, 'File', 'Save project')
    await waitFor(() => expect(downloads).toHaveLength(1))
    expect(downloads[0].name).toBe(downloadName(name))
    expect(downloads[0].name).toBe('Linea 3 x _.statlab')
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
    chooseFiles(new File([projectFile(worksheet)], 'line-3.statlab'))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(lastLogEntry()).toContain('Opened line-3.statlab: 2 columns, 3 rows and 0 items of output.'))
    expect([cell(-1, 0), cell(2, 0)]).toEqual(['Width', '4.1'])
    expect(document.title).toBe('line-3.statlab — StatLab SPC')

    await user.click(screen.getByRole('grid', { name: 'Worksheet' }).querySelector('[data-row="3"][data-col="0"]') as Element)
    await user.keyboard('4.3{Enter}')
    expect(document.title).toBe('• line-3.statlab — StatLab SPC')
    expect(screen.getByText(/unsaved changes/)).toBeTruthy()

    // Undoing back to what was opened is no longer a change, as in v1; redoing is again.
    await user.keyboard('{Control>}z{/Control}')
    await waitFor(() => expect(document.title).toBe('line-3.statlab — StatLab SPC'))
    await user.keyboard('{Control>}y{/Control}')
    await waitFor(() => expect(document.title).toBe('• line-3.statlab — StatLab SPC'))
  })

  it('stays saved after Ctrl+Z with nothing to undo', async () => {
    const { user } = setup()
    chooseFiles(new File([projectFile({ columns: [{ name: 'Width', type: 'numeric', values: [4.2] }] })], 'line-3.statlab'))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(document.title).toBe('line-3.statlab — StatLab SPC'))
    await user.keyboard('{Control>}z{/Control}{Control>}y{/Control}')
    expect(document.title).toBe('line-3.statlab — StatLab SPC')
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
    expect(await screen.findByText('Drop the file to open or import it')).toBeTruthy()
    fireEvent.drop(pane, { dataTransfer })
    expect(await screen.findByRole('dialog', { name: 'Import data: medidas.csv' })).toBeTruthy()
  })
})

describe('Sharing a project', () => {
  const worksheet: Worksheet = { columns: [{ name: 'Bore', type: 'numeric', values: [20.01, 20.02] }] }
  const coworkerOutput: SavedEntry[] = [
    {
      id: 'e-1',
      createdAt: '2026-12-01T15:00:00.000Z',
      author: 'Luis',
      kind: 'analysis',
      analysis: 'stat.basic.descriptive',
      title: { en: 'Descriptive statistics', es: 'Estadísticas descriptivas' },
      code: 'print(1)',
      fileName: 'descriptive_statistics.py',
      status: {
        state: 'done',
        result: {
          kind: 'descriptive',
          rows: [
            {
              name: 'Bore',
              decimals: 2,
              stats: { N: 2, 'N*': 0, Mean: 20.015, 'SE Mean': 0.005, StDev: 0.00707, Minimum: 20.01, Q1: 20.01, Median: 20.015, Q3: 20.02, Maximum: 20.02 },
            },
          ],
        },
      },
    },
    { id: 'e-2', createdAt: '2026-12-01T15:10:00.000Z', author: 'Luis', kind: 'note', text: 'Ana, can you check the gauge?' },
  ]

  async function addNote(user: ReturnType<typeof userEvent.setup>, text: string) {
    await user.click(screen.getByRole('button', { name: 'Add note' }))
    await user.type(screen.getByRole('textbox', { name: 'Note text' }), text)
    await user.click(screen.getByRole('button', { name: 'Save note' }))
  }

  it('opens a coworker’s project with its results, notes and who saved it', async () => {
    const { user } = setup()
    chooseFiles(new File([projectFile(worksheet, coworkerOutput, 'Luis')], 'bore.statlab'))
    await choose(user, 'File', 'Open project…')
    await waitFor(() => expect(lastLogEntry()).toMatch(/Opened bore\.statlab, last saved by Luis on .+: 1 columns, 2 rows and 2 items of output\./))
    const entries = within(log()).getAllByRole('article')
    expect(entries[0].textContent).toContain('Descriptive statistics')
    // The result's tables load with the first result shown.
    expect(await within(entries[0]).findAllByRole('cell', { name: '20.0150' }, { timeout: 5000 })).toHaveLength(2) // Mean and median.
    expect(entries[0].textContent).toContain('by Luis')
    expect(entries[1].textContent).toContain('Ana, can you check the gauge?')
  })

  it('saves notes, signed by their author, with the project, and reads them back', async () => {
    const { user } = setup({ author: 'Ana' })
    await addNote(user, 'Gauge checked: OK.')
    expect(lastLogEntry()).toContain('by Ana')
    const downloads = captureDownloads()
    await choose(user, 'File', 'Save project')
    await waitFor(() => expect(downloads).toHaveLength(1))
    const saved = parseProject(await downloads[0].blob.text())
    if ('error' in saved) throw new Error(saved.error)
    expect(saved.savedBy).toBe('Ana')
    expect(saved.output).toHaveLength(1) // The "Saved" message is about this session only.
    expect(saved.output[0]).toMatchObject({ kind: 'note', text: 'Gauge checked: OK.', author: 'Ana' })
  })

  it('edits a note', async () => {
    const { user } = setup()
    await addNote(user, 'First try')
    await user.click(within(log()).getByRole('button', { name: 'Edit' }))
    const field = screen.getByRole('textbox', { name: 'Note text' })
    await user.clear(field)
    await user.type(field, 'Second try{Control>}{Enter}{/Control}')
    expect(lastLogEntry()).toContain('Second try')
    expect(lastLogEntry()).toContain('edited')
  })

  it('removes an entry and puts it back with Undo', async () => {
    const { user } = setup()
    await addNote(user, 'Keep me')
    await user.click(screen.getByRole('button', { name: 'Remove “Note” from the output' }))
    expect(within(log()).queryAllByRole('article')).toHaveLength(0)
    expect(screen.getByText('Removed 1 item from the output.')).toBeTruthy()
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Undo' }))
    await user.click(screen.getByRole('button', { name: 'Undo' }))
    expect(lastLogEntry()).toContain('Keep me')
  })

  it('downloads a copy to share without changing where Save writes', async () => {
    const { user } = setup({ author: 'Ana' })
    await addNote(user, 'For Luis')
    const downloads = captureDownloads()
    await choose(user, 'File', 'Download a copy to share')
    await waitFor(() => expect(downloads.map((d) => d.name)).toEqual(['Untitled.statlab']))
    const copy = parseProject(await downloads[0].blob.text())
    expect('error' in copy ? [] : copy.output.map((entry) => entry.kind)).toEqual(['note'])
    expect(lastLogEntry()).toContain('Send it to a coworker')
    expect(document.title).toBe('StatLab SPC') // Still an unsaved, untitled project.
  })

  it('asks before an open replaces unsaved work, and can be cancelled', async () => {
    const { user } = setup()
    await addNote(user, 'Unsaved thoughts')
    chooseFiles(new File([projectFile(worksheet, coworkerOutput, 'Luis')], 'bore.statlab'))
    await choose(user, 'File', 'Open project…')
    const prompt = await screen.findByRole('dialog', { name: 'Save your changes?' })
    expect(prompt.textContent).toContain('Save the work in Untitled.statlab first?')
    await user.click(within(prompt).getByRole('button', { name: 'Cancel' }))
    expect(lastLogEntry()).toContain('Unsaved thoughts')

    await choose(user, 'File', 'Open project…')
    await user.click(within(await screen.findByRole('dialog', { name: 'Save your changes?' })).getByRole('button', { name: 'Don’t save' }))
    await waitFor(() => expect(lastLogEntry()).toContain('Opened bore.statlab'))
    expect(log().textContent).not.toContain('Unsaved thoughts')
  })

  it('saves first when asked, then opens', async () => {
    const { user } = setup()
    await addNote(user, 'Worth keeping')
    const downloads = captureDownloads()
    chooseFiles(new File([projectFile(worksheet, coworkerOutput)], 'bore.statlab'))
    await choose(user, 'File', 'Open project…')
    await user.click(within(await screen.findByRole('dialog', { name: 'Save your changes?' })).getByRole('button', { name: 'Save' }))
    await waitFor(() => expect(lastLogEntry()).toContain('Opened bore.statlab'))
    const saved = parseProject(await downloads[0].blob.text())
    expect('error' in saved ? [] : saved.output.map((entry) => entry.kind === 'note' && entry.text)).toEqual(['Worth keeping'])
  })

  it('starts a new project with empty output after asking', async () => {
    const { user } = setup()
    await addNote(user, 'Old project')
    await choose(user, 'File', 'New project')
    await user.click(within(await screen.findByRole('dialog', { name: 'Save your changes?' })).getByRole('button', { name: 'Don’t save' }))
    expect(log().textContent).not.toContain('Old project')
    expect(lastLogEntry()).toContain('Started a new project')
  })

  it('keeps the project title and the user’s name from Project details', async () => {
    const { user } = setup()
    await choose(user, 'File', 'Project details…')
    const dialog = await screen.findByRole('dialog', { name: 'Project details' })
    await user.type(within(dialog).getByRole('textbox', { name: 'Project title' }), 'Line 3 bore study')
    await user.type(within(dialog).getByRole('textbox', { name: 'Your name' }), 'Ana')
    await user.click(within(dialog).getByRole('button', { name: 'Save details' }))
    expect(localStorage.getItem('statlab.author')).toBe('Ana')
    const downloads = captureDownloads()
    await choose(user, 'File', 'Save project')
    await waitFor(() => expect(downloads).toHaveLength(1))
    const saved = parseProject(await downloads[0].blob.text())
    expect('error' in saved ? null : [saved.info.title, saved.savedBy]).toEqual(['Line 3 bore study', 'Ana'])
  })

  it('builds a report of the project and keeps its choices in the project file', async () => {
    const { user } = setup({ author: 'Ana' })
    await addNote(user, 'Bore is centred')
    await choose(user, 'File', 'Report…')
    const dialog = await screen.findByRole('dialog', { name: 'Report' }, { timeout: 5000 })
    expect(within(dialog).getByTitle('Report preview').getAttribute('srcdoc')).toContain('Bore is centred')
    await user.click(within(dialog).getByRole('checkbox', { name: /^Cover/ }))
    await user.click(within(dialog).getByRole('button', { name: 'Close' }))
    const downloads = captureDownloads()
    await choose(user, 'File', 'Download a copy to share')
    await waitFor(() => expect(downloads).toHaveLength(1))
    const copy = parseProject(await downloads[0].blob.text())
    expect('error' in copy ? null : copy.report).toEqual({ toggled: ['cover'], paper: 'auto' })
  })
})
