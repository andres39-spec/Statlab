"""Reference values for the warranty analysis (P11), worked out by mpmath at 60 digits.

Shipments and returns in a triangle (a batch a row; a column for each age, or for each calendar
period) become life data: the returns at age k failed in (k - 1, k], and what is left of a batch
is still running at its age. A life distribution is fitted by maximum likelihood (Lawless,
Statistical Models and Methods for Lifetime Data, 2nd ed., Wiley, 2003, chapter 4; Meeker and
Escobar, Statistical Methods for Reliability Data, Wiley, 1998, chapters 7 and 12) by lifeData.py's
own model: the likelihood from F and S with second-order forward differentiation, its maximum by
Newton's method at 60 digits.

Then, with R the chance of surviving past an age and n units running at the age t:

- so far        sum over the units of the chance of having come back by the age reached (a returned
                unit counted at the age its batch has, or at the end of its interval when the
                batch is not known), with the limits below;
- by D periods  s = sum n (1 - R(t + D)/R(t)) + sum d_j (1 - R(D + 1 - j)), d_j the units shipped
                in the j-th period to come; under a warranty of L, no unit goes past L;
- its limits    1/2 chi2(alpha/2; 2s) and 1/2 chi2(1 - alpha/2; 2(s + 1)), the Poisson limits with
                the fit taken as exact; and with v the variance of s from the fit (the delta
                method on (mu, ln sigma)) and c = 1 + v/s, c times the same limits at s/c, which
                are the first ones when v = 0 (quasi-Poisson).

A returned unit past the warranty counts as running when the warranty ends.

No published warranty table with a fitted distribution and a forecast was at hand, so these are
recomputations by other means: the fits by lifeData.py's model, whose own output is held to the
e-Handbook's readout and exact fits, and every chance, sum and limit here from its definition. The
Poisson limits are checked against the exact limits of a count from the e-Handbook's formula
(section 7.3.1's chi-square form: 2 counts at 95% give 0.2422 to 7.2247).

The output is src/analyses/references/warranty.json. Run from the repository root (about a
minute):

    python3 scripts/references/warranty.py > src/analyses/references/warranty.json
"""
import json, os, random, sys

import mpmath as mp

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lifeData import FAMILIES, Jet, Model, check, jet_survival, logged, out, plain, quantile, survival

M = mp.mpf
D = lambda x: M(repr(x)) if isinstance(x, float) else M(x)

CASE = dict(layout='triangle', cells='age', shipments=None, returns=None, starts=None, ends=None, frequencies=None,
            family='weibull', given=False, shape=None, scale=None, warranty=None, ages=[], periods=5, production=[], cost=None, level=95)


def triangle(s):
    """The units returned as (kind, a, b, n, age reached) and the units running as (age, n)."""
    k = len(s['returns'][0])
    failed, running, history = [], [], [0] * k
    for i, (n, row) in enumerate(zip(s['shipments'], s['returns'])):
        age = k - i
        cells = row if s['cells'] == 'age' else row[i:]
        for a, r in enumerate(cells[:age], 1):
            if r:
                failed.append(('interval', a - 1, a, r, age))
                history[i + a - 1] += r
        running.append((age, n - sum(r or 0 for r in cells[:age])))
    return failed, running, history


def intervals(s):
    failed, running = [], []
    for a, b, w in zip(s['starts'], s['ends'], s['frequencies'] or [1] * len(s['starts'])):
        if not w:
            continue
        if b is None:
            running.append((a, w))
        elif a is None or a == 0:
            failed.append(('interval', 0, b, w, b))
        elif a == b:
            failed.append(('exact', a, None, w, a))
        else:
            failed.append(('interval', a, b, w, b))
    return failed, running, []


def gathered(rows):
    """Rows alike added up, in order."""
    found = {}
    for *key, n in rows:
        found[tuple(key)] = found.get(tuple(key), 0) + n
    return found


def lower_gamma(k, x):
    """The regularized lower incomplete gamma function by its series, whatever the shape."""
    term = total = 1 / k
    n = 0
    while term > total * M(10) ** -58:
        n += 1
        term *= x / (k + n)
        total += term
    return total * mp.exp(k * mp.log(x) - x - mp.loggamma(k))


def half_chi(p, k):
    """Half the chi-square quantile with 2k degrees of freedom: the p-quantile of a gamma of shape k."""
    if k == 0:
        return M(0)
    # Wilson and Hilferty's start, or the first term of the series for a small shape; then Newton's
    # method in ln x, where the tail is monotone and its slope is known.
    x = k * (1 - 1 / (9 * k) + quantile('normal', p) / (3 * mp.sqrt(k))) ** 3 if k > 1 else mp.exp((mp.log(p) + mp.loggamma(k + 1)) / k)
    x = max(x, M('1e-30'))
    for _ in range(200):
        f = lower_gamma(k, x)
        step = (f - p) / mp.exp(k * mp.log(x) - x - mp.loggamma(k))
        step = max(min(step, M(1)), M(-1))
        x *= mp.exp(-step)
        if abs(step) < M(10) ** -45:
            return x
    raise SystemExit('check failed: the Poisson limits did not settle')


def limits(s, alpha, spread=M(1)):
    if s == 0:
        return M(0), spread * half_chi(1 - alpha / 2, M(1))
    return spread * half_chi(alpha / 2, s / spread), spread * half_chi(1 - alpha / 2, s / spread + 1)


def run(name, **given):
    s = {**CASE, **given}
    failed, running, history = triangle(s) if s['layout'] == 'triangle' else intervals(s)
    late = 0
    if s['warranty'] is not None:
        cap = s['warranty']
        keep = []
        for kind, a, b, n, age in failed:
            if a >= cap and (kind == 'interval' or a > cap):
                late += n
                running.append((cap, n))
            else:
                keep.append((kind, a, b, n, min(age, cap) if s['layout'] == 'triangle' else min(b if b is not None else a, max(cap, a))))
        failed = keep
        running = [(min(t, cap), n) for t, n in running]
    records = gathered([(kind, a, b, n) for kind, a, b, n, _ in failed])
    on = {t: n for (t,), n in sorted(gathered(running).items()) if n}
    data = []
    for (kind, a, b), n in records.items():
        data.append(('left', D(b), None, n) if kind == 'interval' and a == 0 else (kind, D(a), None if b is None else D(b), n))
    data += [('right', D(t), None, n) for t, n in on.items() if t]
    base, logs, _, fixed = FAMILIES[s['family']]
    assert logs
    if s['given']:
        model = Model(s['family'], data, sigma=None if fixed else (1 / D(s['shape']) if s['family'] == 'weibull' else D(s['shape'])))
        theta, value, cov = [mp.log(D(s['scale']))], None, [[M(0)]]
    else:
        model = Model(s['family'], data)
        theta, value, cov = model.maximum()
    mu, eta, lam = model.unpack(theta)
    z = quantile('normal', (1 + D(s['level']) / 100) / 2)
    alpha = 1 - D(s['level']) / 100
    p = model.p

    def R(t):
        return Jet.const(1, p) if t == 0 else jet_survival(base, model.z(t, mu, eta, lam)[0])

    returned = sum(records.values())
    units = returned + sum(on.values())
    out_ = {'units': units, 'returned': returned, 'running': units - returned, 'late': late, 'history': history}
    ages, lasted = [], M(1)
    order = sorted(records, key=lambda r: (r[1], r[1] if r[2] is None else r[2]))
    whole = all(r[0] == 'interval' for r in order) and all(q[1] >= r[2] for r, q in zip(order, order[1:]))
    for (kind, a, b) in order:
        if kind != 'interval':
            continue
        at_risk = sum(n for t, n in on.items() if t >= b) + sum(n for (_, c, d), n in records.items() if c >= a)
        n = records[(kind, a, b)]
        lasted *= 1 - M(n) / at_risk
        ages.append({'from': a, 'to': b, 'atRisk': at_risk, 'returns': n, 'rate': out(M(n) / at_risk),
                     'fitted': out((1 - R(D(b)) * R(D(a)).inverse()).v), 'cumulative': out(1 - lasted) if whole else None})
    out_['ages'] = ages
    out_['suspended'] = [[t, n] for t, n in on.items()]
    lead = {}
    if s['family'] == 'weibull':
        lead['shape'] = logged((-eta).exp(), cov, z)
    if base == 'smallest':
        lead['scale'] = logged(mu.exp(), cov, z)
    else:
        lead['location'] = plain(mu, cov, z)
        lead['scale'] = logged(eta.exp(), cov, z)
    named = lambda keys, values: dict(zip(keys, values))
    out_['parameters'] = [{'name': name, **named(['estimate', 'se', 'lower', 'upper'], v)} for name, v in lead.items()]
    out_['logLikelihood'] = None if value is None else out(value)
    so_far = mp.fsum([n * (1 - R(D(age)).v) for *_, n, age in failed] + [n * (1 - R(D(t)).v) for t, n in on.items()])
    out_['expected'] = named(['value', 'lower', 'upper'], [out(so_far)] + [out(v) for v in limits(so_far, alpha)])
    out_['costSoFar'] = None if s['cost'] is None else out(D(s['cost']) * returned)
    within = []
    for age in ([s['warranty']] if s['warranty'] is not None else []) + s['ages']:
        at = model.z(D(age), mu, eta, lam)[0]
        se = mp.sqrt(mp.fsum(at.g[i] * cov[i][j] * at.g[j] for i in range(p) for j in range(p)))
        f = lambda v: 1 - survival(base, v)
        within.append({'age': age, 'share': out(f(at.v)), 'lower': out(f(at.v - z * se)), 'upper': out(f(at.v + z * se)), 'units': out(units * f(at.v))})
    out_['within'] = within
    cap = None if s['warranty'] is None else D(s['warranty'])
    production = [D(v) for v in (s['production'] * s['periods'] if len(s['production']) == 1 else s['production'])]
    production += [M(0)] * (s['periods'] - len(production))
    forecast, before = [], M(0)
    for d in range(1, s['periods'] + 1):
        total = Jet.const(0, p)
        for t, n in on.items():
            t = D(t)
            if cap is not None and t >= cap:
                continue
            total = total + (1 - R(t + d if cap is None else min(t + d, cap)) * R(t).inverse()) * M(n)
        for j in range(1, d + 1):
            age = M(d + 1 - j)
            total = total + (1 - R(age if cap is None else min(age, cap))) * production[j - 1]
        v = mp.fsum(total.g[i] * cov[i][j] * total.g[j] for i in range(p) for j in range(p))
        wide = limits(total.v, alpha, 1 + v / total.v if total.v else M(1))
        values = [d, production[d - 1], total.v - before, total.v, mp.sqrt(v), *limits(total.v, alpha), *wide]
        row = named(['period', 'production', 'returns', 'cumulative', 'se', 'lower', 'upper', 'wideLower', 'wideUpper'], [out(x) for x in values])
        if s['cost'] is not None:
            row |= named(['cost', 'costLower', 'costUpper'], [out(D(s['cost']) * x) for x in (total.v, *wide)])
        before = total.v
        forecast.append(row)
    out_['forecast'] = forecast
    return {'label': name, 'input': {k: v for k, v in s.items() if v is not None}, 'output': out_}


PUMPS = dict(shipments=[2400, 2650, 2500, 2900, 3100, 2800],
             returns=[[1, 4, 1, 5, 2, 2], [2, 1, 2, 0, 4, None], [1, 1, 3, 1, None, None], [1, 0, 2, None, None, None],
                      [0, 1, None, None, None, None], [2, None, None, None, None, None]])


def calendar(rows):
    return [[None] * i + row[:len(row) - i] for i, row in enumerate(rows)]


def main():
    # The e-Handbook's Poisson limits, two counts at 95%.
    lo, hi = limits(M(2), M('0.05'))
    check(abs(lo - M('0.2422')) < M('5e-5') and abs(hi - M('7.2247')) < M('5e-5'), 'the exact limits of 2 counts')
    cases = []
    case = lambda name, **given: cases.append(run(name, **given)) or cases[-1]
    pumps = case('Drain pumps', **PUMPS, ages=[12, 24], periods=3)
    # The Learn article's worked example, to the digits it prints.
    r = pumps['output']
    check([round(x, 1) for x in (r['forecast'][k]['returns'] for k in range(3))] == [14.0, 15.4, 16.6], 'the forecast of the pumps')
    check(r['units'] == 16350 and r['returned'] == 36 and r['ages'][1]['atRisk'] == 13545, 'the units at risk')
    same = case('Drain pumps by calendar month', **{**PUMPS, 'returns': calendar(PUMPS['returns'])}, cells='calendar', ages=[12, 24], periods=3)
    check(same['output'] == r, 'a triangle by calendar period')
    case('Drain pumps, 12 months of warranty', **PUMPS, warranty=12, periods=12, production=[3000], cost=85.5, ages=[6])
    case('Drain pumps, 3 months of warranty', **PUMPS, warranty=3, periods=4, production=[3000, 2500, 0, 1000], level=90)
    for family in ('lognormal', 'loglogistic', 'exponential'):
        case(f'Drain pumps, {family}', **PUMPS, family=family, ages=[12], periods=6, production=[2500, 2600])
    case('Drain pumps, a life given', **PUMPS, given=True, shape=1.5, scale=250, ages=[12], periods=4)
    case('Drain pumps, a lognormal given', **PUMPS, family='lognormal', given=True, shape=1.8, scale=2000, warranty=24, periods=2)
    case('Drain pumps, an exponential given', **PUMPS, family='exponential', given=True, scale=1200, periods=2, level=99)
    # Life data given as intervals, with frequencies, exact ages, a failure before the first look
    # and units of ages between the looks.
    case('Field data by intervals', layout='intervals', starts=[0, 3, 6, 9, 12, 3, 6, 9, 12, 15, 4.5], ends=[3, 6, 9, 12, 15, None, None, None, None, None, 4.5],
                                           frequencies=[2, 5, 9, 14, 11, 210, 190, 205, 180, 160, 1], ages=[24], periods=6, production=[200])
    case('Field data, one unit a row', layout='intervals', starts=[None, 1, 2, 2, 3, 4, 4, 4, 4, 5], ends=[1, 2, 3, None, 4, 4, None, None, None, None],
                                              family='lognormal', periods=2, warranty=10)
    # Two returns only; an early-failure pattern; large numbers.
    case('Two returns', shipments=[500, 600, 700], returns=[[0, 1, 0], [0, 0, None], [1, None, None]], periods=3)
    case('Early failures', shipments=[1000, 1000, 1000, 1000], returns=[[20, 9, 5, 4], [17, 8, 6, None], [22, 10, None, None], [19, None, None, None]],
                                  periods=3, ages=[12])
    case('A million a month', shipments=[10**6] * 4, returns=[[210, 480, 800, 1100], [205, 470, 790, None], [220, 500, None, None], [190, None, None, None]],
                                     periods=6, production=[10**6], cost=12, warranty=36)
    # Fewer batches than periods: shipments stopped.
    case('Shipments stopped', shipments=[900, 1100], returns=[[2, 3, 6, 7, 9], [1, 5, 4, 8, None]], periods=4, ages=[12])
    rng = random.Random(11)
    for k in range(8):
        shape, scale = rng.uniform(0.7, 2.5), rng.uniform(30, 200)
        n = rng.randint(4, 9)
        shipped = [rng.randint(300, 4000) for _ in range(n)]
        rows = []
        for i, u in enumerate(shipped):
            left, row = u, []
            for a in range(1, n + 1):
                if a > n - i:
                    row.append(None)
                    continue
                h = 1 - pow(2.718281828459045, (a - 1) ** shape / scale ** shape - a ** shape / scale ** shape)
                back = sum(rng.random() < h for _ in range(left))
                left -= back
                row.append(back)
            rows.append(row)
        case(f'Random {k + 1}', shipments=shipped, returns=rows, family=rng.choice(['weibull', 'lognormal', 'loglogistic', 'exponential']),
                                       warranty=rng.choice([None, 12, 24]), periods=rng.randint(1, 8), production=[rng.randint(0, 3000)], level=rng.choice([90, 95, 99]))
    print(json.dumps({'cases': cases}, indent=1))


if __name__ == '__main__':
    main()
