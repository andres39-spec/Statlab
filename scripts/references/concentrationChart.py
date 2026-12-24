"""Reference values for the concentration chart (P5), in exact fractions and Python's integers.

A concentration chart counts where defects fall on a part, by zone or by the cells of a grid, and
tests whether they pile up anywhere more than an even spread would put them (Keki and Adi Bhote,
World Class Quality, 2nd ed., AMACOM, 2000, the chapter on the concentration chart; the test is
Pearson's chi-square goodness-of-fit test, with each zone's expected count N times its share of
the area). Each sum is exact here: the shares are the areas as written, so the expected counts,
contributions, standardized deviations, densities and the statistic are exact fractions, rounded
once; the p-value is the chi-square tail by mpmath at 40 digits.

When an expected count is below 5, the chance of a table at least as far from even is also worked
out: exactly, as Python's integers summing N!/∏xᵢ!·∏aᵢ^xᵢ over every table of N defects whose
statistic is at least the observed one, over (Σa)^N, when there are few enough tables; else by
NumPy's default_rng(seed).random(), each defect dropped into the zone searchsorted(cumulative
shares, u, side="right") gives, each simulated table's statistic compared with the observed one in
exact fractions, p = (1 + extreme)/(1 + simulations).

The cases: the Learn article's car doors (120 paint runs in a 3 × 4 grid, statistic 114.0 on 11
degrees of freedom), the same as points on a grid, zones of different areas, a small count with
an exact p-value, a larger one simulated, points outside the extent, a part a billion off and the
edges.

The output is src/analyses/references/concentration-chart.json. Run from the repository root:

    python3 scripts/references/concentrationChart.py > src/analyses/references/concentration-chart.json
"""
import json, math, sys
from fractions import Fraction
from itertools import product
import numpy as np
from mpmath import mp, mpf, gammainc

mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def exact(x):
    return Fraction(repr(float(x)))


def chi2_sf(x, df):
    return gammainc(mpf(df) / 2, mpf(x.numerator) / x.denominator / 2, mp.inf, regularized=True)


def compositions(n, k):
    if k == 1:
        yield (n,)
        return
    for x in range(n, -1, -1):
        for rest in compositions(n - x, k - 1):
            yield (x,) + rest


def analyse(observed, areas, seed, simulations):
    k = len(observed)
    n = sum(observed)
    total = sum(areas)
    shares = [a / total for a in areas]
    expected = [n * p for p in shares]
    contributions = [(o - e) ** 2 / e for o, e in zip(observed, expected)]
    statistic = sum(contributions)
    densities = [o / e for o, e in zip(observed, expected)]
    order = sorted(range(k), key=lambda i: (-densities[i], i))
    held, half = 0, []
    for i in order:
        if 2 * held >= n:
            break
        held += observed[i]
        half.append(i)
    small = sum(e < 5 for e in expected)
    small_p = None
    if small:
        tables = math.comb(n + k - 1, k - 1)
        # The areas as whole numbers with the same ratios, for exact integer sums.
        scale = math.lcm(*[a.denominator for a in areas])
        ints = [int(a * scale) for a in areas]
        big = sum(ints)
        lcm = math.lcm(*ints)
        weight = [lcm // a for a in ints]

        def score(table):
            # The statistic times n·big·lcm, an integer.
            return sum((x * big - n * a) ** 2 * w for x, a, w in zip(table, ints, weight))

        observed_score = score(observed)
        check(observed_score == statistic * n * big * lcm, 'integer statistic')
        window = observed_score - max(observed_score, n * big * lcm) / 10 ** 9
        if tables * k <= 2e6:
            total_weight = 0
            for table in compositions(n, k):
                s = score(table)
                check(not window <= s < observed_score, 'a table within the engine tolerance below the observed one')
                if s >= observed_score:
                    term = math.factorial(n)
                    for x, a in zip(table, ints):
                        term = term // math.factorial(x) * a ** x
                    total_weight += term
            small_p = {'method': 'exact', 'p': Fraction(total_weight, big ** n), 'tables': tables}
        elif n * simulations <= 2e7:
            cdf = np.cumsum([float(p) for p in shares])
            cdf = cdf / cdf[-1]
            rng = np.random.default_rng(seed)
            u = rng.random(n * simulations).reshape(simulations, n)
            cells = np.minimum(np.searchsorted(cdf, u, side='right'), k - 1)
            extreme = 0
            for row in cells:
                counts = np.bincount(row, minlength=k)
                s = score([int(c) for c in counts])
                check(not window <= s < observed_score, 'a simulated table within the engine tolerance')
                extreme += s >= observed_score
            small_p = {'method': 'simulated', 'p': Fraction(1 + extreme, 1 + simulations), 'extreme': extreme,
                       'simulations': simulations, 'seed': seed}
        else:
            small_p = {'method': 'none'}
    return {
        'zones': k, 'N': n, 'observed': observed, 'areas': areas, 'shares': shares, 'expected': expected,
        'contributions': contributions, 'residuals': [(o - e) / mp.sqrt(mpf(e.numerator) / e.denominator) for o, e in zip(observed, expected)],
        'densities': densities, 'statistic': statistic, 'df': k - 1, 'p': chi2_sf(statistic, k - 1), 'small': small,
        'smallest': min(expected), 'smallP': small_p, 'hottest': order[0], 'half': half, 'halfDefects': Fraction(held, n),
        'halfArea': sum(shares[i] for i in half),
    }


def zones_case(name, rows, counts=None, areas=None, seed=1, simulations=10000):
    """rows: each row's zone (None for missing); counts and areas each row's, if given."""
    levels = []
    for z in rows:
        if z is not None and z not in levels:
            levels.append(z)
    of = [None if z is None else levels.index(z) for z in rows]
    observed, missing = [0] * len(levels), 0
    area = [None] * len(levels)
    for row, z in enumerate(of):
        c = 1 if counts is None else counts[row]
        if areas is not None and z is not None and areas[row] is not None:
            area[z] = exact(areas[row])
        if c is None:
            continue
        if z is None:
            missing += c if counts is not None else 0
        else:
            observed[z] += int(c)
    out = analyse(observed, area if areas is not None else [Fraction(1)] * len(levels), seed, simulations)
    out.update({'layout': 'zones', 'missing': missing, 'outside': 0, 'grid': None})
    inp = {'layout': 'zones', 'zones': {'levels': len(levels), 'of': of}, 'seed': seed, 'simulations': simulations}
    if counts is not None:
        inp['counts'] = counts
    if areas is not None:
        inp['areas'] = areas
    return {'name': name, 'labels': levels, 'input': inp, 'output': number(out)}


def grid_case(name, xs, ys, columns, rows, counts=None, x_range=None, y_range=None, seed=1, simulations=10000):
    points, missing = [], 0
    for i in range(max(len(xs), len(ys))):
        x = xs[i] if i < len(xs) else None
        y = ys[i] if i < len(ys) else None
        c = 1 if counts is None else counts[i]
        if x is not None and y is not None:
            if c is not None:
                points.append((exact(x), exact(y), c))
        elif counts is not None or x is not None or y is not None:
            missing += c or 0
    xr = [exact(v) for v in x_range] if x_range else [min(p[0] for p in points), max(p[0] for p in points)]
    yr = [exact(v) for v in y_range] if y_range else [min(p[1] for p in points), max(p[1] for p in points)]

    def cell(v, r, n):
        if not r[0] <= v <= r[1]:
            return None
        return min(math.floor((v - r[0]) / (r[1] - r[0]) * n), n - 1)

    grid = [[0] * columns for _ in range(rows)]
    outside = 0
    for x, y, c in points:
        i, j = cell(x, xr, columns), cell(y, yr, rows)
        if i is None or j is None:
            outside += c
        else:
            grid[j][i] += int(c)
    observed = [c for row in grid for c in row]
    out = analyse(observed, [Fraction(1)] * len(observed), seed, simulations)
    edges = lambda r, n: [r[0] + (r[1] - r[0]) * Fraction(i, n) for i in range(n)] + [r[1]]
    out.update({'layout': 'grid', 'missing': missing, 'outside': outside,
                'grid': {'columns': columns, 'rows': rows, 'xEdges': edges(xr, columns), 'yEdges': edges(yr, rows), 'counts': grid}})
    inp = {'layout': 'grid', 'x': xs, 'y': ys, 'columns': columns, 'rows': rows, 'seed': seed, 'simulations': simulations}
    if counts is not None:
        inp['counts'] = counts
    if x_range:
        inp['xRange'] = x_range
    if y_range:
        inp['yRange'] = y_range
    return {'name': name, 'input': inp, 'output': number(out)}


def main():
    cases = []
    door = [[3, 4, 5, 2], [5, 9, 11, 4], [8, 29, 33, 7]]  # bottom row first
    names = [f'{row} {col}' for row in ('Bottom', 'Middle', 'Top') for col in ('front', 'front-centre', 'rear-centre', 'rear')]
    cases.append(zones_case('The car doors by zone (the Learn article)', names, counts=[c for row in door for c in row]))
    cases.append(grid_case('The car doors on a grid', [col + 0.5 for row in range(3) for col in range(4)],
                           [row + 0.5 for row in range(3) for col in range(4)], 4, 3,
                           counts=[c for row in door for c in row], x_range=[0, 4], y_range=[0, 3]))
    leak = ['Inlet flange'] * 3 + ['Outlet flange'] * 2 + ['Volute top'] * 1 + ['Volute bottom'] * 2 + ['Seal chamber'] * 13 + ['Drain plug'] * 1
    cases.append(zones_case('Leak spots by zone, one a row, exact', leak))
    area_names = ['Inlet flange', 'Outlet flange', 'Volute top', 'Volute bottom', 'Seal chamber', 'Drain plug']
    cases.append(zones_case('Leak spots with areas, exact', area_names, counts=[3, 2, 1, 2, 13, 1], areas=[40, 40, 120, 120, 30, 10]))
    cases.append(zones_case('Even spread, every expected count above 5', ['A', 'B', 'C', 'D'], counts=[25, 27, 24, 24]))
    rng = np.random.default_rng(20261224)
    many = [f'Z{i}' for i in range(15)]
    cases.append(zones_case('Fifteen zones, simulated', many, counts=[int(c) for c in rng.integers(0, 6, 15)], seed=7, simulations=2000))
    cases.append(zones_case('Missing zones and counts', ['A', None, 'B', 'A', 'C', None], counts=[4, 2, 1, None, 6, None]))
    cases.append(zones_case('A zone with no defects', ['A', 'B', 'C'], counts=[0, 5, 1]))
    cases.append(zones_case('Two zones', ['Left', 'Right'], counts=[9, 1], areas=[2, 1]))
    xs = [0.1, 0.4, 0.45, 0.9, 1.7, 1.9, 1.95, 1.8, 1.85, 0.2, 2.0, 2.5, -0.1]
    ys = [0.1, 0.3, 0.2, 0.8, 1.7, 1.6, 1.9, 1.85, 1.75, 1.9, 2.0, 1.0, 0.5]
    cases.append(grid_case('Points on a grid with points outside', xs, ys, 2, 2, x_range=[0, 2], y_range=[0, 2]))
    cases.append(grid_case('Points on the data range, integer cells', [0, 1, 2, 3, 3, 3, 1, 0], [0, 0, 1, 1, 2, 2, 2, 2], 4, 3))
    cases.append(grid_case('A billion off', [1e9 + 0.1, 1e9 + 0.3, 1e9 + 0.35, 1e9 + 0.9, 1e9 + 0.95], [5.0, 5.2, 5.25, 5.8, 5.9], 2, 1,
                           x_range=[1e9, 1e9 + 1], y_range=[5, 6]))
    cases.append(grid_case('Missing positions and counts', [0.5, None, 1.5, 2.5, 0.5], [0.5, 1.0, None, 0.5, 1.5], 3, 2,
                           counts=[3, 2, 4, None, 5], x_range=[0, 3], y_range=[0, 2]))

    out = {c['name']: c['output'] for c in cases}
    door_out = out['The car doors by zone (the Learn article)']
    check(door_out['statistic'] == 114.0 and door_out['df'] == 11 and door_out['N'] == 120, 'the car doors')
    check(out['The car doors on a grid']['statistic'] == 114.0, 'the car doors on a grid')
    check(out['Leak spots by zone, one a row, exact']['smallP']['method'] == 'exact', 'exact')
    check(out['Fifteen zones, simulated']['smallP']['method'] == 'simulated', 'simulated')
    json.dump({'source': 'scripts/references/concentrationChart.py (exact fractions, integers and mpmath at 40 digits)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
