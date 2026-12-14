"""
Reference values for StatLab's Stat › Power and Sample Size for the tests:
1-sample Z, 1-sample t, 2-sample t, paired t, 1 and 2 proportions, 1 and 2
variances and one-way ANOVA (crates/statlab-engine/src/power.rs), worked out
with mpmath at 30 digits.

Each takes two of sample sizes, effects and power values and works out the
third, by the power functions Minitab 22.6's help gives (Methods and formulas
for Power and Sample Size), with α the significance level and a = α (one-sided)
or α/2 (two-sided):

- 1-sample Z: λ = δ√n/σ; greater Φ(λ − z_a), less Φ(−z_a − λ), two-sided the
  sum of both with z_{α/2}.
- 1-sample and paired t: noncentral t with ν = n − 1 and λ = δ√n/σ; greater
  P(T' > t_a), less P(T' ≤ −t_a), two-sided both. 2-sample t: ν = 2n − 2 and
  λ = δ/(σ√(2/n)), n in each sample.
- 1 proportion (normal approximation): s₀ = √(p₀(1 − p₀)/n), s₁ = √(p(1 − p)/n);
  greater Φ((p − p₀ − z_a s₀)/s₁), less Φ((p₀ − p − z_a s₀)/s₁).
- 2 proportions: p_c = (p₁ + p₂)/2, s_c = √(2p_c(1 − p_c)/n), s = √(p₂(1 − p₂)/n
  + p₁(1 − p₁)/n); greater Φ((p₁ − p₂ − z_a s_c)/s), less Φ((p₂ − p₁ − z_a s_c)/s).
- 1 variance: k = n − 1, r = σ²/σ₀²; greater P(χ²_k > c_u/r) with c_u the
  upper a point of χ²_k, less P(χ²_k ≤ c_l/r) with c_l its lower a point.
- 2 variances, F test: F_{k,k} with k = n − 1 and r = σ₁²/σ₂²; Levene's test:
  Minitab's normal approximation with c = √(π/2 − 1), ρ = σ₁/σ₂, d = 2n − 2,
  greater Φ((ρ − 1)/(c√((ρ² + 1)/n)) − t_{d,a}).
- One-way ANOVA with k levels and largest difference D between means: the
  least favourable means (two at ±D/2, the rest at the centre), λ = nD²/(2σ²),
  power P(F'_{k−1, k(n−1), λ} > F_{α}).

Noncentral t is the integral ∫ f_ν(s) Φ(±(t·s − λ)) ds over the density of
s = √(χ²_ν/ν), by mpmath's quadrature; noncentral F the Poisson mixture of
incomplete beta functions, summed until its terms are below 1e-40.

A sample size is the smallest whole one whose power reaches the target; an
effect is where the power equals the target, found here by the Illinois method
to 25 digits, on the side the alternative gives (both sides for a two-sided test of
proportions or variances, the lower first). Published values: Cohen (1988,
Statistical Power Analysis for the Behavioral Sciences, 2nd ed., ch. 2), 64 in
each sample for a 2-sample t test of d = 0.5 at α = 0.05 two-sided with power
0.80.
"""

import functools
import json
import sys

import mpmath as mp

mp.mp.dps = 30
CASES = []


def f(x):
    return float(x)


def z_upper(a):
    return -mp.sqrt(2) * mp.erfinv(2 * mp.mpf(a) - 1)


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


def nct_tail(t, nu, lam, upper):
    """P(T' > t) (upper) or P(T' ≤ t) for noncentral t, by quadrature about the integrand's peak."""
    t, lam = mp.mpf(t), mp.mpf(lam)
    if nu == mp.inf:
        return mp.ncdf(lam - t) if upper else mp.ncdf(t - lam)

    def g(s):
        return scale_density(s, nu) * (mp.ncdf(lam - t * s) if upper else mp.ncdf(t * s - lam))

    # The integrand's peak in ln s, by golden section, and breakpoints about it.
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
    # Φ(±(t·s − λ)) steps about s = λ/t over a width of about 1/|t|, which at few degrees of
    # freedom and a large λ the breakpoints about the peak would straddle: it gets its own.
    if lam / t > 0:
        star = lam / t
        points += [star + m / t for m in (-16, -8, -4, -2, -1, 0, 1, 2, 4, 8, 16) if star + m / t > 0]
    points = sorted(set(points))
    # mpmath's quadrature stops on an absolute error, so a tail of 1e-71 would pass at its first
    # step: the integrand is taken relative to its peak, and scaled back.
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


def chi2_cdf(x, k):
    return mp.gammainc(mp.mpf(k) / 2, 0, x / 2, regularized=True)


def chi2_sf(x, k):
    return mp.gammainc(mp.mpf(k) / 2, x / 2, mp.inf, regularized=True)


@functools.lru_cache(maxsize=None)
def point(kind, a, k1, k2=None):
    """The quantiles behind the variance tests and one-way ANOVA, worked out once each."""
    a = mp.mpf(a)
    if kind == 'chi2-upper':
        return quantile(lambda x: chi2_sf(x, k1), a, False)
    if kind == 'chi2-lower':
        return quantile(lambda x: chi2_cdf(x, k1), a, True)
    if kind == 'f-upper':
        return quantile(lambda x: f_sf(x, k1, k2), a, False)
    return quantile(lambda x: f_cdf(x, k1, k2), a, True)


def quantile(tail, a, rising):
    """The x > 0 where tail(x) = a, tail rising or falling with x."""
    lo, hi = mp.mpf(0), mp.mpf(1)
    while (tail(hi) < a) if rising else (tail(hi) > a):
        hi *= 2
    for _ in range(250):
        mid = (lo + hi) / 2
        if (tail(mid) < a) if rising else (tail(mid) > a):
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def f_cdf(x, d1, d2):
    return mp.betainc(mp.mpf(d1) / 2, mp.mpf(d2) / 2, 0, d1 * x / (d1 * x + d2), regularized=True)


def f_sf(x, d1, d2):
    return mp.betainc(mp.mpf(d1) / 2, mp.mpf(d2) / 2, d1 * x / (d1 * x + d2), 1, regularized=True)


def ncf_sf(x, d1, d2, lam):
    y = d1 * x / (d1 * x + d2)
    mu = mp.mpf(lam) / 2
    total, j = mp.mpf(0), 0
    mode = int(mu)
    for j in range(mode, mode + 100000):
        w = mp.exp(-mu + j * mp.log(mu) - mp.loggamma(j + 1)) if mu > 0 else mp.mpf(1 if j == 0 else 0)
        total += w * mp.betainc(mp.mpf(d1) / 2 + j, mp.mpf(d2) / 2, y, 1, regularized=True)
        if w < mp.mpf('1e-40') * max(total, mp.mpf('1e-300')):
            break
    for j in range(mode - 1, -1, -1):
        w = mp.exp(-mu + j * mp.log(mu) - mp.loggamma(j + 1))
        total += w * mp.betainc(mp.mpf(d1) / 2 + j, mp.mpf(d2) / 2, y, 1, regularized=True)
        if w < mp.mpf('1e-40') * total:
            break
    return total


def power(command, n, e, inp):
    alt = inp.get('alternative', 'greater')
    alpha = mp.mpf(inp['alpha'])
    a = alpha / 2 if alt == 'not-equal' else alpha
    n, e = mp.mpf(n), mp.mpf(e)

    def sides(upper, lower):
        if alt == 'greater':
            return upper()
        if alt == 'less':
            return lower()
        return upper() + lower()

    if command == 'one-z':
        lam, z = e * mp.sqrt(n) / inp['sigma'], z_upper(a)
        return sides(lambda: mp.ncdf(lam - z), lambda: mp.ncdf(-z - lam))
    if command in ('one-t', 'paired-t', 'two-t'):
        if command == 'two-t':
            nu, lam = 2 * n - 2, e * mp.sqrt(n / 2) / inp['sigma']
        else:
            nu, lam = n - 1, e * mp.sqrt(n) / inp['sigma']
        t = t_upper(a, nu)
        return sides(lambda: nct_tail(t, nu, lam, True), lambda: nct_tail(-t, nu, lam, False))
    if command == 'one-proportion':
        p0 = mp.mpf(inp['hypothesized'])
        s0, s1, z = mp.sqrt(p0 * (1 - p0) / n), mp.sqrt(e * (1 - e) / n), z_upper(a)
        return sides(lambda: mp.ncdf((e - p0 - z * s0) / s1), lambda: mp.ncdf((p0 - e - z * s0) / s1))
    if command == 'two-proportions':
        p2 = mp.mpf(inp['hypothesized'])
        pc = (e + p2) / 2
        sc = mp.sqrt(2 * pc * (1 - pc) / n)
        s = mp.sqrt(p2 * (1 - p2) / n + e * (1 - e) / n)
        d, z = e - p2, z_upper(a)
        return sides(lambda: mp.ncdf((d - z * sc) / s), lambda: mp.ncdf((-d - z * sc) / s))
    squared = inp.get('scale', 'stdev') == 'stdev'
    if command == 'one-variance':
        v, k = (e * e if squared else e), n - 1
        upper_point, lower_point = point('chi2-upper', a, k), point('chi2-lower', a, k)
        return sides(lambda: chi2_sf(upper_point / v, k), lambda: chi2_cdf(lower_point / v, k))
    if command == 'two-variances' and inp.get('method') == 'levene':
        rho = e if squared else mp.sqrt(e)
        c = mp.sqrt(mp.pi / 2 - 1)
        w = c * mp.sqrt((rho * rho + 1) / n)
        t = t_upper(a, 2 * n - 2)
        shift = (rho - 1) / w
        return sides(lambda: mp.ncdf(shift - t), lambda: mp.ncdf(-t - shift))
    if command == 'two-variances':
        v, k = (e * e if squared else e), n - 1
        upper_point, lower_point = point('f-upper', a, k, k), point('f-lower', a, k, k)
        return sides(lambda: f_sf(upper_point / v, k, k), lambda: f_cdf(lower_point / v, k, k))
    if command == 'one-way':
        k, sigma = mp.mpf(inp['levels']), mp.mpf(inp['sigma'])
        d1, d2 = k - 1, k * (n - 1)
        lam = n * e * e / (2 * sigma * sigma)
        return ncf_sf(point('f-upper', alpha, d1, d2), d1, d2, lam)
    raise ValueError(command)


def least(command):
    return 1 if command in ('one-z', 'one-proportion', 'two-proportions') else 2


def null(command, inp):
    if command in ('one-proportion', 'two-proportions'):
        return mp.mpf(inp['hypothesized'])
    if command in ('one-variance', 'two-variances'):
        return mp.mpf(1)
    return mp.mpf(0)


def size(command, e, target, inp):
    reaches = lambda n: power(command, n, e, inp) >= target
    low = least(command)
    if reaches(low):
        return low
    high = low
    while True:
        high = min(2 * high, 10 ** 9)
        if reaches(high):
            break
        if high >= 10 ** 9:
            return None
        low = high
    while high - low > 1:
        middle = (low + high) // 2
        if reaches(middle):
            high = middle
        else:
            low = middle
    return high


def effect_on(command, n, target, inp, upward):
    """Where the power is the target on one side of the null value, by bisection; None if not reached."""
    g = lambda e: power(command, n, e, inp) - target
    near = null(command, inp)
    if command in ('one-proportion', 'two-proportions'):
        far = mp.mpf(1) - mp.mpf(2) ** -60 if upward else mp.mpf(2) ** -60
    elif command in ('one-variance', 'two-variances'):
        far = mp.mpf(2) if upward else mp.mpf('0.5')
        for _ in range(60):
            if g(far) > 0:
                break
            far = far * 2 if upward else far / 2
    else:
        far = mp.mpf(inp['sigma']) * (1 if upward else -1)
        for _ in range(60):
            if g(far) > 0:
                break
            far *= 2
    if not (g(near) < 0 and g(far) > 0):
        return None
    # The Illinois method within the bracket, to 25 digits.
    lo, hi, glo, ghi = near, far, g(near), g(far)
    side = 0
    for _ in range(200):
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


def effects(command, n, target, inp):
    alt = inp.get('alternative', 'greater')
    if command == 'one-way':
        alt = 'greater'
    both = command in ('one-proportion', 'two-proportions', 'one-variance', 'two-variances')
    if alt == 'less':
        return [effect_on(command, n, target, inp, False)]
    if alt == 'not-equal' and both:
        found = [e for e in (effect_on(command, n, target, inp, False), effect_on(command, n, target, inp, True)) if e is not None]
        return found or [None]
    return [effect_on(command, n, target, inp, True)]


def num(x):
    return None if x is None else f(x)


def case(label, command, inp):
    rows = []
    if not inp['powers']:
        for n in inp['sizes']:
            for e in inp['effects']:
                rows.append({'size': n, 'effect': e, 'target': None, 'power': f(power(command, n, e, inp))})
    elif not inp['sizes']:
        for e in inp['effects']:
            for target in inp['powers']:
                n = size(command, e, target, inp)
                rows.append({'size': n, 'effect': e, 'target': target, 'power': None if n is None else f(power(command, n, e, inp))})
    else:
        for n in inp['sizes']:
            for target in inp['powers']:
                for e in effects(command, n, target, inp):
                    rows.append({'size': n, 'effect': num(e), 'target': None, 'power': target})
    CASES.append({'label': label, 'command': command, 'input': inp, 'rows': rows})
    return rows


def given(sizes=(), effects=(), powers=(), **rest):
    inp = {'sizes': list(sizes), 'effects': list(effects), 'powers': list(powers)}
    inp.update(rest)
    return inp


# Cohen's 2-sample t: d = 0.5 needs 64 in each sample for power 0.80.
rows = case('Cohen, 2-sample t, d = 0.5', 'two-t', given(effects=[0.5], powers=[0.8], sigma=1, alternative='not-equal', alpha=0.05))
assert rows[0]['size'] == 64, rows
assert 0.80 < rows[0]['power'] < 0.81, rows

for alt in ['not-equal', 'greater', 'less']:
    sign = -1 if alt == 'less' else 1
    for command in ['one-z', 'one-t', 'paired-t', 'two-t']:
        case(f'{command}, power, {alt}', command, given(sizes=[5, 20, 60], effects=[sign * 0.5, sign * 1.5], sigma=2, alternative=alt, alpha=0.05))
        case(f'{command}, size, {alt}', command, given(effects=[sign * 1, sign * 0.25], powers=[0.8, 0.95], sigma=2, alternative=alt, alpha=0.05))
        case(f'{command}, effect, {alt}', command, given(sizes=[10, 40], powers=[0.5, 0.9], sigma=2, alternative=alt, alpha=0.1))
    for command, p in [('one-proportion', 0.3), ('two-proportions', 0.1)]:
        up, down = (0.45, 0.2) if command == 'one-proportion' else (0.18, 0.05)
        comparisons = [down] if alt == 'less' else [up] if alt == 'greater' else [down, up]
        case(f'{command}, power, {alt}', command, given(sizes=[30, 200], effects=comparisons, hypothesized=p, alternative=alt, alpha=0.05))
        case(f'{command}, size, {alt}', command, given(effects=comparisons, powers=[0.8, 0.9], hypothesized=p, alternative=alt, alpha=0.05))
        case(f'{command}, effect, {alt}', command, given(sizes=[50, 500], powers=[0.8], hypothesized=p, alternative=alt, alpha=0.01))
    ratios = [0.6] if alt == 'less' else [1.5] if alt == 'greater' else [0.6, 1.5]
    for command, extra in [('one-variance', {}), ('two-variances', {'method': 'f'}), ('two-variances', {'method': 'levene'})]:
        name = f"{command}{', ' + extra['method'] if extra else ''}"
        for scale in ['stdev', 'variance']:
            case(f'{name}, power, {alt}, {scale}', command, given(sizes=[10, 50], effects=ratios, scale=scale, alternative=alt, alpha=0.05, **extra))
        case(f'{name}, size, {alt}', command, given(effects=ratios, powers=[0.8], scale='stdev', alternative=alt, alpha=0.05, **extra))
        case(f'{name}, effect, {alt}', command, given(sizes=[20, 100], powers=[0.9], scale='variance', alternative=alt, alpha=0.05, **extra))

# One-way ANOVA: Cohen's f = 0.25 with three levels is a largest difference of 0.25·√6 σ.
rows = case('One-way, f = 0.25, three levels', 'one-way', given(effects=[f(mp.mpf('0.25') * mp.sqrt(6))], powers=[0.8], levels=3, sigma=1, alpha=0.05))
assert rows[0]['size'] == 53, rows
case('One-way, power', 'one-way', given(sizes=[5, 20], effects=[1, 2.5], levels=4, sigma=1.5, alpha=0.05))
case('One-way, effect', 'one-way', given(sizes=[6, 30], powers=[0.8, 0.95], levels=5, sigma=2, alpha=0.01))
case('One-way, size, many levels', 'one-way', given(effects=[0.5], powers=[0.9], levels=12, sigma=1, alpha=0.05))

# Far reaches: tiny powers on the wrong side, a power near 1, huge samples, and what no size reaches.
case('1-sample t, the wrong side', 'one-t', given(sizes=[30], effects=[-3], sigma=1, alternative='greater', alpha=0.05))
case('1-sample Z, a large sample', 'one-z', given(sizes=[1000000], effects=[0.001, 0.01], sigma=1, alternative='not-equal', alpha=0.05))
case('2-sample t, a large sample', 'two-t', given(sizes=[100000], effects=[0.01], sigma=1, alternative='not-equal', alpha=0.05))
case('1-sample Z, no difference to find', 'one-z', given(effects=[0], powers=[0.8], sigma=1, alternative='not-equal', alpha=0.05))
case('1 proportion, a target out of reach', 'one-proportion', given(sizes=[5], powers=[0.999], hypothesized=0.5, alternative='greater', alpha=0.05))
case('1-sample t, three values and a huge effect', 'one-t', given(sizes=[3], effects=[-40], sigma=1, alternative='not-equal', alpha=0.001))
case('1-sample t, two values, the effect for power 0.999', 'one-t', given(sizes=[2], powers=[0.999], sigma=1, alternative='not-equal', alpha=0.05))
case('2-sample t, two a group, the effect for power 0.9999', 'two-t', given(sizes=[2], powers=[0.9999], sigma=1000000, alternative='not-equal', alpha=0.000001))
case('One-way, a large sample', 'one-way', given(sizes=[2000], effects=[0.1], levels=3, sigma=1, alpha=0.05))

DISTRIBUTIONS = {'nct': [], 'ncf': []}
for t, nu, lam in [(2, 10, 1.5), (-2, 10, 1.5), (1.5, 1, 0.5), (3, 4, -2), (40, 5, 2), (-1, 1000000, 0.3), (2.5, 30, 12), (0.5, 2, 6),
                   # Few degrees of freedom and a large λ, where Φ is a step narrower than the scale's spread.
                   (22.327, 2, 50), (318.31, 1, 100), (318.31, 1, 30), (10.215, 3, 30), (31.821, 1, 20), (-22.327, 2, -50)]:
    DISTRIBUTIONS['nct'].append({'t': t, 'nu': nu, 'lambda': lam, 'sf': f(nct_tail(t, nu, lam, True)), 'cdf': f(nct_tail(t, nu, lam, False))})
for x, d1, d2, lam in [(3, 2, 12, 0), (3, 2, 12, 5), (1.5, 4, 40, 30), (8, 1, 3, 0.5), (2, 9, 990, 400), (50, 3, 20, 1)]:
    DISTRIBUTIONS['ncf'].append({'f': x, 'd1': d1, 'd2': d2, 'lambda': lam, 'sf': f(ncf_sf(mp.mpf(x), d1, d2, lam))})

json.dump({'cases': CASES, 'distributions': DISTRIBUTIONS}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
