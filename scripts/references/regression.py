"""
Reference values for StatLab's Stat › Regression › Fitted line plot
(crates/statlab-engine/src/regression.rs), worked out with mpmath at 100
significant digits from the methods common quality software's help documents:

- y = b0 + b1·x + … + bd·x^d (d = 1, 2 or 3) by least squares, solved from
  the normal equations at 100 digits (every double is exact in mpmath, and
  the raw powers of x a million off need 60 of them):
  b = (XᵀX)⁻¹Xᵀy, with p = d + 1 coefficients.
- SE(bk) = √(MSE·[(XᵀX)⁻¹]kk), t = bk/SE(bk) and its two-sided p-value on
  n − p degrees of freedom; S = √MSE, MSE = SSE/(n − p); R² = 1 − SSE/SST,
  R²(adj) = 1 − MSE/(SST/(n − 1)), PRESS = Σ(ei/(1 − hi))² and
  R²(pred) = 1 − PRESS/SST (none when a leverage is 1; PRESS is 0 when
  SSE is).
- The analysis of variance: the regression's SS = SST − SSE on d degrees of
  freedom with F = (SSR/d)/MSE; each power's sequential SS, SSE(k − 1) −
  SSE(k), tested by F = SSk/(SSE(k)/(n − k − 1)) on 1 and n − k − 1.
- The bands at 101 points from the smallest x to the largest and at the
  values asked for: ŷ ± t·S·√h and ŷ ± t·S·√(1 + h), h = x0ᵀ(XᵀX)⁻¹x0,
  t = t((1 + level)/2, n − p).
- An error sum of squares within (8ε)² of SST, ε = 2⁻⁵², is the doubles'
  rounding of points on the curve, and taken as 0.
- Each observation's leverage hi, residual ei and standardized residual
  ei/(S√(1 − hi)); it is unusual when |standardized| > 2 or
  hi > min(3p/n, 0.99).

The published checks: NIST StRD's certified Norris (linear) and Pontius
(quadratic) fits, to 13 of their 15 digits (NIST's are for the data's
decimals, which their doubles miss in the 17th digit); and StatLab's Learn article on the
fitted line plot, clamp force against torque on 16 bolts, to every digit it
prints (the line, S, R², R²(adj), the analysis of variance, the slope's and
intercept's standard errors, t and p, the fit at 40 N·m with its intervals,
the quadratic's coefficient, p-value and S).

The output is src/analyses/references/regression.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/regression.py > src/analyses/references/regression.json
"""
import json, math, sys
import mpmath as mp
import numpy as np

mp.mp.dps = 100
NIST = 'src/analyses/references/nist/regression'


def number(x):
    """A double for JSON, or None when it is past the doubles."""
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def t_sf(t, df):
    """P(T > t) for Student's t on df degrees of freedom."""
    t, df = mp.mpf(t), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def t_quantile(upper, df):
    """The t with P(T > t) = upper."""
    guess = mp.mpf(1)
    return mp.findroot(lambda t: t_sf(t, df) - upper, guess, tol=mp.mpf(10) ** -45)


def f_sf(f, d1, d2):
    f, d1, d2 = mp.mpf(f), mp.mpf(d1), mp.mpf(d2)
    return mp.betainc(d2 / 2, d1 / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def least_squares(x, y, degree):
    """b, (XᵀX)⁻¹ and SSE of y on 1, x, …, x^degree, at 100 digits."""
    p = degree + 1
    X = mp.matrix([[mp.mpf(v) ** k for k in range(p)] for v in x])
    Y = mp.matrix([mp.mpf(v) for v in y])
    inverse = (X.T * X) ** -1
    b = inverse * (X.T * Y)
    e = [Y[i] - mp.fsum(X[i, k] * b[k] for k in range(p)) for i in range(len(x))]
    return b, inverse, e, on_a_curve(mp.fsum(v * v for v in e), y)


ROUNDING = (8 * mp.mpf(2) ** -52) ** 2


def on_a_curve(sse, y):
    """An error sum of squares within (8ε)² of the total is the doubles' rounding: 0."""
    ybar = mp.fsum(mp.mpf(v) for v in y) / len(y)
    return mp.mpf(0) if sse <= ROUNDING * mp.fsum((mp.mpf(v) - ybar) ** 2 for v in y) else sse


def fitted_line(x, y, degree, confidence, predict=()):
    n, p = len(x), degree + 1
    # x in units of a power of two near its size (exact), so mpmath's LU sees no tiny pivot when
    # x is near 1e±200; each coefficient is then bk·2^(k·shift).
    shift = -math.frexp(max(abs(v) for v in x))[1]
    unscaled = x
    x = [math.ldexp(v, shift) for v in x]
    b, inverse, e, sse = least_squares(x, y, degree)
    ybar = mp.fsum(mp.mpf(v) for v in y) / n
    sst = mp.fsum((mp.mpf(v) - ybar) ** 2 for v in y)
    df = n - p
    mse = sse / df
    s = mp.sqrt(mse)

    def leverage(x0):
        row = [mp.mpf(x0) ** k for k in range(p)]
        return mp.fsum(row[i] * inverse[i, j] * row[j] for i in range(p) for j in range(p))

    coefficients = []
    for k in range(p):
        se = mp.sqrt(mse * inverse[k, k])
        t = b[k] / se if se > 0 else None
        scale = mp.mpf(2) ** (k * shift)
        coefficients.append({'power': k, 'coef': number(b[k] * scale), 'se': number(se * scale), 't': number(t), 'p': number(2 * t_sf(abs(t), df)) if t is not None else None})

    # Each lower degree's error, for the sequential tests.
    sse_by_degree = [sst] + [least_squares(x, y, k)[3] for k in range(1, degree)] + [sse]
    sequential = []
    for k in range(1, degree + 1):
        ss = sse_by_degree[k - 1] - sse_by_degree[k]
        dfk = n - k - 1
        f = ss / (sse_by_degree[k] / dfk) if sse_by_degree[k] > 0 else None
        sequential.append({'df': 1, 'ss': number(ss), 'ms': number(ss), 'f': number(f), 'p': number(f_sf(f, 1, dfk)) if f is not None else None})
    ssr = sst - sse
    f = (ssr / degree) / mse if mse > 0 else None

    h = [leverage(v) for v in x]
    fixed = any(1 - v <= mp.mpf('1e-12') for v in h)
    press = None if fixed else mp.mpf(0) if sse == 0 else mp.fsum((ei / (1 - hi)) ** 2 for ei, hi in zip(e, h))
    tq = t_quantile((1 - mp.mpf(confidence)) / 2, df)

    def at(x0, extrapolated):
        z0 = mp.mpf(x0) * mp.mpf(2) ** shift
        fit = mp.fsum(b[k] * z0 ** k for k in range(p))
        h0 = leverage(z0)
        se = s * mp.sqrt(h0)
        ci, pi = tq * se, tq * s * mp.sqrt(1 + h0)
        return {'x': float(x0), 'fit': number(fit), 'seFit': number(se), 'ciLower': number(fit - ci), 'ciUpper': number(fit + ci),
                'piLower': number(fit - pi), 'piUpper': number(fit + pi), 'extrapolated': extrapolated}

    lo, hi = min(unscaled), max(unscaled)
    zlo, zhi = min(x), max(x)
    curve = [at(math.ldexp(zlo + (zhi - zlo) * k / 100, -shift), False) for k in range(101)]
    standardized = [number(ei / (s * mp.sqrt(1 - hi))) if s > 0 and 1 - hi > mp.mpf('1e-12') else None for ei, hi in zip(e, h)]
    limit = min(3 * p / n, 0.99)
    unusual = []
    for i in range(n):
        large = standardized[i] is not None and abs(standardized[i]) > 2
        far = h[i] > limit
        if large or far:
            unusual.append({'row': i + 1, 'x': unscaled[i], 'y': y[i], 'fit': number(mp.mpf(y[i]) - e[i]), 'residual': number(e[i]),
                            'standardized': standardized[i], 'largeResidual': large, 'unusualX': bool(far)})
    return {
        'n': n, 'degree': degree, 'confidence': confidence, 'tValue': number(tq),
        'coefficients': coefficients,
        's': number(s), 'rSquared': number(1 - sse / sst) if sst > 0 else None,
        'rSquaredAdj': number(1 - mse / (sst / (n - 1))) if sst > 0 else None,
        'rSquaredPred': number(1 - press / sst) if press is not None and sst > 0 else None,
        'press': number(press),
        'regression': {'df': degree, 'ss': number(ssr), 'ms': number(ssr / degree), 'f': number(f), 'p': number(f_sf(f, degree, df)) if f is not None else None},
        'error': {'df': df, 'ss': number(sse), 'ms': number(mse), 'f': None, 'p': None},
        'total': {'df': n - 1, 'ss': number(sst), 'ms': None, 'f': None, 'p': None},
        'sequential': sequential,
        'xMin': lo, 'xMax': hi,
        'curve': curve,
        'predictions': [at(v, v < lo or v > hi) for v in predict],
        'fits': [number(mp.mpf(v) - ei) for v, ei in zip(y, e)],
        'residuals': [number(v) for v in e],
        'standardized': standardized,
        'leverage': [number(v) for v in h],
        'unusual': unusual,
    }


CASES = []


def case(name, x, y, degree, confidence=0.95, predict=()):
    out = fitted_line(x, y, degree, confidence, list(predict))
    CASES.append({'name': name, 'input': {'x': x, 'y': y, 'degree': degree, 'confidence': confidence, 'predict': list(predict)}, 'output': out})
    return out


def printed(value, shown, places):
    return abs(value - shown) <= 10 ** -places / 2 * (1 + 1e-9)


def nist(name):
    lines = open(f'{NIST}/{name}.dat').read().splitlines()
    certified = {}
    for line in lines[:60]:
        words = line.split()
        if len(words) == 3 and words[0][0] == 'B' and words[0][1:].isdigit():
            certified[words[0]] = (float(words[1]), float(words[2]))
        elif words[:1] == ['Standard'] and 'Deviation' in words and len(words) == 3:
            certified['s'] = float(words[2])
        elif words[:1] == ['R-Squared']:
            certified['r2'] = float(words[1])
    rows = [list(map(float, line.split())) for line in lines[60:] if line.split()]
    return [r[1] for r in rows], [r[0] for r in rows], certified


def close(a, b, rel):
    return abs(a - b) <= rel * abs(b)


# NIST StRD: Norris (linear) and Pontius (quadratic), to 13 of the 15 certified digits: NIST's
# values are for the data's decimals, and their doubles, a unit in the 17th digit off, move
# Norris's intercept and its standard deviation by 1e-14 (from the decimals themselves, mpmath
# gives every certified digit).
for name, degree in [('Norris', 1), ('Pontius', 2)]:
    x, y, certified = nist(name)
    out = case(f'NIST {name}', x, y, degree)
    for k in range(degree + 1):
        estimate, sd = certified[f'B{k}']
        assert close(out['coefficients'][k]['coef'], estimate, 5e-14), (name, k)
        assert close(out['coefficients'][k]['se'], sd, 5e-14), (name, k)
    assert close(out['s'], certified['s'], 5e-14) and close(out['rSquared'], certified['r2'], 5e-14), name

# The Learn article: clamp force (kN) against torque (N·m) on 16 bolts.
TORQUE = [20, 20, 25, 25, 30, 30, 35, 35, 40, 40, 45, 45, 50, 50, 55, 55]
FORCE = [9.6, 9.0, 12.2, 12.6, 15.6, 15.2, 17.0, 16.6, 20.9, 21.9, 22.3, 21.0, 23.5, 26.9, 27.4, 25.1]
TORQUE = [float(v) for v in TORQUE]
line = case('The Learn article: clamp force against torque', TORQUE, FORCE, 1, predict=[40.0])
c = line['coefficients']
assert printed(c[0]['coef'], 0.157, 3) and printed(c[1]['coef'], 0.4905, 4)
assert printed(line['s'], 1.202, 3) and printed(100 * line['rSquared'], 96.15, 2) and printed(100 * line['rSquaredAdj'], 95.87, 2)
assert printed(line['regression']['ss'], 505.19, 2) and printed(line['regression']['f'], 349.62, 2)
assert printed(line['error']['ss'], 20.23, 2) and printed(line['error']['ms'], 1.445, 3) and line['error']['df'] == 14
assert printed(c[1]['se'], 0.0262, 4) and printed(c[1]['t'], 18.70, 2)
assert printed(c[0]['se'], 1.029, 3) and printed(c[0]['p'], 0.881, 3)
at40 = line['predictions'][0]
assert printed(at40['fit'], 19.78, 2) and printed(at40['ciLower'], 19.12, 2) and printed(at40['ciUpper'], 20.44, 2)
assert printed(at40['piLower'], 17.11, 2) and printed(at40['piUpper'], 22.44, 2) and printed(line['tValue'], 2.145, 3)
assert printed(math.sqrt(line['rSquared']), 0.981, 3)
quadratic = case('The Learn article\'s quadratic', TORQUE, FORCE, 2, predict=[40.0])
assert printed(quadratic['coefficients'][2]['coef'], -0.00374, 5) and printed(quadratic['coefficients'][2]['p'], 0.161, 3)
assert printed(quadratic['s'], 1.153, 3)
case('The Learn article\'s cubic at 90%', TORQUE, FORCE, 3, confidence=0.9, predict=[17.5, 37.5, 60.0])

# Seeded data: lines, curves and noise.
rng = np.random.default_rng(20261222)
for i, (n, degree, confidence, spread, decimals) in enumerate([
    (8, 1, 0.95, 1.0, 2), (12, 2, 0.95, 0.5, 3), (30, 3, 0.99, 2.0, 1), (60, 1, 0.9, 5.0, 2),
    (25, 2, 0.95, 0.01, 4), (40, 3, 0.95, 10.0, 0), (15, 1, 0.8, 0.2, 3), (100, 2, 0.95, 1.0, 2),
]):
    x = [round(float(v), 2) for v in rng.uniform(-3, 12, n)]
    y = [round(1.5 - 0.8 * v + 0.12 * v * v * (degree > 1) - 0.01 * v ** 3 * (degree > 2) + spread * float(rng.standard_normal()), decimals) for v in x]
    case(f'Seeded data {i + 1}', x, y, degree, confidence, predict=[0.0, 5.5, 15.0])

# Replicates at each x (every x three times), and a quadratic through them.
xs = [float(v) for v in [1, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 4]]
ys = [2.1, 2.4, 1.9, 3.8, 4.1, 4.0, 5.2, 5.9, 5.5, 6.1, 6.4, 6.0]
case('Replicates at each x', xs, ys, 2)
# A cubic on x a million off: the raw powers' matrix has a condition number near 10^30.
xs = [1e6 + k for k in range(20)]
ys = [round(3 + 0.5 * k - 0.04 * k * k + 0.001 * k ** 3 + 0.05 * math.sin(k), 4) for k in range(20)]
case('A cubic on x a million off', xs, ys, 3, predict=[1e6 + 9.5])
# Values near 1e200 and 1e-200 (a power of two apart from the seeded data 1).
base = CASES[4]['input']
case('x near 1e200, y near 1e-200', [math.ldexp(v, 664) for v in base['x']], [math.ldexp(v, -664) for v in base['y']], 1)
case('x near 1e-200, y near 1e200', [math.ldexp(v, -664) for v in base['x']], [math.ldexp(v, 664) for v in base['y']], 1)
# An exact line: no error.
case('Points exactly on a line', [1.0, 2.0, 3.0, 4.0, 5.0], [5.0, 8.0, 11.0, 14.0, 17.0], 1)
# The fewest observations: three for a line.
case('Three points for a line', [1.0, 2.0, 4.0], [1.0, 3.0, 2.5], 1)
# A point that fixes the fit (a quadratic with one value at its third x): its leverage is 1.
case('A point with leverage 1', [0.0, 0.0, 1.0, 1.0, 2.0], [1.0, 1.4, 2.0, 2.6, 5.0], 2)
# An outlier and a far x.
case('An outlier and a far x', [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 30.0],
     [2.0, 4.1, 5.9, 8.2, 10.1, 11.8, 20.0, 16.1, 18.0, 60.5], 1)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
