"""
Reference values for StatLab's capability analyses (crates/statlab-engine/src/capability.rs): Stat › Quality
Tools › Capability analysis › Normal and the capability summary.

Every number is worked out again here, plainly and value by value, separately from the engine's
script:

- σ within subgroups by the pooled standard deviation (divided by c4(d + 1) with unbiasing on),
  Rbar (weights d2²/d3²) or Sbar (weights c4²/(1 − c4²), or the plain mean of the subgroup standard
  deviations with unbiasing off); for single values by the average moving range over d2(2), the
  median moving range over d4(2) = √2·Φ⁻¹(0.75), or the square root of half the mean squared
  successive difference over c4' = E[√MSSD]/σ, which is worked out exactly here by integrating the
  quadratic form's Laplace transform with mpmath, and checked against a seeded simulation; these
  are the formulas common quality software's help documents, where c4' is often tabulated only
  to about 3 decimals, and StatLab uses the exact value;
- σ overall as the sample standard deviation;
- Cp, CPL, CPU, Cpk, Pp, PPL, PPU, Ppk and Cpm (with Σ(x − T)²/N) for a tolerance of K σ;
- the observed and expected parts per million out of specification, and benchmark Z values;
- the usual confidence intervals: chi-square for Cp, Pp and Cpm (with
  ν = N(1 + a²)²/(1 + 2a²)), the normal approximation of Bissell (1990) for Cpk and Ppk, with ν
  set by the method that estimated σ;
- the capability summary's control charts (Rbar for subgroups of up to 8, Sbar above, the average
  moving range for single values), its last 25 subgroups and its Anderson-Darling test.

The cases include the piston-ring diameters of Montgomery, Introduction to Statistical Quality
Control (6th ed., Table 6.3, 25 subgroups of 5), held to his Example 6.1's x̄̄, R̄ and control
limits (within a unit of the last decimal he prints, since he works from x̄̄ and R̄ rounded), and,
with LSL 73.95, USL 74.05 and target 74, to every index, parts per million and the
Anderson-Darling statistic worked out again in doubles by NumPy and SciPy. NIST/SEMATECH
e-Handbook section 6.1.6 gives Cp, Cpk, CPU and CPL for USL 20, LSL 8, mean 16 and σ 2.

The output is src/analyses/references/capability.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/capability.py > src/analyses/references/capability.json
"""
import json, math, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
# d2 and d3 by adaptive quadrature, from scripts/references/controlCharts.py.
CONSTANTS = json.loads((ROOT / 'src/analyses/references/control-charts.json').read_text())['constants']


def d2(n):
    return CONSTANTS[str(n)]['d2']


def d3(n):
    return CONSTANTS[str(n)]['d3']


def c4(n):
    return float(mp.sqrt(mp.mpf(2) / (n - 1)) * mp.gamma(mp.mpf(n) / 2) / mp.gamma(mp.mpf(n - 1) / 2))


D4_2 = float(mp.sqrt(2) * mp.sqrt(2) * mp.erfinv(mp.mpf(0.5)))  # √2·Φ⁻¹(0.75) = 0.953873…
# d4(2) is the median of |x₁ − x₂|/σ, √2 times the half-normal's median.
assert abs(D4_2 - math.sqrt(2) * stats.halfnorm.median()) < 1e-15


def c4_mssd(lengths):
    """E[√MSSD]/σ for runs of consecutive values of these lengths, MSSD = ½Σd²/m over the m
    successive differences inside the runs. ½Σd²/m is a quadratic form in independent standard
    normals with eigenvalues (1 − cos(πk/L))/m, k = 1…L − 1, for each run of length L, and
    E[√Q] = (1/(2√π)) ∫ (1 − E[e^(−tQ)]) t^(−3/2) dt."""
    m = sum(L - 1 for L in lengths)
    lam = [(1 - mp.cos(mp.pi * k / L)) / m for L in lengths for k in range(1, L)]
    f = lambda t: (1 - mp.fprod([(1 + 2 * t * l) ** mp.mpf(-0.5) for l in lam])) * t ** mp.mpf(-1.5)
    return float(mp.quad(f, [0, mp.mpf('0.01'), 1, 10, 100, mp.inf]) / (2 * mp.sqrt(mp.pi)))


assert abs(c4_mssd([2]) - math.sqrt(2 / math.pi)) < 1e-15
# E[√MSSD]/σ by a seeded simulation of 10⁶ runs of 3 and of 10 values, within four standard errors.
for N in (3, 10):
    draws = np.random.default_rng(20261223 + N).standard_normal((10**6, N))
    root = np.sqrt(0.5 * np.mean(np.diff(draws, axis=1) ** 2, axis=1))
    assert abs(c4_mssd([N]) - root.mean()) < 4 * root.std(ddof=1) / 1e3, N

# f(n) for the degrees of freedom of Sbar, as common quality software's help tabulates it.
SBAR_F = {2: 0.88, 3: 0.92, 4: 0.94, 5: 0.95, 6: 0.96, 7: 0.96, 8: 0.97, 9: 0.97}


def sbar_f(n):
    if n in SBAR_F:
        return SBAR_F[n]
    return 0.98 if n <= 17 else 0.99 if n <= 64 else 1.0


def clean(group):
    return [v for v in group if v is not None]


def sd(values):
    m = sum(values) / len(values)
    return math.sqrt(sum((v - m) ** 2 for v in values) / (len(values) - 1))


def within_sigma(subgroups, method, unbiased):
    """σ within and its degrees of freedom."""
    groups = [g for g in (clean(g) for g in subgroups) if len(g) >= 2]
    if groups:
        k = len(groups)
        mean_n = sum(len(g) for g in groups) / k
        if method == 'rbar':
            f = [d2(len(g)) ** 2 / d3(len(g)) ** 2 for g in groups]
            sigma = sum(fi * (max(g) - min(g)) / d2(len(g)) for fi, g in zip(f, groups)) / sum(f)
            return sigma, 0.9 * k * (mean_n - 1)
        if method == 'sbar':
            if unbiased:
                h = [c4(len(g)) ** 2 / (1 - c4(len(g)) ** 2) for g in groups]
                sigma = sum(hi * sd(g) / c4(len(g)) for hi, g in zip(h, groups)) / sum(h)
            else:
                sigma = sum(sd(g) for g in groups) / k
            return sigma, sbar_f(round(mean_n)) * k * (mean_n - 1)
        dof = sum(len(g) - 1 for g in groups)
        pooled = math.sqrt(sum(sum((v - sum(g) / len(g)) ** 2 for v in g) for g in groups) / dof)
        return (pooled / c4(dof + 1) if unbiased else pooled), dof
    # Single values, in order: moving ranges of 2 need both values; a missing value breaks the run.
    values = [g[0] if g else None for g in subgroups]
    ranges = [abs(b - a) for a, b in zip(values, values[1:]) if a is not None and b is not None]
    if method == 'mssd':
        runs, run = [], 0
        for v in values + [None]:
            if v is None:
                if run:
                    runs.append(run)
                run = 0
            else:
                run += 1
        root = math.sqrt(sum(r * r for r in ranges) / (2 * len(ranges)))
        return (root / c4_mssd([r for r in runs if r >= 2]) if unbiased else root), len(ranges)
    if method == 'median-mr':
        return float(np.median(ranges)) / D4_2, len(ranges)
    return sum(ranges) / len(ranges) / d2(2), len(ranges)


def norm_tail_ppm(z):
    """10⁶·P(Z > z)."""
    return float(1e6 * mp.ncdf(-z))


def capability(subgroups, lsl=None, usl=None, target=None, within='pooled', unbiased=True, mean=None, sigma=None, K=6, level=None, sides='two'):
    values = [v for g in subgroups for v in g if v is not None]
    N = len(values)
    total = sum(len(g) for g in subgroups)
    xbar = sum(values) / N
    individuals = all(len(clean(g)) <= 1 for g in subgroups)
    method = within if within in (('average-mr', 'median-mr', 'mssd') if individuals else ('pooled', 'rbar', 'sbar')) else ('average-mr' if individuals else 'pooled')
    sw, nu = within_sigma(subgroups, method, unbiased)
    if sigma is not None:
        sw = sigma
    so = sd(values)
    mu = xbar if mean is None else mean
    half = K / 2

    def indices(s, prefix):
        lower = (mu - lsl) / (half * s) if lsl is not None else None
        upper = (usl - mu) / (half * s) if usl is not None else None
        spread = (usl - lsl) / (K * s) if lsl is not None and usl is not None else None
        k = min(x for x in (lower, upper) if x is not None)
        names = ('Cp', 'CPL', 'CPU', 'Cpk') if prefix == 'C' else ('Pp', 'PPL', 'PPU', 'Ppk')
        return dict(zip(names, (spread, lower, upper, k)))

    out = {'N': N, 'N*': total - N, 'mean': xbar, 'individuals': individuals, 'method': method}
    out['sigma'] = {'within': sw, 'overall': so}
    out['dof'] = {'within': nu, 'overall': N - 1}
    idx = {**indices(sw, 'C'), **indices(so, 'P')}
    cpm = None
    if target is not None:
        tau = math.sqrt(sum((v - target) ** 2 for v in values) / N)
        sides_t = [d for d in ((target - lsl) if lsl is not None else None, (usl - target) if usl is not None else None) if d is not None]
        cpm = min(sides_t) / (half * tau)
    idx['Cpm'] = cpm
    out['indices'] = idx

    ppm = {}
    for key, s in (('within', sw), ('overall', so)):
        below = norm_tail_ppm((mu - lsl) / s) if lsl is not None else None
        above = norm_tail_ppm((usl - mu) / s) if usl is not None else None
        ppm[key] = {'below': below, 'above': above, 'total': (below or 0) + (above or 0)}
    ppm['observed'] = {
        'below': 1e6 * sum(v < lsl for v in values) / N if lsl is not None else None,
        'above': 1e6 * sum(v > usl for v in values) / N if usl is not None else None,
    }
    ppm['observed']['total'] = (ppm['observed']['below'] or 0) + (ppm['observed']['above'] or 0)
    out['ppm'] = ppm

    z = {}
    for key, s in (('within', sw), ('overall', so)):
        p = ppm[key]['total'] / 1e6
        z[key] = {
            'bench': float(-mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)),
            'lsl': (mu - lsl) / s if lsl is not None else None,
            'usl': (usl - mu) / s if usl is not None else None,
        }
    out['z'] = z

    if level is not None:
        alpha = 1 - level
        a = alpha / 2 if sides == 'two' else alpha
        chi = lambda q, v: float(stats.chi2.ppf(q, v))
        zq = float(stats.norm.ppf(1 - a))

        def spread_ci(value, v):
            if value is None:
                return None
            return [value * math.sqrt(chi(a, v) / v), value * math.sqrt(chi(1 - a, v) / v) if sides == 'two' else None]

        def k_ci(value, v):
            e = zq * math.sqrt(1 / (half**2 * N) + value**2 / (2 * v))
            return [value - e, value + e if sides == 'two' else None]

        ci = {
            'Cp': spread_ci(idx['Cp'], nu) if sigma is None else None,
            'Cpk': k_ci(idx['Cpk'], nu) if sigma is None else None,
            'Pp': spread_ci(idx['Pp'], N - 1),
            'Ppk': k_ci(idx['Ppk'], N - 1),
            'Cpm': None,
        }
        if cpm is not None:
            aa = (xbar - target) / so
            ci['Cpm'] = spread_ci(cpm, N * (1 + aa**2) ** 2 / (1 + 2 * aa**2))
        out['intervals'] = ci
    return out


def summary_charts(subgroups):
    """The capability summary's two control charts: center lines and limits per point."""
    groups = [clean(g) for g in subgroups]
    if all(len(g) <= 1 for g in groups):
        x = [g[0] if g else None for g in groups]
        data = [v for v in x if v is not None]
        mr = [None] + [abs(b - a) if a is not None and b is not None else None for a, b in zip(x, x[1:])]
        mrs = [r for r in mr if r is not None]
        mu, s = sum(data) / len(data), sum(mrs) / len(mrs) / d2(2)
        return {
            'kind': 'i-mr',
            'i': {'values': x, 'center': mu, 'ucl': mu + 3 * s, 'lcl': mu - 3 * s},
            'mr': {'values': mr, 'center': d2(2) * s, 'ucl': (d2(2) + 3 * d3(2)) * s, 'lcl': max(0, (d2(2) - 3 * d3(2)) * s)},
        }
    largest = max(len(g) for g in groups)
    method = 'rbar' if largest <= 8 else 'sbar'
    s = within_sigma(subgroups, method, True)[0]
    mu = sum(v for g in groups for v in g) / sum(len(g) for g in groups)
    out = {'kind': 'xbar-r' if method == 'rbar' else 'xbar-s', 'xbar': {'values': [], 'ucl': [], 'lcl': [], 'center': mu}}
    spread = 'r' if method == 'rbar' else 's'
    out[spread] = {'values': [], 'center': [], 'ucl': [], 'lcl': []}
    for g in groups:
        n = len(g)
        out['xbar']['values'].append(sum(g) / n if n else None)
        out['xbar']['ucl'].append(mu + 3 * s / math.sqrt(n) if n else None)
        out['xbar']['lcl'].append(mu - 3 * s / math.sqrt(n) if n else None)
        if n >= 2 and spread == 'r':
            p = (max(g) - min(g), d2(n) * s, (d2(n) + 3 * d3(n)) * s, max(0, (d2(n) - 3 * d3(n)) * s))
        elif n >= 2:
            c = c4(n)
            p = (sd(g), c * s, (c + 3 * math.sqrt(1 - c * c)) * s, max(0, (c - 3 * math.sqrt(1 - c * c)) * s))
        else:
            p = (None, None, None, None)
        for key, value in zip(('values', 'center', 'ucl', 'lcl'), p):
            out[spread][key].append(value)
    return out


def anderson_darling(values):
    x = np.sort(np.array(values, dtype=float))
    n = x.size
    mean, s = float(np.mean(x)), float(np.std(x, ddof=1))
    # A² = −n − Σ(2i − 1)(ln F(xᵢ) + ln(1 − F(xₙ₊₁₋ᵢ)))/n, with mpmath's normal CDF.
    F = [mp.ncdf((v - mean) / s) for v in x]
    a2 = float(-n - sum((2 * i + 1) * (mp.log(F[i]) + mp.log(1 - F[n - 1 - i])) for i in range(n)) / n)
    # D'Agostino and Stephens (1986), table 4.9, as Stat › Basic Statistics › Normality test.
    a = a2 * (1 + 0.75 / n + 2.25 / n**2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a**2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a**2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a**2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a**2)
    return {'A2': a2, 'P': p, 'mean': mean, 'sd': s}


cases = []


def case(name, data, settings, summary=False):
    """data: {"values": [...], "size": n} or {"values": [...], "ids": [...]} or {"rows": [[...]]}."""
    if 'rows' in data:
        subgroups = data['rows']
    elif 'ids' in data:
        subgroups = []
        for i, (v, g) in enumerate(zip(data['values'], data['ids'])):
            if i == 0 or g != data['ids'][i - 1]:
                subgroups.append([])
            subgroups[-1].append(v)
    else:
        n = data.get('size', 1)
        subgroups = [data['values'][i : i + n] for i in range(0, len(data['values']), n)]
    args = {
        'lsl': settings.get('lsl'),
        'usl': settings.get('usl'),
        'target': settings.get('target'),
        'within': settings.get('within', 'pooled'),
        'unbiased': settings.get('unbiased', True),
        'mean': settings.get('mean'),
        'sigma': settings.get('sigma'),
        'K': settings.get('K', 6),
        'level': settings.get('level'),
        'sides': settings.get('sides', 'two'),
    }
    result = capability(subgroups, **args)
    entry = {'name': name, 'data': data, 'settings': settings, 'result': result}
    if summary:
        values = [v for g in subgroups for v in g if v is not None]
        entry['summary'] = {
            'charts': summary_charts(subgroups),
            'normality': anderson_darling(values),
            'last': {'start': max(0, len(subgroups) - 25), 'subgroups': [clean(g) for g in subgroups[-25:]]},
        }
    cases.append(entry)
    return entry


def near(value, printed, decimals):
    return abs(value - printed) <= 0.5 * 10**-decimals + 1e-12


# ——— Montgomery's piston rings (Introduction to Statistical Quality Control, 6th ed., Table 6.3) ———
PISTON = """74.030 74.002 74.019 73.992 74.008
73.995 73.992 74.001 74.011 74.004
73.988 74.024 74.021 74.005 74.002
74.002 73.996 73.993 74.015 74.009
73.992 74.007 74.015 73.989 74.014
74.009 73.994 73.997 73.985 73.993
73.995 74.006 73.994 74.000 74.005
73.985 74.003 73.993 74.015 73.988
74.008 73.995 74.009 74.005 74.004
73.998 74.000 73.990 74.007 73.995
73.994 73.998 73.994 73.995 73.990
74.004 74.000 74.007 74.000 73.996
73.983 74.002 73.998 73.997 74.012
74.006 73.967 73.994 74.000 73.984
74.012 74.014 73.998 73.999 74.007
74.000 73.984 74.005 73.998 73.996
73.994 74.012 73.986 74.005 74.007
74.006 74.010 74.018 74.003 74.000
73.984 74.002 74.003 74.005 73.997
74.000 74.010 74.013 74.020 74.003
73.982 74.001 74.015 74.005 73.996
74.004 73.999 73.990 74.006 74.009
74.010 73.989 73.990 74.009 74.014
74.015 74.008 73.993 74.000 74.010
73.982 73.984 73.995 74.017 74.013"""
piston = [float(v) for line in PISTON.splitlines() for v in line.split()]
assert len(piston) == 125
SPEC = {'lsl': 73.95, 'usl': 74.05, 'target': 74}
r = case('piston', {'values': piston, 'size': 5}, SPEC, summary=True)
res, summ = r['result'], r['summary']
# Montgomery's Example 6.1: x̄̄ = 74.001, R̄ = 0.023, the Xbar chart's limits 74.014 and 73.988
# and the R chart's upper limit 0.049, each within a unit of the last decimal he prints.
charts = summ['charts']
assert charts['kind'] == 'xbar-r' and res['N'] == 125
assert abs(charts['xbar']['center'] - 74.001) < 0.001 and abs(charts['r']['center'][0] - 0.023) < 0.001
assert abs(charts['xbar']['ucl'][0] - 74.014) < 0.001 and abs(charts['xbar']['lcl'][0] - 73.988) < 0.001
assert abs(charts['r']['ucl'][0] - 0.049) < 0.001 and charts['r']['lcl'][0] == 0
# Everything again in doubles, by NumPy and SciPy: the subgroups' means and ranges, σ overall and
# pooled within (unbiased by c4 of 101), every index, the expected parts per million and A².
groups = np.array(piston).reshape(25, 5)
means, ranges = groups.mean(axis=1), np.ptp(groups, axis=1)
grand, rbar = float(np.mean(piston)), float(ranges.mean())
a2 = 3 / (d2(5) * math.sqrt(5))
assert abs(charts['xbar']['center'] - grand) < 1e-12 and abs(charts['r']['center'][0] - rbar) < 1e-12
assert abs(charts['xbar']['ucl'][0] - (grand + a2 * rbar)) < 1e-12 and abs(charts['r']['ucl'][0] - (1 + 3 * d3(5) / d2(5)) * rbar) < 1e-12
overall = float(np.std(piston, ddof=1))
within = math.sqrt(float(np.mean(groups.var(axis=1, ddof=1)))) / c4(101)
close = lambda value, against: abs(value - against) <= 1e-10 * abs(against)
assert close(res['mean'], grand) and close(res['sigma']['overall'], overall) and close(res['sigma']['within'], within)
lsl, usl, target = 73.95, 74.05, 74
for key, value in {'Pp': (usl - lsl) / (6 * overall), 'PPL': (grand - lsl) / (3 * overall), 'PPU': (usl - grand) / (3 * overall),
                   'Ppk': min(grand - lsl, usl - grand) / (3 * overall), 'Cp': (usl - lsl) / (6 * within),
                   'CPL': (grand - lsl) / (3 * within), 'CPU': (usl - grand) / (3 * within), 'Cpk': min(grand - lsl, usl - grand) / (3 * within),
                   'Cpm': (usl - lsl) / (6 * math.sqrt(float(np.mean((np.array(piston) - target) ** 2))))}.items():
    assert close(res['indices'][key], value), key
for key, sigma in (('overall', overall), ('within', within)):
    below, above = 1e6 * stats.norm.cdf((lsl - grand) / sigma), 1e6 * stats.norm.sf((usl - grand) / sigma)
    assert abs(res['ppm'][key]['below'] - below) < 1e-8 * below and abs(res['ppm'][key]['above'] - above) < 1e-8 * above, key
assert res['ppm']['observed'] == {'below': 0, 'above': 0, 'total': 0}
assert abs(summ['normality']['A2'] - stats.anderson(piston, 'norm', method='interpolate').statistic) < 1e-10

# The same data with every subgroup method, unbiasing on and off, and confidence intervals.
case('piston-rbar', {'values': piston, 'size': 5}, {**SPEC, 'within': 'rbar', 'level': 0.95})
case('piston-sbar', {'values': piston, 'size': 5}, {**SPEC, 'within': 'sbar', 'level': 0.95})
case('piston-sbar-biased', {'values': piston, 'size': 5}, {**SPEC, 'within': 'sbar', 'unbiased': False})
case('piston-pooled-biased', {'values': piston, 'size': 5}, {**SPEC, 'unbiased': False})
r = case('piston-pooled-ci', {'values': piston, 'size': 5}, {**SPEC, 'level': 0.95})
# Bissell's interval for Cpk by hand: 1.6192 ± 1.96·√(1/(9·125) + 1.6192²/(2·100)).
cpk, nu = r['result']['indices']['Cpk'], r['result']['dof']['within']
assert nu == 100 and abs(r['result']['intervals']['Cpk'][0] - (cpk - 1.959964 * math.sqrt(1 / 1125 + cpk**2 / 200))) < 1e-5
case('piston-lower-90', {'values': piston, 'size': 5}, {**SPEC, 'level': 0.90, 'sides': 'lower'})
# The same subgroups across rows of 5 columns.
case('piston-rows', {'rows': [piston[i : i + 5] for i in range(0, 125, 5)]}, SPEC)

# ——— NIST/SEMATECH e-Handbook 6.1.6: USL 20, LSL 8, mean 16, σ 2 ———
# Given as a known mean and σ, which replace the estimates: Cp 1.0, Cpk 0.6667, CPU 0.6667, CPL 1.3333.
rng = np.random.default_rng(20261203)
nist_data = [round(float(v), 2) for v in rng.normal(16, 2, 40)]
r = case('nist-6.1.6', {'values': nist_data, 'size': 1}, {'lsl': 8, 'usl': 20, 'mean': 16, 'sigma': 2})
assert r['result']['indices']['Cp'] == 1.0 and near(r['result']['indices']['Cpk'], 0.6667, 4)
assert near(r['result']['indices']['CPU'], 0.6667, 4) and near(r['result']['indices']['CPL'], 1.3333, 4)

# ——— The Learn articles' examples ———
VALVE = [8.011, 8.007, 8.012, 7.995, 8.017, 8.010, 8.016, 8.010, 8.009, 8.014, 8.016, 8.009, 8.010, 8.015, 8.005,
         7.996, 8.008, 8.001, 7.993, 8.000, 8.003, 7.998, 7.996, 8.006, 8.012, 8.004, 8.001, 8.008, 8.010, 8.003]
case('valve-pins', {'values': VALVE, 'size': 5}, {'lsl': 7.97, 'usl': 8.03, 'target': 8, 'level': 0.95}, summary=True)
FILL = [499.9, 499.4, 500.4, 501.0, 501.6, 500.7, 500.1, 499.9, 501.3, 502.1, 500.8, 499.5, 499.7, 502.0, 500.8,
        499.0, 500.5, 499.6, 500.0, 500.2, 500.0, 501.1, 500.5, 500.1, 501.0, 501.3, 499.1, 500.4, 499.7, 500.4]
r = case('fill-volume', {'values': FILL, 'size': 1}, {'lsl': 497, 'usl': 505}, summary=True)
res = r['result']
assert res['individuals'] and res['method'] == 'average-mr'
assert near(res['sigma']['within'] * d2(2), 0.900, 3) and near(res['sigma']['within'], 0.798, 3) and near(res['sigma']['overall'], 0.794, 3)
for key, value in {'Cp': 1.67, 'Cpk': 1.42, 'Pp': 1.68, 'Ppk': 1.43}.items():
    assert near(res['indices'][key], value, 2), key
assert round(res['ppm']['within']['total']) == 10 and round(res['ppm']['overall']['total']) == 9
assert near(r['summary']['normality']['A2'], 0.186, 3) and near(r['summary']['normality']['P'], 0.90, 2)
assert r['summary']['charts']['kind'] == 'i-mr'
case('fill-median-mr', {'values': FILL, 'size': 1}, {'lsl': 497, 'usl': 505, 'within': 'median-mr', 'level': 0.95})
case('fill-mssd', {'values': FILL, 'size': 1}, {'lsl': 497, 'usl': 505, 'within': 'mssd', 'level': 0.95})
case('fill-mssd-biased', {'values': FILL, 'size': 1}, {'lsl': 497, 'usl': 505, 'within': 'mssd', 'unbiased': False})

# ——— Unequal subgroups marked by an ID column, with missing values ———
sizes = [4, 6, 5, 3, 5, 7, 2, 5, 4, 6, 5, 5, 3, 6, 4, 5, 5, 6, 4, 5, 6, 5, 4, 5, 5, 3, 6]
unequal = [[round(float(v), 3) for v in rng.normal(12.02, 0.05, n)] for n in sizes]
unequal[3][1] = None
unequal[6][0] = None  # leaves a subgroup of 1, which has no range or standard deviation
unequal[11][4] = None
ids = [i + 1 for i, g in enumerate(unequal) for _ in g]
flat = [v for g in unequal for v in g]
UNEQUAL_SPEC = {'lsl': 11.85, 'usl': 12.15, 'target': 12.0}
for method in ('pooled', 'rbar', 'sbar'):
    case(f'unequal-{method}', {'values': flat, 'ids': ids}, {**UNEQUAL_SPEC, 'within': method, 'level': 0.99}, summary=method == 'pooled')

# ——— One specification limit ———
runout = [round(abs(float(v)), 3) for v in rng.normal(0.02, 0.012, 50)]
r = case('usl-only-target', {'values': runout, 'size': 5}, {'usl': 0.08, 'target': 0.02, 'level': 0.95})
assert r['result']['indices']['Cp'] is None and r['result']['indices']['Cpk'] == r['result']['indices']['CPU']
strength = [round(float(v), 1) for v in rng.normal(420, 9, 60)]
r = case('lsl-only', {'values': strength, 'size': 4}, {'lsl': 395, 'level': 0.95}, summary=True)
assert r['result']['indices']['Cpm'] is None and r['result']['indices']['PPU'] is None

# ——— Values on and beyond the limits: a value equal to a limit is in specification ———
edge = [min(10.9, max(9.1, round(float(v), 1))) for v in rng.normal(10, 0.5, 48)]
edge[3], edge[10], edge[20], edge[30] = 9.0, 8.8, 11.0, 11.3
r = case('observed-ppm', {'values': edge, 'size': 4}, {'lsl': 9.0, 'usl': 11.0, 'target': 10.2, 'K': 8})
assert near(r['result']['ppm']['observed']['below'], 1e6 / 48, 6) and near(r['result']['ppm']['observed']['above'], 1e6 / 48, 6)

# ——— Single values with missing ones: moving ranges stop at a gap ———
gaps = [round(float(v), 2) for v in rng.normal(5, 0.2, 40)]
gaps[6] = None
gaps[7] = None
gaps[25] = None
for method in ('average-mr', 'median-mr', 'mssd'):
    case(f'gaps-{method}', {'values': gaps, 'size': 1}, {'lsl': 4.3, 'usl': 5.7, 'target': 5, 'within': method}, summary=method == 'average-mr')

# ——— A historical mean only; subgroups of 10, whose summary draws an S chart ———
case('historical-mean', {'values': piston, 'size': 5}, {**SPEC, 'mean': 74.0})
tens = [round(float(v), 2) for v in rng.normal(50, 1.5, 200)]
r = case('subgroups-of-10', {'values': tens, 'size': 10}, {'lsl': 45, 'usl': 56, 'target': 50}, summary=True)
assert r['summary']['charts']['kind'] == 'xbar-s'

json.dump({'cases': cases}, sys.stdout, indent=1)
print()
