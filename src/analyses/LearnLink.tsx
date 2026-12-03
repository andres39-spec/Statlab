import { learnLink } from '../app/learnLinks'
import { useI18n } from '../i18n/context'
import type { Localized } from '../i18n/i18n'
import { ui } from '../i18n/strings'

/** A link to the Learn article about a tool, and to its formulas when given, opening in a new tab. */
export function LearnLink({ tool, lead, formulas }: { tool: string; lead: Localized; formulas?: string }) {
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
      {formulas && (
        <>
          {' · '}
          <a href={formulas} target="_blank" rel="noopener">
            {t(ui.formulasLink)}
            <span className="sr-only"> {t(ui.opensInNewTab)}</span>
          </a>
        </>
      )}
    </p>
  )
}
