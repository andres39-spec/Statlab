// Cause-and-effect diagrams as views: the fishbone drawing and a table of every branch's causes.
import { fishboneDrawing } from '../charts/fishbone'
import type { Regional } from '../data/regional'
import type { Lang } from '../i18n/i18n'
import { results } from '../i18n/resultStrings'
import type { CauseEffectResult } from './qualityResult'
import { cellsTable } from './runChartView'
import { say, type ResultView } from './view'

export function causeEffectView(result: CauseEffectResult, regional: Regional, lang: Lang): ResultView {
  const t = say(lang)
  const separator = regional.decimal === ',' ? '; ' : ', '
  const title = result.effect ? t(results.ceTitleFor, { effect: result.effect }) : t(results.ceTitle)
  const total = result.branches.reduce((sum, branch) => sum + branch.causes.length, 0)
  const explain: string[] = []
  if (total === 0) explain.push(t(results.ceExplainNone))
  else {
    const top = result.branches.reduce((best, branch) => (branch.causes.length > best.causes.length ? branch : best))
    const causes = total === 1 ? t(results.ceCausesOne) : t(results.ceCausesMany, { n: String(total) })
    const branches = result.branches.length === 1 ? t(results.ceBranchesOne) : t(results.ceBranchesMany, { k: String(result.branches.length) })
    explain.push(t(results.ceExplainCount, { causes, effect: result.effect || t(results.ceTheEffect), branches, top: top.label, count: String(top.causes.length) }))
    const empty = result.branches.filter((branch) => branch.causes.length === 0).map((branch) => branch.label)
    if (empty.length > 0) explain.push(t(results.ceExplainEmpty, { labels: empty.join(separator) }))
    if (result.branches.some((branch) => branch.causes.length > 12)) explain.push(t(results.ceExplainCrowded))
    explain.push(t(results.ceExplainNext))
  }
  const list = result.branches.map((branch) => `${branch.label}: ${branch.causes.join(separator) || t(results.ceNoCauses)}`).join('. ')
  const drawing = fishboneDrawing({
    title,
    label: t(results.ceLabel, { title, k: String(result.branches.length), n: String(total), list }),
    effect: result.effect,
    placeholder: t(results.ceEffect),
    branches: result.branches,
    more: (count) => t(results.ceMore, { count: String(count) }),
  })
  const head = [t(results.ceBranch), t(results.ceCount), t(results.ceCauses)]
  const table = cellsTable(
    head,
    result.branches.map((branch) => ({ cells: [branch.label, String(branch.causes.length), branch.causes.join(separator) || t(results.ceNoCauses)], values: [null, branch.causes.length, null] })),
    [false, true, false],
  )
  return {
    tables: result.branches.length ? [{ table, titles: [undefined, t(results.ceCountTitle), undefined] }] : [],
    graphs: [{ title, drawing, parts: [] }],
    explain,
    glossary: [
      { term: t(results.ceGlossaryEffectTerm), text: t(results.ceGlossaryEffect) },
      { term: t(results.ceGlossaryBranchTerm), text: t(results.ceGlossaryBranch) },
    ],
  }
}
