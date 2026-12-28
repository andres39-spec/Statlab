//! Nonlinear least squares (`curve_fit.rs`) held to NIST's Statistical Reference Datasets for
//! nonlinear regression (src/analyses/references/nist/nonlinear/, downloaded from
//! https://www.itl.nist.gov/div898/strd/nls/nls_main.shtml).

use statlab_core::curve_fit::{Algorithm, CurveProblem, FitProblem, Route};
use statlab_core::expression::{Expression, Formula};

struct Certified {
    model: Expression,
    /// Both starting points, in the model's order of parameters.
    starts: [Vec<f64>; 2],
    /// Each estimate and its standard deviation.
    estimates: Vec<(f64, f64)>,
    sse: f64,
    residual_sd: f64,
    df: f64,
    rows: Vec<Vec<f64>>,
    y: Vec<f64>,
}

/// The 27 data sets, lower, average and higher difficulty, each with NIST's model as it prints it
/// (Nelson's is of the logarithm of the response).
const SETS: [(&str, &str); 27] = [
    ("Misra1a", "b1*(1-exp[-b2*x])"),
    ("Chwirut2", "exp(-b1*x)/(b2+b3*x)"),
    ("Chwirut1", "exp[-b1*x]/(b2+b3*x)"),
    ("Lanczos3", "b1*exp(-b2*x) + b3*exp(-b4*x) + b5*exp(-b6*x)"),
    ("Gauss1", "b1*exp( -b2*x ) + b3*exp( -(x-b4)**2 / b5**2 ) + b6*exp( -(x-b7)**2 / b8**2 )"),
    ("Gauss2", "b1*exp( -b2*x ) + b3*exp( -(x-b4)**2 / b5**2 ) + b6*exp( -(x-b7)**2 / b8**2 )"),
    ("DanWood", "b1*x**b2"),
    ("Misra1b", "b1 * (1-(1+b2*x/2)**(-2))"),
    ("Kirby2", "(b1 + b2*x + b3*x**2) / (1 + b4*x + b5*x**2)"),
    ("Hahn1", "(b1+b2*x+b3*x**2+b4*x**3) / (1+b5*x+b6*x**2+b7*x**3)"),
    ("Nelson", "b1 - b2*x1 * exp[-b3*x2]"),
    ("MGH17", "b1 + b2*exp[-x*b4] + b3*exp[-x*b5]"),
    ("Lanczos1", "b1*exp(-b2*x) + b3*exp(-b4*x) + b5*exp(-b6*x)"),
    ("Lanczos2", "b1*exp(-b2*x) + b3*exp(-b4*x) + b5*exp(-b6*x)"),
    ("Gauss3", "b1*exp( -b2*x ) + b3*exp( -(x-b4)**2 / b5**2 ) + b6*exp( -(x-b7)**2 / b8**2 )"),
    ("Misra1c", "b1 * (1-(1+2*b2*x)**(-.5))"),
    ("Misra1d", "b1*b2*x*((1+b2*x)**(-1))"),
    ("Roszman1", "b1 - b2*x - arctan[b3/(x-b4)]/pi"),
    (
        "ENSO",
        "b1 + b2*cos( 2*pi*x/12 ) + b3*sin( 2*pi*x/12 ) + b5*cos( 2*pi*x/b4 ) + b6*sin( 2*pi*x/b4 ) + b8*cos( 2*pi*x/b7 ) + b9*sin( 2*pi*x/b7 )",
    ),
    ("MGH09", "b1*(x**2+x*b2) / (x**2+x*b3+b4)"),
    ("Thurber", "(b1 + b2*x + b3*x**2 + b4*x**3) / (1 + b5*x + b6*x**2 + b7*x**3)"),
    ("BoxBOD", "b1*(1-exp[-b2*x])"),
    ("Rat42", "b1 / (1+exp[b2-b3*x])"),
    ("MGH10", "b1 * exp[b2/(x+b3)]"),
    ("Eckerle4", "(b1/b2) * exp[-0.5*((x-b3)/b2)**2]"),
    ("Rat43", "b1 / ((1+exp[b2-b3*x])**(1/b4))"),
    ("Bennett5", "b1 * (b2+x)**(-1/b3)"),
];

fn read(name: &str, formula: &str) -> Certified {
    let path = format!("{}/../../src/analyses/references/nist/nonlinear/{name}.dat", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let mut table: Vec<(String, [f64; 4])> = Vec::new();
    let (mut sse, mut residual_sd, mut df) = (f64::NAN, f64::NAN, f64::NAN);
    let (mut rows, mut y) = (Vec::new(), Vec::new());
    let mut data = false;
    for line in text.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.first() == Some(&"Data:") && words.get(1) == Some(&"y") {
            data = true;
            continue;
        }
        let numbers = || -> Vec<f64> { words.iter().filter_map(|w| w.parse().ok()).collect() };
        let last = || words.last().unwrap().parse::<f64>().unwrap();
        if data {
            let own = numbers();
            if own.len() >= 2 {
                y.push(if name == "Nelson" { own[0].ln() } else { own[0] });
                rows.push(own[1..].to_vec());
            }
        } else if words.len() == 6 && words[1] == "=" && words[0].starts_with('b') {
            let own = numbers();
            table.push((words[0].to_owned(), [own[0], own[1], own[2], own[3]]));
        } else if line.starts_with("Residual Sum of Squares") {
            sse = last();
        } else if line.starts_with("Residual Standard Deviation") {
            residual_sd = last();
        } else if line.starts_with("Degrees of Freedom") {
            df = last();
        }
    }
    let predictors: Vec<Vec<String>> =
        if rows[0].len() == 1 { vec![vec!["x".to_owned()]] } else { vec![vec!["x1".to_owned()], vec!["x2".to_owned()]] };
    let model = Formula::parse(formula).unwrap().bind(&predictors);
    let own = |k: usize| -> Vec<f64> {
        model.parameters.iter().map(|name| table.iter().find(|(known, _)| known == name).unwrap().1[k]).collect()
    };
    let (starts, estimates) = ([own(0), own(1)], own(2).into_iter().zip(own(3)).collect());
    assert_eq!(table.len(), model.parameters.len(), "{name}");
    Certified { model, starts, estimates, sse, residual_sd, df, rows, y }
}

/// Significant digits of a against b.
fn digits(a: f64, b: f64) -> f64 {
    if a == b { 16.0 } else { (-((a - b) / b).abs().log10()).min(16.0) }
}

/// Every certified number of every set, from both of NIST's starting points and by both
/// algorithms, to at least 10 significant digits (NIST prints 11).
#[test]
fn reproduces_nist() {
    for (name, formula) in SETS {
        let set = read(name, formula);
        let df = (set.y.len() - set.estimates.len()) as f64;
        // NIST's file of Rat43 gives 9 degrees of freedom for its 15 rows and 4 parameters; its
        // residual standard deviation is the one of 11.
        assert!(set.df == df || name == "Rat43", "{name}: {df}");
        for (k, start) in set.starts.iter().enumerate() {
            for algorithm in [Algorithm::GaussNewton, Algorithm::LevenbergMarquardt] {
                let problem = CurveProblem::new(&set.model, &set.rows, &set.y);
                let label = format!("{name}, start {}, {algorithm:?}", k + 1);
                let (fit, _, route) = problem.fit(start, algorithm, &[]).unwrap_or_else(|why| panic!("{label}: {why:?}"));
                // Where the algorithm asked for does not reach the least squares on its own: from
                // MGH17's first start only with the parameters that enter linearly fitted at each
                // step, from MGH10's and Eckerle4's and BoxBOD's by the other algorithm alone.
                let expected = match (name, k, algorithm) {
                    ("MGH17", 0, _) => Route::Linear,
                    ("MGH10", 0, Algorithm::GaussNewton) | ("BoxBOD", 0, Algorithm::LevenbergMarquardt) => Route::Other,
                    _ => Route::Start,
                };
                assert_eq!(route, expected, "{label}");
                assert!(fit.offset < 1e-14, "{label}: {:e}", fit.offset);
                let mut order: Vec<usize> = (0..fit.parameters.len()).collect();
                if name == "MGH17" && k == 0 {
                    // The same curve with its two exponentials exchanged, b2 with b3 and b4 with b5
                    // (in the order the formula names them: b1, b2, b4, b3, b5).
                    order = vec![0, 3, 4, 1, 2];
                }
                let s = (fit.sse / df).sqrt();
                let inverse = fit.linear.inverse();
                let mut least = digits(fit.sse, set.sse).min(digits(s, set.residual_sd));
                for (&own, (value, sd)) in order.iter().zip(&set.estimates) {
                    least = least.min(digits(fit.parameters[own], *value)).min(digits(s * inverse[own][own].sqrt(), *sd));
                }
                assert!(least >= 10.2, "{label}: {least:.1} digits");
            }
        }
    }
}

/// Bates and Watts's Puromycin (Nonlinear Regression Analysis and Its Applications, 1988, Appendix
/// 1, Table A1.3), treated cells: the profile limits meet SSE + t²·s² with the other parameter at
/// its best, worked out here from the curve's own closed form in θ1.
#[test]
fn profile_limits_meet_their_target() {
    let x = [0.02, 0.02, 0.06, 0.06, 0.11, 0.11, 0.22, 0.22, 0.56, 0.56, 1.10, 1.10];
    let y = [76.0, 47.0, 97.0, 107.0, 123.0, 139.0, 159.0, 152.0, 191.0, 201.0, 207.0, 200.0];
    let model = Formula::parse("a*x/(b + x)").unwrap().bind(&[vec!["x".to_owned()]]);
    let rows: Vec<Vec<f64>> = x.iter().map(|&v| vec![v]).collect();
    let problem = CurveProblem::new(&model, &rows, &y);
    let (fit, ..) = problem.fit(&[205.0, 0.08], Algorithm::GaussNewton, &[]).unwrap();
    let t = 2.228138851964939;
    let rise = t * t * fit.sse / 10.0;
    // With b held, a is linear: the least sum of squares is Σy² − (Σyf)²/Σf².
    let held = |b: f64| {
        let f: Vec<f64> = x.iter().map(|v| v / (b + v)).collect();
        let (yf, ff, yy) = f.iter().zip(&y).fold((0.0, 0.0, 0.0), |(yf, ff, yy), (f, y)| (yf + y * f, ff + f * f, yy + y * y));
        yy - yf * yf / ff
    };
    for side in [-1.0, 1.0] {
        let limit = problem.profile_limit(&fit, 1, side, rise).unwrap();
        assert!((held(limit) - fit.sse - rise).abs() < 1e-9 * rise, "{limit}");
        assert!(problem.profile_limit(&fit, 0, side, rise).is_some());
    }
}

/// Decay data too noisy to say how slow the decay may be: no upper limit on the level it falls to
/// leaves the sum of squares ever rising that far.
/// Past 60,000 rows times parameters the finish works in doubles: each data set given over and over
/// until it does so has the same estimates and limits, its sums as many times larger.
#[test]
fn many_rows_agree_with_few() {
    for (name, formula) in SETS.into_iter().filter(|(name, _)| ["Misra1a", "Rat42"].contains(name)) {
        let set = read(name, formula);
        let few = CurveProblem::new(&set.model, &set.rows, &set.y);
        let (fit, ..) = few.fit(&set.starts[1], Algorithm::GaussNewton, &[]).unwrap();
        let times = 60_000 / (set.y.len() * set.estimates.len()) + 1;
        let rows: Vec<Vec<f64>> = std::iter::repeat_n(&set.rows, times).flatten().cloned().collect();
        let y = set.y.repeat(times);
        let many = CurveProblem::new(&set.model, &rows, &y);
        let (whole, ..) = many.fit(&set.starts[1], Algorithm::GaussNewton, &[]).unwrap();
        assert!(digits(whole.sse / times as f64, fit.sse) >= 12.0, "{name}: {} and {}", whole.sse / times as f64, fit.sse);
        let rise = 4.0 * fit.sse / set.df;
        for k in 0..set.estimates.len() {
            assert!(digits(whole.parameters[k], fit.parameters[k]) >= 9.0, "{name}: {} and {}", whole.parameters[k], fit.parameters[k]);
            for side in [-1.0, 1.0] {
                let (own, same) = (few.profile_limit(&fit, k, side, rise), many.profile_limit(&whole, k, side, rise * times as f64));
                let agree = own.zip(same).map_or(own.is_none() && same.is_none(), |(a, b)| digits(a, b) >= 8.0);
                assert!(agree, "{name}, parameter {k}, side {side}: {own:?} and {same:?}");
            }
        }
    }
}

#[test]
fn says_when_there_is_no_limit() {
    let model = Formula::parse("a*(1 - exp(-b*x))").unwrap().bind(&[vec!["x".to_owned()]]);
    let rows: Vec<Vec<f64>> = (1..=6).map(|v| vec![f64::from(v)]).collect();
    let y = [1.1, 1.8, 3.2, 3.7, 5.3, 5.6];
    let problem = CurveProblem::new(&model, &rows, &y);
    let (fit, ..) = problem.fit(&[10.0, 0.1], Algorithm::GaussNewton, &[]).unwrap();
    let rise = 2.7764451051977934f64.powi(2) * fit.sse / 4.0;
    assert!(problem.profile_limit(&fit, 0, 1.0, rise).is_none());
    // Below, near 7.8, though the sum of squares is lower again past a level of 0 (0.776 at −10,
    // under the target's 1.082).
    let low = problem.profile_limit(&fit, 0, -1.0, rise).unwrap();
    assert!((7.7..7.9).contains(&low), "{low}");
}

/// Limits on the parameters, locked ones, and what cannot be fitted.
#[test]
fn keeps_limits_and_says_what_cannot_be() {
    let model = Formula::parse("a*(1 - exp(-b*x)) + c").unwrap().bind(&[vec!["x".to_owned()]]);
    let rows: Vec<Vec<f64>> = (0..10).map(|v| vec![f64::from(v)]).collect();
    let y: Vec<f64> = rows.iter().enumerate().map(|(i, r)| 5.0 * (1.0 - (-0.4 * r[0]).exp()) + 1.0 + [0.05, -0.04][i % 2]).collect();
    let mut problem = CurveProblem::new(&model, &rows, &y);
    problem.upper[0] = 4.0;
    let (fit, ..) = problem.fit(&[3.0, 0.3, 0.0], Algorithm::GaussNewton, &[]).unwrap();
    assert_eq!((fit.parameters[0], fit.at_limit[0], fit.free.len()), (4.0, 1, 2));
    problem.upper[0] = f64::INFINITY;
    (problem.lower[2], problem.upper[2]) = (1.0, 1.0);
    let (fit, ..) = problem.fit(&[3.0, 0.3, 1.0], Algorithm::LevenbergMarquardt, &[]).unwrap();
    assert_eq!((fit.parameters[2], fit.at_limit[2], fit.free.as_slice()), (1.0, 0, &[0, 1][..]));
    // Two parameters only ever used as their product.
    let model = Formula::parse("a*b*x + c").unwrap().bind(&[vec!["x".to_owned()]]);
    let problem = CurveProblem::new(&model, &rows, &y);
    assert_eq!(problem.fit(&[1.0, 1.0, 0.0], Algorithm::GaussNewton, &[]).unwrap_err(), FitProblem::Aliased(vec![0, 1]));
    // No value at x = 0.
    let model = Formula::parse("a + b*ln(x)").unwrap().bind(&[vec!["x".to_owned()]]);
    let problem = CurveProblem::new(&model, &rows, &y);
    assert_eq!(problem.fit(&[1.0, 1.0], Algorithm::GaussNewton, &[]).unwrap_err(), FitProblem::Undefined);
    let model = Formula::parse("a*(1 - exp(-b*x))").unwrap().bind(&[vec!["x".to_owned()]]);
    // Exactly on the curve.
    let y: Vec<f64> = rows.iter().map(|r| 5.0 * (1.0 - (-0.4 * r[0]).exp())).collect();
    let problem = CurveProblem::new(&model, &rows, &y);
    let (fit, ..) = problem.fit(&[4.0, 0.1], Algorithm::GaussNewton, &[]).unwrap();
    assert!(fit.sse == 0.0 && (fit.parameters[1] - 0.4).abs() < 1e-14);
}
