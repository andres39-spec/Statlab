// The shell: its language, the page's title, the keyboard shortcuts, and the page's message when
// its WebAssembly fails to load.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { LANG_STORAGE_KEY } from '../i18n/i18n'
import { Shell, type Mounted } from './rust/statlab_interface'
import { showStartFailure } from './shell'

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

describe('the start failure message', () => {
  afterEach(() => document.body.replaceChildren())

  function failed(saved: string | null, browser: string) {
    const root = document.createElement('div')
    root.append(document.createElement('span'))
    document.body.append(root)
    showStartFailure(root, saved, browser)
    return root
  }

  it('replaces the page with an alert in English', () => {
    const root = failed(null, 'en-US')
    expect(root.children).toHaveLength(1)
    expect(root.firstElementChild?.getAttribute('role')).toBe('alert')
    expect(root.textContent).toMatch(/^StatLab couldn't start\. Reload the page/)
  })

  it("speaks the browser's Spanish", () => {
    expect(failed(null, 'es-MX').textContent).toMatch(/^StatLab no pudo iniciar\./)
  })

  it('prefers the saved language to the browser', () => {
    expect(failed('en', 'es-MX').textContent).toMatch(/^StatLab couldn't start/)
    expect(failed('es', 'en-GB').textContent).toMatch(/^StatLab no pudo iniciar/)
  })
})

describe('the keyboard shortcuts', () => {
  let shell: Shell | null = null
  let listening: Mounted | null = null

  afterEach(() => {
    listening?.unmount()
    listening = null
    shell?.free()
    shell = null
  })

  function listen() {
    const onCommand = vi.fn<(id: string) => void>()
    const undo = vi.fn()
    const redo = vi.fn()
    shell = new Shell()
    listening = shell.listenKeys(onCommand, undo, redo)
    return { onCommand, undo, redo }
  }

  /** Presses Ctrl and a key on `target`; whether the browser's own action was kept away. */
  function press(key: string, options: { shift?: boolean; target?: Element } = {}) {
    const event = new KeyboardEvent('keydown', { key, ctrlKey: true, shiftKey: options.shift ?? false, bubbles: true, cancelable: true })
    ;(options.target ?? document.body).dispatchEvent(event)
    return event.defaultPrevented
  }

  it("runs each working command's shortcut and keeps the browser's own away", () => {
    const { onCommand } = listen()
    expect(press('o')).toBe(true)
    expect(press('s')).toBe(true)
    expect(press('S', { shift: true })).toBe(true)
    expect(press('k')).toBe(true)
    expect(onCommand.mock.calls.map(([id]) => id)).toEqual(['file.open', 'file.save', 'file.save-as', 'calc.super'])
    expect(press('q')).toBe(false)
    expect(onCommand).toHaveBeenCalledTimes(4)
  })

  it('undoes and redoes the worksheet from anywhere but a text field', () => {
    const { undo, redo } = listen()
    press('z')
    press('y')
    press('Z', { shift: true })
    expect(undo).toHaveBeenCalledTimes(1)
    expect(redo).toHaveBeenCalledTimes(2)
    const field = document.createElement('input')
    const editable = document.createElement('div')
    editable.contentEditable = 'true'
    document.body.append(field, editable)
    expect(press('z', { target: field })).toBe(false)
    expect(press('y', { target: field })).toBe(false)
    expect(undo).toHaveBeenCalledTimes(1)
    expect(redo).toHaveBeenCalledTimes(2)
  })

  it('leaves every key alone while a dialog is open', () => {
    const { onCommand, undo } = listen()
    const dialog = document.createElement('dialog')
    dialog.setAttribute('open', '')
    document.body.append(dialog)
    expect(press('s')).toBe(false)
    expect(press('z')).toBe(false)
    expect(onCommand).not.toHaveBeenCalled()
    expect(undo).not.toHaveBeenCalled()
    dialog.remove()
    press('s')
    expect(onCommand).toHaveBeenCalledWith('file.save')
  })

  it('skips a key another handler took, and stops listening once unmounted', () => {
    const { onCommand } = listen()
    const taken = new KeyboardEvent('keydown', { key: 's', ctrlKey: true, bubbles: true, cancelable: true })
    taken.preventDefault()
    document.body.dispatchEvent(taken)
    expect(onCommand).not.toHaveBeenCalled()
    listening?.unmount()
    listening = null
    press('s')
    expect(onCommand).not.toHaveBeenCalled()
  })
})
