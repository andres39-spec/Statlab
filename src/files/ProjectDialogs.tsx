import { useId, useState } from 'react'
import { Dialog } from '../app/Dialog'
import { useI18n } from '../i18n/context'
import { ui } from '../i18n/strings'
import { MAX_AUTHOR } from '../output/author'
import type { ProjectInfo } from '../output/entries'
import { Field } from '../tools/ToolDialog'
import type { UnsavedPrompt } from './useProject'

/** File › Project details: the title and description the report starts with, and the user's name. */
export function ProjectDetailsDialog({
  info,
  author,
  onSave,
  onClose,
}: {
  info: ProjectInfo
  author: string
  onSave: (info: ProjectInfo, author: string) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const formId = useId()
  const [title, setTitle] = useState(info.title)
  const [description, setDescription] = useState(info.description)
  const [name, setName] = useState(author)
  return (
    <Dialog
      title={t(ui.detailsTitle)}
      onClose={onClose}
      focusField
      className="details"
      footer={
        <>
          <button type="button" className="button" onClick={onClose}>
            {t(ui.detailsCancel)}
          </button>
          <button type="submit" form={formId} className="button button--primary">
            {t(ui.detailsSave)}
          </button>
        </>
      }
    >
      <form
        id={formId}
        className="details__form"
        onSubmit={(event) => {
          event.preventDefault()
          onSave({ title: title.trim(), description: description.trim() }, name)
        }}
      >
        <Field label={t(ui.detailsProjectTitle)} hint={t(ui.detailsProjectTitleHint)}>
          {(id, describedBy) => (
            <input id={id} aria-describedby={describedBy} value={title} maxLength={200} onChange={(event) => setTitle(event.target.value)} />
          )}
        </Field>
        <Field label={t(ui.detailsDescription)} hint={t(ui.detailsDescriptionHint)}>
          {(id, describedBy) => (
            <textarea
              id={id}
              aria-describedby={describedBy}
              value={description}
              rows={4}
              maxLength={20_000}
              onChange={(event) => setDescription(event.target.value)}
            />
          )}
        </Field>
        <Field label={t(ui.detailsAuthor)} hint={t(ui.detailsAuthorHint)}>
          {(id, describedBy) => (
            <input
              id={id}
              aria-describedby={describedBy}
              value={name}
              maxLength={MAX_AUTHOR}
              autoComplete="name"
              onChange={(event) => setName(event.target.value)}
            />
          )}
        </Field>
      </form>
    </Dialog>
  )
}

/** Before opening a project or starting a new one: save the work in progress, drop it, or stay. */
export function UnsavedDialog({ prompt }: { prompt: UnsavedPrompt }) {
  const { t } = useI18n()
  return (
    <Dialog
      title={t(ui.unsavedTitle)}
      onClose={prompt.cancel}
      className="unsaved"
      footer={
        <>
          <button type="button" className="button" onClick={prompt.cancel}>
            {t(ui.unsavedCancel)}
          </button>
          <button type="button" className="button" onClick={prompt.discard}>
            {t(ui.unsavedDiscard)}
          </button>
          <button type="button" className="button button--primary" onClick={() => void prompt.save()}>
            {t(ui.unsavedSave)}
          </button>
        </>
      }
    >
      <p className="unsaved__text">{t(prompt.action === 'open' ? ui.unsavedOpen : ui.unsavedNew, { name: prompt.name })}</p>
    </Dialog>
  )
}
