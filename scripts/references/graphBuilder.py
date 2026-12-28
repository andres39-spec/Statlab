"""
Reference values for StatLab's Graph › Graph builder
(crates/statlab-engine/src/graph_builder.rs).

Each double is read as the fraction it is. Counts, means, medians, quartiles
(rank (n + 1)p), sums, fitted lines and correlations are worked out in exact
fractions, square roots and the tails of F, t and chi-square by mpmath at 40
digits, and each number is rounded once.

- Bins of a histogram and stacks of a dotplot are decided in exact fractions of
  the numbers as they are written: bars centred on multiples of a round width
  (1, 2 or 5 times a power of 10), about √n of them, between 5 and 25; stacks
  one resolution wide while the range spans at most 60 of them, else the first
  round width at or past range / 60.
- A heat map's color breaks are the multiples of the first round step (1, 2,
  2.5, 5 times a power of 10, rising) that puts at most 6 of them strictly
  between the lowest and the highest cell.
- The checks: Welch's analysis of variance of the levels of each role, a common
  slope with each group about its own means, and chi-square.

The Learn article's coating thickness (content/learn/en/graph-builder.md) is
worked as it is, and the numbers it prints are checked here.

Run: python3 scripts/references/graphBuilder.py > src/analyses/references/graph-builder.json
"""

import json
import math
import random
import sys
from fractions import Fraction

from mpmath import betainc, findroot, gammainc, mp, mpf

mp.dps = 40
CASES = []


def big(fraction):
    return mpf(fraction.numerator) / fraction.denominator


def quantile(ordered, p):
    rank = (len(ordered) + 1) * p
    if rank <= 1:
        return ordered[0]
    if rank >= len(ordered):
        return ordered[-1]
    k = math.floor(rank)
    return ordered[k - 1] + (rank - k) * (ordered[k] - ordered[k - 1])


def mean(data):
    return sum(data) / len(data)


def squares(data):
    m = mean(data)
    return sum((v - m) ** 2 for v in data)


def written(value):
    """The decimal a double is written as."""
    return Fraction(repr(float(value)))


def power(size):
    """The largest power of 10 at or below a size."""
    e = math.floor(math.log10(size))
    while Fraction(10) ** e > size:
        e -= 1
    while Fraction(10) ** (e + 1) <= size:
        e += 1
    return Fraction(10) ** e


def nearest(x):
    """The nearest whole number, a tie to the even one."""
    return round(x)


def bins(values, step):
    data = sorted(map(written, values))
    n, low, high = len(data), data[0], data[-1]
    if n == 0:
        return []
    if high > low:
        raw = (high - low) / min(25, max(5, math.ceil(math.sqrt(n))))
        width = max(next(u * power(raw) for u in (1, 2, 5, 10) if u * power(raw) >= raw), step)
        lead = width / power(width)
        smaller = width * (Fraction(2, 5) if lead == 5 else Fraction(1, 2))
        if nearest(high / width) - nearest(low / width) + 1 < 5 and smaller >= step:
            width = smaller
    else:
        raw = abs(low) / 10
        width = max(step, next(u * power(raw) for u in (1, 2, 5, 10) if u * power(raw) >= raw)) if low else max(step, Fraction(1))
    first = nearest(low / width) * width - width / 2
    bars = int((nearest(high / width) * width + width / 2 - first) / width)
    return [first + i * width for i in range(bars + 1)]


def counts(edges, values):
    """A value on the edge between two bars goes in the right one."""
    out = [0] * (len(edges) - 1)
    for v in map(written, values):
        out[min(max(sum(edge <= v for edge in edges) - 1, 0), len(out) - 1)] += 1
    return out


def stack_width(values, step):
    data = list(map(written, values))
    spread = max(data) - min(data)
    if spread / step <= 60:
        return step
    raw = spread / 60
    return max(step, next(u * power(raw) for u in (1, 2, 5, 10) if u * power(raw) >= raw))


def stacks(values, width):
    held = {}
    for v in map(written, values):
        k = math.floor(v / width + Fraction(1, 2))
        held[k] = held.get(k, 0) + 1
    return [float(k * width) for k in sorted(held)], [held[k] for k in sorted(held)]


def breaks(values):
    values = list(map(Fraction, values))
    low, high = min(values), max(values)
    if low == high:
        return []
    e = power(high - low) / 1000
    while True:
        for u in (Fraction(1), Fraction(2), Fraction(5, 2), Fraction(5)):
            step = u * e
            if (high - low) / step > 8:
                continue
            inside = [k * step for k in range(math.floor(low / step), math.ceil(high / step) + 1) if low < k * step < high]
            if len(inside) <= 6:
                return [float(v) for v in inside]
        e *= 10


def t_critical(df):
    """The t that leaves 2.5% above it."""
    return findroot(lambda t: betainc(mpf(df) / 2, mpf(1) / 2, 0, df / (df + t * t), regularized=True) - mpf('0.05'), 2 + 10 / df ** 2)


def f_tail(f, d1, d2):
    return betainc(d2 / 2, d1 / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def welch(levels):
    k = len(levels)
    if any(squares(data) == 0 for data in levels):
        return None
    w = [Fraction(len(data) * (len(data) - 1)) / squares(data) for data in levels]
    whole = sum(w)
    centre = sum(a * mean(data) for a, data in zip(w, levels)) / whole
    between = sum(a * (mean(data) - centre) ** 2 for a, data in zip(w, levels)) / (k - 1)
    spread = sum((1 - a / whole) ** 2 / (len(data) - 1) for a, data in zip(w, levels))
    f = between / (1 + Fraction(2 * (k - 2), k * k - 1) * spread)
    df = Fraction(k * k - 1) / (3 * spread)
    return float(f), [k - 1, float(df)], float(f_tail(big(f), mpf(k - 1), big(df)))


def levels_in(of, rows):
    return sorted({of[k] for k in rows}) if of else []


def build(kind, ys, step=(), x=None, across=None, color=None, panel=None, size=None, statistic='mean', shared=True, span=None):
    counted = statistic == 'count' and kind in ('bar', 'means', 'map')
    n = max(len(c) for c in [*ys, *(c for c in (x, across, color, panel) if c)])
    rows = [k for k in range(n) if all(c[k] is not None for c in (x, across, color, panel, size) if c)]
    value = lambda y, k: None if ys[y][k] is None else Fraction(ys[y][k])
    missing = sum(1 for k in range(n) if k not in rows and (
        any(y[k] is not None for y in ys) if ys else any(c[k] is not None for c in (x, color, panel) if c)))
    xs, colors, drawn = levels_in(x, rows), levels_in(color, rows), levels_in(panel, rows)
    room = 24 // max(1, len(ys))
    drawn, over = drawn[:room], drawn[room:]
    if panel:
        rows = [k for k in rows if panel[k] in drawn]
    panels = []
    for y in range(max(1, len(ys))):
        mine = [value(y, k) for k in rows] if ys else []
        mine = [v for v in mine if v is not None]
        for p in drawn or [None]:
            here = [k for k in rows if p is None or panel[k] == p]
            out = {'y': y, 'panel': p}
            own = [v for v in (value(y, k) for k in here) if v is not None] if ys else []
            pool = mine if shared else own
            if kind == 'histogram':
                edges = bins(pool, Fraction(step[y]))
                out['edges'] = [float(e) for e in edges]
            if kind == 'dotplot':
                width = stack_width(pool, Fraction(step[y]))
                out['width'] = float(width)
            groups = []
            for a in xs or [None]:
                for c in colors or [None]:
                    held = [k for k in here if (a is None or x[k] == a) and (c is None or color[k] == c)]
                    if not held:
                        continue
                    data = sorted(v for v in (value(y, k) for k in held) if v is not None) if ys else []
                    count = len(data) if ys else len(held)
                    group = {} if a is None else {'x': a}
                    if c is not None:
                        group['color'] = c
                    m = mean(data) if data else None
                    s = mp.sqrt(big(squares(data) / (len(data) - 1))) if len(data) > 1 else None
                    group |= {'N': count, 'missing': len(held) - count, 'mean': float(m) if data else None,
                              'median': float(quantile(data, Fraction(1, 2))) if data else None, 'stdev': None if s is None else float(s)}
                    if kind == 'histogram':
                        group['counts'] = counts(edges, data)
                    elif kind == 'dotplot':
                        group['centers'], group['counts'] = stacks(data, width)
                    elif kind == 'boxplot' and data:
                        q1, q3 = quantile(data, Fraction(1, 4)), quantile(data, Fraction(3, 4))
                        inside = [v for v in data if q1 - Fraction(3, 2) * (q3 - q1) <= v <= q3 + Fraction(3, 2) * (q3 - q1)]
                        group |= {'q1': float(q1), 'q3': float(q3), 'low': float(min(inside)), 'high': float(max(inside)),
                                  'values': [float(v) for v in data if v < min(inside) or v > max(inside)]}
                    elif kind == 'individual':
                        group['values'] = [float(v) for v in data]
                    elif kind == 'interval' and len(data) > 1:
                        half = t_critical(len(data) - 1) * s / mp.sqrt(len(data))
                        group |= {'low': float(big(m) - half), 'high': float(big(m) + half)}
                    elif kind in ('bar', 'means', 'map'):
                        found = {'count': lambda: Fraction(count), 'mean': lambda: m, 'median': lambda: quantile(data, Fraction(1, 2)),
                                 'sum': lambda: sum(data), 'minimum': lambda: data[0], 'maximum': lambda: data[-1]}
                        if statistic == 'stdev':
                            shown = group['stdev']
                        else:
                            shown = float(found[statistic]()) if data or counted else None
                        if shown is not None:
                            group['value'] = shown
                    elif kind == 'scatter':
                        pairs = [(Fraction(across[k]), value(y, k), k) for k in held if value(y, k) is not None]
                        group['points'] = [[float(u), float(v)] + ([size[k]] if size else []) for u, v, k in pairs]
                        us, vs = [u for u, _, _ in pairs], [v for _, v, _ in pairs]
                        if len(pairs) > 1 and squares(us):
                            sxy = sum((u - mean(us)) * (v - mean(vs)) for u, v in zip(us, vs))
                            slope = sxy / squares(us)
                            r = big(sxy) / mp.sqrt(big(squares(us) * squares(vs))) if squares(vs) else None
                            group['line'] = {'intercept': float(mean(vs) - slope * mean(us)), 'slope': float(slope),
                                             'r': None if r is None else float(r), 'from': float(min(us)), 'to': float(max(us))}
                    elif kind == 'series':
                        group['points'] = [[float(k % (span or n) + 1), ys[y][k]] for k in held]
                    groups.append(group)
            panels.append(out | {'groups': groups})
    if kind == 'map':
        for out in panels:
            pool = [g['value'] for o in panels if o['y'] == out['y'] and (shared or o is out) for g in o['groups'] if 'value' in g]
            out['breaks'] = breaks(pool)

    checks = []
    if counted:
        first = [g for out in panels if out['y'] == 0 for g in out['groups']]
        at = lambda a=None, c=None: sum(g['N'] for g in first if (a is None or g['x'] == a) and (c is None or g['color'] == c))
        total = at()
        terms = None
        if len(xs) > 1 and len(colors) > 1:
            terms = [(at(a, c), Fraction(at(a) * at(None, c), total)) for a in xs for c in colors]
            check = {'y': None, 'of': 'linked', 'DF': [(len(xs) - 1) * (len(colors) - 1)]}
        elif len(xs) > 1:
            terms = [(at(a), Fraction(total, len(xs))) for a in xs]
            tops = {a: at(a) for a in xs}
            check = {'y': None, 'of': 'even', 'DF': [len(xs) - 1], 'high': max(xs, key=lambda a: tops[a]), 'low': min(xs, key=lambda a: tops[a])}
            check['high'], check['low'] = ({'level': a, 'value': tops[a]} for a in (check['high'], check['low']))
        if terms:
            told = all(e >= 5 for _, e in terms)
            chi = sum((o - e) ** 2 / e for o, e in terms)
            check['statistic'] = float(chi) if told else None
            check['p'] = float(gammainc(mpf(check['DF'][0]) / 2, big(chi) / 2, regularized=True)) if told else None
            checks.append(check)
    elif kind != 'series' and not (kind in ('bar', 'means', 'map') and statistic != 'mean'):
        for y in range(len(ys)):
            if kind == 'scatter':
                sxx = sxy = syy = Fraction(0)
                count = used = 0
                for out in panels:
                    for g in out['groups'] if out['y'] == y else []:
                        us, vs = [Fraction(p[0]) for p in g['points']], [Fraction(p[1]) for p in g['points']]
                        if len(us) > 1:
                            sxx, syy = sxx + squares(us), syy + squares(vs)
                            sxy += sum((u - mean(us)) * (v - mean(vs)) for u, v in zip(us, vs))
                            count, used = count + len(us), used + 1
                check = {'y': y, 'of': 'line', 'groups': used, 'statistic': None, 'DF': [], 'p': None}
                df = count - used - 1
                if df > 0 and sxx and syy:
                    r = big(sxy) / mp.sqrt(big(sxx * syy))
                    check |= {'r': float(r), 'DF': [df]}
                    rest = 1 - r * r
                    if rest > mpf('1e-30'):
                        t = r * mp.sqrt(df / rest)
                        check |= {'statistic': float(t), 'p': float(betainc(mpf(df) / 2, mpf(1) / 2, 0, df / (df + t * t), regularized=True))}
                    else:
                        check['p'] = 0.0
                checks.append(check)
            for of, factor, used in (('x', x, xs), ('color', color, colors), ('panel', panel, drawn)):
                if factor and len(used) > 1:
                    split = {a: [value(y, k) for k in rows if factor[k] == a and value(y, k) is not None] for a in used}
                    split = {a: data for a, data in split.items() if len(data) > 1}
                    check = {'y': y, 'of': of, 'statistic': None, 'DF': [], 'p': None}
                    if split:
                        for end, best in (('high', max), ('low', min)):
                            level = best(split, key=lambda a: mean(split[a]))
                            check[end] = {'level': level, 'value': float(mean(split[level]))}
                    found = welch(list(split.values())) if len(split) > 1 else None
                    if found:
                        check |= {'statistic': found[0], 'DF': found[1], 'p': found[2]}
                    checks.append(check)
    return {'N': len(rows), 'missing': missing, 'x': xs, 'color': colors, 'panel': drawn, 'over': over, 'panels': panels,
            'thinned': None, 'checks': checks}


def run(name, kind, ys, decimals=(), **roles):
    step = [Fraction(1, 10 ** d) for d in decimals]
    result = build(kind, ys, step=step, **roles)
    factor = lambda of: of and {'levels': max((v for v in of if v is not None), default=-1) + 1, 'of': of}
    CASES.append({'name': name, 'input': {
        'kind': kind, 'ys': ys, 'decimals': list(decimals), 'x': factor(roles.get('x')), 'across': roles.get('across'),
        'color': factor(roles.get('color')), 'panel': factor(roles.get('panel')), 'size': roles.get('size'),
        'statistic': roles.get('statistic', 'mean'), 'shared': roles.get('shared', True),
        'span': roles.get('span') or max(map(len, [*ys, roles.get('x') or []])),
    }, 'expected': result})
    return result


# The Learn article's coating line: 4 panels for each of two lines and three shifts.
THICKNESS = [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9,
             52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5]
OVEN = [182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1,
        184.0, 188.0, 185.9, 184.5, 185.4, 189.1, 186.9, 185.1, 187.5, 186.4, 188.8, 184.3]
LINE = [0] * 12 + [1] * 12
SHIFT = [k // 4 % 3 for k in range(24)]
shown = lambda v, digits: f'{math.floor(Fraction(v) * 10 ** digits + Fraction(1, 2)) / 10 ** digits:.{digits}f}'
T = ([THICKNESS], [1])

run('The coating thickness', 'histogram', *T)
by_line = run('The thickness by line', 'boxplot', *T, x=LINE)
means = [shown(g['mean'], 2) for g in by_line['panels'][0]['groups']]
assert means == ['51.08', '53.73'], means
assert [shown(g['stdev'], 2) for g in by_line['panels'][0]['groups']] == ['0.77', '1.77']
by_shift = run('The mean thickness by shift, a line for each line', 'means', *T, x=SHIFT, color=LINE)
means = [shown(g['mean'], 2) for g in by_shift['panels'][0]['groups']]
assert means == ['50.95', '52.70', '51.45', '52.85', '50.83', '55.63'], means
oven = run('The thickness against the oven temperature, colored by line', 'scatter', *T, across=OVEN, color=LINE)
assert [shown(g['line']['slope'], 2) for g in oven['panels'][0]['groups']] == ['0.46', '0.53']
run('The thickness by line in a panel for each shift', 'individual', *T, x=LINE, panel=SHIFT)
run('Two columns, a panel each', 'histogram', [THICKNESS, OVEN], [1, 1], color=LINE)
run('The mean thickness as a heat map', 'map', *T, x=SHIFT, color=LINE)
run('Intervals of the mean', 'interval', *T, x=SHIFT, color=LINE)
run('The thickness in order', 'series', *T, color=LINE)
run('Dots by shift and line', 'dotplot', *T, x=SHIFT, color=LINE)

rng = random.Random(20261226)
size = 150
gap = lambda values, share: [None if rng.random() < share else v for v in values]
X = gap([rng.randrange(4) for _ in range(size)], 0.04)
COLOR = gap([rng.randrange(3) for _ in range(size)], 0.04)
PANEL = gap([rng.randrange(5) for _ in range(size)], 0.04)
ACROSS = gap([round(rng.gauss(20, 5), 1) for _ in range(size)], 0.05)
VALUES = gap([round(rng.gauss(50, 6) + (3 if c == 1 else 0) + 0.4 * (a or 20), 2) for c, a in zip(COLOR, ACROSS)], 0.08)
SKEWED = gap([round(rng.expovariate(0.02), 1) for _ in range(size)], 0.2)
WEIGHT = [round(rng.uniform(1, 9), 1) for _ in range(size)]
for kind in ('histogram', 'dotplot', 'boxplot', 'individual', 'interval'):
    for shared in (True, False):
        roles = {'color': COLOR, 'panel': PANEL} | ({} if kind == 'histogram' else {'x': X})
        run(f'Two columns by every role, a {kind}' + ('' if shared else ' on free scales'), kind, [VALUES, SKEWED], [2, 1], shared=shared, **roles)
for statistic in ('count', 'mean', 'median', 'sum', 'stdev', 'minimum', 'maximum'):
    run(f'Bars of the {statistic}', 'bar', [VALUES], [2], x=X, color=COLOR, statistic=statistic)
run('A map of medians on free scales', 'map', [VALUES], [2], x=X, color=COLOR, panel=PANEL, statistic='median', shared=False)
run('A map of counts', 'map', [], x=X, color=COLOR, statistic='count')
run('Bars of counts', 'bar', [], x=X, statistic='count')
run('Counts in panels', 'bar', [], x=X, panel=PANEL, statistic='count')
run('Points by color and panel', 'scatter', [VALUES, SKEWED], [2, 1], across=ACROSS, color=COLOR, panel=PANEL)
run('Points with a size', 'scatter', [VALUES], [2], across=ACROSS, size=WEIGHT)
run('Two columns laid end to end as lines', 'series', [VALUES], [2], color=[k // 75 for k in range(size)], span=75)
many = [rng.randrange(30) for _ in range(size)]
run('More panels than a picture holds', 'boxplot', [VALUES, SKEWED], [2, 1], panel=many)
few = [0, 0, 1, 2, 2, 2]
run('Levels of one value and of no spread', 'boxplot', [[1.5, 2.5, 4.0, 3.0, 3.0, 3.0]], [1], x=few)
run('Points on a line', 'scatter', [[1.0, 2.0, 3.0, 4.0]], [0], across=[2.0, 4.0, 6.0, 8.0])
run('Values a billion off', 'interval', [[1e9 + round(rng.gauss(0, 1), 3) for _ in range(40)]], [3], x=[k % 4 for k in range(40)])
run('Points a billion off', 'scatter', [[1e9 + round(rng.gauss(0, 1) + k / 40, 3) for k in range(40)]], [3], across=[1e9 + k / 8 for k in range(40)], color=[k % 2 for k in range(40)])

# A line for each case.
line = lambda case: json.dumps(case, ensure_ascii=False, allow_nan=False, separators=(',', ':'))
sys.stdout.write('{"cases": [\n' + ',\n'.join(map(line, CASES)) + '\n]}\n')
