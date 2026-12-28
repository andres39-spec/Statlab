"""
Reference values for StatLab's Stat › Quality Tools › Gage study › Expanded
gage R&R (crates/statlab-engine/src/gage_expanded.rs).

Every case is worked out in Python's exact fractions from the definitions (the
readings are the doubles the engine takes, each an exact fraction), and only
the last steps, square roots and the F distribution's tails, are taken by
mpmath at 40 digits:

- Each factor is coded (1, 0, -1) within each combination of the factors it is
  nested in, a term's columns are the products of its factors', and a column
  that the ones before it already give is left out. The columns are made
  orthogonal one by one (Gram and Schmidt, exactly), where the engine solves
  the normal equations.
- A term's adjusted sum of squares is what the fit gains when its columns come
  last: with u₁ … u_m its columns made orthogonal to every other term's and to
  each other, SS(v) = Σ (uᵀv)²/(uᵀu).
- Hartley's synthesis gives the expected mean squares: the coefficient of a
  random term t in the mean square of s is Σ SSₛ(z)/dfₛ over t's levels, z the
  mark of each level. The model is the unrestricted one: every level of every
  random term is a draw of its own.
- The random terms' mean squares set equal to their expectations and solved
  give the variance components; a negative one counts as 0. A fixed term
  stands for the mean of its squared effects over its combinations.
- F's denominator is the combination of the random terms' mean squares and the
  error's with the term's expectation when the term does nothing; when it is
  more than one mean square, its degrees of freedom are Satterthwaite's,
  (Σ aᵢMSᵢ)²/Σ (aᵢMSᵢ)²/dfᵢ. No test when it is not above 0.
- The interactions with p at least α leave the model unless one that stays
  holds them, and the rest are fitted again.
- %Contribution, %Study Var, %Tolerance, the historical standard deviation and
  the number of distinct categories are the crossed study's (gageRR.py).

Checked here against published and independent results: Montgomery's gauge
study (Design and Analysis of Experiments, 8th ed., Example 13.1: 20 parts, 3
operators, 2 readings; F for the interaction 0.72, and once it is pooled the
components 10.25, 0.0106 and 0.88), gageRR.py's crossed and nested studies,
whose numbers a study with only parts and operators must give, statsmodels'
type III sums of squares on the unbalanced studies, and the Learn article's
dial gauges.

The output is src/analyses/references/gage-expanded.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/gageExpanded.py > src/analyses/references/gage-expanded.json
"""

import itertools
import json
import math
import sys
from fractions import Fraction

import numpy as np
from mpmath import mp, mpf

mp.dps = 40


def number(x):
    if x is None:
        return None
    v = float(mpf(x.numerator) / x.denominator) if isinstance(x, Fraction) else float(x)
    return v if math.isfinite(v) else None


def real(x):
    return mpf(x.numerator) / x.denominator


def f_tail(f, d1, d2):
    """P(F > f)."""
    x = d2 / (d2 + d1 * f)
    return mp.betainc(mpf(d2) / 2, mpf(d1) / 2, 0, x, regularized=True)


def dot(a, b):
    return sum((x * y for x, y in zip(a, b) if x and y), Fraction(0))


def orthogonal(columns, basis):
    """The columns made orthogonal to the basis and to each other, those with nothing left out."""
    added = []
    for column in columns:
        v = [Fraction(x) for x in column]
        for u, size in basis + added:
            share = dot(u, v) / size
            if share:
                v = [x - share * w for x, w in zip(v, u)]
        size = dot(v, v)
        if size:
            # A common factor only makes the fractions longer.
            scale = math.lcm(*(x.denominator for x in v))
            whole = [int(x * scale) for x in v]
            divisor = math.gcd(*whole)
            v = [Fraction(x // divisor) for x in whole]
            added.append((v, dot(v, v)))
    return added


def solve(a, b):
    """a·x = b exactly, by Gauss and Jordan."""
    k = len(b)
    rows = [list(row) + [value] for row, value in zip(a, b)]
    for c in range(k):
        pivot = next(i for i in range(c, k) if rows[i][c])
        rows[c], rows[pivot] = rows[pivot], rows[c]
        lead = rows[c][c]
        rows[c] = [v / lead for v in rows[c]]
        for i in range(k):
            if i != c and rows[i][c]:
                factor = rows[i][c]
                rows[i] = [v - factor * w for v, w in zip(rows[i], rows[c])]
    return [row[k] for row in rows]


def above(factors, f):
    seen, waiting = set(), list(factors[f]['nested'])
    while waiting:
        g = waiting.pop()
        if g not in seen:
            seen.add(g)
            waiting += factors[g]['nested']
    return sorted(seen)


def own_columns(factors, f, n):
    """A factor's columns, (1, 0, -1) within each combination of the factors it is nested in."""
    outer = above(factors, f)
    codes = factors[f]['codes']
    group = [tuple(factors[g]['codes'][i] for g in outer) for i in range(n)]
    columns = []
    for each in sorted(set(group)):
        levels = sorted({codes[i] for i in range(n) if group[i] == each})
        for level in levels[:-1]:
            columns.append([0 if group[i] != each else 1 if codes[i] == level else -1 if codes[i] == levels[-1] else 0 for i in range(n)])
    return columns


def term_columns(factors, term, n):
    columns = [[1] * n]
    for f in term:
        columns = [[a * b for a, b in zip(x, z)] for x in columns for z in own_columns(factors, f, n)]
    return [c for c in columns if any(c)]


def inside(factors, term):
    return sorted({g for f in term for g in [f, *above(factors, f)]})


def marks(factors, term, n):
    """The levels of a term, each as the rows that have it."""
    cells = {}
    for i in range(n):
        cells.setdefault(tuple(factors[f]['codes'][i] for f in inside(factors, term)), []).append(i)
    return [cells[key] for key in sorted(cells)]


def table(y, factors, terms):
    n = len(y)
    random = [any(factors[f]['random'] for f in inside(factors, term)) for term in terms]
    columns = [term_columns(factors, term, n) for term in terms]
    one = [1] * n
    # The columns kept: those the ones before them do not give.
    basis, kept = orthogonal([one], []), []
    for each in columns:
        mine = []
        for column in each:
            added = orthogonal([column], basis)
            if added:
                basis += added
                mine.append(column)
        kept.append(mine)
    mean = sum(y, Fraction(0)) / n
    centred = [v - mean for v in y]
    total = dot(centred, centred)
    error = total - sum((dot(u, centred) ** 2 / size for u, size in basis), Fraction(0))
    error_df = n - len(basis)
    df, ss, expected, effects = [], [], [], []
    # The coefficients, for the fixed terms' effects.
    flat = [one] + [c for each in kept for c in each]
    gram = [[Fraction(sum(a * b for a, b in zip(x, z))) for z in flat] for x in flat]
    b = solve(gram, [sum((v * x for v, x in zip(centred, c) if x), Fraction(0)) for c in flat]) if not all(random) else None
    at = 1
    for s, term in enumerate(terms):
        others = orthogonal([one] + [c for r, each in enumerate(kept) if r != s for c in each], [])
        mine = orthogonal(kept[s], others)
        assert len(mine) == len(kept[s])
        df.append(len(mine))
        ss.append(sum((dot(u, centred) ** 2 / size for u, size in mine), Fraction(0)))
        row = []
        for t, other in enumerate(terms):
            if not random[t]:
                row.append(Fraction(0))
                continue
            row.append(sum((sum((u[i] for i in level), Fraction(0)) ** 2 / size for level in marks(factors, other, n) for u, size in mine), Fraction(0)) / len(mine))
        expected.append(row)
        width = len(kept[s])
        if random[s]:
            effects.append(None)
        else:
            cells = [level[0] for level in marks(factors, term, n)]
            each = [sum((b[at + k] * kept[s][k][i] for k in range(width)), Fraction(0)) for i in cells]
            effects.append(sum((e * e for e in each), Fraction(0)) / len(each))
        at += width
    ms_error = error / error_df
    places = [s for s in range(len(terms)) if random[s]]
    ms = [v / d for v, d in zip(ss, df)]
    found = solve([[expected[s][t] for t in places] for s in places], [ms[s] - ms_error for s in places])
    variances = list(effects)
    for s, v in zip(places, found):
        variances[s] = v
    rows = []
    for s in range(len(terms)):
        aim = [Fraction(0) if t == s else expected[s][t] for t in places]
        weights = solve([[expected[r][t] for r in places] for t in places], aim)
        over = [(w * ms[t], df[t]) for w, t in zip(weights, places) if w] + ([((1 - sum(weights)) * ms_error, error_df)] if sum(weights) != 1 else [])
        exact = len(over) == 1 and all(w in (0, 1) for w in weights)
        under = sum((v for v, _ in over), Fraction(0))
        f = den = p = None
        if under > 0:
            f = ms[s] / under
            den = Fraction(over[0][1]) if exact else under**2 / sum((v * v / d for v, d in over), Fraction(0))
            p = f_tail(real(f), df[s], real(den))
        rows.append({'df': df[s], 'ss': ss[s], 'ms': ms[s], 'f': f, 'denDf': den, 'exact': exact, 'p': p,
                     'expected': [[t, expected[s][t]] for t in places if expected[s][t]], 'fixed': not random[s]})
    return {'rows': rows, 'error': error, 'errorDf': error_df, 'total': total, 'variances': variances, 'msError': ms_error}


def analyze(inp):
    y = [Fraction(v) for v in inp['y']]
    n, factors, terms = len(y), inp['factors'], inp['terms']
    full = table(y, factors, terms)
    # The error of readings that repeat exactly is 0, and every test over it is left out.
    alpha = mpf(inp['alpha'])
    telling = [t for t, row in enumerate(full['rows']) if len(terms[t]) > 1 and (row['p'] is None or row['p'] < alpha)]
    kept = [t for t, term in enumerate(terms) if len(term) == 1 or any(set(term) <= set(terms[s]) for s in telling)]
    used = full if len(kept) == len(terms) else table(y, factors, [terms[t] for t in kept])

    def shown(each, places):
        rows = [{'term': places[s], 'df': row['df'], 'ss': number(row['ss']), 'ms': number(row['ms']), 'f': number(row['f']), 'denDf': number(row['denDf']),
                 'exact': row['exact'], 'p': number(row['p']), 'expected': [[places[t], number(c)] for t, c in row['expected']], 'fixed': row['fixed']}
                for s, row in enumerate(each['rows'])]
        rows.append({'source': 'repeatability', 'df': each['errorDf'], 'ss': number(each['error']), 'ms': number(each['msError'])})
        rows.append({'source': 'total', 'df': n - 1, 'ss': number(each['total'])})
        return rows

    process = [set(terms[t]) <= {inp['part'], *inp['process']} for t in kept]
    variances = [max(v, Fraction(0)) for v in used['variances']]
    repeat = used['msError']
    reprod = sum((v for v, own in zip(variances, process) if not own), Fraction(0))
    part = sum((v for v, own in zip(variances, process) if own), Fraction(0))
    gage = repeat + reprod
    mean = sum(y, Fraction(0)) / n
    h = inp['historical']
    historical = h is not None and Fraction(h) ** 2 >= gage
    total = Fraction(h) ** 2 if historical else gage + part
    if historical:
        part = total - gage
    lower, upper, width = (None if inp[key] is None else Fraction(inp[key]) for key in ('lower', 'upper', 'tolerance'))
    if lower is not None and upper is not None:
        width = upper - lower
    elif lower is not None or upper is not None:
        width = 2 * abs((lower if lower is not None else upper) - mean)
    k = mpf(inp['multiplier'])

    def line(variance):
        sd = mp.sqrt(real(variance))
        return {'variance': number(variance), 'contribution': number(100 * variance / total), 'stdev': number(sd), 'study': number(k * sd),
                'studyPercent': number(100 * sd / mp.sqrt(real(total))), 'tolerancePercent': None if not width else number(100 * k * sd / real(width))}

    components = [{'source': 'gage', **line(gage)}, {'source': 'repeatability', **line(repeat)}]
    if not all(process):
        components.append({'source': 'reproducibility', **line(reprod)})
    components += [{'source': 'part', **line(part)}, {'source': 'total', **line(total)}]
    several = sum(process) > 1
    own = [{'term': t, 'fixed': used['rows'][s]['fixed'], 'process': process[s], 'levels': len(marks(factors, terms[t], n)),
            'estimate': number(used['variances'][s]), **line(part if process[s] and not several else variances[s])}
           for s, t in enumerate(kept) if not (historical and process[s] and several)]
    ndc = None if gage == 0 else max(1, int(mp.floor(mpf('1.41') * mp.sqrt(real(part)) / mp.sqrt(real(gage)))))
    return {'n': n, 'anova': shown(full, list(range(len(terms)))), 'reduced': None if used is full else shown(used, kept), 'kept': kept,
            'components': components, 'terms': own, 'historicalUsed': historical, 'ndc': ndc, 'mean': number(mean)}


CASES = []


def factor(levels, codes, random=True, nested=()):
    return {'levels': [str(v) for v in levels], 'codes': [int(c) for c in codes], 'random': random, 'nested': list(nested)}


def every(model, factors):
    """The terms up to an order, without a factor and one it is nested in together."""
    order = {'main': 1, 'twoWay': 2, 'full': 4}[model]
    return [list(term) for size in range(1, order + 1) for term in itertools.combinations(range(len(factors)), size)
            if not any(g in above(factors, f) for f in term for g in term)]


def case(name, y, factors, terms='twoWay', part=0, operator=1, process=(), alpha=0.05, multiplier=6, lower=None, upper=None, tolerance=None, historical=None):
    terms = every(terms, factors) if isinstance(terms, str) else [list(t) for t in terms]
    inp = {'y': [float(v) for v in y], 'factors': factors, 'part': part, 'operator': operator, 'process': list(process), 'terms': terms,
           'alpha': alpha, 'multiplier': multiplier, 'lower': lower, 'upper': upper, 'tolerance': tolerance, 'historical': historical}
    out = analyze(inp)
    CASES.append({'name': name, 'input': inp, 'expected': out})
    print(name, file=sys.stderr, flush=True)
    return out


def near(a, b, tolerance, what):
    assert abs(a - b) <= tolerance, (what, a, b)


def grid(*sizes, repeats=1):
    """The codes of a full crossing, the last factor changing fastest and each cell read `repeats` times."""
    rows = [cell for cell in itertools.product(*(range(size) for size in sizes)) for _ in range(repeats)]
    return [[row[f] for row in rows] for f in range(len(sizes))]


# ---- Montgomery's gauge study: Design and Analysis of Experiments, 8th ed., Example 13.1 ------------
GAUGE = [
    21, 20, 20, 20, 19, 21, 24, 23, 24, 24, 23, 24, 20, 21, 19, 21, 20, 22, 27, 27, 28, 26, 27, 28, 19, 18, 19, 18, 18, 21, 23, 21, 24, 21, 23, 22, 22, 21, 22, 24,
    22, 20, 19, 17, 18, 20, 19, 18, 24, 23, 25, 23, 24, 24, 25, 23, 26, 25, 24, 25, 21, 20, 20, 20, 21, 20, 18, 19, 17, 19, 18, 19, 23, 25, 25, 25, 25, 25, 24, 24,
    23, 25, 24, 25, 29, 30, 30, 28, 31, 30, 26, 26, 25, 26, 25, 27, 20, 20, 19, 20, 20, 20, 19, 21, 19, 19, 21, 23, 25, 26, 25, 24, 25, 25, 19, 19, 18, 17, 19, 17,
]
codes = grid(20, 3, repeats=2)
gauge = [factor(range(1, 21), codes[0]), factor('123', codes[1])]
out = case("Montgomery's gauge study", GAUGE, gauge, tolerance=55.0)
near(out['anova'][2]['f'], 0.72, 0.005, 'Example 13.1, F of the interaction')
near(out['anova'][2]['p'], 0.861, 0.0005, 'Example 13.1, its p-value')
near(out['terms'][0]['variance'], 10.2513, 0.5e-4, 'Example 13.1, the parts')
near(out['terms'][1]['variance'], 0.0106, 0.5e-4, 'Example 13.1, the operators')
near(out['components'][1]['variance'], 0.8832, 0.5e-4, 'Example 13.1, the error')
case("Montgomery's gauge study, its operators the only three", GAUGE, [gauge[0], {**gauge[1], 'random': False}], tolerance=55.0, alpha=1.0)

# ---- The Learn article's dial gauges --------------------------------------------------------------------
HOUSINGS = [
    [2.964, 2.960, 2.972, 2.972, 2.965, 2.964, 2.974, 2.969],
    [2.984, 2.983, 2.995, 2.993, 2.986, 2.984, 2.994, 2.995],
    [3.001, 3.007, 3.014, 2.999, 2.996, 3.003, 3.010, 3.013],
    [3.013, 3.021, 3.016, 3.019, 3.022, 3.017, 3.025, 3.020],
    [3.039, 3.046, 3.054, 3.049, 3.045, 3.047, 3.052, 3.055],
]
housings = [v for row in HOUSINGS for v in row]
codes = grid(5, 2, 2, repeats=2)
dials = [factor(range(1, 6), codes[0]), factor('12', codes[1]), factor('12', codes[2])]
out = case('dial gauges', housings, dials, tolerance=0.2)
for row, variance in zip(out['terms'], (0.0009311, 0.0000009, 0.0000249)):
    near(row['variance'], variance, 0.51e-7, 'the Learn article')
near(out['components'][0]['studyPercent'], 20.09, 0.005, 'the Learn article, %Study Var')
near(out['components'][0]['tolerancePercent'], 18.77, 0.005, 'the Learn article, %Tolerance')
assert out['ndc'] == 6
case('dial gauges, every interaction', housings, dials, 'full', lower=2.9, upper=3.1)
fixed = [dials[0], dials[1], {**dials[2], 'random': False}]
case('dial gauges, the only two there are', housings, fixed, lower=2.9)
case('dial gauges, every interaction kept', housings, fixed, 'full', alpha=1.0, upper=3.1)
case('dial gauges, both others fixed', housings, [dials[0], {**dials[1], 'random': False}, fixed[2]], 'full', alpha=0.4, tolerance=0.2)
case('dial gauges, a historical standard deviation', housings, dials, historical=0.04, tolerance=0.2)
case("dial gauges, a historical standard deviation below the gauge's", housings, dials, historical=0.005)

# ---- The crossed and nested studies: the same numbers as gageRR.py's ----------------------------------
reference = json.load(open('src/analyses/references/gage-rr.json', encoding='utf8'))


def same(out, theirs, tolerance=1e-12):
    for row in theirs['components']:
        names = {'operator': 1, 'interaction': 2}
        mine = next((r for r in out['terms'] if r['term'] == names.get(row['source'])), None) if row['source'] in names else next(r for r in out['components'] if r['source'] == row['source'])
        for key in ('variance', 'stdev', 'study', 'studyPercent', 'contribution', 'tolerancePercent'):
            if row[key] is None:
                assert mine[key] is None
            else:
                near(mine[key], row[key], tolerance * max(abs(row[key]), abs(theirs['components'][-1][key])), (row['source'], key))
    assert out['ndc'] == theirs['ndc']


def crossed(name):
    each = next(c for c in reference['cases'] if c['name'] == name)
    cells = each['input']['cells']
    if isinstance(cells, str):
        cells = reference['datasets'][cells]
    codes = grid(len(cells), len(cells[0]), repeats=len(cells[0][0]))
    y = [v for part in cells for trials in part for v in trials]
    settings = {key: each['input'][key] for key in ('alpha', 'multiplier', 'lower', 'upper', 'tolerance', 'historical')}
    factors = [factor(range(1, len(cells) + 1), codes[0]), factor(range(1, len(cells[0]) + 1), codes[1])]
    if len(cells[0]) == 1:
        factors.pop()
    same(case(name, y, factors, operator=None if len(factors) == 1 else 1, **settings), each['expected'])


def nested(name):
    each = next(c for c in reference['nestedCases'] if c['name'] == name)
    cells = each['input']['cells']
    if isinstance(cells, str):
        cells = reference['nestedDatasets'][cells]
    codes = grid(len(cells), len(cells[0]), repeats=len(cells[0][0]))
    y = [v for operator in cells for trials in operator for v in trials]
    settings = {key: each['input'][key] for key in ('multiplier', 'lower', 'upper', 'tolerance', 'historical')}
    factors = [factor(range(1, len(cells[0]) + 1), codes[1], nested=[1]), factor(range(1, len(cells) + 1), codes[0])]
    out = case(name, y, factors, **settings)
    # Its reproducibility is the operators' alone.
    same(out, each['expected'])


for name in ['Shafts, ANOVA', 'Shafts, ANOVA keeping the interaction (α = 0.35)', 'Bearings, ANOVA', 'Operators alike, ANOVA', 'One operator', 'Shafts a billion millimetres off, ANOVA', 'A gage that repeats exactly']:
    crossed(name)
for each in reference['nestedCases'][:3]:
    nested(each['name'])

# ---- Several factors, unbalanced ---------------------------------------------------------------------------
rng = np.random.default_rng(20261227)


def readings(factors, spreads, noise, centre, decimals, scale=1.0):
    """Made-up readings: a draw for each level of each term named in `spreads`."""
    n = len(factors[0]['codes'])
    y = np.full(n, float(centre))
    for term, spread in spreads.items():
        for level in marks(factors, term, n):
            y[level] += rng.normal(0, spread)
    y += rng.normal(0, noise, n)
    return [round(float(v), decimals) * scale for v in y]


def missing(y, factors, out):
    keep = [i for i in range(len(y)) if i not in out]
    return [y[i] for i in keep], [{**f, 'codes': [f['codes'][i] for i in keep]} for f in factors]


# Six bores by two operators on three gauges, twice, five readings lost.
codes = grid(6, 2, 3, repeats=2)
bores = [factor(range(1, 7), codes[0]), factor('AB', codes[1]), factor('123', codes[2])]
y = readings(bores, {(0,): 0.05, (1,): 0.01, (2,): 0.012, (0, 2): 0.008}, 0.004, 12.5, 3)
y, uneven = missing(y, bores, {3, 17, 18, 40, 71})
unbalanced = case('bores on three gauges, five readings lost', y, uneven, tolerance=0.4)
UNEVEN = (y, uneven)
case('bores on three gauges, every interaction, five readings lost', y, uneven, 'full', alpha=0.25, tolerance=0.4)
case('bores on three gauges, the gauges fixed, five readings lost', y, [uneven[0], uneven[1], {**uneven[2], 'random': False}], alpha=0.5)
# An operator never used the third gauge on two bores: some combinations have no reading.
empty, holes = missing(y, uneven, {i for i in range(len(y)) if uneven[1]['codes'][i] == 1 and uneven[2]['codes'][i] == 2 and uneven[0]['codes'][i] < 2})
case('bores on three gauges, two combinations never run', empty, holes, 'full', alpha=1.0)
# The terms chosen: no operator by gauge interaction.
case('bores on three gauges, the terms chosen', y, uneven, [[0], [1], [2], [0, 1], [0, 2]], alpha=0.9)
case('bores on three gauges a billion off', [v + 1e9 for v in y], uneven, tolerance=0.4)
case('bores on three gauges near 1e-150', [v * 1e-150 for v in y], uneven, tolerance=0.4e-150)
case('bores on three gauges near 1e150', [v * 1e150 for v in y], uneven, historical=0.09e150)

# Seals of two cavities (the process's own), four from each, by two inspectors in two labs, one bench a lab for each.
codes = grid(8, 2, repeats=2)
cavity = [c % 2 for c in codes[0]]
seals = [factor(range(1, 9), codes[0], nested=[2]), factor('PQ', codes[1]), factor('12', cavity, random=False)]
y = readings(seals, {(0,): 1.2, (1,): 0.3, (2,): 1.0}, 0.4, 70, 1)
case('seals nested in two cavities, the cavity the process’s own', y, seals, process=(2,), alpha=1.0, tolerance=10.0)
case('seals nested in two cavities, a historical standard deviation', y, seals, process=(2,), historical=2.5, tolerance=10.0)

# Test stands within labs, crossed with the parts: a nested factor of the gauge's.
labs, stands = 3, 2
rows = [(p, l, s) for p in range(5) for l in range(labs) for s in range(stands) for _ in range(2)]
stand = [factor(range(1, 6), [r[0] for r in rows]), factor('XYZ', [r[1] for r in rows]), factor('12', [r[2] for r in rows], nested=[1])]
y = readings(stand, {(0,): 3.0, (1,): 0.8, (2,): 0.5}, 0.6, 210, 1)
case('test stands within labs', y, stand, operator=None, tolerance=40.0)
y, lost = missing(y, stand, {0, 13, 14, 15, 38})
case('test stands within labs, readings lost', y, lost, operator=None, tolerance=40.0, alpha=0.3)

# Destructive tests: parts nested in operators on two machines, two pieces each combination.
rows = [(o, p, m) for o in range(3) for p in range(4) for m in range(2) for _ in range(2)]
torn = [factor(range(1, 5), [r[1] for r in rows], nested=[1]), factor('ABC', [r[0] for r in rows]), factor('12', [r[2] for r in rows])]
y = readings(torn, {(0,): 2.0, (1,): 0.7, (2,): 0.9}, 0.5, 55, 1)
case('coils torn on two machines', y, torn, tolerance=20.0)

# ---- statsmodels' type III sums of squares on the unbalanced studies ------------------------------------
import pandas as pd  # noqa: E402
import statsmodels.api as sm  # noqa: E402
import statsmodels.formula.api as smf  # noqa: E402

y, factors = UNEVEN
frame = pd.DataFrame({'y': y, **{name: f['codes'] for name, f in zip('POG', factors)}})
fit = smf.ols('y ~ (C(P, Sum) + C(O, Sum) + C(G, Sum))**2', frame).fit()
theirs = sm.stats.anova_lm(fit, typ=3)
names = ['C(P, Sum)', 'C(O, Sum)', 'C(G, Sum)', 'C(P, Sum):C(O, Sum)', 'C(P, Sum):C(G, Sum)', 'C(O, Sum):C(G, Sum)', 'Residual']
for row, name in zip(unbalanced['anova'], names):
    near(row['ss'], theirs.loc[name, 'sum_sq'], 1e-10 * unbalanced['anova'][-1]['ss'], name)
    assert row['df'] == theirs.loc[name, 'df']

# A case a line.
print('{"cases": [')
print(',\n'.join(json.dumps(each, ensure_ascii=False, allow_nan=False) for each in CASES))
print(']}')
