"""Reference answers for Stat > Reliability/Survival > Regression with life data (P11).

Published fit, checked to every digit printed:
- Nelson and Hahn's motorettes (Technometrics 14, 1972), a Weibull regression on temperature as
  Venables and Ripley print it (Modern Applied Statistics with S, 4th ed., chapter 13).
The Learn article's hoses, checked to every digit it prints, and every other case, are worked out at
60 digits by lifeShared.py, whose maximum likelihood is lifeData.py's.

python3 scripts/references/lifeRegression.py > src/analyses/references/life-regression.json
"""
import itertools, json, os, sys

import mpmath as mp
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lifeData as L  # noqa: E402  the life-data scripts share their likelihoods
from lifeShared import Fit, alone, bounds, chi2, counts, number, out, relation, shapes, two_sided, z_of  # noqa: E402

# Nelson and Hahn's motorettes: hours to failure at each temperature, and the units removed.
MOTORETTES = {
    150: ([], [8064] * 10), 170: ([1764, 2772, 3444, 3542, 3780, 4860, 5196], [5448] * 3),
    190: ([408, 408, 1344, 1344, 1440], [1680] * 5), 220: ([408, 408, 504, 504, 504], [528] * 5),
}


def design(terms, continuous, categorical, rows, value):
    """The model's columns after the constant: (term, levels, values). A categorical predictor is
    (1, 0) against its first level; `value(i, f)` is row i's number or level for predictor f."""
    c = len(continuous)
    columns = []
    for t, term in enumerate(terms):
        numbers = [f for f in term if f < c]
        factors = [f - c for f in term if f >= c]
        for levels in itertools.product(*[range(1, len(categorical[f]['levels'])) for f in factors]):
            column = []
            for i in rows:
                v = mp.mpf(1)
                for f in numbers:
                    v *= number(value(i, f))
                for f, level in zip(factors, levels):
                    v *= 1 if value(i, c + f) == level else 0
                column.append(v)
            columns.append((t, list(levels), column))
    return columns


def case(name, family, data, continuous=(), categorical=(), terms=(), given=None, level=0.95, percents=(10, 50), times=(), new=None):
    """`continuous`: each predictor's values; `categorical`: {'levels', 'codes'}; `new`: the rows to
    predict at, each the predictors' numbers then levels' places."""
    z = z_of(level)
    c = len(continuous)
    sigma = None if given is None or family == 'exponential' else 1 / number(given) if family == 'weibull' else number(given)
    n = len(data)

    def value(i, f):
        return continuous[f][i] if f < c else categorical[f - c]['codes'][i]

    columns = design(terms, continuous, categorical, range(n), value)
    covariates = [col for _, _, col in columns]
    fit = Fit(family, data, covariates, sigma)
    null = Fit(family, data, (), sigma)
    tested = fit.coefficients(z)
    coefficients = [{'term': None, 'levels': [], 'aliased': False, **tested[0]}]
    coefficients += [{'term': t, 'levels': levels, 'aliased': False, **row} for (t, levels, _), row in zip(columns, tested[1:])]
    tests = []
    for t in range(len(terms)):
        own = [j + 1 for j, (u, _, _) in enumerate(columns) if u == t]
        v = mp.matrix(len(own), len(own))
        for a, i in enumerate(own):
            for b, j in enumerate(own):
                v[a, b] = fit.cov[i][j]
        b = mp.matrix([fit.b[i] for i in own])
        wald = (b.T * v ** -1 * b)[0]
        without = Fit(family, data, [col for u, _, col in columns if u != t], sigma)
        tests.append({'df': len(own), 'wald': chi2(wald, len(own)), 'lr': chi2(2 * (fit.value - without.value), len(own))})
    ratios = []
    if fit.logs:
        for f in range(c + len(categorical)):
            holding = [t for t, term in enumerate(terms) if f in term]
            if len(holding) != 1 or len(terms[holding[0]]) != 1:
                continue
            own = {tuple(levels): j + 1 for j, (u, levels, _) in enumerate(columns) if u == holding[0]}
            pairs = [((), None)] if f < c else [((a,), (b,)) for a in range(1, len(categorical[f - c]['levels'])) for b in range(a)]
            for a, b in pairs:
                g = [mp.mpf(0)] * len(fit.cov)
                g[own[a]] += 1
                if b in own:
                    g[own[b]] -= 1
                ln = mp.fsum(x * y for x, y in zip(g, fit.b))
                e = fit.logged(ln, fit.error(g), z)
                levels = {} if f < c else {'levelA': a[0], 'levelB': b[0]}
                ratios.append({'predictor': f, **levels, 'ratio': e['estimate'], 'lower': e['lower'], 'upper': e['upper']})
    keys, cell = [], []
    used = sorted({f for term in terms for f in term})
    for i in range(n):
        key = tuple(value(i, f) for f in used)
        if key not in keys:
            keys.append(key)
        cell.append(keys.index(key))
    can = []
    for g in range(len(keys)):
        if alone([row for row, h in zip(data, cell) if h == g]):
            can.append(g)
    x_of = lambda i: [col[i] for col in covariates]
    residuals = None
    if all(k in ('exact', 'right') for k, *_ in data) and all(w == 1 for *_, w in data):
        z_values = sorted(fit.standardized(mp.mpf(a), x_of(i)) for i, (k, a, _, _) in enumerate(data) if k == 'exact')
        residuals = {'standardized': [out(r) for r in z_values], 'coxSnell': [out(-mp.log(L.survival(fit.base, r))) for r in z_values]}
    predictions = []
    if new:
        there = design(terms, continuous, categorical, range(len(new)), lambda i, f: new[i][f])
        for i in range(len(new)):
            x = [col[i] for _, _, col in there]
            predictions.append({'row': n + 1 + i, 'percentiles': [fit.percentile(p, x, z) for p in percents],
                                'survival': [fit.survival(t, x, z) for t in times]})
    free = len(covariates) + 1 + (0 if fit.held else 1)
    start, end, weights = bounds(data)
    entry = {
        'name': name,
        'input': {
            'family': family, 'start': start, 'end': end, **({} if all(w == 1 for w in weights) else {'weights': weights}),
            'continuous': [[float(v) for v in col] for col in continuous], 'categorical': list(categorical), 'terms': [list(t) for t in terms],
            'given': given, 'level': level, 'percents': [float(p) for p in percents], 'times': [float(t) for t in times],
            **({'predict': {'continuous': [[float(row[f]) for row in new] for f in range(c)],
                            'categorical': [[row[c + f] for row in new] for f in range(len(categorical))],
                            'rows': list(range(n + 1, n + 1 + len(new)))}} if new else {}),
        },
        'expected': {
            'counts': counts(data), 'rows': n, 'logLikelihood': out(fit.value), 'nullLogLikelihood': out(null.value),
            'aic': out(2 * free - 2 * fit.value), 'coefficients': coefficients, 'spread': fit.spread(z), 'sigma': out(fit.sigma),
            'regression': chi2(2 * (fit.value - null.value), len(covariates)), 'terms': tests, 'ratios': ratios, 'settings': len(keys),
            'lackOfFit': relation(family, data, covariates, cell, sigma) if 1 < len(keys) <= 60 else None,
            'shapes': None if sigma is not None or len(keys) > 60 else shapes(family, data, cell, can),
            'predictions': predictions,
            **({'residuals': residuals} if residuals else {}),
        },
    }
    return entry, fit


def near(v, printed, digits):
    return abs(mp.mpf(v) - mp.mpf(printed)) <= mp.mpf(10) ** -digits * mp.mpf('0.5001')


# The Learn article's hoses: thousand cycles to a leak, stopped at 400, by supplier and MPa.
HOSES = [('A', 21, [54, 195, 228, 293, 354], 0), ('A', 28, [38, 52, 95, 113, 139], 0), ('B', 21, [210], 4), ('B', 28, [71, 150, 162, 169, 298], 0)]


def hoses():
    data, pressure, supplier = [], [], []
    for name, mpa, times, running in HOSES:
        part = L.exact(times) + [('right', 400, None, 1)] * running
        data += part
        pressure += [mpa] * len(part)
        supplier += [0 if name == 'A' else 1] * len(part)
    return data, pressure, {'levels': ['A', 'B'], 'codes': supplier}


def seeded(seed, n, kinds):
    """Pumps' seals: hours by temperature, speed and one of three materials, a unit in three known
    only between inspections."""
    rng = np.random.default_rng(seed)
    data, heat, speed, material = [], [], [], []
    for i in range(n):
        t, s, m = float(rng.integers(40, 121)), float(rng.choice([1500, 1800, 3000, 3600])), int(rng.integers(0, 3))
        mu = 12.4 - 0.021 * t - 0.00045 * s + [0, 0.55, -0.4][m]
        life = float(f'{np.exp(mu + 0.45 * np.log(-np.log(rng.uniform()))):.4g}')
        stop = float(rng.choice([4000, 8000, 12000]))
        if life >= stop:
            data.append(('right', stop, None, 1))
        elif kinds and i % 3 == 1:
            a = 1000 * np.floor(life / 1000)
            data.append(('left', a + 1000, None, 1) if a == 0 else ('interval', a, a + 1000, 1))
        else:
            data.append(('exact', life, None, 1))
        heat.append(t)
        speed.append(s)
        material.append(m)
    return data, heat, speed, {'levels': ['Carbon', 'Ceramic', 'Nitrile'], 'codes': material}


def main():
    cases = []

    def add(*a, **k):
        entry, fit = case(*a, **k)
        cases.append(entry)
        return entry['expected'], fit

    data, celsius = [], []
    for t, (times, removed) in MOTORETTES.items():
        part = L.exact(times) + [('right', r, None, 1) for r in removed]
        data += part
        celsius += [t] * len(part)
    e, fit = add('motorettes', 'weibull', data, [celsius], (), [[0]], percents=[10, 50], times=[8760], new=[[130], [200]])
    c = e['coefficients']
    L.check(near(c[0]['estimate'], '16.3185', 4) and near(c[0]['se'], '0.62296', 5) and near(c[1]['estimate'], '-0.0453', 4) and
            near(c[1]['se'], '0.00319', 5) and near(fit.eta, '-1.0956', 4) and near(mp.sqrt(fit.cov[-1][-1]), '0.21480', 5) and
            near(fit.value, '-147.4', 1) and near(e['nullLogLikelihood'], '-169.5', 1) and near(e['regression']['chi'], '44.32', 2),
            'Venables and Ripley, the motorettes')
    data, pressure, supplier = hoses()
    new = [[mpa, s] for s in (0, 1) for mpa in (21, 24, 28)]
    e, fit = add('hoses', 'weibull', data, [pressure], [supplier], [[1], [0]], percents=[10], times=[100, 200], new=new)
    c, r = e['coefficients'], e['ratios']
    L.check(near(c[0]['estimate'], '8.757', 3) and near(c[0]['se'], '0.772', 3) and near(c[0]['z'], '11.34', 2) and near(c[1]['estimate'], '0.773', 3) and
            near(c[1]['se'], '0.214', 3) and near(c[1]['z'], '3.61', 2) and near(c[2]['estimate'], '-0.1506', 4) and near(c[2]['se'], '0.0308', 4) and
            near(c[2]['z'], '-4.89', 2) and near(e['sigma'], '0.400', 3) and near(e['spread']['estimate'], '2.50', 2) and
            near(r[1]['ratio'], '2.17', 2) and near(r[1]['lower'], '1.42', 2) and near(r[1]['upper'], '3.29', 2), 'the hoses')
    b10 = [p['percentiles'][0]['estimate'] for p in e['predictions']]
    L.check(all(near(v, w, 1) for v, w in zip(b10, ['109.2', '69.5', '38.1', '236.5', '150.5', '82.4'])), 'the hoses, B10')
    add('hoses, slopes by supplier', 'lognormal', data, [pressure], [supplier], [[1], [0], [0, 1]], level=0.9, times=[100], new=new)
    add('hoses, exponential', 'exponential', data, [pressure], [supplier], [[1], [0]], times=[100], new=new)
    add('hoses, shape given', 'weibull', data, [pressure], [supplier], [[1], [0]], given=3, times=[100], new=new)
    add('hoses, suppliers alone', 'loglogistic', data, (), [supplier], [[0]], new=[[0], [1]])
    data, heat, speed, material = seeded(61, 60, False)
    new = [[80, 1800, 0], [60, 3600, 1], [150, 3600, 2]]
    add('seals', 'weibull', data, [heat, speed], [material], [[0], [1], [2]], percents=[1, 10, 50], times=[8000], new=new)
    add('seals, quadratic', 'lognormal', data, [heat, speed], [material], [[0], [1], [2], [0, 0], [0, 2]], times=[8000], new=new)
    data, heat, speed, material = seeded(62, 45, True)
    add('seals inspected', 'weibull', data, [heat, speed], [material], [[0], [1], [2]], times=[8000], new=new)
    add('seals inspected, loglogistic', 'loglogistic', data, [heat], [material], [[0], [1], [0, 1]], level=0.99, times=[8000], new=[r[:1] + r[2:] for r in new])
    # Values as they are: a strength that may be cut off by the machine's limit.
    rng = np.random.default_rng(63)
    dwell = [float(v) for v in rng.integers(5, 40, 30)]
    pull = [float(f'{12 + 0.35 * d - 0.004 * d * d + rng.normal() * 1.4:.4g}') for d in dwell]
    data = [('right', 18.0, None, 1) if p >= 18 else ('exact', p, None, 1) for p in pull]
    for family in ('normal', 'smallest-extreme', 'largest-extreme', 'logistic'):
        add(f'pull strength, {family}', family, data, [dwell], (), [[0], [0, 0]], times=[15], new=[[10], [50]])
    weights = [2, 1, 3] * 10
    add('pull strength with frequencies', 'normal', [(k, a, b, w) for (k, a, b, _), w in zip(data, weights)], [dwell], (), [[0]], times=[15], new=[[10]])
    data, pressure, supplier = hoses()
    add('a billion off', 'normal', [(k, a + 10 ** 9, b, w) for k, a, b, w in data], [[p + 10 ** 6 for p in pressure]], [supplier], [[1], [0]],
        times=[10 ** 9 + 100], new=[[21 + 10 ** 6, 0]])
    for scale in (1e150, 1e-150):
        add(f'times near {scale:g}', 'weibull', [(k, float(mp.mpf(a) * mp.mpf(scale)), b, w) for k, a, b, w in data],
            [[float(mp.mpf(p) * mp.mpf(1 / scale)) for p in pressure]], [supplier], [[1], [0]], times=[100 * scale], new=[[24 / scale, 1]])
    json.dump({'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
