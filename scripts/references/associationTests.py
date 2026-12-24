"""
Reference values for StatLab's Stat › Basic Statistics › Correlation,
Covariance, Outlier Test and Goodness-of-Fit Test for Poisson
(crates/statlab-engine/src/association.rs).

Each case is worked out from the methods common quality software's help
documents, from their published sources, with mpmath at 30 significant digits:

- Correlation: Pearson's r, or Spearman's (Pearson's on the ranks, ties given
  their average rank), over the rows where both columns have a value; the
  confidence interval from Fisher's z, tanh(atanh(r) ± z·se), with
  se = 1/√(n − 3) for Pearson's and Bonett and Wright's (2000)
  √((1 + r²/2)/(n − 3)) for Spearman's; and the p-value of r = 0 against
  r ≠ 0, 2·P(T > |t|) with t = r·√((n − 2)/(1 − r²)) and n − 2 degrees of
  freedom, here as the regularized incomplete beta I(1 − r²; (n − 2)/2, 1/2),
  which is the same.
- Covariance: Σ(x − x̄)(y − ȳ)/(n − 1) over the rows where both columns have
  a value; a column's variance over its own values.
- Outlier test, Grubbs': G = (ȳ − y₍₁₎)/s, (y₍ₙ₎ − ȳ)/s, or the larger of the
  two; t² = n(n − 2)G²/((n − 1)² − nG²) and the p-value n·P(T > t), or 2n·P(T > t)
  for either end, at most 1, with n − 2 degrees of freedom.
- Outlier test, Dixon's: with the values sorted, r_ij = (x(n) − x(n−i))/(x(n) − x(j+1))
  for the largest value and (x(i+1) − x(1))/(x(n−j) − x(1)) for the smallest, and
  P(R > r) for normal data, or for either end the larger ratio and twice its
  p-value, at most 1 (King 1953). P(R > r) is worked out here from the joint
  density of u = x(j+1) and the largest value z, given which the n − j − 2
  values between are spread over (Φ(u), Φ(z)) and the ratio passes r when at
  most i − 1 of them lie above t = (1 − r)z + ru: a different integral from the
  engine's, which conditions on x(n−i) instead, taken in double precision by
  Gauss-Legendre rules on panels half a unit wide (a double integral by
  mpmath takes minutes a value). It is checked against Dixon's
  closed form for three values, P(r10 > r) = (3/π)·atan(√3(1 − r)/(1 + r)), and
  against a seeded simulation of every ratio, within four standard errors of
  4·10⁶ samples. Rorabacher's (1991) table of critical values is not used: a
  simulation of 2·10⁷ samples puts its r10 for four and six values (0.829 and
  0.625 at α = 0.05 two-sided) at tails of 0.0252 and 0.0257, where these give
  0.8298 and 0.6275 at 0.0250.
- Goodness-of-fit test for Poisson: the mean from the data (or a historical
  one), the usual categories of the test (a first category "≤ x" with
  an expected count of at least 2, a last one "≥ x" with more than 2, and the
  integers between, grouped where one alone expects fewer than 2), each
  category's probability from the Poisson distribution, the last one's as
  its own upper tail rather than 1 minus the others, and the chi-square test
  with k − 2 degrees of freedom (k − 1 with a historical mean).

The published examples are checked against the values their sources print:

- NIST StRD's Norris data (certified R² = 0.999993745883712, so
  r = √R²).
- NIST/SEMATECH e-Handbook of Statistical Methods, section 1.3.5.17, Grubbs'
  test on the heat flow meter calibrations ZARR13.DAT: N = 195, mean
  9.261460, standard deviation 0.022789, and G below the critical value
  3.597898 (it prints G = 2.918673, where the exact value is 2.9186376).
- Bortkiewicz (1898), Das Gesetz der kleinen Zahlen: deaths by horse kick in
  200 corps-years of the Prussian army (109 with none, 65 with one, 22 with
  two, 3 with three, 1 with four), the classic Poisson fit, mean 0.61.
- StatLab's own scratches per painted panel (40 panels with 0 to 5
  scratches, 4, 9, 12, 8, 5 and 2 times), whose categories' expected counts
  are held to SciPy's Poisson distribution and whose χ² and p-value to
  SciPy's `chisquare`.

Each case is checked against SciPy where SciPy has the method (pearsonr with
its Fisher interval, spearmanr, chisquare).

The output is src/analyses/references/association-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/associationTests.py > src/analyses/references/association-tests.json
"""
import json, math, sys
from pathlib import Path
import mpmath as mp
import numpy as np
from scipy import special, stats

mp.mp.dps = 30
ROOT = Path(__file__).resolve().parents[2]
NIST = ROOT / 'src/analyses/references/nist'


def handbook(name, column):
    """A column of an e-Handbook data file, after its 25 lines of description."""
    lines = (NIST / name).read_text().splitlines()[25:]
    return [float(line.split()[column]) for line in lines if len(line.split()) > column]


ZARR13 = handbook('ZARR13.DAT', 0)
lines = (NIST / 'regression/Norris.dat').read_text().splitlines()
start = next(i for i, line in enumerate(lines) if line.startswith('Data:       y'))
NORRIS = [line.split() for line in lines[start + 1:] if len(line.split()) == 2]
NORRIS_Y, NORRIS_X = [float(y) for y, _ in NORRIS], [float(x) for _, x in NORRIS]
# Bortkiewicz's horse kicks: deaths in a corps-year and how many corps-years had them.
KICKS, KICK_YEARS = [0, 1, 2, 3, 4], [109, 65, 22, 3, 1]
# Small worksheets for the edges: ties, a missing value, a constant column.
TIES_A = [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0, 5.0, 3.0, 5.0]
TIES_B = [2.0, 7.0, 1.0, 8.0, 2.0, 8.0, 1.0, 8.0, 2.0, 8.0, None]
TIES_C = [1.5, 2.5, 2.5, 4.0, 3.0, 6.5, 2.0, 5.0, 4.5, 3.5, 4.0]
CONSTANT = [2.0] * 11
SMALL = [4.2, 3.9, 4.0, 4.4, 9.8, 4.1, 3.8]

CASES = []


def number(x):
    """A finite mpf as the nearest double; None for no value."""
    if x is None:
        return None
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def present(xs):
    return [x for x in xs if x is not None and not math.isnan(x)]


def pairs(x, y):
    both = [(a, b) for a, b in zip(x, y) if a is not None and b is not None and not math.isnan(a) and not math.isnan(b)]
    return [mp.mpf(a) for a, _ in both], [mp.mpf(b) for _, b in both]


def ranks(xs):
    """Ranks from 1, ties given their average rank."""
    order = sorted(range(len(xs)), key=lambda i: xs[i])
    out = [mp.mpf(0)] * len(xs)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and xs[order[j + 1]] == xs[order[i]]:
            j += 1
        for k in range(i, j + 1):
            out[order[k]] = mp.mpf(i + j + 2) / 2
        i = j + 1
    return out


def pearson(x, y):
    n = len(x)
    mx, my = mp.fsum(x) / n, mp.fsum(y) / n
    sxx = mp.fsum((a - mx) ** 2 for a in x)
    syy = mp.fsum((b - my) ** 2 for b in y)
    sxy = mp.fsum((a - mx) * (b - my) for a, b in zip(x, y))
    if sxx == 0 or syy == 0:
        return None
    return sxy / mp.sqrt(sxx * syy)


def correlation(columns, method, level):
    """Each pair's N, r, interval and p-value, for the columns in order."""
    out = []
    for i in range(len(columns)):
        for j in range(i + 1, len(columns)):
            x, y = pairs(columns[i], columns[j])
            n = len(x)
            if method == 'spearman':
                x, y = ranks(x), ranks(y)
            r = pearson(x, y) if n >= 2 else None
            lower = upper = p = None
            if r is not None:
                if abs(r) == 1:
                    p = 0 if n >= 3 else None
                    lower = upper = r if n >= 4 else None
                else:
                    if n >= 3:
                        p = mp.betainc(mp.mpf(n - 2) / 2, mp.mpf(1) / 2, 0, (1 - r) * (1 + r), regularized=True)
                    if n >= 4:
                        se = mp.sqrt((1 + r * r / 2 if method == 'spearman' else 1) / (n - 3))
                        zc = -mp.sqrt(2) * mp.erfinv(2 * ((1 - mp.mpf(level)) / 2) - 1)
                        z = mp.atanh(r)
                        lower, upper = mp.tanh(z - zc * se), mp.tanh(z + zc * se)
            out.append({'first': i, 'second': j, 'N': n, 'r': number(r), 'lower': number(lower), 'upper': number(upper), 'p': number(p)})
    return out


def covariance(columns):
    """The lower triangle, row by row: variances on the diagonal."""
    rows = []
    for i in range(len(columns)):
        row = []
        for j in range(i + 1):
            x, y = pairs(columns[i], columns[j])
            n = len(x)
            if n < 2:
                row.append(None)
                continue
            mx, my = mp.fsum(x) / n, mp.fsum(y) / n
            row.append(number(mp.fsum((a - mx) * (b - my) for a, b in zip(x, y)) / (n - 1)))
        rows.append(row)
    return {'matrix': rows, 'N': [len(present(c)) for c in columns]}


def t_sf(t, df):
    """P(T > t) for t >= 0, Student's t with df degrees of freedom."""
    if mp.isinf(t):
        return mp.mpf(0)
    return mp.betainc(mp.mpf(df) / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2


def grubbs(values, alternative):
    """Grubbs' test of the smallest, the largest, or the farther end."""
    data = [mp.mpf(v) for v in present(values)]
    n = len(data)
    rows = [i for i, v in enumerate(values) if v is not None and not math.isnan(v)]
    out = {'N': n, 'mean': None, 'stdev': None, 'min': None, 'max': None, 'G': None, 'p': None, 'side': None, 'row': None, 'value': None}
    if n == 0:
        return out
    mean = mp.fsum(data) / n
    lo, hi = min(data), max(data)
    out.update({'mean': number(mean), 'min': number(lo), 'max': number(hi)})
    if n < 3:
        return out
    s = mp.sqrt(mp.fsum((v - mean) ** 2 for v in data) / (n - 1))
    out['stdev'] = number(s)
    if s == 0:
        return out
    low, high = (mean - lo) / s, (hi - mean) / s
    side = 'smallest' if alternative == 'smallest' or (alternative == 'either' and low > high) else 'largest'
    g = low if side == 'smallest' else high
    room = (n - 1) ** 2 - n * g * g
    t = mp.inf if room <= 0 else mp.sqrt(n * (n - 2) * g * g / room)
    p = min((2 if alternative == 'either' else 1) * n * t_sf(t, n - 2), 1)
    value = lo if side == 'smallest' else hi
    row = next(r for r in rows if mp.mpf(values[r]) == value)
    out.update({'G': number(g), 'p': number(p), 'side': side, 'row': row, 'value': number(value)})
    return out


def poisson_le(k, lam):
    return mp.gammainc(k + 1, lam, mp.inf, regularized=True) if k >= 0 else mp.mpf(0)


def poisson_ge(k, lam):
    return mp.gammainc(k, 0, lam, regularized=True) if k > 0 else mp.mpf(1)


def poisson_pmf(k, lam):
    return mp.exp(k * mp.log(lam) - lam - mp.loggamma(k + 1)) if lam > 0 else mp.mpf(1 if k == 0 else 0)


def categories(distinct, n, le, ge, pmf):
    """The test's categories: (kind, low, high) with kind 'le', 'eq', 'range' or 'ge'."""
    # The first: the smallest value whose "≤" category expects at least 2, or the third largest value.
    stop = distinct[-3] if len(distinct) >= 3 else distinct[0]
    first = next(v for v in distinct if n * le(v) >= 2 or v >= stop)
    # The last: the largest value above first + 1 whose "≥" category expects more than 2.
    last = next((v for v in reversed(distinct) if v > first + 1 and n * ge(v) > 2), first + 1)
    out = [('le', first, first)]
    middle = list(range(first + 1, last))
    group = []
    for v in middle:
        group.append(v)
        if n * mp.fsum(pmf(k) for k in group) >= 2:
            out.append(('eq' if len(group) == 1 else 'range', group[0], group[-1]))
            group = []
    if group:
        if len(out) > 1:
            kind, lo, _ = out.pop()
            out.append(('range', lo, group[-1]))
        else:
            out.append(('eq' if len(group) == 1 else 'range', group[0], group[-1]))
    out.append(('ge', last, last))
    return out


def poisson_fit(values, frequencies, historical):
    counts = {}
    for i, v in enumerate(values):
        f = 1 if frequencies is None else frequencies[i]
        if v is None or f is None or (isinstance(v, float) and math.isnan(v)):
            continue
        counts[int(v)] = counts.get(int(v), 0) + int(f)
    counts = {k: c for k, c in counts.items() if c > 0}
    n = sum(counts.values())
    mean = mp.fsum(mp.mpf(k) * c for k, c in counts.items()) / n
    lam = mp.mpf(historical) if historical is not None else mean
    distinct = sorted(counts)
    cats = categories(distinct, n, lambda k: poisson_le(k, lam), lambda k: poisson_ge(k, lam), lambda k: poisson_pmf(k, lam))
    rows, chi = [], []
    for kind, lo, hi in cats:
        if kind == 'le':
            prob, observed = poisson_le(hi, lam), sum(c for k, c in counts.items() if k <= hi)
        elif kind == 'ge':
            prob, observed = poisson_ge(lo, lam), sum(c for k, c in counts.items() if k >= lo)
        else:
            prob, observed = mp.fsum(poisson_pmf(k, lam) for k in range(lo, hi + 1)), sum(c for k, c in counts.items() if lo <= k <= hi)
        expected = n * prob
        contribution = (observed - expected) ** 2 / expected
        chi.append(contribution)
        rows.append({'kind': kind, 'low': lo, 'high': hi, 'observed': observed, 'probability': number(prob),
                     'expected': number(expected), 'contribution': number(contribution)})
    statistic = mp.fsum(chi)
    df = len(cats) - (1 if historical is not None else 2)
    p = mp.gammainc(mp.mpf(df) / 2, statistic / 2, mp.inf, regularized=True) if df > 0 else None
    return {'N': n, 'mean': number(mean), 'lambda': number(lam), 'categories': rows, 'statistic': number(statistic),
            'df': df, 'p': number(p) if df > 0 else None}


GL_NODES, GL_WEIGHTS = np.polynomial.legendre.leggauss(20)
SHORT_NODES, SHORT_WEIGHTS = np.polynomial.legendre.leggauss(16)


def ln_between(a, d):
    """ln(Φ(a + d) − Φ(a)) for arrays a and d ≥ 0, without the difference's cancellation."""
    a, d = np.broadcast_arrays(np.asarray(a, dtype=float), np.asarray(d, dtype=float))
    b = a + d
    out = np.full(a.shape, -np.inf)
    with np.errstate(divide='ignore', invalid='ignore', over='ignore'):
        short = (d > 0) & (d < 1) & (d * np.maximum(np.abs(a), np.abs(b)) < 1)
        s = 0.5 * d[short][:, None] * (1 + SHORT_NODES)
        inside = np.exp(-a[short][:, None] * s - 0.5 * s * s) @ SHORT_WEIGHTS
        out[short] = -0.5 * a[short] ** 2 - 0.5 * math.log(2 * math.pi) + np.log(0.5 * d[short] * inside)
        upper = (d > 0) & ~short & (a >= 0)
        la, lb = special.log_ndtr(-a[upper]), special.log_ndtr(-b[upper])
        out[upper] = la + np.log(-np.expm1(lb - la))
        lower = (d > 0) & ~short & (b <= 0)
        la, lb = special.log_ndtr(a[lower]), special.log_ndtr(b[lower])
        out[lower] = lb + np.log(-np.expm1(la - lb))
        across = (d > 0) & ~short & (a < 0) & (b > 0)
        out[across] = np.log1p(-(special.ndtr(a[across]) + special.ndtr(-b[across])))
    return out


def panels(low, high, width):
    """Gauss-Legendre nodes and weights on panels of this width over [low, high]."""
    edges = np.linspace(low, high, int(round((high - low) / width)) + 1)
    half, middle = np.diff(edges)[:, None] / 2, (edges[:-1] + edges[1:])[:, None] / 2
    return (middle + half * GL_NODES).ravel(), (half * GL_WEIGHTS).ravel()


U_NODES, U_WEIGHTS = panels(-38, 38, 0.5)
Y_NODES, Y_WEIGHTS = panels(0, 76, 0.5)


def dixon_sf(r, n, i, j):
    """P(R > r) for Dixon's r_ij of n normal values, by u = x(j+1) and the largest value
    z = u + y: the k = n − j − 2 values between lie in (Φ(u), Φ(z)), and the ratio passes r when
    at most i − 1 of them lie above t = u + (1 − r)y."""
    r = float(r)
    if r <= 0:
        return 1.0
    if r >= 1:
        return 0.0
    k = n - j - 2
    coefficient = math.lgamma(n + 1) - math.lgamma(j + 1) - math.lgamma(k + 1)
    terms = []
    for start in range(0, len(U_NODES), 160):
        u = U_NODES[start:start + 160][:, None]
        y = Y_NODES[None, :]
        below = ln_between(u, (1 - r) * y)
        if i == 1:
            inside = k * below
        else:
            above = ln_between(u + (1 - r) * y, r * y)
            inside = (k - 1) * below + np.logaddexp(below, math.log(k) + above)
        outer = coefficient + (j * special.log_ndtr(u) if j else 0) - 0.5 * u * u - 0.5 * math.log(2 * math.pi)
        ln = outer + inside - 0.5 * (u + y) ** 2 - 0.5 * math.log(2 * math.pi)
        terms.append((np.exp(ln) @ Y_WEIGHTS) * U_WEIGHTS[start:start + 160])
    return min(math.fsum(np.concatenate(terms).tolist()), 1.0)


DIXON = {'r10': (1, 0), 'r11': (1, 1), 'r12': (1, 2), 'r20': (2, 0), 'r21': (2, 1), 'r22': (2, 2)}


def dixon(values, alternative, method):
    """Dixon's test of the smallest, the largest, or the end with the larger ratio."""
    i, j = DIXON[method]
    data = sorted(mp.mpf(v) for v in present(values))
    n = len(data)
    out = {'N': n, 'min': None, 'max': None, 'r': None, 'p': None, 'side': None, 'row': None, 'value': None}
    if n == 0:
        return out
    out.update({'min': number(data[0]), 'max': number(data[-1])})
    if n < i + j + 2:
        return out

    def ratio(gap, spread):
        return gap / spread if spread > 0 else None

    low = ratio(data[i] - data[0], data[n - 1 - j] - data[0])
    high = ratio(data[-1] - data[n - 1 - i], data[-1] - data[j])
    if alternative == 'smallest' or (alternative == 'either' and low is not None and (high is None or low > high)):
        side, r, value = 'smallest', low, data[0]
    else:
        side, r, value = 'largest', high, data[-1]
    if r is None:
        return out
    p = min((2 if alternative == 'either' else 1) * dixon_sf(number(r), n, i, j), 1.0)
    row = next(k for k, v in enumerate(values) if v is not None and not math.isnan(v) and mp.mpf(v) == value)
    out.update({'r': number(r), 'p': number(p), 'side': side, 'row': row, 'value': number(value)})
    return out


def case(name, command, input, expected):
    CASES.append({'name': name, 'command': command, 'input': input, 'expected': expected})
    return expected


def close(a, b, tolerance):
    return abs(a - b) <= tolerance * max(abs(a), abs(b), 1e-300)


def printed(value, shown, digits):
    """The value rounds to what a source printed with this many significant digits."""
    return float(f'{value:.{digits}g}') == shown


# The ties worksheets at magnitudes whose squares overflow or underflow a double.
HUGE_A, HUGE_C = [v * 1e200 for v in TIES_A], [v * 1e200 for v in TIES_C]
TINY_A, TINY_C = [v * 1e-170 for v in TIES_A], [v * 1e-170 for v in TIES_C]
# Every value but one equal: G takes its largest possible value, (n − 1)/√n.
LONE = [5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 9.0]
DATASETS = {'zarr13': ZARR13, 'norrisX': NORRIS_X, 'norrisY': NORRIS_Y, 'tiesA': TIES_A, 'tiesB': TIES_B, 'tiesC': TIES_C,
            'constant': CONSTANT, 'small': SMALL, 'hugeA': HUGE_A, 'hugeC': HUGE_C, 'tinyA': TINY_A, 'tinyC': TINY_C, 'lone': LONE}


def columns(names):
    return [DATASETS[name] for name in names]


# Correlation: NIST's Norris data, then SciPy on the small worksheets.
norris = case('NIST Norris, Pearson', 'correlation', {'columns': ['norrisX', 'norrisY'], 'method': 'pearson', 'level': 0.95},
              correlation(columns(['norrisX', 'norrisY']), 'pearson', 0.95))
assert close(norris[0]['r'], math.sqrt(0.999993745883712), 1e-14), norris
scipy = stats.pearsonr(NORRIS_X, NORRIS_Y)
ci = scipy.confidence_interval(0.95)
assert close(norris[0]['r'], scipy.statistic, 1e-13) and close(norris[0]['lower'], ci.low, 1e-12) and close(norris[0]['upper'], ci.high, 1e-12), (norris, ci)
for method in ['pearson', 'spearman']:
    for level in [0.95, 0.9]:
        result = case(f'Ties and a missing value, {method}, {level}', 'correlation',
                      {'columns': ['tiesA', 'tiesB', 'tiesC'], 'method': method, 'level': level},
                      correlation(columns(['tiesA', 'tiesB', 'tiesC']), method, level))
        for pair in result:
            names = (['tiesA', 'tiesB', 'tiesC'][pair['first']], ['tiesA', 'tiesB', 'tiesC'][pair['second']])
            x, y = pairs(*columns(names))
            x, y = [float(v) for v in x], [float(v) for v in y]
            s = stats.spearmanr(x, y) if method == 'spearman' else stats.pearsonr(x, y)
            assert close(pair['r'], s.statistic, 1e-12) and close(pair['p'], s.pvalue, 1e-10), (pair, s)
            if method == 'pearson':
                ci = s.confidence_interval(level)
                assert close(pair['lower'], ci.low, 1e-12) and close(pair['upper'], ci.high, 1e-12), (pair, ci)
case('A constant column has no correlation', 'correlation', {'columns': ['tiesA', 'constant'], 'method': 'pearson', 'level': 0.95},
     correlation(columns(['tiesA', 'constant']), 'pearson', 0.95))
ties = correlation(columns(['tiesA', 'tiesC']), 'pearson', 0.95)[0]
for scale in ['huge', 'tiny']:
    result = case(f'Ties at {scale} magnitudes', 'correlation', {'columns': [scale + 'A', scale + 'C'], 'method': 'pearson', 'level': 0.95},
                  correlation(columns([scale + 'A', scale + 'C']), 'pearson', 0.95))
    assert close(result[0]['r'], ties['r'], 1e-14) and close(result[0]['p'], ties['p'], 1e-12), (result, ties)
case('A column with itself', 'correlation', {'columns': ['tiesA', 'tiesA'], 'method': 'spearman', 'level': 0.95},
     correlation(columns(['tiesA', 'tiesA']), 'spearman', 0.95))

# Covariance.
cov = case('Ties and a missing value', 'covariance', {'columns': ['tiesA', 'tiesB', 'tiesC']}, covariance(columns(['tiesA', 'tiesB', 'tiesC'])))
x, y = pairs(TIES_A, TIES_B)
assert close(cov['matrix'][1][0], float(np.cov([float(v) for v in x], [float(v) for v in y])[0, 1]), 1e-12), cov
case('NIST Norris', 'covariance', {'columns': ['norrisX', 'norrisY']}, covariance(columns(['norrisX', 'norrisY'])))

# Outlier test: the e-Handbook's Grubbs test, then the alternatives on a small sample.
zarr = case("NIST ZARR13, Grubbs' test of either end", 'outlier', {'columns': ['zarr13'], 'method': 'grubbs', 'alternative': 'either'},
            [grubbs(ZARR13, 'either')])[0]
# The e-Handbook prints G = 2.918673 where the exact G is 2.9186376 (its fifth and sixth digits look
# transposed), and the mean 9.261460, cut rather than rounded. Its conclusion, G below the critical
# value 3.597898 at α = 0.05, holds.
assert zarr['N'] == 195 and printed(zarr['mean'], 9.26146, 6) and printed(zarr['stdev'], 0.022789, 5), zarr
assert printed(zarr['G'], 2.918638, 7) and abs(zarr['G'] - 2.918673) < 5e-5 and zarr['G'] < 3.597898 and zarr['p'] > 0.05, zarr
lone = case("Every value but one equal, Grubbs' test of the largest", 'outlier', {'columns': ['lone'], 'method': 'grubbs', 'alternative': 'largest'},
            [grubbs(LONE, 'largest')])[0]
assert close(lone['G'], 6 / math.sqrt(7), 1e-15) and lone['p'] < 1e-20, lone
for alternative in ['either', 'smallest', 'largest']:
    case(f"A high value and a constant column, Grubbs' test of {alternative}", 'outlier',
         {'columns': ['small', 'constant'], 'method': 'grubbs', 'alternative': alternative},
         [grubbs(SMALL, alternative), grubbs(CONSTANT, alternative)])

# Dixon's test: the closed form for three values, a simulation of every ratio, then the Learn
# article's titrations, every ratio and end, and the samples above.
for r in [1e-9, 0.01, 0.5, 0.97, 0.999999]:
    exact = float(3 / mp.pi * mp.atan(mp.sqrt(3) * (1 - mp.mpf(r)) / (1 + mp.mpf(r))))
    assert close(dixon_sf(r, 3, 1, 0), exact, 1e-13), (r, dixon_sf(r, 3, 1, 0), exact)
simulation = np.random.default_rng(1951)
for method, n, r in [('r10', 5, 0.6424), ('r11', 10, 0.4779), ('r12', 12, 0.5), ('r20', 6, 0.7), ('r21', 12, 0.5457),
                     ('r22', 15, 0.5240)]:
    i, j = DIXON[method]
    hits = 0
    for _ in range(8):
        x = np.sort(simulation.standard_normal((500_000, n)), axis=1)
        hits += int(((x[:, -1] - x[:, -1 - i]) > r * (x[:, -1] - x[:, j])).sum())
    tail = dixon_sf(r, n, i, j)
    assert abs(hits / 4e6 - tail) < 4 * math.sqrt(tail * (1 - tail) / 4e6), (method, n, r, hits / 4e6, tail)
TITRATION = [12.47, 12.52, 12.44, 12.50, 12.48, 12.46, 12.71, 12.49, 12.45, 12.51]
DATASETS['titration'] = TITRATION
titration = case("The Learn article's titrations, Dixon's r11 of either end", 'outlier',
                 {'columns': ['titration'], 'method': 'r11', 'alternative': 'either'}, [dixon(TITRATION, 'either', 'r11')])[0]
# The article's r11 = 0.73, above its critical value of about 0.53 for n = 10 at 5%.
assert printed(titration['r'], 0.73, 2) and titration['side'] == 'largest' and titration['row'] == 6, titration
assert dixon_sf(0.525, 10, 1, 1) > 0.025 > dixon_sf(0.535, 10, 1, 1) and titration['p'] < 0.05, titration
for method in DIXON:
    for alternative in ['either', 'smallest', 'largest']:
        case(f"Dixon's {method} of {alternative}, a high value, a constant column and the titrations", 'outlier',
             {'columns': ['small', 'constant', 'titration', 'lone'], 'method': method, 'alternative': alternative},
             [dixon(column, alternative, method) for column in columns(['small', 'constant', 'titration', 'lone'])])

# Goodness-of-fit test for Poisson.
kicks = case('Bortkiewicz horse kicks', 'poisson-fit', {'values': KICKS, 'frequencies': KICK_YEARS, 'historical': None},
             poisson_fit(KICKS, KICK_YEARS, None))
assert kicks['N'] == 200 and kicks['mean'] == 0.61 and [c['kind'] for c in kicks['categories']] == ['le', 'eq', 'eq', 'ge'], kicks
observed = [c['observed'] for c in kicks['categories']]
expected = [c['expected'] for c in kicks['categories']]
scipy = stats.chisquare(observed, expected, ddof=1)
assert close(kicks['statistic'], scipy.statistic, 1e-12) and close(kicks['p'], scipy.pvalue, 1e-10), (kicks, scipy)
case('Bortkiewicz horse kicks, historical mean 0.7', 'poisson-fit', {'values': KICKS, 'frequencies': KICK_YEARS, 'historical': 0.7},
     poisson_fit(KICKS, KICK_YEARS, 0.7))
# Scratches per painted panel: 40 panels, the expected counts from SciPy's Poisson distribution and
# the test from its chisquare.
SCRATCHES, PANELS = [0, 1, 2, 3, 4, 5], [4, 9, 12, 8, 5, 2]
panels = case('Scratches on 40 painted panels', 'poisson-fit', {'values': SCRATCHES, 'frequencies': PANELS, 'historical': None},
              poisson_fit(SCRATCHES, PANELS, None))
assert panels['N'] == 40 and close(panels['mean'], 87 / 40, 1e-15), panels
for c in panels['categories']:
    lo, hi = c['low'], c['high']
    prob = (stats.poisson.cdf(hi, 87 / 40) if c['kind'] == 'le' else stats.poisson.sf(lo - 1, 87 / 40) if c['kind'] == 'ge'
            else stats.poisson.cdf(hi, 87 / 40) - stats.poisson.cdf(lo - 1, 87 / 40))
    assert close(c['expected'], 40 * prob, 1e-12), c
scipy = stats.chisquare([c['observed'] for c in panels['categories']], [c['expected'] for c in panels['categories']], ddof=1)
assert close(panels['statistic'], scipy.statistic, 1e-12) and close(panels['p'], scipy.pvalue, 1e-10) and panels['df'] == len(panels['categories']) - 2, (panels, scipy)
spread = [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 5, 5, 6, 7, 9, 12]
case('Counts with a long tail', 'poisson-fit', {'values': spread, 'frequencies': None, 'historical': None}, poisson_fit(spread, None, None))
case('Few counts', 'poisson-fit', {'values': [0, 0, 1, 2], 'frequencies': None, 'historical': None}, poisson_fit([0, 0, 1, 2], None, None))
one = case('One count, no test', 'poisson-fit', {'values': [3, 3, 3, 3], 'frequencies': None, 'historical': None}, poisson_fit([3, 3, 3, 3], None, None))
assert one['df'] <= 0 and one['p'] is None, one

json.dump({'datasets': DATASETS, 'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
sys.stdout.write('\n')
