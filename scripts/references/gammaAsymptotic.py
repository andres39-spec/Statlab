"""
The coefficients of Temme's uniform asymptotic expansion of the regularized incomplete gamma
functions, which statlab-core's incomplete.rs uses where a is large and x is near a
(crates/statlab-core/src/temme.rs).

DLMF 8.12.3 and 8.12.4: Q(a, x) = ½ erfc(η √(a/2)) + R and P(a, x) = ½ erfc(−η √(a/2)) − R, with
λ = x/a, ½η² = λ − 1 − ln λ (η of the sign of λ − 1) and

    R ~ e^(−aη²/2) / √(2πa) · Σₖ cₖ(η) a^(−k)                                   (8.12.8)
    c₀(η) = 1/(λ − 1) − 1/η                                                       (8.12.9)
    cₖ(η) = (1/η) d/dη cₖ₋₁(η) + (−1)ᵏ gₖ/(λ − 1)                                 (8.12.10)

where gₖ are the coefficients of Stirling's series, Γ(z) ~ e^(−z) z^z √(2π/z) Σ gₖ z^(−k) (DLMF
5.11.3). Each cₖ is regular at η = 0, and this script writes the first 25 Taylor coefficients of
c₀ to c₂₄ in η, worked out in exact fractions: λ − 1 = μ as a series in η by Lagrange inversion of
η = μ √(2(μ − ln(1 + μ))/μ²), then the recursion, whose poles at η = 0 must cancel (checked). The
table agrees with the one SciPy generates for its gammainc (scipy/special/_precomp) to about
1e-15 of each row's largest coefficient for c₀ to c₂₂; SciPy's c₂₃ and c₂₄, worked out in floating
point, part from these exact ones by up to 2e-4 of theirs, which their weights a^(−23) and a^(−24)
leave far below a double's last digit for the shapes past 20 that use them.

The output is src/data/references/gamma-asymptotic.json. Run from the repository root:

    python3 scripts/references/gammaAsymptotic.py > src/data/references/gamma-asymptotic.json
"""
import json, sys
from fractions import Fraction as F

K, N = 25, 25
# c_k needs c_(k−1) to two more powers of η, so c_0 to N − 1 + 2(K − 1).
M = N + 2 * K + 2


def multiply(a, b, size):
    out = [F(0)] * size
    for i, x in enumerate(a[:size]):
        if x:
            for j, y in enumerate(b[:size - i]):
                out[i + j] += x * y
    return out


def inverse(a, size):
    """1/a for a power series with a[0] ≠ 0."""
    out = [F(0)] * size
    out[0] = 1 / a[0]
    for n in range(1, size):
        out[n] = -sum(a[i] * out[n - i] for i in range(1, min(n, len(a) - 1) + 1)) / a[0]
    return out


def square_root(a, size):
    """√a for a power series with a[0] = 1."""
    out = [F(0)] * size
    out[0] = F(1)
    for n in range(1, size):
        out[n] = (a[n] - sum(out[i] * out[n - i] for i in range(1, n))) / 2
    return out


# η/μ = √(2(μ − ln(1 + μ))/μ²) = √(Σⱼ 2(−1)ʲ μʲ/(j + 2)).
r = square_root([F(2 * (-1) ** j, j + 2) for j in range(M + 1)], M + 1)
# Lagrange inversion: μ = Σ mₙ ηⁿ with mₙ = (1/n) [w^(n−1)] (w/η(w))ⁿ = (1/n) [w^(n−1)] (1/r(w))ⁿ.
q = inverse(r, M + 1)
m = [F(0)] * (M + 2)
power = [F(1)] + [F(0)] * M
for n in range(1, M + 2):
    power = multiply(power, q, M + 1)
    m[n] = power[n - 1] / n
# μ = η u(η) with u = Σ m_(k+1) ηᵏ, so 1/μ = (1/η) v(η) with v = 1/u.
v = inverse([m[k + 1] for k in range(M + 1)], M + 1)
assert v[0] == 1

# Stirling's coefficients: ln Γ*(z) = Σ B₂ⱼ/(2j(2j − 1) z^(2j−1)), and gₖ the series of its exp.


def bernoulli(count):
    b = [F(0)] * (count + 1)
    b[0] = F(1)
    for n in range(1, count + 1):
        b[n] = -sum(F(comb(n + 1, k)) * b[k] for k in range(n)) / (n + 1)
    return b


def comb(n, k):
    out = 1
    for i in range(k):
        out = out * (n - i) // (i + 1)
    return out


B = bernoulli(2 * K + 2)
log_series = [F(0)] * (K + 1)
for j in range(1, K // 2 + 2):
    if 2 * j - 1 <= K:
        log_series[2 * j - 1] = B[2 * j] / (2 * j * (2 * j - 1))
g = [F(1)] + [F(0)] * K
term = [F(1)] + [F(0)] * K
for n in range(1, K + 1):
    term = [t / n for t in multiply(term, log_series, K + 1)]
    g = [a + b for a, b in zip(g, term)]
assert g[1] == F(1, 12) and g[2] == F(1, 288) and g[3] == F(-139, 51840), g[:4]

# c₀ = (1/η)(v − 1), regular: its ηʲ coefficient is v_(j+1).
c = [v[j + 1] for j in range(M)]
rows = [c[:N]]
for k in range(1, K):
    sign = (-1) ** k
    # (1/η) c′ has (1/η)·c₁ at η⁻¹; (−1)ᵏ gₖ/μ has (−1)ᵏ gₖ v₀ there; they must cancel.
    assert c[1] + sign * g[k] * v[0] == 0, k
    c = [(j + 2) * c[j + 2] + sign * g[k] * v[j + 1] for j in range(len(c) - 2)]
    rows.append(c[:N])

assert float(rows[0][0]) == -1 / 3 and abs(float(rows[1][0]) + 1 / 540) < 1e-18, (rows[0][0], rows[1][0])
json.dump({'K': K, 'N': N, 'd': [[float(x) for x in row] for row in rows]}, sys.stdout, indent=1)
sys.stdout.write('\n')
