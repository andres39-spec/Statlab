"""
Reference values for StatLab's Stat › ANOVA › General linear model
(crates/statlab-engine/src/fit_regression.rs with the general linear model's
coding), worked out with mpmath at 60 significant digits from the methods
common quality software's help documents:

- The design matrix: a constant, then each term's columns in order. A
  factor of k levels is k − 1 columns coded (1, 0, −1): the column of level
  j is 1 at level j, −1 at the last level and 0 elsewhere; a covariate is
  its values; a term crossing several predictors has a column for each
  combination of its factors' levels but the last (the first factor's level
  varying slowest), the product of their codes times its covariates'
  values. A column is aliased, and left out, when what is left of it after
  the columns kept before it is at most 1e-9 of its spread about its mean.
- b = (XᵀX)⁻¹Xᵀy, SE(bⱼ) = √(MSE·[(XᵀX)⁻¹]ⱼⱼ), t and its two-sided p.
- The adjusted (Type III) SS of a term: the error the model would have
  without that term's columns less its own; the sequential (Type I) SS: what
  the term's columns lower the error by after the terms before it; each on
  as many degrees of freedom as columns it keeps, F = MS/MSE.
- The fitted mean at a combination of a term's factors' levels: x₀ᵀb, where
  x₀ codes those levels, gives every other factor's columns 0 (its levels
  weighed alike) and each covariate its mean; SE = S√(x₀ᵀ(XᵀX)⁻¹x₀) and the
  interval mean ± t·SE, t the 1 − (1 − level)/2 quantile on the error's
  degrees of freedom. None when a column is aliased (the means are then not
  estimable).
- Tukey's comparisons of each factor alone in the model: for each pair of
  its levels a < b, the difference of their fitted means (b's less a's),
  its SE = S√(dᵀ(XᵀX)⁻¹d) with d the difference of their rows, T = diff/SE,
  the adjusted p P(Q > |T|√2) for the studentized range of k means on the
  error's degrees of freedom, the interval diff ± q·SE/√2 with
  P(Q > q) = 1 − level, each interval's own confidence 1 − 2P(t > q/√2), and
  the grouping letters by Piepho's algorithm on the pairs with p < 1 − level.
  The studentized range is mpmath's own integral (as in anovaTests.py), at
  17 digits, and q is solved on it by the secant method from SciPy's.

The published checks: Montgomery's battery life by material and temperature
(Design and Analysis of Experiments, 8th ed., Example 5.1, Table 5.5: the
sums of squares 10683.72, 39118.72, 9613.78 and 18230.75, the material means
83.17, 108.33 and 125.08) and his fiber strength by machine with the
diameter as a covariate (section 15.3: the slope 0.954, SSE 27.99, the
machines' adjusted SS 13.28 with F 2.61 and P 0.118, and the adjusted means
40.38, 41.42 and 38.80), which crates/statlab-engine/tests/general_linear_model.rs
also holds the engine to.

The output is src/analyses/references/general-linear-model.json. Run from
the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/generalLinearModel.py > src/analyses/references/general-linear-model.json
"""
import itertools, json, math, random, sys
import mpmath as mp
from scipy import stats

mp.mp.dps = 60
ALIAS = mp.mpf('1e-9')
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2
CASES = []


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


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


def t_quantile(q, df):
    """The t with an upper tail of q."""
    start = mp.mpf(float(stats.t.isf(float(q), float(df))))
    return mp.findroot(lambda t: t_sf(t, df) - q, (start, start * (1 + mp.mpf('1e-6'))), solver='secant', tol=mp.mpf(10) ** -50)


# ---- The studentized range, by mpmath (as anovaTests.py) -----------------------------------------

def range_upper_inner(w, k):
    def f(z):
        up = mp.ncdf(-z)
        r = mp.ncdf(-z - w) / up
        return mp.npdf(z) * up ** (k - 1) * (1 - (1 - r) ** (k - 1))
    c = -w / 2
    return k * mp.quad(f, [-mp.inf, c - 8, c, c + 8, mp.inf], method='gauss-legendre')


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


def range_sf(q, k, nu):
    """P(Q > q) for the studentized range of k means on ν degrees of freedom (whole ν)."""
    if k == 2:
        return 2 * t_sf(q / mp.sqrt(2), nu)
    with mp.workdps(17):
        q = mp.mpf(q)
        sd = 1 / mp.sqrt(2 * mp.mpf(nu))
        points = sorted({mp.mpf(0)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0}) + [mp.inf]
        f = lambda s: scale_density(s, nu) * range_upper_inner(q * s, k)
        return +mp.quad(f, points, method='gauss-legendre')


def range_isf(alpha, k, nu):
    if k == 2:
        return mp.sqrt(2) * t_quantile(alpha / 2, nu)
    start = mp.mpf(float(stats.studentized_range.isf(float(alpha), k, float(nu))))
    with mp.workdps(17):
        return mp.findroot(lambda q: range_sf(q, k, nu) - alpha, (start, start * (1 + mp.mpf('1e-7'))), solver='secant', tol=mp.mpf(10) ** -15)


def letters(index):
    out = ''
    index += 1
    while index:
        index, r = divmod(index - 1, 26)
        out = chr(65 + r) + out
    return out


def grouping(means, pairs, alpha):
    """Piepho's insert-and-absorb algorithm, as anovaTests.py."""
    k = len(means)
    order = sorted(range(k), key=lambda i: (-means[i], i))
    rank = {level: r for r, level in enumerate(order)}
    significant = sorted(((min(rank[p['i']], rank[p['j']]), max(rank[p['i']], rank[p['j']])) for p in pairs
                          if p['p'] is not None and p['p'] < alpha))
    columns = [list(range(k))]
    for a, b in significant:
        split = []
        for column in columns:
            if a in column and b in column:
                split.append([x for x in column if x != b])
                split.append([x for x in column if x != a])
            else:
                split.append(column)
        kept = []
        for i, column in enumerate(split):
            if any(set(column) < set(other) or (set(column) == set(other) and j < i) for j, other in enumerate(split) if j != i):
                continue
            kept.append(column)
        columns = kept
    columns.sort()
    separator = ' ' if len(columns) > 26 else ''
    return [separator.join(letters(c) for c, column in enumerate(columns) if rank[level] in column) for level in range(k)]


# ---- The general linear model --------------------------------------------------------------------

def code(count, level, column):
    """The (1, 0, −1) code of a level in the column of level `column`."""
    if level == column:
        return 1
    return -1 if level == count - 1 else 0


def design(inp):
    cont, cats, terms = inp['continuous'], inp['categorical'], inp['terms']
    c, n = len(cont), len(inp['y'])
    columns = [([mp.mpf(1)] * n, None, [], [], [])]
    for t, term in enumerate(terms):
        factors = [f - c for f in term if f >= c]
        covariates = [f for f in term if f < c]
        for levels in itertools.product(*[range(len(cats[k]['levels']) - 1) for k in factors]):
            values = []
            for i in range(n):
                v = mp.mpf(1)
                for k, level in zip(factors, levels):
                    v *= code(len(cats[k]['levels']), cats[k]['codes'][i], level)
                for f in covariates:
                    v *= mp.mpf(cont[f][i])
                values.append(v)
            columns.append((values, t, list(levels), factors, covariates))
    return columns


def solve(X, y, keep):
    n = len(y)
    scale = [mp.mpf(2) ** -mp.mag(max(abs(v) for v in X[a])) for a in keep]
    A = mp.matrix([[mp.fsum(X[a][i] * X[b][i] for i in range(n)) * sa * sb for b, sb in zip(keep, scale)] for a, sa in zip(keep, scale)])
    r = mp.matrix([mp.fsum(X[a][i] * y[i] for i in range(n)) * sa for a, sa in zip(keep, scale)])
    inverse = A ** -1
    b = inverse * r
    k = len(keep)
    for a in range(k):
        b[a] *= scale[a]
        for cc in range(k):
            inverse[a, cc] *= scale[a] * scale[cc]
    e = [mp.mpf(y[i]) - mp.fsum(b[j] * X[keep[j]][i] for j in range(k)) for i in range(n)]
    return b, inverse, e


def spread(values):
    mean = mp.fsum(values) / len(values)
    return mp.sqrt(mp.fsum((v - mean) ** 2 for v in values))


def glm(inp):
    y = [mp.mpf(v) for v in inp['y']]
    n = len(y)
    level = inp.get('level', 0.95)
    alpha = 1 - mp.mpf(level)
    cats, terms = inp['categorical'], inp['terms']
    c = len(inp['continuous'])
    columns = design(inp)
    X = [col[0] for col in columns]
    keep, aliased = [], []
    for j in range(len(columns)):
        size = mp.sqrt(n) if j == 0 else spread(X[j])
        if len(keep) >= n or size == 0:
            aliased.append(True)
            continue
        _, _, r = solve(X, X[j], keep)
        if mp.sqrt(mp.fsum(v * v for v in r)) <= ALIAS * size:
            aliased.append(True)
            continue
        aliased.append(False)
        keep.append(j)
    p = len(keep)
    b, V, e = solve(X, y, keep)
    sse_raw = mp.fsum(v * v for v in e)
    sst = spread(y) ** 2
    sse = mp.mpf(0) if sse_raw <= ROUNDING * sst else sse_raw
    df = n - p
    mse = sse / df
    s = mp.sqrt(mse)
    place = {j: a for a, j in enumerate(keep)}

    def test(df_, ss):
        if df_ == 0:
            return {'df': 0, 'ss': None, 'f': None, 'p': None}
        f = (ss / df_) / mse if mse > 0 else None
        return {'df': df_, 'ss': number(ss), 'f': number(f), 'p': number(f_sf(f, df_, df)) if f is not None else None}

    coefficients = []
    for j in range(len(columns)):
        if aliased[j]:
            coefficients.append({'coef': None, 'se': None, 't': None, 'p': None})
            continue
        a = place[j]
        se = s * mp.sqrt(V[a, a])
        t = b[a] / se if se > 0 else None
        coefficients.append({'coef': number(b[a]), 'se': number(se), 't': number(t), 'p': number(2 * t_sf(abs(t), df)) if t is not None else None})

    adjusted, sequential = [], []
    before = [0]
    error_before = sst if keep and keep[0] == 0 else None
    for t in range(len(terms)):
        own = [j for j in keep if columns[j][1] == t]
        rest = [j for j in keep if columns[j][1] != t]
        _, _, er = solve(X, y, rest)
        adjusted.append(test(len(own), mp.fsum(v * v for v in er) - sse_raw))
        before += own
        _, _, eb = solve(X, y, before)
        error_now = mp.fsum(v * v for v in eb)
        sequential.append(test(len(own), error_before - error_now))
        error_before = error_now

    out = {
        'coefficients': coefficients, 'terms': adjusted, 'sequential': sequential,
        'error': {'df': df, 'ss': number(sse)}, 'total': {'df': n - 1, 'ss': number(sst)},
        's': number(s), 'rSquared': number(1 - sse / sst),
    }
    if not (inp.get('means') or inp.get('comparisons')):
        return out
    if any(aliased):
        out['means'] = None
        out['comparisons'] = None
        return out

    centers = [mp.fsum(mp.mpf(v) for v in col) / n for col in inp['continuous']]
    tq = t_quantile(alpha / 2, df)

    def mean_row(factors, levels):
        row = []
        for _, _, column_levels, column_factors, covariates in columns:
            v = mp.mpf(1)
            for k, lv in zip(column_factors, column_levels):
                if k in factors:
                    v *= code(len(cats[k]['levels']), levels[factors.index(k)], lv)
                else:
                    v = mp.mpf(0)
            for f in covariates:
                v *= centers[f]
            row.append(v)
        return row

    def estimate(row):
        x = [row[j] for j in keep]
        value = mp.fsum(b[a] * x[a] for a in range(p))
        h = mp.fsum(x[a] * V[a, bb] * x[bb] for a in range(p) for bb in range(p))
        return value, s * mp.sqrt(h)

    means, rows = [], []
    for t, term in enumerate(terms):
        if any(f < c for f in term):
            continue
        factors = [f - c for f in term]
        term_means, term_rows = [], []
        for levels in itertools.product(*[range(len(cats[k]['levels'])) for k in factors]):
            row = mean_row(factors, list(levels))
            m, se = estimate(row)
            term_means.append({'levels': list(levels), 'mean': number(m), 'se': number(se), 'lower': number(m - tq * se), 'upper': number(m + tq * se)})
            term_rows.append(row)
        means.append({'term': t, 'means': term_means})
        rows.append(term_rows)
    comparisons = []
    for term_means, term_rows in zip(means, rows):
        term = terms[term_means['term']]
        if len(term) != 1:
            continue
        k = len(term_rows)
        q = range_isf(alpha, k, df)
        pairs = []
        for a in range(k):
            for bb in range(a + 1, k):
                d = [x - y_ for x, y_ in zip(term_rows[bb], term_rows[a])]
                diff, se = estimate(d)
                T = diff / se
                pairs.append({
                    'i': a, 'j': bb, 'diff': number(diff), 'se': number(se),
                    'lower': number(diff - q * se / mp.sqrt(2)), 'upper': number(diff + q * se / mp.sqrt(2)),
                    't': number(T), 'p': number(range_sf(abs(T) * mp.sqrt(2), k, df)),
                })
        comparisons.append({
            'term': term_means['term'], 'factor': term[0] - c,
            'confidence': number(1 - 2 * t_sf(q / mp.sqrt(2), df)),
            'pairs': pairs,
            'grouping': grouping([m['mean'] for m in term_means['means']], pairs, float(alpha)),
        })
    out['means'] = means if inp.get('means') else None
    out['comparisons'] = comparisons if inp.get('comparisons') else None
    return out


def case(name, y, continuous=(), categorical=(), terms=(), means=True, comparisons=True, level=None):
    inp = {
        'y': list(y), 'continuous': [list(col) for col in continuous],
        'categorical': [{'levels': list(levels), 'codes': list(codes)} for levels, codes in categorical],
        'terms': [list(t) for t in terms], 'means': means, 'comparisons': comparisons,
    }
    if level is not None:
        inp['level'] = level
    CASES.append({'name': name, 'input': inp, 'output': glm(inp)})
    return CASES[-1]['output']


# ---- Montgomery's battery life (Example 5.1) ------------------------------------------------------

LIFE = [
    [[130, 155, 74, 180], [34, 40, 80, 75], [20, 70, 82, 58]],
    [[150, 188, 159, 126], [136, 122, 106, 115], [25, 70, 58, 45]],
    [[138, 110, 168, 160], [174, 120, 150, 139], [96, 82, 60, 104]],
]
life, material, temperature = [], [], []
for m, temps in enumerate(LIFE):
    for t, values in enumerate(temps):
        for v in values:
            life.append(v)
            material.append(m)
            temperature.append(t)
MATERIAL = (['1', '2', '3'], material)
TEMPERATURE = (['15', '70', '125'], temperature)
out = case('battery life', life, categorical=[MATERIAL, TEMPERATURE], terms=[[0], [1], [0, 1]])
for got, printed in zip([out['terms'][0]['ss'], out['terms'][1]['ss'], out['terms'][2]['ss'], out['error']['ss']], [10683.72, 39118.72, 9613.78, 18230.75]):
    check(round(got, 2) == printed, f'battery SS {got} against {printed}')
for got, printed in zip([m['mean'] for m in out['means'][0]['means']], [83.17, 108.33, 125.08]):
    check(round(got, 2) == printed, f'battery mean {got} against {printed}')
case('battery life at 90%', life, categorical=[MATERIAL, TEMPERATURE], terms=[[0], [1], [0, 1]], level=0.9)
case('battery life, main effects', life, categorical=[MATERIAL, TEMPERATURE], terms=[[0], [1]])

# ---- Montgomery's fiber strength with the diameter as covariate (section 15.3) ------------------

FIBER_Y = [36, 41, 39, 42, 49, 40, 48, 39, 45, 44, 35, 37, 42, 34, 32]
FIBER_X = [20, 25, 24, 25, 32, 22, 28, 22, 30, 28, 21, 23, 26, 21, 15]
MACHINE = (['1', '2', '3'], [i // 5 for i in range(15)])
out = case('fiber strength', FIBER_Y, continuous=[FIBER_X], categorical=[MACHINE], terms=[[0], [1]])
check(round(out['coefficients'][1]['coef'], 3) == 0.954, 'fiber slope')
check(round(out['error']['ss'], 2) == 27.99, 'fiber SSE')
check(round(out['terms'][1]['ss'], 2) == 13.28 and round(out['terms'][1]['f'], 2) == 2.61 and round(out['terms'][1]['p'], 3) == 0.118, 'fiber machines')
for got, printed in zip([m['mean'] for m in out['means'][0]['means']], [40.38, 41.42, 38.80]):
    check(round(got, 2) == printed, f'fiber adjusted mean {got} against {printed}')
case('fiber strength, separate slopes', FIBER_Y, continuous=[FIBER_X], categorical=[MACHINE], terms=[[0], [1], [0, 1]])
case('fiber strength a billion off', [v + 1e9 for v in FIBER_Y], continuous=[[v + 1e9 for v in FIBER_X]], categorical=[MACHINE], terms=[[0], [1]])

# ---- Seeded designs ------------------------------------------------------------------------------

rng = random.Random(20261221)


def seeded_factors(counts, replicates, drop=0):
    """Every combination of the factors' levels, replicated, a few rows dropped (unbalanced)."""
    rows = [combo for combo in itertools.product(*[range(k) for k in counts]) for _ in range(replicates)]
    for _ in range(drop):
        rows.pop(rng.randrange(len(rows)))
    return rows


rows = seeded_factors([2, 3], 3, drop=4)
y = [round(50 + 3 * a - 2 * b + (1.5 if a == 1 and b == 2 else 0) + rng.gauss(0, 1.2), 2) for a, b in rows]
case('unbalanced two-way with interaction', y,
     categorical=[(['low', 'high'], [r[0] for r in rows]), (['A', 'B', 'C'], [r[1] for r in rows])], terms=[[0], [1], [0, 1]])

rows = seeded_factors([2, 2, 2], 2, drop=3)
y = [round(20 + 2 * a + b - c + 0.8 * a * b * c + rng.gauss(0, 0.7), 3) for a, b, c in rows]
case('three factors with the three-way interaction', y,
     categorical=[(['-', '+'], [r[i] for r in rows]) for i in range(3)],
     terms=[[0], [1], [2], [0, 1], [0, 2], [1, 2], [0, 1, 2]])

rows = seeded_factors([2, 2, 2, 2], 2)
y = [round(10 + a + b + c + d + 0.5 * a * b * c * d + rng.gauss(0, 0.5), 2) for a, b, c, d in rows]
case('four factors crossed', y,
     categorical=[(['-', '+'], [r[i] for r in rows]) for i in range(4)],
     terms=[[0], [1], [2], [3], [0, 1, 2, 3]])

rows = seeded_factors([4, 3], 2, drop=2)
x = [round(rng.uniform(10, 20), 1) for _ in rows]
y = [round(5 + 0.7 * xi + [0, 1.5, -1, 2][a] + [0, -0.5, 0.5][b] + rng.gauss(0, 0.6), 2) for xi, (a, b) in zip(x, rows)]
case('two factors and a covariate', y, continuous=[x],
     categorical=[(['P', 'Q', 'R', 'S'], [r[0] for r in rows]), (['day 1', 'day 2', 'day 3'], [r[1] for r in rows])],
     terms=[[0], [1], [2]])

rows = [r for r in seeded_factors([3, 3], 2) if r != (2, 2)]
y = [round(30 + a - b + rng.gauss(0, 1), 2) for a, b in rows]
case('an empty cell', y, categorical=[(['1', '2', '3'], [r[0] for r in rows]), (['x', 'y', 'z'], [r[1] for r in rows])],
     terms=[[0], [1], [0, 1]])

rows = seeded_factors([5], 4, drop=3)
y = [round(1e-150 * (7 + [0, 0.4, 0.9, 1.6, 0.2][a] + rng.gauss(0, 0.3)), 160) for (a,) in rows]
case('five levels near 1e-150', y, categorical=[(['a', 'b', 'c', 'd', 'e'], [r[0] for r in rows])], terms=[[0]])

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
