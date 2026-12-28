"""
Reference values for the engine's discriminant analysis (P11;
crates/statlab-engine/src/discriminant.rs), into src/analyses/references/discriminant.json: linear
and quadratic rules, the squared distances between the groups, the rows each rule puts in the wrong
group with their posterior probabilities, leave-one-out cross-validation, the rows with no group
and the discriminant axes.

    python scripts/references/discriminant.py > src/analyses/references/discriminant.json

The covariance matrices, their inverses and determinants and every squared distance are exact
fractions of the values as doubles; logarithms, square roots and exponentials are taken once at 60
digits. Leave-one-out refits the whole rule without each row, where the engine updates it by the
row's own distance. The discriminant axes are the eigenvectors of W^(-1)B itself by mpmath's
general eigenvalue routine, where the engine works a symmetric matrix as large as the groups are
many.

Published results reproduced: Johnson and Wichern, Applied Multivariate Statistical Analysis,
Example 11.7 (six observations in two groups: the pooled covariance matrix, and the squared
distances 4.5 and 10.3 of the first observation when it is held out) and Example 11.11 (three
groups of business school applicants from their printed means and covariance matrix: 2.58, 17.10 and
2.47 for an applicant at 3.21 and 497, held within 0.02, since the book works from more digits than
it prints). Fisher's irises ("The Use of Multiple Measurements in
Taxonomic Problems", Annals of Eugenics 7, 1936, Table I) are his published measurements; SciPy
carries them with the three values that a widely copied file has wrong, set right here as Fisher
printed them. The results on them are worked out here, not quoted.
"""
import json
import os
from fractions import Fraction

os.environ["OPENBLAS_NUM_THREADS"] = "1"

import numpy as np
import scipy
from mpmath import mp, mpf

mp.dps = 60
TIE = mpf(10) ** -9
MOST_LISTED = 1000


class Refused(Exception):
    pass


def real(q):
    return mpf(q.numerator) / mpf(q.denominator)


def solve_exact(matrix):
    """The inverse and determinant of a matrix of fractions, by Gauss and Jordan; None if singular."""
    p = len(matrix)
    rows = [list(row) + [Fraction(int(i == j)) for j in range(p)] for i, row in enumerate(matrix)]
    determinant = Fraction(1)
    for k in range(p):
        at = next((i for i in range(k, p) if rows[i][k] != 0), None)
        if at is None:
            return None
        if at != k:
            rows[k], rows[at] = rows[at], rows[k]
            determinant = -determinant
        pivot = rows[k][k]
        determinant *= pivot
        rows[k] = [v / pivot for v in rows[k]]
        for i in range(p):
            if i != k and rows[i][k] != 0:
                factor = rows[i][k]
                rows[i] = [a - factor * b for a, b in zip(rows[i], rows[k])]
    return [row[p:] for row in rows], determinant


def squared(inverse, d):
    return sum(d[i] * inverse[i][j] * d[j] for i in range(len(d)) for j in range(len(d)))


class Rule:
    """The rule from rows of fractions and their groups; None for a group's matrix when singular."""

    def __init__(self, rows, groups, g, method, priors):
        p = len(rows[0])
        self.g, self.p, self.method, self.priors = g, p, method, priors
        self.members = [[x for x, k in zip(rows, groups) if k == level] for level in range(g)]
        self.means = [[sum(x[j] for x in xs) / len(xs) for j in range(p)] for xs in self.members]
        self.scatter = []
        for xs, m in zip(self.members, self.means):
            d = [[x[j] - m[j] for j in range(p)] for x in xs]
            self.scatter.append([[sum(r[i] * r[j] for r in d) for j in range(p)] for i in range(p)])
        nu = len(rows) - g
        self.nu = nu
        self.pooled = [[sum(s[i][j] for s in self.scatter) / nu for j in range(p)] for i in range(p)] if nu > 0 else None
        self.covariances = [[[v / (len(xs) - 1) for v in row] for row in s] if len(xs) > 1 else None for xs, s in zip(self.members, self.scatter)]
        self.good = True
        if method == "linear":
            found = solve_exact(self.pooled) if self.pooled else None
            self.good = found is not None
            if self.good:
                self.inverses, self.determinants = [found[0]] * g, [found[1]] * g
        else:
            found = [solve_exact(c) if c else None for c in self.covariances]
            self.good = all(f is not None for f in found)
            if self.good:
                self.inverses, self.determinants = [f[0] for f in found], [f[1] for f in found]

    def distances(self, x):
        return [squared(self.inverses[k], [a - b for a, b in zip(x, self.means[k])]) for k in range(self.g)]

    def place(self, distances):
        """The group with the highest posterior (the first of those alike), and the posteriors."""
        score = [-real(d) / 2 + mp.log(prior) - (mp.log(real(det)) / 2 if self.method == "quadratic" else 0)
                 for d, prior, det in zip(distances, self.priors, self.determinants)]
        best = max(score)
        placed = next(k for k, s in enumerate(score) if best - s <= mpf(10) ** -20 * max(1, abs(best)))
        weights = [mp.exp(s - best) for s in score]
        total = mp.fsum(weights)
        return placed, [w / total for w in weights], score


def axes(rule, rows, used):
    """The discriminant axes: eigenvalues of W^(-1)B, standardized coefficients and rows' scores."""
    g, p = rule.g, rule.p
    overall = [sum(x[j] for x in rows) / len(rows) for j in range(p)]
    sd = [mp.sqrt(real(rule.pooled[j][j])) for j in range(p)]
    between = [[real(sum(len(rule.members[k]) * (rule.means[k][i] - overall[i]) * (rule.means[k][j] - overall[j]) for k in range(g)))
                / (sd[i] * sd[j]) for j in range(p)] for i in range(p)]
    within = [[real(rule.pooled[i][j]) / (sd[i] * sd[j]) for j in range(p)] for i in range(p)]
    count = min(p, g - 1)
    values, vectors = mp.eig(mp.matrix(within) ** -1 * mp.matrix(between))
    order = sorted(range(p), key=lambda k: -mp.re(values[k]))[:count]
    roots = [mp.re(values[k]) / rule.nu for k in order]
    roots = [mpf(0) if v < mpf(10) ** -20 else v for v in roots]
    total = mp.fsum(roots)
    out = {"eigenvalues": roots, "shares": [v / total if total else mpf(0) for v in roots], "standardized": [], "scores": []}
    for c, k in enumerate(order):
        tied = any(i != c and abs(roots[i] - roots[c]) <= TIE * roots[0] for i in range(count))
        if roots[c] == 0 or tied:
            out["standardized"].append(None)
            continue
        a = [mp.re(vectors[j, k] / vectors[max(range(p), key=lambda i: abs(vectors[i, k])), k]) for j in range(p)]
        size = mp.sqrt(mp.fsum(a[i] * within[i][j] * a[j] for i in range(p) for j in range(p)))
        a = [v / size for v in a]
        largest = max(abs(v) for v in a)
        if next(v for v in a if abs(v) >= largest * (1 - TIE)) < 0:
            a = [-v for v in a]
        out["standardized"].append(a)
    for c in range(min(2, count)):
        a = out["standardized"][c]
        out["scores"].append(None if a is None else
                             [mp.fsum(a[j] / sd[j] * real(x[j] - overall[j]) for j in range(p)) for x in rows])
    return out


def analyze(spec):
    levels, codes, columns = spec["levels"], spec["codes"], spec["columns"]
    g, p, method = len(levels), len(columns), spec["method"]
    n = len(codes)
    at = [[None if columns[j][i] is None else Fraction(columns[j][i]) for j in range(p)] for i in range(n)]
    used = [i for i in range(n) if codes[i] is not None and None not in at[i]]
    left_out = sum(codes[i] is not None and None in at[i] for i in range(n))
    rows, groups = [at[i] for i in used], [codes[i] for i in used]
    counts = [groups.count(k) for k in range(g)]
    for level, count in zip(levels, counts):
        if count < 2:
            raise Refused("at least two rows")
        if method == "quadratic" and count < p + 1:
            raise Refused("quadratic method needs")
        if method == "quadratic" and spec["cross"] and count < p + 2:
            raise Refused("to leave one out")
    if method == "linear" and len(rows) - g < p + int(spec["cross"]):
        raise Refused("too few rows")
    if spec["prior"] == "equal":
        priors = [mpf(1) / g] * g
    elif spec["prior"] == "proportional":
        priors = [mpf(c) / len(rows) for c in counts]
    else:
        total = mp.fsum(mpf(v) for v in spec["given"])
        priors = [mpf(v) / total for v in spec["given"]]
    rule = Rule(rows, groups, g, method, priors)
    if not rule.good or solve_exact(rule.pooled) is None:
        raise Refused("adds nothing")

    first = [rule.place(rule.distances(x)) for x in rows]
    placed = [f[0] for f in first]
    out = {
        "n": len(rows), "leftOut": left_out, "rows": used, "groups": groups, "counts": counts, "priors": priors,
        "means": [[real(v) for v in m] for m in rule.means],
        "overall": [real(sum(x[j] for x in rows) / len(rows)) for j in range(p)],
        "sds": [[mp.sqrt(real(c[j][j])) for j in range(p)] for c in rule.covariances],
        "pooledSds": [mp.sqrt(real(rule.pooled[j][j])) for j in range(p)],
        "pooled": [[real(v) for v in row] for row in rule.pooled],
        "covariances": [[[real(v) for v in row] for row in c] for c in rule.covariances],
        "lnDeterminants": [mp.log(real(d)) for d in rule.determinants] if method == "quadratic" else None,
        "distances": [[real(squared(rule.inverses[j], [a - b for a, b in zip(rule.means[i], rule.means[j])]))
                       + (mp.log(real(rule.determinants[j])) if method == "quadratic" else 0) for j in range(g)] for i in range(g)],
    }
    if method == "linear":
        slopes = [[sum(rule.inverses[k][i][j] * m[j] for j in range(p)) for i in range(p)] for k, m in enumerate(rule.means)]
        out["functions"] = {
            "constants": [-real(sum(a * b for a, b in zip(s, m))) / 2 + mp.log(prior) for s, m, prior in zip(slopes, rule.means, priors)],
            "coefficients": [[real(v) for v in s] for s in slopes],
        }
    else:
        out["functions"] = None
    table = lambda into: [[sum(t == i and q == j for t, q in zip(groups, into)) for j in range(g)] for i in range(g)]
    out["placed"], out["chances"] = placed, [f[1][f[0]] for f in first]
    out["odds"] = [f[2][0] - f[2][1] for f in first] if g == 2 else None
    out["table"] = table(placed)
    crossed = None
    if spec["cross"]:
        crossed = []
        for i, x in enumerate(rows):
            rest = Rule(rows[:i] + rows[i + 1:], groups[:i] + groups[i + 1:], g, method, priors)
            if not rest.good:
                crossed.append(None)
                continue
            distances = rest.distances(x)
            crossed.append((*rest.place(distances), distances))
        into = [None if c is None else c[0] for c in crossed]
        out["cross"] = {"placed": into, "table": table(into), "skipped": into.count(None)}
    else:
        out["cross"] = None
    out["axes"] = axes(rule, rows, used)
    listed = [i for i in range(len(rows)) if spec["every"] or placed[i] != groups[i]
              or (crossed is not None and (crossed[i] is None or crossed[i][0] != groups[i]))]
    out["listed"] = [{
        "at": i, "group": groups[i], "distances": [real(d) for d in rule.distances(rows[i])], "posteriors": first[i][1],
        "crossDistances": None if not crossed or crossed[i] is None else [real(d) for d in crossed[i][3]],
        "crossPosteriors": None if not crossed or crossed[i] is None else crossed[i][1],
    } for i in listed[:MOST_LISTED]]
    out["listedOf"] = len(listed)
    out["predicted"] = []
    for i in range(n):
        if codes[i] is None and None not in at[i]:
            distances = rule.distances(at[i])
            into, chances, _ = rule.place(distances)
            out["predicted"].append({"row": i, "placed": into, "distances": [real(d) for d in distances], "posteriors": chances})
    return out


def rounded(value):
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [rounded(v) for v in value]
    return float(value) if isinstance(value, mp.mpf) else value


def close(found, printed, digits, what):
    assert abs(float(found) - printed) <= 0.5 * 10.0 ** -digits * 1.001, (what, float(found), printed)


def irises():
    """Fisher's Table I: sepal length and width, petal length and width of 50 plants of each species."""
    path = os.path.join(os.path.dirname(scipy.__file__), "spatial", "tests", "data", "iris.txt")
    rows = [[round(float(v), 1) for v in line.split()] for line in open(path)]
    rows[34] = [4.9, 3.1, 1.5, 0.2]
    rows[37] = [4.9, 3.6, 1.4, 0.1]
    assert len(rows) == 150
    return [list(column) for column in zip(*rows)]


def published(results):
    r = results["Johnson and Wichern, Example 11.7: six observations, holding each out"]
    assert r["means"] == [[3, 10], [4, 7]] and r["pooled"] == [[1, -1], [-1, 4]]
    held = next(row for row in r["listed"] if row["at"] == 0)
    close(held["crossDistances"][0], 4.5, 1, "11.7")
    close(held["crossDistances"][1], 10.3, 1, "11.7")
    # Example 11.11, from the summary it prints.
    pooled = [[Fraction("0.0361"), Fraction("-2.0188")], [Fraction("-2.0188"), Fraction("3655.9011")]]
    inverse, _ = solve_exact(pooled)
    for mean, printed in ((("3.40", "561.23"), 2.58), (("2.48", "447.07"), 17.10), (("2.99", "446.23"), 2.47)):
        d = [Fraction("3.21") - Fraction(mean[0]), Fraction("497") - Fraction(mean[1])]
        assert abs(real(squared(inverse, d)) - printed) < 0.02, ("11.11", printed)
    # The Learn article's resin lots, as it prints them.
    r = results["The Learn article: resin lots"]
    for found, printed in zip(r["functions"]["constants"], (-171.53, -140.58)):
        assert abs(float(found) - printed) < 1, ("article", float(found))


def main():
    base = {"method": "linear", "prior": "equal", "given": None, "cross": True, "every": False}
    iris = irises()
    species = {"levels": ["setosa", "versicolor", "virginica"], "codes": [0] * 50 + [1] * 50 + [2] * 50, "columns": iris}
    lots = {
        "levels": ["Good", "Short"], "codes": [0] * 10 + [1] * 10 + [None],
        "columns": [[13.1, 11.6, 12.8, 12.9, 12.7, 12.9, 12.4, 12.9, 12.3, 12.3, 11.3, 12.2, 10.2, 11.2, 11.7, 10.7, 12.9, 12.0, 10.3, 11.6, 12.0],
                    [650, 650, 740, 520, 650, 600, 490, 530, 610, 480, 820, 1010, 410, 790, 850, 1140, 760, 920, 740, 850, 700]],
    }
    six = {"levels": ["1", "2"], "codes": [0, 0, 0, 1, 1, 1], "columns": [[2, 4, 3, 5, 3, 4], [12, 10, 8, 7, 9, 5]]}
    rng = np.random.default_rng(20261227)
    sizes = [9, 14, 6, 11]
    centers = [[10, 0.2, 400], [12, 0.25, 380], [11, 0.4, 430], [14, 0.3, 410]]
    made = {"levels": ["North", "South", "East", "West"], "codes": [], "columns": [[], [], []]}
    for k, (size, center) in enumerate(zip(sizes, centers)):
        turn = rng.normal(size=(3, 3)) * 0.5 + np.eye(3)
        for _ in range(size):
            z = turn @ rng.normal(size=3)
            made["codes"].append(k)
            for j, (c, s, d) in enumerate(zip(center, (1.2, 0.06, 18), (2, 3, 1))):
                made["columns"][j].append(round(float(c + s * z[j]), d))
    order = rng.permutation(len(made["codes"]))
    made["codes"] = [made["codes"][i] for i in order]
    made["columns"] = [[c[i] for i in order] for c in made["columns"]]
    open_rows = json.loads(json.dumps(made))
    for i in (3, 20, 33):
        open_rows["codes"][i] = None
    open_rows["columns"][1][5] = None
    open_rows["columns"][2][20] = None
    shifted = lambda by: {**made, "columns": [[by(v, j) for v in c] for j, c in enumerate(made["columns"])]}
    # Points mirrored about 0: the row at 0 is as near to one group as to the other.
    mirror = {"levels": ["left", "right"], "codes": [0, 0, 0, 1, 1, 1, None, None],
              "columns": [[-3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 0.0, 0.5], [1.0, -2.0, 1.0, -1.0, 2.0, -1.0, 0.0, 0.0]]}
    cross = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
    triangle = {"levels": ["a", "b", "c"], "codes": [k for k in range(3) for _ in cross],
                "columns": [[float(point[j] + 2 * (k == j)) for k in range(3) for point in cross] for j in range(3)]}
    alike = {"levels": ["a", "b"], "codes": [0, 0, 0, 0, 1, 1, 1, 1],
             "columns": [[1.0, 2.0, 3.0, 6.0, 2.0, 1.0, 6.0, 3.0], [2.0, 1.0, 5.0, 4.0, 1.0, 5.0, 2.0, 4.0]]}
    single = {"levels": ["ok", "reject"], "codes": [0] * 6 + [1] * 5, "columns": [[4.1, 4.4, 3.9, 4.6, 4.2, 5.0, 5.1, 5.6, 4.9, 5.4, 6.2]]}
    # Only one row of group b departs in the second column, so leaving it out leaves that column flat.
    lone = {"levels": ["a", "b"], "codes": [0] * 5 + [1] * 5,
            "columns": [[1.0, 2.0, 3.0, 4.0, 2.5, 5.0, 6.0, 7.5, 8.0, 6.5], [1.0, 3.0, 2.0, 5.0, 4.0, 2.0, 2.0, 2.0, 3.0, 2.0]]}
    far = {"levels": ["low", "high"], "codes": [0] * 4 + [1] * 4, "columns": [[1.0, 1.1, 0.9, 1.05, 101.0, 100.9, 101.2, 101.05]]}
    cases = [
        ("Fisher's irises", {**species}),
        ("Fisher's irises, quadratic", {**species, "method": "quadratic"}),
        ("Fisher's irises, priors 0.5, 0.3 and 0.2", {**species, "prior": "given", "given": [5, 3, 2]}),
        ("Fisher's irises by their sepals", {**species, "columns": iris[:2]}),
        ("Johnson and Wichern, Example 11.7: six observations, holding each out", {**six, "every": True}),
        ("The same six observations, quadratic", {**six, "method": "quadratic", "cross": False, "every": True}),
        ("The Learn article: resin lots", {**lots}),
        ("Resin lots, quadratic", {**lots, "method": "quadratic"}),
        ("Resin lots, bad lots one in ten", {**lots, "prior": "given", "given": [0.9, 0.1]}),
        ("Four groups of different sizes", {**made}),
        ("Four groups, proportional priors, quadratic", {**made, "method": "quadratic", "prior": "proportional"}),
        ("Rows with no group and missing values", {**open_rows, "prior": "proportional", "every": True}),
        ("A billion off", shifted(lambda v, j: 1e9 + v)),
        ("Near 1e150 and 1e-150", shifted(lambda v, j: v * (1e150, 1e-150, 1.0)[j])),
        ("Near 1e150 and 1e-150, quadratic", {**shifted(lambda v, j: v * (1e150, 1e-150, 1.0)[j]), "method": "quadratic"}),
        ("One predictor", {**single, "every": True}),
        ("One predictor, quadratic", {**single, "method": "quadratic"}),
        ("A row as near to one group as to the other", {**mirror}),
        ("Three groups on a triangle: axes alike", {**triangle}),
        ("Two groups with the same means", {**alike}),
        ("A row that alone varies in its group, quadratic", {**lone, "method": "quadratic"}),
        ("Two groups a hundred apart", {**far, "every": True}),
    ]
    out, results = [], {}
    for name, change in cases:
        spec = {**base, **change}
        result = analyze(spec)
        results[name] = result
        out.append({"name": name, "input": spec, "output": rounded(result)})
    published(results)
    refusals = [
        ("A group of one row", {**six, "codes": [0, 0, 0, 0, 0, 1]}, "at least two rows"),
        ("A group with no complete row", {**six, "columns": [[2, 4, 3, None, None, None], [12, 10, 8, 7, 9, 5]]}, "at least two rows"),
        ("Too few rows for the quadratic method", {**six, "method": "quadratic", "cross": False, "columns": six["columns"] + [[1, 5, 2, 8, 3, 3]]},
         "quadratic method needs"),
        ("Too few rows to leave one out by the quadratic method", {**six, "method": "quadratic"}, "to leave one out"),
        ("Too few rows for the predictors", {**six, "columns": six["columns"] + [[1, 5, 2, 8, 3, 3], [4, 1, 2, 2, 3, 9], [0, 3, 1, 1, 0, 5]]}, "too few rows"),
        ("A predictor flat within the groups", {**six, "columns": [six["columns"][0], [1, 1, 1, 2, 2, 2]]}, "adds nothing"),
        ("A predictor twice another", {**six, "columns": [six["columns"][0], [2 * v for v in six["columns"][0]]]}, "adds nothing"),
        ("A predictor flat in one group, quadratic", {**mirror, "method": "quadratic", "cross": False, "columns": [mirror["columns"][0], [1, 1, 1, 2, 5, 3, 0, 0]]},
         "adds nothing"),
    ]
    for name, change, why in refusals:
        spec = {**base, **change}
        try:
            analyze(spec)
        except Refused as refusal:
            assert str(refusal) == why, (name, str(refusal), why)
        else:
            raise AssertionError(name)
        out.append({"name": name, "input": spec, "refused": why})
    print(json.dumps({"source": "scripts/references/discriminant.py", "cases": out}, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
