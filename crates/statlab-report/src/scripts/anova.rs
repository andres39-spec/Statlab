//! Stat › ANOVA › One-way ANOVA: the Show-code Python that computes it with NumPy and SciPy, step
//! for step as the Rust engine does (statlab-engine's `anova.rs`), the same data for the engine,
//! and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::graphs::grouped_series;
use super::{Built, Natural, PythonScript, json_texts, py_bool, values_of};

/// The most levels an analysis takes: every pair of them is compared.
pub const MOST_LEVELS: usize = 30;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct AnovaSettings {
    /// The response, when `factor` gives the levels; else one column per level.
    pub columns: Vec<usize>,
    pub factor: Option<usize>,
    pub equal_variances: bool,
    pub level: f64,
    /// `tukey`, `fisher`, `dunnett` and `hsu` with equal variances, `games-howell` without.
    pub comparisons: Vec<String>,
    /// Dunnett's control, a level by its name (the first by default), and which differences from it
    /// are looked for: `not-equal` (the default), `greater` or `less`.
    pub control: Option<String>,
    pub alternative: Option<String>,
    /// Hsu's best mean: `largest` (the default) or `smallest`.
    pub best: Option<String>,
}

const CODE: &str = r#"

alpha = 1 - level
root2 = math.sqrt(2)


def remainder(data, m):
    """(sum(data) - n*m)/n, the sum taken exactly (the values and n copies of -m in one fsum): what
    rounding m leaves of the mean, with no noise from values that cancel."""
    return math.fsum([*data, *[-m] * len(data)]) / len(data)


def centred(data):
    """N, the mean (rounded, then corrected once by what that rounding leaves), what is left then, and the sum of squares about the exact mean, which keeps its digits for values
    such as 1e12 that differ in their 13th digit."""
    n = len(data)
    if n == 0:
        return {"n": 0, "mean": nan, "correction": 0.0, "ss": nan}
    rough = math.fsum(data) / n
    mean = rough + remainder(data, rough)
    deviations = [v - mean for v in data]
    total = math.fsum(deviations)
    ss = max(math.fsum(d * d for d in deviations) - total * total / n, 0.0)
    return {"n": n, "mean": mean, "correction": remainder(data, mean), "ss": ss}


def t_isf(tail, df):
    """The t with P(T > t) = tail on df degrees of freedom."""
    return -stats.t.ppf(tail, df)


def range_tail(w, k):
    """P(R > w) for the range of k standard normal values, its upper tail integrated directly."""
    if w <= 0:
        return 1.0

    def f(z):
        up = special.ndtr(-z)
        if up == 0:
            return 0.0
        r = special.ndtr(-z - w) / up
        spread = 1.0 if r >= 1 else -math.expm1((k - 1) * math.log1p(-r))
        return math.exp(-z * z / 2) / math.sqrt(2 * math.pi) * up ** (k - 1) * spread

    c = -w / 2
    edges = [-math.inf, c - 8, c, c + 8, math.inf]
    return k * math.fsum(integrate.quad(f, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_sf(q, k, df):
    """P(Q > q) for the studentized range of k means; with 2 means Q is |T|*sqrt(2) exactly. Integrated
    over the scale's density here, since SciPy's studentized_range.sf, 1 minus its distribution function,
    loses digits in the far tail (4% at 4e-10 with 6 degrees of freedom)."""
    if k == 2:
        return 2 * stats.t.sf(q / root2, df)
    if q <= 0:
        return 1.0
    half = df / 2
    log_c = math.log(2) + half * math.log(half) - special.gammaln(half)

    def g(s):
        if s <= 0:
            return 0.0
        return math.exp(log_c + (df - 1) * math.log(s) - half * s * s) * range_tail(q * s, k)

    sd = 1 / math.sqrt(2 * df)
    points = sorted({m / q for m in (1, 2, 4, 8, 16)} | {1 + j * sd for j in (-6, -3, -1, 0, 1, 3, 6, 12) if 1 + j * sd > 0})
    edges = [0.0] + points + [math.inf]
    return math.fsum(integrate.quad(g, a, b, epsabs=0, epsrel=2e-14, limit=200, full_output=1)[0] for a, b in zip(edges, edges[1:]))


def range_cdf(q, k, df):
    if k == 2:
        return 1 - 2 * stats.t.sf(q / root2, df)
    return stats.studentized_range.cdf(q, k, df)


def range_isf(tail, k, df):
    """Tukey's critical value: the q with P(Q > q) = tail."""
    if k == 2:
        return root2 * t_isf(tail / 2, df)
    return stats.studentized_range.ppf(1 - tail, k, df)


def letters(index):
    """A, B, ..., Z, AA, AB, ... as a spreadsheet's columns."""
    out = ""
    index += 1
    while index:
        index, rest = divmod(index - 1, 26)
        out = chr(65 + rest) + out
    return out


def grouping(means, pairs):
    """Each level's letters: the levels from the largest mean to the smallest, and Piepho's (2004)
    insert-and-absorb algorithm, so two levels share a letter exactly when their difference is not
    significant at alpha. None past 200 columns of letters."""
    order = sorted(range(len(means)), key=lambda i: (-means[i], i))
    rank = {level: r for r, level in enumerate(order)}
    significant = sorted((min(rank[i], rank[j]), max(rank[i], rank[j])) for i, j, p in pairs if p < alpha)
    columns = [list(range(len(means)))]
    for a, b in significant:
        split = []
        for column in columns:
            if a in column and b in column:
                split += [[x for x in column if x != b], [x for x in column if x != a]]
            else:
                split.append(column)
        columns = [c for i, c in enumerate(split)
                   if not any(set(c) <= set(o) and (len(c) < len(o) or j < i) for j, o in enumerate(split) if j != i)]
        if len(columns) > 200:
            return None
    columns.sort()
    # Past 26 columns a level's letters are separated by spaces, so A and AA are not read as AAA.
    separator = " " if len(columns) > 26 else ""
    return [separator.join(letters(c) for c, column in enumerate(columns) if rank[level] in column) for level in range(len(means))]


"#;

/// The functions behind Dunnett's and Hsu's comparisons, in the script only when it makes them.
pub(super) const DUNNETT_CODE: &str = r#"# Gauss-Legendre points and weights on [-1, 1].
NODES, WEIGHTS = np.polynomial.legendre.leggauss(24)


def largest_tail(w, sizes, control, two):
    """P(some comparison passes w) at each of the values w = c*s: the integral over the control's part z of
    the normal density times 1 - prod(1 - q), q each comparison's chance given z, since given z the
    comparisons are independent. 24 Gauss-Legendre points in panels no wider than the narrowest q needs."""
    groups = [(math.sqrt(n / (n + control)), math.sqrt(control / (n + control)), sizes.count(n)) for n in sorted(set(sizes))]
    w = np.minimum(w, 40.0)
    high = np.sqrt(w * w + 90)
    low = np.maximum(groups[0][0] * w - 10, 0.0 if two else -high)
    panels = math.ceil(np.max(high - low) / min(1.5, 3 * groups[-1][1]))
    half = (high - low) / (2 * panels)
    z = low[:, None, None] + half[:, None, None] * (2 * np.arange(panels)[:, None] + 1 + NODES)
    held = np.zeros_like(z)
    with np.errstate(divide="ignore"):
        for lam, rest, count in groups:
            q = special.ndtr((lam * z - w[:, None, None]) / rest)
            if two:
                q = np.minimum(q + special.ndtr((-lam * z - w[:, None, None]) / rest), 1)
            held += count * np.log1p(-q)
    inside = np.exp(-z * z / 2) / math.sqrt(2 * math.pi) * -np.expm1(held)
    return (2 if two else 1) * half * (inside @ WEIGHTS).sum(axis=1)


def dunnett_sf(c, sizes, control, df, two):
    """P(some T > c), two-sided P(some |T| > c), for the comparisons of levels of these sizes with one
    control on df degrees of freedom: Dunnett's adjusted p-value, by the double integral itself, over s,
    the pooled standard deviation in units of the true one, too (SciPy's dunnett takes random points,
    and keeps three or four digits)."""
    if len(sizes) == 1:
        return 2 * stats.t.sf(c, df) if two else stats.t.sf(c, df)
    if two and c <= 0:
        return 1.0
    # The pieces end about the peak of the tail's s^(df-1) exp(-(df + c^2)s^2/2) and that of the density.
    peak, spread = math.sqrt(df / (df + max(c, 0.0) ** 2)), 1 / math.sqrt(2 * df)
    points = {a * (1 + j * spread) for a in (peak, 1.0) for j in (-9, -5, -2, 0, 2, 5, 9, 14) if 1 + j * spread > 0}
    edges = np.array([0.0, *sorted(points)])
    s = ((edges[:-1] + edges[1:])[:, None] / 2 + np.diff(edges)[:, None] / 2 * NODES).ravel()
    weights = (np.diff(edges)[:, None] / 2 * WEIGHTS).ravel()
    log_density = math.log(2) + df / 2 * math.log(df / 2) - special.gammaln(df / 2) + (df - 1) * np.log(s) - df / 2 * s * s
    return math.fsum(weights * np.exp(log_density) * largest_tail(c * s, sizes, control, two))


def dunnett_isf(tail, sizes, control, df, two):
    """Dunnett's critical value: the c whose dunnett_sf is tail, between one comparison's and Bonferroni's."""
    def one(a):
        return t_isf(a / 2 if two else a, df)

    if len(sizes) == 1:
        return one(tail)
    return optimize.brentq(lambda c: math.log(dunnett_sf(c, sizes, control, df, two) / tail),
                           one(tail) - 1e-6, one(tail / len(sizes)) + 1e-6, xtol=1e-14, rtol=1e-14)


"#;

const ANALYSIS_CODE: &str = r#"# Values past 2**128 or below 2**-128 in size are worked in units of 2**-shift, a power of two, so
# that their squares neither overflow nor underflow; scaling by a power of two is exact, and unit()
# takes a result back to the data's units (twice over for a sum of squares).
largest = max((abs(v) for values in levels for v in values if math.isfinite(v)), default=0.0)
shift = -math.floor(math.log2(largest)) if largest and not 2.0 ** -128 <= largest <= 2.0 ** 128 else 0
levels = [[math.ldexp(v, shift) for v in values] for values in levels]


def unit(v, power=1):
    """A result back in the data's units: infinite where it is past the largest double."""
    try:
        return math.ldexp(v, -power * shift)
    except OverflowError:
        return math.copysign(math.inf, v)


summaries = [centred([v for v in values if not math.isnan(v)]) for values in levels]
used = [i for i, s in enumerate(summaries) if s["n"] > 0]
k = len(used)
if k < 2:
    raise ValueError("One-way ANOVA needs at least two levels with values.")
everything = [v for i in used for v in levels[i] if not math.isnan(v)]
if any(math.isinf(v) for v in everything):
    raise ValueError("A value is too large to analyze.")
total = centred(everything)
N = total["n"]
# A spread no larger than a few units in the last place of the values is rounding, not variation
# (0.1 + 0.2 against 0.3), so it is 0: then the means differ by rounding too.
noise = 4 * math.ulp(1.0) * max(abs(v) for v in everything)


def rounding(s):
    return s["n"] >= 2 and math.sqrt(s["ss"] / (s["n"] - 1)) <= noise


for i in used:
    if rounding(summaries[i]):
        summaries[i]["ss"] = 0.0
flat = rounding(total)
if flat:
    total["ss"] = 0.0


def gap(s, base):
    """A mean's distance from another, from their rounded means and corrections."""
    return (s["mean"] - base["mean"]) + (s["correction"] - base["correction"])


# The analysis of variance.
ss_within = math.fsum(summaries[i]["ss"] for i in used)
ss_between = 0.0 if flat else math.fsum(summaries[i]["n"] * gap(summaries[i], total) * gap(summaries[i], total) for i in used)
ss_total = total["ss"]
df_between, df_within = k - 1, N - k
ms_between = ss_between / df_between
ms_within = ss_within / df_within if df_within > 0 else nan
if math.isnan(ms_within):
    F = p = nan
elif ms_within == 0:
    F, p = (math.inf, 0.0) if ms_between > 0 else (nan, nan)
else:
    F = ms_between / ms_within
    p = stats.f.sf(F, df_between, df_within)
S = math.sqrt(ms_within)
r2 = ss_between / ss_total if ss_total > 0 else nan
r2_adj = 1 - ms_within / (ss_total / (N - 1)) if ss_total > 0 else nan
r2_pred = nan
if ss_total > 0 and all(summaries[i]["n"] >= 2 for i in used):
    # PRESS: a value's leverage in its own level is 1/n.
    press = math.fsum((summaries[i]["n"] / (summaries[i]["n"] - 1)) * (summaries[i]["n"] / (summaries[i]["n"] - 1)) * summaries[i]["ss"]
                      for i in used)
    r2_pred = 1 - press / ss_total
print(f"F {F:.6g} on {df_between} and {df_within} degrees of freedom, P-value {p:.6g}; S {unit(S):.6g}, R-sq {r2:.4%}")

# Each level's mean and confidence interval.
within_t = t_isf(alpha / 2, df_within) if df_within > 0 else nan
rows = []
for name, s in zip(names, summaries):
    n = s["n"]
    sd = math.sqrt(s["ss"] / (n - 1)) if n >= 2 else nan
    lower = upper = nan
    if n > 0 and equal_variances and df_within > 0:
        half = within_t * S / math.sqrt(n)
        lower, upper = s["mean"] - half, s["mean"] + half
    elif n >= 2 and not equal_variances:
        half = t_isf(alpha / 2, n - 1) * sd / math.sqrt(n)
        lower, upper = s["mean"] - half, s["mean"] + half
    row = {"N": n, "mean": unit(s["mean"]), "stdev": unit(sd), "lower": unit(lower), "upper": unit(upper)}
    rows.append(row)
    print(f"{name}: N {n}, mean {row['mean']:.6g}, StDev {row['stdev']:.6g}, CI ({row['lower']:.6g}, {row['upper']:.6g})")

# Welch's test, when the variances are not assumed equal.
welch = None
if not equal_variances:
    welch = {"DF": [k - 1, nan], "F": nan, "p": nan}
    chosen = [summaries[i] for i in used]
    if all(s["n"] >= 2 and s["ss"] > 0 for s in chosen):
        w = [s["n"] / (s["ss"] / (s["n"] - 1)) for s in chosen]
        W = math.fsum(w)
        base = chosen[0]
        offsets = [(s["mean"] - base["mean"]) + s["correction"] - base["correction"] for s in chosen]
        weighted = math.fsum(wi * o for wi, o in zip(w, offsets)) / W
        A = math.fsum(wi * (o - weighted) * (o - weighted) for wi, o in zip(w, offsets)) / (k - 1)
        lam = math.fsum((1 - wi / W) * (1 - wi / W) / (s["n"] - 1) for wi, s in zip(w, chosen))
        Fw = A / (1 + 2 * (k - 2) * lam / (k * k - 1))
        df2 = (k * k - 1) / (3 * lam)
        welch = {"DF": [k - 1, df2], "F": Fw, "p": stats.f.sf(Fw, k - 1, df2)}
        print(f"Welch's test: F {Fw:.6g} on {k - 1} and {df2:.6g} degrees of freedom, P-value {welch['p']:.6g}")

"#;

/// Dunnett's and Hsu's comparisons themselves, on the analysis's summaries.
const DUNNETT_COMPARISONS: &str = r#"
def standard_error(i, j):
    return S * math.sqrt(1 / summaries[i]["n"] + 1 / summaries[j]["n"])


def with_control():
    """Dunnett's comparisons: each level's mean less the control's."""
    others = [j for j in used if j != control]
    n, sizes, two = summaries[control]["n"], [summaries[j]["n"] for j in others], alternative == "not-equal"
    d = dunnett_isf(alpha, sizes, n, df_within, two) if S > 0 else nan
    pairs = []
    for j in others:
        diff = gap(summaries[j], summaries[control])
        pair = {"i": control, "j": j, "diff": unit(diff), "se": nan, "lower": nan, "upper": nan, "T": nan, "p": nan}
        if S > 0:
            se = standard_error(j, control)
            t = diff / se
            pair.update({"se": unit(se), "T": t, "p": dunnett_sf({"not-equal": abs(t), "greater": t, "less": -t}[alternative], sizes, n, df_within, two)})
            if alternative != "less":
                pair["lower"] = unit(diff - d * se)
            if alternative != "greater":
                pair["upper"] = unit(diff + d * se)
        pairs.append(pair)
        print(f"dunnett: {names[j]} - {names[control]} = {pair['diff']:.6g}, CI ({pair['lower']:.6g}, {pair['upper']:.6g}), P-value {pair['p']:.6g}")
    confidence = 1 - (2 if two else 1) * stats.t.sf(d, df_within)
    return {"method": "dunnett", "critical": d, "confidence": confidence, "pairs": pairs, "groups": None}


def with_best():
    """Hsu's comparisons: each level's mean less the best of the others', their intervals stopped at 0."""
    sign = 1 if best == "largest" else -1

    def ahead(i, j):
        return sign * gap(summaries[i], summaries[j])

    others = {i: [j for j in used if j != i] for i in used}
    rows = {i: {"level": i, "diff": unit(sign * min(ahead(i, j) for j in others[i])), "lower": nan, "upper": nan, "T": nan, "p": nan, "critical": nan}
            for i in used}
    if S > 0:
        # Each level as the control of the others, one-sided; levels of one size share their critical value.
        solved, sizes = {}, {i: [summaries[j]["n"] for j in others[i]] for i in used}
        for i in used:
            n = summaries[i]["n"]
            if n not in solved:
                solved[n] = dunnett_isf(alpha, sizes[i], n, df_within, False)
        d = {i: solved[summaries[i]["n"]] for i in used}
        upper = {i: max(0.0, min(ahead(i, j) + d[i] * standard_error(i, j) for j in others[i])) for i in used}
        # The levels that may be the best: how far behind them another level may be.
        may = [i for i in used if upper[i] > 0]
        lower = {i: 0.0 if may == [i] else min([0.0] + [ahead(i, j) - d[j] * standard_error(i, j) for j in may if j != i]) for i in used}
        t = {i: min(ahead(i, j) / standard_error(i, j) for j in others[i]) for i in used}
        # The smallest alpha at which a level is shown not to be the best; the best mean's, that at which every other is.
        p_of = {i: dunnett_sf(-t[i], sizes[i], summaries[i]["n"], df_within, False) for i in used if t[i] <= 0}
        for i in used:
            low, high = (lower[i], upper[i]) if best == "largest" else (0.0 - upper[i], 0.0 - lower[i])
            pv = p_of[i] if i in p_of else max(p_of[j] for j in others[i])
            rows[i].update({"lower": unit(low), "upper": unit(high), "T": sign * t[i], "p": pv, "critical": d[i]})
    for i in used:
        row = rows[i]
        print(f"hsu: {names[i]} - {best} of the others = {row['diff']:.6g}, CI ({row['lower']:.6g}, {row['upper']:.6g}), P-value {row['p']:.6g}")
    same = len({summaries[i]["n"] for i in used}) == 1
    d = rows[used[0]]["critical"] if same else nan
    return {"method": "hsu", "critical": d, "confidence": stats.t.cdf(d, df_within), "pairs": [], "groups": None, "best": list(rows.values())}

"#;

const COMPARISONS_CODE: &str = r#"
# The multiple comparisons.
results = []
for method in comparisons:
    pooled = method != "games-howell" and S > 0
    critical = confidence = nan
    if method == "tukey" and pooled:
        critical = range_isf(alpha, k, df_within)
        confidence = 1 - 2 * stats.t.sf(abs(critical / root2), df_within)
    elif method == "fisher" and pooled:
        critical = within_t
        confidence = range_cdf(within_t * root2, k, df_within)
    pairs = []
    for a in range(k):
        for b in range(a + 1, k):
            i, j = used[a], used[b]
            first, second = summaries[i], summaries[j]
            diff = gap(second, first)
            pair = {"i": i, "j": j, "diff": diff, "se": nan, "lower": nan, "upper": nan, "T": nan, "p": nan}
            ni, nj = first["n"], second["n"]
            if method in ("tukey", "fisher") and pooled:
                se = S * math.sqrt(1 / ni + 1 / nj)
                t = diff / se
                if method == "tukey":
                    half, pv = critical * se / root2, range_sf(abs(t) * root2, k, df_within)
                else:
                    half, pv = critical * se, 2 * stats.t.sf(abs(t), df_within)
                pair.update({"se": se, "lower": diff - half, "upper": diff + half, "T": t, "p": pv})
            elif method == "games-howell" and ni >= 2 and nj >= 2 and (first["ss"] > 0 or second["ss"] > 0):
                vi, vj = first["ss"] / (ni - 1) / ni, second["ss"] / (nj - 1) / nj
                se = math.sqrt(vi + vj)
                df = (vi + vj) * (vi + vj) / (vi * vi / (ni - 1) + vj * vj / (nj - 1))
                t = diff / se
                half = range_isf(alpha, k, df) * se / root2
                pair.update({"se": se, "lower": diff - half, "upper": diff + half, "T": t,
                             "p": range_sf(abs(t) * root2, k, df), "DF": df})
            for key in ("diff", "se", "lower", "upper"):
                pair[key] = unit(pair[key])
            pairs.append(pair)
            print(f"{method}: {names[j]} - {names[i]} = {pair['diff']:.6g}, CI ({pair['lower']:.6g}, {pair['upper']:.6g}), P-value {pair['p']:.6g}")
    groups = None
    if all(not math.isnan(pair["p"]) for pair in pairs):
        means = [summaries[i]["mean"] + summaries[i]["correction"] for i in used]
        letters_of = grouping(means, [(used.index(pair["i"]), used.index(pair["j"]), pair["p"]) for pair in pairs])
        if letters_of is not None:
            groups = [None] * len(levels)
            for a, i in enumerate(used):
                groups[i] = letters_of[a]
    results.append({"method": method, "critical": critical, "confidence": confidence, "pairs": pairs, "groups": groups})

result = {
    "levels": rows,
    "anova": {"DF": [df_between, df_within, N - 1], "SS": [unit(ss, 2) for ss in (ss_between, ss_within, ss_total)],
              "MS": [unit(ms_between, 2), unit(ms_within, 2)], "F": F, "p": p},
    "S": unit(S), "R2": r2, "R2adj": r2_adj, "R2pred": r2_pred, "welch": welch, "comparisons": results,
}
"#;

/// The levels' names and values: the response split by the factor's values (in their order), or
/// one column per level.
pub(super) fn levels_of(
    worksheet: &Worksheet,
    settings: &AnovaSettings,
    regional: Regional,
    natural: Natural,
) -> (Vec<String>, Vec<Vec<CellValue>>) {
    match settings.factor {
        Some(_) => {
            let (series, _) =
                grouped_series(worksheet, &settings.columns[..1.min(settings.columns.len())], settings.factor, regional, natural);
            series.into_iter().map(|s| (s.group.unwrap_or_default(), s.values)).unzip()
        }
        None => settings.columns.iter().map(|&column| (variable_name(worksheet, column), values_of(worksheet, column).to_vec())).unzip(),
    }
}

/// The run of One-way ANOVA: its Python, its meta and the engine's input; an error past
/// `MOST_LEVELS` levels.
pub fn anova_script(worksheet: &Worksheet, settings: &AnovaSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let (names, levels) = levels_of(worksheet, settings, regional, natural);
    if levels.len() > MOST_LEVELS {
        return Err(format!("One-way ANOVA takes at most {MOST_LEVELS} levels; the factor has {}.", levels.len()));
    }
    let chosen = |method: &str| settings.comparisons.iter().any(|each| each == method);
    // Dunnett's control by its place among the levels, with the alternative; and Hsu's best.
    let control = match &settings.control {
        _ if !chosen("dunnett") => None,
        None => Some(0),
        Some(name) => Some(
            names
                .iter()
                .position(|level| level == name)
                .ok_or_else(|| format!("Dunnett's comparisons need a control that is one of the levels; {name} is not."))?,
        ),
    };
    let alternative = settings.alternative.as_deref().unwrap_or("not-equal");
    let best = chosen("hsu").then(|| settings.best.as_deref().unwrap_or("largest"));
    let more = control.is_some() || best.is_some();
    let mut code = String::from(
        "# One-way ANOVA, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\n\n",
    );
    if more {
        code.push_str("import numpy as np\nfrom scipy import integrate, optimize, special, stats\n");
    } else {
        code.push_str("from scipy import integrate, special, stats\n");
    }
    code.push_str("\nnan = float(\"nan\")\n");
    code.push_str(&format!(
        "\n# Whether the variances are assumed equal, the confidence level and the comparisons (\"tukey\",\n# \"fisher\", \"dunnett\" and \"hsu\" with equal variances, \"games-howell\" without).\nequal_variances = {}\nlevel = {}\ncomparisons = {}\n",
        py_bool(settings.equal_variances),
        js::number_to_string(settings.level),
        json_texts(&settings.comparisons)
    ));
    let lines: Vec<String> = levels.iter().map(|values| format!("    [\n{}\n    ],", python_values(values))).collect();
    code.push_str(&format!(
        "\n# Each level's name and values (nan marks a missing value).\nnames = {}\nlevels = [\n{}\n]\n",
        json_texts(&names),
        lines.join("\n")
    ));
    if let Some(control) = control {
        code.push_str(&format!(
            "\n# Dunnett's control level, by its place in names, and the differences from it looked for:\n# \"not-equal\", \"greater\" or \"less\".\ncontrol = {control}\nalternative = \"{alternative}\"\n"
        ));
    }
    if let Some(best) = best {
        code.push_str(&format!("\n# Which mean is the best for Hsu's comparisons: \"largest\" or \"smallest\".\nbest = \"{best}\"\n"));
    }
    code.push_str(CODE);
    if more {
        code.push_str(DUNNETT_CODE);
    }
    code.push_str(ANALYSIS_CODE);
    if control.is_some() {
        code.push_str("if summaries[control][\"n\"] == 0:\n    raise ValueError(\"The control level has no values.\")\n\n");
    }
    if more {
        code.push_str(DUNNETT_COMPARISONS);
        code.push_str(&COMPARISONS_CODE.replacen(
            "for method in comparisons:\n",
            "for method in comparisons:\n    if method in (\"dunnett\", \"hsu\"):\n        results.append(with_control() if method == \"dunnett\" else with_best())\n        continue\n",
            1,
        ));
    } else {
        code.push_str(COMPARISONS_CODE);
    }
    let decimals = data_decimals(levels.iter().flatten());
    let mut input = json!({
        "levels": levels.iter().map(|values| engine_values(values)).collect::<Vec<_>>(),
        "equalVariances": settings.equal_variances,
        "level": settings.level,
        "comparisons": settings.comparisons,
    });
    let mut meta = json!({
        "names": names,
        "response": settings.columns.first().filter(|_| settings.factor.is_some()).map(|&column| variable_name(worksheet, column)),
        "factor": settings.factor.map(|column| variable_name(worksheet, column)),
        "decimals": decimals,
        "level": settings.level,
        "equalVariances": settings.equal_variances,
        "comparisons": settings.comparisons,
    });
    for given in [&mut input, &mut meta] {
        if let Some(control) = control {
            given["control"] = json!(control);
            given["alternative"] = json!(alternative);
        }
        if let Some(best) = best {
            given["best"] = json!(best);
        }
    }
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn method_name(method: &str) -> Option<Value> {
    Some(p(match method {
        "tukey" => "anovaTukey",
        "fisher" => "anovaFisher",
        "games-howell" => "anovaGamesHowell",
        "dunnett" => "anovaDunnett",
        "hsu" => "anovaHsu",
        _ => return None,
    }))
}

/// A share as a percent to four digits, as an individual or simultaneous confidence is read.
fn share(value: &Value) -> Value {
    num("percent", &json!(js::number(&js::to_precision(value.as_f64().unwrap_or(f64::NAN), 4))))
}

/// How Dunnett's table is headed, with the formats of the difference, its standard error and its
/// interval: one-way ANOVA's, or the general linear model's of its fitted means.
pub(super) struct DunnettShown {
    pub caption: Value,
    pub formats: [&'static str; 3],
}

/// Dunnett's table and readings: each level against the control.
pub(super) fn read_dunnett(
    meta: &Value,
    comparison: &Value,
    shown: DunnettShown,
    tables: &mut Vec<Value>,
    readings: &mut Vec<Value>,
) -> Option<()> {
    let names = meta["names"].as_array()?;
    let level = meta["level"].as_f64()?;
    let alpha = num("number", &json!(js::number(&js::to_precision(1.0 - level, 12))));
    let control = names.get(meta["control"].as_u64()? as usize).filter(|name| name.is_string())?.clone();
    let way = meta["alternative"].as_str()?;
    let percent = num("percent", &json!(level));
    let (mut rows, mut apart, mut tested) = (Vec::new(), Vec::new(), 0);
    for pair in comparison["pairs"].as_array()? {
        let name = names.get(pair["j"].as_u64()? as usize).filter(|name| name.is_string())?.clone();
        rows.push(vec![
            m("anovaPairName", &[("first", name.clone()), ("second", control.clone())]),
            pair["diff"].clone(),
            pair["se"].clone(),
            json!([pair["lower"], pair["upper"]]),
            pair.get("T").unwrap_or(&pair["t"]).clone(),
            pair["p"].clone(),
        ]);
        if let Some(pv) = pair["p"].as_f64() {
            tested += 1;
            if pv < crate::views::plain::alpha_of(level) {
                apart.push(name);
            }
        }
    }
    let head = match way {
        "greater" => "anovaLowerBoundHead",
        "less" => "anovaUpperBoundHead",
        _ => "anovaCiHead",
    };
    tables.push(table(
        shown.caption,
        &[
            (p("anovaPairs"), "text"),
            (p("anovaDifference"), shown.formats[0]),
            (p("anovaSeDifference"), shown.formats[1]),
            (m(head, &[("level", percent.clone())]), shown.formats[2]),
            (p("anovaTValue"), "fixed2"),
            (p("anovaAdjustedP"), "p"),
        ],
        rows,
    ));
    if tested == 0 {
        readings.push(m("anovaNoComparison", &[("method", p("anovaDunnett"))]));
        return Some(());
    }
    readings.push(m(
        if way == "not-equal" { "anovaDunnettNote" } else { "anovaDunnettBoundNote" },
        &[("level", percent), ("d", num("fixed3", &comparison["critical"])), ("individual", share(&comparison["confidence"]))],
    ));
    let (some, none) = match way {
        "greater" => ("anovaDunnettAbove", "anovaDunnettNoneAbove"),
        "less" => ("anovaDunnettBelow", "anovaDunnettNoneBelow"),
        _ => ("anovaDunnettDiffer", "anovaDunnettNoneDiffer"),
    };
    readings.push(if apart.is_empty() {
        m(none, &[("control", control), ("alpha", alpha)])
    } else {
        m(some, &[("names", crate::views::plain::list(apart)), ("control", control), ("alpha", alpha)])
    });
    Some(())
}

/// Hsu's table and readings: each level against the best of the others.
fn read_hsu(meta: &Value, comparison: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) -> Option<()> {
    let names = meta["names"].as_array()?;
    let level = meta["level"].as_f64()?;
    let largest = meta["best"].as_str()? == "largest";
    let percent = num("percent", &json!(level));
    let (mut rows, mut may, mut tested) = (Vec::new(), Vec::new(), 0);
    for row in comparison["best"].as_array()? {
        let name = names.get(row["level"].as_u64()? as usize).filter(|name| name.is_string())?.clone();
        rows.push(vec![
            name.clone(),
            row["diff"].clone(),
            json!([row["lower"], row["upper"]]),
            row["T"].clone(),
            row["critical"].clone(),
            row["p"].clone(),
        ]);
        if let Some(end) = row[if largest { "upper" } else { "lower" }].as_f64() {
            tested += 1;
            if end != 0.0 {
                may.push(name);
            }
        }
    }
    // Every level's critical value is one when their sizes are.
    let same = comparison["critical"].is_number() || tested == 0;
    let mut columns = vec![
        (p("anovaLevel"), "text"),
        (p(if largest { "anovaHsuLargest" } else { "anovaHsuSmallest" }), "stat"),
        (m("anovaCiHead", &[("level", percent.clone())]), "interval:stat"),
        (p("anovaTValue"), "fixed2"),
        (p("anovaHsuCritical"), "fixed3"),
        (p("anovaAdjustedP"), "p"),
    ];
    if same {
        columns.remove(4);
        for row in &mut rows {
            row.remove(4);
        }
    }
    tables.push(table(p(if largest { "anovaHsuCaptionLargest" } else { "anovaHsuCaptionSmallest" }), &columns, rows));
    if tested == 0 {
        readings.push(m("anovaNoComparison", &[("method", p("anovaHsu"))]));
        return Some(());
    }
    readings.push(if same {
        m("anovaHsuNoteOne", &[("level", percent), ("d", num("fixed3", &comparison["critical"]))])
    } else {
        m("anovaHsuNote", &[("level", percent)])
    });
    let sure = may.len() == 1;
    readings.push(m(
        match (sure, largest) {
            (true, true) => "anovaHsuOnlyLargest",
            (true, false) => "anovaHsuOnlySmallest",
            (false, true) => "anovaHsuMayLargest",
            (false, false) => "anovaHsuMaySmallest",
        },
        &[("names", crate::views::plain::list(may))],
    ));
    Some(())
}

/// One method's tables and readings.
fn read_comparison(meta: &Value, value: &Value, comparison: &Value, tables: &mut Vec<Value>, readings: &mut Vec<Value>) -> Option<()> {
    let names = meta["names"].as_array()?;
    let level = meta["level"].as_f64()?;
    let alpha = json!(js::number(&js::to_precision(1.0 - level, 12)));
    let method = comparison["method"].as_str()?;
    let name = method_name(method)?;
    match method {
        "dunnett" => {
            let control = meta["names"][meta["control"].as_u64()? as usize].clone();
            let shown =
                DunnettShown { caption: m("anovaDunnettCaption", &[("control", control)]), formats: ["stat", "stat", "interval:stat"] };
            return read_dunnett(meta, comparison, shown, tables, readings);
        }
        "hsu" => return read_hsu(meta, comparison, tables, readings),
        _ => {}
    }
    let pairs = comparison["pairs"].as_array()?;
    let percent = num("percent", &json!(level));
    let means = value["levels"].as_array()?;
    let label = |index: &Value| -> Option<Value> { names.get(index.as_u64()? as usize).filter(|name| name.is_string()).cloned() };
    if let Some(groups) = comparison["groups"].as_array() {
        if groups.len() != names.len() {
            return None;
        }
        let mut order: Vec<usize> = (0..names.len()).filter(|&i| groups[i].is_string()).collect();
        let mean_of = |i: usize| means.get(i).and_then(|level| level["mean"].as_f64()).unwrap_or(f64::NAN);
        order.sort_by(|&a, &b| mean_of(b).total_cmp(&mean_of(a)).then(a.cmp(&b)));
        let rows =
            order.iter().map(|&i| vec![names[i].clone(), means[i]["N"].clone(), means[i]["mean"].clone(), groups[i].clone()]).collect();
        tables.push(table(
            m("anovaGroupingCaption", &[("method", name.clone()), ("level", percent.clone())]),
            &[(p("anovaLevel"), "text"), (p("testN"), "count"), (p("statMean"), "stat"), (p("anovaGrouping"), "text")],
            rows,
        ));
    }
    let games = method == "games-howell";
    let mut rows = Vec::new();
    let mut significant = 0;
    let mut tested = 0;
    for pair in pairs {
        let (first, second) = (label(&pair["i"])?, label(&pair["j"])?);
        let mut row = vec![
            m("anovaPairName", &[("first", second), ("second", first)]),
            pair["diff"].clone(),
            pair["se"].clone(),
            json!([pair["lower"], pair["upper"]]),
            pair["T"].clone(),
        ];
        if games {
            row.push(pair.get("DF").cloned().unwrap_or(Value::Null));
        }
        row.push(pair["p"].clone());
        rows.push(row);
        if let Some(pv) = pair["p"].as_f64() {
            tested += 1;
            significant += usize::from(pv < crate::views::plain::alpha_of(level));
        }
    }
    let mut columns = vec![
        (p("anovaPairs"), "text"),
        (p("anovaDifference"), "stat"),
        (p("anovaSeDifference"), "stat"),
        (m("anovaCiHead", &[("level", percent.clone())]), "interval:stat"),
        (p("anovaTValue"), "fixed2"),
    ];
    if games {
        columns.push((p("testDf"), "df"));
    }
    columns.push((p(if method == "fisher" { "testPValue" } else { "anovaAdjustedP" }), "p"));
    let caption = match method {
        "fisher" => "anovaFisherCaption",
        _ => "anovaSimultaneousCaption",
    };
    tables.push(table(m(caption, &[("method", name.clone())]), &columns, rows));
    match method {
        "tukey" => readings.push(m(
            "anovaTukeyNote",
            &[
                ("level", percent.clone()),
                (
                    "individual",
                    num("percent", &json!(js::number(&js::to_precision(comparison["confidence"].as_f64().unwrap_or(f64::NAN), 4)))),
                ),
            ],
        )),
        "fisher" => readings.push(m(
            "anovaFisherNote",
            &[
                ("alpha", num("number", &alpha)),
                (
                    "simultaneous",
                    num("percent", &json!(js::number(&js::to_precision(comparison["confidence"].as_f64().unwrap_or(f64::NAN), 4)))),
                ),
            ],
        )),
        _ => readings.push(m("anovaGamesHowellNote", &[("level", percent.clone())])),
    }
    if tested == 0 {
        readings.push(m("anovaNoComparison", &[("method", name)]));
        return Some(());
    }
    let count = |n: usize| json!(n.to_string());
    readings.push(if significant == 0 {
        m("anovaNoPairsDiffer", &[("method", name), ("alpha", num("number", &alpha))])
    } else {
        m(
            "anovaPairsDiffer",
            &[("method", name), ("count", count(significant)), ("pairs", count(pairs.len())), ("alpha", num("number", &alpha))],
        )
    });
    if comparison["groups"].is_array() {
        readings.push(p("anovaGroupingNote"));
    }
    Some(())
}

/// A One-way ANOVA result, from the engine's output and the builder's meta.
pub fn read_anova(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names = meta["names"].as_array()?;
    let levels = value["levels"].as_array()?;
    if levels.len() != names.len() || names.iter().any(|name| !name.is_string()) {
        return None;
    }
    let level = meta["level"].as_f64()?;
    let equal = meta["equalVariances"].as_bool()?;
    let alpha = json!(js::number(&js::to_precision(1.0 - level, 12)));
    let anova = &value["anova"];
    let (df, ss, ms) = (anova["DF"].as_array()?, anova["SS"].as_array()?, anova["MS"].as_array()?);
    if df.len() != 3 || ss.len() != 3 || ms.len() != 2 {
        return None;
    }
    let factor = meta["factor"].as_str().map_or_else(|| p("anovaFactor"), |name| json!(name));
    let (mut tables, mut readings) = (Vec::new(), Vec::new());
    readings.push(m("anovaHypotheses", &[("alpha", num("number", &alpha))]));
    let rows = vec![
        vec![factor.clone(), df[0].clone(), ss[0].clone(), ms[0].clone(), anova["F"].clone(), anova["p"].clone()],
        vec![p("anovaError"), df[1].clone(), ss[1].clone(), ms[1].clone(), Value::Null, Value::Null],
        vec![p("anovaTotal"), df[2].clone(), ss[2].clone(), Value::Null, Value::Null, Value::Null],
    ];
    tables.push(table(
        p("anovaTableCaption"),
        &[
            (p("anovaSource"), "text"),
            (p("testDf"), "count"),
            (p("anovaSS"), "sig6"),
            (p("anovaMS"), "sig6"),
            (p("testFValue"), "fixed2"),
            (p("testPValue"), "p"),
        ],
        rows,
    ));
    let percent = |key: &str| json!(value[key].as_f64().map(|share| share * 100.0));
    tables.push(table(
        p("anovaModelSummary"),
        &[(p("anovaS"), "sig6"), (p("anovaR2"), "fixed2"), (p("anovaR2Adj"), "fixed2"), (p("anovaR2Pred"), "fixed2")],
        vec![vec![value["S"].clone(), percent("R2"), percent("R2adj"), percent("R2pred")]],
    ));
    let welch = &value["welch"];
    if !equal {
        let wdf = welch["DF"].as_array()?;
        tables.push(table(
            p("anovaWelchCaption"),
            &[(p("anovaSource"), "text"), (p("testDf1"), "df"), (p("testDf2"), "df"), (p("testFValue"), "fixed2"), (p("testPValue"), "p")],
            vec![vec![factor, wdf.first()?.clone(), wdf.get(1)?.clone(), welch["F"].clone(), welch["p"].clone()]],
        ));
    }
    let percent_level = num("percent", &json!(level));
    let means: Vec<Value> = names
        .iter()
        .zip(levels)
        .map(|(name, level)| {
            vec![name.clone(), level["N"].clone(), level["mean"].clone(), level["stdev"].clone(), json!([level["lower"], level["upper"]])]
        })
        .map(Value::from)
        .collect();
    tables.push(table(
        p("anovaMeans"),
        &[
            (p("anovaLevel"), "text"),
            (p("testN"), "count"),
            (p("statMean"), "stat"),
            (p("statStDev"), "stat"),
            (m("anovaCiHead", &[("level", percent_level)]), "interval:stat"),
        ],
        means.into_iter().map(|row| row.as_array().cloned().unwrap_or_default()).collect(),
    ));
    if equal {
        readings.push(m("anovaPooledNote", &[("s", num("sig6", &value["S"]))]));
    } else {
        readings.push(p("anovaWelchNote"));
    }
    let tested = if equal { anova } else { welch };
    match tested["p"].as_f64() {
        Some(pv) => {
            let values =
                [("p", num(&format!("sig{}", crate::views::p_digits(pv, 1.0 - level)), &tested["p"])), ("alpha", num("number", &alpha))];
            readings.push(m(if pv < crate::views::plain::alpha_of(level) { "anovaEvidence" } else { "anovaNoEvidence" }, &values));
        }
        None => readings.push(p("anovaNoTest")),
    }
    for comparison in value["comparisons"].as_array()? {
        read_comparison(&meta, &value, comparison, &mut tables, &mut readings)?;
    }
    let mut terms = vec![
        ("anovaSS", "glossaryAnovaSS"),
        ("testFValue", "glossaryAnovaF"),
        ("testPValue", "glossaryTestP"),
        ("anovaS", "glossaryAnovaS"),
        ("anovaR2", "glossaryAnovaR2"),
        ("anovaGrouping", "glossaryAnovaGrouping"),
    ];
    if meta["control"].is_number() {
        terms.push(("anovaDunnett", "glossaryAnovaDunnett"));
    }
    if meta["best"].is_string() {
        terms.push(("anovaHsu", "glossaryAnovaHsu"));
    }
    let (plain, details) = crate::views::plain::anova::one_way_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.anova.one-way",
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
