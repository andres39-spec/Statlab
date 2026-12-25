"""Reference values for trend analysis (P9, Stat › Time Series › Trend analysis), by exact
fractions and mpmath at 50 digits.

A series y₁, …, yₙ in time order, t = 1, 2, …, n, and one of four trend models fitted by least
squares to the values before the forecast origin (a missing value is left out of the fit and keeps
its place in time):

- Linear, ŷₜ = b₀ + b₁·t, and quadratic, ŷₜ = b₀ + b₁·t + b₂·t²: the normal equations solved in
  exact fractions from the data's binary values (any textbook on regression, such as Draper and
  Smith, Applied Regression Analysis, 3rd ed., 1998, ch. 1 and 12).
- Exponential growth, ŷₜ = b₀·b₁ᵗ: the b₀ and b₁ that minimize Σ(yₜ − b₀·b₁ᵗ)² on the data's own
  scale (nonlinear least squares, not a straight line through ln yₜ), found by mpmath's findroot on
  the gradient's two equations from SciPy's curve_fit, and checked to be a minimum.
- S-curve, the Pearl-Reed logistic ŷₜ = 10ᵃ / (b₀ + b₁·b₂ᵗ) (Pearl and Reed, "On the rate of
  growth of the population of the United States since 1790", PNAS 6, 1920, 275–288): a is the
  smallest whole number with 10ᵃ at or above the largest value, a scale that changes no fit, and
  b₀, b₁ and b₂ minimize Σ(yₜ − ŷₜ)², found by findroot on the gradient's three equations from
  SciPy's least_squares, and checked to be a minimum. The intercept is 10ᵃ/(b₀ + b₁), the asymptote
  10ᵃ/b₀ (none when b₀ ≤ 0, a curve with no ceiling) and the asymptotic rate b₂.

The fits are ŷₜ at every t up to the origin, the residuals yₜ − ŷₜ, and the accuracy measures as
common quality software defines them: MAPE = 100·Σ|eₜ/yₜ|/n over the values that are not 0,
MAD = Σ|eₜ|/n and MSD = Σeₜ²/n, with n the values fitted. The forecasts are ŷₜ at the periods
after the origin.

The cases: the Learn article's fasteners (trend-analysis.md, 24 months of orders) by each model;
the United States' census population, 1790 to 1950 (U.S. Census Bureau, in millions, as Pearl and
Reed fitted it through 1910), by the S-curve and the exponential growth; seeded series of every
shape; and the edges: missing values, the fewest values, an origin, a constant series, values near
1e±150 and a billion off.

The output is src/analyses/references/trend-analysis.json. Run from the repository root:

    python3 scripts/references/trendAnalysis.py > src/analyses/references/trend-analysis.json
"""
import json, math, random, sys
from fractions import Fraction
import numpy as np
from scipy.optimize import curve_fit, least_squares
from mpmath import mp, mpf, findroot, matrix, log10, ceil

mp.dps = 50


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def solve(a, b):
    """Gaussian elimination in exact fractions."""
    n = len(b)
    m = [row[:] + [b[i]] for i, row in enumerate(a)]
    for c in range(n):
        p = next(r for r in range(c, n) if m[r][c] != 0)
        m[c], m[p] = m[p], m[c]
        for r in range(n):
            if r != c and m[r][c] != 0:
                f = m[r][c] / m[c][c]
                m[r] = [x - f * y for x, y in zip(m[r], m[c])]
    return [m[i][n] / m[i][i] for i in range(n)]


def polynomial(ts, ys, degree):
    """Least squares on 1, t, t² in exact fractions."""
    cols = [[Fraction(t) ** k for t in ts] for k in range(degree + 1)]
    yf = [Fraction(y) for y in ys]
    a = [[sum(x * z for x, z in zip(ci, cj)) for cj in cols] for ci in cols]
    b = [sum(x * y for x, y in zip(ci, yf)) for ci in cols]
    return solve(a, b)


def exponential(ts, ys):
    t = np.array(ts, float)
    y = np.array(ys, float)
    c1, c0 = np.polyfit(t, np.log(y), 1)
    (g0, g1), _ = curve_fit(lambda t, b0, b1: b0 * b1 ** t, t, y, p0=[math.exp(c0), math.exp(c1)], maxfev=20000)
    # Solved on the values scaled by a power of two (exactly), so findroot's steps suit any size.
    S = mpf(2) ** int(math.floor(math.log2(max(ys))))
    T = [mpf(v) for v in ts]
    Y = [mpf(v) / S for v in ys]
    g0 /= float(S)

    def grad(b0, b1):
        r = [yv - b0 * b1 ** tv for tv, yv in zip(T, Y)]
        return [sum(rv * b1 ** tv for rv, tv in zip(r, T)), sum(rv * b0 * tv * b1 ** (tv - 1) for rv, tv in zip(r, T))]

    b0, b1 = findroot(grad, (mpf(g0), mpf(g1)), tol=mpf(10) ** -80, maxsteps=200)
    # A minimum: the Hessian of Σr² is positive definite there.
    h = mp.diff(lambda u, v: sum((yv - u * v ** tv) ** 2 for tv, yv in zip(T, Y)), (b0, b1), (2, 0)), \
        mp.diff(lambda u, v: sum((yv - u * v ** tv) ** 2 for tv, yv in zip(T, Y)), (b0, b1), (1, 1)), \
        mp.diff(lambda u, v: sum((yv - u * v ** tv) ** 2 for tv, yv in zip(T, Y)), (b0, b1), (0, 2))
    check(h[0] > 0 and h[0] * h[2] - h[1] ** 2 > 0, 'exponential minimum')
    return [b0 * S, b1]


def power_of_ten(ys):
    top = max(Fraction(y) for y in ys)
    a = int(ceil(log10(mpf(top.numerator) / top.denominator)))
    while Fraction(10) ** (a - 1) >= top:
        a -= 1
    while Fraction(10) ** a < top:
        a += 1
    return a


def s_curve(ts, ys):
    a = power_of_ten(ys)
    scale = max(ys)
    t = np.array(ts, float)
    u = np.array(ys, float) / scale
    tc = t - t.mean()

    def model(p, tt):
        return 1.0 / (p[0] + p[1] * np.exp(p[2] * tt))

    # A start from the line through ln(K/u − 1) for a ceiling K a little above the data.
    best = None
    for k in [1.0001, 1.001, 1.01, 1.05, 1.1, 1.3, 1.6, 2, 3, 5, 10]:
        z = np.log(k / u - 1)
        c, lq = np.polyfit(tc, z, 1)
        p0 = [1 / k, math.exp(lq) / k, c]
        fit = least_squares(lambda p: model(p, tc) - u, p0, xtol=1e-15, ftol=1e-15, gtol=1e-15, max_nfev=20000)
        if best is None or fit.cost < best.cost:
            best = fit
    p, q, c = best.x
    # Solved on the values scaled by a power of two (exactly), which leaves b₀, b₁ and b₂ as they are
    # and scales 10ᵃ alike.
    S = mpf(2) ** int(math.floor(math.log2(max(ys))))
    T = [mpf(v) for v in ts]
    Y = [mpf(v) / S for v in ys]
    K = mpf(10) ** a / S
    tbar = mpf(sum(Fraction(v) for v in ts) / len(ts))
    # In the article's form: b₀ = 10ᵃ·p/scale, b₁ = 10ᵃ·q·e^(−c·t̄)/scale, b₂ = e^c.
    g = (K * S * mpf(p) / mpf(scale), K * S * mpf(q) * mp.exp(-mpf(c) * tbar) / mpf(scale), mp.exp(mpf(c)))

    def sse(b0, b1, b2):
        return sum((yv - K / (b0 + b1 * b2 ** tv)) ** 2 for tv, yv in zip(T, Y))

    def grad(b0, b1, b2):
        out = [mpf(0)] * 3
        for tv, yv in zip(T, Y):
            d = b0 + b1 * b2 ** tv
            f = K / d
            r = yv - f
            # ∂f/∂θ = −K/d² · ∂d/∂θ
            dd = [mpf(1), b2 ** tv, b1 * tv * b2 ** (tv - 1)]
            for i in range(3):
                out[i] += r * K / d ** 2 * dd[i]
        return out

    b = findroot(grad, g, tol=mpf(10) ** -70, maxsteps=200)
    b = [b[0], b[1], b[2]]
    hess = matrix(3, 3)
    for i in range(3):
        for j in range(3):
            order = [0, 0, 0]
            order[i] += 1
            order[j] += 1
            hess[i, j] = mp.diff(sse, tuple(b), tuple(order))
    check(hess[0, 0] > 0 and hess[0, 0] * hess[1, 1] - hess[0, 1] ** 2 > 0 and mp.det(hess) > 0, 's-curve minimum')
    return b, a


def evaluate(model, coef, a, t):
    if model in ('linear', 'quadratic'):
        return sum(c * Fraction(t) ** k for k, c in enumerate(coef))
    t = mpf(t)
    if model == 'exponential':
        return coef[0] * coef[1] ** t
    return mpf(10) ** a / (coef[0] + coef[1] * coef[2] ** t)


def num(x):
    if isinstance(x, Fraction):
        return float(x)
    return float(x)


cases = []


def case(name, values, model, forecasts=0, origin=None, check_fn=None):
    end = origin if origin is not None else len(values)
    used = values[:end]
    pairs = [(t + 1, y) for t, y in enumerate(used) if y is not None]
    ts = [p[0] for p in pairs]
    ys = [p[1] for p in pairs]
    power = None
    if model == 'linear':
        coef = polynomial(ts, ys, 1)
    elif model == 'quadratic':
        coef = polynomial(ts, ys, 2)
    elif model == 'exponential':
        coef = exponential(ts, ys)
    else:
        coef, power = s_curve(ts, ys)
    fits = [evaluate(model, coef, power, t) for t in range(1, end + 1)]
    residuals = [None if y is None else (Fraction(y) - f if isinstance(f, Fraction) else mpf(y) - f) for y, f in zip(used, fits)]
    errors = [r for r in residuals if r is not None]
    nz = [(r, y) for r, y in zip(residuals, used) if r is not None and y != 0]
    n = len(errors)
    mape = None if not nz else 100 * sum(abs(r / (Fraction(y) if isinstance(r, Fraction) else mpf(y))) for r, y in nz) / len(nz)
    mad = sum(abs(r) for r in errors) / n
    msd = sum(r * r for r in errors) / n
    out = {
        'model': model,
        'coefficients': [num(c) for c in coef],
        'power': power,
        'fits': [num(f) for f in fits],
        'residuals': [None if r is None else num(r) for r in residuals],
        'mape': None if mape is None else num(mape),
        'mad': num(mad),
        'msd': num(msd),
        'n': n,
        'forecastPeriods': list(range(end + 1, end + forecasts + 1)),
        'forecasts': [num(evaluate(model, coef, power, t)) for t in range(end + 1, end + forecasts + 1)],
    }
    if model == 'exponential':
        out['growth'] = num(coef[1] - 1)
    if model == 'scurve':
        k = mpf(10) ** power
        out['intercept'] = num(k / (coef[0] + coef[1]))
        # No ceiling when b₀ ≤ 0: the curve then rises without bound.
        out['asymptote'] = num(k / coef[0]) if coef[0] > 0 else None
        out['rate'] = num(coef[2])
    if check_fn:
        check_fn(out)
    inp = {'values': values, 'model': model, 'forecasts': forecasts}
    if origin is not None:
        inp['origin'] = origin
    cases.append({'name': name, 'input': inp, 'output': out})
    return out


def main():
    orders = [475, 385, 461, 451, 465, 482, 455, 507, 505, 611, 556, 557,
              573, 579, 585, 615, 650, 650, 693, 684, 706, 757, 753, 749]

    def linear_check(o):
        check(f"{o['coefficients'][0]:.3f}" == '393.605' and f"{o['coefficients'][1]:.3f}" == '14.858', 'fasteners linear')
    case('The fasteners, linear (the Learn article)', orders, 'linear', 6, check_fn=linear_check)
    case('The fasteners, quadratic (the Learn article)', orders, 'quadratic', 6)
    case('The fasteners, exponential growth (the Learn article)', orders, 'exponential', 6)
    case('The fasteners, S-curve (the Learn article)', orders, 'scurve', 6)

    census = [3.929, 5.308, 7.240, 9.638, 12.866, 17.069, 23.192, 31.443, 38.558, 50.189, 62.980, 76.212,
              92.228, 106.022, 123.203, 132.165, 151.326]
    case('The census of the United States, 1790 to 1950, S-curve', census, 'scurve', 3)
    case('The census through 1910, S-curve, origin 13', census, 'scurve', 4, origin=13)
    case('The census, exponential growth', census, 'exponential', 2)

    rng = random.Random(20261224)
    for k in range(4):
        n = rng.randint(12, 40)
        b0, b1 = rng.uniform(50, 500), rng.uniform(-5, 15)
        ys = [round(b0 + b1 * t + rng.gauss(0, 8), 2) for t in range(1, n + 1)]
        case(f'Seeded line {k + 1}', ys, 'linear', rng.randint(0, 8))
        ys = [round(b0 + b1 * t - 0.3 * t * t + rng.gauss(0, 5), 2) for t in range(1, n + 1)]
        case(f'Seeded curve {k + 1}', ys, 'quadratic', rng.randint(0, 8))
        g = rng.uniform(0.97, 1.06)
        ys = [round(b0 * g ** t * math.exp(rng.gauss(0, 0.03)), 3) for t in range(1, n + 1)]
        case(f'Seeded growth {k + 1}', ys, 'exponential', rng.randint(0, 8))
        top, mid, w = rng.uniform(100, 900), rng.uniform(n * 0.35, n * 0.65), rng.uniform(n / 10, n / 5)
        ys = [round(top / (1 + math.exp(-(t - mid) / w)) * math.exp(rng.gauss(0, 0.02)), 3) for t in range(1, n + 1)]
        case(f'Seeded S-curve {k + 1}', ys, 'scurve', rng.randint(0, 8))

    decline = [round(820 * 0.95 ** t * (1 + 0.02 * math.sin(t)), 2) for t in range(1, 21)]
    case('A decline, exponential growth below 1', decline, 'exponential', 4)
    falling = [round(50 + 400 / (1 + math.exp((t - 12) / 3)), 2) for t in range(1, 25)]
    case('A falling S-curve', falling, 'scurve', 3)

    gaps = orders[:]
    gaps[3] = None
    gaps[10] = None
    case('Missing values, linear', gaps, 'linear', 3)
    case('Missing values, quadratic', gaps, 'quadratic', 3)
    case('Missing values, exponential growth', gaps, 'exponential', 3)
    case('Missing values, S-curve', [None if i in (2, 7) else v for i, v in enumerate(census)], 'scurve', 2)
    case('An origin, linear', orders, 'linear', 6, origin=18)
    case('An origin, exponential growth', orders, 'exponential', 6, origin=18)
    case('The fewest values, linear', [3.5, 4.25, 6.0], 'linear', 2)
    case('The fewest values, quadratic', [3.5, 4.25, 6.0, 9.5], 'quadratic', 2)
    case('The fewest values, exponential growth', [3.5, 4.25, 6.0], 'exponential', 2)
    case('A constant series, linear', [7.25] * 6, 'linear', 2)
    case('A constant series, quadratic', [7.25] * 6, 'quadratic', 2)
    case('A constant series, exponential growth', [7.25] * 6, 'exponential', 2)
    case('An exact line', [2 + 3 * t for t in range(1, 11)], 'linear', 2)
    case('Zeros left out of MAPE', [0, 2, 1, 4, 0, 5, 7, 6], 'linear', 1)
    case('A billion off, linear', [1e9 + v for v in orders], 'linear', 3)
    case('A billion off, quadratic', [1e9 + v for v in orders], 'quadratic', 3)
    case('Values near 1e-150, linear', [v * 1e-150 for v in orders], 'linear', 3)
    case('Values near 1e150, quadratic', [v * 1e150 for v in orders], 'quadratic', 3)
    case('Values near 1e-150, exponential growth', [v * 1e-150 for v in orders], 'exponential', 3)
    case('Values near 1e150, exponential growth', [v * 1e150 for v in orders], 'exponential', 3)
    case('Values near 1e-150, S-curve', [v * 1e-150 for v in census], 'scurve', 3)
    case('Values near 1e150, S-curve', [v * 1e150 for v in census], 'scurve', 3)

    json.dump({'source': 'scripts/references/trendAnalysis.py (exact fractions and mpmath at 50 digits)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
