"""
Reference values for StatLab's Stat › Quality Tools › Attribute agreement
analysis (crates/statlab-engine/src/attribute_agreement.rs).

Appraisers rate each of n samples m times (trials) into k categories, and each
sample may have a known standard rating. Each case is worked out as Minitab
22.6's help describes the method, in exact fractions where the statistics are
ratios of whole numbers and with mpmath at 40 significant digits for the rest:

- Assessment agreement: a sample counts as matched within an appraiser when all
  of the appraiser's trials agree; against the standard when every trial is the
  standard; between appraisers when every rating of every appraiser agrees; and
  all appraisers against the standard when every rating is the standard. The
  interval is Clopper and Pearson's: the α/2 and 1 − α/2 quantiles of
  Beta(x, N − x + 1) and Beta(x + 1, N − x), with α instead of α/2 for the
  bound that is not 0% or 100% when every sample or none matched.
- Fleiss' kappa with x_ij the ratings of sample i in category j among m:
  p_j = Σx_ij/(nm), κ_j = 1 − Σx_ij(m − x_ij)/(nm(m − 1)p_jq_j),
  κ = 1 − (nm² − ΣΣx_ij²)/(nm(m − 1)Σp_jq_j), Var(κ_j) = 2/(nm(m − 1)) and
  Var(κ) = 2/(nm(m − 1)(Σp_jq_j)²)·[(Σp_jq_j)² − Σp_jq_j(q_j − p_j)], each
  tested by z = κ/SE against 0 with the upper tail. Within an appraiser m is
  the appraiser's trials; between appraisers, every trial of every appraiser.
  Against the standard, each trial is paired with the standard (m = 2) and the
  kappas averaged over the trials, with Var = ΣVar/T². A category no rating of
  the set falls in (or every rating does) has no kappa.
- Kendall's coefficient of concordance for ordered categories, the trials as
  judges ranking the samples with mid-ranks for ties:
  W = (12ΣR_i² − 3k²N(N + 1)²)/(k²N(N² − 1) − kΣT_j), T_j = Σ(t³ − t) over
  each trial's ties, tested by χ² = k(N − 1)W on N − 1 degrees of freedom.
- Kendall's correlation coefficient with the standard: each trial's tau-b,
  (C − D)/√((N(N − 1)/2 − T_X)(N(N − 1)/2 − T_Y)), averaged over the k trials,
  tested by z = (τ̄ ∓ 2/(kN(N − 1)))·3√(kN(N − 1))/√(2(2N + 5)) (the
  correction toward 0) against its upper tail.
- For two categories with a standard, each appraiser's disagreements: the
  samples whose standard is the first category that every trial put in the
  second (as a percent of the samples whose standard is the first), the
  reverse, and the samples whose trials differ (of all samples).

The published example: the textile print quality study Minitab's help works
(four appraisers rate 50 fabric samples twice on a 1 to 5 scale, against a
standard), every number it prints. The overall kappas are also held to
statsmodels' `fleiss_kappa` and each tau-b to SciPy's `kendalltau`.

The output is src/analyses/references/attribute-agreement.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/attributeAgreement.py > src/analyses/references/attribute-agreement.json
"""
import json, random, sys
from fractions import Fraction
import mpmath as mp
from scipy import stats
from statsmodels.stats.inter_rater import fleiss_kappa

mp.mp.dps = 40


def number(x):
    return None if x is None else float(x)


def upper_normal(z):
    return mp.erfc(mp.mpf(z) / mp.sqrt(2)) / 2


def beta_quantile(q, a, b):
    """The x with I_x(a, b) = q, by bisection to 40 digits."""
    lo, hi = mp.mpf(0), mp.mpf(1)
    for _ in range(200):
        mid = (lo + hi) / 2
        if mp.betainc(a, b, 0, mid, regularized=True) < q:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def agreement(matched, inspected, level):
    alpha = 1 - mp.mpf(level)
    lower = mp.mpf(0) if matched == 0 else beta_quantile(alpha if matched == inspected else alpha / 2, matched, inspected - matched + 1)
    upper = mp.mpf(1) if matched == inspected else beta_quantile(1 - (alpha if matched == 0 else alpha / 2), matched + 1, inspected - matched)
    return {
        'inspected': inspected, 'matched': matched, 'percent': number(Fraction(100 * matched, inspected)),
        'lower': number(100 * lower), 'upper': number(100 * upper),
    }


def fleiss_parts(rows, k):
    """Each category's kappa and variance, then the overall ones, as exact fractions (None where undefined)."""
    n, m = len(rows), len(rows[0])
    x = [[row.count(c) for c in range(k)] for row in rows]
    p = [Fraction(sum(xi[j] for xi in x), n * m) for j in range(k)]
    base = Fraction(2, n * m * (m - 1))
    parts = []
    for j in range(k):
        pq = p[j] * (1 - p[j])
        parts.append((None if pq == 0 else 1 - Fraction(sum(xi[j] * (m - xi[j]) for xi in x), n * m * (m - 1)) / pq, base))
    spq = sum(pj * (1 - pj) for pj in p)
    if spq == 0:
        parts.append((None, None))
    else:
        kappa = 1 - Fraction(n * m * m - sum(v * v for xi in x for v in xi), n * m * (m - 1)) / spq
        var = base / spq**2 * (spq**2 - sum(pj * (1 - pj) * (1 - 2 * pj) for pj in p))
        parts.append((kappa, var))
        table = [[xi[j] for j in range(k)] for xi in x]
        assert abs(fleiss_kappa(table) - float(kappa)) < 1e-12
    return parts


def kappa_rows(parts):
    out = []
    for kappa, var in parts:
        se = None if var is None else mp.sqrt(mp.mpf(var.numerator) / var.denominator)
        if kappa is None or se is None or se == 0:
            out.append({'kappa': number(kappa), 'se': number(se), 'z': None, 'p': None})
        else:
            z = mp.mpf(kappa.numerator) / kappa.denominator / se
            out.append({'kappa': number(kappa), 'se': number(se), 'z': number(z), 'p': number(upper_normal(z))})
    return out


def averaged(sets):
    """Kappas averaged over trials, variances summed over T²; undefined if any trial's is."""
    T = len(sets)
    out = []
    for j in range(len(sets[0])):
        kappas = [s[j][0] for s in sets]
        variances = [s[j][1] for s in sets]
        out.append((None if any(v is None for v in kappas) else sum(kappas) / T,
                    None if any(v is None for v in variances) else sum(variances) / T**2))
    return out


def midranks(values):
    """Twice each value's mid-rank (whole numbers), and Σ(t³ − t) over its ties."""
    order = sorted(set(values))
    below, ties, two = 0, 0, {}
    for v in order:
        t = values.count(v)
        two[v] = 2 * below + t + 1
        ties += t**3 - t
        below += t
    return [two[v] for v in values], ties


def concordance(trials):
    """Kendall's W of the trials (each a list over the samples), its chi-square and p."""
    k, N = len(trials), len(trials[0])
    sums = [0] * N
    T = 0
    for t in trials:
        r2, ties = midranks(t)
        T += ties
        sums = [s + r for s, r in zip(sums, r2)]
    numerator = 3 * sum(s * s for s in sums) - 3 * k * k * N * (N + 1) ** 2  # 12ΣR² with R = s/2
    denominator = k * k * N * (N * N - 1) - k * T
    if N < 2 or denominator <= 0:
        return None
    W = Fraction(numerator, denominator)
    chi = k * (N - 1) * W
    p = mp.gammainc(mp.mpf(N - 1) / 2, mp.mpf(chi.numerator) / chi.denominator / 2, mp.inf, regularized=True)
    return {'coef': number(W), 'chiSquare': number(chi), 'df': N - 1, 'p': number(p)}


def tau_b(xs, ys):
    N = len(xs)
    C = D = 0
    for i in range(N):
        for j in range(i + 1, N):
            s = (xs[i] - xs[j]) * (ys[i] - ys[j])
            C += s > 0
            D += s < 0
    pairs = N * (N - 1) // 2
    tx = sum(c * (c - 1) // 2 for c in (xs.count(v) for v in set(xs)))
    ty = sum(c * (c - 1) // 2 for c in (ys.count(v) for v in set(ys)))
    if pairs == tx or pairs == ty:
        return None
    tau = mp.mpf(C - D) / mp.sqrt(mp.mpf(pairs - tx) * (pairs - ty))
    assert abs(stats.kendalltau(xs, ys).statistic - float(tau)) < 1e-13
    return tau


def correlation(trials, standard):
    taus = [tau_b(t, standard) for t in trials]
    if any(t is None for t in taus):
        return None
    k, N = len(trials), len(standard)
    tc = mp.fsum(taus) / k
    se = mp.sqrt(2 * (2 * N + 5)) / (3 * mp.sqrt(k * N * (N - 1)))
    shift = mp.mpf(2) / (k * N * (N - 1))
    # The continuity correction moves tau toward 0 and stops there; the test is one-sided.
    z = (max(tc - shift, 0) if tc > 0 else min(tc + shift, 0)) / se
    return {'coef': number(tc), 'se': number(se), 'z': number(z), 'p': number(upper_normal(z))}


CASES = []


def case(name, ratings, k, standard=None, ordered=False, level=0.95):
    """ratings[a][s] is the list of appraiser a's trials on sample s (category indices 0..k-1)."""
    A, n, m = len(ratings), len(ratings[0]), len(ratings[0][0])
    expected = {'appraisers': A, 'samples': n, 'trials': m, 'categories': k}
    trial_vectors = lambda a: [[ratings[a][s][t] for s in range(n)] for t in range(m)]
    if m >= 2:
        within = []
        for a in range(A):
            rows = ratings[a]
            entry = agreement(sum(len(set(r)) == 1 for r in rows), n, level)
            entry['kappa'] = kappa_rows(fleiss_parts(rows, k))
            entry['kendall'] = concordance(trial_vectors(a)) if ordered else None
            within.append(entry)
        expected['within'] = within
    else:
        expected['within'] = None
    if standard is not None:
        each = []
        for a in range(A):
            rows = ratings[a]
            entry = agreement(sum(set(r) == {standard[s]} for s, r in enumerate(rows)), n, level)
            entry['kappa'] = kappa_rows(averaged([fleiss_parts([[t[s], standard[s]] for s in range(n)], k) for t in trial_vectors(a)]))
            entry['kendall'] = correlation(trial_vectors(a), standard) if ordered else None
            if k == 2:
                first = [s for s in range(n) if standard[s] == 0]
                second = [s for s in range(n) if standard[s] == 1]
                as_second = sum(set(rows[s]) == {1} for s in first)
                as_first = sum(set(rows[s]) == {0} for s in second)
                mixed = sum(len(set(r)) > 1 for r in rows)
                entry['disagreement'] = {
                    'firstAsSecond': as_second, 'firstSamples': len(first),
                    'secondAsFirst': as_first, 'secondSamples': len(second),
                    'mixed': mixed if m >= 2 else None,
                }
            else:
                entry['disagreement'] = None
            each.append(entry)
        expected['vsStandard'] = each
    else:
        expected['vsStandard'] = None
    if A >= 2:
        rows = [[r for a in range(A) for r in ratings[a][s]] for s in range(n)]
        between = agreement(sum(len(set(r)) == 1 for r in rows), n, level)
        between['kappa'] = kappa_rows(fleiss_parts(rows, k))
        between['kendall'] = concordance([v for a in range(A) for v in trial_vectors(a)]) if ordered else None
        expected['between'] = between
    else:
        expected['between'] = None
    if standard is not None:
        rows = [[r for a in range(A) for r in ratings[a][s]] for s in range(n)]
        every = agreement(sum(set(r) == {standard[s]} for s, r in enumerate(rows)), n, level)
        vectors = [v for a in range(A) for v in trial_vectors(a)]
        every['kappa'] = kappa_rows(averaged([fleiss_parts([[t[s], standard[s]] for s in range(n)], k) for t in vectors]))
        every['kendall'] = correlation(vectors, standard) if ordered else None
        expected['allVsStandard'] = every
    else:
        expected['allVsStandard'] = None
    CASES.append({
        'name': name,
        'input': {'categories': k, 'ratings': ratings, 'standard': standard, 'ordered': ordered, 'level': level},
        'expected': expected,
    })
    return expected


def printed(value, shown, decimals):
    return value is not None and abs(value - shown) <= 0.5 * 10 ** -decimals + 1e-12


# The textile print quality study Minitab's help works: four appraisers rate 50 fabric samples twice
# on a 1 to 5 scale, each sample with its standard (samples in order, each appraiser's two trials as
# the worksheet lists them).
TEXTILE_APPRAISERS = ['Amanda', 'Britt', 'Eric', 'Mike']
TEXTILE_STANDARD = [5, 3, 1, 2, 1, 3, 4, 5, 2, 1, 5, 4, 1, 3, 2, 4, 1, 2, 3, 5, 5, 4, 3, 2, 2, 4, 1, 2, 5, 3, 5, 2, 1, 3, 1, 2, 5,
                    4, 2, 3, 1, 2, 2, 3, 3, 5, 4, 5, 4, 1]
TEXTILE = {
    'Amanda': '55 33 11 22 11 22 44 55 22 11 55 44 11 33 22 44 11 22 33 55 55 44 33 22 22 44 11 22 55 33 55 33 11 33 11 33 55 44 '
              '22 33 11 22 22 33 33 55 44 55 44 11',
    'Britt': '55 33 11 22 11 22 44 55 22 11 55 44 11 33 22 44 11 23 33 55 55 44 33 22 22 44 11 22 55 33 55 23 11 22 11 22 55 44 '
             '22 33 11 22 22 33 33 55 44 55 44 11',
    'Eric': '55 34 11 22 11 22 44 55 22 11 55 34 11 33 22 44 11 22 33 55 55 44 33 22 12 44 11 22 55 33 55 21 11 34 11 22 55 44 '
            '22 22 11 22 21 33 33 55 44 55 34 11',
    'Mike': '55 33 11 22 11 23 44 55 22 11 55 44 11 33 22 44 11 22 33 55 54 44 33 22 22 44 11 22 55 33 55 22 11 33 11 32 45 44 '
            '22 33 11 22 23 33 33 55 44 55 44 11',
}
textile_ratings = [[[int(c) - 1 for c in pair] for pair in TEXTILE[a].split()] for a in TEXTILE_APPRAISERS]
textile = case('The textile print quality study of the help', textile_ratings, 5, [v - 1 for v in TEXTILE_STANDARD], ordered=True)
WITHIN = [(50, 94.18, 100.00), (48, 86.29, 99.51), (43, 73.26, 94.18), (45, 78.19, 96.67)]
for entry, (matched, lo, hi) in zip(textile['within'], WITHIN):
    assert entry['matched'] == matched and printed(entry['lower'], lo, 2) and printed(entry['upper'], hi, 2)
VS = [(47, 83.45, 98.75), (46, 80.77, 97.78), (41, 68.56, 91.42), (45, 78.19, 96.67)]
for entry, (matched, lo, hi) in zip(textile['vsStandard'], VS):
    assert entry['matched'] == matched and printed(entry['lower'], lo, 2) and printed(entry['upper'], hi, 2)
WITHIN_KAPPA = {
    'Britt': [1.0, 0.89605, 0.86450, 1.0, 1.0, 0.94965], 'Eric': [0.83060, 0.84000, 0.70238, 0.70238, 1.0, 0.82354],
    'Mike': [1.0, 0.83060, 0.81917, 0.86450, 0.86450, 0.87472],
}
for a, values in WITHIN_KAPPA.items():
    rows = textile['within'][TEXTILE_APPRAISERS.index(a)]['kappa']
    assert all(printed(r['kappa'], v, 5) for r, v in zip(rows, values)) and printed(rows[0]['se'], 0.141421, 6)
assert printed(textile['within'][1]['kappa'][5]['se'], 0.071401, 6) and printed(textile['within'][1]['kappa'][5]['z'], 13.3002, 4)
assert printed(textile['within'][0]['kappa'][5]['se'], 0.071052, 6)
for entry, (w, chi) in zip(textile['within'], [(1.0, 98.0), (0.99448, 97.4587), (0.98446, 96.4769), (0.98700, 96.7256)]):
    assert printed(entry['kendall']['coef'], w, 5) and printed(entry['kendall']['chiSquare'], chi, 4)
assert printed(textile['within'][2]['kendall']['p'], 0.0001, 4)
VS_OVERALL = [(0.92476, 0.050257), (0.92462, 0.050396), (0.86163, 0.050500), (0.93732, 0.050211)]
for entry, (kappa, se) in zip(textile['vsStandard'], VS_OVERALL):
    assert printed(entry['kappa'][5]['kappa'], kappa, 5) and printed(entry['kappa'][5]['se'], se, 6)
    assert printed(entry['kappa'][0]['se'], 0.1, 6)
for entry, tau in zip(textile['vsStandard'], [0.967386, 0.967835, 0.951863, 0.975168]):
    assert printed(entry['kendall']['coef'], tau, 6) and printed(entry['kendall']['se'], 0.0690066, 7)
assert printed(textile['vsStandard'][0]['kendall']['z'], 14.0128, 4)
between = textile['between']
assert between['matched'] == 37 and printed(between['lower'], 59.66, 2) and printed(between['upper'], 85.37, 2)
for r, v in zip(between['kappa'], [0.954392, 0.827694, 0.772541, 0.891127, 0.968148, 0.881705]):
    assert printed(r['kappa'], v, 6)
assert printed(between['kappa'][0]['se'], 0.0267261, 7) and printed(between['kappa'][5]['se'], 0.0134362, 7)
assert printed(between['kappa'][5]['z'], 65.6218, 4)
assert printed(between['kendall']['coef'], 0.976681, 6) and printed(between['kendall']['chiSquare'], 382.859, 3)
every = textile['allVsStandard']
assert every['matched'] == 37
for r, v in zip(every['kappa'], [0.977897, 0.849068, 0.814992, 0.944580, 0.983756, 0.912082]):
    assert printed(r['kappa'], v, 6)
assert printed(every['kappa'][0]['se'], 0.05, 7) and printed(every['kappa'][5]['se'], 0.0251705, 7)
assert printed(every['kendall']['coef'], 0.965563, 6) and printed(every['kendall']['se'], 0.0345033, 7)
assert printed(every['kendall']['z'], 27.9817, 4)

case('The textile study, unordered, at 90%', textile_ratings, 5, [v - 1 for v in TEXTILE_STANDARD], level=0.90)
case('The textile study without its standard', textile_ratings, 5, ordered=True)

# A pass/fail visual check (0 = pass, 1 = fail): three inspectors, 20 parts, three trials, against
# the standard, with the disagreement table.
rng = random.Random(20261221)
PASS_STANDARD = [0, 0, 1, 0, 1, 1, 0, 0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 0]
pass_fail = [[[s if rng.random() > slip else 1 - s for _ in range(3)] for s in PASS_STANDARD] for slip in (0.05, 0.12, 0.25)]
case('Three inspectors pass or fail 20 parts three times', pass_fail, 2, PASS_STANDARD)
case('The pass/fail study at 99%', pass_fail, 2, PASS_STANDARD, level=0.99)
# One trial each: no within-appraiser tables; the disagreement table without its mixed count.
case('One trial each', [[[r[0]] for r in ratings] for ratings in pass_fail], 2, PASS_STANDARD)
# One appraiser: no between-appraisers tables.
case('One appraiser, ordered', [textile_ratings[2]], 5, [v - 1 for v in TEXTILE_STANDARD], ordered=True)
# Categories no one used, and an appraiser who rates every sample the same.
case('A category no one used', [[[min(r, 2) for r in s] for s in a] for a in textile_ratings], 6, [min(v - 1, 2) for v in TEXTILE_STANDARD],
     ordered=True)
case('An appraiser who passes everything', [[[0, 0] for _ in PASS_STANDARD], [[s, s] for s in PASS_STANDARD]], 2, PASS_STANDARD,
     ordered=True)
# Perfect agreement everywhere.
case('Perfect agreement', [[[s, s] for s in PASS_STANDARD]] * 3, 2, PASS_STANDARD, ordered=True)
# A larger study: 120 samples, five appraisers, three trials, seven ordered categories.
rng = random.Random(7)
big_standard = [rng.randrange(7) for _ in range(120)]
big = [[[min(6, max(0, s + rng.choice((-1, 0, 0, 0, 0, 1)) * (rng.random() < 0.2 + 0.1 * a))) for _ in range(3)] for s in big_standard]
       for a in range(5)]
case('120 samples, five appraisers, seven ordered categories', big, 7, big_standard, ordered=True)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
