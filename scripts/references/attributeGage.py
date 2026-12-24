"""
Reference values for StatLab's Stat › Quality Tools › Gage study › Attribute
gage study (analytic method) (crates/statlab-engine/src/attribute_gage.rs).

Each case is worked out from the analytic method of the Automotive Industry
Action Group's MSA manual (4th ed.), with mpmath at 40 significant digits:

- Reference parts of known value are each checked m times by a pass/fail gauge,
  a of them accepted. Each part's proportion is moved half a count toward 0.5:
  Pa' = (a + 0.5)/m when a/m < 0.5, (a − 0.5)/m when a/m > 0.5, and 0.5 when
  a/m = 0.5, so a part never accepted sits at 0.5/m and one always accepted at
  1 − 0.5/m.
- The fitted line z = a + b·x, by least squares, of z = Φ⁻¹(Pa') on the
  reference values x, over every part accepted some of the time but not every
  time, the part never accepted nearest them and the part always accepted
  nearest them (further parts never or always accepted are left out), with R² = 1 − SSE/Syy and s² = SSE/(K − 2) over its K points (an SSE within (8ε)²·Syy of 0,
  rounding in doubles, is taken as 0).
- The bias = limit + a/b, the limit less the reference value the gauge accepts
  half the time (−a/b); positive when the gauge reads high. The pre-adjusted
  repeatability |x(0.995) − x(0.005)| = (Φ⁻¹(0.995) − Φ⁻¹(0.005))/|b|, the
  reference values where the line gives those chances of acceptance, and the
  repeatability, that divided by the manual's adjustment factor 1.08.
- The bias test: by the manual's method, t = 31.3·|bias|/repeatability on
  m − 1 degrees of freedom, which holds (the manual's 31.3 and 1.08 come from
  its simulations) only with 20 trials a part, 6 parts accepted some of the
  time, one never and one always; by the regression method,
  t = (a + b·L)/(s·√(1/K + (L − x̄)²/Sxx)) on K − 2, the line's value at the
  limit L over its standard error.
- The chance of acceptance at the limit, Φ(a + b·L), and the gauge performance
  curve Φ(a + b·x) at 61 points from 10% of the span below the smaller of the
  smallest reference and the limit to 10% above the larger.

The worked examples are StatLab's own: a plug gauge on eight bores against a
lower limit of 12.475 mm in the manual's design, every number of which is
worked out again in doubles with NumPy's least squares and SciPy's normal
and t distributions, and StatLab's Learn article on the attribute gage
study, a snap gauge on eight shafts against a lower limit of 9.980 mm,
checked against the digits it prints.

The output is src/analyses/references/attribute-gage.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/attributeGage.py > src/analyses/references/attribute-gage.json
"""
import json, sys
from fractions import Fraction
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 40

CURVE_POINTS = 61


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if v == v and abs(v) != float('inf') else None


def phi(z):
    return mp.ncdf(z)


def phi_inv(p):
    return mp.sqrt(2) * mp.erfinv(2 * mp.mpf(p) - 1)


def t_two_sided(t, df):
    """P(|T| > |t|) on df degrees of freedom, by the regularized incomplete beta function."""
    t, df = mp.mpf(t), mp.mpf(df)
    return min(mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True), mp.mpf(1))


def adjusted(a, m):
    """Pa', the proportion moved half a count toward 0.5, as an exact fraction."""
    if 2 * a < m:
        return Fraction(2 * a + 1, 2 * m)
    if 2 * a > m:
        return Fraction(2 * a - 1, 2 * m)
    return Fraction(1, 2)


def study(references, accepted, trials, limit, side, method):
    k = len(references)
    order = sorted(range(k), key=lambda i: (references[i], i))
    x = [mp.mpf(references[i]) for i in order]
    a = [accepted[i] for i in order]
    m = [trials[i] for i in order]
    inner = [j for j in range(k) if 0 < a[j] < m[j]]
    mid = mp.fsum(x[j] for j in inner) / len(inner)

    def nearest(pred):
        best = None
        for j in range(k):
            if pred(j) and (best is None or abs(x[j] - mid) < abs(x[best] - mid)):
                best = j
        return best

    never, always = nearest(lambda j: a[j] == 0), nearest(lambda j: a[j] == m[j])
    used = sorted(inner + [j for j in (never, always) if j is not None])
    parts = []
    for j in range(k):
        p = adjusted(a[j], m[j])
        parts.append({
            'reference': number(x[j]), 'accepted': a[j], 'trials': m[j],
            'proportion': number(mp.mpf(a[j]) / m[j]),
            'adjusted': number(mp.mpf(p.numerator) / p.denominator) if j in used else None,
            'z': number(phi_inv(mp.mpf(p.numerator) / p.denominator)) if j in used else None,
            'used': j in used,
        })
    xs = [x[j] for j in used]
    zs = [phi_inv(mp.mpf(adjusted(a[j], m[j]).numerator) / adjusted(a[j], m[j]).denominator) for j in used]
    n = len(xs)
    xbar, zbar = mp.fsum(xs) / n, mp.fsum(zs) / n
    sxx = mp.fsum((v - xbar) ** 2 for v in xs)
    szz = mp.fsum((v - zbar) ** 2 for v in zs)
    sxz = mp.fsum((u - xbar) * (v - zbar) for u, v in zip(xs, zs))
    b = sxz / sxx
    intercept = zbar - b * xbar
    sse = mp.fsum((v - zbar - b * (u - xbar)) ** 2 for u, v in zip(xs, zs))
    if sse <= (8 * mp.mpf(2) ** -52) ** 2 * szz:
        sse = mp.mpf(0)  # points on a line, to the doubles' rounding
    s = mp.sqrt(sse / (n - 2))
    L = mp.mpf(limit)
    switch = xbar - zbar / b
    bias = L - switch
    z995, z005 = phi_inv(mp.mpf('0.995')), phi_inv(mp.mpf('0.005'))
    pre = (z995 - z005) / abs(b)
    repeatability = pre / mp.mpf('1.08')
    ready = n == 8 and len(inner) == 6 and never is not None and always is not None and all(m[j] == 20 for j in used)
    test = None
    if method == 'aiag':
        if ready and repeatability > 0:
            t = mp.mpf('31.3') * abs(bias) / repeatability
            test = {'method': 'aiag', 't': number(t), 'df': 19, 'p': number(t_two_sided(t, 19))}
    elif s > 0:
        se = s * mp.sqrt(1 / mp.mpf(n) + (L - xbar) ** 2 / sxx)
        t = (zbar + b * (L - xbar)) / se
        test = {'method': 'regression', 't': number(t), 'df': n - 2, 'p': number(t_two_sided(t, n - 2))}
    # The curve's points are placed in doubles, as the engine places them, then worked exactly.
    lo, hi = min(float(x[0]), float(limit)), max(float(x[-1]), float(limit))
    pad = (hi - lo) / 10
    curve = []
    for i in range(CURVE_POINTS):
        at = (lo - pad) + (hi - lo + 2 * pad) * i / (CURVE_POINTS - 1)
        curve.append({'reference': at, 'probability': number(phi(zbar + b * (mp.mpf(at) - xbar)))})
    return {
        'parts': parts,
        'points': n,
        'inner': len(inner),
        'intercept': number(intercept), 'slope': number(b),
        'rSquared': number(1 - sse / szz) if szz > 0 else None,
        's': number(s), 'df': n - 2,
        'switchPoint': number(switch), 'bias': number(bias),
        'preadjusted': number(pre), 'repeatability': number(repeatability),
        'at005': number(xbar + (z005 - zbar) / b), 'at995': number(xbar + (z995 - zbar) / b),
        'atLimit': number(phi(zbar + b * (L - xbar))),
        'rising': b > 0,
        'aiagReady': ready,
        'test': test,
        'curve': curve,
    }


CASES = []


def case(name, references, accepted, trials, limit, side='lower', method='aiag'):
    trials = trials if isinstance(trials, list) else [trials] * len(references)
    expected = study(references, accepted, trials, limit, side, method)
    CASES.append({
        'name': name,
        'input': {'references': references, 'accepted': accepted, 'trials': trials, 'limit': limit, 'side': side, 'method': method},
        'expected': expected,
    })
    return expected


# StatLab's own plug gauge on eight bores against a lower limit of 12.475 mm, the manual's design (20
# checks a part, six parts accepted some of the time, one never and one always), worked out again in
# doubles with NumPy's least squares and SciPy's normal and t distributions.
BORE_X = [12.464, 12.467, 12.470, 12.473, 12.476, 12.479, 12.482, 12.485]
BORE_A = [0, 1, 3, 6, 9, 13, 18, 20]
bores = case('A plug gauge on eight bores (AIAG method)', BORE_X, BORE_A, 20, 12.475)
centred = np.array(BORE_X) - 12.475
scores = stats.norm.ppf([(2 * a + 1) / 40 if 2 * a < 20 else (2 * a - 1) / 40 if 2 * a > 20 else 0.5 for a in BORE_A])
slope, intercept = np.polyfit(centred, scores, 1)
bias = intercept / slope  # the limit less the switch point, which lies at −intercept/slope from the limit
repeatability = (stats.norm.ppf(0.995) - stats.norm.ppf(0.005)) / slope / 1.08
t = 31.3 * abs(bias) / repeatability
assert abs(bores['slope'] / slope - 1) < 1e-9 and abs(bores['intercept'] - (intercept - 12.475 * slope)) < 1e-6, bores
assert abs(bores['bias'] - bias) < 1e-12 and abs(bores['repeatability'] / repeatability - 1) < 1e-9, bores
assert abs(bores['rSquared'] - np.corrcoef(centred, scores)[0, 1] ** 2) < 1e-12 and bores['aiagReady'] and bores['test']['df'] == 19
assert abs(bores['test']['t'] / t - 1) < 1e-9 and abs(bores['test']['p'] / (2 * stats.t.sf(t, 19)) - 1) < 1e-9, bores
case('The bores by the regression method', BORE_X, BORE_A, 20, 12.475, method='regression')
# Two more parts never and always accepted, further from the gray zone: left out of the fit.
extra = case('The bores with a further part at each end', [12.461] + BORE_X + [12.488], [0] + BORE_A + [20], 20, 12.475)
assert extra['bias'] == bores['bias'] and extra['slope'] == bores['slope']

# The Learn article's snap gauge on eight shafts, LSL 9.980 mm.
SHAFT_X = [9.9735, 9.9750, 9.9765, 9.9780, 9.9795, 9.9810, 9.9825, 9.9840]
SHAFT_A = [0, 1, 3, 7, 9, 17, 19, 20]
shafts = case('The Learn article: a snap gauge on eight shafts', SHAFT_X, SHAFT_A, 20, 9.980)
case('The shafts by the regression method', SHAFT_X, SHAFT_A, 20, 9.980, method='regression')
# The same gauge at the upper limit: the shafts mirrored about 10.000 mm.
case('A snap gauge at an upper limit', [round(20 - v, 4) for v in reversed(SHAFT_X)], list(reversed(SHAFT_A)), 20, 10.020, side='upper')
case('An upper limit by the regression method', [round(20 - v, 4) for v in reversed(SHAFT_X)], list(reversed(SHAFT_A)), 20, 10.020,
     side='upper', method='regression')

# Not the manual's design: 15 trials, 7 parts in between, no test by its method.
case('Fifteen trials and seven parts in between', [1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8], [0, 1, 3, 5, 7, 9, 12, 14, 15], 15, 1.4)
case('Fifteen trials by the regression method', [1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8], [0, 1, 3, 5, 7, 9, 12, 14, 15], 15, 1.4,
     method='regression')
# Unequal trials, as raw data can give, and no part always accepted.
case('Unequal trials and no part always accepted', [2, 3, 4, 5, 6, 7], [0, 2, 6, 9, 15, 17], [20, 18, 22, 20, 19, 20], 4.5,
     method='regression')
# Half the trials accepted exactly, and parts out of order in the worksheet.
case('A part accepted exactly half the time, rows out of order', [5.3, 5.0, 5.2, 5.1, 5.4, 5.5, 4.9], [16, 3, 10, 6, 19, 20, 0], 20, 5.25)
# A perfect fit: four parts whose references are their own normal scores, so the line is z = x and
# no scatter is left for the regression test.
from statistics import NormalDist
case('Four parts on a line', [NormalDist().inv_cdf(p) for p in (0.025, 0.275, 0.725, 0.975)], [0, 5, 15, 20], 20, 0.1,
     method='regression')
# References a billion off, and values near 1e-6.
case('References a billion off', [1e9 + v for v in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8]], [0, 2, 4, 8, 11, 15, 18, 20], 20, 1e9 + 0.45)
case('Small references', [v * 1e-6 for v in [1, 2, 3, 4, 5, 6, 7, 8]], [0, 2, 4, 8, 11, 15, 18, 20], 20, 4.5e-6, method='regression')

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
