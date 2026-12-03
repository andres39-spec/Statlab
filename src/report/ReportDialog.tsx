// File › Report: tick what goes in the report, see it as it will print, and download it as PDF,
// HTML, Markdown or a ZIP of everything, or download one graph, table or script on its own.
import { useMemo, useRef, useState } from 'react'
import { Dialog } from '../app/Dialog'
import { download, downloadName } from '../files/fileAccess'
import { worksheetToXlsx } from '../files/xlsx'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'
import { csvBytes, reportZip, svgBytes } from './bundle'
import type { Drawing } from '../charts/shapes'
import { buildReport, fileSlug, isIncluded, partName, reportAnalyses, reportItems, toggle, viewOf, type ReportAnalysis, type ReportInput, type ReportItem } from './document'
import { reportHtml } from './html'
import { reportMarkdown } from './markdown'
import { notebook } from './notebook'
import { reportPdf } from './pdf'
import { drawingToPng } from './raster'
import { PAPERS, resolvePaper, type Paper, type ReportSettings } from './settings'

interface ReportDialogProps {
  /** The project; the report is dated when the dialog opens. */
  input: Omit<ReportInput, 'now'>
  settings: ReportSettings
  onChange: (settings: ReportSettings) => void
  /** The project file as it would be saved now, for the ZIP. */
  projectFile: () => { name: string; blob: Blob }
  onClose: () => void
}

interface FileChoice {
  format: string
  what: string
  make: () => { name: string; blob: Blob | Promise<Blob> }
}

const browserLanguages = () => (navigator.languages?.length ? navigator.languages : [navigator.language])

const blob = (data: BlobPart, type: string) => new Blob([data], { type })

export function ReportDialog({ input: project, settings, onChange, projectFile, onClose }: ReportDialogProps) {
  const { t, lang } = useI18n()
  const [now] = useState(() => new Date())
  const input: ReportInput = useMemo(() => ({ ...project, now }), [project, now])
  const items = useMemo(() => reportItems(input), [input])
  const doc = useMemo(() => buildReport(input, settings), [input, settings])
  const analyses = useMemo(() => new Map(reportAnalyses(input.entries).map((analysis) => [analysis.entry.id, analysis])), [input.entries])
  const languages = browserLanguages()
  const paper = resolvePaper(settings.paper, languages)
  const autoPaper = resolvePaper('auto', languages)
  const empty = doc.blocks.length <= 1
  const html = useMemo(() => reportHtml(doc, paper, t(ui.reportNothing)), [doc, paper, t])
  const frame = useRef<HTMLIFrameElement>(null)
  const [status, setStatus] = useState('')
  const [busy, setBusy] = useState(false)
  const base = fileSlug(doc.title)

  const save = async (name: string, make: () => Blob | Promise<Blob>) => {
    setBusy(true)
    setStatus(t(ui.reportBusy, { name }))
    try {
      download(await make(), downloadName(name))
      setStatus(t(ui.reportDone, { name }))
    } catch (error) {
      setStatus(t(ui.reportFailed, { name, message: error instanceof Error ? error.message : String(error) }))
    } finally {
      setBusy(false)
    }
  }

  const pngBytes = async (drawing: Drawing) => {
    try {
      return new Uint8Array(await (await drawingToPng(drawing)).arrayBuffer())
    } catch {
      return null
    }
  }

  const wholeReport: { label: Localized; name: string; title?: Localized; make: () => Blob | Promise<Blob> }[] = [
    { label: ui.reportPdf, name: `${base}.pdf`, make: () => blob(reportPdf(doc, paper, input.now), 'application/pdf') },
    { label: ui.reportHtml, name: `${base}.html`, make: () => blob(reportHtml(doc, paper), 'text/html;charset=utf-8') },
    { label: ui.reportMarkdown, name: `${base}.md`, make: () => blob(reportMarkdown(doc, 'inline'), 'text/markdown;charset=utf-8') },
    {
      label: ui.reportZip,
      name: `${base}.zip`,
      title: ui.reportZipTitle,
      make: async () => {
        const project = projectFile()
        const bytes = await reportZip(input, settings, {
          paper,
          project: { name: downloadName(project.name), data: new Uint8Array(await project.blob.arrayBuffer()) },
          png: pngBytes,
        })
        return blob(bytes, 'application/zip')
      },
    },
  ]

  /** The files one item can be downloaded as on its own. */
  const filesFor = (item: ReportItem): FileChoice[] => {
    if (item.key === 'data') {
      const what = t(ui.reportTheData)
      return [
        { format: 'CSV', what, make: () => ({ name: `${base}-data.csv`, blob: blob(csvBytes(input.worksheet, input.regional), 'text/csv;charset=utf-8') }) },
        { format: 'Excel', what, make: () => ({ name: `${base}-data.xlsx`, blob: worksheetToXlsx(input.worksheet) }) },
      ]
    }
    const [id, part] = item.key.split('#')
    const analysis: ReportAnalysis | undefined = analyses.get(id)
    if (!analysis || !part) return []
    const title = t(analysis.entry.title)
    const view = viewOf(analysis, input)
    /** "CSV", or "CSV 2" for a result's second table. */
    const format = (name: string, i: number, count: number) => (count > 1 ? `${name} ${i + 1}` : name)
    switch (part) {
      case 'table':
        return view.tables.flatMap((table, i) => {
          const what = table.caption ? t(ui.reportTableNamed, { table: table.caption, title }) : t(ui.reportTableOf, { title })
          const file = partName(analysis.name, i, view.tables.length)
          return [
            { format: format('CSV', i, view.tables.length), what, make: () => ({ name: `${file}.csv`, blob: blob(csvBytes(table.table.sheet, input.regional), 'text/csv;charset=utf-8') }) },
            { format: format('Excel', i, view.tables.length), what, make: () => ({ name: `${file}.xlsx`, blob: worksheetToXlsx(table.table.sheet) }) },
          ]
        })
      case 'graph':
        return view.graphs.flatMap((graph, i) => {
          const what = t(ui.reportGraphOf, { graph: graph.title, title })
          const file = partName(analysis.name, i, view.graphs.length)
          return [
            { format: format('SVG', i, view.graphs.length), what, make: () => ({ name: `${file}.svg`, blob: blob(svgBytes(graph.drawing), 'image/svg+xml') }) },
            { format: format('PNG', i, view.graphs.length), what, make: () => ({ name: `${file}.png`, blob: drawingToPng(graph.drawing) }) },
          ]
        })
      case 'code':
        return [
          {
            format: '.py',
            what: t(ui.reportCodeOf, { title }),
            make: () => ({ name: `${analysis.name}.py`, blob: blob(analysis.entry.code, 'text/x-python;charset=utf-8') }),
          },
          {
            format: '.ipynb',
            what: t(ui.reportCodeOf, { title }),
            make: () => {
              const { entry } = analysis
              const text = notebook([{ title, author: entry.author, when: entry.updatedAt ?? entry.createdAt, code: entry.code }], lang)
              return { name: `${analysis.name}.ipynb`, blob: blob(text, 'application/x-ipynb+json') }
            },
          },
        ]
      default:
        return []
    }
  }

  const row = (item: ReportItem, disabled: boolean) => {
    const files = filesFor(item)
    return (
      <div className="report__item">
        <label className="report__check">
          <input type="checkbox" checked={isIncluded(item, settings)} disabled={disabled} onChange={() => onChange(toggle(settings, item.key, items))} />
          <span>{item.label}</span>
        </label>
        {files.length > 0 && (
          <span className="report__files" role="group" aria-label={t(ui.reportItemFiles)}>
            {files.map((file) => {
              const label = t(ui.reportDownloadItem, { what: file.what, format: file.format })
              return (
                <button
                  key={file.format}
                  type="button"
                  className="report__file"
                  aria-label={label}
                  title={label}
                  disabled={busy}
                  onClick={() => {
                    const made = file.make()
                    void save(made.name, () => made.blob)
                  }}
                >
                  {file.format}
                </button>
              )
            })}
          </span>
        )}
      </div>
    )
  }

  const paperName = (choice: Paper) =>
    choice === 'auto'
      ? t(ui.reportPaperAuto, { size: t(autoPaper === 'letter' ? ui.reportPaperLetter : ui.reportPaperA4) })
      : t(choice === 'letter' ? ui.reportPaperLetter : ui.reportPaperA4)

  return (
    <Dialog
      title={t(ui.reportTitle)}
      onClose={onClose}
      className="dialog--report"
      footer={
        <>
          <p className="dialog__summary report__status" role="status">
            {status}
          </p>
          <span className="report__downloads" role="group" aria-label={t(ui.reportDownload)}>
            <button type="button" className="button" disabled={empty} onClick={() => frame.current?.contentWindow?.print()}>
              {t(ui.reportPrint)}
            </button>
            {wholeReport.map((choice) => (
              <button
                key={choice.name}
                type="button"
                className={`button${choice.name.endsWith('.pdf') ? ' button--primary' : ''}`}
                disabled={empty || busy}
                title={choice.title ? t(choice.title) : undefined}
                onClick={() => void save(choice.name, choice.make)}
              >
                {t(choice.label)}
              </button>
            ))}
          </span>
        </>
      }
    >
      <div className="report">
        <section className="report__choices" aria-label={t(ui.reportContents)}>
          <h3 className="report__heading">{t(ui.reportContents)}</h3>
          <ul className="report__items">
            {items.map((item) => (
              <li key={item.key}>
                {row(item, false)}
                {item.children && (
                  <ul className="report__children">
                    {item.children.map((child) => (
                      <li key={child.key}>{row(child, !isIncluded(item, settings))}</li>
                    ))}
                  </ul>
                )}
              </li>
            ))}
          </ul>
          <button type="button" className="button report__reset" disabled={settings.toggled.length === 0} onClick={() => onChange({ ...settings, toggled: [] })}>
            {t(ui.reportReset)}
          </button>
          <label className="report__paper">
            <span>{t(ui.reportPaper)}</span>
            <select value={settings.paper} onChange={(event) => onChange({ ...settings, paper: event.target.value as Paper })}>
              {PAPERS.map((choice) => (
                <option key={choice} value={choice}>
                  {paperName(choice)}
                </option>
              ))}
            </select>
          </label>
          <p className="report__note">{t(ui.reportSettingsSaved)}</p>
          <p className="report__note">{t(ui.reportPdfNote)}</p>
        </section>
        <section className="report__preview" aria-label={t(ui.reportPreview)}>
          <iframe
            ref={frame}
            className="report__frame"
            title={t(ui.reportPreview)}
            // No scripts run in the preview; same-origin lets Print reach it, modals let it print.
            sandbox="allow-same-origin allow-modals allow-popups allow-popups-to-escape-sandbox"
            srcDoc={html}
          />
        </section>
      </div>
    </Dialog>
  )
}
