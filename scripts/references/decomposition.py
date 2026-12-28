"""Reference values for decomposition (P9, Stat › Time Series › Decomposition), in exact fractions.

The classical decomposition (Makridakis, Wheelwright and Hyndman, Forecasting: Methods and
Applications, 3rd ed., Wiley, 1998, section 4/2; Hyndman and Athanasopoulos, Forecasting:
Principles and Practice, 3rd ed., 2021, section 3.4), with each season's index the median of its
raw seasonal values, as common quality software's methods page describes:

1. The centered moving average of the seasonal length L: the mean of the L values about each
   point, or for an even L the 2 × L average (½yₜ₋ₗ/₂ + yₜ₋ₗ/₂₊₁ + … + yₜ₊ₗ/₂₋₁ + ½yₜ₊ₗ/₂)/L.
2. The raw seasonal values yₜ/CMAₜ (multiplicative) or yₜ − CMAₜ (additive).
3. Each season's median of its raw values, rescaled to average 1 (multiplicative, each times
   L/Σ) or 0 (additive, each less their mean): the seasonal indices Sⱼ.
4. The seasonally adjusted data yₜ/Sₜ or yₜ − Sₜ; the trend, the least-squares line b₀ + b₁·t
   through them (trend plus seasonal) or their mean (seasonal only).
5. The fits Tₜ·Sₜ or Tₜ + Sₜ, the residuals, the detrended data yₜ/Tₜ or yₜ − Tₜ, the data
   seasonally adjusted and detrended yₜ/(TₜSₜ) or yₜ − Tₜ − Sₜ, MAPE = 100·Σ|eₜ/yₜ|/n,
   MAD = Σ|eₜ|/n, MSD = Σeₜ²/n, and the forecasts T·S (or T + S) at the periods after the
   origin.

Every step is a sum, a product, a quotient or a median of the data's exact binary values, so each
number is exact and rounded once. The centered moving averages of the airline passengers are also
held to statsmodels' seasonal_decompose (its trend, an independent implementation of step 1).

The cases: the Learn article's circulator pumps (decomposition.md, quarterly shipments for five
years) both ways; Box and Jenkins's airline passengers (Time Series Analysis: Forecasting and
Control, 1976, Series G, monthly totals in thousands, 1949 to 1960), multiplicative with 12
forecasts; seeded series; and the edges: an odd season, a first value later in the season,
seasonal only, an origin, the fewest values (two seasons), a flat series, values near 1e±150 and
a billion off.

The output is src/analyses/references/decomposition.json. Run from the repository root:

    python3 scripts/references/decomposition.py > src/analyses/references/decomposition.json
"""
import json, random, sys
from fractions import Fraction
import numpy as np
from statsmodels.tsa.seasonal import seasonal_decompose


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def median(values):
    v = sorted(values)
    n = len(v)
    return v[n // 2] if n % 2 else (v[n // 2 - 1] + v[n // 2]) / 2


def line(ts, ys):
    n = len(ts)
    mt = sum(ts) / n
    my = sum(ys) / n
    b1 = sum((t - mt) * (y - my) for t, y in zip(ts, ys)) / sum((t - mt) ** 2 for t in ts)
    return my - b1 * mt, b1


def f(x):
    return None if x is None else float(x)


cases = []


def case(name, values, length, model='multiplicative', components='trend', first=1, forecasts=0, origin=None):
    n = origin if origin is not None else len(values)
    y = [Fraction(v) for v in values[:n]]
    mult = model == 'multiplicative'
    season = lambda t: (first - 1 + t) % length  # t from 0
    half = length // 2
    cma = [None] * n
    for t in range(half, n - half):
        if length % 2:
            cma[t] = sum(y[t - half:t + half + 1]) / length
        else:
            cma[t] = (y[t - half] / 2 + sum(y[t - half + 1:t + half]) + y[t + half] / 2) / length
    raw = [None if c is None else (y[t] / c if mult else y[t] - c) for t, c in enumerate(cma)]
    groups = [[r for t, r in enumerate(raw) if r is not None and season(t) == j] for j in range(length)]
    medians = [median(g) for g in groups]
    if mult:
        total = sum(medians)
        indices = [m * length / total for m in medians]
    else:
        mean = sum(medians) / length
        indices = [m - mean for m in medians]
    s = [indices[season(t)] for t in range(n)]
    adjusted = [y[t] / s[t] if mult else y[t] - s[t] for t in range(n)]
    ts = [Fraction(t + 1) for t in range(n)]
    if components == 'trend':
        b0, b1 = line(ts, adjusted)
        trend_at = lambda t: b0 + b1 * t
        coefficients, level = [f(b0), f(b1)], None
    else:
        lv = sum(adjusted) / n
        trend_at = lambda t: lv
        coefficients, level = None, f(lv)
    trend = [trend_at(t) for t in ts]
    fits = [trend[t] * s[t] if mult else trend[t] + s[t] for t in range(n)]
    resid = [y[t] - fits[t] for t in range(n)]
    detrended = [(y[t] / trend[t] if trend[t] > 0 else None) if mult else y[t] - trend[t] for t in range(n)]
    both = [(y[t] / fits[t] if fits[t] > 0 else None) if mult else y[t] - trend[t] - s[t] for t in range(n)]
    nz = [abs(resid[t] / y[t]) for t in range(n) if y[t] != 0]
    periods = list(range(n + 1, n + forecasts + 1))
    ahead = [trend_at(Fraction(p)) * indices[season(p - 1)] if mult else trend_at(Fraction(p)) + indices[season(p - 1)] for p in periods]
    out = {
        'seasons': [season(t) + 1 for t in range(n)],
        'movingAverage': [f(c) for c in cma],
        'raw': [f(r) for r in raw],
        'medians': [f(m) for m in medians],
        'indices': [f(i) for i in indices],
        'coefficients': coefficients,
        'level': level,
        'trend': [f(v) for v in trend],
        'seasonal': [f(v) for v in s],
        'fits': [f(v) for v in fits],
        'residuals': [f(v) for v in resid],
        'detrended': [f(v) for v in detrended],
        'adjusted': [f(v) for v in adjusted],
        'adjustedDetrended': [f(v) for v in both],
        'mape': f(100 * sum(nz) / len(nz)) if nz else None,
        'mad': f(sum(abs(r) for r in resid) / n),
        'msd': f(sum(r * r for r in resid) / n),
        'forecastPeriods': periods,
        'forecasts': [f(v) for v in ahead],
    }
    inp = {'values': values, 'length': length, 'model': model, 'components': components, 'first': first, 'forecasts': forecasts}
    if origin is not None:
        inp['origin'] = origin
    cases.append({'name': name, 'input': inp, 'output': out})
    return out


AIRLINE = [112, 118, 132, 129, 121, 135, 148, 148, 136, 119, 104, 118,
           115, 126, 141, 135, 125, 149, 170, 170, 158, 133, 114, 140,
           145, 150, 178, 163, 172, 178, 199, 199, 184, 162, 146, 166,
           171, 180, 193, 181, 183, 218, 230, 242, 209, 191, 172, 194,
           196, 196, 236, 235, 229, 243, 264, 272, 237, 211, 180, 201,
           204, 188, 235, 227, 234, 264, 302, 293, 259, 229, 203, 229,
           242, 233, 267, 269, 270, 315, 364, 347, 312, 274, 237, 278,
           284, 277, 317, 313, 318, 374, 413, 405, 355, 306, 271, 306,
           315, 301, 356, 348, 355, 422, 465, 467, 404, 347, 305, 336,
           340, 318, 362, 348, 363, 435, 491, 505, 404, 359, 310, 337,
           360, 342, 406, 396, 420, 472, 548, 559, 463, 407, 362, 405,
           417, 391, 419, 461, 472, 535, 622, 606, 508, 461, 390, 432]


def main():
    pumps = [833, 978, 1101, 1399, 945, 1076, 1191, 1640, 1027, 1180, 1331, 1797,
             1087, 1272, 1429, 1959, 1209, 1374, 1533, 2064]
    m = case('The circulator pumps, multiplicative (the Learn article)', pumps, 4, forecasts=4)
    check(m['movingAverage'][2] == 1091.75, 'the first moving average')
    case('The circulator pumps, additive (the Learn article)', pumps, 4, model='additive', forecasts=4)

    air = case('The airline passengers, multiplicative, 12 forecasts', AIRLINE, 12, forecasts=12)
    sm = seasonal_decompose(np.array(AIRLINE, float), model='multiplicative', period=12).trend
    for a, b in zip(air['movingAverage'], sm):
        check((a is None) == bool(np.isnan(b)) and (a is None or abs(a - b) <= 1e-12 * a), 'statsmodels trend')
    case('The airline passengers, additive', AIRLINE, 12, model='additive', forecasts=6)
    case('The airline passengers, seasonal only', AIRLINE, 12, components='seasonal', forecasts=3)
    case('The airline passengers, an origin', AIRLINE, 12, forecasts=12, origin=120)

    rng = random.Random(20261225)
    for k in range(4):
        length = rng.choice([3, 4, 5, 6, 7, 12])
        n = length * rng.randint(2, 6) + rng.randint(0, length - 1)
        pattern = [rng.uniform(0.7, 1.3) for _ in range(length)]
        level, slope = rng.uniform(100, 500), rng.uniform(-2, 6)
        ys = [round((level + slope * t) * pattern[t % length] * (1 + rng.gauss(0, 0.03)), 2) for t in range(n)]
        case(f'Seeded multiplicative {k + 1}', ys, length, first=rng.randint(1, length), forecasts=rng.randint(0, 2 * length))
        ys = [round(level + slope * t + 40 * (pattern[t % length] - 1) + rng.gauss(0, 3), 2) for t in range(n)]
        case(f'Seeded additive {k + 1}', ys, length, model='additive', first=rng.randint(1, length),
             components=rng.choice(['trend', 'seasonal']), forecasts=rng.randint(0, 2 * length))

    week = [round(200 + 3 * t + [12, -5, -8, -3, 2, 25, -23][t % 7] + rng.gauss(0, 2), 1) for t in range(35)]
    case('An odd season (a week of 7 days), additive', week, 7, model='additive', forecasts=7)
    case('An odd season, multiplicative, the first day the fifth', week, 7, first=5, forecasts=7)
    case('A first value in the third quarter', pumps, 4, first=3, forecasts=4)
    case('Seasonal only, multiplicative', pumps, 4, components='seasonal', forecasts=4)
    case('An origin, the pumps', pumps, 4, forecasts=4, origin=16)
    case('The fewest values, two seasons', [10.5, 12.25, 9.75, 14.0, 11.5, 13.0, 10.25, 15.5], 4, forecasts=2)
    case('The fewest values, additive', [10.5, 12.25, 9.75, 14.0, 11.5, 13.0, 10.25, 15.5], 4, model='additive', forecasts=2)
    case('A flat series', [5.5] * 12, 4, forecasts=2)
    case('A flat series, additive', [5.5] * 12, 4, model='additive', forecasts=2)
    case('A season of 2', [3.0, 5.0, 3.5, 5.25, 4.0, 6.0, 4.25, 6.5], 2, forecasts=2)
    case('A billion off, additive', [1e9 + v for v in pumps], 4, model='additive', forecasts=4)
    case('Values near 1e-150', [v * 1e-150 for v in pumps], 4, forecasts=4)
    case('Values near 1e150', [v * 1e150 for v in pumps], 4, forecasts=4)
    case('Values near 1e-150, additive', [v * 1e-150 for v in pumps], 4, model='additive', forecasts=4)

    json.dump({'source': 'scripts/references/decomposition.py (exact fractions)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
