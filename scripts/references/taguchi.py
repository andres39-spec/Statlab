"""
Reference values for StatLab's Stat › DOE › Taguchi design › Analyze Taguchi design
(crates/statlab-engine/src/taguchi.rs), worked out with mpmath at 50 significant digits from the
methods of Phadke's Quality Engineering Using Robust Design (1989, chapters 3 to 5):

- The rows used: every factor has a level and every response a value.
- Each run's signal-to-noise ratio in decibels: larger is better, -10 log10(sum(1/y^2)/n); smaller
  is better, -10 log10(sum(y^2)/n); nominal is best, 10 log10(mean^2/s^2); nominal is best by the
  spread, -10 log10(s^2). None where it cannot be taken (a 0 for larger is better, every value 0
  for smaller is better, no spread, or a mean of 0 for nominal is best).
- Each run's mean, and its standard deviation with two responses or more.
- The response tables: the average of the ratios, the means and the standard deviations at each
  level of each factor, over the runs that have one; each factor's delta (largest level average
  less smallest) and rank (1 + the number of factors with a larger delta).
- The linear model of the ratios and of the means: a constant and each factor coded against its
  last level present (1 at a level, -1 at the last, 0 elsewhere), by least squares from the
  normal equations; a column is aliased when what is left of it after the columns kept before it
  is at most 1e-30 of its size. The coefficients with t and two-sided p; each factor's sequential
  sum of squares (what its columns add after those before) and adjusted one (the error the fit
  gains without them) with F and p; the error and total; S, R-sq and R-sq(adj).
- The best levels: each factor's level with the highest average ratio (the first of equals), and
  the ratio, mean and standard deviation each linear model predicts there.

The published check: the Learn article's crimped terminals (an L9 with three wire lots, larger is
better: S/N 40.82 to 42.18 dB, crimp height's levels 40.93, 41.87 and 41.98, delta 1.05), which
crates/statlab-engine/tests/taguchi.rs also holds the engine to.

The output is src/analyses/references/taguchi.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/taguchi.py > src/analyses/references/taguchi.json
"""
import json, math, random, sys
import mpmath as mp

mp.mp.dps = 50
ALIAS = mp.mpf('1e-30')
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2
CASES = []


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def t_sf(t, df):
    t, df = mp.mpf(t), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def f_sf(f, d1, d2):
    f, d1, d2 = mp.mpf(f), mp.mpf(d1), mp.mpf(d2)
    return mp.betainc(d2 / 2, d1 / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def solve(a, b):
    """a·x = b by Gauss-Jordan elimination with partial pivoting at 50 digits."""
    k = len(a)
    rows = [list(a[i]) + list(b[i]) for i in range(k)]
    for col in range(k):
        pivot = max(range(col, k), key=lambda r: abs(rows[r][col]))
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        if lead == 0:
            return None
        rows[col] = [v / lead for v in rows[col]]
        for r in range(k):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[col])]
    return [row[k:] for row in rows]


def summarize(values, signal):
    y = [mp.mpf(v) for v in values]
    n = len(y)
    mean = mp.fsum(y) / n
    var = mp.fsum((v - mean) ** 2 for v in y) / (n - 1) if n > 1 else None
    sd = mp.sqrt(var) if var is not None else None
    sn = None
    if signal == 'larger':
        if all(v != 0 for v in y):
            sn = -10 * mp.log10(mp.fsum(1 / v ** 2 for v in y) / n)
    elif signal == 'smaller':
        if any(v != 0 for v in y):
            sn = -10 * mp.log10(mp.fsum(v ** 2 for v in y) / n)
    elif signal == 'nominal':
        if var and mean != 0:
            sn = 10 * mp.log10(mean ** 2 / var)
    elif var:
        sn = -10 * mp.log10(var)
    return sn, mean, sd


def least_squares(X, y):
    """The fit of y on the columns X: kept columns, coefficients, (X'X)^-1, SSE and SST."""
    n = len(y)
    basis, keep, aliased = [], [], []
    for column in X:
        left = list(column)
        for qv, qq in basis:
            proj = mp.fsum(a * b for a, b in zip(left, qv)) / qq
            left = [a - proj * b for a, b in zip(left, qv)]
        size = mp.fsum(v * v for v in column)
        rest = mp.fsum(v * v for v in left)
        if rest <= ALIAS * size or len(keep) >= n:
            aliased.append(True)
        else:
            aliased.append(False)
            keep.append(len(aliased) - 1)
            basis.append((left, rest))
    p = len(keep)
    xtx = [[mp.fsum(X[a][i] * X[b][i] for i in range(n)) for b in keep] for a in keep]
    inverse = solve(xtx, [[mp.mpf(int(i == j)) for j in range(p)] for i in range(p)])
    xty = [mp.fsum(X[a][i] * y[i] for i in range(n)) for a in keep]
    b = [mp.fsum(inverse[i][j] * xty[j] for j in range(p)) for i in range(p)]
    fits = [mp.fsum(b[a] * X[keep[a]][i] for a in range(p)) for i in range(n)]
    sse = mp.fsum((y[i] - fits[i]) ** 2 for i in range(n))
    mean = mp.fsum(y) / n
    sst = mp.fsum((v - mean) ** 2 for v in y)
    return {'keep': keep, 'aliased': aliased, 'b': b, 'inverse': inverse, 'sse': sse, 'sst': sst, 'rank': p}


def model(y, levels_of, counts, at):
    n = len(y)
    present = [[l for l in range(counts[f]) if l in of] for f, of in enumerate(levels_of)]
    X, owner = [[mp.mpf(1)] * n], [None]
    for f, of in enumerate(levels_of):
        last = present[f][-1]
        for level in present[f][:-1]:
            X.append([mp.mpf(1 if l == level else -1 if l == last else 0) for l in of])
            owner.append(f)
    fit = least_squares(X, y)
    flat = fit['sst'] == 0
    sse = mp.mpf(0) if flat or fit['sse'] <= ROUNDING * fit['sst'] else fit['sse']
    df = n - fit['rank']
    mse = sse / df if df > 0 else None

    def coefficient(j):
        if fit['aliased'][j]:
            return None
        if flat:
            return y[0] if j == 0 else mp.mpf(0)
        return fit['b'][fit['keep'].index(j)]

    coefficients = []
    for j in range(len(X)):
        f = owner[j]
        level = None if f is None else present[f][sum(1 for i in range(1, j) if owner[i] == f)]
        b = coefficient(j)
        se = None
        if not fit['aliased'][j] and mse is not None:
            a = fit['keep'].index(j)
            se = mp.sqrt(mse * fit['inverse'][a][a])
        t = b / se if b is not None and se is not None and se > 0 else None
        coefficients.append({'factor': f, 'level': level, 'coefficient': number(b), 'se': number(se), 't': number(t),
                             'p': None if t is None else number(2 * t_sf(abs(t), df))})
    anova, aliased = [], []
    for f in range(len(levels_of)):
        own = [j for j in range(1, len(X)) if owner[j] == f]
        kept = sum(1 for j in own if not fit['aliased'][j])
        if kept < len(present[f]) - 1:
            aliased.append(f)
        before = least_squares([X[j] for j in range(len(X)) if j < (own[0] if own else len(X))], y)
        through = least_squares([X[j] for j in range(len(X)) if j <= (own[-1] if own else 0)], y)
        seq = mp.mpf(0) if flat or not own else max(before['sse'] - through['sse'], mp.mpf(0))
        without = least_squares([X[j] for j in range(len(X)) if j not in own], y)
        dff = fit['rank'] - without['rank']
        ss = mp.mpf(0) if flat else max(without['sse'] - sse, mp.mpf(0))
        ms = ss / dff if dff > 0 else None
        fr = ms / mse if ms is not None and mse is not None and mse > 0 else None
        anova.append({'source': 'factor', 'factor': f, 'df': dff, 'seqSs': number(seq), 'ss': number(ss), 'ms': number(ms),
                      'f': number(fr), 'p': None if fr is None else number(f_sf(fr, dff, df))})
    anova.append({'source': 'error', 'factor': None, 'df': df, 'seqSs': number(sse), 'ss': number(sse), 'ms': number(mse), 'f': None, 'p': None})
    anova.append({'source': 'total', 'factor': None, 'df': n - 1, 'seqSs': number(fit['sst']), 'ss': number(fit['sst']), 'ms': None, 'f': None, 'p': None})
    sst = fit['sst']
    prediction = None
    if at is not None:
        total = coefficient(0)
        for f, level in enumerate(at):
            own = [j for j in range(1, len(X)) if owner[j] == f]
            place = present[f].index(level) if level in present[f] else None
            if total is None or place is None:
                total = None
                break
            if place < len(own):
                c = coefficient(own[place])
                total = None if c is None else total + c
            else:
                for j in own:
                    c = coefficient(j)
                    total = None if c is None or total is None else total - c
        prediction = total
    return {
        'dfError': df,
        'coefficients': coefficients,
        'anova': anova,
        's': number(mp.sqrt(mse)) if mse is not None else None,
        'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if mse is not None and sst > 0 and n > 1 else None,
        'aliased': aliased,
    }, prediction


def table(kind, values, levels_of, counts):
    rows = [i for i, v in enumerate(values) if v is not None]
    if not rows:
        return None
    grand = mp.fsum(values[i] for i in rows) / len(rows)
    levels = []
    for of, count in zip(levels_of, counts):
        means = []
        for level in range(count):
            at = [values[i] for i in rows if of[i] == level]
            means.append(mp.fsum(at) / len(at) if at else None)
        levels.append(means)
    delta = []
    for means in levels:
        present = [m for m in means if m is not None]
        delta.append(max(present) - min(present) if len(present) > 1 else None)
    rank = [None if d is None else 1 + sum(1 for o in delta if o is not None and o > d) for d in delta]
    return {'kind': kind, 'N': len(rows), 'grand': grand, 'levels': levels, 'delta': delta, 'rank': rank}


def analyze(inp):
    responses, factors, signal = inp['responses'], inp['factors'], inp['signal']
    rows = len(responses[0])
    runs, missing = [], 0
    for i in range(rows):
        values = [c[i] for c in responses]
        levels = [f['of'][i] for f in factors]
        if all(v is not None for v in values) and all(l is not None for l in levels):
            sn, mean, sd = summarize(values, signal)
            runs.append({'row': i, 'sn': sn, 'mean': mean, 'sd': sd})
        elif any(v is not None for v in values) or any(l is not None for l in levels):
            missing += 1
    counts = [f['levels'] for f in factors]
    all_levels = [[f['of'][r['row']] for r in runs] for f in factors]
    sn = [r['sn'] for r in runs]
    sn_table = table('sn', sn, all_levels, counts)
    best = None
    if sn_table is not None:
        best = []
        for means in sn_table['levels']:
            top, at = None, 0
            for level, m in enumerate(means):
                if m is not None and (top is None or m > top):
                    top, at = m, level
            best.append(at)
    characteristics = []
    for kind, values, fitted in [('sn', sn, True), ('mean', [r['mean'] for r in runs], True), ('sd', [r['sd'] for r in runs], False)]:
        t = sn_table if kind == 'sn' else table(kind, values, all_levels, counts)
        if t is None:
            continue
        used = [i for i, v in enumerate(values) if v is not None]
        levels_of = [[of[i] for i in used] for of in all_levels]
        m, prediction = model([values[i] for i in used], levels_of, counts, best)
        out = {'kind': kind, 'N': t['N'], 'grand': number(t['grand']),
               'levels': [[number(v) for v in means] for means in t['levels']],
               'delta': [number(d) for d in t['delta']], 'rank': t['rank']}
        if fitted:
            out['model'] = m
        out['prediction'] = number(prediction)
        characteristics.append(out)
    return {
        'N': len(runs), 'missing': missing, 'responses': len(responses), 'signal': signal, 'alpha': inp.get('alpha', 0.05),
        'runs': [{'row': r['row'], 'sn': number(r['sn']), 'mean': number(r['mean']), 'sd': number(r['sd'])} for r in runs],
        'characteristics': characteristics,
        'best': best,
    }


def case(name, responses, factors, signal, **options):
    inp = {'responses': responses, 'factors': factors, 'signal': signal, **options}
    out = analyze(inp)
    CASES.append({'name': name, 'input': inp, 'output': out})
    return out


def array(rows):
    """Factors from an array's rows of digits 1, 2, …"""
    table_ = [[int(c) - 1 for c in row] for row in rows]
    return [{'levels': max(r[j] for r in table_) + 1, 'of': [r[j] for r in table_]} for j in range(len(table_[0]))]


def columns(runs):
    return [[run[j] for run in runs] for j in range(len(runs[0]))]


rng = random.Random(20261221)
L9 = ['1111', '1222', '1333', '2123', '2231', '2312', '3132', '3213', '3321']
L8 = ['1111111', '1112222', '1221122', '1222211', '2121212', '2122121', '2211221', '2212112']
L18 = ['11111111', '11222222', '11333333', '12112233', '12223311', '12331122', '13121323', '13232131', '13313212',
       '21133221', '21211332', '21322113', '22123132', '22231213', '22312321', '23132312', '23213123', '23321231']
L27 = [''.join(str((a * u + b * v + c * w) % 3 + 1) for u, v, w in
               [(1, 0, 0), (0, 1, 0), (1, 1, 0), (2, 1, 0), (0, 0, 1), (1, 0, 1), (2, 0, 1), (0, 1, 1), (1, 1, 1), (2, 1, 1), (0, 2, 1), (1, 2, 1), (2, 2, 1)])
       for a in range(3) for b in range(3) for c in range(3)]
L16 = [''.join(str(bin(c & sum(((r >> (3 - j)) & 1) << j for j in range(4))).count('1') % 2 + 1) for c in range(1, 16)) for r in range(16)]

# The Learn article's crimped terminals: an L9 of crimp height, strip length, press speed and
# anvil, each run on three wire lots; pull-out force in N, larger is better.
crimps = [[101, 112, 119], [110, 113, 118], [103, 111, 120], [112, 122, 131], [119, 124, 132],
          [119, 128, 134], [111, 123, 132], [124, 128, 134], [120, 129, 135]]
crimp_y = columns([[float(v) for v in run] for run in crimps])
out = case('The crimped terminals, larger is better', crimp_y, array(L9), 'larger')
check([round(r['sn'], 2) for r in out['runs']] == [40.82, 41.10, 40.88, 41.65, 41.91, 42.04, 41.66, 42.18, 42.11], 'crimp S/N')
check([round(v, 2) for v in out['characteristics'][0]['levels'][0]] == [40.93, 41.87, 41.98], 'crimp height levels')
check(round(out['characteristics'][0]['delta'][0], 2) == 1.05, 'crimp height delta')
case('The crimped terminals, smaller is better', crimp_y, array(L9), 'smaller')
case('The crimped terminals, nominal is best', crimp_y, array(L9), 'nominal')
case('The crimped terminals, nominal is best by the spread', crimp_y, array(L9), 'nominalSd')
case('The crimped terminals, the first three factors at 10%', crimp_y, array([r[:3] for r in L9]), 'larger', alpha=0.1)

# An L8 of four factors in columns 1, 2, 4 and 7 with two noise conditions: error left over.
l8 = [[r[0], r[1], r[3], r[6]] for r in L8]
effect = lambda run: 30 + 2 * (run[0] == '2') - 1.5 * (run[2] == '2') + 0.4 * (run[3] == '2')
y8 = [[round(effect(run) + rng.gauss(0, 0.6), 2) for _ in range(2)] for run in l8]
case('An L8 of four factors, smaller is better', columns(y8), array(l8), 'smaller')
case('An L8 of four factors, nominal is best', columns(y8), array(l8), 'nominal')

# An L18: one 2-level factor and seven 3-level ones, three noise conditions, nominal is best.
y18 = [[round(50 + 2 * int(run[1]) - 1.2 * int(run[3]) + rng.gauss(0, 0.8 + 0.4 * (run[4] == '3')), 2) for _ in range(3)] for run in L18]
case('An L18 of eight factors, nominal is best', columns(y18), array(L18), 'nominal')
case('An L18 of eight factors, by the spread', columns(y18), array(L18), 'nominalSd')

# An L27 of five factors in columns 1, 2, 5, 9 and 10, four noise conditions, larger is better.
l27 = [[r[0], r[1], r[4], r[8], r[9]] for r in L27]
y27 = [[round(abs(20 + 3 * int(run[0]) - int(run[2]) * int(run[1]) / 2 + rng.gauss(0, 1.5)), 2) for _ in range(4)] for run in l27]
case('An L27 of five factors, larger is better', columns(y27), array(l27), 'larger')

# An L16 of six 2-level factors with one response column.
l16 = [[r[j] for j in (0, 1, 3, 7, 14, 10)] for r in L16]
y16 = [[round(8 + (run[0] == '2') * 1.7 - (run[3] == '2') * 0.9 + rng.gauss(0, 0.3), 3)] for run in l16]
case('An L16 of six factors with one response, larger is better', columns(y16), array(l16), 'larger')
case('An L16 of six factors with one response, smaller is better', columns(y16), array(l16), 'smaller')

# Missing values, a 0 and an empty row.
y9 = [list(map(float, run)) for run in crimps] + [[None, None, None]]
y9[2][1] = 0.0
y9[5][0] = None
f9 = array(L9)
for f in f9:
    f['of'] = f['of'] + [None]
f9[1]['of'][7] = None
case('The crimps with a 0, a missing value, a missing level and an empty row', columns(y9), f9, 'larger')

# Unbalanced runs: levels drawn at random, with a level no run takes.
levels_u = [[rng.randrange(3) for _ in range(14)], [rng.randrange(2) for _ in range(14)], [rng.randrange(4) for _ in range(14)]]
yu = [[round(10 + l0 - 0.5 * l2 + rng.gauss(0, 0.5), 2) for _ in range(3)] for l0, l2 in zip(levels_u[0], levels_u[2])]
case('Unbalanced runs with a level no run takes, nominal is best', columns(yu),
     [{'levels': 3, 'of': levels_u[0]}, {'levels': 2, 'of': levels_u[1]}, {'levels': 5, 'of': levels_u[2]}], 'nominal')

# Two factors in the same column: the second is aliased.
fa = array(l8)
fa.append({'levels': 2, 'of': list(fa[0]['of'])})
case('An L8 with a factor repeated', columns(y8), fa, 'smaller')

# Every run alike: a flat ratio and mean.
case('Every run alike', columns([[5.0, 6.0]] * 8), array(l8), 'larger')

# Far from 1: the crimps times 1e150 and 1e-150, and a billion added.
for label, scale in [('times 1e150', lambda v: v * 1e150), ('times 1e-150', lambda v: v * 1e-150), ('a billion off', lambda v: v + 1e9)]:
    yy = columns([[scale(float(v)) for v in run] for run in crimps])
    for signal in ('larger', 'smaller', 'nominal'):
        case(f'The crimps {label}, {signal}', yy, array(L9), signal)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
