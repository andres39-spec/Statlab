"""Reference values for Stat > Reliability/Survival > Distribution analysis (P11), worked out by mpmath at 60 digits.

The maximum likelihood fits come from lifeData.py and the survival estimates from lifeTables.py,
which check themselves against published results. This script adds what the command says beyond
them, each worked out apart from the engine:

- The probability plot's points (median ranks, Herd and Johnson's, Kaplan and Meier's and its
  modified form, in fractions; Turnbull's chances for looks now and then), and the line through
  them by least squares of the times on the plot's scores, a threshold where the correlation of
  the points is highest (a scan of 4000 thresholds, then the root of its derivative).
- The adjusted Anderson-Darling statistic, as the integral of (F - z)^2/(z(1 - z)) piece by piece:
  F^2 ln z - (1 - F)^2 ln(1 - z) - z at each piece's ends.
- Wald's tests that samples share parameters, (theta - mean)' V^-1 (theta - mean) with the mean
  weighed by V^-1 in one block matrix, and Bonferroni's intervals for ratios and differences.
- The least life a test supports with the shape assumed: 2T/chi-square on 2r + 2 degrees of freedom
  (the NIST/SEMATECH e-Handbook, section 8.4.5.1), and with no failure in any family the location at
  which the chance of seeing none is 1 - confidence.
- A unit with several ways to fail: S = product of the modes' S; its mean the integral of S by
  quadrature, its percentiles by root finding, and each standard error by the delta method on
  derivatives taken numerically at 60 digits, over all the modes' parameters at once.

Checked against:
- Meeker and Escobar, Statistical Methods for Reliability Data (1998), the shock absorbers of their
  Table C.2 (11 failures of two kinds among 38; from O'Connor): the Weibull's mu 10.23 and sigma
  0.3164, the lognormal's 10.14 and 0.5301.
- The e-Handbook, section 8.4.5.1: 800 hours with 2 failures promise a mean of at least 127 hours
  with 95% confidence, and with none 267.
- Lawless's ball bearings and the e-Handbook's 20 units of section 8.4.1.3, in lifeData.py.
- The 6-MP trial's log-rank statistic of 16.79, in lifeTables.py.

The output is src/analyses/references/life-distribution.json: each case the command's input and
the numbers its result must hold. Run from the repository root (about three minutes):

    python3 scripts/references/lifeDistribution.py > src/analyses/references/life-distribution.json
"""
import json, math, os, sys
from fractions import Fraction as F

import mpmath as mp

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lifeData as life
import lifeTables as tables
from lifeData import FAMILIES, Jet, Model, check, deviation, estimates, out, quantile, survival

mp.mp.dps = 60
ALL = list(FAMILIES)
NO_THRESHOLD = [f for f in ALL if not FAMILIES[f][2]]


def q(v):
    return mp.mpf(repr(v)) if isinstance(v, float) else mp.mpf(v)


# ---- The command's input. ----

def sample(data, modes=None):
    """The engine's columns from (kind, a, b, weight) records."""
    start = [None if k == 'left' else a for k, a, _, _ in data]
    end = [None if k == 'right' else a if k in ('exact', 'left') else b for k, a, b, _ in data]
    entry = {'start': start, 'end': end}
    if any(w != 1 for *_, w in data):
        entry['count'] = [w for *_, w in data]
    if modes is not None:
        entry['mode'] = modes
    return entry


def point(row):
    """(estimate, se, lower, upper) under the engine's names."""
    return None if row is None else dict(zip(['estimate', 'se', 'lower', 'upper'], row))


def only(value):
    return {'estimate': out(value), 'se': None, 'lower': None, 'upper': None}


# ---- The points of the probability plot. ----

KEYS = {'median': 'median', 'herd-johnson': 'herd', 'modified-km': 'modified', 'km': 'kaplan'}


def points(data, positions='median'):
    """[(time, F)], F a fraction where the records are failures and running units."""
    if all(k in ('exact', 'right') for k, *_ in data):
        units = sorted(((t, k != 'exact') for k, t, _, w in data for _ in range(int(w))), key=lambda u: u)
        n = len(units)
        rank, herd, km, rows = F(0), F(1), F(1), []
        for i, (t, censored) in enumerate(units, 1):
            if censored:
                continue
            left = n - i + 1
            rank = (left * rank + n + 1) / F(left + 1)
            herd *= F(left, left + 1)
            before, km = km, km * F(left - 1, left)
            f = {'median': (rank - F(3, 10)) / (n + F(4, 10)), 'herd-johnson': 1 - herd, 'modified-km': 1 - (before + km) / 2,
                 'km': 1 - km if km > 0 else 1 - before / 10}[positions]
            rows.append((t, mp.mpf(f.numerator) / f.denominator))
        return rows
    total, rows = mp.mpf(0), []
    for _, b, p, _ in tables.turnbull('points', data)['masses']:
        total += p
        if b is not None and total < 1 - mp.mpf(10) ** -12:
            rows.append((b, total))
    return rows


def moments(a, b):
    ma, mb = mp.fsum(a) / len(a), mp.fsum(b) / len(b)
    return mp.fsum((x - ma) * (y - mb) for x, y in zip(a, b))


def correlation(a, b):
    return moments(a, b) / mp.sqrt(moments(a, a) * moments(b, b))


def scores(family, rows):
    """A score a point: -ln(1 - F) for the two-parameter exponential, else the family's quantile."""
    return [-mp.log(1 - f) if family == 'exponential2' else quantile(FAMILIES[family][0], f) for _, f in rows]


def line(family, rows, sigma=None):
    """(mu, sigma, lambda, correlation) by least squares, or None where no threshold is straightest."""
    base, logs, threshold, fixed = FAMILIES[family]
    t = [mp.mpf(x) for x, _ in rows]
    z = scores(family, rows)
    if family == 'exponential2':
        theta = moments(t, z) / moments(z, z)
        return mp.log(theta), mp.mpf(1), mp.fsum(t) / len(t) - theta * mp.fsum(z) / len(z), correlation(t, z)
    lam = mp.mpf(0)
    if threshold:
        r = lambda s: correlation([mp.log(x - t[0] + s) for x in t], z)
        span = t[-1] - t[0]
        # In doubles: the correlation on a grid of 4000 thresholds from a millionth of the span to 10^5 of it.
        import numpy as np
        ft, fz = np.array([float(x - t[0]) for x in t]), np.array([float(x) for x in z])
        grid = float(span) * np.exp(np.linspace(math.log(1e5), math.log(1e-6), 4000))
        values = [np.corrcoef(np.log1p(ft / s), fz)[0, 1] for s in grid]
        tops = [i for i in range(1, len(grid) - 1) if values[i] >= values[i - 1] and values[i] > values[i + 1]]
        best = None
        for i in tops:
            s = mp.findroot(lambda u: mp.diff(lambda v: r(mp.exp(v)), u), (mp.log(grid[i - 1]), mp.log(grid[i + 1])), solver='anderson', tol=1e-60,
                            maxsteps=60, verify=False)
            s = mp.exp(s)
            if r(s) > correlation(t, z) and (best is None or r(s) > r(best)):
                best = s
        if best is None:
            return None
        lam = t[0] - best
    y = [mp.log(x - lam) if logs else x for x in t]
    s = mp.mpf(1) if fixed else q(sigma) if sigma is not None else moments(y, z) / moments(z, z)
    return mp.fsum(y) / len(y) - s * mp.fsum(z) / len(z), s, lam, correlation(y, z) if len(set(t)) > 1 else None


def anderson_darling(family, rows, mu, sigma, lam):
    base, logs, *_ = FAMILIES[family]
    piece = lambda f, z, rest: (f * f * mp.log(z) if f else mp.mpf(0)) - (1 - f) ** 2 * mp.log(rest) - z
    total, f, z, rest = mp.mpf(0), mp.mpf(0), mp.mpf(0), mp.mpf(1)
    for t, position in rows + [(None, None)]:
        if t is None:
            new_rest = mp.mpf(10) ** -12
            new = 1 - new_rest
        else:
            if logs and mp.mpf(t) <= lam:
                return None
            at = ((mp.log(t - lam) if logs else mp.mpf(t)) - mu) / sigma
            new, new_rest = life.distribution(base, at), survival(base, at)
        total += piece(f, new, new_rest) - piece(f, z, rest)
        f, z, rest = position, new, new_rest
    return out(len(rows) * total)


# ---- A fit's description. ----

def describe(family, model, theta, cov, value, rows, percents, times, level, kind, correlated):
    e = estimates(model, theta, cov, level, percents, times)
    entry = {'family': family, 'threshold': kind, 'logLikelihood': out(value) if value is not None else None}
    free = len(theta) + (kind == 'first-failure')
    entry['aic'] = out(2 * free - 2 * value) if value is not None else None
    entry['parameters'] = [{'name': k, **point(v)} for k, v in e['parameters'].items()]
    entry['mean'], entry['deviation'], entry['iqr'] = point(e['mean']), point(e['sd']), point(e['iqr'])
    quick = estimates(model, theta, cov, level, [0.25, 0.5, 0.75, 0.1], [])['percentiles']
    entry['q1'], entry['median'], entry['q3'], entry['b10'] = (point(r[1:]) for r in quick)
    entry['percentiles'] = [{'percent': p * 100, **point(r[1:])} for p, r in zip(percents, e['percentiles'])]
    rest = lambda v: None if v is None else out(1 - mp.mpf(v))
    entry['survival'] = [{'time': r[0], 'survival': point(r[1:])} for r in e['survival']]
    mu, eta, lam = model.unpack(theta)
    entry['andersonDarling'] = anderson_darling(family, rows, mu.v, eta.exp().v, lam.v)
    entry['correlation'] = correlated
    entry['points'] = {'time': [t for t, _ in rows], 'percent': [out(100 * f) for _, f in rows]}
    return entry


def ml(family, data, rows, percents, times, level, sigma=None):
    """(description, (model, theta, covariance)) by maximum likelihood."""
    best = line(family, rows, sigma) if len(rows) else None
    r = out(best[3]) if best and best[3] is not None else None
    if FAMILIES[family][2]:
        entry = life.threshold_case('', family, data)
        if entry['kind'] == 'runs-off':
            return {'family': family, 'refused': 'threshold-runs-off'}, None
        if entry['kind'] == 'estimated':
            model = Model(family, data)
            theta, value, cov = model.newton([q(v) for v in entry['theta']])
        else:
            lam = q(entry['lambda'])
            model = Model(family, data, threshold=lam)
            theta, value, cov = model.newton([q(v) for v in entry['theta']])
        kind = entry['kind']
    else:
        model = Model(family, data, sigma=sigma)
        theta, value, cov = model.maximum()
        kind = 'none'
    return describe(family, model, theta, cov, value, rows, percents, times, level, kind, r), (model, theta, cov)


def ls(family, rows, percents, times, level, sigma=None):
    """The same by least squares, which gives no standard errors."""
    found = line(family, rows, sigma)
    if found is None:
        return {'family': family, 'refused': None}
    mu, s, lam, r = found
    model = Model(family, [('exact', 1, None, 1)], threshold=lam)
    theta = [mu] + ([mp.log(s)] if model.scales else [])
    zero = [[mp.mpf(0)] * len(theta) for _ in theta]
    entry = describe(family, model, theta, zero, None, rows, percents, times, level,
                     'straightest' if FAMILIES[family][2] else 'none', None if r is None else out(r))

    def bare(v):
        if isinstance(v, dict) and 'estimate' in v:
            return {k: x if k not in ('se', 'lower', 'upper') else None for k, x in v.items()}
        if isinstance(v, dict):
            return {k: bare(x) for k, x in v.items()}
        return [bare(x) for x in v] if isinstance(v, list) else v
    return bare(entry)


# ---- Between samples. ----

def wald(fits, pick):
    """The chi-square statistic and p-value that the parameters picked are common."""
    k, g = len(pick), len(fits)
    v = mp.matrix(k * g, k * g)
    x = mp.matrix(k * g, 1)
    design = mp.matrix(k * g, k)
    for i, (_, theta, cov) in enumerate(fits):
        for a, pa in enumerate(pick):
            x[k * i + a] = theta[pa]
            design[k * i + a, a] = 1
            for b, pb in enumerate(pick):
                v[k * i + a, k * i + b] = cov[pa][pb]
    w = v ** -1
    mean = mp.lu_solve(design.T * w * design, design.T * w * x)
    d = x - design * mean
    chi = (d.T * w * d)[0]
    df = k * (g - 1)
    return {'chiSquare': out(chi), 'df': df, 'p': out(mp.gammainc(mp.mpf(df) / 2, chi / 2, regularized=True))}


def between(family, fits, level):
    logs, threshold, fixed = FAMILIES[family][1:]
    pairs = len(fits) * (len(fits) - 1) // 2
    z = quantile('normal', 1 - (1 - q(level)) / (2 * pairs))
    tests = [] if fixed else [{'test': 'spread', **wald(fits, [1])}]
    tests.append({'test': 'location', **wald(fits, [0])})
    if threshold:
        tests.append({'test': 'threshold', **wald(fits, [2 - fixed])})
    if threshold or not fixed:
        tests.append({'test': 'both', **wald(fits, list(range(len(fits[0][1]))))})

    def ratio(d, se):
        return {'estimate': out(mp.exp(d)), 'lower': out(mp.exp(d - z * se)), 'upper': out(mp.exp(d + z * se))}

    def gap(d, se):
        return {'estimate': out(d), 'lower': out(d - z * se), 'upper': out(d + z * se)}
    comparisons = []
    for i, a in enumerate(fits):
        for j in range(i + 1, len(fits)):
            b = fits[j]
            row = {'a': i, 'b': j}
            row['location'] = (ratio if logs else gap)(b[1][0] - a[1][0], mp.sqrt(a[2][0][0] + b[2][0][0]))
            if fixed:
                row['spread'] = None
            else:
                turn = -1 if family.startswith('weibull') else 1
                row['spread'] = ratio(turn * (b[1][1] - a[1][1]), mp.sqrt(a[2][1][1] + b[2][1][1]))
            medians = []
            for model, theta, cov in (a, b):
                mu, eta, lam = model.unpack(theta)
                y = mu + eta.exp() * quantile(model.base, mp.mpf(1) / 2)
                t = lam + y.exp() if logs else y
                medians.append((t.v, deviation(t, cov)))
            (ma, sa), (mb, sb) = medians
            row['median'] = ratio(mp.log(mb / ma), mp.sqrt((sa / ma) ** 2 + (sb / mb) ** 2)) if logs and min(ma, mb) > 0 else \
                gap(mb - ma, mp.sqrt(sa ** 2 + sb ** 2))
            comparisons.append(row)
    return tests, comparisons


# ---- What a test promises. ----

def chi_square_quantile(p, df):
    return mp.findroot(lambda x: mp.gammainc(mp.mpf(df) / 2, 0, x / 2, regularized=True) - p, (df * mp.mpf('0.5') + 1, df * 2 + 5),
                       solver='anderson', tol=1e-80, maxsteps=300, verify=False)


def promise(family, data, assumed, level, percents, times):
    base, logs, _, fixed = FAMILIES[family]
    s = mp.mpf(1) if fixed else 1 / q(assumed) if family == 'weibull' else q(assumed)
    level = q(level)
    r = sum(w for k, *_, w in data if k == 'exact')
    y = [(mp.log(q(a)) if logs else q(a), w) for _, a, _, w in data]
    if base == 'smallest':
        total = mp.fsum(w * mp.exp(v / s) for v, w in y)
        mu = s * mp.log(2 * total / chi_square_quantile(level, 2 * r + 2))
    else:
        middle = max(v for v, _ in y)
        mu = mp.findroot(lambda m: mp.fsum(w * mp.log(survival(base, (v - m) / s)) for v, w in y) - mp.log(1 - level),
                         (middle - 3 * s, middle + 20 * s), solver='anderson', tol=1e-90, maxsteps=400, verify=False)
        check(abs(mp.fsum(w * mp.log(survival(base, (v - mu) / s)) for v, w in y) - mp.log(1 - level)) < mp.mpf(10) ** -30, 'the least life')
    model = Model(family, [('exact', 1, None, 1)], sigma=None if fixed else s)
    e = estimates(model, [mu], [[mp.mpf(0)]], 0.95, percents + [0.1, 0.5], times)
    names = [{'name': k, 'least': v[0], 'fixed': k == 'shape' or k == 'scale' and family not in ('weibull', 'exponential')} for k, v in e['parameters'].items()]
    *rows, b10, median = e['percentiles']
    return {'parameters': names, 'b10': b10[1], 'median': median[1], 'mean': e['mean'] and e['mean'][0],
            'percentiles': [{'percent': 100 * p, 'least': row[1]} for p, row in zip(percents, rows)],
            'survival': [{'time': row[0], 'least': row[1]} for row in e['survival']]}


# ---- Several ways to fail. ----

def system(family, fits, percents, times, level):
    base, logs, *_ = FAMILIES[family]
    z = quantile('normal', (1 + q(level)) / 2)
    theta = [v for _, t, _ in fits for v in t]
    size = len(theta)
    cov = [[mp.mpf(0)] * size for _ in range(size)]
    at = 0
    for _, t, c in fits:
        for i in range(len(t)):
            for j in range(len(t)):
                cov[at + i][at + j] = c[i][j]
        at += len(t)

    def modes(th):
        i, rows = 0, []
        for _, t, _ in fits:
            rows.append((th[i], mp.exp(th[i + 1]) if len(t) > 1 else mp.mpf(1)))
            i += len(t)
        return rows

    def alive(th, t):
        y = mp.log(t) if logs else t
        return mp.fprod(survival(base, (y - m) / s) for m, s in modes(th))

    def error(f, h):
        """The delta method on central differences of a function of every parameter."""
        g = []
        for i in range(size):
            up, down = list(theta), list(theta)
            up[i] += h
            down[i] -= h
            g.append((f(up) - f(down)) / (2 * h))
        return mp.sqrt(mp.fsum(g[i] * cov[i][j] * g[j] for i in range(size) for j in range(size)))

    small = mp.mpf(10) ** -20
    row = lambda v, se: [out(v), out(se)] + ([out(v * mp.exp(-z * se / v)), out(v * mp.exp(z * se / v))] if logs else [out(v - z * se), out(v + z * se)])

    def percentile(th, p, start=None):
        f = lambda u: mp.log(alive(th, mp.exp(u) if logs else u)) - mp.log(1 - p)
        if start is None:
            own = [m + s * quantile(base, p) for m, s in modes(th)]
            low = [m + s * quantile(base, 1 - (1 - p) ** (mp.mpf(1) / len(fits))) for m, s in modes(th)]
            start = (min(low) - small, min(own) + small)
        u = mp.findroot(f, start, solver='anderson', tol=1e-100, maxsteps=200, verify=False)
        return mp.exp(u) if logs else u

    def life_row(p):
        p = q(p)
        v = percentile(theta, p)
        return row(v, error(lambda th: percentile(th, p), small))

    def mean(th, digits):
        cuts = [percentile(th, mp.mpf(c)) for c in ('1e-6', '1e-3', '0.1', '0.5', '0.9', '0.999', '0.999999', '0.999999999999')]
        top = percentile(th, 1 - mp.mpf(10) ** -30)
        with mp.workdps(digits):
            if logs:
                if base == 'logistic':
                    # Its tail falls as a power of t.
                    f = lambda u: alive(th, mp.exp(u)) * mp.exp(u)
                    return mp.quad(f, [-mp.inf] + [mp.log(c) for c in cuts] + [mp.inf])
                return mp.quad(lambda t: alive(th, t), [0] + cuts + [top, 4 * top])
            m = cuts[3]
            return m + mp.quad(lambda t: alive(th, t), cuts[3:] + [top, top + 4 * (top - m)]) - \
                mp.quad(lambda t: 1 - alive(th, t), [m - 60 * (m - cuts[1])] + cuts[:4])

    def chance(t):
        t = q(t)
        s = alive(theta, t)
        h = -mp.log(s)
        se = error(lambda th: alive(th, t), small)
        step = mp.exp(z * se / s / h)
        return {'estimate': out(s), 'se': out(se), 'lower': out(mp.exp(-h * step)), 'upper': out(mp.exp(-h / step))}

    m = None
    if base != 'logistic' or not logs or mp.fsum(1 / s for _, s in modes(theta)) > 1:
        v = mean(theta, 25)
        m = point(row(v, error(lambda th: mean(th, 25), mp.mpf(10) ** -9)))
    return {'mean': m, 'median': point(life_row(0.5)), 'b10': point(life_row(0.1)),
            'percentiles': [{'percent': 100 * p, **point(life_row(p))} for p in percents],
            'survival': [{'time': t, 'survival': chance(t)} for t in times]}


# ---- Cases. ----

CASES = []


def case(name, given, result):
    CASES.append({'name': name, 'input': given, 'result': result})
    print(name, file=sys.stderr)


def counts(data):
    kinds = {'exact': 'failed', 'right': 'running', 'left': 'left', 'interval': 'between'}
    entry = dict.fromkeys(['units', 'failed', 'running', 'left', 'between'], 0)
    for k, *_, w in data:
        entry[kinds[k]] += w
        entry['units'] += w
    return entry


def fit_case(name, family, samples, percents=(0.01, 0.1, 0.5), times=(), level=0.95, method='ml', assumed=None, positions='median'):
    percents, times = list(percents), list(times)
    given = {'analysis': 'fit', 'samples': [sample(d) for d in samples], 'families': [family], 'method': method, 'positions': positions,
             'percents': [100 * p for p in percents], 'times': times, 'confidence': level}
    if assumed is not None:
        given['assumed'] = assumed
    s = None if assumed is None else mp.mpf(1) / q(assumed) if family == 'weibull' else q(assumed)
    result, fits = [], []
    for data in samples:
        rows = points(data, positions)
        entry = {'counts': counts(data)}
        plain = all(k in ('exact', 'right') for k, *_ in data)
        none = not any(k != 'right' for k, *_ in data)
        if none:
            entry['fit'], entry['refused'] = None, 'no-failures'
        elif method == 'ls':
            entry['fit'] = ls(family, rows, percents, times, level, s)
        else:
            entry['fit'], found = ml(family, data, rows, percents, times, level, s)
            fits.append(found)
        if plain and (assumed is not None or family == 'exponential') and (none or FAMILIES[family][0] == 'smallest'):
            entry['promise'] = promise(family, data, assumed, level, percents, times)
        else:
            entry['promise'] = None
        result.append(entry)
    result = {'samples': result}
    if len(fits) > 1 and method == 'ml':
        if s is not None:
            result['tests'] = [{'test': 'location', **wald(fits, [0])}]
        else:
            result['tests'], result['comparisons'] = between(family, fits, level)
    case(name, given, result)
    return result, fits


def compare_case(name, families, data, level=0.95, method='ml'):
    given = {'analysis': 'compare', 'samples': [sample(data)], 'families': families, 'method': method, 'confidence': level}
    rows = points(data)
    result, best = [], None
    for i, family in enumerate(families):
        entry = ls(family, rows, [0.01], [], level) if method == 'ls' else ml(family, data, rows, [0.01], [], level)[0]
        if 'refused' in entry:
            result.append({'family': family} if entry['refused'] is None else entry)
            continue
        entry['b1'] = {k: v for k, v in entry.pop('percentiles')[0].items() if k != 'percent'}
        for key in ('survival', 'deviation', 'q1', 'q3', 'iqr'):
            del entry[key]
        score = entry['correlation'] if method == 'ls' else None if entry['threshold'] == 'first-failure' else -entry['aic']
        if score is not None and (best is None or score > best[1]):
            best = (i, score)
        result.append(entry)
    case(name, given, {'samples': [{'counts': counts(data), 'fits': result, 'best': best and best[0]}]})


def survival_case(name, samples, percents=(0.1, 0.5), times=(), level=0.95, estimate='kaplan-meier', cuts=()):
    given = {'analysis': 'survival', 'samples': [sample(d) for d in samples], 'estimate': estimate, 'percents': [100 * p for p in percents],
             'times': list(times), 'confidence': level}
    if cuts:
        given['cuts'] = list(cuts)[1:]
    z = quantile('normal', (1 + q(level)) / 2)
    band = lambda s, se: {'estimate': s, 'se': se, 'lower': out(max(0, s - z * se)), 'upper': out(min(1, s + z * se))}
    result = []
    for data in samples:
        entry = {'counts': counts(data)}
        if estimate == 'actuarial':
            names = ['start', 'end', 'entered', 'failed', 'removed', 'chance', 'chanceSe', 's', 'se', 'hazard', 'hazardSe', 'density', 'densitySe']
            table = []
            for row in tables.life_table(name, data, list(cuts))['rows']:
                row = dict(zip(names, row))
                row['survival'] = band(row.pop('s'), row.pop('se'))
                table.append(row)
            entry['table'] = table
        elif all(k in ('exact', 'right') for k, *_ in data):
            km = tables.kaplan_meier(name, data)
            entry['steps'] = []
            for t, n, d, s, se in km['steps']:
                b = band(s, se)
                entry['steps'].append({'time': t, 'atRisk': n, 'failed': d, 'survival': s, 'se': se, 'lower': b['lower'], 'upper': b['upper']})
            exact = tables.steps(data)
            when = lambda p: next((t for t, _, _, s, _ in exact if s <= 1 - F(repr(p))), None)
            entry['q1'], entry['median'], entry['q3'] = when(0.25), when(0.5), when(0.75)
            entry['percentiles'] = [{'percent': 100 * p, 'time': when(p)} for p in percents]
            mean, se, limited = km['mean']
            entry['mean'] = {'estimate': mean, 'se': se, 'lower': None if se is None else out(mean - z * se),
                             'upper': None if se is None else out(mean + z * se), 'limited': limited}
            last = max(t for _, t, _, _ in data)
            rows = []
            for t in times:
                past = [r for r in km['steps'] if r[0] <= t]
                s, se = (past[-1][3], past[-1][4]) if past else (1.0, 0.0)
                rows.append({'time': t, 'survival': None if t > last and s > 0 else band(s, se)})
            entry['survival'] = rows
        else:
            found = tables.turnbull(name, data)
            left, masses = mp.mpf(1), []
            for a, b, p, se in found['masses']:
                left = mp.mpf(0) if b is None else left - p
                masses.append({'start': a, 'end': b, 'chance': p, 'se': se, 'lower': out(max(0, p - z * se)), 'upper': out(min(1, p + z * se)),
                               'survival': out(max(left, 0))})
            entry['masses'], entry['logLikelihood'] = masses, found['logLikelihood']
        result.append(entry)
    result = {'samples': result}
    if len(samples) > 1:
        t = tables.comparison(name, samples)
        result['tests'] = [{'test': k, **{n: t[key][n] for n in ('chiSquare', 'df', 'p', 'observed', 'expected')}}
                           for k, key in [('log-rank', 'logRank'), ('wilcoxon', 'wilcoxon')]]
    case(name, given, result)


def modes_case(name, family, data, modes, count, percents=(0.1, 0.5), times=(), level=0.95):
    percents, times = list(percents), list(times)
    given = {'analysis': 'modes', 'samples': [sample(data, modes)], 'modes': count, 'families': [family], 'percents': [100 * p for p in percents],
             'times': times, 'confidence': level}
    rows, fits = [], []
    for m in range(count):
        own = [('right', a, None, w) if k == 'exact' and which != m else (k, a, b, w) for (k, a, b, w), which in zip(data, modes)]
        failed = sum(w for k, *_, w in own if k == 'exact')
        if not failed:
            rows.append({'mode': m, 'failed': 0, 'fit': None})
            continue
        fit, found = ml(family, own, points(own), percents, times, level)
        rows.append({'mode': m, 'failed': failed, 'fit': fit})
        fits.append((m, found))
    entry = {'counts': counts(data), 'modes': rows, 'refused': None, 'system': system(family, [f for _, f in fits], percents, times, level)}
    entry['without'] = [{'mode': m, **system(family, [f for k, f in fits if k != m], percents, times, level)} for m, _ in fits] if len(fits) > 1 else []
    case(name, given, {'samples': [entry]})
    return entry


def exact(ts, w=1):
    return [('exact', t, None, w) for t in ts]


def right(ts, w=1):
    return [('right', t, None, w) for t in ts]


FANS, HANDBOOK, BEARINGS, VISITS, MIXED = life.FANS, life.HANDBOOK, life.BEARINGS, life.VISITS, [(k, a, b, 1 if w == 1.5 else w) for k, a, b, w in life.MIXED]
# Meeker and Escobar's Table C.2: km driven, what failed (0 and 1), None still running.
ABSORBERS = [(6700, 0), (6950, None), (7820, None), (8790, None), (9120, 1), (9660, None), (9820, None), (11310, None), (11690, None), (11850, None),
             (11880, None), (12140, None), (12200, 0), (12870, None), (13150, 1), (13330, None), (13470, None), (14040, None), (14300, 0), (17520, 0),
             (17540, None), (17890, None), (18450, None), (18960, None), (18980, None), (19410, None), (20100, 1), (20100, None), (20150, None),
             (20320, None), (20900, 1), (22700, 0), (23490, None), (26510, 0), (27410, None), (27490, 0), (27890, None), (28100, None)]


def main():
    absorbers = [('right' if m is None else 'exact', t, None, 1) for t, m in ABSORBERS]
    kinds = [m for _, m in ABSORBERS]

    # Fits.
    fit_case('fan bearings', 'weibull', [FANS], times=[1000])
    r, _ = fit_case('shock absorbers', 'weibull', [absorbers], times=[10000])
    shape, scale = (p['estimate'] for p in r['samples'][0]['fit']['parameters'])
    check(abs(math.log(scale) - 10.23) < 0.005 and abs(1 / shape - 0.3164) < 5e-5, 'the shock absorbers, Weibull')
    r, _ = fit_case('shock absorbers, lognormal', 'lognormal', [absorbers], times=[10000], level=0.9)
    mu, sigma = (p['estimate'] for p in r['samples'][0]['fit']['parameters'])
    check(abs(mu - 10.14) < 0.005 and abs(sigma - 0.5301) < 5e-5, 'the shock absorbers, lognormal')
    fit_case('looks now and then', 'loglogistic', [VISITS], times=[250], level=0.99)
    fit_case('every kind of record', 'weibull', [MIXED], times=[250])
    fit_case('every kind of record, normal', 'normal', [MIXED], times=[250])
    fit_case('three-parameter Weibull', 'weibull3', [exact(BEARINGS)], times=[20, 100])
    fit_case('two-parameter exponential', 'exponential2', [FANS], times=[400, 1000])
    for positions in KEYS:
        fit_case(f'{positions} positions', 'weibull', [exact([10, 32, 56, 98, 122, 181]) + right([50, 100, 125, 150, 200])], positions=positions)

    # Least squares.
    for family in ALL:
        fit_case(f'least squares, {family}', family, [exact(BEARINGS)], method='ls', times=[50])
    fit_case('least squares, running units', 'weibull', [FANS], method='ls', times=[1000])
    fit_case('least squares, running units, threshold', 'lognormal3', [FANS], method='ls', times=[1000])
    fit_case('least squares, looks now and then', 'lognormal', [VISITS], method='ls')
    fit_case('least squares, shape assumed', 'weibull', [FANS], method='ls', assumed=2.0)
    fit_case('least squares, ties', 'normal', [exact([3, 3, 3, 5, 5, 8]) + right([5, 9])], method='ls')
    fit_case('least squares, a billion off', 'weibull3', [exact([1e9 + v for v in (1.2, 1.9, 2.05, 2.6, 2.71, 3.3, 3.9, 4.4)])], method='ls')

    # Several samples.
    old = exact([320, 410, 505, 590, 610, 725, 780, 910]) + right([1000], 4)
    new = exact([450, 640, 815, 960]) + right([1000], 8)
    third = exact([150, 380, 420, 760, 990]) + right([500, 800, 1000, 1000])
    for family in NO_THRESHOLD:
        fit_case(f'two designs, {family}', family, [old, new], times=[500])
    fit_case('three designs', 'weibull', [old, new, third], times=[500], level=0.9)
    fit_case('three designs, lognormal', 'lognormal', [old, new, third])
    fit_case('two samples with thresholds', 'weibull3', [exact(BEARINGS), exact([31, 38, 44, 52, 59, 66, 70, 83, 95, 101, 118, 140])])
    fit_case('a shape assumed for two samples', 'weibull', [old, new], assumed=2.5)

    # What a test promises.
    r, _ = fit_case('800 hours, 2 failures', 'exponential', [exact([300, 200]) + right([300])], times=[100])
    check(f"{r['samples'][0]['promise']['mean']:.0f}" == '127', 'e-Handbook 8.4.5.1, two failures')
    r, _ = fit_case('800 hours, none failed', 'exponential', [right([800])], times=[100])
    check(f"{r['samples'][0]['promise']['mean']:.0f}" == '267', 'e-Handbook 8.4.5.1, none')
    sealed = right([3000], 4) + right([2600], 4) + right([2100], 2) + right([1700], 2)
    for family, assumed in [('weibull', 4.4), ('lognormal', 0.3), ('loglogistic', 0.2), ('smallest-extreme', 600), ('largest-extreme', 500),
                            ('normal', 700), ('logistic', 400)]:
        fit_case(f'none failed, {family}', family, [sealed], assumed=assumed, times=[1000], level=0.9)
    fit_case('one failed, shape assumed', 'weibull', [exact([400]) + right([1000], 19)], assumed=3.2, times=[1000])
    fit_case('one of two samples without a failure', 'weibull', [old, sealed], assumed=2.0)

    # Distributions side by side.
    compare_case('fan bearings by every family', ALL, FANS)
    compare_case('ball bearings by every family', ALL, exact(BEARINGS), level=0.9)
    compare_case('ball bearings by least squares', ALL, exact(BEARINGS), method='ls')
    compare_case('looks now and then, side by side', NO_THRESHOLD, VISITS)

    # No distribution.
    survival_case('6-MP against placebo', [tables.SIX_MP, tables.PLACEBO], times=[10, 30, 40])
    survival_case('fan bearings, Kaplan and Meier', [FANS], times=[0, 455, 1000, 2000, 2001], percents=(0.1, 0.5, 0.9), level=0.9)
    survival_case('e-Handbook 8.2.1.5', [tables.HANDBOOK], times=[100])
    survival_case('three designs, no distribution', [old, new, third])
    survival_case('life table', [FANS], estimate='actuarial', cuts=[0, 500, 1000, 1500, 2000])
    survival_case('life table, looks now and then', [VISITS], estimate='actuarial', cuts=[0, 100, 200, 300, 400, 600], level=0.9)
    survival_case('breast cosmesis', [tables.COSMESIS])
    survival_case('Turnbull, inspections', [VISITS], level=0.99)

    # Several ways to fail.
    modes_case('shock absorbers by what failed', 'weibull', absorbers, kinds, 2, times=[10000])
    modes_case('shock absorbers by what failed, lognormal', 'lognormal', absorbers, kinds, 2, times=[10000], level=0.9)
    three = exact([120, 340, 410, 480, 530, 610, 700, 720, 810, 950, 1100]) + right([1200], 5)
    which = [0, 1, 1, 0, 1, 2, 1, 1, 2, 0, 1] + [None] * 1
    for family in ('exponential', 'loglogistic', 'normal', 'smallest-extreme', 'largest-extreme', 'logistic'):
        modes_case(f'three ways to fail, {family}', family, three, which, 4, times=[500])
    json.dump(CASES, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
