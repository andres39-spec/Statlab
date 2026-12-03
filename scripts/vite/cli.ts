// Vite plugin: the command line (src/node/bin.ts), published with the site as an npm package at
// /cli/statlab-<version>.tgz, which `npx -y` runs (npx keeps the copy it first downloads from an
// address, so each version has its own), and at /cli/statlab.tgz, always the newest, which
// `npm install -g` fetches again each time. At build time it bundles the command line with the app's code for Node (everything but
// Pyodide, which npm installs beside it at the version the app uses) and packs it with its
// package.json, README and licenses. Nothing is published to the npm registry.
import { readFileSync } from 'node:fs'
import { build, type Plugin, type ResolvedConfig } from 'vite'
import { CLI_LATEST, CLI_TARBALL, CLI_VERSION } from '../../src/node/cliVersion.ts'
import { tarGz } from '../../src/node/tarball.ts'
import { learnModules } from './learn.ts'

/** Where the site serves the package: this version's address, and the newest one. */
export const CLI_PATHS = [new URL(CLI_TARBALL).pathname.slice(1), new URL(CLI_LATEST).pathname.slice(1)]
const ENTRY = 'src/node/bin.ts'
const BUNDLE = 'statlab.mjs'
const LICENSES = 'THIRD-PARTY-LICENSES.md'
/** The time every file in the package gets, as `npm pack` gives them, so a build is reproducible. */
const PACKED = new Date(Date.UTC(1985, 9, 26, 8, 15))

const README = `# StatLab command line

Runs StatLab recipes on data files and writes the reports, on your computer: the same checks,
Python scripts and reports as File › Run recipe at https://statlab.cc. The data never leaves your
computer; the first run downloads the Python packages StatLab uses (NumPy and SciPy, checked
against Pyodide's lock file).

    npx -y ${CLI_TARBALL} run recipe.json data.csv -o report.pdf
    npm install -g ${CLI_LATEST}
    statlab help

npx keeps the copy it downloads from an address; each version has its own address, so the newest
command is always the one at https://statlab.cc/learn/recipes/. Installed with npm, run the same
npm install -g again to update.

Ejecuta recetas de StatLab sobre archivos de datos y escribe los reportes, en tu computadora.
Ayuda en español: \`statlab help --lang es\`.

More / Más: https://statlab.cc/learn/recipes/ · https://statlab.cc/es/aprende/recetas/
MIT License. Third-party licenses: ${LICENSES}.
`

export function cli(options: { content: string; pyodideVersion: string }): Plugin {
  let config: ResolvedConfig
  return {
    name: 'statlab:cli',
    apply: 'build',
    configResolved(resolved) {
      config = resolved
    },
    async generateBundle() {
      const output = await build({
        configFile: false,
        root: config.root,
        mode: config.mode,
        logLevel: 'warn',
        define: config.define,
        plugins: [learnModules({ content: options.content })],
        // Bundle every package but Pyodide, which comes with its own files and finds them itself.
        ssr: { noExternal: true, external: ['pyodide'], target: 'node' },
        build: {
          ssr: ENTRY,
          write: false,
          target: 'node22',
          minify: false,
          copyPublicDir: false,
          license: { fileName: LICENSES },
          rolldownOptions: { output: { entryFileNames: BUNDLE, inlineDynamicImports: true } },
        },
      })
      const files = (Array.isArray(output) ? output : [output]).flatMap((each) => ('output' in each ? each.output : []))
      const chunks = files.filter((file) => file.type === 'chunk')
      const bundle = chunks.find((file) => file.fileName === BUNDLE)
      const licenses = files.find((file) => file.type === 'asset' && file.fileName === LICENSES)
      if (!bundle || chunks.length !== 1) throw new Error(`The command line should bundle into ${BUNDLE} alone, not ${chunks.map((file) => file.fileName).join(', ')}.`)
      if (!licenses || licenses.type !== 'asset') throw new Error(`The command line's build wrote no ${LICENSES}.`)

      const manifest = {
        name: 'statlab',
        version: CLI_VERSION,
        description: 'StatLab’s command line: run StatLab recipes on data files and write the reports, on your computer.',
        license: 'MIT',
        homepage: 'https://statlab.cc/learn/recipes/',
        repository: { type: 'git', url: 'git+https://github.com/andres39-spec/Statlab.git' },
        type: 'module',
        bin: { statlab: BUNDLE },
        engines: { node: '>=22' },
        dependencies: { pyodide: options.pyodideVersion },
      }
      const archive = tarGz(
        [
          { name: 'package/package.json', data: `${JSON.stringify(manifest, null, 2)}\n` },
          { name: `package/${BUNDLE}`, data: bundle.code, executable: true },
          { name: 'package/README.md', data: README },
          { name: 'package/LICENSE', data: readFileSync(new URL('../../LICENSE', import.meta.url)) },
          { name: `package/${LICENSES}`, data: licenses.source },
        ],
        PACKED,
      )
      for (const fileName of CLI_PATHS) this.emitFile({ type: 'asset', fileName, source: archive })
    },
  }
}
