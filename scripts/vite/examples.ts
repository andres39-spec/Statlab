// Vite plugin: the finished projects under Help › Examples (src/examples/). At build time it runs
// every example's analyses with the Python engine in Node (src/node/examples.ts) and adds the project
// files and reports to the site under /examples/, and the file for AI assistants under /ai/; in
// development it makes them on the first request and again after a source file changes. They are not part of the app's offline cache: like the
// Learn articles, they are pages of the site.
import type { IncomingMessage, ServerResponse } from 'node:http'
import { createServer, type Plugin, type ResolvedConfig, type ViteDevServer } from 'vite'
import { learnModules } from './learn.ts'

/** What src/node/examples.ts exports, loaded through Vite so the app's code resolves as in the app. */
interface PublishedFile {
  path: string
  contentType: string
  body: string | Uint8Array
}
interface Generator {
  exampleFiles(options: { packageDir: string; app: string }): Promise<PublishedFile[]>
  aiFiles(options: { app: string; date: string }): PublishedFile[]
}
const GENERATOR = '/src/node/examples.ts'

export function examples(options: { content: string; packageDir: string; app: string }): Plugin {
  let config: ResolvedConfig
  const make = async (server: ViteDevServer): Promise<PublishedFile[]> => {
    const generator = (await server.ssrLoadModule(GENERATOR)) as Generator
    const ai = generator.aiFiles({ app: options.app, date: new Date().toISOString().slice(0, 10) })
    return [...ai, ...(await generator.exampleFiles({ packageDir: options.packageDir, app: options.app }))]
  }
  return {
    name: 'statlab:examples',
    configResolved(resolved) {
      config = resolved
    },
    configureServer(server) {
      let files: Promise<Map<string, PublishedFile>> | null = null
      server.watcher.on('change', (file) => {
        if (file.startsWith(`${config.root}/src/`)) files = null
      })
      server.middlewares.use((req: IncomingMessage, res: ServerResponse, next: (error?: unknown) => void) => {
        const path = req.url?.split('?')[0]
        if (!path?.startsWith('/examples/') && !path?.startsWith('/ai/')) return next()
        files ??= make(server).then((list) => new Map(list.map((file) => [file.path, file])))
        files.then(
          (found) => {
            const file = found.get(path)
            if (!file) return next()
            res.setHeader('Content-Type', file.contentType)
            res.end(file.body)
          },
          (error: unknown) => {
            files = null
            next(error)
          },
        )
      })
    },
    async generateBundle() {
      if (config.command !== 'build') return
      // A server of its own loads the generator, with the virtual modules the app's code imports.
      const server = await createServer({
        configFile: false,
        root: config.root,
        logLevel: 'error',
        appType: 'custom',
        define: config.define,
        plugins: [learnModules({ content: options.content })],
        server: { middlewareMode: true, hmr: false, ws: false, watch: null },
        optimizeDeps: { noDiscovery: true, include: [] },
      })
      try {
        for (const file of await make(server)) this.emitFile({ type: 'asset', fileName: file.path.slice(1), source: file.body })
      } finally {
        await server.close()
      }
    },
  }
}
