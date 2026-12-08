// @vitest-environment node
//
// The report with the Rust's own result views (R6): report.differential.test.ts gives both sides the
// same views; here the Rust makes its views itself, from each entry's result, as v1's `viewOf` does
// with `resultView`, and the reports of the Help › Examples projects, in both languages and both
// regional settings, must be v1's. The views drawn with sin, cos and logarithms may part from v1's
// in the last bit of a coordinate (src/analyses/views.differential.test.ts), so the document is
// compared to 12 significant digits and its HTML and Markdown with each SVG number within a
// hundredth, as charts.differential.test.ts does; their text, and everything else, exactly.
process.env.TZ = 'UTC'

import { describe, expect, it } from 'vitest'
import type { Lang } from '../i18n/i18n'
import { exampleRegional } from '../examples/build'
import { PROJECTS } from '../node/differentialProjects'
import { differences } from '../node/rustData'
import { runReport } from '../node/rustReport'
import { buildReport, reportItems, type ReportInput } from './document'
import { reportHtml } from './html'
import { reportMarkdown } from './markdown'
import type { ReportSettings } from './settings'

const NUMBER = /-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/g

/** Two texts the same but for numbers a hundredth apart: an SVG coordinate rounded either side of a half. */
function textDifference(typescript: string, rust: string): string | null {
  const words = (text: string) => text.split(NUMBER).join('|')
  if (words(typescript) !== words(rust)) return 'their text differs'
  const [a, b] = [typescript.match(NUMBER) ?? [], rust.match(NUMBER) ?? []]
  const far = a.findIndex((x, i) => !(x === b[i] || Math.abs(Number(x) - Number(b[i])) <= 0.0100001))
  return a.length !== b.length ? 'their numbers differ in count' : far >= 0 ? `${a[far]} ≠ ${b[far]}` : null
}

describe("the report with the Rust's own views", () => {
  PROJECTS.forEach((project, index) => {
    for (const lang of ['en', 'es'] as Lang[]) {
      for (const region of ['en', 'es'] as Lang[]) {
        it(`writes example ${index + 1} in ${lang} with ${region} numbers as v1 does`, () => {
          const input: ReportInput = {
            info: project.info,
            entries: project.output,
            worksheet: project.worksheet,
            author: 'Ana',
            fileName: `${project.info.title}.statlab`,
            regional: exampleRegional(region),
            lang,
            now: new Date(Date.UTC(2026, 11, 7, 9, 30)),
            learnLink: () => undefined,
          }
          // No `views`: the Rust makes them.
          const rust = { ...input, now: input.now.getTime(), learnLink: undefined }
          const settings: ReportSettings = { toggled: [], paper: 'auto' }
          expect(differences(reportItems(input), runReport('report.items', { input: rust }))).toEqual([])
          const doc = buildReport(input, settings)
          const rustDoc = runReport('report.build', { input: rust, settings })
          expect(differences(JSON.parse(JSON.stringify(doc)), rustDoc, '', 12)).toEqual([])
          for (const paper of ['letter', 'a4'] as const) {
            expect(textDifference(reportHtml(doc, paper), runReport('report.html', { doc: rustDoc, paper }) as string)).toBeNull()
          }
          for (const images of ['inline', 'files', 'labels'] as const) {
            expect(textDifference(reportMarkdown(doc, images), runReport('report.markdown', { doc: rustDoc, images }) as string)).toBeNull()
          }
        })
      }
    }
  })
})
