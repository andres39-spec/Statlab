"""
Reference values for the engine's correspondence analysis (P11;
crates/statlab-engine/src/correspondence.rs), into src/analyses/references/correspondence.json:
simple correspondence analysis of a table of counts and multiple correspondence analysis of several
variables' indicator matrix, with the inertias, the masses, coordinates, squared correlations,
contributions and quality of every point, supplementary points among them, and the chi-square test.

    python scripts/references/correspondence.py > src/analyses/references/correspondence.json

The counts, chi-square, the standardized residuals squared, every point's distance from the center
and its share of the inertia are exact fractions; the axes come from mpmath's singular value
decomposition of the standardized residuals at 50 digits (of the whole indicator matrix, a row for
each row of data, for the multiple analysis), where the engine takes the eigenvalues of their cross
products, of the smaller side or of Burt's table. A supplementary point is placed from the other
side's standard coordinates here; the contributions are the squares of the singular vectors.

Published results reproduced: Greenacre's smoking example (Theory and Applications of
Correspondence Analysis, 1984, Table 3.1: 193 staff in five groups by four levels of smoking), with
the inertias 0.074759, 0.010017 and 0.000414 (87.8%, 11.8% and 0.5%) and the standard coordinates
that Nenadic and Greenacre print for it ("Correspondence Analysis in R, with Two- and
Three-dimensional Graphics: The ca Package", Journal of Statistical Software 20(3), 2007), to every
digit printed. Two theorems are held too: with two variables the multiple analysis's inertias are
((1 + s)/2) and ((1 - s)/2), s the simple analysis's singular values, and its total inertia is
J/Q - 1. NumPy's singular values agree within 1e-12.
"""
import json
import os
from fractions import Fraction

os.environ["OPENBLAS_NUM_THREADS"] = "1"

import numpy as np
from mpmath import gammainc, mp, mpf

mp.dps = 50
TIE = mpf(10) ** -9
ZERO = mpf(10) ** -24
NOTHING = Fraction(1, 10**28)
MOST = 100


class Refused(Exception):
    pass


def real(q):
    return mpf(q.numerator) / mpf(q.denominator)


def fraction(v):
    return Fraction(0) if v is None else Fraction(v)


def decompose(s):
    """The singular value decomposition of a matrix of numbers: the values that are not 0, the
    largest first, with their left and right vectors as rows."""
    u, d, v = mp.svd_r(mp.matrix(s))
    k = [i for i in range(len(d)) if d[i] ** 2 > ZERO * d[0] ** 2]
    return [d[i] for i in k], [[u[r, i] for r in range(len(s))] for i in k], [[v[i, c] for c in range(len(s[0]))] for i in k]


def axes_of(values, total, variables):
    out = []
    squares = [d * d for d in values]
    adjusted = [None] * len(values)
    if variables:
        q = mpf(variables)
        adjusted = [(q / (q - 1) * (v - 1 / q)) ** 2 if v > 1 / q and abs(v * q - 1) > TIE else None for v in squares]
        # Greenacre's total: the average inertia off the diagonal of Burt's table.
        whole = q / (q - 1) * (sum(v * v for v in squares) - real(total) / q)
    for i, v in enumerate(squares):
        tied = any(j != i and abs(w - v) <= TIE * squares[0] for j, w in enumerate(squares))
        axis = {"inertia": v, "share": v / real(total), "tied": tied}
        if variables:
            axis["adjusted"] = adjusted[i]
            axis["adjustedShare"] = None if adjusted[i] is None else adjusted[i] / whole
        out.append(axis)
    return out


def point(at, count, mass, distance, vector, values, tied, m, total, share=True):
    """A point from its principal coordinates over the axes: `vector` is its standard ones."""
    known = distance > NOTHING
    principal = [None if tied[k] else vector[k] * values[k] for k in range(m)]
    correlations = [None if c is None or not known else c * c / real(distance) for c in principal]
    out = {
        "at": at, "count": count, "mass": real(mass), "distance": real(distance) if known else mpf(0),
        "coordinates": principal, "standard": [None if tied[k] else vector[k] for k in range(m)], "correlations": correlations,
        "quality": None if None in correlations else sum(correlations),
    }
    if share:
        out["inertia"] = real(mass * distance / total)
        out["contributions"] = [None if tied[k] else real(mass) * vector[k] ** 2 for k in range(m)]
    return out


def simple(spec):
    names, others = spec["rowNames"], spec["columnNames"]
    left_out = blanks = 0
    if spec["counts"] is not None:
        table = [[fraction(v) for v in row] for row in spec["counts"]]
        blanks = sum(v is None for row in spec["counts"] for v in row)
    else:
        table = [[Fraction(0)] * len(others) for _ in names]
        weights = spec["frequencies"] or [1] * len(spec["rowCodes"])
        for i, j, f in zip(spec["rowCodes"], spec["columnCodes"], weights):
            if i is None or j is None or f is None:
                left_out += 1
            else:
                table[i][j] += Fraction(f)
    if any(v < 0 for row in table for v in row) or (spec["frequencies"] and min(f for f in spec["frequencies"] if f is not None) < 0):
        raise Refused("below 0")
    # A category with no count anywhere is not there.
    here = [i for i in range(len(names)) if sum(table[i]) > 0]
    there = [j for j in range(len(others)) if sum(row[j] for row in table) > 0]
    active = [i for i in here if i not in spec["extraRows"]]
    down = [j for j in there if j not in spec["extraColumns"]]
    if len(active) < 2 or len(down) < 2:
        raise Refused("at least two rows and two columns")
    if len(here) > MOST or len(there) > MOST:
        raise Refused("at most 100")
    if any(sum(table[i][j] for j in down) == 0 for i in here) or any(sum(table[i][j] for i in active) == 0 for j in there):
        raise Refused("has no counts")
    counts = [[table[i][j] for j in down] for i in active]
    n = sum(map(sum, counts))
    r = [sum(row) / n for row in counts]
    c = [sum(column) / n for column in zip(*counts)]
    gaps = [[counts[i][j] / n - r[i] * c[j] for j in range(len(c))] for i in range(len(r))]
    parts = [[gaps[i][j] ** 2 / (r[i] * c[j]) for j in range(len(c))] for i in range(len(r))]
    total = sum(map(sum, parts))
    if total <= NOTHING:
        raise Refused("the same profile")
    s = [[real(gaps[i][j]) / mp.sqrt(real(r[i] * c[j])) for j in range(len(c))] for i in range(len(r))]
    values, left, right = decompose(s)
    near = np.linalg.svd(np.array([[float(v) for v in row] for row in s]), compute_uv=False)
    assert np.allclose(near[: len(values)], [float(v) for v in values], rtol=0, atol=1e-12)
    for u, v in zip(left, right):
        flip(u, v)
    axes = axes_of(values, total, None)
    tied = [axis["tied"] for axis in axes]
    m = min(spec["components"], len(values))
    row_standard = [[u[i] / mp.sqrt(real(r[i])) for u in left] for i in range(len(r))]
    column_standard = [[v[j] / mp.sqrt(real(c[j])) for v in right] for j in range(len(c))]
    rows = [point(at, sum(counts[i]), r[i], sum(parts[i]) / r[i], row_standard[i], values, tied, m, total) for i, at in enumerate(active)]
    columns = [point(at, sum(row[j] for row in counts), c[j], sum(row[j] for row in parts) / c[j], column_standard[j], values, tied, m, total)
               for j, at in enumerate(down)]

    def extra(at, line, masses, others):
        """A supplementary point from its profile against the average one."""
        whole = sum(line)
        gap = [v / whole - w for v, w in zip(line, masses)]
        distance = sum(g * g / w for g, w in zip(gap, masses))
        principal = [sum(real(g) * other[k] for g, other in zip(gap, others)) for k in range(len(values))]
        return point(at, whole, whole / n, distance, [p / d for p, d in zip(principal, values)], values, tied, m, total, share=False)

    extra_rows = [extra(i, [table[i][j] for j in down], c, column_standard) for i in here if i in spec["extraRows"]]
    extra_columns = [extra(j, [table[i][j] for i in active], r, row_standard) for j in there if j in spec["extraColumns"]]
    chi = total * n
    df = (len(r) - 1) * (len(c) - 1)
    whole = all(v.denominator == 1 for row in counts for v in row)
    return {
        "n": n, "leftOut": left_out, "blanks": blanks, "chiSquare": real(chi), "df": df,
        "p": gammainc(mpf(df) / 2, real(chi) / 2, regularized=True) if whole else None,
        "inertia": real(total), "axes": axes, "components": m, "rows": rows, "columns": columns, "extraRows": extra_rows,
        "extraColumns": extra_columns, "table": counts,
        "expected": [[real(n * r[i] * c[j]) for j in range(len(c))] for i in range(len(r))],
        "residuals": [[s[i][j] * mp.sqrt(real(n)) for j in range(len(c))] for i in range(len(r))],
    }


def flip(first, second):
    """Both vectors' signs, so that the first of the largest in `first` is above 0."""
    big = max(abs(v) for v in first)
    if next(v for v in first if abs(v) >= big * (1 - TIE)) < 0:
        first[:] = [-v for v in first]
        second[:] = [-v for v in second]


def multiple(spec):
    variables = spec["variables"]
    active = [v for v in variables if not v["extra"]]
    if len(active) < 2:
        raise Refused("at least two variables")
    rows = range(len(variables[0]["codes"]))
    weights = [Fraction(1) if spec["frequencies"] is None else (None if f is None else Fraction(f))
               for f in (spec["frequencies"] or [1] * len(rows))]
    if any(w is not None and w < 0 for w in weights):
        raise Refused("below 0")
    used = [i for i in rows if weights[i] and all(v["codes"][i] is not None for v in active)]
    left_out = sum(weights[i] is None or any(v["codes"][i] is None for v in active) for i in rows)
    n = sum(weights[i] for i in used)
    if not n:
        raise Refused("No row has")
    q = len(active)
    categories = []
    for at, v in enumerate(variables):
        if v["extra"]:
            continue
        seen = sorted({v["codes"][i] for i in used})
        if len(seen) < 2:
            raise Refused("a single category")
        categories += [(at, level) for level in seen]
    if len(categories) > MOST:
        raise Refused("at most 100")
    indicator = [[int(variables[at]["codes"][i] == level) for at, level in categories] for i in used]
    counts = [sum(weights[i] * row[j] for i, row in zip(used, indicator)) for j in range(len(categories))]
    r = [weights[i] / n for i in used]
    c = [count / (n * q) for count in counts]
    total = sum((r[i] * z / q - r[i] * c[j]) ** 2 / (r[i] * c[j]) for i, row in enumerate(indicator) for j, z in enumerate(row))
    assert total == Fraction(len(categories), q) - 1
    s = [[real(r[i] * Fraction(z, q) - r[i] * c[j]) / mp.sqrt(real(r[i] * c[j])) for j, z in enumerate(row)] for i, row in enumerate(indicator)]
    values, left, right = decompose(s if len(s) >= len(s[0]) else s)
    for u, v in zip(left, right):
        flip(v, u)
    axes = axes_of(values, total, q)
    tied = [axis["tied"] for axis in axes]
    m = min(spec["components"], len(values))
    columns = []
    for j, (at, level) in enumerate(categories):
        distance = n / counts[j] - 1
        columns.append({"variable": at, **point(level, counts[j], c[j], distance, [v[j] / mp.sqrt(real(c[j])) for v in right], values, tied, m, total)})
    row_standard = [[u[i] / mp.sqrt(real(r[i])) for u in left] for i in range(len(used))]
    extra_columns = []
    for at, v in enumerate(variables):
        if not v["extra"]:
            continue
        for level in sorted({v["codes"][i] for i in used} - {None}):
            mine = [k for k, i in enumerate(used) if v["codes"][i] == level]
            count = sum(weights[used[k]] for k in mine)
            principal = [sum(real(weights[used[k]] / count) * row_standard[k][axis] for k in mine) for axis in range(len(values))]
            extra_columns.append({"variable": at, **point(level, count, count / n, n / count - 1, [g / d for g, d in zip(principal, values)], values,
                                                          tied, m, total, share=False)})
    return {
        "n": n, "leftOut": left_out, "used": len(used), "inertia": real(total), "axes": axes, "components": m, "columns": columns,
        "extraColumns": extra_columns,
    }


def rounded(value):
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    if isinstance(value, list):
        return [rounded(v) for v in value]
    if isinstance(value, mpf):
        return float(value) + 0.0
    if isinstance(value, Fraction):
        return int(value) if value.denominator == 1 and abs(value) < 2**53 else float(value)
    return value


SMOKING = {
    "rowNames": ["Senior managers", "Junior managers", "Senior employees", "Junior employees", "Secretaries"],
    "columnNames": ["None", "Light", "Medium", "Heavy"],
    "counts": [[4, 2, 3, 2], [4, 3, 7, 4], [25, 10, 12, 4], [18, 24, 33, 13], [10, 6, 7, 2]],
}
HOUSINGS = {
    "rowNames": ["Scratch", "Dent", "Porosity", "Crack", "Burr"],
    "columnNames": ["Cell A", "Cell B", "Cell C", "Cell D"],
    "counts": [[42, 38, 15, 20], [18, 22, 30, 12], [25, 12, 10, 41], [8, 9, 24, 6], [14, 16, 12, 15]],
}


def published(results):
    smoking = results["Greenacre's smoking example"]
    assert smoking["n"] == 193
    for axis, inertia, share in zip(smoking["axes"], [0.074759, 0.010017, 0.000414], [87.8, 11.8, 0.5]):
        assert abs(axis["inertia"] - inertia) <= 5.1e-7 and abs(100 * axis["share"] - share) <= 0.051
    assert abs(smoking["inertia"] - mpf("0.085190")) <= 5.1e-7
    rows = [(0.056995, 0.216559, 0.002673, -0.240539, -1.935708), (0.093264, 0.356921, 0.011881, 0.947105, -2.430958),
            (0.264249, 0.380779, 0.038314, -1.391973, -0.106508), (0.455959, 0.240025, 0.026269, 0.851989, 0.576944),
            (0.129534, 0.216169, 0.006053, -0.735456, 0.788435)]
    columns = [(0.316062, 0.394490, 0.049186, -1.438471, -0.304659), (0.233161, 0.173996, 0.007059, 0.363746, 1.409433),
               (0.321244, 0.198127, 0.012610, 0.718017, 0.073528), (0.129534, 0.355109, 0.016335, 1.074445, -1.975960)]
    # The signs of an axis are free: theirs against ours.
    signs = [1 if smoking["rows"][0]["standard"][k] * rows[0][3 + k] > 0 else -1 for k in range(2)]
    for found, printed in [*zip(smoking["rows"], rows), *zip(smoking["columns"], columns)]:
        mine = [found["mass"], mp.sqrt(found["distance"]), found["mass"] * found["distance"], *(signs[k] * found["standard"][k] for k in range(2))]
        for a, b in zip(mine, printed):
            assert abs(a - b) <= 5.1e-7, (found, printed)
    # The multiple analysis of two variables against the simple one of their table.
    pair, table = results["Two variables, as their table"], results["Rows of data with frequencies"]
    s = sorted((mp.sqrt(axis["inertia"]) for axis in table["axes"]), reverse=True)
    expected = sorted([(1 + v) / 2 for v in s] + [(1 - v) / 2 for v in s] + [mpf(1) / 2], reverse=True)
    assert len(pair["axes"]) == len(expected)
    assert all(abs(a["inertia"] - b) < mpf(10) ** -30 for a, b in zip(pair["axes"], expected))


def codes_of(counts):
    """A table as rows of data with frequencies."""
    cells = [(i, j, v) for i, row in enumerate(counts) for j, v in enumerate(row)]
    return [c[0] for c in cells], [c[1] for c in cells], [c[2] for c in cells]


def main():
    simple_base = {"analysis": "simple", "rowNames": [], "columnNames": [], "counts": None, "rowCodes": None, "columnCodes": None,
                   "frequencies": None, "extraRows": [], "extraColumns": [], "variables": [], "components": 2}
    rows, columns, frequencies = codes_of(SMOKING["counts"])
    typed = {**simple_base, **SMOKING}
    data = {**typed, "counts": None, "rowCodes": rows, "columnCodes": columns, "frequencies": frequencies}
    # Twenty-six rows one by one, some with a value missing, and a category seen only with one.
    many = {**simple_base, "rowNames": ["a", "b", "c", "lost"], "columnNames": ["x", "y", "z"],
            "rowCodes": [0, 0, 1, 2, 2, 1, 0, 1, 2, 2, 0, None, 3, 1, 1, 0, 2, 2, 0, 1, 1, 2, 0, 0, 1, 2],
            "columnCodes": [0, 1, 1, 2, 2, 1, 0, 0, 2, 0, 0, 1, None, 1, 2, 0, 2, 1, 2, 1, 1, 2, 0, 0, 1, 2]}
    extended = {
        **typed, "rowNames": SMOKING["rowNames"] + ["All staff elsewhere"], "columnNames": SMOKING["columnNames"] + ["Men", "Women"],
        "counts": [row + extra for row, extra in zip(SMOKING["counts"], [[8, 3], [11, 7], [21, 30], [31, 57], [2, 23]])] + [[40, 30, 20, 10, 55, 45]],
        "extraRows": [5], "extraColumns": [4, 5],
    }
    survey = [
        [0, 0, 1, 2, 2, 1, 0, 1, 2, 2, 0, 0, 1, 1, 1, 0, 2, 2, 0, 1, 1, 2, 0, 0, 1, 2, 2, 1, 0, 0],
        [0, 1, 1, 1, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0, 1],
        [2, 2, 1, 0, 0, 1, 3, 1, 0, 0, 2, 2, 3, 1, 1, 2, 0, 0, 2, 1, 1, 0, 3, 2, 1, 0, 3, 1, 2, 3],
        [0, 0, 1, 1, 1, 1, 0, 2, 1, 1, 0, 2, 2, 1, 2, 0, 1, 1, 0, 2, 1, 1, 0, 0, 2, 1, 1, 2, 0, 0],
    ]
    words = [("Roast", ["light", "medium", "dark"]), ("Milk", ["no", "yes"]), ("When", ["morning", "noon", "afternoon", "night"]),
             ("Place", ["home", "work", "café"])]
    questions = [{"name": name, "levels": levels, "codes": codes, "extra": False} for (name, levels), codes in zip(words, survey)]
    region = {"name": "Region", "levels": ["north", "south"], "codes": [i * 7 % 5 % 2 if i % 9 != 4 else None for i in range(30)], "extra": True}
    holed = [{**v, "codes": [None if (i + 3 * k) % 13 == 5 else code for i, code in enumerate(v["codes"])]} for k, v in enumerate(questions)]
    mca = {**simple_base, "analysis": "multiple"}
    pair = [{"name": "Group", "levels": SMOKING["rowNames"], "codes": rows, "extra": False},
            {"name": "Smoking", "levels": SMOKING["columnNames"], "codes": columns, "extra": False}]
    ring = {**simple_base, "rowNames": ["r1", "r2", "r3"], "columnNames": ["c1", "c2", "c3"]}
    small = {**simple_base, "rowNames": ["Pass", "Fail"], "columnNames": ["Supplier A", "Supplier B"], "counts": [[40, 25], [10, 25]]}
    scaled = lambda size: {**typed, "counts": [[v * size for v in row] for row in SMOKING["counts"]]}
    cases = [
        ("Greenacre's smoking example", typed),
        ("Every axis of the smoking example", {**typed, "components": 9}),
        ("Supplementary rows and columns", {**extended, "components": 3}),
        ("Rows of data with frequencies", data),
        ("Rows of data one by one", many),
        ("The Learn article: defects by casting cell", {**simple_base, **HOUSINGS, "components": 3}),
        ("Two columns only", {**typed, "columnNames": ["None", "Some"], "counts": [[row[0], sum(row[1:])] for row in SMOKING["counts"]]}),
        ("Two by two", small),
        ("More columns than rows", {**simple_base, "rowNames": ["i", "ii", "iii"], "columnNames": [f"k{j}" for j in range(12)],
                                    "counts": [[(3 * i + 5) * (j + 2) % 11 + (7 if j % 3 == i else 1) for j in range(12)] for i in range(3)]}),
        ("Cells with no count, a row with none and blanks", {**ring, "rowNames": ["r1", "r2", "empty", "r3"],
                                                             "counts": [[12, 0, 3], [None, 9, 4], [0, None, 0], [5, 6, 0]]}),
        ("Weights that are not whole", {**ring, "counts": [[1.5, 0.25, 3.1], [2.2, 4.75, 0.6], [0.3, 2.9, 5.5]]}),
        ("Counts near 1e14", {**ring, "counts": [[10**14 + 7, 10**14 - 3, 10**14 + 1], [10**14 - 9, 10**14 + 5, 10**14 + 2], [10**14, 10**14 + 4, 10**14 - 6]]}),
        ("Weights near 1e150", scaled(1e150)),
        ("Weights near 1e-150", scaled(1e-150)),
        ("Two axes with the same inertia", {**ring, "counts": [[20, 5, 5], [5, 20, 5], [5, 5, 20]]}),
        ("A row like the average", {**ring, "counts": [[10, 20, 30], [15, 20, 25], [5, 20, 35]]}),
        ("Four questions", {**mca, "variables": questions}),
        ("Four questions, five axes and a region besides", {**mca, "variables": [*questions[:2], region, *questions[2:]], "components": 5}),
        ("Answers with some missing", {**mca, "variables": holed + [region]}),
        ("Two variables, as their table", {**mca, "variables": pair, "frequencies": frequencies, "components": 3}),
        ("Two yes or no questions", {**mca, "variables": [{"name": "A", "levels": ["no", "yes"], "codes": [0, 0, 1, 1, 0, 1, 1, 0], "extra": False},
                                                         {"name": "B", "levels": ["no", "yes"], "codes": [0, 1, 1, 1, 0, 1, 0, 0], "extra": False}]}),
    ]
    out, results = [], {}
    for name, spec in cases:
        result = simple(spec) if spec["analysis"] == "simple" else multiple(spec)
        results[name] = result
        out.append({"name": name, "input": spec, "output": rounded(result)})
    published(results)
    alone = {**questions[0], "codes": [1] * 30}
    refusals = [
        ("One row", {**small, "rowNames": ["Pass"], "counts": [[40, 25]]}, "at least two rows and two columns"),
        ("One row left once the other is supplementary", {**small, "extraRows": [1]}, "at least two rows and two columns"),
        ("A count below 0", {**small, "counts": [[40, 25], [-1, 25]]}, "below 0"),
        ("A row with counts in a supplementary column only", {**ring, "counts": [[4, 5, 1], [2, 7, 3], [0, 0, 6]], "extraColumns": [2]}, "has no counts"),
        ("Every row alike", {**ring, "counts": [[1, 2, 3], [2, 4, 6], [5, 10, 15]]}, "the same profile"),
        ("One question", {**mca, "variables": [questions[0], region]}, "at least two variables"),
        ("A question with one answer", {**mca, "variables": [alone, *questions[1:]]}, "a single category"),
        ("No complete row", {**mca, "variables": [{**questions[0], "codes": [0] + [None] * 29}, {**questions[1], "codes": [None] + [1] * 29}]}, "No row has"),
    ]
    for name, spec, why in refusals:
        try:
            simple(spec) if spec["analysis"] == "simple" else multiple(spec)
        except Refused as refusal:
            assert str(refusal) == why, (name, str(refusal), why)
        else:
            raise AssertionError(name)
        out.append({"name": name, "input": spec, "refused": why})
    print(json.dumps({"source": "scripts/references/correspondence.py", "cases": out}, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
