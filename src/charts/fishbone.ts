// Cause-and-effect (fishbone) diagrams: the effect in a box at the head, a spine leading to it,
// and the branches slanting into the spine, above and below in turn, each with its causes written
// on short lines that meet the branch.
import { clip, textWidth } from './axes'
import type { Drawing, Shape } from './shapes'

export interface FishboneInput {
  title: string
  label: string
  /** The effect; empty when none was named. */
  effect: string
  /** Shown in the box when there is no effect. */
  placeholder: string
  branches: { label: string; causes: string[] }[]
  /** "+3 more", in the chosen language. */
  more: (count: number) => string
}

const WIDTH = 760
const FONT = 12
/** Causes written on a branch; the rest are counted on one more line (the table lists them all). */
const SHOWN = 12
const ROW = 17
const LABEL_HEIGHT = 22

/** Words wrapped to lines of at most `chars` characters, up to `lines` lines. */
function wrap(text: string, chars: number, lines: number): string[] {
  const out: string[] = []
  let line = ''
  for (const word of text.split(/\s+/).filter(Boolean)) {
    const next = line ? `${line} ${word}` : word
    if (next.length <= chars || !line) line = next
    else {
      out.push(line)
      line = word
    }
  }
  if (line) out.push(line)
  if (out.length > lines) {
    const kept = out.slice(0, lines)
    kept[lines - 1] = `${kept[lines - 1].slice(0, chars - 1)}…`
    return kept
  }
  return out.map((text) => (text.length > chars ? `${text.slice(0, chars - 1)}…` : text))
}

export function fishboneDrawing(input: FishboneInput): Drawing {
  const small = FONT * 0.92
  const shapes: Shape[] = [{ kind: 'text', part: 'title', x: WIDTH / 2, y: FONT * 1.3, text: clip(input.title, WIDTH - 8, FONT), color: 'text', anchor: 'middle', bold: true }]
  const top = Math.round(FONT * 2.4)
  const rows = (causes: string[]) => Math.min(SHOWN, causes.length) + (causes.length > SHOWN ? 1 : 0)
  const above = input.branches.filter((_, k) => k % 2 === 0)
  const below = input.branches.filter((_, k) => k % 2 === 1)
  const heightOf = (side: typeof above) => Math.max(70, 30 + Math.max(0, ...side.map((branch) => rows(branch.causes))) * ROW)
  const upper = heightOf(above)
  const lower = below.length ? heightOf(below) : 40
  const spineY = top + LABEL_HEIGHT + 4 + upper
  const height = Math.round(spineY + lower + (below.length ? LABEL_HEIGHT + 14 : 10))

  // The effect at the head.
  const lines = wrap(input.effect || input.placeholder, 22, 5)
  const boxW = Math.min(180, Math.max(90, ...lines.map((line) => textWidth(line, FONT) + 18)))
  const boxH = lines.length * (FONT + 4) + 14
  const boxX = WIDTH - 8 - boxW
  shapes.push({ kind: 'rect', part: 'effect', x: boxX, y: spineY - boxH / 2, w: boxW, h: boxH, fill: 'boxFill', color: 'box', width: 1.4 })
  lines.forEach((line, k) => {
    const y = spineY - ((lines.length - 1) * (FONT + 4)) / 2 + k * (FONT + 4) + FONT * 0.35
    shapes.push({ kind: 'text', part: 'effect-text', x: boxX + boxW / 2, y, text: line, color: input.effect ? 'text' : 'muted', anchor: 'middle', bold: Boolean(input.effect) })
  })

  // The spine, with an arrowhead at the effect.
  const spineStart = 14
  const spineEnd = boxX - 2
  shapes.push(
    { kind: 'line', part: 'spine', x1: spineStart, y1: spineY, x2: spineEnd - 8, y2: spineY, color: 'text', width: 2 },
    {
      kind: 'polygon',
      part: 'arrow',
      points: [
        [spineEnd, spineY],
        [spineEnd - 10, spineY - 5],
        [spineEnd - 10, spineY + 5],
      ],
      fill: 'text',
      color: 'text',
      width: 1,
    },
  )

  // The branches: column c holds one branch above the spine and one below.
  const columns = Math.max(1, above.length)
  const colW = (spineEnd - 16 - spineStart) / columns
  input.branches.forEach((branch, k) => {
    const up = k % 2 === 0
    const length = up ? upper : lower
    const slant = Math.min(length * 0.45, colW * 0.4)
    const baseX = spineStart + (Math.floor(k / 2) + 1) * colW
    const endX = baseX - slant
    const endY = up ? spineY - length : spineY + length
    const xAt = (y: number) => baseX - (slant * Math.abs(y - spineY)) / length
    shapes.push({ kind: 'line', part: 'branch', x1: endX, y1: endY, x2: baseX, y2: spineY, color: 'box', width: 1.6 })

    // The branch's name in a box at its far end.
    const name = clip(branch.label, colW - 20, FONT)
    const nameW = Math.min(colW - 8, textWidth(name, FONT) + 16)
    const nameY = up ? endY - LABEL_HEIGHT - 2 : endY + 2
    shapes.push(
      { kind: 'rect', part: 'branch-box', x: endX - nameW / 2, y: nameY, w: nameW, h: LABEL_HEIGHT, fill: 'paper', color: 'box', width: 1, tip: branch.causes.length > SHOWN ? branch.causes.join('; ') : undefined },
      { kind: 'text', part: 'branch-name', x: endX, y: nameY + LABEL_HEIGHT / 2 + FONT * 0.35, text: name, color: 'text', anchor: 'middle', bold: true },
    )

    // Its causes, from the far end toward the spine.
    const shown = branch.causes.slice(0, SHOWN).map((cause) => ({ text: cause, tip: cause, part: 'cause' }))
    if (branch.causes.length > SHOWN) shown.push({ text: input.more(branch.causes.length - SHOWN), tip: branch.causes.slice(SHOWN).join('; '), part: 'cause-more' })
    shown.forEach((cause, j) => {
      const y = up ? endY + 18 + j * ROW : spineY + 22 + j * ROW
      const x = xAt(y)
      const text = clip(cause.text, colW - 26, small)
      const w = textWidth(text, small) + 8
      shapes.push(
        { kind: 'line', part: 'cause-line', x1: x - w, y1: y, x2: x, y2: y, color: 'axis', width: 1 },
        { kind: 'text', part: cause.part, x: x - 4, y: y - 3, text, color: cause.part === 'cause' ? 'text' : 'muted', anchor: 'end', size: small, tip: cause.tip },
      )
    })
  })
  return { width: WIDTH, height, label: input.label, fontSize: FONT, shapes }
}
