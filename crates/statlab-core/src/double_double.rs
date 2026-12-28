//! Double-double arithmetic: a number held as the unevaluated sum hi + lo of two doubles with
//! |lo| ≤ ½ulp(hi), about 106 bits (32 decimal digits), after Dekker (1971) and Hida, Li and
//! Bailey's QD library (2001). Products are exact through the fused multiply-add (or Dekker's
//! split where there is none), sums through Knuth's two-sum, so least squares (`least_squares.rs`) keeps its digits where the design
//! matrix is as ill-conditioned as NIST's Filip polynomial (a condition number near 10¹⁵).

use std::ops::{Add, Div, Mul, Neg, Sub};

/// hi + lo, normalized so that hi is lo + hi rounded to a double.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dd {
    pub hi: f64,
    pub lo: f64,
}

/// a + b = s + e exactly (Knuth).
#[inline]
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// a + b = s + e exactly, given |a| ≥ |b| (Dekker).
#[inline]
fn quick_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    (s, b - (s - a))
}

/// a·b = p + e exactly, through the fused multiply-add. WebAssembly has none, and working it out in
/// software takes several times as long as Dekker's product, which gives the same bits.
#[inline]
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    if cfg!(target_arch = "wasm32") { split_prod(a, b) } else { fused_prod(a, b) }
}

#[inline]
fn fused_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    (p, a.mul_add(b, -p))
}

/// a·b = p + e exactly by Dekker's product of each number's upper and lower 26 bits, or by the
/// fused multiply-add where a part could overflow or the error underflow.
#[inline]
fn split_prod(a: f64, b: f64) -> (f64, f64) {
    /// 2⁹⁹⁵ and 2⁻⁹⁶⁰.
    const LARGE: f64 = f64::from_bits((1023 + 995) << 52);
    const SMALL: f64 = f64::from_bits((1023 - 960) << 52);
    let p = a * b;
    if a.abs() < LARGE && b.abs() < LARGE && p.abs() > SMALL && p.abs() < LARGE {
        let split = |v: f64| {
            let t = 134_217_729.0 * v;
            let high = t - (t - v);
            (high, v - high)
        };
        let ((ah, al), (bh, bl)) = (split(a), split(b));
        (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
    } else {
        fused_prod(a, b)
    }
}

impl Dd {
    pub const ZERO: Dd = Dd { hi: 0.0, lo: 0.0 };
    pub const ONE: Dd = Dd { hi: 1.0, lo: 0.0 };

    #[inline]
    pub fn new(x: f64) -> Dd {
        Dd { hi: x, lo: 0.0 }
    }

    /// The product of two doubles, exactly.
    #[inline]
    pub fn product(a: f64, b: f64) -> Dd {
        let (hi, lo) = two_prod(a, b);
        Dd { hi, lo }
    }

    /// The nearest double.
    #[inline]
    pub fn to_f64(self) -> f64 {
        self.hi + self.lo
    }

    #[inline]
    pub fn abs(self) -> Dd {
        if self.hi < 0.0 || (self.hi == 0.0 && self.lo < 0.0) { -self } else { self }
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.hi.is_finite() && self.lo.is_finite()
    }

    /// The square, a little quicker than self·self.
    #[inline]
    pub fn square(self) -> Dd {
        let (p, e) = two_prod(self.hi, self.hi);
        let e = e + 2.0 * self.hi * self.lo;
        let (hi, lo) = quick_two_sum(p, e);
        Dd { hi, lo }
    }

    /// √self by one Newton step on the double square root (Karp and Markstein), 0 for 0 and NaN
    /// below it.
    pub fn sqrt(self) -> Dd {
        if self.hi == 0.0 {
            return Dd::ZERO;
        }
        if self.hi < 0.0 {
            return Dd::new(f64::NAN);
        }
        let x = 1.0 / self.hi.sqrt();
        let ax = self.hi * x;
        let rest = (self - Dd::product(ax, ax)).hi * (x * 0.5);
        let (hi, lo) = two_sum(ax, rest);
        Dd { hi, lo }
    }

    /// self·2^k, exactly (barring overflow and underflow).
    #[inline]
    pub fn scale(self, k: i32) -> Dd {
        Dd { hi: crate::pymath::ldexp(self.hi, k), lo: crate::pymath::ldexp(self.lo, k) }
    }

    /// self·b for a double b.
    #[inline]
    pub fn mul_f64(self, b: f64) -> Dd {
        let (p, e) = two_prod(self.hi, b);
        let e = e + self.lo * b;
        let (hi, lo) = quick_two_sum(p, e);
        Dd { hi, lo }
    }

    /// self^k for k ≥ 0, by repeated squaring.
    pub fn powi(self, mut k: u32) -> Dd {
        let (mut base, mut out) = (self, Dd::ONE);
        while k > 0 {
            if k & 1 == 1 {
                out = out * base;
            }
            base = base.square();
            k >>= 1;
        }
        out
    }
}

impl From<f64> for Dd {
    fn from(x: f64) -> Dd {
        Dd::new(x)
    }
}

impl Neg for Dd {
    type Output = Dd;
    #[inline]
    fn neg(self) -> Dd {
        Dd { hi: -self.hi, lo: -self.lo }
    }
}

impl Add for Dd {
    type Output = Dd;
    /// The accurate sum (IEEE-style), with a relative error of a few units of 2⁻¹⁰⁶.
    #[inline]
    fn add(self, b: Dd) -> Dd {
        let (s, e) = two_sum(self.hi, b.hi);
        let (t, f) = two_sum(self.lo, b.lo);
        let (s, e) = quick_two_sum(s, e + t);
        let (hi, lo) = quick_two_sum(s, e + f);
        Dd { hi, lo }
    }
}

impl Sub for Dd {
    type Output = Dd;
    #[inline]
    fn sub(self, b: Dd) -> Dd {
        self + (-b)
    }
}

impl Mul for Dd {
    type Output = Dd;
    #[inline]
    fn mul(self, b: Dd) -> Dd {
        let (p, e) = two_prod(self.hi, b.hi);
        let e = e + (self.hi * b.lo + self.lo * b.hi);
        let (hi, lo) = quick_two_sum(p, e);
        Dd { hi, lo }
    }
}

impl Div for Dd {
    type Output = Dd;
    /// Long division in three quotient digits.
    fn div(self, b: Dd) -> Dd {
        let q1 = self.hi / b.hi;
        if !q1.is_finite() {
            return Dd::new(q1);
        }
        let r = self - b.mul_f64(q1);
        let q2 = r.hi / b.hi;
        let r = r - b.mul_f64(q2);
        let q3 = r.hi / b.hi;
        let (hi, lo) = quick_two_sum(q1, q2);
        Dd { hi, lo } + Dd::new(q3)
    }
}

/// The sum of the values, in double-double.
pub fn sum(values: impl IntoIterator<Item = Dd>) -> Dd {
    values.into_iter().fold(Dd::ZERO, |a, b| a + b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dekkers_product_is_the_fused_one_bit_for_bit() {
        // Any bits at all: every exponent, subnormals, infinities and NaN among them.
        let mut state = 1u64;
        let mut draw = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let z = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let same = |a: f64, b: f64| {
            let (split, fused) = (split_prod(a, b), fused_prod(a, b));
            for (one, other) in [(split.0, fused.0), (split.1, fused.1)] {
                assert!(one.to_bits() == other.to_bits() || one.is_nan() && other.is_nan(), "{a:e}·{b:e}: {split:?}, {fused:?}");
            }
        };
        for _ in 0..400_000 {
            let (a, b) = (draw(), draw());
            same(f64::from_bits(a), f64::from_bits(b));
            // Near 1, where every product is split.
            let near = |bits: u64| f64::from_bits((bits & !(0x7ff << 52)) | (1023 - 8 + (bits >> 52 & 15)) << 52);
            same(near(a), near(b));
            same(near(a), (b >> 40) as f64);
        }
        for a in [0.0, -0.0, 1.0, -3.0, f64::MAX, f64::MIN_POSITIVE, 5e-324] {
            for b in [0.0, -0.0, 0.1, 7.0, f64::MIN, 5e-324, f64::INFINITY] {
                same(a, b);
            }
        }
    }

    #[test]
    fn keeps_what_doubles_lose() {
        // (1 + 2⁻⁶⁰)² − 1 = 2⁻⁵⁹ + 2⁻¹²⁰, past 106 bits of 1, where doubles give 0.
        let x = Dd::ONE + Dd::new(2f64.powi(-60));
        assert_eq!((x.square() - Dd::ONE).hi, 2f64.powi(-59));
        // (1 + 2⁻³⁰)² − 1 = 2⁻²⁹ + 2⁻⁶⁰ exactly.
        let x = Dd::ONE + Dd::new(2f64.powi(-30));
        let d = x.square() - Dd::ONE;
        assert_eq!((d.hi, d.lo), (2f64.powi(-29) + 2f64.powi(-60), 0.0));
        // 1/3·3 = 1 to 2⁻¹⁰⁵.
        let third = Dd::ONE / Dd::new(3.0);
        assert!(((third * Dd::new(3.0)) - Dd::ONE).abs().hi < 2f64.powi(-104));
        // √2² = 2 to 2⁻¹⁰⁴.
        let r = Dd::new(2.0).sqrt();
        assert!((r.square() - Dd::new(2.0)).abs().hi < 2f64.powi(-102));
        assert_eq!(Dd::new(3.0).powi(5).to_f64(), 243.0);
        assert_eq!(Dd::ZERO.sqrt(), Dd::ZERO);
    }
}
