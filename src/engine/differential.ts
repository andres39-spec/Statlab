// The differential check of R0 to R11 (see "Validation plan" in CLAUDE.md): a command's Rust result
// must agree with its Python result to 12 significant digits, field by field: the app runs the
// Rust, and Show code, the command line and the examples the Python until R7. The
// *.differential.test.ts files run both.

/** A place where the two results disagree: its path in the result, and each engine's value there. */
export interface Difference {
  path: string
  python: unknown
  rust: unknown
}

/** Numbers agree when they differ by at most this share of the larger, 10^-digits. */
export const agree = (a: number, b: number, digits = 12) =>
  a === b || (Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) <= 10 ** -digits * Math.max(Math.abs(a), Math.abs(b)))

/**
 * Symmetric datasets, whose skewness (and, for some, kurtosis) cancel to about 0: there the two
 * results agree only to within a few ulps of the terms they cancel, not to 12 significant digits of
 * what is left (see `shapeAgree`).
 */
export const SYMMETRIC: number[][] = [
  [0.0015, 0.0025, 0.0035, 0.0045, 0.0055, 0.0065],
  [1, 2, 3, 4, 5],
  [-3, -1, 0, 1, 3],
  Array.from({ length: 41 }, (_, i) => Math.round((24.9 + i * 0.005) * 1000) / 1000),
  [7.1, 7.3, 7.3, 7.5, 7.5, 7.5, 7.7, 7.7, 7.9],
]

/**
 * Skewness and kurtosis agree within 1e-12 of 0 rather than to 12 significant digits. They are means
 * of standardized cubes and fourth powers, z³ and z⁴, terms of order 1 that cancel on symmetric data
 * to about 1e-16; WebAssembly's `powf` (the libm crate's) and Pyodide's `pow` can differ in the last
 * bit of each term, which leaves the two results a few ulps of the terms apart, as large a share of
 * what is left as you like. 1e-12 is 10,000 ulps of a term: the error of 10,000 values whose cubes
 * each round the other way, far beyond what any sample here gives, and far below the 2 decimals the
 * app shows.
 */
export const shapeAgree = (found: Difference[]) =>
  found.filter(({ path, python, rust }) => !(/\.(Skewness|Kurtosis)$/.test(path) && typeof python === 'number' && typeof rust === 'number' && Math.abs(python - rust) <= 1e-12))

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
