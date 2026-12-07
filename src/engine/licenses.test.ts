// @vitest-environment node
// The site serves the Python engine's files, so it serves their licenses too (public/licenses/).
// These checks fail when the engine's version changes and the license files are not refreshed.
// The Rust engine's (rust.txt) are checked against Cargo.lock by `cargo test -p xtask`.
import { describe, expect, it } from 'vitest'
import lockText from '../../node_modules/pyodide/pyodide-lock.json?raw'
import pyodide from './pyodide.json'

const files = import.meta.glob<string>(['../../public/licenses/*', '../../LICENSE'], {
  query: '?raw',
  import: 'default',
  eager: true,
})
const read = (path: string) => {
  const text = files[`../../${path}`]
  if (text === undefined) throw new Error(`${path} is missing`)
  return text
}
const DISPLAY: Record<string, string> = { numpy: 'NumPy', scipy: 'SciPy' }
const lock = JSON.parse(lockText) as {
  info: { python: string; platform: string }
  packages: Record<string, { version: string }>
}

describe('open-source licenses', () => {
  it('name the versions of Python the command line uses', () => {
    expect(read('public/licenses/pyodide.txt')).toContain(`Pyodide ${pyodide.version}`)
    expect(read('public/licenses/pyodide.txt')).toContain('Mozilla Public License Version 2.0')
    expect(read('public/licenses/python.txt')).toContain(`Python ${lock.info.python}`)
    expect(read('public/licenses/python.txt')).toContain('PYTHON SOFTWARE FOUNDATION LICENSE VERSION 2')
    const emscripten = lock.info.platform.replace(/^emscripten_/, '').replaceAll('_', '.')
    expect(read('public/licenses/emscripten.txt')).toContain(`Emscripten ${emscripten}`)
    for (const name of pyodide.packages) {
      expect(read(`public/licenses/${name}.txt`), name).toContain(`${DISPLAY[name] ?? name} ${lock.packages[name].version}`)
    }
  })

  it('are all linked from the licenses page, with StatLab’s own license', () => {
    const page = read('public/licenses/index.html')
    for (const file of ['third-party.txt', 'rust.txt', 'pyodide.txt', 'python.txt', 'numpy.txt', 'scipy.txt', 'emscripten.txt']) expect(page).toContain(`href="${file}"`)
    const mit = read('LICENSE').trim().replaceAll('"', '&quot;').replaceAll("'", '&#x27;')
    expect(page).toContain(mit)
  })
})
