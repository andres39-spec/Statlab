//! The axes' round ticks, as v1's `src/charts/axes.test.ts` checks them; the differential tests in
//! `src/charts/charts.differential.test.ts` hold every chart to v1 in Node.

use statlab_report::charts::axes::{nice_ticks, pow10};

#[test]
fn picks_round_ticks_whole_ones_for_counts() {
    assert_eq!(nice_ticks(0.0, 7.0, 5.0, false).ticks, [0.0, 2.0, 4.0, 6.0, 8.0]);
    let counts = nice_ticks(0.0, 2.0, 5.0, true);
    assert_eq!((counts.ticks, counts.step, counts.decimals), (vec![0.0, 1.0, 2.0], 1.0, 0));
    let tenths = nice_ticks(9.81, 10.23, 5.0, false);
    assert_eq!((tenths.ticks, tenths.decimals), (vec![9.8, 9.9, 10.0, 10.1, 10.2, 10.3], 1));
    assert!(nice_ticks(4.0, 4.0, 5.0, false).ticks[0] < 4.0);
}

#[test]
fn ends_on_values_a_unit_apart_tiny_ranges_subnormals_and_nan() {
    assert!(nice_ticks(999_999_999_999.999_8, 1e12, 7.0, false).ticks.len() < 10);
    let tiny = nice_ticks(1e-150, 3e-150, 5.0, false);
    assert_eq!((tiny.ticks, tiny.decimals), (vec![0.0], 100));
    assert!(!nice_ticks(5e-324, 5e-324, 5.0, false).ticks.is_empty());
    assert!(nice_ticks(f64::NAN, 1.0, 5.0, false).ticks.is_empty());
    // A range the wrong way round recursed until the stack ran out; a huge count ran out of memory.
    let (turned, right) = (nice_ticks(5.0, -1e20, 5.0, false), nice_ticks(-1e20, 5.0, 5.0, false));
    assert_eq!((turned.ticks, turned.decimals), (right.ticks, right.decimals));
    assert!(!nice_ticks(1.7e308, -1.7e308, 5.0, false).ticks.is_empty());
    assert_eq!(nice_ticks(0.0, 1.0, 1e300, false).ticks.len(), 101);
    let few = nice_ticks(0.0, 7.0, -1.0, false);
    assert_eq!((few.ticks, few.decimals), (vec![0.0, 10.0], 0));
    // Widening the largest double, or spanning all of them, overflowed to ∞ and left no ticks at all.
    assert!(!nice_ticks(f64::MAX, f64::MAX, 5.0, false).ticks.is_empty());
    assert!(!nice_ticks(-f64::MAX, f64::MAX, 5.0, false).ticks.is_empty());
}

#[test]
fn powers_of_ten_are_v8s() {
    // Node 22: 10 ** -4 is 0.00009999999999999999, a unit below fdlibm's 0.0001.
    assert_eq!(pow10(-4.0), 0.000_099_999_999_999_999_99);
    assert_eq!(pow10(-4.0).to_bits() + 1, 1e-4_f64.to_bits());
    assert_eq!(pow10(2.0), 100.0);
    assert_eq!(pow10(0.5), 10f64.sqrt());
}
