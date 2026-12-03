// @vitest-environment node
import { describe, expect, it } from 'vitest'
import { ASSET_LIMITS, ASSET_WARNING, assetProblems, assetSummary, assetWarnings, CLOUDFLARE_FREE, githubReport } from './assetLimits'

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

  it('warn at 80% of the limits, before the build fails', () => {
    expect(ASSET_WARNING).toEqual({ files: 12_000, fileBytes: 16 * MiB })
    expect(assetWarnings(files(ASSET_WARNING.files))).toEqual([])
    expect(assetWarnings([{ path: 'scipy.whl', bytes: 16 * MiB }])).toEqual([])
    expect(assetWarnings(files(ASSET_WARNING.files + 1))).toEqual([
      'The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that.',
    ])
    expect(assetWarnings([{ path: 'pyodide/scipy.whl', bytes: 17.25 * MiB }, { path: 'a.js', bytes: 10 }])).toEqual([
      'pyodide/scipy.whl is 17.3 MiB, 86% of the 20.0 MiB this check allows for a file; the build fails above that.',
    ])
  })

  it('leave what is over the limits to the problems, so nothing is said twice', () => {
    expect(assetWarnings(files(ASSET_LIMITS.files + 1))).toEqual([])
    expect(assetWarnings([{ path: 'big.whl', bytes: 21 * MiB }])).toEqual([])
  })

  it('write annotations and a run summary for GitHub Actions', () => {
    const report = githubReport({
      summary: 'Site assets: 12,001 files of 15,000; largest a.whl at 1.0 MiB of 20.0 MiB.',
      warnings: ['The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that.'],
      problems: ['b.whl is 21.0 MiB, more than this check allows (20.0 MiB);\nCloudflare serves files up to 25.0 MiB.'],
    })
    expect(report.annotations).toEqual([
      // GitHub reads one line per command, so line breaks and % are escaped; it shows them as they were.
      '::warning title=Site size::The site has 12,001 files, 80%25 of the 15,000 this check allows; the build fails above that.',
      '::error title=Site size::b.whl is 21.0 MiB, more than this check allows (20.0 MiB);%0ACloudflare serves files up to 25.0 MiB.',
    ])
    expect(report.summary).toBe(
      [
        "### Site size on Cloudflare's free plan",
        '',
        'Site assets: 12,001 files of 15,000; largest a.whl at 1.0 MiB of 20.0 MiB.',
        '',
        '- **Too large:** b.whl is 21.0 MiB, more than this check allows (20.0 MiB); Cloudflare serves files up to 25.0 MiB.',
        '- **Warning:** The site has 12,001 files, 80% of the 15,000 this check allows; the build fails above that.',
        '',
      ].join('\n'),
    )
  })

  it('write a plain summary when the site is well within the limits', () => {
    const report = githubReport({ summary: 'Site assets: 2 files of 15,000.', warnings: [], problems: [] })
    expect(report.annotations).toEqual([])
    expect(report.summary).toBe("### Site size on Cloudflare's free plan\n\nSite assets: 2 files of 15,000.\n")
  })
})
