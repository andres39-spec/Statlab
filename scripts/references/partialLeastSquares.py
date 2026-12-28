"""Reference values for partial least squares (Stat › Regression › Partial least squares).

    python3 scripts/references/partialLeastSquares.py > src/analyses/references/partial-least-squares.json

The engine works NIPALS's model out on the cross-products in double-double, each part of the
cross-validation from the whole's less its rows'. Here it is worked out another way, with mpmath at
120 digits on the values as they are written, every part of the cross-validation from its own rows:

- One response: the coefficients with m components are the least squares of y on X over the Krylov
  subspace spanned by s, Rs, …, Rᵐ⁻¹s (s = Xᵀy, R = XᵀX of the standardized columns), as Helland
  showed (Scandinavian Journal of Statistics 17, 1990), solved from its normal equations; the
  weights are that basis made orthonormal, the scores XW made orthogonal.
- Several responses: each weight vector the first left singular vector of XₐᵀY, by the eigenvectors
  of YᵀXₐXₐᵀY, with Xₐ what the earlier scores leave of the rows themselves, and the coefficients
  the least squares of Y on the scores carried back to the predictors.

Checks on the way: Abdi's wines (H. Abdi, "Partial least squares (PLS) regression", in Encyclopedia
of Social Sciences Research Methods, Sage, 2003), whose coefficients with three latent vectors and
variances explained come out to every digit printed (his table for two takes the pseudoinverse of the
loadings in place of W(PᵀW)⁻¹, which comes out too); and with as many components as predictors, NumPy's
least squares.
"""

import json
import random

import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 120
NOTHING_SHARED = mp.mpf("1e-12")
# A sum of squares at most this share of the total, (8ε)², is 0, and so is a residual at most 10⁻²⁰
# of the response's standard deviation: what is left of them is the arithmetic's own rounding.
ROUNDING = (8 * mp.mpf(2) ** -52) ** 2


def settled(left, total):
    return left if left > ROUNDING * total else mp.mpf(0)


def m(value):
    """A value as it is written, exactly."""
    return mp.mpf(repr(float(value)))


def dot(a, b):
    return mp.fsum(x * y for x, y in zip(a, b))


def standardize(columns):
    """Each column's mean, standard deviation (0 for one with a single value) and standardized values."""
    out = []
    for column in columns:
        n = len(column)
        mean = mp.fsum(column) / n
        sd = mp.mpf(0) if all(v == column[0] for v in column) else mp.sqrt(mp.fsum((v - mean) ** 2 for v in column) / (n - 1))
        out.append((mean, sd, [(v - mean) / sd if sd else mp.mpf(0) for v in column]))
    return out


def from_weights(X, Y, weights, slopes):
    """The scores, loadings and coefficients the weights give."""
    n = len(X[0])
    scores, P, Q = [], [], []
    for w in weights:
        t = [mp.fsum(w[j] * X[j][i] for j in range(len(X))) for i in range(n)]
        for before in scores:
            along = dot(t, before) / dot(before, before)
            t = [a - along * b for a, b in zip(t, before)]
        scores.append(t)
        P.append([dot(column, t) / dot(t, t) for column in X])
        Q.append([dot(column, t) / dot(t, t) for column in Y])
    return {"w": weights, "t": scores, "p": P, "q": Q, "b": slopes}


def one_response(X, y, most):
    """By Krylov subspaces: b[a][0] the standardized coefficients with a + 1 components."""
    n, p = len(y), len(X)
    R = [[dot(X[i], X[j]) / (n - 1) for j in range(p)] for i in range(p)]
    s = [dot(column, y) / (n - 1) for column in X]
    powers, slopes, weights = [s], [], []
    b = [mp.mpf(0)] * p
    while len(slopes) < most:
        left = [s[i] - dot(R[i], b) for i in range(p)]
        if mp.sqrt(dot(left, left)) <= NOTHING_SHARED:
            break
        if slopes:
            powers.append([dot(row, powers[-1]) for row in R])
        # The normal equations over the subspace.
        images = [[dot(row, v) for row in R] for v in powers]
        k = len(powers)
        unit = [mp.sqrt(dot(v, v)) for v in powers]
        A = mp.matrix(k, k)
        for i in range(k):
            for j in range(k):
                A[i, j] = dot(powers[i], images[j]) / unit[i] / unit[j]
        c = mp.lu_solve(A, mp.matrix([dot(v, s) / u for v, u in zip(powers, unit)]))
        b = [mp.fsum(c[a] / unit[a] * powers[a][j] for a in range(k)) for j in range(p)]
        slopes.append([b])
        w = powers[-1]
        for _ in range(2):
            for before in weights:
                along = dot(w, before)
                w = [a - along * v for a, v in zip(w, before)]
            size = mp.sqrt(dot(w, w))
            w = [a / size for a in w]
        weights.append(w)
    # The sign that gives the response a positive loading.
    out = from_weights(X, [y], weights, slopes)
    turned = [w if q[0] > 0 else [-v for v in w] for w, q in zip(weights, out["q"])]
    return from_weights(X, [y], turned, slopes)


def several_responses(X, Y, most):
    """By deflating the rows themselves: b[a][k] response k's standardized coefficients."""
    n, p, r = len(X[0]), len(X), len(Y)
    left = [list(column) for column in X]
    weights, scores, slopes, rotated, loadings = [], [], [], [], []
    b = [[mp.mpf(0)] * p for _ in range(r)]
    while len(weights) < most:
        # What the responses' fits leave shares with what the scores leave as Y itself does.
        shared = [[dot(column, y) / (n - 1) for column in left] for y in Y]
        inner = mp.matrix(r, r)
        for i in range(r):
            for j in range(r):
                inner[i, j] = dot(shared[i], shared[j])
        values, vectors = mp.eigsy(inner)
        direction = [vectors[k, r - 1] for k in range(r)]
        w = [mp.fsum(shared[k][j] * direction[k] for k in range(r)) for j in range(p)]
        size = mp.sqrt(dot(w, w))
        if size <= NOTHING_SHARED:
            break
        w = [v / size for v in w]
        t = [mp.fsum(w[j] * left[j][i] for j in range(p)) for i in range(n)]
        tt = dot(t, t)
        q = [dot(y, t) / tt for y in Y]
        big = max(abs(v) for v in q)
        if next(v for v in q if abs(v) >= big * (1 - mp.mpf("1e-9"))) < 0:
            w, t, q = [-v for v in w], [-v for v in t], [-v for v in q]
        load = [dot(column, t) / tt for column in left]
        left = [[v - s * a for v, s in zip(column, t)] for column, a in zip(left, load)]
        # t = X·(this combination of the predictors themselves).
        own = list(w)
        for before, p_before in zip(rotated, loadings):
            along = dot(w, p_before)
            own = [a - along * v for a, v in zip(own, before)]
        rotated.append(own)
        loadings.append(load)
        weights.append(w)
        scores.append(t)
        b = [[v + q[k] * a for v, a in zip(b[k], own)] for k in range(r)]
        slopes.append(b)
    return from_weights(X, Y, weights, slopes)


def pls(X, Y, most):
    return one_response(X, Y[0], most) if len(Y) == 1 else several_responses(X, Y, most)


def t_quantile(p, nu):
    def below(t):
        return 1 - mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2 - p

    return mp.findroot(below, float(stats.t.ppf(float(p), nu)))


def work(case):
    y = [[m(v) for v in column] for column in case["y"]]
    n, r = len(y[0]), len(y)
    columns, terms = [], []
    for place, column in enumerate(case.get("continuous", [])):
        columns.append([m(v) for v in column])
        terms.append((place, None))
    for place, own in enumerate(case.get("categorical", [])):
        for level in range(1, len(own["levels"])):
            columns.append([mp.mpf(int(code == level)) for code in own["codes"]])
            terms.append((len(case.get("continuous", [])) + place, level))
    varies = [any(v != column[0] for v in column) for column in columns]
    used = [j for j, own in enumerate(varies) if own]
    x = [columns[j] for j in used]
    p = len(x)
    validation = case["validation"]
    most = min(case.get("components") or 10, p, n - 2)

    of_x, of_y = standardize(x), standardize(y)
    X, Y = [own[2] for own in of_x], [own[2] for own in of_y]
    model = pls(X, Y, most)
    tried = len(model["w"])
    total = [mp.fsum((v - own[0]) ** 2 for v in column) for column, own in zip(y, of_y)]
    fits = [
        [[of_y[k][0] + of_y[k][1] * mp.fsum(b * X[j][i] for j, b in enumerate(model["b"][a][k])) for i in range(n)] for k in range(r)]
        for a in range(tried)
    ]
    errors = [[settled(mp.fsum((v - f) ** 2 for v, f in zip(y[k], fits[a][k])), total[k]) for k in range(r)] for a in range(tried)]

    kind = validation["kind"]
    parts = None
    if kind == "one":
        parts = [[i] for i in range(n)]
    elif kind == "runs":
        parts = [list(range(i, min(i + validation["size"], n))) for i in range(0, n, validation["size"])]
    elif kind == "groups":
        parts = [[i for i in range(n) if validation["codes"][i] == code] for code in sorted(set(validation["codes"]))]
    validated = None
    if parts:
        validated = [[[None] * n for _ in range(r)] for _ in range(tried)]
        for part in parts:
            rest = [i for i in range(n) if i not in part]
            rest_x = standardize([[column[i] for i in rest] for column in x])
            rest_y = standardize([[column[i] for i in rest] for column in y])
            own = pls([c[2] for c in rest_x], [c[2] for c in rest_y], tried)
            for i in part:
                z = [(column[i] - c[0]) / c[1] if c[1] else mp.mpf(0) for column, c in zip(x, rest_x)]
                for a in range(tried):
                    for k in range(r):
                        slopes = own["b"][min(a, len(own["b"]) - 1)][k] if own["b"] else [mp.mpf(0)] * p
                        validated[a][k][i] = rest_y[k][0] + rest_y[k][1] * dot(z, slopes)
    sizes, held = [], mp.mpf(0)
    for a in range(tried):
        t = model["t"][a]
        held += dot(t, t) / (n - 1) * dot(model["p"][a], model["p"][a])
        press = None if not validated else [settled(mp.fsum((v - f) ** 2 for v, f in zip(y[k], validated[a][k])), total[k]) for k in range(r)]
        predicted = None if not press else [1 - press[k] / total[k] for k in range(r)]
        sizes.append(
            {
                "components": a + 1,
                "xVariance": held / p,
                "ssError": errors[a],
                "rSquared": [1 - errors[a][k] / total[k] for k in range(r)],
                "press": press,
                "rSquaredPred": predicted,
                "average": None if not predicted else mp.fsum(predicted) / r,
            }
        )
    chosen, close = tried, None
    if parts:
        best = max(size["average"] for size in sizes)
        chosen = next(size["components"] for size in sizes if size["average"] >= best - NOTHING_SHARED)
        close = next(size["components"] for size in sizes if size["average"] >= best - mp.mpf("0.01"))

    a = chosen - 1
    df = n - chosen - 1
    T = model["t"][:chosen]
    leverage = [mp.mpf(1) / n + mp.fsum(t[i] ** 2 / dot(t, t) for t in T) for i in range(n)]
    explained = [dot(t, t) / (n - 1) * dot(q, q) for t, q in zip(T, model["q"])]
    importance = [mp.sqrt(p * mp.fsum(e * w[j] ** 2 for e, w in zip(explained, model["w"])) / mp.fsum(explained)) for j in range(p)]

    def everywhere(own):
        out = [mp.mpf(0)] * len(terms)
        for j, v in zip(used, own):
            out[j] = v
        return out

    responses, slopes = [], []
    for k in range(r):
        standardized = model["b"][a][k]
        raw = [b * of_y[k][1] / own[1] for b, own in zip(standardized, of_x)]
        slopes.append(raw)
        exact = errors[a][k] == 0
        s = mp.sqrt(errors[a][k] / df)
        f = None if exact else (total[k] - errors[a][k]) / chosen / (errors[a][k] / df)
        residuals = [v - fit for v, fit in zip(y[k], fits[a][k])]
        residuals = [mp.mpf(0) if exact or abs(e) <= mp.mpf("1e-20") * of_y[k][1] else e for e in residuals]
        responses.append(
            {
                "mean": of_y[k][0],
                "sd": of_y[k][1],
                "constant": of_y[k][0] - mp.fsum(b * own[0] for b, own in zip(raw, of_x)),
                "coefficients": everywhere(raw),
                "standardized": everywhere(standardized),
                "ssRegression": total[k] - errors[a][k],
                "ssError": errors[a][k],
                "ssTotal": total[k],
                "dfError": df,
                "s": s,
                "f": f,
                "p": None if exact else mp.betainc(mp.mpf(df) / 2, mp.mpf(chosen) / 2, 0, df / (df + chosen * f), regularized=True),
                "rSquared": sizes[a]["rSquared"][k],
                "rSquaredPred": sizes[a]["rSquaredPred"][k] if parts else None,
                "predictionError": mp.sqrt(sizes[a]["press"][k] / n) if parts else None,
                "fits": [v - e for v, e in zip(y[k], residuals)],
                "residuals": residuals,
                "standardizedResiduals": [
                    None if exact or 1 - h <= mp.mpf("1e-12") else e / (s * mp.sqrt(1 - h)) for e, h in zip(residuals, leverage)
                ],
                "validated": validated[a][k] if parts else None,
            }
        )
    predictions = []
    new = case.get("predict")
    if new:
        t = t_quantile((1 + m(case["confidence"])) / 2, df)
        for i, row in enumerate(new["rows"]):
            own = [m(column[i]) for column in new.get("continuous", [])]
            for place, codes in enumerate(new.get("categorical", [])):
                own += [mp.mpf(int(codes[i] == level)) for level in range(1, len(case["categorical"][place]["levels"]))]
            z = [(own[j] - c[0]) / c[1] for j, c in zip(used, of_x)]
            # Its scores: the least squares of the scores on the predictors, applied to it.
            score = []
            for w, load in zip(model["w"], model["p"]):
                if len(score) == chosen:
                    break
                value = dot(w, z)
                # What the earlier components explain of the new row, taken off.
                value -= mp.fsum(v * dot(w, before) for v, before in zip(score, model["p"]))
                score.append(value)
            h = mp.mpf(1) / n + mp.fsum(v**2 / dot(u, u) for v, u in zip(score, T))
            out = []
            for k in range(r):
                s = responses[k]["s"]
                fit = of_y[k][0] + of_y[k][1] * dot(z, model["b"][a][k])
                out.append(
                    {
                        "fit": fit,
                        "se": s * mp.sqrt(h),
                        "lower": fit - t * s * mp.sqrt(h),
                        "upper": fit + t * s * mp.sqrt(h),
                        "piLower": fit - t * s * mp.sqrt(1 + h),
                        "piUpper": fit + t * s * mp.sqrt(1 + h),
                    }
                )
            predictions.append({"row": row, "beyond": bool(h > max(leverage) * (1 + mp.mpf("1e-9"))), "responses": out})
    return {
        "n": n,
        "terms": [{"predictor": a, "level": b, "varies": bool(v)} for (a, b), v in zip(terms, varies)],
        "chosen": chosen,
        "close": close,
        "parts": len(parts) if parts else None,
        "sizes": sizes,
        "responses": responses,
        "weights": [everywhere(w) for w in model["w"][:chosen]],
        "loadings": [everywhere(v) for v in model["p"][:chosen]],
        "scores": T,
        "responseLoadings": model["q"][:chosen],
        "importance": everywhere(importance),
        "leverage": leverage,
        "predictions": predictions,
    }


# ---- The data ----------------------------------------------------------------------------------

# Abdi's five wines: price, sugar, alcohol and acidity; how much they are liked, and how well they go
# with meat and with dessert.
WINES = {
    "y": [[14, 10, 8, 2, 6], [7, 7, 5, 4, 2], [8, 6, 5, 7, 4]],
    "continuous": [[7, 4, 10, 16, 13], [7, 3, 5, 7, 3], [13, 14, 12, 11, 10], [7, 7, 5, 3, 3]],
}

# The Learn article's batches: four barrel zones and the die (°C), screw speed (rpm), motor current
# (A), melt pressure (MPa) and melt flow index (g/10 min).
BATCHES = [
    [194.0, 203.1, 215.0, 218.8, 221.6, 81, 47.4, 16.0, 10.67],
    [194.0, 204.1, 215.0, 218.4, 224.6, 83, 45.0, 15.6, 10.56],
    [193.3, 205.4, 215.6, 219.3, 222.2, 67, 38.5, 13.5, 11.84],
    [197.5, 208.3, 218.2, 223.3, 227.0, 80, 45.5, 14.9, 11.41],
    [190.7, 202.2, 212.2, 215.9, 220.1, 78, 44.7, 15.5, 9.66],
    [200.8, 211.2, 221.4, 226.3, 230.8, 84, 46.5, 15.7, 12.49],
    [185.4, 196.3, 207.0, 211.8, 214.2, 71, 41.4, 14.5, 9.67],
    [191.6, 201.1, 211.6, 215.3, 220.6, 72, 41.7, 14.8, 10.15],
    [197.4, 209.1, 218.8, 223.6, 226.1, 67, 38.9, 13.9, 13.04],
    [193.2, 202.5, 213.7, 217.4, 221.0, 68, 38.4, 13.7, 11.4],
    [197.4, 208.3, 218.7, 221.9, 225.4, 83, 46.3, 15.8, 11.13],
    [197.4, 207.6, 218.1, 222.0, 224.9, 70, 40.5, 14.2, 12.23],
    [197.3, 207.7, 218.1, 221.8, 225.6, 82, 44.7, 15.5, 11.81],
    [194.5, 204.9, 215.7, 219.2, 223.8, 77, 44.8, 15.2, 11.22],
    [194.1, 203.6, 214.3, 218.1, 221.8, 82, 47.2, 15.7, 10.75],
    [204.1, 214.5, 224.7, 228.5, 231.9, 71, 39.3, 14.0, 13.97],
    [194.1, 203.3, 214.9, 218.9, 222.1, 81, 47.1, 15.9, 10.3],
    [192.9, 203.4, 214.1, 218.8, 222.0, 82, 48.5, 15.9, 10.07],
    [190.1, 200.2, 211.0, 215.1, 218.9, 75, 44.8, 15.1, 10.01],
    [196.2, 206.2, 216.5, 220.5, 225.2, 68, 39.7, 13.9, 12.28],
]
FLOW = {"y": [[row[8] for row in BATCHES]], "continuous": [[row[j] for row in BATCHES] for j in range(8)]}


def spectra(seed, n, p, responses=1, noise=0.002, digits=4):
    """Absorbances at p wavelengths of three overlapping bands, and what they come from."""
    draw = random.Random(seed)
    amounts = [[draw.uniform(0.2, 1.0) for _ in range(3)] for _ in range(n)]
    bands = [(0.25, 0.12), (0.45, 0.15), (0.75, 0.2)]
    shape = [[mp.e ** (-(((j / (p - 1) - at) / width) ** 2)) for at, width in bands] for j in range(p)]
    x = [[round(float(sum(a * s for a, s in zip(own, shape[j]))) + draw.gauss(0, noise), digits) for own in amounts] for j in range(p)]
    mixes = [(3, 1, 0.2), (0.5, -2, 1), (1, 1, 1)]
    y = [[round(10 + sum(a * b for a, b in zip(own, mixes[k])) + draw.gauss(0, 0.05), 3) for own in amounts] for k in range(responses)]
    return {"y": y, "continuous": x}


def scaled(columns, factor):
    return [[float(f"{v * factor:.15g}") for v in column] for column in columns]


def cases():
    yield {"name": "Abdi's wines", **WINES, "components": 3, "validation": {"kind": "none"}}
    yield {"name": "Abdi's wines, two components", **WINES, "components": 2, "validation": {"kind": "none"}}
    yield {"name": "Abdi's wines, each left out", **WINES, "validation": {"kind": "one"}}
    yield {
        "name": "The Learn article's batches",
        **FLOW,
        "components": 6,
        "validation": {"kind": "one"},
        "predict": {
            "continuous": [[196.0, 210.0], [206.0, 221.0], [216.5, 231.0], [220.5, 235.5], [224.5, 239.0], [75, 70], [43.0, 38.0], [15.0, 13.0]],
            "rows": [21, 22],
        },
    }
    yield {"name": "The batches with every component", **FLOW, "validation": {"kind": "none"}}
    yield {"name": "The batches in runs of 4", **FLOW, "validation": {"kind": "runs", "size": 4}, "confidence": 0.9}
    yield {"name": "More wavelengths than rows", **spectra(1, 14, 24), "validation": {"kind": "one"}}
    yield {"name": "Two responses", **spectra(2, 20, 12, 2), "validation": {"kind": "one"}, "confidence": 0.99}
    three = spectra(3, 18, 8, 3)
    three["predict"] = {"continuous": [[0.7]] * 8, "rows": [40]}
    yield {"name": "Three responses in groups", **three, "validation": {"kind": "groups", "codes": [i % 5 for i in range(18)]}}

    draw = random.Random(4)
    machines = ["A", "B", "C"]
    codes = [0] * 6 + [1] * 6 + [2] * 5
    speed = [round(draw.uniform(10, 40), 1) for _ in codes]
    heat = [round(200 + 0.8 * v + draw.gauss(0, 1), 1) for v in speed]
    wear = [round(5 + 0.1 * v + 0.05 * (h - 200) + [0, 1.5, -1][c] + draw.gauss(0, 0.3), 2) for v, h, c in zip(speed, heat, codes)]
    lots = {"y": [wear], "continuous": [speed, heat, [7.5] * 17], "categorical": [{"levels": machines, "codes": codes}]}
    yield {
        "name": "Machines, and a predictor with one value",
        **lots,
        "validation": {"kind": "one"},
        "predict": {"continuous": [[20, 25], [216, 220], [7.5, 7.5]], "categorical": [[1, 2]], "rows": [18, 19]},
    }
    # Each machine left out in turn: the rest have no such level.
    yield {"name": "Each machine left out", **lots, "validation": {"kind": "groups", "codes": codes}}
    one = {"y": [[4.1, 5.0, 6.2, 6.9, 8.1, 9.3]], "continuous": [[1, 2, 3, 4, 5, 6]], "categorical": [{"levels": ["no", "yes"], "codes": [0, 0, 1, 0, 0, 0]}]}
    yield {"name": "A level one row has", **one, "validation": {"kind": "one"}}

    a = [round(draw.uniform(1, 9), 2) for _ in range(12)]
    b = [round(draw.uniform(1, 9), 2) for _ in range(12)]
    c = [round(v + draw.gauss(0, 0.5), 2) for v in a]
    exact = [round(3 + 2 * v - w, 2) for v, w in zip(a, b)]
    yield {"name": "A response the predictors give exactly", "y": [exact], "continuous": [a, b], "validation": {"kind": "none"}}
    noisy = [round(v + draw.gauss(0, 0.4), 2) for v in exact]
    yield {"name": "One predictor", "y": [noisy], "continuous": [a], "validation": {"kind": "one"}}
    yield {"name": "Three rows", "y": [[1.0, 2.5, 3.1]], "continuous": [[1, 2, 3], [2, 1, 4]], "validation": {"kind": "none"}}
    yield {
        "name": "A billion off",
        "y": [[float(f"{1e9 + v / 1000:.5f}") for v in noisy]],
        "continuous": [[float(f"{1e9 + v / 1000:.5f}") for v in own] for own in (a, b, c)],
        "validation": {"kind": "one"},
        "predict": {"continuous": [[1e9 + 0.005]] * 3, "rows": [13]},
    }
    yield {"name": "Near 1e140 and 1e-140", "y": scaled([noisy], 1e140), "continuous": scaled([a, b, c], 1e-140), "validation": {"kind": "one"}}
    # Predictors that repeat each other but for their last digits.
    near = [round(v + draw.gauss(0, 1e-6), 8) for v in a]
    yield {"name": "Predictors a millionth apart", "y": [noisy], "continuous": [a, near, b], "validation": {"kind": "one"}}
    # A spread that lies in one row.
    far = [1e7 if i == 5 else round(v / 10, 2) for i, v in enumerate(b)]
    yield {"name": "A spread that one row makes", "y": [noisy], "continuous": [a, far], "validation": {"kind": "one"}}


def number(value):
    if isinstance(value, dict):
        return {key: number(own) for key, own in value.items()}
    if isinstance(value, (list, tuple)):
        return [number(own) for own in value]
    if value is None or isinstance(value, (bool, int, str)):
        return value
    return float(value)


def check(case, result):
    """What Abdi prints, and NumPy's least squares."""
    if case["name"] == "Abdi's wines":
        printed = [[-1.0607, 0.3354, -1.4142, 1.2298], [-0.0745, 0.2593, 0.7454, 0.1650], [0.1250, 0.7510, 0.5000, 0.1186]]
        for own, wanted in zip(result["responses"], printed):
            for found, value in zip(own["standardized"], wanted):
                assert round(float(found), 4) == value, (found, value)
        # The variance each latent vector explains, in percent: of the predictors, and of the responses.
        for key, wanted in ("x", [70, 28, 2]), ("y", [63, 22, 10]):
            up = [size["xVariance"] if key == "x" else mp.fsum(size["rSquared"]) / 3 for size in result["sizes"]]
            assert [round(100 * float(a - b)) for a, b in zip(up, [0, *up])] == wanted, up
    if case["name"] == "Abdi's wines, two components":
        # His own coefficients with two: the pseudoinverse of Pᵀ times Qᵀ.
        P = np.array([[float(v) for v in own] for own in result["loadings"]]).T
        Q = np.array([[float(v) for v in own] for own in result["responseLoadings"]]).T
        his = P @ np.linalg.inv(P.T @ P) @ Q.T
        printed = [[-0.2662, -0.2498, 0.0121], [0.0616, 0.3197, 0.7900], [0.2969, 0.3679, 0.2568], [0.3011, 0.3699, 0.2506]]
        assert np.array_equal(np.round(his, 4), printed), his
    if case["name"] == "The batches with every component":
        A = np.column_stack([np.ones(20), *case["continuous"]])
        b = np.linalg.lstsq(A - np.r_[0, A[:, 1:].mean(axis=0)], np.array(case["y"][0]), rcond=None)[0]
        own = np.array([float(v) for v in result["responses"][0]["coefficients"]])
        assert np.allclose(own, b[1:], rtol=1e-9), (own, b)


def main():
    out = []
    for case in cases():
        case.setdefault("confidence", 0.95)
        result = work(case)
        check(case, result)
        name = case.pop("name")
        out.append({"name": name, "input": case, "output": number(result)})
    print(json.dumps({"cases": out}, ensure_ascii=False, separators=(",", ":")))


if __name__ == "__main__":
    main()
