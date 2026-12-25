//! Graph › Advanced plots › Binned scatterplot (P10): the Show-code Python that counts the points
//! as the Rust engine does (statlab-engine's `binned_scatter.rs`), the same data for the engine,
//! and the reader that turns the engine's output into a "test" result with its chart.

use serde_json::{Value, json};
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::parallel_plot::PEARSON;
use super::{Built, PythonScript, json_texts, values_of};

/// The most bins along an axis, as the engine's.
pub const MOST_BINS: f64 = 100.0;
/// The widest and the tallest grid whose counts are also given as a table.
const TABLE_COLUMNS: u64 = 8;
const TABLE_ROWS: u64 = 15;
/// How many of the fullest bins the table names.
const FULLEST: usize = 5;
const COMMAND: &str = "graph.advanced.binned-scatterplot";

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct BinnedSettings {
    pub y: usize,
    pub x: usize,
    /// "rectangles" or "hexagons".
    pub shape: String,
    /// "auto", "count" or "width".
    pub rule: String,
    pub x_bins: Option<f64>,
    pub y_bins: Option<f64>,
    pub x_width: Option<f64>,
    pub y_width: Option<f64>,
    pub x_start: Option<f64>,
    pub y_start: Option<f64>,
    /// The mean of Y in each X bin with its standard error.
    pub means: bool,
    /// "linear" or "log": the color scale.
    pub scale: String,
}

const CODE: &str = r#"

MOST_BINS = 100
NEAR = 1e-9  # a value this close to an edge, in widths, is on it


def snap(q):
    """The bin of a value q widths from the first edge."""
    r = math.floor(q + 0.5)
    return r if abs(q - r) <= NEAR else math.floor(q)


def snap_wide(q):
    """The same for a large q, where a double's own rounding passes a billionth."""
    r = math.floor(q + 0.5)
    return r if abs(q - r) <= max(NEAR, 4 * 2.0**-52 * abs(q)) else math.floor(q)


def spread(data):
    """The mean and the standard deviation, from deviations corrected once by their own mean."""
    mean = math.fsum(data) / len(data)
    d = [v - mean for v in data]
    left = math.fsum(d) / len(d)
    top = max(abs(v) for v in d)
    k = math.frexp(top)[1] if top > 0 else 0
    ss = math.fsum(math.ldexp(v - left, -k) ** 2 for v in d)
    return mean + left, math.ldexp(math.sqrt(ss / (len(data) - 1)), k) if len(data) > 1 else nan


def automatic(low, high, sd, n):
    """Scott's width for two variables, 3.5 s n^(-1/4), rounded down to 1, 2, 2.5 or 5 times a power
    of 10, and up again while there would be too many bins; the edges at multiples of it."""
    target = 3.5 * sd * n**-0.25
    at = math.floor(math.log10(target)) - 1
    steps = [(c10, e) for e in range(at, at + 40) for c10 in (10, 20, 25, 50)]
    round_step = lambda k, step: float(f"{k * step[0]}e{step[1] - 1}")
    first = max(i for i, step in enumerate(steps) if round_step(1, step) <= target)
    for step in steps[first:]:
        width = round_step(1, step)
        start = round_step(snap_wide(low / width), step)
        bins = snap((high - start) / width) + 1
        if 1 <= bins <= MOST_BINS:
            return start, width, bins


def axis(data, bins, width, start):
    """An axis's first edge (for hexagons, its first centre), its bins' width and their number."""
    low, high = min(data), max(data)
    if rule == "auto":
        return automatic(low, high, spread(data)[1], len(data))
    if rule == "count":
        width = (high - low) / bins
        return (low + width / 2 if hexagons else low), width, bins
    anchor = 0.0 if start is None else start
    if abs((low - anchor) / width) > 1e12 or (high - low) / width > MOST_BINS:
        raise ValueError("These widths make more than 100 bins along an axis: give wider ones.")
    start = anchor + width * snap_wide((low - anchor) / width)
    bins = snap((high - start) / width) + 1
    if bins > MOST_BINS:
        raise ValueError("These widths make more than 100 bins along an axis: give wider ones.")
    return start, width, max(bins, 1)


length = max(len(x), len(y))
cell = lambda column, i: column[i] if i < len(column) else nan
pairs = [(cell(x, i), cell(y, i)) for i in range(length)]
missing = sum(math.isnan(a) != math.isnan(b) for a, b in pairs)
pairs = [(a + 0.0, b + 0.0) for a, b in pairs if not math.isnan(a) and not math.isnan(b)]
xs, ys = [a for a, _ in pairs], [b for _, b in pairs]
n = len(pairs)
if n < 2:
    raise ValueError("Give at least 2 rows with both X and Y.")
if min(xs) == max(xs) or min(ys) == max(ys):
    raise ValueError("X and Y each need at least two different values.")
x_start, x_width, x_bins = axis(xs, *x_axis)
y_start, y_width, y_bins = axis(ys, *y_axis)


def nearest(u, v):
    """The hexagon of a point u widths and v heights from the first centre: the nearest centre by
    du^2 + 3/4 dv^2, every second row of centres half a width along; a tie goes up."""
    best = None
    for j in (math.floor(v), math.floor(v) + 1):
        if rule == "count":
            j = min(max(j, 0), y_bins - 1)
        off = 0.5 if j % 2 == 1 else 0.0
        i = snap(u - off + 0.5)
        if rule == "count":
            i = min(i, x_bins - 1)
        d = (u - off - i) * (u - off - i) + 0.75 * (v - j) * (v - j)
        if best is None or d <= best[0] + NEAR:
            best = (d, j, i)
    return best[1:]


counts = Counter()
for a, b in pairs:
    u, v = (a - x_start) / x_width, (b - y_start) / y_width
    if hexagons:
        counts[nearest(u, v)] += 1
    else:
        i, j = snap(u), snap(v)
        counts[(min(j, y_bins - 1), min(i, x_bins - 1)) if rule == "count" else (j, i)] += 1
cells = []
for (j, i), count in sorted(counts.items()):
    across = 0.5 if not hexagons or j % 2 == 1 else 0.0
    cells.append({"i": i, "j": j, "x": x_start + (i + across) * x_width,
                  "y": y_start + (j if hexagons else j + 0.5) * y_width, "count": count})
order = sorted(counts.values(), reverse=True)
half = held = 0
while 2 * held < n:
    held += order[half]
    half += 1

# The mean of Y in each strip of X, with its standard error s/sqrt(n).
columns = []
if means:
    left = x_start - x_width / 2 if hexagons else x_start
    strips = {}
    for a, b in pairs:
        strips.setdefault(min(max(snap((a - left) / x_width), 0), x_bins - 1 if rule == "count" else x_bins), []).append(b)
    for c in sorted(strips):
        mean, sd = spread(strips[c])
        columns.append({"from": left + c * x_width, "to": left + (c + 1) * x_width, "N": len(strips[c]), "mean": mean,
                        "se": sd / math.sqrt(len(strips[c]))})

# The points' own correlation and least-squares line, not the bins'.
_, r, p = pearson(xs, ys)
mx, my = spread(xs)[0], spread(ys)[0]
dx, dy = [a - mx for a in xs], [b - my for b in ys]
slope = math.fsum(a * b for a, b in zip(dx, dy)) / math.fsum(a * a for a in dx)
sse = math.fsum((b - slope * a) ** 2 for a, b in zip(dx, dy))
result = {
    "N": n, "missing": missing, "xStart": x_start, "yStart": y_start, "xWidth": x_width, "yWidth": y_width,
    "xBins": x_bins, "yBins": y_bins, "cells": cells, "fullest": order[0], "half": half, "singles": order.count(1),
    "columns": columns, "r": r, "p": p, "slope": slope, "intercept": my - slope * mx,
    "s": math.sqrt(sse / (n - 2)) if n > 2 else nan,
}
print(f"{n} points in {len(cells)} of {x_bins} by {y_bins} bins, {x_width:.6g} by {y_width:.6g}; half of them in {half} bins")
for c in sorted(cells, key=lambda c: (-c["count"], c["j"], c["i"]))[:5]:
    print(f"  around X = {c['x']:.6g}, Y = {c['y']:.6g}: {c['count']}")
for c in columns:
    print(f"  X from {c['from']:.6g} to {c['to']:.6g}: N {c['N']}, mean of Y {c['mean']:.6g}, SE {c['se']:.6g}")
print(f"r {r:.6g}, P-value {p:.6g}; Y = {result['intercept']:.6g} + {slope:.6g} X, S {result['s']:.6g}")
"#;

/// A bin count of the settings, a whole number.
fn bins(value: Option<f64>) -> Result<Option<u64>, String> {
    match value {
        None => Ok(None),
        Some(v) if v.fract() == 0.0 && (1.0..=MOST_BINS).contains(&v) => Ok(Some(v as u64)),
        Some(_) => Err("Give from 1 to 100 bins along each axis.".to_owned()),
    }
}

/// The run of a binned scatterplot: its Python, its meta and the engine's input.
pub fn binned_scatter_script(worksheet: &Worksheet, settings: &BinnedSettings) -> Result<Built, String> {
    if settings.x == settings.y {
        return Err("Choose two different columns for Y and X.".to_owned());
    }
    let (x_bins, y_bins) = (bins(settings.x_bins)?, bins(settings.y_bins)?);
    if settings.rule == "count" && (x_bins.is_none() || y_bins.is_none()) {
        return Err("Give from 1 to 100 bins along each axis.".to_owned());
    }
    let positive = |v: Option<f64>| v.is_some_and(|v| v > 0.0 && v.is_finite());
    if settings.rule == "width" && !(positive(settings.x_width) && positive(settings.y_width)) {
        return Err("Each bin width must be a number above 0.".to_owned());
    }
    let names: Vec<String> = [settings.x, settings.y].iter().map(|&c| variable_name(worksheet, c)).collect();
    let (x, y) = (values_of(worksheet, settings.x), values_of(worksheet, settings.y));
    let python = |v: Option<f64>| v.map_or("None".to_owned(), |v| format!("{:?}", v));
    let whole = |v: Option<u64>| v.map_or("None".to_owned(), |v| v.to_string());
    let mut code = String::from(
        "# Binned scatterplot, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\nfrom collections import Counter\n\nfrom scipy import special\n\nnan = float(\"nan\")\n",
    );
    code.push_str(&format!(
        "\nhexagons = {}  # hexagonal bins rather than rectangles\nrule = \"{}\"  # the bins: automatic, by their number or by their width\n# Each axis's number of bins, their width and an edge (for hexagons, a centre), as the rule needs.\nx_axis = ({}, {}, {})\ny_axis = ({}, {}, {})\nmeans = {}  # the mean of Y in each strip of X\n",
        if settings.shape == "hexagons" { "True" } else { "False" },
        settings.rule,
        whole(x_bins),
        python(settings.x_width),
        python(settings.x_start),
        whole(y_bins),
        python(settings.y_width),
        python(settings.y_start),
        if settings.means { "True" } else { "False" },
    ));
    for ((variable, name), column) in ["x", "y"].iter().zip(&names).zip([x, y]) {
        code.push_str(&format!(
            "\n# {} (nan marks a missing value).\n{variable} = [\n{}\n]\n",
            json_texts(std::slice::from_ref(name)),
            python_values(column)
        ));
    }
    code.push_str(PEARSON);
    code.push_str(CODE);
    let input = json!({
        "x": engine_values(x),
        "y": engine_values(y),
        "shape": settings.shape,
        "rule": settings.rule,
        "xBins": x_bins,
        "yBins": y_bins,
        "xWidth": settings.x_width,
        "yWidth": settings.y_width,
        "xStart": settings.x_start,
        "yStart": settings.y_start,
        "means": settings.means,
    });
    let meta = json!({
        "x": names[0],
        "y": names[1],
        "shape": settings.shape,
        "rule": settings.rule,
        "scale": settings.scale,
        "means": settings.means,
        "decimals": data_decimals(y),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &Value) -> Value {
    m("anomName", &[("name", text.clone())])
}

/// The fullest bins, the most first; the lowest and leftmost first where several tie.
pub(crate) fn fullest(cells: &[Value]) -> Vec<&Value> {
    let count = |c: &Value| c["count"].as_u64().unwrap_or(0);
    let mut order: Vec<&Value> = cells.iter().collect();
    order.sort_by_key(|c| std::cmp::Reverse(count(c)));
    order.truncate(FULLEST);
    order
}

/// A bin's edges along X and Y.
pub(crate) fn edges(value: &Value, cell: &Value) -> Option<[f64; 4]> {
    let f = |v: &Value| v.as_f64();
    let (x, y, w, h) = (f(&cell["x"])?, f(&cell["y"])?, f(&value["xWidth"])? / 2.0, f(&value["yWidth"])? / 2.0);
    Some([x - w, x + w, y - h, y + h])
}

/// A binned scatterplot's result, from the engine's output and the builder's meta.
pub fn read_binned_scatter(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let (x, y) = (json!(meta["x"].as_str()?), json!(meta["y"].as_str()?));
    let hexagons = meta["shape"] == "hexagons";
    let cells = value["cells"].as_array()?;
    let n = value["N"].as_u64()?;
    let (x_bins, y_bins) = (value["xBins"].as_u64()?, value["yBins"].as_u64()?);
    let (x_width, y_width) = (value["xWidth"].as_f64()?, value["yWidth"].as_f64()?);
    let (x_start, y_start) = (value["xStart"].as_f64()?, value["yStart"].as_f64()?);
    let share = |count: &Value| count.as_f64().map(|c| c / n as f64);

    let mut tables = vec![table(
        p("bspBinsCaption"),
        &[
            (p("testN"), "count"),
            (m("bspWidthOf", &[("name", x.clone())]), "sig6"),
            (m(if hexagons { "bspRowsOf" } else { "bspWidthOf" }, &[("name", y.clone())]), "sig6"),
            (p("bspHolding"), "count"),
            (p("bspHalf"), "count"),
            (p("bspSingles"), "count"),
        ],
        vec![vec![json!(n), json!(x_width), json!(y_width), json!(cells.len()), value["half"].clone(), value["singles"].clone()]],
    )];
    let top = fullest(cells);
    tables.push(if hexagons {
        table(
            p("bspFullestCaption"),
            &[
                (m("bspCentreOf", &[("name", x.clone())]), "sig6"),
                (m("bspCentreOf", &[("name", y.clone())]), "sig6"),
                (p("bspCount"), "count"),
                (p("bspShare"), "fixed1"),
            ],
            top.iter()
                .map(|c| vec![c["x"].clone(), c["y"].clone(), c["count"].clone(), json!(share(&c["count"]).map(|s| 100.0 * s))])
                .collect(),
        )
    } else {
        table(
            p("bspFullestCaption"),
            &[(name(&x), "interval:sig6"), (name(&y), "interval:sig6"), (p("bspCount"), "count"), (p("bspShare"), "fixed1")],
            top.iter()
                .map(|c| {
                    let [a, b, low, high] = edges(&value, c).unwrap_or([f64::NAN; 4]);
                    vec![json!([a, b]), json!([low, high]), c["count"].clone(), json!(share(&c["count"]).map(|s| 100.0 * s))]
                })
                .collect(),
        )
    });
    if !hexagons && x_bins <= TABLE_COLUMNS && y_bins <= TABLE_ROWS {
        // Every count, Y rising up the table as on the plot.
        let edge = |start: f64, width: f64, k: u64| {
            m(
                "bspRange",
                &[("from", num("sig6", &json!(start + k as f64 * width))), ("to", num("sig6", &json!(start + (k + 1) as f64 * width)))],
            )
        };
        let mut head = vec![(m("bspCorner", &[("x", x.clone()), ("y", y.clone())]), "text")];
        head.extend((0..x_bins).map(|i| (edge(x_start, x_width, i), "count")));
        let count = |i: u64, j: u64| {
            cells.iter().find(|c| c["i"].as_u64() == Some(i) && c["j"].as_u64() == Some(j)).map_or(0, |c| c["count"].as_u64().unwrap_or(0))
        };
        let mut rows: Vec<Vec<Value>> = (0..y_bins)
            .rev()
            .map(|j| {
                let mut row = vec![edge(y_start, y_width, j)];
                row.extend((0..x_bins).map(|i| json!(count(i, j))));
                row
            })
            .collect();
        let mut total = vec![p("bspTotal")];
        total.extend((0..x_bins).map(|i| json!((0..y_bins).map(|j| count(i, j)).sum::<u64>())));
        rows.push(total);
        tables.push(table(p("bspCountsCaption"), &head, rows));
    }
    let columns = value["columns"].as_array()?;
    if !columns.is_empty() {
        tables.push(table(
            m("bspMeansCaption", &[("x", x.clone()), ("y", y.clone())]),
            &[(name(&x), "interval:sig6"), (p("testN"), "count"), (p("bspMean"), "sig4"), (p("bspSe"), "sig4")],
            columns.iter().map(|c| vec![json!([c["from"], c["to"]]), c["N"].clone(), c["mean"].clone(), c["se"].clone()]).collect(),
        ));
    }
    tables.push(table(
        p("bspLineCaption"),
        &[(p("testCorrelation"), "fixed3"), (p("bspP"), "p"), (p("bspSlope"), "sig4"), (p("bspIntercept"), "sig4"), (p("bspS"), "sig4")],
        vec![["r", "p", "slope", "intercept", "s"].iter().map(|key| value[*key].clone()).collect()],
    ));

    let mut readings = vec![
        m(
            "bspReadBins",
            &[("n", json!(n.to_string())), ("bins", json!(cells.len().to_string())), ("half", json!(value["half"].as_u64()?.to_string()))],
        ),
        m("bspReadLine", &[("x", x.clone()), ("y", y.clone()), ("r", num("fixed3", &value["r"])), ("slope", num("sig4", &value["slope"]))]),
    ];
    if let Some(missing) = value["missing"].as_u64().filter(|count| *count > 0) {
        readings.push(m("bspReadMissing", &[("x", x.clone()), ("y", y.clone()), ("count", json!(missing.to_string()))]));
    }
    let log = meta["scale"] == "log";
    let chart = json!({
        "title": m("bspTitle", &[("x", x.clone()), ("y", y.clone())]),
        "xTitle": name(&x),
        "yTitle": name(&y),
        "keyTitle": p("bspKeyTitle"),
        "hexagons": hexagons,
        "log": log,
        "xWidth": x_width,
        "yWidth": y_width,
        "cells": cells.iter().map(|c| json!([c["x"], c["y"], c["count"]])).collect::<Vec<_>>(),
        "line": [value["intercept"], value["slope"]],
        "means": columns.iter().map(|c| {
            let middle = c["from"].as_f64().zip(c["to"].as_f64()).map(|(a, b)| a + (b - a) / 2.0);
            json!([middle, c["mean"], c["se"]])
        }).collect::<Vec<_>>(),
        "key": p(match (log, columns.is_empty()) {
            (false, true) => "bspKey",
            (true, true) => "bspKeyLog",
            (false, false) => "bspKeyMeans",
            (true, false) => "bspKeyLogMeans",
        }),
    });
    let mut terms = vec![("bspBinTerm", "glossaryBspBin"), ("testCorrelation", "glossaryTestCorrelation")];
    if log {
        terms.push(("bspLogTerm", "glossaryBspLog"));
    }
    if !columns.is_empty() {
        terms.push(("bspSeTerm", "glossaryBspSe"));
    }
    let (plain, details) = crate::views::plain::binned_scatter::binned_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": COMMAND,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "binned": [chart],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
