"""Reference values for the capability analyses of P8d, worked out by mpmath at 40 digits.

- Nonnormal: the maximum likelihood fit of a lognormal (μ and σ of ln x, σ by n), Weibull (shape β
  and scale η, the root of Σxᵝ ln x/Σxᵝ − 1/β − mean ln x), gamma (shape k from
  ln k − ψ(k) = ln x̄ − mean ln x, scale x̄/k), exponential (θ = x̄), smallest extreme value
  (b from b = Σx e^(x/b)/Σe^(x/b) − x̄, a = b ln(mean e^(x/b))) or largest extreme value (the
  same on −x); the percentiles at Φ(−3), ½ and Φ(3), the percentile method's Pp, PPL, PPU and Ppk,
  the fraction expected beyond each limit, the Z method's PPL = Φ⁻¹(1 − p_L)/3, PPU likewise and
  Z.bench = Φ⁻¹(1 − p_L − p_U), and the Anderson-Darling statistic of the fit (for the lognormal
  the normality test's on ln x, with its p-value).
- Nonparametric: the percentiles of the data at ranks (n + 1)p, interpolated and kept within the
  first and last value; the same indices; the share observed beyond each limit with its one-sided
  Clopper-Pearson upper bound; and the normal fit's indices for comparison.
- Box-Cox: λ̂ maximizing ℓ(λ) = −(n/2) ln σ̂²(λ) + (λ − 1) Σ ln x, σ̂² the variance (by n) of
  (x^λ − 1)/λ, worked as −(n/2) ln V(λ), V the variance of (e^(λw) − 1)/λ with w the centered logs; the interval where ℓ ≥ ℓ(λ̂) − χ²₁(0.95)/2 within [−5, 5]; λ̂ rounded to the nearest
  0.5 or a given λ; y = x^λ (ln x at 0), its mean, standard deviation and normality test, and the
  limits carried through with the normal indices on y.
- Between/within: σ within subgroups (the pooled standard deviation, by c4 when unbiased, Rbar or
  Sbar), σ of the subgroup means from their average moving range over d₂(2) = 2/√π,
  σ_B² = max(0, σ_x̄² − σ_W²·mean(1/nᵢ)), σ_B/W = √(σ_B² + σ_W²) and the overall standard
  deviation; the indices and expected fractions of each.
- Batch: the one-way random-effects ANOVA of batches, σ_W² = MSW and σ_B² = max(0, (MSB − MSW)/n₀),
  n₀ = (N − Σnᵢ²/N)/(k − 1); Ppk and the expected fraction within batches and in total, and each
  batch's Ppk on σ_W.
- Binomial: p̄ = Σd/Σn with Clopper and Pearson's interval, parts per million and the process
  Z = Φ⁻¹(1 − p̄); the P chart's limits and the cumulative percent defective.
- Poisson: DPU = Σc/Σn with the chi-square interval, the first-pass yield e^(−DPU), DPMO for the
  opportunities per unit; the U chart's limits and the cumulative DPU.

The published cases are the Learn articles' (the pump housing's flatness, the leakage current,
the valve bores, the coil coating, the tablet assays, the closures and the solder joints); then
every option and edge, and values a billion off and near 1e±100.

The output is src/analyses/references/capability-more.json. Run from the repository root:

    python3 scripts/references/capabilityMore.py > src/analyses/references/capability-more.json
"""
import json, random
from mpmath import (mp, mpf, workdps, loggamma, log1p, log, exp, sqrt, ncdf, fsum, findroot, betainc, gammainc, digamma,
                    erfinv, expm1, inf, ceil, floor, hyp1f1)

mp.dps = 40
TAIL = ncdf(-3)


def num(x):
    if x is None:
        return None
    x = float(x)
    return None if x != x else x


def m(v):
    return mpf(repr(v)) if isinstance(v, float) else mpf(v)


def ninv(p):
    return sqrt(2) * erfinv(2 * p - 1)


def mean(xs):
    return fsum(xs) / len(xs)


def sd(xs):
    mu = mean(xs)
    return sqrt(fsum((x - mu) ** 2 for x in xs) / (len(xs) - 1))


def bisect(f, lo, hi):
    """A root of f between lo and hi, where f changes sign, to 40 digits."""
    flo = f(lo)
    for _ in range(400):
        mid = (lo + hi) / 2
        fm = f(mid)
        if fm == 0:
            return mid
        if (fm < 0) == (flo < 0):
            lo, flo = mid, fm
        else:
            hi = mid
        if hi - lo <= abs(mid) * mpf(10) ** -38:
            break
    return (lo + hi) / 2


def ad_p(a2, n):
    """The normality test's p-value from A² (D'Agostino and Stephens's adjustment)."""
    a = a2 * (1 + mpf('0.75') / n + mpf('2.25') / n ** 2)
    if a < mpf('0.2'):
        p = 1 - exp(mpf('-13.436') + mpf('101.14') * a - mpf('223.73') * a ** 2)
    elif a < mpf('0.34'):
        p = 1 - exp(mpf('-8.318') + mpf('42.796') * a - mpf('59.938') * a ** 2)
    elif a < mpf('0.6'):
        p = exp(mpf('0.9177') - mpf('4.279') * a - mpf('1.38') * a ** 2)
    elif a < 10:
        p = exp(mpf('1.2937') - mpf('5.709') * a + mpf('0.0186') * a ** 2)
    else:
        p = mpf(0)
    return max(mpf(0), min(mpf(1), p))


def ad_stat(xs, cdf):
    s = sorted(xs)
    n = len(s)
    return -n - fsum((2 * i + 1) * (log(cdf(s[i])) + log(1 - cdf(s[n - 1 - i]))) for i in range(n)) / n


def normality(xs):
    mu, s = mean(xs), sd(xs)
    a2 = ad_stat(xs, lambda v: ncdf((v - mu) / s))
    return a2, ad_p(a2, len(xs))


# ---- Nonnormal fits: (cdf, quantile, parameters) ----

def fit(xs, dist):
    n = len(xs)
    if dist == 'lognormal':
        ls = [log(x) for x in xs]
        mu = mean(ls)
        s = sqrt(fsum((v - mu) ** 2 for v in ls) / n)
        return (lambda x: ncdf((log(x) - mu) / s) if x > 0 else mpf(0),
                lambda p: exp(mu + s * ninv(p)), {'location': mu, 'scale': s})
    if dist == 'exponential':
        th = mean(xs)
        return (lambda x: -expm1(-x / th) if x > 0 else mpf(0),
                lambda p: -th * log(1 - p), {'scale': th})
    if dist == 'weibull':
        ls = [log(x) for x in xs]
        ml = mean(ls)
        top = max(ls)

        def g(b):
            w = [exp(b * (v - top)) for v in ls]
            return fsum(wi * v for wi, v in zip(w, ls)) / fsum(w) - 1 / b - ml
        lo, hi = mpf('0.01'), mpf(1)
        while g(hi) < 0:
            hi *= 2
        b = bisect(g, lo, hi)
        eta = exp(top + log(mean([exp(b * (v - top)) for v in ls])) / b)
        return (lambda x: -expm1(-(x / eta) ** b) if x > 0 else mpf(0),
                lambda p: eta * (-log(1 - p)) ** (1 / b), {'shape': b, 'scale': eta})
    if dist == 'gamma':
        xbar = mean(xs)
        c = log(xbar) - mean([log(x) for x in xs])
        lo, hi = mpf('1e-6'), mpf(1)
        while log(hi) - digamma(hi) > c:
            hi *= 2
        k = bisect(lambda k: log(k) - digamma(k) - c, lo, hi)
        th = xbar / k
        if k > 1000:
            # mpmath's gammainc stops on its series' term limit at shapes past about 10⁷, so the
            # lower tail is xᵏe⁻ˣ/Γ(k + 1)·₁F₁(1; k + 1; x) with a series as long as it needs.
            cdf = lambda x: (exp(k * log(x / th) - x / th - loggamma(k + 1)) * hyp1f1(1, k + 1, x / th, maxterms=10**8)
                             if x > 0 else mpf(0))
            # Quantiles by the secant method from the normal start, a few evaluations each.
            return cdf, lambda p: findroot(lambda x: cdf(x) - p, th * (k + sqrt(k) * ninv(p))), {'shape': k, 'scale': th}
        cdf = lambda x: gammainc(k, 0, x / th, regularized=True) if x > 0 else mpf(0)

        def q(p):
            lo, hi = mpf(0), th * k
            while cdf(hi) < p:
                hi *= 2
            return bisect(lambda x: cdf(x) - p, lo, hi)
        return cdf, q, {'shape': k, 'scale': th}
    if dist in ('smallest-extreme', 'largest-extreme'):
        sign = 1 if dist == 'smallest-extreme' else -1
        ys = [sign * x for x in xs]
        ybar, top = mean(ys), max(ys)

        def h(b):
            w = [exp((y - top) / b) for y in ys]
            return fsum(wi * y for wi, y in zip(w, ys)) / fsum(w) - ybar - b
        s0 = sd(ys)
        lo, hi = s0 / 1000, s0
        while h(hi) > 0:
            hi *= 2
        while h(lo) < 0:
            lo /= 2
        b = bisect(h, lo, hi)
        a = top + b * log(mean([exp((y - top) / b) for y in ys]))
        if sign == 1:
            return (lambda x: -expm1(-exp((x - a) / b)), lambda p: a + b * log(-log(1 - p)),
                    {'location': a, 'scale': b})
        # largest: x = −y; F(x) = P(Y ≥ −x) = exp(−exp((−x − a)/b))
        return (lambda x: exp(-exp((-x - a) / b)), lambda p: -(a + b * log(-log(p))),
                {'location': -a, 'scale': b})
    raise ValueError(dist)


def indices(lo, med, hi, lsl, usl):
    out = {'pp': None, 'ppl': None, 'ppu': None, 'ppk': None}
    if lsl is not None:
        out['ppl'] = (med - lsl) / (med - lo)
    if usl is not None:
        out['ppu'] = (usl - med) / (hi - med)
    if lsl is not None and usl is not None:
        out['pp'] = (usl - lsl) / (hi - lo)
    ks = [v for v in (out['ppl'], out['ppu']) if v is not None]
    out['ppk'] = min(ks) if ks else None
    return out


def zside(p):
    return ninv(1 - p) / 3


def nonnormal(inp):
    xs = [m(v) for v in inp['values'] if v is not None]
    lsl = None if inp['lsl'] is None else m(inp['lsl'])
    usl = None if inp['usl'] is None else m(inp['usl'])
    cdf, q, params = fit(xs, inp['distribution'])
    lo, med, hi = q(TAIL), q(mpf(1) / 2), q(1 - TAIL)
    out = {'n': len(xs), 'mean': mean(xs), 'sd': sd(xs), 'parameters': params, 'percentiles': [lo, med, hi]}
    out.update(indices(lo, med, hi, lsl, usl))
    below = cdf(lsl) if lsl is not None else None
    above = 1 - cdf(usl) if usl is not None else None
    out['below'], out['above'] = below, above
    out['zl'] = zside(below) if below is not None else None
    out['zu'] = zside(above) if above is not None else None
    ks = [v for v in (out['zl'], out['zu']) if v is not None]
    out['zk'] = min(ks) if ks else None
    tot = fsum(v for v in (below, above) if v is not None)
    out['zbench'] = ninv(1 - tot) if ks else None
    out['observedBelow'] = sum(1 for x in xs if lsl is not None and x < lsl)
    out['observedAbove'] = sum(1 for x in xs if usl is not None and x > usl)
    if inp['distribution'] == 'lognormal':
        out['ad'], out['adP'] = normality([log(x) for x in xs])
    else:
        out['ad'], out['adP'] = ad_stat(xs, cdf), None
    return out


def percentile(s, p):
    n = len(s)
    r = (n + 1) * p
    if r <= 1:
        return s[0]
    if r >= n:
        return s[-1]
    i = int(floor(r))
    return s[i - 1] + (r - i) * (s[i] - s[i - 1])


def ibeta(a, b, x):
    """I_x(a, b) by its continued fraction (Lentz's method), on the side of the mean where it
    converges in about √max(a, b) steps; mpmath's own takes minutes once a and b pass 10⁴."""
    a, b, x = mpf(a), mpf(b), mpf(x)
    if x <= 0:
        return mpf(0)
    if x >= 1:
        return mpf(1)
    if x > (a + 1) / (a + b + 2):
        return 1 - ibeta(b, a, 1 - x)
    with workdps(mp.dps + 15):
        front = exp(a * log(x) + b * log1p(-x) - log(a) - (loggamma(a) + loggamma(b) - loggamma(a + b)))
        tiny = mpf(10) ** -200
        c, d = mpf(1), 1 - (a + b) * x / (a + 1)
        d = 1 / (d if abs(d) > tiny else tiny)
        h = d
        for m in range(1, 1_000_000):
            for numerator in (m * (b - m) * x / ((a - 1 + 2 * m) * (a + 2 * m)),
                              -(a + m) * (a + b + m) * x / ((a + 2 * m) * (a + 1 + 2 * m))):
                d = 1 + numerator * d
                d = 1 / (d if abs(d) > tiny else tiny)
                c = 1 + numerator / c
                c = c if abs(c) > tiny else tiny
                h *= d * c
            if abs(d * c - 1) < mpf(10) ** -(mp.dps + 10):
                return +(front * h)
    raise AssertionError('betainc')


def gamma_p(a, x):
    """The regularized lower incomplete gamma P(a, x): its series below a + 1, else 1 less the
    continued fraction of Q (Lentz's method), each in about √a steps; mpmath's own fails past
    shapes of 10⁶."""
    a, x = mpf(a), mpf(x)
    if x <= 0:
        return mpf(0)
    with workdps(mp.dps + 15):
        front = exp(a * log(x) - x - loggamma(a))
        eps = mpf(10) ** -(mp.dps + 10)
        if x < a + 1:
            term = total = 1 / a
            n = 0
            while abs(term) > eps * abs(total):
                n += 1
                term *= x / (a + n)
                total += term
            return +(front * total)
        tiny = mpf(10) ** -200
        b = x + 1 - a
        c, d = 1 / tiny, 1 / b
        h = d
        for i in range(1, 10_000_000):
            an = -i * (i - a)
            b += 2
            d = an * d + b
            d = 1 / (d if abs(d) > tiny else tiny)
            c = b + an / c
            c = c if abs(c) > tiny else tiny
            h *= d * c
            if abs(d * c - 1) < eps:
                return +(1 - front * h)
    raise AssertionError('gamma_p')


def cp_upper(k, n, conf):
    """The one-sided Clopper-Pearson upper bound on a share of k in n."""
    if k >= n:
        return mpf(1)
    return bisect(lambda p: ibeta(k + 1, n - k, p) - conf, mpf(0), mpf(1))


def nonparametric(inp):
    xs = [m(v) for v in inp['values'] if v is not None]
    s = sorted(xs)
    lsl = None if inp['lsl'] is None else m(inp['lsl'])
    usl = None if inp['usl'] is None else m(inp['usl'])
    conf = m(inp['confidence'])
    lo, med, hi = percentile(s, TAIL), percentile(s, mpf(1) / 2), percentile(s, 1 - TAIL)
    out = {'n': len(xs), 'percentiles': [lo, med, hi]}
    out.update(indices(lo, med, hi, lsl, usl))
    below = sum(1 for x in xs if lsl is not None and x < lsl)
    above = sum(1 for x in xs if usl is not None and x > usl)
    out['observedBelow'], out['observedAbove'] = below, above
    out['bound'] = cp_upper(below + above, len(xs), conf)
    mu, sdv = mean(xs), sd(xs)
    out['mean'], out['sd'] = mu, sdv
    nl = (mu - lsl) / (3 * sdv) if lsl is not None else None
    nu = (usl - mu) / (3 * sdv) if usl is not None else None
    out['normal'] = {'pp': (usl - lsl) / (6 * sdv) if lsl is not None and usl is not None else None,
                     'ppl': nl, 'ppu': nu, 'ppk': min(v for v in (nl, nu) if v is not None) if (nl is not None or nu is not None) else None}
    return out


CHI = mpf('3.841458820694124032449600172884199') / 2  # χ²₁(0.95)/2


def boxcox(inp):
    xs = [m(v) for v in inp['values'] if v is not None]
    n = len(xs)
    ls = [log(x) for x in xs]
    # ℓ(λ) = −(n/2) ln σ̂²(λ) + (λ − 1) Σ ln x equals −(n/2) ln V(λ) less a constant, V(λ) the
    # variance (by n) of (e^(λw) − 1)/λ, w = ln x less its mean (z = g^λ·(that) + const, g the
    # geometric mean); worked this way it keeps its digits for values near 1e±100.
    lm = mean(ls)
    w = [v - lm for v in ls]

    def z(lam):
        if lam == 0:
            return w
        return [expm1(lam * v) / lam for v in w]

    def ll(lam):
        zs = z(lam)
        mu = mean(zs)
        var = fsum((v - mu) ** 2 for v in zs) / n
        return -mpf(n) / 2 * log(var)
    # A scan of [−5, 5] by 0.01, then the golden section about the best.
    grid = [mpf(i) / 100 for i in range(-500, 501)]
    vals = [ll(g) for g in grid]
    i = max(range(len(grid)), key=lambda j: vals[j])
    a, b = grid[max(i - 1, 0)], grid[min(i + 1, len(grid) - 1)]
    gr = (sqrt(5) - 1) / 2
    c, d = b - gr * (b - a), a + gr * (b - a)
    for _ in range(200):
        if ll(c) > ll(d):
            b = d
        else:
            a = c
        c, d = b - gr * (b - a), a + gr * (b - a)
    lam = (a + b) / 2
    top = ll(lam)
    f = lambda t: ll(t) - (top - CHI)
    lo = bisect(f, mpf(-5), lam) if f(mpf(-5)) < 0 else None
    hi = bisect(f, lam, mpf(5)) if f(mpf(5)) < 0 else None
    choice = inp['lambdaChoice']
    used = lam if choice == 'optimal' else (m(inp['lambda']) if choice == 'given' else round(float(lam) * 2) / mpf(2))
    used = mpf(used)

    def t(x):
        return log(x) if used == 0 else x ** used
    ys = [t(x) for x in xs]
    mu, s = mean(ys), sd(ys)
    a2, p = normality(ys)
    out = {'n': n, 'lambda': lam, 'lower': lo, 'upper': hi, 'used': used, 'mean': mu, 'sd': s, 'ad': a2, 'adP': p,
           'curve': [ll(mpf(k) / 10) - top for k in range(-20, 31)]}
    lsl = None if inp['lsl'] is None else m(inp['lsl'])
    usl = None if inp['usl'] is None else m(inp['usl'])
    sign = -1 if used < 0 else 1
    tl = t(lsl) if lsl is not None else None
    tu = t(usl) if usl is not None else None
    out['tl'], out['tu'] = tl, tu
    ppl = sign * (mu - tl) / (3 * s) if tl is not None else None
    ppu = sign * (tu - mu) / (3 * s) if tu is not None else None
    out['ppl'], out['ppu'] = ppl, ppu
    out['pp'] = abs(tu - tl) / (6 * s) if tl is not None and tu is not None else None
    ks = [v for v in (ppl, ppu) if v is not None]
    out['ppk'] = min(ks) if ks else None
    out['below'] = ncdf(-3 * ppl) if ppl is not None else None
    out['above'] = ncdf(-3 * ppu) if ppu is not None else None
    return out


def c4(n):
    from mpmath import gamma
    n = mpf(n)
    return sqrt(2 / (n - 1)) * gamma(n / 2) / gamma((n - 1) / 2)


# d2 and d3 by adaptive quadrature, from scripts/references/controlCharts.py.
CONSTANTS = json.load(open('src/analyses/references/control-charts.json'))['constants']


def d2(n):
    return mpf(CONSTANTS[str(n)]['d2'])


def d3(n):
    return mpf(CONSTANTS[str(n)]['d3'])


def sides(mu, s, lsl, usl):
    lo = (mu - lsl) / (3 * s) if lsl is not None else None
    hi = (usl - mu) / (3 * s) if usl is not None else None
    ks = [v for v in (lo, hi) if v is not None]
    return {'spread': (usl - lsl) / (6 * s) if lsl is not None and usl is not None else None, 'lower': lo, 'upper': hi,
            'k': min(ks) if ks else None, 'below': ncdf(-3 * lo) if lo is not None else None,
            'above': ncdf(-3 * hi) if hi is not None else None}


D2_2 = 2 / sqrt(mp.pi)


def within(groups, method, unbiased):
    use = [g for g in groups if len(g) >= 2]
    if method == 'pooled':
        dof = sum(len(g) - 1 for g in use)
        ss = fsum(fsum((x - mean(g)) ** 2 for x in g) for g in use)
        s = sqrt(ss / dof)
        return s / c4(dof + 1) if unbiased else s
    if method == 'rbar':
        ts, ws = [], []
        for g in use:
            a, b = D2[len(g)], D3[len(g)]
            f = a * a / (b * b)
            ts.append(f * (max(g) - min(g)) / a)
            ws.append(f)
        return fsum(ts) / fsum(ws)
    ts, ws = [], []
    for g in use:
        c = c4(len(g))
        h = c * c / (1 - c * c)
        ts.append(h * sd(g) / c)
        ws.append(h)
    return fsum(ts) / fsum(ws)


D2, D3 = {}, {}


def between_within(inp):
    groups = [[m(v) for v in g if v is not None] for g in inp['subgroups']]
    kept = [i for i, g in enumerate(groups) if g]
    groups = [g for g in groups if g]
    for g in groups:
        if inp['method'] == 'rbar' and len(g) >= 2 and len(g) not in D2:
            D2[len(g)], D3[len(g)] = d2(len(g)), d3(len(g))
    lsl = None if inp['lsl'] is None else m(inp['lsl'])
    usl = None if inp['usl'] is None else m(inp['usl'])
    sw = within(groups, inp['method'], inp['unbiased'])
    means = [mean(g) for g in groups]
    # An empty subgroup breaks the moving ranges, as on the I-MR-R/S chart.
    mrs = [abs(means[i] - means[i - 1]) for i in range(1, len(means)) if kept[i] == kept[i - 1] + 1]
    sx = mean(mrs) / D2_2
    inv = mean([mpf(1) / len(g) for g in groups])
    sb2 = sx ** 2 - sw ** 2 * inv
    sb = sqrt(sb2) if sb2 > 0 else mpf(0)
    sbw = sqrt(sb ** 2 + sw ** 2)
    allv = [x for g in groups for x in g]
    mu, so = mean(allv), sd(allv)
    return {'mean': mu, 'within': sw, 'means': sx, 'between': sb, 'bw': sbw, 'overall': so,
            'w': sides(mu, sw, lsl, usl), 'b': sides(mu, sbw, lsl, usl), 'o': sides(mu, so, lsl, usl),
            'observedBelow': sum(1 for x in allv if lsl is not None and x < lsl),
            'observedAbove': sum(1 for x in allv if usl is not None and x > usl)}


def batch(inp):
    groups = [[m(v) for v in g if v is not None] for g in inp['batches']]
    groups = [g for g in groups if g]
    lsl = None if inp['lsl'] is None else m(inp['lsl'])
    usl = None if inp['usl'] is None else m(inp['usl'])
    allv = [x for g in groups for x in g]
    N, k = len(allv), len(groups)
    gm = mean(allv)
    ssb = fsum(len(g) * (mean(g) - gm) ** 2 for g in groups)
    ssw = fsum(fsum((x - mean(g)) ** 2 for x in g) for g in groups)
    msb, msw = ssb / (k - 1), ssw / (N - k)
    n0 = (N - fsum(mpf(len(g)) ** 2 for g in groups) / N) / (k - 1)
    sb2 = (msb - msw) / n0
    sb = sqrt(sb2) if sb2 > 0 else mpf(0)
    sw = sqrt(msw)
    st = sqrt(sb ** 2 + sw ** 2)
    f = msb / msw
    p = ibeta(mpf(N - k) / 2, mpf(k - 1) / 2, (N - k) / ((N - k) + (k - 1) * f))
    each = []
    for g in groups:
        s = sides(mean(g), sw, lsl, usl)
        each.append({'mean': mean(g), 'sd': sd(g) if len(g) > 1 else None, 'n': len(g), 'k': s['k'],
                     'out': fsum(v for v in (s['below'], s['above']) if v is not None)})
    return {'mean': gm, 'ssb': ssb, 'ssw': ssw, 'msb': msb, 'msw': msw, 'f': f, 'p': p, 'n0': n0,
            'within': sw, 'between': sb, 'total': st, 'w': sides(gm, sw, lsl, usl), 't': sides(gm, st, lsl, usl),
            'batches': each}


def binomial(inp):
    d = [m(v) for v in inp['defectives']]
    n = [m(v) for v in inp['sizes']]
    D, N = fsum(d), fsum(n)
    pbar = D / N
    a = (1 - m(inp['confidence'])) / 2
    lo = mpf(0) if D == 0 else bisect(lambda p: ibeta(D, N - D + 1, p) - a, mpf(0), pbar)
    hi = mpf(1) if D == N else bisect(lambda p: ibeta(D + 1, N - D, p) - (1 - a), pbar, mpf(1))
    z = lambda p: ninv(1 - p) if 0 < p < 1 else None
    limits = [(max(mpf(0), pbar - 3 * sqrt(pbar * (1 - pbar) / ni)), min(mpf(1), pbar + 3 * sqrt(pbar * (1 - pbar) / ni))) for ni in n]
    cum, cd, cn = [], mpf(0), mpf(0)
    for di, ni in zip(d, n):
        cd += di
        cn += ni
        cum.append(cd / cn)
    return {'p': pbar, 'lower': lo, 'upper': hi, 'z': z(pbar), 'zLower': z(hi), 'zUpper': z(lo),
            'limits': limits, 'cumulative': cum, 'points': [di / ni for di, ni in zip(d, n)]}


def poisson(inp):
    c = [m(v) for v in inp['defects']]
    n = [m(v) for v in inp['units']]
    C, N = fsum(c), fsum(n)
    u = C / N
    a = (1 - m(inp['confidence'])) / 2
    lo = mpf(0) if C == 0 else bisect(lambda t: gamma_p(C, t) - a, mpf(0), C) / N
    hi = bisect(lambda t: gamma_p(C + 1, t) - (1 - a), C, C * 4 + 50) / N
    opp = inp['opportunities']
    limits = [(max(mpf(0), u - 3 * sqrt(u / ni)), u + 3 * sqrt(u / ni)) for ni in n]
    cum, cc, cn = [], mpf(0), mpf(0)
    for ci, ni in zip(c, n):
        cc += ci
        cn += ni
        cum.append(cc / cn)
    out = {'dpu': u, 'lower': lo, 'upper': hi, 'yield': exp(-u), 'yieldLower': exp(-hi), 'yieldUpper': exp(-lo),
           'limits': limits, 'cumulative': cum, 'points': [ci / ni for ci, ni in zip(c, n)]}
    if opp is not None:
        o = m(opp)
        out['dpmo'], out['dpmoLower'], out['dpmoUpper'] = u / o * 10 ** 6, lo / o * 10 ** 6, hi / o * 10 ** 6
    return out


RUN = {'nonnormal': nonnormal, 'nonparametric': nonparametric, 'box-cox': boxcox, 'between-within': between_within,
       'batch': batch, 'binomial': binomial, 'poisson': poisson}


def deep(o):
    if isinstance(o, dict):
        return {k: deep(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [deep(v) for v in o]
    if isinstance(o, bool) or o is None or isinstance(o, (int, str)):
        return o
    return num(o)


FLAT = [8.2, 10.2, 23.3, 14.8, 5.3, 11.0, 8.3, 11.8, 5.3, 12.3, 12.2, 22.4, 12.7, 13.8, 5.6, 30.3, 4.6, 18.1, 9.5, 7.4,
        8.2, 8.1, 13.1, 10.5, 21.4, 4.8, 11.0, 7.4, 15.6, 4.2]
LEAK = [1.92, 1.90, 2.58, 1.13, 1.94, 1.60, 0.99, 1.17, 1.61, 0.95, 1.58, 3.11, 0.16, 1.42, 1.78, 1.47, 0.75, 4.35,
        2.28, 0.49, 1.68, 1.02, 0.85, 1.67, 1.15, 2.56, 0.93, 1.15, 0.77, 1.56]
COILS = [[25.6, 25.9, 25.2], [26.0, 25.8, 26.3], [25.6, 25.5, 25.2], [24.0, 24.1, 24.0], [26.8, 26.6, 24.8],
         [24.8, 25.6, 25.5], [24.9, 24.9, 25.9], [25.3, 25.6, 26.8], [26.0, 26.0, 25.4], [24.7, 25.6, 25.6]]
TABLETS = [[99.7, 100.6, 100.2, 99.5, 100.8], [99.1, 99.1, 98.7, 99.7, 99.3], [99.9, 98.9, 99.5, 98.7, 100.1],
           [97.8, 97.9, 97.9, 96.8, 98.2], [103.1, 100.1, 100.0, 100.2, 102.1], [100.9, 101.7, 101.4, 101.0, 101.1]]
CLOSURES = [3, 6, 1, 6, 2, 3, 5, 2, 3, 0, 4, 3, 2, 4, 2, 3, 1, 2, 2, 2]
SOLDER = [8, 5, 4, 8, 7, 6, 8, 7, 4, 8, 6, 5, 5, 5, 9, 5, 9, 3, 10, 5]


def cases():
    out = []

    def add(name, inp):
        out.append({'name': name, 'input': inp})
    rnd = random.Random(20270105)
    for dist in ('lognormal', 'weibull', 'gamma', 'exponential', 'smallest-extreme', 'largest-extreme'):
        add(f'Flatness of the pump housings by the {dist} fit (the Learn article)',
            {'analysis': 'nonnormal', 'values': FLAT, 'lsl': None, 'usl': 40.0, 'distribution': dist})
    add('Flatness with both limits and a value missing', {'analysis': 'nonnormal', 'values': FLAT[:10] + [None] + FLAT[10:],
                                                           'lsl': 3.0, 'usl': 40.0, 'distribution': 'lognormal'})
    xs = [round(rnd.weibullvariate(50, 2.5), 3) for _ in range(60)]
    for dist in ('weibull', 'gamma', 'smallest-extreme'):
        add(f'60 Weibull values, the {dist} fit with both limits', {'analysis': 'nonnormal', 'values': xs, 'lsl': 5.0, 'usl': 120.0, 'distribution': dist})
    xs = [round(rnd.lognormvariate(0, 0.4), 4) for _ in range(25)]
    add('A lower limit only, by the gamma fit', {'analysis': 'nonnormal', 'values': xs, 'lsl': 0.3, 'usl': None, 'distribution': 'gamma'})
    add('A lower limit only, by the largest extreme value', {'analysis': 'nonnormal', 'values': xs, 'lsl': 0.3, 'usl': None, 'distribution': 'largest-extreme'})
    add('Values a billion off, largest extreme value', {'analysis': 'nonnormal', 'values': [1e9 + v for v in xs], 'lsl': 1e9, 'usl': 1e9 + 3, 'distribution': 'largest-extreme'})
    pumps = [2.31, 4.07, 3.52, 5.9, 1.88, 3.3, 6.41, 2.76, 4.44, 3.97, 5.12, 2.2]
    add('Values 100,000 off, by the gamma fit (a shape near 5e9)',
        {'analysis': 'nonnormal', 'values': [1e5 + v for v in pumps], 'lsl': 1e5 - 4, 'usl': 1e5 + 12, 'distribution': 'gamma'})
    for tiny in (1e-12, 1e-20):
        add(f'A value of {tiny:.0e} among 1, 2 and 3, by the gamma fit',
            {'analysis': 'nonnormal', 'values': [tiny, 1.0, 2.0, 3.0], 'lsl': None, 'usl': 10.0, 'distribution': 'gamma'})
    add('Values near 1e100, lognormal', {'analysis': 'nonnormal', 'values': [v * 1e100 for v in xs], 'lsl': None, 'usl': 3e100, 'distribution': 'lognormal'})
    add('Values near 1e-100, Weibull', {'analysis': 'nonnormal', 'values': [v * 1e-100 for v in xs], 'lsl': 2e-101, 'usl': 3e-100, 'distribution': 'weibull'})
    add('Values near 1e-100, gamma and exponential', {'analysis': 'nonnormal', 'values': [v * 1e-100 for v in xs], 'lsl': None, 'usl': 3e-100, 'distribution': 'exponential'})
    # Nonparametric
    bores = json.load(open('scripts/references/capabilityBores.json'))
    add('Valve bores of 800 bodies (the Learn article)', {'analysis': 'nonparametric', 'values': bores, 'lsl': 19.995, 'usl': 20.045, 'confidence': 0.95})
    add('Flatness, nonparametric, an upper limit only', {'analysis': 'nonparametric', 'values': FLAT, 'lsl': None, 'usl': 25.0, 'confidence': 0.9})
    add('Few values, both limits outside some', {'analysis': 'nonparametric', 'values': [3.1, 2.7, 3.6, 4.4, 2.2, 3.3, 3.0, 5.1], 'lsl': 2.5, 'usl': 5.0, 'confidence': 0.99})
    add('A billion off, nonparametric', {'analysis': 'nonparametric', 'values': [1e9 + v for v in FLAT], 'lsl': 1e9 + 2, 'usl': 1e9 + 40, 'confidence': 0.95})
    # Box-Cox
    add('Leakage current, λ rounded to 0.5 (the Learn article)', {'analysis': 'box-cox', 'values': LEAK, 'lsl': None, 'usl': 5.0, 'lambdaChoice': 'rounded', 'lambda': None})
    add('Leakage current at the optimal λ', {'analysis': 'box-cox', 'values': LEAK, 'lsl': None, 'usl': 5.0, 'lambdaChoice': 'optimal', 'lambda': None})
    add('Leakage current, the logarithm (λ = 0), both limits', {'analysis': 'box-cox', 'values': LEAK, 'lsl': 0.1, 'usl': 5.0, 'lambdaChoice': 'given', 'lambda': 0.0})
    add('Leakage current, λ = −1 reverses the limits', {'analysis': 'box-cox', 'values': LEAK, 'lsl': 0.1, 'usl': 5.0, 'lambdaChoice': 'given', 'lambda': -1.0})
    add('Flatness, no limits', {'analysis': 'box-cox', 'values': FLAT, 'lsl': None, 'usl': None, 'lambdaChoice': 'optimal', 'lambda': None})
    xs = [round(rnd.expovariate(1) ** 2 + 0.01, 4) for _ in range(40)]
    add('A strong skew, its interval reaching an end', {'analysis': 'box-cox', 'values': xs, 'lsl': None, 'usl': 6.0, 'lambdaChoice': 'rounded', 'lambda': None})
    add('Values near 1e100', {'analysis': 'box-cox', 'values': [v * 1e100 for v in LEAK], 'lsl': None, 'usl': 5e100, 'lambdaChoice': 'optimal', 'lambda': None})
    # Between/within
    add('Coil coating, pooled without c4 (the Learn article)', {'analysis': 'between-within', 'subgroups': COILS, 'lsl': 22.0, 'usl': 28.0, 'method': 'pooled', 'unbiased': False})
    add('Coil coating, pooled by c4', {'analysis': 'between-within', 'subgroups': COILS, 'lsl': 22.0, 'usl': 28.0, 'method': 'pooled', 'unbiased': True})
    add('Coil coating, Rbar', {'analysis': 'between-within', 'subgroups': COILS, 'lsl': 22.0, 'usl': None, 'method': 'rbar', 'unbiased': True})
    add('Coil coating, Sbar', {'analysis': 'between-within', 'subgroups': COILS, 'lsl': None, 'usl': 28.0, 'method': 'sbar', 'unbiased': True})
    add('Unequal subgroups with no variation between', {'analysis': 'between-within', 'subgroups': [[10.1, 9.8, 10.3, 9.9], [10.0, 10.2], [9.7, 10.4, 10.0], [10.1, 9.9, 10.0, 10.2, 9.8]],
                                                         'lsl': 9.0, 'usl': 11.0, 'method': 'pooled', 'unbiased': True})
    add('Coil coating with an empty subgroup', {'analysis': 'between-within', 'subgroups': COILS[:3] + [[None] * len(COILS[0])] + COILS[3:],
                                                 'lsl': 22, 'usl': 28, 'method': 'pooled', 'unbiased': True})
    add('Coil coating a billion off', {'analysis': 'between-within', 'subgroups': [[1e9 + v for v in g] for g in COILS], 'lsl': 1e9 + 22, 'usl': 1e9 + 28, 'method': 'pooled', 'unbiased': True})
    # Batch
    add('Tablet assays (the Learn article)', {'analysis': 'batch', 'batches': TABLETS, 'lsl': 95.0, 'usl': 105.0})
    add('Tablet assays, unbalanced, a lower limit', {'analysis': 'batch', 'batches': [g[:3 + i % 3] for i, g in enumerate(TABLETS)], 'lsl': 95.0, 'usl': None})
    add('Batches that differ by less than chance', {'analysis': 'batch', 'batches': [[5.1, 4.9, 5.0], [5.2, 4.8, 5.0], [4.9, 5.1, 5.0]], 'lsl': 4.0, 'usl': 6.0})
    add('Tablet assays a billion off', {'analysis': 'batch', 'batches': [[1e9 + v for v in g] for g in TABLETS], 'lsl': 1e9 + 95, 'usl': 1e9 + 105})
    # Binomial
    add('Closures (the Learn article)', {'analysis': 'binomial', 'defectives': CLOSURES, 'sizes': [250] * 20, 'confidence': 0.95})
    add('Unequal samples at 90%', {'analysis': 'binomial', 'defectives': [12, 8, 15, 11, 9, 20], 'sizes': [400, 350, 520, 410, 380, 600], 'confidence': 0.9})
    add('No defectives', {'analysis': 'binomial', 'defectives': [0, 0, 0, 0], 'sizes': [100, 100, 100, 100], 'confidence': 0.95})
    add('A billion trials a sample', {'analysis': 'binomial', 'defectives': [1234, 1301, 1188], 'sizes': [1e9, 1e9, 1e9], 'confidence': 0.99})
    # Poisson
    add('Solder joints (the Learn article)', {'analysis': 'poisson', 'defects': SOLDER, 'units': [40] * 20, 'confidence': 0.95, 'opportunities': 120})
    add('Unequal areas, no opportunities', {'analysis': 'poisson', 'defects': [3, 7, 2, 5, 4], 'units': [1.5, 2.5, 1.0, 2.0, 1.5], 'confidence': 0.9, 'opportunities': None})
    add('No defects', {'analysis': 'poisson', 'defects': [0, 0, 0], 'units': [10, 10, 10], 'confidence': 0.95, 'opportunities': 5})
    add('Ten million defects', {'analysis': 'poisson', 'defects': [3333333, 3333334, 3333333], 'units': [1e6, 1e6, 1e6], 'confidence': 0.95, 'opportunities': 1000})
    return out


def main():
    result = []
    import sys, time
    for case in cases():
        t0 = time.time()
        result.append({'name': case['name'], 'input': case['input'], 'expected': deep(RUN[case['input']['analysis']](case['input']))})
        print(f"{time.time() - t0:7.1f} s  {case['name']}", file=sys.stderr)
    print(json.dumps({'source': 'scripts/references/capabilityMore.py (mpmath at 40 digits)', 'cases': result}, indent=1))


if __name__ == '__main__':
    main()
