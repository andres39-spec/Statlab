import { useEffect, useId, useMemo, useState, type SyntheticEvent } from 'react'
import { learnLink } from '../app/learnLinks'
import { APP_PALETTE, drawingToSvg } from '../charts/shapes'
import type { Regional } from '../data/regional'
import type { EngineState } from '../engine/engine'
import { download } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import type { AnalysisId, AnalysisResult, AnalysisStatus } from './types'
import { resultView, type ResultView, type ViewGraph, type ViewTable } from './view'

/** A results table: the first column names the rows; headings with a meaning explain it on hover. */
function StatsTable({ table: view }: { table: ViewTable }) {
  const { t } = useI18n()
  const { table, titles, caption } = view
  return (
    <div className="stats" role="region" aria-label={caption ?? t(ui.analysisTable)} tabIndex={0}>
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

/** A link to the Learn article about a tool, opening in a new tab. */
export function LearnLink({ tool, lead }: { tool: string; lead: Localized }) {
  const { t, lang } = useI18n()
  const link = learnLink(tool, lang)
  if (!link) return null
  return (
    <p className="output__learn">
      {t(lead)}{' '}
      <a href={link.path} target="_blank" rel="noopener">
        {link.title}
        <span className="sr-only"> {t(ui.opensInNewTab)}</span>
      </a>
    </p>
  )
}

/** What the results say in words, what each term means, and where to learn more. */
function Explanation({ view, analysis }: { view: ResultView; analysis: AnalysisId }) {
  const { t } = useI18n()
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
          <summary>{t(ui.glossaryTitle)}</summary>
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
      <LearnLink tool={analysis} lead={ui.learnMore} />
    </div>
  )
}

/** A finished result: its tables, graphs and reading, in the reader's language and numbers. */
function Result({ result, regional, analysis }: { result: AnalysisResult; regional: Regional; analysis: AnalysisId }) {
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

/** "Show code": the Python behind a result, to read, copy or download. */
function ShowCode({ code, fileName }: { code: string; fileName: string }) {
  const { t } = useI18n()
  const id = useId()
  const [open, setOpen] = useState(false)
  const [copied, setCopied] = useState<boolean | null>(null)

  useEffect(() => {
    if (copied === null) return
    const timer = setTimeout(() => setCopied(null), 2000)
    return () => clearTimeout(timer)
  }, [copied])

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(code)
      setCopied(true)
    } catch {
      setCopied(false)
    }
  }

  return (
    <div className="code">
      <div className="code__actions">
        <button type="button" className="link-button" aria-expanded={open} aria-controls={open ? id : undefined} onClick={() => setOpen(!open)}>
          {t(open ? ui.hideCode : ui.showCode)}
        </button>
        {open && (
          <>
            <button type="button" className="link-button" onClick={() => void copy()}>
              {copied ? t(ui.codeCopied) : t(ui.copyCode)}
            </button>
            <button type="button" className="link-button" onClick={() => download(new Blob([code], { type: 'text/x-python' }), fileName)}>
              {t(ui.downloadCode)}
            </button>
          </>
        )}
        <span className="sr-only" role="status">
          {copied === null ? '' : t(copied ? ui.codeCopied : ui.codeCopyFailed)}
        </span>
      </div>
      {open && (
        <div id={id}>
          <p className="code__note">{t(ui.codeNote)}</p>
          <pre className="code__block" tabIndex={0} aria-label={t(ui.codeLabel)}>
            <code>{code}</code>
          </pre>
        </div>
      )}
    </div>
  )
}

/** An analysis in the Output pane: waiting for Python, its result, or what went wrong; and its code. */
export function AnalysisOutput({
  analysis,
  status,
  code,
  fileName,
  regional,
  engineState,
}: {
  analysis: AnalysisId
  status: AnalysisStatus
  code: string
  fileName: string
  regional: Regional
  engineState: EngineState
}) {
  const { t } = useI18n()
  return (
    <>
      {status.state === 'running' && (
        <p className="output__text output__running">{t(engineState === 'ready' ? ui.analysisRunning : ui.analysisStarting)}</p>
      )}
      {status.state === 'failed' && (
        <p className="output__text output__failure" role="alert">
          {status.reason === 'start'
            ? t(ui.analysisStartFailed, { message: status.message })
            : status.reason === 'python'
              ? t(ui.analysisPythonFailed, { message: status.message })
              : t(ui.analysisBadResult)}
        </p>
      )}
      {status.state === 'done' && <Result result={status.result} regional={regional} analysis={analysis} />}
      <ShowCode code={code} fileName={fileName} />
    </>
  )
}
