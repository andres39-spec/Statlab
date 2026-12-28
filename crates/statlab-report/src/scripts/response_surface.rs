//! Stat › DOE › Response surface design › Analyze response surface design: the Show-code Python
//! that fits the design exactly, in Python's fractions, as the engine fits it in double-double
//! (statlab-engine's `response_surface.rs`): the coded coefficients, the analysis of variance with
//! the blocks, the linear terms, the squares, the interactions and the lack of fit, the equation in
//! uncoded units and the stationary point with its eigenvalues; the same data for the engine; and
//! the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_texts, values_of};

/// The fewest and the most factors a response surface design can have.
pub const FEWEST_FACTORS: usize = 2;
pub const MOST_FACTORS: usize = 10;

/// The terms of the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceModel {
    /// The linear terms alone.
    Linear,
    /// The linear terms and the squares.
    Squares,
    /// The linear terms and the two-factor interactions.
    Interactions,
    /// The linear terms, the squares and the interactions: a full quadratic.
    Full,
}

impl SurfaceModel {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "linear" => Some(Self::Linear),
            "squares" => Some(Self::Squares),
            "interactions" => Some(Self::Interactions),
            "full" => Some(Self::Full),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Squares => "squares",
            Self::Interactions => "interactions",
            Self::Full => "full",
        }
    }
}

/// Analyze response surface design's settings, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceSettings {
    pub response: usize,
    pub factors: Vec<usize>,
    /// Each factor's levels coded −1 and +1, if given; else they come from its column's values.
    pub levels: Vec<Option<[f64; 2]>>,
    pub blocks: Option<usize>,
    pub model: SurfaceModel,
    pub alpha: f64,
    pub residuals: bool,
}

/// The terms of a model of k factors: the linear terms, then the squares, then the interactions.
pub fn surface_terms(k: usize, model: SurfaceModel) -> Vec<Vec<usize>> {
    let mut terms: Vec<Vec<usize>> = (0..k).map(|a| vec![a]).collect();
    if matches!(model, SurfaceModel::Squares | SurfaceModel::Full) {
        terms.extend((0..k).map(|a| vec![a, a]));
    }
    if matches!(model, SurfaceModel::Interactions | SurfaceModel::Full) {
        for a in 0..k {
            terms.extend((a + 1..k).map(|c| vec![a, c]));
        }
    }
    terms
}

/// The levels a factor is coded by: with exactly five different values set evenly about the
/// middle one (a central composite design's −α, −1, 0, +1, +α), the second and fourth; otherwise
/// the smallest and the largest. As statlab-engine's `coding_levels`.
pub fn coding_levels(values: &[f64]) -> Option<[f64; 2]> {
    let mut levels: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    levels.sort_by(f64::total_cmp);
    levels.dedup();
    let n = levels.len();
    if n < 2 {
        return None;
    }
    if n == 5 {
        let middle = levels[2];
        let tolerance = 1e-9 * (levels[4] - levels[0]);
        let even = |a: f64, b: f64| ((middle - a) - (b - middle)).abs() <= tolerance;
        if even(levels[0], levels[4]) && even(levels[1], levels[3]) {
            return Some([levels[1], levels[3]]);
        }
    }
    Some([levels[0], levels[n - 1]])
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2  # an error sum of squares at most this share of the total is 0
LEVERAGE_ONE = Fraction(1, 10**12)  # a leverage this close to 1 is 1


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
    """a·c = b by Gauss-Jordan elimination in exact fractions; None when a is singular."""
    k = len(a)
    rows_ = [[Fraction(v) for v in list(a[i]) + list(b[i])] for i in range(k)]
    for col in range(k):
        pivot = next((r for r in range(col, k) if rows_[r][col] != 0), None)
        if pivot is None:
            return None
        rows_[col], rows_[pivot] = rows_[pivot], rows_[col]
        lead = rows_[col][col]
        rows_[col] = [v / lead for v in rows_[col]]
        for r in range(k):
            if r != col and rows_[r][col] != 0:
                factor = rows_[r][col]
                rows_[r] = [v - factor * w for v, w in zip(rows_[r], rows_[col])]
    return [row[k:] for row in rows_]


def kind_of(term):
    return "linear" if len(term) == 1 else "square" if term[0] == term[1] else "interaction"


n, k = len(y), len(x)
Y = [Fraction(v) for v in y]
# Each factor's midpoint m and half range h, as doubles, and each row's coded value (x - m)/h.
coding = [(low + (high - low) / 2, (high - low) / 2) for low, high in ranges]
coded = [[(Fraction(v) - Fraction(middle)) / Fraction(half) for v in f] for f, (middle, half) in zip(x, coding)]
# A center point within 1e-9 of the middle: levels written as decimals can miss it by a unit in the last place.
center_points = sum(all(abs(c[i]) <= Fraction(1e-9) for c in coded) for i in range(n))
block_count = max(blocks) + 1 if blocks else 1

# ---- The design matrix: the constant, the blocks, the terms --------------------------------------
sources, X = [{"kind": "constant"}], [[Fraction(1)] * n]
for b in range(block_count - 1):
    sources.append({"kind": "block", "block": b})
    X.append([Fraction(1 if blocks[i] == b else -1 if blocks[i] == block_count - 1 else 0) for i in range(n)])
for t, term in enumerate(terms):
    sources.append({"kind": "term", "term": t})
    X.append([math.prod((coded[f][i] for f in term), start=Fraction(1)) for i in range(n)])

# A column is aliased when it is exactly a combination of the columns kept before it.
basis, keep, aliased = [], [], []
for column in X:
    left = list(column)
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

# ---- The coded coefficients -------------------------------------------------------------------------
coefficients = []
for j, source in enumerate(sources):
    if aliased[j]:
        continue
    a = keep.index(j)
    coefficient = to_float(b[a])
    se = root(mse * inverse[a][a]) if df > 0 else None
    t = coefficient / se if se else None
    column_mean = sum(X[j]) / n
    entry = dict(source)
    entry.update({
        "coefficient": coefficient,
        "se": se,
        "t": t,
        "p": None if t is None else float(2 * stats.t.sf(abs(t), df)),
        "vif": None if j == 0 else to_float(inverse[a][a] * sum((v - column_mean) ** 2 for v in X[j])),
    })
    coefficients.append(entry)
model = [source["term"] for j, source in enumerate(sources) if source["kind"] == "term" and not aliased[j]]
left_out = [source["term"] for j, source in enumerate(sources) if source["kind"] == "term" and aliased[j]]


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
    x_ = solve(V, [[v] for v in bb])
    return line(len(own), max(sum(bi * xi[0] for bi, xi in zip(bb, x_)), Fraction(0)))


anova = [dict(kind="model", **line(p - 1, max(sst - sse, Fraction(0))))]
if block_count > 1:
    anova.append(dict(kind="blocks", **group([j for j, s_ in enumerate(sources) if s_["kind"] == "block"])))
for kind in ("linear", "square", "interaction"):
    own = [j for j, s_ in enumerate(sources) if s_["kind"] == "term" and kind_of(terms[s_["term"]]) == kind]
    if all(aliased[j] for j in own):
        continue
    anova.append(dict(kind=kind, **group(own)))
    for j in own:
        if not aliased[j]:
            anova.append(dict(kind="term", term=sources[j]["term"], **group([j])))
anova.append(dict(kind="error", **dict(line(df, sse), f=None, p=None)))  # the error has no test of its own
# Pure error: the rows of the same settings and block.
groups = {}
for i in range(n):
    groups.setdefault(tuple(f[i] for f in x) + ((blocks[i] if blocks else 0),), []).append(Y[i])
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

# ---- The equation in uncoded units, exact from the coefficients as reported: (x - m)/h for each factor
reported = {tuple(terms[c["term"]]): Fraction(c["coefficient"]) for c in coefficients if c["kind"] == "term"}
constant = Fraction(coefficients[0]["coefficient"])
sums = {(): constant}


def add(key, value):
    sums[key] = sums.get(key, Fraction(0)) + value


for term in terms:
    if tuple(term) not in reported:
        continue
    bt = reported[tuple(term)]
    if len(term) == 1:
        middle, half = map(Fraction, coding[term[0]])
        add((term[0],), bt / half)
        add((), -bt * middle / half)
    else:
        a, c = term
        (ma, ha), (mc, hc) = map(Fraction, coding[a]), map(Fraction, coding[c])
        scale = bt / (ha * hc)
        add((a, c), scale)
        if a == c:
            add((a,), -2 * scale * ma)
        else:
            add((a,), -scale * mc)
            add((c,), -scale * ma)
        add((), scale * ma * mc)
order = lambda key: (0 if not key else 1 if len(key) == 1 else 2 if key[0] == key[1] else 3, list(key))
equation = [{"factors": list(f), "coefficient": to_float(v)} for f, v in sorted(sums.items(), key=lambda kv: order(kv[0]))]
equation = [term for term in equation if term["coefficient"] is not None]

# ---- The stationary point x_s = -B^-1 b / 2, when every factor has its linear term and its square --
stationary = None
asked = [tuple(t) for t in terms]
if all((a,) in reported and (a, a) in reported for a in range(k)) and all(
        (a, c) in reported for a in range(k) for c in range(a + 1, k) if (a, c) in asked):
    linear = [reported[(a,)] for a in range(k)]
    B = [[Fraction(0)] * k for _ in range(k)]
    for a in range(k):
        B[a][a] = reported[(a, a)]
        for c in range(a + 1, k):
            B[a][c] = B[c][a] = reported.get((a, c), Fraction(0)) / 2
    point = solve(B, [[-v / 2] for v in linear])
    eigenvalues = sorted(np.linalg.eigvalsh(np.array([[float(v) for v in row] for row in B])).tolist(), reverse=True)
    # A curvature within 1e-9 of the response's spread is none: on a ridge or a plane the squares are
    # rounding dust, and there is no single top or bottom.
    curved = sst > 0 and all(Fraction(v) ** 2 > Fraction(1e-9) ** 2 * sst / n for v in eigenvalues)
    if point is not None and curved:
        point = [row[0] for row in point]
        uncoded = [to_float(Fraction(coding[a][0]) + point[a] * Fraction(coding[a][1])) for a in range(k)]
        kind = "maximum" if all(v < 0 for v in eigenvalues) else "minimum" if all(v > 0 for v in eigenvalues) else "saddle"
        stationary = {
            "coded": [to_float(v) for v in point], "uncoded": uncoded,
            "fit": to_float(constant + sum(xa * ba for xa, ba in zip(point, linear)) / 2),
            "eigenvalues": eigenvalues, "kind": kind,
            "inside": all(min(x[a]) <= uncoded[a] <= max(x[a]) for a in range(k)),
        }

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
        unusual.append({"row": rows[i], "y": y[i], "fit": to_float(fits[i]), "residual": to_float(0 if sse == 0 else e[i]),
                        "standardized": standardized[i], "largeResidual": large, "unusualX": unusual_x})

result = {
    "n": n, "rank": p, "blocks": block_count, "centerPoints": center_points, "model": model, "aliased": left_out,
    "coefficients": coefficients, "s": s, "rSquared": r_squared, "rSquaredAdj": r_squared_adj,
    "rSquaredPred": r_squared_pred, "press": to_float(press), "anova": anova, "equation": equation,
    "stationary": stationary, "fits": [to_float(v) for v in fits],
    "residuals": [to_float(0 if sse == 0 else v) for v in e], "standardized": standardized,
    "leverage": [to_float(h) for h in leverage], "unusual": unusual,
}


def term_name(term):
    return "*".join(letters[f] for f in term)


print(f"{'Term':<10}{'Coef':>12}{'SE Coef':>12}{'T':>9}{'P':>9}")
for c in coefficients:
    name = "Constant" if c["kind"] == "constant" else f"Block {c['block'] + 1}" if c["kind"] == "block" else term_name(terms[c["term"]])
    cells = [c["coefficient"], c["se"], c["t"], c["p"]]
    print(f"{name:<10}" + "".join(f"{'' if v is None else f'{v:.6g}':>{w}}" for v, w in zip(cells, (12, 12, 9, 9))))
if s is not None:
    print(f"S = {s:.6g}, R-sq = {100 * r_squared:.2f}%" if r_squared is not None else f"S = {s:.6g}")
if stationary is not None:
    at = ", ".join(f"{names[a]} = {v:.6g}" for a, v in enumerate(stationary["uncoded"]))
    print(f"Stationary point ({stationary['kind']}): {at}, fit {stationary['fit']:.6g}")
"#;

/// A column of numbers as Python reads them back exactly.
fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of Analyze response surface design: its Python, its meta and the engine's input.
pub fn response_surface_script(
    worksheet: &Worksheet,
    settings: &SurfaceSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let k = settings.factors.len();
    if !(FEWEST_FACTORS..=MOST_FACTORS).contains(&k) {
        return Err(format!("Choose from {FEWEST_FACTORS} to {MOST_FACTORS} factors."));
    }
    for &column in &settings.factors {
        let Some(c) = worksheet.columns.get(column) else { return Err("A factor is not in the worksheet.".to_owned()) };
        if c.kind == ColumnType::Text {
            return Err(format!(
                "{} must hold numbers: a response surface design's factors are settings on a scale.",
                variable_name(worksheet, column)
            ));
        }
    }
    let block_index = settings
        .blocks
        .map(|column| group_index(worksheet, Some(column), regional, natural).ok_or("The blocks column is not in the worksheet."))
        .transpose()?;
    let response = values_of(worksheet, settings.response);
    let factor_values: Vec<&[statlab_data::worksheet::CellValue]> = settings.factors.iter().map(|&c| values_of(worksheet, c)).collect();
    // The rows where the response, every factor and the block have a value.
    let end = response.len().max(factor_values.iter().map(|f| f.len()).max().unwrap_or(0));
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            response.get(i).and_then(finite).is_some()
                && factor_values.iter().all(|f| f.get(i).and_then(finite).is_some())
                && block_index.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some())
        })
        .collect();
    let terms = surface_terms(k, settings.model);
    if used.len() < terms.len() + 2 {
        return Err(format!(
            "The model has {} coefficients, so the design needs at least {} runs with a response and every factor.",
            terms.len() + 1,
            terms.len() + 2
        ));
    }
    let y: Vec<f64> = used.iter().filter_map(|&i| finite(&response[i])).collect();
    let x: Vec<Vec<f64>> = factor_values.iter().map(|f| used.iter().filter_map(|&i| finite(&f[i])).collect()).collect();
    let names: Vec<String> = settings.factors.iter().map(|&c| variable_name(worksheet, c)).collect();
    // Each factor is coded from every value in its column, so a run whose response is missing
    // does not move the levels the rest are coded by.
    // Levels the user gives (a design whose runs missed their settings) take their place.
    if !settings.levels.is_empty() && settings.levels.len() != k {
        return Err("Give each factor's levels, or none.".to_owned());
    }
    let mut ranges: Vec<[f64; 2]> = Vec::with_capacity(k);
    for (j, (column, name)) in factor_values.iter().zip(&names).enumerate() {
        let values: Vec<f64> = column.iter().filter_map(finite).collect();
        let range = match settings.levels.get(j).copied().flatten() {
            Some([low, high]) if low.is_finite() && high.is_finite() && low < high => [low, high],
            Some(_) => return Err(format!("{name}'s low level must be below its high level.")),
            None => coding_levels(&values).ok_or_else(|| format!("{name} must take at least two different values."))?,
        };
        if values.iter().all(|&v| v == values[0]) {
            return Err(format!("{name} must take at least two different values."));
        }
        ranges.push(range);
    }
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
    let response_name = variable_name(worksheet, settings.response);
    let letters = statlab_data::doe_design::factor_letters(k);
    let ranges_py = format!("[{}]", ranges.iter().map(|r| py_list(r)).collect::<Vec<_>>().join(", "));
    let mut code = format!(
        "# Analyze response surface design of {response_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import stats\n\n# The response ({response_name}) in the rows where it, every factor and the block have a value.\ny = {}\n# The factors, their letters, and each one's value in each row.\nnames = {}\nletters = {}\nx = [\n{}\n]\n# Each factor's levels coded -1 and +1: as given, or from every value in its column (a central composite design's cube, or the lowest and highest values).\nranges = {}\n# Each row's block, from 0 (None: one block).\nblocks = {}\n# The terms: [a] a factor, [a, a] its square, [a, b] two factors' interaction (0 the first factor).\nterms = {}\nalpha = {}  # the significance level\nrows = [{}]  # each row's place in the worksheet\n",
        py_list(&y),
        json_texts(&names),
        json_texts(&letters),
        x.iter().map(|values| format!("    {},", py_list(values))).collect::<Vec<_>>().join("\n"),
        ranges_py,
        blocks
            .as_ref()
            .map_or_else(|| "None".to_owned(), |b| format!("[{}]", b.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))),
        serde_json::to_string(&terms).unwrap_or_default(),
        js::number_to_string(settings.alpha),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response_name,
        "factors": names.iter().zip(&letters).zip(&ranges).map(|((name, letter), range)| json!({
            "name": name,
            "letter": letter,
            "low": range[0],
            "high": range[1],
        })).collect::<Vec<_>>(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms,
        "model": settings.model.key(),
        "alpha": settings.alpha,
        "residuals": settings.residuals,
        "decimals": data_decimals(response.iter()),
    });
    let input = json!({
        "y": y,
        "factors": x,
        "ranges": ranges,
        "blocks": blocks,
        "terms": terms,
        "alpha": settings.alpha,
        "rows": rows,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// Analyze response surface design's result, from the engine's output and the builder's meta.
pub fn read_response_surface(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::response_surface::{self as words, term_label, term_of, uncoded_label};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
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
    let label = |t: &Value| json!(term_label(&meta, &term_of(&meta, t)));
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let block_levels = meta["blockLevels"].as_array().cloned().unwrap_or_default();
    let mut tables = Vec::new();

    // The factors and their coding, and the design.
    tables.push(table(
        p("facFactorsCaption"),
        &[(p("facFactor"), "text"), (p("facName"), "text"), (p("rsmCodedLow"), "sig6"), (p("rsmCodedHigh"), "sig6")],
        factors.iter().map(|f| vec![f["letter"].clone(), f["name"].clone(), f["low"].clone(), f["high"].clone()]).collect(),
    ));
    tables.push(table(
        p("facDesignCaption"),
        &[(p("facRuns"), "count"), (p("facCenters"), "count"), (p("facBlocks"), "count")],
        vec![vec![value["n"].clone(), value["centerPoints"].clone(), value["blocks"].clone()]],
    ));
    // The coded coefficients.
    let coefficient_name = |c: &Value| -> Value {
        match c["kind"].as_str() {
            Some("constant") => p("regConstant"),
            Some("block") => {
                let b = c["block"].as_u64().unwrap_or(0) as usize;
                m("facBlockCoef", &[("block", block_levels.get(b).cloned().unwrap_or_else(|| json!(b + 1)))])
            }
            _ => label(&c["term"]),
        }
    };
    tables.push(table(
        p("facCoefCaption"),
        &[
            (p("regTerm"), "text"),
            (p("regCoef"), "sig6"),
            (p("regSeCoef"), "sig4"),
            (p("regT"), "fixed2"),
            (p("regP"), "p"),
            (p("fitVif"), "fixed2"),
        ],
        coefficients
            .iter()
            .map(|c| vec![coefficient_name(c), c["coefficient"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone(), c["vif"].clone()])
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
                Some("linear") => p("facLinear"),
                Some("square") => p("rsmSquare"),
                Some("interaction") => p("rsmInteraction"),
                Some("term") => m("facTermLine", &[("name", label(&line["term"]))]),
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
    // The equation in uncoded units.
    let equation = value["equation"].as_array().cloned().unwrap_or_default();
    if !equation.is_empty() {
        tables.push(table(
            p("facEquationCaption"),
            &[(p("regTerm"), "text"), (p("regCoef"), "sig6")],
            equation.iter().map(|t| vec![uncoded_label(&meta, &t["factors"]), t["coefficient"].clone()]).collect(),
        ));
    }
    // The stationary point.
    if let Some(stationary) = value["stationary"].as_object() {
        let coded = stationary.get("coded").and_then(Value::as_array).cloned().unwrap_or_default();
        let uncoded = stationary.get("uncoded").and_then(Value::as_array).cloned().unwrap_or_default();
        tables.push(table(
            p("rsmStationaryCaption"),
            &[(p("facFactor"), "text"), (p("facName"), "text"), (p("rsmCoded"), "sig6"), (p("rsmUncoded"), "sig6")],
            factors
                .iter()
                .enumerate()
                .map(|(a, f)| {
                    vec![
                        f["letter"].clone(),
                        f["name"].clone(),
                        coded.get(a).cloned().unwrap_or(Value::Null),
                        uncoded.get(a).cloned().unwrap_or(Value::Null),
                    ]
                })
                .collect(),
        ));
        tables.push(table(
            p("rsmKindCaption"),
            &[(m("rsmFitAt", &[("response", response.clone())]), "sig6"), (p("rsmKind"), "text")],
            vec![vec![
                stationary.get("fit").cloned().unwrap_or(Value::Null),
                p(match stationary.get("kind").and_then(Value::as_str) {
                    Some("maximum") => "rsmMaximum",
                    Some("minimum") => "rsmMinimum",
                    _ => "rsmSaddle",
                }),
            ]],
        ));
        let eigenvalues = stationary.get("eigenvalues").and_then(Value::as_array).cloned().unwrap_or_default();
        tables.push(table(p("rsmEigenCaption"), &[(p("rsmEigenvalue"), "sig6")], eigenvalues.iter().map(|v| vec![v.clone()]).collect()));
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

    let readings = words::readings(&meta, &value);
    let (plain, details) = words::surface_story(&meta, &value);
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.response-surface.analyze",
        "decimals": meta["decimals"].as_u64().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("rsmSurfaceTerm", "glossaryRsmSurface"),
            ("rsmStationaryTerm", "glossaryRsmStationary"),
            ("regRsqTerm", "glossaryRegRsq"),
            ("regResidTerm", "glossaryRegResid"),
        ]),
    });
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    if !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    finish(result)
}
