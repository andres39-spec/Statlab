// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { runReport } from '../node/rustReport'
import { ui } from './strings'

describe("the interface's words in Rust", () => {
  it('has every string of ui, key for key and word for word, in its order', () => {
    // The Rust's statlab-report/src/i18n/strings.rs, as `i18n.ui` lists it.
    expect(runReport('i18n.ui', {})).toEqual(Object.entries(ui))
  })
})
