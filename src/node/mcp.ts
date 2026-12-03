// `statlab mcp`: StatLab's tools for an AI app on the same computer (Claude Code, Claude Desktop,
// Codex and other MCP clients), over the Model Context Protocol on standard input and output. The
// app reads the guide, looks at a data file, and checks and runs recipes, which write the report
// and a project file on this computer. The data file is read here: the app sees its column names
// and summary statistics and the report's text, never the values themselves, unless it reads the
// file with tools of its own.
//
// Messages are JSON-RPC 2.0, one to a line. Only what an MCP server with tools needs is here:
// initialize, ping, tools/list and tools/call; notifications are taken and ignored. Every tool
// runs the command line's own code (runFileCommand), so it answers what `statlab check` and
// `statlab run` would.
import { resolve } from 'node:path'
import { regionalFor } from '../data/regional'
import { rowCount, type Worksheet } from '../data/worksheet'
import type { ProjectContent } from '../files/project'
import { cli as words } from '../i18n/cliStrings'
import { isLang, translate, type Lang, type Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { aiFile, worksheetLines } from '../recipes/aiFile'
import { buildReport, reportItems, type ReportInput } from '../report/document'
import { reportMarkdown } from '../report/markdown'
import type { CliIo, CommandHooks, FileCommand } from './cli'
import type { CliCommand } from './cliArgs'
import { readDataFile } from './cliData'
import { CLI_VERSION } from './cliVersion'

/** The protocol versions this server speaks, newest first. */
export const MCP_VERSIONS = ['2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05'] as const

/** The longest report text a tool returns; the files hold the rest. */
const MAX_REPORT = 60_000

type Run = (args: FileCommand, io: CliIo, lang: Lang, hooks?: CommandHooks) => Promise<number>

interface JsonRpcRequest {
  jsonrpc: '2.0'
  id?: string | number | null
  method: string
  params?: Record<string, unknown>
}

interface ToolResult {
  content: { type: 'text'; text: string }[]
  isError?: boolean
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

const INSTRUCTIONS = `StatLab SPC is a free statistics app for quality work (control charts, capability, graphs, Pareto charts and more; https://statlab.cc). These tools run its analyses on this computer.
Call get_guide first and follow it: it says how to interview the person, which analyses fit which questions, and the recipe format. Then check the recipe with check_recipe and run it with run_recipe, which writes the report and a .statlab project file that the person opens in StatLab (File › Open) to see, change and add to every result. Every number comes from StatLab: quote only numbers a run_recipe result shows.`

/** The tools, as tools/list gives them. Paths are relative to the folder the server started in. */
function tools(cwd: string) {
  const where = `Relative paths are from ${cwd}; use absolute paths when unsure.`
  const lang = { type: 'string', enum: ['en', 'es'], description: 'The language of the answer and of the report: en (English) or es (Spanish). By default, the server’s.' }
  const dataFile = {
    type: 'string',
    description: `A data file on this computer: .csv, .tsv, .txt, .xlsx, or a .statlab project (its worksheet). ${where}`,
  }
  const reading = {
    sheet: { type: 'string', description: 'The Excel sheet to read (by default, the first).' },
    header: { type: 'boolean', description: 'Whether the first row holds column names (detected when not given).' },
  }
  const recipe = {
    recipe: {
      type: ['object', 'string'],
      description: 'The recipe, as the guide describes it: the JSON object, or its text. With "data" in it, it brings its own data and takes no data_file.',
    },
    recipe_file: { type: 'string', description: `Or the path of a recipe file (.json). ${where}` },
  }
  return [
    {
      name: 'get_guide',
      title: 'Read StatLab’s guide',
      description:
        'Read this first. How to help the person: the questions to ask, which StatLab analysis answers which question, the recipe format (data, notes and analysis steps) and every analysis with its settings, defaults and rules. With data_file, it lists that file’s columns too.',
      inputSchema: { type: 'object', properties: { data_file: dataFile, ...reading, statistics: { type: 'boolean', description: 'Add each column’s summary statistics.' }, lang }, additionalProperties: false },
      annotations: { readOnlyHint: true, openWorldHint: false },
    },
    {
      name: 'describe_data',
      title: 'Describe a data file',
      description:
        'Read a data file on this computer and list its columns as StatLab reads them: name, type (numeric, text or date), how many values and how many missing, and summary statistics. The values stay on this computer: use the file as data_file in check_recipe and run_recipe rather than copying them into a recipe.',
      inputSchema: { type: 'object', properties: { data_file: dataFile, ...reading, lang }, required: ['data_file'], additionalProperties: false },
      annotations: { readOnlyHint: true, openWorldHint: false },
    },
    {
      name: 'check_recipe',
      title: 'Check a recipe',
      description:
        'Check every step of a recipe against its data (data_file, or the data the recipe brings) without running anything, as StatLab’s File › Run recipe does: missing columns, wrong or unknown settings, settings that do not go together, planned analyses. Fix what it names and check again before run_recipe.',
      inputSchema: { type: 'object', properties: { ...recipe, data_file: dataFile, ...reading, lang }, additionalProperties: false },
      annotations: { readOnlyHint: true, openWorldHint: false },
    },
    {
      name: 'run_recipe',
      title: 'Run a recipe and write the report',
      description: `Run every step of a recipe with StatLab’s Python on this computer and write the files named in outputs, replacing files of those names: .statlab for the project (the person opens it in StatLab with File › Open to see every result and change it), .pdf, .html or .md for the report, .zip for the report with its parts, .ipynb for the Python code. Nothing runs unless every step is ready. Returns what ran and the report’s text, with graphs by their titles. The first run downloads the Python packages StatLab uses (about 20 MB). ${where}`,
      inputSchema: {
        type: 'object',
        properties: {
          ...recipe,
          data_file: dataFile,
          ...reading,
          outputs: { type: 'array', items: { type: 'string' }, minItems: 1, description: 'The files to write, such as ["shafts.statlab", "shafts.pdf"].' },
          title: { type: 'string', description: 'The report’s title (by default, the recipe’s name).' },
          lang,
        },
        required: ['outputs'],
        additionalProperties: false,
      },
      annotations: { readOnlyHint: false, destructiveHint: true, idempotentHint: true, openWorldHint: false },
    },
  ]
}

interface ServerOptions {
  io: CliIo
  lang: Lang
  locale?: string
  paper?: 'letter' | 'a4'
  run: Run
}

/** The report a run made, as text an AI app can read: the data and code left out, graphs by their titles. */
function reportText(content: ProjectContent, report: ReportInput): string {
  const toggled = reportItems(report)
    .filter((item) => item.key === 'data' && item.defaultOn)
    .map((item) => item.key)
  return reportMarkdown(buildReport(report, { ...content.report, toggled }), 'labels')
}

/** One MCP server: give it each line that arrives, and it writes its answers with io.out. */
export function mcpServer({ io, lang: serverLang, locale, paper, run }: ServerOptions) {
  const pending = new Set<Promise<void>>()
  const send = (message: object) => io.out(JSON.stringify(message))
  const reply = (id: JsonRpcRequest['id'], result: object) => send({ jsonrpc: '2.0', id, result })
  const fail = (id: JsonRpcRequest['id'], code: number, message: string) => send({ jsonrpc: '2.0', id: id ?? null, error: { code, message } })

  // Python starts once and serves every call; a failed start is tried again next time.
  let python: ReturnType<CliIo['python']['start']> | null = null
  const startPython: CliIo['python']['start'] = (dir) => {
    python ??= io.python.start(dir).catch((error: unknown) => {
      python = null
      throw error
    })
    return python
  }

  async function call(name: string, args: Record<string, unknown>, progress: (line: string) => void): Promise<ToolResult> {
    const lang: Lang = typeof args.lang === 'string' && isLang(args.lang) ? args.lang : serverLang
    const t = (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars)
    const problem = (text: string): ToolResult => ({ content: [{ type: 'text', text }], isError: true })
    const expect = (key: string, ok: (value: unknown) => boolean, expected: string) => (args[key] === undefined || ok(args[key]) ? null : t(words.mcpArgument, { name: key, expected }))
    const isText = (value: unknown) => typeof value === 'string' && value.length > 0
    const wrong =
      expect('data_file', isText, 'a path') ??
      expect('sheet', isText, 'text') ??
      expect('header', (value) => typeof value === 'boolean', 'true or false') ??
      expect('statistics', (value) => typeof value === 'boolean', 'true or false') ??
      expect('recipe_file', isText, 'a path') ??
      expect('recipe', (value) => isRecord(value) || isText(value), 'an object or text') ??
      expect('title', isText, 'text') ??
      expect('outputs', (value) => Array.isArray(value) && value.length > 0 && value.every(isText), 'a list of paths') ??
      expect('lang', (value) => typeof value === 'string' && isLang(value), '"en" or "es"')
    if (wrong) return problem(wrong)

    const lines: string[] = []
    const callIo: CliIo = {
      ...io,
      out: (line) => {
        lines.push(line)
        progress(line)
      },
      err: (line) => {
        lines.push(line)
        progress(line)
      },
      python: { ...io.python, start: startPython },
    }
    const options = {
      out: (args.outputs as string[] | undefined) ?? [],
      statistics: args.statistics === true,
      quiet: false,
      lang,
      ...(locale ? { locale } : {}),
      ...(paper ? { paper } : {}),
      ...(typeof args.sheet === 'string' ? { sheet: args.sheet } : {}),
      ...(typeof args.header === 'boolean' ? { header: args.header } : {}),
      ...(typeof args.title === 'string' ? { title: args.title } : {}),
    }
    const data = typeof args.data_file === 'string' ? args.data_file : undefined

    switch (name) {
      case 'get_guide': {
        let worksheet: Worksheet = { columns: [] }
        if (data !== undefined) {
          const read = await readData(data, options, callIo, t)
          if ('error' in read) return problem(read.error)
          worksheet = read.worksheet
        }
        const text = aiFile({ worksheet, lang, statistics: options.statistics, build: io.build, date: io.now().toISOString().slice(0, 10), via: 'mcp' })
        return { content: [{ type: 'text', text }] }
      }
      case 'describe_data': {
        if (data === undefined) return problem(t(words.mcpArgument, { name: 'data_file', expected: 'a path' }))
        const read = await readData(data, options, callIo, t)
        if ('error' in read) return problem(read.error)
        const text = [t(words.mcpFile, { file: data, rows: String(rowCount(read.worksheet)) }), ...worksheetLines(read.worksheet, lang, true)].join('\n')
        return { content: [{ type: 'text', text }] }
      }
      case 'check_recipe':
      case 'run_recipe': {
        const recipeText = isRecord(args.recipe) ? JSON.stringify(args.recipe) : typeof args.recipe === 'string' ? args.recipe : undefined
        const recipeFile = typeof args.recipe_file === 'string' ? args.recipe_file : undefined
        if ((recipeText === undefined) === (recipeFile === undefined)) return problem(t(words.mcpNeedRecipe))
        const command = name === 'check_recipe' ? 'check' : 'run'
        if (command === 'run' && options.out.length === 0) return problem(t(words.mcpArgument, { name: 'outputs', expected: 'a list of paths' }))
        let made: { content: ProjectContent; report: ReportInput } | null = null
        const status = await run({ command, recipe: recipeFile ?? 'recipe', ...(data !== undefined ? { data } : {}), ...options }, callIo, lang, {
          ...(recipeText !== undefined ? { recipeText } : {}),
          onProject: (content, report) => (made = { content, report }),
        })
        let text = lines.join('\n')
        if (made) {
          const { content, report } = made as { content: ProjectContent; report: ReportInput }
          const full = reportText(content, report)
          text += `\n\n${t(words.mcpReport)}\n\n${full.length > MAX_REPORT ? `${full.slice(0, MAX_REPORT)}\n\n${t(words.mcpCut)}` : full}`
        }
        // A check that finds problems did its work; a run that did not finish did not.
        const isError = command === 'check' ? status === 2 : status !== 0
        return { content: [{ type: 'text', text }], ...(isError ? { isError } : {}) }
      }
      default:
        throw new UnknownTool(name)
    }
  }

  async function handle(message: unknown): Promise<void> {
    if (!isRecord(message) || message.jsonrpc !== '2.0' || typeof message.method !== 'string') {
      if (isRecord(message) && 'id' in message && ('result' in message || 'error' in message)) return // An answer to a request this server never makes.
      fail(isRecord(message) ? (message.id as JsonRpcRequest['id']) : null, -32600, 'Invalid request')
      return
    }
    const request = message as unknown as JsonRpcRequest
    const notification = !('id' in message)
    if (notification) return
    const { id } = request
    const params = isRecord(request.params) ? request.params : {}
    switch (request.method) {
      case 'initialize': {
        const asked = typeof params.protocolVersion === 'string' ? params.protocolVersion : ''
        const protocolVersion = (MCP_VERSIONS as readonly string[]).includes(asked) ? asked : MCP_VERSIONS[0]
        reply(id, {
          protocolVersion,
          capabilities: { tools: { listChanged: false } },
          serverInfo: { name: 'statlab', title: 'StatLab', version: CLI_VERSION, websiteUrl: 'https://statlab.cc' },
          instructions: INSTRUCTIONS,
        })
        return
      }
      case 'ping':
        reply(id, {})
        return
      case 'tools/list':
        reply(id, { tools: tools(io.cwd) })
        return
      case 'tools/call': {
        const name = typeof params.name === 'string' ? params.name : ''
        const args = isRecord(params.arguments) ? params.arguments : {}
        const meta = isRecord(params._meta) ? params._meta : {}
        const token = typeof meta.progressToken === 'string' || typeof meta.progressToken === 'number' ? meta.progressToken : undefined
        let count = 0
        const progress = (line: string) => {
          if (token !== undefined) send({ jsonrpc: '2.0', method: 'notifications/progress', params: { progressToken: token, progress: ++count, message: line } })
        }
        try {
          reply(id, await call(name, args, progress))
        } catch (error) {
          if (error instanceof UnknownTool) fail(id, -32602, `Unknown tool: ${error.tool}`)
          else reply(id, { content: [{ type: 'text', text: error instanceof Error ? error.message : String(error) }], isError: true })
        }
        return
      }
      default:
        fail(id, -32601, `Method not found: ${request.method}`)
    }
  }

  return {
    /** Take one line from the client. */
    receive(line: string): Promise<void> {
      let message: unknown
      try {
        message = JSON.parse(line)
      } catch {
        fail(null, -32700, 'Parse error')
        return Promise.resolve()
      }
      const done = handle(message).catch((error: unknown) => io.err(error instanceof Error ? (error.stack ?? error.message) : String(error)))
      pending.add(done)
      void done.finally(() => pending.delete(done))
      return done
    },
    /** Resolves once every call under way has answered. */
    idle: () => Promise.all([...pending]).then(() => {}),
  }
}

class UnknownTool extends Error {
  readonly tool: string
  constructor(tool: string) {
    super(`Unknown tool: ${tool}`)
    this.tool = tool
  }
}

/** A data file's worksheet, read as the command line reads it, or why it could not be. */
async function readData(
  file: string,
  options: { sheet?: string; header?: boolean; locale?: string },
  io: CliIo,
  t: (text: Localized, vars?: Record<string, string>) => string,
): Promise<{ worksheet: Worksheet } | { error: string }> {
  let bytes: Uint8Array
  try {
    bytes = await io.readFile(resolve(io.cwd, file))
  } catch (error) {
    return { error: t(words.cliCantRead, { file, detail: error instanceof Error ? error.message : String(error) }) }
  }
  const read = await readDataFile(file, bytes, { regional: regionalFor(options.locale ?? io.locale), sheet: options.sheet, header: options.header })
  if ('error' in read) {
    const { error } = read
    const detail =
      error.kind === 'no-sheet'
        ? t(words.cliNoSheet, { sheet: error.sheet, sheets: error.sheets.join(', ') })
        : error.kind === 'unreadable'
          ? t(words.cliCantRead, { file, detail: error.detail })
          : error.kind === 'sheet-option'
            ? t(words.cliSheetOption, { file })
            : error.kind === 'project'
              ? t(error.error === 'newer-version' ? words.cliNewerProject : error.error === 'damaged' ? ui.errorDamagedProject : ui.errorNotProject, { name: file })
              : t(words.cliDataKind, { file })
    return { error: detail }
  }
  return read
}

/** `statlab mcp`: serve until the client closes standard input, then let every call finish. */
export async function serveMcp(args: Extract<CliCommand, { command: 'mcp' }>, io: CliIo, lang: Lang, run: Run): Promise<number> {
  io.err(translate(words.mcpStarted, lang))
  // stdout carries the protocol alone: what the commands say goes to the client in each answer.
  const server = mcpServer({ io, lang, run, ...(args.locale ? { locale: args.locale } : {}), ...(args.paper ? { paper: args.paper } : {}) })
  for await (const line of io.input()) {
    if (line.trim()) void server.receive(line)
  }
  await server.idle()
  return 0
}

