//! Stat › Multivariate › Discriminant analysis (P11). The builder writes Show-code Python that works
//! the rule out as the Rust engine does (statlab-engine's `discriminant.rs`): the groups' means and
//! covariance matrices in exact fractions, then every distance on 50-digit decimals, leave-one-out
//! by the same updates; also the engine's input, and the reader that turns its output into a "test"
//! result with the rows on the discriminant axes.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::decimal_eigen::DECIMAL_EIGEN;
use super::descriptive::variable_name;
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, py_bool, values_of};
use crate::views::plain::discriminant::{discriminant_readings, discriminant_story};

/// The most groups taken.
pub const MOST_GROUPS: usize = 20;
/// The most groups whose every probability has a column of its own.
const MOST_WIDE: usize = 6;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscriminantSettings {
    pub groups: usize,
    pub predictors: Vec<usize>,
    /// "linear" or "quadratic".
    pub method: String,
    /// "equal", "proportional" or "given".
    pub prior: String,
    /// The given priors, in the groups' order.
    pub priors: Option<Vec<f64>>,
    pub cross: bool,
    /// Whether to list every row, not only the misclassified ones.
    pub every: bool,
    /// Whether to show the groups' means, standard deviations and covariance matrices.
    pub summary: bool,
}

const HEADER: &str = r#"# Discriminant analysis, as computed by StatLab (https://statlab.cc).
# Runs as is with Python 3 alone.
import decimal
import math
import operator
from decimal import Decimal
from fractions import Fraction

"#;

const CODE: &str = r#"
g, p, rows_given = len(levels), len(columns), len(codes)
quadratic = method == "quadratic"
if not 2 <= g <= 20:
    raise ValueError("Choose a group column with 2 to 20 groups.")
if not 1 <= p <= 50:
    raise ValueError("Choose 1 to 50 predictor columns.")
# The rows with a group and every predictor, and those with every predictor but no group.
whole = [i for i in range(rows_given) if all(c["values"][i] is not None for c in columns)]
used = [i for i in whole if codes[i] is not None]
open_rows = [i for i in whole if codes[i] is None]
left_out = sum(code is not None for code in codes) - len(used)
n, own = len(used), [codes[i] for i in used]
counts = [own.count(k) for k in range(g)]
for level, count in zip(levels, counts):
    if count < 2:
        raise ValueError(f"Each group needs at least two rows with every predictor: {level} has {count}.")
    if quadratic and count < p + 1:
        raise ValueError(f"The quadratic method needs at least {p + 1} rows in each group: {level} has {count}.")
    if quadratic and cross and count < p + 2:
        raise ValueError(f"The quadratic method needs at least {p + 2} rows in each group to leave one out: {level} has {count}.")
nu = n - g
if nu < p + cross:
    raise ValueError(f"There are too few rows for {p} predictors: {g + p + cross} or more are needed, and there are {n}.")
if prior == "equal":
    priors = [1 / g] * g
elif prior == "proportional":
    priors = [count / n for count in counts]
else:
    if len(given) != g or min(given) <= 0:
        raise ValueError("Give a prior probability above 0 for each group.")
    priors = [v / math.fsum(given) for v in given]

# Every value exactly as the double it is, less its predictor's first value.
origin = [Fraction(c["values"][used[0]]) for c in columns]
x = [[Fraction(c["values"][i]) - o for c, o in zip(columns, origin)] for i in used + open_rows]
for j in range(p):
    if all(row[j] == 0 for row in x[:n]):
        raise ValueError(f"Predictor {j + 1} adds nothing: it does not vary within the groups, or it follows exactly from the ones before it.")
means = [[sum(row[j] for row, k in zip(x, own) if k == at) / counts[at] for j in range(p)] for at in range(g)]
overall = [sum(row[j] for row in x[:n]) / n for j in range(p)]


def scatter(at):
    """The sums of squares and products of a group's departures from its means."""
    rows = [[v - mean for v, mean in zip(row, means[at])] for row, k in zip(x, own) if k == at]
    turned = list(zip(*rows))
    return [[sum(map(operator.mul, a, b)) for b in turned] for a in turned]


scatters = [scatter(at) for at in range(g)]
pooled = [[sum(s[i][j] for s in scatters) / nu for j in range(p)] for i in range(p)]
covariances = [[[v / (count - 1) for v in row] for row in s] for s, count in zip(scatters, counts)]


def factor(matrix, message):
    """L with matrix = L·L', on decimals."""
    a, lower = [[dec(v) for v in row] for row in matrix], []
    for i in range(p):
        row = []
        for j in range(i):
            row.append((a[i][j] - sum(row[k] * lower[j][k] for k in range(j))) / lower[j][j])
        pivot = a[i][i] - sum(v * v for v in row)
        if pivot <= Decimal("1e-12") * a[i][i]:
            raise ValueError(message(i + 1))
        lower.append(row + [pivot.sqrt()])
    return lower


def forward(lower, b):
    """L^-1 b."""
    out = []
    for i, row in enumerate(lower):
        out.append((b[i] - sum(map(operator.mul, row, out))) / row[i])
    return out


def backward(lower, b):
    """L'^-1 b."""
    out = [Decimal(0)] * p
    for i in reversed(range(p)):
        out[i] = (b[i] - sum(lower[k][i] * out[k] for k in range(i + 1, p))) / lower[i][i]
    return out


def decimals(row):
    return [dec(v) for v in row]


def gap(a, b):
    """The sum of squared differences."""
    return sum((u - v) ** 2 for u, v in zip(a, b))


root = factor(pooled, lambda j: f"Predictor {j} adds nothing: it does not vary within the groups, or it follows exactly from the ones before it.")
if quadratic:
    roots = [factor(c, lambda j, level=level: f"In group {level}, predictor {j} adds nothing: it does not vary there, or it follows exactly from "
                                              "the ones before it. The linear method does not need it to.")
             for c, level in zip(covariances, levels)]
    ln_det = [2 * sum(lower[i][i].ln() for i in range(p)) for lower in roots]
else:
    roots, ln_det = [root] * g, [Decimal(0)] * g
centres = [forward(lower, decimals(mean)) for lower, mean in zip(roots, means)]
ln_prior = [Decimal(v).ln() for v in priors]


def distances(row):
    """The row's squared distance from each group's mean, and the row as each group sees it."""
    seen = [forward(lower, row) for lower in roots] if quadratic else [forward(root, row)] * g
    return [gap(z, centre) for z, centre in zip(seen, centres)], seen


def choose(scores):
    """The group with the highest score (the first of those alike) and the posterior probabilities."""
    best = max(scores)
    placed = next(k for k, s in enumerate(scores) if best - s <= Decimal("1e-20") * max(1, abs(best)))
    weights = [math.exp(float(s - best)) for s in scores]
    return placed, [w / math.fsum(weights) for w in weights]


def scores_of(d):
    return [ln_prior[k] - ln_det[k] / 2 - d[k] / 2 for k in range(g)]


def leave_out(d, seen, k):
    """The distances and scores by the rule of every other row, by taking the row out of its group:
    its covariance matrix changes by a matrix of rank one."""
    size, df = counts[k], counts[k] - 1 if quadratic else nu
    c = Decimal(size) / ((size - 1) * df)
    q = d[k]
    left = 1 - c * q
    if left <= Decimal("1e-12"):
        return None  # the row alone made a predictor vary
    shrink = Decimal(df - 1) / df
    out = list(d)
    out[k] = (Decimal(size) / (size - 1)) ** 2 * shrink * q / left
    if quadratic:
        scores = scores_of(out)
        scores[k] -= (p * (Decimal(df) / (df - 1)).ln() + left.ln()) / 2
        return out, scores
    z = seen[0]
    for m in range(g):
        if m != k:
            both = sum((v - a) * (v - b) for v, a, b in zip(z, centres[m], centres[k]))
            out[m] = shrink * (d[m] + c * both * both / left)
    return out, scores_of(out)


# The discriminant axes: the combinations of the predictors that set the groups' means farthest
# apart against the spread within the groups (the eigenvectors of W^-1 B).
middle = forward(root, decimals(overall))
lines = [[(a - b) * Decimal(count).sqrt() for a, b in zip(forward(root, decimals(mean)), middle)] for mean, count in zip(means, counts)]
values, vectors = eigen([[sum(map(operator.mul, a, b)) for b in lines] for a in lines])
values = [v / nu for v in values[:min(p, g - 1)]]
values = [Decimal(0) if v < max(Decimal("1e-20"), Decimal("1e-24") * values[0]) else v for v in values]
sds = [dec(pooled[j][j]).sqrt() for j in range(p)]
directions, standardized = [], []
for at, value in enumerate(values):
    if value == 0 or any(i != at and abs(other - value) <= Decimal("1e-9") * values[0] for i, other in enumerate(values)):
        directions.append(None)  # no axis, or not one of its own
        standardized.append(None)
        continue
    unit = [sum(line[i] * w for line, w in zip(lines, vectors[at])) / (value * nu).sqrt() for i in range(p)]
    coefficients = [a * sd for a, sd in zip(backward(root, unit), sds)]
    big = max(abs(v) for v in coefficients)
    sign = -1 if next(v for v in coefficients if abs(v) >= big * (1 - Decimal("1e-9"))) < 0 else 1
    directions.append([sign * v for v in unit])
    standardized.append([to_float(sign * v) for v in coefficients])

placed, chances, odds, crossed, listed, listed_of = [], [], [], [], [], 0
table, cross_table = [[0] * g for _ in range(g)], [[0] * g for _ in range(g)]
axis_scores = [None if d is None else [] for d in directions[:2]]
for i, k in enumerate(own):
    row = decimals(x[i])
    d, seen = distances(row)
    scores = scores_of(d)
    into, posteriors = choose(scores)
    placed.append(into)
    chances.append(posteriors[into])
    table[k][into] += 1
    if g == 2:
        odds.append(to_float(scores[0] - scores[1]))
    z = forward(root, row) if quadratic else seen[0]
    for direction, line in zip(directions, axis_scores):
        if direction is not None:
            line.append(to_float(sum(a * (v - m) for a, v, m in zip(direction, z, middle))))
    without = None
    if cross:
        without = leave_out(d, seen, k)
        if without:
            without = without[0], *choose(without[1])
            cross_table[k][without[1]] += 1
        crossed.append(without[1] if without else None)
    if every or into != k or (cross and (without is None or without[1] != k)):
        listed_of += 1
        if len(listed) < 1000:
            listed.append({"at": i, "group": k, "distances": [to_float(v) for v in d], "posteriors": posteriors,
                           "crossDistances": [to_float(v) for v in without[0]] if without else None, "crossPosteriors": without[2] if without else None})
predicted = []
for i, row in zip(open_rows, x[n:]):
    d, _ = distances(decimals(row))
    into, posteriors = choose(scores_of(d))
    predicted.append({"row": i, "placed": into, "distances": [to_float(v) for v in d], "posteriors": posteriors})

functions = None
if not quadratic:
    # f(x) = x̄'S^-1 x - x̄'S^-1 x̄/2 + ln p, with the means in their own units.
    slopes, wholes = [], [decimals(m + o for m, o in zip(mean, origin)) for mean in means]
    for mean in wholes:
        slopes.append(backward(root, forward(root, mean)))
    functions = {"constants": [to_float(ln - sum(map(operator.mul, a, mean)) / 2) for ln, a, mean in zip(ln_prior, slopes, wholes)],
                 "coefficients": [[to_float(v) for v in a] for a in slopes]}


def shown(matrix):
    return [[to_float(v) for v in row] for row in matrix]


result = {
    "n": n, "leftOut": left_out, "rows": used, "groups": own, "counts": counts, "priors": priors,
    "means": [[to_float(m + o) for m, o in zip(mean, origin)] for mean in means],
    "overall": [to_float(m + o) for m, o in zip(overall, origin)],
    "sds": [[to_float(dec(c[j][j]).sqrt()) for j in range(p)] for c in covariances], "pooledSds": [to_float(v) for v in sds],
    "pooled": shown(pooled), "covariances": [shown(c) for c in covariances],
    "lnDeterminants": [to_float(v) for v in ln_det] if quadratic else None,
    "distances": [[to_float(d + ln_det[k]) for k, d in enumerate(distances(decimals(mean))[0])] for mean in means],
    "functions": functions, "placed": placed, "chances": chances, "odds": odds if g == 2 else None, "table": table,
    "cross": {"placed": crossed, "table": cross_table, "skipped": crossed.count(None)} if cross else None,
    "axes": {"eigenvalues": [to_float(v) for v in values], "shares": [to_float(v / sum(values)) if sum(values) else 0.0 for v in values],
             "standardized": standardized, "scores": axis_scores},
    "listed": listed, "listedOf": listed_of, "predicted": predicted,
}
print(f"{'In group':>16}  " + "  ".join(f"put in {level}" for level in levels))
for level, line in zip(levels, table):
    print(f"{level:>16}  " + "  ".join(f"{count:>{7 + len(name)}}" for name, count in zip(levels, line)))
print(f"{sum(table[k][k] for k in range(g))} of {n} rows in their own group")
if cross:
    print(f"{sum(cross_table[k][k] for k in range(g))} of {n} when each row is held out")
for row in predicted:
    print(f"Row {row['row'] + 1}: {levels[row['placed']]}, with probability {row['posteriors'][row['placed']]:.3f}")
"#;

/// The run of a discriminant analysis: its Python, its meta and the engine's input.
pub fn discriminant_script(
    worksheet: &Worksheet,
    settings: &DiscriminantSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let group = group_index(worksheet, Some(settings.groups), regional, natural).ok_or("The group column is not in the worksheet.")?;
    let numeric: Vec<_> = settings.predictors.iter().map(|&column| values_of(worksheet, column)).collect();
    let rows = numeric.iter().map(|column| column.len()).chain([group.of.len()]).max().unwrap_or(0);
    // The groups with a row at least, in their natural order.
    let of = |i: usize| group.of.get(i).copied().flatten();
    let mut present: Vec<usize> = (0..rows).filter_map(of).collect();
    present.sort_unstable();
    present.dedup();
    if !(2..=MOST_GROUPS).contains(&present.len()) {
        return Err(format!("Choose a group column with 2 to {MOST_GROUPS} groups."));
    }
    if settings.prior == "given" && settings.priors.as_ref().is_none_or(|priors| priors.len() != present.len()) {
        return Err(format!("Give one prior probability for each group: there are {} groups.", present.len()));
    }
    let levels: Vec<String> = present.iter().map(|&k| group.labels[k].clone()).collect();
    let codes: Vec<Option<usize>> = (0..rows).map(|i| of(i).and_then(|k| present.binary_search(&k).ok())).collect();
    let columns: Vec<Vec<Option<f64>>> = numeric.iter().map(|column| (0..rows).map(|i| column.get(i).and_then(finite)).collect()).collect();
    let names: Vec<String> = settings.predictors.iter().map(|&column| variable_name(worksheet, column)).collect();
    let list = |items: Vec<String>| items.chunks(16).map(|chunk| chunk.join(", ")).collect::<Vec<_>>().join(",\n        ");
    let mut code = HEADER.to_owned();
    code.push_str(&format!(
        "# The groups, and each row's by its place among them (None for a row to classify).\nlevels = {}\ncodes = [\n        {},\n]\n",
        json_texts(&levels),
        list(codes.iter().map(|code| code.map_or_else(|| "None".to_owned(), |k| k.to_string())).collect()),
    ));
    code.push_str("# The predictors (None marks a missing value).\ncolumns = [\n");
    for (name, values) in names.iter().zip(&columns) {
        let values = values.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect();
        code.push_str(&format!("    {{\"name\": {}, \"values\": [\n        {},\n    ]}},\n", json_text(name), list(values)));
    }
    code.push_str(&format!(
        "]\n# \"linear\" (one covariance matrix for every group) or \"quadratic\" (each its own); the prior\n\
         # probabilities (\"equal\", \"proportional\" to the groups' rows or \"given\"); whether to classify each\n\
         # row by the rule of all the others too, and whether to list every row.\n\
         method = {}\nprior = {}\ngiven = {}\ncross = {}\nevery = {}\n",
        json_text(&settings.method),
        json_text(&settings.prior),
        settings.priors.as_ref().filter(|_| settings.prior == "given").map_or_else(
            || "None".to_owned(),
            |priors| format!("[{}]", priors.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
        ),
        py_bool(settings.cross),
        py_bool(settings.every),
    ));
    code.push_str(DECIMAL_EIGEN);
    code.push_str(CODE);
    let input = json!({
        "levels": levels,
        "codes": codes,
        "columns": columns,
        "method": settings.method,
        "prior": settings.prior,
        "given": settings.priors.as_ref().filter(|_| settings.prior == "given"),
        "cross": settings.cross,
        "every": settings.every,
    });
    let meta = json!({
        "group": group.name,
        "levels": levels,
        "names": names,
        "method": settings.method,
        "prior": settings.prior,
        "cross": settings.cross,
        "every": settings.every,
        "summary": settings.summary,
    });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn text(name: &Value) -> Value {
    m("testText", &[("text", name.clone())])
}

/// Discriminant analysis's result, from the engine's output and the builder's meta.
pub fn read_discriminant(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let levels = meta["levels"].as_array()?.clone();
    let names = meta["names"].as_array()?.clone();
    let g = levels.len();
    let n = value["n"].as_u64()? as usize;
    if g < 2 || names.is_empty() || value["counts"].as_array()?.len() != g || value["placed"].as_array()?.len() != n {
        return None;
    }
    let quadratic = meta["method"] == json!("quadratic");
    let number = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let at = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let mut tables = Vec::new();

    // The groups.
    let mut heads = vec![(p("dscGroup"), "text"), (p("dscRows"), "count"), (p("dscPrior"), "fixed3")];
    if quadratic {
        heads.push((p("dscLnDeterminant"), "sig5"));
    }
    let rows = (0..g)
        .map(|k| {
            let mut row = vec![levels[k].clone(), value["counts"][k].clone(), value["priors"][k].clone()];
            if quadratic {
                row.push(value["lnDeterminants"][k].clone());
            }
            row
        })
        .collect();
    tables.push(table(p("dscGroups"), &heads, rows));

    // Where the rule puts the rows, and where it puts each when built without it.
    let placed_table = |caption: &str, counted: &Value| {
        let mut heads = vec![(p("dscTrue"), "text")];
        heads.extend(levels.iter().map(|level| (m("dscPutIn", &[("group", level.clone())]), "count")));
        heads.extend([(p("dscCorrect"), "count"), (p("dscPercent"), "fixed1")]);
        let mut sums = vec![0.0; g];
        let (mut right, mut all) = (0.0, 0.0);
        let mut rows: Vec<Vec<Value>> = (0..g)
            .map(|k| {
                let line: Vec<f64> = (0..g).map(|j| number(&counted[k][j])).collect();
                let of: f64 = line.iter().sum();
                for (sum, v) in sums.iter_mut().zip(&line) {
                    *sum += v;
                }
                right += line[k];
                all += of;
                let mut row = vec![levels[k].clone()];
                row.extend(line.iter().map(|v| json!(v)));
                row.extend([json!(line[k]), if of > 0.0 { json!(100.0 * line[k] / of) } else { Value::Null }]);
                row
            })
            .collect();
        let mut total = vec![p("dscTotal")];
        total.extend(sums.iter().map(|v| json!(v)));
        total.extend([json!(right), if all > 0.0 { json!(100.0 * right / all) } else { Value::Null }]);
        rows.push(total);
        table(p(caption), &heads, rows)
    };
    tables.push(placed_table("dscTable", &value["table"]));
    if value["cross"].is_object() {
        tables.push(placed_table("dscCrossTable", &value["cross"]["table"]));
    }

    // The linear functions.
    if value["functions"].is_object() {
        let mut heads = vec![(p("dscTerm"), "text")];
        heads.extend(levels.iter().map(|level| (text(level), "sig5")));
        let mut rows = vec![{
            let mut row = vec![p("dscConstant")];
            row.extend((0..g).map(|k| value["functions"]["constants"][k].clone()));
            row
        }];
        rows.extend(names.iter().enumerate().map(|(j, name)| {
            let mut row = vec![name.clone()];
            row.extend((0..g).map(|k| value["functions"]["coefficients"][k][j].clone()));
            row
        }));
        tables.push(table(p("dscFunctions"), &heads, rows));
    }

    // The squared distances between the groups.
    let mut heads = vec![(p(if quadratic { "dscFrom" } else { "dscGroup" }), "text")];
    heads.extend(levels.iter().map(|level| (text(level), "sig5")));
    let rows = (0..g)
        .map(|i| {
            let mut row = vec![levels[i].clone()];
            row.extend((0..g).map(|j| value["distances"][i][j].clone()));
            row
        })
        .collect();
    tables.push(table(p(if quadratic { "dscGeneralized" } else { "dscDistances" }), &heads, rows));

    // The rows with no group.
    let wide = g <= MOST_WIDE;
    let chance_heads = |heads: &mut Vec<(Value, &'static str)>| {
        if wide {
            heads.extend(levels.iter().map(|level| (m("dscChanceOf", &[("group", level.clone())]), "fixed3")));
        }
    };
    let predicted = value["predicted"].as_array().cloned().unwrap_or_default();
    if !predicted.is_empty() {
        let mut heads = vec![(p("dscRow"), "count"), (p("dscPut"), "text"), (p("dscChance"), "fixed3"), (p("dscDistance"), "sig5")];
        chance_heads(&mut heads);
        let rows = predicted
            .iter()
            .map(|row| {
                let k = at(&row["placed"]);
                let mut out = vec![
                    json!(number(&row["row"]) + 1.0),
                    levels.get(k).cloned().unwrap_or(json!("")),
                    row["posteriors"][k].clone(),
                    row["distances"][k].clone(),
                ];
                if wide {
                    out.extend((0..g).map(|j| row["posteriors"][j].clone()));
                }
                out
            })
            .collect();
        tables.push(table(p("dscPredicted"), &heads, rows));
    }

    // The rows put in another group, or every row.
    let listed = value["listed"].as_array().cloned().unwrap_or_default();
    let crossed = value["cross"].is_object();
    let code = |i: usize| -> Option<usize> { value["placed"][i].as_u64().map(|k| k as usize) };
    if !listed.is_empty() {
        let mut heads = vec![(p("dscRow"), "count"), (p("dscTrue"), "text"), (p("dscPut"), "text")];
        if crossed {
            heads.push((p("dscPutHeld"), "text"));
        }
        heads.push((p("dscOwnChance"), "fixed3"));
        if crossed {
            heads.push((p("dscOwnChanceHeld"), "fixed3"));
        }
        chance_heads(&mut heads);
        let rows = listed
            .iter()
            .map(|row| {
                let i = at(&row["at"]);
                let k = at(&row["group"]);
                let level = |k: Option<usize>| k.and_then(|k| levels.get(k)).cloned().unwrap_or(Value::Null);
                let mut out = vec![json!(number(&value["rows"][i]) + 1.0), level(Some(k)), level(code(i))];
                if crossed {
                    let held = value["cross"]["placed"][i].as_u64().map(|k| k as usize);
                    out.push(held.map_or_else(|| p("dscNotHeld"), |held| level(Some(held))));
                }
                out.push(row["posteriors"][k].clone());
                if crossed {
                    out.push(row["crossPosteriors"][k].clone());
                }
                if wide {
                    out.extend((0..g).map(|j| row["posteriors"][j].clone()));
                }
                out
            })
            .collect();
        let of = number(&value["listedOf"]);
        let caption = if meta["every"] == json!(true) { "dscEvery" } else { "dscMissed" };
        let caption = if of > listed.len() as f64 {
            m("dscFirst", &[("what", p(caption)), ("shown", num("count", &json!(listed.len()))), ("count", num("count", &json!(of)))])
        } else {
            p(caption)
        };
        tables.push(table(caption, &heads, rows));
    }

    // The discriminant axes.
    let axes = &value["axes"];
    let eigenvalues = axes["eigenvalues"].as_array()?.clone();
    let mut running = 0.0;
    let rows = eigenvalues
        .iter()
        .enumerate()
        .map(|(c, v)| {
            let share = 100.0 * number(&axes["shares"][c]);
            running += share;
            vec![json!(c + 1), v.clone(), json!(share), json!(running.min(100.0))]
        })
        .collect();
    tables.push(table(
        p("dscAxes"),
        &[(p("dscAxis"), "count"), (p("dscEigenvalue"), "sig5"), (p("dscAxisShare"), "fixed1"), (p("dscAxisCumulative"), "fixed1")],
        rows,
    ));
    let given: Vec<usize> = (0..eigenvalues.len()).filter(|&c| axes["standardized"][c].is_array()).take(5).collect();
    if !given.is_empty() {
        let mut heads = vec![(p("dscPredictor"), "text")];
        heads.extend(given.iter().map(|&c| (m("dscAxisName", &[("k", num("count", &json!(c + 1)))]), "fixed3")));
        let rows = names
            .iter()
            .enumerate()
            .map(|(j, name)| {
                let mut row = vec![name.clone()];
                row.extend(given.iter().map(|&c| axes["standardized"][c][j].clone()));
                row
            })
            .collect();
        tables.push(table(p("dscStandardized"), &heads, rows));
    }

    // The groups' means, standard deviations and covariance matrices.
    if meta["summary"] == json!(true) {
        for (caption, of_all, by_group) in [("dscMeans", "overall", "means"), ("dscSds", "pooledSds", "sds")] {
            let mut heads = vec![(p("dscPredictor"), "text"), (p(if by_group == "means" { "dscAll" } else { "dscPooled" }), "sig5")];
            heads.extend(levels.iter().map(|level| (text(level), "sig5")));
            let rows = names
                .iter()
                .enumerate()
                .map(|(j, name)| {
                    let mut row = vec![name.clone(), value[of_all][j].clone()];
                    row.extend((0..g).map(|k| value[by_group][k][j].clone()));
                    row
                })
                .collect();
            tables.push(table(p(caption), &heads, rows));
        }
        let mut matrix_table = |caption: Value, matrix: &Value| {
            let mut heads = vec![(p("dscPredictor"), "text")];
            heads.extend(names.iter().map(|name| (text(name), "sig5")));
            let rows = names
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let mut row = vec![name.clone()];
                    row.extend((0..names.len()).map(|j| matrix[i][j].clone()));
                    row
                })
                .collect();
            tables.push(table(caption, &heads, rows));
        };
        matrix_table(p("dscPooledMatrix"), &value["pooled"]);
        for (k, level) in levels.iter().enumerate() {
            matrix_table(m("dscGroupMatrix", &[("group", level.clone())]), &value["covariances"][k]);
        }
    }

    // The rows on the first two axes by group; with two groups, or one axis, against their row.
    let owners: Vec<usize> = value["groups"].as_array()?.iter().map(at).collect();
    let row_number = |i: usize| number(&value["rows"][i]) + 1.0;
    let sets = |point: &dyn Fn(usize) -> Option<[f64; 2]>| -> Option<Vec<Value>> {
        let mut out = Vec::new();
        for (k, level) in levels.iter().enumerate() {
            let mine: Vec<(usize, [f64; 2])> =
                (0..n).filter(|&i| owners.get(i) == Some(&k)).map(|i| point(i).map(|at| (i, at))).collect::<Option<_>>()?;
            out.push(json!({
                "name": level,
                "points": mine.iter().map(|(_, at)| at).collect::<Vec<_>>(),
                "rows": mine.iter().map(|(i, _)| row_number(*i)).collect::<Vec<_>>(),
            }));
        }
        Some(out)
    };
    let score = |c: usize, i: usize| axes["scores"][c][i].as_f64();
    let mut maps = Vec::new();
    if g == 2 {
        if let Some(sets) = sets(&|i| Some([row_number(i), value["odds"][i].as_f64()?])) {
            maps.push(json!({
                "title": p("dscOddsTitle"), "xTitle": p("dscRowAxis"), "yTitle": m("dscOddsAxis", &[("first", levels[0].clone()), ("second", levels[1].clone())]),
                "square": false, "sets": sets, "key": m("dscOddsKey", &[("first", levels[0].clone()), ("second", levels[1].clone())]),
            }));
        }
    } else if eigenvalues.len() == 1 {
        if let Some(sets) = sets(&|i| Some([row_number(i), score(0, i)?])) {
            maps.push(json!({
                "title": p("dscScoreTitle"), "xTitle": p("dscRowAxis"), "yTitle": m("dscAxisName", &[("k", num("count", &json!(1)))]),
                "square": false, "sets": sets, "key": p("dscScoreKey"),
            }));
        }
    } else if let Some(sets) = sets(&|i| Some([score(0, i)?, score(1, i)?])) {
        let axis = |c: usize| {
            m(
                "dscAxisWithShare",
                &[("k", num("count", &json!(c + 1))), ("share", num("fixed1", &json!(100.0 * number(&axes["shares"][c]))))],
            )
        };
        maps.push(json!({
            "title": p("dscScoreTitle"), "xTitle": axis(0), "yTitle": axis(1), "square": true, "sets": sets, "key": p("dscMapKey"),
        }));
    }

    let (plain, details) = discriminant_story(&meta, &value);
    let mut words = vec![("dscChanceWord", "glossaryDscChance"), ("dscDistanceWord", "glossaryDscDistance")];
    if crossed {
        words.push(("dscHeldWord", "glossaryDscHeld"));
    }
    words.push(("dscAxisWord", "glossaryDscAxis"));
    let result = json!({
        "kind": "test",
        "command": "stat.multivariate.discriminant",
        "plain": plain,
        "details": details,
        "decimals": 3,
        "tables": tables,
        "pointMaps": maps,
        "readings": discriminant_readings(&meta, &value),
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
