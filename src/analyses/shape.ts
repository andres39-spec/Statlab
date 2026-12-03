// The shape of an analysis's settings. Each Stat and Graph command describes its settings with
// these pieces, which (1) write the settings as plain JSON with every column by name, so a result
// can run again on the worksheet as it is now and a recipe can name its columns, and (2) read such
// JSON back, field by field, since a project file may come from anyone: a value that is not of the
// shape never reaches the Python a script builder writes.

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }

/** What `read` gives back for anything that is not of the shape. */
export const BAD: unique symbol = Symbol('bad')

export interface Shape<T> {
  /** The settings as JSON, with `name` giving each column's name. */
  write: (value: T, name: (index: number) => string) => Json
  /** JSON back into settings, with `find` giving the position of each named column; BAD if it is not of this shape. */
  read: (value: unknown, find: (name: string) => number) => T | typeof BAD
}

export const bool: Shape<boolean> = {
  write: (value) => value,
  read: (value) => (typeof value === 'boolean' ? value : BAD),
}

/** A finite number, optionally a whole one, between `min` and `max`. */
export function num({ min = -Infinity, max = Infinity, integer = false }: { min?: number; max?: number; integer?: boolean } = {}): Shape<number> {
  return {
    write: (value) => value,
    read: (value) =>
      typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max && (!integer || Number.isInteger(value)) ? value : BAD,
  }
}

/** A percentage written as such (95) for a setting the script builder takes as a fraction (0.95). */
export function percent({ min = 0, max = 100 }: { min?: number; max?: number } = {}): Shape<number> {
  return {
    write: (value) => Number((value * 100).toPrecision(12)),
    read: (value) => (typeof value === 'number' && Number.isFinite(value) && value >= min && value <= max ? value / 100 : BAD),
  }
}

export function text(max = 1000): Shape<string> {
  return {
    write: (value) => value,
    read: (value) => (typeof value === 'string' && value.length <= max ? value : BAD),
  }
}

/** One of a list of words. */
export function choice<const T extends string | number>(values: readonly T[]): Shape<T> {
  return {
    write: (value) => value,
    read: (value) => (values.includes(value as T) ? (value as T) : BAD),
  }
}

/** One fixed value, such as the kind of a chart that a command always draws. */
export const literal = <const T extends string>(value: T): Shape<T> => choice([value])

export function nullable<T>(shape: Shape<T>): Shape<T | null> {
  return {
    write: (value, name) => (value === null ? null : shape.write(value, name)),
    read: (value, find) => (value === null ? null : shape.read(value, find)),
  }
}

export function list<T>(item: Shape<T>, { min = 0, max = 1000 }: { min?: number; max?: number } = {}): Shape<T[]> {
  return {
    write: (value, name) => value.map((element) => item.write(element, name)),
    read: (value, find) => {
      if (!Array.isArray(value) || value.length < min || value.length > max) return BAD
      const out: T[] = []
      for (const element of value) {
        const read = item.read(element, find)
        if (read === BAD) return BAD
        out.push(read)
      }
      return out
    },
  }
}

/** An object with exactly these fields; a missing or unknown field makes it BAD. */
export function obj<T extends object>(fields: { [K in keyof T]-?: Shape<T[K]> }): Shape<T> {
  const keys = Object.keys(fields) as (keyof T & string)[]
  return {
    write: (value, name) => Object.fromEntries(keys.map((key) => [key, fields[key].write(value[key], name)])),
    read: (value, find) => {
      if (typeof value !== 'object' || value === null || Array.isArray(value)) return BAD
      const record = value as Record<string, unknown>
      if (Object.keys(record).length !== keys.length) return BAD
      const out: Partial<T> = {}
      for (const key of keys) {
        if (!Object.hasOwn(record, key)) return BAD
        const read = fields[key].read(record[key], find)
        if (read === BAD) return BAD
        out[key] = read
      }
      return out as T
    },
  }
}

/** One of several object shapes, told apart by the word in their `key` field. */
export function tagged<T extends Record<K, string>, K extends string = 'kind'>(key: K, variants: { [V in T[K]]: Shape<Extract<T, Record<K, V>>> }): Shape<T> {
  const table = variants as unknown as Record<string, Shape<T>>
  return {
    write: (value, name) => table[value[key]].write(value, name),
    read: (value, find) => {
      const tag = typeof value === 'object' && value !== null ? (value as Record<string, unknown>)[key] : undefined
      return typeof tag === 'string' && Object.hasOwn(table, tag) ? table[tag].read(value, find) : BAD
    },
  }
}

/** A worksheet column, by position in the settings and by name in JSON. */
export const column: Shape<number> = {
  write: (index, name) => name(index),
  read: (value, find) => (typeof value === 'string' && value.length > 0 && value.length <= 200 ? find(value) : BAD),
}

/** A column that may be left out: -1 in the settings, null in JSON. */
export const optionalColumn: Shape<number> = {
  write: (index, name) => (index < 0 ? null : name(index)),
  read: (value, find) => (value === null ? -1 : column.read(value, find)),
}

/** One or more columns, at most `max`. */
export const columns = (min = 1, max = 1000): Shape<number[]> => list(column, { min, max })
