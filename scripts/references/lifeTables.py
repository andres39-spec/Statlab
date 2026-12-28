"""Reference values for survival without a family (P11), in exact fractions and by mpmath.

Kaplan and Meier's estimate S(t) = prod (1 - d/n) over the failure times up to t, n the units on
test just before (one removed at a failure time still counts), with Greenwood's standard error
S sqrt(sum d/(n(n - d))); the area under it up to the last failure with the variance
r/(r - 1) sum A^2 d/(n(n - d)), A the area past each failure and r the failures (Kaplan and Meier,
"Nonparametric Estimation from Incomplete Observations", JASA 53, 1958, 457-481; Lee, Statistical
Methods for Survival Data Analysis, 2nd ed., Wiley, 1992). The life table with units removed in an
interval half exposed there: q = d/(n - c/2), Greenwood's standard error, and at the middle of an
interval of width b the hazard 2q/(b(1 + p)) with standard error
h sqrt((1 - (hb/2)^2)/(n'q)) and the density S q/b with standard error
f sqrt(sum q/(n'p) + p/(n'q)) (Gehan, "Estimating Survival Functions from the Life Table", Journal
of Chronic Diseases 21, 1969, 629-644). The log-rank test (Mantel, 1966) and the Wilcoxon test
weighted by the units at risk (Gehan, 1965; Breslow, 1970), each with the hypergeometric variance,
all in exact fractions, the p-value by mpmath at 40 digits. The plotting positions as common
quality software's help gives them: Johnson's adjusted ranks, Herd and Johnson's, and Kaplan and
Meier's with their middles, in exact fractions.

Turnbull's estimate ("The Empirical Distribution Function with Arbitrarily Grouped, Censored and
Truncated Data", JRSS B 38, 1976, 290-295) maximizes sum w ln(sum_j a_ij p_j) over the chances of
the innermost intervals. Here the maximum is found by his self-consistent steps in NumPy (up to
200,000 of them), then by Newton's method at 40 digits on the intervals left with a chance, and
checked by the conditions that settle it: sum_i w_i a_ij / P_i = n where p_j > 0 and at most n
where p_j = 0.

Checked against:
- The e-Handbook's Kaplan-Meier example (section 8.2.1.5: 20 units, R(181) = 19/20 x 18/19 x
  16/17 x 15/16 x 13/14 x 10/11).
- Freireich's remission times of leukemia under 6-MP and placebo (Blood 21, 1963), as every
  textbook works them: S = 0.857, 0.807, 0.753, 0.690, 0.627, 0.538 and 0.448, and the log-rank
  chi-square 16.79 (Lawless, Statistical Models and Methods for Lifetime Data).
- The radiotherapy patients of the breast cosmesis study (Finkelstein and Wolfe, Biometrics 41,
  1985; Klein and Moeschberger, Survival Analysis, 2nd ed., section 5.2), whose Turnbull estimate
  every textbook prints as 0.954, 0.920, 0.832, 0.761, 0.668, 0.586 and 0.467 (0.4656 here).
- statsmodels' SurvfuncRight and survdiff (log-rank and Gehan-Breslow) on seeded samples.
- With exact and right-censored times only, Turnbull's estimate is Kaplan and Meier's.

The output is src/analyses/references/life-tables.json. Run from the repository root:

    python3 scripts/references/lifeTables.py > src/analyses/references/life-tables.json
"""
import json, random, sys
from fractions import Fraction as F

import mpmath as mp
import numpy as np
from statsmodels.duration.survfunc import SurvfuncRight, survdiff

mp.mp.dps = 40
INF = float('inf')


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(x):
    return float(x) if isinstance(x, F) else float(mp.mpf(x))


def root(x):
    """The square root of a fraction, as a double."""
    return float(mp.sqrt(mp.mpf(x.numerator) / x.denominator))


def exact(ts, w=1):
    return [('exact', t, None, w) for t in ts]


def right(ts, w=1):
    return [('right', t, None, w) for t in ts]


def steps(data):
    """(time, at risk, failed, S, sum d/(n(n-d)) or None) at each failure time, in fractions."""
    times = sorted({t for k, t, _, _ in data if k == 'exact'})
    out, s, total = [], F(1), F(0)
    for t in times:
        n = sum(F(w) for _, u, _, w in data if u >= t)
        d = sum(F(w) for k, u, _, w in data if k == 'exact' and u == t)
        s *= (n - d) / n
        total = total + d / (n * (n - d)) if n > d and total is not None else None
        out.append((t, n, d, s, total))
    return out


def kaplan_meier(name, data):
    rows = steps(data)
    area, areas = F(0), []
    for i in reversed(range(len(rows))):
        areas.insert(0, area)
        before = (F(0), F(1)) if i == 0 else (F(rows[i - 1][0]), rows[i - 1][3])
        area += (F(rows[i][0]) - before[0]) * before[1]
    r = sum(row[2] for row in rows)
    var = sum(a * a * d / (n * (n - d)) for a, (_, n, d, _, _) in zip(areas, rows) if n > d)
    last = rows[-1]
    entry = {'name': name, 'data': [list(d) for d in data],
             'steps': [[t, number(n), number(d), number(s), 0.0 if g is None else number(s) * root(g)] for t, n, d, s, g in rows],
             'mean': [number(area), root(var * r / (r - 1)) if r > 1 else None, last[0] if last[3] > 0 or any(k == 'right' and t > last[0] for k, t, _, _ in data) else None]}
    if all(w == 1 for *_, w in data):
        f = SurvfuncRight([t for _, t, _, _ in data], [int(k == 'exact') for k, *_ in data])
        for i, row in enumerate(entry['steps']):
            check(abs(f.surv_prob[i] - row[3]) < 1e-12 and (row[3] == 0 or abs(f.surv_prob_se[i] - row[4]) < 1e-12), f'{name}: statsmodels')
    # The plotting positions, one for each failed unit.
    units = sorted(((t, k != 'exact') for k, t, _, w in data for _ in range(int(w))), key=lambda u: u)
    if all(w == int(w) for *_, w in data):
        n = len(units)
        rank, herd, km = F(0), F(1), F(1)
        positions = {'median': [], 'herd': [], 'modified': [], 'kaplan': []}
        for i, (t, censored) in enumerate(units, 1):
            if censored:
                continue
            left = n - i + 1
            rank = (left * rank + n + 1) / F(left + 1)
            positions['median'].append([t, number((rank - F(3, 10)) / (n + F(4, 10)))])
            herd *= F(left, left + 1)
            positions['herd'].append([t, number(1 - herd)])
            before, km = km, km * F(left - 1, left)
            positions['modified'].append([t, number(1 - (before + km) / 2)])
            positions['kaplan'].append([t, number(1 - km if km > 0 else 1 - before / 10)])
        entry['positions'] = positions
    return entry


def life_table(name, data, cuts):
    d, c = [F(0)] * len(cuts), [F(0)] * len(cuts)
    for kind, a, b, w in data:
        t = F(a) if kind in ('exact', 'right') else (F(a) + F(cuts[0])) / 2 if kind == 'left' else (F(a) + F(b)) / 2
        i = max(i for i, x in enumerate(cuts) if x <= t)
        (c if kind == 'right' else d)[i] += F(w)
    n, s, total, rows = sum(d) + sum(c), F(1), F(0), []
    for i, start in enumerate(cuts):
        m = n - c[i] / 2
        row = [start, cuts[i + 1] if i + 1 < len(cuts) else None, number(n), number(d[i]), number(c[i])]
        if m > 0:
            q, p = d[i] / m, 1 - d[i] / m
            before, old = s, total
            s *= p
            if p > 0:
                total += q / (m * p)
            row += [number(q), root(q * p / m), number(s), number(s) * root(total) if s > 0 else 0.0]
            if i + 1 < len(cuts):
                width = F(cuts[i + 1]) - F(start)
                h, f = 2 * q / (width * (1 + p)), before * q / width
                if q > 0:
                    row += [number(h), number(h) * root((1 - (h * width / 2) ** 2) / (m * q)), number(f), number(f) * root(old + p / (m * q))]
                else:
                    row += [0.0, 0.0, 0.0, 0.0]
            else:
                row += [None] * 4
        else:
            row += [None, None, number(s), number(s) * root(total) if s > 0 else 0.0] + [None] * 4
        rows.append(row)
        n -= d[i] + c[i]
    return {'name': name, 'data': [list(x) for x in data], 'cuts': cuts, 'rows': rows}


def solve(a, b):
    """x with a x = b in fractions."""
    m = [row[:] + [y] for row, y in zip(a, b)]
    k = len(m)
    for i in range(k):
        j = next(j for j in range(i, k) if m[j][i] != 0)
        m[i], m[j] = m[j], m[i]
        m[i] = [x / m[i][i] for x in m[i]]
        for r in range(k):
            if r != i:
                m[r] = [x - m[r][i] * y for x, y in zip(m[r], m[i])]
    return [row[-1] for row in m]


def comparison(name, samples):
    g = len(samples)
    everything = [x for s in samples for x in s]
    times = sorted({t for k, t, _, _ in everything if k == 'exact'})
    out = {'name': name, 'samples': [[list(x) for x in s] for s in samples]}
    for key, weigh in [('logRank', False), ('wilcoxon', True)]:
        u, v = [F(0)] * g, [[F(0)] * g for _ in range(g)]
        observed, expected = [F(0)] * g, [F(0)] * g
        for t in times:
            n = [sum(F(w) for _, x, _, w in s if x >= t) for s in samples]
            d = [sum(F(w) for k, x, _, w in s if k == 'exact' and x == t) for s in samples]
            N, D = sum(n), sum(d)
            w = N if weigh else F(1)
            for i in range(g):
                observed[i] += d[i]
                expected[i] += n[i] * D / N
                u[i] += w * (d[i] - n[i] * D / N)
                if N > 1:
                    for j in range(g):
                        v[i][j] += w * w * D * (N - D) / (N - 1) * n[i] / N * ((1 if i == j else 0) - n[j] / N)
        k = g - 1
        x = solve([row[:k] for row in v[:k]], u[:k])
        chi = sum(a * b for a, b in zip(x, u))
        out[key] = {'excess': [number(x) for x in u], 'observed': [number(x) for x in observed], 'expected': [number(x) for x in expected],
                    'chiSquare': number(chi), 'df': k,
                    'p': float(mp.gammainc(mp.mpf(k) / 2, mp.mpf(chi.numerator) / chi.denominator / 2, regularized=True))}
    if all(w == 1 for *_, w in everything):
        t = [x[1] for x in everything]
        s = [int(x[0] == 'exact') for x in everything]
        group = [i for i, sample in enumerate(samples) for _ in sample]
        for key, kind in [('logRank', None), ('wilcoxon', 'gb')]:
            chi, p = survdiff(t, s, group, weight_type=kind) if kind else survdiff(t, s, group)
            check(abs(chi - out[key]['chiSquare']) < 1e-9 and abs(p - out[key]['p']) < 1e-9, f'{name}: statsmodels\' {key}')
    return out


def turnbull(name, data):
    # (a, b] with a exact time as [t, t]: ends in order at the same place are an exact start, an
    # end, an open start.
    records = []
    for kind, a, b, w in data:
        records.append({'exact': ((a, 0), (a, 1)), 'right': ((a, 2), (INF, 1)), 'left': ((-INF, 0), (a, 1)), 'interval': ((a, 2), (b, 1))}[kind] + (w,))
    ends = sorted([(r[0], 'start') for r in records] + [(r[1], 'end') for r in records])
    inner = sorted({(x[0], y[0]) for x, y in zip(ends, ends[1:]) if x[1] == 'start' and y[1] == 'end'})
    A = np.array([[float(r[0] <= m[0] and m[1] <= r[1]) for m in inner] for r in records])
    w = np.array([float(r[2]) for r in records])
    n = w.sum()
    p = np.full(len(inner), 1 / len(inner))
    for i in range(200000):
        P = A @ p
        d = A.T @ (w / P)
        p = p * d / n
        if i % 100 == 0 and np.max(np.abs(p * (d / n - 1))) < 1e-15:
            break
    keep = [j for j in range(len(inner)) if p[j] > 1e-7]
    x = [mp.mpf(float(p[j])) for j in keep]
    rows = [([k for k, j in enumerate(keep) if A[i][j]], mp.mpf(float(w[i]))) for i in range(len(records))]
    for _ in range(60):
        P = [mp.fsum(x[k] for k in members) for members, _ in rows]
        g = [mp.fsum(wt / P[i] for i, (members, wt) in enumerate(rows) if k in members) for k in range(len(keep))]
        h = mp.matrix(len(keep) + 1, len(keep) + 1)
        for i, (members, wt) in enumerate(rows):
            for a in members:
                for b in members:
                    h[a, b] += wt / P[i] ** 2
        for k in range(len(keep)):
            h[k, len(keep)] = h[len(keep), k] = 1
        step = mp.lu_solve(h, mp.matrix(g + [1 - mp.fsum(x)]))
        x = [a + s for a, s in zip(x, step)]
        if max(abs(s) for s in list(step)[:-1]) < mp.mpf(10) ** -30:
            break
    check(min(x) > 0, f'{name}: a chance below 0')
    P = [mp.fsum(x[k] for k in members) for members, _ in rows]
    slopes = [mp.fsum(wt / P[i] for i, (_, wt) in enumerate(rows) if A[i][j]) for j in range(len(inner))]
    for j, s in enumerate(slopes):
        check(abs(s / n - 1) < 1e-12 if j in keep else s < n * (1 + 1e-9), f'{name}: the conditions at the maximum')
    return {'name': name, 'data': [list(d) for d in data], 'logLikelihood': float(mp.fsum(wt * mp.log(P[i]) for i, (_, wt) in enumerate(rows))),
            'masses': [[None if inner[j][0][0] == -INF else inner[j][0][0], None if inner[j][1][0] == INF else inner[j][1][0], float(v),
                        float(mp.sqrt(v * (1 - v) / mp.mpf(n)))] for j, v in zip(keep, x)]}


HANDBOOK = exact([10, 32, 56, 98, 122, 181]) + right([50, 100, 125, 150]) + right([200], 10)
SIX_MP = exact([6, 6, 6, 7, 10, 13, 16, 22, 23]) + right([6, 9, 10, 11, 17, 19, 20, 25, 32, 32, 34, 35])
PLACEBO = exact([1, 1, 2, 2, 3, 4, 4, 5, 5, 8, 8, 8, 8, 11, 11, 12, 12, 15, 17, 22, 23])
FANS = exact([455, 760, 935, 1080, 1195, 1310, 1440, 1570, 1785]) + right([2000], 3)

# Months to breast retraction after radiotherapy, between two visits.
COSMESIS = [('left', b, None, 1) if a == 0 else ('interval', a, b, 1) for a, b in
            [(0, 7), (0, 8), (0, 5), (4, 11), (5, 12), (5, 11), (6, 10), (7, 16), (7, 14), (11, 15), (11, 18), (17, 25), (17, 25), (19, 35), (18, 26),
             (25, 37), (26, 40), (27, 34), (36, 44), (36, 48), (37, 44)]] + \
    right([15, 17, 18, 22, 24, 24, 32, 33, 34, 36, 36, 37, 37, 37, 38, 40, 45, 46, 46, 46, 46, 46, 46, 46, 46])


def main():
    rng = random.Random(20261226)

    def sample(n, scale, limit, whole=False):
        out = []
        for _ in range(n):
            t = rng.weibullvariate(scale, 1.7)
            t = float(round(t)) if whole else round(t, 1)
            c = round(rng.uniform(0.3, 1.6) * limit, 0)
            out.append(('exact', max(t, 1.0), None, 1) if t <= c else ('right', c, None, 1))
        return out

    kaplan = [kaplan_meier('e-Handbook 8.2.1.5', HANDBOOK), kaplan_meier('6-MP', SIX_MP), kaplan_meier('placebo', PLACEBO), kaplan_meier('fan bearings', FANS),
              kaplan_meier('one failure', exact([5]) + right([9])), kaplan_meier('one unit', exact([5.5])),
              kaplan_meier('weights', [('exact', 3.0, None, 2.5), ('right', 3.0, None, 1.0), ('exact', 8.0, None, 0.5), ('right', 9.5, None, 4.0)])]
    check(abs(kaplan[0]['steps'][-1][3] - float(F(19, 20) * F(18, 19) * F(16, 17) * F(15, 16) * F(13, 14) * F(10, 11))) < 1e-15, 'e-Handbook 8.2.1.5')
    check([f'{s[3]:.3f}' for s in kaplan[1]['steps']] == ['0.857', '0.807', '0.753', '0.690', '0.627', '0.538', '0.448'], '6-MP')
    for i in range(6):
        kaplan.append(kaplan_meier(f'seeded {i + 1}', sample(5 + 9 * i, 100, 110, i % 2 == 0)))

    tables = [life_table('e-Handbook 8.2.1.5', HANDBOOK, [0, 50, 100, 150, 200]), life_table('6-MP', SIX_MP, [0, 5, 10, 15, 20, 25]),
              life_table('fan bearings', FANS, [0, 500, 1000, 1500, 2000]),
              life_table('inspections', [('left', 100, None, 3), ('interval', 100, 200, 7), ('interval', 200, 300, 12), ('interval', 300, 400, 11),
                                         ('interval', 400, 600, 14), ('right', 600, None, 13)], [0, 100, 200, 300, 400, 600]),
              life_table('nothing left', exact([3, 8, 12]), [0, 5, 10, 15, 20])]

    tests = [comparison('6-MP against placebo', [SIX_MP, PLACEBO])]
    check(f"{tests[0]['logRank']['chiSquare']:.2f}" == '16.79', 'the log-rank test of 6-MP')
    for i, groups in enumerate([2, 3, 2, 4, 5]):
        tests.append(comparison(f'seeded {i + 1}', [sample(8 + 3 * j, 80 + 25 * j, 120, True) for j in range(groups)]))
    tests.append(comparison('weights', [[('exact', 3.0, None, 2), ('exact', 5.0, None, 3), ('right', 9.0, None, 5)],
                                        [('exact', 4.0, None, 4), ('exact', 5.0, None, 1), ('right', 6.0, None, 2)]]))

    # Made up: units looked at when someone passed by.
    overlapping = []
    for i in range(40):
        t = rng.weibullvariate(30, 1.8)
        looks = sorted({rng.randrange(2, 60) for _ in range(rng.randrange(1, 6))})
        before = [x for x in looks if x < t]
        after = [x for x in looks if x >= t]
        overlapping.append(('right', before[-1], None, 1) if not after else ('left', after[0], None, 1) if not before else ('interval', before[-1], after[0], 1))
    turnbulls = [turnbull('breast cosmesis', COSMESIS), turnbull('fan bearings', FANS), turnbull('6-MP', SIX_MP),
                 turnbull('inspections', [('left', 100, None, 3), ('interval', 100, 200, 7), ('interval', 200, 300, 12), ('interval', 300, 400, 11),
                                          ('interval', 400, 600, 14), ('right', 600, None, 13)]),
                 turnbull('looked at now and then', overlapping),
                 turnbull('every kind', exact([5, 9, 9, 14]) + right([7, 12, 20]) + [('left', 4, None, 2), ('left', 10, None, 1), ('interval', 3, 8, 2),
                                                                                    ('interval', 9, 14, 1), ('interval', 8, 11, 3)]),
                 turnbull('one record', [('interval', 3, 8, 2)])]
    left = 1.0
    for (_, _, p, _), printed in zip(turnbulls[0]['masses'], [0.954, 0.920, 0.832, 0.761, 0.668, 0.586, 0.467]):
        left -= p
        check(abs(left - printed) < 1.5e-3, 'the breast cosmesis study')
    for name, data in [('fan bearings', FANS), ('6-MP', SIX_MP)]:
        t = next(x for x in turnbulls if x['name'] == name)
        s, by = 1.0, {}
        for a, b, p, _ in t['masses']:
            s -= p
            by[b] = s
        for row in steps(data):
            check(abs(by[row[0]] - float(row[3])) < 1e-14, f'{name}: Turnbull is Kaplan and Meier')

    json.dump({'kaplanMeier': kaplan, 'lifeTables': tables, 'tests': tests, 'turnbull': turnbulls}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
