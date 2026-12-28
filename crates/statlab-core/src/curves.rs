//! The common curves nonlinear regression offers (P11), and starting values for a curve found
//! from the data alone.
//!
//! Each curve is a formula of `expression.rs` in one predictor, `x`, with its parameters θ1, θ2…
//! in the order the formula names them, and what each parameter that does not enter linearly is
//! like: a rate, a place along x, a width, a power. Starting values come from a grid of those over
//! the data's own range, with the parameters that do enter linearly fitted at every point of it:
//! the best points, by their sum of squares and apart from one another, are where a search starts.

use crate::curve_fit::CurveProblem;
use crate::expression::{Expression, Formula};

/// What a parameter that does not enter linearly is like, so that a grid can be laid for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Enters linearly: fitted, not searched.
    Linear,
    /// Per unit of x, either sign.
    Rate,
    /// A place along x.
    Place,
    /// A distance along x, above 0.
    Width,
    /// A distance along x, either sign.
    Slope,
    /// A power of x, either sign.
    Power,
    /// A power above 0.
    Shape,
}

/// How a curve runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Rises or falls toward a level, or without bound, with no change of bend.
    Bent,
    /// S-shaped.
    Sigmoid,
    /// A peak.
    Peak,
}

pub struct Curve {
    pub id: &'static str,
    pub family: Family,
    pub formula: &'static str,
    pub roles: &'static [Role],
    /// Whether it needs every x above 0, or at least not below it.
    pub positive: Positive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Positive {
    No,
    /// No x below 0.
    NotNegative,
    /// Every x above 0.
    Above,
}

use Role::{Linear, Place, Power, Rate, Shape, Slope, Width};

pub const CURVES: [Curve; 14] = [
    // From 0 up to a level: θ1 the level, θ2 the rate.
    Curve { id: "rise", family: Family::Bent, formula: "θ1*(1 - exp(-θ2*x))", roles: &[Linear, Rate], positive: Positive::No },
    // Toward a level from any start: θ1 the level, θ2 how far below it x = 0 is, θ3 the rate.
    Curve {
        id: "asymptotic", family: Family::Bent, formula: "θ1 - θ2*exp(-θ3*x)", roles: &[Linear, Linear, Rate], positive: Positive::No
    },
    Curve { id: "decay", family: Family::Bent, formula: "θ1*exp(-θ2*x)", roles: &[Linear, Rate], positive: Positive::No },
    Curve {
        id: "double-decay",
        family: Family::Bent,
        formula: "θ1*exp(-θ2*x) + θ3*exp(-θ4*x)",
        roles: &[Linear, Rate, Linear, Rate],
        positive: Positive::No,
    },
    Curve {
        id: "michaelis-menten",
        family: Family::Bent,
        formula: "θ1*x/(θ2 + x)",
        roles: &[Linear, Width],
        positive: Positive::NotNegative,
    },
    Curve { id: "power", family: Family::Bent, formula: "θ1*x^θ2", roles: &[Linear, Power], positive: Positive::Above },
    Curve {
        id: "shifted-power",
        family: Family::Bent,
        formula: "θ1 + θ2*x^θ3",
        roles: &[Linear, Linear, Power],
        positive: Positive::Above,
    },
    Curve {
        id: "logistic",
        family: Family::Sigmoid,
        formula: "θ1/(1 + exp(-(x - θ2)/θ3))",
        roles: &[Linear, Place, Slope],
        positive: Positive::No,
    },
    Curve {
        id: "logistic4",
        family: Family::Sigmoid,
        formula: "θ1 + (θ2 - θ1)/(1 + exp(-(x - θ3)/θ4))",
        roles: &[Linear, Linear, Place, Width],
        positive: Positive::No,
    },
    Curve {
        id: "gompertz",
        family: Family::Sigmoid,
        formula: "θ1*exp(-exp(-θ2*(x - θ3)))",
        roles: &[Linear, Rate, Place],
        positive: Positive::No,
    },
    Curve {
        id: "weibull",
        family: Family::Sigmoid,
        formula: "θ1 - θ2*exp(-(x/θ3)^θ4)",
        roles: &[Linear, Linear, Width, Shape],
        positive: Positive::NotNegative,
    },
    Curve {
        id: "hill",
        family: Family::Sigmoid,
        formula: "θ1*x^θ2/(θ3^θ2 + x^θ2)",
        roles: &[Linear, Shape, Width],
        positive: Positive::NotNegative,
    },
    Curve {
        id: "gaussian",
        family: Family::Peak,
        formula: "θ1*exp(-((x - θ2)/θ3)^2/2)",
        roles: &[Linear, Place, Width],
        positive: Positive::No,
    },
    Curve {
        id: "lorentzian",
        family: Family::Peak,
        formula: "θ1/(1 + ((x - θ2)/θ3)^2)",
        roles: &[Linear, Place, Width],
        positive: Positive::No,
    },
];

pub fn curve(id: &str) -> Option<&'static Curve> {
    CURVES.iter().find(|curve| curve.id == id)
}

impl Curve {
    pub fn expression(&self) -> Expression {
        // The formulas above are read by the tests.
        Formula::parse(self.formula).unwrap_or_else(|_| unreachable!("{}", self.id)).bind(&[vec!["x".to_owned()]])
    }
}

/// The most parameters that do not enter linearly a grid is laid for.
pub const MOST_SEARCHED: usize = 3;
/// The most points a grid has, and the most rows it looks at.
const MOST_POINTS: usize = 3000;
const MOST_ROWS: usize = 120;

/// The values to try for a parameter of this role, over the data's x.
fn values(role: Role, x: &[f64], count: usize) -> Vec<f64> {
    let (low, high) = x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| (a.min(v), b.max(v)));
    let mut range = high - low;
    if !(range > 0.0 && range.is_finite()) {
        range = low.abs().max(1.0);
    }
    // `n` numbers from a to b, evenly spread in their logarithms.
    let spread = |a: f64, b: f64, n: usize| -> Vec<f64> { (0..n).map(|i| a * (b / a).powf(i as f64 / (n.max(2) - 1) as f64)).collect() };
    let both = |own: Vec<f64>| -> Vec<f64> { own.iter().map(|v| -v).chain(own.iter().copied()).collect() };
    let far = low.abs().max(high.abs()).max(f64::MIN_POSITIVE);
    match role {
        Linear => vec![1.0],
        Rate => both(spread(0.05 / range, 50.0 / range, count.div_ceil(2))),
        Place => (0..count).map(|i| low + range * (-0.5 + 2.0 * i as f64 / (count - 1).max(1) as f64)).collect(),
        Width => spread(0.01 * range, 10.0 * range.max(far), count),
        Slope => both(spread(0.01 * range, 5.0 * range, count.div_ceil(2))),
        Power => both(spread(0.05, 8.0, count.div_ceil(2))),
        Shape => spread(0.2, 12.0, count),
    }
}

/// Starting values for a curve from the data alone: up to `most` points, best first. `given`
/// holds the values the user gave, which are kept. Empty when more than [`MOST_SEARCHED`]
/// parameters that do not enter linearly are to be found, or the curve has no value anywhere on
/// the grid.
pub fn starting_values(problem: &CurveProblem, roles: Option<&[Role]>, given: &[Option<f64>], most: usize) -> Vec<Vec<f64>> {
    let expression = problem.expression;
    let p = expression.parameters.len();
    let linear = expression.linear_parameters();
    let fitted: Vec<bool> = (0..p).map(|k| linear[k] && given[k].is_none()).collect();
    let searched: Vec<usize> = (0..p).filter(|&k| !fitted[k] && given[k].is_none()).collect();
    if searched.len() > MOST_SEARCHED {
        return Vec::new();
    }
    // An even sample of the rows.
    let n = problem.rows.len();
    let every = n.div_ceil(MOST_ROWS).max(1);
    let rows: Vec<Vec<f64>> = problem.rows.iter().step_by(every).cloned().collect();
    let y: Vec<f64> = problem.y.iter().step_by(every).copied().collect();
    let mut sample = CurveProblem::plain(expression, &rows, &y);
    (sample.lower, sample.upper) = (problem.lower.clone(), problem.upper.clone());

    let count = if searched.is_empty() { 1 } else { (MOST_POINTS as f64).powf(1.0 / searched.len() as f64).floor() as usize }.min(200);
    let x: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    let axes: Vec<Vec<f64>> = searched
        .iter()
        .map(|&k| {
            let mut own = match roles {
                Some(roles) => values(roles[k], &x, count),
                None => {
                    // Nothing is known of it: rates, places, sizes and powers together.
                    let share = (count / 3).max(2);
                    [Rate, Place, Width].iter().flat_map(|&role| values(role, &x, share)).chain([1.0, 0.5, 2.0, 3.0]).collect()
                }
            };
            own.retain(|v| *v >= problem.lower[k] && *v <= problem.upper[k]);
            if own.is_empty() {
                own.push(1.0f64.clamp(problem.lower[k], problem.upper[k]));
            }
            own
        })
        .collect();

    let mut found: Vec<(f64, Vec<usize>, Vec<f64>)> = Vec::new();
    let mut places = vec![0usize; searched.len()];
    loop {
        let mut point: Vec<f64> = given.iter().map(|v| v.unwrap_or(0.0)).collect();
        for ((&k, axis), &place) in searched.iter().zip(&axes).zip(&places) {
            point[k] = axis[place];
        }
        if let Some(settled) = sample.settle_linear(&point, &fitted)
            && settled.sse.is_finite()
            && settled.parameters.iter().all(|v| v.is_finite())
        {
            found.push((settled.sse, places.clone(), settled.parameters));
        }
        // The next point of the grid.
        let mut k = 0;
        while k < places.len() {
            places[k] += 1;
            if places[k] < axes[k].len() {
                break;
            }
            places[k] = 0;
            k += 1;
        }
        if k == places.len() {
            break;
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    // The best points no two of which are neighbours on the grid.
    let mut kept: Vec<(Vec<usize>, Vec<f64>)> = Vec::new();
    for (_, places, point) in found {
        if kept.len() >= most {
            break;
        }
        let near = kept.iter().any(|(own, _)| own.iter().zip(&places).all(|(a, b)| a.abs_diff(*b) <= 3));
        if !near {
            kept.push((places, point));
        }
    }
    kept.into_iter().map(|(_, point)| point).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve_fit::Algorithm;
    use crate::expression::{Jet, Order};
    use crate::random::{Random, create_random};

    #[test]
    fn every_curve_is_read() {
        for curve in &CURVES {
            let expression = curve.expression();
            assert_eq!(expression.parameters.len(), curve.roles.len(), "{}", curve.id);
            // In the order the formula names them, so that a list of them reads in order.
            assert_eq!(expression.parameters, (1..=curve.roles.len()).map(|k| format!("θ{k}")).collect::<Vec<_>>(), "{}", curve.id);
            // The parameters called linear are the ones the formula is linear in.
            let linear: Vec<bool> = curve.roles.iter().map(|role| *role == Linear).collect();
            assert_eq!(expression.linear_parameters(), linear, "{}", curve.id);
        }
    }

    /// Each curve found again from data drawn about it, whatever the units of x and y.
    #[test]
    fn finds_every_curve_from_the_data() {
        let truths: [(&str, &[f64], f64, f64); 18] = [
            ("rise", &[20.0, 0.13], 1.0, 30.0),
            ("asymptotic", &[50.0, 30.0, 0.05], 0.0, 100.0),
            ("asymptotic", &[10.0, -25.0, 0.4], 0.0, 12.0),
            ("decay", &[8.0, 0.02], 0.0, 200.0),
            ("decay", &[2.0, -0.3], 0.0, 9.0),
            ("double-decay", &[5.0, 1.2, 3.0, 0.1], 0.0, 20.0),
            ("michaelis-menten", &[212.0, 0.06], 0.02, 1.1),
            ("power", &[3.0, 1.7], 1.0, 40.0),
            ("power", &[900.0, -0.4], 1.0, 40.0),
            ("shifted-power", &[5.0, 2.0, 0.5], 0.5, 90.0),
            ("logistic", &[100.0, 40.0, 6.0], 0.0, 90.0),
            ("logistic", &[30.0, 5.0, -1.5], 0.0, 12.0),
            ("logistic4", &[4.0, 60.0, 180.0, 9.0], 120.0, 240.0),
            ("gompertz", &[80.0, 0.08, 22.0], 0.0, 90.0),
            ("weibull", &[70.0, 60.0, 26.0, 2.4], 1.0, 60.0),
            ("hill", &[55.0, 2.5, 12.0], 0.0, 60.0),
            ("gaussian", &[9.0, 451.5, 4.0], 430.0, 475.0),
            ("lorentzian", &[9.0, 12.0, 1.3], 0.0, 25.0),
        ];
        for (id, truth, low, high) in truths {
            for (seed, units) in [(1, (1.0, 1.0)), (2, (1e4, 1e-6))] {
                let curve = curve(id).unwrap();
                let expression = curve.expression();
                let own = truth.to_vec();
                let mut jet = Jet::new(&expression);
                let mut random = create_random(seed);
                let plain: Vec<f64> = (0..40).map(|i| low + (high - low) * i as f64 / 39.0).collect();
                let clean: Vec<f64> = plain
                    .iter()
                    .map(|&x| {
                        expression.evaluate(&[x], &own, Order::Value, &mut jet);
                        jet.value()
                    })
                    .collect();
                let size = clean.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                let y: Vec<f64> = clean.iter().map(|v| (v + 0.01 * size * (random.next() - 0.5)) * units.1).collect();
                let rows: Vec<Vec<f64>> = plain.iter().map(|x| vec![x * units.0]).collect();
                let problem = CurveProblem::new(&expression, &rows, &y);
                let starts = starting_values(&problem, Some(curve.roles), &vec![None; own.len()], 4);
                assert!(!starts.is_empty(), "{id}");
                let (fit, ..) = problem
                    .fit(&starts[0], Algorithm::LevenbergMarquardt, &starts[1..])
                    .unwrap_or_else(|why| panic!("{id} {units:?}: {why:?} from {starts:?}"));
                // As good as the curve it was drawn from, at least.
                let rest: f64 = clean.iter().zip(&y).map(|(a, b)| (a * units.1 - b).powi(2)).sum();
                assert!(fit.sse <= rest * 1.0001, "{id} {units:?}: {} against {rest}", fit.sse);
                if units == (1.0, 1.0) && id != "double-decay" {
                    own.iter().zip(&fit.parameters).for_each(|(a, b)| assert!((a - b).abs() < 0.25 * a.abs(), "{id}: {a} {b}"));
                }
            }
        }
    }
}
