//! v1's `pythonParts.ts`: Python shared by several analysis scripts. Each script is written out whole,
//! so Show code always runs on its own; these strings keep the shared parts identical everywhere they
//! appear. `BINS_CODE`: histogram bars of equal width, centred on round numbers. `QUARTILES_CODE`:
//! quartiles at rank (n + 1)p. `BOX_CODE`: Tukey's whiskers and outliers. `MOMENTS_CODE`: the mean,
//! corrected by a second pass, and the standard deviation with n − 1. `ANDERSON_DARLING_P_CODE`: the
//! p-value of an Anderson-Darling A² against a normal with estimated mean and standard deviation.

use super::fill;

pub const BINS_CODE: &str = r#"def nice(raw):
    """1, 2 or 5 times a power of ten, at least raw."""
    power = 10 ** math.floor(math.log10(raw))
    for unit in (1, 2, 5, 10):
        if raw <= unit * power * (1 + 1e-9):
            return unit * power


def histogram(data, resolution):
    """Bars of equal width centred on round numbers: about √n of them (5 to 25), never narrower than
    the data's own resolution, so data recorded to 0.01 never leave every other bar empty. A value on
    the edge between two bars counts in the right one; one on the outer edge of the last bar, in it."""
    n = data.size
    if n == 0:
        return {"edges": [], "counts": []}
    lo, hi = data[0], data[-1]
    if hi > lo:
        width = max(nice((hi - lo) / min(25, max(5, math.ceil(math.sqrt(n))))), resolution)
        # Rounding the width up can leave fewer than 5 bars (0.03 becomes 0.05); then take the next
        # smaller round width (5 → 2, 2 → 1, 1 → 0.5), if the data's resolution allows it.
        smaller = float(f"{width * (0.4 if round(width / 10 ** math.floor(math.log10(width) + 1e-9)) == 5 else 0.5):.12g}")
        if round(hi / width) - round(lo / width) + 1 < 5 and smaller >= resolution * (1 - 1e-9):
            width = smaller
    else:
        width = max(resolution, nice(abs(lo) * 0.1) if lo else 1)
    first = round(lo / width) * width - width / 2
    bars = int(round((round(hi / width) * width + width / 2 - first) / width))
    # Edges rounded to the width's decimals: 25.01, not 25.009999999999998, so a value recorded as
    # 25.01 compares equal to the edge it sits on.
    digits = max(0, 1 - math.floor(math.log10(width)))
    edges = np.array([round(first + i * width, digits) for i in range(bars + 1)])
    index = np.searchsorted(edges, data, side="right") - 1
    counts = np.bincount(np.clip(index, 0, bars - 1), minlength=bars)
    return {"edges": edges, "counts": counts}
"#;

pub const QUARTILES_CODE: &str = r#"def quartiles(data):
    """Q1, median and Q3 at rank (n + 1)p of the sorted data, interpolating between neighbours
    (definition 6 of Hyndman and Fan, 1996; NIST/SEMATECH e-Handbook, section 7.2.6.2)."""
    return np.quantile(data, [0.25, 0.5, 0.75], method="weibull")
"#;

pub const BOX_CODE: &str = r#"def box(data, q1, q3):
    """Whiskers to the lowest and highest values within 1.5 × IQR of the box (Tukey, 1977); the
    values beyond them are outliers."""
    low_fence, high_fence = q1 - 1.5 * (q3 - q1), q3 + 1.5 * (q3 - q1)
    inside = data[(data >= low_fence) & (data <= high_fence)]
    return {
        "low": inside.min() if inside.size else q1,
        "high": inside.max() if inside.size else q3,
        "outliers": data[(data < low_fence) | (data > high_fence)],
    }
"#;

pub const MOMENTS_CODE: &str = r#"def mean_sd(data):
    """The mean, corrected by a second pass, and the standard deviation with n − 1. Deviations past
    2**128 or below 2**-128 in size are squared in units of a power of two, which is exact, so values
    near 1e200 or 1e-200 keep a standard deviation whose squares would overflow or underflow."""
    n = data.size
    if n == 0:
        return nan, nan
    mean = data.mean()
    mean += (data - mean).mean()
    d = data - mean
    finite = np.abs(d[np.isfinite(d)])
    largest = finite.max() if finite.size else 0.0
    k = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
    sd = math.ldexp(math.sqrt(np.sum(np.ldexp(d, k) ** 2) / (n - 1)), -k) if n > 1 else nan
    return mean, sd
"#;

pub const ANDERSON_DARLING_P_CODE: &str = r#"def anderson_darling_p(a2, n):
    """The p-value of A², from A*² = A²(1 + 0.75/n + 2.25/n²) (D'Agostino and Stephens, 1986, table 4.9)."""
    a = a2 * (1 + 0.75 / n + 2.25 / n**2)
    # The fitted curve for a >= 0.6 is far below 0.005 by a = 10 but turns up again past a ≈ 153.
    if a >= 10:
        return (0.005, "<")
    if a >= 0.6:
        p = math.exp(1.2937 - 5.709 * a + 0.0186 * a**2)
    elif a > 0.34:
        p = math.exp(0.9177 - 4.279 * a - 1.38 * a**2)
    elif a > 0.2:
        p = 1 - math.exp(-8.318 + 42.796 * a - 59.938 * a**2)
    else:
        p = 1 - math.exp(-13.436 + 101.14 * a - 223.73 * a**2)
    # Below 0.005 the approximation is too rough to give more than a bound.
    return (0.005, "<") if p < 0.005 else (min(p, 1.0), None)
"#;

/// Placeholders: `ANDERSON_DARLING_P_CODE`.
pub const ANDERSON_DARLING_CODE_TEMPLATE: &str = r#"def tails(z):
    """P(Z <= z) and P(Z > z) for a standard normal Z, each accurate far out in its own tail."""
    lower = np.array([0.5 * math.erfc(-v / math.sqrt(2)) for v in z])
    upper = np.array([0.5 * math.erfc(v / math.sqrt(2)) for v in z])
    return lower, upper


def anderson_darling(x, mean, sd):
    """A² against a normal with the sample mean and standard deviation (x in order)."""
    n = x.size
    lower, upper = tails((x - mean) / sd)
    i = np.arange(1, n + 1)
    return -n - np.sum((2 * i - 1) * (np.log(lower) + np.log(upper[::-1]))) / n


${ANDERSON_DARLING_P_CODE}"#;

/// The Anderson-Darling test against a normal with the sample mean and standard deviation (needs math
/// and NumPy).
pub fn anderson_darling_code() -> String {
    fill(ANDERSON_DARLING_CODE_TEMPLATE, &[("ANDERSON_DARLING_P_CODE", ANDERSON_DARLING_P_CODE)])
}
