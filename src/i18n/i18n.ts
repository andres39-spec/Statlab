export const LANGS = ['en', 'es'] as const
export type Lang = (typeof LANGS)[number]

/** One piece of interface text in every supported language. */
export type Localized = Record<Lang, string>

/** Where the language chosen is kept in the browser (the Rust shell reads and writes it). */
export const LANG_STORAGE_KEY = 'statlab.lang'

export function isLang(value: unknown): value is Lang {
  return typeof value === 'string' && (LANGS as readonly string[]).includes(value)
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
