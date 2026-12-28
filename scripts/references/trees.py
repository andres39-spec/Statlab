"""Reference values for the tree grower (P12, crates/statlab-core/src/trees/), by brute force in
exact fractions.

Every node is worked out from the definition (Breiman, Friedman, Olshen and Stone, Classification
and Regression Trees, 1984): each threshold between two consecutive distinct values and each subset
of a category's levels is tried in turn, its two sides' impurities added up from their rows, with
nothing carried over from one candidate to the next, where the engine sorts once and keeps running
sums. For numbers and for two classes the best of all subsets is checked to be the best cut of the
levels in the order of their means, the theorem the engine rests on (Fisher, "On grouping for
maximum homogeneity", JASA 53, 1958, pp. 789-798; Breiman et al., section 4.2.2). The rules for ties,
missing values and limits are those trees/mod.rs and grow.rs write down.

Pruning is checked twice: by weakest-link cutting in fractions, one link at a time over the whole
tree, and by the definition itself, the least R(T) + alpha |T| over every subtree, by size (a dynamic
programme over the tree gives the lowest risk of each size).

Checked against scikit-learn, whose rules are the same where its data are (it reads predictors as
32-bit floats, breaks ties at random and splits without a gain, so it is held to the cases whose
values stay apart in 32 bits and whose trees no tie decided, and its least gain set just above 0): the rows of every
leaf of 160 seeded random trees, with limits, class weights, missing values, two-class and number
targets on categories; and the iris tree its own documentation prints (Fisher, "The use of multiple
measurements in taxonomic problems", Annals of Eugenics 7, 1936, pp. 179-188).

The output is src/analyses/references/trees.json. Run from the repository root:

    python3 scripts/references/trees.py > src/analyses/references/trees.json
"""
import itertools, json, math, random, sys
from fractions import Fraction as F

import numpy as np
from sklearn.datasets import load_iris
from sklearn.tree import DecisionTreeClassifier, DecisionTreeRegressor

TIE = F(1, 10**10)
EXHAUSTIVE = 10


class Case:
    """Columns: lists of numbers with None for missing, or ('levels', count, codes)."""

    def __init__(self, name, columns, y, classes=0, class_weight=None, weight=None, counts=None, seed=None, **options):
        self.name, self.columns, self.y, self.classes = name, columns, y, classes
        self.class_weight = class_weight or [1.0] * classes
        self.weight = weight
        self.counts = counts or [1] * len(y)
        self.seed, self.options = seed, options
        self.tied = False

    def impurity(self, rows):
        """The weight times Gini's impurity, or the weighted squares about the mean, with the weight."""
        if self.classes:
            by = [F(0)] * self.classes
            for i in rows:
                by[self.y[i]] += self.counts[i] * F(self.class_weight[self.y[i]])
            w = sum(by)
            return (w - sum(b * b for b in by) / w, w) if w else (F(0), F(0))
        w = [self.counts[i] * F(self.weight[i] if self.weight else 1) for i in rows]
        total = sum(w)
        if not total:
            return F(0), F(0)
        mean = sum(a * F(self.y[i]) for a, i in zip(w, rows)) / total
        return sum(a * (F(self.y[i]) - mean) ** 2 for a, i in zip(w, rows)), total

    def value(self, rows):
        if self.classes:
            by = [sum(self.counts[i] for i in rows if self.y[i] == k) * F(self.class_weight[k]) for k in range(self.classes)]
            return by.index(max(by))
        w = [self.counts[i] * F(self.weight[i] if self.weight else 1) for i in rows]
        return sum(a * F(self.y[i]) for a, i in zip(w, rows)) / sum(w) if sum(w) else F(0)

    def size(self, rows):
        return sum(self.counts[i] for i in rows)

    def level(self, p, i):
        """A value as a hashable thing, None when missing."""
        c = self.columns[p]
        return c[2][i] if isinstance(c, tuple) else c[i]

    def candidates(self, p, rows):
        """(question, the rows sent left) in the order ties are settled in."""
        c = self.columns[p]
        gone = [i for i in rows if self.level(p, i) is None]
        here = [i for i in rows if self.level(p, i) is not None]
        if not isinstance(c, tuple):
            values = sorted({c[i] for i in here})
            for a, b in zip(values, values[1:]):
                middle = float((F(a) + F(b)) / 2)
                t = middle if a <= middle < b else a
                left = [i for i in here if c[i] <= t]
                yield {'at': t, 'missingLeft': False}, left
                if gone:
                    yield {'at': t, 'missingLeft': True}, sorted(left + gone)
            if gone and here:
                yield {'recorded': True, 'missingLeft': False}, here
            return
        codes = sorted({c[2][i] for i in here}) + ([None] if gone else [])
        rows_of = {k: [i for i in rows if c[2][i] == k] for k in codes}

        def question(side):
            left = sorted(i for k in side for i in rows_of[k])
            return {'left': sorted(k for k in side if k is not None), 'present': [k for k in codes if k is not None], 'missingLeft': None in side}, left

        if self.classes > 2 and len(codes) <= EXHAUSTIVE:
            for mask in range(2 ** (len(codes) - 1) - 1):
                yield question([codes[0]] + [k for j, k in enumerate(codes[1:]) if mask >> j & 1])
            return
        for k in range(self.classes if self.classes > 2 else 1):
            if self.classes > 2:
                place = lambda r: self.share(r, k)
            elif self.classes == 2:
                place = lambda r: F(sum(self.counts[i] for i in r if self.y[i] == 1), self.size(r))
            else:
                place = lambda r: self.value(r)
            order = sorted(codes, key=lambda code: (place(rows_of[code]), codes.index(code)))
            for cut in range(1, len(order)):
                side = order[:cut]
                if self.classes > 2 and codes[0] not in side:
                    side = order[cut:]
                yield question(side)

    def share(self, rows, k):
        by = [sum(self.counts[i] for i in rows if self.y[i] == j) * F(self.class_weight[j]) for j in range(self.classes)]
        return by[k] / sum(by)

    def every_subset(self, p, rows):
        c = self.columns[p]
        codes = sorted({c[2][i] for i in rows}, key=lambda k: (k is None, k))
        for size in range(1, len(codes)):
            for side in itertools.combinations(codes, size):
                yield [i for i in rows if c[2][i] in side]

    def gain(self, rows, left):
        """The fall in impurity, or None where a side is too small or weighs nothing."""
        inside = set(left)
        right = [i for i in rows if i not in inside]
        least = self.options.get('minLeaf', 1)
        if self.size(left) < least or self.size(right) < least:
            return None
        (a, wa), (b, wb), (whole, _) = self.impurity(left), self.impurity(right), self.impurity(rows)
        return whole - a - b if wa and wb else F(0)

    def split(self, rows, depth, rng):
        whole, w = self.impurity(rows)
        o = self.options
        size = self.size(rows)
        if whole == 0 or depth >= o.get('maxDepth', 10**9) or size < max(2, o.get('minSplit', 2)) or size < 2 * o.get('minLeaf', 1):
            return None
        varies = lambda p: len({self.level(p, i) for i in rows}) > 1
        p = len(self.columns)
        tries = o.get('tries') or p
        order = range(p) if tries >= p else rng.permutation(p)
        tried = sorted([int(j) for j in order if varies(j)][:tries])
        found = []
        for j in tried:
            best = F(0)
            for question, left in self.candidates(j, rows):
                g = self.gain(rows, left)
                if g is not None:
                    found.append((g, j, question, left))
                    best = max(best, g)
            if isinstance(self.columns[j], tuple) and self.classes <= 2 and o.get('minLeaf', 1) == 1:
                assert best == max(self.gain(rows, left) for left in self.every_subset(j, rows)), 'the ordered cuts miss a subset'
        if not found:
            return None
        most = max(g for g, *_ in found)
        near = [f for f in found if f[0] >= most - TIE * whole]
        # Splits that part the rows alike, whatever they ask, are no tie.
        self.tied |= len({min(tuple(f[3]), tuple(i for i in rows if i not in set(f[3]))) for f in near}) > 1
        least = o.get('minGain', 0.0)
        return near[0] if most > max(TIE * whole, F(least)) and near[0][0] > max(TIE * whole, F(least)) else None

    def grow(self):
        rng = np.random.default_rng(self.seed) if self.seed is not None else None
        rows = [i for i in range(len(self.y)) if self.counts[i] > 0]
        nodes = [{'rows': rows, 'depth': 0, 'parent': None}]
        most = self.options.get('maxLeaves')
        root, _ = self.impurity(rows)
        waiting = []

        def search(k):
            found = self.split(nodes[k]['rows'], nodes[k]['depth'], rng)
            if found:
                waiting.append((k, found))

        if most is None or most > 1:
            search(0)
        leaves = 1
        while waiting and (most is None or leaves < most):
            if most is None:
                k, found = waiting.pop(0)
            else:
                largest = max(f[0] for _, f in waiting)
                at = next(i for i, (_, f) in enumerate(waiting) if f[0] >= largest - TIE * root)
                self.tied |= sum(f[0] >= largest - TIE * root for _, f in waiting) > 1 and leaves + 1 == most
                k, found = waiting.pop(at)
            gain, p, question, left = found
            right = [i for i in nodes[k]['rows'] if i not in set(left)]
            leaves += 1
            first = len(nodes)
            question = dict(question, predictor=p, gain=float(gain), largerLeft=self.size(left) >= self.size(right))
            if not any(self.level(p, i) is None for i in nodes[k]['rows']):
                question['missingLeft'] = question['largerLeft']
            nodes[k].update(split=question, exact=gain, children=(first, first + 1))
            for side in (left, right):
                nodes.append({'rows': side, 'depth': nodes[k]['depth'] + 1, 'parent': k})
            if most is None or leaves < most:
                search(first)
                search(first + 1)
        for node in nodes:
            node['impurity'], node['weight'] = self.impurity(node['rows'])
            node['value'] = self.value(node['rows'])
            if self.classes:
                node['classes'] = [sum(self.counts[i] for i in node['rows'] if self.y[i] == k) for k in range(self.classes)]
        return nodes


def errors_saved(case, nodes):
    """The weight each split takes off the misclassified."""
    def wrong(node):
        by = [c * F(w) for c, w in zip(node['classes'], case.class_weight)]
        return sum(by) - max(by)
    return [wrong(n) - sum(wrong(nodes[c]) for c in n['children']) if 'split' in n else F(0) for n in nodes]


def prune(nodes, drop):
    """Weakest-link cutting one step at a time, in fractions; each node's price and the steps."""
    alive = {k for k, n in enumerate(nodes) if 'split' in n}

    def branch(k):
        if k not in alive:
            return 1, F(0)
        sides = [branch(c) for c in nodes[k]['children']]
        return sum(s[0] for s in sides), drop[k] + sum(s[1] for s in sides)

    def inside(k):
        """The nodes still split from node k down."""
        return [] if k not in alive else [k] + [t for c in nodes[k]['children'] for t in inside(c)]

    cut = [None] * len(nodes)
    leaves, fall = branch(0)
    steps, alpha = [[F(0), leaves, fall]], F(0)
    while 0 in alive:
        price = {k: branch(k)[1] / (branch(k)[0] - 1) for k in inside(0)}
        weakest = min(price.values())
        if weakest > alpha:
            alpha = weakest
            steps.append([alpha, 0, F(0)])
        for k in sorted(k for k, v in price.items() if v == weakest):
            if k in inside(0):
                cut[k] = alpha
                for t in inside(k):
                    alive.discard(t)
        steps[-1][1:] = branch(0)
    # The definition: the least cost over all subtrees, the smallest where several have it.
    def by_size(k):
        """The largest fall in risk of a branch of k for each number of leaves."""
        best = {1: F(0)}
        if 'split' in nodes[k]:
            a, b = (by_size(c) for c in nodes[k]['children'])
            for (i, x), (j, y) in itertools.product(a.items(), b.items()):
                if i + j not in best or best[i + j] < drop[k] + x + y:
                    best[i + j] = drop[k] + x + y
        return best
    sizes = by_size(0)
    for i, (alpha, leaves, fall) in enumerate(steps):
        for price in [alpha] + ([(alpha + steps[i + 1][0]) / 2] if i + 1 < len(steps) else [alpha + 1]):
            cost, size = min((price * k - v, k) for k, v in sizes.items())
            assert (cost, size) == (price * leaves - fall, leaves), 'not the least cost'
    return {'cut': [None if c is None else float(c) for c in cut], 'steps': [[float(a), k, float(f)] for a, k, f in steps]}


def number(x):
    return x if isinstance(x, int) else float(x)


def written(case, nodes, pruning=True):
    columns = [{'levels': c[1], 'codes': c[2]} if isinstance(c, tuple) else {'numbers': c} for c in case.columns]
    # Each row's leaf.
    leaf = [None] * len(case.y)
    for k, node in enumerate(nodes):
        if 'split' not in node:
            for i in node['rows']:
                leaf[i] = k
    out = {'name': case.name, 'columns': columns, 'y': case.y, 'classWeight': case.class_weight, 'weight': case.weight,
           'counts': case.counts, 'seed': case.seed, 'options': case.options, 'leaf': leaf,
           'nodes': [{'depth': n['depth'], 'parent': n['parent'], 'count': case.size(n['rows']), 'weight': float(n['weight']),
                      'value': number(n['value']), 'impurity': float(n['impurity']), 'classes': n.get('classes'),
                      'split': n.get('split'), 'children': n.get('children')} for n in nodes]}
    if pruning:
        gains = [n.get('exact', F(0)) for n in nodes]
        out['pruneByGain'] = prune(nodes, gains)
        if case.classes:
            saved = errors_saved(case, nodes)
            out['errorsSaved'] = [float(s) for s in saved]
            out['pruneByErrors'] = prune(nodes, saved)
    return out


def article():
    """The Learn article's 20 pouches: seal temperature, dwell time and whether each leaked."""
    temp = [158, 161, 163, 164, 166, 168, 169, 171, 172, 174, 175, 176, 178, 179, 181, 182, 184, 185, 187, 189]
    dwell = [.8, .6, .9, .7, .8, .9, .6, .8, .4, .7, .5, .9, .6, .4, .5, .7, .5, .9, .6, .8]
    leak = [int(c) for c in '11111010101001001000']
    return [temp, dwell], leak


def column(rng, kind, n, missing=0.0):
    if kind == 'wide':
        out = [rng.randrange(-4000, 4000) / 4 for _ in range(n)]
    elif kind == 'few':
        out = [float(rng.randrange(5)) for _ in range(n)]
    else:
        out = [rng.randrange(kind) for _ in range(n)]
    out = [None if rng.random() < missing else v for v in out]
    return ('levels', kind, out) if isinstance(kind, int) else out


def random_case(rng, name, n, kinds, classes, missing=0.0, noise=1.0, **more):
    columns = [column(rng, k, n, missing) for k in kinds]
    effects = [{} for _ in kinds]
    score = []
    for i in range(n):
        s = rng.gauss(0, noise)
        for c, e, k in zip(columns, effects, kinds):
            v = c[2][i] if isinstance(c, tuple) else c[i]
            if isinstance(k, int) or v is None:
                s += e.setdefault(v, rng.gauss(0, 1.5))
            else:
                s += 1.5 * (v > (0 if k == 'wide' else 2))
        score.append(s)
    if classes:
        ranks = sorted(range(n), key=lambda i: score[i])
        y = [0] * n
        for place, i in enumerate(ranks):
            y[i] = place * classes // n
        if classes > 2:
            y = [(k * 2 + 1) % classes if rng.random() < .8 else rng.randrange(classes) for k in y]
    else:
        y = [round(s * 64) / 64 for s in score]
    return Case(name, columns, y, classes, **more)


def with_scikit(case, nodes):
    """Whether scikit-learn parts the rows into the same leaves."""
    if case.tied or 'tries' in case.options:
        return None
    o = case.options
    x = np.array([[np.nan if case.level(p, i) is None else case.level(p, i) for p in range(len(case.columns))] for i in range(len(case.y))], float)
    levels = [p for p, c in enumerate(case.columns) if isinstance(c, tuple)]
    if levels and case.classes > 2:
        return None
    if any(len(np.unique(c)) != len(np.unique(c.astype(np.float32))) for c in x.T):
        return None
    kwargs = dict(max_depth=o.get('maxDepth'), min_samples_split=o.get('minSplit', 2), min_samples_leaf=o.get('minLeaf', 1),
                  max_leaf_nodes=o.get('maxLeaves'), min_impurity_decrease=1e-12, random_state=0, categorical_features=levels or None)
    # A row that counts twice is two rows there.
    twice = np.repeat(np.arange(len(case.y)), case.counts)
    if case.classes:
        model = DecisionTreeClassifier(class_weight={k: w for k, w in enumerate(case.class_weight)}, **kwargs)
        model.fit(x[twice], np.array(case.y)[twice])
    else:
        model = DecisionTreeRegressor(**kwargs)
        model.fit(x[twice], np.array(case.y)[twice], sample_weight=None if case.weight is None else np.array(case.weight)[twice])
    theirs = model.apply(x)
    ours = {}
    for k, node in enumerate(nodes):
        if 'split' not in node:
            for i in node['rows']:
                ours[i] = k
    rows = [i for i in range(len(case.y)) if case.counts[i]]
    assert len({(ours[i], theirs[i]) for i in rows}) == len({ours[i] for i in rows}) == len({theirs[i] for i in rows}), case.name
    return True


def main():
    rng = random.Random(20261228)
    cases = []
    x, leak = article()
    cases.append(Case('the pouches of the Learn article, two questions deep', x, leak, 2, maxDepth=2))
    cases.append(Case('the pouches, grown in full', x, leak, 2))
    iris = load_iris()
    fisher = [[float(v) for v in iris.data[:, j]] for j in range(4)]
    cases.append(Case("Fisher's irises, two questions deep", fisher, [int(k) for k in iris.target], 3, maxDepth=2))
    cases.append(Case("Fisher's irises, grown in full", fisher, [int(k) for k in iris.target], 3))
    add = lambda name, n, kinds, classes, **more: cases.append(random_case(rng, name, n, kinds, classes, **more))
    add('numbers on numbers', 50, ['wide', 'wide', 'few'], 0, minLeaf=3)
    add('numbers on numbers and categories', 60, ['wide', 6, 'few', 9], 0, minLeaf=2)
    add('two classes on categories', 60, [7, 'wide', 3], 2, minSplit=6)
    add('three classes on categories, every subset', 48, [5, 'wide', 4], 3, minLeaf=2)
    add('four classes past every subset', 90, [14, 'wide'], 4, minLeaf=2)
    add('missing values, numbers', 60, ['wide', 5, 'few'], 0, missing=.2, minLeaf=2)
    add('missing values, two classes', 60, ['wide', 5, 'few'], 2, missing=.25)
    add('missing values, three classes', 50, ['few', 4], 3, missing=.2, minLeaf=2)
    add('best first to 6 leaves', 60, ['wide', 'few', 4], 0, maxLeaves=6)
    add('best first to 5 leaves, two classes', 60, ['wide', 'few', 4], 2, maxLeaves=5)
    add('class weights', 60, ['wide', 6], 2, class_weight=[0.6, 1.9], minLeaf=2)
    add('three class weights', 48, ['wide', 'few'], 3, class_weight=[0.7, 1.3, 2.1], minLeaf=2)
    add('row weights', 50, ['wide', 5], 0, weight=[round(rng.uniform(.1, 3), 2) for _ in range(50)], minLeaf=2)
    sample = [0] * 50
    for _ in range(50):
        sample[rng.randrange(50)] += 1
    add('a bootstrap sample', 50, ['wide', 5, 'few'], 0, counts=sample, minLeaf=3)
    add('a bootstrap sample of classes', 50, ['wide', 5, 'few'], 2, counts=list(reversed(sample)))
    add('two predictors drawn at each node', 60, ['wide', 'few', 4, 'wide', 'few'], 0, missing=.05, seed=7, tries=2, minLeaf=2)
    add('one predictor drawn, best first', 60, ['wide', 'few', 4, 'wide'], 2, seed=8, tries=1, maxLeaves=8)
    # A billion off, and a threshold between neighbours.
    base = random_case(rng, 'a billion off', 40, ['wide', 'few'], 0, minLeaf=3)
    base.y = [v + 1e9 for v in base.y]
    base.columns[0] = [v / 1024 + 1e9 for v in base.columns[0]]
    cases.append(base)
    near = 1.0 + 2.0**-52
    cases.append(Case('neighbouring doubles', [[1.0, 1.0, near, near, 2.0, 2.0]], [0.0, 0.0, 1.0, 1.0, 5.0, 5.0]))
    cases.append(Case('nothing to gain', [[0.0, 0.0, 1.0, 1.0], [0.0, 1.0, 0.0, 1.0]], [0, 1, 1, 0], 2))
    cases.append(Case('one number throughout', [[1.0, 2.0, 3.0]], [4.5, 4.5, 4.5]))
    cases.append(Case('two predictors that part alike', [[1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 4.0]], [1.0, 1.1, 5.0, 5.2]))
    cases.append(Case('missing alone tells', [[1.0, None, 2.0, None, 3.0, None]], [0.0, 9.0, 0.0, 9.0, 0.0, 9.0]))
    out = []
    checked = 0
    for case in cases:
        nodes = case.grow()
        checked += bool(with_scikit(case, nodes))
        out.append(written(case, nodes))
    # scikit-learn's own iris tree: sepals and petals the other way round, so petal width comes first
    # and settles the tie as its documentation prints it (export_text: feature_3 <= 0.80, <= 1.75).
    turned = Case('', fisher[::-1], [int(k) for k in iris.target], 3, maxDepth=2).grow()
    assert [(n['split']['predictor'], round(n['split']['at'], 2)) for n in turned if 'split' in n] == [(0, .8), (0, 1.75)]
    # Random trees against scikit-learn alone.
    seen = 0
    while seen < 160:
        classes = rng.choice([0, 0, 2, 2, 3])
        kinds = [rng.choice(['wide', 'wide', 'few'] + ([] if classes == 3 else [4, 7])) for _ in range(rng.randrange(1, 4))]
        n = rng.randrange(12, 45)
        more = {}
        if rng.random() < .5:
            more['minLeaf'] = rng.randrange(1, 5)
        if rng.random() < .3:
            more['maxDepth'] = rng.randrange(1, 5)
        if rng.random() < .3:
            more['maxLeaves'] = rng.randrange(2, 7)
        if classes and rng.random() < .5:
            more['class_weight'] = [rng.randrange(1, 9) / 4 for _ in range(classes)]
        case = random_case(rng, f'random {seen}', n, kinds, classes, missing=rng.choice([0, 0, .15]), **more)
        seen += bool(with_scikit(case, case.grow()))
    # Folds and rows held out, in NumPy.
    deals = []
    for n, k, kind in [(23, 5, None), (40, 10, 'classes'), (31, 4, 'groups'), (12, 12, None), (9, 3, 'classes')]:
        codes = [rng.randrange(3 if kind == 'classes' else 9) for _ in range(n)] if kind else None
        seed = rng.randrange(10**6)
        g = np.random.default_rng(seed)
        fold = np.zeros(n, int)
        if kind == 'groups':
            codes = [sorted(set(codes)).index(c) for c in codes]
            filled = np.zeros(k, int)
            for group in g.permutation(max(codes) + 1):
                rows = np.array(codes) == group
                fold[rows] = np.argmin(filled)
                filled[np.argmin(filled)] += rows.sum()
        else:
            order = g.permutation(n)
            if kind:
                order = order[np.argsort(np.array(codes)[order], kind='stable')]
            fold[order] = np.arange(n) % k
        deals.append({'n': n, 'folds': k, 'kind': kind, 'codes': codes, 'seed': seed, 'fold': fold.tolist()})
    print(f'{checked} of {len(cases)} cases and {seen} random trees agree with scikit-learn', file=sys.stderr)
    json.dump({'source': 'scripts/references/trees.py (brute force in exact fractions, checked against scikit-learn)', 'cases': out, 'folds': deals}, sys.stdout, separators=(',', ':'))
    print()


if __name__ == '__main__':
    main()
