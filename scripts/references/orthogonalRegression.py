"""Reference values for orthogonal (Deming) regression (Stat › Regression › Orthogonal regression).

    python3 scripts/references/orthogonalRegression.py > src/analyses/references/orthogonal-regression.json

The engine takes the slope from its closed form in double-double. Here it is worked out another way,
with mpmath at 50 digits on the values as they are written: Y divided by the square root of the error
variance ratio δ makes the two errors alike, so the line is the direction of the largest eigenvector
of the covariance matrix [[m_xx, m_xy/√δ], [m_xy/√δ, m_yy/δ]], the errors' variance its smallest
eigenvalue, and the true values' variance m_xx less that. The standard errors are Fuller's
(Measurement Error Models, 1987, section 1.3), and the jackknife refits the line without each point
from the data themselves. Student's t quantiles are mpmath's roots.

Checks on the way: NIST Dataplot's DEMING FIT example (its reference manual, "Deming Fit",
https://www.itl.nist.gov/div898/software/dataplot/refman1/auxillar/demfit.htm) to every digit it
prints; SciPy's orthogonal distance regression, which minimizes the same distances by iteration; and
the Learn article's panels.
"""

import json
import random

import mpmath as mp
import numpy as np
from scipy import stats

mp.mp.dps = 50


def m(value):
    """A value as it is written, exactly."""
    return mp.mpf(repr(float(value)))


def deming(x, y, delta):
    """The line's constant and slope, the errors' variance in X and the true values', by eigenvectors."""
    n = len(x)
    root = mp.sqrt(delta)
    x_mean, y_mean = mp.fsum(x) / n, mp.fsum(y) / n
    u = [v - x_mean for v in x]
    v = [(w - y_mean) / root for w in y]
    xx, yy, xy = (mp.fsum(a * b for a, b in zip(p, q)) / (n - 1) for p, q in ((u, u), (v, v), (u, v)))
    # In units of the larger spread, so that eigsy meets numbers near 1.
    unit = max(xx, yy)
    values, vectors = mp.eigsy(mp.matrix([[xx / unit, xy / unit], [xy / unit, yy / unit]]))
    slope = root * vectors[1, 1] / vectors[0, 1]
    return y_mean - slope * x_mean, slope, values[0] * unit, xx - values[0] * unit


def t_quantile(p, nu):
    def below(t):
        return 1 - mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True) / 2 - p

    # From SciPy's value, by the secant method to 50 digits.
    return mp.findroot(below, float(stats.t.ppf(float(p), nu)))


def two_sided(t, nu):
    return mp.betainc(mp.mpf(nu) / 2, mp.mpf(1) / 2, 0, nu / (nu + t * t), regularized=True)


def pooled(columns):
    """The variance of a reading about its part's mean, and its degrees of freedom."""
    n, k = len(columns[0]), len(columns)
    if k < 2:
        return None, 0
    total = mp.mpf(0)
    for i in range(n):
        own = [column[i] for column in columns]
        mean = mp.fsum(own) / k
        total += mp.fsum((v - mean) ** 2 for v in own)
    return total / (n * (k - 1)), n * (k - 1)


def work(x_columns, y_columns, ratio, confidence, at):
    n, kx, ky = len(x_columns[0]), len(x_columns), len(y_columns)
    x_columns = [[m(v) for v in column] for column in x_columns]
    y_columns = [[m(v) for v in column] for column in y_columns]
    x = [mp.fsum(column[i] for column in x_columns) / kx for i in range(n)]
    y = [mp.fsum(column[i] for column in y_columns) / ky for i in range(n)]
    (of_x, df_x), (of_y, df_y) = pooled(x_columns), pooled(y_columns)
    one = m(ratio) if ratio is not None else of_y / of_x
    delta = one * kx / ky
    constant, slope, error, true = deming(x, y, delta)
    x_mean, y_mean = mp.fsum(x) / n, mp.fsum(y) / n
    about = (n - 1) * (delta + slope**2) * error / (n - 2)
    slope_variance = (true * about + error * about - slope**2 * error**2) / ((n - 1) * true**2)
    constant_variance = about / n + x_mean**2 * slope_variance
    t_critical = t_quantile((1 + m(confidence)) / 2, n - 2)

    def estimate(value, variance, alike):
        se = mp.sqrt(variance)
        z, alike_z = value / se, (value - alike) / se
        return {
            "estimate": value,
            "se": se,
            "z": z,
            "p": two_sided(z, n - 2),
            "lower": value - t_critical * se,
            "upper": value + t_critical * se,
            "alike": alike,
            "alikeZ": alike_z,
            "alikeP": two_sided(alike_z, n - 2),
        }

    jack = {"constant": None, "slope": None}
    if n > 3:
        lines = [deming(x[:i] + x[i + 1 :], y[:i] + y[i + 1 :], delta)[:2] for i in range(n)]
        for k, (name, whole) in enumerate((("constant", constant), ("slope", slope))):
            own = [line[k] for line in lines]
            mean = mp.fsum(own) / n
            se = mp.sqrt(mp.fsum((v - mean) ** 2 for v in own) * (n - 1) / n)
            jack[name] = {
                "corrected": n * whole - (n - 1) * mean,
                "se": se,
                "lower": whole - t_critical * se,
                "upper": whole + t_critical * se,
            }

    def read(at):
        fit = constant + slope * at
        half = t_critical * mp.sqrt(about / n + (at - x_mean) ** 2 * slope_variance)
        return {
            "x": at,
            "fit": fit,
            "se": half / t_critical,
            "lower": fit - half,
            "upper": fit + half,
            "gap": fit - at,
            "gapLower": fit - half - at,
            "gapUpper": fit + half - at,
            "gapP": two_sided((fit - at) / (half / t_critical), n - 2),
            "extrapolated": bool(at < min(x) or at > max(x)),
        }

    residuals = [b - constant - slope * a for a, b in zip(x, y)]
    scatter = mp.sqrt((delta + slope**2) * error)
    fitted = [(delta * a + slope * (b - constant)) / (slope**2 + delta) for a, b in zip(x, y)]
    xx = mp.fsum((v - x_mean) ** 2 for v in x)
    yy = mp.fsum((v - y_mean) ** 2 for v in y)
    xy = mp.fsum((a - x_mean) * (b - y_mean) for a, b in zip(x, y))
    return {
        "n": n,
        "x": x,
        "y": y,
        "ratio": one,
        "ratioOfAverages": delta,
        "estimated": ratio is None,
        "repeatX": None if of_x is None else {"readings": kx, "sd": mp.sqrt(of_x), "df": df_x},
        "repeatY": None if of_y is None else {"readings": ky, "sd": mp.sqrt(of_y), "df": df_y},
        "constant": estimate(constant, constant_variance, 0),
        "slope": estimate(slope, slope_variance, 1),
        "critical": t_critical,
        "jackknifeConstant": jack["constant"],
        "jackknifeSlope": jack["slope"],
        "jackknifeDf": n - 2,
        "jackknifeCritical": t_critical if n > 3 else None,
        "errorVarianceX": error,
        "errorVarianceY": delta * error,
        "trueVarianceX": true,
        "meanX": x_mean,
        "meanY": y_mean,
        "correlation": xy / mp.sqrt(xx * yy),
        "leastSquaresConstant": y_mean - xy / xx * x_mean,
        "leastSquaresSlope": xy / xx,
        "at": [read(v) for v in [min(x), x_mean, max(x)] + [m(v) for v in at]],
        "fittedX": fitted,
        "fits": [constant + slope * v for v in fitted],
        "residuals": residuals,
        "standardized": [v / scatter for v in residuals],
        "unusual": [i + 1 for i, v in enumerate(residuals) if abs(v / scatter) > 2],
    }


# ---- The data ----------------------------------------------------------------------------------

# NIST Dataplot's DEMING FIT example (Linnet's).
NIST_X = [7.0, 8.3, 10.5, 9.0, 5.1, 8.2, 10.2, 10.3, 7.1, 5.9]
NIST_Y = [7.9, 8.2, 9.6, 9.0, 6.5, 7.3, 10.2, 10.6, 6.3, 5.2]
# The Learn article's panels: a microscope and a handheld gauge (µm).
MICROSCOPE = [67.6, 69.0, 50.9, 36.6, 23.6, 43.8, 42.9, 22.5, 21.9, 79.8, 57.9, 34.1, 46.1, 78.1, 72.8, 70.3, 42.5, 48.2, 60.8, 22.5]
HANDHELD = [73.1, 72.3, 48.5, 38.5, 21.2, 44.2, 45.8, 18.9, 22.6, 82.4, 63.0, 32.4, 48.9, 79.2, 75.9, 71.5, 47.6, 52.2, 67.5, 25.1]


def readings(seed, n, sizes, bias, gain, noise_x, noise_y, kx=1, ky=1, digits=3):
    """Parts of true sizes between the two given, read k times by each instrument."""
    draw = random.Random(seed)
    true = [draw.uniform(*sizes) for _ in range(n)]
    x = [[round(v + draw.gauss(0, noise_x), digits) for v in true] for _ in range(kx)]
    y = [[round(bias + gain * v + draw.gauss(0, noise_y), digits) for v in true] for _ in range(ky)]
    return x, y


def scaled(columns, factor):
    return [[float(f"{v * factor:.15g}") for v in column] for column in columns]


def cases():
    yield "NIST Dataplot's Deming fit", [NIST_X], [NIST_Y], 0.25, 0.95, []
    yield "NIST's data at 90%", [NIST_X], [NIST_Y], 0.25, 0.90, [6, 12]
    yield "NIST's data at 99%", [NIST_X], [NIST_Y], 0.25, 0.99, []
    yield "The Learn article's panels", [MICROSCOPE], [HANDHELD], 4, 0.95, [30, 50, 60, 70]
    yield "The panels with equal errors", [MICROSCOPE], [HANDHELD], 1, 0.95, [50]
    x, y = readings(1, 12, (5, 40), 0.3, 1.0, 0.05, 0.08, 2, 2)
    yield "Two readings a part by each instrument", x, y, None, 0.95, [20]
    x, y = readings(2, 15, (100, 900), -4, 1.02, 3, 5, 3, 2, 1)
    yield "Three readings against two, the ratio estimated", x, y, None, 0.95, [500]
    yield "Three readings against two, the ratio given", x, y, 2.5, 0.95, [500]
    x, y = readings(3, 30, (10, 12), 0, 1, 0.8, 0.8)
    yield "Errors as large as the parts' spread", x, y, 1, 0.95, []
    x, y = readings(4, 10, (1, 9), 20, -2, 0.2, 0.4)
    yield "A line that falls", x, y, 4, 0.95, [5]
    x, y = readings(5, 3, (1, 9), 0, 1, 0.1, 0.1)
    yield "Three parts", x, y, 1, 0.95, []
    x, y = readings(6, 4, (1, 9), 0, 1, 0.1, 0.1)
    yield "Four parts", x, y, 1, 0.8, []
    x, y = readings(7, 25, (1, 1.01), 0.002, 1, 0.0004, 0.0004, digits=5)
    yield "A billion off", [[float(f"{1e9 + v:.5f}") for v in x[0]]], [[float(f"{1e9 + v:.5f}") for v in y[0]]], 1, 0.95, []
    x, y = readings(11, 14, (1, 9), 0.1, 1.1, 0.05, 0.05)
    yield "Y near 1e-150", x, scaled(y, 1e-150), 1e-300, 0.95, []
    x, y = readings(8, 14, (1, 9), 0.1, 1.1, 0.05, 0.05)
    yield "Both near 1e140", scaled(x, 1e140), scaled(y, 1e140), 1, 0.95, []
    yield "Both near 1e-130", scaled(x, 1e-130), scaled(y, 1e-130), 2, 0.95, []
    yield "Nearly all the error in Y", x, y, 1e12, 0.95, []
    yield "Nearly all the error in X", x, y, 1e-12, 0.95, []
    yield "A steep line", x, scaled(y, 1e4), 1, 0.95, []
    x, y = readings(9, 60, (0, 100), 0, 0.97, 1, 1, digits=2)
    yield "Sixty parts at 99.99%", x, y, 1, 0.9999, [0, 100, 150]


def number(value):
    if isinstance(value, dict):
        return {key: number(own) for key, own in value.items()}
    if isinstance(value, (list, tuple)):
        return [number(own) for own in value]
    if value is None or isinstance(value, (bool, int, str)):
        return value
    return float(value)


def check(result, name):
    """What NIST prints, and SciPy's answer to the same question."""
    if name == "NIST Dataplot's Deming fit":
        # Dataplot's jackknife "estimate" and standard deviation, its intervals and its first point.
        for found, printed in [
            (result["constant"]["estimate"], "-0.08974"),
            (result["jackknifeConstant"]["se"], "1.72199"),
            (result["slope"]["estimate"], "1.00119"),
            (result["jackknifeSlope"]["se"], "0.18718"),
            (result["jackknifeConstant"]["corrected"], "-0.04481"),
            (result["jackknifeSlope"]["corrected"], "0.99766"),
            (result["jackknifeSlope"]["lower"], "0.56956"),
            (result["jackknifeSlope"]["upper"], "1.43283"),
            (result["jackknifeConstant"]["lower"], "-4.06066"),
            (result["jackknifeConstant"]["upper"], "3.88117"),
            (result["fittedX"][0], "7.784546"),
            (result["fits"][0], "7.704097"),
            (result["residuals"][0], "0.9813853"),
        ]:
            places = len(printed.split(".")[1])
            assert abs(found - mp.mpf(printed)) <= mp.mpf(10) ** -places * 0.51, (printed, found)
    return result


def by_scipy(x, y, delta):
    """SciPy's orthogonal distance regression, for a check of the slope to about 1e-7."""
    import warnings

    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        from scipy import odr

        data = odr.RealData(np.array(x), np.array(y), sx=1.0, sy=float(delta) ** 0.5)
        start = np.polyfit(x, y, 1)[::-1]
        return odr.ODR(data, odr.Model(lambda b, v: b[0] + b[1] * v), beta0=start, maxit=1000, sstol=1e-15, partol=1e-15).run().beta


def distance(result, delta, line):
    """The weighted squared distances of the points from a line, which its fit makes the least."""
    constant, slope = line
    return mp.fsum((b - constant - slope * a) ** 2 for a, b in zip(result["x"], result["y"])) / (delta + slope**2)


def main():
    out = []
    for name, x, y, ratio, confidence, at in cases():
        result = check(work(x, y, ratio, confidence, at), name)
        size = max(abs(float(v)) for v in result["x"] + result["y"])
        if 1e-3 < size < 1e6:
            delta = result["ratioOfAverages"]
            line = [m(v) for v in by_scipy([float(v) for v in result["x"]], [float(v) for v in result["y"]], delta)]
            own = (result["constant"]["estimate"], result["slope"]["estimate"])
            # SciPy iterates on finite-difference derivatives, so where the errors are as large as the
            # parts' spread it stops 1.2e-6 short; what settles it is the distance both minimize,
            # which must be no less at SciPy's line than at ours.
            assert abs(line[1] - own[1]) < 1e-5 * abs(own[1]), (name, line, own)
            assert distance(result, delta, own) <= distance(result, delta, line), name
        out.append(
            {
                "name": name,
                "input": {"x": x, "y": y, "ratio": ratio, "confidence": confidence, "at": at},
                "output": number(result),
            }
        )
    print(json.dumps({"cases": out}, indent=1, ensure_ascii=False))


if __name__ == "__main__":
    main()
