import { configure } from '@testing-library/dom'
import { afterEach } from 'vitest'

// Dialogs, result views and writers load on first use; on a busy CI runner the first such import in
// a test file can take more than Testing Library's default second, so findBy… and waitFor wait up to 5.
configure({ asyncUtilTimeout: 5000 })

// jsdom has no modal dialogs. This stand-in only toggles `open`; Chromium covers the real behaviour.
if (typeof HTMLDialogElement !== 'undefined' && !HTMLDialogElement.prototype.showModal) {
  HTMLDialogElement.prototype.showModal = function showModal(this: HTMLDialogElement) {
    this.setAttribute('open', '')
  }
  HTMLDialogElement.prototype.close = function close(this: HTMLDialogElement) {
    if (!this.hasAttribute('open')) return
    this.removeAttribute('open')
    this.dispatchEvent(new Event('close'))
  }
}

// The interface's WebAssembly (src/app/shell.ts), as the page loads it before the app starts.
// Its DOM bindings ask whether the global object is a Window, which in jsdom it is not, so it is
// taken for one.
if (typeof document !== 'undefined') {
  const hasInstance = Window[Symbol.hasInstance].bind(Window)
  Object.defineProperty(Window, Symbol.hasInstance, { value: (value: unknown) => value === globalThis || hasInstance(value) })
}
{
  const { initSync } = await import('../app/rust/statlab_interface')
  const { readFileSync } = await import('node:fs')
  initSync({ module: readFileSync('src/app/rust/statlab_interface_bg.wasm') })
}

// Each test leaves the page's storage and language as it found them. Tests that run in Node
// (// @vitest-environment node) have no document. The app itself is tested in Chromium
// (`cargo xtask e2e`).
afterEach(() => {
  if (typeof document === 'undefined') return
  localStorage.clear()
  document.documentElement.lang = ''
})
