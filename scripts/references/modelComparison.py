"""Reference values for Stat > Predictive analytics > Automated model comparison (P12, the engine's
model_comparison.rs), worked out from the definitions.

Every candidate is worked out by a script of its own that shares nothing with the engine:

- the folds are dealt from NumPy's generator;
- the regressions by Gram and Schmidt in exact fractions, a column that depends on those before it left
  out, and by Newton's method on the logistic likelihood of two or more classes with mpmath at 40 digits.
  Whether that likelihood has a maximum at all is asked of a linear program (SciPy's HiGHS): it has none
  exactly when some direction raises no row's likelihood ratio against its own class and lowers one
  (Albert and Anderson, "On the existence of maximum likelihood estimates in logistic regression models",
  Biometrika 71, 1984, pp. 1-10);
- the decision tree by decision_tree.py's brute force, its size chosen with fold v left out by judging on
  every other fold u the trees grown without both;
- the random forest by randomForest.py's trees, every row down every tree, with the command's own draws;
- gradient boosting by gradientBoosting.py's rounds on 45-digit decimals, the rounds chosen without fold v
  as the tree's size is;
- the losses, their differences row by row (or added up over each whole group), the paired t test with
  Nadeau and Bengio's correction (Machine Learning 52, 2003, pp. 239-281, with one row judged for every
  K - 1 learned from), the one-sided one against guessing without it and Holm's p-values with mpmath, each
  tail from the regularized incomplete beta function; and the whole rule again without each fold, for the
  figure of the choice itself.

statsmodels and scikit-learn are second witnesses for the regressions (OLS, Logit and MNLogit where nothing
is aliased) and the accuracy (roc_auc_score, log_loss).

The output is src/analyses/references/model-comparison.json. Run from the repository root:

    python3 scripts/references/modelComparison.py > src/analyses/references/model-comparison.json
"""
import json, os, sys, warnings
from concurrent.futures import ProcessPoolExecutor
from decimal import Decimal as D
from fractions import Fraction as F
import math

import mpmath as mp
import numpy as np
import statsmodels.api as sm
from scipy.optimize import linprog
from sklearn.metrics import roc_auc_score

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import decision_tree, gradientBoosting, randomForest  # noqa: E402

mp.mp.dps = 40
REGRESSIONS = ['linear', 'interactions', 'quadratic']
ORDER = REGRESSIONS + ['tree', 'forest', 'boosting']


def real(v):
    return mp.mpf(v.numerator) / v.denominator if isinstance(v, F) else mp.mpf(str(v)) if isinstance(v, D) else mp.mpf(v)


class Failed(Exception):
    pass


# ---- The regressions ----

def terms_of(kind, numbers, factors):
    p = numbers + factors
    terms = [(j,) for j in range(p)]
    if kind != 'linear':
        terms += [(a, b) for a in range(p) for b in range(a + 1, p)]
    if kind == 'quadratic':
        terms += [(j, j) for j in range(numbers)]
    return terms


def expand(row, terms, levels):
    """A row's columns: 1, then each term's, a category by 0 and 1 for each level but its first."""
    def of(j):
        return [F(row[j])] if levels[j] is None else [F(row[j] == k) for k in levels[j][1:]]
    out = [F(1)]
    for term in terms:
        columns = [F(1)]
        for j in term:
            columns = [a * b for a in columns for b in of(j)]
        out += columns
    return out


def independent(rows):
    """The columns that do not depend on those before them, and the orthogonal ones they leave."""
    kept, basis = [], []
    for j in range(len(rows[0])):
        column = [row[j] for row in rows]
        left = list(column)
        for q, size in basis:
            pull = sum(a * b for a, b in zip(column, q)) / size
            left = [a - pull * b for a, b in zip(left, q)]
        size = sum(v * v for v in left)
        if size:
            kept.append(j)
            basis.append((left, size))
    return kept, basis


def least_squares(x, y, asked):
    kept, basis = independent(x)
    if len(kept) == 1:
        raise Failed('flat')
    if len(kept) + 1 > len(x):
        raise Failed('rows')
    # x's kept columns = Q R with R's diagonal 1: solve R b = the pulls of y.
    pulls = [sum(F(a) * b for a, b in zip(y, q)) / size for q, size in basis]
    r = [[sum(row[j] * v for row, v in zip(x, q)) / size for j in kept] for q, size in basis]
    b = [F(0)] * len(kept)
    for i in reversed(range(len(kept))):
        b[i] = pulls[i] - sum(r[i][j] * b[j] for j in range(i + 1, len(kept)))
    if len(x) > 2 * len(kept) and len(kept) == len(x[0]):
        theirs = sm.OLS(np.array(y, float), np.array([[float(v) for v in row] for row in x])).fit()
        put = theirs.predict(np.array([[float(v) for v in row] for row in asked]))
        own = [float(sum(c * row[j] for c, j in zip(b, kept))) for row in asked]
        assert np.allclose(put, own, rtol=1e-6, atol=1e-6 * max(map(abs, map(float, y)))), (put, own)
    return len(kept), [[sum(c * row[j] for c, j in zip(b, kept))] for row in asked]


def logistic(x, codes, classes, asked):
    if len(set(codes)) < classes:
        raise Failed('class')
    kept, basis = independent(x)
    if len(kept) == 1:
        raise Failed('flat')
    p = len(kept)
    # The basis scaled to size 1: the same fits, and a well-behaved Newton's method.
    q = [[real(v) / mp.sqrt(real(size)) for v in column] for column, size in basis]
    n = len(x)
    # A direction that raises no row's chance of another class over its own, and lowers one.
    grid = np.array([[float(c[i]) for c in q] for i in range(n)])
    apart = []
    for i, code in enumerate(codes):
        for other in range(classes):
            if other != code:
                line = np.zeros((classes, p))
                line[code] += grid[i]
                line[other] -= grid[i]
                apart.append(line[1:].ravel())
    apart = np.array(apart)
    found = linprog(-apart.sum(axis=0), A_ub=-apart, b_ub=np.zeros(len(apart)), bounds=(-1, 1), method='highs')
    assert found.status == 0
    if -found.fun > 1e-7:
        raise Failed('separated')
    m = (classes - 1) * p
    b = mp.matrix(m, 1)

    def chances(columns, b):
        scores = [mp.mpf(0)] + [mp.fsum(b[k * p + j] * columns[j] for j in range(p)) for k in range(classes - 1)]
        parts = [mp.exp(s) for s in scores]
        return [v / mp.fsum(parts) for v in parts]

    rows = [[c[i] for c in q] for i in range(n)]
    likelihood = lambda b: mp.fsum(mp.log(chances(row, b)[code]) for row, code in zip(rows, codes))
    now = likelihood(b)
    for _ in range(200):
        gradient, information = mp.matrix(m, 1), mp.matrix(m, m)
        for row, code in zip(rows, codes):
            pi = chances(row, b)
            for k in range(1, classes):
                pull = (code == k) - pi[k]
                for j in range(p):
                    gradient[(k - 1) * p + j] += pull * row[j]
                for l in range(1, classes):
                    bend = pi[k] * ((k == l) - pi[l])
                    for i in range(p):
                        for j in range(p):
                            information[(k - 1) * p + i, (l - 1) * p + j] += bend * row[i] * row[j]
        step = mp.lu_solve(information, gradient)
        share = mp.mpf(1)
        while True:
            then = likelihood(b + share * step)
            if then >= now - mp.mpf(10) ** -30:
                break
            share /= 2
        b, now = b + share * step, then
        if max(abs(v) for v in step) < mp.mpf(10) ** -25:
            break
    else:
        raise AssertionError('Newton did not settle')
    # An asked row in the basis: its kept columns through R, solved forward.
    r = [[real(sum(row[j] * v for row, v in zip(x, column)) / size) for j in kept] for column, size in basis]
    out = []
    for row in asked:
        columns = []
        for i, j in enumerate(kept):
            columns.append(real(row[j]) - mp.fsum(columns[h] * r[h][i] for h in range(i)))
        out.append(chances([c / mp.sqrt(real(size)) for c, (_, size) in zip(columns, basis)], b))
    if len(kept) == len(x[0]) and n > 3 * m and max(abs(v) for v in b) < 50:
        with warnings.catch_warnings():
            warnings.simplefilter('ignore')
            theirs = sm.MNLogit(np.array(codes), grid).fit(disp=0, method='newton', maxiter=200, tol=1e-14)
        assert abs(theirs.llf - float(now)) < 1e-6 * max(1, abs(float(now)))
    return len(kept), out


# ---- The comparison ----

def dealt(rng, n, folds, classes, groups):
    fold = [0] * n
    if groups:
        filled = [0] * folds
        for g in rng.permutation(max(groups) + 1):
            least = filled.index(min(filled))
            for i in range(n):
                if groups[i] == g:
                    fold[i] = least
                    filled[least] += 1
        return fold
    order = [int(i) for i in rng.permutation(n)]
    if classes:
        order.sort(key=lambda i: classes[i])
    for at, i in enumerate(order):
        fold[i] = at % folds
    return fold


def two_sided(t, nu):
    return mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True)


def differ(a, b, rows, fold, folds, groups, exact, beats):
    """The paired t test of two candidates' losses, one for each row: one-sided for whether a beats guessing,
    and otherwise two-sided, the variance times 1 + J/(K - 1) for J folds judged of the K dealt."""
    n = len(rows)
    room = lambda x, y: mp.mpf(10) ** -12 * (x + y) + mp.mpf(10) ** -13 * mp.sqrt(max(x, y)) * exact if exact else mp.mpf(10) ** -12 * (1 + x + y)
    d = {i: a[i] - b[i] if abs(a[i] - b[i]) > room(a[i], b[i]) else mp.mpf(0) for i in rows}
    mean = mp.fsum(d.values()) / n
    units = [[i for i in rows if groups[i] == g] for g in sorted({groups[i] for i in rows})] if groups else [[i] for i in rows]
    off = [mp.fsum(d[i] - mean for i in unit) for unit in units]
    judged = {fold[i] for i in rows}
    factor = 1 if beats else 1 + mp.mpf(len(judged)) / (folds - 1)
    se = mp.sqrt(factor * mp.mpf(len(units)) / (len(units) - 1) * mp.fsum(v * v for v in off)) / n
    if se < mp.mpf(10) ** -14 * abs(mean):
        se = mp.mpf(0)
    t = mean / se if se else None
    p = two_sided(t, len(units) - 1) if t is not None else mp.mpf(mean == 0)
    # What the units that differ could say at most, all of them on one side.
    least = mp.mpf(2) ** -sum(any(d[i] != 0 for i in unit) for unit in units)
    if beats:
        p = max(p / 2, least) if mean < 0 else 1 - p / 2
    else:
        p = max(p, min(2 * least, 1))
    return {'mean': mean, 'se': se, 't': t, 'p': p, 'better': sum(mp.fsum(d[i] for i in rows if fold[i] == k) < 0 for k in range(folds))}


def holm(tests):
    order = sorted((c for c, t in enumerate(tests) if t), key=lambda c: tests[c]['p'])
    most = mp.mpf(0)
    for at, c in enumerate(order):
        most = max(most, min((len(order) - at) * tests[c]['p'], mp.mpf(1)))
        tests[c]['adjusted'] = most
    return tests


def largest(shares):
    return next(k for k, s in enumerate(shares) if s >= max(shares) - mp.mpf(10) ** -9)


def solve(given):
    """The whole command, as the engine's output has it."""
    classes = given.get('classCount', 0) if given.get('classes') else 0
    response = given['classes'] if classes else given['numbers']
    raw = given['predictors']
    at = lambda j, i: raw[j]['values'][i] if 'values' in raw[j] else raw[j]['codes'][i]
    rows, p, folds, seed = len(response), len(raw), given['folds'], given['seed']
    some = [any(at(j, i) is not None for j in range(p)) for i in range(rows)]
    whole = [all(at(j, i) is not None for j in range(p)) for i in range(rows)]
    grouped = given.get('groups')
    used = [i for i in range(rows) if response[i] is not None and some[i] and (not grouped or grouped[i] is not None)]
    left_out = sum(v is not None for v in response) - len(used)
    gaps = 0
    if any(kind in given['candidates'] for kind in REGRESSIONS):
        gaps = sum(not whole[i] for i in used)
        used = [i for i in used if whole[i]]
    n = len(used)
    open_rows = [i for i in range(rows) if response[i] is None and some[i]]
    every = used + open_rows
    y = [response[i] for i in used]
    data = [[at(j, i) for j in range(p)] for i in every]
    groups = None
    if grouped:
        names = sorted({grouped[i] for i in used})
        groups = [names.index(grouped[i]) for i in used]
    rng = np.random.default_rng(seed)
    fold = dealt(rng, n, folds, y if classes else None, groups)
    parts = [[i for i in range(n) if fold[i] == k] for k in range(folds)]
    learned = [[i for i in range(n) if fold[i] != k] for k in range(folds)]
    found = []

    def candidate(kind, **more):
        found.append({'kind': kind, 'status': 'ok', 'same': None, 'failed': [], 'size': None, **more})
        return found[-1]

    # Guessing.
    mean = lambda part: [sum(F(y[i]) for i in part) / len(part)] if not classes else [F(sum(y[i] == k for i in part), len(part)) for k in range(classes)]
    candidate('guess', held=[mean(learned[fold[i]]) for i in range(n)], own=[mean(range(n))] * len(every))

    # The regressions, on the numbers and then the categories that have more than one level.
    numbers = [j for j in range(p) if 'values' in raw[j]]
    factors = [j for j in range(p) if 'values' not in raw[j]]
    there = {j: sorted({row[j] for row in data[:n]} - {None}) for j in factors}
    factors_in = [j for j in factors if len(there[j]) > 1]
    levels = [None] * len(numbers) + [there[j] for j in factors_in]
    short = [[row[j] for j in numbers + factors_in] for row in data]
    # The rows whose level no other fold has judge no model, when they are few.
    unseen = []
    if any(kind in given['candidates'] for kind in REGRESSIONS):
        for j in factors_in:
            for level in there[j]:
                its = [i for i in range(n) if data[i][j] == level]
                if len({fold[i] for i in its}) == 1:
                    unseen.append((j, level, its))
    aside = {i for _, _, its in unseen for i in its}
    left = [i for i in range(n) if i not in aside]
    set_aside = bool(aside) and 10 * len(aside) <= n and all(sum(fold[i] == k for i in left) > 1 for k in range(folds)) \
        and (not groups or len({groups[i] for i in left}) > 1)
    judged_rows = left if set_aside else list(range(n))
    judging = [[i for i in part if i in judged_rows] for part in parts]
    askable = [i for i, row in enumerate(data) if None not in row and all(row[j] in there[j] for j in factors)]
    for kind in REGRESSIONS:
        if kind not in given['candidates']:
            continue
        terms = terms_of(kind, len(numbers), len(factors_in))

        def fit(learn, asked):
            for j, codes in enumerate(levels):
                if codes and {short[i][j] for i in asked} - {short[i][j] for i in learn}:
                    raise Failed('level')
            x, new = ([expand(short[i], terms, levels) for i in part] for part in (learn, asked))
            own = [y[i] for i in learn]
            return logistic(x, own, classes, new) if classes else least_squares(x, own, new)
        if not terms:
            candidate(kind, status='failed', failed=[{'why': 'flat', 'folds': 0}])
            continue
        columns = len(expand(short[0], terms, levels))
        if columns > 300:
            candidate(kind, status='columns', size=columns)
            continue
        try:
            size, own = fit(list(range(n)), askable)
        except Failed as why:
            candidate(kind, status='failed', failed=[{'why': str(why), 'folds': 0}])
            continue
        same = [c['kind'] for c in found if c['kind'] in REGRESSIONS and c['status'] == 'ok' and c['size'] == size]
        if same:
            candidate(kind, status='same', same=same[0], size=size)
            continue
        entry = candidate(kind, size=size, own=[None] * len(every), held=[None] * n)
        for i, answer in zip(askable, own):
            entry['own'][i] = answer
        for k in range(folds):
            try:
                for i, answer in zip(judging[k], fit(learned[k], judging[k])[1]):
                    entry['held'][i] = answer
            except Failed as why:
                seen = [f for f in entry['failed'] if f['why'] == str(why)]
                if seen:
                    seen[0]['folds'] += 1
                else:
                    entry['failed'].append({'why': str(why), 'folds': 1})
                entry['status'] = 'failed'

    columns = [[row[j] for row in data] if 'values' in raw[j] else ('levels', raw[j]['levels'], [row[j] for row in data]) for j in range(p)]
    if 'tree' in given['candidates']:
        grown = {}

        def grow(*without):
            key = tuple(sorted(set(without)))
            if key not in grown:
                rows_in = [i for i in range(n) if fold[i] not in key]
                grown[key] = decision_tree.Model(columns, y + [0] * len(open_rows), classes, None, rows_in, {'minSplit': 10, 'minLeaf': 3})
            return grown[key]

        def loss(i, m, k):
            v = m.nodes[k]['value']
            return (F(y[i]) - v) ** 2 if not classes else F(y[i] != v)

        def plant(v):
            """The tree of every row but fold v's, its size by one standard error on the other folds."""
            model = grow(*([v] if v is not None else []))
            trees = model.trees
            judged = [i for i in range(n) if fold[i] != v]
            losses = []
            for step in range(len(trees)):
                line = []
                for i in judged:
                    part = grow(fold[i], *([v] if v is not None else []))
                    if step + 1 < len(trees):
                        square = trees[step][0] * trees[step + 1][0]
                        alive = [t for t in part.trees if t[0] ** 2 <= square][-1][1]
                    else:
                        alive = frozenset()
                    line.append(loss(i, part, part.leaf(i, alive)))
                losses.append(line)
            means = [sum(line) / len(judged) for line in losses]
            best = max(s for s, e in enumerate(means) if e == min(means))
            # A group's rows vary together: their sum stands for them.
            off, own = [v - means[best] for v in losses[best]], [groups[i] if groups else i for i in judged]
            se = mp.sqrt(real(sum(sum(v for v, h in zip(off, own) if h == g) ** 2 for g in set(own)) / len(judged) ** 2))
            chosen = max(s for s, e in enumerate(means) if real(e) <= real(means[best]) + se + mp.mpf(10) ** -30)
            return model, trees[chosen][1]

        def answer(planted, i):
            model, alive = planted
            leaf = model.leaf(i, alive)
            return model.shares(leaf) if classes else [model.nodes[leaf]['value']]
        each = [plant(v) for v in range(folds)]
        last = plant(None)
        candidate('tree', held=[answer(each[fold[i]], i) for i in range(n)], own=[answer(last, i) for i in range(len(every))], size=len(last[1]) + 1)

    if 'forest' in given['candidates']:
        study = randomForest.Study({'response': y + [None] * len(open_rows), 'classes': classes or None, 'trees': 300, 'seed': seed, 'groups': groups and groups + [None] * len(open_rows),
                                    'numbers': [columns[j] for j in numbers], 'categories': [{'levels': columns[j][1], 'codes': columns[j][2]} for j in factors]})
        # The predictors keep their own order in the draws.
        order = numbers + factors
        study.columns = lambda: [c[:n] if not isinstance(c, tuple) else (c[0], c[1], c[2][:n]) for c in columns]
        study.rows, study.new = data[:n], data[n:]
        assert study.n == n and sorted(order) == list(range(p))
        width = max(classes, 1)

        def forest(learn, asked, draws, importances=False):
            totals = [[F(0)] * width for _ in asked]
            for _ in range(300):
                counts = study.sample(learn, draws)
                tree = study.tree(learn, counts, draws)
                for total, i in zip(totals, asked):
                    for k, v in enumerate(tree.answer(data[i])):
                        total[k] += v
                if importances:
                    # The command's draws to trade the left-out rows' values.
                    for _ in {node['split']['predictor'] for node in tree.nodes if 'split' in node}:
                        draws.permutation(sum(c == 0 for c in counts))
            return [[v / 300 for v in total] for total in totals]
        held = [None] * n
        for k in range(folds):
            for i, a in zip(parts[k], forest(learned[k], parts[k], np.random.default_rng([seed, 2 + k]))):
                held[i] = a
        candidate('forest', held=held, own=forest(list(range(n)), range(len(every)), np.random.default_rng([seed, 1]), True), size=300)

    if 'boosting' in given['candidates']:
        options = {'depth': 3, 'leaves': None, 'minLeaf': 5, 'tries': None, 'share': 0.5, 'rate': 0.1}
        of = gradientBoosting
        scale = D(1) if classes else D(2) ** (math.frexp(max(abs(v - y[0]) for v in y))[1] - 1)
        whole_y = y + [0] * len(open_rows) if classes else [D(v) for v in y] + [D(0)] * len(open_rows)
        study = of.Study(columns, whole_y, classes, [F(1)] * classes if classes else None, options, of.UNIT / 10**12)
        study.scale, study.near_tie, study.bounded = scale, False, False
        everyone = list(range(len(every)))
        curve = lambda history, part: [sum(study.loss(scores[i], i) for i in part) for scores in history]
        add = lambda a, b: [u + v for u, v in zip(a, b)] if a else b
        without = [[] for _ in range(folds)]
        models = [study.boost(learned[v], 300, rng, everyone) for v in range(folds)]
        total = []
        for v in range(folds):
            total = add(total, curve(models[v][2], parts[v]))
        for v in range(1, folds):
            for u in range(v):
                history = study.boost([i for i in range(n) if fold[i] not in (u, v)], 300, rng, everyone)[2]
                without[v] = add(without[v], curve(history, parts[u]))
                without[u] = add(without[u], curve(history, parts[v]))
        rounds = [of.best_round(losses) for losses in without]
        show = lambda s: study.chances(s) if classes else [s[0]]
        held = [show(models[fold[i]][2][rounds[fold[i]]][i]) for i in range(n)]
        for v in range(folds):
            for _ in range(10 * p):
                rng.permutation(len(parts[v]))
        chosen = of.best_round(total)
        last = study.boost(list(range(n)), chosen, rng, everyone)
        candidate('boosting', held=held, own=[show(last[2][chosen][i]) for i in everyone], size=chosen)

    # The losses.
    m = len(judged_rows)
    wrong, least = given['measure'] == 'wrong', mp.mpf(1) / (2 * m)
    # Guessing names the commonest class of all the rows judged.
    common = max(range(classes), key=lambda k: (sum(y[i] == k for i in judged_rows), -k)) if classes else None
    exact = 0
    if not classes:
        exact = 2 ** (mp.mpf(math.frexp(max(abs(v - y[0]) for v in y))[1] - 1))
    for c in found:
        c['capped'] = c['bare'] = None
        if c['status'] == 'ok':
            c['held'] = [a and [real(v) for v in a] for a in c['held']]
            c['own'] = [a and [real(v) for v in a] for a in c['own']]
            names = lambda a: common if c['kind'] == 'guess' else largest(a)
            own = lambda i, a: (real(F(y[i])) - a[0]) ** 2 if not classes else mp.mpf(names(a) != y[i]) if wrong else -mp.log(max(a[y[i]], least))
            c['losses'] = {i: own(i, c['held'][i]) for i in judged_rows}
            if classes and c['kind'] in REGRESSIONS + ['boosting']:
                chances = [c['held'][i][y[i]] for i in judged_rows]
                if min(chances) < least:
                    bare = -mp.fsum(mp.log(max(v, mp.mpf(sys.float_info.min))) for v in chances) / m
                    c['capped'], c['bare'] = {'rows': sum(v < least for v in chances), 'loss': bare}, None if wrong else bare
    judged = [c for c, entry in enumerate(found) if entry['status'] == 'ok']
    alpha = given['alpha']

    def verdict(rows):
        """The best, each one against it and against guessing, and the one suggested, by the rows given."""
        total = {c: mp.fsum(found[c]['losses'][i] for i in rows) for c in judged}
        low = min(total.values())
        best = next(c for c in judged if total[c] <= low * (1 + mp.mpf(10) ** -12))
        against = lambda other, guessing: holm([differ(found[c]['losses'], found[other]['losses'], rows, fold, folds, groups, exact, guessing)
                                                if c != other and c in judged else None for c in range(len(found))])
        of_best, of_guess = against(best, False), against(0, True)
        beats = [bool(of_guess[c] and of_guess[c]['adjusted'] < alpha and (found[c]['bare'] is None or found[c]['bare'] < total[0] / len(rows)))
                 for c in range(len(found))]
        told = [bool(t and t['adjusted'] < alpha) for t in of_best]
        suggested = next(c for c in judged if c == best or beats[c] and not told[c]) if any(beats) else None
        return total, best, of_best, of_guess, beats, told, suggested
    total, best, of_best, of_guess, beats, told, suggested = verdict(judged_rows)
    order = sorted(judged, key=lambda c: (c != best, total[c]))
    picks = [verdict([i for i in judged_rows if fold[i] != v])[-1] or 0 for v in range(folds)]
    as_loss = lambda v: mp.sqrt(v) if not classes else v
    by_class = None
    if classes and not wrong and suggested is None:
        kept = [(c.get('losses'), c['bare']) for c in found]
        for c in found:
            if c['status'] == 'ok':
                c['losses'], c['bare'] = {i: mp.mpf((common if c['kind'] == 'guess' else largest(c['held'][i])) != y[i]) for i in judged_rows}, None
        by_class = verdict(judged_rows)[-1]
        for c, (losses, bare) in zip(found, kept):
            c['losses'], c['bare'] = losses, bare

    def fit(entry, answers, rows):
        answers, n = [answers[i] for i in rows], len(rows)
        if not classes:
            own = [real(F(y[i])) for i in rows]
            middle = mp.fsum(own) / n
            off = [a - b[0] for a, b in zip(own, answers)]
            return {'r2': 1 - mp.fsum(e * e for e in off) / mp.fsum((a - middle) ** 2 for a in own), 'rmse': mp.sqrt(mp.fsum(e * e for e in off) / n),
                    'mae': mp.fsum(abs(e) for e in off) / n}
        own, least = [y[i] for i in rows], mp.mpf(1) / (2 * n)
        missed = sum((common if entry['kind'] == 'guess' else largest(a)) != k for a, k in zip(answers, own))
        area = None
        if classes == 2:
            ones, zeros = [a[1] for a, k in zip(answers, own) if k], [a[1] for a, k in zip(answers, own) if not k]
            near = mp.mpf(10) ** -13
            area = mp.mpf(sum(2 * (a > b + near) + (abs(a - b) <= near) for a in ones for b in zeros)) / (2 * len(ones) * len(zeros))
            assert abs(float(area) - roc_auc_score(own, [round(float(a[1]), 12) for a in answers])) < 1e-9
        return {'wrong': missed, 'error': mp.mpf(missed) / n, 'logLoss': -mp.fsum(mp.log(max(a[k], least)) for a, k in zip(answers, own)) / n, 'auc': area}

    out = []
    for c, entry in enumerate(found):
        ok = entry['status'] == 'ok'
        out.append({'kind': entry['kind'], 'status': entry['status'], 'same': entry['same'], 'failed': entry['failed'], 'size': entry['size'],
                    'own': fit(entry, entry['own'], range(n)) if ok else None, 'held': fit(entry, entry['held'], judged_rows) if ok else None,
                    'folds': [as_loss(mp.fsum(entry['losses'][i] for i in part) / len(part)) for part in judging] if ok else None,
                    'loss': as_loss(total[c] / m) if ok else None, 'best': of_best[c], 'guess': of_guess[c],
                    'beats': beats[c] if ok else None, 'told': told[c] if ok else None, 'capped': entry['capped']})
    shown = suggested if suggested is not None else next((c for c in order if c), None)
    drawn = None
    if shown is not None:
        held = found[shown]['held']
        if classes:
            table = [[sum(y[i] == a and largest(held[i]) == b for i in judged_rows) for b in range(classes)] for a in range(classes)]
            drawn = {'of': shown, 'table': table}
        else:
            drawn = {'of': shown, 'every': 1, 'at': [[used[i], y[i], held[i][0]] for i in judged_rows]}
    predicted = []
    for at_row, i in enumerate(open_rows):
        row, past = data[n + at_row], []
        for j, v in enumerate(row):
            seen = [r[j] for r in data[:n] if r[j] is not None]
            if v is not None and (v not in seen if 'codes' in raw[j] else not min(seen) <= v <= max(seen)):
                past.append(j)
        say = lambda c: None if c is None or found[c]['own'][n + at_row] is None else (found[c]['own'][n + at_row] if classes else found[c]['own'][n + at_row][0])
        predicted.append({'row': i, 'suggested': say(suggested), 'best': say(best), 'beyond': past})
    return {'n': n, 'leftOut': left_out, 'gaps': gaps, 'counts': [y.count(k) for k in range(classes)], 'judged': m, 'folds': [len(part) for part in judging],
            'groups': groups and max(groups) + 1, 'units': len({groups[i] for i in judged_rows}) if groups else m,
            'unseen': {'aside': set_aside, 'rows': len(aside), 'of': [{'predictor': j, 'level': level, 'rows': len(its)} for j, level, its in unseen]} if unseen else None,
            'repeats': 0 if groups or not numbers else sum(sum(row == other for other in data[:n]) > 1 for row in data[:n]),
            'candidates': out, 'order': order, 'best': best, 'suggested': suggested, 'byClass': by_class,
            'picked': {'loss': as_loss(mp.fsum(found[c]['losses'][i] for v, c in enumerate(picks) for i in judging[v]) / m), 'picks': [picks.count(c) for c in range(len(found))]},
            'drawn': drawn, 'predicted': predicted, 'predictedOf': len(open_rows)}


def plain(v):
    if isinstance(v, dict):
        return {k: plain(w) for k, w in v.items()}
    if isinstance(v, (list, tuple)):
        return [plain(w) for w in v]
    return float(v) if isinstance(v, mp.mpf) else v


# ---- The cases ----

def made(seed, n, kinds, classes=0, noise=1.0, open_rows=2, missing=0.0, bend=0.0, digits=2, shift=0.0, scale=1.0, clear=1.0):
    """Predictors of the kinds given (a number, or a count of levels) and a response of their sum, the
    first two's product and the first's square."""
    rng = np.random.default_rng(seed)
    total = n + open_rows
    predictors, effect = [], np.zeros(total)
    numbers = []
    for j, kind in enumerate(kinds):
        if kind == 'number':
            v = np.round(rng.uniform(0, 10, total), 1)
            effect += (0.6 - 0.25 * j) * v
            numbers.append(v)
            values = v.tolist()
        else:
            v = rng.integers(0, kind, total)
            effect += 1.5 * (v == kind - 1)
            values = v.tolist()
        if missing:
            values = [None if u < missing else w for u, w in zip(rng.uniform(size=total), values)]
        predictors.append({'values': values} if kind == 'number' else {'levels': kind, 'codes': values})
    if bend:
        effect += bend * (numbers[0] - 5) ** 2 / 5 - bend * numbers[0] * numbers[-1] / 8
    y = clear * effect + noise * rng.normal(size=total)
    if classes:
        cuts = np.quantile(y[:n], np.linspace(0, 1, classes + 1)[1:-1])
        y = np.searchsorted(cuts, y).tolist()
        return {'predictors': predictors, 'classes': y[:n] + [None] * open_rows, 'classCount': classes}
    y = np.round(shift + scale * y, digits).tolist()
    return {'predictors': predictors, 'numbers': y[:n] + [None] * open_rows}


def cases():
    base = {'measure': 'loss', 'folds': 5, 'alpha': 0.05, 'seed': 1, 'groups': None}
    add = lambda name, data, candidates, **more: out.append((name, {**base, **data, 'candidates': candidates, **more}))
    out = []
    quick = ['linear', 'interactions', 'quadratic', 'tree']
    add('a number: a line and noise', made(1, 60, ['number', 'number', 3]), quick, folds=10, seed=3)
    add('a number: a bend', made(2, 50, ['number', 'number'], bend=1.0, noise=0.5), quick)
    add('a number: nothing to find', made(3, 40, ['number', 'number', 2], noise=6.0, clear=0.0), quick, seed=8)
    add('a number: every candidate', made(4, 32, ['number', 'number', 3], bend=0.8), ORDER, folds=3, seed=5)
    add('a number: trees alone, with gaps', made(5, 30, ['number', 3, 'number'], missing=0.15, open_rows=4), ['tree', 'forest', 'boosting'], folds=3, seed=11)
    add('a number: gaps, and regressions', made(6, 40, ['number', 4], missing=0.12, open_rows=5), ['linear', 'tree'], seed=4)
    data = made(7, 45, ['number', 'number'], noise=2.0)
    add('a number: groups', {**data, 'groups': [i // 3 if i < 45 else None for i in range(47)]}, quick)
    add('a number: uneven groups with one unknown', {**data, 'groups': [None if i == 7 else [0, 1, 1, 2, 3, 3, 3, 4, 5, 6, 6][i % 11] for i in range(47)]}, quick, folds=4)
    data = made(8, 30, ['number', 6], open_rows=0)
    data['predictors'][1]['codes'] = [5 if i == 4 else c % 5 for i, c in enumerate(data['predictors'][1]['codes'])]
    add('a number: a level one fold alone has', data, ['linear', 'interactions', 'tree'])
    data = made(9, 14, ['number', 'number', 'number'])
    add('a number: more coefficients than rows', data, quick, folds=7)
    data = made(10, 36, ['number', 'number'])
    data['predictors'].append({'values': [round(2 * v + 1, 1) for v in data['predictors'][0]['values']]})
    data['predictors'].append({'levels': 3, 'codes': [1] * 38})
    add('a number: aliased and constant predictors', data, quick)
    data = made(11, 40, [2, 3], open_rows=1)
    add('a number: categories alone', data, quick, folds=4)
    add('a number: a million off', made(12, 40, ['number', 'number'], shift=1e6, digits=3), quick)
    add('a number: small values', made(13, 40, ['number', 'number'], scale=1e-7, digits=9), quick)
    add('two classes: a line', made(20, 60, ['number', 'number', 2], classes=2, noise=2.0), quick, seed=2)
    add('two classes: the share wrong', made(20, 60, ['number', 'number', 2], classes=2, noise=2.0), quick, seed=2, measure='wrong')
    add('two classes: separated', made(22, 26, ['number', 'number'], classes=2, noise=0.7), quick)
    add('two classes: separated in some folds', made(38, 30, ['number', 'number'], classes=2), quick)
    add('two classes: every candidate', made(23, 40, ['number', 'number'], classes=2, noise=2.5), ORDER, folds=3, seed=9)
    add('two classes: nothing to find', made(24, 50, ['number', 2], classes=2, clear=0.0), ['linear', 'tree'], folds=10)
    add('three classes', made(25, 60, ['number', 'number'], classes=3, noise=2.5), ['linear', 'quadratic', 'tree'])
    add('three classes: trees, by the share wrong', made(26, 36, ['number', 4], classes=3, noise=1.5, missing=0.1, open_rows=3), ['tree', 'forest', 'boosting'], folds=3, measure='wrong')
    data = made(27, 60, ['number', 6], classes=2, noise=1.5, open_rows=1)
    data['predictors'][1]['codes'] = [5 if i in (3, 4, 5) else c % 5 for i, c in enumerate(data['predictors'][1]['codes'])]
    add('two classes: groups, and a level one group alone has', {**data, 'groups': [i // 3 if i < 60 else None for i in range(61)]}, ['linear', 'tree'])
    data = made(28, 30, ['number', 9], open_rows=0)
    data['predictors'][1]['codes'] = [5 + i % 4 if i % 6 == 4 else c % 5 for i, c in enumerate(data['predictors'][1]['codes'])]
    add('a number: levels one fold alone has, too many rows of them', data, ['linear', 'tree'], folds=3)
    data = made(29, 90, ['number', 'number'], classes=2, noise=1.2)
    data['classes'] = [None if k is None else 1 - k if i in (11, 40, 77) else k for i, k in enumerate(data['classes'])]
    add('two classes: chances too sure', data, ['quadratic', 'boosting'], folds=3)
    data = made(30, 48, ['number', 'number'], classes=2, noise=3.0)
    data['classes'] = [None if k is None else int(k and i % 4 != 0) for i, k in enumerate(data['classes'])]
    add('two classes: a rarer class, by the share wrong', data, quick, folds=3, measure='wrong')
    pressure, speed = [56 + i * 7 % 30 for i in range(60)], [(22 + i * 11 % 19) / 10 for i in range(60)]
    leaks = [int(pressure[i] < 65 or (i % 2 == 1 and speed[i] > 3.4)) for i in range(60)]
    data = {'predictors': [{'values': pressure}, {'values': speed}, {'levels': 2, 'codes': [i % 2 for i in range(60)]}], 'classes': leaks, 'classCount': 2}
    add('two classes: the classes named and not their chances', data, ['linear', 'tree'])
    return out


def main():
    given = cases()
    if len(sys.argv) > 1:
        given = [case for case in given if sys.argv[1] in case[0]]
    with ProcessPoolExecutor(max_workers=int(os.environ.get('STATLAB_REFERENCE_JOBS', '0')) or os.cpu_count()) as pool:
        solved = list(pool.map(solve_plain, [case[1] for case in given]))
    json.dump({'source': 'scripts/references/modelComparison.py (exact fractions, mpmath and the brute-force growers, checked against statsmodels and scikit-learn)',
               'cases': [{'name': name, 'input': data, 'expected': expected} for (name, data), expected in zip(given, solved)]}, sys.stdout, separators=(',', ':'))
    print()


def solve_plain(given):
    return plain(solve(given))


if __name__ == '__main__':
    main()
