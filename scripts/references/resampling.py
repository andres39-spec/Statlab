"""
Reference values for StatLab's Stat › Resampling: the 1-sample bootstrap,
the 2-sample bootstrap and the randomization test
(crates/statlab-engine/src/resampling.rs), and NumPy's default generator,
which statlab-core's numpy_random.rs follows draw for draw.

Every resample comes from numpy.random.default_rng(seed), so the engine's
results are reproducible here exactly:

- 1-sample bootstrap: rng.integers(0, n, size=(B, n)) picks the B resamples
  of a column's n values, and NumPy works the statistic out along each row
  (mean, median, std and var with ddof=1, sum, min, max). The bootstrap
  distribution's mean and standard deviation (ddof=1), and the percentile
  interval as common quality software's help defines it: the order statistics x(l) and
  x(u) of the B sorted values, from 1, with l = B·α/2 and u = B·(1 − α/2)
  (B·α or B·(1 − α) for a bound), linearly interpolated when not whole, and
  none when l < 1 (fewer than 40 resamples for 95%).
- 2-sample bootstrap: the first sample's B resamples, then the second's,
  from the same generator, and the difference of their means or medians,
  first less second.
- Randomization test: the pooled values split again into groups of the two
  sizes, every split (itertools.combinations) when there are at most a
  million and at most 20 million values to look at, otherwise B shuffles
  (rng.permutation(N), the first n₁ positions the first group). The p-value
  is the share of splits at least as extreme as the observed one, decided
  here in exact fractions of the decimals as typed (each double's shortest
  digits, its repr): n₁n₂·D = n₂·ΣA − n₁·ΣB for means, 2D for medians. The
  engine decides on doubles, taking differences within 2⁻⁴⁶ of the largest
  value as equal, which must count the same splits. The differences shown
  (the histogram, their mean) are worked as the engine does: each mean a
  correctly rounded sum (math.fsum) over the count.

The Learn articles' worked examples are reproduced to the digits they
print: the repair times' median interval of 8.0 to 16.0 and mean interval of
10.7 to 22.5 minutes (seed 2026), the changeovers' differences in medians
(−26.0 to −3.0) and means (−25.4 to −7.7), and the coatings' 506 of 12,870
splits (p = 0.039), 403 of 10,000 shuffles and 253 splits one-sided.

Run: python scripts/references/resampling.py > src/analyses/references/resampling.json
"""

import itertools
import json
import math
import sys
from fractions import Fraction

import numpy as np

np.seterr(over='ignore', invalid='ignore')

MOST_RESAMPLES = 1_000_000
MOST_DRAWS = 100_000_000
EXACT_SPLITS = 1_000_000
EXACT_WORK = 20_000_000
MOST_SEED = 2**53 - 1

CASES = []


def case(name, command, input, output):
    CASES.append({'name': name, 'command': command, 'input': input, 'output': output})
    return output


def refusal(name, command, input, message):
    CASES.append({'name': name, 'command': command, 'input': input, 'error': message})


# ---- The generator ------------------------------------------------------------------------------

GENERATOR = []
for seed in [0, 1, 2026, 2**32 + 5, 2**53 - 1]:
    g = np.random.default_rng(seed)
    raw = [str(int(v)) for v in g.bit_generator.random_raw(3)]
    ints = [int(v) for n in [1, 2, 7, 20, 1000, 2**31 + 3, 2**32] for v in g.integers(0, n, size=5)]
    perm = [int(v) for v in g.permutation(10)]
    perm37 = [int(v) for v in g.permutation(37)]
    GENERATOR.append({
        'seed': seed,
        'pool': [int(v) for v in np.random.SeedSequence(seed).pool],
        # As text: 64-bit outputs past 2^53 do not survive JSON's doubles.
        'raw': raw,
        'integers': ints,
        'permutation10': perm,
        'permutation37': perm37,
    })


# ---- Shared parts -------------------------------------------------------------------------------

def present(values):
    return [v for v in values if v is not None]


def missing(values):
    return sum(v is None for v in values)


def finite(value):
    return float(value) if math.isfinite(value) else None


def observed(values):
    """A sample's statistics; one past the largest double is missing."""
    x = np.array(present(values), dtype=float)
    n = x.size
    with np.errstate(over='ignore', invalid='ignore'):
        variance = finite(x.var(ddof=1)) if n > 1 else None
        return {
            'N': n,
            'missing': missing(values),
            'mean': finite(x.mean()),
            'stdev': math.sqrt(variance) if variance is not None else None,
            'variance': variance,
            'sum': finite(x.sum()),
            'minimum': float(x.min()),
            'median': finite(np.median(x)),
            'maximum': float(x.max()),
        }


def nice(raw):
    power = 10 ** math.floor(math.log10(raw))
    for unit in (1, 2, 5, 10):
        if raw <= unit * power * (1 + 1e-9):
            return unit * power


def histogram(data, resolution=0.0):
    """The bars of StatLab's histograms (statlab-engine's parts.rs)."""
    n = data.size
    lo, hi = data[0], data[-1]
    if hi > lo:
        width = max(nice((hi - lo) / min(25, max(5, math.ceil(math.sqrt(n))))), resolution)
        smaller = float(f"{width * (0.4 if round(width / 10 ** math.floor(math.log10(width) + 1e-9)) == 5 else 0.5):.12g}")
        if round(hi / width) - round(lo / width) + 1 < 5 and smaller >= resolution * (1 - 1e-9):
            width = smaller
    else:
        width = max(resolution, nice(abs(lo) * 0.1) if lo else 1)
    first = round(lo / width) * width - width / 2
    bars = int(round((round(hi / width) * width + width / 2 - first) / width))
    digits = max(0, 1 - math.floor(math.log10(width)))
    edges = [round(first + i * width, digits) for i in range(bars + 1)]
    index = np.searchsorted(np.array(edges), data, side='right') - 1
    counts = np.bincount(np.clip(index, 0, bars - 1), minlength=bars)
    return {'edges': [float(e) for e in edges], 'counts': [int(c) for c in counts]}


def order_statistic(s, pos):
    if pos < 1:
        return None
    y = math.trunc(pos)
    z = pos - y
    if y > len(s):
        return None
    if z == 0:
        return float(s[y - 1])
    if y >= len(s):
        return None
    return float(s[y - 1] + z * (s[y] - s[y - 1]))


def interval(s, level, kind):
    b = len(s)
    alpha = 1 - level
    if kind == 'two-sided':
        lower, upper = order_statistic(s, b * alpha / 2), order_statistic(s, b * (1 - alpha / 2))
        return (lower, upper) if lower is not None and upper is not None else (None, None)
    if kind == 'lower':
        return order_statistic(s, b * alpha), None
    return None, (None if b * alpha < 1 else order_statistic(s, b * (1 - alpha)))


def distribution(stats, level, kind):
    stats = np.asarray(stats, dtype=float)
    assert np.isfinite(stats).all()
    s = np.sort(stats)
    lower, upper = interval(s, level, kind)
    return {
        'resamples': int(stats.size),
        'average': finite(stats.mean()),
        'stdev': finite(stats.std(ddof=1)) if stats.size > 1 else None,
        'lower': lower,
        'upper': upper,
        'bins': histogram(s),
    }


def statistic_rows(statistic, resamples):
    """The statistic along each resample (a row)."""
    return {
        'mean': lambda: resamples.mean(axis=1),
        'median': lambda: np.median(resamples, axis=1),
        'stdev': lambda: resamples.std(axis=1, ddof=1),
        'variance': lambda: resamples.var(axis=1, ddof=1),
        'sum': lambda: resamples.sum(axis=1),
        'minimum': lambda: resamples.min(axis=1),
        'maximum': lambda: resamples.max(axis=1),
    }[statistic]()


def statistic_of(statistic, x):
    return float(statistic_rows(statistic, x.reshape(1, -1))[0])


# ---- 1-sample and 2-sample bootstrap ------------------------------------------------------------

def bootstrap_one(samples, statistic, resamples, seed, level, kind):
    rows = []
    for values in samples:
        x = np.array(present(values), dtype=float)
        rng = np.random.default_rng(seed)
        boot = x[rng.integers(0, x.size, size=(resamples, x.size))]
        rows.append({
            'observed': observed(values),
            'statistic': statistic_of(statistic, x),
            'bootstrap': distribution(statistic_rows(statistic, boot), level, kind),
        })
    return {'samples': rows}


def bootstrap_two(first, second, statistic, resamples, seed, level, kind):
    x, y = np.array(present(first), dtype=float), np.array(present(second), dtype=float)
    rng = np.random.default_rng(seed)
    bx = statistic_rows(statistic, x[rng.integers(0, x.size, size=(resamples, x.size))])
    by = statistic_rows(statistic, y[rng.integers(0, y.size, size=(resamples, y.size))])
    return {
        'first': observed(first),
        'second': observed(second),
        'statistic': statistic_of(statistic, x) - statistic_of(statistic, y),
        'bootstrap': distribution(bx - by, level, kind),
    }


# ---- Randomization test -------------------------------------------------------------------------

def unit_shift(values):
    largest = max((abs(v) for v in values), default=0.0)
    if largest == 0 or 2.0**-128 <= largest <= 2.0**128:
        return 0
    return -math.floor(math.log2(largest))


def middle_pair(group):
    s = sorted(group)
    k = len(s)
    return s[(k - 1) // 2], s[k // 2]


def shown_difference(statistic, a, b, shift):
    """D as the engine shows it: on the values times 2^shift, then scaled back."""
    a = [math.ldexp(v, shift) for v in a]
    b = [math.ldexp(v, shift) for v in b]
    if statistic == 'mean':
        d = math.fsum(a) / len(a) - math.fsum(b) / len(b)
    else:
        (a1, a2), (b1, b2) = middle_pair(a), middle_pair(b)
        m1 = a1 if a1 == a2 else (a1 + a2) / 2
        m2 = b1 if b1 == b2 else (b1 + b2) / 2
        d = m1 - m2
    return math.ldexp(d, -shift)


def exact_difference(statistic, a, b):
    """n₁n₂·D or 2D, exactly, in the decimals as typed."""
    a, b = [Fraction(repr(v)) for v in a], [Fraction(repr(v)) for v in b]
    if statistic == 'mean':
        return len(b) * sum(a) - len(a) * sum(b)
    (a1, a2), (b1, b2) = middle_pair(a), middle_pair(b)
    return (a1 + a2) - (b1 + b2)


def as_extreme(k, k0, alternative):
    if alternative == 'greater':
        return k >= k0
    if alternative == 'less':
        return k <= k0
    return abs(k) >= abs(k0)


def randomization(first, second, statistic, alternative, method, resamples, seed):
    a, b = present(first), present(second)
    pooled = a + b
    n, n1 = len(pooled), len(a)
    shift = unit_shift(pooled)
    k0 = exact_difference(statistic, a, b)
    d0 = shown_difference(statistic, a, b, shift)
    splits = math.comb(n, n1)
    exact = method == 'auto' and splits <= EXACT_SPLITS and splits * n <= EXACT_WORK
    ds, count = [], 0

    def look(chosen):
        nonlocal count
        inside = set(chosen)
        g1 = [pooled[i] for i in range(n) if i in inside]
        g2 = [pooled[i] for i in range(n) if i not in inside]
        ds.append(shown_difference(statistic, g1, g2, shift))
        count += as_extreme(exact_difference(statistic, g1, g2), k0, alternative)

    if exact:
        for chosen in itertools.combinations(range(n), n1):
            look(chosen)
    else:
        rng = np.random.default_rng(seed)
        for _ in range(resamples):
            look(rng.permutation(n)[:n1].tolist())
    total = len(ds)
    p = count / total
    d = np.array(ds)
    return {
        'first': observed(first),
        'second': observed(second),
        'statistic': d0,
        'method': 'exact' if exact else 'sampled',
        'splits': total,
        'extreme': count,
        'p': p,
        'error': None if exact else math.sqrt(p * (1 - p) / total),
        'average': finite(d.mean()),
        'stdev': finite(d.std(ddof=1)) if total > 1 else None,
        'bins': histogram(np.sort(d)),
    }


# ---- The cases ----------------------------------------------------------------------------------

def one(name, samples, statistic, resamples=10000, seed=2026, level=0.95, kind='two-sided'):
    input = {'samples': samples, 'statistic': statistic, 'resamples': resamples, 'seed': seed, 'level': level, 'interval': kind}
    return case(name, 'stat.resampling.bootstrap-one', input, bootstrap_one(samples, statistic, resamples, seed, level, kind))


def two(name, first, second, statistic, resamples=10000, seed=2026, level=0.95, kind='two-sided'):
    input = {'first': first, 'second': second, 'statistic': statistic, 'resamples': resamples, 'seed': seed, 'level': level, 'interval': kind}
    return case(name, 'stat.resampling.bootstrap-two', input, bootstrap_two(first, second, statistic, resamples, seed, level, kind))


def shuffle(name, first, second, statistic='mean', alternative='not-equal', method='auto', resamples=10000, seed=2026):
    input = {'first': first, 'second': second, 'statistic': statistic, 'alternative': alternative, 'method': method,
             'resamples': resamples, 'seed': seed}
    return case(name, 'stat.resampling.randomization', input,
                randomization(first, second, statistic, alternative, method, resamples, seed))


# The Learn articles' worked examples.
STOPS = [8.0, 11.0, 38.0, 19.0, 4.0, 12.0, 8.0, 13.0, 4.0, 14.0, 14.0, 36.0, 15.0, 17.0, 4.0, 58.0, 3.0, 26.0, 10.0, 6.0]
median = one('Learn: repair times, the median', [STOPS], 'median')['samples'][0]
assert (median['bootstrap']['lower'], median['bootstrap']['upper']) == (8.0, 16.0), median
assert round(median['bootstrap']['stdev'], 2) == 2.12 and median['statistic'] == 12.5
mean = one('Learn: repair times, the mean', [STOPS], 'mean')['samples'][0]
# 10.65 and 22.45, which the article rounds half up to 10.7 and 22.5.
assert (mean['bootstrap']['lower'], mean['bootstrap']['upper']) == (213 / 20, 449 / 20), mean
assert round(mean['bootstrap']['stdev'], 2) == 3.03
OLD = [32.0, 26.0, 39.0, 49.0, 63.0, 44.0, 35.0, 32.0, 55.0, 74.0, 46.0, 27.0, 30.0, 74.0, 45.0]
NEW = [17.0, 31.0, 21.0, 26.0, 27.0, 25.0, 39.0, 31.0, 26.0, 37.0, 43.0, 18.0]
medians = two('Learn: changeovers, old less new, medians', OLD, NEW, 'median')
assert (medians['bootstrap']['lower'], medians['bootstrap']['upper']) == (3.0, 26.0) and medians['statistic'] == 17.5, medians
assert round(medians['bootstrap']['stdev'], 1) == 6.2
means = two('Learn: changeovers, old less new, means', OLD, NEW, 'mean')
assert (round(means['bootstrap']['lower'], 1), round(means['bootstrap']['upper'], 1)) == (7.7, 25.4), means
assert round(means['bootstrap']['stdev'], 1) == 4.5
A = [14.0, 15.3, 12.9, 10.7, 12.2, 10.4, 14.3, 20.9]
B = [9.5, 9.1, 12.7, 12.2, 11.4, 8.3, 10.9, 13.6]
coatings = shuffle('Learn: coatings, every split', A, B)
assert (coatings['splits'], coatings['extreme'], round(coatings['p'], 3)) == (12870, 506, 0.039), coatings
sampled = shuffle('Learn: coatings, 10,000 shuffles', A, B, method='sampled')
assert (sampled['splits'], sampled['extreme']) == (10000, 403), sampled
greater = shuffle('Learn: coatings, A above B', A, B, alternative='greater')
assert greater['extreme'] == 253, greater
shuffle('Coatings, B above A', A, B, alternative='less')
shuffle('Coatings, medians', A, B, statistic='median')

# Every statistic, bound and level, on seeded random data.
r = np.random.default_rng(12345)
data = [round(float(v), 2) for v in r.gamma(2.0, 3.0, size=23)]
for statistic in ['stdev', 'variance', 'sum', 'minimum', 'maximum', 'median', 'mean']:
    one(f'Skewed data, the {statistic}', [data], statistic, resamples=2000, seed=7)
one('A lower bound at 90%', [data], 'mean', resamples=3000, seed=11, level=0.9, kind='lower')
one('An upper bound at 99%', [data], 'median', resamples=3000, seed=11, level=0.99, kind='upper')
one('Two columns, a missing value, an even count', [data, [1.0, None, 2.0, 2.0, 5.0, 9.0, 3.0]], 'median', resamples=500, seed=3)
one('39 resamples: no 95% interval', [data], 'mean', resamples=39, seed=1)
one('40 resamples: the first and 39th', [data], 'mean', resamples=40, seed=1)
one('19 resamples: no 95% bound', [data], 'mean', resamples=19, seed=1, kind='upper')
one('One resample', [data], 'mean', resamples=1, seed=0)
one('One value', [[4.5]], 'mean', resamples=100, seed=0)
one('Values that do not vary', [[2.5, 2.5, 2.5]], 'stdev', resamples=100, seed=0)
one('Values near 1e6 that differ in their decimals', [[1e6 + 0.001 * i for i in range(12)]], 'mean', resamples=1000, seed=5)
one('Values near 1e-200', [[v * 1e-200 for v in data[:10]]], 'variance', resamples=500, seed=5)
one('Seed past 2^32', [data], 'median', resamples=1000, seed=2**40 + 3)
one('Largest seed', [data], 'mean', resamples=200, seed=MOST_SEED)
x2 = [round(float(v), 1) for v in r.normal(50, 4, size=17)]
y2 = [round(float(v), 1) for v in r.normal(47, 6, size=9)]
two('Unequal sizes, means, 90%', x2, y2 + [None], 'mean', resamples=4000, seed=99, level=0.9)
two('Unequal sizes, medians, a lower bound', x2, y2, 'median', resamples=4000, seed=99, kind='lower')
two('One value against several', [3.0], [1.0, 2.0, 4.0], 'mean', resamples=200, seed=4)

# Randomization: ties, unequal sizes, both alternatives, shuffles, scale.
shuffle('Unequal sizes, every split', x2[:9], y2[:6])
shuffle('Unequal sizes, medians, less', x2[:9], y2[:6], statistic='median', alternative='less')
ones = [1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0]
zeros = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0]
shuffle('Zeros and ones: many splits tie with the observed', ones, zeros)
shuffle('Zeros and ones, medians, greater', ones, zeros, statistic='median', alternative='greater')
shuffle('Decimals that tie as typed but not as doubles', [0.1, 0.2, 0.7], [0.3, 0.4, 0.3, 0.6])
shuffle('Values near 1e6 that differ in their decimals', [1e6 + 0.1, 1e6 + 0.3, 1e6 + 0.2], [1e6 + 0.4, 1e6 + 0.1, 1e6 + 0.5])
shuffle('Values near 1e200', [1e200, 3e200, 2e200], [4e200, 1e200, 5e200, 2e200])
shuffle('Values near 1e-200, medians', [1e-200, 3e-200, 2e-200], [4e-200, 1e-200, 5e-200, 2e-200], statistic='median')
shuffle('All the same', [2.0, 2.0], [2.0, 2.0, 2.0])
shuffle('Too many splits: shuffled', x2, y2, resamples=3000, seed=8)
shuffle('Shuffles asked for, medians, less', x2[:9], y2[:6], statistic='median', alternative='less', method='sampled', resamples=2000, seed=21)
shuffle('One value in each', [1.0], [2.0])

# What is refused.
refusal('No values in a sample', 'stat.resampling.bootstrap-two',
        {'first': [None], 'second': [1.0], 'statistic': 'mean', 'resamples': 10, 'seed': 1, 'level': 0.95, 'interval': 'two-sided'},
        'Each sample needs at least one value, and every value must be finite.')
refusal('A spread of one value', 'stat.resampling.bootstrap-one',
        {'samples': [[1.0]], 'statistic': 'stdev', 'resamples': 10, 'seed': 1, 'level': 0.95, 'interval': 'two-sided'},
        'The standard deviation and variance need at least two values in each sample.')
refusal('Too many resamples', 'stat.resampling.bootstrap-one',
        {'samples': [[1.0, 2.0]], 'statistic': 'mean', 'resamples': 1000001, 'seed': 1, 'level': 0.95, 'interval': 'two-sided'},
        'The number of resamples must be a whole number from 1 to 1,000,000.')
refusal('Too much to draw', 'stat.resampling.bootstrap-one',
        {'samples': [[1.0] * 200], 'statistic': 'mean', 'resamples': 1000000, 'seed': 1, 'level': 0.95, 'interval': 'two-sided'},
        'That many resamples of these values is too much to work out here: keep the resamples times the values within 100,000,000.')
refusal('A seed with decimals', 'stat.resampling.bootstrap-one',
        {'samples': [[1.0, 2.0]], 'statistic': 'mean', 'resamples': 10, 'seed': 1.5, 'level': 0.95, 'interval': 'two-sided'},
        'The seed must be a whole number from 0 to 9007199254740991.')
refusal('A level of 100%', 'stat.resampling.bootstrap-one',
        {'samples': [[1.0, 2.0]], 'statistic': 'mean', 'resamples': 10, 'seed': 1, 'level': 1, 'interval': 'two-sided'},
        'The confidence level must be from 50% to below 100%.')
refusal('Standard deviations of two samples', 'stat.resampling.randomization',
        {'first': [1.0, 2.0], 'second': [1.0, 2.0], 'statistic': 'stdev', 'alternative': 'not-equal', 'method': 'auto',
         'resamples': 10, 'seed': 1},
        'Two samples are compared by their means or their medians.')
refusal('Sums past the largest double', 'stat.resampling.bootstrap-one',
        {'samples': [[1.7e308, 1.7e308]], 'statistic': 'mean', 'resamples': 10, 'seed': 1, 'level': 0.95, 'interval': 'two-sided'},
        'The values are too large to resample.')

json.dump({'generator': GENERATOR, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
