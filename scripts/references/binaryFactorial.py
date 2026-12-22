"""Reference values for Analyze binary response (P7k), worked out by mpmath at 60 digits.

Analyze binary response (Stat › DOE › Factorial design › Analyze binary response) fits the chance
of an event in a 2-level factorial or Plackett-Burman design, from events and trials in each run
(or one run a row with a 0 or 1 response), by maximum likelihood with the logit, normit or gompit
link. The model is Analyze factorial design's: each factor coded −1 at its low level and +1 at its
high (or as it was run, with planned levels), the blocks coded (1, 0, −1), every term up to the
order chosen as a product of its factors' codes, and the center points' indicator for curvature.
A term whose column repeats the columns before it is left out, named as Analyze factorial design
names it, with its alias chains.

The script fits it with glmRegression.py's own maximum likelihood (Newton's method on the expected
information until a step changes nothing at 50 digits, held there to statsmodels' GLM), its
coefficients, Wald z tests, deviances, AIC, AICc, BIC, goodness-of-fit tests and residuals, and
works out what the design adds:

- each term's effect, twice its coefficient: the change in the link (the log odds for the logit)
  from the low level to the high;
- the deviance table: the regression's likelihood ratio against the constant alone, and the
  blocks', each order's, each term's and the curvature's likelihood ratio, the deviance gained by
  fitting without them, each with its chi-square p-value on its degrees of freedom, and the error,
  the deviance of the rows as given on n − p degrees of freedom;
- for the logit, the odds ratio from the low level to the high, e^(2b), of each factor whose main
  effect is in no interaction fitted, with its 100(1 − α)% interval e^(2(b ± z·SE));
- the effects plots' points: each term's z, its normal score and half-normal score as Analyze
  factorial design ranks them, significant when its p-value is below α, against z(1 − α/2);
- the equation of the link in uncoded units at each combination of the text factors' levels, from
  the coefficients as reported.

Cases: seeded designs (a replicated 2³ with 50 trials a run, a 2⁴⁻¹ with center points, a 2³ in
two blocks with one part a row and the normit and gompit links, a 12-run Plackett-Burman screen
with a text factor, a design with botched runs, a billion trials a run and a design whose
interaction is aliased), the logit's held to statsmodels' GLM by glmRegression.py's own check.

The output is src/analyses/references/binary-factorial.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/binaryFactorial.py > src/analyses/references/binary-factorial.json
"""
import itertools, json, math, os, sys
import mpmath as mp
import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, end):
    """The functions of another reference script, without its cases."""
    source = open(os.path.join(HERE, name), encoding='utf-8').read().split(end)[0]
    space = {'__name__': name}
    exec(compile(source, name, 'exec'), space)
    return space


GLM = load('glmRegression.py', '\nCASES = []')
FACTORIAL = load('factorial.py', '\ndef case(')
mp.mp.dps = 60
TIED = 1e-12
CASES = []


def number(x):
    if x is None:
        return None
    v = float(x)
    return v if math.isfinite(v) else None


def chi2_sf(x, df):
    return mp.gammainc(mp.mpf(df) / 2, mp.mpf(x) / 2, mp.inf, regularized=True) if x > 0 else mp.mpf(1)


def analyze(inp):
    factors, terms = inp['factors'], inp['terms']
    y = inp['y']
    n, k = len(y), len(factors)
    trials = inp.get('trials') or [1] * n
    blocks = inp.get('blocks')
    alpha = mp.mpf(inp.get('alpha', 0.05))
    link = inp.get('link', 'logit')
    ranges = inp.get('ranges', [])
    # The design's structure (the counts, the terms left out and the alias chains) is Analyze
    # factorial design's, which depends on the codes alone.
    structure = FACTORIAL['analyze']({'y': [mp.mpf(e) / t for e, t in zip(y, trials)], 'factors': factors, 'terms': terms,
                                      'blocks': blocks, 'curvature': inp.get('curvature', True), 'alpha': float(alpha)})
    mp.mp.dps = 60
    model = structure['model']
    nb = structure['blocks']
    curvature = inp.get('curvature', True) and structure['centerPoints'] > 0 and structure['cornerPoints'] > 0
    # The predictors: the blocks' columns, the factors and the center points' indicator.
    continuous, sources = [], []
    for b in range(nb - 1):
        continuous.append([1.0 if blocks[i] == b else -1.0 if blocks[i] == nb - 1 else 0.0 for i in range(n)])
        sources.append(('block', b))
    offset = len(continuous)
    continuous += [[float(v) for v in f] for f in factors]
    glm_terms = [[b] for b in range(nb - 1)] + [[offset + f for f in terms[t]] for t in model]
    sources += [('term', t) for t in model]
    if curvature:
        continuous.append([1.0 if all(f[i] == 0 for f in factors) else 0.0 for i in range(n)])
        glm_terms.append([len(continuous) - 1])
        sources.append(('centerPoint',))
    base = {'family': 'binomial', 'link': link, 'y': [float(v) for v in y], 'continuous': continuous, 'categorical': [],
            'level': float(1 - alpha), 'rows': inp.get('rows') or list(range(1, n + 1))}
    if inp.get('trials'):
        base['trials'] = [float(v) for v in trials]
    full = GLM['glm'](dict(base, terms=glm_terms))
    # statsmodels stops its normit and gompit fits a little short of the optimum (1e-9 on a
    # coefficient near 0.007), so only the logit is held to it.
    if link == 'logit':
        GLM['statsmodels_check'](dict(base, terms=glm_terms, name='binary factorial'), full)
    mp.mp.dps = 60
    if any(c['aliased'] for c in full['coefficients']):
        raise ValueError('a term the design keeps is aliased in the fit')

    def without(drop):
        kept = [term for g, term in enumerate(glm_terms) if g not in drop]
        if not kept:
            return mp.mpf(full['nullDeviance'])
        refit = GLM['glm'](dict(base, terms=kept))
        mp.mp.dps = 60
        return mp.mpf(refit['deviance'])

    deviance = mp.mpf(full['deviance'])
    p = full['rank']

    def line(kind, drop, **extra):
        df = len(drop)
        lr = max(without(drop) - deviance, mp.mpf(0))
        return dict({'kind': kind, 'df': df, 'deviance': number(lr), 'mean': number(lr / df), 'p': number(chi2_sf(lr, df))}, **extra)

    # The coefficients, from the fit: the constant first, then each source's.
    z_crit = mp.sqrt(2) * mp.erfinv(1 - alpha)
    coefficients = []
    for j, c in enumerate(full['coefficients']):
        source = ('constant',) if j == 0 else sources[j - 1]
        entry = {'kind': source[0]}
        if source[0] == 'block':
            entry['block'] = source[1]
        if source[0] == 'term':
            entry['term'] = source[1]
        entry.update({'effect': number(2 * mp.mpf(c['coef'])) if source[0] == 'term' else None, 'coefficient': c['coef'],
                      'se': c['se'], 'z': c['z'], 'p': c['p'], 'vif': c['vif']})
        coefficients.append(entry)

    # The deviance table.
    table = [{'kind': 'regression', 'df': p - 1, 'deviance': full['regression']['lr'],
              'mean': number(mp.mpf(full['regression']['lr']) / (p - 1)) if p > 1 else None, 'p': full['regression']['lrP']}]
    if nb > 1:
        table.append(line('blocks', list(range(nb - 1))))
    for order in range(1, max(len(terms[t]) for t in model) + 1 if model else 1):
        own = [g for g, s in enumerate(sources) if s[0] == 'term' and len(terms[s[1]]) == order]
        if not own:
            continue
        table.append(line('order', own, order=order))
        for g in own:
            table.append(line('term', [g], term=sources[g][1]))
    if curvature:
        table.append(line('curvature', [len(sources) - 1]))
    table.append({'kind': 'error', 'df': n - p, 'deviance': number(deviance), 'mean': number(deviance / (n - p)) if n > p else None, 'p': None})
    table.append({'kind': 'total', 'df': n - 1, 'deviance': full['nullDeviance'], 'mean': None, 'p': None})

    # Odds ratios from the low level to the high, for the logit.
    odds = []
    if link == 'logit':
        for f in range(k):
            holding = [t for t in model if f in terms[t]]
            if holding != [t for t in model if terms[t] == [f]] or not holding:
                continue
            c = next(c for c in coefficients if c['kind'] == 'term' and c['term'] == holding[0])
            b, se = mp.mpf(c['coefficient']), mp.mpf(c['se'])
            odds.append({'factor': f, 'ratio': number(mp.exp(2 * b)), 'lower': number(mp.exp(2 * (b - z_crit * se))),
                         'upper': number(mp.exp(2 * (b + z_crit * se)))})

    # The effects plots.
    term_coefficients = [c for c in coefficients if c['kind'] == 'term' and c['effect'] is not None]
    m = len(term_coefficients)
    plotted = [c['z'] for c in term_coefficients]

    def rank(values, i):
        v = values[i]
        out = 0
        for j, w in enumerate(values):
            if abs(w - v) <= TIED * max(abs(w), abs(v)):
                out += j < i
            else:
                out += w < v
        return out

    absolute = [abs(v) for v in plotted]
    normal_inv = FACTORIAL['normal_inv']
    effects = [{
        'term': c['term'], 'effect': c['effect'], 'standardized': c['z'],
        'normalScore': number(normal_inv((mp.mpf(rank(plotted, i)) + mp.mpf('0.5')) / m)),
        'halfNormalScore': number(normal_inv(mp.mpf('0.5') + mp.mpf('0.5') * (rank(absolute, i) + mp.mpf('0.5')) / m)),
        'significant': c['p'] is not None and c['p'] < float(alpha),
    } for i, c in enumerate(term_coefficients)]

    # The equations of the link in uncoded units.
    equations = []
    if ranges:
        text = [f for f in range(k) if ranges[f] is None]
        for combo in range(1 << len(text)):
            levels = [1 if combo >> bit & 1 else -1 for bit in range(len(text))]
            sums = {(): mp.mpf(0)}
            for c in coefficients:
                if c['kind'] == 'constant':
                    sums[()] += mp.mpf(c['coefficient'])
                elif c['kind'] == 'term':
                    sign = 1
                    numeric = []
                    for f in terms[c['term']]:
                        if ranges[f] is not None:
                            lo, hi = mp.mpf(ranges[f][0]), mp.mpf(ranges[f][1])
                            numeric.append((f, (lo + hi) / 2, (hi - lo) / 2))
                        else:
                            sign *= levels[text.index(f)]
                    for subset in range(1 << len(numeric)):
                        value = sign * mp.mpf(c['coefficient'])
                        chosen = []
                        for bit, (f, mid, half) in enumerate(numeric):
                            if subset >> bit & 1:
                                value /= half
                                chosen.append(f)
                            else:
                                value *= -mid / half
                        key = tuple(chosen)
                        sums[key] = sums.get(key, mp.mpf(0)) + value
            ordered = sorted(sums.items(), key=lambda kv: (len(kv[0]), list(kv[0])))
            equations.append({'levels': levels, 'terms': [{'factors': list(f), 'coefficient': number(v)} for f, v in ordered]})

    return {
        'n': n, 'patterns': full['patterns'], 'rank': p, 'link': link, 'events': full['events'], 'trials': full['trials'],
        'cornerPoints': structure['cornerPoints'], 'centerPoints': structure['centerPoints'], 'blocks': nb,
        'botched': structure['botched'], 'model': model, 'coefficients': coefficients, 'oddsRatios': odds,
        'deviance': full['deviance'], 'nullDeviance': full['nullDeviance'], 'devianceRSquared': full['devianceRSquared'],
        'devianceRSquaredAdj': full['devianceRSquaredAdj'], 'logLikelihood': full['logLikelihood'], 'aic': full['aic'],
        'aicc': full['aicc'], 'bic': full['bic'], 'auc': full['auc'], 'table': table, 'goodness': full['goodness'],
        'aliased': structure['aliased'], 'aliases': structure['aliases'], 'effects': effects, 'critical': number(z_crit),
        'equations': equations, 'fits': full['fits'], 'residuals': full['residuals'], 'standardized': full['standardized'],
        'leverage': full['leverage'], 'unusual': full['unusual'],
    }


def case(name, y, factors, terms, **options):
    inp = {'y': y, 'factors': factors, 'terms': terms, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def full_design(k):
    return [[1 if i >> j & 1 else -1 for i in range(1 << k)] for j in range(k)]


def every(k, highest):
    out = [list(c) for r in range(1, highest + 1) for c in itertools.combinations(range(k), r)]
    out.sort(key=lambda c: (len(c), c))
    return out


rng = np.random.default_rng(20261222)


def logistic(v):
    return 1 / (1 + math.exp(-v))


def draws(chances, trials):
    return [int(rng.binomial(t, c)) for c, t in zip(chances, trials)]


# A replicated 2³ of a crimping press: 50 crimps a run, defective or not, twice over; the chance of
# a defect falls with pressure (A) and dwell (B) and rises with their interaction.
d3 = full_design(3)
rep = [f + f for f in d3]
chance = [logistic(-1.6 - 0.7 * a - 0.4 * b + 0.35 * a * b + 0.05 * c) for a, b, c in zip(*rep)]
crimps = draws(chance, [50] * 16)
case('A replicated 2^3, 50 trials a run', crimps, rep, every(3, 2), trials=[50] * 16, ranges=[[20, 30], [1.5, 2.5], [10, 14]])
case('The same with every interaction, at alpha 0.1', crimps, rep, every(3, 3), trials=[50] * 16, alpha=0.1)

# A 2⁴⁻¹ (D = ABC) with four center points, 80 trials a run: the center points test curvature.
half = [f for f in full_design(3)] + [[a * b * c for a, b, c in zip(*full_design(3))]]
half = [f + [0, 0, 0, 0] for f in half]
chance = [logistic(-1.0 + 0.5 * a - 0.3 * d + (0.4 if a == 0 else 0)) for a, b, c, d in zip(*half)]
case('A 2^(4-1) with center points', draws(chance, [80] * 12), half, every(4, 2), trials=[80] * 12,
     ranges=[[100, 140], [5, 9], [1, 3], [60, 80]])

# A 2³ in two blocks, one part a row (0 or 1), three parts a run, by each link.
one = [f * 3 + f * 3 for f in d3]
one = [[v for v in f] for f in one]
nrow = len(one[0])
block = [0 if i < nrow // 2 else 1 for i in range(nrow)]
chance = [logistic(0.2 + 1.1 * a - 0.8 * b + (0.3 if bl else 0)) for a, b, c, bl in zip(*one, block)]
parts = draws(chance, [1] * nrow)
for link in ('logit', 'normit', 'gompit'):
    case(f'A 2^3 in two blocks, one part a row, by the {link}', parts, one, every(3, 1), blocks=block, link=link,
         ranges=[[1, 2], [0, 1], [5, 10]])

# A 12-run Plackett-Burman screen of five factors, the second a text factor, 40 trials a run.
first = [1, 1, -1, 1, 1, 1, -1, -1, -1, 1, -1]
pb = [[first[(i - j) % 11] for i in range(11)] + [-1] for j in range(5)]
chance = [logistic(-0.5 + 0.6 * a - 0.5 * c + 0.1 * e) for a, b, c, d, e in zip(*pb)]
case('A Plackett-Burman screen with a text factor', draws(chance, [40] * 12), pb, every(5, 1), trials=[40] * 12,
     ranges=[[150, 170], None, [2, 4], [10, 20], [0.5, 1.5]])

# Botched runs: three settings off their levels, coded as they were run.
botched = [list(f) for f in rep]
botched[0][3], botched[1][10], botched[2][6] = 0.9, -1.1, 0.8
chance = [logistic(-1.2 + 0.6 * a + 0.3 * b - 0.2 * a * b) for a, b, c in zip(*botched)]
case('A replicated 2^3 with three botched runs', draws(chance, [60] * 16), botched, every(3, 2), trials=[60] * 16,
     ranges=[[20, 30], [1.5, 2.5], [10, 14]])

# A billion trials a run.
lots = [int(v) for v in rng.integers(10 ** 8, 10 ** 9, 8)]
chance = [logistic(-3 + 0.2 * a - 0.1 * b + 0.05 * c) for a, b, c in zip(*d3)]
case('A billion trials a run', draws(chance, lots), d3, every(3, 1), trials=lots)

# A quarter fraction whose interaction is aliased: in the 2⁵⁻² (D = AB, E = AC), AB repeats D.
base = full_design(3)
quarter = base + [[a * b for a, b in zip(base[0], base[1])], [a * c for a, c in zip(base[0], base[2])]]
quarter = [f + f for f in quarter]
chance = [logistic(-0.4 + 0.7 * a - 0.5 * d) for a, b, c, d, e in zip(*quarter)]
case('A 2^(5-2) with an aliased interaction', draws(chance, [30] * 16), quarter, [[0], [1], [2], [3], [4], [0, 1]],
     trials=[30] * 16)

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
