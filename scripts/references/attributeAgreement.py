"""
Reference values for StatLab's Stat › Quality Tools › Attribute agreement
analysis (crates/statlab-engine/src/attribute_agreement.rs).

Appraisers rate each of n samples m times (trials) into k categories, and each
sample may have a known standard rating. Each case is worked out by the
methods common quality software's help documents (Fleiss, 1971; Kendall and
Babington Smith, 1939; Kendall, 1945), in exact fractions where the
statistics are ratios of whole numbers and with mpmath at 40 significant
digits for the rest:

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

The worked example is StatLab's own: four inspectors grade the finish of 50
painted panels twice on a 1 to 5 scale, against a standard. Every table of it
is worked out again in doubles: the intervals from SciPy's beta quantiles,
every kappa (each category's as Fleiss' kappa of that category against the
rest) by statsmodels' `fleiss_kappa`, Kendall's W from SciPy's mid-ranks and
each tau-b by SciPy's `kendalltau`. The overall kappas of every case are also
held to statsmodels' `fleiss_kappa` and each tau-b to SciPy's `kendalltau`.

The output is src/analyses/references/attribute-agreement.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/attributeAgreement.py > src/analyses/references/attribute-agreement.json
"""
import json, math, random, sys
from fractions import Fraction
import mpmath as mp
import numpy as np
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


# StatLab's own study: four inspectors grade the finish of 50 painted panels twice on a 1 to 5 scale,
# each panel with its standard (10 of each grade, panels in order, each inspector's two trials).
PANEL_INSPECTORS = ['Ana', 'Ben', 'Carla', 'Dev']
PANEL_STANDARD = [3, 4, 5, 3, 5, 3, 1, 2, 3, 2, 2, 5, 2, 4, 3, 1, 3, 2, 1, 1, 4, 5, 1, 3, 4, 4, 3, 2, 2, 3, 4, 4, 4, 2, 1, 3, 1, 5, 2, 5,
                  2, 1, 5, 1, 5, 1, 5, 4, 4, 5]
PANELS = {
    'Ana': '33 44 55 33 55 33 11 22 33 22 22 55 32 44 33 11 33 22 11 11 44 55 11 33 44 44 33 22 22 32 44 44 44 22 11 33 11 55 22 55 '
           '22 11 55 11 55 11 55 44 44 55',
    'Ben': '33 44 55 33 55 33 11 22 34 23 21 55 22 44 33 11 33 22 11 21 44 55 11 33 44 44 33 22 22 33 44 45 44 22 11 33 11 55 22 55 '
           '22 11 55 11 55 11 55 44 44 55',
    'Carla': '33 44 55 33 55 33 11 22 33 22 23 45 32 44 33 11 33 23 11 11 44 55 11 33 44 44 32 22 22 33 43 44 44 22 11 33 11 55 22 55 '
             '22 11 55 12 45 11 55 44 44 55',
    'Dev': '33 44 55 33 55 33 11 22 34 22 22 55 22 44 33 11 33 23 11 11 44 55 11 33 44 44 33 22 22 33 44 44 44 21 11 33 11 55 22 55 '
           '22 11 55 11 55 11 55 44 44 55',
}
panel_ratings = [[[int(c) - 1 for c in pair] for pair in PANELS[a].split()] for a in PANEL_INSPECTORS]
panel_standard = [v - 1 for v in PANEL_STANDARD]
panels = case('Four inspectors grade 50 painted panels twice', panel_ratings, 5, panel_standard, ordered=True)


def check_study(result, ratings, standard, k, level):
    """Every table of an ordered study with a standard, again in doubles with SciPy and statsmodels:
    the matches counted directly, Clopper and Pearson's limits from SciPy's beta quantiles, each
    category's kappa as Fleiss' kappa of that category against the rest (statsmodels), Kendall's W
    from SciPy's mid-ranks and its chi-square tail, and Kendall's tau-b from SciPy's kendalltau."""
    alpha = 1 - level

    def limits(entry, matched, n):
        lower = 0 if matched == 0 else stats.beta.ppf(alpha if matched == n else alpha / 2, matched, n - matched + 1)
        upper = 1 if matched == n else stats.beta.ppf(1 - (alpha if matched == 0 else alpha / 2), matched + 1, n - matched)
        assert entry['matched'] == matched and abs(entry['lower'] - 100 * lower) < 1e-9 and abs(entry['upper'] - 100 * upper) < 1e-9, entry

    def kappas(rows_by_set, entry_kappas):
        """Fleiss' kappas of each set of rows (one set, or one per trial against the standard), averaged."""
        for j in range(k + 1):
            values = []
            for rows in rows_by_set:
                counts = np.array([[row.count(c) for c in range(k)] for row in rows])
                table = counts if j == k else np.column_stack([counts[:, j], counts.sum(axis=1) - counts[:, j]])
                values.append(fleiss_kappa(table))
            assert abs(entry_kappas[j]['kappa'] - sum(values) / len(values)) < 1e-12, (j, entry_kappas[j])
            if entry_kappas[j]['z'] is not None:
                assert abs(entry_kappas[j]['p'] - stats.norm.sf(entry_kappas[j]['z'])) < 1e-12

    def kendall_w(trials, entry):
        ranks = np.array([stats.rankdata(t) for t in trials])
        m, N = ranks.shape
        ties = sum(float(np.sum(c ** 3 - c)) for t in trials for c in [np.unique(t, return_counts=True)[1]])
        w = 12 * np.sum((ranks.sum(axis=0) - m * (N + 1) / 2) ** 2) / (m * m * (N ** 3 - N) - m * ties)
        assert abs(entry['coef'] - w) < 1e-12 and abs(entry['p'] - stats.chi2.sf(m * (N - 1) * w, N - 1)) < 1e-12, entry

    def kendall_tau(trials, entry):
        tau = np.mean([stats.kendalltau(t, standard).statistic for t in trials])
        m, N = len(trials), len(standard)
        se = math.sqrt(2 * (2 * N + 5)) / (3 * math.sqrt(m * N * (N - 1)))
        z = (tau - 2 / (m * N * (N - 1))) / se
        assert abs(entry['coef'] - tau) < 1e-12 and abs(entry['z'] - z) < 1e-9 and abs(entry['p'] - stats.norm.sf(z)) < 1e-12, entry

    n, m = len(standard), len(ratings[0][0])
    for a, rows in enumerate(ratings):
        trials = [[rows[i][t] for i in range(n)] for t in range(m)]
        limits(result['within'][a], sum(len(set(r)) == 1 for r in rows), n)
        kappas([rows], result['within'][a]['kappa'])
        kendall_w(trials, result['within'][a]['kendall'])
        limits(result['vsStandard'][a], sum(set(r) == {standard[i]} for i, r in enumerate(rows)), n)
        kappas([[[t[i], standard[i]] for i in range(n)] for t in trials], result['vsStandard'][a]['kappa'])
        kendall_tau(trials, result['vsStandard'][a]['kendall'])
    every = [[r for rows in ratings for r in rows[i]] for i in range(n)]
    vectors = [[rows[i][t] for i in range(n)] for rows in ratings for t in range(m)]
    limits(result['between'], sum(len(set(r)) == 1 for r in every), n)
    kappas([every], result['between']['kappa'])
    kendall_w(vectors, result['between']['kendall'])
    limits(result['allVsStandard'], sum(set(r) == {standard[i]} for i, r in enumerate(every)), n)
    kappas([[[t[i], standard[i]] for i in range(n)] for t in vectors], result['allVsStandard']['kappa'])
    kendall_tau(vectors, result['allVsStandard']['kendall'])


check_study(panels, panel_ratings, panel_standard, 5, 0.95)

case('The panel study, unordered, at 90%', panel_ratings, 5, panel_standard, level=0.90)
case('The panel study without its standard', panel_ratings, 5, ordered=True)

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
case('One appraiser, ordered', [panel_ratings[2]], 5, panel_standard, ordered=True)
# Categories no one used, and an appraiser who rates every sample the same.
case('A category no one used', [[[min(r, 2) for r in s] for s in a] for a in panel_ratings], 6, [min(v, 2) for v in panel_standard],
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
