//! Stat › Quality Tools › Gage study › Expanded gage R&R (P11): its factors and terms from the
//! dialog's choices, the Show-code Python that works it out with NumPy and SciPy (each term's columns
//! made orthogonal to every other's, where statlab-engine's `gage_expanded.rs` inverts the normal
//! equations), the same data for the engine, and the reader that turns the engine's output into a
//! "test" result: the factors, the analysis of variance with its expected mean squares, the variance
//! components and their evaluation, the charts by operator and each factor's means.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, num, p, table};
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::{data_decimals, variable_name};
use super::gage::{EVALUATION, HELPERS, MOST_OPERATORS, MOST_PARTS, control_lines, py_number};
use super::graphs::group_index;
use super::mixed_model::{enclosing, indices, level_label, mixed_terms, term_label};
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, py_bool, values_of};

/// The most levels of a factor that is neither the parts nor the operators.
pub const MOST_FACTOR_LEVELS: usize = 100;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ExpandedSettings {
    pub part: usize,
    /// None for a study with one operator.
    pub operator: Option<usize>,
    /// The study's other factors: gages, stations, days.
    pub factors: Vec<usize>,
    pub column: usize,
    /// The factors whose levels are all there are; the others are random.
    pub fixed: Vec<usize>,
    /// The other factors whose differences are the process's own, as the parts' are.
    pub process: Vec<usize>,
    /// Pairs of a factor and one it is nested in, by their columns.
    pub nested: Vec<(usize, usize)>,
    /// "main", "twoWay", "full" or "chosen" (`terms`).
    pub model: String,
    pub terms: Vec<Vec<usize>>,
    /// An interaction is removed when its p-value is at least this.
    pub alpha: f64,
    pub multiplier: f64,
    pub lower: Option<f64>,
    pub upper: Option<f64>,
    pub tolerance: Option<f64>,
    pub historical: Option<f64>,
}

const STUDY: &str = r#"ALIAS = 1e-10  # a column with this share of itself left after the ones before it is one of theirs
TIDY = 1e-9  # what rounding leaves on the whole numbers of a balanced study
n = len(y)

# Values past 2^128 or below 2^-128 are worked in units of a power of two (exact), so their squares
# neither overflow nor underflow; every result is scaled back at the end.
largest = max(abs(v) for v in y)
shift = 0 if largest == 0 or 2.0**-128 <= largest <= 2.0**128 else -math.floor(math.log2(largest))
y = [math.ldexp(v, shift) for v in y]
lower, upper, tolerance, historical = (None if v is None else math.ldexp(v, shift) for v in (lower, upper, tolerance, historical))
mean_all, left_all, ss_total = centred(y)
grand = (mean_all, left_all)
z = np.array([(v - mean_all) - left_all for v in y])
# A sum of squares no larger than this is rounding.
noise = n * (4 * sys.float_info.epsilon * max(abs(v) for v in y)) ** 2


def above(f):
    """The factors f is nested in, directly or through another."""
    seen, waiting = [], list(factors[f]["nested"])
    while waiting:
        g = waiting.pop()
        if g not in seen:
            seen.append(g)
            waiting += factors[g]["nested"]
    return sorted(seen)


codes = [np.array(factor["codes"]) for factor in factors]
span = [sorted(above(f) + [f]) for f in range(len(factors))]
inside = [sorted({g for f in term for g in span[f]}) for term in terms]
random = [any(factors[g]["random"] for g in places) for places in inside]


def groups(places):
    """The combinations of some factors' levels in the readings, and each reading's."""
    rows = [tuple(int(codes[g][i]) for g in places) for i in range(n)]
    seen = sorted(set(rows))
    return seen, np.array([seen.index(row) for row in rows]) if len(seen) < 50 else np.array([dict(zip(seen, range(len(seen))))[row] for row in rows])


def own_columns(f):
    """A factor's columns, coded (1, 0, -1) within each combination of the factors it is nested in."""
    outer = above(f)
    seen, at = groups(outer)
    columns = []
    for place in range(len(seen)):
        rows = at == place
        levels = sorted(set(codes[f][rows].tolist()))
        columns += [np.where(rows, (codes[f] == level) * 1.0 - (codes[f] == levels[-1]), 0.0) for level in levels[:-1]]
    return columns


def tidy(v):
    return float(round(v)) if abs(v - round(v)) <= TIDY * max(abs(v), 1.0) else float(v)


def without(columns, basis):
    """The columns less their projections on an orthonormal basis, twice so that rounding goes too."""
    columns = columns - basis @ (basis.T @ columns)
    return columns - basis @ (basis.T @ columns)


def squares(v):
    total = math.fsum(float(x) ** 2 for x in v)
    return 0.0 if total <= noise else total


def analysis(which):
    """The analysis of variance of some of the terms: its lines, the error's mean square and each
    term's variance."""
    constant = np.full((n, 1), 1 / math.sqrt(n))
    basis, blocks = [constant[:, 0]], []
    for t in which:
        mine = []
        for parts in itertools.product(*[own_columns(f) for f in terms[t]]):
            column = np.prod(parts, axis=0)
            if not column.any():
                continue
            left = without(column, np.column_stack(basis))
            if left @ left > ALIAS * (column @ column):
                basis.append(left / math.sqrt(left @ left))
                mine.append(column)
        if not mine:
            raise ValueError("A term can't be told from the terms before it with these readings.")
        blocks.append(np.column_stack(mine))
    if n <= len(basis):
        raise ValueError("The terms leave no readings to measure the repeatability by.")
    error, error_df = squares(without(z, np.column_stack(basis))), n - len(basis)
    ms_error = error / error_df
    k = len(which)
    ss, df, expected, variances = [], [], np.zeros((k, k)), [0.0] * k
    everything = np.column_stack([np.ones(n)] + blocks)
    b = np.linalg.lstsq(everything, z, rcond=None)[0]
    b += np.linalg.lstsq(everything, z - everything @ b, rcond=None)[0]
    at = 1
    for s, t in enumerate(which):
        # What the term adds after every other: its columns made orthogonal to theirs.
        others = np.linalg.qr(np.column_stack([np.ones(n)] + [block for r, block in enumerate(blocks) if r != s]))[0]
        own = np.linalg.qr(without(blocks[s], others))[0]
        ss.append(squares(own.T @ without(z, others)))
        df.append(own.shape[1])
        # The expected mean square: each random term's coefficient, by Hartley's synthesis.
        for r, other in enumerate(which):
            if random[other]:
                seen, level = groups(inside[other])
                sums = np.zeros((len(seen), own.shape[1]))
                np.add.at(sums, level, own)
                expected[s, r] = tidy(math.fsum((sums**2).ravel()) / own.shape[1])
        if not random[t]:
            # A fixed term stands for the mean of its squared effects over its combinations.
            seen, level = groups(inside[t])
            effect = dict(zip(level.tolist(), blocks[s] @ b[at : at + own.shape[1]]))
            variances[s] = math.fsum(v * v for v in effect.values()) / len(seen)
        at += own.shape[1]
    ms = [v / d for v, d in zip(ss, df)]
    # The random terms' variances: their mean squares set equal to their expectations.
    places = [s for s in range(k) if random[which[s]]]
    system = expected[np.ix_(places, places)]
    for s, v in zip(places, np.linalg.solve(system, np.array([ms[s] - ms_error for s in places]))):
        variances[s] = float(v)
    lines = []
    for s, t in enumerate(which):
        # F's denominator: the mean squares whose combination has this one's expectation when the
        # term does nothing.
        aim = np.array([0.0 if r == s else expected[s, r] for r in places])
        weights = [tidy(v) for v in np.linalg.solve(system.T, aim)]
        rest = tidy(1 - math.fsum(weights))
        over = [(w * ms[r], df[r]) for w, r in zip(weights, places) if w != 0] + ([(rest * ms_error, error_df)] if rest != 0 else [])
        exact = len(over) == 1 and all(w in (0, 1) for w in [*weights, rest])
        under = math.fsum(v for v, _ in over)
        f = den = p_value = None
        if under > 0:
            f = ms[s] / under
            den = float(over[0][1]) if exact else under**2 / math.fsum(v * v / d for v, d in over)
            p_value = float(stats.f.sf(f, df[s], den))
        lines.append({"term": t, "source": "term", "df": df[s], "ss": ss[s], "ms": ms[s], "f": f, "denDf": den, "exact": exact, "p": p_value,
                      "expected": [[which[r], float(expected[s, r])] for r in places if expected[s, r] != 0], "fixed": not random[t]})
    nothing = {"term": None, "f": None, "denDf": None, "exact": True, "p": None, "expected": [], "fixed": False}
    lines.append({**nothing, "source": "repeatability", "df": error_df, "ss": error, "ms": ms_error})
    lines.append({**nothing, "source": "total", "df": n - 1, "ss": ss_total, "ms": None})
    return lines, ms_error, variances


anova, ms_error, estimates = analysis(range(len(terms)))
# The interactions with a p-value of at least alpha leave, unless one that stays holds them.
telling = [set(terms[line["term"]]) for line in anova[:-2] if len(terms[line["term"]]) > 1 and (line["p"] is None or line["p"] < alpha)]
kept = [t for t, term in enumerate(terms) if len(term) == 1 or any(set(term) <= other for other in telling)]
reduced = None
if len(kept) < len(terms):
    reduced, ms_error, estimates = analysis(kept)
# A negative estimate counts as 0. The parts and the process's own factors make the part-to-part
# variation, every other term the reproducibility.
variances = [0.0 if v * n <= noise else v for v in estimates]
own_process = [all(f == part_factor or f in process for f in terms[t]) for t in kept]
components = {"repeatability": ms_error, "part": math.fsum(v for v, mine in zip(variances, own_process) if mine)}
if not all(own_process):
    components["reproducibility"] = math.fsum(v for v, mine in zip(variances, own_process) if not mine)
order = ["gage", "repeatability", "reproducibility", "part", "total"]
"#;

const TAIL: &str = r#"
# Each term's own share, on the same totals; with a historical standard deviation, several terms of
# the process's own have theirs together.
several = sum(own_process) > 1
term_rows = []
for s, t in enumerate(kept):
    if own_process[s] and several and historical_used:
        continue
    if own_process[s] and not several:
        row = dict(next(row for row in rows if row["source"] == "part"))
    else:
        stdev = math.sqrt(variances[s])
        row = {"variance": variances[s], "contribution": 100 * variances[s] / total, "stdev": stdev, "study": k * stdev,
               "studyPercent": 100 * stdev / total_sd, "tolerancePercent": 100 * k * stdev / width if width is not None and width > 0 else None}
    row.update({"term": t, "source": "term", "fixed": not random[t], "process": own_process[s], "levels": len(groups(inside[t])[0]), "estimate": estimates[s]})
    term_rows.append(row)

# Each factor's means over the readings.
used = sorted({f for places in inside for f in places})
means = []
for f in used:
    levels, at = groups([g for g in span[f] if g != f] + [f])
    each = [[y[i] for i in np.flatnonzero(at == place)] for place in range(len(levels))]
    means.append({"factor": f, "levels": [list(level) for level in levels], "counts": [len(v) for v in each], "means": [mean_of(v)[0] for v in each]})

# The charts by operator: each operator's range and average of each part's readings, when every
# operator read each of its parts the same number of times.
readings = {}
part_inside = [g for g in span[part_factor] if g not in (part_factor, operator_factor)] + [part_factor]
for i in range(n):
    readings.setdefault((0 if operator_factor is None else int(codes[operator_factor][i]), *(int(codes[g][i]) for g in part_inside)), []).append(y[i])
size = len(readings[min(readings)])
charts = None
if 2 <= size <= 100 and all(len(v) == size for v in readings.values()):
    operators = sorted({key[0] for key in readings})
    parts = [sorted(key[1:] for key in readings if key[0] == each) for each in operators]
    by_operator = [[readings[(each, *part)] for part in mine] for each, mine in zip(operators, parts)]
    crossed = operator_factor not in span[part_factor] and all(mine == parts[0] for mine in parts)
    if crossed:
        part_list = [mean_of([v for mine in by_operator for v in mine[i]]) for i in range(len(parts[0]))]
    else:
        part_list = [mean_of(v) for mine in by_operator for v in mine]
    d2, d3 = range_constants(size)
    ranges = [[max(v) - min(v) for v in mine] for mine in by_operator]
    r_bar = math.fsum(r for row in ranges for r in row) / sum(len(row) for row in ranges)
    a2 = 3 / (d2 * math.sqrt(size))
    charts = {
        "partInside": part_inside,
        "parts": [[list(part) for part in mine] for mine in parts],
        "crossed": crossed,
        "size": size,
        "ranges": ranges,
        "means": [[mean_of(v)[0] for v in mine] for mine in by_operator],
        "rBar": r_bar,
        "rLower": max(1 - 3 * d3 / d2, 0.0) * r_bar,
        "rUpper": (1 + 3 * d3 / d2) * r_bar,
        "grand": grand[0],
        "xLower": grand[0] - a2 * r_bar,
        "xUpper": grand[0] + a2 * r_bar,
        "partMeans": [v[0] for v in part_list],
        "operatorMeans": [mean_of([v for each in mine for v in each])[0] for mine in by_operator],
    }


# Back to the data's units (twice over for a variance), none where past the largest double.
def unit(v, power=1):
    if isinstance(v, list):
        return [unit(each, power) for each in v]
    try:
        return None if v is None else math.ldexp(v, -power * shift)
    except OverflowError:
        return None


for row in anova + (reduced or []):
    row.update({"ss": unit(row["ss"], 2), "ms": unit(row["ms"], 2)})
for row in rows + term_rows:
    row.update({"variance": unit(row["variance"], 2), "stdev": unit(row["stdev"]), "study": unit(row["study"])})
for row in term_rows:
    row["estimate"] = unit(row["estimate"], 2)
for row in means:
    row["means"] = unit(row["means"])
if charts is not None:
    for key in ("ranges", "means", "rBar", "rLower", "rUpper", "grand", "xLower", "xUpper", "partMeans", "operatorMeans"):
        charts[key] = unit(charts[key])

for row in rows:
    print(f"{row['source']}: variance {row['variance']:.6g}, %Contribution {row['contribution']:.2f}, %Study Var {row['studyPercent']:.2f}")
print(f"Number of distinct categories: {ndc}")
result = {
    "n": n,
    "anova": anova,
    "reduced": reduced,
    "kept": kept,
    "components": rows,
    "terms": term_rows,
    "historicalUsed": historical_used,
    "ndc": ndc,
    "mean": unit(grand[0]),
    "means": means,
    "charts": charts,
}
"#;

fn py_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

fn py_whole(values: &[usize]) -> String {
    format!("[{}]", values.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// The run of an expanded gage R&R study: its Python, its meta and the engine's input.
pub fn expanded_script(worksheet: &Worksheet, settings: &ExpandedSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let columns: Vec<usize> = [settings.part].into_iter().chain(settings.operator).chain(settings.factors.iter().copied()).collect();
    let operator = settings.operator.map(|_| 1);
    let place = |column: usize| columns.iter().position(|&c| c == column);
    let mut nested = vec![Vec::new(); columns.len()];
    for &(factor, within) in &settings.nested {
        let (Some(f), Some(g)) = (place(factor), place(within)) else {
            return Err("Each nested factor, and the one it is nested in, must be among the factors.".to_owned());
        };
        if !nested[f].contains(&g) {
            nested[f].push(g);
        }
    }
    let above = enclosing(&nested).ok_or("A factor cannot be nested in itself, directly or through another.")?;
    let groups: Vec<_> = columns
        .iter()
        .map(|&column| group_index(worksheet, Some(column), regional, natural).ok_or("A factor is not in the worksheet."))
        .collect::<Result<_, _>>()?;
    let names: Vec<String> = groups.iter().map(|group| group.name.clone()).collect();
    // The terms: a chosen one's factors in the study's order, the smaller terms first.
    let terms = if settings.model == "chosen" {
        let mut terms: Vec<Vec<usize>> = Vec::new();
        for term in &settings.terms {
            let mut places = term
                .iter()
                .map(|&column| place(column))
                .collect::<Option<Vec<usize>>>()
                .ok_or("Each term chosen must be of the study's own factors.")?;
            places.sort_unstable();
            places.dedup();
            if places.iter().any(|f| places.iter().any(|g| above[*f].contains(g))) {
                return Err("A factor and one it is nested in make no interaction: leave that term out.".to_owned());
            }
            if !terms.contains(&places) {
                terms.push(places);
            }
        }
        terms.sort_by(|a, b| a.len().cmp(&b.len()).then(a.cmp(b)));
        terms
    } else {
        mixed_terms(&settings.model, 0, &above)
            .ok_or("The model must be the main effects, two-way interactions, every interaction or the terms chosen.")?
    };
    if !terms.contains(&vec![0]) {
        return Err("The parts must be among the terms chosen.".to_owned());
    }
    // The rows with a reading and a level of every factor.
    let readings = values_of(worksheet, settings.column);
    let rows: Vec<usize> = (0..readings.len())
        .filter(|&i| finite(&readings[i]).is_some() && groups.iter().all(|group| group.of.get(i).copied().flatten().is_some()))
        .collect();
    let y: Vec<f64> = rows.iter().filter_map(|&i| finite(&readings[i])).collect();
    let present: Vec<Vec<usize>> = groups
        .iter()
        .map(|group| {
            let mut present: Vec<usize> = rows.iter().filter_map(|&i| group.of[i]).collect();
            present.sort_unstable();
            present.dedup();
            present
        })
        .collect();
    for (f, present) in present.iter().enumerate() {
        let most = if f == 0 {
            MOST_PARTS
        } else if Some(f) == operator {
            MOST_OPERATORS
        } else {
            MOST_FACTOR_LEVELS
        };
        if present.len() > most {
            return Err(format!("{} has {} levels, and here a factor may have at most {most}.", names[f], present.len()));
        }
    }
    let codes: Vec<Vec<usize>> = groups
        .iter()
        .zip(&present)
        .map(|(group, present)| rows.iter().filter_map(|&i| group.of[i]).map(|g| present.binary_search(&g).unwrap_or(0)).collect())
        .collect();
    let levels: Vec<Vec<String>> =
        groups.iter().zip(&present).map(|(group, present)| present.iter().map(|&g| group.labels[g].clone()).collect()).collect();
    let is_random: Vec<bool> = columns.iter().map(|column| !settings.fixed.contains(column)).collect();
    let process: Vec<usize> =
        (0..columns.len()).filter(|&f| f == 0 || (Some(f) != operator && settings.process.contains(&columns[f]))).collect();
    let name = variable_name(worksheet, settings.column);
    let meta = json!({
        "measurement": name,
        "part": names[0],
        "operator": operator.map(|f| names[f].clone()),
        "continuous": [],
        "categorical": (0..columns.len()).map(|f| json!({ "name": names[f], "levels": levels[f], "random": is_random[f] })).collect::<Vec<_>>(),
        "above": above,
        "process": process,
        "terms": terms,
        "model": settings.model,
        "alpha": settings.alpha,
        "multiplier": settings.multiplier,
        "lower": settings.lower,
        "upper": settings.upper,
        "tolerance": settings.tolerance,
        "historical": settings.historical,
        "decimals": data_decimals(readings.iter()),
    });
    let labels: Vec<String> = terms.iter().map(|term| term_label(&meta, term)).collect();
    let mut code = format!(
        "# Expanded gage R&R study of {name}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport functools\nimport itertools\nimport math\nimport sys\n\nimport numpy as np\nfrom scipy import stats\n\n# The readings ({name}) in the rows where every factor has a level.\ny = {}\n# The factors: their levels, each reading's level, whether they are random and the factors they are nested in.\nfactors = [\n{}\n]\n# The parts' and the operators' places among them, and the factors whose differences are the process's own.\npart_factor = 0\noperator_factor = {}\nprocess = {}\n# The terms, each a list of factors.\nterms = {}\n# The significance level to remove an interaction, the standard deviations in the study variation, the\n# specification limits or the tolerance's width, and a historical standard deviation of the process\n# (None where not given).\nalpha = {}\nmultiplier = {}\nlower = {}\nupper = {}\ntolerance = {}\nhistorical = {}\n",
        py_list(&y),
        (0..columns.len())
            .map(|f| {
                format!(
                    "    {{\"name\": {}, \"levels\": {}, \"codes\": {}, \"random\": {}, \"nested\": {}}},",
                    json_text(&names[f]),
                    json_texts(&levels[f]),
                    py_whole(&codes[f]),
                    py_bool(is_random[f]),
                    py_whole(&nested[f])
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        operator.map_or_else(|| "None".to_owned(), |f| f.to_string()),
        py_whole(&process),
        serde_json::to_string(&terms).unwrap_or_default(),
        js::number_to_string(settings.alpha),
        js::number_to_string(settings.multiplier),
        py_number(settings.lower),
        py_number(settings.upper),
        py_number(settings.tolerance),
        py_number(settings.historical),
    );
    code.push_str(&super::fill(HELPERS, &[("RANGE_CONSTANTS", RANGE_CONSTANTS)]));
    code.push_str(STUDY);
    code.push_str(EVALUATION);
    code.push_str(TAIL);
    let input = json!({
        "y": y,
        "factors": (0..columns.len())
            .map(|f| json!({ "levels": levels[f], "codes": codes[f], "random": is_random[f], "nested": nested[f] }))
            .collect::<Vec<_>>(),
        "part": 0,
        "operator": operator,
        "process": process,
        "terms": terms,
        "names": labels,
        "alpha": settings.alpha,
        "multiplier": settings.multiplier,
        "lower": settings.lower,
        "upper": settings.upper,
        "tolerance": settings.tolerance,
        "historical": settings.historical,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The most factors besides the operators that get a panel of means of their own.
const MOST_PANELS: usize = 8;

/// The expected mean square of a line in words: "σ² + 2·σ²(Part*Operator) + 6·σ²(Part)", the smaller
/// terms last, and a fixed term's own effects as φ.
fn expected_square(row: &Value, label: &dyn Fn(&Value) -> String, reps: impl Fn(f64) -> String) -> String {
    let mut out = "σ²".to_owned();
    for pair in row["expected"].as_array().into_iter().flatten().rev() {
        let coefficient = pair[1].as_f64().unwrap_or(f64::NAN);
        let times = if coefficient == 1.0 { String::new() } else { format!("{}·", reps(coefficient)) };
        out.push_str(&format!(" + {times}σ²({})", label(&pair[0])));
    }
    if row["fixed"] == json!(true) {
        out.push_str(&format!(" + Q({})", label(&row["term"])));
    }
    out
}

/// The expanded gage R&R's result, from the engine's output and the builder's meta.
pub fn read_expanded(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let factors = meta["categorical"].as_array()?.clone();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array()?.iter().map(indices).collect();
    let anova = value["anova"].as_array()?;
    let components = value["components"].as_array()?;
    let own = value["terms"].as_array()?;
    let label =
        |t: &Value| -> String { t.as_u64().and_then(|t| terms.get(t as usize)).map(|term| term_label(&meta, term)).unwrap_or_default() };
    let names: Vec<&str> = factors.iter().map(|factor| factor["name"].as_str().unwrap_or_default()).collect();
    let level_names: Vec<Vec<String>> = factors
        .iter()
        .map(|factor| factor["levels"].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .collect();
    let alpha = meta["alpha"].as_f64()?;
    let multiplier = meta["multiplier"].as_f64()?;
    let (mut tables, mut readings) = (Vec::new(), Vec::new());

    // The factors: fixed or random, what they count as, and their levels.
    let process = indices(&meta["process"]);
    tables.push(table(
        p("fitFactorCaption"),
        &[(p("fitFactor"), "text"), (p("mixType"), "text"), (p("gageXRole"), "text"), (p("fitLevels"), "count"), (p("fitValues"), "text")],
        factors
            .iter()
            .enumerate()
            .map(|(f, factor)| {
                let levels = &level_names[f];
                let shown = if levels.len() > 30 { format!("{}, …", levels[..30].join(", ")) } else { levels.join(", ") };
                vec![
                    json!(super::mixed_model::factor_label(&meta, f)),
                    p(if factor["random"] == json!(true) { "mixRandom" } else { "mixFixed" }),
                    p(if process.contains(&f) { "gageBarPart" } else { "gageXRoleGage" }),
                    json!(levels.len()),
                    json!(shown),
                ]
            })
            .collect(),
    ));

    // The analysis of variance, with every term and without the interactions left out.
    let name_of = |row: &Value| -> Value {
        match row["source"].as_str().unwrap_or_default() {
            "repeatability" => p("gageRepeatability"),
            "total" => p("anovaTotal"),
            _ => json!(label(&row["term"])),
        }
    };
    let lines = |rows: &[Value]| -> Vec<Vec<Value>> {
        rows.iter()
            .map(|row| {
                let test = match (&row["f"], row["exact"] == json!(true)) {
                    (Value::Null, _) => json!(""),
                    (_, true) => p("gageXExact"),
                    _ => p("gageXApproximate"),
                };
                vec![
                    name_of(row),
                    row["df"].clone(),
                    row["ss"].clone(),
                    row["ms"].clone(),
                    row["denDf"].clone(),
                    row["f"].clone(),
                    row["p"].clone(),
                    test,
                ]
            })
            .collect()
    };
    let head = [
        (p("anovaSource"), "text"),
        (p("testDf"), "count"),
        (p("anovaSS"), "sig6"),
        (p("anovaMS"), "sig6"),
        (p("mixDenDf"), "sig6"),
        (p("testFValue"), "fixed2"),
        (p("testPValue"), "p"),
        (p("gageXTest"), "text"),
    ];
    let reduced = value["reduced"].as_array();
    tables.push(table(p(if reduced.is_some() { "gageXAnovaFull" } else { "gageXAnova" }), &head, lines(anova)));
    if let Some(reduced) = reduced {
        tables.push(table(p("gageXAnovaReduced"), &head, lines(reduced)));
    }
    let used = reduced.unwrap_or(anova);
    let texts = |rows: Vec<String>| crate::views::plain::list(rows.into_iter().map(|text| json!(text)).collect());
    let kept = indices(&value["kept"]);
    let left: Vec<String> = (0..terms.len()).filter(|t| !kept.contains(t)).map(|t| label(&json!(t))).collect();
    let limit = ("alpha", num("number", &json!(alpha)));
    if !left.is_empty() {
        readings.push(m("gageXRemoved", &[limit, ("terms", texts(left))]));
    } else if terms.iter().any(|term| term.len() > 1) {
        readings.push(m("gageXKept", &[limit]));
    }
    let approximate = |rows: &[Value]| rows.iter().any(|row| !row["f"].is_null() && row["exact"] == json!(false));
    if approximate(anova) || approximate(used) {
        readings.push(p("gageXApproximateNote"));
    }

    // The expected mean squares of the table the variances come from.
    let decimals = |v: f64| js::number_to_string(js::number(&js::to_precision(v, 6)));
    tables.push(table(
        p("gageXEmsCaption"),
        &[(p("anovaSource"), "text"), (p("gageXEms"), "text")],
        used.iter()
            .filter(|row| row["source"] != "total")
            .map(|row| vec![name_of(row), json!(expected_square(row, &label, decimals))])
            .collect(),
    ));

    // The variance components and the gage evaluation: the measuring system's, with its terms, then
    // the process's, with its terms when there are several.
    let several = own.iter().filter(|row| row["process"] == json!(true)).count() > 1;
    let mut rows: Vec<(Value, &Value)> = Vec::new();
    for row in components {
        let source = row["source"].as_str()?;
        let of_process = source == "part";
        let sole = of_process && !several && value["historicalUsed"] != json!(true);
        let name = match source {
            "gage" => p("gageTotalRR"),
            "repeatability" => p("gageRepeatability"),
            "reproducibility" => p("gageReproducibility"),
            "part" if sole => {
                json!(own.iter().find(|row| row["process"] == json!(true)).map(|row| label(&row["term"])).unwrap_or_default())
            }
            "part" => p("gageBarPart"),
            _ => p("gageTotal"),
        };
        rows.push((name, row));
        if source == "reproducibility" || (of_process && several) {
            rows.extend(
                own.iter().filter(|term| (term["process"] == json!(true)) == of_process).map(|term| (json!(label(&term["term"])), term)),
            );
        }
    }
    tables.push(table(
        p("gageComponents"),
        &[(p("anovaSource"), "text"), (p("gageVarComp"), "sig6"), (p("gageContribution"), "fixed2")],
        rows.iter().map(|(name, row)| vec![name.clone(), row["variance"].clone(), row["contribution"].clone()]).collect(),
    ));
    let tolerance = components.first().is_some_and(|row| !row["tolerancePercent"].is_null());
    let mut columns = vec![
        (p("anovaSource"), "text"),
        (p("gageStdDev"), "sig6"),
        (m("gageStudyVar", &[("k", num("number", &json!(multiplier)))]), "sig6"),
        (p("gageStudyPercent"), "fixed2"),
    ];
    if tolerance {
        columns.push((p("gageTolerancePercent"), "fixed2"));
    }
    tables.push(table(
        p("gageEvaluation"),
        &columns,
        rows.iter()
            .map(|(name, row)| {
                let mut cells = vec![name.clone(), row["stdev"].clone(), row["study"].clone(), row["studyPercent"].clone()];
                if tolerance {
                    cells.push(row["tolerancePercent"].clone());
                }
                cells
            })
            .collect(),
    ));
    // The mean at each level of every factor but the parts, whose means are drawn.
    let level_means: Vec<Vec<Value>> = value["means"]
        .as_array()?
        .iter()
        .filter_map(|each| Some((each["factor"].as_u64()? as usize, each)))
        .filter(|(f, _)| *f > 0)
        .flat_map(|(f, each)| {
            let inside: Vec<usize> = indices(&meta["above"][f]).into_iter().chain([f]).collect();
            let of = |key: &str| each[key].as_array().cloned().unwrap_or_default();
            let (name, meta) = (json!(names[f]), &meta);
            let rows = of("levels").into_iter().zip(of("counts")).zip(of("means"));
            rows.map(|((levels, n), mean)| vec![name.clone(), json!(level_label(meta, &[f], &inside, &indices(&levels))), n, mean])
                .collect::<Vec<_>>()
        })
        .collect();
    if !level_means.is_empty() {
        let head = [(p("fitFactor"), "text"), (p("anovaLevel"), "text"), (p("gageRunN"), "count"), (p("gageRunMean"), "stat")];
        tables.push(table(p("gageXMeans"), &head, level_means));
    }
    for row in own.iter().filter(|row| row["fixed"] == json!(false) && row["estimate"].as_f64().is_some_and(|v| v < 0.0)) {
        readings.push(m("gageXNegative", &[("term", json!(label(&row["term"]))), ("value", num("sig6", &row["estimate"]))]));
    }
    let fixed: Vec<String> = own.iter().filter(|row| row["fixed"] == json!(true)).map(|row| label(&row["term"])).collect();
    if !fixed.is_empty() {
        readings.push(m("gageXFixedNote", &[("terms", texts(fixed))]));
    }
    match value["ndc"].as_u64() {
        Some(ndc) => readings.push(m("gageNdc", &[("ndc", json!(ndc.to_string()))])),
        None => readings.push(p("gageNoGageError")),
    }
    if tolerance && meta["lower"].is_null() != meta["upper"].is_null() {
        readings.push(m("gageOneLimit", &[("mean", num("stat", &value["mean"]))]));
    }
    if let Some(h) = meta["historical"].as_f64() {
        let used = value["historicalUsed"] == json!(true);
        readings.push(m(if used { "gageHistoricalUsed" } else { "gageHistoricalSmall" }, &[("h", num("sig6", &json!(h)))]));
        let hidden: Vec<String> = kept
            .iter()
            .filter(|t| terms.get(**t).is_some_and(|term| term.iter().all(|f| process.contains(f))))
            .map(|t| label(&json!(t)))
            .collect();
        if used && hidden.len() > 1 {
            readings.push(m("gageXHistoricalTerms", &[("terms", texts(hidden))]));
        }
    }
    readings.push(p("gageGuidelines"));

    // The charts: the components of variation, the R and Xbar charts by operator, and the means.
    let wanted = ["gage", "repeatability", "reproducibility", "part"];
    let picked: Vec<&Value> = wanted.iter().filter_map(|source| components.iter().find(|row| row["source"] == *source)).collect();
    let bar = |name: &str, key: &str| json!({ "name": p(name), "values": picked.iter().map(|row| row[key].clone()).collect::<Vec<_>>() });
    let mut series = vec![bar("gageContribution", "contribution"), bar("gageStudyPercent", "studyPercent")];
    if tolerance {
        series.push(bar("gageTolerancePercent", "tolerancePercent"));
    }
    let categories: Vec<Value> = picked
        .iter()
        .map(|row| {
            p(match row["source"].as_str().unwrap_or_default() {
                "gage" => "gageBarGage",
                "repeatability" => "gageBarRepeat",
                "reproducibility" => "gageBarReprod",
                _ => "gageBarPart",
            })
        })
        .collect();
    let bars = json!({ "title": p("gageComponentsTitle"), "yTitle": p("gagePercent"), "categories": categories, "series": series });
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let operator = meta["operator"].as_str();
    let mut charts = Vec::new();
    let drawn = &value["charts"];
    let inside = indices(&drawn["partInside"]);
    let part_name = |levels: &Value| level_label(&meta, &[0], &inside, &indices(levels));
    if let Some(parts) = drawn["parts"].as_array() {
        let labels: Vec<String> = parts
            .iter()
            .enumerate()
            .flat_map(|(j, mine)| mine.as_array().into_iter().flatten().map(move |i| (j, i)))
            .map(|(j, i)| match operator {
                Some(_) => format!("{} · {}", level_names[1].get(j).cloned().unwrap_or_default(), part_name(i)),
                None => part_name(i),
            })
            .collect();
        let flat = |key: &str| -> Option<Vec<Value>> {
            Some(drawn[key].as_array()?.iter().filter_map(Value::as_array).flatten().cloned().collect())
        };
        let (ranges, means) = (flat("ranges")?, flat("means")?);
        let width = labels.len();
        if ranges.len() != width || means.len() != width {
            return None;
        }
        let by = p(if operator.is_some() { "gageOperatorPartAxis" } else { "gagePartAxis" });
        charts.push(json!({
            "title": p("gageRChartTitle"),
            "xTitle": by,
            "yTitle": p("gageRange"),
            "labels": labels,
            "points": ranges,
            "center": drawn["rBar"],
            "lower": vec![drawn["rLower"].clone(); width],
            "upper": vec![drawn["rUpper"].clone(); width],
            "key": p("gageRKey"),
            "lines": control_lines("gageRBar"),
        }));
        charts.push(json!({
            "title": p("gageXChartTitle"),
            "xTitle": by,
            "yTitle": m("gageMeanOf", &[("name", measurement.clone())]),
            "labels": labels,
            "points": means,
            "center": drawn["grand"],
            "lower": vec![drawn["xLower"].clone(); width],
            "upper": vec![drawn["xUpper"].clone(); width],
            "key": p("gageXKey"),
            "lines": control_lines("gageXBar"),
        }));
        let others: Vec<String> = (1..names.len())
            .filter(|&f| !(f == 1 && operator.is_some()) && !process.contains(&f) && level_names[f].len() > 1)
            .map(|f| names[f].to_owned())
            .collect();
        if !others.is_empty() {
            readings.push(m("gageXRangeNote", &[("terms", texts(others))]));
        }
    } else {
        readings.push(p("gageXNoCharts"));
    }
    let mut panels: Vec<Value> = value["means"]
        .as_array()?
        .iter()
        .take(MOST_PANELS)
        .filter_map(|each| {
            let f = each["factor"].as_u64()? as usize;
            let above = indices(&meta["above"][f]);
            let inside: Vec<usize> = above.iter().copied().chain([f]).collect();
            let labels: Vec<String> =
                each["levels"].as_array()?.iter().map(|levels| level_label(&meta, &[f], &inside, &indices(levels))).collect();
            Some(json!({
                "title": m("gageByName", &[("name", json!(names[f]))]),
                "xTitle": m("anomName", &[("name", json!(names[f]))]),
                "labels": labels,
                "series": [{ "name": null, "values": each["means"] }],
            }))
        })
        .collect();
    if let (Some(operator), true) = (operator, drawn["crossed"] == json!(true)) {
        let labels: Vec<String> = drawn["parts"][0].as_array()?.iter().map(part_name).collect();
        let series: Vec<Value> =
            level_names[1].iter().zip(drawn["means"].as_array()?).map(|(name, values)| json!({ "name": name, "values": values })).collect();
        panels.push(json!({
            "title": m("gageBy", &[("a", json!(names[0])), ("b", json!(operator))]),
            "xTitle": m("anomName", &[("name", json!(names[0]))]),
            "labels": labels,
            "series": series,
        }));
    }
    let plot = json!({
        "title": m("gageMeansTitle", &[("name", measurement.clone())]),
        "yTitle": m("gageMeanOf", &[("name", measurement)]),
        "reference": value["mean"],
        "panels": panels,
    });
    let (plain, details) = crate::views::plain::gage_expanded::expanded_story(&meta, &value);
    let words = [
        ("gageRepeatability", "glossaryGageXRepeatability"),
        ("gageReproducibility", "glossaryGageXReproducibility"),
        ("gageXEmsTerm", "glossaryGageXEms"),
        ("gageStudyPercent", "glossaryGageStudy"),
        ("gageTolerancePercent", "glossaryGageTolerance"),
        ("gageNdcTerm", "glossaryGageNdc"),
    ];
    let words: Vec<(&str, &str)> = words.into_iter().filter(|(term, _)| tolerance || *term != "gageTolerancePercent").collect();
    let result = json!({
        "kind": "test",
        "command": "stat.quality.gage.expanded",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "charts": charts,
        "plots": [plot],
        "bars": [bars],
        "readings": readings,
        "glossary": glossary(&words),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
