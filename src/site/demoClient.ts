// The script behind the interactive demos on the Learn pages (src/site/demos.ts). The pages load
// it only when they have a demo; the Vite plugin (scripts/vite/learn.ts) builds it as its own
// chunk. It shows each demo's sliders and redraws the chart, numbers and summary as they move,
// with the same code and seeded data the build used, so nothing jumps when it starts.
import { parseDemo, statsHtml, type Demo, type Values } from './demos.ts'

/** How long the summary waits for a slider to settle, so screen readers announce one sentence. */
const SUMMARY_DELAY = 300

function startDemo(figure: HTMLElement): void {
  if (figure.dataset.started) return
  let demo: Demo
  try {
    demo = parseDemo(figure.dataset.demo ?? '')
  } catch {
    // Keep the chart and summary the build drew.
    return
  }
  const lang = figure.dataset.lang === 'es' ? 'es' : 'en'
  const sliders = demo.sliders(lang)
  const controls = figure.querySelector<HTMLElement>('.demo__controls')
  const chart = figure.querySelector<HTMLElement>('.demo__chart')
  const stats = figure.querySelector<HTMLElement>('.demo__stats')
  const summary = figure.querySelector<HTMLElement>('.demo__summary')
  const inputs = new Map(sliders.map((s) => [s.name, controls?.querySelector<HTMLInputElement>(`input[name="${s.name}"]`)]))
  if (!controls || !chart || !summary || [...inputs.values()].some((input) => !input)) return
  const input = (name: string) => inputs.get(name)!
  let timer: ReturnType<typeof setTimeout> | undefined

  const update = (moved?: string) => {
    const slider = sliders.find((s) => s.name === moved)
    // The bounds of an interval push each other rather than cross.
    if (slider?.atMost && Number(input(slider.name).value) > Number(input(slider.atMost).value)) input(slider.atMost).value = input(slider.name).value
    if (slider?.atLeast && Number(input(slider.name).value) < Number(input(slider.atLeast).value)) input(slider.atLeast).value = input(slider.name).value
    const values: Values = Object.fromEntries(sliders.map((s) => [s.name, Number(input(s.name).value)]))
    for (const s of sliders) {
      const text = s.format(values[s.name])
      input(s.name).setAttribute('aria-valuetext', text)
      const output = controls.querySelector(`output[for="${input(s.name).id}"]`)
      if (output) output.textContent = text
    }
    const view = demo.view(values, lang, figure.id)
    chart.innerHTML = view.svg
    if (stats) stats.innerHTML = statsHtml(view.stats)
    clearTimeout(timer)
    timer = setTimeout(() => {
      summary.textContent = view.summary
    }, SUMMARY_DELAY)
  }

  for (const s of sliders) input(s.name).addEventListener('input', () => update(s.name))
  controls.querySelector('.demo__reset')?.addEventListener('click', () => {
    for (const s of sliders) input(s.name).value = String(s.value)
    update()
  })
  controls.hidden = false
  figure.dataset.started = 'true'
}

/** Starts every demo under `root` that has not started yet. */
export function startDemos(root: ParentNode = document): void {
  for (const figure of root.querySelectorAll<HTMLElement>('figure.demo[data-demo]')) startDemo(figure)
}

startDemos()
