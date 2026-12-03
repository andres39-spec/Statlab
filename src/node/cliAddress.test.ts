// @vitest-environment node
// npx keeps the copy it first downloads from an address, so every command that runs the command line
// with npx names this version's address, and a new version means new commands everywhere: in the
// guide, the Learn articles, the Claude Code plugin and the command line's own help.
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { describe, expect, it } from 'vitest'
import { cli as words } from '../i18n/cliStrings'
import { CLI_LATEST, CLI_TARBALL, CLI_VERSION } from './cliVersion'

const root = decodeURIComponent(new URL('../../', import.meta.url).pathname)

function filesUnder(dir: string): string[] {
  return readdirSync(join(root, dir), { withFileTypes: true }).flatMap((entry) =>
    entry.isDirectory() ? filesUnder(join(dir, entry.name)) : [join(dir, entry.name)],
  )
}

/** Every file a user reads a command in, and the plugin's own files. */
const sources = [
  'README.md',
  'src/guide/guide.en.md',
  'src/guide/guide.es.md',
  'src/recipes/aiGuide.en.md',
  'src/recipes/aiGuide.es.md',
  ...filesUnder('content/learn'),
  ...filesUnder('plugins'),
  '.claude-plugin/marketplace.json',
].map((path) => ({ path, text: readFileSync(join(root, path), 'utf8') }))

describe('the command line’s address', () => {
  it('carries the version, and the newest one has its own', () => {
    expect(CLI_TARBALL).toBe(`https://statlab.cc/cli/statlab-${CLI_VERSION}.tgz`)
    expect(CLI_LATEST).toBe('https://statlab.cc/cli/statlab.tgz')
  })

  it('is this version’s wherever a version is named', () => {
    const stale = sources.flatMap(({ path, text }) =>
      [...text.matchAll(/statlab\.cc\/cli\/statlab-([\d.]+)\.tgz/g)].filter((match) => match[1] !== CLI_VERSION).map((match) => `${path}: ${match[0]}`),
    )
    expect(stale).toEqual([])
  })

  it('is never the newest-version address after npx, which would keep its first copy', () => {
    // npx, its options, then the address: `npx -y https://statlab.cc/cli/statlab.tgz mcp`.
    const npxLatest = new RegExp(`\\bnpx(?:\\s+-\\S+)*\\s+${CLI_LATEST.replace(/[.]/g, '\\.')}`)
    const unversioned = sources.flatMap(({ path, text }) =>
      text
        .split('\n')
        .filter((line) => npxLatest.test(line))
        .map((line) => `${relative(root, join(root, path))}: ${line.trim()}`),
    )
    expect(npxLatest.test(`npx -y ${CLI_LATEST} mcp`)).toBe(true)
    expect(npxLatest.test(`npx --yes ${CLI_LATEST}`)).toBe(true)
    expect(npxLatest.test(`npx -y ${CLI_TARBALL} mcp`)).toBe(false)
    expect(unversioned).toEqual([])
    for (const lang of ['en', 'es'] as const) expect(words.cliHelp[lang]).toContain('npx -y {tarball} mcp')
  })

  it('appears in the guide in both languages', () => {
    for (const path of ['src/guide/guide.en.md', 'src/guide/guide.es.md']) {
      expect(sources.find((source) => source.path === path)?.text, path).toContain(`npx -y ${CLI_TARBALL}`)
    }
  })
})
