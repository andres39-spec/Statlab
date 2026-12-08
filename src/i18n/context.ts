import { createContext, useContext } from 'react'
import type { Shell } from '../app/shell'
import type { Lang, Localized } from './i18n'

export interface I18n {
  lang: Lang
  setLang: (lang: Lang) => void
  /** Translate `text` into the current language. */
  t: (text: Localized, vars?: Record<string, string>) => string
  /** The Rust shell that keeps the language and draws the app bar and status bar. */
  shell: Shell
}

export const I18nContext = createContext<I18n | null>(null)

export function useI18n(): I18n {
  const value = useContext(I18nContext)
  if (!value) throw new Error('useI18n must be used inside <I18nProvider>')
  return value
}
