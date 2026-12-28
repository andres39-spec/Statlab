"""Reference answers for Stat > Reliability/Survival > Probit analysis (P11).

Published fits, checked to every digit printed:
- Collett's tobacco budworms (Modelling Binary Data, 1991), a logistic line for each sex on the
  logarithm of the dose, with the doses that kill a quarter, half and three quarters (their
  standard errors to three decimals, since the book's come from its last step but one), as Venables and Ripley print them (Modern Applied Statistics with S, 4th ed.,
  chapter 7).
- Bliss's beetles by three distributions: the deviances of Dobson and Barnett (An Introduction to
  Generalized Linear Models, 3rd ed., Table 7.4).
statsmodels' GLM gives the same coefficients, errors and deviance, to 8 digits, wherever the model is
one it fits (no natural response).
Finney's rotenone (Probit Analysis, 3rd ed., 1971), the Learn article's glass panels and every other
case are worked out here at 50 digits: the likelihood by the exact derivatives of lifeData.py's jets
and Newton's method, from the best of many starts by SciPy's simplex when the natural response is
estimated; the covariance from the expected information; Fieller's intervals as the roots of his
quadratic.

python3 scripts/references/probitAnalysis.py > src/analyses/references/probit-analysis.json
"""
import json, math, os, sys, warnings

import mpmath as mp
import numpy as np
from scipy.optimize import minimize

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lifeData as L  # noqa: E402  the life-data scripts share their likelihoods
from lifeShared import chi2, number, out, two_sided, z_of  # noqa: E402

mp.mp.dps = 50

FAMILIES = {'weibull': ('smallest', True), 'lognormal': ('normal', True), 'loglogistic': ('logistic', True), 'normal': ('normal', False),
            'logistic': ('logistic', False), 'smallest-extreme': ('smallest', False), 'largest-extreme': ('largest', False)}


class Model:
    """theta = (a for each group, b or one for each, C if free), on u = (y - center)/spread."""

    def __init__(self, base, cells, groups, separate, natural):
        self.base, self.cells, self.groups = base, cells, groups
        self.slopes = groups if separate else 1
        self.natural = natural
        self.k = groups + self.slopes
        self.p = self.k + (1 if natural is None else 0)
        ys = [y for y, *_ in cells if y is not None]
        self.center = mp.fsum(ys) / len(ys)
        self.spread = mp.sqrt(mp.fsum((y - self.center) ** 2 for y in ys) / len(ys))

    def chance(self, theta, y, g):
        """P as a jet."""
        t = [L.Jet.var(v, i, self.p) for i, v in enumerate(theta)]
        c = t[-1] if self.natural is None else L.Jet.const(self.natural, self.p)
        if y is None:
            return c, L.Jet.const(1, self.p) - c
        eta = t[g] + t[self.groups + (g if self.slopes > 1 else 0)] * ((y - self.center) / self.spread)
        one = L.Jet.const(1, self.p)
        s = L.jet_survival(self.base, eta)
        f = L.jet_distribution(self.base, eta)
        return c + (one - c) * f, (one - c) * s

    def likelihood(self, theta):
        total = L.Jet.const(0, self.p)
        for y, g, r, n in self.cells:
            p, q = self.chance(theta, y, g)
            if r:
                total = total + p.ln() * mp.mpf(r)
            if n - r:
                total = total + q.ln() * mp.mpf(n - r)
        return total

    def newton(self, theta):
        j = self.likelihood(theta)
        for _ in range(300):
            d = [1 / mp.sqrt(abs(j.h[a][a])) for a in range(self.p)]
            h = mp.matrix(self.p, self.p)
            for a in range(self.p):
                for b in range(self.p):
                    h[a, b] = -j.h[a][b] * d[a] * d[b]
            g = mp.matrix([x * y for x, y in zip(j.g, d)])
            try:
                mp.cholesky(h)
                step, definite = mp.lu_solve(h, g), True
            except (ValueError, ZeroDivisionError):
                step, definite = g, False
            size = max(abs(s) for s in step)
            if size < mp.mpf(10) ** -38:
                return (theta, j.v) if definite else None
            t = mp.mpf(1)
            while True:
                new = [a + t * s * x for a, s, x in zip(theta, step, d)]
                ok = self.natural is not None or 0 < new[-1] < 1
                if ok:
                    nj = self.likelihood(new)
                    if nj.v >= j.v or size < mp.mpf(10) ** -18:
                        break
                t /= 2
                if t < mp.mpf(10) ** -30:
                    return None
            theta, j = new, nj
        return None

    def rough(self, theta):
        c = theta[-1] if self.natural is None else float(self.natural)
        if not 0 <= c < 1:
            return 1e300
        total = 0.0
        for y, g, r, n in self.cells:
            if y is None:
                p = c
            else:
                eta = theta[g] + theta[self.groups + (g if self.slopes > 1 else 0)] * float((y - self.center) / self.spread)
                f = {'smallest': lambda: -math.expm1(-math.exp(min(eta, 700))), 'largest': lambda: math.exp(-math.exp(min(-eta, 700))),
                     'normal': lambda: 0.5 * math.erfc(-eta / math.sqrt(2)), 'logistic': lambda: 1 / (1 + math.exp(min(-eta, 700)))}[self.base]()
                p = c + (1 - c) * f
            if r and p <= 0 or n - r and p >= 1:
                return 1e300
            total += (r * math.log(p) if r else 0) + ((n - r) * math.log1p(-p) if n - r else 0)
        return -total

    def maximum(self):
        best = None
        for c in ([0.005, 0.03, 0.08, 0.15, 0.3] if self.natural is None else [None]):
            for b in (0.5, 1.5, 4.0):
                start = [0.0] * self.groups + [b] * self.slopes + ([] if c is None else [c])
                found = minimize(self.rough, start, method='Nelder-Mead', options={'xatol': 1e-9, 'fatol': 1e-11, 'maxiter': 20000, 'maxfev': 20000})
                fit = self.newton([mp.mpf(float(v)) for v in found.x]) if found.fun < 1e299 and (c is None or found.x[-1] > 1e-7) else None
                if fit and (best is None or fit[1] > best[1]):
                    best = fit
                if c is None and best:
                    return best
        return best

    def covariance(self, theta):
        info = mp.matrix(self.p, self.p)
        for y, g, _, n in self.cells:
            p, q = self.chance(theta, y, g)
            if p.v == 0:
                continue
            for a in range(self.p):
                for b in range(self.p):
                    info[a, b] += n * p.g[a] * p.g[b] / (p.v * q.v)
        return info ** -1



def fieller(a, b, p, vaa, vab, vbb, z):
    """The x with (a + bx - p)^2 = z^2 (vaa + 2x vab + x^2 vbb), and (p - a)/b with its error."""
    m = (p - a) / b
    se = mp.sqrt(vaa + 2 * m * vab + m * m * vbb) / b
    A = b * b - z * z * vbb
    if A <= 0:
        return m, se, None, None
    B = b * (a - p) - z * z * vab
    C = (a - p) ** 2 - z * z * vaa
    root = mp.sqrt(B * B - A * C)
    return m, se, (-B - root) / A, (-B + root) / A


def case(name, family, rows, groups=None, natural=0.0, level=0.95, percents=(1, 10, 50), stresses=()):
    """`rows`: (stress, events, trials); `natural`: a value, or None to estimate it."""
    base, logs = FAMILIES[family]
    z = z_of(level)
    count = 1 if groups is None else max(groups) + 1
    merged = {}
    for (s, r, n), g in zip(rows, groups or [0] * len(rows)):
        if n:
            old = merged.get((g, float(s)), (0, 0))
            merged[(g, float(s))] = (old[0] + r, old[1] + n)
    y_of = lambda s: (mp.log(number(float(s))) if s > 0 else None) if logs else number(float(s))
    keys = sorted(merged)
    cells = [(y_of(s), g, *merged[(g, s)]) for g, s in keys]

    def best(cells, count, separate):
        """The fit, with the natural response where the likelihood is highest: 0 or above."""
        if natural is not None:
            model = Model(base, cells, count, separate, number(natural))
            return model, *model.maximum()
        inside = Model(base, cells, count, separate, None)
        found = inside.maximum()
        edge = None
        if all(y is not None or r == 0 for y, _, r, _ in cells):
            zero = Model(base, [c for c in cells if c[0] is not None], count, separate, mp.mpf(0))
            edge = zero, *zero.maximum()
        if found is None or edge is not None and edge[2] >= found[1]:
            return edge
        return inside, *found

    model, theta, _ = best(cells, count, False)
    cov = model.covariance(theta)
    free = model.natural is None
    c = theta[-1] if free else model.natural
    k = count
    center, spread = model.center, model.spread
    # At a stress of 0, in the stress's own units.
    b = theta[k] / spread
    raw = [theta[g] - b * center for g in range(count)] + [b]
    jac = mp.matrix(k + 1, k + 1)
    for g in range(count):
        jac[g, g], jac[g, k] = 1, -center / spread
    jac[k, k] = 1 / spread
    small = mp.matrix(k + 1, k + 1)
    for i in range(k + 1):
        for j in range(k + 1):
            small[i, j] = cov[i, j]
    v = jac * small * jac.T
    coefficients = []
    for i, value in enumerate(raw):
        se = mp.sqrt(v[i, i])
        coefficients.append({'group': i if i < k else None, 'estimate': out(value), 'se': out(se), 'z': out(value / se), 'p': out(two_sided(value / se))})

    def own(m, se, low, high):
        if not logs:
            return {'estimate': out(m), 'se': out(se), 'lower': out(low), 'upper': out(high)}
        return {'estimate': out(mp.exp(m)), 'se': out(mp.exp(m) * se), 'lower': None if low is None else out(mp.exp(low)),
                'upper': None if high is None else out(mp.exp(high))}

    def plain(m, se):
        return {'estimate': out(m), 'se': out(se), 'lower': out(m - z * se), 'upper': out(m + z * se)}

    def survival(s, g):
        y = y_of(s)
        p, q = model.chance(theta, y, g)
        se = mp.sqrt(mp.fsum(p.g[i] * cov[i, j] * p.g[j] for i in range(model.p) for j in range(model.p)))
        if y is None and not free:
            low = high = q.v
        elif free:
            d = z * se / (p.v * q.v)
            low, high = (1 / (1 + p.v / q.v * mp.exp(e)) for e in (d, -d))
        else:
            eta = raw[g] + b * y
            e = mp.sqrt(v[g, g] + 2 * y * v[g, k] + y * y * v[k, k])
            low, high = ((1 - c) * L.survival(base, eta + d) for d in (z * e, -z * e))
        return {'estimate': out(q.v), 'se': out(se), 'lower': out(low), 'upper': out(high)}

    weibull = family == 'weibull'
    shown = []
    for g in range(count):
        m = -raw[g] / b
        se = mp.sqrt(v[g, g] + 2 * m * v[g, k] + m * m * v[k, k]) / b
        place = plain(m, se)
        if weibull:
            place = {'estimate': out(mp.exp(m)), 'se': out(mp.exp(m) * se), 'lower': out(mp.exp(m - z * se)), 'upper': out(mp.exp(m + z * se))}
        shown.append({
            'location': place,
            'percentiles': [own(*fieller(raw[g], b, L.quantile(base, number(p) / 100), v[g, g], v[g, k], v[k, k], z)) for p in percents],
            'survival': [survival(s, g) for s in stresses],
        })
    strengths = []
    for i in range(1, count):
        for j in range(i):
            vaa = v[i, i] + v[j, j] - 2 * v[i, j]
            strengths.append({'a': i, 'b': j, **own(*fieller(raw[i] - raw[j], b, 0, vaa, v[i, k] - v[j, k], v[k, k], z))})
    relative = mp.sqrt(v[k, k]) / b
    shape = b if weibull else 1 / b
    result = {
        'trials': float(sum(n for *_, n in cells)), 'events': float(sum(r for _, _, r, _ in cells)), 'coefficients': coefficients,
        'natural': {'estimate': out(c)}, 'naturalAtZero': natural is None and not free, 'sigma': out(1 / b),
        'spread': {'estimate': out(shape), 'se': out(shape * relative), 'lower': out(shape * mp.exp(-z * relative)),
                   'upper': out(shape * mp.exp(z * relative))},
        'groups': shown, 'strengths': strengths, 'g': out(z * z * relative ** 2),
    }
    if free:
        se = mp.sqrt(cov[k + 1, k + 1])
        d = z * se / (c * (1 - c))
        result['natural'] = {'estimate': out(c), 'se': out(se), 'lower': out(1 / (1 + (1 - c) / c * mp.exp(d))),
                             'upper': out(1 / (1 + (1 - c) / c * mp.exp(-d)))}
    # Goodness of fit and ln L with the binomial coefficients.
    pearson, deviance, lnl, used, table = [], [], [], 0, []
    for (g, s), (y, _, r, n) in zip(keys, cells):
        p, q = model.chance(theta, y, g)
        p, q = p.v, q.v
        if p == 0:
            table.append({'group': g, 'stress': s, 'trials': float(n), 'events': float(r), 'chance': 0.0, 'expected': 0.0})
            continue
        used += 1
        pearson.append((r - n * p) ** 2 / (n * p * q))
        deviance.append(2 * ((r * mp.log(r / (n * p)) if r else 0) + ((n - r) * mp.log((n - r) / (n * q)) if n - r else 0)))
        lnl.append(mp.loggamma(n + 1) - mp.loggamma(r + 1) - mp.loggamma(n - r + 1) + r * mp.log(p) + (n - r) * mp.log(q))
        table.append({'group': g, 'stress': s, 'trials': float(n), 'events': float(r), 'chance': out(p), 'expected': out(n * p),
                      'residual': out((r - n * p) / mp.sqrt(n * p * q))})
    df = used - count - 1 - (1 if free else 0)
    zero = {'chi': None, 'df': 0, 'p': None}
    result['logLikelihood'] = out(mp.fsum(lnl))
    result['pearson'] = chi2(mp.fsum(pearson), df) if df > 0 else {**zero, 'chi': out(mp.fsum(pearson))}
    result['deviance'] = chi2(mp.fsum(deviance), df) if df > 0 else {**zero, 'chi': out(mp.fsum(deviance))}
    result['cells'] = len(cells)
    if len(cells) <= 200:
        result['rows'] = table
    if count > 1:
        here = model.likelihood(theta).v
        result['slopes'] = chi2(2 * (best(cells, count, True)[2] - here), count - 1)
        result['groupTest'] = chi2(2 * (here - best([(y, 0, r, n) for y, _, r, n in cells], 1, False)[2]), count - 1)
    entry = {
        'name': name,
        'input': {'family': family, 'stress': [float(s) for s, _, _ in rows], 'events': [float(r) for _, r, _ in rows],
                  'trials': [float(n) for *_, n in rows], **({'groups': list(groups), 'count': count} if groups else {}), 'natural': natural,
                  'level': level, 'percents': [float(p) for p in percents], 'stresses': [float(s) for s in stresses]},
        'expected': result,
    }
    return entry


def near(v, printed, digits):
    return abs(mp.mpf(v) - mp.mpf(printed)) <= mp.mpf(10) ** -digits * mp.mpf('0.5001')


LINKS = {'normal': 'Probit', 'lognormal': 'Probit', 'logistic': 'Logit', 'loglogistic': 'Logit', 'smallest-extreme': 'CLogLog', 'weibull': 'CLogLog',
         'largest-extreme': 'LogLog'}


def statsmodels_check(entry):
    """statsmodels' GLM, on the rows as given, agrees with the coefficients, their errors and the
    deviance wherever the model is one it fits: no natural response, and stresses it can carry
    without scaling them."""
    import statsmodels.api as sm
    given, e = entry['input'], entry['expected']
    stress = np.array(given['stress'])
    logs = given['family'] in ('lognormal', 'loglogistic', 'weibull')
    if given['natural'] != 0 or not 1e-3 < abs(stress[0]) < 1e6 or logs and (stress <= 0).any():
        return False
    x = np.log(stress) if logs else stress
    groups = np.array(given.get('groups', [0] * len(x)))
    X = np.column_stack([groups == g for g in range(given.get('count', 1))] + [x]).astype(float)
    r, n = np.array(given['events']), np.array(given['trials'])
    link = getattr(sm.families.links, LINKS[given['family']])()
    with warnings.catch_warnings():
        # Its scoring stops on the deviance, which settles long before the coefficients do, so it takes every step.
        warnings.simplefilter('ignore')
        fit = sm.GLM(np.column_stack([r, n - r]), X, family=sm.families.Binomial(link=link)).fit(maxiter=500, tol=0)
    ours = [(c['estimate'], c['se']) for c in e['coefficients']]
    close = lambda a, b: abs(a - b) <= 1e-8 * max(abs(a), abs(b), 1e-3)
    L.check(all(close(a, b) and close(s, t) for (a, s), b, t in zip(ours, fit.params, fit.bse)) and
            (e['cells'] < len(x) or close(e['deviance']['chi'], fit.deviance)),  # rows at one stress are pooled here, not there
            f"statsmodels, {entry['name']}")
    return True


PANELS = [(0.6, 0, 15), (0.8, 2, 15), (1.0, 3, 15), (1.2, 9, 15), (1.4, 11, 15), (1.6, 14, 15)]
ROTENONE = [(10.2, 44, 50), (7.7, 42, 49), (5.1, 24, 46), (3.8, 16, 48), (2.6, 6, 50), (0, 0, 49)]
BUDWORMS = [(2 ** i, r, 20) for r_ in ([1, 4, 9, 13, 18, 20], [0, 2, 6, 10, 12, 16]) for i, r in enumerate(r_)]
BEETLES = [(1.6907, 6, 59), (1.7242, 13, 60), (1.7552, 18, 62), (1.7842, 28, 56), (1.8113, 52, 63), (1.8369, 53, 59), (1.8610, 61, 62), (1.8839, 60, 60)]


def main():
    cases = []

    def add(*a, **k):
        entry = case(*a, **k)
        cases.append(entry)
        return entry['expected']

    # Venables and Ripley print the males as the first level's rise over the females', on log2 of the dose.
    e = add('budworms', 'loglogistic', BUDWORMS, [0] * 6 + [1] * 6, percents=[25, 50, 75], stresses=[4, 10])
    ln2 = mp.log(2)
    c = e['coefficients']
    male, female = c[0]['estimate'], c[1]['estimate']
    L.check(near(female, '-3.4732', 4) and near(c[1]['se'], '0.4685', 4) and near(male - female, '1.1007', 4) and near(c[2]['estimate'] * ln2, '1.0642', 4) and
            near(c[2]['se'] * ln2, '0.1311', 4) and near(e['deviance']['chi'], '6.7571', 4) and near(e['slopes']['chi'], '1.763', 3),
            'Venables and Ripley, the budworms')
    for p, dose, se in zip(e['groups'][1]['percentiles'], ('2.2313', '3.2636', '4.2959'), ('0.250', '0.230', '0.275')):
        L.check(near(mp.log(p['estimate']) / ln2, dose, 4) and near(p['se'] / p['estimate'] / ln2, se, 3), 'Venables and Ripley, the doses')
    for family, printed in (('logistic', '11.23'), ('normal', '10.12'), ('smallest-extreme', '3.45')):
        e = add(f'beetles, {family}', family, BEETLES, percents=[1, 5, 50, 95], stresses=[1.7, 1.9])
        L.check(near(e['deviance']['chi'], printed, 2) and e['deviance']['df'] == 6, f'Dobson and Barnett, the beetles, {family}')
    e = add('panels', 'normal', PANELS, percents=[1, 5, 10, 50], stresses=[0.75])
    g = e['groups'][0]
    L.check(near(g['location']['estimate'], '1.184', 3) and near(g['location']['se'], '0.047', 3) and near(e['sigma'], '0.283', 3) and
            near(e['spread']['se'], '0.049', 3) and near(e['coefficients'][0]['estimate'], '-4.185', 3) and near(e['coefficients'][1]['estimate'], '3.535', 3) and
            near(e['pearson']['chi'], '1.49', 2) and near(e['pearson']['p'], '0.83', 2), 'the panels')
    for family in ('logistic', 'weibull', 'largest-extreme'):
        add(f'panels, {family}', family, PANELS, level=0.9, stresses=[0.75])
    add('rotenone', 'lognormal', ROTENONE, percents=[1, 10, 50, 90, 99], stresses=[2, 12])
    add('rotenone, natural response estimated', 'lognormal', ROTENONE, natural=None, stresses=[2])
    add('rotenone, natural response given', 'lognormal', ROTENONE, natural=0.01, stresses=[0, 2])
    # Bursts of static: some boards fail without one.
    static = [(0, 6, 60), (1, 5, 40), (1.5, 6, 40), (2, 10, 40), (2.5, 19, 40), (3, 28, 40), (4, 38, 40)]
    for family in ('lognormal', 'weibull'):
        add(f'static, {family}', family, static, natural=None, percents=[1, 10, 50], stresses=[0, 1, 2])
    add('static, normal', 'normal', static[1:], natural=None, percents=[1, 10, 50], stresses=[1, 2])
    three = [(s, r, 25) for r_ in ([1, 3, 9, 16, 22], [0, 2, 5, 11, 19], [2, 7, 13, 21, 24]) for s, r in zip((4, 6, 8, 10, 12), r_)]
    add('three groups', 'weibull', three, [g for g in range(3) for _ in range(5)], percents=[5, 50], stresses=[5])
    add('three groups with a natural response', 'normal', [(0, 2, 40)] + three, [0] + [g for g in range(3) for _ in range(5)], natural=None, percents=[5, 50], stresses=[5])
    # One unit a row, unequal trials, few events: Fieller's interval has no end.
    single = [(5, 0, 1), (6, 0, 1), (7, 1, 1), (8, 0, 1), (9, 0, 1), (10, 1, 1), (11, 0, 1), (12, 1, 1), (13, 1, 1), (9, 1, 1)]
    add('one unit a row', 'logistic', single, stresses=[8])
    add('a billion units', 'lognormal', [(s, round(n * 1e9 * p), n * 10 ** 9) for s, n, p in ((2, 1, 0.031), (3, 1, 0.22), (4, 1, 0.48), (5, 1, 0.71))], stresses=[2.5])
    add('stresses a billion off', 'normal', [(s + 10 ** 9, r, n) for s, r, n in ((1, 1, 20), (2, 4, 20), (3, 11, 20), (4, 17, 20))], stresses=[10 ** 9 + 2])
    for scale in (1e150, 1e-150):
        add(f'stresses near {scale:g}', 'weibull', [(float(mp.mpf(s) * mp.mpf(scale)), r, n) for s, r, n in PANELS], stresses=[0.75 * scale])
    L.check(sum(statsmodels_check(entry) for entry in cases) >= 10, 'statsmodels on ten cases')
    json.dump({'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
