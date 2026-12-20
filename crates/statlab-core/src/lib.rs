//! StatLab's numerics. R0 brought the exact sum the first engine command needs; R1 the special
//! functions, the 13 distributions and seeded random numbers, then the rest of what v1's Python
//! takes from NumPy, SciPy and CPython: NumPy's pairwise sums, CPython's lgamma and erfc, Brent's
//! root finder, SciPy's log_ndtr, Gauss-Legendre quadrature, the control chart constants, and moments and least
//! squares, each held to `references/*.json`; P6 least squares in double-double, held to NIST's
//! certified linear regressions.

pub mod anom;
pub mod constants;
pub mod distribution_catalog;
pub mod distributions;
pub mod dixon;
pub mod double_double;
pub mod incomplete;
pub mod json_text;
pub mod least_squares;
pub mod moments;
pub mod noncentral;
pub mod numpy_random;
pub mod pymath;
pub mod quadrature;
pub mod random;
pub mod range;
pub mod roots;
pub mod scipy;
pub mod sum;
pub mod temme;
pub mod tolerance;

pub use sum::fsum;

/// The README's example, run as a doctest.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
