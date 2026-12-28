"""Reference values for Cox regression (P11), worked out by mpmath at 40 digits from the definitions.

Cox's model (Cox, "Regression models and life-tables", Journal of the Royal Statistical Society B 34,
1972, pp. 187-220) gives a unit with the predictors x the hazard h0(t) exp(x'b), h0 left free (one
for each stratum). A row is at risk at an event time t of its stratum when start < t <= stop. With
D the d events at t, R the rows at risk there and r = exp(x'b), t's part of the partial likelihood is

    Breslow (1974)    prod_D r / (sum_R r)^d
    Efron (1977)      prod_D r / prod_{l=0}^{d-1} (sum_R r - (l/d) sum_D r)
    exact (Cox 1972)  prod_D r / sum over the subsets S of R of size d of prod_S r.

This script writes each as it stands, going over the rows for every event time (and over every
subset for the exact one), and finds the maximum by Newton's method with the derivatives summed
draw by draw, where the engine works on trees of partial sums, moments of a conditional Bernoulli
sample and double-double arithmetic. From the maximum, with I the information there:

- the coefficients, their standard errors from I's inverse, ln L at the maximum and at 0, the
  model's likelihood-ratio, Wald and score tests, and each term's (the likelihood ratio by a fit
  without it, the score from that fit);
- with clusters, Lin and Wei's (1989) sandwich I^-1 (sum over clusters of u u') I^-1, u a cluster's
  sum of score residuals, and the model's robust score test U'(sum of u u' at b = 0)^-1 U;
- the generalized R-squared (1 - exp(-LR/n))/(1 - exp(2 lnL0/n)) (Nagelkerke 1991), AIC = -2 lnL + 2p,
  AICc and BIC with the number of events as the sample size, as common quality software's help gives
  them, and Harrell's concordance: of the pairs of a stratum at risk together where one has its event
  first, the share where that one has the larger x'b, a tie counting one half;
- the baseline: each event time adds sum_l 1/phi_l to the cumulative hazard (phi_l the draw's
  denominator; Breslow's for the exact method), H(t | x) = exp(x'b) H0(t), S = exp(-H), and Var ln H by
  Tsiatis's and Link's two terms, (sum 1/phi^2 + q'I^-1 q)/H0^2 with q = sum (xbar_l - x)/phi_l;
- the martingale residuals d - H (a tied event is charged 1 - l/d of draw l under Efron), Cox and
  Snell's d - M and the deviance residuals sign(M) sqrt(-2(M + d ln(d - M)));
- Grambsch and Therneau's (1994) test of proportional hazards as the score test it is: the model
  gains x g(t), and the score and information of the added coefficients at 0 are summed draw by draw
  (not with each draw's variance replaced by the average, the approximation common quality software's
  help describes). g is t, ln t, the average rank of the event times or 1 less the left-continuous
  Kaplan-Meier estimate of every row.

Published results it reproduces (checked below): the two small data sets that Therneau works by hand
in "Software validation", a vignette of R's survival package (2022): for the first b = ln((3 + sqrt 33)/2)
= 1.475285 by Breslow, 1.676857 by Efron with ln L(0) = -4.276666 and information 0.612632 (he prints -3.358979
for ln L there, where his own formula gives -3.358975), and no maximum by the exact method; for the second, of (start, stop] rows, b = -0.084526 by Breslow, U(0) = -2/15 and
information 2821/1800 at 0. The leukemia remissions of Freireich et al. (Blood 21, 1963) are the data
of Cox's paper; their numbers here are this script's, checked against statsmodels' PHReg.

Whether the likelihood has a maximum at all is settled apart, in whole numbers: 600 small data sets
with a yes or no each, from the edges of the cone of directions that rank every event first.

The output is src/analyses/references/cox-regression.json. Run from the repository root:

    python3 scripts/references/coxRegression.py > src/analyses/references/cox-regression.json
"""
import itertools, json, math, random, sys

import mpmath as mpm
import numpy as np

mpm.mp.dps = 40
mpf = mpm.mpf


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def solve(a, b):
    """a^-1 b for a symmetric positive definite a, by Gauss-Jordan elimination."""
    n = len(a)
    if n == 0:
        return []
    return [v for v in mpm.lu_solve(mpm.matrix(a), mpm.matrix(b))]


def inverse(a):
    n = len(a)
    if n == 0:
        return []
    m = mpm.matrix(a) ** -1
    return [[m[i, j] for j in range(n)] for i in range(n)]


def quad(a, v):
    return sum(v[i] * a[i][j] * v[j] for i in range(len(v)) for j in range(len(v)))


def dot(a, b):
    return sum((x * y for x, y in zip(a, b)), mpf(0))


class Data:
    """The rows, with the design as lists of mpf, one a row."""

    def __init__(self, stop, event, x, start=None, strata=None, ties='efron'):
        self.n = len(stop)
        self.stop = [mpf(v) for v in stop]
        self.start = [mpf(v) for v in start] if start else None
        self.event = event
        self.x = x
        self.p = len(x[0]) if x else 0
        self.strata = strata or [0] * self.n
        self.ties = ties
        self.moments = []  # (stratum, time, events, at risk)
        for s in sorted(set(self.strata)):
            times = sorted({self.stop[i] for i in range(self.n) if event[i] and self.strata[i] == s})
            for t in times:
                dead = [i for i in range(self.n) if event[i] and self.strata[i] == s and self.stop[i] == t]
                risk = [i for i in range(self.n)
                        if self.strata[i] == s and self.stop[i] >= t and (self.start is None or self.start[i] < t)]
                self.moments.append((s, t, dead, risk))

    def draws(self, b, ties=None):
        """Each event time's draws: (stratum, time, dead, risk, [(phi, weights by row, mean)])."""
        ties = ties or self.ties
        eta = [dot(row, b) for row in self.x]
        top = max(eta)
        r = [mpm.exp(e - top) for e in eta]
        for s, t, dead, risk in self.moments:
            d = len(dead)
            out = []
            for l in range(d):
                share = mpf(l) / d if ties == 'efron' else mpf(0)
                w = {i: r[i] * (1 - share if i in dead else 1) for i in risk}
                phi = sum(w.values())
                mean = [sum(w[i] * self.x[i][j] for i in risk) / phi for j in range(len(b))]
                out.append((phi, w, mean, share))
            yield s, t, dead, risk, out
        self.top = top

    def parts(self, b):
        """Each event time's ln L, score and information."""
        p = len(b)
        eta = [dot(row, b) for row in self.x]
        if self.ties == 'exact':
            for s, t, dead, risk in self.moments:
                subsets = list(itertools.combinations(risk, len(dead)))
                weights, sums = [], []
                for sub in subsets:
                    weights.append(mpm.exp(sum(eta[i] for i in sub)))
                    sums.append([sum(self.x[i][j] for i in sub) for j in range(p)])
                total = sum(weights)
                mean = [sum(w * v[j] for w, v in zip(weights, sums)) / total for j in range(p)]
                info = [[sum(w * (v[j] - mean[j]) * (v[k] - mean[k]) for w, v in zip(weights, sums)) / total
                         for k in range(p)] for j in range(p)]
                yield t, sum(eta[i] for i in dead) - mpm.log(total), \
                    [sum(self.x[i][j] for i in dead) - mean[j] for j in range(p)], info
            return
        for s, t, dead, risk, draws in self.draws(b):
            value = sum(eta[i] for i in dead)
            score = [sum(self.x[i][j] for i in dead) for j in range(p)]
            info = [[mpf(0)] * p for _ in range(p)]
            for phi, w, mean, _ in draws:
                value -= mpm.log(phi) + max(eta)
                for j in range(p):
                    score[j] -= mean[j]
                    for k in range(p):
                        info[j][k] += sum(w[i] * (self.x[i][j] - mean[j]) * (self.x[i][k] - mean[k]) for i in risk) / phi
            yield t, value, score, info

    def at(self, b, g=None):
        """ln L, its gradient and the information at b, each event time weighed by g(t) if given."""
        p = len(b)
        value, score, info = mpf(0), [mpf(0)] * p, [[mpf(0)] * p for _ in range(p)]
        for t, v, u, m in self.parts(b):
            weight = g(t) if g else mpf(1)
            value += v
            for j in range(p):
                score[j] += weight * u[j]
                for k in range(p):
                    info[j][k] += weight * m[j][k]
        return value, score, info

    def fit(self):
        b = [mpf(0)] * self.p
        value, score, info = self.at(b)
        for _ in range(200):
            if self.p == 0:
                break
            step = solve(info, score)
            scale = mpf(1)
            for _ in range(60):
                new = [a + scale * s for a, s in zip(b, step)]
                nv, ns, ni = self.at(new)
                if nv >= value - mpf(10) ** -30:
                    break
                scale /= 2
            done = max(abs(s) * mpm.sqrt(info[j][j]) for j, s in enumerate(step)) < mpf(10) ** -30
            b, value, score, info = new, nv, ns, ni
            if done:
                break
        else:
            raise SystemExit('Newton did not settle')
        return b, value, info

    def without(self, keep):
        other = Data.__new__(Data)
        other.__dict__.update(self.__dict__)
        other.x = [[row[j] for j in keep] for row in self.x]
        other.p = len(keep)
        return other


def chi_p(x, df):
    return mpm.gammainc(mpf(df) / 2, x / 2, mpm.inf, regularized=True) if x > 0 else mpf(1)


def km_before(data):
    """1 less the Kaplan-Meier estimate just before each event time, over every row, strata aside."""
    out, s = {}, mpf(1)
    for t in sorted({data.stop[i] for i in range(data.n) if data.event[i]}):
        out[t] = 1 - s
        d = sum(1 for i in range(data.n) if data.event[i] and data.stop[i] == t)
        r = sum(1 for i in range(data.n) if data.stop[i] >= t and (data.start is None or data.start[i] < t))
        s *= 1 - mpf(d) / r
    return out


def ranks(data):
    times = sorted(data.stop[i] for i in range(data.n) if data.event[i])
    return {t: mpf(times.index(t) + 1 + times.index(t) + times.count(t)) / 2 for t in times}


def proportional(data, b, info, transform):
    p = data.p
    if transform == 'identity':
        g = {t: t for _, t, _, _ in data.moments}
    elif transform == 'log':
        g = {t: mpm.log(t) for _, t, _, _ in data.moments}
    elif transform == 'rank':
        g = ranks(data)
    else:
        g = km_before(data)
    _, u, m1 = data.at(b, lambda t: g[t])
    _, _, m2 = data.at(b, lambda t: g[t] ** 2)
    inv = inverse(info)
    v = [[m2[j][k] - sum(m1[j][a] * inv[a][c] * m1[c][k] for a in range(p) for c in range(p)) for k in range(p)]
         for j in range(p)]
    # The score has a mean of 0 in b's own direction, so centring g changes nothing.
    each = [u[j] ** 2 / v[j][j] if v[j][j] > mpf(10) ** -25 * abs(m2[j][j]) else None for j in range(p)]
    whole = None
    if len({t for _, t, _, _ in data.moments}) > 1:
        try:
            whole = dot(u, solve(v, u))
        except ZeroDivisionError:
            whole = None
    return each, whole


def concordance(data, b):
    eta = [dot(row, b) for row in data.x]
    good = bad = tied = 0
    for i in range(data.n):
        if not data.event[i]:
            continue
        for j in range(data.n):
            if i == j or data.strata[i] != data.strata[j]:
                continue
            later = data.stop[j] > data.stop[i] or (data.stop[j] == data.stop[i] and not data.event[j])
            if not later or (data.start is not None and data.start[j] >= data.stop[i]):
                continue
            if abs(eta[i] - eta[j]) < mpf(10) ** -30:
                tied += 1
            elif eta[i] > eta[j]:
                good += 1
            else:
                bad += 1
    return good, bad, tied


def traces(data, b):
    """Martingale and score residuals, row by row, and the baseline's increments: (stratum, time,
    events, at risk, sum 1/phi, sum 1/phi^2, sum xbar/phi), by the rows' own definitions (Breslow's
    where the method is exact)."""
    p, n = len(b), data.n
    m = [mpf(1) * e for e in data.event]
    score = [[mpf(0)] * p for _ in range(n)]
    base = []
    top = max(dot(row, b) for row in data.x)
    for s, t, dead, risk, draws in data.draws(b, 'breslow' if data.ties == 'exact' else data.ties):
        add, add2, q = mpf(0), mpf(0), [mpf(0)] * p
        for phi, w, mean, share in draws:
            add += 1 / phi
            add2 += 1 / phi ** 2
            for j in range(p):
                q[j] += mean[j] / phi
            for i in risk:
                m[i] -= w[i] / phi
                for j in range(p):
                    score[i][j] -= (data.x[i][j] - mean[j]) * w[i] / phi
            for i in dead:
                for j in range(p):
                    score[i][j] += (data.x[i][j] - mean[j]) / len(draws)
        base.append((s, t, len(dead), len(risk), add * mpm.exp(-top), add2 * mpm.exp(-2 * top), [v * mpm.exp(-top) for v in q]))
    return m, score, base


def f(v):
    return None if v is None else float(v)


def analyze(case):
    """Everything the engine gives, for one case."""
    x = [[mpf(1) * v for v in row] for row in design(case)]
    ties = case.get('ties', 'efron')
    data = Data(case['time'], case['event'], x, case.get('start'), case.get('strata'), ties)
    kept = [j for j in range(data.p) if j not in case.get('aliased', [])]
    full = data
    data = data.without(kept)
    b, value, info = data.fit()
    zero = [mpf(0)] * data.p
    value0, score0, info0 = data.at(zero)
    inv = inverse(info)
    p, n = data.p, data.n
    d = sum(1 for e in data.event if e)
    groups = [[a for a, j in enumerate(kept) if case['columnTerms'][j] == t] for t in range(len(case['terms']))]
    out = {'coefficients': [f(v) for v in b], 'kept': kept}
    m, score, base = traces(data, b)
    clusters = case.get('clusters')
    cov = inv
    if clusters:
        sums = {}
        for i in range(n):
            u = sums.setdefault(clusters[i], [mpf(0)] * p)
            for j in range(p):
                u[j] += score[i][j]
        middle = [[sum(u[j] * u[k] for u in sums.values()) for k in range(p)] for j in range(p)]
        cov = [[sum(inv[j][a] * middle[a][c] * inv[c][k] for a in range(p) for c in range(p)) for k in range(p)] for j in range(p)]
        # The score residuals at b = 0, for the robust score test.
        at0 = traces(data, zero)[1]
        sums = {}
        for i in range(n):
            u = sums.setdefault(clusters[i], [mpf(0)] * p)
            for j in range(p):
                u[j] += at0[i][j]
        middle0 = [[sum(u[j] * u[k] for u in sums.values()) for k in range(p)] for j in range(p)]
        out['robustScore'] = f(dot(score0, solve(middle0, score0))) if len(sums) > p else None
    se = [mpm.sqrt(cov[j][j]) for j in range(p)]
    out['se'] = [f(v) for v in se]
    out['p'] = [f(mpm.erfc(abs(v / s) / mpm.sqrt(2))) for v, s in zip(b, se)]
    out['logLikelihood'], out['nullLogLikelihood'] = f(value), f(value0)
    lr = 2 * (value - value0)
    out['lr'], out['wald'], out['score'] = f(lr), f(dot(b, solve(cov, b))), f(dot(score0, solve(info0, score0)))
    out['lrP'] = f(chi_p(lr, p))
    out['rSquared'] = f((1 - mpm.exp(-lr / n)) / (1 - mpm.exp(2 * value0 / n)))
    out['aic'] = f(-2 * value + 2 * p)
    out['aicc'] = f(-2 * value + 2 * p + mpf(2) * p * (p + 1) / (d - p - 1)) if d > p + 1 else None
    out['bic'] = f(-2 * value + p * mpm.log(d))
    out['concordance'] = list(concordance(data, b))
    terms = []
    for own in groups:
        if not own:
            terms.append(None)
            continue
        rest = [a for a in range(p) if a not in own]
        block = [[cov[a][c] for c in own] for a in own]
        wald = dot([b[a] for a in own], solve(block, [b[a] for a in own]))
        less = data.without(rest)
        br, vr, _ = less.fit()
        at = [mpf(0)] * p
        for a, v in zip(rest, br):
            at[a] = v
        _, u, i2 = data.at(at)
        terms.append({'df': len(own), 'wald': f(wald), 'lr': f(2 * (value - vr)), 'score': f(dot(u, solve(i2, u)))})
    out['terms'] = terms
    out['proportional'] = {}
    for transform in case.get('transforms', ['km', 'identity', 'log', 'rank']):
        each, whole = proportional(data, b, info, transform)
        out['proportional'][transform] = {'each': [f(v) for v in each], 'global': f(whole)}
    out['martingale'] = [f(v) for v in m]
    dev = []
    for v, e in zip(m, data.event):
        inside = -2 * (v + (mpm.log(1 - v) if e else 0))
        dev.append(f(mpm.sign(v) * mpm.sqrt(max(inside, 0))))
    out['deviance'] = dev
    # The curves at the reference setting (and the new settings), with their 95% (or level) limits.
    level = mpf(str(case.get('level', 0.95)))
    z = mpm.sqrt(2) * mpm.erfinv(level)
    ref = [reference_row(case)[j] for j in kept]
    curves = {}
    running = {}
    for s, t, dd, rr, add, add2, q in base:
        state = running.setdefault(s, [mpf(0), mpf(0), [mpf(0)] * p])
        state[0] += add
        state[1] += add2
        state[2] = [a + c for a, c in zip(state[2], q)]
        h = state[0] * mpm.exp(dot(ref, b))
        gap = [a - r * state[0] for a, r in zip(state[2], ref)]
        var = (state[1] + quad(cov, gap)) / state[0] ** 2
        half = z * mpm.sqrt(var)
        curves.setdefault(str(s), []).append(
            {'time': f(t), 'events': dd, 'atRisk': rr, 'hazard': f(h), 'survival': f(mpm.exp(-h)),
             'lower': f(mpm.exp(-h * mpm.exp(half))), 'upper': f(mpm.exp(-h * mpm.exp(-half)))})
    out['curves'] = curves
    news = []
    for row in new_rows(case):
        x0 = [row[j] for j in kept]
        gap = [a - r for a, r in zip(x0, ref)]
        e = dot(gap, b)
        half = z * mpm.sqrt(quad(cov, gap))
        news.append({'ratio': f(mpm.exp(e)), 'lower': f(mpm.exp(e - half)), 'upper': f(mpm.exp(e + half))})
    out['predictions'] = news
    check(abs(sum(m)) < mpf(10) ** -25, 'the martingale residuals add to 0')
    return out


def monomial(case, term, row):
    """The columns of a term in a row of (continuous values, codes)."""
    values, codes = row
    c = len(values)
    out = [mpf(1)]
    for q in term:
        if q < c:
            out = [v * mpf(values[q]) for v in out]
        else:
            count = len(case['categorical'][q - c]['levels'])
            out = [v * (1 if codes[q - c] == l else 0) for v in out for l in range(1, count)]
    return out


def columns_of(case, row):
    return [v for term in case['terms'] for v in monomial(case, term, row)]


def design(case):
    n = len(case['time'])
    cont, cats = case.get('continuous', []), case.get('categorical', [])
    probe = [0.0] * len(cont), [0] * len(cats)
    case['columnTerms'] = [t for t, term in enumerate(case['terms']) for _ in monomial(case, term, probe)]
    return [columns_of(case, ([c[i] for c in cont], [c['codes'][i] for c in cats])) for i in range(n)]


def reference_row(case):
    """The continuous predictors at their means over the rows, the categorical ones at their first level."""
    cont, cats = case.get('continuous', []), case.get('categorical', [])
    means = [sum(mpf(v) for v in c) / len(c) for c in cont]
    return columns_of(case, (means, [0] * len(cats)))


def new_rows(case):
    new = case.get('predict')
    if not new:
        return []
    k = len(new['rows'])
    return [columns_of(case, ([c[i] for c in new['continuous']], [c[i] for c in new['categorical']])) for i in range(k)]


# --- The data -----------------------------------------------------------------------------------

def cat(levels, codes):
    return {'levels': levels, 'codes': codes}


# Therneau's test data 1 and 2.
VALID1 = dict(time=[1.0, 1.0, 6.0, 6.0, 8.0, 9.0], event=[1, 0, 1, 1, 0, 1], continuous=[[1.0, 1.0, 1.0, 0.0, 0.0, 0.0]],
              categorical=[], terms=[[0]])
VALID2 = dict(time=[2.0, 3.0, 6.0, 7.0, 8.0, 9.0, 9.0, 9.0, 14.0, 17.0], start=[1.0, 2.0, 5.0, 2.0, 1.0, 7.0, 3.0, 4.0, 8.0, 8.0],
              event=[1, 1, 1, 1, 1, 1, 1, 0, 0, 0], continuous=[[1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0]], categorical=[],
              terms=[[0]])

# Freireich et al.'s 21 pairs of children: weeks in remission on placebo, then on 6-mercaptopurine
# (negative: still in remission).
PAIRS = [(1, 10), (22, 7), (3, -32), (12, 23), (8, 22), (17, 6), (2, 16), (11, -34), (8, -32), (12, -25), (2, -11), (5, -20),
         (4, -19), (15, 6), (8, -17), (23, -35), (5, 6), (11, 13), (4, -9), (1, -6), (8, -10)]
REMISSION = dict(time=[float(abs(v)) for pair in PAIRS for v in pair], event=[int(v > 0) for pair in PAIRS for v in pair],
                 continuous=[], categorical=[cat(['6-MP', 'placebo'], [1, 0] * 21)], terms=[[0]])

# The Learn article's 20 slurry and clean-water pumps.
PUMPS = dict(
    time=[110.0, 222.0, 119.0, 730.0, 41.0, 632.0, 170.0, 134.0, 730.0, 521.0,
          368.0, 170.0, 7.0, 140.0, 5.0, 159.0, 438.0, 17.0, 24.0, 730.0],
    event=[1, 1, 1, 0, 1, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0],
    continuous=[[4.1, 4.2, 3.8, 1.6, 1.7, 2.5, 4.1, 4.4, 3.1, 3.9, 2.5, 4.0, 4.0, 1.7, 4.4, 2.5, 2.0, 3.1, 3.4, 1.6]],
    categorical=[cat(['Clean', 'Slurry'], [0] * 10 + [1] * 10)], terms=[[0], [1]],
    predict=dict(continuous=[[2.0, 4.5]], categorical=[[0, 1]], rows=[21, 22]))


def seeded(seed, n, categories=0, start=False, strata=0, clusters=0, terms=None, grid=None, scale=(0.0, 1.0), columns=2, censor=0.3):
    """Exponential lives of rate exp(x'b), rounded to a grid so that some tie."""
    rng = random.Random(seed)
    cont = [[round(rng.gauss(0, 1), 3) for _ in range(n)] for _ in range(columns)]
    codes = [rng.randrange(categories) for _ in range(n)] if categories else None
    slopes = [rng.uniform(-0.8, 0.8) for _ in range(columns)]
    jumps = [rng.uniform(-1, 1) for _ in range(categories)]
    time, event, begin = [], [], []
    for i in range(n):
        rate = math.exp(sum(s * c[i] for s, c in zip(slopes, cont)) + (jumps[codes[i]] if codes else 0))
        t = rng.expovariate(rate) * 100
        t0 = round(rng.uniform(0, 30), 1) if start else 0.0
        t = t0 + t
        over = rng.random() < censor
        if over:
            t = t0 + (t - t0) * rng.random()
        t = max(round(t, 1) if grid is None else math.ceil(t / grid) * grid, t0 + 0.5)
        time.append(float(t))
        begin.append(t0)
        event.append(int(not over))
    case = dict(time=time, event=event, continuous=[[scale[0] + scale[1] * v for v in c] for c in cont],
                categorical=[cat([chr(65 + k) for k in range(categories)], codes)] if codes else [])
    case['terms'] = terms or [[q] for q in range(columns + (1 if codes else 0))]
    if start:
        case['start'] = begin
    if strata:
        case['strata'] = [rng.randrange(strata) for _ in range(n)]
    if clusters:
        case['clusters'] = [i % clusters for i in range(n)]
    return case


def with_new(case, seed):
    rng = random.Random(seed)
    k = 3
    case['predict'] = dict(continuous=[[rng.choice(c) for _ in range(k)] for c in case['continuous']],
                           categorical=[[rng.randrange(len(c['levels'])) for _ in range(k)] for c in case['categorical']],
                           rows=[len(case['time']) + 1 + i for i in range(k)])
    return case


# A factor that all but one pair of units orders: a finite maximum far out.
FAR = dict(time=[float(i + 1) for i in range(16)], event=[1] * 16,
           continuous=[[16.0, 15.0, 14.0, 13.0, 12.0, 11.0, 9.999, 10.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]], categorical=[], terms=[[0]])

CASES = []


def add(name, base, **more):
    CASES.append(dict(name=name, **{**json.loads(json.dumps(base)), **more}))


for method in ('breslow', 'efron'):
    add(f"Therneau's test data 1, {method}", VALID1, ties=method)
    add(f"Therneau's test data 2, (start, stop] rows, {method}", VALID2, ties=method)
for method in ('breslow', 'efron', 'exact'):
    add(f"Freireich's remissions, {method}", REMISSION, ties=method)
add("Freireich's remissions, a stratum a pair", REMISSION, strata=[i // 2 for i in range(42)])
add("Freireich's remissions, clusters of pairs", REMISSION, clusters=[i // 2 for i in range(42)])
for method in ('breslow', 'efron', 'exact'):
    add(f"the Learn article's pumps, {method}", PUMPS, ties=method)
add('the pumps by service alone', PUMPS, terms=[[1]], ties='breslow', predict=None)
add('the pumps at 90%', PUMPS, level=0.9)
add('two predictors and a factor', with_new(seeded(11, 40, 3), 1))
add('interactions and heavy ties', with_new(seeded(12, 60, 2, grid=20, terms=[[0], [1], [2], [0, 1], [0, 2], [1, 2]]), 2))
add('a full quadratic', seeded(13, 45, terms=[[0], [1], [0, 1], [0, 0], [1, 1]]))
add('start times, strata and ties', with_new(seeded(14, 60, 3, start=True, strata=3, grid=10), 3))
add('clusters with start times', seeded(15, 48, 2, start=True, clusters=16, grid=10))
add('the exact method with start times and a factor', seeded(16, 24, 3, start=True, grid=25), ties='exact', transforms=['km'])
add('predictors a billion off', with_new(seeded(17, 30, 2, scale=(1e9, 1.0)), 4))
add('predictors near 1e150', seeded(18, 25, scale=(0.0, 1e150)))
add('predictors near 1e-150', seeded(19, 25, scale=(0.0, 1e-150)))
shifted = seeded(20, 25)
add('times near 1e150', shifted, time=[t * 1e150 for t in shifted['time']], transforms=['km', 'identity', 'rank'])
far = seeded(21, 25)
add('times a billion off', far, time=[t + 1e9 for t in far['time']], transforms=['km', 'identity', 'rank'])
add('nearly in order: a finite maximum far out', FAR)
sums = seeded(22, 30, 2)
sums['continuous'].append([2 * a - b for a, b in zip(*[[round(v * 1000) for v in c] for c in sums['continuous']])])
sums['terms'] = [[0], [1], [2], [3]]
sums['continuous'] = [[float(round(v * 1000)) for v in c] for c in sums['continuous'][:2]] + [[float(v) for v in sums['continuous'][2]]]
add('an aliased predictor', sums, aliased=[2])
add('two events', dict(time=[3.0, 5.0, 7.0, 7.0], event=[0, 1, 1, 0], continuous=[[1.0, 0.0, 1.0, 0.0]], categorical=[], terms=[[0]]))
add('the exact method with a square far from 0', seeded(23, 36, grid=20, terms=[[0], [0, 0]], scale=(1000.0, 3.0), columns=1), ties='exact', transforms=['rank'])


def runs_off(case):
    """Whether some direction c ranks every event at or above every row at risk with it (under the
    exact method, every row without an event then), not all of them level: ln L then rises along c
    without end and has no maximum. In whole numbers: with the differences d = x_i - x_j spanning the
    space of 2 or 3 predictors, the cone c'd >= 0 is pointed, so if it holds more than 0 one of its
    edges is perpendicular to 1 or 2 of the d. None when they do not span it."""
    x = list(zip(*[[int(v) for v in c] for c in case['continuous']]))
    p, n = len(x[0]), len(x)
    start = case.get('start') or [-1.0] * n
    gaps = set()
    for i in range(n):
        if not case['event'][i]:
            continue
        for j in range(n):
            if not start[j] < case['time'][i] <= case['time'][j]:
                continue
            if case['ties'] == 'exact' and case['event'][j] and case['time'][j] == case['time'][i]:
                continue
            gaps.add(tuple(a - b for a, b in zip(x[i], x[j])))
    gaps.discard((0,) * p)
    gaps = sorted(gaps)
    if p == 2:
        spans = any(a[0] * b[1] != a[1] * b[0] for a, b in itertools.combinations(gaps, 2))
        edges = [(-a[1], a[0]) for a in gaps]
    else:
        cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
        edges = [e for e in (cross(a, b) for a, b in itertools.combinations(gaps, 2)) if any(e)]
        spans = any(sum(u * v for u, v in zip(e, g)) for e in edges[:200] for g in gaps)
    if not spans:
        return None
    return any(all(sign * sum(u * v for u, v in zip(e, g)) >= 0 for g in gaps) for e in edges for sign in (1, -1))


def small_cases():
    """600 small data sets of whole numbers, with whether each has a maximum."""
    rng = random.Random(77)
    out = []
    while len(out) < 600:
        n, p = rng.randrange(5, 15), rng.choice([2, 2, 3])
        most = rng.choice([1, 2, 4])
        case = dict(time=[float(rng.randrange(1, rng.choice([5, 12, 40]))) for _ in range(n)], event=[int(rng.random() < 0.7) for _ in range(n)],
                    continuous=[[float(rng.randrange(0, most + 1)) for _ in range(n)] for _ in range(p)], terms=[[j] for j in range(p)],
                    ties=rng.choice(['efron', 'breslow', 'exact']))
        if rng.random() < 0.3:
            case['start'] = [float(rng.randrange(0, int(t))) for t in case['time']]
        if not any(case['event']):
            continue
        answer = runs_off(case)
        if answer is not None:
            out.append([case, answer])
    return out


def main():
    out = []
    for case in CASES:
        out.append({'name': case['name'], 'input': {k: v for k, v in case.items() if k not in ('name', 'aliased', 'transforms')},
                    'expected': analyze(case)})
        out[-1]['input'].pop('columnTerms', None)
        if case.get('strata'):
            codes = case['strata']
            out[-1]['input']['strata'] = cat([str(k + 1) for k in range(max(codes) + 1)], codes)
        print(case['name'], [round(v, 4) if abs(v) < 1e6 else v for v in out[-1]['expected']['coefficients']], file=sys.stderr)
    by = {c['name']: c['expected'] for c in out}

    def near(a, b, tol, what):
        check(abs(a - b) <= tol, f'{what}: {a} against {b}')

    # Therneau's hand-worked results.
    one = by["Therneau's test data 1, breslow"]
    near(one['coefficients'][0], math.log((3 + math.sqrt(33)) / 2), 1e-14, 'Breslow b')
    near(one['coefficients'][0], 1.475285, 5e-7, 'Breslow b as printed')
    near(one['score'], (8 / 8) ** 2 / (1 / 4 + 6 / 16), 1e-14, 'Breslow score')
    two = by["Therneau's test data 1, efron"]
    near(two['coefficients'][0], 1.676857, 5e-7, 'Efron b')
    near(two['nullLogLikelihood'], -4.276666, 5e-7, 'Efron ln L(0)')
    r = 2 * math.sqrt(23 / 3) * math.cos(math.acos(45 / 23 * math.sqrt(3 / 23)) / 3)
    near(two['coefficients'][0], math.log(r), 1e-14, 'Efron b in closed form')
    near(two['logLikelihood'], 2 * math.log(r) - math.log(3 * r + 3) - math.log(r + 3) - math.log(r / 2 + 2.5), 1e-14, 'Efron ln L')
    near(1 / two['se'][0] ** 2, 0.612632, 5e-7, 'Efron information')
    near(two['score'], (52 / 48) ** 2 / (83 / 144), 1e-14, 'Efron score')
    three = by["Therneau's test data 2, (start, stop] rows, breslow"]
    near(three['coefficients'][0], -0.084526, 6e-7, 'data 2 b')
    near(three['score'], (2 / 15) ** 2 / (2821 / 1800), 1e-14, 'data 2 score')

    x = [[mpf(v)] for v in VALID1['continuous'][0]]
    for ties, residuals in (('breslow', [5 / 6, -1 / 6, 1 / 3, 1 / 3, -2 / 3, -2 / 3]), ('efron', [5 / 6, -1 / 6, 5 / 12, 5 / 12, -3 / 4, -3 / 4])):
        at0 = traces(Data(VALID1['time'], VALID1['event'], x, ties=ties), [mpf(0)])
        for a, b in zip(at0[0], residuals):
            near(float(a), b, 1e-15, f'{ties} martingale residuals at 0')
        if ties == 'breslow':
            for a, b in zip(at0[1], [5 / 12, -1 / 12, 7 / 24, -1 / 24, 5 / 24, 5 / 24]):
                near(float(a[0]), b, 1e-15, 'Breslow score residuals at 0')
    # The variance of the cumulative hazard at x = 0 and b = 1.4752849, as he prints it.
    data = Data(VALID1['time'], VALID1['event'], x, ties='breslow')
    b, _, info = data.fit()
    h, h2, q = mpf(0), mpf(0), mpf(0)
    for (_, _, _, _, add, add2, mean), printed in zip(traces(data, b)[2], (0.007871, 0.111111, 1.111111)):
        h, h2, q = h + add, h2 + add2, q + mean[0]
        near(float(h2 + q * q / info[0][0]), printed, 5.1e-7, "Therneau's variance of the hazard")

    # statsmodels, a separate implementation in doubles.
    import warnings

    warnings.filterwarnings('ignore')
    from statsmodels.duration.hazard_regression import PHReg

    compared = 0
    for case, entry in zip(CASES, out):
        ties = case.get('ties', 'efron')
        if ties == 'exact' or 'aliased' in case or any(abs(v) > 1e6 or (v and abs(v) < 1e-6) for c in case['continuous'] for v in c):
            continue
        # statsmodels counts a row at risk at its own start time too, where (start, stop] leaves it out.
        if case.get('start') and set(case['start']) & {t for t, e in zip(case['time'], case['event']) if e}:
            continue
        x = np.array([[float(v) for v in row] for row in design(case)])
        model = PHReg(np.array(case['time']), x, status=np.array(case['event']), entry=np.array(case['start']) if case.get('start') else None,
                      strata=np.array(case['strata']) if case.get('strata') else None, ties=ties)
        res = model.fit(gtol=1e-12)
        e = entry['expected']
        for a, b in zip(res.params, e['coefficients']):
            near(a, b, 1e-6 * (1 + abs(b)), f"{case['name']}: statsmodels' b")
        near(res.llf, e['logLikelihood'], 1e-7 * (1 + abs(res.llf)), f"{case['name']}: statsmodels' ln L")
        if not case.get('clusters'):
            for a, b in zip(res.bse, e['se']):
                near(a, b, 1e-5 * b, f"{case['name']}: statsmodels' se")
        compared += 1
    check(compared >= 12, 'statsmodels compared')
    small = small_cases()
    check(150 < sum(answer for _, answer in small) < 450, 'both kinds of small data set')
    json.dump({'cases': out, 'small': small}, sys.stdout, ensure_ascii=False, separators=(',', ':'))
    print()


main()
