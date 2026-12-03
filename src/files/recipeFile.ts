// Telling a recipe, or a whole project an AI assistant wrote as one, from a project file when
// File › Open or a drop brings one in. A light look only: Run recipe reads it properly.

const RECIPE = 'statlab-recipe'

/** Whether a file's text is a recipe rather than a project file or data. */
export function looksLikeRecipeText(text: string): boolean {
  let value: unknown
  try {
    value = JSON.parse(text)
  } catch {
    // An assistant's answer saved as a file: the recipe is in it somewhere.
    return /"format"\s*:\s*"statlab-recipe"/.test(text)
  }
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return false
  const format = (value as { format?: unknown }).format
  if (format === RECIPE) return true
  return format === undefined && ('steps' in value || 'data' in value)
}
