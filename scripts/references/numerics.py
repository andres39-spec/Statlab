"""
Reference values for StatLab's numerical core in Rust (crates/statlab-core): the parts of NumPy,
SciPy and CPython that v1's Python engine leans on, so the Rust translations can be held to them.

- np.sum and ndarray.mean, which add by pairwise summation in blocks of 8 and 128, value for value
  (the sums are bit for bit, on values spread over 20 orders of magnitude, where the order of
  addition shows);
- erfc, correctly rounded by mpmath (CPython takes math.erfc from the platform's C library, so
  no one platform's is the reference), and math.lgamma, which CPython works out with its own Lanczos approximation, not the C library's,
  bit for bit;
- scipy.optimize.brentq, root, iterations and function calls, on functions both languages
  evaluate identically (arithmetic only);
- numpy.polynomial.legendre.leggauss, the Gauss-Legendre nodes and weights;
- np.quantile with method="weibull" (rank (n + 1)p) and np.median, value for value, and statistics.NormalDist.inv_cdf
  (Wichura's AS241), which the descriptive statistics and the normality test use, and np.corrcoef
  (the Ryan-Joiner test's R), to within a few units in the last place, since this NumPy's dot is
  BLAS's and Pyodide's is a plain loop;
- scipy.special.log_ndtr (the graphical summary's Anderson-Darling test), to 16 units in the last
  place up to x = 8 and 1e-13 of the value past it, since SciPy's erfc and Rust's (the libm
  crate's) round differently; and scipy.stats.skew and
  kurtosis with bias=False; stats.binom.cdf(k, n, 0.5), to about 1e-13; and stats.t.ppf and t.sf,
  with their exact values from mpmath;
- v1's own Python, run as the app runs it, taken from statlab-report's Show code, which keeps it:
  range_constants (d2 and d3) and c4 from scripts/control_python.rs, mean_sd from
  scripts/python_parts.rs and line_fit from scripts/relation_graphs.rs. Its d2 and d3 are
  also compared here with the exact ones in src/analyses/references/control-charts.json.

The output is src/data/references/numerics.json. Run from the repository root:

    python3 -m venv /tmp/refenv && /tmp/refenv/bin/pip install -r scripts/references/requirements.txt
    /tmp/refenv/bin/python scripts/references/numerics.py > src/data/references/numerics.json
"""
import json, math, random, re, sys
from pathlib import Path
import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

ROOT = Path(__file__).resolve().parents[2]


def v1_python(path, name):
    """v1's Python, as statlab-report's Show code keeps it in a raw string named `name`."""
    text = (ROOT / path).read_text()
    match = re.search(r'pub const %s: &str = r#"(.*?)"#;' % name, text, re.S)
    return match.group(1)


namespace = {"np": np, "math": math, "nan": float("nan")}
SCRIPTS = "crates/statlab-report/src/scripts"
for path, name in [(f"{SCRIPTS}/control_python.rs", "RANGE_CONSTANTS"), (f"{SCRIPTS}/control_python.rs", "C4"),
                   (f"{SCRIPTS}/python_parts.rs", "MOMENTS_CODE"), (f"{SCRIPTS}/relation_graphs.rs", "LINE_CODE")]:
    exec(v1_python(path, name), namespace)

rng = random.Random(20261205)
out = {"versions": {"numpy": np.__version__, "scipy": scipy.__version__, "python": "%d.%d" % sys.version_info[:2]},
       "generator": "scripts/references/numerics.py"}

# ——— Pairwise sums ———
sizes = list(range(0, 20)) + [31, 32, 33, 127, 128, 129, 130, 135, 136, 137, 255, 256, 257, 263, 264, 1000, 1023, 1024, 1025, 4097]
sums = []
for n in sizes:
    values = [rng.uniform(-1, 1) * 10 ** rng.randint(-8, 12) for _ in range(n)]
    a = np.array(values, dtype=float)
    case = {"values": values, "sum": float(np.sum(a))}
    if n:
        case["mean"] = float(a.mean())
        m, s = namespace["mean_sd"](a)
        case["mean_sd"] = [m, None if math.isnan(s) else s]
    sums.append(case)
out["sums"] = sums

# ——— CPython's lgamma ———
points = [0.5, 1, 2, 3, 4.5, 1e-21, 1e-20, 2e-20, 4.999999999999999, 5, 5.000000000000001, 10, 170.5, 1e10, 1e300, -0.5, -1.5, -2.25, -7.3, -100.5, -1e-21]
points += [10 ** rng.uniform(-19, 300) for _ in range(150)] + [rng.uniform(0, 30) for _ in range(150)] + [-rng.uniform(0, 30) for _ in range(50)]
out["lgamma"] = [[x, math.lgamma(x)] for x in points if x != math.floor(x) or x > 0]

# ——— erfc, correctly rounded ———
mp.mp.dps = 40
points = [0, 1e-300, 0.5, -0.5, 0.84375, 1.25, 1.5293771575596873, 2.857142857142857, 6, 27, 28, -6, -1e-10]
points += [rng.uniform(-8, 30) for _ in range(300)] + [-12 / math.sqrt(2) + 0.1 * i for i in range(241)] + [rng.uniform(-6, 6) for _ in range(2000)]
out["erfc"] = [[x, float(mp.erfc(mp.mpf(x)))] for x in points]

# ——— Brent's root finder ———
FUNCTIONS = {
    "cubic": lambda x: x * x * x - 2 * x - 5,
    "flat": lambda x: (x - 1) * (x - 1) * (x - 1),
    "steep": lambda x: 1e6 * x - 3,
    "rational": lambda x: 1 / (x + 0.5) - 0.3,
    "kink": lambda x: x - 0.7 if x > 0.7 else 10 * (x - 0.7),
}
roots = []
for name, a, b, xtol, rtol in [("cubic", 2, 3, 2e-12, 8.881784197001252e-16), ("cubic", -5, 10, 1e-14, 1e-15), ("flat", 0, 3, 2e-12, 8.881784197001252e-16),
                               ("flat", -10, 1.5, 1e-14, 1e-15), ("steep", -1, 1, 2e-12, 8.881784197001252e-16), ("rational", 0, 10, 1e-14, 1e-15),
                               ("kink", 0, 1, 2e-12, 8.881784197001252e-16), ("kink", -3, 0.9, 1e-14, 1e-15), ("cubic", 2.0945514815423265, 3, 1e-14, 1e-15)]:
    for maxiter in (100, 3):
        root, info = optimize.brentq(FUNCTIONS[name], a, b, xtol=xtol, rtol=rtol, maxiter=maxiter, full_output=True, disp=False)
        roots.append({"function": name, "a": a, "b": b, "xtol": xtol, "rtol": rtol, "maxiter": maxiter, "root": root, "converged": bool(info.converged),
                      "iterations": info.iterations, "function_calls": info.function_calls})
out["brentq"] = roots

# ——— Gauss-Legendre ———
out["leggauss"] = {str(n): [list(v) for v in np.polynomial.legendre.leggauss(n)] for n in (1, 2, 5, 20, 100)}


def exact_leggauss(n):
    """The weights to 40 digits, from each NumPy node polished by mpmath's root finder."""
    nodes = np.polynomial.legendre.leggauss(n)[0]
    weights = []
    for x0 in nodes:
        r = mp.findroot(lambda t: mp.legendre(n, t), mp.mpf(x0))
        d = mp.diff(lambda t: mp.legendre(n, t), r)
        weights.append(float(2 / ((1 - r**2) * d**2)))
    return weights


out["leggauss_exact_weights"] = {str(n): exact_leggauss(n) for n in (5, 20, 100)}

# ——— Grids ———
out["arange"] = [{"args": list(args), "values": np.arange(*args).tolist()}
                 for args in [(-12, 12 + 0.1 / 2, 0.1), (-60, 60 + 0.05 / 2, 0.05), (0, 1, 0.1), (0.3, 7.1, 0.7), (-1, 1, 0.25), (5, 5, 1), (5, 1, 1), (1e-3, 2e-3, 1e-4)]]

# ——— v1's d2, d3 and c4 ———
exact = json.loads((ROOT / "src/analyses/references/control-charts.json").read_text())["constants"]
constants = {}
for n in range(2, 101):
    d2, d3 = namespace["range_constants"](n)
    constants[str(n)] = {"d2": d2, "d3": d3}
    if str(n) in exact:
        e = exact[str(n)]
        assert abs(d2 / e["d2"] - 1) < 1e-12 and abs(d3 / e["d3"] - 1) < 2e-12, (n, d2, e["d2"], d3, e["d3"])
out["range_constants"] = constants
out["c4"] = [[n, namespace["c4"](n)] for n in [2, 3, 5, 10, 25, 26, 100, 101, 1000, 4001, 123457, 10 ** 7]]

# ——— v1's least-squares line ———
lines = []
graph = json.loads((ROOT / "src/analyses/references/graph-statistics.json").read_text())
norris = graph["regression"]["norris"]
for x, y in [(norris["x"], norris["y"]), ([1, 2, 3, 4, 5], [2.1, 3.9, 6.2, 7.8, 10.1]), ([1e9 + v for v in (1, 2, 3, 4)], [5, 3, 4, 1]),
             ([3, 3, 3], [1, 2, 3]), ([1, 2], [5, 5]), ([2.5], [1]), ([], [])]:
    fit = namespace["line_fit"](np.array(x, dtype=float), np.array(y, dtype=float))
    lines.append({"x": x, "y": y, "fit": {k: None if math.isnan(v) else v for k, v in fit.items()}})
out["line_fit"] = lines

# ——— np.quantile(method="weibull"), at rank (n + 1)p ———
quantiles = []
for n in list(range(1, 13)) + [50, 101, 1000]:
    for spread in ("wide", "ties"):
        if spread == "wide":
            values = [rng.uniform(-1, 1) * 10 ** rng.randint(-6, 9) for _ in range(n)]
        else:
            values = [rng.choice([1.5, 2.25, -0.1, 7.0]) for _ in range(n)]
        data = np.sort(np.array(values, dtype=float))
        p = [0.25, 0.5, 0.75, 0.0, 1.0, 0.01, 0.99, 1 / 3, 0.1, 0.9]
        quantiles.append({"sorted": data.tolist(), "p": p, "q": np.quantile(data, p, method="weibull").tolist(), "median": float(np.median(data))})
out["quantile_weibull"] = quantiles

# ——— statistics.NormalDist().inv_cdf (Wichura's AS241) ———
from statistics import NormalDist
probabilities = [1e-300, 1e-100, 1e-20, 1e-10, 1e-5, 0.001, 0.01, 0.024, 0.025, 0.0251, 0.1, 0.3, 0.42, 0.425, 0.4251,
                 0.5, 0.5749, 0.575, 0.58, 0.9, 0.975, 0.976, 0.999, 1 - 1e-10, 1 - 2 ** -53]
probabilities += [rng.random() for _ in range(300)] + [10 ** -rng.uniform(1, 300) for _ in range(100)]
out["normal_inv_cdf"] = [[p, NormalDist().inv_cdf(p)] for p in probabilities]

# ——— np.corrcoef(x, y)[0, 1], with an offset, nearly collinear and on many magnitudes ———
correlations = []
for n in [2, 3, 5, 10, 31, 100]:
    for kind in ("noisy", "line", "offset", "wide"):
        x = [rng.uniform(-1, 1) for _ in range(n)]
        if kind == "noisy":
            y = [v + rng.gauss(0, 1) for v in x]
        elif kind == "line":
            y = [3 * v - 2 for v in x]
        elif kind == "offset":
            x = [1e6 + v for v in x]
            y = [v * v + rng.gauss(0, 0.1) for v in x]
        else:
            x = [v * 10 ** rng.randint(-8, 8) for v in x]
            y = [-v + rng.gauss(0, 1e-3) for v in x]
        correlations.append({"x": x, "y": y, "r": float(np.corrcoef(x, y)[0, 1])})
out["corrcoef"] = correlations

# ——— scipy.special.log_ndtr, behind stats.norm.logcdf and logsf, across both tails ———
from scipy import special
points = [-1e3, -300, -40, -38.5, -20.0001, -20, -19.9999, -10, -6, -1.0001, -1, -0.9999, -0.5, 0, 0.5,
          0.7071, 1, 1.5, 5.9999, 6, 6.0001, 8, 9, 30]
points += [rng.uniform(-45, 12) for _ in range(300)]
out["log_ndtr"] = [[x, float(special.log_ndtr(x))] for x in points]

# ——— scipy.stats.skew and kurtosis with bias=False (G1 and G2), and where SciPy gives up ———
from scipy import stats
shapes = []
for n in [3, 4, 5, 8, 20, 101]:
    for kind in ("normal", "skewed", "offset", "ties"):
        if kind == "normal":
            x = [rng.gauss(0, 1) for _ in range(n)]
        elif kind == "skewed":
            x = [rng.expovariate(1) ** 2 for _ in range(n)]
        elif kind == "offset":
            x = [1e7 + rng.gauss(0, 1e-3) for _ in range(n)]
        else:
            x = [rng.choice([1.0, 2.0, 2.0, 5.0]) for _ in range(n)]
        shapes.append({"x": x, "skew": float(stats.skew(x, bias=False)), "kurtosis": float(stats.kurtosis(x, bias=False))})
# Spread lost to rounding: SciPy gives nan (null here).
shapes.append({"x": [1e17, 1e17, 1e17 + 16], "skew": None, "kurtosis": None})
assert math.isnan(stats.skew(shapes[-1]["x"], bias=False)) and math.isnan(stats.kurtosis(shapes[-1]["x"], bias=False))
out["skew_kurtosis"] = shapes

# ——— stats.binom.cdf(k, n, 0.5), every k, for the median's confidence interval ———
half = []
for n in list(range(1, 41)) + [99, 279, 650, 1075, 2367]:
    half.append({"n": n, "cdf": [float(v) for v in stats.binom.cdf(range(n + 1), n, 0.5)]})
out["binom_half_cdf"] = half

# ——— stats.t.ppf and t.sf, across the degrees of freedom of a sample's mean ———
dfs = [1, 2, 3, 5, 10, 19, 20, 21, 30, 50, 100, 499, 999, 1000, 1001, 1400, 2999, 9999, 1e5, 1e6]
ps = [0.5005, 0.55, 0.6, 0.75, 0.9, 0.95, 0.975, 0.99, 0.995, 0.9995, 0.99995, 0.45, 0.05, 0.025, 0.0005]
import mpmath
mpmath.mp.dps = 40


def exact_t_sf(t, df):
    """P(T > t), from mpmath's incomplete beta to 40 digits."""
    return mpmath.betainc(mpmath.mpf(df) / 2, mpmath.mpf(1) / 2, 0, mpmath.mpf(df) / (df + mpmath.mpf(t) ** 2), regularized=True) / 2


def exact_t_ppf(p, df):
    """The quantile, polished by mpmath's root finder from SciPy's."""
    q = min(mpmath.mpf(p), 1 - mpmath.mpf(p))
    root = mpmath.findroot(lambda t: exact_t_sf(t, df) - q, abs(float(stats.t.ppf(p, df))))
    return float(root if p > 0.5 else -root)


# [p, df, SciPy's t.ppf, the exact quantile]: near p = ½ SciPy's is 1.1e-13 from the exact one.
out["t_ppf"] = [[p, df, float(stats.t.ppf(p, df)), exact_t_ppf(p, df)] for df in dfs for p in ps]
out["t_sf"] = [[t, df, float(stats.t.sf(t, df)), float(exact_t_sf(t, df))] for df in dfs for t in [0.001, 0.3, 1, 1.96, 2.5, 4, 8]]

print(json.dumps(out, indent=1))
