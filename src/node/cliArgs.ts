// The command line's arguments: which command, which files and which options, or what is wrong
// with them. Options may come before, between or after the files; "--" ends them. A recipe that
// brings its own data runs without a data file.
import { isLang, type Lang } from '../i18n/i18n'

export type Paper = 'letter' | 'a4'

export interface FileOptions {
  /** Files to write, by their extension. */
  out: string[]
  title?: string
  sheet?: string
  /** Whether the first row holds column names; detected when not given. */
  header?: boolean
  lang?: Lang
  locale?: string
  paper?: Paper
  statistics: boolean
  quiet: boolean
}

export type CliCommand =
  | { command: 'help'; lang?: Lang }
  | { command: 'version'; lang?: Lang }
  | ({ command: 'run' | 'check'; recipe: string; data?: string } & FileOptions)
  | ({ command: 'ai-file'; data?: string } & FileOptions)
  | ({ command: 'mcp' } & FileOptions)

export type ArgsError =
  | { kind: 'no-command' }
  | { kind: 'unknown-command'; command: string }
  | { kind: 'unknown-option'; option: string }
  | { kind: 'option-value'; option: string }
  | { kind: 'needs-files'; command: string }
  | { kind: 'extra-argument'; argument: string }
  | { kind: 'bad-lang'; value: string }
  | { kind: 'bad-paper'; value: string }
  | { kind: 'bad-locale'; value: string }
  | { kind: 'not-for-command'; option: string; command: string }

type Valued = '--out' | '--title' | '--sheet' | '--lang' | '--locale' | '--paper'
type Flag = '--header' | '--no-header' | '--statistics' | '--quiet' | '--help' | '--version'

const VALUED = new Set<string>(['--out', '--title', '--sheet', '--lang', '--locale', '--paper'])
const FLAGS = new Set<string>(['--header', '--no-header', '--statistics', '--quiet', '--help', '--version'])
const SHORT: Record<string, Valued | Flag> = { '-o': '--out', '-q': '--quiet', '-h': '--help', '-v': '--version' }

/** The options each command uses, beyond --lang, --locale, --quiet and --help. */
const USES: Record<'run' | 'check' | 'ai-file' | 'mcp', ReadonlySet<string>> = {
  run: new Set(['--out', '--title', '--sheet', '--header', '--no-header', '--paper']),
  check: new Set(['--sheet', '--header', '--no-header']),
  'ai-file': new Set(['--out', '--sheet', '--header', '--no-header', '--statistics']),
  mcp: new Set(['--paper']),
}
const EVERYWHERE = new Set(['--lang', '--locale', '--quiet', '--help', '--version'])

function validLocale(value: string): boolean {
  try {
    return Intl.getCanonicalLocales(value).length === 1
  } catch {
    return false
  }
}

export function parseArgs(argv: readonly string[]): CliCommand | { error: ArgsError; lang?: Lang } {
  const positional: string[] = []
  const used: string[] = []
  const options: FileOptions = { out: [], statistics: false, quiet: false }
  let help = false
  let version = false
  let problem: ArgsError | null = null
  const fail = (error: ArgsError) => {
    problem ??= error
  }

  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i]
    if (arg === '--') {
      positional.push(...argv.slice(i + 1))
      break
    }
    if (!arg.startsWith('-') || arg === '-') {
      positional.push(arg)
      continue
    }
    const equals = arg.startsWith('--') ? arg.indexOf('=') : -1
    const name = SHORT[equals >= 0 ? arg.slice(0, equals) : arg] ?? (equals >= 0 ? arg.slice(0, equals) : arg)
    if (FLAGS.has(name) && equals < 0) {
      used.push(name)
      if (name === '--help') help = true
      else if (name === '--version') version = true
      else if (name === '--header' || name === '--no-header') options.header = name === '--header'
      else if (name === '--statistics') options.statistics = true
      else options.quiet = true
      continue
    }
    if (!VALUED.has(name)) {
      fail({ kind: 'unknown-option', option: equals >= 0 ? arg.slice(0, equals) : arg })
      continue
    }
    const value = equals >= 0 ? arg.slice(equals + 1) : argv[++i]
    if (value === undefined || value === '') {
      fail({ kind: 'option-value', option: name })
      continue
    }
    used.push(name)
    switch (name as Valued) {
      case '--out':
        options.out.push(value)
        break
      case '--title':
        options.title = value
        break
      case '--sheet':
        options.sheet = value
        break
      case '--lang':
        if (isLang(value)) options.lang = value
        else fail({ kind: 'bad-lang', value })
        break
      case '--locale':
        if (validLocale(value)) options.locale = value
        else fail({ kind: 'bad-locale', value })
        break
      case '--paper':
        if (value === 'letter' || value === 'a4') options.paper = value
        else fail({ kind: 'bad-paper', value })
        break
    }
  }

  const lang = options.lang
  const withLang = <T extends object>(value: T) => (lang ? { ...value, lang } : value)
  if (help || (argv.length === 0 && !problem)) return withLang({ command: 'help' as const })
  if (version) return withLang({ command: 'version' as const })
  if (problem) return withLang({ error: problem })

  const [command, ...files] = positional
  if (command === 'help') return withLang({ command: 'help' as const })
  if (command === 'version') return withLang({ command: 'version' as const })
  if (command === undefined) return withLang({ error: { kind: 'no-command' } as ArgsError })
  if (command !== 'run' && command !== 'check' && command !== 'ai-file' && command !== 'mcp') return withLang({ error: { kind: 'unknown-command', command } as ArgsError })

  const stray = used.find((option) => !EVERYWHERE.has(option) && !USES[command].has(option))
  if (stray) return withLang({ error: { kind: 'not-for-command', option: stray, command } as ArgsError })
  if (command === 'mcp') {
    if (files.length > 0) return withLang({ error: { kind: 'extra-argument', argument: files[0] } as ArgsError })
    return { command, ...options }
  }
  if (command === 'ai-file') {
    if (files.length > 1) return withLang({ error: { kind: 'extra-argument', argument: files[1] } as ArgsError })
    return { command, ...(files[0] !== undefined ? { data: files[0] } : {}), ...options }
  }
  if (files.length < 1) return withLang({ error: { kind: 'needs-files', command } as ArgsError })
  if (files.length > 2) return withLang({ error: { kind: 'extra-argument', argument: files[2] } as ArgsError })
  return { command, recipe: files[0], ...(files[1] !== undefined ? { data: files[1] } : {}), ...options }
}
