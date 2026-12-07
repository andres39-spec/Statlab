// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { runReport } from '../node/rustReport'
import { results } from './resultStrings'

describe("the results' words in Rust", () => {
  it('has every string of results, key for key and word for word, in its order', () => {
    // The Rust's statlab-report/src/views/result_strings.rs, as `view.strings` lists it.
    expect(runReport('view.strings', {})).toEqual(Object.entries(results))
  })
})
