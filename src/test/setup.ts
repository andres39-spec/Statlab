import { cleanup, configure } from '@testing-library/react'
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

// Vitest runs without globals, so Testing Library cannot register its own cleanup.
// Tests that run in Node (// @vitest-environment node) have no document.
afterEach(() => {
  if (typeof document === 'undefined') return
  cleanup()
  localStorage.clear()
  document.documentElement.lang = ''
})
