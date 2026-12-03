import { useState } from 'react'
import { undoKeys } from '../app/shortcuts'
import type { Regional } from '../data/regional'
import { emptyWorksheet, rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { ProjectInfo } from '../output/entries'
import type { ProjectSession } from '../output/session'
import { EMPTY_SESSION } from '../output/session'
import type { Output } from '../output/useOutput'
import type { WorksheetState } from '../worksheet/useWorksheet'
import { csvBlob, csvOptionsFor, worksheetToCsv } from './csv'
import { decodeText } from './detect'
import { chooseFile, download, downloadName, saveFile, type FileKind, type SaveResult } from './fileAccess'
import type { ImportSource } from './ImportDialog'
import { countData, importRows, type ImportOptions } from './importData'
import { parseProject, projectToJson, PROJECT_EXTENSION, type ProjectError } from './project'
import { looksLikeRecipeText } from './recipeFile'
import { readWorkbook, worksheetToXlsx } from './xlsx'

interface Project {
  /** File name, such as line-3.statlab. */
  name: string
  /** Where Save writes without asking, when the browser allows it. */
  handle: FileSystemFileHandle | null
  /** The worksheet and output revision as last saved or opened, to tell whether there are unsaved changes. */
  saved: { worksheet: Worksheet; revision: number }
}

/** A step that would replace the work in progress, waiting for the user to save it or not. */
export interface UnsavedPrompt {
  action: 'open' | 'new'
  /** The project's name, or Untitled. */
  name: string
  save: () => Promise<void>
  discard: () => void
  cancel: () => void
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
  output: Output
  /** Who saves, from Project details: written into the file. */
  author: string
  regional: Regional
  /** Show a recipe that was opened like a project, such as a whole project an AI assistant wrote, in Run recipe. */
  onRecipe?: (name: string, text: string) => void
}

/**
 * The File menu: project files (worksheet, output and details together), data import and
 * export, sharing a copy, and the project's name and saved state.
 */
export function useProject({ sheet, output, author, regional, onRecipe }: UseProjectOptions) {
  const { t, lang } = useI18n()
  const [project, setProject] = useState<Project | null>(null)
  const [importSource, setImportSource] = useState<ImportSource | null>(null)
  const [unsaved, setUnsaved] = useState<UnsavedPrompt | null>(null)
  const { edit, getWorksheet } = sheet
  const { log } = output

  /** Log a message. Messages about files are about this session only, so they are not saved with the project. */
  const message = (title: Localized, text: Localized, vars?: Record<string, string>, tone: 'info' | 'error' = 'info', keep = false) =>
    log({ kind: 'message', title, text, vars, tone, ...(keep ? {} : { transient: true }) })
  const dateTime = (iso: string) => new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(iso))
  const count = (n: number) => new Intl.NumberFormat(lang).format(n)

  const kinds = {
    project: { description: t(ui.fileKindProject), mime: 'application/json', extensions: [PROJECT_EXTENSION] },
    recipe: { description: t(ui.fileKindRecipe), mime: 'application/json', extensions: ['.json'] },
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

  /** The file's name, or one made from the project title, or Untitled. */
  const currentName = () => {
    if (project) return project.name
    const title = output.info.title.replace(/[/\\:*?"<>|]+/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 80)
    return `${title || t(ui.untitled)}${PROJECT_EXTENSION}`
  }

  /** Whether there is work that replacing the project would lose. */
  const hasUnsavedWork = () => {
    if (project) return getWorksheet() !== project.saved.worksheet || output.getRevision() !== project.saved.revision
    const session = output.getSession()
    return usedColumnCount(getWorksheet()) > 0 || session.output.length > 0 || session.info.title !== '' || session.info.description !== ''
  }

  /** Run a step that replaces the project, after asking to save unsaved work. */
  const afterSaving = (action: UnsavedPrompt['action'], run: () => void | Promise<void>) => {
    if (!hasUnsavedWork()) {
      void run()
      return
    }
    setUnsaved({
      action,
      name: currentName(),
      save: async () => {
        setUnsaved(null)
        if (await save(false)) await run()
      },
      discard: () => {
        setUnsaved(null)
        void run()
      },
      cancel: () => setUnsaved(null),
    })
  }

  const startNew = () => {
    if (getWorksheet().columns.length > 0) edit(() => ({ worksheet: emptyWorksheet(), conversions: [] }))
    output.replace(EMPTY_SESSION)
    setProject(null)
    message(ui.logNewTitle, ui.logNew, { undo: undoKeys() })
  }

  const newProject = () => afterSaving('new', startNew)

  /** Open a project file's text; false if it isn't one, after saying why. */
  const openProjectText = (name: string, text: string, handle: FileSystemFileHandle | null): boolean => {
    const result = parseProject(text)
    if ('error' in result) {
      message(ui.logOpenTitle, PROJECT_ERRORS[result.error], { name }, 'error')
      return false
    }
    edit(() => ({ worksheet: result.worksheet, conversions: [] }))
    const session: ProjectSession = { info: result.info, output: result.output, report: result.report }
    const revision = output.replace(session)
    setProject({ name, handle, saved: { worksheet: result.worksheet, revision } })
    const vars = {
      name,
      columns: count(usedColumnCount(result.worksheet)),
      rows: count(rowCount(result.worksheet)),
      results: count(result.output.length),
    }
    if (result.savedBy && result.savedAt) message(ui.logOpenTitle, ui.logOpenedBy, { ...vars, by: result.savedBy, when: dateTime(result.savedAt) })
    else message(ui.logOpenTitle, ui.logOpened, vars)
    if (result.skipped > 0) message(ui.logOpenTitle, ui.logSkipped, { name, count: count(result.skipped) }, 'error')
    return true
  }

  /** Open a project from text fetched from elsewhere, such as an example, after asking to save unsaved work. */
  const openText = (name: string, text: string, onOpened?: () => void) =>
    afterSaving('open', () => {
      if (openProjectText(name, text, null)) onOpened?.()
    })

  /**
   * Start a new project with these data and details, after asking to save unsaved work, then
   * call `then` to fill its output (a recipe that brings its own data).
   */
  const startProject = (worksheet: Worksheet, info: ProjectInfo, then: () => void) =>
    afterSaving('open', () => {
      edit(() => ({ worksheet, conversions: [] }))
      output.replace({ ...EMPTY_SESSION, info })
      setProject(null)
      then()
    })

  /**
   * Open whatever file the user picked or dropped: a project opens, a recipe (or a project an AI
   * assistant wrote as one) goes to Run recipe, data files go to the import dialog.
   */
  const openFile = async (file: File, handle: FileSystemFileHandle | null = null) => {
    const name = file.name
    const extension = extensionOf(name)
    try {
      if (extension === PROJECT_EXTENSION || extension === '.json') {
        const text = await file.text()
        if (onRecipe && looksLikeRecipeText(text)) onRecipe(name, text)
        else afterSaving('open', () => void openProjectText(name, text, handle))
      } else if (extension === '.xls') {
        message(ui.logImportTitle, ui.errorLegacyXls, { name }, 'error')
      } else if (WORKBOOK_EXTENSIONS.includes(extension)) {
        setImportSource({ kind: 'workbook', name, sheets: await readWorkbook(file) })
      } else {
        const bytes = new Uint8Array(await file.arrayBuffer())
        if (looksBinary(bytes)) {
          message(ui.logImportTitle, ui.errorUnsupported, { name }, 'error')
        } else {
          const text = decodeText(bytes).text
          if (onRecipe && looksLikeRecipeText(text)) onRecipe(name, text)
          else setImportSource({ kind: 'text', name, text })
        }
      }
    } catch {
      message(ui.logImportTitle, ui.errorRead, { name }, 'error')
    }
  }

  const open = async () => {
    const chosen = await chooseFile([kinds.project, kinds.recipe])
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
    message(
      ui.logImportTitle,
      ui.logImported,
      { name: importSource.name, columns: count(size.columns), rows: count(size.rows) },
      'info',
      true,
    )
    setImportSource(null)
  }

  const reportSave = (result: SaveResult, title: Localized, done: Localized, downloaded: Localized, name: string) => {
    if (result.status === 'saved') message(title, result.downloaded ? downloaded : done, { name: result.name })
    else if (result.status === 'failed') message(title, ui.errorSave, { name }, 'error')
  }

  /** The project file as it would be saved right now, and what it saved. */
  const projectBlob = () => {
    commitPendingEdit()
    const worksheet = getWorksheet()
    const revision = output.getRevision()
    const json = projectToJson({ worksheet, ...output.getSession() }, { savedBy: author, app: __APP_COMMIT__ })
    return { blob: new Blob([json], { type: 'application/json' }), saved: { worksheet, revision } }
  }

  /** Save the project; resolves to whether it was saved. */
  const save = async (saveAs: boolean): Promise<boolean> => {
    const name = currentName()
    const { blob, saved } = projectBlob()
    const result = await saveFile(blob, { suggestedName: name, kind: kinds.project, handle: saveAs ? null : project?.handle })
    if (result.status === 'saved') setProject({ name: result.name, handle: result.handle, saved })
    reportSave(result, ui.logSaveTitle, ui.logSaved, ui.logSavedDownload, name)
    return result.status === 'saved'
  }

  /** Download the project as a file to send to someone, without changing where Save writes. */
  const downloadCopy = () => {
    const name = downloadName(currentName())
    download(projectBlob().blob, name)
    message(ui.logCopyTitle, ui.logCopied, { name })
  }

  /** The project file as it would be downloaded now, for the report's ZIP. */
  const projectFile = () => ({ name: downloadName(currentName()), blob: projectBlob().blob })

  const exportData = async (format: 'csv' | 'xlsx') => {
    commitPendingEdit()
    const worksheet = getWorksheet()
    if (usedColumnCount(worksheet) === 0) {
      message(ui.logExportTitle, ui.errorEmptyExport, undefined, 'error')
      return
    }
    const base = currentName().replace(/\.statlab$/i, '')
    const name = `${base}.${format}`
    const blob = format === 'csv' ? csvBlob(worksheetToCsv(worksheet, csvOptionsFor(regional))) : await worksheetToXlsx(worksheet)
    const result = await saveFile(blob, { suggestedName: name, kind: format === 'csv' ? kinds.csv : kinds.xlsx })
    reportSave(result, ui.logExportTitle, ui.logExported, ui.logExportedDownload, name)
  }

  return {
    name: project?.name ?? null,
    dirty: project !== null && (sheet.worksheet !== project.saved.worksheet || output.revision !== project.saved.revision),
    importSource,
    /** Asking whether to save before the project is replaced, or null. */
    unsaved,
    newProject,
    open,
    save: () => save(false),
    saveAs: () => save(true),
    downloadCopy,
    projectFile,
    importData,
    exportCsv: () => exportData('csv'),
    exportXlsx: () => exportData('xlsx'),
    openFile,
    openText,
    startProject,
    applyImport,
    cancelImport: () => setImportSource(null),
  }
}
