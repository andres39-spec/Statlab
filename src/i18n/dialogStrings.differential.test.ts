// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { runReport } from '../node/rustReport'
import { dialogs } from './dialogStrings'

describe("the Stat and Graph dialogs' words in Rust", () => {
  it('has every string of dialogs, key for key and word for word, in its order', () => {
    // The Rust's statlab-report/src/i18n/dialogs.rs, as `i18n.dialogs` lists it.
    expect(runReport('i18n.dialogs', {})).toEqual(Object.entries(dialogs))
  })
})
