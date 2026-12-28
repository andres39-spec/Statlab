"""Reference answers for Stat > Reliability/Survival > Accelerated life testing (P11).

Published fits, checked to every digit printed:
- NIST/SEMATECH e-Handbook, sections 8.4.2.1 and 8.4.2.2: components at 85, 105 and 125 C, an
  Arrhenius lognormal model (its 1/kT is 11605/(C + 273.16)).
- Meeker and Escobar, Statistical Methods for Reliability Data (1998), chapter 19: Device A (Hooper
  and Amster, 1990), 1/kT = 11605/(C + 273.15).
- Nelson's insulating fluid (Applied Life Data Analysis, 1982), an inverse power law on voltage, as
  Lawless fits it (Statistical Models and Methods for Lifetime Data, 2nd ed., chapter 6).
Every case is worked out at 60 digits by lifeShared.py, whose maximum likelihood is lifeData.py's:
no part of the engine's method (its double-precision Newton steps in beta/sigma, its delta-method
gradients) is used.

python3 scripts/references/acceleratedLife.py > src/analyses/references/accelerated-life.json
"""
import json, os, sys

import mpmath as mp
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import lifeData as L  # noqa: E402  the life-data scripts share their likelihoods
from lifeShared import Fit, alone, bounds, chi2, counts, number, out, relation, shapes, z_of  # noqa: E402

BOLTZMANN = mp.mpf('1.380649e-23') / mp.mpf('1.602176634e-19')
RELATIONS = {
    'arrhenius': lambda v: 1 / (BOLTZMANN * (number(v) + mp.mpf('273.15'))),
    'inverse': lambda v: 1 / (number(v) + mp.mpf('273.15')),
    'power': lambda v: mp.log(number(v)),
    'linear': number,
}


def row(relations, interaction, stress):
    x = [RELATIONS[r](v) for r, v in zip(relations, stress)]
    return x + [x[0] * x[1]] if interaction else x


def case(name, family, data, stresses, relations, design=(), interaction=False, given=None, level=0.95, percents=(10, 50), times=()):
    """`stresses` holds each row's stresses, `design` each condition of use's."""
    z = z_of(level)
    sigma = None if given is None or family == 'exponential' else 1 / number(given) if family == 'weibull' else number(given)
    tested = sorted(set(stresses))
    cell = [tested.index(s) for s in stresses]
    rows = [row(relations, interaction, s) for s in tested]
    width = len(rows[0])
    covariates = [[rows[c][j] for c in cell] for j in range(width)]
    fit = Fit(family, data, covariates, sigma)
    none = Fit(family, data, (), sigma)

    def at(stress):
        x = row(relations, interaction, stress)
        return {'stress': [float(s) for s in stress], 'location': out(fit.mu(x)), 'parameters': fit.parameters(x, z),
                'percentiles': [fit.percentile(p, x, z) for p in percents], 'survival': [fit.survival(t, x, z) for t in times]}

    conditions, own = [], []
    for c, stress in enumerate(tested):
        part = [d for d, g in zip(data, cell) if g == c]
        entry = at(stress)
        entry['counts'] = counts(part)
        entry['longest'] = float(max(t for _, a, b, _ in part for t in (a, b) if t is not None))
        if any(k != 'right' for k, *_ in part) if family == 'exponential' or sigma is not None else alone(part):
            single = Fit(family, part, (), sigma)
            entry['own'] = single.parameters([], z)
            entry['ownLocation'], entry['ownSigma'] = out(single.mu([])), out(single.sigma)
            own.append(c)
        else:
            entry['own'] = []
        conditions.append(entry)
    factors = []
    if fit.logs:
        for d, use in enumerate(design):
            for t, stress in enumerate(tested):
                gap = [a - b for a, b in zip(row(relations, interaction, use), row(relations, interaction, stress))]
                ln = mp.fsum(g * b for g, b in zip(gap, fit.b[1:]))
                se = fit.error([mp.mpf(0)] + gap + ([] if fit.held else [mp.mpf(0)]))
                factors.append({'design': d, 'tested': t, **fit.logged(ln, se, z)})
    free = width + 1 + (0 if fit.held else 1)
    residuals = None
    if all(k in ('exact', 'right') for k, *_ in data) and all(w == 1 for *_, w in data):
        residuals = sorted(fit.standardized(mp.mpf(a), rows[c]) for (k, a, _, _), c in zip(data, cell) if k == 'exact')
        residuals = {'standardized': [out(r) for r in residuals], 'coxSnell': [out(-mp.log(L.survival(fit.base, r))) for r in residuals]}
    start, end, weights = bounds(data)
    entry = {
        'name': name,
        'input': {
            'family': family, 'start': start, 'end': end, **({} if all(w == 1 for w in weights) else {'weights': weights}),
            'stresses': [{'relation': r, 'values': [float(s[k]) for s in stresses], 'design': [float(d[k]) for d in design]}
                         for k, r in enumerate(relations)],
            'interaction': interaction, 'given': given, 'level': level, 'percents': [float(p) for p in percents],
            'times': [float(t) for t in times],
        },
        'expected': {
            'counts': counts(data), 'logLikelihood': out(fit.value), 'aic': out(2 * free - 2 * fit.value),
            'coefficients': fit.coefficients(z), 'spread': fit.spread(z), 'sigma': out(fit.sigma),
            'stressTest': chi2(2 * (fit.value - none.value), width),
            'shapes': None if sigma is not None else shapes(family, data, cell, own),
            'relation': relation(family, data, covariates, cell, sigma),
            'tested': conditions, 'design': [at(d) for d in design], 'factors': factors,
            **({'residuals': residuals} if residuals else {}),
        },
    }
    return entry, fit


# The Learn article's capacitors.
CAPACITORS = {
    85: ([1140, 1460, 1920, 2510, 2800], 5), 105: ([730, 1260, 2030, 2290, 2670, 2690, 2810], 3),
    125: ([150, 610, 630, 650, 700, 830, 860, 1050, 1450, 1930], 0),
}
# Device A: hours to failure, and the units still running at 5,000 h.
DEVICE_A = {
    10: ([], 30), 40: ([1298, 1390, 3187, 3241, 3261, 3313, 4501, 4568, 4841, 4982], 90),
    60: ([581, 925, 1432, 1586, 2452, 2734, 2772, 4106, 4674], 11),
    80: ([283, 361, 515, 638, 854, 1024, 1030, 1045, 1767, 1777, 1856, 1951, 1964, 2884], 1),
}
# Nelson's insulating fluid: minutes to breakdown by kilovolts.
FLUID = {
    26: [5.79, 1579.52, 2323.7], 28: [68.85, 426.07, 110.29, 108.29, 1067.6],
    30: [17.05, 22.66, 21.02, 175.88, 139.07, 144.12, 20.46, 43.40, 194.90, 47.30, 7.74],
    32: [0.40, 82.85, 9.88, 89.29, 215.10, 2.75, 0.79, 15.93, 3.91, 0.27, 0.69, 100.58, 27.80, 13.95, 53.24],
    34: [0.96, 4.15, 0.19, 0.78, 8.01, 31.75, 7.35, 6.50, 8.27, 33.91, 32.52, 3.16, 4.85, 2.78, 4.67, 1.31, 12.06, 36.71, 72.89],
    36: [1.97, 0.59, 2.58, 1.69, 2.71, 25.50, 0.35, 0.99, 3.99, 3.67, 2.07, 0.96, 5.35, 2.90, 13.77],
    38: [0.47, 0.73, 1.40, 0.74, 0.39, 1.13, 0.09, 2.38],
}


def cells(table, stop):
    data, stresses = [], []
    for stress, (times, running) in table.items():
        part = L.exact(times) + [('right', stop, None, 1)] * running
        data += part
        stresses += [(stress,)] * len(part)
    return data, stresses


def near(v, printed, digits):
    """v rounds to the value printed with so many decimals."""
    return abs(v - mp.mpf(printed)) <= mp.mpf(10) ** -digits * mp.mpf('0.5001')


def published():
    """The fits their authors print, on their own 1/kT."""
    data, x = [], []
    for celsius, failures, running in L.CELLS:
        part = L.exact(failures) + L.right([1000], running)
        data += part
        x += [11605 / (mp.mpf(celsius) + mp.mpf('273.16'))] * len(part)
    fit = Fit('lognormal', data, [x])
    # The page prints 0.0761 for the slope's standard deviation, from the slope over its z.
    L.check(near(fit.b[0], '-19.906', 3) and near(fit.b[1], '0.863', 3) and near(fit.eta, '-0.259', 3) and near(fit.value, '-476.7', 1),
            'e-Handbook 8.4.2.2')
    L.check(near(mp.sqrt(fit.cov[1][1]), '0.0761', 4) and near(mp.sqrt(fit.cov[0][0]), '2.3204', 4), 'e-Handbook 8.4.2.2, the errors')
    data, stresses = cells(DEVICE_A, 5000)
    fit = Fit('lognormal', data, [[11605 / (mp.mpf(s[0]) + mp.mpf('273.15')) for s in stresses]])
    L.check(near(fit.b[0], '-13.469', 3) and near(fit.b[1], '0.6279', 4) and near(fit.sigma, '0.9778', 4) and near(fit.value, '-321.7', 1),
            'Meeker and Escobar, Device A')
    data = [d for v in FLUID for d in L.exact(FLUID[v])]
    fit = Fit('weibull', data, [[mp.log(v) for v in FLUID for _ in FLUID[v]]])
    L.check(near(fit.b[0], '64.85', 2) and near(fit.b[1], '-17.73', 2) and near(fit.sigma, '1.288', 3), 'Lawless, the insulating fluid')


def seeded(seed, relations, levels, shape, coefficients, n, stop, logs=True, base='smallest'):
    """n units at each condition, stopped at a time, the times rounded as a log sheet would."""
    rng = np.random.default_rng(seed)
    data, stresses = [], []
    for stress in levels:
        x = [float(v) for v in row(relations, len(coefficients) > 3, stress)]
        mu = coefficients[0] + sum(b * v for b, v in zip(coefficients[1:], x))
        for _ in range(n):
            u = rng.uniform()
            q = {'smallest': np.log(-np.log(u)), 'normal': float(L.quantile('normal', mp.mpf(u))), 'logistic': np.log(1 / u - 1)}[base]
            y = mu + q / shape
            t = float(f'{np.exp(y) if logs else y:.4g}')
            data.append(('right', stop, None, 1) if t >= stop else ('exact', t, None, 1))
            stresses.append(tuple(stress))
    return data, stresses


def main():
    published()
    cases = []

    def add(*a, **k):
        cases.append(case(*a, **k)[0])

    capacitors, at = cells(CAPACITORS, 3000)
    add('capacitors', 'weibull', capacitors, at, ['arrhenius'], [(55,)], percents=[1, 10, 50, 63.2], times=[3000, 10000])
    add('capacitors, lognormal', 'lognormal', capacitors, at, ['inverse'], [(55,), (45,)], level=0.9, times=[8760])
    add('capacitors, exponential', 'exponential', capacitors, at, ['arrhenius'], [(55,)], times=[1000])
    add('capacitors, shape given', 'weibull', capacitors, at, ['arrhenius'], [(55,)], given=1.5, level=0.99, times=[1000])
    device, at = cells(DEVICE_A, 5000)
    add('Device A', 'lognormal', device, at, ['arrhenius'], [(10,), (25,)], percents=[1, 5, 10, 50], times=[10000, 30000])
    add('Device A, Weibull', 'weibull', device, at, ['arrhenius'], [(10,)], times=[10000, 30000])
    fluid, at = [d for v in FLUID for d in L.exact(FLUID[v])], [(v,) for v in FLUID for _ in FLUID[v]]
    add('insulating fluid', 'weibull', fluid, at, ['power'], [(20,)], percents=[1, 10, 63.2], times=[100, 1440])
    add('insulating fluid, loglogistic', 'loglogistic', fluid, at, ['power'], [(20,), (22.5,)], times=[100])
    handbook, at = [], []
    for celsius, failures, running in L.CELLS:
        part = L.exact(failures) + L.right([1000], running)
        handbook += part
        at += [(celsius,)] * len(part)
    add('e-Handbook 8.4.2', 'lognormal', handbook, at, ['arrhenius'], [(25,)], times=[100000])
    # Two stresses, with and without their interaction.
    grid = [(t, v) for t in (60, 80, 100) for v in (12, 16, 24)]
    lamps, at = seeded(41, ['arrhenius', 'power'], grid, 2.2, [-7.0, 0.55, -1.1], 6, 4000)
    add('lamps', 'weibull', lamps, at, ['arrhenius', 'power'], [(40, 12)], times=[20000])
    add('lamps, interaction', 'weibull', lamps, at, ['arrhenius', 'power'], [(40, 12), (45, 12)], interaction=True, times=[20000])
    # Units inspected rather than watched, with frequencies.
    visits, at = [], []
    for celsius, rows in {60: [(None, 200, 1), (200, 500, 3), (500, 1000, 9), (1000, None, 27)],
                          75: [(None, 200, 3), (200, 500, 11), (500, 1000, 14), (1000, None, 12)],
                          90: [(None, 200, 12), (200, 500, 17), (500, 1000, 9), (1000, None, 2)]}.items():
        for a, b, w in rows:
            visits.append(('left', b, None, w) if a is None else ('right', a, None, w) if b is None else ('interval', a, b, w))
            at.append((celsius,))
    add('inspections', 'loglogistic', visits, at, ['arrhenius'], [(35,)], percents=[1, 10, 50], times=[1000, 5000])
    add('inspections, largest extreme', 'largest-extreme', visits, at, ['linear'], [(35,)], times=[1000])
    # The families of values as they are.
    bonds, at = seeded(42, ['linear'], [(10,), (20,), (30,)], 1 / 6, [180, -2.4], 8, 165, logs=False, base='normal')
    add('bond strength', 'normal', bonds, at, ['linear'], [(5,)], percents=[1, 50], times=[150])
    add('bond strength, logistic', 'logistic', bonds, at, ['linear'], [(5,)], percents=[1, 50], times=[150])
    add('bond strength, smallest extreme', 'smallest-extreme', bonds, at, ['inverse'], [(5,)], times=[150])
    far = [(k, a + 10 ** 9, None, w) for k, a, _, w in bonds]
    add('a billion off', 'normal', far, at, ['linear'], [(5,)], times=[10 ** 9 + 150])
    # Two conditions, one of them without a failure of its own spread.
    add('two conditions', 'weibull', L.exact([310, 420, 505]) + L.right([600], 2) + L.exact([95]) + L.right([100], 1),
        [(40,)] * 4 + [(70,)] * 2, ['arrhenius'], [(25,)], times=[1000])
    for scale in (1e150, 1e-150):
        add(f'times near {scale:g}', 'weibull', [(k, float(mp.mpf(a) * mp.mpf(scale)), None, w) for k, a, _, w in capacitors],
            cells(CAPACITORS, 3000)[1], ['arrhenius'], [(55,)], times=[1e4 * scale])
    json.dump({'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
