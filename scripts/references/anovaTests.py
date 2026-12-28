"""
Reference values for StatLab's Stat › ANOVA › One-way ANOVA
(crates/statlab-engine/src/anova.rs) and the studentized range distribution
behind its multiple comparisons (crates/statlab-core/src/range.rs).

Each case is worked out from the methods common quality software's help documents, with
mpmath at 30 significant digits:

- The analysis of variance: each level's N, mean and standard deviation; the
  sums of squares between levels Σnᵢ(ȳᵢ − ȳ)², within them Σ(nᵢ − 1)sᵢ² and in
  all Σ(y − ȳ)², on k − 1, N − k and N − 1 degrees of freedom; F the ratio of
  the first two mean squares and its p-value; S = √MS_error, R² = SS_between/
  SS_total, R²(adj) = 1 − MS_error/(SS_total/(N − 1)), and R²(pred) = 1 −
  PRESS/SS_total, where PRESS = Σ(nᵢ/(nᵢ − 1))²·(nᵢ − 1)sᵢ², since a value's
  leverage in its own level is 1/nᵢ (none when a level has one value).
- Each level's confidence interval: ȳᵢ ± t·S/√nᵢ on N − k degrees of freedom,
  assuming equal variances; ȳᵢ ± t·sᵢ/√nᵢ on nᵢ − 1 otherwise.
- Welch's test, when the variances are not assumed equal: wᵢ = nᵢ/sᵢ²,
  F = Σwᵢ(ȳᵢ − ȳw)²/(k − 1) / (1 + 2(k − 2)Λ/(k² − 1)), Λ = Σ(1 − wᵢ/W)²/(nᵢ − 1),
  on k − 1 and (k² − 1)/(3Λ) degrees of freedom.
- Tukey's method: each difference ȳⱼ − ȳᵢ with SE = S·√(1/nᵢ + 1/nⱼ),
  T = difference/SE, the adjusted p-value P(Q > |T|·√2) for the studentized
  range Q of k means on N − k degrees of freedom, and the simultaneous
  interval difference ± q·SE/√2, q its upper α point; the individual
  confidence level P(|T| ≤ q/√2) on N − k degrees of freedom.
- Fisher's method: the same differences with t-tests and intervals on N − k
  degrees of freedom, and the simultaneous confidence level P(Q ≤ √2·t).
- Games-Howell's method, when the variances are not assumed equal:
  SE = √(sᵢ²/nᵢ + sⱼ²/nⱼ), Welch's degrees of freedom for each pair, and
  Tukey's p-value and interval on them.
- The grouping: the levels from the largest mean to the smallest, and
  letters by Piepho's (2004) insert-and-absorb algorithm, so that two levels
  share a letter exactly when their difference is not significant at α.

The studentized range distribution is
P(Q ≤ q) = ∫ f_ν(s) W_k(qs) ds, W_k(w) = k ∫ φ(z)[Φ(z + w) − Φ(z)]^(k−1) dz,
with f_ν the density of √(χ²_ν/ν); its upper tail is integrated on its own
from k ∫ φ(z)Φ̄(z)^(k−1)[1 − (1 − Φ̄(z + w)/Φ̄(z))^(k−1)] dz, so tiny p-values
keep their digits. Here mpmath works both out at 20 digits by Gauss-Legendre
quadrature over pieces around each integrand's peak (tanh-sinh from s = 0 to
the first piece when ν is fractional, where s^(ν−1) is not smooth), and the ANOVA
cases' adjusted p-values at 17. Their critical values and Fisher's simultaneous
confidence come from SciPy's studentized_range (separate C code by its own
method), which agrees with mpmath to about 1e-13 there; its upper tail, 1
minus its distribution function, does not keep a p-value's digits (1.3e-12
off mpmath's at 1e-4 with 16 degrees of freedom), so it is only checked
against mpmath's within 5e-12 here. With 2 levels the range is |T|·√2 exactly,
and mpmath's t distribution gives it.

The published examples are checked against the values their sources print:

- NIST StRD's one-way ANOVA datasets SiRstv (lower difficulty), AtmWtAg
  (average) and SmLs01 to SmLs09 (lower, average and higher difficulty), with
  their certified sums of squares, mean squares, F statistic, R² and residual
  standard deviation (src/analyses/references/nist/anova/). SmLs01 to SmLs09
  follow one rule (each of 9 treatments has a centre value, then pairs 0.1
  below and above it), which the files of SmLs01, SmLs04 and SmLs07 confirm;
  the certified values hold for their decimal data, which this script checks
  in mpmath, and the expected values are worked out from the data as doubles,
  as the engine and every program reading them receives them: at 1e12, the
  doubles nearest 1000000000000.4 and its neighbours are 6e-5 apart from
  them, which leaves about 4 digits of SmLs07 to SmLs09's sums of squares.
- Montgomery, Design and Analysis of Experiments, 8th ed., Example 3.1 (etch
  rate of a plasma etcher at four RF powers): F₀ = 66.80, MS_E = 333.70, and
  in Example 3.7 Tukey's q₀.₀₅(4, 16) = 4.05 and T₀.₀₅ = 33.09, every pair
  different; Fisher's LSD = 24.49.

The output is src/analyses/references/anova-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/anovaTests.py > src/analyses/references/anova-tests.json
"""
import json, math, sys
import mpmath as mp
from scipy import stats

mp.mp.dps = 30
NIST = 'src/analyses/references/nist/anova'
CASES = []
RANGE = []


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def number(x):
    """A finite mpf as the nearest double; None for no value."""
    if x is None:
        return None
    x = mp.mpf(x)
    return float(x) if mp.isfinite(x) else None


def close(a, b, tolerance):
    return abs(a - b) <= tolerance * max(abs(a), abs(b), mp.mpf('1e-300'))


# ---- The studentized range, by mpmath ------------------------------------------------------------

def range_upper_inner(w, k):
    """P(R > w) for the range R of k standard normal values."""
    def f(z):
        up = mp.ncdf(-z)
        r = mp.ncdf(-z - w) / up
        return mp.npdf(z) * up ** (k - 1) * (1 - (1 - r) ** (k - 1))
    c = -w / 2
    return k * mp.quad(f, [-mp.inf, c - 8, c, c + 8, mp.inf], method='gauss-legendre')


def range_lower_inner(w, k):
    """P(R ≤ w) for the range R of k standard normal values."""
    f = lambda z: mp.npdf(z) * (mp.ncdf(z + w) - mp.ncdf(z)) ** (k - 1)
    c = -w / 2
    return k * mp.quad(f, [-mp.inf, c - 8, c, c + 8, mp.inf], method='gauss-legendre')


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


def studentized_range(q, k, nu, upper):
    inner = range_upper_inner if upper else range_lower_inner
    if nu == math.inf:
        return inner(mp.mpf(q), k)
    sd = 1 / mp.sqrt(2 * mp.mpf(nu))
    points = sorted({mp.mpf(0)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0}) + [mp.inf]
    f = lambda s: scale_density(s, nu) * inner(q * s, k)
    # s^(ν−1) at 0 is not smooth for fractional ν (Welch's degrees of freedom), which Gauss-Legendre
    # misses by 1e-12 at ν = 2.5, so tanh-sinh takes that first piece; for whole ν it is a polynomial,
    # where Gauss-Legendre is exact and tanh-sinh at 17 digits stops early (2e-11 off at ν = 16).
    first = 'gauss-legendre' if float(nu).is_integer() else 'tanh-sinh'
    return mp.quad(f, points[:2], method=first) + mp.quad(f, points[1:], method='gauss-legendre')


mp.mp.dps = 20
for q, k, nu, upper in [
    (3.5, 3, 10, False), (3.5, 3, 10, True),
    (4.0, 5, 20, True), (8.0, 10, 30, True), (20.0, 4, 12, True), (3.0, 4, math.inf, True),
    (6.0, 3, 1, True), (3.31, 3, 7.3, True), (1.0, 20, 100, False), (12.0, 3, 60, True),
    # SmLs01's Tukey p-value of levels 2 and 3, where SciPy parts from mpmath by 3.5e-14.
    (6.48074069840786 * math.sqrt(2), 9, 180, True),
    # Fewer than one degree of freedom, where the scale's density is unbounded at 0 and most of
    # the distribution function's mass is at ranges near 0 (SciPy's is 2e-10 off at q = 0.01).
    # The upper tail is left out there: this quadrature misses it by 4e-8 at ν = 0.3.
    (3.0, 3, 0.5, False), (0.01, 3, 0.5, False), (3.0, 3, 0.3, False),
]:
    value = studentized_range(mp.mpf(q), k, nu, upper)
    RANGE.append({'q': q, 'k': k, 'nu': None if nu == math.inf else nu, 'upper': upper, 'p': number(value)})
mp.mp.dps = 30
# SciPy agrees within a few 1e-12, as 1 minus its distribution function.
for row in RANGE:
    nu = math.inf if row['nu'] is None else row['nu']
    scipy = (stats.studentized_range.sf if row['upper'] else stats.studentized_range.cdf)(row['q'], row['k'], nu)
    check(abs(scipy - row['p']) <= max(1e-12 * row['p'], 5e-12), f"studentized range {row} against SciPy's {scipy}")


# ---- One-way ANOVA, by mpmath --------------------------------------------------------------------

def t_sf(t, df):
    t = mp.mpf(t)
    tail = mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return tail if t >= 0 else 1 - tail


def t_quantile(p, df):
    """The t with P(T ≤ t) = p, p above ½."""
    guess = mp.mpf(stats.t.ppf(float(p), float(df)))
    return mp.findroot(lambda t: (1 - t_sf(t, df)) - p, guess)


def f_sf(f, d1, d2):
    return mp.betainc(mp.mpf(d2) / 2, mp.mpf(d1) / 2, 0, d2 / (d2 + d1 * f), regularized=True)


RANGE_SF = {}


def range_sf(q, k, nu):
    """P(Q > q): exact by the t distribution for 2 means, else mpmath's at 17 digits (SciPy's is
    1 minus its distribution function, 1.3e-12 off at 1e-4 with 16 degrees of freedom)."""
    if k == 2:
        return 2 * t_sf(q / mp.sqrt(2), nu)
    key = (float(q), k, float(nu))
    if key not in RANGE_SF:
        with mp.workdps(17):
            RANGE_SF[key] = +studentized_range(mp.mpf(key[0]), k, key[2], True)
    return RANGE_SF[key]


def range_cdf(q, k, nu):
    if k == 2:
        return 1 - 2 * t_sf(q / mp.sqrt(2), nu)
    return mp.mpf(stats.studentized_range.cdf(float(q), k, float(nu)))


def range_quantile(level, k, nu):
    if k == 2:
        return mp.sqrt(2) * t_quantile(1 - (1 - level) / 2, nu)
    return mp.mpf(stats.studentized_range.ppf(float(level), k, float(nu)))


def letters(index):
    """A, B, …, Z, AA, AB, … as a spreadsheet's columns."""
    out = ''
    index += 1
    while index:
        index, r = divmod(index - 1, 26)
        out = chr(65 + r) + out
    return out


def grouping(means, pairs, alpha):
    """Each level's letters: the levels from the largest mean to the smallest (ties in their own
    order), and Piepho's insert-and-absorb algorithm on the significant pairs in that order."""
    k = len(means)
    order = sorted(range(k), key=lambda i: (-means[i], i))
    rank = {level: r for r, level in enumerate(order)}
    significant = sorted(((min(rank[p['i']], rank[p['j']]), max(rank[p['i']], rank[p['j']])) for p in pairs
                          if p['p'] is not None and p['p'] < alpha))
    columns = [list(range(k))]
    for a, b in significant:
        split = []
        for column in columns:
            if a in column and b in column:
                split.append([x for x in column if x != b])
                split.append([x for x in column if x != a])
            else:
                split.append(column)
        kept = []
        for i, column in enumerate(split):
            if any(set(column) < set(other) or (set(column) == set(other) and j < i) for j, other in enumerate(split) if j != i):
                continue
            kept.append(column)
        columns = kept
        if len(columns) > 200:
            return None
    columns.sort()
    # Past 26 columns a level's letters are separated by spaces, so A and AA are not read as AAA.
    separator = ' ' if len(columns) > 26 else ''
    return [separator.join(letters(c) for c, column in enumerate(columns) if rank[level] in column) for level in range(k)]


def one_way(levels, equal, level, comparisons):
    alpha = 1 - mp.mpf(level)
    data = [[mp.mpf(v) for v in values if v is not None] for values in levels]
    present = [i for i, d in enumerate(data) if d]
    out_levels = []
    stats_of = []
    for d in data:
        n = len(d)
        mean = mp.fsum(d) / n if n else None
        sd = mp.sqrt(mp.fsum((v - mean) ** 2 for v in d) / (n - 1)) if n >= 2 else None
        stats_of.append((n, mean, sd))
    used = [stats_of[i] for i in present]
    k = len(used)
    N = sum(n for n, _, _ in used)
    everything = [v for i in present for v in data[i]]
    grand = mp.fsum(everything) / N
    ss_total = mp.fsum((v - grand) ** 2 for v in everything)
    ss_within = mp.fsum((v - m) ** 2 for i in present for v in data[i] for m in [stats_of[i][1]])
    ss_between = mp.fsum(n * (m - grand) ** 2 for n, m, _ in used)
    df_between, df_within = k - 1, N - k
    ms_between = ss_between / df_between
    ms_within = ss_within / df_within if df_within > 0 else None
    if ms_within is None:
        F = p = None
    elif ms_within == 0:
        F = mp.inf if ms_between > 0 else None
        p = mp.mpf(0) if ms_between > 0 else None
    else:
        F = ms_between / ms_within
        p = f_sf(F, df_between, df_within)
    S = mp.sqrt(ms_within) if ms_within is not None else None
    r2 = ss_between / ss_total if ss_total > 0 else None
    r2_adj = 1 - ms_within / (ss_total / (N - 1)) if ss_total > 0 and ms_within is not None else None
    if ss_total > 0 and all(n >= 2 for n, _, _ in used):
        press = mp.fsum((mp.mpf(n) / (n - 1)) ** 2 * (n - 1) * sd ** 2 for n, _, sd in used)
        r2_pred = 1 - press / ss_total
    else:
        r2_pred = None
    for i, (n, mean, sd) in enumerate(stats_of):
        lower = upper = None
        if n and equal and df_within > 0:
            t = t_quantile(1 - alpha / 2, df_within)
            lower, upper = mean - t * S / mp.sqrt(n), mean + t * S / mp.sqrt(n)
        elif n >= 2 and not equal:
            t = t_quantile(1 - alpha / 2, n - 1)
            lower, upper = mean - t * sd / mp.sqrt(n), mean + t * sd / mp.sqrt(n)
        out_levels.append({'N': n, 'mean': number(mean), 'stdev': number(sd), 'lower': number(lower), 'upper': number(upper)})
    welch = None
    if not equal:
        welch = {'DF': [df_between, None], 'F': None, 'p': None}
        if all(n >= 2 and sd > 0 for n, _, sd in used):
            w = [n / sd ** 2 for n, _, sd in used]
            W = mp.fsum(w)
            mean_w = mp.fsum(wi * m for wi, (_, m, _) in zip(w, used)) / W
            A = mp.fsum(wi * (m - mean_w) ** 2 for wi, (_, m, _) in zip(w, used)) / (k - 1)
            lam = mp.fsum((1 - wi / W) ** 2 / (n - 1) for wi, (n, _, _) in zip(w, used))
            Fw = A / (1 + 2 * (k - 2) * lam / (k * k - 1))
            df2 = (k * k - 1) / (3 * lam)
            welch = {'DF': [df_between, number(df2)], 'F': number(Fw), 'p': number(f_sf(Fw, k - 1, df2))}
    result = {
        'levels': out_levels,
        'anova': {'DF': [df_between, df_within, N - 1], 'SS': [number(ss_between), number(ss_within), number(ss_total)],
                  'MS': [number(ms_between), number(ms_within)], 'F': number(F), 'p': number(p)},
        'S': number(S), 'R2': number(r2), 'R2adj': number(r2_adj), 'R2pred': number(r2_pred),
        'welch': welch, 'comparisons': [],
    }
    for method in comparisons:
        pairs = []
        critical = confidence = None
        if method == 'tukey' and S is not None and S > 0:
            critical = range_quantile(level, k, df_within)
            confidence = 1 - 2 * t_sf(critical / mp.sqrt(2), df_within)
        if method == 'fisher' and S is not None and S > 0:
            critical = t_quantile(1 - alpha / 2, df_within)
            confidence = range_cdf(critical * mp.sqrt(2), k, df_within)
        for a in range(len(present)):
            for b in range(a + 1, len(present)):
                i, j = present[a], present[b]
                (ni, mi, si), (nj, mj, sj) = stats_of[i], stats_of[j]
                diff = mj - mi
                row = {'i': i, 'j': j, 'diff': number(diff), 'se': None, 'lower': None, 'upper': None, 'T': None, 'p': None}
                if method in ('tukey', 'fisher') and S is not None and S > 0:
                    se = S * mp.sqrt(mp.mpf(1) / ni + mp.mpf(1) / nj)
                    T = diff / se
                    half = critical * se / (mp.sqrt(2) if method == 'tukey' else 1)
                    pv = range_sf(abs(T) * mp.sqrt(2), k, df_within) if method == 'tukey' else 2 * t_sf(abs(T), df_within)
                    row.update({'se': number(se), 'lower': number(diff - half), 'upper': number(diff + half), 'T': number(T), 'p': number(pv)})
                if method == 'games-howell' and ni >= 2 and nj >= 2 and (si > 0 or sj > 0):
                    vi, vj = si ** 2 / ni, sj ** 2 / nj
                    se = mp.sqrt(vi + vj)
                    df = (vi + vj) ** 2 / (vi ** 2 / (ni - 1) + vj ** 2 / (nj - 1))
                    T = diff / se
                    q = range_quantile(level, k, df)
                    row.update({'se': number(se), 'lower': number(diff - q * se / mp.sqrt(2)), 'upper': number(diff + q * se / mp.sqrt(2)),
                                'T': number(T), 'p': number(range_sf(abs(T) * mp.sqrt(2), k, df)), 'DF': number(df)})
                pairs.append(row)
        means = [stats_of[i][1] for i in present]
        local = [dict(p, i=present.index(p['i']), j=present.index(p['j'])) for p in pairs]
        groups = grouping(means, local, alpha) if all(p['p'] is not None for p in pairs) else None
        full = None
        if groups is not None:
            full = [None] * len(levels)
            for a, i in enumerate(present):
                full[i] = groups[a]
        result['comparisons'].append({'method': method, 'critical': number(critical), 'confidence': number(confidence),
                                      'pairs': pairs, 'groups': full})
    return result


def case(name, levels, equal=True, level=0.95, comparisons=('tukey', 'fisher')):
    values = [DATASETS[x] if isinstance(x, str) else x for x in levels]
    expected = one_way(values, equal, level, list(comparisons))
    CASES.append({'name': name, 'input': {'levels': levels, 'equalVariances': equal, 'level': level, 'comparisons': list(comparisons)},
                  'expected': expected})
    return expected


# ---- The datasets --------------------------------------------------------------------------------

def nist_file(name):
    lines = open(f'{NIST}/{name}.dat').read().splitlines()
    start = [i for i, l in enumerate(lines) if l.startswith('Data:')][-1]
    groups = {}
    for line in lines[start + 1:]:
        parts = line.split()
        if len(parts) == 2:
            groups.setdefault(parts[0], []).append(parts[1])
    return list(groups.values())


def smls(lead, replicates):
    """The SmLs datasets' rule: treatment 1 centred on .4, the even ones on .3, the other odd ones
    on .5, each its centre and then `replicates` pairs 0.1 below and above it."""
    out = []
    for t in range(1, 10):
        centre = 4 if t == 1 else 3 if t % 2 == 0 else 5
        out.append([f'{lead}.{centre}'] + [f'{lead}.{d}' for _ in range(replicates) for d in (centre - 1, centre + 1)])
    return out


SMLS = {1: ('1', 10), 2: ('1', 100), 3: ('1', 1000), 4: ('1000000', 10), 5: ('1000000', 100), 6: ('1000000', 1000),
        7: ('1000000000000', 10), 8: ('1000000000000', 100), 9: ('1000000000000', 1000)}
for number_, name in [(1, 'SmLs01'), (4, 'SmLs04'), (7, 'SmLs07')]:
    check(nist_file(name) == smls(*SMLS[number_]), f'{name} follows the rule')
# Certified: between and within sums of squares, F, R² and the residual standard deviation.
CERTIFIED_SMLS = {
    10: ('1.68000000000000E+00', '1.80000000000000E+00', '2.10000000000000E+01', '4.82758620689655E-01'),
    100: ('1.60800000000000E+01', '1.80000000000000E+01', '2.01000000000000E+02', '4.71830985915493E-01'),
    1000: ('1.60080000000000E+02', '1.80000000000000E+02', '2.00100000000000E+03', '4.70712773465067E-01'),
}
for number_, (lead, replicates) in SMLS.items():
    exact = one_way([[mp.mpf(v) for v in level] for level in smls(lead, replicates)], True, 0.95, [])
    between, within, F, r2 = (mp.mpf(x) for x in CERTIFIED_SMLS[replicates])
    a = exact['anova']
    check(close(mp.mpf(a['SS'][0]), between, 1e-14) and close(mp.mpf(a['SS'][1]), within, 1e-14), f'SmLs0{number_} sums of squares')
    check(close(mp.mpf(a['F']), F, 1e-14) and close(mp.mpf(exact['R2']), r2, 1e-14), f'SmLs0{number_} F and R²')
    check(close(mp.mpf(exact['S']), mp.mpf('0.1'), 1e-14), f'SmLs0{number_} residual standard deviation')

SIRSTV = [[float(v) for v in level] for level in nist_file('SiRstv')]
ATMWTAG = [[float(v) for v in level] for level in nist_file('AtmWtAg')]
ETCH = [[575, 542, 530, 539, 570], [565, 593, 590, 579, 610], [600, 651, 610, 637, 629], [725, 700, 715, 685, 710]]
UNEVEN = [[10.1, 9.8, 10.4, 10.0], [11.2, 11.9, 10.7], [9.1, 9.4, 9.0, 9.6, 9.2], [10.3, 10.9, 10.6, 9.9, 10.2, 10.5]]
STAIRS = [[10.0, 10.4, 9.6, 10.2, 9.8], [10.4, 10.8, 10.0, 10.6, 10.2], [10.8, 11.2, 10.4, 11.0, 10.6], [11.2, 11.6, 10.8, 11.4, 11.0]]
SPREAD = [[20.1, 19.9, 20.0, 20.2, 19.8], [21.5, 18.2, 23.9, 17.6, 22.8, 20.4], [19.0, 25.0, 14.0, 28.0]]
DATASETS = {'etch160': ETCH[0], 'etch180': ETCH[1], 'etch200': ETCH[2], 'etch220': ETCH[3]}
for i, values in enumerate(SIRSTV):
    DATASETS[f'sirstv{i + 1}'] = values
for i, values in enumerate(ATMWTAG):
    DATASETS[f'atmwtag{i + 1}'] = values
for name, sets in [('uneven', UNEVEN), ('stairs', STAIRS), ('spread', SPREAD)]:
    for i, values in enumerate(sets):
        DATASETS[f'{name}{i + 1}'] = values

# NIST's certified values for SiRstv and AtmWtAg: between and within sums of squares, F, R² and the
# residual standard deviation.
CERTIFIED = {
    'SiRstv': ('5.11462616000000E-02', '2.16636560000000E-01', '1.18046237440255E+00', '1.90999039051129E-01', '1.04076068334656E-01'),
    'AtmWtAg': ('3.63834187500000E-09', '1.04951729166667E-08', '1.59467335677930E+01', '2.57426544538321E-01', '1.51048314446410E-05'),
}


# ---- The cases -----------------------------------------------------------------------------------

for name, count in [('SiRstv', 5), ('AtmWtAg', 2)]:
    prefix = name.lower()
    case(f'NIST StRD {name}', [f'{prefix}{i + 1}' for i in range(count)])
    # The certified values hold for the decimal data; the case's expected values are worked out
    # from the doubles nearest them, as the engine receives them.
    exact = one_way([[mp.mpf(v) for v in level] for level in nist_file(name)], True, 0.95, [])
    between, within, F, r2, S = (mp.mpf(x) for x in CERTIFIED[name])
    a = exact['anova']
    check(close(mp.mpf(a['SS'][0]), between, 1e-13) and close(mp.mpf(a['SS'][1]), within, 1e-13), f'{name} sums of squares')
    check(close(mp.mpf(a['F']), F, 1e-13) and close(mp.mpf(exact['R2']), r2, 1e-13) and close(mp.mpf(exact['S']), S, 1e-13), f'{name} F, R², S')

for number_, (lead, replicates) in SMLS.items():
    levels = [{'lead': lead, 'replicates': replicates, 'treatment': t} for t in range(9)]
    values = [[float(v) for v in level] for level in smls(lead, replicates)]
    comparisons = ['tukey'] if number_ in (1, 4, 7) else []
    expected = one_way(values, True, 0.95, comparisons)
    CASES.append({'name': f'NIST StRD SmLs0{number_}', 'input': {'levels': levels, 'equalVariances': True, 'level': 0.95, 'comparisons': comparisons},
                  'expected': expected})

etch = case("Montgomery's etch rates", ['etch160', 'etch180', 'etch200', 'etch220'])
check(round(etch['anova']['F'], 2) == 66.80 and round(etch['anova']['MS'][1], 2) == 333.70, 'etch F and MS_E')
tukey, fisher = etch['comparisons']
# Montgomery multiplies the table's rounded q = 4.05 by √(MS_E/n); from the exact q, T is 33.05.
check(round(tukey['critical'], 2) == 4.05 and round(4.05 * math.sqrt(333.70 / 5), 2) == 33.09, "etch Tukey's q")
check(abs(tukey['pairs'][0]['upper'] - tukey['pairs'][0]['diff'] - tukey['critical'] * math.sqrt(etch['anova']['MS'][1] / 5)) < 1e-9,
      "etch Tukey's T is q·√(MS_E/n)")
check(all(p['p'] < 0.05 for p in tukey['pairs']) and tukey['groups'] == ['D', 'C', 'B', 'A'], 'etch every pair different')
check(round(fisher['critical'] * math.sqrt(2 * 333.70 / 5), 2) == 24.49, "etch Fisher's LSD")
case("Montgomery's etch rates, variances not assumed equal", ['etch160', 'etch180', 'etch200', 'etch220'], equal=False,
     comparisons=['games-howell'])
case("Montgomery's etch rates at 99%", ['etch160', 'etch180', 'etch200', 'etch220'], level=0.99)
stairs = case('Means a step apart: overlapping groups', ['stairs1', 'stairs2', 'stairs3', 'stairs4'], level=0.95)
check(stairs['comparisons'][0]['groups'] == ['C', 'BC', 'AB', 'A'], f"stairs' Tukey groups {stairs['comparisons'][0]['groups']}")
case('Uneven sizes', ['uneven1', 'uneven2', 'uneven3', 'uneven4'])
case('Uneven sizes, variances not assumed equal', ['uneven1', 'uneven2', 'uneven3', 'uneven4'], equal=False, comparisons=['games-howell'])
case('Spreads far apart, Welch', ['spread1', 'spread2', 'spread3'], equal=False, comparisons=['games-howell'], level=0.90)
case('A level of one value', ['uneven1', [10.3], 'uneven3'])
case('A level of one value, variances not assumed equal', ['uneven1', [10.3], 'uneven3'], equal=False, comparisons=['games-howell'])
case('An empty level and missing values', ['uneven1', [None, None], [9.1, None, 9.4, 9.0]])
case('No spread within levels', [[5.0, 5.0, 5.0], [6.0, 6.0], [5.0, 5.0]])
case('Nothing varies', [[5.0, 5.0], [5.0, 5.0, 5.0]], comparisons=['tukey'])
case('One value per level', [[1.0], [2.0], [4.0]], comparisons=[])

json.dump({'range': RANGE, 'datasets': DATASETS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
