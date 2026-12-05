//! Calc › Random data and Calc › Probability distributions: the arithmetic of v1's
//! src/tools/probability.ts (`randomColumns` and `probabilityOf`), which v1 runs in TypeScript
//! rather than Python. Their inputs are therefore the arguments of those two functions, not the
//! variables of a Python script; src/data/distributions.differential.test.ts runs both languages.

use serde::Deserialize;
use statlab_core::distribution_catalog::{DistributionId, DistributionSpec, random_values};
use statlab_core::random::{create_random, is_seed};

use crate::EngineError;

/// Values in one go, at most; v1's `MAX_RANDOM_VALUES`, the same limit as patterned data.
pub const MAX_RANDOM_VALUES: usize = 1_000_000;

/// Calc › Random data: `rows` values for each of `columns` columns, drawn from one seed.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RandomInput {
    pub distribution: String,
    pub parameters: Vec<f64>,
    pub seed: f64,
    pub rows: usize,
    pub columns: usize,
}

/// Which function Calc › Probability distributions applies.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Pdf,
    Cdf,
    Inv,
}

/// Calc › Probability distributions: one function of one distribution, at every value of `x`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProbabilityInput {
    pub mode: Mode,
    pub distribution: String,
    pub parameters: Vec<f64>,
    pub x: Vec<f64>,
}

fn spec_of(distribution: &str, parameters: &[f64]) -> Result<&'static DistributionSpec, EngineError> {
    let spec = DistributionId::parse(distribution)
        .ok_or_else(|| EngineError::new(format!("There is no distribution named {distribution}.")))?
        .spec();
    if parameters.len() != spec.params.len() {
        return Err(EngineError::new(format!(
            "The {distribution} distribution takes {} parameters, not {}.",
            spec.params.len(),
            parameters.len()
        )));
    }
    Ok(spec)
}

/// Columns of random values, `rows` each, drawn in order from one generator: the first column takes
/// the first `rows` values, the next column the next ones. None for parameters out of range.
pub fn random_columns(input: &RandomInput) -> Result<Option<Vec<Vec<f64>>>, EngineError> {
    let spec = spec_of(&input.distribution, &input.parameters)?;
    if !is_seed(input.seed) {
        return Err(EngineError::new("The seed must be a whole number from 1 to 4,294,967,295."));
    }
    // Columns are bounded too: no rows in billions of columns would still be billions of columns.
    let count = input.rows.checked_mul(input.columns).filter(|&count| count <= MAX_RANDOM_VALUES && input.columns <= MAX_RANDOM_VALUES);
    let count = count.ok_or_else(|| EngineError::new(format!("At most {MAX_RANDOM_VALUES} values can be made in one go.")))?;
    // is_seed has checked that the seed is a whole number that fits in 32 bits.
    let mut random = create_random(input.seed as u32);
    let Some(all) = random_values(spec, &input.parameters, &mut random, count) else {
        return Ok(None);
    };
    if input.rows == 0 {
        return Ok(Some(vec![Vec::new(); input.columns]));
    }
    Ok(Some(all.chunks(input.rows).map(<[f64]>::to_vec).collect()))
}

/// The chosen function at each value: none where it has no value (such as an infinite density).
pub fn probabilities(input: &ProbabilityInput) -> Result<Vec<Option<f64>>, EngineError> {
    let spec = spec_of(&input.distribution, &input.parameters)?;
    let v = &input.parameters;
    let of = |x: f64| match input.mode {
        Mode::Pdf => spec.pdf(x, v),
        Mode::Cdf => spec.cdf(x, v),
        Mode::Inv => spec.inv(x, v),
    };
    Ok(input.x.iter().map(|&x| of(x).filter(|result| result.is_finite())).collect())
}
