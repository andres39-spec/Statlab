import { useCallback, useMemo, useState, useSyncExternalStore, type ReactNode } from 'react'
import { Shell } from '../app/shell'
import { I18nContext, type I18n } from './context'
import { isLang, translate, type Lang, type Localized } from './i18n'

/**
 * The interface's language, which the Rust shell keeps (src/app/shell.ts): it reads the saved
 * choice or the browser's language, sets <html lang>, remembers changes and draws the picker.
 * React's parts read it from here, and get the shell to mount the app bar and status bar.
 */
export function I18nProvider({ children }: { children: ReactNode }) {
  const [shell] = useState(() => new Shell())
  const subscribe = useCallback(
    (listener: () => void) => {
      const id = shell.onLang(listener)
      return () => shell.offLang(id)
    },
    [shell],
  )
  const current = useSyncExternalStore(subscribe, () => shell.lang())
  const lang: Lang = isLang(current) ? current : 'en'

  const value = useMemo<I18n>(
    () => ({
      lang,
      setLang: (next: Lang) => shell.setLang(next),
      t: (text: Localized, vars?: Record<string, string>) => translate(text, lang, vars),
      shell,
    }),
    [lang, shell],
  )

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>
}
