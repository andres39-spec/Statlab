"""Reference values for item analysis (P9), in exact fractions, with mpmath at 40 digits for the
square roots.

Each item's values are taken as exact fractions of their doubles, so every mean, variance and
covariance, Cronbach's alpha and alpha with an item left out, and each squared multiple
correlation (the R² of an item on the others, from the normal equations solved exactly) are
exact; correlations and standard deviations take one square root at 40 digits.

- Rows with a missing value in any item are left out.
- Cronbach's (1951) alpha = k/(k − 1) · (1 − Σ s²ᵢ / s²_T), s²_T the variance of the total.
- Standardized alpha = k·r̄ / (1 + (k − 1)·r̄), r̄ the mean correlation between distinct items.
- With "standardize", each item is first replaced by its z-scores, so alpha is the standardized
  alpha and the omitted-item statistics are those of the z-scores.
- For each item left out: the adjusted total's mean and standard deviation, the correlation of
  the item with the adjusted total, the squared multiple correlation and alpha (none with one
  item left).

Checked against the Learn article's eight operators rating five statements: as entered alpha =
0.335, Q5's corrected item-total correlation −0.821 and alpha without it 0.845; with Q5 recoded
alpha = 0.889, the item variances 1.429, 0.857, 1.071, 1.429 and 1.071 and the total's 20.286,
the table of corrected item-total correlations (0.828, 0.595, 0.729, 0.700, 0.821) and alpha if
deleted (0.841, 0.893, 0.866, 0.874, 0.845), and the mean correlation 0.616 with standardized
alpha 0.889; and the identity that standardized alpha is alpha of the z-scores.

The output is src/analyses/references/item-analysis.json. Run from the repository root:

    python3 scripts/references/itemAnalysis.py > src/analyses/references/item-analysis.json
"""
import json
import random
import sys
from fractions import Fraction as F

from mpmath import mp, mpf, sqrt

mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def fl(x):
    return None if x is None else float(x)


def big(q):
    """A fraction (or an mpf) at 40 digits."""
    return mpf(q.numerator) / mpf(q.denominator) if isinstance(q, F) else mpf(q)


def root(q):
    """√q for a fraction q ≥ 0, at 40 digits."""
    return sqrt(mpf(q.numerator) / mpf(q.denominator))


def solve(a, b):
    """a·x = b in exact fractions by Gauss-Jordan elimination; None when a is singular (the
    columns are tied), in which case the least squares fit is exact for a combination."""
    m = len(a)
    rows = [list(a[i]) + [b[i]] for i in range(m)]
    rank = 0
    pivots = []
    for c in range(m):
        r = next((i for i in range(rank, m) if rows[i][c] != 0), None)
        if r is None:
            continue
        rows[rank], rows[r] = rows[r], rows[rank]
        piv = rows[rank][c]
        rows[rank] = [x / piv for x in rows[rank]]
        for i in range(m):
            if i != rank and rows[i][c] != 0:
                k = rows[i][c]
                rows[i] = [x - k * y for x, y in zip(rows[i], rows[rank])]
        pivots.append(c)
        rank += 1
    x = [F(0)] * m
    for i, c in enumerate(pivots):
        x[c] = rows[i][m]
    return x


def analyse(columns, standardize=False):
    k = len(columns)
    n_all = len(columns[0])
    rows = [i for i in range(n_all) if all(c[i] is not None for c in columns)]
    n = len(rows)
    x = [[F(columns[j][i]) for i in rows] for j in range(k)]
    means = [sum(c) / n for c in x]
    dev = [[v - means[j] for v in x[j]] for j in range(k)]
    cov = [[sum(a * b for a, b in zip(dev[i], dev[j])) / (n - 1) for j in range(k)] for i in range(k)]
    sd = [root(cov[j][j]) for j in range(k)]
    corr = [[big(cov[i][j]) / (sd[i] * sd[j]) if i != j else mpf(1) for j in range(k)] for i in range(k)]
    rbar = sum(corr[i][j] for i in range(k) for j in range(k) if i != j) / (k * (k - 1))
    std_alpha = k * rbar / (1 + (k - 1) * rbar)
    if standardize:
        # The z-scores' covariance is the correlation matrix; their means 0.
        c = [[corr[i][j] for j in range(k)] for i in range(k)]
        m = [mpf(0)] * k
    else:
        c = cov
        m = means

    def alpha_of(items):
        kk = len(items)
        if kk < 2:
            return None
        total = sum(c[i][j] for i in items for j in items)
        return F(kk, kk - 1) * (1 - sum(c[i][i] for i in items) / total) if not standardize else \
            mpf(kk) / (kk - 1) * (1 - sum(c[i][i] for i in items) / total)

    every = list(range(k))
    total_var = sum(c[i][j] for i in every for j in every)
    alpha = alpha_of(every)
    item_means = [fl(v) for v in m]
    item_sds = [1.0 if standardize else fl(s) for s in sd]
    total_mean = sum(m)
    omitted = []
    for i in every:
        rest = [j for j in every if j != i]
        var = sum(c[a][b] for a in rest for b in rest)
        cross = sum(c[i][j] for j in rest)
        var_m = big(var)
        r = big(cross) / sqrt(big(c[i][i]) * var_m) if var_m > 0 else None
        # The squared multiple correlation: R² of item i on the others, from the covariances
        # (scale-free, so the same for z-scores).
        a = [[cov[p][q] for q in rest] for p in rest]
        b = [cov[p][i] for p in rest]
        beta = solve(a, b)
        smc = sum(bb * cov[p][i] for bb, p in zip(beta, rest)) / cov[i][i]
        omitted.append({
            'mean': fl(total_mean - m[i]),
            'sd': fl(sqrt(var_m)) if var_m >= 0 else None,
            'correlation': fl(r),
            'smc': fl(smc),
            'alpha': fl(alpha_of(rest)),
        })
    out = {
        'n': n,
        'leftOut': n_all - n,
        'k': k,
        'alpha': fl(alpha),
        'standardizedAlpha': fl(std_alpha),
        'meanCorrelation': fl(rbar),
        'means': item_means,
        'sds': item_sds,
        'totalMean': fl(total_mean),
        'totalSd': fl(sqrt(big(total_var))),
        'covariance': [[fl(v) for v in r] for r in cov],
        'correlation': [[fl(v) for v in r] for r in corr],
        'omitted': omitted,
        # An item whose removal raises alpha by more than rounding (10⁻¹² of max(1, |α|)).
        'raise': [i for i in every if omitted[i]['alpha'] is not None
                  and big(alpha_of([j for j in every if j != i])) - big(alpha) > mpf('1e-12') * max(1, abs(big(alpha)))],
    }
    if standardize:
        check(abs(big(alpha) - std_alpha) <= mpf('1e-30'), 'alpha of z-scores is the standardized alpha')
    return out


ARTICLE = [
    [4, 3, 5, 2, 4, 5, 2, 3],
    [3, 3, 4, 3, 5, 4, 2, 4],
    [5, 2, 4, 3, 4, 5, 3, 4],
    [4, 2, 5, 2, 3, 4, 3, 5],
    [3, 3, 2, 4, 3, 1, 4, 2],
]

SURVEY = [
    [3, 2, 3, 2, 3, 3, 4, 5, 5, 4, 4, 5, 3, 2, 3, 5, 3, 4, 4, 3, 2, 4, 4, 5, 2, 2, 3, 4, 3, 4, 3, 4, 3, 1, 3, 3, 3, 3, 1, 4],
    [4, 3, 4, 2, 3, 3, 4, 4, 4, 4, 5, 3, 4, 3, 2, 4, 2, 3, 3, 3, 5, 5, 4, 5, 3, 4, 2, 4, 3, 3, 4, 4, 3, 3, 3, 3, 3, 3, 3, 4],
    [3, 3, 2, 2, 4, 2, 4, 5, 3, 2, 4, 4, 3, 3, 3, 3, 4, 4, 4, 3, 3, 5, 5, 4, 1, 4, 3, 4, 2, 4, 4, 5, 4, 3, 3, 3, 4, 4, 3, 4],
    [2, 4, 4, 5, 1, 3, 1, 5, 3, 3, 3, 2, 3, 3, 2, 3, 3, 2, 4, 2, 5, 3, 4, 4, 2, 4, 2, 4, 4, 1, 5, 4, 3, 3, 5, 3, 3, 3, 3, 3],
    [3, 3, 3, 2, 4, 3, 3, 4, 5, 3, 4, 4, 4, 2, 4, 4, 2, 4, 4, 1, 3, 3, 4, 5, 2, 2, 3, 3, 5, 5, 4, 3, 4, 3, 3, 4, 4, 4, 2, 3],
    [3, 3, 3, 1, 2, 5, 3, 5, 5, 3, 3, 3, 3, 3, 3, 4, 2, 4, 3, 2, 3, 4, 5, 4, 1, 3, 3, 3, 2, 3, 4, 4, 3, 2, 3, 3, 3, 3, 3, 5],
]


def main():
    cases = []

    def case(name, columns, standardize=False):
        columns = [[None if v is None else float(v) for v in c] for c in columns]
        out = analyse(columns, standardize)
        cases.append({'name': name, 'input': {'columns': columns, 'standardize': standardize}, 'output': out})
        return out

    def refused(name, columns, why):
        columns = [[None if v is None else float(v) for v in c] for c in columns]
        cases.append({'name': name, 'input': {'columns': columns, 'standardize': False}, 'refused': why})

    first = case('The Learn article, as entered', ARTICLE)
    check(round(first['alpha'], 3) == 0.335, 'first alpha')
    check(round(first['omitted'][4]['correlation'], 3) == -0.821 and round(first['omitted'][4]['alpha'], 3) == 0.845, 'Q5')
    check([round(o['correlation'], 3) for o in first['omitted'][:4]] == [0.62, 0.476, 0.731, 0.538], 'first pass correlations')
    recoded = [c[:] for c in ARTICLE]
    recoded[4] = [6 - v for v in ARTICLE[4]]
    out = case('The Learn article, Q5 recoded', recoded)
    check(round(out['alpha'], 3) == 0.889 and round(out['standardizedAlpha'], 3) == 0.889, 'second alpha')
    check([round(o['correlation'], 3) for o in out['omitted']] == [0.828, 0.595, 0.729, 0.7, 0.821], 'second correlations')
    check([round(o['alpha'], 3) for o in out['omitted']] == [0.841, 0.893, 0.866, 0.874, 0.845], 'alpha if deleted')
    check(round(out['meanCorrelation'], 3) == 0.616, 'mean correlation')
    check(round(out['totalSd'] ** 2, 3) == 20.286, 'total variance')
    case('The Learn article, Q5 recoded, standardized', recoded, standardize=True)
    case('The coffee roastery survey', SURVEY)
    case('The coffee roastery survey, standardized', SURVEY, standardize=True)
    case('Two items', [[1, 2, 3, 4, 5, 3], [2, 2, 4, 3, 5, 4]])
    case('Missing values', [[1, 2, None, 4, 5, 3, 2], [2, 2, 4, None, 5, 4, 1], [1, 3, 3, 4, 4, None, 2]])
    case('Two rows', [[1, 2], [3, 5], [2, 4]])
    case('An item the sum of two others', [[1, 2, 4, 3, 6, 2], [2, 2, 1, 5, 3, 4], [3, 4, 5, 8, 9, 6]])
    case('Fewer rows than items', [[1, 2, 4], [3, 1, 2], [5, 6, 4], [2, 2, 7], [4, 1, 3]])
    case('Negative alpha', [[1, 2, 3, 4, 5], [5, 3, 4, 1, 2], [2, 5, 1, 4, 3]])
    rng = random.Random(1951)
    big = [[1e9 + rng.randint(1, 5) for _ in range(12)] for _ in range(4)]
    case('Values a billion off', big)
    case('Values near 1e150', [[1e150 * rng.uniform(1, 5) for _ in range(10)] for _ in range(3)])
    case('Values near 1e-150', [[1e-150 * rng.uniform(1, 5) for _ in range(10)] for _ in range(3)], standardize=True)
    for seed in range(4):
        r = random.Random(seed)
        k = 3 + seed
        n = 10 + 7 * seed
        trait = [r.gauss(0, 1) for _ in range(n)]
        cols = [[min(5, max(1, round(3 + trait[i] * r.uniform(0.3, 1) + r.gauss(0, 0.8)))) for i in range(n)] for _ in range(k)]
        case(f'Seeded random, {k} items, {n} answers', cols, standardize=seed % 2 == 1)

    refused('One item', [[1, 2, 3]], '2 to 50 items')
    refused('An item with no spread', [[1, 2, 3], [4, 4, 4]], 'no spread')
    refused('One complete row', [[1, None, 3], [2, 5, None]], 'two rows')
    refused('Items that cancel', [[1, 2, 3, 4], [-1, -2, -3, -4]], 'total has no spread')

    json.dump({'source': 'scripts/references/itemAnalysis.py (exact fractions, mpmath at 40 digits)', 'cases': cases}, sys.stdout,
              indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
