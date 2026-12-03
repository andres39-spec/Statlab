import { describe, expect, it } from 'vitest'
import { learnLink } from './learnLinks'
import { allLeaves } from './menus'

describe('links from the app to the Learn articles', () => {
  it('lead to the article about the tool, in the interface language', () => {
    expect(learnLink('stat.basic.descriptive', 'en')).toEqual({ path: '/learn/descriptive-statistics/', title: expect.any(String) })
    expect(learnLink('stat.basic.descriptive', 'es')?.path).toMatch(/^\/es\/aprende\/[a-z0-9-]+\/$/)
  })

  it('exist for every tool in the menus', () => {
    const tools = [...allLeaves()].map(([id]) => id).filter((id) => !id.startsWith('help.'))
    expect(tools.filter((id) => !learnLink(id, 'en') || !learnLink(id, 'es'))).toEqual([])
  })
})
