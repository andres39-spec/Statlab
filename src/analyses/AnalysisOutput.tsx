import { useEffect, useId, useState } from 'react'
import type { Regional } from '../data/regional'
import type { EngineState } from '../engine/engine'
import { download } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { formatStatistic, STATISTICS, type DescriptiveResult, type Statistic } from './descriptive'
import type { AnalysisStatus } from './types'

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

/** One row per variable, one column per statistic, as Minitab lays it out. */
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
  status,
  code,
  fileName,
  regional,
  engineState,
}: {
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
      {status.state === 'done' && <DescriptiveTable result={status.result} regional={regional} />}
      <ShowCode code={code} fileName={fileName} />
    </>
  )
}
