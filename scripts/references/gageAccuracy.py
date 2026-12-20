"""
Reference values for StatLab's Stat › Quality Tools › Gage study › Gage
linearity and bias and Type 1 gage study (crates/statlab-engine/src/gage_accuracy.rs).

Each case is worked out from the methods Minitab 22.6's help describes, with
mpmath at 40 significant digits:

- Gage linearity and bias: reference parts of known value, each read several
  times. Each reading's bias is the reading less its part's reference value.
  The bias is regressed on the reference value by least squares over every
  reading: slope b = Σ(x − x̄)(y − ȳ)/Σ(x − x̄)², intercept a = ȳ − b·x̄, with
  s² = Σ(y − a − bx)²/(n − 2), SE(b) = s/√Sxx and SE(a) = s·√(1/n + x̄²/Sxx),
  each tested against 0 by Student's t on n − 2 degrees of freedom, and
  R² = 1 − SSE/Syy. The 95% confidence band of the line is
  a + bx ± t(0.975, n − 2)·s·√(1/n + (x − x̄)²/Sxx). Each reference value's
  average bias is tested against 0 by a 1-sample t test on that reference's
  own readings, t = average/(sᵢ/√nᵢ) on nᵢ − 1 degrees of freedom; the
  average bias of every reading by the pooled repeatability, the readings'
  standard deviation about their own reference's mean,
  s_r = √(Σ(nᵢ − 1)sᵢ²/Σ(nᵢ − 1)), t = average/(s_r/√n) on Σ(nᵢ − 1). With
  a process variation PV (6 times the process's standard deviation):
  linearity = |b|·PV, %linearity = 100|b|, and each %bias = 100|bias|/PV.
- Type 1 gage study: one reference part of value x_m read n times, with a
  tolerance T (the upper less the lower specification limit, or its width),
  a share K of it (20% by default) and a spread of L standard deviations
  (6 by default): Cg = (K/100·T)/(L·s), Cgk = (K/200·T − |x̄ − x_m|)/(L/2·s),
  %Var(repeatability) = K/Cg and %Var(repeatability and bias) = K/Cgk; the
  bias x̄ − x_m tested against 0 by a 1-sample t test on n − 1 degrees of
  freedom; the reference lines x_m ± K/200·T; and the resolution, when
  given, as a percentage of T.

The published examples: StatLab's Learn article on gage linearity and bias,
a coating gauge read six times on each of five reference foils, whose
regression, biases, t values, band and %linearity are checked against the
digits it prints; and its article on the type 1 gage study, an air gauge
read 30 times on a setting master, whose mean, s, Cg, Cgk, t and %Var are
checked the same way, with its other formulas (L = 4, K = 15%).

The output is src/analyses/references/gage-accuracy.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/gageAccuracy.py > src/analyses/references/gage-accuracy.json
"""
import json, sys
from fractions import Fraction
import mpmath as mp
import numpy as np

mp.mp.dps = 40


def written_difference(a, b):
    """a - b worked in decimal from the values as written (their repr), rounded once to a double:
    the bias the engine starts from, so 24.981 - 24.98 is 0.001 as on paper."""
    return mp.mpf(float(Fraction(repr(float(a))) - Fraction(repr(float(b)))))


def number(x):
    if x is None:
        return None
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def mean(xs):
    return mp.fsum(xs) / len(xs)


def t_two_sided(t, df):
    """P(|T| > |t|) on df degrees of freedom."""
    t = mp.mpf(t)
    return mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True)


def t_quantile(p, df):
    """The t value with P(T ≤ t) = p, by solving the two-sided tail."""
    tail = 2 * (1 - mp.mpf(p))
    return mp.findroot(lambda t: t_two_sided(t, df) - tail, mp.mpf(2))


def linearity(references, readings, variation=None, band_points=21):
    x = [mp.mpf(r) for r in references]
    y = [written_difference(v, r) for r, v in zip(references, readings)]
    n = len(x)
    xbar, ybar = mean(x), mean(y)
    sxx = mp.fsum((xi - xbar) ** 2 for xi in x)
    sxy = mp.fsum((xi - xbar) * (yi - ybar) for xi, yi in zip(x, y))
    syy = mp.fsum((yi - ybar) ** 2 for yi in y)
    b = sxy / sxx
    a = ybar - b * xbar
    sse = mp.fsum((yi - a - b * xi) ** 2 for xi, yi in zip(x, y))
    df = n - 2
    s = mp.sqrt(sse / df)
    se_b = s / mp.sqrt(sxx)
    se_a = s * mp.sqrt(1 / mp.mpf(n) + xbar ** 2 / sxx)
    fit = {
        'intercept': number(a), 'slope': number(b), 'seIntercept': number(se_a), 'seSlope': number(se_b),
        'tIntercept': number(a / se_a) if se_a > 0 else None, 'tSlope': number(b / se_b) if se_b > 0 else None,
        'pIntercept': number(t_two_sided(a / se_a, df)) if se_a > 0 else None,
        'pSlope': number(t_two_sided(b / se_b, df)) if se_b > 0 else None,
        's': number(s), 'rSquared': number(1 - sse / syy) if syy > 0 else None, 'df': df,
    }
    levels = []
    pooled_ss, pooled_df = mp.mpf(0), 0
    for r in sorted(set(references)):
        biases = [yi for xi, yi in zip(x, y) if xi == mp.mpf(r)]
        m = len(biases)
        avg = mean(biases)
        level = {'reference': number(r), 'n': m, 'bias': number(avg), 'sd': None, 't': None, 'p': None,
                 'percentBias': number(100 * abs(avg) / variation) if variation else None}
        if m >= 2:
            ss = mp.fsum((bi - avg) ** 2 for bi in biases)
            pooled_ss += ss
            pooled_df += m - 1
            sd = mp.sqrt(ss / (m - 1))
            level['sd'] = number(sd)
            if sd > 0:
                t = avg / (sd / mp.sqrt(m))
                level['t'], level['p'] = number(t), number(t_two_sided(t, m - 1))
        levels.append(level)
    average = {'bias': number(ybar), 'sd': None, 'df': pooled_df, 't': None, 'p': None,
               'percentBias': number(100 * abs(ybar) / variation) if variation else None}
    if pooled_df > 0:
        sr = mp.sqrt(pooled_ss / pooled_df)
        average['sd'] = number(sr)
        if sr > 0:
            t = ybar / (sr / mp.sqrt(n))
            average['t'], average['p'] = number(t), number(t_two_sided(t, pooled_df))
    q = t_quantile(mp.mpf('0.975'), df)
    lo, hi = min(x), max(x)
    band = []
    for k in range(band_points):
        xk = lo + (hi - lo) * k / (band_points - 1)
        fitted = a + b * xk
        half = q * s * mp.sqrt(1 / mp.mpf(n) + (xk - xbar) ** 2 / sxx)
        band.append({'reference': number(xk), 'fit': number(fitted), 'lower': number(fitted - half), 'upper': number(fitted + half)})
    out = {'n': n, 'fit': fit, 'levels': levels, 'average': average, 'band': band,
           'linearity': number(abs(b) * variation) if variation else None,
           'percentLinearity': number(100 * abs(b)) if variation else None}
    return out


def type1(values, reference, tolerance, percent=20, multiplier=6, resolution=None):
    d = [written_difference(x, reference) for x in values]
    n = len(d)
    bias = mean(d)
    s = mp.sqrt(mp.fsum((x - bias) ** 2 for x in d) / (n - 1))
    xbar = mp.mpf(reference) + bias
    T, K, L = mp.mpf(tolerance), mp.mpf(percent), mp.mpf(multiplier)
    out = {'n': n, 'mean': number(xbar), 'sd': number(s), 'bias': number(bias), 'df': n - 1,
           't': None, 'p': None, 'cg': None, 'cgk': None, 'percentRepeatability': None, 'percentRepeatabilityBias': None,
           'lower': number(mp.mpf(reference) - K / 200 * T), 'upper': number(mp.mpf(reference) + K / 200 * T),
           'min': number(min(values)), 'max': number(max(values)),
           'percentResolution': number(100 * mp.mpf(resolution) / T) if resolution else None}
    if s > 0:
        t = bias / (s / mp.sqrt(n))
        cg = K / 100 * T / (L * s)
        cgk = (K / 200 * T - abs(bias)) / (L / 2 * s)
        out.update({'t': number(t), 'p': number(t_two_sided(t, n - 1)), 'cg': number(cg), 'cgk': number(cgk),
                    'percentRepeatability': number(K / cg), 'percentRepeatabilityBias': number(K / cgk) if cgk > 0 else None})
    return out


def printed(value, shown, places):
    return abs(value - shown) <= 10 ** -places / 2 * (1 + 1e-9)


LINEARITY = []
TYPE1 = []


def linearity_case(name, references, readings, variation=None):
    expected = linearity(references, readings, variation)
    LINEARITY.append({'name': name, 'input': {'references': references, 'readings': readings, 'variation': variation}, 'expected': expected})
    return expected


def type1_case(name, values, reference, tolerance, percent=20, multiplier=6, resolution=None):
    expected = type1(values, reference, tolerance, percent, multiplier, resolution)
    TYPE1.append({'name': name, 'input': {'values': values, 'reference': reference, 'tolerance': tolerance, 'percent': percent,
                                          'multiplier': multiplier, 'resolution': resolution}, 'expected': expected})
    return expected


# The Learn article's coating foils: five references, six readings each.
FOILS = {20: [20.8, 18.5, 20.0, 19.5, 19.6, 19.7], 40: [39.2, 40.1, 39.8, 41.9, 40.3, 40.0], 60: [60.5, 60.3, 60.1, 60.4, 60.8, 60.5],
         80: [81.5, 80.9, 81.0, 81.8, 81.3, 80.7], 100: [101.3, 101.7, 102.4, 101.3, 101.3, 101.9]}
refs = [r for r, vs in FOILS.items() for _ in vs]
reads = [v for vs in FOILS.values() for v in vs]
foils = linearity_case('The Learn article: a coating gauge on five foils', refs, reads, 24)
f = foils['fit']
assert printed(f['intercept'], -0.838, 3) and printed(f['seIntercept'], 0.247, 3) and printed(f['tIntercept'], -3.39, 2)
assert printed(f['pIntercept'], 0.002, 3)
assert printed(f['slope'], 0.02458, 5) and printed(f['seSlope'], 0.00373, 5) and printed(f['tSlope'], 6.60, 2) and f['pSlope'] < 0.001
assert printed(f['s'], 0.577, 3) and printed(100 * f['rSquared'], 60.9, 1)
for level, (bias, sd, t, p) in zip(foils['levels'], [(-0.317, 0.747, -1.04, 0.35), (0.217, 0.906, 0.59, 0.58), (0.433, 0.234, 4.54, 0.006),
                                                   (1.200, 0.410, 7.17, None), (1.650, 0.446, 9.06, None)]):
    assert printed(level['bias'], bias, 3) and printed(level['sd'], sd, 3) and printed(level['t'], t, 2), level
    assert (p is None and level['p'] < 0.001) or printed(level['p'], p, 3 if p < 0.01 else 2), level
assert printed(foils['average']['bias'], 0.637, 3)
assert printed(foils['linearity'], 0.59, 2) and printed(foils['percentLinearity'], 2.5, 1)
assert printed(foils['average']['percentBias'], 2.7, 1)
# The band: −0.72 to 0.03 at 20 µm, −0.12 to 0.41 at 40, 0.42 to 0.85 at 60, 1.25 to 1.99 at 100.
band = {round(p['reference'], 9): p for p in foils['band']}
for at, lo, hi in [(20, -0.72, 0.03), (40, -0.12, 0.41), (60, 0.42, 0.85), (100, 1.25, 1.99)]:
    assert printed(band[at]['lower'], lo, 2) and printed(band[at]['upper'], hi, 2), (at, band[at])

linearity_case('No process variation', refs, reads)


def made_up(seed, references, per, slope, offset, sd, decimals, centre=0):
    rng = np.random.default_rng(seed)
    rs, vs = [], []
    for r in references:
        for _ in range(per if isinstance(per, int) else per[references.index(r)]):
            rs.append(r + centre)
            vs.append(round(r + centre + offset + slope * r + sd * float(rng.standard_normal()), decimals))
    return rs, vs


for name, args, variation in [
    ('A flat gauge with a constant offset', (11, [2, 4, 6, 8, 10], 12, 0.0, 0.05, 0.02, 3), 0.6),
    ('A gauge reading low at the top', (12, [10, 20, 30, 40, 50, 60], 8, -0.004, 0.02, 0.05, 2), 3),
    ('A true gauge: no bias, no slope', (13, [1, 2, 3, 4, 5], 10, 0.0, 0.0, 0.01, 3), None),
    ('Unequal readings per reference', (14, [5, 10, 15, 20], [3, 7, 2, 5], 0.01, -0.1, 0.08, 2), 2),
    ('Two references only', (15, [100, 200], 6, 0.001, 0.0, 0.1, 1), 10),
    ('References a billion off', (16, [1, 2, 3, 4, 5], 6, 0.002, 0.01, 0.003, 3), 0.5),
]:
    seed, rlist, per, slope, offset, sd, decimals = args
    centre = 1e9 if 'billion' in name else 0
    rs, vs = made_up(seed, rlist, per, slope, offset, sd, decimals, centre)
    linearity_case(name, rs, vs, variation)
# One reading at some references: no SD or test there.
linearity_case('Single readings at two references', [1, 2, 2, 3, 3, 3, 4], [1.01, 2.03, 1.99, 3.02, 3.04, 3.0, 4.05], 1)
# Readings that equal their references: no bias anywhere, no scatter.
linearity_case('Readings exactly on a line', [1, 1, 2, 2, 3, 3], [1.1, 1.3, 2.2, 2.4, 3.3, 3.5], None)

# The Learn article's air gauge: 30 readings of a 25.0020 mm master, T = 0.040 mm.
AIR = [25.0035, 25.0030, 25.0030, 25.0010, 25.0045, 25.0040, 25.0030, 25.0040, 25.0035, 25.0030,
       25.0040, 25.0030, 25.0030, 25.0025, 25.0035, 25.0030, 25.0035, 25.0025, 25.0035, 25.0025,
       25.0040, 25.0035, 25.0035, 25.0035, 25.0025, 25.0040, 25.0050, 25.0020, 25.0020, 25.0020]
air = type1_case('The Learn article: an air gauge on its setting master', AIR, 25.0020, 0.040, resolution=0.0005)
assert printed(air['mean'], 25.00318, 5) and printed(air['sd'], 0.000835, 6) and printed(air['bias'], 0.00118, 5)
assert printed(air['cg'], 1.60, 2) and printed(air['cgk'], 1.12, 2) and printed(air['t'], 7.76, 2) and air['p'] < 0.001
assert printed(air['percentRepeatability'], 12.5, 1) and printed(air['percentRepeatabilityBias'], 17.8, 1)
assert printed(air['percentResolution'], 1.25, 2)
air4 = type1_case('The air gauge with a spread of 4 standard deviations', AIR, 25.0020, 0.040, multiplier=4)
assert printed(air4['cg'], 2.39, 2) and printed(air4['cgk'], 1.69, 2)
air15 = type1_case('The air gauge with 15% of the tolerance', AIR, 25.0020, 0.040, percent=15)
assert printed(air15['cg'], 1.20, 2) and printed(air15['cgk'], 0.72, 2)

rng = np.random.default_rng(20261221)
for name, n, ref, offset, sd, tol, decimals, extra in [
    ('A gauge reading low', 50, 12.5, -0.004, 0.002, 0.1, 4, {}),
    ('A gauge on target', 25, 100.0, 0.0, 0.05, 4.0, 2, {'resolution': 0.01}),
    ('A gauge too coarse for its tolerance', 30, 5.0, 0.01, 0.03, 0.2, 2, {'resolution': 0.02}),
    ('Bias larger than its share: Cgk below 0', 40, 50.0, 0.3, 0.05, 2.0, 3, {}),
    ('Ten readings', 10, 1.0, 0.0005, 0.001, 0.05, 4, {'percent': 10, 'multiplier': 5.15}),
    ('Readings a billion off', 30, 1e9 + 0.5, 0.0001, 0.0004, 0.02, 4, {}),
]:
    values = [round(ref + offset + sd * float(rng.standard_normal()), decimals) for _ in range(n)]
    type1_case(name, values, ref, tol, **extra)
type1_case('No scatter at all', [3.2] * 12, 3.2, 0.5)

json.dump({'linearity': LINEARITY, 'type1': TYPE1}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
