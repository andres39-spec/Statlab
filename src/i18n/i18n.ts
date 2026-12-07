export const LANGS = ['en', 'es'] as const
export type Lang = (typeof LANGS)[number]

/** One piece of interface text in every supported language. */
export type Localized = Record<Lang, string>

/** Each language's name, written in that language, for the language picker. */
export const LANG_NAMES: Record<Lang, string> = {
  en: 'English',
  es: 'Español',
}

export const LANG_STORAGE_KEY = 'statlab.lang'

export function isLang(value: unknown): value is Lang {
  return typeof value === 'string' && (LANGS as readonly string[]).includes(value)
}

/** The saved choice first, then the browser's language, then English. */
export function initialLang(): Lang {
  try {
    const saved = localStorage.getItem(LANG_STORAGE_KEY)
    if (isLang(saved)) return saved
  } catch {
    // Storage can be blocked (private windows, site policies). Fall through.
  }
  return navigator.language.toLowerCase().startsWith('es') ? 'es' : 'en'
}

export function saveLang(lang: Lang): void {
  try {
    localStorage.setItem(LANG_STORAGE_KEY, lang)
  } catch {
    // Not remembering the choice is harmless.
  }
}

/** Pick the string for `lang` and fill its `{name}` placeholders from `vars`. */
export function translate(text: Localized, lang: Lang, vars?: Record<string, string>): string {
  let out = text[lang]
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      // A function, so that `$&` and the like in a value are written as they are, not as patterns.
      out = out.replaceAll(`{${name}}`, () => value)
    }
  }
  return out
}

/** The singular text for a count of exactly 1, the plural otherwise (the rule English and Spanish share). */
export const plural = (count: number, one: Localized, other: Localized): Localized => (count === 1 ? one : other)
