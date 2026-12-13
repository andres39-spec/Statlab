"""
Reference values for the Graph menu's dotplot, interval plot, scatterplot, matrix plot and bubble
plot (crates/statlab-engine/src/spread_graphs.rs and relation_graphs.rs).

Every number is worked out again here with mpmath at 40 digits, plainly and separately from the
engine's scripts, and checked against published values before it is written:

Interval plot. Each group's mean with x̄ ± t(1 − α/2, n − 1) s/√n, or ± s/√n for standard error
bars; with a pooled standard deviation, s_p = √(Σ(nᵢ − 1)sᵢ² / Σ(nᵢ − 1)) and t on Σ(nᵢ − 1)
degrees of freedom. The t quantiles come from mpmath's regularized incomplete beta function and
must agree with SciPy. Published checks:

- NIST StRD one-way ANOVA datasets SiRstv (lower difficulty) and AtmWtAg (average), whose certified
  residual standard deviation is the pooled standard deviation
  (src/analyses/references/nist/anova/).
- Montgomery, Design and Analysis of Experiments, 8th ed., Example 3.1 and section 3.3.3: the
  plasma etch rates at four RF powers, MS_E = 333.70 on 16 degrees of freedom, and the 95%
  interval 689.68 ≤ μ₄ ≤ 724.32 for 220 W.
- The furnace hardness example of the Learn article (content/learn/en/interval-plot.md).

Scatterplot and matrix plot. The least-squares line b₁ = Sxy/Sxx, b₀ = ȳ − b₁x̄, the residual
standard deviation S = √(SSE/(n − 2)), R² = 1 − SSE/Syy and Pearson's r = Sxy/√(SxxSyy), with
pairwise deletion of missing values. Published checks: NIST StRD's Norris data (linear least
squares, lower difficulty; certified B0, B1, residual standard deviation and R²,
src/analyses/references/nist/regression/), the feed and roughness example of the scatterplot
article and the molding records of the matrix plot article.

Dotplot. With data recorded to a resolution r and a range R, the interval width is r when R/r is
at most 60, else the smallest of 1, 2 or 5 times a power of ten that is at least R/60; each value
goes to the interval centred on the nearest multiple of the width (halves upward). Checked
against the cycle times of the dotplot article.

Bubble plot. The correlation of the presses' age and downtime in the bubble plot article.

Run from the repository root:

    /tmp/refenv/bin/python scripts/references/graphStatistics.py > src/analyses/references/graph-statistics.json
"""
import json, math, sys
import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 40
NIST = 'src/analyses/references/nist'


def check(ok, what):
    if not ok:
        sys.exit(f'check failed: {what}')


def close(a, b, rel):
    return abs(a - b) <= rel * max(abs(b), 1e-300)


def f(x):
    """An mpf as a float, for the JSON file."""
    return float(x)


# ——— t quantiles ———

def t_cdf(t, df):
    t, df = mp.mpf(t), mp.mpf(df)
    tail = mp.betainc(df / 2, mp.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2
    return 1 - tail if t > 0 else tail


def t_ppf(p, df):
    p = mp.mpf(p)
    guess = mp.mpf(stats.t.ppf(float(p), df))
    q = mp.findroot(lambda t: t_cdf(t, df) - p, guess)
    check(close(float(q), stats.t.ppf(float(p), df), 1e-12), f't quantile {p}, {df}')
    return q


# ——— Interval plot ———

def describe(values):
    x = [mp.mpf(str(v)) for v in values]
    n = len(x)
    mean = mp.fsum(x) / n
    sd = mp.sqrt(mp.fsum((v - mean) ** 2 for v in x) / (n - 1)) if n > 1 else None
    return n, mean, sd


def intervals(groups, level=95):
    """Each group's mean with its confidence interval and ±1 standard error, individual and pooled."""
    p = mp.mpf(1) - (1 - mp.mpf(level) / 100) / 2
    rows, ss, df = {}, mp.mpf(0), 0
    for name, values in groups.items():
        n, mean, sd = describe(values)
        se = sd / mp.sqrt(n)
        t = t_ppf(p, n - 1)
        rows[name] = {'n': n, 'mean': f(mean), 'stdev': f(sd), 'se': f(se), 'df': n - 1, 't': f(t),
                      'lower': f(mean - t * se), 'upper': f(mean + t * se), 'seLower': f(mean - se), 'seUpper': f(mean + se)}
        ss += (n - 1) * sd ** 2
        df += n - 1
    sp = mp.sqrt(ss / df)
    tp = t_ppf(p, df)
    pooled = {'stdev': f(sp), 'df': df, 't': f(tp), 'groups': {}}
    for name, values in groups.items():
        n, mean, _ = describe(values)
        se = sp / mp.sqrt(n)
        pooled['groups'][name] = {'lower': f(mean - tp * se), 'upper': f(mean + tp * se), 'seLower': f(mean - se), 'seUpper': f(mean + se)}
    return {'level': level, 'groups': {k: [float(v) for v in vs] for k, vs in groups.items()}, 'individual': rows, 'pooled': pooled}


def nist_anova(name):
    lines = open(f'{NIST}/anova/{name}.dat').read().splitlines()
    certified = next(float(l.split()[-1]) for l in lines if 'Standard Deviation' in l and 'Residual' not in l)
    start = next(i for i, l in enumerate(lines) if l.startswith('Data:  Instrument'))
    groups = {}
    for line in lines[start + 1:]:
        parts = line.split()
        if len(parts) == 2:
            groups.setdefault(parts[0], []).append(parts[1])
    return groups, certified


interval = {}
for name in ['SiRstv', 'AtmWtAg']:
    groups, certified = nist_anova(name)
    ref = intervals(groups)
    check(close(ref['pooled']['stdev'], certified, 1e-13), f'{name} pooled standard deviation')
    ref['certifiedStdev'] = certified
    interval[name] = ref

# Montgomery's etch rates (Å/min) at 160, 180, 200 and 220 W.
etch = {
    '160': [575, 542, 530, 539, 570],
    '180': [565, 593, 590, 579, 610],
    '200': [600, 651, 610, 637, 629],
    '220': [725, 700, 715, 685, 710],
}
ref = intervals(etch)
check(round(ref['pooled']['stdev'] ** 2, 2) == 333.70, 'etch MS_E')
check(round(ref['pooled']['t'], 3) == 2.120, 'etch t(0.975, 16)')
lo, hi = ref['pooled']['groups']['220']['lower'], ref['pooled']['groups']['220']['upper']
check((round(lo, 2), round(hi, 2)) == (689.68, 724.32), 'etch interval for 220 W')
interval['etch'] = ref

hardness = {
    'F1': [57.8, 57.5, 58.1, 58.4, 58.8, 58.3],
    'F2': [58.4, 58.3, 58.9, 59.3, 58.7, 58.1],
    'F3': [56.5, 58.1, 57.2, 56.1, 57.0, 56.4],
    'F4': [57.2, 59.4, 57.8, 59.1, 56.9, 58.6],
}
ref = intervals(hardness)
printed = {'F1': (58.15, 0.459, 0.188, 57.67, 58.63, 57.96, 58.34), 'F2': (58.62, 0.440, 0.180, 58.15, 59.08, 58.44, 58.80),
           'F3': (56.88, 0.719, 0.294, 56.13, 57.64, 56.59, 57.18), 'F4': (58.17, 1.025, 0.418, 57.09, 59.24, 57.75, 58.59)}
for name, (mean, sd, se, lower, upper, se_lo, se_hi) in printed.items():
    row = ref['individual'][name]
    check(round(row['mean'], 2) == mean and round(row['stdev'], 3) == sd and round(row['se'], 3) == se, f'hardness {name} summary')
    check(round(row['lower'], 2) == lower and round(row['upper'], 2) == upper, f'hardness {name} interval')
    check(round(row['seLower'], 2) == se_lo and round(row['seUpper'], 2) == se_hi, f'hardness {name} SE bars')
check(round(ref['pooled']['stdev'], 3) == 0.702 and ref['pooled']['df'] == 20, 'hardness pooled')
check(round(ref['pooled']['t'] * ref['pooled']['stdev'] / math.sqrt(6), 3) == 0.598, 'hardness pooled half-width')
interval['hardness'] = ref
interval['hardness90'] = intervals(hardness, 90)


# ——— Least-squares lines and correlations ———

def line(xs, ys):
    pairs = [(mp.mpf(str(x)), mp.mpf(str(y))) for x, y in zip(xs, ys) if x is not None and y is not None]
    n = len(pairs)
    xm = mp.fsum(x for x, _ in pairs) / n
    ym = mp.fsum(y for _, y in pairs) / n
    sxx = mp.fsum((x - xm) ** 2 for x, _ in pairs)
    syy = mp.fsum((y - ym) ** 2 for _, y in pairs)
    sxy = mp.fsum((x - xm) * (y - ym) for x, y in pairs)
    b1 = sxy / sxx
    b0 = ym - b1 * xm
    sse = mp.fsum((y - b0 - b1 * x) ** 2 for x, y in pairs)
    return {'n': n, 'r': f(sxy / mp.sqrt(sxx * syy)), 'intercept': f(b0), 'slope': f(b1),
            's': f(mp.sqrt(sse / (n - 2))) if n > 2 else None, 'rsq': f(1 - sse / syy)}


lines = open(f'{NIST}/regression/Norris.dat').read().splitlines()
start = next(i for i, l in enumerate(lines) if l.startswith('Data:       y'))
norris = [l.split() for l in lines[start + 1:] if len(l.split()) == 2]
ny, nx = [float(y) for y, _ in norris], [float(x) for _, x in norris]
certified = {'intercept': -0.262323073774029, 'slope': 1.00211681802045, 's': 0.884796396144373, 'rsq': 0.999993745883712}
fit = line(nx, ny)
for key, value in certified.items():
    check(close(fit[key], value, 1e-13), f'Norris {key}')
regression = {'norris': {'x': nx, 'y': ny, 'certified': certified, 'fit': fit}}

feed = [0.10, 0.10, 0.12, 0.12, 0.14, 0.14, 0.16, 0.16, 0.18, 0.18, 0.20, 0.20, 0.22, 0.22, 0.24, 0.24]
ra = [1.07, 1.13, 1.53, 1.41, 1.31, 1.51, 1.62, 1.71, 1.68, 1.90, 2.08, 2.24, 2.27, 2.29, 2.23, 2.68]
fit = line(feed, ra)
check(round(fit['r'], 3) == 0.957 and round(fit['rsq'], 3) == 0.917, 'feed r and r²')
check(round(fit['intercept'], 3) == 0.181 and round(fit['slope'], 3) == 9.470 and round(fit['s'], 3) == 0.140, 'feed line')
check(round((1.6 - fit['intercept']) / fit['slope'], 3) == 0.150, 'feed at 1.6 µm')
regression['feed'] = {'x': feed, 'y': ra, 'fit': fit}

molding = {
    'Melt temperature': [228, 232, 234, 224, 235, 232, 235, 232, 237, 224],
    'Hold pressure': [660, 660, 610, 580, 660, 550, 660, 590, 650, 530],
    'Cooling time': [17.4, 15.1, 15.8, 15.6, 16.0, 18.0, 15.5, 12.9, 16.2, 16.1],
    'Part weight': [24.19, 24.22, 24.04, 23.87, 24.34, 23.82, 24.32, 24.00, 24.35, 23.56],
}
names = list(molding)
matrix = [[line(molding[b], molding[a])['r'] if a != b else 1.0 for b in names] for a in names]
printed = {('Hold pressure', 'Melt temperature'): 0.59, ('Cooling time', 'Melt temperature'): -0.09, ('Cooling time', 'Hold pressure'): -0.06,
           ('Part weight', 'Melt temperature'): 0.76, ('Part weight', 'Hold pressure'): 0.96, ('Part weight', 'Cooling time'): -0.09}
for (a, b), r in printed.items():
    check(round(matrix[names.index(a)][names.index(b)], 2) == r, f'molding r({a}, {b})')
correlation = {'molding': {'columns': molding, 'r': matrix}}

presses = {'Age': [3, 5, 8, 11, 14, 17, 21], 'Downtime': [4.5, 6.0, 5.2, 9.8, 8.1, 14.6, 16.9], 'Output': [120, 210, 180, 95, 160, 60, 140]}
r = line(presses['Age'], presses['Downtime'])['r']
check(round(r, 2) == 0.93, 'presses r(age, downtime)')
correlation['presses'] = {'columns': presses, 'r': r}

# The Norris correlation follows from its certified R² (the slope is positive).
check(close(regression['norris']['fit']['r'], math.sqrt(certified['rsq']), 1e-13), 'Norris r')


# ——— Dotplot ———

def dot_width(values, resolution):
    spread = max(values) - min(values)
    if spread / resolution <= 60 + 1e-9:
        return resolution
    raw = spread / 60
    power = 10 ** math.floor(math.log10(raw))
    for unit in (1, 2, 5, 10):
        if unit * power >= raw * (1 - 1e-9):
            return max(unit * power, resolution)


def dot_bins(values, width):
    counts = {}
    for v in values:
        k = math.floor(v / width + 0.5 + 1e-9)
        counts[k] = counts.get(k, 0) + 1
    keys = sorted(counts)
    return [round(k * width, 10) for k in keys], [counts[k] for k in keys]


cycle = [44, 45, 43, 46, 44, 45, 47, 44, 45, 43, 46, 45, 44, 52, 45, 46, 44, 43, 45, 47, 45, 44, 58, 46, 45]
width = dot_width(cycle, 1)
centers, counts = dot_bins(cycle, width)
check(width == 1 and centers == [43, 44, 45, 46, 47, 52, 58] and counts == [3, 6, 8, 4, 2, 1, 1], 'cycle time stacks')
n, mean, sd = describe(cycle)
check(round(f(mean), 2) == 45.64 and round(f(sd), 2) == 3.15, 'cycle time summary')
# Without the two long cycles: mean 44.83, standard deviation 1.15.
_, mean23, sd23 = describe([v for v in cycle if v < 50])
check(round(f(mean23), 2) == 44.83 and round(f(sd23), 2) == 1.15, 'cycle time without the long cycles')

# A wide range recorded to 0.01: 100 values from 0 to 12.34 need intervals of 0.5 (12.34/60 = 0.206 → 0.5).
rng = np.random.default_rng(11)
wide = np.round(np.concatenate([[0.0, 12.34], rng.uniform(0, 12.34, 98)]), 2).tolist()
width = dot_width(wide, 0.01)
check(width == 0.5, 'wide dotplot width')
centers, counts = dot_bins(wide, width)
dotplot = {'cycle': {'values': cycle, 'width': 1, 'centers': [43, 44, 45, 46, 47, 52, 58], 'counts': [3, 6, 8, 4, 2, 1, 1],
                     'mean': f(mean), 'stdev': f(sd)},
           'wide': {'values': wide, 'width': width, 'centers': centers, 'counts': counts}}

json.dump({
    'versions': {'mpmath': mp.__version__, 'numpy': np.__version__, 'scipy': __import__('scipy').__version__},
    'interval': interval,
    'regression': regression,
    'correlation': correlation,
    'dotplot': dotplot,
}, sys.stdout, indent=1)
print()
