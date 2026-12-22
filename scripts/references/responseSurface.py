"""
Reference values for StatLab's Stat › DOE › Response surface design › Analyze response surface
design (crates/statlab-engine/src/response_surface.rs), worked out with mpmath at 50 significant
digits from the methods of Montgomery's Design and Analysis of Experiments (8th ed., chapter 11)
and the NIST/SEMATECH e-Handbook (section 5.3.3.6):

- The coding: each factor's value x is coded (x - m)/h, m the midpoint of its low and high levels
  and h half their distance (each rounded to a double, as the engine takes them). The levels: with exactly five different values set evenly about the
  middle one (a central composite design's -alpha, -1, 0, +1, +alpha), the second and fourth;
  otherwise the smallest and the largest.
- The design matrix: a constant; each block but the last, coded 1 at its block, -1 at the last
  block and 0 elsewhere; and each term, the product of its factors' coded values (a factor twice
  for its square). A column is aliased, and left out, when what is left of it after the columns
  kept before it is at most 1e-30 of its size.
- b = (X'X)^-1 X'y, SE(b) = S·sqrt([(X'X)^-1]jj), t and its two-sided p;
  VIF = [(X'X)^-1]jj · sum (x - mean)^2.
- The analysis of variance: the model (SST - SSE), the blocks, the linear terms, the squares and
  the interactions each as a group and each term, by b'V^-1 b over their columns' block V of
  (X'X)^-1, the error, its lack of fit and pure error (the rows of the same settings and block),
  and the total.
- The equation in uncoded units, from the coded coefficients rounded to doubles as the engine
  reports them, each coded value (x - m)/h expanded; the blocks left out.
- The stationary point, when every factor has its linear term and its square in the model and no
  interaction asked for is aliased: x_s = -B^-1 b / 2 with B the squares' coefficients on its
  diagonal and half the interactions' off it, the fit b0 + x_s'b/2 there, and the eigenvalues of
  B, largest first: a maximum when all are below 0, a minimum when all are above, else a saddle;
  none when an eigenvalue is within 1e-9 of the response's spread sqrt(SST/n) (a ridge or a plane).
- Each row's fit, residual, leverage and standardized residual e/(S sqrt(1 - h)); a row is
  unusual past |2| or a leverage above min(3p/n, 0.99).

The published check: Montgomery's chemical process (Example 11.2, the yield against reaction time
and temperature in a central composite design of 13 runs), which
crates/statlab-engine/tests/response_surface.rs also holds the engine to.

The output is src/analyses/references/response-surface.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/responseSurface.py > src/analyses/references/response-surface.json
"""
import itertools, json, math, random, sys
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


def coding_levels(values):
    levels = sorted(set(values))
    if len(levels) < 2:
        return None
    if len(levels) == 5:
        mid = mp.mpf(levels[2])
        tol = mp.mpf('1e-9') * (mp.mpf(levels[4]) - mp.mpf(levels[0]))
        even = lambda a, b: abs((mid - mp.mpf(a)) - (mp.mpf(b) - mid)) <= tol
        if even(levels[0], levels[4]) and even(levels[1], levels[3]):
            return [levels[1], levels[3]]
    return [levels[0], levels[-1]]


def kind_of(term):
    if len(term) == 1:
        return 'linear'
    return 'square' if term[0] == term[1] else 'interaction'


def analyze(inp):
    y = [mp.mpf(v) for v in inp['y']]
    factors = inp['factors']
    n, k = len(y), len(factors)
    terms = inp['terms']
    blocks = inp.get('blocks')
    alpha = inp.get('alpha', 0.05)
    ranges = inp['ranges']
    # m and h as the engine takes them in doubles, low + (high - low)/2 and (high - low)/2.
    coding = [(mp.mpf(lo + (hi - lo) / 2), mp.mpf((hi - lo) / 2)) for lo, hi in ranges]
    coded = [[(mp.mpf(x) - m) / h for x in f] for f, (m, h) in zip(factors, coding)]
    # A center point within 1e-9 of the middle, as the engine counts it.
    centers = sum(all(abs(c[i]) <= mp.mpf(1e-9) for c in coded) for i in range(n))
    nb = max(blocks) + 1 if blocks else 1

    sources, X = [('constant',)], [[mp.mpf(1)] * n]
    for b in range(nb - 1):
        sources.append(('block', b))
        X.append([mp.mpf(1 if blocks[i] == b else -1 if blocks[i] == nb - 1 else 0) for i in range(n)])
    for t, term in enumerate(terms):
        sources.append(('term', t))
        X.append([math.prod((coded[f][i] for f in term), start=mp.mpf(1)) for i in range(n)])

    basis, keep, aliased = [], [], []
    for j, column in enumerate(X):
        left = list(column)
        for q, qq in basis:
            proj = mp.fsum(a * b for a, b in zip(left, q)) / qq
            left = [a - proj * b for a, b in zip(left, q)]
        size = mp.fsum(v * v for v in column)
        rest = mp.fsum(v * v for v in left)
        if rest <= ALIAS * size or len(keep) >= n:
            aliased.append(True)
        else:
            aliased.append(False)
            keep.append(j)
            basis.append((left, rest))
    p = len(keep)
    xtx = [[mp.fsum(X[a][i] * X[b][i] for i in range(n)) for b in keep] for a in keep]
    inverse = solve(xtx, [[mp.mpf(int(i == j)) for j in range(p)] for i in range(p)])
    xty = [mp.fsum(X[a][i] * y[i] for i in range(n)) for a in keep]
    b = [mp.fsum(inverse[i][j] * xty[j] for j in range(p)) for i in range(p)]
    if all(v == y[0] for v in y):
        b = [y[0] if keep[a] == 0 else mp.mpf(0) for a in range(p)]
    fits = [mp.fsum(b[a] * X[keep[a]][i] for a in range(p)) for i in range(n)]
    e = [y[i] - fits[i] for i in range(n)]
    mean = mp.fsum(y) / n
    sst = mp.fsum((v - mean) ** 2 for v in y)
    sse_raw = mp.fsum(v * v for v in e)
    sse = mp.mpf(0) if sse_raw <= ROUNDING * sst or sst == 0 else sse_raw
    df = n - p
    mse = sse / df if df > 0 else None
    s = mp.sqrt(mse) if df > 0 else None

    coefficients = []
    for j, source in enumerate(sources):
        if aliased[j]:
            continue
        a = keep.index(j)
        entry = {'kind': source[0]}
        if source[0] == 'block':
            entry['block'] = source[1]
        if source[0] == 'term':
            entry['term'] = source[1]
        se = s * mp.sqrt(inverse[a][a]) if s is not None else None
        t = b[a] / se if se is not None and se > 0 else None
        col_mean = mp.fsum(X[j]) / n
        entry.update({
            'coefficient': number(b[a]),
            'se': number(se),
            't': number(t),
            'p': None if t is None else number(2 * t_sf(abs(t), df)),
            'vif': None if j == 0 else number(inverse[a][a] * mp.fsum((v - col_mean) ** 2 for v in X[j])),
        })
        coefficients.append(entry)

    def line(df_, ss):
        if df_ == 0:
            return {'df': 0, 'ss': None, 'ms': None, 'f': None, 'p': None}
        ms = ss / df_
        f = ms / mse if df > 0 and mse > 0 else None
        return {'df': df_, 'ss': number(ss), 'ms': number(ms), 'f': number(f), 'p': None if f is None else number(f_sf(f, df_, df))}

    def group(own):
        own = [j for j in own if not aliased[j]]
        if not own:
            return line(0, None)
        idx = [keep.index(j) for j in own]
        V = [[inverse[a][c] for c in idx] for a in idx]
        bb = [b[a] for a in idx]
        x = solve(V, [[v] for v in bb])
        return line(len(own), max(mp.fsum(bi * xi[0] for bi, xi in zip(bb, x)), mp.mpf(0)))

    anova = [dict(kind='model', **line(p - 1, max(sst - sse, mp.mpf(0))))]
    if nb > 1:
        anova.append(dict(kind='blocks', **group([j for j, s_ in enumerate(sources) if s_[0] == 'block'])))
    for kind in ('linear', 'square', 'interaction'):
        own = [j for j, s_ in enumerate(sources) if s_[0] == 'term' and kind_of(terms[s_[1]]) == kind]
        if all(aliased[j] for j in own):
            continue
        anova.append(dict(kind=kind, **group(own)))
        for j in own:
            if not aliased[j]:
                anova.append(dict(kind='term', term=sources[j][1], **group([j])))
    anova.append(dict(kind='error', **dict(line(df, sse), f=None, p=None)))
    groups = {}
    for i in range(n):
        groups.setdefault(tuple(f[i] for f in factors) + ((blocks[i] if blocks else 0),), []).append(y[i])
    df_pure = n - len(groups)
    if df_pure > 0 and df > df_pure:
        pure = min(mp.fsum(mp.fsum((v - mp.fsum(g) / len(g)) ** 2 for v in g) for g in groups.values()), sse)
        df_lack = df - df_pure
        lack = sse - pure
        ms_pure, ms_lack = pure / df_pure, lack / df_lack
        f = ms_lack / ms_pure if ms_pure > 0 else None
        anova.append({'kind': 'lackOfFit', 'df': df_lack, 'ss': number(lack), 'ms': number(ms_lack), 'f': number(f),
                      'p': None if f is None else number(f_sf(f, df_lack, df_pure))})
        anova.append({'kind': 'pureError', 'df': df_pure, 'ss': number(pure), 'ms': number(ms_pure), 'f': None, 'p': None})
    anova.append({'kind': 'total', 'df': n - 1, 'ss': number(sst), 'ms': None, 'f': None, 'p': None})

    rows_x = [[X[j][i] for j in keep] for i in range(n)]
    leverage = [mp.fsum(rows_x[i][a] * inverse[a][c] * rows_x[i][c] for a in range(p) for c in range(p)) for i in range(n)]
    fixed = any(1 - h <= mp.mpf('1e-12') for h in leverage)
    press = None if fixed else (mp.mpf(0) if sse == 0 else mp.fsum((e[i] / (1 - leverage[i])) ** 2 for i in range(n)))

    # The coded coefficients as the engine reports them, rounded to doubles.
    reported = {}
    for c in coefficients:
        if c['kind'] == 'term':
            reported[tuple(terms[c['term']])] = mp.mpf(c['coefficient'])
    constant = mp.mpf([c for c in coefficients if c['kind'] == 'constant'][0]['coefficient'])

    sums = {(): constant}

    def add(key, value):
        sums[key] = sums.get(key, mp.mpf(0)) + value
    for term in terms:
        if tuple(term) not in reported:
            continue
        bt = reported[tuple(term)]
        if len(term) == 1:
            a = term[0]
            m, h = coding[a]
            add((a,), bt / h)
            add((), -bt * m / h)
        else:
            a, c = term
            (ma, ha), (mc, hc) = coding[a], coding[c]
            scale = bt / (ha * hc)
            add((a, c), scale)
            if a == c:
                add((a,), -2 * scale * ma)
            else:
                add((a,), -scale * mc)
                add((c,), -scale * ma)
            add((), scale * ma * mc)

    def rank(key):
        if len(key) == 0:
            return (0, [])
        if len(key) == 1:
            return (1, list(key))
        return (2 if key[0] == key[1] else 3, list(key))
    equation = [{'factors': list(f), 'coefficient': number(v)} for f, v in sorted(sums.items(), key=lambda kv: rank(kv[0]))]

    stationary = None
    model_terms = [tuple(terms[s_[1]]) for j, s_ in enumerate(sources) if s_[0] == 'term' and not aliased[j]]
    asked = [tuple(t) for t in terms]
    possible = all((a,) in reported and (a, a) in reported for a in range(k)) and all(
        (a, c) in reported for a in range(k) for c in range(a + 1, k) if (a, c) in asked)
    if possible:
        linear = [reported[(a,)] for a in range(k)]
        B = [[mp.mpf(0)] * k for _ in range(k)]
        for a in range(k):
            B[a][a] = reported[(a, a)]
            for c in range(a + 1, k):
                v = reported.get((a, c), mp.mpf(0))
                B[a][c] = B[c][a] = v / 2
        point = solve(B, [[-v / 2] for v in linear])
        eigen = sorted(mp.eigsy(mp.matrix(B), eigvals_only=True), reverse=True)
        # A curvature within 1e-9 of the response's spread is none (a ridge or a plane).
        spread = mp.sqrt(sst / n)
        if point is not None and spread > 0 and all(abs(v) > mp.mpf(1e-9) * spread for v in eigen):
            point = [row[0] for row in point]
            if all(v < 0 for v in eigen):
                kind = 'maximum'
            elif all(v > 0 for v in eigen):
                kind = 'minimum'
            else:
                kind = 'saddle'
            uncoded = [coding[a][0] + point[a] * coding[a][1] for a in range(k)]
            stationary = {
                'coded': [number(v) for v in point], 'uncoded': [number(v) for v in uncoded],
                'fit': number(constant + mp.fsum(x * bb for x, bb in zip(point, linear)) / 2),
                'eigenvalues': [number(v) for v in eigen], 'kind': kind,
                'inside': all(min(factors[a]) <= uncoded[a] <= max(factors[a]) for a in range(k)),
            }

    standardized = [e[i] / (s * mp.sqrt(1 - leverage[i])) if s is not None and s > 0 and 1 - leverage[i] > mp.mpf('1e-12') else None
                    for i in range(n)]
    high = min(mp.mpf(3 * p) / n, mp.mpf('0.99'))
    unusual = []
    for i in range(n):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = leverage[i] > high
        if large or far:
            unusual.append({'row': i + 1, 'y': number(y[i]), 'fit': number(fits[i]), 'residual': number(0 if sse == 0 else e[i]),
                            'standardized': number(standardized[i]), 'largeResidual': large, 'unusualX': far})
    return {
        'n': n, 'rank': p, 'blocks': nb, 'centerPoints': centers,
        'model': [s_[1] for j, s_ in enumerate(sources) if s_[0] == 'term' and not aliased[j]],
        'aliased': [s_[1] for j, s_ in enumerate(sources) if s_[0] == 'term' and aliased[j]],
        'coefficients': coefficients, 's': number(s),
        'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if sst > 0 and df > 0 else None,
        'rSquaredPred': number(1 - press / sst) if press is not None and sst > 0 else None,
        'press': number(press), 'anova': anova, 'equation': equation, 'stationary': stationary,
        'fits': [number(v) for v in fits], 'residuals': [number(0 if sse == 0 else v) for v in e],
        'standardized': [number(v) for v in standardized], 'leverage': [number(h) for h in leverage],
        'unusual': unusual,
    }


def case(name, y, factors, terms, **options):
    inp = {'y': y, 'factors': factors, 'ranges': [coding_levels(f) for f in factors], 'terms': terms, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def quadratic(k, interactions=True, squares=True):
    out = [[a] for a in range(k)]
    if squares:
        out += [[a, a] for a in range(k)]
    if interactions:
        out += [[a, c] for a in range(k) for c in range(a + 1, k)]
    return out


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def composite(k, alpha, cube_centers, axial_centers, fraction=None):
    """A central composite design in coded units, the cube's runs, then the axial and center
    points: (rows, cube flags)."""
    cube = [[1 if i >> j & 1 else -1 for j in range(k)] for i in range(1 << k)]
    if fraction is not None:
        cube = [[1 if i >> j & 1 else -1 for j in range(k - 1)] for i in range(1 << (k - 1))]
        cube = [r + [math.prod(r)] for r in cube]
    rows = [(r, 'cube') for r in cube] + [([0] * k, 'cube')] * cube_centers
    for j in range(k):
        for sign in (-1, 1):
            r = [0] * k
            r[j] = sign * alpha
            rows.append((r, 'axial'))
    rows += [([0] * k, 'axial')] * axial_centers
    return rows


def box_behnken(k, centers):
    pairs = list(itertools.combinations(range(k), 2)) if k != 4 and k != 5 else list(itertools.combinations(range(k), 2))
    rows = []
    for a, c in pairs:
        for sa in (-1, 1):
            for sc in (-1, 1):
                r = [0] * k
                r[a], r[c] = sa, sc
                rows.append(r)
    return rows + [[0] * k] * centers


def uncode(rows, levels):
    return [[float(lo + (hi - lo) / 2 + r[j] * (hi - lo) / 2) for r in rows] for j, (lo, hi) in enumerate(levels)]


# Montgomery's chemical process (Example 11.2).
TIME = [80, 80, 90, 90, 85, 85, 85, 85, 85, 92.07, 77.93, 85, 85]
TEMPERATURE = [170, 180, 170, 180, 175, 175, 175, 175, 175, 175, 175, 182.07, 167.93]
YIELD = [76.5, 77.0, 78.0, 79.5, 79.9, 80.3, 80.0, 79.7, 79.8, 78.4, 75.6, 78.5, 77.0]
out = case("Montgomery's chemical process", YIELD, [TIME, TEMPERATURE], quadratic(2))
check([round(c['coefficient'], 3) for c in out['coefficients']][1:] == [0.995, 0.515, -1.376, -1.001, 0.25], 'chemical process coefficients')
check([round(v, 3) for v in out['stationary']['coded']] == [0.389, 0.306], 'chemical process stationary point')
check(round(out['stationary']['fit'], 2) == 80.21 and out['stationary']['kind'] == 'maximum', 'chemical process maximum')
case("The chemical process, linear terms only", YIELD, [TIME, TEMPERATURE], quadratic(2, False, False))
case("The chemical process, squares and no interaction, alpha 0.10", YIELD, [TIME, TEMPERATURE], quadratic(2, False), alpha=0.1)

rng = random.Random(11)

# A rotatable central composite design of three factors in three blocks: two halves of the cube
# (split by ABC) each with two center points, and the axial block with two.
alpha3 = 2 ** 0.75
rows = composite(3, alpha3, 0, 0)
design = [r for r, _ in rows[:8]] + [[0, 0, 0]] * 4 + [r for r, _ in rows[8:]] + [[0, 0, 0]] * 2
blocks = [0 if math.prod(r) > 0 else 1 for r in design[:8]] + [0, 0, 1, 1] + [2] * 8
levels3 = [(150, 170), (2, 4), (20, 40)]
y = [round(60 + 3 * r[0] - 2 * r[1] + 1.5 * r[2] - 2.5 * r[0] ** 2 - 1.8 * r[1] ** 2 - 1.2 * r[2] ** 2 + 0.8 * r[0] * r[1]
           + (0.7, -0.4, 0.2)[b] + rng.gauss(0, 0.5), 2) for r, b in zip(design, blocks)]
out = case('A rotatable central composite design of three factors in three blocks', y, uncode(design, levels3), quadratic(3), blocks=blocks)
check(out['stationary'] is not None and out['stationary']['kind'] == 'maximum', 'three blocks maximum')

# A Box-Behnken design of three factors with three center points, and a minimum.
design = box_behnken(3, 3)
levels = [(1, 3), (100, 200), (0.5, 1.5)]
y = [round(20 - 2 * r[0] + r[1] + 0.5 * r[2] + 3 * r[0] ** 2 + 2 * r[1] ** 2 + 2.5 * r[2] ** 2 - 0.6 * r[1] * r[2] + rng.gauss(0, 0.3), 2)
     for r in design]
out = case('A Box-Behnken design of three factors with a minimum', y, uncode(design, levels), quadratic(3))
check(out['stationary']['kind'] == 'minimum', 'Box-Behnken minimum')

# A face-centered design of two factors with a saddle.
rows = composite(2, 1, 0, 0)
design = [r for r, _ in rows] + [[0, 0]] * 3
y = [round(50 + r[0] + 0.5 * r[1] + 2 * r[0] ** 2 - 1.5 * r[1] ** 2 + 0.4 * r[0] * r[1] + rng.gauss(0, 0.2), 2) for r in design]
out = case('A face-centered design with a saddle', y, uncode(design, [(10, 20), (0, 1)]), quadratic(2))
check(out['stationary']['kind'] == 'saddle', 'saddle')

# A resolution V half fraction of five factors, rotatable, six center points.
alpha5 = 2 ** 1
rows = composite(5, alpha5, 6, 0, fraction=True)
design = [r for r, _ in rows]
y = [round(100 + 2 * r[0] - r[2] + 0.5 * r[4] - 1.5 * r[0] ** 2 - r[1] ** 2 - 0.8 * r[3] ** 2 + 0.6 * r[0] * r[2] + rng.gauss(0, 0.7), 1)
     for r in design]
case('A half-fraction central composite design of five factors', y, uncode(design, [(1, 2), (10, 20), (0.1, 0.2), (5, 6), (300, 400)]), quadratic(5))

# A 2^2 with center points: the two squares share one column, so the second is aliased and there is
# no stationary point.
design = [[-1, -1], [1, -1], [-1, 1], [1, 1], [0, 0], [0, 0], [0, 0]]
y = [12.1, 14.0, 13.2, 16.3, 15.8, 15.5, 16.1]
out = case('A 2^2 with center points and both squares', y, uncode(design, [(5, 15), (40, 60)]), quadratic(2))
check(out['aliased'] == [3] and out['stationary'] is None, 'aliased square')

# An inscribed design: the axial points at the levels, the cube inside them.
rows = composite(2, 2 ** 0.5, 0, 0)
inscribed = [[v / 2 ** 0.5 for v in r] for r, _ in rows] + [[0, 0]] * 5
y = [round(30 + 1.2 * r[0] - 0.8 * r[1] - 1.1 * r[0] ** 2 - 0.9 * r[1] ** 2 + rng.gauss(0, 0.2), 2) for r in inscribed]
case('An inscribed central composite design', y, uncode(inscribed, [(200, 240), (1, 3)]), quadratic(2))

# An exact quadratic on the face-centered design: no error left at all.
design = [r for r, _ in composite(2, 1, 0, 0)] + [[0, 0]] * 3
y = [5 + 2 * r[0] - r[1] - r[0] ** 2 - 2 * r[1] ** 2 + 0.5 * r[0] * r[1] for r in design]
out = case('An exact quadratic on a face-centered design', y, uncode(design, [(5, 15), (40, 60)]), quadratic(2))
check(out['s'] == 0, 'exact quadratic')

# A rising ridge, an exact plane and a line of maxima on a rotatable design: B's eigenvalues are
# rounding dust where the surface has no single top or bottom, so there is no stationary point.
rows = composite(2, 2 ** 0.5, 0, 0)
ridge = [r for r, _ in rows] + [[0, 0]] * 5
for name, f in [
    ('A rising ridge', lambda a, b: 10 + a - b - (a + b) ** 2),
    ('An exact plane fitted with every square', lambda a, b: 10.1 + 0.3 * a - 0.3 * b),
    ('A line of maxima', lambda a, b: 10 - (a + b) ** 2),
    ('A tilted line of maxima', lambda a, b: 10.3 - 0.7 * (0.3 * a + 0.9 * b) ** 2),
]:
    out = case(name, [f(a, b) for a, b in ridge], uncode(ridge, [(-1, 1), (-1, 1)]), quadratic(2))
    check(out['stationary'] is None, name)

# Far from 1: the chemical process times 1e150 and 1e-150, and factors and response a billion off.
case('The chemical process times 1e150', [v * 1e150 for v in YIELD], [TIME, TEMPERATURE], quadratic(2))
case('The chemical process times 1e-150', [v * 1e-150 for v in YIELD], [TIME, TEMPERATURE], quadratic(2))
case('The chemical process a billion off', [v + 1e9 for v in YIELD], [[v + 1e9 for v in TIME], TEMPERATURE], quadratic(2))

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
