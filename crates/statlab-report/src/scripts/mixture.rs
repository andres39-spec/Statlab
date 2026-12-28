//! Stat › DOE › Mixture design › Analyze mixture design: the Show-code Python that fits Scheffé's
//! model exactly, in Python's fractions, as the engine fits it in double-double (statlab-engine's
//! `mixture.rs`): the coefficients, the analysis of variance with the linear terms, each group of
//! blending terms and the lack of fit, and Cox's response trace; the same data for the engine; and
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

/// The fewest and the most components a mixture can have.
pub const FEWEST_COMPONENTS: usize = 2;
pub const MOST_COMPONENTS: usize = 10;

/// Scheffé's models.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixtureModel {
    Linear,
    Quadratic,
    SpecialCubic,
    FullCubic,
}

impl MixtureModel {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "linear" => Some(Self::Linear),
            "quadratic" => Some(Self::Quadratic),
            "specialCubic" => Some(Self::SpecialCubic),
            "fullCubic" => Some(Self::FullCubic),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Quadratic => "quadratic",
            Self::SpecialCubic => "specialCubic",
            Self::FullCubic => "fullCubic",
        }
    }
}

/// Analyze mixture design's settings, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct MixtureSettings {
    pub response: usize,
    pub components: Vec<usize>,
    pub blocks: Option<usize>,
    pub model: MixtureModel,
    pub pseudo: bool,
    pub alpha: f64,
    pub trace: bool,
    pub residuals: bool,
}

/// The terms of a model of q components, as statlab-engine's `mixture_terms`: the linear terms,
/// the quadratic, the full cubic's differences, then the special cubic's products of three. Each is
/// its components and whether it carries the first two's difference.
pub fn mixture_terms(q: usize, model: MixtureModel) -> Vec<(Vec<usize>, bool)> {
    let mut terms: Vec<(Vec<usize>, bool)> = (0..q).map(|a| (vec![a], false)).collect();
    if model == MixtureModel::Linear {
        return terms;
    }
    let pairs: Vec<(usize, usize)> = (0..q).flat_map(|a| (a + 1..q).map(move |b| (a, b))).collect();
    terms.extend(pairs.iter().map(|&(a, b)| (vec![a, b], false)));
    if model == MixtureModel::FullCubic {
        terms.extend(pairs.iter().map(|&(a, b)| (vec![a, b], true)));
    }
    if matches!(model, MixtureModel::SpecialCubic | MixtureModel::FullCubic) {
        for a in 0..q {
            for b in a + 1..q {
                terms.extend((b + 1..q).map(|c| (vec![a, b, c], false)));
            }
        }
    }
    terms
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2  # an error sum of squares at most this share of the total is 0
LEVERAGE_ONE = Fraction(1, 10**12)  # a leverage this close to 1 is 1
POINTS = 31  # the points along each response trace
SAME_SHARE = Fraction(1, 10**12)  # two shares closer than this are the same share
SAME_BLEND = Fraction(1, 10**9)  # two runs whose proportions are all this close are the same blend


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


def quadratic_form(V, bb):
    """b'V^-1 b, at least 0."""
    c = solve(V, [[v] for v in bb])
    return max(sum(bi * ci[0] for bi, ci in zip(bb, c)), Fraction(0))


def kind_of(term):
    components, difference = term
    return "linear" if len(components) == 1 else ("fullCubic" if difference else "quadratic") if len(components) == 2 else "specialCubic"


def value(term, z):
    """A term's value at a blend: the product of its components, times the first two's difference for a full cubic term."""
    components, difference = term
    v = math.prod((z[c] for c in components), start=Fraction(1))
    if not difference:
        return v
    gap = z[components[0]] - z[components[1]]
    # Shares within 1e-12 of each other are the same share, as the engine reads them.
    return 0 if abs(gap) < SAME_SHARE else v * gap


n, q = len(y), len(amounts)
Y = [Fraction(v) for v in y]
# Each run's proportions: its amounts over its own total.
totals = [sum(Fraction(c[i]) for c in amounts) for i in range(n)]
x = [[Fraction(c[i]) / totals[i] for i in range(n)] for c in amounts]
low, high = [min(c) for c in x], [max(c) for c in x]
# Pseudo-components z = (x - L)/(1 - sum L), L each component's smallest proportion; else z = x.
lower = low if pseudo else [Fraction(0)] * q
scale = 1 - sum(lower)
to_z = lambda blend: [(v - l) / scale for v, l in zip(blend, lower)]
z = [to_z([x[j][i] for j in range(q)]) for i in range(n)]
block_count = max(blocks) + 1 if blocks else 1

# ---- The design matrix: the linear terms, the blocks, the blending terms (no constant) --------------
sources, X = [], []
for t in range(q):
    sources.append({"kind": "term", "term": t})
    X.append([value(terms[t], z[i]) for i in range(n)])
for b in range(block_count - 1):
    sources.append({"kind": "block", "block": b})
    X.append([Fraction(1 if blocks[i] == b else -1 if blocks[i] == block_count - 1 else 0) for i in range(n)])
for t in range(q, len(terms)):
    sources.append({"kind": "term", "term": t})
    X.append([value(terms[t], z[i]) for i in range(n)])

# A column is aliased when it is exactly a combination of the columns kept before it.
basis, keep, aliased = [], [], []
for column in X:
    left = list(column)
    for qv, qq in basis:
        projection = sum(a * c for a, c in zip(left, qv)) / qq
        if projection:
            left = [a - projection * c for a, c in zip(left, qv)]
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

# ---- The coefficients: the terms in order, then the blocks; t and p for all but the linear terms ----
column_of = lambda t: sources.index({"kind": "term", "term": t})
order = [column_of(t) for t in range(len(terms))] + [j for j, s_ in enumerate(sources) if s_["kind"] == "block"]
coefficients = []
for j in order:
    if aliased[j]:
        continue
    a = keep.index(j)
    coefficient = to_float(b[a])
    se = root(mse * inverse[a][a]) if df > 0 else None
    tested = not (sources[j]["kind"] == "term" and sources[j]["term"] < q)
    t = coefficient / se if se and tested else None
    entry = dict(sources[j])
    entry.update({"coefficient": coefficient, "se": se, "t": t, "p": None if t is None else float(2 * stats.t.sf(abs(t), df))})
    coefficients.append(entry)
model = [t for t in range(len(terms)) if not aliased[column_of(t)]]
left_out = [t for t in range(len(terms)) if aliased[column_of(t)]]


# ---- The analysis of variance -------------------------------------------------------------------------
def line(df_, ss):
    if df_ == 0:
        return {"df": 0, "ss": None, "ms": None, "f": None, "p": None}
    ms = ss / df_
    f = to_float(ms / mse) if df > 0 and mse > 0 else None
    return {"df": df_, "ss": to_float(ss), "ms": to_float(ms), "f": f, "p": None if f is None else float(stats.f.sf(f, df_, df))}


def group(own):
    """A group's adjusted sum of squares b'V^-1 b over its block V of (X'X)^-1."""
    own = [j for j in own if not aliased[j]]
    if not own:
        return line(0, 0)
    index = [keep.index(j) for j in own]
    return line(len(own), quadratic_form([[inverse[a][c] for c in index] for a in index], [b[a] for a in index]))


anova = [dict(kind="regression", **line(p - 1, max(sst - sse, Fraction(0))))]
if block_count > 1:
    anova.append(dict(kind="blocks", **group([j for j, s_ in enumerate(sources) if s_["kind"] == "block"])))
# The linear terms: whether their coefficients are all equal, (Cb)'(CVC')^-1(Cb) with C the differences from the last.
linear = [keep.index(column_of(t)) for t in range(q) if not aliased[column_of(t)]]
if len(linear) < 2:
    anova.append(dict(kind="linear", **line(0, 0)))
else:
    last, others = linear[-1], linear[:-1]
    V = [[inverse[a][c] - inverse[a][last] - inverse[last][c] + inverse[last][last] for c in others] for a in others]
    anova.append(dict(kind="linear", **line(len(others), quadratic_form(V, [b[a] - b[last] for a in others]))))
for kind in ("quadratic", "fullCubic", "specialCubic"):
    own = [column_of(t) for t in range(len(terms)) if kind_of(terms[t]) == kind]
    if all(aliased[j] for j in own):
        continue
    anova.append(dict(kind=kind, **group(own)))
    for j in own:
        if not aliased[j]:
            anova.append(dict(kind="term", term=sources[j]["term"], **group([j])))
anova.append(dict(kind="error", **dict(line(df, sse), f=None, p=None)))  # the error has no test of its own
# Pure error: the runs of the same proportions and block.
# Proportions within 1e-9 of each other are the same: 29.964 g of 99.88 and 30.03 g of 100.1 are both 30%.
groups = {}
for i in range(n):
    shares, block = [c[i] for c in x], (blocks[i] if blocks else 0)
    key = next((k for k in groups if k[-1] == block and all(abs(a - b) <= SAME_BLEND for a, b in zip(k[:-1], shares))), None)
    groups.setdefault(key or tuple(shares) + (block,), []).append(Y[i])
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

# ---- Each run's leverage, R-sq, R-sq(adj) and R-sq(pred) ----------------------------------------------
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

# ---- Cox's response trace from the average of the different blends, with the coefficients as reported
blends = []
for i in range(n):
    blend = [x[j][i] for j in range(q)]
    if blend not in blends:
        blends.append(blend)
reference = [float(sum(bl[j] for bl in blends) / len(blends)) for j in range(q)]
low_f, high_f = [float(v) for v in low], [float(v) for v in high]
reported = [Fraction(0)] * len(terms)
for c in coefficients:
    if c["kind"] == "term":
        reported[c["term"]] = Fraction(c["coefficient"])
trace = []
for i in range(q):
    si = reference[i]
    rest = 1.0 - si
    lo, hi = low_f[i] - si, high_f[i] - si
    for j in range(q):
        if j == i or reference[j] <= 0:
            continue
        # x_j = s_j - D s_j/(1 - s_i) must stay within the shares component j took.
        hi = min(hi, (reference[j] - low_f[j]) * rest / reference[j])
        lo = max(lo, (reference[j] - high_f[j]) * rest / reference[j])
    if not lo < hi or rest <= 0:
        trace.append({"deviation": [], "fit": []})
        continue
    deviation = [lo + (hi - lo) * k / (POINTS - 1) for k in range(POINTS)]
    fit = []
    for d in deviation:
        blend = [Fraction(si) + Fraction(d) if j == i else Fraction(reference[j]) - Fraction(d) * Fraction(reference[j]) / Fraction(rest)
                 for j in range(q)]
        zs = to_z(blend)
        fit.append(to_float(sum(value(term, zs) * bt for term, bt in zip(terms, reported))))
    trace.append({"deviation": deviation, "fit": fit})

# ---- Each run's standardized residual, and the unusual runs -------------------------------------------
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
    "n": n, "rank": p, "blocks": block_count, "total": to_float(totals[0]), "blends": len(blends), "pseudo": pseudo,
    "lower": [to_float(v) for v in lower], "scale": to_float(scale),
    "terms": [{"components": list(c), "difference": d} for c, d in terms], "model": model, "aliased": left_out,
    "coefficients": coefficients, "s": s, "rSquared": r_squared, "rSquaredAdj": r_squared_adj,
    "rSquaredPred": r_squared_pred, "press": to_float(press), "anova": anova, "reference": reference, "trace": trace,
    "fits": [to_float(v) for v in fits], "residuals": [to_float(0 if sse == 0 else v) for v in e], "standardized": standardized,
    "leverage": [to_float(h) for h in leverage], "unusual": unusual,
}


def term_name(term):
    components, difference = term
    name = "*".join(letters[c] for c in components)
    return f"{name}*({letters[components[0]]}-{letters[components[1]]})" if difference else name


print(f"{'Term':<14}{'Coef':>12}{'SE Coef':>12}{'T':>9}{'P':>9}")
for c in coefficients:
    name = f"Block {c['block'] + 1}" if c["kind"] == "block" else term_name(terms[c["term"]])
    cells = [c["coefficient"], c["se"], c["t"], c["p"]]
    print(f"{name:<14}" + "".join(f"{'' if v is None else f'{v:.6g}':>{w}}" for v, w in zip(cells, (12, 12, 9, 9))))
if s is not None:
    print(f"S = {s:.6g}, R-sq = {100 * r_squared:.2f}%" if r_squared is not None else f"S = {s:.6g}")
"#;

/// A column of numbers as Python reads them back exactly.
fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of Analyze mixture design: its Python, its meta and the engine's input.
pub fn mixture_script(worksheet: &Worksheet, settings: &MixtureSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let q = settings.components.len();
    if !(FEWEST_COMPONENTS..=MOST_COMPONENTS).contains(&q) {
        return Err(format!("Choose from {FEWEST_COMPONENTS} to {MOST_COMPONENTS} components."));
    }
    if q < 3 && settings.model == MixtureModel::SpecialCubic {
        return Err("The special cubic model needs at least three components.".to_owned());
    }
    for &column in &settings.components {
        let Some(c) = worksheet.columns.get(column) else { return Err("A component is not in the worksheet.".to_owned()) };
        if c.kind == ColumnType::Text {
            return Err(format!("{} must hold numbers: each component's amount in each blend.", variable_name(worksheet, column)));
        }
    }
    let block_index = settings
        .blocks
        .map(|column| group_index(worksheet, Some(column), regional, natural).ok_or("The blocks column is not in the worksheet."))
        .transpose()?;
    let response = values_of(worksheet, settings.response);
    let component_values: Vec<&[statlab_data::worksheet::CellValue]> =
        settings.components.iter().map(|&c| values_of(worksheet, c)).collect();
    // The runs where the response, every component and the block have a value.
    let end = response.len().max(component_values.iter().map(|c| c.len()).max().unwrap_or(0));
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            response.get(i).and_then(finite).is_some()
                && component_values.iter().all(|c| c.get(i).and_then(finite).is_some())
                && block_index.as_ref().is_none_or(|g| g.of.get(i).copied().flatten().is_some())
        })
        .collect();
    let terms = mixture_terms(q, settings.model);
    if used.len() < terms.len() {
        return Err(format!(
            "The model has {} terms, so the design needs at least {} runs with a response and every component.",
            terms.len(),
            terms.len()
        ));
    }
    let y: Vec<f64> = used.iter().filter_map(|&i| finite(&response[i])).collect();
    let amounts: Vec<Vec<f64>> = component_values.iter().map(|c| used.iter().filter_map(|&i| finite(&c[i])).collect()).collect();
    let names: Vec<String> = settings.components.iter().map(|&c| variable_name(worksheet, c)).collect();
    if amounts.iter().flatten().any(|&v| v < 0.0) {
        return Err("An amount cannot be below 0.".to_owned());
    }
    // Each component's smallest and largest proportion, for the readings.
    let totals: Vec<f64> = (0..y.len()).map(|i| amounts.iter().map(|c| c[i]).sum()).collect();
    if totals.iter().any(|&t| t <= 0.0 || !t.is_finite()) {
        return Err("Every run needs some of its components.".to_owned());
    }
    let shares: Vec<Vec<f64>> = amounts.iter().map(|c| c.iter().zip(&totals).map(|(a, t)| a / t).collect()).collect();
    let range =
        |values: &[f64]| -> (f64, f64) { values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v))) };
    // The blocks in the runs used, renumbered in the column's order.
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
    let letters = statlab_data::doe_design::factor_letters(q);
    let terms_py = format!(
        "[{}]",
        terms
            .iter()
            .map(|(c, d)| format!("({}, {})", serde_json::to_string(c).unwrap_or_default(), if *d { "True" } else { "False" }))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut code = format!(
        "# Analyze mixture design of {response_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import stats\n\n# The response ({response_name}) in the runs where it, every component and the block have a value.\ny = {}\n# The components, their letters, and each one's amount in each run.\nnames = {}\nletters = {}\namounts = [\n{}\n]\n# Scheffé's terms: (components, difference), the product of the components' proportions, times the first two's difference for a full cubic term.\nterms = {}\npseudo = {}  # fit on the pseudo-components\n# Each run's block, from 0 (None: one block).\nblocks = {}\nalpha = {}  # the significance level\nrows = [{}]  # each run's place in the worksheet\n",
        py_list(&y),
        json_texts(&names),
        json_texts(&letters),
        amounts.iter().map(|values| format!("    {},", py_list(values))).collect::<Vec<_>>().join("\n"),
        terms_py,
        if settings.pseudo { "True" } else { "False" },
        blocks
            .as_ref()
            .map_or_else(|| "None".to_owned(), |b| format!("[{}]", b.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))),
        js::number_to_string(settings.alpha),
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response_name,
        "components": names.iter().zip(&letters).zip(&shares).map(|((name, letter), values)| {
            let (low, high) = range(values);
            json!({ "name": name, "letter": letter, "low": low, "high": high })
        }).collect::<Vec<_>>(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms.iter().map(|(c, d)| json!({ "components": c, "difference": d })).collect::<Vec<_>>(),
        "model": settings.model.key(),
        "pseudo": settings.pseudo,
        "alpha": settings.alpha,
        "trace": settings.trace,
        "residuals": settings.residuals,
        "decimals": data_decimals(response.iter()),
    });
    let input = json!({
        "y": y,
        "components": amounts,
        "model": settings.model.key(),
        "pseudo": settings.pseudo,
        "blocks": blocks,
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

/// Analyze mixture design's result, from the engine's output and the builder's meta.
pub fn read_mixture(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::mixture::{self as words, blending_pairs, term_label};
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let components = meta["components"].as_array()?.clone();
    let terms = meta["terms"].as_array()?;
    let coefficients = value["coefficients"].as_array()?.clone();
    let anova_lines = value["anova"].as_array()?.clone();
    if components.is_empty()
        || coefficients.is_empty()
        || value["model"].as_array()?.iter().any(|t| t.as_u64().is_none_or(|t| t as usize >= terms.len()))
    {
        return None;
    }
    let label = |t: &Value| json!(term_label(&meta, t));
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let block_levels = meta["blockLevels"].as_array().cloned().unwrap_or_default();
    let pseudo = value["pseudo"].as_bool() == Some(true);
    let lower = value["lower"].as_array().cloned().unwrap_or_default();
    let mut tables = Vec::new();

    // The components and the design.
    let mut columns = vec![(p("mixComponent"), "text"), (p("facName"), "text"), (p("mixLowShare"), "sig6"), (p("mixHighShare"), "sig6")];
    if pseudo {
        columns.push((p("mixLowerLimit"), "sig6"));
    }
    tables.push(table(
        p("mixComponentsCaption"),
        &columns,
        components
            .iter()
            .enumerate()
            .map(|(j, c)| {
                let mut row = vec![c["letter"].clone(), c["name"].clone(), c["low"].clone(), c["high"].clone()];
                if pseudo {
                    row.push(lower.get(j).cloned().unwrap_or(Value::Null));
                }
                row
            })
            .collect(),
    ));
    tables.push(table(
        p("facDesignCaption"),
        &[(p("facRuns"), "count"), (p("mixBlends"), "count"), (p("facBlocks"), "count"), (p("mixTotal"), "sig6")],
        vec![vec![value["n"].clone(), value["blends"].clone(), value["blocks"].clone(), value["total"].clone()]],
    ));
    // The coefficients.
    let coefficient_name = |c: &Value| -> Value {
        match c["kind"].as_str() {
            Some("block") => {
                let b = c["block"].as_u64().unwrap_or(0) as usize;
                m("facBlockCoef", &[("block", block_levels.get(b).cloned().unwrap_or_else(|| json!(b + 1)))])
            }
            _ => label(&c["term"]),
        }
    };
    tables.push(table(
        p(if pseudo { "mixCoefPseudoCaption" } else { "mixCoefCaption" }),
        &[(p("regTerm"), "text"), (p("regCoef"), "sig6"), (p("regSeCoef"), "sig4"), (p("regT"), "fixed2"), (p("regP"), "p")],
        coefficients
            .iter()
            .map(|c| vec![coefficient_name(c), c["coefficient"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone()])
            .collect(),
    ));
    // Each pair's blending at half and half.
    let pairs = blending_pairs(&meta, &value);
    if !pairs.is_empty() {
        tables.push(table(
            p("mixBlendingCaption"),
            &[(p("mixPair"), "text"), (p("mixDeparture"), "sig6"), (p("regP"), "p")],
            pairs.iter().map(|pair| vec![pair.label.clone(), json!(pair.departure), pair.p.map_or(Value::Null, |v| json!(v))]).collect(),
        ));
    }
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
                Some("regression") => p("mixRegression"),
                Some("blocks") => p("facBlocksLine"),
                Some("linear") => p("facLinear"),
                Some("quadratic") => p("mixQuadratic"),
                Some("fullCubic") => p("mixFullCubic"),
                Some("specialCubic") => p("mixSpecialCubic"),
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
    // The reference blend of the response trace.
    let show_trace = meta["trace"].as_bool() != Some(false);
    let reference = value["reference"].as_array().cloned().unwrap_or_default();
    if show_trace && reference.len() == components.len() {
        tables.push(table(
            p("mixReferenceCaption"),
            &[(p("mixComponent"), "text"), (p("facName"), "text"), (p("mixShare"), "sig6")],
            components.iter().zip(&reference).map(|(c, r)| vec![c["letter"].clone(), c["name"].clone(), r.clone()]).collect(),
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

    let readings = words::readings(&meta, &value);
    let (plain, details) = words::mixture_story(&meta, &value);
    let mut curves = Vec::new();
    if show_trace {
        let series: Vec<Value> = value["trace"]
            .as_array()
            .into_iter()
            .flatten()
            .zip(&components)
            .enumerate()
            .filter(|(_, (t, _))| t["deviation"].as_array().is_some_and(|d| !d.is_empty()))
            .map(|(j, (t, c))| json!({ "name": c["name"].clone(), "xs": t["deviation"].clone(), "ys": t["fit"].clone(), "color": j }))
            .collect();
        if !series.is_empty() {
            curves.push(json!({
                "title": p("mixTraceTitle"),
                "xTitle": p("mixTraceX"),
                "yTitle": m("rsmFitAt", &[("response", response.clone())]),
                "series": series,
                "marks": [],
                "fitY": true,
                "key": p("mixTraceKey"),
            }));
        }
    }
    let histograms = if meta["residuals"].as_bool() != Some(false) {
        let (residual_curves, histograms) = residual_plots(&value);
        curves.extend(residual_curves);
        histograms
    } else {
        Vec::new()
    };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.mixture.analyze",
        "decimals": meta["decimals"].as_u64().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("mixMixtureTerm", "glossaryMixMixture"),
            ("mixPseudoTerm", "glossaryMixPseudo"),
            ("mixTraceTerm", "glossaryMixTrace"),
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
