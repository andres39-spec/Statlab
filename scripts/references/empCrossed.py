"""
Reference values for Stat › Quality Tools › Gage Study › EMP crossed
(crates/statlab-engine/src/emp.rs): Wheeler's evaluation of the measurement
process (EMP III, 2006) for a crossed study of a parts, k operators and n
trials, worked out by mpmath at 40 digits.

- The variance components by the ANOVA method (the part × operator
  interaction kept when its p-value is below α, else pooled into the error)
  or by Xbar and R (the MSA manual's d₂*), as scripts/references/gageRR.py
  works them out: test-retest error, operator, the interaction when kept,
  part, and each one's share of their total.
- The EMP statistics: σₑ, its degrees of freedom (the error's; for Xbar and R
  Patnaik's ν, the root of (E[χ_ν]/√ν)² = d₂²/(d₂² + d₃²/g) for g = ak ranges,
  which the manual's Appendix C rounds: its 1.98 for one range of three, its
  its 1.0 for one of two), the probable error Φ⁻¹(0.75)·σₑ, the intraclass correlations
  with their classes (0.8, 0.5, 0.2) and attenuations 1 − √ICC, and the bias
  and interaction impacts.
- The effective resolution: 0.1, 0.22 and 2.2 probable errors, the increment
  (one unit of the last decimal place in Python's shortest repr of any
  measurement, or the one given) and the power of ten between 0.22 and 2.2
  probable errors.
- The charts: ranges (or, from nine trials, standard deviations) with R̄, D₃R̄
  and D₄R̄ (B₃S̄ and B₄S̄); each part's average by operator about the grand
  average ± 3σ/√n; the analysis of main effects' limits ± h·σₑ·√((k − 1)/(kan))
  with h the analysis of means' exact critical value, the root of
  scripts/references/anomTests.py's own P(M > h) = α (Nelson's multivariate t
  by its Fourier integral, checked there against the plane's integral and
  Student's t); a solve takes a dozen evaluations of about a minute each, so
  each h solved is kept below to 22 digits and every run checks P(M > h) = α
  to 1e-15 at the kept value (--solve solves them again); and the analysis of mean ranges' limits √(k·B·mean(R̄ⱼ²)) with
  B the α/(2k) and 1 − α/(2k) points of Beta(ν/2, (k − 1)ν/2) (α/2 for two
  operators), ν Patnaik's for a ranges or a(n − 1) for standard deviations.

StatLab's own micrometer study (10 shafts, operators A, B and C, three
trials each) is worked out again in doubles: the two-way table by
statsmodels' `anova_lm`, and from it the variance components with their
shares, the probable error, the intraclass correlations with their classes
and the effective resolution; and it shows what it was drawn to show on the
charts: B's range on part 4 above the repeatability chart's limit, A's
average above the analysis of main effects' upper limit and C's below its
lower, and B's mean range above the analysis of mean ranges' upper limit.

The output is src/analyses/references/emp-crossed.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/empCrossed.py > src/analyses/references/emp-crossed.json
"""
import json, math, multiprocessing, os, sys
from decimal import Decimal
import mpmath as mp
import numpy as np
from scipy import integrate
from scipy.stats import norm
import pandas as pd
from statsmodels.formula.api import ols
from statsmodels.stats.anova import anova_lm

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import anomTests  # noqa: E402  the analysis of means' P(M > h), whose run waits behind its main guard

mp.mp.dps = 40


def check(condition, what):
    if not condition:
        raise SystemExit(f'check failed: {what}')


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
    d2, d3 = constants(m)
    return d2 if g > 20 else mp.sqrt(d2 ** 2 + d3 ** 2 / g)


def patnaik(g, m):
    """ν with (E[χ_ν]/√ν)² = d₂²/(d₂² + d₃²/g)."""
    d2, d3 = constants(m)
    target = d2 ** 2 / (d2 ** 2 + d3 ** 2 / g)
    e2 = lambda nu: 2 / nu * mp.exp(2 * (mp.loggamma((nu + 1) / 2) - mp.loggamma(nu / 2)))
    guess = 1 / (2 * (1 - target))
    return mp.findroot(lambda nu: mp.log(e2(nu)) - mp.log(target), (guess * 0.9, guess * 1.1), solver='anderson')


# The MSA manual's Appendix C: ν for one range of 2 is 1.0 and of 3 1.98.
check(abs(patnaik(1, 2) - 1) < 0.01 and abs(patnaik(1, 3) - mp.mpf('1.98')) < 0.01, 'Patnaik')


def c4(n):
    return mp.sqrt(mp.mpf(2) / (n - 1)) * mp.exp(mp.loggamma(mp.mpf(n) / 2) - mp.loggamma(mp.mpf(n - 1) / 2))


def number(x):
    if x is None:
        return None
    x = mp.mpf(x)
    # A value past the largest double (a sum of squares near 1e160) is missing, as the engine gives it.
    return None if mp.isnan(x) or mp.isinf(x) or abs(x) > sys.float_info.max else float(x)


def mean(xs):
    return mp.fsum(xs) / len(xs)


def f_sf(f, d1, d2):
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def row(source, df, ss, f=None, p=None):
    ms = ss / df if df > 0 and source != 'total' else None
    return {'source': source, 'DF': df, 'SS': number(ss), 'MS': number(ms), 'F': number(f), 'P': number(p)}


def t_isf(p, nu):
    """The t with P(T > t) = p."""
    guess = mp.mpf(norm.isf(float(p)))
    return mp.findroot(lambda t: mp.log(anomTests.t_sf(t, nu)) - mp.log(p), (guess, guess * 1.05), solver='secant')


# Each h solved once by solve_h below (python3 empCrossed.py --solve prints them) and kept to 22
# digits; every run checks that P(M > h) = α to 1e-15 at the kept value, one evaluation of
# anomTests.py's integral rather than the dozen a solve takes. A key missing here is solved.
H = {
    (0.05, 3, 24.0): '2.497287119713289884055',
    (0.05, 3, 54.696597517046364): '2.409120284483392391055',
    (0.05, 3, 78.0): '2.389260779610628912399',
    (0.01, 3, 78.0): '3.000893523381777100059',
    (0.05, 3, 143.0): '2.368370372074727743234',
    (0.05, 3, 23.0): '2.504336400910357277121',
    (0.05, 3, 112.05997832928233): '2.375258112082802451688',
    (0.05, 4, 39.0): '2.576004784958694837807',
    (0.05, 3, 15.0): '2.597470252465305941851',
    (0.05, 3, 32.91432297446018): '2.454092156090856355464',
}


def solve_h(alpha, k, nu):
    """Secant steps on ln P(M > h) − ln α from Šidák's bound, the first step along Šidák's own slope."""
    sidak = t_isf((1 - (1 - alpha) ** (mp.mpf(1) / k)) / 2, nu)
    gap = lambda h: mp.log(anomTests.anom_sf(h, k, nu)) - mp.log(alpha)
    bound = lambda h: mp.log(1 - (1 - 2 * anomTests.t_sf(h, nu)) ** k)
    x0, f0 = sidak, gap(sidak)
    x1 = x0 - f0 / mp.diff(bound, x0)
    for _ in range(12):
        f1 = gap(x1)
        x0, x1, f0 = x1, x1 - f1 * (x1 - x0) / (f1 - f0), f1
        if abs(x1 - x0) < mp.mpf('1e-17') * x1:
            return x1
    raise SystemExit(f'h for k = {k}, ν = {nu} did not settle')


def anom_h(job):
    """The h with P(M > h) = α for k levels on ν degrees of freedom."""
    alpha, k, nu = job
    mp.mp.dps = 20
    alpha, nu = mp.mpf(alpha), mp.mpf(nu)
    if k == 2:
        h = t_isf(alpha / 2, nu)
    else:
        h = mp.mpf(H[job]) if job in H and '--solve' not in sys.argv else solve_h(alpha, k, nu)
        check(abs(anomTests.anom_sf(h, k, nu) / alpha - 1) < mp.mpf('1e-15'), f'h {k} {nu}')
        if job not in H or '--solve' in sys.argv:
            print(f'    {job!r}: {mp.nstr(h, 22)!r},', file=sys.stderr, flush=True)
    mp.mp.dps = 40
    return float(h)


def beta_point(p, a, b, upper):
    """The x with I_x(a, b) = p, or 1 − I_x(a, b) = p."""
    f = (lambda x: mp.betainc(a, b, x, 1, regularized=True) - p) if upper else (lambda x: mp.betainc(a, b, 0, x, regularized=True) - p)
    lo, hi = mp.mpf(0), mp.mpf(1)
    for _ in range(150):
        mid = (lo + hi) / 2
        if (f(mid) > 0) != upper:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def increment_of(values):
    places = 0
    for v in values:
        exponent = Decimal(repr(abs(v))).normalize().as_tuple().exponent
        places = max(places, -exponent)
    return float(f'1e-{places}') if places > 0 else 1.0


def power_at_or_above(x):
    p = int(mp.ceil(mp.log10(x)))
    while mp.mpf(10) ** (p - 1) >= x:
        p -= 1
    while mp.mpf(10) ** p < x:
        p += 1
    return float(f'1e{p}')


def class_of(icc):
    return 1 if icc >= mp.mpf('0.8') else 2 if icc >= mp.mpf('0.5') else 3 if icc >= mp.mpf('0.2') else 4


def emp(cells, method='anova', alpha=0.05, decision=0.05, increment=None, h=None):
    """cells[part][operator] = the trials; h, the analysis of means' critical value, from anom_h."""
    a, k, n = len(cells), len(cells[0]), len(cells[0][0])
    raw = [y for part in cells for trials in part for y in trials]
    cells = [[[mp.mpf(y) for y in trials] for trials in part] for part in cells]
    everything = [y for part in cells for trials in part for y in trials]
    grand = mean(everything)
    part_means = [mean([y for trials in part for y in trials]) for part in cells]
    operator_means = [mean([y for part in cells for y in part[j]]) for j in range(k)]
    cell_means = [[mean(trials) for trials in part] for part in cells]
    out = {}
    if method == 'anova':
        ss_part = k * n * mp.fsum((m - grand) ** 2 for m in part_means)
        ss_operator = a * n * mp.fsum((m - grand) ** 2 for m in operator_means)
        ss_inter = n * mp.fsum((cell_means[i][j] - part_means[i] - operator_means[j] + grand) ** 2 for i in range(a) for j in range(k))
        ss_error = mp.fsum((y - cell_means[i][j]) ** 2 for i in range(a) for j in range(k) for y in cells[i][j])
        ss_total = mp.fsum((y - grand) ** 2 for y in everything)
        df_part, df_operator, df_inter, df_error, df_total = a - 1, k - 1, (a - 1) * (k - 1), a * k * (n - 1), a * k * n - 1
        ms_part, ms_operator, ms_inter, ms_error = ss_part / df_part, ss_operator / df_operator, ss_inter / df_inter, ss_error / df_error

        def test(ms, over, d1, d2):
            if over == 0:
                return None, None
            f = ms / over
            return f, f_sf(f, d1, d2)
        fp, pp = test(ms_part, ms_inter, df_part, df_inter)
        fo, po = test(ms_operator, ms_inter, df_operator, df_inter)
        fi, pi = test(ms_inter, ms_error, df_inter, df_error)
        out['anova'] = [row('part', df_part, ss_part, fp, pp), row('operator', df_operator, ss_operator, fo, po),
                        row('interaction', df_inter, ss_inter, fi, pi), row('repeatability', df_error, ss_error),
                        row('total', df_total, ss_total)]
        keep = pi is None or pi < alpha
        out['interaction'] = keep
        if keep:
            out['reduced'] = None
            repeat, df = ms_error, df_error
            operator = max(mp.mpf(0), (ms_operator - ms_inter) / (a * n))
            inter = max(mp.mpf(0), (ms_inter - ms_error) / n)
            part = max(mp.mpf(0), (ms_part - ms_inter) / (k * n))
        else:
            ss_pooled, df_pooled = ss_inter + ss_error, df_inter + df_error
            ms_pooled = ss_pooled / df_pooled
            fp, pp = test(ms_part, ms_pooled, df_part, df_pooled)
            fo, po = test(ms_operator, ms_pooled, df_operator, df_pooled)
            out['reduced'] = [row('part', df_part, ss_part, fp, pp), row('operator', df_operator, ss_operator, fo, po),
                              row('repeatability', df_pooled, ss_pooled), row('total', df_total, ss_total)]
            repeat, df = ms_pooled, df_pooled
            operator = max(mp.mpf(0), (ms_operator - ms_pooled) / (a * n))
            inter = None
            part = max(mp.mpf(0), (ms_part - ms_pooled) / (k * n))
        out['df'] = float(df)
    else:
        rbar = mean([max(cells[i][j]) - min(cells[i][j]) for i in range(a) for j in range(k)])
        sigma = rbar / d2_star(a * k, n)
        repeat = sigma ** 2
        operator = max(mp.mpf(0), ((max(operator_means) - min(operator_means)) / d2_star(1, k)) ** 2 - repeat / (a * n))
        part = ((max(part_means) - min(part_means)) / d2_star(1, a)) ** 2
        inter = None
        out['anova'] = None
        out['reduced'] = None
        out['interaction'] = False
        df = patnaik(a * k, n)
        out['df'] = number(df)
    total = repeat + operator + (inter or 0) + part
    sources = [('testRetest', repeat), ('operator', operator)] + ([('interaction', inter)] if inter is not None else []) + [('part', part), ('total', total)]
    out['components'] = [{'source': s, 'variance': number(v), 'percent': number(100 * v / total) if total > 0 else None, 'stdev': number(mp.sqrt(v))}
                         for s, v in sources]
    sigma_e = mp.sqrt(repeat)
    pe = mp.sqrt(2) * mp.erfinv(mp.mpf('0.5')) * sigma_e
    out['testRetest'] = number(sigma_e)
    out['probableError'] = number(pe)

    def icc(extra):
        whole = part + repeat + extra
        return part / whole if whole > 0 else None
    rows = []
    values = {}
    for kind, extra in [('noBias', 0), ('withBias', operator)] + ([('withInteraction', operator + inter)] if inter is not None else []):
        value = icc(extra)
        values[kind] = value
        if value is not None:
            rows.append({'kind': kind, 'value': number(value), 'class': class_of(value), 'attenuation': number(1 - mp.sqrt(value))})
    out['intraclass'] = rows
    out['biasImpact'] = number(values['noBias'] - values['withBias']) if values['noBias'] is not None else None
    out['interactionImpact'] = number(values['noBias'] - values['withInteraction']) if values.get('withInteraction') is not None else None
    given = increment is not None
    smallest = mp.mpf('0.22') * pe
    out['resolution'] = {
        'lower': number(mp.mpf('0.1') * pe),
        'smallest': number(smallest),
        'increment': float(increment) if given else increment_of(raw),
        'given': given,
        'largest': number(mp.mpf('2.2') * pe),
        'recommended': power_at_or_above(smallest) if smallest > 0 else None,
    }
    out['mean'] = number(grand)
    # The charts.
    by_operator = [[cells[i][j] for i in range(a)] for j in range(k)]
    ranges = n <= 8
    sd = lambda xs: mp.sqrt(mp.fsum((x - mean(xs)) ** 2 for x in xs) / (len(xs) - 1))
    spreads = [[(max(t) - min(t)) if ranges else sd(t) for t in parts] for parts in by_operator]
    center = mean([s for row in spreads for s in row])
    if ranges:
        d2, d3 = constants(n)
        low, high, sigma = max(mp.mpf(0), 1 - 3 * d3 / d2) * center, (1 + 3 * d3 / d2) * center, center / d2
    else:
        c = c4(n)
        width = 3 * mp.sqrt(1 - c * c) / c
        low, high, sigma = max(mp.mpf(0), 1 - width) * center, (1 + width) * center, center / c
    half = 3 * sigma / mp.sqrt(n)
    anome_half = mp.mpf(h) * sigma_e * mp.sqrt(mp.mpf(k - 1) / (k * a * n))
    operator_spreads = [mean(row) if ranges else mp.sqrt(mean([s * s for s in row])) for row in spreads]
    nu = patnaik(a, n) if ranges else mp.mpf(a * (n - 1))
    mean_square = mean([s * s for s in operator_spreads])
    tail = mp.mpf(decision) / 2 if k == 2 else mp.mpf(decision) / (2 * k)
    b_low = beta_point(tail, nu / 2, (k - 1) * nu / 2, False)
    b_high = beta_point(tail, nu / 2, (k - 1) * nu / 2, True)
    out['charts'] = {
        'spread': 'range' if ranges else 'stdev',
        'spreads': [[number(s) for s in row] for row in spreads],
        'spreadCenter': number(center),
        'spreadLower': number(low),
        'spreadUpper': number(high),
        'means': [[number(mean(t)) for t in parts] for parts in by_operator],
        'grand': number(grand),
        'meanLower': number(grand - half),
        'meanUpper': number(grand + half),
        'operatorMeans': [number(m) for m in operator_means],
        'partMeans': [number(m) for m in part_means],
        'anomeH': h,
        'anomeLower': number(grand - anome_half),
        'anomeUpper': number(grand + anome_half),
        'operatorSpreads': [number(s) for s in operator_spreads],
        'anomrCenter': number(center if ranges else mp.sqrt(mean_square)),
        'anomrLower': number(mp.sqrt(k * b_low * mean_square)),
        'anomrUpper': number(mp.sqrt(k * b_high * mean_square)),
        'anomrDf': number(nu),
    }
    return out


def anom_df(cells, method, alpha):
    """σₑ's degrees of freedom, for the critical value's job, without the rest of the study."""
    a, k, n = len(cells), len(cells[0]), len(cells[0][0])
    if method == 'xbarR':
        return patnaik(a * k, n)
    out = emp(cells, method, alpha, h=0)
    return out['df']


# StatLab's own micrometer study: 10 shafts' deviations from nominal, operators A, B and C,
# three trials each; A's parts 1 to 10 three times each, then B's, then C's.
A = [-0.56, -0.79, -0.75, -1.2, -1.23, -1.04, -0.2, -0.07, -0.24, 0.42, 0.65, 0.45, 1.34, 1.04, 1.3, 0.18, 0.53, 0.39,
     -0.15, -0.41, -0.32, -0.71, -0.45, -0.78, 1.01, 0.79, 0.76, 2.04, 1.76, 1.65]
B = [-0.45, -0.76, -1.18, -1.34, -1.45, -1.23, -0.24, -0.26, -0.32, 0.68, -0.17, -0.02, 1.08, 1.35, 0.88, 0.64, 0.25, 0.3,
     -0.56, -0.42, -0.63, -1.05, -1.07, -0.57, 0.88, 0.49, 0.68, 1.23, 1.59, 1.56]
C = [-1.03, -1.2, -1.12, -1.42, -1.79, -1.58, -0.63, -0.53, -0.63, 0.24, 0.04, 0.21, 1.03, 0.75, 0.87, 0.02, -0.2, -0.12,
     -0.8, -0.74, -0.76, -1.06, -1.15, -1.18, 0.53, 0.46, 0.52, 1.45, 1.35, 1.34]
SHAFTS = [[op[3 * i:3 * i + 3] for op in (A, B, C)] for i in range(10)]


def made_up(seed, parts, operators, trials, part_sd, operator_sd, inter_sd, repeat_sd, centre, decimals):
    rng = np.random.default_rng(seed)
    part_effect = rng.normal(0, part_sd, parts)
    operator_effect = rng.normal(0, operator_sd, operators)
    inter = rng.normal(0, inter_sd, (parts, operators))
    return [[[round(float(centre + part_effect[i] + operator_effect[j] + inter[i, j] + rng.normal(0, repeat_sd)), decimals)
              for _ in range(trials)] for j in range(operators)] for i in range(parts)]


DATASETS = {
    'shafts': SHAFTS,
    # Operators who part ways on some parts: the interaction is kept.
    'interaction': made_up(11, 8, 3, 2, 2.0, 0.3, 0.8, 0.2, 50, 2),
    # Two operators, four trials.
    'twoOperators': made_up(12, 6, 2, 4, 1.0, 0.05, 0.0, 0.3, 10, 2),
    # Ten trials: standard deviations on the charts.
    'tenTrials': made_up(13, 5, 3, 10, 3.0, 0.4, 0.0, 0.5, 100, 1),
    # A poor gauge: third or fourth class.
    'poorGauge': made_up(14, 10, 3, 3, 0.3, 0.2, 0.0, 0.5, 20, 3),
    # Four operators.
    'fourOperators': made_up(15, 6, 4, 2, 1.5, 0.3, 0.0, 0.25, 0, 2),
    # Shafts a billion millimetres off, and near 1e160.
    'billion': [[[1e9 + y for y in t] for t in p] for p in made_up(16, 5, 3, 2, 0.5, 0.1, 0.0, 0.05, 0, 3)],
    'huge': [[[1e160 * y for y in t] for t in p] for p in made_up(17, 5, 3, 2, 1.0, 0.1, 0.0, 0.1, 5, 2)],
    # A gauge with no error: every operator reads each part the same.
    'noError': [[[v, v] for _ in range(3)] for v in [1.2, 3.4, 2.2, 5.1, 4.0]],
    # Whole numbers.
    'whole': made_up(18, 6, 3, 3, 20.0, 2.0, 0.0, 3.0, 500, 0),
}

SETTINGS = [
    ('the shafts', 'shafts', {}),
    ('the shafts by Xbar and R', 'shafts', {'method': 'xbarR'}),
    ('the shafts at 1%', 'shafts', {'decision': 0.01}),
    ('the shafts with an increment of 0.1', 'shafts', {'increment': 0.1}),
    ('an interaction', 'interaction', {}),
    ('an interaction pooled at α 0.001', 'interaction', {'alpha': 0.001}),
    ('two operators', 'twoOperators', {}),
    ('ten trials', 'tenTrials', {}),
    ('ten trials by Xbar and R', 'tenTrials', {'method': 'xbarR'}),
    ('a poor gauge', 'poorGauge', {}),
    ('four operators', 'fourOperators', {}),
    ('a billion off', 'billion', {}),
    ('near 1e160', 'huge', {}),
    ('no error', 'noError', {}),
    ('whole numbers', 'whole', {'method': 'xbarR'}),
]


def main():
    defaults = {'method': 'anova', 'alpha': 0.05, 'decision': 0.05, 'increment': None}
    jobs = {}
    plan = []
    for name, dataset, settings in SETTINGS:
        settings = {**defaults, **settings}
        cells = DATASETS[dataset]
        nu = mp.mpf(anom_df(cells, settings['method'], settings['alpha']))
        key = (settings['decision'], len(cells[0]), float(nu))
        jobs[key] = None
        plan.append((name, dataset, settings, key))
    # Forked, so the workers start from this state rather than rerunning the script.
    with multiprocessing.get_context('fork').Pool(4) as pool:
        for key, h in zip(jobs, pool.map(anom_h, list(jobs))):
            jobs[key] = h
    cases = []
    for name, dataset, settings, key in plan:
        expected = emp(DATASETS[dataset], h=jobs[key], **settings)
        cases.append({'name': name, 'input': {'cells': dataset, **settings}, 'expected': expected})

    # The shafts again in doubles: the two-way table by statsmodels' anova_lm, the variance
    # components, probable error, intraclass correlations and resolution from it, and the features
    # the study was drawn to show on the charts.
    shafts = cases[0]['expected']
    rows = [(y, f'p{i}', f'o{j}') for i in range(10) for j in range(3) for y in SHAFTS[i][j]]
    frame = pd.DataFrame(rows, columns=['y', 'part', 'operator'])
    table = anova_lm(ols('y ~ part * operator', data=frame).fit())
    ss = table['sum_sq'].values
    check(f_sf(mp.mpf(table['F'].values[2]), 18, 60) >= 0.05 and not shafts['interaction'] and shafts['df'] == 78, 'pooled')
    ms_pooled = (ss[2] + ss[3]) / 78
    repeat, operator, part = ms_pooled, (ss[1] / 2 - ms_pooled) / 30, (ss[0] / 9 - ms_pooled) / 9
    for row, value in zip(shafts['components'], [repeat, operator, part, repeat + operator + part]):
        check(abs(row['variance'] / value - 1) < 1e-11 and abs(row['percent'] - 100 * value / (repeat + operator + part)) < 1e-10, row)
    pe = norm.ppf(0.75) * math.sqrt(repeat)
    check(abs(shafts['probableError'] / pe - 1) < 1e-11 and abs(shafts['resolution']['smallest'] / (0.22 * pe) - 1) < 1e-11, 'PE')
    check(abs(shafts['intraclass'][0]['value'] - part / (part + repeat)) < 1e-12, 'ICC')
    check(abs(shafts['intraclass'][1]['value'] - part / (part + repeat + operator)) < 1e-12, 'ICC with bias')
    check([r['class'] for r in shafts['intraclass']] == [1, 1] and shafts['resolution']['increment'] == 0.01, 'classes')
    check(shafts['resolution']['recommended'] == 0.1, 'resolution')
    charts = shafts['charts']
    above = [(j, i) for j in range(3) for i in range(10) if charts['spreads'][j][i] > charts['spreadUpper']]
    check(above == [(1, 3)], f'repeatability {above}')
    check(charts['operatorMeans'][0] > charts['anomeUpper'] and charts['operatorMeans'][2] < charts['anomeLower'], 'ANOME')
    check(charts['operatorSpreads'][1] > charts['anomrUpper'], 'ANOMR')

    json.dump({'datasets': DATASETS, 'cases': cases}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
    print()


if __name__ == '__main__':
    main()
