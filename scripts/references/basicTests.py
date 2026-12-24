"""
Reference values for StatLab's tests of proportions, Poisson rates and
variances: Stat › Basic Statistics › 1 Proportion, 2 Proportions, 1-Sample
Poisson Rate, 2-Sample Poisson Rate, 1 Variance and 2 Variances
(crates/statlab-engine/src/basic_tests.rs).

Each case is worked out from the methods common quality software's help
documents, from their published sources, with mpmath at 30 significant digits:

- 1 Proportion: the exact method is the adjusted Blaker interval and test
  (Klaschka and Reiczigel, 2021, Computational Statistics 36, 1775-1790) for a
  two-sided alternative and Clopper-Pearson's bound with the exact tail for a
  one-sided one; and the Wilson score, Agresti-Coull and Wald (normal
  approximation) intervals with the score test (Agresti-Coull's p-value by
  inverting its interval). Blaker's acceptability counts the other tail's
  outcomes whose tail is no more than the observed tail, ties included, as
  Blaker's P(γ(X) ≤ γ(x)) counts them.
- 2 Proportions: the normal approximation's interval and test, with separate
  or pooled estimates, and Fisher's exact test summed outward from the mode
  of the hypergeometric distribution (the other tail starts at the first
  count no more probable than the observed one, ties included, as R and
  SciPy count them).
- 1-Sample Poisson Rate: the exact test (the likelihood ratio's two tails for
  a two-sided alternative) and Garwood's chi-square interval, or the normal
  approximation.
- 2-Sample Poisson Rate: the normal approximation's interval and test, with
  separate or pooled rates, and the exact conditional binomial test of equal
  rates.
- 1 Variance: the chi-square interval and test, and Bonett's interval and its
  p-value (2006, Computational Statistics & Data Analysis 50, 775-782), whose
  kurtosis uses a mean trimmed of n/(2√(n − 4)) values at each end, the
  fraction of the last one too.
- 2 Variances: Bonett's interval and test of the ratio of standard deviations
  (with the equalizer constant of unbalanced designs), Levene's test on
  absolute deviations from the medians with its interval, and the F test.

The worked examples are StatLab's own counts, each checked against an
independent computation in double precision:

- 1 Proportion (61 parts out of 1,200 against a claimed 4%): the adjusted
  Blaker p-value against Blaker's (2000) acceptability summed term by term
  with SciPy's binomial probabilities; 2 Proportions (412 of 450 against 368
  of 430): the normal interval and Z from their formulas in floats and
  Fisher's test against SciPy's `fisher_exact`; 1-Sample Poisson Rate (214
  complaints in 26 weeks against a rate above 7): Garwood's bound from SciPy's
  chi-square quantile and the exact tail from its Poisson distribution;
  2-Sample Poisson Rate (4,862 and 5,105 calls in 30 days each): the normal
  interval and Z in floats and the conditional test against SciPy's
  `binomtest`.
- NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.8 (the
  chi-square test of the variance of the gear diameters, GEAR.DAT, against
  0.01: T = 0.3903 with 99 degrees of freedom) and section 1.3.5.9 (the F test
  of the two batches of ceramic strength, JAHANMI2.DAT: standard deviations
  65.54909 and 61.85425, F = 1.123037).

Each case is checked against SciPy where SciPy has the method.

The output is src/analyses/references/basic-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/basicTests.py > src/analyses/references/basic-tests.json
"""
import json, math, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
TINY = mp.mpf(10) ** -300


def handbook(name, skip, column, where=None):
    """A column of an e-Handbook data file after its description, optionally where another column has a value."""
    rows = [line.split() for line in (ROOT / 'src/analyses/references/nist' / name).read_text().splitlines()[skip:]]
    rows = [row for row in rows if len(row) > column]
    return [float(row[column]) for row in rows if where is None or float(row[where[0]]) == where[1]]


GEAR = handbook('GEAR.DAT', 25, 0)
CERAMIC_1 = handbook('JAHANMI2.DAT', 50, 4, (13, 1))
CERAMIC_2 = handbook('JAHANMI2.DAT', 50, 4, (13, 2))
# Made up for the tests.
DEFECTS = ['ok', 'bad', 'ok', 'ok', None, 'bad', 'ok', 'ok', 'ok', 'bad', 'ok', 'ok']
COUNTS_1 = [3, 5, 2, 4, None, 6, 3, 4, 2, 5]
COUNTS_2 = [7, 4, 6, 8, 5, 9, 6, 7]
SHORT_1 = [10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4, 11.3, 9.1]
SHORT_2 = [9.6, 9.9, 9.4, 9.8, 10.0, 9.7, 9.95]
WIDE = [1000, 2000, 3000, 4000, 5000.5]
NARROW = [1, 2, 3, 4, 5.1]
PAIR = [1.0, 3.0]
TRIPLE = [2.0, 5.0, 9.0]
# Fourteen values against eight that vary in their ninth decimal: one variance about 10¹⁸ times the
# other, so Bonett's root lies within 10⁻¹⁶ of the smaller size, 8.
VAST = [1.2, 3.4, 2.2, 5.1, 4.0, 2.7, 3.3, 1.9, 1.2, 3.4, 2.2, 5.1, 4.0, 2.7]
SLIGHT = [7.000000001, 6.999999998, 7.000000002, 7.0, 6.999999999, 7.000000003, 6.999999997, 7.000000001]


def num(value):
    return None if value is None else float(value)


def close(a, b, tolerance=1e-12):
    return a is None and b is None or abs(float(a) - float(b)) <= tolerance * max(1.0, abs(float(b)))


def printed(ours, published, digits):
    """Whether a value agrees with one a source prints to `digits` significant digits."""
    return abs(ours - published) <= 10 ** (mp.floor(mp.log10(abs(published))) - digits + 1) / 2


def decimals(ours, published, places):
    """Whether a value rounds to one a source prints to `places` decimals."""
    return abs(ours - published) <= mp.mpf(10) ** -places / 2 * (1 + mp.mpf(10) ** -9)


def z_upper(z):
    return mp.ncdf(-z)


def z_quantile(p):
    return mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)


def z_upper_quantile(gamma):
    """The z with P(Z > z) = γ, accurate however small γ is."""
    gamma = mp.mpf(gamma)
    if gamma > mp.mpf('1e-10'):
        return -z_quantile(gamma)
    return mp.findroot(lambda z: mp.log(mp.ncdf(-z)) - mp.log(gamma), mp.sqrt(-2 * mp.log(gamma)))


def level_reaching(g, smallest):
    """The one-sided level γ in (smallest, 1/2) at which g, rising with γ, reaches 0 (solved in
    ln γ), or 0 when g is above 0 already at the smallest level."""
    if g(smallest) >= 0:
        return mp.mpf(0)
    return mp.exp(root(lambda u: g(mp.exp(u)), mp.log(smallest), mp.log(mp.mpf('0.5'))))


def tails(upper, statistic, alternative):
    """The p-value of a statistic with a symmetric distribution whose upper tail is `upper`; each
    tail is taken directly, never as 1 minus the other, so a tiny one keeps its digits."""
    if alternative == 'less':
        return upper(-statistic)
    if alternative == 'greater':
        return upper(statistic)
    return min(1, 2 * upper(abs(statistic)))


def one_sided_pair(alpha_l, alpha_u, alternative):
    """The p-value from the levels at which each end of an interval reaches the hypothesized value."""
    if alternative == 'greater':
        return alpha_l if alpha_l < mp.mpf('0.5') or alpha_u == mp.mpf('0.5') else 1 - alpha_u
    if alternative == 'less':
        return alpha_u if alpha_u < mp.mpf('0.5') or alpha_l == mp.mpf('0.5') else 1 - alpha_l
    return min(1, 2 * min(alpha_l, alpha_u))


def root(f, a, b):
    """The root of f between a and b, where f changes sign, by bisection to mpmath's precision."""
    fa = f(a)
    for _ in range(200):
        m = (a + b) / 2
        if m == a or m == b:
            break
        fm = f(m)
        if (fm < 0) == (fa < 0):
            a, fa = m, fm
        else:
            b = m
    return (a + b) / 2


# ---- Distributions -----------------------------------------------------------------------------

def binom_le(k, n, p):
    """P(X <= k) for X binomial(n, p)."""
    if k < 0:
        return mp.mpf(0)
    if k >= n:
        return mp.mpf(1)
    return mp.betainc(n - k, k + 1, 0, 1 - p, regularized=True)


def binom_ge(k, n, p):
    """P(X >= k)."""
    if k <= 0:
        return mp.mpf(1)
    if k > n:
        return mp.mpf(0)
    return mp.betainc(k, n - k + 1, 0, p, regularized=True)


def beta_quantile(q, a, b):
    """The x with I_x(a, b) = q."""
    return root(lambda x: mp.betainc(a, b, 0, x, regularized=True) - q, mp.mpf(0), mp.mpf(1))


# mpmath's series for the incomplete gamma function stop converging at shapes near 1e12; past 1e8 the
# regularized integrals are taken by quadrature over 60 standard deviations about the density's peak.
LARGE_SHAPE = 10 ** 8


def gamma_window(a, lo, hi):
    """∫ t^(a−1) e^(−t) dt / Γ(a) from lo to hi."""
    log_gamma = mp.loggamma(a)
    return mp.quad(lambda t: mp.exp((a - 1) * mp.log(t) - t - log_gamma), mp.linspace(lo, hi, 61))


def gamma_lower(a, x):
    """P(a, x), the regularized lower incomplete gamma function."""
    if a < LARGE_SHAPE:
        return mp.gammainc(a, 0, x, regularized=True)
    lo = max(mp.mpf(0), min(x, a - 1) - 60 * mp.sqrt(a))
    return gamma_window(a, lo, x) if x > lo else mp.mpf(0)


def gamma_upper(a, x):
    """Q(a, x), the regularized upper incomplete gamma function, taken directly."""
    if a < LARGE_SHAPE:
        return mp.gammainc(a, x, mp.inf, regularized=True)
    return gamma_window(a, x, max(x, a - 1) + 60 * mp.sqrt(a))


def poisson_le(k, mean):
    if k < 0:
        return mp.mpf(0)
    return gamma_upper(k + 1, mean)


def poisson_ge(k, mean):
    """P(X >= k), taken directly."""
    if k <= 0:
        return mp.mpf(1)
    return gamma_lower(k, mean)


def chi2_le(x, df):
    return gamma_lower(mp.mpf(df) / 2, x / 2)


def chi2_ge(x, df):
    return gamma_upper(mp.mpf(df) / 2, x / 2)


def f_ge(x, d1, d2):
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d1 * x + d2), regularized=True)


def chi2_quantile(q, df):
    """The x with P(χ² <= x) = q."""
    high = mp.mpf(df) + 50 * mp.sqrt(df) + 100
    return root(lambda x: chi2_le(x, df) - q, mp.mpf(0), high)


def f_le(x, d1, d2):
    return mp.betainc(mp.mpf(d1) / 2, mp.mpf(d2) / 2, 0, d1 * x / (d1 * x + d2), regularized=True)


def f_quantile(q, d1, d2):
    y = beta_quantile(q, mp.mpf(d1) / 2, mp.mpf(d2) / 2)
    return d2 * y / (d1 * (1 - y))


def t_upper(t, nu):
    tail = mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def t_quantile(q, nu):
    return root(lambda t: (1 - t_upper(t, nu)) - q, mp.mpf(-1e6), mp.mpf(1e6))


# ---- 1 Proportion ------------------------------------------------------------------------------

def at_most(a, b):
    """a <= b, counting values within 1e-20 of each other as equal (a tie)."""
    return a <= b * (1 + mp.mpf(10) ** -20)


def blaker_acceptability(x, n, p):
    """The adjusted ("unimodal") Blaker acceptability of p for x events in n trials."""
    if p > mp.mpf(x) / n:
        x, p = n - x, 1 - p
    p1 = binom_ge(x, n, p)
    # q1: the largest count whose lower tail is no more than the observed upper tail.
    q1 = -1
    while q1 + 1 < x and at_most(binom_le(q1 + 1, n, p), p1):
        q1 += 1
    acceptability = min(p1 + binom_le(q1, n, p), 1)
    if q1 >= 0 and p > 0:
        star = root(lambda t: binom_ge(x, n, t) - binom_le(q1, n, t), mp.mpf(0), p)
        acceptability = max(acceptability, min(2 * binom_ge(x, n, star), 1))
    return acceptability


def blaker_lower(x, n, alpha):
    """The lower limit of the adjusted Blaker interval: where the acceptability rises past α."""
    if x == 0:
        return mp.mpf(0)
    low, high = beta_quantile(alpha / 2, x, n - x + 1), mp.mpf(x) / n
    for _ in range(110):
        mid = (low + high) / 2
        if blaker_acceptability(x, n, mid) > alpha:
            high = mid
        else:
            low = mid
    return (low + high) / 2


def one_proportion(events, trials, hypothesized, alternative, level, method):
    x, n = events, trials
    alpha = 1 - mp.mpf(level)
    phat = mp.mpf(x) / n
    p0 = None if hypothesized is None else mp.mpf(hypothesized)
    gamma = alpha / 2 if alternative == 'not-equal' else alpha
    z = z_quantile(1 - gamma)
    statistic = p = None
    if method == 'exact':
        if alternative == 'not-equal':
            lower, upper = blaker_lower(x, n, alpha), 1 - blaker_lower(n - x, n, alpha)
            if p0 is not None:
                p = blaker_acceptability(x, n, p0)
        else:
            lower = mp.mpf(0) if x == 0 else beta_quantile(alpha, x, n - x + 1)
            upper = mp.mpf(1) if x == n else beta_quantile(1 - alpha, x + 1, n - x)
            if p0 is not None:
                p = binom_ge(x, n, p0) if alternative == 'greater' else binom_le(x, n, p0)
    else:
        def wilson(z):
            centre = (phat + z * z / (2 * n)) / (1 + z * z / n)
            half = z * mp.sqrt(phat * (1 - phat) / n + z * z / (4 * n * n)) / (1 + z * z / n)
            return centre - half, centre + half

        def agresti_coull(z):
            nt = n + z * z
            pt = (x + z * z / 2) / nt
            half = z * mp.sqrt(pt * (1 - pt) / nt)
            return max(pt - half, mp.mpf(0)), min(pt + half, mp.mpf(1))

        def wald(z):
            half = z * mp.sqrt(phat * (1 - phat) / n)
            return max(phat - half, mp.mpf(0)), min(phat + half, mp.mpf(1))

        ends = {'wilson': wilson, 'agresti-coull': agresti_coull, 'normal': wald}[method]
        lower, upper = ends(z)
        if x == 0:
            lower = mp.mpf(0)
        if x == n:
            upper = mp.mpf(1)
        if p0 is not None:
            if method == 'agresti-coull':
                # α_L: the one-sided level whose lower end reaches p0 (p0 below p̂), α_U the
                # upper end's; on the other side of p̂ each is 1/2.
                def reaching(side, sign):
                    return level_reaching(lambda gamma: sign * (agresti_coull(z_upper_quantile(gamma))[side] - p0), TINY)
                alpha_l = reaching(0, 1) if p0 < phat else mp.mpf('0.5')
                alpha_u = reaching(1, -1) if p0 > phat else mp.mpf('0.5')
                p = one_sided_pair(alpha_l, alpha_u, alternative)
            else:
                statistic = (phat - p0) / mp.sqrt(p0 * (1 - p0) / n)
                p = tails(z_upper, statistic, alternative)
    if alternative == 'less':
        lower = None
    elif alternative == 'greater':
        upper = None
    return {'N': n, 'events': x, 'proportion': num(phat), 'lower': num(lower), 'upper': num(upper), 'statistic': num(statistic), 'p': num(p)}


# ---- 2 Proportions -----------------------------------------------------------------------------

def fisher(x1, n1, x2, n2, alternative):
    """Fisher's exact test, summed outward from the hypergeometric distribution's mode."""
    total, events = n1 + n2, x1 + x2
    low, high = max(0, events - n2), min(n1, events)
    f = {k: mp.binomial(events, k) * mp.binomial(total - events, n1 - k) / mp.binomial(total, n1) for k in range(low, high + 1)}
    F = lambda k: mp.fsum(f[j] for j in range(low, min(k, high) + 1)) if k >= low else mp.mpf(0)
    G = lambda k: mp.fsum(f[j] for j in range(max(k, low), high + 1)) if k <= high else mp.mpf(0)
    if alternative == 'less':
        return F(x1)
    if alternative == 'greater':
        return G(x1)
    mode = max(range(low, high + 1), key=lambda k: f[k])
    if at_most(f[mode], f[x1]):
        return mp.mpf(1)
    if x1 < mode:
        y = next((k for k in range(mode + 1, high + 1) if at_most(f[k], f[x1])), None)
        return min(1, F(x1) + (G(y) if y is not None else 0))
    y = next((k for k in range(mode - 1, low - 1, -1) if at_most(f[k], f[x1])), None)
    return min(1, G(x1) + (F(y) if y is not None else 0))


def two_proportions(first, second, hypothesized, alternative, level, pooled):
    (x1, n1), (x2, n2) = first, second
    p1, p2 = mp.mpf(x1) / n1, mp.mpf(x2) / n2
    d0 = mp.mpf(hypothesized)
    alpha = 1 - mp.mpf(level)
    difference = p1 - p2
    se = mp.sqrt(p1 * (1 - p1) / n1 + p2 * (1 - p2) / n2)
    if alternative == 'not-equal':
        half = z_quantile(1 - alpha / 2) * se
        lower, upper = difference - half, difference + half
    else:
        half = z_quantile(1 - alpha) * se
        lower, upper = (None, difference + half) if alternative == 'less' else (difference - half, None)
    if pooled:
        pool = mp.mpf(x1 + x2) / (n1 + n2)
        statistic = difference / mp.sqrt(pool * (1 - pool) * (mp.mpf(1) / n1 + mp.mpf(1) / n2))
    else:
        statistic = (difference - d0) / se
    return {
        'first': {'N': n1, 'events': x1, 'proportion': num(p1)}, 'second': {'N': n2, 'events': x2, 'proportion': num(p2)},
        'difference': num(difference), 'lower': num(lower), 'upper': num(upper), 'statistic': num(statistic),
        'p': num(tails(z_upper, statistic, alternative)),
        'fisher': num(fisher(x1, n1, x2, n2, alternative)) if hypothesized == 0 else None,
    }


# ---- Poisson rates -----------------------------------------------------------------------------

def one_poisson(total, n, length, hypothesized, alternative, level, method):
    s, t = total, mp.mpf(length)
    alpha = 1 - mp.mpf(level)
    rate = mp.mpf(s) / (n * t)
    gamma = alpha / 2 if alternative == 'not-equal' else alpha
    if method == 'exact':
        lower = mp.mpf(0) if s == 0 else chi2_quantile(gamma, 2 * s) / (2 * n * t)
        upper = chi2_quantile(1 - gamma, 2 * s + 2) / (2 * n * t)
    else:
        half = z_quantile(1 - gamma) * mp.sqrt(rate / (n * t))
        lower, upper = rate - half, rate + half
    statistic = p = None
    if hypothesized is not None:
        mean = n * mp.mpf(hypothesized) * t
        if method == 'exact':
            if alternative == 'greater':
                p = poisson_ge(s, mean)
            elif alternative == 'less':
                p = poisson_le(s, mean)
            elif s == mean:
                p = mp.mpf(1)
            elif s > mp.e * mean:
                p = poisson_ge(s, mean)
            else:
                # ln G(y) = y ln(y/(e·mean)) + mean, written so that it keeps its digits near the mean.
                log_g = lambda y: mean * ((y / mean) * mp.log1p((y - mean) / mean) - (y - mean) / mean) if y > 0 else mean
                target = log_g(s)
                if s < mean:
                    y = root(lambda y: log_g(y) - target, mean, mp.e * mean)
                    p = poisson_le(s, mean) + poisson_ge(mp.ceil(y), mean)
                else:
                    y = root(lambda y: target - log_g(y), mp.mpf(0), mean)
                    p = poisson_le(mp.floor(y), mean) + poisson_ge(s, mean)
                p = min(p, 1)
        else:
            statistic = (rate - mp.mpf(hypothesized)) / mp.sqrt(mp.mpf(hypothesized) / (n * t))
            p = tails(z_upper, statistic, alternative)
    if alternative == 'less':
        lower = None
    elif alternative == 'greater':
        upper = None
    return {'N': n, 'total': s, 'rate': num(rate), 'mean': num(mp.mpf(s) / n), 'lower': num(lower), 'upper': num(upper),
            'statistic': num(statistic), 'p': num(p)}


def two_poisson(first, second, length, hypothesized, alternative, level, pooled):
    (s, m), (u, n) = first, second
    t = mp.mpf(length)
    alpha = 1 - mp.mpf(level)
    rx, ry = mp.mpf(s) / (m * t), mp.mpf(u) / (n * t)
    difference = rx - ry
    se = mp.sqrt(rx / (m * t) + ry / (n * t))
    if alternative == 'not-equal':
        half = z_quantile(1 - alpha / 2) * se
        lower, upper = difference - half, difference + half
    else:
        half = z_quantile(1 - alpha) * se
        lower, upper = (None, difference + half) if alternative == 'less' else (difference - half, None)
    if pooled:
        pool = mp.mpf(s + u) / ((m + n) * t)
        statistic = difference / mp.sqrt(pool * (1 / (m * t) + 1 / (n * t)))
    else:
        statistic = (difference - mp.mpf(hypothesized)) / se
    exact = None
    if hypothesized == 0:
        w, p0 = s + u, mp.mpf(m) / (m + n)
        below, above = binom_le(s, w, p0), binom_ge(s, w, p0)
        exact = {'less': below, 'greater': above}.get(alternative, min(1, 2 * min(below, above)) if min(below, above) <= mp.mpf('0.5') else mp.mpf(1))
    rates = lambda total, size, rate: {'N': size, 'total': total, 'rate': num(rate), 'mean': num(mp.mpf(total) / size)}
    return {
        'first': rates(s, m, rx), 'second': rates(u, n, ry), 'difference': num(difference), 'lower': num(lower), 'upper': num(upper),
        'statistic': num(statistic), 'p': num(tails(z_upper, statistic, alternative)), 'exact': num(exact),
    }


# ---- Variances ---------------------------------------------------------------------------------

def trimmed_mean(x):
    """The mean trimmed of g = n/(2√(n − 4)) values at each end, the fraction of the last one too."""
    n = len(x)
    xs = sorted(x)
    if n <= 5:
        return mp.fsum(xs) / n
    g = n / (2 * mp.sqrt(n - 4))
    k = int(mp.floor(g))
    fraction = g - k
    kept = mp.fsum(xs[k + 1:n - k - 1]) + (1 - fraction) * (xs[k] + xs[n - k - 1])
    return kept / (n - 2 * g)


def variance_of(x):
    mean = mp.fsum(x) / len(x)
    return mp.fsum((v - mean) ** 2 for v in x) / (len(x) - 1)


def bonett_one(x, level, alternative, sigma0):
    """Bonett's interval for σ and the p-value of σ = σ0, or None when n is too small."""
    n = len(x)
    s2 = variance_of(x)
    m = trimmed_mean(x)
    kurtosis = n * mp.fsum((v - m) ** 4 for v in x) / ((n - 1) * s2) ** 2
    se = mp.sqrt((kurtosis - mp.mpf(n - 3) / n) / (n - 1))
    alpha = 1 - mp.mpf(level)

    def ends(two_sided):
        z = z_upper_quantile(two_sided / 2)
        c = n / (n - z)
        return mp.sqrt(c * s2 * mp.exp(-c * z * se)), mp.sqrt(c * s2 * mp.exp(c * z * se))

    # An end of the one-sided interval at level 1 − γ: the two-sided interval's at 1 − 2γ.
    ends_one_sided = lambda gamma: ends(2 * gamma)
    gamma = alpha / 2 if alternative == 'not-equal' else alpha
    if n <= z_quantile(1 - gamma):
        return None
    lower, upper = ends_one_sided(gamma)
    p = None
    if sigma0 is not None:
        target = mp.mpf(sigma0)
        # α_L: the one-sided level whose lower end reaches σ0 (σ0 below s), searched where
        # n > z; α_U the upper end's; on the other side of s each is 1/2.
        smallest = mp.ncdf(-n) * (1 + mp.mpf('1e-9')) + TINY
        def reaching(side, sign):
            return level_reaching(lambda gamma: sign * (ends_one_sided(gamma)[side] - target), smallest)
        s = mp.sqrt(s2)
        alpha_l = reaching(0, 1) if target < s else mp.mpf('0.5')
        alpha_u = reaching(1, -1) if target > s else mp.mpf('0.5')
        p = one_sided_pair(alpha_l, alpha_u, alternative)
    if alternative == 'less':
        lower = None
    elif alternative == 'greater':
        upper = None
    return {'lower': num(lower), 'upper': num(upper), 'p': num(p)}


def chi_square_one(n, s2, level, alternative, sigma0):
    alpha = 1 - mp.mpf(level)
    df = n - 1
    gamma = alpha / 2 if alternative == 'not-equal' else alpha
    lower = mp.sqrt(df * s2 / chi2_quantile(1 - gamma, df))
    upper = mp.sqrt(df * s2 / chi2_quantile(gamma, df))
    statistic = p = None
    if sigma0 is not None:
        statistic = df * s2 / mp.mpf(sigma0) ** 2
        below, above = chi2_le(statistic, df), chi2_ge(statistic, df)
        p = {'less': below, 'greater': above}.get(alternative, min(1, 2 * min(below, above)))
    if alternative == 'less':
        lower = None
    elif alternative == 'greater':
        upper = None
    return {'lower': num(lower), 'upper': num(upper), 'statistic': num(statistic), 'df': df, 'p': num(p)}


def one_variance(values, summary, hypothesized, alternative, level):
    if summary:
        n, s2 = summary['n'], mp.mpf(summary['stdev']) ** 2
        bonett = None
    else:
        x = [mp.mpf(v) for v in values if v is not None]
        n, s2 = len(x), variance_of(x)
        bonett = bonett_one(x, level, alternative, hypothesized)
    return {'N': n, 'StDev': num(mp.sqrt(s2)), 'Variance': num(s2), 'bonett': bonett,
            'chisquare': chi_square_one(n, s2, level, alternative, hypothesized)}


def two_variances(first, second, hypothesized, alternative, level, normal):
    rho0 = mp.mpf(hypothesized)
    alpha = 1 - mp.mpf(level)
    gamma = alpha / 2 if alternative == 'not-equal' else alpha
    summarized = isinstance(first, dict)
    if summarized:
        (n1, v1), (n2, v2) = (first['n'], mp.mpf(first['stdev']) ** 2), (second['n'], mp.mpf(second['stdev']) ** 2)
    else:
        x1 = [mp.mpf(v) for v in first if v is not None]
        x2 = [mp.mpf(v) for v in second if v is not None]
        n1, n2, v1, v2 = len(x1), len(x2), variance_of(x1), variance_of(x2)
    ratio = mp.sqrt(v1 / v2)
    use_f = normal or summarized

    def sample(n, v, x):
        if use_f:
            ends = chi_square_one(n, v, level, alternative, None)
        else:
            ends = bonett_one(x, level, alternative, None) or {'lower': None, 'upper': None}
        return {'N': n, 'StDev': num(mp.sqrt(v)), 'Variance': num(v), 'lower': ends['lower'], 'upper': ends['upper']}

    out = {'first': sample(n1, v1, None if summarized else x1), 'second': sample(n2, v2, None if summarized else x2),
           'ratio': num(ratio), 'bonett': None, 'levene': None, 'f': None}
    if use_f:
        F = (v1 / v2) / rho0 ** 2
        below, above = f_le(F, n1 - 1, n2 - 1), f_ge(F, n1 - 1, n2 - 1)
        p = {'less': below, 'greater': above}.get(alternative, min(1, 2 * min(below, above)))
        lower = ratio / mp.sqrt(f_quantile(1 - gamma, n1 - 1, n2 - 1))
        upper = ratio / mp.sqrt(f_quantile(gamma, n1 - 1, n2 - 1))
        out['f'] = {'lower': num(None if alternative == 'less' else lower), 'upper': num(None if alternative == 'greater' else upper),
                    'statistic': num(F), 'df1': n1 - 1, 'df2': n2 - 1, 'p': num(p)}
        return out

    # Bonett.
    m1, m2 = trimmed_mean(x1), trimmed_mean(x2)
    q1, q2 = mp.fsum((v - m1) ** 4 for v in x1), mp.fsum((v - m2) ** 4 for v in x2)
    r1, r2 = mp.mpf(n1 - 3) / n1, mp.mpf(n2 - 3) / n2

    def se(rho):
        kurtosis = (n1 + n2) * (q1 + rho ** 4 * q2) / ((n1 - 1) * v1 + rho ** 2 * (n2 - 1) * v2) ** 2
        return mp.sqrt((kurtosis - r1) / (n1 - 1) + (kurtosis - r2) / (n2 - 1))

    def equalizer(z):
        return mp.mpf(n1) / (n1 - z) * (n2 - z) / n2

    z = z_quantile(1 - gamma)
    lower = upper = None
    # The small-sample factor needs more values than z in each sample.
    if n1 > z and n2 > z:
        centre = mp.log(equalizer(z) * v1 / v2)
        lower_eq = lambda log_rho: centre - 2 * log_rho - z * se(mp.exp(log_rho))
        upper_eq = lambda log_rho: centre - 2 * log_rho + z * se(mp.exp(log_rho))
        middle = centre / 2
        lower = mp.exp(root(lower_eq, middle - 50, middle))
        upper = mp.exp(root(upper_eq, middle, middle + 50))
    se0 = se(rho0)

    def tail(na, nb, va, vb, rho):
        """α_L for the ratio of a to b: P(Z > z_L), z_L the smallest root of L, which with equal
        sizes is a line whose root is Bonett's Z, however far out."""
        if na == nb:
            return z_upper((mp.log(va / vb) - mp.log(rho ** 2)) / se0)
        log_ratio = mp.log(va / vb) - mp.log(rho ** 2)
        if na > nb:
            # L falls from +∞ to −∞ below nb: solved in u = ln(nb − z), in which it rises, so that
            # a root very near nb (one variance 10³⁰ times the other) keeps its digits.
            na, nb = mp.mpf(na), mp.mpf(nb)
            Lu = lambda u: mp.log(na / nb) + log_ratio + u - mp.log(na - nb + mp.exp(u)) - (nb - mp.exp(u)) * se0
            low = high = mp.log(nb)
            step = 1
            if Lu(low) > 0:
                while Lu(low) > 0:
                    low -= step
                    step *= 2
            else:
                while Lu(high) <= 0:
                    high += step
                    step *= 2
            return z_upper(nb - mp.exp(root(Lu, low, high)))
        L = lambda z: mp.log(mp.mpf(na) / nb) + mp.log((nb - z) / (na - z)) - z * se0 + log_ratio
        zm = (na + nb - mp.sqrt((na - nb) * (na - nb - 4 / se0))) / 2
        if L(zm) > 0:
            return mp.mpf(0)
        low = zm - 1
        while L(low) <= 0:
            low = zm - 2 * (zm - low)
        return z_upper(root(lambda z: -L(z), low, zm))

    alpha_l = tail(n1, n2, v1, v2, rho0)
    alpha_u = tail(n2, n1, v2, v1, 1 / rho0)
    p = {'greater': alpha_l, 'less': alpha_u}.get(alternative, min(1, 2 * min(alpha_l, alpha_u)))
    statistic = df = None
    if n1 == n2:
        zz = (mp.log(v1 / v2) - mp.log(rho0 ** 2)) / se0
        statistic, df = (zz * zz, 1) if alternative == 'not-equal' else (zz, None)
    out['bonett'] = {'lower': num(None if alternative == 'less' else lower), 'upper': num(None if alternative == 'greater' else upper),
                     'statistic': num(statistic), 'df1': df, 'df2': None, 'p': num(p)}

    # Levene, on the absolute deviations from the medians.
    def median(x):
        xs = sorted(x)
        k = len(xs)
        return xs[k // 2] if k % 2 else (xs[k // 2 - 1] + xs[k // 2]) / 2
    z1 = [abs(v - median(x1)) for v in x1]
    z2 = [abs(v - median(x2)) for v in x2]
    a, b = z1, [rho0 * v for v in z2]
    ma, mb = mp.fsum(a) / n1, mp.fsum(b) / n2
    pooled = (mp.fsum((v - ma) ** 2 for v in a) + mp.fsum((v - mb) ** 2 for v in b)) / (n1 + n2 - 2)
    t = (ma - mb) / mp.sqrt(pooled * (mp.mpf(1) / n1 + mp.mpf(1) / n2))
    df2 = n1 + n2 - 2
    if alternative == 'not-equal':
        F = t * t
        p = f_ge(F, 1, df2)
        levene = {'statistic': num(F), 'df1': 1, 'df2': df2, 'p': num(p)}
    else:
        p = t_upper(t, df2) if alternative == 'greater' else t_upper(-t, df2)
        levene = {'statistic': num(t), 'df1': None, 'df2': df2, 'p': num(p)}
    M1, M2 = mp.fsum(z1) / n1, mp.fsum(z2) / n2
    share = (mp.mpf(1) / n1 + mp.mpf(1) / n2) / (n1 + n2 - 2)
    V1, V2 = (n1 - 1) * share * variance_of(z1), (n2 - 1) * share * variance_of(z2)
    tq = t_quantile(1 - gamma, df2)
    inner = V2 * M1 ** 2 + V1 * M2 ** 2 - tq * tq * V1 * V2
    # With no spread in either sample's deviations (two values each) there is no interval.
    root_term = mp.sqrt(inner) if inner >= 0 and (V1 > 0 or V2 > 0) else None
    above = lambda M, V: V == 0 and M > 0 or V > 0 and tq < M / mp.sqrt(V)
    low_end = (M1 * M2 - tq * root_term) / (M2 ** 2 - tq * tq * V2) if root_term is not None and above(M1, V1) else None
    high_end = (M1 * M2 + tq * root_term) / (M2 ** 2 - tq * tq * V2) if root_term is not None and above(M2, V2) else None
    levene['lower'] = num(None if alternative == 'less' else low_end)
    levene['upper'] = num(None if alternative == 'greater' else high_end)
    out['levene'] = levene
    return out


# ---- The cases ---------------------------------------------------------------------------------

CASES = []


def case(name, command, input, expected):
    CASES.append({'name': name, 'command': command, 'input': input, 'expected': expected})
    return expected


def proportion_input(samples, hypothesized, alternative, level, method):
    return {'samples': samples, 'hypothesized': hypothesized, 'alternative': alternative, 'level': level, 'method': method}


# 1 Proportion: a press-fit check, 61 parts out of 1,200 against a claimed 4%, then every method and
# alternative. Blaker's acceptability, summed term by term in floats with SciPy's binomial
# probabilities: the chance of every count whose smaller tail is no more than the observed one's.
def blaker_by_terms(x, n, p0):
    counts = np.arange(n + 1)
    tail = np.minimum(stats.binom.cdf(counts, n, p0), stats.binom.sf(counts - 1, n, p0))
    return min(1.0, float(np.sum(stats.binom.pmf(counts, n, p0)[tail <= tail[x] * (1 + 1e-9)])))


press = case('A press-fit check, 61 of 1,200 against 4%', 'one-proportion', proportion_input([{'events': 61, 'trials': 1200}], 0.04, 'not-equal', 0.95, 'exact'),
             [one_proportion(61, 1200, 0.04, 'not-equal', 0.95, 'exact')])[0]
assert close(press['p'], blaker_by_terms(61, 1200, 0.04), 1e-9) and press['lower'] < 0.04 < press['upper'] and press['p'] > 0.05, press
for x, n in [(0, 20), (1, 20), (7, 20), (20, 20), (13, 50)]:
    level = 0.9 if x == 7 else 0.95
    for alternative in ['not-equal', 'less', 'greater']:
        for method in ['exact', 'wilson', 'agresti-coull', 'normal']:
            result = case(f'{x} of {n}, {method}, {alternative}', 'one-proportion',
                          proportion_input([{'events': x, 'trials': n}], 0.3, alternative, level, method),
                          [one_proportion(x, n, 0.3, alternative, level, method)])[0]
            if method == 'exact' and alternative != 'not-equal':
                scipy = stats.binomtest(x, n, 0.3, alternative=alternative)
                assert close(result['p'], scipy.pvalue, 1e-10), (result, scipy)
                # SciPy's interval follows the one-sided alternative: Clopper-Pearson's bound.
                if 0 < x < n:
                    ci = scipy.proportion_ci(level, 'exact')
                    ours, theirs = (result['lower'], ci.low) if alternative == 'greater' else (result['upper'], ci.high)
                    assert close(ours, theirs, 1e-9), (result, ci)
            if method == 'wilson' and alternative == 'not-equal':
                ci = stats.binomtest(x, n).proportion_ci(level, 'wilson')
                assert close(result['lower'], ci.low, 1e-10) and close(result['upper'], ci.high, 1e-10), (result, ci)
# The adjusted p-value and interval agree: p0 inside the interval has p > α.
for x, n, p0 in [(3, 25, 0.02), (3, 25, 0.03), (11, 40, 0.15), (11, 40, 0.45), (50, 100, 0.5)]:
    result = case(f'{x} of {n} against {p0}, exact', 'one-proportion', proportion_input([{'events': x, 'trials': n}], p0, 'not-equal', 0.95, 'exact'),
                  [one_proportion(x, n, p0, 'not-equal', 0.95, 'exact')])[0]
    assert (result['lower'] < p0 < result['upper']) == (result['p'] > 0.05), result
# Ties: at p0 = 0.5 the binomial is symmetric, so the other tail's mirror count ties with the observed
# one and the adjusted Blaker p-value is twice the tail, as SciPy's two-sided test.
for x, n, published in [(7, 10, 0.34375), (60, 100, 0.0569), (480, 1000, 0.2174), (1, 1, 1)]:
    result = case(f'{x} of {n} against 0.5, exact', 'one-proportion', proportion_input([{'events': x, 'trials': n}], 0.5, 'not-equal', 0.95, 'exact'),
                  [one_proportion(x, n, 0.5, 'not-equal', 0.95, 'exact')])[0]
    assert close(result['p'], stats.binomtest(x, n, 0.5).pvalue, 1e-10) and printed(result['p'], published, 3), result
case('From a column, no test', 'one-proportion', proportion_input([{'values': DEFECTS, 'event': 'bad'}], None, 'not-equal', 0.95, 'exact'),
     [one_proportion(3, 11, None, 'not-equal', 0.95, 'exact')])

# 2 Proportions.
# Two lines' first-pass yield: 412 of 450 against 368 of 430, the interval and Z from their formulas
# in floats, and Fisher's test against SciPy.
lines_ = case('Two lines, 412 of 450 against 368 of 430', 'two-proportions',
              {'first': {'events': 412, 'trials': 450}, 'second': {'events': 368, 'trials': 430}, 'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95, 'pooled': False},
              two_proportions((412, 450), (368, 430), 0, 'not-equal', 0.95, False))
p1_, p2_ = 412 / 450, 368 / 430
se_ = math.sqrt(p1_ * (1 - p1_) / 450 + p2_ * (1 - p2_) / 430)
half_ = stats.norm.ppf(0.975) * se_
assert close(lines_['difference'], p1_ - p2_, 1e-14) and close(lines_['lower'], p1_ - p2_ - half_, 1e-12) and close(lines_['upper'], p1_ - p2_ + half_, 1e-12), lines_
assert close(lines_['statistic'], (p1_ - p2_) / se_, 1e-12) and close(lines_['p'], 2 * stats.norm.sf((p1_ - p2_) / se_), 1e-10), lines_
assert close(lines_['fisher'], stats.fisher_exact([[412, 38], [368, 62]]).pvalue, 1e-10), lines_
for (a, b) in [((3, 12), (9, 14)), ((10, 10), (4, 8)), ((5, 10), (5, 10)), ((2, 10), (8, 10))]:
    for alternative in ['not-equal', 'less', 'greater']:
        for pooled in [False, True]:
            result = case(f'{a} against {b}, {alternative}, {"pooled" if pooled else "separate"}', 'two-proportions',
                          {'first': {'events': a[0], 'trials': a[1]}, 'second': {'events': b[0], 'trials': b[1]}, 'hypothesized': 0,
                           'alternative': alternative, 'level': 0.95, 'pooled': pooled},
                          two_proportions(a, b, 0, alternative, 0.95, pooled))
            scipy = stats.fisher_exact([[a[0], a[1] - a[0]], [b[0], b[1] - b[0]]], alternative=alternative.replace('not-equal', 'two-sided'))
            assert close(result['fisher'], scipy.pvalue, 1e-10), (result, scipy)
# Two-sided Fisher tests with ties (a symmetric table), and counts large enough that the p-value is 1e-156.
for a, b, published in [((3, 4), (1, 4), 0.4857), ((40, 100), (60, 100), 0.00706), ((2, 300), (290, 300), 1.149e-156)]:
    result = case(f'{a} against {b}, Fisher, not-equal', 'two-proportions',
                  {'first': {'events': a[0], 'trials': a[1]}, 'second': {'events': b[0], 'trials': b[1]}, 'hypothesized': 0,
                   'alternative': 'not-equal', 'level': 0.95, 'pooled': False},
                  two_proportions(a, b, 0, 'not-equal', 0.95, False))
    scipy = stats.fisher_exact([[a[0], a[1] - a[0]], [b[0], b[1] - b[0]]])
    assert close(result['fisher'] / scipy.pvalue, 1, 1e-8) and printed(result['fisher'], published, 3), (result, scipy)
case('Against a difference of 0.1', 'two-proportions',
     {'first': {'values': DEFECTS, 'event': 'ok'}, 'second': {'events': 30, 'trials': 50}, 'hypothesized': 0.1, 'alternative': 'greater', 'level': 0.9, 'pooled': False},
     two_proportions((8, 11), (30, 50), 0.1, 'greater', 0.9, False))

# 1-Sample Poisson Rate.
# Customer complaints: 214 in 26 weeks against a rate above 7 a week; Garwood's bound from SciPy's
# chi-square quantile and the exact tail from its Poisson distribution.
complaints = case('Complaints, 214 in 26 weeks against a rate above 7', 'one-poisson',
                  {'samples': [{'total': 214, 'n': 26}], 'length': 1, 'hypothesized': 7, 'alternative': 'greater', 'level': 0.95, 'method': 'exact'},
                  [one_poisson(214, 26, 1, 7, 'greater', 0.95, 'exact')])[0]
assert close(complaints['rate'], 214 / 26, 1e-15) and close(complaints['lower'], stats.chi2.ppf(0.05, 428) / 52, 1e-10), complaints
assert close(complaints['p'], stats.poisson.sf(213, 182), 1e-10), complaints
for total, n, length, hyp in [(0, 5, 1, 0.4), (3, 10, 1, 0.5), (12, 4, 2, 1), (40, 8, 0.5, 6), (25, 5, 1, 5)]:
    for alternative in ['not-equal', 'less', 'greater']:
        for method in ['exact', 'normal']:
            result = case(f'{total} in {n} × {length} against {hyp}, {method}, {alternative}', 'one-poisson',
                          {'samples': [{'total': total, 'n': n}], 'length': length, 'hypothesized': hyp, 'alternative': alternative, 'level': 0.95, 'method': method},
                          [one_poisson(total, n, length, hyp, alternative, 0.95, method)])[0]
            if method == 'exact' and alternative != 'not-equal':
                expected = stats.poisson.sf(total - 1, n * length * hyp) if alternative == 'greater' else stats.poisson.cdf(total, n * length * hyp)
                assert close(result['p'], expected, 1e-10), (result, expected)
# A mean of 1e12: the likelihood ratio's two tails, 3 standard deviations out.
big = case('3,000,000 above a mean of 1e12', 'one-poisson',
           {'samples': [{'total': 1000003000000, 'n': 1}], 'length': 1, 'hypothesized': 1e12, 'alternative': 'not-equal', 'level': 0.95, 'method': 'exact'},
           [one_poisson(1000003000000, 1, 1, 1e12, 'not-equal', 0.95, 'exact')])[0]
assert printed(big['p'], 2 * stats.norm.sf(3), 3), big
case('From a column, no test', 'one-poisson', {'samples': [{'values': COUNTS_1}], 'length': 1, 'hypothesized': None, 'alternative': 'not-equal', 'level': 0.99, 'method': 'exact'},
     [one_poisson(34, 9, 1, None, 'not-equal', 0.99, 'exact')])

# 2-Sample Poisson Rate.
# Calls to two help desks: 4,862 and 5,105 in 30 days each; the interval and Z in floats, and the
# conditional test against SciPy's binomial test (equal days, so a chance of one half).
calls = case('Two help desks, 4,862 and 5,105 calls in 30 days', 'two-poisson',
             {'first': {'total': 4862, 'n': 30}, 'second': {'total': 5105, 'n': 30}, 'length': 1, 'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95, 'pooled': False},
             two_poisson((4862, 30), (5105, 30), 1, 0, 'not-equal', 0.95, False))
d_, se_ = (4862 - 5105) / 30, math.sqrt(4862 / 900 + 5105 / 900)
assert close(calls['difference'], d_, 1e-14) and close(calls['lower'], d_ - stats.norm.ppf(0.975) * se_, 1e-12), calls
assert close(calls['upper'], d_ + stats.norm.ppf(0.975) * se_, 1e-12) and close(calls['statistic'], d_ / se_, 1e-12), calls
assert close(calls['p'], 2 * stats.norm.sf(abs(d_) / se_), 1e-10) and close(calls['exact'], stats.binomtest(4862, 9967, 0.5).pvalue, 1e-10), calls
for alternative in ['not-equal', 'less', 'greater']:
    for pooled in [False, True]:
        case(f'Counts, {alternative}, {"pooled" if pooled else "separate"}', 'two-poisson',
             {'first': {'values': COUNTS_1}, 'second': {'values': COUNTS_2}, 'length': 2, 'hypothesized': 0, 'alternative': alternative, 'level': 0.95, 'pooled': pooled},
             two_poisson((34, 9), (52, 8), 2, 0, alternative, 0.95, pooled))
case('Against a difference of -1', 'two-poisson', {'first': {'total': 30, 'n': 10}, 'second': {'total': 45, 'n': 12}, 'length': 1, 'hypothesized': -1,
                                                  'alternative': 'less', 'level': 0.9, 'pooled': False},
     two_poisson((30, 10), (45, 12), 1, -1, 'less', 0.9, False))

# 1 Variance: NIST's chi-square example, then Bonett's method.
gear = case('NIST GEAR, against σ² = 0.01', 'one-variance', {'samples': [{'values': 'gear'}], 'hypothesized': 0.1, 'alternative': 'not-equal', 'level': 0.95},
            [one_variance(GEAR, None, 0.1, 'not-equal', 0.95)])[0]
# The e-Handbook prints s = 0.006278908 from Dataplot, whose seventh digit parts from the exact 0.0062789049.
assert gear['N'] == 100 and printed(gear['StDev'], 0.006278908, 6) and printed(gear['chisquare']['statistic'], 0.3903, 4), gear
for alternative in ['not-equal', 'less', 'greater']:
    for sigma0 in [0.006, 0.0065]:
        result = case(f'NIST GEAR, against σ {sigma0}, {alternative}', 'one-variance',
                      {'samples': [{'values': 'gear'}], 'hypothesized': sigma0, 'alternative': alternative, 'level': 0.95},
                      [one_variance(GEAR, None, sigma0, alternative, 0.95)])[0]
        # The p-value and the interval agree.
        b = result['bonett']
        inside = (b['lower'] is None or b['lower'] < sigma0) and (b['upper'] is None or sigma0 < b['upper'])
        assert inside == (b['p'] > 0.05), result
case('Short samples, no test', 'one-variance', {'samples': [{'values': 'short1'}, {'values': 'short2'}], 'hypothesized': None, 'alternative': 'not-equal', 'level': 0.9},
     [one_variance(SHORT_1, None, None, 'not-equal', 0.9), one_variance(SHORT_2, None, None, 'not-equal', 0.9)])
case('Summarized', 'one-variance', {'samples': [{'n': 12, 'stdev': 2.5}], 'hypothesized': 2, 'alternative': 'greater', 'level': 0.95},
     [one_variance(None, {'n': 12, 'stdev': '2.5'}, 2, 'greater', 0.95)])

# 2 Variances: NIST's F test, then Bonett's and Levene's methods.
ceramic = case('NIST JAHANMI2, F test', 'two-variances', {'first': {'values': 'ceramic1'}, 'second': {'values': 'ceramic2'}, 'hypothesized': 1,
                                                          'alternative': 'not-equal', 'level': 0.95, 'normal': True},
               two_variances(CERAMIC_1, CERAMIC_2, 1, 'not-equal', 0.95, True))
assert ceramic['first']['N'] == 240 and printed(ceramic['first']['StDev'], 65.54909, 7) and printed(ceramic['second']['StDev'], 61.85425, 7), ceramic
# The e-Handbook prints F = 1.123037; the exact ratio is 1.12303752, so Dataplot's last digit is cut, not rounded.
assert printed(ceramic['f']['statistic'], 1.123037, 6), ceramic
for alternative in ['not-equal', 'less', 'greater']:
    result = case(f'NIST JAHANMI2, Bonett and Levene, {alternative}', 'two-variances',
                  {'first': {'values': 'ceramic1'}, 'second': {'values': 'ceramic2'}, 'hypothesized': 1.1, 'alternative': alternative, 'level': 0.95, 'normal': False},
                  two_variances(CERAMIC_1, CERAMIC_2, 1.1, alternative, 0.95, False))
    scipy = stats.levene([x * 1 for x in CERAMIC_1], [x * 1.1 for x in CERAMIC_2], center='median')
    if alternative == 'not-equal':
        assert close(result['levene']['statistic'], scipy.statistic, 1e-9) and close(result['levene']['p'], scipy.pvalue, 1e-9), (result, scipy)
    for name in ['bonett', 'levene']:
        r = result[name]
        inside = (r['lower'] is None or r['lower'] < 1.1) and (r['upper'] is None or 1.1 < r['upper'])
        assert name == 'levene' or inside == (r['p'] > 0.05), (name, result)
for alternative in ['not-equal', 'greater']:
    case(f'Unbalanced short samples, {alternative}', 'two-variances',
         {'first': {'values': 'short1'}, 'second': {'values': 'short2'}, 'hypothesized': 1, 'alternative': alternative, 'level': 0.9, 'normal': False},
         two_variances(SHORT_1, SHORT_2, 1, alternative, 0.9, False))
    case(f'Unbalanced short samples, other way, {alternative}', 'two-variances',
         {'first': {'values': 'short2'}, 'second': {'values': 'short1'}, 'hypothesized': 1, 'alternative': alternative, 'level': 0.9, 'normal': False},
         two_variances(SHORT_2, SHORT_1, 1, alternative, 0.9, False))
# Equal sizes and spreads a thousand times apart: Bonett's Z is far out, and its p-value is still taken.
for alternative in ['not-equal', 'less', 'greater']:
    result = case(f'Equal sizes, spreads far apart, {alternative}', 'two-variances',
                  {'first': {'values': 'wide'}, 'second': {'values': 'narrow'}, 'hypothesized': 1, 'alternative': alternative, 'level': 0.95, 'normal': False},
                  two_variances(WIDE, NARROW, 1, alternative, 0.95, False))
    assert (0 < result['bonett']['p'] < 1e-20) == (alternative != 'less'), result
# Two values against three: Levene's deviations of the pair have no spread, and at 99% Bonett's factor
# has fewer values than z, so there is no interval.
for level in [0.9, 0.99]:
    result = case(f'Two values against three, {level}', 'two-variances',
                  {'first': {'values': 'pair'}, 'second': {'values': 'triple'}, 'hypothesized': 1, 'alternative': 'not-equal', 'level': level, 'normal': False},
                  two_variances(PAIR, TRIPLE, 1, 'not-equal', level, False))
    assert (result['bonett']['lower'] is None) == (level == 0.99), result
# Unequal sizes and one spread 10⁹ times the other: the root sits a hair below 8, so the p-value is
# that of z = 8, either way round.
for first, second in [('vast', 'slight'), ('slight', 'vast')]:
    for alternative in ['not-equal', 'less', 'greater']:
        data = {'vast': VAST, 'slight': SLIGHT}
        result = case(f'Unequal sizes, spreads 10⁹ apart, {first} first, {alternative}', 'two-variances',
                      {'first': {'values': first}, 'second': {'values': second}, 'hypothesized': 1, 'alternative': alternative, 'level': 0.95, 'normal': False},
                      two_variances(data[first], data[second], 1, alternative, 0.95, False))
        small = (alternative == 'not-equal') or ((alternative == 'greater') == (first == 'vast'))
        assert (result['bonett']['p'] < 1.3e-15) == small, result
case('Summarized', 'two-variances', {'first': {'n': 15, 'stdev': 3.1}, 'second': {'n': 20, 'stdev': 2.2}, 'hypothesized': 1, 'alternative': 'greater', 'level': 0.95, 'normal': False},
     two_variances({'n': 15, 'stdev': '3.1'}, {'n': 20, 'stdev': '2.2'}, 1, 'greater', 0.95, False))
scipy = stats.f.sf(3.1 ** 2 / 2.2 ** 2, 14, 19)
assert close(CASES[-1]['expected']['f']['p'], scipy, 1e-10), (CASES[-1], scipy)

json.dump({
    'datasets': {'gear': GEAR, 'ceramic1': CERAMIC_1, 'ceramic2': CERAMIC_2, 'short1': SHORT_1, 'short2': SHORT_2,
                 'wide': WIDE, 'narrow': NARROW, 'pair': PAIR, 'triple': TRIPLE, 'vast': VAST, 'slight': SLIGHT},
    'cases': CASES,
}, sys.stdout, indent=1, ensure_ascii=False)
sys.stdout.write('\n')
