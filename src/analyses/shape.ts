// The shape of an analysis's settings. Each Stat and Graph command describes its settings with
// these pieces, which (1) write the settings as plain JSON with every column by name, so a result
// can run again on the worksheet as it is now and a recipe can name its columns, (2) read such
// JSON back, field by field, since a project file or a recipe may come from anyone: a value that
// is not of the shape never reaches the Python a script builder writes, and (3) describe
// themselves, for the recipe documentation and the file for AI assistants. Reading can report
// where a value is wrong, so a recipe gets a useful message rather than a bare refusal.

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }

/** What `read` gives back for anything that is not of the shape. */
export const BAD: unique symbol = Symbol('bad')

/** Something wrong in a value, at a path such as "subgroup.value" or "tests[1]" ("" for the whole value). */
export interface Problem {
  path: string
  /** A field the shape needs is not there, a field it does not know is, or a value is not what it takes. */
  kind: 'missing' | 'unknown' | 'expected'
  /** What the shape takes at the path (not given for an unknown field). */
  expected?: string
}

export type Report = (problem: Problem) => void

export interface Shape<T> {
  /** The settings as JSON, with `name` giving each column's name. */
  write: (value: T, name: (index: number) => string) => Json
  /**
   * JSON back into settings, with `find` giving the position of each named column; BAD if it is not
   * of this shape, after telling `report` (if given) what is wrong and where.
   */
  read: (value: unknown, find: (name: string) => number, report?: Report, path?: string) => T | typeof BAD
  /** What the JSON looks like, as a type: "number from 1 to 8", "[column name, …]". Objects spread over lines unless `inline`. */
  doc: (inline?: boolean) => string
}

/** An object shape, whose fields can be documented one by one. */
export interface ObjShape<T> extends Shape<T> {
  fields: { readonly [K in keyof T]-?: Shape<T[K]> }
}

/** A shape of one value that is either right or not. */
function leaf<T>(doc: string, test: (value: unknown) => boolean, convert: (value: unknown) => T = (value) => value as T): Shape<T> {
  return {
    write: (value) => value as Json,
    read: (value, _find, report, path = '') => {
      if (test(value)) return convert(value)
      report?.({ path, kind: 'expected', expected: doc })
      return BAD
    },
    doc: () => doc,
  }
}

export const bool: Shape<boolean> = leaf('true | false', (value) => typeof value === 'boolean')

const trim = (value: number) => String(Number(value.toPrecision(12)))

function range(noun: string, min: number, max: number): string {
  if (min > -Infinity && max < Infinity) return `${noun} from ${trim(min)} to ${trim(max)}`
  if (min > -Infinity) return `${noun} ≥ ${trim(min)}`
  if (max < Infinity) return `${noun} ≤ ${trim(max)}`
  return noun
}

/** A finite number, optionally a whole one, between `min` and `max`. */
export function num({ min = -Infinity, max = Infinity, integer = false }: { min?: number; max?: number; integer?: boolean } = {}): Shape<number> {
  return leaf(
    range(integer ? 'whole number' : 'number', min, max),
    (value) => typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max && (!integer || Number.isInteger(value)),
  )
}

/** A percentage written as such (95) for a setting the script builder takes as a fraction (0.95). */
export function percent({ min = 0, max = 100 }: { min?: number; max?: number } = {}): Shape<number> {
  const shape = leaf(
    range('percent', min, max),
    (value) => typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max,
    (value) => (value as number) / 100,
  )
  return { ...shape, write: (value) => Number((value * 100).toPrecision(12)) }
}

export function text(max = 1000): Shape<string> {
  return leaf('text', (value) => typeof value === 'string' && value.length <= max)
}

/** One of a list of words. */
export function choice<const T extends string | number>(values: readonly T[]): Shape<T> {
  return leaf(values.map((value) => JSON.stringify(value)).join(' | '), (value) => values.includes(value as T))
}

/** One fixed value, such as the kind of a chart that a command always draws. */
export const literal = <const T extends string>(value: T): Shape<T> => choice([value])

export function nullable<T>(shape: Shape<T>): Shape<T | null> {
  return {
    write: (value, name) => (value === null ? null : shape.write(value, name)),
    read: (value, find, report, path) => (value === null ? null : shape.read(value, find, report, path)),
    doc: () => `${shape.doc(true)} | null`,
  }
}

/** Lists this long or longer count as having no limit, in the documentation. */
const MANY = 1000

export function list<T>(item: Shape<T>, { min = 0, max = MANY }: { min?: number; max?: number } = {}): Shape<T[]> {
  const bounded = max < MANY
  const count = min > 0 && bounded ? ` (${min} to ${max})` : min > 0 ? ` (${min} or more)` : bounded ? ` (up to ${max})` : ''
  const doc = `[${item.doc(true)}, …]${count}`
  return {
    write: (value, name) => value.map((element) => item.write(element, name)),
    read: (value, find, report, path = '') => {
      if (!Array.isArray(value) || value.length < min || value.length > max) {
        report?.({ path, kind: 'expected', expected: doc })
        return BAD
      }
      const out: T[] = []
      let bad = false
      value.forEach((element, index) => {
        const read = item.read(element, find, report, `${path}[${index}]`)
        if (read === BAD) bad = true
        else out.push(read)
      })
      return bad ? BAD : out
    },
    doc: () => doc,
  }
}

const join = (path: string, key: string) => (path ? `${path}.${key}` : key)

/** An object with exactly these fields; a missing or unknown field makes it BAD. */
export function obj<T extends object>(fields: { [K in keyof T]-?: Shape<T[K]> }): ObjShape<T> {
  const keys = Object.keys(fields) as (keyof T & string)[]
  const doc = (inline = false) => {
    const lines = keys.map((key) => `${JSON.stringify(key)}: ${fields[key].doc(true)}`)
    return inline ? `{ ${lines.join(', ')} }` : `{\n${lines.map((line) => `  ${line}`).join(',\n')}\n}`
  }
  return {
    fields,
    write: (value, name) => Object.fromEntries(keys.map((key) => [key, fields[key].write(value[key], name)])),
    read: (value, find, report, path = '') => {
      if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        report?.({ path, kind: 'expected', expected: doc(path !== '') })
        return BAD
      }
      const record = value as Record<string, unknown>
      let bad = false
      for (const key of Object.keys(record)) {
        if (!Object.hasOwn(fields, key)) {
          report?.({ path: join(path, key), kind: 'unknown' })
          bad = true
        }
      }
      const out: Partial<T> = {}
      for (const key of keys) {
        if (!Object.hasOwn(record, key)) {
          report?.({ path: join(path, key), kind: 'missing', expected: fields[key].doc(true) })
          bad = true
          continue
        }
        const read = fields[key].read(record[key], find, report, join(path, key))
        if (read === BAD) bad = true
        else out[key] = read
      }
      return bad ? BAD : (out as T)
    },
    doc,
  }
}

/** One of several object shapes, told apart by the word in their `key` field. */
export function tagged<T extends Record<K, string>, K extends string = 'kind'>(key: K, variants: { [V in T[K]]: Shape<Extract<T, Record<K, V>>> }): Shape<T> {
  const table = variants as unknown as Record<string, Shape<T>>
  const doc = () =>
    Object.values(table)
      .map((variant) => variant.doc(true))
      .join(' | ')
  return {
    write: (value, name) => table[value[key]].write(value, name),
    read: (value, find, report, path = '') => {
      const tag = typeof value === 'object' && value !== null ? (value as Record<string, unknown>)[key] : undefined
      if (typeof tag === 'string' && Object.hasOwn(table, tag)) return table[tag].read(value, find, report, path)
      report?.({ path, kind: 'expected', expected: doc() })
      return BAD
    },
    doc,
  }
}

/** A worksheet column, by position in the settings and by name in JSON. */
export const column: Shape<number> = {
  write: (index, name) => name(index),
  read: (value, find, report, path = '') => {
    if (typeof value === 'string' && value.length > 0 && value.length <= 200) return find(value)
    report?.({ path, kind: 'expected', expected: 'column name' })
    return BAD
  },
  doc: () => 'column name',
}

/** A column that may be left out: -1 in the settings, null in JSON. */
export const optionalColumn: Shape<number> = {
  write: (index, name) => (index < 0 ? null : name(index)),
  read: (value, find, report, path = '') => {
    if (value === null) return -1
    if (typeof value === 'string' && value.length > 0 && value.length <= 200) return find(value)
    report?.({ path, kind: 'expected', expected: 'column name | null' })
    return BAD
  },
  doc: () => 'column name | null',
}

/** One or more columns, at most `max`. */
export const columns = (min = 1, max = MANY): Shape<number[]> => list(column, { min, max })
