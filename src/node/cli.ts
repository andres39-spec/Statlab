// The command line: `statlab run` runs a recipe on a data file (or on the data it brings) and writes
// the report, `statlab check` checks a recipe against the data without running it, `statlab
// ai-file` writes the file for AI assistants, and `statlab mcp` offers the same to an AI app as an
// MCP server (src/node/mcp.ts). Every step goes through the app's own code: the recipe checks of
// File › Run recipe, the same Python scripts (with Pyodide in Node, src/node/engine.ts) and the same
// report writers. src/node/bin.ts gives it the real files, terminal and Python; the tests give it
// their own.
import { basename, extname, resolve } from 'node:path'
import { commandTitle } from '../app/commandTitle'
import { learnLink } from '../app/learnLinks'
import { columnLabel } from '../data/format'
import { regionalFor, type Regional } from '../data/regional'
import { rowCount, usedColumnCount, type Worksheet } from '../data/worksheet'
import type { PythonOutcome, PythonScript } from '../engine/protocol'
import { decodeText } from '../files/detect'
import { projectToJson, type ProjectContent } from '../files/project'
import { cli as words } from '../i18n/cliStrings'
import { plural, translate, type Lang, type Localized } from '../i18n/i18n'
import { recipes } from '../i18n/recipeStrings'
import { ui } from '../i18n/strings'
import { EMPTY_INFO, newEntryId, type AnalysisEntry, type SavedEntry } from '../output/entries'
import { aiFile } from '../recipes/aiFile'
import { checkStep, countSteps, errorText, parseRecipe, problemText, recipeLog, type Recipe, type StepCheck } from '../recipes/recipe'
import { dataProblemText, readRecipeData } from '../recipes/recipeData'
import { runSteps } from '../recipes/runSteps'
import { buildReport, fileSlug, type ReportInput } from '../report/document'
import { reportHtml } from '../report/html'
import { reportMarkdown } from '../report/markdown'
import { notebook } from '../report/notebook'
import { reportPdf } from '../report/pdf'
import { DEFAULT_REPORT, resolvePaper, type ReportSettings } from '../report/settings'
import { reportZip } from '../report/bundle'
import { parseArgs, type ArgsError, type CliCommand } from './cliArgs'
import { readDataFile, type DataError, type DataFile } from './cliData'
import { CLI_TARBALL, CLI_VERSION } from './cliVersion'
import { defaultPackageDir, type EnginePackage } from './engine'
import { serveMcp } from './mcp'

/** Everything the command line touches outside itself. */
export interface CliIo {
  cwd: string
  env: Record<string, string | undefined>
  /** The system's locale, such as en-US: the starting point for --lang, --locale and --paper. */
  locale: string
  /** The commit the command line was built from. */
  build: string
  now: () => Date
  readFile: (path: string) => Promise<Uint8Array>
  /** Write a file, making its folder if needed. */
  writeFile: (path: string, data: Uint8Array | string) => Promise<void>
  /** A line for the terminal's output, and one for its errors. */
  out: (line: string) => void
  err: (line: string) => void
  /** The lines arriving on standard input, for `statlab mcp`. */
  input: () => AsyncIterable<string>
  python: {
    /** The engine's packages not yet in `dir`, or damaged there. */
    missing: (dir: string) => EnginePackage[]
    download: (dir: string, entries: readonly EnginePackage[], onFile: (entry: EnginePackage, bytes: number) => void) => Promise<void>
    start: (dir: string) => Promise<{ run: (script: PythonScript) => Promise<PythonOutcome> }>
  }
}

/** Exit statuses: every step ran; a step was not ready or failed; anything else went wrong. */
export const DONE = 0
export const STEPS = 1
export const TROUBLE = 2

/** What `--out` can write, by extension. */
export const OUTPUTS = ['.pdf', '.html', '.md', '.zip', '.statlab', '.ipynb'] as const
type Output = (typeof OUTPUTS)[number]
const outputKind = (path: string) => OUTPUTS.find((kind) => kind === extname(path).toLowerCase())

/** A recipe file's name without its extensions, such as “shafts” for shafts.recipe.json. */
const recipeBase = (file: string) => basename(file).replace(/(\.recipe)?\.(json|txt|md)$/i, '') || 'report'

const message = (error: unknown) => (error instanceof Error ? error.message : String(error))
const quote = (text: string) => `“${text}”`

/** The language: --lang, else the locale's when it is Spanish, else English. */
const langOf = (lang: Lang | undefined, locale: string): Lang => lang ?? (/^es\b/i.test(locale) ? 'es' : 'en')

export async function runCli(argv: readonly string[], io: CliIo): Promise<number> {
  const parsed = parseArgs(argv)
  const lang = langOf('error' in parsed ? parsed.lang : parsed.lang, io.locale)
  const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
  if ('error' in parsed) {
    io.err(t(...argsErrorText(parsed.error)))
    io.err(t(words.cliHelpHint))
    return TROUBLE
  }
  if (parsed.command === 'version') {
    io.out(t(words.cliVersion, { version: CLI_VERSION, build: io.build }))
    return DONE
  }
  if (parsed.command === 'help') {
    const cache = resolve(io.cwd, defaultPackageDir(io.env))
    io.out(t(words.cliHelp, { version: CLI_VERSION, tarball: CLI_TARBALL, aiFile: t(recipes.aiFileName), cache }))
    return DONE
  }
  if (parsed.command === 'mcp') return serveMcp(parsed, io, lang, runFileCommand)
  return new Session(parsed, io, lang).run()
}

function argsErrorText(error: ArgsError): [Localized, Record<string, string>?] {
  switch (error.kind) {
    case 'no-command':
      return [words.cliNoCommand]
    case 'unknown-command':
      return [words.cliUnknownCommand, { command: error.command }]
    case 'unknown-option':
      return [words.cliUnknownOption, { option: error.option }]
    case 'option-value':
      return [words.cliOptionValue, { option: error.option }]
    case 'needs-files':
      return [words.cliNeedsFiles, { command: error.command }]
    case 'extra-argument':
      return [words.cliExtraArgument, { argument: error.argument }]
    case 'bad-lang':
      return [words.cliBadLang, { value: error.value }]
    case 'bad-paper':
      return [words.cliBadPaper, { value: error.value }]
    case 'bad-locale':
      return [words.cliBadLocale, { value: error.value }]
    case 'not-for-command':
      return [words.cliNotForCommand, { option: error.option, command: error.command }]
  }
}

export type FileCommand = Exclude<CliCommand, { command: 'help' | 'version' | 'mcp' }>

/** What a caller other than the terminal can give a command, and hear back from it (src/node/mcp.ts). */
export interface CommandHooks {
  /** The recipe itself, instead of reading the file the command names. */
  recipeText?: string
  /** The project and report a run made, once every output is written. */
  onProject?: (content: ProjectContent, report: ReportInput) => void
}

/** Run, check or write the file for AI assistants, as the terminal would; the exit status. */
export const runFileCommand = (args: FileCommand, io: CliIo, lang: Lang, hooks: CommandHooks = {}) => new Session(args, io, lang, hooks).run()

/** One run of run, check or ai-file. */
class Session {
  private readonly args: FileCommand
  private readonly io: CliIo
  private readonly lang: Lang
  private readonly locale: string
  private readonly regional: Regional
  private readonly hooks: CommandHooks

  constructor(args: FileCommand, io: CliIo, lang: Lang, hooks: CommandHooks = {}) {
    this.args = args
    this.io = io
    this.lang = lang
    this.locale = args.locale ?? io.locale
    this.regional = regionalFor(this.locale)
    this.hooks = hooks
  }

  private t = (text: Localized, vars?: Record<string, string>) => translate(text, this.lang, vars)
  private say = (line: string) => {
    if (!this.args.quiet) this.io.out(line)
  }
  private fail = (text: Localized, vars?: Record<string, string>) => {
    this.io.err(this.t(text, vars))
    return TROUBLE
  }
  private path = (file: string) => resolve(this.io.cwd, file)

  async run(): Promise<number> {
    const { args } = this
    // Outputs first, so a mistake there costs nothing.
    const recipeFile = args.command === 'ai-file' || this.hooks.recipeText !== undefined ? undefined : args.recipe
    const inputs = [recipeFile, args.data].flatMap((file) => (file === undefined ? [] : [this.path(file)]))
    const outputs = args.command === 'ai-file' ? (args.out.length > 0 ? args.out : [this.t(recipes.aiFileName)]) : args.out
    for (const file of outputs) {
      if (args.command === 'ai-file' ? extname(file).toLowerCase() !== '.md' : !outputKind(file)) {
        return this.fail(args.command === 'ai-file' ? words.cliAiOutput : words.cliBadOutput, { file })
      }
      if (inputs.includes(this.path(file))) return this.fail(words.cliOutputIsInput, { file })
    }
    if (args.command === 'ai-file') return this.aiFile(outputs)

    const recipe = await this.readRecipe(args.recipe)
    if (!recipe) return TROUBLE
    const own = recipe.data !== undefined
    if (own && args.data !== undefined) return this.fail(words.cliDataTwice, { file: args.recipe })
    if (!own && args.data === undefined) return this.fail(words.cliNeedsData, { file: args.recipe })
    // The report is named after the data, or after the recipe when it brings its own.
    const base = args.data === undefined ? recipeBase(args.recipe) : basename(args.data, extname(args.data)) || 'report'
    if (args.command === 'run' && outputs.length === 0) {
      const name = `${base}.pdf`
      if (inputs.includes(this.path(name))) return this.fail(words.cliOutputIsInput, { file: name })
      outputs.push(name)
    }

    let data: DataFile | null
    if (args.data === undefined) {
      const read = readRecipeData(recipe.data)
      if ('problems' in read) {
        this.say(this.t(words.cliDataProblems))
        for (const problem of read.problems) this.say(`  ✕ ${this.t(dataProblemText(problem).text, dataProblemText(problem).vars)}`)
        if (args.command === 'run') this.io.err(this.t(words.cliNothingRan))
        return STEPS
      }
      data = { worksheet: read.worksheet }
      this.sayData(this.t(words.cliRecipeData), data.worksheet)
    } else data = await this.readData(args.data)
    if (!data) return TROUBLE

    this.say(recipe.name ? this.t(words.cliRecipe, { name: quote(recipe.name) }) : this.t(words.cliUnnamedRecipe, { file: args.recipe }))
    const checks = recipe.steps.map((step) => checkStep(step, data.worksheet))
    checks.forEach((check, index) => this.sayCheck(check, recipe.steps[index], index))
    const { commands, ready } = countSteps(checks)
    this.say(
      commands === 0
        ? this.t(words.cliNoAnalyses)
        : ready < commands
          ? this.t(words.cliStepsSome, { ready: String(ready), count: String(commands) })
          : this.t(plural(commands, words.cliStepsReadyOne, words.cliStepsReady), { count: String(commands) }),
    )
    if (args.command === 'check') return ready === commands ? DONE : STEPS
    if (ready < commands) {
      this.io.err(this.t(words.cliNothingRan))
      return STEPS
    }
    return this.runSteps(recipe, checks, data, base, outputs)
  }

  private async read(file: string): Promise<Uint8Array | null> {
    try {
      return await this.io.readFile(this.path(file))
    } catch (error) {
      this.fail(words.cliCantRead, { file, detail: message(error) })
      return null
    }
  }

  private async readRecipe(file: string): Promise<Recipe | null> {
    let text = this.hooks.recipeText
    if (text === undefined) {
      const bytes = await this.read(file)
      if (!bytes) return null
      text = decodeText(bytes).text
    }
    const parsed = parseRecipe(text)
    if ('recipe' in parsed) return parsed.recipe
    const { error } = parsed
    const problem =
      error.kind === 'project'
        ? this.t(words.cliRecipeIsProject)
        : error.kind === 'newer'
          ? this.t(words.cliRecipeNewer, { version: error.version })
          : this.t(errorText(error).text, errorText(error).vars)
    this.fail(words.cliRecipeProblem, { file, problem })
    return null
  }

  private async readData(file: string): Promise<DataFile | null> {
    const bytes = await this.read(file)
    if (!bytes) return null
    const data = await readDataFile(file, bytes, { regional: this.regional, sheet: this.args.sheet, header: this.args.header })
    if ('error' in data) {
      this.fail(...this.dataErrorText(data.error, file))
      return null
    }
    this.sayData(file, data.worksheet)
    return data
  }

  /** What data a recipe runs on: its rows and columns. */
  private sayData(file: string, worksheet: Worksheet) {
    const count = usedColumnCount(worksheet)
    if (count === 0) this.say(this.t(words.cliNoColumns, { file }))
    else {
      const columns = worksheet.columns.slice(0, count).map((column, index) => column.name || columnLabel(index)).join(', ')
      const rows = rowCount(worksheet)
      this.say(this.t(plural(rows, words.cliDataRowsOne, words.cliDataRows), { file, rows: String(rows), columns }))
    }
  }

  private dataErrorText(error: DataError, file: string): [Localized, Record<string, string>] {
    switch (error.kind) {
      case 'data-kind':
        return [words.cliDataKind, { file }]
      case 'sheet-option':
        return [words.cliSheetOption, { file }]
      case 'no-sheet':
        return [words.cliNoSheet, { sheet: error.sheet, sheets: error.sheets.map(quote).join(', ') }]
      case 'unreadable':
        return [words.cliCantRead, { file, detail: error.detail }]
      case 'project':
        return [error.error === 'newer-version' ? words.cliNewerProject : error.error === 'damaged' ? ui.errorDamagedProject : ui.errorNotProject, { name: file }]
    }
  }

  private sayCheck(check: StepCheck, step: unknown, index: number) {
    if (check.ok && check.kind === 'note') {
      const line = check.text.replace(/\s+/g, ' ')
      this.say(`  · ${index + 1}. ${this.t(words.cliNote)}: ${line.length > 70 ? `${line.slice(0, 69)}…` : line}`)
      return
    }
    const command = typeof step === 'object' && step !== null && typeof (step as { command?: unknown }).command === 'string' ? (step as { command: string }).command : ''
    const id = check.ok ? check.id : check.id
    const name = id ? this.t(commandTitle(id)) : command || this.t(recipes.runRecipeUnnamedStep, { number: String(index + 1) })
    if (check.ok) {
      this.say(`  ✓ ${index + 1}. ${name}${check.columns.length > 0 ? `: ${check.columns.join(', ')}` : ''}`)
      return
    }
    this.say(`  ✕ ${index + 1}. ${name}`)
    for (const problem of check.problems) {
      const { text, vars } = problemText(problem, check.id)
      this.say(`       ${this.t(text, vars)}`)
    }
  }

  private async runSteps(recipe: Recipe, checks: StepCheck[], data: DataFile, base: string, outputs: string[]): Promise<number> {
    const { io, args } = this
    const dir = resolve(io.cwd, defaultPackageDir(io.env))
    let python
    try {
      const missing = io.python.missing(dir)
      if (missing.length > 0) {
        this.say(this.t(words.cliDownloading))
        const size = new Intl.NumberFormat(this.locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 })
        await io.python.download(dir, missing, (entry, bytes) => this.say(`  ${entry.name} (${size.format(bytes / 1e6)} MB)`))
      }
    } catch (error) {
      return this.fail(words.cliDownloadFailed, { detail: message(error) })
    }
    try {
      this.say(this.t(words.cliStarting))
      python = await io.python.start(dir)
    } catch (error) {
      return this.fail(words.cliEngineFailed, { detail: message(error) })
    }

    const options = { worksheet: data.worksheet, regional: this.regional, runScript: python.run, now: io.now }
    const entries = await runSteps(checks, {
      ...options,
      onEntry: (entry) => {
        if (entry.kind !== 'analysis') return
        const title = this.t(entry.title)
        const { status } = entry
        this.say(status.state === 'done' ? `  ✓ ${title}` : `  ✕ ${title}: ${status.state === 'failed' && status.reason === 'python' ? this.t(ui.analysisPythonFailed, { message: status.message }) : this.t(ui.analysisBadResult)}`)
      },
    })
    const analyses = entries.filter((entry): entry is AnalysisEntry => entry.kind === 'analysis')

    const project = data.project
    const { commands } = countSteps(checks)
    const log = recipeLog(recipe.name, commands, commands)
    const ran: SavedEntry = { id: newEntryId(), createdAt: io.now().toISOString(), kind: 'message', title: commandTitle('file.run-recipe'), text: log.text, vars: log.vars, tone: 'info' }
    const info = project?.info ?? EMPTY_INFO
    const settings: ReportSettings = project?.report ?? DEFAULT_REPORT
    const content: ProjectContent = {
      worksheet: data.worksheet,
      info: { title: args.title ?? (info.title || recipe.name || base), description: info.description || recipe.description },
      output: [...(project?.output ?? []), ran, ...entries],
      report: settings,
    }
    const report: ReportInput = {
      info: content.info,
      entries: content.output,
      worksheet: content.worksheet,
      author: '',
      fileName: project && args.data !== undefined ? basename(args.data) : null,
      regional: this.regional,
      lang: this.lang,
      now: io.now(),
      learnLink,
    }
    for (const file of outputs) {
      try {
        await io.writeFile(this.path(file), await this.output(outputKind(file) as Output, content, report))
      } catch (error) {
        return this.fail(words.cliCantWrite, { file, detail: message(error) })
      }
      this.say(this.t(words.cliWrote, { file }))
    }
    this.hooks.onProject?.(content, report)

    const failed = analyses.filter((entry) => entry.status.state !== 'done').length
    if (failed === 0) return DONE
    io.err(this.t(words.cliFailedSome, { failed: String(failed), count: String(analyses.length) }))
    return STEPS
  }

  private async output(kind: Output, content: ProjectContent, report: ReportInput): Promise<Uint8Array | string> {
    const paper = this.args.paper ?? resolvePaper(content.report.paper, [this.locale])
    const projectText = () => projectToJson(content, { now: report.now, savedBy: '', app: this.io.build })
    switch (kind) {
      case '.statlab':
        return projectText()
      case '.pdf':
        return reportPdf(buildReport(report, content.report), paper, report.now)
      case '.html':
        return reportHtml(buildReport(report, content.report), paper)
      case '.md':
        return reportMarkdown(buildReport(report, content.report), 'inline')
      case '.zip': {
        const name = `${fileSlug(content.info.title) || 'project'}.statlab`
        return reportZip(report, content.report, { paper, project: { name, data: new TextEncoder().encode(projectText()) } })
      }
      case '.ipynb': {
        const results = content.output.flatMap((entry) =>
          entry.kind === 'analysis' && entry.status.state === 'done' ? [{ title: this.t(entry.title), author: entry.author, when: entry.updatedAt ?? entry.createdAt, code: entry.code }] : [],
        )
        return notebook(results, this.lang, content.info.title)
      }
    }
  }

  private async aiFile(outputs: string[]): Promise<number> {
    const { args, io } = this
    let worksheet: Worksheet = { columns: [] }
    if (args.data !== undefined) {
      const data = await this.readData(args.data)
      if (!data) return TROUBLE
      worksheet = data.worksheet
    }
    const text = aiFile({ worksheet, lang: this.lang, statistics: args.statistics, build: io.build, date: io.now().toISOString().slice(0, 10) })
    for (const file of outputs) {
      try {
        await io.writeFile(this.path(file), text)
      } catch (error) {
        return this.fail(words.cliCantWrite, { file, detail: message(error) })
      }
      this.say(this.t(words.cliWrote, { file }))
    }
    return DONE
  }
}
