"""Reference values for Stat > Predictive analytics > Decision tree (P12, the engine's
decision_tree.rs), in exact fractions.

The trees come from trees.py, which grows each node from the definition by brute force and prunes one
weakest link at a time. Everything after that is worked out here from its own definition (Breiman,
Friedman, Olshen and Stone, Classification and Regression Trees, 1984, chapter 3), with none of the
engine's short cuts: for each size and each fold the pruned tree is built outright and each row is run
down it by asking its questions; a price stands between two others when its square is at least their
product, so no square root is taken; and each error is a fraction. Only the standard errors, the
logarithms and the final numbers are rounded, from mpmath at 50 digits.

Second witnesses: scikit-learn's cost-complexity pruning path gives the same prices for the trees of
numbers that trees.py's comparison holds (it prunes classes on Gini's impurity, where this command
prunes on the share misclassified, as the book does), and its roc_auc_score, confusion_matrix,
r2_score and mean_absolute_error the same accuracy.

The Learn article's 20 pouches are worked by hand there; scikit-learn's documentation prints the iris
tree (see trees.py); and published() holds a cross-validated sequence and a tree with given chances to
what the rpart package prints, with the reason where one number differs.

The output is src/analyses/references/decision-tree.json. Run from the repository root:

    python3 scripts/references/decision_tree.py > src/analyses/references/decision-tree.json
"""
import json, os, random, sys
from fractions import Fraction as F

import numpy as np
from mpmath import mp, mpf
from sklearn.metrics import confusion_matrix, mean_absolute_error, r2_score, roc_auc_score
from sklearn.tree import DecisionTreeRegressor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from trees import Case, article, errors_saved, load_iris, random_case

mp.dps = 50
MOST_LEAVES = 200


def mpq(x):
    return mpf(x.numerator) / x.denominator


def links(nodes, drop):
    """Each node's price, the nested trees as sets of the nodes still split, and their prices."""
    alive = {k for k, n in enumerate(nodes) if 'split' in n}

    def branch(k):
        if k not in alive:
            return 1, F(0)
        sides = [branch(c) for c in nodes[k]['children']]
        return sum(s[0] for s in sides), drop[k] + sum(s[1] for s in sides)

    def below(k):
        return [] if k not in alive else [k] + [t for c in nodes[k]['children'] for t in below(c)]

    trees, alpha = [(F(0), frozenset(alive))], F(0)
    while 0 in alive:
        prices = {k: branch(k)[1] / (branch(k)[0] - 1) for k in below(0)}
        weakest = min(prices.values())
        for k in [k for k, v in prices.items() if v == weakest]:
            alive -= set(below(k))
        alive &= set(below(0))
        if weakest > alpha:
            alpha = weakest
            trees.append((alpha, frozenset(alive)))
        else:
            trees[-1] = (alpha, frozenset(alive))
    return trees


class Model:
    """A tree grown on some rows, and its nested smaller ones."""

    def __init__(self, columns, y, classes, chances, rows, options):
        n = len(y)
        counts = [0] * n
        for i in rows:
            counts[i] = 1
        self.weights = None
        if classes:
            of = [sum(y[i] == k for i in rows) for k in range(classes)]
            self.weights = [F(1)] * classes if chances is None else [F(p) * len(rows) / c if c else F(0) for p, c in zip(chances, of)]
        self.case = Case('', columns, y, classes, class_weight=self.weights, counts=counts, **options)
        self.nodes = self.case.grow()
        drop = errors_saved(self.case, self.nodes) if classes else [n.get('exact', F(0)) for n in self.nodes]
        self.weight = self.nodes[0]['weight']
        # Prices a unit of weight.
        self.trees = [(a / self.weight, alive) for a, alive in links(self.nodes, drop)]

    def leaf(self, i, alive):
        k = 0
        while k in alive:
            q = self.nodes[k]['split']
            v = self.case.level(q['predictor'], i)
            if v is None:
                left = q['missingLeft']
            elif 'recorded' in q:
                left = True
            elif 'at' in q:
                left = v <= q['at']
            else:
                left = v in q['left'] if v in q['present'] else q['largerLeft']
            k = self.nodes[k]['children'][0 if left else 1]
        return k

    def shares(self, k):
        by = [c * w for c, w in zip(self.nodes[k]['classes'], self.weights)]
        return [b / sum(by) for b in by]


def deal(rng, n, folds, y, groups):
    fold = [0] * n
    if groups:
        filled = [0] * folds
        for g in rng.permutation(max(groups) + 1):
            f = filled.index(min(filled))
            for i in range(n):
                if groups[i] == g:
                    fold[i] = f
                    filled[f] += 1
        return fold
    order = [int(i) for i in rng.permutation(n)]
    if y:
        order.sort(key=lambda i: y[i])
    for place, i in enumerate(order):
        fold[i] = place % folds
    return fold


def hold(rng, n, held, y, groups):
    if groups:
        out, rows = set(), 0
        order = [int(g) for g in rng.permutation(max(groups) + 1)]
        for g in order[:-1]:
            if rows >= held:
                break
            out.add(g)
            rows += groups.count(g)
        return [groups[i] in out for i in range(n)]
    order = [int(i) for i in rng.permutation(n)]
    if y:
        order.sort(key=lambda i: y[i])
    out = [False] * n
    for place, i in enumerate(order):
        out[i] = F((place + 1) * held, n).__floor__() > F(place * held, n).__floor__()
    return out


def measures(y, classes, weights, rows, values, shares):
    n = len(rows)
    own = [y[i] for i in rows]
    if not classes:
        off = [F(a) - v for a, v in zip(own, values)]
        mean = sum(map(F, own)) / n
        sst = sum((F(a) - mean) ** 2 for a in own)
        sse = sum(e * e for e in off)
        out = {'r2': float(1 - sse / sst) if sst else None, 'rmse': float(mp.sqrt(mpq(sse / n))), 'mae': float(sum(map(abs, off)) / n)}
        if sst and max(map(abs, own)) < 1e6:
            put = [float(v) for v in values]
            assert abs(r2_score(own, put) - out['r2']) < 1e-9 * max(1, abs(out['r2'])) and abs(mean_absolute_error(own, put) - out['mae']) < 1e-9 * out['mae'] + 1e-12
        return out
    table = [[sum(1 for a, v in zip(own, values) if a == r and v == c) for c in range(classes)] for r in range(classes)]
    assert (confusion_matrix(own, values, labels=range(classes)) == np.array(table)).all()
    least = F(1, 2 * n)
    out = {'table': table, 'wrong': sum(a != v for a, v in zip(own, values)),
           'error': float(sum(weights[a] for a, v in zip(own, values) if a != v) / n),
           'logLoss': float(sum(-mp.log(mpq(max(s[a], least))) for a, s in zip(own, shares)) / n), 'auc': None}
    if classes == 2 and 0 < sum(own) < n:
        events, others = [s[1] for a, s in zip(own, shares) if a], [s[1] for a, s in zip(own, shares) if not a]
        out['auc'] = float(sum(F(1) if e > o else F(1, 2) if e == o else F(0) for e in events for o in others) / (len(events) * len(others)))
        assert abs(roc_auc_score(own, [float(s[1]) for s in shares]) - out['auc']) < 1e-12
    return out


def run(name, columns, y, classes=0, prior='data', given=None, validation='folds', folds=10, share=.3, groups=None, seed=1,
        size='one-se', leaves=None, maxDepth=None, minSplit=2, minLeaf=1):
    """columns and y as trees.py has them, with None for a row to predict."""
    has = [any((c[2] if isinstance(c, tuple) else c)[i] is not None for c in columns) for i in range(len(y))]
    judged_by = groups if validation != 'none' else None
    used = [i for i in range(len(y)) if y[i] is not None and has[i] and (judged_by is None or judged_by[i] is not None)]
    open_rows = [i for i in range(len(y)) if y[i] is None and has[i]]
    pick = lambda c, rows: ('levels', c[1], [c[2][i] for i in rows]) if isinstance(c, tuple) else [c[i] for i in rows]
    x = [pick(c, used + open_rows) for c in columns]
    own = [y[i] for i in used]
    n = len(used)
    # The rows to predict have no part in any tree: their response is any at all.
    whole = own + [0] * len(open_rows)
    options = {'minSplit': minSplit, 'minLeaf': minLeaf}
    if maxDepth:
        options['maxDepth'] = maxDepth
    chances = weights = None
    if classes and prior == 'given':
        given = list(map(F, given))
    if classes:
        of = [own.count(k) for k in range(classes)]
        if prior == 'equal':
            chances = [F(1, classes)] * classes
        elif prior == 'given':
            chances = [g / sum(given) for g in given]
        weights = [F(1)] * classes if chances is None else [p * n / c for p, c in zip(chances, of)]
    codes = None
    if judged_by:
        names = sorted({judged_by[i] for i in used})
        codes = [names.index(judged_by[i]) for i in used]
    rng = np.random.default_rng(seed)
    trained = list(range(n))
    fold = None
    if validation == 'held':
        held = max(1, min(n - 2, int(np.floor(share * n + .5))))
        out = hold(rng, n, held, own if classes else None, codes)
        trained = [i for i in range(n) if not out[i]]
        # Folds of what is left choose the size.
        left = None if codes is None else [sorted({codes[i] for i in trained}).index(codes[i]) for i in trained]
        folds = min(folds, len(trained) if left is None else max(left) + 1)
        fold = dict(zip(trained, deal(rng, len(trained), folds, [own[i] for i in trained] if classes else None, left)))
    elif validation == 'folds':
        fold = dict(enumerate(deal(rng, n, folds, own if classes else None, codes)))

    def loss(i, m, k):
        v = m.nodes[k]['value']
        return (F(own[i]) - v) ** 2 if not classes else weights[own[i]] if own[i] != v else F(0)

    grown = {}

    def without(*folds_out):
        """The tree of the rows of every other fold."""
        key = frozenset(folds_out)
        if key not in grown:
            grown[key] = Model(x, whole, classes, chances, [i for i in trained if not fold or fold[i] not in key], options)
        return grown[key]

    def sizes_of(*folds_out):
        """The nested trees of every other fold's rows and, for each, the loss of each of those rows by
        the tree grown without its fold too."""
        model = without(*folds_out)
        trees = [t for t in model.trees if len(t[1]) + 1 <= MOST_LEAVES]
        losses = [[] for _ in trees]
        for i in trained if fold else []:
            if fold[i] not in folds_out:
                part = without(fold[i], *folds_out)
                for at in range(len(trees)):
                    # The tree for the price between this size's and the next one's.
                    alive = frozenset()
                    if at + 1 < len(trees):
                        alive = [t for t in part.trees if t[0] ** 2 <= trees[at][0] * trees[at + 1][0]][-1][1]
                    losses[at].append(loss(i, part, part.leaf(i, alive)))
        return trees, losses

    def choose(trees, losses, rows):
        """The size a choice takes, and what it rests on: each size's error and its standard error, the
        least one and how far it reaches."""
        errors = ses = best = limit = None
        if losses[0]:
            m = len(rows)
            means = [sum(line) / m for line in losses]
            guess = means[-1] if not classes else F(1)
            if not guess:
                return len(trees) - 1, None, None, None, None
            ses = [mp.sqrt(mpq(sum(v * v for v in together([v - e for v in line], rows)))) / m / mpq(guess) for line, e in zip(losses, means)]
            errors = [e / guess for e in means]
            best = max(at for at, e in enumerate(errors) if e == min(errors))
            limit = mpq(errors[best]) + ses[best]
        if size == 'leaves':
            chosen = next(at for at, t in enumerate(trees) if len(t[1]) + 1 <= leaves)
        elif not errors:
            chosen = 0
        elif size == 'smallest':
            chosen = best
        else:
            chosen = max(at for at, e in enumerate(errors) if mpq(e) <= limit + mpf(10) ** -30)
        return chosen, errors, ses, best, limit

    def together(values, rows):
        """A group's rows vary together: their sum stands for them."""
        if codes is None:
            return values
        return [sum(v for v, i in zip(values, rows) if codes[i] == g) for g in sorted({codes[i] for i in rows})]

    model = without()
    trees, losses = sizes_of()
    if not classes and prior == 'data' and all(not isinstance(c, tuple) and None not in c for c in x) and not model.case.tied and max(map(abs, own)) < 1e6:
        theirs = DecisionTreeRegressor(random_state=0, min_samples_split=max(2, minSplit), min_samples_leaf=minLeaf, max_depth=maxDepth, min_impurity_decrease=1e-12)
        grid = np.array(x, float).T[trained]
        path = theirs.cost_complexity_pruning_path(grid, np.array(own, float)[trained]).ccp_alphas
        assert np.allclose([a for a in path if a > 1e-12], [float(t[0]) for t in model.trees if t[0] > 0], rtol=1e-9), name
        run.checked += 1
    chosen, errors, ses, best, limit = choose(trees, losses, trained)
    alive = trees[chosen][1]

    # Each row judged, with the tree and the leaf it comes to: by folds, the tree the same choice makes of
    # the other folds' rows.
    ends = {}
    if validation == 'folds':
        for v in range(folds):
            theirs, off = sizes_of(v)
            keeps = theirs[choose(theirs, off, [i for i in trained if fold[i] != v])[0]][1]
            for i in range(n):
                if fold[i] == v:
                    ends[i] = without(v), without(v).leaf(i, keeps)
    elif validation == 'held':
        ends = {i: (model, model.leaf(i, alive)) for i in range(n) if out[i]}
    judged = sorted(ends)
    gain = None
    if judged:
        # Against one guess for every row, the root's.
        guessed = [loss(i, model, 0) for i in judged]
        less = [a - loss(i, *ends[i]) for a, i in zip(guessed, judged)]
        m, value = len(judged), sum(less) / len(judged)
        units = together([v - value for v in less], judged)
        whole_of = sum(guessed) / m if not classes else F(1)
        gain = {'value': float(value / whole_of),
                'error': float(mp.sqrt(mpq(sum(v * v for v in units) * F(len(units), len(units) - 1))) / m / mpq(whole_of)) if len(units) > 1 else None}
    root = model.nodes[0]

    def own_error(alive):
        total = F(0)
        for k in {model.leaf(i, alive) for i in trained}:
            node = model.nodes[k]
            by = node.get('classes')
            total += node['impurity'] if not classes else sum(c * w for j, (c, w) in enumerate(zip(by, model.weights)) if j != node['value'])
        return total / (root['weight'] if classes else root['impurity'])

    sizes = []
    for at, (alpha, kept) in enumerate(trees):
        price = alpha if classes else alpha * model.weight / root['impurity']
        sizes.append({'leaves': len(kept) + 1, 'alpha': float(price), 'own': float(own_error(kept)),
                      'error': float(errors[at]) if errors else None, 'se': float(ses[at]) if errors else None})

    # The chosen tree's nodes, level by level.
    order, at = [0], 0
    while at < len(order):
        if order[at] in alive:
            order.extend(model.nodes[order[at]]['children'])
        at += 1
    place = {k: i for i, k in enumerate(order)}
    nodes = []
    for k in order:
        node = model.nodes[k]
        size_of = model.case.size(node['rows'])
        entry = {'count': size_of, 'depth': node['depth'], 'question': None}
        if classes:
            entry.update({'class': node['value'], 'counts': node['classes'], 'shares': [float(s) for s in model.shares(k)]})
        else:
            entry.update({'mean': float(node['value']), 'sd': float(mp.sqrt(mpq(node['impurity'] / size_of)))})
        if k in alive:
            q = node['split']
            values = [model.case.level(q['predictor'], i) for i in node['rows']]
            question = {'predictor': q['predictor'], 'left': place[node['children'][0]], 'missingLeft': q['missingLeft'],
                        'missing': values.count(None), 'gain': float(node['exact'] / root['impurity'])}
            if 'at' in q:
                question.update(at=q['at'], below=max(v for v in values if v is not None and v <= q['at']), above=min(v for v in values if v is not None and v > q['at']))
            elif 'left' in q:
                question.update(present=q['present'], **{'in': q['left']})
            else:
                question['recorded'] = True
            entry['question'] = question
        nodes.append(entry)
    gains = [sum((model.nodes[k]['exact'] for k in alive if model.nodes[k]['split']['predictor'] == j), F(0)) for j in range(len(x))]
    total = sum(gains)
    ends_of = lambda rows, leaf: ([leaf(i)[0].nodes[leaf(i)[1]]['value'] for i in rows], [leaf(i)[0].shares(leaf(i)[1]) if classes else None for i in rows])
    fitted = measures(own, classes, weights, trained, *ends_of(trained, lambda i: (model, model.leaf(i, alive))))
    tested = measures(own, classes, weights, judged, *ends_of(judged, lambda i: ends[i])) if judged else None
    predicted = []
    for at, i in enumerate(open_rows):
        beyond = []
        for j in range(len(x)):
            v = model.case.level(j, n + at)
            seen = [model.case.level(j, i) for i in trained if model.case.level(j, i) is not None]
            if v is not None and (v not in seen if isinstance(x[j], tuple) else not seen or not min(seen) <= v <= max(seen)):
                beyond.append(j)
        predicted.append({'row': i, 'leaf': place[model.leaf(n + at, alive)], 'beyond': beyond})
    predictors = [{'codes': c[2], 'levels': c[1]} if isinstance(c, tuple) else {'values': c} for c in columns]
    given_input = {'predictors': predictors, 'prior': prior, 'given': given and [float(g) for g in given], 'maxDepth': maxDepth, 'minSplit': minSplit, 'minLeaf': minLeaf,
                   'validation': validation, 'folds': folds, 'share': share, 'groups': groups, 'seed': seed, 'size': size, 'leaves': leaves}
    given_input.update({'classes': y, 'classCount': classes} if classes else {'numbers': y})
    return {'name': name, 'input': given_input, 'expected': {
        'n': n, 'grownOn': len(trained), 'judgedOn': len(judged), 'sizes': sizes, 'best': best, 'limit': None if limit is None else float(limit),
        'chosen': chosen, 'nodes': nodes, 'importance': [float(g / total) if total else 0.0 for g in gains],
        'weights': [float(w) for w in weights] if classes else None, 'fitted': fitted, 'tested': tested, 'gain': gain, 'predicted': predicted}}


run.checked = 0


# The 50 states of the USA about 1975 (US Bureau of the Census, Statistical Abstract of the United
# States, 1977, as R's state.x77 gives it): income, then population, region, illiteracy, life
# expectancy, murders, high-school graduates and days of frost.
STATES = """
3624 3615 2 2.1 69.05 15.1 41.3 20; 6315 365 4 1.5 69.31 11.3 66.7 152; 4530 2212 4 1.8 70.55 7.8 58.1 15; 3378 2110 2
1.9 70.66 10.1 39.9 65; 5114 21198 4 1.1 71.71 10.3 62.6 20; 4884 2541 4 0.7 72.06 6.8 63.9 166; 5348 3100 1 1.1 72.48
3.1 56 139; 4809 579 2 0.9 70.06 6.2 54.6 103; 4815 8277 2 1.3 70.66 10.7 52.6 11; 4091 4931 2 2 68.54 13.9 40.6 60;
4963 868 4 1.9 73.6 6.2 61.9 0; 4119 813 4 0.6 71.87 5.3 59.5 126; 5107 11197 3 0.9 70.14 10.3 52.6 127; 4458 5313 3
0.7 70.88 7.1 52.9 122; 4628 2861 3 0.5 72.56 2.3 59 140; 4669 2280 3 0.6 72.58 4.5 59.9 114; 3712 3387 2 1.6 70.1
10.6 38.5 95; 3545 3806 2 2.8 68.76 13.2 42.2 12; 3694 1058 1 0.7 70.39 2.7 54.7 161; 5299 4122 2 0.9 70.22 8.5 52.3
101; 4755 5814 1 1.1 71.83 3.3 58.5 103; 4751 9111 3 0.9 70.63 11.1 52.8 125; 4675 3921 3 0.6 72.96 2.3 57.6 160; 3098
2341 2 2.4 68.09 12.5 41 50; 4254 4767 3 0.8 70.69 9.3 48.8 108; 4347 746 4 0.6 70.56 5 59.2 155; 4508 1544 3 0.6 72.6
2.9 59.3 139; 5149 590 4 0.5 69.03 11.5 65.2 188; 4281 812 1 0.7 71.23 3.3 57.6 174; 5237 7333 1 1.1 70.93 5.2 52.5
115; 3601 1144 4 2.2 70.32 9.7 55.2 120; 4903 18076 1 1.4 70.55 10.9 52.7 82; 3875 5441 2 1.8 69.21 11.1 38.5 80; 5087
637 3 0.8 72.78 1.4 50.3 186; 4561 10735 3 0.8 70.82 7.4 53.2 124; 3983 2715 2 1.1 71.42 6.4 51.6 82; 4660 2284 4 0.6
72.13 4.2 60 44; 4449 11860 1 1 70.43 6.1 50.2 126; 4558 931 1 1.3 71.9 2.4 46.4 127; 3635 2816 2 2.3 67.96 11.6 37.8
65; 4167 681 3 0.5 72.08 1.7 53.3 172; 3821 4173 2 1.7 70.11 11 41.8 70; 4188 12237 2 2.2 70.9 12.2 47.4 35; 4022 1203
4 0.6 72.9 4.5 67.3 137; 3907 472 1 0.6 71.64 5.5 57.1 168; 4701 4981 2 1.4 70.08 9.5 47.8 85; 4864 3559 4 0.6 71.72
4.3 63.5 32; 3617 1799 2 1.4 69.48 6.7 41.6 100; 4468 4589 3 0.7 72.48 3 54.5 149; 4566 376 4 0.6 70.29 6.9 62.9 173
"""

# 81 children after surgery of the spine (Chambers and Hastie, Statistical Models in S, 1992, as the
# rpart package gives it): whether a deformity stayed, then age in months, vertebrae and the first one.
KYPHOSIS = """
0 71 3 5; 0 158 3 14; 1 128 4 5; 0 2 5 1; 0 1 4 15; 0 1 2 16; 0 61 2 17; 0 37 3 16; 0 113 2 16; 1 59 6 12; 1 82 5 14;
0 148 3 16; 0 18 5 2; 0 1 4 12; 0 168 3 18; 0 1 3 16; 0 78 6 15; 0 175 5 13; 0 80 5 16; 0 27 4 9; 0 22 2 16; 1 105 6
5; 1 96 3 12; 0 131 2 3; 1 15 7 2; 0 9 5 13; 0 8 3 6; 0 100 3 14; 0 4 3 16; 0 151 2 16; 0 31 3 16; 0 125 2 11; 0 130 5
13; 0 112 3 16; 0 140 5 11; 0 93 3 16; 0 1 3 9; 1 52 5 6; 0 20 6 9; 1 91 5 12; 1 73 5 1; 0 35 3 13; 0 143 9 3; 0 61 4
1; 0 97 3 16; 1 139 3 10; 0 136 4 15; 0 131 5 13; 1 121 3 3; 0 177 2 14; 0 68 5 10; 0 9 2 17; 1 139 10 6; 0 2 2 17; 0
140 4 15; 0 72 5 15; 0 2 3 13; 1 120 5 8; 0 51 7 9; 0 102 3 13; 1 130 4 1; 1 114 7 8; 0 81 4 1; 0 118 3 16; 0 118 4
16; 0 17 4 10; 0 195 2 17; 0 159 4 13; 0 18 4 11; 0 15 5 16; 0 158 5 14; 0 127 4 12; 0 87 4 16; 0 206 4 10; 0 11 3 15;
0 178 4 15; 1 157 3 13; 0 26 7 13; 0 120 2 13; 1 42 7 6; 0 36 4 13
"""

read = lambda text: [list(map(float, row.split())) for row in text.split(';')]


def rpart_prices(model, floor):
    """Each question's price as rpart's partition.c works it out, from what its two sides hand up. A
    side hands up only the questions dearer than its own first one, so a branch between the two is
    left out of the average above it, and the price can come out a little low."""
    nodes, price, gone = model.nodes, {}, set()
    risk = lambda k: float(nodes[k]['impurity'] / model.weight)

    def branch(k, most):
        price[k] = floor
        if k not in model.trees[0][1] or min(risk(k), most) <= floor:
            return risk(k), 0
        own = risk(k)
        l, r = nodes[k]['children']
        left = branch(l, min(own, most) - floor)
        right = branch(r, min(max((own - left[0]) / (left[1] + 1), own - risk(l)), most) - floor)
        each = lambda: (own - left[0] - right[0]) / (left[1] + right[1] + 1)
        if price[r] > price[l]:
            if each() > price[l]:
                left = risk(l), 0
                if each() > price[r]:
                    right = risk(r), 0
        elif each() > price[r]:
            right = risk(r), 0
            if each() > price[l]:
                left = risk(l), 0
        price[k] = each()
        if price[k] <= floor:
            gone.add(k)
            return own, 0
        return left[0] + right[0], left[1] + right[1] + 1

    def settle(k, most):
        if k not in gone and price.get(k, floor) > floor:
            out[k] = min(price[k], most)
            for child in nodes[k]['children']:
                settle(child, out[k])

    out = {}
    branch(0, risk(0))
    settle(0, price[0])
    return out


def published():
    """Two results printed by the rpart package (Therneau and Atkinson), and why one number differs.

    Its tests (tests/testall.Rout.save, fit4) print the cross-validated sequence of a tree for the
    states' incomes with the ten folds given: the states in the order of their incomes, dealt out in
    turn. Our folds come from a seed, but a column of groups fixes them, ten groups in ten folds. The
    prices, sizes, own errors and leaves agree to every digit printed, and so do seven of the nine
    cross-validated errors and their standard errors, once measured as rpart does against the spread of
    all the rows, where ours are against guessing the mean on the same held-out rows (1.0157 of it).
    The sixth, 0.8289 where the exact one is 0.8355, comes from the price of one branch in the sixth
    fold: 0.0363 by rpart's shortcut (rpart_prices), 0.0372 by the definition, either side of the
    0.0364 it is judged at. The ninth is judged at the price rpart stops growing at, 0.01, where ours
    goes on to 0. With its shortcut and its stop all nine come out as printed.

    Its manual ("An Introduction to Recursive Partitioning Using the RPART Routines", the example of
    the kyphosis data) prints the first question with the classes as they came and with chances of
    0.65 and 0.35: the threshold, the rows on each side and the improvement."""
    rows = read(STATES)
    incomes = [r[0] for r in rows]
    x = [[r[j] for r in rows] for j in range(1, 8)]
    x[1] = ('levels', 4, [int(v) - 1 for v in x[1]])
    groups = [0] * 50
    for place, i in enumerate(sorted(range(50), key=lambda i: incomes[i])):
        groups[i] = place % 10
    states = run("the states' incomes, the folds of rpart's test", x, incomes, groups=groups, minSplit=10, minLeaf=3, size='leaves', leaves=9)
    table = [[.42831, 0, 1, 1.0157, .2265], [.13514, 1, .5717, .5948, .1747], [.06458, 2, .4365, .7005, .1802], [.05485, 3, .3720, .8606, .2299],
             [.05346, 4, .3171, .8494, .2297], [.02479, 5, .2637, .8289, .2644], [.01940, 6, .2389, .8196, .2641], [.01394, 7, .2195, .8196, .2641],
             [.01, 8, .2055, .8117, .2640]]
    model = Model(x, incomes, 0, None, list(range(50)), {'minSplit': 10, 'minLeaf': 3})
    parts = [Model(x, incomes, 0, None, [i for i in range(50) if groups[i] != f], {'minSplit': 10, 'minLeaf': 3}) for f in range(10)]
    risk = float(model.nodes[0]['impurity'] / 50)
    prices = sorted(set(rpart_prices(model, .01 * risk).values()), reverse=True) + [.01 * risk]
    theirs = [rpart_prices(part, .01 * risk) for part in parts]

    def own_se(at):
        """The standard error over the rows of the tree of so many questions, by the exact prices."""
        k, off = len(model.trees) - 1 - at, []
        for i in range(50):
            part = parts[groups[i]]
            alive = [t for t in part.trees if t[0] ** 2 <= model.trees[k][0] * model.trees[k + 1][0]][-1][1] if at else frozenset()
            off.append(float((F(incomes[i]) - part.nodes[part.leaf(i, alive)]['value']) ** 2))
        mean = sum(off) / 50
        return sum((v - mean) ** 2 for v in off) ** .5 / 50 / base

    base = sum(float((F(incomes[i]) - parts[groups[i]].nodes[0]['value']) ** 2) for i in range(50)) / 50
    for at, (printed, ours) in enumerate(zip(table, reversed(states['expected']['sizes']))):
        cp, splits, own, error, se = printed
        assert ours['leaves'] == splits + 1 and round(ours['own'], 4) == own and (at == 8 or round(ours['alpha'], 5) == cp), printed
        cut = (prices[at - 1] * prices[at]) ** .5 if at else 1e300
        off = []
        for i in range(50):
            part = parts[groups[i]]
            off.append(float((F(incomes[i]) - part.nodes[part.leaf(i, {k for k, v in theirs[groups[i]].items() if v > cut})]['value']) ** 2))
        mean = sum(off) / 50
        assert (round(mean / risk, 4), round(sum((v - mean) ** 2 for v in off) ** .5 / 50 / risk, 4)) == (error, se), printed
        # Our standard errors are over the whole groups that fix the folds; over the rows, as rpart takes
        # them, they come out as printed.
        if at not in (5, 8):
            assert round(ours['error'] * 1.01569735, 4) == error, printed
            assert round(own_se(at) * 1.01569735, 4) == se, printed
    leaves = sorted(round(node['mean']) for node in states['expected']['nodes'] if not node['question'])
    assert leaves == [3516, 3772, 3929, 4218, 4444, 4590, 4806, 5156, 5230]
    rows = read(KYPHOSIS)
    x, y = [[r[j] for r in rows] for j in (1, 2, 3)], [int(r[0]) for r in rows]
    out = [states]
    for more, at, left, improve in ((dict(), 8.5, 19, 6.762), (dict(prior='given', given=[.65, .35]), 12.5, 35, 10.90)):
        case = run('kyphosis, ' + ('the chances 0.65 and 0.35' if more else 'the classes as they came'), x, y, 2, minSplit=20, minLeaf=7, folds=9, seed=3, **more)
        node = Model(x, y, 2, [F(65, 100), F(35, 100)] if more else None, list(range(81)), {'minSplit': 20, 'minLeaf': 7}).nodes
        assert node[0]['split']['at'] == at and len(node[node[0]['children'][0]]['rows']) == left and abs(float(node[0]['exact']) - improve) < .005
        out.append(case)
    return out


def main():
    rng = random.Random(20270102)
    cases = []
    x, leak = article()
    # Three new pouches: one inside the data, one hotter than any, one with no dwell time.
    x = [x[0] + [170, 195, 160], x[1] + [.7, .5, None]]
    pouches = leak + [None] * 3
    add = lambda *a, **k: cases.append(run(*a, **k))
    add("the Learn article's 20 pouches, 10 folds", x, pouches, 2, minSplit=6, minLeaf=3)
    add('the pouches, the least error', x, pouches, 2, size='smallest', folds=5, seed=4)
    add('the pouches, 3 leaves, nothing held out', x, pouches, 2, size='leaves', leaves=3, validation='none')
    add('the pouches, grown in full, nothing held out', x, pouches, 2, validation='none')
    iris = load_iris()
    fisher = [[float(v) for v in iris.data[:, j]] for j in range(4)]
    kinds = [int(k) for k in iris.target]
    add("Fisher's irises, 10 folds", fisher, kinds, 3, minSplit=10, minLeaf=3)
    add("Fisher's irises, 40 held out", fisher, kinds, 3, minSplit=10, minLeaf=3, validation='held', share=40 / 150, seed=11)

    def made(name, n, kinds_, classes, missing=0.0, noise=.8, open_rows=3, change=None, **more):
        case = random_case(rng, name, n, kinds_, classes, missing=missing, noise=noise)
        y = list(case.y)
        for i in rng.sample(range(n), open_rows):
            y[i] = None
        columns = [('levels', c[1], c[2]) if isinstance(c, tuple) else list(c) for c in case.columns]
        if change:
            columns, y = change(columns, y)
        cases.append(run(name, columns, y, classes, **more))

    made('numbers on numbers', 70, ['wide', 'wide', 'few'], 0, minLeaf=3)
    made('numbers on numbers, the least error', 70, ['wide', 'few'], 0, minLeaf=2, size='smallest', folds=5)
    made('numbers on numbers and categories, missing values', 80, ['wide', 6, 'few', 9], 0, missing=.1, minLeaf=4, minSplit=10)
    made('numbers, a quarter held out', 80, ['wide', 5, 'few'], 0, minLeaf=3, validation='held', share=.25, size='smallest')
    made('numbers, folds by group', 60, ['wide', 4], 0, minLeaf=3, folds=6, groups=[i // 5 for i in range(60)])
    made('numbers, whole groups held out', 60, ['wide', 4], 0, minLeaf=3, validation='held', groups=[(i * 7) % 11 if i % 13 else None for i in range(60)])
    made('numbers, 4 leaves', 60, ['wide', 'few'], 0, minLeaf=3, folds=4, size='leaves', leaves=4)
    made('numbers, 2 questions deep', 60, ['wide', 'few', 3], 0, maxDepth=2, folds=5)
    made('two classes on categories, missing values', 80, [7, 'wide', 3], 2, missing=.12, minLeaf=3, minSplit=8)
    made('two classes, equal chances', 80, [4, 'wide'], 2, minLeaf=3, prior='equal', folds=8,
         change=lambda c, y: (c, [None if v is None else int(v and i % 3 > 0) for i, v in enumerate(y)]))
    made('two classes, given chances, folds by group', 72, ['few', 'wide'], 2, minLeaf=2, prior='given', given=[.95, .05], folds=6, groups=[i % 9 for i in range(72)], size='smallest')
    made('three classes on categories', 66, [5, 'wide', 4], 3, minLeaf=3, folds=5, missing=.08)
    made('three classes, given chances, held out', 80, ['wide', 'few'], 3, minLeaf=3, prior='given', given=[2, 1, 1], validation='held')
    made('nothing but noise', 60, ['wide', 5], 0, noise=40.0, minLeaf=5)
    made('nothing but noise, two classes', 60, ['wide', 5], 2, noise=40.0, minLeaf=5, folds=5)
    made('a billion off', 50, ['wide', 'few'], 0, minLeaf=4, folds=5,
         change=lambda c, y: ([[None if v is None else 1e9 + v / 1024 for v in c[0]], c[1]], [None if v is None else 1e9 + v for v in y]))
    made('near 1e150 and 1e-150', 50, ['wide', 'few'], 0, minLeaf=4, folds=5,
         change=lambda c, y: ([[v * 2.0**-498 for v in c[0]], [v * 2.0**498 for v in c[1]]], [None if v is None else v * 2.0**498 for v in y]))
    made('every row left out in turn', 24, ['wide', 'few'], 0, minLeaf=2, folds=20, open_rows=4)
    made('two classes, chances near the largest number', 60, ['wide', 4], 2, minLeaf=3, prior='given', given=[1.5e308, 1.2e308], folds=5)
    made('two classes, as many of each, folds by group', 80, ['few', 'wide'], 2, minLeaf=3, folds=5, groups=[i // 5 for i in range(80)], noise=2.0,
         change=lambda c, y: (c, [None if v is None else i // 5 % 2 for i, v in enumerate(y)]))
    made('three classes, whole groups held out', 72, ['wide', 4], 3, minLeaf=3, validation='held', folds=4, groups=[i // 4 for i in range(72)], seed=5)
    cases.extend(published())
    print(f'{len(cases)} cases, {run.checked} with scikit-learn\'s pruning path', file=sys.stderr)
    json.dump({'source': 'scripts/references/decision_tree.py (exact fractions and mpmath, checked against scikit-learn)', 'cases': cases}, sys.stdout, separators=(',', ':'))
    print()


if __name__ == '__main__':
    main()
