// Vite plugin: builds src/sw/sw.ts into dist/sw.js, with the list of files to cache and a version
// that changes whenever one of those files does.
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { build, type Plugin } from 'vite'
import { fileForPath, precachePaths } from '../../src/sw/precache.ts'

/** Every file under `dir`, as paths relative to it with forward slashes. */
function filesUnder(dir: string): string[] {
  return readdirSync(dir, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(dir, join(entry.parentPath, entry.name)).replaceAll('\\', '/'))
}

export function serviceWorker(options: { entry: string; pyodideVersion: string }): Plugin {
  let publicDir = ''
  return {
    name: 'statlab:service-worker',
    apply: 'build',
    // After Vite's own plugins, so index.html is already in the bundle.
    enforce: 'post',
    configResolved(config) {
      publicDir = config.publicDir
    },
    async generateBundle(_, bundle) {
      const built = new Map<string, () => string | Uint8Array>()
      for (const item of Object.values(bundle)) {
        built.set(item.fileName, () => (item.type === 'chunk' ? item.code : item.source))
      }
      if (publicDir) {
        for (const file of filesUnder(publicDir)) {
          if (!built.has(file)) built.set(file, () => readFileSync(join(publicDir, file)))
        }
      }

      const paths = precachePaths([...built.keys()])
      if (!paths.includes('/')) this.error('The service worker found no index.html to cache.')
      const hash = createHash('sha256')
      for (const path of paths) hash.update(path).update('\0').update(built.get(fileForPath(path))!()).update('\0')
      const version = hash.digest('hex').slice(0, 12)

      const result = await build({
        configFile: false,
        logLevel: 'warn',
        publicDir: false,
        define: { __SW_CONFIG__: JSON.stringify({ version, paths, pyodideVersion: options.pyodideVersion }) },
        build: {
          write: false,
          emptyOutDir: false,
          copyPublicDir: false,
          lib: { entry: options.entry, formats: ['iife'], name: 'statlabServiceWorker', fileName: () => 'sw.js' },
        },
      })
      const outputs = Array.isArray(result) ? result : [result]
      const chunk = outputs.flatMap((output) => ('output' in output ? output.output : [])).find((item) => item.type === 'chunk')
      if (!chunk || chunk.type !== 'chunk') this.error('Building the service worker produced no script.')
      this.emitFile({ type: 'asset', fileName: 'sw.js', source: chunk.code })
    },
  }
}
