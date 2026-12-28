"""Reference values for MANOVA (P11), in exact fractions and by mpmath at 50 digits.

Each response is regressed on the factors coded (1, 0, -1), their interactions and the
covariates, every value the exact fraction its double is:

- the least squares are solved from the normal equations in exact fractions, so the error's sums of
  squares and cross products E are exact; each term's hypothesis matrix H is what E grows by when
  the model is fitted again without the term's columns (the engine takes b'V⁻¹b from a QR
  decomposition in double-double instead);
- the eigenvalues of E⁻¹H come from mpmath's symmetric eigensolver on L⁻¹HL⁻ᵀ, E = LLᵀ, at 50
  digits, and Wilks' lambda, the Lawley-Hotelling and Pillai traces and Roy's largest root both from
  them and from determinants and traces of E and H, which must agree;
- the F approximations: Rao's for Wilks' lambda (exact when s is 1 or 2), with s = min(p, q),
  m = (|p - q| - 1)/2 and n = (v - p - 1)/2 for the two traces (exact when s = 1), and for Roy's
  root the F of its upper bound (exact when s = 1), each tail by mpmath's incomplete beta function;
- each eigenvector is scaled so that its combination of the responses has a standard deviation of 1
  within the settings, and turned so that its largest coefficient times its response's standard
  deviation is positive;
- each factor's fitted means, and for each pair of levels Hotelling's T² on the pooled error, whose
  F is exact, with Bonferroni's adjustment.

Checked against:
- Johnson and Wichern, Applied Multivariate Statistical Analysis, 6th ed., Example 6.9 (three small
  groups): B = [78, -12; -12, 48], W = [10, 1; 1, 24], Wilks' lambda 239/6215 = 0.0385 and
  F = 8.19 on 4 and 8 degrees of freedom;
- the same book's Example 6.13, the plastic film of Table 6.4 (tear resistance, gloss and opacity
  by rate of extrusion and amount of additive, five films a cell): its sums of squares and cross
  products to the four decimals it prints, Wilks' lambda 0.3819, 0.5230 and 0.7771 with
  F = 7.55, 4.26 and 1.34 on 3 and 14 degrees of freedom;
- the Learn article's three grades of ABS;
- statsmodels' MANOVA on every case it can fit (its four statistics, and its F for Wilks' lambda,
  Pillai's trace and Roy's root; its Lawley-Hotelling F uses other degrees of freedom).

The output is src/analyses/references/manova.json. Run from the repository root:

    python3 scripts/references/manova.py > src/analyses/references/manova.json
"""
import itertools
import json
import random
import sys
import warnings
from fractions import Fraction

import numpy as np
from mpmath import betainc, det, eigsy, expm1, log, log1p, matrix, mp, mpf, sqrt
from statsmodels.multivariate.multivariate_ols import _multivariate_ols_fit, _multivariate_ols_test

mp.dps = 50
# statsmodels divides by 0 in its Lawley-Hotelling F, which is not used here, for the fewest rows.
warnings.filterwarnings('ignore', category=RuntimeWarning)


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def big(v):
    """A fraction as an mpf."""
    return mpf(v.numerator) / mpf(v.denominator)


def out(v):
    """A number rounded once to a double, None past the largest."""
    v = float(v)
    return v if abs(v) != float('inf') else None


def f_tail(f, d1, d2):
    """P(F > f)."""
    if f <= 0:
        return mpf(1)
    x = d2 / (d2 + d1 * f)
    return betainc(mpf(d2) / 2, mpf(d1) / 2, 0, x, regularized=True)


def solve(a, b):
    """a·c = b in exact fractions, None when a is singular."""
    k = len(a)
    rows = [list(a[i]) + list(b[i]) for i in range(k)]
    for col in range(k):
        pivot = next((r for r in range(col, k) if rows[r][col] != 0), None)
        if pivot is None:
            return None
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        rows[col] = [v / lead for v in rows[col]]
        for r in range(k):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[col])]
    return [row[k:] for row in rows]


def design(terms, covariates, factors, n):
    """The columns of the model: the constant, then each term's."""
    c = len(covariates)
    columns = [(None, [Fraction(1)] * n)]
    for t, term in enumerate(terms):
        cats = [f - c for f in term if f >= c]
        conts = [f for f in term if f < c]
        for levels in itertools.product(*[range(len(factors[g]['levels']) - 1) for g in cats]):
            column = []
            for i in range(n):
                v = Fraction(1)
                for f in conts:
                    v *= Fraction(covariates[f][i])
                for g, level in zip(cats, levels):
                    code, last = factors[g]['codes'][i], len(factors[g]['levels']) - 1
                    v *= 1 if code == level else -1 if code == last else 0
                column.append(v)
            columns.append((t, column))
    return columns


def residuals(columns, ys):
    """The coefficients of these columns, (X'X)⁻¹ and every response's residuals."""
    k, n = len(columns), len(ys[0])
    xtx = [[sum(a * b for a, b in zip(columns[i], columns[j])) for j in range(k)] for i in range(k)]
    right = [[sum(a * b for a, b in zip(columns[i], y)) for y in ys] + [Fraction(int(i == j)) for j in range(k)] for i in range(k)]
    solved = solve(xtx, right)
    if solved is None:
        return None
    b = [[solved[i][j] for i in range(k)] for j in range(len(ys))]
    inverse = [row[len(ys):] for row in solved]
    e = [[y[i] - sum(b[j][a] * columns[a][i] for a in range(k)) for i in range(n)] for j, y in enumerate(ys)]
    return b, inverse, e


def cross(e):
    return [[sum(a * b for a, b in zip(e[i], e[j])) for j in range(len(e))] for i in range(len(e))]


def tests(H, E, q, v):
    """The four tests of a hypothesis on q degrees of freedom, v the error's."""
    p = len(E)
    # In units of the error's standard deviations, which changes no statistic.
    d = [sqrt(big(E[i][i])) for i in range(p)]
    Eb = matrix(p, p)
    Hb = matrix(p, p)
    for i in range(p):
        for j in range(p):
            Eb[i, j] = big(E[i][j]) / d[i] / d[j]
            Hb[i, j] = big(H[i][j]) / d[i] / d[j]
    L = mp.cholesky(Eb)
    Li = L ** -1
    A = Li * Hb * Li.T
    values, vectors = eigsy((A + A.T) / 2)
    order = sorted(range(p), key=lambda i: -values[i])
    s = min(p, q)
    lam = [values[i] if values[i] > mpf('1e-12') else mpf(0) for i in order[:s]]
    check(all(abs(values[i]) <= mpf('1e-30') * (1 + abs(values[order[0]])) for i in order[s:]), 'the rank of H')
    raw = [values[i] for i in order[:s]]
    m, n = mpf(abs(p - q) - 1) / 2, mpf(v - p - 1) / 2
    ln_wilks = -sum(log1p(x) for x in lam)
    wilks = mp.e ** ln_wilks
    trace = sum(lam)
    pillai = sum(x / (1 + x) for x in lam)
    check(abs(det(Eb) / det(Eb + Hb) - mp.e ** -sum(log1p(x) for x in raw)) < mpf('1e-30'), 'Wilks by determinants')
    check(abs(sum((Eb ** -1 * Hb)[i, i] for i in range(p)) - sum(raw)) < mpf('1e-30') * (1 + trace), 'the trace')
    # Rao's F.
    d_t = p * p + q * q - 5
    t = sqrt(mpf(p * p * q * q - 4) / d_t) if d_t > 0 else mpf(1)
    r, u = mpf(v) - mpf(p - q + 1) / 2, mpf(p * q - 2) / 4
    d1, d2 = mpf(p * q), r * t - 2 * u
    f = expm1(-ln_wilks / t) * d2 / d1
    out_ = {'s': s, 'm': out(m), 'n': out(n)}
    out_['wilks'] = {'value': out(wilks), 'f': out(f), 'df1': out(d1), 'df2': out(d2), 'p': out(f_tail(f, d1, d2)), 'exact': s <= 2}
    d1, d2 = s * (2 * m + s + 1), 2 * (s * n + 1)
    f = trace * d2 / (s * d1)
    out_['hotelling'] = {'value': out(trace), 'f': out(f), 'df1': out(d1), 'df2': out(d2), 'p': out(f_tail(f, d1, d2)), 'exact': s == 1}
    d2 = s * (2 * n + s + 1)
    f = pillai / (s - pillai) * (2 * n + s + 1) / (2 * m + s + 1)
    out_['pillai'] = {'value': out(pillai), 'f': out(f), 'df1': out(d1), 'df2': out(d2), 'p': out(f_tail(f, d1, d2)), 'exact': s == 1}
    top = mpf(max(p, q))
    f = lam[0] * (v - top + q) / top
    out_['roy'] = {'value': out(lam[0]), 'f': out(f), 'df1': out(top), 'df2': out(v - top + q), 'p': out(f_tail(f, top, v - top + q)),
                   'exact': s == 1}
    # The eigenvectors, scaled to a standard deviation of 1 within: a = √v·L⁻ᵀw in units of √E_jj.
    kept, coefs, standard = [], [], []
    for k in range(s):
        tied = lam[k] == 0 or any(j != k and abs(lam[k] - lam[j]) <= mpf('1e-9') * max(lam[k], lam[j]) for j in range(s))
        if tied:
            coefs.append(None)
            standard.append(None)
            continue
        w = matrix([vectors[i, order[k]] for i in range(p)])
        a = Li.T * w * sqrt(mpf(v))
        std = [a[i] / sqrt(mpf(v)) for i in range(p)]  # the coefficient times its response's standard deviation
        size = max(abs(x) for x in std)
        first = next(i for i in range(p) if abs(std[i]) >= size * (1 - mpf('1e-9')))
        sign = -1 if std[first] < 0 else 1
        coefs.append([out(sign * a[i] / d[i]) for i in range(p)])
        standard.append([out(sign * x) for x in std])
    out_['eigenvalues'] = [out(x) for x in lam]
    out_['proportion'] = [out(x / trace) if trace > 0 else None for x in lam]
    out_['vectors'] = coefs
    out_['standardized'] = standard
    return out_


def manova(ys, covariates, factors, terms):
    """Everything StatLab reports, from complete rows."""
    n, p, c = len(ys[0]), len(ys), len(covariates)
    Y = [[Fraction(v) for v in y] for y in ys]
    columns = design(terms, covariates, factors, n)
    # Aliased columns, in order: exact combinations of the ones before (no case is nearly so).
    keep = []
    for j, (t, column) in enumerate(columns):
        trial = [columns[i][1] for i in keep] + [column]
        k = len(trial)
        if k <= n and solve([[sum(a * b for a, b in zip(trial[i], trial[l])) for l in range(k)] for i in range(k)],
                            [[Fraction(0)] for _ in range(k)]) is not None:
            keep.append(j)
    rank = len(keep)
    v = n - rank
    b, inverse, e = residuals([columns[j][1] for j in keep], Y)
    E = cross(e)
    means_total = [sum(y) / n for y in Y]
    total = [sum((x - m) ** 2 for x in y) for y, m in zip(Y, means_total)]
    result = {
        'n': n, 'rank': rank, 'dfError': v,
        'error': [[out(x) for x in row] for row in E],
        'sds': [out(sqrt(big(E[i][i] / v))) for i in range(p)],
        'partial': [[1.0 if i == j else out(big(E[i][j]) / sqrt(big(E[i][i] * E[j][j]))) for j in range(p)] for i in range(p)],
        'terms': [], 'responses': [],
    }
    hypotheses = []
    for t in range(len(terms)):
        own = [j for j in keep if columns[j][0] == t]
        if not own:
            result['terms'].append({'term': t, 'df': 0})
            hypotheses.append(None)
            continue
        less = cross(residuals([columns[j][1] for j in keep if columns[j][0] != t], Y)[2])
        H = [[less[i][j] - E[i][j] for j in range(p)] for i in range(p)]
        hypotheses.append((len(own), H))
        result['terms'].append({'term': t, 'df': len(own), 'h': [[out(x) for x in row] for row in H], **tests(H, E, len(own), v)})
    for i in range(p):
        mse = E[i][i] / v
        lines = []
        for entry in hypotheses:
            if entry is None:
                lines.append({'ss': None, 'ms': None, 'f': None, 'p': None})
                continue
            df, H = entry
            ms = H[i][i] / df
            f = big(ms / mse)
            lines.append({'ss': out(H[i][i]), 'ms': out(ms), 'f': out(f), 'p': out(f_tail(f, df, v))})
        result['responses'].append({
            'terms': lines, 'errorSs': out(E[i][i]), 'errorMs': out(mse), 'total': out(total[i]), 's': out(sqrt(big(mse))),
            'rSquared': out(1 - E[i][i] / total[i]), 'rSquaredAdj': out(1 - mse / (total[i] / (n - 1))),
        })
    # The fitted means of each term of factors alone, and the comparisons of each factor's.
    if rank < len(columns):
        result['means'] = result['comparisons'] = None
        return result, hypotheses, E
    centers = [sum(Fraction(x) for x in col) / n for col in covariates]
    result['means'], result['comparisons'] = [], []
    Er = [[big(E[i][j]) for j in range(p)] for i in range(p)]
    for t, term in enumerate(terms):
        if any(f < c for f in term):
            continue
        cats = [f - c for f in term]
        entries, rows = [], []
        for levels in itertools.product(*[range(len(factors[g]['levels'])) for g in cats]):
            row = [Fraction(1)]
            for other in terms:
                ocats = [f - c for f in other if f >= c]
                oconts = [f for f in other if f < c]
                for lv in itertools.product(*[range(len(factors[g]['levels']) - 1) for g in ocats]):
                    value = Fraction(1)
                    for f in oconts:
                        value *= centers[f]
                    for g, level in zip(ocats, lv):
                        if g not in cats:
                            value *= 0
                        else:
                            at, last = levels[cats.index(g)], len(factors[g]['levels']) - 1
                            value *= 1 if at == level else -1 if at == last else 0
                    row.append(value)
            count = sum(1 for i in range(n) if all(factors[g]['codes'][i] == at for g, at in zip(cats, levels)))
            entries.append({'levels': list(levels), 'n': count, 'means': [out(sum(x * y for x, y in zip(row, b[i]))) for i in range(p)]})
            rows.append(row)
        result['means'].append({'term': t, 'means': entries})
        if len(cats) != 1:
            continue
        pairs = []
        k = len(rows)
        many = k * (k - 1) // 2
        d = [sqrt(Er[i][i]) for i in range(p)]
        for i in range(k):
            for j in range(i + 1, k):
                contrast = [x - y for x, y in zip(rows[j], rows[i])]
                h = big(sum(contrast[a] * inverse[a][z] * contrast[z] for a in range(rank) for z in range(rank)))
                diff = [big(sum(x * y for x, y in zip(contrast, b[r]))) / d[r] for r in range(p)]
                S = matrix(p, p)
                for a in range(p):
                    for z in range(p):
                        S[a, z] = Er[a][z] / d[a] / d[z]
                w = mp.lu_solve(S, matrix(diff))
                t2 = v * sum(diff[a] * w[a] for a in range(p)) / h
                f = t2 * (v - p + 1) / (p * v)
                tail = f_tail(f, p, v - p + 1)
                pairs.append({'i': i, 'j': j, 't2': out(t2), 'f': out(f), 'p': out(tail), 'adjusted': out(min(mpf(1), many * tail))})
        result['comparisons'].append({'term': t, 'factor': cats[0], 'df1': p, 'df2': v - p + 1, 'pairs': pairs})
    return result, hypotheses, E


def statsmodels_agrees(name, ys, covariates, factors, terms, result):
    """statsmodels' four statistics, and its F for Wilks, Pillai and Roy."""
    columns = [[float(v) for v in column] for _, column in design(terms, covariates, factors, len(ys[0]))]
    owner = [t for t, _ in design(terms, covariates, factors, len(ys[0]))]
    x = np.array(columns).T
    y = np.array(ys).T
    # In units of each response's own spread, so near-singular warnings don't arise from units.
    y = (y - y.mean(0)) / y.std(0)
    x[:, 1:] = x[:, 1:] / np.abs(x[:, 1:]).max(0)
    fit = _multivariate_ols_fit(y, x)
    for t, term in enumerate(result['terms']):
        if term['df'] == 0:
            continue
        L = np.array([[1.0 if j == place else 0.0 for j in range(len(owner))] for place in range(len(owner)) if owner[place] == t])
        table = _multivariate_ols_test([(str(t), L, None, None)], fit, [f'x{j}' for j in range(len(owner))],
                                       [f'y{j}' for j in range(len(ys))])[str(t)]['stat']
        for label, key in (("Wilks' lambda", 'wilks'), ("Pillai's trace", 'pillai'), ('Hotelling-Lawley trace', 'hotelling'),
                           ("Roy's greatest root", 'roy')):
            mine = term[key]
            theirs = float(table.loc[label, 'Value'])
            check(abs(theirs - mine['value']) <= 1e-7 * (1 + abs(mine['value'])), f'{name}: statsmodels {label} {theirs} {mine["value"]}')
            if key != 'hotelling':
                f = float(table.loc[label, 'F Value'])
                check(abs(f - mine['f']) <= 1e-6 * (1 + abs(mine['f'])), f'{name}: statsmodels F of {label} {f} {mine["f"]}')


def factor(names, values):
    return {'levels': names, 'codes': [names.index(v) for v in values]}


# Johnson and Wichern, Table 6.4: plastic film (tear resistance, gloss, opacity); rate of
# extrusion low (-10%) and high (10%), additive 1.0% and 1.5%, five films a cell.
FILM = [
    [6.5, 6.2, 5.8, 6.5, 6.5, 6.9, 7.2, 6.9, 6.1, 6.3, 6.7, 6.6, 7.2, 7.1, 6.8, 7.1, 7.0, 7.2, 7.5, 7.6],
    [9.5, 9.9, 9.6, 9.6, 9.2, 9.1, 10.0, 9.9, 9.5, 9.4, 9.1, 9.3, 8.3, 8.4, 8.5, 9.2, 8.8, 9.7, 10.1, 9.2],
    [4.4, 6.4, 3.0, 4.1, 0.8, 5.7, 2.0, 3.9, 1.9, 5.7, 2.8, 4.1, 3.8, 1.6, 3.4, 8.4, 5.2, 6.9, 2.7, 1.9],
]
RATE = factor(['low', 'high'], ['low'] * 10 + ['high'] * 10)
ADDITIVE = factor(['1.0%', '1.5%'], (['1.0%'] * 5 + ['1.5%'] * 5) * 2)

# The Learn article's three grades of ABS, six bars each.
STRENGTH = [53.4, 49.9, 49.8, 54.2, 51.1, 53.8, 49.7, 52.5, 53.9, 51.8, 54.1, 54.9, 52.1, 48.5, 51.0, 51.8, 49.5, 51.9]
ELONGATION = [19.4, 16.4, 15.6, 19.3, 17.1, 17.2, 13.9, 15.7, 18.0, 14.9, 17.0, 17.6, 17.2, 14.4, 19.3, 18.5, 17.9, 19.8]
GRADE = factor(['A', 'B', 'C'], ['A'] * 6 + ['B'] * 6 + ['C'] * 6)


def main():
    cases = []

    def case(name, ys, factors, terms, covariates=(), sm=True):
        covariates = [list(col) for col in covariates]
        result, hypotheses, E = manova(ys, covariates, factors, terms)
        cases.append({'name': name, 'input': {'responses': ys, 'continuous': covariates, 'categorical': factors, 'terms': terms},
                      'output': result})
        if sm:
            statsmodels_agrees(name, ys, covariates, factors, terms, result)
        return result, hypotheses, E

    def refused(name, ys, factors, terms, why, covariates=()):
        cases.append({'name': name, 'input': {'responses': ys, 'continuous': [list(c) for c in covariates], 'categorical': factors,
                                              'terms': terms}, 'refused': why})

    small = [[9.0, 6.0, 9.0, 0.0, 2.0, 3.0, 1.0, 2.0], [3.0, 2.0, 7.0, 4.0, 0.0, 8.0, 9.0, 7.0]]
    got, hyp, E = case('Johnson and Wichern, Example 6.9: three small groups', small,
                       [factor(['1', '2', '3'], ['1'] * 3 + ['2'] * 2 + ['3'] * 3)], [[0]])
    check(hyp[0][1] == [[78, -12], [-12, 48]] and E == [[10, 1], [1, 24]], 'Example 6.9 matrices')
    check(abs(got['terms'][0]['wilks']['value'] - 239 / 6215) < 1e-15, "Example 6.9 Wilks' lambda")
    check(round(got['terms'][0]['wilks']['f'], 2) == 8.20 or round(got['terms'][0]['wilks']['f'], 2) == 8.19, 'Example 6.9 F')

    got, hyp, E = case('Johnson and Wichern, Example 6.13: plastic film', FILM, [RATE, ADDITIVE], [[0], [1], [0, 1]])
    printed = [
        [[1.7405, -1.5045, 0.8555], [-1.5045, 1.3005, -0.7395], [0.8555, -0.7395, 0.4205]],
        [[0.7605, 0.6825, 1.9305], [0.6825, 0.6125, 1.7325], [1.9305, 1.7325, 4.9005]],
        [[0.0005, 0.0165, 0.0445], [0.0165, 0.5445, 1.4685], [0.0445, 1.4685, 3.9605]],
    ]
    for (df, H), table in zip(hyp, printed):
        check(df == 1 and all(abs(float(a) - b) < 5e-5 for r, q in zip(H, table) for a, b in zip(r, q)), 'Example 6.13 H')
    table = [[1.7640, 0.0200, -3.0700], [0.0200, 2.6280, -0.5520], [-3.0700, -0.5520, 64.9240]]
    check(all(abs(float(a) - b) < 5e-5 for r, q in zip(E, table) for a, b in zip(r, q)), 'Example 6.13 E')
    check([round(t['wilks']['value'], 4) for t in got['terms']] == [0.3819, 0.5230, 0.7771], 'Example 6.13 Wilks')
    check([round(t['wilks']['f'], 2) for t in got['terms']] == [7.55, 4.26, 1.34], 'Example 6.13 F')
    check(all(t['wilks']['df1'] == 3 and t['wilks']['df2'] == 14 for t in got['terms']), 'Example 6.13 degrees of freedom')

    got, _, _ = case('The Learn article: three grades of ABS', [STRENGTH, ELONGATION], [GRADE], [[0]])
    term = got['terms'][0]
    check([round(term[k]['value'], 4) for k in ('wilks', 'pillai', 'hotelling')] == [0.2944, 0.7145, 2.3668], 'ABS statistics')
    check([round(term[k]['f'], 2) for k in ('wilks', 'pillai', 'hotelling')] == [5.90, 4.17, 7.69], 'ABS F')
    check(round(term['roy']['value'], 3) == 2.354 and [round(v, 3) for v in term['vectors'][0]] == [0.908, -0.953], 'ABS root')

    case('Plastic film, main effects only', FILM, [RATE, ADDITIVE], [[0], [1]])
    case('Plastic film: rate alone, two groups', FILM, [RATE], [[0]])
    # Tear and gloss with opacity a covariate, whose slope is a term of its own.
    case('Plastic film with a covariate', FILM[:2], [RATE, ADDITIVE], [[0], [1], [2], [1, 2]], covariates=[FILM[2]])
    case('A covariate alone with a factor', [STRENGTH, ELONGATION], [GRADE], [[0], [1]],
         covariates=[[23.1, 22.8, 23.4, 23.0, 22.7, 23.3, 23.5, 22.9, 23.2, 22.6, 23.1, 23.4, 22.8, 23.0, 23.3, 22.9, 23.2, 22.7]])

    rng = random.Random(611)

    def noise(n, sd=1.0, places=2):
        return [round(rng.gauss(0, sd), places) for _ in range(n)]

    # Six responses by five groups: s = 4, both past the exact cases.
    g5 = factor(['a', 'b', 'c', 'd', 'e'], [x for x in 'abcde' for _ in range(5)])
    base = noise(25)
    six = [[round(10 + base[i] * (0.4 + 0.2 * j) + g5['codes'][i] * 0.3 * (j % 3) + e, 2) for i, e in enumerate(noise(25))] for j in range(6)]
    case('Six responses by five groups', six, [g5], [[0]])
    # Two responses by five groups, unbalanced; a factor of three crossed with one of two, unbalanced.
    order = [0, 0, 0, 1, 1, 2, 2, 2, 2, 3, 3, 4, 4, 4, 4, 4]
    case('Unbalanced groups', [[round(5 + 0.8 * c + e, 2) for c, e in zip(order, noise(16))], [round(2 - 0.3 * c + e, 2) for c, e in zip(order, noise(16))]],
         [{'levels': ['a', 'b', 'c', 'd', 'e'], 'codes': order}], [[0]])
    a = [0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 0, 1, 2]
    b = [0, 0, 1, 1, 0, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 0, 1, 0]
    two = [{'levels': ['x', 'y', 'z'], 'codes': a}, {'levels': ['p', 'q'], 'codes': b}]
    ys = [[round(20 + 2 * u - v + 0.5 * u * v + e, 2) for u, v, e in zip(a, b, noise(18))] for _ in range(3)]
    case('Two crossed factors, unbalanced', ys, two, [[0], [1], [0, 1]])
    # A combination never run: its interaction's last column is aliased.
    keep = [i for i in range(18) if not (a[i] == 2 and b[i] == 1)]
    gap = [{'levels': f['levels'], 'codes': [f['codes'][i] for i in keep]} for f in two]
    case('An empty cell', [[y[i] for i in keep] for y in ys], gap, [[0], [1], [0, 1]], sm=False)
    # Three factors, every interaction.
    cells = [(i, j, k) for i in range(2) for j in range(2) for k in range(3) for _ in range(2)]
    three = [{'levels': ['0', '1'], 'codes': [c[0] for c in cells]}, {'levels': ['0', '1'], 'codes': [c[1] for c in cells]},
             {'levels': ['0', '1', '2'], 'codes': [c[2] for c in cells]}]
    full = [[0], [1], [2], [0, 1], [0, 2], [1, 2], [0, 1, 2]]
    case('Three factors, every interaction', [[round(50 + 3 * c[0] - 2 * c[1] * c[2] + e, 1) for c, e in zip(cells, noise(24, 1.5, 1))] for _ in range(4)],
         three, full)
    # Values far from 0, and near the ends of the doubles.
    film = [RATE, ADDITIVE]
    case('Values a billion off', [[1e9 + v for v in y] for y in FILM], film, [[0], [1], [0, 1]])
    case('Values near 1e150', [[v * 1e149 for v in y] for y in FILM], film, [[0], [1], [0, 1]])
    case('Values near 1e-150', [[v * 1e-151 for v in y] for y in FILM], film, [[0], [1], [0, 1]])
    case('Mixed scales', [[v * 1e120 for v in FILM[0]], [v * 1e-120 for v in FILM[1]], FILM[2]], film, [[0], [1]])
    # Groups whose means are the same: no difference at all.
    case('Equal means', [[1.0, 3.0, 2.0, 1.0, 3.0, 2.0, 2.0, 1.0, 3.0], [4.0, 5.0, 9.0, 9.0, 4.0, 5.0, 4.0, 9.0, 5.0]],
         [factor(['a', 'b', 'c'], [x for x in 'abc' for _ in range(3)])], [[0]], sm=False)
    # Groups' means exactly on a line in the responses: the second eigenvalue is 0.
    d = [-1.0, 1.0, 0.0, 0.0]
    e = [0.0, 0.5, -1.0, 0.5]
    case('Means on a line', [[10.0 + g + d[i] for g in (0, 1, 3) for i in range(4)], [20.0 + 2 * g + e[i] for g in (0, 1, 3) for i in range(4)]],
         [factor(['a', 'b', 'c'], [x for x in 'abc' for _ in range(4)])], [[0]])
    # Groups far apart.
    case('Groups far apart', [[1000.0 * g + d[i] for g in (0, 1, 3) for i in range(4)], [-500.0 * g * g + e[i] for g in (0, 1, 3) for i in range(4)]],
         [factor(['a', 'b', 'c'], [x for x in 'abc' for _ in range(4)])], [[0]], sm=False)
    # The fewest rows: as many error degrees of freedom as responses.
    case('The fewest rows', [[1.0, 2.0, 4.0, 3.0], [2.0, 1.0, 1.0, 5.0]], [factor(['a', 'b'], ['a', 'a', 'b', 'b'])], [[0]])

    one = [factor(['a', 'b'], ['a', 'a', 'a', 'b', 'b', 'b'])]
    refused('One response', [[1.0, 2.0, 3.0, 4.0, 5.0, 7.0]], one, [[0]], '2 to 20 responses')
    refused('Too few rows', [[1.0, 2.0, 3.0, 4.0, 5.0, 7.0], [2.0, 1.0, 5.0, 3.0, 3.0, 4.0], [1.0, 1.0, 2.0, 5.0, 4.0, 4.0],
                             [3.0, 1.0, 2.0, 6.0, 4.0, 2.0], [8.0, 1.0, 9.0, 5.0, 4.0, 7.0]], one, [[0]], 'as many error degrees of freedom as responses')
    refused('A response the sum of two others', [[1.0, 2.0, 4.0, 4.0, 5.0, 7.0], [2.0, 1.0, 5.0, 3.0, 3.0, 4.0], [3.0, 3.0, 9.0, 7.0, 8.0, 11.0]],
            one, [[0]], 'combination')
    refused('A response with no spread', [[1.0, 2.0, 4.0, 4.0, 5.0, 7.0], [2.0] * 6], one, [[0]], 'same value')
    refused('A response fitted exactly', [[1.0, 2.0, 4.0, 4.0, 5.0, 7.0], [2.0, 2.0, 2.0, 3.0, 3.0, 3.0]], one, [[0]], 'exactly')

    json.dump({'source': 'scripts/references/manova.py (exact fractions and mpmath, 50 digits)', 'cases': cases}, sys.stdout, indent=1,
              ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
