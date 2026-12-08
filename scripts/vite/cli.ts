// Vite plugin: the command line, published with the site as an npm package at
// /cli/statlab-<version>.tgz, which `npx -y` runs (npx keeps the copy it first downloads from an
// address, so each version has its own), and at /cli/statlab.tgz, always the newest, which
// `npm install -g` fetches again each time. The package holds the command line compiled from Rust
// to WebAssembly (`cargo xtask wasm` writes it to src/node/rust/), the few lines that start it
// (crates/statlab-cli/npm/statlab.cjs), its README and the licenses. It has no dependencies and
// downloads nothing. Nothing is published to the npm registry.
import { readFileSync } from 'node:fs'
import type { Plugin } from 'vite'
import { CLI_LATEST, CLI_TARBALL, CLI_VERSION } from '../../src/node/cliVersion.ts'
import { tarGz } from '../../src/node/tarball.ts'

/** Where the site serves the package: this version's address, and the newest one. */
export const CLI_PATHS = [new URL(CLI_TARBALL).pathname.slice(1), new URL(CLI_LATEST).pathname.slice(1)]
const LAUNCHER = 'statlab.cjs'
const LICENSES = 'THIRD-PARTY-LICENSES.md'
/** The time every file in the package gets, as `npm pack` gives them, so a build is reproducible. */
const PACKED = new Date(Date.UTC(1985, 9, 26, 8, 15))

const README = `# StatLab command line

Runs StatLab recipes on data files and writes the reports, on your computer: the same checks,
analyses and reports as File › Run recipe at https://statlab.cc, written in Rust and compiled to
WebAssembly. The data never leaves your computer, and nothing is downloaded: every analysis runs
here. Native programs for Windows, macOS and Linux are on GitHub's releases page.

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

const read = (path: string) => readFileSync(new URL(`../../${path}`, import.meta.url))

export function cli(): Plugin {
  return {
    name: 'statlab:cli',
    apply: 'build',
    generateBundle() {
      const manifest = {
        name: 'statlab',
        version: CLI_VERSION,
        description: 'StatLab’s command line: run StatLab recipes on data files and write the reports, on your computer.',
        license: 'MIT',
        homepage: 'https://statlab.cc/learn/recipes/',
        repository: { type: 'git', url: 'git+https://github.com/andres39-spec/Statlab.git' },
        bin: { statlab: LAUNCHER },
        engines: { node: '>=22' },
      }
      const archive = tarGz(
        [
          { name: 'package/package.json', data: `${JSON.stringify(manifest, null, 2)}\n` },
          { name: `package/${LAUNCHER}`, data: read('crates/statlab-cli/npm/statlab.cjs'), executable: true },
          { name: 'package/statlab_cli.js', data: read('src/node/rust/statlab_cli.js') },
          { name: 'package/statlab_cli_bg.wasm', data: read('src/node/rust/statlab_cli_bg.wasm') },
          { name: 'package/README.md', data: README },
          { name: 'package/LICENSE', data: read('LICENSE') },
          { name: `package/${LICENSES}`, data: read('public/licenses/rust.txt') },
        ],
        PACKED,
      )
      for (const fileName of CLI_PATHS) this.emitFile({ type: 'asset', fileName, source: archive })
    },
  }
}
