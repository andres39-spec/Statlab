"""
Reference values for StatLab's Stat › Tables › Tabulated statistics
(crates/statlab-engine/src/tabulated.rs).

Every statistic is worked out in exact fractions, each double read as the
fraction it is, and rounded once; the standard deviation's square root by
mpmath at 50 digits.

- The rows used have a level of every factor; a level with none is left out.
- For each variable, layer, row and column, and for every margin from all of
  its own rows: the count of values, the missing ones, the sum, the mean, the
  standard deviation and variance with n − 1, the smallest and largest value,
  the quartiles at rank (n + 1)p with the ends held at the extremes, and the
  counts' percents of the row, of the column and of the layer.

The Learn article's coating thickness (content/learn/en/tabulated-statistics.md,
the graph builder article's 24 panels) is worked as it is, and the numbers it
prints are checked here.

Run: python3 scripts/references/tabulated.py > src/analyses/references/tabulated.json
"""

import json
import math
import random
import sys
from fractions import Fraction

from mpmath import mp, mpf

mp.dps = 50
STATISTICS = ['count', 'missing', 'sum', 'mean', 'stdev', 'variance', 'minimum', 'q1', 'median', 'q3', 'maximum',
              'rowPercent', 'columnPercent', 'totalPercent']
DATASETS = {}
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


def share(part, whole):
    return float(Fraction(100 * part, whole)) if whole else None


def cell(values, row, column, layer):
    """The statistics of a cell's values (None for a missing one), with the counts of its margins."""
    data = sorted(Fraction(v) for v in values if v is not None)
    n = len(data)
    out = [n, len(values) - n]
    if n:
        total = sum(data)
        mean = total / n
        out += [float(total), float(mean)]
        if n > 1:
            variance = sum((v - mean) ** 2 for v in data) / (n - 1)
            out += [float(mp.sqrt(mpf(variance.numerator) / variance.denominator)), float(variance)]
        else:
            out += [None, None]
        out += [float(v) for v in (data[0], quantile(data, Fraction(1, 4)), quantile(data, Fraction(1, 2)),
                                   quantile(data, Fraction(3, 4)), data[-1])]
    else:
        out += [None] * 9
    present = lambda vs: sum(v is not None for v in vs)
    return out + [share(n, present(row)), share(n, present(column)), share(n, present(layer))]


def tabulate(factors, variables):
    rows = range(max(map(len, factors)))
    used = [k for k in rows if all(f[k] is not None for f in factors)]
    missing = sum(1 for k in rows if k not in used and (any(f[k] is not None for f in factors)
                                                        or any(v[k] is not None for v in variables)))
    levels = [sorted({f[k] for k in used}) for f in factors]
    # A margin is every level: None.
    axes = [levels[f] + [None] if f < len(factors) else [None] for f in range(3)]

    def held(variable, i, j, l):
        wanted = [i, j, l]
        return [variable[k] for k in used
                if all(wanted[f] is None or factors[f][k] == wanted[f] for f in range(len(factors)))]

    cells = [[[[cell(held(v, i, j, l), held(v, i, None, l), held(v, None, j, l), held(v, None, None, l))
                for j in axes[1]] for i in axes[0]] for l in axes[2]] for v in variables]
    return {'N': len(used), 'missing': missing, 'levels': levels, 'cells': cells}


def run(name, factors, variables):
    levels = [max((v for v in f if v is not None), default=-1) + 1 for f in factors]
    result = tabulate(factors, variables)
    CASES.append({'name': name, 'factors': [{'levels': n, 'of': f} for n, f in zip(levels, factors)],
                  'variables': variables, 'expected': result})
    return result


# The graph builder article's coating line: 4 panels for each of two lines and three shifts.
THICKNESS = [51.7, 49.8, 50.2, 52.1, 52.2, 51.0, 51.9, 50.7, 50.4, 51.2, 50.8, 50.9,
             52.0, 53.1, 54.5, 51.2, 53.6, 53.3, 53.2, 51.3, 55.4, 55.5, 57.1, 54.5]
OVEN = [182.8, 181.9, 182.6, 183.4, 183.2, 182.4, 181.5, 181.1, 180.9, 181.5, 181.6, 181.1,
        184.0, 188.0, 185.9, 184.5, 185.4, 189.1, 186.9, 185.1, 187.5, 186.4, 188.8, 184.3]
LINE = [0] * 12 + [1] * 12
SHIFT = [k // 4 % 3 for k in range(24)]
article = run('The coating thickness and oven temperature by line and shift', [LINE, SHIFT], [THICKNESS, OVEN])


def shown(result, variable, statistic, digits):
    """A statistic of every cell as StatLab prints it, a tie rounded up."""
    k = STATISTICS.index(statistic)
    rounded = lambda v: math.floor(Fraction(v) * 10 ** digits + Fraction(1, 2)) / 10 ** digits
    return [[f'{rounded(line[k]):.{digits}f}' for line in row] for row in result['cells'][variable][-1]]


assert shown(article, 0, 'mean', 2) == [['50.95', '51.45', '50.83', '51.08'], ['52.70', '52.85', '55.63', '53.73'],
                                        ['51.83', '52.15', '53.23', '52.40']], shown(article, 0, 'mean', 2)
assert [row[-1] for row in shown(article, 0, 'stdev', 2)] == ['0.77', '1.77', '1.90'], shown(article, 0, 'stdev', 4)
assert [row[-1] for row in shown(article, 1, 'mean', 1)] == ['182.0', '186.3', '184.2']
assert (shown(article, 0, 'minimum', 1)[-1][-1], shown(article, 0, 'maximum', 1)[-1][-1]) == ('49.8', '57.1')

run('One factor', [SHIFT], [THICKNESS])

rng = random.Random(20261225)
size = 160
factors = [[rng.randrange(n) if rng.random() > 0.04 else None for _ in range(size)] for n in (4, 3, 3)]
# A level with no rows, and a cell with none.
factors[0] = [None if v == 2 else v for v in factors[0]]
factors[1] = [2 if a == 1 and b == 0 else b for a, b in zip(*factors[:2])]
values = [round(rng.gauss(50, 8), 2) if rng.random() > 0.1 else None for _ in range(size)]
skewed = [round(rng.expovariate(0.1), 4) if rng.random() > 0.3 else None for _ in range(size)]
run('Three factors with missing values', factors, [values, skewed])
run('Two of them', factors[:2], [values])
pairs = [rng.randrange(5) for _ in range(40)]
run('Values a billion off', [pairs, [k % 2 for k in range(40)]],
    [[1e9 + round(rng.gauss(0, 1), 6) for _ in range(40)]])
run('Values near 1e150 and 1e-160', [pairs], [[rng.gauss(0, 1) * 1e150 for _ in range(40)],
                                               [rng.gauss(3, 1) * 1e-160 for _ in range(40)]])
run('Single values and an empty variable', [[0, 1, 2], [0, 0, 1]], [[1.5, None, -2.25], [None, None, None]])

json.dump({'statistics': STATISTICS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
