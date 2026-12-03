import { lazy, Suspense, useEffect, useId, useState } from 'react'
import type { Freshness } from '../app/useLiveResults'
import type { Regional } from '../data/regional'
import type { EngineState } from '../engine/engine'
import { download } from '../files/fileAccess'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import type { AnalysisId, AnalysisStatus } from './types'

export { LearnLink } from './LearnLink'

/** Tables, graphs and reading, loaded with the views and charts the first time a result shows. */
const Result = lazy(() => import('./ResultBody').then((module) => ({ default: module.Result })))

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

/** Whether the result still matches its data, and the Update button when it does not. */
function FreshnessNote({ freshness, title, onUpdate }: { freshness: Freshness; title: string; onUpdate: () => void }) {
  const { t } = useI18n()
  switch (freshness.state) {
    case 'updating':
      return <p className="output__text output__running">{t(ui.resultUpdating)}</p>
    case 'changed':
      return (
        <p className="output__stale">
          {t(ui.resultChanged)}{' '}
          <button type="button" className="link-button" title={t(ui.resultUpdateTitle, { title })} onClick={onUpdate}>
            {t(ui.resultUpdate)}
          </button>
        </p>
      )
    case 'missing':
      return <p className="output__stale">{t(ui.resultMissing, { columns: freshness.columns.map((name) => `“${name}”`).join(', ') })}</p>
    case 'invalid':
      return <p className="output__stale">{t(ui.resultInvalid)}</p>
  }
}

/** An analysis in the Output pane: waiting for Python, its result, or what went wrong; and its code. */
export function AnalysisOutput({
  analysis,
  title,
  status,
  code,
  fileName,
  regional,
  engineState,
  freshness,
  onUpdate,
}: {
  analysis: AnalysisId
  title: string
  status: AnalysisStatus
  code: string
  fileName: string
  regional: Regional
  engineState: EngineState
  /** Absent while the result matches its data. */
  freshness?: Freshness
  onUpdate: () => void
}) {
  const { t } = useI18n()
  return (
    <>
      {freshness && <FreshnessNote freshness={freshness} title={title} onUpdate={onUpdate} />}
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
        <Suspense fallback={null}>
          <Result result={status.result} regional={regional} analysis={analysis} />
        </Suspense>
      )}
      <ShowCode code={code} fileName={fileName} />
    </>
  )
}
