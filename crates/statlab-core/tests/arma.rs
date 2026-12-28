//! Seasonal ARMA's exact likelihood (`arma.rs`) where it can be written out by hand, its derivatives
//! against differences, and what its peak must satisfy. The engine's tests hold whole fits to
//! scripts/references/arima.py (the covariance matrix's own determinant at 50 digits).

use statlab_core::arma::{
    Criterion, Effort, Orders, Series, Space, evaluate, evaluate_exactly, inverse_roots, path, polish, search, step_down, step_up_plain,
};
use statlab_core::double_double::Dd;

fn series(values: &[f64], constant: bool) -> Series {
    Series::new(values.iter().map(|&x| Dd::new(x)).collect(), constant)
}

/// A seeded walk of small numbers.
fn numbers(seed: u64, n: usize) -> Vec<f64> {
    let mut state = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    let mut next = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as f64 / f64::from(1u32 << 31) - 0.5
    };
    let mut last = 0.0;
    (0..n)
        .map(|_| {
            last = 0.6 * last + next() + next();
            last
        })
        .collect()
}

fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance * b.abs().max(1.0), "{a} against {b}");
}

#[test]
fn small_models_by_hand() {
    let z = [0.7, -0.4, 1.1];
    // AR(1): S = (1 − φ²)z₁² + Σ(zₜ − φzₜ₋₁)², |Ω| = 1/(1 − φ²).
    let phi: f64 = 0.6;
    let s = (1.0 - phi * phi) * 0.49 + (-0.4 - phi * 0.7f64).powi(2) + (1.1f64 + phi * 0.4).powi(2);
    let v = evaluate(&Orders::plain(1, 0), &series(&z, false), &[phi], Space::Coefficients, Criterion::Likelihood, 0).unwrap();
    close(v.ss.to_f64(), s, 1e-15);
    close(v.log_det, -(1.0 - phi * phi).ln(), 1e-15);
    // MA(1) of two values: Ω = [[1 + θ², −θ], [−θ, 1 + θ²]], at θ = 1 too, on the unit circle.
    for theta in [0.35f64, -0.8, 1.0] {
        let (a, b) = (1.0 + theta * theta, -theta);
        let det = a * a - b * b;
        let s = (a * (0.49 + 0.16) - 2.0 * b * 0.7 * -0.4) / det;
        let v = evaluate(&Orders::plain(0, 1), &series(&z[..2], false), &[theta], Space::Coefficients, Criterion::Likelihood, 0).unwrap();
        close(v.ss.to_f64(), s, 1e-15);
        close(v.log_det, det.ln(), 1e-15);
        close(v.f, 2.0 * s.ln() + det.ln(), 1e-15);
    }
    // A seasonal AR(1) of lag 2 is two series of their own.
    let z = [0.7, -0.4, 1.1, 0.2, -0.9];
    let both = Orders { p: 0, sp: 1, q: 0, sq: 0, period: 2 };
    let whole = evaluate(&both, &series(&z, false), &[0.45], Space::Coefficients, Criterion::Likelihood, 0).unwrap();
    let part =
        |z: &[f64]| evaluate(&Orders::plain(1, 0), &series(z, false), &[0.45], Space::Coefficients, Criterion::Likelihood, 0).unwrap();
    let (odd, even) = (part(&[0.7, 1.1, -0.9]), part(&[-0.4, 0.2]));
    close(whole.ss.to_f64(), odd.ss.to_f64() + even.ss.to_f64(), 1e-15);
    close(whole.log_det, odd.log_det + even.log_det, 1e-15);
}

#[test]
fn partials_and_coefficients_there_and_back() {
    let partials = [0.7, -0.35, 0.99, -0.2, 0.05];
    let back = step_down(&step_up_plain(&partials)).unwrap();
    for (a, b) in back.iter().zip(&partials) {
        close(*a, *b, 1e-12);
    }
    // 1 − 1.2B + 0.2B² has a root at 1.
    assert!(step_down(&[1.2, -0.2]).is_none());
    assert!(step_down(&[f64::NAN]).is_none());
}

#[test]
fn derivatives_are_those_of_the_criterion() {
    let shapes = [
        Orders { p: 2, sp: 1, q: 1, sq: 1, period: 4 },
        Orders { p: 1, sp: 0, q: 2, sq: 0, period: 1 },
        Orders { p: 0, sp: 2, q: 1, sq: 1, period: 3 },
        Orders { p: 5, sp: 0, q: 5, sq: 0, period: 1 },
    ];
    for (i, orders) in shapes.iter().enumerate() {
        let k = orders.count();
        let data = series(&numbers(i as u64 + 1, 40), i % 2 == 0);
        let x: Vec<f64> = (0..k).map(|j| 0.7 * ((j * 7 + i * 3) as f64).sin()).collect();
        for criterion in [Criterion::Likelihood, Criterion::LeastSquares] {
            let at = |x: &[f64], order| evaluate_exactly(orders, &data, x, Space::Partials, criterion, order).unwrap();
            let (here, plain) = (at(&x, 2), evaluate(orders, &data, &x, Space::Partials, criterion, 2).unwrap());
            let step = 1e-5;
            for a in 0..k {
                let (mut up, mut down) = (x.clone(), x.clone());
                up[a] += step;
                down[a] -= step;
                let (up, down) = (at(&up, 1), at(&down, 1));
                close(here.gradient[a].to_f64(), (up.f - down.f) / (2.0 * step), 1e-6);
                close(plain.gradient[a].to_f64(), here.gradient[a].to_f64(), 1e-10);
                for b in 0..k {
                    let slope = (up.gradient[b] - down.gradient[b]).to_f64() / (2.0 * step);
                    close(here.hessian[a][b].to_f64(), slope, 1e-5);
                    close(plain.hessian[a][b].to_f64(), here.hessian[a][b].to_f64(), 1e-9);
                }
            }
        }
    }
}

#[test]
fn the_slope_vanishes_on_the_unit_circle() {
    // Turning a moving average's polynomial inside out (its last partial r to 1/r) leaves the
    // likelihood as it is, so the last partial has no slope at ±1 whatever the others are.
    let data = series(&numbers(9, 30), true);
    for x in [vec![1.0], vec![-1.0], vec![0.4, 1.0], vec![0.4, -1.0], vec![-0.7, 0.2, 1.0]] {
        let v = evaluate_exactly(&Orders::plain(0, x.len()), &data, &x, Space::Partials, Criterion::Likelihood, 1).unwrap();
        assert!(v.gradient[x.len() - 1].to_f64().abs() < 1e-20, "{x:?}: {:?}", v.gradient);
    }
}

#[test]
fn a_peak_has_no_slope_and_nothing_higher_about_it() {
    let effort = Effort { points: 100, starts: 8, work: u64::MAX };
    for seed in 1..=12u64 {
        let data = series(&numbers(seed, 30 + seed as usize * 3), seed % 3 != 0);
        let orders = [Orders::plain(1, 1), Orders::plain(2, 1), Orders { p: 1, sp: 0, q: 0, sq: 1, period: 4 }][seed as usize % 3];
        let found = search(&orders, &data, Criterion::Likelihood, &[], &|_| Vec::new(), effort);
        let fit = polish(&orders, &data, Criterion::Likelihood, &found.points[0]).unwrap();
        let v = evaluate_exactly(&orders, &data, &fit.partials, Space::Partials, Criterion::Likelihood, 1).unwrap();
        for (g, free) in v.gradient.iter().zip(&fit.free) {
            // A unit in x's last place moves the slope by about 1e-13.
            assert!(!free || g.to_f64().abs() < 1e-11, "{seed}: {}", g.to_f64());
        }
        for i in 0..orders.count() {
            for step in [1e-3, -1e-3, 0.05, -0.05] {
                let mut x = fit.partials.clone();
                x[i] += step;
                if x[i].abs() < 1.0 {
                    let f = evaluate(&orders, &data, &x, Space::Partials, Criterion::Likelihood, 0).unwrap().f;
                    assert!(f > fit.f, "{seed}: {f} below {}", fit.f);
                }
            }
        }
    }
}

#[test]
fn forecasts_of_an_ar1_by_hand() {
    let z = [0.7, -0.4, 1.1, 0.2, -0.9];
    let way = path(&Orders::plain(1, 0), &series(&z, true), &[0.45], 0.1).unwrap();
    close(way.errors[1].to_f64(), -0.4 - 0.1 - 0.45 * 0.6, 1e-15);
    close(way.variances[0], 1.0 / (1.0 - 0.45 * 0.45), 1e-15);
    let ahead = way.predictions(3);
    for (h, y) in ahead.iter().enumerate() {
        close(y.to_f64(), -0.45f64.powi(h as i32 + 1), 1e-15);
    }
    // 1, 1 + φ², 1 + φ² + φ⁴; and of the sums, 1 and 1 + (1 + φ)².
    let v = way.error_variances(3, &[]);
    close(v[2], 1.0 + 0.45f64.powi(2) + 0.45f64.powi(4), 1e-15);
    let v = way.error_variances(2, &[(1, 1.0)]);
    close(v[1], 1.0 + 1.45f64.powi(2), 1e-15);
}

#[test]
fn inverse_roots_of_known_polynomials() {
    // (1 − 0.5B)(1 + 0.8B) = 1 + 0.3B − 0.4B².
    let roots = inverse_roots(&[-0.3, 0.4]);
    close(roots[0].0, -0.8, 1e-15);
    close(roots[1].0, 0.5, 1e-15);
    // 1 − 0.81·B²·(−1): ±0.9i.
    let roots = inverse_roots(&[0.0, -0.81]);
    assert!(roots[0].0.abs() < 1e-14);
    close(roots[0].1.abs(), 0.9, 1e-14);
    assert_eq!(inverse_roots(&[0.0, 0.0]), vec![(0.0, 0.0); 2]);
    assert!(inverse_roots(&[]).is_empty());
}
