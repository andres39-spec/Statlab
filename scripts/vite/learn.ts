// Vite plugin for the tests (Vitest) until R11e: v1's code imports virtual:learn-links, which says
// which article to link to for each menu tool, virtual:learn-formulas, which says where the
// formulas page gives each tool's formulas, and virtual:learn-summaries, each tool's article with
// its description, for the file for AI assistants. The site itself is built by `cargo xtask build`
// (xtask/src/build.rs), which gives the app the same links.
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import type { Plugin } from 'vite'
import { readFormulaLinks, readToolLinks, readToolSummaries, type ArticleSource } from '../../src/site/build.ts'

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

/** The virtual modules. */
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
