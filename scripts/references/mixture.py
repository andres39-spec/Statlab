"""
Reference values for StatLab's Stat › DOE › Mixture design › Analyze mixture design
(crates/statlab-engine/src/mixture.rs), worked out with mpmath at 50 significant digits from the
methods of Cornell's Experiments with Mixtures (3rd ed., chapters 2 and 3) and Montgomery's Design
and Analysis of Experiments (8th ed., section 11.6):

- The proportions: each run's amounts over the run's own total. With pseudo-components, L_i the
  smallest proportion of component i in the runs and z_i = (x_i - L_i)/(1 - sum L).
- Scheffe's model with no constant: the linear terms, the quadratic x_i x_j, the full cubic's
  x_i x_j (x_i - x_j) and the special cubic's x_i x_j x_k, as the model asks; the blocks coded 1 at
  a block, -1 at the last and 0 elsewhere, after the linear terms. A column is aliased, and left
  out, when what is left of it after the columns kept before it is at most 1e-30 of its size.
- b = (X'X)^-1 X'y and SE(b) = S sqrt([(X'X)^-1]jj); t and its two-sided p for the nonlinear
  terms and the blocks only.
- The analysis of variance: the regression (SST about the mean less SSE); the blocks, each group
  of nonlinear terms and each nonlinear term by b'V^-1 b over their block V of (X'X)^-1; the linear
  terms by (Cb)'(C V C')^-1 (Cb), C the differences of each kept linear coefficient from the last;
  the error, its lack of fit and pure error (runs of the same proportions and block), and the total.
- Cox's response trace from the average of the different blends run, s: x_i = s_i + D and
  x_j = s_j - D s_j/(1 - s_i), over the D that keep every component within the shares the runs
  took, 31 points evenly spaced; the bounds and the points in doubles as the engine takes them,
  the fit there at 50 digits from the coefficients as reported.
- Each run's fit, residual, leverage and standardized residual e/(S sqrt(1 - h)); a run is
  unusual past |2| or a leverage above min(3p/n, 0.99).

The published checks: Cornell's yarn elongation as Montgomery works it (Example 11.5: the
quadratic 11.7 x1 + 9.4 x2 + 16.4 x3 + 19.0 x1x2 + 11.4 x1x3 - 9.6 x2x3) and the Learn article's
thermoplastic elastomers (310.8 A + 401.8 B + 253.6 C + 221.4 AB - 91.2 AC + 82.8 BC, R-sq 0.990,
S 8.6, the binary terms' standard error 38.1 and t 5.82, -2.40 and 2.18), which
crates/statlab-engine/tests/mixture.rs also holds the engine to.

The output is src/analyses/references/mixture.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/mixture.py > src/analyses/references/mixture.json
"""
import itertools, json, math, random, sys
import mpmath as mp

mp.mp.dps = 50
ALIAS = mp.mpf('1e-30')
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2
POINTS = 31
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


def model_terms(q, model):
    terms = [{'components': [a], 'difference': False} for a in range(q)]
    if model == 'linear':
        return terms
    pairs = list(itertools.combinations(range(q), 2))
    terms += [{'components': list(p), 'difference': False} for p in pairs]
    if model == 'fullCubic':
        terms += [{'components': list(p), 'difference': True} for p in pairs]
    if model in ('specialCubic', 'fullCubic'):
        terms += [{'components': list(t), 'difference': False} for t in itertools.combinations(range(q), 3)]
    return terms


def kind_of(term):
    if len(term['components']) == 1:
        return 'linear'
    if len(term['components']) == 2:
        return 'fullCubic' if term['difference'] else 'quadratic'
    return 'specialCubic'


def value(term, z):
    v = math.prod((z[c] for c in term['components']), start=mp.mpf(1))
    if term['difference']:
        v *= z[term['components'][0]] - z[term['components'][1]]
    return v


def analyze(inp):
    y = [mp.mpf(v) for v in inp['y']]
    amounts = inp['components']
    n, q = len(y), len(amounts)
    pseudo = inp.get('pseudo', False)
    blocks = inp.get('blocks')
    terms = model_terms(q, inp['model'])
    totals = [mp.fsum(mp.mpf(c[i]) for c in amounts) for i in range(n)]
    x = [[mp.mpf(c[i]) / totals[i] for i in range(n)] for c in amounts]
    low = [min(c) for c in x]
    high = [max(c) for c in x]
    lower = low if pseudo else [mp.mpf(0)] * q
    scale = 1 - mp.fsum(lower) if pseudo else mp.mpf(1)
    to_z = lambda blend: [(v - l) / scale for v, l in zip(blend, lower)]
    z = [to_z([x[j][i] for j in range(q)]) for i in range(n)]
    nb = max(blocks) + 1 if blocks else 1

    sources, X = [], []
    for t in range(q):
        sources.append(('term', t))
        X.append([value(terms[t], z[i]) for i in range(n)])
    for b in range(nb - 1):
        sources.append(('block', b))
        X.append([mp.mpf(1 if blocks[i] == b else -1 if blocks[i] == nb - 1 else 0) for i in range(n)])
    for t in range(q, len(terms)):
        sources.append(('term', t))
        X.append([value(terms[t], z[i]) for i in range(n)])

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
    if all(v == y[0] for v in y):
        b = [y[0] if sources[keep[a]][0] == 'term' and sources[keep[a]][1] < q else mp.mpf(0) for a in range(p)]
    fits = [mp.fsum(b[a] * X[keep[a]][i] for a in range(p)) for i in range(n)]
    e = [y[i] - fits[i] for i in range(n)]
    mean = mp.fsum(y) / n
    sst = mp.fsum((v - mean) ** 2 for v in y)
    sse_raw = mp.fsum(v * v for v in e)
    sse = mp.mpf(0) if sse_raw <= ROUNDING * sst or sst == 0 else sse_raw
    df = n - p
    mse = sse / df if df > 0 else None
    s = mp.sqrt(mse) if df > 0 else None

    column_of = lambda t: sources.index(('term', t))
    order = [column_of(t) for t in range(len(terms))] + [j for j, s_ in enumerate(sources) if s_[0] == 'block']
    coefficients = []
    for j in order:
        if aliased[j]:
            continue
        a = keep.index(j)
        kind, which = sources[j]
        entry = {'kind': kind, kind: which}
        se = s * mp.sqrt(inverse[a][a]) if s is not None else None
        tested = not (kind == 'term' and which < q)
        t = b[a] / se if se is not None and se > 0 and tested else None
        entry.update({'coefficient': number(b[a]), 'se': number(se), 't': number(t),
                      'p': None if t is None else number(2 * t_sf(abs(t), df))})
        coefficients.append(entry)

    def line(df_, ss):
        if df_ == 0:
            return {'df': 0, 'ss': None, 'ms': None, 'f': None, 'p': None}
        ms = ss / df_
        f = ms / mse if df > 0 and mse > 0 else None
        return {'df': df_, 'ss': number(ss), 'ms': number(ms), 'f': number(f), 'p': None if f is None else number(f_sf(f, df_, df))}

    def quadratic(V, bb):
        x_ = solve(V, [[v] for v in bb])
        return max(mp.fsum(bi * xi[0] for bi, xi in zip(bb, x_)), mp.mpf(0))

    def group(own):
        own = [j for j in own if not aliased[j]]
        if not own:
            return line(0, None)
        idx = [keep.index(j) for j in own]
        return line(len(own), quadratic([[inverse[a][c] for c in idx] for a in idx], [b[a] for a in idx]))

    anova = [dict(kind='regression', **line(p - 1, max(sst - sse, mp.mpf(0))))]
    if nb > 1:
        anova.append(dict(kind='blocks', **group([j for j, s_ in enumerate(sources) if s_[0] == 'block'])))
    linear = [keep.index(column_of(t)) for t in range(q) if not aliased[column_of(t)]]
    if len(linear) < 2:
        anova.append(dict(kind='linear', **line(0, None)))
    else:
        last, rest = linear[-1], linear[:-1]
        V = [[inverse[a][c] - inverse[a][last] - inverse[last][c] + inverse[last][last] for c in rest] for a in rest]
        anova.append(dict(kind='linear', **line(len(rest), quadratic(V, [b[a] - b[last] for a in rest]))))
    for kind in ('quadratic', 'fullCubic', 'specialCubic'):
        own = [column_of(t) for t in range(len(terms)) if kind_of(terms[t]) == kind]
        if all(aliased[j] for j in own):
            continue
        anova.append(dict(kind=kind, **group(own)))
        for j in own:
            if not aliased[j]:
                anova.append(dict(kind='term', term=sources[j][1], **group([j])))
    anova.append(dict(kind='error', **dict(line(df, sse), f=None, p=None)))
    groups = {}
    for i in range(n):
        groups.setdefault(tuple(c[i] for c in x) + ((blocks[i] if blocks else 0),), []).append(y[i])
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

    # The response trace, from the coefficients as reported.
    blends = []
    for i in range(n):
        blend = [x[j][i] for j in range(q)]
        if blend not in blends:
            blends.append(blend)
    reference = [float(mp.fsum(bl[j] for bl in blends) / len(blends)) for j in range(q)]
    low_f, high_f = [float(v) for v in low], [float(v) for v in high]
    reported = [mp.mpf(0)] * len(terms)
    for c in coefficients:
        if c['kind'] == 'term':
            reported[c['term']] = mp.mpf(c['coefficient'])
    trace = []
    for i in range(q):
        si = reference[i]
        rest = 1.0 - si
        lo, hi = low_f[i] - si, high_f[i] - si
        for j in range(q):
            if j == i or reference[j] <= 0:
                continue
            hi = min(hi, (reference[j] - low_f[j]) * rest / reference[j])
            lo = max(lo, (reference[j] - high_f[j]) * rest / reference[j])
        if not lo < hi or rest <= 0:
            trace.append({'deviation': [], 'fit': []})
            continue
        deviation = [lo + (hi - lo) * k / (POINTS - 1) for k in range(POINTS)]
        fit = []
        for d in deviation:
            blend = [mp.mpf(si) + mp.mpf(d) if j == i else mp.mpf(reference[j]) - mp.mpf(d) * mp.mpf(reference[j]) / mp.mpf(rest)
                     for j in range(q)]
            zs = to_z(blend)
            fit.append(number(mp.fsum(value(term, zs) * bt for term, bt in zip(terms, reported))))
        trace.append({'deviation': deviation, 'fit': fit})

    standardized = [e[i] / (s * mp.sqrt(1 - leverage[i])) if s is not None and s > 0 and 1 - leverage[i] > mp.mpf('1e-12') else None
                    for i in range(n)]
    high_leverage = min(mp.mpf(3 * p) / n, mp.mpf('0.99'))
    unusual = []
    for i in range(n):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = leverage[i] > high_leverage
        if large or far:
            unusual.append({'row': i + 1, 'y': number(y[i]), 'fit': number(fits[i]), 'residual': number(0 if sse == 0 else e[i]),
                            'standardized': number(standardized[i]), 'largeResidual': large, 'unusualX': far})
    return {
        'n': n, 'rank': p, 'blocks': nb, 'total': number(totals[0]), 'blends': len(blends), 'pseudo': pseudo,
        'lower': [number(v) for v in lower], 'scale': number(scale), 'terms': terms,
        'model': [t for t in range(len(terms)) if not aliased[column_of(t)]],
        'aliased': [t for t in range(len(terms)) if aliased[column_of(t)]],
        'coefficients': coefficients, 's': number(s),
        'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if sst > 0 and df > 0 else None,
        'rSquaredPred': number(1 - press / sst) if press is not None and sst > 0 else None,
        'press': number(press), 'anova': anova, 'reference': reference, 'trace': trace,
        'fits': [number(v) for v in fits], 'residuals': [number(0 if sse == 0 else v) for v in e],
        'standardized': [number(v) for v in standardized], 'leverage': [number(h) for h in leverage],
        'unusual': unusual,
    }


def case(name, y, components, model, **options):
    inp = {'y': y, 'components': components, 'model': model, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def columns(blends):
    return [[float(bl[j]) for bl in blends] for j in range(len(blends[0]))]


# Cornell's yarn elongation (Montgomery, Example 11.5): a {3, 2} lattice, the pure blends twice and
# the binary blends three times.
YARN = [((1, 0, 0), [11.0, 12.4]), ((0.5, 0.5, 0), [15.0, 14.8, 16.1]), ((0, 1, 0), [8.8, 10.0]),
        ((0, 0.5, 0.5), [10.0, 9.7, 11.8]), ((0, 0, 1), [16.8, 16.0]), ((0.5, 0, 0.5), [17.7, 16.4, 16.6])]
yarn_blends = [blend for blend, ys in YARN for _ in ys]
yarn_y = [v for _, ys in YARN for v in ys]
out = case("Cornell's yarn elongation", yarn_y, columns(yarn_blends), 'quadratic')
check([round(c['coefficient'], 1) for c in out['coefficients']] == [11.7, 9.4, 16.4, 19.0, 11.4, -9.6], 'yarn coefficients')
case("The yarn elongation, linear model", yarn_y, columns(yarn_blends), 'linear')
case("The yarn elongation in two blocks", yarn_y, columns(yarn_blends), 'quadratic', blocks=[i % 2 for i in range(len(yarn_y))])
# A {3, 2} lattice run once with the quadratic model: as many runs as terms, no error left.
out = case("An unreplicated {3, 2} lattice, saturated", [11.7, 15.3, 9.4, 10.5, 16.4, 16.9], columns([blend for blend, _ in YARN]), 'quadratic')
check(out['s'] is None and [round(c['coefficient'], 1) for c in out['coefficients']] == [11.7, 9.4, 16.4, 19.0, 11.4, -9.6], 'saturated lattice')
case("The yarn elongation in grams of 50 g batches", yarn_y, [[50 * v for v in c] for c in columns(yarn_blends)], 'quadratic')
# The batches weighed to slightly different totals (100.2 g, 99.9 g, ...): the proportions, and so
# the fit and the pure error, are those of 100 g batches.
weights = [1 + 0.001 * ((i % 5) - 2) for i in range(len(yarn_y))]
weighed = [[100 * v * w for v, w in zip(c, weights)] for c in columns(yarn_blends)]
lines = lambda out: [(line['kind'], line['df'], round(line['ss'], 9)) for line in out['anova'] if line['kind'] in ('lackOfFit', 'pureError')]
plain_linear = analyze({'y': yarn_y, 'components': columns(yarn_blends), 'model': 'linear'})
out = case("The yarn elongation, linear, in batches weighed to different totals", yarn_y, weighed, 'linear')
check(lines(out) == lines(plain_linear) and [d for _, d, _ in lines(out)] == [3, 9], 'weighed batches keep the pure error')

# The Learn article's thermoplastic elastomers: an augmented {3, 2} lattice.
ELASTOMER = [((1, 0, 0), 310), ((0, 1, 0), 402), ((0, 0, 1), 252), ((0.5, 0.5, 0), 408), ((0.5, 0, 0.5), 254),
             ((0, 0.5, 0.5), 344), ((1 / 3, 1 / 3, 1 / 3), 339), ((2 / 3, 1 / 6, 1 / 6), 341), ((1 / 6, 2 / 3, 1 / 6), 398),
             ((1 / 6, 1 / 6, 2 / 3), 303)]
el_blends = [bl for bl, _ in ELASTOMER]
el_y = [v for _, v in ELASTOMER]
out = case("The Learn article's elastomers", el_y, columns(el_blends), 'quadratic')
check([round(c['coefficient'], 1) for c in out['coefficients']] == [310.8, 401.8, 253.6, 221.4, -91.2, 82.8], 'elastomer coefficients')
check(round(out['rSquared'], 3) == 0.990 and round(out['s'], 1) == 8.6, 'elastomer fit')
check([round(c['se'], 1) for c in out['coefficients'][3:]] == [38.1] * 3, 'elastomer standard errors')
check([round(c['t'], 2) for c in out['coefficients'][3:]] == [5.82, -2.40, 2.18], 'elastomer t')
# The same blends in percent, as the design writes them for a total of 100.
case("The elastomers in percent, special cubic", el_y, [[100 * v for v in c] for c in columns(el_blends)], 'specialCubic')

rng = random.Random(7)

# A {3, 3} lattice with the centroid, three check blends and four replicates: the full cubic.
lattice = [(a / 3, b / 3, (3 - a - b) / 3) for a in range(4) for b in range(4 - a)]
design = lattice + [(1 / 3, 1 / 3, 1 / 3), (2 / 3, 1 / 6, 1 / 6), (1 / 6, 2 / 3, 1 / 6), (1 / 6, 1 / 6, 2 / 3)] + lattice[:4]
truth = lambda a, b, c: 20 * a + 30 * b + 25 * c + 12 * a * b - 8 * a * c + 5 * b * c + 6 * a * b * (a - b) + 30 * a * b * c
y = [round(truth(*bl) + rng.gauss(0, 0.4), 2) for bl in design]
case('A {3, 3} lattice with check blends, full cubic', y, columns(design), 'fullCubic')

# A {3, 2} lattice alone: the special cubic's x1x2x3 is 0 in every run and is left out.
plain = el_blends[:6]
case('A {3, 2} lattice with no interior blend, special cubic', [310, 402, 252, 408, 254, 344, 311, 400], columns(plain + plain[:2]),
     'specialCubic')

# McLean and Anderson's flare: the eight extreme vertices of magnesium 0.40-0.60, sodium nitrate
# 0.10-0.50, strontium nitrate 0.10-0.50 and binder 0.03-0.08, the edges' and the overall centroid,
# fitted on the pseudo-components.
bounds = [(0.40, 0.60), (0.10, 0.50), (0.10, 0.50), (0.03, 0.08)]
vertices = []
for free in range(4):
    others = [j for j in range(4) if j != free]
    for corner in itertools.product(*[bounds[j] for j in others]):
        rest = 1 - sum(corner)
        if bounds[free][0] - 1e-12 <= rest <= bounds[free][1] + 1e-12:
            v = [0.0] * 4
            for j, c in zip(others, corner):
                v[j] = c
            v[free] = round(rest, 12)
            if v not in vertices:
                vertices.append(v)
check(len(vertices) == 8, 'flare vertices')
centroid = [sum(v[j] for v in vertices) / 8 for j in range(4)]
flare = vertices + [centroid, centroid]
light = lambda m, s, r, b: 100 * m + 60 * s + 80 * r - 300 * b + 200 * m * r
y = [round(light(*bl) + rng.gauss(0, 1), 1) for bl in flare]
out = case("McLean and Anderson's flare on pseudo-components, linear", y, columns(flare), 'linear', pseudo=True)
case("The flare in proportions, linear", y, columns(flare), 'linear')

# Two components: a quadratic and a full cubic along one edge.
two = [(v / 6, 1 - v / 6) for v in range(7)] + [(0.5, 0.5), (0, 1)]
y = [round(5 + 3 * a - 2 * a * (1 - a) + 4 * a * (1 - a) * (2 * a - 1) + rng.gauss(0, 0.05), 3) for a, _ in two]
case('Two components, quadratic', y, columns(two), 'quadratic')
case('Two components, full cubic', y, columns(two), 'fullCubic')

# An exact quadratic: no error left at all.
y = [20 * a + 30 * b + 25 * c + 12 * a * b - 8 * a * c for a, b, c in el_blends]
out = case('An exact quadratic on the elastomer blends', y, columns(el_blends), 'quadratic')
check(out['s'] == 0, 'exact quadratic')

# Far from 1: the yarn times 1e150 and 1e-150, and a billion added.
case('The yarn times 1e150', [v * 1e150 for v in yarn_y], columns(yarn_blends), 'quadratic')
case('The yarn times 1e-150', [v * 1e-150 for v in yarn_y], columns(yarn_blends), 'quadratic')
case('The yarn a billion off', [v + 1e9 for v in yarn_y], columns(yarn_blends), 'quadratic')

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
