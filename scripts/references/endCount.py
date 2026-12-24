"""Reference values for the dominant-cause tests of two groups (P5), in exact fractions.

Tukey's end-count test (Stat › Dominant-Cause Tools › Tukey end-count test; Tukey, "A quick,
compact, two-sample test to Duckworth's specifications", Technometrics 1(1), 1959): when one group
holds the highest value alone and the other the lowest alone, the high group's values above every
value of the other plus the low group's values below every value of the first, a value tied with
the other group's extreme counting one half; else 0. Its exact chance, both groups' ways, of a count
at least as large when the labels fall on the pooled values at random, counted here twice and held
together: by every split of the labels (itertools.combinations, up to 20 values) and by the blocks
of tied values with binomial coefficients in Python's integers. Past 500 values, Tukey's chance for
large groups, 2pq·Σ_{s≥t} Σ_{a=1}^{s−1} pᵃq^{s−a}, by its closed form in mpmath at 40 digits. With
equal groups of 8, the exact chances of 7, 8, 10 and 12 or more (0.039, 0.020, 0.005 and 0.001) and
Tukey's t/2ᵗ for large groups (7/128, 10/1024, 13/8192); the Learn articles' capping heads (8), fuel
caps (12 and 7) and molding shots (12 and 8).

B vs C (Stat › Dominant-Cause Tools › B vs C test): 1/C(n_B + n_C, n_B), 1/20 for 3 and 3, and the
exact one-sided rank-sum test counted over every split of the doubled midranks.

Paired comparisons and product/process search: each characteristic's end count between good and bad
units, ranked by count, then chance.

The output is src/analyses/references/end-count.json. Run from the repository root:

    python3 scripts/references/endCount.py > src/analyses/references/end-count.json
"""
import json, random, sys
from fractions import Fraction
from itertools import combinations
from math import comb
from statistics import median

from mpmath import mp, mpf

mp.dps = 40

EXACT_MOST = 500


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


# ---- The end count ------------------------------------------------------------------------------

def one_way(high, low):
    if not (max(high) > max(low) and min(low) < min(high)):
        return None
    top = sum(Fraction(1) if v > max(low) else Fraction(1, 2) if v == max(low) else 0 for v in high)
    bottom = sum(Fraction(1) if v < min(high) else Fraction(1, 2) if v == min(high) else 0 for v in low)
    return top, bottom


def ends(first, second):
    r = one_way(first, second)
    if r:
        return r[0], r[1], 0
    r = one_way(second, first)
    if r:
        return r[0], r[1], 1
    return Fraction(0), Fraction(0), None


def brute_tail(first, second, count):
    """Every split of the pooled values between the groups."""
    pooled = first + second
    n, hits, total = len(first), 0, 0
    for chosen in combinations(range(len(pooled)), n):
        s = set(chosen)
        a = [pooled[i] for i in range(len(pooled)) if i in s]
        b = [pooled[i] for i in range(len(pooled)) if i not in s]
        top, bottom, _ = ends(a, b)
        total += 1
        hits += top + bottom >= count
    return Fraction(hits, total)


def blocks_of(first, second):
    pooled = sorted(first + second, reverse=True)
    out = []
    for i, v in enumerate(pooled):
        if i and v == pooled[i - 1]:
            out[-1] += 1
        else:
            out.append(1)
    return out


def high_ways(blocks, m, t2):
    """Splits with the group of m labels on top and twice the count at least t2."""
    k, total = len(blocks), sum(blocks)
    pre = [0]
    for s in blocks:
        pre.append(pre[-1] + s)
    ways = 0
    if 2 * total >= t2 and any(pre[b] == m for b in range(1, k)):
        ways += 1
    for i in range(1, k):
        before = pre[i]
        if before > m:
            break
        si = blocks[i]
        for kx in range(si):
            used = before + kx
            if used > m:
                break
            top2 = 2 * before + kx
            if kx >= 1 and used == m and i + 1 < k and top2 + 2 * (total - pre[i + 1]) + (si - kx) >= t2:
                ways += comb(si, kx)
            for j in range(i + 1, k - 1):
                sj, middle, after = blocks[j], pre[j] - pre[i + 1], total - pre[j + 1]
                for ky in range(sj):
                    last = sj - ky
                    rest = m - used - last
                    if rest < 0 or rest > middle or top2 + 2 * after + ky < t2:
                        continue
                    ways += comb(si, kx) * comb(sj, ky) * comb(middle, rest)
    return ways


def large_tail(count, p):
    """Tukey's chance for large groups, by the closed form of Σ_{s≥t} Σ_{a} pᵃq^{s−a}."""
    p = mpf(p)
    q = 1 - p
    t = max(int(-(-count // 1)), 2)
    if p == q:
        # Σ_{s≥t} (s − 1)pˢ, summed until a term no longer counts.
        s, total = t, mpf(0)
        while True:
            term = (s - 1) * p ** s
            total += term
            if term < total * mpf(10) ** -45:
                break
            s += 1
        g = total
    else:
        g = p * q / (p - q) * (p ** (t - 1) / q - q ** (t - 1) / p)
    return min(2 * p * q * g, mpf(1))


def tail(first, second, count):
    if count <= 0:
        return Fraction(1), True
    total = len(first) + len(second)
    if total > EXACT_MOST:
        return large_tail(count, Fraction(len(first), total)), False
    blocks = blocks_of(first, second)
    t2 = int(2 * count)
    ways = high_ways(blocks, len(first), t2) + high_ways(blocks, len(second), t2)
    p = min(Fraction(ways, comb(total, len(first))), Fraction(1))
    if total <= 20:
        check(p == brute_tail(first, second, count), f'brute force for {first}, {second}')
    return p, True


def levels(n1, n2, count):
    """Tukey's correction for unequal sizes (as Sachs gives it) and Bhote's confidence."""
    small, large = min(n1, n2), max(n1, n2)
    past = 3 * large > 9 + 4 * small
    beyond = past and large >= 2 * small
    correction = 0 if not past else (large - small + 1) // small if beyond else 1
    effective = max(count - correction, 0)
    confidence = None
    for c, level in ((13, 0.999), (10, 0.99), (7, 0.95), (6, 0.90)):
        if effective >= c:
            confidence = level
            break
    return correction, beyond, effective, confidence


def np_median(values):
    s = sorted(values)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def summary(values, missing):
    return {'n': len(values), 'missing': missing, 'median': np_median(values), 'min': min(values), 'max': max(values)}


def end_count_of(first, second):
    top, bottom, high = ends(first, second)
    count = top + bottom
    p, exact = tail(first, second, count)
    correction, beyond, effective, confidence = levels(len(first), len(second), count)
    return {'high': high, 'top': top, 'bottom': bottom, 'count': count, 'p': p, 'exact': exact, 'adjusted': correction > 0,
            'beyond': beyond, 'correction': correction, 'effective': effective, 'confidence': confidence,
            'medianDiff': np_median(first) - np_median(second)}


def end_count(inp):
    first = [v for v in inp['first'] if v is not None]
    second = [v for v in inp['second'] if v is not None]
    out = end_count_of(first, second)
    out['first'] = summary(first, len(inp['first']) - len(first))
    out['second'] = summary(second, len(inp['second']) - len(second))
    return out


# ---- B vs C -------------------------------------------------------------------------------------

def rank_sum_tail(better, current, higher):
    """The exact one-sided chance of B's rank sum, as large (higher better) or as small, given ties."""
    pooled = sorted(better + current)
    doubled = {}
    i = 0
    while i < len(pooled):
        j = i
        while j < len(pooled) and pooled[j] == pooled[i]:
            j += 1
        for v in pooled[i:j]:
            doubled[v] = i + 1 + j  # twice the midrank (i + 1 + j)/2
        i = j
    weights = [doubled[v] for v in pooled]
    w2 = sum(doubled[v] for v in better)
    # counts[r][s]: subsets of r weights summing to s.
    counts = [dict() for _ in range(len(better) + 1)]
    counts[0][0] = 1
    for w in weights:
        for r in range(len(better), 0, -1):
            for s, c in counts[r - 1].items():
                counts[r][s + w] = counts[r].get(s + w, 0) + c
    final = counts[len(better)]
    total = sum(final.values())
    hits = sum(c for s, c in final.items() if (s >= w2 if higher else s <= w2))
    return Fraction(w2, 2), Fraction(hits, total)


def b_vs_c(inp):
    better = sorted(v for v in inp['better'] if v is not None)
    current = sorted(v for v in inp['current'] if v is not None)
    higher = inp['higher']
    worst, best = (better[0], current[-1]) if higher else (better[-1], current[0])
    gap = worst - best if higher else best - worst
    overlap = sum(1 for c in current if (c >= worst if higher else c <= worst))
    w, p = rank_sum_tail(better, current, higher)
    return {'better': summary(better, len(inp['better']) - len(better)),
            'current': summary(current, len(inp['current']) - len(current)),
            'higher': higher, 'allOutrank': gap > 0, 'pAll': Fraction(1, comb(len(better) + len(current), len(better))),
            'worstBetter': worst, 'bestCurrent': best, 'gap': gap, 'overlap': overlap,
            'medianDiff': np_median(better) - np_median(current), 'rankSum': w, 'p': p}


# ---- Paired comparisons and product/process search ------------------------------------------------

def search(inp):
    features = []
    for feature in inp['features']:
        good_cells = [v for v, b in zip(feature, inp['bad']) if b is False]
        bad_cells = [v for v, b in zip(feature, inp['bad']) if b is True]
        good = [v for v in good_cells if v is not None]
        bad = [v for v in bad_cells if v is not None]
        row = end_count_of(good, bad)
        row['good'] = summary(good, len(good_cells) - len(good))
        row['bad'] = summary(bad, len(bad_cells) - len(bad))
        features.append(row)
    order = sorted(range(len(features)), key=lambda i: (-features[i]['count'], features[i]['p'], i))
    good_units = sum(1 for b in inp['bad'] if b is False)
    bad_units = sum(1 for b in inp['bad'] if b is True)
    return {'features': features, 'order': order, 'good': good_units, 'bad': bad_units,
            'unclassified': len(inp['bad']) - good_units - bad_units}


def main():
    cases = []

    def case(name, command, inp):
        run = {'end-count': end_count, 'b-vs-c': b_vs_c, 'search': search}[command]
        cases.append({'name': name, 'command': command, 'input': inp, 'output': number(run(inp))})
        return cases[-1]['output']

    # Tukey's table: exact chances for equal groups of 8 and his values for large groups.
    blocks = [1] * 16
    exact8 = {t: Fraction(high_ways(blocks, 8, 2 * t) * 2, comb(16, 8)) for t in (7, 8, 10, 12, 13)}
    check([round(float(exact8[t]), 3) for t in (7, 8, 10, 12)] == [0.039, 0.020, 0.005, 0.001], f'8 and 8: {exact8}')
    for t in (7, 10, 13):
        check(abs(large_tail(t, Fraction(1, 2)) - mpf(t) / 2 ** t) < mpf(10) ** -35, f'large {t}')

    # Tukey's correction for unequal sizes, as Sachs gives it: none while N ≤ 3 + 4n/3, one below 2n,
    # then ⌊(N − n + 1)/n⌋, which keeps the exact chance of a corrected 7 near 5% out to N = 8n.
    check([levels(6, N, 7)[0] for N in (10, 11, 12, 13, 18, 24, 30)] == [0, 0, 1, 1, 2, 3, 4], 'the correction for n = 6')
    check([levels(4, N, 7)[0] for N in (8, 9, 12)] == [0, 1, 2], 'the correction for n = 4')
    for n in (5, 8, 10, 15, 20):
        for N in (3 * n, 4 * n, 8 * n):
            t = 7 + levels(n, N, 7)[0]
            chance = Fraction(high_ways([1] * (n + N), n, 2 * t) + high_ways([1] * (n + N), N, 2 * t), comb(n + N, n))
            check(Fraction(49, 1000) < chance < Fraction(58, 1000), f'a corrected 7 for {n} and {N}: {float(chance)}')

    # The Learn article's capping heads: B high, 5 above A's highest and 3 of A below B's lowest.
    heads = case('The capping heads (the Learn article)', 'end-count', {
        'first': [14.2, 15.1, 13.8, 14.6, 15.4, 14.0, 14.9, 13.5],
        'second': [15.8, 16.3, 14.8, 15.6, 16.9, 15.2, 16.1, 14.1]})
    check(heads['count'] == 8 and heads['high'] == 1 and round(heads['p'], 3) == 0.020, 'heads')
    check(round(heads['first']['median'], 1) == 14.4 and round(heads['second']['median'], 2) == 15.7, 'heads medians')

    case('Complete separation of 3 and 3', 'end-count', {'first': [1.0, 2.0, 3.0], 'second': [4.0, 5.0, 6.0]})
    case('One group holds both extremes', 'end-count', {'first': [1.0, 9.0, 5.0, 4.0], 'second': [3.0, 4.5, 6.0, 7.0]})
    case('Ties at both boundaries', 'end-count', {
        'first': [60.0, 61.0, 62.0, 59.0, 58.0, 60.5, 59.5, 62.0],
        'second': [62.0, 63.0, 64.0, 61.0, 60.0, 58.5, 63.5, 64.5]})
    case('A tie at the very top', 'end-count', {'first': [5.0, 6.0, 7.0], 'second': [7.0, 3.0, 2.0]})
    case('Missing values', 'end-count', {'first': [10.1, None, 10.4, 10.2, 10.6, 10.3], 'second': [10.5, 10.9, None, 10.8, 11.0, 10.7, 10.2]})
    case('Unequal groups of 6 and 12, one off the count', 'end-count', {
        'first': [5.1, 5.4, 5.3, 5.8, 5.6, 5.2],
        'second': [4.2, 4.6, 4.4, 5.0, 4.8, 4.9, 4.1, 5.5, 4.3, 4.7, 4.5, 5.25]})
    case('Unequal groups of 4 and 12, past Tukey', 'end-count', {
        'first': [9.0, 9.5, 8.8, 9.2],
        'second': [8.0, 8.1, 8.3, 8.2, 8.4, 8.5, 8.6, 8.7, 8.9, 7.9, 7.8, 8.05]})
    case("Groups of 6 and 11, at Tukey's first bound", 'end-count', {
        'first': [5.1, 5.4, 5.3, 5.8, 5.6, 5.2],
        'second': [4.2, 4.6, 4.4, 5.0, 4.8, 4.9, 4.1, 5.5, 4.3, 4.7, 4.5]})
    case('Groups of 5 and 40, four off the count', 'end-count', {
        'first': [9.0, 9.5, 8.8, 9.2, 9.7],
        'second': [7.0 + 0.05 * i for i in range(39)] + [9.1]})
    case('One value each', 'end-count', {'first': [1.5], 'second': [2.5]})
    case('A billion off', 'end-count', {'first': [1e9 + v for v in (0.11, 0.13, 0.12, 0.17, 0.15)],
                                        'second': [1e9 + v for v in (0.16, 0.18, 0.21, 0.19, 0.14)]})
    case('Values near 1e-200', 'end-count', {'first': [v * 1e-200 for v in (1.1, 1.3, 1.2, 1.7, 1.5)],
                                             'second': [v * 1e-200 for v in (1.6, 1.8, 2.1, 1.9, 1.4)]})
    rng = random.Random(20261224)
    case('200 and 200, shifted, exact', 'end-count', {'first': [round(rng.gauss(10, 1), 2) for _ in range(200)],
                                                      'second': [round(rng.gauss(11.2, 1), 2) for _ in range(200)]})
    case('Ties throughout, 30 and 30 on a coarse scale', 'end-count', {'first': [float(rng.randint(0, 6)) for _ in range(30)],
                                                                      'second': [float(rng.randint(2, 9)) for _ in range(30)]})
    case('400 and 300, past the exact count', 'end-count', {'first': [rng.gauss(0, 1) for _ in range(400)],
                                                            'second': [rng.gauss(1.5, 1) for _ in range(300)]})
    case('300 and 300 apart, past the exact count', 'end-count', {'first': [float(i) for i in range(300)],
                                                                  'second': [float(i) + 290.5 for i in range(300)]})

    # B vs C: the Learn article's panels (lower warpage is better), and overlap both ways.
    panels = case('The cooling insert (the Learn article)', 'b-vs-c', {
        'better': [0.42, 0.38, 0.45], 'current': [0.71, 0.66, 0.80], 'higher': False})
    check(panels['allOutrank'] and panels['pAll'] == 0.05 and panels['p'] == 0.05, 'panels')
    check(abs(panels['gap'] - 0.21) < 1e-12 and abs(panels['medianDiff'] + 0.29) < 1e-12, 'panels gap')
    case('Higher is better, one overlap', 'b-vs-c', {'better': [7.1, 6.8, 7.4, 7.0], 'current': [6.5, 6.9, 6.2, 6.6], 'higher': True})
    case('One B against 19 C', 'b-vs-c', {'better': [3.2], 'current': [2.0 + 0.05 * i for i in range(19)], 'higher': True})
    case('Ties between B and C', 'b-vs-c', {'better': [5.0, 6.0, 6.0], 'current': [6.0, 4.0, 3.0], 'higher': True})
    case('B worse than C', 'b-vs-c', {'better': [10.4, 10.9, 10.7], 'current': [10.1, 10.2, 10.0], 'higher': False})
    case('Missing values', 'b-vs-c', {'better': [12.0, None, 13.5, 12.8], 'current': [11.0, 11.6, None, 12.1, 10.9], 'higher': True})
    case('50 and 50', 'b-vs-c', {'better': [round(rng.gauss(10.5, 1), 1) for _ in range(50)],
                                 'current': [round(rng.gauss(10, 1), 1) for _ in range(50)], 'higher': True})

    # Paired comparisons: the Learn article's fuel caps, flatness and hardness (good first).
    caps = case('The fuel caps (the Learn article)', 'search', {
        'features': [[0.04, 0.06, 0.03, 0.05, 0.07, 0.05, 0.12, 0.09, 0.15, 0.11, 0.10, 0.13],
                     [62, 64, 61, 65, 63, 66, 67, 70, 63.5, 69, 71, 65.5]],
        'bad': [False] * 6 + [True] * 6})
    check(caps['features'][0]['count'] == 12 and round(caps['features'][0]['p'], 3) == 0.002, 'flatness')
    check(caps['features'][1]['count'] == 7 and round(caps['features'][1]['p'], 3) == 0.035, 'hardness')
    # Product/process search: the Learn article's hold pressure and cushion.
    shots = case('The molding shots (the Learn article)', 'search', {
        'features': [[612, 605, 618, 609, 615, 603, 611, 607, 588, 596, 579, 601, 592, 585, 606, 604],
                     [4.1, 3.8, 4.4, 3.9, 4.2, 3.6, 4.0, 4.3, 3.2, 3.5, 2.9, 3.95, 3.4, 3.0, 3.85, 4.15]],
        'bad': [False] * 8 + [True] * 8})
    check(shots['features'][0]['count'] == 12 and round(shots['features'][0]['p'], 3) == 0.001, 'hold pressure')
    check(shots['features'][1]['count'] == 8 and round(shots['features'][1]['p'], 3) == 0.020, 'cushion')
    case('Units of no status and missing values', 'search', {
        'features': [[1.0, 2.0, None, 4.0, 5.0, 6.0, 7.0], [3.0, 3.0, 3.0, 2.0, 9.0, 1.0, 5.0], [0.5, 0.4, 0.6, 0.9, 0.8, 0.7, 0.3]],
        'bad': [False, False, False, None, True, True, True]})
    # A perfect split of 3 good units against 20 bad: the correction takes 6 off its 23.
    split = case('A perfect split of 3 good against 20 bad', 'search', {
        'features': [[1.0, 1.2, 1.1] + [2.0 + 0.1 * i for i in range(20)], [5.0, 3.0, 4.0] + [4.5 - 0.05 * i for i in range(20)]],
        'bad': [False] * 3 + [True] * 20})
    check(split['features'][0]['count'] == 23 and split['features'][0]['correction'] == 6
          and split['features'][0]['confidence'] == 0.999, 'the perfect split')
    case('Ranks tied by count, then chance', 'search', {
        'features': [[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0], [6.0, 5.0, 4.0, 3.0, 2.0, 1.0]],
        'bad': [False, False, False, True, True, True]})

    json.dump({'source': 'scripts/references/endCount.py (exact fractions; mpmath at 40 digits past 500 values)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
