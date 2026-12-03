/**
 * Seeded random numbers for Calc › Random data. The same seed always gives the
 * same values, on every computer and browser, so a worksheet of random data can
 * be made again from the seed its log line records.
 *
 * The generator is xoshiro128** (Blackman and Vigna, "Scrambled linear
 * pseudorandom number generators", 2021), its state filled from the seed by a
 * splitmix-style mixer. Each uniform value takes 53 random bits and is
 * centered in its bin, so it lies strictly between 0 and 1.
 */

/** A source of uniform values strictly between 0 and 1. */
export interface Random {
  next(): number
}

/** The largest seed; seeds are whole numbers from 1 to this. */
export const MAX_SEED = 4_294_967_295

/** A whole number from 1 to MAX_SEED, from the browser's cryptographic generator when it has one. */
export function newSeed(): number {
  if (typeof crypto !== 'undefined' && typeof crypto.getRandomValues === 'function') {
    const [value] = crypto.getRandomValues(new Uint32Array(1))
    return value === 0 ? 1 : value
  }
  return 1 + Math.floor(Math.random() * MAX_SEED)
}

export const isSeed = (seed: number) => Number.isInteger(seed) && seed >= 1 && seed <= MAX_SEED

const TWO_53 = 9007199254740992

/** xoshiro128** from a 128-bit state (four 32-bit words, not all zero): the next 32-bit output each call. */
export function xoshiro128(state: readonly [number, number, number, number]): () => number {
  let [a, b, c, d] = state.map((word) => word >>> 0)
  return () => {
    const result = Math.imul(rotl(Math.imul(b, 5) >>> 0, 7), 9) >>> 0
    const t = (b << 9) >>> 0
    c = (c ^ a) >>> 0
    d = (d ^ b) >>> 0
    b = (b ^ c) >>> 0
    a = (a ^ d) >>> 0
    c = (c ^ t) >>> 0
    d = rotl(d, 11)
    return result
  }
}

/** Spreads a 32-bit seed over the generator's 128 bits of state: a golden-ratio step, then MurmurHash3's 32-bit finalizer. */
function splitmix32(seed: number): () => number {
  let s = seed >>> 0
  return () => {
    s = (s + 0x9e3779b9) >>> 0
    let z = s
    z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0
    z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0
    return (z ^ (z >>> 16)) >>> 0
  }
}

export function createRandom(seed: number): Random {
  const split = splitmix32(seed)
  const state: [number, number, number, number] = [split(), split(), split(), split()]
  if (state.every((word) => word === 0)) state[0] = 1
  const next32 = xoshiro128(state)
  return {
    next: () => {
      const high = next32() >>> 5 // 27 bits
      const low = next32() >>> 6 // 26 bits
      return (high * 67108864 + low + 0.5) / TWO_53
    },
  }
}

const rotl = (x: number, k: number) => ((x << k) | (x >>> (32 - k))) >>> 0
