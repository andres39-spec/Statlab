// Vite plugin: builds the Learn articles in content/learn/ into static pages (src/site/build.ts),
// plus the hubs, the 404 page, sitemap.xml and robots.txt. In development it serves the same
// pages on request, rebuilt from the files each time. The app imports virtual:learn-links, which
// says which article to link to for each menu tool.
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import type { Plugin } from 'vite'
import { buildSite, readToolLinks, type ArticleSource } from '../../src/site/build.ts'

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
const RESOLVED_LINKS_ID = `\0${LINKS_ID}`

const today = () => new Date().toISOString().slice(0, 10)

export function learnSite(options: { content: string; css: string }): Plugin {
  const readCss = () => readFileSync(options.css, 'utf8')
  return {
    name: 'statlab:learn',
    resolveId(id) {
      return id === LINKS_ID ? RESOLVED_LINKS_ID : undefined
    },
    load(id) {
      if (id !== RESOLVED_LINKS_ID) return undefined
      return `export default ${JSON.stringify(readToolLinks(readSources(options.content)))}`
    },
    generateBundle() {
      const ref = this.emitFile({ type: 'asset', name: 'learn.css', source: readCss() })
      const site = buildSite(readSources(options.content), `/${this.getFileName(ref)}`, today())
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
        const site = buildSite(readSources(options.content), '/learn.css', today())
        const wanted = path.endsWith('/') ? `${path.slice(1)}index.html` : path.slice(1)
        const file = site.files.find((f) => f.fileName === wanted)
        if (!file) return next()
        response.setHeader('Content-Type', wanted.endsWith('.xml') ? 'application/xml' : wanted.endsWith('.txt') ? 'text/plain' : 'text/html; charset=utf-8')
        response.end(site.problems.length ? `${file.source}\n<!-- Problems:\n${site.problems.join('\n')}\n-->` : file.source)
      })
    },
  }
}
