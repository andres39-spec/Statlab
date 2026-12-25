"""
Reference values for StatLab's Graph › Advanced plots › Wafer plot
(crates/statlab-engine/src/wafer.rs).

Sites at (x, y) mm from the wafer's centre, each double read as the number it
is; worked out in exact fractions and with mpmath at 50 digits:

- The diameter: the smallest of 100, 125, 150, 200 and 300 mm that holds
  every site, or the one given. Sites past the edge exclusion are kept out of
  every number below.
- One map a wafer, or one for them all; a site is a place (x, y), and its
  value the mean of the readings there.
- Each map of values: the mean, s, smallest and largest over its sites; the
  non-uniformity (max − min)/(2·|mean|) and s/|mean|, in percent, when the
  values keep one sign; and the rings, of equal width from the centre to the
  edge, a site on a border (within a billionth of the ring's width) in the
  outer one.
- The pattern: the least-squares surface b₀ + b₁(x/R) + b₂(y/R) + b₃(r/R)²,
  from the normal equations in fractions: the tilt, 2√(b₁² + b₂²) from edge to
  edge, toward atan2(b₂, b₁), tested by the F test of b₁ and b₂ together; and
  the centre-to-edge change b₃ by its own F test (left out when (r/R)² spans
  less than a tenth over the sites); each by what the error sum of squares
  grows by without it.
- Each map of pass and fail: the yield, whole, by ring and by quadrant (a
  site on an axis in the quadrant that follows it counterclockwise, none for
  the centre), and the lowest ring and quadrant against the rest by Fisher's
  exact test, its two-sided p (every table as likely as this one or less)
  times the number of rings or quadrants compared, at most 1.
- The smooth shading: Shepard's inverse distance, power 2, in mm, at the
  nodes of a square mesh over the wafer that lie on it.

The Learn article's 13 sites (content/learn/en/wafer-plot.md) are among the
cases, and the numbers it prints are checked.

Run: python3 scripts/references/waferPlot.py > src/analyses/references/wafer-plot.json
"""

import json
import math
import random
import sys
from fractions import Fraction as F

from mpmath import mp, mpf, atan2, betainc, sqrt, pi

mp.dps = 50
CASES = []
NEAR = F(1, 10 ** 9)
MESH = 41
MESH_MANY = 25


def M(v):
    return mpf(v.numerator) / v.denominator if isinstance(v, F) else mpf(v)


def out(v):
    return None if v is None else float(M(v))


def solve(columns, y):
    """Least squares by the normal equations in fractions, leaving out a column that the ones
    before it give; the coefficients (None if left out) and the error sum of squares."""
    kept, basis = [], []
    for k, c in enumerate(columns):
        rest = list(c)
        for b in basis:
            f = sum(p * q for p, q in zip(rest, b)) / sum(q * q for q in b)
            rest = [p - f * q for p, q in zip(rest, b)]
        if any(rest):
            basis.append(rest)
            kept.append(k)
    a = [[sum(p * q for p, q in zip(columns[i], columns[j])) for j in kept] + [sum(p * q for p, q in zip(columns[i], y))] for i in kept]
    size = len(kept)
    for i in range(size):
        a[i] = [v / a[i][i] for v in a[i]]
        for k in range(size):
            if k != i:
                a[k] = [p - a[k][i] * q for p, q in zip(a[k], a[i])]
    beta = [None] * len(columns)
    for i, k in enumerate(kept):
        beta[k] = a[i][-1]
    fit = [sum(beta[k] * columns[k][r] for k in kept) for r in range(len(y))]
    return beta, sum((p - q) ** 2 for p, q in zip(y, fit)), size


def f_tail(ss, d1, sse, d2):
    if d2 < 1:
        return None, None
    if sse == 0:
        return None, 0.0
    f = (ss / d1) / (sse / d2)
    return out(f), float(betainc(mpf(d2) / 2, mpf(d1) / 2, 0, mpf(d2) / (d2 + d1 * M(f)), regularized=True))


def fisher(x1, n1, x2, n2):
    k = x1 + x2
    ways = lambda a: math.comb(n1, a) * math.comb(n2, k - a)
    seen = ways(x1)
    return F(sum(ways(a) for a in range(max(0, k - n2), min(k, n1) + 1) if ways(a) <= seen), math.comb(n1 + n2, k))


def quadrant(x, y):
    if x > 0 and y >= 0:
        return 0
    if x <= 0 and y > 0:
        return 1
    if x < 0 and y <= 0:
        return 2
    if x >= 0 and y < 0:
        return 3
    return None


def parts(groups):
    """The yields of the parts, and the lowest one against the rest."""
    table = [{'N': n, 'passes': p, 'yield': out(F(100 * p, n)) if n else None} for n, p in groups]
    held = [i for i, (n, _) in enumerate(groups) if n]
    lowest, p = None, None
    if len(held) > 1:
        lowest = min(held, key=lambda i: (F(groups[i][1], groups[i][0]), i))
        n, x = groups[lowest]
        rest_n, rest_x = sum(g[0] for g in groups) - n, sum(g[1] for g in groups) - x
        p = float(M(min(F(1), len(held) * fisher(x, n, rest_x, rest_n))))
    return table, lowest, p


def case(name, x, y, values=None, codes=None, passes=None, wafers=None, wafer_count=0, layout='stack', diameter=None,
         exclusion=0, rings=3, smooth=False):
    measured = values if values is not None else codes
    rows, missing = [], 0
    for i in range(len(x)):
        cells = [x[i], y[i], measured[i]] + ([wafers[i]] if wafers is not None else [])
        if all(c is None for c in cells):
            continue
        if any(c is None for c in cells):
            missing += 1
            continue
        rows.append((F(x[i]), F(y[i]), measured[i], wafers[i] if wafers is not None else 0))
    far = max(sqrt(M(r[0] ** 2 + r[1] ** 2)) for r in rows)
    if diameter is None:
        diameter = min(d for d in (100, 125, 150, 200, 300) if 2 * far <= d * (1 + mpf(10) ** -9))
    R = F(diameter) / 2
    keep = M(R - F(exclusion)) + M(R) * mpf(10) ** -9
    maps = []
    many = layout == 'each' and wafers is not None
    for w in (range(wafer_count) if many else [None]):
        mine = [r for r in rows if w is None or r[3] == w]
        if not mine:
            continue
        sites = {}
        for sx, sy, v, _ in mine:
            sites.setdefault((sx, sy), []).append(v)
        listed, used = [], []
        for (sx, sy), found in sites.items():
            r = sqrt(M(sx * sx + sy * sy))
            excluded = bool(r > keep)
            place = r / M(R) * rings
            nearest = mp.nint(place)
            ring = int(nearest if abs(place - nearest) <= mpf(10) ** -9 else mp.floor(place))
            ring = min(ring, rings - 1)
            entry = {'x': float(sx), 'y': float(sy), 'N': len(found), 'excluded': excluded}
            if values is not None:
                value = sum(map(F, found)) / len(found)
                entry.update({'value': out(value), 'passes': None, 'code': None})
            else:
                good = sum(1 for c in found if passes[c])
                value = F(100 * good, len(found))
                entry.update({'value': out(value), 'passes': good, 'code': found[0] if len(set(found)) == 1 else None})
            listed.append(entry)
            if not excluded:
                used.append((sx, sy, value, ring, found))
        item = {'wafer': w, 'N': len(used), 'excluded': len(listed) - len(used), 'sites': listed, 'values': None, 'yields': None}
        if values is not None:
            v = [u[2] for u in used]
            n = len(v)
            mean = sum(v) / n
            ss = sum((a - mean) ** 2 for a in v)
            sd = sqrt(M(ss) / (n - 1)) if n > 1 else None
            low, high = min(v), max(v)
            signed = low > 0 or high < 0
            profile = []
            for k in range(rings):
                own = [u[2] for u in used if u[3] == k]
                profile.append({'N': len(own), 'mean': out(sum(own) / len(own)) if own else None,
                                'min': out(min(own)) if own else None, 'max': out(max(own)) if own else None})
            columns = [[F(1)] * n, [u[0] / R for u in used], [u[1] / R for u in used], [(u[0] ** 2 + u[1] ** 2) / R ** 2 for u in used]]
            if max(columns[3]) - min(columns[3]) < F(1, 10):
                columns[3] = columns[0]
            tilt = bowl = None
            if ss:
                beta, sse, rank = solve(columns, v)
                df = n - rank
                if beta[1] is not None and beta[2] is not None:
                    f, p = f_tail(solve([columns[0], columns[3]], v)[1] - sse, 2, sse, df)
                    tilt = {'x': out(beta[1]), 'y': out(beta[2]), 'size': float(2 * sqrt(M(beta[1] ** 2 + beta[2] ** 2))),
                            'direction': float(atan2(M(beta[2]), M(beta[1])) * 180 / pi), 'F': f, 'p': p, 'DF': df}
                if beta[3] is not None:
                    f, p = f_tail(solve(columns[:3], v)[1] - sse, 1, sse, df)
                    bowl = {'size': out(beta[3]), 'F': f, 'p': p, 'DF': df}
            item['values'] = {
                'mean': out(mean), 'sd': out(sd), 'min': out(low), 'max': out(high),
                'byRange': out(100 * (high - low) / (2 * abs(mean))) if signed else None,
                'bySigma': float(100 * sd / abs(M(mean))) if signed and sd is not None else None,
                'rings': profile, 'tilt': tilt, 'bowl': bowl,
            }
        else:
            found = [(u[3], quadrant(u[0], u[1]), c) for u in used for c in u[4]]
            total, good = len(found), sum(1 for f in found if passes[f[2]])
            by = lambda at, count: [(sum(1 for f in found if f[at] == k), sum(1 for f in found if f[at] == k and passes[f[2]])) for k in range(count)]
            ring_table, low_ring, ring_p = parts(by(0, rings))
            quad_table, low_quad, quad_p = parts(by(1, 4))
            item['yields'] = {
                'N': total, 'passes': good, 'yield': out(F(100 * good, total)),
                'codes': [sum(1 for f in found if f[2] == c) for c in range(len(passes))],
                'rings': ring_table, 'lowestRing': low_ring, 'ringP': ring_p,
                'quadrants': quad_table, 'lowestQuadrant': low_quad, 'quadrantP': quad_p,
            }
        shading = None
        if smooth:
            m = MESH_MANY if many and wafer_count > 1 else MESH
            shading = []
            for b in range(m):
                line = []
                for a in range(m):
                    px, py = (F(2 * a, m - 1) - 1) * R, (F(2 * b, m - 1) - 1) * R
                    if px * px + py * py > R * R:
                        line.append(None)
                        continue
                    on = [u[2] for u in used if (u[0], u[1]) == (px, py)]
                    if on:
                        line.append(out(on[0]))
                        continue
                    w8 = [1 / ((u[0] - px) ** 2 + (u[1] - py) ** 2) for u in used]
                    line.append(out(sum(w * u[2] for w, u in zip(w8, used)) / sum(w8)))
                shading.append(line)
        item['shading'] = shading
        maps.append(item)
    every = [s['value'] for item in maps for s in item['sites'] if not s['excluded']]
    expected = {'rows': len(rows), 'missing': missing, 'diameter': float(diameter), 'farthest': float(far),
                'low': min(every), 'high': max(every), 'maps': maps}
    CASES.append({'name': name, 'input': {
        'x': x, 'y': y, 'values': values, 'codes': codes, 'passes': passes or [], 'wafers': wafers, 'waferCount': wafer_count,
        'layout': layout, 'diameter': None if diameter in (100, 125, 150, 200, 300) and name != 'A given diameter' else diameter,
        'exclusion': exclusion, 'rings': rings, 'smooth': smooth,
    }, 'expected': expected})
    return expected


X = [0, 0, 45, 0, -45, 0, 64, 90, 64, 0, -64, -90, -64]
Y = [0, 45, 0, -45, 0, 90, 64, 0, -64, -90, -64, 0, 64]
OXIDE = [101.1, 100.6, 101.3, 100.7, 100.0, 98.9, 99.5, 99.8, 99.4, 99.0, 98.3, 98.2, 98.3]

film = case('The oxide film', X, Y, OXIDE, smooth=True)
v = film['maps'][0]['values']
assert film['diameter'] == 200
assert [round(v[k], 2) for k in ('mean', 'sd', 'byRange', 'bySigma')] == [99.62, 1.07, 1.56, 1.08], v
assert [round(r['mean'], 2) for r in v['rings']] == [101.1, 100.65, 98.92] or [round(r['mean'], 3) for r in v['rings']] == [101.1, 100.65, 98.925], v['rings']
case('The oxide film, edge exclusion and five rings', X, Y, OXIDE, exclusion=9.9, rings=5)

rng = random.Random(20261225)
wx, wy, wv, ww = [], [], [], []
for w in range(3):
    for a, b, t in zip(X, Y, OXIDE):
        wx.append(a); wy.append(b); ww.append(w)
        wv.append(round(t + rng.gauss(0.3 * w, 0.25), 1))
wv[7] = None
wx += [0, 0]; wy += [0, 0]; wv += [100.5, 100.9]; ww += [1, None]
case('Three wafers, a map each', wx, wy, wv, wafers=ww, wafer_count=3, layout='each')
case('Three wafers, stacked', wx, wy, wv, wafers=ww, wafer_count=3)
case('Three wafers, stacked and smooth, 2 rings', wx, wy, wv, wafers=ww, wafer_count=3, rings=2, smooth=True)

dx, dy, dc, dw = [], [], [], []
for w in range(2):
    for a in range(-6, 7):
        for b in range(-6, 7):
            px, py = a * 15.0, b * 15.0 + 2.5
            r = math.hypot(px, py)
            if r > 97:
                continue
            dx.append(px); dy.append(py); dw.append(w)
            edge = 0.35 if r > 80 and px < 0 else 0.06
            u = rng.random()
            dc.append(0 if u > edge else 1 if u > edge / 3 else 2)
case('Dies, two wafers, a map each', dx, dy, codes=dc, passes=[True, False, False], wafers=dw, wafer_count=2, layout='each')
case('Dies, stacked and smooth', dx, dy, codes=dc, passes=[True, False, False], wafers=dw, wafer_count=2, exclusion=3, smooth=True)
case('Dies, one wafer, no failure', dx[:40], dy[:40], codes=[0] * 40, passes=[True])
case('Dies with a retest and a missing code', [0, 10, 0, -10, 0, 10, 20], [0, 0, 10, 0, -10, 0, 5], codes=[0, 1, 0, 0, 1, 0, None], passes=[True, False])

case('Sites on one circle', [40, 0, -40, 0, 32], [0, 40, 0, -40, 24], [5.0, 6.0, 5.5, 4.75, 5.25])
case('Sites near one circle', [90, 64, 0, -64, -90, 0, 64], [0, 64, 90, 64, 0, -90, -64], [5.0, 6.0, 5.5, 4.75, 5.25, 5.0, 5.5])
case('Sites along one diameter', [-60, -30, 0, 30, 60], [0, 0, 0, 0, 0], [1.0, 2.5, 3.0, 2.0, 1.5])
case('Three sites', [0, 30, 0], [0, 0, 30], [1.0, 2.0, 4.0])
case('An exact plane and bowl', X, Y, [2 + a / 16 + b / 32 + (a * a + b * b) / 1024 for a, b in zip(X, Y)])
case('All alike', X, Y, [7.5] * 13)
case('Values of both signs', X, Y, [round(t - 99.6, 1) for t in OXIDE])
case('A billion off', X, Y, [1e9 + t for t in OXIDE], smooth=True)
case('Near 1e140', X, Y, [1e140 * t for t in OXIDE])
case('Near 1e-140', X, Y, [1e-140 * t for t in OXIDE])
case('A given diameter', [0, 10, -10, 0], [0, 0, 5, -10], [3.0, 4.0, 5.0, 7.0], diameter=50.8)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
