"""Reference values for Repairable systems (P11), worked out by mpmath at 40 digits and in exact
fractions from the definitions.

A repairable system fails, is repaired and goes on; system i is watched over (0, T_i] and repaired at
the ages t_i1 <= ... <= t_in_i. It is failure-truncated when its watch ended at its last repair and
time-truncated otherwise.

- The mean cumulative function (Nelson, Recurrent Events Data Analysis for Product Repairs, Disease
  Recurrences, and Other Applications, SIAM, 2003): at each repair age t the mean number (or cost) of
  repairs over the systems still watched, summed. Its variance is the robust one of Lawless and Nadeau
  ("Some simple robust methods for the analysis of recurrent events", Technometrics 37, 1995,
  158-168), as common quality software gives it: the sum over the systems of
  (sum_t (d_i(t) - mean d(t))/n(t))^2, over the ages at which system i was watched. Its limits are
  M exp(+-z se/M). This script sums them for every age and system anew in exact fractions, where the
  engine keeps running sums. For two groups, the difference with se^2 = se1^2 + se2^2, and Cook and
  Lawless's pseudo-score test of equal functions, U = sum_t w(t)(mean1 - mean2), w = n1 n2/(n1 + n2),
  on its robust variance.
- The power law process, with the intensity u(t) = lambda beta t^(beta - 1) = (beta/theta)
  (t/theta)^(beta - 1), by maximum likelihood: the log-likelihood as it is defined, its maximum by
  mpmath's findroot on its two numerical derivatives, and the information by second derivatives, taken
  numerically at 40 digits; every other estimate's standard error by differentiating it numerically.
  Conditional on the number of repairs: beta = M/sum ln(T_i/t_ij), M without each failure-truncated
  system's last repair. Least squares: the line of ln(N_i(t_ij)/t_ij) on ln t_ij in exact arithmetic
  of the logarithms at 40 digits.
- One system's exact limits: of the shape by chi-square; of the intensity at the end of the watch, for
  a time-truncated system from the distribution of the number of repairs given sum ln(T/t) = s,
  proportional to (psi s)^k/(k! (k - 1)!) with psi = T u(T) (Crow, "Confidence interval procedures for
  the Weibull process with applications to reliability growth", Technometrics 24, 1982, 67-72), summed
  term by term; for a failure-truncated one from the product of two independent chi-squares, whose
  distribution is a finite sum of Bessel functions here and an integral in the engine.
- The homogeneous Poisson process: the rate N/sum T_i with chi-square limits.
- Trend tests against a homogeneous process: MIL-HDBK-189's and Laplace's, pooled over the systems and
  on the total time on test, and Anderson and Darling's on the total time on test (Kvaloy and Lindqvist,
  "TTT-based tests for trend in repairable systems data", Reliability Engineering and System Safety 60,
  1998, 13-28), whose limiting distribution comes here from Anderson and Darling's (1954) series, where
  the engine integrates Smirnov's formula for a sum of weighted chi-squares.
- Bartlett's modified likelihood-ratio test of equal shapes, and the likelihood-ratio test of equal
  rates for the homogeneous process.

Published results it reproduces (checked below): the NIST/SEMATECH e-Handbook of Statistical Methods,
section 8.4.5.2 (ten failures in a 1500-hour reliability improvement test: growth slope 0.5165,
a = 0.2913 and an MTBF at the end of 310.234 hours, by the modified estimate (r - 1)/sum ln(T/t)),
section 8.2.3.4 (repairs at 22, 58, 71, 156 and 225 in 300 days: the MIL-HDBK statistic 13.28 on 10
degrees of freedom), and section 8.4.5.1's factors for the MTBF of a homogeneous process (10 failures:
0.5438 and 2.0853 at 95%; none: 0.2711). The valve seats of 41 diesel engines are Nelson's data
("Confidence limits for recurrence data - applied to cost or number of product repairs", Technometrics
37, 1995, 147-157), as R's reda and survival packages carry them; their numbers here are this script's.

The output is src/analyses/references/repairable-systems.json. Run from the repository root:

    python3 scripts/references/repairableSystems.py > src/analyses/references/repairable-systems.json
"""
import json, random, sys
from fractions import Fraction as F

import mpmath as mpm

mpm.mp.dps = 40
mpf = mpm.mpf


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def near(a, b, tol, what):
    check(abs(a - b) <= tol, f'{what}: {a} against {b}')


def number(v):
    if v is None:
        return None
    v = float(v)
    return v if v == v and abs(v) != float('inf') else None


# --- Distributions -------------------------------------------------------------------------------

def normal(z):
    return mpm.erfc(-z / mpm.sqrt(2)) / 2


def normal_quantile(p):
    return mpm.sqrt(2) * mpm.erfinv(2 * mpf(p) - 1)


def chi_le(x, df):
    return mpm.gammainc(mpf(df) / 2, 0, x / 2, regularized=True) if x > 0 else mpf(0)


def chi_gt(x, df):
    return mpm.gammainc(mpf(df) / 2, x / 2, mpm.inf, regularized=True) if x > 0 else mpf(1)


def invert(f, p, lo, hi):
    """Where the rising function f is p, by the Illinois method on ln x."""
    a, b = mpm.log(lo), mpm.log(hi)
    while f(mpm.exp(a)) > p:
        a -= 5
    while f(mpm.exp(b)) < p:
        b += 5
    fa, fb = f(mpm.exp(a)) - p, f(mpm.exp(b)) - p
    small = mpf(10) ** (8 - mpm.mp.dps)
    for _ in range(300):
        c = b - fb * (b - a) / (fb - fa)
        fc = f(mpm.exp(c)) - p
        if fc == 0 or abs(b - c) < small or abs(fc) < small * abs(p):
            return mpm.exp(c)
        if (fc > 0) != (fb > 0):
            a, fa = b, fb
        else:
            fa /= 2
        b, fb = c, fc
    raise SystemExit('no root')


def chi_quantile(p, df):
    return invert(lambda x: chi_le(x, df), mpf(p), mpf(df) / 4, mpf(df) * 4)


def two_sided(lower, upper):
    return min(mpf(1), 2 * min(lower, upper))


def ad_tail(a2):
    """P(A^2 > a2) in the limit, by Anderson and Darling's (1954) series: with b = (4j + 1) pi,
    P(A^2 <= z) = (sqrt(2 pi)/z) sum_j C(-1/2, j) (4j + 1) exp(-b^2/(8z))
                  int_0^inf exp(z/(8 (w^2 + 1)) - b^2 w^2/(8z)) dw."""
    with mpm.workdps(50 + int(a2 * 0.6)):
        z = mpf(a2)
        # Far enough that what is left out is nothing beside a tail of about e^-z.
        most = 130 + mpf('1.3') * z
        total = mpf(0)
        for j in range(400):
            b2 = ((4 * j + 1) * mpm.pi) ** 2 / (8 * z)
            if b2 > most:
                break
            far = mpm.sqrt(most / b2)
            area = mpm.quad(lambda w: mpm.exp(z / (8 * (w * w + 1)) - b2 * w * w), [0, far / 8, far / 4, far / 2, far])
            total += mpm.binomial(mpf(-1) / 2, j) * (4 * j + 1) * mpm.exp(-b2) * area
        return 1 - mpm.sqrt(2 * mpm.pi) / z * total


# --- The mean cumulative function ----------------------------------------------------------------

def mcf(systems, z):
    ends = [F(s['end']) for s in systems]
    events = [[(F(t), F(c)) for t, c in zip(s['times'], s.get('costs') or [1] * len(s['times']))] for s in systems]
    ages = sorted({t for e in events for t, _ in e})
    steps = []
    for t in ages:
        watched = [i for i, end in enumerate(ends) if end >= t]
        at = {i: sum((c for u, c in events[i] if u == t), F(0)) for i in watched}
        mean = sum(at.values(), F(0)) / len(watched)
        steps.append((t, watched, at, mean))
    out = {'time': [], 'atRisk': [], 'repairs': [], 'mcf': [], 'se': [], 'lower': [], 'upper': []}
    exact = []
    residual = [F(0)] * len(systems)
    total = F(0)
    for t, watched, at, mean in steps:
        total += mean
        for i in watched:
            residual[i] += (at[i] - mean) / len(watched)
        variance = sum((r * r for r in residual), F(0))
        exact.append((t, total, variance))
        out['time'].append(float(t))
        out['atRisk'].append(len(watched))
        out['repairs'].append(sum(1 for i in watched for u, _ in events[i] if u == t))
        out['mcf'].append(float(total))
        se = mpm.sqrt(mpf(variance.numerator) / variance.denominator) if len(systems) > 1 else None
        m = mpf(total.numerator) / total.denominator
        out['se'].append(number(se))
        limits = (None, None) if se is None or m == 0 else (m * mpm.exp(-z * se / m), m * mpm.exp(z * se / m))
        out['lower'].append(number(limits[0]))
        out['upper'].append(number(limits[1]))
    return out, exact, steps


def difference(one, two, first, second, z):
    """The difference of two groups' functions while both have systems watched, and its test."""
    last = min(max(F(s['end']) for s in g) for g in (one, two))
    out = {'time': [], 'difference': [], 'se': [], 'lower': [], 'upper': []}
    ages = sorted({t for t, _, _ in first + second if t <= last})

    def at(exact, t):
        value = (F(0), F(0))
        for u, m, v in exact:
            if u <= t:
                value = (m, v)
        return value

    for t in ages:
        (m1, v1), (m2, v2) = at(first, t), at(second, t)
        d = m1 - m2
        v = v1 + v2
        se = mpm.sqrt(mpf(v.numerator) / v.denominator) if min(len(one), len(two)) > 1 else None
        value = mpf(d.numerator) / d.denominator
        out['time'].append(float(t))
        out['difference'].append(float(d))
        out['se'].append(number(se))
        out['lower'].append(None if se is None else number(value - z * se))
        out['upper'].append(None if se is None else number(value + z * se))
    # The pseudo-score test, each system's part summed over every age.
    groups = []
    for g in (one, two):
        groups.append([(F(s['end']), [(F(t), F(c)) for t, c in zip(s['times'], s.get('costs') or [1] * len(s['times']))]) for s in g])
    score, own = F(0), [[F(0)] * len(g) for g in groups]
    for t in ages:
        watched = [[i for i, (end, _) in enumerate(g) if end >= t] for g in groups]
        n = [len(w) for w in watched]
        w = F(n[0] * n[1], n[0] + n[1])
        means = []
        for g in (0, 1):
            d = {i: sum((c for u, c in groups[g][i][1] if u == t), F(0)) for i in watched[g]}
            mean = sum(d.values(), F(0)) / n[g]
            means.append(mean)
            for i in watched[g]:
                own[g][i] += w / n[g] * (d[i] - mean)
        score += w * (means[0] - means[1])
    variance = sum((r * r for g in own for r in g), F(0))
    if min(len(one), len(two)) > 1 and variance > 0:
        chi = score * score / variance
        chi = mpf(chi.numerator) / chi.denominator
        out['test'] = {'chi': number(chi), 'p': number(chi_gt(chi, 1))}
    else:
        out['test'] = None
    return out


# --- The models ----------------------------------------------------------------------------------

def last_counts(s):
    """Whether the system's last repair ended its watch."""
    return bool(s['failure'])


def logs(systems):
    ends = [mpf(s['end']) for s in systems]
    return ends, [[mpf(t) for t in s['times']] for s in systems]


def power_law(systems, method, level, at, ahead):
    ends, times = logs(systems)
    n = sum(len(t) for t in times)
    # In units of the longest watch, so that every digit counts at any size.
    unit = max(ends)
    z = normal_quantile((1 + mpf(level)) / 2)
    m = n - sum(1 for s in systems if last_counts(s))
    out = {}
    if method == 'least-squares':
        points = [(mpm.log(t), mpm.log(mpf(sum(1 for u in own if u <= t)) / t)) for own in times for t in own]
        mx, my = mpm.fsum(p[0] for p in points) / n, mpm.fsum(p[1] for p in points) / n
        slope = mpm.fsum((x - mx) * (y - my) for x, y in points) / mpm.fsum((x - mx) ** 2 for x, _ in points)
        beta, ln_lambda = 1 + slope, my - slope * mx
        phi = ln_lambda + beta * mpm.log(unit)
        covariance = None
    else:
        def log_likelihood(b, f):
            """In (beta, ln of the repairs expected by the longest watch's end)."""
            total = mpf(0)
            for end, own in zip(ends, times):
                for t in own:
                    total += f + mpm.log(b) + (b - 1) * mpm.log(t / unit) - mpm.log(unit)
                total -= mpm.exp(f + b * mpm.log(end / unit))
            return total

        def fitted(b):
            return mpm.log(n) - mpm.log(mpm.fsum((end / unit) ** b for end in ends))

        s = mpm.fsum(mpm.log(end / t) for end, own in zip(ends, times) for t in own)
        if method == 'conditional':
            beta = m / s
        else:
            start = n / s if s else mpf(1)
            h = mpf(10) ** -12
            profile = lambda b: log_likelihood(b, fitted(b))
            slope = lambda b: n / b + mpm.fsum(mpm.log(t / unit) for own in times for t in own) - n * mpm.fsum(
                (e / unit) ** b * mpm.log(e / unit) for e in ends) / mpm.fsum((e / unit) ** b for e in ends)
            beta = invert(lambda b: -slope(b), mpf(0), start / 4, start * 4)
            # The log-likelihood itself is highest there.
            check(profile(beta) >= profile(beta * (1 + h)) and profile(beta) >= profile(beta * (1 - h)), 'a maximum')
        phi = fitted(beta)
        out['logLikelihood'] = number(log_likelihood(beta, phi)) if method == 'ml' else None
        # The information by numerical second derivatives of the log-likelihood.
        with mpm.workdps(80):
            f = log_likelihood
            i11 = -mpm.diff(lambda b: f(b, phi), beta, 2)
            i22 = -mpm.diff(lambda p: f(beta, p), phi, 2)
            i12 = -mpm.diff(lambda b: mpm.diff(lambda p: f(b, p), phi), beta)
            if method == 'conditional':
                # The shape's variance is beta^2/M; the count of repairs is Poisson given it.
                variance = beta ** 2 / m
                shift = -i12 / i22
                covariance = (variance, shift * variance, 1 / i22 + shift ** 2 * variance)
            else:
                det = i11 * i22 - i12 ** 2
                covariance = (i22 / det, -i12 / det, i11 / det)

    def point(g, scale=mpm.exp):
        """An estimate exp(g(beta, phi)) with its delta-method error and limits on its logarithm."""
        value = mpm.exp(g(beta, phi))
        if covariance is None:
            return {'estimate': number(value), 'se': None, 'lower': None, 'upper': None}
        with mpm.workdps(60):
            db, dp = mpm.diff(lambda b: g(b, phi), beta), mpm.diff(lambda p: g(beta, p), phi)
        se = mpm.sqrt(db ** 2 * covariance[0] + 2 * db * dp * covariance[1] + dp ** 2 * covariance[2])
        return {'estimate': number(value), 'se': number(value * se), 'lower': number(value * mpm.exp(-z * se)), 'upper': number(value * mpm.exp(z * se))}

    out['shape'] = point(lambda b, p: mpm.log(b))
    if method == 'conditional':
        # Its own exact limits.
        a = (1 - mpf(level)) / 2
        out['shape'].update(lower=number(chi_quantile(a, 2 * m) / (2 * s)), upper=number(chi_quantile(1 - a, 2 * m) / (2 * s)))
    out['scale'] = point(lambda b, p: mpm.log(unit) - p / b)
    out['lambda'] = number(mpm.exp(phi - beta * mpm.log(unit)))
    out['at'] = []
    for t in at:
        ln = mpm.log(mpf(t) / unit)
        out['at'].append({
            'time': t,
            'expected': point(lambda b, p: p + b * ln),
            'intensity': point(lambda b, p: mpm.log(b) + p + b * ln - mpm.log(mpf(t))),
            'mtbf': point(lambda b, p: mpm.log(mpf(t)) - mpm.log(b) - p - b * ln),
        })
    if ahead is not None:
        out['ahead'] = point(lambda b, p: p + mpm.log(mpm.fsum(((e + mpf(ahead)) / unit) ** b - (e / unit) ** b for e in ends)))
    alpha = 1 - mpf(level)
    s = mpm.fsum(mpm.log(end / t) for end, own in zip(ends, times) for t in own)
    if method != 'least-squares':
        # 2 M beta/(M/s) = 2 beta s is chi-square on 2M given the repairs, whatever the systems' ends.
        if m > 0 and s > 0:
            out['exactShape'] = {'lower': number(chi_quantile(alpha / 2, 2 * m) / (2 * s)), 'upper': number(chi_quantile(1 - alpha / 2, 2 * m) / (2 * s))}
            out['unbiased'] = number((m - 1) / s) if m > 1 else None
        if len(systems) == 1 and m > 0 and s > 0:
            out['current'] = current(systems[0], s, alpha)
    shapes = []
    for end, own, system in zip(ends, times, systems):
        mi = len(own) - (1 if last_counts(system) else 0)
        si = mpm.fsum(mpm.log(end / t) for t in own)
        if mi > 0 and si > 0:
            shapes.append((mi, si))
    if len(shapes) > 1:
        total = sum(mi for mi, _ in shapes)
        pooled = total / mpm.fsum(si for _, si in shapes)
        lr = 2 * mpm.fsum(mi * mpm.log(mi / si) for mi, si in shapes) - 2 * total * mpm.log(pooled)
        k = len(shapes)
        lr /= 1 + (mpm.fsum(mpf(1) / mi for mi, _ in shapes) - mpf(1) / total) / (6 * (k - 1))
        out['equal'] = {'chi': number(lr), 'df': k - 1, 'p': number(chi_gt(lr, k - 1))}
    return out


def current(system, s, alpha):
    """One system's exact limits of the intensity at the end of its watch."""
    n, end = len(system['times']), mpf(system['end'])
    if last_counts(system):
        # 4 psi s = V W, V chi-square on 2n and W on 2(n - 1). With G and E gammas of shapes n and
        # n - 1, P(G > y) = e^-y sum_{k<n} y^k/k! and int_0^inf e^(v - 1) exp(-e - x/e) de =
        # 2 x^(v/2) K_v(2 sqrt x), so P(G E > x) is a finite sum of Bessel functions.
        def gt(x):
            r = mpm.sqrt(x)
            bessel = [mpm.besselk(0, 2 * r), mpm.besselk(1, 2 * r)]
            for v in range(1, n):
                bessel.append(bessel[v - 1] + v / r * bessel[v])
            return 2 / mpm.gamma(n - 1) * mpm.fsum(r ** (n - 1 + k) * bessel[abs(n - 1 - k)] / mpm.factorial(k) for k in range(n))

        limits = [invert(lambda x: 1 - gt(x), p, mpf(n) ** 2 / 16, mpf(n) ** 2 * 16) for p in (alpha / 2, 1 - alpha / 2)]
        # G E = V W/4 = psi s.
        return {'lower': number(limits[0] / s / end), 'upper': number(limits[1] / s / end)}

    def tails(w):
        term, below, above = mpf(1), mpf(0), mpf(0)
        k = 1
        term = w
        total = mpf(0)
        while True:
            total += term
            if k <= n:
                below += term
            if k >= n:
                above += term
            k += 1
            term *= w / (k * mpf(k - 1))
            if k > n and term < total * mpf(10) ** -45 and k * (k - 1) > w:
                return below / total, above / total

    lower = invert(lambda w: tails(w)[1], alpha / 2, mpf(n) ** 2 / 16 + mpf(1) / 100, mpf(n) ** 2 * 16) if n > 1 else None
    upper = invert(lambda w: -tails(w)[0], -alpha / 2, mpf(n) ** 2 / 16 + mpf(1) / 100, mpf(n) ** 2 * 16)
    # One repair is the fewest there can be, so nothing bounds the intensity below but 0.
    return {'lower': 0.0 if lower is None else number(lower / s / end), 'upper': number(upper / s / end)}


def poisson(systems, level, at, ahead):
    ends, times = logs(systems)
    n, total = sum(len(t) for t in times), mpm.fsum(ends)
    alpha = 1 - mpf(level)
    every = all(last_counts(s) for s in systems)
    # Of 2 rate total: chi-square on 2n when every watch ended with a repair, else up to 2n + 2.
    low = chi_quantile(alpha / 2, 2 * n) / (2 * total) if n else mpf(0)
    high = chi_quantile(1 - alpha / 2, 2 * n if every else 2 * n + 2) / (2 * total)
    rate = n / total
    se = mpm.sqrt(mpf(n)) / total

    def scaled(k):
        return {'estimate': number(k * rate), 'se': number(k * se), 'lower': number(k * low), 'upper': number(k * high)}

    mtbf = {'estimate': number(1 / rate) if n else None, 'se': number(1 / rate / mpm.sqrt(mpf(n))) if n else None, 'lower': number(1 / high), 'upper': number(1 / low) if n else None}
    out = {'rate': scaled(1), 'mtbf': mtbf, 'at': [{'time': t, 'expected': scaled(mpf(t)), 'intensity': scaled(1), 'mtbf': mtbf} for t in at]}
    out['logLikelihood'] = number(n * mpm.log(rate) - n) if n else 0.0
    if ahead is not None:
        out['ahead'] = scaled(mpf(ahead) * len(systems))
    if len(systems) > 1 and n:
        g = 2 * mpm.fsum(len(t) * mpm.log(len(t) * total / (n * end)) for t, end in zip(times, ends) if t)
        out['equal'] = {'chi': number(g), 'df': len(systems) - 1, 'p': number(chi_gt(g, len(systems) - 1))}
    return out


def trend(systems):
    ends, times = logs(systems)
    out = {}

    def pair(count, log_sum, z):
        chi = 2 * log_sum
        return {
            'mil': {'chi': number(chi), 'df': 2 * count, 'p': number(two_sided(chi_le(chi, 2 * count), chi_gt(chi, 2 * count)))},
            'laplace': {'z': number(z), 'p': number(two_sided(normal(z), normal(-z)))},
        }

    own = [t[:-1] if last_counts(s) else t for t, s in zip(times, systems)]
    count = sum(len(t) for t in own)
    if count:
        log_sum = mpm.fsum(mpm.log(end / t) for end, ts in zip(ends, own) for t in ts)
        z = mpm.fsum(t - end / 2 for end, ts in zip(ends, own) for t in ts) / mpm.sqrt(mpm.fsum(len(ts) * end ** 2 for end, ts in zip(ends, own)) / 12)
        out['pooled'] = pair(count, log_sum, z)
    else:
        out['pooled'] = None
    longest = max(ends)
    total = mpm.fsum(ends)
    on_test = sorted(mpm.fsum(min(t, end) for end in ends) for ts in times for t in ts)
    out['totalTime'] = [number(v / total) for v in on_test]
    if any(end == longest and last_counts(s) for end, s in zip(ends, systems)):
        on_test = on_test[:-1]
    if on_test:
        count = len(on_test)
        log_sum = mpm.fsum(mpm.log(total / v) for v in on_test)
        z = mpm.fsum(v - total / 2 for v in on_test) / (total * mpm.sqrt(mpf(count) / 12))
        out['ttt'] = pair(count, log_sum, z)
        u = [v / total for v in on_test]
        if u[-1] < 1:
            a2 = -count - mpm.fsum((2 * k + 1) * (mpm.log(u[k]) + mpm.log1p(-u[count - 1 - k])) for k in range(count)) / count
            out['ttt']['ad'] = {'a2': number(a2), 'p': number(ad_tail(a2))}
        else:
            out['ttt']['ad'] = None
    else:
        out['ttt'] = None
    return out


# --- The cases -----------------------------------------------------------------------------------

def system(times, end=None, group=0, costs=None):
    times = list(times)
    made = {'times': times, 'end': times[-1] if end is None else end, 'failure': end is None, 'group': group}
    if costs is not None:
        made['costs'] = list(costs)
    return made


COMPRESSOR = [1850, 2270, 2890, 3120, 3130, 3320, 3570, 3620, 3640, 4020, 4410, 4800, 4880, 5560, 5980]
GROWTH = [5, 40, 43, 175, 389, 712, 747, 795, 1299, 1478]
VALVES = {
    251: ([], 761), 328: ([326, 653, 653], 667), 329: ([], 665), 331: ([87], 663), 390: ([92], 653), 392: ([258, 328, 377, 621], 650),
    393: ([61, 539], 648), 394: ([254, 276, 298, 640], 644), 395: ([76, 538], 642), 397: ([349, 404, 561], 649), 398: ([], 631),
    400: ([120, 479], 614), 402: ([139, 139], 589), 404: ([573], 589), 405: ([165, 408, 604], 606), 407: ([344, 497], 613),
    408: ([265, 586], 595), 409: ([166, 206, 348], 389), 411: ([410, 581], 601), 414: ([], 587), 416: ([202, 563, 570], 585),
    418: ([], 578), 422: ([], 582), 252: ([], 759), 330: ([84], 667), 389: ([646], 653), 391: ([], 651), 399: ([], 596),
    401: ([323, 449], 582), 415: ([367], 603), 419: ([], 578), 327: ([98], 667), 396: ([635], 641), 406: ([249], 594), 410: ([], 601),
    412: ([], 611), 420: ([], 586), 403: ([], 593), 413: ([], 608), 417: ([], 587), 421: ([], 585),
}


def cases():
    r = random.Random(1129)
    yield {'name': "the Learn article's compressor", 'systems': [system(COMPRESSOR, 6000)], 'at': [6000, 3000], 'ahead': 1000}
    yield {'name': "the compressor by the conditional estimate", 'systems': [system(COMPRESSOR, 6000)], 'method': 'conditional', 'at': [6000], 'ahead': 1000}
    yield {'name': "the compressor as a constant rate", 'systems': [system(COMPRESSOR, 6000)], 'model': 'poisson', 'at': [6000], 'ahead': 1000}
    yield {'name': "the e-Handbook's reliability improvement test", 'systems': [system(GROWTH, 1500)], 'level': 0.8, 'at': [1500]}
    yield {'name': "the e-Handbook's improvement test by least squares", 'systems': [system(GROWTH, 1500)], 'method': 'least-squares', 'at': [1500], 'ahead': 100}
    yield {'name': "the e-Handbook's five repairs in 300 days", 'systems': [system([22, 58, 71, 156, 225], 300)], 'at': [300]}
    yield {'name': 'a system watched until its last repair', 'systems': [system(COMPRESSOR)], 'at': [5980], 'ahead': 500, 'level': 0.9}
    yield {'name': 'a system watched until its last repair, conditional', 'systems': [system([12.5, 77.1, 80.3, 192.4])], 'method': 'conditional', 'at': [192.4]}
    yield {'name': 'one repair', 'systems': [system([40.0], 100.0)], 'at': [100.0], 'ahead': 10}
    yield {'name': 'two repairs, the last ending the watch', 'systems': [system([40.0, 100.0])], 'at': [50.0]}
    valves = [system(t, e) for t, e in VALVES.values()]
    yield {'name': "Nelson's valve seats", 'systems': valves, 'at': [600], 'ahead': 100}
    yield {'name': "Nelson's valve seats as a constant rate", 'systems': valves, 'model': 'poisson', 'level': 0.9, 'at': [600], 'ahead': 100}
    yield {'name': "Nelson's valve seats by least squares", 'systems': valves, 'method': 'least-squares', 'at': [600]}
    yield {'name': 'the valve seats, odd engines against even', 'systems': [dict(s, group=i % 2) for i, s in enumerate(valves)]}

    def drawn(k, beta, theta, span, group=0, failure=0.0, costs=False, digits=1):
        for _ in range(k):
            end = round(r.uniform(*span), digits)
            t, own = 0.0, []
            while True:
                t += r.expovariate(1)
                age = round(theta * t ** (1 / beta), digits)
                if age > end:
                    break
                if age > 0:
                    own.append(age)
            c = [round(r.lognormvariate(4, 0.8), 2) for _ in own] if costs else None
            if own and r.random() < failure:
                yield system(own, group=group, costs=c)
            else:
                yield system(own, end, group=group, costs=c)

    yield {'name': 'twelve wearing presses, watched for different spans', 'systems': list(drawn(12, 1.7, 400, (300, 1500))), 'at': [1000, 200.5], 'ahead': 250}
    yield {'name': 'twelve presses, conditional', 'systems': list(drawn(12, 1.7, 400, (300, 1500), failure=0.5)), 'method': 'conditional', 'at': [1000], 'ahead': 250, 'level': 0.99}
    yield {'name': 'two groups of pumps with the cost of each repair', 'systems': list(drawn(9, 1.0, 90, (200, 700), costs=True)) + list(drawn(7, 1.4, 60, (150, 500), group=1, costs=True)), 'at': [300], 'ahead': 50}
    yield {'name': 'two groups, constant rates', 'systems': list(drawn(6, 1.0, 90, (200, 700))) + list(drawn(8, 1.0, 45, (150, 500), group=1, failure=1.0)), 'model': 'poisson', 'ahead': 50}
    yield {'name': 'three groups', 'systems': [s for g in range(3) for s in drawn(4, 0.6 + 0.4 * g, 50, (100, 400), group=g, failure=0.3)]}
    yield {'name': 'improving systems all watched to one age', 'systems': [dict(s, end=500.0, failure=False) for s in drawn(5, 0.6, 20, (500, 500))], 'at': [500]}
    yield {'name': 'one system in each group', 'systems': [system([10.0, 30.0, 35.0], 50.0), system([20.0, 45.0], 60.0, group=1)]}
    yield {'name': 'no repairs, a constant rate', 'systems': [system([], 1200.0), system([], 800.0)], 'model': 'poisson', 'at': [100.0], 'ahead': 10}
    base = list(drawn(6, 1.5, 100, (150, 600)))
    for name, factor in (('ages near 1e150', 2.0 ** 498), ('ages near 1e-150', 2.0 ** -498)):
        scaled = [dict(s, times=[t * factor for t in s['times']], end=s['end'] * factor) for s in base]
        yield {'name': name, 'systems': scaled, 'at': [500 * factor], 'ahead': 100 * factor}
    yield {'name': 'every repair in the last hour of a billion', 'systems': [system([1e9 - 0.875, 1e9 - 0.5, 1e9 - 0.25, 1e9 - 0.125], 1e9), system([1e9 - 0.75, 1e9 - 0.375], 1e9)], 'at': [1e9]}
    yield {'name': 'three hundred repairs of one system', 'systems': list(drawn(1, 1.2, 1.0, (120, 120), digits=3)), 'at': [120.0]}


def work(case):
    level = case.get('level', 0.95)
    z = normal_quantile((1 + mpf(level)) / 2)
    systems = case['systems']
    groups = []
    exact = []
    for g in range(1 + max(s['group'] for s in systems)):
        own = [s for s in systems if s['group'] == g]
        table, steps, _ = mcf(own, z)
        exact.append((own, steps))
        n = sum(len(s['times']) for s in own)
        at = case.get('at') or [max(s['end'] for s in own)]
        if case.get('model') == 'poisson':
            fit = poisson(own, level, at, case.get('ahead'))
        else:
            fit = power_law(own, case.get('method', 'ml'), level, at, case.get('ahead'))
        groups.append({'systems': len(own), 'repairs': n, 'mcf': table, 'fit': fit, 'trend': trend(own) if n else None})
    out = {'groups': groups}
    if len(exact) == 2:
        out['difference'] = difference(exact[0][0], exact[1][0], exact[0][1], exact[1][1], z)
    return out


def main():
    out = []
    for case in cases():
        given = {k: v for k, v in case.items() if k != 'name'}
        out.append({'name': case['name'], 'input': given, 'expected': work(case)})
        print(case['name'], file=sys.stderr)
    by = {c['name']: c['expected']['groups'][0] for c in out}

    # The e-Handbook's worked examples, as it prints them.
    growth = by["the e-Handbook's reliability improvement test"]
    unbiased = growth['fit']['unbiased']
    near(1 - unbiased, 0.5165, 5e-5, 'the growth slope')
    near(10 / 1500 ** unbiased, 0.2913, 5e-5, "the growth model's a")
    near(1500 / (10 * unbiased), 310.234, 5e-4, 'the MTBF at the end')
    five = by["the e-Handbook's five repairs in 300 days"]['trend']['pooled']
    near(five['mil']['chi'], 13.28, 5e-3, 'the MIL-HDBK statistic')
    check(five['mil']['df'] == 10, 'its degrees of freedom')
    for r, low, high in ((10, 0.5438, 2.0853), (0, 0.2711, None)):
        near(float(2 * max(r, 1) / chi_quantile(mpf('0.975'), 2 * r + 2)) if r else float(1 / (chi_quantile(mpf('0.975'), 2) / 2)), low, 5e-5, f'the lower MTBF factor of {r}')
        if high:
            near(float(2 * r / chi_quantile(mpf('0.025'), 2 * r)), high, 5e-5, f'the upper MTBF factor of {r}')
    # SciPy's chi-square, as a separate implementation.
    from scipy import stats

    for case in out:
        for group in case['expected']['groups']:
            for test in ((group['trend'] or {}).get('pooled'), (group['trend'] or {}).get('ttt')):
                if test:
                    chi, df = test['mil']['chi'], test['mil']['df']
                    near(min(1, 2 * min(stats.chi2.cdf(chi, df), stats.chi2.sf(chi, df))), test['mil']['p'], 1e-9, case['name'])
    # The 10% and 5% points of the limiting distribution (Stephens, "EDF statistics for goodness of fit
    # and some comparisons", Journal of the American Statistical Association 69, 1974, Table 1).
    near(float(ad_tail(mpf('1.933'))), 0.1, 5e-5, 'the 10% point')
    near(float(ad_tail(mpf('2.492'))), 0.05, 5e-5, 'the 5% point')
    # Several values of the limiting distribution, for the engine's own function.
    tails = [[a, float(ad_tail(mpf(a)))] for a in (0.05, 0.1, 0.2, 0.35, 0.5, 0.8, 1.2, 1.933, 2.492, 3.0, 3.857, 5.0, 7.5, 10.0, 15.0)]
    json.dump({'cases': out, 'andersonDarling': tails}, sys.stdout, ensure_ascii=False, separators=(',', ':'))
    print()


if __name__ == '__main__':
    main()
