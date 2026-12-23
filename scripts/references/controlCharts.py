"""
Reference values for StatLab's control charts (crates/statlab-engine/src/control_charts.rs).

It works every chart out again, plainly and point by point, separately from the engine's script:

- d2 and d3 (mean and standard deviation of the range of n standard normal values) by SciPy's
  adaptive quadrature of Tippett's (1925) integrals, which the engine computes on a fixed grid
  instead, checked against the exact d2(2) = 2/sqrt(pi), d3(2) = sqrt(2 - 4/pi), d2(3) = 3/sqrt(pi)
  and against the 3-decimal table of Montgomery, Introduction to Statistical Quality Control (6th
  ed., Appendix VI), which the NIST/SEMATECH e-Handbook's section 6.3.2 prints too;
- c4 from its gamma-function formula with mpmath at 30 digits;
- each chart's center line, limits and points from the usual Shewhart formulas (Montgomery,
  chapters 6 and 7, for the Xbar-R, Xbar-S, I-MR, P, NP, C and U charts), with
  Rbar weighted by d2^2/d3^2 and Sbar by c4^2/(1 - c4^2) for unequal subgroup sizes, and the
  pooled standard deviation divided by c4(d + 1);
- the NIST/SEMATECH e-Handbook examples (sections 6.3.2.2, 6.3.3.1 and 6.3.3.2), whose published
  limits the results must match to the decimals printed there.

The output is src/analyses/references/control-charts.json. The constants take about half an hour.
Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/controlCharts.py > src/analyses/references/control-charts.json
"""
import json, math, re, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import integrate
from scipy.stats import norm

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
SIZES = list(range(2, 51)) + [60, 75, 100]


def log(*args):
    print(*args, file=sys.stderr, flush=True)


# ——— Constants ———

def d2_quad(n):
    return integrate.quad(lambda x: 1 - norm.cdf(x) ** n - norm.sf(x) ** n, -np.inf, np.inf, epsabs=1e-14, epsrel=1e-14, limit=400)[0]


def d3_quad(n, d2):
    f = lambda w, x: 1 - norm.cdf(x + w) ** n - norm.sf(x) ** n + (norm.cdf(x + w) - norm.cdf(x)) ** n
    ew2 = 2 * integrate.dblquad(f, -13, 13, 0, 26, epsabs=1e-13, epsrel=1e-13)[0]
    return math.sqrt(ew2 - d2 * d2)


CONSTANTS = {}
for n in SIZES:
    d2 = d2_quad(n)
    CONSTANTS[n] = (d2, d3_quad(n, d2))
    log('constants', n, CONSTANTS[n])

assert abs(CONSTANTS[2][0] - 2 / math.sqrt(math.pi)) < 1e-12
assert abs(CONSTANTS[2][1] - math.sqrt(2 - 4 / math.pi)) < 1e-12
assert abs(CONSTANTS[3][0] - 3 / math.sqrt(math.pi)) < 1e-12
# Montgomery's Appendix VI, for N = 2 to 10.
TABLE_D2 = [1.128, 1.693, 2.059, 2.326, 2.534, 2.704, 2.847, 2.970, 3.078]
TABLE_D3 = [0.853, 0.888, 0.880, 0.864, 0.848, 0.833, 0.820, 0.808, 0.797]
for n, (a, b) in zip(range(2, 11), zip(TABLE_D2, TABLE_D3)):
    assert abs(CONSTANTS[n][0] - a) <= 0.0005 + 1e-12, n
    assert abs(CONSTANTS[n][1] - b) <= 0.0005 + 1e-12, n


def c4(n):
    return float(mp.sqrt(mp.mpf(2) / (n - 1)) * mp.gamma(mp.mpf(n) / 2) / mp.gamma(mp.mpf(n - 1) / 2))


def d2(n):
    return CONSTANTS[n][0]


def d3(n):
    return CONSTANTS[n][1]


# ——— Charts, point by point ———

def bounds(starts, length):
    edges = list(starts) + [length]
    return list(zip(edges[:-1], edges[1:]))


def pick(values, k):
    return None if not values else values[k] if len(values) > 1 else values[0]


def clean(group):
    return [v for v in group if v is not None]


def sigma_within(groups, method):
    groups = [g for g in groups if len(g) >= 2]
    if method == 'rbar':
        f = [d2(len(g)) ** 2 / d3(len(g)) ** 2 for g in groups]
        return sum(fi * (max(g) - min(g)) / d2(len(g)) for fi, g in zip(f, groups)) / sum(f)
    if method == 'sbar':
        h = [c4(len(g)) ** 2 / (1 - c4(len(g)) ** 2) for g in groups]
        return sum(hi * float(np.std(g, ddof=1)) / c4(len(g)) for hi, g in zip(h, groups)) / sum(h)
    dof = sum(len(g) - 1 for g in groups)
    ss = sum(sum((v - sum(g) / len(g)) ** 2 for v in g) for g in groups)
    return math.sqrt(ss / dof) / c4(dof + 1)


def empty(length):
    return {'values': [None] * length, 'center': [None] * length, 'ucl': [None] * length, 'lcl': [None] * length}


def put(p, i, value, center, sd, lower=None, upper=None):
    ucl, lcl = center + 3 * sd, center - 3 * sd
    if lower is not None:
        lcl = max(lcl, lower)
    if upper is not None:
        ucl = min(ucl, upper)
    p['values'][i], p['center'][i], p['ucl'][i], p['lcl'][i] = value, center, ucl, lcl


def subgroup_chart(subgroups, starts, method, mean=None, sigma=None):
    groups = [clean(g) for g in subgroups]
    out = {key: empty(len(groups)) for key in ('xbar', 'r', 's')}
    stages = []
    for k, (a, b) in enumerate(bounds(starts, len(groups))):
        values = [v for g in groups[a:b] for v in g]
        mu = pick(mean, k) if pick(mean, k) is not None else sum(values) / len(values)
        sd = pick(sigma, k) if pick(sigma, k) is not None else sigma_within(groups[a:b], method)
        stages.append({'start': a, 'mean': mu, 'sigma': sd})
        for i in range(a, b):
            g = groups[i]
            if not g:
                continue
            n = len(g)
            put(out['xbar'], i, sum(g) / n, mu, sd / math.sqrt(n))
            if n >= 2:
                put(out['r'], i, max(g) - min(g), d2(n) * sd, d3(n) * sd, lower=0)
                put(out['s'], i, float(np.std(g, ddof=1)), c4(n) * sd, sd * math.sqrt(1 - c4(n) ** 2), lower=0)
    return out, stages


def individuals_chart(values, starts, mean=None, sigma=None):
    out = {key: empty(len(values)) for key in ('i', 'mr')}
    stages = []
    for k, (a, b) in enumerate(bounds(starts, len(values))):
        ranges = {i: abs(values[i] - values[i - 1]) for i in range(a + 1, b) if values[i] is not None and values[i - 1] is not None}
        data = [v for v in values[a:b] if v is not None]
        mu = pick(mean, k) if pick(mean, k) is not None else sum(data) / len(data)
        sd = pick(sigma, k) if pick(sigma, k) is not None else sum(ranges.values()) / len(ranges) / d2(2)
        stages.append({'start': a, 'mean': mu, 'sigma': sd})
        for i in range(a, b):
            out['i']['center'][i], out['i']['ucl'][i], out['i']['lcl'][i] = mu, mu + 3 * sd, mu - 3 * sd
            out['i']['values'][i] = values[i]
            if i > a:
                put(out['mr'], i, ranges.get(i), d2(2) * sd, d3(2) * sd, lower=0)
    return out, stages


def attribute_chart(chart, counts, sizes, starts, rate=None):
    sizes = sizes if sizes is not None else [1] * len(counts)
    out = {chart: empty(len(counts))}
    stages = []
    for k, (a, b) in enumerate(bounds(starts, len(counts))):
        ok = [i for i in range(a, b) if counts[i] is not None and sizes[i] is not None and sizes[i] > 0]
        r = pick(rate, k) if pick(rate, k) is not None else sum(counts[i] for i in ok) / sum(sizes[i] for i in ok)
        stages.append({'start': a, 'mean': r, 'sigma': None})
        for i in ok:
            x, n = counts[i], sizes[i]
            if chart == 'p':
                put(out[chart], i, x / n, r, math.sqrt(r * (1 - r) / n), lower=0, upper=1)
            elif chart == 'np':
                put(out[chart], i, x, n * r, math.sqrt(n * r * (1 - r)), lower=0, upper=n)
            elif chart == 'c':
                put(out[chart], i, x, r, math.sqrt(r), lower=0)
            else:
                put(out[chart], i, x / n, r, math.sqrt(r / n), lower=0)
    return out, stages


# ——— Data ———

def monitor(name):
    text = (ROOT / 'src/analyses/references/nist' / name).read_text()
    rows = [line.split() for line in text.splitlines()]
    return [float(row[1]) for row in rows if len(row) == 2 and re.fullmatch(r'\d+', row[0])]


def rounded(values, decimals):
    return [None if v is None else round(float(v), decimals) for v in values]


rng = np.random.default_rng(20261203)
cases = []


def case(name, chart, data, settings, result):
    panels, stages = result
    cases.append({'name': name, 'chart': chart, 'data': data, 'settings': settings, 'stages': stages, 'panels': panels})


# NIST 6.3.3.1: C chart of defects on 25 wafers. Published: center 16, UCL 28, LCL 4.
wafers = monitor('MONITOR-6_3_3_1.DAT')
assert len(wafers) == 25
result = attribute_chart('c', wafers, None, [0])
assert result[1][0]['mean'] == 16 and result[0]['c']['ucl'][0] == 28 and result[0]['c']['lcl'][0] == 4
case('nist-c', 'c', {'counts': wafers}, {}, result)

# NIST 6.3.3.2: P chart of 30 wafers of 50 chips. Published: center .2313, UCL .4102, LCL .0524.
fractions = monitor('MONITOR-6_3_3_2.DAT')
defectives = [round(f * 50) for f in fractions]
assert len(defectives) == 30 and sum(defectives) == 347
result = attribute_chart('p', defectives, [50] * 30, [0])
assert round(result[1][0]['mean'], 4) == 0.2313 and round(result[0]['p']['ucl'][0], 4) == 0.4102 and round(result[0]['p']['lcl'][0], 4) == 0.0524
case('nist-p', 'p', {'counts': defectives, 'size': 50}, {}, result)
case('nist-np', 'np', {'counts': defectives, 'size': 50}, {}, attribute_chart('np', defectives, [50] * 30, [0]))

# NIST 6.3.2.2: individuals chart of flow rates. Published with d2 = 1.128 (the table's 3 decimals):
# mean 50.81, average moving range 1.8778, UCL 55.8041, LCL 45.8159. With d2 = 2/sqrt(pi) exactly the
# limits move by 0.0017, which is all the published 4 decimals can tell apart.
flow = [49.6, 47.6, 49.9, 51.3, 47.8, 51.2, 52.6, 52.4, 53.6, 52.1]
result = individuals_chart(flow, [0])
assert abs(result[1][0]['mean'] - 50.81) < 1e-9
assert abs(result[1][0]['sigma'] * d2(2) - 1.8778) < 5e-5
assert abs(result[0]['i']['ucl'][0] - 55.8041) < 0.002 and abs(result[0]['i']['lcl'][0] - 45.8159) < 0.002
case('nist-flow', 'i-mr', {'values': flow}, {}, result)

# Subgroups of 5: Xbar-R, Xbar-S and the Xbar chart with the pooled standard deviation. With equal
# sizes the limits must match the textbook constants (NIST e-Handbook 6.3.2.1 for n = 5: A2 = 0.577,
# D3 = 0, D4 = 2.115 (2.114 to 3 decimals elsewhere); A3 = 1.427, B3 = 0, B4 = 2.089).
equal = [[round(v, 2) for v in rng.normal(25, 0.4, 5)] for _ in range(25)]
equal[17][2] = 26.9  # a point beyond the Xbar chart's upper limit
flat = [v for g in equal for v in g]
r_result = subgroup_chart(equal, [0], 'rbar')
rbar = sum(max(g) - min(g) for g in equal) / 25
grand = sum(flat) / len(flat)
assert abs(r_result[0]['xbar']['ucl'][0] - (grand + 0.577 * rbar)) < 0.0005 * rbar + 1e-9
assert abs(r_result[0]['r']['ucl'][0] - 2.1145 * rbar) < 0.0006 * rbar
s_result = subgroup_chart(equal, [0], 'sbar')
sbar = sum(float(np.std(g, ddof=1)) for g in equal) / 25
assert abs(s_result[0]['xbar']['ucl'][0] - (grand + 1.427 * sbar)) < 0.0005 * sbar + 1e-9
assert abs(s_result[0]['s']['ucl'][0] - 2.089 * sbar) < 0.0005 * sbar
case('equal-xbar-r', 'xbar-r', {'values': flat, 'size': 5}, {'sigma': 'rbar'}, r_result)
case('equal-xbar-s', 'xbar-s', {'values': flat, 'size': 5}, {'sigma': 'sbar'}, s_result)
case('equal-xbar-pooled', 'xbar', {'values': flat, 'size': 5}, {'sigma': 'pooled'}, subgroup_chart(equal, [0], 'pooled'))

# Unequal subgroups marked by an ID column, with missing values (one subgroup left with 1 value, which
# has no range or standard deviation). Each method on its own chart.
sizes = [4, 6, 5, 3, 5, 7, 2, 5, 4, 6, 5, 5, 3, 6, 4, 5, 5, 6, 4, 5]
unequal = [[round(v, 3) for v in rng.normal(12, 0.05, n)] for n in sizes]
unequal[3][1] = None
unequal[6][0] = None
unequal[11][4] = None
ids = [i + 1 for i, g in enumerate(unequal) for _ in g]
flat = [v for g in unequal for v in g]
for chart, method in (('xbar-r', 'rbar'), ('xbar-s', 'sbar'), ('xbar', 'pooled'), ('r', 'rbar'), ('s', 'sbar')):
    case(f'unequal-{chart}', chart, {'values': flat, 'ids': ids}, {'sigma': method}, subgroup_chart(unequal, [0], method))

# Subgroups across rows of columns, with stages and historical values for the first stage only.
rows = [[round(v, 1) for v in rng.normal(100, 2, 4)] for _ in range(24)]
phase = ['Before'] * 12 + ['After'] * 12
case(
    'rows-stages-historical',
    'xbar-r',
    {'rows': rows, 'stage': phase},
    {'sigma': 'rbar', 'mean': [100, None], 'sd': [2, None]},
    subgroup_chart(rows, [0, 12], 'rbar', mean=[100, None], sigma=[2, None]),
)

# I-MR with stages, a missing value and one historical σ for every stage.
values = [round(v, 2) for v in rng.normal(5, 0.3, 40)]
values[7] = None
values[25] += 1.5
stage = ['A'] * 20 + ['B'] * 20
case('i-mr-stages', 'i-mr', {'values': values, 'stage': stage}, {}, individuals_chart(values, [0, 20]))
case('i-mr-historical', 'i-mr', {'values': values}, {'mean': [5], 'sd': [0.3]}, individuals_chart(values, [0], mean=[5], sigma=[0.3]))

# U chart with varying sizes and a missing count; P chart with varying sizes and a historical p.
units = [int(n) for n in rng.integers(8, 20, 25)]
defects = [int(c) for c in rng.poisson(units * np.full(25, 1.6))]
defects[9] = None
case('u-varying', 'u', {'counts': defects, 'sizes': units}, {}, attribute_chart('u', defects, units, [0]))
inspected = [int(n) for n in rng.integers(80, 160, 25)]
rejects = [int(c) for c in rng.binomial(inspected, 0.04)]
case('p-varying-historical', 'p', {'counts': rejects, 'sizes': inspected}, {'mean': [0.03]}, attribute_chart('p', rejects, inspected, [0], rate=[0.03]))
case('np-varying', 'np', {'counts': rejects, 'sizes': inspected}, {}, attribute_chart('np', rejects, inspected, [0]))

json.dump(
    {
        'constants': {str(n): {'d2': a, 'd3': b, 'c4': c4(n)} for n, (a, b) in CONSTANTS.items()},
        'cases': cases,
    },
    sys.stdout,
    indent=1,
)
print()
