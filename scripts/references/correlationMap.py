"""
Reference values for StatLab's Graph › Advanced › Correlogram
(crates/statlab-engine/src/correlation_map.rs).

Worked by mpmath at 40 digits from each double's own value:

- r of every pair over the rows where both have a value, Pearson's or, on the
  average ranks, Spearman's; its p-value from Student's t on N − 2 degrees of
  freedom by the incomplete beta function; Fisher's interval, with Bonett and
  Wright's standard error for Spearman's.
- Holm's adjusted p-values from their definition: the i-th smallest p-value's
  is the largest over j ≤ i of min(1, (m − j + 1)·p of the j-th).
- The critical |r|: the r whose own p-value is α, solved by root finding rather
  than from Student's t quantile.
- The clustered order: average linkage on 1 − r from its definition, a tie
  going to the lowest pair, the smaller number on the left.

The Learn article's painting line (content/learn/en/correlogram.md): six
variables on 30 runs made up for StatLab, seeded normal values given the
article's correlations and rounded as a shop would log them, whose every
correlation rounds to the article's.

Run: python3 scripts/references/correlationMap.py > src/analyses/references/correlation-map.json
"""

import json
import math
import random
import sys

from mpmath import mp, mpf

mp.dps = 40
CASES = []


def ranks(values):
    return [mpf(sum(v < x for v in values)) + mpf(sum(v == x for v in values) + 1) / 2 for x in values]


def p_of(r, n):
    return mp.betainc(mpf(n - 2) / 2, mpf(1) / 2, 0, 1 - r * r, regularized=True)


def pair(x, y, method, alpha):
    rows = [(a, b) for a, b in zip(x, y) if a is not None and b is not None]
    n = len(rows)
    nothing = {'N': n, 'r': None, 'lower': None, 'upper': None, 'p': None}
    if n < 2:
        return nothing
    x, y = zip(*rows)
    x, y = (ranks(x), ranks(y)) if method == 'spearman' else (list(map(mpf, x)), list(map(mpf, y)))
    mx, my = mp.fsum(x) / n, mp.fsum(y) / n
    sxx, syy = mp.fsum((v - mx) ** 2 for v in x), mp.fsum((v - my) ** 2 for v in y)
    if sxx == 0 or syy == 0:
        return nothing
    r = mp.fsum((a - mx) * (b - my) for a, b in zip(x, y)) / mp.sqrt(sxx * syy)
    lower = upper = p = None
    if n >= 3:
        p = p_of(r, n)
    if n >= 4:
        se = mp.sqrt((1 + r * r / 2 if method == 'spearman' else 1) / mpf(n - 3))
        z = mp.sqrt(2) * mp.erfinv(1 - mpf(alpha))
        lower, upper = mp.tanh(mp.atanh(r) - z * se), mp.tanh(mp.atanh(r) + z * se)
    return {'N': n, 'r': r, 'lower': lower, 'upper': upper, 'p': p}


def critical(n, alpha):
    if n == 3:
        return mp.cos(mp.pi * mpf(alpha) / 2)
    return mp.findroot(lambda r: mp.log(p_of(r, n) / alpha), (mpf('1e-6'), 1 - mpf('1e-12')), solver='anderson', tol=1e-30, maxsteps=500)


def clustered(k, d):
    clusters = {i: [i] for i in range(k)}
    while len(clusters) > 1:
        names = sorted(clusters)
        apart = {(a, b): mp.fsum(d[min(i, j), max(i, j)] for i in clusters[a] for j in clusters[b]) / (len(clusters[a]) * len(clusters[b]))
                 for a in names for b in names if a < b}
        nearest = min(apart.values())
        a, b = min(at for at, v in apart.items() if v <= nearest + mpf('1e-12') * max(d.values()))
        clusters[a] += clusters.pop(b)
    return clusters[0]


def correlogram(columns, method, alpha, order):
    k = len(columns)
    pairs = [{'first': i, 'second': j, **pair(columns[i], columns[j], method, alpha)} for i in range(k) for j in range(i + 1, k)]
    tested = sorted(p['p'] for p in pairs if p['p'] is not None)
    m = len(tested)
    for p in pairs:
        if p['p'] is None:
            p['holm'] = p['critical'] = None
        else:
            i = tested.index(p['p'])
            p['holm'] = max(min(mpf(1), (m - j) * tested[j]) for j in range(i + 1))
            p['critical'] = critical(p['N'], alpha)
    places = list(range(k))
    if order == 'cluster' and k > 2:
        places = clustered(k, {(p['first'], p['second']): mpf(1) if p['r'] is None else 1 - p['r'] for p in pairs})
    below = lambda key: sum(p[key] is not None and p[key] < alpha for p in pairs)
    result = {'order': places, 'pairs': pairs, 'tested': m, 'expected': m * mpf(alpha), 'significant': below('p'),
              'holmSignificant': below('holm'), 'fewest': min(p['N'] for p in pairs), 'most': max(p['N'] for p in pairs)}
    for p in pairs:
        p.update({key: float(v) for key, v in p.items() if isinstance(v, mpf)})
    result['expected'] = float(result['expected'])
    return result


def run(name, columns, method='pearson', level='0.95', order='given'):
    result = correlogram(columns, method, 1 - mpf(level), order)
    CASES.append({'name': name, 'input': {'columns': columns, 'method': method, 'level': float(level), 'order': order}, 'expected': result})
    return result


# Humidity (%), shop temperature (°C), viscosity (cP), thickness (µm), cure time (min), adhesion (MPa).
PAINTING = [
    (49.1, 21.7, 90.0, 43.7, 21.7, 6.7),
    (53.6, 23.0, 78.4, 36.4, 19.9, 5.18),
    (50.3, 24.3, 86.7, 41.5, 20.4, 6.47),
    (42.1, 25.0, 76.7, 35.7, 19.0, 6.59),
    (50.4, 22.1, 91.6, 41.2, 21.6, 5.81),
    (54.0, 21.5, 92.7, 44.7, 18.2, 6.41),
    (54.1, 23.6, 91.0, 43.7, 21.0, 6.56),
    (53.2, 22.2, 90.8, 42.8, 20.8, 7.26),
    (55.0, 21.7, 87.6, 42.2, 19.7, 5.29),
    (45.5, 23.5, 83.9, 38.7, 20.6, 6.15),
    (62.1, 22.2, 84.9, 43.2, 18.9, 5.34),
    (49.9, 20.0, 87.7, 41.5, 19.9, 6.51),
    (57.6, 27.7, 86.1, 38.8, 22.4, 6.16),
    (51.5, 21.8, 87.7, 40.1, 18.6, 6.89),
    (57.9, 21.9, 79.8, 40.0, 19.9, 6.07),
    (48.4, 27.6, 82.2, 40.6, 17.8, 6.7),
    (47.1, 18.9, 91.6, 40.0, 18.9, 6.35),
    (42.8, 23.1, 90.8, 41.7, 19.3, 7.05),
    (60.5, 22.6, 84.6, 39.9, 20.7, 5.9),
    (54.6, 23.3, 88.2, 41.6, 21.1, 5.74),
    (52.2, 24.1, 78.2, 38.3, 19.9, 5.32),
    (41.9, 18.7, 86.6, 39.8, 19.3, 7.6),
    (60.8, 25.3, 75.5, 34.2, 18.3, 4.43),
    (49.1, 26.4, 74.5, 34.9, 19.3, 5.77),
    (49.9, 27.1, 78.7, 37.5, 20.5, 6.21),
    (59.8, 21.0, 86.9, 40.6, 20.1, 6.03),
    (46.2, 18.6, 92.2, 41.0, 20.6, 7.01),
    (64.3, 23.9, 76.8, 38.4, 20.8, 4.89),
    (51.8, 22.4, 82.9, 38.1, 21.0, 6.22),
    (44.4, 24.7, 84.5, 39.3, 19.8, 7.39),
]
NAMES = ['Humidity', 'Shop temp.', 'Viscosity', 'Thickness', 'Cure time', 'Adhesion']
PRINTED = [['0.11'], ['-0.20', '-0.58'], ['0.05', '-0.45', '0.84'], ['0.15', '0.03', '0.21', '0.15'],
           ['-0.70', '-0.25', '0.53', '0.38', '0.00']]
painting = [list(column) for column in zip(*PAINTING)]
article = run('The painting line', painting)
found = {(p['first'], p['second']): p for p in article['pairs']}
for i, line in enumerate(PRINTED, 1):
    for j, printed in enumerate(line):
        assert f"{found[j, i]['r']:.2f}" == printed, (NAMES[j], NAMES[i], found[j, i]['r'])
assert (article['tested'], article['expected'], article['significant'], article['holmSignificant']) == (15, 0.75, 6, 4), article
assert all(f"{p['critical']:.3f}" == '0.361' for p in article['pairs'])
assert [f"{found[pair]['p']:.3f}" for pair in ((3, 5), (1, 3))] == ['0.037', '0.012'], (found[3, 5]['p'], found[1, 3]['p'])
assert [f"{found[pair]['holm']:.2f}" for pair in ((3, 5), (1, 3), (2, 5))] == ['0.37', '0.14', '0.03'], [found[p]['holm'] for p in ((3, 5), (1, 3), (2, 5))]
run('The painting line clustered', painting, order='cluster')
run('The painting line by ranks at 99%', painting, 'spearman', '0.99', 'cluster')

rng = random.Random(20261227)
shared = [rng.gauss(0, 1) for _ in range(40)]
gappy = [[round(rng.gauss(0, 1) + (k % 3) * s, 3) if rng.random() > 0.15 else None for s in shared] for k in range(7)]
run('Missing values', gappy, order='cluster')
run('Missing values by ranks', [[None if v is None else round(v) for v in column] for column in gappy], 'spearman', '0.9')
run('A column with no spread, one of three values and one of none',
    [[float(k) for k in range(8)], [5.0] * 8, [1.0, 4.0, 2.0] + [None] * 5, [None] * 8, [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0]], order='cluster')
run('Two columns', [[1.0, 2.0, 4.0, 3.0, 5.5], [2.0, 1.0, 5.0, 4.0, 4.5]], order='cluster')
run('Values near 1e160 and a billion off', [[v * 1e160 for v in shared], [1e9 + round(v + rng.gauss(0, 1), 5) for v in shared],
                                          [(v - rng.gauss(0, 0.1)) * 1e-165 for v in shared]], order='cluster')
run('Fifteen columns of pure noise', [[round(rng.gauss(0, 1), 4) for _ in range(25)] for _ in range(15)], order='cluster')

json.dump({'names': NAMES, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
