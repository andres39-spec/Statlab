"""Reference values for the autocorrelation, partial autocorrelation and cross correlation functions
(P9, Stat › Time Series), worked out by mpmath at 40 digits from each double's exact value.

For a series x₁, …, xₙ (after lag-d differences xₜ − xₜ₋d when asked), with mean x̄:

- Autocorrelation: rₖ = Σₜ₌₁ⁿ⁻ᵏ (xₜ − x̄)(xₜ₊ₖ − x̄) / Σₜ₌₁ⁿ (xₜ − x̄)² (Box, Jenkins, Reinsel and Ljung,
  Time Series Analysis, 5th ed., section 2.1.4; the e-Handbook's section 1.3.5.12), its standard
  error by Bartlett's formula SEₖ = √((1 + 2·Σₘ₌₁ᵏ⁻¹ rₘ²)/n) (the same book, eq. 2.1.15), t = rₖ/SEₖ,
  the limits ±t(n − 1; 0.975)·SEₖ, as common quality software's methods page gives them, and
  Ljung and Box's Q = n(n + 2)·Σⱼ₌₁ᵏ rⱼ²/(n − j) (Biometrika 65, 1978) against chi-square on k
  degrees of freedom.
- Partial autocorrelation: φₖₖ by the Durbin-Levinson recursion on those rₖ (Box et al., section
  3.2.6, eq. 3.2.30), φₖₖ = (rₖ − Σⱼ φₖ₋₁,ⱼ rₖ₋ⱼ)/(1 − Σⱼ φₖ₋₁,ⱼ rⱼ), φₖⱼ = φₖ₋₁,ⱼ − φₖₖ φₖ₋₁,ₖ₋ⱼ, its
  standard error 1/√n (Quenouille), t = φₖₖ·√n and the limits ±t(n − 1; 0.975)/√n.
- Cross correlation of x and y (the same length): rₓᵧ(k) = cₓᵧ(k)/(sₓ·s_y), with
  cₓᵧ(k) = (1/n)·Σₜ (xₜ₊ₖ − x̄)(yₜ − ȳ) over the t where both exist and sₓ, s_y with n in the
  denominator (Box et al., section 12.1.1), so at lag k the first series at time t + k is paired
  with the second at time t: a peak at a negative lag means the first series leads, as R's `ccf`
  and common quality software's help example (upstream and downstream sediment) give it. Limits
  ±2/√n.
- The default number of lags: n/4 for up to 240 values, √n + 45 above (whole lags, at least 1),
  as common quality software takes them; for cross correlation √n + 10 each way. At most n/2 lags
  (each way for cross correlation) and at most 1,000, as the engine allows.

Published cases: the e-Handbook's autocorrelations of LEW.DAT (section 1.3.5.12, the beam
deflections, printed to two decimals for lags 1 to 49: −0.31, −0.74, 0.77, …), and the three Learn
articles' worked examples (the nickel bath's brightener, the curing oven's deviations, and the paint
booth's humidity against coating weight). Every case is also held to statsmodels' `acf`, `pacf`
(method 'ldbiased'), `ccf` (adjusted=False) and `acorr_ljungbox` within 1e-9 where its double
precision allows (not past 1e±100 or a billion off). Then seeded cases: an AR(1) and an AR(2)
series, white noise, differenced and seasonally differenced series, the fewest values (3), the
most lags (n/2), more than 240 values, values a billion off, near 1e±150 and near the largest double.

The output is src/analyses/references/correlogram.json. Run from the repository root:

    python3 scripts/references/correlogram.py > src/analyses/references/correlogram.json
"""
import json, math, random
from pathlib import Path

import numpy as np
from mpmath import mp, mpf, sqrt, fsum, gammainc, betainc, findroot

mp.dps = 40
ROOT = Path(__file__).resolve().parents[2]

BRIGHTENER = [4.16, 3.94, 3.98, 4.13, 4.10, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.00, 4.08, 3.93, 3.76, 3.54, 3.82,
              3.89, 4.10, 4.07, 3.96, 4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92,
              4.08, 3.95, 4.14, 4.02, 4.03, 3.92, 3.92, 3.95, 3.91, 3.85, 3.82, 3.77]
OVEN = [-0.3, -0.6, 0.7, 1.7, 1.6, 1.3, -0.1, -0.3, -1.6, 0.0, 0.9, 1.0, 1.0, 0.4, -0.4, 0.6, 0.9, -0.4, -0.4, -1.8, 0.2, 0.9, 0.8,
        2.5, 4.0, 2.5, 0.8, 0.6, 1.8, 1.2, 0.3, 0.9, 0.9, 1.1, 1.2, -0.7, -2.0, -4.1, -3.0, 0.7, 1.0, 1.8, 2.1, 0.9, -0.2, -0.6,
        -1.3, -1.1, -0.4, 0.8, 1.7, 0.4, 0.3, -0.7, -0.9, -0.1, 0.3, 0.2, 0.3, -0.4]
HUMIDITY = [56, 57, 54, 54, 53, 56, 56, 54, 52, 53, 54, 54, 58, 59, 49, 47, 51, 52, 55, 55, 62, 54, 54, 61, 59, 59, 55, 50, 54, 55,
            51, 51, 53, 52, 53, 55, 55, 53, 56, 58]
COATING = [41.3, 41.5, 41.1, 40.6, 42.5, 42.1, 42.8, 42.1, 40.7, 42.5, 43.8, 42.5, 41.9, 42.8, 41.1, 41.1, 43.9, 43.9, 43.3, 42.8,
           42.5, 42.1, 38.6, 41.6, 42.9, 40.3, 40.2, 40.6, 42.3, 44.0, 42.9, 42.2, 43.3, 43.2, 43.3, 41.7, 42.6, 42.0, 41.1, 42.9]
# The e-Handbook's autocorrelations of LEW.DAT, lags 1 to 49 (section 1.3.5.12).
LEW_ACF = [-0.31, -0.74, 0.77, 0.21, -0.90, 0.38, 0.63, -0.77, -0.12, 0.82, -0.40, -0.55, 0.73, 0.07, -0.76, 0.40, 0.48, -0.70,
           -0.03, 0.70, -0.41, -0.43, 0.67, 0.00, -0.66, 0.42, 0.39, -0.65, 0.03, 0.63, -0.42, -0.36, 0.64, -0.05, -0.60, 0.43,
           0.32, -0.64, 0.08, 0.58, -0.45, -0.28, 0.62, -0.10, -0.55, 0.45, 0.25, -0.61, 0.14]


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def most_lags(n):
    return min(n // 2, 1000)


def default_lags(n):
    return min(most_lags(n), max(1, n // 4 if n <= 240 else int(math.isqrt(n)) + 45))


def default_cross_lags(n):
    return min(most_lags(n), int(math.isqrt(n)) + 10)


def series(values, difference):
    """The values as exact mpf, after lag-d differences."""
    x = [mpf(v) for v in values]
    if difference:
        x = [x[t] - x[t - difference] for t in range(difference, len(x))]
    return x


def t_975(df):
    """t(df; 0.975): the root of the incomplete beta form of Student's upper tail."""
    df = mpf(df)
    tail = lambda t: betainc(df / 2, mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2 - mpf('0.025')
    return findroot(tail, mpf(2) if df > 2 else mpf(5), tol=mpf(10) ** -35)


def autocorrelations(x, lags):
    n = len(x)
    mean = fsum(x) / n
    d = [v - mean for v in x]
    total = fsum(v * v for v in d)
    return mean, [fsum(d[t] * d[t + k] for t in range(n - k)) / total for k in range(1, lags + 1)]


def acf_case(name, values, lags=None, difference=0):
    x = series(values, difference)
    n = len(x)
    k_max = lags if lags is not None else default_lags(n)
    mean, r = autocorrelations(x, k_max)
    crit = t_975(n - 1)
    rows, q, squares = [], mpf(0), mpf(0)
    for k in range(1, k_max + 1):
        se = sqrt((1 + 2 * squares) / n)
        squares += r[k - 1] ** 2
        q += r[k - 1] ** 2 / (n - k)
        lbq = n * (n + 2) * q
        rows.append({'lag': k, 'r': r[k - 1], 'se': se, 't': r[k - 1] / se, 'limit': crit * se, 'lbq': lbq, 'df': k,
                     'p': gammainc(mpf(k) / 2, lbq / 2, mp.inf, regularized=True)})
    inp = {'values': values, 'lags': lags, 'difference': difference}
    out = {'n': n, 'lags': k_max, 'difference': difference, 'mean': mean, 'tCritical': crit, 'rows': rows}
    return {'name': name, 'input': inp, 'output': number(out)}


def pacf_case(name, values, lags=None, difference=0):
    x = series(values, difference)
    n = len(x)
    k_max = lags if lags is not None else default_lags(n)
    mean, r = autocorrelations(x, k_max)
    crit = t_975(n - 1)
    phi_prev, rows = [], []
    for k in range(1, k_max + 1):
        top = r[k - 1] - fsum(phi_prev[j] * r[k - 2 - j] for j in range(k - 1))
        bottom = 1 - fsum(phi_prev[j] * r[j] for j in range(k - 1))
        kk = top / bottom
        phi_prev = [phi_prev[j] - kk * phi_prev[k - 2 - j] for j in range(k - 1)] + [kk]
        rows.append({'lag': k, 'phi': kk, 't': kk * sqrt(n)})
    inp = {'values': values, 'lags': lags, 'difference': difference}
    out = {'n': n, 'lags': k_max, 'difference': difference, 'mean': mean, 'tCritical': crit, 'se': 1 / sqrt(n),
           'limit': crit / sqrt(n), 'rows': rows}
    return {'name': name, 'input': inp, 'output': number(out)}


def ccf_case(name, xs, ys, lags=None, difference=0):
    x, y = series(xs, difference), series(ys, difference)
    n = len(x)
    k_max = lags if lags is not None else default_cross_lags(n)
    mx, my = fsum(x) / n, fsum(y) / n
    dx, dy = [v - mx for v in x], [v - my for v in y]
    sxy = sqrt(fsum(v * v for v in dx) * fsum(v * v for v in dy))
    rows = []
    for k in range(-k_max, k_max + 1):
        pairs = [(dx[t + k], dy[t]) for t in range(n) if 0 <= t + k < n]
        rows.append({'lag': k, 'r': fsum(a * b for a, b in pairs) / sxy})
    inp = {'x': xs, 'y': ys, 'lags': lags, 'difference': difference}
    out = {'n': n, 'lags': k_max, 'difference': difference, 'meanX': mx, 'meanY': my, 'limit': 2 / sqrt(n), 'rows': rows}
    return {'name': name, 'input': inp, 'output': number(out)}


def statsmodels_agree(case, kind):
    """The case against statsmodels in double precision, within 1e-9."""
    import warnings
    from statsmodels.tsa.stattools import acf, pacf, ccf
    from statsmodels.stats.diagnostic import acorr_ljungbox
    out, inp = case['output'], case['input']
    d = inp['difference']

    def diffed(v):
        v = np.array(v, dtype=float)
        return v[d:] - v[:-d] if d else v

    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        if kind == 'acf':
            x = diffed(inp['values'])
            got = acf(x, nlags=out['lags'], fft=False)[1:]
            lb = acorr_ljungbox(x, lags=list(range(1, out['lags'] + 1)))
            for row, r, q, p in zip(out['rows'], got, lb['lb_stat'], lb['lb_pvalue']):
                check(abs(row['r'] - r) < 1e-9 and abs(row['lbq'] - q) < 1e-9 * max(1, q) and abs(row['p'] - p) < 1e-9,
                      f"{case['name']}: statsmodels at lag {row['lag']}")
        elif kind == 'pacf':
            x = diffed(inp['values'])
            got = pacf(x, nlags=out['lags'], method='ldbiased')[1:]
            for row, phi in zip(out['rows'], got):
                check(abs(row['phi'] - phi) < 1e-9, f"{case['name']}: statsmodels' pacf at lag {row['lag']}")
        else:
            x, y = diffed(inp['x']), diffed(inp['y'])
            ahead = ccf(x, y, adjusted=False, fft=False)  # ahead[k] pairs x[t + k] with y[t]
            behind = ccf(y, x, adjusted=False, fft=False)  # behind[k] pairs y[t + k] with x[t]
            for row in out['rows']:
                k = row['lag']
                want = ahead[k] if k >= 0 else behind[-k]
                check(abs(row['r'] - want) < 1e-9, f"{case['name']}: statsmodels' ccf at lag {k}")


CASES = {'autocorrelation': [], 'partial': [], 'cross': []}


def add(kind, case, statsmodels=True):
    if statsmodels:
        statsmodels_agree(case, {'autocorrelation': 'acf', 'partial': 'pacf', 'cross': 'ccf'}[kind])
    CASES[kind].append(case)
    return case


# The e-Handbook's LEW.DAT, lags 1 to 49.
lines = (ROOT / 'src/analyses/references/nist/Lew.dat').read_text().splitlines()
lew = [float(line.split()[0]) for line in lines[60:260]]
check(len(lew) == 200, 'LEW.DAT holds 200 deflections')
c = add('autocorrelation', acf_case("The e-Handbook's beam deflections, LEW.DAT (section 1.3.5.12)", lew, lags=49))
check([round(row['r'], 2) + 0.0 for row in c['output']['rows']] == LEW_ACF, 'the e-Handbook prints the same autocorrelations')
add('autocorrelation', acf_case('LEW.DAT, the default lags (50)', lew))
add('partial', pacf_case('LEW.DAT, partial autocorrelations', lew, lags=20))

# The Learn articles' worked examples.
c = add('autocorrelation', acf_case("The Learn article's brightener, 12 lags", BRIGHTENER, lags=12))
rows = c['output']['rows']
check([round(rows[k]['r'], 3) for k in range(3)] == [0.627, 0.343, 0.140], 'the brightener article prints r₁ to r₃')
check(round(rows[5]['lbq'], 2) == 28.49 and round(rows[11]['lbq'], 2) == 40.26, 'the brightener article prints Q at 6 and 12')
add('autocorrelation', acf_case("The Learn article's brightener, the default lags (12)", BRIGHTENER))
add('partial', pacf_case("The Learn article's brightener, partial autocorrelations", BRIGHTENER))
c = add('partial', pacf_case("The Learn article's curing oven, 10 lags", OVEN, lags=10))
check([round(row['phi'], 3) for row in c['output']['rows'][:2]] == [0.656, -0.421], 'the oven article prints φ₁₁ and φ₂₂')
add('autocorrelation', acf_case("The Learn article's curing oven, 10 lags", OVEN, lags=10))
c = add('cross', ccf_case("The Learn article's paint booth, humidity against coating weight, 6 lags", HUMIDITY, COATING, lags=6))
peak = max(c['output']['rows'], key=lambda row: abs(row['r']))
check(peak['lag'] == -2 and round(peak['r'], 3) == -0.875, 'the paint booth peaks at −0.875, humidity leading by two readings')
add('cross', ccf_case("The Learn article's paint booth, the default lags (16)", HUMIDITY, COATING))

# Seeded cases.
rng = random.Random(9)


def ar(count, phis, sd=1.0, level=0.0, digits=3):
    x, out = [0.0] * len(phis), []
    for _ in range(count + 50):
        v = sum(p * x[-1 - i] for i, p in enumerate(phis)) + rng.gauss(0, sd)
        x.append(v)
        out.append(v)
    return [round(level + v, digits) for v in out[50:]]


ar1 = ar(120, [0.72], 1.4, 215.0, 1)
add('autocorrelation', acf_case('An AR(1) series about 215, the default lags', ar1))
add('partial', pacf_case('An AR(1) series about 215, the default lags', ar1))
ar2 = ar(150, [0.9, -0.45])
add('autocorrelation', acf_case('An AR(2) series, 20 lags', ar2, lags=20))
add('partial', pacf_case('An AR(2) series, 20 lags', ar2, lags=20))
noise = [round(rng.gauss(10, 2), 2) for _ in range(80)]
add('autocorrelation', acf_case('White noise, the default lags', noise))
add('partial', pacf_case('White noise, the default lags', noise))
trend = [round(100 + 2.5 * t + 15 * math.sin(2 * math.pi * t / 12) + rng.gauss(0, 3), 1) for t in range(72)]
add('autocorrelation', acf_case('A trend with a season of 12, first differences', trend, difference=1))
add('autocorrelation', acf_case('A trend with a season of 12, seasonal differences, 24 lags', trend, lags=24, difference=12))
add('partial', pacf_case('A trend with a season of 12, seasonal differences', trend, difference=12))
long = ar(300, [0.5])
add('autocorrelation', acf_case('300 values, the default lags (√n + 45)', long))
add('partial', pacf_case('300 values, the default lags (√n + 45)', long))
add('autocorrelation', acf_case('The fewest values, 3', [2.0, 5.0, 3.5]))
add('partial', pacf_case('The fewest values, 3', [2.0, 5.0, 3.5]), statsmodels=False)
add('autocorrelation', acf_case('The most lags, n/2', noise[:12], lags=6))
add('partial', pacf_case('The most lags, n/2', noise[:12], lags=6), statsmodels=False)  # statsmodels stops below n/2
far = [v + 1e9 for v in ar(60, [0.6], 0.01, 0.0, 4)]
add('autocorrelation', acf_case('Values a billion off', far), statsmodels=False)
add('partial', pacf_case('Values a billion off', far), statsmodels=False)
for scale in (1e150, 1e-150):
    scaled = [v * scale for v in ar2[:60]]
    add('autocorrelation', acf_case(f'Values near {scale:g}', scaled), statsmodels=False)
    add('partial', pacf_case(f'Values near {scale:g}', scaled), statsmodels=False)

lead = [round(rng.gauss(50, 5), 1) for _ in range(81)]
follow = [round(20 + 0.8 * lead[t - 3] + rng.gauss(0, 2), 2) for t in range(3, 81)]
lead = lead[3:]
add('cross', ccf_case('The first series leads the second by 3, the default lags', lead, follow))
add('cross', ccf_case('The second series leads the first by 3', follow, lead, lags=8))
add('cross', ccf_case('Two trending series, 5 lags', trend[:60], [round(v * 0.5 + rng.gauss(0, 4), 1) for v in trend[:60]], lags=5))
add('cross', ccf_case('Two trending series, first differences', trend[:60], [round(v * 0.5 + rng.gauss(0, 4), 1) for v in trend[:60]],
                      lags=5, difference=1))
add('cross', ccf_case('The fewest values, 3', [1.0, 4.0, 2.0], [3.0, 3.5, 6.0]))
add('cross', ccf_case('Values a billion off', [v + 1e9 for v in lead[:40]], [v * 1e-3 + 1e9 for v in follow[:40]]), statsmodels=False)
for scale in (1e150, 1e-150):
    add('cross', ccf_case(f'Values near {scale:g}', [v * scale for v in lead[:50]], [v * scale for v in follow[:50]]),
        statsmodels=False)

# Values near the largest double, whose departures from each other pass it.
huge = [1e308, -1e308, 1.7e308, -0.5e308, 0.9e308, -1.6e308, 1.2e308, 0.3e308]
add('autocorrelation', acf_case('Values near the largest double', huge), statsmodels=False)
add('partial', pacf_case('Values near the largest double', huge, lags=4), statsmodels=False)
add('cross', ccf_case('Values near the largest double', huge, [v * 1e-300 for v in reversed(huge)]), statsmodels=False)

print(json.dumps(CASES, indent=1, ensure_ascii=False))
