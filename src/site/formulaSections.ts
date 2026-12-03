// Which section of the Learn formulas page (content/learn/<lang>/formulas.md) gives the formulas
// behind each tool, so the app's dialogs and results can link straight to it. Sections are named
// by their heading in each language; the build checks that every heading exists and gives the app
// the addresses as virtual:learn-formulas.
import type { Lang, Localized } from '../i18n/i18n'
import { articlePath, type Article } from './articles.ts'
import { anchorFor } from './markdown.ts'

/** The id of the formulas article. */
export const FORMULAS_ARTICLE = 'formulas'

export interface FormulaSection {
  heading: Localized
  /** The menu tools whose formulas the section gives, by dotted id. */
  tools: readonly string[]
}

export const FORMULA_SECTIONS: readonly FormulaSection[] = [
  {
    heading: { en: 'Descriptive statistics', es: 'Estadísticas descriptivas' },
    tools: ['stat.basic.descriptive', 'stat.basic.graphical-summary', 'graph.boxplot'],
  },
  { heading: { en: 'Normality tests', es: 'Pruebas de normalidad' }, tools: ['stat.basic.normality'] },
  {
    heading: { en: 'Charts for subgroups', es: 'Gráficas de subgrupos' },
    tools: [
      'stat.control-charts.subgroups.xbar-r',
      'stat.control-charts.subgroups.xbar-s',
      'stat.control-charts.subgroups.xbar',
      'stat.control-charts.subgroups.r',
      'stat.control-charts.subgroups.s',
    ],
  },
  {
    heading: { en: 'Charts for individuals', es: 'Gráficas de valores individuales' },
    tools: ['stat.control-charts.individuals.i-mr', 'stat.control-charts.individuals.i', 'stat.control-charts.individuals.mr'],
  },
  {
    heading: { en: 'Attributes charts', es: 'Gráficas de atributos' },
    tools: ['stat.control-charts.attributes.p', 'stat.control-charts.attributes.np', 'stat.control-charts.attributes.c', 'stat.control-charts.attributes.u'],
  },
  { heading: { en: 'Process capability', es: 'Capacidad de proceso' }, tools: ['stat.quality.capability.normal', 'stat.quality.capability.summary'] },
  { heading: { en: 'Run chart', es: 'Gráfica de corridas' }, tools: ['stat.quality.run-chart'] },
  { heading: { en: 'Chunky-data check', es: 'Revisión de resolución de los datos' }, tools: ['stat.quality.chunky-data'] },
  { heading: { en: 'Probability plots', es: 'Gráficas de probabilidad' }, tools: ['graph.probability'] },
  {
    heading: { en: 'Graphs', es: 'Gráficas' },
    tools: ['graph.histogram', 'graph.interval', 'graph.scatterplot', 'graph.matrix', 'graph.bar', 'graph.pie'],
  },
]

/** For each tool with a section, its address in each language. */
export type FormulaLinks = Record<string, Partial<Record<Lang, string>>>

/**
 * The address of each tool's section on the formulas page, and a problem for each heading the
 * page lacks (its tools then get no link in that language).
 */
export function formulaLinks(articles: readonly Article[]): { links: FormulaLinks; problems: string[] } {
  const links: FormulaLinks = {}
  const problems: string[] = []
  for (const article of articles.filter((a) => a.id === FORMULAS_ARTICLE)) {
    const headings = new Set([...article.body.matchAll(/^#{2,3} +(.+?) *$/gm)].map((match) => match[1]))
    for (const { heading, tools } of FORMULA_SECTIONS) {
      const text = heading[article.lang]
      if (!headings.has(text)) {
        const more = tools.length > 1 ? ` and ${tools.length - 1} more` : ''
        problems.push(`${article.lang}/${article.id}: no heading "${text}", the section for ${tools[0]}${more}`)
        continue
      }
      for (const tool of tools) (links[tool] ??= {})[article.lang] = `${articlePath(article)}#${anchorFor(text)}`
    }
  }
  return { links, problems }
}
