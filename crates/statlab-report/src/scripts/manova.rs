//! Stat › ANOVA › MANOVA (P11): the Show-code Python that fits every response by least squares in
//! exact fractions and takes the eigenvalues of E⁻¹H by Jacobi's rotations at 50 digits
//! (statlab-engine's `manova.rs` works both in double-double arithmetic), the same data for the
//! engine, and the reader that turns the engine's output into a "test" result: each term's four
//! tests with its eigenvalues and eigenvectors, the matrices, each response's own analysis of
//! variance, the factors' fitted means and the comparisons of their levels.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::decimal_eigen::DECIMAL_EIGEN;
use super::descriptive::variable_name;
use super::fit_regression::{MOST_LEVELS, glm_terms, predictor_names, term_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The settings of MANOVA as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ManovaSettings {
    pub responses: Vec<usize>,
    /// The covariates.
    pub continuous: Vec<usize>,
    /// The factors.
    pub categorical: Vec<usize>,
    /// "main", "twoWay" or "full", as the general linear model's.
    pub model: String,
    /// Show the sums of squares and cross products and the error's correlations.
    pub matrices: bool,
    /// Show each response's own analysis of variance.
    pub anovas: bool,
    /// Show the fitted means, and the levels compared in pairs.
    pub means: bool,
}

const SCRIPT: &str = r#"
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
p, n, c = len(responses), len(responses[0]["values"]), len(continuous)
if not 2 <= p <= 20:
    raise ValueError("MANOVA takes 2 to 20 responses.")
if any(len(cat["levels"]) < 2 for cat in categorical):
    raise ValueError("A categorical predictor needs at least two levels.")
# Every value exactly as the double it is.
Y = [[Fraction(v) for v in y["values"]] for y in responses]
x_values = [[Fraction(v) for v in col["values"]] for col in continuous]
counts = [len(cat["levels"]) for cat in categorical]
for j, y in enumerate(Y):
    if len(set(y)) == 1:
        raise ValueError(f"Every response needs some spread: response {j + 1} has the same value in every row.")


def coded(g, level, column):
    """A factor's value in the column of one of its levels: 1 at that level, -1 at the last, else 0."""
    return 1 if level == column else -1 if level == counts[g] - 1 else 0


# The design matrix: the constant, then each term's columns.
X, owner = [[Fraction(1)] * n], [None]
shape = [(None, [], [], [])]  # each column's term, covariates, factors and the factors' levels
for t, term in enumerate(terms):
    conts, cats = [f for f in term if f < c], [f - c for f in term if f >= c]
    for levels in itertools.product(*[range(counts[g] - 1) for g in cats]):
        X.append([math.prod([x_values[f][i] for f in conts] + [coded(g, categorical[g]["codes"][i], lv) for g, lv in zip(cats, levels)],
                            start=Fraction(1)) for i in range(n)])
        owner.append(t)
        shape.append((t, conts, cats, levels))


def cross(a, b):
    return [[sum(map(operator.mul, u, v)) for v in b] for u in a]


def spread(values):
    mean = sum(values) / n
    return sum((v - mean) ** 2 for v in values)


XX, XY, YY = cross(X, X), cross(X, Y), cross(Y, Y)
sizes = [Fraction(n)] + [spread(column) for column in X[1:]]
total = [spread(y) for y in Y]


def fit(columns, inverse=False):
    """Least squares on these columns by Gauss-Jordan elimination of the normal equations, in exact
    fractions: the columns kept (an aliased one, a combination of the ones before it, is left out),
    each response's coefficients, the error's sums of squares and cross products, and (X'X)^-1."""
    rows = [[XX[a][b] for b in columns] + XY[a] + ([Fraction(int(a == b)) for b in columns] if inverse else []) for a in columns]
    keep = []
    for j, column in enumerate(columns):
        if len(keep) >= n or sizes[column] == 0 or rows[j][j] <= ALIAS * sizes[column]:
            continue
        lead = rows[j][j]
        rows[j] = [v / lead for v in rows[j]]
        for r, row in enumerate(rows):
            if r != j and row[j] != 0:
                factor = row[j]
                rows[r] = [v - factor * w for v, w in zip(row, rows[j])]
        keep.append(j)
    k = len(columns)
    b = [[rows[j][k + r] for j in keep] for r in range(p)]
    e = [[YY[r][q] - sum(b[r][i] * XY[columns[j]][q] for i, j in enumerate(keep)) for q in range(p)] for r in range(p)]
    return [columns[j] for j in keep], b, e, [[rows[j][k + p + i] for i in keep] for j in keep] if inverse else None


kept, B, E, inverse = fit(list(range(len(X))), inverse=True)
rank = len(kept)
if rank <= 1:
    raise ValueError("None of the terms can be estimated from these data.")
if n < rank + p:
    raise ValueError(f"MANOVA needs at least as many error degrees of freedom as responses: {rank + p} rows for {p} responses "
                     f"and a model with {rank} coefficients.")
df = n - rank


for j in range(p):
    largest = max(abs(v) for v in responses[j]["values"])
    if E[j][j] <= n * (4 * Fraction(2) ** -52 * Fraction(largest)) ** 2:
        raise ValueError(f"Response {j + 1} is fitted exactly by the model, so there is no error left to test the terms against.")
# E = L·D·L' exactly: the pivots D tell a response that is a combination of the ones before it.
L, D = [], []
for i in range(p):
    row = []
    for j in range(i):
        row.append((E[i][j] - sum(row[k] * D[k] * L[j][k] for k in range(j))) / D[j])
    pivot = E[i][i] - sum(row[k] ** 2 * D[k] for k in range(i))
    if pivot <= Fraction(1, 10**12) * E[i][i]:
        raise ValueError(f"Response {i + 1} is a combination of the responses before it once the model is fitted, so it adds "
                         "nothing to them: leave it out.")
    L.append(row)
    D.append(pivot)
roots = [dec(d).sqrt() for d in D]
within = [dec(E[j][j]).sqrt() for j in range(p)]


def forward(b):
    """L^-1 b, exactly."""
    out = []
    for i in range(p):
        out.append(b[i] - sum(L[i][k] * out[k] for k in range(i)))
    return out


def backward(b):
    """L'^-1 b in decimals."""
    out = [Decimal(0)] * p
    for i in reversed(range(p)):
        out[i] = b[i] - sum(dec(L[k][i]) * out[k] for k in range(i + 1, p))
    return out


def test(value, f, df1, df2, exact):
    f = to_float(f)
    return {"value": to_float(value), "f": f, "df1": to_float(df1), "df2": to_float(df2),
            "p": None if f is None else stats.f.sf(f, float(df1), float(df2)), "exact": exact}


def four_tests(H, q):
    """The four tests of a hypothesis on q degrees of freedom, with the eigenvalues of E^-1 H."""
    s = min(p, q)
    m, half = Fraction(abs(p - q) - 1, 2), Fraction(df - p - 1, 2)
    # D^-1/2 L^-1 H L'^-1 D^-1/2 has the eigenvalues of E^-1 H.
    half_way = [forward([H[i][j] for i in range(p)]) for j in range(p)]
    middle = [forward([half_way[j][i] for j in range(p)]) for i in range(p)]
    values, vectors = eigen([[dec(middle[i][j]) / roots[i] / roots[j] for j in range(p)] for i in range(p)])
    zero = max(Decimal("1e-12"), Decimal("1e-28") * values[0])
    lam = [v if v > zero else Decimal(0) for v in values[:s]]
    trace, pillai, rest = sum(lam), sum(v / (1 + v) for v in lam), sum(1 / (1 + v) for v in lam)
    ln_wilks = -sum((1 + v).ln() for v in lam)
    over = p * p + q * q - 5
    t = (Decimal(p * p * q * q - 4) / over).sqrt() if over > 0 else Decimal(1)
    r, u = Fraction(2 * df - p + q - 1, 2), Fraction(p * q - 2, 4)
    df2 = dec(r) * t - 2 * dec(u)
    wilks = test(ln_wilks.exp(), ((-ln_wilks / t).exp() - 1) * df2 / (p * q), p * q, df2, s <= 2)
    df1, df2 = s * (2 * m + s + 1), 2 * (s * half + 1)
    hotelling = test(trace, trace * dec(df2 / (s * df1)), df1, df2, s == 1)
    df2 = s * (2 * half + s + 1)
    pillai = test(pillai, pillai / rest * dec((2 * half + s + 1) / (2 * m + s + 1)), df1, df2, s == 1)
    d = max(p, q)
    roy = test(lam[0], lam[0] * (df - d + q) / d, d, df - d + q, s == 1)
    coefs, standardized = [], []
    for k in range(s):
        if lam[k] == 0 or any(j != k and abs(lam[k] - lam[j]) <= Decimal("1e-9") * max(lam[k], lam[j]) for j in range(s)):
            coefs.append(None)  # no direction, or not a unique one
            standardized.append(None)
            continue
        # The combination of the responses whose standard deviation within the settings is 1.
        a = [x * Decimal(df).sqrt() for x in backward([v / root for v, root in zip(vectors[k], roots)])]
        std = [x * w / Decimal(df).sqrt() for x, w in zip(a, within)]
        big = max(abs(x) for x in std)
        sign = -1 if next(x for x in std if abs(x) >= big * (1 - Decimal("1e-9"))) < 0 else 1
        coefs.append([to_float(sign * x) for x in a])
        standardized.append([to_float(sign * x) for x in std])
    return {"h": [[to_float(v) for v in row] for row in H], "s": s, "m": float(m), "n": float(half), "wilks": wilks, "hotelling": hotelling,
            "pillai": pillai, "roy": roy, "eigenvalues": [to_float(v) for v in lam],
            "proportion": [to_float(v / trace) if trace > 0 else None for v in lam], "vectors": coefs, "standardized": standardized}


# Each term's hypothesis: what the error's matrix grows by when the model is fitted without it.
term_results, hypotheses = [], []
for t in range(len(terms)):
    q = sum(owner[j] == t for j in kept)
    if q == 0:
        term_results.append({"term": t, "df": 0})
        hypotheses.append(None)
        continue
    without = fit([j for j in kept if owner[j] != t])[2]
    H = [[without[r][s] - E[r][s] for s in range(p)] for r in range(p)]
    hypotheses.append((q, H))
    term_results.append({"term": t, "df": q, **four_tests(H, q)})

anovas = []
for r in range(p):
    mse = E[r][r] / df
    lines = []
    for entry in hypotheses:
        if entry is None:
            lines.append({"ss": None, "ms": None, "f": None, "p": None})
            continue
        q, H = entry
        f = to_float(H[r][r] / q / mse)
        lines.append({"ss": to_float(H[r][r]), "ms": to_float(H[r][r] / q), "f": f, "p": None if f is None else stats.f.sf(f, q, df)})
    anovas.append({"terms": lines, "errorSs": to_float(E[r][r]), "errorMs": to_float(mse), "total": to_float(total[r]),
                   "s": to_float(dec(mse).sqrt()), "rSquared": to_float(1 - E[r][r] / total[r]),
                   "rSquaredAdj": to_float(1 - mse * (n - 1) / total[r])})

# The fitted means of each term of factors alone (the other factors' levels weighed alike, each
# covariate at its mean) and Hotelling's T-squared for each pair of a factor's levels; with an
# aliased column they cannot be estimated.
means = comparisons = None
if rank == len(X):
    means, comparisons = [], []
    centers = [sum(col) / n for col in x_values]
    for t, term in enumerate(terms):
        cats = [f - c for f in term]
        if any(f < c for f in term) or math.prod(counts[g] for g in cats) > 300:
            continue
        entries, rows = [], []
        for at in itertools.product(*[range(counts[g]) for g in cats]):
            row = [math.prod([centers[f] for f in conts] + [coded(g, at[cats.index(g)], lv) if g in cats else 0 for g, lv in zip(others, levels)],
                             start=Fraction(1)) for _, conts, others, levels in shape]
            rows.append(row)
            entries.append({"levels": list(at), "n": sum(all(categorical[g]["codes"][i] == lv for g, lv in zip(cats, at)) for i in range(n)),
                            "means": [to_float(sum(map(operator.mul, row, b))) for b in B]})
        means.append({"term": t, "means": entries})
        if len(cats) != 1:
            continue
        k, pairs = len(rows), []
        for i in range(k):
            for j in range(i + 1, k):
                contrast = [a - b for a, b in zip(rows[j], rows[i])]
                h = sum(contrast[a] * sum(map(operator.mul, inverse[a], contrast)) for a in range(rank))
                z = forward([sum(map(operator.mul, contrast, b)) for b in B])
                t2 = df * sum(v * v / d for v, d in zip(z, D)) / h
                f = to_float(t2 * Fraction(df + 1 - p, p * df))
                tail = None if f is None else stats.f.sf(f, p, df + 1 - p)
                pairs.append({"i": i, "j": j, "t2": to_float(t2), "f": f, "p": tail,
                              "adjusted": None if tail is None else min(1.0, tail * (k * (k - 1) // 2))})
        comparisons.append({"term": t, "factor": cats[0], "df1": p, "df2": df + 1 - p, "pairs": pairs})

result = {
    "n": n, "rank": rank, "dfError": df, "error": [[to_float(v) for v in row] for row in E],
    "sds": [to_float(w / Decimal(df).sqrt()) for w in within],
    "partial": [[1.0 if i == j else to_float(dec(E[i][j]) / within[i] / within[j]) for j in range(p)] for i in range(p)],
    "terms": term_results, "responses": anovas, "means": means, "comparisons": comparisons,
}
names = [col["name"] for col in continuous] + [cat["name"] for cat in categorical]
for entry in term_results:
    name = "*".join(names[f] for f in terms[entry["term"]])
    if entry["df"] == 0:
        print(f"{name}: cannot be estimated from these data")
        continue
    print(f"{name}: s = {entry['s']}, m = {entry['m']:g}, n = {entry['n']:g}")
    for label, key in (("Wilks' lambda", "wilks"), ("Lawley-Hotelling trace", "hotelling"), ("Pillai's trace", "pillai"), ("Roy's largest root", "roy")):
        at = entry[key]
        if at["value"] is not None and at["f"] is not None:
            print(f"  {label} = {at['value']:.6g}, F = {at['f']:.6g} on {at['df1']:g} and {at['df2']:g}, p = {at['p']:.4g}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of MANOVA: its Python, its meta and the engine's input.
pub fn manova_script(worksheet: &Worksheet, settings: &ManovaSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let terms = glm_terms(&settings.model, settings.continuous.len(), settings.categorical.len())
        .ok_or("The model must be the main effects, two-way interactions or a full factorial.")?;
    let numeric: Vec<_> = settings.responses.iter().chain(&settings.continuous).map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let length = numeric.iter().map(|column| column.len()).chain(groups.iter().map(|group| group.of.len())).max().unwrap_or(0);
    let used: Vec<usize> = (0..length)
        .filter(|&i| {
            numeric.iter().all(|column| column.get(i).and_then(finite).is_some())
                && groups.iter().all(|group| group.of.get(i).copied().flatten().is_some())
        })
        .collect();
    // The rows with something in one of the columns but not in all of them.
    let begun = (0..length)
        .filter(|&i| {
            numeric.iter().any(|column| column.get(i).and_then(finite).is_some())
                || groups.iter().any(|group| group.of.get(i).copied().flatten().is_some())
        })
        .count();
    let values: Vec<Vec<f64>> = numeric.iter().map(|column| used.iter().filter_map(|&i| finite(&column[i])).collect()).collect();
    let (responses, covariates) = values.split_at(settings.responses.len());
    let mut factors: Vec<(String, Vec<String>, Vec<usize>)> = Vec::new();
    for group in &groups {
        let mut present: Vec<usize> = used.iter().filter_map(|&i| group.of[i]).collect();
        present.sort_unstable();
        present.dedup();
        if present.len() > MOST_LEVELS {
            return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
        }
        let codes = used.iter().filter_map(|&i| group.of[i]).map(|g| present.iter().position(|&q| q == g).unwrap_or(0)).collect();
        factors.push((group.name.clone(), present.iter().map(|&g| group.labels[g].clone()).collect(), codes));
    }
    let names = |columns: &[usize]| -> Vec<String> { columns.iter().map(|&column| variable_name(worksheet, column)).collect() };
    let (response_names, covariate_names) = (names(&settings.responses), names(&settings.continuous));
    let columns_py = |names: &[String], values: &[Vec<f64>]| -> String {
        names
            .iter()
            .zip(values)
            .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},\n", json_text(name), py_list(values)))
            .collect()
    };
    let factors_py: String = factors
        .iter()
        .map(|(name, levels, codes)| {
            format!(
                "    {{\"name\": {}, \"levels\": {}, \"codes\": [{}]}},\n",
                json_text(name),
                json_texts(levels),
                codes.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")
            )
        })
        .collect();
    let mut code = format!(
        "# MANOVA of {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport decimal\nimport itertools\nimport math\nimport operator\nfrom decimal import Decimal\nfrom fractions import Fraction\n\nfrom scipy import stats\n\n# The responses, in the rows where every value is present.\nresponses = [\n{}]\n# The covariates.\ncontinuous = [\n{}]\n# The factors: their levels and each row's level.\ncategorical = [\n{}]\n# The terms: each a list of predictors, the covariates first (0, 1, ...), then the factors.\nterms = {}\n",
        response_names.join(", ").replace(['\n', '\r'], " "),
        columns_py(&response_names, responses),
        columns_py(&covariate_names, covariates),
        factors_py,
        serde_json::to_string(&terms).unwrap_or_default(),
    );
    code.push_str(DECIMAL_EIGEN);
    code.push_str(SCRIPT);
    let meta = json!({
        "responses": response_names,
        "continuous": covariate_names,
        "categorical": factors.iter().map(|(name, levels, _)| json!({ "name": name, "levels": levels })).collect::<Vec<_>>(),
        "terms": terms,
        "model": settings.model,
        "matrices": settings.matrices,
        "anovas": settings.anovas,
        "means": settings.means,
        "leftOut": begun - used.len(),
    });
    let input = json!({
        "responses": responses,
        "continuous": covariates,
        "categorical": factors.iter().map(|(_, levels, codes)| json!({ "levels": levels, "codes": codes })).collect::<Vec<_>>(),
        "terms": terms,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The most responses whose means are drawn.
const MOST_PLOTS: usize = 10;
/// The most of a term's roots whose coefficients are listed.
const MOST_ROOTS: usize = 5;

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

fn text(name: &Value) -> Value {
    m("testText", &[("text", name.clone())])
}

/// A square table over the responses.
fn matrix_table(caption: Value, names: &[Value], matrix: &Value, format: &'static str) -> Value {
    let mut heads = vec![(p("manResponse"), "text")];
    heads.extend(names.iter().map(|name| (text(name), format)));
    let rows = names
        .iter()
        .enumerate()
        .map(|(a, name)| std::iter::once(name.clone()).chain((0..names.len()).map(|b| matrix[a][b].clone())).collect())
        .collect();
    table(caption, &heads, rows)
}

/// MANOVA's result, from the engine's output and the builder's meta.
pub fn read_manova(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let term_results = value["terms"].as_array()?;
    let responses = value["responses"].as_array()?;
    let names: Vec<Value> = meta["responses"].as_array()?.clone();
    if names.len() != responses.len() || names.len() < 2 {
        return None;
    }
    let predictors = predictor_names(&meta);
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    let name_of =
        |entry: &Value| json!(terms.get(entry["term"].as_u64().unwrap_or(0) as usize).map_or(String::new(), |t| term_name(&predictors, t)));
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    let level_names = |entry: &Value, levels: &Value| -> String {
        let term = &terms[entry["term"].as_u64().unwrap_or(0) as usize];
        term.iter()
            .zip(indices(levels))
            .map(|(&f, level)| meta["categorical"][f - covariates]["levels"][level].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let shown = |key: &str| meta[key] != json!(false);
    let mut tables = Vec::new();

    // The factors.
    let factor_rows: Vec<Vec<Value>> = meta["categorical"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|factor| {
            let levels: Vec<String> =
                factor["levels"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect();
            vec![factor["name"].clone(), json!(levels.len()), json!(levels.join(", "))]
        })
        .collect();
    tables.push(table(p("manFactors"), &[(p("manFactor"), "text"), (p("manLevels"), "count"), (p("manValues"), "text")], factor_rows));

    // Each term's tests, then its roots.
    for entry in term_results.iter().filter(|entry| entry["df"].as_u64().unwrap_or(0) > 0) {
        let caption = m(
            "manTestsCaption",
            &[
                ("term", name_of(entry)),
                ("s", num("count", &entry["s"])),
                ("m", num("number", &entry["m"])),
                ("n", num("number", &entry["n"])),
            ],
        );
        let rows = [("manWilks", "wilks"), ("manHotelling", "hotelling"), ("manPillai", "pillai"), ("manRoy", "roy")]
            .into_iter()
            .map(|(label, key)| {
                let test = &entry[key];
                let note = if test["exact"] == json!(true) {
                    "manExact"
                } else if key == "roy" {
                    "manBound"
                } else {
                    "manApproximate"
                };
                vec![
                    p(label),
                    test["value"].clone(),
                    test["f"].clone(),
                    test["df1"].clone(),
                    test["df2"].clone(),
                    test["p"].clone(),
                    p(note),
                ]
            })
            .collect();
        tables.push(table(
            caption,
            &[
                (p("manCriterion"), "text"),
                (p("manStatistic"), "sig5"),
                (p("manF"), "fixed2"),
                (p("manDf1"), "df"),
                (p("manDf2"), "df"),
                (p("manP"), "p"),
                (p("manFNote"), "text"),
            ],
            rows,
        ));
        let eigenvalues = entry["eigenvalues"].as_array().cloned().unwrap_or_default();
        let mut running = 0.0;
        let root_rows = eigenvalues
            .iter()
            .enumerate()
            .map(|(k, root)| {
                let share = &entry["proportion"][k];
                running += share.as_f64().unwrap_or(f64::NAN);
                vec![json!(k + 1), root.clone(), share.clone(), if running.is_finite() { json!(running.min(1.0)) } else { Value::Null }]
            })
            .collect();
        tables.push(table(
            m("manRootsCaption", &[("term", name_of(entry))]),
            &[(p("manRoot"), "count"), (p("manEigenvalue"), "sig5"), (p("manProportion"), "fixed3"), (p("manCumulative"), "fixed3")],
            root_rows,
        ));
        let given: Vec<usize> = (0..eigenvalues.len()).filter(|&k| entry["vectors"][k].is_array()).take(MOST_ROOTS).collect();
        if !given.is_empty() {
            let mut heads = vec![(p("manResponse"), "text")];
            let root = |k: usize| [("k", num("count", &json!(k + 1)))];
            heads.extend(given.iter().map(|&k| (m("manCoefficient", &root(k)), "sig4")));
            heads.extend(given.iter().map(|&k| (m("manStandardized", &root(k)), "fixed3")));
            let rows = names
                .iter()
                .enumerate()
                .map(|(j, name)| {
                    let mut row = vec![name.clone()];
                    row.extend(given.iter().map(|&k| entry["vectors"][k][j].clone()));
                    row.extend(given.iter().map(|&k| entry["standardized"][k][j].clone()));
                    row
                })
                .collect();
            tables.push(table(m("manVectorsCaption", &[("term", name_of(entry))]), &heads, rows));
        }
    }

    // Each response's own analysis of variance.
    if shown("anovas") {
        for (name, response) in names.iter().zip(responses) {
            let mut rows: Vec<Vec<Value>> = term_results
                .iter()
                .zip(response["terms"].as_array().into_iter().flatten())
                .map(|(entry, line)| {
                    vec![name_of(entry), entry["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
                })
                .collect();
            rows.push(vec![
                p("manErrorRow"),
                value["dfError"].clone(),
                response["errorSs"].clone(),
                response["errorMs"].clone(),
                Value::Null,
                Value::Null,
            ]);
            let total_df = json!(value["n"].as_f64().unwrap_or(1.0) - 1.0);
            rows.push(vec![p("manTotalRow"), total_df, response["total"].clone(), Value::Null, Value::Null, Value::Null]);
            tables.push(table(
                m("manAnovaCaption", &[("response", name.clone())]),
                &[
                    (p("manSource"), "text"),
                    (p("manDf"), "count"),
                    (p("manSs"), "sig6"),
                    (p("manMs"), "sig6"),
                    (p("manF"), "fixed2"),
                    (p("manP"), "p"),
                ],
                rows,
            ));
        }
        let summary = names
            .iter()
            .zip(responses)
            .map(|(name, response)| {
                let percent = |key: &str| response[key].as_f64().map_or(Value::Null, |v| json!(100.0 * v));
                vec![name.clone(), response["s"].clone(), percent("rSquared"), percent("rSquaredAdj")]
            })
            .collect();
        tables.push(table(
            p("manSummaryCaption"),
            &[(p("manResponse"), "text"), (p("manS"), "sig6"), (p("manRsq"), "fixed2"), (p("manRsqAdj"), "fixed2")],
            summary,
        ));
    }

    // The fitted means, and the levels compared in pairs.
    let means = value["means"].as_array().cloned().unwrap_or_default();
    if shown("means") {
        for entry in &means {
            let mut heads = vec![(name_of(entry), "text"), (p("manRows"), "count")];
            heads.iter_mut().take(1).for_each(|head| head.0 = text(&head.0));
            heads.extend(names.iter().map(|name| (text(name), "sig6")));
            let rows = entry["means"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|at| {
                    let mut row = vec![json!(level_names(entry, &at["levels"])), at["n"].clone()];
                    row.extend(at["means"].as_array().cloned().unwrap_or_default());
                    row
                })
                .collect();
            tables.push(table(m("manMeansCaption", &[("term", name_of(entry))]), &heads, rows));
        }
        for entry in value["comparisons"].as_array().into_iter().flatten() {
            let rows = entry["pairs"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|pair| {
                    let level = |key: &str| level_names(entry, &json!([pair[key]]));
                    vec![
                        m("manPair", &[("a", json!(level("i"))), ("b", json!(level("j")))]),
                        pair["t2"].clone(),
                        pair["f"].clone(),
                        pair["p"].clone(),
                        pair["adjusted"].clone(),
                    ]
                })
                .collect();
            tables.push(table(
                m(
                    "manPairsCaption",
                    &[("factor", name_of(entry)), ("df1", num("count", &entry["df1"])), ("df2", num("count", &entry["df2"]))],
                ),
                &[(p("manLevelsPair"), "text"), (p("manT2"), "sig5"), (p("manF"), "fixed2"), (p("manP"), "p"), (p("manAdjusted"), "p")],
                rows,
            ));
        }
    }

    // The matrices.
    if shown("matrices") {
        tables.push(matrix_table(m("manErrorMatrix", &[("df", num("count", &value["dfError"]))]), &names, &value["error"], "sig6"));
        for entry in term_results.iter().filter(|entry| entry["h"].is_array()) {
            tables.push(matrix_table(
                m("manHypothesisMatrix", &[("term", name_of(entry)), ("df", num("count", &entry["df"]))]),
                &names,
                &entry["h"],
                "sig6",
            ));
        }
        tables.push(matrix_table(p("manPartial"), &names, &value["partial"], "fixed3"));
    }

    // Each response's fitted means at each factor's levels.
    let main: Vec<&Value> =
        means.iter().filter(|entry| terms.get(entry["term"].as_u64().unwrap_or(0) as usize).is_some_and(|t| t.len() == 1)).collect();
    let plots: Vec<Value> = if main.is_empty() || !shown("means") {
        Vec::new()
    } else {
        names
            .iter()
            .enumerate()
            .take(MOST_PLOTS)
            .map(|(j, name)| {
                let panels: Vec<Value> = main
                    .iter()
                    .map(|entry| {
                        let at = entry["means"].as_array().cloned().unwrap_or_default();
                        json!({
                            "title": text(&name_of(entry)),
                            "xTitle": p("manLevelAxis"),
                            "labels": at.iter().map(|at| level_names(entry, &at["levels"])).collect::<Vec<_>>(),
                            "series": [{ "name": null, "values": at.iter().map(|at| at["means"][j].clone()).collect::<Vec<_>>() }],
                        })
                    })
                    .collect();
                json!({
                    "title": m("manPlotTitle", &[("response", name.clone())]),
                    "yTitle": m("manPlotAxis", &[("response", name.clone())]),
                    "reference": null,
                    "panels": panels,
                })
            })
            .collect()
    };

    let readings = crate::views::plain::manova::manova_readings(&meta, &value);
    let (plain, details) = crate::views::plain::manova::manova_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.anova.manova",
        "plain": plain,
        "details": details,
        "decimals": 3,
        "tables": tables,
        "plots": plots,
        "readings": readings,
        "glossary": glossary(&[
            ("manWilks", "glossaryManWilks"),
            ("manHotelling", "glossaryManHotelling"),
            ("manPillai", "glossaryManPillai"),
            ("manRoy", "glossaryManRoy"),
            ("manEigenvalue", "glossaryManEigenvalue"),
            ("manStandardizedWord", "glossaryManStandardized"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
