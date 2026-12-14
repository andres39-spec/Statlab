//! NumPy's default random generator, `numpy.random.default_rng(seed)`, draw for draw: the
//! `SeedSequence` that spreads a seed over the state, the PCG64 bit generator (O'Neill's 128-bit
//! linear congruential generator with its XSL-RR output), its 32-bit draws (each 64-bit output split
//! in two, the low half first), `Generator.integers(0, n)` by Lemire's method on 32-bit draws, and
//! `Generator.shuffle` and `permutation` by Fisher and Yates with NumPy's masked rejection. A seed
//! gives the same numbers here as in NumPy, so the resampling analyses reproduce their Show-code
//! Python exactly (translated from NumPy's `bit_generator.pyx`, `pcg64.h`, `distributions.c` and
//! `_generator.pyx`, BSD-3-Clause).

const INIT_A: u32 = 0x43b0_d7e5;
const MULT_A: u32 = 0x931e_8875;
const INIT_B: u32 = 0x8b51_f9dd;
const MULT_B: u32 = 0x58f3_8ded;
const MIX_MULT_L: u32 = 0xca01_f9dd;
const MIX_MULT_R: u32 = 0x4973_f715;
const XSHIFT: u32 = 16;
const POOL_SIZE: usize = 4;

/// PCG64's multiplier.
const PCG_MULT: u128 = 0x2360_ed05_1fc6_5da4_4385_df64_9fcc_f645;

fn hashmix(value: u32, hash_const: &mut u32) -> u32 {
    let mut value = value ^ *hash_const;
    *hash_const = hash_const.wrapping_mul(MULT_A);
    value = value.wrapping_mul(*hash_const);
    value ^ (value >> XSHIFT)
}

fn mix(x: u32, y: u32) -> u32 {
    let result = MIX_MULT_L.wrapping_mul(x).wrapping_sub(MIX_MULT_R.wrapping_mul(y));
    result ^ (result >> XSHIFT)
}

/// A whole-number seed as NumPy reads it: its 32-bit words, least significant first (0 is one word).
fn seed_words(mut seed: u128) -> Vec<u32> {
    let mut words = Vec::new();
    if seed == 0 {
        words.push(0);
    }
    while seed > 0 {
        words.push(seed as u32);
        seed >>= 32;
    }
    words
}

/// `numpy.random.SeedSequence(seed)`'s pool.
pub fn seed_pool(seed: u128) -> [u32; POOL_SIZE] {
    let entropy = seed_words(seed);
    let mut mixer = [0u32; POOL_SIZE];
    let mut hash_const = INIT_A;
    for (i, slot) in mixer.iter_mut().enumerate() {
        *slot = hashmix(entropy.get(i).copied().unwrap_or(0), &mut hash_const);
    }
    for src in 0..POOL_SIZE {
        for dst in 0..POOL_SIZE {
            if src != dst {
                let hashed = hashmix(mixer[src], &mut hash_const);
                mixer[dst] = mix(mixer[dst], hashed);
            }
        }
    }
    for &word in entropy.iter().skip(POOL_SIZE) {
        for slot in mixer.iter_mut() {
            let hashed = hashmix(word, &mut hash_const);
            *slot = mix(*slot, hashed);
        }
    }
    mixer
}

/// `SeedSequence.generate_state(n, numpy.uint64)`.
pub fn generate_state(pool: &[u32; POOL_SIZE], words64: usize) -> Vec<u64> {
    let mut hash_const = INIT_B;
    let words: Vec<u32> = (0..2 * words64)
        .map(|i| {
            let mut value = pool[i % POOL_SIZE] ^ hash_const;
            hash_const = hash_const.wrapping_mul(MULT_B);
            value = value.wrapping_mul(hash_const);
            value ^ (value >> XSHIFT)
        })
        .collect();
    words.chunks(2).map(|pair| u64::from(pair[0]) | (u64::from(pair[1]) << 32)).collect()
}

/// `numpy.random.default_rng(seed)`: PCG64 with its 32-bit buffer.
#[derive(Debug, Clone)]
pub struct NumpyRandom {
    state: u128,
    inc: u128,
    /// The high half of the last 64-bit output, kept for the next 32-bit draw.
    buffered: Option<u32>,
}

impl NumpyRandom {
    pub fn new(seed: u128) -> Self {
        let words = generate_state(&seed_pool(seed), 4);
        let initstate = (u128::from(words[0]) << 64) | u128::from(words[1]);
        let initseq = (u128::from(words[2]) << 64) | u128::from(words[3]);
        let mut rng = Self { state: 0, inc: (initseq << 1) | 1, buffered: None };
        rng.step();
        rng.state = rng.state.wrapping_add(initstate);
        rng.step();
        rng
    }

    fn step(&mut self) {
        self.state = self.state.wrapping_mul(PCG_MULT).wrapping_add(self.inc);
    }

    /// The next 64-bit output (`bit_generator.random_raw()`).
    pub fn next_u64(&mut self) -> u64 {
        self.step();
        let rot = (self.state >> 122) as u32;
        (((self.state >> 64) as u64) ^ (self.state as u64)).rotate_right(rot)
    }

    /// The next 32-bit draw: the low half of a 64-bit output, then its high half.
    pub fn next_u32(&mut self) -> u32 {
        if let Some(high) = self.buffered.take() {
            return high;
        }
        let next = self.next_u64();
        self.buffered = Some((next >> 32) as u32);
        next as u32
    }

    /// One of `Generator.integers(0, n)`'s draws, for 1 ≤ n ≤ 2³²: Lemire's method, which takes no
    /// draw when n is 1.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!((1..=1 << 32).contains(&n), "below() takes 1 to 2^32");
        let rng = n - 1;
        if rng == 0 {
            return 0;
        }
        if rng == u64::from(u32::MAX) {
            return u64::from(self.next_u32());
        }
        let rng_excl = n;
        let mut m = u64::from(self.next_u32()) * rng_excl;
        let mut leftover = m & 0xffff_ffff;
        if leftover < rng_excl {
            let threshold = (u64::from(u32::MAX) - rng) % rng_excl;
            while leftover < threshold {
                m = u64::from(self.next_u32()) * rng_excl;
                leftover = m & 0xffff_ffff;
            }
        }
        m >> 32
    }

    /// `random_interval(max)`: a whole number from 0 to max, by masked rejection.
    fn interval(&mut self, max: u64) -> u64 {
        if max == 0 {
            return 0;
        }
        let mut mask = max;
        for shift in [1, 2, 4, 8, 16, 32] {
            mask |= mask >> shift;
        }
        if max <= u64::from(u32::MAX) {
            loop {
                let value = u64::from(self.next_u32()) & mask;
                if value <= max {
                    return value;
                }
            }
        }
        loop {
            let value = self.next_u64() & mask;
            if value <= max {
                return value;
            }
        }
    }

    /// `Generator.shuffle(x)` of a one-dimensional array, in place.
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for i in (1..values.len()).rev() {
            let j = self.interval(i as u64) as usize;
            values.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_zero_is_one_word() {
        assert_eq!(seed_words(0), vec![0]);
        assert_eq!(seed_words(1 << 40), vec![0, 256]);
    }

    #[test]
    fn a_range_of_one_takes_no_draw() {
        let mut a = NumpyRandom::new(5);
        let mut b = a.clone();
        assert_eq!(a.below(1), 0);
        assert_eq!(a.next_u32(), b.next_u32());
    }
}
