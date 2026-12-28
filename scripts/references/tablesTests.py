"""
Reference values for StatLab's Stat › Tables › Tally individual variables,
Cross tabulation and chi-square, and Chi-square goodness-of-fit test
(crates/statlab-engine/src/tables.rs).

Every count is a whole number, so each value is worked out in exact
fractions and rounded once; the p-values and logarithms with mpmath at 30
significant digits:

- Tally: each level's count, its cumulative count, and the percents 100·c/N
  and 100·Σc/N, where N counts the rows with a value.
- Cross tabulation: the counts of each row level by each column level (each
  row weighted by its frequency, if given), levels whose total is 0 left
  out; the expected count E = R·C/N of each cell, its contribution
  (O − E)²/E, its standardized residual (O − E)/√E and its adjusted residual
  (O − E)/√(E(1 − R/N)(1 − C/N)); Pearson's chi-square Σ(O − E)²/E and the
  likelihood-ratio chi-square 2·Σ O·ln(O/E) (cells with O = 0 adding
  nothing), each on (r − 1)(c − 1) degrees of freedom with the chi-square
  distribution's upper tail as its p-value; and, for a 2 × 2 table, Fisher's
  exact test: the hypergeometric distribution of the first cell given the
  margins, whose two-sided p-value adds every table no more probable than
  the one observed (Fisher, Statistical Methods for Research Workers, 1934,
  section 21.02).
- Chi-square goodness-of-fit test: the observed count of each category
  (given, or counted from a column of categories), the test proportions
  (equal, given, or historical counts) divided by their total, the expected
  counts N·p, the contributions (O − E)²/E, and the chi-square test on k − 1
  degrees of freedom.

The published examples are checked against the values their sources print:

- NIST/SEMATECH e-Handbook of Statistical Methods, section 7.4.5: 309 wafer
  defects by type (A to D) and shift (1 to 3), expected counts 22.51 to
  14.63 and χ² = 19.18 on 6 degrees of freedom.
- The e-Handbook, section 7.4.6: nonconforming diodes in samples of 300
  from 5 lots (36, 46, 42, 63 and 38), expected counts 45 and 255 and
  χ² = 12.131 on 4 degrees of freedom.
- Fisher's lady tasting tea (The Design of Experiments, 1935, section 2):
  3 of 4 cups placed right, two-sided p = 34/70 = 0.4857.
- Mendel's peas (Versuche über Pflanzen-Hybriden, 1866): 315 round yellow,
  108 round green, 101 wrinkled yellow and 32 wrinkled green against
  9:3:3:1, χ² = 0.470 on 3 degrees of freedom, p = 0.925.

Each case is checked against SciPy where SciPy has the method
(chi2_contingency with and without the log-likelihood, fisher_exact,
chisquare).

The output is src/analyses/references/tables-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/tablesTests.py > src/analyses/references/tables-tests.json
"""
import json, math, random, sys
from fractions import Fraction
import mpmath as mp
from scipy import stats

mp.mp.dps = 30
CASES = []


def number(x):
    """A Fraction or mpf as the nearest double; None for no value."""
    if x is None:
        return None
    if isinstance(x, Fraction):
        return x.numerator / x.denominator
    x = mp.mpf(x)
    return None if mp.isnan(x) or mp.isinf(x) else float(x)


def chi2_sf(statistic, df):
    """The chi-square distribution's upper tail."""
    return mp.gammainc(mp.mpf(df) / 2, mp.mpf(statistic.numerator) / statistic.denominator / 2 if isinstance(statistic, Fraction)
                       else mp.mpf(statistic) / 2, mp.inf, regularized=True)


def factor(levels, of):
    return {'levels': levels, 'of': of}


def frequency(value):
    """A frequency as an exact whole number."""
    if value < 0 or value != math.floor(value) or value > 1e15:
        raise ValueError('frequency')
    return int(value)


# ---- Tally --------------------------------------------------------------------------------------

def tally(columns):
    out = []
    for column in columns:
        counts = [0] * column['levels']
        for level in column['of']:
            if level is not None:
                counts[level] += 1
        n = sum(counts)
        cumulative = [sum(counts[:i + 1]) for i in range(len(counts))]
        percent = lambda c: number(Fraction(100 * c, n)) if n else None
        out.append({'N': n, 'missing': sum(level is None for level in column['of']), 'counts': counts, 'cumulative': cumulative,
                    'percents': [percent(c) for c in counts], 'cumulativePercents': [percent(c) for c in cumulative]})
    return {'columns': out}


# ---- Cross tabulation ---------------------------------------------------------------------------

def hypergeometric(x, n1, n2, events):
    return Fraction(math.comb(n1, x) * math.comb(n2, events - x), math.comb(n1 + n2, events))


def fisher(x1, n1, x2, n2):
    """Fisher's exact test, two-sided: every table with the same margins no more probable than the
    one observed. In exact fractions for small tables; for large ones with mpmath, each tail summed
    outward from its first table until the terms stop mattering (they fall away from the mode)."""
    events = x1 + x2
    low, high = max(events - n2, 0), min(n1, events)
    if n1 + n2 <= 2000:
        observed = hypergeometric(x1, n1, n2, events)
        return min(sum(p for k in range(low, high + 1) if (p := hypergeometric(k, n1, n2, events)) <= observed), Fraction(1))
    whole = mp.loggamma(n1 + 1) + mp.loggamma(n2 + 1) + mp.loggamma(events + 1) + mp.loggamma(n1 + n2 - events + 1) - mp.loggamma(n1 + n2 + 1)
    f = lambda k: mp.exp(whole - mp.loggamma(k + 1) - mp.loggamma(n1 - k + 1) - mp.loggamma(events - k + 1) - mp.loggamma(n2 - events + k + 1))
    mode = min(max((events + 1) * (n1 + 1) // (n1 + n2 + 2), low), high)
    bound = f(x1) * (1 + mp.mpf('1e-25'))

    def outward(k, step):
        """The terms from k away from the mode, each from the one before by their ratio."""
        term = f(k)
        s = term
        while low <= k + step <= high:
            if step > 0:
                term *= mp.mpf((n1 - k) * (events - k)) / ((k + 1) * (n2 - events + k + 1))
            else:
                term *= mp.mpf(k * (n2 - events + k)) / ((n1 - k + 1) * (events - k + 1))
            k += step
            s += term
            if term <= s * mp.mpf('1e-32'):
                break
        return s

    if f(mode) <= bound:
        return 1.0
    inside, outside = mode, (high + 1 if x1 < mode else low - 1)
    while abs(outside - inside) > 1:
        middle = (inside + outside) // 2
        if f(middle) <= bound:
            outside = middle
        else:
            inside = middle
    step = -1 if x1 < mode else 1
    return min(outward(x1, step) + outward(outside, -step), mp.mpf(1))


def cross(rows, columns, frequencies):
    table = [[0] * columns['levels'] for _ in range(rows['levels'])]
    missing = 0
    length = max(len(rows['of']), len(columns['of']), len(frequencies) if frequencies is not None else 0)
    at = lambda values, i: values[i] if i < len(values) else None
    for i in range(length):
        r, c = at(rows['of'], i), at(columns['of'], i)
        f = 1 if frequencies is None else at(frequencies, i)
        cells = [r, c] + ([f] if frequencies is not None else [])
        if any(v is None for v in cells):
            missing += any(v is not None for v in cells)
            continue
        table[r][c] += frequency(f) if frequencies is not None else 1
    kept_rows = [i for i in range(rows['levels']) if sum(table[i]) > 0]
    kept_columns = [j for j in range(columns['levels']) if sum(table[i][j] for i in range(rows['levels'])) > 0]
    counts = [[table[i][j] for j in kept_columns] for i in kept_rows]
    r_tot = [sum(row) for row in counts]
    c_tot = [sum(row[j] for row in counts) for j in range(len(kept_columns))]
    n = sum(r_tot)
    expected = [[Fraction(r * c, n) for c in c_tot] for r in r_tot]
    contributions = [[(o - e) ** 2 / e for o, e in zip(orow, erow)] for orow, erow in zip(counts, expected)]
    standardized = [[mp.mpf((o - e).numerator) / (o - e).denominator / mp.sqrt(mp.mpf(e.numerator) / e.denominator)
                     for o, e in zip(orow, erow)] for orow, erow in zip(counts, expected)]

    def adjusted(i, j):
        r, c = r_tot[i], c_tot[j]
        if r == n or c == n:
            return None
        d = Fraction(counts[i][j]) - expected[i][j]
        v = expected[i][j] * (1 - Fraction(r, n)) * (1 - Fraction(c, n))
        return number(mp.mpf(d.numerator) / d.denominator / mp.sqrt(mp.mpf(v.numerator) / v.denominator))

    small = sum(e < 5 for row in expected for e in row)
    least = min(e for row in expected for e in row)
    out = {
        'N': n,
        'missing': missing,
        'rows': kept_rows,
        'columns': kept_columns,
        'counts': counts,
        'rowTotals': r_tot,
        'columnTotals': c_tot,
        'expected': [[number(e) for e in row] for row in expected],
        'contributions': [[number(x) for x in row] for row in contributions],
        'standardized': [[number(x) for x in row] for row in standardized],
        'adjusted': [[adjusted(i, j) for j in range(len(c_tot))] for i in range(len(r_tot))],
        'pearson': None,
        'likelihood': None,
        'fisher': None,
        'small': small,
        'least': number(least),
    }
    df = (len(r_tot) - 1) * (len(c_tot) - 1)
    if df > 0:
        x2 = sum(sum(row) for row in contributions)
        # The terms O·ln(O/E) nearly cancel where the counts are near their expected ones (by 10
        # digits at counts near 10¹⁰), so they are summed at 80 digits.
        with mp.workdps(80):
            g2 = 2 * mp.fsum(o * mp.log(mp.mpf(o) / (mp.mpf(e.numerator) / e.denominator)) for orow, erow in zip(counts, expected)
                             for o, e in zip(orow, erow) if o > 0)
        out['pearson'] = {'statistic': number(x2), 'df': df, 'p': number(chi2_sf(x2, df))}
        out['likelihood'] = {'statistic': number(g2), 'df': df, 'p': number(chi2_sf(g2, df))}
    if len(r_tot) == 2 and len(c_tot) == 2:
        out['fisher'] = number(fisher(counts[0][0], r_tot[0], counts[1][0], r_tot[1]))
    return out


# ---- Chi-square goodness of fit -----------------------------------------------------------------

def fit(input):
    test = input['test']
    if input.get('counts') is not None:
        observed, used, missing = [], [], 0
        for i, count in enumerate(input['counts']):
            if count is None:
                missing += 1
                continue
            observed.append(frequency(count))
            used.append(i)
    else:
        column = input['categories']
        observed = [0] * column['levels']
        for level in column['of']:
            if level is not None:
                observed[level] += 1
        used = list(range(column['levels']))
        missing = sum(level is None for level in column['of'])
    k, n = len(observed), sum(observed)
    if test == 'equal':
        weights = [Fraction(1)] * k
    elif input.get('counts') is not None:
        weights = [Fraction(input['proportions'][i]) for i in used]
    else:
        weights = [Fraction(p) for p in input['proportions'] if p is not None]
    total = sum(weights)
    proportions = [w / total for w in weights]
    expected = [n * p for p in proportions]
    contributions = [(o - e) ** 2 / e for o, e in zip(observed, expected)]
    statistic = sum(contributions)
    df = k - 1
    return {
        'N': n,
        'missing': missing,
        'categories': [{'category': c, 'observed': o, 'proportion': number(p), 'expected': number(e), 'contribution': number(x)}
                       for c, o, p, e, x in zip(used, observed, proportions, expected, contributions)],
        'statistic': number(statistic),
        'df': df,
        'p': number(chi2_sf(statistic, df)) if df > 0 else None,
        'small': sum(e < 5 for e in expected),
    }


def case(name, command, input, expected):
    CASES.append({'name': name, 'command': command, 'input': input, 'expected': expected})
    return expected


def close(a, b, tolerance):
    return abs(a - b) <= tolerance * max(abs(a), abs(b), 1e-300)


def printed(value, shown, decimals):
    """The value rounds to what a source printed with this many decimals."""
    return round(value, decimals) == shown


def stacked(table):
    """A table of counts as a row factor, a column factor and frequencies, one row per cell."""
    rows, columns, freqs = [], [], []
    for i, row in enumerate(table):
        for j, count in enumerate(row):
            rows.append(i)
            columns.append(j)
            freqs.append(float(count))
    return factor(len(table), rows), factor(len(table[0]), columns), freqs


def cross_case(name, table, check=True):
    rows, columns, freqs = stacked(table)
    out = case(name, 'cross-tabulation', {'rows': rows, 'columns': columns, 'frequencies': freqs}, cross(rows, columns, freqs))
    if check and out['pearson'] is not None and out['least'] > 0:
        counts = out['counts']
        pearson = stats.chi2_contingency(counts, correction=False)
        lr = stats.chi2_contingency(counts, correction=False, lambda_='log-likelihood')
        assert close(out['pearson']['statistic'], pearson.statistic, 1e-12) and close(out['pearson']['p'], pearson.pvalue, 1e-9), (out, pearson)
        assert close(out['likelihood']['statistic'], lr.statistic, 1e-11) and close(out['likelihood']['p'], lr.pvalue, 1e-9), (out, lr)
        if out['fisher'] is not None and out['N'] <= 10**6:
            assert close(out['fisher'], stats.fisher_exact(counts).pvalue, 1e-9), out
    return out


# Tally: a text column's levels with a missing value, and two columns at once.
case('Tally of two columns with a missing value', 'tally',
     {'columns': [factor(3, [0, 1, 1, 2, None, 2, 2, 0, 1, 2]), factor(2, [1, 0, 0, 1, 1, 1, 0])]},
     tally([factor(3, [0, 1, 1, 2, None, 2, 2, 0, 1, 2]), factor(2, [1, 0, 0, 1, 1, 1, 0])]))
case('Tally of thirds', 'tally', {'columns': [factor(3, [0, 1, 2])]}, tally([factor(3, [0, 1, 2])]))

# Cross tabulation: the e-Handbook's wafer defects (rows the shifts, columns the types A to D).
WAFERS = [[15, 21, 45, 13], [26, 31, 34, 5], [33, 17, 49, 20]]
wafers = cross_case('e-Handbook 7.4.5, wafer defects by shift and type', WAFERS)
assert wafers['N'] == 309 and wafers['pearson']['df'] == 6 and printed(wafers['pearson']['statistic'], 19.18, 2), wafers
assert [printed(e, s, 2) for e, s in zip(wafers['expected'][0], [22.51, 20.99, 38.94, 11.56])] == [True] * 4, wafers
assert [printed(e, s, 2) for e, s in zip(wafers['expected'][2], [28.50, 26.57, 49.29, 14.63])] == [True] * 4, wafers
# The e-Handbook's diodes: nonconforming and conforming in samples of 300 from 5 lots.
DIODES = [[36, 46, 42, 63, 38], [264, 254, 258, 237, 262]]
diodes = cross_case('e-Handbook 7.4.6, nonconforming diodes by lot', DIODES)
assert diodes['pearson']['df'] == 4 and printed(diodes['pearson']['statistic'], 12.131, 3), diodes
assert diodes['expected'] == [[45.0] * 5, [255.0] * 5], diodes
# Fisher's lady tasting tea.
tea = cross_case('Fisher, the lady tasting tea', [[3, 1], [1, 3]])
assert tea['fisher'] == 34 / 70, tea
# Edges: a zero cell, a 2 × 2 with a tie on Fisher's other side, a single row (no test), a level
# whose frequencies add to 0 (left out), expected counts below 1, large counts.
cross_case('A zero cell', [[12, 0, 7], [5, 9, 3]])
cross_case("Fisher's other side tied", [[2, 8], [8, 2]])
cross_case('Expected counts below 1', [[1, 0], [0, 4]], check=False)
case('A single row, no test', 'cross-tabulation',
     {'rows': factor(1, [0, 0, 0, 0]), 'columns': factor(2, [0, 1, 1, 0]), 'frequencies': None},
     cross(factor(1, [0, 0, 0, 0]), factor(2, [0, 1, 1, 0]), None))
case('A level with no count and missing values', 'cross-tabulation',
     {'rows': factor(3, [0, 0, 1, 1, 2, None, 0, 1]), 'columns': factor(2, [0, 1, 0, 1, 1, 1, None, 0]),
      'frequencies': [4.0, 6.0, 5.0, 2.0, 0.0, 3.0, 2.0, None]},
     cross(factor(3, [0, 0, 1, 1, 2, None, 0, 1]), factor(2, [0, 1, 0, 1, 1, 1, None, 0]), [4.0, 6.0, 5.0, 2.0, 0.0, 3.0, 2.0, None]))
case('Raw rows without frequencies', 'cross-tabulation',
     {'rows': factor(2, [0, 1, 1, 0, 1, 0, 0, 1, 1]), 'columns': factor(3, [2, 0, 1, 1, 2, 0, 2, 2, 1]), 'frequencies': None},
     cross(factor(2, [0, 1, 1, 0, 1, 0, 0, 1, 1]), factor(3, [2, 0, 1, 1, 2, 0, 2, 2, 1]), None))
# Counts near 10¹⁰ that differ in their last digits: the deviations from the expected counts are
# small against the counts, so the statistics keep their digits only if O·N − R·C is exact.
big = cross_case('Counts near 1e10', [[10**10 + 7, 10**10 - 3], [10**10 - 5, 10**10 + 11]], check=False)
assert 1e-8 < big['pearson']['statistic'] < 1e-7, big
cross_case('Counts near 1e14 with a real association', [[10**14, 9 * 10**13], [9 * 10**13, 10**14]], check=False)
cross_case('A strong association, p far below 1e-50', [[400, 20], [15, 380]], check=False)
rng = random.Random(20261217)
for size in [(2, 3), (3, 3), (4, 2), (5, 4)]:
    table = [[rng.randint(0, 40) for _ in range(size[1])] for _ in range(size[0])]
    if all(sum(row) > 0 for row in table) and all(sum(row[j] for row in table) > 0 for j in range(size[1])):
        cross_case(f'Random {size[0]} × {size[1]}', table)

# Chi-square goodness of fit: Mendel's peas against 9:3:3:1.
mendel = case("Mendel's peas against 9:3:3:1", 'chi-square-fit',
              {'counts': [315.0, 108.0, 101.0, 32.0], 'categories': None, 'test': 'specific', 'proportions': [0.5625, 0.1875, 0.1875, 0.0625]},
              fit({'counts': [315.0, 108.0, 101.0, 32.0], 'test': 'specific', 'proportions': [0.5625, 0.1875, 0.1875, 0.0625]}))
assert printed(mendel['statistic'], 0.470, 3) and printed(mendel['p'], 0.925, 3) and mendel['df'] == 3, mendel
scipy = stats.chisquare([315, 108, 101, 32], [556 * 9 / 16, 556 * 3 / 16, 556 * 3 / 16, 556 / 16])
assert close(mendel['statistic'], scipy.statistic, 1e-13) and close(mendel['p'], scipy.pvalue, 1e-10), (mendel, scipy)
case("Mendel's peas against historical counts 9, 3, 3, 1", 'chi-square-fit',
     {'counts': [315.0, 108.0, 101.0, 32.0], 'categories': None, 'test': 'historical', 'proportions': [9.0, 3.0, 3.0, 1.0]},
     fit({'counts': [315.0, 108.0, 101.0, 32.0], 'test': 'historical', 'proportions': [9.0, 3.0, 3.0, 1.0]}))
die = case('A die thrown 60 times, equal proportions', 'chi-square-fit',
           {'counts': [8.0, 9.0, 19.0, 6.0, 8.0, 10.0], 'categories': None, 'test': 'equal', 'proportions': None},
           fit({'counts': [8.0, 9.0, 19.0, 6.0, 8.0, 10.0], 'test': 'equal'}))
scipy = stats.chisquare([8, 9, 19, 6, 8, 10])
assert close(die['statistic'], scipy.statistic, 1e-13) and close(die['p'], scipy.pvalue, 1e-10), (die, scipy)
case('Counts with a missing one and thirds typed to three decimals', 'chi-square-fit',
     {'counts': [20.0, None, 31.0, 9.0], 'categories': None, 'test': 'specific', 'proportions': [0.333, 0.5, 0.333, 0.334]},
     fit({'counts': [20.0, None, 31.0, 9.0], 'test': 'specific', 'proportions': [0.333, 0.5, 0.333, 0.334]}))
data = factor(3, [0, 2, 1, 1, 2, None, 2, 0, 2, 2, 1, 2])
case('Categories counted from a column, equal proportions', 'chi-square-fit',
     {'counts': None, 'categories': data, 'test': 'equal', 'proportions': None}, fit({'categories': data, 'test': 'equal'}))
case('Categories counted from a column, given proportions', 'chi-square-fit',
     {'counts': None, 'categories': data, 'test': 'specific', 'proportions': [0.2, 0.3, 0.5, None]},
     fit({'categories': data, 'test': 'specific', 'proportions': [0.2, 0.3, 0.5, None]}))
case('Large counts', 'chi-square-fit',
     {'counts': [1e14 - 1, 1e14 + 1, 1e14 + 3], 'categories': None, 'test': 'equal', 'proportions': None},
     fit({'counts': [1e14 - 1, 1e14 + 1, 1e14 + 3], 'test': 'equal'}))
case('One category, no test', 'chi-square-fit',
     {'counts': [12.0], 'categories': None, 'test': 'equal', 'proportions': None}, fit({'counts': [12.0], 'test': 'equal'}))

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
