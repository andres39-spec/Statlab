"""Reference values for reliability test plans (P11), worked out by mpmath at 40 digits.

A life T follows a family whose z = (y - mu)/sigma has a standard distribution F: y = ln t for the
Weibull and the exponential (smallest extreme value), the lognormal (normal) and the loglogistic
(logistic), and y = t for the smallest and largest extreme value, the normal and the logistic.

Demonstration plans. N units run for the time t, and the test passes with at most m failures. The
requirement (a scale, a reliability at a time, a percentile or a mean life) with the assumed sigma
gives mu0 and the chance q0 = F((y(t) - mu0)/sigma) that a unit that only just meets it fails.
Passing demonstrates the requirement with confidence C when

    P(X <= m | N, q0) = sum_{i<=m} C(N, i) q0^i (1 - q0)^(N - i) <= 1 - C,

so for given N the time is y^-1(mu0 + sigma F^-1(q)) with q the root of P(X <= m | N, q) = 1 - C,
and for a given time N is the smallest that passes (Meeker and Escobar, Statistical Methods for
Reliability Data, Wiley, 1998, section 10.6; without failures N = ln(1 - C)/ln R). A product whose
lives are r times the requirement's (r units longer for the families on the whole line) passes with
the chance at q = F((y(t) - mu0 - ln r)/sigma), and the improvement that passes with a given chance
is worked out from its own q. For the exponential, the total time on test for m failures with
failed units replaced or repaired is the mean times chi-square(C; 2(m + 1))/2 (the NIST/SEMATECH
e-Handbook, section 8.3.1.1).

Estimation plans (Meeker and Escobar, sections 10.2 to 10.5). The large-sample covariance of the
maximum likelihood estimates of (mu, sigma) from n units is sigma^2 I^-1/n, I the information a
unit is expected to give. This script takes I from minus the expected second derivatives of the
log-likelihood by mpmath's quadrature:

    I = -int_{-inf}^{zc} H(z) f(z) dz - S(zc) Hc(zc)

with H the matrix of second derivatives of ln f((y - mu)/sigma) - ln sigma and Hc of ln S, where the
engine sums the squares and products of first derivatives; with inspections, from the chances of the
intervals and their exact derivatives. Then n Var(y_p) = sigma^2 (1, z_p) I^-1 (1, z_p)' for the
percentile, and n Var(z) = (1, z) I^-1 (1, z)' for the reliability at a time, z = (y - mu)/sigma.
The sample size puts the bound of the interval (on ln t for the log families, on t for the others
and on z for a reliability) at the wanted distance from the estimate.

Accelerated plans (Meeker and Escobar, chapter 20; Nelson, Accelerated Testing, Wiley, 1990, chapter
6). mu = b0 + b1 x with x the stress, its logarithm, 1/(k T) (Arrhenius, k Boltzmann's constant in eV/K, so
that b1 is the activation energy) or 1/T, T in kelvin. The information of shares w_j of the units at
x_j is M = sum w_j J_j' I_j J_j, and the variance of the estimate at the design stress c' M^-1 c. The
best shares make it least: this script solves every pair and every triple of the levels by
mpmath's findroot on the derivatives and keeps the one that meets the equivalence theorem of
c-optimality (Silvey, Optimal Design, 1980): u' M_j u <= V at every level, with equality where
units go, u = M^-1 c. The best two-level plan with the highest level fixed, and its stopping time at both, solves
dV/dw = dV/dx = 0 by findroot. For the exponential, one parameter a level, the best shares have the closed form
w_j ~ |a_j|/sqrt(I_j), a_j the extrapolation's weights, which is checked too.

Checked against:
- The e-Handbook's test length guide table (section 8.3.1.1): every factor for 0 to 10, 15 and 20
  failures at 50, 60, 75, 80, 90 and 95%, within about a unit of the last digit it prints (ten of
  its 78 factors are off in it, such as 20.68 for 20.6676), and its examples (200 h of mean
  time between failures at 90% with up to 4 failures needs 1598 h; 400 h at 80% with 1, about 1200 h).
- The closed forms without failures, N = ln(1 - C)/ln R and t = t0 (ln(1 - C)/(N ln R))^(1/shape).
- The closed-form information of the exponential, 1 - exp(-t/scale), and of the normal and the
  Weibull without censoring, (1, 0, 2) and (1, 1 - gamma, pi^2/6 + (1 - gamma)^2).
- The Learn article's worked example: every sample size, time and confidence it prints.

The output is src/analyses/references/test-plans.json. Run from the repository root (about two
minutes):

    python3 scripts/references/testPlans.py > src/analyses/references/test-plans.json
"""
import itertools, json, math, random, sys

import mpmath as mp

mp.mp.dps = 40
M = mp.mpf


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def close(a, b, tol=1e-12):
    return abs(M(a) - M(b)) <= M(tol) * max(abs(M(b)), M(10) ** -300)


BOLTZMANN = M('1.380649e-23') / M('1.602176634e-19')  # eV/K, exact in the SI
LOG = {'weibull', 'exponential', 'lognormal', 'loglogistic'}
BASE = {'weibull': 'sev', 'exponential': 'sev', 'smallest-extreme': 'sev', 'largest-extreme': 'lev',
        'lognormal': 'normal', 'normal': 'normal', 'loglogistic': 'logistic', 'logistic': 'logistic'}


# ---- The standard distributions. ----

def pdf(base, z):
    if base == 'sev':
        return mp.exp(z - mp.exp(z))
    if base == 'lev':
        return mp.exp(-z - mp.exp(-z))
    if base == 'normal':
        return mp.npdf(z)
    return mp.exp(-z) / (1 + mp.exp(-z)) ** 2


def cdf(base, z):
    if z == mp.inf:
        return M(1)
    if base == 'sev':
        return -mp.expm1(-mp.exp(z))
    if base == 'lev':
        return mp.exp(-mp.exp(-z))
    if base == 'normal':
        return mp.erfc(-z / mp.sqrt(2)) / 2
    return 1 / (1 + mp.exp(-z))


def sf(base, z):
    if z == mp.inf:
        return M(0)
    if base == 'sev':
        return mp.exp(-mp.exp(z))
    if base == 'lev':
        return -mp.expm1(-mp.exp(-z))
    if base == 'normal':
        return mp.erfc(z / mp.sqrt(2)) / 2
    return 1 / (1 + mp.exp(z))


def quantile(base, p, q=None):
    """z with F(z) = p; q = 1 - p where the caller knows it better."""
    p = M(p)
    q = 1 - p if q is None else M(q)
    if base == 'sev':
        return mp.log(-mp.log(q))
    if base == 'lev':
        return -mp.log(-mp.log(p))
    if base == 'logistic':
        return mp.log(p / q)
    if p <= q:
        guess = -mp.sqrt(-2 * mp.log(p)) if p < M('1e-3') else mp.sqrt(2) * mp.erfinv(2 * p - 1)
        return mp.findroot(lambda z: mp.log(cdf('normal', z)) - mp.log(p), guess)
    return -quantile('normal', q, p)


def upper_z(a):
    """The normal quantile with a above it."""
    return -quantile('normal', a)


def y_of(family, t):
    return mp.log(M(t)) if family in LOG else M(t)


def t_of(family, y):
    return mp.exp(y) if family in LOG else y


def show_location(family, mu):
    """The scale (characteristic life or median) of the log families, the location of the others."""
    return t_of(family, mu)


def sigma_of(family, shape):
    if family == 'exponential':
        return M(1)
    return 1 / M(shape) if family == 'weibull' else M(shape)


# ---- Demonstration plans. ----

def accept(m, n, q):
    """P(X <= m) for X ~ Binomial(n, q)."""
    n = int(n)
    if q <= 0:
        return M(1)
    term = mp.exp(n * mp.log1p(-q)) if q < 1 else M(0)
    total = term
    for i in range(1, int(m) + 1):
        if q >= 1:
            return M(1) if m >= n else M(0)
        term = term * (n - i + 1) / i * q / (1 - q)
        total += term
    return total


def q_for(m, n, chance):
    """The chance of failing at which at most m of n fail with this chance."""
    if m == 0:
        return -mp.expm1(mp.log(chance) / n)
    # On ln(q/(1 - q)), from the normal-size guess, by bisection then findroot.
    f = lambda v: mp.log(accept(m, n, mp.exp(v) / (1 + mp.exp(v)))) - mp.log(chance)
    lo, hi = M(-60), M(60)
    for _ in range(200):
        mid = (lo + hi) / 2
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    return mp.exp(lo) / (1 + mp.exp(lo))


def goal_location(s, sigma):
    """mu of a product that only just meets the requirement."""
    family, base = s['family'], BASE[s['family']]
    value = M(s['value'])
    if s['goal'] == 'scale':
        return y_of(family, value)
    if s['goal'] == 'reliability':
        r = M(s['at']) / 100
        return y_of(family, value) - sigma * quantile(base, 1 - r, r)
    if s['goal'] == 'percentile':
        p = M(s['at']) / 100
        return y_of(family, value) - sigma * quantile(base, p)
    # The mean life.
    if family in ('weibull', 'exponential'):
        return mp.log(value) - mp.loggamma(1 + sigma)
    if family == 'lognormal':
        return mp.log(value) - sigma ** 2 / 2
    if family == 'loglogistic':
        check(sigma < 1, 'the mean exists')
        return mp.log(value) - mp.loggamma(1 + sigma) - mp.loggamma(1 - sigma)
    offset = {'sev': -mp.euler, 'lev': mp.euler}.get(base, M(0))
    return value - sigma * offset


CHANCES = [50, 80, 90, 95]


def demonstration(s):
    family, base = s['family'], BASE[s['family']]
    sigma = sigma_of(family, s.get('shape'))
    mu = goal_location(s, sigma)
    a = (100 - M(s['level'])) / 100
    solve = 'time' if s['sizes'] else 'size'
    rows, passing, r99 = [], [], []
    for m in s['failures']:
        for given in s['sizes'] or s['times']:
            if solve == 'time':
                n = int(given)
                if n <= m:
                    rows.append(dict(failures=m, size=n, time=None, reliability=None, confidence=None))
                    passing.append([None] * len(CHANCES))
                    continue
                q = q_for(m, n, a)
                y = mu + sigma * quantile(base, q)
            else:
                y = y_of(family, given)
                q = cdf(base, (y - mu) / sigma)
                # The smallest N that passes: from the closed form without failures, then up or down.
                lo, hi = m, max(m + 1, 1)
                while accept(m, hi, q) > a:
                    lo, hi = hi, 2 * hi
                while hi - lo > 1:
                    mid = (lo + hi) // 2
                    if accept(m, mid, q) <= a:
                        hi = mid
                    else:
                        lo = mid
                n = hi
            t = t_of(family, y)
            rows.append(dict(failures=m, size=n, time=t, reliability=1 - q if q > M('0.5') else sf(base, (y - mu) / sigma),
                             confidence=100 * (1 - accept(m, n, q))))
            improve = lambda chance: (lambda gap: mp.exp(gap) if family in LOG else gap)(y - mu - sigma * quantile(base, q_for(m, n, chance)))
            passing.append([improve(M(c) / 100) for c in CHANCES])
            r99.append(improve(M('0.99')))
    top = (min(max(r99), M(10)) if family in LOG else max(r99)) if r99 else None
    out = dict(plan='demonstration', solve=solve, scale=show_location(family, mu), sigma=sigma, rows=rows, passing=passing, top=top)
    if family == 'exponential':
        out['total'] = []
        for m in s['failures']:
            factor = mp.findroot(lambda x: mp.gammainc(m + 1, x, mp.inf, regularized=True) - a, m + 1 + upper_z(a) * mp.sqrt(m + 1) if a < 0.5 else m + M('0.7'))
            out['total'].append(dict(failures=m, factor=factor, total=factor * mp.exp(mu)))
    return out


# ---- The information a unit is expected to give, in units of sigma^-2. ----

def slopes(base, z):
    """d ln f/dz and d^2 ln f/dz^2."""
    if base == 'sev':
        return 1 - mp.exp(z), -mp.exp(z)
    if base == 'lev':
        return mp.exp(-z) - 1, -mp.exp(-z)
    if base == 'normal':
        return -z, M(-1)
    f = 1 / (1 + mp.exp(-z))
    return 1 - 2 * f, -2 * f * (1 - f)


def information(base, stops=None, cuts=None):
    """I for right censoring at z = stops (None for none), or for inspections at the zs in cuts."""
    if cuts is not None:
        edges = [-mp.inf] + list(cuts) + [mp.inf]
        i11 = i12 = i22 = M(0)
        for a, b in zip(edges, edges[1:]):
            fa, fb = (M(0) if v in (-mp.inf, mp.inf) else pdf(base, v) for v in (a, b))
            za, zb = (M(0) if v in (-mp.inf, mp.inf) else v * pdf(base, v) for v in (a, b))
            if a == -mp.inf or b == mp.inf:
                p = cdf(base, b) if a == -mp.inf else sf(base, a)
            else:
                p = sf(base, a) - sf(base, b) if a > 0 else cdf(base, b) - cdf(base, a)
            d1, d2 = -(fb - fa), -(zb - za)
            i11 += d1 * d1 / p
            i12 += d1 * d2 / p
            i22 += d2 * d2 / p
        return i11, i12, i22
    top = mp.inf if stops is None else stops
    # -E of the second derivatives in (mu, sigma): f'' = psi', mixed: psi + z psi', and 1 + 2 z psi + z^2 psi'.
    def terms(z):
        d, dd = slopes(base, z)
        return -dd, -(d + z * dd), -(1 + 2 * z * d + z * z * dd)
    lo = {'sev': M(-110), 'lev': M(-6), 'normal': M(-16), 'logistic': M(-110)}[base]
    hi = {'sev': M(6), 'lev': M(110), 'normal': M(16), 'logistic': M(110)}[base]
    end = min(top, hi)
    lo = min(lo, end - (110 if base in ('sev', 'logistic') else 8))
    grid = [lo] + [v for v in map(M, (-60, -30, -15, -9, -6, -4, -2.5, -1, 0, 1, 2.5, 4, 6, 9, 15, 30, 60)) if lo < v < end] + [end]
    # Quadrature stops on an absolute error, so a small chance of failing is taken relative to f at the end.
    scale = pdf(base, end) if end < 0 else M(1)
    out = [mp.quad(lambda z: terms(z)[k] * pdf(base, z) / scale, grid, method='gauss-legendre') * scale for k in range(3)]
    if stops is not None:
        # The survivors: ln S has slope -h and second derivative -(h' ), h = f/S, h' = h (psi + h).
        h = pdf(base, top) / sf(base, top)
        d, _ = slopes(base, top)
        dh = h * (d + h)
        s = sf(base, top)
        out[0] += s * dh
        out[1] += s * (h + top * dh)
        out[2] += s * (2 * top * h + top * top * dh)
    return tuple(out)


def solve3(m, c):
    """m^-1 c for a small symmetric matrix."""
    return list(mp.lu_solve(mp.matrix(m), mp.matrix(c)))


def variance(i, c, known):
    """c' I^-1 c over (mu, sigma), or over mu alone when sigma is known."""
    if known:
        return c[0] ** 2 / i[0]
    det = i[0] * i[2] - i[1] ** 2
    return (c[0] ** 2 * i[2] - 2 * c[0] * c[1] * i[1] + c[1] ** 2 * i[0]) / det


def censoring(s, k=0):
    """The stopping time of level k or the inspections, as y."""
    if s['censor'] == 'inspections':
        return 'cuts', [y_of(s['family'], t) for t in s['stops']]
    if s['censor'] == 'time':
        return 'time', y_of(s['family'], s['stops'][k if len(s['stops']) > 1 else 0])
    return s['censor'], None


def unit_information(s, mu, sigma, k=0):
    """I at a location, and the chance of failing in the test."""
    base = BASE[s['family']]
    how, at = censoring(s, k)
    if how == 'cuts':
        zs = [(y - mu) / sigma for y in at]
        return information(base, cuts=zs), cdf(base, zs[-1])
    if how == 'none':
        return information(base), M(1)
    z = quantile(base, M(s['stops'][0]) / 100) if how == 'percent' else (at - mu) / sigma
    return information(base, stops=z), cdf(base, z)


def target(s, mu, sigma):
    """(the estimate, its z, (1, z)), for a percentile or a reliability at a time."""
    base = BASE[s['family']]
    if s['target'] == 'percentile':
        z = quantile(base, M(s['targetAt']) / 100)
        return t_of(s['family'], mu + sigma * z), z
    z = (y_of(s['family'], s['targetAt']) - mu) / sigma
    return sf(base, z), z


def bounds(s, estimate, z, v, n, sigma):
    """The interval's ends for n units, v the variance factor in units of sigma^2 (or of z)."""
    a = (100 - M(s['level'])) / 100
    u = upper_z(a / 2 if s['sides'] == 'two' else a)
    base = BASE[s['family']]
    half = u * mp.sqrt(v / n)
    if s['target'] == 'reliability':
        lower, upper = sf(base, z + half), sf(base, z - half)
    elif s['family'] in LOG:
        lower, upper = estimate * mp.exp(-sigma * half), estimate * mp.exp(sigma * half)
    else:
        lower, upper = estimate - sigma * half, estimate + sigma * half
    return (None if s['sides'] == 'one' and s['bound'] == 'upper' else lower,
            None if s['sides'] == 'one' and s['bound'] == 'lower' else upper)


def gap_of(s, estimate, z, precision, sigma):
    """How far the wanted bound is from the estimate on the interval's scale, in units of sigma or z; None if no
    interval reaches so far."""
    d, base = M(precision), BASE[s['family']]
    low = s['bound'] == 'lower'
    if s['target'] == 'reliability':
        end = estimate - d if low else estimate + d
        if not 0 < end < 1:
            return None
        return abs(quantile(base, 1 - end, end) - z)
    if s['family'] in LOG:
        if low and d >= estimate:
            return None
        return abs(mp.log(estimate - d if low else estimate + d) - mp.log(estimate)) / sigma
    return d / sigma


def confidence(s, gap, v, n):
    c = cdf('normal', gap / mp.sqrt(v / n))
    return 100 * (2 * c - 1 if s['sides'] == 'two' else c)


def describe(s, estimate, z, v, n, sigma, precision, chance):
    lower, upper = bounds(s, estimate, z, v, n, sigma)
    distance = estimate - lower if s['bound'] == 'lower' else upper - estimate
    row = dict(precision=None if precision is None else M(precision), size=n, lower=lower, upper=upper, distance=distance,
               confidence=None if precision is None else confidence(s, gap_of(s, estimate, z, precision, sigma), v, n), failures=n * chance)
    return row


def least_units(s):
    return 1 if s['family'] == 'exponential' or s.get('known') else 2


def estimation(s):
    family, base = s['family'], BASE[s['family']]
    pts = s['points']
    if s['planning'] == 'percentiles':
        zs = [quantile(base, M(p['percent']) / 100) for p in pts]
        ys = [y_of(family, p['time']) for p in pts]
        sigma = (ys[1] - ys[0]) / (zs[1] - zs[0])
        mu = ys[0] - sigma * zs[0]
    elif s['planning'] == 'percentile':
        sigma = sigma_of(family, s.get('shape'))
        mu = y_of(family, pts[0]['time']) - sigma * quantile(base, M(pts[0]['percent']) / 100)
    else:
        sigma, mu = sigma_of(family, s.get('shape')), y_of(family, s['scale'])
    estimate, z = target(s, mu, sigma)
    i, failing = unit_information(s, mu, sigma)
    known = s.get('known', False) or family == 'exponential'
    v = variance(i, (M(1), z), known)
    a = (100 - M(s['level'])) / 100
    u = upper_z(a / 2 if s['sides'] == 'two' else a)
    rows = []
    for d in s['precisions']:
        gap = gap_of(s, estimate, z, d, sigma)
        if gap is None:
            rows.append(dict(precision=M(d), size=None, lower=None, upper=None, distance=None, confidence=None, failures=None))
            continue
        n = max(int(mp.ceil(v * (u / gap) ** 2)), least_units(s))
        rows.append(describe(s, estimate, z, v, n, sigma, d, failing))
    for n in s['sizes']:
        rows.append(describe(s, estimate, z, v, int(n), sigma, None, failing))
    return dict(plan='estimation', solve='size' if s['precisions'] else 'precision', scale=show_location(family, mu), sigma=sigma,
                estimate=estimate, failing=failing, variance=v * (sigma ** 2 if s['target'] == 'percentile' else 1), rows=rows)


# ---- Accelerated plans. ----

def x_of(relation, stress):
    stress = M(stress)
    if relation == 'arrhenius':
        return 1 / (BOLTZMANN * (stress + M('273.15')))
    if relation == 'inverse':
        return 1 / (stress + M('273.15'))
    return mp.log(stress) if relation == 'log' else stress


def stress_of(relation, x):
    if relation == 'arrhenius':
        return 1 / (BOLTZMANN * x) - M('273.15')
    if relation == 'inverse':
        return 1 / x - M('273.15')
    return mp.exp(x) if relation == 'log' else x


class Accelerated:
    def __init__(self, s):
        self.s = s
        family, base = s['family'], BASE[s['family']]
        self.sigma = sigma_of(family, s.get('shape'))
        self.x0 = x_of(s['relation'], s['design'])
        pts = [(x_of(s['relation'], p['stress']), y_of(family, p['time']) - self.sigma * quantile(base, M(p['percent']) / 100)) for p in s['points']]
        if len(pts) == 2:
            self.b1 = (pts[1][1] - pts[0][1]) / (pts[1][0] - pts[0][0])
        else:
            self.b1 = M(s['slope'])
        self.b0 = pts[0][1] - self.b1 * pts[0][0]
        self.known = family == 'exponential'
        self.mu0 = self.at(self.x0)
        self.estimate, self.z = target(s, self.mu0, self.sigma)
        self.c = [M(1), M(0)] + ([] if self.known else [self.z])
        self.xs = [x_of(s['relation'], v) for v in s['stresses']]
        self.level = [self.piece(x, k) for k, x in enumerate(self.xs)]

    def at(self, x):
        return self.b0 + self.b1 * x

    def piece(self, x, k=0):
        """J' I J in (mu at the design stress, b1, sigma), and the chance of failing."""
        (i11, i12, i22), failing = unit_information(self.s, self.at(x), self.sigma, k)
        d = x - self.x0
        if self.known:
            return mp.matrix([[i11, i11 * d], [i11 * d, i11 * d * d]]), failing
        return mp.matrix([[i11, i11 * d, i12], [i11 * d, i11 * d * d, i12 * d], [i12, i12 * d, i22]]), failing

    def v(self, w, pieces=None):
        pieces = pieces or self.level
        m = pieces[0][0] * 0
        for share, (p, _) in zip(w, pieces):
            m += share * p
        u = mp.lu_solve(m, mp.matrix(self.c))
        return (mp.matrix(self.c).T * u)[0], u

    def best_shares(self):
        """The c-optimal shares over the levels, by every pair and triple and the equivalence theorem."""
        n = len(self.xs)
        for size in range(2, min(n, 4) + 1):
            for chosen in itertools.combinations(range(n), size):
                pieces = [self.level[k] for k in chosen]
                def gradient(*w):
                    w = list(w) + [1 - sum(w)]
                    _, u = self.v(w, pieces)
                    d = [(u.T * p * u)[0] for p, _ in pieces]
                    return [x - d[-1] for x in d[:-1]]
                try:
                    start = [M(1) / size] * (size - 1)
                    # A few steps of the multiplicative algorithm give a start inside.
                    w = [M(1) / size] * size
                    for _ in range(60):
                        v, u = self.v(w, pieces)
                        w = [x * (u.T * p * u)[0] / v for x, (p, _) in zip(w, pieces)]
                    if min(w) < M('1e-6'):
                        continue
                    start = w[:-1]
                    found = mp.findroot(gradient if size > 2 else (lambda x: gradient(x)[0]), start if size > 2 else start[0], tol=M('1e-60'))
                    found = [found] if size == 2 else list(found)
                except (ValueError, ZeroDivisionError):
                    continue
                w = found + [1 - sum(found)]
                if min(w) <= 0:
                    continue
                v, u = self.v(w, pieces)
                if all((u.T * p * u)[0] <= v * (1 + M('1e-25')) for p, _ in self.level):
                    out = [M(0)] * n
                    for k, x in zip(chosen, w):
                        out[k] = x
                    return out
        raise SystemExit('no best shares')

    def pair(self, x):
        """The best shares of a level at x and the highest level, and their variance."""
        high = self.level[self.high]
        low = self.piece(x, self.high)
        def gap(y):
            v, u = self.v([y, 1 - y], [low, high])
            return (u.T * (low[0] - high[0]) * u)[0] / v
        # The variance is convex in the share, so its slope has one root.
        y = mp.findroot(gap, (M('1e-9'), 1 - M('1e-9')), solver='anderson', tol=M(10) ** (2 - 2 * mp.mp.dps + 6), maxsteps=200, verify=False)
        return y, self.v([y, 1 - y], [low, high])[0]

    def best_pair(self):
        """The best low level between the design stress and the highest one, or None if it is best to test at the design stress."""
        self.high = max(range(len(self.xs)), key=lambda k: abs(self.xs[k] - self.x0))
        xh = self.xs[self.high]
        mp.mp.dps = 20
        def worth(x):
            # Where hardly a unit fails, 20 digits say nothing of the information, and it is worth nothing.
            return self.pair(x)[1] if self.piece(x, self.high)[1] > M('1e-6') else mp.inf
        steps = 20
        values = []
        for k in range(1, steps):
            x = self.x0 + (xh - self.x0) * k / steps
            values.append((worth(x), x))
        # Testing at the design stress alone.
        i, _ = unit_information(self.s, self.mu0, self.sigma, self.high)
        alone = variance(i, (M(1), self.z), self.known)
        best = min(values)
        if alone <= best[0]:
            mp.mp.dps = 40
            return None
        lo, hi = best[1] - (xh - self.x0) / steps, best[1] + (xh - self.x0) / steps
        # Golden section to a start, then the derivative of the variance over the best shares.
        for _ in range(8):
            a, b = lo + (hi - lo) * M('0.382'), lo + (hi - lo) * M('0.618')
            if worth(a) < worth(b):
                hi = b
            else:
                lo = a
        mp.mp.dps = 40
        start = (lo + hi) / 2
        h = abs(xh - self.x0) * M('1e-10')
        slope = lambda x: (self.pair(x + h)[1] - self.pair(x - h)[1]) / (2 * h)
        x = mp.findroot(slope, (start, start + (xh - self.x0) * M('1e-5')), tol=M('1e-36'))
        share, v = self.pair(x)
        return x, share, v


def allocate(shares, n):
    """n units in these shares, by the largest remainder."""
    parts = [M(n) * w for w in shares]
    whole = [int(mp.floor(p + M('1e-9'))) for p in parts]
    left = n - sum(whole)
    order = sorted((k for k in range(len(parts)) if shares[k] > 0), key=lambda k: (-round(float(parts[k] - whole[k]), 9), k))
    for k in order[:left]:
        whole[k] += 1
    return whole


def accelerated(s):
    plan = Accelerated(s)
    family, sigma = s['family'], plan.sigma
    n_levels = len(plan.xs)
    if s['allocation'] == 'optimal':
        shares = plan.best_shares()
    elif s['allocation'] == 'equal':
        shares = [M(1) / n_levels] * n_levels
    else:
        total = sum(map(M, s['weights']))
        shares = [M(w) / total for w in s['weights']]
    v, _ = plan.v(shares)
    a = (100 - M(s['level'])) / 100
    u = upper_z(a / 2 if s['sides'] == 'two' else a)

    def row(n, d):
        units = allocate(shares, n)
        try:
            vn = plan.v([M(k) / n for k in units])[0]
        except ZeroDivisionError:
            vn = None
        out = describe(s, plan.estimate, plan.z, vn, n, sigma, d, M(1))
        out['units'] = units
        out['failures'] = [k * f for k, (_, f) in zip(units, plan.level)]
        return out, vn

    rows = []
    for d in s['precisions']:
        gap = gap_of(s, plan.estimate, plan.z, d, sigma)
        if gap is None:
            rows.append(dict(precision=M(d), size=None, lower=None, upper=None, distance=None, confidence=None, failures=None, units=None))
            continue
        n = max(int(mp.ceil(v * (u / gap) ** 2)), least_units(s) + 1)
        while True:
            units = allocate(shares, n)
            if sum(k > 0 for k in units) >= 2 and u * mp.sqrt(plan.v([M(k) / n for k in units])[0] / n) <= gap:
                break
            n += 1
        rows.append(row(n, d)[0])
    for n in s['sizes']:
        rows.append(row(int(n), None)[0])
    levels = [dict(stress=M(q), scale=show_location(family, plan.at(x)), share=w, failing=f,
                   factor=mp.exp(plan.mu0 - plan.at(x)) if family in LOG else None)
              for q, x, w, (_, f) in zip(s['stresses'], plan.xs, shares, plan.level)]
    scale2 = sigma ** 2 if s['target'] == 'percentile' else 1
    found = plan.best_pair()
    best = None
    if found:
        x, share, vb = found
        best = dict(stress=stress_of(s['relation'], x), share=share, variance=vb * scale2, failing=plan.piece(x, plan.high)[1])
    return dict(plan='accelerated', solve='size' if s['precisions'] else 'precision', scale=show_location(family, plan.mu0), sigma=sigma,
                intercept=plan.b0, slope=plan.b1, estimate=plan.estimate, variance=v * scale2, levels=levels, best=best, rows=rows)


# ---- The cases. ----

DEMO = dict(plan='demonstration', family='weibull', level=95, goal='scale', value=None, at=None, shape=None, failures=[0], sizes=[], times=[])
EST = dict(plan='estimation', family='weibull', level=95, target='percentile', targetAt=None, planning='parameters', shape=None, scale=None, known=False,
           points=[], censor='none', stops=[], precisions=[], sizes=[], bound='lower', sides='one')
ACC = dict(plan='accelerated', family='weibull', level=95, target='percentile', targetAt=None, shape=None, points=[], relation='arrhenius', design=None,
           stresses=[], slope=None, allocation='optimal', weights=[], censor='time', stops=[], precisions=[], sizes=[], bound='lower', sides='two')


def plain(v):
    if isinstance(v, mp.mpf):
        return float(v)
    if isinstance(v, dict):
        return {k: plain(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [plain(x) for x in v]
    return v


def main():
    cases = []

    def case(label, start, **settings):
        s = {**start, **settings}
        out = {'demonstration': demonstration, 'estimation': estimation, 'accelerated': accelerated}[s['plan']](s)
        cases.append(dict(label=label, input=s, output=plain(out)))
        return out

    # The e-Handbook's test length guide table, section 8.3.1.1.
    table = {0: '.693 .916 1.39 1.61 2.30 3.00', 1: '1.68 2.02 2.69 2.99 3.89 4.74', 2: '2.67 3.11 3.92 4.28 5.32 6.30',
             3: '3.67 4.18 5.11 5.52 6.68 7.75', 4: '4.67 5.24 6.27 6.72 7.99 9.15', 5: '5.67 6.29 7.42 7.90 9.28 10.51',
             6: '6.67 7.35 8.56 9.07 10.53 11.84', 7: '7.67 8.38 9.68 10.23 11.77 13.15', 8: '8.67 9.43 10.80 11.38 13.00 14.43',
             9: '9.67 10.48 11.91 12.52 14.21 15.70', 10: '10.67 11.52 13.02 13.65 15.40 16.96', 15: '15.67 16.69 18.48 19.23 21.29 23.10',
             20: '20.68 21.84 23.88 24.73 27.05 29.06'}
    for j, level in enumerate([50, 60, 75, 80, 90, 95]):
        out = case(f'The e-Handbook\'s test length guide at {level}%', DEMO, family='exponential', goal='mean', value=1, level=level,
                   failures=sorted(table), sizes=[30])
        for row in out['total']:
            printed = table[row['failures']].split()[j]
            digits = len(printed.split('.')[1])
            # Ten of the page's 78 factors part from the chi-square's in their last digit (20.68 for 20.6676).
            check(abs(row['factor'] - M(printed)) <= M(10) ** -digits * M('1.25'),
                  f'e-Handbook factor {row["failures"]} at {level}%: {mp.nstr(row["factor"], 8)} against {printed}')
    out = case('The e-Handbook\'s 200-hour example', DEMO, family='exponential', goal='mean', value=200, level=90, failures=[0, 3, 4], sizes=[1, 5, 10])
    check(abs(out['total'][2]['total'] - 1598) < 1 and abs(out['total'][1]['total'] - 1336) < 1 and abs(out['total'][0]['total'] - 460) < 1, '200 hours')

    # The Learn article: 95% of LED drivers must last 1000 h, shown with 90% confidence.
    article = dict(goal='reliability', at=95, value=1000, level=90)
    out = case('The Learn article: one life, no failure', DEMO, shape=2, times=[1000, 1500, 2000], **article)
    check([r['size'] for r in out['rows']] == [45, 20, 12], 'the article\'s 45, 20 and 12')
    out = case('The Learn article: ten rigs', DEMO, shape=2, sizes=[10], **article)
    check(abs(out['rows'][0]['time'] - 2120) < 2, 'the article\'s 2120 h')
    for shape, sizes in ((M('1.5'), [45, 33, 25, 16, 12]), (2, [45, 29, 20, 12, 8]), (3, [45, 23, 14, 6, 3])):
        out = case(f'The Learn article: the table at shape {mp.nstr(M(shape), 3)}', DEMO, shape=float(shape), times=[1000, 1250, 1500, 2000, 2500], **article)
        check([r['size'] for r in out['rows']] == sizes, f'the article\'s table at {shape}: {[r["size"] for r in out["rows"]]}')
    out = case('The Learn article: one failure allowed', DEMO, shape=2, failures=[1], times=[1000, 1500], **article)
    check([r['size'] for r in out['rows']] == [77, 35], 'the article\'s 77 and 35')
    out = case('The Learn article: 5000 h of mean life', DEMO, family='exponential', goal='mean', value=5000, level=90, failures=[0, 1], sizes=[10, 20])
    check([round(float(r['total'])) for r in out['total']] == [11513, 19449], 'the article\'s unit-hours')
    out = case('The Learn article: 95% confidence', DEMO, shape=2, goal='reliability', at=95, value=1000, level=95, times=[1000])
    check(out['rows'][0]['size'] == 59, 'the article\'s 59')
    # The closed forms without failures.
    check(close(math.ceil(mp.log(M('0.1')) / mp.log(M('0.95'))), 45), 'n = ln(1 - C)/ln R')

    case('Weibull, a scale to show', DEMO, shape=1.4, value=1500, failures=[0, 1, 2], sizes=[4, 12])
    case('Lognormal, a 5th percentile', DEMO, family='lognormal', shape=0.6, goal='percentile', at=5, value=800, level=90, failures=[0, 1], times=[800, 1600, 2400])
    case('Lognormal, a mean life by size', DEMO, family='lognormal', shape=0.6, goal='mean', value=5000, level=80, failures=[0, 2], sizes=[4, 12])
    case('Loglogistic, a mean life', DEMO, family='loglogistic', shape=0.4, goal='mean', value=2000, level=95, failures=[0, 1], sizes=[6])
    case('Normal, a mean life', DEMO, family='normal', shape=150, goal='mean', value=2000, level=95, failures=[0, 1, 3], sizes=[5, 20])
    case('Logistic, a reliability by time', DEMO, family='logistic', shape=90, goal='reliability', at=90, value=1500, level=90, failures=[0, 1], times=[1500, 1600])
    case('Smallest extreme value, a mean', DEMO, family='smallest-extreme', shape=80, goal='mean', value=1000, level=90, failures=[0], sizes=[8])
    case('Largest extreme value, a percentile', DEMO, family='largest-extreme', shape=80, goal='percentile', at=10, value=1000, level=90, failures=[0, 2], sizes=[8, 30])
    case('A very high reliability', DEMO, shape=2.5, goal='reliability', at=99.999, value=100, level=90, failures=[0, 1], times=[100, 400])
    case('More failures than units allow', DEMO, shape=2, value=500, failures=[2], sizes=[2, 3])
    case('Many failures allowed', DEMO, family='exponential', goal='mean', value=1000, level=90, failures=[20], times=[100, 1000])
    case('A level of 50%', DEMO, shape=2, value=500, level=50, failures=[0, 1], sizes=[2, 10])
    case('Times near 1e150', DEMO, shape=2, goal='reliability', at=90, value=1e150, level=90, times=[1e150, 2e150])
    case('Times near 1e-150', DEMO, family='lognormal', shape=0.5, goal='percentile', at=10, value=1e-150, level=90, failures=[0, 1], sizes=[12])

    rng = random.Random(1998)
    families = ['weibull', 'exponential', 'lognormal', 'loglogistic', 'smallest-extreme', 'normal', 'logistic', 'largest-extreme']
    for k in range(16):
        family = families[k % 8]
        log = family in LOG
        value = round(rng.uniform(200, 5000), 0)
        shape = round(rng.uniform(0.7, 4), 2) if family == 'weibull' else round(rng.uniform(0.2, 0.9), 2) if log else round(value * rng.uniform(0.02, 0.1), 1)
        goal = rng.choice(['scale', 'reliability', 'percentile', 'mean'])
        at = rng.choice([80, 90, 95, 99]) if goal == 'reliability' else rng.choice([1, 5, 10, 50]) if goal == 'percentile' else None
        by_size = rng.random() < 0.5
        case(f'Random demonstration {k + 1}', DEMO, family=family, shape=None if family == 'exponential' else shape, goal=goal, value=value, at=at,
             level=rng.choice([80, 90, 95, 99]), failures=[0, rng.randint(1, 5)], sizes=[rng.randint(8, 60)] if by_size else [],
             times=[] if by_size else [value if goal != 'percentile' else round(value * 1.1, 0)])

    # The information's closed forms.
    i = information('sev', stops=M('0.3'))
    check(close(i[0], cdf('sev', M('0.3')), 1e-25), 'the exponential\'s information')
    i = information('normal')
    check(close(i[0], 1, 1e-25) and abs(i[1]) < 1e-25 and close(i[2], 2, 1e-25), 'the normal\'s information')
    i = information('sev')
    check(close(i[0], 1, 1e-25) and close(i[1], 1 - mp.euler, 1e-25) and close(i[2], mp.pi ** 2 / 6 + (1 - mp.euler) ** 2, 1e-25), 'the Weibull\'s information')

    # Estimation plans. 8% of a pump's seals leak by 400 h, 30% by 1200 h.
    seals = dict(targetAt=10, planning='percentiles', points=[dict(percent=8, time=400), dict(percent=30, time=1200)], censor='time', stops=[1500])
    case('A 10th percentile from a test stopped early', EST, precisions=[100, 150, 250], **seals)
    case('The same, two-sided', EST, precisions=[100, 150], sides='two', **seals)
    case('The same, an upper bound', EST, precisions=[100, 150, 500], bound='upper', **seals)
    case('What given sizes give', EST, sizes=[20, 50, 200], sides='two', **seals)
    case('A lognormal\'s median, inspected', EST, family='lognormal', shape=0.7, scale=1200, targetAt=50, censor='inspections', stops=[250, 500, 1000, 2000],
         precisions=[200, 400], sides='two', level=90)
    case('A Weibull, no censoring, shape known', EST, shape=2, scale=1000, targetAt=10, known=True, precisions=[50, 100])
    case('A reliability at 1000 h', EST, shape=2, scale=3000, target='reliability', targetAt=1000, censor='percent', stops=[40], precisions=[0.05, 0.1, 0.95])
    case('A reliability, upper bound, loglogistic', EST, family='loglogistic', shape=0.4, scale=3000, target='reliability', targetAt=1500, censor='time',
         stops=[2500], precisions=[0.05, 0.02], bound='upper', sides='two')
    case('An exponential\'s mean time by percentile', EST, family='exponential', scale=5000, targetAt=50, censor='time', stops=[2000], precisions=[500, 1000])
    case('A normal\'s 1st percentile', EST, family='normal', shape=100, scale=2000, targetAt=1, censor='time', stops=[2000], precisions=[20, 50], sides='two')
    case('A logistic\'s percentile, inspected', EST, family='logistic', shape=60, scale=2000, targetAt=5, censor='inspections', stops=[1700, 1800, 1900, 2000, 2200],
         precisions=[30])
    case('A smallest extreme value\'s percentile', EST, family='smallest-extreme', shape=80, scale=1500, targetAt=10, censor='percent', stops=[60], sizes=[10, 100])
    case('A largest extreme value\'s percentile', EST, family='largest-extreme', shape=80, scale=1500, targetAt=10, censor='percent', stops=[60], sizes=[10, 100])
    case('Few failures expected', EST, shape=1.5, scale=100000, targetAt=1, censor='time', stops=[1000], precisions=[2000], sides='two')
    case('A shape and a percentile', EST, planning='percentile', shape=3, points=[dict(percent=5, time=700)], targetAt=1, censor='time', stops=[1500], precisions=[100])
    case('A precision past the estimate', EST, shape=2, scale=1000, targetAt=10, precisions=[400, 100])
    for k in range(12):
        family = families[k % 8]
        log = family in LOG
        scale = round(rng.uniform(500, 5000), 0)
        shape = round(rng.uniform(0.7, 4), 2) if family == 'weibull' else round(rng.uniform(0.2, 0.9), 2) if log else round(scale * rng.uniform(0.02, 0.1), 1)
        sigma = sigma_of(family, shape)
        time = lambda p: float(mp.nstr(t_of(family, y_of(family, scale) + sigma * quantile(BASE[family], M(p))), 4))
        censor = rng.choice(['none', 'time', 'percent', 'inspections'])
        stops = {'none': [], 'time': [time(0.4)], 'percent': [rng.choice([20, 50, 80])], 'inspections': [time(0.1), time(0.3), time(0.5), time(0.7)]}[censor]
        reliability = rng.random() < 0.4
        case(f'Random estimation {k + 1}', EST, family=family, shape=None if family == 'exponential' else shape, scale=scale,
             target='reliability' if reliability else 'percentile', targetAt=time(0.15) if reliability else rng.choice([1, 5, 10, 50]),
             censor=censor, stops=stops, sizes=[rng.randint(10, 100), rng.randint(200, 1000)], level=rng.choice([80, 90, 95, 99]),
             bound=rng.choice(['lower', 'upper']), sides=rng.choice(['one', 'two']))

    # Accelerated plans. An LED driver's capacitor: lognormal, stressed by temperature.
    capacitor = dict(family='lognormal', shape=0.35, relation='arrhenius', design=45, points=[dict(percent=50, time=2600, stress=75)], slope=0.9,
                     stops=[3000], targetAt=10)
    case('Capacitors, best shares of three levels', ACC, stresses=[65, 75, 85], precisions=[4000, 8000], **capacitor)
    case('Capacitors, equal shares', ACC, stresses=[65, 75, 85], allocation='equal', precisions=[4000], **capacitor)
    case('Capacitors, 4 to 2 to 1', ACC, stresses=[65, 75, 85], allocation='given', weights=[4, 2, 1], sizes=[70, 140], **capacitor)
    case('Capacitors, inspected', ACC, stresses=[65, 75, 85], sizes=[60], **{**capacitor, 'censor': 'inspections', 'stops': [500, 1000, 1500, 2000, 3000]})
    seal = dict(shape=2.8, points=[dict(percent=1, time=120, stress=40), dict(percent=60, time=120, stress=110)], design=35, stresses=[80, 95, 110], stops=[120])
    case('Hot seals, a reliability', ACC, target='reliability', targetAt=300, relation='linear', sizes=[90], **seal)
    case('Hot seals by Arrhenius, a percentile', ACC, targetAt=1, relation='arrhenius', precisions=[120], sides='one', **seal)
    case('A voltage\'s power law, four levels, times by level', ACC, family='weibull', shape=1.8, relation='log', design=120, stresses=[180, 210, 240, 280],
         points=[dict(percent=50, time=900, stress=240)], slope=-9, stops=[4000, 3000, 2000, 1000], targetAt=10, sizes=[80], level=90)
    case('An exponential by inverse temperature', ACC, family='exponential', relation='inverse', design=55, stresses=[85, 105, 125],
         points=[dict(percent=10, time=5000, stress=55), dict(percent=60, time=1000, stress=125)], stops=[2000], targetAt=10, precisions=[2000], sides='one')
    case('A normal life, no censoring', ACC, family='normal', shape=60, relation='linear', design=20, stresses=[40, 60], points=[dict(percent=50, time=1500, stress=20), dict(percent=50, time=700, stress=60)],
         censor='none', stops=[], targetAt=5, precisions=[50])
    case('A test that runs long enough at the design level', ACC, family='weibull', shape=2, relation='log', design=10, stresses=[12, 15],
         points=[dict(percent=50, time=900, stress=10)], slope=-3, stops=[5000], targetAt=10, sizes=[40], bound='upper', sides='one')
    for k in range(6):
        family = ['weibull', 'lognormal', 'loglogistic', 'exponential', 'weibull', 'lognormal'][k]
        shape = round(rng.uniform(0.8, 3.5), 2) if family == 'weibull' else round(rng.uniform(0.3, 0.9), 2)
        high = rng.choice([110, 120, 130])
        case(f'Random accelerated {k + 1}', ACC, family=family, shape=None if family == 'exponential' else shape, relation='arrhenius',
             design=rng.choice([40, 50]), stresses=[high - 30, high - 15, high], points=[dict(percent=60, time=600, stress=high)],
             slope=round(rng.uniform(0.5, 1.1), 2), stops=[1000], targetAt=rng.choice([1, 5, 10]), allocation=rng.choice(['optimal', 'equal']),
             sizes=[rng.randint(40, 200)], level=rng.choice([90, 95]), sides=rng.choice(['one', 'two']))

    # For the exponential, the best shares are |a_j|/sqrt(I_j).
    s = next(c for c in cases if c['label'] == 'An exponential by inverse temperature')['input']
    plan = Accelerated(s)
    shares = plan.best_shares()
    lo, hi = [k for k, w in enumerate(shares) if w > 0]
    a = [(plan.x0 - plan.xs[hi]) / (plan.xs[lo] - plan.xs[hi]), (plan.x0 - plan.xs[lo]) / (plan.xs[hi] - plan.xs[lo])]
    parts = [abs(q) / mp.sqrt(plan.level[k][0][0, 0]) for q, k in zip(a, (lo, hi))]
    check(close(shares[lo], parts[0] / sum(parts), 1e-20), 'the exponential\'s best shares')
    check(close(plan.v(shares)[0], sum(parts) ** 2, 1e-20), 'the exponential\'s least variance')

    json.dump({'source': 'scripts/references/testPlans.py (mpmath at 40 digits)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
