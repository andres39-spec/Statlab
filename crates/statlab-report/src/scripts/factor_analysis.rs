//! Stat › Multivariate › Factor analysis (P11). The builder writes Show-code Python that works out
//! the factors as the Rust engine does (statlab-engine's `factor_analysis.rs`): the correlations in
//! exact fractions, their eigenvalues on 50-digit decimals, the maximum likelihood fit by Newton's
//! method from the engine's own starts, finished on decimals, and the orthomax rotation the same
//! way; also the engine's input, and the reader that turns its output into a "test" result with the
//! scree, loading and score plots.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, p, table};
use super::decimal_eigen::DECIMAL_EIGEN;
use super::descriptive::variable_name;
use super::{Built, PythonScript, json_text, json_texts, py_bool, values_of};
use crate::views::plain::factor_analysis::{factor, factor_readings, factor_story, own_variance, rotation_word, shown_loadings};
use crate::views::plain::num;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct FactorSettings {
    pub columns: Vec<usize>,
    /// Whether the columns hold a correlation or covariance matrix rather than rows of data.
    pub typed: bool,
    /// How many rows a typed matrix comes from.
    pub n: Option<f64>,
    /// "correlation" or "covariance".
    pub matrix: String,
    /// "principal" or "ml".
    pub method: String,
    pub factors: Option<usize>,
    /// "none", "varimax", "quartimax", "equimax" or "orthomax".
    pub rotation: String,
    pub gamma: Option<f64>,
    pub normalize: bool,
    /// Whether the loadings' rows are sorted by the factor each variable loads on.
    pub sort: bool,
    pub scores: bool,
    /// Whether to list the matrix and what the factors leave of it.
    pub residuals: bool,
}

const HEADER: &str = r#"# Factor analysis, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3, NumPy and SciPy.
import decimal
import math
from decimal import Decimal
from fractions import Fraction

import numpy as np
from scipy.special import gammaincc

nan = float("nan")
"#;

const CODE: &str = r#"
ZERO, TIE, LOW = 1e-12, 1e-9, 1e-3
if columns is None and given is None or (columns is not None and given is not None):
    raise ValueError("Give the variables' values or their matrix, one of the two.")
if matrix not in ("correlation", "covariance"):
    raise ValueError("The matrix is the correlation or the covariance matrix.")
if method not in ("principal", "ml"):
    raise ValueError("The method is principal components or maximum likelihood.")
covariance, ml = matrix == "covariance", method == "ml"
p = len(columns if given is None else given)
if not 3 <= p <= 50:
    raise ValueError("Factor analysis takes 3 to 50 variables.")
SMALL = "The values are too large or too small for their variances to be worked out: record them in other units, or use the correlation matrix."

# ---- The covariance matrix, exact ----
left_out, rows, means, departures = 0, [], None, None
if given is None:
    length = max(len(c) for c in columns)
    rows = [i for i in range(length) if all(i < len(c) and math.isfinite(c[i]) for c in columns)]
    n = len(rows)
    left_out = length - n
    if n < 3:
        raise ValueError("Factor analysis needs at least three rows with a value in every column.")
    exact = [[Fraction(c[i]) for i in rows] for c in columns]
    centers = [sum(c) / n for c in exact]
    means = [to_float(v) for v in centers]
    departures = [[v - center for v in c] for c, center in zip(exact, centers)]
    # Whole numbers over one denominator, so that the sums of products are quick.
    whole = []
    for d in departures:
        under = math.lcm(*(v.denominator for v in d))
        whole.append(([v.numerator * (under // v.denominator) for v in d], under))
    cov = [[Fraction(sum(a * b for a, b in zip(whole[i][0], whole[j][0])), whole[i][1] * whole[j][1] * (n - 1)) if j <= i else None
            for j in range(p)] for i in range(p)]
    cov = [[cov[max(i, j)][min(i, j)] for j in range(p)] for i in range(p)]
    for j in range(p):
        largest = max(abs(columns[j][i]) for i in rows)
        if not dec(cov[j][j]).sqrt() > 4 * Decimal(2.0 ** -52) * Decimal(largest):
            raise ValueError(f"Every column needs some spread: column {j + 1} has the same value in every row used.")
        if covariance and not 2.0 ** -1022 <= cov[j][j] < 2 ** 1024:
            raise ValueError(SMALL)
else:
    if any(len(row) != p for row in given):
        raise ValueError("The matrix must be square: as many rows as columns.")

    def cell(i, j):
        return given[i][j] if math.isfinite(given[i][j]) else None

    cov = [[None] * p for _ in range(p)]
    for i in range(p):
        for j in range(i + 1):
            a, b = cell(i, j), cell(j, i)
            if a is not None and b is not None:
                size = max(math.sqrt(abs(cell(i, i) or 0.0)) * math.sqrt(abs(cell(j, j) or 0.0)), abs(a))
                if abs(a - b) > 1e-6 * size:
                    raise ValueError(f"The matrix must be symmetric: rows {j + 1} and {i + 1} disagree.")
            if a is None and b is None:
                raise ValueError(f"The matrix is missing its value at row {i + 1}, column {j + 1}.")
            cov[i][j] = cov[j][i] = Fraction(b if a is None else a)
        if cov[i][i] <= 0:
            raise ValueError(f"The matrix's diagonal must be above 0: row {i + 1} is not.")
    if n is not None and not (n >= 3 and n == int(n) and n <= 1e15):
        raise ValueError("The number of rows behind the matrix must be a whole number of 3 or more.")
    n = None if n is None else int(n)

sds = [dec(cov[j][j]).sqrt() for j in range(p)]
R = [[Decimal(1) if i == j else dec(cov[i][j]) / (sds[i] * sds[j]) for j in range(p)] for i in range(p)]
if given is not None:
    if any(cov[j][j] < Fraction(1e-200) * max(cov[i][i] for i in range(p)) for j in range(p)):
        raise ValueError(SMALL)
    roots = eigen(R)[0]
    if roots[-1] < Decimal("-1e-6") * roots[0]:
        raise ValueError("No data can have this matrix: it has a negative eigenvalue. Check its values, or type them with more digits.")
M = [[dec(v) for v in row] for row in cov] if covariance else R

# ---- The number of factors ----
values, vectors = eigen(M)
top = values[0]
values = [Decimal(0) if v <= Decimal(ZERO) * top else v for v in values]
total = sum(M[j][j] for j in range(p))
above = sum(v > total / p * (1 + Decimal(TIE)) for v in values)
rank = sum(v != 0 for v in values)
most = max((k for k in range(1, p) if (p - k) ** 2 >= p + k), default=0)
m = factors if factors is not None else min(max(above, 1), max(most, 1) if ml else p)
if not 1 <= m <= p:
    raise ValueError("The number of factors is from 1 to the number of variables.")
if ml and m > most:
    raise ValueError(f"Maximum likelihood can fit at most {most} factors to {p} variables: with more, the correlations do not fix the loadings.")


def product(a, b):
    return [[sum(x * b[k][j] for k, x in enumerate(row)) for j in range(len(b[0]))] for row in a]


def cholesky(a, share):
    """The lower factor of a matrix of decimals, or the first column that depends on those before."""
    k, L = len(a), [[Decimal(0)] * len(a) for _ in a]
    for j in range(k):
        pivot = a[j][j] - sum(v * v for v in L[j][:j])
        if not pivot > Decimal(share) * a[j][j]:
            return None, j
        L[j][j] = pivot.sqrt()
        for i in range(j + 1, k):
            L[i][j] = (a[i][j] - sum(x * y for x, y in zip(L[i][:j], L[j][:j]))) / L[j][j]
    return L, None


def forward(L, b):
    out = []
    for i, row in enumerate(L):
        out.append((b[i] - sum(x * y for x, y in zip(row, out))) / row[i])
    return out


def solve(L, b):
    y, k = forward(L, b), len(L)
    out = [Decimal(0)] * k
    for i in reversed(range(k)):
        out[i] = (y[i] - sum(L[j][i] * out[j] for j in range(i + 1, k))) / L[i][i]
    return out


# ---- Maximum likelihood ----
# F = the sum over all but the first m eigenvalues θ of Ψ^(-1/2)·R·Ψ^(-1/2) of θ - ln θ - 1, minimized
# over ln ψ by Newton's method. Variables whose ψ goes to 0 (a Heywood case) are taken out by
# regression, and the rest fitted with that many factors fewer.
def partial(zero):
    """The correlations left among the other variables once those in `zero` are regressed out."""
    rest = [i for i in range(p) if i not in zero]
    L, bad = cholesky([[R[i][j] for j in zero] for i in zero], ZERO)
    if bad is not None:
        return rest, None
    half = [forward(L, [R[i][j] for j in zero]) for i in rest]
    return rest, [[R[i][j] - sum(x * y for x, y in zip(half[a], half[b])) for b, j in enumerate(rest)] for a, i in enumerate(rest)]


def bends(theta, omega, m):
    """F's second derivatives in ln ψ (omega's columns are the eigenvectors)."""
    low, high = omega[:, m:], omega[:, :m]
    H = (low * theta[m:] @ low.T) * (low @ low.T)
    apart = np.minimum(theta[m:, None] - theta[None, :m], -1e-12 * theta[None, :m])
    weight = (theta[m:, None] - 1) * (theta[m:, None] + theta[None, :m]) / apart
    pairs = low[:, :, None] * high[:, None, :]
    return H + np.einsum("ikl,kl,jkl->ij", pairs, weight, pairs)


def surface(r, psi, m):
    root = np.sqrt(psi)
    theta, omega = np.linalg.eigh(r / np.outer(root, root))
    theta, omega = theta[::-1], omega[:, ::-1]
    f = math.inf if theta[-1] <= 0 else float(np.sum((theta[m:] - 1) - np.log1p(theta[m:] - 1)))
    return f, omega[:, m:] ** 2 @ (1 - theta[m:]), bends(theta, omega, m)


def downhill(gradient, H):
    size, way = np.linalg.eigh(H)
    size = np.maximum(np.abs(size), 1e-10 * max(np.abs(size).max(), 1e-300))
    return -way @ (way.T @ gradient / size)


def loadings_for(zero, psi):
    """The loadings that go with these specific variances (decimals)."""
    L = [[Decimal(0)] * m for _ in range(p)]
    if zero:
        size, way = eigen([[R[i][j] for j in zero] for i in zero])
        for k in range(len(zero)):
            for i in range(p):
                L[i][k] = sum(R[i][j] * way[k][a] for a, j in enumerate(zero)) / size[k].sqrt()
    if m > len(zero):
        rest, left = partial(zero)
        root = [psi[i].sqrt() for i in rest]
        theta, omega = eigen([[left[a][b] / (root[a] * root[b]) for b in range(len(rest))] for a in range(len(rest))])
        for k in range(m - len(zero)):
            for a, i in enumerate(rest):
                L[i][len(zero) + k] = root[a] * omega[k][a] * max(theta[k] - 1, Decimal(0)).sqrt()
    return L


def allowed(zero, psi):
    """Whether F does not fall as the specific variances held at 0 rise."""
    L = np.array([[float(v) for v in row] for row in loadings_for(zero, [Decimal(float(v)) for v in psi])])
    sigma = L @ L.T + np.diag(psi)
    inverse = np.linalg.inv(sigma)
    pull = inverse @ (sigma - np.array([[float(v) for v in row] for row in R])) @ inverse
    return all(pull[i, i] >= -1e-7 for i in zero)


def descend(zero, start, depth):
    """The minimum of F reached from a start, with the ψ of the variables in `zero` at 0."""
    rest, left = partial(zero)
    if left is None or any(left[a][a] <= Decimal(ZERO) for a in range(len(rest))):
        return None
    r, free = np.array([[float(v) for v in row] for row in left]), m - len(zero)
    own = np.diag(r)

    def whole(psi, f):
        out = [0.0] * p
        for i, v in zip(rest, psi):
            out[i] = float(v)
        return f, zero, out

    if free == 0:
        return whole(own, surface(r, own, 0)[0])
    psi, tried = np.maximum(np.array([start[i] for i in rest]) * own, LOW), []
    f, gradient, H = surface(r, psi, free)
    for _ in range(200):
        low = sorted(sorted((a for a in range(len(rest)) if psi[a] < LOW * own[a]), key=lambda a: psi[a])[:free])
        if low and low not in tried and depth < 6:
            tried.append(low)
            share = [psi[rest.index(i)] / own[rest.index(i)] if i in rest else 0.5 for i in range(p)]
            found = descend(sorted(zero + [rest[a] for a in low]), share, depth + 1)
            if found and allowed(found[1], found[2]):
                return found
        step = downhill(gradient, H)
        size = np.abs(step).max()
        if size < 1e-9:
            return whole(psi, f)
        share, slope = min(1.5 / size, 1.0), float(step @ gradient)
        for _ in range(50):
            new = np.maximum(psi * np.exp(share * step), 1e-14)
            there = surface(r, new, free)
            if there[0] <= f + 1e-4 * share * slope or share == 1 and size < 1e-5 and there[0] <= f + 1e-13 * max(f, 1e-3):
                psi, (f, gradient, H) = new, there
                break
            share /= 2
        else:
            return whole(psi, f) if size < 1e-5 else None
    return None


LOST = "Maximum likelihood did not settle on a solution for these data: try fewer factors, or principal components."


def maximum_likelihood():
    factor, bad = cholesky(R, ZERO)
    if bad is not None:
        raise ValueError(f"Maximum likelihood needs variables that are not combinations of each other: leave out variable {bad + 1}, or use principal components.")
    unit = [[Decimal(int(i == j)) for j in range(p)] for i in range(p)]
    usual = [(1 - m / (2 * p)) / float(solve(factor, unit[i])[i]) for i in range(p)]
    starts = [usual, [0.5] * p, [0.9] * p]
    if p <= 15:
        starts += [usual[:i] + [0.02] + usual[i + 1:] for i in range(p)]
    found = sorted((s for s in (descend([], start, 0) for start in starts) if s), key=lambda s: s[0])
    if not found:
        raise ValueError(LOST)
    minima, last = 1, found[0][0]
    for f, _, _ in found:
        if f > last + 1e-7 * max(last, 1e-3):
            minima, last = minima + 1, f
    _, zero, near = found[0]
    # The best again on decimals: Newton's steps with an exact gradient.
    rest, left = partial(zero)
    free, k = m - len(zero), len(rest)
    psi = [left[a][a] if free == 0 else Decimal(near[i]) for a, i in enumerate(rest)]
    H, least, up = None, math.inf, True
    for _ in range(10):
        root = [v.sqrt() for v in psi]
        theta, omega = eigen([[left[a][b] / (root[a] * root[b]) for b in range(k)] for a in range(k)])
        f = sum((t - 1 - t.ln() for t in theta[free:]), Decimal(0))
        if free == 0:
            break
        least = float(theta[free - 1] - 1)
        if H is None:
            size, way = np.linalg.eigh(bends(np.array([float(t) for t in theta]), np.array([[float(v) for v in w] for w in omega]).T, free))
            H, up = [(float(s), [float(v) for v in w]) for s, w in zip(size, way.T)], size[0] > 1e-10 * size[-1]
        gradient = [sum((1 - theta[c]) * omega[c][a] ** 2 for c in range(free, k)) for a in range(k)]
        step = [Decimal(0)] * k
        for s, w in H:
            if s > 1e-12 * H[-1][0]:
                along = sum(Decimal(x) * g for x, g in zip(w, gradient)) / Decimal(s)
                step = [x - along * Decimal(y) for x, y in zip(step, w)]
        psi = [v * x.exp() for v, x in zip(psi, step)]
        if max(abs(x) for x in step) < Decimal("1e-30"):
            break
    if not up or least < 1e-9:
        raise ValueError("The maximum likelihood solution is not unique: other loadings fit these correlations equally well, as when fewer factors already explain them. Ask for fewer factors, or use principal components.")
    whole = [Decimal(0)] * p
    for i, v in zip(rest, psi):
        whole[i] = v
    return loadings_for(zero, whole), whole, zero, f, minima


def flip(rows):
    """Turns each column so that its largest value (the first within 1e-9 of it) is positive."""
    signs = []
    for k in range(len(rows[0])):
        column = [row[k] for row in rows]
        big = max(abs(v) for v in column)
        first = next(v for v in column if abs(v) >= big * (1 - Decimal(TIE)))
        signs.append(-1 if first < 0 else 1)
    return [[s * v for s, v in zip(signs, row)] for row in rows], signs


# Bartlett's test that the variables are not correlated at all.
sphericity, roots = None, eigen(R)[0] if covariance else values
if n is not None and n - 1 - (2 * p + 5) / 6 > 0 and roots[-1] > Decimal(ZERO) * roots[0]:
    chi = max(-(n - 1 - (2 * p + 5) / 6) * float(sum(v.ln() for v in roots)), 0.0)
    sphericity = {"chi": chi, "df": p * (p - 1) // 2, "p": float(gammaincc(p * (p - 1) / 4, chi / 2))}

ties, zero, test = [], [], None
if ml:
    L, psi, zero, f, minima = maximum_likelihood()
    if covariance:
        L, psi = [[v * sd for v in row] for row, sd in zip(L, sds)], [v * M[j][j] for j, v in enumerate(psi)]
    df = ((p - m) ** 2 - p - m) // 2
    factor = None if n is None else n - 1 - (2 * p + 4 * m + 5) / 6
    factor = factor if factor is not None and factor > 0 else None
    chi = None if factor is None else factor * float(f)
    test = {"f": float(f), "df": df, "factor": factor, "chi": chi, "minima": minima,
            "p": None if chi is None or df == 0 else float(gammaincc(df / 2, chi / 2))}
else:
    if m > rank:
        raise ValueError(f"Only {rank} eigenvalues are above 0, so there are at most {rank} factors to extract.")
    if m < p and values[m - 1] - values[m] <= Decimal(TIE) * top:
        raise ValueError(f"Eigenvalues {m} and {m + 1} are the same, so {m} factors are not fixed by the data: ask for one fewer or one more.")
    L = [[vectors[k][j] * values[k].sqrt() for k in range(m)] for j in range(p)]
    psi = [M[j][j] - sum(v * v for v in L[j]) for j in range(p)]
    psi = [v if v > Decimal("1e-28") * M[j][j] else Decimal(0) for j, v in enumerate(psi)]
    tied = [k for k in range(1, m) if values[k - 1] - values[k] <= Decimal(TIE) * top]
    ties = sorted({k for t in tied for k in (t - 1, t)})
L, _ = flip(L)
communality = [sum(v * v for v in row) for row in L]


# ---- Rotation: the orthomax criterion ΣΣb⁴ - (γ/p)·Σ(Σb²)², the largest over orthogonal turns ----
def climb(b, t, gamma):
    """Turns pairs of columns by their best angle until none turns."""
    scale = np.sum(np.sum(b * b, axis=1) ** 2)
    for _ in range(1000):
        largest = 0.0
        for j in range(m):
            for k in range(j + 1, m):
                u, v = b[:, j] ** 2 - b[:, k] ** 2, 2 * b[:, j] * b[:, k]
                num = 2 * u @ v - 2 * gamma * u.sum() * v.sum() / p
                den = u @ u - v @ v - gamma * (u.sum() ** 2 - v.sum() ** 2) / p
                if math.hypot(num, den) <= 1e-13 * scale:
                    continue
                angle = math.atan2(num, den) / 4
                largest = max(largest, abs(angle))
                turn = np.array([[math.cos(angle), -math.sin(angle)], [math.sin(angle), math.cos(angle)]])
                b[:, [j, k]], t[:, [j, k]] = b[:, [j, k]] @ turn, t[:, [j, k]] @ turn
        if largest < 1e-14:
            break
    return float(np.sum(b ** 4) - gamma / p * np.sum(np.sum(b * b, axis=0) ** 2)), t


def slope(b, gamma):
    """The criterion's derivative along each pair's turn."""
    out = []
    for j, k in pairs:
        cubes = sum(row[j] * row[k] * (row[j] ** 2 - row[k] ** 2) for row in b)
        out.append(4 * (cubes - gamma / p * sum(row[j] ** 2 - row[k] ** 2 for row in b) * sum(row[j] * row[k] for row in b)))
    return out


def orthomax(b, gamma):
    a, found = np.array([[float(v) for v in row] for row in b]), []
    scale = max(np.sum(np.sum(a * a, axis=1) ** 2), 1e-300)
    for at in range(4 if m == 2 else min(24, 6 + 2 * m)):
        t = np.eye(m)
        for plane, (j, k) in enumerate(pairs, 1):
            angle = math.pi * math.fmod(at * (2 * plane + 1) * 0.6180339887498949, 1.0)
            turn = np.array([[math.cos(angle), -math.sin(angle)], [math.sin(angle), math.cos(angle)]])
            t[:, [j, k]] = t[:, [j, k]] @ turn
        found.append(climb(a @ t, t, gamma))
    best = max(q for q, _ in found)
    good = [t for q, t in found if q >= best - TIE * scale]
    unique = all((np.abs(good[0].T @ t).max(axis=1) > 1 - 1e-6).all() for t in good)
    # Orthogonal to the last digit (Gram and Schmidt), then Newton's steps on decimals.
    columns = []
    for column in good[0].T:
        c = [Decimal(float(v)) for v in column]
        for _ in range(2):
            for other in columns:
                along = sum(x * y for x, y in zip(c, other))
                c = [x - along * y for x, y in zip(c, other)]
        size = sum(x * x for x in c).sqrt()
        columns.append([x / size for x in c])
    t = [list(row) for row in zip(*columns)]
    b, share = product(b, t), Decimal(gamma)
    # The second derivatives, by differences of the exact slope over turns of 1e-15.
    H, tiny = np.zeros((len(pairs), len(pairs))), Decimal("1e-15")
    base = slope(b, share)
    for by, (j, k) in enumerate(pairs):
        moved = [list(row) for row in b]
        for row in moved:
            row[j], row[k] = row[j] + tiny * row[k], row[k] - tiny * row[j]
        H[:, by] = [float((x - y) / tiny) for x, y in zip(slope(moved, share), base)]
    size, way = np.linalg.eigh((H + H.T) / 2)
    for _ in range(12):
        gradient, step = slope(b, share), [Decimal(0)] * len(pairs)
        for s, w in zip(size, way.T):
            if s < -TIE * scale:
                along = sum(Decimal(float(x)) * g for x, g in zip(w, gradient)) / Decimal(float(-s))
                step = [x + along * Decimal(float(y)) for x, y in zip(step, w)]
        for (j, k), s in zip(pairs, step):
            c = (1 - s * s).sqrt()
            for row in b + t:
                row[j], row[k] = c * row[j] + s * row[k], c * row[k] - s * row[j]
        if max(abs(s) for s in step) < Decimal("1e-30"):
            break
    return t, unique, bool((size < -TIE * scale).all())


if rotation not in ("none", "varimax", "quartimax", "equimax", "orthomax"):
    raise ValueError("The rotation is none, varimax, quartimax, equimax or orthomax.")
if rotation == "orthomax" and (gamma is None or not 0 <= gamma <= 10):
    raise ValueError("The rotation's gamma is a number from 0 to 10.")
gamma = {"none": None, "varimax": 1.0, "quartimax": 0.0, "equimax": m / 2, "orthomax": gamma}[rotation]
rotated, pairs = None, [(j, k) for j in range(m) for k in range(j + 1, m)]
if gamma is not None and m > 1:
    size = max(sds) if covariance else Decimal(1)
    sizes = [h.sqrt() if normalize else size for h in communality]
    turn, unique, fixed = orthomax([[v / s if s > 0 else v for v in row] for row, s in zip(L, sizes)], gamma)
    B = product(L, turn)
    variance = [sum(row[k] ** 2 for row in B) for k in range(m)]

    def first(k):
        big = max(abs(row[k]) for row in B)
        return next(j for j, row in enumerate(B) if abs(row[k]) >= big * (1 - Decimal(TIE)))

    # The factors by the variance they explain; equal ones by the first variable they weigh most on.
    order = []
    for k in sorted(range(m), key=lambda k: -variance[k]):
        at = len(order)
        while at > 0 and abs(variance[order[at - 1]] - variance[k]) <= Decimal(TIE) * sum(variance) and first(k) < first(order[at - 1]):
            at -= 1
        order.insert(at, k)
    B, signs = flip([[row[k] for k in order] for row in B])
    turn = [[s * row[k] for s, k in zip(signs, order)] for row in turn]
    rotated = (B, turn, unique, fixed)

# ---- Score coefficients and scores ----
if ml:
    factor, _ = cholesky(R, ZERO)
    C = [solve(factor, [L[j][k] / sds[j] if covariance else L[j][k] for j in range(p)]) for k in range(m)]
    C = [[C[k][j] / sds[j] if covariance else C[k][j] for k in range(m)] for j in range(p)]
else:
    C = [[L[j][k] / values[k] for k in range(m)] for j in range(p)]
if rotated:
    C = product(C, rotated[1])
free = [rotated is None and k in ties for k in range(m)]
scores = []
for i in range(len(rows)):
    z = [dec(departures[j][i]) / (1 if covariance else sds[j]) for j in range(p)]
    scores.append([None if free[k] else to_float(sum(x * row[k] for x, row in zip(z, C))) for k in range(m if all_scores else min(m, 2))])

# ---- What the factors leave ----
fitted = [[sum(x * y for x, y in zip(a, b)) for b in L] for a in L]
residual, largest = [[0.0] * p for _ in range(p)], None
squares = Decimal(0)
for i in range(p):
    for j in range(p):
        left = M[i][j] - fitted[i][j] - (psi[i] if i == j else 0)
        share = left / (M[i][i] * M[j][j]).sqrt()
        share = Decimal(0) if abs(share) < Decimal("1e-24") else share
        residual[i][j] = to_float(share * (M[i][i] * M[j][j]).sqrt())
        if i < j:
            squares += share * share
            if largest is None or abs(share) > abs(largest[2]) * (1 + Decimal(TIE)):
                largest = (i, j, share)


def explained(rows):
    variance = [sum(row[k] ** 2 for row in rows) for k in range(m)]
    return {"variance": [to_float(v) for v in variance], "share": [to_float(v / total) for v in variance]}


def shown(rows, hide=()):
    return [[None if k in hide else to_float(v) for k, v in enumerate(row)] for row in rows]


result = {
    "n": n, "leftOut": left_out, "rows": rows, "means": means, "sds": [to_float(v) for v in sds], "matrix": shown(M),
    "eigenvalues": [to_float(v) for v in values], "above": above, "factors": m, "total": to_float(total),
    "loadings": shown(L, ties), **explained(L), "ties": ties, "communality": [to_float(v) for v in communality],
    "specific": [to_float(v) for v in psi],
    "rotated": rotated and {"loadings": shown(rotated[0]), **explained(rotated[0]), "turn": shown(rotated[1]), "gamma": gamma,
                            "unique": rotated[2], "fixed": rotated[3]},
    "coefficients": shown(C, [k for k in range(m) if free[k]]), "scores": scores, "residual": residual,
    "rms": to_float((squares / (p * (p - 1) // 2)).sqrt()),
    "largest": {"i": largest[0], "j": largest[1], "value": to_float(largest[2])}, "heywood": zero, "test": test,
    "sphericity": sphericity,
}
print("Variable    " + "  ".join(f"Factor {k + 1}" for k in range(m)) + "  Communality")
for name, row, h, own in zip(names, rotated[0] if rotated else L, communality, M):
    print(f"{name:10}  " + "  ".join(f"{float(v):8.3f}" for v in row) + f"  {float(h):11.3f}")
if test and test["p"] is not None:
    print(f"Chi-square {test['chi']:.2f} with {test['df']} degrees of freedom, p = {test['p']:.3f}")
if sphericity:
    print(f"Bartlett's test of sphericity: chi-square {sphericity['chi']:.2f} with {sphericity['df']} degrees of freedom, p = {sphericity['p']:.3g}")
"#;

/// A Python list's items, ten to a line (nan for a missing value).
fn python_list(values: &[Value]) -> String {
    let item = |v: &Value| v.as_f64().map_or_else(|| "nan".to_owned(), js::number_to_string);
    values
        .chunks(10)
        .map(|chunk| format!("        {},", chunk.iter().map(item).collect::<Vec<_>>().join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}

fn python_number(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The rows of a matrix typed in columns: as many as the last value, one more than the variables
/// at most (the engine refuses what is not square).
fn typed_matrix(worksheet: &Worksheet, columns: &[usize]) -> Vec<Vec<Value>> {
    let values: Vec<Vec<Value>> = columns.iter().map(|&column| engine_values(values_of(worksheet, column))).collect();
    let rows = values.iter().map(|c| c.iter().rposition(|v| !v.is_null()).map_or(0, |at| at + 1)).max().unwrap_or(0).min(columns.len() + 1);
    (0..rows).map(|i| values.iter().map(|c| c.get(i).cloned().unwrap_or(Value::Null)).collect()).collect()
}

/// The run of a factor analysis: its Python, its meta and the engine's input.
pub fn factor_script(worksheet: &Worksheet, settings: &FactorSettings) -> Result<Built, String> {
    let names: Vec<String> = settings.columns.iter().map(|&column| variable_name(worksheet, column)).collect();
    let given = settings.typed.then(|| typed_matrix(worksheet, &settings.columns));
    let mut code = HEADER.to_owned();
    code.push_str(&format!(
        "\n# What the factors explain (\"correlation\" or \"covariance\"), how they are extracted (\"principal\"\n\
         # components or \"ml\", maximum likelihood), how many (None: one for each eigenvalue above the\n\
         # average), the rotation (\"none\", \"varimax\", \"quartimax\", \"equimax\", or \"orthomax\" with its gamma),\n\
         # whether its rows are scaled to communality 1 (Kaiser), and whether to give every factor's scores.\n\
         matrix = {}\nmethod = {}\nfactors = {}\nrotation = {}\ngamma = {}\nnormalize = {}\nall_scores = {}\n",
        json_text(&settings.matrix),
        json_text(&settings.method),
        settings.factors.map_or_else(|| "None".to_owned(), |k| k.to_string()),
        json_text(&settings.rotation),
        python_number(settings.gamma),
        py_bool(settings.normalize),
        py_bool(settings.scores),
    ));
    let row = |values: &[Value]| format!("    [\n{}\n    ],", python_list(values));
    match &given {
        Some(rows) => code.push_str(&format!(
            "\n# The matrix, row by row (nan takes its mirror's value), and how many rows of data it comes from.\nnames = {}\ncolumns = None\ngiven = [\n{}\n]\nn = {}\n",
            json_texts(&names),
            rows.iter().map(|r| row(r)).collect::<Vec<_>>().join("\n"),
            python_number(settings.n),
        )),
        None => code.push_str(&format!(
            "\n# Each column's values (nan marks a missing value).\nnames = {}\ncolumns = [\n{}\n]\ngiven = None\n",
            json_texts(&names),
            settings.columns.iter().map(|&column| row(&engine_values(values_of(worksheet, column)))).collect::<Vec<_>>().join("\n")
        )),
    }
    code.push_str(DECIMAL_EIGEN);
    code.push_str(CODE);
    let input = json!({
        "columns": given.is_none().then(|| settings.columns.iter().map(|&column| engine_values(values_of(worksheet, column))).collect::<Vec<_>>()),
        "given": given,
        "n": settings.n.filter(|_| settings.typed),
        "matrix": settings.matrix,
        "method": settings.method,
        "factors": settings.factors,
        "rotation": settings.rotation,
        "gamma": settings.gamma,
        "normalize": settings.normalize,
        "scores": settings.scores,
    });
    let meta = json!({
        "names": names,
        "matrix": settings.matrix,
        "method": settings.method,
        "rotation": settings.rotation,
        "normalize": settings.normalize,
        "asked": settings.factors,
        "sort": settings.sort,
        "scores": settings.scores,
        "residuals": settings.residuals,
        "typed": settings.typed,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A factor analysis's result, from the engine's output and the builder's meta.
pub fn read_factor(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let width = value["matrix"].as_array()?.len();
    let k = value["factors"].as_u64()? as usize;
    let rotated = value["rotated"].is_object();
    if width < 3 || !(1..=width).contains(&k) || value["loadings"].as_array()?.len() != width {
        return None;
    }
    let names: Vec<Value> = (0..width).map(|j| meta["names"].get(j).cloned().unwrap_or_else(|| json!(format!("C{}", j + 1)))).collect();
    let covariance = meta["matrix"] == json!("covariance");
    let size = if covariance { "sig6" } else { "fixed3" };
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let percent = |share: f64| json!(100.0 * share);
    let titles: Vec<Value> = (0..k).map(factor).collect();
    let shown = shown_loadings(&value).clone();

    // The rows' order: as given, or by the factor each variable loads on most, the strongest first.
    let mut order: Vec<usize> = (0..width).collect();
    if meta["sort"] == json!(true) {
        let standard = |j: usize, c: usize| number(&shown[j][c]).abs() / own_variance(&value, j).sqrt();
        let lead = |j: usize| (0..k).fold(0, |best, c| if standard(j, c) > standard(j, best) { c } else { best });
        order.sort_by(|&a, &b| lead(a).cmp(&lead(b)).then(standard(b, lead(b)).total_cmp(&standard(a, lead(a)))));
    }
    let loading_table = |caption: Value, loadings: &Value| {
        let mut heads = vec![(p("fanVariable"), "text")];
        heads.extend(titles.iter().map(|title| (title.clone(), size)));
        heads.push((p("fanCommunality"), size));
        if covariance {
            heads.push((p("fanShareOf"), "fixed1"));
        }
        let rows = order
            .iter()
            .map(|&j| {
                let mut row = vec![names[j].clone()];
                row.extend((0..k).map(|c| loadings[j][c].clone()));
                row.push(value["communality"][j].clone());
                if covariance {
                    row.push(percent(number(&value["communality"][j]) / own_variance(&value, j)));
                }
                row
            })
            .collect();
        table(caption, &heads, rows)
    };
    let mut tables = Vec::new();
    if rotated {
        tables.push(loading_table(m("fanRotated", &[("rotation", rotation_word(&meta))]), &shown));
    }
    tables.push(loading_table(p("fanUnrotated"), &value["loadings"]));

    // The variance each factor explains.
    let mut heads = vec![(p("fanFactor"), "text"), (p("fanVariance"), size), (p("fanPercent"), "fixed1"), (p("fanCumulative"), "fixed1")];
    if rotated {
        heads.extend([(p("fanRotatedVariance"), size), (p("fanRotatedPercent"), "fixed1"), (p("fanRotatedCumulative"), "fixed1")]);
    }
    let up_to = |shares: &Value, c: usize| percent((0..=c).map(|i| number(&shares[i])).sum::<f64>());
    let own = |shares: &Value, c: usize| percent(number(&shares[c]));
    let rows = (0..k)
        .map(|c| {
            let mut row = vec![titles[c].clone(), value["variance"][c].clone(), own(&value["share"], c), up_to(&value["share"], c)];
            if rotated {
                let turned = &value["rotated"];
                row.extend([turned["variance"][c].clone(), own(&turned["share"], c), up_to(&turned["share"], c)]);
            }
            row
        })
        .collect();
    tables.push(table(p("fanExplained"), &heads, rows));

    // The test of fit.
    if let Some(p_fit) = value["test"]["p"].as_f64() {
        let caption = if k == 1 { p("fanFitOne") } else { m("fanFit", &[("m", num("count", k as f64))]) };
        tables.push(table(
            caption,
            &[(p("fanChi"), "fixed2"), (p("fanDf"), "count"), (p("fanP"), "p")],
            vec![vec![value["test"]["chi"].clone(), value["test"]["df"].clone(), json!(p_fit)]],
        ));
    }

    // The eigenvalues of the matrix, behind the scree plot and Kaiser's rule.
    let eigenvalues = value["eigenvalues"].as_array()?;
    let total = number(&value["total"]);
    let mut running = 0.0;
    let rows = eigenvalues
        .iter()
        .enumerate()
        .map(|(c, v)| {
            running += number(v) / total;
            vec![json!(c + 1), v.clone(), percent(number(v) / total), percent(running)]
        })
        .collect();
    tables.push(table(
        p(if covariance { "fanEigenCovariance" } else { "fanEigenCorrelation" }),
        &[(p("fanNumber"), "count"), (p("fanEigenvalue"), "sig6"), (p("fanPercent"), "fixed1"), (p("fanCumulative"), "fixed1")],
        rows,
    ));

    // The score coefficients, and the scores when asked.
    let mut heads = vec![(p("fanVariable"), "text")];
    heads.extend(titles.iter().map(|title| (title.clone(), if covariance { "sig6" } else { "fixed3" })));
    let rows = order
        .iter()
        .map(|&j| {
            let mut row = vec![names[j].clone()];
            row.extend((0..k).map(|c| value["coefficients"][j][c].clone()));
            row
        })
        .collect();
    tables.push(table(p("fanCoefficients"), &heads, rows));
    if value["means"].is_array() {
        let rows = (0..width).map(|j| vec![names[j].clone(), value["means"][j].clone(), value["sds"][j].clone()]).collect();
        tables.push(table(p("fanColumns"), &[(p("fanVariable"), "text"), (p("fanMean"), "sig6"), (p("fanSd"), "sig6")], rows));
    }
    if meta["residuals"] == json!(true) {
        for (caption, key) in [(if covariance { "fanCovariances" } else { "fanCorrelations" }, "matrix"), ("fanResiduals", "residual")] {
            let mut heads = vec![(p("fanVariable"), "text")];
            heads.extend(names.iter().map(|name| (m("testText", &[("text", name.clone())]), size)));
            let rows = (0..width)
                .map(|i| {
                    let mut row = vec![names[i].clone()];
                    row.extend((0..width).map(|j| value[key][i][j].clone()));
                    row
                })
                .collect();
            tables.push(table(p(caption), &heads, rows));
        }
    }
    let scores = value["scores"].as_array().cloned().unwrap_or_default();
    if meta["scores"] == json!(true) && !scores.is_empty() {
        let mut heads = vec![(p("fanRow"), "count")];
        heads.extend(titles.iter().map(|title| (title.clone(), "sig6")));
        let rows = scores
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let mut out = vec![json!(value["rows"][i].as_f64().unwrap_or(0.0) + 1.0)];
                out.extend(row.as_array().cloned().unwrap_or_default());
                out
            })
            .collect();
        tables.push(table(p("fanScores"), &heads, rows));
    }

    // The scree plot, and the loading and score plots of the first two factors.
    let xs: Vec<f64> = (1..=width).map(|c| c as f64).collect();
    let mut curves = vec![json!({
        "title": p("fanScree"),
        "xTitle": p("fanScreeAxis"),
        "yTitle": p("fanEigenvalue"),
        "series": [{ "name": p("fanEigenvalue"), "xs": xs, "ys": eigenvalues }],
        "marks": xs.iter().zip(eigenvalues).map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
        "fitY": true,
        "reference": total / width as f64,
        "referenceName": p(if covariance { "fanAverage" } else { "fanKaiser" }),
        "key": p("fanScreeKey"),
    })];
    let axis = |key: &str, c: usize| m(key, &[("k", num("count", c as f64))]);
    if k >= 2 && (0..width).all(|j| shown[j][0].is_number() && shown[j][1].is_number()) {
        let series: Vec<Value> =
            (0..width).map(|j| json!({ "name": names[j], "xs": [0.0, shown[j][0]], "ys": [0.0, shown[j][1]] })).collect();
        curves.push(json!({
            "title": p("fanLoadingTitle"),
            "xTitle": axis("fanLoadingAxis", 1),
            "yTitle": axis("fanLoadingAxis", 2),
            "series": series,
            "marks": (0..width).map(|j| json!([shown[j][0], shown[j][1]])).collect::<Vec<_>>(),
            "fitY": true,
            "reference": 0.0,
            "key": p("fanLoadingKey"),
        }));
        let marks: Vec<Value> =
            scores.iter().filter(|row| row[0].is_number() && row[1].is_number()).map(|row| json!([row[0], row[1]])).collect();
        if !marks.is_empty() {
            curves.push(json!({
                "title": p("fanScoreTitle"),
                "xTitle": axis("fanScoreAxis", 1),
                "yTitle": axis("fanScoreAxis", 2),
                "series": [],
                "marks": marks,
                "fitY": true,
                "reference": 0.0,
                "key": p("fanScoreKey"),
            }));
        }
    }

    let (plain, details) = factor_story(&meta, &value);
    let mut words = vec![("fanLoadingWord", "glossaryFanLoading"), ("fanCommunality", "glossaryFanCommunality")];
    if rotated {
        words.push(("fanRotationWord", "glossaryFanRotation"));
    }
    words.push(("fanScoreWord", "glossaryFanScore"));
    let result = json!({
        "kind": "test",
        "command": "stat.multivariate.factor",
        "plain": plain,
        "details": details,
        "decimals": 3,
        "tables": tables,
        "curves": curves,
        "readings": factor_readings(&meta, &value),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
