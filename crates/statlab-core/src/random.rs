//! Seeded random numbers for Calc › Random data. The same seed always gives the same values, on
//! every computer and browser, so a worksheet of random data can be made again from the seed its
//! log line records.
//!
//! A translation of v1's src/data/random.ts, value for value. The generator is xoshiro128**
//! (Blackman and Vigna, "Scrambled linear pseudorandom number generators", 2021), its state filled
//! from the seed by a splitmix-style mixer. Each uniform value takes 53 random bits and is centered
//! in its bin, so it lies strictly between 0 and 1.

/// A source of uniform values strictly between 0 and 1.
pub trait Random {
    fn next(&mut self) -> f64;
}

/// The largest seed; seeds are whole numbers from 1 to this.
pub const MAX_SEED: f64 = 4_294_967_295.0;

/// Whether `seed` is a whole number from 1 to [`MAX_SEED`].
pub fn is_seed(seed: f64) -> bool {
    seed.fract() == 0.0 && (1.0..=MAX_SEED).contains(&seed)
}

const TWO_53: f64 = 9007199254740992.0;

/// xoshiro128** from a 128-bit state (four 32-bit words, not all zero).
pub struct Xoshiro128 {
    state: [u32; 4],
}

/// xoshiro128** from a 128-bit state: [`Xoshiro128::next_u32`] gives the next 32-bit output.
pub fn xoshiro128(state: [u32; 4]) -> Xoshiro128 {
    Xoshiro128 { state }
}

impl Xoshiro128 {
    pub fn next_u32(&mut self) -> u32 {
        let [mut a, mut b, mut c, mut d] = self.state;
        let result = b.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = b << 9;
        c ^= a;
        d ^= b;
        b ^= c;
        a ^= d;
        c ^= t;
        d = d.rotate_left(11);
        self.state = [a, b, c, d];
        result
    }
}

/// Spreads a 32-bit seed over the generator's 128 bits of state: a golden-ratio step, then
/// MurmurHash3's 32-bit finalizer.
struct SplitMix32(u32);

impl SplitMix32 {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x85eb_ca6b);
        z = (z ^ (z >> 13)).wrapping_mul(0xc2b2_ae35);
        z ^ (z >> 16)
    }
}

/// Uniform values from a seed, as v1's `createRandom`.
pub struct SeededRandom(Xoshiro128);

pub fn create_random(seed: u32) -> SeededRandom {
    let mut split = SplitMix32(seed);
    let mut state = [split.next(), split.next(), split.next(), split.next()];
    if state.iter().all(|&word| word == 0) {
        state[0] = 1;
    }
    SeededRandom(xoshiro128(state))
}

impl Random for SeededRandom {
    fn next(&mut self) -> f64 {
        let high = self.0.next_u32() >> 5; // 27 bits
        let low = self.0.next_u32() >> 6; // 26 bits
        (f64::from(high) * 67108864.0 + f64::from(low) + 0.5) / TWO_53
    }
}
