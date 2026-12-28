"""Reference values for Stat > DOE > Optimal design: the largest determinant of X'X a design of N runs
can have, found by trying every design (every multiset of the candidates) in whole numbers and
fractions, and each design's criteria, worked out independently of StatLab's exchange search.

Run: python3 optimalDesign.py > ../../src/analyses/references/optimal-design.json

Each case gives the factors, the model's terms, the candidates, the runs kept and N, then the
largest determinant with how many designs reach it, the first of them and its criteria:
  - |X'X| exactly, by Bareiss's elimination in fractions. A category of L levels is coded there by
    L - 1 indicators; StatLab's orthogonal contrasts multiply every design's |X'X| by L^L
    (indicators_factor below).
  - The trace of (X'X)^-1, d = x'(X'X)^-1 x at each run and candidate, and X'X's eigenvalues by
    mpmath at 50 digits, on the contrasts themselves.

The published results the engine's tests hold beside these: the largest determinants of matrices
of -1 and +1 (Hadamard's problem; Barba 1933, Ehlich 1964, Wojtas 1964), whose squares are the
largest |X'X| of saturated main-effect designs, and the theorem that an orthogonal 2-level design
is D-optimal for the main effects (Plackett and Burman 1946).
"""

import json
from fractions import Fraction
from itertools import combinations_with_replacement, product
from math import comb, lcm

from mpmath import eigsy, inverse, matrix, mp, mpf, sqrt

mp.dps = 50


def determinant(rows):
    """|M| of a square matrix of fractions, by Gauss's elimination in fractions."""
    a = [[Fraction(x) for x in row] for row in rows]
    n = len(a)
    result = Fraction(1)
    for j in range(n):
        at = next((i for i in range(j, n) if a[i][j] != 0), None)
        if at is None:
            return Fraction(0)
        if at != j:
            a[j], a[at] = a[at], a[j]
            result = -result
        result *= a[j][j]
        for i in range(j + 1, n):
            share = a[i][j] / a[j][j]
            if share:
                a[i] = [x - share * y for x, y in zip(a[i], a[j])]
    return result


def bareiss(a):
    """|M| of a square matrix of whole numbers, by Bareiss's fraction-free elimination."""
    a = [row[:] for row in a]
    n = len(a)
    sign, last = 1, 1
    for j in range(n - 1):
        if a[j][j] == 0:
            at = next((i for i in range(j + 1, n) if a[i][j] != 0), None)
            if at is None:
                return 0
            a[j], a[at] = a[at], a[j]
            sign = -sign
        for i in range(j + 1, n):
            for h in range(j + 1, n):
                a[i][h] = (a[i][h] * a[j][j] - a[i][j] * a[j][h]) // last
        last = a[j][j]
    return sign * a[-1][-1]


def row_of(point, factors, terms, mixture, block, kept, contrasts):
    """A run's row: with whole-number indicators, or with StatLab's contrasts in mpmath."""
    row = [] if mixture else [Fraction(1)]
    if block:
        row.append(Fraction(-1 if kept else 1))
    for term in terms:
        columns = [Fraction(1)]
        for j in term:
            levels = factors[j]
            if levels is None:
                columns = [c * point[j] for c in columns]
            elif contrasts:
                i = int(point[j])
                values = []
                for c in range(1, levels):
                    size = sqrt(mpf(levels) / (c * (c + 1)))
                    values.append(-size if i < c else c * size if i == c else mpf(0))
                columns = [mpmath_of(c) * v for c in columns for v in values]
            else:
                columns = [c * (1 if point[j] == v else 0) for c in columns for v in range(1, levels)]
        row.extend(columns)
    return row


def mpmath_of(x):
    return mpf(x.numerator) / x.denominator if isinstance(x, Fraction) else x


def indicators_factor(factors, terms):
    """|X'X| on the contrasts over |X'X| on the indicators: one run at each of a category's L levels
    has |X'X| = L^L on the constant and the contrasts, whose X'X is L times the identity, and 1 on the
    constant and the indicators, and changing one coding for the other multiplies every design's
    |X'X| alike. These cases have no products of categories."""
    assert all(len(term) == 1 or all(factors[j] is None for j in term) for term in terms)
    result = 1
    for term in terms:
        if factors[term[0]] is not None:
            result *= factors[term[0]] ** factors[term[0]]
    return result


def gram(rows):
    p = len(rows[0])
    return [[sum(row[i] * row[j] for row in rows) for j in range(p)] for i in range(p)]


def scaled(rows):
    """The rows times their common denominator, as whole numbers, with that denominator."""
    m = lcm(*[x.denominator for row in rows for x in row])
    return [[int(x * m) for x in row] for row in rows], m


def every_design(rows, kept, n):
    """The largest |X'X| over every multiset of n rows, how many reach it and the first."""
    whole, m = scaled(rows + kept)
    p = len(rows[0])
    base = [[sum(row[i] * row[j] for row in whole[len(rows):]) for j in range(p)] for i in range(p)]
    products = [[[row[i] * row[j] for j in range(p)] for i in range(p)] for row in whole[: len(rows)]]
    best, ties, first = -1, 0, None
    for chosen in combinations_with_replacement(range(len(rows)), n):
        total = [row[:] for row in base]
        for index in chosen:
            at = products[index]
            for i in range(p):
                for j in range(p):
                    total[i][j] += at[i][j]
        value = bareiss(total)
        if value > best:
            best, ties, first = value, 1, chosen
        elif value == best:
            ties += 1
    return Fraction(best, m ** (2 * p)), ties, list(first)


def criteria(factors, terms, mixture, block, candidates, kept, chosen):
    exact = [row_of(c, factors, terms, mixture, block, True, False) for c in kept]
    exact += [row_of(candidates[i], factors, terms, mixture, block, False, False) for i in chosen]
    size = determinant(gram(exact)) * indicators_factor(factors, terms)
    rows = [[mpmath_of(x) for x in row_of(c, factors, terms, mixture, block, True, True)] for c in kept]
    rows += [[mpmath_of(x) for x in row_of(candidates[i], factors, terms, mixture, block, False, True)] for i in chosen]
    n, p = len(rows), len(rows[0])
    x = matrix(rows)
    m = x.T * x
    back = inverse(m)
    trace = sum(back[i, i] for i in range(p))

    def variance(row):
        row = matrix(row)
        return (row.T * back * row)[0]

    levers = [variance(row) for row in rows]
    spread = [
        variance([mpmath_of(v) for v in row_of(c, factors, terms, mixture, block, False, True)]) for c in candidates
    ]
    values = eigsy(m, eigvals_only=True)
    determined = mpf(size.numerator) / size.denominator
    points = {tuple(c) for c in kept} | {tuple(candidates[i]) for i in chosen}
    return {
        "runs": n,
        "coefficients": p,
        "determinant": float(determined),
        "dEfficiency": float(determined ** (mpf(1) / p) / n),
        "trace": float(trace),
        "aEfficiency": float(p / (n * trace)),
        "gEfficiency": float(p / (n * max(spread))),
        "prediction": float(sum(spread) / len(spread)),
        "averageLeverage": float(mpf(p) / n),
        "largestLeverage": float(max(levers)),
        "condition": float(max(values) / min(values)),
        "distinct": len(points),
    }


def spread_out(factors, candidates, kept, n, mixture):
    """The distance criterion, in fractions."""

    def distance(a, b):
        total = Fraction(0)
        for levels, x, y in zip(factors, a, b):
            total += (x - y) ** 2 if levels is None else (0 if x == y else 2 * levels)
        return total

    chosen = []
    while len(chosen) < n:
        used = kept + [candidates[i] for i in chosen]
        if used:
            scores = [min(distance(c, u) for u in used) for c in candidates]
        elif mixture:
            scores = [max(c) for c in candidates]
        else:
            scores = [
                sum((x * x if levels is None else Fraction(levels - 1)) for levels, x in zip(factors, c))
                for c in candidates
            ]
        chosen.append(scores.index(max(scores)))
    return sorted(chosen)


def grid(levels):
    return [list(point) for point in product(*levels)]


F = Fraction
TWO, THREE = [F(-1), F(1)], [F(-1), F(0), F(1)]


def linear(k):
    return [[j] for j in range(k)]


def squares(k):
    return [[j, j] for j in range(k)]


def pairs(k):
    return [[i, j] for i in range(k) for j in range(i + 1, k)]


def case(name, factors, terms, candidates, n, kept=(), mixture=False, block=False, search=True, design=None):
    kept = [list(c) for c in kept]
    rows = [row_of(c, factors, terms, mixture, block, False, False) for c in candidates]
    done = [row_of(c, factors, terms, mixture, block, True, False) for c in kept]
    result = {
        "name": name,
        "factors": factors,
        "mixture": mixture,
        "block": block,
        "terms": terms,
        "candidates": [[float(x) for x in c] for c in candidates],
        "kept": [[float(x) for x in c] for c in kept],
        "runs": n,
    }
    if search:
        assert comb(len(candidates) + n - 1, n) <= 60_000, name
        best, ties, design = every_design(rows, done, n)
        best *= indicators_factor(factors, terms)
        result["best"] = float(best)
        result["ties"] = ties
    result["design"] = design
    result["criteria"] = criteria(factors, terms, mixture, block, candidates, kept, design)
    if search:
        assert abs(result["criteria"]["determinant"] - result["best"]) <= 1e-12 * result["best"], name
    distinct = {tuple(c) for c in candidates} - {tuple(c) for c in kept}
    if n <= len(distinct):
        result["spread"] = spread_out(factors, candidates, kept, n, mixture)
    return result


cases = []
line = grid([THREE])
for n in range(3, 9):
    cases.append(case(f"a quadratic in one factor, {n} runs", [None], [[0], [0, 0]], line, n))
for n in range(3, 9):
    cases.append(case(f"two main effects on a square, {n} runs", [None] * 2, linear(2), grid([TWO] * 2), n))
for n in range(4, 9):
    cases.append(case(f"three main effects on a cube, {n} runs", [None] * 3, linear(3), grid([TWO] * 3), n))
for n in range(7, 11):
    cases.append(
        case(f"three factors with their products, {n} runs", [None] * 3, linear(3) + pairs(3), grid([TWO] * 3), n)
    )
square = grid([THREE] * 2)
quadratic = linear(2) + squares(2) + pairs(2)
for n in range(6, 11):
    cases.append(case(f"a quadratic in two factors, {n} runs", [None] * 2, quadratic, square, n))
hexagon = [c for c in square if -1 <= c[0] + c[1] <= 1]
for n in range(6, 11):
    cases.append(case(f"a quadratic with two corners forbidden, {n} runs", [None] * 2, quadratic, hexagon, n))
mixed = [[F(x), F(c)] for x in (-1, 0, 1) for c in range(3)]
for n in range(5, 10):
    cases.append(case(f"a quadratic with three suppliers, {n} runs", [None, 3], [[0], [1], [0, 0]], mixed, n))
for n in range(6, 9):
    cases.append(case(f"a slope for each of three suppliers, {n} runs", [None, 3], [[0], [1]], mixed, n))
lattice = [[F(a, 3), F(b, 3), F(3 - a - b, 3)] for a in range(3, -1, -1) for b in range(3 - a, -1, -1)]
for n in range(6, 9):
    cases.append(
        case(f"a mixture's quadratic model, {n} runs", [None] * 3, linear(3) + pairs(3), lattice, n, mixture=True)
    )
corners = grid([TWO] * 2)
for n in range(2, 6):
    kept = corners + [[F(0), F(0)]] * 2
    cases.append(case(f"{n} runs added to a square with centers", [None] * 2, quadratic, square, n, kept=kept))
    if n > 2:
        cases.append(
            case(f"{n} runs added as a block", [None] * 2, quadratic, square, n, kept=kept, block=True)
        )

# The Learn article's cure window: 61 settings, 5 °C and 2.5 min apart, where the temperature plus
# twice the time runs from 200 to 240. Too many designs to try them all, so its runs are given.
window = [
    [F(t - 180, 20), (F(m, 2) - 20) / 10]
    for t in range(160, 201, 5)
    for m in range(20, 61, 5)
    if 200 <= t + m <= 240
]
assert len(window) == 61


def at(t, m):
    return window.index([F(t - 180, 20), F(m - 20, 10)])


article = [at(*r) for r in [(160, 20)] * 2 + [(160, 30)] * 2 + [(180, 10)] + [(180, 20)] * 2 + [(180, 30), (200, 10), (200, 20)]]
centers = [at(*r) for r in [(160, 20), (160, 30), (180, 10), (180, 30), (200, 10), (200, 20)] + [(180, 20)] * 4]
shrunken = [at(t, m) for t in (170, 180, 190) for m in (15, 20, 25)] + [at(180, 20)]
for name, design in [("D-optimal", article), ("vertices and four centers", centers), ("shrunken grid", shrunken)]:
    cases.append(
        case(f"the cure window, {name}", [None] * 2, quadratic, window, 10, search=False, design=sorted(design))
    )

print(json.dumps({"source": __doc__.split("\n\n")[0].replace("\n", " "), "cases": cases}, indent=1))
