"""Reference values for automated capability (P11), worked out by mpmath: each method's fit and
p-value, the capability each would give, the method the rule chooses, its full result and the chart
in time order.

The rule: the first of these whose Anderson-Darling p-value is above alpha, in this order: normal,
Weibull, lognormal, smallest and largest extreme value, gamma, logistic, loglogistic, exponential,
3-parameter Weibull, 2-parameter exponential, Box-Cox with lambda rounded to 0.5, Johnson; with none,
the data's own percentiles. A normal that fails is judged once more as values recorded in steps: its
p-value is then the share, of the data and 999 samples of the normal rounded the same way, whose A^2
is as large as the data's.

Apart from the engine:

- the fits, A^2 and p-values are distributionId.py's (each likelihood from its definition with exact
  derivatives, Newton's method at 60 digits) and Johnson's curve its `johnson`;
- the six distributions of the Nonnormal analysis, Box-Cox and the nonparametric method are
  capabilityMore.py's, at 40 digits;
- the logistic, loglogistic, 3-parameter Weibull and 2-parameter exponential take the closed forms
  of their distribution functions and quantiles here, and Johnson the normal's formulas on the
  transformed limits, or, with a limit beyond the curve's range, the values that the transformed
  mean and 3 standard deviations either side of it come from;
- the normal's indices, tails and intervals (chi-square for Cp and Pp, Bissell's for Cpk and Ppk) and
  the charts' limits are written out here from their definitions, with d2 and d3 from
  controlCharts.py's quadrature.

These are independent recomputation: no published worked example of such an analysis with its data
was at hand. The single methods are held to their own published examples elsewhere.

The output is src/analyses/references/capability-automated.json. Run from the repository root
(about five minutes):

    python3 scripts/references/capabilityAutomated.py > src/analyses/references/capability-automated.json
"""
import json, math, os, sys
from decimal import Decimal
from fractions import Fraction
from statistics import NormalDist

import mpmath as mp
import numpy as np
from scipy import stats

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import capabilityMore as c  # noqa: E402  the P8 capability indices, whose run waits behind its main guard
import distributionId as d  # noqa: E402
from lifeData import check, out  # noqa: E402

ORDER = ['normal', 'weibull', 'lognormal', 'smallest-extreme', 'largest-extreme', 'gamma', 'logistic', 'loglogistic', 'exponential',
         'weibull3', 'exponential2', 'box-cox', 'johnson']
NONNORMAL = ['weibull', 'lognormal', 'smallest-extreme', 'largest-extreme', 'gamma', 'exponential']


def deep(value):
    if isinstance(value, dict):
        return {k: deep(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [deep(v) for v in value]
    # The Z of a share of exactly 0 (a limit below the curve's threshold) is infinite: none is given.
    if isinstance(value, (float, mp.mpf)) and not mp.isfinite(value):
        return None
    return out(value) if isinstance(value, mp.mpf) else value


def ninv(p):
    return mp.sqrt(2) * mp.erfinv(2 * p - 1)


def closed(family, parameters):
    """The distribution function, its complement and the quantile from (p, 1 - p)."""
    a = [mp.mpf(v) for v in parameters]
    if family in ('logistic', 'loglogistic'):
        def z(x):
            return ((mp.log(x) if family == 'loglogistic' else x) - a[0]) / a[1]

        def quantile(p, q):
            y = a[0] + a[1] * mp.log(p / q)
            return mp.exp(y) if family == 'loglogistic' else y
        inside = (lambda x: x > 0) if family == 'loglogistic' else (lambda x: True)
        return (lambda x: 1 / (1 + mp.exp(-z(x))) if inside(x) else mp.mpf(0)), (lambda x: 1 / (1 + mp.exp(z(x))) if inside(x) else mp.mpf(1)), quantile
    shape, scale, lam = a if family == 'weibull3' else [mp.mpf(1)] + a

    def hazard(x):
        return ((x - lam) / scale) ** shape if x > lam else mp.mpf(0)
    return (lambda x: -mp.expm1(-hazard(x))), (lambda x: mp.exp(-hazard(x))), (lambda p, q: lam + scale * (-mp.log(q)) ** (1 / shape))


def observed(xs, lsl, usl):
    return {'observedBelow': sum(1 for x in xs if lsl is not None and x < lsl), 'observedAbove': sum(1 for x in xs if usl is not None and x > usl)}


def from_closed(xs, family, fit, lsl, usl):
    cdf, sf, quantile = closed(family, fit['parameters'])
    lo, med, hi = quantile(c.TAIL, 1 - c.TAIL), quantile(mp.mpf(1) / 2, mp.mpf(1) / 2), quantile(1 - c.TAIL, c.TAIL)
    result = {'n': len(xs), 'mean': c.mean(xs), 'sd': c.sd(xs), 'percentiles': [lo, med, hi], **c.indices(lo, med, hi, lsl, usl), 'ad': fit['ad']}
    below, above = None if lsl is None else cdf(lsl), None if usl is None else sf(usl)
    ends = {'zl': below and -ninv(below) / 3, 'zu': above and -ninv(above) / 3}
    ks = [v for v in ends.values() if v is not None]
    total = (below or 0) + (above or 0)
    return {**result, 'below': below, 'above': above, **ends, 'zk': min(ks) if ks else None, 'zbench': -ninv(total) if total else None, **observed(xs, lsl, usl)}


def from_johnson(xs, best, lsl, usl):
    m, s = best['mean'], best['sd']
    low, high = (None, None) if best['family'] == 'SU' else (best['epsilon'], None if best['family'] == 'SL' else best['epsilon'] + best['lam'])
    tl, tu = [None if limit is None else d.through(best, limit) for limit in (lsl, usl)]
    covered = (lsl is None or tl is not None) and (usl is None or tu is not None)
    if covered:
        ppl, ppu = None if tl is None else (m - tl) / (3 * s), None if tu is None else (tu - m) / (3 * s)
        ks = [v for v in (ppl, ppu) if v is not None]
        indices = {'pp': (tu - tl) / (6 * s) if len(ks) == 2 else None, 'ppl': ppl, 'ppu': ppu, 'ppk': min(ks)}
    else:
        indices = c.indices(*[d.inverse(best, m + k * s) for k in (-3, 0, 3)], lsl, usl)

    # Beyond an end of the curve there is nothing, or everything.
    below = None if lsl is None else mp.ncdf((tl - m) / s) if tl is not None else mp.mpf(0 if lsl <= low else 1)
    above = None if usl is None else mp.ncdf((m - tu) / s) if tu is not None else mp.mpf(1 if usl <= low else 0)
    return {'n': len(xs), 'curveId': best['family'], 'gamma': best['gamma'], 'eta': best['eta'], 'epsilon': best['epsilon'], 'lambda': best['lam'],
            'low': low, 'high': high, 'mean': m, 'sd': s, 'ad': best['a2'], 'tl': tl, 'tu': tu, 'covered': covered, **indices, 'below': below, 'above': above,
            **observed(xs, lsl, usl)}


def normal(groups, xs, lsl, usl, level):
    single = all(len(g) <= 1 for g in groups)
    kept = [g for g in groups if g]
    if single:
        # A missing value leaves out both of its moving ranges.
        ranges = [abs(b[0] - a[0]) for a, b in zip(groups, groups[1:]) if a and b]
        within, dof = c.mean(ranges) / c.d2(2), len(ranges)
    else:
        dof = sum(len(g) - 1 for g in kept)
        within = mp.sqrt(mp.fsum(mp.fsum((v - c.mean(g)) ** 2 for v in g) for g in kept) / dof) / c.c4(dof + 1)
    mean, overall, n = c.mean(xs), c.sd(xs), len(xs)
    result = {'n': n, 'subgroups': len(groups), 'individuals': single, 'mean': mean, 'sigmaWithin': within, 'sigmaOverall': overall, **observed(xs, lsl, usl)}
    for name, s in (('within', within), ('overall', overall)):
        result[name] = c.sides(mean, s, lsl, usl)
        total = (result[name]['below'] or 0) + (result[name]['above'] or 0)
        result[name]['bench'] = -ninv(total)
    a = (1 - mp.mpf(repr(level))) / 2

    def chi(p, v):
        """The chi-square quantile."""
        near = v * (1 - mp.mpf(2) / (9 * v) + ninv(p) * mp.sqrt(mp.mpf(2) / (9 * v))) ** 3
        return mp.findroot(lambda x: mp.gammainc(mp.mpf(v) / 2, 0, x / 2, regularized=True) - p, near, tol=mp.mpf(10) ** -50)

    def spread(value, v):
        return value and [value * mp.sqrt(chi(a, v) / v), value * mp.sqrt(chi(1 - a, v) / v)]

    def nearer(value, v):
        gap = ninv(1 - a) * mp.sqrt(mp.mpf(1) / (9 * n) + value ** 2 / (2 * v))
        return [value - gap, value + gap]
    result['intervals'] = {'cp': spread(result['within']['spread'], dof), 'cpk': nearer(result['within']['k'], dof),
                           'pp': spread(result['overall']['spread'], n - 1), 'ppk': nearer(result['overall']['k'], n - 1)}
    return result


def stability(groups, score):
    """The chart of the data's subgroups, all of one size, or of single values as `score` gives them."""
    size = max(len(g) for g in groups)
    if size <= 1:
        x = [None if not g else score(g[0]) for g in groups]
        ranges = [None if a is None or b is None else abs(b - a) for a, b in zip([None] + x, x)]
        there = [r for r in ranges if r is not None]
        center, sigma = c.mean([v for v in x if v is not None]), c.mean(there) / c.d2(2)
        lower, upper = center - 3 * sigma, center + 3 * sigma
        spread, chart = [i for i, r in enumerate(ranges) if r is not None and r > c.mean(there) * (1 + 3 * c.d3(2) / c.d2(2))], 'i-mr'
    else:
        check(all(len(g) == size for g in groups), 'subgroups of one size')
        x = [c.mean(g) for g in groups]
        center = c.mean(x)
        if size <= 8:
            r = [max(g) - min(g) for g in groups]
            sigma, ends = c.mean(r) / c.d2(size), [c.mean(r) * (1 + k * 3 * c.d3(size) / c.d2(size)) for k in (-1, 1)]
            chart = 'xbar-r'
        else:
            r = [c.sd(g) for g in groups]
            width = 3 * mp.sqrt(1 - c.c4(size) ** 2) / c.c4(size)
            sigma, ends = c.mean(r) / c.c4(size), [c.mean(r) * (1 + k * width) for k in (-1, 1)]
            chart = 'xbar-s'
        spread = [i for i, v in enumerate(r) if v < ends[0] or v > ends[1]]
        lower, upper = center - 3 * sigma / mp.sqrt(size), center + 3 * sigma / mp.sqrt(size)
    runs, side, length = [], 0, 0
    for i, v in enumerate(x):
        now = 0 if v is None or v == center else 1 if v > center else -1
        length = length + 1 if now and now == side else abs(now)
        side = now
        if length >= 9:
            runs.append(i)
    return {'chart': chart, 'beyond': [i for i, v in enumerate(x) if v is not None and (v < lower or v > upper)], 'runs': runs, 'spreadBeyond': spread,
            'values': x, 'center': center, 'lower': lower, 'upper': upper}


def recorded(values, alpha):
    """A normal recorded in the data's own steps, by A^2 as its definition sums it over the values
    (the engine sums it over the steps, in closed form)."""
    exact = [Fraction(Decimal(f'{v:.12g}')) for v in values]
    low, step = min(exact), Fraction(0)
    for v in exact:
        step = Fraction(math.gcd(step.numerator * (v - low).denominator, (v - low).numerator * step.denominator),
                        step.denominator * (v - low).denominator)
    if step == 0 or (max(exact) - low) / step > 4000:
        return None

    def squared(places):
        z = np.sort(places).astype(float)
        spread = z.std(ddof=1)
        if spread == 0:
            return np.inf
        z = (z - z.mean()) / spread
        i, n = np.arange(1, len(z) + 1), len(z)
        return -n - float(np.sum((2 * i - 1) * (stats.norm.logcdf(z) + stats.norm.logsf(z[::-1])))) / n

    places = np.array([int((v - low) / step) for v in exact])
    center, spread = places.mean(), places.std(ddof=1)
    if spread < 0.5:
        return None
    sigma = math.sqrt(spread ** 2 - 1 / 12)
    if max(math.ceil(center + 9 * sigma), places.max()) - min(math.floor(center - 9 * sigma), 0) > 4000:
        return None
    rng, far = np.random.default_rng(1), squared(places)
    # A sample's value is the step that the normal's own quantile rounds to.
    above = sum(squared(np.rint(center + sigma * stats.norm.ppf(rng.random(len(values))))) >= far * (1 - 1e-9) for _ in range(999))
    return {'step': float(step), 'p': (above + 1) / 1000, 'passes': (above + 1) / 1000 > alpha}


def case(name, groups, lsl=None, usl=None, alpha=0.05, confidence=0.95, leave=()):
    given = groups
    groups = [[mp.mpf(v) for v in g if v is not None] for g in groups]
    xs = [v for g in groups for v in g]
    values = [float(v) for v in xs]
    n, order = len(xs), sorted(xs)
    low, high = None if lsl is None else mp.mpf(lsl), None if usl is None else mp.mpf(usl)
    fits = d.data_set(name, values, families=[f for f in ORDER if f not in ('johnson', *leave)])['fits']
    best = None if 'johnson' in leave else d.johnson(xs)[0]
    asked = {'values': values, 'lsl': lsl, 'usl': usl, 'confidence': confidence, 'lambdaChoice': 'rounded'}
    methods, chosen, result, rounded = [], None, None, None
    for family in ORDER:
        if family in leave:
            methods.append({'id': family, 'skipped': True})
            continue
        if family == 'box-cox' and order[0] > 0 and any(v is not None and v <= 0 for v in (low, high)):
            methods.append({'id': family, 'left': 'limit'})
            continue
        fit = fits.get(family, {})
        if family == 'johnson':
            fit = {'ad': best['a2'], 'p': d.p_of('johnson', best['a2'], n)} if best else {}
            if not best or fit['p'][0] <= alpha:
                methods.append({'id': family, 'left': 'no-curve'})
                continue
        if 'left' in fit:
            methods.append({'id': family, 'left': fit['left']})
            continue
        if family == 'normal':
            whole = c.sides(c.mean(xs), c.sd(xs), low, high)
            row = {'ppk': whole['k'], 'below': whole['below'], 'above': whole['above']}
        elif family == 'johnson':
            full = row = from_johnson(xs, best, low, high)
        elif family == 'box-cox':
            full = row = {**c.boxcox(asked), **observed(xs, low, high)}
        elif family in NONNORMAL:
            full = row = c.nonnormal({**asked, 'distribution': family})
        else:
            full = row = from_closed(xs, family, fit, low, high)
        passes = fit['p'][0] > alpha
        if family == 'normal' and not passes:
            rounded = recorded(values, alpha)
            passes = bool(rounded and rounded['passes'])
        methods.append({'id': family, 'ad': fit['ad'], 'p': fit['p'], 'passes': passes, **{k: row[k] for k in ('ppk', 'below', 'above')}})
        if passes and chosen is None:
            chosen, result = family, normal(groups, xs, low, high, confidence) if family == 'normal' else full
    score = lambda x: x
    if chosen is None:
        chosen, result = 'nonparametric', c.nonparametric(asked)
    elif chosen == 'johnson':
        score = lambda x: (d.through(best, x) - best['mean']) / best['sd']
    elif chosen == 'box-cox':
        lam = result['used']
        score = lambda x: ((mp.log(x) if lam == 0 else x ** lam) - result['mean']) / result['sd'] * (-1 if lam < 0 else 1)
    elif chosen == 'lognormal':
        # The normal scores of the fit whose p-value passed, with the n - 1 standard deviation.
        at, sd = [mp.mpf(v) for v in fits['lognormal']['parameters']]
        score = lambda x: (mp.log(x) - at) / sd
    elif chosen in NONNORMAL:
        cdf = c.fit([mp.mpf(v) for v in values], chosen)[0]
        score = lambda x: ninv(cdf(x))
    elif chosen != 'normal':
        cdf = closed(chosen, fits[chosen]['parameters'])[0]
        score = lambda x: ninv(cdf(x))
    if max(len(g) for g in groups) > 1:
        score = lambda x: x
    result = {k: v for k, v in result.items() if k not in ('curve', 'adP')}
    print(name, chosen, file=sys.stderr, flush=True)
    return deep({'name': name, 'subgroups': given, 'lsl': lsl, 'usl': usl, 'alpha': alpha, 'confidence': confidence, 'chosen': chosen, 'methods': methods,
                 'result': result, 'rounded': rounded, 'stability': stability(groups, score)})


def alone(values):
    return [[v] for v in values]


def main():
    rng = np.random.default_rng(1998)
    draw = lambda values, places: [round(float(v), places) for v in values]
    even = draw(rng.normal(25, 0.02, 60), 3)
    apart = draw(np.concatenate([rng.normal(10, 0.1, 40), rng.normal(14, 0.1, 40)]), 3)
    tails = draw(rng.standard_t(3, 150), 4)
    ends = draw(1.5 - np.cos(np.pi * rng.random(90)), 3)  # bunched at both ends, 0.5 and 2.5
    inverse = draw(100 / rng.normal(10, 1.9, 160), 3)
    wide = draw(rng.normal(400, 5, 60), 1)
    # One over a normal's own quantiles, so spread out that no distribution of the list fits.
    spread = draw([10 / (1 + 0.3 * NormalDist().inv_cdf((i - 0.375) / 150.25)) for i in range(1, 151)], 3)
    # Diameters recorded to 0.001 mm that vary by 0.002, and others 5 steps wide in subgroups. The
    # first's best Box-Cox lambda lies below -5, where the engine stops and distributionId.py does not.
    coarse = draw(rng.normal(25, 0.002, 150), 3)
    wider = draw(rng.normal(40, 0.05, 200), 2)
    skewed = draw(20 + rng.lognormal(0, 0.5, 300), 0)
    # A gamma of values close together beside their size has a shape past 5,000, too large for
    # mpmath's series; those cases leave it out, and the gamma has its own references.
    cases = [
        case('roughness', alone(d.ROUGHNESS), usl=0.4), case('roughness, 0.1', alone(d.ROUGHNESS), lsl=0, usl=0.4, alpha=0.1, confidence=0.9),
        case('purity', alone(d.PURITY), lsl=99, leave=('gamma',)), case('burrs', alone(d.BURRS), usl=60),
        case('stops', alone(d.STOPS), usl=48), case('dial', alone(d.DIAL), lsl=-8, usl=8),
        case('groups', [even[i:i + 5] for i in range(0, 60, 5)], lsl=24.93, usl=25.06, leave=('gamma',)),
        case('large groups', [wide[i:i + 10] for i in range(0, 60, 10)], lsl=380, leave=('gamma',)),
        case('a gap', alone(even[:12]) + [[None]] + alone(even[12:30]), usl=25.05, confidence=0.99, leave=('gamma',)),
        case('apart', alone(apart), lsl=9.5, usl=14.2), case('tails', alone(tails), lsl=-12, usl=12),
        case('ends', alone(ends), lsl=0.2, usl=2.6), case('ends, inside', alone(ends), lsl=0.505, usl=2.495), case('inverse', alone(inverse), lsl=5, usl=30),
        case('inverse, spread', alone(spread), lsl=4, usl=60),
        case('far', alone([1e9 + v for v in even[:40]]), lsl=1e9 + 24.9, usl=1e9 + 25.1, leave=('gamma', 'box-cox')),
        case('coarse', alone(coarse), lsl=24.992, usl=25.008, leave=('gamma', 'box-cox')),
        case('coarse groups', [wider[i:i + 5] for i in range(0, 200, 5)], usl=40.2, leave=('gamma',)),
        case('coarse and skewed', alone(skewed), usl=26, leave=('gamma',)),
        case('small', alone([v * 1e-100 for v in d.BURRS]), usl=60e-100, leave=('weibull3', 'exponential2')),
        case('large', alone([v * 1e100 for v in d.ROUGHNESS]), usl=0.4e100, leave=('weibull3', 'exponential2')),
    ]
    kinds = {entry['chosen'] for entry in cases}
    check({'normal', 'box-cox', 'johnson', 'nonparametric'} <= kinds, f'every kind of method chosen: {kinds}')
    json.dump({'cases': cases}, sys.stdout, indent=1)
    print()


if __name__ == '__main__':
    main()
