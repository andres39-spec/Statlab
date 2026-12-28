//! StatLab's numerics. R0 brought the exact sum the first engine command needs; R1 the special
//! functions, the 13 distributions and seeded random numbers, then the rest of what v1's Python
//! takes from NumPy, SciPy and CPython: NumPy's pairwise sums, CPython's lgamma and erfc, Brent's
//! root finder, SciPy's log_ndtr, Gauss-Legendre quadrature, the control chart constants, and moments and least
//! squares, each held to `references/*.json`; P6 least squares in double-double, held to NIST's
//! certified linear regressions.

pub mod anom;
pub mod arma;
pub mod boosting;
pub mod constants;
pub mod cox;
pub mod curve_fit;
pub mod curves;
pub mod distribution_catalog;
pub mod distributions;
pub mod dixon;
pub mod double_double;
pub mod dunnett;
pub mod elementary;
pub mod expression;
pub mod fit_tests;
pub mod incomplete;
pub mod json_text;
pub mod least_squares;
pub mod life;
pub mod life_plan;
pub mod mixed;
pub mod moments;
pub mod multi_fit;
pub mod noncentral;
pub mod numpy_random;
pub mod orthomax;
pub mod probit;
pub mod pymath;
pub mod quadrature;
pub mod random;
pub mod range;
pub mod recurrent;
pub mod roots;
pub mod scipy;
pub mod stability;
pub mod sum;
pub mod symmetric;
pub mod temme;
pub mod tolerance;
pub mod trees;

pub use sum::fsum;

/// The README's example, run as a doctest.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
