"""Reference values for individual distribution identification (P11), worked out by mpmath at 60
digits: 14 distributions and the Box-Cox and Johnson transformations fitted to the same values.

Apart from the engine:

- the fits by maximum likelihood come from lifeData.py (each likelihood from its definition with
  exact derivatives carried through every operation, Newton's method at 60 digits, thresholds by a
  scan of the profile likelihood on 200 values, or by the first value's rule); the normal and
  lognormal take the n - 1 standard deviation, their percentiles the standard error
  s sqrt(1/n + z^2/2n);
- A^2 = -n - sum (2i - 1)(ln F(x_i) + ln(1 - F(x_(n+1-i))))/n from F and 1 - F at 60 digits, with F at
  the rounded estimates' own unrounded values;
- Box-Cox's lambda as the root of the profile likelihood's derivative, worked from
  ((x/g)^lambda - 1)/lambda, g the geometric mean;
- Johnson's curves as Slifker and Shapiro print them (Technometrics 22, 1980, 239-246), with the
  quantiles of rank n Phi(zeta) + 1/2, at each z of 0.25, 0.26, ..., 1.25, the curve with the
  smallest A^2 kept.

p-values. The tables are those of D'Agostino and Stephens, Goodness-of-Fit Techniques (Marcel
Dekker, 1986), chapter 4 (4.11 and 4.14 the exponential, 4.17 the extreme value, 4.21 the gamma,
4.22 the logistic), and of Lockhart and Stephens, "Estimation and tests of fit for the
three-parameter Weibull distribution", Journal of the Royal Statistical Society B 56 (1994),
491-500, Table 1. The extreme value's points are also those of the e-Handbook's section 1.3.5.14,
and SciPy's `anderson` carries the exponential's, the extreme value's, the logistic's and the
3-parameter Weibull's.

Every point is checked here against the law it approximates. With parameters estimated by maximum
likelihood A^2 tends to sum lambda_j chi^2_1, the lambda_j the eigenvalues of A(I - B J^-1 B')A, with
A = diag(1/sqrt(j(j + 1))), B the scores' coefficients on the shifted Legendre polynomials and J the
information (Durbin 1973; Stephens 1976), whose tail Imhof's integral gives (Biometrika 48, 1961).
The tables' points have tails within 0.0022 of the p they stand for (0.0005 at 5% and below, but
the logistic's 0.0518 at 5%). The rows StatLab adds for a gamma of shape below 1, where
the published table ends, come from the same law, and at 1/shape = 0.45 the 3-parameter Weibull's
25% point is 0.459 by it, which keeps the row's step, where SciPy 1.18 carries 0.469 (a tail of
0.236).

The output is src/analyses/references/distribution-id.json. Run from the repository root (about
four minutes):

    python3 scripts/references/distributionId.py > src/analyses/references/distribution-id.json
"""
import json, math, os, sys

import mpmath as mp
import numpy as np
from scipy import special
from scipy.stats import anderson

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lifeData  # noqa: E402  the life-data fits, whose run waits behind its main guard
from lifeData import check, density, distribution, estimates, gamma_case, out, quantile, survival, threshold_case  # noqa: E402

mp.mp.dps = 60
PERCENTS = [0.135, 5, 50, 99.865]
SHARES = [0.00135, 0.05, 0.5, 0.99865]
LIFE = {'exponential': 'exponential', 'weibull': 'weibull', 'smallest-extreme': 'smallest-extreme', 'largest-extreme': 'largest-extreme',
        'logistic': 'logistic', 'loglogistic': 'loglogistic', 'lognormal': 'lognormal', 'normal': 'normal'}
THRESHOLDS = {'lognormal3': 'lognormal', 'weibull3': 'weibull', 'loglogistic3': 'loglogistic', 'exponential2': 'exponential'}

# ---- The tables. ----
EXPONENTIAL = [(0.25, 0.736), (0.20, 0.816), (0.15, 0.916), (0.10, 1.062), (0.05, 1.321), (0.025, 1.591), (0.01, 1.959), (0.005, 2.244), (0.0025, 2.534)]
EXTREME = [(0.25, 0.474), (0.10, 0.637), (0.05, 0.757), (0.025, 0.877), (0.01, 1.038)]
LOGISTIC = [(0.25, 0.426), (0.10, 0.563), (0.05, 0.660), (0.025, 0.769), (0.01, 0.906), (0.005, 1.010)]
GAMMA_P = [0.25, 0.10, 0.05, 0.025, 0.01, 0.005]
GAMMA = {
    0.05: [0.628, 0.900, 1.116, 1.340, 1.647, 1.885], 0.1: [0.585, 0.829, 1.022, 1.221, 1.493, 1.704],
    0.2: [0.543, 0.756, 0.923, 1.094, 1.328, 1.508], 0.3: [0.522, 0.720, 0.873, 1.029, 1.242, 1.406],
    0.5: [0.502, 0.685, 0.825, 0.967, 1.159, 1.306], 0.75: [0.491, 0.666, 0.799, 0.933, 1.114, 1.253],
    1: [0.486, 0.657, 0.786, 0.917, 1.092, 1.227], 2: [0.477, 0.643, 0.768, 0.894, 1.062, 1.190],
    3: [0.475, 0.639, 0.762, 0.886, 1.052, 1.178], 4: [0.473, 0.637, 0.759, 0.883, 1.048, 1.173],
    5: [0.472, 0.635, 0.758, 0.881, 1.045, 1.170], 6: [0.472, 0.635, 0.757, 0.880, 1.043, 1.168],
    8: [0.471, 0.634, 0.755, 0.878, 1.041, 1.165], 10: [0.471, 0.633, 0.754, 0.877, 1.040, 1.164],
    12: [0.471, 0.633, 0.754, 0.876, 1.038, 1.162], 15: [0.470, 0.632, 0.754, 0.876, 1.038, 1.162],
    20: [0.470, 0.632, 0.753, 0.875, 1.037, 1.161], math.inf: [0.470, 0.631, 0.752, 0.873, 1.035, 1.159],
}
WEIBULL_P = [0.5, 0.25, 0.15, 0.10, 0.05, 0.025, 0.01, 0.005]
WEIBULL3 = [
    [0.292, 0.395, 0.467, 0.522, 0.617, 0.711, 0.836, 0.931], [0.295, 0.399, 0.471, 0.527, 0.623, 0.719, 0.845, 0.941],
    [0.298, 0.403, 0.476, 0.534, 0.631, 0.728, 0.856, 0.954], [0.301, 0.408, 0.483, 0.541, 0.640, 0.738, 0.869, 0.969],
    [0.305, 0.414, 0.490, 0.549, 0.650, 0.751, 0.885, 0.986], [0.309, 0.421, 0.498, 0.559, 0.662, 0.765, 0.902, 1.007],
    [0.314, 0.429, 0.508, 0.570, 0.676, 0.782, 0.923, 1.030], [0.320, 0.438, 0.519, 0.583, 0.692, 0.802, 0.947, 1.057],
    [0.327, 0.448, 0.532, 0.598, 0.711, 0.824, 0.974, 1.089], [0.334, 0.459, 0.547, 0.615, 0.732, 0.850, 1.006, 1.125],
    [0.342, 0.472, 0.563, 0.636, 0.757, 0.879, 1.043, 1.167]]


def between(a, points):
    """The p-value of a: straight between two points, a bound beyond the ends."""
    points = [(mp.mpf(repr(p)), mp.mpf(repr(float(at)) if not isinstance(at, mp.mpf) else at)) for p, at in points]
    if a < points[0][1]:
        return [out(points[0][0]), '>']
    for (p0, a0), (p1, a1) in zip(points, points[1:]):
        if a < a1:
            return [out(p0 + (p1 - p0) * (a - a0) / (a1 - a0)), None]
    return [out(points[-1][0]), '<']


def row_of(table, keys, at):
    """A row between two, straight."""
    i = next((i for i in range(1, len(keys)) if at <= keys[i]), None)
    k0, k1 = keys[i - 1], keys[i]
    share = 1 - mp.mpf(k0) / at if k1 == math.inf else (at - mp.mpf(repr(k0))) / (mp.mpf(repr(k1)) - mp.mpf(repr(k0)))
    return [mp.mpf(repr(a)) + (mp.mpf(repr(b)) - mp.mpf(repr(a))) * share for a, b in zip(table[i - 1], table[i])]


def p_of(family, a, n, shape=None):
    n = mp.mpf(n)
    if family == 'exponential':
        return between(a * (1 + mp.mpf('0.6') / n), EXPONENTIAL)
    if family == 'exponential2':
        return between(a * (1 + mp.mpf('5.4') / n - 11 / n ** 2), EXPONENTIAL[:7])
    if family in ('weibull', 'smallest-extreme', 'largest-extreme'):
        return between(a * (1 + mp.mpf('0.2') / mp.sqrt(n)), EXTREME)
    if family in ('logistic', 'loglogistic'):
        return between(a * (1 + mp.mpf('0.25') / n), LOGISTIC)
    if family == 'gamma':
        keys = list(GAMMA)
        row = GAMMA[keys[0]] if shape <= keys[0] else row_of(list(GAMMA.values()), keys, shape)
        return between(a, list(zip(GAMMA_P, row)))
    if family == 'weibull3':
        c = min(1 / shape, mp.mpf('0.5'))
        return between(a, list(zip(WEIBULL_P, row_of(WEIBULL3, [i / 20 for i in range(11)], c) if c > 0 else WEIBULL3[0])))
    if family in ('normal', 'lognormal', 'box-cox', 'johnson'):
        a = a * (1 + mp.mpf('0.75') / n + mp.mpf('2.25') / n ** 2)
        if a >= 10:
            return [0.005, '<']
        if a >= mp.mpf('0.6'):
            p = mp.exp(mp.mpf('1.2937') - mp.mpf('5.709') * a + mp.mpf('0.0186') * a * a)
        elif a > mp.mpf('0.34'):
            p = mp.exp(mp.mpf('0.9177') - mp.mpf('4.279') * a - mp.mpf('1.38') * a * a)
        elif a > mp.mpf('0.2'):
            p = 1 - mp.exp(-mp.mpf('8.318') + mp.mpf('42.796') * a - mp.mpf('59.938') * a * a)
        else:
            p = 1 - mp.exp(-mp.mpf('13.436') + mp.mpf('101.14') * a - mp.mpf('223.73') * a * a)
        return [0.005, '<'] if p < mp.mpf('0.005') else [out(min(p, 1)), None]
    return None


# ---- The law of A^2. ----
def grid():
    """Gauss-Legendre panels in ln(u/(1 - u)): u, 1 - u and the weights of du."""
    x, w = np.polynomial.legendre.leggauss(20)
    edges = np.concatenate([np.linspace(-60, -12, 25), np.linspace(-12, 12, 41)[1:], np.linspace(12, 60, 25)[1:]])
    y = np.concatenate([(a + b) / 2 + (b - a) / 2 * x for a, b in zip(edges, edges[1:])])
    w = np.concatenate([(b - a) / 2 * w for a, b in zip(edges, edges[1:])])
    u, v = special.expit(y), special.expit(-y)
    return u, v, w * u * v


U, V, W = grid()
TERMS = 150
LEGENDRE = [np.ones_like(U), U - V]
for _j in range(1, TERMS):
    LEGENDRE.append(((2 * _j + 1) * (U - V) * LEGENDRE[_j] - _j * LEGENDRE[_j - 1]) / (_j + 1))
PSI = np.array([math.sqrt(2 * j + 1) * LEGENDRE[j] for j in range(1, TERMS + 1)])


def tail(scores, points):
    """P(A^2 > a) at each point, with the parameters of these scores estimated."""
    s = np.array(scores)
    b = (PSI * W) @ s.T
    j = np.arange(1, TERMS + 1)
    d = 1 / np.sqrt(j * (j + 1.0))
    lam = np.linalg.eigvalsh((np.eye(TERMS) - b @ np.linalg.solve((s * W) @ s.T, b.T)) * d[:, None] * d[None, :])
    lam = lam[lam > 1e-12]
    x, w = np.polynomial.legendre.leggauss(16)
    found = []
    for a in points:
        a = a - 1 / (TERMS + 1.0)  # the terms past the last, at their mean
        edges = np.linspace(0, 400 * math.pi / a, 401)
        t = ((edges[1:] + edges[:-1]) / 2)[:, None] + ((edges[1:] - edges[:-1]) / 2)[:, None] * x
        q = lam * t[:, :, None]
        f = np.sin(np.arctan(q).sum(-1) / 2 - a * t / 2) / (t * np.exp(np.log1p(q * q).sum(-1) / 4))
        found.append(0.5 + float(((f * w).sum(-1) * (edges[1:] - edges[:-1]) / 2).sum()) / math.pi)
    return found


def gamma_scores(k):
    x = np.where(U < 0.5, special.gammaincinv(k, U), special.gammainccinv(k, V))
    ln = np.where(x > 1e-200, np.log(np.maximum(x, 1e-300)), (np.log(U) + special.gammaln(k + 1)) / k)
    return [(ln - special.digamma(k)) * k, (np.where(x > 1e-200, x, 0) - k) / math.sqrt(k)]


def laws():
    exposed = -np.log(V)
    small = U < 1e-3
    exposed[small] = -np.log1p(-U[small])
    w = np.log(exposed)
    logit = np.log(U) - np.log(V)
    rows = []

    def add(name, shape, scores, points, most):
        for (p, a), t in zip(points, tail(scores, [a for _, a in points])):
            check(abs(t - p) <= most, f'{name} {shape}: a point at {a} for {p} has a tail of {t}')
            rows.append({'fitted': name, 'shape': None if shape == math.inf else shape, 'p': p, 'at': a, 'tail': round(t, 4)})
    add('exponential', None, [exposed - 1], EXPONENTIAL, 0.0018)
    add('extreme value', None, [exposed - 1, w * (exposed - 1) - 1], EXTREME, 0.0023)
    add('logistic', None, [U - V, logit * (U - V) - 1], LOGISTIC, 0.0021)
    for k, row in GAMMA.items():
        if k != math.inf:
            add('gamma', k, gamma_scores(k), list(zip(GAMMA_P, row)), 0.0011)
    z = np.where(U < 0.5, special.ndtri(U), -special.ndtri(V))
    add('gamma', math.inf, [z, z * z - 1], list(zip(GAMMA_P, GAMMA[math.inf])), 0.0011)
    for i, row in enumerate(WEIBULL3):
        c = i / 20
        both = [exposed - 1, w * (exposed - 1) - 1]
        # The threshold's score; at 1/shape = 0 its limit beyond the other two, and at 1/2 its
        # information has no end, so nothing is lost for estimating it.
        third = [w * w * (exposed - 1) - 2 * w] if c == 0 else [] if c == 0.5 else [np.exp(-c * w) * ((1 / c - 1) - exposed / c)]
        add('weibull3', None if c == 0 else 1 / c, both + third, list(zip(WEIBULL_P, row)), 0.0016)
    return rows


# ---- One data set. ----
def statistic(values):
    """A^2 from (F, 1 - F) of the values in order."""
    n = len(values)
    return -n - mp.fsum((2 * i + 1) * (mp.log(values[i][0]) + mp.log(values[n - 1 - i][1])) for i in range(n)) / n


def normal_fit(y):
    n = len(y)
    m = mp.fsum(y) / n
    s = mp.sqrt(mp.fsum((v - m) ** 2 for v in y) / (n - 1))
    return m, s, statistic([(mp.ncdf((v - m) / s), mp.ncdf((m - v) / s)) for v in sorted(y)])


def normal_percentile(m, s, n, q, z):
    u = quantile('normal', mp.mpf(repr(q)) / 100)
    se = s * mp.sqrt(mp.mpf(1) / n + u * u / (2 * n))
    return m + s * u, se, z


def box_cox(xs):
    """The lambda whose transformed values, on the scale the likelihood keeps, vary least."""
    n = len(xs)
    ln = [mp.log(x) for x in xs]
    g = mp.fsum(ln) / n
    w = [v - g for v in ln]

    def score(l):
        l = mp.mpf(l)
        if l == 0:
            l = mp.mpf(10) ** -20
        v = [mp.expm1(l * a) / l for a in w]
        dv = [(a * mp.exp(l * a) - b) / l for a, b in zip(w, v)]
        mean = mp.fsum(v) / n
        return mp.fsum((b - mean) * d for b, d in zip(v, dv))
    grid = [mp.mpf(i) / 4 for i in range(-20, 21)]
    with mp.workdps(25):
        s = [score(l) for l in grid]
    roots = [mp.findroot(score, (a, b), solver='anderson', tol=mp.mpf(10) ** -100, verify=False) for a, x, b, y in zip(grid, s, grid[1:], s[1:]) if x < 0 <= y]
    # The ends of the range StatLab searches.
    if not roots and all(v < 0 for v in s):
        return mp.mpf(5)
    if not roots and all(v > 0 for v in s):
        return mp.mpf(-5)
    check(len(roots) == 1, 'one Box-Cox lambda')
    return roots[0]


def curve_through(z, far_low, low, high, far_high):
    """Slifker and Shapiro's curve through the quantiles at -3z, -z, z and 3z, or None."""
    m, k, p = far_high - high, low - far_low, high - low
    if min(m, k, p) <= 0:
        return None
    middle, ratio = (high + low) / 2, m * k / p ** 2
    if abs(ratio - 1) < mp.mpf(10) ** -9:
        if m <= p * (1 + mp.mpf(10) ** -9):
            return None
        eta = 2 * z / mp.log(m / p)
        gamma = eta * mp.log((m / p - 1) / (p * mp.sqrt(m / p)))
        family, epsilon, lam = 'SL', middle - p / 2 * (m / p + 1) / (m / p - 1), None
    elif ratio < 1:
        u = (1 + p / m) * (1 + p / k)
        eta = z / mp.acosh(mp.sqrt(u) / 2)
        gamma = eta * mp.asinh((p / k - p / m) * mp.sqrt(u - 4) / (2 * (p * p / (m * k) - 1)))
        lam = p * mp.sqrt((u - 2) ** 2 - 4) / (p * p / (m * k) - 1)
        family, epsilon = 'SB', middle - lam / 2 + p * (p / k - p / m) / (2 * (p * p / (m * k) - 1))
    else:
        w = m / p + k / p
        eta = 2 * z / mp.acosh(w / 2)
        gamma = eta * mp.asinh((k / p - m / p) / (2 * mp.sqrt(ratio - 1)))
        lam = 2 * p * mp.sqrt(ratio - 1) / ((w - 2) * mp.sqrt(w + 2))
        family, epsilon = 'SU', middle + p * (k / p - m / p) / (2 * (w - 2))
    return {'z': z, 'family': family, 'gamma': gamma, 'eta': eta, 'epsilon': epsilon, 'lam': lam, 'ratio': ratio}


def through(b, x):
    """The transformed value, or None outside the curve's range."""
    past = x - b['epsilon']
    if b['family'] == 'SU':
        return b['gamma'] + b['eta'] * mp.asinh(past / b['lam'])
    if past <= 0 or b['family'] == 'SB' and past >= b['lam']:
        return None
    return b['gamma'] + b['eta'] * mp.log(past if b['family'] == 'SL' else past / (b['lam'] - past))


def johnson(xs):
    """The curve of the smallest A^2 over z, with its transformed values, and what every z gave."""
    n = len(xs)
    xs = sorted(xs)

    def at(p):
        rank = n * p + mp.mpf(1) / 2
        i = int(mp.floor(rank))
        return None if i < 1 or i >= n else xs[i - 1] + (rank - i) * (xs[i] - xs[i - 1])
    best, every = None, []
    for step in range(25, 126):
        z = mp.mpf(step) / 100
        every.append([step / 100, None, None])
        quantiles = [at(mp.ncdf(k * z)) for k in (-3, -1, 1, 3)]
        found = None if None in quantiles else curve_through(z, *quantiles)
        y = found and [through(found, x) for x in xs]
        if not found or None in y:
            continue
        mean, sd, a2 = normal_fit(y)
        every[-1] = [step / 100, found['family'], out(a2)]
        if best is None or a2 < best['a2']:
            best = {**found, 'y': y, 'mean': mean, 'sd': sd, 'a2': a2}
    return best, every


def inverse(b, y):
    u = (y - b['gamma']) / b['eta']
    if b['family'] == 'SU':
        return b['epsilon'] + b['lam'] * mp.sinh(u)
    return b['epsilon'] + (mp.exp(u) if b['family'] == 'SL' else b['lam'] / (1 + mp.exp(-u)))


def data_set(name, values, level=0.95, families=None, optimal=False):
    xs = [mp.mpf(v) for v in values]
    n = len(xs)
    order = sorted(xs)
    positive = order[0] > 0
    z = quantile('normal', (1 + mp.mpf(repr(level))) / 2)
    fits = {}
    exact = [('exact', float(v), None, 1) for v in order]
    likelihood = {}

    def life(family):
        """(theta, ln L, covariance, model) of a family without a threshold."""
        # A fit in units of a power of two near the values, so doubles start it well.
        model = lifeData.Model(family, exact)
        logs = model.logs
        found = model.maximum() if logs else None
        if not logs:
            unit, shift = 2.0 ** round(math.log2(float(order[-1] - order[0]))), float(order[0])
            near = lifeData.Model(family, [('exact', (float(v) - shift) / unit, None, 1) for v in order]).maximum()[0]
            found = model.newton([near[0] * unit + shift, near[1] + mp.log(unit)])
        check(found is not None, f'{name}: {family}')
        return (*found, model)

    for family in families or FAMILIES:
        if not positive and family in ('lognormal', 'exponential', 'weibull', 'gamma', 'loglogistic', 'box-cox'):
            fits[family] = {'left': 'positive'}
            continue
        if family in ('normal', 'lognormal'):
            y = xs if family == 'normal' else [mp.log(v) for v in xs]
            m, s, a2 = normal_fit(y)
            rows = []
            for q in PERCENTS:
                at, se, _ = normal_percentile(m, s, n, q, z)
                rows.append([out(at), out(se), out(at - z * se), out(at + z * se)] if family == 'normal' else
                            [out(mp.exp(at)), out(mp.exp(at) * se), out(mp.exp(at - z * se)), out(mp.exp(at + z * se))])
            fits[family] = {'parameters': [out(m), out(s)], 'ad': out(a2), 'p': p_of(family, a2, n), 'percentiles': rows}
        elif family == 'box-cox':
            best = box_cox(xs)
            lam = best if optimal else mp.mpf(round(float(best) * 2)) / 2
            y = [mp.log(v) if lam == 0 else v ** lam for v in xs]
            m, s, a2 = normal_fit(y)
            rows = []
            for q in PERCENTS:
                # A negative power turns the order round.
                u = quantile('normal', mp.mpf(repr(q)) / 100) * (1 if lam >= 0 else -1)
                se = s * mp.sqrt(mp.mpf(1) / n + u * u / (2 * n))
                at = m + s * u
                back = lambda v: out(mp.exp(v)) if lam == 0 else out(v ** (1 / lam)) if v > 0 else None
                ends = [back(at - z * se), back(at + z * se)]
                rows.append([back(at), None] + (ends if lam >= 0 else ends[::-1]))
            fits[family] = {'best': out(best), 'parameters': [out(lam), out(m), out(s)], 'ad': out(a2), 'p': p_of(family, a2, n), 'percentiles': rows}
        elif family == 'johnson':
            best, every = johnson(xs)
            p = p_of('johnson', best['a2'], n) if best else None
            if best is None or p[0] <= 0.1:
                fits[family] = {'left': 'no-curve'}
                continue
            rows = []
            for q in PERCENTS:
                at, se, _ = normal_percentile(best['mean'], best['sd'], n, q, z)
                rows.append([out(inverse(best, at)), None, out(inverse(best, at - z * se)), out(inverse(best, at + z * se))])
            fits[family] = {'curve': best['family'], 'z': out(best['z']),
                            'parameters': [out(best[k]) for k in ('gamma', 'eta', 'epsilon', 'lam') if best[k] is not None] + [out(best['mean']), out(best['sd'])],
                            'ad': out(best['a2']), 'p': p, 'percentiles': rows}
        elif family in ('gamma', 'gamma3'):
            entry = gamma_case(name, [float(v) for v in order], threshold=family == 'gamma3', level=level, percents=SHARES)
            if entry['kind'] == 'runs-off':
                fits[family] = {'left': 'runs-off'}
                continue
            likelihood[family] = entry['logLikelihood']
            # The fit again at 60 digits, for A^2 and the test.
            theta, value, _ = refit(order, entry, family)
            k, scale, lam = theta
            likelihood[family] = value
            a2 = statistic([(mp.gammainc(k, 0, (v - lam) / scale, regularized=True), mp.gammainc(k, (v - lam) / scale, regularized=True)) for v in order])
            fits[family] = {'parameters': [out(k), out(scale)] + ([out(lam)] if family == 'gamma3' else []), 'ad': out(a2),
                            'p': p_of(family, a2, n, k), 'held': entry['kind'] == 'first-failure',
                            'percentiles': [row[1:] for row in entry['percentiles']]}
            if family == 'gamma3' and entry['kind'] == 'estimated' and 'gamma' in likelihood:
                fits[family]['test'] = test(value, likelihood['gamma'])
        elif family in THRESHOLDS:
            entry = threshold_case(name, family, exact, level=level, percents=SHARES)
            if entry['kind'] == 'runs-off':
                fits[family] = {'left': 'runs-off'}
                continue
            held = entry['kind'] == 'first-failure'
            if held:
                # The rule again at 60 digits: Newton's method from the rounded threshold.
                lam = threshold_again(family, order, mp.mpf(entry['lambda']))
                model = lifeData.Model(family, exact, threshold=lam)
                theta, value, cov = model.newton([mp.mpf(v) for v in entry['theta']])
            else:
                model = lifeData.Model(family, exact)
                theta, value, cov = model.newton([mp.mpf(v) for v in entry['theta']])
                lam = theta[-1]
            a2 = statistic([life_shares(model, theta, v) for v in order])
            at = estimates(model, theta, cov, level, SHARES, ())
            fits[family] = {'parameters': life_parameters(family, theta, model) + [out(lam)], 'ad': out(a2),
                            'p': p_of(family, a2, n, 1 / mp.exp(theta[1]) if len(theta) > 1 else None), 'held': held, 'percentiles': [row[1:] for row in at['percentiles']]}
            if family == 'exponential2' and positive:
                share = (mp.fsum(order) / n - order[0]) / (mp.fsum(order) / n)
                fits[family]['test'] = [out(-2 * n * mp.log(share)), out(share ** (n - 1))]
            elif not held and positive:
                fits[family]['test'] = test(value, life(THRESHOLDS[family])[1])
        else:
            theta, value, cov, model = life(LIFE[family])
            likelihood[family] = value
            a2 = statistic([life_shares(model, theta, v) for v in order])
            at = estimates(model, theta, cov, level, SHARES, ())
            fits[family] = {'parameters': life_parameters(family, theta, model), 'ad': out(a2), 'p': p_of(family, a2, n),
                            'percentiles': [row[1:] for row in at['percentiles']]}
    print(name, file=sys.stderr, flush=True)
    return {'name': name, 'values': [float(v) for v in values], 'level': level, 'lambda': 'optimal' if optimal else 'rounded', 'percents': PERCENTS, 'fits': fits}


def test(with_threshold, without):
    statistic = 2 * (with_threshold - without)
    return [out(statistic), out(mp.erfc(mp.sqrt(statistic / 2)))]


def life_shares(model, theta, v):
    mu, eta, lam = model.unpack(theta)
    y = mp.log(v - lam.v) if model.logs else v
    z = (y - mu.v) / mp.exp(eta.v)
    return distribution(model.base, z), survival(model.base, z)


def life_parameters(family, theta, model):
    if family.startswith('weibull'):
        return [out(mp.exp(-theta[1])), out(mp.exp(theta[0]))]
    if family.startswith('exponential'):
        return [out(mp.exp(theta[0]))]
    return [out(theta[0]), out(mp.exp(theta[1]))]


def threshold_again(family, order, lam):
    """The threshold whose fit expects the least of n values where it was, at 60 digits."""
    n = len(order)
    if family == 'exponential2':
        return (n * order[0] - mp.fsum(order) / n) / (n - 1)
    check(family == 'weibull3', 'the first value\'s rule at 60 digits is written for the Weibull')

    def gap(v):
        model = lifeData.Model(family, [('exact', float(x), None, 1) for x in order], threshold=v)
        begin = [mp.log(mp.fsum(x - v for x in order) / n), mp.mpf(0)]
        theta = model.newton(begin)[0]
        sigma = mp.exp(theta[1])
        return order[0] - v - mp.exp(theta[0]) * mp.gamma(1 + sigma) * mp.mpf(n) ** -sigma
    return mp.findroot(gap, (lam, lam + (order[0] - lam) / 1000), solver='secant', tol=mp.mpf(10) ** -90, maxsteps=40, verify=False)


def refit(order, entry, family):
    """The gamma's (k, scale, lambda) and ln L at 60 digits from its rounded estimates."""
    lam = mp.mpf(entry['parameters']['threshold'][0])
    k, scale = mp.mpf(entry['parameters']['shape'][0]), mp.mpf(entry['parameters']['scale'][0])
    model = lifeData.Gamma([float(v) for v in order], None if entry['kind'] == 'estimated' else mp.mpf(0) if family == 'gamma' else lam)
    begin = [mp.log(k), mp.log(k * scale)] + ([lam] if entry['kind'] == 'estimated' else [])
    theta, value, _ = model.newton(begin)
    k = mp.exp(theta[0])
    return (k, mp.exp(theta[1]) / k, theta[2] if entry['kind'] == 'estimated' else lam if family == 'gamma3' else mp.mpf(0)), value, None


FAMILIES = ['normal', 'box-cox', 'lognormal', 'lognormal3', 'exponential', 'exponential2', 'weibull', 'weibull3', 'smallest-extreme', 'largest-extreme',
            'gamma', 'gamma3', 'logistic', 'loglogistic', 'loglogistic3', 'johnson']

# StatLab's own data. The Learn article's surface roughness of ground shafts (Ra, um).
ROUGHNESS = [0.114, 0.092, 0.144, 0.191, 0.258, 0.168, 0.127, 0.115, 0.219, 0.318, 0.179, 0.095, 0.107, 0.313, 0.174,
             0.077, 0.154, 0.098, 0.123, 0.130, 0.119, 0.202, 0.156, 0.125, 0.190, 0.227, 0.080, 0.144, 0.106, 0.149]
# The Johnson article's purity (%), bounded above, and the automated capability article's burr heights (um).
PURITY = [99.66, 99.77, 99.99, 99.91, 99.38, 99.80, 99.66, 99.83, 99.39, 99.85, 99.85, 99.99, 99.86, 99.89, 99.42,
          100.02, 99.30, 99.95, 99.73, 99.59, 99.65, 99.65, 99.87, 99.78, 99.98, 99.33, 99.80, 99.59, 99.92, 99.25]
BURRS = [39.5, 11.0, 35.9, 5.7, 17.4, 15.7, 13.5, 23.0, 14.6, 22.7, 17.2, 17.3, 2.9, 22.8, 44.5,
         16.8, 19.8, 7.7, 10.6, 32.5, 39.8, 14.5, 4.8, 23.0, 30.8, 10.6, 14.6, 3.9, 7.1, 11.1]
# Hours between stops of a press, bunched at the shortest, so a Weibull's threshold has no maximum.
STOPS = [2.1, 2.2, 2.4, 2.4, 2.9, 3.1, 3.8, 4.0, 5.2, 5.9, 7.3, 8.8, 11.6, 14.9, 21.7, 33.0]
# Departures of a dial from its master (um), either side of 0, with long tails both ways.
DIAL = [-3.1, 0.4, 0.2, -0.6, 1.1, -0.2, 0.0, 0.7, -1.3, 0.3, 4.2, -0.1, 0.6, -0.4, 0.9, -0.8, 0.1, 2.0, -0.3, 0.5, -1.9, 0.2, 1.4, -5.6, 0.8]


def main():
    cases = [
        data_set('roughness', ROUGHNESS),
        # The gamma's shape is near 200,000 there, too large for mpmath's series.
        data_set('purity', PURITY, level=0.9, families=[f for f in FAMILIES if f != 'gamma']),
        data_set('burrs', BURRS, optimal=True),
        data_set('stops', STOPS, families=[f for f in FAMILIES if f not in ('lognormal3', 'loglogistic3', 'gamma3')]),
        data_set('dial', DIAL),
        # The roughness a billion off, and tiny and huge.
        data_set('far', [1e9 + v for v in ROUGHNESS], families=[f for f in FAMILIES if f not in ('box-cox', 'gamma')]),
        data_set('small', [v * 1e-120 for v in ROUGHNESS], families=['normal', 'lognormal', 'exponential', 'weibull', 'largest-extreme', 'gamma', 'loglogistic', 'johnson']),
        data_set('large', [v * 1e120 for v in BURRS], families=['normal', 'lognormal', 'exponential', 'weibull', 'largest-extreme', 'gamma', 'loglogistic', 'johnson']),
    ]
    # SciPy's A^2, on its own fits, against ours; its logistic fit stops at fsolve's tolerance, which
    # leaves the statistic a few units in the fourth digit off.
    for case in cases[:3]:
        x = np.array(case['values'])
        for family, theirs in [('smallest-extreme', 'gumbel_l'), ('largest-extreme', 'gumbel_r'), ('logistic', 'logistic'), ('exponential', 'expon'), ('normal', 'norm')]:
            a2 = anderson(x, theirs, method='interpolate').statistic
            check(abs(a2 - case['fits'][family]['ad']) < (1e-3 if family == 'logistic' else 1e-6) * case['fits'][family]['ad'], f'SciPy\'s A^2 of the {family} on the {case["name"]}: {a2}')
    json.dump({'law': laws(), 'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
