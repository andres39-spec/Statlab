// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { ASSET_LIMITS, assetProblems, assetSummary, CLOUDFLARE_FREE } from './assetLimits'

const MiB = 1024 * 1024
const files = (n: number, bytes = 1000) => Array.from({ length: n }, (_, i) => ({ path: `f${i}.js`, bytes }))

describe('the site’s asset limits', () => {
  it('stay below Cloudflare’s free plan', () => {
    expect(ASSET_LIMITS.files).toBeLessThan(CLOUDFLARE_FREE.files)
    expect(ASSET_LIMITS.fileBytes).toBeLessThan(CLOUDFLARE_FREE.fileBytes)
  })

  it('pass a site within them, up to the limits themselves', () => {
    expect(assetProblems(files(ASSET_LIMITS.files))).toEqual([])
    expect(assetProblems([{ path: 'scipy.whl', bytes: 20 * MiB }])).toEqual([])
  })

  it('name too many files, and each file that is too large', () => {
    expect(assetProblems(files(ASSET_LIMITS.files + 1))).toEqual([
      "The site has 15,001 files, more than this check allows (15,000); Cloudflare's free plan stops at 20,000.",
    ])
    expect(assetProblems([{ path: 'pyodide/big.whl', bytes: 21.5 * MiB }, { path: 'a.js', bytes: 10 }])).toEqual([
      'pyodide/big.whl is 21.5 MiB, more than this check allows (20.0 MiB); Cloudflare serves files up to 25.0 MiB.',
    ])
  })

  it('sum up how close the site is', () => {
    expect(assetSummary([{ path: 'a.js', bytes: 10 }, { path: 'pyodide/scipy.whl', bytes: 13.4 * MiB }])).toBe(
      'Site assets: 2 files of 15,000; largest pyodide/scipy.whl at 13.4 MiB of 20.0 MiB.',
    )
  })
})
