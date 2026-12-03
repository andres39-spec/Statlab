import { describe, expect, it } from 'vitest'
import { looksLikeRecipeText } from './recipeFile'

describe('looksLikeRecipeText', () => {
  it('knows a recipe, with or without its format, and an answer with one inside', () => {
    expect(looksLikeRecipeText('{"format":"statlab-recipe","version":2,"steps":[]}')).toBe(true)
    expect(looksLikeRecipeText('{"steps":[{"note":"Hi"}]}')).toBe(true)
    expect(looksLikeRecipeText('{"data":{"columns":[]}}')).toBe(true)
    expect(looksLikeRecipeText('Here it is:\n```json\n{ "format": "statlab-recipe", "version": 2 }\n```')).toBe(true)
  })

  it('leaves project files, other JSON and data alone', () => {
    expect(looksLikeRecipeText('{"format":"statlab-project","version":2,"worksheet":{}}')).toBe(false)
    expect(looksLikeRecipeText('{"format":"something-else","steps":[]}')).toBe(false)
    expect(looksLikeRecipeText('[1, 2, 3]')).toBe(false)
    expect(looksLikeRecipeText('Diameter\n25.01\n24.99\n')).toBe(false)
    expect(looksLikeRecipeText('')).toBe(false)
  })
})
