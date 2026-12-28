//! The elementary functions in double-double (`double_double.rs`) and the arithmetic doubles and
//! double-doubles share, for the curves of nonlinear regression (P11): `expression.rs` evaluates
//! a formula and its derivatives with either, in doubles while a search looks for the least
//! squares and in double-double once it is near them, where residuals 10⁻¹³ of the response
//! (NIST's Lanczos1) would keep no digits in doubles.
//!
//! Each function keeps about 30 digits: the exponential from its series on an argument reduced by
//! multiples of ln 2 and by 2⁹, the sine and cosine from theirs on [−π/4, π/4], with π/2 to 160
//! bits, and the logarithm and the arctangent by one step of Halley's and of Newton's method from
//! the doubles' values, whose error falls from 10⁻¹⁶ to 10⁻³² or less. The doubles' own functions
//! are fdlibm's (`libm`), the same in WebAssembly as in the native programs.

use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::double_double::Dd;

const LN_2: Dd = Dd { hi: std::f64::consts::LN_2, lo: 2.3190468138462996e-17 };
const LN_10: Dd = Dd { hi: std::f64::consts::LN_10, lo: -2.1707562233822494e-16 };
const FRAC_PI_2: Dd = Dd { hi: std::f64::consts::FRAC_PI_2, lo: 6.123233995736766e-17 };
/// What π/2 is beyond [`FRAC_PI_2`].
const FRAC_PI_2_REST: f64 = -1.4973849048591698e-33;

/// The arithmetic and functions a formula needs, in doubles or in double-double.
pub trait Real:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> + 'static
{
    /// Whether these are double-doubles.
    const WIDE: bool;
    fn of(x: f64) -> Self;
    /// A double-double, rounded when these are doubles.
    fn round(x: Dd) -> Self;
    fn wide(self) -> Dd;
    /// A number as it was written: the double itself, or in double-double the decimal that its
    /// shortest digits give.
    fn written(x: f64) -> Self;
    fn value(self) -> f64;
    fn sqrt(self) -> Self;
    fn exp(self) -> Self;
    /// The natural logarithm: −∞ at 0 and NaN below it.
    fn ln(self) -> Self;
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn atan(self) -> Self;
    fn zero() -> Self {
        Self::of(0.0)
    }
    fn is_zero(self) -> bool {
        self.value() == 0.0
    }
    /// self·2^k.
    fn doubled(self, k: i32) -> Self;
    fn sinh(self) -> Self;
    fn cosh(self) -> Self;
    fn tanh(self) -> Self {
        // Past 40, 1 − tanh is below 2⁻¹¹⁴.
        let x = self.value();
        if x.abs() > 40.0 { Self::of(x.signum()) } else { self.sinh() / self.cosh() }
    }
    fn asin(self) -> Self {
        let one = Self::of(1.0);
        let rest = (one - self) * (one + self);
        if rest.is_zero() { Self::round(FRAC_PI_2) * self } else { (self / rest.sqrt()).atan() }
    }
    fn acos(self) -> Self {
        Self::round(FRAC_PI_2) - self.asin()
    }
    fn log10(self) -> Self {
        self.ln() / Self::round(LN_10)
    }
    /// self^k for a whole k.
    fn integer_power(self, k: i32) -> Self {
        let (mut base, mut out, mut left) = (self, Self::of(1.0), k.unsigned_abs());
        while left > 0 {
            if left & 1 == 1 {
                out = out * base;
            }
            left >>= 1;
            if left > 0 {
                base = base * base;
            }
        }
        if k < 0 { Self::of(1.0) / out } else { out }
    }
    /// self^b: by multiplication for a whole b up to 64, else exp(b·ln self); 0^b is 0 for b > 0,
    /// and a number below 0 has no power that is not whole.
    fn power(self, b: Self) -> Self {
        let exponent = b.value();
        if exponent.fract() == 0.0 && exponent.abs() <= 64.0 && (b - Self::of(exponent)).is_zero() {
            return self.integer_power(exponent as i32);
        }
        if self.is_zero() {
            return Self::of(if exponent > 0.0 { 0.0 } else { f64::INFINITY });
        }
        if self.value() < 0.0 {
            if exponent.fract() == 0.0 && (b - Self::of(exponent)).is_zero() {
                let size = (b * (-self).ln()).exp();
                return if exponent.rem_euclid(2.0) == 1.0 { -size } else { size };
            }
            return Self::of(f64::NAN);
        }
        (b * self.ln()).exp()
    }
}

impl Real for f64 {
    const WIDE: bool = false;
    fn of(x: f64) -> f64 {
        x
    }
    fn round(x: Dd) -> f64 {
        x.to_f64()
    }
    fn wide(self) -> Dd {
        Dd::new(self)
    }
    fn written(x: f64) -> f64 {
        x
    }
    fn value(self) -> f64 {
        self
    }
    fn sqrt(self) -> f64 {
        f64::sqrt(self)
    }
    fn exp(self) -> f64 {
        libm::exp(self)
    }
    fn ln(self) -> f64 {
        libm::log(self)
    }
    fn sin(self) -> f64 {
        libm::sin(self)
    }
    fn cos(self) -> f64 {
        libm::cos(self)
    }
    fn atan(self) -> f64 {
        libm::atan(self)
    }
    fn doubled(self, k: i32) -> f64 {
        crate::pymath::ldexp(self, k)
    }
    fn sinh(self) -> f64 {
        libm::sinh(self)
    }
    fn cosh(self) -> f64 {
        libm::cosh(self)
    }
    fn tanh(self) -> f64 {
        libm::tanh(self)
    }
    fn asin(self) -> f64 {
        libm::asin(self)
    }
    fn acos(self) -> f64 {
        libm::acos(self)
    }
    fn log10(self) -> f64 {
        libm::log10(self)
    }
}

/// The decimal number a double's shortest digits write, in double-double: 0.1 as 1/10 rather than
/// the double nearest it. The double itself past 10^±40, where a power of ten needs more digits.
pub fn as_written(x: f64) -> Dd {
    let size = x.abs();
    if size == 0.0 || !(1e-40..1e40).contains(&size) || (size < 9e15 && size.fract() == 0.0) {
        return Dd::new(x);
    }
    let text = format!("{size:e}");
    let parts = text.split_once('e').and_then(|(digits, power)| Some((digits, power.parse::<i32>().ok()?)));
    let Some((digits, power)) = parts else {
        return Dd::new(x);
    };
    let places = digits.len().saturating_sub(2) as i32;
    let Ok(whole) = digits.replace('.', "").parse::<i64>() else {
        return Dd::new(x);
    };
    // Up to 17 digits, past what one double holds.
    let hi = whole as f64;
    let whole = Dd { hi, lo: (whole - hi as i64) as f64 };
    let ten = |k: i32| if k > 22 { Dd::new(1e22) * Dd::new(10.0).powi((k - 22) as u32) } else { Dd::new(10f64.powi(k)) };
    let scaled = if power >= places { whole * ten(power - places) } else { whole / ten(places - power) };
    if x < 0.0 { -scaled } else { scaled }
}

/// e^r − 1 for |r| ≤ 0.35/512, by its series.
fn small_expm1(r: Dd) -> Dd {
    let (mut term, mut sum) = (r, r);
    for k in 2..=11 {
        term = term * r / Dd::new(f64::from(k));
        sum = sum + term;
    }
    sum
}

impl Dd {
    /// e^self − 1 for |self| ≤ ½, without the cancellation of exp near 0.
    fn expm1_near(self) -> Dd {
        let mut s = small_expm1(self.scale(-9));
        for _ in 0..9 {
            // (1 + s)² − 1.
            s = s.scale(1) + s.square();
        }
        s
    }

    /// The sine and cosine of r on [−π/4, π/4], by their series on r/2³ and three doublings.
    fn sin_cos_near(r: Dd) -> (Dd, Dd) {
        let x = r.scale(-3);
        let x2 = x.square();
        // sin x and 1 − cos x, which keeps its digits near 0.
        let (mut term, mut sine) = (x, x);
        for k in 1..=9 {
            term = -(term * x2) / Dd::new(f64::from((2 * k) * (2 * k + 1)));
            sine = sine + term;
        }
        let mut term = x2.scale(-1);
        let mut versine = term;
        for k in 2..=10 {
            term = -(term * x2) / Dd::new(f64::from((2 * k - 1) * (2 * k)));
            versine = versine + term;
        }
        for _ in 0..3 {
            // sin 2x = 2 sin x cos x; 1 − cos 2x = 2 sin² x.
            let cosine = Dd::ONE - versine;
            (sine, versine) = ((sine * cosine).scale(1), sine.square().scale(1));
        }
        (sine, Dd::ONE - versine)
    }

    fn sin_cos(self) -> (Dd, Dd) {
        if !self.is_finite() || self.hi.abs() > 1e15 {
            return (Dd::new(f64::NAN), Dd::new(f64::NAN));
        }
        let k = (self.hi / FRAC_PI_2.hi).round();
        let r = self - FRAC_PI_2.mul_f64(k) - Dd::new(FRAC_PI_2_REST * k);
        let (sine, cosine) = Dd::sin_cos_near(r);
        match (k as i64).rem_euclid(4) {
            0 => (sine, cosine),
            1 => (cosine, -sine),
            2 => (-sine, -cosine),
            _ => (-cosine, sine),
        }
    }
}

impl Real for Dd {
    const WIDE: bool = true;
    fn of(x: f64) -> Dd {
        Dd::new(x)
    }
    fn round(x: Dd) -> Dd {
        x
    }
    fn wide(self) -> Dd {
        self
    }
    fn written(x: f64) -> Dd {
        as_written(x)
    }
    fn value(self) -> f64 {
        self.to_f64()
    }
    fn sqrt(self) -> Dd {
        Dd::sqrt(self)
    }
    fn exp(self) -> Dd {
        if self.hi > 709.8 {
            return Dd::new(f64::INFINITY);
        }
        if self.hi < -745.2 {
            return Dd::ZERO;
        }
        if self.hi.is_nan() {
            return self;
        }
        let k = (self.hi / LN_2.hi).round();
        let r = self - LN_2.mul_f64(k);
        (r.expm1_near() + Dd::ONE).scale(k as i32)
    }
    fn ln(self) -> Dd {
        if self.hi == 0.0 {
            return Dd::new(f64::NEG_INFINITY);
        }
        if self.hi < 0.0 || self.hi.is_nan() {
            return Dd::new(f64::NAN);
        }
        if self.hi == f64::INFINITY {
            return self;
        }
        let near = self - Dd::ONE;
        if near.hi.abs() < 1e-3 {
            // 2·atanh(u) with u = (x − 1)/(x + 1), which keeps the digits of a logarithm near 0.
            let u = near / (self + Dd::ONE);
            let u2 = u.square();
            let (mut term, mut sum) = (u, u);
            for k in 1..=5 {
                term = term * u2;
                sum = sum + term / Dd::new(f64::from(2 * k + 1));
            }
            return sum.scale(1);
        }
        // Halley's step from the doubles' logarithm, on a number near 1 so that nothing overflows.
        let k = libm::ilogb(self.hi);
        let m = self.scale(-k);
        let first = Dd::new(libm::log(m.hi));
        let e = first.exp();
        first + ((m - e) / (m + e)).scale(1) + LN_2.mul_f64(f64::from(k))
    }
    fn sin(self) -> Dd {
        self.sin_cos().0
    }
    fn cos(self) -> Dd {
        self.sin_cos().1
    }
    fn atan(self) -> Dd {
        if !self.is_finite() {
            return if self.hi.is_nan() { self } else { FRAC_PI_2.mul_f64(self.hi.signum()) };
        }
        if self.hi.abs() > 1e16 {
            return FRAC_PI_2.mul_f64(self.hi.signum()) - Dd::ONE / self;
        }
        // atan x = z + atan((x cos z − sin z)/(cos z + x sin z)), whose argument is near 10⁻¹⁶.
        let z = libm::atan(self.hi);
        let (sine, cosine) = Dd::new(z).sin_cos();
        Dd::new(z) + (self * cosine - sine) / (cosine + self * sine)
    }
    fn doubled(self, k: i32) -> Dd {
        self.scale(k)
    }
    fn sinh(self) -> Dd {
        if self.hi.abs() <= 0.5 {
            // (e^x − 1 + (e^x − 1)/e^x)/2.
            let m = self.expm1_near();
            return (m + m / (m + Dd::ONE)).scale(-1);
        }
        let e = self.scale(-1).exp();
        // In halves, so that e^x near the largest double does not overflow first.
        e.scale(-1) * e - (Dd::ONE / e).scale(-1) / e
    }
    fn cosh(self) -> Dd {
        let e = self.scale(-1).exp();
        e.scale(-1) * e + (Dd::ONE / e).scale(-1) / e
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// mpmath's values at 60 digits, as the nearest double and what is left of it.
    #[test]
    fn keeps_thirty_digits() {
        let cases: [(&str, f64, f64, f64); 19] = [
            ("exp", 1.234567, 3.4368900250882164, 2.1402152068621726e-16),
            ("exp", -37.25, 6.64554417291507e-17, -5.891784267265031e-34),
            ("exp", 300.5, 3.202519714603633e130, 3.450128650899247e112),
            ("ln", 1e-07, -16.11809565095832, 5.860990484933356e-16),
            ("ln", 1.0000001, 9.999999505838704e-08, 1.5249709528441489e-24),
            ("ln", 123456.789, 11.723646487185881, -4.1025541885795297e-16),
            ("sin", 0.7, 0.644217687237691, 2.8740567927338755e-18),
            ("sin", -1234.5, -0.14539565052293643, 1.0722076316516586e-17),
            ("cos", 2.5, -0.8011436155469337, -1.8674742705085553e-17),
            ("cos", 100000.25, -0.9771374942545307, -5.4709042547214847e-17),
            ("tan", 1.3, 3.6021024479679786, 1.450882724400816e-16),
            ("atan", 0.3, 0.2914567944778671, -1.6448555435075034e-17),
            ("atan", -55.5, -1.5527802582408412, -6.82508897992337e-17),
            ("asin", 0.91, 1.143284061850027, 4.0385318310440146e-17),
            ("acos", -0.35, 1.9283674304404068, 6.663640695833516e-17),
            ("sinh", 0.001, 0.001000000166666675, -3.571742859983052e-20),
            ("cosh", 3.3, 13.574761044029561, 3.4781316283956937e-16),
            ("tanh", -0.6, -0.5370495669980353, 2.923064398544366e-17),
            ("tanh", 45.0, 1.0, 0.0),
        ];
        for (name, x, hi, lo) in cases {
            let x = Dd::new(x);
            let got = match name {
                "exp" => x.exp(),
                "ln" => x.ln(),
                "sin" => x.sin(),
                "cos" => x.cos(),
                "tan" => x.sin() / x.cos(),
                "atan" => x.atan(),
                "asin" => x.asin(),
                "acos" => x.acos(),
                "sinh" => x.sinh(),
                "cosh" => x.cosh(),
                _ => x.tanh(),
            };
            let error = (got - Dd { hi, lo }).abs().to_f64();
            // Angles of 10⁵ radians lose what multiples of π/2 take.
            let allowed = if x.hi.abs() > 100.0 && name != "exp" { 1e-27 } else { 2e-30 };
            assert!(error <= allowed * hi.abs().max(f64::MIN_POSITIVE), "{name}({}): {got:?}, {error:e} off", x.hi);
        }
        let power = Dd::new(2.7).power(Dd::new(0.3));
        assert!((power - Dd { hi: 1.3471288257976295, lo: -7.46959710377779e-17 }).abs().to_f64() < 2e-30);
    }

    #[test]
    fn reads_numbers_as_written() {
        let tenth = as_written(0.1);
        assert_eq!(tenth.hi, 0.1);
        assert!((tenth.mul_f64(10.0) - Dd::ONE).abs().to_f64() < 1e-31);
        assert_eq!(as_written(-3.0), Dd::new(-3.0));
        assert_eq!(as_written(0.0), Dd::ZERO);
        assert_eq!(as_written(1.5e30).to_f64(), 1.5e30);
        assert_eq!(as_written(2.5e-300), Dd::new(2.5e-300));
        for x in [2.044333373291, 123456.78901234567, -9.87654321e-12, 1.2345678901234567e25, 0.05] {
            assert_eq!(as_written(x).to_f64(), x);
        }
    }

    #[test]
    fn powers_and_ends() {
        assert_eq!(Dd::ZERO.power(Dd::new(0.5)), Dd::ZERO);
        assert_eq!(0.0f64.power(2.5), 0.0);
        assert_eq!((-2.0f64).power(3.0), -8.0);
        assert_eq!(2.0f64.power(-2.0), 0.25);
        assert!((-2.0f64).power(0.5).is_nan());
        assert!(((-1.01f64).power(101.0) + 1.01f64.powi(101)).abs() < 1e-14);
        assert_eq!(Dd::new(800.0).exp().hi, f64::INFINITY);
        assert_eq!(Dd::new(-800.0).exp(), Dd::ZERO);
        assert_eq!(Dd::ZERO.ln().hi, f64::NEG_INFINITY);
        assert!(Dd::new(-1.0).ln().hi.is_nan());
        assert_eq!(Dd::ONE.ln(), Dd::ZERO);
        assert!((Dd::new(1.0).asin() - FRAC_PI_2).abs().to_f64() < 1e-31);
        assert_eq!(Dd::new(3.0).integer_power(4).to_f64(), 81.0);
    }
}
