"""
Reference values for the engine's factor analysis (P11; crates/statlab-engine/src/factor_analysis.rs),
into src/analyses/references/factor-analysis.json: loadings by principal components and maximum
likelihood, orthogonal rotations, communalities, score coefficients and scores, and Bartlett's test
of fit.

    python scripts/references/factorAnalysis.py > src/analyses/references/factor-analysis.json

Everything is worked out by mpmath at 40 digits, by ways of its own:
- The matrix from exact fractions of the values; its eigenvalues by mpmath's eigsy.
- Maximum likelihood: SciPy's L-BFGS-B minimizes ln|Σ| + tr(Σ⁻¹R) − ln|R| − p over the loadings and
  the specific variances together, each at least 0, from 15 random starts, where the engine
  minimizes over the specific variances alone. The best is finished at 40 digits by Newton's method
  on Lawley's equations ψ = diag(R − ΛΛ'), and the variables whose specific variance ends at 0 (a
  Heywood case) are taken out by regression, with the derivative of F there checked not to be below 0.
- Rotation: Jennrich's (2001) gradient projection from up to 15 starts, where the engine turns
  pairs of columns, finished at 40 digits by Newton's method on the condition that B'·dQ/dB be
  symmetric.
- Statsmodels' Factor gives the same uniquenesses and communalities, a check.

Published results reproduced: Johnson and Wichern, Applied Multivariate Statistical Analysis,
Examples 9.3 and 9.9 (consumer preference: eigenvalues, loadings, communalities and varimax
loadings to the two decimals they print, one loading within a unit of its second), 9.8 (Lawley and
Maxwell's examination scores of 220 pupils: the maximum likelihood loadings and communalities to
all three decimals) and 9.4 (the stock-price data of the editions before the sixth, by principal
components: within 0.001, since the book works from more digits than its matrix shows). The same
matrix by maximum likelihood and Harman's five socio-economic variables of 12 census tracts (Modern
Factor Analysis, 3rd ed., 1976), a Heywood case with two factors, are worked out here, not quoted.
"""
import json
import os
from fractions import Fraction

os.environ["OPENBLAS_NUM_THREADS"] = "1"  # the matrices are small: threads only slow them down

import numpy as np
from mpmath import mp, mpf
from scipy.optimize import minimize

mp.dps = 40
TIE = 1e-9


def exact(q):
    return mpf(q.numerator) / mpf(q.denominator)


def lead(values):
    """The first of the values within 1e-9 of the largest in size."""
    big = max(abs(v) for v in values)
    return next(i for i, v in enumerate(values) if abs(v) >= big * (1 - mpf(TIE)))


def product(a, b):
    return [[mp.fsum(x * b[k][j] for k, x in enumerate(row)) for j in range(len(b[0]))] for row in a]


def eigen(matrix):
    """Eigenvalues, largest first, and eigenvectors (each a list)."""
    p = len(matrix)
    values, vectors = mp.eigsy(mp.matrix(matrix))
    order = sorted(range(p), key=lambda k: -values[k])
    return [values[k] for k in order], [[vectors[i, k] for i in range(p)] for k in order]


def inverse(matrix):
    p = len(matrix)
    out = mp.matrix(matrix) ** -1
    return [[out[i, j] for j in range(p)] for i in range(p)]


# ---- Maximum likelihood -------------------------------------------------------------------------

def search(R, m, seed):
    """The least F over loadings and specific variances (at least 0) in doubles, from random starts."""
    p = len(R)
    R = np.array([[float(v) for v in row] for row in R])
    constant = np.linalg.slogdet(R)[1] + p
    rng = np.random.default_rng(seed)

    def f(x):
        L, psi = x[: p * m].reshape(p, m), x[p * m:]
        sigma = L @ L.T + np.diag(psi)
        try:
            np.linalg.cholesky(sigma)
        except np.linalg.LinAlgError:
            return 1e10, np.zeros_like(x)
        inv = np.linalg.inv(sigma)
        pull = inv @ (sigma - R) @ inv
        return np.linalg.slogdet(sigma)[1] + np.trace(inv @ R) - constant, np.concatenate([(2 * pull @ L).ravel(), np.diag(pull)])

    best = None
    for _ in range(15):
        start = np.concatenate([rng.normal(0, 0.5, p * m), rng.uniform(0.05, 0.95, p)])
        found = minimize(f, start, jac=True, method="L-BFGS-B", bounds=[(None, None)] * (p * m) + [(1e-9, None)] * p,
                         options={"maxiter": 2000, "maxfun": 5000, "ftol": 1e-13, "gtol": 1e-8})
        if best is None or found.fun < best.fun - 1e-10:
            best = found
    return best.x[p * m:], best.fun


def canonical(R, psi, m):
    """The best loadings for these specific variances, and F there."""
    p = len(R)
    root = [mp.sqrt(v) for v in psi]
    theta, omega = eigen([[R[i][j] / root[i] / root[j] for j in range(p)] for i in range(p)])
    L = [[root[i] * omega[k][i] * mp.sqrt(max(theta[k] - 1, mpf(0))) for k in range(m)] for i in range(p)]
    return L, mp.fsum(t - mp.log(t) - 1 for t in theta[m:])


def newton(function, x, tolerance=mpf(10) ** -34):
    """Newton's method with derivatives by differences of 1e-18."""
    for _ in range(30):
        base = function(x)
        k = len(x)
        J = mp.matrix(k, k)
        for j in range(k):
            step = mpf(10) ** -18
            moved = function(x[:j] + [x[j] + step] + x[j + 1:])
            for i in range(k):
                J[i, j] = (moved[i] - base[i]) / step
        delta = mp.lu_solve(J, mp.matrix(base))
        x = [v - delta[i] for i, v in enumerate(x)]
        if max(abs(v) for v in delta) < tolerance:
            return x
    raise AssertionError("Newton's method did not settle")


def maximum_likelihood(R, m, seed):
    p = len(R)
    near, value = search(R, m, seed)
    zero = [i for i in range(p) if near[i] < 1e-5]
    rest = [i for i in range(p) if i not in zero]
    b = len(zero)
    L = [[mpf(0)] * m for _ in range(p)]
    psi = [mpf(0)] * p
    if b:
        inner = [[R[i][j] for j in zero] for i in zero]
        values, vectors = eigen(inner)
        for k in range(b):
            for i in range(p):
                L[i][k] = mp.fsum(R[i][j] * vectors[k][a] for a, j in enumerate(zero)) / mp.sqrt(values[k])
    left = [[R[i][j] - mp.fsum(L[i][k] * L[j][k] for k in range(b)) for j in rest] for i in rest]
    if m > b:
        def equations(psi):
            loadings, _ = canonical(left, psi, m - b)
            return [left[i][i] - mp.fsum(v * v for v in loadings[i]) - psi[i] for i in range(len(rest))]

        found = newton(equations, [mpf(float(near[i])) for i in rest])
    else:
        found = [left[i][i] for i in range(len(rest))]
    loadings, f = canonical(left, found, m - b)
    for a, i in enumerate(rest):
        psi[i] = found[a]
        for k in range(m - b):
            L[i][b + k] = loadings[a][k]
    assert abs(f - value) < 1e-6 * max(1, abs(value)), (f, value)
    # The derivative of F in each specific variance at 0 is not below 0.
    sigma = [[mp.fsum(x * y for x, y in zip(L[i], L[j])) + (psi[i] if i == j else 0) for j in range(p)] for i in range(p)]
    inv = inverse(sigma)
    pull = product(product(inv, [[sigma[i][j] - R[i][j] for j in range(p)] for i in range(p)]), inv)
    for i in range(p):
        assert pull[i][i] > -mpf(10) ** -20 if i in zero else abs(pull[i][i]) < mpf(10) ** -25, (i, pull[i][i])
    return L, psi, zero, f


# ---- Rotation -----------------------------------------------------------------------------------

def rotate(A, gamma, seed):
    """The orthogonal T that maximizes the orthomax criterion of A·T."""
    p, m = len(A), len(A[0])
    a = np.array([[float(v) for v in row] for row in A])
    g = float(gamma)

    def value(b):
        return float(np.sum(b**4) - g / p * np.sum(np.sum(b * b, axis=0) ** 2))

    def slope(b):
        return b**3 - g / p * b * np.sum(b * b, axis=0)

    rng = np.random.default_rng(seed)
    best = None
    for start in range(4 if m == 2 else 15):
        T = np.eye(m) if start == 0 else np.linalg.qr(rng.normal(size=(m, m)))[0]
        b, step = a @ T, 1.0
        for _ in range(500):
            G = a.T @ slope(b)
            M = T.T @ G
            Gp = G - T @ (M + M.T) / 2
            size = float(np.sum(Gp * Gp))
            if size < 1e-14:
                break
            step *= 2
            for _ in range(60):
                U, _, V = np.linalg.svd(T + step * Gp)
                new = U @ V
                if value(a @ new) >= value(b) + 0.5 * step * size * 0.1:
                    break
                step /= 2
            T, b = new, a @ new
        if best is None or value(b) > best[0] + 1e-10:
            best = (value(b), T)
    # Orthogonal at 40 digits, then B'·dQ/dB made symmetric.
    T = [[mpf(float(v)) for v in row] for row in best[1]]
    for _ in range(4):
        other = inverse([[T[j][i] for j in range(m)] for i in range(m)])
        T = [[(T[i][j] + other[i][j]) / 2 for j in range(m)] for i in range(m)]
    pairs = [(j, k) for j in range(m) for k in range(j + 1, m)]
    gamma = mpf(gamma.numerator) / gamma.denominator

    def turned(x):
        """T times Cayley's (I − K)⁻¹(I + K) of the skew matrix K of these numbers."""
        minus, plus = mp.eye(m), mp.eye(m)
        for v, (j, k) in zip(x, pairs):
            minus[j, k] -= v
            minus[k, j] += v
            plus[j, k] += v
            plus[k, j] -= v
        turn = minus ** -1 * plus
        return product(T, [[turn[i, j] for j in range(m)] for i in range(m)])

    def condition(x):
        B = product(A, turned(x))
        sizes = [mp.fsum(row[j] ** 2 for row in B) for j in range(m)]
        D = [[row[j] ** 3 - gamma / p * row[j] * sizes[j] for j in range(m)] for row in B]
        return [mp.fsum(B[i][j] * D[i][k] - B[i][k] * D[i][j] for i in range(p)) for j, k in pairs]

    return turned(newton(condition, [mpf(0)] * len(pairs)))


# ---- The whole analysis -------------------------------------------------------------------------

def analyze(spec, seed=1):
    covariance = spec["matrix"] == "covariance"
    data = None
    if spec.get("columns") is not None:
        cols = spec["columns"]
        used = [i for i in range(max(map(len, cols))) if all(i < len(c) and c[i] is not None for c in cols)]
        n, p = len(used), len(cols)
        x = [[Fraction(c[i]) for i in used] for c in cols]
        means = [sum(c) / n for c in x]
        away = [[v - mean for v in c] for c, mean in zip(x, means)]
        S = [[sum(a * b for a, b in zip(away[i], away[j])) / (n - 1) for j in range(p)] for i in range(p)]
        data = away
        left = max(map(len, cols)) - n
    else:
        p, n, left, used = len(spec["given"]), spec.get("n"), 0, []
        S = [[Fraction(spec["given"][j][i] if spec["given"][i][j] is None else spec["given"][i][j]) for j in range(p)] for i in range(p)]
        means = None
    sds = [mp.sqrt(exact(S[j][j])) for j in range(p)]
    R = [[mpf(1) if i == j else exact(S[i][j]) / (sds[i] * sds[j]) for j in range(p)] for i in range(p)]
    M = [[exact(v) for v in row] for row in S] if covariance else R
    values, vectors = eigen(M)
    values = [v if v > mpf(10) ** -12 * values[0] else mpf(0) for v in values]
    whole = mp.fsum(M[j][j] for j in range(p))
    above = sum(v > whole / p * (1 + mpf(TIE)) for v in values)
    ml = spec["method"] == "ml"
    m = spec["factors"] or max(above, 1)
    zero, f = [], None
    if ml:
        L, psi, zero, f = maximum_likelihood(R, m, seed)
        if covariance:
            L = [[v * sds[j] for v in L[j]] for j in range(p)]
            psi = [v * M[j][j] for j, v in enumerate(psi)]
    else:
        L = [[vectors[k][j] * mp.sqrt(values[k]) for k in range(m)] for j in range(p)]
        psi = [M[j][j] - mp.fsum(v * v for v in L[j]) for j in range(p)]
    for k in range(m):
        if L[lead([row[k] for row in L])][k] < 0:
            for row in L:
                row[k] = -row[k]
    h = [mp.fsum(v * v for v in row) for row in L]
    gamma = {"none": None, "varimax": Fraction(1), "quartimax": Fraction(0), "equimax": Fraction(m, 2),
             "orthomax": Fraction(spec.get("gamma") or 0)}[spec["rotation"]]
    turn = None
    if gamma is not None and m > 1:
        scaled = [[v / (mp.sqrt(h[j]) if spec["normalize"] else max(sds) if covariance else 1) for v in L[j]] for j in range(p)]
        turn = rotate(scaled, gamma, seed)
        B = product(L, turn)
        variance = [mp.fsum(row[k] ** 2 for row in B) for k in range(m)]
        order = sorted(range(m), key=lambda k: -variance[k])
        assert all(abs(variance[a] - variance[b]) > 1e-7 * whole for a, b in zip(order, order[1:])), "factors of the same variance"
        turn = [[row[k] for k in order] for row in turn]
        B = product(L, turn)
        for k in range(m):
            if B[lead([row[k] for row in B])][k] < 0:
                for row in turn:
                    row[k] = -row[k]
        B = product(L, turn)
    C = product(inverse(M), L) if min(values) > 0 else [[L[j][k] / values[k] for k in range(m)] for j in range(p)]
    if turn:
        C = product(C, turn)
    shown = m if spec["scores"] else min(m, 2)
    scores = []
    if data:
        for i in range(n):
            z = [exact(data[j][i]) / (1 if covariance else sds[j]) for j in range(p)]
            scores.append([mp.fsum(z[j] * C[j][k] for j in range(p)) for k in range(shown)])
    fitted = [[mp.fsum(a * b for a, b in zip(L[i], L[j])) for j in range(p)] for i in range(p)]
    off = [((M[i][j] - fitted[i][j]) / mp.sqrt(M[i][i] * M[j][j]), i, j) for i in range(p) for j in range(i + 1, p)]
    off = [(v if abs(v) > mpf(10) ** -20 else mpf(0), i, j) for v, i, j in off]
    big = off[lead([v[0] for v in off])]
    test = None
    if ml:
        df = ((p - m) ** 2 - p - m) // 2
        factor = None if n is None else mpf(n) - 1 - mpf(2 * p + 4 * m + 5) / 6
        factor = None if factor is None or factor <= 0 else factor
        chi = None if factor is None else factor * f
        test = {"f": f, "df": df, "factor": factor, "chi": chi,
                "p": None if chi is None or df == 0 else mp.gammainc(mpf(df) / 2, chi / 2, mp.inf, regularized=True)}
    # Bartlett's test of sphericity, |R| by elimination.
    ball, size = None, mp.det(mp.matrix(R))
    lead_factor = None if n is None else mpf(n) - 1 - mpf(2 * p + 5) / 6
    if lead_factor is not None and lead_factor > 0 and size > mpf(10) ** -20:
        chi, df = -lead_factor * mp.log(size), p * (p - 1) // 2
        ball = {"chi": chi, "df": df, "p": mp.gammainc(mpf(df) / 2, chi / 2, mp.inf, regularized=True)}
    variance = [mp.fsum(row[k] ** 2 for row in L) for k in range(m)]
    out = {"n": n, "leftOut": left, "rows": used, "means": None if means is None else [exact(v) for v in means], "sds": sds, "matrix": M,
           "eigenvalues": values, "above": above, "factors": m, "total": whole, "loadings": L, "variance": variance,
           "share": [v / whole for v in variance], "communality": h, "specific": psi, "rotated": None, "coefficients": C, "scores": scores,
           "rms": mp.sqrt(mp.fsum(v[0] ** 2 for v in off) / len(off)), "largest": {"i": big[1], "j": big[2], "value": big[0]},
           "heywood": zero, "test": test, "sphericity": ball}
    if turn:
        variance = [mp.fsum(row[k] ** 2 for row in B) for k in range(m)]
        out["rotated"] = {"loadings": B, "variance": variance, "share": [v / whole for v in variance], "turn": turn, "gamma": gamma}
    return out


def rounded(value):
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [rounded(v) for v in value]
    if isinstance(value, Fraction):
        return float(value)
    if isinstance(value, mp.mpf):
        return float(value)
    return value


def symmetric(rows):
    """A correlation matrix from its rows above the diagonal."""
    p = len(rows) + 1
    out = [[1.0] * p for _ in range(p)]
    for i, row in enumerate(rows):
        for j, v in enumerate(row):
            out[i][i + 1 + j] = out[i + 1 + j][i] = v
    return out


# ---- Published data -----------------------------------------------------------------------------

CONSUMER = symmetric([[0.02, 0.96, 0.42, 0.01], [0.13, 0.71, 0.85], [0.50, 0.11], [0.79]])
STOCKS = symmetric([[0.577, 0.509, 0.387, 0.462], [0.599, 0.389, 0.322], [0.436, 0.426], [0.523]])
EXAMS = symmetric([[0.439, 0.410, 0.288, 0.329, 0.248], [0.351, 0.354, 0.320, 0.329], [0.164, 0.190, 0.181], [0.595, 0.470], [0.464]])
CUSTOMERS = symmetric([[0.58, 0.60, 0.34, 0.27, 0.19], [0.48, 0.33, 0.26, 0.20], [0.29, 0.19, 0.17], [0.52, 0.60], [0.60]])
TRACTS = [[5700, 1000, 3400, 3800, 4000, 8200, 1200, 9100, 9900, 9600, 9600, 9400],
          [12.8, 10.9, 8.8, 13.6, 12.8, 8.3, 11.4, 11.5, 12.5, 13.7, 9.6, 11.4],
          [2500, 600, 1000, 1700, 1600, 2600, 400, 3300, 3400, 3600, 3300, 4000],
          [270, 10, 10, 140, 140, 60, 10, 60, 180, 390, 80, 100],
          [25000, 10000, 9000, 25000, 25000, 12000, 16000, 14000, 18000, 25000, 12000, 13000]]


def close(found, printed, digits, what, units=0.5):
    assert abs(float(found) - printed) <= units * 10.0 ** -digits * 1.02, (what, float(found), printed)


def published(results):
    # Johnson and Wichern, Example 9.3 and its varimax rotation in Example 9.9.
    r = results["Johnson and Wichern, Examples 9.3 and 9.9: consumer preference"]
    close(r["eigenvalues"][0], 2.85, 2, "9.3")
    close(r["eigenvalues"][1], 1.81, 2, "9.3")
    for row, printed in zip(r["loadings"], [(0.56, 0.82), (0.78, -0.53), (0.65, 0.75), (0.94, -0.10), (0.80, -0.54)]):
        for a, b in zip(row, printed):
            close(a, b, 2, "9.3 loadings", 1 if b == -0.53 else 0.5)
    for v, printed in zip(r["communality"], [0.98, 0.88, 0.98, 0.89, 0.93]):
        close(v, printed, 2, "9.3 communalities")
    for row, printed in zip(r["rotated"]["loadings"], [(0.02, 0.99), (0.94, -0.01), (0.13, 0.98), (0.84, 0.43), (0.97, -0.02)]):
        for a, b in zip(row, printed):
            close(a, b, 2, "9.9 loadings")
    # Example 9.8: Lawley and Maxwell's examination scores.
    r = results["Johnson and Wichern, Example 9.8: examination scores"]
    for row, printed in zip(r["loadings"], [(0.553, 0.429), (0.568, 0.288), (0.392, 0.450), (0.740, -0.273), (0.724, -0.211), (0.595, -0.132)]):
        for a, b in zip(row, printed):
            close(a, b, 3, "9.8 loadings")
    for v, printed in zip(r["communality"], [0.490, 0.406, 0.356, 0.623, 0.569, 0.372]):
        close(v, printed, 3, "9.8 communalities")
    # Example 9.4, from more digits than its matrix shows.
    r = results["Johnson and Wichern, Example 9.4: stock prices, principal components"]
    for row, printed in zip(r["loadings"], [(0.783, -0.217), (0.773, -0.458), (0.794, -0.234), (0.713, 0.472), (0.712, 0.524)]):
        for a, b in zip(row, printed):
            close(a, b, 3, "9.4 loadings", 1)


def close_to_statsmodels(spec, result):
    from statsmodels.multivariate.factor import Factor

    if spec["method"] != "ml" or spec["matrix"] != "correlation" or result["heywood"]:
        return
    R = np.array([[float(v) for v in row] for row in result["matrix"]])
    # It climbs from a random start, at times to a lower peak: the highest of several seeded ones.
    model = Factor(corr=R, n_factor=result["factors"], method="ml", nobs=result["n"] or 100)
    fits = [model.fit(tol=1e-12, maxiter=500, rng=np.random.default_rng(seed)) for seed in range(12)]
    best = max(fits, key=lambda fit: model.loglike((fit.loadings_no_rot, fit.uniqueness)))
    for a, b in zip(best.uniqueness, result["specific"]):
        assert abs(a - float(b)) < 2e-4, ("statsmodels", a, float(b))


def study(rng, n, weights, noise, scales, centers, decimals):
    """Seeded rows from a factor model, rounded."""
    f = rng.normal(size=(n, len(weights[0])))
    return [[round(center + scale * (float(f[i] @ np.array(w)) + s * float(rng.normal())), d) for i in range(n)]
            for w, s, scale, center, d in zip(weights, noise, scales, centers, decimals)]


def main():
    base = {"columns": None, "given": None, "n": None, "matrix": "correlation", "method": "principal", "factors": 2,
            "rotation": "varimax", "gamma": None, "normalize": True, "scores": False}
    rng = np.random.default_rng(20261226)
    three = study(rng, 60, [[0.9, 0, 0.1], [0.8, 0.2, 0], [0.7, 0, 0], [0, 0.9, 0.1], [0.1, 0.7, 0], [0, 0.8, 0.3], [0.2, 0, 0.8], [0, 0.1, 0.9],
                                  [0, 0, 0.6]], [0.5, 0.6, 0.7, 0.4, 0.7, 0.5, 0.6, 0.4, 0.8],
                  [2.0, 0.05, 30.0, 1.0, 0.4, 12.0, 0.01, 5.0, 100.0], [50.0, 2.0, 400.0, 10.0, 6.0, 90.0, 0.5, 20.0, 1000.0], [2, 4, 1, 2, 3, 2, 5, 2, 0])
    same = study(rng, 40, [[0.9, 0.1], [0.7, 0.4], [0.2, 0.8], [0.6, -0.5], [0.1, 0.9], [0.5, 0.5]], [0.5, 0.6, 0.5, 0.7, 0.4, 0.8],
                 [1.0, 2.0, 0.7, 3.0, 1.5, 0.4], [10.0, 20.0, 15.0, 12.0, 9.0, 11.0], [2] * 6)
    gaps = [list(c) for c in same]
    gaps[1][3] = None
    gaps[4][17] = None
    far = [[1e9 + v for v in c] for c in same]
    small, large = [[v * 1e-150 for v in c] for c in same], [[v * 1e150 for v in c] for c in same]
    S = [[4.0, 1.2, 0.9, 0.3, 0.2], [None, 2.25, 0.8, 0.25, 0.1], [None, None, 1.44, 0.3, 0.35], [None, None, None, 9.0, 1.8], [None, None, None, None, 1.0]]
    single = symmetric([[0.72, 0.63], [0.56]])
    heywood = symmetric([[0.8, 0.7, 0.6, 0.1], [0.4, 0.3, 0.2], [0.2, 0.05], [0.3]])
    cases = [
        ("Johnson and Wichern, Examples 9.3 and 9.9: consumer preference", {"given": CONSUMER}),
        ("Johnson and Wichern, Example 9.4: stock prices, principal components", {"given": STOCKS, "n": 100, "rotation": "none"}),
        ("The same stock prices by maximum likelihood", {"given": STOCKS, "n": 100, "method": "ml"}),
        ("Johnson and Wichern, Example 9.8: examination scores", {"given": EXAMS, "n": 220, "method": "ml", "rotation": "none"}),
        ("Examination scores, varimax", {"given": EXAMS, "n": 220, "method": "ml"}),
        ("Examination scores, quartimax without normalization", {"given": EXAMS, "n": 220, "method": "ml", "rotation": "quartimax", "normalize": False}),
        ("Harman's census tracts, principal components", {"columns": TRACTS, "scores": True, "factors": None}),
        ("Harman's census tracts, maximum likelihood: a Heywood case", {"columns": TRACTS, "method": "ml", "scores": True}),
        ("Harman's census tracts, covariances", {"columns": TRACTS, "matrix": "covariance", "scores": True}),
        ("The Learn article: six survey items", {"given": CUSTOMERS, "n": 120, "factors": None}),
        ("Six survey items, maximum likelihood", {"given": CUSTOMERS, "n": 120, "method": "ml"}),
        ("Nine variables, three factors, varimax", {"columns": three, "method": "ml", "factors": 3, "scores": True}),
        ("Nine variables, three factors, equimax", {"columns": three, "method": "ml", "factors": 3, "rotation": "equimax"}),
        ("Nine variables, orthomax with gamma 0.5", {"columns": three, "factors": 3, "rotation": "orthomax", "gamma": 0.5, "scores": True}),
        ("Nine variables, four factors", {"columns": three, "method": "ml", "factors": 4}),
        ("Nine variables, one factor", {"columns": three, "method": "ml", "factors": 1}),
        ("Six variables in one unit, covariances by maximum likelihood", {"columns": same, "matrix": "covariance", "method": "ml", "scores": True}),
        ("Six variables in one unit, covariances without normalization", {"columns": same, "matrix": "covariance", "normalize": False}),
        ("Missing values", {"columns": gaps, "method": "ml", "scores": True}),
        ("A billion off", {"columns": far, "method": "ml", "scores": True}),
        ("Near 1e-150", {"columns": small, "matrix": "covariance", "scores": True}),
        ("Near 1e150", {"columns": large, "matrix": "covariance", "method": "ml", "scores": True}),
        ("A covariance matrix, half of it typed", {"given": S, "matrix": "covariance", "method": "ml", "factors": 1, "n": 50}),
        ("Correlations of a covariance matrix", {"given": S, "factors": 3}),
        ("One factor and three variables: an exact fit", {"given": single, "n": 30, "method": "ml", "factors": 1}),
        ("Five variables, a Heywood case with one factor", {"given": heywood, "n": 80, "method": "ml", "factors": 1}),
        ("Five variables, a Heywood case with two factors", {"given": heywood, "n": 80, "method": "ml", "factors": 2}),
        ("As many factors as variables", {"given": single, "factors": 3}),
    ]
    out, results = [], {}
    for name, change in cases:
        spec = {**base, **change}
        result = analyze(spec)
        close_to_statsmodels(spec, result)
        results[name] = result
        out.append({"name": name, "input": spec, "output": rounded(result)})
    published(results)
    refusals = [
        ("Two variables", {"given": [[1.0, 0.5], [0.5, 1.0]]}, "3 to 50"),
        ("Too many factors for maximum likelihood", {"given": CONSUMER, "method": "ml", "factors": 3}, "at most 2 factors"),
        ("A variable the sum of two others", {"columns": [same[0], same[1], [a + b for a, b in zip(same[0], same[1])], same[3]], "method": "ml",
                                              "factors": 1}, "combinations of each other"),
        ("Variables that do not move together", {"given": symmetric([[0, 0, 0, 0], [0, 0, 0], [0, 0], [0]]), "method": "ml", "factors": 1}, "not unique"),
        ("Equal eigenvalues at the cut", {"given": symmetric([[0.5, 0, 0], [0, 0], [0.5]]), "factors": 1}, "are the same"),
        ("A matrix no data can have", {"given": symmetric([[0.9, -0.9], [0.9]])}, "negative eigenvalue"),
        ("A matrix that is not symmetric", {"given": [[1.0, 0.5, 0.2], [0.4, 1.0, 0.1], [0.2, 0.1, 1.0]]}, "symmetric"),
        ("A column with no spread", {"columns": [same[0], same[1], [4.0] * 40]}, "some spread"),
        ("More factors than eigenvalues above 0", {"columns": [c[:3] for c in same], "factors": 3}, "at most 2 factors"),
    ]
    for name, change, message in refusals:
        out.append({"name": name, "input": {**base, **change}, "refused": message})
    json.dump({"source": "scripts/references/factorAnalysis.py", "cases": out}, __import__("sys").stdout, indent=1, ensure_ascii=False)
    print()


main()
