"""Reference values for gradient boosting (P12, crates/statlab-core/src/boosting.rs and
crates/statlab-engine/src/gradient_boosting.rs), worked out on 40-digit decimals.

Friedman's algorithms (Friedman, "Greedy function approximation: a gradient boosting machine",
Annals of Statistics 29, 2001, pp. 1189-1232: LS_Boost, L2_TreeBoost and L_K-TreeBoost; "Stochastic
gradient boosting", Computational Statistics & Data Analysis 38, 2002, pp. 367-378, for the random
share of rows each round) are followed from their definitions, where the engine sorts once and keeps
running sums:

- every split of every node is tried in turn and its gain worked from its rows, the fall in the
  squared error S_L^2/W_L + S_R^2/W_R - S^2/W, in exact fractions of the pulls written as whole
  numbers of 10^-40; for a category every subset of its levels is tried too, and the best of them
  must be the best cut along the levels' means that the engine takes;
- each leaf's step is the mean pull, or Newton's sum(g)/sum(p(1 - p)) (times (K - 1)/K for K > 2
  classes) kept within -4 and 4, on decimals;
- the partial dependence, the permutation importance and Friedman and Popescu's H ("Predictive
  learning via rule ensembles", Annals of Applied Statistics 2, 2008, pp. 916-954, section 8.1) by
  replacing the values and predicting every row again;
- whether the model beats the guess and what each predictor tells by a one-sided t test over the rows, or
  over whole groups' sums, its tail from mpmath's incomplete beta function, and Holm's method written out;
- whether a pair works together by the whole validation done again with trees of one question.

The rules for ties, missing values, folds and draws are those trees/mod.rs, grow.rs, folds.rs and
boosting.rs write down, with NumPy's own generator.

Checked against scikit-learn, whose GradientBoostingRegressor and GradientBoostingClassifier build
the same trees where no tie decides, no leaf's step passes the bound, every row is learned from in
each round and every value is recorded: every case of that kind here and 60 seeded random ones agree
to 1e-9. No textbook prints a boosted model in full, so the one published result held is
scikit-learn's own: the example in its documentation of GradientBoostingClassifier (100 trees of one
question, learning rate 1, on the ten-dimensional spheres of Hastie, Tibshirani and Friedman, The
Elements of Statistical Learning, 2nd ed., formula 10.2, 2,000 rows learned from and 10,000 judged)
prints an accuracy of 0.913, which this algorithm in NumPy's doubles reproduces below; and on its
example of Friedman's first function (100 trees of one question, learning rate 0.1, 200 rows learned
from and 1,000 judged) the engine's tests hold the mean squared error scikit-learn gives, 5.009.

The output is src/analyses/references/gradient-boosting.json. Run from the repository root:

    python3 scripts/references/gradientBoosting.py > src/analyses/references/gradient-boosting.json
"""
import itertools, json, math, random, sys
from decimal import Decimal as D, getcontext
from fractions import Fraction as F

import mpmath as mp
import numpy as np
from sklearn.datasets import make_friedman1, make_hastie_10_2
from sklearn.ensemble import GradientBoostingClassifier, GradientBoostingRegressor

getcontext().prec = 45
mp.mp.dps = 40
UNIT = 10**40
TIE = F(1, 10**10)
MISSING = 10**9


def whole(x, scale):
    """A decimal as a whole number of 10^-40 of the scale."""
    return int((x / scale * UNIT).to_integral_value())


class Study:
    """The predictors (a list of numbers, or ("levels", count, codes)), each with None for missing,
    and the response: decimals, or codes with class weights."""

    def __init__(self, columns, y, classes, weights, options, flat):
        self.columns, self.y, self.classes, self.weights, self.options, self.flat = columns, y, classes, weights, options, flat
        self.outputs = classes if classes > 2 else 1

    def value(self, p, i):
        c = self.columns[p]
        return c[2][i] if isinstance(c, tuple) else c[i]

    def weight(self, i):
        return self.weights[self.y[i]] if self.classes else F(1)

    # ---- One tree ----

    def search(self, node, pulls, rng):
        """The split of a node, or None."""
        rows, o = node['rows'], self.options
        least = o['minLeaf']
        s, w, squares = (sum(self.weight(i) * pulls[i] ** e for i in rows) for e in (1, 0, 2))
        impurity = squares - s * s / w
        values = [pulls[i] for i in rows]
        if len(rows) < max(2, 2 * least) or node['depth'] >= o['depth'] or max(values) - min(values) <= self.flat or impurity == 0:
            return None
        varies = [p for p in range(len(self.columns)) if len({self.value(p, i) for i in rows}) > 1]
        if o['tries'] and o['tries'] < len(self.columns):
            order = [int(p) for p in rng.permutation(len(self.columns))]
            varies = sorted([p for p in order if p in varies][:o['tries']])

        def gain(left):
            """The fall in the squared error, or None where a side is too small."""
            if not least <= len(left) <= len(rows) - least:
                return None
            sl, wl = sum(self.weight(i) * pulls[i] for i in left), sum(self.weight(i) for i in left)
            return sl * sl / wl + (s - sl) ** 2 / (w - wl) - s * s / w

        tried = []
        for p in varies:
            column = self.columns[p]
            missing = [i for i in rows if self.value(p, i) is None]
            if isinstance(column, tuple):
                of = {}
                for i in rows:
                    code = self.value(p, i)
                    of.setdefault(MISSING if code is None else code, []).append(i)
                mean = {k: sum(self.weight(i) * pulls[i] for i in v) / sum(self.weight(i) for i in v) for k, v in of.items()}
                near = 1e-10 * math.sqrt(impurity / w)
                ranked, group = [], []
                for k in sorted(of, key=lambda k: (mean[k], k)):
                    if group and mean[k] - mean[group[-1]] > near:
                        ranked += sorted(group)
                        group = []
                    group.append(k)
                ranked += sorted(group)
                best = None
                for cut in range(1, len(ranked)):
                    names = ranked[:cut]
                    got = gain([i for k in names for i in of[k]])
                    if got is not None:
                        tried.append((got, {'predictor': p, 'left': {k for k in names if k != MISSING}, 'present': {k for k in of if k != MISSING}},
                                      MISSING in names, bool(missing)))
                        best = got if best is None else max(best, got)
                if len(of) <= 7 and least == 1:
                    # No subset of the levels does better than the best cut.
                    subsets = (gain([i for k in names for i in of[k]]) for size in range(1, len(of)) for names in itertools.combinations(of, size))
                    assert max(subsets) <= best * (1 + F(1, 10**15))
                continue
            known = sorted({self.value(p, i) for i in rows} - {None})
            for low, high in zip(known, known[1:]):
                at = (low + high) / 2
                at = at if low <= at < high else low
                under = [i for i in rows if self.value(p, i) is not None and self.value(p, i) <= at]
                for with_missing in ([False, True] if missing else [False]):
                    got = gain(under + missing if with_missing else under)
                    if got is not None:
                        tried.append((got, {'predictor': p, 'at': at}, with_missing, bool(missing)))
            if missing and known:
                got = gain([i for i in rows if self.value(p, i) is not None])
                if got is not None:
                    tried.append((got, {'predictor': p}, False, True))
        if not tried:
            return None
        most = max(got for got, *_ in tried)
        self.near_tie |= sum(got >= most * (1 - F(1, 10**7)) for got, *_ in tried) > 1
        got, rule, missing_left, some = next(t for t in tried if t[0] >= most - TIE * impurity)
        return (got, rule, missing_left, some, impurity) if got > TIE * impurity else None

    def left(self, node, value):
        rule = node['rule']
        if value is None:
            return node['missingLeft']
        if 'left' in rule:
            return value in rule['left'] if value in rule['present'] else node['largerLeft']
        return value <= rule['at'] if 'at' in rule else True

    def grow(self, rows, pulls, rng):
        nodes = [{'rows': rows, 'depth': 0}]
        most = self.options['leaves'] or 10**9
        open_, leaves = [], 1
        found = self.search(nodes[0], pulls, rng) if most > 1 else None
        root = 0
        if found:
            open_, root = [(0, found)], found[4]
        while leaves < most and open_:
            if self.options['leaves']:
                largest = max(f[0] for _, f in open_)
                at = next(k for k, (_, f) in enumerate(open_) if f[0] >= largest - TIE * root)
            else:
                at = 0
            k, (got, rule, missing_left, some, _) = open_.pop(at)
            leaves += 1
            node = nodes[k]
            node.update(rule=rule, gain=got, missingLeft=missing_left, largerLeft=False)
            sides = [[], []]
            for i in node['rows']:
                sides[0 if self.left(node, self.value(rule['predictor'], i)) else 1].append(i)
            node['largerLeft'] = len(sides[0]) >= len(sides[1])
            if not some:
                node['missingLeft'] = node['largerLeft']
            node['children'] = [len(nodes), len(nodes) + 1]
            nodes += [{'rows': side, 'depth': node['depth'] + 1} for side in sides]
            if leaves < most:
                for child in node['children']:
                    found = self.search(nodes[child], pulls, rng)
                    if found:
                        open_.append((child, found))
        return nodes

    def leaf(self, nodes, i, instead={}):
        node = nodes[0]
        while 'rule' in node:
            p = node['rule']['predictor']
            value = instead[p] if p in instead else self.value(p, i)
            node = nodes[node['children'][0 if self.left(node, value) else 1]]
        return node

    # ---- A model ----

    def chances(self, scores):
        if self.outputs == 1:
            return [1 / (1 + scores[0].exp()), 1 / (1 + (-scores[0]).exp())]
        parts = [s.exp() for s in scores]
        return [part / sum(parts) for part in parts]

    def loss(self, scores, i):
        if not self.classes:
            return (self.y[i] - scores[0]) ** 2
        return -self.chances(scores)[self.y[i]].ln()

    def boost(self, learn, rounds, rng, everyone):
        """A model on the rows of learn, and every round's scores of everyone."""
        if self.classes:
            shares = [max(F(1, 2), F(sum(self.y[i] == k for i in learn))) * self.weights[k] for k in range(self.classes)]
            shares = [D(s.numerator) / D(s.denominator) for s in shares]
            start = [(shares[1] / shares[0]).ln()] if self.outputs == 1 else [(s / sum(shares)).ln() for s in shares]
        else:
            start = [sum(self.y[i] for i in learn) / len(learn)]
        scores = {i: list(start) for i in everyone}
        stages, history = [], [{i: list(s) for i, s in scores.items()}]
        taken = min(max(int(self.options['share'] * len(learn) + 0.5), 1), len(learn))
        for _ in range(rounds):
            rows = learn
            if taken < len(learn):
                rows = sorted(learn[k] for k in rng.permutation(len(learn))[:taken])
            before = {i: self.chances(scores[i]) for i in rows} if self.classes else {}
            for k in range(self.outputs):
                own = 1 if self.outputs == 1 else k
                if self.classes:
                    pull = {i: (self.y[i] == own) - before[i][own] for i in rows}
                    bend = {i: before[i][own] * (1 - before[i][own]) for i in rows}
                else:
                    pull = {i: self.y[i] - scores[i][0] for i in rows}
                nodes = self.grow(rows, {i: whole(v, self.scale) for i, v in pull.items()}, rng)
                for node in nodes:
                    if 'rule' in node:
                        continue
                    w = {i: D(self.weight(i).numerator) / D(self.weight(i).denominator) for i in node['rows']}
                    top = sum(w[i] * pull[i] for i in node['rows'])
                    if self.classes:
                        step = top / sum(w[i] * bend[i] for i in node['rows']) if top else D(0)
                        if self.classes > 2:
                            step = step * (self.classes - 1) / self.classes
                        self.bounded |= abs(step) > 4
                        step = max(D(-4), min(D(4), step))
                    else:
                        step = top / len(node['rows'])
                    node['step'] = D(self.options['rate']) * step
                for i in everyone:
                    scores[i][k] += self.leaf(nodes, i)['step']
                stages.append(nodes)
            history.append({i: list(s) for i, s in scores.items()})
        return start, stages, history

    def predict(self, model, i, rounds, instead={}):
        scores = list(model[0])
        for at, nodes in enumerate(model[1][:rounds * self.outputs]):
            scores[at % self.outputs] += self.leaf(nodes, i, instead)['step']
        return scores


def best_round(losses):
    least = min(losses)
    return next(k for k, loss in enumerate(losses) if loss <= least + D('1e-9') * losses[0])


def deal(n, count, classes, groups, rng):
    fold = np.zeros(n, int)
    if groups is not None:
        filled = np.zeros(count, int)
        for g in rng.permutation(max(groups) + 1):
            rows = np.array(groups) == g
            fold[rows] = np.argmin(filled)
            filled[np.argmin(filled)] += rows.sum()
        return fold.tolist()
    order = rng.permutation(n)
    if classes is not None:
        order = order[np.argsort(np.array(classes)[order], kind='stable')]
    fold[order] = np.arange(n) % count
    return fold.tolist()


def hold_out(n, held, classes, groups, rng):
    out = np.zeros(n, bool)
    if groups is not None:
        rows = 0
        for g in rng.permutation(max(groups) + 1)[:-1]:
            if rows >= held:
                break
            out |= np.array(groups) == g
            rows += groups.count(g)
        return out.tolist()
    order = rng.permutation(n)
    if classes is not None:
        order = order[np.argsort(np.array(classes)[order], kind='stable')]
    at = np.arange(n)
    out[order] = (at + 1) * held // n > at * held // n
    return out.tolist()


def compact(codes):
    seen = sorted(set(codes))
    return [seen.index(c) for c in codes]


def accuracy(study, rows, scores, named=None):
    """rows' accuracy at their scores."""
    n = len(rows)
    if not study.classes:
        y = [study.y[i] for i in rows]
        mean = sum(y) / n
        sse = sum((a - s[0]) ** 2 for a, s in zip(y, scores))
        sst = sum((a - mean) ** 2 for a in y)
        return {'r2': 1 - sse / sst if sst else None, 'rmse': (sse / n).sqrt(), 'mae': sum(abs(a - s[0]) for a, s in zip(y, scores)) / n}
    k = study.classes
    guess = [likeliest(study, s) if named is None else named for s in scores]
    w = [weight(study, i) for i in rows]
    table = [[sum(study.y[i] == a and g == b for i, g in zip(rows, guess)) for b in range(k)] for a in range(k)]
    area = None
    if k == 2:
        ones = [s[0] for i, s in zip(rows, scores) if study.y[i]]
        zeros = [s[0] for i, s in zip(rows, scores) if not study.y[i]]
        if ones and zeros:
            near = D('1e-20')
            area = sum(D(1) if a > b + near else D('.5') if a > b - near else D(0) for a in ones for b in zeros) / (len(ones) * len(zeros))
    return {'wrong': sum(a for a, i, g in zip(w, rows, guess) if study.y[i] != g) / sum(w),
            'logLoss': sum(a * judged_loss(study, s, i, n) for a, i, s in zip(w, rows, scores)) / sum(w), 'area': area, 'table': table}


def likeliest(study, scores):
    if study.outputs == 1:
        return int(scores[0] > D('1e-12'))
    return next(k for k, s in enumerate(scores) if s >= max(scores) - D('1e-12'))


def weight(study, i):
    w = study.weight(i)
    return D(w.numerator) / D(w.denominator)


def judged_loss(study, scores, i, n):
    loss = study.loss(scores, i)
    return min(loss, D(2 * n).ln()) if study.classes else loss


def mean_fall(study, rows, falls, groups):
    """The falls' mean, its ratio to its standard error and the one-sided p-value that there is none; a fall
    within 1e-12 of the scale squared counts as none, and a group's rows are added up before squaring."""
    n = len(rows)
    falls = [f if abs(f) > D('1e-12') * study.scale ** 2 else D(0) for f in falls]
    w = [weight(study, i) for i in rows]
    falls = [f * a * n / sum(w) for f, a in zip(falls, w)]
    mean = sum(falls) / n
    names = [groups[i] for i in rows] if groups else rows
    off = [sum(f - mean for f, g in zip(falls, names) if g == name) for name in sorted(set(names))]
    m = len(off)
    error = (D(m) / (m - 1) * sum(v * v for v in off)).sqrt() / n
    if mean <= 0:
        p = 1.0
    elif error > D('1e-14') * mean:
        t = mp.mpf(str(mean / error))
        p = float(mp.betainc(mp.mpf(m - 1) / 2, mp.mpf(1) / 2, 0, (m - 1) / (m - 1 + t * t), regularized=True) / 2)
    else:
        p = 0.5 ** m
    return mean, mean / error if error else None, p


def holm(chances, level):
    """Which of the p-values stand by Holm's method."""
    out = [False] * len(chances)
    for at, p in enumerate(sorted(range(len(chances)), key=lambda p: (chances[p], p))):
        if chances[p] * (len(chances) - at) >= level:
            break
        out[p] = True
    return out


def spaced(n, count):
    return list(range(n)) if n <= count else [i * n // count for i in range(count)]


def solve(case):
    """The whole command, as the engine's output has it."""
    answers = case['response']
    names = answers.get('names')
    given = answers['codes'] if names else answers['values']
    raw = [p['values'] if 'values' in p else ('levels', p['levels'], p['codes']) for p in case['predictors']]
    at = lambda p, i: raw[p][2][i] if isinstance(raw[p], tuple) else raw[p][i]
    some = [any(at(p, i) is not None for p in range(len(raw))) for i in range(len(given))]
    grouped = case.get('groups')
    used = [i for i, y in enumerate(given) if y is not None and some[i] and (grouped is None or grouped[i] is not None)]
    opened = [i for i, y in enumerate(given) if y is None and some[i]]
    every = used + opened
    n = len(used)
    columns = [('levels', c[1], [c[2][i] for i in every]) if isinstance(c, tuple) else [c[i] for i in every] for c in raw]
    options = {'depth': case['size'] if case['limit'] == 'depth' else 10**9, 'leaves': case['size'] if case['limit'] == 'leaves' else None,
               'minLeaf': case['minLeaf'], 'tries': case.get('tries'), 'share': case['sample'], 'rate': case['rate']}
    counts = []
    if names:
        y, k = [given[i] for i in used] + [0] * len(opened), len(names)
        counts = [y[:n].count(c) for c in range(k)]
        weights = [F(n, k * c) for c in counts] if case['prior'] == 'equal' else [F(1)] * k
        flat, scale = UNIT / 10**12, D(1)
    else:
        y, k, weights = [D(given[i]) for i in used] + [D(0)] * len(opened), 0, None
        # The engine's unit: the power of two next below the largest departure from the first value.
        scale = D(2) ** (math.frexp(max(abs(given[i] - given[used[0]]) for i in used))[1] - 1)
        flat = UNIT / 10**12
    study = Study(columns, y, k, weights, options, flat)
    study.scale, study.near_tie, study.bounded = scale, False, False
    rows, everyone = list(range(n)), list(range(len(every)))
    classes = y[:n] if names else None
    groups = compact([grouped[i] for i in used]) if grouped else None
    rng = np.random.default_rng(case['seed'])
    most, choose = case['trees'], case['choose']
    kind = case['validation']
    if kind == 'auto':
        kind = 'folds' if n <= 2000 else 'held'
    total = lambda part: sum(weight(study, i) for i in part)
    curve = lambda history, part: [sum(weight(study, i) * study.loss(scores[i], i) for i in part) for scores in history]
    add = lambda a, b: [u + v for u, v in zip(a, b)] if a else b
    fold = parts = None
    if kind == 'folds':
        fold = deal(n, case['folds'], classes, groups, rng)
    elif kind == 'held':
        out = min(max(int(case['held'] * n + 0.5), 1 + choose), n - 1)
        first = max(out // 2, 1) if choose else out
        judge = hold_out(n, first, classes, groups, rng)
        rest = [i for i in rows if not judge[i]]
        chooses = [False] * len(rest)
        if choose:
            chooses = hold_out(len(rest), out - first, [classes[i] for i in rest] if names else None,
                               compact([groups[i] for i in rest]) if groups else None, rng)
        parts = [i for i, c in zip(rest, chooses) if not c], [i for i, c in zip(rest, chooses) if c], [i for i in rows if judge[i]]

    def validated(most):
        """The models that judge, each with its rows and rounds; and the choice of the rounds."""
        judges, learned, held, chosen, judging, choosing = [], [], [], most, None, None
        if kind == 'folds':
            count = case['folds']
            part = lambda *without: [i for i in rows if fold[i] not in without]
            only = lambda v: [i for i in rows if fold[i] == v]
            models = []
            for v in range(count):
                model = study.boost(part(v), most, rng, everyone)
                models.append(model)
                learned, held = add(learned, curve(model[2], part(v))), add(held, curve(model[2], only(v)))
            each = [most] * count
            if choose:
                without = [[] for _ in range(count)]
                for v in range(1, count):
                    for u in range(v):
                        history = study.boost(part(u, v), most, rng, everyone)[2]
                        without[v] = add(without[v], curve(history, only(u)))
                        without[u] = add(without[u], curve(history, only(v)))
                each = [best_round(losses) for losses in without]
                chosen = best_round(held)
            learned = [v / total(rows) / (count - 1) for v in learned]
            held = [v / total(rows) for v in held]
            judges = [(models[v], only(v), each[v]) for v in range(count)]
            judging, choosing = n, n if choose else 0
        elif kind == 'held':
            learn, choosers, judge = parts
            model = study.boost(learn, most, rng, everyone)
            watched = choosers if choose else judge
            learned = [v / total(learn) for v in curve(model[2], learn)]
            held = [v / total(watched) for v in curve(model[2], watched)]
            chosen = best_round(held) if choose else most
            judges, judging, choosing = [(model, judge, chosen)], len(judge), len(choosers)
        return judges, learned, held, chosen, judging, choosing
    judges, learned, held, chosen, judging, choosing = validated(most)

    # The permutation importance: every row judged predicted again with another row's value.
    judged, falls = {}, [{} for _ in columns]
    for model, part, rounds in judges:
        for i in part:
            judged[i] = (study.predict(model, i, rounds), model[0])
        for p in range(len(columns)):
            for i in part:
                falls[p][i] = D(0)
            for _ in range(10):
                for i, j in zip(part, rng.permutation(len(part))):
                    moved = study.predict(model, i, rounds, {p: study.value(p, part[j])})
                    falls[p][i] += (judged_loss(study, moved, i, judging) - judged_loss(study, judged[i][0], i, judging)) / 10
    root = (lambda v: max(v, D(0)).sqrt()) if not names else (lambda v: v)
    show = (lambda s: s[0]) if not names else study.chances
    order = sorted(judged)
    shuffled, held_out = [None] * len(columns), None
    if judged:
        base = sum(weight(study, i) * judged_loss(study, judged[i][0], i, judging) for i in order) / total(order)
        found = [mean_fall(study, order, [falls[p][i] for i in order], groups) for p in range(len(columns))]
        for p, tells in enumerate(holm([p for *_, p in found], 0.025)):
            shuffled[p] = {'loss': root(base + found[p][0]), 'ratio': found[p][1], 'tells': tells, 'alone': found[p][2] < 0.025}
        _, ratio, p = mean_fall(study, order, [judged_loss(study, judged[i][1], i, judging) - judged_loss(study, judged[i][0], i, judging) for i in order], groups)
        # The guess names the class with the most weight in all of the rows judged.
        named = capped = None
        beats = p < 0.025
        mean_loss = lambda of: sum(weight(study, i) * of(i) for i in order) / total(order)
        if names:
            by = [sum(weight(study, i) for i in order if y[i] == c) for c in range(k)]
            named = next(c for c in range(k) if by[c] >= max(by) * (1 - D('1e-9')))
            ruled = sum(study.loss(judged[i][0], i) > D(2 * judging).ln() for i in order)
            if ruled:
                capped = {'rows': ruled, 'loss': mean_loss(lambda i: study.loss(judged[i][0], i))}
                beats = beats and capped['loss'] < mean_loss(lambda i: judged_loss(study, judged[i][1], i, judging))
        held_out = {'model': accuracy(study, order, [judged[i][0] for i in order]), 'guess': accuracy(study, order, [judged[i][1] for i in order], named),
                    'ratio': ratio, 'p': p, 'beats': beats, 'capped': capped,
                    'rows': [used[i] for i in order], 'fits': [show(judged[i][0]) for i in order]}

    study.near_tie = False
    model = study.boost(rows, chosen, rng, everyone)
    own = {i: study.predict(model, i, chosen) for i in everyone}
    gains = [D(0)] * len(columns)
    for nodes in model[1]:
        for node in nodes:
            if 'rule' in node:
                gains[node['rule']['predictor']] += D(node['gain'].numerator) / D(node['gain'].denominator)
    relative = [100 * g / max(gains) if max(gains) else D(0) for g in gains]

    def places(p):
        c = columns[p]
        if isinstance(c, tuple):
            return [k for k in range(c[1]) if k in c[2][:n]]
        known = sorted(set(c[:n]) - {None})
        if len(known) > 12:
            low, high = known[0], known[-1]
            known = [high if i == 30 else low + (high - low) * (i / 30) for i in range(31)]
        return known

    def means(points):
        lines = []
        for instead in points:
            each = [study.predict(model, i, chosen, instead) for i in rows]
            shown = [[s[0]] for s in each] if not names else [study.chances(s) for s in each]
            lines.append([sum(column) / n for column in zip(*shown)])
        return [list(line) for line in zip(*lines)]

    top = sorted((p for p in range(len(columns)) if relative[p] > 0), key=lambda p: (-round(relative[p] * 10**8), p))[:4]
    dependence = [{'predictor': p, 'at': places(p), 'mean': means([{p: v} for v in places(p)])} for p in top]
    pair = None
    if study.outputs == 1 and len(top) > 1:
        some = spaced(n, 200)

        def centred(*fixed):
            line = [sum(study.predict(model, i, chosen, {p: study.value(p, j) for p in fixed})[0] for i in some) / len(some) for j in some]
            return [v - sum(line) / len(line) for v in line]

        single, pairs = {p: centred(p) for p in top}, []
        for a, b in itertools.combinations(top, 2):
            both = centred(a, b)
            left = sum((v - s - t) ** 2 for v, s, t in zip(both, single[a], single[b]))
            whole_ = sum(v * v for v in both)
            left = left if left > D('1e-20') * whole_ else D(0)
            pairs.append({'first': a, 'second': b, 'share': left / whole_ if whole_ else D(0), 'size': (left / len(some)).sqrt()})
        most_ = max(q['size'] for q in pairs)
        drawn = None
        if most_ > 0:
            q = next(q for q in pairs if q['size'] >= most_ * (1 - D('1e-8')))
            x, line = q['first'], q['second']
            if isinstance(columns[x], tuple) and not isinstance(columns[line], tuple):
                x, line = line, x
            c = columns[line]
            if isinstance(c, tuple):
                here = [(-c[2][:n].count(k), k) for k in range(c[1]) if k in c[2][:n]]
                of = sorted(k for _, k in sorted(here)[:5])
            else:
                known = sorted(v for v in c[:n] if v is not None)
                of = sorted({known[((len(known) - 1) * tenth + 5) // 10] for tenth in (1, 5, 9)})
            drawn = {'x': x, 'line': line, 'at': places(x), 'of': of, 'mean': [means([{x: v, line: l} for v in places(x)])[-1] for l in of]}
        pair = {'pairs': pairs, 'drawn': drawn}
        largest = next(q for q in reversed(pairs) if q['size'] == most_)
        if held_out and held_out['beats'] and choose and largest['share'] >= D('0.05'):
            # The same rows judged by trees of one question, which can only add up what each predictor does.
            study.options = {**options, 'depth': 1, 'leaves': None}
            rounds = 3 * most
            stumps = validated(rounds)
            alone = {i: judged_loss(study, study.predict(model, i, own), i, judging) for model, part, own in stumps[0] for i in part}
            _, ratio, p = mean_fall(study, order, [alone[i] - judged_loss(study, judged[i][0], i, judging) for i in order], groups)
            pair['alone'] = {'trees': stumps[3], 'loss': root(sum(weight(study, i) * alone[i] for i in order) / total(order)), 'ratio': ratio, 'p': p,
                             'together': all(own < rounds for *_, own in stumps[0]) and p < 0.025}
            study.options = options

    def beyond(i):
        out = []
        for p, c in enumerate(columns):
            v = study.value(p, i)
            known = [study.value(p, j) for j in rows if study.value(p, j) is not None]
            if v is not None and (v not in known if isinstance(c, tuple) else v < min(known) or v > max(known)):
                out.append(p)
        return out

    result = {
        'n': n, 'leftOut': sum(y is not None for y in given) - n, 'rows': used, 'counts': counts,
        'validation': {'kind': kind, 'folds': case['folds'] if kind == 'folds' else None, 'judging': judging, 'choosing': choosing,
                       'groups': max(groups) + 1 if groups else None},
        'trees': {'most': most, 'chosen': chosen, 'each': [rounds for *_, rounds in judges] or None},
        'curve': {'learned': [root(v) for v in learned], 'held': [root(v) for v in held]} if held else None,
        'repeats': 0 if groups or all(isinstance(c, tuple) for c in columns) else sum(
            sum(all(study.value(p, i) == study.value(p, j) for p in range(len(columns))) for j in rows) > 1 for i in rows),
        'own': accuracy(study, rows, [own[i] for i in rows]), 'held': held_out,
        'fits': [show(own[i]) for i in rows],
        'importance': [{'relative': r, 'shuffled': s} for r, s in zip(relative, shuffled)],
        'dependence': dependence, 'pair': pair,
        'predicted': [{'row': i, 'fit': show(own[n + j]), 'beyond': beyond(n + j)} for j, i in enumerate(opened)],
    }
    result['agrees'] = with_scikit(study, case, rows, chosen, own, names)
    result['bounded'] = study.bounded
    return result


def with_scikit(study, case, rows, rounds, own, names):
    """Whether scikit-learn gives the same scores: None where its rules differ."""
    if study.near_tie or study.bounded or case['sample'] < 1 or case.get('tries') or rounds == 0 or case['prior'] == 'equal':
        return None
    if any(isinstance(c, tuple) or None in c or len({np.float32(v) for v in c}) != len(set(c)) for c in study.columns):
        return None
    x = np.array(study.columns, float).T
    kwargs = dict(n_estimators=rounds, learning_rate=case['rate'], min_samples_leaf=case['minLeaf'], random_state=0,
                  max_depth=case['size'] if case['limit'] == 'depth' else None, max_leaf_nodes=case['size'] if case['limit'] == 'leaves' else None)
    if names:
        model = GradientBoostingClassifier(**kwargs).fit(x[rows], [study.y[i] for i in rows])
        theirs, ours = model.predict_proba(x), [study.chances(own[i]) for i in range(len(x))]
    else:
        model = GradientBoostingRegressor(**kwargs).fit(x[rows], [float(study.y[i]) for i in rows])
        theirs, ours = model.predict(x)[:, None], [own[i] for i in range(len(x))]
    ours = np.array([[float(v) for v in line] for line in ours])
    assert np.abs(ours - theirs).max() <= 1e-9 * max(1, np.abs(ours).max()), (case['name'], np.abs(ours - theirs).max())
    return True


# ---- The cases ----

DEFAULTS = {'trees': 10, 'rate': 0.1, 'limit': 'depth', 'size': 3, 'minLeaf': 3, 'sample': 1.0, 'tries': None, 'choose': True,
            'validation': 'folds', 'folds': 4, 'held': 0.3, 'prior': 'data', 'seed': 1}


def random_case(rng, name, n, kinds, classes=0, missing=0.0, unknown=0, noise=0.6, centre=0.0, scale=1.0, **settings):
    """Predictors of the kinds given ("wide", "few" or a number of levels), a threshold, a slope and an
    interaction in the response, some values missing and `unknown` rows with no response."""
    predictors, columns = [], []
    for kind in kinds:
        if kind == 'wide':
            column = [round(rng.uniform(0, 10), 2) for _ in range(n + unknown)]
        elif kind == 'few':
            column = [float(rng.randrange(5)) for _ in range(n + unknown)]
        else:
            column = [rng.randrange(kind) for _ in range(n + unknown)]
        columns.append(column)
        shown = [None if rng.random() < missing else v for v in column]
        predictors.append({'codes': shown, 'levels': kind} if isinstance(kind, int) else {'values': shown})
    score = []
    for i in range(n + unknown):
        s = rng.gauss(0, noise)
        for p, (kind, column) in enumerate(zip(kinds, columns)):
            v = column[i]
            half = kind / 2 if isinstance(kind, int) else 2 if kind == 'few' else 5
            s += (2.0 * (v > half) if p == 0 else 1.5 * v / half if p == 1 else 1.2 * (v > half) * (columns[0][i] > (kinds[0] == 'wide') * 5) if p == 2 else 0)
        score.append(s)
    if classes:
        ranks = sorted(range(n + unknown), key=lambda i: score[i])
        codes = [0] * (n + unknown)
        for place, i in enumerate(ranks):
            codes[i] = min(int(place * classes / (n + unknown)), classes - 1)
        response = {'codes': codes[:n] + [None] * unknown, 'names': [f'class {k + 1}' for k in range(classes)]}
    else:
        response = {'values': [centre + scale * round(s * 64) / 64 for s in score[:n]] + [None] * unknown}
    return {'name': name, 'response': response, 'predictors': predictors, 'groups': None, **DEFAULTS, **settings}


def doubles(x, y, rounds, rate, x_new):
    """The same algorithm for two classes and trees of one question, in NumPy's doubles: the log-odds
    of the rows of x_new."""
    order = np.argsort(x, axis=0, kind='stable')
    ranked = np.take_along_axis(x, order, 0)
    ends = ranked[1:] > ranked[:-1]
    f, f_new = (np.full(len(v), math.log(y.mean() / (1 - y.mean()))) for v in (x, x_new))
    left = np.arange(1, len(y))[:, None]
    for _ in range(rounds):
        p = 1 / (1 + np.exp(-f))
        g, h = y - p, p * (1 - p)
        d = (g - g.mean())[order].cumsum(0)[:-1]
        gain = np.where(ends, d * d * len(y) / (left * (len(y) - left)), 0)
        k = np.argmax(gain.T.ravel() >= gain.max() - 1e-10 * ((g - g.mean()) ** 2).sum())
        j, at = divmod(int(k), len(y) - 1)
        threshold = (ranked[at, j] + ranked[at + 1, j]) / 2
        side = x[:, j] <= threshold
        step = [rate * float(np.clip(g[s].sum() / h[s].sum(), -4, 4)) for s in (side, ~side)]
        f += np.where(side, *step)
        f_new += np.where(x_new[:, j] <= threshold, *step)
    return f_new


def main():
    rng = random.Random(20261229)
    cases = [
        random_case(rng, 'a number, folds', 60, ['wide', 'wide', 'wide'], unknown=3, seed=11),
        random_case(rng, 'a number, half the rows a tree', 60, ['wide', 'few', 4, 'wide'], sample=0.5, unknown=4, missing=0.08, trees=14, seed=12),
        random_case(rng, 'a number, two predictors a split and six leaves', 50, ['wide', 'few', 5, 'wide'], limit='leaves', size=6, tries=2, minLeaf=2, sample=0.7, seed=13),
        random_case(rng, 'a number, a share held out', 70, ['wide', 'wide', 3], validation='held', held=0.4, trees=20, rate=0.3, seed=14),
        random_case(rng, 'a number, a share held out and the trees given', 50, ['wide', 'few'], validation='held', choose=False, trees=8, seed=15),
        random_case(rng, 'a number, nothing held out', 40, ['wide', 'wide'], validation='none', choose=False, trees=12, size=2, seed=16),
        random_case(rng, 'a number, folds and the trees given', 40, ['wide', 6], choose=False, trees=6, folds=3, minLeaf=1, seed=17),
        random_case(rng, 'two classes, folds', 60, ['wide', 'wide', 'wide'], 2, unknown=3, seed=18),
        random_case(rng, 'two classes, half the rows a tree', 70, ['wide', 'few', 4], 2, sample=0.5, missing=0.1, unknown=3, trees=14, rate=0.2, seed=19),
        random_case(rng, 'two classes, equally common', 60, ['wide', 5], 2, prior='equal', size=2, seed=20),
        random_case(rng, 'two classes, steps past the bound', 50, ['wide', 'few'], 2, rate=1.0, minLeaf=1, noise=0.2, trees=8, seed=21),
        random_case(rng, 'three classes, folds', 60, ['wide', 'wide', 4], 3, unknown=2, folds=3, trees=8, seed=22),
        random_case(rng, 'three classes, a share held out', 70, ['wide', 'wide'], 3, validation='held', prior='equal', trees=10, sample=0.6, seed=23),
        random_case(rng, 'four classes, nothing held out', 60, ['wide', 'wide', 'wide'], 4, validation='none', choose=False, trees=6, seed=24),
        random_case(rng, 'only noise', 50, ['wide', 'wide'], noise=0.0, seed=25),
        random_case(rng, 'a billion off', 40, ['wide', 'few'], centre=1e9, folds=3, seed=26),
        random_case(rng, 'near 1e150', 40, ['wide', 'few'], scale=2.0**498, folds=3, seed=27),
        random_case(rng, 'near 1e-150', 40, ['wide', 'few'], scale=2.0**-498, folds=3, seed=28),
        random_case(rng, 'groups kept whole', 60, ['wide', 'wide'], groups=[i // 5 for i in range(60)], folds=4, seed=29),
        random_case(rng, 'groups, a share held out', 60, ['wide', 'wide'], 2, groups=[(i * 7) % 15 for i in range(60)], validation='held', held=0.4, seed=30),
        random_case(rng, 'missing often', 60, ['wide', 5, 'few'], missing=0.35, unknown=3, folds=3, minLeaf=2, seed=31),
    ]
    # Two classes, one of them rare; the same at a learning rate of 1; and a response of pure noise.
    rare = cases[9]
    ranks = sorted(range(60), key=lambda i: (rare['predictors'][0]['values'][i], i))
    rare['response']['codes'] = [int(ranks.index(i) >= 50) if i % 9 else int(i % 27 == 0) for i in range(60)]
    cases[10]['response']['codes'] = [int(v > 9 or i % 17 == 3) for i, v in enumerate(cases[10]['predictors'][0]['values'])]
    cases[14]['response']['values'] = [round(rng.gauss(0, 1) * 64) / 64 for _ in range(50)]
    # Two predictors that only count together, some rows given twice.
    joint = random_case(rng, 'a pair that works together', 90, ['wide', 'wide', 'wide'], trees=16, rate=0.4, seed=32)
    one, two, _ = (p['values'] for p in joint['predictors'])
    for j in range(3):
        for i in (80, 85):
            joint['predictors'][j]['values'][i] = joint['predictors'][j]['values'][i - 80]
    joint['response']['values'] = [round((3.0 * (one[i] > 5) * (two[i] > 5) + 0.02 * one[i] + rng.gauss(0, 0.2)) * 64) / 64 for i in range(90)]
    cases.append(joint)
    for case in cases:
        case['expected'] = solve(case)
        print(case['name'], case['expected']['trees'], case['expected']['agrees'], case['expected']['bounded'], file=sys.stderr)
    agreed = sum(bool(case['expected']['agrees']) for case in cases)
    seen = 0
    while seen < 60:
        case = random_case(rng, f'random {seen}', rng.randrange(20, 60), ['wide'] * rng.randrange(1, 4), rng.choice([0, 0, 2, 3]), validation='none', choose=False,
                           limit=rng.choice(['depth', 'leaves']), size=rng.randrange(2, 5), rate=rng.choice([0.05, 0.1, 0.5]), trees=rng.randrange(2, 9), minLeaf=rng.randrange(1, 6))
        seen += bool(solve(case)['agrees'])
    print(f'{agreed} of {len(cases)} cases and {seen} random ones agree with scikit-learn', file=sys.stderr)

    # scikit-learn's published example.
    x, y = make_hastie_10_2(random_state=0)
    right = float(np.mean((doubles(x[:2000], (y[:2000] > 0).astype(float), 100, 1.0, x[2000:]) > 0) == (y[2000:] > 0)))
    print(f'the spheres: {right}', file=sys.stderr)
    assert abs(right - 0.913) < 0.0005
    # Friedman's first function, its values to 6 decimals.
    x, y = make_friedman1(n_samples=1200, random_state=0, noise=1.0)
    x, y = x.round(6), y.round(6)
    model = GradientBoostingRegressor(n_estimators=100, learning_rate=0.1, max_depth=1, random_state=0).fit(x[:200], y[:200])
    mse = float(((model.predict(x[200:]) - y[200:]) ** 2).mean())
    assert abs(mse - 5.009154859960321) < 1e-4, mse

    def plain(v):
        if isinstance(v, D):
            return float(v)
        if isinstance(v, dict):
            return {k: plain(w) for k, w in v.items()}
        return [plain(w) for w in v] if isinstance(v, (list, tuple)) else v

    print(json.dumps({'source': 'scripts/references/gradientBoosting.py (exact fractions and 45-digit decimals, checked against scikit-learn)',
                      'cases': plain(cases), 'friedman': {'x': x.T.tolist(), 'y': y.tolist(), 'learn': 200, 'mse': mse}}, separators=(',', ':')))


if __name__ == '__main__':
    main()
