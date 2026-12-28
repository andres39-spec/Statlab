"""
Reference values for StatLab's Stat › DOE › Factorial design › Analyze factorial design
(crates/statlab-engine/src/factorial.rs), worked out with mpmath at 50 significant digits from
the methods of Montgomery's Design and Analysis of Experiments (8th ed., chapters 6 to 8) and
Lenth's (1989) "Quick and easy analysis of unreplicated factorials" (Technometrics 31):

- The design matrix: a constant; each block but the last, coded 1 at its block, -1 at the last
  block and 0 elsewhere; each term, the product of its factors' coded columns (-1 low, +1 high, 0
  at a center point); and, when the design has corner runs and center points and curvature is
  asked for, the center points' indicator (1 at a center point). A column is aliased, and left
  out, when what is left of it after the columns kept before it is at most 1e-30 of its size.
- b = (X'X)^-1 X'y, each term's effect 2b, SE(b) = S·sqrt([(X'X)^-1]jj), t and its two-sided p;
  VIF = [(X'X)^-1]jj · sum (x - mean)^2.
- The analysis of variance: the model (SST - SSE), the blocks, each order of terms and each term
  by b'V^-1 b over their columns' block V of (X'X)^-1, the curvature likewise, the error, its lack
  of fit and pure error (the rows of the same settings and block), and the total.
- With no degrees of freedom for error (or none left after an exact fit), Lenth's method: s0 =
  1.5·median|e|, PSE = 1.5·median{|e| : |e| < 2.5 s0}, ME = t(1 - alpha/2, m/3)·PSE and SME =
  t(gamma, m/3)·PSE, gamma = (1 + (1 - alpha)^(1/m))/2, an effect significant past ME; with an
  error, each effect is judged by its t against t(1 - alpha/2, error df).
- The effects plots: each effect (or its t with an error) against Phi^-1((i - 0.5)/m) of its rank,
  and its absolute value against Phi^-1(0.5 + 0.5(i - 0.5)/m), values within 1e-12 of each other
  tied and taken in the terms' order.
- The alias chains: the effects of up to three factors whose columns equal a fitted term's, or its
  negative, over every row; an aliased term names the first fitted term whose column it repeats,
  and is confounded with the blocks when its column is the same within each block.
- The equation in uncoded units at each combination of the text factors' levels: each numeric
  factor's coded value (x - m)/h, m its levels' midpoint and h half their distance, expanded, from
  the coefficients rounded to doubles as the engine reports them; the blocks and the center
  points' indicator are left out.
- Each row's fit, residual, leverage and standardized residual e/(S sqrt(1 - h)); a row is
  unusual past |2| or a leverage above min(3p/n, 0.99).

A run whose settings missed their planned levels (a botched run) is coded as it was run, (x - m)/h,
any number; a center point has every factor at 0; the alias chains then compare the products as
they are, so a botched run usually breaks every chain.

The published checks: Montgomery's filtration rate (Example 6.2, the unreplicated 2^4 and its
reduced model's analysis of variance, Table 6.13) and the Learn articles' worked examples (the
bracket adhesive's 2^(4-1) with three center points, and the copper etch's unreplicated 2^3 judged by
Lenth's method), which crates/statlab-engine/tests/factorial.rs also holds the engine to.

The output is src/analyses/references/factorial.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/factorial.py > src/analyses/references/factorial.json
"""
import itertools, json, math, random, sys
import mpmath as mp

mp.mp.dps = 50
ALIAS = mp.mpf('1e-30')
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2
TIED = 1e-12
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


def t_isf(tail, df):
    """The t with P(T > t) = tail."""
    # Bisection on the log of the tail, then Newton's polish: fractional and small df have heavy tails.
    lo, hi = mp.mpf(0), mp.mpf(1)
    while t_sf(hi, df) > tail:
        hi *= 2
    for _ in range(60):
        mid = (lo + hi) / 2
        if t_sf(mid, df) > tail:
            lo = mid
        else:
            hi = mid
    return mp.findroot(lambda t: t_sf(t, df) - tail, (lo + hi) / 2)


def normal_inv(p):
    return mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)


def median(values):
    v = sorted(values)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def solve(a, b):
    """a·x = b by Gauss-Jordan elimination with partial pivoting at 50 digits."""
    k = len(a)
    rows = [list(a[i]) + list(b[i]) for i in range(k)]
    for col in range(k):
        pivot = max(range(col, k), key=lambda r: abs(rows[r][col]))
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        rows[col] = [v / lead for v in rows[col]]
        for r in range(k):
            if r != col and rows[r][col] != 0:
                factor = rows[r][col]
                rows[r] = [v - factor * w for v, w in zip(rows[r], rows[col])]
    return [row[k:] for row in rows]


def analyze(inp):
    y = [mp.mpf(v) for v in inp['y']]
    factors = inp['factors']
    n, k = len(y), len(factors)
    terms = inp['terms']
    blocks = inp.get('blocks')
    alpha = inp.get('alpha', 0.05)
    ranges = inp.get('ranges', [])
    center = [all(f[i] == 0 for f in factors) for i in range(n)]
    centers = sum(center)
    corners = n - centers
    nb = max(blocks) + 1 if blocks else 1

    def product(term, i):
        return math.prod(mp.mpf(factors[f][i]) for f in term)

    sources, X = [('constant',)], [[mp.mpf(1)] * n]
    for b in range(nb - 1):
        sources.append(('block', b))
        X.append([mp.mpf(1 if blocks[i] == b else -1 if blocks[i] == nb - 1 else 0) for i in range(n)])
    for t, term in enumerate(terms):
        sources.append(('term', t))
        X.append([mp.mpf(product(term, i)) for i in range(n)])
    curvature = inp.get('curvature', True) and centers > 0 and corners > 0
    if curvature:
        sources.append(('center',))
        X.append([mp.mpf(1 if c else 0) for c in center])

    # Aliased columns by Gram-Schmidt, in order.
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
        entry = {'kind': {'constant': 'constant', 'block': 'block', 'term': 'term', 'center': 'centerPoint'}[source[0]]}
        if source[0] == 'block':
            entry['block'] = source[1]
        if source[0] == 'term':
            entry['term'] = source[1]
        se = s * mp.sqrt(inverse[a][a]) if s is not None else None
        t = b[a] / se if se is not None and se > 0 else None
        col_mean = mp.fsum(X[j]) / n
        entry.update({
            'effect': number(2 * b[a]) if source[0] == 'term' else None,
            'coefficient': number(b[a]),
            'se': number(se),
            't': number(t),
            'p': None if t is None else number(2 * t_sf(abs(t), df)),
            'vif': None if j == 0 else number(inverse[a][a] * mp.fsum((v - col_mean) ** 2 for v in X[j])),
        })
        entry['_t'] = t
        entry['_b'] = b[a]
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
    highest = max((len(t) for t in terms), default=0)

    def order_of(term):
        # A factor's square (definitiveScreening.py) comes after the linear terms.
        return 1.5 if len(term) == 2 and term[0] == term[1] else len(term)

    for order in sorted({*range(1, highest + 1), 1.5}):
        own = [j for j, s_ in enumerate(sources) if s_[0] == 'term' and order_of(terms[s_[1]]) == order]
        if all(aliased[j] for j in own):
            continue
        anova.append(dict(kind='squares', **group(own)) if order == 1.5 else dict(kind='order', order=order, **group(own)))
        for j in own:
            if not aliased[j]:
                anova.append(dict(kind='term', term=sources[j][1], **group([j])))
    if curvature:
        anova.append(dict(kind='curvature', **group([j for j, s_ in enumerate(sources) if s_[0] == 'center'])))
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

    # Aliased terms and alias chains.
    def same(a, c):
        if a == c:
            return 1
        if all(x == -z for x, z in zip(a, c)):
            return -1
        return None

    aliased_out = []
    for j, source in enumerate(sources):
        if source[0] == 'term' and aliased[j]:
            found = None
            for i in range(j):
                if sources[i][0] == 'term' and not aliased[i]:
                    sign = same(X[j], X[i])
                    if sign is not None:
                        found = (sources[i][1], sign)
                        break
            confounded = found is None and blocks is not None and all(
                X[j][h] == X[j][i] for i in range(n) for h in range(i) if blocks[h] == blocks[i])
            aliased_out.append({'term': source[1], 'with': found[0] if found else None, 'sign': found[1] if found else 1,
                                'blocks': confounded})
    candidates = [list(c) for r in (1, 2, 3) for c in itertools.combinations(range(k), r)]
    candidates.sort(key=lambda c: (len(c), c))
    model = [s_[1] for j, s_ in enumerate(sources) if s_[0] == 'term' and not aliased[j]]
    chains = []
    for t in model:
        own = [product(terms[t], i) for i in range(n)]
        chain = []
        for c in candidates:
            if c == terms[t]:
                continue
            sign = same([product(c, i) for i in range(n)], own)
            if sign is not None:
                chain.append({'factors': c, 'sign': sign})
        if chain:
            chains.append({'term': t, 'aliases': chain})

    # The effects plots and their judgment.
    term_coefficients = [c for c in coefficients if c['kind'] == 'term' and c['effect'] is not None]
    judged = df > 0 and mse > 0
    effect_values = [c['effect'] for c in term_coefficients]
    lenth = None
    if not judged and len(effect_values) >= 2:
        m = len(effect_values)
        absolute = [abs(mp.mpf(v)) for v in effect_values]
        s0 = mp.mpf('1.5') * median(absolute)
        small = [v for v in absolute if v < mp.mpf('2.5') * s0]
        pse = mp.mpf('1.5') * median(small if small else absolute)
        ldf = mp.mpf(m) / 3
        gamma = (1 + (1 - mp.mpf(alpha)) ** (mp.mpf(1) / m)) / 2
        lenth = {'pse': number(pse), 'me': number(t_isf(mp.mpf(alpha) / 2, ldf) * pse),
                 'sme': number(t_isf(1 - gamma, ldf) * pse), 'df': number(ldf)}
    critical = number(t_isf(mp.mpf(alpha) / 2, df)) if judged else None
    m = len(term_coefficients)
    plotted = [float(c['_t']) if judged else c['effect'] for c in term_coefficients]

    def rank(values, i):
        v = values[i]
        out = 0
        for j, w in enumerate(values):
            if abs(w - v) <= TIED * max(abs(w), abs(v)):
                out += j < i
            else:
                out += w < v
        return out

    absolute_plotted = [abs(v) for v in plotted]
    effects = []
    for i, c in enumerate(term_coefficients):
        if judged:
            significant = c['p'] is not None and c['p'] < alpha
        else:
            significant = lenth is not None and abs(c['effect']) > lenth['me']
        effects.append({
            'term': c['term'], 'effect': c['effect'], 'standardized': c['t'] if judged else None,
            'normalScore': number(normal_inv((mp.mpf(rank(plotted, i)) + mp.mpf('0.5')) / m)),
            'halfNormalScore': number(normal_inv(mp.mpf('0.5') + mp.mpf('0.5') * (rank(absolute_plotted, i) + mp.mpf('0.5')) / m)),
            'significant': significant,
        })

    # The equations in uncoded units, from the coefficients as reported.
    equations = []
    if ranges:
        text = [f for f in range(k) if ranges[f] is None]
        for combo in range(1 << len(text)):
            levels = [1 if combo >> b_ & 1 else -1 for b_ in range(len(text))]
            sums = {(): mp.mpf(0)}
            for c in coefficients:
                if c['kind'] == 'constant':
                    sums[()] += mp.mpf(c['coefficient'])
                elif c['kind'] == 'term':
                    sign = 1
                    numeric = []
                    for f in terms[c['term']]:
                        if ranges[f] is not None:
                            lo, hi = mp.mpf(ranges[f][0]), mp.mpf(ranges[f][1])
                            numeric.append((f, (lo + hi) / 2, (hi - lo) / 2))
                        else:
                            sign *= levels[text.index(f)]
                    for subset in range(1 << len(numeric)):
                        value = sign * mp.mpf(c['coefficient'])
                        chosen = []
                        for bit, (f, mid, half) in enumerate(numeric):
                            if subset >> bit & 1:
                                value /= half
                                chosen.append(f)
                            else:
                                value *= -mid / half
                        key = tuple(chosen)
                        sums[key] = sums.get(key, mp.mpf(0)) + value
            ordered = sorted(sums.items(), key=lambda kv: (len(kv[0]), list(kv[0])))
            equations.append({'levels': levels, 'terms': [{'factors': list(f), 'coefficient': number(v)} for f, v in ordered]})

    standardized = [number(e[i] / (s * mp.sqrt(1 - leverage[i]))) if s is not None and s > 0 and 1 - leverage[i] > mp.mpf('1e-12') else None
                    for i in range(n)]
    for c in coefficients:
        del c['_t'], c['_b']
    return {
        'n': n, 'rank': p, 'cornerPoints': corners, 'centerPoints': centers, 'blocks': nb,
        'botched': sum(1 for i in range(n) if any(f[i] not in (-1, 0, 1) for f in factors)), 'model': model,
        'coefficients': coefficients, 's': number(s),
        'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if sst > 0 and df > 0 else None,
        'rSquaredPred': number(1 - press / sst) if press is not None and sst > 0 else None,
        'press': number(press), 'anova': anova, 'aliased': aliased_out, 'aliases': chains, 'effects': effects,
        'critical': critical, 'lenth': lenth, 'equations': equations,
        'fits': [number(v) for v in fits], 'residuals': [number(v) for v in e],
        'standardized': standardized, 'leverage': [number(h) for h in leverage],
    }


def case(name, y, factors, terms, **options):
    inp = {'y': y, 'factors': factors, 'terms': terms, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def full(k):
    return [[1 if i >> j & 1 else -1 for i in range(1 << k)] for j in range(k)]


def every(k, highest):
    out = [list(c) for r in range(1, highest + 1) for c in itertools.combinations(range(k), r)]
    out.sort(key=lambda c: (len(c), c))
    return out


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


FILTRATION = [45, 71, 48, 65, 68, 60, 80, 65, 43, 100, 45, 104, 75, 86, 70, 96]
out = case("Montgomery's filtration rate, every effect", FILTRATION, full(4), every(4, 4))
check([round(e['effect'], 3) for e in out['effects']][:4] == [21.625, 3.125, 9.875, 14.625], 'filtration effects')
check(abs(out['lenth']['pse'] - 2.625) < 1e-12, 'filtration PSE')
out = case("Montgomery's filtration rate, reduced", FILTRATION, full(4), [[0], [2], [3], [0, 2], [0, 3]],
           ranges=[[-1, 1]] * 4)
check(abs([r for r in out['anova'] if r['kind'] == 'error'][0]['ss'] - 195.125) < 1e-9, 'filtration SSE 195.125 (Table 6.13)')
blocks = [int(math.prod(f[i] for f in full(4)) > 0) for i in range(16)]
case("Montgomery's filtration rate in two blocks", FILTRATION, full(4), every(4, 2), blocks=blocks)
# A 2^3 in two blocks on ABC with every term asked for: ABC is confounded with the blocks, not with
# another term.
blocks3 = [int(math.prod(f[i] for f in full(3)) > 0) for i in range(8)]
out = case('A 2^3 in two blocks with ABC asked for', [12.1, 15.4, 13.0, 17.9, 11.6, 16.2, 13.8, 18.5], full(3), every(3, 3), blocks=blocks3)
check(out['aliased'] == [{'term': 6, 'with': None, 'sign': 1, 'blocks': True}], 'ABC confounded with the blocks')

adhesive_factors = full(3)
adhesive_factors.append([adhesive_factors[0][i] * adhesive_factors[1][i] * adhesive_factors[2][i] for i in range(8)])
adhesive_factors = [f + [0, 0, 0] for f in adhesive_factors]
ADHESIVE = [41.3, 50.3, 46.7, 60.9, 43.3, 47.9, 44.0, 63.6, 50.6, 49.9, 51.3]
out = case("The Learn article's bracket adhesive", ADHESIVE, adhesive_factors, every(4, 2), ranges=[[60, 80], [20, 40], [2, 4], [2, 3]])
check(abs(out['s'] - 0.7) < 1e-12, 'adhesive S')
case("The bracket adhesive without curvature", ADHESIVE, adhesive_factors, every(4, 2), curvature=False,
     ranges=[[60, 80], [20, 40], [2, 4], [2, 3]])
case("The bracket adhesive at alpha 0.10, main effects", ADHESIVE, adhesive_factors, every(4, 1), alpha=0.1,
     ranges=[[60, 80], [20, 40], [2, 4], [2, 3]])
out = case("The Learn article's copper etch", [9.26, 11.31, 9.15, 12.11, 9.64, 16.90, 9.55, 17.19], full(3), every(3, 3))
check(abs(out['lenth']['pse'] - 0.26625) < 1e-12, 'etch PSE')

# Replicates: lack of fit and pure error, with a text factor (its range left out).
rng = random.Random(7)
rep = full(3)
rep = [f + f for f in rep]
y = [round(50 + 4 * rep[0][i] - 2 * rep[1][i] + 1.5 * rep[0][i] * rep[2][i] + rng.gauss(0, 1), 2) for i in range(16)]
case('A replicated 2^3 with a text factor', y, rep, every(3, 1), ranges=[[150, 170], None, [0.5, 1.5]])
case('A replicated 2^3, every interaction, alpha 0.01', y, rep, every(3, 3), alpha=0.01, ranges=[[150, 170], None, None])

# A half fraction of five factors in two blocks with two center points per block.
half = full(4)
half.append([math.prod(half[j][i] for j in range(4)) for i in range(16)])
cp = [f + [0, 0, 0, 0] for f in half]
blk = [int(half[0][i] * half[1][i] > 0) for i in range(16)] + [0, 0, 1, 1]
y = [round(80 + 3 * cp[0][i] + 2 * cp[2][i] - 1.2 * cp[0][i] * cp[2][i] + (1.5 if i >= 16 else 0) + rng.gauss(0, 0.8), 1) for i in range(20)]
case('A 2^(5-1) in two blocks with center points', y, cp, every(5, 2), blocks=blk, ranges=[[1, 2], [10, 20], [0.1, 0.3], [5, 9], [100, 200]])

# A 12-run screening design (Plackett and Burman's first row), main effects only.
first = [1, 1, -1, 1, 1, 1, -1, -1, -1, 1, -1]
rows = [first[-i:] + first[:-i] if i else first for i in range(11)] + [[-1] * 11]
pb = [[rows[r][j] for r in range(12)] for j in range(7)]
y = [round(20 + 2 * pb[0][r] - 1.5 * pb[3][r] + rng.gauss(0, 0.5), 2) for r in range(12)]
case('A 12-run Plackett-Burman design, main effects', y, pb, every(7, 1))

# A saturated 2^(3) with every interaction and replicates of the center (Lenth is not used).
f3 = [f + [0, 0, 0, 0] for f in full(3)]
y = [round(10 + 3 * f3[0][i] + rng.gauss(0, 0.3), 3) for i in range(12)]
case('A 2^3 with every effect and four center points', y, f3, every(3, 3), ranges=[[1, 3], [5, 7], [2, 6]])

# Far from 1: the filtration rate times 1e150 and 1e-150, and a response a billion off.
case('The filtration rate times 1e150', [v * 1e150 for v in FILTRATION], full(4), [[0], [2], [3], [0, 2], [0, 3]])
case('The filtration rate times 1e-150', [v * 1e-150 for v in FILTRATION], full(4), [[0], [2], [3], [0, 2], [0, 3]])
case('The filtration rate a billion off', [v + 1e9 for v in FILTRATION], full(4), every(4, 2), ranges=[[100, 300], [1e6, 2e6], [0.001, 0.002], [-5, 5]])

# Botched runs: settings that missed their planned levels, coded as they were run, (x - m)/h.
# Montgomery's filtration rate with temperature set 3% short on run 4 and the stirring rate 8%
# high on run 13: the effects are no longer orthogonal, and no term aliases another.
botched = [list(f) for f in full(4)]
botched[0][3] = 0.94
botched[3][12] = 1.08
out = case("The filtration rate with two botched runs", FILTRATION, botched, every(4, 2), ranges=[[24, 35], [10, 15], [2, 4], [15, 30]])
check(out['botched'] == 2 and out['aliases'] == [], 'botched runs: counted, no alias chains')
case("The filtration rate with two botched runs, reduced", FILTRATION, botched, [[0], [2], [3], [0, 2], [0, 3]])
# The bracket adhesive with a center point run off the middle on one factor and a corner run past
# its level: the center points keep their indicator, and the run off the middle is a corner run.
adhesive_botched = [list(f) for f in adhesive_factors]
adhesive_botched[1][9] = 0.1
adhesive_botched[2][5] = -1.2
out = case("The bracket adhesive with a center point off the middle", ADHESIVE, adhesive_botched, every(4, 2),
           ranges=[[60, 80], [20, 40], [2, 4], [2, 3]])
check(out['centerPoints'] == 2 and out['botched'] == 2, 'one center point less')
# A replicated 2^3 in two blocks, three runs botched, every interaction, and a text factor.
rep_botched = [list(f) for f in rep]
rep_botched[0][2] = 1.15
rep_botched[2][9] = -0.85
rep_botched[0][14] = -1.05
y = [round(50 + 4 * rep_botched[0][i] - 2 * rep_botched[1][i] + 1.5 * rep_botched[0][i] * rep_botched[2][i] + rng.gauss(0, 1), 2)
     for i in range(16)]
case('A replicated 2^3 in two blocks with three botched runs', y, rep_botched, every(3, 3), blocks=[0] * 8 + [1] * 8,
     ranges=[[150, 170], None, [0.5, 1.5]])
# Botched settings far from the levels and values a billion off.
far = [list(f) for f in full(3)]
far[1][4] = 0.3
far[2][7] = 2.5
case('A 2^3 with a run far off its level, a billion off', [v + 1e9 for v in [12.1, 15.4, 13.0, 17.9, 11.6, 16.2, 13.8, 18.5]],
     far, every(3, 1), ranges=[[100, 300], [1e6, 2e6], [0.001, 0.002]])

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
