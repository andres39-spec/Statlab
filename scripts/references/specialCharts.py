"""Reference values for the Shewhart charts of P8b, worked out by mpmath at 40 digits.

- Laney P′ and U′ (Laney, Quality Engineering 14, 2002): pᵢ = xᵢ/nᵢ (uᵢ = cᵢ/nᵢ), p̄ = Σx/Σn (or
  given), σ_pᵢ = √(p̄(1 − p̄)/nᵢ) (√(ū/nᵢ)), zᵢ = (pᵢ − p̄)/σ_pᵢ, σ_z = MR̄_z/d2(2) (or given),
  limits p̄ ± 3σ_pᵢσ_z within 0 and 1; tests 1 to 4.
- Z-MR: z = (x − μⱼ)/σⱼ by part (log x for relative to size), μⱼ the part's mean or given, σ from
  the average moving range within runs (consecutive rows of one part) over d2(2): pooled over
  every run (constant, relative), over the part's runs (parts) or for each run (runs), or given;
  the Z chart 0 ± 3 with all eight tests, the MR chart of the z's d2 ± 3d3 with test 1.
- I-MR-R/S: the subgroup means' I chart with σ̂_x̄ = MR̄/d2(2), their MR chart, and the R or S chart
  within on σ_within (Rbar weighted by d2²/d3², Sbar by c4²/(1 − c4²), or the pooled standard
  deviation over c4(d + 1)); σ_between = √max(0, σ̂_x̄² − σ_within²·mean(1/nᵢ)), σ_total.
- Zone: each mean's zone by |x̄ − μ|/(σ/√n) ≤ 1, 2, 3 or beyond, its weight (0, 2, 4, 8), the
  score summed while the points keep to one side, restarted at the point's weight when one
  crosses, a signal at the fourth weight or more, starting again after it if asked.

d2 and d3 come from src/analyses/references/control-charts.json (scripts/references/controlCharts.py,
by adaptive quadrature), c4 from the gamma function.

The published cases are the Learn articles' (abandoned calls, label defects, fill volumes of three
bottle sizes, film rolls, loaves); then seeded cases with every option, missing values, unequal
sizes, values a billion off and near 1e±150.

The output is src/analyses/references/special-charts.json. Run from the repository root:

    python3 scripts/references/specialCharts.py > src/analyses/references/special-charts.json
"""
import json, math, random
from pathlib import Path
from mpmath import mp, mpf, sqrt, gamma, log, fsum

mp.dps = 40
ROOT = Path(__file__).resolve().parents[2]
CONSTANTS = json.loads((ROOT / 'src/analyses/references/control-charts.json').read_text())['constants']


def d2(n):
    return mpf(CONSTANTS[str(n)]['d2']) if n > 2 else 2 / sqrt(mp.pi)


def d3(n):
    return mpf(CONSTANTS[str(n)]['d3']) if n > 2 else sqrt(2 - 4 / mp.pi)


def c4(n):
    n = mpf(n)
    return sqrt(2 / (n - 1)) * gamma(n / 2) / gamma((n - 1) / 2)


def mean(values):
    values = [mpf(v) for v in values]
    return fsum(values) / len(values)


def num(x):
    return None if x is None else float(x)


# ——— The tests for special causes, as statlab-engine's control_charts.rs runs them ———

def special_causes(values, center, sd, chosen):
    z = [None if v is None else (v - c) / s if s != 0 else None for v, c, s in zip(values, center, sd)]
    points = [i for i, v in enumerate(z) if v is not None]
    out = []
    for test, K in chosen:
        hits = []
        for k, i in enumerate(points):
            # Tests 3 and 4 count K steps, so their run spans K + 1 points; 5 and 6 look at K + 1.
            window = K + 1 if test in (3, 4, 5, 6) else K
            last = points[max(0, k + 1 - window):k + 1]
            if test == 1:
                hit = abs(z[i]) > K
            elif test in (5, 6):
                zone = 2 if test == 5 else 1
                hit = any(side * z[i] > zone and sum(1 for j in last if side * z[j] > zone) >= K for side in (1, -1))
            elif len(last) < window:
                hit = False
            else:
                steps = [values[last[m]] - values[last[m - 1]] for m in range(1, len(last))]
                sign = lambda x: (x > 0) - (x < 0)
                if test == 2:
                    hit = all(z[j] > 0 for j in last) or all(z[j] < 0 for j in last)
                elif test == 3:
                    hit = all(s > 0 for s in steps) or all(s < 0 for s in steps)
                elif test == 4:
                    hit = all(s != 0 for s in steps) and all(sign(steps[m]) == -sign(steps[m - 1]) for m in range(1, len(steps)))
                elif test == 7:
                    hit = all(abs(z[j]) < 1 for j in last)
                else:
                    hit = all(abs(z[j]) > 1 for j in last)
            if hit:
                hits.append(i)
        out.append({'test': test, 'points': hits})
    return out


def panel(name, values, center, sd, chosen, lower=None, upper=None):
    lo = [None if v is None else c - 3 * s for v, c, s in zip(values, center, sd)]
    hi = [None if v is None else c + 3 * s for v, c, s in zip(values, center, sd)]
    if lower is not None:
        lo = [None if x is None else max(x, lower) for x in lo]
    if upper is not None:
        hi = [None if x is None else min(x, upper) for x in hi]
    return {
        'name': name,
        'values': [num(v) for v in values],
        'center': [None if v is None else num(c) for v, c in zip(values, center)],
        'lower': [num(x) for x in lo],
        'upper': [num(x) for x in hi],
        'tests': special_causes(values, center, sd, chosen),
    }


def up_to(tests, most):
    return [t for t in tests if t[0] <= most]


# ——— The charts ———

def laney(inp):
    prop = inp['chart'] == 'laney-p'
    counts, sizes = inp['counts'], inp['sizes']
    count = len(counts)
    usable = [counts[i] is not None and sizes[i] is not None for i in range(count)]
    present = [i for i in range(count) if usable[i]]
    if inp.get('mean') is not None:
        rate, given = mpf(inp['mean']), True
    else:
        rate, given = fsum(mpf(counts[i]) for i in present) / fsum(mpf(sizes[i]) for i in present), False
    values, binom, z = [None] * count, [None] * count, [None] * count
    for i in present:
        values[i] = mpf(counts[i]) / sizes[i]
        binom[i] = sqrt(rate * (1 - rate) / sizes[i]) if prop else sqrt(rate / sizes[i])
        z[i] = (values[i] - rate) / binom[i]
    ranges = [abs(z[i] - z[i - 1]) for i in range(1, count) if usable[i] and usable[i - 1]]
    average = mean(ranges) if ranges else None
    if inp.get('sigma') is not None:
        sz, sz_given = mpf(inp['sigma']), True
    else:
        sz, sz_given = average / d2(2), False
    sd = [None if b is None else b * sz for b in binom]
    p = panel('p' if prop else 'u', values, [rate] * count, sd, up_to(inp.get('tests', []), 4), lower=0, upper=1 if prop else None)
    return {'chart': inp['chart'], 'points': count, 'plotted': len(present), 'observed': len(present), 'missing': count - len(present),
            'panels': [p], 'rate': num(rate), 'rateGiven': given, 'sigmaZ': num(sz), 'sigmaZGiven': sz_given,
            'averageMovingRange': num(average), 'zScores': [num(v) for v in z]}


def runs_of(parts):
    runs, previous = [], None
    for i, part in enumerate(parts):
        if part is None:
            previous = None
            continue
        if runs and runs[-1][0] == part and previous == i - 1:
            runs[-1][1].append(i)
        else:
            runs.append((part, [i]))
        previous = i
    return runs


def known_for(rows, known):
    if known is None:
        return None
    found = [known[i] for i in rows if known[i] is not None]
    return found[0] if found else None


def z_mr(inp):
    values, parts = inp['values'], inp['parts']
    count = len(values)
    by = inp.get('sigmaBy', 'constant')
    relative = by == 'relative'
    y = [None] * count
    for i in range(count):
        if values[i] is not None and parts[i] is not None:
            y[i] = log(mpf(values[i])) if relative else mpf(values[i])
    present = [i for i in range(count) if y[i] is not None]
    runs = runs_of(parts)
    part_rows = []
    for part, rows in runs:
        found = [pr for pr in part_rows if pr[0] == part]
        if found:
            found[0][1].extend(rows)
        else:
            part_rows.append((part, list(rows)))
    run_ranges = [[abs(y[b] - y[a]) for a, b in zip(rows, rows[1:]) if y[a] is not None and y[b] is not None] for _, rows in runs]
    all_ranges = [r for rr in run_ranges for r in rr]
    constant = mean(all_ranges) / d2(2) if all_ranges else None
    z, groups = [None] * count, []

    def mean_of(part, rows):
        m = known_for(rows, inp.get('knownMeans'))
        if m is not None:
            return mpf(m), True
        return mean([y[i] for i in rows if y[i] is not None]), False

    def given_sigma(rows):
        s = known_for(rows, inp.get('knownSigmas'))
        return None if s is None else mpf(s)

    def standardize(rows, m, s):
        for i in rows:
            if y[i] is not None:
                z[i] = (y[i] - m) / s

    if by == 'runs':
        for (part, rows), rr in zip(runs, run_ranges):
            if all(y[i] is None for i in rows):
                continue
            all_rows = [pr for pr in part_rows if pr[0] == part][0][1]
            m, mg = mean_of(part, all_rows)
            s = given_sigma(all_rows)
            sg = s is not None
            if s is None:
                s = mean(rr) / d2(2)
            standardize(rows, m, s)
            groups.append({'part': part, 'first': rows[0], 'last': rows[-1], 'n': sum(1 for i in rows if y[i] is not None),
                           'mean': num(m), 'sigma': num(s), 'meanGiven': mg, 'sigmaGiven': sg})
    else:
        for part, rows in part_rows:
            n = sum(1 for i in rows if y[i] is not None)
            if n == 0:
                continue
            m, mg = mean_of(part, rows)
            s = given_sigma(rows)
            sg = s is not None
            if s is None:
                if by == 'parts':
                    rr = [r for (name, _), ranges in zip(runs, run_ranges) if name == part for r in ranges]
                    s = mean(rr) / d2(2)
                else:
                    s = constant
            standardize(rows, m, s)
            groups.append({'part': part, 'first': rows[0], 'last': rows[-1], 'n': n, 'mean': num(m), 'sigma': num(s),
                           'meanGiven': mg, 'sigmaGiven': sg})
    mr = [None] * count
    for i in range(1, count):
        if z[i] is not None and z[i - 1] is not None:
            mr[i] = abs(z[i] - z[i - 1])
    tests = inp.get('tests', [])
    return {'chart': 'z-mr', 'points': count, 'plotted': len(present), 'observed': len(present), 'missing': count - len(present),
            'panels': [panel('z', z, [mpf(0)] * count, [mpf(1)] * count, tests),
                       panel('mr', mr, [d2(2)] * count, [d3(2)] * count, up_to(tests, 1), lower=0)],
            'groups': groups, 'runs': len(runs)}


def within_sigma(groups, method):
    groups = [g for g in groups if len(g) >= 2]
    if method == 'rbar':
        w = [d2(len(g)) ** 2 / d3(len(g)) ** 2 for g in groups]
        return fsum(wi * (max(g) - min(g)) / d2(len(g)) for wi, g in zip(w, groups)) / fsum(w)
    if method == 'sbar':
        h = [c4(len(g)) ** 2 / (1 - c4(len(g)) ** 2) for g in groups]
        return fsum(hi * sd(g) / c4(len(g)) for hi, g in zip(h, groups)) / fsum(h)
    dof = sum(len(g) - 1 for g in groups)
    total = fsum(fsum((x - mean(g)) ** 2 for x in g) for g in groups)
    return sqrt(total / dof) / c4(dof + 1)


def sd(g):
    m = mean(g)
    return sqrt(fsum((x - m) ** 2 for x in g) / (len(g) - 1))


def groups_of(inp):
    groups = [[mpf(v) for v in g if v is not None] for g in inp['subgroups']]
    total = sum(len(g) for g in inp['subgroups'])
    observed = sum(len(g) for g in groups)
    return groups, observed, total - observed


def between_within(inp):
    groups, observed, missing = groups_of(inp)
    count = len(groups)
    within = inp.get('within', 'r')
    method = inp.get('sigmaMethod') or ('sbar' if within == 's' else 'rbar')
    present = [i for i in range(count) if groups[i]]
    means = [mean(g) if g else None for g in groups]
    grand = mean([means[i] for i in present])
    mr = [None] * count
    for i in range(1, count):
        if means[i] is not None and means[i - 1] is not None:
            mr[i] = abs(means[i] - means[i - 1])
    average = mean([r for r in mr if r is not None])
    sm = average / d2(2)
    sw = within_sigma(groups, method)
    inverse = mean([mpf(1) / len(groups[i]) for i in present])
    between = sqrt(max(mpf(0), sm ** 2 - sw ** 2 * inverse))
    total = sqrt(between ** 2 + sw ** 2)
    w, center, spread = [None] * count, [None] * count, [None] * count
    for i, g in enumerate(groups):
        n = len(g)
        if n < 2:
            continue
        if within == 'r':
            w[i], center[i], spread[i] = max(g) - min(g), d2(n) * sw, d3(n) * sw
        else:
            w[i], center[i], spread[i] = sd(g), c4(n) * sw, sw * sqrt(1 - c4(n) ** 2)
    tests = inp.get('tests', [])
    return {'chart': 'i-mr-r-s', 'points': count, 'plotted': len(present), 'observed': observed, 'missing': missing,
            'panels': [panel('i', means, [grand] * count, [sm] * count, tests),
                       panel('mr', mr, [d2(2) * sm] * count, [d3(2) * sm] * count, up_to(tests, 1), lower=0),
                       panel(within, w, center, spread, up_to(tests, 4), lower=0)],
            'mean': num(grand), 'sigmaMeans': num(sm), 'averageMovingRange': num(average), 'sigmaWithin': num(sw),
            'sigmaBetween': num(between), 'sigmaTotal': num(total), 'sizes': [len(g) for g in groups]}


def zone(inp):
    groups, observed, missing = groups_of(inp)
    count = len(groups)
    weights = [mpf(w) for w in inp.get('weights') or [0, 2, 4, 8]]
    reset = inp.get('reset', True)
    sizes = [len(g) for g in groups]
    present = [i for i in range(count) if sizes[i]]
    individuals = all(n <= 1 for n in sizes)
    if inp.get('mean') is not None:
        mu, mg = mpf(inp['mean']), True
    else:
        mu, mg = mean([x for g in groups for x in g]), False
    if inp.get('sigma') is not None:
        sigma, sg = mpf(inp['sigma']), True
    elif individuals:
        ranges = [abs(groups[i][0] - groups[i - 1][0]) for i in range(1, count) if sizes[i] == 1 and sizes[i - 1] == 1]
        sigma, sg = mean(ranges) / d2(2), False
    else:
        sigma, sg = within_sigma(groups, inp.get('sigmaMethod') or 'pooled'), False
    means = [mean(g) if g else None for g in groups]
    zones, sides, scores, signals = [None] * count, [None] * count, [None] * count, []
    score, side, fresh = mpf(0), 0, True
    for i in present:
        z = (means[i] - mu) / (sigma / sqrt(sizes[i]))
        d = abs(z)
        zn = 1 if d <= 1 else 2 if d <= 2 else 3 if d <= 3 else 4
        here = (z > 0) - (z < 0)
        w = weights[zn - 1]
        if fresh or (here != 0 and side != 0 and here != side):
            score = w
        else:
            score += w
        fresh = False
        if here != 0:
            side = here
        zones[i], sides[i], scores[i] = zn, here, num(score)
        if score >= weights[3]:
            signals.append(i)
            if reset:
                fresh, side = True, 0
    sd_ = [sigma / sqrt(n) if n else None for n in sizes]
    xbar = panel('xbar', means, [mu] * count, sd_, [])
    score_panel = {'name': 'score', 'values': scores, 'center': [None if s is None else 0.0 for s in scores],
                   'lower': [None] * count, 'upper': [None if s is None else num(weights[3]) for s in scores], 'tests': []}
    return {'chart': 'zone', 'points': count, 'plotted': len(present), 'observed': observed, 'missing': missing,
            'panels': [xbar, score_panel], 'mean': num(mu), 'meanGiven': mg, 'sigma': num(sigma), 'sigmaGiven': sg,
            'sizes': sizes, 'zones': zones, 'sides': sides, 'scores': scores, 'signals': signals,
            'weights': [num(w) for w in weights]}


def chart(inp):
    return {'laney-p': laney, 'laney-u': laney, 'z-mr': z_mr, 'i-mr-r-s': between_within, 'zone': zone}[inp['chart']](inp)


ALL_TESTS = [[1, 3], [2, 9], [3, 6], [4, 14], [5, 2], [6, 4], [7, 15], [8, 8]]
CASES = []


def case(name, inp):
    CASES.append({'name': name, 'input': inp, 'output': chart(inp)})
    return CASES[-1]['output']


# ——— The Learn articles' examples ———

CALLS = [1950, 3088, 3044, 1900, 3182, 3093, 2248, 1850, 2659, 1922, 3012, 1976, 2010, 2469, 2785, 2325, 2832, 1944, 2651, 2670]
ABANDONED = [99, 145, 189, 110, 194, 194, 144, 137, 175, 83, 203, 99, 144, 171, 302, 181, 128, 88, 176, 184]
out = case('Abandoned calls, Laney P′ (the Learn article)', {'chart': 'laney-p', 'counts': ABANDONED, 'sizes': CALLS, 'tests': ALL_TESTS[:4]})
assert round(out['sigmaZ'], 3) == 2.497 and out['panels'][0]['tests'][0]['points'] == [14]
BOTTLES = [61, 55, 55, 58, 44, 46, 43, 39, 49, 52, 62, 41, 62, 55, 49, 46, 55, 49, 44, 62]
LABELS = [144, 211, 173, 127, 135, 160, 140, 139, 161, 212, 222, 239, 142, 118, 129, 126, 188, 125, 125, 162]
out = case('Label defects, Laney U′ (the Learn article)', {'chart': 'laney-u', 'counts': LABELS, 'sizes': BOTTLES, 'tests': ALL_TESTS[:4]})
assert round(out['sigmaZ'], 2) == 2.79 and round(out['panels'][0]['upper'][11], 2) == 5.39
VOLUMES = [1005.6, 1006.7, 1003.5, 1002.7, 1000.0, 1007.4, 252.0, 252.2, 251.2, 253.2, 252.9, 251.9, 251.4, 504.5, 503.8, 505.1, 504.1,
           506.0, 504.5, 1007.4, 1012.1, 1006.4, 1004.3, 1009.2]
BOTTLE = ['1 L'] * 6 + ['250 mL'] * 7 + ['500 mL'] * 6 + ['1 L'] * 5
MU = {'1 L': 1005.0, '250 mL': 252.0, '500 mL': 503.0}
SD = {'1 L': 2.5, '250 mL': 1.0, '500 mL': 1.6}
out = case('Fill volumes with known means and σ, Z-MR (the Learn article)',
           {'chart': 'z-mr', 'values': VOLUMES, 'parts': BOTTLE, 'knownMeans': [MU[b] for b in BOTTLE],
            'knownSigmas': [SD[b] for b in BOTTLE], 'tests': ALL_TESTS})
assert out['panels'][0]['tests'][1]['points'] == [21]
for by in ['constant', 'relative', 'parts', 'runs']:
    case(f'Fill volumes, σ {by}', {'chart': 'z-mr', 'values': VOLUMES, 'parts': BOTTLE, 'sigmaBy': by, 'tests': ALL_TESTS})
ROLL_MEANS = [49.3, 49.0, 51.92, 50.8, 47.92, 50.14, 49.04, 50.3, 48.6, 49.98, 50.72, 51.18, 50.6, 50.06, 47.92, 53.1, 48.12, 51.46, 49.74, 48.76]
ROLL_RANGES = [2.2, 2.9, 2.5, 2.0, 1.7, 2.7, 1.4, 2.6, 1.0, 2.5, 3.2, 3.0, 3.5, 2.5, 2.5, 1.1, 1.2, 2.8, 0.8, 2.9]
ROLLS = [[round(m - r / 2, 10), round(m + r / 2, 10), m, m, m] for m, r in zip(ROLL_MEANS, ROLL_RANGES)]
out = case('Film rolls, I-MR-R (the Learn article)', {'chart': 'i-mr-r-s', 'subgroups': ROLLS, 'tests': ALL_TESTS})
assert round(out['sigmaMeans'], 3) == 1.658 and round(out['sigmaBetween'], 3) == 1.600
case('Film rolls, I-MR-S, σ pooled', {'chart': 'i-mr-r-s', 'subgroups': ROLLS, 'within': 's', 'sigmaMethod': 'pooled', 'tests': ALL_TESTS})
LOAVES = [501.25, 501.75, 500.5, 499.0, 499.25, 501.0, 498.0, 500.5, 499.5, 505.25, 498.25, 503.5, 499.0, 496.5, 509.25, 503.25, 503.5,
          503.25, 505.75, 506.25]
LOAF_GROUPS = [[m - 6, m + 6, m, m] for m in LOAVES]
out = case('Loaves, zone chart by Rbar (the Learn article)', {'chart': 'zone', 'subgroups': LOAF_GROUPS, 'sigmaMethod': 'rbar'})
assert out['signals'] == [19] and out['scores'][14] == 4
case('Loaves, zone chart, σ pooled, no reset, weights 1, 2, 4, 8', {'chart': 'zone', 'subgroups': LOAF_GROUPS, 'reset': False, 'weights': [1, 2, 4, 8]})

# ——— Seeded cases ———

rng = random.Random(81)


def gauss(mu, sd, digits=2):
    return round(rng.gauss(mu, sd), digits)


# Laney: large samples with a wandering rate, a given p̄ and σ_z, missing rows, a U′ with sizes in thousands.
sizes = [rng.randint(800, 1500) for _ in range(30)]
counts = [int(round(n * min(0.2, max(0.01, rng.gauss(0.06, 0.012))))) for n in sizes]
case('Laney P′, a wandering rate', {'chart': 'laney-p', 'counts': counts, 'sizes': sizes, 'tests': ALL_TESTS[:4]})
case('Laney P′, given p̄ and σ_z', {'chart': 'laney-p', 'counts': counts, 'sizes': sizes, 'mean': 0.05, 'sigma': 1.7, 'tests': ALL_TESTS[:4]})
gappy = list(counts)
gappy[4] = None
gappy[17] = None
case('Laney P′, missing counts', {'chart': 'laney-p', 'counts': gappy, 'sizes': sizes, 'tests': ALL_TESTS[:4]})
small = [rng.randint(20, 40) for _ in range(25)]
case('Laney P′ with small samples (σ_z near 1)', {'chart': 'laney-p', 'counts': [sum(rng.random() < 0.1 for _ in range(n)) for n in small],
                                                   'sizes': small, 'tests': ALL_TESTS[:4]})
units = [round(rng.uniform(1.5, 4.0), 3) for _ in range(30)]
defects = [int(round(u * max(0.5, rng.gauss(12, 3)))) for u in units]
case('Laney U′, a wandering rate', {'chart': 'laney-u', 'counts': defects, 'sizes': units, 'tests': ALL_TESTS[:4]})
case('Laney U′, a given rate', {'chart': 'laney-u', 'counts': defects, 'sizes': units, 'mean': 11.0, 'tests': ALL_TESTS[:4]})

# Z-MR: four parts in runs that come back, a gap, a run of one, values a billion off.
parts, values = [], []
for part, mu, sd_, length in [('A', 20, 0.4, 6), ('B', 55, 1.1, 5), ('A', 20, 0.4, 4), ('C', 8, 0.2, 7), ('B', 55, 1.1, 6),
                              ('D', 120, 2.4, 5), ('A', 20.6, 0.4, 5)]:
    for _ in range(length):
        parts.append(part)
        values.append(gauss(mu, sd_, 3))
gap_values = list(values)
gap_values[8] = None
gap_parts = list(parts)
gap_parts[18] = None
for by in ['constant', 'relative', 'parts', 'runs']:
    case(f'Four parts in runs, σ {by}', {'chart': 'z-mr', 'values': values, 'parts': parts, 'sigmaBy': by, 'tests': ALL_TESTS})
    case(f'Four parts with a missing value and a missing part, σ {by}',
         {'chart': 'z-mr', 'values': gap_values, 'parts': gap_parts, 'sigmaBy': by, 'tests': ALL_TESTS[:2]})
known_means = [{'A': 20.0, 'B': 55.0, 'C': 8.0, 'D': None}[p] for p in parts]
case('Four parts, two known means and parts by parts', {'chart': 'z-mr', 'values': values, 'parts': parts, 'sigmaBy': 'parts',
                                                       'knownMeans': known_means, 'tests': ALL_TESTS})
case('Four parts, values a billion off', {'chart': 'z-mr', 'values': [v + 1e9 for v in values], 'parts': parts, 'sigmaBy': 'parts', 'tests': ALL_TESTS})

# I-MR-R/S: unequal sizes, a missing subgroup, both within charts and all three estimates.
bw = [[gauss(30 + rng.gauss(0, 0.8), 0.5) for _ in range(rng.choice([3, 4, 5]))] for _ in range(24)]
bw[9] = []
bw[15][0] = None
for within in ['r', 's']:
    for method in ['rbar', 'sbar', 'pooled']:
        case(f'Unequal subgroups, I-MR-{within.upper()}, σ by {method}', {'chart': 'i-mr-r-s', 'subgroups': bw, 'within': within,
                                                                          'sigmaMethod': method, 'tests': ALL_TESTS})
calm = [[gauss(30, 0.5) for _ in range(5)] for _ in range(20)]
case('No variation between subgroups beyond the within (σ_between 0)', {'chart': 'i-mr-r-s', 'subgroups': calm, 'tests': ALL_TESTS})
case('Subgroups a billion off', {'chart': 'i-mr-r-s', 'subgroups': [[v + 1e9 for v in g] for g in calm], 'tests': ALL_TESTS})
for scale in (1e150, 1e-150):
    case(f'Subgroups near {scale:g}', {'chart': 'i-mr-r-s', 'subgroups': [[v * scale for v in g] for g in calm], 'tests': ALL_TESTS})

# Zone: a shift, individual values, unequal sizes, a given μ and σ, a point on the center line.
shifted = [[gauss(50 + (1.2 if i >= 14 else 0), 2) for _ in range(4)] for i in range(30)]
case('A shift, zone chart, σ pooled', {'chart': 'zone', 'subgroups': shifted})
case('A shift, zone chart, σ by Sbar, no reset', {'chart': 'zone', 'subgroups': shifted, 'sigmaMethod': 'sbar', 'reset': False})
case('Individual values, zone chart', {'chart': 'zone', 'subgroups': [[gauss(10 + (0.8 if i > 20 else 0), 1)] for i in range(40)]})
case('Unequal sizes and a gap, zone chart', {'chart': 'zone', 'subgroups': [g[:2 + i % 3] if i != 7 else [] for i, g in enumerate(shifted)]})
case('A given μ and σ with a point on the center line', {'chart': 'zone', 'subgroups': [[50.0]] + [[gauss(50, 2)] for _ in range(19)],
                                                        'mean': 50, 'sigma': 2, 'weights': [0, 1, 3, 6]})
for scale in (1e150, 1e-150):
    case(f'Zone chart near {scale:g}', {'chart': 'zone', 'subgroups': [[v * scale for v in g] for g in shifted]})

print(json.dumps({'cases': CASES}, indent=1, ensure_ascii=False))
