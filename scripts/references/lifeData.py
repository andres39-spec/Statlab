"""Reference values for life data (P11), worked out by mpmath at 60 digits.

Twelve families of life distributions, each a standard distribution of z = (y - mu)/sigma: the
smallest extreme value (y = t), Weibull and exponential (y = ln t), the largest extreme value,
the normal, lognormal, logistic and loglogistic, and with a threshold lambda (y = ln(t - lambda))
the three-parameter Weibull, lognormal and loglogistic and the two-parameter exponential. A unit
of weight w gives its likelihood

    exact at t                  w ln f(t)
    still running at t          w ln S(t)
    failed by t                 w ln F(t)
    failed in (a, b]            w ln(F(b) - F(a)),

mu = b0 + sum b_j x_j with covariates, and the scale is common, given, or one for each group
(Meeker and Escobar, Statistical Methods for Reliability Data, Wiley, 1998, chapters 7, 8 and 17;
Lawless, Statistical Models and Methods for Lifetime Data, 2nd ed., Wiley, 2003, chapters 5 and 6).

Everything here is worked out apart from the engine: the likelihood from f, F and S as their
definitions give them, with exact first and second derivatives carried through every operation
(second-order forward differentiation) at 60 digits; the maximum from SciPy's Nelder-Mead simplex
in doubles and then Newton's method at 60 digits until the step is below 1e-40; the covariance as
the inverse of the observed information in (b, ln sigma, lambda); and every percentile, chance,
hazard, mean and spread with its standard error by the delta method on the same derivatives.
Intervals: ln for what must be above 0 (a shape, a scale, a percentile of log times, a hazard, a
mean of log times, a standard deviation), z = (y - mu)/sigma for a chance, the value itself for a
location, a threshold and a percentile or mean of the families on the whole line; a time with an
estimated threshold on ln t.

A family with a threshold has no global maximum with exact times (its likelihood grows without end
as the threshold nears the first failure with a small shape); the estimate is the highest interior
maximum, found here by a scan of the profile likelihood on 200 thresholds. Where there is none
because the profile rises all the way to the first failure, the threshold solves
t(1) = lambda + E[T(1) - lambda], T(1) the first failure of the units on test, at its own fit, and
is held (for the exponential without censoring, (n t(1) - mean)/(n - 1)).

Checked against:
- Lawless's Weibull fit of Lieblein and Zelen's 23 ball bearings (section 5.2: shape 2.10, scale
  81.9), whose log-likelihood is -113.691.
- The e-Handbook's Weibull fit of section 8.4.1.3 (10 failures and 10 units running at 500 hours:
  shape 1.7208, scale 606.5280, log-likelihood -75.135, mean 540.737, standard deviation 323.806;
  the lognormal's AIC 154.39 against 154.27). The scale's maximum is 606.52756, so the page's
  last printed digit is its software's stopping rule.
- The e-Handbook's lognormal fits of three temperature cells and its Arrhenius model fitted to all
  (section 8.4.2.2: 8.891, 0.192, -53.4; 6.470, -0.336, -265.2; 5.33, -0.21, -156.5; and -19.906,
  0.863, -0.259, -476.7 with their standard errors).
- The exponential's closed forms: the scale is the total time on test over the failures.

The gamma distribution on complete data (with a threshold or without, by the same rules) is worked
out in (ln k, ln m, lambda), m = k theta its mean past the threshold, and its percentiles by
inverting mpmath's incomplete gamma function.

The output is src/analyses/references/life-data.json. Run from the repository root (about a
minute and a half):

    python3 scripts/references/lifeData.py > src/analyses/references/life-data.json
"""
import json, math, random, sys

import mpmath as mp
import numpy as np
from scipy.integrate import quad
from scipy.optimize import minimize
from scipy.special import gammaincc, gammaincinv, log_ndtr

mp.mp.dps = 60


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


# ---- Second-order forward differentiation. ----

class Jet:
    __slots__ = ('v', 'g', 'h')

    def __init__(self, v, g, h):
        self.v, self.g, self.h = v, g, h

    @staticmethod
    def const(v, p):
        return Jet(mp.mpf(v), [mp.mpf(0)] * p, [[mp.mpf(0)] * p for _ in range(p)])

    @staticmethod
    def var(v, i, p):
        j = Jet.const(v, p)
        j.g[i] = mp.mpf(1)
        return j

    def _wrap(self, o):
        return o if isinstance(o, Jet) else Jet.const(o, len(self.g))

    def __add__(self, o):
        o = self._wrap(o)
        p = range(len(self.g))
        return Jet(self.v + o.v, [self.g[i] + o.g[i] for i in p], [[self.h[i][j] + o.h[i][j] for j in p] for i in p])

    __radd__ = __add__

    def __neg__(self):
        p = range(len(self.g))
        return Jet(-self.v, [-x for x in self.g], [[-self.h[i][j] for j in p] for i in p])

    def __sub__(self, o):
        return self + (-self._wrap(o))

    def __rsub__(self, o):
        return self._wrap(o) - self

    def __mul__(self, o):
        o = self._wrap(o)
        p = range(len(self.g))
        return Jet(self.v * o.v, [self.g[i] * o.v + self.v * o.g[i] for i in p],
                   [[self.h[i][j] * o.v + self.g[i] * o.g[j] + self.g[j] * o.g[i] + self.v * o.h[i][j] for j in p] for i in p])

    __rmul__ = __mul__

    def through(self, f, f1, f2):
        """A function of it, from its value and first two derivatives there."""
        p = range(len(self.g))
        return Jet(f, [f1 * self.g[i] for i in p], [[f1 * self.h[i][j] + f2 * self.g[i] * self.g[j] for j in p] for i in p])

    def exp(self):
        e = mp.exp(self.v)
        return self.through(e, e, e)

    def ln(self):
        return self.through(mp.log(self.v), 1 / self.v, -1 / self.v ** 2)

    def sqrt(self):
        s = mp.sqrt(self.v)
        return self.through(s, 1 / (2 * s), -1 / (4 * s * self.v))

    def inverse(self):
        return self.through(1 / self.v, -1 / self.v ** 2, 2 / self.v ** 3)

    def gamma(self):
        g, a = mp.gamma(self.v), mp.digamma(self.v)
        return self.through(g, g * a, g * (a * a + mp.polygamma(1, self.v)))

    def sin(self):
        return self.through(mp.sin(self.v), mp.cos(self.v), -mp.sin(self.v))


# ---- The standard distributions: ln f, S and F with their derivatives. ----

def density(base, z):
    """(f, f') at z."""
    if base == 'smallest':
        f = mp.exp(z - mp.exp(z))
        return f, f * (1 - mp.exp(z))
    if base == 'largest':
        f = mp.exp(-z - mp.exp(-z))
        return f, f * (mp.exp(-z) - 1)
    if base == 'normal':
        f = mp.npdf(z)
        return f, -z * f
    f = mp.exp(-abs(z)) / (1 + mp.exp(-abs(z))) ** 2
    return f, -f * mp.tanh(z / 2)


def survival(base, z):
    if base == 'smallest':
        return mp.exp(-mp.exp(z))
    if base == 'largest':
        return -mp.expm1(-mp.exp(-z))
    if base == 'normal':
        return mp.erfc(z / mp.sqrt(2)) / 2
    return 1 / (1 + mp.exp(z))


MIRROR = {'smallest': 'largest', 'largest': 'smallest', 'normal': 'normal', 'logistic': 'logistic'}


def distribution(base, z):
    return survival(MIRROR[base], -z)


def ln_density(base, z):
    if base == 'smallest':
        return z - mp.exp(z)
    if base == 'largest':
        return -z - mp.exp(-z)
    if base == 'normal':
        return -z * z / 2 - mp.log(2 * mp.pi) / 2
    return -abs(z) - 2 * mp.log1p(mp.exp(-abs(z)))


def quantile(base, p):
    p = mp.mpf(p)
    if base == 'smallest':
        return mp.log(-mp.log1p(-p))
    if base == 'largest':
        return -mp.log(-mp.log(p))
    if base == 'normal':
        return mp.sqrt(2) * mp.erfinv(2 * p - 1)
    return mp.log(p / (1 - p))


def jet_ln_density(base, z):
    f, f1 = density(base, z.v)
    d1 = f1 / f
    if base == 'smallest':
        d2 = -mp.exp(z.v)
    elif base == 'largest':
        d2 = -mp.exp(-z.v)
    elif base == 'normal':
        d2 = mp.mpf(-1)
    else:
        d2 = -2 * f
    return z.through(ln_density(base, z.v), d1, d2)


def jet_survival(base, z):
    f, f1 = density(base, z.v)
    return z.through(survival(base, z.v), -f, -f1)


def jet_distribution(base, z):
    f, f1 = density(base, z.v)
    return z.through(distribution(base, z.v), f, f1)


FAMILIES = {
    # id: (base, logs, threshold, fixed scale)
    'weibull': ('smallest', True, False, False),
    'exponential': ('smallest', True, False, True),
    'lognormal': ('normal', True, False, False),
    'loglogistic': ('logistic', True, False, False),
    'smallest-extreme': ('smallest', False, False, False),
    'largest-extreme': ('largest', False, False, False),
    'normal': ('normal', False, False, False),
    'logistic': ('logistic', False, False, False),
    'weibull3': ('smallest', True, True, False),
    'exponential2': ('smallest', True, True, True),
    'lognormal3': ('normal', True, True, False),
    'loglogistic3': ('logistic', True, True, False),
}


class Model:
    """theta = (b0, b1, ..., ln sigma for each group unless fixed, lambda if free)."""

    def __init__(self, family, data, covariates=(), groups=None, sigma=None, threshold=None):
        self.family = family
        self.base, self.logs, self.has_threshold, fixed = FAMILIES[family]
        self.data = data
        self.covariates = [[mp.mpf(v) for v in c] for c in covariates]
        self.groups = groups or [0] * len(data)
        self.sigma = mp.mpf(1) if fixed else None if sigma is None else mp.mpf(sigma)
        self.scales = 0 if self.sigma is not None else max(self.groups) + 1
        self.given = threshold if self.has_threshold else mp.mpf(0)
        self.k = len(self.covariates) + 1
        self.p = self.k + self.scales + (1 if self.given is None else 0)

    def unpack(self, theta, group=0, x=None):
        """(mu, ln sigma, lambda) as jets for a row of covariates."""
        jets = [Jet.var(v, i, self.p) for i, v in enumerate(theta)]
        mu = jets[0]
        for j, v in enumerate(x or []):
            mu = mu + jets[j + 1] * mp.mpf(v)
        eta = Jet.const(mp.log(self.sigma), self.p) if self.scales == 0 else jets[self.k + group]
        lam = jets[-1] if self.given is None else Jet.const(self.given, self.p)
        return mu, eta, lam

    def z(self, t, mu, eta, lam):
        y = (mp.mpf(t) - lam).ln() if self.logs else Jet.const(t, self.p)
        return (y - mu) * (-eta).exp(), y

    def ln_likelihood(self, theta):
        total = Jet.const(0, self.p)
        for i, (kind, a, b, w) in enumerate(self.data):
            x = [c[i] for c in self.covariates]
            mu, eta, lam = self.unpack(theta, self.groups[i], x)
            if self.logs and kind == 'right' and a <= lam.v:
                continue
            if self.logs and kind == 'interval' and a <= lam.v:
                kind, a = 'left', b
            z, y = self.z(a, mu, eta, lam)
            if kind == 'exact':
                v = jet_ln_density(self.base, z) - eta
                if self.logs:
                    v = v - y
            elif kind == 'right':
                v = jet_survival(self.base, z).ln()
            elif kind == 'left':
                v = jet_distribution(self.base, z).ln()
            else:
                zb, _ = self.z(b, mu, eta, lam)
                side = z.v + zb.v > 0
                v = (jet_survival(self.base, z) - jet_survival(self.base, zb)).ln() if side else \
                    (jet_distribution(self.base, zb) - jet_distribution(self.base, z)).ln()
            total = total + v * mp.mpf(w)
        return total

    # The same in doubles, for the start.
    def rough(self, theta):
        base = self.base
        lam = theta[-1] if self.given is None else float(self.given)

        def lnf(z):
            return {'smallest': lambda: z - math.exp(min(z, 700)), 'largest': lambda: -z - math.exp(min(-z, 700)),
                    'normal': lambda: -z * z / 2 - 0.5 * math.log(2 * math.pi),
                    'logistic': lambda: -abs(z) - 2 * math.log1p(math.exp(-abs(z)))}[base]()

        def lns(z, base=base):
            if base == 'smallest':
                return -math.exp(min(z, 700))
            if base == 'largest':
                e = math.exp(min(-z, 700))
                return math.log(-math.expm1(-e)) if e > 1e-300 else -z
            if base == 'normal':
                return float(log_ndtr(-z))
            return -np.logaddexp(0, z)

        total = 0.0
        for i, (kind, a, b, w) in enumerate(self.data):
            mu = theta[0] + sum(theta[j + 1] * float(c[i]) for j, c in enumerate(self.covariates))
            sigma = float(self.sigma) if self.scales == 0 else math.exp(min(theta[self.k + self.groups[i]], 300))
            a, b = float(a), None if b is None else float(b)
            if self.logs and kind == 'right' and a <= lam:
                continue
            if self.logs and kind == 'interval' and a <= lam:
                kind, a = 'left', b
            if self.logs and a <= lam or sigma == 0:
                return 1e300
            y = math.log(a - lam) if self.logs else a
            z = (y - mu) / sigma
            if kind == 'exact':
                v = lnf(z) - math.log(sigma) - (y if self.logs else 0)
            elif kind == 'right':
                v = lns(z)
            elif kind == 'left':
                v = lns(-z, MIRROR[base])
            else:
                zb = ((math.log(b - lam) if self.logs else b) - mu) / sigma
                la, lb = lns(z), lns(zb)
                v = la + math.log(-math.expm1(min(lb - la, -1e-300))) if la > lb else -1e6
            total += w * v
        return -total if math.isfinite(total) else 1e300

    def start(self):
        ys = []
        lam = 0.0 if self.given is None else float(self.given)
        for kind, a, b, w in self.data:
            for t in (a, b):
                if t is not None and (not self.logs or t > lam):
                    ys.append(math.log(float(t) - lam) if self.logs else float(t))
        middle, spread = float(np.median(ys)), float(np.std(ys)) or 1.0
        return middle, math.log(spread)

    def maximum(self):
        """The highest maximum from three starts: theta, ln L, the covariance."""
        middle, spread = self.start()
        starts = [[middle] + [0.0] * (self.k - 1) + [spread + d] * self.scales for d in (-0.7, 0.0, 0.7)]
        best = None
        for s in starts:
            s = np.array(s, dtype=float)
            if self.p == 1:
                s = np.array([s[0]])
            size = max(1e-3, math.exp(spread)) if not self.logs else 0.3
            simplex = np.vstack([s] + [s + np.eye(len(s))[i] * (size if i < self.k else 0.3) for i in range(len(s))])
            for _ in range(3):
                fit = minimize(self.rough, simplex[0], method='Nelder-Mead',
                               options={'initial_simplex': simplex, 'xatol': 1e-10, 'fatol': 1e-12, 'maxiter': 6000, 'maxfev': 9000})
                simplex = np.vstack([fit.x] + [fit.x + np.eye(len(s))[i] * 1e-2 * (size if i < self.k else 1) for i in range(len(s))])
            found = self.newton([mp.mpf(float(v)) for v in fit.x])
            if found and (best is None or found[1] > best[1]):
                best = found
        return best

    def newton(self, theta):
        j = self.ln_likelihood(theta)
        for _ in range(200):
            # Each parameter in units of 1/sqrt of its own information.
            d = [1 / mp.sqrt(abs(j.h[a][a])) if j.h[a][a] else mp.mpf(1) for a in range(self.p)]
            h = mp.matrix(self.p, self.p)
            for a in range(self.p):
                for b in range(self.p):
                    h[a, b] = -j.h[a][b] * d[a] * d[b]
            g = mp.matrix([x * y for x, y in zip(j.g, d)])
            try:
                mp.cholesky(h)
                step = mp.lu_solve(h, g)
                definite = True
            except (ValueError, ZeroDivisionError):
                definite = False
                step = g
            size = max(abs(s) for s in step)
            step = [s * x for s, x in zip(step, d)]
            if size < mp.mpf(10) ** -44:
                inverse = h ** -1
                return (theta, j.v, [[inverse[a, b] * d[a] * d[b] for b in range(self.p)] for a in range(self.p)]) if definite else None
            t = mp.mpf(1)
            while True:
                new = [a + t * s for a, s in zip(theta, step)]
                try:
                    nj = self.ln_likelihood(new)
                    if mp.im(nj.v) == 0 and (nj.v >= j.v or size < mp.mpf(10) ** -20):
                        break
                except (ValueError, ZeroDivisionError):
                    pass
                t /= 2
                if t < mp.mpf(10) ** -30:
                    return None
            theta, j = new, nj
        return None


# ---- What a fit says. ----

def deviation(jet, cov):
    p = range(len(jet.g))
    return mp.sqrt(max(mp.mpf(0), mp.fsum(jet.g[a] * cov[a][b] * jet.g[b] for a in p for b in p)))


def out(v):
    v = mp.mpf(v)
    return None if mp.isnan(v) else float(v)


def plain(jet, cov, z):
    se = deviation(jet, cov)
    return [out(jet.v), out(se), out(jet.v - z * se), out(jet.v + z * se)]


def logged(jet, cov, z):
    """A positive value with its interval on ln."""
    se = deviation(jet, cov)
    return [out(jet.v), out(se), out(jet.v * mp.exp(-z * se / jet.v)), out(jet.v * mp.exp(z * se / jet.v))]


def estimates(model, theta, cov, level, percents, times, x=None, group=0):
    z = quantile('normal', (1 + mp.mpf(repr(level))) / 2)
    mu, eta, lam = model.unpack(theta, group, x)
    sigma = eta.exp()
    base, p = model.base, model.p

    def time(v):
        """lambda + e^v (or v) with its interval."""
        if not model.logs:
            return plain(v, cov, z)
        if model.given is None:
            t = lam + v.exp()
            return logged(t, cov, z) if t.v > 0 else plain(t, cov, z)
        e = v.exp()
        a = logged(e, cov, z)
        se = deviation(e, cov)
        return [out(lam.v + e.v), out(se), out(lam.v + e.v * mp.exp(-z * se / e.v)), out(lam.v + e.v * mp.exp(z * se / e.v))]

    result = {'parameters': {}}
    if base == 'smallest' and model.logs:
        if model.family.startswith('weibull'):
            result['parameters']['shape'] = logged((-eta).exp(), cov, z)
        result['parameters']['scale'] = logged(mu.exp(), cov, z)
    else:
        result['parameters']['location'] = plain(mu, cov, z)
        result['parameters']['scale'] = logged(sigma, cov, z)
    if model.has_threshold:
        result['parameters']['threshold'] = plain(lam, cov, z)
    result['percentiles'] = [[q] + time(mu + sigma * quantile(base, mp.mpf(repr(q)))) for q in percents]
    result['survival'], result['hazard'] = [], []
    for t in times:
        if model.logs and mp.mpf(t) <= lam.v:
            result['survival'].append([t, 1.0, 0.0, 1.0, 1.0])
            result['hazard'].append([t, 0.0, 0.0, 0.0, 0.0])
            continue
        at, y = model.z(t, mu, eta, lam)
        se = deviation(at, cov)
        s = jet_survival(base, at)
        result['survival'].append([t, out(s.v), out(deviation(s, cov)), out(survival(base, at.v + z * se)), out(survival(base, at.v - z * se))])
        h = (jet_ln_density(base, at) - eta - (y if model.logs else 0) - s.ln()).exp()
        result['hazard'].append([t] + logged(h, cov, z))
    # The mean, the standard deviation and the interquartile range.
    s = sigma.v
    if model.logs:
        def moment(m):
            """ln E[exp(m sigma Z)], or None."""
            k = sigma * m
            if base == 'smallest':
                return (k + 1).gamma().ln()
            if base == 'normal':
                return k * k * mp.mpf('0.5')
            if k.v >= 1:
                return None
            a = k * mp.pi
            return a.ln() - a.sin().ln()
        m1, m2 = moment(1), moment(2)
        result['mean'] = None if m1 is None else time(mu + m1)
        result['sd'] = None if m2 is None else logged(((m2 + 2 * mu).exp() - (m1 + mu).exp() * (m1 + mu).exp()).sqrt(), cov, z)
        q = lambda c: (mu + sigma * quantile(base, c)).exp()
        result['iqr'] = logged(q('0.75') - q('0.25'), cov, z)
    else:
        mean, var = {'smallest': (-mp.euler, mp.pi ** 2 / 6), 'largest': (mp.euler, mp.pi ** 2 / 6),
                     'normal': (mp.mpf(0), mp.mpf(1)), 'logistic': (mp.mpf(0), mp.pi ** 2 / 3)}[base]
        result['mean'] = plain(mu + sigma * mean, cov, z)
        result['sd'] = logged(sigma * mp.sqrt(var), cov, z)
        result['iqr'] = logged(sigma * (quantile(base, '0.75') - quantile(base, '0.25')), cov, z)
    return result


PERCENTS = [0.001, 0.01, 0.1, 0.5, 0.632, 0.9, 0.99]


def case(name, family, data, level=0.95, times=(), percents=PERCENTS, covariates=(), groups=None, sigma=None, threshold=None, rows=(None,),
         unit=None):
    """One fit of the output; `unit` starts it from the fit of the times over it (location families)."""
    model = Model(family, data, covariates, groups, sigma, threshold)
    if unit is None:
        found = model.maximum()
    else:
        middle, eta = Model(family, [(k, a / unit, b and b / unit, w) for k, a, b, w in data]).maximum()[0]
        found = model.newton([middle * unit, eta + mp.log(unit)])
    check(found is not None, f'{name}: no maximum')
    theta, value, cov = found
    entry = {'name': name, 'family': family, 'data': [[k, a, b, w] for k, a, b, w in data], 'level': level,
             'kind': 'given' if model.has_threshold else 'none', 'logLikelihood': out(value)}
    if covariates:
        entry['covariates'] = [list(c) for c in covariates]
    if groups:
        entry['groups'] = groups
    if sigma is not None:
        entry['sigma'] = sigma
    if threshold is not None:
        entry['threshold'] = threshold
    entry['theta'] = [out(v) for v in theta]
    entry['covariance'] = [[out(v) for v in row] for row in cov]
    entry['at'] = []
    for row in rows:
        for g in range(max(1, model.scales)):
            entry['at'].append({'x': row or [], 'group': g, **estimates(model, theta, cov, level, percents, times, row, g)})
    return entry, model, theta, value, cov


# ---- Thresholds. ----

def threshold_case(name, family, data, level=0.95, times=(), percents=PERCENTS):
    """The highest interior maximum of the profile likelihood in lambda, or the first-failure rule."""
    firsts = [a if k in ('exact', 'left') else b for k, a, b, _ in data if k != 'right']
    first = min(firsts)
    all_times = [t for _, a, b, _ in data for t in (a, b) if t is not None]
    span = max(all_times) - min(all_times)
    free = Model(family, data)
    profile = []
    start = None
    for i in range(200):
        s = span * 1e4 * math.exp(-i * math.log(1e13) / 199)
        lam = first - s
        if lam == first:
            break
        held = Model(family, data, threshold=lam)
        begin = np.array(held.start()[:held.p], dtype=float) if start is None else start
        best = None
        for b in ([begin, np.array(held.start()[:held.p], dtype=float)]):
            fit = minimize(held.rough, b, method='Nelder-Mead', options={'xatol': 1e-9, 'fatol': 1e-11, 'maxiter': 4000})
            if best is None or fit.fun < best.fun:
                best = fit
        start = best.x
        profile.append((lam, -best.fun, best.x))
    found = None
    for (_, a, _), (lam, v, x), (_, c, _) in zip(profile, profile[1:], profile[2:]):
        if v > a and v > c and v > profile[0][1] + 1e-7:
            top = free.newton([mp.mpf(float(t)) for t in x] + [mp.mpf(lam)])
            if top and top[0][-1] < first and (found is None or top[1] > found[1]):
                found = top
    if found:
        theta, value, cov = found
        entry = {'name': name, 'family': family, 'data': [list(d) for d in data], 'level': level, 'kind': 'estimated', 'logLikelihood': out(value),
                 'theta': [out(v) for v in theta], 'covariance': [[out(v) for v in row] for row in cov]}
        entry['at'] = [{'x': [], 'group': 0, **estimates(free, theta, cov, level, percents, times)}]
        return entry
    if profile[0][1] > profile[1][1]:
        return {'name': name, 'family': family, 'data': [list(d) for d in data], 'level': level, 'kind': 'runs-off'}
    # The first-failure rule.
    n = sum(w for k, a, b, w in data if not (k == 'right' and a < first))
    base = FAMILIES[family][0]

    def first_mean(sigma):
        """E[exp(sigma Z(1))] for the least of n."""
        if base == 'smallest':
            return mp.gamma(1 + sigma) * mp.mpf(n) ** -sigma
        if base == 'logistic':
            return mp.inf if sigma >= n else mp.gamma(1 + sigma) * mp.gamma(n - sigma) / mp.gamma(n)
        with mp.workdps(30):
            # n f S^(n-1) e^(sigma z) falls faster than the normal density about sigma, its peak below it.
            return mp.quad(lambda z: n * density(base, z)[0] * survival(base, z) ** (n - 1) * mp.exp(sigma * z), mp.linspace(sigma - 18, sigma + 12, 13))

    def rough_mean(sigma):
        if base != 'normal':
            return float(first_mean(sigma))
        return quad(lambda z: n * math.exp(-z * z / 2 + sigma * z + (n - 1) * float(log_ndtr(-z))) / math.sqrt(2 * math.pi), sigma - 18, sigma + 12,
                    points=[-3, 0, 3], limit=200)[0]

    def held(lam, begin):
        model = Model(family, data, threshold=lam)
        fit = model.newton(begin)
        check(fit is not None, f'{name}: the held fit')
        return model, fit

    begin = None

    def gap(lam):
        nonlocal begin
        _, fit = held(lam, begin)
        begin = fit[0]
        sigma = mp.exp(fit[0][1]) if len(fit[0]) > 1 else mp.mpf(1)
        return mp.mpf(first) - lam - mp.exp(fit[0][0]) * first_mean(sigma)

    # The nearest crossing to the first failure, in doubles; then the secant method at 60 digits.
    previous = None
    for lam, _, x in reversed(profile):
        sigma = math.exp(x[1]) if len(x) > 1 else 1.0
        g = first - lam - math.exp(x[0]) * rough_mean(sigma) if sigma < n else -math.inf
        if previous is not None and previous[1] < 0 <= g:
            begin = [mp.mpf(float(t)) for t in x]
            root = mp.findroot(gap, (mp.mpf(lam), (mp.mpf(lam) + mp.mpf(previous[0])) / 2), solver='secant', tol=mp.mpf(10) ** -50, maxsteps=60, verify=False)
            check(lam <= root <= previous[0] and abs(gap(root)) < mp.mpf(10) ** -20 * span, f'{name}: the threshold')
            model, (theta, value, cov) = held(root, begin)
            entry = {'name': name, 'family': family, 'data': [list(d) for d in data], 'level': level, 'kind': 'first-failure',
                     'logLikelihood': out(value), 'lambda': out(root),
                     'theta': [out(v) for v in theta], 'covariance': [[out(v) for v in row] for row in cov]}
            entry['at'] = [{'x': [], 'group': 0, **estimates(model, theta, cov, level, percents, times)}]
            return entry
        previous = (lam, g)
    raise SystemExit(f'check failed: {name}: no threshold')


# ---- The gamma, on complete data. ----

class Gamma(Model):
    """theta = (ln k, ln m, lambda if free), the mean past lambda m = k times the scale."""

    def __init__(self, xs, threshold):
        self.xs = [mp.mpf(x) for x in xs]
        self.given = threshold
        self.p = 2 if threshold is not None else 3

    def ln_likelihood(self, theta):
        jets = [Jet.var(v, i, self.p) for i, v in enumerate(theta)]
        k, m = jets[0].exp(), jets[1].exp()
        lam = jets[2] if self.given is None else Jet.const(self.given, self.p)
        n = len(self.xs)
        total = Jet.const(0, self.p)
        for x in self.xs:
            d = x - lam
            total = total + (k - 1) * d.ln() - k * d * m.inverse()
        ln_gamma = k.through(mp.loggamma(k.v), mp.digamma(k.v), mp.polygamma(1, k.v))
        return total + n * (k * jets[0] - k * jets[1] - ln_gamma)


def gamma_case(name, xs, threshold=False, level=0.95, percents=PERCENTS):
    xs = [float(x) for x in xs]
    n, first, span = len(xs), min(xs), max(xs) - min(xs)
    entry = {'name': name, 'data': xs, 'threshold': threshold, 'level': level}

    def shape(lam):
        """The best (k, m) for a threshold, at 60 digits."""
        d = [mp.mpf(x) - lam for x in xs]
        m = mp.fsum(d) / n
        a = mp.log(m) - mp.fsum(mp.log(v) for v in d) / n
        k = mp.findroot(lambda e: mp.log(mp.exp(e)) - mp.digamma(mp.exp(e)) - a, mp.log((3 - a + mp.sqrt((a - 3) ** 2 + 24 * a)) / (12 * a)))
        return k, mp.log(m)

    def slope(lam):
        """The profile likelihood's slope in lambda."""
        k, m = shape(lam)
        return -(mp.exp(k) - 1) * mp.fsum(1 / (mp.mpf(x) - lam) for x in xs) + n * mp.exp(k - m)

    kind, lam = 'none', mp.mpf(0)
    if threshold:
        grid = [mp.mpf(first) - span * mp.mpf(10) ** (4 - mp.mpf(13) * i / 60) for i in range(61)]
        with mp.workdps(40):
            slopes = [slope(v) for v in grid]
        tops = [mp.findroot(slope, (a, b), solver='anderson', tol=mp.mpf(10) ** -80, verify=False) for (a, x), (b, y) in
                zip(zip(grid, slopes), list(zip(grid, slopes))[1:]) if x > 0 >= y]
        value = lambda v: Gamma(xs, v).ln_likelihood(list(shape(v))).v
        tops = [t for t in tops if value(t) > value(grid[0])]
        if tops:
            kind, lam = 'estimated', max(tops, key=value)
        elif slopes[0] < 0:
            return {**entry, 'kind': 'runs-off'}
        else:
            kind = 'first-failure'

            def gap(v):
                k, m = shape(v)
                k, m = mp.exp(k), mp.exp(m)
                with mp.workdps(25):
                    # e^y Q(k, e^y)^n: e^-60 of its peak is below 25 digits.
                    mean = mp.quad(lambda y: mp.exp(y) * mp.gammainc(k, mp.exp(y), regularized=True) ** n, mp.linspace(-60, mp.log(k + 60), 14))
                return mp.mpf(first) - v - m / k * mean

            def rough(v):
                k, m = (float(mp.exp(t)) for t in shape(v))
                mean = quad(lambda y: math.exp(y) * float(gammaincc(k, math.exp(y))) ** n, -45, math.log(k + 60), points=[-10, -3, -1, 0, 1], limit=300)[0]
                return first - float(v) - m / k * mean
            near = list(reversed(grid))
            gaps = [rough(v) for v in near]
            i = next(i for i in range(1, len(gaps)) if gaps[i - 1] < 0 <= gaps[i])
            begin = near[i - 1] + (near[i] - near[i - 1]) * (-gaps[i - 1] / (gaps[i] - gaps[i - 1]))
            lam = mp.findroot(gap, (begin, begin - (mp.mpf(first) - begin) / 100), solver='secant', tol=mp.mpf(10) ** -40, maxsteps=25, verify=False)
            check(near[i] <= lam <= near[i - 1] and abs(gap(lam)) < mp.mpf(10) ** -18 * span, f'{name}: the threshold of the gamma')
    k, m = shape(lam)
    model = Gamma(xs, None if kind == 'estimated' else lam)
    fit = model.newton([k, m] + ([lam] if kind == 'estimated' else []))
    check(fit is not None, f'{name}: the gamma')
    theta, value, cov = fit
    z = quantile('normal', (1 + mp.mpf(repr(level))) / 2)
    jets = [Jet.var(v, i, model.p) for i, v in enumerate(theta)]
    k, m = jets[0].exp(), jets[1].exp()
    lam = jets[2] if model.p == 3 else Jet.const(lam, 2)
    entry.update({'kind': kind, 'logLikelihood': out(value), 'covariance': [[out(v) for v in row] for row in cov],
                  'parameters': {'shape': logged(k, cov, z), 'scale': logged(m * k.inverse(), cov, z), 'threshold': plain(lam, cov, z)},
                  'percentiles': []})
    if model.p == 3:
        # lambda/m, the engine's own unit.
        s = [1, 1, 1 / m.v]
        entry['covariance'] = [[out(cov[a][b] * s[a] * s[b]) for b in range(3)] for a in range(3)]
    for q in percents:
        p = mp.mpf(repr(q))

        def standard(c):
            rough = mp.mpf(float(gammaincinv(float(c), q)))
            return mp.findroot(lambda y: mp.log(mp.gammainc(c, 0, mp.exp(y), regularized=True)) - mp.log(p), mp.log(rough))
        y = standard(k.v)
        with mp.workdps(40):
            d = mp.diff(standard, k.v, h=k.v * mp.mpf(10) ** -12)
        t = k.through(mp.exp(y), mp.exp(y) * d, 0) * m * k.inverse()
        if model.p == 3:
            row = logged(lam + t, cov, z)
        else:
            row = logged(t, cov, z)
            row = [out(lam.v + mp.mpf(row[0])), row[1], out(lam.v + mp.mpf(row[2])), out(lam.v + mp.mpf(row[3]))] if kind != 'none' else row
        entry['percentiles'].append([q] + row)
    return entry


# ---- The data. ----

def exact(ts, w=1):
    return [('exact', t, None, w) for t in ts]


def right(ts, w=1):
    return [('right', t, None, w) for t in ts]


BEARINGS = [17.88, 28.92, 33.0, 41.52, 42.12, 45.6, 48.48, 51.84, 51.96, 54.12, 55.56, 67.8, 68.64, 68.64, 68.88, 84.12, 93.12, 98.64,
            105.12, 105.84, 127.92, 128.04, 173.4]
HANDBOOK = exact([54, 187, 216, 240, 244, 335, 361, 373, 375, 386]) + right([500], 10)
FANS = exact([455, 760, 935, 1080, 1195, 1310, 1440, 1570, 1785]) + right([2000], 3)
CELLS = [
    (85, [401, 428, 695, 725, 738], 95),
    (105, [171, 187, 189, 266, 275, 285, 301, 302, 305, 316, 317, 324, 349, 350, 386, 405, 480, 493, 530, 534, 536, 567, 589, 598, 599, 614,
           620, 650, 668, 685, 718, 795, 854, 917, 926], 15),
    (125, [24, 42, 92, 93, 141, 142, 143, 159, 181, 188, 194, 199, 207, 213, 243, 256, 259, 290, 294, 305, 392, 454, 502, 696], 1),
]
# Inspections of 60 units, made up: failed between two visits, by the first one, still running at the last.
VISITS = [('left', 100, None, 3), ('interval', 100, 200, 7), ('interval', 200, 300, 12), ('interval', 300, 400, 11),
          ('interval', 400, 600, 14), ('right', 600, None, 13)]
# Every kind at once, made up.
MIXED = exact([212, 268, 341.5, 377, 412, 455]) + [('left', 150, None, 2), ('interval', 150, 250, 3), ('interval', 300, 301, 1)] + \
    right([300, 480, 480, 600], 1.5)
# Go or no-go records only: failed by, still running at.
GO = [('left', 300, None, 2), ('left', 500, None, 4), ('left', 800, None, 7), ('right', 200, None, 8), ('right', 300, None, 6),
      ('right', 500, None, 4), ('right', 800, None, 1)]
LOCATION = ['smallest-extreme', 'largest-extreme', 'normal', 'logistic']
POSITIVE = ['weibull', 'exponential', 'lognormal', 'loglogistic']


def main():
    fits = []

    def add(*a, **k):
        entry, model, theta, value, cov = case(*a, **k)
        fits.append(entry)
        return theta, value, cov, entry

    # Published fits.
    theta, value, cov, _ = add('ball bearings', 'weibull', exact(BEARINGS), times=[50, 100, 200])
    check(abs(mp.exp(-theta[1]) - mp.mpf('2.10')) < 0.005 and abs(mp.exp(theta[0]) - mp.mpf('81.9')) < 0.05, 'Lawless, the ball bearings')
    check(abs(value - mp.mpf('-113.691')) < 0.0006, 'the ball bearings\' log-likelihood')
    theta, value, cov, entry = add('e-Handbook 8.4.1.3', 'weibull', HANDBOOK, times=[100, 500, 1000])
    check(abs(mp.exp(-theta[1]) - mp.mpf('1.7208')) < 6e-5 and abs(mp.exp(theta[0]) - mp.mpf('606.5280')) < 6e-4, 'e-Handbook 8.4.1.3')
    check(abs(value + mp.mpf('75.135')) < 6e-4 and abs(entry['at'][0]['mean'][0] - 540.737) < 6e-4 and
          abs(entry['at'][0]['sd'][0] - 323.806) < 6e-4, 'e-Handbook 8.4.1.3, the rest')
    theta, value, _, _ = add('e-Handbook 8.4.1.3, lognormal', 'lognormal', HANDBOOK, times=[100, 500, 1000])
    check(abs(4 - 2 * value - mp.mpf('154.39')) < 6e-3, 'e-Handbook 8.4.1.3, the lognormal')
    printed = [(8.891, 0.890, 0.192, 0.406, -53.4), (6.470, 0.108, -0.336, 0.129, -265.2), (5.33, 0.163, -0.21, 0.146, -156.5)]
    for (celsius, failures, running), (mu, se, eta, eta_se, ll) in zip(CELLS, printed):
        theta, value, cov, _ = add(f'e-Handbook 8.4.2.2, {celsius} C', 'lognormal', exact(failures) + right([1000], running), times=[1000])
        check(abs(theta[0] - mu) < 6e-3 and abs(mp.sqrt(cov[0][0]) - se) < 6e-3 and abs(theta[1] - eta) < 6e-3 and
              abs(mp.sqrt(cov[1][1]) - eta_se) < 6e-3 and abs(value - ll) < 0.06, f'e-Handbook 8.4.2.2, {celsius} C')
    data, x, groups = [], [], []
    for g, (celsius, failures, running) in enumerate(CELLS):
        cell = exact(failures) + right([1000], running)
        data += cell
        x += [round(11605 / (celsius + 273.16), 6)] * len(cell)
        groups += [g] * len(cell)
    use = round(11605 / (25 + 273.16), 6)
    theta, value, cov, _ = add('e-Handbook 8.4.2.2, Arrhenius', 'lognormal', data, covariates=[x], times=[1000, 100000], rows=[[x[0]], [use]])
    for got, want, tolerance in [(theta[0], -19.906, 2e-2), (mp.sqrt(cov[0][0]), 2.3204, 2e-3), (theta[1], 0.863, 6e-4),
                                 (mp.sqrt(cov[1][1]), 0.0761, 1e-4), (theta[2], -0.259, 6e-4), (mp.sqrt(cov[2][2]), 0.0928, 1e-4),
                                 (value, -476.7, 0.06)]:
        check(abs(got - mp.mpf(repr(want))) < tolerance, f'e-Handbook 8.4.2.2, Arrhenius: {got} for {want}')
    add('Arrhenius, a scale for each cell', 'lognormal', data, covariates=[x], groups=groups, times=[1000], rows=[[use]])
    add('Arrhenius, Weibull', 'weibull', data, covariates=[x], times=[1000], rows=[[use]], level=0.9)
    theta, value, cov, _ = add('exponential', 'exponential', HANDBOOK, times=[100, 1000])
    total = mp.mpf(sum(a * w for _, a, _, w in HANDBOOK))
    check(abs(mp.exp(theta[0]) - total / 10) < mp.mpf(10) ** -30 * total and abs(cov[0][0] - mp.mpf(1) / 10) < mp.mpf(10) ** -30, 'the exponential')

    # Every kind of censoring by every family without a threshold.
    for family in POSITIVE + LOCATION:
        add(f'fan bearings, {family}', family, FANS, times=[500, 1000, 3000])
        add(f'inspections, {family}', family, VISITS, times=[50, 250, 900], level=0.9)
        add(f'every kind, {family}', family, MIXED, times=[200, 500], level=0.99)
        add(f'go or no-go, {family}', family, GO, times=[400])
    # The fewest.
    add('two failures', 'weibull', exact([100, 200]), times=[150])
    add('two failures, normal', 'normal', exact([100, 200]), times=[150])
    add('one failure', 'weibull', exact([400]) + right([1000], 19), times=[400])
    add('one failure, lognormal', 'lognormal', exact([400]) + right([1000], 19), times=[400])
    add('one interval', 'loglogistic', [('interval', 200, 300, 1), ('right', 500, None, 9)], times=[400])
    # A given scale: Weibayes with failures.
    add('shape 2 assumed', 'weibull', FANS, sigma=0.5, times=[1000])
    add('shape 3 assumed, one failure', 'weibull', exact([400]) + right([1000], 19), sigma=0.3125, times=[1000])
    # Far from 0 and at the ends of the doubles.
    far = [round(v, 3) for v in (1.2, 1.9, 2.05, 2.6, 2.71, 3.3, 3.9, 4.4)]
    for family in LOCATION + ['weibull', 'lognormal', 'loglogistic']:
        add(f'a billion off, {family}', family, exact([1e9 + v for v in far]) + right([1e9 + 4.5], 3), times=[1e9 + 2],
            percents=[0.01, 0.5, 0.9])
    for scale in (1e150, 1e-150):
        add(f'near {scale:g}, weibull', 'weibull', exact([v * scale for v in far]) + right([4.5 * scale], 3), times=[2 * scale])
        add(f'near {scale:g}, normal', 'normal', exact([v * scale for v in far]) + right([4.5 * scale], 3), times=[2 * scale],
            unit=scale)
    add('narrow intervals', 'weibull', [('interval', v * 100, v * 100 + 1e-6, 1) for v in far], times=[200])
    add('small spread', 'lognormal', exact([1000 + v * 1e-3 for v in far]), times=[1000.002], percents=[0.01, 0.5, 0.9])
    # Covariates and a scale for each group, seeded.
    rng = random.Random(20261226)
    for family in ['weibull', 'lognormal', 'loglogistic', 'exponential', 'normal']:
        data, x1, x2, groups = [], [], [], []
        for i in range(30):
            a, b = rng.choice([85, 105, 125]), round(rng.uniform(10, 20), 2)
            mu = 9 - 0.03 * a - 0.08 * b if family != 'normal' else 900 - 3 * a - 8 * b
            u = rng.random()
            e = math.log(-math.log(1 - u)) if family in ('weibull', 'exponential') else math.log(u / (1 - u)) if family == 'loglogistic' \
                else float(mp.sqrt(2) * mp.erfinv(2 * u - 1))
            t = math.exp(mu + 0.5 * e) if family != 'normal' else mu + 60 * e
            t = round(t, 1)
            limit = 150 if family != 'normal' else 480
            if t > limit:
                data.append(('right', limit, None, 1))
            elif i % 7 == 3:
                low = math.floor(t / 20) * 20
                data.append(('interval', low, low + 20, 1) if low > 0 or family == 'normal' else ('left', 20, None, 1))
            else:
                data.append(('exact', t, None, 1))
            x1.append(a)
            x2.append(b)
            groups.append(i % 2)
        add(f'two covariates, {family}', family, data, covariates=[x1, x2], times=[50], rows=[[85, 12.5], [60, 10]])
        if family != 'exponential':
            add(f'two covariates and two scales, {family}', family, data, covariates=[x1, x2], groups=groups, times=[50], rows=[[85, 12.5]])

    # Thresholds.
    thresholds = []
    # Made up: a Weibull, a lognormal and a loglogistic past 500.
    past = [512.4, 531.9, 540.2, 552.8, 561.3, 570.6, 578.9, 590.4, 601.2, 611.7, 624.9, 633.4, 650.1, 668.8, 690.3, 705.5, 741.9, 790.2]
    for family in ['weibull3', 'lognormal3', 'loglogistic3', 'exponential2']:
        thresholds.append(threshold_case(f'past a threshold, {family}', family, exact(past), times=[500, 600, 700]))
        thresholds.append(threshold_case(f'past a threshold, censored, {family}', family, exact(past[:14]) + right([680], 4), times=[600], level=0.9))
    thresholds.append(threshold_case('intervals past a threshold, weibull3', 'weibull3',
                                     [('interval', 500, 550, 4), ('interval', 550, 600, 9), ('interval', 600, 650, 7), ('interval', 650, 700, 5),
                                      ('interval', 700, 800, 4), ('right', 800, None, 2)], times=[600]))
    bunched = [100.2, 101.1, 101.9, 104.0, 107.3, 112.8, 121.5, 139.0, 171.2, 260.7]
    for family in ['weibull3', 'lognormal3', 'loglogistic3', 'exponential2']:
        thresholds.append(threshold_case(f'crowded at the start, {family}', family, exact(bunched), times=[110]))
        thresholds.append(threshold_case(f'crowded at the start, censored, {family}', family, exact(bunched[:8]) + right([90, 150, 150]), times=[110]))
    thresholds.append(threshold_case('a long tail to the left', 'weibull3', exact([310, 420, 515, 580, 622, 655, 678, 695, 708, 719, 727, 733])))
    simple = [e for e in thresholds if e['name'] == 'crowded at the start, exponential2'][0]
    n = len(bunched)
    check(abs(simple['lambda'] - (n * min(bunched) - sum(bunched) / n) / (n - 1)) < 1e-9, 'the two-parameter exponential')

    gammas = [gamma_case('ball bearings', BEARINGS), gamma_case('past a threshold, two parameters', past), gamma_case('two values', [3.0, 5.0]),
              gamma_case('a hundred off', [100 + v for v in far], percents=[0.01, 0.1, 0.9, 0.5]), gamma_case('near 1e-150', [v * 1e-150 for v in far]),
              gamma_case('a small shape', [0.01, 0.2, 0.0005, 1.7, 3.1, 0.9]),
              gamma_case('past a threshold', past, True), gamma_case('crowded at the start', bunched, True, level=0.9),
              gamma_case('a long tail to the left', [310, 420, 515, 580, 622, 655, 678, 695, 708, 719, 727, 733], True)]

    # The standard distributions and intervals of them.
    bases = []
    for base in ['smallest', 'largest', 'normal', 'logistic']:
        for z in [-700, -300, -40, -12.5, -6, -3.1, -2.9, -1, -0.3, -1e-9, 0, 1e-9, 0.25, 0.8, 1.5, 2.9, 3.1, 5, 6.5, 12.5, 40, 300, 700]:
            if base == 'smallest' and z > 6.5 or base == 'largest' and z < -6.5:
                continue
            # Digits enough that 1 less e^-700 is not 1.
            with mp.workdps(700):
                z = mp.mpf(z)
                f, f1 = density(base, z)
                row = {'base': base, 'z': float(z), 'pdf': [out(ln_density(base, z)), out(f1 / f)]}
                for name, v, d in [('sf', survival(base, z), -f), ('cdf', distribution(base, z), f)]:
                    d2 = (-f1 if name == 'sf' else f1) / v - (d / v) ** 2
                    row[name] = [out(mp.log(v)), out(d / v), out(d2)]
            bases.append(row)
    intervals = []
    for base in ['smallest', 'largest', 'normal', 'logistic']:
        for a in [-60, -9, -3, -1, 0, 0.5, 2, 3.5]:
            for d in [1e-12, 1e-4, 0.05, 0.4, 0.9, 1.6, 3, 8]:
                if base == 'smallest' and a + d > 6 or base == 'largest' and a < -6:
                    continue
                def f(a, d):
                    lo, hi = a, a + d
                    return mp.log(survival(base, lo) - survival(base, hi) if lo + hi > 0 else distribution(base, hi) - distribution(base, lo))
                with mp.workdps(110):
                    a_, d_ = mp.mpf(a), mp.mpf(d)
                    P = mp.exp(f(a_, d_))
                    fa, fa1 = density(base, a_)
                    fb, fb1 = density(base, a_ + d_)
                    da, dd = (fb - fa) / P, fb / P
                    row = {'base': base, 'a': a, 'd': d, 'value': out(mp.log(P)), 'da': out(da), 'dd': out(dd),
                           'daa': out((fb1 - fa1) / P - da * da), 'dad': out(fb1 / P - da * dd), 'ddd': out(fb1 / P - dd * dd)}
                intervals.append(row)

    json.dump({'fits': fits, 'thresholds': thresholds, 'gammas': gammas, 'bases': bases, 'intervals': intervals}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
