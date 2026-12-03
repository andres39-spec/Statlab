import { useCallback, useState } from 'react'

/**
 * The user's name, to sign the results and notes they add and the projects they save,
 * so coworkers sharing a file can tell who did what. Kept in this browser only; it goes
 * into a project file only when the user saves one.
 */
export const AUTHOR_STORAGE_KEY = 'statlab.author'
export const MAX_AUTHOR = 80

export function readAuthor(): string {
  try {
    return (localStorage.getItem(AUTHOR_STORAGE_KEY) ?? '').slice(0, MAX_AUTHOR)
  } catch {
    return ''
  }
}

function saveAuthor(name: string) {
  try {
    if (name) localStorage.setItem(AUTHOR_STORAGE_KEY, name)
    else localStorage.removeItem(AUTHOR_STORAGE_KEY)
  } catch {
    // Storage blocked: the name lasts until the page closes.
  }
}

export function useAuthor(initial?: string) {
  const [author, setAuthorState] = useState(() => initial ?? readAuthor())
  const setAuthor = useCallback((name: string) => {
    const clean = name.trim().slice(0, MAX_AUTHOR)
    setAuthorState(clean)
    saveAuthor(clean)
  }, [])
  return [author, setAuthor] as const
}
