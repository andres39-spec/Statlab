"""
Reference values for StatLab's Stat › Quality Tools › Gage Study › Gage R&R
(crossed), Gage R&R (nested) (crates/statlab-engine/src/gage.rs) and Gage run
chart (gage_run.rs).

Each case is worked out from the methods common quality software's help documents, with
mpmath at 40 significant digits, from a balanced study of a parts, b
operators and n trials (every operator measures every part n times):

- The ANOVA method. The two-way analysis of variance with interaction:
  SS_part = bnΣ(ȳᵢ.. − ȳ...)², SS_operator = anΣ(ȳ.ⱼ. − ȳ...)²,
  SS_part×operator = nΣΣ(ȳᵢⱼ. − ȳᵢ.. − ȳ.ⱼ. + ȳ...)², SS_repeatability =
  ΣΣΣ(y − ȳᵢⱼ.)², on a − 1, b − 1, (a − 1)(b − 1) and ab(n − 1) degrees of
  freedom; F for parts and operators over MS_part×operator, F for the
  interaction over MS_repeatability. When the interaction's p-value is at
  least α (0.05 by default), the interaction is pooled into the error: the
  table without it takes MS_repeatability = (SS_part×operator +
  SS_repeatability)/((a − 1)(b − 1) + ab(n − 1)) and both F over it. The
  variance components: repeatability MS_repeatability; operator
  (MS_operator − MS_part×operator)/(an) and part×operator
  (MS_part×operator − MS_repeatability)/n with the interaction, or operator
  (MS_operator − MS_repeatability)/(an) without it; part
  (MS_part − MS_part×operator)/(bn), or (MS_part − MS_repeatability)/(bn)
  without it; a negative one is 0. With one operator, the one-way analysis
  of variance of parts: the gage's component is MS_error and the part's
  (MS_part − MS_error)/n.
- The Xbar and R method: repeatability R̄/d₂*(ab, n), from the average range
  of each operator's trials on each part; reproducibility
  √((R_o/d₂*(1, b))² − repeatability²/(an)), 0 when negative, from the range
  R_o of the operators' averages; part-to-part R_p/d₂*(1, a), from the range
  of the parts' averages. d₂*(g, m) is the constant for the average of g
  ranges of m values that the Automotive Industry Action Group's MSA manual
  tabulates in its Appendix C (Duncan's table), √(d₂² + d₃²/g) by
  Patnaik's approximation, which fits c·χ_ν/√ν to the average range's mean
  and variance, so that c² = E[R̄²] (√2 exactly for g = 1, m = 2, and the
  manual's K₂ = 1/d₂*(1, b) of 0.7071 and 0.5231 for two and three
  operators and K₃ = 1/d₂*(1, a) of 0.3146 for 10 parts); past g = 20 the
  table gives d₂ itself, as the
  manual's K₁ of 0.8862 and 0.5908 for 2 and 3 trials of 10 parts and 3
  operators shows.
- Gage R&R = repeatability + reproducibility, total = gage + part (as
  variances). %Contribution is each variance over the total; StdDev its
  square root; Study Var the multiplier k (6 by default) times it;
  %Study Var StdDev over the total's; %Tolerance Study Var over USL − LSL,
  or with one limit (Study Var/2)/|limit − mean of all measurements|. With a
  historical standard deviation σ_h at least the gage's, the total's
  standard deviation is σ_h and the part's √(σ_h² − σ_gage²), so %Study Var
  is against the process's own variation. The number of distinct categories is
  ⌊1.41·σ_part/σ_gage⌋, at least 1 (none when the gage has no error).
- The charts by operator: each operator's ranges and averages of the parts'
  trials, R̄ with D₃R̄ and D₄R̄, ȳ... ± A₂R̄.
- The nested study, for destructive tests: o operators, each measuring p
  parts of its own n times. SS_operator = pnΣ(ȳᵢ.. − ȳ...)²,
  SS_part(operator) = nΣΣ(ȳᵢⱼ. − ȳᵢ..)², SS_repeatability = ΣΣΣ(y − ȳᵢⱼ.)²,
  on o − 1, o(p − 1) and op(n − 1) degrees of freedom; F for operators over
  MS_part(operator) and F for parts over MS_repeatability. The variance
  components: repeatability MS_repeatability, reproducibility
  (MS_operator − MS_part(operator))/(pn) and part
  (MS_part(operator) − MS_repeatability)/n, a negative one 0, evaluated as
  the crossed study's are.
- The gage run chart (crates/statlab-engine/src/gage_run.rs): the mean of
  every reading, of each part's, each operator's and each trial's (the k-th
  reading of each part by each operator), each operator's range on each part
  (with at least 2 readings), their average R̄ and, when every part an
  operator measured has the same number m ≥ 2 of readings, D₄R̄ =
  (1 + 3d₃/d₂)R̄. The study may be unbalanced or nested.

The constants d₂ and d₃ are worked out here by SciPy's quadrature to about
13 digits (as controlCharts.py does); the engine's own are held to 12, so
the Xbar and R cases are compared to 1e-11.

The published examples: StatLab's Learn article on the crossed gage R&R, six
shafts by three operators in two trials, whose ANOVA tables, variance
components and ndc = 7 are checked against the digits it prints; and its
article on the nested gage R&R, the tensile strength of 15 aluminium wire
coils, five to each of three technicians, two specimens a coil, whose nested
ANOVA, variance components and ndc = 3 are checked the same way; and its
article on the gage run chart, a depth gauge's readings of five bores by
three operators, whose part, operator and trial means, R̄, D₄R̄ and the one
range past it are checked the same way.

The output is src/analyses/references/gage-rr.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/gageRR.py > src/analyses/references/gage-rr.json
"""
import json, math, sys
import mpmath as mp
import numpy as np
from scipy import integrate
from scipy.stats import norm

mp.mp.dps = 40

CASES = []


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
        CONSTANTS[m] = (d2, d3_quad(m, d2))
    return CONSTANTS[m]


def d2_star(g, m):
    d2, d3 = constants(m)
    return mp.mpf(d2) if g > 20 else mp.sqrt(mp.mpf(d2) ** 2 + mp.mpf(d3) ** 2 / g)


# The manual's K constants, and d₂*(1, 2) = √2 exactly, since d₂² + d₃² = E[W²] = 2 for two values.
assert abs(float(d2_star(1, 2)) - math.sqrt(2)) < 1e-12
assert round(1 / float(d2_star(1, 3)), 4) == 0.5231 and round(1 / float(d2_star(1, 2)), 4) == 0.7071
assert round(1 / float(d2_star(1, 10)), 4) == 0.3146
assert round(1 / float(d2_star(30, 2)), 4) == 0.8862 and round(1 / float(d2_star(30, 3)), 4) == 0.5908


def number(x):
    if x is None:
        return None
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def mean(xs):
    return mp.fsum(xs) / len(xs)


def f_sf(f, d1, d2):
    """P(F > f) on d1 and d2 degrees of freedom."""
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d2 + d1 * f), regularized=True)


def row(source, df, ss, f=None, p=None):
    ms = ss / df if df > 0 and source != 'total' else None
    return {'source': source, 'DF': df, 'SS': number(ss), 'MS': number(ms), 'F': number(f), 'P': number(p)}


def gage(cells, method='anova', alpha=0.05, multiplier=6, lower=None, upper=None, tolerance=None, historical=None):
    """cells[part][operator] = the trials."""
    a, b, n = len(cells), len(cells[0]), len(cells[0][0])
    cells = [[[mp.mpf(y) for y in trials] for trials in part] for part in cells]
    everything = [y for part in cells for trials in part for y in trials]
    grand = mean(everything)
    part_means = [mean([y for trials in part for y in trials]) for part in cells]
    operator_means = [mean([y for part in cells for y in part[j]]) for j in range(b)]
    cell_means = [[mean(trials) for trials in part] for part in cells]
    ranges = [[max(cells[i][j]) - min(cells[i][j]) for i in range(a)] for j in range(b)]
    out = {}
    components = {}
    if method == 'anova':
        ss_part = b * n * mp.fsum((m - grand) ** 2 for m in part_means)
        ss_error = mp.fsum((y - cell_means[i][j]) ** 2 for i in range(a) for j in range(b) for y in cells[i][j])
        ss_total = mp.fsum((y - grand) ** 2 for y in everything)
        df_part, df_error, df_total = a - 1, a * b * (n - 1), a * b * n - 1
        if b == 1:
            ms_part, ms_error = ss_part / df_part, ss_error / df_error
            f = ms_part / ms_error if ms_error > 0 else None
            out['anova'] = [row('part', df_part, ss_part, f, f_sf(f, df_part, df_error) if f is not None else None),
                            row('repeatability', df_error, ss_error), row('total', df_total, ss_total)]
            out['reduced'] = None
            out['interaction'] = False
            components['repeatability'] = ms_error
            components['part'] = max(mp.mpf(0), (ms_part - ms_error) / n)
        else:
            ss_operator = a * n * mp.fsum((m - grand) ** 2 for m in operator_means)
            ss_inter = n * mp.fsum((cell_means[i][j] - part_means[i] - operator_means[j] + grand) ** 2 for i in range(a) for j in range(b))
            df_operator, df_inter = b - 1, (a - 1) * (b - 1)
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
                components['repeatability'] = ms_error
                components['operator'] = max(mp.mpf(0), (ms_operator - ms_inter) / (a * n))
                components['interaction'] = max(mp.mpf(0), (ms_inter - ms_error) / n)
                components['part'] = max(mp.mpf(0), (ms_part - ms_inter) / (b * n))
            else:
                ss_pooled, df_pooled = ss_inter + ss_error, df_inter + df_error
                ms_pooled = ss_pooled / df_pooled
                fp, pp = test(ms_part, ms_pooled, df_part, df_pooled)
                fo, po = test(ms_operator, ms_pooled, df_operator, df_pooled)
                out['reduced'] = [row('part', df_part, ss_part, fp, pp), row('operator', df_operator, ss_operator, fo, po),
                                  row('repeatability', df_pooled, ss_pooled), row('total', df_total, ss_total)]
                components['repeatability'] = ms_pooled
                components['operator'] = max(mp.mpf(0), (ms_operator - ms_pooled) / (a * n))
                components['part'] = max(mp.mpf(0), (ms_part - ms_pooled) / (b * n))
            components['reproducibility'] = components['operator'] + components.get('interaction', 0)
    else:
        rbar = mean([r for operator in ranges for r in operator])
        repeat = rbar / d2_star(a * b, n)
        spread = max(operator_means) - min(operator_means)
        repro2 = (spread / d2_star(1, b)) ** 2 - repeat ** 2 / (a * n)
        components['repeatability'] = repeat ** 2
        components['reproducibility'] = max(mp.mpf(0), repro2)
        components['part'] = ((max(part_means) - min(part_means)) / d2_star(1, a)) ** 2
        out['anova'] = None
        out['reduced'] = None
        out['interaction'] = False
    order = ['gage', 'repeatability', 'reproducibility', 'operator', 'interaction', 'part', 'total']
    if method == 'xbarR':
        order.remove('operator')
    if b == 1:
        order = ['gage', 'repeatability', 'part', 'total']
    evaluate(out, components, order, grand, multiplier, lower, upper, tolerance, historical)
    by_operator = [[cells[i][j] for i in range(a)] for j in range(b)]
    out['charts'] = charts(by_operator, n, grand, part_means, operator_means)
    return out


def evaluate(out, components, order, grand, multiplier, lower, upper, tolerance, historical):
    """The components' rows, whether the historical standard deviation set the total, and ndc."""
    components['gage'] = components['repeatability'] + components.get('reproducibility', 0)
    components['total'] = components['gage'] + components['part']
    sd = {key: mp.sqrt(v) for key, v in components.items()}
    used_historical = historical is not None and mp.mpf(historical) >= sd['gage']
    if used_historical:
        h = mp.mpf(historical)
        sd['total'] = h
        sd['part'] = mp.sqrt(h ** 2 - components['gage'])
        components['total'] = h ** 2
        components['part'] = h ** 2 - components['gage']
    order = [key for key in order if key in components]
    if lower is not None and upper is not None:
        width = mp.mpf(upper) - mp.mpf(lower)
        tol = lambda s: multiplier * s / width
    elif tolerance is not None:
        tol = lambda s: multiplier * s / mp.mpf(tolerance)
    elif lower is not None or upper is not None:
        limit = mp.mpf(lower if lower is not None else upper)
        # A limit within rounding of the mean gives no %Tolerance, as the engine reads it.
        near = abs(limit - grand) <= 4 * mp.mpf(sys.float_info.epsilon) * max(abs(limit), abs(grand))
        tol = None if near else (lambda s: multiplier * s / 2 / abs(limit - grand))
    else:
        tol = None
    rows = []
    for key in order:
        rows.append({
            'source': key,
            'variance': number(components[key]),
            'contribution': number(100 * components[key] / components['total']),
            'stdev': number(sd[key]),
            'study': number(multiplier * sd[key]),
            'studyPercent': number(100 * sd[key] / sd['total']),
            'tolerancePercent': number(100 * tol(sd[key])) if tol else None,
        })
    out['components'] = rows
    out['historicalUsed'] = used_historical
    ndc = None if sd['gage'] == 0 else max(1, int(mp.floor(mp.mpf('1.41') * sd['part'] / sd['gage'])))
    out['ndc'] = ndc
    out['mean'] = number(grand)


def charts(by_operator, n, grand, part_means, operator_means):
    """The charts by operator, from each operator's trials on each of its parts."""
    ranges = [[max(trials) - min(trials) for trials in parts] for parts in by_operator]
    d2, d3 = constants(n)
    rbar = mean([r for operator in ranges for r in operator])
    a2 = 3 / (mp.mpf(d2) * mp.sqrt(n))
    return {
        'ranges': [[number(r) for r in operator] for operator in ranges],
        'means': [[number(mean(trials)) for trials in parts] for parts in by_operator],
        'rBar': number(rbar),
        'rLower': number(max(mp.mpf(0), 1 - 3 * mp.mpf(d3) / mp.mpf(d2)) * rbar),
        'rUpper': number((1 + 3 * mp.mpf(d3) / mp.mpf(d2)) * rbar),
        'grand': number(grand),
        'xLower': number(grand - a2 * rbar),
        'xUpper': number(grand + a2 * rbar),
        'partMeans': [number(m) for m in part_means],
        'operatorMeans': [number(m) for m in operator_means],
    }


def nested(cells, multiplier=6, lower=None, upper=None, tolerance=None, historical=None):
    """cells[operator][part] = the trials: each operator's own parts."""
    o, p, n = len(cells), len(cells[0]), len(cells[0][0])
    cells = [[[mp.mpf(y) for y in trials] for trials in parts] for parts in cells]
    everything = [y for parts in cells for trials in parts for y in trials]
    grand = mean(everything)
    operator_means = [mean([y for trials in parts for y in trials]) for parts in cells]
    part_means = [[mean(trials) for trials in parts] for parts in cells]
    ss_operator = p * n * mp.fsum((m - grand) ** 2 for m in operator_means)
    ss_part = n * mp.fsum((part_means[j][i] - operator_means[j]) ** 2 for j in range(o) for i in range(p))
    ss_error = mp.fsum((y - part_means[j][i]) ** 2 for j in range(o) for i in range(p) for y in cells[j][i])
    ss_total = mp.fsum((y - grand) ** 2 for y in everything)
    df_operator, df_part, df_error, df_total = o - 1, o * (p - 1), o * p * (n - 1), o * p * n - 1
    ms_operator, ms_part, ms_error = ss_operator / df_operator, ss_part / df_part, ss_error / df_error

    def test(ms, over, d1, d2):
        if over == 0:
            return None, None
        f = ms / over
        return f, f_sf(f, d1, d2)

    fo, po = test(ms_operator, ms_part, df_operator, df_part)
    fp, pp = test(ms_part, ms_error, df_part, df_error)
    out = {
        'anova': [row('operator', df_operator, ss_operator, fo, po), row('part', df_part, ss_part, fp, pp),
                  row('repeatability', df_error, ss_error), row('total', df_total, ss_total)],
        'reduced': None,
        'interaction': False,
    }
    components = {
        'repeatability': ms_error,
        'reproducibility': max(mp.mpf(0), (ms_operator - ms_part) / (p * n)),
        'part': max(mp.mpf(0), (ms_part - ms_error) / n),
    }
    evaluate(out, components, ['gage', 'repeatability', 'reproducibility', 'part', 'total'], grand, multiplier, lower, upper, tolerance, historical)
    out['charts'] = charts(cells, n, grand, [m for parts in part_means for m in parts], operator_means)
    return out


def case(name, dataset, **settings):
    cells = DATASETS[dataset]
    settings = {'method': 'anova', 'alpha': 0.05, 'multiplier': 6, 'lower': None, 'upper': None, 'tolerance': None, 'historical': None, **settings}
    expected = gage(cells, **settings)
    CASES.append({'name': name, 'input': {'cells': dataset, **settings}, 'expected': expected})
    return expected


def printed(value, shown, places):
    return abs(value - shown) <= 10 ** -places / 2 * (1 + 1e-9)


# The Learn article's shafts: rows are shafts, then A's, B's and C's two trials.
SHAFT_ROWS = [
    [24.929, 24.934, 24.952, 24.951, 24.945, 24.945],
    [24.992, 24.972, 24.982, 24.997, 24.980, 24.980],
    [24.997, 24.990, 25.008, 25.008, 24.990, 24.993],
    [25.011, 25.005, 25.015, 25.016, 25.006, 25.003],
    [25.041, 25.042, 25.046, 25.039, 25.040, 25.033],
    [25.067, 25.055, 25.076, 25.070, 25.053, 25.059],
]
SHAFTS = [[r[0:2], r[2:4], r[4:6]] for r in SHAFT_ROWS]


def made_up(seed, parts, operators, trials, part_sd, operator_sd, inter_sd, repeat_sd, centre, decimals):
    rng = np.random.default_rng(seed)
    p = rng.normal(0, part_sd, parts)
    o = rng.normal(0, operator_sd, operators)
    po = rng.normal(0, inter_sd, (parts, operators))
    return [[[round(float(centre + p[i] + o[j] + po[i, j] + rng.normal(0, repeat_sd)), decimals) for _ in range(trials)]
             for j in range(operators)] for i in range(parts)]


DATASETS = {
    'shafts': SHAFTS,
    # Ten bearings, three operators, three trials, with a part-by-operator interaction.
    'bearings': made_up(20261219, 10, 3, 3, 0.8, 0.15, 0.25, 0.1, 12.0, 2),
    # Ten parts measured by three operators who read alike: the operator's component comes out negative.
    'alike': made_up(1, 10, 3, 2, 2.0, 0.0, 0.0, 0.3, 50.0, 2),
    # One operator, eight parts, three trials.
    'oneOperator': made_up(11, 8, 1, 3, 1.0, 0.0, 0.0, 0.05, 3.0, 3),
    # Two operators, five parts, four trials.
    'twoOperators': made_up(5, 5, 2, 4, 0.4, 0.05, 0.0, 0.03, 7.5, 3),
    # The shafts a billion millimetres off: values that differ only in their last digits.
    'shaftsFar': [[[y + 1e9 for y in trials] for trials in part] for part in SHAFTS],
    # A gage that repeats itself exactly: each operator reads every part the same way twice.
    'exactRepeats': [[[v, v] for v in part] for part in [[1.2, 1.3, 1.2], [2.4, 2.4, 2.5], [3.1, 3.3, 3.2], [1.9, 1.9, 2.0]]],
}

shafts = case('Shafts, ANOVA', 'shafts', tolerance=0.3)
# The article's tables.
anova = {r['source']: r for r in shafts['anova']}
assert printed(anova['part']['SS'], 0.054224, 6) and printed(anova['operator']['SS'], 0.000927, 6), anova
assert printed(anova['interaction']['SS'], 0.000387, 6) and printed(anova['repeatability']['SS'], 0.000535, 6), anova
assert printed(anova['total']['SS'], 0.056073, 6), anova
assert printed(anova['part']['F'], 280.35, 2) and printed(anova['operator']['F'], 11.98, 2), anova
assert printed(anova['interaction']['F'], 1.30, 2) and printed(anova['interaction']['P'], 0.301, 3), anova
assert not shafts['interaction'] and shafts['reduced'][2]['DF'] == 28, shafts['reduced']
rows = {r['source']: r for r in shafts['components']}
for source, (variance, contribution, stdev, study, tolerance) in {
    'gage': (0.0000688, 3.68, 0.00830, 19.18, 16.59), 'repeatability': (0.0000329, 1.76, 0.00574, 13.27, 11.48),
    'reproducibility': (0.0000359, 1.92, 0.00599, 13.85, 11.98), 'part': (0.0018020, 96.32, 0.04245, 98.14, 84.90),
    'total': (0.0018708, 100.00, 0.04325, 100.00, 86.51),
}.items():
    r = rows[source]
    assert printed(r['variance'], variance, 7) and printed(r['contribution'], contribution, 2), r
    assert printed(r['stdev'], stdev, 5) and printed(r['studyPercent'], study, 2) and printed(r['tolerancePercent'], tolerance, 2), r
assert shafts['ndc'] == 7
assert printed(shafts['charts']['operatorMeans'][0], 25.0029, 4) and printed(shafts['charts']['operatorMeans'][1], 25.0133, 4)
assert printed(shafts['charts']['operatorMeans'][2], 25.0023, 4)
case('Shafts, ANOVA keeping the interaction (α = 0.35)', 'shafts', alpha=0.35, tolerance=0.3)
case('Shafts, both specification limits, k = 5.15', 'shafts', lower=24.85, upper=25.15, multiplier=5.15)
case('Shafts, lower limit only', 'shafts', lower=24.85)
case('Shafts, upper limit only', 'shafts', upper=25.15)
case('Shafts, historical standard deviation', 'shafts', historical=0.05, tolerance=0.3)
small = case('Shafts, historical standard deviation below the gage\'s', 'shafts', historical=0.005)
assert not small['historicalUsed']
xbar = case('Shafts, Xbar and R', 'shafts', method='xbarR', tolerance=0.3)
case('Shafts, Xbar and R, historical standard deviation', 'shafts', method='xbarR', historical=0.05)
bearings = case('Bearings, ANOVA', 'bearings', tolerance=4)
assert bearings['interaction'], bearings['anova']
case('Bearings, Xbar and R', 'bearings', method='xbarR', tolerance=4)
alike = case('Operators alike, ANOVA', 'alike')
assert next(r for r in alike['components'] if r['source'] == 'operator')['variance'] == 0, alike['components']
case('Operators alike, Xbar and R', 'alike', method='xbarR')
case('Operators alike, ANOVA keeping the interaction', 'alike', alpha=1)
one = case('One operator', 'oneOperator', lower=0, upper=6)
case('Two operators, ANOVA', 'twoOperators', upper=9)
case('Two operators, Xbar and R', 'twoOperators', method='xbarR', lower=6)
far = case('Shafts a billion millimetres off, ANOVA', 'shaftsFar', tolerance=0.3)
# 10⁹ + 24.929 is a double only to within 6e-8, so the far shafts' differences are not the shafts'
# exactly; their components still agree to about 3 digits, where cancellation would lose them all.
for x, y in zip(far['components'], shafts['components']):
    assert math.isclose(x['variance'], y['variance'], rel_tol=1e-3), (x, y)
case('Shafts a billion millimetres off, Xbar and R', 'shaftsFar', method='xbarR')
exact = case('A gage that repeats exactly', 'exactRepeats')
assert exact['interaction'] and exact['anova'][2]['F'] is None, exact['anova']
case('A gage that repeats exactly, Xbar and R', 'exactRepeats', method='xbarR')

NESTED_CASES = []


def nested_case(name, dataset, **settings):
    cells = NESTED_DATASETS[dataset]
    settings = {'multiplier': 6, 'lower': None, 'upper': None, 'tolerance': None, 'historical': None, **settings}
    expected = nested(cells, **settings)
    NESTED_CASES.append({'name': name, 'input': {'cells': dataset, **settings}, 'expected': expected})
    return expected


def made_up_nested(seed, operators, parts, trials, part_sd, operator_sd, repeat_sd, centre, decimals):
    rng = np.random.default_rng(seed)
    o = rng.normal(0, operator_sd, operators)
    p = rng.normal(0, part_sd, (operators, parts))
    return [[[round(float(centre + o[j] + p[j, i] + rng.normal(0, repeat_sd)), decimals) for _ in range(trials)]
             for i in range(parts)] for j in range(operators)]


# The Learn article's tensile test: three technicians, five coils each, two specimens a coil.
TENSILE = [
    [[180.6, 181.6], [176.9, 178.1], [176.9, 179.7], [170.5, 170.8], [187.9, 185.6]],
    [[187.3, 189.4], [177.6, 177.4], [182.2, 185.9], [182.8, 184.4], [180.4, 179.6]],
    [[183.4, 182.6], [179.1, 176.0], [177.0, 178.1], [178.7, 174.6], [179.1, 179.9]],
]
NESTED_DATASETS = {
    'tensile': TENSILE,
    # Four operators, six parts each, three trials.
    'batches': made_up_nested(20261220, 4, 6, 3, 1.5, 0.6, 0.4, 40.0, 2),
    # Two operators who read alike: the reproducibility comes out negative, so 0.
    'alike': made_up_nested(4, 2, 5, 2, 2.0, 0.0, 0.3, 10.0, 2),
    # The tensile coils a billion megapascals off.
    'tensileFar': [[[y + 1e9 for y in trials] for trials in parts] for parts in TENSILE],
    # Specimens that agree exactly: no repeatability, so no F for the parts.
    'exactRepeats': [[[v, v, v] for v in parts] for parts in [[5.1, 5.4, 4.9], [5.6, 5.2, 5.3]]],
    # Exact repeats and operators whose averages agree: the gage has no error at all.
    'noError': [[[v, v, v] for v in parts] for parts in [[5.1, 5.4, 4.9], [5.0, 5.3, 5.1]]],
}

tensile = nested_case('Tensile test, 160 to 200 MPa', 'tensile', lower=160, upper=200)
anova = {r['source']: r for r in tensile['anova']}
assert printed(anova['operator']['SS'], 98.561, 3) and printed(anova['operator']['MS'], 49.280, 3), anova
assert printed(anova['operator']['F'], 1.28, 2) and printed(anova['operator']['P'], 0.314, 3), anova
assert printed(anova['part']['SS'], 463.174, 3) and printed(anova['part']['MS'], 38.598, 3) and printed(anova['part']['F'], 17.57, 2), anova
assert anova['part']['P'] < 0.001, anova
assert printed(anova['repeatability']['SS'], 32.955, 3) and printed(anova['repeatability']['MS'], 2.197, 3), anova
assert printed(anova['total']['SS'], 594.690, 3), anova
rows = {r['source']: r for r in tensile['components']}
for source, (variance, contribution, stdev, study, tolerance) in {
    'gage': (3.265, 15.21, 1.807, 39.00, 27.11), 'repeatability': (2.197, 10.23, 1.482, 31.99, 22.23),
    'reproducibility': (1.068, 4.98, 1.034, 22.31, 15.50), 'part': (18.200, 84.79, 4.266, 92.08, 63.99),
    'total': (21.466, 100.00, 4.633, 100.00, 69.50),
}.items():
    r = rows[source]
    assert printed(r['variance'], variance, 3) and printed(r['contribution'], contribution, 2), r
    assert printed(r['stdev'], stdev, 3) and printed(r['studyPercent'], study, 2) and printed(r['tolerancePercent'], tolerance, 2), r
assert tensile['ndc'] == 3
for got, shown in zip(tensile['charts']['operatorMeans'], [178.86, 182.70, 178.85]):
    assert printed(got, shown, 2), tensile['charts']['operatorMeans']
nested_case('Tensile test, tolerance of 40, k = 5.15', 'tensile', tolerance=40, multiplier=5.15)
nested_case('Tensile test, lower limit only', 'tensile', lower=160)
nested_case('Tensile test, historical standard deviation', 'tensile', historical=5, upper=200)
small = nested_case('Tensile test, historical standard deviation below the gage\'s', 'tensile', historical=1)
assert not small['historicalUsed']
nested_case('Batches, four operators', 'batches', lower=35, upper=45)
alike = nested_case('Operators alike', 'alike')
assert next(r for r in alike['components'] if r['source'] == 'reproducibility')['variance'] == 0, alike['components']
far = nested_case('Tensile test a billion megapascals off', 'tensileFar', lower=1e9 + 160, upper=1e9 + 200)
for x, y in zip(far['components'], tensile['components']):
    assert math.isclose(x['variance'], y['variance'], rel_tol=1e-3), (x, y)
exact = nested_case('Specimens that agree exactly', 'exactRepeats')
assert exact['anova'][1]['F'] is None and exact['ndc'] == 3, exact
none = nested_case('No measurement error at all', 'noError', tolerance=2)
assert none['ndc'] is None and none['components'][0]['variance'] == 0, none

# The gage run chart: each part's, operator's and trial's mean, each operator's range on each part,
# R̄ and, with one number of readings everywhere, D₄R̄; the study need not be balanced or crossed.
RUN_CASES = []


def run_chart(cells):
    operators = len(cells[0])
    every = [mp.mpf(y) for part in cells for trials in part for y in trials]
    ranges = [[number(mp.mpf(max(t)) - mp.mpf(min(t))) if len(t) >= 2 else None for t in part] for part in cells]
    found = [mp.mpf(r) for part in ranges for r in part if r is not None]
    r_bar = mean(found) if found else None
    counts = [len(t) for part in cells for t in part if t]
    trials = counts[0] if counts and counts[0] >= 2 and all(c == counts[0] for c in counts) else None
    r_upper = None
    if trials is not None and r_bar is not None:
        d2, d3 = constants(trials)
        r_upper = (1 + 3 * mp.mpf(d3) / mp.mpf(d2)) * r_bar
    most = max(len(t) for part in cells for t in part)
    by_trial = [[mp.mpf(t[k]) for part in cells for t in part if len(t) > k] for k in range(most)]
    part_values = [[mp.mpf(y) for t in part for y in t] for part in cells]
    operator_values = [[mp.mpf(y) for part in cells for y in part[j]] for j in range(operators)]
    return {
        'n': len(every), 'mean': number(mean(every)),
        'partCounts': [len(v) for v in part_values], 'partMeans': [number(mean(v)) if v else None for v in part_values],
        'operatorCounts': [len(v) for v in operator_values], 'operatorMeans': [number(mean(v)) if v else None for v in operator_values],
        'ranges': ranges, 'rBar': number(r_bar), 'trials': trials, 'rUpper': number(r_upper),
        'trialMeans': [number(mean(v)) for v in by_trial], 'trialCounts': [len(v) for v in by_trial],
    }


def run_case(name, cells):
    expected = run_chart(cells)
    RUN_CASES.append({'name': name, 'cells': cells, 'expected': expected})
    return expected


# The Learn article's bore depths: five parts, operators A, B and C, two trials each.
BORE_ROWS = [
    [12.100, 12.102, 12.098, 12.095, 12.113, 12.110],
    [12.240, 12.248, 12.237, 12.236, 12.259, 12.258],
    [12.171, 12.164, 12.170, 12.174, 12.178, 12.183],
    [12.299, 12.302, 12.299, 12.330, 12.318, 12.328],
    [12.051, 12.049, 12.035, 12.047, 12.066, 12.067],
]
bore = run_case('Bore depths, five parts by three operators', [[r[0:2], r[2:4], r[4:6]] for r in BORE_ROWS])
assert printed(bore['mean'], 12.178, 3), bore['mean']
assert printed(bore['partMeans'][4], 12.0525, 4) and printed(bore['partMeans'][3], 12.3127, 4), bore['partMeans']
for got, shown in zip(bore['operatorMeans'], [12.173, 12.172, 12.188]):
    assert printed(got, shown, 3), bore['operatorMeans']
assert printed(bore['rBar'], 0.0062, 4) and printed(bore['rUpper'], 0.020, 3), (bore['rBar'], bore['rUpper'])
assert printed(bore['ranges'][3][1], 0.031, 3) and bore['ranges'][3][1] > bore['rUpper']
assert sum(r > bore['rUpper'] for part in bore['ranges'] for r in part) == 1
assert printed(bore['trialMeans'][0], 12.176, 3) and printed(bore['trialMeans'][1], 12.180, 3), bore['trialMeans']
run_case('The shafts, three trials apart', SHAFTS)
run_case('Bearings with an interaction', DATASETS['bearings'])
run_case('One operator', [[t[:1][0]] for t in SHAFTS])
run_case('Unbalanced: a third reading and a missing cell', [[[1.2, 1.3, 1.25], [1.25]], [[2.4, 2.45], []], [[3.1, 3.2], [3.15, 3.1]]])
run_case('A nested study: each operator\'s own parts', [[[5.1, 5.2], []], [[5.4, 5.5], []], [[], [4.9, 5.0]], [[], [5.3, 5.2]]])
run_case('Single readings: no ranges', [[[1.0], [1.1]], [[2.0], [2.2]]])
run_case('Five trials', made_up(20261221, 4, 2, 5, 1.0, 0.1, 0.0, 0.05, 30.0, 3))
run_case('Values a billion off', [[[v + 1e9 for v in t] for t in part] for part in SHAFTS])
run_case('Values near 1e200', [[[v * 1e200 for v in t] for t in part] for part in SHAFTS])

json.dump({'datasets': DATASETS, 'cases': CASES, 'nestedDatasets': NESTED_DATASETS, 'nestedCases': NESTED_CASES, 'runCases': RUN_CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
