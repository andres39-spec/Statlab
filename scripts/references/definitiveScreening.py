"""
Reference values for StatLab's Stat › DOE › Screening design › Analyze screening design
(crates/statlab-engine/src/screening.rs), worked out from the methods of Jones and Nachtsheim's "A
class of three-level designs for definitive screening in the presence of second-order effects"
(Journal of Quality Technology 43, 2011, 1-15) and Draper and Smith's Applied Regression Analysis
(3rd ed., chapter 15), independently of the engine:

- The candidates are the factors' coded columns, their squares and their products. The engine fits
  each trial model by Householder's QR in double-double; here every step comes from one matrix of
  exact fractions, [X'X X'y; y'X y'y] of the constant, the blocks and every candidate, swept on the
  terms of the model (Beaton's sweep operator). After the sweep, a term outside the model would
  lower the error by A[j][y]^2/A[j][j], one in it raises it by b^2/[(X'X)^-1]jj on leaving, and the
  error is A[y][y]; a column with A[j][j] = 0 is aliased.
- Stepwise (alpha 0.15 to enter and to remove), forward (0.25), backward (0.1), and forward keeping
  the step with the smallest AICc or BIC, with the blocks in every model and, by default, a square
  or product only after its factors' own terms. AICc and BIC take the full likelihood and count
  the error's standard deviation as a parameter, as Fit regression model does (fitRegression.py);
  the model of no term stands when no step improves on its criterion. Of terms with the same sum of
  squares, to 12 digits (the response's doubles are not its decimals), the first in order enters,
  or leaves.
- Mallows' Cp against the model of every candidate, when it leaves an error.
- The model chosen is fitted by factorial.py's own function: the normal equations at 50 digits.
- Look-alikes: for each term fitted, the main effect, square or two-factor interaction not fitted
  whose column has the largest correlation with its own, in exact fractions until the root, when
  that is at least 0.2.

The published checks: Hald's cement as Draper and Smith (section 15.2) work its stepwise
selection, x4, x1 and x2 in, x4 out, 52.5773 + 1.46831 x1 + 0.662250 x2, each predictor coded from
its lowest value to its highest; and Jones and Nachtsheim's properties of a definitive screening
design, every main effect orthogonal to the others and to every square and interaction.
statsmodels' OLS checks the AICc path's last fit. The other cases are worked out here alone.

The output is src/analyses/references/definitive-screening.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/definitiveScreening.py > src/analyses/references/definitive-screening.json
"""
import itertools, json, math, os, random, sys
from fractions import Fraction
import mpmath as mp
import numpy as np
import statsmodels.api as sm

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, end):
    """The functions of another reference script, without its cases."""
    source = open(os.path.join(HERE, name), encoding='utf-8').read().split(end)[0]
    space = {'__name__': name}
    exec(compile(source, name, 'exec'), space)
    return space


FACTORIAL = load('factorial.py', '\ndef case(')
number, f_sf = FACTORIAL['number'], FACTORIAL['f_sf']
mp.mp.dps = 50
ROUNDING = Fraction((8 * 2 ** -52) ** 2)
DEFAULT_ALPHAS = {'stepwise': (0.15, 0.15), 'forward': (0.25, None), 'backward': (None, 0.1), 'forwardAicc': (None, None), 'forwardBic': (None, None)}
CASES = []


def big(q):
    return mp.mpf(q.numerator) / mp.mpf(q.denominator)


def sweep(A, k, sign):
    """Sweeps the matrix on its k-th diagonal entry (sign 1), or undoes that (sign -1)."""
    d = A[k][k]
    size = len(A)
    row = [v / d for v in A[k]]
    for i in range(size):
        if i == k or A[i][k] == 0:
            continue
        factor = A[i][k]
        A[i] = [v - factor * w if w else v for v, w in zip(A[i], row)]
        A[i][k] = sign * factor / d
    A[k] = [sign * v for v in row]
    A[k][k] = -1 / d


class Steps:
    """The models of the terms chosen so far, by sweeping."""

    def __init__(self, inp):
        self.inp = inp
        y = [Fraction(v) for v in inp['y']]
        self.n = n = len(y)
        factors = [[Fraction(v) for v in f] for f in inp['factors']]
        blocks = inp.get('blocks')
        nb = max(blocks) + 1 if blocks else 1
        self.start = 1 + nb - 1
        # The blocks' indicators: which coding they take changes no term's test.
        X = [[Fraction(1)] * n] + [[Fraction(int(b == own)) for b in blocks] for own in range(1, nb)]
        for term in inp['terms']:
            X.append([math.prod((factors[f][i] for f in term), start=Fraction(1)) for i in range(n)])
        self.X = X
        full = X + [y]
        self.A = [[sum(a * b for a, b in zip(u, v)) for v in full] for u in full]
        self.y = y
        mean = sum(y) / n
        self.sst = sum((v - mean) ** 2 for v in y)
        for j in range(self.start):
            sweep(self.A, j, 1)
        self.model = []

    def column(self, t):
        return self.start + t

    def inside(self):
        return list(range(self.start)) + [self.column(t) for t in self.model]

    def enter(self, t):
        sweep(self.A, self.column(t), 1)
        self.model = sorted(self.model + [t])

    def leave(self, t):
        sweep(self.A, self.column(t), -1)
        self.model = [u for u in self.model if u != t]

    def sse(self):
        sse = self.A[-1][-1]
        return Fraction(0) if sse <= ROUNDING * self.sst else sse

    def df(self):
        return self.n - self.start - len(self.model)

    def p_in(self, t):
        """A term of the model's own test."""
        if self.df() <= 0 or self.sse() == 0:
            return None
        j = self.column(t)
        extra = self.A[j][-1] ** 2 / -self.A[j][j]
        return f_sf(big(extra / (self.sse() / self.df())), 1, self.df()), extra

    def p_out(self, t):
        """The test a term outside the model would have in it; None when it is aliased or leaves no
        error's degrees of freedom."""
        j = self.column(t)
        if self.A[j][j] == 0 or self.df() < 2:
            return None
        extra = self.A[j][-1] ** 2 / self.A[j][j]
        left = self.sse() - extra
        if left <= ROUNDING * self.sst:
            return (mp.mpf(0), extra) if self.sse() > 0 else None
        return f_sf(big(extra / (left / (self.df() - 1))), 1, self.df() - 1), extra

    def summary(self):
        n, sse, sst, df = self.n, self.sse(), self.sst, self.df()
        p = n - df
        inside = self.inside()
        fits = [sum(self.X[j][i] * self.A[j][-1] for j in inside) for i in range(n)]
        press = Fraction(0)
        for i in range(n):
            h = -sum(self.X[a][i] * self.X[b][i] * self.A[a][b] for a in inside for b in inside if self.X[a][i] and self.X[b][i])
            if 1 - h == 0:
                press = None
                break
            press += ((self.y[i] - fits[i]) / (1 - h)) ** 2
        if sse == 0 and press is not None:
            press = Fraction(0)
        aicc = bic = None
        if sse > 0:
            lnl2 = n * mp.log(big(sse / n)) + n + n * mp.log(2 * mp.pi)
            aicc = lnl2 + 2 * (p + 1) + 2 * (p + 1) * (p + 2) / mp.mpf(n - p - 2) if n - p - 2 > 0 else None
            bic = lnl2 + (p + 1) * mp.log(n)
        return {
            's': number(mp.sqrt(big(sse / df))),
            'rSquared': number(big(1 - sse / sst)) if sst > 0 else None,
            'rSquaredAdj': number(big(1 - (sse / df) / (sst / (n - 1)))) if sst > 0 else None,
            'rSquaredPred': number(big(1 - press / sst)) if press is not None and sst > 0 else None,
            'aicc': number(aicc), 'bic': number(bic),
        }


def first_of(tests):
    """The least of (value, term, p), the first in order of those that tie with it to 12 digits."""
    least = min(value for value, _, _ in tests)
    return next(test for test in tests if abs(test[0] - least) <= abs(least) / 10 ** 12)


def select(inp):
    """The steps, the model they start from and the terms chosen."""
    selection = inp['selection']
    method, hierarchy = selection['method'], selection.get('hierarchical', True)
    enter, remove = DEFAULT_ALPHAS[method]
    alpha_enter = None if enter is None else (selection.get('alphaEnter') or enter)
    alpha_remove = None if remove is None else (selection.get('alphaRemove') or remove)
    terms = inp['terms']
    every = range(len(terms))
    parts = [[terms.index([f]) for f in sorted(set(t)) if len(t) == 2 and [f] in terms] for t in terms]
    now = Steps(inp)
    first = now.summary()
    n = now.n

    # The model of every candidate, for Mallows' Cp.
    whole = Steps(inp)
    for t in every:
        if whole.A[whole.column(t)][whole.column(t)] != 0:
            whole.enter(t)
    mse_full = whole.sse() / whole.df() if whole.df() > 0 and whole.sse() > 0 else None

    def step(action, term, p):
        cp = None if mse_full is None else number(big(now.sse() / mse_full - n + 2 * (n - now.df())))
        tests = [now.p_in(t) for t in now.model]
        return {'action': action, 'term': term, 'p': number(p), 'model': list(now.model),
                'tests': [None if v is None else number(v[0]) for v in tests], **now.summary(), 'cp': cp}

    steps, crit, information = [], {'forwardAicc': 'aicc', 'forwardBic': 'bic'}.get(method), method.startswith('forward') and method != 'forward'
    if method == 'backward':
        now = whole
        assert now.df() > 0
        steps.append(step(None, None, None))
    seen, best, stale = [list(now.model)], math.inf, 0
    while len(steps) <= 4 * len(terms) + 4:
        if alpha_remove is not None:
            leaving = [(now.p_in(t), t) for t in now.model if not (hierarchy and any(t in parts[u] for u in now.model))]
            leaving = [(v[1], t, v[0]) for v, t in leaving if v is not None]
            if leaving:
                # Each term has one degree of freedom, so the largest p-value is the smallest sum of squares.
                _, t, p = first_of(leaving)
                if p > alpha_remove:
                    now.leave(t)
                    seen.append(list(now.model))
                    steps.append(step('remove', t, p))
                    continue
        if method == 'backward':
            break
        entering = [(now.p_out(t), t) for t in every if t not in now.model and (not hierarchy or all(u in now.model for u in parts[t]))]
        entering = [(-v[1], t, v[0]) for v, t in entering if v is not None]
        if not entering:
            break
        _, t, p = first_of(entering)
        if not (information or p <= alpha_enter) or sorted(now.model + [t]) in seen:
            break
        now.enter(t)
        seen.append(list(now.model))
        steps.append(step('enter', t, p))
        if information:
            value = steps[-1][crit]
            if value is not None and value < best:
                best, stale = value, 0
            else:
                stale += 1
            if not hierarchy and stale >= 8:
                break
    if information:
        values = [(s[crit], i) for i, s in enumerate(steps) if s[crit] is not None]
        chosen = min(values)[1] if values else None
        if chosen is not None and first[crit] is not None and values and min(values)[0] >= first[crit]:
            chosen = None
        model = steps[chosen]['model'] if chosen is not None else []
    else:
        chosen = len(steps) - 1 if steps else None
        model = list(now.model)
    output = {'method': method, 'alphaEnter': alpha_enter, 'alphaRemove': alpha_remove, 'hierarchical': hierarchy, 'steps': steps, 'chosen': chosen}
    return output, {key: first[key] for key in ('s', 'aicc', 'bic')}, model


def look_alikes(inp, fitted):
    k, n = len(inp['factors']), len(inp['y'])
    factors = [[Fraction(v) for v in f] for f in inp['factors']]

    def centred(term):
        column = [math.prod((factors[f][i] for f in term), start=Fraction(1)) for i in range(n)]
        mean = sum(column) / n
        return [v - mean for v in column]

    taken = [inp['terms'][t] for t in fitted]
    effects = [[a] for a in range(k)] + [[a, b] for a in range(k) for b in range(a, k)]
    others = [(term, centred(term)) for term in effects if term not in taken]
    others = [(term, column, sum(v * v for v in column)) for term, column in others if any(column)]
    out = []
    for t in fitted:
        own = centred(inp['terms'][t])
        size = sum(v * v for v in own)
        most = None
        for term, column, other in others:
            cross = sum(a * b for a, b in zip(own, column))
            share = cross * cross / (size * other)
            if most is None or share > most[1]:
                most = (term, share, cross)
        if most is not None and most[1] >= Fraction(1, 25):
            out.append({'term': t, 'like': most[0], 'correlation': number(mp.sqrt(big(most[1])) * (1 if most[2] > 0 else -1))})
    return out


def analyze(inp):
    if inp.get('selection'):
        selection, start, chosen = select(inp)
    else:
        selection, start, chosen = None, None, list(range(len(inp['terms'])))
    own = {key: inp[key] for key in ('y', 'factors', 'ranges', 'blocks', 'alpha') if key in inp}
    fit = FACTORIAL['analyze']({**own, 'terms': [inp['terms'][t] for t in chosen], 'curvature': False})
    return {'chosen': chosen, 'start': start, 'selection': selection,
            'lookAlikes': look_alikes(inp, [chosen[t] for t in fit['model']]), 'fit': fit}


def case(name, y, factors, terms, **options):
    inp = {'y': y, 'factors': factors, 'terms': terms, **options}
    CASES.append({'name': name, 'input': inp, 'output': analyze(inp)})
    return CASES[-1]['output']


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


def conference(q):
    """Paley's conference matrix of order q + 1, q prime: 0, then the squares' characters."""
    squares = {a * a % q for a in range(1, q)}
    chi = lambda a: 0 if a % q == 0 else 1 if a % q in squares else -1
    edge = 1 if q % 4 == 1 else -1
    return [[0] + [1] * q] + [[edge] + [chi(i - j) for j in range(q)] for i in range(q)]


def definitive(k, q):
    """The definitive screening design of k factors from the conference matrix of order q + 1: each
    row and its mirror image, and the center, as columns."""
    rows = [r for row in conference(q) for r in (row[:k], [-v for v in row[:k]])] + [[0] * k]
    return [[row[j] for row in rows] for j in range(k)]


def candidates(k, squares=True, products=True):
    out = [[j] for j in range(k)]
    out += [[j, j] for j in range(k)] if squares else []
    return out + ([[a, b] for a, b in itertools.combinations(range(k), 2)] if products else [])


AICC = {'method': 'forwardAicc'}

# The properties Jones and Nachtsheim prove: main effects orthogonal to one another and to every
# square and product.
for k, q in ((6, 5), (6, 7), (8, 7), (12, 11), (14, 13)):
    D = np.array(definitive(k, q))
    check(all((D[a] * D[b]).sum() == 0 for a, b in itertools.combinations(range(k), 2)), 'orthogonal main effects')
    check(all((D[a] * D[b] * D[c]).sum() == 0 for a in range(k) for b in range(k) for c in range(b, k)), 'main effects clear')

# The Learn article's battery tabs: six settings of a laser weld in 17 runs, two of the conference
# matrix's columns fake; the peel force of each tab in newtons.
TABS = definitive(6, 7)
TAB_RANGES = [[320, 400], [80, 120], [-0.4, 0.4], [10, 20], [40, 80], [0.2, 0.6]]
PEEL = [39.1, 43.5, 33.4, 48.2, 35.7, 52.7, 32.6, 45.2, 43.3, 44.0, 28.9, 48.3, 43.7, 42.8, 39.8, 46.4, 46.1]
out = case("The Learn article's battery tabs, chosen by AICc", PEEL, TABS, candidates(6), selection=AICC, ranges=TAB_RANGES)
check([candidates(6)[t] for t in out['chosen']] == [[0], [1], [2], [2, 2], [0, 1]], f"the tabs' terms {out['chosen']}")
X = np.column_stack([np.ones(17)] + [np.prod([TABS[f] for f in candidates(6)[t]], axis=0) for t in out['chosen']])
ols = sm.OLS(np.array(PEEL), X).fit()
check(abs(math.sqrt(ols.mse_resid) - out['fit']['s']) < 1e-10, "statsmodels' S")
check(np.allclose(ols.pvalues[1:], [e['p'] for e in out['fit']['coefficients'][1:]], rtol=1e-8), "statsmodels' p-values")
case('The battery tabs, main effects only', PEEL, TABS, candidates(6, False, False), ranges=TAB_RANGES)
case('The battery tabs by BIC at alpha 0.01', PEEL, TABS, candidates(6), selection={'method': 'forwardBic'}, alpha=0.01, ranges=TAB_RANGES)
case('The battery tabs stepwise', PEEL, TABS, candidates(6), selection={'method': 'stepwise'}, ranges=TAB_RANGES)
case('The battery tabs forward without heredity', PEEL, TABS, candidates(6), selection={'method': 'forward', 'alphaEnter': 0.05, 'hierarchical': False})
case('The battery tabs by AICc without heredity', PEEL, TABS, candidates(6), selection={'method': 'forwardAicc', 'hierarchical': False})
case('The battery tabs backward over main effects and squares', PEEL, TABS, candidates(6, True, False), selection={'method': 'backward'}, ranges=TAB_RANGES)

# Hald's cement, its four measurements coded from their lowest value to their highest.
CEMENT = [78.5, 74.3, 104.3, 87.6, 95.9, 109.2, 102.7, 72.5, 93.1, 115.9, 83.8, 113.3, 109.4]
HALD = [[7, 1, 11, 11, 7, 11, 3, 1, 2, 21, 1, 11, 10], [26, 29, 56, 31, 52, 55, 71, 31, 54, 47, 40, 66, 68],
        [6, 15, 8, 8, 6, 9, 17, 22, 18, 4, 23, 9, 8], [60, 52, 20, 47, 33, 22, 6, 44, 22, 26, 34, 12, 12]]
HALD_RANGES = [[min(x), max(x)] for x in HALD]
HALD = [[(2 * v - low - high) / (high - low) for v in x] for x, (low, high) in zip(HALD, HALD_RANGES)]
out = case("Hald's cement stepwise", CEMENT, HALD, [[0], [1], [2], [3]], selection={'method': 'stepwise'}, ranges=HALD_RANGES)
path = [(s['action'], s['term']) for s in out['selection']['steps']]
check(path == [('enter', 3), ('enter', 0), ('enter', 1), ('remove', 3)], f'cement path {path}')
shown = [f"{c['coefficient']:.6g}" for c in out['fit']['equations'][0]['terms']]
check(shown == ['52.5773', '1.46831', '0.66225'], f'cement coefficients {shown}')
check(abs(out['selection']['steps'][-1]['cp'] - 2.68) < 0.005, 'cement Cp 2.68')

rng = random.Random(11)
# Eight factors with no fake one, in 17 runs, two active and their product.
D8 = definitive(8, 7)
y = [round(30 + 2.5 * D8[1][i] - 1.8 * D8[4][i] + 1.5 * D8[1][i] * D8[4][i] + rng.gauss(0, 0.5), 2) for i in range(17)]
case('Eight factors in 17 runs', y, D8, candidates(8), selection=AICC)
# Twelve factors in 25 runs, two blocks with a center each.
rows = [r for row in conference(11) for r in (row, [-v for v in row])]
D12 = [[row[j] for row in rows[:12]] + [0] + [row[j] for row in rows[12:]] + [0] for j in range(12)]
blocks = [0] * 13 + [1] * 13
y = [round(100 + 4 * D12[0][i] - 3 * D12[5][i] + 2 * D12[9][i] - 2.5 * D12[0][i] ** 2 + 5 * blocks[i] + rng.gauss(0, 1), 1) for i in range(26)]
case('Twelve factors in two blocks', y, D12, candidates(12, True, False), selection=AICC, blocks=blocks)
case('Twelve factors in two blocks stepwise at 0.05', y, D12, candidates(12, True, False),
     selection={'method': 'stepwise', 'alphaEnter': 0.05, 'alphaRemove': 0.05}, blocks=blocks)
# A two-level factor beside five of three levels, with a mirrored pair at the center.
C8 = [r for row in conference(7) for r in (row, [-v for v in row])]
mixed = [[(row[j] if row[j] or j != 3 else (1 if i % 2 == 0 else -1)) for i, row in enumerate(C8)] + ([0, 0] if j != 3 else [1, -1]) for j in range(6)]
y = [round(12 + 1.2 * mixed[3][i] + 0.9 * mixed[0][i] + 0.8 * mixed[0][i] * mixed[3][i] + rng.gauss(0, 0.2), 2) for i in range(18)]
case('A factor of two levels', y, mixed, [t for t in candidates(6) if t != [3, 3]], selection=AICC,
     ranges=[[1, 3], [5, 7], [2, 6], None, [0, 1], [10, 20]])
# A 12-run Plackett-Burman design of eleven factors, every degree of freedom taken: Lenth's method;
# and its interactions, each partly aliased, chosen by AICc.
first = [1, 1, -1, 1, 1, 1, -1, -1, -1, 1, -1]
pb_rows = [first[-i:] + first[:-i] if i else first for i in range(11)] + [[-1] * 11]
PB = [[row[j] for row in pb_rows] for j in range(11)]
y = [round(20 + 2 * PB[0][r] - 1.5 * PB[3][r] + 1.2 * PB[0][r] * PB[3][r] + rng.gauss(0, 0.3), 2) for r in range(12)]
out = case('A saturated 12-run Plackett-Burman design', y, PB, candidates(11, False, False))
check(out['fit']['lenth'] is not None, "Lenth's method on a saturated design")
case('The Plackett-Burman design with interactions by AICc', y, PB, candidates(11, False, True), selection=AICC)
case('The Plackett-Burman design with interactions by BIC', y, PB[:6], candidates(6, False, True), selection={'method': 'forwardBic'})
# Nothing matters: the model of no term.
y = [round(50 + rng.gauss(0, 1), 1) for _ in range(17)]
out = case('Noise alone by AICc', y, TABS, candidates(6), selection={'method': 'forwardAicc', 'hierarchical': True})
case('Noise alone, a strict stepwise', y, TABS, candidates(6), selection={'method': 'stepwise', 'alphaEnter': 0.0001, 'alphaRemove': 0.0001})
# Runs off their planned levels, a run missing, and values far from 1.
off = [list(f) for f in TABS]
off[0][3], off[2][10], off[5][0] = 1.1, 0.15, -0.9
kept = [i for i in range(17) if i != 6]
case('The battery tabs with three runs off their levels and one missing', [PEEL[i] for i in kept], [[f[i] for i in kept] for f in off],
     candidates(6), selection=AICC, ranges=TAB_RANGES)
case('The battery tabs a billion off', [v + 1e9 for v in PEEL], TABS, candidates(6), selection=AICC, ranges=TAB_RANGES)
case('The battery tabs times 1e150', [v * 1e150 for v in PEEL], TABS, candidates(6), selection=AICC)
case('The battery tabs times 1e-150', [v * 1e-150 for v in PEEL], TABS, candidates(6), selection={'method': 'stepwise'})

json.dump({'cases': CASES}, sys.stdout, indent=1, ensure_ascii=False, allow_nan=False)
print()
