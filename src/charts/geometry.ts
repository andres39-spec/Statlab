// Small geometry helpers for charts.

export interface Box {
  left: number
  right: number
  top: number
  bottom: number
}

type Point = [number, number]

/** The part of the segment from a to b inside the box (Liang-Barsky), or null if none is. */
export function clipLine(a: Point, b: Point, box: Box): [Point, Point] | null {
  const dx = b[0] - a[0]
  const dy = b[1] - a[1]
  let t0 = 0
  let t1 = 1
  const edges: [number, number][] = [
    [-dx, a[0] - box.left],
    [dx, box.right - a[0]],
    [-dy, a[1] - box.top],
    [dy, box.bottom - a[1]],
  ]
  for (const [p, q] of edges) {
    if (p === 0) {
      if (q < 0) return null
      continue
    }
    const t = q / p
    if (p < 0) t0 = Math.max(t0, t)
    else t1 = Math.min(t1, t)
    if (t0 > t1) return null
  }
  // An end inside the box stays exactly where it was: a + 1·(b − a) need not be b, and the next
  // segment must start where this one ends for clipPath to join them.
  return [t0 === 0 ? [a[0], a[1]] : [a[0] + t0 * dx, a[1] + t0 * dy], t1 === 1 ? [b[0], b[1]] : [a[0] + t1 * dx, a[1] + t1 * dy]]
}

/** The parts of a line through the points that lie inside the box, each as its own line. */
export function clipPath(points: readonly Point[], box: Box): Point[][] {
  const parts: Point[][] = []
  let current: Point[] = []
  for (let i = 1; i < points.length; i++) {
    const segment = clipLine(points[i - 1], points[i], box)
    if (!segment) {
      if (current.length > 1) parts.push(current)
      current = []
      continue
    }
    const [a, b] = segment
    const last = current.at(-1)
    if (!last || last[0] !== a[0] || last[1] !== a[1]) {
      if (current.length > 1) parts.push(current)
      current = [a]
    }
    current.push(b)
  }
  if (current.length > 1) parts.push(current)
  return parts
}
