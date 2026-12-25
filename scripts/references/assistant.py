"""Reference values for the Assistant's report cards (P10), worked out by mpmath at 40 digits.

A report card runs StatLab's own commands on the data behind a result and weighs what they give.
Those commands have reference files of their own; this script works out again, from the data alone,
the numbers a card quotes and the verdict each one earns, so the checks' own arithmetic (which
standard deviation the power is taken at, how a p-value is shared among the tests a check makes,
a row's distance and pull) is held to something other than itself:

- the power of the 1-sample and 2-sample t tests at the difference that matters, by integrating the
  noncentral t over the scale's chi density, with unequal samples taken at their harmonic mean and
  the 2-sample spread at sqrt((s1^2 + s2^2)/2), and the fewest values that reach 80%, by search;
- Grubbs' test of each sample (the exact bound from Student's t), its least p-value times the
  number of samples (Bonferroni);
- the Anderson-Darling p-value (D'Agostino and Stephens, Goodness-of-Fit Techniques, 1986, table
  4.9) and Levene's test in Brown and Forsythe's form;
- the exact runs test about the mean (Bradley, 1968), counted in Python's integers, and the points
  past an individuals chart's limits, 2.66 average moving ranges (3/(2/sqrt(pi))) either side;
- a regression's furthest row by its externally studentized residual (Cook and Weisberg, Residuals
  and Influence in Regression, 1982, section 2.2.2), here by leaving the row out and predicting it
  from a line fitted to the rest, times n; and Cook's distance, here by its definition, the shift of
  every fit when the row is left out over p s^2;
- the test of a bend (the square's extra sum of squares), Spearman's correlation of the residuals'
  sizes with the fits, and the residuals' first autocorrelation;
- the margin 1.96/sqrt(2(n - 1)) of a standard deviation.

The data are seeded sets built so that each check passes on one and fails on another. The output is
src/analyses/references/assistant.json: each case's area, the engine's input, and the checks
expected, a number or a word for each. Run from the repository root:

    python3 scripts/references/assistant.py > src/analyses/references/assistant.json
"""
import json
import random
from fractions import Fraction as F
from math import comb

import mpmath as mpm

mpm.mp.dps = 40
RARE = mpm.mpf(1) / 100


def exact(values):
    """The values as the doubles they are."""
    return [mpm.mpf(F(v).numerator) / F(v).denominator for v in values]


def mean(x):
    return mpm.fsum(x) / len(x)


def sd(x):
    m = mean(x)
    return mpm.sqrt(mpm.fsum((v - m) ** 2 for v in x) / (len(x) - 1))


def t_tail(t, df):
    """P(T > t), t >= 0."""
    return mpm.betainc(mpm.mpf(df) / 2, mpm.mpf(1) / 2, 0, df / (df + t * t), regularized=True) / 2


def f_tail(f, a, b):
    return mpm.betainc(mpm.mpf(b) / 2, mpm.mpf(a) / 2, 0, b / (b + a * f), regularized=True)


def t_critical(alpha, df):
    return mpm.findroot(lambda t: t_tail(t, df) - mpm.mpf(alpha) / 2, (1, 3), solver="anderson", tol=mpm.mpf(10) ** -(mpm.mp.dps + 5))


@mpm.workdps(25)
def t_power(delta, df, alpha):
    """The two-sided t test's power at noncentrality delta: the normal over s = sqrt(chi2/df)."""
    crit = t_critical(alpha, df)
    log_c = mpm.log(2) + mpm.mpf(df) / 2 * mpm.log(mpm.mpf(df) / 2) - mpm.loggamma(mpm.mpf(df) / 2)

    def density(s):
        return mpm.exp(log_c + (df - 1) * mpm.log(s) - df * s * s / 2)

    def inside(s):
        return density(s) * (mpm.ncdf(crit * s - delta) - mpm.ncdf(-crit * s - delta))

    width = 1 / mpm.sqrt(2 * mpm.mpf(df))
    ends = [mpm.mpf(10) ** -12] + [1 + k * width for k in range(-12, 13, 3) if 1 + k * width > 0.01]
    return 1 - mpm.quad(inside, ends)


def grubbs(x):
    n, m, s = len(x), mean(x), sd(x)
    row = max(range(n), key=lambda i: abs(x[i] - m))
    g = abs(x[row] - m) / s
    left = mpm.mpf(n - 1) ** 2 - n * g * g
    if left <= 0:
        return mpm.mpf(0), row
    return min(mpm.mpf(1), 2 * n * t_tail(g * mpm.sqrt(n * (n - 2) / left), n - 2)), row


def shape(x):
    """The Anderson-Darling p-value, 0 where the published curve gives only a bound."""
    n, m, s = len(x), mean(x), sd(x)
    z = [(v - m) / s for v in sorted(x)]
    a2 = -n - mpm.fsum((2 * i + 1) * (mpm.log(mpm.ncdf(z[i])) + mpm.log(mpm.ncdf(-z[n - 1 - i]))) for i in range(n)) / n
    a = a2 * (1 + mpm.mpf("0.75") / n + mpm.mpf("2.25") / n**2)
    q = lambda c, b, d: mpm.exp(mpm.mpf(c) + mpm.mpf(b) * a + mpm.mpf(d) * a * a)
    if a >= mpm.mpf("0.6"):
        p = q("1.2937", "-5.709", "0.0186") if a < 10 else mpm.mpf(0)
    elif a > mpm.mpf("0.34"):
        p = q("0.9177", "-4.279", "-1.38")
    elif a > mpm.mpf("0.2"):
        p = 1 - q("-8.318", "42.796", "-59.938")
    else:
        p = 1 - q("-13.436", "101.14", "-223.73")
    return mpm.mpf(0) if p < mpm.mpf("0.005") else min(p, mpm.mpf(1))


def runs(x):
    """The exact two-sided p-value of the number of runs about the mean, every arrangement counted."""
    m = mean(x)
    signs = [v > m for v in x]
    a, n = sum(signs), len(x)
    b = n - a
    seen = 1 + sum(p != q for p, q in zip(signs, signs[1:]))

    def ways(r):
        s = r // 2
        if r % 2 == 0:
            return 2 * comb(a - 1, s - 1) * comb(b - 1, s - 1)
        return comb(a - 1, s) * comb(b - 1, s - 1) + comb(a - 1, s - 1) * comb(b - 1, s)

    far = abs(seen - (F(2 * a * b, n) + 1))
    total = sum(ways(r) for r in range(2, n + 1) if abs(r - (F(2 * a * b, n) + 1)) >= far)
    return mpm.mpf(total) / comb(n, a)


def moving(x):
    return [abs(p - q) for p, q in zip(x, x[1:])]


def past_individuals(x):
    """The points past the individuals chart's limits."""
    m, sigma = mean(x), mean(moving(x)) * mpm.sqrt(mpm.pi) / 2
    return [i for i, v in enumerate(x) if abs(v - m) > 3 * sigma]


def past_ranges(x):
    """The points whose moving range passes its limit, (1 + 3 d3/d2) MRbar."""
    d2 = 2 / mpm.sqrt(mpm.pi)
    d3 = mpm.sqrt(2 - 4 / mpm.pi)
    return [i + 1 for i, r in enumerate(moving(x)) if r > (1 + 3 * d3 / d2) * mean(moving(x))]


def memory(x):
    m = mean(x)
    return mpm.fsum((p - m) * (q - m) for p, q in zip(x, x[1:])) / mpm.fsum((v - m) ** 2 for v in x)


def allowed(points):
    return 1 + points // 50


def solve(columns, y):
    """Least squares by the normal equations at 40 digits: the coefficients."""
    k = len(columns)
    a = mpm.matrix(k, k)
    b = mpm.matrix(k, 1)
    for i in range(k):
        b[i] = mpm.fsum(u * v for u, v in zip(columns[i], y))
        for j in range(k):
            a[i, j] = mpm.fsum(u * v for u, v in zip(columns[i], columns[j]))
    return mpm.lu_solve(a, b)


def fitted(columns, coefficients):
    return [mpm.fsum(c[i] * coefficients[j] for j, c in enumerate(columns)) for i in range(len(columns[0]))]


def ranks(x):
    order = sorted(x)
    return [mpm.mpf(order.index(v) + 1 + order.index(v) + order.count(v)) / 2 for v in x]


def correlation(x, y):
    mx, my = mean(x), mean(y)
    top = mpm.fsum((a - mx) * (b - my) for a, b in zip(x, y))
    return top / mpm.sqrt(mpm.fsum((a - mx) ** 2 for a in x) * mpm.fsum((b - my) ** 2 for b in y))


# ---- The checks, from the data alone --------------------------------------------------------


def check(id, verdict, case, **numbers):
    return {"id": id, "verdict": verdict, "case": case, **{k: v if v is None or isinstance(v, (int, str)) else float(v) for k, v in numbers.items()}}


def unusual(samples):
    tested = [(grubbs(x), i) for i, x in enumerate(samples)]
    (p, row), sample = min(tested, key=lambda each: each[0][0])
    p = min(mpm.mpf(1), p * len(tested))
    return check("unusual", *(("caution", "unusual") if p < RARE else ("good", "nothingUnusual")), sample=sample, p=p)


def shape_of_means(samples):
    small = [(i, x) for i, x in enumerate(samples) if len(x) < 30]
    least = min(map(len, samples))
    if not small:
        return check("shape", "good", "large", n=least)
    found = [(shape(x), i) for i, x in small if len(x) >= 8]
    if not found:
        return check("shape", "none", "tooFew", n=least)
    p, sample = min(found, key=lambda each: each[0])
    p = min(mpm.mpf(1), p * len(found))
    return check("shape", *(("caution", "skewed") if p < RARE else ("good", "ordinary")), n=least, sample=sample, p=p)


def order(samples):
    points = sum(map(len, samples))
    out = sum(len(past_individuals(x)) for x in samples)
    p = min(mpm.mpf(1), min(runs(x) for x in samples) * len(samples))
    found = ("caution", "outside") if out > allowed(points) else ("caution", "drift") if p < RARE else ("good", "steady")
    return check("order", *found, outside=out, points=points, runsP=p)


def amount(n, power, found, size, difference):
    if power >= 0.8:
        verdict = ("good", "power")
    elif found:
        verdict = ("good", "found")
    else:
        verdict = ("stop", "blind") if power < 0.5 else ("caution", "weak")
    return check("amount", *verdict, n=n, difference=difference, power=power, needed=None if power >= 0.8 else size)


def fewest(power):
    """The fewest values that reach 80%, by doubling and halving: the power rises with n."""
    low, high = 1, 2
    while power(high) < 0.8:
        low, high = high, 2 * high
    while high - low > 1:
        middle = (low + high) // 2
        low, high = (low, middle) if power(middle) >= 0.8 else (middle, high)
    return high


# ---- The engine's inputs --------------------------------------------------------------------


def common():
    return {
        "outliers": {"command": "stat.basic.outlier", "input": {"alternative": "either", "columns": [None], "method": "grubbs"}},
        "shape": {"command": "stat.basic.normality", "input": {"test": "ad", "values": None}},
        "runs": {"command": "stat.nonparametrics.runs", "input": {"above": None, "samples": [None]}},
        "chart": {
            "command": "stat.control-charts.individuals.i-mr",
            "input": {
                "chart": "i-mr",
                "charts": [{"name": "values", "stages": [0], "values": None}],
                "historical": {"mean": [None], "sigma": [None]},
                "sigma": "pooled",
                "tests": [[1, 3]],
            },
        },
    }


def power_section(command, extra=None):
    settings = {"alpha": 0.05, "alternative": "not-equal", "effects": None, "powers": None, "sigma": None, "sizes": None}
    return {"command": command, "input": {**settings, **(extra or {})}}


def one_t(label, values, target, difference):
    x = exact(values)
    n, m, s = len(x), mean(x), sd(x)
    t = (m - F(target).numerator / mpm.mpf(F(target).denominator)) / s * mpm.sqrt(n)
    p = 2 * t_tail(abs(t), n - 1)
    power = lambda k: t_power(difference / s * mpm.sqrt(k), k - 1, 0.05)
    here = power(n)
    checks = [
        amount(n, here, p < 0.05, None if here >= 0.8 else fewest(power), difference),
        unusual([x]),
        shape_of_means([x]),
        order([x]),
        check("direction", "good", "bothWays", p=p),
    ]
    sections = common()
    sections["analysis"] = {
        "command": "stat.basic.one-t",
        "input": {"alternative": "not-equal", "hypothesized": target, "level": 0.95, "samples": [{"values": values}]},
    }
    sections["power"] = power_section("stat.power.one-t")
    options = {"alternative": "not-equal", "alpha": 0.05, "difference": difference, "inOrder": True}
    return case(label, "assistant.tests", "stat.basic.one-t", options, [values], sections, checks)


def two_t(label, first, second, difference, in_order):
    x, y = exact(first), exact(second)
    a, b = len(x), len(y)
    va, vb = sd(x) ** 2 / a, sd(y) ** 2 / b
    t = (mean(x) - mean(y)) / mpm.sqrt(va + vb)
    p = 2 * t_tail(abs(t), (va + vb) ** 2 / (va**2 / (a - 1) + vb**2 / (b - 1)))
    s = mpm.sqrt((sd(x) ** 2 + sd(y) ** 2) / 2)
    size = int(F(2) / (F(1, a) + F(1, b)))
    power = lambda k: t_power(difference / s * mpm.sqrt(mpm.mpf(k) / 2), 2 * k - 2, 0.05)
    here = power(size)
    # Levene's test, on the distances from each sample's median.
    median = lambda v: (sorted(v)[(len(v) - 1) // 2] + sorted(v)[len(v) // 2]) / 2
    far = [[abs(v - median(z)) for v in z] for z in (x, y)]
    grand = mean(far[0] + far[1])
    between = mpm.fsum(len(z) * (mean(z) - grand) ** 2 for z in far)
    within = mpm.fsum((v - mean(z)) ** 2 for z in far for v in z) / (a + b - 2)
    levene = f_tail(between / within, 1, a + b - 2)
    ratio = max(sd(x), sd(y)) / min(sd(x), sd(y))
    checks = [
        amount(size, here, p < 0.05, None if here >= 0.8 else fewest(power), difference),
        unusual([x, y]),
        shape_of_means([x, y]),
        check("spread", "good", "unequal" if levene < RARE else "alike", ratio=ratio, p=levene),
        order([x, y]) if in_order else check("order", "none", "noOrder"),
        check("direction", "good", "bothWays", p=p),
    ]
    sections = common()
    sections["analysis"] = {
        "command": "stat.basic.two-t",
        "input": {
            "first": {"values": first},
            "second": {"values": second},
            "hypothesized": 0,
            "alternative": "not-equal",
            "level": 0.95,
            "pooled": False,
        },
    }
    sections["power"] = power_section("stat.power.two-t")
    sections["spread"] = {"command": "stat.anova.equal-variances", "input": {"levels": None, "level": 0.95, "normal": False}}
    options = {"alternative": "not-equal", "alpha": 0.05, "difference": difference, "inOrder": in_order, "pooled": False}
    return case(label, "assistant.tests", "stat.basic.two-t", options, [first, second], sections, checks)


def spread(label, values):
    """One standard deviation against a value: the amount of data and the shape."""
    x = exact(values)
    n = len(x)
    margin = mpm.mpf("1.96") / mpm.sqrt(2 * (n - 1))
    found = ("good", "spreadKnown") if n >= 30 else ("caution", "spreadRough") if n >= 10 else ("stop", "spreadUnknown")
    p = shape(x) if n >= 8 else None
    if p is None:
        looks = check("shape", "none", "tooFew", n=n)
    else:
        looks = check("shape", "good", "robust" if p < RARE else "ordinary", n=n, sample=0, p=p)
    checks = [check("amount", *found, n=n, margin=margin), unusual([x]), looks, check("order", "none", "noOrder")]
    sections = common()
    sections["analysis"] = {
        "command": "stat.basic.one-variance",
        "input": {"alternative": "not-equal", "hypothesized": 1, "level": 0.95, "samples": [{"values": values}]},
    }
    options = {"alternative": "not-equal", "alpha": 0.05, "hypothesized": 1, "inOrder": False, "normal": False}
    return case(label, "assistant.tests", "stat.basic.one-variance", options, [values], sections, checks)


def line(label, x_values, y_values, in_order):
    x, y = exact(x_values), exact(y_values)
    n = len(x)
    ones = [mpm.mpf(1)] * n
    fits = fitted([ones, x], solve([ones, x], y))
    e = [a - b for a, b in zip(y, fits)]
    sse = mpm.fsum(v * v for v in e)
    s2 = sse / (n - 2)
    far, pull = [], []
    for i in range(n):
        rest = [k for k in range(n) if k != i]
        u, v = [x[k] for k in rest], [y[k] for k in rest]
        c = solve([ones[1:], u], v)
        left = fitted([ones[1:], u], c)
        s = mpm.sqrt(mpm.fsum((a - b) ** 2 for a, b in zip(v, left)) / (n - 3))
        # The row against the prediction of the line fitted without it, over that prediction's error.
        sxx = mpm.fsum((a - mean(u)) ** 2 for a in u)
        error = s * mpm.sqrt(1 + mpm.mpf(1) / (n - 1) + (x[i] - mean(u)) ** 2 / sxx)
        far.append(min(mpm.mpf(1), 2 * n * t_tail(abs((y[i] - c[0] - c[1] * x[i]) / error), n - 3)))
        pull.append(mpm.fsum((fits[k] - c[0] - c[1] * x[k]) ** 2 for k in range(n)) / (2 * s2))
    bend = fitted([ones, x, [v * v for v in x]], solve([ones, x, [v * v for v in x]], y))
    sse2 = mpm.fsum((a - b) ** 2 for a, b in zip(y, bend))
    p_bend = f_tail((sse - sse2) / (sse2 / (n - 3)), 1, n - 3)
    r = correlation(ranks(fits), ranks([abs(v) for v in e]))
    p_fan = 2 * t_tail(abs(r) * mpm.sqrt((n - 2) / (1 - r * r)), n - 2)
    spare = n - 2
    rows = ("stop", "noneToSpare") if spare < 3 else ("caution", "fewRows") if spare < 10 else ("good", "rows")
    p, row = min((p, i) for i, p in enumerate(far))
    distance = max(pull)
    if p < RARE:
        odd = check("unusual", "caution", "farRow", row=row, p=p)
    elif distance > 1:
        odd = check("unusual", "caution", "pullingRow", row=pull.index(distance), distance=distance)
    else:
        odd = check("unusual", "good", "noFarRow", p=p, distance=distance)
    remembered = memory(e)
    checks = [
        check("amount", *rows, n=n, coefficients=1, spare=spare),
        check("curvature", *(("caution", "bend") if p_bend < RARE else ("good", "straight")), p=p_bend, predictor=0),
        odd,
        check("fan", *(("none", "tooFew") if n < 10 else ("caution", "widens" if r > 0 else "narrows") if p_fan < RARE else ("good", "level")), r=r, p=p_fan),
        check("order", "none", "noOrder")
        if not in_order
        else check("order", *(("none", "tooFew") if n < 10 else ("caution", "leftoverOrder") if abs(remembered) * mpm.sqrt(n) > 2.576 else ("good", "noLeftoverOrder")), r=remembered),
    ]
    fit = lambda degree: {
        "command": "stat.regression.fitted-line",
        "input": {"confidence": 0.95, "degree": degree, "predict": [], "rows": list(range(1, n + 1)), "x": x_values, "y": y_values},
    }
    sections = {
        "analysis": fit(1),
        "curvature": fit(2),
        "fan": {"command": "stat.basic.correlation", "input": {"columns": None, "method": "spearman", "level": 0.95}},
        "memory": {"command": "stat.time-series.autocorrelation", "input": {"difference": 0, "lags": None, "values": None}},
    }
    return case(label, "assistant.regression", "stat.regression.fitted-line", {"inOrder": in_order}, [], sections, checks)


def individuals(label, values):
    x = exact(values)
    n = len(x)
    out = len(set(past_individuals(x)) | set(past_ranges(x)))
    amount_found = ("good", "points") if n >= 20 else ("caution", "pointsFew") if n >= 10 else ("stop", "pointsHardlyAny")
    if out >= 3 and out * 10 > n:
        limits = ("stop", "unstable")
    elif out > allowed(n):
        limits = ("caution", "pointsOutside")
    else:
        limits = ("good", "fewOutside" if out else "steady")
    p = shape(x)
    r = memory(x)
    checks = [
        check("amount", *amount_found, points=n),
        check("limits", *limits, outside=out, points=n),
        check("shape", *(("caution", "notBell") if p < RARE else ("good", "bell")), **({} if p == 0 else {"p": p})),
        check("memory", *(("none", "tooFew") if n < 10 else ("caution", "remembers") if r * mpm.sqrt(n) > 2.576 else ("good", "forgets")), r=r),
    ]
    sections = common()
    chart = sections.pop("chart")
    chart["input"]["charts"][0]["values"] = values
    sections["analysis"] = chart
    sections["memory"] = {"command": "stat.time-series.autocorrelation", "input": {"difference": 0, "lags": None, "values": None}}
    return case(label, "assistant.control-charts", chart["command"], {}, [values], sections, checks)


def case(label, area, command, options, samples, sections, checks):
    return {"label": label, "area": area, "input": {"command": command, "options": options, "samples": samples, "sections": sections}, "checks": checks}


def main():
    random.seed(20261225)
    normal = lambda n, m, s, digits=3: [round(random.gauss(m, s), digits) for _ in range(n)]
    steady = normal(25, 50, 1)
    drifting = [round(50 + 0.25 * i + random.gauss(0, 0.6), 3) for i in range(24)]
    outlying = normal(12, 50, 1)
    outlying[7] = 58.5
    skewed = [round(random.expovariate(1) ** 2, 3) for _ in range(20)]
    x = [round(2 + 0.25 * i, 2) for i in range(24)]
    straight = [round(3 + 1.5 * v + random.gauss(0, 0.5), 3) for v in x]
    bent = [round(3 + 1.5 * v - 0.25 * v * v + random.gauss(0, 0.3), 3) for v in x]
    fanned = [round(3 + 1.5 * v + (v / 3) ** 3 * random.gauss(0, 0.4), 3) for v in x]
    wrong = list(straight)
    wrong[10] += 6
    wrong[10] = round(wrong[10], 3)
    remembering, level = [], 0.0
    for _ in range(40):
        level = 0.85 * level + random.gauss(0, 0.5)
        remembering.append(round(20 + level, 3))
    shifted = normal(30, 20, 0.4)
    shifted[4], shifted[12], shifted[21], shifted[27] = 24.1, 15.8, 24.6, 16.0
    cases = [
        one_t("one sample, steady and enough", steady, 50, 1),
        one_t("one sample, too few to see half a unit", steady[:8], 50, 0.5),
        one_t("one sample that drifts", drifting, 53, 2),
        one_t("one sample with an odd value", outlying, 50, 1),
        one_t("one skewed sample", skewed, 1, 1),
        two_t("two samples alike in spread", normal(18, 10, 1), normal(25, 10.2, 1), 1, True),
        two_t("two samples of unequal spread", normal(14, 10, 0.4), normal(20, 10, 3), 1.5, False),
        two_t("two samples clearly apart", normal(9, 10, 1), normal(9, 14, 1), 1, False),
        spread("a spread from 40 values", normal(40, 5, 1)),
        spread("a spread from 12 values", normal(12, 5, 1)),
        spread("a spread from 6 values", normal(6, 5, 1)),
        spread("a spread of skewed values", skewed),
        line("a straight line", x, straight, True),
        line("a bend left out", x, bent, True),
        line("a scatter that fans out", x, fanned, False),
        line("a row far from the line", x, wrong, False),
        line("a row that pulls the line", x[:11] + [30.0], straight[:11] + [round(3 + 1.5 * 30 - 6.5, 3)], False),
        line("four rows", x[:4], straight[:4], False),
        individuals("a steady chart", normal(30, 20, 0.4)),
        individuals("a chart whose points remember", remembering),
        individuals("a chart past its limits", shifted),
        individuals("a chart of few points", normal(12, 20, 0.4)),
    ]
    print(json.dumps({"source": "scripts/references/assistant.py", "cases": cases}, indent=1, ensure_ascii=False))


main()
