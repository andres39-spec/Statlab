"""
Reference values for StatLab's Stat › ANOVA › Mixed effects model
(crates/statlab-engine/src/mixed_model.rs), worked out with mpmath at 40
significant digits from the definitions, on dense n × n matrices (the engine
works on the random levels' cross products instead, so the two share no
formula but the definitions):

    y = Xβ + Σ Zᵣuᵣ + ε,  uᵣ ~ N(0, σᵣ²I),  ε ~ N(0, σ²I),  V = σ²I + Σ σᵣ²ZᵣZᵣᵀ.

- The fixed part X: a constant, then each fixed term's columns. A factor of
  k levels is k − 1 columns coded (1, 0, −1), a nested one its levels but the
  last within each combination of the factors it is nested in, a covariate its
  values, a crossed term the products of its parts' columns. A column with
  nothing left after the ones before it is aliased and left out.
- A term with a random factor (or nested in one) is random: Zᵣ marks each
  combination of its factors' levels seen in the data.
- REML: −2 ln L = ln|V| + ln|XᵀV⁻¹X| + rᵀV⁻¹r + (n − p) ln 2π; ML: ln|V| + rᵀV⁻¹r
  + n ln 2π. The optimum is found in doubles from many starts and finished
  by Newton's method on the exact score and observed information; the score
  is then 0 to 30 digits, the information positive definite, and at a
  component of 0 the likelihood falls as the component leaves 0.
- The components' covariance W is the inverse of the observed information of
  the components above 0; Z = σ̂²/SE with its upper normal tail; intervals
  exp(ln σ̂² ± z·SE/σ̂²).
- The fixed terms' F tests by Kenward and Roger's method, computed here line
  by line as their paper gives it (Small Sample Inference for Fixed Effects
  from Restricted Maximum Likelihood, Biometrics 53, 1997: Φ_A = Φ + 2Λ̂, A₁,
  A₂, B, g, c₁, c₂, c₃, E*, V*, ρ, m and λ), with W as above; and by
  Satterthwaite's, from LΦLᵀ's eigenvectors.
- The coefficients, best linear unbiased predictions, fitted means and
  predictions with Satterthwaite's degrees of freedom 2v²/(gᵀWg), v the
  estimate's variance and g its derivatives in the components: here each
  derivative is a difference quotient of v itself at 40 digits, not a
  formula, so the engine's formulas are checked by it.

Checks: for balanced data with positive estimates the components are the
analysis of variance's, and Kenward-Roger's and Satterthwaite's tests are the
exact F tests of a split plot; the expected information then equals the
observed one. Pinheiro and Bates's fits (Mixed-Effects Models in S and
S-PLUS, 2000) of the rails (section 1.1) and the machines (section 1.3).

The output is src/analyses/references/mixed-model.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/mixedModel.py > src/analyses/references/mixed-model.json
"""
import itertools, json, math, random, sys
import mpmath as mp
import numpy as np
from scipy import optimize, stats

mp.mp.dps = 40
CASES = []


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def near(a, b, tol, what):
    check(abs(a - b) <= tol * max(1, abs(b)), f'{what}: {mp.nstr(a, 20)} against {mp.nstr(b, 20)}')


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


# ---- Tails and quantiles --------------------------------------------------------------------------

def t_sf(t, df):
    t, df = mp.mpf(t), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def f_sf(f, d1, d2):
    f, d1, d2 = mp.mpf(f), mp.mpf(d1), mp.mpf(d2)
    return mp.betainc(d2 / 2, d1 / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def t_isf(q, df):
    start = mp.mpf(float(stats.t.isf(float(q), float(df))))
    return mp.findroot(lambda t: t_sf(t, df) - q, (start, start * (1 + mp.mpf('1e-6'))), solver='secant', tol=mp.mpf(10) ** -34)


def z_isf(q):
    return mp.sqrt(2) * mp.erfinv(1 - 2 * mp.mpf(q))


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
    """P(Q > q) for the studentized range of k means on ν degrees of freedom (as anovaTests.py)."""
    if k == 2:
        return 2 * t_sf(q / mp.sqrt(2), nu)
    whole = abs(nu - mp.nint(nu)) < mp.mpf(10) ** -25
    with mp.workdps(17):
        q, nu = mp.mpf(q), mp.nint(nu) if whole else mp.mpf(nu)
        sd = 1 / mp.sqrt(2 * nu)
        points = sorted({mp.mpf(0)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0}) + [mp.inf]
        f = lambda s: scale_density(s, nu) * range_upper_inner(q * s, k)
        first = 'gauss-legendre' if whole else 'tanh-sinh'
        return +(mp.quad(f, points[:2], method=first) + mp.quad(f, points[1:], method='gauss-legendre'))


ISF = {}


def range_isf(alpha, k, nu):
    """The critical value: one Newton step on mpmath's own tail from SciPy's, which is within about
    1e-9 of it, so that what is left is of the order of 1e-18."""
    if k == 2:
        return mp.sqrt(2) * t_isf(alpha / 2, nu)
    key = (mp.nstr(alpha, 20), k, mp.nstr(nu, 25))
    if key not in ISF:
        start = float(stats.studentized_range.isf(float(alpha), k, float(nu)))
        slope = -float(stats.studentized_range.pdf(start, k, float(nu)))
        step = (range_sf(mp.mpf(start), k, nu) - alpha) / slope
        check(abs(step) < 1e-7 * start, 'a critical value near SciPy\'s')
        ISF[key] = start - step
    return ISF[key]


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
    significant = sorted((min(rank[a], rank[b]), max(rank[a], rank[b])) for a, b, p in pairs if p < alpha)
    columns = [list(range(k))]
    for a, b in significant:
        split = []
        for column in columns:
            if a in column and b in column:
                split += [[x for x in column if x != b], [x for x in column if x != a]]
            else:
                split.append(column)
        columns = [c for i, c in enumerate(split)
                   if not any(set(c) <= set(o) and (len(c) < len(o) or j < i) for j, o in enumerate(split) if j != i)]
    columns.sort()
    return [''.join(letters(c) for c, column in enumerate(columns) if rank[level] in column) for level in range(k)]


# ---- Matrices of mpf as lists of rows -------------------------------------------------------------

def mul(a, b):
    cols = list(zip(*b))
    return [[mp.fdot(row, col) for col in cols] for row in a]


def transpose(a):
    return [list(row) for row in zip(*a)]


def add(a, b, scale=1):
    return [[x + scale * y for x, y in zip(ra, rb)] for ra, rb in zip(a, b)]


def scaled(a, s):
    return [[s * x for x in row] for row in a]


def trace(a):
    return mp.fsum(a[i][i] for i in range(len(a)))


def trace_product(a, b):
    """tr(ab)."""
    return mp.fsum(mp.fdot(row, col) for row, col in zip(a, zip(*b)))


def inverse(a):
    """The inverse and the logarithm of the determinant of a symmetric positive definite matrix."""
    k = len(a)
    low = [[mp.mpf(0)] * k for _ in range(k)]
    for i in range(k):
        for j in range(i + 1):
            rest = a[i][j] - mp.fdot(low[i][:j], low[j][:j])
            if i == j:
                check(rest > 0, 'a positive definite matrix')
                low[i][i] = mp.sqrt(rest)
            else:
                low[i][j] = rest / low[j][j]
    inv_low = [[mp.mpf(0)] * k for _ in range(k)]
    for j in range(k):
        inv_low[j][j] = 1 / low[j][j]
        for i in range(j + 1, k):
            inv_low[i][j] = -mp.fdot(low[i][j:i], [inv_low[m][j] for m in range(j, i)]) / low[i][i]
    cols = [[inv_low[m][i] for m in range(k)] for i in range(k)]
    inv = [[mp.fdot(cols[i][max(i, j):], cols[j][max(i, j):]) for j in range(k)] for i in range(k)]
    return inv, 2 * mp.fsum(mp.log(low[i][i]) for i in range(k))


# ---- The model ------------------------------------------------------------------------------------

def closure(factors, f):
    """The factors f is nested in, directly or through another."""
    seen, stack = [], list(factors[f].get('nested', []))
    while stack:
        g = stack.pop()
        if g not in seen:
            seen.append(g)
            stack += factors[g].get('nested', [])
    return sorted(seen)


def atoms(factors, f, n):
    """The columns of factor f alone, each as the factors it reads and its code for their levels."""
    parents = closure(factors, f)
    codes = factors[f]['codes']
    out = []
    groups = sorted({tuple(factors[g]['codes'][i] for g in parents) for i in range(n)})
    for at in groups:
        levels = sorted({codes[i] for i in range(n) if all(factors[g]['codes'][i] == v for g, v in zip(parents, at))})
        for level in levels[:-1]:
            out.append((f, parents, at, level, levels[-1]))
    return out


def atom_value(atom, level_of):
    f, parents, at, level, last = atom
    if any(level_of(g) != v for g, v in zip(parents, at)):
        return 0
    return 1 if level_of(f) == level else -1 if level_of(f) == last else 0


class Model:
    def __init__(self, inp):
        self.inp = inp
        self.y = [mp.mpf(v) for v in inp['y']]
        self.n = len(self.y)
        self.x = [[mp.mpf(v) for v in col] for col in inp.get('continuous', [])]
        self.factors = inp['factors']
        self.c = len(self.x)
        c, n, factors = self.c, self.n, self.factors
        self.span = [sorted(set([f] + closure(factors, f))) for f in range(len(factors))]
        self.random_terms, self.fixed_terms = [], []
        for t, term in enumerate(inp['terms']):
            inside = sorted({g for f in term if f >= c for g in self.span[f - c]})
            (self.random_terms if any(factors[g]['random'] for g in inside) else self.fixed_terms).append(t)
        # The fixed columns: (term, atoms, covariates), the constant first.
        self.columns = [(None, [], [])]
        for t in self.fixed_terms:
            term = inp['terms'][t]
            for combo in itertools.product(*[atoms(factors, f - c, n) for f in term if f >= c]):
                self.columns.append((t, list(combo), [f for f in term if f < c]))
        design = [[self.column_value(col, lambda g: factors[g]['codes'][i], lambda f: self.x[f][i]) for i in range(n)] for col in self.columns]
        self.columns, design = zip(*[(col, v) for col, v in zip(self.columns, design) if any(v)])
        # The columns kept, by Gram and Schmidt twice at 40 digits.
        self.keep, basis = [], []
        for j, col in enumerate(design):
            mean = mp.fsum(col) / n
            size = mp.fsum(v * v for v in col) if j == 0 else mp.fsum((v - mean) ** 2 for v in col)
            left = list(col)
            for _ in range(2):
                for b in basis:
                    r = mp.fdot(left, b)
                    left = [v - r * w for v, w in zip(left, b)]
            rest = mp.fdot(left, left)
            if size > 0 and rest > mp.mpf('1e-18') * size:
                self.keep.append(j)
                basis.append([v / mp.sqrt(rest) for v in left])
        self.X = transpose([design[j] for j in self.keep])
        self.p = len(self.keep)
        # The random terms' levels seen, and each row's.
        self.levels, self.of = {}, {}
        for t in self.random_terms:
            inside = sorted({g for f in inp['terms'][t] for g in self.span[f - c]})
            rows = [tuple(factors[g]['codes'][i] for g in inside) for i in range(n)]
            self.levels[t] = sorted(set(rows))
            self.of[t] = [self.levels[t].index(r) for r in rows]
        self.inside = {t: sorted({g for f in inp['terms'][t] for g in self.span[f - c]}) for t in self.random_terms}
        self.reml = inp['method'] == 'reml'

    def column_value(self, column, level_of, value_of):
        _, parts, covariates = column
        v = mp.mpf(1)
        for a in parts:
            v *= atom_value(a, level_of)
        for f in covariates:
            v *= value_of(f)
        return v

    def V(self, active, comp):
        """V at the components: the error's first, then each active random term's."""
        n = self.n
        v = [[mp.mpf(0)] * n for _ in range(n)]
        for i in range(n):
            v[i][i] += comp[0]
        for t, s in zip(active, comp[1:]):
            of = self.of[t]
            for i in range(n):
                for j in range(n):
                    if of[i] == of[j]:
                        v[i][j] += s
        return v

    def times_zz(self, t, a):
        """a·ZZᵀ for a random term (the matrix itself for the error)."""
        if t is None:
            return a
        of, q = self.of[t], len(self.levels[t])
        out = []
        for row in a:
            sums = [mp.mpf(0)] * q
            for v, g in zip(row, of):
                sums[g] += v
            out.append([sums[g] for g in of])
        return out

    def pieces(self, active, comp):
        """V⁻¹, Φ, β̂, P, Py and −2 ln L at the components."""
        vi, log_v = inverse(self.V(active, comp))
        vix = mul(vi, self.X)
        phi, log_x = inverse(mul(transpose(self.X), vix))
        half = mul(vix, phi)
        P = add(vi, mul(half, transpose(vix)), -1)
        Py = [mp.fdot(row, self.y) for row in P]
        beta = [mp.fdot(col, self.y) for col in zip(*half)]
        quad = mp.fdot(self.y, Py)
        two = 2 * mp.pi
        value = log_v + quad + (log_x + (self.n - self.p) * mp.log(two) if self.reml else self.n * mp.log(two))
        return vi, phi, beta, P, Py, value

    def score_and_information(self, active, comp):
        """The derivatives of ln L and the observed information of the components."""
        vi, _, _, P, Py, _ = self.pieces(active, comp)
        terms = [None] + list(active)
        for_trace = P if self.reml else vi
        pz = [self.times_zz(t, for_trace) for t in terms]
        zpy = []  # Vᵢ·P·y
        for t in terms:
            zpy.append(self.times_zz(t, [Py])[0])
        score = [(mp.fdot(Py, z) - trace(m)) / 2 for z, m in zip(zpy, pz)]
        pzpy = [[mp.fdot(row, z) for row in P] for z in zpy]
        k = len(terms)
        info = [[mp.fdot(zpy[i], pzpy[j]) - trace_product(pz[i], pz[j]) / 2 for j in range(k)] for i in range(k)]
        expected = [[trace_product(pz[i], pz[j]) / 2 for j in range(k)] for i in range(k)]
        return score, info, expected


def fit_doubles(model):
    """The components at the optimum in doubles, from many starts: the active random terms and
    their components, the error's first."""
    n, p = model.n, model.p
    X = np.array([[float(v) for v in row] for row in model.X])
    # A covariate far from 0 leaves the column space as it is once its mean is taken off.
    X = np.column_stack([np.ones(n)] + [X[:, j] - X[:, j].mean() for j in range(1, p)])
    y0 = model.y[0]
    y = np.array([float(v - y0) for v in model.y])
    scale = max(abs(y))
    y = y / scale
    ZZ = [np.array([[1.0 if a == b else 0.0 for b in model.of[t]] for a in model.of[t]]) for t in model.random_terms]

    def value(ratios):
        H = np.eye(n) + sum(r * m for r, m in zip(ratios, ZZ))
        sign, log_h = np.linalg.slogdet(H)
        hx = np.linalg.solve(H, X)
        xhx = X.T @ hx
        r = y - X @ np.linalg.solve(xhx, hx.T @ y)
        quad = r @ np.linalg.solve(H, r)
        if model.reml:
            return (n - p) * math.log(quad) + log_h + np.linalg.slogdet(xhx)[1]
        return n * math.log(quad) + log_h

    best = None
    R = len(ZZ)
    for start in itertools.product([1e-3, 0.3, 3.0, 100.0], repeat=R):
        out = optimize.minimize(lambda r: value(np.maximum(r, 0)), start, method='L-BFGS-B', bounds=[(0, None)] * R, options={'ftol': 1e-15, 'gtol': 1e-10})
        out = optimize.minimize(lambda r: value(np.abs(r)), out.x, method='Nelder-Mead', options={'xatol': 1e-10, 'fatol': 1e-13, 'maxiter': 4000})
        if best is None or out.fun < best.fun - 1e-9:
            best = out
    ratios = np.abs(best.x)
    # A component is at 0 when leaving it out costs nothing.
    active = list(range(R))
    for r in range(R):
        without = ratios.copy()
        without[r] = 0
        if value(without) <= value(ratios) + 1e-9:
            ratios = without
            active.remove(r)
    H = np.eye(n) + sum(r * m for r, m in zip(ratios, ZZ))
    hx = np.linalg.solve(H, X)
    res = y - X @ np.linalg.solve(X.T @ hx, hx.T @ y)
    s2 = (res @ np.linalg.solve(H, res)) / (n - p if model.reml else n)
    # `ratios` are of y/scale, which leaves them as they are.
    return [model.random_terms[r] for r in active], [mp.mpf(s2) * mp.mpf(scale) ** 2] + [mp.mpf(s2 * ratios[r]) * mp.mpf(scale) ** 2 for r in active]


def newton(model, active, comp):
    for step in range(60):
        score, info, expected = model.score_and_information(active, comp)
        scale = [s * c for s, c in zip(score, comp)]
        if max(abs(v) for v in scale) < mp.mpf(10) ** -32:
            return comp, info, expected
        inv = mp.matrix(info) ** -1
        delta = inv * mp.matrix(score)
        factor = mp.mpf(1)
        while any(c + factor * delta[i] <= 0 for i, c in enumerate(comp)):
            factor /= 2
        comp = [c + factor * delta[i] for i, c in enumerate(comp)]
    raise SystemExit('Newton did not settle')


def analyze(name, inp, tukey=True):
    model = Model(inp)
    n, p, c = model.n, model.p, model.c
    factors, terms = model.factors, inp['terms']
    active, comp = fit_doubles(model)
    comp, info, expected = newton(model, active, comp)
    k = len(comp)
    W = mp.matrix(info) ** -1
    check(all(mp.det(mp.matrix(info)[:i, :i]) > 0 for i in range(1, k + 1)), f'{name}: a maximum')
    # A component at 0: the likelihood falls as it leaves 0.
    vi, phi, beta, P, Py, value = model.pieces(active, comp)
    for t in model.random_terms:
        if t not in active:
            zpy = model.times_zz(t, [Py])[0]
            slope = mp.fdot(Py, zpy) - trace(model.times_zz(t, P if model.reml else vi))
            check(slope <= 0, f'{name}: term {t} at the boundary')
    kr = inp['test'] == 'kenwardRoger'
    level = mp.mpf(repr(inp['level']))
    z = z_isf((1 - level) / 2)
    out = {'n': n, 'rank': p}

    def component(place):
        s2 = comp[place]
        se = mp.sqrt(W[place, place])
        return {'variance': s2, 'se': se, 'z': s2 / se, 'p': mp.ncdf(-s2 / se),
                'lower': mp.exp(mp.log(s2) - z * se / s2), 'upper': mp.exp(mp.log(s2) + z * se / s2)}

    total = mp.fsum(comp)
    out['random'] = []
    for t in model.random_terms:
        if t in active:
            entry = component(1 + active.index(t))
        else:
            entry = {'variance': mp.mpf(0), 'se': None, 'z': None, 'p': None, 'lower': None, 'upper': None}
        out['random'].append({'term': t, 'levels': len(model.levels[t]), **entry, 'share': entry['variance'] / total})
    entry = component(0)
    out['error'] = {**entry, 'share': comp[0] / total}
    out['total'] = total
    out['minusTwoLogL'] = value
    count = k if model.reml else p + k
    np_ = n - p if model.reml else n
    out['aicc'] = value + mp.mpf(2 * count * np_) / (np_ - count - 1) if np_ - count - 1 > 0 else None
    out['bic'] = value + count * mp.log(np_)

    # Best linear unbiased predictions, from uᵣ = σᵣ²ZᵣᵀPy, and the conditional fits.
    effects = {}
    for t in model.random_terms:
        sums = [mp.mpf(0)] * len(model.levels[t])
        for i in range(n):
            sums[model.of[t][i]] += Py[i]
        s2 = comp[1 + active.index(t)] if t in active else mp.mpf(0)
        effects[t] = [s2 * v for v in sums]
    marginal = [mp.fdot(row, beta) for row in model.X]
    fits = [marginal[i] + mp.fsum(effects[t][model.of[t][i]] for t in model.random_terms) for i in range(n)]
    residuals = [v - f for v, f in zip(model.y, fits)]
    # Var(e) = K(V − Q)Kᵀ with K = I − ΣZGZᵀV⁻¹ and Q = XΦXᵀ.
    V = model.V(active, comp)
    zgz = add(V, [[comp[0] if i == j else mp.mpf(0) for j in range(n)] for i in range(n)], -1)
    K = add([[mp.mpf(int(i == j)) for j in range(n)] for i in range(n)], mul(zgz, vi), -1)
    Q = mul(mul(model.X, phi), transpose(model.X))
    KVQ = mul(K, add(V, Q, -1))
    var_e = [mp.fdot(KVQ[i], K[i]) for i in range(n)]
    out['fits'], out['residuals'], out['marginal'] = fits, residuals, marginal
    out['standardized'] = [None if v <= mp.mpf(10) ** -12 * comp[0] else r / mp.sqrt(v) for r, v in zip(residuals, var_e)]
    mean = mp.fsum(model.y) / n
    sst = mp.fsum((v - mean) ** 2 for v in model.y)
    ratio = mp.fsum(r * r for r in residuals) / sst
    out['s'] = mp.sqrt(comp[0])
    out['rSquared'] = 1 - ratio
    out['rSquaredAdj'] = 1 - ratio * (n - 1) / (n - p)

    # Kenward and Roger's quantities.
    parts = [None] + active
    vix = mul(vi, model.X)
    xvi = transpose(vix)
    Pi = [scaled(mul(model.times_zz(t, xvi), vix), -1) for t in parts]
    left = [model.times_zz(t, xvi) for t in parts]
    viq = [mul(m, vi) for m in left]  # XᵀV⁻¹VᵢV⁻¹
    Qij = [[mul(model.times_zz(tj, viq[i]), vix) for tj in parts] for i in range(k)]
    inner = [[mp.mpf(0)] * p for _ in range(p)]
    for i in range(k):
        for j in range(k):
            inner = add(inner, add(Qij[i][j], mul(mul(Pi[i], phi), Pi[j]), -1), W[i, j])
    phi_a = add(phi, mul(mul(phi, inner), phi), 2) if kr else phi

    def step_df(variance_at, v):
        """Satterthwaite's 2v²/(gᵀWg), g by central differences of the variance at 40 digits."""
        g = []
        for i in range(k):
            h = comp[i] * mp.mpf(10) ** -10
            up, down = list(comp), list(comp)
            up[i] += h
            down[i] -= h
            g.append((variance_at(up) - variance_at(down)) / (2 * h))
        return 2 * v * v / mp.fsum(g[i] * W[i, j] * g[j] for i in range(k) for j in range(k))

    cache = {}

    def phi_at(at):
        key = tuple(at)
        if key not in cache:
            cache[key] = (model.pieces(active, at)[1], inverse(model.V(active, at))[0])
        return cache[key]

    def fixed_estimate(row):
        """A combination of the coefficients: its value, standard error and degrees of freedom."""
        quad = lambda m: mp.fsum(row[a] * mp.fdot(m[a], row) for a in range(p))
        df = step_df(lambda at: quad(phi_at(at)[0]), quad(phi))
        return mp.fdot(row, beta), mp.sqrt(quad(phi_a)), df

    def summary(value, se, df):
        half = t_isf((1 - level) / 2, df) * se
        t = value / se
        return {'se': se, 'df': df, 't': t, 'p': 2 * t_sf(abs(t), df), 'lower': value - half, 'upper': value + half}

    out['coefficients'] = []
    for j, column in enumerate(model.columns):
        entry = {'term': column[0], 'aliased': j not in model.keep}
        if j in model.keep:
            row = [mp.mpf(int(a == model.keep.index(j))) for a in range(p)]
            value_, se, df = fixed_estimate(row)
            entry.update({'coef': value_, **summary(value_, se, df)})
        out['coefficients'].append(entry)

    # The fixed terms' tests.
    out['tests'] = []
    for t in model.fixed_terms:
        own = [model.keep.index(j) for j in model.keep if model.columns[j][0] == t]
        l = len(own)
        if l == 0:
            out['tests'].append({'term': t, 'df': 0, 'denDf': None, 'f': None, 'p': None})
            continue
        b = [beta[a] for a in own]
        sub = lambda m: [[m[a][bb] for bb in own] for a in own]
        inv_a, _ = inverse(sub(phi_a))
        F = mp.fsum(b[i] * mp.fdot(inv_a[i], b) for i in range(l)) / l
        if kr:
            inv_phi, _ = inverse(sub(phi))
            theta = [[mp.mpf(0)] * p for _ in range(p)]
            for i, a in enumerate(own):
                for j, bb in enumerate(own):
                    theta[a][bb] = inv_phi[i][j]
            tp = [mul(mul(mul(theta, phi), m), phi) for m in Pi]
            A1 = mp.fsum(W[i, j] * trace(tp[i]) * trace(tp[j]) for i in range(k) for j in range(k))
            A2 = mp.fsum(W[i, j] * trace_product(tp[i], tp[j]) for i in range(k) for j in range(k))
            B = (A1 + 6 * A2) / (2 * l)
            g = ((l + 1) * A1 - (l + 4) * A2) / ((l + 2) * A2)
            c1 = g / (3 * l + 2 * (1 - g))
            c2 = (l - g) / (3 * l + 2 * (1 - g))
            c3 = (l + 2 - g) / (3 * l + 2 * (1 - g))
            e_star = 1 / (1 - A2 / l)
            # 1/V*, which is 0 where F's variance is infinite: on exactly 4 degrees of freedom.
            v_star = mp.mpf(l) / 2 * (1 - c2 * B) ** 2 * (1 - c3 * B) / (1 + c1 * B)
            rho = v_star * 2 * e_star ** 2  # 1/ρ
            m = 4 + (l + 2) * rho / (l - rho)
            scale = m / (e_star * (m - 2)) if m > 2 and l > A2 else mp.mpf(1)
        else:
            lam, vectors = mp.eigsy(mp.matrix(sub(phi)))
            E = mp.mpf(0)
            for r in range(l):
                direction = [vectors[i, r] for i in range(l)]

                def variance_at(at):
                    m = sub(phi_at(at)[0])
                    return mp.fsum(direction[i] * mp.fdot(m[i], direction) for i in range(l))

                nu = step_df(variance_at, lam[r])
                if nu > 2:
                    E += nu / (nu - 2)
            m = 2 * E / (E - l) if E > l else None
            if l == 1:
                m = nu
            scale = mp.mpf(1)
        out['tests'].append({'term': t, 'df': l, 'denDf': m, 'f': scale * F, 'p': None if m is None else f_sf(scale * F, l, m)})

    # The predictions' variances: Var of x₀ᵀβ̂ + z₀ᵀũ less x₀ᵀβ + z₀ᵀu, by universal kriging.
    def kriging(x0, at_levels, comp_at):
        """The variance of the prediction of x₀ᵀβ + Σ u at the levels (None: a level not seen)."""
        phi_, vi_ = phi_at(comp_at)
        cov = [mp.fsum(s for t, s in zip(active, comp_at[1:]) if at_levels.get(t) is not None and model.of[t][i] == at_levels[t]) for i in range(n)]
        own_ = mp.fsum(s for t, s in zip(active, comp_at[1:]) if t in at_levels)
        vic = [mp.fdot(row, cov) for row in vi_]
        d = [x0[a] - mp.fsum(model.X[i][a] * vic[i] for i in range(n)) for a in range(p)]
        return own_ - mp.fdot(cov, vic) + mp.fsum(d[a] * mp.fdot(phi_[a], d) for a in range(p))

    out['effects'] = []
    for t in model.random_terms:
        for g, u in enumerate(effects[t]):
            entry = {'term': t, 'level': g, 'effect': u}
            if t in active:
                var = lambda at: kriging([mp.mpf(0)] * p, {t: g}, at)
                v = var(comp)
                entry.update(summary(u, mp.sqrt(v), step_df(var, v)))
            out['effects'].append(entry)

    # The fitted means of the fixed terms with no covariate, and Tukey's comparisons.
    if inp.get('means') and p == len(model.columns):
        centers = [mp.fsum(col) / n for col in model.x]
        out['means'], out['comparisons'] = [], []
        for t in model.fixed_terms:
            if any(f < c for f in terms[t]):
                continue
            inside = sorted({g for f in terms[t] for g in model.span[f - c]})
            seen = {f: {tuple(factors[g]['codes'][i] for g in model.span[f]) for i in range(n)} for f in inside}
            rows, entries = [], []
            for combo in itertools.product(*[range(len(factors[g]['levels'])) for g in inside]):
                at = dict(zip(inside, combo))
                if any(tuple(at[g] for g in model.span[f]) not in seen[f] for f in inside):
                    continue
                row = []
                for j in model.keep:
                    _, parts_, covariates = model.columns[j]
                    v = mp.mpf(1)
                    for a in parts_:
                        v *= atom_value(a, lambda g: at[g]) if a[0] in at else 0
                    for f in covariates:
                        v *= centers[f]
                    row.append(v)
                value_, se, df = fixed_estimate(row)
                rows.append(row)
                s = summary(value_, se, df)
                entries.append({'levels': list(combo), 'mean': value_, 'se': se, 'df': df, 'lower': s['lower'], 'upper': s['upper']})
            out['means'].append({'term': t, 'means': entries})
            if len(inside) == 1 and tukey:
                size, pairs = len(rows), []
                for a in range(size):
                    for b in range(a + 1, size):
                        diff, se, df = fixed_estimate([x - w for x, w in zip(rows[b], rows[a])])
                        tv = diff / se
                        half = range_isf(1 - level, size, df) * se / mp.sqrt(2)
                        pairs.append({'i': a, 'j': b, 'diff': diff, 'se': se, 'df': df, 't': tv,
                                      'p': range_sf(abs(tv) * mp.sqrt(2), size, df), 'lower': diff - half, 'upper': diff + half})
                out['comparisons'].append({'term': t, 'pairs': pairs, 'grouping': grouping(
                    [e['mean'] for e in entries], [(q['i'], q['j'], q['p']) for q in pairs], 1 - level)})
        if not tukey:
            del out['comparisons']

    if inp.get('predict'):
        new = inp['predict']
        out['predictions'] = []
        for r in range(len(new['rows'])):
            level_of = lambda g: new['factors'][g][r]
            x0 = [model.column_value(model.columns[j], level_of, lambda f: mp.mpf(new['continuous'][f][r])) for j in model.keep]
            at = {}
            for t in model.random_terms:
                key = tuple(level_of(g) for g in model.inside[t])
                at[t] = model.levels[t].index(key) if key in model.levels[t] else None
            m = mp.fdot(x0, beta)
            fit = m + mp.fsum(effects[t][g] for t, g in at.items() if g is not None)
            var = lambda q: kriging(x0, at, q)
            v = var(comp)
            s = summary(fit, mp.sqrt(v), step_df(var, v))
            wide = lambda q: var(q) + q[0]
            w = wide(comp)
            half = t_isf((1 - level) / 2, step_df(wide, w)) * mp.sqrt(w)
            out['predictions'].append({'row': new['rows'][r], 'fit': fit, 'marginal': m, 'se': s['se'], 'df': s['df'], 'lower': s['lower'],
                                       'upper': s['upper'], 'piLower': fit - half, 'piUpper': fit + half,
                                       'newLevel': any(g is None for g in at.values())})
    out['information'] = {'observedIsExpected': bool(max(abs(info[i][j] - expected[i][j]) * comp[i] * comp[j] for i in range(k) for j in range(k)) < mp.mpf(10) ** -25)}
    return out


def plain(v):
    if isinstance(v, dict):
        return {key: plain(x) for key, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [plain(x) for x in v]
    if isinstance(v, mp.mpf):
        return number(v)
    return v


def case(name, y, factors, terms, continuous=(), method='reml', test='kenwardRoger', level=0.95, means=True, predict=None, tukey=True, digits=40):
    inp = {'y': [float(v) for v in y], 'continuous': [list(map(float, col)) for col in continuous], 'factors': factors, 'terms': [list(t) for t in terms],
           'method': method, 'test': test, 'level': level, 'means': means, 'comparisons': means and tukey}
    if predict is not None:
        inp['predict'] = predict
    with mp.workdps(digits):
        out = analyze(name, inp, tukey)
    CASES.append({'name': name, 'input': inp, 'expected': plain(out)})
    print(name, file=sys.stderr)
    return out


def factor(levels, codes, random=False, nested=()):
    return {'levels': [str(v) for v in levels], 'codes': list(codes), 'random': random, 'nested': list(nested)}


def anova_two_way(y, a, b, reps):
    """The mean squares of a balanced two-way layout: A, B, A·B and the error, in fractions."""
    from fractions import Fraction
    Y = [Fraction(repr(float(v))) for v in y]
    n = len(Y)
    grand = sum(Y) / n

    def ss(key):
        groups = {}
        for v, g in zip(Y, key):
            groups.setdefault(g, []).append(v)
        return sum(len(g) * (sum(g) / len(g) - grand) ** 2 for g in groups.values()), len(groups)

    sa, ka = ss(a)
    sb, kb = ss(b)
    sab, kab = ss(list(zip(a, b)))
    total = sum((v - grand) ** 2 for v in Y)
    out = [(sa, ka - 1), (sb, kb - 1), (sab - sa - sb, (ka - 1) * (kb - 1)), (total - sab, n - kab)]
    return [mp.mpf(s.numerator) / s.denominator / d for s, d in out]


# ---- The Learn article's adhesive: temperature fixed, five batches random ------------------------------
STRENGTH = [[(26.3, 26.7), (28.7, 29.4)], [(19.6, 20.2), (22.4, 22.4)], [(24.4, 24.6), (26.6, 25.7)],
            [(23.7, 23.2), (24.5, 25.1)], [(25.7, 25.9), (24.8, 24.6)]]
y, temp, batch = [], [], []
for b_, row_ in enumerate(STRENGTH):
    for t_, pair_ in enumerate(row_):
        for v_ in pair_:
            y.append(v_), temp.append(t_), batch.append(b_)
adhesive = [factor([150, 170], temp), factor([1, 2, 3, 4, 5], batch, True)]
out = case('adhesive', y, adhesive, [[0], [1], [0, 1]])
ms = anova_two_way(y, temp, batch, 2)
# The doubles' own values are analyzed, the fractions the decimals': the same to about 1e-15.
near(out['error']['variance'], ms[3], mp.mpf('1e-13'), 'adhesive error')
near(out['random'][1]['variance'], (ms[2] - ms[3]) / 2, mp.mpf('1e-13'), 'adhesive interaction')
near(out['random'][0]['variance'], (ms[1] - ms[2]) / 4, mp.mpf('1e-13'), 'adhesive batch')
near(out['tests'][0]['denDf'], 4, mp.mpf('1e-25'), "adhesive's denominator")
near(out['tests'][0]['f'], ms[0] / ms[2], mp.mpf('1e-13'), "adhesive's F")
check(out['information']['observedIsExpected'], 'balanced: the observed information is the expected one')
case('adhesive by Satterthwaite', y, adhesive, [[0], [1], [0, 1]], test='satterthwaite', level=0.9)
case('adhesive by ML', y, adhesive, [[0], [1], [0, 1]], method='ml')

# ---- Pinheiro and Bates's rails: six rails at random, three travel times each -----------------------------
RAIL = [55, 53, 54, 26, 37, 32, 78, 91, 85, 92, 100, 96, 49, 51, 50, 80, 85, 83]
rails = [factor([1, 2, 3, 4, 5, 6], [i // 3 for i in range(18)], True)]
out = case('rails', RAIL, rails, [[0]], predict={'continuous': [], 'factors': [[0, 0]], 'rows': [19, 20]})
near(mp.sqrt(out['random'][0]['variance']), mp.mpf('24.80547'), mp.mpf('5e-7'), 'rails between')
near(out['s'], mp.mpf('4.020779'), mp.mpf('5e-7'), 'rails within')
near(out['coefficients'][0]['se'], mp.mpf('10.17104'), mp.mpf('5e-7'), 'rails SE')
near(out['minusTwoLogL'] / -2, mp.mpf('-61.0885'), mp.mpf('5e-6'), 'rails log-likelihood')
out = case('rails by ML', RAIL, rails, [[0]], method='ml')
near(mp.sqrt(out['random'][0]['variance']), mp.mpf('22.62435'), mp.mpf('5e-7'), 'rails between by ML')
near(out['minusTwoLogL'] / -2, mp.mpf('-64.28002'), mp.mpf('5e-7'), 'rails log-likelihood by ML')

# ---- Their machines: three machines fixed, six workers at random, three scores each -----------------------
MACHINES = [[(52.0, 52.8, 53.1), (51.8, 52.8, 53.1), (60.0, 60.2, 58.4), (51.1, 52.3, 50.3), (50.9, 51.8, 51.4), (46.4, 44.8, 49.2)],
            [(62.1, 62.6, 64.0), (59.7, 60.0, 59.0), (68.6, 65.8, 69.7), (63.2, 62.8, 62.2), (64.8, 65.0, 65.4), (43.7, 44.2, 43.0)],
            [(67.5, 67.2, 66.9), (61.5, 61.7, 62.3), (70.8, 70.6, 71.0), (64.1, 66.2, 64.0), (72.1, 72.0, 71.1), (62.0, 61.4, 60.5)]]
y, machine, worker = [], [], []
for m_, row_ in enumerate(MACHINES):
    for w_, triple_ in enumerate(row_):
        for v_ in triple_:
            y.append(v_), machine.append(m_), worker.append(w_)
machines = [factor('ABC', machine), factor([1, 2, 3, 4, 5, 6], worker, True)]
out = case('machines', y, machines, [[0], [1], [0, 1]])
near(mp.sqrt(out['random'][0]['variance']), mp.mpf('4.78105'), mp.mpf('5e-6'), 'machines workers')
near(mp.sqrt(out['random'][1]['variance']), mp.mpf('3.72954'), mp.mpf('5e-6'), 'machines worker by machine')
near(out['s'], mp.mpf('0.96158'), mp.mpf('5e-6'), 'machines within')
near(out['tests'][0]['denDf'], 10, mp.mpf('1e-25'), "machines' denominator")
# Unbalanced: ten scores lost, so no exact F test is left and the methods part from each other.
lost = {1, 5, 9, 10, 17, 22, 30, 31, 41, 50}
keep = [i for i in range(54) if i not in lost]
part = lambda col: [col[i] for i in keep]
unbalanced = [factor('ABC', part(machine)), factor([1, 2, 3, 4, 5, 6], part(worker), True)]
case('machines unbalanced', part(y), unbalanced, [[0], [1], [0, 1]])
case('machines unbalanced by Satterthwaite', part(y), unbalanced, [[0], [1], [0, 1]], test='satterthwaite', tukey=False)
case('machines unbalanced by ML', part(y), unbalanced, [[0], [1], [0, 1]], method='ml', tukey=False)

# ---- Montgomery's looms and paper strength ---------------------------------------------------------------
# Design and Analysis of Experiments, 8th ed.: Example 3.11, four looms at random, MS 29.73 against
# 1.90, so the variance between looms is 6.96; and the split plot of section 14.4, three pulp
# preparations as whole plots and four cooking temperatures as split plots in three replicates, whose
# mean squares its analysis of variance prints (F for the preparations 7.08 on 2 and 4).
LOOMS = [98, 97, 99, 96, 91, 90, 93, 92, 96, 95, 97, 95, 95, 96, 99, 98]
out = case('looms', LOOMS, [factor([1, 2, 3, 4], [i // 4 for i in range(16)], True)], [[0]])
near(out['random'][0]['variance'], mp.mpf('6.96'), mp.mpf('0.005') / mp.mpf('6.96'), 'looms between')
near(out['error']['variance'], mp.mpf('1.90'), mp.mpf('0.005') / mp.mpf('1.9'), 'looms within')
PAPER = [[(30, 34, 29), (35, 41, 26), (37, 38, 33), (36, 42, 36)], [(28, 31, 31), (32, 36, 30), (40, 42, 32), (41, 40, 40)],
         [(31, 35, 32), (37, 40, 34), (41, 39, 39), (40, 44, 45)]]
y, rep, pulp, heat = [], [], [], []
for r_, row_ in enumerate(PAPER):
    for t_, triple_ in enumerate(row_):
        for a_, v_ in enumerate(triple_):
            y.append(v_), rep.append(r_), pulp.append(a_), heat.append(t_)
paper = [factor([1, 2, 3], pulp), factor([200, 225, 250, 275], heat), factor([1, 2, 3], rep, True)]
out = case('paper strength, a split plot', y, paper, [[0], [1], [0, 1], [2], [0, 2]], tukey=False)
# The mean squares: SS 77.55, 128.39, 36.28 (whole plot error), 434.08, 75.17 and 71.50 (split plot error).
F = [mp.mpf(128 + mp.mpf(7) / 18) / 2 / ((36 + mp.mpf(5) / 18) / 4), (434 + mp.mpf(1) / 12) / 3 / (mp.mpf('71.5') / 18), (75 + mp.mpf(1) / 6) / 6 / (mp.mpf('71.5') / 18)]
for test, f, df in zip(out['tests'], F, [4, 18, 18]):
    near(test['f'], f, mp.mpf('1e-25'), "the split plot's exact F")
    near(test['denDf'], df, mp.mpf('1e-25'), "the split plot's exact denominator")
near(out['tests'][0]['f'], mp.mpf('7.08'), mp.mpf('0.005') / 7, 'F of the preparations')

# statsmodels' MixedLM on the rails, its optimizer asked for a gradient of 1e-9 (its default stops
# 1.4e-4 of the variance short).
import warnings
import statsmodels.api as sm
with warnings.catch_warnings():
    warnings.simplefilter('ignore')
    theirs = sm.MixedLM(np.array(RAIL, float), np.ones((18, 1)), np.repeat(range(6), 3)).fit(reml=True, method='bfgs', gtol=1e-9)
near(mp.mpf(float(theirs.cov_re[0][0])), mp.mpf('24.80547') ** 2, mp.mpf('1e-6'), "statsmodels' variance between rails")
near(mp.mpf(float(theirs.scale)), mp.mpf('4.020779') ** 2, mp.mpf('1e-6'), "statsmodels' variance within")

# ---- StatLab's own seeded studies --------------------------------------------------------------------------
rng = random.Random(20261226)


def draw(rows, fixed, sizes, sigma, digits, lose=0):
    """A response rounded to `digits`: `fixed` a function of the row plus random effects of the
    given standard deviations for each key, and noise."""
    drawn = {}
    values = []
    for r in rows:
        v = fixed(r)
        for (key, sd) in sizes:
            v += drawn.setdefault((id(key), key(r)), rng.gauss(0, sd))
        values.append(round(v + rng.gauss(0, sigma), digits))
    kept = sorted(rng.sample(range(len(rows)), len(rows) - lose))
    return [rows[i] for i in kept], [values[i] for i in kept]


# A randomized block with a covariate: 3 pastes on 6 days, 2 boards each, the paste's age a covariate.
lot = lambda r: r[1]
cell = lambda r: (r[0], r[1])
rows = [(p_, d_, k_) for p_ in range(3) for d_ in range(6) for k_ in range(2)]
age = {(p_, d_, k_): round(rng.uniform(2, 30), 1) for p_, d_, k_ in rows}
rows, y = draw(rows, lambda r: 41 + [0, 1.6, -0.9][r[0]] - 0.08 * age[r], [(lot, 1.3), (cell, 0.8)], 0.5, 2, lose=5)
paste = [factor(['P1', 'P2', 'P3'], [r[0] for r in rows]), factor(['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'], [r[1] for r in rows], True)]
ages = [[age[r] for r in rows]]
new = {'continuous': [[10, 25, 40]], 'factors': [[0, 1, 2], [2, 5, 0]], 'rows': [32, 33, 34]}
case('paste and age', y, paste, [[0], [1], [2], [1, 2]], continuous=ages, predict=new)
case('paste and age, slopes by paste, Satterthwaite', y, paste, [[0], [1], [0, 1], [2], [1, 2]], continuous=ages, test='satterthwaite', predict=new, level=0.9, tukey=False)
case('paste and age by ML', y, paste, [[0], [1], [2]], continuous=ages, method='ml', tukey=False, predict=new)
# The same, the response a billion off and the age counted from a far epoch.
case('a billion off', [10 ** 9 + round(v * 4) / 4 for v in y], paste, [[0], [1], [2], [1, 2]], continuous=[[10 ** 8 + v for v in map(round, ages[0])]], tukey=False, digits=70)

# Lots at random within two suppliers (fixed), three wafers at random in each lot, two readings: a
# nested design, unbalanced, with the lots numbered again in each supplier.
rows = [(s_, l_, w_, k_) for s_ in range(2) for l_ in range(4) for w_ in range(3) for k_ in range(2)]
rows, y = draw(rows, lambda r: 100 + 3 * r[0], [(lambda r: r[:2], 2.0), (lambda r: r[:3], 1.0)], 0.6, 2, lose=9)
nested = [factor(['North', 'South'], [r[0] for r in rows]), factor([1, 2, 3, 4], [r[1] for r in rows], True, [0]),
          factor([1, 2, 3], [r[2] for r in rows], True, [1])]
case('lots within suppliers', y, nested, [[0], [1], [2]], predict={'continuous': [], 'factors': [[0, 1], [0, 3], [1, 2]], 'rows': [50, 51]})
case('lots within suppliers by Satterthwaite', y, nested, [[0], [1], [2]], test='satterthwaite', level=0.99)

# Heads within machines, both fixed, with days at random.
rows = [(m_, h_, d_) for m_ in range(2) for h_ in range(3) for d_ in range(5)]
rows, y = draw(rows, lambda r: 12 + r[0] + [0, 0.8, -0.5, 0.2, 0.1, 1.1][3 * r[0] + r[1]], [(lambda r: r[2], 0.7)], 0.4, 3, lose=3)
heads = [factor(['M1', 'M2'], [r[0] for r in rows]), factor(['a', 'b', 'c'], [r[1] for r in rows], False, [0]), factor([1, 2, 3, 4, 5], [r[2] for r in rows], True)]
case('heads within machines', y, heads, [[0], [1], [2]], tukey=False)

# Two crossed random factors and their interaction, no fixed factor; and a component at 0.
rows = [(a_, b_, k_) for a_ in range(5) for b_ in range(4) for k_ in range(2)]
rows, y = draw(rows, lambda r: 5, [(lambda r: r[0], 1.0), (lambda r: r[1], 0.6), (lambda r: r[:2], 0.5)], 0.3, 2, lose=6)
crossed = [factor(range(1, 6), [r[0] for r in rows], True), factor('ABCD', [r[1] for r in rows], True)]
case('two random factors', y, crossed, [[0], [1], [0, 1]])
DYESTUFF2 = [7.298, 3.846, 2.434, 9.566, 7.99, 5.22, 6.556, 0.608, 11.788, -0.892, 0.11, 10.386, 13.434, 5.51, 8.166,
             2.212, 4.852, 7.092, 9.288, 4.98, 0.282, 9.014, 4.458, 9.446, 7.198, 1.722, 4.782, 8.106, 0.758, 3.758]
out = case("Box and Tiao's simulated batches", DYESTUFF2, [factor('ABCDEF', [i // 5 for i in range(30)], True)], [[0]])
check(out['random'][0]['variance'] == 0, 'a component at 0')
rows = [(t_, b_, k_) for t_ in range(3) for b_ in range(4) for k_ in range(2)]
rows, y = draw(rows, lambda r: 8 + 0.5 * r[0], [(lambda r: r[1], 1.1)], 0.6, 2, lose=2)
blocks = [factor(['low', 'mid', 'high'], [r[0] for r in rows]), factor('ABCD', [r[1] for r in rows], True)]
for attempt in range(40):
    out = analyze('try', {'y': y, 'continuous': [], 'factors': blocks, 'terms': [[0], [1], [0, 1]], 'method': 'reml', 'test': 'kenwardRoger', 'level': 0.95})
    if out['random'][1]['variance'] == 0 and out['random'][0]['variance'] > 0:
        break
    rows, y = draw(rows, lambda r: 8 + 0.5 * r[0], [(lambda r: r[1], 1.1)], 0.6, 2)
    blocks = [factor(['low', 'mid', 'high'], [r[0] for r in rows]), factor('ABCD', [r[1] for r in rows], True)]
case('an interaction at 0', y, blocks, [[0], [1], [0, 1]])

# Three fixed factors' worth of terms, unbalanced, with a random block: tests of 2 and 4 degrees of freedom.
rows = [(a_, b_, g_) for a_ in range(3) for b_ in range(3) for g_ in range(4)]
rows, y = draw(rows, lambda r: 20 + r[0] + 0.6 * r[1] * (r[0] == 2), [(lambda r: r[2], 0.9), (lambda r: (r[2], r[0]), 0.6)], 0.5, 2, lose=5)
plots = [factor('ABC', [r[0] for r in rows]), factor('XYZ', [r[1] for r in rows]), factor([1, 2, 3, 4], [r[2] for r in rows], True)]
for test in ['kenwardRoger', 'satterthwaite']:
    case(f'split plot with runs lost, {test}', y, plots, [[0], [1], [0, 1], [2], [0, 2]], test=test, means=test == 'kenwardRoger', tukey=False)
# A combination of the fixed factors never run: a column aliased, no fitted means.
gone = [i for i, r in enumerate(rows) if not (r[0] == 2 and r[1] == 1)]
case('a cell never run', [y[i] for i in gone], [{**f, 'codes': [f['codes'][i] for i in gone]} for f in plots], [[0], [1], [0, 1], [2]], tukey=False)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
