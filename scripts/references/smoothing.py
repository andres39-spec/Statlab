"""Reference values for moving average, single and double exponential smoothing (P9), worked out
by mpmath at 40 digits.

The methods, as common quality software's help describes them:
- Moving average of length k: the mean of the k values up to t; centered, placed at the middle of
  its periods (an even k averaging two neighbours). The fit at t is the uncentered average at t − 1;
  the forecasts are the average at the origin, with limits ± 1.96·√MSD.
- Single exponential smoothing: Sₜ = αyₜ + (1 − α)Sₜ₋₁ from S₀, the mean of the first six values
  (all if fewer); the fit at t is Sₜ₋₁; forecasts Sₒ with limits ± 1.96·1.25·MAD.
- Double exponential smoothing (Holt): Lₜ = αyₜ + (1 − α)(Lₜ₋₁ + Tₜ₋₁),
  Tₜ = γ(Lₜ − Lₜ₋₁) + (1 − γ)Tₜ₋₁, from the intercept and slope of the least-squares line of the
  values on the periods 1 to n (of the first six values, for optimal weights); the fit at t is
  Lₜ₋₁ + Tₜ₋₁; the forecast m periods past the origin is Lₒ + m·Tₒ, with limits ± 1.96·dₘ·MAD,
  dₘ = 1.25·cₘ/c₁, cₘ² = 1 + β/(1 + δ)³·[(1 + 4δ + 5δ²) + 2β(1 + 3δ)m + 2β²m²], β = max(α, γ), δ = 1 − β
  (Montgomery, Johnson and Gardiner, Forecasting and Time Series Analysis, 2nd ed., 1990).
- Optimal weights (StatLab's own choice, where that software fits ARIMA models and backcasts): the
  weights in [0, 1] that minimize the sum of squared one-step errors, double smoothing started from
  the line through the first six values, found here by a scan of the sum itself (1001 weights, or 41 × 41) and mpmath's findroot on its
  numerical derivative (mpmath.diff) at 40 digits, the edges of the square searched on their own.
- MAD = Σ|e|/n, MSD = Σe²/n and MAPE = 100·Σ|e/y|/n over the periods with a fit (and, for MAPE, a
  value not 0).

Checked against the NIST/SEMATECH e-Handbook of Statistical Methods, section 6.4.3: the sum of
squared errors of single smoothing with α = 0.1 started at y₁ (208.8, printed 208.94 from rounded
smoothed values; MSE 19.0), the double smoothing with α = 0.3623 and γ = 1 from S₁ = 6.4 and
b₁ = 0.8 (its forecasts 25.8, 28.7, 31.7, 34.6 and 37.6), and its optimal single weight 0.977;
those use the e-Handbook's own start, so the engine's tests hold its recursions to them directly.
statsmodels' SimpleExpSmoothing with the start known agrees with the optimal single weights, and
its Holt with the double ones where γ ≤ α, the bound it keeps (a cross-check, not in the file).

The output is src/analyses/references/smoothing.json. Run from the repository root:

    python3 scripts/references/smoothing.py > src/analyses/references/smoothing.json
"""
import json
import math
import random

import mpmath as mp

mp.mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def num(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [num(x) for x in v]
    if isinstance(v, dict):
        return {k: num(x) for k, x in v.items()}
    return float(v)


def accuracy(y, fits):
    errs = [(mp.mpf(y[t]) - fits[t], t) for t in range(len(y)) if fits[t] is not None]
    m = len(errs)
    sse = mp.fsum(e * e for e, _ in errs)
    mad = mp.fsum(abs(e) for e, _ in errs) / m
    shares = [abs(e / y[t]) for e, t in errs if y[t] != 0]
    mape = 100 * mp.fsum(shares) / len(shares) if shares else None
    return errs, sse, mad, sse / m, mape


def moving_average(y, k, centered, forecasts, origin):
    n = len(y)
    ys = [mp.mpf(v) for v in y]
    plain = [mp.fsum(ys[t - k + 1:t + 1]) / k if t + 1 >= k else None for t in range(n)]
    if centered:
        if k % 2:
            shown = [plain[t + (k - 1) // 2] if t + (k - 1) // 2 < n else None for t in range(n)]
        else:
            shown = []
            for t in range(n):
                a = plain[t + k // 2 - 1] if t + k // 2 - 1 < n else None
                b = plain[t + k // 2] if t + k // 2 < n else None
                shown.append((a + b) / 2 if a is not None and b is not None else None)
    else:
        shown = plain
    fits = [plain[t - 1] if t >= k else None for t in range(n)]
    errs, sse, mad, msd, mape = accuracy(y, fits)
    origin = origin or n
    half = mp.mpf('1.96') * mp.sqrt(msd)
    f = plain[origin - 1]
    out = {
        'method': 'moving-average', 'n': n, 'length': k, 'centered': centered, 'optimal': False,
        'alpha': None, 'gamma': None, 'initial': None, 'initialTrend': None,
        'averages': shown, 'smoothed': None, 'trend': None, 'fits': fits,
        'residuals': [mp.mpf(y[t]) - fits[t] if fits[t] is not None else None for t in range(n)],
        'fitted': len(errs), 'sse': sse, 'mape': mape, 'mad': mad, 'msd': msd, 'origin': origin,
        'forecasts': [{'period': origin + m, 'forecast': f, 'lower': f - half, 'upper': f + half} for m in range(1, forecasts + 1)],
    }
    return out


def single_run(y, a, s0):
    s = s0
    fits, smoothed = [], []
    for v in y:
        fits.append(s)
        s = a * mp.mpf(v) + (1 - a) * s
        smoothed.append(s)
    return fits, smoothed


def single_sse(y, a, s0):
    fits, _ = single_run(y, a, s0)
    return mp.fsum((mp.mpf(v) - f) ** 2 for v, f in zip(y, fits))


def minimize_1d(f, lo, hi, points=1001):
    """The lowest local minimum of f on [lo, hi]: a scan, then findroot on f' near each dip."""
    xs = [lo + (hi - lo) * mp.mpf(i) / (points - 1) for i in range(points)]
    fs = [f(x) for x in xs]
    candidates = []
    for i in range(points):
        left = fs[i - 1] if i > 0 else mp.inf
        right = fs[i + 1] if i < points - 1 else mp.inf
        if fs[i] <= left and fs[i] <= right:
            if i in (0, points - 1):
                candidates.append(xs[i])
            try:
                x = mp.findroot(lambda t: mp.diff(f, t), xs[i])
                if lo <= x <= hi:
                    candidates.append(x)
            except (ValueError, ZeroDivisionError):
                pass
    candidates += [lo, hi]
    return min(candidates, key=f)


def single(y, alpha, forecasts, origin):
    n = len(y)
    s0 = mp.fsum(mp.mpf(v) for v in y[:6]) / min(6, n)
    a = mp.mpf(alpha) if alpha is not None else minimize_1d(lambda t: single_sse(y, t, s0), mp.mpf(0), mp.mpf(1))
    fits, smoothed = single_run(y, a, s0)
    errs, sse, mad, msd, mape = accuracy(y, fits)
    origin = origin or n
    f = smoothed[origin - 1]
    half = mp.mpf('1.96') * mp.mpf('1.25') * mad
    return {
        'method': 'single', 'n': n, 'length': None, 'centered': False, 'optimal': alpha is None,
        'alpha': a, 'gamma': None, 'initial': s0, 'initialTrend': None,
        'averages': None, 'smoothed': smoothed, 'trend': None, 'fits': fits,
        'residuals': [mp.mpf(v) - fi for v, fi in zip(y, fits)],
        'fitted': n, 'sse': sse, 'mape': mape, 'mad': mad, 'msd': msd, 'origin': origin,
        'forecasts': [{'period': origin + m, 'forecast': f, 'lower': f - half, 'upper': f + half} for m in range(1, forecasts + 1)],
    }


def time_line(y):
    n = len(y)
    ts = [mp.mpf(i + 1) for i in range(n)]
    ys = [mp.mpf(v) for v in y]
    mt, my = mp.fsum(ts) / n, mp.fsum(ys) / n
    slope = mp.fsum((t - mt) * (v - my) for t, v in zip(ts, ys)) / mp.fsum((t - mt) ** 2 for t in ts)
    return my - slope * mt, slope


def double_run(y, a, g, l0, t0):
    l, t = l0, t0
    fits, levels, trends = [], [], []
    for v in y:
        fits.append(l + t)
        ln = a * mp.mpf(v) + (1 - a) * (l + t)
        t = g * (ln - l) + (1 - g) * t
        l = ln
        levels.append(l)
        trends.append(t)
    return fits, levels, trends


def double_sse(y, a, g, l0, t0):
    fits, _, _ = double_run(y, a, g, l0, t0)
    return mp.fsum((mp.mpf(v) - f) ** 2 for v, f in zip(y, fits))


def minimize_2d(f):
    """The lowest of: findroot on the gradient from the lowest scan points inside the square, and
    the minimum along each edge of it."""
    steps = 40
    grid = [(f(mp.mpf(i) / steps, mp.mpf(j) / steps), i, j) for i in range(steps + 1) for j in range(steps + 1)]
    grid.sort(key=lambda r: r[0])
    candidates = []
    for _, i, j in grid[:3]:
        try:
            x = mp.findroot([lambda a, g: mp.diff(f, (a, g), (1, 0)), lambda a, g: mp.diff(f, (a, g), (0, 1))],
                            (mp.mpf(i) / steps, mp.mpf(j) / steps))
            a, g = x[0], x[1]
            if 0 <= a <= 1 and 0 <= g <= 1:
                candidates.append((a, g))
        except (ValueError, ZeroDivisionError):
            pass
    zero, one = mp.mpf(0), mp.mpf(1)
    candidates.append((minimize_1d(lambda a: f(a, one), zero, one, 201), one))
    candidates.append((minimize_1d(lambda a: f(a, zero), zero, one, 201), zero))
    candidates.append((one, minimize_1d(lambda g: f(one, g), zero, one, 201)))
    return min(candidates, key=lambda p: f(*p))


def factor(a, g, m):
    beta = max(a, g)
    delta = 1 - beta

    def c2(tau):
        return 1 + beta / (1 + delta) ** 3 * ((1 + 4 * delta + 5 * delta ** 2) + 2 * beta * (1 + 3 * delta) * tau + 2 * beta ** 2 * tau ** 2)
    return mp.mpf('1.25') * mp.sqrt(c2(m) / c2(1))


def double(y, alpha, gamma, forecasts, origin):
    n = len(y)
    l0, t0 = time_line(y if alpha is not None else y[:6])
    if alpha is None:
        a, g = minimize_2d(lambda a, g: double_sse(y, a, g, l0, t0))
    else:
        a, g = mp.mpf(alpha), mp.mpf(gamma)
    fits, levels, trends = double_run(y, a, g, l0, t0)
    errs, sse, mad, msd, mape = accuracy(y, fits)
    origin = origin or n
    out_f = []
    for m in range(1, forecasts + 1):
        f = levels[origin - 1] + m * trends[origin - 1]
        half = mp.mpf('1.96') * factor(a, g, m) * mad
        out_f.append({'period': origin + m, 'forecast': f, 'lower': f - half, 'upper': f + half})
    return {
        'method': 'double', 'n': n, 'length': None, 'centered': False, 'optimal': alpha is None,
        'alpha': a, 'gamma': g, 'initial': l0, 'initialTrend': t0,
        'averages': None, 'smoothed': levels, 'trend': trends, 'fits': fits,
        'residuals': [mp.mpf(v) - fi for v, fi in zip(y, fits)],
        'fitted': n, 'sse': sse, 'mape': mape, 'mad': mad, 'msd': msd, 'origin': origin,
        'forecasts': out_f,
    }


# The Learn articles' worked examples.
SEALS = [124, 130, 124, 104, 131, 125, 114, 127, 124, 124, 120, 127, 126, 133, 129, 142, 135, 131, 126, 132]
INSERTS = [218, 219, 213, 204, 204, 208, 210, 194, 190, 213, 200, 203, 210, 205, 198, 200, 178, 204, 193, 188]
FITTINGS = [298, 312, 323, 302, 308, 315, 332, 333, 343, 344, 346, 350, 351, 361, 353, 361, 370, 383, 371, 372, 380, 394, 391, 405]
# The e-Handbook's series (section 6.4.3.1 and 6.4.3.3).
HANDBOOK_1 = [71, 70, 69, 68, 64, 65, 72, 78, 75, 75, 75, 70]
HANDBOOK_2 = [6.4, 5.6, 7.8, 8.8, 11, 11.6, 16.7, 15.3, 21.6, 22.4]

rng = random.Random(20261224)
WANDER = [round(50 + 3 * math.sin(i / 4) + rng.gauss(0, 1), 2) for i in range(40)]
GROWTH = [round(200 + 2.5 * i + rng.gauss(0, 4), 1) for i in range(36)]

cases = []


def add(name, command, inp, out):
    cases.append({'name': name, 'command': command, 'input': inp, 'output': num(out)})


def ma(name, y, k, centered=False, forecasts=0, origin=None):
    inp = {'method': 'moving-average', 'values': y, 'length': k, 'centered': centered, 'forecasts': forecasts, 'origin': origin}
    add(name, 'stat.time-series.moving-average', inp, moving_average(y, k, centered, forecasts, origin))


def ses(name, y, alpha=None, forecasts=0, origin=None):
    inp = {'method': 'single', 'values': y, 'optimal': alpha is None, 'alpha': alpha, 'forecasts': forecasts, 'origin': origin}
    add(name, 'stat.time-series.single-exponential', inp, single(y, alpha, forecasts, origin))


def des(name, y, alpha=None, gamma=None, forecasts=0, origin=None):
    inp = {'method': 'double', 'values': y, 'optimal': alpha is None, 'alpha': alpha, 'gamma': gamma, 'forecasts': forecasts, 'origin': origin}
    add(name, 'stat.time-series.double-exponential', inp, double(y, alpha, gamma, forecasts, origin))


ma('The Learn article’s seal kits, length 4', SEALS, 4, forecasts=3)
for k in (2, 3, 6):
    ma(f'The seal kits, length {k}', SEALS, k)
ma('The seal kits, length 4 centered', SEALS, 4, centered=True, forecasts=2)
ma('The seal kits, length 3 centered, from week 12', SEALS, 3, centered=True, forecasts=4, origin=12)
ma('A wandering series, length 1 (naive)', WANDER, 1, forecasts=2)
ma('The e-Handbook’s series, length 5', HANDBOOK_1, 5, forecasts=1)
ma('Values a billion off', [1e9 + v for v in SEALS], 5, forecasts=2)
ma('Values near 1e-150', [v * 1e-148 for v in WANDER], 7, centered=True, forecasts=1)
ma('Values near 1e140', [v * 1e138 for v in WANDER], 6, centered=True, forecasts=1)
ma('A zero among the values', [0, 3, 5, 4, 6, 5, 7], 2, forecasts=1)
ma('The fewest values', [3.5, 4.25], 1, forecasts=1)

ses('The Learn article’s inserts, optimal', INSERTS, forecasts=3)
ses('The inserts, α = 0.2', INSERTS, 0.2, forecasts=3)
ses('The e-Handbook’s series, α = 0.1', HANDBOOK_1, 0.1, forecasts=2)
ses('The e-Handbook’s series, optimal', HANDBOOK_1, forecasts=2)
ses('A wandering series, optimal, from period 30', WANDER, forecasts=5, origin=30)
ses('A trend, optimal at 1', GROWTH, forecasts=2)
ses('Values a billion off, optimal', [1e9 + v for v in INSERTS], forecasts=2)
ses('Values near 1e-150, α = 0.35', [v * 1e-148 for v in WANDER], 0.35, forecasts=1)
ses('The fewest values', [10, 12, 11], 0.5, forecasts=1)
ses('The fewest values, optimal', [10, 12, 11.5], forecasts=1)
# A given weight of 0: the smoothed value never leaves its start.
ses('The inserts, α = 0', INSERTS, 0.0, forecasts=3)

des('The Learn article’s fittings, optimal', FITTINGS, forecasts=6)
des('The fittings, α = 0.3, γ = 0.1', FITTINGS, 0.3, 0.1, forecasts=6)
des('The e-Handbook’s trend, α = 0.3623, γ = 1', HANDBOOK_2, 0.3623, 1.0, forecasts=5)
des('The e-Handbook’s trend, optimal', HANDBOOK_2, forecasts=5)
des('A growing series, optimal, from period 30', GROWTH, forecasts=4, origin=30)
des('A wandering series, optimal', WANDER, forecasts=3)
des('Values a billion off, optimal', [1e9 + v for v in FITTINGS], forecasts=2)
des('Values near 1e140, α = 0.5, γ = 0.2', [v * 1e138 for v in GROWTH], 0.5, 0.2, forecasts=2)
des('The fewest values', [3, 5, 4, 8], 0.4, 0.3, forecasts=2)
# Given weights of 0: with α = 0 the level and trend follow the starting line whatever γ; with
# γ = 0 the trend keeps the starting slope.
des('The fittings, α = 0, γ = 0.4', FITTINGS, 0.0, 0.4, forecasts=4)
des('The fittings, α = 0.3, γ = 0', FITTINGS, 0.3, 0.0, forecasts=4)

# The e-Handbook's optimal single weight with its own start (0.977) and the double smoothing's
# optimum along γ = 1, checked here; the engine's tests hold its recursions to them.
s0 = mp.mpf(HANDBOOK_2[0])
best = minimize_1d(lambda t: single_sse(HANDBOOK_2, t, s0), mp.mpf(0), mp.mpf(1))
check(abs(best - mp.mpf('0.977')) < 0.0005, f'the e-Handbook’s single weight {best}')
check(abs(single_sse(HANDBOOK_1, mp.mpf('0.1'), mp.mpf(71)) - mp.mpf('208.94')) < 0.2, 'the e-Handbook’s SSE')
fits, levels, trends = double_run(HANDBOOK_2, mp.mpf('0.3623'), mp.mpf(1), mp.mpf('5.6'), mp.mpf('0.8'))
for m, printed in zip(range(1, 6), ['25.8', '28.7', '31.7', '34.6', '37.6']):
    check(abs(levels[-1] + m * trends[-1] - mp.mpf(printed)) < 0.05, f'the e-Handbook’s forecast {m}')

json.dump({'source': 'scripts/references/smoothing.py (mpmath, 40 digits)', 'cases': cases}, __import__('sys').stdout, indent=1, ensure_ascii=False)
print()
