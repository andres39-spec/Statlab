import type { PyodideAPI } from 'pyodide'
import type { PythonOutcome, PythonScript } from './protocol'

/**
 * Turns the script's `result` into JSON: NumPy arrays and numbers become lists and plain
 * numbers, and nan or infinite values become null, which the app shows as a missing value (*).
 */
const RESULT_AS_JSON = `
import json as _json
import math as _math


def _plain(value):
    if hasattr(value, "tolist"):
        value = value.tolist()
    if isinstance(value, float):
        return value if _math.isfinite(value) else None
    if isinstance(value, dict):
        return {str(key): _plain(item) for key, item in value.items()}
    if isinstance(value, (list, tuple)):
        return [_plain(item) for item in value]
    return value


_json.dumps(_plain(result), allow_nan=False)
`

/**
 * Run a script in its own namespace, after loading the packages it needs, and return its
 * `result`. The worker and the reference tests (in Node) both run analyses through this.
 */
export async function runScript(pyodide: PyodideAPI, script: PythonScript): Promise<PythonOutcome> {
  if (script.packages.length > 0) await pyodide.loadPackage([...script.packages], { messageCallback: () => {} })
  let stdout = ''
  pyodide.setStdout({ batched: (line) => (stdout += `${line}\n`) })
  const namespace = pyodide.globals.get('dict')()
  try {
    await pyodide.runPythonAsync(script.code, { globals: namespace })
    const json: string = await pyodide.runPythonAsync(RESULT_AS_JSON, { globals: namespace })
    return { value: JSON.parse(json), stdout }
  } finally {
    namespace.destroy()
  }
}

/** A Python error's last line ("ValueError: ..."), which says what went wrong. */
export function pythonErrorMessage(error: unknown): string {
  const text = error instanceof Error ? error.message : String(error)
  const lines = text.trim().split('\n')
  return lines[lines.length - 1] || text
}
