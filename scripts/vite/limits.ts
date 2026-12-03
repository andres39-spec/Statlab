// Vite plugin: after the build writes the site, check it against the limits of Cloudflare's free
// plan (src/site/assetLimits.ts), failing the build with the reasons when it is over them, warning
// above 80% of them, and logging how close it is. On GitHub Actions it also adds annotations, which
// the run's page and the pull request's checks show, and a section to the run's summary.
import { appendFile, readdir, stat } from 'node:fs/promises'
import { join, relative, sep } from 'node:path'
import type { Plugin, ResolvedConfig } from 'vite'
import { assetProblems, assetSummary, assetWarnings, githubReport, type AssetFile } from '../../src/site/assetLimits.ts'

async function listFiles(root: string, dir = root): Promise<AssetFile[]> {
  const found: AssetFile[] = []
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name)
    if (entry.isDirectory()) found.push(...(await listFiles(root, path)))
    else if (entry.isFile()) found.push({ path: relative(root, path).split(sep).join('/'), bytes: (await stat(path)).size })
  }
  return found
}

export function assetLimits(): Plugin {
  let config: ResolvedConfig
  return {
    name: 'statlab:asset-limits',
    apply: 'build',
    configResolved(resolved) {
      config = resolved
    },
    async closeBundle() {
      const files = await listFiles(config.build.outDir)
      const problems = assetProblems(files)
      const warnings = assetWarnings(files)
      const summary = assetSummary(files)
      if (process.env.GITHUB_ACTIONS === 'true') {
        const report = githubReport({ summary, warnings, problems })
        for (const annotation of report.annotations) console.log(annotation)
        const summaryFile = process.env.GITHUB_STEP_SUMMARY
        if (summaryFile) await appendFile(summaryFile, report.summary)
      }
      if (problems.length > 0) throw new Error(`The site is too large for Cloudflare's free plan:\n${problems.map((problem) => `- ${problem}`).join('\n')}`)
      for (const warning of warnings) config.logger.warn(`Site size warning: ${warning}`)
      config.logger.info(summary)
    },
  }
}
