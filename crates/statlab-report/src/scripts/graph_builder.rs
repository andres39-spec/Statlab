//! Graph › Graph builder (P10): the columns in their roles read from the worksheet, the Show-code
//! Python behind the picture, step for step as the Rust engine takes them (statlab-engine's
//! `graph_builder.rs`), the same data for the engine, and the reader that turns the engine's
//! output into a "test" result with its picture (`panels`, drawn by `charts/panels.rs`).

use serde_json::{Value, json};
use statlab_data::format::display_value;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Value as Cell, Worksheet};

use super::basic_tests::{engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, describe_code, python_values, variable_name};
use super::graphs::{GroupIndex, group_index};
use super::heatmap::statistic_name;
use super::python_parts::{BINS_CODE, BOX_CODE, MOMENTS_CODE};
use super::{Built, Natural, PythonScript, json_text, json_texts, py_bool, values_of};
use crate::charts::axes::nice_ticks;

/// The rows a result's table of groups shows.
const MOST_ROWS: usize = 300;

/// The rows a filter keeps: those with one of some levels of a column, or a number in a range.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub column: usize,
    pub levels: Option<Vec<String>>,
    pub low: Option<f64>,
    pub high: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraphBuilderSettings {
    /// "histogram", "dotplot", "boxplot", "individual", "interval", "bar", "scatter", "series",
    /// "means" or "map".
    pub kind: String,
    pub ys: Vec<usize>,
    pub x: Option<usize>,
    pub color: Option<usize>,
    pub panel: Option<usize>,
    pub size: Option<usize>,
    pub statistic: String,
    /// Several Y columns on the same axes, a color each.
    pub overlay: bool,
    pub connect: bool,
    pub means: bool,
    pub fit: bool,
    pub shared: bool,
    pub filter: Option<Filter>,
    pub title: String,
}

/// A value as the filter names it: a number in its shortest form, or the text itself.
pub fn level_text(value: &Cell) -> String {
    match value {
        Cell::Number(x) => js::number_to_string(*x),
        Cell::Text(text) => text.clone(),
    }
}

/// The worksheet's rows the filter keeps, of the first `length`.
fn kept_rows(worksheet: &Worksheet, filter: Option<&Filter>, length: usize, regional: Regional) -> Result<Vec<usize>, String> {
    let Some(filter) = filter else { return Ok((0..length).collect()) };
    let column = worksheet.columns.get(filter.column).ok_or_else(|| "The command needs its columns.".to_owned())?;
    let kept: Vec<usize> = (0..length)
        .filter(|&k| {
            let Some(value) = column.values.get(k).and_then(Option::as_ref) else { return false };
            match &filter.levels {
                Some(levels) => {
                    let (plain, shown) = (level_text(value), display_value(&Some(value.clone()), column.kind, regional));
                    levels.iter().any(|level| *level == plain || *level == shown)
                }
                None => match value {
                    Cell::Number(x) => filter.low.is_none_or(|low| *x >= low) && filter.high.is_none_or(|high| *x <= high),
                    Cell::Text(_) => false,
                },
            }
        })
        .collect();
    if kept.is_empty() { Err("The filter leaves no rows to draw.".to_owned()) } else { Ok(kept) }
}

/// The columns of a picture, filtered, and several Y columns on the same axes laid end to end.
struct Data {
    ys: Vec<(String, Vec<CellValue>, usize)>,
    x: Option<GroupIndex>,
    across: Option<Vec<CellValue>>,
    color: Option<GroupIndex>,
    panel: Option<GroupIndex>,
    size: Option<Vec<CellValue>>,
    span: usize,
    meta: Value,
}

fn gather(worksheet: &Worksheet, settings: &GraphBuilderSettings, regional: Regional, natural: Natural) -> Result<Data, String> {
    let used: Vec<usize> =
        settings.ys.iter().copied().chain([settings.x, settings.color, settings.panel, settings.size].into_iter().flatten()).collect();
    if used.iter().any(|&column| column >= worksheet.columns.len()) || used.is_empty() {
        return Err("The command needs its columns.".to_owned());
    }
    let length = used.iter().map(|&column| values_of(worksheet, column).len()).max().unwrap_or(0);
    let rows = kept_rows(worksheet, settings.filter.as_ref(), length, regional)?;
    let overlay = settings.overlay && settings.ys.len() > 1 && settings.color.is_none();
    let times = if overlay { settings.ys.len() } else { 1 };
    fn again<T: Clone>(values: Vec<T>, times: usize) -> Vec<T> {
        if times == 1 { values } else { values.iter().cycle().take(values.len() * times).cloned().collect() }
    }
    let pick = |column: usize| -> Vec<CellValue> {
        let values = values_of(worksheet, column);
        rows.iter().map(|&k| values.get(k).cloned().flatten()).collect()
    };
    let factor = |column: Option<usize>| {
        group_index(worksheet, column, regional, natural)
            .map(|index| GroupIndex { of: again(rows.iter().map(|&k| index.of.get(k).copied().flatten()).collect(), times), ..index })
    };
    let scatter = settings.kind == "scatter";
    let series = settings.kind == "series";
    let names: Vec<String> = settings.ys.iter().map(|&column| variable_name(worksheet, column)).collect();
    let decimals = |column: usize| data_decimals(values_of(worksheet, column));
    let ys: Vec<(String, Vec<CellValue>, usize)> = if overlay {
        let all = settings.ys.iter().flat_map(|&column| pick(column)).collect();
        vec![(names.join(", "), all, settings.ys.iter().map(|&column| decimals(column)).max().unwrap_or(0))]
    } else {
        settings.ys.iter().zip(&names).map(|(&column, name)| (name.clone(), pick(column), decimals(column))).collect()
    };
    let color = if overlay {
        Some(GroupIndex {
            name: String::new(),
            labels: names.clone(),
            of: (0..names.len()).flat_map(|at| rows.iter().map(move |_| Some(at))).collect(),
        })
    } else {
        factor(settings.color)
    };
    let x = if scatter || series { None } else { factor(settings.x) };
    let across = settings.x.filter(|_| scatter).map(|column| again(pick(column), times));
    let panel = factor(settings.panel);
    let size = settings.size.filter(|_| scatter).map(|column| again(pick(column), times));
    // A series' axis counts the rows, or shows a column's values at round places.
    let ticks = settings.x.filter(|_| series).map(|column| {
        let kind = worksheet.columns[column].kind;
        let shown = pick(column);
        nice_ticks(1.0, rows.len() as f64, 6.0, true)
            .ticks
            .into_iter()
            .filter(|at| *at >= 1.0 && *at <= rows.len() as f64)
            .map(|at| match &shown[at as usize - 1] {
                None => json!([at, "*"]),
                value => json!([at, display_value(value, kind, regional)]),
            })
            .collect::<Vec<_>>()
    });
    let name = |column: Option<usize>| column.map(|column| variable_name(worksheet, column));
    let labels = |index: &Option<GroupIndex>| index.as_ref().map(|index| json!({ "name": index.name, "labels": index.labels }));
    let meta = json!({
        "kind": settings.kind,
        "statistic": settings.statistic,
        "names": ys.iter().map(|(name, _, _)| name).collect::<Vec<_>>(),
        "decimals": ys.iter().map(|(_, _, decimals)| decimals).collect::<Vec<_>>(),
        "overlay": overlay,
        "x": labels(&x),
        "across": across.as_ref().map(|_| json!({
            "name": name(settings.x),
            "decimals": settings.x.map(&decimals),
        })),
        "along": name(settings.x.filter(|_| series)),
        "color": labels(&color),
        "panel": labels(&panel),
        "size": name(settings.size.filter(|_| scatter)),
        "connect": settings.connect,
        "means": settings.means,
        "fit": settings.fit,
        "shared": settings.shared,
        "title": settings.title.trim(),
        "ticks": ticks,
        "length": rows.len(),
        "filter": settings.filter.as_ref().map(|filter| {
            let kind = worksheet.columns[filter.column].kind;
            let shown = |value: Option<f64>| value.map(|x| display_value(&Some(Cell::Number(x)), kind, regional));
            json!({
                "name": variable_name(worksheet, filter.column),
                "levels": filter.levels,
                "low": shown(filter.low),
                "high": shown(filter.high),
                "out": length - rows.len(),
            })
        }),
    });
    Ok(Data { ys, x, across, color, panel, size, span: rows.len(), meta })
}

fn input_of(data: &Data, settings: &GraphBuilderSettings) -> Value {
    let factor = |index: &Option<GroupIndex>| index.as_ref().map(super::tables::engine_factor);
    json!({
        "kind": settings.kind,
        "ys": data.ys.iter().map(|(_, values, _)| engine_values(values)).collect::<Vec<_>>(),
        "decimals": data.ys.iter().map(|(_, _, decimals)| decimals).collect::<Vec<_>>(),
        "x": factor(&data.x),
        "across": data.across.as_ref().map(|values| engine_values(values)),
        "color": factor(&data.color),
        "panel": factor(&data.panel),
        "size": data.size.as_ref().map(|values| engine_values(values)),
        "statistic": settings.statistic,
        "shared": settings.shared,
        "span": data.span,
    })
}

/// The engine's input and the reader's meta alone, for the live picture, which needs no Python.
pub fn graph_builder_preview(
    worksheet: &Worksheet,
    settings: &GraphBuilderSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let data = gather(worksheet, settings, regional, natural)?;
    let input = input_of(&data, settings);
    Ok(Built { script: PythonScript { code: String::new(), packages: Vec::new() }, meta: data.meta, input })
}

// ---- Show code -----------------------------------------------------------------------------------

/// From one function's `def` to another's in a script's text, for the parts scripts share.
fn part(code: &'static str, from: &str, to: &str) -> &'static str {
    let start = code.find(from).unwrap_or(0);
    let end = code[start..].find(to).map_or(code.len(), |at| start + at);
    code[start..end].trim_end()
}

const ROWS: &str = r#"

def at(of, k):
    return of[k] if k < len(of) else None


def number(values, k):
    return values[k] if k < len(values) and not math.isnan(values[k]) else None


# The rows used have a level of X, the color and the panel, and a number for X and the size of a scatterplot.
factors = [of for of in (x, color, panel) if of is not None]
length = max([len(of) for of in factors] + [len(values) for values in ys + [v for v in (across,) if v is not None]])
used, missing = [], 0
for k in range(length):
    if all(at(of, k) is not None for of in factors) and all(v is None or number(v, k) is not None for v in (across, size)):
        used.append(k)
    elif any(number(values, k) is not None for values in ys) or (not ys and any(at(of, k) is not None for of in factors)):
        missing += 1
if not used:
    raise ValueError("No row has a value for every column chosen.")
levels_in = lambda of: [] if of is None else sorted({of[k] for k in used})
x_used, colors_used, panels_used = levels_in(x), levels_in(color), levels_in(panel)
if len(x_used) > 50 or len(colors_used) > most_colors:
    raise ValueError(f"This graph takes at most 50 values of X and {most_colors} colors.")
# A picture holds at most 24 panels, a Y column and a level of the panel column each.
room = 24 // max(1, len(ys))
panels_used, over = panels_used[:room], panels_used[room:]
if panel is not None:
    used = [k for k in used if panel[k] in panels_used]
if len(used) * len(ys) > most_values:
    raise ValueError(f"This graph takes at most {most_values} values.")

held = [
    [
        (a, c, rows)
        for a in x_used or [None]
        for c in colors_used or [None]
        if (rows := [k for k in used if (a is None or x[k] == a) and (c is None or color[k] == c) and (p is None or panel[k] == p)])
    ]
    for p in panels_used or [None]
]
pick = lambda y, rows: [nan if not ys or number(ys[y], k) is None else ys[y][k] for k in rows]
clean = lambda values: np.array([v for v in values if not math.isnan(v)], dtype=float)
finite = lambda v: None if v is None or not math.isfinite(v) else float(v)
"#;

const PANELS: &str = r#"

panels = []
for y in range(max(1, len(ys))):
    together = prepare(y, held) if shared else None
    for p, groups in zip(panels_used or [None], held):
        scale = together if shared else prepare(y, [groups])
        out = {"y": y, "panel": p, **scale, "groups": []}
        for a, c, rows in groups:
            values = pick(y, rows)
            found = describe(values)
            group = {} if a is None else {"x": a}
            if c is not None:
                group["color"] = c
            group |= {
                "N": found["N"] if ys else len(rows), "missing": found["N*"] if ys else 0,
                "mean": finite(found["Mean"]), "median": finite(found["Median"]), "stdev": finite(found["StDev"]),
            }
            group |= marks(y, rows, values, found, scale)
            out["groups"].append({k: v for k, v in group.items() if v is not None or k in ("mean", "median", "stdev")})
        panels.append(out)
"#;

/// What every panel of a Y column shares when no scale of its own needs working out.
const NO_SCALE: &str = r#"

def prepare(y, held):
    return {}
"#;

const HISTOGRAM: &str = r#"

def prepare(y, held):
    """The bars every group of these panels is counted in."""
    data = np.sort(clean([v for groups in held for _, _, rows in groups for v in pick(y, rows)]))
    return {"edges": histogram(data, resolution(y))["edges"]}


def marks(y, rows, values, found, scale):
    edges = np.array(scale["edges"])
    if edges.size < 2:
        return {"counts": []}
    index = np.clip(np.searchsorted(edges, clean(values), side="right") - 1, 0, edges.size - 2)
    return {"counts": np.bincount(index, minlength=edges.size - 1)}
"#;

const DOTPLOT: &str = r#"

def prepare(y, held):
    """The width every group of these panels stacks in."""
    return {"width": interval_width(clean([v for groups in held for _, _, rows in groups for v in pick(y, rows)]), resolution(y))}


def marks(y, rows, values, found, scale):
    return stacks(np.sort(clean(values)), scale["width"])
"#;

const BOXPLOT: &str = r#"

def one_a_step(data, steps=400):
    """The first value in each of 400 equal steps, so thousands of outliers are drawn once each step."""
    if len(data) <= steps or data[-1] <= data[0]:
        return data
    return list({math.floor((v - data[0]) / (data[-1] - data[0]) * steps): v for v in reversed(data)}.values())[::-1]


def marks(y, rows, values, found, scale):
    if not found["N"]:
        return {}
    whiskers = box(np.sort(clean(values)), found["Q1"], found["Q3"])
    return {"q1": found["Q1"], "q3": found["Q3"], "low": whiskers["low"], "high": whiskers["high"], "values": one_a_step(whiskers["outliers"])}
"#;

const INDIVIDUAL: &str = r#"

def marks(y, rows, values, found, scale):
    return {"values": np.sort(clean(values))}
"#;

const INTERVAL: &str = r#"

def marks(y, rows, values, found, scale):
    """The 95% confidence interval of the mean, x̄ ± t·s/√n."""
    n = found["N"]
    if n < 2:
        return {}
    half = special.stdtrit(n - 1, 0.975) * found["StDev"] / math.sqrt(n)
    return {"low": found["Mean"] - half, "high": found["Mean"] + half}
"#;

const SUMMARY: &str = r#"

def marks(y, rows, values, found, scale):
    n = found["N"] if ys else len(rows)
    every = {
        "count": n, "mean": found["Mean"], "median": found["Median"], "sum": math.fsum(clean(values)) if n else nan,
        "stdev": found["StDev"], "minimum": found["Minimum"], "maximum": found["Maximum"],
    }
    return {"value": finite(every[statistic])}
"#;

const MAP_BREAKS: &str = r#"
for y in range(max(1, len(ys))):
    mine = [panel for panel in panels if panel["y"] == y]
    cells = lambda some: [group["value"] for panel in some for group in panel["groups"] if "value" in group]
    for panel_ in mine:
        ends = cells(mine if shared else [panel_])
        panel_["breaks"] = sequential_breaks(min(ends), max(ends)) if ends else []
"#;

const SCATTER: &str = r#"

def marks(y, rows, values, found, scale):
    points = [[across[k], ys[y][k]] + ([size[k]] if size is not None else []) for k, v in zip(rows, values) if not math.isnan(v)]
    at_x, at_y = np.array([p[0] for p in points]), np.array([p[1] for p in points])
    fit = line_fit(at_x, at_y)
    line = None
    if not math.isnan(fit["Slope"]):
        line = {"intercept": fit["Intercept"], "slope": fit["Slope"], "r": finite(fit["r"]), "from": at_x.min(), "to": at_x.max()}
    return {"points": points, "line": line}
"#;

const THIN: &str = r#"
# Points that fall on one another are drawn once: past 5000 of them, the first in each cell of the
# finest of these grids that leaves few enough.
count = lambda: sum(len(group["points"]) for panel in panels for group in panel["groups"])
thinned = None
if count() > 5000:
    everything = count()
    axis = lambda some, i: [point[i] for panel in some for group in panel["groups"] for point in group["points"]]
    ends = {}
    for i, panel_ in enumerate(panels):
        same = [q for q in panels if q["y"] == panel_["y"] and (shared or q["panel"] == panel_["panel"])]
        for j, values in enumerate((axis(panels if shared else same, 0), axis(same, 1))):
            ends[i, j] = (min(values, default=0), max(values, default=0))
    step = lambda v, low, high, cells: math.floor((v - low) / (high - low) * cells) if high > low else 0
    for cells in (400, 300, 200, 150, 100, 70, 50):
        kept = []
        for i, panel_ in enumerate(panels):
            for group in panel_["groups"]:
                first = {}
                for point in group["points"]:
                    first.setdefault((step(point[0], *ends[i, 0], cells), step(point[1], *ends[i, 1], cells)), point)
                kept.append(list(first.values()))
        if sum(map(len, kept)) <= 5000:
            break
    for group, points in zip([group for panel_ in panels for group in panel_["groups"]], kept):
        group["points"] = points
    thinned = [everything, count()]
"#;

const SERIES: &str = r#"
lines = sum(map(len, held)) * len(ys)
stretches = max(50, 5000 // 4 // lines)


def marks(y, rows, values, found, scale):
    """Each row's place and value; of a long series, the first, lowest, highest and last value of each stretch of rows."""
    points = [[k % span + 1, finite(v)] for k, v in zip(rows, values)]
    if len(points) <= 4 * stretches:
        return {"points": points}
    kept = []
    for s in range(stretches):
        part = points[s * len(points) // stretches:(s + 1) * len(points) // stretches]
        some = [point for point in part if point[1] is not None]
        if some:
            four = [some[0], min(some, key=lambda p: p[1]), max(some, key=lambda p: p[1]), some[-1]]
            kept += sorted({point[0]: point for point in four}.values())
        else:
            kept += part[:1]
    return {"points": kept}
"#;

const ENDS: &str = r#"

def ends(level_values):
    """The levels with the highest and the lowest value, the first of those alike."""
    if not level_values:
        return {}
    pair = lambda level: {"level": level, "value": float(level_values[level])}
    return {"high": pair(max(level_values, key=level_values.get)), "low": pair(min(level_values, key=level_values.get))}
"#;

const MEANS_CHECK: &str = r#"

def upper_f(f, df1, df2):
    """The chance of a larger F, from the side that keeps its digits: near 0 one end, far out the other."""
    if f < 1:
        return 1 - special.betainc(df1 / 2, df2 / 2, df1 * f / (df2 + df1 * f))
    return special.betainc(df2 / 2, df1 / 2, df2 / (df2 + df1 * f))


def departures(data):
    """Each value less the mean, both from the first value, so values a billion off keep their digits."""
    from_first = data - data[0]
    return from_first - math.fsum(from_first) / data.size


def means_check(y, of, factor, levels):
    """Welch's analysis of variance of the levels with two values or more."""
    split = {level: clean([number(ys[y], k) if number(ys[y], k) is not None else nan for k in used if factor[k] == level]) for level in levels}
    split = {level: data for level, data in split.items() if data.size > 1}
    means = {level: describe(data)["Mean"] for level, data in split.items()}
    check = {"y": y, "of": of, "statistic": None, "DF": [], "p": None, **ends(means)}
    k = len(split)
    if k < 2 or any(data.min() == data.max() for data in split.values()):
        return check
    base = next(iter(means.values()))
    # Each level's mean less the first one's, exactly, so nothing cancels.
    offsets = [math.fsum(list(data) + [-base] * data.size) / data.size for data in split.values()]
    spread = [math.fsum(departures(data) ** 2) / (data.size - 1) for data in split.values()]
    w = [data.size / s2 for data, s2 in zip(split.values(), spread)]
    whole = math.fsum(w)
    center = math.fsum(wi * o for wi, o in zip(w, offsets)) / whole
    between = math.fsum(wi * (o - center) ** 2 for wi, o in zip(w, offsets)) / (k - 1)
    share = math.fsum((1 - wi / whole) ** 2 / (data.size - 1) for wi, data in zip(w, split.values()))
    f, df = between / (1 + 2 * (k - 2) * share / (k * k - 1)), (k * k - 1) / (3 * share)
    p = upper_f(f, k - 1, df)
    return check | {"statistic": f, "DF": [k - 1, df], "p": p}
"#;

const LINE_CHECK: &str = r#"

def line_check(y):
    """Whether Y changes with X inside the groups: one slope, each group about its own means."""
    dx, dy, n, groups = [], [], 0, 0
    for _, _, rows in [group for panel_ in held for group in panel_]:
        rows = [k for k in rows if number(ys[y], k) is not None]
        if len(rows) > 1:
            at_x, at_y = np.array([across[k] for k in rows], dtype=float), np.array([ys[y][k] for k in rows], dtype=float)
            dx += list(departures(at_x))
            dy += list(departures(at_y))
            n, groups = n + len(rows), groups + 1
    products = lambda a, b: math.fsum(u * v for u, v in zip(a, b))
    sxx, sxy, syy = products(dx, dx), products(dx, dy), products(dy, dy)
    check = {"y": y, "of": "line", "statistic": None, "DF": [], "p": None, "groups": groups}
    df = n - groups - 1
    if df < 1 or not sxx > 0 or not syy > 0:
        return check
    r = min(1.0, max(-1.0, sxy / math.sqrt(sxx * syy)))
    rest = (1 - r) * (1 + r)
    t = r * math.sqrt(df / rest) if rest else None
    p = upper_f(t * t, 1, df) if rest else 0.0
    return check | {"r": r, "statistic": t, "DF": [df], "p": p}
"#;

const VALUE_CHECKS: &str = r#"
checks = []
for y in range(len(ys)):
    for of, factor, levels in (("x", x, x_used), ("color", color, colors_used), ("panel", panel, panels_used)):
        if len(levels) > 1:
            checks.append(means_check(y, of, factor, levels))
"#;

const SCATTER_CHECKS: &str = r#"
checks = []
for y in range(len(ys)):
    checks.append(line_check(y))
    for of, factor, levels in (("color", color, colors_used), ("panel", panel, panels_used)):
        if len(levels) > 1:
            checks.append(means_check(y, of, factor, levels))
"#;

const COUNT_CHECKS: &str = r#"
counted = lambda a=None, c=None: sum(
    group["N"] for out in panels if out["y"] == 0 for group in out["groups"]
    if (a is None or group.get("x") == a) and (c is None or group.get("color") == c)
)
total, checks = counted(), []


def chi_square(of, terms, df, tops):
    """Σ(O − E)²/E, only where every expected count is 5 or more."""
    told = all(expected >= 5 for _, expected in terms)
    x2 = math.fsum((o - e) ** 2 / e for o, e in terms) if told else None
    p = special.gammaincc(df / 2, x2 / 2) if told else None
    checks.append({"y": None, "of": of, "statistic": x2, "DF": [df], "p": p, **ends(tops)})


if len(x_used) > 1 and len(colors_used) > 1:
    chi_square("linked", [(counted(a, c), counted(a) * counted(None, c) / total) for a in x_used for c in colors_used],
               (len(x_used) - 1) * (len(colors_used) - 1), {})
elif len(x_used) > 1:
    chi_square("even", [(counted(a), total / len(x_used)) for a in x_used], len(x_used) - 1, {a: counted(a) for a in x_used})
"#;

const RESULT: &str = r#"
result = {
    "N": len(used), "missing": missing, "x": x_used, "color": colors_used, "panel": panels_used, "over": over,
    "panels": panels, "thinned": thinned, "checks": checks,
}
for out in panels:
    name = y_names[out["y"]] if y_names else "Rows"
    print(name if out["panel"] is None else f"{name}, {panel_name} {panel_levels[out['panel']]}")
    for group in out["groups"]:
        place = [str(levels[group[key]]) for key, levels in (("x", x_levels), ("color", color_levels)) if key in group]
        numbers = "".join(("*" if group[s] is None else f"{group[s]:.6g}").rjust(12) for s in ("mean", "median", "stdev"))
        print(f"  {', '.join(place)[:24].ljust(24)} N {group['N']:<8d}{numbers}")
for check in checks:
    print(check["of"], "p =", check["p"])
"#;

const DRAW: &str = r#"
try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    wide = min(4, len(panels))
    fig, axes = plt.subplots(math.ceil(len(panels) / wide), wide, squeeze=False, sharex=shared, sharey=shared and len(ys) < 2)
    for ax, out in zip(axes.flat, panels):
        for group in out["groups"]:
            c = group.get("color", 0)
            draw(ax, group.get("x", 0) + (c - (len(color_levels) - 1) / 2) * 0.8 / max(1, len(color_levels)), group, out, f"C{c}")
        ax.set_title(y_names[out["y"]] if y_names else "Count")
    plt.show()
"#;

/// How each kind is drawn with matplotlib, in a line or two.
fn draw_code(kind: &str) -> &'static str {
    match kind {
        "histogram" => "    ax.stairs(group[\"counts\"], out[\"edges\"], color=color, fill=len(out[\"groups\"]) == 1)",
        "dotplot" => {
            "    for center, count in zip(group[\"centers\"], group[\"counts\"]):\n        ax.plot([center] * count, place + 0.05 * np.arange(1, count + 1), \"o\", color=color)"
        }
        "boxplot" => {
            "    if \"q1\" in group:\n        stats = {\"med\": group[\"median\"], \"q1\": group[\"q1\"], \"q3\": group[\"q3\"], \"whislo\": group[\"low\"], \"whishi\": group[\"high\"], \"fliers\": group[\"values\"]}\n        ax.bxp([stats], positions=[place])"
        }
        "individual" => "    ax.plot([place] * len(group[\"values\"]), group[\"values\"], \"o\", color=color)",
        "interval" => {
            "    if \"low\" in group:\n        ax.errorbar([place], [group[\"mean\"]], yerr=[[group[\"mean\"] - group[\"low\"]], [group[\"high\"] - group[\"mean\"]]], fmt=\"o\", capsize=6, color=color)"
        }
        "bar" => "    ax.bar(place, group.get(\"value\", 0), width=0.7 / max(1, len(color_levels)), color=color)",
        "means" => "    ax.plot(group[\"x\"], group.get(\"value\", nan), \"o\", color=color)",
        "map" => "    ax.scatter(group[\"x\"], group[\"color\"], c=[group.get(\"value\", nan)], marker=\"s\", s=400)",
        "scatter" => "    ax.plot([p[0] for p in group[\"points\"]], [p[1] for p in group[\"points\"]], \"o\", color=color)",
        _ => "    ax.plot([p[0] for p in group[\"points\"]], [nan if p[1] is None else p[1] for p in group[\"points\"]], color=color)",
    }
}

fn python(data: &Data, settings: &GraphBuilderSettings) -> (String, Vec<&'static str>) {
    let kind = settings.kind.as_str();
    let summary = matches!(kind, "bar" | "means" | "map");
    let counted = summary && settings.statistic == "count";
    let checked = counted || !(kind == "series" || (summary && settings.statistic != "mean"));
    let scipy = checked || kind == "interval";
    let mut code = format!(
        "# Graph builder, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and NumPy{}; with matplotlib installed, it also draws the graph.\nimport math\n\nimport numpy as np\n{}\nnan = float(\"nan\")\n\n",
        if scipy { " (SciPy for the tests' probabilities)" } else { "" },
        if scipy { "from scipy import special\n" } else { "" },
    );
    let lines = |values: &[CellValue]| format!("[\n{}\n    ]", python_values(values));
    code.push_str(&format!(
        "# The Y columns, row by row (nan marks a missing value), and the decimals each is recorded to.\ny_names = {}\nys = [\n{}]\ndecimals = {:?}\n",
        json_texts(&data.ys.iter().map(|(name, _, _)| name.as_str()).collect::<Vec<_>>()),
        data.ys.iter().map(|(_, values, _)| format!("    {},\n", lines(values))).collect::<String>(),
        data.ys.iter().map(|(_, _, decimals)| *decimals).collect::<Vec<_>>(),
    ));
    code.push_str("# Each column of categories: its levels, and each row's by its place among them (None where it has none).\n");
    for (name, index) in [("x", &data.x), ("color", &data.color), ("panel", &data.panel)] {
        let (levels, of) = index.as_ref().map_or(("[]".to_owned(), "None".to_owned()), super::tables::python_factor);
        code.push_str(&format!("{name}_levels = {levels}\n{name} = {of}\n"));
    }
    code.push_str(&format!("panel_name = {}\n", json_text(data.panel.as_ref().map_or("", |index| &index.name))));
    code.push_str("# The numbers across a scatterplot, and its points' sizes.\n");
    for (name, values) in [("across", &data.across), ("size", &data.size)] {
        code.push_str(&match values {
            Some(values) => format!("{name} = [\n{}\n]\n", python_values(values)),
            None => format!("{name} = None\n"),
        });
    }
    let filled = matches!(kind, "histogram" | "dotplot" | "boxplot" | "individual" | "interval" | "bar");
    code.push_str(&format!(
        "statistic = {}\nshared = {}\nspan = {}\nmost_colors = {}\nmost_values = {}\n\n\n",
        json_text(&settings.statistic),
        py_bool(settings.shared),
        data.span,
        match kind {
            "map" => 50,
            _ if filled => 7,
            _ => 28,
        },
        if kind == "individual" {
            "5000"
        } else if data.size.is_some() {
            "2000"
        } else {
            "math.inf"
        },
    ));
    code.push_str(describe_code());
    let mut functions: Vec<&str> = Vec::new();
    match kind {
        "histogram" => functions.push(BINS_CODE),
        "dotplot" => functions.push(part(super::spread_graphs::DOTPLOT_CODE, "def interval_width", "def clean")),
        "boxplot" => functions.push(BOX_CODE),
        "scatter" => functions.extend([MOMENTS_CODE, super::relation_graphs::LINE_CODE]),
        "map" => functions.push(part(super::heatmap::CODE, "def steps", "def diverging_breaks")),
        _ => {}
    }
    for function in functions {
        code.push_str("\n\n");
        code.push_str(function.trim_end());
        code.push('\n');
    }
    code.push_str(ROWS);
    if matches!(kind, "histogram" | "dotplot") {
        code.push_str("resolution = lambda y: 1 if decimals[y] == 0 else 1 / 10 ** decimals[y]\n");
    } else {
        code.push_str(NO_SCALE);
    }
    code.push_str(match kind {
        "histogram" => HISTOGRAM,
        "dotplot" => DOTPLOT,
        "boxplot" => BOXPLOT,
        "individual" => INDIVIDUAL,
        "interval" => INTERVAL,
        "scatter" => SCATTER,
        "series" => SERIES,
        _ => SUMMARY,
    });
    code.push_str(PANELS);
    if kind == "map" {
        code.push_str(MAP_BREAKS);
    }
    code.push_str(if kind == "scatter" { THIN } else { "thinned = None\n" });
    if checked {
        code.push_str(ENDS);
    }
    if counted {
        code.push_str(COUNT_CHECKS);
    } else if checked {
        code.push_str(MEANS_CHECK);
        if kind == "scatter" {
            code.push_str(LINE_CHECK);
        }
        code.push_str(if kind == "scatter" { SCATTER_CHECKS } else { VALUE_CHECKS });
    } else {
        code.push_str("checks = []\n");
    }
    code.push_str(RESULT);
    code.push_str(&format!("\n\ndef draw(ax, place, group, out, color):\n{}\n\n", draw_code(kind)));
    code.push_str(DRAW);
    (code, if scipy { vec!["numpy", "scipy"] } else { vec!["numpy"] })
}

/// The Graph builder: the Python, the meta and the engine's input.
pub fn graph_builder_script(
    worksheet: &Worksheet,
    settings: &GraphBuilderSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let data = gather(worksheet, settings, regional, natural)?;
    let input = input_of(&data, settings);
    let (code, packages) = python(&data, settings);
    Ok(Built { script: PythonScript { code, packages }, meta: data.meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// The format of a Y column's means: one decimal more than the data.
pub(crate) fn mean_format(meta: &Value, y: usize) -> String {
    format!("fixed{}", (meta["decimals"][y].as_u64().unwrap_or(0) + 1).min(9))
}

/// The format of what a bar, a line or a cell shows.
fn value_format(meta: &Value, y: usize) -> String {
    if !matches!(meta["kind"].as_str(), Some("bar" | "means" | "map")) {
        return mean_format(meta, y);
    }
    match meta["statistic"].as_str() {
        Some("count") => "count".to_owned(),
        Some("mean" | "median" | "stdev") => mean_format(meta, y),
        _ => format!("fixed{}", meta["decimals"][y].as_u64().unwrap_or(0).min(9)),
    }
}

/// Whether the picture is of counts.
pub(crate) fn is_counted(meta: &Value) -> bool {
    matches!(meta["kind"].as_str(), Some("bar" | "means" | "map")) && meta["statistic"] == "count"
}

/// A level of a role by its place: its label.
pub(crate) fn label(meta: &Value, role: &str, level: &Value) -> Option<Value> {
    meta[role]["labels"].get(level.as_u64()? as usize).cloned()
}

/// "Line A", or the bare label where the role is several Y columns on the same axes.
pub(crate) fn named(meta: &Value, role: &str, level: &Value) -> Option<Value> {
    let label = label(meta, role, level)?;
    let name = meta[role]["name"].as_str()?;
    Some(if name.is_empty() { m("testText", &[("text", label)]) } else { m("gbLevel", &[("name", json!(name)), ("level", label)]) })
}

/// The Y column's name, or "Rows" when the picture counts rows.
pub(crate) fn y_name(meta: &Value, y: &Value) -> Value {
    match y.as_u64().and_then(|y| meta["names"].get(y as usize)) {
        Some(name) => m("testText", &[("text", name.clone())]),
        None => p("gbRows"),
    }
}

pub fn read_graph_builder(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let kind = meta["kind"].as_str()?;
    let engine_panels = value["panels"].as_array()?;
    let text = |value: &Value| m("testText", &[("text", value.clone())]);
    let summary = matches!(kind, "bar" | "means" | "map");
    let counted = is_counted(&meta);
    let names = meta["names"].as_array()?;

    // The levels drawn, and each one's place among them.
    let drawn = |role: &str| -> Option<Vec<Value>> {
        if meta[role].is_null() {
            return Some(Vec::new());
        }
        value[role].as_array()?.iter().map(|level| label(&meta, role, level)).collect()
    };
    let (labels, colors) = (drawn("x")?, drawn("color")?);
    let place = |role: &str, level: &Value| value[role].as_array().and_then(|levels| levels.iter().position(|l| l == level));

    // What the vertical axis shows of a Y column.
    let y_title = |y: usize| match names.get(y) {
        Some(name) if summary && !matches!(meta["statistic"].as_str(), Some("mean")) => {
            m("hmStatisticOf", &[("statistic", statistic_name(meta["statistic"].as_str().unwrap_or_default())), ("name", name.clone())])
        }
        Some(name) if summary => m("gbMeanOf", &[("name", name.clone())]),
        Some(name) => text(name),
        None => p("gbCount"),
    };
    let mut panels = Vec::new();
    for panel in engine_panels {
        let y = panel["y"].as_u64()? as usize;
        let level = if panel["panel"].is_null() { None } else { named(&meta, "panel", &panel["panel"]) };
        let title = match (names.len() > 1, level) {
            (true, Some(level)) => Some(m("plainComma", &[("a", text(&names[y])), ("b", level)])),
            (true, None) => Some(text(&names[y])),
            (false, level) => level,
        };
        let groups = panel["groups"]
            .as_array()?
            .iter()
            .map(|group| {
                let mut group = group.as_object()?.clone();
                for role in ["x", "color"] {
                    if let Some(level) = group.get(role).cloned() {
                        group.insert(role.to_owned(), json!(place(role, &level)?));
                    }
                }
                group.remove("missing");
                Some(Value::Object(group))
            })
            .collect::<Option<Vec<_>>>()?;
        let mut out = json!({ "title": title, "yTitle": y_title(y), "y": y, "format": value_format(&meta, y), "groups": groups });
        for key in ["edges", "width", "breaks"] {
            if !panel[key].is_null() {
                out[key] = panel[key].clone();
            }
        }
        panels.push(out);
    }

    // The picture's title: the person's, or what it shows.
    let given = meta["title"].as_str()?;
    let whole_y = match names.len() {
        0 => p("gbCount"),
        1 => y_title(0),
        _ => crate::views::plain::list(names.iter().map(&text).collect()),
    };
    let x_name = [&meta["x"]["name"], &meta["across"]["name"], &meta["along"]].into_iter().find(|name| name.is_string()).cloned();
    let title = if given.is_empty() {
        match (kind, &x_name) {
            ("scatter", Some(x)) => m("gbTitleAgainst", &[("y", whole_y), ("x", x.clone())]),
            ("series", _) => m("gbTitleOrder", &[("y", whole_y)]),
            ("map", Some(x)) => m("hmTitle", &[("what", whole_y), ("rows", meta["color"]["name"].clone()), ("columns", x.clone())]),
            (_, Some(x)) => m("gbTitleBy", &[("y", whole_y), ("x", x.clone())]),
            _ => m("gbTitleOf", &[("y", whole_y)]),
        }
    } else {
        text(&json!(given))
    };
    let color_name = &meta["color"]["name"];
    let picture = json!({
        "kind": kind,
        "title": title,
        "xTitle": match (kind, &x_name) {
            ("series", None) => Some(p("gbOrder")),
            (_, name) => name.as_ref().map(text),
        },
        "colorTitle": color_name.as_str().filter(|name| !name.is_empty()).map(|_| text(color_name)),
        "sizeTitle": meta["size"].as_str().map(|_| text(&meta["size"])),
        "labels": labels,
        "colors": colors,
        "shared": meta["shared"],
        "connect": meta["connect"],
        "means": meta["means"],
        "fit": meta["fit"],
        "ticks": meta["ticks"],
        "length": meta["length"],
        "panels": panels,
        "key": p(match kind {
            "histogram" => "gbKeyHistogram",
            "dotplot" => "gbKeyDotplot",
            "boxplot" => "gbKeyBoxplot",
            "individual" => "gbKeyIndividual",
            "interval" => "gbKeyInterval",
            "bar" => "gbKeyBar",
            "scatter" => "gbKeyScatter",
            "series" => "gbKeySeries",
            "means" => "gbKeyMeans",
            _ => "gbKeyMap",
        }),
    });

    // The table of groups: the panel, the Y column, X and the color in use, then the numbers.
    let mut heads: Vec<(Value, String)> = Vec::new();
    if names.len() > 1 {
        heads.push((p("gbColumnY"), "text".to_owned()));
    }
    let roles: Vec<&str> = ["panel", "x", "color"].into_iter().filter(|role| !meta[*role].is_null()).collect();
    for role in &roles {
        let name = &meta[*role]["name"];
        heads.push((if name == "" { p("gbColumnY") } else { text(name) }, "text".to_owned()));
    }
    heads.push((p("testN"), "count".to_owned()));
    let missing = engine_panels.iter().flat_map(|panel| panel["groups"].as_array()).flatten().any(|group| group["missing"] != 0);
    if missing {
        heads.push((p("tbMissing"), "count".to_owned()));
    }
    // One format for every Y column: its own decimals, or digits enough for all of them.
    let mean = if names.len() == 1 { mean_format(&meta, 0) } else { "sig6".to_owned() };
    if !names.is_empty() {
        heads.extend([("hmMean", &mean), ("hmMedian", &mean), ("tbStdev", &mean)].map(|(key, format)| (p(key), format.clone())));
        if summary && matches!(meta["statistic"].as_str(), Some("sum" | "minimum" | "maximum")) {
            heads.push((
                statistic_name(meta["statistic"].as_str()?),
                if names.len() == 1 { value_format(&meta, 0) } else { "sig6".to_owned() },
            ));
        }
    }
    let mut rows = Vec::new();
    let mut groups_in_all = 0;
    for panel in engine_panels {
        for group in panel["groups"].as_array()? {
            groups_in_all += 1;
            if rows.len() == MOST_ROWS {
                continue;
            }
            let mut row = Vec::new();
            if names.len() > 1 {
                row.push(text(&names[panel["y"].as_u64()? as usize]));
            }
            for role in &roles {
                row.push(text(&label(&meta, role, if *role == "panel" { &panel["panel"] } else { &group[*role] })?));
            }
            row.push(group["N"].clone());
            if missing {
                row.push(group["missing"].clone());
            }
            if !names.is_empty() {
                row.extend(["mean", "median", "stdev"].map(|key| group[key].clone()));
                if heads.len() > row.len() {
                    row.push(group["value"].clone());
                }
            }
            rows.push(row);
        }
    }
    let heads: Vec<(Value, &str)> = heads.iter().map(|(head, format)| (head.clone(), format.as_str())).collect();
    let mut tables = vec![table(p(if roles.is_empty() { "gbCaptionAll" } else { "gbCaption" }), &heads, rows)];
    // The lines fitted to a scatterplot, when they are drawn.
    if kind == "scatter" && meta["fit"] == true {
        let mut lines = Vec::new();
        for panel in engine_panels {
            for group in panel["groups"].as_array()?.iter().filter(|group| group["line"].is_object()) {
                if lines.len() == MOST_ROWS {
                    break;
                }
                let of: Vec<Value> = [("panel", &panel["panel"]), ("color", &group["color"])]
                    .into_iter()
                    .filter_map(|(role, level)| named(&meta, role, level))
                    .collect();
                let y = text(&names[panel["y"].as_u64()? as usize]);
                let line = &group["line"];
                let mut place = if names.len() > 1 || of.is_empty() { vec![y] } else { Vec::new() };
                place.extend(of);
                let place = place.into_iter().reduce(|a, b| m("plainComma", &[("a", a), ("b", b)]))?;
                let mut row = vec![place];
                row.extend(["intercept", "slope", "r"].map(|key| line[key].clone()));
                lines.push(row);
            }
        }
        if !lines.is_empty() {
            let heads = [(p("gbGroup"), "text"), (p("gbIntercept"), "sig6"), (p("gbSlope"), "sig6"), (p("gbCorrelation"), "fixed3")];
            tables.push(table(p("gbLinesCaption"), &heads, lines));
        }
    }

    // The readings: what is drawn, what is left out and why.
    let mut readings = vec![m("gbReadRows", &[("n", json!(value["N"].as_u64()?.to_string()))])];
    if !meta["filter"].is_null() {
        readings.push(filter_reading(&meta["filter"])?);
    }
    match value["missing"].as_u64()? {
        0 => {}
        1 => readings.push(p("gbReadMissingOne")),
        k => readings.push(m("gbReadMissing", &[("k", json!(k.to_string()))])),
    }
    let over = value["over"].as_array()?;
    if !over.is_empty() {
        let mut named: Vec<Value> = over.iter().take(6).filter_map(|level| label(&meta, "panel", level)).map(|name| text(&name)).collect();
        if over.len() > 6 {
            named.push(m("gbMorePanels", &[("k", json!((over.len() - 6).to_string()))]));
        }
        readings.push(m(
            "gbReadOver",
            &[
                ("most", json!(statlab_engine_panels().to_string())),
                ("name", meta["panel"]["name"].clone()),
                ("levels", crate::views::plain::list(named)),
            ],
        ));
    }
    if let Some([all, kept]) = value["thinned"].as_array().and_then(|pair| <&[Value; 2]>::try_from(pair.as_slice()).ok()) {
        readings.push(m("gbReadThinned", &[("all", json!(all.as_u64()?.to_string())), ("kept", json!(kept.as_u64()?.to_string()))]));
    }
    if kind == "series" && series_thinned(&meta, engine_panels) {
        readings.push(p("gbReadStretches"));
    }
    if groups_in_all > MOST_ROWS {
        readings.push(m("gbReadCut", &[("most", json!(MOST_ROWS.to_string())), ("all", json!(groups_in_all.to_string()))]));
    }
    let mut terms: Vec<(&str, &str)> = Vec::new();
    if !names.is_empty() {
        terms.extend([("hmMean", "glossaryTbMean"), ("hmMedian", "glossaryTbMedian"), ("tbStdev", "glossaryTbStdev")]);
    }
    if tables.len() > 1 {
        terms.push(("gbSlope", "glossaryGbSlope"));
        terms.push(("gbCorrelation", "glossaryGbCorrelation"));
    }
    if panels.len() > 1 {
        terms.push(("gbPanel", "glossaryGbPanel"));
    }
    if counted && terms.is_empty() {
        terms.push(("testN", "glossaryTbCount"));
    }
    let (plain, details) = crate::views::plain::graph_builder::graph_builder_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "graph.builder",
        "decimals": 0,
        "tables": tables,
        "panels": [picture],
        "readings": readings,
        "glossary": glossary(&terms),
        "plain": plain,
        "details": details,
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// The most panels a picture holds (statlab-engine's `graph_builder::MOST_PANELS`).
fn statlab_engine_panels() -> usize {
    24
}

/// Whether some line of a series draws fewer points than it has rows.
fn series_thinned(meta: &Value, panels: &[Value]) -> bool {
    let rows = meta["length"].as_u64().unwrap_or(0) as usize;
    let lines: usize = panels.iter().filter_map(|panel| panel["groups"].as_array()).map(Vec::len).sum();
    let drawn = |group: &Value| {
        let points = group["points"].as_array().map_or(0, Vec::len) as u64;
        points < group["N"].as_u64().unwrap_or(0)
    };
    rows > 200 && lines > 0 && panels.iter().filter_map(|panel| panel["groups"].as_array()).flatten().any(drawn)
}

/// "Only the rows where Shift is 1 or 2 are drawn; 12 rows are left out."
fn filter_reading(filter: &Value) -> Option<Value> {
    let name = filter["name"].clone();
    let out = json!(filter["out"].as_u64()?.to_string());
    let what = match (&filter["levels"], filter["low"].as_str(), filter["high"].as_str()) {
        (Value::Array(levels), _, _) => {
            let mut shown: Vec<Value> = levels.iter().take(6).map(|level| m("testText", &[("text", level.clone())])).collect();
            if levels.len() > 6 {
                shown.push(m("gbMorePanels", &[("k", json!((levels.len() - 6).to_string()))]));
            }
            m("gbFilterLevels", &[("name", name), ("levels", crate::views::plain::list(shown))])
        }
        (_, Some(low), Some(high)) => m("gbFilterBetween", &[("name", name), ("low", json!(low)), ("high", json!(high))]),
        (_, Some(low), None) => m("gbFilterFrom", &[("name", name), ("low", json!(low))]),
        (_, None, Some(high)) => m("gbFilterTo", &[("name", name), ("high", json!(high))]),
        _ => return None,
    };
    Some(if out == "1" { m("gbReadFilterOne", &[("what", what)]) } else { m("gbReadFilter", &[("what", what), ("out", out)]) })
}

/// A number of the picture as the stories write it.
pub(crate) fn mean_of(meta: &Value, y: usize, value: &Value) -> Value {
    num(&mean_format(meta, y), value)
}
