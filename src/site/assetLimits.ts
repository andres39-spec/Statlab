// Cloudflare's free plan serves a Worker's static assets up to 20,000 files and 25 MiB a file. The
// build checks the site against lower limits, so it fails, and says why, well before a deploy would;
// the paid plan raises the file count, not the size of a file.
export const CLOUDFLARE_FREE = { files: 20_000, fileBytes: 25 * 1024 * 1024 }
export const ASSET_LIMITS = { files: 15_000, fileBytes: 20 * 1024 * 1024 }
/** 80% of the limits: the build still passes, but warns, so there is time to act. */
export const ASSET_WARNING = { files: 12_000, fileBytes: 16 * 1024 * 1024 }

export interface AssetFile {
  /** From the site's root, such as assets/statlab_engine_bg-1a2b3c.wasm. */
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

/** What is above 80% of the limits but within them, one sentence each. */
export function assetWarnings(files: readonly AssetFile[], limits = ASSET_LIMITS, warning = ASSET_WARNING): string[] {
  const share = (part: number, whole: number) => `${Math.round((part / whole) * 100)}%`
  const warnings: string[] = []
  if (files.length > warning.files && files.length <= limits.files) {
    warnings.push(`The site has ${count(files.length)} files, ${share(files.length, limits.files)} of the ${count(limits.files)} this check allows; the build fails above that.`)
  }
  for (const file of files) {
    if (file.bytes > warning.fileBytes && file.bytes <= limits.fileBytes) {
      warnings.push(`${file.path} is ${mib(file.bytes)}, ${share(file.bytes, limits.fileBytes)} of the ${mib(limits.fileBytes)} this check allows for a file; the build fails above that.`)
    }
  }
  return warnings
}

/** One line on how close the site is to the limits, for the build's log. */
export function assetSummary(files: readonly AssetFile[], limits = ASSET_LIMITS): string {
  const largest = files.reduce<AssetFile | null>((top, file) => (!top || file.bytes > top.bytes ? file : top), null)
  const size = largest ? `; largest ${largest.path} at ${mib(largest.bytes)} of ${mib(limits.fileBytes)}` : ''
  return `Site assets: ${count(files.length)} files of ${count(limits.files)}${size}.`
}

/**
 * The check's findings for GitHub Actions: annotations, which the run's page and the pull request's
 * checks show, and Markdown for the run's summary (GITHUB_STEP_SUMMARY).
 */
export function githubReport({ summary, warnings, problems }: { summary: string; warnings: readonly string[]; problems: readonly string[] }) {
  // A workflow command is one line: GitHub reads %0A as a line break and %25 as %.
  const escape = (text: string) => text.replace(/%/g, '%25').replace(/\r/g, '%0D').replace(/\n/g, '%0A')
  const oneLine = (text: string) => text.replace(/\s*\n\s*/g, ' ')
  return {
    annotations: [
      ...warnings.map((warning) => `::warning title=Site size::${escape(warning)}`),
      ...problems.map((problem) => `::error title=Site size::${escape(problem)}`),
    ],
    summary: [
      "### Site size on Cloudflare's free plan",
      '',
      summary,
      '',
      ...problems.map((problem) => `- **Too large:** ${oneLine(problem)}`),
      ...warnings.map((warning) => `- **Warning:** ${oneLine(warning)}`),
      ...(problems.length + warnings.length > 0 ? [''] : []),
    ].join('\n'),
  }
}
