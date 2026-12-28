"""Reference values for the random forest (P12, crates/statlab-engine/src/random_forest.rs), worked
out from the definitions (Breiman, "Random forests", Machine Learning 45, 2001, pp. 5-32; Friedman,
"Greedy function approximation: a gradient boosting machine", The Annals of Statistics 29, 2001,
pp. 1189-1232, for partial dependence) in exact fractions, rounded once at the end.

The trees are grown by trees.py's brute force, which tries every split from its definition. The rest
takes no short cut the engine takes: every tree is kept, each row goes down each of them from the
root, a predictor's values are traded in a copy of the left-out rows which then go down the whole
tree again, and partial dependence puts every row through every tree once for each value. Every draw
is NumPy's own generator's: the folds from default_rng(seed), the forest from default_rng([seed, 1])
and the forest without fold k from default_rng([seed, 2 + k]).

scikit-learn is the second witness, in two ways. Its trees, given this script's bootstrap samples
written out and every predictor at every split, answer as this forest's do on every row of the sample. And its own
forests (its own draws, so equal only on average) judge two data sets out of bag from 20 seeds of 500
trees each: Fisher's irises ("The use of multiple measurements in taxonomic problems", Annals of
Eugenics 7, 1936, pp. 179-188) and 200 rows of Friedman's first simulated function ("Multivariate
adaptive regression splines", The Annals of Statistics 19, 1991, pp. 1-67, equation 61;
there its trees are given samples written out, see friedman_out_of_bag). The engine's tests hold the mean of its own seeds to theirs.

The output is src/analyses/references/random-forest.json. Run from the repository root:

    python3 scripts/references/randomForest.py > src/analyses/references/random-forest.json
"""
import json, os, random, sys
from fractions import Fraction as F

import mpmath as mp
import numpy as np
from sklearn.datasets import load_iris, make_friedman1
from sklearn.ensemble import RandomForestClassifier
from sklearn.metrics import roc_auc_score
from sklearn.tree import DecisionTreeClassifier, DecisionTreeRegressor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from trees import Case  # noqa: E402

mp.mp.dps = 40


def real(x):
    """A fraction, a number or None as a double."""
    if x is None or isinstance(x, (int, bool)):
        return x
    return float(mp.mpf(x.numerator) / x.denominator) if isinstance(x, F) else float(x)


def root(x):
    return mp.sqrt(mp.mpf(x.numerator) / x.denominator) if isinstance(x, F) else mp.sqrt(x)


def stand_out(importance, units):
    """Holm's method over the predictors: the smallest one-sided p-value, from Student's t on units − 1
    degrees of freedom, against 0.025 over their number, the next over one fewer, until one fails."""
    tails = []
    for j, own in enumerate(importance):
        tail = mp.mpf(1 if own['value'] <= F(1, 10**9) else 0)
        if not tail and own['error'] and units > 1:
            t, nu = real(own['value']) / mp.mpf(own['error']), units - 1
            tail = mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2
        tails.append((tail, j))
        own['useful'] = False
    for i, (tail, j) in enumerate(sorted(tails)):
        if tail * (len(tails) - i) >= mp.mpf('0.025'):
            break
        importance[j]['useful'] = True


class Tree:
    """A tree of trees.py's, with what each node answers."""

    def __init__(self, case):
        self.case, self.nodes = case, case.grow()
        for node in self.nodes:
            if case.classes:
                by = [c * F(w) for c, w in zip(node['classes'], case.class_weight)]
                node['answer'] = [b / sum(by) for b in by]
            else:
                node['answer'] = [node['value']]

    def leaf(self, row):
        """The leaf a row (its value of each predictor, None when missing) comes to."""
        k = 0
        while 'split' in self.nodes[k]:
            q = self.nodes[k]['split']
            v = row[q['predictor']]
            if v is None:
                left = q['missingLeft']
            elif 'at' in q:
                left = v <= q['at']
            elif 'left' in q:
                left = v in q['left'] if v in q['present'] else q['largerLeft']
            else:
                left = True
            k = self.nodes[k]['children'][0 if left else 1]
        return k

    def answer(self, row):
        return self.nodes[self.leaf(row)]['answer']


def mean(xs):
    return sum(xs, F(0)) / len(xs)


def largest(shares):
    return shares.index(max(shares))


def with_error(values, groups):
    """The mean and its standard error, whole groups varying together."""
    m, n = mean(values), len(values)
    sums = {}
    for i, v in enumerate(values):
        g = groups[i] if groups else i
        sums[g] = sums.get(g, F(0)) + v - m
    k = len(sums)
    return m, None if k < 2 else root(F(k, k - 1) * sum(s * s for s in sums.values())) / n


def quantile(xs, q):
    xs = sorted(xs)
    place = (len(xs) - 1) * q
    low = place.numerator // place.denominator
    return xs[low] if low + 1 == len(xs) else xs[low] + (xs[low + 1] - xs[low]) * (place - low)


def dealt(n, folds, classes, groups, seed):
    g = np.random.default_rng(seed)
    fold = [0] * n
    if groups:
        sizes, filled = [groups.count(k) for k in range(max(groups) + 1)], [0] * folds
        for group in g.permutation(len(sizes)):
            least = filled.index(min(filled))
            filled[least] += sizes[group]
            for i in range(n):
                if groups[i] == group:
                    fold[i] = least
        return fold
    order = [int(i) for i in g.permutation(n)]
    if classes:
        order.sort(key=lambda i: classes[i])
    for place, i in enumerate(order):
        fold[i] = place % folds
    return fold


def held_out(n, held, classes, groups, seed):
    g = np.random.default_rng(seed)
    if groups:
        order, out = [int(k) for k in g.permutation(max(groups) + 1)], set()
        for k in order[:-1]:
            if sum(groups[i] in out for i in range(n)) >= held:
                break
            out.add(k)
        return [groups[i] in out for i in range(n)]
    order = [int(i) for i in g.permutation(n)]
    if classes:
        order.sort(key=lambda i: classes[i])
    out = [False] * n
    for place, i in enumerate(order):
        out[i] = (place + 1) * held // n > place * held // n
    return out


class Study:
    def __init__(self, given):
        self.given = given
        d = dict(classes=None, event=None, numbers=[], categories=[], groups=None, tries=None, minLeaf=None, prior='data',
                 validation='oob', folds=10, share=0.3, seed=1)
        d.update(given)
        self.d = d
        self.classes = d['classes'] or 0
        self.p = len(d['numbers']) + len(d['categories'])
        value = lambda j, i: d['numbers'][j][i] if j < len(d['numbers']) else d['categories'][j - len(d['numbers'])]['codes'][i]
        whole = [[value(j, i) for j in range(self.p)] for i in range(len(d['response']))]
        known = [any(v is not None for v in row) for row in whole]
        self.used = [i for i, v in enumerate(d['response']) if v is not None and known[i] and (not d['groups'] or d['groups'][i] is not None)]
        self.left = sum(v is not None for v in d['response']) - len(self.used)
        self.open = [i for i, v in enumerate(d['response']) if v is None and known[i]]
        self.rows = [whole[i] for i in self.used]
        self.new = [whole[i] for i in self.open]
        self.y = [d['response'][i] for i in self.used]
        self.n = len(self.used)
        self.groups = None
        if d['groups']:
            names = sorted({d['groups'][i] for i in self.used})
            self.groups = [names.index(d['groups'][i]) for i in self.used]
        # What a row of each class weighs in the errors.
        self.weight = [F(self.n, self.classes * self.y.count(k)) if d['prior'] == 'equal' and self.y.count(k) else F(1) for k in range(self.classes)]
        self.tries = d['tries'] or (max(int(mp.floor(mp.sqrt(self.p))), 1) if self.classes else max(self.p // 3, 1))
        self.min_leaf = d['minLeaf'] or (1 if self.classes else 5)

    def columns(self):
        numbers = len(self.d['numbers'])
        return [[row[j] for row in self.rows] if j < numbers else
                ('levels', self.d['categories'][j - numbers]['levels'], [row[j] for row in self.rows]) for j in range(self.p)]

    def sample(self, rows, rng):
        counts = [0] * self.n
        if self.groups:
            units = sorted({self.groups[i] for i in rows})
            drawn = [units[k] for k in rng.integers(0, len(units), len(units))]
            for i in rows:
                counts[i] = drawn.count(self.groups[i])
        else:
            for k in rng.integers(0, len(rows), len(rows)):
                counts[rows[k]] += 1
        return counts

    def tree(self, rows, counts, rng):
        weight = None
        if self.classes:
            of = [sum(self.y[i] == k for i in rows) for k in range(self.classes)]
            weight = [F(len(rows), self.classes * c) if self.d['prior'] == 'equal' and c else F(1) for c in of]
        y = [int(v) for v in self.y] if self.classes else self.y
        # The order the tree meets the predictors in: the first it meets wins a tie.
        order = [int(j) for j in rng.permutation(self.p)]
        columns = self.columns()
        case = Case('', [columns[j] for j in order], y, self.classes, class_weight=weight, counts=counts, seed=rng, tries=self.tries, minLeaf=self.min_leaf)
        tree = Tree(case)
        for node in tree.nodes:
            if 'split' in node:
                node['split']['predictor'] = order[node['split']['predictor']]
        return tree

    def loss(self, i, answer):
        return (largest(answer) != self.y[i]) * self.weight[int(self.y[i])] if self.classes else (F(self.y[i]) - answer[0]) ** 2

    def fit(self, answers, event):
        """How answers (by row) did."""
        rows = sorted(answers)
        n = len(rows)
        losses = [self.loss(i, answers[i]) for i in rows]
        if self.classes:
            least = F(1, 2 * n)
            own = [max(answers[i][int(self.y[i])], least) for i in rows]
            log_loss = -mp.fsum(mp.log(mp.mpf(p.numerator) / p.denominator) for p in own) / n
            area = None
            if event is not None:
                a = [answers[i][event] for i in rows if self.y[i] == event]
                b = [answers[i][event] for i in rows if self.y[i] != event]
                if a and b:
                    area = F(sum(2 * (x > z) + (x == z) for x in a for z in b), 2 * len(a) * len(b))
            return {'n': n, 'wrong': sum(v > 0 for v in losses), 'error': real(mean(losses)), 'logLoss': float(log_loss), 'area': real(area)}
        m = mean([F(self.y[i]) for i in rows])
        sst = sum((F(self.y[i]) - m) ** 2 for i in rows)
        return {'n': n, 'r2': real(1 - sum(losses) / sst) if sst else None, 'rmse': float(root(mean(losses))),
                'mae': real(mean([abs(F(self.y[i]) - answers[i][0]) for i in rows]))}

    def run(self):
        d, n, p, K = self.d, self.n, self.p, max(self.classes, 1)
        event = d['event']
        rng = np.random.default_rng([d['seed'], 1])
        every, out = [[] for _ in range(n + len(self.new))], [[] for _ in range(n)]
        traded = [[[] for _ in range(n)] for _ in range(p)]
        trees, curve, alone, impurity = [], [], [], [F(0)] * p
        for t in range(d['trees']):
            counts = self.sample(range(n), rng)
            tree = self.tree(range(n), counts, rng)
            trees.append((tree, counts))
            for i, row in enumerate(self.rows + self.new):
                every[i].append(tree.answer(row))
            left = [i for i in range(n) if counts[i] == 0]
            for i in left:
                out[i].append(tree.answer(self.rows[i]))
                alone.append(self.loss(i, out[i][-1]))
            asked = {node['split']['predictor'] for node in tree.nodes if 'split' in node}
            for node in tree.nodes:
                if 'split' in node:
                    impurity[node['split']['predictor']] += node['exact']
            for j in range(p):
                if j in asked:
                    other = [left[k] for k in rng.permutation(len(left))]
                    for i, k in zip(left, other):
                        row = list(self.rows[i])
                        row[j] = self.rows[k][j]
                        traded[j][i].append(tree.answer(row))
                else:
                    for i in left:
                        traded[j][i].append(out[i][-1])
            so_far = [self.loss(i, self.average(out[i])) for i in range(n) if out[i]]
            if so_far:
                curve.append((t + 1, float(mean(so_far)) if self.classes else float(root(mean(so_far)))))
        self.trees = trees
        assert d['trees'] <= 100
        own = {i: self.average(every[i]) for i in range(n)}
        oob = {i: self.average(out[i]) for i in range(n) if out[i]}
        judged = oob
        if d['validation'] != 'oob':
            codes = [int(v) for v in self.y] if self.classes else None
            if d['validation'] == 'folds':
                of = dealt(n, d['folds'], codes, self.groups, d['seed'])
                judges = [[i for i in range(n) if of[i] == k] for k in range(d['folds'])]
            else:
                held = held_out(n, min(max(int(d['share'] * n + 0.5), 1), n - 1), codes, self.groups, d['seed'])
                judges = [[i for i in range(n) if held[i]]]
            judged = {}
            for k, rows in enumerate(judges):
                rng = np.random.default_rng([d['seed'], 2 + k])
                learned = [i for i in range(n) if i not in rows]
                answers = {i: [] for i in rows}
                for _ in range(d['trees']):
                    tree = self.tree(learned, self.sample(learned, rng), rng)
                    for i in rows:
                        answers[i].append(tree.answer(self.rows[i]))
                judged.update({i: self.average(a) for i, a in answers.items()})
        rows = sorted(judged)
        if self.classes:
            counts = [sum(self.y[i] == k for i in rows) * self.weight[k] for k in range(K)]
            guess = [F(k == largest(counts)) for k in range(K)]
        else:
            guess = [mean([F(self.y[i]) for i in rows])]
        gain, gain_error = with_error([self.loss(i, guess) - self.loss(i, judged[i]) for i in rows],
                                      self.groups and [self.groups[i] for i in rows])
        spread = 1 if self.classes else mean([(F(self.y[i]) - guess[0]) ** 2 for i in rows])
        seen = sorted(oob)
        m = None if self.classes else mean([F(self.y[i]) for i in seen])
        whole = 1 if self.classes else mean([(F(self.y[i]) - m) ** 2 for i in seen])
        importance = []
        for j in range(p):
            other = {i: self.average(traded[j][i]) for i in seen}
            if self.classes:
                margin = lambda a, k: a[k] - max(v for l, v in enumerate(a) if l != k)
                lost = [self.weight[int(self.y[i])] * (margin(oob[i], int(self.y[i])) - margin(other[i], int(self.y[i]))) for i in seen]
            else:
                lost = [self.loss(i, other[i]) - self.loss(i, oob[i]) for i in seen]
            value, error = with_error(lost, self.groups and [self.groups[i] for i in seen])
            importance.append({'value': value / whole, 'error': None if error is None else error / real(whole),
                               'traded': self.fit(other, None)})
        most = max([i['value'] for i in importance] + [F(0)])
        for own_i, fall in zip(importance, impurity):
            own_i['relative'] = real(100 * max(own_i['value'], 0) / most) if most else None
            own_i['impurity'] = real(100 * fall / sum(impurity)) if sum(impurity) else 0.0
            own_i['alone'] = bool(own_i['value'] > F(1, 10**9) and (own_i['error'] is None or own_i['value'] > 2 * F(float(own_i['error']))))
        stand_out(importance, len({self.groups[i] for i in seen}) if self.groups else len(seen))
        ranked = sorted((j for j in range(p) if importance[j]['useful']), key=lambda j: (-importance[j]['value'], j))[:6]
        dependence = [self.dependence(j) for j in ranked]
        for i in importance:
            i['value'], i['error'] = real(i['value']), real(i['error'])
        counted = None
        if self.classes:
            counted = [sum(self.y[i] == a and largest(judged[i]) == b for i in rows) for a in range(K) for b in range(K)]
        shares = lambda a: [real(v) for v in a]
        if self.classes:
            missed = sorted((i for i in rows if largest(judged[i]) != self.y[i]), key=lambda i: (judged[i][int(self.y[i])] - max(judged[i]), i))
            misses = [{'row': self.used[i], 'actual': int(self.y[i]), 'predicted': largest(judged[i]), 'own': real(judged[i][int(self.y[i])]),
                       'said': real(max(judged[i]))} for i in missed[:10]]
        else:
            missed = sorted(rows, key=lambda i: (-abs(F(self.y[i]) - judged[i][0]), i))
            misses = [{'row': self.used[i], 'actual': self.y[i], 'predicted': real(judged[i][0])} for i in missed[:10]]
        predictions = []
        for k, (at, row) in enumerate(zip(self.open, self.new)):
            answer, past = self.average(every[n + k]), []
            for j, v in enumerate(row):
                have = [r[j] for r in self.rows if r[j] is not None]
                if v is not None and (not min(have) <= v <= max(have) if j < len(d['numbers']) else v not in have):
                    past.append(j)
            if self.classes:
                predictions.append({'row': at, 'predicted': largest(answer), 'shares': shares(answer), 'beyond': past})
            else:
                each = [a[0] for a in every[n + k]]
                predictions.append({'row': at, 'predicted': real(answer[0]), 'low': real(quantile(each, F(0.05))),
                                    'high': real(quantile(each, F(0.95))), 'beyond': past})
        leaves = [sum('split' not in node for node in tree.nodes) for tree, _ in trees]
        return {
            'n': n, 'left': self.left, 'tries': self.tries, 'minLeaf': self.min_leaf,
            'groups': self.groups and max(self.groups) + 1,
            'leaves': real(mean([F(v) for v in leaves])), 'depth': max(node['depth'] for tree, _ in trees for node in tree.nodes),
            'outShare': len(alone) / (n * len(trees)), 'neverOut': n - len(oob),
            'own': self.fit(own, event), 'outOfBag': self.fit(oob, event), 'judged': self.fit(judged, event),
            'simple': self.fit({i: guess for i in rows}, None), 'guess': largest(guess) if self.classes else real(guess[0]),
            'gain': {'value': real(gain / spread), 'error': None if gain_error is None else float(gain_error / real(F(spread)))},
            'alone': real(mean(alone)) if self.classes else float(root(mean(alone))),
            'curve': {'trees': [t for t, _ in curve], 'errors': [e for _, e in curve]},
            'importance': importance, 'dependence': dependence, 'confusion': counted,
            'fit': None if self.classes else {'rows': [self.used[i] for i in rows], 'actual': [self.y[i] for i in rows],
                                             'predicted': [real(judged[i][0]) for i in rows]},
            'misses': misses, 'missed': len(missed), 'predictions': predictions,
        }

    def average(self, answers):
        return [mean([a[k] for a in answers]) for k in range(max(self.classes, 1))]

    def dependence(self, j):
        have = sorted(row[j] for row in self.rows if row[j] is not None)
        at = sorted(set(have))
        if j < len(self.d['numbers']) and len(at) > 41:
            at = sorted({have[i * (len(have) - 1) // 40] for i in range(41)})
        lines = [[] for _ in range(max(self.classes, 1))]
        for v in at:
            answers = [tree.answer(row[:j] + [v] + row[j + 1:]) for tree, _ in self.trees for row in self.rows]
            for line, x in zip(lines, self.average(answers)):
                line.append(real(x))
        return {'predictor': j, 'at': at, 'lines': lines}

    def with_scikit(self):
        """scikit-learn's trees on this forest's samples, when every predictor is tried at every split."""
        assert self.tries == self.p and not self.new and not self.d['categories']
        x = np.array(self.rows, float)
        assert all(len(np.unique(c)) == len(np.unique(c.astype(np.float32))) for c in x.T)
        agree = 0
        for tree, counts in self.trees:
            if tree.case.tied:
                continue
            twice = np.repeat(np.arange(self.n), counts)
            kind = DecisionTreeClassifier if self.classes else DecisionTreeRegressor
            model = kind(min_samples_leaf=self.min_leaf, min_impurity_decrease=1e-12, random_state=0).fit(x[twice], np.array(self.y)[twice])
            theirs = model.predict_proba(x) if self.classes else model.predict(x)[:, None]
            ours = np.array([[real(v) for v in tree.answer(row)] for row in self.rows])
            # Two questions that part the sample alike may part the rows left out otherwise.
            inside = np.unique(twice)
            assert np.allclose(theirs[inside], ours[inside], rtol=1e-12, atol=1e-12), 'not the tree scikit-learn grows'
            agree += 1
        return agree


def data(rng, n, wide, few, levels, classes, missing=0.0, open_rows=0):
    """Predictors of three kinds, a response that jumps with the first number and the first category
    and leans on the second number; the rest is noise."""
    numbers = [[rng.randrange(-800, 800) / 8 for _ in range(n)] for _ in range(wide)] + [[float(rng.randrange(4)) for _ in range(n)] for _ in range(few)]
    categories = [{'codes': [rng.randrange(k) for _ in range(n)], 'levels': k} for k in levels]
    score = []
    for i in range(n):
        s = 6 * (numbers[0][i] > 10) + rng.gauss(0, 1.2) if numbers else rng.gauss(0, 1.2)
        s += 0.03 * numbers[1][i] if len(numbers) > 1 else 0
        s += 4 * (categories[0]['codes'][i] == 1) if categories else 0
        score.append(s)
    if classes:
        order = sorted(score)
        response = [float(sum(s > order[n * k // classes] for k in range(1, classes))) for s in score]
    else:
        response = [round(s * 32) / 32 for s in score]
    hole = lambda column: [None if rng.random() < missing else v for v in column]
    numbers, categories = [hole(c) for c in numbers], [dict(c, codes=hole(c['codes'])) for c in categories]
    for i in rng.sample(range(n), open_rows):
        response[i] = None
    return {'classes': classes or None, 'response': response, 'numbers': numbers, 'categories': categories}


def friedman_out_of_bag(x, y, seed, trees=500):
    """R² out of bag of scikit-learn's trees on bootstrap samples written out, a row drawn twice standing in
    them twice. Its own forest gives such a row a weight of 2 but counts it once toward the smallest leaf of
    5, so its leaves are larger and its R² here 0.690; this forest, as Breiman's samples drawn with
    replacement, counts it twice."""
    rng, total, times = np.random.default_rng(seed), np.zeros(len(y)), np.zeros(len(y))
    for t in range(trees):
        drawn = rng.integers(0, len(y), len(y))
        out = np.setdiff1d(np.arange(len(y)), drawn)
        total[out] += DecisionTreeRegressor(min_samples_leaf=5, max_features=3, random_state=seed * trees + t).fit(x[drawn], y[drawn]).predict(x[out])
        times[out] += 1
    return float(1 - np.sum((y - total / times) ** 2) / np.sum((y - y.mean()) ** 2))


def main():
    rng = random.Random(4120228)
    cases, agreed = [], 0

    def add(name, given, **more):
        nonlocal agreed
        given = dict(given, **more)
        study = Study(given)
        cases.append({'name': name, 'input': study.d, 'expected': study.run()})
        if study.tries == study.p and not study.new and not study.d['categories'] and study.d['prior'] == 'data' \
                and all(v is not None for row in study.rows for v in row):
            agreed += study.with_scikit()
        print(name, file=sys.stderr)

    add('a number on numbers', data(rng, 40, 3, 1, [], 0), trees=25, seed=11)
    add('a number, every predictor tried', data(rng, 36, 2, 1, [], 0), trees=20, tries=3, minLeaf=2, seed=12)
    add('two classes, every predictor tried', data(rng, 36, 2, 1, [], 2), trees=20, tries=3, event=1, seed=13)
    add('three classes, every predictor tried', data(rng, 36, 2, 1, [], 3), trees=15, tries=3, minLeaf=2, seed=14)
    add('a number on numbers and categories', data(rng, 44, 2, 1, [4, 3], 0, open_rows=4), trees=25, tries=2, minLeaf=3, seed=15)
    add('two classes on numbers and categories', data(rng, 44, 2, 1, [4, 3], 2, open_rows=4), trees=25, event=0, seed=16)
    add('three classes with a category', data(rng, 40, 2, 0, [4], 3, open_rows=2), trees=16, minLeaf=2, seed=17)
    add('missing values, a number', data(rng, 44, 2, 1, [4], 0, .15, 3), trees=20, tries=2, minLeaf=3, seed=18)
    add('missing values, two classes', data(rng, 44, 2, 1, [4], 2, .15, 3), trees=20, event=1, seed=19)
    uneven = data(rng, 48, 2, 1, [3], 2)
    uneven['response'] = [v if v or k % 3 == 0 else 0.0 for k, v in enumerate(uneven['response'])]
    uneven['response'] = [0.0 if v and k % 4 == 1 else v for k, v in enumerate(uneven['response'])]
    add('equal priors', uneven, trees=20, prior='equal', event=1, minLeaf=2, seed=20)
    add('five folds, a number', data(rng, 36, 3, 0, [3], 0), trees=12, validation='folds', folds=5, seed=21)
    add('four folds, two classes, equal priors', data(rng, 36, 2, 1, [], 2), trees=12, validation='folds', folds=4, prior='equal', event=1, seed=22)
    add('a third or so held out', data(rng, 36, 3, 0, [], 0), trees=12, validation='held', share=0.35, seed=23)
    add('a quarter held out, three classes', data(rng, 40, 2, 0, [3], 3), trees=12, validation='held', share=0.25, seed=24)
    lots = [k // 3 * 5 for k in range(42)]
    grouped = data(rng, 42, 3, 0, [3], 0)
    add('lots of three rows', grouped, trees=20, groups=lots, seed=25)
    add('lots of three rows in folds', grouped, trees=10, groups=[None if k == 7 else g for k, g in enumerate(lots)], validation='folds', folds=4, seed=25)
    add('lots of three rows held out, two classes', data(rng, 42, 2, 0, [], 2), trees=10, groups=lots, validation='held', share=0.3, event=1, seed=26)
    add('noise alone', dict(data(rng, 40, 4, 0, [], 0), response=[rng.randrange(-64, 64) / 32 for _ in range(40)]), trees=25, seed=27)
    add('noise alone, two classes', dict(data(rng, 40, 4, 0, [3], 2), response=[float(rng.random() < .4) for _ in range(40)]), trees=25, event=1, seed=28)
    far = data(rng, 40, 3, 0, [], 0, open_rows=2)
    add('a billion off', dict(far, response=[None if v is None else 1e9 + v for v in far['response']],
                             numbers=[[1e9 + v / 1024 for v in c] for c in far['numbers']]), trees=20, seed=29)
    for size, label in ((2.0**498, 'near 1e150'), (2.0**-498, 'near 1e-150')):
        add(label, dict(far, response=[None if v is None else v * size for v in far['response']],
                        numbers=[[v * size for v in c] for c in far['numbers']]), trees=15, seed=30)
    add('one tree', data(rng, 30, 2, 0, [], 0), trees=1, seed=31)
    add('ten rows', data(rng, 10, 2, 0, [], 2), trees=30, event=1, seed=32)
    add('one predictor', data(rng, 40, 1, 0, [], 0), trees=20, seed=33)

    # scikit-learn's own forests, out of bag.
    iris = load_iris()
    # In whole millimetres: scikit-learn keeps values in 32 bits, where a left-out 1.6 falls on either
    # side of a cut halfway between 1.5 and 1.7.
    iris.data = np.round(iris.data * 10)
    x, y = make_friedman1(200, 10, noise=1.0, random_state=20261228)
    x, y = np.round(x, 5), np.round(y, 5)
    wrong, loss, r2 = [], [], []
    for seed in range(20):
        model = RandomForestClassifier(500, max_features=2, oob_score=True, random_state=seed).fit(iris.data, iris.target)
        wrong.append(float(np.mean(model.oob_decision_function_.argmax(1) != iris.target)))
        own = model.oob_decision_function_[np.arange(150), iris.target]
        loss.append(float(-np.mean(np.log(np.maximum(own, 1 / 300)))))
        r2.append(friedman_out_of_bag(x, y, seed))
    # The area under the ROC curve of irises 1 and 2 by sepals alone.
    two = iris.target > 0
    area = [float(roc_auc_score(iris.target[two], RandomForestClassifier(500, max_features=1, oob_score=True, random_state=seed)
                                .fit(iris.data[two][:, :2], iris.target[two]).oob_decision_function_[:, 1])) for seed in range(20)]
    spread = lambda v: {'mean': float(np.mean(v)), 'sd': float(np.std(v, ddof=1))}
    print(f'{agreed} trees grown on every predictor answer as scikit-learn\'s', file=sys.stderr)
    json.dump({
        'source': 'scripts/references/randomForest.py (exact fractions; scikit-learn beside them)',
        'cases': cases,
        'scikit': {
            'iris': {'numbers': iris.data.T.tolist(), 'response': [float(k) for k in iris.target], 'wrong': spread(wrong), 'logLoss': spread(loss), 'area': spread(area)},
            'friedman': {'numbers': x.T.tolist(), 'response': y.tolist(), 'r2': spread(r2)},
        },
    }, sys.stdout, separators=(',', ':'))
    print()


if __name__ == '__main__':
    main()
