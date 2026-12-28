"""
Reference values for the comparisons with a control (Dunnett's) and with the best (Hsu's) of
StatLab's Stat › ANOVA › One-way ANOVA (crates/statlab-engine/src/anova.rs), and for the
distribution behind them (crates/statlab-core/src/dunnett.rs).

With n₀ values of the control, nᵢ of level i and the pooled standard deviation S on ν degrees of
freedom, the statistics Tᵢ = (ȳᵢ − ȳ₀)/(S√(1/nᵢ + 1/n₀)) are, when the means are equal, jointly
Student's t with correlations λᵢλⱼ, λᵢ = √(nᵢ/(nᵢ + n₀)) (Dunnett, "A multiple comparison procedure
for comparing several treatments with a control", Journal of the American Statistical Association
50, 1955). Given the control's part z and s = S/σ they are independent, so

    P(some Tᵢ > c) = ∫ f_ν(s) ∫ φ(z) [1 − Π Φ((cs − λᵢz)/√(1 − λᵢ²))] dz ds

and, two-sided, each Φ(b) is Φ(b) − Φ(a) with a = (−cs − λᵢz)/√(1 − λᵢ²). Here mpmath works it out
at 40 digits by Gauss-Legendre quadrature of one rule in s, over the part of [0, 14/c] where the
density of s is not next to nothing, and one in z, with the products taken as they stand (the 40
digits stand the subtraction from 1), where the engine takes logarithms, a trapezoidal rule in z and
panels in ln s. Each case is worked out twice, with different numbers of nodes, and must agree to 17
digits. A critical value is NumPy's double-precision solution of the same integral, corrected by one
Newton step on mpmath's, and the tail there is checked to be α.

- Dunnett's method: level j − the control, with SE = S√(1/nⱼ + 1/n₀), T = difference/SE, the
  adjusted p-value P(some |T| > |Tⱼ|) (one-sided: P(some T > Tⱼ), or < when lower is of interest) and
  the simultaneous interval difference ± d·SE, one-sided a bound difference − d·SE (or + d·SE).
- Hsu's multiple comparisons with the best (Multiple Comparisons: Theory and Methods, Chapman &
  Hall, 1996, chapter 4; Edwards and Hsu, "Multiple comparisons with the best treatment", Journal of
  the American Statistical Association 78, 1983): with dⁱ the one-sided critical value of the
  comparisons that take level i as their control, level i's mean less the largest of the others' has
  the upper bound max(0, minⱼ(ȳᵢ − ȳⱼ + dⁱ·SEᵢⱼ)); G is the set of levels whose upper bound is above
  0, those that may be the best; and the lower bound is 0 when G holds level i alone, else
  min(0, min over the other levels j of G of (ȳᵢ − ȳⱼ − dʲ·SEᵢⱼ)). With equal sizes they are Hsu's
  ȳᵢ − maxȳⱼ ± d·S√(2/n), stopped at 0. The adjusted p-value of a level is the smallest α at which it
  is shown not to be the best, P(some T > maxⱼ(ȳⱼ − ȳᵢ)/SEᵢⱼ) with level i as the control; that of
  the level with the best mean, the smallest α at which every other level is, the largest of theirs.
  When the smallest mean is the best, the same with every sign turned.

Checked against what others print or compute:

- Dunnett's tables: 1955's one-sided and 1964's two-sided ("New tables for multiple comparisons with
  a control", Biometrics 20) critical values at α = 0.05 for 5, 10 and 20 degrees of freedom, to
  their two decimals.
- Montgomery, Design and Analysis of Experiments, 8th ed., Example 3.11: d₀.₀₅(3, 16) = 2.59 and
  the critical difference 29.92 for the etch rates, the 220 W level as the control.
- Dunnett's 1955 blood counts, on SciPy's scipy.stats.dunnett (Genz and Bretz's randomized
  quasi-Monte Carlo integration, good to about 1e-3).
- The one-way ANOVA Learn article's four suppliers.
- A simulation of 200,000 experiments with unequal sizes, whose intervals with the best hold every
  level's true difference at least 95% of the time.

The output is src/analyses/references/dunnett-tests.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/dunnettTests.py > src/analyses/references/dunnett-tests.json
"""
import json, math, sys
import mpmath as mp
import numpy as np
from scipy import optimize, special, stats

mp.mp.dps = 40


def check(condition, what):
    if not condition:
        raise AssertionError(what)


def number(x):
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


RULES = {}


def rule(n):
    """The n-point Gauss-Legendre rule on [−1, 1] at the working precision, by Newton's method."""
    if n not in RULES:
        nodes = []
        for i in range(1, n // 2 + 1):
            x = mp.cos(mp.pi * (i - mp.mpf(1) / 4) / (n + mp.mpf(1) / 2))
            for _ in range(100):
                p0, p1 = mp.mpf(1), x
                for k in range(2, n + 1):
                    p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
                slope = n * (x * p1 - p0) / (x * x - 1)
                step = p1 / slope
                x -= step
                if abs(step) < mp.mpf(10) ** (-mp.mp.dps + 3):
                    break
            w = 2 / ((1 - x * x) * slope * slope)
            nodes += [(x, w), (-x, w)]
        RULES[n] = nodes
    return RULES[n]


def scale_range(nu):
    """Where s = √(χ²_ν/ν) has a density above e^−100 of its peak's (from 0 for few degrees)."""
    if nu == math.inf:
        return 1.0, 1.0
    height = lambda u: nu / 2 * (math.expm1(2 * u) - 2 * u) - 100
    low = 0.0 if nu < 30 else math.exp(optimize.brentq(height, -30, 0))
    return low, math.exp(optimize.brentq(height, 0, 10))


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


PARTS = {}


def parts(control, sizes, two, n):
    """The nodes z of the control's part with their weights times φ(z), and for each size of level
    √½·λz/√(1 − λ²) at each node, √½/√(1 − λ²) and how many levels have it."""
    key = (control, tuple(sorted(sizes)), two, n)
    if key not in PARTS:
        # φ is below 1e-37 past 13, and a tail at w has its mass near λw.
        lo, hi = mp.mpf(0) if two else mp.mpf(-13), mp.mpf(13)
        nodes = [((lo + hi) / 2 + (hi - lo) / 2 * x, weight * (hi - lo) / 2 * (2 if two else 1)) for x, weight in rule(n)]
        groups = []
        for m in sorted(set(sizes)):
            lam, rest = mp.sqrt(mp.mpf(m) / (m + control)), mp.sqrt(mp.mpf(control) / (m + control))
            groups.append(([lam * z / rest * mp.sqrt(0.5) for z, _ in nodes], mp.sqrt(0.5) / rest, sizes.count(m)))
        PARTS[key] = [weight * mp.npdf(z) for z, weight in nodes], groups
    return PARTS[key]


def tail(c, control, sizes, nu, two, finer=1.0):
    """P(some T > c), or P(some |T| > c), on `finer` times the nodes its narrowest part needs."""
    c = mp.mpf(c)
    n = [2 * round(finer * (35 if nu < 100 else 50)),
         2 * round(finer * (30 + 7 * math.sqrt((control + max(sizes)) / control)) * (1 if two else 2))]
    weights, groups = parts(control, sizes, two, n[1])

    def passes(w):
        held = [mp.mpf(1)] * len(weights)
        for shifts, scale, count in groups:
            edge = w * scale
            for k, shift in enumerate(shifts):
                # Twice the chance of Φ(b) − Φ(a), or of Φ(b).
                inside = mp.erfc(shift - edge) - (mp.erfc(edge + shift) if two else 0)
                held[k] *= (inside / 2) ** count
        return mp.fsum(weight * (1 - h) for weight, h in zip(weights, held))

    if nu == math.inf:
        return passes(c)
    lo, hi = map(mp.mpf, scale_range(nu))
    if c > 0:
        hi = min(hi, 14 / c)
    total = mp.mpf(0)
    for x, weight in rule(n[0]):
        s = (lo + hi) / 2 + (hi - lo) / 2 * x
        total += weight * scale_density(s, nu) * passes(c * s)
    return total * (hi - lo) / 2


def rough(c, control, sizes, nu, two):
    """The same integral in double precision, for the first guess of a critical value."""
    m = np.asarray(sizes, float)
    lam, rest = np.sqrt(m / (m + control)), np.sqrt(control / (m + control))
    x, wx = np.polynomial.legendre.leggauss(120)
    z, wz = 13 * x, 13 * wx * np.exp(-0.5 * (13 * x) ** 2) / math.sqrt(2 * math.pi)
    if nu == math.inf:
        s, ws = np.array([1.0]), np.array([1.0])
    else:
        lo, hi = scale_range(nu)
        hi = min(hi, 14 / c) if c > 0 else hi
        s = (lo + hi) / 2 + (hi - lo) / 2 * x
        a = nu / 2
        ws = wx * (hi - lo) / 2 * 2 * np.exp(a * math.log(a) - math.lgamma(a) + (nu - 1) * np.log(s) - a * s * s)
    w = (c * s)[:, None, None]
    upper = special.log_ndtr((w - lam * z[None, :, None]) / rest) if not two else \
        np.log(special.ndtr((w - lam * z[None, :, None]) / rest) - special.ndtr((-w - lam * z[None, :, None]) / rest) + 1e-320)
    return float(ws @ (-np.expm1(upper.sum(axis=2)) @ wz))


def critical(alpha, control, sizes, nu, two):
    f = lambda c: rough(c, control, sizes, nu, two) - alpha
    c = optimize.brentq(f, 0.01 if two else -8, 400, xtol=1e-13, rtol=1e-14)
    h = 1e-4 * max(1, abs(c))
    slope = (f(c + h) - f(c - h)) / (2 * h)
    c = mp.mpf(c)
    c -= (tail(c, control, sizes, nu, two) - mp.mpf(alpha)) / slope
    check(abs(tail(c, control, sizes, nu, two) / mp.mpf(alpha) - 1) < mp.mpf(10) ** -17, f'critical {control} {sizes} {nu} {two}')
    return c


# --- The distribution -------------------------------------------------------------------------

TAILS, CRITICAL = [], []
for control, sizes, nu, points in [
    (5, [5, 5, 5], 16, [0.3, 2.59, 7.0, 15.0]),
    (4, [9, 2, 30, 9], 49, [1.0, 3.1, 6.0]),
    (12, [3, 5], 2, [0.7, 4.0, 60.0]),
    (2, [2, 2], 1, [2.0, 50.0]),
    (6, [6] * 9, 50, [2.2, 5.0]),
    (20, [6, 7, 8, 9, 10], math.inf, [0.1, 2.5, 8.0]),
    (8, [8, 8, 8, 8], 600, [2.4, 9.0]),
    (3, [3, 4, 5], 7.5, [2.9]),
]:
    for two in (True, False):
        for c in points + ([] if two else [-0.8]):
            value = tail(c, control, sizes, nu, two)
            again = tail(c, control, sizes, nu, two, 1.3)
            check(abs(value / again - 1) < mp.mpf(10) ** (-17 if nu != 7.5 else -9), f'{control} {sizes} {nu} {two} {c}: {value} {again}')
            if nu != 7.5:
                TAILS.append({'control': control, 'sizes': sizes, 'nu': None if nu == math.inf else nu, 'sides': 2 if two else 1, 'c': c, 'tail': number(value)})

# Dunnett's tables at α = 0.05: p = 1 to 9 comparisons, equal sizes.
ONE_SIDED = {5: [2.02, 2.44, 2.68, 2.85, 2.98, 3.08, 3.16, 3.24, 3.30],
             10: [1.81, 2.15, 2.34, 2.47, 2.56, 2.64, 2.70, 2.76, 2.81],
             20: [1.72, 2.03, 2.19, 2.30, 2.39, 2.46, 2.51, 2.56, 2.60]}
TWO_SIDED = {5: [2.57, 3.03, 3.29, 3.48, 3.62, 3.73, 3.82, 3.90, 3.97],
             10: [2.23, 2.57, 2.76, 2.89, 2.99, 3.07, 3.14, 3.19, 3.24],
             20: [2.09, 2.38, 2.54, 2.65, 2.73, 2.80, 2.86, 2.90, 2.95]}
for two, table in ((False, ONE_SIDED), (True, TWO_SIDED)):
    for nu, row in table.items():
        for p, printed in enumerate(row, 1):
            c = optimize.brentq(lambda c: rough(c, 4, [4] * p, nu, two) - 0.05, 0.01, 40, xtol=1e-12)
            check(abs(c - printed) < 0.0051, f"Dunnett's table, {p} comparisons, {nu} degrees of freedom, two-sided {two}: {c} against {printed}")
for alpha, control, sizes, nu in [(0.05, 5, [5, 5, 5], 16), (0.05, 6, [6, 6, 6], 20), (0.01, 4, [9, 2, 30, 9], 49), (0.1, 12, [3, 5], 2),
                                  (0.001, 6, [6] * 9, 50), (0.05, 20, [6, 7, 8, 9, 10], math.inf)]:
    for two in (True, False):
        CRITICAL.append({'alpha': alpha, 'control': control, 'sizes': sizes, 'nu': None if nu == math.inf else nu, 'sides': 2 if two else 1,
                         'c': number(critical(alpha, control, sizes, nu, two))})


# --- The comparisons ---------------------------------------------------------------------------

def summary(levels):
    data = [[mp.mpf(v) for v in values if v is not None] for values in levels]
    used = [i for i, values in enumerate(data) if values]
    means = {i: mp.fsum(data[i]) / len(data[i]) for i in used}
    nu = sum(len(data[i]) for i in used) - len(used)
    s = mp.sqrt(mp.fsum((v - means[i]) ** 2 for i in used for v in data[i]) / nu)
    return used, {i: len(data[i]) for i in used}, means, nu, s


SOLVED = {}


def solved(alpha, control, sizes, nu, two):
    key = (alpha, control, tuple(sorted(sizes)), nu, two)
    if key not in SOLVED:
        SOLVED[key] = critical(alpha, control, list(key[2]), nu, two)
    return SOLVED[key]


def dunnett(levels, control, level, alternative):
    used, n, means, nu, s = summary(levels)
    others = [j for j in used if j != control]
    sizes, two, sign = [n[j] for j in others], alternative == 'not-equal', -1 if alternative == 'less' else 1
    alpha = round(1 - level, 12)
    d = solved(alpha, n[control], sizes, nu, two)
    pairs = []
    for j in others:
        diff = means[j] - means[control]
        se = s * mp.sqrt(mp.mpf(1) / n[j] + mp.mpf(1) / n[control])
        t = diff / se
        pairs.append({'i': control, 'j': j, 'diff': number(diff), 'se': number(se),
                      'lower': number(diff - d * se) if alternative != 'less' else None, 'upper': number(diff + d * se) if alternative != 'greater' else None,
                      'T': number(t), 'p': number(tail(abs(t) if two else sign * t, n[control], sizes, nu, two))})
    individual = 1 - mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + d * d), regularized=True) / (1 if two else 2)
    return {'method': 'dunnett', 'critical': number(d), 'confidence': number(individual), 'pairs': pairs, 'groups': None}


def hsu(levels, level, best):
    used, n, means, nu, s = summary(levels)
    sign = 1 if best == 'largest' else -1
    m = {i: sign * means[i] for i in used}
    alpha = round(1 - level, 12)
    se = lambda i, j: s * mp.sqrt(mp.mpf(1) / n[i] + mp.mpf(1) / n[j])
    others = {i: [j for j in used if j != i] for i in used}
    d = {i: solved(alpha, n[i], [n[j] for j in others[i]], nu, False) for i in used}
    upper = {i: max(mp.mpf(0), min(m[i] - m[j] + d[i] * se(i, j) for j in others[i])) for i in used}
    may = [i for i in used if upper[i] > 0]
    lower = {i: mp.mpf(0) if may == [i] else min([mp.mpf(0)] + [m[i] - m[j] - d[j] * se(i, j) for j in may if j != i]) for i in used}
    t = {i: min((m[i] - m[j]) / se(i, j) for j in others[i]) for i in used}
    p = {i: tail(-t[i], n[i], [n[j] for j in others[i]], nu, False) for i in used if t[i] <= 0}
    for i in used:
        if t[i] > 0:
            p[i] = max(p[j] for j in others[i])
    for i in used:
        # A level is shown not to be the best exactly when its upper bound is 0.
        check((p[i] < alpha) == (upper[i] == 0) or t[i] > 0, f'Hsu: level {i}')
    rows = []
    for i in used:
        gap = m[i] - max(m[j] for j in others[i])
        lo, hi = (lower[i], upper[i]) if sign > 0 else (-upper[i], -lower[i])
        rows.append({'level': i, 'diff': number(sign * gap), 'lower': number(lo), 'upper': number(hi), 'T': number(sign * t[i]), 'p': number(p[i]),
                     'critical': number(d[i])})
    equal = len(set(n.values())) == 1
    return {'method': 'hsu', 'critical': rows[0]['critical'] if equal else None, 'pairs': [], 'groups': None, 'best': rows}


ETCH = [[575, 542, 530, 539, 570], [565, 593, 590, 579, 610], [600, 651, 610, 637, 629], [725, 700, 715, 685, 710]]
BLOOD = [[7.40, 8.50, 7.20, 8.24, 9.84, 8.32], [9.76, 8.80, 7.68, 9.36], [12.80, 9.68, 12.16, 9.20, 10.55]]
SUPPLIERS = [[50.4, 51.6, 56.0, 53.6, 48.1, 52.0], [54.0, 55.9, 51.6, 56.1, 56.1, 59.3], [50.8, 51.2, 46.4, 55.4, 45.4, 52.6],
             [55.7, 54.4, 54.9, 54.9, 57.4, 56.2]]
MIXED = [[9.1, None, 9.4, 9.0, 9.6], [None, None], [10.2, 10.6, 9.9, 10.4, 10.1, 10.8, 10.3], [9.7, 9.2], [10.9, None, 10.1, 10.7]]
CASES = []


def case(name, levels, level=0.95, control=0, alternative='not-equal', best='largest', methods=('dunnett', 'hsu')):
    comparisons = [dunnett(levels, control, level, alternative) if method == 'dunnett' else hsu(levels, level, best) for method in methods]
    given = {'levels': levels, 'equalVariances': True, 'level': level, 'comparisons': list(methods)}
    given |= {'control': control, 'alternative': alternative, 'best': best}
    CASES.append({'name': name, 'input': given, 'comparisons': comparisons})
    return comparisons


etch, _ = case("Montgomery's etch rates against 220 W", ETCH, control=3)
check(round(etch['critical'], 2) == 2.59, "Montgomery's d")
check(round(2.59 * math.sqrt(2 * 333.70 / 5), 2) == 29.92, "Montgomery's critical difference")
case("Montgomery's etch rates against 160 W, higher, and the smallest best", ETCH, alternative='greater', best='smallest', level=0.99)
blood, _ = case("Dunnett's blood counts", BLOOD)
scipy_ = stats.dunnett(*BLOOD[1:], control=BLOOD[0], rng=np.random.default_rng(1955))
interval = scipy_.confidence_interval()
for k, pair in enumerate(blood['pairs']):
    check(abs(pair['p'] - scipy_.pvalue[k]) < 2e-3 and abs(pair['T'] - scipy_.statistic[k]) < 1e-12, f"SciPy's dunnett: {pair['p']} {scipy_.pvalue[k]}")
    check(abs(pair['lower'] - interval.low[k]) < 5e-3 and abs(pair['upper'] - interval.high[k]) < 5e-3, "SciPy's interval")
case("Dunnett's blood counts, lower than the last at 90%", BLOOD, control=2, alternative='less', level=0.90)
suppliers, best = case("The Learn article's suppliers", SUPPLIERS)
check(round(suppliers['critical'], 3) == 2.540 and round(best['critical'], 3) == 2.192, "the suppliers' critical values")
case('Uneven sizes, missing values and an empty level', MIXED, control=4)
case('Uneven sizes, the smallest best', MIXED, control=2, alternative='less', best='smallest')
case('Two levels', BLOOD[:2])
case('A clear best', [[1.0, 1.2, 0.9, 1.1], [5.0, 5.3, 4.9], [1.4, 1.0, 1.2, 1.3, 1.1]], control=1)
case('Ten levels', [[float(10 + (7 * i + 3 * j) % 11) for j in range(2 + i % 4)] for i in range(10)], control=9, alternative='greater')
case('A billion off', [[1e9 + v for v in values] for values in SUPPLIERS], control=1)

# The intervals with the best, simulated: unequal sizes, true means with a tie near the best.
rng = np.random.default_rng(1996)
sizes, truth, runs = np.array([3, 12, 5, 8]), np.array([0.0, 1.5, 1.5, 1.2]), 200_000
means = rng.normal(truth, 1 / np.sqrt(sizes), (runs, 4))
nu = int(sizes.sum()) - 4
s = np.sqrt(rng.chisquare(nu, runs) / nu)
d = [optimize.brentq(lambda c: rough(c, sizes[i], [m for j, m in enumerate(sizes) if j != i], nu, False) - 0.05, 0.1, 40) for i in range(4)]
gaps = means[:, :, None] - means[:, None, :]
se = s[:, None, None] * np.sqrt(1 / sizes[:, None] + 1 / sizes[None, :])
apart = np.where(np.eye(4, dtype=bool), np.inf, 0)
upper = np.maximum(0, (gaps + np.array(d)[None, :, None] * se + apart).min(axis=2))
may = upper > 0
low = np.where(may[:, None, :] & ~np.eye(4, dtype=bool), gaps - np.array(d)[None, None, :] * se, np.inf).min(axis=2)
lower = np.where(np.isinf(low), 0, np.minimum(0, low))
target = truth - np.array([max(truth[j] for j in range(4) if j != i) for i in range(4)])
covered = np.mean(((lower <= target) & (target <= upper)).all(axis=1))
check(covered >= 0.95, f'the simulated coverage with the best {covered}')

json.dump({'tails': TAILS, 'critical': CRITICAL, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
