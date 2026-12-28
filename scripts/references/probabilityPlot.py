"""
Reference values for Graph › Probability plot (crates/statlab-engine/src/probability_plot.rs).

Independent of the app's script: fits come from NumPy and SciPy (expon.fit with the location fixed
at 0; the Weibull from its likelihood equation solved with mpmath, checked against
weibull_min.fit), Anderson-Darling statistics from SciPy's distribution
functions, and the asymptotic covariance of the Weibull estimates from mpmath integration of the
smallest-extreme-value Fisher information. Published checks:

- Lieblein and Zelen's ball bearing fatigue data (J. Res. NBS 57, 1956, 23 values in millions of
  revolutions), whose Weibull maximum likelihood fit Lawless (Statistical Models and Methods for
  Lifetime Data, 2nd ed., 2003, section 5.2) gives as u = 4.405 and b = 0.476 on the log scale
  (scale e^u = 81.9, shape 1/b = 2.10), and whose log values have mean 4.150.
- The 12 tensile tests of the Learn article on probability plots (content/learn/en/
  probability-plot.md): mean 410.8, standard deviation 7.51, plotting positions 5.6% to 94.4% and
  a 1st percentile of 393.4 MPa.

Run from the repository root:

    /tmp/refenv/bin/python scripts/references/probabilityPlot.py > src/analyses/references/probability-plot.json
"""
import json, math, sys
import mpmath as mp
import numpy as np
import scipy
from scipy import stats

Z95 = stats.norm.ppf(0.975)
PERCENTS = [1, 10, 50, 90, 99]

BEARINGS = [17.88, 28.92, 33.00, 41.52, 42.12, 45.60, 48.48, 51.84, 51.96, 54.12, 55.56, 67.80, 68.64, 68.64,
            68.88, 84.12, 93.12, 98.64, 105.12, 105.84, 127.92, 128.04, 173.40]
TENSILE = [406, 414, 400, 417, 420, 409, 415, 414, 409, 406, 398, 422]
# Hours between stops of a packaging line (made up), with a missing reading.
STOPS = [12.5, 3.1, 41.0, 7.7, None, 22.4, 1.9, 15.2, 30.8, 5.5, 9.0]


def sev_covariance():
    """n · Cov(u, b) / b² for the maximum likelihood estimates of the smallest extreme value
    distribution (the Weibull on the log scale), from its Fisher information by integration."""
    mp.mp.dps = 30
    # One observation y, w = (y − u)/b: log-likelihood −ln b + w − e^w, so the scores are
    # (e^w − 1)/b for u and (w e^w − w − 1)/b for b. The information is the expected product of the
    # scores (times 1/b², dropped here), under the density e^(w − e^w).
    # With t = e^w, which follows the standard exponential, E g(w) = ∫ g(ln t) e^(−t) dt over t > 0.
    e = lambda g: mp.quad(lambda t: g(mp.log(t)) * mp.exp(-t), [0, 1, mp.inf])
    su = lambda w: mp.exp(w) - 1
    sb = lambda w: w * mp.exp(w) - w - 1
    i_uu = e(lambda w: su(w) ** 2)
    i_ub = e(lambda w: su(w) * sb(w))
    i_bb = e(lambda w: sb(w) ** 2)
    info = mp.matrix([[i_uu, i_ub], [i_ub, i_bb]])
    cov = info ** -1
    return float(cov[0, 0]), float(cov[0, 1]), float(cov[1, 1])


V_UU, V_UB, V_BB = sev_covariance()
# The closed forms: 1 + 6(1 − γ)²/π², −6(1 − γ)/π² (the estimates of u and b are negatively correlated), 6/π².
g = float(mp.euler)
assert abs(V_UU - (1 + 6 * (1 - g) ** 2 / math.pi ** 2)) < 1e-12, V_UU
assert abs(V_UB + 6 * (1 - g) / math.pi ** 2) < 1e-12, V_UB
assert abs(V_BB - 6 / math.pi ** 2) < 1e-12, V_BB


def weibull_mle(x):
    """The maximum likelihood shape solves Σ xᵏ ln x / Σ xᵏ − 1/k − mean(ln x) = 0, here to 30 digits
    with mpmath from SciPy's fit, which must agree to 1e-5 (its optimizer stops there)."""
    mp.mp.dps = 30
    v = [mp.mpf(float(t)) for t in x]
    lnv = [mp.log(t) for t in v]
    mean_ln = mp.fsum(lnv) / len(v)
    score = lambda k: mp.fsum(t ** k * l for t, l in zip(v, lnv)) / mp.fsum(t ** k for t in v) - 1 / k - mean_ln
    start, _, start_scale = stats.weibull_min.fit(x, floc=0)
    k = mp.findroot(score, mp.mpf(start), tol=mp.mpf(10) ** -28)
    scale = (mp.fsum(t ** k for t in v) / len(v)) ** (1 / k)
    assert abs(float(k) - start) < 1e-5 * start and abs(float(scale) - start_scale) < 1e-5 * start_scale
    return float(k), float(scale)


def ad_statistic(x, cdf):
    n = len(x)
    i = np.arange(1, n + 1)
    f = cdf(np.sort(x))
    return float(-n - np.sum((2 * i - 1) * (np.log(f) + np.log(1 - f[::-1]))) / n)


def ad_p(a2, n):
    """D'Agostino and Stephens (1986), table 4.9, for a normal with estimated mean and variance."""
    a = a2 * (1 + 0.75 / n + 2.25 / n ** 2)
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a ** 2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a ** 2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a ** 2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a ** 2)
    return p


def case(name, raw, distribution):
    x = np.array([v for v in raw if v is not None], dtype=float)
    n = x.size
    i = np.arange(1, n + 1)
    out = {"name": name, "data": raw, "distribution": distribution, "N": n, "N*": len(raw) - n,
           "sorted": sorted(x.tolist()), "percent": (100 * (i - 0.3) / (n + 0.4)).tolist()}
    zp = {p: stats.norm.ppf(p / 100) for p in PERCENTS}
    if distribution in ("normal", "lognormal"):
        y = np.log(x) if distribution == "lognormal" else x
        m, s = float(np.mean(y)), float(np.std(y, ddof=1))
        out["params"] = [m, s]
        a2 = ad_statistic(y, lambda v: stats.norm.cdf(v, m, s))
        out["ad"], out["p"] = a2, ad_p(a2, n)
        back = np.exp if distribution == "lognormal" else (lambda v: v)
        rows = []
        for p in PERCENTS:
            yp = m + s * zp[p]
            se = s * math.sqrt(1 / n + zp[p] ** 2 / (2 * n))
            rows.append([p, float(back(yp)), float(back(yp - Z95 * se)), float(back(yp + Z95 * se))])
        out["percentiles"] = rows
    elif distribution == "weibull":
        shape, scale = weibull_mle(x)
        out["params"] = [shape, scale]
        out["ad"], out["p"] = ad_statistic(x, lambda v: stats.weibull_min.cdf(v, shape, scale=scale)), None
        u, b = math.log(scale), 1 / shape
        rows = []
        for p in PERCENTS:
            w = math.log(-math.log(1 - p / 100))
            yp = u + b * w
            se = b * math.sqrt((V_UU + 2 * V_UB * w + V_BB * w * w) / n)
            rows.append([p, math.exp(yp), math.exp(yp - Z95 * se), math.exp(yp + Z95 * se)])
        out["percentiles"] = rows
    else:
        _, scale = stats.expon.fit(x, floc=0)
        out["params"] = [scale]
        out["ad"], out["p"] = ad_statistic(x, lambda v: stats.expon.cdf(v, scale=scale)), None
        rows = []
        for p in PERCENTS:
            xp = -scale * math.log(1 - p / 100)
            rows.append([p, xp, xp * math.exp(-Z95 / math.sqrt(n)), xp * math.exp(Z95 / math.sqrt(n))])
        out["percentiles"] = rows
    return out


cases = [case(name, data, d) for name, data, d in [
    ("Tensile", TENSILE, "normal"),
    ("Bearings", BEARINGS, "normal"),
    ("Bearings", BEARINGS, "lognormal"),
    ("Bearings", BEARINGS, "weibull"),
    ("Bearings", BEARINGS, "exponential"),
    ("Stops", STOPS, "weibull"),
    ("Stops", STOPS, "exponential"),
    ("Stops", STOPS, "lognormal"),
]]

# The published values.
bearings_weibull = cases[3]["params"]
assert abs(math.log(bearings_weibull[1]) - 4.405) < 5e-4 and abs(1 / bearings_weibull[0] - 0.476) < 5e-4, bearings_weibull
assert abs(cases[2]["params"][0] - 4.150) < 5e-4, cases[2]["params"]
tensile = cases[0]
assert abs(tensile["params"][0] - 410.8) < 0.05 and abs(tensile["params"][1] - 7.51) < 0.005
assert round(tensile["percent"][0], 1) == 5.6 and round(tensile["percent"][-1], 1) == 94.4
assert abs(tensile["percentiles"][0][1] - 393.4) < 0.05

source = (f"SciPy {scipy.__version__} fits and distribution functions, the Weibull fit to 30 digits and {mp.__version__} for the Weibull "
          f"covariance (n·Cov/b² = {V_UU:.5f}, {V_UB:.5f}, {V_BB:.5f}); published checks from Lawless (2003) and the Learn article")
sys.stdout.write(json.dumps({"source": source, "generator": "scripts/references/probabilityPlot.py",
                             "covariance": [V_UU, V_UB, V_BB], "cases": cases}, indent=1) + "\n")
