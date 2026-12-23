"""Reference values for tolerance intervals and acceptance sampling (P8e), by mpmath at 40 digits.

Tolerance intervals (Stat › Quality Tools › Tolerance intervals), for each column or a summary
(n, x̄, s), at a confidence γ and a coverage P, two-sided or one bound:

- The normal method: x̄ ± k₂s with k₂ the exact factor of Odeh, Chou and Owen, the k where the
  chance that x̄ ± ks covers less than P is 1 − γ, that chance an integral over the mean's
  standard score of the chi-square tail at ν(r/k)², r the half-width with Φ(z + r) − Φ(z − r) = P;
  a bound x̄ − k₁s or x̄ + k₁s with k₁√n the noncentral t's quantile, P(T' > k₁√n) = 1 − γ with
  ν = n − 1 and δ = z_P √n, the noncentral t's tail integrated over the scale's density.
- The nonparametric method: order statistics j spacings apart cover at least P with chance
  P(Bin(n, P) ≤ j − 1). Two-sided, x₍ᵣ₎ to x₍ₙ₊₁₋ᵣ₎ (j = n + 1 − 2r) with the largest r ≥ 1 whose
  chance reaches γ, else the smallest and largest values; a bound, x₍ᵣ₎ (or x₍ₙ₊₁₋ᵣ₎) with
  j = n + 1 − r; each with the chance it achieves.

Acceptance sampling (Stat › Quality Tools › Acceptance sampling):

- By attributes, a sample of n with acceptance number c: Pa(p) = P(D ≤ c), D binomial (n, p),
  hypergeometric (n of a lot of N holding round(pN) defectives) or Poisson (np, for defects per
  unit). Creating a plan from the AQL, the RQL, the producer's risk α and the consumer's risk β:
  for c = 0, 1, 2, … the smallest n with Pa(RQL) ≤ β, the first with Pa(AQL) ≥ 1 − α. With a lot
  size N, AOQ(p) = p·Pa(p)·(N − n)/N, its largest value the AOQL, and ATI(p) = n + (1 − Pa)(N − n).
- By variables, a sample of n against one limit with critical distance k: with σ known
  n = ((z_α + z_β)/(z_AQL − z_RQL))², k = (z_AQL z_β + z_RQL z_α)/(z_α + z_β), and
  Pa(p) = Φ(√n (z_p − k)), n rounded up. With σ unknown, Pa(p) = P(T′ > k√n), T′ the noncentral t
  with n − 1 degrees of freedom and noncentrality z_p√n, exactly; the plan is the smallest n whose
  k with Pa(AQL) = 1 − α has Pa(RQL) ≤ β, searched from Wallis's n·(1 + k²/2).

The Learn articles' worked examples: the heater elements (20 values, 95% confidence, 99%
coverage), and the molded connectors (AQL 1%, RQL 5%, α 0.05, β 0.10: n = 132, c = 3; the old
plan n = 50, c = 1 with Pa(1%) = 0.9106 and AOQL about 1.63% at about 3.2% for lots of 2,000).
"""
import functools
import json
import sys

import mpmath as mp

mp.mp.dps = 40


def check(condition, what):
    if not condition:
        raise SystemExit(f'check failed: {what}')


def f(x):
    if x is None:
        return None
    if isinstance(x, (int, bool)):
        return x
    return float(x)


def Q(x):
    return mp.ncdf(-x)


def z_upper(a):
    """The z with P(Z > z) = a."""
    a = mp.mpf(a)
    return -mp.sqrt(2) * mp.erfinv(2 * a - 1)


def root(g, lo, hi, falling):
    """The root of a monotone g bracketed by lo and hi, by the Illinois method to 36 digits."""
    lo, hi = mp.mpf(lo), mp.mpf(hi)
    glo, ghi = g(lo), g(hi)
    check(glo * ghi <= 0, 'root bracket')
    side = 0
    for _ in range(300):
        x = (lo * ghi - hi * glo) / (ghi - glo)
        gx = g(x)
        if gx == 0:
            return x
        if (gx > 0) == (glo > 0):
            lo, glo = x, gx
            if side == -1:
                ghi /= 2
            side = -1
        else:
            hi, ghi = x, gx
            if side == 1:
                glo /= 2
            side = 1
        if abs(hi - lo) <= mp.mpf(10) ** -36 * max(abs(lo), abs(hi), mp.mpf(1)):
            break
    return x


# ---- tolerance intervals -------------------------------------------------------------------

_half = {}


def half_width(z, q):
    """r with Φ(z + r) − Φ(z − r) = 1 − q, by safeguarded Newton steps, kept for each (z, q)."""
    key = (z, q)
    if key in _half:
        return _half[key]
    lo, hi = max(z + z_upper(q), mp.mpf(0)), z + z_upper(q / 2)
    r = hi
    for _ in range(200):
        h = Q(r + z) + Q(r - z) - q
        if h > 0:
            lo = r
        else:
            hi = r
        new = r + h / (mp.npdf(r + z) + mp.npdf(r - z))
        if not (lo < new < hi):
            new = (lo + hi) / 2
        if abs(new - r) <= mp.mpf(10) ** -38 * abs(new):
            _half[key] = new
            return new
        r = new
    raise SystemExit('half width')


def coverage_less(k, n, q):
    """P(x̄ ± k·s from n normal values covers less than 1 − q)."""
    nu = mp.mpf(n - 1)
    root_n = mp.sqrt(n)

    def g(u):
        r = half_width(u / root_n, q)
        x = nu * (r / k) ** 2 / 2
        return mp.gammainc(nu / 2, 0, x, regularized=True) * mp.exp(-u * u / 2)
    return mp.sqrt(2 / mp.pi) * mp.quad(g, [0, 1, 2, 3, 4, 5, 6, 8, 10, 13])


@functools.lru_cache(maxsize=None)
def factor2(n, q, a):
    hi = mp.mpf(2)
    while coverage_less(hi, n, q) > a:
        hi *= 2
    lk = root(lambda lk: mp.log(coverage_less(mp.exp(lk), n, q)) - mp.log(a), mp.log(mp.mpf('0.05')), mp.log(hi), True)
    return mp.exp(lk)


def scale_density(s, nu):
    nu = mp.mpf(nu)
    if s <= 0:
        return mp.mpf(0)
    return mp.exp(mp.log(2) + (nu / 2) * mp.log(nu / 2) - mp.loggamma(nu / 2) + (nu - 1) * mp.log(s) - nu * s * s / 2)


def nct_upper(t, nu, lam):
    """P(T' > t), the noncentral t's upper tail, over the scale's density about its peak."""
    def g(s):
        return scale_density(s, nu) * mp.ncdf(lam - t * s)
    width = 1 / mp.sqrt(2 * mp.mpf(nu)) if nu > 2 else mp.mpf(1)
    points = sorted(set([mp.mpf(0)] + [mp.exp(k * width) for k in range(-40, 41, 2)] + [lam / t if t > 0 else mp.mpf(1), mp.inf]))
    return mp.quad(g, points)


@functools.lru_cache(maxsize=None)
def factor1(n, q, a):
    """k₁ of a one-sided bound: P(T' > k₁√n) = a with ν = n − 1 and δ = z_q... √n."""
    nu, delta = n - 1, z_upper(q) * mp.sqrt(n)
    guess = delta + z_upper(a) * mp.sqrt(1 + delta ** 2 / (2 * nu))
    lo, hi = guess / 2, guess * 2 + 2
    while nct_upper(lo, nu, delta) < a:
        lo /= 2
    while nct_upper(hi, nu, delta) > a:
        hi *= 2
    t = root(lambda t: mp.log(nct_upper(t, nu, delta)) - mp.log(a), lo, hi, True)
    return t / mp.sqrt(n)


def spacings_cover(j, n, cover):
    """P(order statistics j spacings apart cover at least `cover`) = P(Bin(n, cover) ≤ j − 1)."""
    if j >= n + 1:
        return mp.mpf(1)
    return mp.betainc(n - j + 1, j, 0, 1 - mp.mpf(cover), regularized=True)


def moments(values):
    x = [mp.mpf(v) for v in values]
    n = len(x)
    m = mp.fsum(x) / n
    s = mp.sqrt(mp.fsum((v - m) ** 2 for v in x) / (n - 1))
    return n, m, s


def tolerance(label, inp):
    cover, conf, side = mp.mpf(inp['coverage']), mp.mpf(inp['confidence']), inp['interval']
    q, a = 1 - cover, 1 - conf
    if 'values' in inp:
        values = sorted(v for v in inp['values'] if v is not None)
        n, m, s = moments(values)
    else:
        values = None
        n, m, s = inp['n'], mp.mpf(inp['mean']), mp.mpf(inp['sd'])
    out = {'n': n, 'mean': f(m), 'sd': f(s)}
    if side == 'two-sided':
        k = factor2(n, q, a)
        out.update(k=f(k), lower=f(m - k * s), upper=f(m + k * s))
    else:
        k = factor1(n, q, a)
        out.update(k=f(k), lower=f(m - k * s) if side == 'lower' else None, upper=f(m + k * s) if side == 'upper' else None)
    if values is not None:
        if side == 'two-sided':
            best = 1
            r = 1
            while n + 1 - 2 * (r + 1) >= 1 and spacings_cover(n + 1 - 2 * (r + 1), n, cover) >= conf:
                r += 1
            best = r
            j = n + 1 - 2 * best
            achieved = spacings_cover(j, n, cover)
            out['nonparametric'] = {'lower': values[best - 1], 'upper': values[n - best], 'rank': best, 'achieved': f(achieved)}
        else:
            r = 1
            while n + 1 - (r + 1) >= 1 and spacings_cover(n + 1 - (r + 1), n, cover) >= conf:
                r += 1
            achieved = spacings_cover(n + 1 - r, n, cover)
            lower = values[r - 1] if side == 'lower' else None
            upper = values[n - r] if side == 'upper' else None
            out['nonparametric'] = {'lower': lower, 'upper': upper, 'rank': r, 'achieved': f(achieved)}
    return {'name': label, 'input': inp, 'expected': out}


# ---- acceptance sampling -------------------------------------------------------------------

def pa_attr(dist, n, c, p, lot):
    p = mp.mpf(p)
    if dist == 'binomial':
        if p <= 0:
            return mp.mpf(1)
        if p >= 1:
            return mp.mpf(1) if c >= n else mp.mpf(0)
        if c >= n:
            return mp.mpf(1)
        return mp.betainc(n - c, c + 1, 0, 1 - p, regularized=True)
    if dist == 'poisson':
        lam = n * p
        if lam <= 0:
            return mp.mpf(1)
        return mp.gammainc(c + 1, lam, mp.inf, regularized=True)
    big_d = int(mp.floor(p * lot + mp.mpf('0.5')))
    total = mp.binomial(lot, n)
    return mp.fsum(mp.binomial(big_d, d) * mp.binomial(lot - big_d, n - d) for d in range(0, min(c, big_d, n) + 1)) / total


def attributes_plan(dist, aql, rql, alpha, beta, lot):
    for c in range(0, 5000):
        lo, hi = c + 1, c + 1
        limit = lot if dist == 'hypergeometric' else 10 ** 9
        while pa_attr(dist, hi, c, rql, lot) > beta:
            if hi >= limit:
                return None
            lo, hi = hi, min(hi * 2, limit)
        while hi - lo > 1:
            mid = (lo + hi) // 2
            if pa_attr(dist, mid, c, rql, lot) <= beta:
                hi = mid
            else:
                lo = mid
        n = hi if pa_attr(dist, lo, c, rql, lot) > beta else lo
        if pa_attr(dist, n, c, aql, lot) >= 1 - alpha:
            return n, c
    return None


def aoql(dist, n, c, lot):
    """The largest p·Pa(p)·(N − n)/N, over p (over D/N for the hypergeometric)."""
    share = mp.mpf(lot - n) / lot
    if dist == 'hypergeometric':
        best = (mp.mpf(0), mp.mpf(0))
        for d in range(0, lot + 1):
            p = mp.mpf(d) / lot
            v = p * pa_attr(dist, n, c, p, lot) * share
            if v > best[0]:
                best = (v, p)
        return best
    g = lambda p: p * pa_attr(dist, n, c, p, lot)
    # the peak of p·Pa(p) lies below (c + 1)/n
    top = mp.mpf(c + 1) / n
    if dist == 'binomial':
        top = min(top, mp.mpf(1))
    grid = [top * i / 400 for i in range(1, 401)]
    i = max(range(len(grid)), key=lambda i: g(grid[i]))
    lo, hi = grid[max(i - 1, 0)] if i > 0 else grid[0] / 2, grid[min(i + 1, len(grid) - 1)]
    golden = (mp.sqrt(5) - 1) / 2
    for _ in range(200):
        a_, b_ = hi - golden * (hi - lo), lo + golden * (hi - lo)
        if g(a_) >= g(b_):
            hi = b_
        else:
            lo = a_
    p = (lo + hi) / 2
    return g(p) * share, p


def attributes(label, inp):
    dist, lot = inp['distribution'], inp.get('lot')
    aql, rql = mp.mpf(inp['aql']), mp.mpf(inp['rql'])
    out = {}
    if inp['mode'] == 'create':
        plan = attributes_plan(dist, aql, rql, mp.mpf(inp['alpha']), mp.mpf(inp['beta']), lot)
        check(plan is not None, f'{label}: a plan')
        plans = [plan]
        out['plan'] = {'n': plan[0], 'c': plan[1]}
    else:
        plans = [tuple(p) for p in inp['plans']]
    rows = []
    for n, c in plans:
        row = {'n': n, 'c': c, 'paAql': f(pa_attr(dist, n, c, aql, lot)), 'paRql': f(pa_attr(dist, n, c, rql, lot))}
        if lot:
            for key, p in (('Aql', aql), ('Rql', rql)):
                pa = pa_attr(dist, n, c, p, lot)
                pp = mp.floor(p * lot + mp.mpf('0.5')) / lot if dist == 'hypergeometric' else p
                row['aoq' + key] = f(pp * pa * (lot - n) / lot)
                row['ati' + key] = f(n + (1 - pa) * (lot - n))
            v, p = aoql(dist, n, c, lot)
            row['aoql'], row['aoqlAt'] = f(v), f(p)
        rows.append(row)
    out['plans'] = rows
    return {'name': label, 'input': inp, 'expected': out}


def variables(label, inp):
    aql, rql, alpha, beta = (mp.mpf(inp[k]) for k in ('aql', 'rql', 'alpha', 'beta'))
    known = inp['sigma'] == 'known'
    za, zb, z1, z2 = z_upper(alpha), z_upper(beta), z_upper(aql), z_upper(rql)
    out = {}
    def pa_of(n, k, p):
        if known:
            return mp.ncdf(mp.sqrt(n) * (z_upper(p) - k))
        return nct_upper(k * mp.sqrt(n), n - 1, z_upper(p) * mp.sqrt(n))

    def k_accepting(n):
        # The k with Pa(AQL) = 1 − α, Pa falling in k.
        g = lambda k: pa_of(n, k, aql) - (1 - alpha)
        lo, hi, step = z1 - 1, z1 + 1, mp.mpf(1)
        while g(lo) < 0:
            lo -= step
            step *= 2
        step = mp.mpf(1)
        while g(hi) > 0:
            hi += step
            step *= 2
        return root(g, lo, hi, True)

    if inp['mode'] == 'create':
        k = (z1 * zb + z2 * za) / (za + zb)
        n0 = ((za + zb) / (z1 - z2)) ** 2
        exact = n0 if known else n0 * (1 + k * k / 2)
        n = max(int(mp.ceil(exact - mp.mpf(10) ** -30)), 2)
        if not known:
            passes = lambda n: pa_of(n, k_accepting(n), rql) <= beta
            if passes(n):
                while n > 2 and passes(n - 1):
                    n -= 1
            else:
                while not passes(n):
                    n += 1
            k = k_accepting(n)
        plans = [(n, k)]
        out['plan'] = {'n': n, 'k': f(k), 'exact': f(exact)}
    else:
        plans = [(p[0], mp.mpf(p[1])) for p in inp['plans']]
    rows = []
    for n, k in plans:
        rows.append({'n': n, 'k': f(k), 'paAql': f(pa_of(n, k, aql)), 'paRql': f(pa_of(n, k, rql))})
    out['plans'] = rows
    return {'name': label, 'input': inp, 'expected': out}


HEATER = [50.3, 49.6, 50.8, 50.1, 49.2, 50.5, 51.0, 49.9, 50.2, 49.4, 50.7, 50.0, 49.8, 51.3, 50.4, 49.7, 50.6, 50.1, 48.9, 50.3]


def seeded(n, mean, sd, seed):
    rng = mp.mpf(seed)
    out = []
    state = seed
    for i in range(n):
        state = (state * 1103515245 + 12345) % 2 ** 31
        u1 = (state + 1) / (2 ** 31 + 1)
        state = (state * 1103515245 + 12345) % 2 ** 31
        u2 = (state + 1) / (2 ** 31 + 1)
        z = float(mp.sqrt(-2 * mp.log(u1)) * mp.cos(2 * mp.pi * u2))
        out.append(round(mean + sd * z, 4))
    del rng
    return out


def tol(label, **inp):
    inp.setdefault('coverage', 0.95)
    inp.setdefault('confidence', 0.95)
    inp.setdefault('interval', 'two-sided')
    return tolerance(label, inp)


def main():
    cases = []
    cases.append(tol('Heater elements, 95% confidence of 99% (the Learn article)', values=HEATER, coverage=0.99))
    cases.append(tol('Heater elements, 95% of 95%', values=HEATER))
    cases.append(tol('Heater elements, a lower bound', values=HEATER, coverage=0.99, interval='lower'))
    cases.append(tol('Heater elements, an upper bound at 90% confidence', values=HEATER, confidence=0.90, interval='upper'))
    big = seeded(93, 10.0, 0.2, 7)
    cases.append(tol('93 values: the smallest and largest cover 95% with 95% confidence', values=big))
    cases.append(tol('300 values: symmetric order statistics', values=seeded(300, 250.0, 3.0, 11), coverage=0.90))
    cases.append(tol('300 values, a lower bound at 99% confidence', values=seeded(300, 250.0, 3.0, 11), confidence=0.99, interval='lower'))
    cases.append(tol('59 values, an upper bound', values=seeded(59, 4.0, 0.5, 3), interval='upper'))
    cases.append(tol('Two values', values=[3.1, 3.4]))
    cases.append(tol('A summary of 40 values', n=40, mean=12.5, sd=0.8, coverage=0.99, confidence=0.99))
    cases.append(tol('A summary, a lower bound', n=15, mean=310.0, sd=4.2, interval='lower'))
    cases.append(tol('A billion off', values=[1e9 + v for v in [0.31, 0.29, 0.35, 0.27, 0.30, 0.33, 0.28, 0.32, 0.30, 0.34, 0.29, 0.31]]))
    cases.append(tol('Values near 1e100', values=[v * 1e100 for v in HEATER]))
    cases.append(tol('Values near 1e-100', values=[v * 1e-100 for v in HEATER], interval='upper'))
    cases.append(tol('A missing value', values=HEATER[:7] + [None] + HEATER[7:]))
    cases.append(tol('1000 values at 99.9% coverage', values=seeded(1000, 0.0, 1.0, 5), coverage=0.999, confidence=0.9))

    def att(label, **inp):
        inp.setdefault('alpha', 0.05)
        inp.setdefault('beta', 0.10)
        inp.setdefault('lot', None)
        inp.setdefault('plans', [])
        return attributes(label, inp)

    cases.append(att('Molded connectors: a plan for AQL 1% and RQL 5% (the Learn article)', mode='create', distribution='binomial', aql=0.01, rql=0.05, lot=2000))
    cases.append(att('Molded connectors: the old plan against the new (the Learn article)', mode='compare', distribution='binomial', aql=0.01, rql=0.05, lot=2000, plans=[[50, 1], [132, 3]]))
    cases.append(att('No lot size', mode='create', distribution='binomial', aql=0.005, rql=0.03, alpha=0.05, beta=0.05))
    cases.append(att('A small lot, hypergeometric', mode='create', distribution='hypergeometric', aql=0.02, rql=0.10, lot=500))
    cases.append(att('Hypergeometric plans compared', mode='compare', distribution='hypergeometric', aql=0.01, rql=0.08, lot=300, plans=[[20, 0], [50, 1], [80, 2]]))
    cases.append(att('Defects per unit, Poisson', mode='create', distribution='poisson', aql=0.02, rql=0.10, lot=5000))
    cases.append(att('Small plans with c = n − 2 and n − 1', mode='compare', distribution='binomial', aql=0.01, rql=0.5, lot=1000,
                     plans=[[2, 0], [3, 1], [4, 2], [5, 3], [7, 5], [4, 3]]))
    cases.append(att('A zero-acceptance plan', mode='compare', distribution='binomial', aql=0.001, rql=0.05, lot=10000, plans=[[45, 0], [100, 0]]))
    cases.append(att('A tight pair: AQL 0.1%, RQL 0.3%', mode='create', distribution='binomial', aql=0.001, rql=0.003, alpha=0.05, beta=0.10))

    def var(label, **inp):
        inp.setdefault('alpha', 0.05)
        inp.setdefault('beta', 0.10)
        inp.setdefault('plans', [])
        return variables(label, inp)

    cases.append(var('Variables, σ unknown, AQL 1% and RQL 5%', mode='create', sigma='unknown', aql=0.01, rql=0.05))
    cases.append(var('Variables, σ known, AQL 1% and RQL 5%', mode='create', sigma='known', aql=0.01, rql=0.05))
    cases.append(var('Variables, σ unknown, a tight pair', mode='create', sigma='unknown', aql=0.001, rql=0.004, alpha=0.01, beta=0.05))
    cases.append(var('Variables plans compared', mode='compare', sigma='unknown', aql=0.01, rql=0.05, plans=[[30, 1.9], [50, 1.95]]))

    # The Learn article's numbers.
    heater = cases[0]['expected']
    check(abs(heater['mean'] - 50.14) < 1e-12 and abs(heater['sd'] - 0.6047) < 5e-5, 'heater mean and s')
    check(abs(heater['k'] - 3.62099) < 1e-5, f"heater k {heater['k']}")
    con = cases[16]['expected']['plan']
    check((con['n'], con['c']) == (132, 3), 'connector plan')
    old = cases[17]['expected']['plans'][0]
    check(abs(old['paAql'] - 0.9106) < 5e-5, 'old plan Pa(1%)')
    check(abs(old['aoql'] - 0.0163) < 5e-5 and abs(old['aoqlAt'] - 0.032) < 1e-3, 'old plan AOQL')
    new = cases[17]['expected']['plans'][1]
    check(abs(new['aoql'] - 0.013747) < 5e-6 and abs(new['aoqlAt'] - 0.022) < 1e-3, 'new plan AOQL')
    # 93 values: min and max at 95/95.
    np_ = cases[4]['expected']['nonparametric']
    check(np_['rank'] == 1 and np_['achieved'] >= 0.95, '93 values')

    json.dump({'source': 'scripts/references/toleranceSampling.py (mpmath at 40 digits)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
