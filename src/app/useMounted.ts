import { useLayoutEffect, useRef, useState } from 'react'
import type { Mounted } from './shell'

/**
 * A ref for an element in which the Rust shell draws one of its parts: `mount` draws it when the
 * element appears, and it is taken out again when the element goes. It mounts once per element, so
 * `mount` should pass the shell callbacks that read the latest state (through refs).
 */
export function useMounted(mount: (parent: HTMLElement) => Mounted) {
  const [parent, setParent] = useState<HTMLElement | null>(null)
  const latest = useRef(mount)
  useLayoutEffect(() => {
    latest.current = mount
  })
  useLayoutEffect(() => {
    if (!parent) return
    const mounted = latest.current(parent)
    return () => mounted.unmount()
  }, [parent])
  return setParent
}
