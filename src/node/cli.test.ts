// @vitest-environment node
import { describe, expect, it, vi } from 'vitest'
import { parseProject } from '../files/project'
import { runCli, type CliIo } from './cli'
import { CLI_VERSION } from './cliVersion'
import type { EnginePackage } from './engine'

const CSV = 'Diameter,Shift\n25.012,A\n24.998,B\n25.004,A\n25.021,B\n24.990,A\n'
const recipe = (steps: unknown[], name = 'Weekly check') => JSON.stringify({ format: 'statlab-recipe', version: 1, name, steps })
const DESCRIPTIVE = { command: 'stat.basic.descriptive', settings: { columns: ['Diameter'] } }
const IMR = { command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Diameter'] } }

interface Fake extends CliIo {
  files: Map<string, Uint8Array>
  stdout: string[]
  stderr: string[]
  ran: string[]
}

/** An io with files in memory under /work, and Python that is never there unless a test adds it. */
function fakeIo(files: Record<string, string> = {}, overrides: Partial<CliIo> = {}): Fake {
  const stored = new Map<string, Uint8Array>(Object.entries(files).map(([name, text]) => [`/work/${name}`, new TextEncoder().encode(text)]))
  const io: Fake = {
    files: stored,
    stdout: [],
    stderr: [],
    ran: [],
    cwd: '/work',
    env: { STATLAB_CACHE: '/cache' },
    locale: 'en-US',
    build: 'test',
    now: () => new Date('2026-12-03T12:00:00Z'),
    readFile: async (path) => {
      const data = stored.get(path)
      if (!data) throw Object.assign(new Error(`ENOENT: no such file or directory, open '${path}'`), { code: 'ENOENT' })
      return data
    },
    writeFile: async (path, data) => {
      stored.set(path, typeof data === 'string' ? new TextEncoder().encode(data) : data)
    },
    out: (line) => io.stdout.push(line),
    err: (line) => io.stderr.push(line),
    input: async function* () {},
    python: {
      missing: () => {
        throw new Error('Python should not be needed')
      },
      download: async () => {
        throw new Error('Python should not be needed')
      },
      start: async () => {
        throw new Error('Python should not be needed')
      },
    },
    ...overrides,
  }
  return io
}

const text = (io: Fake, name: string) => new TextDecoder().decode(io.files.get(`/work/${name}`))

describe('statlab help and version', () => {
  it('shows the version', async () => {
    const io = fakeIo()
    expect(await runCli(['--version'], io)).toBe(0)
    expect(io.stdout).toEqual([`StatLab command line ${CLI_VERSION} (build test)`])
  })

  it('shows the help in either language, with where the packages are kept', async () => {
    const io = fakeIo()
    expect(await runCli([], io)).toBe(0)
    const help = io.stdout.join('\n')
    expect(help).toContain('statlab run <recipe> [<data>] [options]')
    expect(help).toContain('claude mcp add statlab -- npx -y https://statlab.cc/cli/statlab.tgz mcp')
    expect(help).toContain('/cache/pyodide/')
    expect(help).toContain('statlab-for-ai-assistants.md')
    const es = fakeIo({}, { locale: 'es-MX' })
    expect(await runCli(['help'], es)).toBe(0)
    expect(es.stdout.join('\n')).toContain('Uso:')
  })

  it('explains a command it can’t follow, and exits with 2', async () => {
    const io = fakeIo()
    expect(await runCli(['plot', 'x.csv'], io)).toBe(2)
    expect(io.stderr).toEqual(['There is no command “plot”.', 'Run “statlab help” to see how to use it.'])
    const es = fakeIo()
    expect(await runCli(['run', '--lang', 'es'], es)).toBe(2)
    expect(es.stderr[0]).toBe('“statlab run” necesita un archivo de receta, y un archivo de datos salvo que la receta traiga sus propios datos.')
  })
})

describe('statlab check', () => {
  it('lists every step as ready, with the columns it reads', async () => {
    const io = fakeIo({ 'weekly.json': recipe([DESCRIPTIVE, IMR]), 'lot.csv': CSV })
    expect(await runCli(['check', 'weekly.json', 'lot.csv'], io)).toBe(0)
    expect(io.stdout).toEqual([
      'lot.csv: 5 rows of Diameter, Shift',
      'Recipe “Weekly check”',
      '  ✓ 1. Descriptive statistics: Diameter',
      '  ✓ 2. I-MR chart: Diameter',
      'All 2 steps are ready.',
    ])
    expect(io.stderr).toEqual([])
  })

  it('says what is wrong with each step that isn’t ready, and exits with 1', async () => {
    const io = fakeIo({ 'r.json': recipe([{ command: 'stat.basic.descriptive', settings: { columns: ['Diam'] } }, IMR, { command: 'stat.basic.one-t' }], ''), 'lot.csv': CSV })
    expect(await runCli(['check', 'r.json', 'lot.csv'], io)).toBe(1)
    expect(io.stdout[1]).toBe('Recipe from r.json')
    expect(io.stdout[2]).toBe('  ✕ 1. Descriptive statistics')
    expect(io.stdout[3]).toMatch(/^ {7}.*“Diam”/)
    expect(io.stdout[4]).toBe('  ✓ 2. I-MR chart: Diameter')
    expect(io.stdout[5]).toBe('  ✕ 3. stat.basic.one-t')
    expect(io.stdout[6]).toMatch(/P2/)
    expect(io.stdout.at(-1)).toBe('1 of 3 steps are ready.')
  })

  it('speaks the language of the locale, or the one asked for', async () => {
    const io = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV }, { locale: 'es-MX' })
    expect(await runCli(['check', 'r.json', 'lot.csv'], io)).toBe(0)
    expect(io.stdout).toEqual(['lot.csv: 5 filas de Diameter, Shift', 'Receta “Weekly check”', '  ✓ 1. Estadísticas descriptivas: Diameter', 'El paso está listo.'])
    const en = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV }, { locale: 'es-MX' })
    await runCli(['check', 'r.json', 'lot.csv', '--lang', 'en'], en)
    expect(en.stdout.at(-1)).toBe('The step is ready.')
  })

  it('stays quiet when asked, except for the exit status', async () => {
    const io = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV })
    expect(await runCli(['check', 'r.json', 'lot.csv', '-q'], io)).toBe(0)
    expect(io.stdout).toEqual([])
  })

  it('names a file it can’t read or understand', async () => {
    const missing = fakeIo({ 'r.json': recipe([DESCRIPTIVE]) })
    expect(await runCli(['check', 'r.json', 'lot.csv'], missing)).toBe(2)
    expect(missing.stderr[0]).toMatch(/^StatLab couldn’t read “lot.csv” \(.*no such file/)

    const notJson = fakeIo({ 'r.json': '{ "steps": [ }', 'lot.csv': CSV })
    expect(await runCli(['check', 'r.json', 'lot.csv'], notJson)).toBe(2)
    expect(notJson.stderr[0]).toMatch(/^r\.json isn’t a recipe StatLab can run\. StatLab couldn’t read this as a recipe: the JSON has a mistake/)

    const project = fakeIo({ 'r.statlab': JSON.stringify({ format: 'statlab-project', version: 2 }), 'lot.csv': CSV })
    expect(await runCli(['check', 'r.statlab', 'lot.csv'], project)).toBe(2)
    expect(project.stderr[0]).toBe('r.statlab isn’t a recipe StatLab can run. It’s a StatLab project: give it as the data file, after the recipe.')

    const kind = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.pdf': '%PDF' })
    expect(await runCli(['check', 'r.json', 'lot.pdf'], kind)).toBe(2)
    expect(kind.stderr[0]).toBe('StatLab reads data from .csv, .tsv, .txt and .xlsx files and .statlab projects, not “lot.pdf”.')
  })
})

describe('statlab run', () => {
  it('runs nothing when a step isn’t ready, and writes nothing', async () => {
    const io = fakeIo({ 'r.json': recipe([DESCRIPTIVE, { command: 'graph.histogram', settings: { columns: ['Width'] } }]), 'lot.csv': CSV })
    expect(await runCli(['run', 'r.json', 'lot.csv'], io)).toBe(1)
    expect(io.stderr).toEqual(['Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again.'])
    expect([...io.files.keys()].sort()).toEqual(['/work/lot.csv', '/work/r.json'])
  })

  it('refuses outputs it can’t write, or that would replace an input, before reading anything', async () => {
    const io = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV })
    expect(await runCli(['run', 'r.json', 'lot.csv', '-o', 'report.docx'], io)).toBe(2)
    expect(io.stderr[0]).toBe('StatLab can’t write “report.docx”: name a .pdf, .html, .md, .zip, .statlab or .ipynb file.')
    const same = fakeIo({ 'r.json': recipe([DESCRIPTIVE]), 'lot.statlab': '{}' })
    expect(await runCli(['run', 'r.json', 'lot.statlab', '--out', './lot.statlab'], same)).toBe(2)
    expect(same.stderr[0]).toBe('Writing “./lot.statlab” would replace one of the files StatLab reads. Choose another name.')
  })

  it('downloads Python’s packages the first time, runs every step and writes the report, even when an analysis fails', async () => {
    const packages = [{ name: 'numpy', file_name: 'numpy.whl', sha256: '', depends: [] }] as EnginePackage[]
    const download = vi.fn(async (_dir: string, entries: readonly EnginePackage[], onFile: (entry: EnginePackage, bytes: number) => void) => {
      for (const entry of entries) onFile(entry, 3_250_000)
    })
    const io = fakeIo(
      { 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV },
      {
        python: {
          missing: () => packages,
          download,
          start: async (dir) => ({
            run: async () => {
              throw new Error(`ValueError: no Python in ${dir}`)
            },
          }),
        },
      },
    )
    expect(await runCli(['run', 'r.json', 'lot.csv', '-o', 'out/lot.statlab', '-o', 'lot.pdf'], io)).toBe(1)
    expect(download).toHaveBeenCalledWith(expect.stringMatching(/^\/cache\/pyodide\//), packages, expect.any(Function))
    expect(io.stdout).toEqual([
      'lot.csv: 5 rows of Diameter, Shift',
      'Recipe “Weekly check”',
      '  ✓ 1. Descriptive statistics: Diameter',
      'The step is ready.',
      'Downloading the Python packages StatLab uses, this time only…',
      '  numpy (3.3 MB)',
      'Starting Python…',
      '  ✕ Descriptive statistics: Python reported an error: ValueError: no Python in /cache/pyodide/314.0.8',
      'Wrote out/lot.statlab',
      'Wrote lot.pdf',
    ])
    expect(io.stderr).toEqual(['1 of 1 analyses failed; the report says why.'])
    const project = parseProject(text(io, 'out/lot.statlab'))
    if ('error' in project) throw new Error(project.error)
    expect(project.info.title).toBe('Weekly check')
    expect(project.worksheet.columns[0].name).toBe('Diameter')
    expect(project.output.map((entry) => entry.kind)).toEqual(['message', 'analysis'])
    expect(project.output[1]).toMatchObject({ kind: 'analysis', analysis: 'stat.basic.descriptive', status: { state: 'failed', reason: 'python' } })
    expect(text(io, 'lot.pdf').startsWith('%PDF-')).toBe(true)
  })

  it('says so when Python can’t be had', async () => {
    const io = fakeIo(
      { 'r.json': recipe([DESCRIPTIVE]), 'lot.csv': CSV },
      {
        python: {
          missing: () => [{ name: 'numpy', file_name: 'numpy.whl', sha256: '', depends: [] }],
          download: async () => {
            throw new Error('fetch failed')
          },
          start: async () => {
            throw new Error('unreachable')
          },
        },
      },
    )
    expect(await runCli(['run', 'r.json', 'lot.csv', '-q'], io)).toBe(2)
    expect(io.stdout).toEqual([])
    expect(io.stderr[0]).toMatch(/^StatLab couldn’t download the Python packages it uses \(fetch failed\)/)
    expect(io.files.has('/work/lot.pdf')).toBe(false)
  })
})

describe('a recipe that brings its own data (an AI assistant’s project)', () => {
  const DATA = { columns: [{ name: 'Diameter', type: 'numeric', values: [25.012, 24.998, 25.004, 25.021, 24.99] }] }
  const project = (steps: unknown[], data: unknown = DATA) =>
    JSON.stringify({ format: 'statlab-recipe', version: 2, name: 'Lathe 3', description: 'Shaft diameters in March.', data, steps })
  const NOTE = { note: 'First, the numbers that describe the diameters.' }
  const python = { missing: () => [], download: async () => {}, start: async () => ({ run: async () => ({ value: null, stdout: '' }) }) }

  it('checks its steps against its data, with no data file, and lists its notes', async () => {
    const io = fakeIo({ 'lathe.json': project([NOTE, DESCRIPTIVE]) })
    expect(await runCli(['check', 'lathe.json'], io)).toBe(0)
    expect(io.stdout).toEqual([
      'the recipe’s data: 5 rows of Diameter',
      'Recipe “Lathe 3”',
      '  · 1. Note: First, the numbers that describe the diameters.',
      '  ✓ 2. Descriptive statistics: Diameter',
      'The step is ready.',
    ])
  })

  it('runs into a project with its title, description and notes, named after the recipe file', async () => {
    const io = fakeIo({ 'lathe.recipe.json': project([NOTE, DESCRIPTIVE, { note: 'Then a control chart.' }, IMR]) }, { python })
    expect(await runCli(['run', 'lathe.recipe.json', '-o', 'lathe.statlab'], io)).toBe(1) // Fake Python gives no result.
    const made = parseProject(text(io, 'lathe.statlab'))
    if ('error' in made) throw new Error(made.error)
    expect(made.info).toEqual({ title: 'Lathe 3', description: 'Shaft diameters in March.' })
    expect(made.worksheet).toEqual({ columns: [{ name: 'Diameter', type: 'numeric', values: [25.012, 24.998, 25.004, 25.021, 24.99] }] })
    expect(made.output.map((entry) => entry.kind)).toEqual(['message', 'note', 'analysis', 'note', 'analysis'])
    expect(made.output[1]).toMatchObject({ kind: 'note', text: NOTE.note })

    const named = fakeIo({ 'lathe.recipe.json': project([NOTE]) }, { python })
    expect(await runCli(['run', 'lathe.recipe.json'], named)).toBe(0)
    expect(named.stdout).toContain('The recipe has no analyses to run, only data or notes.')
    expect(named.stdout.at(-1)).toBe('Wrote lathe.pdf')
  })

  it('names every problem with its data, and runs nothing', async () => {
    const data = { columns: [{ name: 'Diameter', type: 'numeric', values: [25.01, '25,02'] }] }
    const io = fakeIo({ 'lathe.json': project([DESCRIPTIVE], data) })
    expect(await runCli(['run', 'lathe.json'], io)).toBe(1)
    expect(io.stdout).toEqual([
      'The recipe’s data has problems:',
      '  ✕ Column 1 (“Diameter”), row 2: a numeric column takes numbers, or null when missing.',
    ])
    expect(io.stderr).toEqual(['Nothing was run. Fix the steps marked ✕ in the recipe, or the data, and try again.'])
    expect(io.files.has('/work/lathe.pdf')).toBe(false)
  })

  it('takes a data file only when the recipe brings none', async () => {
    const twice = fakeIo({ 'lathe.json': project([DESCRIPTIVE]), 'lot.csv': CSV })
    expect(await runCli(['check', 'lathe.json', 'lot.csv'], twice)).toBe(2)
    expect(twice.stderr[0]).toBe('lathe.json brings its own data, so it takes no data file.')
    const none = fakeIo({ 'r.json': recipe([DESCRIPTIVE]) })
    expect(await runCli(['check', 'r.json'], none)).toBe(2)
    expect(none.stderr[0]).toBe('r.json brings no data of its own: give a data file after it.')
  })
})

describe('statlab ai-file', () => {
  it('writes the file for AI assistants with the data’s column names', async () => {
    const io = fakeIo({ 'lot.csv': CSV })
    expect(await runCli(['ai-file', 'lot.csv', '--statistics'], io)).toBe(0)
    const file = text(io, 'statlab-for-ai-assistants.md')
    expect(file).toContain('Diameter')
    expect(file).toContain('statlab-recipe')
    expect(io.stdout).toEqual(['lot.csv: 5 rows of Diameter, Shift', 'Wrote statlab-for-ai-assistants.md'])
  })

  it('works without data, in Spanish, and only writes Markdown', async () => {
    const io = fakeIo({}, { locale: 'es-ES' })
    expect(await runCli(['ai-file'], io)).toBe(0)
    expect(io.files.has('/work/statlab-para-asistentes-de-ia.md')).toBe(true)
    const txt = fakeIo()
    expect(await runCli(['ai-file', '-o', 'ai.txt'], txt)).toBe(2)
    expect(txt.stderr[0]).toBe('The file for AI assistants is Markdown, so “ai.txt” should end in .md.')
  })
})
