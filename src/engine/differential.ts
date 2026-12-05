// The differential check of R0 to R11 (see "Validation plan" in CLAUDE.md): a command's Rust result
// must agree with its Python result to 12 significant digits, field by field, before the command
// switches to Rust (src/analyses/rustCommands.ts). The *.differential.test.ts files run both.

/** A place where the two results disagree: its path in the result, and each engine's value there. */
export interface Difference {
  path: string
  python: unknown
  rust: unknown
}

/** Numbers agree when they differ by at most this share of the larger, 10^-digits. */
export const agree = (a: number, b: number, digits = 12) =>
  a === b || (Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) <= 10 ** -digits * Math.max(Math.abs(a), Math.abs(b)))

const isObject = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

/**
 * Every place where `rust` differs from `python`: numbers that do not agree to `digits`
 * significant digits, and anything else that is not the same (types, text, nulls, list lengths,
 * object keys, in any order).
 */
export function differences(python: unknown, rust: unknown, digits = 12, path = 'result'): Difference[] {
  if (typeof python === 'number' && typeof rust === 'number') return agree(python, rust, digits) ? [] : [{ path, python, rust }]
  if (Array.isArray(python) && Array.isArray(rust)) {
    if (python.length !== rust.length) return [{ path: `${path}.length`, python: python.length, rust: rust.length }]
    return python.flatMap((item, i) => differences(item, rust[i], digits, `${path}[${i}]`))
  }
  if (isObject(python) && isObject(rust)) {
    const keys = [...new Set([...Object.keys(python), ...Object.keys(rust)])].sort()
    return keys.flatMap((key) =>
      key in python && key in rust ? differences(python[key], rust[key], digits, `${path}.${key}`) : [{ path: `${path}.${key}`, python: python[key], rust: rust[key] }],
    )
  }
  return python === rust ? [] : [{ path, python, rust }]
}
