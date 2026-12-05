//! StatLab's numerics. R0 brought the exact sum the first engine command needs; R1 adds the
//! special functions, the 13 distributions, seeded random numbers, root finding, quadrature and
//! optimization, each held to `references/*.json`.

pub mod distribution_catalog;
pub mod distributions;
pub mod random;
pub mod sum;

pub use sum::fsum;
