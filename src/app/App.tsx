import { lazy, Suspense, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { regionalFor, type Regional } from '../data/regional'
import { browserStore, type WorksheetStore } from '../data/storage'
import { usedColumnCount } from '../data/worksheet'
import { ImportDialog } from '../files/ImportDialog'
import { useProject } from '../files/useProject'
import { useI18n } from '../i18n/context'
import { isLang, LANG_NAMES, LANGS } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { useWorksheet } from '../worksheet/useWorksheet'
import { WorksheetPane } from '../worksheet/WorksheetPane'
import { MenuBar } from './MenuBar'
import { allLeaves, isCommandId, MENUS, type CommandId, type MenuLeaf, type MenuNode } from './menus'
import { OutputPane, type NewOutputEntry, type OutputEntry } from './OutputPane'
import { matchesShortcut } from './shortcuts'

interface AppProps {
  /** Where the worksheet is kept between visits. Default: the browser's IndexedDB. */
  store?: WorksheetStore
  /** Number and date conventions. Default: the browser's locale. */
  regional?: Regional
}

/** The guide, its Markdown renderer and texts load only when Help is first opened. */
const GuideDialog = lazy(() => import('../guide/GuideDialog').then((module) => ({ default: module.GuideDialog })))

/** Commands that have a keyboard shortcut, from the menu data. */
const SHORTCUTS = [...allLeaves()].flatMap(([id, leaf]) => (leaf.shortcut && isCommandId(id) ? [{ id, shortcut: leaf.shortcut }] : []))

export function App({ store, regional }: AppProps) {
  const { t, lang, setLang } = useI18n()
  const langId = useId()
  const activeStore = useMemo(() => store ?? browserStore(), [store])
  const formats = useMemo(() => regional ?? regionalFor(navigator.language), [regional])
  const sheet = useWorksheet(activeStore)

  const [entries, setEntries] = useState<OutputEntry[]>([])
  const nextId = useRef(1)
  const log = useCallback((entry: NewOutputEntry) => {
    const id = nextId.current++
    setEntries((previous) => [...previous, { ...entry, id }])
  }, [])
  const clearOutput = useCallback(() => setEntries([]), [])

  const project = useProject({ sheet, regional: formats, log })
  /** Open guide section, or null when the guide is closed. "" opens it at the start. */
  const [guide, setGuide] = useState<string | null>(null)

  const handlers: Record<CommandId, () => unknown> = {
    'file.new': project.newWorksheet,
    'file.open': project.open,
    'file.save': project.save,
    'file.save-as': project.saveAs,
    'file.import': project.importData,
    'file.export.csv': project.exportCsv,
    'file.export.xlsx': project.exportXlsx,
    'help.guide': () => setGuide(''),
    'help.shortcuts': () => setGuide('shortcuts'),
    'help.about': () => setGuide('about'),
  }
  // Keyboard shortcuts and the menu call the latest handlers.
  const handlersRef = useRef(handlers)
  useLayoutEffect(() => {
    handlersRef.current = handlers
  })

  const handleSelect = useCallback(
    (leaf: MenuLeaf, trail: readonly MenuNode[]) => {
      const id = trail.map((node) => node.id).join('.')
      if (isCommandId(id)) void handlersRef.current[id]()
      else log({ kind: 'planned', leaf, trail })
    },
    [log],
  )

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || document.querySelector('dialog[open]')) return
      const match = SHORTCUTS.find(({ shortcut }) => matchesShortcut(event, shortcut))
      if (!match) return
      event.preventDefault() // Keep the browser's own Save page / Open file dialogs away.
      void handlersRef.current[match.id]()
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [])

  useEffect(() => {
    document.title = project.name ? `${project.dirty ? '• ' : ''}${project.name} — StatLab SPC` : 'StatLab SPC'
  }, [project.name, project.dirty])

  return (
    <div className="app">
      <header className="appbar">
        <h1 className="brand">
          <img className="brand__logo" src="/favicon.svg" alt="" width="24" height="24" />
          <span className="brand__name">{t(ui.appName)}</span>
          <span className="brand__edition">{t(ui.appEdition)}</span>
        </h1>
        <MenuBar menus={MENUS} label={t(ui.mainMenu)} onSelect={handleSelect} />
        <div className="appbar__tools">
          {project.name && (
            <span className="appbar__project" title={project.name}>
              {project.name}
              {project.dirty && (
                <>
                  <span className="appbar__dirty" aria-hidden="true">
                    •
                  </span>
                  <span className="sr-only">, {t(ui.unsavedChanges)}</span>
                </>
              )}
            </span>
          )}
          <label htmlFor={langId} className="sr-only">
            {t(ui.language)}
          </label>
          <select
            id={langId}
            className="lang-select"
            value={lang}
            onChange={(event) => {
              if (isLang(event.target.value)) setLang(event.target.value)
            }}
          >
            {LANGS.map((code) => (
              <option key={code} value={code} lang={code}>
                {LANG_NAMES[code]}
              </option>
            ))}
          </select>
        </div>
      </header>

      <main className="workspace">
        <OutputPane entries={entries} onClear={clearOutput} />
        <WorksheetPane sheet={sheet} regional={formats} onDropFile={(file) => void project.openFile(file)} />
      </main>

      <footer className="statusbar">
        <span>{t(ui.dataStaysLocal)}</span>
        <span className="statusbar__build">{t(ui.build, { commit: __APP_COMMIT__ })}</span>
      </footer>

      {guide !== null && (
        <Suspense fallback={null}>
          <GuideDialog section={guide || undefined} onClose={() => setGuide(null)} />
        </Suspense>
      )}

      {project.importSource && (
        <ImportDialog
          source={project.importSource}
          regional={formats}
          worksheetHasData={usedColumnCount(sheet.worksheet) > 0}
          onImport={project.applyImport}
          onCancel={project.cancelImport}
        />
      )}
    </div>
  )
}
