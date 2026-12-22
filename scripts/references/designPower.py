"""
Reference values for StatLab's Stat › Power and Sample Size › 2-level factorial design and
Plackett-Burman design (crates/statlab-engine/src/design_power.rs), worked out with mpmath at 30
digits.

An effect D in a 2-level design is the mean at a factor's high level less its mean at the low
level. With N corner runs (corner points of one replicate times the replicates) its variance is
4 sigma^2 / N, so its t test is noncentral t with delta = (D / sigma) sqrt(N) / 2 on the error's
degrees of freedom:

    df = runs - terms - blocks - center term - 1,

the runs being the corner runs and the center points (per block, one block per replicate when
the replicates are blocks), the terms those the design estimates besides the constant, a term for
each block past the first, and one for the center points when there are some and the model has
their term. The power is P(|T'| > t_{1 - alpha/2}), none when df < 1.

The replicates for a target are the fewest whose power reaches it; an effect for a target is where
the power equals it, found here by the Illinois method to 25 digits.

Noncentral t is the integral of f_nu(s) Phi(+-(t s - delta)) over the density of
s = sqrt(chi^2_nu / nu), by mpmath's quadrature about the integrand's peak, as in
powerSampleSize.py.

Published checks: the Learn articles' tables (content/learn/en/sample-size-2-level-factorial-design.md
and sample-size-plackett-burman-design.md), every power to the three decimals they print, which
crates/statlab-engine/tests/design_power.rs also holds the engine to.

The output is src/analyses/references/design-power.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/designPower.py > src/analyses/references/design-power.json
"""

import functools
import json
import sys

import mpmath as mp

mp.mp.dps = 30
CASES = []


def f(x):
    return float(x)


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


def nct_tail(t, nu, lam, upper):
    """P(T' > t) (upper) or P(T' <= t) for noncentral t, by quadrature about the integrand's peak."""
    t, lam = mp.mpf(t), mp.mpf(lam)

    def g(s):
        return scale_density(s, nu) * (mp.ncdf(lam - t * s) if upper else mp.ncdf(t * s - lam))

    lo, hi = mp.mpf(-12), mp.mpf(6)
    golden = (mp.sqrt(5) - 1) / 2

    def logg(u):
        value = g(mp.exp(u))
        return mp.log(value) + u if value > 0 else -mp.inf

    for _ in range(80):
        c, d = hi - golden * (hi - lo), lo + golden * (hi - lo)
        if logg(c) >= logg(d):
            hi = d
        else:
            lo = c
    peak = mp.exp((lo + hi) / 2)
    width = 1 / mp.sqrt(2 * mp.mpf(nu)) if nu > 2 else mp.mpf(1)
    points = [mp.mpf(0)] + [peak * mp.exp(k * width) for k in range(-40, 41, 2)] + [mp.inf]
    # Phi steps about s = lam/t over a width of about 1/|t|: the step gets breakpoints of its own.
    if lam / t > 0:
        star = lam / t
        points += [star + m / t for m in (-16, -8, -4, -2, -1, 0, 1, 2, 4, 8, 16) if star + m / t > 0]
    points = sorted(set(points))
    top = g(peak)
    if top == 0:
        return mp.mpf(0)
    return top * mp.quad(lambda s: g(s) / top, points)


@functools.lru_cache(maxsize=None)
def t_upper(a, nu):
    """t with P(T > t) = a."""
    def sf(t):
        return mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
    lo, hi = mp.mpf(0), mp.mpf(1)
    while sf(hi) > a:
        hi *= 2
    for _ in range(200):
        mid = (lo + hi) / 2
        if sf(mid) > a:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def runs(inp, r):
    return r * inp['corners'] + inp.get('centers', 0) * (r if inp.get('blocks', False) else 1)


def df(inp, r):
    blocks = r - 1 if inp.get('blocks', False) else 0
    curvature = 1 if inp.get('curvature', True) and inp.get('centers', 0) > 0 else 0
    return runs(inp, r) - inp['terms'] - blocks - curvature - 1


@functools.lru_cache(maxsize=None)
def power_at(corners, sigma, alpha, nu, r, e):
    lam = mp.mpf(e) / sigma * mp.sqrt(mp.mpf(r) * corners) / 2
    t = t_upper(mp.mpf(alpha) / 2, nu)
    return min(nct_tail(t, nu, lam, True) + nct_tail(-t, nu, lam, False), mp.mpf(1))


def power(inp, r, e):
    nu = df(inp, r)
    if nu < 1:
        return None
    return power_at(inp['corners'], inp['sigma'], inp['alpha'], nu, r, e)


def reaches(inp, r, e, target):
    p = power(inp, r, e)
    return p is not None and p >= target


def replicates(inp, e, target):
    low = 1
    if reaches(inp, low, e, target):
        return low
    high = low
    while True:
        high = min(2 * high, 10 ** 6)
        if reaches(inp, high, e, target):
            break
        if high >= 10 ** 6:
            return None
        low = high
    while high - low > 1:
        middle = (low + high) // 2
        if reaches(inp, middle, e, target):
            high = middle
        else:
            low = middle
    return high


def effect(inp, r, target):
    """Where the power is the target, by the Illinois method to 25 digits; None if not reached."""
    if df(inp, r) < 1:
        return None
    g = lambda e: power(inp, r, e) - target
    near, far = mp.mpf(0), mp.mpf(inp['sigma'])
    if not g(near) < 0:
        return None
    for _ in range(1100):
        if g(far) > 0:
            break
        far *= 2
    lo, hi, glo, ghi = near, far, g(near), g(far)
    side = 0
    for _ in range(400):
        mid = (lo * ghi - hi * glo) / (ghi - glo)
        gm = g(mid)
        if gm == 0 or abs(hi - lo) <= mp.mpf('1e-25') * abs(mid):
            return mid
        if (gm < 0) == (glo < 0):
            lo, glo = mid, gm
            if side == -1:
                ghi /= 2
            side = -1
        else:
            hi, ghi = mid, gm
            if side == 1:
                glo /= 2
            side = 1
        if abs(hi - lo) <= mp.mpf('1e-25') * abs(mid):
            return mid
    raise ArithmeticError('no root')


def num(x):
    return None if x is None else f(x)


def case(label, inp):
    rows = []

    def row(r, e, target, p):
        return {'replicates': r, 'runs': None if r is None else runs(inp, r), 'df': None if r is None else df(inp, r),
                'effect': num(e), 'target': target, 'power': num(p)}

    if not inp['powers']:
        for r in inp['replicates']:
            for e in inp['effects']:
                rows.append(row(r, e, None, power(inp, r, e)))
    elif not inp['replicates']:
        for e in inp['effects']:
            for target in inp['powers']:
                r = replicates(inp, e, target)
                rows.append(row(r, e, target, None if r is None else power(inp, r, e)))
    else:
        for r in inp['replicates']:
            for target in inp['powers']:
                rows.append(row(r, effect(inp, r, target), None, target))
    CASES.append({'label': label, 'input': inp, 'rows': rows})
    return rows


def given(replicates=(), effects=(), powers=(), **rest):
    inp = {'replicates': list(replicates), 'effects': list(effects), 'powers': list(powers), 'centers': 0, 'blocks': False,
           'curvature': True, 'sigma': 1, 'alpha': 0.05}
    inp.update(rest)
    return inp


def rounded(rows):
    return [None if row['power'] is None else round(row['power'], 3) for row in rows]


# The factorial article: a 2^3 with its 3 main effects and 3 two-factor interactions (6 terms).
grid = [0.5, 1, 1.5, 2, 2.5, 3]
article = {
    (1, 4): [0.086, 0.195, 0.369, 0.572, 0.753, 0.880],
    (2, 0): [0.146, 0.431, 0.761, 0.944, 0.993, 1.000],
    (3, 0): [0.212, 0.637, 0.933, 0.996, 1.000, 1.000],
    (4, 0): [0.275, 0.776, 0.983, 1.000, 1.000, 1.000],
}
for (r, centers), printed in article.items():
    rows = case(f'Article 2^3, {r} replicate(s), {centers} center points', given(replicates=[r], effects=grid, corners=8, terms=6, centers=centers))
    assert rounded(rows) == printed, (r, centers, rounded(rows), printed)
# One replicate, at the effects its table prints.
assert rounded(case('Article 2^3, 1 replicate', given(replicates=[1], effects=[1, 1.5, 2, 3], corners=8, terms=6))) == [0.093, 0.133, 0.176, 0.261]
# Its worked example: sigma 4 N and an effect of 6 N.
for r, centers, printed in [(1, 4, 0.37), (2, 0, 0.76), (2, 3, 0.78), (2, 10, 0.81), (3, 0, 0.93)]:
    rows = case(f'Article bond strength, {r} replicate(s), {centers} center points', given(replicates=[r], effects=[6], corners=8, terms=6, centers=centers, sigma=4))
    assert round(rows[0]['power'], 2) == printed, (r, centers, rows)
# For 80% power: 2 replicates at 2 sigma, 3 at 1.5 and 5 at 1.
rows = case('Article 2^3, replicates for 80%', given(effects=[2, 1.5, 1], powers=[0.8], corners=8, terms=6))
assert [row['replicates'] for row in rows] == [2, 3, 5], rows
# Its FAQ: a 2^4 in 16 runs with 4 main effects and 6 two-factor interactions, 0.672 at 1.5 sigma.
assert rounded(case('Article 2^4, 10 terms', given(replicates=[1], effects=[1.5], corners=16, terms=10))) == [0.672]

# The Plackett-Burman article: 12 runs, main effects.
for k, centers, printed in [(5, 0, [0.585, 0.821, 0.989]), (7, 0, [0.506, 0.737, 0.966]), (9, 0, [0.316, 0.471, 0.745]),
                            (11, 0, [None, None, None]), (11, 4, [0.432, 0.644, 0.917])]:
    rows = case(f'Article Plackett-Burman 12 runs, {k} factors, {centers} center points',
                given(replicates=[1], effects=[1.5, 2, 3], corners=12, terms=k, centers=centers))
    assert rounded(rows) == printed, (k, centers, rounded(rows))
for corners, r, centers, printed in [(12, 1, 4, [0.842, 0.608]), (20, 1, 0, [0.983, 0.868]), (12, 2, 0, [0.996, 0.931])]:
    rows = case(f'Article coating, {corners} runs x {r}, {centers} center points',
                given(replicates=[r], effects=[4, 3], corners=corners, terms=7, centers=centers, sigma=2))
    assert rounded(rows) == printed, (corners, r, centers, rounded(rows))
for corners, printed in [(12, [0.104, 0.267, 0.506, 0.737, 0.892, 0.966]), (20, [0.178, 0.538, 0.868, 0.983, 0.999, 1.000])]:
    assert rounded(case(f'Article Plackett-Burman, 7 factors, {corners} runs, its curve', given(replicates=[1], effects=grid, corners=corners, terms=7))) == printed

# Every kind of solve, blocks, the center points' term left out, other levels and far reaches.
case('2^5 half fraction, effects', given(replicates=[1, 2, 4], powers=[0.8, 0.9, 0.99], corners=16, terms=15, centers=4, sigma=2.5))
case('2^4 full, blocks, power', given(replicates=[2, 3], effects=[0.5, 1, 2], corners=16, terms=10, centers=2, blocks=True))
case('2^4 full, blocks, replicates', given(effects=[0.5, 1, 2], powers=[0.8, 0.95], corners=16, terms=10, centers=2, blocks=True))
case('2^3, no center term', given(replicates=[1, 2], effects=[1.5, 3], corners=8, terms=6, centers=3, curvature=False))
case('2^3, alpha 0.01 and 0.1', given(replicates=[2, 3], effects=[1, 2], corners=8, terms=6, alpha=0.01))
case('2^3, alpha 0.1, effects', given(replicates=[2, 5], powers=[0.5, 0.8], corners=8, terms=6, alpha=0.1))
case('Plackett-Burman 20 runs, 15 factors, replicates', given(effects=[1, 1.5, 3], powers=[0.8, 0.9], corners=20, terms=15, centers=3))
case('Plackett-Burman 48 runs, 40 factors, blocks', given(replicates=[1, 2], effects=[0.75, 1.25], corners=48, terms=40, centers=1, blocks=True))
case('2^7 in 128 runs, a small effect', given(effects=[0.05, 0.1], powers=[0.9], corners=128, terms=28))
case('A target below alpha, and none left for the error', given(replicates=[1, 2], powers=[0.03, 0.6], corners=8, terms=7))
case('A huge effect, power near 1', given(replicates=[1, 2], effects=[20, 50], corners=8, terms=6, centers=1))
case('A large sigma', given(replicates=[3], effects=[1e6, 3e6], corners=8, terms=3, sigma=1e6))
case('A tiny sigma, effects', given(replicates=[2], powers=[0.9], corners=4, terms=2, sigma=1e-6))

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
