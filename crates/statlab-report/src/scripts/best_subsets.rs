//! Stat › Regression › Best subsets: the Show-code Python that fits every subset of the free
//! predictors exactly, in Python's fractions, ranks each size's subsets by their error as the engine
//! does (statlab-engine's `fit_regression.rs`, in double-double arithmetic), and rounds each kept
//! model's statistics once; the same data for the engine; and the reader that turns the engine's
//! output into a "test" result: the table of the best models of each size, with an X under each
//! predictor a model holds.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, json_text, values_of};

/// The settings of Best subsets as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct BestSubsetsSettings {
    pub response: usize,
    /// The predictors whose every subset is fitted.
    pub free: Vec<usize>,
    /// The predictors in every model.
    pub always: Vec<usize>,
    /// How many models of each size to keep.
    pub best: usize,
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = (8 * EPS) ** 2
ALIAS = Fraction(1, 10**18)  # (1e-9)^2: a column is aliased when what is left of it is this share of its spread
LEVERAGE_ONE = Fraction(1, 10**12)


def to_float(v):
    """A fraction rounded once to the nearest double, or None past the largest."""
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


def ln(v):
    """The natural logarithm of a positive fraction, of any size."""
    return math.log(v.numerator) - math.log(v.denominator)


a, k = len(always), len(free)
if k == 0:
    raise ValueError("Best subsets needs at least one free predictor.")
n = len(y)
columns = [[Fraction(v) for v in col["values"]] for col in always + free]


def centred(values):
    mean = sum(values) / n
    return [v - mean for v in values]


XC = [centred(col) for col in columns]
YC = centred([Fraction(v) for v in y])
G = [[sum(p * q for p, q in zip(u, v)) for v in XC] for u in XC]
C = [sum(p * q for p, q in zip(u, YC)) for u in XC]
SST = sum(v * v for v in YC)


def factor(model):
    """The columns kept (by their places), in order, by the LDL' factorization of their centred
    cross-products, leaving out a column when what is left of it after the ones kept before it is at
    most 1e-9 of its spread, or when the rows are used up; and the error sum of squares."""
    kept, lower, pivots, forward = [], [], [], []
    explained = Fraction(0)
    for j in model:
        if len(kept) + 1 >= n:
            continue
        u, row = [], []
        for m in range(len(kept)):
            v = G[j][kept[m]] - sum(u[q] * lower[m][q] for q in range(m))
            row.append(v / pivots[m])
            u.append(v)
        pivot = G[j][j] - sum(p * q for p, q in zip(u, row))
        if G[j][j] <= 0 or pivot <= ALIAS * G[j][j]:
            continue
        w = C[j] - sum(l * f for l, f in zip(row, forward))
        explained += w * w / pivot
        kept += [j]
        lower.append(row)
        pivots.append(pivot)
        forward.append(w)
    if not kept or n <= len(kept) + 1:
        return None
    return kept, max(SST - explained, Fraction(0))


def solve(A, b):
    """A·x = b by Gauss-Jordan elimination in exact fractions."""
    size = len(A)
    rows = [list(A[i]) + [b[i]] for i in range(size)]
    for col in range(size):
        pivot = next(r for r in range(col, size) if rows[r][col] != 0)
        rows[col], rows[pivot] = rows[pivot], rows[col]
        lead = rows[col][col]
        rows[col] = [v / lead for v in rows[col]]
        for r in range(size):
            if r != col and rows[r][col] != 0:
                f = rows[r][col]
                rows[r] = [v - f * w for v, w in zip(rows[r], rows[col])]
    return [row[size] for row in rows]


def statistics(kept, sse_raw, mse_full):
    """The statistics of the model of these columns and the constant."""
    p = len(kept) + 1
    sse = Fraction(0) if sse_raw <= ROUNDING * SST or SST == 0 else sse_raw
    mse = sse / (n - p)
    GK = [[G[i][j] for j in kept] for i in kept]
    b = solve(GK, [C[j] for j in kept])
    e = [YC[i] - sum(bj * XC[j][i] for bj, j in zip(b, kept)) for i in range(n)]
    # Each row's leverage: 1/n plus its centred row against the inverse of the cross-products.
    leverage = []
    for i in range(n):
        x = [XC[j][i] for j in kept]
        leverage.append(Fraction(1, n) + sum(xi * zi for xi, zi in zip(x, solve(GK, x))))
    fixed = any(1 - h <= LEVERAGE_ONE for h in leverage)
    press = None if fixed else Fraction(0) if sse == 0 else sum((ei / (1 - h)) ** 2 for ei, h in zip(e, leverage))
    if sse > 0:
        minus_two_ln_l = n * (ln(sse) - math.log(n)) + n + n * math.log(2 * math.pi)
        aicc = minus_two_ln_l + 2 * (p + 1) + 2 * (p + 1) * (p + 2) / (n - p - 2) if n - p - 2 > 0 else None
        bic = minus_two_ln_l + (p + 1) * math.log(n)
    else:
        aicc = bic = None
    return {
        "p": p,
        "rSquared": to_float(1 - sse / SST) if SST > 0 else None,
        "rSquaredAdj": to_float(1 - mse / (SST / (n - 1))) if SST > 0 else None,
        "rSquaredPred": to_float(1 - press / SST) if press is not None and SST > 0 else None,
        "cp": None if mse_full is None else to_float(sse / mse_full - n + 2 * p),
        "s": root(mse),
        "aicc": aicc,
        "bic": bic,
    }


# Mallows' Cp measures each model's error against the mean square error of the model of every predictor.
everything = factor(list(range(a + k)))
mse_full = None
if everything is not None:
    full_sse = Fraction(0) if everything[1] <= ROUNDING * SST or SST == 0 else everything[1]
    if full_sse > 0:
        mse_full = full_sse / (n - len(everything[0]) - 1)

models = []
for size in range(1, k + 1):
    # Every subset of this size, as combinations in order, ranked by its share of the spread left
    # unexplained to 12 digits, ties in the order taken.
    ranked = []
    for index, chosen in enumerate(itertools.combinations(range(k), size)):
        found = factor(list(range(a)) + [a + v for v in chosen])
        if found is not None:
            share = found[1] / SST if SST > 0 else Fraction(0)
            ranked.append((math.floor(share * 10**12 + Fraction(1, 2)), index, chosen, found))
    ranked.sort(key=lambda entry: entry[:2])
    for _, _, chosen, (kept, sse) in ranked[:best]:
        models.append({"size": size, "vars": list(chosen), **statistics(kept, sse, mse_full)})
if not models:
    raise ValueError("No subset of the predictors leaves enough rows to fit it.")
result = {"n": n, "fullP": 0 if everything is None else len(everything[0]) + 1, "models": models}

names = [col["name"] for col in free]
for model in models:
    shown = "beyond the doubles" if model["rSquared"] is None else f"R-sq = {100 * model['rSquared']:.2f}%"
    cp = "" if model["cp"] is None else f", Cp = {model['cp']:.2f}"
    print(f"{model['size']}: {', '.join(names[v] for v in model['vars'])}: {shown}{cp}")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of Best subsets: its Python, its meta and the engine's input.
pub fn best_subsets_script(worksheet: &Worksheet, settings: &BestSubsetsSettings) -> Result<Built, String> {
    if settings.free.is_empty() {
        return Err("Best subsets needs at least one free predictor.".to_owned());
    }
    let response = values_of(worksheet, settings.response);
    let free: Vec<_> = settings.free.iter().map(|&column| values_of(worksheet, column)).collect();
    let always: Vec<_> = settings.always.iter().map(|&column| values_of(worksheet, column)).collect();
    // The rows where the response and every predictor have a value.
    let used: Vec<usize> = (0..response.len())
        .filter(|&i| {
            response.get(i).and_then(finite).is_some() && free.iter().chain(&always).all(|column| column.get(i).and_then(finite).is_some())
        })
        .collect();
    let take =
        |column: &[Option<statlab_data::worksheet::Value>]| -> Vec<f64> { used.iter().filter_map(|&i| finite(&column[i])).collect() };
    let y = take(response);
    let x_free: Vec<Vec<f64>> = free.iter().map(|column| take(column)).collect();
    let x_always: Vec<Vec<f64>> = always.iter().map(|column| take(column)).collect();
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let response_name = variable_name(worksheet, settings.response);
    let free_names: Vec<String> = settings.free.iter().map(|&column| variable_name(worksheet, column)).collect();
    let always_names: Vec<String> = settings.always.iter().map(|&column| variable_name(worksheet, column)).collect();
    let py_columns = |names: &[String], values: &[Vec<f64>]| -> String {
        names
            .iter()
            .zip(values)
            .map(|(name, values)| format!("    {{\"name\": {}, \"values\": {}}},\n", json_text(name), py_list(values)))
            .collect()
    };
    let mut code = format!(
        "# Best subsets regression of {response_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3; every subset is fitted exactly, so 15 free predictors take minutes.\nimport itertools\nimport math\nfrom fractions import Fraction\n\n# The response ({response_name}) in the rows where every value is present.\ny = {}\n# The free predictors, whose every subset is fitted.\nfree = [\n{}]\n# The predictors in every model.\nalways = [\n{}]\n# How many models of each size to keep.\nbest = {}\nrows = [{}]  # each row's place in the worksheet\n",
        py_list(&y),
        py_columns(&free_names, &x_free),
        py_columns(&always_names, &x_always),
        settings.best,
        rows.iter().map(usize::to_string).collect::<Vec<_>>().join(", "),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "response": response_name,
        "free": free_names,
        "always": always_names,
        "best": settings.best,
        "decimals": data_decimals(response.iter()),
    });
    let input = json!({ "y": y, "free": x_free, "always": x_always, "best": settings.best, "rows": rows });
    Ok(Built { script: PythonScript { code, packages: Vec::new() }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect()
}

/// The free predictors' names, from the meta.
pub fn free_names(meta: &Value) -> Vec<String> {
    texts(&meta["free"])
}

/// The predictors in every model, from the meta.
pub fn always_names(meta: &Value) -> Vec<String> {
    texts(&meta["always"])
}

/// A model's free predictors, by their places.
pub fn vars_of(model: &Value) -> Vec<usize> {
    model["vars"].as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// Best subsets' result, from the engine's output and the builder's meta.
pub fn read_best_subsets(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::best_subsets as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let models = value["models"].as_array()?;
    let names = free_names(&meta);
    if models.is_empty() || models.iter().any(|model| vars_of(model).iter().any(|&v| v >= names.len())) {
        return None;
    }
    let pct = |model: &Value, key: &str| model[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    let mut columns = vec![
        (p("bsVars"), "count"),
        (p("regRsq"), "fixed2"),
        (p("regRsqAdj"), "fixed2"),
        (p("regRsqPred"), "fixed2"),
        (p("fitCp"), "fixed2"),
        (p("regS"), "sig6"),
        (p("fitAicc"), "fixed2"),
        (p("fitBic"), "fixed2"),
    ];
    columns.extend(names.iter().map(|name| (m("regName", &[("name", json!(name))]), "text")));
    let rows: Vec<Vec<Value>> = models
        .iter()
        .map(|model| {
            let vars = vars_of(model);
            let mut row = vec![
                model["size"].clone(),
                pct(model, "rSquared"),
                pct(model, "rSquaredAdj"),
                pct(model, "rSquaredPred"),
                model["cp"].clone(),
                model["s"].clone(),
                model["aicc"].clone(),
                model["bic"].clone(),
            ];
            row.extend((0..names.len()).map(|v| json!(if vars.contains(&v) { "X" } else { "" })));
            row
        })
        .collect();
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let tables = vec![table(m("bsCaption", &[("response", response)]), &columns, rows)];
    let readings = words::readings(&meta, &value);
    let (plain, details) = words::best_subsets_story(&meta, &value);
    finish(json!({
        "kind": "test",
        "command": "stat.regression.best-subsets",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[
            ("bsTerm", "glossaryBestSubsets"),
            ("regRsqTerm", "glossaryRegRsq"),
            ("regSTerm", "glossaryRegS"),
            ("fitCpTerm", "glossaryFitCp"),
        ]),
    }))
}

fn finish(result: Value) -> Option<statlab_data::json::Js> {
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
