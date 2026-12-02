import { useState } from 'react'
import type { NewOutputEntry } from '../app/OutputPane'
import { undoKeys } from '../app/shortcuts'
import type { Regional } from '../data/regional'
import { emptyWorksheet, rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { WorksheetState } from '../worksheet/useWorksheet'
import { csvBlob, csvOptionsFor, worksheetToCsv } from './csv'
import { decodeText } from './detect'
import { chooseFile, saveFile, type FileKind, type SaveResult } from './fileAccess'
import type { ImportSource } from './ImportDialog'
import { countData, importRows, type ImportOptions } from './importData'
import { parseProject, projectToJson, PROJECT_EXTENSION, type ProjectError } from './project'
import { readWorkbook, worksheetToXlsx } from './xlsx'

interface Project {
  /** File name, such as line-3.statlab. */
  name: string
  /** Where Save writes without asking, when the browser allows it. */
  handle: FileSystemFileHandle | null
  /** The worksheet as last saved or opened, to tell whether there are unsaved changes. */
  saved: Worksheet
}

const TEXT_EXTENSIONS = ['.csv', '.tsv', '.txt', '.tab', '.dat']
const WORKBOOK_EXTENSIONS = ['.xlsx', '.xlsm']

const extensionOf = (name: string) => {
  const dot = name.lastIndexOf('.')
  return dot < 0 ? '' : name.slice(dot).toLowerCase()
}

const hasUtf16Mark = (bytes: Uint8Array) => (bytes[0] === 0xff && bytes[1] === 0xfe) || (bytes[0] === 0xfe && bytes[1] === 0xff)

/** A NUL byte in the first few kilobytes means a binary file (images, PDFs...), unless it is UTF-16 text. */
const looksBinary = (bytes: Uint8Array) => !hasUtf16Mark(bytes) && bytes.subarray(0, 8192).includes(0)

const PROJECT_ERRORS: Record<ProjectError, Localized> = {
  'not-a-project': ui.errorNotProject,
  'newer-version': ui.errorNewerProject,
  damaged: ui.errorDamagedProject,
}

/** Leave the cell editor so the value being typed is part of what gets saved. */
function commitPendingEdit() {
  const active = document.activeElement
  if (active instanceof HTMLInputElement && active.classList.contains('ws__editor')) active.blur()
}

interface UseProjectOptions {
  sheet: WorksheetState
  regional: Regional
  log: (entry: NewOutputEntry) => void
}

/** The File menu: project files, data import and export, and the project's name and saved state. */
export function useProject({ sheet, regional, log }: UseProjectOptions) {
  const { t, lang } = useI18n()
  const [project, setProject] = useState<Project | null>(null)
  const [importSource, setImportSource] = useState<ImportSource | null>(null)
  const { edit, getWorksheet } = sheet

  const message = (title: Localized, text: Localized, vars?: Record<string, string>, tone: 'info' | 'error' = 'info') =>
    log({ kind: 'message', title, text, vars, tone })
  const count = (n: number) => new Intl.NumberFormat(lang).format(n)

  const kinds = {
    project: { description: t(ui.fileKindProject), mime: 'application/json', extensions: [PROJECT_EXTENSION] },
    data: {
      description: t(ui.fileKindData),
      mime: 'text/plain',
      extensions: [...TEXT_EXTENSIONS, ...WORKBOOK_EXTENSIONS],
    },
    csv: { description: t(ui.fileKindCsv), mime: 'text/csv', extensions: ['.csv'] },
    xlsx: {
      description: t(ui.fileKindXlsx),
      mime: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
      extensions: ['.xlsx'],
    },
  } satisfies Record<string, FileKind>

  const newWorksheet = () => {
    if (getWorksheet().columns.length > 0) edit(() => ({ worksheet: emptyWorksheet(), conversions: [] }))
    setProject(null)
    message(ui.logNewTitle, ui.logNew, { undo: undoKeys() })
  }

  const openProjectText = (name: string, text: string, handle: FileSystemFileHandle | null) => {
    const result = parseProject(text)
    if ('error' in result) {
      message(ui.logOpenTitle, PROJECT_ERRORS[result.error], { name }, 'error')
      return
    }
    edit(() => ({ worksheet: result.worksheet, conversions: [] }))
    setProject({ name, handle, saved: result.worksheet })
    message(ui.logOpenTitle, ui.logOpened, {
      name,
      columns: count(usedColumnCount(result.worksheet)),
      rows: count(rowCount(result.worksheet)),
    })
  }

  /** Open whatever file the user picked or dropped: a project opens, data files go to the import dialog. */
  const openFile = async (file: File, handle: FileSystemFileHandle | null = null) => {
    const name = file.name
    const extension = extensionOf(name)
    try {
      if (extension === PROJECT_EXTENSION || extension === '.json') {
        openProjectText(name, await file.text(), handle)
      } else if (extension === '.xls') {
        message(ui.logImportTitle, ui.errorLegacyXls, { name }, 'error')
      } else if (WORKBOOK_EXTENSIONS.includes(extension)) {
        setImportSource({ kind: 'workbook', name, sheets: await readWorkbook(file) })
      } else {
        const bytes = new Uint8Array(await file.arrayBuffer())
        if (looksBinary(bytes)) {
          message(ui.logImportTitle, ui.errorUnsupported, { name }, 'error')
        } else {
          setImportSource({ kind: 'text', name, text: decodeText(bytes).text })
        }
      }
    } catch {
      message(ui.logImportTitle, ui.errorRead, { name }, 'error')
    }
  }

  const open = async () => {
    const chosen = await chooseFile([kinds.project])
    if (chosen) await openFile(chosen.file, chosen.handle)
  }

  const importData = async () => {
    const chosen = await chooseFile([kinds.data])
    if (chosen) await openFile(chosen.file)
  }

  const applyImport = (rows: string[][], options: ImportOptions) => {
    if (!importSource) return
    edit((worksheet) => importRows(worksheet, rows, options))
    const size = countData(rows, options.header)
    message(ui.logImportTitle, ui.logImported, {
      name: importSource.name,
      columns: count(size.columns),
      rows: count(size.rows),
    })
    setImportSource(null)
  }

  const reportSave = (result: SaveResult, title: Localized, done: Localized, downloaded: Localized, name: string) => {
    if (result.status === 'saved') message(title, result.downloaded ? downloaded : done, { name: result.name })
    else if (result.status === 'failed') message(title, ui.errorSave, { name }, 'error')
  }

  const save = async (saveAs: boolean) => {
    commitPendingEdit()
    const worksheet = getWorksheet()
    const name = project?.name ?? `${t(ui.untitled)}${PROJECT_EXTENSION}`
    const blob = new Blob([projectToJson(worksheet)], { type: 'application/json' })
    const result = await saveFile(blob, { suggestedName: name, kind: kinds.project, handle: saveAs ? null : project?.handle })
    if (result.status === 'saved') setProject({ name: result.name, handle: result.handle, saved: worksheet })
    reportSave(result, ui.logSaveTitle, ui.logSaved, ui.logSavedDownload, name)
  }

  const exportData = async (format: 'csv' | 'xlsx') => {
    commitPendingEdit()
    const worksheet = getWorksheet()
    if (usedColumnCount(worksheet) === 0) {
      message(ui.logExportTitle, ui.errorEmptyExport, undefined, 'error')
      return
    }
    const base = project ? project.name.replace(/\.statlab$/i, '') : t(ui.untitled)
    const name = `${base}.${format}`
    const blob = format === 'csv' ? csvBlob(worksheetToCsv(worksheet, csvOptionsFor(regional))) : await worksheetToXlsx(worksheet)
    const result = await saveFile(blob, { suggestedName: name, kind: format === 'csv' ? kinds.csv : kinds.xlsx })
    reportSave(result, ui.logExportTitle, ui.logExported, ui.logExportedDownload, name)
  }

  return {
    name: project?.name ?? null,
    dirty: project !== null && sheet.worksheet !== project.saved,
    importSource,
    newWorksheet,
    open,
    save: () => save(false),
    saveAs: () => save(true),
    importData,
    exportCsv: () => exportData('csv'),
    exportXlsx: () => exportData('xlsx'),
    openFile,
    applyImport,
    cancelImport: () => setImportSource(null),
  }
}
