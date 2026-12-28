"""Reference values for the stability study (P11), worked out by mpmath at 50 digits.

A response drifts with time in several batches, and the shelf life is the longest time over which a
confidence bound of its line stays within the specification (ICH guideline Q1E, Evaluation of
Stability Data, 2003; Chow, Statistical Design and Analysis of Stability Studies, Chapman and
Hall/CRC, 2007).

- Fixed batches: the three models (a line for each batch, one slope, one line) by least squares from
  their design matrices and the normal equations; the F tests against the error of the first; the
  bound's crossing by bisection on its definition; and a percentile's bound by the noncentral t,
  P(T' > t) = E[Phi(d - tU)] over U = sqrt(chi2/v), by Gauss-Legendre quadrature.
- Random batches: V = s2 I + sb2 Z Z' + sd2 (xZ)(xZ)' written out whole, and the restricted
  likelihood's maximum by Newton's method on its derivatives (Searle, Casella and McCulloch,
  Variance Components, Wiley, 1992, chapter 6): tr(P Vi) - y'P Vi P y and
  2 y'P Vi P Vj P y - tr(P Vi P Vj), P = V^-1 - V^-1 X (X'V^-1 X)^-1 X'V^-1. The percentile's bound
  takes the noncentral t with Satterthwaite's degrees of freedom of the total variance, as Mee and
  Owen (Improved Factors for One-Sided Tolerance Limits for Balanced One-Way ANOVA Random Model,
  Journal of the American Statistical Association 78, 1983) do for a mean.

Published results it reproduces: NIST StRD's certified Norris fit (one batch), and the analysis of
covariance of Montgomery's fiber strength by machine on the diameter (Design and Analysis of
Experiments, 8th ed., section 15.3: the slope 0.954, the error 27.99 and the machines' 13.28 adjusted
for it). No stability data set with its shelf lives was at hand to quote, so those are recomputed
here from their definitions; the random batches' estimates are checked against statsmodels' MixedLM,
and for a balanced design with shifts alone against the closed form (MSB - MSE)/m.

The output is src/analyses/references/stability.json. Run from the repository root (about two
minutes):

    python3 scripts/references/stability.py > src/analyses/references/stability.json
"""
import json, math, random, sys, warnings

import mpmath as mp

mp.mp.dps = 50
M = mp.mpf
# The data as the doubles they are, which is all a program reads of them.
D = M


def check(name, got, want, rel):
    if not abs(got - want) <= rel * abs(want):
        sys.exit(f"{name}: {got} is not {want}")


def out(v):
    return None if v is None else float(v)


# ---- Distributions -------------------------------------------------------------------------------
def Phi(z):
    return mp.erfc(-z / mp.sqrt(2)) / 2


def t_sf(t, v):
    tail = mp.betainc(v / 2, M(1) / 2, 0, v / (v + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def f_sf(f, a, b):
    return mp.betainc(b / 2, a / 2, 0, b / (b + a * f), regularized=True)


def bisect(f, a, b, rounds=None):
    """The root of f between a and b, by the Illinois method, closed to 40 digits."""
    fa, fb = f(a), f(b)
    side, small = 0, M(10) ** -45 * (abs(fa) + abs(fb))
    for _ in range(400):
        c = (a * fb - b * fa) / (fb - fa)
        fc = f(c)
        if fc == 0 or abs(b - a) < M(10) ** -38 * (abs(a) + abs(b)):
            return c
        if (fc > 0) == (fb > 0):
            b, fb = c, fc
            if side == 1:
                fa /= 2
            side = 1
        else:
            a, fa = c, fc
            if side == -1:
                fb /= 2
            side = -1
        if abs(fc) < small:
            return c
    raise RuntimeError("no root")


def t_isf(a, v):
    high = M(1)
    while t_sf(high, v) > a:
        high *= 2
    return bisect(lambda t: mp.log(t_sf(t, v)) - mp.log(a), M(0), high)


def gauss(n):
    """Gauss-Legendre nodes and weights on (-1, 1), by Newton's method on the polynomial."""
    rule = []
    for i in range(n):
        x = mp.cos(mp.pi * (i + M(3) / 4) / (n + M(1) / 2))
        for _ in range(60):
            p0, p1 = M(1), x
            for k in range(2, n + 1):
                p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
            d = n * (x * p1 - p0) / (x * x - 1)
            step = p1 / d
            x -= step
            if abs(step) < M(10) ** -48:
                break
        rule.append((x, 2 / ((1 - x * x) * d * d)))
    return rule


RULE = gauss(40)


def nct_sf(t, v, d):
    """P(T' > t): the normal chance given the scale u = sqrt(chi2/v), over u's density, in panels
    about the integrand's peak, each a few of its widths."""
    constant = mp.log(2) + v / 2 * mp.log(v / 2) - mp.loggamma(v / 2)

    def ln_term(u):
        return constant + (v - 1) * mp.log(u) - v * u * u / 2 + mp.log(mp.erfc((t * u - d) / mp.sqrt(2)) / 2)

    # The peak, by a scan in doubles.
    ft, fv, fd = float(t), float(v), float(d)
    near = lambda u: (fv - 1) * math.log(u) - fv * u * u / 2 + math.log(max(math.erfc((ft * u - fd) / math.sqrt(2)), 1e-300))
    peak = M(max((k / 400 for k in range(1, 2400)), key=near))
    top = ln_term(peak)
    width = 4 * min(1 / mp.sqrt(2 * v), 1 / (abs(t) + 1))
    low, high = peak, peak
    while low > 0 and ln_term(low) > top - 90:
        low -= width / 2
    while ln_term(high) > top - 90:
        high += width / 2
    low = max(low, M(0))
    panels = max(4, int(mp.ceil((high - low) / width)))
    ends = [low + (high - low) * k / panels for k in range(panels + 1)]
    if low == 0 and v != int(v):
        # u^(v - 1) is not smooth at 0 when v is a fraction: halve the first panel toward it.
        ends[:1] = [M(0)] + [ends[1] / 2 ** k for k in range(int(130 / v) + 2, 0, -1)]
    return mp.fsum((b - a) / 2 * w * mp.exp(ln_term((a + b + x * (b - a)) / 2)) for a, b in zip(ends, ends[1:]) for x, w in RULE)


def near_root(rough, exact, low, high):
    """The root of `exact` between low and high, from a bracket about the root of `rough`, its like
    in doubles; f(low) and f(high) have opposite signs."""
    from scipy.optimize import brentq
    guess = M(brentq(rough, float(low), float(high), rtol=1e-14, xtol=1e-300))
    way = rough(float(high)) > 0
    for gap in (1e-9, 1e-6, 1e-3, 0.1):
        a, b = guess * (1 - M(gap)), guess * (1 + M(gap))
        if a > b:
            a, b = b, a
        fa, fb = exact(a), exact(b)
        if (fa > 0) != (fb > 0) and (fb > 0) == way:
            return bisect(exact, a, b)
    raise RuntimeError('the root is not where doubles put it')


# ---- Least squares by the normal equations -------------------------------------------------------
class Fit:
    def __init__(self, X, y):
        n, p = len(X), len(X[0])
        # Each column over its largest value, so times near 1e-150 leave no matrix singular.
        self.size = [max(abs(row[i]) for row in X) for i in range(p)]
        X = [self.scaled(row) for row in X]
        self.X, self.p, self.df = X, p, n - p
        A = mp.matrix(p, p)
        b = mp.matrix(p, 1)
        for row, v in zip(X, y):
            for i in range(p):
                b[i] += row[i] * v
                for j in range(p):
                    A[i, j] += row[i] * row[j]
        self.inverse = A ** -1
        self.beta = self.inverse * b
        self.fits = [mp.fsum(row[i] * self.beta[i] for i in range(p)) for row in X]
        self.e = [v - f for v, f in zip(y, self.fits)]
        self.sse = mp.fsum(e * e for e in self.e)

    def scaled(self, row):
        return [v / size for v, size in zip(row, self.size)]

    def at(self, row):
        """The fit at a row of the design and its variance over that of a value."""
        row = self.scaled(row)
        value = mp.fsum(a * b for a, b in zip(row, self.beta))
        return value, self.h(row)

    def h(self, row):
        p = self.p
        return mp.fsum(row[i] * self.inverse[i, j] * row[j] for i in range(p) for j in range(p))


CASE = dict(response=None, time=None, batch=None, names=[], random=False, lower=None, upper=None, change='either', percent=None, level=95, alpha=0.25)


def limits(s):
    both = s['lower'] is not None and s['upper'] is not None
    sides = []
    if s['lower'] is not None and not (both and s['change'] == 'rises'):
        sides.append(('lower', D(s['lower'])))
    if s['upper'] is not None and not (both and s['change'] == 'falls'):
        sides.append(('upper', D(s['upper'])))
    return sides, (100 - D(s['level'])) / 100 / len(sides)


class Bound:
    """A line with a bound: `at` gives the mean, its standard error, a value's standard deviation and
    its degrees of freedom at a time."""

    def __init__(self, at, s, exact=False):
        self.at, self.s, self.exact = at, s, exact
        self.sides, self.miss = limits(s)
        self.z = None if s['percent'] is None else -mp.sqrt(2) * mp.erfinv(2 * (100 - D(s['percent'])) / 100 - 1)
        self.central = {}

    def t(self, v):
        if v not in self.central:
            self.central[v] = t_isf(self.miss, v)
        return self.central[v]

    def reach(self, x):
        mean, se, sd, v = self.at(x)
        if se == 0:
            return M(0)
        if self.z is None:
            return self.t(v) * se
        d = self.z * sd / se
        from scipy.stats import nct
        rough = lambda t: math.log(nct.sf(t, float(v), float(d))) - math.log(self.miss)
        exact = lambda t: mp.log(nct_sf(t, v, d)) - mp.log(self.miss)
        return near_root(rough, exact, d / 2, 4 * d + 20) * se

    def inside(self, side, limit, x):
        """Above 0 while the bound is within the limit."""
        mean, se, sd, v = self.at(x)
        gap = mean - limit if side == 'lower' else limit - mean
        if se == 0:
            return gap
        if self.z is None:
            return gap - self.t(v) * se
        return mp.log(self.miss) - mp.log(nct_sf(gap / se, v, self.z * sd / se))

    def roughly(self, side, limit, x):
        """The same in doubles, by SciPy, to find where to look."""
        from scipy.stats import nct
        mean, se, sd, v = self.at(M(x))
        gap = mean - limit if side == 'lower' else limit - mean
        return math.log(self.miss) - math.log(max(nct.sf(float(gap / se), float(v), float(self.z * sd / se)), 1e-300))

    def life(self, last):
        found = None
        for side, limit in self.sides:
            f = lambda x: self.inside(side, limit, x)
            if f(M(0)) < 0:
                return dict(state='outside', life=None, limit=side)
            look = f if self.z is None or self.at(last)[1] == 0 else lambda x: self.roughly(side, limit, x)
            before, k = M(0), 1
            while k <= 100000:
                x = last * k / 20
                if look(x) < 0:
                    root = bisect(f, before, x) if look is f else near_root(look, f, before, x)
                    if found is None or root < found[0]:
                        found = (root, side)
                    break
                before = x
                k = k + 1 if k < 100 else k * 2
        if found is None:
            return dict(state='never', life=None, limit=None)
        return dict(state='found', life=found[0], limit=found[1])


def study(s):
    rows = [i for i in range(len(s['response'])) if None not in (s['response'][i], s['time'][i], 0 if s['batch'] is None else s['batch'][i])]
    names = s['names'] if s['batch'] is not None else ['']
    used = [k for k in range(len(names)) if s['batch'] is None or any(s['batch'][i] == k for i in rows)]
    y, x = [D(s['response'][i]) for i in rows], [D(s['time'][i]) for i in rows]
    b = [0 if s['batch'] is None else used.index(s['batch'][i]) for i in rows]
    return rows, [names[k] for k in used], y, x, b


def meets(s, intercept, slope):
    times = [(limit - intercept) / slope for side, limit in limits(s)[0] if slope != 0]
    times = [t for t, (side, limit) in zip(times, limits(s)[0]) if t >= 0 and (slope < 0) == (side == 'lower')]
    return min(times) if times else None


def drawn(bound, end, all_points):
    """The bound's curve at a few of its 41 points: [place, line, lower, upper]."""
    out_ = []
    for k in (range(41) if all_points else (0, 13, 40)):
        x = end * k / 40
        mean, reach = bound.at(x)[0], bound.reach(x)
        sides = [side for side, _ in bound.sides]
        out_.append([k, mean, mean - reach if 'lower' in sides else None, mean + reach if 'upper' in sides else None])
    return out_


def fixed(s, given=None):
    rows, names, y, x, b = study(s)
    n, k = len(y), len(names)
    one = lambda j: [M(int(j == i)) for i in range(k)]
    design = dict(
        separate=lambda j, t: one(j) + [t * v for v in one(j)],
        parallel=lambda j, t: one(j) + [t],
        pooled=lambda j, t: [M(1), t],
    )
    fits = {name: Fit([f(j, t) for j, t in zip(b, x)], y) for name, f in design.items()}
    mean = mp.fsum(y) / n
    total = mp.fsum((v - mean) ** 2 for v in y)
    full = fits['separate']
    mse = full.sse / full.df if full.sse > M(10) ** -60 * total else M(0)

    def test(term, ss, df):
        f = ss / df / mse if mse > 0 else None
        return dict(term=term, df=df, ss=ss, ms=ss / df, f=f, p=f_sf(f, M(df), M(full.df)) if f is not None else M(0 if ss > M(10) ** -30 * total else 1))

    tests = [test('time', total - fits['pooled'].sse, 1)]
    model = 'single'
    if k > 1:
        tests.append(test('batch', fits['pooled'].sse - fits['parallel'].sse, k - 1))
        tests.append(test('interaction', fits['parallel'].sse - full.sse, k - 1))
        model = 'separate' if tests[2]['p'] < D(s['alpha']) else 'parallel' if tests[1]['p'] < D(s['alpha']) else 'pooled'
    if given:
        model, tests = given
    fit = fits['pooled' if model == 'single' else model]
    exact = fit.sse < M(10) ** -60 * total
    spread = M(0) if exact else fit.sse / fit.df
    sd = mp.sqrt(spread)
    f = design['pooled' if model == 'single' else model]
    last = max(x)
    lines, bounds, lives = [], [], []
    for j in range(k if model in ('separate', 'parallel') else 1):
        def at(t, j=j):
            value, h = fit.at(f(j, t))
            return value, sd * mp.sqrt(h), sd, M(fit.df)
        bound = Bound(at, s)
        life = bound.life(last)
        start, se0 = at(M(0))[:2]
        tilt = [b - a for a, b in zip(f(j, M(0)), f(j, M(1)))]
        slope, h = fit.at(tilt)
        lines.append(dict(batch=names[j] if model in ('separate', 'parallel') else None, intercept=start, interceptSe=se0, slope=slope,
                          slopeSe=sd * mp.sqrt(h), meets=meets(s, start, slope), **life))
        bounds.append(bound)
        lives.append(life)
    outside = [j for j, life in enumerate(lives) if life['state'] == 'outside']
    found = [j for j, life in enumerate(lives) if life['state'] == 'found']
    place = outside[0] if outside else min(found, key=lambda j: lives[j]['life']) if found else 0
    life = lives[place]
    end = max(last, min(life['life'] * M(11) / 10, 3 * last)) if life['life'] is not None else last
    press = M(0)
    for e, row in zip(fit.e, fit.X):
        h = fit.h(row)
        press = None if press is None or 1 - h < M(10) ** -10 else press + (e / (1 - h)) ** 2
    result = dict(
        n=n, batches=[dict(name=name, n=b.count(j)) for j, name in enumerate(names)], lastTime=last, model=model, tests=tests,
        error=dict(df=full.df, ss=full.sse, ms=mse), total=dict(df=n - 1, ss=total), s=sd, df=fit.df,
        rSquared=1 - fit.sse / total, rSquaredAdj=1 - fit.sse / fit.df * (n - 1) / total, rSquaredPred=None if press is None else 1 - press / total,
        lines=lines, shortest=place, life=life['life'], state=life['state'], limit=life['limit'], fits=fit.fits, residuals=fit.e,
        curve=drawn(bounds[place], end, s['percent'] is None), reach=end)
    if given:
        result['error'] = result['total'] = result['components'] = None
    return result, fits


# ---- Batches as a random sample ------------------------------------------------------------------
class Whole:
    """The restricted likelihood with V written out, a block for each batch, and P whole."""

    def __init__(self, y, x, b, slopes):
        n = len(y)
        self.n, self.x, self.b, self.y, self.slopes = n, x, b, y, slopes
        self.X = [[M(1), t] for t in x]
        self.own = [[i for i in range(n) if b[i] == j] for j in range(max(b) + 1)]
        self.parts = [lambda i, j: M(int(i == j)), lambda i, j: M(1), lambda i, j: x[i] * x[j]]

    def look(self, c):
        n, b = self.n, self.b
        W = [[M(0)] * n for _ in range(n)]
        logs = M(0)
        for own in self.own:
            block = mp.matrix([[mp.fsum(v * part(i, j) for v, part in zip(c, self.parts)) for j in own] for i in own])
            logs += mp.log(mp.det(block))
            inverse = block ** -1
            for a, i in enumerate(own):
                for d, j in enumerate(own):
                    W[i][j] = inverse[a, d]
        WX = [[mp.fdot((W[i][j], self.X[j][k]) for j in self.own[b[i]]) for k in range(2)] for i in range(n)]
        XWX = mp.matrix([[mp.fdot((self.X[i][k], WX[i][l]) for i in range(n)) for l in range(2)] for k in range(2)])
        C = XWX ** -1
        P = [[W[i][j] - mp.fsum(WX[i][k] * C[k, l] * WX[j][l] for k in range(2) for l in range(2)) for j in range(n)] for i in range(n)]
        beta = [mp.fsum(C[k, l] * WX[i][l] * self.y[i] for l in range(2) for i in range(n)) for k in range(2)]
        Py = [mp.fdot(zip(P[i], self.y)) for i in range(n)]
        value = logs + mp.log(mp.det(XWX)) + mp.fdot(zip(self.y, Py)) + (n - 2) * mp.log(2 * mp.pi)
        PV = [[[mp.fdot((P[i][m], part(m, j)) for m in self.own[b[j]]) for j in range(n)] for i in range(n)] for part in self.parts]
        VPy = [[mp.fdot((part(i, m), Py[m]) for m in self.own[b[i]]) for i in range(n)] for part in self.parts]
        PVPy = [[mp.fdot(zip(P[i], v)) for i in range(n)] for v in VPy]
        g = [mp.fsum(PV[k][i][i] for i in range(n)) - mp.fdot(zip(Py, VPy[k])) for k in range(3)]
        h = mp.matrix(3, 3)
        for k in range(3):
            for l in range(k + 1):
                trace = mp.fdot((PV[k][i][j], PV[l][j][i]) for i in range(n) for j in range(n))
                h[k, l] = h[l, k] = 2 * mp.fdot(zip(VPy[k], PVPy[l])) - trace
        return dict(value=value, g=g, h=h, beta=beta, C=C, Py=Py)

    def fit(self):
        """The highest likelihood: from the components a coarse search in doubles gives, Newton's
        method over those above 0, and a check that those at 0 are worse off above it."""
        start = coarse([float(v) for v in self.y], [float(v) for v in self.x], self.b, self.slopes)
        on = [i for i in range(3) if start[i] > 0]
        c = [M(v) for v in start]
        for _ in range(60):
            here = self.look(c)
            k = len(on)
            H, g = mp.matrix(k, k), mp.matrix(k, 1)
            for a in range(k):
                g[a] = here['g'][on[a]]
                for b_ in range(k):
                    H[a, b_] = here['h'][on[a], on[b_]]
            step = mp.lu_solve(H, -g)
            for a in range(k):
                c[on[a]] += step[a]
            assert all(c[i] > 0 for i in on)
            if max(abs(step[a] / c[on[a]]) for a in range(k)) < M(10) ** -40:
                break
        else:
            raise RuntimeError("Newton did not settle")
        here = self.look(c)
        assert all(mp.eigsy(H, eigvals_only=True)[i] > 0 for i in range(k))
        for i in range(3):
            if i not in on and (i != 2 or self.slopes):
                assert here['g'][i] > 0, (i, here['g'])
        covariance = mp.matrix(3, 3)
        inverse = (H / 2) ** -1
        for a in range(k):
            for b_ in range(k):
                covariance[on[a], on[b_]] = inverse[a, b_]
        return c, covariance, here


def coarse(y, x, b, slopes):
    """The best components of a grid of ratios and simplex steps, in doubles: 0 for one the search
    sends there."""
    import numpy as np
    from scipy.optimize import minimize
    y, x, b = np.array(y), np.array(x), np.array(b)
    y = y - y.mean()
    unit, scale = abs(x).max(), y.std()
    t, w = x / unit, y / scale
    X = np.column_stack([np.ones(len(t)), t])
    Z = (b[:, None] == b[None, :]).astype(float)

    def value(ratios):
        V = np.eye(len(t)) + ratios[0] * Z + ratios[1] * Z * np.outer(t, t)
        inverse = np.linalg.inv(V)
        A = X.T @ inverse @ X
        r = w - X @ np.linalg.solve(A, X.T @ inverse @ w)
        q = r @ inverse @ r
        return (len(t) - 2) * math.log(q) + np.linalg.slogdet(V)[1] + np.linalg.slogdet(A)[1], q / (len(t) - 2)

    best = (value((0, 0))[0], (0.0, 0.0))
    grid = [math.exp(1.0 * k) for k in range(-12, 13)]
    tries = [(a, 0.0) for a in grid] + ([(0.0, d) for d in grid] + [(a, d) for a in grid[::2] for d in grid[::2]] if slopes else [])
    for start in sorted(tries, key=lambda r: value(r)[0])[:12]:
        free = [i for i in range(2) if start[i] > 0]

        def of(logs, start=start, free=free):
            r = [0.0, 0.0]
            for i, v in zip(free, logs):
                r[i] = math.exp(min(max(v, -60), 60))
            return r
        found = minimize(lambda v: value(of(v))[0], [math.log(start[i]) for i in free], method='Nelder-Mead', options=dict(xatol=1e-10, fatol=1e-13, maxiter=4000))
        if found.fun < best[0] - 1e-9 and all(math.exp(v) > 1e-9 for v in found.x):
            best = (found.fun, of(found.x))
    error = value(best[1])[1] * scale ** 2
    return error, best[1][0] * error, best[1][1] * error / unit ** 2


def ratio_test(term, less, more):
    gained = max(less - more, M(0))
    if gained < M(10) ** -20:
        gained = M(0)
    return dict(term=term, ratio=gained, p=Phi(-mp.sqrt(gained)) if gained else M(1), minusTwoLogL=more)


def randoms(s):
    rows, names, y, x, b = study(s)
    slopes, shifts = Whole(y, x, b, True), Whole(y, x, b, False)
    both, one = slopes.fit(), shifts.fit()
    line = Fit([[M(1), t] for t in x], y)
    level = line.df * (mp.log(line.sse / line.df) + 1 + mp.log(2 * mp.pi)) + mp.log(mp.det(line.inverse ** -1)) + 2 * mp.log(line.size[1])
    tests = [ratio_test('interaction', one[2]['value'], both[2]['value']), ratio_test('batch', level, one[2]['value'])]
    if s.get('check'):
        with_statsmodels(y, x, b, both[0], both[2]['value'])
    alpha = D(s['alpha'])
    if not tests[0]['p'] < alpha and not tests[1]['p'] < alpha:
        return fixed(s, ('pooled', tests))[0]
    model = 'separate' if tests[0]['p'] < alpha else 'parallel'
    c, covariance, here = both if model == 'separate' else one
    beta, C = here['beta'], here['C']

    def at(t):
        g = [M(1), M(1), t * t]
        total = mp.fsum(a * v for a, v in zip(g, c))
        spread = mp.fsum(g[i] * covariance[i, j] * g[j] for i in range(3) for j in range(3))
        return beta[0] + beta[1] * t, mp.sqrt(C[0, 0] + 2 * t * C[0, 1] + t * t * C[1, 1]), mp.sqrt(total), 2 * total ** 2 / spread

    bound = Bound(at, s)
    last = max(x)
    life = bound.life(last)
    end = max(last, min(life['life'] * M(11) / 10, 3 * last)) if life['life'] is not None else last
    lines = []
    for j, name in enumerate(names):
        own = [i for i in range(len(y)) if b[i] == j]
        lines.append(dict(batch=name, intercept=beta[0] + c[1] * mp.fsum(here['Py'][i] for i in own),
                          slope=beta[1] + c[2] * mp.fsum(x[i] * here['Py'][i] for i in own)))
    fits = [lines[j]['intercept'] + lines[j]['slope'] * t for j, t in zip(b, x)]
    se = lambda i: mp.sqrt(covariance[i, i])
    return dict(
        n=len(y), batches=[dict(name=name, n=b.count(j)) for j, name in enumerate(names)], lastTime=last, model=model, tests=tests,
        components=dict(batch=c[1], batchSe=se(1), interaction=c[2] if model == 'separate' else None, interactionSe=se(2) if model == 'separate' else None,
                        error=c[0], errorSe=se(0)),
        minusTwoLogL=here['value'],
        mean=dict(intercept=beta[0], interceptSe=mp.sqrt(C[0, 0]), slope=beta[1], slopeSe=mp.sqrt(C[1, 1]), meets=meets(s, beta[0], beta[1])),
        lines=lines, life=life['life'], state=life['state'], limit=life['limit'], df=at(life['life'] if life['life'] is not None else end)[3],
        fits=fits, residuals=[v - f for v, f in zip(y, fits)], curve=drawn(bound, end, False), reach=end)


def with_statsmodels(y, x, b, c, value):
    """The same components and likelihood from statsmodels' MixedLM, to what its optimizer gives."""
    import numpy as np
    import statsmodels.api as sm
    y, x, b = np.array([float(v) for v in y]), np.array([float(v) for v in x]), np.array(b)
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        k = b.max() + 1
        vc = {'shift': {j: np.ones((int((b == j).sum()), 1)) for j in range(k)}, 'tilt': {j: x[b == j][:, None] for j in range(k)}}
        order = np.argsort(b, kind='stable')
        model = sm.MixedLM(y[order], sm.add_constant(x[order]), groups=b[order], exog_re=None, exog_vc=vc)
        fit = model.fit(reml=True, method=['bfgs', 'nm'], maxiter=5000)
    check('statsmodels', -2 * fit.llf, float(value), 1e-7)
    for got, want in zip([fit.scale, *fit.vcomp], [c[0], *(c[1:] if fit.model.exog_vc.names == ['shift', 'tilt'] else c[:0:-1])]):
        if want > 0:
            check('statsmodels', got, float(want), 2e-3)


# ---- The cases -----------------------------------------------------------------------------------
MONTHS = [0, 3, 6, 9, 12, 18]
ASSAY = [100.7, 99.8, 99.2, 97.9, 98.7, 97.2, 100.0, 99.7, 98.9, 98.0, 97.9, 96.2, 100.8, 100.0, 99.8, 99.0, 98.6, 96.9]
THREE = dict(response=ASSAY, time=MONTHS * 3, batch=[j for j in range(3) for _ in MONTHS], names=['Batch 1', 'Batch 2', 'Batch 3'], lower=95)


def seeded(seed, batches, times, start, slope, shift, tilt, noise, digits, **more):
    rng = random.Random(seed)
    response, time, batch = [], [], []
    for j in range(batches):
        b, d = rng.gauss(0, shift), rng.gauss(0, tilt)
        for t in times:
            response.append(round(start + b + (slope + d) * t + rng.gauss(0, noise), digits))
            time.append(t)
            batch.append(j)
    return dict(response=response, time=time, batch=batch, names=[f'B{j + 1}' for j in range(batches)], **more)


def norris():
    lines = open('src/analyses/references/nist/regression/Norris.dat').read().splitlines()
    pairs = [line.split() for line in lines[60:] if len(line.split()) == 2]
    return dict(response=[float(a) for a, _ in pairs], time=[float(b) for _, b in pairs], upper=1200)


FIBER = dict(response=[36, 41, 39, 42, 49, 40, 48, 39, 45, 44, 35, 37, 42, 34, 32], time=[20, 25, 24, 25, 32, 22, 28, 22, 30, 28, 21, 23, 26, 21, 15],
             batch=[j for j in range(3) for _ in range(5)], names=['1', '2', '3'], upper=60)


def moved(s, scale=0, off=0, stretch=0):
    """The same study in other units: responses times 2^scale plus off, times by 2^stretch."""
    put = lambda v: None if v is None else v * 2.0 ** scale + off
    return dict(s, response=[put(v) for v in s['response']], time=[None if t is None else t * 2.0 ** stretch for t in s['time']],
                lower=put(s.get('lower')), upper=put(s.get('upper')))


def cases():
    yield "the tablets' assay, whose batches share a slope", THREE
    yield 'the assay, every batch pooled', dict(THREE, alpha=0)
    yield 'the assay, a line for each batch', dict(THREE, alpha=1)
    yield 'the assay, 95% of the units inside', dict(THREE, percent=95)
    yield 'the assay, 90% of the units inside with 99% confidence and a line for each batch', dict(THREE, percent=90, level=99, alpha=1)
    yield 'the assay between two limits', dict(THREE, lower=95, upper=105)
    yield 'the assay between two limits, known to fall', dict(THREE, lower=95, upper=105, change='falls')
    yield 'the assay between two limits, 90% of the units inside', dict(THREE, lower=95, upper=105, percent=90)
    yield 'the assay outside its limit from the start', dict(THREE, lower=100)
    grown = seeded(5, 3, [0, 1, 2, 3, 6, 9, 12], 0.05, 0.021, 0.004, 0.003, 0.012, 3, upper=0.5)
    yield 'an impurity that grows, against an upper limit', grown
    yield 'an impurity between two limits, known to rise', dict(grown, lower=0, upper=0.5, change='rises', percent=99, level=90)
    yield 'a response that does not move', seeded(6, 3, [0, 6, 12], 100, 0.3, 0.1, 0.01, 0.2, 2, lower=95)
    single = seeded(7, 1, [0, 3, 6, 9, 12, 18, 24], 250, -1.1, 0, 0, 2.5, 1, lower=210)
    yield 'one batch, with no batch column', dict(single, batch=None, names=[])
    yield 'one batch, named', single
    gaps = seeded(8, 4, [0, 3, 6, 9, 12, 18, 24], 101, -0.16, 0.5, 0.06, 0.4, 1, lower=93)
    gaps['response'][5] = gaps['response'][13] = None
    gaps['time'][20] = None
    gaps['batch'][26] = None
    gaps['names'] = gaps['names'] + ['Never made']
    yield 'missing values, and a batch with none', gaps
    yield 'values a billion off', dict(moved(THREE, off=1e9))
    yield 'responses near 1e150 and times near 1e-150', moved(THREE, scale=492, stretch=-503)
    yield 'responses near 1e-150 and times near 1e150', moved(THREE, scale=-505, stretch=494)
    yield 'batches exactly on their lines', dict(response=[100, 98, 96, 101, 98, 95], time=[0, 1, 2] * 2, batch=[0, 0, 0, 1, 1, 1], names=['a', 'b'], lower=90)
    yield "NIST's certified Norris fit", norris()
    yield "Montgomery's fiber strength by machine on diameter", FIBER
    many = seeded(9, 6, [0, 3, 6, 9, 12, 18, 24], 101.5, -0.21, 0.7, 0.04, 0.35, 2, lower=93, random=True, percent=95, check=True)
    yield 'six random batches whose slopes differ', many
    yield 'six random batches, 90% of the units with 90% confidence', dict(many, percent=90, level=90)
    level = seeded(10, 8, [0, 3, 6, 9, 12, 18], 100, -0.2, 0.6, 0, 0.4, 2, lower=93, random=True, percent=95, check=True)
    yield 'eight random batches that share a slope', dict(level, alpha=0.05)
    yield 'eight random batches between two limits', dict(level, alpha=0.05, lower=93, upper=106)
    yield 'four random batches that do not differ', seeded(11, 4, [0, 6, 12, 18], 50, -0.3, 0, 0, 0.8, 1, lower=40, random=True, percent=95)
    ragged = seeded(12, 7, [0, 2, 4, 8, 12, 20], 12, 0.09, 0.12, 0.012, 0.08, 3, upper=16, random=True, percent=99)
    for i in (4, 5, 11, 22, 23, 30):
        ragged['response'][i] = None
    yield 'random batches with gaps, against an upper limit', ragged
    yield 'random batches, responses near 1e150', moved(many, scale=491, stretch=-3)
    yield 'random batches, 95% of the units outside from the start', dict(many, lower=100.5)


def published():
    fit = fixed(dict(CASE, **norris()))[0]
    line = fit['lines'][0]
    for got, want in [(line['intercept'], '-0.262323073774029'), (line['slope'], '1.00211681802045'), (line['interceptSe'], '0.232818234301152'),
                      (line['slopeSe'], '0.429796848199937e-3'), (fit['s'], '0.884796396144373'), (fit['tests'][0]['f'], '5436385.54079785')]:
        check('Norris', got, M(want), M(10) ** -13)
    fit, models = fixed(dict(CASE, **FIBER))
    assert fit['model'] == 'parallel'
    assert (round(fit['lines'][0]['slope'], 3), round(models['parallel'].sse, 2), round(fit['tests'][1]['ss'], 2)) == (M('0.954'), M('27.99'), M('13.28'))
    # A balanced design of shifts: (MSB - MSE)/m, the times' line the same for every batch.
    s = dict(CASE, **seeded(10, 8, [0, 3, 6, 9, 12, 18], 100, -0.2, 0.6, 0, 0.4, 2, lower=93))
    _, names, y, x, b = study(s)
    c = Whole(y, x, b, False).fit()[0]
    models = fixed(s)[1]
    error, m, k = models['parallel'].sse / models['parallel'].df, 6, 8
    batch = (models['pooled'].sse - models['parallel'].sse) / (k - 1)
    check('balanced', c[0], error, M(10) ** -30)
    check('balanced', c[1], (batch - error) / m, M(10) ** -30)


def plain(v):
    if isinstance(v, mp.mpf):
        return out(v)
    if isinstance(v, dict):
        return {key: plain(item) for key, item in v.items()}
    if isinstance(v, (list, tuple)):
        return [plain(item) for item in v]
    return v


if __name__ == '__main__':
    published()
    written = []
    for label, s in cases():
        s = dict(CASE, **s)
        result = randoms(s) if s['random'] else fixed(s)[0]
        s.pop('check', None)
        print(label, plain(result['life']), result['model'], file=sys.stderr)
        written.append(dict(label=label, input=plain(s), expected=plain(result)))
    print(json.dumps(dict(source=__doc__.strip(), cases=written), indent=1))
