"""
Reference values for StatLab's Stat › ANOVA › Test for equal variances
(crates/statlab-engine/src/equal_variances.rs).

Each case is worked out from the methods common quality software's help documents, with
mpmath at 40 significant digits (60 inside the normal range's tail):

- Each level's standard deviation with a Bonferroni confidence interval, each
  at level 1 − α/k: Bonett's (2006) interval, exp(ln(c·S²) ± c·z·se) for the
  variance with z the upper α/(2k) point of the normal, c = n/(n − z) and
  se = √((γ̂ − (n − 3)/n)/(n − 1)), γ̂ = n·Σ(y − m)⁴/((n − 1)S²)² about the
  trimmed mean m (trimmed by 1/(2√(n − 4)) of the values at each end); or,
  for normal data, the chi-square interval.
- The multiple comparisons test of Banga and Fox (2013), "On Bonett's robust
  confidence interval for a ratio of standard deviations" and the white
  paper that describes the method: for each pair the pooled
  kurtosis γ̂ᵢⱼ = (nᵢ + nⱼ)(Σ(yᵢ − mᵢ)⁴ + Σ(yⱼ − mⱼ)⁴)/((nᵢ − 1)Sᵢ² + (nⱼ − 1)Sⱼ²)²
  and bᵢⱼ = √((γ̂ᵢⱼ − rᵢ)/(nᵢ − 1) + (γ̂ᵢⱼ − rⱼ)/(nⱼ − 1)), rᵢ = (nᵢ − 3)/nᵢ;
  the Vᵢ that best fit Vᵢ + Vⱼ ≈ bᵢⱼ (Hochberg, Weiss and Hart, 1982),
  Vᵢ = ((k − 1)Σⱼ bᵢⱼ − Σⱼ<ₗ bⱼₗ)/((k − 1)(k − 2)), or for two levels
  Vᵢ = bᵢ/(b₁ + b₂)·√(b₁² + b₂²) with bᵢ = √((γ̂₁₂ − rᵢ)/(nᵢ − 1)); each
  level's interval Sᵢ√cᵢ·exp(± z·Vᵢ/2) with z = q/√2, q the upper α point
  of the range of k standard normal values (z the upper α/2 point of the
  normal for two levels), cᵢ = nᵢ/(nᵢ − z); and the p-value, the smallest
  over the pairs of P(Q > |z₀|√2) with z₀ = (ln Sᵢ² − ln Sⱼ²)/(Vᵢ + Vⱼ) for
  equal sizes, or of P(Q > z√2) at the smallest root z of
  L(z) = ln(nᵢ/nⱼ) + ln((nⱼ − z)/(nᵢ − z)) − z(Vᵢ + Vⱼ) + ln(Sᵢ²/Sⱼ²) and of
  its mirror (none: P = 0), Q the range of k standard normal values. The
  printed formulas of the white paper and of the help that follows it write the
  intervals as exp(± z·Vᵢ), but on the scale of the variance, which their
  own numbers show: the oven example's (0.896, 2.378), (1.072, 2.760) and
  (4.366, 12.787) come from exp(± z·Vᵢ/2) on the scale of σ, and only then
  do two intervals fail to overlap exactly when the test rejects, which
  this script checks on every case.
- Levene's test as Brown and Forsythe (1974) modified it: the one-way ANOVA
  F test of the absolute deviations from each level's median.
- For normal data, Bartlett's test (χ² on k − 1 degrees of freedom), or the
  F test of S₁²/S₂² for two levels.

The published examples are checked against the values their sources print:

- The oven temperatures of the white paper (from Ott and Longnecker, An
  Introduction to Statistical Methods and Data Analysis): the MC intervals
  (0.896, 2.378), (1.072, 2.760), (4.366, 12.787) and the p-values 0.001 of
  the MC test and 0.002 of Levene's.
- NIST/SEMATECH e-Handbook of Statistical Methods, sections 1.3.5.7 and
  1.3.5.10, the gear diameters GEAR.DAT in 10 batches: Bartlett's
  T = 20.78580 on 9 degrees of freedom, and Levene's test with medians,
  W = 1.705910 on 9 and 90 (to the 5 significant digits of Dataplot's
  single precision).
- StatLab's Learn article on the test for equal variances, four filling
  heads: Bartlett's 12.51 (p 0.006) and Brown–Forsythe's F = 6.14 (p 0.002).

Each case is checked against SciPy where SciPy has the method (levene with
center='median', bartlett).

The output is src/analyses/references/equal-variances.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/equalVariances.py > src/analyses/references/equal-variances.json
"""
import json, math, sys
from pathlib import Path
import mpmath as mp
from scipy import stats

mp.mp.dps = 40
ROOT = Path(__file__).resolve().parents[2]


def handbook(name, skip, column, where=None):
    """A column of an e-Handbook data file after its description, optionally where another column has a value."""
    rows = [line.split() for line in (ROOT / 'src/analyses/references/nist' / name).read_text().splitlines()[skip:]]
    rows = [row for row in rows if len(row) > column]
    return [float(row[column]) for row in rows if where is None or float(row[where[0]]) == where[1]]


OVENS = [
    [1670.87, 1670.88, 1671.51, 1672.01, 1669.63, 1670.95, 1668.70, 1671.86, 1669.12, 1672.52],
    [1669.16, 1669.60, 1669.76, 1669.18, 1671.92, 1669.69, 1669.45, 1669.35, 1671.89, 1673.45],
    [1673.08, 1672.75, 1675.14, 1674.94, 1671.33, 1660.38, 1679.94, 1660.51, 1668.78, 1664.32],
]
GEARS = [handbook('GEAR.DAT', 25, 0, (1, batch)) for batch in range(1, 11)]
HEADS = [
    [501.3, 501.9, 498.5, 500.4, 501.3, 501.6, 501.0, 501.7, 500.7, 500.9],
    [500.7, 499.5, 499.7, 500.8, 500.0, 501.6, 501.7, 502.1, 500.5, 501.7],
    [498.9, 499.0, 500.6, 501.0, 497.6, 497.4, 501.1, 498.9, 502.7, 501.2],
    [500.8, 500.7, 501.3, 500.4, 501.4, 500.1, 500.3, 499.9, 501.0, 500.5],
]
# Made up for the tests: unequal sizes, a missing value, small levels, a spread far apart.
UNEVEN = [
    [10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4, 11.3, 9.1],
    [9.6, 9.9, 9.4, 9.8, 10.0, 9.7, 9.95],
    [10.8, 8.9, 11.6, 9.2, 10.9, 8.4, 11.9, 9.6, 10.3, 8.8, 11.1, 9.9],
    [10.05, 10.1, 9.9, 10.0, 10.2, 9.95],
]
PAIR_EVEN = [[4.1, 5.3, 3.8, 4.9, 5.6, 4.4, 5.0, 4.7], [4.6, 4.8, 4.5, 4.9, 4.7, 4.4, 4.8, 4.6]]
PAIR_UNEVEN = [[12.0, 15.5, 9.8, 14.1, 11.2, 16.3, 10.4], [12.9, 13.1, 12.6, 13.4, 12.8, 13.0, 13.2, 12.7, 13.3, 12.5, 13.05]]
SMALL = [[1.0, 2.0, 4.0], [3.0, 3.5], [2.0, 6.0, 7.0, 9.5]]
FAR = [[100.0 + 0.01 * v for v in range(-4, 5)], [100.0 + 3.0 * v for v in (-4, 1, -2, 3, 0, 2, -1, 4, -3)],
       [100.0 + 0.5 * v for v in (2, -1, 0, 3, -3, 1, -2, 4)]]
# Fourteen values against eight that vary in their ninth decimal: one variance about 10¹⁸ times the
# other, so Bonett's root for the larger level against the smaller lies within 10⁻¹⁶ of 8 and the
# p-value is that of z = 8, about 1.2e-15.
VAST_WIDE = [1.2, 3.4, 2.2, 5.1, 4.0, 2.7, 3.3, 1.9, 1.2, 3.4, 2.2, 5.1, 4.0, 2.7]
VAST_NARROW = [7.000000001, 6.999999998, 7.000000002, 7.0, 6.999999999, 7.000000003, 6.999999997, 7.000000001]
VAST_PAIR = [VAST_WIDE, VAST_NARROW]
VAST = [VAST_WIDE, VAST_NARROW, [2.0, 2.5, 1.5, 3.0, 2.2, 1.8, 2.6, 2.4, 1.9, 2.1]]

CASES = []


def number(x):
    """A finite mpf as the nearest double; None for no value."""
    if x is None:
        return None
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def present(xs):
    return [mp.mpf(x) for x in xs if x is not None and not math.isnan(x)]


def mean(xs):
    return mp.fsum(xs) / len(xs)


def variance(xs):
    m = mean(xs)
    return mp.fsum((x - m) ** 2 for x in xs) / (len(xs) - 1)


def median(xs):
    s = sorted(xs)
    k = len(s)
    return s[k // 2] if k % 2 else (s[k // 2 - 1] + s[k // 2]) / 2


def trimmed_mean(xs):
    """The mean trimmed of g = n/(2√(n − 4)) values at each end, with the fraction of the last one; the
    plain mean for 5 values or fewer."""
    n, s = len(xs), sorted(xs)
    if n <= 5:
        return mean(s)
    g = mp.mpf(n) / (2 * mp.sqrt(n - 4))
    k = int(mp.floor(g))
    f = g - k
    last = n - k - 1
    return (mp.fsum(s[k + 1:last]) + (1 - f) * (s[k] + s[last])) / (n - 2 * g)


def fourth_moment(xs):
    m = trimmed_mean(xs)
    return mp.fsum((x - m) ** 4 for x in xs)


def normal_isf(p):
    return -mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)


def range_sf(w, k):
    """P(Q > w) for the range Q of k standard normal values."""
    w = mp.mpf(w)
    if w <= 0:
        return mp.mpf(1)
    if k == 2:
        return mp.erfc(w / 2)
    with mp.workdps(60):
        cdf = k * mp.quad(lambda z: mp.npdf(z) * (mp.ncdf(z + w) - mp.ncdf(z)) ** (k - 1), [-mp.inf, -w / 2 - 4, -w / 2, -w / 2 + 4, mp.inf])
        return +(1 - cdf)


def range_isf(alpha, k):
    """q with P(Q > q) = alpha."""
    if k == 2:
        return mp.sqrt(2) * normal_isf(mp.mpf(alpha) / 2)
    return mp.findroot(lambda w: range_sf(w, k) - alpha, mp.sqrt(2) * normal_isf(mp.mpf(alpha) / (k * (k - 1))))


def bisect(f, a, b):
    """A root of f between a and b, where f changes sign."""
    fa = f(a)
    for _ in range(400):
        m = (a + b) / 2
        fm = f(m)
        if fm == 0 or abs(b - a) <= mp.mpf(10) ** -(mp.mp.dps - 4) * max(1, abs(m)):
            return m
        if (fm < 0) == (fa < 0):
            a, fa = m, fm
        else:
            b = m
    return (a + b) / 2


def smallest_root(na, nb, va, vb, se):
    """The smallest root of L(z) = ln(na/nb) + ln((nb − z)/(na − z)) − z·se + ln(va/vb); None for no root."""
    if na == nb:
        return (mp.log(va) - mp.log(vb)) / se
    na, nb = mp.mpf(na), mp.mpf(nb)
    L = lambda z: mp.log(na / nb) + mp.log((nb - z) / (na - z)) - z * se + mp.log(va / vb)
    if na < nb:
        high = (na + nb - mp.sqrt((na - nb) * (na - nb - 4 / se))) / 2
        if L(high) > 0:
            return None
        low = high - 1
        while L(low) <= 0:
            low = high - 2 * (high - low)
        return bisect(L, low, high)
    return falling_root(na, nb, mp.log(na / nb) + mp.log(va / vb), se)


def falling_root(na, nb, shift, se):
    """With na > nb, L's one root below nb, solved in u = ln(nb − z), in which L rises, so that a
    root as close to nb as one variance 10³⁰ times the other puts it keeps its digits."""
    L = lambda u: shift + u - mp.log(na - nb + mp.exp(u)) - (nb - mp.exp(u)) * se
    low = high = mp.log(nb)
    step = 1
    if L(low) > 0:
        while L(low) > 0:
            low -= step
            step *= 2
    else:
        while L(high) <= 0:
            high += step
            step *= 2
    return nb - mp.exp(bisect(L, low, high))


def bonett_interval(xs, gamma):
    n = mp.mpf(len(xs))
    s2 = variance(xs)
    z = normal_isf(gamma)
    if n <= z or s2 == 0:
        return None, None
    kurtosis = n * fourth_moment(xs) / ((n - 1) * s2) ** 2
    se = mp.sqrt((kurtosis - (n - 3) / n) / (n - 1))
    c = n / (n - z)
    return mp.sqrt(c * s2 * mp.exp(-c * z * se)), mp.sqrt(c * s2 * mp.exp(c * z * se))


def chi2_quantile(p, df):
    """x with P(χ² ≤ x) = p."""
    f = lambda x: mp.gammainc(mp.mpf(df) / 2, 0, x / 2, regularized=True) - p
    return bisect(f, mp.mpf(0), mp.mpf(df) * 100 + 1000)


def chi_square_interval(xs, gamma):
    df = len(xs) - 1
    s2 = variance(xs)
    return mp.sqrt(df * s2 / chi2_quantile(1 - gamma, df)), mp.sqrt(df * s2 / chi2_quantile(gamma, df))


def f_sf(x, d1, d2):
    """P(F > x) for the F distribution with d1 and d2 degrees of freedom."""
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d2 + d1 * x), regularized=True)


def one_way_f(groups):
    """The one-way ANOVA F statistic of the groups and its p-value; None when nothing varies."""
    k, N = len(groups), sum(len(g) for g in groups)
    grand = mp.fsum(v for g in groups for v in g) / N
    between = mp.fsum(len(g) * (mean(g) - grand) ** 2 for g in groups)
    within = mp.fsum((v - mean(g)) ** 2 for g in groups for v in g)
    if within == 0:
        return None, None
    F = (between / (k - 1)) / (within / (N - k))
    return F, f_sf(F, k - 1, N - k)


def equal_variances(raw, level, normal):
    """Each level's N, standard deviation, Bonferroni interval and multiple comparison interval, and
    the tests, as the engine gives them."""
    data = [present(level) for level in raw]
    used = [i for i, xs in enumerate(data) if len(xs) > 0]
    k = len(used)
    alpha = 1 - mp.mpf(level)
    gamma = alpha / (2 * k)
    rows = []
    for xs in data:
        n = len(xs)
        if n == 0:
            rows.append({'N': 0, 'StDev': None, 'lower': None, 'upper': None, 'mcLower': None, 'mcUpper': None})
            continue
        lower, upper = chi_square_interval(xs, gamma) if normal else bonett_interval(xs, gamma)
        rows.append({'N': n, 'StDev': number(mp.sqrt(variance(xs))), 'lower': number(lower), 'upper': number(upper),
                     'mcLower': None, 'mcUpper': None})
    groups = [data[i] for i in used]
    s2 = [variance(xs) for xs in groups]
    ns = [len(xs) for xs in groups]
    N = sum(ns)
    result = {'levels': rows, 'mc': None, 'bartlett': None, 'f': None}
    # Levene's test with medians: the one-way ANOVA of |y − median|.
    deviations = [[abs(v - median(xs)) for v in xs] for xs in groups]
    F, p = one_way_f(deviations)
    result['levene'] = {'statistic': number(F), 'DF': [k - 1, N - k], 'p': number(p)}
    if normal:
        if any(v == 0 for v in s2):
            pass
        elif k == 2:
            F = s2[0] / s2[1]
            upper = f_sf(F, ns[0] - 1, ns[1] - 1)
            result['f'] = {'statistic': number(F), 'DF': [ns[0] - 1, ns[1] - 1], 'p': number(min(2 * min(upper, 1 - upper), 1))}
        else:
            v = [n - 1 for n in ns]
            pooled = mp.fsum(vi * si for vi, si in zip(v, s2)) / sum(v)
            B = (sum(v) * mp.log(pooled) - mp.fsum(vi * mp.log(si) for vi, si in zip(v, s2))) / \
                (1 + (mp.fsum(mp.mpf(1) / vi for vi in v) - mp.mpf(1) / sum(v)) / (3 * (k - 1)))
            result['bartlett'] = {'statistic': number(B), 'DF': k - 1,
                                  'p': number(mp.gammainc(mp.mpf(k - 1) / 2, B / 2, mp.inf, regularized=True))}
        return result
    if any(v == 0 for v in s2):
        return result
    q4 = [fourth_moment(xs) for xs in groups]
    r = [mp.mpf(n - 3) / n for n in ns]

    def pooled_kurtosis(i, j):
        return (ns[i] + ns[j]) * (q4[i] + q4[j]) / ((ns[i] - 1) * s2[i] + (ns[j] - 1) * s2[j]) ** 2

    if k == 2:
        g = pooled_kurtosis(0, 1)
        b = [mp.sqrt((g - r[i]) / (ns[i] - 1)) for i in range(2)]
        V = [b[i] / (b[0] + b[1]) * mp.sqrt(b[0] ** 2 + b[1] ** 2) for i in range(2)]
        z = normal_isf(alpha / 2)
    else:
        b = [[mp.sqrt((pooled_kurtosis(i, j) - r[i]) / (ns[i] - 1) + (pooled_kurtosis(i, j) - r[j]) / (ns[j] - 1)) if i != j else 0
              for j in range(k)] for i in range(k)]
        total = mp.fsum(b[j][l] for j in range(k) for l in range(j + 1, k))
        V = [((k - 1) * mp.fsum(b[i][j] for j in range(k) if j != i) - total) / ((k - 1) * (k - 2)) for i in range(k)]
        z = range_isf(alpha, k) / mp.sqrt(2)
    intervals = []
    for a, i in enumerate(used):
        n = ns[a]
        if n > z and V[a] > 0:
            c = n / (n - z)
            centre = mp.sqrt(c * s2[a])
            rows[i]['mcLower'], rows[i]['mcUpper'] = number(centre * mp.exp(-z * V[a] / 2)), number(centre * mp.exp(z * V[a] / 2))
            intervals.append((centre * mp.exp(-z * V[a] / 2), centre * mp.exp(z * V[a] / 2)))
        else:
            intervals.append(None)
    ps = []
    for a in range(k):
        for c in range(a + 1, k):
            se = V[a] + V[c]
            if not se > 0:
                continue
            tail = lambda root: mp.mpf(0) if root is None else range_sf(root * mp.sqrt(2), k)
            if ns[a] == ns[c]:
                z0 = abs(smallest_root(ns[a], ns[c], s2[a], s2[c], se))
                ps.append(range_sf(z0 * mp.sqrt(2), k))
            else:
                ps.append(min(tail(smallest_root(ns[a], ns[c], s2[a], s2[c], se)), tail(smallest_root(ns[c], ns[a], s2[c], s2[a], se))))
    p = min(ps) if ps else None
    result['mc'] = {'p': number(p)}
    # The test rejects exactly when two intervals do not overlap.
    if p is not None and all(intervals) and abs(p - alpha) > mp.mpf(10) ** -12:
        apart = any(intervals[a][1] < intervals[c][0] or intervals[c][1] < intervals[a][0] for a in range(k) for c in range(a + 1, k))
        assert apart == (p < alpha), (raw, p, intervals)
    return result


def case(name, input, expected):
    CASES.append({'name': name, 'input': input, 'expected': expected})
    return expected


def printed(value, shown, places, slack=0.0):
    """Whether a value rounds to one a source prints to `places` decimals, within `slack` of it."""
    return abs(value - shown) <= 10 ** -places / 2 * (1 + 1e-9) + slack


def scipy_checks(raw, result, normal):
    groups = [[x for x in level if x is not None] for level in raw if any(x is not None for x in level)]
    levene = stats.levene(*groups, center='median')
    assert math.isclose(result['levene']['statistic'], levene.statistic, rel_tol=1e-11), (result['levene'], levene)
    assert math.isclose(result['levene']['p'], levene.pvalue, rel_tol=1e-9), (result['levene'], levene)
    if normal and len(groups) > 2:
        bartlett = stats.bartlett(*groups)
        assert math.isclose(result['bartlett']['statistic'], bartlett.statistic, rel_tol=1e-11), (result['bartlett'], bartlett)
        assert math.isclose(result['bartlett']['p'], bartlett.pvalue, rel_tol=1e-9), (result['bartlett'], bartlett)


def run(name, dataset, level, normal):
    raw = DATASETS[dataset]
    result = case(name, {'levels': dataset, 'level': level, 'normal': normal}, equal_variances(raw, level, normal))
    scipy_checks(raw, result, normal)
    return result


DATASETS = {'ovens': OVENS, 'gears': GEARS, 'heads': HEADS, 'uneven': UNEVEN, 'pairEven': PAIR_EVEN, 'pairUneven': PAIR_UNEVEN,
            'small': SMALL, 'far': FAR, 'vastPair': VAST_PAIR, 'vast': VAST}

# The white paper's ovens: its MC intervals and p-values. Oven 1's upper end is 2.3774998, which the
# paper prints as 2.378: its q, from Barnard's 16-point quadrature, is a little larger than the exact
# one, enough to move a value 2e-7 from the rounding boundary.
ovens = run('Ovens, multiple comparisons', 'ovens', 0.95, False)
for row, (lo, hi) in zip(ovens['levels'], [(0.896, 2.378), (1.072, 2.760), (4.366, 12.787)]):
    assert printed(row['mcLower'], lo, 3, 1e-6) and printed(row['mcUpper'], hi, 3, 1e-6), row
assert printed(ovens['mc']['p'], 0.001, 3) and printed(ovens['levene']['p'], 0.002, 3), ovens
run('Ovens, normal data', 'ovens', 0.95, True)
run('Ovens, 99% confidence', 'ovens', 0.99, False)

# The e-Handbook's gear diameters in 10 batches. It prints Bartlett's T = 20.78580 where the exact value
# (SciPy's too) is 20.785873, and Levene's W = 1.705910 where it is 1.7059177: both agree to 5
# significant digits, as Dataplot's single precision gives.
gears = run('Gear diameters, normal data', 'gears', 0.95, True)
assert gears['bartlett']['DF'] == 9 and printed(gears['bartlett']['statistic'], 20.786, 3), gears['bartlett']
assert gears['levene']['DF'] == [9, 90] and printed(gears['levene']['statistic'], 1.7059, 4), gears['levene']
run('Gear diameters, multiple comparisons', 'gears', 0.95, False)

# The Learn article's filling heads.
heads = run('Filling heads, normal data', 'heads', 0.95, True)
assert printed(heads['bartlett']['statistic'], 12.51, 2) and printed(heads['bartlett']['p'], 0.006, 3), heads['bartlett']
assert printed(heads['levene']['statistic'], 6.14, 2) and printed(heads['levene']['p'], 0.002, 3), heads['levene']
for row, (lo, hi) in zip(heads['levels'], [(0.61, 2.15), (0.57, 2.03), (1.08, 3.83), (0.31, 1.09)]):
    assert printed(row['lower'], lo, 2) and printed(row['upper'], hi, 2), row
run('Filling heads, multiple comparisons', 'heads', 0.95, False)
run('Filling heads, 90% confidence', 'heads', 0.9, False)

# Unequal sizes, two levels, small levels, spreads far apart.
run('Unequal sizes, multiple comparisons', 'uneven', 0.95, False)
run('Unequal sizes, normal data', 'uneven', 0.95, True)
run('Two levels of equal size', 'pairEven', 0.95, False)
run('Two levels of equal size, normal data', 'pairEven', 0.95, True)
pair = run('Two levels of unequal size', 'pairUneven', 0.95, False)
run('Two levels of unequal size, 80% confidence', 'pairUneven', 0.8, False)
run('Two levels of unequal size, normal data', 'pairUneven', 0.95, True)
small = run('Levels of two to four values', 'small', 0.95, False)
assert small['levels'][1]['lower'] is None and small['levels'][1]['mcLower'] is None, small
run('Levels of two to four values, normal data', 'small', 0.95, True)
far = run('Spreads far apart', 'far', 0.95, False)
assert far['mc']['p'] < 1e-6, far
run('Spreads far apart, normal data', 'far', 0.95, True)
vast = run('One spread 10⁹ times another, two levels', 'vastPair', 0.95, False)
assert 1e-15 < vast['mc']['p'] < 1.3e-15, vast['mc']
vast = run('One spread 10⁹ times another, three levels', 'vast', 0.95, False)
assert 0 < vast['mc']['p'] < 1e-14, vast['mc']

json.dump({'datasets': DATASETS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
