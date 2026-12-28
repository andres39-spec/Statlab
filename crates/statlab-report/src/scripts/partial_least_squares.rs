//! Stat › Regression › Partial least squares (P11): the responses and predictors as the engine takes
//! them (statlab-engine's `partial_least_squares.rs`); the Show-code Python that works the same model
//! out in decimal at 50 digits, with SciPy's F and Student's t; and the reader that turns the
//! engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::fit_regression::{MOST_LEVELS, new_rows, new_rows_json, new_rows_py};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, values_of};
use crate::views::plain::partial_least_squares::{far_from_the_rest, pls_story};

/// The most responses.
pub const MOST_RESPONSES: usize = 10;
/// How rows are left out to choose the number of components.
pub const VALIDATIONS: [&str; 4] = ["one", "runs", "groups", "none"];
/// The components whose weights, loadings and scores the tables give.
const MOST_SHOWN: usize = 10;
/// The most terms the coefficients' bars name, and the loading plot draws as lines from 0.
const MOST_BARS: usize = 24;

/// The settings of a partial least squares regression as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct PlsSettings {
    pub responses: Vec<usize>,
    pub continuous: Vec<usize>,
    pub categorical: Vec<usize>,
    /// The most components to try, or how many to use when none are left out; `None` for 10.
    pub components: Option<usize>,
    /// One of `VALIDATIONS`: each row, runs of `size` rows, the groups of a column, or none.
    pub validation: String,
    pub size: usize,
    pub groups: Option<usize>,
    /// Predict the rows that have every predictor but no response.
    pub predict: bool,
    /// The confidence level, a fraction.
    pub level: f64,
    /// List each row's scores and fits.
    pub listed: bool,
    pub residuals: bool,
}

const SCRIPT: &str = r#"
getcontext().prec = 50
ZERO, ONE, NOTHING_SHARED = Decimal(0), Decimal(1), Decimal("1e-12")
number = np.frompyfunc(lambda v: Decimal(repr(v)), 1, 1)
r, n = len(y), len(y[0]) if y else 0
if not 1 <= r <= 10:
    raise ValueError("Choose from 1 to 10 responses.")
if n < 3:
    raise ValueError("Partial least squares needs at least 3 rows with a value in every column.")
for own in y + [c["values"] for c in continuous]:
    if max(map(abs, own)) > 1e150 or 0 < max(map(abs, own)) < 1e-150:
        raise ValueError("The values are too large or too small to fit components to: record them in other units.")

# The columns: each continuous predictor, and each categorical one's levels after the first.
terms = [(j, None) for j in range(len(continuous))]
columns = [c["values"] for c in continuous]
for j, own in enumerate(categorical):
    for level in range(1, len(own["levels"])):
        terms.append((len(continuous) + j, level))
        columns.append([int(code == level) for code in own["codes"]])
if any(len(set(own)) == 1 for own in y):
    raise ValueError("A response is the same in every row, so there is nothing to predict.")
used = [j for j, own in enumerate(columns) if len(set(own)) > 1]  # one value in every row tells nothing
if not used:
    raise ValueError("Every predictor is the same in every row, so none can tell the rows apart.")
p = len(used)
X, Y = number(np.array([columns[j] for j in used], object).T), number(np.array(y, object).T)
x_mean, y_mean = X.sum(axis=0) / n, Y.sum(axis=0) / n
U, V = X - x_mean, Y - y_mean  # each column's departures from its mean


def moments(xx, xy, yy, n):
    """The columns' standard deviations and the correlations behind their centred cross-products."""
    x_sd, y_sd = np.sqrt(np.diag(xx) / (n - 1)), np.sqrt(yy / (n - 1))
    by_x, by_y = (np.array([ONE / s if s else ZERO for s in sd], object) for sd in (x_sd, y_sd))
    return x_sd, y_sd, xx * by_x[:, None] * by_x / (n - 1), xy * by_x[:, None] * by_y / (n - 1)


def leading(m):
    """The first eigenvector of a symmetric matrix, by squaring it until only that one is left."""
    m = m / np.trace(m)
    for _ in range(200):
        squared = m @ m
        squared = squared / np.trace(squared)
        settled = abs(squared - m).max() < Decimal("1e-46")
        m = squared
        if settled:
            break
    v = m[:, np.argmax(np.diag(m))]
    v = v / (v @ v).sqrt()
    first = next(c for c in v if abs(c) >= max(abs(v)) * (1 - Decimal("1e-9")))
    return v if first > 0 else -v


def components(correlations, shared, most):
    """Up to `most` components, as NIPALS builds them, from the correlations (Dayal and MacGregor, 1997)."""
    found = []
    while len(found) < most:
        if not shared.any():
            break
        w = shared @ (leading(shared.T @ shared) if r > 1 else np.array([ONE], object))
        if (w @ w).sqrt() <= NOTHING_SHARED:
            break
        for before in found:  # orthogonal to the weights before it, to the last digit
            w = w - (w @ before["w"]) * before["w"]
        w = w / (w @ w).sqrt()
        a = w  # the weights as they apply to the predictors themselves
        for before in found:
            a = a - (w @ before["p"]) * before["a"]
        along = correlations @ a
        variance = a @ along
        own = {"w": w, "a": a, "p": along / variance, "q": a @ shared / variance, "variance": variance}
        shared = shared - variance * np.outer(own["p"], own["q"])
        found.append(own)
    return found


xx, xy, yy = U.T @ U, U.T @ V, (V * V).sum(axis=0)
x_sd, y_sd, correlations, shared = moments(xx, xy, yy, n)
most = min(10 if most is None else most, p, n - 2)
model = components(correlations, shared, most)
if not model:
    raise ValueError("No predictor moves with the responses in these rows, so there is no component to build.")
scores = [U @ (own["a"] / x_sd) for own in model]
fitted = np.cumsum([np.outer(t, own["q"] * y_sd) for t, own in zip(scores, model)], axis=0)


def settled(left):
    """The sums of squares left, 0 where only rounding is."""
    return np.array([ZERO if e <= (8 * Decimal(2) ** -52) ** 2 * s else e for e, s in zip(left, yy)], object)


errors = [settled(((V - fit) ** 2).sum(axis=0)) for fit in fitted]

# Cross-validation: each part's rows predicted by the components of the other rows alone.
validated = None
if parts is not None:
    validated = np.full((len(model), n, r), ZERO, object)
    for part in parts:
        rest = [i for i in range(n) if i not in set(part)]
        k = len(rest)
        if k < 2:
            raise ValueError("Cross-validation needs at least 2 rows outside each group.")
        x_out, y_out = U[part].sum(axis=0), V[part].sum(axis=0)
        # The rest's cross-products: the whole's less these rows' and their share of the mean.
        own_xx = xx - U[part].T @ U[part] - np.outer(x_out, x_out) / k
        own_xy = xy - U[part].T @ V[part] - np.outer(x_out, y_out) / k
        own_yy = yy - (V[part] ** 2).sum(axis=0) - y_out**2 / k
        for j in range(p):  # a column with one value in the rest takes no part
            if own_xx[j, j] <= Decimal("1e-10") * xx[j, j] and len(set(X[rest, j])) == 1:
                own_xx[j, :] = own_xx[:, j] = own_xy[j, :] = ZERO
        for j in range(r):
            if own_yy[j] <= Decimal("1e-10") * yy[j] and len(set(Y[rest, j])) == 1:
                own_yy[j], own_xy[:, j] = ZERO, ZERO
        own_x, own_y, own_correlations, own_shared = moments(own_xx, own_xy, own_yy, k)
        z = np.array([[(u + out / k) / s if s else ZERO for u, out, s in zip(U[i], x_out, own_x)] for i in part], object)
        fit = np.array([-y_out / k for _ in part], object)
        own = components(own_correlations, own_shared, len(model))
        for a in range(len(model)):
            if a < len(own):
                fit = fit + np.outer(z @ own[a]["a"], own[a]["q"] * own_y)
            validated[a, part] = fit

sizes, held = [], ZERO
for a, own in enumerate(model):
    held += own["variance"] * (own["p"] @ own["p"])
    press = None if validated is None else settled(((V - validated[a]) ** 2).sum(axis=0))
    sizes.append({
        "components": a + 1, "xVariance": held / p, "ssError": errors[a], "rSquared": [1 - e / s for e, s in zip(errors[a], yy)],
        "press": press, "rSquaredPred": None if press is None else 1 - press / yy,
        "average": None if press is None else 1 - (press / yy).sum() / r,
    })
# The number of components: the best predicted R², the fewest when equal.
m, close = len(model), None
if validated is not None:
    best = max(size["average"] for size in sizes)
    m = next(size["components"] for size in sizes if size["average"] >= best - NOTHING_SHARED)
    close = next(size["components"] for size in sizes if size["average"] >= best - Decimal("0.01"))
model, scores, df = model[:m], scores[:m], n - m - 1
W, A, P, Q = (np.array([own[key] for own in model], object).T for key in ("w", "a", "p", "q"))


def everywhere(own):
    """A value for every term, 0 for one with one value in every row."""
    out = [ZERO] * len(terms)
    for j, value in zip(used, own):
        out[j] = value
    return out


leverage = [ONE / n + sum(t[i] ** 2 / (own["variance"] * (n - 1)) for t, own in zip(scores, model)) for i in range(n)]
explained = [own["variance"] * (own["q"] @ own["q"]) for own in model]
importance = [(p * sum(e * own["w"][j] ** 2 for e, own in zip(explained, model)) / sum(explained)).sqrt() for j in range(p)]
responses, slopes, spread = [], [], []
for k in range(r):
    error, total = errors[m - 1][k], yy[k]
    s = (error / df).sqrt()
    standardized = A @ Q[k]
    raw = standardized * y_sd[k] / x_sd
    f = (total - error) / m / (error / df) if error else None
    residuals = [v - fit for v, fit in zip(V[:, k], fitted[m - 1][:, k])]
    residuals = np.array([e if error and abs(e) > Decimal("1e-20") * y_sd[k] else ZERO for e in residuals], object)
    slopes.append(raw)
    spread.append(s)
    responses.append({
        "mean": y_mean[k], "sd": y_sd[k], "constant": y_mean[k] - raw @ x_mean, "coefficients": everywhere(raw),
        "standardized": everywhere(standardized), "ssRegression": total - error, "ssError": error, "ssTotal": total,
        "dfError": df, "s": s, "f": f, "p": None if f is None else float(stats.f.sf(float(f), m, df)),
        "rSquared": sizes[m - 1]["rSquared"][k],
        "rSquaredPred": None if validated is None else sizes[m - 1]["rSquaredPred"][k],
        "predictionError": None if validated is None else (sizes[m - 1]["press"][k] / n).sqrt(),
        "fits": Y[:, k] - residuals, "residuals": residuals,
        "standardizedResiduals": [
            e / (s * (1 - h).sqrt()) if error and 1 - h > Decimal("1e-12") else None for e, h in zip(residuals, leverage)
        ],
        "validated": None if validated is None else y_mean[k] + validated[m - 1][:, k],
    })

# The two predictors' columns that move together the most.
together = {"first": used[0], "second": None, "correlation": ZERO}
for i in range(p):
    for j in range(i + 1, p):
        if terms[used[i]][0] != terms[used[j]][0] and abs(correlations[i, j]) > abs(together["correlation"]) + NOTHING_SHARED:
            together = {"first": used[i], "second": used[j], "correlation": correlations[i, j]}

# The responses at new settings.
predictions = []
if predict:
    t = Decimal(float(stats.t.ppf((1 + confidence) / 2, df)))
    for i, row in enumerate(predict["rows"]):
        own = [Decimal(repr(values[i])) for values in predict["continuous"]]
        for j, codes in enumerate(predict["categorical"]):
            own += [Decimal(int(codes[i] == level)) for level in range(1, len(categorical[j]["levels"]))]
        u = np.array([own[j] for j in used], object) - x_mean
        h = ONE / n + sum((u / x_sd @ c["a"]) ** 2 / (c["variance"] * (n - 1)) for c in model)
        out = []
        for k in range(r):
            fit, se, single = y_mean[k] + u @ slopes[k], spread[k] * h.sqrt(), spread[k] * (1 + h).sqrt()
            out.append({"fit": fit, "se": se, "lower": fit - t * se, "upper": fit + t * se,
                        "piLower": fit - t * single, "piUpper": fit + t * single})
        predictions.append({"row": row, "beyond": bool(h > max(leverage) * (1 + Decimal("1e-9"))), "responses": out})


def plain(value):
    """The result as Python's own numbers and lists."""
    if isinstance(value, dict):
        return {key: plain(own) for key, own in value.items()}
    if isinstance(value, (list, tuple, np.ndarray)):
        return [plain(own) for own in value]
    return value if value is None or isinstance(value, (bool, int, str)) else float(value)


result = plain({
    "n": n, "terms": [{"predictor": j, "level": level, "varies": place in used} for place, (j, level) in enumerate(terms)],
    "chosen": m, "close": close, "parts": None if parts is None else len(parts), "sizes": sizes, "responses": responses,
    "weights": [everywhere(own) for own in W.T], "loadings": [everywhere(own) for own in P.T], "scores": scores,
    "responseLoadings": [own["q"] for own in model], "importance": everywhere(importance), "leverage": leverage, "rows": rows,
    "together": together if together["correlation"] else None, "predictions": predictions,
})

for size in result["sizes"]:
    shown = "" if size["average"] is None else f"  R2(pred) {100 * size['average']:.2f}%"
    print(f"{size['components']} components: R2 {100 * sum(size['rSquared']) / r:.2f}%{shown}")
print(f"{m} components used")
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_whole(values: &[usize]) -> String {
    format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// The run of a partial least squares regression: its Python, its meta and the engine's input.
pub fn pls_script(worksheet: &Worksheet, settings: &PlsSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    if settings.responses.is_empty() || settings.responses.len() > MOST_RESPONSES {
        return Err(format!("Choose from 1 to {MOST_RESPONSES} responses."));
    }
    if settings.continuous.is_empty() && settings.categorical.is_empty() {
        return Err("Choose at least one predictor.".to_owned());
    }
    let mut used: Vec<usize> = settings.responses.iter().chain(&settings.continuous).chain(&settings.categorical).copied().collect();
    let chosen = used.len();
    used.sort_unstable();
    used.dedup();
    if used.len() < chosen {
        return Err("Choose each column once, as a response or as a predictor.".to_owned());
    }
    if !VALIDATIONS.contains(&settings.validation.as_str()) {
        return Err("Leave out one row at a time, runs of rows, the groups of a column, or none.".to_owned());
    }
    let held = match (settings.validation.as_str(), settings.groups) {
        ("groups", None) => return Err("Choose the column that says which rows are left out together.".to_owned()),
        ("groups", column) => group_index(worksheet, column, regional, natural),
        _ => None,
    };
    let responses: Vec<_> = settings.responses.iter().map(|&column| values_of(worksheet, column)).collect();
    let continuous: Vec<_> = settings.continuous.iter().map(|&column| values_of(worksheet, column)).collect();
    let groups: Vec<_> = settings
        .categorical
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A categorical predictor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let length = responses.iter().map(|column| column.len()).max().unwrap_or(0);
    let has =
        |columns: &[&[statlab_data::worksheet::CellValue]], i: usize| columns.iter().all(|column| column.get(i).and_then(finite).is_some());
    let rows: Vec<usize> = (0..length)
        .filter(|&i| {
            has(&responses, i)
                && has(&continuous, i)
                && groups.iter().chain(&held).all(|group| group.of.get(i).copied().flatten().is_some())
        })
        .collect();
    if rows.is_empty() {
        return Err("No row has a value in every column.".to_owned());
    }
    let numbers = |columns: &[&[statlab_data::worksheet::CellValue]]| -> Vec<Vec<f64>> {
        columns.iter().map(|column| rows.iter().filter_map(|&i| finite(&column[i])).collect()).collect()
    };
    let (y, x) = (numbers(&responses), numbers(&continuous));
    // A categorical column's levels in the rows used, in the column's order, and each row's.
    let coded = |group: &super::graphs::GroupIndex| -> (Vec<usize>, Vec<usize>) {
        let mut present: Vec<usize> = rows.iter().filter_map(|&i| group.of[i]).collect();
        present.sort_unstable();
        present.dedup();
        let codes = rows.iter().filter_map(|&i| group.of[i]).filter_map(|g| present.binary_search(&g).ok()).collect();
        (present, codes)
    };
    let factors: Vec<(Vec<usize>, Vec<usize>)> = groups.iter().map(coded).collect();
    if factors.iter().any(|(present, _)| present.len() > MOST_LEVELS) {
        return Err(format!("A categorical predictor may have at most {MOST_LEVELS} levels."));
    }
    let levels: Vec<Vec<String>> =
        groups.iter().zip(&factors).map(|(group, (present, _))| present.iter().map(|&g| group.labels[g].clone()).collect()).collect();
    let new = if settings.predict {
        let present: Vec<Vec<usize>> = factors.iter().map(|(present, _)| present.clone()).collect();
        let measured = |i: usize| responses.iter().any(|column| column.get(i).and_then(finite).is_some());
        Some(new_rows(measured, &continuous, &groups, &present, |_| true)?)
    } else {
        None
    };
    // How rows are left out: the engine's input, and the Python that lists each part's rows.
    let (validation, parts) = match settings.validation.as_str() {
        "one" => (json!({ "kind": "one" }), "# Each row is left out in turn.\nparts = [[i] for i in range(len(rows))]\n".to_owned()),
        "runs" => {
            let size = settings.size;
            if size < 1 || size > rows.len() / 2 {
                return Err("Leave out runs of at least 1 row and at most half of them.".to_owned());
            }
            (
                json!({ "kind": "runs", "size": size }),
                format!(
                    "# Runs of {size} rows are left out in turn.\nparts = [list(range(i, min(i + {size}, len(rows)))) for i in range(0, len(rows), {size})]\n"
                ),
            )
        }
        "groups" => {
            let (present, codes) = held.as_ref().map(coded).unwrap_or_default();
            if present.len() < 2 {
                return Err("The column that says which rows are left out together needs at least 2 groups.".to_owned());
            }
            (
                json!({ "kind": "groups", "codes": codes }),
                format!(
                    "# The rows of each group are left out in turn.\ngroup_of = {}\nparts = [[i for i, g in enumerate(group_of) if g == own] for own in sorted(set(group_of))]\n",
                    py_whole(&codes)
                ),
            )
        }
        _ => (json!({ "kind": "none" }), "# No row is left out: the number of components is the one given.\nparts = None\n".to_owned()),
    };
    let names = |columns: &[usize]| -> Vec<String> { columns.iter().map(|&column| variable_name(worksheet, column)).collect() };
    let (response_names, continuous_names) = (names(&settings.responses), names(&settings.continuous));
    let numbered: Vec<usize> = rows.iter().map(|i| i + 1).collect();
    let mut code = "# Partial least squares, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nfrom decimal import Decimal, getcontext\n\nimport numpy as np\nfrom scipy import stats\n\n".to_owned();
    code.push_str("# Each response's values, each continuous predictor's, each categorical predictor's levels with the\n# level of each row by its place among them (from 0), and the rows' numbers.\n");
    code.push_str(&format!(
        "y = [{}]\n",
        y.iter().zip(&response_names).map(|(own, name)| format!("\n    {},  # {name}", py_list(own))).collect::<String>() + "\n"
    ));
    code.push_str(&format!(
        "continuous = [{}\n]\n",
        x.iter()
            .zip(&continuous_names)
            .map(|(own, name)| format!("\n    {{\"name\": {}, \"values\": {}}},", json_text(name), py_list(own)))
            .collect::<String>()
    ));
    code.push_str(&format!(
        "categorical = [{}]\n",
        groups
            .iter()
            .zip(&levels)
            .zip(&factors)
            .map(|((group, levels), (_, codes))| format!(
                "\n    {{\"name\": {}, \"levels\": [{}], \"codes\": {}}},",
                json_text(&group.name),
                levels.iter().map(|level| json_text(level)).collect::<Vec<_>>().join(", "),
                py_whole(codes)
            ))
            .collect::<String>()
            + if groups.is_empty() { "" } else { "\n" }
    ));
    code.push_str(&format!("rows = {}\n\n", py_whole(&numbered)));
    code.push_str("# The most components (None for 10), and how rows are left out to choose their number.\n");
    code.push_str(&format!("most = {}\n{parts}", settings.components.map_or("None".to_owned(), |k| k.to_string())));
    code.push_str(&format!(
        "\n# The rows to predict and the intervals' confidence level.\npredict = {}\nconfidence = {}\n\n",
        new_rows_py(new.as_ref()),
        js::number_to_string(settings.level)
    ));
    code.push_str(SCRIPT);
    let (predict, shown) = new.map_or((Value::Null, Value::Null), |new| new_rows_json(&new, &levels));
    let cells = responses.iter().chain(&continuous).flat_map(|column| rows.iter().map(|&i| &column[i]));
    let meta = json!({
        "responses": response_names,
        "y": y,
        "continuous": continuous_names,
        "categorical": groups.iter().zip(&levels).map(|(group, levels)| json!({ "name": group.name, "levels": levels })).collect::<Vec<_>>(),
        "components": settings.components,
        "validation": settings.validation,
        "size": settings.size,
        "groups": held.map(|group| group.name),
        "level": settings.level,
        "listed": settings.listed,
        "residuals": settings.residuals,
        "predict": shown,
        "decimals": data_decimals(cells),
    });
    let input = json!({
        "y": y,
        "continuous": x,
        "categorical": levels.iter().zip(&factors).map(|(levels, (_, codes))| json!({ "levels": levels, "codes": codes })).collect::<Vec<_>>(),
        "rows": numbered,
        "components": settings.components,
        "validation": validation,
        "confidence": settings.level,
        "predict": predict,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// A term's name: its predictor's, with the level an indicator stands for.
pub fn term_name(meta: &Value, term: &Value) -> String {
    let predictor = term["predictor"].as_u64().unwrap_or(0) as usize;
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    if predictor < continuous {
        return meta["continuous"][predictor].as_str().unwrap_or_default().to_owned();
    }
    let own = &meta["categorical"][predictor - continuous];
    let level = own["levels"][term["level"].as_u64().unwrap_or(0) as usize].as_str().unwrap_or_default();
    format!("{} ({level})", own["name"].as_str().unwrap_or_default())
}

/// A partial least squares regression's result, from the engine's output and the builder's meta.
pub fn read_pls(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names = meta["responses"].as_array()?.clone();
    let terms: Vec<Value> = value["terms"].as_array()?.iter().map(|term| json!(term_name(&meta, term))).collect();
    let varies: Vec<bool> = value["terms"].as_array()?.iter().map(|term| term["varies"].as_bool() == Some(true)).collect();
    let responses = value["responses"].as_array()?;
    let sizes = value["sizes"].as_array()?;
    let chosen = value["chosen"].as_u64()? as usize;
    if responses.len() != names.len() || sizes.len() < chosen || chosen == 0 {
        return None;
    }
    let one = names.len() == 1;
    // A row's measured response, as the worksheet has it.
    let measured = |k: usize, i: usize| meta["y"][k][i].clone();
    let validated = !value["parts"].is_null();
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let percent = num("number", &json!(js::number(&js::to_precision(100.0 * level, 12))));
    let share = |own: &Value| own.as_f64().map_or(Value::Null, |v| json!(100.0 * v));
    let mean = |own: &Value| -> Value {
        let own: Option<Vec<f64>> = own.as_array().map(|own| own.iter().filter_map(Value::as_f64).collect());
        own.filter(|own| own.len() == names.len()).map_or(Value::Null, |own| json!(100.0 * own.iter().sum::<f64>() / own.len() as f64))
    };
    // What a table or plot of one response is called.
    let of = |caption: Value, name: &Value| if one { caption } else { m("plsOf", &[("caption", caption), ("response", name.clone())]) };
    let shown = chosen.min(MOST_SHOWN);
    let component = |a: usize| m("plsComponent", &[("k", num("count", &json!(a + 1)))]);
    let mut tables = Vec::new();

    // How many components.
    let mut heads = vec![(p("plsComponents"), "count"), (p("plsXVariance"), "fixed2")];
    if one {
        heads.extend([(p("plsSse"), "sig6"), (p("regRsq"), "fixed2")]);
        if validated {
            heads.extend([(p("regPress"), "sig6"), (p("regRsqPred"), "fixed2")]);
        }
    } else {
        heads.push((p("plsRsqMean"), "fixed2"));
        if validated {
            heads.push((p("plsRsqPredMean"), "fixed2"));
        }
        for name in &names {
            heads.push((m("plsRsqOf", &[("response", name.clone())]), "fixed2"));
            if validated {
                heads.push((m("plsRsqPredOf", &[("response", name.clone())]), "fixed2"));
            }
        }
    }
    heads.push((p("regNote"), "text"));
    tables.push(table(
        p("plsSizesCaption"),
        &heads,
        sizes
            .iter()
            .enumerate()
            .map(|(a, size)| {
                let mut row = vec![json!(a + 1), share(&size["xVariance"])];
                if one {
                    row.extend([size["ssError"][0].clone(), share(&size["rSquared"][0])]);
                    if validated {
                        row.extend([size["press"][0].clone(), share(&size["rSquaredPred"][0])]);
                    }
                } else {
                    row.push(mean(&size["rSquared"]));
                    if validated {
                        row.push(share(&size["average"]));
                    }
                    for k in 0..names.len() {
                        row.push(share(&size["rSquared"][k]));
                        if validated {
                            row.push(share(&size["rSquaredPred"][k]));
                        }
                    }
                }
                row.push(p(if a + 1 == chosen { "plsUsed" } else { "regEmpty" }));
                row
            })
            .collect(),
    ));

    // How closely the model gives each response.
    let mut heads = vec![(p("plsResponse"), "text"), (p("regS"), "sig6"), (p("regRsq"), "fixed2")];
    if validated {
        heads.extend([(p("regRsqPred"), "fixed2"), (p("plsMiss"), "sig6")]);
    }
    heads.push((p("plsSd"), "sig6"));
    tables.push(table(
        m("plsSummaryCaption", &[("m", num("count", &json!(chosen)))]),
        &heads,
        names
            .iter()
            .zip(responses)
            .map(|(name, own)| {
                let mut row = vec![name.clone(), own["s"].clone(), share(&own["rSquared"])];
                if validated {
                    row.extend([share(&own["rSquaredPred"]), own["predictionError"].clone()]);
                }
                row.push(own["sd"].clone());
                row
            })
            .collect(),
    ));

    let n = value["n"].as_u64()? as usize;
    for (name, own) in names.iter().zip(responses) {
        let ms = |ss: &Value, df: &Value| ss.as_f64().zip(df.as_f64()).map_or(Value::Null, |(ss, df)| json!(ss / df));
        let df = json!(chosen);
        tables.push(table(
            of(p("regAnovaCaption"), name),
            &[
                (p("regSource"), "text"),
                (p("regDf"), "count"),
                (p("regSs"), "sig6"),
                (p("regMs"), "sig6"),
                (p("regF"), "fixed2"),
                (p("regP"), "p"),
            ],
            vec![
                vec![
                    p("regRegression"),
                    df.clone(),
                    own["ssRegression"].clone(),
                    ms(&own["ssRegression"], &df),
                    own["f"].clone(),
                    own["p"].clone(),
                ],
                vec![
                    p("regError"),
                    own["dfError"].clone(),
                    own["ssError"].clone(),
                    ms(&own["ssError"], &own["dfError"]),
                    Value::Null,
                    Value::Null,
                ],
                vec![p("regTotal"), json!(n - 1), own["ssTotal"].clone(), Value::Null, Value::Null, Value::Null],
            ],
        ));
    }

    // The coefficients, with each term's importance.
    let given = |j: usize, own: &Value| if varies[j] { own.clone() } else { Value::Null };
    for (name, own) in names.iter().zip(responses) {
        let mut rows = vec![vec![p("regConstant"), own["constant"].clone(), Value::Null, Value::Null]];
        for (j, term) in terms.iter().enumerate() {
            rows.push(vec![
                term.clone(),
                given(j, &own["coefficients"][j]),
                given(j, &own["standardized"][j]),
                given(j, &value["importance"][j]),
            ]);
        }
        tables.push(table(
            of(p("regCoefCaption"), name),
            &[(p("regTerm"), "text"), (p("regCoef"), "sig6"), (p("plsStandardized"), "fixed4"), (p("plsVip"), "fixed3")],
            rows,
        ));
    }

    // The weights and loadings, component by component.
    let by_component = |key: &str, responses_too: bool| -> Vec<Vec<Value>> {
        let mut rows: Vec<Vec<Value>> = terms
            .iter()
            .enumerate()
            .map(|(j, term)| [term.clone()].into_iter().chain((0..shown).map(|a| given(j, &value[key][a][j]))).collect())
            .collect();
        if responses_too {
            for (k, name) in names.iter().enumerate() {
                let label = m("plsResponseRow", &[("response", name.clone())]);
                rows.push([label].into_iter().chain((0..shown).map(|a| value["responseLoadings"][a][k].clone())).collect());
            }
        }
        rows
    };
    let heads: Vec<(Value, &str)> = [(p("regTerm"), "text")].into_iter().chain((0..shown).map(|a| (component(a), "fixed4"))).collect();
    tables.push(table(p("plsWeightsCaption"), &heads, by_component("weights", false)));
    tables.push(table(p("plsLoadingsCaption"), &heads, by_component("loadings", true)));

    // Each row's scores and fits, when asked for.
    let rows = value["rows"].as_array()?;
    if meta["listed"].as_bool() == Some(true) {
        let heads: Vec<(Value, &str)> =
            [(p("regObs"), "count"), (p("plsLeverage"), "fixed4")].into_iter().chain((0..shown).map(|a| (component(a), "sig6"))).collect();
        tables.push(table(
            p("plsScoresCaption"),
            &heads,
            (0..n)
                .map(|i| {
                    [rows[i].clone(), value["leverage"][i].clone()]
                        .into_iter()
                        .chain((0..shown).map(|a| value["scores"][a][i].clone()))
                        .collect()
                })
                .collect(),
        ));
        for (k, (name, own)) in names.iter().zip(responses).enumerate() {
            let mut heads = vec![
                (p("regObs"), "count"),
                (m("regName", &[("name", name.clone())]), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
            ];
            if validated {
                heads.push((p("plsLeftOutFit"), "sig6"));
            }
            tables.push(table(
                of(p("plsFitsCaption"), name),
                &heads,
                (0..n)
                    .map(|i| {
                        let mut row = vec![
                            rows[i].clone(),
                            measured(k, i),
                            own["fits"][i].clone(),
                            own["residuals"][i].clone(),
                            own["standardizedResiduals"][i].clone(),
                        ];
                        if validated {
                            row.push(own["validated"][i].clone());
                        }
                        row
                    })
                    .collect(),
            ));
        }
    }

    // The rows far from the rest: from a fit, or in the components' scores.
    let far = far_from_the_rest(&value);
    if !far.is_empty() {
        let mut heads = vec![(p("regObs"), "count")];
        if !one {
            heads.push((p("plsResponse"), "text"));
        }
        heads.extend([
            (p("plsMeasured"), "sig6"),
            (p("regFit"), "sig6"),
            (p("regResid"), "sig4"),
            (p("regStdResid"), "fixed2"),
            (p("plsLeverage"), "fixed4"),
            (p("regNote"), "text"),
        ]);
        tables.push(table(
            p("regUnusualCaption"),
            &heads,
            far.iter()
                .map(|&(i, k, large, apart)| {
                    let own = &responses[k];
                    let mut row = vec![rows[i].clone()];
                    if !one {
                        row.push(names[k].clone());
                    }
                    row.extend([
                        measured(k, i),
                        own["fits"][i].clone(),
                        own["residuals"][i].clone(),
                        own["standardizedResiduals"][i].clone(),
                        value["leverage"][i].clone(),
                        p(match (large, apart) {
                            (true, true) => "regNoteBoth",
                            (true, false) => "regNoteR",
                            _ => "regNoteX",
                        }),
                    ]);
                    row
                })
                .collect(),
        ));
    }

    // The predictions.
    let predictions = value["predictions"].as_array().cloned().unwrap_or_default();
    if !predictions.is_empty() {
        for (k, name) in names.iter().enumerate() {
            tables.push(table(
                of(m("regPredictCaption", &[("percent", percent.clone())]), name),
                &[
                    (p("regObs"), "count"),
                    (p("regFit"), "sig6"),
                    (p("regSeFit"), "sig4"),
                    (p("regCiLower"), "sig6"),
                    (p("regCiUpper"), "sig6"),
                    (p("regPiLower"), "sig6"),
                    (p("regPiUpper"), "sig6"),
                    (p("regNote"), "text"),
                ],
                predictions
                    .iter()
                    .map(|at| {
                        let own = &at["responses"][k];
                        [at["row"].clone()]
                            .into_iter()
                            .chain(["fit", "se", "lower", "upper", "piLower", "piUpper"].map(|key| own[key].clone()))
                            .chain([p(if at["beyond"].as_bool() == Some(true) { "regBeyond" } else { "regEmpty" })])
                            .collect()
                    })
                    .collect(),
            ));
        }
    }

    // The readings.
    let count = |k: usize| num("count", &json!(k));
    let mut readings = vec![if validated {
        m(
            if one { "plsReadChosen" } else { "plsReadChosenMean" },
            &[("m", count(chosen)), ("tried", count(sizes.len())), ("pred", num("fixed2", &share(&sizes[chosen - 1]["average"])))],
        )
    } else {
        m("plsReadGiven", &[("m", count(chosen))])
    }];
    if let Some(close) = value["close"].as_u64().filter(|&close| (close as usize) < chosen) {
        let pred = share(&sizes[close as usize - 1]["average"]);
        readings.push(m("plsReadClose", &[("m", count(close as usize)), ("pred", num("fixed2", &pred))]));
    }
    for (name, own) in names.iter().zip(responses) {
        let mut parts = vec![("response", name.clone()), ("rsq", num("fixed2", &share(&own["rSquared"])))];
        if own["f"].is_null() {
            readings.push(m("plsReadExact", &[("response", name.clone())]));
            continue;
        }
        if validated {
            parts.push(("pred", num("fixed2", &share(&own["rSquaredPred"]))));
        }
        let key = match own["rSquaredPred"].as_f64() {
            None => "plsReadFit",
            Some(pred) if pred <= 0.0 => "plsReadNoUse",
            Some(_) => "plsReadPredicts",
        };
        readings.push(m(key, &parts));
    }
    let important: Vec<Value> =
        ranked(&value["importance"], &varies).into_iter().filter(|(_, v)| *v > 1.0).take(8).map(|(j, _)| terms[j].clone()).collect();
    if !important.is_empty() && terms.len() > 1 {
        readings.push(m("plsReadImportant", &[("terms", crate::views::plain::list(important))]));
    }
    let left: Vec<Value> = terms.iter().zip(&varies).filter(|(_, varies)| !**varies).map(|(name, _)| name.clone()).take(8).collect();
    if !left.is_empty() {
        readings.push(m("plsReadLeftOut", &[("terms", crate::views::plain::list(left))]));
    }
    if !far.is_empty() {
        let mut rows: Vec<usize> = far.iter().map(|own| own.0).collect();
        rows.dedup();
        readings.push(m("regUnusualReading", &[("count", count(rows.len()))]));
    }

    let mut curves = Vec::new();
    // R² and predicted R² against the number of components.
    if sizes.len() > 1 {
        let xs: Vec<usize> = (1..=sizes.len()).collect();
        let fitted: Vec<Value> = sizes.iter().map(|size| mean(&size["rSquared"])).collect();
        let predicted: Vec<Value> = sizes.iter().map(|size| share(&size["average"])).collect();
        // Far below 0 the predicted R² would leave the rest of the plot flat.
        let kept: Vec<Value> =
            predicted.iter().map(|v| if v.as_f64().is_some_and(|v| v >= -100.0) { v.clone() } else { Value::Null }).collect();
        let mut series = vec![json!({ "name": p("plsRsqSeries"), "xs": xs, "ys": fitted })];
        if validated {
            series.push(json!({ "name": p("plsRsqPredSeries"), "xs": xs, "ys": kept, "color": 1 }));
        }
        let at = if validated { &kept } else { &fitted };
        curves.push(json!({
            "title": p("plsSelectionTitle"),
            "xTitle": p("plsComponents"),
            "yTitle": p(if one { "plsPercent" } else { "plsPercentMean" }),
            "series": series,
            "marks": if at[chosen - 1].is_null() { json!([]) } else { json!([[chosen, at[chosen - 1]]]) },
            "fitY": true,
            "key": p(if validated { "plsSelectionKey" } else { "plsSelectionGivenKey" }),
        }));
    }
    // What was measured against the prediction made without the row, or the fit.
    for (k, (name, own)) in names.iter().zip(responses).enumerate() {
        let along: Vec<Value> = (0..n).map(|i| measured(k, i)).collect();
        let ends = along.iter().filter_map(Value::as_f64).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], v| [a.min(v), b.max(v)]);
        let key = if validated { "validated" } else { "fits" };
        let marks: Vec<Value> = along.iter().enumerate().map(|(i, v)| json!([v, own[key][i]])).collect();
        curves.push(json!({
            "title": of(p(if validated { "plsPredictedTitle" } else { "plsFittedTitle" }), name),
            "xTitle": p("plsMeasured"),
            "yTitle": p(if validated { "plsLeftOutFit" } else { "regFit" }),
            "series": [{ "name": p("plsEqual"), "xs": ends, "ys": ends, "dashed": true, "color": 1 }],
            "marks": marks,
            "fitY": true,
            "key": p(if validated { "plsPredictedKey" } else { "plsFittedKey" }),
        }));
    }
    // The standardized coefficients: bars, or a line along many terms.
    let standardized = |own: &Value| -> Vec<Value> { (0..terms.len()).map(|j| given(j, &own["standardized"][j])).collect() };
    let mut bars = Vec::new();
    if terms.len() <= MOST_BARS {
        let categories: Vec<Value> = terms.iter().map(|term| m("regName", &[("name", term.clone())])).collect();
        let series: Vec<Value> = names
            .iter()
            .zip(responses)
            .map(|(name, own)| json!({ "name": m("regName", &[("name", name.clone())]), "values": standardized(own) }))
            .collect();
        bars.push(json!({ "title": p("plsCoefTitle"), "yTitle": p("plsStandardized"), "categories": categories, "series": series }));
    } else {
        let xs: Vec<usize> = (1..=terms.len()).collect();
        let series: Vec<Value> = names
            .iter()
            .zip(responses)
            .enumerate()
            .map(|(k, (name, own))| json!({ "name": name, "xs": xs, "ys": standardized(own), "color": k }))
            .collect();
        curves.push(json!({
            "title": p("plsCoefTitle"),
            "xTitle": p("plsTermNumber"),
            "yTitle": p("plsStandardized"),
            "series": series,
            "marks": [],
            "fitY": true,
            "reference": 0,
            "key": p("plsCoefKey"),
        }));
    }
    // The first two components' scores and loadings.
    if chosen >= 2 {
        let scores = &value["scores"];
        curves.push(json!({
            "title": p("plsScoreTitle"),
            "xTitle": component(0),
            "yTitle": component(1),
            "series": [],
            "marks": (0..n).map(|i| json!([scores[0][i], scores[1][i]])).collect::<Vec<_>>(),
            "fitY": true,
            "reference": 0,
            "key": p("plsScoreKey"),
        }));
        let loadings = &value["loadings"];
        let drawn: Vec<usize> = (0..terms.len()).filter(|&j| varies[j]).collect();
        let lines: Vec<Value> = drawn
            .iter()
            .filter(|_| terms.len() <= MOST_BARS)
            .map(|&j| json!({ "name": terms[j], "xs": [0, loadings[0][j]], "ys": [0, loadings[1][j]] }))
            .collect();
        curves.push(json!({
            "title": p("plsLoadingTitle"),
            "xTitle": component(0),
            "yTitle": component(1),
            "series": lines,
            "marks": drawn.iter().map(|&j| json!([loadings[0][j], loadings[1][j]])).collect::<Vec<_>>(),
            "fitY": true,
            "reference": 0,
            "key": p("plsLoadingKey"),
        }));
    }
    let mut histograms = Vec::new();
    if meta["residuals"].as_bool() != Some(false) {
        for (name, own) in names.iter().zip(responses).filter(|(_, own)| !own["f"].is_null()) {
            let (more, drawn) = super::regression::residual_plots(own);
            let titled = |mut plot: Value| {
                plot["title"] = of(plot["title"].take(), name);
                plot
            };
            curves.extend(more.into_iter().map(titled));
            histograms.extend(drawn.into_iter().map(titled));
        }
    }
    let (plain, details) = pls_story(&meta, &value);
    let mut words = vec![("plsComponentTerm", "glossaryPlsComponent")];
    if validated {
        words.push(("plsRsqPredTerm", "glossaryPlsRsqPred"));
    }
    words.extend([
        ("plsStandardizedTerm", "glossaryPlsStandardized"),
        ("plsVipTerm", "glossaryPlsVip"),
        ("plsLeverageTerm", "glossaryPlsLeverage"),
    ]);
    let result = statlab_data::json::from_serde(&json!({
        "kind": "test",
        "command": "stat.regression.pls",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "bars": bars,
        "curves": curves,
        "histograms": histograms,
        "readings": readings,
        "glossary": glossary(&words),
    }));
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The terms that vary with their importances, the largest first (ties in their order).
fn ranked(importance: &Value, varies: &[bool]) -> Vec<(usize, f64)> {
    let mut all: Vec<(usize, f64)> = importance
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(j, _)| varies[*j])
        .filter_map(|(j, v)| Some((j, v.as_f64()?)))
        .collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    all
}
