//! Stat › ANOVA › Analysis of means: the Show-code Python that computes it with NumPy and SciPy,
//! step for step as the Rust engine does (statlab-engine's `anom.rs` and statlab-core's `anom.rs`),
//! the same data for the engine, and the reader that turns the engine's output into a "test" result
//! with its decision charts.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::graphs::{group_index, grouped_series};
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// The most points a chart takes, as the engine's `MOST_POINTS`.
pub const MOST_POINTS: usize = 100;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AnomSettings {
    /// The response (normal data) or the counts (binomial and Poisson data).
    pub column: usize,
    /// `normal`, `binomial` or `poisson`.
    pub distribution: String,
    pub factor: Option<usize>,
    pub factor2: Option<usize>,
    /// The size of every sample (binomial data).
    pub size: Option<f64>,
    pub alpha: f64,
}

/// The critical values, as statlab-core's `anom.rs` works them out: `anom_isf(alpha, k, nu)`, with
/// `math`, `np`, `integrate`, `optimize`, `special` and `stats`.
pub(super) const CRITICAL: &str = r#"

SQRT_2PI = math.sqrt(2 * math.pi)
# Where the head integral ends and the asymptotic series takes over.
SPLIT = 10.0
inf = math.inf


def outside_rule(e):
    """Nodes and weights for O(τ) = −2 ∫ₑ^∞ φ(u) cos(τu) du: Gauss-Legendre panels over [e, e + t_max],
    where φ(e + t)/φ(e) has fallen below e^−46."""
    nodes, weights = np.polynomial.legendre.leggauss(24)
    t_max = math.sqrt(e * e + 92) - e
    width = 1 / max(e / 4, 1)
    panels = max(math.ceil(t_max / width), 1)
    step = t_max / panels
    centers = (np.arange(panels) + 0.5) * step
    u = e + (centers[:, None] + 0.5 * step * nodes[None, :]).ravel()
    w = -2 * 0.5 * step * np.tile(weights, panels) * np.exp(-0.5 * u * u) / SQRT_2PI
    return u, w


def beyond_linear(x, k):
    """(1 + x)^k − 1 − kx for |x| ≤ 1/4, without cancelling when x is small: with y = k·ln(1 + x),
    it is (e^y − 1 − y) + k·(ln(1 + x) − x), each by its series."""
    log_gap = np.zeros_like(x)
    power = x * x
    for j in range(2, 60):
        log_gap = log_gap + power / j * (-1 if j % 2 == 0 else 1)
        power = power * x
    y = k * (x + log_gap)
    small = np.zeros_like(y)
    term = y * y / 2
    for j in range(3, 40):
        small = small + term
        term = term * y / j
    return np.where(np.abs(y) > 0.5, np.expm1(y) - y, small) + k * log_gap


def mills_series(z):
    """R(z) = Φ̄(z)/φ(z) by its asymptotic series Σ (−1)^j (2j − 1)!!/z^(2j+1), to its smallest term."""
    inverse = 1 / z
    inverse2 = inverse * inverse
    term = inverse
    total = term
    active = np.ones(np.shape(z), bool)
    for j in range(1, 200):
        nxt = -term * inverse2 * (2 * j - 1)
        active = active & ~((np.abs(nxt) >= np.abs(term)) | (np.abs(nxt) < 1e-19 * np.abs(total)))
        if not active.any():
            break
        term = np.where(active, nxt, term)
        total = total + np.where(active, nxt, 0)
    return total


def tail(e, k):
    """∫ over τ ≥ 10 of ĝ(τ)^k, ĝ = −φ(e)·2 Re[e^(ieτ) R(e − iτ)] = A + Ā: by the binomial theorem,
    the harmonics C(k, m)·A^m·Ā^(k−m), each with its conjugate, along vertical rays from 10."""
    phi = math.exp(-0.5 * e * e) / SQRT_2PI
    nodes, weights = np.polynomial.legendre.leggauss(16)

    def rule(f, a, b):
        center, half = 0.5 * (a + b), 0.5 * (b - a)
        return np.sum(f(center + half * nodes) * weights) * half

    lead = (-phi) ** k
    total = 0.0
    for m in range(k // 2 + 1, k + 1):
        omega = (2 * m - k) * e

        def f(sigma):
            phase = complex(math.cos(omega * SPLIT), math.sin(omega * SPLIT)) * np.exp(-omega * sigma)
            up = mills_series(e + sigma - 1j * SPLIT) ** m
            down = mills_series(e - sigma + 1j * SPLIT) ** (k - m)
            return 1j * phase * up * down

        ray, a, width = 0j, 0.0, min(1 / omega, 2.0)
        while True:
            part = rule(f, a, a + width)
            ray += part
            a += width
            width *= 1.5
            if (abs(part) <= 1e-20 * abs(ray) and a > 4 / omega) or a > 1e8:
                break
        total += 2 * math.comb(k, m) * lead * ray.real
    if k % 2 == 0:
        # ∫ from 10 to ∞ of |R(e − iτ)|^k, with τ = 10/x.
        g = lambda x: SPLIT / (x * x) * np.abs(mills_series(e - 1j * SPLIT / x)) ** k
        total += math.comb(k, k // 2) * lead * sum(rule(g, j / 8, (j + 1) / 8) for j in range(8)).real
    return total


def projection_sf(e, k):
    """Q_k(e): the chance that some coordinate of the projection of k independent standard normal
    values onto Σuᵢ = 0 is beyond ±e. The term of G^k − ĝ^k linear in O integrates to Bonferroni's
    sum 2k·Φ̄(e/w), w² = (k − 1)/k; only the rest, (G + O)^k − G^k − k·G^(k−1)·O, is integrated."""
    if k == 2:
        return special.erfc(max(e, 0.0))
    if e <= 0:
        return 1.0
    bonferroni = k * special.erfc(e * math.sqrt(k / (2 * k - 2)))
    if (k - 2) / (2 * (k - 1)) * e * e > 42:
        return min(bonferroni, 1.0)
    u, w = outside_rule(e)
    # Panels narrow enough for the harmonics up to k·e, 24 Gauss-Legendre points each.
    panels = max(math.ceil(SPLIT / min(0.5, 8 / (k * (e + 1)))), 8)
    nodes, weights = np.polynomial.legendre.leggauss(24)
    step = SPLIT / panels
    tau = ((np.arange(panels) + 0.5)[:, None] * step + 0.5 * step * nodes[None, :]).ravel()
    g = np.exp(-0.5 * tau * tau)
    o = np.cos(np.outer(tau, u)) @ w
    with np.errstate(all="ignore"):
        x = np.where(g > 0, o / np.where(g > 0, g, 1), np.inf)
        near = (g > 0) & (np.abs(o) <= 0.25 * g)
        rest = np.where(near, g ** k * beyond_linear(np.where(near, x, 0.0), k),
                        (g + o) ** k - g ** k - k * g ** (k - 1) * o)
    head = math.fsum(rest * np.tile(weights, panels) * 0.5 * step)
    phi = math.exp(-0.5 * e * e) / SQRT_2PI
    bound = 2.0 ** k * (1.1 * phi / SPLIT) ** k * SPLIT
    far = tail(e, k) if bound > 1e-18 * bonferroni else 0.0
    return min(max(bonferroni - math.sqrt(2 * k / math.pi) * (head + far), 0.0), 1.0)


def stirling_error(a):
    """ln Γ(a + 1) − (a + ½)·ln a + a − ln √(2π)."""
    if a > 15:
        a2 = a * a
        return (1 / 12 - (1 / 360 - (1 / 1260 - (1 / 1680 - 1 / (1188 * a2)) / a2) / a2) / a2) / a
    return math.lgamma(a + 1) - (a + 0.5) * math.log(a) + a - math.log(SQRT_2PI)


def log_scale_density(u, nu):
    """ln of the density of s = S/σ at s = e^u, per unit of u."""
    a = nu / 2
    return math.log(2) + 0.5 * math.log(a) - math.log(SQRT_2PI) - stirling_error(a) - a * (math.expm1(2 * u) - 2 * u)


def scale_edge(a, height, sign):
    """The u on the side of 0 that sign gives where a·(e^(2u) − 1 − 2u) reaches height."""
    h = lambda u: a * (math.expm1(2 * u) - 2 * u) - height
    far = sign * 0.5
    while h(far) < 0:
        far *= 2
        if abs(far) > 1e6:
            return far
    return optimize.brentq(h, 0.0, far, xtol=1e-12, rtol=4 * np.finfo(float).eps, maxiter=200)


def log_studentized(h, k, nu, log_q):
    """ln P(M > h) from ln Q_k(e): for ν = ∞ directly, else integrated over the scale's density."""
    w = math.sqrt((k - 1) / k)
    if nu == inf:
        return log_q(h * w)
    a = nu / 2
    height = 50 - max(log_q(h * w), -745.0)
    lo, hi = scale_edge(a, height, -1), scale_edge(a, height, 1)
    g = lambda u: math.exp(log_scale_density(u, nu) + log_q(h * w * math.exp(u)))
    value = integrate.quad(g, lo, hi, points=[0.0], epsabs=0, epsrel=1e-12, limit=500)[0]
    return min(math.log(value), 0.0) if value > 0 else -math.inf


class Fitted:
    """ln Q_k(e) + e²/(2w²), a smooth function of e, by Chebyshev series of degree 24 on pieces of
    [0, top] at most 1 wide."""

    def __init__(self, k, top, degree=24):
        self.top, self.curve, self.pieces = top, k / (2 * (k - 1)), []
        count = max(math.ceil(top), 1)
        edges = [top * j / count for j in range(count + 1)]
        j = np.arange(degree)
        x = np.cos(np.pi * (j + 0.5) / degree)
        for a, b in zip(edges, edges[1:]):
            es = a + 0.5 * (b - a) * (x + 1)
            values = np.array([math.log(max(projection_sf(e, k), 1e-300)) + self.curve * e * e for e in es])
            coefficients = [(2 if i else 1) / degree * math.fsum(values * np.cos(np.pi * i * (j + 0.5) / degree)) for i in range(degree)]
            self.pieces.append((a, b, coefficients))

    def log_q(self, e):
        if e >= self.top:
            return -1e300
        e = max(e, 0.0)
        a, b, coefficients = next((piece for piece in self.pieces if e <= piece[1]), self.pieces[-1])
        x = min(max(2 * (e - a) / (b - a) - 1, -1.0), 1.0)
        return min(np.polynomial.chebyshev.chebval(x, coefficients) - self.curve * e * e, 0.0)


def t_sf(t, nu):
    return stats.norm.sf(t) if nu == inf else stats.t.sf(t, nu)


def t_isf(tail_area, nu):
    return stats.norm.isf(tail_area) if nu == inf else stats.t.isf(tail_area, nu)


def anom_isf(alpha, k, nu):
    """The h with P(M > h) = α, between one deviation's t(α/2) and Bonferroni's t(α/(2k))."""
    if k == 2:
        return t_isf(alpha / 2, nu)
    low, high = t_isf(alpha / 2, nu) * (1 - 1e-9), t_isf(alpha / (2 * k), nu) * (1 + 1e-9)
    w = math.sqrt((k - 1) / k)
    if nu == inf:
        gap = lambda h: math.log(max(projection_sf(h * w, k), 1e-300)) - math.log(alpha)
    else:
        # The fit reaches the e where Q_k has fallen to α·e^−50.
        top = high * w
        while math.log(max(projection_sf(top, k), 1e-300)) > math.log(alpha) - 50 and top < 39:
            top *= 1.25
        fitted = Fitted(k, min(top, 39.0))
        gap = lambda h: log_studentized(h, k, nu, fitted.log_q) - math.log(alpha)
    return optimize.brentq(gap, low, high, xtol=1e-300, rtol=4 * np.finfo(float).eps, maxiter=200)
"#;

/// The rest of the analysis of means' helpers: Šidák's bound, the means and the charts.
const CHARTS: &str = r#"

def sidak(m, nu):
    """Šidák's t for m effects: t with tail (1 − (1 − α)^(1/m))/2."""
    return t_isf(-math.expm1(math.log1p(-alpha) / m) / 2, nu)


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly (the values and n copies of -m in one fsum): what
    rounding m leaves of the mean, with no noise from values that cancel."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """N, the mean (rounded, then corrected once by what that rounding leaves), what is left then, and the sum of squares about the exact mean."""
    n = len(data)
    if n == 0:
        return {"n": 0, "mean": nan, "correction": 0.0, "ss": nan}
    rough = math.fsum(data) / n
    mean = rough + remainder(data, rough)
    deviations = [v - mean for v in data]
    total = math.fsum(deviations)
    ss = max(math.fsum(d * d for d in deviations) - total * total / n, 0.0)
    return {"n": n, "mean": mean, "correction": remainder(data, mean), "ss": ss}


def exact(c):
    return c["mean"] + c["correction"]


shift = 0  # set when the values are worked in units of a power of two


def unit_shift(values):
    """The shift that brings values past 2**128 or below 2**-128 in size into [1, 2): worked in
    units of 2**-shift, their squares neither overflow nor underflow, and scaling by a power of two
    is exact. 0 for ordinary values."""
    largest = max((abs(v) for v in values), default=0.0)
    return -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0


def unit(v):
    """A result back in the data's units."""
    return None if v is None else math.ldexp(v, -shift)


def clipped(effect, points, n, center, lower, upper, h, method):
    points, lower, upper, center = [unit(v) for v in points], [unit(v) for v in lower], [unit(v) for v in upper], unit(center)
    outside = [p is not None and ((lo is not None and p < lo) or (hi is not None and p > hi)) for p, lo, hi in zip(points, lower, upper)]
    print(f"{effect}: center {center:.6g}, h {h:.6g} ({method}), {sum(outside)} of {len(points)} outside")
    return {"effect": effect, "points": points, "N": n, "center": center, "lower": lower, "upper": upper,
            "h": h, "method": method, "outside": outside}


def chart(effect, points, n, center, half, h, method):
    lower = [center - h * w if math.isfinite(w) else None for w in half]
    upper = [center + h * w if math.isfinite(w) else None for w in half]
    return clipped(effect, points, n, center, lower, upper, h, method)


def present(values):
    data = [v for v in values if not math.isnan(v)]
    if any(math.isinf(v) for v in data):
        raise ValueError("A value is too large to analyze.")
    return data
"#;

const ONE_FACTOR: &str = r#"
data = [present(values) for values in levels]
shift = unit_shift(v for values in data for v in values)
data = [[math.ldexp(v, shift) for v in values] for values in data]
summaries = [centred(values) for values in data]
used = [i for i, s in enumerate(summaries) if s["n"] > 0]
k = len(used)
if k < 2:
    raise ValueError("Analysis of means needs at least two levels with values.")
total = centred([v for i in used for v in data[i]])
N = total["n"]
if N <= k:
    raise ValueError("Analysis of means needs a level with at least two values, to estimate the spread.")
DF = N - k
S = math.sqrt(math.fsum(summaries[i]["ss"] for i in used) / DF)
sizes = [s["n"] for s in summaries]
if len(set(sizes[i] for i in used)) == 1 or k == 2:
    h, method = anom_isf(alpha, k, DF), "exact"
else:
    h, method = sidak(k, DF), "sidak"
half = [S * math.sqrt((N - n) / (N * n)) if n else nan for n in sizes]
points = [exact(s) if s["n"] else None for s in summaries]
result = {"charts": [chart("levels", points, sizes, exact(total), half, h, method)], "N": N, "S": unit(S), "DF": DF, "approximation": None}
"#;

const TWO_FACTORS: &str = r#"
a, b = len(cells), len(cells[0]) if cells else 0
if a < 2 or b < 2:
    raise ValueError("Analysis of means with two factors needs at least two levels of each.")
data = [[present(values) for values in row] for row in cells]
shift = unit_shift(v for row in data for values in row for v in values)
data = [[[math.ldexp(v, shift) for v in values] for values in row] for row in data]
n = len(data[0][0])
if any(len(values) != n for row in data for values in row):
    raise ValueError("Analysis of means with two factors needs the same number of values in every combination of their levels.")
if n < 2:
    raise ValueError("Analysis of means with two factors needs at least two values in each combination of levels.")
summaries = [[centred(values) for values in row] for row in data]
total = centred([v for row in data for values in row for v in values])
grand = exact(total)
DF = a * b * (n - 1)
mse = math.fsum(s["ss"] for row in summaries for s in row) / DF
cell = lambda i, j: exact(summaries[i][j])
# The factors' level means, as means of their cells' means, taken as deviations from the overall mean.
row_mean = [grand + math.fsum(cell(i, j) - grand for j in range(b)) / b for i in range(a)]
column_mean = [grand + math.fsum(cell(i, j) - grand for i in range(a)) / a for j in range(b)]
factor1 = chart("factor1", row_mean, [b * n] * a, grand, [math.sqrt(mse * (a - 1) / (a * b * n))] * a, anom_isf(alpha, a, DF), "exact")
factor2 = chart("factor2", column_mean, [a * n] * b, grand, [math.sqrt(mse * (b - 1) / (a * b * n))] * b, anom_isf(alpha, b, DF), "exact")
effects = [(cell(i, j) - row_mean[i]) - (column_mean[j] - grand) for i in range(a) for j in range(b)]
# Šidák's t over the effects that differ in size: when a factor has two levels they come in pairs
# of opposite sign, and with two of each the four are one, so t(α/2) is exact.
m, method = {(True, True): (1, "exact"), (True, False): (b, "sidak"), (False, True): (a, "sidak")}.get((a == 2, b == 2), (a * b, "sidak"))
h = t_isf(alpha / 2, DF) if m == 1 else sidak(m, DF)
interaction = chart("interaction", effects, [n] * (a * b), 0.0, [math.sqrt(mse * (a - 1) * (b - 1) / (a * b * n))] * (a * b), h, method)
result = {"charts": [factor1, factor2, interaction], "N": total["n"], "S": unit(math.sqrt(mse)), "DF": DF, "approximation": None}
"#;

const ATTRIBUTES: &str = r#"
for count in counts:
    if math.isnan(count):
        continue
    if count < 0 or count != math.floor(count) or not math.isfinite(count):
        raise ValueError("Counts must be whole numbers, at least 0.")
    if size is not None and count > size:
        raise ValueError("A count is larger than the sample size.")
kept = [None if math.isnan(count) else count for count in counts]
present_counts = [count for count in kept if count is not None]
k = len(present_counts)
if k < 2:
    raise ValueError("Analysis of means needs at least two samples.")
mean = math.fsum(present_counts) / k
# Both take h for a known σ, by the normal approximation.
h = anom_isf(alpha, k, inf)
shrink = math.sqrt((k - 1) / k)
if size is not None:
    pbar = mean / size
    points = [None if c is None else c / size for c in kept]
    center, half = pbar, math.sqrt(pbar * (1 - pbar) / size) * shrink
    approximation = size * pbar > 5 and size * (1 - pbar) > 5
    lower = [max(center - h * half, 0.0)] * len(kept)
    upper = [min(center + h * half, 1.0)] * len(kept)
else:
    points, center, half = kept, mean, math.sqrt(mean) * shrink
    approximation = mean >= 5
    lower = [max(center - h * half, 0.0)] * len(kept)
    upper = [center + h * half] * len(kept)
sizes = [int(size) if size is not None else 1] * len(kept)
result = {"charts": [clipped("samples", points, sizes, center, lower, upper, h, "exact")], "N": k, "S": None, "DF": None,
          "approximation": approximation}
"#;

/// The rows of a factor's levels (or two factors' combinations), as the worksheet groups them.
enum Data {
    Levels { names: Vec<String>, levels: Vec<Vec<CellValue>> },
    Cells { first: Vec<String>, second: Vec<String>, cells: Vec<Vec<Vec<CellValue>>> },
    Counts(Vec<CellValue>),
}

fn data_of(worksheet: &Worksheet, settings: &AnomSettings, regional: Regional, natural: Natural) -> Result<Data, String> {
    if settings.distribution != "normal" {
        return Ok(Data::Counts(values_of(worksheet, settings.column).to_vec()));
    }
    let too_many = |count: usize| format!("Analysis of means takes at most {MOST_POINTS} levels; there are {count}.");
    match settings.factor2 {
        None => {
            let (series, _) = grouped_series(worksheet, &[settings.column], settings.factor, regional, natural);
            let (names, levels): (Vec<String>, Vec<Vec<CellValue>>) =
                series.into_iter().map(|s| (s.group.unwrap_or_default(), s.values)).unzip();
            if levels.len() > MOST_POINTS {
                return Err(too_many(levels.len()));
            }
            Ok(Data::Levels { names, levels })
        }
        Some(second) => {
            let (Some(one), Some(two)) =
                (group_index(worksheet, settings.factor, regional, natural), group_index(worksheet, Some(second), regional, natural))
            else {
                return Err("Analysis of means with two factors needs both factor columns.".to_owned());
            };
            let (a, b) = (one.labels.len(), two.labels.len());
            if a * b > MOST_POINTS {
                return Err(too_many(a * b));
            }
            let values = values_of(worksheet, settings.column);
            let mut cells = vec![vec![Vec::new(); b]; a];
            for (row, (i, j)) in one.of.iter().zip(&two.of).enumerate() {
                if let (Some(i), Some(j)) = (i, j) {
                    cells[*i][*j].push(values.get(row).cloned().flatten());
                }
            }
            Ok(Data::Cells { first: one.labels, second: two.labels, cells })
        }
    }
}

/// The run of Analysis of means: its Python, its meta and the engine's input.
pub fn anom_script(worksheet: &Worksheet, settings: &AnomSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let data = data_of(worksheet, settings, regional, natural)?;
    let mut code = String::from(
        "# Analysis of means, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\nimport numpy as np\nfrom scipy import integrate, optimize, special, stats\n\nnan = float(\"nan\")\n",
    );
    code.push_str(&format!("\n# The significance level.\nalpha = {}\n", js::number_to_string(settings.alpha)));
    let response = variable_name(worksheet, settings.column);
    let factor = |column: Option<usize>| column.map(|column| variable_name(worksheet, column));
    let (body, input, decimals, extra) = match &data {
        Data::Levels { names, levels } => {
            let lines: Vec<String> = levels.iter().map(|values| format!("    [\n{}\n    ],", python_values(values))).collect();
            code.push_str(&format!(
                "\n# Each level's name and values (nan marks a missing value).\nnames = {}\nlevels = [\n{}\n]\n",
                json_texts(names),
                lines.join("\n")
            ));
            let input = json!({
                "distribution": "normal",
                "alpha": settings.alpha,
                "levels": levels.iter().map(|values| engine_values(values)).collect::<Vec<_>>(),
            });
            (ONE_FACTOR, input, data_decimals(levels.iter().flatten()), json!({ "names": names }))
        }
        Data::Cells { first, second, cells } => {
            let rows: Vec<String> = cells
                .iter()
                .map(|row| {
                    let cells: Vec<String> =
                        row.iter().map(|values| format!("        [\n    {}\n        ],", python_values(values))).collect();
                    format!("    [\n{}\n    ],", cells.join("\n"))
                })
                .collect();
            code.push_str(&format!(
                "\n# The levels of each factor, and the values of each combination, by the first factor's level\n# and then the second's (nan marks a missing value).\nfirst = {}\nsecond = {}\ncells = [\n{}\n]\n",
                json_texts(first),
                json_texts(second),
                rows.join("\n")
            ));
            let input = json!({
                "distribution": "normal",
                "alpha": settings.alpha,
                "cells": cells.iter().map(|row| row.iter().map(|values| engine_values(values)).collect::<Vec<_>>()).collect::<Vec<_>>(),
            });
            (TWO_FACTORS, input, data_decimals(cells.iter().flatten().flatten()), json!({ "first": first, "second": second }))
        }
        Data::Counts(counts) => {
            code.push_str(&format!(
                "\n# Each sample's count (nan marks a missing one) and, for binomial data, the size of every sample.\ncounts = [\n{}\n]\nsize = {}\n",
                python_values(counts),
                settings.size.map_or_else(|| "None".to_owned(), js::number_to_string)
            ));
            let mut input = json!({ "distribution": settings.distribution, "alpha": settings.alpha, "counts": engine_values(counts) });
            if let Some(size) = settings.size {
                input["size"] = json!(size);
            }
            (ATTRIBUTES, input, if settings.distribution == "binomial" { 3 } else { 0 }, json!({}))
        }
    };
    code.push_str(CRITICAL);
    code.push_str(CHARTS);
    code.push_str(body);
    let mut meta = json!({
        "distribution": settings.distribution,
        "alpha": settings.alpha,
        "response": response,
        "factor": factor(settings.factor),
        "factor2": factor(settings.factor2),
        "decimals": decimals,
        "size": settings.size,
    });
    if let (Some(meta), Some(extra)) = (meta.as_object_mut(), extra.as_object()) {
        meta.extend(extra.clone());
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &Value) -> Value {
    m("anomName", &[("name", text.clone())])
}

/// One chart's title, axes and point labels, and its table's first column heading.
struct Labels {
    title: Value,
    x_title: Value,
    y_title: Value,
    points: Vec<Value>,
    head: Value,
}

fn labels_of(meta: &Value, effect: &str, count: usize) -> Option<Labels> {
    let response = meta["response"].clone();
    let texts = |key: &str| -> Option<Vec<Value>> { meta[key].as_array().cloned() };
    Some(match effect {
        "levels" => Labels {
            title: m("anomChartLevels", &[("response", response.clone())]),
            x_title: name(&meta["factor"]),
            y_title: m("anomYMean", &[("response", response)]),
            points: texts("names")?,
            head: name(&meta["factor"]),
        },
        "factor1" | "factor2" => {
            let (key, list) = if effect == "factor1" { ("factor", "first") } else { ("factor2", "second") };
            Labels {
                title: m("anomChartFactor", &[("factor", meta[key].clone()), ("response", response.clone())]),
                x_title: name(&meta[key]),
                y_title: m("anomYMean", &[("response", response)]),
                points: texts(list)?,
                head: name(&meta[key]),
            }
        }
        "interaction" => {
            let (first, second) = (texts("first")?, texts("second")?);
            let points = first
                .iter()
                .flat_map(|a| second.iter().map(move |b| json!(format!("{} × {}", a.as_str().unwrap_or(""), b.as_str().unwrap_or("")))))
                .collect();
            Labels {
                title: m(
                    "anomChartInteraction",
                    &[("first", meta["factor"].clone()), ("second", meta["factor2"].clone()), ("response", response)],
                ),
                x_title: m("anomCombination", &[("first", meta["factor"].clone()), ("second", meta["factor2"].clone())]),
                y_title: p("anomYEffect"),
                points,
                head: m("anomCombination", &[("first", meta["factor"].clone()), ("second", meta["factor2"].clone())]),
            }
        }
        _ => {
            let binomial = meta["distribution"] == "binomial";
            Labels {
                title: m(if binomial { "anomChartBinomial" } else { "anomChartPoisson" }, &[("response", response)]),
                x_title: p("anomSample"),
                y_title: p(if binomial { "anomYProportion" } else { "anomYCount" }),
                points: (1..=count).map(|i| json!(i.to_string())).collect(),
                head: p("anomSample"),
            }
        }
    })
}

/// An Analysis of means result, from the engine's output and the builder's meta.
pub fn read_anom(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let alpha_value = meta["alpha"].as_f64()?;
    let alpha = num("number", &json!(alpha_value));
    let distribution = meta["distribution"].as_str()?;
    let normal = distribution == "normal";
    let (mut tables, mut readings, mut charts) = (Vec::new(), Vec::new(), Vec::new());
    readings.push(m("anomHypotheses", &[("alpha", alpha.clone())]));
    if !meta["factor2"].is_null() {
        readings.push(p("anomInteractionEffects"));
    }
    let mut summary = Vec::new();
    let mut told = Vec::new();
    for chart in value["charts"].as_array()? {
        let effect = chart["effect"].as_str()?;
        let points = chart["points"].as_array()?;
        let (lower, upper, outside, sizes) =
            (chart["lower"].as_array()?, chart["upper"].as_array()?, chart["outside"].as_array()?, chart["N"].as_array()?);
        let labels = labels_of(&meta, effect, points.len())?;
        if [lower.len(), upper.len(), outside.len(), sizes.len(), labels.points.len()].iter().any(|&len| len != points.len()) {
            return None;
        }
        let mut rows = Vec::new();
        let mut beyond = Vec::new();
        for i in 0..points.len() {
            let out = outside[i].as_bool()?;
            if out {
                beyond.push(labels.points[i].as_str().unwrap_or("").to_owned());
            }
            let mut row = vec![labels.points[i].clone()];
            if normal {
                row.push(sizes[i].clone());
            }
            row.extend([points[i].clone(), lower[i].clone(), upper[i].clone(), if out { p("anomOutsideYes") } else { json!("") }]);
            rows.push(row);
        }
        let mut columns = vec![(labels.head.clone(), "text")];
        if normal {
            columns.push((p("testN"), "count"));
        }
        columns.extend([
            (labels.y_title.clone(), "stat"),
            (p("anomLowerLimit"), "stat"),
            (p("anomUpperLimit"), "stat"),
            (p("anomOutside"), "text"),
        ]);
        tables.push(table(labels.title.clone(), &columns, rows));
        let h = num("sig6", &chart["h"]);
        told.push(crate::views::plain::anova::AnomChart {
            title: labels.title.clone(),
            outside: beyond.clone(),
            center: chart["center"].clone(),
            h: chart["h"].clone(),
            sidak: chart["method"] == "sidak",
        });
        summary.push(vec![
            labels.title.clone(),
            chart["center"].clone(),
            chart["h"].clone(),
            p(if chart["method"] == "sidak" { "anomMethodSidak" } else { "anomMethodExact" }),
        ]);
        readings.push(if beyond.is_empty() {
            m("anomNoneOutside", &[("chart", labels.title.clone()), ("alpha", alpha.clone())])
        } else if beyond.len() == 1 {
            m(
                "anomOneOutside",
                &[
                    ("chart", labels.title.clone()),
                    ("points", json!(points.len().to_string())),
                    ("names", json!(beyond.join(", "))),
                    ("alpha", alpha.clone()),
                ],
            )
        } else {
            m(
                "anomSomeOutside",
                &[
                    ("chart", labels.title.clone()),
                    ("count", json!(beyond.len().to_string())),
                    ("points", json!(points.len().to_string())),
                    ("names", json!(beyond.join(", "))),
                    ("alpha", alpha.clone()),
                ],
            )
        });
        if chart["method"] == "sidak" {
            readings.push(m(
                if effect == "interaction" { "anomSidakInteraction" } else { "anomSidakUnequal" },
                &[("chart", labels.title.clone()), ("h", h)],
            ));
        }
        charts.push(json!({
            "title": labels.title,
            "xTitle": labels.x_title,
            "yTitle": labels.y_title,
            "labels": labels.points,
            "points": points,
            "center": chart["center"],
            "lower": lower,
            "upper": upper,
        }));
    }
    tables.insert(
        0,
        table(
            p("anomSummary"),
            &[(p("anomChart"), "text"), (p("anomCenter"), "stat"), (p("anomH"), "sig6"), (p("anomMethod"), "text")],
            summary,
        ),
    );
    if normal {
        readings.push(m("anomPooled", &[("s", num("sig6", &value["S"])), ("df", num("count", &value["DF"]))]));
    } else {
        readings.push(p("anomKnownSigma"));
        if value["approximation"] == json!(false) {
            readings.push(p(if distribution == "binomial" { "anomApproximationBinomial" } else { "anomApproximationPoisson" }));
        }
    }
    let terms = [("anomSummary", "glossaryAnomLimits"), ("anomH", "glossaryAnomH"), ("anomMethodSidak", "glossaryAnomSidak")];
    let (plain, details) = crate::views::plain::anova::anom_story(&meta, &value, &told);
    let result = json!({
        "kind": "test",
        "command": "stat.anova.means",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use crate::views::result_view;
    use crate::views::results::AnalysisResult;
    use statlab_data::regional::DEFAULT_REGIONAL;

    fn view(meta: Value, output: Value) -> (Value, crate::views::ResultView, crate::views::ResultView) {
        let read = read_anom(&statlab_data::json::from_serde(&meta), Some(&statlab_data::json::from_serde(&output))).expect("read");
        let result = statlab_data::json::to_serde(&read);
        let typed = AnalysisResult::from_value(&result).expect("a known test result");
        (result, result_view(&typed, DEFAULT_REGIONAL, Lang::En), result_view(&typed, DEFAULT_REGIONAL, Lang::Es))
    }

    fn chart(effect: &str, points: &[f64], center: f64, half: f64, method: &str) -> Value {
        let outside: Vec<bool> = points.iter().map(|p| (p - center).abs() > half).collect();
        json!({
            "effect": effect, "points": points, "N": vec![5; points.len()], "center": center,
            "lower": vec![center - half; points.len()], "upper": vec![center + half; points.len()],
            "h": 2.9, "method": method, "outside": outside,
        })
    }

    #[test]
    fn reads_one_factor_into_a_table_a_chart_and_its_reading() {
        let meta = json!({
            "distribution": "normal", "alpha": 0.05, "response": "Etch rate", "factor": "Power", "factor2": null,
            "decimals": 0, "size": null, "names": ["160", "180", "200", "220"],
        });
        let output = json!({
            "charts": [chart("levels", &[551.2, 587.4, 625.4, 707.0], 617.75, 20.7, "exact")],
            "N": 20, "S": 18.27, "DF": 16, "approximation": null,
        });
        let (result, english, spanish) = view(meta, output);
        assert_eq!(result["charts"][0]["labels"], json!(["160", "180", "200", "220"]));
        assert_eq!(english.graphs.len(), 1);
        assert_eq!(english.graphs[0].title, "Analysis of means for Etch rate");
        assert_eq!(spanish.graphs[0].title, "Análisis de medias de Etch rate");
        let explain = english.explain.join(" ");
        assert!(explain.contains("3 of the 4 points are outside the decision limits (160, 180, 220)"), "{explain}");
        assert!(explain.contains("S = 18.27"), "{explain}");
        // The decision limits table, then the levels' table with N and the outside flags.
        assert_eq!(english.tables.len(), 2);
        assert_eq!(
            english.tables[1].table.head,
            ["Power", "N", "Mean of Etch rate", "Lower decision limit", "Upper decision limit", "Outside"]
        );
        assert_eq!(english.tables[1].table.rows[2][5], "");
        assert_eq!(english.tables[1].table.rows[3][5], "Yes");
        // The view's drawing marks the points outside as alarms, without a test's number.
        let parts = |name: &str| english.graphs[0].drawing.shapes.iter().filter(|shape| shape.part.as_deref() == Some(name)).count();
        assert_eq!(parts("alarm"), 3);
        assert_eq!(parts("alarm-tests"), 0);
    }

    #[test]
    fn reads_two_factors_with_the_interactions_bound() {
        let meta = json!({
            "distribution": "normal", "alpha": 0.01, "response": "Yield", "factor": "Shift", "factor2": "Temperature",
            "decimals": 1, "size": null, "first": ["1", "2"], "second": ["10", "20", "30"],
        });
        let output = json!({
            "charts": [
                chart("factor1", &[50.0, 50.5], 50.25, 1.0, "exact"),
                chart("factor2", &[50.1, 50.3, 50.35], 50.25, 1.0, "exact"),
                chart("interaction", &[0.5, -0.2, -0.3, -0.5, 0.2, 0.3], 0.0, 0.8, "sidak"),
            ],
            "N": 18, "S": 0.9, "DF": 12, "approximation": null,
        });
        let (result, english, _) = view(meta, output);
        assert_eq!(result["charts"][2]["labels"][4], json!("2 × 20"));
        assert_eq!(english.graphs.len(), 3);
        assert_eq!(english.graphs[2].title, "Interaction of Shift and Temperature on Yield");
        let explain = english.explain.join(" ");
        assert!(explain.contains("Šidák's bound over the interaction effects"), "{explain}");
    }

    #[test]
    fn warns_when_the_normal_approximation_is_weak() {
        let meta = json!({
            "distribution": "binomial", "alpha": 0.05, "response": "Defectives", "factor": null, "factor2": null,
            "decimals": 3, "size": 20,
        });
        let output = json!({
            "charts": [chart("samples", &[0.05, 0.1, 0.0], 0.05, 0.12, "exact")],
            "N": 3, "S": null, "DF": null, "approximation": false,
        });
        let (result, english, spanish) = view(meta, output);
        assert_eq!(result["charts"][0]["labels"], json!(["1", "2", "3"]));
        let explain = english.explain.join(" ");
        assert!(explain.contains("every point is inside the decision limits"), "{explain}");
        assert!(explain.contains("n·p̄ and n·(1 − p̄) above 5"), "{explain}");
        assert!(spanish.explain.join(" ").contains("lee los límites con cuidado"));
        assert_eq!(english.tables[1].table.head[1], "Proportion");
    }

    #[test]
    fn refuses_an_output_whose_points_do_not_match_its_levels() {
        let meta = json!({
            "distribution": "normal", "alpha": 0.05, "response": "Y", "factor": "F", "factor2": null,
            "decimals": 0, "size": null, "names": ["A", "B", "C"],
        });
        let output =
            json!({ "charts": [chart("levels", &[1.0, 2.0], 1.5, 1.0, "exact")], "N": 4, "S": 1.0, "DF": 2, "approximation": null });
        assert!(read_anom(&statlab_data::json::from_serde(&meta), Some(&statlab_data::json::from_serde(&output))).is_none());
    }
}
