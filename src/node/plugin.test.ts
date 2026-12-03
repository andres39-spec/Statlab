// @vitest-environment node
// The Claude Code plugin (plugins/statlab) and the marketplace that lists it (.claude-plugin/ at the
// repository's root): users add the repository as a marketplace and install the plugin, which starts
// `statlab mcp` with npx from this version's address.
import { existsSync, readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { CLI_TARBALL, CLI_VERSION } from './cliVersion'

const root = decodeURIComponent(new URL('../../', import.meta.url).pathname)
const json = (path: string) => JSON.parse(readFileSync(join(root, path), 'utf8')) as Record<string, unknown>
const text = (path: string) => readFileSync(join(root, path), 'utf8')

const marketplace = json('.claude-plugin/marketplace.json') as { name: string; owner: { name: string }; plugins: { name: string; source: string }[] }
const PLUGIN = 'plugins/statlab'
const manifest = json(`${PLUGIN}/.claude-plugin/plugin.json`)
const INSTALL = ['claude plugin marketplace add andres39-spec/Statlab', 'claude plugin install statlab@statlab']

describe('the Claude Code plugin', () => {
  it('is listed by the repository’s marketplace, as statlab@statlab', () => {
    expect(marketplace.name).toBe('statlab')
    expect(marketplace.owner.name).toBe('StatLab SPC')
    expect(marketplace.plugins).toEqual([expect.objectContaining({ name: 'statlab', source: `./${PLUGIN}` })])
    expect(manifest.name).toBe('statlab')
  })

  it('has the command line’s version, so a new one reaches users when they update the plugin', () => {
    // Users keep their copy of a plugin until its version changes, and the plugin changes when the
    // command line's address does; the marketplace names no version of its own.
    expect(manifest.version).toBe(CLI_VERSION)
    expect(marketplace.plugins[0]).not.toHaveProperty('version')
  })

  it('has the app’s icon and names the hosts it reaches', () => {
    expect(readFileSync(join(root, PLUGIN, '.claude-plugin/icon.png')).equals(readFileSync(join(root, 'public/icon-512.png')))).toBe(true)
    // npx fetches the command line from statlab.cc and Pyodide from npm; the engine fetches NumPy and SciPy from jsDelivr.
    expect(manifest.network).toEqual({ hosts: ['statlab.cc', 'registry.npmjs.org', 'cdn.jsdelivr.net'] })
  })

  it('starts statlab mcp from this version’s address', () => {
    expect(json(`${PLUGIN}/.mcp.json`)).toEqual({ mcpServers: { statlab: { command: 'npx', args: ['-y', CLI_TARBALL, 'mcp'] } } })
  })

  it('tells people how to install it, here and in the guide', () => {
    expect(existsSync(join(root, PLUGIN, 'README.md'))).toBe(true)
    for (const path of [`${PLUGIN}/README.md`, 'src/guide/guide.en.md', 'src/guide/guide.es.md']) {
      for (const command of INSTALL) expect(text(path), path).toContain(command)
    }
  })

  it('keeps trademarks out', () => {
    for (const path of [`${PLUGIN}/README.md`, `${PLUGIN}/.claude-plugin/plugin.json`, '.claude-plugin/marketplace.json']) {
      expect(text(path), path).not.toMatch(/minitab|red x|shainin|isoplot|sixpack/i)
    }
  })
})
