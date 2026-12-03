// The examples' published files: for each example and language, the project file that Help › Examples
// opens, and its report as a PDF and a web page, all made by running the analyses with the Python
// engine in Node. Also the file for AI assistants in each language, for someone who has never opened
// StatLab to give their assistant. scripts/vite/examples.ts writes them into the site at build time
// and serves them in development, so they always come from the code being deployed.
import { buildExample, EXAMPLE_AUTHOR, examplePaper } from '../examples/build'
import { examplePath, type Example } from '../examples/example'
import { EXAMPLES, EXAMPLES_DATE } from '../examples/examples'
import { projectToJson } from '../files/project'
import { LANGS, translate } from '../i18n/i18n'
import { recipes } from '../i18n/recipeStrings'
import { aiFile } from '../recipes/aiFile'
import { buildReport } from '../report/document'
import { reportHtml } from '../report/html'
import { reportPdf } from '../report/pdf'
import { startEngine } from './engine'

export interface PublishedFile {
  /** From the site's root, such as /examples/en/shaft-diameters.pdf. */
  path: string
  contentType: string
  body: string | Uint8Array
}

/** Every example's files in every language. `app` is the commit the project files say they were saved with. */
export async function exampleFiles(options: { packageDir: string; app: string; examples?: readonly Example[] }): Promise<PublishedFile[]> {
  const engine = await startEngine(options.packageDir)
  const files: PublishedFile[] = []
  for (const example of options.examples ?? EXAMPLES) {
    for (const lang of LANGS) {
      const { content, report } = await buildExample(example, lang, { runScript: engine.run, now: EXAMPLES_DATE })
      const doc = buildReport(report, content.report)
      const paper = examplePaper(lang)
      files.push(
        {
          path: examplePath(example, lang, '.statlab'),
          contentType: 'application/json',
          body: projectToJson(content, { now: EXAMPLES_DATE, savedBy: EXAMPLE_AUTHOR, app: options.app }),
        },
        { path: examplePath(example, lang, '.html'), contentType: 'text/html; charset=utf-8', body: reportHtml(doc, paper) },
        { path: examplePath(example, lang, '.pdf'), contentType: 'application/pdf', body: reportPdf(doc, paper, EXAMPLES_DATE) },
      )
    }
  }
  return files
}

/** The file for AI assistants, as StatLab makes it with an empty worksheet, at /ai/<its name> in each language. */
export function aiFiles(options: { app: string; date: string }): PublishedFile[] {
  return LANGS.map((lang) => ({
    path: aiFilePath(lang),
    contentType: 'text/markdown; charset=utf-8',
    body: aiFile({ worksheet: { columns: [] }, lang, statistics: false, build: options.app, date: options.date }),
  }))
}

/** Where the site publishes the file for AI assistants in a language. */
export const aiFilePath = (lang: (typeof LANGS)[number]) => `/ai/${translate(recipes.aiFileName, lang)}`
