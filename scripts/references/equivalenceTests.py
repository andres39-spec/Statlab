"""
Reference values for StatLab's Stat › Equivalence Tests: 1-sample,
2-sample, paired and 2×2 crossover (crates/statlab-engine/src/equivalence.rs).

Each test is TOST, Schuirmann's two one-sided t tests (1987), on a difference
D with standard error SE and ν degrees of freedom, and limits δ₁ < δ₂:

- lower test, H₀: D ≤ δ₁, t₁ = (D − δ₁)/SE, p₁ = P(T ≥ t₁);
- upper test, H₀: D ≥ δ₂, t₂ = (D − δ₂)/SE, p₂ = P(T ≤ t₂);
- "between" (δ₁ < D < δ₂) takes p = max(p₁, p₂), "greater" (D > δ₁) p₁ and
  "less" (D < δ₂) p₂.

With D_L = D − t(1 − α, ν)·SE and D_U = D + t(1 − α, ν)·SE, the interval for
equivalence at 100(1 − α)%, as common quality software gives it, is Berger and
Hsu's (1996) [min(C, D_L), max(C, D_U)], C being 0 (1 for a ratio), or the
nearer limit when the limits do not hold it: for any fixed C it holds D with
probability at least 1 − α, and it lies inside the limits exactly when both
tests reject. A one-sided hypothesis gives only D_L ("greater") or D_U
("less"). "between" also gives the 100(1 − 2α)% interval [D_L, D_U], the one
most texts print (90% for α = 0.05).

- 1-sample: D = x̄ − target, SE = s/√n, ν = n − 1; the limits can be given as
  multiples of the target.
- 2-sample: D = x̄_T − x̄_R, Welch's SE and degrees of freedom (not
  truncated), or the pooled standard deviation with n_T + n_R − 2.
- Paired: dᵢ = Tᵢ − Rᵢ over the rows where both have a value; a 1-sample test
  of the d's against 0.
- 2×2 crossover: each subject's half difference of its periods, pdᵢ =
  (yᵢ₁ − yᵢ₂)/2; T − R = mean pd(T first) − mean pd(R first), SE =
  s_pd·√(1/n₁ + 1/n₂) with s_pd pooled within sequences and ν = n₁ + n₂ − 2.
  The period effect (period 2 − period 1) is −(mean pd(R first) + mean pd(T
  first)), with the same SE; the carryover test is the pooled 2-sample t of the
  subjects' totals y₁ + y₂, R first less T first.

Ratios (2-sample and paired, the limits given as ratios of the means):
Fieller's method. Each limit ρ is tested by t(ρ) = (x̄_T − ρ·x̄_R)/SE(ρ), SE(ρ)²
= s_T²/n_T + ρ²·s_R²/n_R with Welch's ν(ρ) (or pooled, sp²(1/n_T + ρ²/n_R)),
or, paired, the 1-sample t of Tᵢ − ρRᵢ; the bounds are the ρ where the
one-sided test at α just rejects, t(ρ) = ±t(1 − α, ν(ρ)), found here by
bisection to 30 digits; none where the reference mean is too uncertain for
one. "Ratio by log transformation" runs the difference test on ln y and
gives exp of every estimate and bound, its limits ln δ: the estimate is the
ratio of geometric means, while the samples' statistics are those of the data
as entered.

Everything is worked out with mpmath at 30 significant digits, Student's t
from the regularized incomplete beta function, and checked against the
values the Learn articles print:

- content/learn/en/equivalence-test-one-sample.md: 15 bottles against 500 mL
  ± 2: x̄ 500.70, s 1.188, SE 0.3067 (the article printed
  0.3068 until the engine's tests found 0.306749), t 8.80 and −4.24, p 0.0004, 90%
  interval 0.16 to 1.24; the first four bottles' 90% interval −0.02 to 2.37.
- equivalence-test-two-sample.md: gear hardness, new against current furnace
  ± 1.0 HRC: d −0.275, SE 0.424, ν 11.9, t 1.71 and −3.01, p 0.057 and
  0.005, 90% interval −1.03 to 0.48 (pooled −1.02 to 0.47).
- equivalence-test-paired.md: gauge against cross-section ± 1.5 µm: d̄
  0.417, s_d 1.099, SE 0.317, t 6.04 and −3.41, p 0.003, 90% interval −0.15
  to 0.99.
- equivalence-test-crossover.md: twelve lathes, cheaper coolant ± 20 parts:
  T − R −1.83, SE 3.92, t 4.63 and −5.57, period effect 13.5 (t 3.44, p
  0.006), carryover t −1.64 (p 0.13), 90% interval −8.9 to 5.3, s_pd 6.791.

The output is src/analyses/references/equivalence-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/equivalenceTests.py > src/analyses/references/equivalence-tests.json
"""
import json, sys
import mpmath as mp
from scipy import stats

mp.mp.dps = 30

# The Learn articles' data.
BOTTLES = [499.7, 501.3, 501.9, 501.8, 502.9, 500.0, 501.2, 500.0, 498.6, 499.6, 500.7, 499.3, 500.3, 502.0, 501.2]
CURRENT = [45.0, 45.6, 45.4, 45.4, 46.0, 44.3, 44.6, 44.2]
NEW = [44.7, 45.6, 44.7, 45.2, 43.0, 44.9, 43.9, 46.3]
SECTION = [31.3, 32.3, 51.5, 25.3, 43.9, 47.9, 28.8, 23.5, 32.3, 45.8, 42.4, 27.6]
GAUGE = [30.9, 33.9, 53.6, 24.2, 42.4, 47.3, 29.9, 24.5, 33.3, 46.7, 42.8, 28.1]
# Lathe, sequence, period 1, period 2.
LATHES = [
    (1, 'RT', 401, 392), (2, 'RT', 412, 423), (3, 'RT', 373, 387), (4, 'RT', 342, 352), (5, 'RT', 360, 382), (6, 'RT', 345, 367),
    (7, 'TR', 399, 408), (8, 'TR', 418, 455), (9, 'TR', 375, 390), (10, 'TR', 352, 377), (11, 'TR', 403, 418), (12, 'TR', 422, 413),
]


def t_upper(t, nu):
    """P(T > t) for Student's t with ν degrees of freedom."""
    tail = mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def t_quantile(p, nu):
    """The t with P(T <= t) = p."""
    start = mp.mpf(stats.t.ppf(float(p), float(nu)))
    return mp.findroot(lambda t: (1 - t_upper(t, nu)) - p, start)


def described(values):
    x = [mp.mpf(v) for v in values]
    n = len(x)
    mean = mp.fsum(x) / n
    sd = mp.sqrt(mp.fsum((v - mean) ** 2 for v in x) / (n - 1)) if n > 1 else mp.nan
    return {'N': n, 'Mean': mean, 'StDev': sd, 'SE Mean': sd / mp.sqrt(n)}


def num(value):
    return None if value is None or mp.isnan(value) else float(value)


def summary(s, missing=None):
    row = {'N': s['N'], 'Mean': num(s['Mean']), 'StDev': num(s['StDev']), 'SE Mean': num(s['SE Mean'])}
    if missing is not None:
        row['N*'] = missing
    return row


def centre(lower, upper, one):
    """Berger and Hsu's C: `one` (0, or 1 for a ratio), or the nearer limit when the limits do not hold it."""
    return min(max(one, lower), upper)


def tost(d, se, df, hypothesis, lower, upper, level, one=0, convert=lambda x: x, limits=None):
    """The two one-sided tests and the intervals of a difference d (on the scale `convert` maps
    back from: exp for a ratio by logs), its limits on d's scale; `limits` are those reported."""
    alpha = 1 - mp.mpf(level)
    q = t_quantile(1 - alpha, df)
    d_l, d_u = d - q * se, d + q * se
    tests, ps = [], []
    shown = limits or (lower, upper)
    if hypothesis in ('between', 'greater'):
        t = (d - lower) / se
        tests.append({'limit': num(shown[0]), 't': num(t), 'df': num(df), 'p': num(t_upper(t, df))})
        ps.append(t_upper(t, df))
    if hypothesis in ('between', 'less'):
        t = (d - upper) / se
        tests.append({'limit': num(shown[1]), 't': num(t), 'df': num(df), 'p': num(1 - t_upper(t, df))})
        ps.append(1 - t_upper(t, df))
    result = {'tests': tests, 'p': num(max(ps))}
    c = centre(convert(lower), convert(upper), one) if hypothesis == 'between' else None
    if hypothesis == 'between':
        result.update(lower=num(min(c, convert(d_l))), upper=num(max(c, convert(d_u))), lower2=num(convert(d_l)), upper2=num(convert(d_u)))
    elif hypothesis == 'greater':
        result.update(lower=num(convert(d_l)), upper=None, lower2=None, upper2=None)
    else:
        result.update(lower=None, upper=num(convert(d_u)), lower2=None, upper2=None)
    return result


def limits_of(hypothesis, lower, upper):
    return (mp.mpf(lower) if hypothesis != 'less' else None, mp.mpf(upper) if hypothesis != 'greater' else None)


CASES = []


def case(name, command, input, expected):
    CASES.append({'name': name, 'command': command, 'input': input, 'expected': expected})
    return expected


def close(a, b, tolerance=1e-12):
    return abs(float(a) - float(b)) <= tolerance * max(1.0, abs(float(b)))


def printed(ours, published, digits):
    """Whether a value agrees with one a source prints to `digits` decimals."""
    return abs(ours - published) <= 0.5 * 10 ** -digits + 1e-12


# ---- 1-sample ----------------------------------------------------------------------------------

def one_sample(values=None, n=None, mean=None, sd=None, target=0, hypothesis='between', lower=None, upper=None, level=0.95, multiply=False):
    if values is not None:
        present = [v for v in values if v is not None]
        s = described(present)
        missing = len(values) - len(present)
        d = mp.fsum(mp.mpf(v) - mp.mpf(target) for v in present) / len(present)
    else:
        s = {'N': n, 'Mean': mp.mpf(mean), 'StDev': mp.mpf(sd), 'SE Mean': mp.mpf(sd) / mp.sqrt(n)}
        missing = None
        d = mp.mpf(mean) - mp.mpf(target)
    lo, hi = limits_of(hypothesis, lower, upper)
    if multiply:
        lo, hi = (None if lo is None else lo * target, None if hi is None else hi * target)
    result = {'samples': [summary(s, missing)], 'estimate': num(d), 'se': num(s['SE Mean']), 'df': s['N'] - 1,
              'lowerLimit': num(lo), 'upperLimit': num(hi)}
    result.update(tost(d, s['SE Mean'], mp.mpf(s['N'] - 1), hypothesis, lo, hi, level))
    return result


def one_input(values=None, summary=None, **settings):
    sample = {'values': values} if values is not None else summary
    return {'sample': sample, 'target': settings.get('target', 0), 'multiply': settings.get('multiply', False),
            'hypothesis': settings.get('hypothesis', 'between'), 'lower': settings.get('lower'), 'upper': settings.get('upper'),
            'level': settings.get('level', 0.95)}


bottles = case('Learn, bottles against 500 ± 2', 'one-sample', one_input(BOTTLES, target=500, lower=-2, upper=2),
               one_sample(BOTTLES, target=500, lower=-2, upper=2))
assert printed(bottles['samples'][0]['Mean'], 500.70, 2) and printed(bottles['samples'][0]['StDev'], 1.188, 3), bottles
assert printed(bottles["se"], 0.3067, 4) and printed(bottles['tests'][0]['t'], 8.80, 2) and printed(bottles['tests'][1]['t'], -4.24, 2), bottles
assert printed(bottles['p'], 0.0004, 4) and printed(bottles['lower2'], 0.16, 2) and printed(bottles['upper2'], 1.24, 2), bottles
# Berger and Hsu's interval: C = 0 lies below D_L, so it runs from 0.
assert bottles['lower'] == 0 and bottles['upper'] == bottles['upper2'], bottles
for test in bottles['tests']:
    scipy = stats.ttest_1samp(BOTTLES, 500 + test['limit'], alternative='greater' if test['limit'] < 0 else 'less')
    assert close(test['t'], scipy.statistic, 1e-10) and close(test['p'], scipy.pvalue, 1e-10), (test, scipy)
four = one_sample(BOTTLES[:4], target=500, lower=-2, upper=2)
assert printed(four['lower2'], -0.02, 2) and printed(four['upper2'], 2.37, 2), four
case('Learn, the first four bottles', 'one-sample', one_input(BOTTLES[:4], target=500, lower=-2, upper=2), four)
multiplied = case('Learn, bottles, limits ± 0.4% of the target', 'one-sample',
                  one_input(BOTTLES, target=500, lower=-0.004, upper=0.004, multiply=True),
                  one_sample(BOTTLES, target=500, lower=-0.004, upper=0.004, multiply=True))
assert all(close(a['t'], b['t']) for a, b in zip(multiplied['tests'], bottles['tests'])), multiplied
for hypothesis, level in [('greater', 0.9), ('less', 0.99), ('greater', 0.99), ('less', 0.9)]:
    case(f'Learn, bottles, {hypothesis}, {level}', 'one-sample',
         one_input(BOTTLES, target=500, hypothesis=hypothesis, lower=-0.5, upper=1, level=level),
         one_sample(BOTTLES, target=500, hypothesis=hypothesis, lower=-0.5, upper=1, level=level))
asymmetric = case('Learn, bottles, limits 1.5 to 3 (C the lower limit)', 'one-sample', one_input(BOTTLES, target=500, lower=1.5, upper=3),
                  one_sample(BOTTLES, target=500, lower=1.5, upper=3))
assert asymmetric['upper'] == 1.5 and asymmetric['lower'] == asymmetric['lower2'], asymmetric
case('Bottles with a missing value, 99%', 'one-sample', one_input(BOTTLES[:7] + [None] + BOTTLES[7:], target=501, lower=-1, upper=1.5, level=0.99),
     one_sample(BOTTLES[:7] + [None] + BOTTLES[7:], target=501, lower=-1, upper=1.5, level=0.99))
case('Summarized bottles', 'one-sample', one_input(summary={'n': 15, 'mean': 500.7, 'stdev': 1.188}, target=500, lower=-2, upper=2),
     one_sample(n=15, mean=500.7, sd=1.188, target=500, lower=-2, upper=2))

# ---- 2-sample ----------------------------------------------------------------------------------

def welch_df(vt, vr, nt, nr):
    return (vt + vr) ** 2 / (vt ** 2 / (nt - 1) + vr ** 2 / (nr - 1))


def fieller(t_of, df_of, alpha, estimate):
    """The bounds of a ratio: the ρ where the one-sided test at α just rejects (None where there is none)."""
    def solve(f, a, b):
        fa = f(a)
        for _ in range(200):
            m = (a + b) / 2
            fm = f(m)
            if (fm > 0) == (fa > 0):
                a, fa = m, fm
            else:
                b = m
        return (a + b) / 2
    lower_f = lambda r: t_of(r) - t_quantile(1 - alpha, df_of(r))
    upper_f = lambda r: t_of(r) + t_quantile(1 - alpha, df_of(r))
    low = solve(lower_f, mp.mpf(0), estimate) if lower_f(mp.mpf(0)) > 0 else None
    high, hi = None, estimate
    for _ in range(64):
        hi *= 2
        if upper_f(hi) < 0:
            high = solve(upper_f, estimate, hi)
            break
    return low, high


def ratio_tost(t_of, df_of, estimate, hypothesis, lower, upper, level, df=None):
    alpha = 1 - mp.mpf(level)
    tests, ps = [], []
    if hypothesis in ('between', 'greater'):
        t, nu = t_of(lower), df_of(lower)
        tests.append({'limit': num(lower), 't': num(t), 'df': num(nu), 'p': num(t_upper(t, nu))})
        ps.append(t_upper(t, nu))
    if hypothesis in ('between', 'less'):
        t, nu = t_of(upper), df_of(upper)
        tests.append({'limit': num(upper), 't': num(t), 'df': num(nu), 'p': num(1 - t_upper(t, nu))})
        ps.append(1 - t_upper(t, nu))
    d_l, d_u = fieller(t_of, df_of, alpha, estimate)
    result = {'estimate': num(estimate), 'se': None, 'df': num(df), 'tests': tests, 'p': num(max(ps)),
              'lowerLimit': num(lower), 'upperLimit': num(upper)}
    if hypothesis == 'between':
        c = centre(lower, upper, 1)
        result.update(lower=None if d_l is None else num(min(c, d_l)), upper=None if d_u is None else num(max(c, d_u)),
                      lower2=num(d_l), upper2=num(d_u))
    elif hypothesis == 'greater':
        result.update(lower=num(d_l), upper=None, lower2=None, upper2=None)
    else:
        result.update(lower=None, upper=num(d_u), lower2=None, upper2=None)
    return result


def two_sample(test, reference, form='difference', pooled=False, hypothesis='between', lower=None, upper=None, level=0.95, summaries=None):
    if summaries:
        a, b = ({'N': s['n'], 'Mean': mp.mpf(s['mean']), 'StDev': mp.mpf(s['stdev'])} for s in summaries)
        for s in (a, b):
            s['SE Mean'] = s['StDev'] / mp.sqrt(s['N'])
        missing = (None, None)
    else:
        a, b = described([v for v in test if v is not None]), described([v for v in reference if v is not None])
        missing = (test.count(None), reference.count(None))
    shown = a, b
    if form == 'log':
        # The data's own statistics are shown; the test works on their logarithms.
        a, b = (described([mp.log(v) for v in x if v is not None]) for x in (test, reference))
    lo, hi = limits_of(hypothesis, lower, upper)
    vt, vr = a['StDev'] ** 2 / a['N'], b['StDev'] ** 2 / b['N']
    df_pooled = mp.mpf(a['N'] + b['N'] - 2)
    sp = mp.sqrt(((a['N'] - 1) * a['StDev'] ** 2 + (b['N'] - 1) * b['StDev'] ** 2) / df_pooled)
    if form == 'ratio':
        if pooled:
            t_of = lambda r: (a['Mean'] - r * b['Mean']) / (sp * mp.sqrt(mp.mpf(1) / a['N'] + r * r / b['N']))
            df_of = lambda r: df_pooled
        else:
            t_of = lambda r: (a['Mean'] - r * b['Mean']) / mp.sqrt(vt + r * r * vr)
            df_of = lambda r: welch_df(vt, r * r * vr, a['N'], b['N'])
        result = ratio_tost(t_of, df_of, a['Mean'] / b['Mean'], hypothesis, lo, hi, level, df_pooled if pooled else None)
    else:
        d = a['Mean'] - b['Mean']
        se = sp * mp.sqrt(mp.mpf(1) / a['N'] + mp.mpf(1) / b['N']) if pooled else mp.sqrt(vt + vr)
        df = df_pooled if pooled else welch_df(vt, vr, a['N'], b['N'])
        if form == 'log':
            result = {'estimate': num(mp.exp(d)), 'se': num(se), 'df': num(df), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
            result.update(tost(d, se, df, hypothesis, None if lo is None else mp.log(lo), None if hi is None else mp.log(hi), level,
                               one=1, convert=mp.exp, limits=(lo, hi)))
        else:
            result = {'estimate': num(d), 'se': num(se), 'df': num(df), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
            result.update(tost(d, se, df, hypothesis, lo, hi, level))
    result['samples'] = [summary(shown[0], missing[0]), summary(shown[1], missing[1])]
    result['pooled'] = num(sp) if pooled else None
    return result


def two_input(test=None, reference=None, summaries=None, **settings):
    if summaries:
        samples = summaries
    else:
        samples = [{'values': test}, {'values': reference}]
    return {'test': samples[0], 'reference': samples[1], 'form': settings.get('form', 'difference'), 'pooled': settings.get('pooled', False),
            'hypothesis': settings.get('hypothesis', 'between'), 'lower': settings.get('lower'), 'upper': settings.get('upper'),
            'level': settings.get('level', 0.95)}


gears = case('Learn, furnaces ± 1 HRC, Welch', 'two-sample', two_input(NEW, CURRENT, lower=-1, upper=1), two_sample(NEW, CURRENT, lower=-1, upper=1))
assert printed(gears['estimate'], -0.275, 3) and printed(gears['se'], 0.424, 3) and printed(gears['df'], 11.9, 1), gears
assert printed(gears['tests'][0]['t'], 1.71, 2) and printed(gears['tests'][1]['t'], -3.01, 2), gears
assert printed(gears['tests'][0]['p'], 0.057, 3) and printed(gears['tests'][1]['p'], 0.005, 3) and printed(gears['p'], 0.057, 3), gears
assert printed(gears['lower2'], -1.03, 2) and printed(gears['upper2'], 0.48, 2), gears
assert printed(gears['samples'][0]['StDev'], 1.009, 3) and printed(gears['samples'][1]['StDev'], 0.648, 3), gears
for test in gears['tests']:
    scipy = stats.ttest_ind([v - test['limit'] for v in NEW], CURRENT, equal_var=False, alternative='greater' if test['limit'] < 0 else 'less')
    assert close(test['t'], scipy.statistic, 1e-10) and close(test['p'], scipy.pvalue, 1e-10), (test, scipy)
pooled = case('Learn, furnaces ± 1 HRC, pooled', 'two-sample', two_input(NEW, CURRENT, lower=-1, upper=1, pooled=True),
              two_sample(NEW, CURRENT, lower=-1, upper=1, pooled=True))
assert printed(pooled['lower2'], -1.02, 2) and printed(pooled['upper2'], 0.47, 2), pooled
for hypothesis in ['greater', 'less']:
    for p in [False, True]:
        case(f'Learn, furnaces, {hypothesis}, {"pooled" if p else "Welch"}', 'two-sample',
             two_input(NEW, CURRENT, hypothesis=hypothesis, lower=-0.8, upper=0.5, pooled=p, level=0.9),
             two_sample(NEW, CURRENT, hypothesis=hypothesis, lower=-0.8, upper=0.5, pooled=p, level=0.9))
for form, limits in [('ratio', (0.98, 1.02)), ('log', (0.98, 1 / 0.98))]:
    for p in [False, True]:
        for hypothesis in ['between', 'greater', 'less']:
            case(f'Learn, furnaces, {form}, {hypothesis}, {"pooled" if p else "Welch"}', 'two-sample',
                 two_input(NEW, CURRENT, form=form, pooled=p, hypothesis=hypothesis, lower=limits[0], upper=limits[1]),
                 two_sample(NEW, CURRENT, form=form, pooled=p, hypothesis=hypothesis, lower=limits[0], upper=limits[1]))
# Fieller's bounds where the one-sided test at α just rejects.
ratio = two_sample(NEW, CURRENT, form='ratio', lower=0.98, upper=1.02)
a, b = described(NEW), described(CURRENT)
for bound, sign in [(ratio['lower2'], 1), (ratio['upper2'], -1)]:
    r = mp.mpf(bound)
    vt, vr = a['StDev'] ** 2 / 8, r * r * b['StDev'] ** 2 / 8
    t = (a['Mean'] - r * b['Mean']) / mp.sqrt(vt + vr)
    assert abs(t - sign * t_quantile(mp.mpf('0.95'), welch_df(vt, vr, 8, 8))) < 1e-12, (bound, t)
short_new = NEW[:3] + [None] + NEW[3:]
case('Furnaces with a missing value, 99%', 'two-sample', two_input(short_new, CURRENT, lower=-1.5, upper=1.2, level=0.99),
     two_sample(short_new, CURRENT, lower=-1.5, upper=1.2, level=0.99))
summaries = [{'n': 8, 'mean': 44.7875, 'stdev': 1.009}, {'n': 8, 'mean': 45.0625, 'stdev': 0.648}]
case('Summarized furnaces', 'two-sample', two_input(summaries=summaries, lower=-1, upper=1), two_sample(None, None, lower=-1, upper=1, summaries=summaries))
case('Summarized furnaces, ratio, pooled', 'two-sample', two_input(summaries=summaries, form='ratio', pooled=True, lower=0.97, upper=1.03),
     two_sample(None, None, form='ratio', pooled=True, lower=0.97, upper=1.03, summaries=summaries))

# ---- Paired ------------------------------------------------------------------------------------

def paired(test, reference, form='difference', hypothesis='between', lower=None, upper=None, level=0.95):
    pairs = [(mp.mpf(t), mp.mpf(r)) for t, r in zip(test, reference) if t is not None and r is not None]
    st, sr = described([t for t, _ in pairs]), described([r for _, r in pairs])
    if form == 'log':
        # The data's own statistics are shown, and those of ln(test/reference), which the test takes.
        pairs = [(mp.log(t), mp.log(r)) for t, r in pairs]
    n = len(pairs)
    lo, hi = limits_of(hypothesis, lower, upper)
    d = described([t - r for t, r in pairs])
    df = mp.mpf(n - 1)
    if form == 'ratio':
        def t_of(rho):
            s = described([t - rho * r for t, r in pairs])
            return s['Mean'] / s['SE Mean']
        result = ratio_tost(t_of, lambda r: df, st['Mean'] / sr['Mean'], hypothesis, lo, hi, level, df)
    elif form == 'log':
        result = {'estimate': num(mp.exp(d['Mean'])), 'se': num(d['SE Mean']), 'df': num(df), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
        result.update(tost(d['Mean'], d['SE Mean'], df, hypothesis, None if lo is None else mp.log(lo), None if hi is None else mp.log(hi), level,
                           one=1, convert=mp.exp, limits=(lo, hi)))
    else:
        result = {'estimate': num(d['Mean']), 'se': num(d['SE Mean']), 'df': num(df), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
        result.update(tost(d['Mean'], d['SE Mean'], df, hypothesis, lo, hi, level))
    result['samples'] = [summary(st), summary(sr), summary(d)]
    result['missing'] = max(len(test), len(reference)) - n
    return result


def paired_input(test, reference, **settings):
    return {'test': test, 'reference': reference, 'form': settings.get('form', 'difference'), 'hypothesis': settings.get('hypothesis', 'between'),
            'lower': settings.get('lower'), 'upper': settings.get('upper'), 'level': settings.get('level', 0.95)}


paint = case('Learn, gauge against cross-section ± 1.5 µm', 'paired', paired_input(GAUGE, SECTION, lower=-1.5, upper=1.5),
             paired(GAUGE, SECTION, lower=-1.5, upper=1.5))
assert printed(paint['estimate'], 0.417, 3) and printed(paint['samples'][2]['StDev'], 1.099, 3) and printed(paint['se'], 0.317, 3), paint
assert printed(paint['tests'][0]['t'], 6.04, 2) and printed(paint['tests'][1]['t'], -3.41, 2) and printed(paint['p'], 0.003, 3), paint
assert printed(paint['lower2'], -0.15, 2) and printed(paint['upper2'], 0.99, 2), paint
for form, limits in [('difference', (-1, 2)), ('ratio', (0.97, 1.04)), ('log', (0.97, 1.04))]:
    for hypothesis in ['between', 'greater', 'less']:
        case(f'Learn, gauge, {form}, {hypothesis}', 'paired', paired_input(GAUGE, SECTION, form=form, hypothesis=hypothesis, lower=limits[0], upper=limits[1], level=0.9),
             paired(GAUGE, SECTION, form=form, hypothesis=hypothesis, lower=limits[0], upper=limits[1], level=0.9))
gauge_gap, section_gap = GAUGE[:5] + [None] + GAUGE[6:], SECTION[:9] + [None] + SECTION[10:] + [33.0]
case('Gauge with missing values', 'paired', paired_input(gauge_gap, section_gap, lower=-1.5, upper=1.5), paired(gauge_gap, section_gap, lower=-1.5, upper=1.5))

# ---- 2×2 crossover -----------------------------------------------------------------------------

def crossover(rows, form='difference', hypothesis='between', lower=None, upper=None, level=0.95):
    """rows: (subject, sequence, period 1, period 2), the sequence 'RT' (reference first) or 'TR'."""
    f = mp.log if form == 'log' else mp.mpf
    pd = {'RT': [], 'TR': []}
    totals = {'RT': [], 'TR': []}
    for _, sequence, y1, y2 in rows:
        pd[sequence].append((f(y1) - f(y2)) / 2)
        totals[sequence].append(f(y1) + f(y2))
    rt, tr = described(pd['RT']), described(pd['TR'])
    n1, n2 = rt['N'], tr['N']
    df = mp.mpf(n1 + n2 - 2)
    pooled = lambda a, b: mp.sqrt(((a['N'] - 1) * a['StDev'] ** 2 + (b['N'] - 1) * b['StDev'] ** 2) / df)
    s_pd = pooled(rt, tr)
    se = s_pd * mp.sqrt(mp.mpf(1) / n1 + mp.mpf(1) / n2)
    d = tr['Mean'] - rt['Mean']
    lo, hi = limits_of(hypothesis, lower, upper)
    if form == 'log':
        result = {'estimate': num(mp.exp(d)), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
        result.update(tost(d, se, df, hypothesis, None if lo is None else mp.log(lo), None if hi is None else mp.log(hi), level,
                           one=1, convert=mp.exp, limits=(lo, hi)))
    else:
        result = {'estimate': num(d), 'lowerLimit': num(lo), 'upperLimit': num(hi)}
        result.update(tost(d, se, df, hypothesis, lo, hi, level))
    result.update(se=num(se), df=num(df), pooled=num(s_pd))
    period = -(rt['Mean'] + tr['Mean'])
    t = period / se
    result['period'] = {'estimate': num(period), 'se': num(se), 't': num(t), 'df': num(df), 'p': num(2 * t_upper(abs(t), df))}
    a, b = described(totals['RT']), described(totals['TR'])
    se_c = pooled(a, b) * mp.sqrt(mp.mpf(1) / n1 + mp.mpf(1) / n2)
    carry = a['Mean'] - b['Mean']
    t = carry / se_c
    result['carryover'] = {'estimate': num(carry), 'se': num(se_c), 't': num(t), 'df': num(df), 'p': num(2 * t_upper(abs(t), df))}
    result['sequences'] = [summary(rt), summary(tr)]
    return result


def crossover_input(rows, missing=(), **settings):
    """Stacked columns: response, subject, period and treatment (levels R = 0, T = 1), as factors
    of level indices; `missing` names (subject, period) cells left without a response."""
    response, subject, period, treatment = [], [], [], []
    subjects = sorted({row[0] for row in rows})
    for number, sequence, y1, y2 in rows:
        for p, y in [(0, y1), (1, y2)]:
            response.append(None if (number, p) in missing else y)
            subject.append(subjects.index(number))
            period.append(p)
            treatment.append(0 if sequence[p] == 'R' else 1)
    return {'response': response, 'subject': {'levels': len(subjects), 'of': subject}, 'period': {'levels': 2, 'of': period},
            'treatment': {'levels': 2, 'of': treatment}, 'test': 1, 'form': settings.get('form', 'difference'),
            'hypothesis': settings.get('hypothesis', 'between'), 'lower': settings.get('lower'), 'upper': settings.get('upper'),
            'level': settings.get('level', 0.95)}


lathes = crossover(LATHES, lower=-20, upper=20)
lathes['dropped'] = 0
case('Learn, coolants ± 20 parts', 'crossover', crossover_input(LATHES, lower=-20, upper=20), lathes)
assert printed(lathes['estimate'], -1.83, 2) and printed(lathes['se'], 3.92, 2) and printed(lathes['pooled'], 6.791, 3), lathes
assert printed(lathes['tests'][0]['t'], 4.63, 2) and printed(lathes['tests'][1]['t'], -5.57, 2) and lathes['p'] < 0.001, lathes
assert printed(lathes['period']['estimate'], 13.5, 1) and printed(lathes['period']['t'], 3.44, 2) and printed(lathes['period']['p'], 0.006, 3), lathes
assert printed(lathes['carryover']['t'], -1.64, 2) and printed(lathes['carryover']['p'], 0.13, 2), lathes
assert printed(lathes['lower2'], -8.9, 1) and printed(lathes['upper2'], 5.3, 1), lathes
assert printed(lathes['sequences'][0]['Mean'], -5.833, 3) and printed(lathes['sequences'][1]['Mean'], -7.667, 3), lathes
for form, limits in [('difference', (-10, 15)), ('log', (0.95, 1 / 0.95))]:
    for hypothesis in ['between', 'greater', 'less']:
        expected = crossover(LATHES, form=form, hypothesis=hypothesis, lower=limits[0], upper=limits[1], level=0.9)
        expected['dropped'] = 0
        case(f'Learn, coolants, {form}, {hypothesis}', 'crossover',
             crossover_input(LATHES, form=form, hypothesis=hypothesis, lower=limits[0], upper=limits[1], level=0.9), expected)
# Lathe 5 loses its period 2 value, so it is left out.
expected = crossover([row for row in LATHES if row[0] != 5], lower=-20, upper=20)
expected['dropped'] = 1
case('Coolants with a missing value', 'crossover', crossover_input(LATHES, missing={(5, 1)}, lower=-20, upper=20), expected)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
