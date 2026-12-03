// File › Run recipe, File › Save recipe and Help › StatLab for AI assistants. The app loads this
// module, with the command layer and the recipe code, the first time one of them opens.
import { useId, useMemo, useRef, useState } from 'react'
import { analysisRun } from '../analyses/commands'
import type { AnalysisId, AnalysisRun } from '../analyses/types'
import { learnLink } from '../app/learnLinks'
import type { Regional } from '../data/regional'
import type { Worksheet } from '../data/worksheet'
import { chooseFile, download, downloadName, saveFile, type FileKind } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import { plural, type Localized } from '../i18n/i18n'
import { recipes as words } from '../i18n/recipeStrings'
import type { AnalysisEntry, OutputEntry } from '../output/entries'
import { DialogHelpContext } from '../tools/dialogHelp'
import { Field, ToolDialog, type LogText } from '../tools/ToolDialog'
import { aiFile } from './aiFile'
import { checkStep, errorText, parseRecipe, problemText, recipeFromEntries, recipeText, type StepCheck } from './recipe'

export type RecipeKind = 'run' | 'save' | 'ai'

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
  /** Run these analyses, in order, after logging what the recipe did. */
  onRun: (runs: { id: AnalysisId; run: AnalysisRun }[], log: LogText) => void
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

/** One step of a recipe as checked: what it runs and on which columns, or what is wrong with it. */
function StepItem({ check, step, index, commandTitle }: { check: StepCheck; step: unknown; index: number; commandTitle: RecipeProps['commandTitle'] }) {
  const { t } = useI18n()
  const command = typeof step === 'object' && step !== null && typeof (step as { command?: unknown }).command === 'string' ? (step as { command: string }).command : ''
  const name = check.id ? t(commandTitle(check.id)) : command || t(words.runRecipeUnnamedStep, { number: String(index + 1) })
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

/** File › Run recipe: paste or open a recipe, see each step checked against the worksheet, and run the ones that are ready. */
function RunRecipeDialog({ title, worksheet, regional, commandTitle, onRun, onClose }: RecipeProps) {
  const { t } = useI18n()
  const [text, setText] = useState('')
  const [fileError, setFileError] = useState<Localized | null>(null)
  const stepsId = useId()
  const parsed = useMemo(() => parseRecipe(text), [text])
  const recipe = 'recipe' in parsed ? parsed.recipe : null
  const checks = useMemo(() => (recipe ? recipe.steps.map((step) => checkStep(step, worksheet)) : []), [recipe, worksheet])
  const ready = checks.flatMap((check) => (check.ok ? [check] : []))
  const count = checks.length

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

  const submitLabel =
    ready.length === count
      ? count === 1
        ? t(words.runRecipeRunOne)
        : t(words.runRecipeRunAll, { count: String(count) })
      : t(words.runRecipeRunSome, { ready: String(ready.length), count: String(count) })

  const run = () => {
    const name = recipe?.name ? ` “${recipe.name}”` : ''
    const log: LogText =
      ready.length < count
        ? { text: words.runRecipeLogSome, vars: { ready: String(ready.length), count: String(count), name } }
        : { text: plural(count, words.runRecipeLogOne, words.runRecipeLogAll), vars: { count: String(count), name } }
    onRun(
      ready.map((check) => ({ id: check.id, run: analysisRun(check.id, worksheet, check.settings as never, regional) })),
      log,
    )
  }

  const problem = 'error' in parsed && parsed.error.kind !== 'empty' ? errorText(parsed.error) : null

  return (
    <ToolDialog title={title} onClose={onClose} wide canSubmit={ready.length > 0} submitLabel={count > 0 ? submitLabel : undefined} onSubmit={run}>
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
        {recipe && <p className="field__hint">{t(words.runRecipeSummary, { ready: String(ready.length), count: String(count) })}</p>}
      </div>
      {recipe && (
        <section aria-labelledby={stepsId} className="recipe__section">
          <h3 id={stepsId} className="field__label">
            {recipe.name ? t(words.runRecipeStepsNamed, { name: recipe.name }) : t(words.runRecipeSteps)}
          </h3>
          <ol className="recipe__steps">
            {checks.map((check, index) => (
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
