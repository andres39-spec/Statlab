//! Stat › DOE › Factorial design › Analyze split-plot design (P11): the Show-code Python that fits the
//! whole plots' means and the runs within them as two regressions in exact fractions; the same data
//! for the engine (statlab-engine's `split_plot.rs`); and the reader that turns its output into a
//! "test" result with the analysis of variance of both errors, the variance components, each factor's
//! means and each stratum's effects plots.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{ColumnType, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::factorial::{SCRIPT as FACTORIAL, effects_plots, factorial_terms, letters, py_list};
use super::graphs::group_index;
use super::regression::residual_plots;
use super::{Built, Natural, PythonScript, finite, json_texts, py_bool, values_of};

pub const MOST_HARD: usize = 3;
pub const MOST_FACTORS: usize = 10;
pub const MOST_LEVELS: usize = 50;

/// The most whole plots the reader lists one by one.
const MOST_LISTED: usize = 60;

/// Analyze split-plot design's settings, as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPlotSettings {
    pub response: usize,
    /// The factors that are hard to change, set once for each whole plot, and the others.
    pub hard: Vec<usize>,
    pub easy: Vec<usize>,
    /// The whole plots' column; without one, the runs of a block with the same settings of the hard
    /// factors are a whole plot.
    pub plots: Option<usize>,
    pub blocks: Option<usize>,
    /// The highest order of interaction in the model (1 for the main effects alone).
    pub order: usize,
    pub alpha: f64,
    pub residuals: bool,
}

const SCRIPT: &str = r#"
# ---- The columns: the constant, the blocks (1 at a block, -1 at the last) and each term's, a factor of two
# levels coded -1 and +1, one of more by a column a level (1 there, -1 at the last level) --------------
n, k = len(y), len(names)
Y = [Fraction(v) for v in y]
plot_count, block_count = max(plots) + 1, max(blocks) + 1 if blocks else 1
members = [[i for i in range(n) if plots[i] == own] for own in range(plot_count)]
m = len(members[0])  # the runs of a whole plot
if m < 2 or any(len(own) != m for own in members):
    raise ValueError("The exact analysis needs the same number of runs, two or more, in each whole plot.")
for own in members:
    if len({(blocks[i] if blocks else 0, *(codes[f][i] for f in range(k) if hard[f])) for i in own}) > 1:
        raise ValueError("A whole plot keeps one block and one level of each hard-to-change factor.")


def coded(count, level, code):
    if count == 2:
        return 2 * code - 1
    return 1 if code == level else -1 if code == count - 1 else 0


columns = [{"term": None, "block": None, "levels": [], "values": [1] * n}]
for own in range(block_count - 1):
    columns.append({"term": None, "block": own, "levels": [], "values": [1 if c == own else -1 if c == block_count - 1 else 0 for c in blocks]})
for t, term in enumerate(terms):
    for chosen in itertools.product(*[range(len(levels[f]) - 1) for f in term]):
        values = [math.prod(coded(len(levels[f]), level, codes[f][i]) for f, level in zip(term, chosen)) for i in range(n)]
        columns.append({"term": t, "block": None, "levels": list(chosen), "values": values})
for column in columns:
    # Judged by the whole plots when it never changes within one; else it must add up to 0 within each.
    column["whole"] = all(len({column["values"][i] for i in own}) == 1 for own in members)
    if not column["whole"] and any(sum(column["values"][i] for i in own) != 0 for own in members):
        raise ValueError("The runs within the whole plots are not balanced.")

# ---- Two regressions: the whole plots' means on the columns that stay the same within them, and each run's
# departure from its whole plot's mean on the others ------------------------------------------------------
plot_mean = [sum(Y[i] for i in own) / m for own in members]
mean = sum(Y) / n
within = [Y[i] - plot_mean[plots[i]] for i in range(n)]
between = m * sum((v - mean) ** 2 for v in plot_mean)
inside = sum(v * v for v in within)
total = between + inside


def regress(whole):
    """The stratum's least squares: its columns kept (one that combines those before it is left out), their
    coefficients, (X'X)^-1 over all runs, the residuals and their sum of squares over all runs."""
    rows_ = [own[0] for own in members] if whole else range(n)
    data, weight = (plot_mean, m) if whole else (within, 1)
    keep, basis = [], []
    for j, column in enumerate(columns):
        if column["whole"] != whole:
            continue
        left = [Fraction(column["values"][i]) for i in rows_]
        for q, qq in basis:
            projection = sum(a * c for a, c in zip(left, q)) / qq
            if projection:
                left = [a - projection * c for a, c in zip(left, q)]
        rest = sum(v * v for v in left)
        if rest != 0:
            keep.append(j)
            basis.append((left, rest))
    X = [[columns[j]["values"][i] for i in rows_] for j in keep]
    size = len(keep)
    xtx = [[weight * sum(a * c for a, c in zip(u, v)) for v in X] for u in X]
    inverse = solve(xtx, [[Fraction(int(i == j)) for j in range(size)] for i in range(size)])
    xty = [weight * sum(a * v for a, v in zip(u, data)) for u in X]
    b = [sum(inverse[i][j] * xty[j] for j in range(size)) for i in range(size)]
    residual = [v - sum(b[a] * X[a][r] for a in range(size)) for r, v in enumerate(data)]
    return {"keep": keep, "b": b, "inverse": inverse, "residual": residual, "sse": weight * sum(v * v for v in residual)}


fits = {True: regress(True), False: regress(False)}
df = {True: plot_count - len(fits[True]["keep"]), False: n - plot_count - len(fits[False]["keep"])}
sse = {w: Fraction(0) if df[w] == 0 or fits[w]["sse"] <= ROUNDING * total else fits[w]["sse"] for w in fits}
ms = {w: sse[w] / df[w] if df[w] > 0 else None for w in fits}  # MS of the whole plots' error, and of the subplots'

# ---- The coefficients, each judged by its own stratum's error -------------------------------------------
coefficients = []
for j, column in enumerate(columns):
    w = column["whole"]
    if j not in fits[w]["keep"]:
        continue
    a = fits[w]["keep"].index(j)
    b = fits[w]["b"][a]
    se = root(ms[w] * fits[w]["inverse"][a][a]) if df[w] > 0 else None
    t = to_float(b) / se if se else None
    two = column["term"] is not None and all(len(levels[f]) == 2 for f in terms[column["term"]])
    coefficients.append({
        "term": column["term"], "block": column["block"], "levels": column["levels"], "whole": w,
        "effect": to_float(2 * b) if two else None, "coefficient": to_float(b), "se": se, "t": t,
        "p": None if t is None else float(2 * stats.t.sf(abs(t), df[w])),
    })


# ---- The analysis of variance: each term's adjusted sum of squares b'V^-1 b over its block V of (X'X)^-1
def line(own, w):
    index = [fits[w]["keep"].index(j) for j in own]
    V = [[fits[w]["inverse"][a][c] for c in index] for a in index]
    bb = [fits[w]["b"][a] for a in index]
    x = solve(V, [[v] for v in bb])
    ss = sum(bi * xi[0] for bi, xi in zip(bb, x))
    f = to_float(ss / len(own) / ms[w]) if ms[w] else None
    return ss, {"df": len(own), "ss": to_float(ss), "ms": to_float(ss / len(own)), "f": f,
                "p": None if f is None else float(stats.f.sf(f, len(own), df[w]))}


def kept(t):
    return [j for j, column in enumerate(columns) if column["term"] == t and j in fits[column["whole"]]["keep"]]


model = [t for t in range(len(terms)) if kept(t)]
whole_of = {t: all(columns[j]["whole"] for j in kept(t)) for t in model}
anova, block_ss = [], Fraction(0)
own_blocks = [j for j in fits[True]["keep"] if columns[j]["block"] is not None]
if own_blocks:
    block_ss, entry = line(own_blocks, True)
    anova.append({"kind": "blocks", "term": None, "whole": True, **entry})
for w, kind in ((True, "wholePlotError"), (False, "subplotError")):
    anova += [{"kind": "term", "term": t, "whole": w, **line(kept(t), w)[1]} for t in model if whole_of[t] == w]
    anova.append({"kind": kind, "term": None, "whole": w, "df": df[w], "ss": to_float(sse[w]), "ms": to_float(ms[w]), "f": None, "p": None})
anova.append({"kind": "total", "term": None, "whole": False, "df": n - 1, "ss": to_float(total), "ms": None, "f": None, "p": None})

# ---- The variance components: E(MS of the whole plots' error) = sigma^2 + m sigma_WP^2 ---------------------
raw = (ms[True] - ms[False]) / m if df[True] > 0 and df[False] > 0 else None
variance_whole = None if raw is None else max(raw, Fraction(0))
left = between - block_ss
r_squared = to_float(1 - (sse[True] + sse[False]) / total) if total > 0 else None
r_squared_whole = to_float(1 - sse[True] / left) if df[True] > 0 and total > 0 and left > ROUNDING * total else None
r_squared_sub = to_float(1 - sse[False] / inside) if df[False] > 0 and total > 0 and inside > ROUNDING * total else None

# ---- Each factor's mean response at each level ---------------------------------------------------------
means = []
for f in range(k):
    for level in range(len(levels[f])):
        own = [Y[i] for i in range(n) if codes[f][i] == level]
        means.append({"factor": f, "level": level, "n": len(own), "mean": to_float(sum(own) / len(own))})


# ---- The effects of each stratum, judged by their t, or by Lenth's method with no error and three or more
def rank(values, i):
    """The place of values[i] among values, smallest first; values within 1e-12 of each other tie, in order."""
    v = values[i]
    return sum((j < i) if abs(w - v) <= TIED * max(abs(w), abs(v)) else (w < v) for j, w in enumerate(values))


all_two = all(len(own) == 2 for own in levels)
normal, strata = NormalDist(), []
for w in (True, False):
    own = [c for c in coefficients if c["whole"] == w and c["term"] is not None]
    if not all_two or not own:
        continue
    judged, count, lenth = df[w] > 0 and ms[w] > 0, len(own), None
    if not judged and count >= 3:
        absolute = [abs(c["effect"]) for c in own]
        s0 = 1.5 * median(absolute)
        small = [v for v in absolute if v < 2.5 * s0]
        pse = 1.5 * median(small if small else absolute)
        gamma = (1 + (1 - alpha) ** (1 / count)) / 2
        lenth = {"pse": pse, "me": float(stats.t.isf(alpha / 2, count / 3)) * pse,
                 "sme": float(stats.t.isf(1 - gamma, count / 3)) * pse, "df": count / 3}
    plotted = [c["t"] or 0.0 if judged else c["effect"] for c in own]
    absolute = [abs(v) for v in plotted]
    strata.append({
        "whole": w,
        "effects": [{
            "term": c["term"], "effect": c["effect"], "standardized": c["t"] if judged else None,
            "normalScore": normal.inv_cdf((rank(plotted, i) + 0.5) / count),
            "halfNormalScore": normal.inv_cdf(0.5 + 0.5 * (rank(absolute, i) + 0.5) / count),
            "significant": (c["p"] is not None and c["p"] < alpha) if judged else (lenth is not None and abs(c["effect"]) > lenth["me"]),
        } for i, c in enumerate(own)],
        "critical": float(stats.t.isf(alpha / 2, df[w])) if judged else None,
        "lenth": lenth,
    })

"#;

const REST: &str = r#"
# ---- The whole plots' and the runs' residuals, and the unusual runs --------------------------------------
def share(i, w):
    x, inverse = [columns[j]["values"][i] for j in fits[w]["keep"]], fits[w]["inverse"]
    return sum(x[a] * inverse[a][c] * x[c] for a in range(len(x)) for c in range(len(x)) if x[a] and x[c])


def over(residual, square, rest):
    """A residual over its standard deviation, the root of its mean square times 1 less its leverage."""
    if not square or rest <= LEVERAGE_ONE:
        return None
    r = root(residual**2 / (square * rest))
    return None if r is None else r if residual > 0 else -r if residual < 0 else 0.0


plot_table = [{
    "mean": to_float(plot_mean[w]), "fit": to_float(plot_mean[w] - left_), "residual": to_float(left_),
    "standardized": over(left_, ms[True] / m if ms[True] else None, 1 - m * share(members[w][0], True)),
} for w, left_ in enumerate(fits[True]["residual"])]
e = fits[False]["residual"]
standardized = [over(e[i], ms[False], 1 - Fraction(1, m) - share(i, False)) for i in range(n)]
fitted = [to_float(Y[i] - e[i]) for i in range(n)]
result = {
    "n": n, "wholePlots": plot_count, "plotRuns": m, "blocks": block_count,
    "model": model, "whole": [whole_of[t] for t in model], "aliased": [t for t in range(len(terms)) if t not in model],
    "coefficients": [{key: v for key, v in c.items() if key != "kind"} for c in coefficients], "anova": anova,
    "s": root(ms[False]) if df[False] > 0 else None, "sWhole": None if raw is None else root(variance_whole),
    "variance": to_float(ms[False]), "varianceWhole": to_float(variance_whole), "varianceWholeRaw": to_float(raw),
    "rSquared": r_squared, "rSquaredWhole": r_squared_whole, "rSquaredSub": r_squared_sub,
    "means": means, "strata": strata, "equations": equations, "plots": plot_table,
    "fits": fitted, "residuals": [to_float(v) for v in e], "standardized": standardized,
    "unusual": [{"row": rows[i], "y": y[i], "fit": fitted[i], "residual": to_float(e[i]), "standardized": standardized[i]}
                for i in range(n) if standardized[i] is not None and abs(standardized[i]) > 2],
}

print(f"{'Source':<28}{'DF':>5}{'Adj SS':>14}{'Adj MS':>14}{'F':>10}{'P':>10}")
for entry in anova:
    name = {"blocks": "Blocks", "wholePlotError": "Whole-plot error", "subplotError": "Subplot error", "total": "Total"}.get(entry["kind"])
    name = name or "*".join(names[f] for f in terms[entry["term"]])
    cells = [entry["ss"], entry["ms"], entry["f"], entry["p"]]
    print(f"{name:<28}{entry['df']:>5}" + "".join(f"{'' if v is None else f'{v:.6g}':>{w}}" for v, w in zip(cells, (14, 14, 10, 10))))
if raw is not None:
    print(f"Whole plots' S = {result['sWhole']:.6g}, subplots' S = {result['s']:.6g}")
"#;

/// The parts of Analyze factorial design's Python this one shares: its tools, and the equations in
/// uncoded units.
fn shared() -> (&'static str, String) {
    let tools = FACTORIAL.split_once("\n\nn, k = len(y)").map_or("", |(tools, _)| tools);
    let equations = FACTORIAL
        .split_once("# ---- The equations in uncoded units")
        .and_then(|(_, rest)| rest.split_once("# ---- Each row's standardized residual"))
        .map_or("", |(equations, _)| equations);
    let equations = equations.replacen("if 2 ** len(text)", "if all_two and 2 ** len(text)", 1);
    (
        tools,
        format!(
            "for c in coefficients:\n    c[\"kind\"] = \"term\" if c[\"term\"] is not None else \"block\" if c[\"block\"] is not None else \"constant\"\n\n# ---- The equations in uncoded units{equations}"
        ),
    )
}

/// The run of Analyze split-plot design: its Python, its meta and the engine's input.
pub fn split_plot_script(
    worksheet: &Worksheet,
    settings: &SplitPlotSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let hard = settings.hard.len();
    let k = hard + settings.easy.len();
    if !(1..=MOST_HARD).contains(&hard) || settings.easy.is_empty() || k > MOST_FACTORS {
        return Err(format!(
            "Choose from 1 to {MOST_HARD} factors that are hard to change and at least one that is easy to change, {MOST_FACTORS} in all at most."
        ));
    }
    let columns: Vec<usize> = settings.hard.iter().chain(&settings.easy).copied().collect();
    let index = |column: usize| {
        group_index(worksheet, Some(column), regional, natural).ok_or_else(|| "A column of the design is not in the worksheet.".to_owned())
    };
    let groups = columns.iter().map(|&column| index(column)).collect::<Result<Vec<_>, _>>()?;
    let plot_groups = settings.plots.map(index).transpose()?;
    let block_groups = settings.blocks.map(index).transpose()?;
    let response = values_of(worksheet, settings.response);
    // The rows where the response, every factor, the whole plot and the block have a value.
    let end = response.len().max(groups.iter().map(|group| group.of.len()).max().unwrap_or(0));
    let at = |of: &[Option<usize>], i: usize| of.get(i).copied().flatten();
    let used: Vec<usize> = (0..end)
        .filter(|&i| {
            response.get(i).and_then(finite).is_some()
                && groups.iter().chain(&plot_groups).chain(&block_groups).all(|group| at(&group.of, i).is_some())
        })
        .collect();
    if used.len() < 4 {
        return Err("The design needs at least four runs with a response and every factor.".to_owned());
    }
    // Each column's levels among those rows, renumbered from 0 in the column's order.
    let levels_of = |of: &[Option<usize>], labels: &[String]| -> (Vec<usize>, Vec<String>) {
        let mut present: Vec<usize> = used.iter().filter_map(|&i| at(of, i)).collect();
        present.sort_unstable();
        present.dedup();
        let codes = used.iter().filter_map(|&i| present.binary_search(&at(of, i)?).ok()).collect();
        (codes, present.iter().map(|&level| labels[level].clone()).collect())
    };
    let mut codes = Vec::with_capacity(k);
    let mut levels = Vec::with_capacity(k);
    let mut ranges: Vec<Option<[f64; 2]>> = Vec::with_capacity(k);
    for (group, &column) in groups.iter().zip(&columns) {
        let (own, labels) = levels_of(&group.of, &group.labels);
        if !(2..=MOST_LEVELS).contains(&labels.len()) {
            return Err(format!("{} must have from 2 to {MOST_LEVELS} levels among the runs.", group.name));
        }
        // A numeric factor of two levels goes into the equation in its own units.
        let numeric = worksheet.columns.get(column).is_some_and(|c| c.kind != ColumnType::Text);
        let value = |code: usize| {
            let place = own.iter().position(|&c| c == code)?;
            values_of(worksheet, column).get(used[place]).and_then(finite)
        };
        ranges.push(if numeric && labels.len() == 2 { value(0).zip(value(1)).map(|(low, high)| [low, high]) } else { None });
        codes.push(own);
        levels.push(labels);
    }
    let (blocks, block_levels) = block_groups.as_ref().map_or((None, Vec::new()), |group| {
        let (own, labels) = levels_of(&group.of, &group.labels);
        if labels.len() > 1 { (Some(own), labels) } else { (None, Vec::new()) }
    });
    // A whole plot is its block's with its number, or with its settings of the hard factors.
    let plot_codes = plot_groups.as_ref().map(|group| levels_of(&group.of, &group.labels));
    let own_key = |row: usize| -> Vec<usize> {
        let block = blocks.as_ref().map_or(0, |b| b[row]);
        let own: Vec<usize> = match &plot_codes {
            Some((codes, _)) => vec![codes[row]],
            None => codes[..hard].iter().map(|c| c[row]).collect(),
        };
        [vec![block], own].concat()
    };
    let keys: Vec<Vec<usize>> = (0..used.len()).map(own_key).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    sorted.dedup();
    let plots: Vec<usize> = keys.iter().filter_map(|key| sorted.binary_search(key).ok()).collect();
    let plot_labels: Vec<String> = sorted
        .iter()
        .map(|key| {
            let own = match &plot_codes {
                Some((_, labels)) => labels[key[1]].clone(),
                None => key[1..].iter().zip(&levels).map(|(&code, labels)| labels[code].clone()).collect::<Vec<_>>().join(", "),
            };
            block_levels.get(key[0]).map_or_else(|| own.clone(), |block| format!("{block}: {own}"))
        })
        .collect();
    let y: Vec<f64> = used.iter().filter_map(|&i| response.get(i).and_then(finite)).collect();
    let rows: Vec<usize> = used.iter().map(|i| i + 1).collect();
    let terms = factorial_terms(k, settings.order.max(1));
    let names: Vec<String> = groups.iter().map(|group| group.name.clone()).collect();
    let response_name = variable_name(worksheet, settings.response);

    let whole_numbers = |values: &[usize]| format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "));
    let ranges_python: Vec<String> =
        ranges.iter().map(|range| range.map_or_else(|| "None".to_owned(), |[low, high]| py_list(&[low, high]))).collect();
    let (tools, equations) = shared();
    let code = format!(
        "# Analyze split-plot design of {response_name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport itertools\nimport math\nfrom fractions import Fraction\nfrom statistics import NormalDist\n\nfrom scipy import stats\n\n# The response ({response_name}) in the rows where it, every factor, the whole plot and the block have a value.\ny = {}\n# The factors, whether each is hard to change, its levels, and each row's level (0 the first).\nnames = {}\nhard = [{}]\nlevels = [{}]\ncodes = [\n{}\n]\n# The low and high levels of each numeric factor of two levels, for the equation in uncoded units.\nranges = [{}]\n# Each row's whole plot and block, from 0 (None: one block).\nplots = {}\nblocks = {}\n# The terms: each a list of factors (0 the first).\nterms = {}\nalpha = {}  # the significance level\nrows = {}  # each row's place in the worksheet\n{tools}\n{SCRIPT}{equations}{REST}",
        py_list(&y),
        json_texts(&names),
        (0..k).map(|f| py_bool(f < hard)).collect::<Vec<_>>().join(", "),
        levels.iter().map(|labels| json_texts(labels)).collect::<Vec<_>>().join(", "),
        codes.iter().map(|own| format!("    {},", whole_numbers(own))).collect::<Vec<_>>().join("\n"),
        ranges_python.join(", "),
        whole_numbers(&plots),
        blocks.as_deref().map_or_else(|| "None".to_owned(), whole_numbers),
        serde_json::to_string(&terms).unwrap_or_default(),
        js::number_to_string(settings.alpha),
        whole_numbers(&rows),
    );
    let meta = json!({
        "response": response_name,
        "factors": names.iter().zip(letters(k)).enumerate().map(|(f, (name, letter))| json!({
            "name": name,
            "letter": letter,
            "low": levels[f][0],
            "high": levels[f][levels[f].len() - 1],
            "levels": levels[f],
            "hard": f < hard,
            "numeric": ranges[f].is_some(),
        })).collect::<Vec<_>>(),
        "plots": plot_labels,
        // Worked out from the settings, so whole plots set up twice alike would be taken as one.
        "plotsFromSettings": plot_codes.is_none(),
        "blocks": settings.blocks.map(|column| variable_name(worksheet, column)),
        "blockLevels": block_levels,
        "terms": terms,
        "alpha": settings.alpha,
        "residuals": settings.residuals,
        "decimals": data_decimals(response.iter()),
    });
    let factors: Vec<Value> = codes
        .iter()
        .zip(&levels)
        .zip(&ranges)
        .enumerate()
        .map(|(f, ((own, labels), range))| json!({ "levels": labels.len(), "codes": own, "hard": f < hard, "range": range }))
        .collect();
    let input = json!({
        "y": y,
        "factors": factors,
        "plots": plots,
        "blocks": blocks,
        "terms": terms,
        "alpha": settings.alpha,
        "rows": rows,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

/// Analyze split-plot design's result, from the engine's output and the builder's meta.
pub fn read_split_plot(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    use crate::views::plain::split_plot as words;
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factors = meta["factors"].as_array()?.clone();
    let terms = meta["terms"].as_array()?;
    let coefficients = value["coefficients"].as_array()?.clone();
    let anova = value["anova"].as_array()?.clone();
    if factors.is_empty()
        || coefficients.is_empty()
        || value["model"].as_array()?.iter().any(|t| t.as_u64().is_none_or(|t| t as usize >= terms.len()))
    {
        return None;
    }
    let term_name = |t: &Value| json!(words::term_name(&meta, t));
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let alpha_text = num("number", &meta["alpha"]);
    let block_levels = meta["blockLevels"].as_array().cloned().unwrap_or_default();
    let count_of = |f: &Value| f["levels"].as_array().map_or(0, Vec::len);
    let two_levels = factors.iter().all(|f| count_of(f) == 2);
    let mut tables = Vec::new();

    // The factors and the design.
    tables.push(table(
        p("facFactorsCaption"),
        &[(p("facFactor"), "text"), (p("facName"), "text"), (p("splType"), "text"), (p("splLevels"), "text")],
        factors
            .iter()
            .map(|f| {
                let levels: Vec<&str> = f["levels"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
                let kind = if f["hard"].as_bool() == Some(true) { "splHard" } else { "splEasy" };
                vec![f["letter"].clone(), f["name"].clone(), p(kind), json!(levels.join(", "))]
            })
            .collect(),
    ));
    tables.push(table(
        p("facDesignCaption"),
        &[(p("facRuns"), "count"), (p("splWholePlots"), "count"), (p("splPlotRuns"), "count"), (p("facBlocks"), "count")],
        vec![vec![value["n"].clone(), value["wholePlots"].clone(), value["plotRuns"].clone(), value["blocks"].clone()]],
    ));
    // The analysis of variance, each stratum's terms above the error that judges them.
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
        anova
            .iter()
            .map(|line| {
                let name = match line["kind"].as_str() {
                    Some("blocks") => p("facBlocks"),
                    Some("wholePlotError") => p("splWholeError"),
                    Some("subplotError") => p("splSubError"),
                    Some("total") => p("regTotal"),
                    _ => term_name(&line["term"]),
                };
                vec![name, line["df"].clone(), line["ss"].clone(), line["ms"].clone(), line["f"].clone(), line["p"].clone()]
            })
            .collect(),
    ));
    // The coefficients.
    let coefficient_name = |c: &Value| -> Value {
        if let Some(b) = c["block"].as_u64() {
            return m("facBlockCoef", &[("block", block_levels.get(b as usize).cloned().unwrap_or_else(|| json!((b + 1).to_string())))]);
        }
        if c["term"].is_null() {
            return p("regConstant");
        }
        if !c["effect"].is_null() {
            return term_name(&c["term"]);
        }
        json!(words::level_name(&meta, &c["term"], &c["levels"]))
    };
    let mut head = vec![(p("regTerm"), "text"), (p("facEffect"), "sig6")];
    if !two_levels {
        head.pop();
    }
    head.extend([(p("regCoef"), "sig6"), (p("regSeCoef"), "sig4"), (p("regT"), "fixed2"), (p("regP"), "p"), (p("splJudged"), "text")]);
    tables.push(table(
        p(if two_levels { "facCoefCaption" } else { "splCoefCaption" }),
        &head,
        coefficients
            .iter()
            .map(|c| {
                let stratum = p(if c["whole"].as_bool() == Some(true) { "splWholePlots" } else { "splSubplots" });
                let mut row = vec![coefficient_name(c)];
                if two_levels {
                    row.push(c["effect"].clone());
                }
                row.extend([c["coefficient"].clone(), c["se"].clone(), c["t"].clone(), c["p"].clone(), stratum]);
                row
            })
            .collect(),
    ));
    // The model summary and the variance components.
    let pct = |key: &str| value[key].as_f64().map_or(Value::Null, |r| json!(100.0 * r));
    tables.push(table(
        p("regSummaryCaption"),
        &[
            (p("splSSub"), "sig6"),
            (p("splSWhole"), "sig6"),
            (p("regRsq"), "fixed2"),
            (p("splRsqWhole"), "fixed2"),
            (p("splRsqSub"), "fixed2"),
        ],
        vec![vec![value["s"].clone(), value["sWhole"].clone(), pct("rSquared"), pct("rSquaredWhole"), pct("rSquaredSub")]],
    ));
    if let (Some(whole), Some(sub)) = (value["varianceWhole"].as_f64(), value["variance"].as_f64()) {
        let total = whole + sub;
        let share = |v: f64| if total > 0.0 { json!(100.0 * v / total) } else { Value::Null };
        let root = |v: f64| json!(v.sqrt());
        tables.push(table(
            p("splComponentsCaption"),
            &[(p("regSource"), "text"), (p("splVariance"), "sig6"), (p("splShare"), "fixed2"), (p("splDeviation"), "sig6")],
            vec![
                vec![p("splWholePlots"), json!(whole), share(whole), value["sWhole"].clone()],
                vec![p("splSubplots"), json!(sub), share(sub), value["s"].clone()],
                vec![p("regTotal"), json!(total), share(total), root(total)],
            ],
        ));
    }
    // Each factor's means, as a table and a plot.
    let means = value["means"].as_array().cloned().unwrap_or_default();
    let of_factor = |f: usize| -> Vec<&Value> { means.iter().filter(|mean| mean["factor"].as_u64() == Some(f as u64)).collect() };
    tables.push(table(
        m("fpMeansCaption", &[("response", response.clone())]),
        &[(p("facFactor"), "text"), (p("splLevel"), "text"), (p("testN"), "count"), (p("fpMean"), "stat")],
        means
            .iter()
            .map(|mean| {
                let factor = &factors[mean["factor"].as_u64().unwrap_or(0) as usize % factors.len()];
                let level = factor["levels"][mean["level"].as_u64().unwrap_or(0) as usize].clone();
                vec![factor["name"].clone(), level, mean["n"].clone(), mean["mean"].clone()]
            })
            .collect(),
    ));
    let name = |text: &Value| m("anomName", &[("name", text.clone())]);
    let weighed: f64 = of_factor(0).iter().filter_map(|mean| Some(mean["mean"].as_f64()? * mean["n"].as_f64()?)).sum();
    let overall = weighed / value["n"].as_f64().unwrap_or(f64::NAN);
    let panels: Vec<Value> = factors
        .iter()
        .enumerate()
        .map(|(f, factor)| {
            let values: Vec<Value> = of_factor(f).iter().map(|mean| mean["mean"].clone()).collect();
            json!({ "title": name(&factor["name"]), "xTitle": name(&factor["name"]), "labels": factor["levels"], "series": [{ "name": null, "values": values }] })
        })
        .collect();
    let mean_plot = json!({
        "title": m("fpMainTitle", &[("response", response.clone())]),
        "yTitle": m("fpMeanAxis", &[("response", response.clone())]),
        "reference": if overall.is_finite() { json!(overall) } else { Value::Null },
        "panels": panels,
    });
    // The whole plots, when few enough to read.
    let plots = value["plots"].as_array().cloned().unwrap_or_default();
    if plots.len() <= MOST_LISTED {
        tables.push(table(
            p("splPlotsCaption"),
            &[
                (p("splWholePlot"), "text"),
                (p("fpMean"), "sig6"),
                (p("regFit"), "sig6"),
                (p("regResid"), "sig4"),
                (p("regStdResid"), "fixed2"),
            ],
            plots
                .iter()
                .enumerate()
                .map(|(i, plot)| {
                    vec![
                        meta["plots"][i].clone(),
                        plot["mean"].clone(),
                        plot["fit"].clone(),
                        plot["residual"].clone(),
                        plot["standardized"].clone(),
                    ]
                })
                .collect(),
        ));
    }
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
            ],
            unusual
                .iter()
                .map(|u| vec![u["row"].clone(), u["y"].clone(), u["fit"].clone(), u["residual"].clone(), u["standardized"].clone()])
                .collect(),
        ));
    }

    // Each stratum's effects plots: the Pareto chart, and the normal plots with enough effects to show a line.
    let mut effects = Vec::new();
    for stratum in value["strata"].as_array().into_iter().flatten() {
        let few = stratum["effects"].as_array().is_none_or(|effects| effects.len() < 3);
        let place = p(if stratum["whole"].as_bool() == Some(true) { "splInWhole" } else { "splInSub" });
        for mut plot in effects_plots(stratum, &alpha_text, &term_name) {
            if few && plot["kind"] != "pareto" {
                continue;
            }
            plot["title"] = m("splPlotTitle", &[("title", plot["title"].clone()), ("stratum", place.clone())]);
            effects.push(plot);
        }
    }

    let readings = words::readings(&meta, &value);
    let (plain, details) = words::split_plot_story(&meta, &value);
    let (curves, histograms) = if meta["residuals"].as_bool() != Some(false) { residual_plots(&value) } else { (Vec::new(), Vec::new()) };
    let mut result = json!({
        "kind": "test",
        "command": "stat.doe.factorial.analyze-split-plot",
        "decimals": meta["decimals"].as_u64().unwrap_or(0).min(20),
        "plain": plain,
        "details": details,
        "tables": tables,
        "plots": [mean_plot],
        "readings": readings,
        "glossary": glossary(&[
            ("splWholeTerm", "glossarySplWhole"),
            ("splErrorTerm", "glossarySplError"),
            ("facEffectTerm", "glossaryFacEffect"),
            ("facLenthTerm", "glossaryFacLenth"),
            ("regRsqTerm", "glossaryRegRsq"),
            ("regResidTerm", "glossaryRegResid"),
        ]),
    });
    if !effects.is_empty() {
        result["effects"] = json!(effects);
    }
    if !curves.is_empty() {
        result["curves"] = json!(curves);
    }
    if !histograms.is_empty() {
        result["histograms"] = json!(histograms);
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts of Analyze factorial design's Python this one shares are still there.
    #[test]
    fn shares_the_factorial_python() {
        let (tools, equations) = shared();
        assert!(tools.contains("def solve") && tools.contains("TIED") && tools.contains("def median"));
        assert!(equations.contains("if all_two and 2 ** len(text) <= MOST_EQUATIONS"));
    }
}
