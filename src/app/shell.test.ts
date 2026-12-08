import { afterEach, describe, expect, it, vi } from 'vitest'
import { LANG_STORAGE_KEY } from '../i18n/i18n'
import { Shell } from './shell'

describe("the shell's language", () => {
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('prefers the saved choice, and remembers and shows a new one', () => {
    localStorage.setItem(LANG_STORAGE_KEY, 'es')
    const shell = new Shell()
    expect(shell.lang()).toBe('es')
    expect(document.documentElement.lang).toBe('es')
    const heard = vi.fn()
    const id = shell.onLang(heard)
    shell.setLang('en')
    expect(heard).toHaveBeenCalledTimes(1)
    expect(localStorage.getItem(LANG_STORAGE_KEY)).toBe('en')
    expect(document.documentElement.lang).toBe('en')
    shell.offLang(id)
    shell.setLang('es')
    shell.setLang('fr')
    expect(heard).toHaveBeenCalledTimes(1)
    expect(shell.lang()).toBe('es')
  })

  it('ignores an unknown saved value and falls back to the browser language', () => {
    localStorage.setItem(LANG_STORAGE_KEY, 'fr')
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('es-MX')
    expect(new Shell().lang()).toBe('es')
  })

  it('uses English for browsers in other languages', () => {
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('de-DE')
    expect(new Shell().lang()).toBe('en')
  })

  it('still works when storage is blocked', () => {
    vi.spyOn(Storage.prototype, 'getItem').mockImplementation(() => {
      throw new DOMException('blocked', 'SecurityError')
    })
    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new DOMException('blocked', 'SecurityError')
    })
    vi.spyOn(navigator, 'language', 'get').mockReturnValue('en-US')
    const shell = new Shell()
    expect(shell.lang()).toBe('en')
    shell.setLang('es')
    expect(shell.lang()).toBe('es')
  })
})

describe("the shell's title", () => {
  it("names the project, marks unsaved changes, and is the app's name without one", () => {
    const shell = new Shell()
    shell.setProject('lot 12', false)
    expect(document.title).toBe('lot 12 — StatLab SPC')
    shell.setProject('lot 12', true)
    expect(document.title).toBe('• lot 12 — StatLab SPC')
    shell.setProject(undefined, true)
    expect(document.title).toBe('StatLab SPC')
  })
})
