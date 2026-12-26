"""
Reference values for StatLab's Graph › Advanced plots › Binned scatterplot
(crates/statlab-engine/src/binned_scatter.rs).

Each point falls in one bin, worked out here in exact fractions, each double
read as the number it is:

- Rectangles: bin k of an axis holds start + k·width up to, not including,
  start + (k + 1)·width, a value within a billionth of a width of an edge
  counting as on it (so 0.3 lies on an edge at 3 × 0.1). By the number of
  bins, they run from the smallest to the largest value, which the last bin
  holds.
- Hexagons with their points up: rows of centres a height apart, every
  second row half a width along; each point goes to the nearest centre, by
  (Δx/width)² + ¾(Δy/height)², which is a regular hexagon's when the height
  is √3/2 of the width as drawn; a point equally near two (within a
  billionth) goes to the upper one, and to the one on the right. By the
  number of bins, the largest values stay in the last ones.
- The automatic widths: Scott's (1992) rule for two variables,
  3.5·s·n^(−1/4), rounded down to 1, 2, 2.5 or 5 times a power of 10, and up
  again while an axis would have more than 100 bins; the edges (or centres)
  at whole multiples of the width.

Then the bins by their counts, how few of the fullest hold half the points,
the mean of Y in each X bin with its standard error s/√n, and Pearson's r,
its p-value and the least-squares line of the points themselves, by mpmath at
50 digits.

Run: python3 scripts/references/binnedScatterplot.py > src/analyses/references/binned-scatterplot.json
"""

import json
import math
import random
import sys
from fractions import Fraction as F

from mpmath import mp, mpf, betainc, sqrt

mp.dps = 50
CASES = []
NEAR = F(1, 10 ** 9)
MOST = 100


def snap(q):
    r = math.floor(q + F(1, 2))
    return r if abs(q - r) <= NEAR else math.floor(q)


def M(v):
    return mpf(v.numerator) / v.denominator if isinstance(v, F) else mpf(v)


def round_width(target, low, high):
    """The largest 1, 2, 2.5 or 5 times 10ᵉ at most the target, up again while bins are too many."""
    e = int(mp.floor(mp.log10(target)))
    steps = [(c, k) for k in range(e - 1, e + 40) for c in (10, 20, 25, 50)]
    width = lambda s: F(s[0]) * F(10) ** (s[1] - 1)
    at = max(i for i, s in enumerate(steps) if M(width(s)) <= target)
    while True:
        w = width(steps[at])
        first = snap(low / w)
        if snap(high / w) - first + 1 <= MOST:
            return w, first
        at += 1


def case(name, x, y, shape='rectangles', rule='auto', xn=None, yn=None, xw=None, yw=None, xs=None, ys=None, means=False, given=None):
    rows = [(F(a), F(b)) for a, b in zip(x, y) if a is not None and b is not None]
    missing = sum(1 for a, b in zip(x, y) if (a is None) != (b is None))
    px, py = [r[0] for r in rows], [r[1] for r in rows]
    n = len(rows)
    mean = [sum(p) / n for p in (px, py)]
    ss = [sum((v - m) ** 2 for v in p) for p, m in zip((px, py), mean)]
    hexagons = shape == 'hexagons'
    axes = []
    for p, count, width, start, s in ((px, xn, xw, xs, ss[0]), (py, yn, yw, ys, ss[1])):
        low, high = min(p), max(p)
        if rule == 'auto':
            target = mpf(7) / 2 * sqrt(M(s) / (n - 1)) * mpf(n) ** (-mpf(1) / 4)
            w, first = round_width(target, low, high)
            origin = w * first
            bins = snap((high - origin) / w) + 1
        elif rule == 'count':
            w = (high - low) / count
            origin, bins = low, count
            if hexagons:
                origin += w / 2
        else:
            w = F(width)
            start = F(start) if start is not None else F(0)
            origin = start + w * snap((low - start) / w)
            bins = snap((high - origin) / w) + 1
        axes.append((origin, w, bins))
    (x0, wx, bx), (y0, wy, by) = axes
    counts = {}
    column = {}
    left = x0 - wx / 2 if hexagons else x0
    for a, b in rows:
        if hexagons:
            u, v = (a - x0) / wx, (b - y0) / wy
            best = None
            for j in (math.floor(v), math.floor(v) + 1):
                if rule == 'count':
                    j = min(max(j, 0), by - 1)
                off = F(j % 2, 2)
                i = snap(u - off + F(1, 2))
                if rule == 'count':
                    i = min(i, bx - 1)
                d = (u - off - i) ** 2 + F(3, 4) * (v - j) ** 2
                if best is None or d <= best[0] + NEAR:
                    best = (d, j, i)
            key = best[1:]
        else:
            i, j = snap((a - x0) / wx), snap((b - y0) / wy)
            if rule == 'count':
                i, j = min(i, bx - 1), min(j, by - 1)
            key = (j, i)
        counts[key] = counts.get(key, 0) + 1
        c = max(snap((a - left) / wx), 0)
        if rule == 'count':
            c = min(c, bx - 1)
        column.setdefault(c, []).append(b)
    cells = []
    for (j, i), count in sorted(counts.items()):
        shift = F(j % 2, 2) if hexagons else F(1, 2)
        cells.append({'i': i, 'j': j, 'x': float(x0 + (i + shift) * wx),
                      'y': float(y0 + (j if hexagons else j + F(1, 2)) * wy), 'count': count})
    order = sorted(counts.values(), reverse=True)
    half, total = 0, 0
    while 2 * total < n:
        total += order[half]
        half += 1
    sxy = sum((a - mean[0]) * (b - mean[1]) for a, b in rows)
    r = M(sxy) / sqrt(M(ss[0]) * M(ss[1])) if ss[0] and ss[1] else None
    slope = sxy / ss[0]
    sse = ss[1] - slope * sxy
    p = None
    if n > 2:
        p = float(betainc(mpf(n - 2) / 2, mpf(1) / 2, 0, M(sse / ss[1]), regularized=True)) if sse else 0.0
    cols = []
    if means:
        for c in sorted(column):
            v = column[c]
            m = sum(v) / len(v)
            sd = sqrt(M(sum((b - m) ** 2 for b in v)) / (len(v) - 1)) if len(v) > 1 else None
            cols.append({'from': float(left + c * wx), 'to': float(left + (c + 1) * wx), 'N': len(v), 'mean': float(m),
                         'se': None if sd is None else float(sd / sqrt(len(v)))})
    expected = {
        'N': n, 'missing': missing, 'xStart': float(x0), 'yStart': float(y0), 'xWidth': float(wx), 'yWidth': float(wy),
        'xBins': bx, 'yBins': by, 'cells': cells, 'fullest': order[0], 'half': half, 'singles': order.count(1),
        'columns': cols, 'r': None if r is None else float(r), 'p': p, 'slope': float(slope),
        'intercept': float(mean[1] - slope * mean[0]), 's': float(sqrt(M(sse) / (n - 2))) if n > 2 else None,
    }
    entry = {
        'name': name,
        'settings': {'shape': shape, 'rule': rule, 'xBins': xn, 'yBins': yn, 'xWidth': xw, 'yWidth': yw, 'xStart': xs, 'yStart': ys, 'means': means},
        'expected': expected,
    }
    if given:
        entry['dataset'] = given
    else:
        entry.update({'x': x, 'y': y})
    CASES.append(entry)
    assert sum(c['count'] for c in cells) == n
    return expected


rng = random.Random(20261225)
temp = [round(rng.gauss(31, 1.5) if rng.random() < 0.86 else rng.uniform(22, 28), 1) for _ in range(400)]
bore = [round(0.9 * (t - 31) + 0.9 + rng.gauss(0, 1.9), 1) for t in temp]
DATA = {'bores': {'x': temp, 'y': bore}}
B = (temp, bore)
by_width = case('Bores, 3 °C by 4 µm', *B, rule='width', xw=3, yw=4, xs=22, ys=-12, means=True, given='bores')
assert by_width['xStart'] == 22 and by_width['yStart'] == -16 and by_width['xBins'] == 5, by_width
auto = case('Bores, automatic', *B, means=True, given='bores')
case('Bores, automatic hexagons', *B, shape='hexagons', means=True, given='bores')
case('Bores, 10 by 8', *B, rule='count', xn=10, yn=8, means=True, given='bores')
case('Bores, 12 by 9 hexagons', *B, shape='hexagons', rule='count', xn=12, yn=9, means=True, given='bores')
case('Bores, hexagons by width', *B, shape='hexagons', rule='width', xw=1.5, yw=1.25, xs=0.5, given='bores')

# Values on the edges, 0.1 apart, which doubles miss by a unit in the last place.
tenths = [i / 10 for i in range(-12, 13)]
grid = [(a, b) for a in tenths for b in tenths[::3]]
case('Tenths on the edges', [g[0] for g in grid], [g[1] for g in grid], rule='width', xw=0.1, yw=0.3, xs=-1.2, ys=0, means=True)
case('Tenths, automatic', [g[0] for g in grid], [g[1] for g in grid])
case('Tenths, hexagons with ties', [g[0] for g in grid], [g[1] for g in grid], shape='hexagons', rule='width', xw=0.2, yw=0.2, xs=0, ys=0)
gappy = [None if i % 9 == 0 else v for i, v in enumerate(temp[:60])]
gappy_y = [None if i % 7 == 0 else v for i, v in enumerate(bore[:60])]
case('Missing values', gappy, gappy_y, rule='count', xn=5, yn=5, means=True)
case('A billion off', [1e9 + v for v in temp[:80]], [v - 1e9 for v in bore[:80]], means=True)
case('Near 1e±140', [v * 1e140 for v in temp[:80]], [v * 1e-140 for v in bore[:80]], means=True)
case('Near 1e±140, hexagons', [v * 1e140 for v in temp[:80]], [v * 1e-140 for v in bore[:80]], shape='hexagons')
case('A far point', temp[:200] + [1e6], bore[:200] + [3.0])
case('Two points', [1, 2], [5, 3])
case('On a line', [1, 2, 3, 4], [2, 4, 6, 8], rule='count', xn=2, yn=2, means=True)

json.dump({'datasets': DATA, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
