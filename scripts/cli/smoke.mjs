// Installs the command line from the tarball the build wrote (dist/cli/statlab.tgz) into a new
// folder, as npm does from statlab.cc, and runs it: --version, check and run on a small CSV file,
// with the Python packages from public/pyodide/ as its cache. CI runs it after `npm run build`.
//
//   node scripts/cli/smoke.mjs
import { execFileSync, spawnSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..')
const tarball = join(root, 'dist/cli/statlab.tgz')
if (!existsSync(tarball)) throw new Error(`${tarball} is missing: run npm run build first.`)

const dir = mkdtempSync(join(tmpdir(), 'statlab-cli-'))
const fail = (message) => {
  console.error(`✕ ${message}`)
  process.exitCode = 1
}
try {
  execFileSync('npm', ['install', '--no-audit', '--no-fund', '--loglevel=error', '--prefix', dir, tarball], { stdio: 'inherit' })
  const bin = join(dir, 'node_modules/.bin/statlab')
  const env = { ...process.env, STATLAB_CACHE: join(root, 'public'), LANG: 'en_US.UTF-8' }
  const statlab = (...args) => spawnSync(bin, args, { cwd: dir, env, encoding: 'utf8' })

  const version = statlab('--version')
  if (version.status !== 0 || !/^StatLab command line \d+\.\d+\.\d+ \(build .+\)\n$/.test(version.stdout)) fail(`--version: ${version.stdout}${version.stderr}`)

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

  if (!process.exitCode) console.log(`✓ The command line installs from ${tarball} and runs:\n${run.stdout}`)
} finally {
  rmSync(dir, { recursive: true, force: true })
}
