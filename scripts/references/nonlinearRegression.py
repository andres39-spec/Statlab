"""Reference values for nonlinear regression (P11), worked out by mpmath at 60 digits.

The methods, as common quality software's help describes them and Bates and Watts, Nonlinear
Regression Analysis and Its Applications (Wiley, 1988), sections 2.2 to 2.5 and 6.1, give them:
- The estimates minimize SSE = Σ(yᵢ − f(xᵢ, θ))²; S = √(SSE/(n − p)), p the parameters that are not
  locked; SE(θ̂ₖ) = S·√[(JᵀJ)⁻¹]ₖₖ, J the derivatives of the fits at θ̂; the correlation of two
  estimates from (JᵀJ)⁻¹.
- Wald's interval θ̂ₖ ± t·SE, and the profile likelihood interval: the values of θₖ at which the
  least sum of squares over the other parameters is SSE + t²·S², t = t(1 − α/2, n − p).
- The curve at x₀: f(x₀, θ̂) ± t·S·√h and ± t·S·√(1 + h), h = v₀ᵀ(JᵀJ)⁻¹v₀.
- With repeated settings, the pure error Σ(yᵢ − ȳ of its setting)² and the lack of fit SSE less it.

How it is worked here, apart from the engine's way: every derivative is a central difference of the
curve itself, with a step of 10⁻²⁰ of the parameter in 60-digit arithmetic (the engine differentiates
the formula), the normal equations are solved by mpmath's LU decomposition (the engine works by QR in
double-double), the least squares is the root of the gradient by Newton's method with a Jacobian of
differences, and each profile limit is the root in θₖ alone, by the secant method, of the least sum
of squares with it held, found anew for every trial value (the engine solves Venzon and Moolgavkar's
equations). The data are the decimals as written.

The curves were drawn here with seeded errors, except the Learn article's cure study and the
Puromycin data (Treloar's, as Bates and Watts print them in their Appendix A1.3), whose estimates
are worked out here, not quoted. The published reference for the least squares itself is NIST's
certified values for its 27 sets, which crates/statlab-core/tests/curve_fit.rs holds.

The output is src/analyses/references/nonlinear-regression.json. Run from the repository root:

    python3 scripts/references/nonlinearRegression.py > src/analyses/references/nonlinear-regression.json
"""
import json
import math
import random
import sys

import mpmath as mp

mp.mp.dps = 60
exp, log = mp.exp, mp.log


def num(v):
    return mp.mpf(repr(float(v))) if not isinstance(v, mp.mpf) else v


def check(ok, what):
    if not ok:
        sys.exit(f'check failed: {what}')


def t_quantile(level, df):
    """t(1 − α/2, df), α = 1 − level."""
    tail = (1 - num(level)) / 2
    upper = lambda t: mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return mp.findroot(lambda t: mp.log(upper(t) / tail), mp.mpf(2) + mp.mpf(4) / df)


def f_tail(f, d1, d2):
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def solve(A, b, size):
    """A·x = b by LU decomposition, its unknowns in units of 1/size (the parameters' sizes may be
    hundreds of powers of ten apart)."""
    m = len(size)
    B = mp.matrix(m, m)
    for i in range(m):
        for j in range(m):
            B[i, j] = A[i, j] / (size[i] * size[j])
    x = mp.lu_solve(B, mp.matrix([v / own for v, own in zip(b, size)]))
    return [v / own for v, own in zip(x, size)]


class Fit:
    """A curve f(row, θ) with some parameters held: `free` lists the others."""

    def __init__(self, f, rows, y, theta, free, bounds=None):
        self.f, self.rows, self.y, self.theta, self.free = f, rows, y, list(theta), list(free)

    def slopes(self, row, theta, own):
        out = []
        for k in own:
            h = mp.mpf(10) ** -20 * (abs(theta[k]) or 1)
            up, down = list(theta), list(theta)
            up[k] += h
            down[k] -= h
            out.append((self.f(row, up) - self.f(row, down)) / (2 * h))
        return out

    def sse(self, theta):
        return mp.fsum((y - self.f(row, theta)) ** 2 for row, y in zip(self.rows, self.y))

    def table(self, theta, own):
        return [self.slopes(row, theta, own) for row in self.rows], [y - self.f(row, theta) for row, y in zip(self.rows, self.y)]

    def least(self, theta, own):
        """The least squares over `own` from a point near it: Newton's method on the gradient,
        its Jacobian by differences; Marquardt's steps first, until they are small."""
        theta = list(theta)
        if not own:
            return theta, self.sse(theta)
        now, damping = self.sse(theta), mp.mpf(10) ** -3
        for _ in range(500):
            J, e = self.table(theta, own)
            m = len(own)
            A = mp.matrix(m, m)
            g = mp.matrix(m, 1)
            for i in range(m):
                g[i] = mp.fsum(row[i] * r for row, r in zip(J, e))
                for j in range(m):
                    A[i, j] = mp.fsum(row[i] * row[j] for row in J)
            size = [mp.sqrt(A[i, i]) for i in range(m)]
            if now == 0 or max(abs(g[i]) / (size[i] * mp.sqrt(now)) for i in range(m)) < mp.mpf(10) ** -9:
                break
            while True:
                B = A.copy()
                for i in range(m):
                    B[i, i] *= 1 + damping
                step = solve(B, g, size)
                trial = list(theta)
                for k, s in zip(own, step):
                    trial[k] += s
                there = self.sse(trial)
                if there < now:
                    theta, now, damping = trial, there, damping / 10
                    break
                damping *= 10
                check(damping < mp.mpf(10) ** 40, 'a Marquardt step')
        # Newton's method on ∂SSE/∂θ = 0, with the second derivatives by differences.
        for _ in range(60):
            m = len(own)

            def gradient(point):
                J, e = self.table(point, own)
                return [mp.fsum(row[i] * r for row, r in zip(J, e)) for i in range(m)]

            g = gradient(theta)
            H = mp.matrix(m, m)
            for j, k in enumerate(own):
                h = mp.mpf(10) ** -12 * (abs(theta[k]) or 1)
                up, down = list(theta), list(theta)
                up[k] += h
                down[k] -= h
                a, b = gradient(up), gradient(down)
                for i in range(m):
                    H[i, j] = (a[i] - b[i]) / (2 * h)
            step = solve(H, [-v for v in g], size)
            for k, s in zip(own, step):
                theta[k] += s
            if max(abs(s) / (abs(theta[k]) or 1) for k, s in zip(own, step)) < mp.mpf(10) ** -28:
                return theta, self.sse(theta)
        sys.exit('check failed: Newton’s method did not settle')


def rounded(v):
    return None if v is None else float(v)


def solve_case(name, f, formula, predictors, x, y, parameters, truth=None, algorithm='levenberg-marquardt', level=0.95, predict=(),
               at_limit=None, open_ends=(), others=(), best=False):
    """One case: `parameters` as the engine takes them; `at_limit` {k: −1 or 1} the parameters whose
    least squares is at a limit; `open_ends` {(k, side)} the profile limits that do not exist."""
    at_limit = at_limit or {}
    n = len(y)
    rows = [[num(column[i]) for column in x] for i in range(n)]
    Y = [num(v) for v in y]
    start = [num(v) for v in (truth or [own['start'] for own in parameters])]
    locked = [own.get('locked', False) for own in parameters]
    for k, own in enumerate(parameters):
        if locked[k]:
            start[k] = num(own['start'])
        if k in at_limit:
            start[k] = num(own['lower'] if at_limit[k] < 0 else own['upper'])
    free = [k for k in range(len(parameters)) if not locked[k] and k not in at_limit]
    fit = Fit(f, rows, Y, start, free)
    theta, sse = fit.least(start, free)
    count = sum(not own for own in locked)
    df = n - count
    exact = sse < mp.mpf(10) ** -28 * max(abs(v) for v in Y) ** 2
    if exact:
        sse = mp.mpf(0)
    # At a limit the sum of squares would fall beyond it.
    for k, side in at_limit.items():
        J, e = fit.table(theta, [k])
        check(side * mp.fsum(row[0] * r for row, r in zip(J, e)) > 0, f'{name}: the limit of parameter {k}')
    mse = sse / df
    s = mp.sqrt(mse)
    t = t_quantile(level, df)
    J, e = fit.table(theta, free)
    m = len(free)
    A = mp.matrix(m, m)
    for i in range(m):
        for j in range(m):
            A[i, j] = mp.fsum(row[i] * row[j] for row in J)
    size = [mp.sqrt(A[i, i]) for i in range(m)]
    inverse = mp.matrix(m, m)
    for j in range(m):
        for i, v in enumerate(solve(A, [int(i == j) for i in range(m)], size)):
            inverse[i, j] = v
    rise = t * t * mse

    def limit(k, side):
        """The profile likelihood limit: the secant method on √(SSE(θₖ) − SSE) from Wald's end."""
        if exact:
            return theta[k]
        if (k, side) in open_ends:
            # The sum of squares stays below the target however far.
            held = theta
            for distance in (1, 10, 100, 1000, 10000):
                value = theta[k] + side * distance * abs(theta[k])
                near = list(held)
                near[k] = value
                held, there = fit.least(near, [j for j in free if j != k])
                check(there < sse + rise, f'{name}: parameter {k} has a limit after all')
            return None
        i = free.index(k)
        half = t * s * mp.sqrt(inverse[i, i])
        others = [j for j in free if j != k]
        state = {'near': list(theta)}

        def root(value):
            near = list(state['near'])
            moved = value - near[k]
            for j in others:
                near[j] += moved * inverse[free.index(j), i] / inverse[i, i]
            near[k] = value
            state['near'], there = fit.least(near, others)
            return mp.sqrt(max(there - sse, 0))

        a, fa = theta[k], mp.mpf(0)
        want = mp.sqrt(rise)
        # Outward in steps of a quarter of Wald's half-width, or 2/37 of the estimate where that
        # is less (never landing on 0, where a curve may break), until the target is passed.
        stride = min(half / 4, 2 * abs(theta[k]) / 37)
        b = a
        for _ in range(400):
            b = b + side * stride
            fb = root(b)
            if fb >= want:
                break
            a, fa = b, fb
        else:
            sys.exit(f'check failed: {name}: no limit of parameter {k}')
        for _ in range(100):
            c = b + (want - fb) * (b - a) / (fb - fa)
            fc = root(c)
            a, fa, b, fb = b, fb, c, fc
            if abs(b - a) < mp.mpf(10) ** -25 * half or fb == fa:
                break
        return b

    out = []
    for k, own in enumerate(parameters):
        row = {'name': own['name'], 'start': own['start'], 'estimate': rounded(theta[k]), 'se': None, 'lower': None, 'upper': None,
               'waldLower': None, 'waldUpper': None, 'locked': locked[k], 'atLimit': at_limit.get(k, 0)}
        if k in free:
            i = free.index(k)
            se = s * mp.sqrt(inverse[i, i])
            row.update(se=rounded(se), lower=rounded(limit(k, -1)), upper=rounded(limit(k, 1)), waldLower=rounded(theta[k] - t * se),
                       waldUpper=rounded(theta[k] + t * se))
        out.append(row)

    def variance(row):
        v = mp.matrix(fit.slopes(row, theta, free))
        return (v.T * inverse * v)[0]

    leverage = [variance(row) for row in rows]
    ranges = [(min(r[j] for r in rows), max(r[j] for r in rows)) for j in range(len(x))]

    def at(row):
        value, h = f(row, theta), variance(row)
        ci, pi = t * s * mp.sqrt(h), t * s * mp.sqrt(1 + h)
        return {'x': [float(v) for v in row], 'fit': rounded(value), 'seFit': rounded(s * mp.sqrt(h)), 'ciLower': rounded(value - ci),
                'ciUpper': rounded(value + ci), 'piLower': rounded(value - pi), 'piUpper': rounded(value + pi),
                'extrapolated': any(v < low or v > high for v, (low, high) in zip(row, ranges))}

    # The straight line, for one predictor.
    line = None
    if len(x) == 1:
        mx, my = mp.fsum(r[0] for r in rows) / n, mp.fsum(Y) / n
        sxx = mp.fsum((r[0] - mx) ** 2 for r in rows)
        sxy = mp.fsum((r[0] - mx) * (v - my) for r, v in zip(rows, Y))
        line = mp.sqrt((mp.fsum((v - my) ** 2 for v in Y) - sxy ** 2 / sxx) / (n - 2))
    # The lack of fit.
    settings = {}
    for row, v in zip(rows, Y):
        settings.setdefault(tuple(row), []).append(v)
    lack = pure = None
    if count < len(settings) < n:
        pure_ss = mp.fsum((v - mp.fsum(own) / len(own)) ** 2 for own in settings.values() for v in own)
        df_pure = n - len(settings)
        df_lack = df - df_pure
        lack_ss = sse - pure_ss
        ratio = (lack_ss / df_lack) / (pure_ss / df_pure)
        lack = {'df': df_lack, 'ss': rounded(lack_ss), 'ms': rounded(lack_ss / df_lack), 'f': rounded(ratio), 'p': rounded(f_tail(ratio, df_lack, df_pure))}
        pure = {'df': df_pure, 'ss': rounded(pure_ss), 'ms': rounded(pure_ss / df_pure), 'f': None, 'p': None}
    result = {
        'n': n, 'confidence': level, 'tValue': rounded(t), 'parameters': out, 'free': free,
        'correlations': [[rounded(inverse[i, j] / mp.sqrt(inverse[i, i] * inverse[j, j])) for j in range(m)] for i in range(m)],
        'sse': rounded(sse), 'dfError': df, 'mse': rounded(mse), 's': rounded(s), 'lineS': rounded(line), 'lackOfFit': lack, 'pureError': pure,
        'predictions': [at([num(v) for v in row]) for row in predict],
        'fits': [rounded(f(row, theta)) for row in rows], 'residuals': [rounded(v) for v in e],
        'standardized': [None if exact else rounded(r / (s * mp.sqrt(1 - h))) for r, h in zip(e, leverage)],
        'leverage': [rounded(h) for h in leverage],
    }
    cases.append({
        'name': name,
        'input': {'formula': formula, 'predictors': predictors, 'x': x, 'y': y, 'parameters': parameters, 'algorithm': algorithm,
                  'confidence': level, 'predict': [list(row) for row in predict], 'others': [list(p) for p in others], 'best': best},
        'output': result,
    })
    return theta, s


def free_parameters(*starts, first='θ'):
    return [{'name': f'{first}{k + 1}', 'start': v} for k, v in enumerate(starts)]


def drawn(f, xs, truth, sd, seed, places):
    """The curve at xs with normal errors of standard deviation sd, rounded."""
    source = random.Random(seed)
    return [round(float(f([num(x)], [num(v) for v in truth])) + source.gauss(0, sd), places) for x in xs]


cases = []

# The Learn article's cure study.
CURE_X = list(range(2, 25, 2))
CURE_Y = [4.4, 8.2, 9.2, 12.7, 13.4, 14.3, 15.1, 15.7, 16.6, 17.5, 17.7, 18.0]
rise = lambda r, a: a[0] * (1 - exp(-a[1] * r[0]))
theta, s = solve_case('The Learn article’s cure study', rise, 'θ1*(1 - exp(-θ2*x))', [['Cure time', 'x']], [CURE_X], CURE_Y,
                      free_parameters(18, 0.1), algorithm='gauss-newton', predict=[[15], [30]])
# The numbers the article prints.
own = cases[-1]['output']['parameters']
for got, printed, places in [(own[0]['estimate'], 18.579, 3), (own[0]['se'], 0.423, 3), (own[0]['waldLower'], 17.636, 3),
                             (own[0]['waldUpper'], 19.523, 3), (own[1]['estimate'], 0.12856, 5), (own[1]['se'], 0.00803, 5),
                             (own[1]['waldLower'], 0.11066, 5), (own[1]['waldUpper'], 0.14646, 5), (float(s), 0.505, 3)]:
    check(round(got, places) == printed, f'the article’s {printed}, here {got}')
# The same curve written with the time to 90% of the level as its parameter.
solve_case('The cure study by its time to 90%', lambda r, a: a[0] * (1 - mp.mpf('0.1') ** (r[0] / a[1])), 'level*(1 - 0.1^(x/t90))',
           [['Cure time', 'x']], [CURE_X], CURE_Y, [{'name': 'level', 'start': 18}, {'name': 't90', 'start': 20}], level=0.9)

# Reaction velocity against concentration of an enzyme treated with Puromycin, each setting twice.
PURO_X = [0.02, 0.02, 0.06, 0.06, 0.11, 0.11, 0.22, 0.22, 0.56, 0.56, 1.10, 1.10]
PURO_Y = [76, 47, 97, 107, 123, 139, 159, 152, 191, 201, 207, 200]
solve_case('Bates and Watts’s Puromycin, treated', lambda r, a: a[0] * r[0] / (a[1] + r[0]), 'θ1*x/(θ2 + x)', [['conc', 'x']], [PURO_X],
           PURO_Y, free_parameters(205, 0.08), algorithm='gauss-newton', predict=[[0.4], [2]])

asymptotic = lambda r, a: a[0] - a[1] * exp(-a[2] * r[0])
xs = [0, 0, 3, 6, 6, 9, 12, 18, 18, 24, 30, 36, 48, 60, 60]
solve_case('A drying curve with repeats, at 90%', asymptotic, 'θ1 - θ2*exp(-θ3*x)', [['Minutes', 'x']], [xs],
           drawn(asymptotic, xs, [12.5, -40, 0.08], 0.6, 11, 1), free_parameters(10, -30, 0.05), level=0.9, predict=[[45], [90]])

# Four parameters, one locked and one at its limit.
logistic = lambda r, a: a[0] + (a[1] - a[0]) / (1 + exp(-(r[0] - a[2]) / a[3]))
xs = [round(140 + 4.5 * k, 1) for k in range(20)]
ys = drawn(logistic, xs, [2, 48, 182, 7], 0.9, 5, 2)
solve_case('A melting curve', logistic, 'θ1 + (θ2 - θ1)/(1 + exp(-(x - θ3)/θ4))', [['Temperature', 'x']], [xs], ys,
           free_parameters(0, 50, 180, 5), level=0.99, predict=[[182]])
locked = free_parameters(0, 50, 180, 5)
locked[0].update(start=0, locked=True)
locked[1].update(upper=47.5)
solve_case('The melting curve with its start locked and its top limited', logistic, 'θ1 + (θ2 - θ1)/(1 + exp(-(x - θ3)/θ4))',
           [['Temperature', 'x']], [xs], ys, locked, at_limit={1: 1}, truth=[0, 47.5, 182, 7])

double = lambda r, a: a[0] * exp(-a[1] * r[0]) + a[2] * exp(-a[3] * r[0])
xs = [round(0.5 * k, 1) for k in range(1, 31)]
solve_case('Two decays at once', double, 'θ1*exp(-θ2*x) + θ3*exp(-θ4*x)', [['Hours', 'x']], [xs], drawn(double, xs, [60, 0.9, 25, 0.12], 0.4, 3, 2),
           free_parameters(50, 1, 20, 0.1))

gompertz = lambda r, a: a[0] * exp(-exp(-a[1] * (r[0] - a[2])))
xs = list(range(0, 42, 3))
solve_case('Growth by Gompertz’s curve', gompertz, 'θ1*exp(-exp(-θ2*(x - θ3)))', [['Day', 'x']], [xs], drawn(gompertz, xs, [80, 0.15, 14], 1.1, 8, 1),
           free_parameters(75, 0.1, 12))

weibull = lambda r, a: a[0] - a[1] * exp(-(r[0] / a[2]) ** a[3]) if r[0] else a[0] - a[1]
xs = [0, 2, 4, 6, 8, 10, 12, 15, 18, 22, 26, 30]
solve_case('Weibull’s growth curve, with a row at 0', weibull, 'θ1 - θ2*exp(-(x/θ3)^θ4)', [['Day', 'x']], [xs],
           drawn(weibull, xs, [30, 28, 11, 2.2], 0.5, 21, 2), free_parameters(29, 27, 10, 2))

hill = lambda r, a: a[0] * r[0] ** a[1] / (a[2] ** a[1] + r[0] ** a[1]) if r[0] else mp.mpf(0)
xs = [0, 1, 2, 4, 6, 8, 12, 16, 24, 32, 48, 64]
solve_case('Hill’s curve, with a row at 0', hill, 'θ1*x^θ2/(θ3^θ2 + x^θ2)', [['Dose', 'x']], [xs], drawn(hill, xs, [55, 1.8, 9], 0.8, 13, 2),
           free_parameters(50, 1.5, 10))

gaussian = lambda r, a: a[0] * exp(-((r[0] - a[1]) / a[2]) ** 2 / 2)
xs = [round(440 + 1.5 * k, 1) for k in range(18)]
solve_case('A peak', gaussian, 'θ1*exp(-((x - θ2)/θ3)^2/2)', [['Wavelength', 'x']], [xs], drawn(gaussian, xs, [9, 451.5, 4], 0.15, 2, 3),
           free_parameters(8, 450, 5), predict=[[451.5]])

power = lambda r, a: a[0] * r[0] ** a[1]
xs = [1, 1.5, 2, 3, 4, 6, 8, 12, 16]
solve_case('A power curve', power, 'θ1*x^θ2', [['Load', 'x']], [xs], drawn(power, xs, [900, -0.45], 9, 4, 0), free_parameters(800, -0.5))

# Two predictors and a formula of one's own, with repeats.
arrhenius = lambda r, a: a[0] - a[1] * r[0] * exp(-a[2] / (r[1] + mp.mpf('273.15')))
hours, degrees = [], []
for h in (0, 250, 500, 1000):
    for d in (90, 110, 130):
        hours += [h, h]
        degrees += [d, d]
source = random.Random(17)
ys = [round(float(arrhenius([num(h), num(d)], [num(42), num(9e4), num(5200)])) + source.gauss(0, 0.5), 1) for h, d in zip(hours, degrees)]
solve_case('Aging by hours and temperature', arrhenius, "s0 - k*Hours*exp(-E/('Temp (°C)' + 273.15))", [['Hours'], ['Temp (°C)', 'C2']],
           [hours, degrees], ys, [{'name': 's0', 'start': 40}, {'name': 'k', 'start': 50000}, {'name': 'E', 'start': 5000}], truth=[42, 9e4, 5200],
           predict=[[750, 120], [2000, 90]])

waves = lambda r, a: a[0] + a[1] * mp.sin(2 * mp.pi * r[0] / a[2]) + a[3] * mp.cos(2 * mp.pi * r[0] / a[2])
xs = list(range(1, 25))
solve_case('A wave of unknown period', waves, 'mean + a*sin(2*pi*Hour/period) + b*cos(2*pi*Hour/period)', [['Hour']], [xs],
           drawn(waves, xs, [70, 4, 11.5, -2], 0.5, 6, 2), [{'name': 'mean', 'start': 70}, {'name': 'a', 'start': 3}, {'name': 'period', 'start': 12},
                                                          {'name': 'b', 'start': -1}])

# Values a billion off, and near 1e±140.
sigmoid = lambda r, a: a[0] + a[1] / (1 + exp(-(r[0] - a[2]) / a[3]))
xs = [1e9 + 2 * k for k in range(16)]
ys = drawn(sigmoid, xs, [1e9, 25, 1e9 + 14, 3], 0.3, 9, 2)
solve_case('Both a billion off', sigmoid, 'base + rise/(1 + exp(-(x - place)/width))', [['Time', 'x']], [xs], ys,
           [{'name': 'base', 'start': 1e9}, {'name': 'rise', 'start': 20}, {'name': 'place', 'start': 1e9 + 12}, {'name': 'width', 'start': 4}])
xs = [float(f'{v}e-100') for v in CURE_X]
solve_case('Values near 1e140 over a predictor near 1e-100', rise, 'θ1*(1 - exp(-θ2*x))', [['x']], [xs], [float(f'{v}e139') for v in CURE_Y],
           free_parameters(1.8e140, 1e99))
solve_case('Values near 1e-138', rise, 'θ1*(1 - exp(-θ2*x))', [['x']], [CURE_X], [float(f'{v}e-139') for v in CURE_Y], free_parameters(1.8e-138, 0.1))

# Exactly on a curve, and the fewest rows.
solve_case('On the curve', lambda r, a: a[0] * r[0] / (a[1] + r[0]), 'θ1*x/(θ2 + x)', [['x']], [[1, 2, 3, 6]], [3, 4, 4.5, 5.142857142857143],
           free_parameters(5, 2), truth=[6, 1])
solve_case('One row more than the parameters', rise, 'θ1*(1 - exp(-θ2*x))', [['x']], [[2, 8, 24]], [4.4, 12.7, 18.0], free_parameters(18, 0.1))

# Too noisy to say how slow the rise may be: its level has no upper limit, nor its rate a lower one above 0.
solve_case('A level with no upper limit', rise, 'θ1*(1 - exp(-θ2*x))', [['x']], [[1, 2, 3, 4, 5, 6]], [1.1, 1.8, 3.2, 3.7, 5.3, 5.6],
           free_parameters(30, 0.05), open_ends={(0, 1)}, truth=[38.3, 0.0273])

json.dump({'source': 'scripts/references/nonlinearRegression.py (mpmath, 60 digits)', 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False)
print()
