// Installs the command line from the tarball the build wrote (dist/cli/statlab-<version>.tgz, the
// same bytes as dist/cli/statlab.tgz) into a new folder, as npm does from statlab.cc, and runs it: --version, check and run on a small CSV file,
// run on a project that brings its own data (as an AI assistant writes one), and `statlab mcp`
// driven by the official MCP client over standard input and output, with the Python packages from
// node_modules/.statlab/pyodide/ as its cache. CI runs it after `npm run build`.
//
//   node scripts/cli/smoke.mjs
import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js'

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const latest = join(root, 'dist/cli/statlab.tgz')
if (!existsSync(latest)) throw new Error(`${latest} is missing: run npm run build first.`)
const versioned = readdirSync(join(root, 'dist/cli')).filter((name) => /^statlab-\d+\.\d+\.\d+\.tgz$/.test(name))
if (versioned.length !== 1) throw new Error(`dist/cli should hold one versioned tarball, not ${versioned.join(', ') || 'none'}.`)
const tarball = join(root, 'dist/cli', versioned[0])
if (!readFileSync(tarball).equals(readFileSync(latest))) throw new Error(`${versioned[0]} and statlab.tgz differ.`)

const dir = mkdtempSync(join(tmpdir(), 'statlab-cli-'))
const fail = (message) => {
  console.error(`✕ ${message}`)
  process.exitCode = 1
}
try {
  execFileSync('npm', ['install', '--no-audit', '--no-fund', '--loglevel=error', '--prefix', dir, tarball], { stdio: 'inherit' })
  const bin = join(dir, 'node_modules/.bin/statlab')
  const env = { ...process.env, STATLAB_CACHE: join(root, 'node_modules/.statlab'), LANG: 'en_US.UTF-8' }
  const statlab = (...args) => spawnSync(bin, args, { cwd: dir, env, encoding: 'utf8' })

  const version = statlab('--version')
  const number = versioned[0].slice('statlab-'.length, -'.tgz'.length)
  if (version.status !== 0 || !version.stdout.startsWith(`StatLab command line ${number} (build `)) fail(`--version: ${version.stdout}${version.stderr}`)

  writeFileSync(join(dir, 'lot.csv'), `Diameter\n${Array.from({ length: 30 }, (_, i) => (25 + ((i * 7) % 11 - 5) * 0.002).toFixed(3)).join('\n')}\n`)
  writeFileSync(
    join(dir, 'recipe.json'),
    JSON.stringify({ format: 'statlab-recipe', version: 1, name: 'Smoke test', steps: [{ command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Diameter'] } }] }),
  )
  const check = statlab('check', 'recipe.json', 'lot.csv')
  if (check.status !== 0 || !check.stdout.includes('The step is ready.')) fail(`check: ${check.stdout}${check.stderr}`)

  const run = statlab('run', 'recipe.json', 'lot.csv', '-o', 'report.pdf', '-o', 'lot.statlab')
  if (run.status !== 0) fail(`run: ${run.stdout}${run.stderr}`)
  else if (readFileSync(join(dir, 'report.pdf')).subarray(0, 5).toString() !== '%PDF-') fail('run wrote no PDF')
  else if (!JSON.parse(readFileSync(join(dir, 'lot.statlab'), 'utf8')).output.some((entry) => entry.status?.state === 'done')) fail('run wrote no result')

  // A whole project as an AI assistant writes it: data, details, notes and analyses in one file.
  const values = Array.from({ length: 30 }, (_, i) => Number((25 + ((i * 5) % 13 - 6) * 0.002).toFixed(3)))
  const project = {
    format: 'statlab-recipe',
    version: 2,
    name: 'Lathe 3',
    description: 'Thirty shafts in the order made.',
    data: { columns: [{ name: 'Diameter (mm)', type: 'numeric', values }] },
    steps: [
      { note: 'Is the diameter stable?' },
      { command: 'stat.control-charts.individuals.i-mr', settings: { columns: ['Diameter (mm)'] } },
    ],
  }
  writeFileSync(join(dir, 'lathe-3.json'), JSON.stringify(project))
  const own = statlab('run', 'lathe-3.json', '-o', 'lathe-3.statlab')
  const saved = own.status === 0 ? JSON.parse(readFileSync(join(dir, 'lathe-3.statlab'), 'utf8')) : null
  if (!saved) fail(`run with its own data: ${own.stdout}${own.stderr}`)
  else if (saved.info.title !== 'Lathe 3' || !saved.output.some((entry) => entry.kind === 'note') || !saved.output.some((entry) => entry.status?.state === 'done')) {
    fail(`run with its own data wrote ${JSON.stringify(saved.info)} and ${saved.output.map((entry) => entry.kind).join(', ')}`)
  }

  // statlab mcp, as an AI app starts it.
  const client = new Client({ name: 'smoke', version: '1.0.0' })
  const transport = new StdioClientTransport({ command: bin, args: ['mcp'], cwd: dir, env, stderr: 'pipe' })
  await client.connect(transport)
  try {
    const { tools } = await client.listTools()
    const names = tools.map((tool) => tool.name).join(', ')
    if (names !== 'get_guide, describe_data, check_recipe, run_recipe') fail(`mcp tools: ${names}`)
    const described = await client.callTool({ name: 'describe_data', arguments: { data_file: 'lot.csv' } })
    if (described.isError || !described.content[0].text.includes('`Diameter`: numeric; 30 values')) fail(`mcp describe_data: ${JSON.stringify(described)}`)
    const ran = await client.callTool({ name: 'run_recipe', arguments: { recipe: project, outputs: ['mcp.statlab', 'mcp.pdf'] } })
    const text = ran.content.map((part) => part.text).join('\n')
    if (ran.isError || !text.includes('# Lathe 3') || !text.includes('Is the diameter stable?')) fail(`mcp run_recipe: ${text}`)
    else if (readFileSync(join(dir, 'mcp.pdf')).subarray(0, 5).toString() !== '%PDF-') fail('mcp run_recipe wrote no PDF')
  } finally {
    await client.close()
  }

  if (!process.exitCode) console.log(`✓ The command line installs from ${tarball} and runs:\n${run.stdout}\n✓ It runs a project with its own data, and serves MCP clients.`)
} finally {
  rmSync(dir, { recursive: true, force: true })
}
