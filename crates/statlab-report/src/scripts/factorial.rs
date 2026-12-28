//! Stat › DOE › Factorial design › Analyze factorial design: the Show-code Python that fits the
//! design exactly, in Python's fractions, as the engine fits it in double-double
//! (statlab-engine's `factorial.rs`): the coefficients and effects, the analysis of variance with
//! the blocks, each order of terms, the curvature and the lack of fit, the aliases, Lenth's method
//! when there is no error, the effects plots' scores and the equations in uncoded units; the same
//! data for the engine; and the reader that turns the engine's output into a "test" result with
//! the Pareto, normal and half-normal plots of the effects.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_texts, py_bool, values_of};

/// The most factors a design can have.
pub const MOST_FACTORS: usize = 15;

/// The most terms a model can have.
pub const MOST_TERMS: usize = 255;

/// Analyze factorial design's settings, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct FactorialSettings {
    pub response: usize,
    pub factors: Vec<usize>,
    /// Each numeric factor's planned low and high levels, if given; else they come from the data.
    pub levels: Vec<Option<[f64; 2]>>,
    pub blocks: Option<usize>,
    /// The highest order of the terms: 1 the main effects, 2 with the two-factor interactions, ….
    pub order: usize,
    pub curvature: bool,
    pub alpha: f64,
    pub residuals: bool,
}

/// The factors' letters: A, B, … with no I, as the designs name them.
pub fn letters(k: usize) -> Vec<String> {
    statlab_data::doe_design::factor_letters(k)
}

/// Every term of up to `order` factors, the main effects first, each in the factors' order.
pub fn factorial_terms(k: usize, order: usize) -> Vec<Vec<usize>> {
    let mut terms: Vec<Vec<usize>> = Vec::new();
    for size in 1..=order.min(k) {
        let mut term: Vec<usize> = (0..size).collect();
        loop {
            terms.push(term.clone());
            // The next combination in lexicographic order.
            let Some(i) = (0..size).rev().find(|&i| term[i] < k - size + i) else { break };
            term[i] += 1;
            for j in i + 1..size {
                term[j] = term[j - 1] + 1;
            }
        }
    }
    terms
}

pub(crate) const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2  # an error sum of squares at most this share of the total is 0
LEVERAGE_ONE = Fraction(1, 10**12)  # a leverage this close to 1 is 1
TIED = 1e-12  # effects within this share of each other are tied when the plots rank them
MOST_EQUATIONS = 64


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
    if v is None:
        return None
    try:
        f = float(v)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def root(v):
    """The square root of a fraction (at least 0), to the doubles' last bits, or None past the largest."""
    if v == 0:
        return 0.0
    e = (v.numerator.bit_length() - v.denominator.bit_length()) // 2
    try:
        f = math.ldexp(math.sqrt(float(v / Fraction(4) ** e)), e)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def solve(a, b):
    """a·c = b by Gauss-Jordan elimination in exact fractions; with b the identity's columns, the inverse."""
    k = len(a)
    rows_ = [[Fraction(v) for v in list(a[i]) + list(b[i])] for i in range(k)]
    for col in range(k):
        pivot = next(r for r in range(col, k) if rows_[r][col] != 0)
        rows_[col], rows_[pivot] = rows_[pivot], rows_[col]
        lead = rows_[col][col]
        rows_[col] = [v / lead for v in rows_[col]]
        for r in range(k):
            if r != col and rows_[r][col] != 0:
                factor = rows_[r][col]
                rows_[r] = [v - factor * w for v, w in zip(rows_[r], rows_[col])]
    return [row[k:] for row in rows_]


def median(values):
    v = sorted(values)
    n_ = len(v)
    return v[n_ // 2] if n_ % 2 else (v[n_ // 2 - 1] + v[n_ // 2]) / 2


n, k = len(y), len(coded)
Y = [Fraction(v) for v in y]
# Each coded setting exactly, a run off its planned levels (a botched run) as it was set.
coded = [[Fraction(v) for v in f] for f in coded]
botched = sum(1 for i in range(n) if any(f[i] not in (-1, 0, 1) for f in coded))
center = [all(f[i] == 0 for f in coded) for i in range(n)]
center_points = sum(center)
corner_points = n - center_points
block_count = max(blocks) + 1 if blocks else 1


def product(term, i):
    return math.prod(coded[f][i] for f in term)


# ---- The design matrix: the constant, the blocks, the terms, the center points ---------------------
sources, X = [{"kind": "constant"}], [[1] * n]
for b in range(block_count - 1):
    sources.append({"kind": "block", "block": b})
    X.append([1 if blocks[i] == b else -1 if blocks[i] == block_count - 1 else 0 for i in range(n)])
for t, term in enumerate(terms):
    sources.append({"kind": "term", "term": t})
    X.append([product(term, i) for i in range(n)])
use_curvature = curvature and center_points > 0 and corner_points > 0
if use_curvature:
    sources.append({"kind": "centerPoint"})
    X.append([1 if c else 0 for c in center])

# A column is aliased when it is exactly a combination of the columns kept before it.
basis, keep, aliased = [], [], []
for column in X:
    left = [Fraction(v) for v in column]
    for q, qq in basis:
        projection = sum(a * c for a, c in zip(left, q)) / qq
        if projection:
            left = [a - projection * c for a, c in zip(left, q)]
    rest = sum(v * v for v in left)
    aliased.append(rest == 0)
    if rest != 0:
        keep.append(len(aliased) - 1)
        basis.append((left, rest))
p = len(keep)
xtx = [[sum(X[a][i] * X[c][i] for i in range(n)) for c in keep] for a in keep]
inverse = solve(xtx, [[Fraction(int(i == j)) for j in range(p)] for i in range(p)])
xty = [sum(X[a][i] * Y[i] for i in range(n)) for a in keep]
b = [sum(inverse[i][j] * xty[j] for j in range(p)) for i in range(p)]
fits = [sum(b[a] * X[keep[a]][i] for a in range(p)) for i in range(n)]
e = [Y[i] - fits[i] for i in range(n)]
mean = sum(Y) / n
sst = sum((v - mean) ** 2 for v in Y)
sse_raw = sum(v * v for v in e)
sse = Fraction(0) if sse_raw <= ROUNDING * sst or sst == 0 else sse_raw
df = n - p
mse = sse / df if df > 0 else None
s = root(mse) if df > 0 else None

# ---- The coefficients, each term's effect twice its coefficient -------------------------------------
coefficients = []
for j, source in enumerate(sources):
    if aliased[j]:
        continue
    a = keep.index(j)
    coefficient = to_float(b[a])
    se = root(mse * inverse[a][a]) if df > 0 else None
    t = coefficient / se if se else None
    column_mean = Fraction(sum(X[j]), n)
    entry = dict(source)
    entry.update({
        "effect": to_float(2 * b[a]) if source["kind"] == "term" else None,
        "coefficient": coefficient,
        "se": se,
        "t": t,
        "p": None if t is None else float(2 * stats.t.sf(abs(t), df)),
        "vif": None if j == 0 else to_float(inverse[a][a] * sum((v - column_mean) ** 2 for v in X[j])),
    })
    coefficients.append(entry)
model = [source["term"] for j, source in enumerate(sources) if source["kind"] == "term" and not aliased[j]]


# ---- The analysis of variance: each group's adjusted sum of squares b'V^-1 b over its block V of (X'X)^-1
def line(df_, ss):
    if df_ == 0:
        return {"df": 0, "ss": None, "ms": None, "f": None, "p": None}
    ms = ss / df_
    f = to_float(ms / mse) if df > 0 and mse > 0 else None
    return {"df": df_, "ss": to_float(ss), "ms": to_float(ms), "f": f, "p": None if f is None else float(stats.f.sf(f, df_, df))}


def group(own):
    own = [j for j in own if not aliased[j]]
    if not own:
        return line(0, 0)
    index = [keep.index(j) for j in own]
    V = [[inverse[a][c] for c in index] for a in index]
    bb = [b[a] for a in index]
    x = solve(V, [[v] for v in bb])
    return line(len(own), max(sum(bi * xi[0] for bi, xi in zip(bb, x)), Fraction(0)))


anova = [dict(kind="model", **line(p - 1, max(sst - sse, Fraction(0))))]
if block_count > 1:
    anova.append(dict(kind="blocks", **group([j for j, s_ in enumerate(sources) if s_["kind"] == "block"])))
for order in range(1, max(len(term) for term in terms) + 1):
    own = [j for j, s_ in enumerate(sources) if s_["kind"] == "term" and len(terms[s_["term"]]) == order]
    if all(aliased[j] for j in own):
        continue
    anova.append(dict(kind="order", order=order, **group(own)))
    for j in own:
        if not aliased[j]:
            anova.append(dict(kind="term", term=sources[j]["term"], **group([j])))
if use_curvature:
    anova.append(dict(kind="curvature", **group([j for j, s_ in enumerate(sources) if s_["kind"] == "centerPoint"])))
anova.append(dict(kind="error", **dict(line(df, sse), f=None, p=None)))  # the error has no test of its own
# Pure error: the rows of the same settings and block.
groups = {}
for i in range(n):
    groups.setdefault(tuple(f[i] for f in coded) + ((blocks[i] if blocks else 0),), []).append(Y[i])
df_pure = n - len(groups)
if df_pure > 0 and df > df_pure:
    pure = min(sum(sum((v - sum(g) / len(g)) ** 2 for v in g) for g in groups.values()), sse)
    df_lack = df - df_pure
    ms_pure, ms_lack = pure / df_pure, (sse - pure) / df_lack
    f = to_float(ms_lack / ms_pure) if ms_pure > 0 else None
    anova.append({"kind": "lackOfFit", "df": df_lack, "ss": to_float(sse - pure), "ms": to_float(ms_lack), "f": f,
                  "p": None if f is None else float(stats.f.sf(f, df_lack, df_pure))})
    anova.append({"kind": "pureError", "df": df_pure, "ss": to_float(pure), "ms": to_float(ms_pure), "f": None, "p": None})
anova.append({"kind": "total", "df": n - 1, "ss": to_float(sst), "ms": None, "f": None, "p": None})

# ---- Each row's leverage, R-sq, R-sq(adj) and R-sq(pred) ----------------------------------------------
leverage = [sum(X[keep[a]][i] * inverse[a][c] * X[keep[c]][i] for a in range(p) for c in range(p)) for i in range(n)]
fixed = any(1 - h <= LEVERAGE_ONE for h in leverage)
press = None if fixed else Fraction(0) if sse == 0 else sum((e[i] / (1 - leverage[i])) ** 2 for i in range(n))
if sst > 0 and df > 0:
    r_squared, r_squared_adj = to_float(1 - sse / sst), to_float(1 - mse / (sst / (n - 1)))
elif sst > 0:
    r_squared, r_squared_adj = to_float(1 - sse / sst), None
else:
    r_squared, r_squared_adj = None, None
r_squared_pred = to_float(1 - press / sst) if press is not None and sst > 0 else None


# ---- The terms left out, and the alias chains of the terms fitted among the effects of up to three factors
def same(a, c):
    if a == c:
        return 1
    if all(x == -z for x, z in zip(a, c)):
        return -1
    return None


aliased_terms = []
for j, source in enumerate(sources):
    if source["kind"] == "term" and aliased[j]:
        found = next(((sources[i]["term"], same(X[j], X[i])) for i in range(j)
                      if sources[i]["kind"] == "term" and not aliased[i] and same(X[j], X[i]) is not None), None)
        # Confounded with the blocks: the column is the same within each block.
        confounded = found is None and blocks is not None and all(
            X[j][h] == X[j][i] for i in range(n) for h in range(i) if blocks[h] == blocks[i])
        aliased_terms.append({"term": source["term"], "with": found[0] if found else None, "sign": found[1] if found else 1,
                              "blocks": confounded})
candidates = [list(c) for r in (1, 2, 3) for c in itertools.combinations(range(k), r)]
aliases = []
for t in model:
    own = [product(terms[t], i) for i in range(n)]
    chain = [{"factors": c, "sign": same([product(c, i) for i in range(n)], own)} for c in candidates if c != terms[t]]
    chain = [link for link in chain if link["sign"] is not None]
    if chain:
        aliases.append({"term": t, "aliases": chain})

# ---- The effects: judged by their t against t(1 - alpha/2, error df), or by Lenth's method with no error
term_coefficients = [c for c in coefficients if c["kind"] == "term" and c["effect"] is not None]
judged = df > 0 and mse > 0
effect_values = [c["effect"] for c in term_coefficients]
m = len(term_coefficients)
lenth = None
if not judged and m >= 2:
    absolute = [abs(v) for v in effect_values]
    s0 = 1.5 * median(absolute)
    small = [v for v in absolute if v < 2.5 * s0]
    pse = 1.5 * median(small if small else absolute)
    gamma = (1 + (1 - alpha) ** (1 / m)) / 2
    lenth = {"pse": pse, "me": float(stats.t.isf(alpha / 2, m / 3)) * pse,
             "sme": float(stats.t.isf(1 - gamma, m / 3)) * pse, "df": m / 3}
critical = float(stats.t.isf(alpha / 2, df)) if judged else None
plotted = [(c["t"] or 0.0) if judged else c["effect"] for c in term_coefficients]


def rank(values, i):
    """The place of values[i] among values, smallest first; values within 1e-12 of each other tie, in order."""
    v = values[i]
    return sum((j < i) if abs(w - v) <= TIED * max(abs(w), abs(v)) else (w < v) for j, w in enumerate(values))


absolute_plotted = [abs(v) for v in plotted]
normal = NormalDist()
effects = []
for i, c in enumerate(term_coefficients):
    effects.append({
        "term": c["term"],
        "effect": c["effect"],
        "standardized": c["t"] if judged else None,
        "normalScore": normal.inv_cdf((rank(plotted, i) + 0.5) / m),
        "halfNormalScore": normal.inv_cdf(0.5 + 0.5 * (rank(absolute_plotted, i) + 0.5) / m),
        "significant": (c["p"] is not None and c["p"] < alpha) if judged else (lenth is not None and abs(c["effect"]) > lenth["me"]),
    })

# ---- The equations in uncoded units at each combination of the text factors' levels, exact from the
# coefficients as reported: each numeric factor's coded value is (x - m)/h, m its levels' midpoint, h half their distance.
text = [f for f in range(k) if ranges[f] is None]
equations = []
if 2 ** len(text) <= MOST_EQUATIONS:
    for combo in range(2 ** len(text)):
        levels = [1 if combo >> bit & 1 else -1 for bit in range(len(text))]
        sums = {(): Fraction(0)}
        for c in coefficients:
            if c["kind"] == "constant":
                sums[()] += Fraction(c["coefficient"])
            elif c["kind"] == "term":
                sign, numeric = 1, []
                for f in terms[c["term"]]:
                    if ranges[f] is None:
                        sign *= levels[text.index(f)]
                    else:
                        low, high = Fraction(ranges[f][0]), Fraction(ranges[f][1])
                        numeric.append((f, (low + high) / 2, (high - low) / 2))
                for subset in range(2 ** len(numeric)):
                    value, chosen = sign * Fraction(c["coefficient"]), []
                    for bit, (f, middle, half) in enumerate(numeric):
                        if subset >> bit & 1:
                            value /= half
                            chosen.append(f)
                        else:
                            value *= -middle / half
                    sums[tuple(chosen)] = sums.get(tuple(chosen), Fraction(0)) + value
        ordered = sorted(sums.items(), key=lambda item: (len(item[0]), list(item[0])))
        equations.append({"levels": levels, "terms": [{"factors": list(f), "coefficient": to_float(v)} for f, v in ordered]})

# ---- Each row's standardized residual, and the unusual rows -------------------------------------------
standardized = []
for i in range(n):
    if s is not None and s > 0 and 1 - leverage[i] > LEVERAGE_ONE:
        r = root(e[i] ** 2 / (mse * (1 - leverage[i])))
        standardized.append(None if r is None else r if e[i] > 0 else -r if e[i] < 0 else 0.0)
    else:
        standardized.append(None)
high_leverage = min(3.0 * p / n, 0.99)
unusual = []
for i in range(n):
    large = standardized[i] is not None and abs(standardized[i]) > 2
    unusual_x = float(leverage[i]) > high_leverage
    if large or unusual_x:
        unusual.append({"row": rows[i], "y": y[i], "fit": to_float(fits[i]), "residual": to_float(e[i]),
                        "standardized": standardized[i], "largeResidual": large, "unusualX": unusual_x})

result = {
    "n": n, "rank": p, "cornerPoints": corner_points, "centerPoints": center_points, "blocks": block_count, "botched": botched,
    "model": model, "coefficients": coefficients, "s": s, "rSquared": r_squared, "rSquaredAdj": r_squared_adj,
    "rSquaredPred": r_squared_pred, "press": to_float(press), "anova": anova, "aliased": aliased_terms,
    "aliases": aliases, "effects": effects, "critical": critical, "lenth": lenth, "equations": equations,
    "fits": [to_float(v) for v in fits], "residuals": [to_float(v) for v in e], "standardized": standardized,
    "leverage": [to_float(h) for h in leverage], "unusual": unusual,
}


def term_name(term):
    return "".join(letters[f] for f in term)


print(f"{'Term':<8}{'Effect':>12}{'Coef':>12}{'SE Coef':>12}{'T':>9}{'P':>9}")
for c in coefficients:
    name = {"constant": "Constant", "centerPoint": "Ct Pt"}.get(c["kind"]) or (
        f"Block {c['block'] + 1}" if c["kind"] == "block" else term_name(terms[c["term"]]))
    cells = [c["effect"], c["coefficient"], c["se"], c["t"], c["p"]]
    print(f"{name:<8}" + "".join(f"{'' if v is None else f'{v:.6g}':>{w}}" for v, w in zip(cells, (12, 12, 12, 9, 9))))
if s is not None:
    print(f"S = {s:.6g}, R-sq = {100 * r_squared:.2f}%" if r_squared is not None else f"S = {s:.6g}")
if lenth is not None:
    print(f"Lenth's PSE = {lenth['pse']:.6g}, ME = {lenth['me']:.6g}, SME = {lenth['sme']:.6g}")
print("Significant at alpha = %g: %s" % (alpha, ", ".join(term_name(terms[x["term"]]) for x in effects if x["significant"]) or "none"))
"#;

/// A column of numbers as Python reads them back exactly.
pub(crate) fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// A factor as the builder reads it: its name, its low and high levels as the worksheet shows them
/// (or as given), its levels when they are numbers, and each row's coded value.
pub(crate) struct Factor {
    pub(crate) name: String,
    pub(crate) low: String,
    pub(crate) high: String,
    pub(crate) range: Option<[f64; 2]>,
    /// Each worksheet row's coded value (−1 low, +1 high, 0 at the center; a run off its planned
    /// levels as it was set, (x − m)/h), or none.
    pub(crate) codes: Vec<Option<f64>>,
}

/// A setting x coded against the levels low and high: −1 and +1 exactly at them, 0 at their
/// midpoint (within 1e-9 of their half-distance), else (2x − low − high)/(high − low), worked in
/// double-double.
pub fn code_setting(x: f64, low: f64, high: f64) -> f64 {
    use statlab_core::double_double::Dd;
    if x == low {
        return -1.0;
    }
    if x == high {
        return 1.0;
    }
    let (lo, hi, v) = (Dd::new(low), Dd::new(high), Dd::new(x));
    let coded = (v * Dd::new(2.0) - lo - hi) / (hi - lo);
    if coded.hi.abs() <= CENTER { 0.0 } else { coded.hi }
}

/// A coded setting this close to 0 is the center.
const CENTER: f64 = 1e-9;

pub(crate) fn read_factor(
    worksheet: &Worksheet,
    column: usize,
    given: Option<[f64; 2]>,
    regional: Regional,
    natural: Natural,
) -> Result<Factor, String> {
    let group = group_index(worksheet, Some(column), regional, natural).ok_or("A factor is not in the worksheet.")?;
    let numeric = worksheet.columns.get(column).is_some_and(|c| c.kind != ColumnType::Text);
    let name = group.name.clone();
    if numeric {
        let values = values_of(worksheet, column);
        let mut levels: Vec<f64> = values.iter().filter_map(finite).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup();
        let (low, high) = match (given, &levels[..]) {
            (Some([low, high]), _) => {
                if !(low.is_finite() && high.is_finite() && low < high) {
                    return Err(format!("{name}'s low level must be below its high level."));
                }
                (low, high)
            }
            (None, [low, high]) => (*low, *high),
            (None, [low, middle, high]) if ((low + high) / 2.0 - middle).abs() <= 1e-9 * (high - low) => (*low, *high),
            (None, _) => {
                return Err(format!(
                    "{name} has {} different settings: give its low and high levels, so runs set off them are coded as they were run, or keep two levels and center points at their midpoint.",
                    levels.len()
                ));
            }
        };
        let label = |level: f64| {
            group
                .labels
                .iter()
                .zip(&levels)
                .find(|(_, v)| **v == level)
                .map_or_else(|| js::number_to_string(level), |(label, _)| label.clone())
        };
        let codes = values.iter().map(|value| finite(value).map(|v| code_setting(v, low, high))).collect();
        Ok(Factor { name, low: label(low), high: label(high), range: Some([low, high]), codes })
    } else {
        if given.is_some() {
            return Err(format!("{name} is text: its levels come from its two values."));
        }
        if group.labels.len() != 2 {
            return Err(format!("{name} must have exactly two levels: a text factor has no center points."));
        }
        let codes = group.of.iter().map(|g| g.map(|g| if g == 0 { -1.0 } else { 1.0 })).collect();
        Ok(Factor { name, low: group.labels[0].clone(), high: group.labels[1].clone(), range: None, codes })
    }
}

/// A design's runs as the builders read them: the rows where the response, every factor and the
/// block have a value, with each row's response, coded settings, block (renumbered from 0 in the
/// column's order) and place in the worksheet.
pub(crate) struct DesignRows {
    pub(crate) y: Vec<f64>,
    pub(crate) coded: Vec<Vec<f64>>,
    pub(crate) blocks: Option<Vec<usize>>,
    pub(crate) block_levels: Vec<String>,
    pub(crate) rows: Vec<usize>,
}

pub(crate) fn read_design(
    worksheet: &Worksheet,
    response: usize,
    factors: &[Factor],
    blocks: Option<usize>,
    regional: Regional,
    natural: Natural,
) -> Result<DesignRows, String> {
    let block_index = blocks
        .map(|column| group_index(worksheet, Some(column), regional, natural).ok_or("The blocks column is not in the worksheet."))
        .transpose()?;
    let response = values_of(worksheet, response);
    // The rows where the response, every factor and the block have a value.
    let end = response.len().max(factors.iter().map(|f| f.codes.len()).max().unwrap_or(0));
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            response.get(i).and_then(finite).is_some()
                && factors.iter().all(|f| f.codes.get(i).copied().flatten().is_some())
                && block_index.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some())
        })
        .collect();
    if used.len() < 2 {
        return Err("The design needs at least two runs with a response and every factor.".to_owned());
    }
    let y: Vec<f64> = used.iter().filter_map(|&i| finite(&response[i])).collect();
    let coded: Vec<Vec<f64>> = factors.iter().map(|f| used.iter().map(|&i| f.codes[i].unwrap_or(0.0)).collect()).collect();
    // The blocks in the rows used, renumbered in the column's order.
    let (blocks, block_levels): (Option<Vec<usize>>, Vec<String>) = match &block_index {
        Some(group) => {
            let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            let codes = used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect();
            (Some(codes), present.iter().map(|&g| group.labels[g].clone()).collect())
        }
        None => (None, Vec::new()),
    };
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    Ok(DesignRows { y, coded, blocks, block_levels, rows })
}

/// The start of a design's Python: the imports, the response, the factors with their coded values and
/// levels, and the blocks.
pub(crate) fn design_python(response: &str, factors: &[Factor], y: &[f64], coded: &[Vec<f64>], blocks: Option<&[usize]>) -> String {
    let names: Vec<String> = factors.iter().map(|f| f.name.clone()).collect();
    let ranges: Vec<String> =
        factors.iter().map(|f| f.range.map_or_else(|| "None".to_owned(), |[low, high]| py_list(&[low, high]))).collect();
    format!(
        "# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nfrom scipy import stats\n\n# The response ({response}) in the rows where it, every factor and the block have a value.\ny = {}\n# The factors, their letters, and each row's coded value: -1 at the low level, +1 at the high, 0 at a center point.\nnames = {}\nletters = {}\ncoded = [\n{}\n]\n# Each numeric factor's low and high levels (None for a text factor), for the equation in uncoded units.\nranges = [{}]\n# Each row's block, from 0 (None: one block).\nblocks = {}\n",
        py_list(y),
        json_texts(&names),
        json_texts(&letters(factors.len())),
        coded
            .iter()
            .map(|codes| format!("    [{}],", codes.iter().map(|&v| js::number_to_string(v)).collect::<Vec<_>>().join(", ")))
            .collect::<Vec<_>>()
            .join("\n"),
        ranges.join(", "),
        blocks.map_or_else(|| "None".to_owned(), |b| format!("[{}]", b.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))),
    )
}

/// The run of Analyze factorial design: its Python, its meta and the engine's input.
pub fn factorial_script(
    worksheet: &Worksheet,
    settings: &FactorialSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let k = settings.factors.len();
    if k == 0 || k > MOST_FACTORS {
        return Err(format!("Choose from 1 to {MOST_FACTORS} factors."));
    }
    if settings.order == 0 {
        return Err("The highest order of the terms must be at least 1.".to_owned());
    }
    let terms = factorial_terms(k, settings.order);
    if terms.len() > MOST_TERMS {
        return Err(format!("The model would have {} terms; lower the highest order to keep it within {MOST_TERMS}.", terms.len()));
    }
    if !settings.levels.is_empty() && settings.levels.len() != k {
        return Err("Give each factor's levels, or none.".to_owned());
    }
    let factors: Vec<Factor> = settings
        .factors
        .iter()
        .enumerate()
        .map(|(j, &column)| read_factor(worksheet, column, settings.levels.get(j).copied().flatten(), regional, natural))
        .collect::<Result<_, _>>()?;
    let DesignRows { y, coded, blocks, block_levels, rows } =
        read_design(worksheet, settings.response, &factors, settings.blocks, regional, natural)?;
    let response_name = variable_name(worksheet, settings.response);
    let letters = letters(k);
    let ranges: Vec<Value> = factors.iter().map(|f| f.range.map_or(Value::Null, |r| json!(r))).collect();
    let mut code = format!(
        "# Analyze factorial design of {response_name}, as computed by StatLab (https://statlab.cc).\n{}# The terms: each a list of factors (0 the first).\nterms = {}\ncurvature = {}  # fit the center points' indicator when the design has them\nalpha = {}  # the significance level\nrows = [{}]  # each row's place in the worksheet\n",
        design_python(&response_name, &factors, &y, &coded, blocks.as_deref()),
        serde_json::to_string(&terms).unwrap_or_default(),
        py_bool(settings.curvature),
        js::number_to_string(settings.alpha),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response_name,
        "factors": factors.iter().zip(&letters).map(|(f, letter)| json!({
            "name": f.name,
            "letter": letter,
            "low": f.low,
            "high": f.high,
            "numeric": f.range.is_some(),
        })).collect::<Vec<_>>(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms,
        "order": settings.order,
        "alpha": settings.alpha,
        "curvature": settings.curvature,
        "residuals": settings.residuals,
        "decimals": data_decimals(values_of(worksheet, settings.response).iter()),
    });
    let input = json!({
        "y": y,
        "factors": coded,
        "ranges": ranges,
        "blocks": blocks,
        "terms": terms,
        "curvature": settings.curvature,
        "alpha": settings.alpha,
        "rows": rows,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The tables and the effects plots of a fitted design, from the engine's output and the builder's
/// meta.
pub(crate) fn tables_and_plots(meta: &Value, value: &Value) -> Option<(Vec<Value>, Vec<Value>)> {
    use crate::views::plain::factorial::{term_label, term_of};
    let factors = meta["factors"].as_array()?.clone();
    let terms = meta["terms"].as_array()?;
    let coefficients = value["coefficients"].as_array()?.clone();
    let anova_lines = value["anova"].as_array()?.clone();
    if factors.is_empty()
        || coefficients.is_empty()
        || value["model"].as_array()?.iter().any(|t| t.as_u64().is_none_or(|t| t as usize >= terms.len()))
    {
        return None;
    }
    let label = |t: &Value| json!(term_label(meta, &term_of(meta, t)));
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let alpha_text = num("number", &json!(alpha));
    let block_levels = meta["blockLevels"].as_array().cloned().unwrap_or_default();
    let mut tables = Vec::new();

    // The factors and the design.
    tables.push(table(
        p("facFactorsCaption"),
        &[(p("facFactor"), "text"), (p("facName"), "text"), (p("facLow"), "text"), (p("facHigh"), "text")],
        factors.iter().map(|f| vec![f["letter"].clone(), f["name"].clone(), f["low"].clone(), f["high"].clone()]).collect(),
    ));
    tables.push(table(
        p("facDesignCaption"),
        &[(p("facRuns"), "count"), (p("facCorners"), "count"), (p("facCenters"), "count"), (p("facBlocks"), "count")],
        vec![vec![value["n"].clone(), value["cornerPoints"].clone(), value["centerPoints"].clone(), value["blocks"].clone()]],
    ));
    // The coded coefficients.
    let coefficient_name = |c: &Value| -> Value {
        match c["kind"].as_str() {
            Some("constant") => p("regConstant"),
            Some("block") => {
                let b = c["block"].as_u64().unwrap_or(0) as usize;
                m("facBlockCoef", &[("block", block_levels.get(b).cloned().unwrap_or_else(|| json!(b + 1)))])
            }
            Some("centerPoint") => p("facCtPt"),
            _ => label(&c["term"]),
        }
    };
    tables.push(table(
        p("facCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("facEffect"), "sig6"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("regT"), "fixed2"),
            (p("regP"), "p"),
            (p("fitVif"), "fixed2"),
        ],
        coefficients
            .iter()
            .map(|c| {
                // A square's coefficient is a bend, not half a change from low to high.
                let bend = c["kind"] == "term" && term_of(meta, &c["term"]).windows(2).any(|pair| pair[0] == pair[1]);
                vec![
                    coefficient_name(c),
                    if bend { Value::Null } else { c["effect"].clone() },
                    c["coefficient"].clone(),
                    c["se"].clone(),
                    c["t"].clone(),
                    c["p"].clone(),
                    c["vif"].clone(),
                ]
            })
            .collect(),
    ));
    // The model summary.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    tables.push(table(
        p("regSummaryCaption"),
        &[(p("regS"), "sig6"), (p("regRsq"), "fixed2"), (p("regRsqAdj"), "fixed2"), (p("regRsqPred"), "fixed2")],
        vec![vec![value["s"].clone(), pct("rSquared"), pct("rSquaredAdj"), pct("rSquaredPred")]],
    ));
    // The analysis of variance.
    let rows: Vec<Vec<Value>> = anova_lines
        .iter()
        .map(|line| {
            let name = match line["kind"].as_str() {
                Some("model") => p("facModel"),
                Some("blocks") => p("facBlocksLine"),
                Some("order") => match line["order"].as_u64() {
                    Some(1) => p("facLinear"),
                    order => m("facWay", &[("order", json!(order.unwrap_or(2).to_string()))]),
                },
                Some("term") => m("facTermLine", &[("name", label(&line["term"]))]),
                Some("squares") => p("scrSquares"),
                Some("curvature") => p("facCurvature"),
                Some("error") => p("regError"),
                Some("lackOfFit") => p("fitLackOfFit"),
                Some("pureError") => p("fitPureError"),
                _ => p("regTotal"),
            };
            vec![name, line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
        })
        .collect();
    tables.push(table(
        p("regAnovaCaption"),
        &[
            (p("regSource"), "text"),
            (p("regDf"), "count"),
            (p("fitAdjSs"), "sig6"),
            (p("fitAdjMs"), "sig6"),
            (p("regF"), "fixed2"),
            (p("regP"), "p"),
        ],
        rows,
    ));
    // Lenth's margins.
    if let Some(lenth) = value["lenth"].as_object() {
        tables.push(table(
            p("facLenthCaption"),
            &[(p("facPse"), "sig6"), (p("facMe"), "sig6"), (p("facSme"), "sig6"), (p("regDf"), "fixed2")],
            vec![vec![lenth["pse"].clone(), lenth["me"].clone(), lenth["sme"].clone(), lenth["df"].clone()]],
        ));
    }
    // The terms left out and the alias chains.
    let aliased = value["aliased"].as_array().cloned().unwrap_or_default();
    if !aliased.is_empty() {
        tables.push(table(
            p("facAliasedCaption"),
            &[(p("regTerm"), "text"), (p("facSameAs"), "text")],
            aliased
                .iter()
                .map(|a| {
                    let with = if a["with"].is_u64() {
                        if a["sign"].as_i64() == Some(-1) { m("facNegative", &[("term", label(&a["with"]))]) } else { label(&a["with"]) }
                    } else if a["blocks"].as_bool() == Some(true) {
                        p("facBlocksWith")
                    } else {
                        p("facCombination")
                    };
                    vec![label(&a["term"]), with]
                })
                .collect(),
        ));
    }
    let chains = value["aliases"].as_array().cloned().unwrap_or_default();
    if !chains.is_empty() {
        tables.push(table(
            p("facAliasCaption"),
            &[(p("regTerm"), "text"), (p("facAliases"), "text")],
            chains
                .iter()
                .map(|chain| {
                    let aliases: Vec<String> = chain["aliases"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|a| {
                            let factors: Vec<usize> =
                                a["factors"].as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect();
                            let name = term_label(meta, &factors);
                            if a["sign"].as_i64() == Some(-1) { format!("−{name}") } else { name }
                        })
                        .collect();
                    vec![label(&chain["term"]), json!(aliases.join(", "))]
                })
                .collect(),
        ));
    }
    // The unusual observations.
    let unusual = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        tables.push(table(
            p("regUnusualCaption"),
            &[
                (p("regObs"), "count"),
                (m("regName", &[("name", response.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
                (p("regNote"), "text"),
            ],
            unusual
                .iter()
                .map(|u| {
                    let note = match (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true)) {
                        (true, true) => "regNoteBoth",
                        (true, false) => "regNoteR",
                        _ => "regNoteX",
                    };
                    vec![u["row"].clone(), u["y"].clone(), u["fit"].clone(), u["residual"].clone(), u["standardized"].clone(), p(note)]
                })
                .collect(),
        ));
    }

    let plots = effects_plots(value, &alpha_text, &label);
    Some((tables, plots))
}

/// The effects plots of the effects, their critical t or Lenth's margins in `value`: the Pareto chart,
/// the normal plot and the half-normal plot.
pub(crate) fn effects_plots(value: &Value, alpha_text: &Value, label: &dyn Fn(&Value) -> Value) -> Vec<Value> {
    let effects = value["effects"].as_array().cloned().unwrap_or_default();
    let judged = value["critical"].is_number();
    let lenth = value["lenth"].as_object();
    let mut plots = Vec::new();
    if !effects.is_empty() {
        let labels: Vec<Value> = effects.iter().map(|e| label(&e["term"])).collect();
        let plotted: Vec<f64> = effects
            .iter()
            .map(|e| if judged { e["standardized"].as_f64().unwrap_or(0.0) } else { e["effect"].as_f64().unwrap_or(0.0) })
            .collect();
        let absolute: Vec<f64> = plotted.iter().map(|v| v.abs()).collect();
        let significant: Vec<bool> = effects.iter().map(|e| e["significant"].as_bool() == Some(true)).collect();
        let (reference, reference_name, scale) = if judged {
            (value["critical"].clone(), p("facCritical"), json!(1.0))
        } else if let Some(lenth) = lenth {
            (lenth["me"].clone(), p("facMe"), lenth["pse"].clone())
        } else {
            (Value::Null, Value::Null, Value::Null)
        };
        let scores = |key: &str| -> Vec<Value> { effects.iter().map(|e| e[key].clone()).collect() };
        let key = |name: &str| m(name, &[("alpha", alpha_text.clone())]);
        let (pareto, normal, half, axis, abs_axis) = if judged {
            ("facParetoStd", "facNormalStd", "facHalfStd", "facStdEffect", "facAbsStdEffect")
        } else {
            ("facParetoEffects", "facNormalEffects", "facHalfEffects", "facEffectAxis", "facAbsEffect")
        };
        plots.push(json!({
            "title": p(pareto),
            "xTitle": p(abs_axis),
            "yTitle": p("regTerm"),
            "kind": "pareto",
            "labels": labels,
            "values": absolute,
            "significant": significant,
            "reference": reference,
            "referenceName": reference_name,
            "key": key("facParetoKey"),
        }));
        plots.push(json!({
            "title": p(normal),
            "xTitle": p(axis),
            "yTitle": p("facNormalScore"),
            "kind": "normal",
            "labels": labels,
            "values": plotted,
            "scores": scores("normalScore"),
            "significant": significant,
            "scale": scale,
            "key": key("facNormalKey"),
        }));
        plots.push(json!({
            "title": p(half),
            "xTitle": p(abs_axis),
            "yTitle": p("facHalfScore"),
            "kind": "halfNormal",
            "labels": labels,
            "values": absolute,
            "scores": scores("halfNormalScore"),
            "significant": significant,
            "scale": scale,
            "key": key("facHalfKey"),
        }));
    }
    plots
}

/// Analyze factorial design's result, from the engine's output and the builder's meta.
pub fn read_factorial(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::factorial as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (tables, plots) = tables_and_plots(&meta, &value)?;
    let readings = words::readings(&meta, &value);
    let (plain, details) = words::factorial_story(&meta, &value);
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.factorial.analyze",
        "decimals": meta["decimals"].as_u64().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("facEffectTerm", "glossaryFacEffect"),
            ("facAliasTerm", "glossaryFacAlias"),
            ("facLenthTerm", "glossaryFacLenth"),
            ("regRsqTerm", "glossaryRegRsq"),
            ("regResidTerm", "glossaryRegResid"),
        ]),
    });
    if !plots.is_empty() {
        result["effects"] = json!(plots);
    }
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    if !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    finish(result)
}
