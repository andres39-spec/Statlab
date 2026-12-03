// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { parseArgs } from './cliArgs'

const ok = (argv: string[]) => {
  const parsed = parseArgs(argv)
  if ('error' in parsed) throw new Error(`Expected a command, got ${JSON.stringify(parsed.error)}`)
  return parsed
}
const error = (argv: string[]) => {
  const parsed = parseArgs(argv)
  if (!('error' in parsed)) throw new Error(`Expected an error, got ${JSON.stringify(parsed)}`)
  return parsed.error
}

describe('parseArgs', () => {
  it('reads run with its files and every option', () => {
    expect(
      ok(['run', 'weekly.json', 'lot 12.csv', '-o', 'a.pdf', '--out=b.html', '--title', 'Lot 12', '--sheet', 'Data', '--no-header', '--lang', 'es', '--locale', 'es-MX', '--paper', 'a4', '-q']),
    ).toEqual({
      command: 'run',
      recipe: 'weekly.json',
      data: 'lot 12.csv',
      out: ['a.pdf', 'b.html'],
      title: 'Lot 12',
      sheet: 'Data',
      header: false,
      lang: 'es',
      locale: 'es-MX',
      paper: 'a4',
      statistics: false,
      quiet: true,
    })
  })

  it('leaves out what is not given', () => {
    expect(ok(['check', 'r.json', 'd.xlsx'])).toEqual({ command: 'check', recipe: 'r.json', data: 'd.xlsx', out: [], statistics: false, quiet: false })
    // A recipe that brings its own data needs no data file.
    expect(ok(['run', 'project.json', '-o', 'p.pdf'])).toEqual({ command: 'run', recipe: 'project.json', out: ['p.pdf'], statistics: false, quiet: false })
    expect(ok(['mcp', '--lang', 'es', '--paper', 'a4'])).toEqual({ command: 'mcp', lang: 'es', paper: 'a4', out: [], statistics: false, quiet: false })
    expect(ok(['ai-file'])).toEqual({ command: 'ai-file', out: [], statistics: false, quiet: false })
    expect(ok(['ai-file', 'd.csv', '--statistics', '--header'])).toEqual({ command: 'ai-file', data: 'd.csv', header: true, out: [], statistics: true, quiet: false })
  })

  it('takes options before the files, and a file after -- even if it starts with a dash', () => {
    expect(ok(['run', '--lang', 'en', 'r.json', '--', '-data.csv'])).toMatchObject({ recipe: 'r.json', data: '-data.csv', lang: 'en' })
  })

  it('reads help and version however they are asked for', () => {
    for (const argv of [[], ['help'], ['--help'], ['-h'], ['run', '--help']]) expect(ok(argv).command).toBe('help')
    for (const argv of [['--version'], ['-v'], ['version']]) expect(ok(argv).command).toBe('version')
    expect(ok(['help', '--lang', 'es'])).toMatchObject({ command: 'help', lang: 'es' })
  })

  it('names what is wrong', () => {
    expect(error(['plot'])).toEqual({ kind: 'unknown-command', command: 'plot' })
    expect(error(['--lang', 'en'])).toEqual({ kind: 'no-command' })
    expect(error(['run'])).toEqual({ kind: 'needs-files', command: 'run' })
    expect(error(['mcp', 'r.json'])).toEqual({ kind: 'extra-argument', argument: 'r.json' })
    expect(error(['mcp', '--out', 'x.pdf'])).toEqual({ kind: 'not-for-command', option: '--out', command: 'mcp' })
    expect(error(['check'])).toEqual({ kind: 'needs-files', command: 'check' })
    expect(error(['run', 'r.json', 'd.csv', 'e.csv'])).toEqual({ kind: 'extra-argument', argument: 'e.csv' })
    expect(error(['ai-file', 'd.csv', 'e.csv'])).toEqual({ kind: 'extra-argument', argument: 'e.csv' })
    expect(error(['run', 'r.json', 'd.csv', '--colour'])).toEqual({ kind: 'unknown-option', option: '--colour' })
    expect(error(['run', 'r.json', 'd.csv', '--out'])).toEqual({ kind: 'option-value', option: '--out' })
    expect(error(['run', 'r.json', 'd.csv', '--title='])).toEqual({ kind: 'option-value', option: '--title' })
    expect(error(['run', 'r.json', 'd.csv', '--lang', 'fr'])).toEqual({ kind: 'bad-lang', value: 'fr' })
    expect(error(['run', 'r.json', 'd.csv', '--paper', 'legal'])).toEqual({ kind: 'bad-paper', value: 'legal' })
    expect(error(['run', 'r.json', 'd.csv', '--locale', 'not a locale'])).toEqual({ kind: 'bad-locale', value: 'not a locale' })
    expect(error(['check', 'r.json', 'd.csv', '--statistics'])).toEqual({ kind: 'not-for-command', option: '--statistics', command: 'check' })
    expect(error(['check', 'r.json', 'd.csv', '-o', 'x.pdf'])).toEqual({ kind: 'not-for-command', option: '--out', command: 'check' })
    expect(error(['ai-file', '--title', 'x'])).toEqual({ kind: 'not-for-command', option: '--title', command: 'ai-file' })
  })

  it('keeps the language of a bad command line, so the error can be in it', () => {
    expect(parseArgs(['plot', '--lang', 'es'])).toEqual({ error: { kind: 'unknown-command', command: 'plot' }, lang: 'es' })
  })
})
