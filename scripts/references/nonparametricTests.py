"""
Reference values for StatLab's Stat › Nonparametrics: the 1-sample sign
test, 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median test,
Friedman test and runs test (crates/statlab-engine/src/nonparametrics.rs).

Each test reports the p-value common quality software's help documents (a
normal approximation with a continuity correction, or a chi-square
approximation), so results can be compared, and where the sizes allow, the exact p-value
too, which the readings use. Everything is worked out here independently:
ranks by exact comparisons of Fractions, the exact distributions by counting
in Python's integers (the generating functions' coefficients packed into one
large integer), and the normal and chi-square tails with mpmath at 30
significant digits.

- 1-sample sign test: values equal to the hypothesized median h are left
  out; of the n others, s lie above h. The exact p-value is the binomial(n,
  ½) tail: P(S ≥ s), P(S ≤ s), or for ≠, min(1, 2·P(S ≤ min(s, n − s))). The
  normal approximation (the usual one above n = 50) takes z = (s ∓ 0.5 − n/2)/
  (√n/2), and for ≠ 2·Φ((k + 0.5 − n/2)/(√n/2)), k = min(s, n − s). The
  confidence interval for the median is the usual one: d is the
  largest whole number with P(B < d) < (1 − γ)/2 for B binomial(N, ½), the
  interval [X(d+1), X(N−d)] has confidence γ(d+1) ≤ γ, [X(d), X(N−d+1)] has
  γ(d) > γ, and between them Hettmansperger and Sheather's (1986) nonlinear
  interpolation, I = (γ(d) − γ)/(γ(d) − γ(d+1)) and λ = (N − d)·I/(d +
  (N − 2d)·I), gives [X(d) + λ(X(d+1) − X(d)), X(N−d+1) − λ(X(N−d+1) −
  X(N−d))].
- 1-sample Wilcoxon: W is the sum of the ranks of |x − h| (ties given their
  average rank) over the values above h, those equal to h left out, which is
  the number of Walsh averages (xᵢ + xⱼ)/2, i ≤ j, above h plus half those
  equal to it. The usual p-value is the normal approximation with
  σ² = n(n + 1)(2n + 1)/24 and a continuity correction of 0.5; the exact one
  is W's distribution given the ranks' ties (each rank's sign + or − with
  probability ½), for n up to 400. The estimate is the median of the N(N + 1)/2
  Walsh averages of all the values, and the interval [W(k), W(M+1−k)] takes the
  largest k whose achieved confidence 1 − 2·P(T ≤ k − 1) is at least γ, T the
  signed-rank statistic without ties: exactly for N up to 400, beyond by the
  normal approximation with a continuity correction.
- Mann-Whitney: W is the first sample's rank sum in both samples together
  (the first sample less the hypothesized difference δ). The usual p-values
  are the normal approximation with σ² = nm(N + 1)/12 and a continuity
  correction, and with ties the same with σ² = nm/12·[(N + 1) − Σ(t³ − t)/
  (N(N − 1))]; the exact one is W's distribution given the ties (every choice
  of n of the N ranks equally likely), for N up to 100. The estimate of
  η₁ − η₂ is the median of the nm differences xᵢ − yⱼ, and the interval
  [D(k), D(nm+1−k)] takes the largest k whose achieved confidence
  1 − 2·P(U ≤ k − 1) is at least γ, U Mann-Whitney's statistic without ties:
  exactly for N up to 100, beyond by the normal approximation with a
  continuity correction.
- Kruskal-Wallis: H = 12/(N(N + 1))·Σ nⱼ(R̄ⱼ − R̄)², each group's
  z = (R̄ⱼ − R̄)/√((N + 1)(N/nⱼ − 1)/12), H(adj) = H/(1 − Σ(t³ − t)/(N³ − N))
  when there are ties, each on k − 1 degrees of freedom of chi-square.
- Mood's median test: each group's count at or below the overall median and
  above it, Pearson's chi-square of that 2 × k table on k − 1 degrees of
  freedom; each group's median, Q3 − Q1 (quartiles at rank (n + 1)p) and the
  sign test's interpolated 95% interval for its median.
- Friedman test: ranks within each block, each treatment's rank sum Rⱼ,
  S = 12/(bk(k + 1))·Σ(Rⱼ − b(k + 1)/2)², S(adj) = S/(1 − Σ(t³ − t)/
  (b(k³ − k))) when a block has ties, on k − 1 degrees of freedom; each
  treatment's median by Doksum's (1967) method (the treatment effects, each
  the mean of its median differences from every treatment, the medians of
  the adjusted blocks, and the grand median; Doksum, "Robust procedures for
  some linear models with one observation per cell", Annals of Mathematical
  Statistics 38, 878-883).
- Runs test: A values above K (by default the mean) and B at or below it,
  R runs, E = 2AB/N + 1, Var = 2AB(2AB − N)/(N²(N − 1)), z = (R − E)/√Var
  and the two-sided normal p-value; the exact p-value sums the probability of
  every count of runs at least as far from E as R, from
  P(R = 2s) = 2·C(A−1, s−1)·C(B−1, s−1)/C(N, A) and
  P(R = 2s+1) = [C(A−1, s)·C(B−1, s−1) + C(A−1, s−1)·C(B−1, s)]/C(N, A).

The published examples are checked against the values their sources print:

- NIST/SEMATECH e-Handbook of Statistical Methods, section 7.3.5: wafer
  particle counts of two cleaning systems, rank sums 106 and 147, U = 40,
  σ = 15.229 and z = −1.346 (its column headed Median, 0.540 and 0.635, is
  not the samples' medians, 0.55 and 0.65).
- The e-Handbook, section 7.4.1: growth of four investment firms' funds,
  rank sums 65, 41.5, 17.5 and 66, H = 13.678 on 3 degrees of freedom.
- The e-Handbook, section 1.3.5.13: the runs test of the 200 beam
  deflections of LEW.DAT about their median, Z = 2.6938 (NIST StRD's
  Lew.dat holds the same values).
- StatLab's own table of solder voids (three pastes on four boards), whose
  Doksum treatment effects −0.05, −0.5167 and 0.5667 are worked out here
  again in exact fractions.

Each case is checked against SciPy where SciPy has the method (binomtest,
wilcoxon and mannwhitneyu exact and asymptotic, kruskal, friedmanchisquare,
median_test).

The output is src/analyses/references/nonparametric-tests.json. Run from
the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/nonparametricTests.py > src/analyses/references/nonparametric-tests.json
"""
import json, math, random, sys
from fractions import Fraction
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
CASES = []
# The sizes up to which the exact distributions are worked out, as the engine's.
WILCOXON_EXACT = 400
MANN_WHITNEY_EXACT = 100


def number(x):
    """A Fraction or mpf as the nearest double; None for no value."""
    if x is None:
        return None
    if isinstance(x, Fraction):
        return x.numerator / x.denominator
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def mpf(x):
    return mp.mpf(x.numerator) / x.denominator if isinstance(x, Fraction) else mp.mpf(x)


def phi(z):
    """Φ(z) at 30 digits."""
    return mp.ncdf(mpf(z))


def chi2_sf(statistic, df):
    return mp.gammainc(mp.mpf(df) / 2, mpf(statistic) / 2, mp.inf, regularized=True)


def present(values):
    return [v for v in values if v is not None and not math.isnan(v)]


def missing(values):
    return sum(v is None or math.isnan(v) for v in values)


def median(xs):
    """np.median: the middle value, or the two middle ones' mean rounded once."""
    xs = sorted(xs)
    n = len(xs)
    if n == 0:
        return None
    return xs[n // 2] if n % 2 else float((Fraction(xs[n // 2 - 1]) + Fraction(xs[n // 2])) / 2)


def midranks(keys):
    """Each key's rank from 1, ties given their average rank, doubled so that it is whole."""
    order = sorted(range(len(keys)), key=lambda i: keys[i])
    doubled = [0] * len(keys)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and keys[order[j + 1]] == keys[order[i]]:
            j += 1
        for k in order[i:j + 1]:
            doubled[k] = i + j + 2
        i = j + 1
    return doubled


def ties(keys):
    """Σ(t³ − t) over the sets of tied keys."""
    counts = {}
    for key in keys:
        counts[key] = counts.get(key, 0) + 1
    return sum(t ** 3 - t for t in counts.values())


# ---- Exact distributions, counted in Python's integers ------------------------------------------

def coefficients(packed, width, length):
    """The coefficients of a polynomial packed into one integer, `width` bytes each."""
    data = packed.to_bytes(width * length, 'little')
    return [int.from_bytes(data[i * width:(i + 1) * width], 'little') for i in range(length)]


def subset_sums(weights):
    """How many of the 2ⁿ subsets of the weights add up to each total: the coefficients of
    Π(1 + x^w), one integer whose every `width` bytes hold one coefficient."""
    total = sum(weights)
    width = len(weights) // 8 + 2
    packed = 1
    for w in weights:
        packed += packed << (8 * width * w)
    return coefficients(packed, width, total + 1)


def chosen_sums(weights, n):
    """How many of the subsets of n of the weights add up to each total."""
    total = sum(sorted(weights)[-n:]) if n else 0
    width = len(weights) // 8 + 2
    by_count = [1] + [0] * n
    for w in weights:
        for c in range(n, 0, -1):
            by_count[c] += by_count[c - 1] << (8 * width * w)
    return coefficients(by_count[n], width, total + 1)


def tails(counts, observed):
    """P(T ≤ observed) and P(T ≥ observed), exactly."""
    whole = sum(counts)
    return Fraction(sum(counts[:observed + 1]), whole), Fraction(sum(counts[observed:]), whole)


def exact_p(counts, observed, alternative):
    below, above = tails(counts, observed)
    if alternative == 'greater':
        return above
    if alternative == 'less':
        return below
    return min(Fraction(1), 2 * min(below, above))


def normal_p(w, mean, variance, alternative, total):
    """The usual normal approximation with a continuity correction of 0.5: the statistic w, its mean
    and variance under the null hypothesis, and for ≠ the smaller of w and total − w."""
    if variance <= 0:
        return None
    sd = mp.sqrt(mpf(variance))
    if alternative == 'greater':
        return mp.ncdf(-(mpf(w - Fraction(1, 2) - mean) / sd))
    if alternative == 'less':
        return mp.ncdf(mpf(w + Fraction(1, 2) - mean) / sd)
    k = min(w, total - w)
    return min(mp.mpf(1), 2 * mp.ncdf(mpf(k + Fraction(1, 2) - mean) / sd))


def interval_index(counts, level, total, variance, exact):
    """The largest k ≥ 1, with k ≤ M + 1 − k, whose interval of order statistics k and M + 1 − k
    has an achieved confidence 1 − 2·P(T ≤ k − 1) of at least the level, and that confidence: from
    the counts of T's distribution without ties (T from 0 to M = total), or the normal
    approximation with a continuity correction, P(T ≤ k − 1) ≈ Φ((k − 0.5 − M/2)/σ)."""
    level = Fraction(level)
    if exact:
        whole = sum(counts)
        achieved = lambda below: 1 - 2 * Fraction(below, whole)
        k, below = 1, counts[0]
        while 2 * (k + 1) <= total + 1 and achieved(below + counts[k]) >= level:
            below += counts[k]
            k += 1
        return k, achieved(below)
    sd = mp.sqrt(mpf(variance))
    confidence = lambda k: 1 - 2 * mp.ncdf((k - mp.mpf('0.5') - mp.mpf(total) / 2) / sd)
    k = 1
    # Φ((k − 0.5 − M/2)/σ) ≤ (1 − γ)/2 where k ≤ M/2 + 0.5 + σ·Φ⁻¹((1 − γ)/2).
    k = max(1, int(mp.floor(mp.mpf(total) / 2 + mp.mpf('0.5') - sd * mp.sqrt(2) * mp.erfinv(mpf(level)))))
    while k > 1 and confidence(k) < mpf(level):
        k -= 1
    while 2 * (k + 1) <= total + 1 and confidence(k + 1) >= mpf(level):
        k += 1
    return k, confidence(k)


# ---- Sign test ----------------------------------------------------------------------------------

def binomial_cdf(j, n):
    """P(B ≤ j) for B binomial(n, ½), exactly."""
    if j < 0:
        return Fraction(0)
    return Fraction(sum(math.comb(n, i) for i in range(min(j, n) + 1)), 2 ** n)


def sign_intervals(xs, level):
    xs = sorted(xs)
    n = len(xs)
    level = Fraction(level)
    d = 0
    while binomial_cdf(d, n) < (1 - level) / 2:
        d += 1
    # d is now the largest whole number with P(B ≤ d − 1) < (1 − γ)/2.
    first = 1 - 2 * binomial_cdf(d, n)
    if d == 0:
        return [{'lower': xs[0], 'upper': xs[-1], 'confidence': number(first), 'kind': 'lower'}]
    third = 1 - 2 * binomial_cdf(d - 1, n)
    i = (third - level) / (third - first)
    lam = (n - d) * i / (d + (n - 2 * d) * i)
    x = lambda k: Fraction(xs[k - 1])
    return [
        {'lower': xs[d], 'upper': xs[n - d - 1], 'confidence': number(first), 'kind': 'lower'},
        {'lower': number(x(d) + lam * (x(d + 1) - x(d))), 'upper': number(x(n - d + 1) - lam * (x(n - d + 1) - x(n - d))),
         'confidence': number(level), 'kind': 'interpolated'},
        {'lower': xs[d - 1], 'upper': xs[n - d], 'confidence': number(third), 'kind': 'upper'},
    ]


def sign(samples, h, alternative, level):
    out = []
    for values in samples:
        xs = present(values)
        row = {'N': len(xs), 'missing': missing(values), 'median': median(xs),
               'below': None, 'equal': None, 'above': None, 'p': None, 'normalP': None,
               'intervals': sign_intervals(xs, level)}
        if h is not None:
            below = sum(Fraction(x) < Fraction(h) for x in xs)
            above = sum(Fraction(x) > Fraction(h) for x in xs)
            n = below + above
            row.update(below=below, equal=len(xs) - n, above=above)
            if n > 0:
                if alternative == 'greater':
                    p = 1 - binomial_cdf(above - 1, n)
                elif alternative == 'less':
                    p = binomial_cdf(above, n)
                else:
                    p = min(Fraction(1), 2 * binomial_cdf(min(above, n - above), n))
                row['p'] = number(p)
                row['normalP'] = number(normal_p(above, Fraction(n, 2), Fraction(n, 4), alternative, n))
                scipy = stats.binomtest(above, n, 0.5, alternative={'not-equal': 'two-sided'}.get(alternative, alternative)).pvalue
                assert abs(scipy - row['p']) <= 1e-12 * row['p'] + 1e-300, (row, scipy)
        out.append(row)
    return {'samples': out}


# ---- 1-sample Wilcoxon --------------------------------------------------------------------------

def walsh(xs):
    """The Walsh averages (xᵢ + xⱼ)/2, i ≤ j, each rounded once, in order."""
    xs = sorted(xs)
    return sorted(number((Fraction(xs[i]) + Fraction(xs[j])) / 2) for i in range(len(xs)) for j in range(i, len(xs)))


def middle(ordered):
    m = len(ordered)
    if m % 2:
        return ordered[m // 2]
    return number((Fraction(ordered[m // 2 - 1]) + Fraction(ordered[m // 2])) / 2)


def written(x):
    """x as it is written: its shortest digits that read back as the same double, exactly, so that
    0.8 − 0.1 ties with 0.7 as on paper (the doubles' own values would not)."""
    return Fraction(repr(float(x)))


def signed_rank(xs, h):
    """n, W doubled and the doubled midranks of |x − h| for the values other than h."""
    deviations = [written(x) - written(h) for x in xs if x != h]
    ranks = midranks([abs(d) for d in deviations])
    return len(deviations), sum(r for r, d in zip(ranks, deviations) if d > 0), ranks, ties([abs(d) for d in deviations])


def wilcoxon(samples, h, alternative, level):
    out = []
    for values in samples:
        xs = present(values)
        n_all = len(xs)
        averages = walsh(xs)
        m_all = n_all * (n_all + 1) // 2
        counts = subset_sums(list(range(1, n_all + 1))) if n_all <= WILCOXON_EXACT else None
        variance = Fraction(n_all * (n_all + 1) * (2 * n_all + 1), 24)
        k, confidence = interval_index(counts, level, m_all, variance, counts is not None)
        row = {'N': n_all, 'missing': missing(values), 'nTest': None, 'statistic': None, 'median': middle(averages),
               'p': None, 'normalP': None, 'lower': averages[k - 1], 'upper': averages[m_all - k], 'confidence': number(confidence)}
        if h is not None:
            n, w2, ranks, tied = signed_rank(xs, h)
            row.update(nTest=n, statistic=number(Fraction(w2, 2)))
            # The Walsh averages above h, and half those equal to it, are W.
            others = [written(x) for x in xs if x != h]
            assert n > 60 or Fraction(w2, 2) == sum(
                Fraction(1) if a > written(h) else Fraction(1, 2) if a == written(h) else 0
                for a in ((others[i] + others[j]) / 2 for i in range(len(others)) for j in range(i, len(others)))), (w2, h)
            if n > 0:
                total = n * (n + 1) // 2
                row['normalP'] = number(normal_p(Fraction(w2, 2), Fraction(total, 2), Fraction(n * (n + 1) * (2 * n + 1), 24), alternative, total))
                if n <= WILCOXON_EXACT:
                    row['p'] = number(exact_p(subset_sums(ranks), w2, alternative))
                    if tied == 0 and n <= 50:
                        d = [written(x) - written(h) for x in xs if x != h]
                        scipy = stats.wilcoxon([float(v) for v in d], method='exact',
                                               alternative={'not-equal': 'two-sided'}.get(alternative, alternative)).pvalue
                        assert abs(scipy - row['p']) <= 1e-12 * row['p'], (row, scipy)
        out.append(row)
    return {'samples': out}


# ---- Mann-Whitney -------------------------------------------------------------------------------

def mann_whitney(first, second, delta, alternative, level):
    xs, ys = present(first), present(second)
    n, m = len(xs), len(ys)
    big_n = n + m
    keys = [written(x) - written(delta) for x in xs] + [written(y) for y in ys]
    ranks = midranks(keys)
    w2 = sum(ranks[:n])
    tied = ties(keys)
    mean = Fraction(n * (big_n + 1), 2)
    total = n * (big_n + 1)
    differences = sorted(number(Fraction(x) - Fraction(y)) for x in xs for y in ys)
    exact = big_n <= MANN_WHITNEY_EXACT
    counts = None
    if exact:
        # U's distribution without ties: the rank sums of n of 1..N, less n(n + 1)/2.
        counts = chosen_sums(list(range(1, big_n + 1)), n)[n * (n + 1) // 2:]
    k, confidence = interval_index(counts, level, n * m, Fraction(n * m * (big_n + 1), 12), exact)
    adjusted = Fraction(n * m, 12) * ((big_n + 1) - Fraction(tied, big_n * (big_n - 1)))
    result = {
        'first': {'N': n, 'missing': missing(first), 'median': median(xs)},
        'second': {'N': m, 'missing': missing(second), 'median': median(ys)},
        'estimate': middle(differences), 'lower': differences[k - 1], 'upper': differences[n * m - k], 'confidence': number(confidence),
        'statistic': number(Fraction(w2, 2)),
        'p': number(exact_p(chosen_sums(ranks, n), w2, alternative)) if exact else None,
        'normalP': number(normal_p(Fraction(w2, 2), mean, Fraction(n * m * (big_n + 1), 12), alternative, total)),
        'adjustedP': number(normal_p(Fraction(w2, 2), mean, adjusted, alternative, total)) if tied else None,
    }
    side = {'not-equal': 'two-sided'}.get(alternative, alternative)
    shifted = [float(written(x) - written(delta)) for x in xs]
    # SciPy ranks the doubles: checked where they order and tie as the values written do.
    if adjusted > 0 and midranks([Fraction(v) for v in shifted] + [Fraction(y) for y in ys]) == ranks:
        asymptotic = stats.mannwhitneyu(shifted, ys, alternative=side, method='asymptotic', use_continuity=True).pvalue
        assert abs(asymptotic - (result['adjustedP'] or result['normalP'])) <= 1e-12, (result, asymptotic)
        if exact and not tied:
            scipy = stats.mannwhitneyu(shifted, ys, alternative=side, method='exact').pvalue
            assert abs(scipy - result['p']) <= 1e-12 * result['p'], (result, scipy)
    return result


# ---- Kruskal-Wallis and Mood's median test ------------------------------------------------------

def groups_of(response, factor):
    groups = [[] for _ in range(factor['levels'])]
    lost = 0
    for value, level in zip(response, factor['of']):
        if value is None or math.isnan(value) or level is None:
            lost += value is not None or level is not None
            continue
        groups[level].append(value)
    lost += abs(len(response) - len(factor['of']))
    return groups, lost


def rows_missing(response, factor):
    """Rows where the response or the factor has no value."""
    length = max(len(response), len(factor['of']))
    count = 0
    for i in range(length):
        value = response[i] if i < len(response) else None
        level = factor['of'][i] if i < len(factor['of']) else None
        count += value is None or (isinstance(value, float) and math.isnan(value)) or level is None
    return count


def kruskal(response, factor):
    groups, _ = groups_of(response, factor)
    kept = [j for j, g in enumerate(groups) if g]
    values = [v for j in kept for v in groups[j]]
    big_n = len(values)
    ranks = midranks([Fraction(v) for v in values])
    levels, start, total = [], 0, Fraction(0)
    for j in kept:
        nj = len(groups[j])
        r2 = sum(ranks[start:start + nj])
        start += nj
        deviation = Fraction(r2 - nj * (big_n + 1), 2 * nj)  # R̄ⱼ − R̄
        total += nj * deviation ** 2
        z = mpf(deviation) / mp.sqrt(mpf(Fraction((big_n + 1) * (big_n - nj), 12 * nj)))
        levels.append({'level': j, 'N': nj, 'median': median(groups[j]), 'meanRank': number(Fraction(r2, 2 * nj)), 'z': number(z)})
    h = 12 * total / (big_n * (big_n + 1))
    df = len(kept) - 1
    tied = ties([Fraction(v) for v in values])
    adjusted = h / (1 - Fraction(tied, big_n ** 3 - big_n)) if tied and tied < big_n ** 3 - big_n else None
    result = {'N': big_n, 'missing': rows_missing(response, factor), 'levels': levels, 'h': number(h), 'df': df,
              'p': number(chi2_sf(h, df)), 'hAdjusted': number(adjusted), 'pAdjusted': number(chi2_sf(adjusted, df)) if adjusted is not None else None}
    scipy = stats.kruskal(*[groups[j] for j in kept])
    statistic = result['hAdjusted'] if adjusted is not None else result['h']
    assert abs(scipy.statistic - statistic) <= 1e-12 * statistic, (result, scipy)
    return result


def quartiles(xs):
    q1, q3 = np.quantile(np.array(xs), [0.25, 0.75], method='weibull')
    return float(q1), float(q3)


def mood(response, factor):
    groups, _ = groups_of(response, factor)
    kept = [j for j, g in enumerate(groups) if g]
    values = [v for j in kept for v in groups[j]]
    big_n = len(values)
    overall = median(values)
    table = [[sum(Fraction(v) <= Fraction(overall) for v in groups[j]) for j in kept],
             [sum(Fraction(v) > Fraction(overall) for v in groups[j]) for j in kept]]
    rows = [sum(r) for r in table]
    columns = [table[0][c] + table[1][c] for c in range(len(kept))]
    levels = []
    for c, j in enumerate(kept):
        xs = groups[j]
        q1, q3 = quartiles(xs)
        intervals = sign_intervals(xs, 0.95)
        chosen = intervals[1] if len(intervals) == 3 else intervals[0]
        levels.append({'level': j, 'N': len(xs), 'median': median(xs), 'below': table[0][c], 'above': table[1][c],
                       'iqr': q3 - q1, 'lower': chosen['lower'], 'upper': chosen['upper'], 'confidence': chosen['confidence']})
    df = len(kept) - 1
    statistic = None
    if all(rows):
        statistic = sum(Fraction((table[i][c] * big_n - rows[i] * columns[c]) ** 2, big_n * rows[i] * columns[c])
                        for i in range(2) for c in range(len(kept)))
    result = {'N': big_n, 'missing': rows_missing(response, factor), 'overall': overall, 'levels': levels,
              'statistic': number(statistic), 'df': df, 'p': number(chi2_sf(statistic, df)) if statistic is not None else None}
    if statistic is not None:
        scipy = stats.median_test(*[groups[j] for j in kept], ties='below', correction=False)
        assert abs(scipy.statistic - result['statistic']) <= 1e-12 * result['statistic'] + 1e-300, (result, scipy)
    return result


# ---- Friedman -----------------------------------------------------------------------------------

def friedman(response, treatment, block):
    cells = {}
    length = max(len(response), len(treatment['of']), len(block['of']))
    lost = 0
    for i in range(length):
        value = response[i] if i < len(response) else None
        t = treatment['of'][i] if i < len(treatment['of']) else None
        b = block['of'][i] if i < len(block['of']) else None
        if value is None or math.isnan(value) or t is None or b is None:
            lost += 1
            continue
        assert (b, t) not in cells
        cells[(b, t)] = value
    used = sorted({t for _, t in cells})
    blocks = sorted({b for b, _ in cells})
    kept = [b for b in blocks if all((b, t) in cells for t in used)]
    k, nb = len(used), len(kept)
    sums = [0] * k
    tied = 0
    for b in kept:
        keys = [Fraction(cells[(b, t)]) for t in used]
        for j, r in enumerate(midranks(keys)):
            sums[j] += r
        tied += ties(keys)
    deviations = [Fraction(s, 2) - Fraction(nb * (k + 1), 2) for s in sums]
    s = Fraction(12, nb * k * (k + 1)) * sum(d * d for d in deviations)
    correction = 1 - Fraction(tied, nb * (k ** 3 - k))
    adjusted = s / correction if tied and correction > 0 else None
    # Doksum's estimates, in doubles as the engine works them.
    pair = [[median([cells[(b, t)] - cells[(b, u)] for b in kept]) for u in used] for t in used]
    effects = [math.fsum(row) / k for row in pair]
    block_medians = [median([cells[(b, t)] - effects[j] for j, t in enumerate(used)]) for b in kept]
    grand = median(block_medians)
    result = {'blocks': nb, 'dropped': len(blocks) - nb, 'missing': lost, 'grandMedian': grand,
              'treatments': [{'level': t, 'N': nb, 'median': effects[j] + grand, 'rankSum': number(Fraction(sums[j], 2))} for j, t in enumerate(used)],
              's': number(s), 'df': k - 1, 'p': number(chi2_sf(s, k - 1)),
              'sAdjusted': number(adjusted), 'pAdjusted': number(chi2_sf(adjusted, k - 1)) if adjusted is not None else None}
    if k >= 3:
        scipy = stats.friedmanchisquare(*[[cells[(b, t)] for b in kept] for t in used])
        statistic = result['sAdjusted'] if adjusted is not None else result['s']
        assert abs(scipy.statistic - statistic) <= 1e-12 * statistic + 1e-300, (result, scipy)
    return result


# ---- Runs test ----------------------------------------------------------------------------------

def runs_distribution(a, b):
    """P(R = r) for r = 2 … 2·min(a, b) + 1, exactly."""
    whole = math.comb(a + b, a)
    out = {}
    for s in range(1, min(a, b) + 1):
        out[2 * s] = Fraction(2 * math.comb(a - 1, s - 1) * math.comb(b - 1, s - 1), whole)
        odd = math.comb(a - 1, s) * math.comb(b - 1, s - 1) + math.comb(a - 1, s - 1) * math.comb(b - 1, s)
        if odd:
            out[2 * s + 1] = Fraction(odd, whole)
    assert sum(out.values()) == 1
    return out


def runs(samples, k_given):
    out = []
    for values in samples:
        xs = present(values)
        n = len(xs)
        k = k_given if k_given is not None else number(sum(map(Fraction, xs)) / n)
        signs = [Fraction(x) > Fraction(k) for x in xs]
        a = sum(signs)
        b = n - a
        r = 1 + sum(signs[i] != signs[i - 1] for i in range(1, n))
        row = {'N': n, 'missing': missing(values), 'k': k, 'runs': r, 'above': a, 'below': b,
               'expected': number(Fraction(2 * a * b, n) + 1), 'p': None, 'normalP': None}
        if a and b:
            variance = Fraction(2 * a * b * (2 * a * b - n), n * n * (n - 1))
            if variance > 0:
                z = mpf(r - Fraction(2 * a * b, n) - 1) / mp.sqrt(mpf(variance))
                row['normalP'] = number(2 * mp.ncdf(-abs(z)))
            centre = 2 * a * b + n
            far = abs(n * r - centre)
            row['p'] = number(sum(p for count, p in runs_distribution(a, b).items() if abs(n * count - centre) >= far))
        out.append(row)
    return {'samples': out}


# ---- The cases ----------------------------------------------------------------------------------

def case(name, command, settings, expected):
    CASES.append({'name': name, 'command': command, 'input': settings, 'expected': expected})
    return expected


def factor_of(groups):
    """Stacked groups as a response and a factor."""
    response, of = [], []
    for j, g in enumerate(groups):
        response += g
        of += [j] * len(g)
    return response, {'levels': len(groups), 'of': of}


def printed(value, shown, decimals):
    return round(value, decimals) == shown


rng = random.Random(20261214)

# Sign test.
SLEEP = [1.2, 2.4, 1.3, 1.3, 0.0, 1.0, 1.8, 0.8, 4.6, 1.4]  # Student's sleep data: drug 2 less drug 1
for alternative in ['not-equal', 'greater', 'less']:
    case(f"Student's sleep differences, sign test against 0, {alternative}", 'sign',
         {'samples': [SLEEP], 'median': 0.0, 'alternative': alternative, 'level': 0.95}, sign([SLEEP], 0.0, alternative, 0.95))
student = CASES[0]['expected']['samples'][0]
assert (student['below'], student['equal'], student['above']) == (0, 1, 9) and printed(student['p'], 0.0039, 4), student
small = [10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4, 10.0, 9.9]
case('Short sample with a missing value, two columns, 90%', 'sign',
     {'samples': [small, [3.0, 1.0, 4.0, 1.0, 5.0]], 'median': 10.0, 'alternative': 'not-equal', 'level': 0.9},
     sign([small, [3.0, 1.0, 4.0, 1.0, 5.0]], 10.0, 'not-equal', 0.9))
case('Interval only', 'sign', {'samples': [small], 'median': None, 'alternative': 'not-equal', 'level': 0.95}, sign([small], None, 'not-equal', 0.95))
case('Two values: the full range falls short of 95%', 'sign',
     {'samples': [[4.0, 7.0]], 'median': 5.0, 'alternative': 'not-equal', 'level': 0.95}, sign([[4.0, 7.0]], 5.0, 'not-equal', 0.95))
case('Every value equal to h', 'sign', {'samples': [[5.0, 5.0, 5.0]], 'median': 5.0, 'alternative': 'greater', 'level': 0.95},
     sign([[5.0, 5.0, 5.0]], 5.0, 'greater', 0.95))
for size in [12, 51, 80, 300]:
    data = [round(rng.gauss(0.3, 1), 2) for _ in range(size)]
    for alternative, level in [('not-equal', 0.95), ('greater', 0.99)]:
        case(f'Random, n = {size}, {alternative}, {level}', 'sign',
             {'samples': [data], 'median': 0.0, 'alternative': alternative, 'level': level}, sign([data], 0.0, alternative, level))
far = [1.0 + i for i in range(200)]
case('Far tail: 200 values above h', 'sign', {'samples': [far], 'median': 0.0, 'alternative': 'not-equal', 'level': 0.95},
     sign([far], 0.0, 'not-equal', 0.95))

# 1-sample Wilcoxon.
for alternative in ['not-equal', 'greater', 'less']:
    case(f"Student's sleep differences, Wilcoxon against 0, {alternative}", 'wilcoxon',
         {'samples': [SLEEP], 'median': 0.0, 'alternative': alternative, 'level': 0.95}, wilcoxon([SLEEP], 0.0, alternative, 0.95))
case('Ties among |x − h| and a value equal to h', 'wilcoxon',
     {'samples': [[1.0, -1.0, 2.0, 2.0, -3.0, 3.0, 3.0, 4.0, 0.5, 0.0]], 'median': 0.0, 'alternative': 'not-equal', 'level': 0.9},
     wilcoxon([[1.0, -1.0, 2.0, 2.0, -3.0, 3.0, 3.0, 4.0, 0.5, 0.0]], 0.0, 'not-equal', 0.9))
case('Interval only, two columns', 'wilcoxon', {'samples': [small, [3.0, 1.0, 4.0, 1.0, 5.0, 9.0]], 'median': None, 'alternative': 'not-equal', 'level': 0.95},
     wilcoxon([small, [3.0, 1.0, 4.0, 1.0, 5.0, 9.0]], None, 'not-equal', 0.95))
case('Decimals against a decimal h', 'wilcoxon',
     {'samples': [[0.1, 0.7, 0.3, 0.2, 0.30000000000000004, 0.4, 0.15]], 'median': 0.3, 'alternative': 'greater', 'level': 0.95},
     wilcoxon([[0.1, 0.7, 0.3, 0.2, 0.30000000000000004, 0.4, 0.15]], 0.3, 'greater', 0.95))
case('Decimal deviations that tie as written', 'wilcoxon',
     {'samples': [[0.8, -0.6, 0.3, 0.4, -0.1, 0.5, 0.6, 1.3]], 'median': 0.1, 'alternative': 'not-equal', 'level': 0.95},
     wilcoxon([[0.8, -0.6, 0.3, 0.4, -0.1, 0.5, 0.6, 1.3]], 0.1, 'not-equal', 0.95))
assert CASES[-1]['expected']['samples'][0]['statistic'] == 28, CASES[-1]
for size in [15, 40, 60]:
    data = [round(rng.gauss(0.4, 1), 1) for _ in range(size)]
    for alternative in ['not-equal', 'less']:
        case(f'Random with ties, n = {size}, {alternative}', 'wilcoxon',
             {'samples': [data], 'median': 0.0, 'alternative': alternative, 'level': 0.95}, wilcoxon([data], 0.0, alternative, 0.95))
for size in [400, 401]:
    data = [rng.gauss(0.05, 1) for _ in range(size)]
    case(f'Random, n = {size}, at the exact limit', 'wilcoxon',
         {'samples': [data], 'median': 0.0, 'alternative': 'not-equal', 'level': 0.95}, wilcoxon([data], 0.0, 'not-equal', 0.95))

# Mann-Whitney: the e-Handbook's wafer particle counts.
A = [0.55, 0.67, 0.43, 0.51, 0.48, 0.60, 0.71, 0.53, 0.44, 0.65, 0.75]
B = [0.49, 0.68, 0.59, 0.72, 0.67, 0.75, 0.65, 0.77, 0.62, 0.48, 0.59]
for alternative in ['not-equal', 'less', 'greater']:
    case(f'e-Handbook wafer particle counts, {alternative}', 'mann-whitney',
         {'first': A, 'second': B, 'hypothesized': 0.0, 'alternative': alternative, 'level': 0.95},
         mann_whitney(A, B, 0.0, alternative, 0.95))
wafers = CASES[-3]['expected']
# The e-Handbook's "Median" column (0.540 and 0.635) is not the samples' medians, 0.55 and 0.65.
assert wafers['statistic'] == 106 and wafers['first']['median'] == 0.55 and wafers['second']['median'] == 0.65, wafers
u, sigma = 11 * 11 + 11 * 12 / 2 - 106, math.sqrt(11 * 11 * 23 / 12)
assert u == 81 and printed(sigma, 15.229, 3) and printed((11 * 11 - u - 60.5) / sigma, -1.346, 3)
case('Two short samples with missing values, δ = 0.25', 'mann-whitney',
     {'first': [10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4], 'second': [9.6, 9.9, 9.4, None, 9.8], 'hypothesized': 0.25, 'alternative': 'greater', 'level': 0.9},
     mann_whitney([10.2, 9.8, None, 10.5, 10.1, 9.7, 10.4], [9.6, 9.9, 9.4, None, 9.8], 0.25, 'greater', 0.9))
case('Decimal differences that tie as written, δ = 0.1', 'mann-whitney',
     {'first': [0.8, 0.5, 0.9, 1.2, 0.6, 1.0], 'second': [0.7, 0.4, 1.1, 0.3, 0.5, 0.2], 'hypothesized': 0.1, 'alternative': 'greater', 'level': 0.95},
     mann_whitney([0.8, 0.5, 0.9, 1.2, 0.6, 1.0], [0.7, 0.4, 1.1, 0.3, 0.5, 0.2], 0.1, 'greater', 0.95))
assert CASES[-1]['expected']['statistic'] == 47, CASES[-1]
case('Every value tied', 'mann-whitney', {'first': [2.0, 2.0], 'second': [2.0, 2.0, 2.0], 'hypothesized': 0.0, 'alternative': 'not-equal', 'level': 0.95},
     mann_whitney([2.0, 2.0], [2.0, 2.0, 2.0], 0.0, 'not-equal', 0.95))
for n, m in [(5, 8), (20, 30), (50, 50), (51, 50), (70, 90)]:
    x = [round(rng.gauss(0.3, 1), 1) for _ in range(n)]
    y = [round(rng.gauss(0, 1), 1) for _ in range(m)]
    for alternative in ['not-equal', 'greater']:
        case(f'Random with ties, {n} and {m}, {alternative}', 'mann-whitney',
             {'first': x, 'second': y, 'hypothesized': 0.0, 'alternative': alternative, 'level': 0.95},
             mann_whitney(x, y, 0.0, alternative, 0.95))

# Kruskal-Wallis: the e-Handbook's investment firms.
FIRMS = [[4.2, 4.6, 3.9, 4.0], [3.3, 2.4, 2.6, 3.8, 2.8], [1.9, 2.4, 2.1, 2.7, 1.8], [3.5, 3.1, 3.7, 4.1, 4.4]]
response, levels = factor_of(FIRMS)
firms = case('e-Handbook investment firms', 'kruskal-wallis', {'response': response, 'factor': levels}, kruskal(response, levels))
assert [lv['meanRank'] * lv['N'] for lv in firms['levels']] == [65, 41.5, 17.5, 66] and printed(firms['h'], 13.678, 3) and firms['df'] == 3, firms
response, levels = factor_of([[1.0, 2.0, 2.0, None, 3.0], [], [2.0, 4.0, 5.0, 5.0], [6.0, 7.0, 2.0]])
levels['of'].append(None)
response.append(9.0)
case('Ties, an empty level and missing values', 'kruskal-wallis', {'response': response, 'factor': levels}, kruskal(response, levels))
for sizes in [(5, 6, 7), (12, 15, 9, 20)]:
    groups = [[round(rng.gauss(j * 0.3, 1), 1) for _ in range(s)] for j, s in enumerate(sizes)]
    response, levels = factor_of(groups)
    case(f'Random with ties, sizes {sizes}', 'kruskal-wallis', {'response': response, 'factor': levels}, kruskal(response, levels))

# Mood's median test.
response, levels = factor_of(FIRMS)
case("e-Handbook investment firms, Mood's median test", 'mood-median', {'response': response, 'factor': levels}, mood(response, levels))
response, levels = factor_of([[1.0, 2.0, 2.0, 3.0, 3.0], [2.0, 4.0, 5.0, 5.0, None], [6.0, 7.0, 2.0, 3.0]])
case('Values equal to the overall median', 'mood-median', {'response': response, 'factor': levels}, mood(response, levels))
for sizes in [(8, 10), (15, 9, 20)]:
    groups = [[round(rng.gauss(j * 0.5, 1), 2) for _ in range(s)] for j, s in enumerate(sizes)]
    response, levels = factor_of(groups)
    case(f'Random, sizes {sizes}', 'mood-median', {'response': response, 'factor': levels}, mood(response, levels))

# Friedman: voids (%) under three solder pastes on four boards, for Doksum's estimates.
VOIDS = [[4.2, 3.1, 5.6, 2.8], [3.6, 2.9, 4.8, 2.5], [4.9, 3.8, 6.1, 3.0]]


def blocked(table):
    response, treatment, block = [], [], []
    for t, row in enumerate(table):
        for b, value in enumerate(row):
            response.append(value)
            treatment.append(t)
            block.append(b)
    return response, {'levels': len(table), 'of': treatment}, {'levels': len(table[0]), 'of': block}


response, treatment, block = blocked(VOIDS)
doksum = case("Solder voids under three pastes, for Doksum's estimates", 'friedman', {'response': response, 'treatment': treatment, 'block': block},
              friedman(response, treatment, block))
effects = [t['median'] - doksum['grandMedian'] for t in doksum['treatments']]
assert [round(e, 4) for e in effects] == [-0.05, -0.5167, 0.5667], effects
# Doksum's effects and medians again in exact fractions of the values as written.
exact = [[Fraction(str(v)) for v in row] for row in VOIDS]
fraction_median = lambda xs: (sorted(xs)[(len(xs) - 1) // 2] + sorted(xs)[len(xs) // 2]) / 2
exact_effects = [sum(fraction_median([exact[t][b] - exact[u][b] for b in range(4)]) for u in range(3)) / 3 for t in range(3)]
exact_grand = fraction_median([fraction_median([exact[t][b] - exact_effects[t] for t in range(3)]) for b in range(4)])
assert all(abs(t['median'] - float(e + exact_grand)) <= 1e-14 for t, e in zip(doksum['treatments'], exact_effects)), doksum
response, treatment, block = blocked([[1.0, 2.0, 3.0, 1.0, 5.0], [2.0, 2.0, 1.0, 4.0, 6.0], [3.0, 1.0, 2.0, 4.0, 7.0], [4.0, 3.0, 3.0, 2.0, 8.0]])
response[5] = None  # treatment 1 loses block 0
case('Ties within blocks and an incomplete block', 'friedman', {'response': response, 'treatment': treatment, 'block': block},
     friedman(response, treatment, block))
for k, b in [(3, 8), (5, 12)]:
    table = [[round(rng.gauss(t * 0.4, 1), 1) for _ in range(b)] for t in range(k)]
    response, treatment, block = blocked(table)
    case(f'Random with ties, {k} treatments, {b} blocks', 'friedman', {'response': response, 'treatment': treatment, 'block': block},
         friedman(response, treatment, block))
response, treatment, block = blocked([[1.0, 3.0, 2.0], [2.0, 1.0, 3.0]])
case('Two treatments', 'friedman', {'response': response, 'treatment': treatment, 'block': block}, friedman(response, treatment, block))

# Runs test: the e-Handbook's beam deflections about their median.
lines = (ROOT / 'src/analyses/references/nist/Lew.dat').read_text().splitlines()
LEW = [float(line) for line in lines[60:] if line.strip()]
assert len(LEW) == 200
lew = case('e-Handbook LEW.DAT about its median', 'runs', {'samples': [LEW], 'above': -162.0}, runs([LEW], -162.0))['samples'][0]
assert lew['runs'] == 120 and lew['above'] == 100 and printed(float(mp.sqrt(2) * mp.erfinv(1 - lew['normalP'])), 2.6938, 4), lew
case('e-Handbook LEW.DAT about its mean', 'runs', {'samples': [LEW], 'above': None}, runs([LEW], None))
die = [4.0, 6.0, 3.0, 2.0, 2.0, 1.0, 6.0, 4.0, 4.0, 5.0, 1.0, 1.0, 4.0, 5.0, 3.0, 1.0, 5.0, 6.0, 6.0, 3.0, 4.0, 4.0, 5.0, 2.0, 3.0]
dice = case("A die thrown 25 times about 3.5", 'runs', {'samples': [die], 'above': 3.5}, runs([die], 3.5))['samples'][0]
assert dice['runs'] == 10, dice
case('Short columns, a missing value, one with no runs above', 'runs',
     {'samples': [[1.0, 2.0, None, 3.0, 1.0, 2.0], [1.0, 1.0, 1.0], [5.0, 1.0]], 'above': None},
     runs([[1.0, 2.0, None, 3.0, 1.0, 2.0], [1.0, 1.0, 1.0], [5.0, 1.0]], None))
alternating = [float(i % 2) for i in range(400)]
case('400 values alternating: p far below 1e-50', 'runs', {'samples': [alternating], 'above': None}, runs([alternating], None))
for size in [20, 150]:
    data = [round(rng.gauss(0, 1), 1) for _ in range(size)]
    case(f'Random, n = {size}', 'runs', {'samples': [data], 'above': None}, runs([data], None))

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
