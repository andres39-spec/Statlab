// Vite plugin: after the build writes the site, check it against the limits of Cloudflare's free
// plan (src/site/assetLimits.ts), failing the build with the reasons when it is over them, and log
// how close it is.
import { readdir, stat } from 'node:fs/promises'
import { join, relative, sep } from 'node:path'
import type { Plugin, ResolvedConfig } from 'vite'
import { assetProblems, assetSummary, type AssetFile } from '../../src/site/assetLimits.ts'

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
      if (problems.length > 0) throw new Error(`The site is too large for Cloudflare's free plan:\n${problems.map((problem) => `- ${problem}`).join('\n')}`)
      config.logger.info(assetSummary(files))
    },
  }
}
