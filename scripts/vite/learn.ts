// Vite plugin: builds the Learn articles in content/learn/ into static pages (src/site/build.ts),
// plus the hubs, the 404 page, sitemap.xml and robots.txt. The script behind the interactive
// demos (src/site/demoClient.ts) becomes its own chunk, built only when an article has a demo and
// loaded only by pages with one. In development it serves the same pages on request, rebuilt from
// the files each time, and Vite serves the demo script from its source. The app imports
// virtual:learn-links, which says which article to link to for each menu tool, and
// virtual:learn-formulas, which says where the formulas page gives each tool's formulas, and
// virtual:learn-summaries, each tool's article with its description, for the file for AI assistants.
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import type { Plugin } from 'vite'
import { buildSite, readFormulaLinks, readToolLinks, readToolSummaries, type ArticleSource } from '../../src/site/build.ts'

const LANGS = ['en', 'es'] as const

function readSources(dir: string): ArticleSource[] {
  return LANGS.flatMap((lang) =>
    (existsSync(join(dir, lang)) ? readdirSync(join(dir, lang)) : [])
      .filter((name) => name.endsWith('.md'))
      .sort()
      .map((name) => ({ lang, id: name.slice(0, -3), text: readFileSync(join(dir, lang, name), 'utf8') })),
  )
}

const LINKS_ID = 'virtual:learn-links'
const FORMULAS_ID = 'virtual:learn-formulas'
const SUMMARIES_ID = 'virtual:learn-summaries'

const today = () => new Date().toISOString().slice(0, 10)

/** The opening of a ```demo block (src/site/markdown.ts renders it). */
const DEMO_FENCE = /^ {0,3}(`{3,}|~{3,})[ \t]*demo(?:[ \t].*)?$/m

/** The virtual modules alone, for builds that use the app's code but make no pages (the Node bundle). */
export function learnModules(options: { content: string }): Plugin {
  return {
    name: 'statlab:learn-modules',
    resolveId(id) {
      return id === LINKS_ID || id === FORMULAS_ID || id === SUMMARIES_ID ? `\0${id}` : undefined
    },
    load(id) {
      if (id === `\0${LINKS_ID}`) return `export default ${JSON.stringify(readToolLinks(readSources(options.content)))}`
      if (id === `\0${FORMULAS_ID}`) return `export default ${JSON.stringify(readFormulaLinks(readSources(options.content)))}`
      if (id === `\0${SUMMARIES_ID}`) return `export default ${JSON.stringify(readToolSummaries(readSources(options.content)))}`
      return undefined
    },
  }
}

export function learnSite(options: { content: string; css: string; demos: string }): Plugin {
  const readCss = () => readFileSync(options.css, 'utf8')
  const modules = learnModules(options)
  let building = false
  let demosRef = ''
  return {
    name: 'statlab:learn',
    resolveId: modules.resolveId,
    load: modules.load,
    configResolved(config) {
      building = config.command === 'build'
    },
    buildStart() {
      // The script goes into the build only when an article has a demo, so the app's offline
      // cache does not carry it for nothing.
      demosRef = ''
      if (building && readSources(options.content).some((source) => DEMO_FENCE.test(source.text))) {
        demosRef = this.emitFile({ type: 'chunk', id: options.demos, name: 'learn-demos' })
      }
    },
    generateBundle() {
      const ref = this.emitFile({ type: 'asset', name: 'learn.css', source: readCss() })
      const site = buildSite(readSources(options.content), `/${this.getFileName(ref)}`, today(), demosRef ? `/${this.getFileName(demosRef)}` : undefined)
      if (!demosRef && site.files.some((file) => file.source.includes('data-demo='))) {
        this.error('A Learn page has a demo, but the demo script was not built: update DEMO_FENCE in scripts/vite/learn.ts')
      }
      if (site.problems.length) {
        this.error(`The Learn articles have ${site.problems.length} problem(s):\n${site.problems.map((p) => `  - ${p}`).join('\n')}`)
      }
      for (const file of site.files) this.emitFile({ type: 'asset', fileName: file.fileName, source: file.source })
    },
    configureServer(server) {
      server.middlewares.use((request, response, next) => {
        const path = (request.url ?? '/').split('?')[0]
        if (path === '/learn.css') {
          response.setHeader('Content-Type', 'text/css; charset=utf-8')
          response.end(readCss())
          return
        }
        if (!/^\/(learn|es\/aprende)(\/|$)|^\/(sitemap\.xml|robots\.txt|404\.html)$/.test(path)) return next()
        const site = buildSite(readSources(options.content), '/learn.css', today(), `/${options.demos}`)
        const wanted = path.endsWith('/') ? `${path.slice(1)}index.html` : path.slice(1)
        const file = site.files.find((f) => f.fileName === wanted)
        if (!file) return next()
        response.setHeader('Content-Type', wanted.endsWith('.xml') ? 'application/xml' : wanted.endsWith('.txt') ? 'text/plain' : 'text/html; charset=utf-8')
        response.end(site.problems.length ? `${file.source}\n<!-- Problems:\n${site.problems.join('\n')}\n-->` : file.source)
      })
    },
  }
}
