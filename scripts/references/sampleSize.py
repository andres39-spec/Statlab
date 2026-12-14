"""
Reference values for StatLab's Stat › Power and Sample Size › Sample size for
estimation and Sample size for tolerance intervals
(crates/statlab-engine/src/sample_size.rs), worked out with mpmath at 30 digits
by the methods Minitab 22.6's help describes (Methods and formulas for Sample
Size for Estimation and for Tolerance Intervals).

Estimation: the confidence interval at the planning value S has a margin below,
S − S_L, and above, S_U − S, with a = α/2 (two-sided) or α (a bound):

- mean: z_a·σ/√n (σ known) or t_{n−1,a}·σ/√n;
- proportion, exact with x = nS: S_L = B⁻¹(a; x, n − x + 1),
  S_U = B⁻¹(1 − a; x + 1, n − x);
- rate, n units of length t, s = ntS events: S_L = χ²_{2s,a}/(2nt),
  S_U = χ²_{2s+2,1−a}/(2nt);
- variance (n − 1)S²/χ²_{n−1,1−a} to (n − 1)S²/χ²_{n−1,a}, the standard
  deviation its square roots.

A sample size is the smallest n whose margins are at most the margin of error.

Tolerance intervals (Faulkenberry and Weeks, 1968): the smallest n whose
interval covers at least P with confidence 1 − α, and more than P* with
chance at most α*; given n, the P* where that chance is α*.

- Normal, two-sided: Odeh, Chou and Owen's I(k, n, P) =
  √(2/π) ∫₀^∞ Q_χ²(ν r(u/√n)²/k²) e^{−u²/2} du, ν = n − 1, with
  Φ(z + r) − Φ(z − r) = P; k where P(coverage < P) = α.
- Normal, one-sided (Faulkenberry and Daly): k√n is noncentral t's 1 − α
  quantile with δ = z_P√n, and the chance of covering more than P* is
  noncentral t's distribution function there with δ* = z_P*√n.
- Nonparametric (Hahn and Meeker, 1991, p. 170): order statistics j spacings
  apart cover at least P with chance P(Bin(n, P) ≤ j − 1); j is the fewest
  that reach the confidence (at most n − 1 two-sided, n one-sided).

Minitab's help works its examples out to these values (checked by the engine's
tests): a mean within ±5 with σ = 22.5 needs 81; 95% coverage, 95%
confidence and a 5% chance of more than 96% need 2480 (normal) and 4654
(nonparametric), and more than 97%, 525 and 1036.

Sample sizes are proposed by a double-precision search (SciPy) and settled in
mpmath: the size passes and the one before fails; for the nonparametric method,
whose chance is a sawtooth in n, every n before it is scanned, and any whose
decision SciPy puts within 1e-8 of its threshold is decided again in mpmath.
"""

import functools
import json
import sys

import mpmath as mp
import numpy as np
from scipy import optimize, special, stats

mp.mp.dps = 30
CASES = []


def f(x):
    return None if x is None else float(x)


def root(g, lo, hi, falling):
    """The root of a monotone g on [lo, hi], by the Illinois method to 25 digits."""
    lo, hi = mp.mpf(lo), mp.mpf(hi)
    sign = -1 if falling else 1
    glo, ghi = sign * g(lo), sign * g(hi)
    assert glo <= 0 <= ghi, (lo, hi, glo, ghi)
    side = 0
    for _ in range(400):
        x = hi - ghi * (hi - lo) / (ghi - glo) if ghi != glo else (lo + hi) / 2
        if not (lo < x < hi):
            x = (lo + hi) / 2
        gx = sign * g(x)
        if gx == 0 or hi - lo <= mp.mpf(10) ** -25 * max(abs(x), mp.mpf(10) ** -300):
            return x
        if gx < 0:
            lo, glo = x, gx
            if side == -1:
                ghi /= 2
            side = -1
        else:
            hi, ghi = x, gx
            if side == 1:
                glo /= 2
            side = 1
    return (lo + hi) / 2


@functools.lru_cache(maxsize=None)
def z_upper(a):
    return -mp.sqrt(2) * mp.erfinv(2 * mp.mpf(a) - 1)


def Q(x):
    return mp.erfc(x / mp.sqrt(2)) / 2


@functools.lru_cache(maxsize=None)
def t_upper(a, nu):
    def sf(t):
        return mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
    hi = mp.mpf(1)
    while sf(hi) > a:
        hi *= 2
    return root(lambda t: sf(t) - a, 0, hi, True)


def betainc(a, b, x):
    """I_x(a, b) by its continued fraction (Lentz's method), on the side of the mean where it
    converges in about √max(a, b) steps; mpmath's own takes minutes once a and b pass 10⁴."""
    a, b, x = mp.mpf(a), mp.mpf(b), mp.mpf(x)
    if x <= 0:
        return mp.mpf(0)
    if x >= 1:
        return mp.mpf(1)
    if x > (a + 1) / (a + b + 2):
        return 1 - betainc(b, a, 1 - x)
    with mp.workdps(mp.mp.dps + 15):
        front = mp.exp(a * mp.log(x) + b * mp.log1p(-x) - mp.log(a) - (mp.loggamma(a) + mp.loggamma(b) - mp.loggamma(a + b)))
        tiny = mp.mpf(10) ** -200
        c, d = mp.mpf(1), 1 - (a + b) * x / (a + 1)
        d = 1 / (d if abs(d) > tiny else tiny)
        h = d
        for m in range(1, 1_000_000):
            for numerator in (m * (b - m) * x / ((a - 1 + 2 * m) * (a + 2 * m)),
                              -(a + m) * (a + b + m) * x / ((a + 2 * m) * (a + 1 + 2 * m))):
                d = 1 + numerator * d
                d = 1 / (d if abs(d) > tiny else tiny)
                c = 1 + numerator / c
                c = c if abs(c) > tiny else tiny
                h *= d * c
            if abs(d * c - 1) < mp.mpf(10) ** -(mp.mp.dps + 10):
                return +(front * h)
    raise AssertionError('betainc')


def beta_inv(p, a, b):
    """x with I_x(a, b) = p."""
    return root(lambda x: betainc(a, b, x) - p, 0, 1, False)


def gamma_inv(p, s):
    """x with P(s, x) = p."""
    hi = mp.mpf(s) + 10 * mp.sqrt(s) + 10
    while mp.gammainc(s, 0, hi, regularized=True) < p:
        hi *= 2
    return root(lambda x: mp.gammainc(s, 0, x, regularized=True) - p, 0, hi, False)


# ---- Estimation ---------------------------------------------------------------------------------

def margins(parameter, s, n, a, known, length):
    s, n, a = mp.mpf(s), mp.mpf(n), mp.mpf(a)
    if parameter == 'mean':
        q = z_upper(a) if known else t_upper(a, n - 1)
        m = q * s / mp.sqrt(n)
        return m, m
    if parameter == 'proportion':
        x = n * s
        return s - beta_inv(a, x, n - x + 1), beta_inv(1 - a, x + 1, n - x) - s
    if parameter == 'rate':
        units = n * mp.mpf(length)
        events = units * s
        return s - gamma_inv(a, events) / units, gamma_inv(1 - a, events + 1) / units - s
    nu = n - 1
    high, low = 2 * gamma_inv(1 - a, nu / 2), 2 * gamma_inv(a, nu / 2)
    if parameter == 'variance':
        return s - nu * s / high, nu * s / low - s
    return s - s * mp.sqrt(nu / high), s * mp.sqrt(nu / low) - s


def sides(inp, n, a):
    below, above = margins(inp['parameter'], inp['planning'], n, a, inp.get('known', False), inp.get('length', 1))
    interval = inp['interval']
    return (below if interval != 'upper' else None), (above if interval != 'lower' else None)


def within(inp, n, a, margin):
    return all(m is None or m <= margin for m in sides(inp, n, a))


def least(inp):
    return 2 if inp['parameter'] in ('stdev', 'variance') or (inp['parameter'] == 'mean' and not inp.get('known', False)) else 1


def scipy_margins(inp, ns, a):
    """The margins in double precision, for every n at once."""
    s, p = inp['planning'], inp['parameter']
    if p == 'mean':
        q = stats.norm.isf(a) if inp.get('known', False) else stats.t.isf(a, ns - 1)
        m = q * s / np.sqrt(ns)
        return m, m
    if p == 'proportion':
        x = ns * s
        return s - special.betaincinv(x, ns - x + 1, a), special.betaincinv(x + 1, ns - x, 1 - a) - s
    if p == 'rate':
        units = ns * inp.get('length', 1)
        return s - special.gammaincinv(units * s, a) / units, special.gammaincinv(units * s + 1, 1 - a) / units - s
    nu = ns - 1
    high, low = stats.chi2.isf(a, nu), stats.chi2.ppf(a, nu)
    if p == 'variance':
        return s - nu * s / high, nu * s / low - s
    return s - s * np.sqrt(nu / high), s * np.sqrt(nu / low) - s


def estimation(label, inp):
    print(label, file=sys.stderr)
    level = mp.mpf(inp['level'])
    miss = (100 - level) / 100
    a = miss / 2 if inp['interval'] == 'two-sided' else miss
    rows = []
    if inp['sizes']:
        for n in inp['sizes']:
            below, above = sides(inp, n, a)
            rows.append({'margin': None, 'size': n, 'below': f(below), 'above': f(above)})
        solve = 'margin'
    else:
        for margin in inp['margins']:
            # Every n from the least, in double precision a block at a time, then the first that
            # passes settled in mpmath.
            first = None
            for start in range(least(inp), 2_000_001, 20_000):
                ns = np.arange(start, min(start + 20_000, 2_000_001), dtype=float)
                below, above = scipy_margins(inp, ns, float(a))
                worst = np.maximum(below if inp['interval'] != 'upper' else -np.inf, above if inp['interval'] != 'lower' else -np.inf)
                close = np.abs(worst - margin) <= 1e-8 * margin
                for i in np.flatnonzero((worst <= margin) | close):
                    n = int(ns[i])
                    if within(inp, n, a, mp.mpf(margin)):
                        first = n
                        break
                if first is not None:
                    break
            assert first is not None, label
            assert first == least(inp) or not within(inp, first - 1, a, mp.mpf(margin)), label
            below, above = sides(inp, first, a)
            rows.append({'margin': margin, 'size': first, 'below': f(below), 'above': f(above)})
        solve = 'size'
    CASES.append({'label': label, 'command': 'estimation', 'input': inp, 'output': {'solve': solve, 'rows': rows}})
    return rows


def est(parameter, planning, margins=(), sizes=(), interval='two-sided', level=95, **rest):
    inp = {'parameter': parameter, 'planning': planning, 'margins': list(margins), 'sizes': list(sizes), 'interval': interval, 'level': level}
    inp.update(rest)
    return inp


# ---- Tolerance intervals ------------------------------------------------------------------------

@functools.lru_cache(maxsize=None)
@functools.lru_cache(maxsize=None)
def half_width(z, q):
    """r with Φ(z + r) − Φ(z − r) = 1 − q, by safeguarded Newton steps (each node of the
    quadrature asks for it once, whatever k is)."""
    lo, hi = max(z + z_upper(q), mp.mpf(0)), z + z_upper(q / 2)
    r = hi
    for _ in range(200):
        h = Q(r + z) + Q(r - z) - q
        if h > 0:
            lo = r
        else:
            hi = r
        new = r + h / (mp.npdf(r + z) + mp.npdf(r - z))
        if not (lo < new < hi):
            new = (lo + hi) / 2
        if abs(new - r) <= mp.mpf(10) ** -28 * abs(new):
            return new
        r = new
    raise AssertionError('half width')


NODES = [0, 1, 2, 3, 4, 5, 6, 8, 10, 13]


def coverage2(k, n, q, at_least):
    """P(x̄ ± k·s from n normal values covers at least 1 − q), or (not at_least) less."""
    k, n, q = mp.mpf(k), mp.mpf(n), mp.mpf(q)
    nu = n - 1
    root_n = mp.sqrt(n)

    def g(u):
        r = half_width(u / root_n, q)
        x = nu * (r / k) ** 2 / 2
        tail = mp.gammainc(nu / 2, x, mp.inf, regularized=True) if at_least else mp.gammainc(nu / 2, 0, x, regularized=True)
        return tail * mp.exp(-u * u / 2)
    return mp.sqrt(2 / mp.pi) * mp.quad(g, NODES, method='gauss-legendre')


def factor2(n, q, a):
    lo, hi = mp.mpf('0.5'), mp.mpf(2)
    while coverage2(hi, n, q, False) > a:
        hi *= 2
    return mp.exp(root(lambda lk: mp.log(coverage2(mp.exp(lk), n, q, False)) - mp.log(a), mp.log(lo), mp.log(hi), True))


def scale_density(s, nu):
    """The density of s = √(χ²_ν/ν)."""
    nu = mp.mpf(nu)
    if s <= 0:
        return mp.mpf(0)
    return mp.exp(mp.log(2) + (nu / 2) * mp.log(nu / 2) - mp.loggamma(nu / 2) + (nu - 1) * mp.log(s) - nu * s * s / 2)


def nct_tail(t, nu, lam, upper):
    """P(T' > t) (upper) or P(T' ≤ t) for noncentral t, by quadrature about the integrand's peak."""
    t, lam = mp.mpf(t), mp.mpf(lam)

    def g(s):
        return scale_density(s, nu) * (mp.ncdf(lam - t * s) if upper else mp.ncdf(t * s - lam))
    lo, hi = mp.mpf(-12), mp.mpf(6)
    golden = (mp.sqrt(5) - 1) / 2

    def logg(u):
        value = g(mp.exp(u))
        return mp.log(value) + u if value > 0 else -mp.inf
    for _ in range(80):
        c, d = hi - golden * (hi - lo), lo + golden * (hi - lo)
        if logg(c) >= logg(d):
            hi = d
        else:
            lo = c
    peak = mp.exp((lo + hi) / 2)
    width = 1 / mp.sqrt(2 * mp.mpf(nu)) if nu > 2 else mp.mpf(1)
    points = sorted(set([mp.mpf(0)] + [peak * mp.exp(k * width) for k in range(-40, 41, 2)] + [mp.inf]))
    top = g(peak)
    if top == 0:
        return mp.mpf(0)
    return top * mp.quad(lambda s: g(s) / top, points)


@functools.lru_cache(maxsize=None)
def factor1(n, q, a):
    """k√n of the one-sided bound: P(T' > t) = a with δ = z_{1−q}√n."""
    nu, delta = n - 1, z_upper(q) * mp.sqrt(n)
    guess = delta + z_upper(a) * mp.sqrt(1 + delta ** 2 / (2 * nu))
    lo, hi = guess - 1, guess + 1
    while nct_tail(lo, nu, delta, True) < a:
        lo -= 2
    while nct_tail(hi, nu, delta, True) > a:
        hi += 2
    return root(lambda t: mp.log(nct_tail(t, nu, delta, True)) - mp.log(a), lo, hi, True)


def exceed1(n, q, a, q_star):
    return nct_tail(factor1(n, q, a), n - 1, z_upper(q_star) * mp.sqrt(n), False)


def exceed2(n, q, a, q_star):
    return coverage2(factor2(n, q, a), n, q_star, True)


def spacings(j, n, q, at_least):
    """P(Bin(n, 1 − q) ≤ j − 1) (at_least), or P(Bin(n, 1 − q) ≥ j)."""
    j, n, q = mp.mpf(j), mp.mpf(n), mp.mpf(q)
    if j >= n + 1:
        return mp.mpf(1) if at_least else mp.mpf(0)
    return mp.betainc(n - j + 1, j, 0, q, regularized=True) if at_least else mp.betainc(n - j + 1, j, q, 1, regularized=True)


def fewest(n, q, a, most):
    if spacings(most, n, q, False) > a:
        return most, False
    lo, hi = 0, most
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if spacings(mid, n, q, False) <= a:
            hi = mid
        else:
            lo = mid
    return hi, True


# Double precision, to propose sizes.
GL_U, GL_W = (lambda x, w: (np.concatenate([(b - a_) / 2 * x + (a_ + b) / 2 for a_, b in zip(NODES[:-1], NODES[1:])]),
                            np.concatenate([(b - a_) / 2 * w for a_, b in zip(NODES[:-1], NODES[1:])])))(*np.polynomial.legendre.leggauss(40))


def fast_coverage2(k, n, q, at_least):
    z = GL_U / np.sqrt(n)
    lo, hi = np.maximum(z + stats.norm.isf(q), 0), z + stats.norm.isf(q / 2)
    for _ in range(80):
        mid = (lo + hi) / 2
        too_wide = special.ndtr(-(mid + z)) + special.ndtr(-(mid - z)) < q
        hi, lo = np.where(too_wide, mid, hi), np.where(too_wide, lo, mid)
    r = (lo + hi) / 2
    x = (n - 1) * (r / k) ** 2
    tail = stats.chi2.sf(x, n - 1) if at_least else stats.chi2.cdf(x, n - 1)
    return np.sqrt(2 / np.pi) * np.sum(GL_W * tail * np.exp(-GL_U ** 2 / 2))


def fast_ok(two, n, q, a, q_star, chance):
    if two:
        k = optimize.brentq(lambda k: fast_coverage2(k, n, q, False) - a, 0.3, 60)
        return fast_coverage2(k, n, q_star, True) <= chance
    d, ds = stats.norm.isf(q) * np.sqrt(n), stats.norm.isf(q_star) * np.sqrt(n)
    return stats.nct.cdf(stats.nct.isf(a, n - 1, d), n - 1, ds) <= chance


def fast_smallest(ok):
    lo, hi = 2, 4
    while not ok(hi):
        lo, hi = hi, hi * 2
    while hi - lo > 1:
        m = (lo + hi) // 2
        if ok(m):
            hi = m
        else:
            lo = m
    return hi


def nonparametric_size(two, q, a, q_star, chance):
    """The first n that passes, scanning every n in double precision and settling close calls in mpmath."""
    conf, p, p_star = 1 - a, 1 - q, 1 - q_star
    for start in range(2, 10_000_000, 20000):
        ns = np.arange(start, start + 20000, dtype=float)
        most = ns - 1 if two else ns
        ks = stats.binom.ppf(conf, ns, p)  # the fewest k with P(Bin ≤ k) ≥ conf; j = k + 1
        js = ks + 1
        reached = js <= most
        js = np.minimum(js, most)
        error = stats.binom.cdf(js - 1, ns, p_star)
        holds = reached & (error <= chance)
        # How near each decision is to its threshold.
        near = (np.abs(stats.binom.cdf(js - 1, ns, p) - conf) <= 1e-8) | (np.abs(stats.binom.cdf(js - 2, ns, p) - conf) <= 1e-8) \
            | (np.abs(error - chance) <= 1e-8 * chance)
        for i in np.flatnonzero(holds | near):
            n = int(ns[i])
            j, ok = fewest(n, q, mp.mpf(a), n - 1 if two else n)
            if ok and spacings(j, n, q_star, True) <= chance:
                return n, j
    raise AssertionError('no size')


def tolerance(label, inp):
    print(label, file=sys.stderr)
    two = inp['interval'] == 'two-sided'
    q = (100 - mp.mpf(inp['coverage'])) / 100
    a = (100 - mp.mpf(inp['level'])) / 100
    chance = mp.mpf(inp['probability'])
    rows = []
    if inp['sizes']:
        for n in inp['sizes']:
            if two:
                k = factor2(n, q, a)
                top = coverage2(k, n, q, True)
                assert top > chance
                # A double-precision guess brackets the root closely, since each step is a quadrature.
                fk = optimize.brentq(lambda k: fast_coverage2(k, n, float(q), False) - float(a), 0.3, 60)
                guess = optimize.brentq(lambda lq: fast_coverage2(fk, n, np.exp(lq), True) - float(chance), float(mp.log(q)) - 40, float(mp.log(q)))
                lo, hi = mp.mpf(guess) - mp.mpf('1e-4'), min(mp.mpf(guess) + mp.mpf('1e-4'), mp.log(q))
                normal = root(lambda lq: mp.log(coverage2(k, n, mp.exp(lq), True)) - mp.log(chance), lo, hi, False)
                normal = 100 * (1 - mp.exp(normal))
            else:
                t = factor1(n, q, a)
                nu = n - 1
                lo, hi = t, t + 10
                while nct_tail(t, nu, hi, False) > chance:
                    hi += 10
                delta = root(lambda d: mp.log(nct_tail(t, nu, d, False)) - mp.log(chance), lo, hi, True)
                normal = 100 * mp.ncdf(delta / mp.sqrt(n))
            j, _ = fewest(n, q, a, n - 1 if two else n)
            q_star = beta_inv(chance, n - j + 1, j)
            rows.append({
                'target': None, 'size': n, 'normal': f(normal), 'nonparametric': f(100 * (1 - q_star)),
                'confidence': f(100 * spacings(j, n, q, True)), 'error': f(chance),
            })
        solve = 'target'
    else:
        for target in inp['targets']:
            q_star = (100 - mp.mpf(target)) / 100
            n = fast_smallest(lambda n: fast_ok(two, n, float(q), float(a), float(q_star), float(chance)))
            exceed = exceed2 if two else exceed1
            # Settle it: n passes and n − 1 does not, moving on if double precision was off by one.
            while exceed(n, q, a, q_star) > chance:
                n += 1
            while n > 2 and exceed(n - 1, q, a, q_star) <= chance:
                n -= 1
            m, j = nonparametric_size(two, float(q), float(a), float(q_star), float(chance))
            rows.append({
                'target': target, 'size': None, 'normal': n, 'nonparametric': m,
                'confidence': f(100 * spacings(j, m, q, True)), 'error': f(spacings(j, m, q_star, True)),
            })
        solve = 'size'
    CASES.append({'label': label, 'command': 'tolerance-intervals', 'input': inp, 'output': {'solve': solve, 'rows': rows}})
    return rows


def tol(coverage=95, targets=(), sizes=(), interval='two-sided', level=95, probability=0.05):
    return {'coverage': coverage, 'targets': list(targets), 'sizes': list(sizes), 'interval': interval, 'level': level, 'probability': probability}


# ---- Cases --------------------------------------------------------------------------------------

# Minitab's help: a mean within ±5 with σ = 22.5.
rows = estimation('Mean, the help\'s resistors', est('mean', 22.5, margins=[5]))
assert rows[0]['size'] == 81, rows
for interval in ['two-sided', 'lower', 'upper']:
    estimation(f'Mean, σ known, sizes, {interval}', est('mean', 4, margins=[1, 0.25], interval=interval, known=True))
    estimation(f'Mean, σ estimated, margins, {interval}', est('mean', 4, sizes=[2, 3, 10, 64, 1000], interval=interval, level=90))
    estimation(f'Proportion, sizes, {interval}', est('proportion', 0.1, margins=[0.03, 0.01], interval=interval))
    estimation(f'Proportion, margins, {interval}', est('proportion', 0.5, sizes=[1, 10, 385, 100000], interval=interval, level=99))
    estimation(f'Rate, sizes, {interval}', est('rate', 2.5, margins=[0.5, 0.1], interval=interval, length=2))
    estimation(f'Rate, margins, {interval}', est('rate', 0.03, sizes=[1, 50, 2000], interval=interval))
    estimation(f'Standard deviation, sizes, {interval}', est('stdev', 1.5, margins=[0.3], interval=interval))
    estimation(f'Variance, margins, {interval}', est('variance', 2.25, sizes=[2, 30, 500], interval=interval, level=80))
estimation('Proportion, a rare event', est('proportion', 0.002, margins=[0.001]))
estimation('Proportion, a large sample', est('proportion', 0.5, margins=[0.001]))
estimation('Standard deviation, a fine margin', est('stdev', 1, margins=[0.05], level=99))

# Minitab's help: 95% coverage, 95% confidence, a 5% chance of more than 96% or 97%.
rows = tolerance('Two-sided, the help\'s washers', tol(targets=[96, 97]))
assert [(r['normal'], r['nonparametric']) for r in rows] == [(2480, 4654), (525, 1036)], rows
rows = tolerance('Two-sided, the help\'s sample sizes', tol(sizes=[50, 100, 1000]))
tolerance('Two-sided, 90% coverage', tol(coverage=90, targets=[92, 95]))
tolerance('One-sided, sizes', tol(targets=[96, 98], interval='one-sided'))
tolerance('One-sided, targets', tol(sizes=[20, 300], interval='one-sided'))
tolerance('Two-sided, 99% confidence and a 1% chance', tol(coverage=99, targets=[99.5], level=99, probability=0.01))
tolerance('Two-sided, a small sample', tol(coverage=90, sizes=[5, 30], level=90, probability=0.1))

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
