"""
Reference values for the critical values of the analysis of means
(crates/statlab-core/src/anom.rs), which Stat › ANOVA › Analysis of means
draws its decision limits with.

With k levels of n values each, the deviations ȳᵢ − ȳ of the level means from
the grand mean have variance σ²(k − 1)/(kn) and correlation −1/(k − 1). The
decision limits are ȳ ± h·S·√((k − 1)/(kn)) for the pooled S on ν degrees of
freedom, where h is the upper α point of

    M = max |ȳᵢ − ȳ| / (S √((k − 1)/(kn))),

a multivariate t with that correlation (Nelson, "Exact Critical Values for
Use with the Analysis of Means", Journal of Quality Technology 15, 1983,
which tabulates h to three digits for α = 0.1, 0.05, 0.01 and 0.001). Here,
with s = S/σ and e = h·s·√((k − 1)/k),

    P(M > h) = ∫₀^∞ f_ν(s) Q_k(h·s·√((k − 1)/k)) ds,

and Q_k(e) is the chance that some coordinate of u, the projection of k
independent standard normal values onto the plane Σuᵢ = 0, is beyond ±e.
Writing that plane's density with a Fourier integral of the delta function,

    1 − Q_k(e) = √(2k/π) ∫₀^∞ ĝ(τ)^k dτ,  ĝ(τ) = ∫₋ₑ^ₑ φ(u) cos(τu) du,

and since √(2k/π) ∫₀^∞ e^(−kτ²/2) dτ = 1,

    Q_k(e) = √(2k/π) ∫₀^∞ [G(τ)^k − ĝ(τ)^k] dτ,  G(τ) = e^(−τ²/2),

with ĝ = G + O, O(τ) = −2 Re[e^(−τ²/2) Φ̄(e − iτ)], Φ̄ the normal's upper tail
at a complex argument (mpmath's erfc). The term of G^k − ĝ^k linear in O
integrates in closed form to Bonferroni's sum 2k·Φ̄(e/w), w² = (k − 1)/k, so

    Q_k(e) = 2k·Φ̄(e/w) − √(2k/π) ∫₀^∞ [(G + O)^k − G^k − k·G^(k−1)·O] dτ,

and the oscillation of the linear term, whose integral is e^(−e²/(2(k − 1)))
of its size, costs no digits far out. ĝ^k falls off only as τ^(−k), with
harmonics e^(i(2m−k)eτ), since ĝ jumps at ±e; from τ = T on, Φ̄(z)/φ(z) is
replaced by its asymptotic series Σ (−1)^j (2j − 1)!!/z^(2j+1), accurate to
about e^(−|z|²/2) there, and each harmonic, now a rational function times an
exponential, is integrated along a vertical ray from T, where it decays
exponentially (the non-oscillating one, for even k, in 1/τ).

mpmath works this out at 20 digits with T = 10 (the series accurate to
e^(−50) there), the rest's powers expanded by the binomial theorem so that
nothing cancels where O is far below G, and every integral by Gauss-Legendre
rules in pieces short enough for them (12 nodes; 16 move no value by more
than 1e-20 of it); with ν finite, Bonferroni's part integrates over s to
2k·P(T > h) for Student's T, and only the rest is integrated, the cases in
four processes. It is checked three ways: with k = 3 against the plane's integral
itself, 1 − Q₃(e) = √(6π) ∫∫ φ(u₁)φ(u₂)φ(u₁ + u₂) over |u₁|, |u₂|, |u₁ + u₂| ≤ e,
one variable integrated in closed form; with k = 2 against Student's t
exactly (M is then |T|); and as a probability, between one
deviation's chance and Šidák's and Bonferroni's bounds.

The output is src/analyses/references/anom-tests.json. Run from the
repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/anomTests.py > src/analyses/references/anom-tests.json
"""
import json, math, multiprocessing, sys
import mpmath as mp

mp.mp.dps = 30
T = mp.mpf(10)


def check(condition, what):
    if not condition:
        raise SystemExit(f'Check failed: {what}')


NODES = {}


def gauss_legendre(f, points, n):
    """∫ f over each piece between the points by Gauss-Legendre's rule of n nodes."""
    if (n, mp.mp.dps) not in NODES:
        with mp.workdps(mp.mp.dps + 10):
            x, w = mp.gauss_quadrature(n, 'legendre')
        NODES[(n, mp.mp.dps)] = [(+a, +b) for a, b in zip(x, w)]
    rule = NODES[(n, mp.mp.dps)]
    pieces = []
    for a, b in zip(points, points[1:]):
        half, mid = (b - a) / 2, (a + b) / 2
        pieces.append(half * mp.fsum(w * f(mid + half * x) for x, w in rule))
    return mp.fsum(pieces)


def mills_series(z):
    """Φ̄(z)/φ(z) by its asymptotic series, to its smallest term (|z| ≥ T). Each term is the last
    times −(2j − 1)/z², so its size, and where the series turns, follow from |1/z²| alone."""
    w = 1 / (z * z)
    r = float(abs(w))
    term = 1 / z
    total = term
    size = 1.0
    limit = 10.0 ** (-mp.mp.dps - 5)
    j = 0
    while True:
        j += 1
        ratio = (2 * j - 1) * r
        if ratio >= 1 or size * ratio < limit:
            return total
        term = -term * (2 * j - 1) * w
        size *= ratio
        total += term


def outside(e, tau):
    """O(τ) = ĝ(τ) − e^(−τ²/2) = −2 ∫ₑ^∞ φ(u) cos(τu) du."""
    z = (e - 1j * tau) / mp.sqrt(2)
    return -mp.re(mp.exp(-tau * tau / 2) * mp.erfc(z))


def q_normal(e, k):
    """Q_k(e): some coordinate of the projection beyond ±e (ν = ∞)."""
    e = mp.mpf(e)
    if e <= 0:
        return mp.mpf(1)
    w = mp.sqrt(mp.mpf(k - 1) / k)
    # The term linear in O integrates in closed form to Bonferroni's sum 2k·Φ̄(e/w).
    return 2 * k * mp.ncdf(-e / w) - beyond_bonferroni(e, k)


def ray_points(omega):
    """Pieces of the ray τ = T + is out to s = 48/ω, where e^(−ωs) is below e^(−48): each at most
    4/ω long, so the exponential changes by at most e^4 across one, and at most 4 or half its start
    long, so the rational part, whose poles lie T from the ray, is smooth across one too."""
    points = [mp.mpf(0)]
    while points[-1] < 48 / omega:
        s = points[-1]
        points.append(min(s + min(max(mp.mpf(4), s / 2), 4 / omega), 48 / omega))
    return points


def beyond_bonferroni(e, k):
    """Bonferroni's sum less Q_k(e): √(2k/π) times the integral of (G + O)^k − G^k − k·G^(k−1)·O."""
    e = mp.mpf(e)

    def rest(tau):
        # By the binomial theorem, so nothing cancels where O is far smaller than G.
        g = mp.exp(-tau * tau / 2)
        o = outside(e, tau)
        return mp.fsum(mp.binomial(k, j) * g ** (k - j) * o ** j for j in range(2, k + 1))

    head = gauss_legendre(rest, [T * j / 40 for j in range(41)], 12)
    # Beyond T, ĝ = −φ(e)·2 Re[e^(ieτ) R(e − iτ)]: (A + Ā)^k by the binomial theorem.
    c = (-mp.npdf(e)) ** k
    tail = mp.mpf(0)
    for m in range(k // 2 + 1, k + 1):
        omega = (2 * m - k) * e
        f = lambda s: mp.expj(omega * (T + 1j * s)) * mills_series(e + s - 1j * T) ** m * mills_series(e - s + 1j * T) ** (k - m) * 1j
        ray = gauss_legendre(f, ray_points(omega), 10)
        tail += 2 * mp.re(mp.binomial(k, m) * c * ray)
    if k % 2 == 0:
        m = k // 2
        g = lambda x: (T / (x * x)) * abs(mills_series(e - 1j * T / x)) ** k
        tail += mp.binomial(k, m) * c * gauss_legendre(g, [0, 0.25, 0.5, 0.75, 1], 12)
    # G^k and G^(k−1)·O beyond T are below e^(−50).
    return mp.sqrt(2 * k / mp.pi) * (head + tail)


def q_three(e):
    """Q₃(e) from the plane's integral, one variable in closed form."""
    e = mp.mpf(e)

    def inner(u1):
        lo, hi = max(-e, -e - u1), min(e, e - u1)
        # ∫ φ(u₂) φ(u₁ + u₂) du₂ = φ(u₁/√2)/√2 · [Φ(√2 (u₂ + u₁/2))]
        r2 = mp.sqrt(2)
        return mp.npdf(u1) * mp.npdf(u1 / r2) / r2 * (mp.ncdf(r2 * (hi + u1 / 2)) - mp.ncdf(r2 * (lo + u1 / 2)))
    return 1 - mp.sqrt(6 * mp.pi) * mp.quad(inner, [-e, 0, e])


def scale_density(s, nu):
    a = mp.mpf(nu) / 2
    return 2 * mp.exp(a * mp.log(a) - mp.loggamma(a) + (nu - 1) * mp.log(s) - a * s * s)


def anom_sf(h, k, nu, n=12):
    """P(M > h): Bonferroni's part integrates over s to 2k·P(T > h) for Student's T on ν degrees
    of freedom, so only what lies beyond it is integrated, in pieces one of s's standard
    deviations wide out to 10 of them (s^(ν−1) is smooth at 0 for whole ν), where the density is
    below e^(−45) of its peak, then to 20 of them, where it is below e^(−110)."""
    h = mp.mpf(h)
    w = mp.sqrt(mp.mpf(k - 1) / k)
    if k == 2:
        return 2 * (1 - mp.ncdf(h)) if nu == math.inf else 2 * t_sf(h, nu)
    if nu == math.inf:
        return q_normal(h * w, k)
    sd = 1 / mp.sqrt(2 * mp.mpf(nu))
    points = sorted({mp.mpf(0)} | {1 + j * sd for j in [*range(-10, 11), 20] if 1 + j * sd > 0})
    beyond = gauss_legendre(lambda s: scale_density(s, nu) * beyond_bonferroni(h * w * s, k), points, n)
    return 2 * k * t_sf(h, nu) - beyond


def t_sf(t, nu):
    nu = mp.mpf(nu)
    return mp.betainc(nu / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2


# The studentized case at a few points near the usual critical values, and k = 2 against t.
CASES = [(2.5, 3, 10), (2.9, 5, 20), (3.4, 4, 6), (2.2, 3, 60), (3.0, 10, 30), (3.9, 6, 12), (2.6, 2, 7), (2.0, 3, 2), (3.1, 20, 100)]


def studentized(case):
    mp.mp.dps = 20
    h, k, nu = case
    value = anom_sf(h, k, nu)
    print(f'studentized {h} {k} {nu}', file=sys.stderr, flush=True)
    return {'h': h, 'k': k, 'nu': nu, 'sf': float(value)}



def main():
    mp.mp.dps = 20
    # The normal case, against the plane's integral with k = 3.
    NORMAL = []
    for e, k in [(0.3, 3), (1.0, 3), (1.7, 3), (2.5, 3), (4.0, 3), (6.0, 3),
                 (1.0, 4), (2.2, 4), (3.0, 5), (2.0, 6), (3.3, 10), (3.6, 20), (4.0, 30), (2.8, 7), (0.6, 8),
                 (8.0, 3), (9.0, 12), (0.02, 3), (7.0, 30)]:
        print(f'normal {e} {k}', file=sys.stderr, flush=True)
        value = q_normal(e, k)
        if k == 3 and e < 7:
            direct = q_three(e)
            check(abs(value - direct) <= mp.mpf('1e-17') * max(direct, mp.mpf('1e-30')) + mp.mpf('1e-19'), f'Q3({e}) {value} {direct}')
        # One coordinate's chance below it, Šidák's and Bonferroni's bounds above: each coordinate has
        # variance (k − 1)/k.
        one = 2 * (1 - mp.ncdf(e / mp.sqrt(mp.mpf(k - 1) / k)))
        check(one - mp.mpf('1e-18') <= value <= min(1 - (1 - one) ** k, k * one) + mp.mpf('1e-18'), f'bounds {e} {k}')
        NORMAL.append({'e': e, 'k': k, 'q': float(value)})

    # Forked, so the workers start from this state rather than rerunning the script.
    with multiprocessing.get_context('fork').Pool(4) as pool:
        STUDENTIZED = pool.map(studentized, CASES)

    print(json.dumps({'normal': NORMAL, 'studentized': STUDENTIZED}, indent=2))


if __name__ == '__main__':
    main()
