"""Reference values for Winters' method (P9), worked out by mpmath at 40 digits.

Winters' method (Winters, "Forecasting sales by exponentially weighted moving averages",
Management Science 6, 1960, pp. 324-342; the NIST/SEMATECH e-Handbook of Statistical Methods,
section 6.4.3.5, "Triple Exponential Smoothing") smooths a level L, a trend T and a seasonal
component S with weights alpha, gamma and delta. For a seasonal length p and t = 1, ..., n:

    multiplicative                                   additive
    fit_t = (L_{t-1} + T_{t-1}) S_{t-p}              fit_t = L_{t-1} + T_{t-1} + S_{t-p}
    L_t = a y_t / S_{t-p} + (1 - a)(L_{t-1} + T_{t-1})   L_t = a (y_t - S_{t-p}) + (1 - a)(L_{t-1} + T_{t-1})
    T_t = g (L_t - L_{t-1}) + (1 - g) T_{t-1}            (the same)
    S_t = d y_t / L_t + (1 - d) S_{t-p}                  S_t = d (y_t - L_t) + (1 - d) S_{t-p}

The starting values, as common quality software's help describes them: the level L_0 and the
trend T_0 are the intercept and slope of the least-squares line of the first p values on
1, ..., p (that help shifts the values by 2(max - min) + 2|mean| for the multiplicative model and
takes the shift off the intercept again, which leaves the line as it is); the seasonal indices
S_{1-p}, ..., S_0 are the means, season by season, of the values detrended by the least-squares
line of every value on 1, ..., n: y_t / line_t for the multiplicative model, y_t - line_t for the
additive one (the coefficients of a regression on one indicator a season without a constant).

The one-step errors e_t = y_t - fit_t, t = 1, ..., n, give MAPE = 100 mean |e_t / y_t| (over the
values that are not 0), MAD = mean |e_t| and MSD = mean e_t^2. The smoothed value is L_t S_t
(L_t + S_t). From an origin o (the last row used), the forecast m periods ahead is
(L_o + m T_o) S (L_o + m T_o + S), S the latest seasonal component of that season, and its
prediction limits are the forecast -/+ z(1 - (1 - level)/2) d_m dW, after Brown's (Smoothing,
Forecasting and Prediction of Discrete Time Series, Prentice-Hall, 1963) and as that help gives
them: with theta the largest weight and nu = 1 - theta,

    d_m = 1.25 sqrt((1 + theta/(1+nu)^3 (1 + 4nu + 5nu^2 + 2theta(1+3nu)m + 2theta^2 m^2))
                    / (1 + theta/(1+nu)^3 (1 + 4nu + 5nu^2 + 2theta(1+3nu) + 2theta^2))),

and dW the mean, over t = 1, ..., o, of |y_t - fit_t| (additive) or |y_t / S_{t-p} - (L_{t-1} +
T_{t-1})| (multiplicative, the error in the deseasonalized units).

Optimal weights minimize the sum of squared one-step errors over [0, 1]^3; this script finds them
independently, by SciPy's L-BFGS-B from every point of a grid and then Newton's method at 60 digits,
and holds the engine to them more loosely, since the engine solves by iteration in doubles.

Checked against:
- The Learn article's compressor shipments (20 quarters, multiplicative and additive).
- The e-Handbook's quarterly sales of section 6.4.3.6 (24 quarters), with the e-Handbook's own
  initial trend (9.75) and yearly means (380, 419, 510.5, 591, 675, 716.75) checked here too.
- The coffee roastery of Help > Examples (60 months, multiplicative, 12 forecasts).
- The gate review's two series, where a search held inside the cube stopped on a face of it.
- Seeded random series of seasonal lengths 2 to 12, every weight from 0 to 1, an origin inside
  the series, levels of 90% and 99%, the fewest values (two seasons), a constant series, values a
  billion off and near 1e150 and 1e-150, and empty cells at the end.

The output is src/analyses/references/winters.json. Run from the repository root:

    python3 scripts/references/winters.py > src/analyses/references/winters.json
"""
import json, random, sys
from fractions import Fraction as F

import mpmath as mpm
import numpy as np
from scipy.optimize import minimize

mpm.mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def line(ys):
    """The least-squares line of ys on 1, ..., len(ys): (intercept, slope), in exact fractions."""
    n = len(ys)
    xs = [F(i + 1) for i in range(n)]
    ys = [F(y) for y in ys]
    xbar, ybar = sum(xs) / n, sum(ys) / n
    slope = sum((x - xbar) * (y - ybar) for x, y in zip(xs, ys)) / sum((x - xbar) ** 2 for x in xs)
    return ybar - slope * xbar, slope


def start(ys, p, model):
    """The starting level, trend and seasonal indices, in exact fractions."""
    level, trend = line(ys[:p])
    a, b = line(ys)
    detrended = [[] for _ in range(p)]
    for t, y in enumerate(ys, start=1):
        fit = a + b * t
        if model == 'multiplicative':
            check(fit > 0, 'the line stays above 0')
            detrended[(t - 1) % p].append(F(y) / fit)
        else:
            detrended[(t - 1) % p].append(F(y) - fit)
    seasonal = [sum(d) / len(d) for d in detrended]
    return level, trend, seasonal


def smooth(ys, p, model, weights, initial):
    """The smoothing at 40 digits: each period's level, trend, seasonal component, fit and
    deseasonalized error."""
    a, g, d = (mpm.mpf(w) for w in weights)
    level0, trend0, seasonal0 = initial
    L, T = mpm.mpf(level0.numerator) / level0.denominator, mpm.mpf(trend0.numerator) / trend0.denominator
    S = [mpm.mpf(s.numerator) / s.denominator for s in seasonal0]
    out = {'level': [], 'trend': [], 'seasonal': [], 'fits': [], 'deseasonalized': []}
    for i, y in enumerate(ys):
        y = mpm.mpf(y)
        s = S[i]  # S_{t-p}
        if model == 'multiplicative':
            fit = (L + T) * s
            out['deseasonalized'].append(abs(y / s - (L + T)))
            newL = a * y / s + (1 - a) * (L + T)
            newT = g * (newL - L) + (1 - g) * T
            newS = d * y / newL + (1 - d) * s
        else:
            fit = L + T + s
            out['deseasonalized'].append(abs(y - fit))
            newL = a * (y - s) + (1 - a) * (L + T)
            newT = g * (newL - L) + (1 - g) * T
            newS = d * (y - newL) + (1 - d) * s
        L, T = newL, newT
        S.append(newS)
        out['level'].append(L)
        out['trend'].append(T)
        out['seasonal'].append(newS)
        out['fits'].append(fit)
    return out


def sse_float(ys, p, model, weights, initial):
    """The sum of squared one-step errors in doubles, for the search of the optimal weights."""
    a, g, d = weights
    L, T = float(initial[0]), float(initial[1])
    S = [float(s) for s in initial[2]]
    total = 0.0
    for i, y in enumerate(ys):
        s = S[i]
        if model == 'multiplicative':
            fit = (L + T) * s
            newL = a * y / s + (1 - a) * (L + T)
            newT = g * (newL - L) + (1 - g) * T
            newS = d * y / newL + (1 - d) * s
        else:
            fit = L + T + s
            newL = a * (y - s) + (1 - a) * (L + T)
            newT = g * (newL - L) + (1 - g) * T
            newS = d * (y - newL) + (1 - d) * s
        L, T = newL, newT
        S.append(newS)
        total += (y - fit) ** 2
    return total


def sse_mp(ys, p, model, weights, initial):
    """The sum of squared one-step errors at the working precision."""
    fits = smooth(ys, p, model, weights, initial)['fits']
    return mpm.fsum((mpm.mpf(y) - f) ** 2 for y, f in zip(ys, fits))


def polish(ys, p, model, initial, x):
    """The minimum next to x at 60 digits, so that the weights are the same on every processor
    (the search in doubles stops where its rounding does, a few units in the 9th digit apart):
    Newton's method on the weights off the faces of the cube, its derivatives by central
    differences, and the ones on a face held there while the sum of squares would fall past it."""
    with mpm.workdps(60):
        h = mpm.mpf(10) ** -14
        scale = mpm.fsum(mpm.mpf(y) ** 2 for y in ys) / len(ys)

        def f(w):
            return sse_mp(ys, p, model, w, initial) / scale

        def moved(w, *steps):
            w = list(w)
            for k, d in steps:
                w[k] += d
            return f(w)

        def slope(w, i):
            return (moved(w, (i, h)) - moved(w, (i, -h))) / (2 * h)

        w = [mpm.mpf(0) if v < 1e-5 else mpm.mpf(1) if v > 1 - 1e-5 else mpm.mpf(v) for v in x]
        free = [i for i in range(3) if 0 < w[i] < 1]
        for _ in range(30):
            if not free:
                break
            g = mpm.matrix([slope(w, i) for i in free])
            H = mpm.matrix(len(free))
            for r, i in enumerate(free):
                for c, j in enumerate(free):
                    if i == j:
                        H[r, c] = (moved(w, (i, h)) - 2 * f(w) + moved(w, (i, -h))) / h ** 2
                    else:
                        H[r, c] = (moved(w, (i, h), (j, h)) - moved(w, (i, h), (j, -h)) - moved(w, (i, -h), (j, h))
                                   + moved(w, (i, -h), (j, -h))) / (4 * h ** 2)
            step = mpm.lu_solve(H, -g)
            for r, i in enumerate(free):
                w[i] += step[r]
            if max(abs(v) for v in step) < mpm.mpf(10) ** -22:
                break
        else:
            sys.exit('check failed: the optimal weights did not settle')
        check(all(0 < w[i] < 1 for i in free), 'the optimal weights inside the cube')
        check(max(abs(a - b) for a, b in zip(w, x)) < 1e-4, 'the optimal weights beside the search in doubles')
        for i in range(3):
            if i not in free:
                check(slope(w, i) >= 0 if w[i] == 0 else slope(w, i) <= 0, 'the optimal weights on a face of the cube')
        return [float(v) for v in w]


def optimal_weights(ys, p, model, initial):
    """The weights in [0, 1]^3 with the least sum of squared one-step errors: L-BFGS-B from every
    point of a grid of step 0.25, then the best point polished at 60 digits."""
    scale = float(np.mean(np.square(ys))) or 1.0
    f = lambda w: sse_float(ys, p, model, [min(1.0, max(0.0, x)) for x in w], initial) / scale
    best = None
    grid = [0.0, 0.25, 0.5, 0.75, 1.0]
    for a in grid:
        for g in grid:
            for d in grid:
                r = minimize(f, [a, g, d], method='L-BFGS-B', bounds=[(0, 1)] * 3,
                             options={'ftol': 1e-15, 'gtol': 1e-12, 'maxiter': 5000})
                if best is None or r.fun < best.fun:
                    best = r
    return polish(ys, p, model, initial, [min(1.0, max(0.0, float(v))) for v in best.x])


def d_m(theta, m):
    nu = 1 - theta
    k = theta / (1 + nu) ** 3
    base = 1 + 4 * nu + 5 * nu ** 2
    top = 1 + k * (base + 2 * theta * (1 + 3 * nu) * m + 2 * theta ** 2 * m ** 2)
    bottom = 1 + k * (base + 2 * theta * (1 + 3 * nu) + 2 * theta ** 2)
    return mpm.mpf('1.25') * mpm.sqrt(top / bottom)


def winters(values, length, model, level=0.2, trend=0.2, seasonal=0.2, forecasts=0, origin=None, confidence=0.95, optimize=False):
    ys = list(values)
    while ys and ys[-1] is None:
        ys.pop()
    n, p = len(ys), length
    initial = start(ys, p, model)
    weights = [level, trend, seasonal]
    if optimize:
        weights = optimal_weights(ys, p, model, initial)
    out = smooth(ys, p, model, weights, initial)
    fits = out['fits']
    errors = [mpm.mpf(y) - f for y, f in zip(ys, fits)]
    nonzero = [(e, y) for e, y in zip(errors, ys) if y != 0]
    mape = 100 * mpm.fsum(abs(e / y) for e, y in nonzero) / len(nonzero) if nonzero else None
    mad = mpm.fsum(abs(e) for e in errors) / n
    msd = mpm.fsum(e * e for e in errors) / n
    if model == 'multiplicative':
        smoothed = [L * S for L, S in zip(out['level'], out['seasonal'])]
    else:
        smoothed = [L + S for L, S in zip(out['level'], out['seasonal'])]
    o = n if origin is None else origin
    # The seasonal components in order: S_{1-p}, ..., S_0 and then S_1, ..., S_n.
    every = [mpm.mpf(s.numerator) / s.denominator for s in initial[2]] + out['seasonal']
    Lo = out['level'][o - 1] if o > 0 else None
    To = out['trend'][o - 1]
    latest = [every[o + j] for j in range(p)]  # the seasons of rows o+1, ..., o+p
    dW = mpm.fsum(out['deseasonalized'][:o]) / o
    theta = max(mpm.mpf(w) for w in weights)
    z = mpm.sqrt(2) * mpm.erfinv(mpm.mpf(confidence))
    rows = []
    for m in range(1, forecasts + 1):
        s = latest[(m - 1) % p]
        f = (Lo + m * To) * s if model == 'multiplicative' else Lo + m * To + s
        e = z * d_m(theta, m) * dW
        rows.append({'period': o + m, 'forecast': f, 'lower': f - e, 'upper': f + e})
    final_by_season = [None] * p
    for j in range(p):
        final_by_season[(o + j) % p] = latest[j]
    result = {
        'n': n,
        'weights': {'level': weights[0], 'trend': weights[1], 'seasonal': weights[2]},
        'initial': {'level': initial[0], 'trend': initial[1], 'seasonal': initial[2]},
        'level': out['level'], 'trend': out['trend'], 'seasonal': out['seasonal'], 'smooth': smoothed,
        'fits': fits, 'residuals': errors,
        'accuracy': {'mape': mape, 'mad': mad, 'msd': msd},
        'origin': o, 'deltaW': dW, 'z': z,
        'final': {'level': Lo, 'trend': To, 'seasonal': final_by_season},
        'forecasts': rows,
    }
    return result


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    if isinstance(v, F):
        return float(mpm.mpf(v.numerator) / v.denominator)
    return float(v)


SHIPMENTS = [438, 592, 687, 351, 506, 684, 751, 428, 522, 699, 850, 446, 551, 747, 898, 483, 610, 806, 951, 502]
# The e-Handbook's quarterly sales, section 6.4.3.6.
HANDBOOK = [362, 385, 432, 341, 382, 409, 498, 387, 473, 513, 582, 474, 544, 582, 681, 557, 628, 707, 773, 592, 627, 725, 854, 661]
COFFEE = [1181, 1215, 1267, 1281, 1215, 1136, 1249, 1149, 1258, 1554, 1673, 1994, 1392, 1232, 1498, 1392, 1421, 1322, 1341, 1326, 1554,
          1774, 1832, 2411, 1481, 1532, 1520, 1753, 1651, 1439, 1537, 1562, 1627, 1908, 2060, 2568, 1665, 1670, 1804, 1880, 1892, 1806,
          1729, 1839, 2016, 2308, 2498, 3164, 1881, 1910, 2160, 1992, 2050, 1954, 1999, 1988, 2097, 2446, 2682, 3532]

REVIEW_A = [113.9557, 109.0137, 112.5486, 114.3191, 114.2105, 109.8336, 115.5515, 115.0068, 118.3974, 110.7894, 122.5862, 115.1422,
            117.7502, 116.6165, 117.8906, 118.1997, 120.666, 110.7506, 120.5538, 119.228, 122.1132, 119.7242]
REVIEW_B = [87.7183, 134.264, 100.265, 123.1474, 75.6069, 91.6064, 88.7902, 119.6164, 98.2693, 124.3819, 91.2557, 138.105, 105.2808,
            125.2414, 80.9182, 95.2225, 89.1557, 126.1303, 103.7386, 126.4041, 98.3581, 145.0027, 114.4093, 138.618, 82.0809, 100.2339,
            94.5129, 133.3396, 106.8967, 136.3819, 101.3529, 148.0208, 115.8412, 141.6344, 87.1301]


def main():
    cases = []

    def case(name, optimize=False, **inputs):
        out = winters(optimize=optimize, **inputs)
        cases.append({'name': name, 'optimize': optimize, 'input': inputs, 'output': number(out)})
        return out

    # The e-Handbook's initial values for its own example (section 6.4.3.6), checked as printed.
    years = [F(sum(HANDBOOK[4 * k:4 * k + 4]), 4) for k in range(6)]
    check(years == [380, 419, F(1021, 2), 591, 675, F(2867, 4)], 'the e-Handbook yearly means')
    check(sum(F(HANDBOOK[4 + j] - HANDBOOK[j], 4) for j in range(4)) / 4 == F(39, 4), 'the e-Handbook initial trend 9.75')

    out = case('The Learn article: compressor shipments, multiplicative', values=SHIPMENTS, length=4, model='multiplicative', forecasts=4)
    case('The Learn article: compressor shipments, additive', values=SHIPMENTS, length=4, model='additive', forecasts=8)
    case('The Learn article with its other weights', values=SHIPMENTS, length=4, model='multiplicative', level=0.5, trend=0.1,
         seasonal=0.3, forecasts=4)
    case('The e-Handbook quarterly sales, multiplicative', values=HANDBOOK, length=4, model='multiplicative', forecasts=4)
    case('The e-Handbook quarterly sales, additive at 90%', values=HANDBOOK, length=4, model='additive', forecasts=6, confidence=0.9)
    case('The coffee roastery', values=COFFEE, length=12, model='multiplicative', forecasts=12)
    case('The coffee roastery from an origin inside, at 99%', values=COFFEE, length=12, model='multiplicative', forecasts=18,
         origin=50, confidence=0.99)
    case('The coffee roastery, additive', values=COFFEE, length=12, model='additive', forecasts=12, level=0.3, trend=0.05, seasonal=0.4)
    case('Weights of 0 and 1', values=SHIPMENTS, length=4, model='additive', level=1, trend=0, seasonal=1, forecasts=5)
    case('Every weight 0', values=HANDBOOK, length=4, model='multiplicative', level=0, trend=0, seasonal=0, forecasts=4)
    case('The fewest values: two seasons of three', values=[10, 14, 9, 12, 17, 11], length=3, model='multiplicative', forecasts=3)
    case('A seasonal length of 2', values=[5, 9, 6, 10, 6.5, 11, 7, 12.5], length=2, model='additive', forecasts=4, origin=6)
    case('A constant series, multiplicative', values=[7.5] * 12, length=4, model='multiplicative', forecasts=4)
    case('A constant series, additive', values=[-3.25] * 10, length=5, model='additive', forecasts=2)
    case('Empty cells at the end', values=SHIPMENTS[:12] + [None, None], length=4, model='multiplicative', forecasts=2)
    case('A zero in an additive series', values=[0, 4, -2, 1, 2, 6, 0, 3, 4, 8, 2, 5], length=4, model='additive', forecasts=4)
    case('A billion off, additive', values=[1e9 + v for v in SHIPMENTS], length=4, model='additive', forecasts=4)
    case('A billion off, multiplicative', values=[1e9 + v for v in SHIPMENTS], length=4, model='multiplicative', forecasts=4)
    case('Near 1e150', values=[v * 1e150 for v in HANDBOOK], length=4, model='multiplicative', forecasts=4)
    case('Near 1e-150, additive', values=[v * 1e-150 for v in HANDBOOK], length=4, model='additive', forecasts=4)

    rng = random.Random(1960)
    for k in range(8):
        p = [2, 3, 4, 5, 6, 7, 12, 4][k]
        cycles = rng.randint(2, 6)
        n = p * cycles + rng.randint(0, p - 1)
        model = 'multiplicative' if k % 2 == 0 else 'additive'
        pattern = [rng.uniform(0.7, 1.3) for _ in range(p)]
        base, growth = rng.uniform(50, 500), rng.uniform(-0.01, 0.03)
        values = []
        for t in range(n):
            mean = base * (1 + growth) ** t
            v = mean * pattern[t % p] if model == 'multiplicative' else mean + 40 * (pattern[t % p] - 1)
            values.append(round(v * (1 + rng.gauss(0, 0.05)), 2))
        weights = [round(rng.uniform(0, 1), 2) for _ in range(3)]
        case(f'Random series {k + 1}', values=values, length=p, model=model, level=weights[0], trend=weights[1], seasonal=weights[2],
             forecasts=rng.randint(1, 2 * p), origin=rng.choice([None, n - rng.randint(0, p)]),
             confidence=rng.choice([0.8, 0.9, 0.95, 0.99]))

    # The optimal weights.
    case('Optimal weights: compressor shipments', optimize=True, values=SHIPMENTS, length=4, model='multiplicative', forecasts=4)
    case('Optimal weights: the e-Handbook sales', optimize=True, values=HANDBOOK, length=4, model='multiplicative', forecasts=4)
    case('Optimal weights: the coffee roastery', optimize=True, values=COFFEE, length=12, model='multiplicative', forecasts=12)
    case('Optimal weights: an additive series', optimize=True, values=[0, 4, -2, 1, 2, 6, 0, 3, 4, 8, 2, 5, 6, 9, 4, 7], length=4,
         model='additive', forecasts=4)
    # The gate review's two series, where a simplex held inside the cube stopped on a face of it: at
    # alpha = 0, where gamma has no effect (the least is at about 0.00856, 1, 0), and at gamma = 0
    # (the least at about 0.00541, 1, 0).
    case('Optimal weights: the level weight off 0', optimize=True, values=REVIEW_A, length=4, model='additive', forecasts=4)
    case('Optimal weights: the trend weight at 1', optimize=True, values=REVIEW_B, length=10, model='multiplicative', forecasts=10)

    json.dump({'source': 'scripts/references/winters.py (mpmath at 40 digits; the optimal weights by SciPy\'s L-BFGS-B and Newton\'s method at 60 digits)',
               'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
