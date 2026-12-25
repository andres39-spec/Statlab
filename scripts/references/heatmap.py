"""
Reference values for StatLab's Graph › Advanced › Heatmap
(crates/statlab-engine/src/heatmap.rs).

Every cell's statistic is worked out in exact fractions, each double read as
the fraction it is, and rounded once; the row, column and overall means in
exact fractions of the cells' values as they are drawn (doubles).

- Order: as given, by mean (the highest first), or by average linkage, here
  from its definition: the two clusters whose members lie closest on average
  join, a tie within 1e-12 of the largest distance going to the lowest pair;
  the distances are √(p/shared·Σ(a − b)²) over the cells both lines have, by
  mpmath at 40 digits. The dendrogram is drawn with the cluster that holds the
  smaller number on the left.
- The color bands: a sequential scale's breaks are the multiples of the first
  round step (1, 2, 2.5, 5 times a power of 10, rising) that puts at most 6 of
  them strictly between the ends; a diverging one's are c ± s(k − ½), k from 1
  to 4, for the first round step s with 4.5 s at or past the farther end,
  those short of that end. Each is decided in exact fractions.

The Learn article's stamping presses (content/learn/en/heatmap.md) are worked
as they are, and the numbers it prints are checked here.

Run: python3 scripts/references/heatmap.py > src/analyses/references/heatmap.json
"""

import json
import math
import random
import sys
from fractions import Fraction

from mpmath import mp, mpf

mp.dps = 40
CASES = []


def quantile(ordered, p):
    n = len(ordered)
    rank = (n + 1) * p
    if rank <= 1:
        return ordered[0]
    if rank >= n:
        return ordered[-1]
    k = math.floor(rank)
    return ordered[k - 1] + (rank - k) * (ordered[k] - ordered[k - 1])


def root(fraction):
    return mp.sqrt(mpf(fraction.numerator) / fraction.denominator)


def mean(values):
    values = [Fraction(v) for v in values if v is not None]
    return float(sum(values) / len(values)) if values else None


def statistic_of(kind, values):
    data = sorted(map(Fraction, values))
    n = len(data)
    if kind == 'count':
        return float(n)
    if n == 0:
        return None
    if kind == 'stdev':
        if n < 2:
            return None
        m = sum(data) / n
        return float(root(sum((v - m) ** 2 for v in data) / (n - 1)))
    return float({'mean': sum(data) / n, 'median': quantile(data, Fraction(1, 2)), 'sum': sum(data),
                  'minimum': data[0], 'maximum': data[-1]}[kind])


def clustered(lines):
    n = len(lines)
    if n < 3:
        return list(range(n))
    d = {}
    for i in range(n):
        for j in range(i + 1, n):
            shared = [(Fraction(a) - Fraction(b)) ** 2 for a, b in zip(lines[i], lines[j]) if a is not None and b is not None]
            d[i, j] = root(sum(shared) * Fraction(len(lines[i]), len(shared))) if shared else None
    farthest = max((v for v in d.values() if v is not None), default=mpf(0))
    d = {pair: farthest if v is None else v for pair, v in d.items()}
    # Each cluster by its smallest member: its members in the order drawn.
    clusters = {i: [i] for i in range(n)}
    while len(clusters) > 1:
        names = sorted(clusters)
        apart = {(a, b): mp.fsum(d[min(i, j), max(i, j)] for i in clusters[a] for j in clusters[b]) / (len(clusters[a]) * len(clusters[b]))
                 for a in names for b in names if a < b}
        nearest = min(apart.values())
        a, b = min(pair for pair, v in apart.items() if v <= nearest + mpf('1e-12') * farthest)
        clusters[a] += clusters.pop(b)
    return clusters[0]


def ordered(how, means, lines):
    if how == 'mean':
        return sorted(range(len(means)), key=lambda i: (means[i] is None, 0 if means[i] is None else -means[i], i))
    return clustered(lines) if how == 'cluster' else list(range(len(means)))


def round_steps(size):
    e = math.floor(math.log10(size)) - 5
    while True:
        for c in (Fraction(1), Fraction(2), Fraction(5, 2), Fraction(5)):
            yield c * Fraction(10) ** e
        e += 1


def sequential(low, high):
    low, high = Fraction(low), Fraction(high)
    if low >= high:
        return []
    for step in round_steps(float(high - low)):
        first, last = math.floor(low / step) + 1, math.ceil(high / step) - 1
        if last - first + 1 <= 6:
            return [float(k * step) for k in range(first, last + 1)]


def diverging(center, half):
    if half == 0:
        return []
    for step in round_steps(half):
        if Fraction(half) <= step * Fraction(9, 2):
            arm = [float(step * Fraction(2 * k - 1, 2)) for k in range(1, 5)]
            arm = [at for at in arm if at < half]
            return [center - at for at in reversed(arm)] + [center + at for at in arm]


def heatmap(rows, columns, values, statistic, row_order, column_order, center, low, high):
    cells, n, missing = {}, 0, 0
    for i, j, v in zip(rows, columns, values or [None] * len(rows)):
        if i is None or j is None or (values and v is None):
            missing += any(x is not None for x in (i, j, v))
            continue
        cells.setdefault((i, j), []).append(v)
        n += 1
    row_levels, column_levels = sorted({i for i, _ in cells}), sorted({j for _, j in cells})
    held = lambda i, j: cells.get((i, j), [])
    value = lambda i, j: statistic_of(statistic, held(i, j)) if values else float(len(held(i, j)))
    table = [[value(i, j) for j in column_levels] for i in row_levels]
    across = [list(column) for column in zip(*table)]
    row_places = ordered(row_order, [mean(line) for line in table], table)
    column_places = ordered(column_order, [mean(line) for line in across], across)
    drawn = [[table[i][j] for j in column_places] for i in row_places]
    row_names, column_names = [row_levels[i] for i in row_places], [column_levels[j] for j in column_places]
    counts = [[len(held(i, j)) for j in column_names] for i in row_names]
    present = [v for line in drawn for v in line if v is not None]
    places = [(i, j) for i in range(len(drawn)) for j in range(len(drawn[0])) if drawn[i][j] is not None]

    def extreme(sign):
        i, j = min(places, key=lambda at: -sign * drawn[at[0]][at[1]])
        top = drawn[i][j]
        return {'row': row_names[i], 'column': column_names[j], 'value': top, 'count': counts[i][j], 'ties': present.count(top),
                'rowRest': mean([v for k, v in enumerate(drawn[i]) if k != j]),
                'columnRest': mean([line[j] for k, line in enumerate(drawn) if k != i])}

    bottom, top = min(present) if low is None else low, max(present) if high is None else high
    if center is None:
        breaks = sequential(bottom, top)
    else:
        breaks = diverging(center, max(abs(top - center), abs(bottom - center)))
    resting = lambda most: sum(1 for i, j in places if 1 <= counts[i][j] <= most) if values else 0
    return {
        'N': n, 'missing': missing, 'rows': row_names, 'columns': column_names, 'values': drawn, 'counts': counts,
        'rowMeans': [mean(line) for line in drawn], 'columnMeans': [mean(line) for line in zip(*drawn)], 'grand': mean(present),
        'highest': extreme(1), 'lowest': extreme(-1), 'filled': len(present), 'empty': len(drawn) * len(drawn[0]) - len(present),
        'few': resting(4), 'single': resting(1), 'breaks': breaks,
        'below': sum(low is not None and v < low for v in present), 'above': sum(high is not None and v > high for v in present),
    }


def run(name, rows, columns, values, statistic='mean', rowOrder='given', columnOrder='given', center=None, low=None, high=None):
    size = lambda of: max(v for v in of if v is not None) + 1
    result = heatmap(rows, columns, values, statistic, rowOrder, columnOrder, center, low, high)
    CASES.append({'name': name, 'input': {
        'rows': {'levels': size(rows), 'of': rows}, 'columns': {'levels': size(columns), 'of': columns}, 'values': values,
        'statistic': statistic, 'rowOrder': rowOrder, 'columnOrder': columnOrder, 'center': center, 'low': low, 'high': high,
    }, 'expected': result})
    return result


# The Learn article's stamping presses: rejects per 1,000 by press and weekday.
PRESSES = [[4.2, 3.1, 2.8, 2.6, 2.3, 3.0], [3.9, 3.1, 3.3, 3.4, 3.0, 4.9], [8.4, 3.5, 3.0, 2.6, 3.3, 2.8], [4.2, 3.2, 3.6, 3.6, 2.9, 3.0]]
press = [i for i in range(4) for _ in range(6)]
day = [j for _ in range(4) for j in range(6)]
rejects = [v for line in PRESSES for v in line]
article = run('The stamping presses', press, day, rejects, low=2, high=9)
assert [f'{v:.2f}' for v in article['rowMeans']] == ['3.00', '3.60', '3.93', '3.42'], article['rowMeans']
# The Monday mean is exactly 5.175 on paper; the article rounds it up.
assert abs(article['columnMeans'][0] - 5.175) < 1e-12
assert [f'{v:.2f}' for v in article['columnMeans'][3:5]] == ['3.05', '2.88'] or abs(article['columnMeans'][4] - 2.875) < 1e-12
assert f"{article['grand']:.2f}" == '3.49'
assert (article['highest']['row'], article['highest']['column'], f"{article['highest']['rowRest']:.2f}") == (2, 0, '3.04')
assert article['breaks'] == [3, 4, 5, 6, 7, 8]
rest = [f'{sum(map(Fraction, line[1:])) / 5:.2f}' for line in ([Fraction(repr(v)) for v in row] for row in PRESSES)]
assert rest == ['2.76', '3.54', '3.04', '3.26'], rest
run('The presses by mean', press, day, rejects, rowOrder='mean', columnOrder='mean')
run('The presses clustered', press, day, rejects, rowOrder='cluster', columnOrder='cluster')
run('The presses about 3.5', press, day, rejects, center=3.5)
run('The presses about 3.5, capped', press, day, rejects, center=3.5, low=2.5, high=5)

rng = random.Random(20261226)
size = 220
rows = [rng.randrange(9) if rng.random() > 0.05 else None for _ in range(size)]
rows = [None if v == 4 else v for v in rows]
columns = [rng.randrange(7) if rng.random() > 0.05 else None for _ in range(size)]
rows = [0 if j == 3 and i in (1, 2, 5) else i for i, j in zip(rows, columns)]
values = [round(rng.gauss(10 + (i or 0) % 3 * 2, 1.5), 3) if rng.random() > 0.08 else None for i in rows]
for statistic in ('mean', 'median', 'sum', 'count', 'minimum', 'maximum', 'stdev'):
    run(f'Seeded rows, by {statistic}', rows, columns, values, statistic, rowOrder='cluster', columnOrder='mean')
counts = run('Counts of rows', rows, columns, None, 'count', rowOrder='mean', columnOrder='cluster')
assert counts['empty'] == 0 and any(0 in line for line in counts['counts'])
few = [(i, j) for i in range(6) for j in range(5) if (i + 2 * j) % 4]
run('A table with gaps, clustered', [i for i, _ in few], [j for _, j in few], [round(rng.gauss(0, 1), 4) for _ in few],
    rowOrder='cluster', columnOrder='cluster', center=0)
# Blocks along the diagonal: lines that share no cell.
blocks = [(i, j) for i in range(6) for j in range(6) if i // 2 == j // 2]
run('Lines that share no cell', [i for i, _ in blocks], [j for _, j in blocks], [float(k % 5) for k in range(len(blocks))],
    rowOrder='cluster', columnOrder='cluster')
run('One value everywhere', [0, 0, 1, 1], [0, 1, 0, 1], [4.25] * 4, rowOrder='cluster')
run('One value everywhere, about it', [0, 0, 1, 1], [0, 1, 0, 1], [4.25] * 4, center=4.25)
run('One cell', [0, 0], [0, 0], [1.0, 2.0])
run('Values a billion off', [k % 5 for k in range(60)], [k // 5 % 4 for k in range(60)],
    [1e9 + round(rng.gauss(0, 1), 5) for _ in range(60)], rowOrder='cluster', columnOrder='mean')
run('Values near 1e160', [k % 5 for k in range(60)], [k // 5 % 4 for k in range(60)],
    [rng.gauss(0, 1) * 1e160 for _ in range(60)], rowOrder='cluster', columnOrder='cluster', center=0)
run('Values near 1e-170', [k % 5 for k in range(60)], [k // 5 % 4 for k in range(60)],
    [rng.gauss(5, 1) * 1e-170 for _ in range(60)], rowOrder='cluster', columnOrder='cluster')

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
