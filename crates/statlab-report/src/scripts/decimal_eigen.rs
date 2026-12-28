//! The part the Show-code Python of the multivariate methods of P11 shares: the eigenvalues and
//! eigenvectors of a symmetric matrix by Jacobi's rotations on Python's own decimals at 50 digits,
//! so that the smallest eigenvalues, which NumPy's solver gives only to 10⁻¹⁶ of the largest,
//! keep their digits as the engine's do.

/// The imports and helpers, for a script that has imported `math` and `Fraction`.
pub const DECIMAL_EIGEN: &str = r#"
decimal.setcontext(decimal.Context(prec=50, Emin=-999999, Emax=999999))


def dec(q):
    """A fraction as a decimal of 50 digits."""
    return Decimal(q.numerator) / Decimal(q.denominator)


def to_float(v):
    """A fraction or decimal rounded once to the nearest double, or None past the largest."""
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def eigen(matrix):
    """The eigenvalues of a symmetric matrix of decimals, largest first, and their unit
    eigenvectors, by Jacobi's rotations."""
    k = len(matrix)
    a = [list(row) for row in matrix]
    v = [[Decimal(int(i == j)) for j in range(k)] for i in range(k)]
    for _ in range(60):
        size = sum(x * x for row in a for x in row)
        off = sum(a[i][j] * a[i][j] for i in range(k) for j in range(k) if i != j)
        if off <= size * Decimal("1e-90"):
            break
        for i in range(k):
            for j in range(i + 1, k):
                if a[i][j] == 0:
                    continue
                theta = (a[j][j] - a[i][i]) / (2 * a[i][j])
                t = 1 / (abs(theta) + (theta * theta + 1).sqrt())
                t = -t if theta < 0 else t
                c = 1 / (t * t + 1).sqrt()
                s = t * c
                for row in a:
                    row[i], row[j] = c * row[i] - s * row[j], s * row[i] + c * row[j]
                a[i], a[j] = [c * x - s * y for x, y in zip(a[i], a[j])], [s * x + c * y for x, y in zip(a[i], a[j])]
                a[i][j] = a[j][i] = Decimal(0)
                for row in v:
                    row[i], row[j] = c * row[i] - s * row[j], s * row[i] + c * row[j]
    order = sorted(range(k), key=lambda i: -a[i][i])
    return [a[i][i] for i in order], [[row[i] for row in v] for i in order]
"#;
