"""What acceleratedLife.py and lifeRegression.py share: lives regressed on covariates at 60 digits.

The maximum likelihood is lifeData.py's Newton (its densities differentiated exactly by its jets),
from a line through the times, on covariates taken to mean 0 and spread 1 and carried back.
Everything a fit says, its tests and its checks are worked out here from that fit alone.
"""
import mpmath as mp
import numpy as np

import lifeData as L

mp.mp.dps = 60


def out(v):
    return None if v is None else L.out(v)


def number(v):
    """A number as it is typed in decimal."""
    return mp.mpf(repr(v)) if isinstance(v, float) else mp.mpf(v)


def z_of(level):
    return L.quantile('normal', (1 + number(level)) / 2)


def two_sided(z):
    return mp.erfc(abs(z) / mp.sqrt(2))


def chi2(x, df):
    x = max(x, mp.mpf(0))
    return {'chi': out(x), 'df': df, 'p': out(mp.gammainc(mp.mpf(df) / 2, x / 2, mp.inf, regularized=True))}


class Fit:
    """mu = b0 + sum bj xj and ln sigma, with their covariance, in the covariates' own units."""

    def __init__(self, family, data, covariates=(), sigma=None):
        self.family, self.data = family, data
        self.base, self.logs, _, fixed = L.FAMILIES[family]
        self.held = sigma is not None or fixed
        n = len(data)
        k = len(covariates)
        centers = [mp.fsum(c) / n for c in covariates]
        spreads = [mp.sqrt(mp.fsum((v - m) ** 2 for v in c) / n) for c, m in zip(covariates, centers)]
        # Scaled further, the times come to a size the simplex can start from.
        ts = [mp.mpf(t) for row in data for t in (row[1], row[2]) if t is not None and (not self.logs or t > 0)]
        if self.logs:
            self.unit, shift = mp.exp(mp.fsum(mp.log(t) for t in ts) / len(ts)), mp.mpf(0)
        else:
            shift = mp.fsum(ts) / len(ts)
            self.unit = max(abs(t - shift) for t in ts) or mp.mpf(1)
        scaled = [(kind, (mp.mpf(a) - shift) / self.unit, None if b is None else (mp.mpf(b) - shift) / self.unit, w) for kind, a, b, w in data]
        s = None if sigma is None else sigma if self.logs else sigma / self.unit
        model = L.Model(family, scaled, [[(v - m) / d for v in c] for c, m, d in zip(covariates, centers, spreads)], sigma=s)
        found = model.newton(self.start(model)) or model.maximum()
        L.check(found is not None, f'{family}: no maximum')
        theta, value, cov = found
        exact = mp.fsum(w for kind, _, _, w in data if kind == 'exact')
        self.value = value - exact * mp.log(self.unit)
        # Back: b0 = c0*u + shift - sum bj*mj, bj = cj*u/dj (u = 1 on logs, ln unit added), ln sigma + ln u.
        u = mp.mpf(1) if self.logs else self.unit
        p = len(theta)
        jac = mp.matrix(p, p)
        jac[0, 0] = u
        for j in range(k):
            jac[0, j + 1] = -u * centers[j] / spreads[j]
            jac[j + 1, j + 1] = u / spreads[j]
        if p > k + 1:
            jac[k + 1, k + 1] = 1
        v = mp.matrix(p, p)
        for i in range(p):
            for j in range(p):
                v[i, j] = cov[i][j]
        v = jac * v * jac.T
        self.cov = [[v[i, j] for j in range(p)] for i in range(p)]
        self.b = [mp.fsum(jac[i, j] * theta[j] for j in range(k + 1)) for i in range(k + 1)]
        self.b[0] += mp.log(self.unit) if self.logs else shift
        self.eta = (theta[k + 1] if p > k + 1 else mp.log(model.sigma)) + (0 if self.logs else mp.log(self.unit))
        self.sigma = mp.exp(self.eta)
        self.k = k

    def start(self, model):
        """Least squares through the times (the middle of an interval), a little wide."""
        y = []
        for kind, a, b, _ in model.data:
            t = (a + b) / 2 if kind == 'interval' else a
            y.append(float(mp.log(t)) if self.logs and t > 0 else float(t))
        columns = np.array([[1.0] * len(y)] + [[float(v) for v in c] for c in model.covariates]).T
        w = np.sqrt([float(row[3]) for row in model.data])
        b, *_ = np.linalg.lstsq(columns * w[:, None], np.array(y) * w, rcond=None)
        spread = float(np.std(np.array(y) - columns @ b)) or 0.1
        theta = [mp.mpf(float(v)) for v in b]
        return theta if model.scales == 0 else theta + [mp.log(1.3 * spread)]

    def error(self, gradient):
        p = range(len(self.cov))
        return mp.sqrt(max(mp.mpf(0), mp.fsum(gradient[a] * self.cov[a][b] * gradient[b] for a in p for b in p)))

    def gradient(self, x, dmu, deta):
        g = [mp.mpf(dmu)] + [mp.mpf(dmu) * v for v in x]
        return g if self.held else g + [mp.mpf(deta)]

    def mu(self, x):
        return self.b[0] + mp.fsum(b * v for b, v in zip(self.b[1:], x))

    def plain(self, v, se, z):
        return {'estimate': out(v), 'se': out(se), 'lower': out(v - z * se), 'upper': out(v + z * se)}

    def logged(self, ln, se, z):
        v = mp.exp(ln)
        return {'estimate': out(v), 'se': out(v * se), 'lower': out(mp.exp(ln - z * se)), 'upper': out(mp.exp(ln + z * se))}

    def coefficients(self, z):
        result = []
        for i, b in enumerate(self.b):
            se = mp.sqrt(self.cov[i][i])
            result.append({**self.plain(b, se, z), 'z': out(b / se), 'p': out(two_sided(b / se))})
        return result

    def spread(self, z):
        """The Weibull's shape or the other families' scale; None for the exponential."""
        if self.family == 'exponential':
            return None
        se = mp.mpf(0) if self.held else mp.sqrt(self.cov[-1][-1])
        weibull = self.family == 'weibull'
        return {'name': 'shape' if weibull else 'scale', **self.logged(-self.eta if weibull else self.eta, se, z), 'fixed': bool(self.held)}

    def parameters(self, x, z):
        se = self.error(self.gradient(x, 1, 0))
        first = [] if self.spread(z) is None else [self.spread(z)]
        if self.family in ('weibull', 'exponential'):
            return first + [{'name': 'scale', **self.logged(self.mu(x), se, z), 'fixed': False}]
        return [{'name': 'location', **self.plain(self.mu(x), se, z), 'fixed': False}] + first

    def percentile(self, percent, x, z):
        q = L.quantile(self.base, number(percent) / 100)
        y = self.mu(x) + self.sigma * q
        se = self.error(self.gradient(x, 1, self.sigma * q))
        return self.logged(y, se, z) if self.logs else self.plain(y, se, z)

    def standardized(self, t, x):
        return ((mp.log(t) if self.logs else mp.mpf(t)) - self.mu(x)) / self.sigma

    def survival(self, t, x, z):
        w = self.standardized(number(t), x)
        se = self.error(self.gradient(x, -1 / self.sigma, -w))
        s, f = L.survival(self.base, w), L.distribution(self.base, w)
        d = abs(L.density(self.base, w)[0]) * se
        low, high = w + z * se, w - z * se
        return {'survival': {'estimate': out(s), 'se': out(d), 'lower': out(L.survival(self.base, low)), 'upper': out(L.survival(self.base, high))},
                'failure': {'estimate': out(f), 'se': out(d), 'lower': out(L.distribution(self.base, high)),
                            'upper': out(L.distribution(self.base, low))}}


def counts(data):
    of = lambda kind: float(sum(w for k, _, _, w in data if k == kind))
    units = float(sum(w for _, _, _, w in data))
    return {'units': units, 'failures': units - of('right'), 'exact': of('exact'), 'right': of('right'), 'left': of('left'),
            'interval': of('interval')}


def bounds(data):
    """The engine's start, end and weights."""
    start, end = [], []
    for kind, a, b, _ in data:
        start.append(None if kind == 'left' else float(a))
        end.append(None if kind == 'right' else float(b if kind == 'interval' else a))
    return start, end, [float(w) for _, _, _, w in data]


def of_cells(data, cell, kept):
    rows = [i for i in range(len(data)) if cell[i] in kept]
    return rows, [data[i] for i in rows]


def alone(data):
    """Whether a place and a spread of its own can be fitted: two different failures, or one with a
    unit still running past it."""
    failures = {(k, a, b) for k, a, b, w in data if k != 'right' and w > 0}
    if len(failures) == 1:
        (_, a, b), = failures
        return any(k == 'right' and t > max(v for v in (a, b) if v is not None) for k, t, _, _ in data)
    return len(failures) > 1


def free(family, data, cell, kept, sigma):
    """ln L with a location for each condition and one scale."""
    rows, part = of_cells(data, cell, kept)
    return Fit(family, part, [[mp.mpf(1 if cell[i] == c else 0) for i in rows] for c in kept[1:]], sigma).value


def failed(data, cell, c):
    return sum(w for (kind, _, _, w), g in zip(data, cell) if g == c and kind != 'right')


def relation(family, data, covariates, cell, sigma=None):
    """A location for each condition with a failure against the model, on those conditions, when
    they have five failures each on average."""
    kept = [c for c in range(max(cell) + 1) if failed(data, cell, c)]
    df = len(kept) - len(covariates) - 1
    failures = sum(w for (kind, _, _, w), c in zip(data, cell) if kind != 'right')
    if df <= 0 or failures < 5 * len(kept):
        return None
    rows, part = of_cells(data, cell, kept)
    model = Fit(family, part, [[c[i] for i in rows] for c in covariates], sigma)
    return {**chi2(2 * (free(family, data, cell, kept, sigma) - model.value), df), 'conditions': kept}


def shapes(family, data, cell, kept):
    """A scale for each condition that can be fitted on its own against one for all, when those
    have five failures each on harmonic average."""
    if family == 'exponential' or len(kept) < 2 or 5 * mp.fsum(1 / mp.mpf(failed(data, cell, c)) for c in kept) > len(kept):
        return None
    apart = mp.fsum(Fit(family, of_cells(data, cell, [c])[1]).value for c in kept)
    return {**chi2(2 * (apart - free(family, data, cell, kept, None)), len(kept) - 1), 'conditions': kept}
