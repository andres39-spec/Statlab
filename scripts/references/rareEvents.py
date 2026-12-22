"""Reference values for the rare-event charts of P8c, worked out by mpmath at 40 digits.

- G chart: g the opportunities between events, p̂ = 1/(ḡ + 1) from the baseline's gaps (the first m,
  all by default) or given; the geometric distribution's probability limits at a tail of
  a = Φ(−K) each side (K = 3 by default) and its median as the center line, by the continuous
  formula of Benneyan (2001) the Learn article gives: q(P) = ln(1 − P)/ln(1 − p) − 1, the LCL
  q(a) at least 0, the center q(0.5), the UCL q(1 − a).
- T chart: t the times between events, exponential with mean θ̂ = t̄ over the baseline, or
  Weibull with the maximum likelihood shape β and scale η (mpmath's root of the score equation),
  or either given; the limits the distribution's quantiles at a, 0.5 and 1 − a:
  exponential q(P) = −θ ln(1 − P), Weibull q(P) = η(−ln(1 − P))^(1/β).

The tests are test 1, a point past either limit, and test 2, K points in a row on one side of the
center line (9 by default); a point on the line is on neither side, and missing points are passed
over.

The published cases are the Learn articles' (procedures between surgical-site infections, run hours
between drill breakages); then every option, missing values, zeros, given parameters, a baseline
long enough that the G chart's LCL is above 0, and values near 1e±150 and a billion.

The output is src/analyses/references/rare-events.json. Run from the repository root:

    python3 scripts/references/rareEvents.py > src/analyses/references/rare-events.json
"""
import json, random
from mpmath import mp, mpf, log, log1p, ncdf, findroot, fsum

mp.dps = 40


def num(x):
    return None if x is None else float(x)


def tests_of(values, lower, upper, center, chosen):
    out = []
    points = [i for i, v in enumerate(values) if v is not None]
    for test, K in chosen:
        hits = []
        for k, i in enumerate(points):
            if test == 1:
                hit = values[i] > upper or values[i] < lower
            else:
                last = points[max(0, k + 1 - K):k + 1]
                hit = len(last) >= K and (all(values[j] > center for j in last) or all(values[j] < center for j in last))
            if hit:
                hits.append(i)
        out.append({'test': test, 'points': hits})
    return out


def weibull_mle(x):
    """The shape β solves Σ xᵝ ln x / Σ xᵝ − 1/β − mean(ln x) = 0; η = (mean xᵝ)^(1/β)."""
    top = max(x)
    y = [t / top for t in x]
    ln = [log(t) for t in y]
    mean_ln = fsum(ln) / len(y)
    score = lambda b: fsum(t ** b * l for t, l in zip(y, ln)) / fsum(t ** b for t in y) - 1 / b - mean_ln
    lo, hi = mpf('0.01'), mpf(1)
    while score(hi) < 0:
        lo, hi = hi, hi * 2
    while score(lo) > 0:
        lo /= 2
    b = findroot(score, (lo, hi), solver='anderson', tol=mpf(10) ** -35)
    return b, top * (fsum(t ** b for t in y) / len(y)) ** (1 / b)


def chart(case):
    i = case['input']
    values = [None if v is None else mpf(v) for v in i['values']]
    present = [k for k, v in enumerate(values) if v is not None]
    m = i.get('baseline') or len(values)
    base = [values[k] for k in present if k < m]
    K = mpf(i.get('k', 3))
    a = ncdf(-K)
    out = {'chart': i['chart'], 'points': len(values), 'observed': len(present), 'missing': len(values) - len(present),
           'baseline': len(base), 'tail': num(a)}
    if i['chart'] == 'g':
        given = i.get('p')
        g_bar = fsum(base) / len(base)
        p = mpf(given) if given is not None else 1 / (g_bar + 1)
        ln_q = log1p(-p)
        q = lambda P: log1p(-P) / ln_q - 1
        lower, center, upper = max(mpf(0), q(a)), q(mpf('0.5')), q(1 - a)
        out.update({'distribution': 'geometric', 'mean': num(g_bar), 'p': num(p), 'given': given is not None})
    else:
        dist = i.get('distribution', 'weibull')
        t_bar = fsum(base) / len(base)
        out.update({'distribution': dist, 'mean': num(t_bar)})
        if dist == 'exponential':
            given = i.get('scale')
            theta = mpf(given) if given is not None else t_bar
            q = lambda P: -theta * log1p(-P)
            out.update({'scale': num(theta), 'given': given is not None})
        else:
            if i.get('shape') is not None:
                beta, eta, given = mpf(i['shape']), mpf(i['scale']), True
            else:
                (beta, eta), given = weibull_mle(base), False
            q = lambda P: eta * (-log1p(-P)) ** (1 / beta)
            out.update({'shape': num(beta), 'scale': num(eta), 'given': given})
        lower, center, upper = q(a), q(mpf('0.5')), q(1 - a)
    out.update({'lower': num(lower), 'center': num(center), 'upper': num(upper)})
    out['tests'] = tests_of(values, lower, upper, center, [(1, 1), (2, i.get('k2', 9))])
    return out


INFECTIONS = [286, 86, 144, 128, 78, 8, 74, 82, 35, 28, 118, 21, 191, 208, 42, 10, 324, 12, 14, 123, 25, 43, 38, 33, 11, 21, 51, 4, 30]
BREAKAGES = [37.1, 46.3, 22.0, 3.4, 37.2, 71.4, 108.0, 52.8, 3.8, 11.9, 56.6, 17.9, 47.9, 32.3, 100.8, 4.1, 28.3, 87.3, 12.2, 63.7, 38.8,
             45.0, 214.4, 168.4, 588.8]

cases = [
    {'name': 'Surgical-site infections, G chart from the first 20 gaps (the Learn article)',
     'input': {'chart': 'g', 'values': INFECTIONS, 'baseline': 20}},
    {'name': 'Surgical-site infections, G chart from every gap', 'input': {'chart': 'g', 'values': INFECTIONS}},
    {'name': 'Drill breakages, exponential T chart from the first 20 times (the Learn article)',
     'input': {'chart': 't', 'distribution': 'exponential', 'values': BREAKAGES, 'baseline': 20}},
    {'name': 'Drill breakages, Weibull T chart from the first 20 times',
     'input': {'chart': 't', 'distribution': 'weibull', 'values': BREAKAGES, 'baseline': 20}},
    {'name': 'Drill breakages, Weibull T chart from every time', 'input': {'chart': 't', 'values': BREAKAGES}},
    {'name': 'G chart with a given p, K = 2 and test 2 at 7', 'input': {'chart': 'g', 'values': INFECTIONS, 'p': 0.01, 'k': 2, 'k2': 7}},
    {'name': 'Exponential T chart with a given mean', 'input': {'chart': 't', 'distribution': 'exponential', 'values': BREAKAGES, 'scale': 40}},
    {'name': 'Weibull T chart with a given shape and scale', 'input': {'chart': 't', 'values': BREAKAGES, 'shape': 1.2, 'scale': 45}},
    {'name': 'G chart with zeros and missing gaps',
     'input': {'chart': 'g', 'values': [3, 0, 7, None, 12, 0, 5, 9, 1, 4, None, 0, 2, 15, 6, 8]}},
    {'name': 'Missing times on a T chart',
     'input': {'chart': 't', 'distribution': 'exponential', 'values': [5.5, None, 2.1, 8.4, 0.7, 3.3, None, 12.9, 4.4, 1.8]}},
]

rng = random.Random(20261222)
# A long baseline, so the G chart's LCL is above 0.
long_gaps = [rng.randint(1200, 4500) for _ in range(30)]
cases.append({'name': 'G chart with long gaps, its LCL above 0', 'input': {'chart': 'g', 'values': long_gaps}})
cases.append({'name': 'G chart of a billion opportunities between events',
              'input': {'chart': 'g', 'values': [1e9 + rng.randint(-10 ** 8, 10 ** 8) for _ in range(20)]}})
for scale, label in [(1e150, 'near 1e150'), (1e-150, 'near 1e-150')]:
    times = [float(mpf(rng.expovariate(1 / 30)) * scale) for _ in range(24)]
    cases.append({'name': f'Weibull T chart, times {label}', 'input': {'chart': 't', 'values': times}})
    cases.append({'name': f'Exponential T chart, times {label}', 'input': {'chart': 't', 'distribution': 'exponential', 'values': times}})
for n in range(6):
    shape = [0.6, 1.0, 1.8, 3.5, 0.9, 2.4][n]
    times = [round(30 * rng.weibullvariate(1, shape), 2) for _ in range(15 + 5 * n)]
    shift = times[:10] + [round(t / 4, 2) for t in times[10:]] if n % 2 else times
    cases.append({'name': f'Weibull T chart of shape {shape}, seeded', 'input': {'chart': 't', 'values': shift, 'baseline': 10 if n % 2 else None}})
    gaps = [int(rng.expovariate(1 / [20, 80, 300][n % 3])) for _ in range(15 + 5 * n)]
    cases.append({'name': f'G chart of mean {[20, 80, 300][n % 3]}, seeded', 'input': {'chart': 'g', 'values': gaps, 'k2': [9, 7, 8][n % 3]}})

for case in cases:
    case['input'] = {k: v for k, v in case['input'].items() if v is not None}
    case['expected'] = chart(case)

print(json.dumps({'cases': cases}, indent=1, ensure_ascii=False))
