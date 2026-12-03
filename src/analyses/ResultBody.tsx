// A finished result in the Output pane: its tables, graphs and reading. The pane loads this module,
// with every analysis's view and the chart code, the first time it shows a result.
import { useMemo, useState, type SyntheticEvent } from 'react'
import { APP_PALETTE, drawingToSvg } from '../charts/shapes'
import type { Regional } from '../data/regional'
import { formulaLink } from '../app/formulaLinks'
import { useI18n } from '../i18n/context'
import { results } from '../i18n/resultStrings'
import { ui } from '../i18n/strings'
import { LearnLink } from './LearnLink'
import type { AnalysisId, AnalysisResult } from './types'
import { resultView, type ResultView, type ViewGraph, type ViewTable } from './view'

/** A results table: the first column names the rows; headings with a meaning explain it on hover. */
function StatsTable({ table: view }: { table: ViewTable }) {
  const { t } = useI18n()
  const { table, titles, caption } = view
  return (
    <div className="stats" role="region" aria-label={caption ?? t(results.analysisTable)} tabIndex={0}>
      <table className="stats__table">
        {caption && <caption className="stats__caption">{caption}</caption>}
        <thead>
          <tr>
            {table.head.map((head, i) => (
              <th key={i} scope="col">
                {titles?.[i] ? <abbr title={titles[i]}>{head}</abbr> : head}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {table.rows.map((row, r) => (
            <tr key={r}>
              <th scope="row">{row[0]}</th>
              {row.slice(1).map((cell, i) => (
                <td key={i} className={table.numeric[i + 1] ? undefined : 'stats__text'}>
                  {cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}

/** Whether the reader keeps a section open, remembered in this browser for the next results. */
function useRememberedOpen(key: string, initial: boolean): [boolean, (event: SyntheticEvent<HTMLDetailsElement>) => void] {
  const storageKey = `statlab.open.${key}`
  const [open, setOpen] = useState(() => {
    try {
      const stored = localStorage.getItem(storageKey)
      return stored === null ? initial : stored === '1'
    } catch {
      return initial
    }
  })
  const onToggle = (event: SyntheticEvent<HTMLDetailsElement>) => {
    const next = event.currentTarget.open
    setOpen(next)
    try {
      localStorage.setItem(storageKey, next ? '1' : '0')
    } catch {
      // Private windows may refuse storage; the section still opens and closes.
    }
  }
  return [open, onToggle]
}

/** A graph in the app's colors, in pieces when it has them so each scales on its own; with how to read it. */
function Graph({ graph }: { graph: ViewGraph }) {
  const pieces = graph.parts.length ? graph.parts : [graph.drawing]
  return (
    <figure className="chart">
      {pieces.map((piece, i) => (
        // drawingToSvg escapes every piece of text it writes.
        <div key={i} className="chart__picture" style={{ maxWidth: piece.width }} dangerouslySetInnerHTML={{ __html: drawingToSvg(piece, APP_PALETTE) }} />
      ))}
      {graph.key && (
        <figcaption className="chart__key">
          <strong>{graph.title}.</strong> {graph.key}
        </figcaption>
      )}
    </figure>
  )
}

/** What the results say in words, what each term means, and where to learn more. */
function Explanation({ view, analysis }: { view: ResultView; analysis: AnalysisId }) {
  const { t, lang } = useI18n()
  const [explainOpen, onExplainToggle] = useRememberedOpen('explain', true)
  const [glossaryOpen, onGlossaryToggle] = useRememberedOpen('glossary', false)
  return (
    <div className="explain">
      {view.explain.length > 0 && (
        <details className="explain__section" open={explainOpen} onToggle={onExplainToggle}>
          <summary>{t(ui.explainTitle)}</summary>
          {view.explain.map((paragraph, i) => (
            <p key={i} className="explain__text">
              {paragraph}
            </p>
          ))}
        </details>
      )}
      {view.glossary.length > 0 && (
        <details className="explain__section" open={glossaryOpen} onToggle={onGlossaryToggle}>
          <summary>{t(results.glossaryTitle)}</summary>
          <dl className="explain__glossary">
            {view.glossary.map(({ term, text }) => (
              <div key={term}>
                <dt>{term}</dt>
                <dd>{text}</dd>
              </div>
            ))}
          </dl>
        </details>
      )}
      <LearnLink tool={analysis} lead={ui.learnMore} formulas={formulaLink(analysis, lang)} />
    </div>
  )
}

/** A finished result: its tables, graphs and reading, in the reader's language and numbers. */
export function Result({ result, regional, analysis }: { result: AnalysisResult; regional: Regional; analysis: AnalysisId }) {
  const { lang } = useI18n()
  const view = useMemo(() => resultView(result, regional, lang), [result, regional, lang])
  return (
    <>
      {view.tables.map((table, i) => (
        <StatsTable key={i} table={table} />
      ))}
      {view.graphs.map((graph, i) => (
        <Graph key={i} graph={graph} />
      ))}
      <Explanation view={view} analysis={analysis} />
    </>
  )
}
