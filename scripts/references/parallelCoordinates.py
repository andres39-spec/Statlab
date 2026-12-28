"""
Reference values for StatLab's Graph › Advanced plots › Parallel coordinates
plot (crates/statlab-engine/src/parallel_plot.rs).

Each column is an axis; each row a line across them. Worked out here from
the definitions with mpmath at 50 digits, each double read as the number it
is and each result rounded once:

- Each axis: its values' count, smallest, largest, mean and standard
  deviation (n − 1), and the data's values at the bottom and the top of the
  axis as drawn, for the three scales: each axis from its smallest to its
  largest value ("range"); z-scores, every axis over the same span, from the
  smallest z of any axis to the largest ("z"); or the data's own units, one
  scale for all ("common"). A flipped axis has them the other way round. An
  axis whose values are all alike draws them in the middle ("range") and
  takes z = 0.
- Each row's place on each axis, from 0 (bottom) to 1 (top), none where the
  value is missing.
- Each neighbouring pair of axes: Pearson's r over the rows with both, its
  sign as the lines show it (one axis flipped turns it round) and the
  two-sided p-value of Student's t = r√((n − 2)/(1 − r²)).
- With groups: the group drawn on top against all the other rows, on each
  axis: each side's count, smallest and largest, whether the two ranges stay
  apart, and the share of pairs (one row of each side) where the group's
  value is the larger, a tie counting a half, by comparing every pair; the
  chance that two sides of those sizes stay apart by luck alone, when the
  axis has nothing to do with the groups, 2/C(n, k) (no ties), and its sum
  over the axes, at most 1.

The Learn article's resin batches (content/learn/en/parallel-coordinates-plot.md)
are among the cases, and the numbers it prints are checked.

Run: python3 scripts/references/parallelCoordinates.py > src/analyses/references/parallel-coordinates.json
"""

import json
import math
import random
import sys

from mpmath import mp, mpf, betainc, sqrt

mp.dps = 50
CASES = []


def out(v):
    return None if v is None else float(v)


def mean(values):
    return sum(map(mpf, values)) / len(values)


def sd(values):
    if len(values) < 2:
        return None
    m = mean(values)
    return sqrt(sum((mpf(v) - m) ** 2 for v in values) / (len(values) - 1))


def correlation(x, y):
    """r and its p-value, or None without spread."""
    n = len(x)
    if n < 2:
        return None, None
    mx, my = mean(x), mean(y)
    sxx = sum((mpf(v) - mx) ** 2 for v in x)
    syy = sum((mpf(v) - my) ** 2 for v in y)
    if sxx == 0 or syy == 0:
        return None, None
    sxy = sum((mpf(a) - mx) * (mpf(b) - my) for a, b in zip(x, y))
    r = sxy / sqrt(sxx * syy)
    if n < 3:
        return r, None
    rest = 1 - r * r
    if rest < mpf(10) ** -40:
        return r, mpf(0)
    return r, betainc(mpf(n - 2) / 2, mpf(1) / 2, 0, rest, regularized=True)


def case(name, columns, scale='range', flipped=None, groups=None, count=0, top=None):
    flipped = flipped or [False] * len(columns)
    rows = [i for i in range(len(columns[0])) if any(c[i] is not None for c in columns)]
    ungrouped = 0
    if groups is not None:
        ungrouped = sum(1 for i in rows if groups[i] is None)
        rows = [i for i in rows if groups[i] is not None]
    values = [[c[i] for i in rows] for c in columns]
    have = [[v for v in c if v is not None] for c in values]
    means = [mean(h) for h in have]
    sds = [sd(h) for h in have]

    def z(k, v):
        return mpf(0) if not sds[k] else (mpf(v) - means[k]) / sds[k]

    if scale == 'z':
        every = [z(k, v) for k, h in enumerate(have) for v in h]
        low, high = min(every), max(every)
        place = lambda k, v: mpf(1) / 2 if low == high else (z(k, v) - low) / (high - low)
        ends = [(means[k] + low * (sds[k] or 0), means[k] + high * (sds[k] or 0)) for k in range(len(have))]
    elif scale == 'common':
        low = min(min(h) for h in have)
        high = max(max(h) for h in have)
        place = lambda k, v: mpf(1) / 2 if low == high else (mpf(v) - low) / (mpf(high) - low)
        ends = [(low, high)] * len(have)
    else:
        place = lambda k, v: (mpf(1) / 2 if min(have[k]) == max(have[k])
                              else (mpf(v) - min(have[k])) / (mpf(max(have[k])) - min(have[k])))
        ends = [(min(h), max(h)) for h in have]
    axes = []
    for k, h in enumerate(have):
        bottom, top_end = ends[k] if not flipped[k] else ends[k][::-1]
        axes.append({
            'N': len(h), 'missing': len(rows) - len(h), 'min': out(min(h)), 'max': out(max(h)), 'mean': out(means[k]),
            'sd': out(sds[k]), 'bottom': out(bottom), 'top': out(top_end),
        })
    pairs = []
    for k in range(len(have) - 1):
        both = [(a, b) for a, b in zip(values[k], values[k + 1]) if a is not None and b is not None]
        r, p = correlation([a for a, _ in both], [b for _, b in both])
        shown = None if r is None else (-r if flipped[k] != flipped[k + 1] else r)
        pairs.append({'N': len(both), 'r': out(r), 'shown': out(shown), 'p': out(p)})
    lines = []
    for j, i in enumerate(rows):
        at = []
        for k in range(len(columns)):
            v = values[k][j]
            a = None if v is None else place(k, v)
            at.append(None if a is None else out(1 - a if flipped[k] else a))
        lines.append({'row': i + 1, 'group': 0 if groups is None else groups[i], 'at': at})
    comparison = None
    if groups is not None and count > 1:
        compared, luck = [], mpf(0)
        for k in range(len(columns)):
            mine = [values[k][j] for j, i in enumerate(rows) if groups[i] == top and values[k][j] is not None]
            rest = [values[k][j] for j, i in enumerate(rows) if groups[i] != top and values[k][j] is not None]
            share = apart = chance = None
            if mine and rest:
                wins = sum(1 if a > b else 0.5 if a == b else 0 for a in mine for b in rest)
                share = mpf(wins) / (len(mine) * len(rest))
                apart = min(mine) > max(rest) or max(mine) < min(rest)
                chance = min(mpf(1), mpf(2) / math.comb(len(mine) + len(rest), len(mine)))
                luck += chance
            compared.append({
                'topN': len(mine), 'restN': len(rest), 'topMin': min(mine, default=None), 'topMax': max(mine, default=None),
                'restMin': min(rest, default=None), 'restMax': max(rest, default=None), 'share': out(share),
                'apart': bool(apart), 'chance': out(chance),
            })
        comparison = {'group': top, 'axes': compared, 'luck': out(min(mpf(1), luck))}
    expected = {
        'rows': len(rows), 'complete': sum(1 for l in lines if None not in l['at']),
        'partial': sum(1 for l in lines if None in l['at']), 'ungrouped': ungrouped,
        'groupRows': [sum(1 for i in rows if groups[i] == g) for g in range(count)] if groups is not None else [len(rows)],
        'axes': axes, 'pairs': pairs, 'lines': lines, 'comparison': comparison,
    }
    CASES.append({
        'name': name,
        'input': {
            'axes': [{'values': c, 'flipped': f} for c, f in zip(columns, flipped)],
            'scale': scale, 'groups': groups, 'groupCount': count, 'top': top,
        },
        'expected': expected,
    })
    return expected


temp = [78, 82, 80, 85, 79, 86, 81, 84]
ph = [6.8, 6.6, 6.9, 6.1, 6.7, 6.0, 6.5, 6.2]
mix = [42, 38, 45, 40, 36, 44, 39, 41]
catalyst = [1.2, 1.1, 1.3, 1.2, 1.0, 1.1, 1.3, 1.2]
viscosity = [1450, 1510, 1430, 1820, 1480, 1880, 1530, 1760]
result = [1, 1, 1, 0, 1, 0, 1, 0]
resin = [temp, ph, mix, catalyst, viscosity]

article = case('The resin batches', resin, groups=result, count=2, top=0)
assert [round(a, 2) for a in article['lines'][3]['at']] == [0.88, 0.11, 0.44, 0.67, 0.87]
assert round(article['pairs'][0]['r'], 2) == -0.94, article['pairs'][0]
apart = [c['apart'] for c in article['comparison']['axes']]
assert apart == [True, True, False, False, True], apart
assert article['comparison']['axes'][0]['topMin'] == 84 and article['comparison']['axes'][0]['restMax'] == 82
assert article['comparison']['axes'][1]['topMax'] == 6.2 and article['comparison']['axes'][1]['restMin'] == 6.5
case('The resin batches, pH flipped, z-scores', resin, scale='z', flipped=[False, True, False, False, False],
     groups=result, count=2, top=1)
case('The resin batches without groups, on one scale', resin, scale='common', flipped=[False, False, True, True, False])

rng = random.Random(20261225)
gappy = [[None if rng.random() < 0.15 else round(rng.gauss(m, s), 2) for _ in range(30)] for m, s in ((10, 1), (-3, 0.2), (400, 25), (0, 5))]
for c in gappy:
    c[7] = None
shifts = [rng.randrange(3) for _ in range(30)]
shifts[4] = None
for scale in ('range', 'z', 'common'):
    case(f'Missing values and three groups, {scale}', gappy, scale=scale, flipped=[True, False, False, True],
         groups=shifts, count=3, top=2)
case('A constant axis', [[1, 2, 3, 4], [5, 5, 5, 5], [4, 3, 2, 2]], scale='z')
case('A constant axis by its range, two rows', [[1, 2], [5, 5]], scale='range')
case('An axis with one value', [[1.5, None, 3], [None, 5, None], [4, 3, 2]], scale='z')
case('Every value alike on one scale', [[2, 2], [2, 2]], scale='common')
case('Exactly opposite axes', [[1, 2, 3, 5], [10, 8, 6, 2]], flipped=[False, True])
case('A billion off', [[1e9 + v for v in temp], [1e9 + v for v in ph]], scale='z', groups=result, count=2, top=0)
case('Near 1e±140', [[1e140 * v for v in temp], [1e-140 * v for v in ph]], scale='range', groups=result, count=2, top=0)
case('Near 1e±140, z-scores', [[1e140 * v for v in temp], [1e-140 * v for v in ph]], scale='z')
case('A group with no value on an axis', [[1, 2, 3, 4], [None, None, 5, 6]], groups=[0, 0, 1, 1], count=2, top=0)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
