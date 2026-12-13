import { readFileSync } from 'node:fs'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { startDemos as startDemosV1 } from './demoClient'
import { renderDemo } from './demos'

// The same tests hold the Rust client (crates/statlab-web/src/learn.rs, built by `cargo xtask
// wasm` into src/site/rust/) to v1's.
let startDemosRust: (root?: ParentNode) => void = () => {}
beforeAll(async () => {
  const { initSync, startDemos } = await import('./rust/statlab_learn')
  initSync({ module: readFileSync('src/site/rust/statlab_learn_bg.wasm') })
  startDemosRust = (root) => startDemos(root)
})

/** Puts the server's markup for a demo on the page, as an article would. */
function page(spec: object, lang: 'en' | 'es' = 'en'): HTMLElement {
  document.body.innerHTML = renderDemo(JSON.stringify(spec), lang, 'demo-1').html
  return document.getElementById('demo-1')!
}

function move(figure: HTMLElement, name: string, value: string) {
  const input = figure.querySelector<HTMLInputElement>(`input[name="${name}"]`)!
  input.value = value
  input.dispatchEvent(new Event('input', { bubbles: true }))
  return input
}

describe.each([
  ['v1', (root?: ParentNode) => startDemosV1(root)],
  ['Rust', (root?: ParentNode) => startDemosRust(root)],
])('startDemos (%s)', (_, startDemos) => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    vi.useRealTimers()
    document.body.innerHTML = ''
  })

  it('shows the controls and leaves the server-drawn chart as it is', () => {
    const figure = page({ type: 'control-shift', title: 'Shift' })
    const before = figure.querySelector('.demo__chart')!.innerHTML
    expect(figure.querySelector('.demo__controls')!.hasAttribute('hidden')).toBe(true)
    startDemos(document)
    expect(figure.querySelector('.demo__controls')!.hasAttribute('hidden')).toBe(false)
    expect(figure.querySelector('.demo__chart')!.innerHTML).toBe(before)
    // Starting twice does nothing more.
    startDemos(document)
    expect(figure.querySelectorAll('.demo__controls').length).toBe(1)
  })

  it('redraws the chart and updates the value, the numbers and then the summary when a slider moves', () => {
    const figure = page({ type: 'control-shift', title: 'Shift' })
    startDemos(document)
    const chart = figure.querySelector('.demo__chart')!
    const summary = figure.querySelector('.demo__summary')!
    const before = chart.innerHTML
    const input = move(figure, 'shift', '2')
    expect(chart.innerHTML).not.toBe(before)
    expect(chart.querySelector('svg')!.getAttribute('aria-describedby')).toBe('demo-1-summary')
    expect(chart.querySelectorAll('.c-flag').length).toBeGreaterThan(0)
    expect(input.getAttribute('aria-valuetext')).toBe('+2.0σ')
    expect(figure.querySelector('output[for="demo-1-shift"]')!.textContent).toBe('+2.0σ')
    // The live summary waits for the slider to settle, so a screen reader hears one sentence.
    expect(summary.textContent).toContain('No test fires')
    vi.advanceTimersByTime(1000)
    expect(summary.textContent).toContain('Test 1 (a point beyond a control limit) fires on')
  })

  it('matches the server exactly when the sliders are back at their starting values', () => {
    const figure = page({ type: 'capability', title: 'Cpk', lsl: 9, usl: 11 }, 'es')
    const chart = figure.querySelector('.demo__chart')!.innerHTML
    const stats = figure.querySelector('.demo__stats')!.innerHTML
    const summary = figure.querySelector('.demo__summary')!.textContent
    startDemos(document)
    move(figure, 'mean', '10.5')
    vi.advanceTimersByTime(1000)
    expect(figure.querySelector('.demo__summary')!.textContent).toContain('Cpk es menor que Cp')
    figure.querySelector<HTMLButtonElement>('.demo__reset')!.click()
    vi.advanceTimersByTime(1000)
    expect(figure.querySelector('.demo__chart')!.innerHTML).toBe(chart)
    expect(figure.querySelector('.demo__stats')!.innerHTML).toBe(stats)
    expect(figure.querySelector('.demo__summary')!.textContent).toBe(summary)
    expect(figure.querySelector<HTMLInputElement>('input[name="mean"]')!.value).toBe('10')
  })

  it('keeps the lower bound at or below the upper bound', () => {
    const figure = page({ type: 'normal-area', title: 'Area' })
    startDemos(document)
    move(figure, 'lower', '2')
    expect(figure.querySelector<HTMLInputElement>('input[name="upper"]')!.value).toBe('2')
    move(figure, 'upper', '-3')
    expect(figure.querySelector<HTMLInputElement>('input[name="lower"]')!.value).toBe('-3')
    vi.advanceTimersByTime(1000)
    expect(figure.querySelector('.demo__summary')!.textContent).toContain('P(−3.00 ≤ X ≤ −3.00) = 0.0000')
  })

  it('leaves a demo it cannot read as the server drew it', () => {
    const figure = page({ type: 'normal-area', title: 'Area' })
    figure.dataset.demo = '{"type": "nope"}'
    startDemos(document)
    expect(figure.querySelector('.demo__controls')!.hasAttribute('hidden')).toBe(true)
  })
})
