"""
Reference values for StatLab's Stat › DOE › Factorial design › Analyze split-plot design
(crates/statlab-engine/src/split_plot.rs), worked out from the analysis of Montgomery's Design and
Analysis of Experiments (8th ed., section 14.4), independently of the engine:

- The engine fits every run at once and then splits its residuals. Here the two strata are two
  regressions in exact fractions, apart: the whole plots' means on the blocks and the terms that
  stay the same within every whole plot, one row a whole plot, and each run's departure from its
  whole plot's mean on the terms that add up to 0 within each. A term's sum of squares is what the
  error of its stratum gains when the regression is worked again without it.
- A factor of two levels is coded -1 and +1, one of k levels by k - 1 columns of 1 at a level, -1
  at the last and 0 elsewhere, the blocks likewise (two blocks by +1 and -1).
- The whole plots' error is m times the sum of the squared residual means, on W less the columns
  kept (W whole plots of m runs), and the subplots' error on N - W less theirs. The variance of the
  whole plots is (MS_WP - MS_SP)/m, 0 when negative.
- R2 of the whole plots leaves the blocks' own sum of squares (adjusted for the terms) out of the
  total between them.
- p-values, Lenth's method, the effects' scores and the uncoded equations are factorial.py's own.

The published check: the tensile strength of paper by the pulp's preparation, hard to change, and
the cooking temperature, in three replicates (Montgomery, 8th ed., section 14.4). His analysis
keeps the replicates' interaction with temperature (20.67 on 6 degrees of freedom) apart from the
subplots' error (50.83 on 12), and StatLab, as common quality software does by default, pools the
two on 18: the sums of squares of the preparation (128.39), the whole plots' error (36.28), the
temperature (434.08) and their interaction (75.17) are his. His F of temperature is against the
replicates by temperature, StatLab's against the pooled error. statsmodels' mixedlm, by
restricted maximum likelihood, which gives the exact analysis when a design is balanced and no
component is negative, checks the variance components and the standard errors.

The output is src/analyses/references/split-plot.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/splitPlot.py > src/analyses/references/split-plot.json
"""
import itertools, json, math, os, random, sys, warnings
from fractions import Fraction
import mpmath as mp
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, end):
    """The functions of another reference script, without its cases."""
    source = open(os.path.join(HERE, name), encoding='utf-8').read().split(end)[0]
    space = {'__name__': name}
    exec(compile(source, name, 'exec'), space)
    return space


F = load('factorial.py', '\ndef case(')
number, t_sf, f_sf, t_isf, normal_inv, median = (F[name] for name in ('number', 't_sf', 'f_sf', 't_isf', 'normal_inv', 'median'))
mp.mp.dps = 50
ROUNDING = Fraction((8 * 2 ** -52) ** 2)
TIED = 1e-12
CASES = []


def big(q):
    return mp.mpf(q.numerator) / mp.mpf(q.denominator)


def regress(X, y):
    """Least squares in exact fractions by Gauss and Jordan on the normal equations: the columns
    kept (an exactly dependent one is left out), their coefficients, (X'X)^-1 and the residuals."""
    size = len(X)
    keep, rows = [], []
    gram = [[sum(a * b for a, b in zip(u, v)) for v in X] + [sum(a * b for a, b in zip(u, y))] for u in X]
    # Each kept column's pivot, on the matrix as reduced by those before it.
    reduced = [list(row) for row in gram]
    for j in range(size):
        if reduced[j][j] == 0:
            continue
        keep.append(j)
        for i in range(size):
            if i != j and i not in keep and reduced[i][j] != 0:
                factor = reduced[i][j] / reduced[j][j]
                reduced[i] = [a - factor * b for a, b in zip(reduced[i], reduced[j])]
    p = len(keep)
    system = [[gram[a][b] for b in keep] + [Fraction(int(i == h)) for h in range(p)] + [gram[a][size]] for i, a in enumerate(keep)]
    for col in range(p):
        pivot = next(r for r in range(col, p) if system[r][col] != 0)
        system[col], system[pivot] = system[pivot], system[col]
        lead = system[col][col]
        system[col] = [v / lead for v in system[col]]
        for r in range(p):
            if r != col and system[r][col] != 0:
                factor = system[r][col]
                system[r] = [a - factor * b for a, b in zip(system[r], system[col])]
    b = [system[i][-1] for i in range(p)]
    inverse = [system[i][p:2 * p] for i in range(p)]
    residual = [v - sum(b[i] * X[keep[i]][r] for i in range(p)) for r, v in enumerate(y)]
    return keep, b, inverse, residual


def analyze(inp):
    y = [Fraction(v) for v in inp['y']]
    n, factors, plots, terms = len(y), inp['factors'], inp['plots'], inp['terms']
    blocks, alpha = inp.get('blocks'), inp.get('alpha', 0.05)
    W, nb = max(plots) + 1, max(blocks) + 1 if blocks else 1
    members = [[i for i in range(n) if plots[i] == w] for w in range(W)]
    m = len(members[0])
    assert all(len(own) == m for own in members)

    def coded(count, level, code):
        if count == 2:
            return 2 * code - 1
        return 1 if code == level else -1 if code == count - 1 else 0

    columns = [{'term': None, 'block': None, 'levels': [], 'values': [1] * n}]
    for b in range(nb - 1):
        columns.append({'term': None, 'block': b, 'levels': [], 'values': [1 if c == b else -1 if c == nb - 1 else 0 for c in blocks]})
    for t, term in enumerate(terms):
        for levels in itertools.product(*[range(factors[f]['levels'] - 1) for f in term]):
            values = [math.prod(coded(factors[f]['levels'], level, factors[f]['codes'][i]) for f, level in zip(term, levels)) for i in range(n)]
            columns.append({'term': t, 'block': None, 'levels': list(levels), 'values': values})
    for column in columns:
        column['whole'] = all(len({column['values'][i] for i in own}) == 1 for own in members)
        assert column['whole'] or all(sum(column['values'][i] for i in own) == 0 for own in members)

    plot_mean = [sum(y[i] for i in own) / m for own in members]
    mean = sum(y) / n
    within = [y[i] - plot_mean[plots[i]] for i in range(n)]
    between = m * sum((v - mean) ** 2 for v in plot_mean)
    inside = sum(v * v for v in within)
    total = between + inside

    # The two regressions, by the columns' places.
    def stratum(whole, without=()):
        among = fits[whole]['places'] if without else range(len(columns))
        places = [j for j in among if columns[j]['whole'] == whole and j not in without]
        if whole:
            X = [[Fraction(columns[j]['values'][own[0]]) for own in members] for j in places]
            data, share = plot_mean, m
        else:
            X = [[Fraction(v) for v in columns[j]['values']] for j in places]
            data, share = within, 1
        keep, b, inverse, residual = regress(X, data)
        return {'places': [places[i] for i in keep], 'b': b, 'inverse': [[v / share for v in row] for row in inverse],
                'residual': residual, 'sse': share * sum(v * v for v in residual)}

    fits = {whole: stratum(whole) for whole in (True, False)}
    df = {True: W - len(fits[True]['places']), False: n - W - len(fits[False]['places'])}
    sse = {w: Fraction(0) if fits[w]['sse'] <= ROUNDING * total or df[w] == 0 else fits[w]['sse'] for w in fits}
    ms = {w: sse[w] / df[w] if df[w] > 0 else None for w in fits}

    coefficients = []
    for j, column in enumerate(columns):
        w = column['whole']
        if j not in fits[w]['places']:
            continue
        a = fits[w]['places'].index(j)
        b = fits[w]['b'][a]
        se = mp.sqrt(big(ms[w] * fits[w]['inverse'][a][a])) if ms[w] is not None else None
        t = big(b) / se if se else None
        two = column['term'] is not None and all(factors[f]['levels'] == 2 for f in terms[column['term']])
        coefficients.append({
            'term': column['term'], 'block': column['block'], 'levels': column['levels'], 'whole': w,
            'effect': number(big(2 * b)) if two else None, 'coefficient': number(big(b)), 'se': number(se), 't': number(t),
            'p': None if t is None else number(2 * t_sf(abs(t), df[w])),
        })

    def kept(t):
        return [j for w in fits for j in fits[w]['places'] if columns[j]['term'] == t]

    def line(own, w):
        rest = stratum(w, own)
        extra = rest['sse'] - fits[w]['sse']
        square = extra / len(own)
        f = big(square / ms[w]) if ms[w] else None
        return {'df': len(own), 'ss': number(big(extra)), 'ms': number(big(square)), 'f': number(f),
                'p': None if f is None else number(f_sf(f, len(own), df[w]))}, extra

    model = [t for t in range(len(terms)) if kept(t)]
    whole_of = {t: all(columns[j]['whole'] for j in kept(t)) for t in model}
    anova, block_ss = [], Fraction(0)
    own = [j for j in fits[True]['places'] if columns[j]['block'] is not None]
    if own:
        entry, block_ss = line(own, True)
        anova.append({'kind': 'blocks', 'term': None, 'whole': True, **entry})
    for w, kind in ((True, 'wholePlotError'), (False, 'subplotError')):
        for t in model:
            if whole_of[t] == w:
                anova.append({'kind': 'term', 'term': t, 'whole': w, **line(kept(t), w)[0]})
        anova.append({'kind': kind, 'term': None, 'whole': w, 'df': df[w], 'ss': number(big(sse[w])),
                      'ms': None if ms[w] is None else number(big(ms[w])), 'f': None, 'p': None})
    anova.append({'kind': 'total', 'term': None, 'whole': False, 'df': n - 1, 'ss': number(big(total)), 'ms': None, 'f': None, 'p': None})

    raw = (ms[True] - ms[False]) / m if ms[True] is not None and ms[False] is not None else None
    clipped = None if raw is None else max(raw, Fraction(0))
    left = between - block_ss

    means = []
    for j, factor in enumerate(factors):
        for level in range(factor['levels']):
            own = [y[i] for i in range(n) if factor['codes'][i] == level]
            means.append({'factor': j, 'level': level, 'n': len(own), 'mean': number(big(sum(own) / len(own)))})

    # The effects of each stratum, their scores and their judgment.
    def rank(values, i):
        v = values[i]
        return sum((j < i) if abs(w - v) <= TIED * max(abs(w), abs(v)) else w < v for j, w in enumerate(values))

    all_two = all(factor['levels'] == 2 for factor in factors)
    strata = []
    for w in (True, False):
        own = [c for c in coefficients if c['whole'] == w and c['term'] is not None]
        if not all_two or not own:
            continue
        judged = df[w] > 0 and ms[w] > 0
        count, lenth = len(own), None
        if not judged and count >= 3:
            absolute = [abs(mp.mpf(c['effect'])) for c in own]
            s0 = mp.mpf('1.5') * median(absolute)
            small = [v for v in absolute if v < mp.mpf('2.5') * s0]
            pse, ldf = mp.mpf('1.5') * median(small or absolute), mp.mpf(count) / 3
            gamma = (1 + (1 - mp.mpf(alpha)) ** (mp.mpf(1) / count)) / 2
            lenth = {'pse': number(pse), 'me': number(t_isf(mp.mpf(alpha) / 2, ldf) * pse), 'sme': number(t_isf(1 - gamma, ldf) * pse), 'df': number(ldf)}
        plotted = [c['t'] if judged else c['effect'] for c in own]
        sizes = [abs(v) for v in plotted]
        half = mp.mpf('0.5')
        strata.append({
            'whole': w,
            'effects': [{
                'term': c['term'], 'effect': c['effect'], 'standardized': c['t'] if judged else None,
                'normalScore': number(normal_inv((rank(plotted, i) + half) / count)),
                'halfNormalScore': number(normal_inv(half + half * (rank(sizes, i) + half) / count)),
                'significant': c['p'] < alpha if judged else lenth is not None and abs(c['effect']) > lenth['me'],
            } for i, c in enumerate(own)],
            'critical': number(t_isf(mp.mpf(alpha) / 2, df[w])) if judged else None, 'lenth': lenth,
        })

    equations = []
    if all_two:
        ranges = [factor.get('range') for factor in factors]
        k = len(factors)
        text = [f for f in range(k) if ranges[f] is None]
        for combo in range(1 << len(text)):
            levels = [1 if combo >> bit & 1 else -1 for bit in range(len(text))]
            sums = {(): mp.mpf(0)}
            for c in coefficients:
                if c['block'] is not None:
                    continue
                sign, numeric = 1, []
                for f in (terms[c['term']] if c['term'] is not None else []):
                    if ranges[f] is None:
                        sign *= levels[text.index(f)]
                    else:
                        lo, hi = map(mp.mpf, ranges[f])
                        numeric.append((f, (lo + hi) / 2, (hi - lo) / 2))
                for subset in range(1 << len(numeric)):
                    value, chosen = sign * mp.mpf(c['coefficient']), []
                    for bit, (f, mid, half_) in enumerate(numeric):
                        if subset >> bit & 1:
                            value /= half_
                            chosen.append(f)
                        else:
                            value *= -mid / half_
                    sums[tuple(chosen)] = sums.get(tuple(chosen), mp.mpf(0)) + value
            ordered = sorted(sums.items(), key=lambda kv: (len(kv[0]), list(kv[0])))
            equations.append({'levels': levels, 'terms': [{'factors': list(f), 'coefficient': number(v)} for f, v in ordered]})

    def share(i, w):
        x = [columns[j]['values'][i] for j in fits[w]['places']]
        return sum(x[a] * fits[w]['inverse'][a][b] * x[b] for a in range(len(x)) for b in range(len(x)) if x[a] and x[b])

    def over(residual, square, rest):
        return number(big(residual) / mp.sqrt(big(square * rest))) if square and rest > 0 else None

    residual_plot, residual_run = fits[True]['residual'], fits[False]['residual']
    plot_out = [{
        'mean': number(big(plot_mean[w])), 'fit': number(big(plot_mean[w] - residual_plot[w])), 'residual': number(big(residual_plot[w])),
        'standardized': over(residual_plot[w], ms[True] / m if ms[True] else None, 1 - m * share(own[0], True)),
    } for w, own in enumerate(members)]
    standardized = [over(residual_run[i], ms[False], 1 - Fraction(1, m) - share(i, False)) for i in range(n)]
    rows = inp.get('rows') or [i + 1 for i in range(n)]
    fitted = [number(big(y[i] - residual_run[i])) for i in range(n)]
    residuals = [number(big(v)) for v in residual_run]
    return {
        'n': n, 'wholePlots': W, 'plotRuns': m, 'blocks': nb, 'model': model, 'whole': [whole_of[t] for t in model],
        'aliased': [t for t in range(len(terms)) if not kept(t)], 'coefficients': coefficients, 'anova': anova,
        's': None if ms[False] is None else number(mp.sqrt(big(ms[False]))), 'sWhole': None if clipped is None else number(mp.sqrt(big(clipped))),
        'variance': None if ms[False] is None else number(big(ms[False])), 'varianceWhole': None if clipped is None else number(big(clipped)),
        'varianceWholeRaw': None if raw is None else number(big(raw)),
        'rSquared': number(big(1 - (sse[True] + sse[False]) / total)) if total else None,
        'rSquaredWhole': number(big(1 - sse[True] / left)) if df[True] > 0 and total and left > ROUNDING * total else None,
        'rSquaredSub': number(big(1 - sse[False] / inside)) if df[False] > 0 and total and inside > ROUNDING * total else None,
        'means': means, 'strata': strata, 'equations': equations, 'plots': plot_out,
        'fits': fitted, 'residuals': residuals, 'standardized': standardized,
        'unusual': [{'row': rows[i], 'y': inp['y'][i], 'fit': fitted[i], 'residual': residuals[i], 'standardized': standardized[i]}
                    for i in range(n) if standardized[i] is not None and abs(standardized[i]) > 2],
    }


def case(name, y, factors, plots, terms, **options):
    inp = {'y': y, 'factors': factors, 'plots': plots, 'terms': terms, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def every(k, highest):
    out = [list(c) for r in range(1, highest + 1) for c in itertools.combinations(range(k), r)]
    out.sort(key=lambda c: (len(c), c))
    return out


def lines(out, kind, term=None):
    return next(row for row in out['anova'] if row['kind'] == kind and row['term'] == term)


def mixed(inp):
    """statsmodels' REML of the same model: the coefficients' standard errors and the components."""
    from statsmodels.regression.mixed_linear_model import MixedLM
    out = analyze(inp)
    factors, terms = inp['factors'], inp['terms']
    X = [[1.0] * len(inp['y'])]
    for c in out['coefficients'][1:]:
        if c['block'] is not None:
            nb = max(inp['blocks']) + 1
            X.append([1 if b == c['block'] else -1 if b == nb - 1 else 0 for b in inp['blocks']])
            continue
        column = []
        for i in range(len(inp['y'])):
            v = 1
            for f, level in zip(terms[c['term']], c['levels']):
                count, code = factors[f]['levels'], factors[f]['codes'][i]
                v *= 2 * code - 1 if count == 2 else 1 if code == level else -1 if code == count - 1 else 0
            column.append(v)
        X.append(column)
    with warnings.catch_warnings():
        warnings.simplefilter('ignore')
        fit = MixedLM(np.array(inp['y']), np.array(X, float).T, groups=inp['plots']).fit(reml=True, method=['powell'], xtol=1e-12, ftol=1e-14)
    return out, fit


# Montgomery's paper: three preparations of the pulp, each batch cooked at four temperatures, in
# three replicates run on three days.
PAPER = [[30, 34, 29], [35, 41, 26], [37, 38, 33], [36, 42, 36], [28, 31, 31], [32, 36, 30], [40, 42, 32], [41, 40, 40],
         [31, 35, 32], [37, 40, 34], [41, 39, 39], [40, 44, 45]]
y, pulp, temperature, day = [], [], [], []
for r in range(3):
    for t in range(4):
        for p in range(3):
            y.append(PAPER[4 * r + t][p])
            pulp.append(p)
            temperature.append(t)
            day.append(r)
PAPER_FACTORS = [{'levels': 3, 'codes': pulp, 'hard': True}, {'levels': 4, 'codes': temperature}]
PAPER_PLOTS = [3 * d + p for d, p in zip(day, pulp)]
out = case("Montgomery's paper strength", y, PAPER_FACTORS, PAPER_PLOTS, [[0], [1], [0, 1]], blocks=day)
shown = [round(lines(out, *key)['ss'], 2) for key in (('blocks',), ('term', 0), ('wholePlotError',), ('term', 1), ('term', 2), ('total',))]
check(shown == [77.56, 128.39, 36.28, 434.08, 75.17, 822.97], f'paper sums of squares {shown}')
check(round(lines(out, 'term', 0)['f'], 2) == 7.08, 'paper F of the preparation 7.08')
check(round(lines(out, 'subplotError')['ss'], 2) == 71.5, "the subplots' error, 20.67 + 50.83")
_, fit = mixed(CASES[-1]['input'])
check(abs(fit.scale / out['variance'] - 1) < 1e-4 and abs(fit.cov_re[0][0] / out['varianceWhole'] - 1) < 1e-3, "statsmodels' components")
check(np.allclose(fit.bse_fe, [c['se'] for c in out['coefficients']], rtol=1e-3), "statsmodels' standard errors")
case("Montgomery's paper strength without the blocks, at 0.01", y, PAPER_FACTORS, PAPER_PLOTS, [[0], [1], [0, 1]], alpha=0.01)
case("Montgomery's paper strength, the main effects", y, PAPER_FACTORS, PAPER_PLOTS, [[0], [1]], blocks=day)


def two_level(k, plots_of, runs, y=None):
    """Factors of two levels from the runs' codes, the first ones hard to change."""
    return [{'levels': 2, 'codes': [run[j] for run in runs], **({'hard': True} if j < plots_of else {})} for j in range(k)]


# The Learn article's powder coating: the cure oven's temperature is hard to change, and each of
# eight oven loads cures four panels, by gun voltage and film build; the coating's adhesion in MPa.
COATING = [9.43, 10.01, 9.14, 9.17, 10.71, 11.59, 9.82, 11.12, 8.3, 8.61, 7.6, 8.34, 10.31, 11.58, 9.75, 10.68, 9.15, 9.6, 8.77, 8.68, 9.3, 10.17, 8.65, 9.5, 10.4, 11.46, 9.56, 10.76, 9.82, 10.96, 9.24, 10.58]
runs, plots = [], []
for load, high in enumerate([0, 1, 0, 1, 0, 1, 0, 1]):
    for film in (0, 1):
        for voltage in (0, 1):
            runs.append((high, voltage, film))
            plots.append(load)
COATING_FACTORS = two_level(3, 1, runs)
for factor, limits in zip(COATING_FACTORS, ([170, 190], [60, 90], [50, 80])):
    factor['range'] = limits
out = case("The Learn article's powder coating", COATING, COATING_FACTORS, plots, every(3, 2))
case("The powder coating with every interaction, at 0.10", COATING, COATING_FACTORS, plots, every(3, 3), alpha=0.1)
_, fit = mixed(CASES[-2]['input'])
check(abs(fit.scale / out['variance'] - 1) < 1e-4 and abs(fit.cov_re[0][0] / out['varianceWhole'] - 1) < 1e-3, "statsmodels' components, coating")
check(np.allclose(fit.bse_fe, [c['se'] for c in out['coefficients']], rtol=1e-3), "statsmodels' standard errors, coating")
case('The powder coating a billion off', [v + 1e9 for v in COATING], COATING_FACTORS, plots, every(3, 2))
case('The powder coating times 1e150', [v * 1e150 for v in COATING], COATING_FACTORS, plots, every(3, 2))
case('The powder coating times 1e-150', [v * 1e-150 for v in COATING], COATING_FACTORS, plots, every(3, 2))
case('The powder coating in four blocks', COATING, COATING_FACTORS, plots, every(3, 2), blocks=[p // 2 for p in plots])

rng = random.Random(23)
# Two hard factors and three easy ones once: no error in either stratum, so Lenth's method.
runs = [(a, b, c, d, e) for a in (0, 1) for b in (0, 1) for c in (0, 1) for d in (0, 1) for e in (0, 1)]
plots = [2 * r[0] + r[1] for r in runs]
error = [rng.gauss(0, 1) for _ in range(4)]
y = [round(60 + 3 * (2 * r[0] - 1) - 2 * (2 * r[2] - 1) + 1.5 * (2 * r[0] - 1) * (2 * r[3] - 1) + error[p] + rng.gauss(0, 0.5), 2) for r, p in zip(runs, plots)]
out = case('Two hard factors, one replicate, every effect', y, two_level(5, 2, runs), plots, every(5, 5))
check(all(s['lenth'] is not None for s in out['strata']), "Lenth's method in both strata")
case('Two hard factors, one replicate, up to two factors', y, two_level(5, 2, runs), plots, every(5, 2))
# A half fraction D = ABC with A and B hard: CD = AB belongs to the whole plots, and repeats AB.
runs, plots, blocks = [], [], []
for r in range(3):
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                runs.append((a, b, c, (a + b + c + 1 + 1) % 2 if (a + b + c) % 2 else 0))
                plots.append(4 * r + 2 * a + b)
                blocks.append(r)
runs = [(a, b, c, (a + b + c) % 2) for a, b, c, _ in runs]
error = [rng.gauss(0, 0.8) for _ in range(12)]
y = [round(25 + 2 * r[1] - 1.5 * r[2] + 2.2 * r[3] + error[p] + rng.gauss(0, 0.6), 2) for r, p in zip(runs, plots)]
out = case('A half fraction in three blocks', y, two_level(4, 2, runs), plots, [[0], [1], [2], [3], [2, 3], [0, 1], [0, 2], [0, 3], [1, 2]], blocks=blocks)
check(out['whole'][out['model'].index(4)] and 5 in out['aliased'], 'CD in the whole plots, AB its alias')
# Whole plots that differ less than their runs' scatter: a component below 0.
runs = [(a, c) for a in (0, 1, 0, 1, 0, 1) for c in (0, 1, 0, 1)]
plots = [i // 4 for i in range(24)]
y = [round(10 + r[0] + 0.5 * r[1] + [0.9, -0.8, 1.1, -1.2][i % 4] + rng.gauss(0, 0.1), 2) for i, r in enumerate(runs)]
out = case('Whole plots that hardly differ', y, two_level(2, 1, runs), plots, every(2, 2))
check(out['varianceWholeRaw'] < 0 and out['varianceWhole'] == 0, 'a negative component')
# Unequal numbers of whole plots at a hard factor's three levels, an easy factor of five.
levels = [0, 0, 1, 1, 1, 2, 2]
runs = [(a, c) for a in levels for c in range(5)]
plots = [i // 5 for i in range(35)]
error = [rng.gauss(0, 2) for _ in levels]
y = [round(200 + 6 * r[0] + 1.5 * r[1] - 2 * (r[0] == 1) * r[1] + error[p] + rng.gauss(0, 1.2), 1) for r, p in zip(runs, plots)]
factors = [{'levels': 3, 'codes': [r[0] for r in runs], 'hard': True}, {'levels': 5, 'codes': [r[1] for r in runs]}]
case('Three hard levels in 2, 3 and 2 whole plots', y, factors, plots, every(2, 2), rows=[i + 3 for i in range(35)])

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
