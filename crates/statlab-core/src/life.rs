//! Life data: the families of life distributions fitted to exact, right-, left- and
//! interval-censored times, and the estimates without a family.
//!
//! - `base`: the standard smallest and largest extreme value, normal and logistic, accurate in both
//!   far tails and over narrow intervals, with derivatives.
//! - `family`: the twelve families, a unit's record (`Observation`), and what can go wrong.
//! - `fit`: maximum likelihood by Newton's method on a concave problem, with covariates in the
//!   location, a scale estimated, given or by group, and the threshold in `threshold`.
//! - `estimates`: a fit's parameters, percentiles, survival, hazard, mean and spread with intervals.
//! - `points`: least squares through a probability plot's points, and the adjusted Anderson-Darling
//!   statistic of any fit.
//! - `several`: tests that samples share parameters, a system of several failure modes, and what a
//!   test promises with the shape assumed.
//! - `gamma`: the two- and three-parameter gamma for complete data.
//! - `nonparametric`: Kaplan and Meier, the life table, Turnbull, plotting positions and the tests
//!   of equal survival.

pub mod base;
pub mod estimates;
pub mod family;
pub mod fit;
pub mod gamma;
pub mod nonparametric;
pub mod points;
pub mod several;
pub mod special;
pub mod threshold;

pub use base::Base;
pub use estimates::{Chance, Parameter, Point};
pub use family::{Data, Family, LifeError, Observation};
pub use fit::{Fit, Model, Scale, Threshold, ThresholdKind};
pub use gamma::{GammaFit, fit_gamma};
