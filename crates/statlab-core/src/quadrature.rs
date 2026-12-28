//! Quadrature as v1's Python does it: NumPy's evenly spaced grids (`np.arange`) and Gauss-Legendre
//! nodes and weights (`numpy.polynomial.legendre.leggauss`), for d2 and d3 (see `constants`).

/// `np.arange(start, stop, step)` for the finite grids v1 uses: ⌈(stop − start)/step⌉ values, the second
/// start + step and the k-th start + k·delta, delta being the second minus the first, as NumPy
/// fills them (so −12 + 3·0.1 is not quite what it gives for the fourth value).
pub fn arange(start: f64, stop: f64, step: f64) -> Vec<f64> {
    let length = ((stop - start) / step).ceil();
    if length.is_nan() || length <= 0.0 {
        return Vec::new();
    }
    let length = length as usize;
    let second = start + step;
    let delta = second - start;
    (0..length).map(|k| if k == 1 { second } else { start + k as f64 * delta }).collect()
}

/// The `n` Gauss-Legendre nodes on [−1, 1], ascending, and their weights: ∑ wᵢ f(xᵢ) is ∫ f
/// exactly for polynomials of degree up to 2n − 1. NumPy finds the nodes as a matrix's eigenvalues
/// and polishes them with a Newton step; here Newton's method on the Legendre recurrence takes each
/// node to within an ε of NumPy's, and the weights are 2 / ((1 − x²) P′ₙ(x)²), within 2e-13 of the
/// exact ones (NumPy's are 2e-12 off near the ends at n = 100).
pub fn leggauss(n: usize) -> (Vec<f64>, Vec<f64>) {
    let (mut nodes, mut weights) = (vec![0.0; n], vec![0.0; n]);
    let order = n as f64;
    // Pₙ(x) and P′ₙ(x), from (k + 1)Pₖ₊₁ = (2k + 1)x Pₖ − k Pₖ₋₁.
    let legendre = |x: f64| {
        let (mut p0, mut p1) = (1.0, x);
        for k in 1..n {
            let k = k as f64;
            (p0, p1) = (p1, ((2.0 * k + 1.0) * x * p1 - k * p0) / (k + 1.0));
        }
        let p = if n == 0 { 1.0 } else { p1 };
        (p, order * (x * p - p0) / (x * x - 1.0))
    };
    for i in 0..n.div_ceil(2) {
        // Start near the i-th largest node (Tricomi), and Newton until the step stops mattering.
        let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (order + 0.5)).cos();
        for _ in 0..100 {
            let (p, dp) = legendre(x);
            let step = p / dp;
            x -= step;
            if step.abs() <= f64::EPSILON * 1e-2 {
                break;
            }
        }
        if 2 * i + 1 == n {
            x = 0.0;
        }
        let dp = legendre(x).1;
        let w = 2.0 / ((1.0 - x * x) * dp * dp);
        (nodes[n - 1 - i], nodes[i]) = (x, -x);
        (weights[n - 1 - i], weights[i]) = (w, w);
    }
    (nodes, weights)
}
