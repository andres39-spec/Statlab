"""
Reference values for StatLab's Stat › ANOVA › Main effects plot and
Interaction plot (crates/statlab-engine/src/factor_plots.rs).

Both plots draw means of the data, so every value here is exact: each
double is read as the fraction it is, each mean is worked out in fractions
and rounded once, and the spreads, effects and departures are worked out in
fractions from those rounded means, the ones the plots draw, and rounded
once more.

- The rows used are those where the response and every factor have a value.
- Main effects: the mean of the response at each level of each factor, the
  overall mean (the plot's reference line), and each factor's spread, its
  largest level mean less its smallest.
- Interaction: for each pair of factors (A, B), the mean at each A × B
  cell; with every cell filled, the departure from parallel lines, the
  largest |ȳᵢⱼ − ȳᵢ. − ȳ.ⱼ + ȳ..| over the cells, where ȳᵢ., ȳ.ⱼ and ȳ.. are
  plain averages of the cell means (so that the measure does not depend on
  how many rows each cell has); and for two levels each, the interaction
  effect [(ȳ₂₂ − ȳ₁₂) − (ȳ₂₁ − ȳ₁₁)]/2, half the change in A's effect
  between B's levels (Montgomery, Design and Analysis of Experiments, 8th
  ed., section 6.2).
- Balanced: every combination of every factor's levels holds the same
  number of rows, as a full factorial with replicates does.

The spot welding experiment is the Learn articles' 2³ factorial with two
replicates (content/learn/en/main-effects-plot.md and interaction-plot.md);
the values they print are checked here.

Run: python3 scripts/references/factorPlots.py > src/analyses/references/factor-plots.json
"""

import itertools
import json
import math
import sys
from fractions import Fraction

DATASETS = {}
CASES = []


def welding():
    combos = [
        (8, 10, 2.5, 5.58, 5.60),
        (8, 10, 3.5, 5.06, 5.05),
        (8, 16, 2.5, 5.58, 5.83),
        (8, 16, 3.5, 4.81, 5.19),
        (10, 10, 2.5, 6.57, 6.19),
        (10, 10, 3.5, 6.06, 5.71),
        (10, 16, 2.5, 7.29, 7.43),
        (10, 16, 3.5, 7.09, 6.93),
    ]
    rows = [(c, t, f, y) for c, t, f, y1, y2 in combos for y in (y1, y2)]
    levels = [sorted({row[i] for row in rows}) for i in range(3)]
    return {
        'responses': [[row[3] for row in rows]],
        'factors': [{'levels': len(levels[i]), 'of': [levels[i].index(row[i]) for row in rows]} for i in range(3)],
    }


DATASETS['welding'] = welding()

# Three levels by two, unbalanced, with missing values: a missing response, a missing factor, a
# row with nothing, and the cell (level 2, level 1) empty for the second response.
DATASETS['uneven'] = {
    'responses': [
        [12.1, 11.4, None, 13.0, 12.6, 9.8, 10.4, 10.1, 14.2, 13.7, 13.9, 15.0, 12.2, None],
        [3.25, 3.5, 2.75, None, 4.0, 4.25, 3.0, 3.5, None, None, 5.5, 5.25, 4.75, None],
    ],
    'factors': [
        {'levels': 3, 'of': [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, None, None]},
        {'levels': 2, 'of': [0, 1, 0, 1, 0, 1, 1, 1, 0, 0, 1, 1, 0, None]},
    ],
}

# Values near 10¹⁵ that differ in their last few digits: the means must keep them.
DATASETS['large'] = {
    'responses': [[1e15 + d for d in (0.125, 0.375, 1.5, 2.25, 0.5, 0.25, 3.0, 2.875)]],
    'factors': [
        {'levels': 2, 'of': [0, 0, 0, 0, 1, 1, 1, 1]},
        {'levels': 2, 'of': [0, 1, 0, 1, 0, 1, 0, 1]},
    ],
}

# One factor, and a factor of one level.
DATASETS['single'] = {
    'responses': [[4.0, 4.5, 5.0, 6.0, 6.5, 7.0]],
    'factors': [{'levels': 3, 'of': [0, 0, 1, 1, 2, 2]}],
}
DATASETS['oneLevel'] = {
    'responses': [[1.5, 2.5, 3.5, 4.5]],
    'factors': [{'levels': 1, 'of': [0, 0, 0, 0]}, {'levels': 2, 'of': [0, 1, 0, 1]}],
}

# Three factors of three, two and four levels, every cell filled but unequal counts.
DATASETS['threeWay'] = {
    'responses': [[
        20.1, 21.4, 19.8, 22.6, 23.9, 24.4, 18.7, 19.9, 25.5, 26.1, 20.3, 21.0,
        22.2, 23.5, 24.8, 19.4, 20.6, 27.2, 21.9, 22.4, 23.1, 24.0, 18.2, 25.9,
    ]],
    'factors': [
        {'levels': 3, 'of': [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2]},
        {'levels': 2, 'of': [0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1]},
        {'levels': 4, 'of': [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3]},
    ],
}


def exact(x):
    return Fraction(x)


def rounded(q):
    return None if q is None else float(q)


def mean(values):
    """The mean, rounded to a double and read back as the fraction it is."""
    return Fraction(float(sum(values, Fraction(0)) / len(values))) if values else None


def factor_plots(data):
    """Everything both plots report, for every response."""
    factors = data['factors']
    out = []
    for response in data['responses']:
        length = max([len(response)] + [len(f['of']) for f in factors])
        at = lambda column, i: column[i] if i < len(column) else None
        used, seen = [], 0
        for i in range(length):
            y = at(response, i)
            keys = [at(f['of'], i) for f in factors]
            if y is not None or any(key is not None for key in keys):
                seen += 1
            if y is not None and all(key is not None for key in keys):
                used.append((exact(y), keys))
        overall = mean([y for y, _ in used])
        main = []
        for j, factor in enumerate(factors):
            groups = [[y for y, keys in used if keys[j] == level] for level in range(factor['levels'])]
            means = [mean(group) for group in groups]
            present = [m for m in means if m is not None]
            main.append({
                'means': [rounded(m) for m in means],
                'counts': [len(group) for group in groups],
                'spread': rounded(max(present) - min(present)) if present else None,
            })
        pairs = []
        for a, b in itertools.combinations(range(len(factors)), 2):
            la, lb = factors[a]['levels'], factors[b]['levels']
            cells = [[[y for y, keys in used if keys[a] == i and keys[b] == j] for j in range(lb)] for i in range(la)]
            means = [[mean(cell) for cell in row] for row in cells]
            full = all(m is not None for row in means for m in row)
            effect = departure = None
            if full:
                rows = [sum(row, Fraction(0)) / lb for row in means]
                cols = [sum((means[i][j] for i in range(la)), Fraction(0)) / la for j in range(lb)]
                grand = sum(rows, Fraction(0)) / la
                departure = rounded(max(abs(means[i][j] - rows[i] - cols[j] + grand) for i in range(la) for j in range(lb)))
                if la == 2 and lb == 2:
                    effect = rounded(((means[1][1] - means[0][1]) - (means[1][0] - means[0][0])) / 2)
            pairs.append({
                'first': a,
                'second': b,
                'means': [[rounded(m) for m in row] for row in means],
                'counts': [[len(cell) for cell in row] for row in cells],
                'effect': effect,
                'departure': departure,
            })
        counts = {}
        for _, keys in used:
            counts[tuple(keys)] = counts.get(tuple(keys), 0) + 1
        combinations = math.prod(f['levels'] for f in factors)
        balanced = len(counts) == combinations and len(set(counts.values())) == 1
        out.append({
            'N': len(used),
            'missing': seen - len(used),
            'mean': rounded(overall),
            'balanced': balanced,
            'factors': main,
            'pairs': pairs,
        })
    return out


def run(name, dataset):
    result = factor_plots(DATASETS[dataset])
    CASES.append({'name': name, 'dataset': dataset, 'expected': result})
    return result


# The Learn articles' spot welding experiment: the means and effects they print.
weld = run('Spot welding, a 2³ factorial with two replicates', 'welding')[0]
printed = lambda value, shown, places: abs(value - shown) <= 0.5 * 10 ** -places + 1e-12
assert weld['N'] == 16 and weld['balanced'] and printed(weld['mean'], 5.998, 3), weld
for factor, (low, high, effect) in zip(weld['factors'], [(5.338, 6.659, 1.321), (5.728, 6.269, 0.541), (6.259, 5.738, -0.521)]):
    assert printed(factor['means'][0], low, 3) and printed(factor['means'][1], high, 3), factor
    assert printed(factor['means'][1] - factor['means'][0], effect, 3) and factor['counts'] == [8, 8], factor
current_time, current_force, time_force = weld['pairs']
assert [[round(m, 4) for m in row] for row in current_time['means']] == [[5.3225, 5.3525], [6.1325, 7.185]], current_time
assert printed(current_time['effect'], 0.511, 3), current_time
assert [[round(m, 4) for m in row] for row in current_force['means']] == [[5.6475, 5.0275], [6.87, 6.4475]], current_force
assert printed(current_force['effect'], 0.099, 3), current_force
# With two levels each the departure from parallel lines is half the interaction effect.
assert all(abs(pair['departure'] - abs(pair['effect']) / 2) < 1e-15 for pair in weld['pairs']), weld['pairs']

uneven = run('Three levels by two, unbalanced, with missing values', 'uneven')
assert uneven[0]['N'] == 11 and uneven[0]['missing'] == 2 and not uneven[0]['balanced'], uneven[0]
assert uneven[1]['pairs'][0]['means'][2][1] is not None and uneven[1]['pairs'][0]['counts'][2][0] == 0, uneven[1]
assert uneven[1]['pairs'][0]['departure'] is None and uneven[1]['pairs'][0]['effect'] is None, uneven[1]
large = run('Values near 1e15', 'large')[0]
assert large['factors'][0]['means'] == [1e15 + 1.0625, 1e15 + 1.65625], large
run('One factor', 'single')
run('A factor of one level', 'oneLevel')
three = run('Three factors, every cell filled, unequal counts', 'threeWay')[0]
assert not three['balanced'] and all(pair['departure'] is not None for pair in three['pairs']), three

json.dump({'datasets': DATASETS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
