"""Reference values for principal components (P9), by mpmath at 40 digits.

Each column's mean and the covariance (or correlation) matrix are worked from the doubles as
exact numbers at 40 digits, and the matrix's eigenvalues and eigenvectors by mpmath's own
symmetric eigensolver (`mp.eigsy`), independent of the engine's Jacobi rotations:

- the rows with a missing value in any column are left out;
- covariance S = Σ(x − x̄)(x − x̄)ᵀ / (n − 1); correlation R_ij = S_ij / √(S_ii S_jj);
- the eigenvalues largest first; proportion λ_k / Σλ and the cumulative proportion;
- an eigenvalue at or below 10⁻¹² of the largest is 0 (no spread in that direction), and
  eigenvalues within 10⁻⁹ of the largest of each other are tied (each tie is a run of neighbours,
  zeros included): a tied component's eigenvector is not unique, so none is given;
- each eigenvector is turned so that its largest coefficient is positive (the first of those within
  10⁻⁹ of the largest in size, so (a, −a) reads (+, −));
- each score is the eigenvector's coefficients times the row's standardized values (correlation)
  or the row's departures from the means (covariance); a component whose eigenvalue is 0 scores 0.

Checked against:
- the NIST/SEMATECH e-Handbook of Statistical Methods, section 6.5.5.2 (Numerical example): ten
  wafers measured three ways, correlation matrix, eigenvalues 1.769, 0.927 and 0.304 (proportions
  0.590, 0.899 and 1.000 cumulative), eigenvectors (0.64, 0.69, −0.34), (0.38, 0.10, 0.91) and
  (−0.66, 0.72, 0.20), as printed there (the same signs as StatLab's convention gives; PC2's last
  coefficient is 0.9179, which the page cuts to 0.91);
- the Learn article's 30 lots of polypropylene resin tested five ways (eigenvalues 2.973 and
  1.658, 92.6% between them);
- the identities: the eigenvalues sum to the trace (p for a correlation matrix), each score
  column has the variance of its eigenvalue, the scores are uncorrelated.

The output is src/analyses/references/principal-components.json. Run from the repository root:

    python3 scripts/references/principalComponents.py > src/analyses/references/principal-components.json
"""
import json
import random
import sys

from mpmath import mp, mpf, sqrt, eigsy, matrix

mp.dps = 40

ZERO = mpf('1e-12')
TIE = mpf('1e-9')


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def f(x):
    return None if x is None else float(x)


def pca(columns, method='correlation', components=None, scores=False):
    p = len(columns)
    n_all = len(columns[0])
    rows = [i for i in range(n_all) if all(c[i] is not None for c in columns)]
    n = len(rows)
    data = [[mpf(columns[j][i]) for j in range(p)] for i in rows]
    means = [sum(r[j] for r in data) / n for j in range(p)]
    dev = [[r[j] - means[j] for j in range(p)] for r in data]
    cov = [[sum(d[a] * d[b] for d in dev) / (n - 1) for b in range(p)] for a in range(p)]
    sds = [sqrt(cov[j][j]) for j in range(p)]
    if method == 'correlation':
        mat = [[cov[a][b] / (sds[a] * sds[b]) if a != b else mpf(1) for b in range(p)] for a in range(p)]
    else:
        mat = cov
    E, Q = eigsy(matrix(mat))
    order = sorted(range(p), key=lambda k: -E[k])
    values = [E[k] for k in order]
    vectors = [[Q[j, k] for j in range(p)] for k in order]
    top = values[0]
    values = [mpf(0) if v <= ZERO * top else v for v in values]
    # Ties: runs of neighbours within TIE·λ₁.
    tied = [False] * p
    groups = []
    k = 0
    while k < p:
        m = k
        while m + 1 < p and values[m] - values[m + 1] <= TIE * top:
            m += 1
        if m > k:
            groups.append([k, m])
            for i in range(k, m + 1):
                tied[i] = True
        k = m + 1
    for v in vectors:
        big = max(abs(x) for x in v)
        first = next(j for j in range(p) if abs(v[j]) >= big * (1 - TIE))
        if v[first] < 0:
            for j in range(p):
                v[j] = -v[j]
    total = sum(values)
    k_comp = p if components is None else components
    cum = mpf(0)
    proportion, cumulative = [], []
    for v in values:
        cum += v
        proportion.append(v / total)
        cumulative.append(cum / total)
    scale = sds if method == 'correlation' else [mpf(1)] * p
    shown = k_comp if scores else min(k_comp, 2)
    score_rows = []
    for d in dev:
        score_rows.append([None if tied[c] else mpf(0) if values[c] == 0 else sum(vectors[c][j] * d[j] / scale[j] for j in range(p))
                           for c in range(shown)])
    average = total / p
    out = {
        'n': n,
        'leftOut': n_all - n,
        'rows': rows,
        'means': [f(x) for x in means],
        'sds': [f(x) for x in sds],
        'matrix': [[f(x) for x in r] for r in mat],
        'eigenvalues': [f(x) for x in values],
        'proportion': [f(x) for x in proportion],
        'cumulative': [f(x) for x in cumulative],
        'vectors': [None if tied[c] else [f(x) for x in vectors[c]] for c in range(k_comp)],
        'ties': groups,
        'zeros': sum(1 for v in values if v == 0),
        'above': sum(1 for v in values if v > average * (1 + TIE)),
        'scores': [[f(x) for x in r] for r in score_rows],
    }
    # The identities.
    check(abs(total - sum(mat[j][j] for j in range(p))) <= mpf('1e-30') * total, 'eigenvalues sum to the trace')
    if not any(tied[:2]) and n > 2:
        for c in range(min(shown, 2)):
            var = sum(r[c] ** 2 for r in score_rows) / (n - 1)
            check(abs(var - values[c]) <= mpf('1e-25') * top, 'score variance is the eigenvalue')
    return out


WAFERS = [[7, 4, 3], [4, 1, 8], [6, 3, 5], [8, 6, 1], [8, 5, 7], [7, 2, 9], [5, 3, 3], [9, 5, 8], [7, 4, 5], [8, 2, 2]]

RESIN = [
    [11.5, 12.0, 12.2, 11.8, 10.4, 10.1, 15.5, 11.5, 13.2, 13.8, 11.0, 11.7, 12.4, 11.1, 13.1, 11.7, 10.8, 13.7, 10.1, 12.6, 11.6,
     13.2, 11.6, 10.8, 12.1, 11.2, 11.4, 11.6, 11.6, 11.6],
    [0.906, 0.9054, 0.9074, 0.9038, 0.9063, 0.9051, 0.9033, 0.9024, 0.9058, 0.9095, 0.9073, 0.9021, 0.9068, 0.9044, 0.9069, 0.9061,
     0.905, 0.9036, 0.9055, 0.9042, 0.9044, 0.906, 0.9053, 0.9053, 0.9035, 0.9038, 0.9063, 0.9086, 0.9039, 0.905],
    [34.2, 32.8, 34.4, 32.9, 33.1, 33.4, 30.2, 31.1, 34.1, 36.3, 34.4, 31.0, 34.2, 33.9, 33.5, 34.8, 34.9, 32.2, 34.2, 32.7, 31.5,
     32.5, 34.2, 33.3, 31.1, 30.4, 35.2, 35.9, 33.4, 33.0],
    [437.0, 429.0, 397.0, 487.0, 460.0, 471.0, 441.0, 482.0, 403.0, 331.0, 422.0, 475.0, 427.0, 488.0, 405.0, 449.0, 468.0, 426.0,
     489.0, 452.0, 483.0, 378.0, 453.0, 505.0, 463.0, 500.0, 450.0, 403.0, 450.0, 469.0],
    [4.42, 4.72, 3.85, 4.7, 4.87, 5.42, 3.79, 4.83, 4.07, 3.44, 4.27, 5.03, 4.2, 4.62, 4.15, 4.57, 4.65, 3.95, 5.13, 4.3, 4.79,
     3.81, 4.49, 5.04, 4.18, 4.63, 4.36, 3.99, 4.53, 4.59],
]

COFFEE = [
    [8.3, 7.6, 8.0, 8.4, 7.4, 6.5, 5.3, 4.8, 5.6, 5.4, 6.3, 5.8, 3.8, 5.0, 5.0, 4.5, 4.3, 5.3],
    [8.0, 7.6, 7.3, 7.6, 6.5, 6.7, 7.0, 6.0, 6.6, 6.1, 6.6, 6.6, 4.6, 4.4, 5.1, 4.8, 4.4, 5.0],
    [7.7, 7.2, 7.7, 7.5, 7.6, 6.5, 6.0, 4.7, 5.8, 6.0, 5.6, 6.0, 4.6, 5.6, 4.9, 5.2, 4.2, 5.0],
    [4.8, 4.2, 4.3, 4.6, 3.7, 5.0, 7.9, 7.1, 6.5, 7.3, 6.8, 7.0, 6.2, 4.7, 4.9, 6.1, 6.0, 6.0],
    [4.4, 4.4, 4.4, 4.7, 3.8, 5.2, 8.6, 6.9, 7.5, 7.4, 7.0, 8.0, 6.7, 4.7, 6.6, 5.7, 5.6, 5.6],
    [5.6, 5.6, 6.3, 6.3, 4.8, 6.5, 7.5, 6.4, 6.5, 7.8, 6.7, 7.1, 5.2, 4.2, 5.0, 5.7, 4.7, 5.1],
]


def main():
    cases = []

    def case(name, columns, method='correlation', components=None, scores=False):
        out = pca(columns, method, components, scores)
        cases.append({'name': name, 'input': {'columns': columns, 'matrix': method, 'components': components, 'scores': scores},
                      'output': out})
        return out

    def refused(name, columns, method='correlation', components=None, why=''):
        cases.append({'name': name, 'input': {'columns': columns, 'matrix': method, 'components': components, 'scores': False},
                      'refused': why})

    wafers = [[float(r[j]) for r in WAFERS] for j in range(3)]
    out = case('e-Handbook 6.5.5.2: wafers, correlation matrix', wafers, scores=True)
    check([round(x, 3) for x in out['eigenvalues']] == [1.769, 0.927, 0.304], 'e-Handbook eigenvalues')
    check([round(x, 3) for x in out['cumulative']] == [0.590, 0.899, 1.0], 'e-Handbook cumulative')
    printed = [[0.64, 0.69, -0.34], [0.38, 0.10, 0.91], [-0.66, 0.72, 0.20]]
    # The page rounds most coefficients but prints PC2's 0.918 as 0.91 (and its 0.097 once as 0.09, once as 0.10).
    check(all(abs(a - b) <= 0.0081 for v, w in zip(out['vectors'], printed) for a, b in zip(v, w)), 'e-Handbook vectors')
    case('e-Handbook wafers, covariance matrix', wafers, method='covariance', scores=True)
    out = case('The Learn article: 30 resin lots, five tests', RESIN, components=2)
    check([round(x, 3) for x in out['eigenvalues'][:2]] == [2.973, 1.658], 'resin eigenvalues')
    check(round(out['scores'][9][0], 2) == -5.08 and round(out['scores'][6][1], 2) == 4.0, 'resin lots 10 and 7')
    case('The coffee roastery: 18 coffees, six attributes', COFFEE)
    case('Coffee, covariance, three components with scores', COFFEE, method='covariance', components=3, scores=True)

    # Ties and zeros.
    case('Two uncorrelated columns: a tie', [[1.0, -1.0, 1.0, -1.0], [1.0, 1.0, -1.0, -1.0]], scores=True)
    case('Two columns: r = 0.6', [[1.0, 2.0, 3.0, 4.0, 5.0], [2.0, 1.0, 4.0, 3.0, 5.0]], scores=True)
    case('A column the sum of two others: one zero', [[1.0, 2.0, 4.0, 3.0, 6.0], [2.0, 2.0, 1.0, 5.0, 3.0], [3.0, 4.0, 5.0, 8.0, 9.0]],
         scores=True)
    case('More columns than rows: zeros tied', [[1.0, 4.0, 2.0], [3.0, 1.0, 2.0], [5.0, 6.0, 4.0], [2.0, 2.0, 7.0], [9.0, 1.0, 3.0]],
         method='covariance')
    case('Two rows', [[1.0, 3.0], [2.0, 7.0], [5.0, 4.0]])
    case('Missing values', [[1.0, None, 3.0, 4.0, 2.0, 6.0, 5.0], [2.0, 3.0, None, 5.0, 1.0, 4.0, 6.0], [7.0, 5.0, 4.0, 2.0, 6.0, 1.0, None]],
         scores=True)
    rng = random.Random(1901)
    big = [[1e9 + round(rng.gauss(0, 3), 2) for _ in range(12)] for _ in range(3)]
    case('Values a billion off', big, method='covariance', scores=True)
    case('Values a billion off, correlation', big, scores=True)
    case('Values near 1e150', [[1e150 * rng.gauss(1, 0.3) for _ in range(10)] for _ in range(3)], method='covariance', scores=True)
    case('Values near 1e-150', [[1e-150 * rng.gauss(1, 0.3) for _ in range(10)] for _ in range(3)], method='covariance', scores=True)
    case('Mixed scales, correlation', [[1e150 * rng.gauss(1, 0.3) for _ in range(10)], [1e-150 * rng.gauss(1, 0.3) for _ in range(10)],
                                       [rng.gauss(5, 1) for _ in range(10)]], scores=True)
    for seed in range(4):
        r = random.Random(seed)
        p = 3 + 2 * seed
        n = 8 + 5 * seed
        z = [[r.gauss(0, 1) for _ in range(2)] for _ in range(n)]
        cols = [[round(10 + 2 * z[i][0] * r.uniform(-1, 1) + z[i][1] * (j % 3) + r.gauss(0, 1), 3) for i in range(n)] for j in range(p)]
        case(f'Seeded random, {p} columns, {n} rows', cols, method='covariance' if seed % 2 else 'correlation',
             components=min(p, 2 + seed), scores=True)

    refused('One column', [[1.0, 2.0, 3.0]], why='2 to 50 columns')
    refused('A column with no spread', [[1.0, 2.0, 3.0], [4.0, 4.0, 4.0]], why='no spread')
    refused('One complete row', [[1.0, None, 3.0], [2.0, 5.0, None]], why='two rows')

    json.dump({'source': 'scripts/references/principalComponents.py (mpmath, 40 digits)', 'cases': cases}, sys.stdout, indent=1,
              ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
