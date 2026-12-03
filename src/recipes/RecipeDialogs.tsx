// File › Run recipe, File › Save recipe and Help › StatLab for AI assistants. The app loads this
// module, with the command layer and the recipe code, the first time one of them opens.
import { useId, useMemo, useRef, useState } from 'react'
import { analysisRun } from '../analyses/commands'
import type { AnalysisId, AnalysisRun } from '../analyses/types'
import { learnLink } from '../app/learnLinks'
import type { Regional } from '../data/regional'
import { rowCount, type Worksheet } from '../data/worksheet'
import { chooseFile, download, downloadName, saveFile, type FileKind } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import { plural, type Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import type { AnalysisEntry, OutputEntry, ProjectInfo } from '../output/entries'
import { DialogHelpContext } from '../tools/dialogHelp'
import { Field, ToolDialog, type LogText } from '../tools/ToolDialog'
import { aiFile } from './aiFile'
import { errorText, parseRecipe, problemText, recipeFromEntries, recipeLog, recipeStartLog, recipeText, type StepCheck } from './recipe'
import { dataProblemText, prepareRecipe } from './recipeData'

export type RecipeKind = 'run' | 'save' | 'ai'

/** What a recipe puts in the Output pane, in order: notes, and analyses to run. */
export type RecipeItem = { kind: 'note'; text: string } | { kind: 'analysis'; id: AnalysisId; run: AnalysisRun }

/** A project to start from a recipe that brings its own data. */
export interface RecipeProject {
  worksheet: Worksheet
  info: ProjectInfo
  items: RecipeItem[]
}

interface RecipeProps {
  title: string
  worksheet: Worksheet
  regional: Regional
  /** The Output pane's entries, whose results Save recipe offers. */
  entries: readonly OutputEntry[]
  /** The project's file name, if it has one, to name a saved recipe after. */
  projectName: string | null
  /** The name of each analysis, as its menu and results give it. */
  commandTitle: (id: AnalysisId) => Localized
  /** Add these notes and run these analyses, in order, after logging what the recipe did; `details` are the recipe's name and description. */
  onRun: (items: RecipeItem[], log: LogText, details: ProjectInfo) => void
  /** Start a new project from a recipe that brings its own data, logging these lines first. */
  onStart: (project: RecipeProject, log: readonly LogText[]) => void
  /** A recipe to show when Run recipe opens, such as a file opened with File › Open. */
  initial?: { name: string; text: string }
  /** Say what happened to a saved recipe (for this session only). */
  onMessage: (log: LogText & { tone: 'info' | 'error' }) => void
  onClose: () => void
}

/** The largest recipe file StatLab reads. */
const MAX_FILE = 5_000_000

const KINDS: Record<'json' | 'text', (t: (text: Localized) => string) => FileKind> = {
  json: (t) => ({ description: t(words.runRecipeFileKind), mime: 'application/json', extensions: ['.json'] }),
  text: (t) => ({ description: t(words.runRecipeTextKind), mime: 'text/plain', extensions: ['.txt', '.md'] }),
}

/** A Copy button that copies some text and says whether it could. */
function CopyButton({ text }: { text: () => string }) {
  const { t } = useI18n()
  const [state, setState] = useState<'idle' | 'copied' | 'failed'>('idle')
  const timer = useRef(0)
  const copy = async () => {
    window.clearTimeout(timer.current)
    try {
      await navigator.clipboard.writeText(text())
      setState('copied')
    } catch {
      setState('failed')
    }
    timer.current = window.setTimeout(() => setState('idle'), 4000)
  }
  return (
    <div className="recipe__copy">
      <button type="button" className="button" onClick={() => void copy()}>
        {t(words.recipeCopy)}
      </button>
      <span role="status" className="field__hint">
        {state === 'copied' ? t(words.recipeCopied) : state === 'failed' ? t(words.recipeCopyFailed) : ''}
      </span>
    </div>
  )
}

/** One step of a recipe as checked: what it runs and on which columns, a note, or what is wrong with it. */
function StepItem({ check, step, index, commandTitle }: { check: StepCheck; step: unknown; index: number; commandTitle: RecipeProps['commandTitle'] }) {
  const { t } = useI18n()
  if (check.ok && check.kind === 'note') {
    return (
      <li className="recipe__step recipe__step--note">
        <span className="recipe__mark" aria-hidden="true">
          ✎
        </span>
        <div className="recipe__about">
          <span className="recipe__name">{t(words.runRecipeNote)}</span>
          <span className="recipe__columns">{check.text.length > 160 ? `${check.text.slice(0, 159)}…` : check.text}</span>
        </div>
      </li>
    )
  }
  const command = typeof step === 'object' && step !== null && typeof (step as { command?: unknown }).command === 'string' ? (step as { command: string }).command : ''
  const id = check.ok ? check.id : check.id
  const name = id ? t(commandTitle(id)) : command || t(words.runRecipeUnnamedStep, { number: String(index + 1) })
  return (
    <li className={`recipe__step${check.ok ? '' : ' recipe__step--problem'}`}>
      <span className="recipe__mark" aria-hidden="true">
        {check.ok ? '✓' : '✕'}
      </span>
      <div className="recipe__about">
        <span className="recipe__name">
          {name}
          <span className="sr-only">, {t(check.ok ? words.runRecipeStepReady : words.runRecipeStepProblem)}</span>
        </span>
        {check.ok ? (
          check.columns.length > 0 && <span className="recipe__columns">{check.columns.join(', ')}</span>
        ) : (
          <ul className="recipe__problems">
            {check.problems.map((problem, at) => {
              const { text, vars } = problemText(problem, check.id)
              return <li key={at}>{t(text, vars)}</li>
            })}
          </ul>
        )}
      </div>
    </li>
  )
}

const TYPE_WORDS = { numeric: words.aiTypeNumeric, text: words.aiTypeText, date: words.aiTypeDate }

/** What a recipe's own data hold: each column with its type, and the rows. */
function DataSummary({ worksheet }: { worksheet: Worksheet }) {
  const { t } = useI18n()
  const rows = rowCount(worksheet)
  return (
    <p className="recipe__columns">
      {worksheet.columns.map((column) => `${column.name} (${t(TYPE_WORDS[column.type])})`).join(', ')}
      {' · '}
      {t(plural(rows, words.runRecipeDataRowsOne, words.runRecipeDataRows), { rows: String(rows) })}
    </p>
  )
}

/** The checks to run, in order: each note as written, each analysis with its script made for the worksheet it runs on. */
function itemsOf(checks: readonly StepCheck[], worksheet: Worksheet, regional: Regional): RecipeItem[] {
  return checks.flatMap((check): RecipeItem[] => {
    if (!check.ok) return []
    if (check.kind === 'note') return [{ kind: 'note', text: check.text }]
    return [{ kind: 'analysis', id: check.id, run: analysisRun(check.id, worksheet, check.settings as never, regional) }]
  })
}

/**
 * File › Run recipe: paste or open a recipe, see each step checked, and run the ones that are
 * ready. A recipe that brings its own data starts a new project with them instead.
 */
function RunRecipeDialog({ title, worksheet, regional, commandTitle, onRun, onStart, onClose, initial }: RecipeProps) {
  const { t } = useI18n()
  const [text, setText] = useState(initial?.text ?? '')
  const [fileError, setFileError] = useState<Localized | null>(null)
  const stepsId = useId()
  const dataId = useId()
  const parsed = useMemo(() => parseRecipe(text), [text])
  const recipe = 'recipe' in parsed ? parsed.recipe : null
  const prepared = useMemo(() => (recipe ? prepareRecipe(recipe, worksheet) : null), [recipe, worksheet])
  const own = recipe?.data !== undefined
  const { commands: count, ready } = prepared?.counts ?? { commands: 0, ready: 0 }
  const dataProblems = prepared?.dataProblems ?? []

  const open = async () => {
    const opened = await chooseFile([KINDS.json(t), KINDS.text(t)])
    if (!opened) return
    if (opened.file.size > MAX_FILE) {
      setFileError(words.runRecipeTooBig)
      return
    }
    try {
      setText(await opened.file.text())
      setFileError(null)
    } catch {
      setFileError(words.runRecipeUnreadable)
    }
  }

  const label = (one: Localized, all: Localized, some: Localized) =>
    ready === count ? (count === 1 ? t(one) : t(all, { count: String(count) })) : t(some, { ready: String(ready), count: String(count) })
  const submitLabel = !prepared
    ? undefined
    : own
      ? count === 0 || dataProblems.length > 0
        ? t(words.runRecipeStart)
        : label(words.runRecipeStartOne, words.runRecipeStartAll, words.runRecipeStartSome)
      : count > 0
        ? label(words.runRecipeRunOne, words.runRecipeRunAll, words.runRecipeRunSome)
        : undefined
  const canRun = prepared !== null && dataProblems.length === 0 && (own || ready > 0)

  const run = () => {
    if (!recipe || !prepared || !canRun) return
    const log: LogText = recipeLog(recipe.name, ready, count)
    const items = itemsOf(prepared.checks, prepared.worksheet, regional)
    const details = { title: recipe.name, description: recipe.description }
    if (prepared.data) onStart({ worksheet: prepared.data, info: details, items }, [recipeStartLog(recipe.name, rowCount(prepared.data)), ...(count > 0 ? [log] : [])])
    else onRun(items, log, details)
  }

  const problem = 'error' in parsed && parsed.error.kind !== 'empty' ? errorText(parsed.error) : null

  return (
    <ToolDialog title={title} onClose={onClose} wide canSubmit={canRun} submitLabel={submitLabel} onSubmit={run}>
      <p className="tool__note">{t(words.runRecipeIntro)}</p>
      <Field label={t(words.runRecipeText)} hint={fileError ? t(fileError) : undefined} className={fileError ? 'field--error' : ''}>
        {(id, describedBy) => (
          <textarea
            id={id}
            data-autofocus
            aria-describedby={describedBy}
            className="tool__code recipe__text"
            rows={8}
            spellCheck={false}
            autoCapitalize="off"
            autoComplete="off"
            value={text}
            onChange={(event) => {
              setText(event.target.value)
              setFileError(null)
            }}
          />
        )}
      </Field>
      <button type="button" className="button" onClick={() => void open()}>
        {t(words.runRecipeOpen)}
      </button>
      <div aria-live="polite">
        {problem && <p className="recipe__error">{t(problem.text, problem.vars)}</p>}
        {prepared && !own && count > 0 && <p className="field__hint">{t(words.runRecipeSummary, { ready: String(ready), count: String(count) })}</p>}
      </div>
      {recipe && own && (
        <section aria-labelledby={dataId} className="recipe__section">
          <h3 id={dataId} className="field__label">
            {t(words.runRecipeData)}
          </h3>
          {prepared?.data ? (
            <>
              <DataSummary worksheet={prepared.data} />
              <p className="field__hint">{t(words.runRecipeNewProject)}</p>
            </>
          ) : (
            <>
              <p className="recipe__error">{t(words.runRecipeDataProblems)}</p>
              <ul className="recipe__problems recipe__data-problems">
                {dataProblems.map((item, at) => {
                  const { text: words_, vars } = dataProblemText(item)
                  return <li key={at}>{t(words_, vars)}</li>
                })}
              </ul>
            </>
          )}
        </section>
      )}
      {recipe && prepared && recipe.steps.length > 0 && dataProblems.length === 0 && (
        <section aria-labelledby={stepsId} className="recipe__section">
          <h3 id={stepsId} className="field__label">
            {recipe.name ? t(words.runRecipeStepsNamed, { name: recipe.name }) : t(words.runRecipeSteps)}
          </h3>
          {own && recipe.description && <p className="recipe__description">{recipe.description}</p>}
          {own && count > 0 && <p className="field__hint">{t(words.runRecipeSummary, { ready: String(ready), count: String(count) })}</p>}
          <ol className="recipe__steps">
            {prepared.checks.map((check, index) => (
              <StepItem key={index} check={check} step={recipe.steps[index]} index={index} commandTitle={commandTitle} />
            ))}
          </ol>
        </section>
      )}
    </ToolDialog>
  )
}

/** File › Save recipe: choose results, name the recipe and save it as a file. */
function SaveRecipeDialog({ title, entries, projectName, onMessage, onClose }: RecipeProps) {
  const { t } = useI18n()
  const results = entries.filter((entry): entry is AnalysisEntry => entry.kind === 'analysis')
  const usable = results.filter((entry) => entry.source)
  const [chosen, setChosen] = useState(() => new Set(usable.map((entry) => entry.id)))
  const [name, setName] = useState(() => projectName?.replace(/\.statlab$/i, '') || t(words.saveRecipeDefaultName))
  const resultsId = useId()
  const recipe = recipeFromEntries(
    name.trim(),
    usable.filter((entry) => chosen.has(entry.id)),
  )
  const text = recipeText(recipe)

  const save = async () => {
    const fileName = `${name.trim() || t(words.saveRecipeDefaultName)}.recipe.json`
    const result = await saveFile(new Blob([text], { type: 'application/json' }), { suggestedName: fileName, kind: KINDS.json(t) })
    if (result.status === 'cancelled') return
    if (result.status === 'failed') onMessage({ text: words.saveRecipeFailed, tone: 'error' })
    else onMessage({ text: result.downloaded ? words.saveRecipeDownloaded : words.saveRecipeSaved, vars: { name: result.name }, tone: 'info' })
    onClose()
  }

  return (
    <ToolDialog title={title} onClose={onClose} wide canSubmit={recipe.steps.length > 0} submitLabel={t(words.saveRecipeSave)} onSubmit={() => void save()}>
      <p className="tool__note">{t(words.saveRecipeIntro)}</p>
      {usable.length === 0 ? (
        <p className="tool__empty">{t(words.saveRecipeNone)}</p>
      ) : (
        <>
          <Field label={t(words.saveRecipeName)}>
            {(id) => <input id={id} data-autofocus value={name} maxLength={200} onChange={(event) => setName(event.target.value)} />}
          </Field>
          <fieldset className="field recipe__results" aria-labelledby={resultsId}>
            <legend id={resultsId} className="field__label">
              {t(words.saveRecipeResults)}
            </legend>
            <ul className="recipe__choices">
              {usable.map((entry) => (
                <li key={entry.id}>
                  <label className="field--check">
                    <input
                      type="checkbox"
                      checked={chosen.has(entry.id)}
                      onChange={(event) =>
                        setChosen((current) => {
                          const next = new Set(current)
                          if (event.target.checked) next.add(entry.id)
                          else next.delete(entry.id)
                          return next
                        })
                      }
                    />
                    <span>
                      {t(entry.title)}
                      {entry.source && entry.source.columns.length > 0 && <span className="recipe__columns"> · {entry.source.columns.join(', ')}</span>}
                    </span>
                  </label>
                </li>
              ))}
            </ul>
          </fieldset>
          {usable.length < results.length && <p className="field__hint">{t(words.saveRecipeOld)}</p>}
          <div className="field">
            <span className="field__label">{t(words.saveRecipePreview)}</span>
            <pre className="tool__code recipe__preview" tabIndex={0}>
              {text}
            </pre>
          </div>
          <CopyButton text={() => text} />
        </>
      )}
    </ToolDialog>
  )
}

const today = () => {
  const now = new Date()
  const pad = (value: number) => String(value).padStart(2, '0')
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
}

/** Help › StatLab for AI assistants: download the file that teaches an assistant to write recipes. */
function AiFileDialog({ title, worksheet, onClose }: RecipeProps) {
  const { t, lang } = useI18n()
  const [statistics, setStatistics] = useState(false)
  const make = () => aiFile({ worksheet, lang, statistics, build: __APP_COMMIT__, date: today() })
  return (
    <ToolDialog
      title={title}
      onClose={onClose}
      canSubmit
      submitLabel={t(words.aiDialogDownload)}
      onSubmit={() => {
        download(new Blob([make()], { type: 'text/markdown' }), downloadName(t(words.aiFileName)))
        onClose()
      }}
    >
      <p className="tool__note">{t(words.aiDialogIntro)}</p>
      <p className="tool__note">{t(words.aiDialogPrivacy)}</p>
      <label className="field field--check">
        <input type="checkbox" data-autofocus checked={statistics} onChange={(event) => setStatistics(event.target.checked)} />
        {t(words.aiDialogStatistics)}
      </label>
      <CopyButton text={make} />
    </ToolDialog>
  )
}

const DIALOGS = { run: RunRecipeDialog, save: SaveRecipeDialog, ai: AiFileDialog }
const TOOL_IDS = { run: 'file.run-recipe', save: 'file.save-recipe', ai: 'help.ai-assistants' } as const

/** Shows one recipe dialog, with its link to the Learn article on recipes. */
export function RecipeHost({ kind, ...props }: RecipeProps & { kind: RecipeKind }) {
  const { lang } = useI18n()
  const Dialog = DIALOGS[kind]
  const help = useMemo(() => ({ learn: learnLink(TOOL_IDS[kind], lang) }), [kind, lang])
  return (
    <DialogHelpContext.Provider value={help}>
      <Dialog {...props} />
    </DialogHelpContext.Provider>
  )
}
