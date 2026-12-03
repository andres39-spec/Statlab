// Help › Examples: the finished example projects, each with a button that opens it in StatLab and
// links to its report as a PDF and as a web page. The site publishes the files (src/node/examples.ts),
// so they download from statlab.cc like the Learn articles; the app itself works without them.
import { useState } from 'react'
import { commandTitle } from '../app/commandTitle'
import { Dialog } from '../app/Dialog'
import { useI18n } from '../i18n/context'
import { recipes as words } from '../i18n/recipeStrings'
import { ui } from '../i18n/strings'
import { examplePath, type Example } from './example'
import { EXAMPLES } from './examples'

interface ExamplesDialogProps {
  title: string
  /** Open a project from its file's name and text, asking first to save unsaved work. */
  onOpen: (name: string, text: string) => void
  onClose: () => void
}

/** The commands an example runs, in the order it first runs them. */
const commandsOf = (example: Example) => [...new Set(example.items.flatMap((item) => (item.kind === 'step' ? [item.command] : [])))]

export function ExamplesDialog({ title, onOpen, onClose }: ExamplesDialogProps) {
  const { t, lang } = useI18n()
  const [opening, setOpening] = useState<string | null>(null)
  const [failed, setFailed] = useState<{ id: string; detail: string } | null>(null)

  const open = async (example: Example) => {
    setOpening(example.id)
    setFailed(null)
    try {
      const response = await fetch(examplePath(example, lang, '.statlab'))
      if (!response.ok) throw new Error(`HTTP ${response.status}`)
      onOpen(`${example.file[lang]}.statlab`, await response.text())
    } catch (error) {
      setFailed({ id: example.id, detail: error instanceof Error ? error.message : String(error) })
      setOpening(null)
    }
  }

  return (
    <Dialog
      title={title}
      onClose={onClose}
      className="dialog--wide examples"
      footer={
        <button type="button" className="button" onClick={onClose}>
          {t(ui.close)}
        </button>
      }
    >
      <p className="examples__intro">{t(words.examplesIntro)}</p>
      <ul className="examples__list">
        {EXAMPLES.map((example) => {
          const tools = commandsOf(example).map((id) => t(commandTitle(id)))
          const titleId = `example-${example.id}`
          return (
            <li key={example.id} className="examples__item" aria-labelledby={titleId}>
              <h3 id={titleId} className="examples__title">
                {example.title[lang]}
              </h3>
              <p className="examples__summary">{example.summary[lang]}</p>
              <details className="examples__tools">
                <summary>{t(words.examplesTools, { count: String(tools.length) })}</summary>
                <p>{tools.join(', ')}</p>
              </details>
              <div className="examples__actions">
                <button type="button" className="button button--primary" disabled={opening !== null} onClick={() => void open(example)}>
                  {t(opening === example.id ? words.examplesOpening : words.examplesOpen)}
                </button>
                <a className="button" href={examplePath(example, lang, '.pdf')} download={`${example.file[lang]}.pdf`}>
                  {t(words.examplesPdf)}
                </a>
                <a className="button" href={examplePath(example, lang, '.html')} target="_blank" rel="noopener">
                  {t(words.examplesWeb)}
                </a>
              </div>
              {failed?.id === example.id && (
                <p className="examples__error" role="alert">
                  {t(words.examplesFailed, { detail: failed.detail })}
                </p>
              )}
            </li>
          )
        })}
      </ul>
    </Dialog>
  )
}
