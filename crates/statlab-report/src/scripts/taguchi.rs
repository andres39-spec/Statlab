//! Stat › DOE › Taguchi design › Analyze Taguchi design: the Show-code Python that works out each
//! run's signal-to-noise ratio, mean and standard deviation in Python's fractions, the response
//! tables as the engine takes them from those doubles, and the linear models of the ratios and the
//! means exactly in fractions (statlab-engine's `taguchi.rs` fits them in double-double); the same
//! data for the engine; and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_texts, values_of};

/// The most response columns, factors and levels a factor may have, as the engine's.
pub const MOST_RESPONSES: usize = 50;
pub const MOST_FACTORS: usize = 50;
pub const MOST_LEVELS: usize = 50;

/// The goals a signal-to-noise ratio scores, by their keys in settings and recipes.
pub const SIGNALS: [&str; 4] = ["larger", "smaller", "nominal", "nominalSd"];

pub struct TaguchiSettings {
    /// The response columns, one for each noise condition.
    pub responses: Vec<usize>,
    pub factors: Vec<usize>,
    pub signal: String,
    pub alpha: f64,
}

const SCRIPT: &str = r#"
EPS = Fraction(1, 2**52)
ROUNDING = 64 * EPS * EPS  # an error sum of squares at most this share of the total is 0
LOG10_2 = math.log10(2)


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


def log10_of(v):
    """log10 of a positive fraction, its power of two taken apart so that nothing overflows."""
    k = v.numerator.bit_length() - v.denominator.bit_length()
    return math.log10(float(v / Fraction(2) ** k)) + k * LOG10_2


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


def summarize(values):
    """A run's signal-to-noise ratio in decibels (None where it cannot be taken), mean and standard deviation."""
    Y = [Fraction(v) for v in values]
    n = len(Y)
    mean = sum(Y) / n
    var = sum((v - mean) ** 2 for v in Y) / (n - 1) if n > 1 else None
    sn = None
    if signal == "larger":  # -10 log10(mean of 1/y^2)
        if all(v != 0 for v in Y):
            sn = -10 * log10_of(sum(1 / v**2 for v in Y) / n)
    elif signal == "smaller":  # -10 log10(mean of y^2)
        if any(v != 0 for v in Y):
            sn = -10 * log10_of(sum(v**2 for v in Y) / n)
    elif signal == "nominal":  # 10 log10(mean^2 / s^2)
        if var and mean != 0:
            sn = 10 * log10_of(mean**2 / var)
    elif var:  # nominal is best by the spread: -10 log10(s^2)
        sn = -10 * log10_of(var)
    return sn, to_float(mean), None if var is None else root(var)


def mean_of(values):
    """The mean: the sum's mean corrected by what its rounding leaves."""
    rough = math.fsum(values) / len(values)
    return rough + math.fsum(values + [-rough] * len(values)) / len(values)


# ---- Each run: every factor has a level and every response a value --------------------------------
runs, missing = [], 0
for i in range(len(responses[0])):
    values = [column[i] for column in responses]
    at = [o[i] for o in of]
    if all(v is not None for v in values) and all(level is not None for level in at):
        sn, mean, sd = summarize(values)
        runs.append({"row": i, "sn": sn, "mean": mean, "sd": sd})
    elif any(v is not None for v in values) or any(level is not None for level in at):
        missing += 1
counts = [len(names) for names in levels]
level_of = [[o[run["row"]] for run in runs] for o in of]


def response_table(kind, values):
    """The average at each level of each factor, each factor's delta and rank, over the runs with a value."""
    used = [i for i, v in enumerate(values) if v is not None]
    if not used:
        return None
    averages = []
    for o, count in zip(level_of, counts):
        row = []
        for level in range(count):
            at = [values[i] for i in used if o[i] == level]
            row.append(mean_of(at) if at else None)
        averages.append(row)
    delta = []
    for row in averages:
        present = [v for v in row if v is not None]
        delta.append(max(present) - min(present) if len(present) > 1 else None)
    rank = [None if d is None else 1 + sum(1 for e in delta if e is not None and e > d) for d in delta]
    return {"kind": kind, "N": len(used), "grand": mean_of([values[i] for i in used]), "levels": averages, "delta": delta, "rank": rank}


def gram_schmidt(columns):
    """The columns kept (each not a combination of those before it) and their orthogonal parts."""
    basis, kept = [], []
    for j, column in enumerate(columns):
        left = list(column)
        for qv, qq in basis:
            projection = sum(a * c for a, c in zip(left, qv)) / qq
            if projection:
                left = [a - projection * c for a, c in zip(left, qv)]
        rest = sum(v * v for v in left)
        if rest != 0:
            basis.append((left, rest))
            kept.append(j)
    return kept, basis


def linear_model(values, used_levels, at):
    """The least squares of the values on each factor coded against its last level present, in fractions."""
    Y = [Fraction(v) for v in values]
    n = len(Y)
    present = [[level for level in range(count) if level in o] for o, count in zip(used_levels, counts)]
    X, owner = [[Fraction(1)] * n], [None]
    for f, o in enumerate(used_levels):
        for level in present[f][:-1]:
            X.append([Fraction(1 if l == level else -1 if l == present[f][-1] else 0) for l in o])
            owner.append(f)
    kept, basis = gram_schmidt(X)
    yy = sum(v * v for v in Y)
    projected = lambda b_: sum(sum(a * c for a, c in zip(qv, Y)) ** 2 / qq for qv, qq in b_)
    mean = sum(Y) / n
    sst = sum((v - mean) ** 2 for v in Y)
    flat = sst == 0
    raw = yy - projected(basis)
    sse = Fraction(0) if flat or raw <= ROUNDING * sst else raw
    df = n - len(kept)
    mse = sse / df if df > 0 else None
    xtx = [[sum(X[a][i] * X[c][i] for i in range(n)) for c in kept] for a in kept]
    inverse = solve(xtx, [[Fraction(int(i == j)) for j in range(len(kept))] for i in range(len(kept))])
    xty = [sum(X[a][i] * Y[i] for i in range(n)) for a in kept]
    b = [sum(inverse[i][j] * xty[j] for j in range(len(kept))) for i in range(len(kept))]

    def coefficient(j):
        if j not in kept:
            return None
        if flat:
            return Y[0] if j == 0 else Fraction(0)
        return b[kept.index(j)]

    coefficients = []
    for j in range(len(X)):
        f = owner[j]
        level = None if f is None else present[f][sum(1 for i in range(1, j) if owner[i] == f)]
        c = coefficient(j)
        se = t = None
        if j in kept and mse is not None:
            variance = mse * inverse[kept.index(j)][kept.index(j)]
            se = root(variance)
            if variance > 0:
                t = root(c * c / variance)
                t = -t if c < 0 else t
        coefficients.append({"factor": f, "level": level, "coefficient": to_float(c), "se": se, "t": t,
                             "p": None if t is None else float(2 * stats.t.sf(abs(t), df))})
    sequential = {j: sum(a * c for a, c in zip(qv, Y)) ** 2 / qq for j, (qv, qq) in zip(kept, basis)}
    anova, aliased = [], []
    for f in range(len(used_levels)):
        own = [j for j in range(1, len(X)) if owner[j] == f]
        if sum(1 for j in own if j in kept) < len(present[f]) - 1:
            aliased.append(f)
        seq = Fraction(0) if flat else sum((sequential.get(j, Fraction(0)) for j in own), Fraction(0))
        kept_without, basis_without = gram_schmidt([X[j] for j in range(len(X)) if j not in own])
        df_f = len(kept) - len(kept_without)
        ss = Fraction(0) if flat else max(yy - projected(basis_without) - sse, Fraction(0))
        ms = ss / df_f if df_f > 0 else None
        f_ratio = to_float(ms / mse) if ms is not None and mse is not None and mse > 0 else None
        anova.append({"source": "factor", "factor": f, "df": df_f, "seqSs": to_float(seq), "ss": to_float(ss), "ms": to_float(ms),
                      "f": f_ratio, "p": None if f_ratio is None else float(stats.f.sf(f_ratio, df_f, df))})
    anova.append({"source": "error", "factor": None, "df": df, "seqSs": to_float(sse), "ss": to_float(sse), "ms": to_float(mse), "f": None, "p": None})
    anova.append({"source": "total", "factor": None, "df": n - 1, "seqSs": to_float(sst), "ss": to_float(sst), "ms": None, "f": None, "p": None})
    # The prediction at the levels `at`: the constant plus each factor's effect, the last level's the negative of the others'.
    prediction = None
    if at is not None:
        prediction = coefficient(0)
        for f, level in enumerate(at):
            own = [j for j in range(1, len(X)) if owner[j] == f]
            if prediction is None or level not in present[f]:
                prediction = None
                break
            place = present[f].index(level)
            effects = [coefficient(own[place])] if place < len(own) else [None if coefficient(j) is None else -coefficient(j) for j in own]
            prediction = None if None in effects else prediction + sum(effects, Fraction(0))
    model = {
        "dfError": df, "coefficients": coefficients, "anova": anova,
        "s": None if mse is None else root(mse),
        "rSquared": to_float(1 - sse / sst) if sst > 0 else None,
        "rSquaredAdj": to_float(1 - mse / (sst / (n - 1))) if mse is not None and sst > 0 and n > 1 else None,
        "aliased": aliased,
    }
    return model, to_float(prediction)


sn = [run["sn"] for run in runs]
sn_table = response_table("sn", sn)
# The best level of each factor: its highest average ratio (the first of equals).
best = None
if sn_table is not None:
    best = []
    for row in sn_table["levels"]:
        top, choice = None, 0
        for level, v in enumerate(row):
            if v is not None and (top is None or v > top):
                top, choice = v, level
        best.append(choice)
characteristics = []
for kind, values, fitted in [("sn", sn, True), ("mean", [run["mean"] for run in runs], True), ("sd", [run["sd"] for run in runs], False)]:
    characteristic = sn_table if kind == "sn" else response_table(kind, values)
    if characteristic is None:
        continue
    used = [i for i, v in enumerate(values) if v is not None]
    model, prediction = linear_model([values[i] for i in used], [[o[i] for i in used] for o in level_of], best)
    characteristic = dict(characteristic)
    if fitted:
        characteristic["model"] = model
    characteristic["prediction"] = prediction
    characteristics.append(characteristic)

result = {"N": len(runs), "missing": missing, "responses": len(responses), "signal": signal, "alpha": alpha,
          "runs": runs, "characteristics": characteristics, "best": best}

titles = {"sn": "Signal-to-noise ratios", "mean": "Means", "sd": "Standard deviations"}
for characteristic in characteristics:
    print(f"Response table for {titles[characteristic['kind']]}")
    print(f"{'Level':<8}" + "".join(f"{name[:11]:>12}" for name in factor_names))
    for level in range(max(counts)):
        cells = [row[level] if level < len(row) else None for row in characteristic["levels"]]
        print(f"{level + 1:<8}" + "".join(f"{'' if v is None else f'{v:.4f}':>12}" for v in cells))
    print(f"{'Delta':<8}" + "".join(f"{'' if v is None else f'{v:.4f}':>12}" for v in characteristic["delta"]))
    print(f"{'Rank':<8}" + "".join(f"{'' if v is None else v:>12}" for v in characteristic["rank"]))
    print()
if best is not None:
    print("Best levels:", ", ".join(f"{name} = {levels[f][best[f]]}" for f, name in enumerate(factor_names)))
"#;

fn py_column(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", "))
}

/// The run of Analyze Taguchi design: its Python, its meta and the engine's input.
pub fn taguchi_script(worksheet: &Worksheet, settings: &TaguchiSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    if !(1..=MOST_RESPONSES).contains(&settings.responses.len()) {
        return Err(format!("Choose from 1 to {MOST_RESPONSES} response columns."));
    }
    if !(1..=MOST_FACTORS).contains(&settings.factors.len()) {
        return Err(format!("Choose from 1 to {MOST_FACTORS} factors."));
    }
    if !SIGNALS.contains(&settings.signal.as_str()) {
        return Err("Choose the goal of the signal-to-noise ratio.".to_owned());
    }
    if settings.signal.starts_with("nominal") && settings.responses.len() < 2 {
        return Err("A nominal-is-best ratio needs at least two response columns, one for each noise condition.".to_owned());
    }
    for &column in &settings.responses {
        let Some(c) = worksheet.columns.get(column) else { return Err("A response is not in the worksheet.".to_owned()) };
        if c.kind == ColumnType::Text {
            return Err(format!("{} must hold numbers.", variable_name(worksheet, column)));
        }
    }
    let mut factors = Vec::new();
    for &column in &settings.factors {
        let index = group_index(worksheet, Some(column), regional, natural).ok_or("A factor is not in the worksheet.")?;
        if !(2..=MOST_LEVELS).contains(&index.labels.len()) {
            return Err(format!("A factor needs from 2 to {MOST_LEVELS} levels; {} has {}.", index.name, index.labels.len()));
        }
        factors.push(index);
    }
    let response_values: Vec<_> = settings.responses.iter().map(|&c| values_of(worksheet, c)).collect();
    let rows = response_values.iter().map(|v| v.len()).chain(factors.iter().map(|f| f.of.len())).max().unwrap_or(0);
    let responses: Vec<Vec<Option<f64>>> = response_values.iter().map(|v| (0..rows).map(|i| v.get(i).and_then(finite)).collect()).collect();
    let of: Vec<Vec<Option<usize>>> = factors.iter().map(|f| (0..rows).map(|i| f.of.get(i).copied().flatten()).collect()).collect();
    let response_names: Vec<String> = settings.responses.iter().map(|&c| variable_name(worksheet, c)).collect();
    let factor_names: Vec<String> = factors.iter().map(|f| f.name.clone()).collect();
    let levels: Vec<Vec<String>> = factors.iter().map(|f| f.labels.clone()).collect();
    let mut code = format!(
        "# Analyze Taguchi design of {}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import stats\n\n# Each response column (one for each noise condition) row by row; None where a value is missing.\nresponse_names = {}\nresponses = [\n{}\n]\n# Each factor's name and levels, and each row's level by its place in that list (None where the row has none).\nfactor_names = {}\nlevels = [\n{}\n]\nof = [\n{}\n]\nsignal = {}  # the goal: \"larger\", \"smaller\", \"nominal\" (10 log10(mean^2/s^2)) or \"nominalSd\" (-10 log10(s^2))\nalpha = {}  # the significance level\n",
        response_names.join(", "),
        json_texts(&response_names),
        responses.iter().map(|v| format!("    {},", py_column(v))).collect::<Vec<_>>().join("\n"),
        json_texts(&factor_names),
        levels.iter().map(|names| format!("    {},", json_texts(names))).collect::<Vec<_>>().join("\n"),
        of.iter()
            .map(|o| format!(
                "    [{}],",
                o.iter().map(|l| l.map_or_else(|| "None".to_owned(), |l| l.to_string())).collect::<Vec<_>>().join(", ")
            ))
            .collect::<Vec<_>>()
            .join("\n"),
        serde_json::to_string(&settings.signal).unwrap_or_default(),
        js::number_to_string(settings.alpha),
    );
    code.push_str(SCRIPT);
    let meta = json!({
        "responses": response_names,
        "factors": factor_names,
        "levels": levels,
        "signal": settings.signal,
        "alpha": settings.alpha,
        "runLevels": (0..rows).map(|i| of.iter().map(|o| o[i]).collect::<Vec<_>>()).collect::<Vec<_>>(),
        "decimals": data_decimals(response_values.iter().flat_map(|v| v.iter())),
    });
    let input = json!({
        "responses": responses,
        "factors": factors.iter().zip(&of).map(|(f, o)| json!({ "levels": f.labels.len(), "of": o })).collect::<Vec<_>>(),
        "signal": settings.signal,
        "alpha": settings.alpha,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's results ---------------------------------------------------------------

/// A plain name as a message.
fn name(text: &str) -> Value {
    m("anomName", &[("name", json!(text))])
}

/// The heading key of each characteristic.
fn kind_key(kind: &str) -> &'static str {
    match kind {
        "sn" => "tagSn",
        "mean" => "tagMeans",
        _ => "tagSds",
    }
}

/// Analyze Taguchi design's result, from the engine's output and the builder's meta.
pub fn read_taguchi(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factors = meta["factors"].as_array()?;
    let levels = meta["levels"].as_array()?;
    let characteristics = value["characteristics"].as_array()?;
    let runs = value["runs"].as_array()?;
    if factors.is_empty() || levels.len() != factors.len() || characteristics.is_empty() {
        return None;
    }
    let names: Vec<&str> = factors.iter().map(|f| f.as_str()).collect::<Option<_>>()?;
    let labels: Vec<Vec<&str>> = levels.iter().map(|l| l.as_array()?.iter().map(Value::as_str).collect()).collect::<Option<_>>()?;
    for characteristic in characteristics {
        let table_levels = characteristic["levels"].as_array()?;
        if table_levels.len() != names.len()
            || table_levels.iter().zip(&labels).any(|(row, l)| row.as_array().is_none_or(|row| row.len() != l.len()))
        {
            return None;
        }
    }
    let most_levels = labels.iter().map(Vec::len).max().unwrap_or(0);
    let mut tables = Vec::new();
    let mut plots = Vec::new();
    // The factors and their levels in order.
    tables.push(table(
        p("tagFactorsCaption"),
        &[(p("anovaFactor"), "text"), (p("tagLevelCount"), "count"), (p("tagLevelList"), "text")],
        names.iter().zip(&labels).map(|(n, l)| vec![json!(n), json!(l.len()), json!(l.join(", "))]).collect(),
    ));
    // Each run's ratio, mean and standard deviation.
    let has_sd = runs.iter().any(|run| run["sd"].is_number());
    let mut columns = vec![(p("tagRow"), "count")];
    columns.extend(names.iter().map(|n| (name(n), "text")));
    columns.push((p("tagSnShort"), "stat"));
    columns.push((p("fpMean"), "stat"));
    if has_sd {
        columns.push((p("tagSdShort"), "stat"));
    }
    let run_levels = meta["runLevels"].as_array()?;
    let body: Vec<Vec<Value>> = runs
        .iter()
        .map(|run| {
            let at = run["row"].as_u64().unwrap_or(0) as usize;
            let mut row = vec![json!(at + 1)];
            for (f, l) in labels.iter().enumerate() {
                let level = run_levels.get(at).and_then(|r| r.get(f)).and_then(Value::as_u64).and_then(|level| l.get(level as usize));
                row.push(level.map_or(Value::Null, |l| json!(l)));
            }
            row.push(run["sn"].clone());
            row.push(run["mean"].clone());
            if has_sd {
                row.push(run["sd"].clone());
            }
            row
        })
        .collect();
    tables.push(table(p("tagRunsCaption"), &columns, body));
    for characteristic in characteristics {
        let kind = characteristic["kind"].as_str()?;
        let key = kind_key(kind);
        // The response table: a row for each factor, its average at each level, its delta and rank.
        let mut columns = vec![(p("anovaFactor"), "text")];
        columns.extend((1..=most_levels).map(|k| (m("tagLevelNumber", &[("k", json!(k.to_string()))]), "stat")));
        columns.push((p("tagDelta"), "stat"));
        columns.push((p("tagRank"), "count"));
        let table_levels = characteristic["levels"].as_array()?;
        let deltas = characteristic["delta"].as_array()?;
        let ranks = characteristic["rank"].as_array()?;
        if deltas.len() != names.len() || ranks.len() != names.len() {
            return None;
        }
        let body: Vec<Vec<Value>> = names
            .iter()
            .zip(table_levels)
            .zip(deltas.iter().zip(ranks))
            .map(|((n, row), (delta, rank))| {
                let row = row.as_array().cloned().unwrap_or_default();
                std::iter::once(json!(n))
                    .chain((0..most_levels).map(|level| row.get(level).cloned().unwrap_or(Value::Null)))
                    .chain([delta.clone(), rank.clone()])
                    .collect()
            })
            .collect();
        tables.push(table(m("tagResponseCaption", &[("what", p(key))]), &columns, body));
        if let Some(model) = characteristic.get("model").filter(|m| m.is_object()) {
            let coefficients = model["coefficients"].as_array()?;
            let rows: Vec<Vec<Value>> = coefficients
                .iter()
                .map(|c| {
                    let term = match (c["factor"].as_u64(), c["level"].as_u64()) {
                        (Some(f), Some(l)) => {
                            let f = f as usize;
                            json!(format!(
                                "{} {}",
                                names.get(f).copied().unwrap_or_default(),
                                labels.get(f).and_then(|l2| l2.get(l as usize)).copied().unwrap_or_default()
                            ))
                        }
                        _ => p("regConstant"),
                    };
                    vec![term, c["coefficient"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone()]
                })
                .collect();
            tables.push(table(
                m("tagCoefCaption", &[("what", p(key))]),
                &[(p("regTerm"), "text"), (p("regCoef"), "stat"), (p("regSeCoef"), "stat"), (p("regT"), "stat"), (p("testPValue"), "p")],
                rows,
            ));
            let anova: Vec<Vec<Value>> = model["anova"]
                .as_array()?
                .iter()
                .map(|line| {
                    let source = match line["source"].as_str() {
                        Some("factor") => json!(names.get(line["factor"].as_u64().unwrap_or(0) as usize).copied().unwrap_or_default()),
                        Some("error") => p("anovaError"),
                        _ => p("anovaTotal"),
                    };
                    vec![
                        source,
                        line["df"].clone(),
                        line["seqSs"].clone(),
                        line["ss"].clone(),
                        line["ms"].clone(),
                        line["f"].clone(),
                        line["p"].clone(),
                    ]
                })
                .collect();
            tables.push(table(
                m("tagAnovaCaption", &[("what", p(key))]),
                &[
                    (p("anovaSource"), "text"),
                    (p("testDf"), "df"),
                    (p("glmSeqSs"), "stat"),
                    (p("anovaSS"), "stat"),
                    (p("anovaMS"), "stat"),
                    (p("testFTest"), "stat"),
                    (p("testPValue"), "p"),
                ],
                anova,
            ));
        }
        if kind != "sd" {
            let panels: Vec<Value> = names
                .iter()
                .zip(&labels)
                .zip(table_levels)
                .map(|((n, l), row)| {
                    json!({ "title": name(n), "xTitle": name(n), "labels": l, "series": [{ "name": null, "values": row }] })
                })
                .collect();
            plots.push(json!({
                "title": m("tagPlotTitle", &[("what", p(key))]),
                "yTitle": m("tagPlotAxis", &[("what", p(key))]),
                "reference": characteristic["grand"],
                "panels": panels,
            }));
        }
    }
    // The best levels and what each model predicts there.
    if let Some(best) = value["best"].as_array() {
        let rows: Vec<Vec<Value>> = best
            .iter()
            .enumerate()
            .map(|(f, level)| {
                let label = level.as_u64().and_then(|l| labels.get(f)?.get(l as usize).copied()).unwrap_or_default();
                vec![json!(names.get(f).copied().unwrap_or_default()), json!(label)]
            })
            .collect();
        tables.push(table(p("tagBestCaption"), &[(p("anovaFactor"), "text"), (p("tagBestLevel"), "text")], rows));
        let rows: Vec<Vec<Value>> =
            characteristics.iter().map(|c| vec![p(kind_key(c["kind"].as_str().unwrap_or_default())), c["prediction"].clone()]).collect();
        tables.push(table(p("tagPredictedCaption"), &[(p("tagCharacteristic"), "text"), (p("tagPredicted"), "stat")], rows));
    }
    let (plain, details, readings) = crate::views::plain::taguchi::taguchi_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.doe.taguchi.analyze",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "plots": plots,
        "readings": readings,
        "glossary": glossary(&[
            ("tagSnTerm", "glossaryTagSn"),
            ("tagNoiseTerm", "glossaryTagNoise"),
            ("tagDeltaTerm", "glossaryTagDelta"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
