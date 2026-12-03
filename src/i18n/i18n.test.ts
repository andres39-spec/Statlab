import { afterEach, describe, expect, it, vi } from 'vitest'
import { cli } from './cliStrings'
import { initialLang, LANG_STORAGE_KEY, LANGS, plural, saveLang, translate } from './i18n'
import { dialogs } from './dialogStrings'
import { recipes } from './recipeStrings'
import { results } from './resultStrings'
import { ui } from './strings'

const placeholders = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map((match) => match[1]).sort()

describe('translate', () => {
  const text = { en: 'Planned for phase {phase}.', es: 'Prevista para la fase {phase}.' }

  it('picks the requested language', () => {
    expect(translate(text, 'es', { phase: 'P1' })).toBe('Prevista para la fase P1.')
  })

  it('fills every occurrence of a placeholder', () => {
    expect(translate({ en: '{a} and {a}', es: '' }, 'en', { a: 'x' })).toBe('x and x')
  })

  it('leaves placeholders without a value untouched', () => {
    expect(translate(text, 'en')).toBe('Planned for phase {phase}.')
  })
})

describe('plural', () => {
  const one = { en: '1 row', es: '1 fila' }
  const other = { en: '{count} rows', es: '{count} filas' }
  it('uses the singular for exactly one', () => {
    expect(plural(1, one, other)).toBe(one)
    expect(plural(0, one, other)).toBe(other)
    expect(plural(2, one, other)).toBe(other)
  })
})

describe('interface strings', () => {
  it('exist in every language with the same placeholders', () => {
    for (const [key, text] of [...Object.entries(ui), ...Object.entries(results), ...Object.entries(dialogs), ...Object.entries(recipes), ...Object.entries(cli)]) {
      for (const lang of LANGS) {
        expect(text[lang].trim(), `${key} (${lang})`).not.toBe('')
        expect(placeholders(text[lang]), `${key} (${lang}) placeholders`).toEqual(placeholders(text.en))
      }
    }
  })
})

describe('initialLang', () => {
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('prefers the saved choice', () => {
    saveLang('es')
    expect(localStorage.getItem(LANG_STORAGE_KEY)).toBe('es')
    expect(initialLang()).toBe('es')
  })

  it('ignores an unknown saved value and falls back to the browser language', () => {
    localStorage.setItem(LANG_STORAGE_KEY, 'fr')
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('es-MX')
    expect(initialLang()).toBe('es')
  })

  it('uses English for browsers in other languages', () => {
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('de-DE')
    expect(initialLang()).toBe('en')
  })

  it('still works when storage is blocked', () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new DOMException('blocked', 'SecurityError')
    })
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('en-US')
    expect(initialLang()).toBe('en')
  })
})

describe('result, dialog, recipe and command-line strings', () => {
  it('are kept apart from the interface strings and each other, with no name in two of them', () => {
    for (const key of Object.keys(results)) expect(Object.hasOwn(ui, key) || Object.hasOwn(dialogs, key), key).toBe(false)
    for (const key of Object.keys(dialogs)) expect(Object.hasOwn(ui, key), key).toBe(false)
    for (const key of Object.keys(recipes)) expect(Object.hasOwn(ui, key) || Object.hasOwn(results, key) || Object.hasOwn(dialogs, key), key).toBe(false)
    for (const key of Object.keys(cli)) expect([ui, results, dialogs, recipes].some((strings) => Object.hasOwn(strings, key)), key).toBe(false)
  })
})
