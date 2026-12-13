"""
Reference values for StatLab's normality tests and graphical summary
(crates/statlab-engine/src/normality.rs and graphical_summary.rs).

For each dataset it writes the statistics computed from their definitions with
mpmath at 30 significant digits, after checking them against SciPy and
statsmodels where those have the same statistic:

- Anderson-Darling A² against a normal with the sample mean and standard
  deviation (statsmodels normal_ad), and its p-value from D'Agostino and
  Stephens (1986), Goodness-of-Fit Techniques, table 4.9.
- Ryan-Joiner R: the correlation between the ordered data and the normal scores
  Φ⁻¹((i − 3/8)/(n + 1/4)), tied values sharing the average rank (Ryan and
  Joiner, 1976).
- Kolmogorov-Smirnov D with estimated mean and standard deviation (Lilliefors,
  1967; statsmodels lilliefors).
- Skewness and kurtosis with the usual small-sample adjustments (SciPy with
  bias=False), t and chi-square intervals for the mean and standard deviation,
  and the median interval by nonlinear interpolation of order statistics
  (Hettmansperger and Sheather, 1986).

It also simulates the null distribution of each test statistic for a few sample
sizes (fixed seed), so the tests can check that a p-value of 0.05 means what it
says. The output is src/analyses/references/normality.json.

Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/normality.py > src/analyses/references/normality.json
"""
import json, re, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import stats
from statsmodels.stats.diagnostic import lilliefors, normal_ad

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]


def nist(name):
    text = (ROOT / 'src/analyses/references/nist' / f'{name}.dat').read_text()
    first, last = map(int, re.search(r'Data\s+: lines\s+(\d+) to\s+(\d+)', text).groups())
    return [float(line) for line in text.splitlines()[first - 1:last]]


def generated(seed, n, kind, decimals):
    rng = np.random.default_rng(seed)
    x = {'normal': lambda: rng.normal(25.0, 0.02, n), 'exponential': lambda: rng.exponential(3.0, n) + 10, 'uniform': lambda: rng.uniform(0, 1, n)}[kind]()
    return [round(float(v), decimals) for v in x]


DATASETS = {
    # NIST StRD univariate data (public domain): Michelson's speed of light and the Lew beam deflections.
    'michelson': nist('Michelso'),
    'lew': nist('Lew'),
    # Made up for the tests, rounded as a gauge would record them.
    'shaft': generated(20261203, 25, 'normal', 3),
    'skewed': generated(7, 40, 'exponential', 2),
    'flat': generated(11, 60, 'uniform', 3),
    'five': [9.8, 10.1, 10.0, 10.3, 9.9],
    'ties': [5, 5, 5, 6, 6, 6, 6, 7, 7, 7, 8, 4, 4, 5, 6, 6, 7, 5, 6, 6],
}

ncdf = lambda z: mp.ncdf(z)
ninv = lambda p: mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)


def moments(x):
    n = len(x)
    xs = [mp.mpf(v) for v in x]
    mean = mp.fsum(xs) / n
    ss = mp.fsum((v - mean) ** 2 for v in xs)
    sd = mp.sqrt(ss / (n - 1))
    return xs, mean, sd


def ad_pvalue(a2, n):
    a = a2 * (1 + mp.mpf(0.75) / n + mp.mpf(2.25) / n ** 2)
    if a >= 0.6:
        p = mp.exp(1.2937 - 5.709 * a + 0.0186 * a ** 2)
    elif a > 0.34:
        p = mp.exp(0.9177 - 4.279 * a - 1.38 * a ** 2)
    elif a > 0.2:
        p = 1 - mp.exp(-8.318 + 42.796 * a - 59.938 * a ** 2)
    else:
        p = 1 - mp.exp(-13.436 + 101.14 * a - 223.73 * a ** 2)
    return a, p


def anderson_darling(x):
    xs, mean, sd = moments(x)
    n = len(xs)
    u = sorted(ncdf((v - mean) / sd) for v in xs)
    s = mp.fsum((2 * i - 1) * (mp.log(u[i - 1]) + mp.log(1 - u[n - i])) for i in range(1, n + 1))
    a2 = -n - s / n
    adjusted, p = ad_pvalue(a2, n)
    return a2, adjusted, p


def ryan_joiner(x):
    n = len(x)
    xs = sorted(mp.mpf(v) for v in x)
    # Tied values share the average of their ranks.
    ranks = [mp.mpf(sum(j + 1 for j in range(n) if xs[j] == v)) / sum(1 for u in xs if u == v) for v in xs]
    b = [ninv((r - mp.mpf(3) / 8) / (n + mp.mpf(1) / 4)) for r in ranks]
    mx, mb = mp.fsum(xs) / n, mp.fsum(b) / n
    sxy = mp.fsum((u - mx) * (v - mb) for u, v in zip(xs, b))
    return sxy / mp.sqrt(mp.fsum((u - mx) ** 2 for u in xs) * mp.fsum((v - mb) ** 2 for v in b))


def kolmogorov_smirnov(x):
    xs, mean, sd = moments(x)
    n = len(xs)
    f = [ncdf((v - mean) / sd) for v in sorted(xs)]
    plus = max(mp.mpf(i) / n - f[i - 1] for i in range(1, n + 1))
    minus = max(f[i - 1] - mp.mpf(i - 1) / n for i in range(1, n + 1))
    return max(plus, minus)


def binom_le(k, n):
    """P(B <= k) for B ~ Binomial(n, 1/2)."""
    return mp.fsum(mp.binomial(n, j) for j in range(0, k + 1)) / mp.mpf(2) ** n if k >= 0 else mp.mpf(0)


def median_interval(x, confidence):
    """Hettmansperger-Sheather nonlinear interpolation; None when even the extremes cover less."""
    n = len(x)
    xs = sorted(mp.mpf(v) for v in x)
    coverage = lambda d: 1 - 2 * binom_le(d - 1, n)  # of [x_(d), x_(n-d+1)]
    g = mp.mpf(confidence)
    if coverage(1) < g:
        return None
    d = 1
    while d + 1 <= n // 2 and coverage(d + 1) >= g:
        d += 1
    gd, gd1 = coverage(d), coverage(d + 1)
    i = (gd - g) / (gd - gd1)
    lam = (n - d) * i / (d + (n - 2 * d) * i)
    lo = (1 - lam) * xs[d - 1] + lam * xs[d]
    hi = (1 - lam) * xs[n - d] + lam * xs[n - d - 1]
    return [lo, hi], d, gd


def summary(x, confidence=0.95):
    xs, mean, sd = moments(x)
    n = len(xs)
    m2 = mp.fsum((v - mean) ** 2 for v in xs) / n
    m3 = mp.fsum((v - mean) ** 3 for v in xs) / n
    m4 = mp.fsum((v - mean) ** 4 for v in xs) / n
    g1 = m3 / m2 ** mp.mpf(1.5)
    skew = g1 * mp.sqrt(n * (n - 1)) / (n - 2)
    g2 = m4 / m2 ** 2 - 3
    kurt = ((n + 1) * g2 + 6) * (n - 1) / ((n - 2) * (n - 3))
    alpha = 1 - mp.mpf(confidence)
    t = mp.mpf(stats.t.ppf(1 - float(alpha) / 2, n - 1))
    # Refine the SciPy quantiles to full precision with mpmath.
    tcdf = lambda q: 1 - mp.betainc(mp.mpf(n - 1) / 2, mp.mpf(1) / 2, 0, (n - 1) / (n - 1 + q * q), regularized=True) / 2
    t = mp.findroot(lambda q: tcdf(q) - (1 - alpha / 2), t)
    ccdf = lambda q: mp.gammainc(mp.mpf(n - 1) / 2, 0, q / 2, regularized=True)
    lo_chi = mp.findroot(lambda q: ccdf(q) - alpha / 2, mp.mpf(stats.chi2.ppf(float(alpha) / 2, n - 1)))
    hi_chi = mp.findroot(lambda q: ccdf(q) - (1 - alpha / 2), mp.mpf(stats.chi2.ppf(1 - float(alpha) / 2, n - 1)))
    se = sd / mp.sqrt(n)
    med = median_interval(x, confidence)
    return {
        'variance': sd ** 2,
        'skewness': skew,
        'kurtosis': kurt,
        'ciMean': [mean - t * se, mean + t * se],
        'ciStdev': [sd * mp.sqrt((n - 1) / hi_chi), sd * mp.sqrt((n - 1) / lo_chi)],
        'ciMedian': med[0] if med else None,
        'ciMedianOrder': med[1] if med else None,
        'ciMedianCoverage': med[2] if med else None,
    }


def num(v):
    if v is None:
        return None
    if isinstance(v, list):
        return [num(u) for u in v]
    return float(mp.nstr(v, 17)) if isinstance(v, mp.mpf) else v


def close(a, b, rel=1e-9, what=''):
    a, b = float(a), float(b)
    if abs(a - b) > rel * max(1.0, abs(b)):
        sys.exit(f'{what}: {a} vs {b}')


cases = {}
for name, x in DATASETS.items():
    arr = np.array(x)
    xs, mean, sd = moments(x)
    a2, adjusted, ad_p = anderson_darling(x)
    r = ryan_joiner(x)
    d = kolmogorov_smirnov(x)
    s = summary(x)
    # Cross-checks against SciPy and statsmodels.
    sm_a2, sm_p = normal_ad(arr)
    close(a2, sm_a2, 1e-9, f'{name} A²')
    close(ad_p, sm_p, 1e-9, f'{name} AD p')
    scores = stats.norm.ppf((stats.rankdata(np.sort(arr), method='average') - 0.375) / (len(x) + 0.25))
    close(r, np.corrcoef(np.sort(arr), scores)[0, 1], 1e-9, f'{name} R')
    close(d, lilliefors(arr, dist='norm', pvalmethod='approx')[0], 1e-9, f'{name} D')
    close(s['skewness'], stats.skew(arr, bias=False), 1e-9, f'{name} skew')
    close(s['kurtosis'], stats.kurtosis(arr, bias=False), 1e-9, f'{name} kurt')
    close(s['variance'], np.var(arr, ddof=1), 1e-9, f'{name} var')
    q1, q2, q3 = np.quantile(arr, [0.25, 0.5, 0.75], method='weibull')
    cases[name] = {
        'values': x,
        'n': len(x),
        'mean': num(mean),
        'stdev': num(sd),
        'ad': {'a2': num(a2), 'adjusted': num(adjusted), 'p': num(ad_p)},
        'rj': {'r': num(r)},
        'ks': {'d': num(d)},
        'quartiles': [float(q1), float(q2), float(q3)],
        **{k: num(v) for k, v in s.items()},
    }


def simulate(n, reps, rng):
    """Null distributions of A² (unadjusted), R and D for normal samples of size n."""
    z = rng.standard_normal((reps, n))
    z.sort(axis=1)
    mean = z.mean(axis=1, keepdims=True)
    sd = z.std(axis=1, ddof=1, keepdims=True)
    u = stats.norm.cdf((z - mean) / sd)
    i = np.arange(1, n + 1)
    a2 = -n - np.sum((2 * i - 1) * (np.log(u) + np.log(1 - u[:, ::-1])), axis=1) / n
    b = stats.norm.ppf((i - 0.375) / (n + 0.25))
    bc = b - b.mean()
    r = np.sum((z - mean) * bc, axis=1) / np.sqrt(np.sum((z - mean) ** 2, axis=1) * np.sum(bc ** 2))
    d = np.maximum((i / n - u).max(axis=1), (u - (i - 1) / n).max(axis=1))
    return a2, r, d


rng = np.random.default_rng(20261203)
simulated = {}
for n, reps in [(10, 200_000), (20, 200_000), (50, 200_000), (100, 200_000), (500, 40_000)]:
    a2, r, d = simulate(n, reps, rng)
    star = d * (np.sqrt(n) - 0.01 + 0.85 / np.sqrt(n))
    simulated[str(n)] = {
        'reps': reps,
        # Values beyond which a test rejects at 10%, 5% and 1%: large A² and D, small R.
        'a2': [float(np.quantile(a2, 1 - a)) for a in (0.10, 0.05, 0.01)],
        'r': [float(np.quantile(r, a)) for a in (0.10, 0.05, 0.01)],
        'd': [float(np.quantile(d, 1 - a)) for a in (0.10, 0.05, 0.01)],
        # Stephens' modified D* at 15%, 10%, 5%, 2.5% and 1% (his table: 0.775, 0.819, 0.895, 0.955, 1.035).
        'dStar': [float(np.quantile(star, 1 - a)) for a in (0.15, 0.10, 0.05, 0.025, 0.01)],
    }

json.dump(
    {
        'source': 'scripts/references/normality.py (mpmath 30 digits, checked against SciPy and statsmodels; simulated critical values, seed 20261203)',
        'confidence': 0.95,
        'cases': cases,
        'simulated': simulated,
    },
    sys.stdout,
    indent=1,
)
print()
