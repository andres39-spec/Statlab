# statlab-core

The numerical core of [StatLab](https://statlab.cc), a free statistics app for quality work that
runs in the browser: special functions, the 13 distributions, seeded random numbers, root finding,
quadrature and exact sums, in plain Rust with no `unsafe`, for native programs and WebAssembly alike.

Every function is held to reference values: mpmath at 30 digits, SciPy and NumPy (pinned versions),
and published tables. Tails keep their digits: p-values of 1e-50 come out with 15 of them, the
incomplete gamma function takes Temme's uniform expansion at large shapes (within 1e-14 out to
shapes of 10¹²), and the binomial and Poisson probabilities use Loader's saddle-point method.

```rust
use statlab_core::{distributions, fsum, scipy};

// Student's t: the 97.5th percentile with 10 degrees of freedom.
let t = scipy::t_quantile(0.975, 10.0);
assert!((t - 2.228138851986274).abs() < 1e-14);

// The standard normal's, and the probability below it.
let z = distributions::normal_inv(0.975, 0.0, 1.0).unwrap();
assert!((scipy::ndtr(z) - 0.975).abs() < 1e-15);

// Exact sums, as Python's math.fsum: ten 0.1s make exactly 1.
assert_eq!(fsum([0.1; 10]), 1.0);
```

What it has:

- `distributions`: density, cumulative probability and inverse of the normal, lognormal, exponential,
  Weibull, gamma, beta, uniform, t, chi-square, F, binomial, Poisson and integer distributions
  (missing values, `None`, where an answer would keep fewer than about 6 digits).
- `scipy`: what SciPy's special functions give the analyses: `ndtr`, `log_ndtr`, Student's t tail and
  quantile to 1e-14 out to a million degrees of freedom, the binomial and Poisson probabilities,
  unbiased skewness and kurtosis.
- `incomplete` and `temme`: the regularized incomplete gamma and beta functions and their inverses.
- `range`: the studentized range's distribution, upper tail and inverse, for Tukey's and
  Games-Howell's comparisons, within about 5e-15 of mpmath, small p-values included.
- `anom`: the exact critical values of the analysis of means (Nelson's h) for any α, number of levels
  and degrees of freedom, known σ included.
- `roots` (Brent's method, as SciPy's `brentq`), `quadrature` (Gauss-Legendre), `sum` (NumPy's pairwise
  sum, quantile and median, bit for bit), `pymath` (CPython's `lgamma` and `NormalDist().inv_cdf`),
  `moments` (means, standard deviations, least squares), `constants` (the control chart constants d2,
  d3 and c4) and `random` (xoshiro128**, value for value across platforms).

The API follows StatLab's needs and will change before 1.0. Parts translate code from SciPy, NumPy and
CPython: see NOTICE. Its tests live in the [repository](https://github.com/andres39-spec/Statlab), with
the reference files they read.

License: GNU AGPL version 3 only (AGPL-3.0-only), with the notices in NOTICE for the code it translates (BSD-3-Clause, PSF-2.0).
