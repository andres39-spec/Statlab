import { useEffect, useId, useState, type SyntheticEvent } from 'react'
import { learnLink } from '../app/learnLinks'
import { APP_PALETTE, summaryPlot } from '../charts/summaryPlot'
import type { Regional } from '../data/regional'
import type { EngineState } from '../engine/engine'
import { download } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formatStatistic, STATISTICS, type DescriptiveResult, type Statistic } from './descriptive'
import { explainDescriptive } from './explain'
import type { AnalysisId, AnalysisStatus } from './types'

const HEADERS: Record<Statistic, { label: Localized; title?: Localized }> = {
  N: { label: ui.statN, title: ui.statNTitle },
  'N*': { label: ui.statNMissing, title: ui.statNMissingTitle },
  Mean: { label: ui.statMean },
  'SE Mean': { label: ui.statSEMean, title: ui.statSEMeanTitle },
  StDev: { label: ui.statStDev, title: ui.statStDevTitle },
  Minimum: { label: ui.statMinimum },
  Q1: { label: ui.statQ1, title: ui.statQ1Title },
  Median: { label: ui.statMedian },
  Q3: { label: ui.statQ3, title: ui.statQ3Title },
  Maximum: { label: ui.statMaximum },
}

/** One row per variable, one column per statistic. */
function DescriptiveTable({ result, regional }: { result: DescriptiveResult; regional: Regional }) {
  const { t } = useI18n()
  return (
    <div className="stats" role="region" aria-label={t(ui.analysisTable)} tabIndex={0}>
      <table className="stats__table">
        <thead>
          <tr>
            <th scope="col">{t(ui.analysisVariable)}</th>
            {STATISTICS.map((statistic) => {
              const { label, title } = HEADERS[statistic]
              return (
                <th key={statistic} scope="col">
                  {title ? <abbr title={t(title)}>{t(label)}</abbr> : t(label)}
                </th>
              )
            })}
          </tr>
        </thead>
        <tbody>
          {result.rows.map((row) => (
            <tr key={row.name}>
              <th scope="row">{row.name}</th>
              {STATISTICS.map((statistic) => (
                <td key={statistic}>{formatStatistic(row.stats[statistic], statistic, row.decimals, regional)}</td>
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

/** One summary plot per variable, drawn in the app's colors. */
function SummaryPlots({ result, regional }: { result: DescriptiveResult; regional: Regional }) {
  const { t } = useI18n()
  const plots = result.rows.flatMap((row) => {
    const { Minimum: min, Q1: q1, Median: median, Q3: q3, Maximum: max, Mean: mean } = row.stats
    const show = (value: number | null) => formatStatistic(value, 'Mean', row.decimals, regional)
    const label = t(ui.summaryPlotLabel, {
      name: row.name,
      min: show(min),
      q1: show(q1),
      median: show(median),
      q3: show(q3),
      max: show(max),
      mean: show(mean),
    })
    const svg = summaryPlot({ min, q1, median, q3, max, mean }, { name: row.name, label, decimal: regional.decimal, palette: APP_PALETTE })
    return svg ? [{ name: row.name, svg }] : []
  })
  if (plots.length === 0) return null
  return (
    <figure className="summary-plot">
      {plots.map((plot) => (
        // The SVG is built by summaryPlot, which escapes every piece of text it writes.
        <div key={plot.name} className="summary-plot__chart" dangerouslySetInnerHTML={{ __html: plot.svg }} />
      ))}
      <figcaption className="summary-plot__key">
        <strong>{t(ui.summaryPlotTitle)}.</strong> {t(ui.summaryPlotKey)}
      </figcaption>
    </figure>
  )
}

/** The statistics that the glossary defines, each with the table's own heading. */
const GLOSSARY: { terms: Statistic[]; text: Localized }[] = [
  { terms: ['N'], text: ui.glossaryN },
  { terms: ['N*'], text: ui.glossaryNMissing },
  { terms: ['Mean'], text: ui.glossaryMean },
  { terms: ['SE Mean'], text: ui.glossarySEMean },
  { terms: ['StDev'], text: ui.glossaryStDev },
  { terms: ['Q1', 'Median', 'Q3'], text: ui.glossaryQuartiles },
  { terms: ['Minimum', 'Maximum'], text: ui.glossaryExtremes },
]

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

/** What the results say in words, what each statistic means, and where to learn more. */
function DescriptiveExplanation({ result, regional, analysis }: { result: DescriptiveResult; regional: Regional; analysis: AnalysisId }) {
  const { t } = useI18n()
  const [explainOpen, onExplainToggle] = useRememberedOpen('explain', true)
  const [glossaryOpen, onGlossaryToggle] = useRememberedOpen('glossary', false)
  return (
    <div className="explain">
      <details className="explain__section" open={explainOpen} onToggle={onExplainToggle}>
        <summary>{t(ui.explainTitle)}</summary>
        {result.rows.map((row) => (
          <p key={row.name} className="explain__text">
            {explainDescriptive(row, regional)
              .map((sentence) => t(sentence.text, sentence.vars))
              .join(' ')}
          </p>
        ))}
      </details>
      <details className="explain__section" open={glossaryOpen} onToggle={onGlossaryToggle}>
        <summary>{t(ui.glossaryTitle)}</summary>
        <dl className="explain__glossary">
          {GLOSSARY.map(({ terms, text }) => (
            <div key={terms.join()}>
              <dt>{terms.map((term) => t(HEADERS[term].label)).join(', ')}</dt>
              <dd>{t(text)}</dd>
            </div>
          ))}
        </dl>
      </details>
      <LearnLink tool={analysis} lead={ui.learnMore} />
    </div>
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
      {status.state === 'done' && (
        <>
          <DescriptiveTable result={status.result} regional={regional} />
          <SummaryPlots result={status.result} regional={regional} />
          <DescriptiveExplanation result={status.result} regional={regional} analysis={analysis} />
        </>
      )}
      <ShowCode code={code} fileName={fileName} />
    </>
  )
}
