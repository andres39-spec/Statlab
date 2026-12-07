//! Sums as v1's Python adds them: exactly, as Python's `math.fsum`, the correctly rounded sum of
//! the values, whatever their order, so a total does not depend on how many small values follow a
//! large one; and pairwise, as NumPy's `np.sum` (`np_sum`, at the end).
//!
//! A translation of CPython's `math_fsum` (Modules/mathmodule.c), which keeps the running sum as
//! a list of non-overlapping partial sums (Shewchuk, "Adaptive Precision Floating-Point Arithmetic
//! and Fast Robust Geometric Predicates", 1997) and rounds them half to even at the end.

/// The correctly rounded sum of `values`.
///
/// Infinities and NaN follow IEEE arithmetic: any NaN, or both infinities, give NaN, where
/// Python raises `ValueError` for `inf + -inf`. A sum whose partials overflow gives an infinity,
/// where Python raises `OverflowError`.
pub fn fsum<I: IntoIterator<Item = f64>>(values: I) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    let mut special = 0.0_f64;
    let mut has_special = false;
    for value in values {
        let mut x = value;
        if !x.is_finite() {
            // Python keeps infinities and NaN apart, and drops the partials: the special decides.
            special += x;
            has_special = true;
            partials.clear();
            continue;
        }
        let mut i = 0;
        for j in 0..partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            if !hi.is_finite() {
                // Intermediate overflow: Python raises; here the sum is that infinity.
                return hi;
            }
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
        }
        partials.truncate(i);
        if x != 0.0 {
            partials.push(x);
        }
    }
    if has_special {
        return special;
    }
    round_partials(&partials)
}

/// The partials' sum, rounded half to even (the end of CPython's `math_fsum`).
fn round_partials(partials: &[f64]) -> f64 {
    let mut n = partials.len();
    if n == 0 {
        return 0.0;
    }
    n -= 1;
    let mut hi = partials[n];
    let mut lo = 0.0;
    while n > 0 {
        let x = hi;
        n -= 1;
        let y = partials[n];
        hi = x + y;
        let yr = hi - x;
        lo = y - yr;
        if lo != 0.0 {
            break;
        }
    }
    // Half-way cases: make sure ties round to even, using the next partial's sign.
    if n > 0 && ((lo < 0.0 && partials[n - 1] < 0.0) || (lo > 0.0 && partials[n - 1] > 0.0)) {
        let y = lo * 2.0;
        let x = hi + y;
        let yr = x - hi;
        if y == yr {
            hi = x;
        }
    }
    hi
}

/// NumPy's `np.sum` of a float64 array, value for value: the reduction starts from 0.0 and adds
/// the pairwise sum of the values, so a sum of negative zeros is +0.0 as in NumPy. v1's Python
/// engine adds this way everywhere (`np.sum`, `.mean()`), so a translation that adds in any other
/// order can part from it in the last bits.
pub fn np_sum(values: &[f64]) -> f64 {
    0.0 + pairwise_sum(values)
}

/// NumPy's `ndarray.mean`: `np_sum` divided by the count; NaN for no values (NumPy warns).
pub fn np_mean(values: &[f64]) -> f64 {
    np_sum(values) / values.len() as f64
}

/// NumPy's `np.median` of values already in order: the middle value, or the mean of the middle two
/// (`np.mean`, so their sum halved); NaN for none.
pub fn np_median(sorted: &[f64]) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    let half = n / 2;
    if n % 2 == 1 { np_mean(&sorted[half..=half]) } else { np_mean(&sorted[half - 1..=half]) }
}

/// The values in ascending order (`np.sort`), by a merge sort: small in WebAssembly, where the
/// standard library's sort costs about 6 KB for each type it sorts. Values that compare equal keep
/// their order; −0 comes before 0 and NaN last, as `f64::total_cmp` orders them (NumPy treats −0
/// and 0 as equal, so either order is one NumPy could give).
pub fn sort_floats(values: &mut [f64]) {
    let n = values.len();
    let mut buffer = values.to_vec();
    let mut width = 1;
    // Bottom-up: merge runs of `width` from `values` into `buffer`, then swap their roles.
    let (mut from, mut to): (&mut [f64], &mut [f64]) = (values, &mut buffer);
    let mut in_values = true;
    while width < n {
        let mut start = 0;
        while start < n {
            let middle = (start + width).min(n);
            let end = (start + 2 * width).min(n);
            let (mut i, mut j) = (start, middle);
            for slot in &mut to[start..end] {
                if j >= end || (i < middle && from[i].total_cmp(&from[j]).is_le()) {
                    *slot = from[i];
                    i += 1;
                } else {
                    *slot = from[j];
                    j += 1;
                }
            }
            start = end;
        }
        std::mem::swap(&mut from, &mut to);
        in_values = !in_values;
        width *= 2;
    }
    if !in_values {
        to.copy_from_slice(from);
    }
}

/// NumPy's `np.quantile(sorted, p, method="weibull")` of values already in order: rank (n + 1)p,
/// interpolated between its neighbours as NumPy's `_lerp` does (from the upper neighbour once the
/// fraction reaches ½), the smallest value below rank 1 and the largest above rank n; NaN for none.
pub fn np_quantile_weibull(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    // _compute_virtual_index(n, p, 0, 0): n·p + (0 + p·(1 − 0 − 0)) − 1.
    let virtual_index = n as f64 * p + (0.0 + p * 1.0) - 1.0;
    // _get_indexes: the neighbours, both the last value above the range and the first below it.
    let (previous, next, previous_index) = if virtual_index >= (n - 1) as f64 {
        (n - 1, n - 1, -1.0)
    } else if virtual_index < 0.0 {
        (0, 0, 0.0)
    } else {
        let floor = virtual_index.floor();
        (floor as usize, floor as usize + 1, floor)
    };
    let gamma = virtual_index - previous_index;
    let (a, b) = (sorted[previous], sorted[next]);
    let difference = b - a;
    if gamma >= 0.5 { b - difference * (1.0 - gamma) } else { a + difference * gamma }
}

/// NumPy's `pairwise_sum` (numpy/_core/src/umath/loops_utils.h.src): a plain loop below 8 values,
/// eight running sums up to 128 values, and halves (a multiple of 8 values in the first) beyond.
fn pairwise_sum(a: &[f64]) -> f64 {
    const BLOCK: usize = 128;
    let n = a.len();
    if n < 8 {
        let mut res = 0.0;
        for &v in a {
            res += v;
        }
        res
    } else if n <= BLOCK {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - n % 8 {
            for (j, r) in r.iter_mut().enumerate() {
                *r += a[i + j];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        for &v in &a[i..] {
            res += v;
        }
        res
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        pairwise_sum(&a[..n2]) + pairwise_sum(&a[n2..])
    }
}

#[cfg(test)]
mod tests {
    use super::fsum;

    fn pow2(n: i32) -> f64 {
        2.0_f64.powi(n)
    }

    /// The cases in CPython's Lib/test/test_math.py (testFsum), with their expected sums.
    #[test]
    fn matches_cpython_test_cases() {
        let cases: Vec<(Vec<f64>, f64)> = vec![
            (vec![], 0.0),
            (vec![0.0], 0.0),
            (vec![1e100, 1.0, -1e100, 1e-100, 1e50, -1.0, -1e50], 1e-100),
            (vec![pow2(53), -0.5, -pow2(-54)], pow2(53) - 1.0),
            (vec![pow2(53), 1.0, pow2(-100)], pow2(53) + 2.0),
            (vec![pow2(53) + 10.0, 1.0, pow2(-100)], pow2(53) + 12.0),
            (vec![pow2(53) - 4.0, 0.5, pow2(-54)], pow2(53) - 3.0),
            (vec![1e16, 1.0, 1e-16], 10_000_000_000_000_002.0),
            (vec![1e16 - 2.0, 1.0 - pow2(-53), -(1e16 - 2.0), -(1.0 - pow2(-53))], 0.0),
            ((1..=1000).map(|n| 1.0 / f64::from(n)).collect(), f64::from_bits(0x401d_f11f_45f4_e61a)),
            ((1..=1000).map(|n| (-1.0_f64).powi(n) / f64::from(n)).collect(), f64::from_bits(0xbfe6_2a2a_f1bd_3624)),
            (
                (-1074..972).step_by(2).map(|n| pow2(n) - pow2(n + 50) + pow2(n + 52)).chain([-pow2(1022)]).collect(),
                f64::from_bits(0x7c95_5555_5555_5555),
            ),
        ];
        for (values, expected) in cases {
            let got = fsum(values.iter().copied());
            assert_eq!(got.to_bits(), expected.to_bits(), "fsum of {} values: {got:e} != {expected:e}", values.len());
        }
    }

    #[test]
    fn does_not_depend_on_order() {
        let values = [1e100, 1.0, -1e100, 1e-100, 1e50, -1.0, -1e50];
        let mut reversed = values;
        reversed.reverse();
        assert_eq!(fsum(values), fsum(reversed));
    }

    #[test]
    fn follows_ieee_rules_for_infinities_and_nan() {
        assert_eq!(fsum([1.0, f64::INFINITY, 2.0]), f64::INFINITY);
        assert!(fsum([f64::INFINITY, f64::NEG_INFINITY]).is_nan());
        assert!(fsum([1.0, f64::NAN]).is_nan());
        assert_eq!(fsum([f64::MAX, f64::MAX]), f64::INFINITY);
    }

    /// CPython keeps no zero partials, so a sum of negative zeros is +0.0 (`math.fsum([-0.0])`).
    #[test]
    fn sums_negative_zeros_to_positive_zero() {
        assert_eq!(fsum([-0.0]).to_bits(), 0.0_f64.to_bits());
        assert_eq!(fsum([-0.0, -0.0]).to_bits(), 0.0_f64.to_bits());
        assert_eq!(fsum(std::iter::empty()).to_bits(), 0.0_f64.to_bits());
    }

    /// An infinity or NaN clears the partials, as in CPython, so finite values around it cannot
    /// overflow into a different answer.
    #[test]
    fn lets_an_infinity_or_nan_decide_the_sum() {
        assert!(fsum([1e308, f64::NAN, 1e308]).is_nan());
        assert_eq!(fsum([1e308, f64::NEG_INFINITY, 1e308]), f64::NEG_INFINITY);
        assert_eq!(fsum([-1e308, f64::INFINITY, -1e308]), f64::INFINITY);
    }
}
