"""
Reference values for StatLab's quality tools (Stat › Quality Tools): the run chart,
the Pareto chart and the chunky-data check (crates/statlab-engine/src/quality_tools.rs and pareto.rs).
The cause-and-effect diagram computes nothing and has no reference values.

Every number is worked out again here, plainly and separately from the engine's scripts:

Run chart. The usual runs tests: about the median, Wald and Wolfowitz's (1940) normal
approximation to the number of runs; up and down, Levene and Wolfowitz's (1944) mean and variance
of the number of runs up and down. A run about the median is one or more consecutive points on the same side
of the center line, and a point on the center line belongs to the run below it (m points above,
n at or below, N = m + n); E(R) = 1 + 2mn/N and Z = (R − E(R)) / √(2mn(2mn − N) / (N²(N − 1))),
with p = Φ(Z) for clustering and 1 − Φ(Z) for mixtures. A run up or down is a stretch of
consecutive increases or decreases, and a step to an equal value belongs to a run down;
E(V) = (2N − 1)/3 and Z = (V − E(V)) / √((16N − 29)/90), with p = Φ(Z) for trends and 1 − Φ(Z)
for oscillation. The longest runs count points. With subgroups, the chart plots each subgroup's
mean (or median) and the center line is the median of the plotted points. Runs are counted here
with itertools.groupby and Φ comes from mpmath.

Pareto chart. Counts per category from a column of defects (one row per defect) or from a column
of labels with a column of frequencies; bars from the largest count down, ties in the order the
categories first appear; percent and cumulative percent of the total; bars until the cumulative
percent passes the chosen percent, then the rest in one bar called Other, placed last (one
category left over keeps its own name); rows without a label, or with a missing or negative
frequency, left out.

Chunky-data check. Donald J. Wheeler, "What is Chunky Data?", Quality Digest manuscript 235
(www.spcpress.com/pdf/DJW235.pdf): count the possible values of the range (multiples of the
measurement increment, zero included) within the limits of the range chart, from R̄ with the
usual constants. With subgroups of 3 or more, four or fewer values mean chunky data and five is
the borderline; with subgroups of 2 and with moving ranges, three or fewer mean chunky data and
four is the borderline. His Figure 9 (the limits when σ equals the increment, for n = 2 to 10)
and his rheostat knob data (27 subgroups of 5, recorded to 0.001 inch and rounded to 0.01 inch,
pages 2 and 3) are reproduced here: 19 possible values below the upper range limit of 0.01810,
and 2 below 0.0102 after rounding, where the average chart shows 4 averages and the range chart
2 ranges outside their limits. The Learn article's pins (content/learn/en/chunky-data-check.md)
are checked too.

The output is src/analyses/references/quality-tools.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/qualityTools.py > src/analyses/references/quality-tools.json
"""
import json, math, sys
from decimal import Decimal
from fractions import Fraction
from itertools import groupby
from pathlib import Path
import mpmath as mp
import numpy as np

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
# d2 and d3 by adaptive quadrature, from scripts/references/controlCharts.py.
CONSTANTS = json.loads((ROOT / 'src/analyses/references/control-charts.json').read_text())['constants']


def d2(n):
    return CONSTANTS[str(n)]['d2']


def d3(n):
    return CONSTANTS[str(n)]['d3']


def phi(z):
    return float(mp.ncdf(z))


def present(values):
    return [v for v in values if v is not None and not math.isnan(v)]


# ----------------------------------------------------------------------------------------------
# Run chart

def plotted_points(data, plot):
    """The plotted statistic per subgroup (None for a subgroup without values) and the observations."""
    if 'rows' in data:
        groups = [list(row) for row in data['rows']]
    elif 'ids' in data:
        groups = []
        for i, (value, id_) in enumerate(zip(data['values'], data['ids'])):
            if i == 0 or id_ != data['ids'][i - 1]:
                groups.append([])
            groups[-1].append(value)
    else:
        size = data.get('size', 1)
        groups = [data['values'][i : i + size] for i in range(0, len(data['values']), size)]
    points = []
    for group in groups:
        values = present(group)
        if not values:
            points.append(None)
        elif plot == 'median':
            points.append(float(np.median(values)))
        else:
            points.append(math.fsum(values) / len(values))
    observed = sum(len(present(g)) for g in groups)
    return points, observed, sum(len(g) for g in groups) - observed


def runs_about_median(points):
    x = [(i, v) for i, v in enumerate(points) if v is not None]
    values = [v for _, v in x]
    median = float(np.median(values))
    above = [v > median for v in values]
    N = len(values)
    m = sum(above)
    n = N - m
    groups = [(side, [i for i, _ in grp]) for side, grp in groupby(zip([i for i, _ in x], above), key=lambda t: t[1])]
    R = len(groups)
    longest = max(groups, key=lambda g: len(g[1]))  # first of the longest
    expected = 1 + Fraction(2 * m * n, N)
    variance = Fraction(2 * m * n * (2 * m * n - N), N * N * (N - 1)) if N > 1 else Fraction(0)
    z = float((R - expected) / mp.sqrt(variance)) if variance > 0 else None
    return median, {
        'runs': R,
        'expected': float(expected),
        'sd': float(mp.sqrt(variance)) if variance > 0 else None,
        'above': m,
        'below': n,
        'longest': len(longest[1]),
        'longestFrom': longest[1][0],
        'longestTo': longest[1][-1],
        'z': z,
        'clustering': phi(z) if z is not None else None,
        'mixtures': 1 - phi(z) if z is not None else None,
    }


def runs_up_down(points):
    x = [(i, v) for i, v in enumerate(points) if v is not None]
    if len(x) < 2:
        return None
    # A step to an equal value neither rises nor falls: each repeat of the value before it is left out.
    x = [p for k, p in enumerate(x) if k == 0 or p[1] != x[k - 1][1]]
    N = len(x)
    if N < 2:
        return {'runs': 0, 'expected': 0.0, 'sd': None, 'longest': None, 'longestFrom': None, 'longestTo': None,
                'z': None, 'trends': None, 'oscillation': None}
    steps = [(x[k][0], x[k + 1][0], x[k + 1][1] > x[k][1]) for k in range(N - 1)]
    groups = [list(grp) for _, grp in groupby(steps, key=lambda s: s[2])]
    V = len(groups)
    longest = max(groups, key=len)
    expected = Fraction(2 * N - 1, 3)
    variance = Fraction(16 * N - 29, 90)
    z = float((V - expected) / mp.sqrt(variance))
    return {
        'runs': V,
        'expected': float(expected),
        'sd': float(mp.sqrt(variance)),
        'longest': len(longest) + 1,
        'longestFrom': longest[0][0],
        'longestTo': longest[-1][1],
        'z': z,
        'trends': phi(z),
        'oscillation': 1 - phi(z),
    }


def run_case(name, data, plot='mean', note=''):
    points, observed, missing = plotted_points(data, plot)
    usable = [p for p in points if p is not None]
    case = {'name': name, 'note': note, 'data': data, 'settings': {'plot': plot}, 'expected': {'N': observed, 'missing': missing, 'points': points}}
    if usable:
        median, about = runs_about_median(points)
        case['expected'].update({'median': median, 'about': about, 'updown': runs_up_down(points)})
    else:
        case['expected'].update({'median': None, 'about': None, 'updown': None})
    return case


rng = np.random.default_rng(20261203)

CYCLE = [14.2, 13.8, 14.5, 14.1, 13.6, 14.4, 14.0, 13.9, 14.9, 15.2, 15.0, 14.8, 15.3, 15.1, 14.7, 15.4, 15.0, 14.3, 13.7, 14.1, 13.5, 14.4, 13.8, 14.2]
run_cases = [
    run_case('learn-cycle-time', {'values': CYCLE}, note='Learn article "Run chart": 24 daily cycle times'),
    run_case('median-ties', {'values': [5, 3, 5, 7, 5, 5, 2, 8, 5, 6, 4]}, note='points on the median count as below it; a flat step joins a run down'),
    run_case('random-50', {'values': [round(float(v), 2) for v in rng.normal(10, 0.5, 50)]}),
    run_case('trend', {'values': [round(float(v), 1) for v in np.arange(30) * 0.2 + rng.normal(0, 0.3, 30)]}, note='a drift: few runs up or down'),
    run_case('alternating', {'values': [10 + (0.5 if i % 2 else -0.5) + round(float(rng.normal(0, 0.1)), 2) for i in range(26)]}, note='a sawtooth: many runs both ways'),
    run_case('subgroups-means', {'values': [round(float(v), 2) for v in rng.normal(20, 1, 60)], 'size': 4}),
    run_case('subgroups-medians', {'values': [round(float(v), 2) for v in rng.normal(20, 1, 60)], 'size': 5}, plot='median'),
    run_case(
        'ids-with-missing',
        {
            'values': [5.1, 5.3, None, 4.9, 5.0, 5.4, 5.6, 5.2, None, None, 4.8, 5.0, 5.1, 5.5, 5.3, 4.7, 4.9, 5.0, 5.2],
            'ids': [1, 1, 1, 2, 2, 3, 3, 3, 4, 4, 5, 5, 6, 6, 6, 7, 7, 8, 8],
        },
        note='unequal subgroups by ID, one subgroup with no values',
    ),
    run_case('rows', {'rows': [[3.1, 3.4, 3.2], [3.6, 3.3, 3.5], [2.9, 3.0, None], [3.8, 3.7, 3.9], [3.3, 3.2, 3.4], [3.0, 3.1, 2.8], [3.6, 3.5, 3.4], [3.2, 3.3, 3.1]]}),
    run_case('two-points', {'values': [1.5, 2.5]}),
    run_case('constant', {'values': [7.0] * 12}, note='every point on the median: no point above, so no test about the median'),
    run_case('one-point', {'values': [None, 4.2, None]}),
]


# ----------------------------------------------------------------------------------------------
# Pareto chart

def pareto(labels, frequencies, combine):
    counts = {}
    missing = 0
    for k, label in enumerate(labels):
        f = 1 if frequencies is None else frequencies[k]
        if label is None or label == '' or f is None or (isinstance(f, float) and math.isnan(f)) or f < 0:
            missing += 1
            continue
        counts[label] = counts.get(label, 0) + f
    order = sorted(counts.items(), key=lambda item: -item[1])  # stable: ties keep their first appearance
    total = math.fsum(c for _, c in order)
    bars = []
    cumulative = 0.0
    for k, (label, count) in enumerate(order):
        if combine is not None and bars and 100 * cumulative / total > combine and len(order) - k > 1:
            rest = order[k:]
            count = math.fsum(c for _, c in rest)
            cumulative += count
            bars.append({'label': None, 'count': count, 'percent': 100 * count / total, 'cumulative': 100 * cumulative / total, 'combined': len(rest)})
            break
        cumulative += count
        bars.append({'label': label, 'count': count, 'percent': 100 * count / total if total else None, 'cumulative': 100 * cumulative / total if total else None, 'combined': 0})
    return {'total': total, 'missing': missing, 'bars': bars}


def pareto_case(name, data, combine, note=''):
    labels, frequencies, by = data['defects'], data.get('frequencies'), data.get('by')
    if by is None:
        groups = [{'name': None, **pareto(labels, frequencies, combine)}]
    else:
        names = list(dict.fromkeys(b for b in by if b is not None))
        groups = []
        for g in names:
            rows = [k for k, b in enumerate(by) if b == g]
            groups.append({'name': g, **pareto([labels[k] for k in rows], None if frequencies is None else [frequencies[k] for k in rows], combine)})
    return {'name': name, 'note': note, 'data': data, 'settings': {'combine': combine}, 'expected': {'groups': groups, 'byMissing': 0 if by is None else sum(1 for b in by if b is None)}}


DEFECTS = (
    ['Scratch'] * 18 + ['Dent'] * 11 + ['Burr'] * 11 + ['Porosity'] * 7 + ['Crack'] * 3 + ['Stain'] * 2 + ['Warp'] * 1 + [None] * 2
)
order = rng.permutation(len(DEFECTS))
DEFECTS = [DEFECTS[k] for k in order]
SHIFT = [('A' if rng.random() < 0.5 else 'B') for _ in DEFECTS]
pareto_cases = [
    pareto_case('raw-95', {'defects': DEFECTS}, 95, note='one row per defect, a tie (Dent and Burr), two blank rows'),
    pareto_case('raw-80', {'defects': DEFECTS}, 80),
    pareto_case('raw-all', {'defects': DEFECTS}, None, note='do not combine'),
    pareto_case(
        'table',
        {
            'defects': ['Paint run', 'Missing screw', 'Loose cable', 'Label', 'Scratch', 'Missing screw', 'Dent', None, 'Gap'],
            'frequencies': [12, 30, 8, 0, 25, 6, 4, 3, None],
        },
        90,
        note='labels with frequencies: repeated labels add up; a zero count stays; rows without a label or a frequency are left out',
    ),
    pareto_case('one-left', {'defects': ['A', 'B', 'C'], 'frequencies': [70, 25, 5]}, 90, note='a single category left over keeps its name'),
    pareto_case('costs', {'defects': ['Rework', 'Scrap', 'Warranty', 'Sorting'], 'frequencies': [1250.5, 3400.25, 980.0, 410.75]}, 95, note='frequencies as costs'),
    pareto_case('by-shift', {'defects': DEFECTS, 'by': SHIFT}, 95, note='one chart per shift'),
]


# ----------------------------------------------------------------------------------------------
# Chunky-data check

def increment_of(values):
    """The step between recorded values: the greatest common divisor of their differences, from
    the values as written to 12 significant digits."""
    decimals = [Decimal(f'{v:.12g}') for v in values]
    exponent = min(d.as_tuple().exponent for d in decimals)
    whole = [int(d.scaleb(-exponent)) for d in decimals]
    g = 0
    for w in whole:
        g = math.gcd(g, w - whole[0])
    return float(Decimal(g).scaleb(exponent)) if g else None


def possible_values(increment, lcl, ucl):
    """Multiples of the increment, zero included, from the lower limit (0 without one) to the upper."""
    if increment is None:
        return 1 if ucl <= 0 else None
    first = math.ceil((lcl if lcl else 0) / increment - 1e-9)
    last = math.floor(ucl / increment + 1e-9)
    return max(0, last - first + 1)


def verdict(count, n):
    limit = 3 if n == 2 else 4
    if count > limit + 1:
        return 'adequate'
    if count == limit + 1:
        return 'borderline'
    if count == limit:
        return 'chunky'
    return 'severe'


def chunky_case(name, data, increment=None, note=''):
    if 'rows' in data:
        groups = [present(row) for row in data['rows']]
        values = present([v for row in data['rows'] for v in row])
        individual = False
    elif 'ids' in data:
        groups = []
        for i, (value, id_) in enumerate(zip(data['values'], data['ids'])):
            if i == 0 or id_ != data['ids'][i - 1]:
                groups.append([])
            if value is not None:
                groups[-1].append(value)
        values = present(data['values'])
        individual = False
    else:
        size = data.get('size', 1)
        values = present(data['values'])
        individual = size == 1
        groups = [present(data['values'][i : i + size]) for i in range(0, len(data['values']), size)]
    step = increment if increment is not None else increment_of(values)
    if individual:
        x = data['values']
        ranges = [abs(x[i] - x[i - 1]) for i in range(1, len(x)) if x[i] is not None and x[i - 1] is not None]
        sigma = (math.fsum(ranges) / len(ranges)) / d2(2)
        sizes = {2: ranges}
    else:
        usable = [g for g in groups if len(g) >= 2]
        sizes = {}
        for g in usable:
            sizes.setdefault(len(g), []).append(max(g) - min(g))
        # R̄ weighted as for unequal subgroups (d2²/d3²), the plain R̄/d2 when all have one size.
        w = [(d2(len(g)) ** 2 / d3(len(g)) ** 2, (max(g) - min(g)) / d2(len(g))) for g in usable]
        sigma = math.fsum(a * b for a, b in w) / math.fsum(a for a, _ in w)
    by_size = []
    for n in sorted(sizes):
        ucl = d2(n) * sigma + 3 * d3(n) * sigma
        lcl = d2(n) * sigma - 3 * d3(n) * sigma
        lcl = lcl if lcl > 0 else None
        count = possible_values(step, lcl, ucl)
        by_size.append({'n': n, 'ranges': len(sizes[n]), 'zeros': sum(1 for r in sizes[n] if r == 0), 'center': d2(n) * sigma, 'ucl': ucl, 'lcl': lcl, 'values': count, 'verdict': verdict(count, n)})
    return {
        'name': name,
        'note': note,
        'data': data,
        'settings': {'increment': increment},
        'expected': {'increment': step, 'distinct': len(set(f'{v:.12g}' for v in values)), 'sigma': sigma, 'sizes': by_size},
    }


RHEOSTAT = [
    [.140, .143, .137, .134, .135], [.138, .143, .143, .145, .146], [.139, .133, .147, .148, .149], [.143, .141, .137, .138, .140],
    [.142, .142, .145, .135, .136], [.136, .144, .143, .136, .137], [.142, .147, .137, .142, .138], [.143, .137, .145, .137, .138],
    [.141, .142, .147, .140, .140], [.142, .137, .134, .140, .132], [.137, .147, .142, .137, .135], [.137, .146, .142, .142, .146],
    [.142, .142, .139, .141, .142], [.137, .145, .144, .137, .140], [.144, .142, .143, .135, .144], [.133, .132, .144, .145, .141],
    [.137, .137, .142, .143, .141], [.137, .142, .142, .145, .143], [.142, .142, .143, .140, .135], [.136, .142, .140, .139, .137],
    [.142, .144, .140, .138, .143], [.139, .146, .143, .140, .139], [.140, .145, .142, .139, .137], [.134, .147, .143, .141, .142],
    [.138, .145, .141, .137, .141], [.140, .145, .143, .144, .138], [.145, .145, .137, .138, .140],
]
# Wheeler's printed averages and ranges, to check the transcription.
PRINTED = [
    (.1378, .009), (.1430, .008), (.1432, .016), (.1398, .006), (.1400, .010), (.1392, .008), (.1412, .010), (.1400, .008), (.1420, .007),
    (.1370, .010), (.1396, .012), (.1426, .009), (.1412, .003), (.1406, .008), (.1416, .009), (.1390, .013), (.1400, .006), (.1418, .008),
    (.1404, .008), (.1388, .006), (.1414, .006), (.1414, .007), (.1406, .008), (.1414, .013), (.1404, .008), (.1420, .007), (.1410, .008),
]
ROUNDED = [
    [.14, .14, .14, .13, .14], [.14, .14, .14, .14, .15], [.14, .13, .15, .15, .15], [.14] * 5, [.14] * 5, [.14] * 5,
    [.14, .15, .14, .14, .14], [.14] * 5, [.14, .14, .15, .14, .14], [.14, .14, .13, .14, .13], [.14, .15, .14, .14, .14],
    [.14, .15, .14, .14, .15], [.14] * 5, [.14] * 5, [.14] * 5, [.13, .13, .14, .14, .14], [.14] * 5, [.14] * 5, [.14] * 5,
    [.14] * 5, [.14] * 5, [.14, .15, .14, .14, .14], [.14] * 5, [.13, .15, .14, .14, .14], [.14] * 5, [.14] * 5, [.14] * 5,
]
PRINTED_ROUNDED = [
    (.138, .01), (.142, .01), (.144, .02), (.140, 0), (.140, 0), (.140, 0), (.142, .01), (.140, 0), (.142, .01), (.136, .01),
    (.142, .01), (.144, .01), (.140, 0), (.140, 0), (.140, 0), (.136, .01), (.140, 0), (.140, 0), (.140, 0), (.140, 0),
    (.140, 0), (.142, .01), (.140, 0), (.140, .02), (.140, 0), (.140, 0), (.140, 0),
]
for rows, printed, digits in ((RHEOSTAT, PRINTED, 4), (ROUNDED, PRINTED_ROUNDED, 3)):
    assert len(rows) == 27 and all(len(r) == 5 for r in rows)
    for row, (mean, r) in zip(rows, printed):
        assert round(sum(row) / 5, digits) == round(mean, digits), (row, mean)
        assert abs(max(row) - min(row) - r) < 1e-9, (row, r)
assert ROUNDED == [[round(v, 2) for v in row] for row in RHEOSTAT]


def xbar_r(rows):
    """The average and range chart of Wheeler's figures: grand mean ± A2·R̄ with A2 = 3/(d2√n), R̄·D4."""
    means = [math.fsum(r) / len(r) for r in rows]
    ranges = [max(r) - min(r) for r in rows]
    grand, rbar = math.fsum(means) / len(means), math.fsum(ranges) / len(ranges)
    a2 = 3 / (d2(5) * math.sqrt(5))
    d4 = 1 + 3 * d3(5) / d2(5)
    ucl, lcl = grand + a2 * rbar, grand - a2 * rbar
    return {
        'mean': grand,
        'rbar': rbar,
        'xbarLimits': [lcl, ucl],
        'rUcl': d4 * rbar,
        'averagesOutside': [i for i, m in enumerate(means) if m > ucl or m < lcl],
        'rangesOutside': [i for i, r in enumerate(ranges) if r > d4 * rbar],
    }


rheostat_fine, rheostat_rounded = xbar_r(RHEOSTAT), xbar_r(ROUNDED)
# Wheeler's figures 1 and 2, as printed. He used the rounded constants A2 = 0.577 and D4 = 2.114
# (exactly 0.5768 and 2.1145), so the last printed digit can differ by one.
close = lambda values, printed, step: all(abs(v - p) <= 1.01 * step for v, p in zip(values, printed))
assert close((rheostat_fine['xbarLimits'][0], rheostat_fine['mean'], rheostat_fine['xbarLimits'][1], rheostat_fine['rbar'], rheostat_fine['rUcl']), (.13569, .14063, .14557, .00856, .01810), 1e-5)
assert close((rheostat_rounded['xbarLimits'][0], rheostat_rounded['mean'], rheostat_rounded['xbarLimits'][1], rheostat_rounded['rbar'], rheostat_rounded['rUcl']), (.1375, .1403, .1431, .0048, .0102), 1e-4)
assert len(rheostat_rounded['averagesOutside']) == 4 and len(rheostat_rounded['rangesOutside']) == 2
assert not rheostat_fine['averagesOutside'] and not rheostat_fine['rangesOutside']

PINS_COARSE = [12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.01, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.00, 12.02, 12.00, 12.00]
PINS_FINE = [12.003, 11.998, 12.002, 12.008, 11.997, 12.001, 12.004, 11.996, 12.003, 12.012, 12.002, 11.995, 12.001, 12.004, 12.003, 11.999, 12.002, 12.016, 12.000, 12.004]

chunky_cases = [
    chunky_case('rheostat-0.001', {'rows': RHEOSTAT}, note="Wheeler's figure 1 and 3: 19 possible values below 0.01810"),
    chunky_case('rheostat-0.01', {'rows': ROUNDED}, note="Wheeler's figure 2 and 4: 2 possible values below 0.0102"),
    chunky_case('rheostat-column', {'values': [v for row in ROUNDED for v in row], 'size': 5}, note='the same, as one column with subgroups of 5'),
    chunky_case('pins-coarse', {'values': PINS_COARSE}, note='Learn article: snap gage, 0.01 mm'),
    chunky_case('pins-fine', {'values': PINS_FINE}, note='Learn article: digital gage, 0.001 mm'),
    chunky_case('pins-fine-given', {'values': PINS_FINE}, increment=0.01, note='a coarser gage judged against the fine data'),
    chunky_case(
        'ids-unequal',
        {'values': [8.5, 9.0, 8.5, 9.5, 9.0, 9.0, 8.5, 10.0, 9.5, 9.0, 8.0, 9.0, 9.5, 9.0, 8.5, 9.0, 9.5, 9.5, None, 9.0],
         'ids': [1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 6, 6, 6]},
        note='half-unit increments, subgroups of 3 and 4 by ID, a missing value',
    ),
    chunky_case('size-8', {'values': [round(float(v) * 2) / 2 for v in rng.normal(50, 1.2, 80)], 'size': 8}, note='subgroups of 8: the range chart has a lower limit, so zero is not within the limits'),
    chunky_case('constant', {'values': [3.2] * 10}, note='no variation at all'),
    chunky_case('integers', {'values': [float(v) for v in rng.poisson(40, 30)], 'size': 3}, note='counts recorded as whole numbers'),
]

# Wheeler's figure 9: the range chart's limits when σ equals the increment, and the number of
# possible values within them, n = 2 to 10.
figure9 = []
for n in range(2, 11):
    lcl = d2(n) - 3 * d3(n)
    ucl = d2(n) + 3 * d3(n)
    count = possible_values(1.0, lcl if lcl > 0 else None, ucl)
    figure9.append({'n': n, 'lcl': lcl if lcl > 0 else None, 'ucl': ucl, 'values': count})
# Wheeler worked from the tabled D3, D4 and d2 (D3 = 0.076 for n = 7 gives 0.2055, where the
# exact constants give 0.2047), so his two decimals can differ by 0.01.
assert close([row['ucl'] for row in figure9], [3.69, 4.36, 4.70, 4.92, 5.08, 5.20, 5.31, 5.39, 5.47], 0.01)
assert [row['lcl'] is None for row in figure9] == [True] * 5 + [False] * 4
assert close([row['lcl'] for row in figure9[5:]], [0.21, 0.39, 0.55, 0.69], 0.01)
assert [row['values'] for row in figure9] == [4, 5, 5, 5, 6, 5, 5, 5, 5]

# The Learn articles' numbers.
cycle = run_cases[0]['expected']
assert abs(cycle['median'] - 14.35) < 1e-12 and cycle['about']['runs'] == 9 and cycle['updown']['runs'] == 16
assert round(cycle['about']['clustering'], 3) == 0.047 and round(cycle['about']['z'], 2) == -1.67
assert cycle['about']['longest'] == 9 and cycle['about']['longestFrom'] == 8
coarse = next(c for c in chunky_cases if c['name'] == 'pins-coarse')['expected']
assert coarse['increment'] == 0.01 and coarse['sizes'][0]['values'] == 2 and round(coarse['sizes'][0]['ucl'], 4) == 0.0138
fine = next(c for c in chunky_cases if c['name'] == 'pins-fine')['expected']
assert fine['increment'] == 0.001 and fine['sizes'][0]['values'] == 22 and round(fine['sizes'][0]['ucl'], 4) == 0.0215

json.dump(
    {
        'runChart': run_cases,
        'pareto': pareto_cases,
        'chunky': {'cases': chunky_cases, 'figure9': figure9, 'rheostat': {'fine': rheostat_fine, 'rounded': rheostat_rounded}},
    },
    sys.stdout,
    indent=1,
)
print()
