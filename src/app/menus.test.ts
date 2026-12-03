import { describe, expect, it } from 'vitest'
import { LANGS } from '../i18n/i18n'
import { COMMANDS, MENUS, PHASES, type MenuEntry, type MenuNode } from './menus'

/** Every menu node with its dotted id, depth first. */
function* walk(entries: readonly MenuEntry[], prefix = ''): Generator<[string, MenuNode]> {
  for (const entry of entries) {
    if (entry.kind === 'separator') continue
    const id = prefix ? `${prefix}.${entry.id}` : entry.id
    yield [id, entry]
    if (entry.kind === 'submenu') yield* walk(entry.children, id)
  }
}

const allNodes = [...walk(MENUS)]

function* allMenus(entries: readonly MenuEntry[], name = 'menu bar'): Generator<[string, readonly MenuEntry[]]> {
  yield [name, entries]
  for (const [id, node] of walk(entries)) {
    if (node.kind === 'submenu') yield [id, node.children]
  }
}

describe('menu data', () => {
  it('has File, Data, Calc, Stat, Graph and Help in the menu bar', () => {
    expect(MENUS.map((menu) => menu.id)).toEqual(['file', 'data', 'calc', 'stat', 'graph', 'help'])
  })

  it('labels every entry in every language', () => {
    for (const [id, node] of allNodes) {
      for (const lang of LANGS) {
        expect(node.label[lang].trim(), `${id} (${lang})`).not.toBe('')
        expect(node.label[lang], `${id} (${lang}) has stray spaces`).toBe(node.label[lang].trim())
      }
    }
  })

  it('uses unique kebab-case ids, so dotted ids identify each tool', () => {
    const ids = allNodes.map(([id]) => id)
    expect(new Set(ids).size).toBe(ids.length)
    for (const [id, node] of allNodes) {
      expect(node.id, id).toMatch(/^[a-z0-9]+(-[a-z0-9]+)*$/)
    }
  })

  it('gives every entry either a phase from the roadmap or a working command', () => {
    const working: string[] = []
    for (const [id, node] of allNodes) {
      if (node.kind !== 'leaf') continue
      if (node.phase === undefined) working.push(id)
      else expect(PHASES, id).toContain(node.phase)
      if (node.shortcut) expect(node.phase, `${id} has a shortcut but is not built`).toBeUndefined()
    }
    expect(working.sort()).toEqual([...COMMANDS].sort())
  })

  it('gives each shortcut to one command', () => {
    const keys = allNodes.flatMap(([, n]) => (n.kind === 'leaf' && n.shortcut ? [`${n.shortcut.shift}-${n.shortcut.key}`] : []))
    expect(new Set(keys).size).toBe(keys.length)
  })

  it('gives every submenu items, with separators only between items', () => {
    for (const [name, entries] of allMenus(MENUS)) {
      expect(entries.length, name).toBeGreaterThan(0)
      expect(entries[0].kind, `${name} starts with a separator`).not.toBe('separator')
      expect(entries[entries.length - 1].kind, `${name} ends with a separator`).not.toBe('separator')
      entries.forEach((entry, i) => {
        if (entry.kind === 'separator') {
          expect(entries[i - 1].kind, `${name} has two separators in a row`).not.toBe('separator')
        }
      })
    }
  })

  it('keeps menus to at most three levels so they fit on screen', () => {
    for (const [id] of allNodes) {
      expect(id.split('.').length, id).toBeLessThanOrEqual(4)
    }
  })

  it('keeps trademarked names out of labels', () => {
    // See "Naming and legal" in CLAUDE.md.
    const banned = /minitab|sixpack|red ?x|green ?y|shainin|isoplot|positrol|rolling top 5|gemba ?kaizen|blitz qfd|global 8d|\bcart\b|treenet|\bmars\b|random forests/i
    for (const [id, node] of allNodes) {
      for (const lang of LANGS) {
        expect(node.label[lang], `${id} (${lang})`).not.toMatch(banned)
      }
    }
  })
})
