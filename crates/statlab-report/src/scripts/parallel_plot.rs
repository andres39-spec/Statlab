//! Graph › Advanced plots › Parallel coordinates plot (P10): the Show-code Python (NumPy-free but
//! for SciPy's incomplete beta function), the same data for the engine (statlab-engine's
//! `parallel_plot.rs`), and the reader that turns the engine's output into a "test" result with
//! its chart.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// As the engine's.
pub const FEWEST_AXES: usize = 2;
pub const MOST_AXES: usize = 20;
pub const MOST_GROUPS: usize = 7;
const COMMAND: &str = "graph.advanced.parallel";

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct ParallelSettings {
    /// The axes, left to right.
    pub columns: Vec<usize>,
    /// "range", "z" or "common".
    pub scale: String,
    /// The columns whose axes run upside down.
    pub flipped: Vec<usize>,
    pub group: Option<usize>,
    /// The group drawn last, by name; the last one in order when not given.
    pub top: Option<String>,
}

/// Pearson's r and its test, which the binned scatterplot's Python takes too.
pub(super) const PEARSON: &str = r#"

def pearson(x, y):
    """N, Pearson's r and the two-sided p-value of rho = 0."""
    n = len(x)
    if n < 2:
        return n, nan, nan

    def deviations(data):
        # From the mean, corrected once by their own mean, in units of a power of two near the largest.
        mean = math.fsum(data) / len(data)
        mean += math.fsum(v - mean for v in data) / len(data)
        d = [v - mean for v in data]
        most = max(abs(v) for v in d)
        return [math.ldexp(v, -math.frexp(most)[1]) for v in d] if most > 0 else d

    dx, dy = deviations(x), deviations(y)
    sxx, syy = math.fsum(d * d for d in dx), math.fsum(d * d for d in dy)
    sxy = math.fsum(a * b for a, b in zip(dx, dy))
    if not (sxx > 0 and syy > 0):
        return n, nan, nan
    r = min(max(sxy / math.sqrt(sxx) / math.sqrt(syy), -1.0), 1.0)
    # 1 - r^2, near |r| = 1 from the residuals, which keep its digits.
    if r * r < 0.5:
        rest = (1 - r) * (1 + r)
    else:
        slope = sxy / sxx
        rest = min(max(math.fsum((b - slope * a) ** 2 for a, b in zip(dx, dy)) / syy, 0.0), 1.0)
    if rest == 0:
        return n, math.copysign(1.0, r), (0.0 if n >= 3 else nan)
    if n < 3:
        return n, r, nan
    a = (n - 2) / 2
    return n, r, float(special.betainc(a, 0.5, rest) if rest <= 0.5 else special.betaincc(0.5, a, r * r))
"#;

const CODE: &str = r#"

MOST_LINES = 2000  # the most rows drawn, evenly spread over the data


def apart_by_luck(n, k):
    """min(1, 2 / C(n, k)): the chance that k of n values in a random order are the k smallest or largest."""
    k = min(k, n - k)
    chance = 2.0
    for i in range(1, k + 1):
        chance *= i / (n - k + i)
        if chance == 0:
            break
    return min(chance, 1.0)


# The rows with a value on some axis (and a group, when there are groups).
missing = lambda v: math.isnan(v)
filled = [i for i in range(max(map(len, columns))) if any(i < len(c) and not missing(c[i]) for c in columns)]
grouped = lambda i: groups is None or (i < len(groups) and groups[i] is not None)
rows = [i for i in filled if grouped(i)]
row_group = [0 if groups is None else groups[i] for i in rows]
values = [[c[i] if i < len(c) and not missing(c[i]) else None for i in rows] for c in columns]
have = [[v for v in column if v is not None] for column in values]
if not all(have):
    raise ValueError("Each column needs at least one number.")

centres = []
for data in have:
    mean = math.fsum(data) / len(data)
    correction = math.fsum(v - mean for v in data) / len(data)
    ss = math.fsum(((v - mean) - correction) ** 2 for v in data)
    centres.append((mean, correction, math.sqrt(ss / (len(data) - 1)) if len(data) > 1 else nan))


def z(k, v):
    mean, correction, sd = centres[k]
    return ((v - mean) - correction) / sd if sd > 0 else 0.0


# Each axis's two ends, before any flip.
if scale == "range":
    ends = [(min(data), max(data)) for data in have]
elif scale == "z":
    every = [z(k, v) for k, data in enumerate(have) for v in data]
    ends = [(min(every), max(every))] * len(have)
else:
    ends = [(min(map(min, have)), max(map(max, have)))] * len(have)


def place(k, v):
    """A value's height on axis k, 0 at the bottom and 1 at the top."""
    low, high = ends[k]
    v = z(k, v) if scale == "z" else v
    at = 0.5 if low == high else min(max((v - low) / (high - low), 0.0), 1.0)
    return 1 - at if flipped[k] else at


axes = []
for k, data in enumerate(have):
    bottom, top_end = ends[k]
    mean, correction, sd = centres[k]
    if scale == "z":
        spread = sd if sd > 0 else 0.0
        bottom, top_end = mean + bottom * spread, mean + top_end * spread
    if flipped[k]:
        bottom, top_end = top_end, bottom
    axes.append({"N": len(data), "missing": len(rows) - len(data), "min": min(data), "max": max(data),
                 "mean": mean + correction, "sd": sd, "bottom": bottom, "top": top_end})
    print(f"{names[k]}: N {len(data)}, {min(data):.6g} to {max(data):.6g}, mean {mean + correction:.6g}, SD {sd:.6g}")

pairs = []
for k in range(len(have) - 1):
    both = [(a, b) for a, b in zip(values[k], values[k + 1]) if a is not None and b is not None]
    n, r, p = pearson([a for a, _ in both], [b for _, b in both])
    pairs.append({"N": n, "r": r, "shown": -r if flipped[k] != flipped[k + 1] else r, "p": p})
    print(f"{names[k]} and {names[k + 1]}: N {n}, r {r:.6g}, P-value {p:.6g}")

drawn = range(len(rows)) if len(rows) <= MOST_LINES else [j * len(rows) // MOST_LINES for j in range(MOST_LINES)]
lines = [{"row": rows[j] + 1, "group": row_group[j],
          "at": [None if column[j] is None else place(k, column[j]) for k, column in enumerate(values)]} for j in drawn]

# The group drawn on top against the rest, axis by axis.
comparison = None
if groups is not None and len(labels) > 1:
    compared = []
    for k, column in enumerate(values):
        mine = [v for v, g in zip(column, row_group) if v is not None and g == top]
        rest = sorted(v for v, g in zip(column, row_group) if v is not None and g != top)
        both = bool(mine) and bool(rest)
        apart = both and (min(mine) > max(rest) or max(mine) < min(rest))
        halves = sum(bisect.bisect_left(rest, v) + bisect.bisect_right(rest, v) for v in mine)
        compared.append({
            "topN": len(mine), "restN": len(rest),
            "topMin": min(mine, default=None), "topMax": max(mine, default=None),
            "restMin": min(rest, default=None), "restMax": max(rest, default=None),
            "share": halves / (2 * len(mine) * len(rest)) if both else None, "apart": apart,
            "chance": apart_by_luck(len(mine) + len(rest), len(mine)) if both else None,
        })
        if both:
            print(f"{names[k]}: {labels[top]} {min(mine):.6g} to {max(mine):.6g}, the rest {rest[0]:.6g} to {rest[-1]:.6g}"
                  f"{', apart' if apart else ''}")
    comparison = {"group": top, "axes": compared, "luck": min(sum(c["chance"] or 0.0 for c in compared), 1.0)}

complete = sum(all(column[j] is not None for column in values) for j in range(len(rows)))
result = {
    "rows": len(rows), "complete": complete, "partial": len(rows) - complete, "ungrouped": len(filled) - len(rows),
    "groupRows": [row_group.count(g) for g in range(len(labels) if groups is not None else 1)],
    "axes": axes, "pairs": pairs, "lines": lines, "comparison": comparison,
}
"#;

/// The run of a parallel coordinates plot: its Python, its meta and the engine's input.
pub fn parallel_plot_script(
    worksheet: &Worksheet,
    settings: &ParallelSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let count = settings.columns.len();
    if !(FEWEST_AXES..=MOST_AXES).contains(&count) {
        return Err(format!("Choose from {FEWEST_AXES} to {MOST_AXES} columns."));
    }
    if (1..count).any(|k| settings.columns[..k].contains(&settings.columns[k])) {
        return Err("Choose each column once.".to_owned());
    }
    let names: Vec<String> = settings.columns.iter().map(|&c| variable_name(worksheet, c)).collect();
    let flipped: Vec<bool> = settings.columns.iter().map(|c| settings.flipped.contains(c)).collect();
    let groups = group_index(worksheet, settings.group, regional, natural);
    let mut top = None;
    if let Some(groups) = &groups {
        if groups.labels.is_empty() {
            return Err(format!("{} has no values.", groups.name));
        }
        if groups.labels.len() > MOST_GROUPS {
            return Err(format!("{} has {} different values: at most {MOST_GROUPS} can be colored.", groups.name, groups.labels.len()));
        }
        top = match settings.top.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
            None => Some(groups.labels.len() - 1),
            Some(name) => {
                Some(groups.labels.iter().position(|label| label.trim() == name).ok_or_else(|| format!("{} has no {name}.", groups.name))?)
            }
        };
    }
    let mut code = String::from(
        "# Parallel coordinates plot, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport bisect\nimport math\n\nfrom scipy import special\n\nnan = float(\"nan\")\n\n# The columns, left to right (nan marks a missing value).\n",
    );
    code.push_str(&format!("names = {}\ncolumns = [\n", json_texts(&names)));
    for &column in &settings.columns {
        code.push_str(&format!("[\n{}\n],\n", python_values(values_of(worksheet, column))));
    }
    code.push_str("]\n");
    let truth = |v: bool| if v { "True" } else { "False" };
    code.push_str(&format!(
        "flipped = [{}]  # the axes that run upside down\nscale = \"{}\"  # each axis its own range, z-scores or one common scale\n",
        flipped.iter().map(|v| truth(*v)).collect::<Vec<_>>().join(", "),
        settings.scale
    ));
    match &groups {
        Some(groups) => {
            let of: Vec<String> = groups.of.iter().map(|g| g.map_or("None".to_owned(), |g| g.to_string())).collect();
            code.push_str(&format!(
                "# Each row's group ({}), by its place among the labels (None: no group), and the group drawn on top.\nlabels = {}\ngroups = [{}]\ntop = {}\n",
                json_texts(std::slice::from_ref(&groups.name)),
                json_texts(&groups.labels),
                of.join(", "),
                top.unwrap_or(0)
            ));
        }
        None => code.push_str("groups, labels, top = None, [], None  # no groups\n"),
    }
    code.push_str(PEARSON);
    code.push_str(CODE);
    let input = json!({
        "axes": settings.columns.iter().zip(&flipped).map(|(&column, flipped)| json!({
            "values": engine_values(values_of(worksheet, column)),
            "flipped": flipped,
        })).collect::<Vec<_>>(),
        "scale": settings.scale,
        "groups": groups.as_ref().map(|groups| groups.of.clone()),
        "groupCount": groups.as_ref().map_or(0, |groups| groups.labels.len()),
        "top": top,
    });
    let meta = json!({
        "names": names,
        "flipped": flipped,
        "scale": settings.scale,
        "group": groups.as_ref().map(|groups| groups.name.clone()),
        "labels": groups.as_ref().map_or(Vec::new(), |groups| groups.labels.clone()),
        "decimals": data_decimals(settings.columns.iter().flat_map(|&column| values_of(worksheet, column))),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &Value) -> Value {
    m("anomName", &[("name", text.clone())])
}

/// What the lines between two axes show, beyond what luck gives when `pairs` pairs are looked at.
pub(crate) fn pattern(pair: &Value, pairs: usize) -> Option<bool> {
    let (shown, p) = (pair["shown"].as_f64()?, pair["p"].as_f64()?);
    (p < 0.05 / pairs as f64).then_some(shown > 0.0)
}

fn range(low: &Value, high: &Value) -> Value {
    json!([low, high])
}

/// A parallel coordinates plot's result, from the engine's output and the builder's meta.
pub fn read_parallel_plot(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let names = meta["names"].as_array()?;
    let axes = value["axes"].as_array()?;
    let pairs = value["pairs"].as_array()?;
    let labels = meta["labels"].as_array()?;
    if axes.len() != names.len() || pairs.len() + 1 != names.len() {
        return None;
    }
    let mut tables = vec![table(
        p("paxAxesCaption"),
        &[
            (p("paxColumn"), "text"),
            (p("testN"), "count"),
            (p("paxMissing"), "count"),
            (p("paxMinimum"), "sig6"),
            (p("paxMaximum"), "sig6"),
            (p("paxMean"), "stat"),
            (p("paxSd"), "stat"),
            (p("paxBottom"), "sig6"),
            (p("paxTop"), "sig6"),
        ],
        axes.iter()
            .zip(names)
            .map(|(axis, name)| {
                let mut row = vec![name.clone()];
                row.extend(["N", "missing", "min", "max", "mean", "sd", "bottom", "top"].iter().map(|key| axis[*key].clone()));
                row
            })
            .collect(),
    )];
    tables.push(table(
        p("paxPairsCaption"),
        &[(p("paxNeighbours"), "text"), (p("testN"), "count"), (p("paxR"), "fixed3"), (p("paxP"), "p"), (p("paxLinesShow"), "text")],
        pairs
            .iter()
            .enumerate()
            .map(|(k, pair)| {
                vec![
                    m("paxBetween", &[("a", names[k].clone()), ("b", names[k + 1].clone())]),
                    pair["N"].clone(),
                    pair["r"].clone(),
                    pair["p"].clone(),
                    p(match pattern(pair, pairs.len()) {
                        Some(true) => "paxParallel",
                        Some(false) => "paxCrossing",
                        None => "paxNoPattern",
                    }),
                ]
            })
            .collect(),
    ));
    let group_rows = value["groupRows"].as_array()?;
    let comparison = value["comparison"].as_object();
    let top = comparison.and_then(|c| c["group"].as_u64()).map(|g| g as usize);
    if !labels.is_empty() {
        tables.push(table(
            p("paxGroupsCaption"),
            &[(name(&meta["group"]), "text"), (p("paxRows"), "count")],
            labels.iter().zip(group_rows).map(|(label, rows)| vec![label.clone(), rows.clone()]).collect(),
        ));
    }
    let (rows, partial, ungrouped) = (value["rows"].as_u64()?, value["partial"].as_u64()?, value["ungrouped"].as_u64()?);
    let count = |n: u64| json!(n.to_string());
    let mut readings = vec![m("paxReadRows", &[("rows", count(rows)), ("axes", json!(names.len().to_string()))])];
    if partial > 0 {
        readings.push(m("paxReadPartial", &[("count", count(partial))]));
    }
    if ungrouped > 0 {
        readings.push(m("paxReadUngrouped", &[("count", count(ungrouped)), ("group", meta["group"].clone())]));
    }
    let lines = value["lines"].as_array()?;
    if (lines.len() as u64) < rows {
        readings.push(m("paxReadSampled", &[("count", json!(lines.len().to_string()))]));
    }
    for (k, pair) in pairs.iter().enumerate() {
        let Some(parallel) = pattern(pair, pairs.len()) else { continue };
        readings.push(m(
            if parallel { "paxReadParallel" } else { "paxReadCrossing" },
            &[("a", names[k].clone()), ("b", names[k + 1].clone()), ("r", num("fixed3", &pair["r"]))],
        ));
    }
    if let (Some(comparison), Some(top)) = (comparison, top) {
        let label = labels.get(top)?;
        let compared = comparison["axes"].as_array()?;
        tables.push(table(
            m("paxComparisonCaption", &[("top", label.clone())]),
            &[
                (p("paxColumn"), "text"),
                (name(label), "interval:sig6"),
                (p("paxRest"), "interval:sig6"),
                (p("paxApart"), "text"),
                (m("paxShare", &[("top", label.clone())]), "fixed3"),
            ],
            compared
                .iter()
                .zip(names)
                .map(|(axis, name)| {
                    vec![
                        name.clone(),
                        range(&axis["topMin"], &axis["topMax"]),
                        range(&axis["restMin"], &axis["restMax"]),
                        p(if axis["apart"].as_bool() == Some(true) { "paxYes" } else { "paxNo" }),
                        axis["share"].clone(),
                    ]
                })
                .collect(),
        ));
        let apart = compared.iter().filter(|axis| axis["apart"].as_bool() == Some(true)).count();
        readings.push(m(
            if apart > 0 { "paxReadApart" } else { "paxReadNoneApart" },
            &[
                ("top", label.clone()),
                ("apart", json!(apart.to_string())),
                ("axes", json!(names.len().to_string())),
                ("luck", num("sig3", &comparison["luck"])),
            ],
        ));
    }

    // The ends of z-scored axes are worked out, so a few digits do; places to a hundred-thousandth
    // of an axis keep a project's file small.
    let shown = |v: &Value| match v.as_f64() {
        Some(v) if meta["scale"] == "z" => json!(statlab_data::js::number(&statlab_data::js::to_precision(v, 4))),
        _ => v.clone(),
    };
    let chart = json!({
        "title": match &meta["group"] {
            Value::String(group) => m("paxTitleBy", &[("axes", json!(names.len().to_string())), ("group", json!(group))]),
            _ => m("paxTitle", &[("axes", json!(names.len().to_string()))]),
        },
        "axes": axes.iter().zip(names).map(|(axis, name)| json!({
            "name": name, "bottom": shown(&axis["bottom"]), "top": shown(&axis["top"]),
        })).collect::<Vec<_>>(),
        "groupTitle": meta["group"].as_str().unwrap_or(""),
        "groups": labels,
        "top": top,
        "lines": lines.iter().map(|line| json!({
            "row": line["row"],
            "group": line["group"],
            "at": line["at"].as_array().map_or(Vec::new(), |at| at.iter().map(|v| v.as_f64().map(|v| (v * 1e5).round() / 1e5)).collect::<Vec<_>>()),
        })).collect::<Vec<_>>(),
        "key": match (top, meta["scale"].as_str()) {
            (Some(top), _) => m("paxKeyGroups", &[("top", labels.get(top)?.clone())]),
            (None, _) => p("paxKey"),
        },
    });
    let mut terms = vec![("paxParallelTerm", "glossaryPaxParallel"), ("testCorrelation", "glossaryTestCorrelation")];
    if top.is_some() {
        terms.push(("paxApartTerm", "glossaryPaxApart"));
    }
    if meta["scale"] == "z" {
        terms.push(("paxZTerm", "glossaryPaxZ"));
    }
    let (plain, details) = crate::views::plain::parallel_plot::parallel_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": COMMAND,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "parallels": [chart],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
