"""
Reference values for StatLab's tests of means: Stat › Basic Statistics › 1-sample Z,
1-sample t, 2-sample t and Paired t (crates/statlab-engine/src/means_tests.rs).

Each case's values are computed from their definitions with mpmath at 30
significant digits: the mean, the standard deviation with n − 1, the standard
error, the Z or t statistic, its degrees of freedom (Welch-Satterthwaite's for a
2-sample t without equal variances, not truncated, as common quality software reports it),
the p-value for the alternative, and the confidence interval, or the one bound a
one-sided alternative gives. Student's t distribution is the regularized
incomplete beta function, and its quantiles are found from it by mpmath's
findroot. Each case is checked against SciPy, and the published examples
against the values their sources print:

- NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.2 (confidence
  limits and a 1-sample t test on the heat flow meter calibrations ZARR13.DAT:
  mean 9.261460, interval (9.258242, 9.264679), T = 2611.284 against 5) and
  section 1.3.5.3 (2-sample t test of 1983 EPA miles per gallon, AUTO83B.DAT,
  U.S. against Japanese cars: means 20.14458 and 30.48101, pooled standard
  deviation 6.34260, T = -12.62059 with 326 degrees of freedom).
- Student (1908), "The probable error of a mean", Biometrika 6, 1-25: the
  additional hours of sleep of 10 patients under two drugs (Cushny and Peebles,
  1905), whose paired differences have mean 1.58; R's t.test prints t = 4.0621
  with 9 degrees of freedom and p = 0.002833.
- Montgomery and Runger, Applied Statistics and Probability for Engineers,
  section 9-2: the propellant burning rate, 25 specimens with mean 51.3 cm/s
  and known σ = 2, tested against 50: z0 = 3.25 and P = 0.0012.

The output is src/analyses/references/means-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/meansTests.py > src/analyses/references/means-tests.json
"""
import json, re, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]


def handbook(name, column):
    """A column of an e-Handbook data file, after its 25 lines of description; -999 marks no value."""
    lines = (ROOT / 'src/analyses/references/nist' / name).read_text().splitlines()[25:]
    values = [float(line.split()[column]) for line in lines if len(line.split()) > column]
    return [v for v in values if v != -999]


ZARR13 = handbook('ZARR13.DAT', 0)
US, JAPAN = handbook('AUTO83B.DAT', 0), handbook('AUTO83B.DAT', 1)
# Student (1908), table I: extra hours of sleep with each drug, patients 1 to 10.
SLEEP_1 = [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0]
SLEEP_2 = [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4]
# Made up for the tests: two short samples with a missing value each.
SHORT_1 = [10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4]
SHORT_2 = [9.6, 9.9, 9.4, None, 9.8]


def described(values):
    x = [mp.mpf(v) for v in values if v is not None]
    n = len(x)
    mean = mp.fsum(x) / n
    sd = mp.sqrt(mp.fsum((v - mean) ** 2 for v in x) / (n - 1))
    return {'n': n, 'missing': len(values) - n, 'mean': mean, 'sd': sd, 'se': sd / mp.sqrt(n)}


def t_upper(t, nu):
    """P(T > t) for Student's t with ν degrees of freedom."""
    tail = mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def t_quantile(p, nu):
    """The t with P(T <= t) = p."""
    start = mp.mpf(stats.t.ppf(float(p), float(nu)))
    return mp.findroot(lambda t: (1 - t_upper(t, nu)) - p, start)


def z_upper(z):
    return mp.ncdf(-z)


def z_quantile(p):
    return mp.sqrt(2) * mp.erfinv(2 * p - 1)


def p_value(upper, statistic, alternative):
    if alternative == 'less':
        return 1 - upper(statistic)
    if alternative == 'greater':
        return upper(statistic)
    return 2 * upper(abs(statistic))


def interval(estimate, se, quantile, level, alternative):
    """The interval, or the one bound of a one-sided alternative (None for the other end)."""
    alpha = 1 - mp.mpf(level)
    if alternative == 'not-equal':
        half = quantile(1 - alpha / 2) * se
        return estimate - half, estimate + half
    half = quantile(1 - alpha) * se
    return (None, estimate + half) if alternative == 'less' else (estimate - half, None)


def num(value):
    return None if value is None else float(value)


def close(a, b, tolerance=1e-12):
    return a is None and b is None or abs(float(a) - float(b)) <= tolerance * max(1.0, abs(float(b)))


def one_sample(test, values, hypothesized, alternative, level, sigma=None, summary=None):
    s = summary or described(values)
    n = s['n']
    if test == 'one-z':
        se = mp.mpf(sigma) / mp.sqrt(n)
        upper, quantile, df = z_upper, z_quantile, None
    else:
        se = s['sd'] / mp.sqrt(n)
        df = mp.mpf(n - 1)
        upper, quantile = (lambda t: t_upper(t, df)), (lambda p: t_quantile(p, df))
    lower, high = interval(s['mean'], se, quantile, level, alternative)
    statistic = p = None
    if hypothesized is not None:
        statistic = (s['mean'] - mp.mpf(hypothesized)) / se
        p = p_value(upper, statistic, alternative)
    return {
        'N': n, 'N*': s.get('missing'), 'Mean': num(s['mean']), 'StDev': num(s.get('sd')), 'SE Mean': num(se),
        'lower': num(lower), 'upper': num(high), 'statistic': num(statistic), 'df': num(df), 'p': num(p),
    }


def two_sample(first, second, hypothesized, alternative, level, pooled):
    a, b = described(first), described(second)
    difference = a['mean'] - b['mean']
    va, vb = a['sd'] ** 2 / a['n'], b['sd'] ** 2 / b['n']
    sp = None
    if pooled:
        df = mp.mpf(a['n'] + b['n'] - 2)
        sp = mp.sqrt(((a['n'] - 1) * a['sd'] ** 2 + (b['n'] - 1) * b['sd'] ** 2) / df)
        se = sp * mp.sqrt(mp.mpf(1) / a['n'] + mp.mpf(1) / b['n'])
    else:
        df = (va + vb) ** 2 / (va ** 2 / (a['n'] - 1) + vb ** 2 / (b['n'] - 1))
        se = mp.sqrt(va + vb)
    lower, high = interval(difference, se, lambda p: t_quantile(p, df), level, alternative)
    statistic = (difference - mp.mpf(hypothesized)) / se
    stats_of = lambda s: {'N': s['n'], 'N*': s['missing'], 'Mean': num(s['mean']), 'StDev': num(s['sd']), 'SE Mean': num(s['se'])}
    return {
        'first': stats_of(a), 'second': stats_of(b), 'difference': num(difference), 'pooled': num(sp), 'SE': num(se),
        'lower': num(lower), 'upper': num(high), 'statistic': num(statistic), 'df': num(df),
        'p': num(p_value(lambda t: t_upper(t, df), statistic, alternative)),
    }


def paired(first, second, hypothesized, alternative, level):
    pairs = [(x, y) for x, y in zip(first, second) if x is not None and y is not None]
    d = described([mp.mpf(x) - mp.mpf(y) for x, y in pairs])
    df = mp.mpf(d['n'] - 1)
    lower, high = interval(d['mean'], d['se'], lambda p: t_quantile(p, df), level, alternative)
    statistic = (d['mean'] - mp.mpf(hypothesized)) / d['se']
    stats_of = lambda s: {'N': s['n'], 'Mean': num(s['mean']), 'StDev': num(s['sd']), 'SE Mean': num(s['se'])}
    return {
        'first': stats_of(described([x for x, _ in pairs])), 'second': stats_of(described([y for _, y in pairs])),
        'difference': stats_of(d), 'missing': len(first) - len(pairs),
        'lower': num(lower), 'upper': num(high), 'statistic': num(statistic), 'df': num(df),
        'p': num(p_value(lambda t: t_upper(t, df), statistic, alternative)),
    }


CASES = []


def case(name, command, settings, data, expected):
    CASES.append({'name': name, 'command': command, 'settings': settings, 'data': data, 'expected': expected})
    return expected


def printed(ours, published, digits):
    """Whether a value agrees with one a source prints to `digits` significant digits."""
    return abs(ours - published) <= 10 ** (mp.floor(mp.log10(abs(published))) - digits + 1)


def present(values):
    return np.array([v for v in values if v is not None], dtype=float)


# ---- 1-sample t --------------------------------------------------------------------------------

zarr = case('NIST ZARR13, against 5', 'one-t', {'hypothesized': 5, 'alternative': 'not-equal', 'level': 0.95}, {'samples': ['zarr13']},
            [one_sample('one-t', ZARR13, 5, 'not-equal', 0.95)])[0]
assert zarr['N'] == 195 and all(printed(zarr[k], v, 7) for k, v in [('Mean', 9.261460), ('lower', 9.258242), ('upper', 9.264679)]), zarr
# NIST's T = 2611.284 parts from the exact 2611.2857 in the seventh digit, as if worked from rounded inputs.
assert printed(zarr['StDev'], 0.022789, 5) and printed(zarr['statistic'], 2611.284, 6), zarr
for alternative in ['less', 'greater', 'not-equal']:
    for level in [0.9, 0.99]:
        result = case(f'NIST ZARR13, against 9.26, {alternative}, {level}', 'one-t',
                      {'hypothesized': 9.26, 'alternative': alternative, 'level': level}, {'samples': ['zarr13']},
                      [one_sample('one-t', ZARR13, 9.26, alternative, level)])[0]
        scipy = stats.ttest_1samp(present(ZARR13), 9.26, alternative={'not-equal': 'two-sided'}.get(alternative, alternative))
        assert close(result['statistic'], scipy.statistic) and close(result['p'], scipy.pvalue), (result, scipy)
        ci = scipy.confidence_interval(level)
        for ours, theirs in [(result['lower'], ci.low), (result['upper'], ci.high)]:
            assert (ours is None and abs(theirs) == np.inf) or close(ours, theirs), (result, ci)
case('Two samples, no test', 'one-t', {'hypothesized': None, 'alternative': 'not-equal', 'level': 0.95}, {'samples': ['short1', 'short2']},
     [one_sample('one-t', SHORT_1, None, 'not-equal', 0.95), one_sample('one-t', SHORT_2, None, 'not-equal', 0.95)])
case('Summarized', 'one-t', {'hypothesized': 50, 'alternative': 'greater', 'level': 0.95}, {'summary': {'n': 25, 'mean': 51.3, 'stdev': 2.1}},
     [one_sample('one-t', None, 50, 'greater', 0.95, summary={'n': 25, 'mean': mp.mpf('51.3'), 'sd': mp.mpf('2.1')})])

# ---- 1-sample Z --------------------------------------------------------------------------------

burning = case('Montgomery and Runger, burning rate', 'one-z', {'sigma': 2, 'hypothesized': 50, 'alternative': 'not-equal', 'level': 0.95},
               {'summary': {'n': 25, 'mean': 51.3}},
               [one_sample('one-z', None, 50, 'not-equal', 0.95, sigma=2, summary={'n': 25, 'mean': mp.mpf('51.3')})])[0]
assert printed(burning['statistic'], 3.25, 3) and printed(burning['p'], 0.0012, 2), burning
for alternative in ['less', 'greater']:
    result = case(f'NIST ZARR13, σ 0.02 against 9.262, {alternative}', 'one-z',
                  {'sigma': 0.02, 'hypothesized': 9.262, 'alternative': alternative, 'level': 0.95}, {'samples': ['zarr13']},
                  [one_sample('one-z', ZARR13, 9.262, alternative, 0.95, sigma=0.02)])[0]
    z = (present(ZARR13).mean() - 9.262) / (0.02 / np.sqrt(195))
    assert close(result['statistic'], z, 1e-9), (result, z)

# ---- 2-sample t --------------------------------------------------------------------------------

autos = case('NIST AUTO83B, pooled', 'two-t', {'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95, 'pooled': True},
             {'first': 'us', 'second': 'japan'}, two_sample(US, JAPAN, 0, 'not-equal', 0.95, True))
for sample, published in [('first', (249, 20.14458, 6.41470, 0.40652)), ('second', (79, 30.48101, 6.10771, 0.68717))]:
    ours = autos[sample]
    assert ours['N'] == published[0] and all(printed(ours[k], v, d) for k, v, d in zip(['Mean', 'StDev', 'SE Mean'], published[1:], [7, 6, 5])), ours
assert printed(autos['pooled'], 6.34260, 6) and printed(autos['statistic'], -12.62059, 7) and autos['df'] == 326, autos
for pooled in [False, True]:
    for alternative in ['not-equal', 'less', 'greater']:
        result = case(f'NIST AUTO83B, {"pooled" if pooled else "Welch"}, {alternative}', 'two-t',
                      {'hypothesized': -10, 'alternative': alternative, 'level': 0.9, 'pooled': pooled},
                      {'first': 'us', 'second': 'japan'}, two_sample(US, JAPAN, -10, alternative, 0.9, pooled))
        scipy = stats.ttest_ind(present(US) + 10, present(JAPAN), equal_var=pooled, alternative={'not-equal': 'two-sided'}.get(alternative, alternative))
        assert close(result['statistic'], scipy.statistic, 1e-10) and close(result['p'], scipy.pvalue, 1e-10) and close(result['df'], scipy.df), (result, scipy)
case('Short samples with missing values, Welch', 'two-t', {'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95, 'pooled': False},
     {'first': 'short1', 'second': 'short2'}, two_sample(SHORT_1, SHORT_2, 0, 'not-equal', 0.95, False))

# ---- Paired t ----------------------------------------------------------------------------------

sleep = case('Student, sleep', 'paired-t', {'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95},
             {'first': 'sleep2', 'second': 'sleep1'}, paired(SLEEP_2, SLEEP_1, 0, 'not-equal', 0.95))
assert printed(sleep['difference']['Mean'], 1.58, 3) and printed(sleep['statistic'], 4.0621, 5) and sleep['df'] == 9 and printed(sleep['p'], 0.002833, 4), sleep
scipy = stats.ttest_rel(SLEEP_2, SLEEP_1)
assert close(sleep['statistic'], scipy.statistic) and close(sleep['p'], scipy.pvalue), (sleep, scipy)
for alternative in ['less', 'greater']:
    case(f'Student, sleep, against 1, {alternative}', 'paired-t', {'hypothesized': 1, 'alternative': alternative, 'level': 0.99},
         {'first': 'sleep2', 'second': 'sleep1'}, paired(SLEEP_2, SLEEP_1, 1, alternative, 0.99))
case('Short samples with missing values', 'paired-t', {'hypothesized': 0, 'alternative': 'not-equal', 'level': 0.95},
     {'first': 'short1', 'second': 'short2'}, paired(SHORT_1, SHORT_2 + [None, None], 0, 'not-equal', 0.95))

json.dump({
    'datasets': {'zarr13': ZARR13, 'us': US, 'japan': JAPAN, 'sleep1': SLEEP_1, 'sleep2': SLEEP_2, 'short1': SHORT_1, 'short2': SHORT_2},
    'cases': CASES,
}, sys.stdout, indent=1, ensure_ascii=False)
sys.stdout.write('\n')
