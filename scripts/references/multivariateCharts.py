"""Reference values for the multivariate control charts of P8c, worked out by mpmath at 40 digits.

- T² (Hotelling): individual observations with the baseline's mean vector x̄ and covariance S (the
  first m points, every point by default), T² = (x − x̄)′S⁻¹(x − x̄); a point of the baseline
  against ((m − 1)²/m)·B(1 − α; p/2, (m − p − 1)/2), a later one against
  p(m + 1)(m − 1)/(m(m − p))·F(1 − α; p, m − p). Subgroups of n: the grand mean and the average of
  the subgroups' covariance matrices, T² = n(x̄ⱼ − x̄̄)′S̄⁻¹(x̄ⱼ − x̄̄), against
  p(m ∓ 1)(n − 1)/(mn − m − p + 1)·F(1 − α; p, mn − m − p + 1), − for the baseline (Phase I),
  + after it (Phase II) (Montgomery, Introduction to Statistical Quality Control, 6th ed., 11.3).
  With a given mean and covariance, χ²(1 − α; p); given and estimated from m observations, the
  Phase II limit for m. The center line is the median of the same distribution. α is 0.00135, the upper tail of a 3-sigma chart, as common quality software's help takes it.
- Generalized variance: each subgroup's |S|, against b₁|Σ| ± K√b₂|Σ| (LCL at least 0),
  b₁ = ∏(n − i)/(n − 1)ᵖ, b₂ = ∏(n − i)·[∏(n − j + 2) − ∏(n − j)]/(n − 1)²ᵖ; |Σ| the baseline's
  average |S| over b₁, or given (Montgomery 11.6).
- MEWMA (Lowry, Woodall, Champ and Rigdon, 1992): Zᵢ = λ(xᵢ − μ) + (1 − λ)Zᵢ₋₁ from Z₀ = 0, with
  the exact covariance Σ_Zᵢ = λ/(2 − λ)·[1 − (1 − λ)²ⁱ]·Σ (Σ/n for subgroups), T²ᵢ = Zᵢ′Σ_Zᵢ⁻¹Zᵢ
  against h; μ and Σ estimated as for T² or given. When h is not given, it is the h whose in-control
  average run length is the target (200 by default) by Runger and Prabhu's (1996) Markov chain on
  ‖Z‖² with the asymptotic covariance: ARL(u) = 1 + ∫₀ᴴ g(v | u) ARL(v) dv, g from the noncentral
  chi-square ‖Z‖²/λ² ~ χ²ₚ(((1 − λ)/λ)²u), H = hλ/(2 − λ), solved by Nyström's method in v = w²
  with 48 Gauss-Legendre nodes, held at the root to the ARL at 64 nodes within 1e-12.

Missing values: an individual observation with any variable missing is a missing point; subgroups
must be complete. The published cases are the Learn articles' (a housing's length and width, two
journals of a shaft, milk powder's moisture and density); then seeded cases of 2 to 5 variables,
subgroups, baselines, given parameters, and values a billion off and near 1e±100.

The output is src/analyses/references/multivariate-charts.json. Run from the repository root:

    python3 scripts/references/multivariateCharts.py > src/analyses/references/multivariate-charts.json
"""
import json, random
from mpmath import mp, mpf, matrix, lu_solve, det, betainc, gammainc, findroot, sqrt, log, exp, loggamma, fsum

mp.dps = 40
ALPHA = mpf('0.00135')


def num(x):
    return None if x is None else float(x)


def bisect(f, lo, hi, steps=200):
    """The root of an increasing f between lo and hi, by bisection to 40 digits."""
    flo = f(lo)
    for _ in range(steps):
        mid = (lo + hi) / 2
        if (f(mid) < 0) == (flo < 0):
            lo = mid
        else:
            hi = mid
        if hi - lo <= abs(hi) * mpf(10) ** -38:
            break
    return (lo + hi) / 2


def beta_quantile(P, a, b):
    """x with I_x(a, b) = P."""
    return bisect(lambda x: betainc(a, b, 0, x, regularized=True) - P, mpf(0), mpf(1))


def f_quantile(P, d1, d2):
    x = beta_quantile(P, mpf(d1) / 2, mpf(d2) / 2)
    return (mpf(d2) / d1) * x / (1 - x)


def chi2_quantile(P, k):
    f = lambda x: gammainc(mpf(k) / 2, 0, x / 2, regularized=True) - P
    hi = mpf(1)
    while f(hi) < 0:
        hi *= 2
    return bisect(f, mpf(0), hi)


def mean_vec(rows):
    p = len(rows[0])
    return [fsum(r[j] for r in rows) / len(rows) for j in range(p)]


def cov(rows):
    m = mean_vec(rows)
    p = len(m)
    return matrix([[fsum((r[a] - m[a]) * (r[b] - m[b]) for r in rows) / (len(rows) - 1) for b in range(p)] for a in range(p)])


def quad(d, S):
    v = matrix(d)
    return (v.T * lu_solve(S, v))[0]


def subgroups(i):
    rows = [None if any(x is None for x in r) else [mpf(x) for x in r] for r in zip(*i['variables'])]
    n = i.get('size', 1)
    if n == 1:
        return rows, 1
    return [rows[k:k + n] for k in range(0, len(rows), n)], n


def t_squared(i):
    groups, n = subgroups(i)
    p = len(i['variables'])
    alpha = mpf(i.get('alpha', ALPHA))
    points = len(groups)
    m = i.get('baseline') or points
    out = {'points': points, 'variables': p, 'size': n}
    if n == 1:
        base = [g for g in groups[:m] if g is not None]
    else:
        base = groups[:m]
    if i.get('mean') is not None:
        mu = [mpf(x) for x in i['mean']]
        S = matrix([[mpf(i['covariance'][a * p + b]) for b in range(p)] for a in range(p)])
        mm = i.get('estimatedFrom')
        if mm:
            if n == 1:
                lim = lambda phase1: p * mpf(mm + 1) * (mm - 1) / (mm * (mm - p)) * f_quantile(1 - alpha, p, mm - p)
                med = p * mpf(mm + 1) * (mm - 1) / (mm * (mm - p)) * f_quantile(mpf('0.5'), p, mm - p)
            else:
                d2 = mm * n - mm - p + 1
                lim = lambda phase1: p * mpf(mm + 1) * (n - 1) / d2 * f_quantile(1 - alpha, p, d2)
                med = p * mpf(mm + 1) * (n - 1) / d2 * f_quantile(mpf('0.5'), p, d2)
            limits = [lim(False)] * points
            center = med
        else:
            limits = [chi2_quantile(1 - alpha, p)] * points
            center = chi2_quantile(mpf('0.5'), p)
        out['given'] = True
        m_used = mm
    else:
        out['given'] = False
        if n == 1:
            mu, S = mean_vec(base), cov(base)
            mb = len(base)
            ph1 = ((mpf(mb) - 1) ** 2 / mb) * beta_quantile(1 - alpha, mpf(p) / 2, mpf(mb - p - 1) / 2)
            ph2 = p * mpf(mb + 1) * (mb - 1) / (mb * (mb - p)) * f_quantile(1 - alpha, p, mb - p)
            center = ((mpf(mb) - 1) ** 2 / mb) * beta_quantile(mpf('0.5'), mpf(p) / 2, mpf(mb - p - 1) / 2)
        else:
            means = [mean_vec(g) for g in base]
            mu = mean_vec(means)
            covs = [cov(g) for g in base]
            S = sum(covs[1:], covs[0]) / len(covs)
            mb = len(base)
            d2 = mb * n - mb - p + 1
            ph1 = p * mpf(mb - 1) * (n - 1) / d2 * f_quantile(1 - alpha, p, d2)
            ph2 = p * mpf(mb + 1) * (n - 1) / d2 * f_quantile(1 - alpha, p, d2)
            center = p * mpf(mb - 1) * (n - 1) / d2 * f_quantile(mpf('0.5'), p, d2)
        limits = [ph1 if k < m else ph2 for k in range(points)]
        m_used = mb
    values = []
    for g in groups:
        if g is None:
            values.append(None)
            continue
        x = g if n == 1 else mean_vec(g)
        values.append(n * quad([x[j] - mu[j] for j in range(p)], S))
    out.update({'baselineCount': m_used, 'mean': [num(x) for x in mu], 'covariance': [num(S[a, b]) for a in range(p) for b in range(p)],
                'center': num(center), 'limits': [num(x) for x in limits], 'values': [num(v) for v in values],
                'signals': [k for k, v in enumerate(values) if v is not None and v > limits[k]]})
    return out


def generalized_variance(i):
    groups, n = subgroups(i)
    p = len(i['variables'])
    K = mpf(i.get('k', 3))
    m = i.get('baseline') or len(groups)
    def prod(f):
        out = mpf(1)
        for j in range(1, p + 1):
            out *= f(j)
        return out
    b1 = prod(lambda j: n - j) / mpf(n - 1) ** p
    b2 = prod(lambda j: n - j) * (prod(lambda j: n - j + 2) - prod(lambda j: n - j)) / mpf(n - 1) ** (2 * p)
    dets = [det(cov(g)) for g in groups]
    if i.get('determinant') is not None:
        sigma, given = mpf(i['determinant']), True
    else:
        sigma, given = fsum(dets[:m]) / m / b1, False
    return {'points': len(groups), 'variables': p, 'size': n, 'b1': num(b1), 'b2': num(b2), 'sigma': num(sigma), 'given': given,
            'center': num(b1 * sigma), 'upper': num(sigma * (b1 + K * sqrt(b2))), 'lower': num(max(mpf(0), sigma * (b1 - K * sqrt(b2)))),
            'values': [num(d) for d in dets],
            'signals': [k for k, d in enumerate(dets) if d > sigma * (b1 + K * sqrt(b2)) or d < max(mpf(0), sigma * (b1 - K * sqrt(b2)))]}


def ncx2_pdf(x, k, ncp):
    """The noncentral chi-square density, its Poisson mixture summed outward from the largest term."""
    if x <= 0:
        return mpf(0)
    half = ncp / 2
    term = lambda j: exp(-half + (j * log(half) if half > 0 else 0) - loggamma(j + 1) + (k / 2 + j - 1) * log(x) - x / 2
                         - (k / 2 + j) * log(2) - loggamma(k / 2 + j)) if (half > 0 or j == 0) else mpf(0)
    if half == 0:
        return term(0)
    mode = int(half)
    total, j = mpf(0), mode
    while True:
        t = term(j)
        total += t
        if t < total * mpf(10) ** -45:
            break
        j += 1
    j = mode - 1
    while j >= 0:
        t = term(j)
        total += t
        if t < total * mpf(10) ** -45:
            break
        j -= 1
    return total


def mewma_arl(h, p, lam, nodes):
    """The in-control ARL from Z₀ = 0 by Nyström's method on ARL(u) = 1 + ∫₀ᴴ g(v|u)ARL(v)dv in v = w²."""
    H = h * lam / (2 - lam)
    W = sqrt(H)
    xs, ws = gl(nodes)
    w = [W * (x + 1) / 2 for x in xs]
    wt = [W / 2 * a for a in ws]
    c = ((1 - lam) / lam) ** 2
    kern = lambda v, u: ncx2_pdf(v / lam ** 2, p, c * u) / lam ** 2
    A = matrix(nodes, nodes)
    for a in range(nodes):
        for b in range(nodes):
            A[a, b] = (1 if a == b else 0) - wt[b] * 2 * w[b] * kern(w[b] ** 2, w[a] ** 2)
    arl = lu_solve(A, matrix([1] * nodes))
    return 1 + fsum(wt[b] * 2 * w[b] * kern(w[b] ** 2, mpf(0)) * arl[b] for b in range(nodes))


_GL = {}


def gl(n):
    if n not in _GL:
        xs, ws = [], []
        for k in range(1, n + 1):
            x = mp.cos(mp.pi * (k - mpf(1) / 4) / (n + mpf(1) / 2))
            for _ in range(100):
                p0, p1 = mpf(1), x
                for j in range(2, n + 1):
                    p0, p1 = p1, ((2 * j - 1) * x * p1 - (j - 1) * p0) / j
                dp = n * (x * p1 - p0) / (x * x - 1)
                dx = p1 / dp
                x -= dx
                if abs(dx) < mpf(10) ** -38:
                    break
            xs.append(x)
            ws.append(2 / ((1 - x * x) * dp * dp))
        _GL[n] = (xs, ws)
    return _GL[n]


def mewma_h(p, lam, target):
    """h with ARL(h) = target, solved with the ARL at 48 nodes; at the root the ARL at 64 nodes must
    agree to 1e-12, so the integral has settled."""
    arl = lambda h: mewma_arl(h, p, lam, 48)
    lo, hi = mpf(1), mpf('1.5')
    while arl(hi) < target:
        lo, hi = hi, hi * mpf('1.5')
    h = findroot(lambda h: log(arl(h)) - log(target), (lo, hi), solver='anderson', tol=mpf(10) ** -30)
    fine = mewma_arl(h, p, lam, 64)
    assert abs(fine - target) < target * mpf(10) ** -12, (p, lam, h, fine)
    return h


def mewma(i):
    groups, n = subgroups(i)
    p = len(i['variables'])
    lam = mpf(i.get('lambda', '0.1'))
    m = i.get('baseline') or len(groups)
    if i.get('mean') is not None:
        mu = [mpf(x) for x in i['mean']]
        S = matrix([[mpf(i['covariance'][a * p + b]) for b in range(p)] for a in range(p)])
        given = True
    else:
        given = False
        if n == 1:
            base = [g for g in groups[:m] if g is not None]
            mu, S = mean_vec(base), cov(base)
        else:
            base = groups[:m]
            mu = mean_vec([mean_vec(g) for g in base])
            covs = [cov(g) for g in base]
            S = sum(covs[1:], covs[0]) / len(covs)
    if i.get('h') is not None:
        h, h_given = mpf(i['h']), True
    else:
        h, h_given = mewma_h(p, lam, mpf(i.get('arl', 200))), False
    Z = [mpf(0)] * p
    values, k = [], 0
    for g in groups:
        if g is None:
            values.append(None)
            continue
        x = g if n == 1 else mean_vec(g)
        k += 1
        Z = [lam * (x[j] - mu[j]) + (1 - lam) * Z[j] for j in range(p)]
        factor = lam / (2 - lam) * (1 - (1 - lam) ** (2 * k)) / n
        values.append(quad(Z, S * factor))
    return {'points': len(groups), 'variables': p, 'size': n, 'given': given, 'mean': [num(x) for x in mu],
            'covariance': [num(S[a, b]) for a in range(p) for b in range(p)], 'h': num(h), 'hGiven': h_given,
            'center': num(chi2_quantile(mpf('0.5'), p)), 'values': [num(v) for v in values],
            'signals': [j for j, v in enumerate(values) if v is not None and v > h]}


def run(case):
    i = case['input']
    return {'t-squared': t_squared, 'generalized-variance': generalized_variance, 'mewma': mewma}[i['chart']](i)


HOUSING = [[119.957, 120.040, 120.044, 120.013, 119.902, 120.011, 120.080, 119.993, 120.055, 120.016],
           [59.992, 60.010, 60.013, 60.004, 59.938, 60.014, 59.961, 60.011, 60.054, 60.012]]
s1, s2, r = 0.0485, 0.0372, 0.862
HOUSING_COV = [s1 * s1, r * s1 * s2, r * s1 * s2, s2 * s2]
JOURNALS = [[9, 4, 3, -9, -4, -2, -16, -23, 3, -1], [9, 9, 1, -3, -7, -17, -6, -11, -30, 0]]
MILK = [[3.50, 3.43, 3.34, 3.56, 3.51, 3.50, 3.69, 3.59, 3.49, 3.59, 3.51, 3.63, 3.64, 3.61, 3.50],
        [0.609, 0.603, 0.581, 0.592, 0.609, 0.604, 0.611, 0.620, 0.600, 0.602, 0.590, 0.598, 0.594, 0.591, 0.578]]
MILK_COV = [0.01, 0.5 * 0.1 * 0.01, 0.5 * 0.1 * 0.01, 0.0001]

cases = [
    {'name': 'Housing length and width against the Phase I summary of 20 parts (the Learn article)',
     'input': {'chart': 't-squared', 'variables': HOUSING, 'mean': [120.0135, 60.0079], 'covariance': HOUSING_COV, 'estimatedFrom': 20}},
    {'name': 'Housing length and width, the same mean and covariance taken as known',
     'input': {'chart': 't-squared', 'variables': HOUSING, 'mean': [120.0135, 60.0079], 'covariance': HOUSING_COV}},
    {'name': 'Housing length and width, Phase I on the ten parts', 'input': {'chart': 't-squared', 'variables': HOUSING}},
    {'name': 'Two journals of a shaft, subgroups 6 and 15 of five (the Learn article)',
     'input': {'chart': 'generalized-variance', 'variables': JOURNALS, 'size': 5, 'determinant': 1521.0}},
    {'name': 'Two journals of a shaft, |Σ| estimated', 'input': {'chart': 'generalized-variance', 'variables': JOURNALS, 'size': 5}},
    {'name': 'Milk powder moisture and density, λ 0.1 and h 8.8 (the Learn article)',
     'input': {'chart': 'mewma', 'variables': MILK, 'mean': [3.50, 0.600], 'covariance': MILK_COV, 'lambda': 0.1, 'h': 8.8}},
    {'name': 'Milk powder, h for an in-control ARL of 200',
     'input': {'chart': 'mewma', 'variables': MILK, 'mean': [3.50, 0.600], 'covariance': MILK_COV, 'lambda': 0.1}},
    {'name': 'Milk powder, T² chart with the known parameters',
     'input': {'chart': 't-squared', 'variables': MILK, 'mean': [3.50, 0.600], 'covariance': MILK_COV}},
]

rng = random.Random(20261222)


def correlated(rows, p, n_shift=0, shift=0.0, scale=1.0, offset=0.0):
    out = [[] for _ in range(p)]
    for k in range(rows):
        common = rng.gauss(0, 1)
        for j in range(p):
            v = 0.7 * common + 0.7 * rng.gauss(0, 1) + (shift if k >= rows - n_shift and j == 0 else 0)
            out[j].append(round((v * scale + offset + 10 * j) * 1e6) / 1e6 if scale >= 1e-3 else v * scale + offset)
    return out


for p in (2, 3, 4, 5):
    v = correlated(30, p, 5, 2.5)
    cases.append({'name': f'T² of {p} variables, individuals, seeded', 'input': {'chart': 't-squared', 'variables': v}})
    cases.append({'name': f'T² of {p} variables, a baseline of 20', 'input': {'chart': 't-squared', 'variables': v, 'baseline': 20, 'alpha': 0.01}})
    g = correlated(60, p, 12, 1.5)
    cases.append({'name': f'T² of {p} variables, subgroups of 4', 'input': {'chart': 't-squared', 'variables': g, 'size': 4}})
    cases.append({'name': f'T² of {p} variables, subgroups of 4, a baseline of 10',
                  'input': {'chart': 't-squared', 'variables': g, 'size': 4, 'baseline': 10}})
    cases.append({'name': f'Generalized variance of {p} variables, subgroups of 6',
                  'input': {'chart': 'generalized-variance', 'variables': correlated(72, p, 18, 0.0), 'size': 6, 'k': 2.5}})
    cases.append({'name': f'MEWMA of {p} variables, estimated, h for ARL 200',
                  'input': {'chart': 'mewma', 'variables': correlated(30, p, 10, 1.0), 'lambda': 0.2}})
cases.append({'name': 'MEWMA of 3 variables in subgroups of 3, a baseline of 8, h given',
              'input': {'chart': 'mewma', 'variables': correlated(45, 3, 15, 1.0), 'size': 3, 'baseline': 8, 'lambda': 0.1, 'h': 11}})
cases.append({'name': 'MEWMA of 2 variables, λ 0.05 and ARL 370',
              'input': {'chart': 'mewma', 'variables': correlated(25, 2, 0, 0.0), 'lambda': 0.05, 'arl': 370}})
v = correlated(20, 2)
v[1][4] = None
v[0][9] = None
cases.append({'name': 'T² with missing values', 'input': {'chart': 't-squared', 'variables': v}})
cases.append({'name': 'MEWMA with missing values', 'input': {'chart': 'mewma', 'variables': v, 'h': 9}})
for scale, offset, label in [(1.0, 1e9, 'a billion off'), (1e100, 0.0, 'near 1e100'), (1e-100, 0.0, 'near 1e-100')]:
    w = correlated(24, 3, 4, 2.0, scale, offset)
    cases.append({'name': f'T² of 3 variables, {label}', 'input': {'chart': 't-squared', 'variables': w}})
    cases.append({'name': f'MEWMA of 3 variables, {label}', 'input': {'chart': 'mewma', 'variables': w, 'h': 10}})
    # |S| of three variables is the sixth power of their scale, so these stay near 1e±30.
    g = correlated(24, 3, 4, 2.0, scale ** 0.3 if scale != 1.0 else 1.0, offset)
    cases.append({'name': f'Generalized variance of 3 variables, {label.replace("100", "30")}',
                  'input': {'chart': 'generalized-variance', 'variables': g, 'size': 6}})

for case in cases:
    case['expected'] = run(case)

print(json.dumps({'cases': cases}, indent=1, ensure_ascii=False))
