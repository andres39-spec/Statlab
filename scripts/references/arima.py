"""Reference values for ARIMA and Forecast with best ARIMA (P11), worked out by mpmath at 50 digits.

The model (Box, Jenkins, Reinsel and Ljung, Time Series Analysis, 5th ed., chapters 4 and 9) is

    phi(B) Phi(B^s) (w_t - mu) = theta(B) Theta(B^s) a_t,   w = (1 - B)^d (1 - B^s)^D y,

with phi(B) = 1 - phi_1 B - ... and theta(B) = 1 - theta_1 B - ..., a_t independent normal of
variance sigma^2. The engine works the likelihood by a fast Kalman filter with derivatives carried
through it; this script never uses one:

- The autocovariances of w over sigma^2 come from the linear equations of Brockwell and Davis (Time
  Series: Theory and Methods, 2nd ed., section 3.3), solved outright.
- The likelihood is that of a normal vector with that Toeplitz covariance G: -2 ln L = n ln(2 pi
  sigma^2) + ln|G| + (w - mu)'G^-1(w - mu)/sigma^2, by Durbin and Levinson's recursion on G, and at
  the estimates also by the Cholesky factor of G itself, to which it must agree.
- The peak is searched in doubles by SciPy's L-BFGS-B from many starts and then reached by Newton's
  method at 50 digits with derivatives by differences (steps of 1e-14, so their error is of order
  1e-28).
- Standard errors come from the whole information matrix, of every coefficient, mu and ln sigma^2
  together, where the engine takes mu and sigma^2 out first.
- Forecasts and their errors are the conditional mean and covariance of the values ahead given those
  behind, by G's Cholesky factor, summed back through the differences.
- Least squares makes S = (w - mu)'G^-1(w - mu) least instead (the unconditional sum of squares); its
  covariance is 2 MS (d2S)^-1, MS = S/(n - k).

Published results these numbers are held to:

- The NIST/SEMATECH e-Handbook, section 6.4.4.10: series G of Box and Jenkins (the airline
  passengers, in logarithms) by ARIMA(0, 1, 1)(0, 1, 1)12 by R: MA(1) -0.4018 (0.0896), seasonal
  MA(1) -0.5569 (0.0731) in R's signs, residual standard deviation 0.0367 (R's, S/n), log-likelihood
  244.7, AIC -483.4.
- R's own reference output for the examples of its `arima` and `predict.Arima` help pages (R Core
  Team, tests/Examples/stats-Ex.Rout.save): the luteinizing hormone series `lh` by AR(1), AR(3) and
  ARMA(1, 1), AR(3)'s forecasts, and `USAccDeaths` by ARIMA(0, 1, 1)(0, 1, 1)12 with its forecasts.
- The e-Handbook's section 6.4.4.9 fits an AR(2) to its series F by Yule and Walker's equations
  (-0.3198 and 0.1797 are exactly that; its text does not say so), not by maximum likelihood, so its
  coefficients are checked here from the autocorrelations and the likelihood's are this script's own.
- Closed forms: an AR(1) with no constant, whose likelihood peaks at a root of a cubic, and a random
  walk with drift, whose estimates are the differences' mean and standard deviation.

Every other number is an independent recomputation. The output is src/analyses/references/arima.json.
Run from the repository root:

    python3 scripts/references/arima.py > src/analyses/references/arima.json
"""
import json, math, random, sys

import mpmath as mpm
import numpy as np
from scipy.optimize import minimize

mpm.mp.dps = 50
mpf = mpm.mpf


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


# ----- the model -----

def step_up(partials):
    """A polynomial's coefficients from its partial autocorrelations."""
    c = []
    for k, r in enumerate(partials):
        c = [c[i] - r * c[k - 1 - i] for i in range(k)] + [r]
    return c


def split(orders, x):
    p, P, q, Q = orders[:4]
    return x[:p], x[p:p + P], x[p + P:p + P + q], x[p + P + q:]


def coefficients(orders, partials):
    return [c for part in split(orders, partials) for c in step_up(part)]


def expand(plain, seasonal, s):
    """(1 - sum a_i B^i)(1 - sum b_j B^sj) as the list of its coefficients of B^0, B^1, ..."""
    out = [0 * (plain + seasonal + [0])[0]] * (len(plain) + s * len(seasonal) + 1)
    for i, a in enumerate([1] + [-a for a in plain]):
        for j, b in enumerate([1] + [-b for b in seasonal]):
            out[i + s * j] = out[i + s * j] + a * b
    return out


def autocovariances(orders, beta, count):
    """gamma(0..count-1)/sigma^2 of the process, at 50 digits."""
    s = orders[4]
    ar, sar, ma, sma = split(orders, beta)
    a, m = expand(list(ar), list(sar), s), expand(list(ma), list(sma), s)
    p, q = len(a) - 1, len(m) - 1
    psi = []
    for j in range(q + 1):
        psi.append(mpf(m[j]) - mpm.fsum(a[i] * psi[j - i] for i in range(1, min(j, p) + 1)))
    # sum_i a_i gamma(k - i) = sum_{j >= k} m_j psi_{j - k}, for k = 0..p.
    right = [mpm.fsum(m[j] * psi[j - k] for j in range(k, q + 1)) for k in range(max(p, q) + 1)]
    A = [[mpf(0)] * (p + 1) for _ in range(p + 1)]
    for k in range(p + 1):
        for i in range(p + 1):
            A[k][abs(k - i)] += a[i]
    gamma = solve(A, right[:p + 1])
    for k in range(p + 1, count):
        gamma.append((right[k] if k <= q else 0) - mpm.fsum(a[i] * gamma[k - i] for i in range(1, p + 1) if a[i] != 0))
    return gamma[:count]


def solve(A, b):
    n = len(b)
    A = [list(row) + [b[i]] for i, row in enumerate(A)]
    for i in range(n):
        at = max(range(i, n), key=lambda r: abs(A[r][i]))
        A[i], A[at] = A[at], A[i]
        for r in range(i + 1, n):
            f = A[r][i] / A[i][i]
            if f != 0:
                for c in range(i, n + 1):
                    A[r][c] -= f * A[i][c]
    x = [mpf(0)] * n
    for i in reversed(range(n)):
        x[i] = (A[i][n] - mpm.fsum(A[i][c] * x[c] for c in range(i + 1, n))) / A[i][i]
    return x


def innovations(gamma, columns):
    """The one-step prediction errors of each column and their variances, by Durbin and Levinson."""
    n = len(columns[0])
    v = gamma[0]
    phi = []
    variances, errors = [v], [[c[0]] for c in columns]
    for t in range(1, n):
        k = (gamma[t] - mpm.fdot(phi, gamma[t - 1:0:-1])) / v
        back = phi[::-1]
        phi = [a - k * b for a, b in zip(phi, back)] + [k]
        v = v * (1 - k * k)
        variances.append(v)
        for c, e in zip(columns, errors):
            e.append(c[t] - mpm.fdot(phi, c[t - 1::-1] if t > 0 else []))
    return errors, variances


def pieces(orders, beta, w, constant):
    """A, B, C (S = A - 2 B mu + C mu^2) and ln|G|."""
    n = len(w)
    gamma = autocovariances(orders, beta, n)
    (e, u), v = innovations(gamma, [w, [mpf(1) if constant else mpf(0)] * n])
    A = mpm.fsum(x * x / y for x, y in zip(e, v))
    B = mpm.fsum(x * z / y for x, z, y in zip(e, u, v))
    C = mpm.fsum(z * z / y for z, y in zip(u, v))
    return A, B, C, mpm.fsum(mpm.log(y) for y in v)


def height(orders, beta, w, constant, method):
    """n ln S + ln|G|, or n ln S, with mu at its best."""
    A, B, C, D = pieces(orders, beta, w, constant)
    S = A - B * B / C if constant else A
    return len(w) * mpm.log(S) + (D if method == 'likelihood' else 0)


# ----- the search in doubles -----

def height_float(orders, partials, w, constant, method):
    s = orders[4]
    ar, sar, ma, sma = split(orders, list(coefficients(orders, list(partials))))
    a, m = np.array(expand(list(ar), list(sar), s), float), np.array(expand(list(ma), list(sma), s), float)
    n, p, q = len(w), len(a) - 1, len(m) - 1
    psi = np.zeros(q + 1)
    for j in range(q + 1):
        psi[j] = m[j] - sum(a[i] * psi[j - i] for i in range(1, min(j, p) + 1))
    right = np.zeros(max(p, q) + 1)
    for k in range(q + 1):
        right[k] = m[k:] @ psi[:q + 1 - k]
    A = np.zeros((p + 1, p + 1))
    for k in range(p + 1):
        for i in range(p + 1):
            A[k, abs(k - i)] += a[i]
    try:
        gamma = list(np.linalg.solve(A, right[:p + 1]))
    except np.linalg.LinAlgError:
        return 1e10
    for k in range(p + 1, n):
        gamma.append((right[k] if k <= q else 0.0) - sum(a[i] * gamma[k - i] for i in range(1, p + 1) if a[i]))
    gamma = np.array(gamma[:n])
    W = np.column_stack([w, np.ones(n) if constant else np.zeros(n)])
    v, phi = gamma[0], np.zeros(0)
    if not v > 0:
        return 1e10
    T = np.outer(W[0], W[0]) / v
    D = math.log(v)
    for t in range(1, n):
        k = (gamma[t] - phi @ gamma[t - 1:0:-1]) / v
        phi = np.append(phi - k * phi[::-1], k)
        v *= 1 - k * k
        if not v > 0:
            return 1e10
        e = W[t] - phi @ W[t - 1::-1]
        T += np.outer(e, e) / v
        D += math.log(v)
    S = T[0, 0] - T[0, 1] ** 2 / T[1, 1] if constant else T[0, 0]
    if not S > 0:
        return 1e10
    return n * math.log(S) + (D if method == 'likelihood' else 0.0)


def search(orders, w, constant, method, starts, seed):
    """The best peak from many starts, as partials; one of a moving average within 2e-4 of +-1 stands
    there."""
    k = sum(orders[:4])
    if k == 0:
        return [], []
    w = np.array([float(x) for x in w])
    size = np.abs(w).max()
    w = w / size
    rng = random.Random(seed)
    f = lambda x: height_float(orders, x, w, constant, method)
    best = None
    bound = 0.9999 if method == 'likelihood' else 0.995
    averages = [False] * (orders[0] + orders[1]) + [True] * (orders[2] + orders[3])
    bounds = [(-bound, bound) if m else (-0.995, 0.995) for m in averages]
    points = [[0.0] * k, [0.3] * k, [-0.3] * k] + [
        [0.99 * math.sin(math.pi * (rng.random() - 0.5)) for _ in range(k)] for _ in range(starts)]
    for x in points:
        r = minimize(f, x, method='L-BFGS-B', bounds=bounds, options={'maxiter': 200})
        # For least squares the lowest point inside; one at the bound has run off.
        inside = all(abs(v) < b[1] - 1e-6 for v, b in zip(r.x, bounds))
        if (method == 'likelihood' or inside) and (best is None or r.fun < best.fun - 1e-9):
            best = r
    held = [i for i, v in enumerate(best.x) if averages[i] and abs(v) > 0.9998]
    return [math.copysign(1.0, v) if i in held else float(v) for i, v in enumerate(best.x)], held


H = mpf(10) ** -14


def derivatives(f, x):
    """The gradient and Hessian of f by central differences at 50 digits."""
    k = len(x)
    middle = f(x)

    def at(*moves):
        y = list(x)
        for i, d in moves:
            y[i] += d
        return f(y)

    up, down = [at((i, H)) for i in range(k)], [at((i, -H)) for i in range(k)]
    g = [(a - b) / (2 * H) for a, b in zip(up, down)]
    h = [[mpf(0)] * k for _ in range(k)]
    for i in range(k):
        h[i][i] = (up[i] - 2 * middle + down[i]) / H ** 2
        for j in range(i):
            h[i][j] = h[j][i] = (at((i, H), (j, H)) - at((i, H), (j, -H)) - at((i, -H), (j, H)) + at((i, -H), (j, -H))) / (4 * H ** 2)
    return g, h


def newton(orders, w, constant, method, partials, held):
    """The peak itself at 50 digits, over the partials free to move."""
    free = [i for i in range(len(partials)) if i not in held]
    x = [mpf(v) for v in partials]

    def f(z):
        y = list(x)
        for i, v in zip(free, z):
            y[i] = v
        return height(orders, coefficients(orders, y), w, constant, method)

    z = [x[i] for i in free]
    if z:
        for _ in range(12):
            g, h = derivatives(f, z)
            step = solve(h, g)
            z = [a - b for a, b in zip(z, step)]
            if max(abs(b) for b in step) < mpf(10) ** -22:
                break
        else:
            raise SystemExit(f'Newton did not settle: {orders}')
        g, h = derivatives(f, z)
        check(max(abs(v) for v in g) < mpf(10) ** -18, 'the gradient vanishes')
        cholesky(h)  # raises unless it is a least
    for i, v in zip(free, z):
        x[i] = v
    for i in held:
        # On the unit circle: a little inside must be higher.
        y = list(x)
        y[i] = x[i] * (1 - mpf(10) ** -8)
        base = height(orders, coefficients(orders, x), w, constant, method)
        check(height(orders, coefficients(orders, y), w, constant, method) > base, 'a peak on the unit circle')
    return x, free


def cholesky(A):
    n = len(A)
    L = [[mpf(0)] * n for _ in range(n)]
    for i in range(n):
        for j in range(i + 1):
            t = A[i][j] - mpm.fdot(L[i][:j], L[j][:j])
            if i == j:
                check(t > 0, 'positive definite')
                L[i][i] = mpm.sqrt(t)
            else:
                L[i][j] = t / L[j][j]
    return L


def forward(L, b):
    x = []
    for i, v in enumerate(b):
        x.append((v - mpm.fdot(L[i][:i], x)) / L[i][i])
    return x


# ----- a case -----

def operator(d, D, s):
    c = [1]
    for lag in [1] * d + [s] * D:
        n = [0] * (len(c) + lag)
        for i, v in enumerate(c):
            n[i] += v
            n[i + lag] -= v
        c = n
    return c


def number(x):
    x = float(x)
    return x if math.isfinite(x) else None


def two_sided(t, df):
    return mpm.betainc(mpf(df) / 2, mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def chi_upper(q, df):
    return mpm.gammainc(mpf(df) / 2, q / 2, mpm.inf, regularized=True)


def quantile(level):
    p = mpf(level)
    return mpm.sqrt(2) * mpm.erfinv(p)


def analyse(values, ar=0, difference=0, ma=0, seasonalAr=0, seasonalDifference=0, seasonalMa=0, period=1, constant=True,
            method='likelihood', forecasts=0, origin=None, confidence=0.95, starts=40, seed=1, full=True):
    first = next(i for i, v in enumerate(values) if v is not None)
    last = max(i for i, v in enumerate(values) if v is not None)
    y = [mpf(v) for v in values[first:last + 1]]
    delta = operator(difference, seasonalDifference, period)
    lost = len(delta) - 1
    w = [mpm.fsum(c * y[t - i] for i, c in enumerate(delta) if c) for t in range(lost, len(y))]
    # The work is on values near 1, about the first of them when there is a mean to take out.
    shift = w[0] if lost == 0 and constant else mpf(0)
    size = max(abs(v - shift) for v in w)
    z = [(v - shift) / size for v in w]
    orders = (ar, seasonalAr, ma, seasonalMa, period)
    n, k = len(w), sum(orders[:4]) + int(constant)
    start, held = search(orders, z, constant, method, starts, seed)
    partials, free = newton(orders, z, constant, method, start, held)
    beta = coefficients(orders, partials)
    A, B, C, D = pieces(orders, beta, z, constant)
    mu = B / C if constant else mpf(0)
    S = A - B * B / C if constant else A
    f = n * mpm.log(S) + D
    df = n - k
    out = {'used': n, 'df': df, 'ss': number(S * size ** 2), 'ms': number(S / df * size ** 2)}
    numbers = k + 1
    minus_two = f + n * (1 + mpm.log(2 * mpm.pi / n)) + 2 * n * mpm.log(size)
    if method == 'likelihood':
        aic = minus_two + 2 * numbers
        out |= {'logLikelihood': number(-minus_two / 2), 'aic': number(aic), 'bic': number(minus_two + numbers * mpm.log(n)),
                'aicc': number(aic + mpf(2 * numbers * (numbers + 1)) / (n - numbers - 1)) if n - numbers - 1 > 0 else None}
    out['held'] = [name for name, part in zip(('ar', 'sar', 'ma', 'sma'), split(orders, list(range(k)))) if any(i in held for i in part)]
    out['estimates'] = [number(b) for b in beta]
    if not full:
        return out

    # The information matrix of the free partials, mu and (for the likelihood) ln sigma^2 at once.
    sigma2 = S / n if method == 'likelihood' else S / df
    m = len(free)

    def whole(v):
        x = list(partials)
        for i, r in zip(free, v[:m]):
            x[i] = r
        A, B, C, D = pieces(orders, coefficients(orders, x), z, constant)
        mean = v[m] if constant else mpf(0)
        total = A - 2 * B * mean + C * mean ** 2
        if method == 'likelihood':
            return (n * v[-1] + D + total * mpm.exp(-v[-1])) / 2
        return total / (2 * sigma2)

    at = [partials[i] for i in free] + ([mu] if constant else []) + ([mpm.log(sigma2)] if method == 'likelihood' else [])
    covariance = []
    if at:
        _, info = derivatives(whole, at)
        inverse = [solve(info, [mpf(int(i == j)) for i in range(len(at))]) for j in range(len(at))]

        def outputs(v):
            x = list(partials)
            for i, r in zip(free, v[:m]):
                x[i] = r
            b = coefficients(orders, x)
            out = list(b)
            if constant:
                p, P, _, _ = split(orders, b)
                mean = v[m] + shift / size
                out += [mean * (1 - mpm.fsum(p)) * (1 - mpm.fsum(P)), mean]
            return out

        rows = []
        for i in range(len(at)):
            up, down = list(at), list(at)
            up[i] += H
            down[i] -= H
            rows.append([(a - b) / (2 * H) for a, b in zip(outputs(up), outputs(down))])
        wide = len(rows[0])
        covariance = [[mpm.fsum(rows[i][a] * inverse[i][j] * rows[j][b] for i in range(len(at)) for j in range(len(at)))
                       for b in range(wide)] for a in range(wide)]
        point = outputs(at)
    else:
        point = []
    units = [mpf(1)] * len(beta) + [size, size]
    ses = [mpm.sqrt(abs(covariance[i][i])) if abs(covariance[i][i]) > mpf(10) ** -30 else None for i in range(len(point))]
    out['estimates'] = [number(v * u) for v, u in zip(point, units)]
    out['se'] = [None if s is None else number(s * u) for s, u in zip(ses, units)]
    tested = len(beta) + int(constant)
    out['t'] = [None if s is None else number(v / s) for v, s in zip(point[:tested], ses)]
    out['p'] = [None if s is None else number(two_sided(v / s, df)) for v, s in zip(point[:tested], ses)]
    out['correlations'] = [[None if ses[i] is None or ses[j] is None else number(covariance[i][j] / ses[i] / ses[j]) for j in range(i)]
                           for i in range(tested)]

    # The covariance of everything itself: the log-likelihood again, residuals, fits and forecasts.
    gamma = autocovariances(orders, beta, n + forecasts)
    G = [[gamma[abs(i - j)] for j in range(n)] for i in range(n)]
    L = cholesky(G)
    a = forward(L, [v - mu for v in z])
    check(abs(mpm.fsum(v * v for v in a) / S - 1) < mpf(10) ** -35, 'S by the Cholesky factor')
    check(abs(2 * mpm.fsum(mpm.log(L[i][i]) for i in range(n)) - D) < mpf(10) ** -30, 'ln|G| by the Cholesky factor')
    out['residuals'] = [number(v * size) for v in a]
    out['fits'] = [number(y[lost + i] - a[i] * L[i][i] * size) for i in range(n)]
    mean = mpm.fsum(a) / n
    dev = [v - mean for v in a]
    total = mpm.fsum(v * v for v in dev)
    running, box = mpf(0), []
    for lag in range(1, min(48, n - 1) + 1):
        r = mpm.fsum(dev[t] * dev[t + lag] for t in range(n - lag)) / total
        running += r * r / (n - lag)
        if lag % 12 == 0 and lag > k - int(constant):
            q, own = n * (n + 2) * running, lag - (k - int(constant))
            box.append({'lag': lag, 'q': number(q), 'df': own, 'p': number(chi_upper(q, own))})
    out['ljungBox'] = box
    own = split(orders, beta)

    def largest(c):
        c = list(c)
        while c and c[-1] == 0:
            c.pop()
        return number(max(abs(r) for r in mpm.polyroots([1] + [-v for v in c], maxsteps=500, extraprec=200))) if c else None

    out['roots'] = [largest(c) for c in own]
    if forecasts:
        origin = origin or last + 1
        known = origin - first
        m = known - lost
        behind = [v - mu for v in z[:m]]
        Lm = [row[:m] for row in L[:m]]
        e = forward(Lm, behind)
        cross = [forward(Lm, [gamma[m + h - i] for i in range(m)]) for h in range(forecasts)]
        ahead = [mpm.fdot(c, e) + mu + shift / size for c in cross]
        cov = [[gamma[abs(g - h)] - mpm.fdot(cross[g], cross[h]) for h in range(forecasts)] for g in range(forecasts)]
        # y = the differences summed back: row h of `back` says how each difference ahead enters y.
        past, back = y[:known], []
        rows = []
        level = quantile(confidence)
        root = mpm.sqrt(S / df) * size
        for h in range(forecasts):
            past.append(ahead[h] * size - mpm.fsum(c * past[len(past) - i] for i, c in enumerate(delta) if c and i > 0))
            row = [mpf(int(j == h)) for j in range(forecasts)]
            for i, c in enumerate(delta):
                if c and 0 < i <= h:
                    row = [a - c * b for a, b in zip(row, back[h - i])]
            back.append(row)
            var = mpm.fsum(row[i] * row[j] * cov[i][j] for i in range(h + 1) for j in range(h + 1))
            se = root * mpm.sqrt(var)
            rows.append({'period': origin + h + 1, 'forecast': number(past[-1]), 'se': number(se),
                         'lower': number(past[-1] - level * se), 'upper': number(past[-1] + level * se)})
        out['forecasts'] = rows
    return out


# ----- the data -----

# Box and Jenkins's series F (yields of a batch chemical process) as the e-Handbook gives it,
# section 6.4.4.9 (F_SERIES.DAT).
SERIES_F = [47, 64, 23, 71, 38, 64, 55, 41, 59, 48, 71, 35, 57, 40, 58, 44, 80, 55, 37, 74, 51, 57, 50, 60, 45, 57, 50, 45, 25,
            59, 50, 71, 56, 74, 50, 58, 45, 54, 36, 54, 48, 55, 45, 57, 50, 62, 44, 64, 43, 52, 38, 59, 55, 41, 53, 49, 34, 35,
            54, 45, 68, 38, 50, 60, 39, 59, 40, 57, 54, 23]
# Series G, monthly airline passengers in thousands, 1949 to 1960 (section 6.4.4.10, G_SERIES.DAT).
SERIES_G = [112, 118, 132, 129, 121, 135, 148, 148, 136, 119, 104, 118, 115, 126, 141, 135, 125, 149, 170, 170, 158, 133, 114,
            140, 145, 150, 178, 163, 172, 178, 199, 199, 184, 162, 146, 166, 171, 180, 193, 181, 183, 218, 230, 242, 209, 191,
            172, 194, 196, 196, 236, 235, 229, 243, 264, 272, 237, 211, 180, 201, 204, 188, 235, 227, 234, 264, 302, 293, 259,
            229, 203, 229, 242, 233, 267, 269, 270, 315, 364, 347, 312, 274, 237, 278, 284, 277, 317, 313, 318, 374, 413, 405,
            355, 306, 271, 306, 315, 301, 356, 348, 355, 422, 465, 467, 404, 347, 305, 336, 340, 318, 362, 348, 363, 435, 491,
            505, 404, 359, 310, 337, 360, 342, 406, 396, 420, 472, 548, 559, 463, 407, 362, 405, 417, 391, 419, 461, 472, 535,
            622, 606, 508, 461, 390, 432]
# R's datasets `lh` (luteinizing hormone every 10 minutes) and `USAccDeaths` (monthly accidental
# deaths, 1973 to 1978).
LH = [2.4, 2.4, 2.4, 2.2, 2.1, 1.5, 2.3, 2.3, 2.5, 2, 1.9, 1.7, 2.2, 1.8, 3.2, 3.2, 2.7, 2.2, 2.2, 1.9, 1.9, 1.8, 2.7, 3, 2.3,
      2, 2, 2.9, 2.9, 2.7, 2.7, 2.3, 2.6, 2.4, 1.8, 1.7, 1.5, 1.4, 2.1, 3.3, 3.5, 3.5, 3.1, 2.6, 2.1, 3.4, 3, 2.9]
DEATHS = [9007, 8106, 8928, 9137, 10017, 10826, 11317, 10744, 9713, 9938, 9161, 8927, 7750, 6981, 8038, 8422, 8714, 9512, 10120,
          9823, 8743, 9129, 8710, 8680, 8162, 7306, 8124, 7870, 9387, 9556, 10093, 9620, 8285, 8466, 8160, 8034, 7717, 7461,
          7767, 7925, 8623, 8945, 10078, 9179, 8037, 8488, 7874, 8647, 7792, 6957, 7726, 8106, 8890, 9299, 10625, 9302, 8314,
          8850, 8265, 8796, 7836, 6892, 7791, 8192, 9115, 9434, 10484, 9827, 9110, 9070, 8633, 9240]
# The Learn articles' brightener readings and quench tank temperatures.
BRIGHTENER = [4.16, 3.94, 3.98, 4.13, 4.10, 4.19, 4.42, 4.33, 4.19, 4.04, 4.11, 4.05, 4.02, 4.00, 4.08, 3.93, 3.76, 3.54, 3.82, 3.89,
              4.10, 4.07, 3.96, 4.03, 4.01, 3.86, 3.79, 4.07, 4.09, 4.11, 4.05, 3.95, 4.07, 4.04, 3.94, 3.94, 3.85, 3.92, 4.08, 3.95,
              4.14, 4.02, 4.03, 3.92, 3.92, 3.95, 3.91, 3.85, 3.82, 3.77]
TANK = [30.8, 30.5, 30.5, 30.7, 30.7, 31.1, 31.2, 31.6, 32.5, 32.6, 32.7, 32.5, 32.5, 31.9, 31.3, 31.0, 31.3, 32.0, 31.6, 31.1,
        31.2, 30.2, 29.5, 29.2, 29.7, 30.2, 30.3, 30.2, 30.0, 30.6, 30.7, 30.6, 30.7, 30.7, 30.6, 30.0, 29.8, 29.4, 29.8, 30.4,
        30.6, 31.0, 31.0, 31.6, 31.8, 32.2, 31.8, 31.7, 30.9, 29.5, 28.7, 27.9, 27.6, 28.6, 28.6, 28.3, 28.3, 28.5, 28.5, 28.4]
# The coffee roastery of Help > Examples: bags sold a month.
COFFEE = [1181, 1215, 1267, 1281, 1215, 1136, 1249, 1149, 1258, 1554, 1673, 1994, 1392, 1232, 1498, 1392, 1421, 1322, 1341,
          1326, 1554, 1774, 1832, 2411, 1481, 1532, 1520, 1753, 1651, 1439, 1537, 1562, 1627, 1908, 2060, 2568, 1665, 1670,
          1804, 1880, 1892, 1806, 1729, 1839, 2016, 2308, 2498, 3164, 1881, 1910, 2160, 1992, 2050, 1954, 1999, 1988, 2097,
          2446, 2682, 3532]


def simulate(rng, n, orders, beta, mean, sd, d=0, D=0):
    """A series of the model, rounded to 2 decimals."""
    s = orders[4]
    ar, sar, ma, sma = split(orders, beta)
    a, m = expand(list(ar), list(sar), s), expand(list(ma), list(sma), s)
    shocks = [rng.gauss(0, 1) for _ in range(n + 200)]
    z = []
    for t in range(n + 200):
        z.append(sum(m[j] * shocks[t - j] for j in range(len(m)) if t >= j) - sum(a[i] * z[t - i] for i in range(1, len(a)) if t >= i))
    y = [mean + sd * v for v in z[200:]]
    for lag in [1] * d + [s] * D:
        for t in range(lag, n):
            y[t] += y[t - lag]
    return [round(v, 2) for v in y]


def near(a, b, digits, what, units=0.5):
    """a rounds to the published b. R's search stops about 1e-4 short of the peak, its standard errors
    are second differences in steps of 0.001, and it starts a differenced series from a diffuse prior
    of variance 10^6 rather than differencing it, so its last digits are held within `units` of
    themselves."""
    check(abs(a - b) <= (units + 1e-7) * 10 ** -digits, f'{what}: {a} against the published {b}')


def main():
    cases, best = [], []

    def case(name, **settings):
        extra = {k: settings.pop(k) for k in ('starts', 'seed') if k in settings}
        out = analyse(**settings, **extra)
        cases.append({'name': name, 'input': settings, 'output': out})
        print(name, file=sys.stderr, flush=True)
        return out

    logs = [math.log(v) for v in SERIES_G]
    airline = dict(difference=1, ma=1, seasonalDifference=1, seasonalMa=1, period=12, constant=False)

    out = case('Series G in logarithms, ARIMA(0,1,1)(0,1,1)12', values=logs, **airline, forecasts=12, confidence=0.9)
    near(out['estimates'][0], 0.4018, 4, 'series G theta')
    near(out['estimates'][1], 0.5569, 4, 'series G Theta')
    near(out['se'][0], 0.0896, 4, 'series G SE theta')
    near(out['se'][1], 0.0731, 4, 'series G SE Theta')
    near(math.sqrt(out['ss'] / out['used']), 0.0367, 4, 'series G sigma')
    near(out['logLikelihood'], 244.7, 1, 'series G log-likelihood')
    near(out['aic'], -483.4, 1, 'series G AIC')
    case('Series G in logarithms by least squares', values=logs, **airline, method='leastSquares', forecasts=6)

    out = case('Series F, AR(2)', values=SERIES_F, ar=2, forecasts=6)
    mean = math.fsum(SERIES_F) / 70
    c = [math.fsum((SERIES_F[i] - mean) * (SERIES_F[i + k] - mean) for i in range(70 - k)) for k in range(3)]
    r1, r2 = c[1] / c[0], c[2] / c[0]
    near(r1 * (1 - r2) / (1 - r1 * r1), -0.3198, 4, 'series F by Yule and Walker, lag 1')
    near((r2 - r1 * r1) / (1 - r1 * r1), 0.1797, 4, 'series F by Yule and Walker, lag 2')
    case('Series F, AR(2) by least squares', values=SERIES_F, ar=2, method='leastSquares', forecasts=6)

    out = case('Luteinizing hormone, AR(1)', values=LH, ar=1)
    for v, w, u in zip([out['estimates'][0], out['estimates'][2], out['se'][0], out['se'][2]], [0.5739, 2.4133, 0.1161, 0.1466], [0.5, 0.5, 2, 2]):
        near(v, w, 4, 'lh AR(1)', u)
    near(out['ss'] / out['used'], 0.1975, 4, 'lh AR(1) variance')
    near(out['logLikelihood'], -29.38, 2, 'lh AR(1) log-likelihood')
    near(out['aic'], 64.76, 2, 'lh AR(1) AIC')
    out = case('Luteinizing hormone, AR(3)', values=LH, ar=3, forecasts=12)
    for i, (v, w) in enumerate(zip(out['estimates'][:3] + out['estimates'][4:] + out['se'][:3] + out['se'][4:],
                                   [0.6448, -0.0634, -0.2198, 2.3931, 0.1394, 0.1668, 0.1421, 0.0963])):
        near(v, w, 4, 'lh AR(3)', 0.5 if i < 4 else 2)
    near(out['ss'] / out['used'], 0.1787, 4, 'lh AR(3) variance')
    near(out['logLikelihood'], -27.09, 2, 'lh AR(3) log-likelihood')
    # R's limits take sigma^2 as S/n where StatLab takes MS = S/(n - k).
    ratio = math.sqrt(out['df'] / out['used'])
    for row, v, s in zip(out['forecasts'], [2.4602, 2.2708, 2.1986, 2.2607, 2.3470, 2.4145, 2.4389, 2.4315, 2.4102, 2.3917, 2.3827, 2.3827],
                         [0.42268, 0.50293, 0.52452, 0.52472, 0.53055, 0.53692, 0.53880, 0.53884, 0.53910, 0.53952, 0.53970, 0.53971]):
        near(row['forecast'], v, 4, 'lh forecast', 1)
        near(row['se'] * ratio, s, 5, 'lh forecast error', 1)
    out = case('Luteinizing hormone, ARMA(1,1)', values=LH, ar=1, ma=1)
    for i, (v, w) in enumerate(zip([out['estimates'][0], -out['estimates'][1], out['estimates'][3], out['se'][0], out['se'][1], out['se'][3]],
                                   [0.4522, 0.1982, 2.4101, 0.1769, 0.1705, 0.1358])):
        near(v, w, 4, 'lh ARMA(1,1)', 0.5 if i < 3 else 2)
    near(out['logLikelihood'], -28.76, 2, 'lh ARMA(1,1) log-likelihood')

    out = case('US accidental deaths, ARIMA(0,1,1)(0,1,1)12', values=DEATHS, **airline, forecasts=6)
    for v, w, u in zip(out['estimates'] + out['se'], [0.4303, 0.5528, 0.1228, 0.1784], [1, 1, 2, 2]):
        near(v, w, 4, 'deaths', u)
    near(out['ss'] / out['used'], 99347, 0, 'deaths variance', 6)
    near(out['logLikelihood'], -425.44, 2, 'deaths log-likelihood')
    near(out['aic'], 856.88, 2, 'deaths AIC')
    ratio = math.sqrt(out['df'] / out['used'])
    for row, v, s in zip(out['forecasts'], [8336.1, 7531.8, 8314.6, 8616.9, 9488.9, 9859.8], [315.45, 363.01, 405.02, 443.06, 478.09, 510.72]):
        near(row['forecast'], v, 1, 'deaths forecast')
        near(row['se'] * ratio, s, 2, 'deaths forecast error', 2)

    # Closed forms.
    small = [1.2, -0.4, 0.9, 1.6, -1.1, 0.3, 0.8]
    out = case('AR(1) with no constant on seven values', values=small, ar=1, constant=False, forecasts=2)
    x = [mpf(v) for v in small]
    # S(phi) = a - 2 b phi + c phi^2 with a = sum y^2, b = sum y_t y_(t-1), c = the squares but the
    # ends; d/dphi [n ln S - ln(1 - phi^2)] = 0 is n (c phi - b)(1 - phi^2) + phi S = 0.
    a, b, c, n = mpm.fdot(x, x), mpm.fdot(x[1:], x[:-1]), mpm.fdot(x[1:-1], x[1:-1]), len(x)
    roots = mpm.polyroots([(1 - n) * c, (n - 2) * b, n * c + a, -n * b])
    inside = [r.real for r in roots if abs(r.imag) < 1e-30 and abs(r) < 1]
    check(len(inside) == 1 and abs(float(inside[0]) - out['estimates'][0]) < 1e-15, 'the cubic of an AR(1)')
    out = case('A random walk with drift', values=TANK, difference=1, forecasts=5)
    steps = [b - a for a, b in zip(TANK, TANK[1:])]
    mean = math.fsum(steps) / 59
    check(abs(out['estimates'][0] - mean) < 1e-15, 'the drift is the mean step')
    check(abs(out['ms'] - math.fsum((v - mean) ** 2 for v in steps) / 58) < 1e-15, 'and MS their variance')

    # The Learn articles and the examples.
    case('The Learn article: brightener, AR(1)', values=BRIGHTENER, ar=1, forecasts=6)
    case('The brightener, AR(2)', values=BRIGHTENER, ar=2)
    case('The brightener by least squares', values=BRIGHTENER, ar=1, method='leastSquares', forecasts=6)
    case('The Learn article: quench tank, ARIMA(1,1,0)', values=TANK, ar=1, difference=1, constant=False, forecasts=7)
    case('The quench tank with drift', values=TANK, ar=1, difference=1)
    case('The coffee roastery, ARIMA(0,1,1)(0,1,1)12', values=COFFEE, **airline, forecasts=12)

    # Edges.
    rng = random.Random(6)
    noise = [round(20 + rng.gauss(0, 1), 2) for _ in range(40)]
    out = case('A series differenced once too often', values=noise, difference=1, ma=1, constant=False, forecasts=4)
    check(out['held'] == ['ma'], 'its moving average reaches the unit circle')
    out = case('The same with an autoregressive term', values=noise, difference=1, ar=1, ma=1, constant=True, forecasts=3)
    check(out['held'] == ['ma'], 'its moving average reaches the unit circle')
    case('Forecasts from an origin inside', values=TANK, ar=1, difference=1, ma=1, forecasts=10, origin=50, constant=False)
    case('A seasonal model from an origin inside', values=COFFEE, **airline, forecasts=14, origin=48, confidence=0.99)
    case('Empty cells at both ends', values=[None, None] + BRIGHTENER[:30] + [None], ar=1, ma=1, forecasts=3)
    case('Two differences', values=simulate(rng, 36, (0, 0, 1, 0, 1), [0.5], 0.0, 1.0, d=2), difference=2, ma=1, constant=False, forecasts=5)
    case('The fewest values', values=[3.1, 4.0, 2.2, 5.3], ar=1, forecasts=2)
    case('Nothing but a mean', values=BRIGHTENER[:20], forecasts=3)
    case('A billion off', values=[1e9 + v for v in BRIGHTENER], ar=1, forecasts=3)
    case('Near 1e150', values=[v * 1e150 for v in BRIGHTENER], ar=1, forecasts=3)
    case('Near 1e-150', values=[v * 1e-150 for v in TANK], ar=1, difference=1, ma=1, forecasts=3)

    # Seeded random series.
    plans = [(1, 0, 1, 0, 1, 0, 0, 80, True), (2, 0, 1, 0, 1, 0, 0, 90, True), (0, 0, 2, 0, 1, 1, 0, 70, False), (3, 0, 0, 0, 1, 0, 0, 60, True),
             (0, 1, 1, 0, 4, 0, 0, 64, True), (1, 0, 0, 1, 12, 0, 1, 96, True), (1, 1, 0, 0, 7, 0, 0, 84, False), (0, 2, 0, 0, 4, 0, 0, 60, True),
             (2, 0, 0, 1, 6, 1, 0, 72, False), (1, 0, 1, 1, 4, 0, 1, 80, False)]
    for i, (p, P, q, Q, s, d, D, n, constant) in enumerate(plans):
        orders = (p, P, q, Q, s)
        partials = [rng.choice([-1, 1]) * rng.uniform(0.25, 0.75) for _ in range(p + P + q + Q)]
        values = simulate(rng, n, orders, coefficients(orders, partials), rng.uniform(5, 50) if constant and d + D == 0 else 0.0,
                          rng.uniform(0.5, 3), d, D)
        case(f'Random series {i + 1}', values=values, ar=p, seasonalAr=P, ma=q, seasonalMa=Q, period=s, difference=d, seasonalDifference=D,
             constant=constant, forecasts=rng.randint(1, 8), confidence=rng.choice([0.8, 0.9, 0.95, 0.99]),
             method='leastSquares' if i in (0, 4) else 'likelihood', seed=i)

    def choose(name, criterion='aicc', constants=(True,), limits=(2, 2, 0, 0), most=6, **settings):
        models = []
        for constant in constants:
            for p in range(limits[0] + 1):
                for q in range(limits[1] + 1):
                    for P in range(limits[2] + 1):
                        for Q in range(limits[3] + 1):
                            if p + q + P + Q <= most:
                                out = analyse(**settings, ar=p, ma=q, seasonalAr=P, seasonalMa=Q, constant=constant, full=False)
                                models.append({'ar': p, 'ma': q, 'seasonalAr': P, 'seasonalMa': Q, 'constant': constant,
                                               **{key: out[key] for key in ('logLikelihood', 'aic', 'aicc', 'bic')}, 'held': bool(out['held'])})
                                print(name, p, q, P, Q, out['logLikelihood'], out['held'], file=sys.stderr, flush=True)
        chosen = min(models, key=lambda m: m[criterion])
        settings.pop('starts', None)
        best.append({'name': name, 'input': {**settings, 'criterion': criterion, 'mostAr': limits[0], 'mostMa': limits[1], 'mostSeasonalAr': limits[2],
                                             'mostSeasonalMa': limits[3], 'mostTerms': most,
                                             'constant': 'both' if len(constants) == 2 else 'with' if constants[0] else 'without'},
                     'models': models, 'best': chosen})
        return chosen

    out = choose('The Learn article: quench tank', values=TANK, difference=1, constants=(False,))
    check((out['ar'], out['ma']) == (1, 0), 'ARIMA(1,1,0) is the best')
    choose('The quench tank with and without a constant, by BIC', values=TANK, difference=1, constants=(False, True), limits=(1, 1, 0, 0), criterion='bic')
    choose('The brightener, by AIC', values=BRIGHTENER, difference=0, limits=(2, 1, 0, 0), criterion='aic')
    choose('Series G in logarithms', values=logs, starts=8, difference=1, seasonalDifference=1, period=12, constants=(False,), limits=(1, 1, 1, 1))
    json.dump({'source': 'scripts/references/arima.py (mpmath at 50 digits)', 'cases': cases, 'best': best}, sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
