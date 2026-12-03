// Cloudflare's free plan serves a Worker's static assets up to 20,000 files and 25 MiB a file. The
// build checks the site against lower limits, so it fails, and says why, well before a deploy would;
// the paid plan raises the file count, not the size of a file.
export const CLOUDFLARE_FREE = { files: 20_000, fileBytes: 25 * 1024 * 1024 }
export const ASSET_LIMITS = { files: 15_000, fileBytes: 20 * 1024 * 1024 }

export interface AssetFile {
  /** From the site's root, such as pyodide/314.0.8/pyodide.asm.wasm. */
  path: string
  bytes: number
}

const mib = (bytes: number) => `${(bytes / 1024 / 1024).toFixed(1)} MiB`
const count = (n: number) => n.toLocaleString('en-US')

/** What is over the limits, one sentence each; none when the site fits. */
export function assetProblems(files: readonly AssetFile[], limits = ASSET_LIMITS): string[] {
  const problems: string[] = []
  if (files.length > limits.files) {
    problems.push(`The site has ${count(files.length)} files, more than this check allows (${count(limits.files)}); Cloudflare's free plan stops at ${count(CLOUDFLARE_FREE.files)}.`)
  }
  for (const file of files) {
    if (file.bytes > limits.fileBytes) {
      problems.push(`${file.path} is ${mib(file.bytes)}, more than this check allows (${mib(limits.fileBytes)}); Cloudflare serves files up to ${mib(CLOUDFLARE_FREE.fileBytes)}.`)
    }
  }
  return problems
}

/** One line on how close the site is to the limits, for the build's log. */
export function assetSummary(files: readonly AssetFile[], limits = ASSET_LIMITS): string {
  const largest = files.reduce<AssetFile | null>((top, file) => (!top || file.bytes > top.bytes ? file : top), null)
  const size = largest ? `; largest ${largest.path} at ${mib(largest.bytes)} of ${mib(limits.fileBytes)}` : ''
  return `Site assets: ${count(files.length)} files of ${count(limits.files)}${size}.`
}
