"""Reference values for the time-weighted control charts (P8a), worked out by mpmath at 40 digits.

The moving average, EWMA and CUSUM charts (Stat › Control Charts › Time-weighted charts) chart
subgroup means x̄ᵢ (individual values when every subgroup has one) against a target μ₀ (given, or
the mean of every value) and a standard deviation σ (given, or estimated: the pooled standard
deviation over c4(d + 1), d its degrees of freedom; Sbar, each subgroup's s/c4(n) weighted by
c4²/(1 − c4²); or, for individual values, the average moving range of two over d2(2) = 2/√π).

- Moving average of span w: Mᵢ, the mean of the last w subgroup means with values (fewer at the
  start), limits μ₀ ± L·σ·√(Σ 1/nⱼ)/wᵢ.
- EWMA of weight λ: zᵢ = λx̄ᵢ + (1 − λ)zᵢ₋₁ from z₀ = μ₀, limits μ₀ ± L·√Var(zᵢ) with
  Var(zᵢ) = λ²σ²/nᵢ + (1 − λ)²Var(zᵢ₋₁) from 0, the exact limits that widen from the start.
- Tabular CUSUM of reference value k and decision interval h (in standard deviations of a mean):
  Zᵢ = (x̄ᵢ − μ₀)/(σ/√nᵢ), Sᴴᵢ = max(0, Sᴴᵢ₋₁ + Zᵢ − k), Sᴸᵢ = max(0, Sᴸᵢ₋₁ − Zᵢ − k), drawn
  times σ/√n against ±h·σ/√n when every subgroup has n values, in standard deviations otherwise;
  at the first sum past h, the run since the sum was last 0 and the new mean
  μ₀ ± (K + Sᵢ/Nᵢ), K = k·σ/√n.

Published cases: Montgomery's 30 observations (Introduction to Statistical Quality Control, 6th
ed., Table 9.1: 20 from a mean of 10 and 10 from 11, σ = 1), whose tabular CUSUM with k = 0.5 and
h = 5 has C⁺₂₉ = 5.28 with N⁺ = 7, the first signal, and puts the new mean at 10.5 + 5.28/7 = 11.25
(section 9.1); its EWMA with λ = 0.1 and L = 2.7 (section 9.2) and its moving average of span 5
(section 9.3) on the same data; and the e-Handbook's EWMA of 20 points with λ = 0.3, μ₀ = 50 and
s = 2.0539 (section 6.3.2.4), whose statistics it prints to two decimals (50.60 … 51.99) and whose
limits tend to 52.5884 and 47.4115. Then seeded cases: subgroups of 5 with σ pooled and by Sbar,
unequal sizes (the CUSUM in standard deviations), missing values and an empty subgroup, individual
values by the moving range, a given target and σ, a weight of 1, values a billion off and near
1e±150.

The output is src/analyses/references/time-weighted.json. Run from the repository root:

    python3 scripts/references/timeWeighted.py > src/analyses/references/time-weighted.json
"""
import json, random
from mpmath import mp, mpf, sqrt, gamma, pi, fsum

mp.dps = 40

MONTGOMERY = [9.45, 7.99, 9.29, 11.66, 12.16, 10.18, 8.04, 11.46, 9.20, 10.34, 9.03, 11.47, 10.51, 9.40, 10.08,
              9.37, 10.62, 10.31, 8.52, 10.84, 10.90, 9.33, 12.29, 11.50, 10.60, 11.08, 10.38, 11.62, 11.31, 10.52]
NIST = [52.0, 47.0, 53.0, 49.3, 50.1, 47.0, 51.0, 50.1, 51.2, 50.5, 49.6, 47.6, 49.9, 51.3, 47.8, 51.2, 52.6, 52.4,
        53.6, 52.1]
NIST_EWMA = [50.60, 49.52, 50.56, 50.18, 50.16, 49.21, 49.75, 49.85, 50.26, 50.33, 50.11, 49.36, 49.52, 50.05, 49.38,
             49.92, 50.73, 51.23, 51.94, 51.99]


def c4(n):
    n = mpf(n)
    return sqrt(2 / (n - 1)) * gamma(n / 2) / gamma((n - 1) / 2)


def mean(values):
    return fsum(mpf(v) for v in values) / len(values)


def sigma_of(groups, method):
    groups = [[mpf(v) for v in g] for g in groups]
    if all(len(g) <= 1 for g in groups):
        ranges = [abs(groups[i][0] - groups[i - 1][0]) for i in range(1, len(groups)) if groups[i] and groups[i - 1]]
        return mean(ranges) / (2 / sqrt(pi))
    if method == 'pooled':
        dof = sum(len(g) - 1 for g in groups if len(g) >= 2)
        ss = fsum(fsum((v - mean(g)) ** 2 for v in g) for g in groups if len(g) >= 2)
        return sqrt(ss / dof) / c4(dof + 1)
    if method == 'sbar':
        terms, weights = [], []
        for g in groups:
            if len(g) < 2:
                continue
            c = c4(len(g))
            s = sqrt(fsum((v - mean(g)) ** 2 for v in g) / (len(g) - 1))
            hw = c * c / (1 - c * c)
            terms.append(hw * s / c)
            weights.append(hw)
        return fsum(terms) / fsum(weights)
    raise ValueError(method)


def chart(inp):
    groups = [[v for v in g if v is not None] for g in inp['subgroups']]
    sizes = [len(g) for g in groups]
    present = [i for i in range(len(groups)) if sizes[i] > 0]
    means = [mean(g) if g else None for g in groups]
    target = mpf(inp['target']) if inp['target'] is not None else mean([v for g in groups for v in g])
    sigma = mpf(inp['sigma']) if inp['sigma'] is not None else sigma_of([g for g in groups], inp['sigmaMethod'])
    count = len(groups)
    points, lower, upper = [None] * count, [None] * count, [None] * count
    out = {'chart': inp['chart'], 'target': target, 'sigma': sigma, 'sizes': sizes, 'means': means,
           'individuals': all(n <= 1 for n in sizes)}
    outside, outside_lower, lows = [], [], None
    standardized, upward, downward, center = False, None, None, target
    if inp['chart'] == 'moving-average':
        span, width = inp.get('span') or 3, mpf(inp.get('width') or 3)
        for p, i in enumerate(present):
            window = present[max(0, p - span + 1):p + 1]
            w = len(window)
            m = fsum(means[j] for j in window) / w
            spread = width * sigma * sqrt(fsum(mpf(1) / sizes[j] for j in window)) / w
            points[i], lower[i], upper[i] = m, target - spread, target + spread
    elif inp['chart'] == 'ewma':
        lam, width = mpf(inp.get('lambda') or 0.2), mpf(inp.get('width') or 3)
        z, var = target, mpf(0)
        for i in present:
            z = lam * means[i] + (1 - lam) * z
            var = lam * lam * sigma * sigma / sizes[i] + (1 - lam) ** 2 * var
            spread = width * sqrt(var)
            points[i], lower[i], upper[i] = z, target - spread, target + spread
    else:
        k, h = mpf(inp.get('k') if inp.get('k') is not None else 0.5), mpf(inp.get('h') or 4)
        standardized = any(sizes[i] != sizes[present[0]] for i in present)
        unit = mpf(1) if standardized else sigma / sqrt(sizes[present[0]])
        lows = [None] * count
        hi = lo = mpf(0)
        hr = lr = 0
        for p, i in enumerate(present):
            z = (means[i] - target) / (sigma / sqrt(sizes[i]))
            hi = max(mpf(0), hi + z - k)
            lo = max(mpf(0), lo - z - k)
            hr = hr + 1 if hi > 0 else 0
            lr = lr + 1 if lo > 0 else 0
            points[i], lows[i], lower[i], upper[i] = hi * unit, -lo * unit, -h * unit, h * unit
            if hi > h:
                outside.append(i)
                if upward is None:
                    upward = {'signal': i, 'start': present[p + 1 - hr],
                              'mean': None if standardized else target + (k * unit + hi * unit / hr)}
            if lo > h:
                outside_lower.append(i)
                if downward is None:
                    downward = {'signal': i, 'start': present[p + 1 - lr],
                                'mean': None if standardized else target - (k * unit + lo * unit / lr)}
        center = mpf(0)
    if inp['chart'] != 'cusum':
        outside = [i for i in present if points[i] > upper[i] or points[i] < lower[i]]
    out.update({'points': points, 'lowerPoints': lows, 'center': center, 'lower': lower, 'upper': upper,
                'outside': outside, 'outsideLower': outside_lower, 'standardized': standardized,
                'upward': upward, 'downward': downward})
    return out


def number(v):
    if v is None:
        return None
    if isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def case(name, chart_name, subgroups, **settings):
    inp = {'chart': chart_name, 'subgroups': subgroups, 'target': settings.pop('target', None),
           'sigma': settings.pop('sigma', None), 'sigmaMethod': settings.pop('sigmaMethod', 'pooled')}
    inp.update(settings)
    return {'name': name, 'input': inp, 'output': number(chart(inp))}


def singles(values):
    return [[v] for v in values]


CASES = []
m = singles(MONTGOMERY)
cusum = case("Montgomery's tabular CUSUM, k = 0.5, h = 5 (section 9.1)", 'cusum', m, target=10, sigma=1, k=0.5, h=5)
assert round(cusum['output']['points'][28], 2) == 5.28 and cusum['output']['upward']['signal'] == 28
assert cusum['output']['upward']['start'] == 22 and round(cusum['output']['upward']['mean'], 2) == 11.25
CASES.append(cusum)
CASES.append(case("Montgomery's EWMA, λ = 0.1, L = 2.7 (section 9.2)", 'ewma', m, target=10, sigma=1, **{'lambda': 0.1, 'width': 2.7}))
CASES.append(case("Montgomery's moving average of span 5 (section 9.3)", 'moving-average', m, target=10, sigma=1, span=5))
nist = case("The e-Handbook's EWMA, λ = 0.3 (section 6.3.2.4)", 'ewma', singles(NIST), target=50, sigma=2.0539, **{'lambda': 0.3})
assert [round(z, 2) for z in nist['output']['points']] == NIST_EWMA
assert round(nist['output']['upper'][-1], 4) == 52.5884 and round(nist['output']['lower'][-1], 4) == 47.4116
CASES.append(nist)
CASES.append(case("Montgomery's data, estimated target and σ by the moving range, CUSUM", 'cusum', m))

rng = random.Random(8)


def draw(count, size, mu=50.0, sd=2.0, shift_at=None, shift=0.0, digits=2):
    return [[round(rng.gauss(mu + (shift if shift_at is not None and i >= shift_at else 0.0), sd), digits) for _ in range(size)]
            for i in range(count)]


fives = draw(25, 5, shift_at=15, shift=1.5)
for name in ['moving-average', 'ewma', 'cusum']:
    CASES.append(case(f'Subgroups of 5, σ pooled, {name}', name, fives))
    CASES.append(case(f'Subgroups of 5, σ by Sbar, {name}', name, fives, sigmaMethod='sbar'))
uneven = [g[:3 + i % 3] for i, g in enumerate(draw(24, 5, shift_at=12, shift=-1.8))]
for name in ['moving-average', 'ewma', 'cusum']:
    CASES.append(case(f'Unequal subgroups, {name}', name, uneven, k=0.25, h=5))
gaps = draw(20, 4)
gaps[3][1] = None
gaps[7] = [None, None, None, None]
gaps[11][0] = None
for name in ['moving-average', 'ewma', 'cusum']:
    CASES.append(case(f'Missing values and an empty subgroup, {name}', name, gaps, span=4, **{'lambda': 0.3}))
ones = singles([v[0] for v in draw(40, 1, shift_at=25, shift=2.5)])
ones[10] = [None]
for name in ['moving-average', 'ewma', 'cusum']:
    CASES.append(case(f'Individual values with a gap, {name}', name, ones, span=6, width=2.5, **{'lambda': 0.05}))
CASES.append(case('A weight of 1 is the individual values', 'ewma', ones, target=50, sigma=2, **{'lambda': 1}))
CASES.append(case('A reference value of 0', 'cusum', fives, k=0, h=8))
far = [[v + 1e9 for v in g] for g in draw(15, 4, sd=0.01, digits=4)]
for name in ['moving-average', 'ewma', 'cusum']:
    CASES.append(case(f'Values a billion off, {name}', name, far))
for scale in (1e150, 1e-150):
    tiny = [[v * scale for v in g] for g in draw(12, 3)]
    for name in ['moving-average', 'ewma', 'cusum']:
        CASES.append(case(f'Values near {scale:g}, {name}', name, tiny))

print(json.dumps({'cases': CASES}, indent=1, ensure_ascii=False))
