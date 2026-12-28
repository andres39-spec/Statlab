"""
Reference values for StatLab's Stat › Quality Tools › Gage study › Gage
linearity and bias and Type 1 gage study (crates/statlab-engine/src/gage_accuracy.rs).

Each case is worked out from the methods common quality software's help
documents, from their published sources (the AIAG MSA manual, 4th ed., for
the sample-range method), with mpmath at 40 significant digits:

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
  s_r = √(Σ(nᵢ − 1)sᵢ²/Σ(nᵢ − 1)), t = average/(s_r/√n) on Σ(nᵢ − 1). That
  is the "sd" method; the default, "range", is the AIAG manual's sample-range
  method: each reference's
  repeatability is its range over Duncan's d₂*(1, m) on Patnaik's degrees of
  freedom, and the average's R̄/d₂*(g, m) on Patnaik's ν for g ranges of m
  (the pooled standard deviation when the references were read unequally). With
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

The worked examples: StatLab's own height gauge on five setting masters
(each read twelve times, process variation 1.5 mm), every number of which is
worked out again in doubles with SciPy by both methods; StatLab's Learn
article on gage linearity and bias,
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
import json, math, sys
from pathlib import Path
from fractions import Fraction
import mpmath as mp
import numpy as np
from scipy import integrate, special, stats
from scipy.stats import norm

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


def d2_quad(m):
    return integrate.quad(lambda x: 1 - norm.cdf(x) ** m - norm.sf(x) ** m, -np.inf, np.inf, epsabs=1e-14, epsrel=1e-14, limit=400)[0]


def d3_quad(m, d2):
    f = lambda w, x: 1 - norm.cdf(x + w) ** m - norm.sf(x) ** m + (norm.cdf(x + w) - norm.cdf(x)) ** m
    ew2 = 2 * integrate.dblquad(f, -13, 13, 0, 26, epsabs=1e-13, epsrel=1e-13)[0]
    return math.sqrt(ew2 - d2 * d2)


CONSTANTS = {}


def constants(m):
    if m not in CONSTANTS:
        d2 = d2_quad(m)
        CONSTANTS[m] = (mp.mpf(d2), mp.mpf(d3_quad(m, d2)))
    return CONSTANTS[m]


def d2_star(g, m):
    """Duncan's d₂* by Patnaik's approximation, d₂ itself past 20 ranges (as the MSA manual)."""
    d2, d3 = constants(m)
    return d2 if g > 20 else mp.sqrt(d2 ** 2 + d3 ** 2 / g)


def patnaik(g, m):
    """ν with (E[χ_ν]/√ν)² = d₂²/(d₂² + d₃²/g)."""
    d2, d3 = constants(m)
    target = d2 ** 2 / (d2 ** 2 + d3 ** 2 / g)
    e2 = lambda nu: 2 / nu * mp.exp(2 * (mp.loggamma((nu + 1) / 2) - mp.loggamma(nu / 2)))
    guess = 1 / (2 * (1 - target))
    return mp.findroot(lambda nu: mp.log(e2(nu)) - mp.log(target), (guess * 0.9, guess * 1.1), solver='anderson')


def linearity(references, readings, variation=None, method='range', band_points=21):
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
    if sse <= (8 * mp.mpf(sys.float_info.epsilon)) ** 2 * syy:
        sse = mp.mpf(0)  # on a line, to the doubles' rounding, as the engine reads it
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
    pooled_ss, pooled_df, ranges, counts = mp.mpf(0), 0, [], set()
    for r in sorted(set(references)):
        biases = [yi for xi, yi in zip(x, y) if xi == mp.mpf(r)]
        m = len(biases)
        counts.add(m)
        avg = mean(biases)
        level = {'reference': number(r), 'n': m, 'bias': number(avg), 'sd': None, 'df': None, 't': None, 'p': None,
                 'percentBias': number(100 * abs(avg) / variation) if variation else None}
        if m >= 2:
            ss = mp.fsum((bi - avg) ** 2 for bi in biases)
            pooled_ss += ss
            pooled_df += m - 1
            ranges.append(max(biases) - min(biases))
            if method == 'range':
                sd, nu = ranges[-1] / d2_star(1, m), patnaik(1, m)
            else:
                sd, nu = mp.sqrt(ss / (m - 1)), m - 1
            level['sd'], level['df'] = number(sd), number(nu)
            if sd > 0:
                t = avg / (sd / mp.sqrt(m))
                level['t'], level['p'] = number(t), number(t_two_sided(t, nu))
        levels.append(level)
    average = {'bias': number(ybar), 'method': 'sd', 'sd': None, 'df': pooled_df, 't': None, 'p': None,
               'percentBias': number(100 * abs(ybar) / variation) if variation else None}
    estimate = None
    if method == 'range' and len(counts) == 1 and min(counts) >= 2:
        m = min(counts)
        average['method'] = 'range'
        estimate = (mp.fsum(ranges) / len(ranges) / d2_star(len(ranges), m), patnaik(len(ranges), m))
    elif pooled_df > 0:
        estimate = (mp.sqrt(pooled_ss / pooled_df), pooled_df)
    if estimate is not None:
        sr, nu = estimate
        average['sd'], average['df'] = number(sr), number(nu)
        if sr > 0:
            t = ybar / (sr / mp.sqrt(n))
            average['t'], average['p'] = number(t), number(t_two_sided(t, nu))
    q = t_quantile(mp.mpf('0.975'), df)
    lo, hi = min(x), max(x)
    band = []
    for k in range(band_points):
        xk = lo + (hi - lo) * k / (band_points - 1)
        fitted = a + b * xk
        half = q * s * mp.sqrt(1 / mp.mpf(n) + (xk - xbar) ** 2 / sxx)
        band.append({'reference': number(xk), 'fit': number(fitted), 'lower': number(fitted - half), 'upper': number(fitted + half)})
    out = {'n': n, 'method': method, 'fit': fit, 'levels': levels, 'average': average, 'band': band,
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


def linearity_case(name, references, readings, variation=None, method='range'):
    expected = linearity(references, readings, variation, method)
    LINEARITY.append({'name': name, 'input': {'references': references, 'readings': readings, 'variation': variation, 'method': method},
                      'expected': expected})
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
foils = linearity_case('The Learn article: a coating gauge on five foils', refs, reads, 24, method='sd')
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
linearity_case('The coating foils by the standard deviation, without a process variation', refs, reads, method='sd')

# StatLab's own height gauge on five setting masters (10 to 50 mm), each read twelve times, process
# variation 1.5 mm, by the sample-range method, worked out again in doubles: the line by SciPy's
# linregress, d₂ and d₃ of twelve against control-charts.json's (mpmath's own quadrature),
# Patnaik's ν from SciPy's log-gamma, each level's t tail by SciPy's t distribution; and by the
# standard deviation method, each level by SciPy's 1-sample t test.
MASTERS = {10: [10.013, 10.005, 10.022, 10.012, 10.018, 10.01, 10.008, 10.011, 10.018, 10.007, 10.008, 10.007],
           20: [20.001, 19.993, 20.011, 20.003, 20.005, 20.002, 19.991, 20.006, 20.007, 20.005, 19.998, 20.008],
           30: [29.999, 29.996, 29.999, 29.991, 29.99, 29.99, 29.983, 29.987, 30.0, 29.993, 29.997, 29.997],
           40: [39.988, 39.964, 39.977, 39.995, 39.978, 39.987, 39.991, 39.978, 39.981, 39.978, 39.986, 39.976],
           50: [49.982, 49.964, 49.97, 49.982, 49.981, 49.965, 49.981, 49.977, 49.978, 49.968, 49.984, 49.962]}
master_refs = [r for r, vs in MASTERS.items() for _ in vs]
master_reads = [v for vs in MASTERS.values() for v in vs]
masters = linearity_case('A height gauge on five setting masters by the sample range', master_refs, master_reads, 1.5)
by_sd = linearity_case('A height gauge on five setting masters by the standard deviation', master_refs, master_reads, 1.5, method='sd')
biases = [float(Fraction(repr(v)) - r) for r, v in zip(master_refs, master_reads)]
line = stats.linregress(master_refs, biases)
f = masters['fit']
assert abs(f['slope'] / line.slope - 1) < 1e-9 and abs(f['intercept'] / line.intercept - 1) < 1e-9, f
assert abs(f['seSlope'] / line.stderr - 1) < 1e-9 and abs(f['seIntercept'] / line.intercept_stderr - 1) < 1e-9, f
assert abs(f['pSlope'] / line.pvalue - 1) < 1e-8 and abs(f['rSquared'] - line.rvalue ** 2) < 1e-12, f
assert abs(masters['linearity'] - 1.5 * abs(line.slope)) < 1e-12 and abs(masters['percentLinearity'] - 100 * abs(line.slope)) < 1e-10
CHARTS = json.loads((Path(__file__).resolve().parents[2] / 'src/analyses/references/control-charts.json').read_text())['constants']['12']
d2, d3 = constants(12)
assert abs(float(d2) - CHARTS['d2']) < 1e-12 and abs(float(d3) - CHARTS['d3']) < 1e-12, (d2, d3, CHARTS)
for r, level, sd_level in zip(MASTERS, masters['levels'], by_sd['levels']):
    own = [float(Fraction(repr(v)) - r) for v in MASTERS[r]]
    nu = level['df']
    target = CHARTS['d2'] ** 2 / (CHARTS['d2'] ** 2 + CHARTS['d3'] ** 2)
    assert abs(2 / nu * math.exp(2 * (special.gammaln((nu + 1) / 2) - special.gammaln(nu / 2))) - target) < 1e-12, nu
    sd = (max(own) - min(own)) / math.sqrt(CHARTS['d2'] ** 2 + CHARTS['d3'] ** 2)
    t = np.mean(own) / (sd / math.sqrt(12))
    assert abs(level['bias'] - np.mean(own)) < 1e-15 and abs(level['sd'] / sd - 1) < 1e-11 and abs(level['t'] / t - 1) < 1e-11, level
    assert abs(level['p'] / (2 * stats.t.sf(abs(t), nu)) - 1) < 1e-8 and abs(level['percentBias'] - 100 * abs(np.mean(own)) / 1.5) < 1e-11
    check = stats.ttest_1samp(own, 0)
    assert abs(sd_level['t'] / check.statistic - 1) < 1e-11 and abs(sd_level['p'] / check.pvalue - 1) < 1e-8, sd_level
assert masters['average']['method'] == 'range' and abs(masters['average']['bias'] - np.mean(biases)) < 1e-15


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
linearity_case('Single readings at two references, by the standard deviation', [1, 2, 2, 3, 3, 3, 4],
               [1.01, 2.03, 1.99, 3.02, 3.04, 3.0, 4.05], 1, method='sd')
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
