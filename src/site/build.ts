// Builds every page of the Learn site from the article sources. Pure: the Vite plugin
// (scripts/vite/learn.ts) reads the files and writes the output; the tests call it directly.
import type { Lang } from '../i18n/i18n'
import { ArticleError, articlePath, checkArticles, createLibrary, hubPath, parseArticle, toolLinks, type Article, type Library, type ToolLinks } from './articles.ts'
import { articlePage, hubPage, notFoundPage, robots, sitemap } from './pages.ts'

export interface ArticleSource {
  lang: Lang
  /** The file name without .md. */
  id: string
  text: string
}

export interface SiteFile {
  /** Path in the output folder, such as learn/what-is-spc/index.html. */
  fileName: string
  source: string
}

export interface Site {
  files: SiteFile[]
  library: Library
  /** Everything that stops the site from building, one line each. */
  problems: string[]
}

/** The app's links to the articles about its tools (virtual:learn-links). Articles that do not parse are left out; the build reports them. */
export function readToolLinks(sources: readonly ArticleSource[]): ToolLinks {
  return toolLinks(
    sources.flatMap((source) => {
      try {
        return [parseArticle(source.id, source.lang, source.text)]
      } catch (error) {
        if (error instanceof ArticleError) return []
        throw error
      }
    }),
  )
}

const indexFile = (path: string) => `${path.slice(1)}index.html`

/**
 * `css` is the stylesheet's URL; `today` (YYYY-MM-DD) dates the home page in the sitemap;
 * `demoScript` is the URL of the script behind the interactive demos (src/site/demoClient.ts).
 */
export function buildSite(sources: readonly ArticleSource[], css: string, today: string, demoScript?: string): Site {
  const problems: string[] = []
  const articles: Article[] = []
  for (const source of sources) {
    try {
      articles.push(parseArticle(source.id, source.lang, source.text))
    } catch (error) {
      if (!(error instanceof ArticleError)) throw error
      problems.push(error.message)
    }
  }
  problems.push(...checkArticles(articles))
  const library = createLibrary(articles)

  const files: SiteFile[] = []
  for (const article of articles) {
    const page = articlePage(article, library, css, demoScript)
    files.push({ fileName: indexFile(articlePath(article)), source: page.html })
    problems.push(...page.problems)
  }
  for (const lang of ['en', 'es'] as const) files.push({ fileName: indexFile(hubPath(lang)), source: hubPage(lang, library, css) })
  files.push({ fileName: '404.html', source: notFoundPage(css) })
  files.push({ fileName: 'sitemap.xml', source: sitemap(library, today) })
  files.push({ fileName: 'robots.txt', source: robots() })
  return { files, library, problems }
}
