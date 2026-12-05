import { lazy, Suspense, useCallback, useEffect, useId, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react'
import { RUST_COMMANDS } from '../analyses/rustCommands'
import { finishedStatus, runIn, type AnalysisId, type AnalysisRun, type AnalysisStatus } from '../analyses/types'
import { columnLabel } from '../data/format'
import { deleteColumns, deleteRows, insertColumns, insertRows } from '../data/operations'
import { regionalFor, type Regional } from '../data/regional'
import { learnLink } from './learnLinks'
import { browserStore, type WorksheetStore } from '../data/storage'
import { rowCount, usedColumnCount, type Range, type Worksheet } from '../data/worksheet'
import { EngineError, pythonEngine, type Engine } from '../engine/engine'
import { useEngineState } from '../engine/useEngineState'
import { ImportDialog } from '../files/ImportDialog'
import { ProjectDetailsDialog, UnsavedDialog } from '../files/ProjectDialogs'
import { useProject } from '../files/useProject'
import { useI18n } from '../i18n/context'
import { isLang, LANG_NAMES, LANGS, plural, type Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { useAuthor } from '../output/author'
import { browserSessionStore, type SessionStore } from '../output/session'
import { useOutput } from '../output/useOutput'
import type { LogText } from '../tools/ToolDialog'
import type { ToolId } from '../tools/ToolHost'
import type { RecipeItem, RecipeKind } from '../recipes/RecipeDialogs'
import { useWorksheet } from '../worksheet/useWorksheet'
import { WorksheetPane } from '../worksheet/WorksheetPane'
import { commandTitle } from './commandTitle'
import { MenuBar } from './MenuBar'
import { allLeaves, isCommandId, MENUS, type CommandId, type MenuLeaf, type MenuNode } from './menus'
import { OutputPane } from './OutputPane'
import { useFollowData, useLiveResults } from './useLiveResults'
import { NO_UPDATE, type AppUpdate, type UpdateStatus } from './serviceWorker'
import { matchesShortcut } from './shortcuts'

interface AppProps {
  /** Where the worksheet is kept between visits. Default: the browser's IndexedDB. */
  store?: WorksheetStore
  /** Where the output, project details and report settings are kept between visits. Default: the browser's IndexedDB. */
  session?: SessionStore
  /** The user's name for notes and saved projects. Default: as kept in this browser. */
  author?: string
  /** Number and date conventions. Default: the browser's locale. */
  regional?: Regional
  /** Runs the analyses. Default: Python (Pyodide) in a web worker. */
  engine?: Engine
  /** New versions of the app, from the service worker. Default: none. */
  updates?: AppUpdate
  /** Whether results run again by themselves when their data change. Default: as kept in this browser (on). */
  follow?: boolean
}

/** The guide, its Markdown renderer and texts load only when Help is first opened. */
const GuideDialog = lazy(() => import('../guide/GuideDialog').then((module) => ({ default: module.GuideDialog })))

/** The Data and Calc dialogs load together when one is first opened. */
const ToolHost = lazy(() => import('../tools/ToolHost').then((module) => ({ default: module.ToolHost })))

/** The analysis dialogs load together when one is first opened. */
const AnalysisHost = lazy(() => import('../analyses/AnalysisHost').then((module) => ({ default: module.AnalysisHost })))

/** The super calculator loads when first opened. */
const ReportDialog = lazy(() => import('../report/ReportDialog').then((module) => ({ default: module.ReportDialog })))
const SuperCalculator = lazy(() => import('../tools/SuperCalculator').then((module) => ({ default: module.SuperCalculator })))
const ExamplesDialog = lazy(() => import('../examples/ExamplesDialog').then((module) => ({ default: module.ExamplesDialog })))
/** File › Run recipe and Save recipe and Help › StatLab for AI assistants load together, with the recipe code, when one first opens. */
const RecipeHost = lazy(() => import('../recipes/RecipeDialogs').then((module) => ({ default: module.RecipeHost })))

/** What the status bar says about updates; `ready` comes with its Reload button. */
const UPDATE_MESSAGES: Partial<Record<UpdateStatus, Localized>> = {
  checking: ui.updateChecking,
  downloading: ui.updateDownloading,
  latest: ui.updateLatest,
  failed: ui.updateFailed,
}

/** Commands that have a keyboard shortcut, from the menu data. */
const SHORTCUTS = [...allLeaves()].flatMap(([id, leaf]) => (leaf.shortcut && isCommandId(id) ? [{ id, shortcut: leaf.shortcut }] : []))

/** Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z (⌘ on a Mac). */
const isUndoRedo = (event: KeyboardEvent) =>
  (event.ctrlKey || event.metaKey) && !event.altKey && ['z', 'y'].includes(event.key.toLowerCase())

export function App({ store, session, author: initialAuthor, regional, engine = pythonEngine, updates = NO_UPDATE, follow: initialFollow }: AppProps) {
  const { t, lang, setLang } = useI18n()
  const langId = useId()
  const activeStore = useMemo(() => store ?? browserStore(), [store])
  const sessionStore = useMemo(() => session ?? browserSessionStore(), [session])
  const formats = useMemo(() => regional ?? regionalFor(navigator.language), [regional])
  const sheet = useWorksheet(activeStore)
  const engineState = useEngineState(engine)
  const updateStatus = useSyncExternalStore(updates.subscribe, () => updates.status)

  const [author, setAuthor] = useAuthor(initialAuthor)
  const output = useOutput(sessionStore, author)
  const { log, update } = output
  const [follow, setFollow] = useFollowData(initialFollow)
  const live = useLiveResults({ entries: output.entries, worksheet: sheet.worksheet, regional: formats, engine, update, follow })
  const [details, setDetails] = useState(false)
  const [report, setReport] = useState(false)
  /** The recipe dialog that is open, if any. */
  const [recipe, setRecipe] = useState<RecipeKind | null>(null)
  /** A recipe opened with File › Open or dropped, for Run recipe to start with; `serial` tells one from the next. */
  const [recipeFile, setRecipeFile] = useState<{ name: string; text: string; serial: number } | null>(null)
  const [examples, setExamples] = useState(false)
  /** Bumped to show the Output pane from its first entry, as an opened example reads from its beginning. */
  const [outputFromTop, setOutputFromTop] = useState(0)

  const project = useProject({
    sheet,
    output,
    author,
    regional: formats,
    onRecipe: (name, text) => {
      engine.start() // Load Python while the recipe is checked.
      setRecipeFile((previous) => ({ name, text, serial: (previous?.serial ?? 0) + 1 }))
      setRecipe('run')
    },
  })
  /** Open guide section, or null when the guide is closed. "" opens it at the start. */
  const [guide, setGuide] = useState<string | null>(null)
  /** The Data or Calc dialog that is open, and the selection it started from. */
  const [tool, setTool] = useState<{ id: ToolId; selection: Range } | null>(null)
  /** The analysis dialog that is open, and the selection it started from. */
  const [analysis, setAnalysis] = useState<{ id: AnalysisId; selection: Range } | null>(null)
  /** Whether the super calculator is open; the count brings focus back to it when it is asked for again. */
  const [pad, setPad] = useState({ open: false, focus: 0 })
  /** The worksheet selection, which tools start from and row and column commands act on. */
  const selectionRef = useRef<Range>({ top: 0, left: 0, bottom: 0, right: 0 })

  const { edit } = sheet
  /** Apply a Data or Calc change as one undo step, and say what it did in the Results pane. */
  const applyChange = useCallback(
    (id: CommandId, change: (worksheet: Worksheet) => Worksheet, { text, vars }: LogText) => {
      edit((worksheet) => ({ worksheet: change(worksheet), conversions: [] }))
      log({ kind: 'message', title: commandTitle(id), text, vars, tone: 'info' })
    },
    [edit, log],
  )

  /** Insert or delete the rows or columns the selection covers. */
  const rowsAndColumns = (id: 'data.insert-rows' | 'data.delete-rows' | 'data.insert-columns' | 'data.delete-columns') => {
    const { top, bottom, left, right } = selectionRef.current
    const [first, last] = [Math.max(top, 0), Math.max(bottom, 0)]
    const current = sheet.getWorksheet()
    switch (id) {
      case 'data.insert-rows': {
        const count = last - first + 1
        applyChange(id, (ws) => insertRows(ws, first, count), {
          text: plural(count, ui.logInsertedRow, ui.logInsertedRows),
          vars: { count: String(count), row: String(first + 1) },
        })
        return
      }
      case 'data.delete-rows': {
        if (first >= rowCount(current)) return
        const end = Math.min(last, rowCount(current) - 1)
        applyChange(id, (ws) => deleteRows(ws, first, last), {
          text: end === first ? ui.logDeletedRow : ui.logDeletedRows,
          vars: { first: String(first + 1), last: String(end + 1) },
        })
        return
      }
      case 'data.insert-columns': {
        const count = right - left + 1
        applyChange(id, (ws) => insertColumns(ws, left, count), {
          text: plural(count, ui.logInsertedColumn, ui.logInsertedColumns),
          vars: { count: String(count), column: columnLabel(left) },
        })
        return
      }
      case 'data.delete-columns': {
        if (left >= current.columns.length) return
        const end = Math.min(right, current.columns.length - 1)
        applyChange(id, (ws) => deleteColumns(ws, left, right), {
          text: end === left ? ui.logDeletedColumn : ui.logDeletedColumns,
          vars: { first: columnLabel(left), last: columnLabel(end) },
        })
      }
    }
  }

  const openTool = (id: ToolId) => setTool({ id, selection: selectionRef.current })
  const openAnalysis = (id: AnalysisId) => {
    if (!RUST_COMMANDS.has(id)) engine.start() // Load Python while the dialog is open; the Rust engine needs no head start.
    setAnalysis({ id, selection: selectionRef.current })
  }

  /** Run an analysis in Python and show it in the Output pane, first as running, then with its result. */
  const runAnalysis = useCallback(
    (id: AnalysisId, run: AnalysisRun) => {
      const entry = log({
        kind: 'analysis',
        analysis: id,
        title: commandTitle(id),
        code: run.script.code,
        fileName: run.fileName,
        status: { state: 'running' },
        source: run.source,
      })
      const settle = (status: AnalysisStatus) => update(entry, (item) => (item.kind === 'analysis' ? { ...item, status } : item))
      runIn(engine, run).then(
        (outcome) => {
          settle(finishedStatus(run, outcome.value))
        },
        (error: unknown) =>
          settle({
            state: 'failed',
            reason: error instanceof EngineError ? error.reason : 'python',
            message: error instanceof Error ? error.message : String(error),
          }),
      )
    },
    [engine, log, update],
  )

  /** A recipe's notes and analyses, in order, in the Output pane. */
  const runRecipeItems = (items: readonly RecipeItem[]) => {
    for (const item of items) {
      if (item.kind === 'note') log({ kind: 'note', text: item.text })
      else runAnalysis(item.id, item.run)
    }
  }
  const closeRecipe = () => {
    setRecipe(null)
    setRecipeFile(null)
  }

  const handlers: Record<CommandId, () => unknown> = {
    'file.new': project.newProject,
    'file.open': project.open,
    'file.save': project.save,
    'file.save-as': project.saveAs,
    'file.share': project.downloadCopy,
    'file.details': () => setDetails(true),
    'file.report': () => setReport(true),
    'file.run-recipe': () => {
      engine.start() // Load Python while the recipe is pasted and checked.
      setRecipeFile(null)
      setRecipe('run')
    },
    'file.save-recipe': () => setRecipe('save'),
    'file.import': project.importData,
    'file.export.csv': project.exportCsv,
    'file.export.xlsx': project.exportXlsx,
    'data.sort': () => openTool('data.sort'),
    'data.subset': () => openTool('data.subset'),
    'data.stack': () => openTool('data.stack'),
    'data.unstack': () => openTool('data.unstack'),
    'data.recode': () => openTool('data.recode'),
    'data.change-type': () => openTool('data.change-type'),
    'data.extract-date': () => openTool('data.extract-date'),
    'data.insert-rows': () => rowsAndColumns('data.insert-rows'),
    'data.delete-rows': () => rowsAndColumns('data.delete-rows'),
    'data.insert-columns': () => rowsAndColumns('data.insert-columns'),
    'data.delete-columns': () => rowsAndColumns('data.delete-columns'),
    'calc.calculator': () => openTool('calc.calculator'),
    'calc.super': () => setPad((current) => ({ open: true, focus: current.focus + 1 })),
    'calc.patterned': () => openTool('calc.patterned'),
    'calc.random': () => openTool('calc.random'),
    'calc.distributions': () => openTool('calc.distributions'),
    'stat.basic.descriptive': () => openAnalysis('stat.basic.descriptive'),
    'stat.basic.graphical-summary': () => openAnalysis('stat.basic.graphical-summary'),
    'stat.basic.normality': () => openAnalysis('stat.basic.normality'),
    'stat.control-charts.subgroups.xbar-r': () => openAnalysis('stat.control-charts.subgroups.xbar-r'),
    'stat.control-charts.subgroups.xbar-s': () => openAnalysis('stat.control-charts.subgroups.xbar-s'),
    'stat.control-charts.subgroups.xbar': () => openAnalysis('stat.control-charts.subgroups.xbar'),
    'stat.control-charts.subgroups.r': () => openAnalysis('stat.control-charts.subgroups.r'),
    'stat.control-charts.subgroups.s': () => openAnalysis('stat.control-charts.subgroups.s'),
    'stat.control-charts.individuals.i-mr': () => openAnalysis('stat.control-charts.individuals.i-mr'),
    'stat.control-charts.individuals.i': () => openAnalysis('stat.control-charts.individuals.i'),
    'stat.control-charts.individuals.mr': () => openAnalysis('stat.control-charts.individuals.mr'),
    'stat.control-charts.attributes.p': () => openAnalysis('stat.control-charts.attributes.p'),
    'stat.control-charts.attributes.np': () => openAnalysis('stat.control-charts.attributes.np'),
    'stat.control-charts.attributes.c': () => openAnalysis('stat.control-charts.attributes.c'),
    'stat.control-charts.attributes.u': () => openAnalysis('stat.control-charts.attributes.u'),
    'stat.quality.run-chart': () => openAnalysis('stat.quality.run-chart'),
    'stat.quality.pareto': () => openAnalysis('stat.quality.pareto'),
    'stat.quality.cause-effect': () => openAnalysis('stat.quality.cause-effect'),
    'stat.quality.chunky-data': () => openAnalysis('stat.quality.chunky-data'),
    'stat.quality.capability.normal': () => openAnalysis('stat.quality.capability.normal'),
    'stat.quality.capability.summary': () => openAnalysis('stat.quality.capability.summary'),
    'graph.histogram': () => openAnalysis('graph.histogram'),
    'graph.boxplot': () => openAnalysis('graph.boxplot'),
    'graph.individual-value': () => openAnalysis('graph.individual-value'),
    'graph.time-series': () => openAnalysis('graph.time-series'),
    'graph.probability': () => openAnalysis('graph.probability'),
    'graph.distribution': () => openAnalysis('graph.distribution'),
    'graph.dotplot': () => openAnalysis('graph.dotplot'),
    'graph.interval': () => openAnalysis('graph.interval'),
    'graph.scatterplot': () => openAnalysis('graph.scatterplot'),
    'graph.matrix': () => openAnalysis('graph.matrix'),
    'graph.bubble': () => openAnalysis('graph.bubble'),
    'graph.bar': () => openAnalysis('graph.bar'),
    'graph.pie': () => openAnalysis('graph.pie'),
    'help.guide': () => setGuide(''),
    'help.examples': () => setExamples(true),
    'help.shortcuts': () => setGuide('shortcuts'),
    // The Learn articles are web pages (content/learn/), so they open beside the app.
    'help.learn': () => window.open(lang === 'es' ? '/es/aprende/' : '/learn/', '_blank', 'noopener'),
    'help.ai-assistants': () => setRecipe('ai'),
    'help.about': () => setGuide('about'),
  }
  /** What File › Report shows, while it is open. */
  const reportInput = useMemo(
    () =>
      report
        ? { info: output.info, entries: output.entries, worksheet: sheet.worksheet, author, fileName: project.name, regional: formats, lang, learnLink }
        : null,
    [report, output.info, output.entries, sheet.worksheet, author, project.name, formats, lang],
  )

  // Keyboard shortcuts and the menu call the latest handlers.
  const handlersRef = useRef(handlers)
  const historyRef = useRef({ undo: sheet.undo, redo: sheet.redo })
  useLayoutEffect(() => {
    handlersRef.current = handlers
    historyRef.current = { undo: sheet.undo, redo: sheet.redo }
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
      if (isUndoRedo(event)) {
        // The grid handles these itself; elsewhere (the menu bar after a command, say) they still undo
        // the worksheet, unless focus is in a text field, which has its own undo.
        const target = event.target instanceof HTMLElement ? event.target : null
        if (target?.isContentEditable || target?.closest('input, textarea, select')) return
        event.preventDefault()
        if (event.key.toLowerCase() === 'y' || event.shiftKey) historyRef.current.redo()
        else historyRef.current.undo()
        return
      }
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

      <main className={`workspace${pad.open ? ' workspace--with-pad' : ''}`}>
        <OutputPane
          entries={output.entries}
          regional={formats}
          engineState={engineState}
          removedCount={output.removedCount}
          onClear={output.clear}
          onRemove={output.remove}
          onUndoRemove={output.undoRemove}
          onDismissRemoved={output.dismissRemoved}
          onAddNote={(text) => log({ kind: 'note', text })}
          onEditNote={(id, text) =>
            update(id, (entry) => (entry.kind === 'note' ? { ...entry, text, editedAt: new Date().toISOString() } : entry))
          }
          freshness={live.freshness}
          onUpdate={(id) => void live.rerunEntry(id)}
          follow={follow}
          onFollowChange={setFollow}
          fromTop={outputFromTop}
        />
        <WorksheetPane
          sheet={sheet}
          regional={formats}
          onDropFile={(file) => void project.openFile(file)}
          onSelectionChange={(range) => {
            selectionRef.current = range
          }}
        />
        {pad.open && (
          <Suspense fallback={null}>
            <SuperCalculator
              worksheet={sheet.worksheet}
              regional={formats}
              focusRequest={pad.focus}
              onClose={() => setPad((current) => ({ ...current, open: false }))}
              onOpenGuide={setGuide}
            />
          </Suspense>
        )}
      </main>

      <footer className="statusbar">
        <span>{t(ui.dataStaysLocal)}</span>
        <span className="statusbar__end">
          <span role="status" className="statusbar__update">
            {updateStatus === 'ready' ? (
              <>
                {t(ui.updateReady)}{' '}
                <button type="button" className="statusbar__reload" title={t(ui.updateReloadTitle)} onClick={() => updates.apply()}>
                  {t(ui.updateReload)}
                </button>
              </>
            ) : (
              UPDATE_MESSAGES[updateStatus] && t(UPDATE_MESSAGES[updateStatus])
            )}
          </span>
          {engineState !== 'off' && (
            <span className={`statusbar__engine statusbar__engine--${engineState}`}>
              {t(engineState === 'starting' ? ui.engineStarting : engineState === 'ready' ? ui.engineReady : ui.engineFailed)}
            </span>
          )}
          <span className="statusbar__build">{t(ui.build, { commit: __APP_COMMIT__ })}</span>
          {updateStatus !== 'off' && updateStatus !== 'ready' && (
            // Stays put while a check runs, so keyboard focus is not lost; the status says what is happening.
            <button
              type="button"
              className="statusbar__check"
              title={t(ui.updateCheckTitle)}
              aria-disabled={updateStatus === 'checking' || updateStatus === 'downloading'}
              onClick={() => updates.check()}
            >
              {t(ui.updateCheck)}
            </button>
          )}
        </span>
      </footer>

      {guide !== null && (
        <Suspense fallback={null}>
          <GuideDialog section={guide || undefined} onClose={() => setGuide(null)} />
        </Suspense>
      )}

      {tool && (
        <Suspense fallback={null}>
          <ToolHost
            id={tool.id}
            title={t(commandTitle(tool.id))}
            worksheet={sheet.worksheet}
            regional={formats}
            selection={tool.selection}
            onApply={(change, text) => {
              applyChange(tool.id, change, text)
              setTool(null)
            }}
            onReport={({ text, vars }) => {
              log({ kind: 'message', title: commandTitle(tool.id), text, vars, tone: 'info' })
              setTool(null)
            }}
            onClose={() => setTool(null)}
          />
        </Suspense>
      )}

      {recipe && (
        <Suspense fallback={null}>
          <RecipeHost
            key={recipe === 'run' && recipeFile ? `file-${recipeFile.serial}` : recipe}
            kind={recipe}
            initial={recipe === 'run' && recipeFile ? recipeFile : undefined}
            title={t(commandTitle(recipe === 'run' ? 'file.run-recipe' : recipe === 'save' ? 'file.save-recipe' : 'help.ai-assistants'))}
            worksheet={sheet.worksheet}
            regional={formats}
            entries={output.entries}
            projectName={project.name}
            commandTitle={commandTitle}
            onRun={(items, { text, vars }, details) => {
              closeRecipe()
              log({ kind: 'message', title: commandTitle('file.run-recipe'), text, vars, tone: 'info' })
              // A project without a title takes the recipe's name and description.
              if (!output.info.title && details.title) output.setInfo({ title: details.title, description: output.info.description || details.description })
              runRecipeItems(items)
            }}
            onStart={({ worksheet, info, items }, lines) => {
              closeRecipe()
              project.startProject(worksheet, info, () => {
                for (const { text, vars } of lines) log({ kind: 'message', title: commandTitle('file.run-recipe'), text, vars, tone: 'info' })
                runRecipeItems(items)
                setOutputFromTop((count) => count + 1)
              })
            }}
            onMessage={({ text, vars, tone }) => log({ kind: 'message', title: commandTitle('file.save-recipe'), text, vars, tone, transient: true })}
            onClose={closeRecipe}
          />
        </Suspense>
      )}

      {examples && (
        <Suspense fallback={null}>
          <ExamplesDialog
            title={t(commandTitle('help.examples'))}
            onOpen={(name, text) => {
              setExamples(false)
              project.openText(name, text, () => setOutputFromTop((count) => count + 1))
            }}
            onClose={() => setExamples(false)}
          />
        </Suspense>
      )}

      {analysis && (
        <Suspense fallback={null}>
          <AnalysisHost
            id={analysis.id}
            title={t(commandTitle(analysis.id))}
            worksheet={sheet.worksheet}
            regional={formats}
            selection={analysis.selection}
            onRun={(run) => {
              runAnalysis(analysis.id, run)
              setAnalysis(null)
            }}
            onClose={() => setAnalysis(null)}
          />
        </Suspense>
      )}

      {details && (
        <ProjectDetailsDialog
          info={output.info}
          author={author}
          onSave={(info, name) => {
            setDetails(false)
            setAuthor(name)
            if (info.title !== output.info.title || info.description !== output.info.description) {
              output.setInfo(info)
              log({ kind: 'message', title: ui.logDetailsTitle, text: ui.logDetails, tone: 'info', transient: true })
            }
          }}
          onClose={() => setDetails(false)}
        />
      )}

      {reportInput && (
        <Suspense fallback={null}>
          <ReportDialog
            input={reportInput}
            settings={output.report}
            onChange={output.setReport}
            projectFile={project.projectFile}
            onClose={() => setReport(false)}
          />
        </Suspense>
      )}

      {project.unsaved && <UnsavedDialog prompt={project.unsaved} />}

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
