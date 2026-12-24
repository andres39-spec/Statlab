"""Reference values for the measurement agreement plot and the realistic tolerance parallelogram
(P5), by exact fractions and mpmath at 40 digits.

Measurement agreement plot (Stat › Dominant-Cause Tools › Measurement agreement plot; Keki and Adi
Bhote, World Class Quality, 2nd ed., AMACOM, 2000, the chapter on checking the measurement before
a dominant-cause search): each part's two readings turned onto the line of agreement, u = (x₁ + x₂)/√2
along it and v = (x₂ − x₁)/√2 across it. The band enclosing every point is Δp = √2·(range of the
averages) long and Δm = (range of the differences)/√2 wide; the band of ±3 standard deviations is
Δp = 6·√2·s_ā and Δm = 6·s_d/√2. σ_m = s_d/√2, σ_p = √(s_ā² − σ_m²/2) (0 when negative), σ_total =
√(σ_p² + σ_m²); the bias d̄ with the paired t test on n − 1 degrees of freedom and its interval.

Realistic tolerance parallelogram (Stat › Dominant-Cause Tools › Realistic tolerance parallelogram;
Bhote and Bhote, World Class Quality, the chapter on scatter plots and realistic tolerances; Juran's
Quality Handbook, 5th ed., 1999, on tolerances set through a regression): the least-squares line
y = b₀ + b₁x, s = √(SSE/(n − 2)), the band's half-width h = k·s, the largest residual in size, or
t(1 − α/2, n − 2)·s·√(1 + 1/n); with b₁ > 0 the tolerance runs from x̄ + (LSL + h − ȳ)/b₁ to
x̄ + (USL − h − ȳ)/b₁, the ends swapped for b₁ < 0.

Each number is worked from the data's exact binary values in fractions, square roots and
Student's t by mpmath. The Learn articles' worked examples: the extruded tubes
(measurement-agreement-plot.md: L = 0.523 mm, W = 0.042 mm, L/W = 12.3; measurement 0.0159 mm,
part to part 0.118 mm) and the nickel plating (realistic-tolerance-parallelogram.md: thickness =
2.054 + 2.944 × current density, s = 0.200 µm, R² = 0.982, the tolerance 2.22 to 3.17 A/dm² at
±3s and 2.13 to 3.27 A/dm² enclosing every point, the largest residual 0.32 µm).

The output is src/analyses/references/agreement-tolerance.json. Run from the repository root:

    python3 scripts/references/agreementTolerance.py > src/analyses/references/agreement-tolerance.json
"""
import json, random, sys
from fractions import Fraction
from mpmath import mp, mpf, sqrt, betainc, findroot

mp.dps = 40


def check(ok, what):
    if not ok:
        raise SystemExit(f'check failed: {what}')


def number(v):
    if v is None or isinstance(v, (bool, int, str)):
        return v
    if isinstance(v, list):
        return [number(x) for x in v]
    if isinstance(v, dict):
        return {key: number(x) for key, x in v.items()}
    return float(v)


def t_sf(t, nu):
    """P(T > t) for t ≥ 0."""
    t, nu = mpf(t), mpf(nu)
    return betainc(nu / 2, mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2


def t_isf(q, nu):
    """The t with P(T > t) = q < 1/2."""
    lo, hi = mpf(0), mpf(1)
    while t_sf(hi, nu) > q:
        hi *= 2
    for _ in range(200):
        mid = (lo + hi) / 2
        if t_sf(mid, nu) > q:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def mean(values):
    return sum(values, Fraction(0)) / len(values)


def sd(values):
    m = mean(values)
    return sqrt(mpf(sum(((v - m) ** 2 for v in values), Fraction(0)) / (len(values) - 1)))


cases = []


def agreement(name, first, second, band='range', level=0.95, guide=6):
    a = [Fraction(x) for x in first]
    b = [Fraction(x) for x in second]
    n = len(a)
    r2 = sqrt(2)
    av = [(x + y) / 2 for x, y in zip(a, b)]
    df_ = [y - x for x, y in zip(a, b)]
    range_p = r2 * mpf(max(av) - min(av))
    range_m = mpf(max(df_) - min(df_)) / r2
    s_a, s_d = sd(av), sd(df_)
    sd_p, sd_m = 6 * r2 * s_a, 6 * s_d / r2
    ratio = lambda p, m: p / m if m > 0 else None
    bias = mean(df_)
    if band == 'range':
        dp, dm, ch = range_p, range_m, ratio(range_p, range_m)
        corners = (r2 * mpf(min(av)), r2 * mpf(max(av)), mpf(min(df_)) / r2, mpf(max(df_)) / r2)
    else:
        u, v = r2 * mpf(mean(av)), mpf(bias) / r2
        dp, dm, ch = sd_p, sd_m, ratio(sd_p, sd_m)
        corners = (u - sd_p / 2, u + sd_p / 2, v - sd_m / 2, v + sd_m / 2)
    sigma_m = s_d / r2
    sigma_p = sqrt(max(mpf(0), s_a ** 2 - sigma_m ** 2 / 2))
    sigma_t = sqrt(sigma_p ** 2 + sigma_m ** 2)
    nu = n - 1
    se = s_d / sqrt(n)
    t = mpf(bias) / se if se > 0 else None
    p = 2 * t_sf(abs(t), nu) if t is not None else None
    half = t_isf((1 - mpf(level)) / 2, nu) * se if se > 0 else None
    out = dict(n=n, meanFirst=mean(a), meanSecond=mean(b), averageLow=min(av), averageHigh=max(av),
               differenceLow=min(df_), differenceHigh=max(df_), rangeP=range_p, rangeM=range_m,
               rangeRatio=ratio(range_p, range_m), sdP=sd_p, sdM=sd_m, sdRatio=ratio(sd_p, sd_m), band=band,
               deltaP=dp, deltaM=dm, ratio=ch, guide=guide, passes=(ch >= guide) if ch is not None else dp > 0,
               uLow=corners[0], uHigh=corners[1], vLow=corners[2], vHigh=corners[3],
               sigmaM=sigma_m, sigmaP=sigma_p, sigmaTotal=sigma_t, shareM=sigma_m / sigma_t if sigma_t > 0 else None,
               bias=bias, sdDifference=s_d, se=se, df=nu, t=t, p=p, level=level,
               biasLower=mpf(bias) - half if half is not None else None, biasUpper=mpf(bias) + half if half is not None else None)
    inp = dict(first=first, second=second, band=band, level=level, guide=guide)
    cases.append(dict(name=name, command='agreement', input=inp, output=number(out)))
    return out


def parallelogram(name, x, y, lsl=None, usl=None, band='sigma', k=3, level=0.95):
    X = [Fraction(v) for v in x]
    Y = [Fraction(v) for v in y]
    n = len(X)
    mx, my = mean(X), mean(Y)
    sxx = sum(((v - mx) ** 2 for v in X), Fraction(0))
    sxy = sum(((u - mx) * (v - my) for u, v in zip(X, Y)), Fraction(0))
    syy = sum(((v - my) ** 2 for v in Y), Fraction(0))
    b = sxy / sxx
    a = my - b * mx
    res = [v - (a + b * u) for u, v in zip(X, Y)]
    sse = sum((r * r for r in res), Fraction(0))
    nu = n - 2
    s = sqrt(mpf(sse) / nu)
    maxres = max(abs(r) for r in res)
    se_b = s / sqrt(mpf(sxx))
    t_b = mpf(b) / se_b if se_b > 0 else None
    if band == 'sigma':
        h, mult = k * s, k
    elif band == 'enclose':
        h, mult = mpf(maxres), None
    else:
        mult = t_isf((1 - mpf(level)) / 2, nu) * sqrt(1 + mpf(1) / n)
        h = mult * s
    low = high = low_from = high_from = None
    at = lambda limit, toward: mpf(mx) + (mpf(Fraction(limit) - my) + toward) / mpf(b)
    if b == 0:
        fits = (lsl is None or my - h >= lsl) and (usl is None or my + h <= usl)
    else:
        fl = at(lsl, h) if lsl is not None else None
        fu = at(usl, -h) if usl is not None else None
        if b > 0:
            low, low_from, high, high_from = fl, ('lsl' if fl is not None else None), fu, ('usl' if fu is not None else None)
        else:
            low, low_from, high, high_from = fu, ('usl' if fu is not None else None), fl, ('lsl' if fl is not None else None)
        fits = low <= high if low is not None and high is not None else True
    out = dict(n=n, xMean=mx, yMean=my, xMin=min(X), xMax=max(X), slope=b, intercept=a, s=s,
               rSq=1 - mpf(sse) / mpf(syy) if syy > 0 else None, seSlope=se_b, tSlope=t_b,
               pSlope=2 * t_sf(abs(t_b), nu) if t_b is not None else None, df=nu, maxResidual=maxres, band=band,
               half=h, multiplier=mult, lsl=lsl, usl=usl, low=low, high=high, lowFrom=low_from, highFrom=high_from,
               fits=fits, bandShare=2 * h / (usl - lsl) if lsl is not None and usl is not None else None)
    inp = dict(x=x, y=y, lsl=lsl, usl=usl, band=band, k=k, level=level)
    cases.append(dict(name=name, command='parallelogram', input=inp, output=number(out)))
    return out


def main():
    r1 = [3.03, 2.89, 3.15, 2.86, 3.07, 2.98, 3.20, 2.88, 3.06, 3.10, 2.96, 3.18, 2.85, 3.02, 3.09]
    r2 = [3.01, 2.92, 3.17, 2.83, 3.09, 2.97, 3.23, 2.86, 3.03, 3.12, 2.97, 3.17, 2.87, 3.00, 3.11]
    tubes = agreement('The extruded tubes (the Learn article)', r1, r2)
    check(round(float(tubes['rangeP']), 3) == 0.523 and round(float(tubes['rangeM']), 3) == 0.042, 'L and W')
    check(round(float(tubes['rangeRatio']), 1) == 12.3, 'L/W')
    check(round(float(tubes['sigmaM']), 4) == 0.0159 and round(float(tubes['sigmaP']), 3) == 0.118, 'sigmas')
    check(round(float(tubes['bias']), 3) == 0.002, 'bias')
    agreement('The tubes by standard deviations', r1, r2, band='sd')
    agreement('The tubes at 99%, a guide of 10', r1, r2, level=0.99, guide=10)
    rng = random.Random(11)
    parts = [rng.gauss(25, 0.01) for _ in range(30)]
    m1 = [round(p + rng.gauss(0, 0.0008), 4) for p in parts]
    m2 = [round(p + 0.0004 + rng.gauss(0, 0.0008), 4) for p in parts]
    agreement('Thirty shafts, a small bias', m1, m2)
    poor = [round(p + rng.gauss(0, 0.004), 3) for p in parts]
    agreement('A poor gauge', m1, poor, band='sd')
    agreement('Perfect agreement', [1.5, 2.5, 3.25, 4.0], [1.5, 2.5, 3.25, 4.0])
    agreement('A billion off', [1e9 + v for v in r1], [1e9 + v for v in r2])
    agreement('Readings near 1e-150', [v * 1e-150 for v in r1], [v * 1e-150 for v in r2], band='sd')
    agreement('Readings near 1e120', [v * 1e120 for v in r1], [v * 1e120 for v in r2])

    cd = [1.9, 2.0, 2.1, 2.2, 2.3, 2.4, 2.5, 2.6, 2.7, 2.8, 2.9, 3.0, 3.1, 3.3, 3.5]
    th = [7.8, 7.7, 8.3, 8.8, 8.7, 8.8, 9.6, 9.7, 9.9, 10.5, 10.5, 11.0, 10.9, 12.0, 12.3]
    plating = parallelogram('The nickel plating (the Learn article)', cd, th, lsl=8, usl=12)
    check(round(float(plating['intercept']), 3) == 2.054 and round(float(plating['slope']), 3) == 2.944, 'line')
    check(round(float(plating['s']), 3) == 0.200 and round(float(plating['rSq']), 3) == 0.982, 's and R²')
    check(round(float(plating['low']), 2) == 2.22 and round(float(plating['high']), 2) == 3.17, '±3s tolerance')
    enclose = parallelogram('The plating, the band enclosing every point', cd, th, lsl=8, usl=12, band='enclose')
    check(round(float(enclose['maxResidual']), 2) == 0.32, 'largest residual')
    check(round(float(enclose['low']), 2) == 2.13 and round(float(enclose['high']), 2) == 3.27, 'enclosing tolerance')
    parallelogram('The plating, a 95% prediction interval', cd, th, lsl=8, usl=12, band='prediction')
    parallelogram('The plating, a 99% prediction interval, the lower limit only', cd, th, lsl=8, band='prediction', level=0.99)
    parallelogram('The plating, 2s, the upper limit only', cd, th, usl=12, k=2)
    # A falling line: a spindle that runs warmer turns thinner shafts.
    temp = [round(rng.uniform(20, 40), 1) for _ in range(25)]
    dia = [round(25.02 - 0.0012 * (t - 20) + rng.gauss(0, 0.002), 4) for t in temp]
    parallelogram('A falling line', temp, dia, lsl=24.98, usl=25.02)
    parallelogram('A falling line, enclosing every point', temp, dia, lsl=24.98, usl=25.02, band='enclose')
    parallelogram('A band wider than the specification', cd, th, lsl=9.8, usl=10.4)
    parallelogram('A flat line inside the specification', [1, 2, 3, 4, 5], [5.1, 4.9, 5.0, 4.9, 5.1], lsl=4, usl=6)
    parallelogram('A flat line outside the specification', [1, 2, 3, 4, 5], [5.1, 4.9, 5.0, 4.9, 5.1], lsl=4.95, usl=6)
    parallelogram('An exact line', [1, 2, 3, 4], [2, 4, 6, 8], lsl=3, usl=7)
    parallelogram('A billion off', [1e9 + v for v in cd], [1e9 + v for v in th], lsl=1e9 + 8, usl=1e9 + 12)
    parallelogram('Values near 1e-150', [v * 1e-150 for v in cd], [v * 1e-150 for v in th], lsl=8e-150, usl=12e-150)
    parallelogram('Values near 1e100', [v * 1e100 for v in cd], [v * 1e100 for v in th], lsl=8e100, usl=12e100, band='prediction')

    json.dump({'source': 'scripts/references/agreementTolerance.py (exact fractions and mpmath at 40 digits)', 'cases': cases},
              sys.stdout, indent=1, ensure_ascii=False)
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
