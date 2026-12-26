//! Graph › Advanced plots › Wafer plot (P10): the Show-code Python (exact fractions for the
//! pattern, SciPy for the tails), the same data for the engine (statlab-engine's `wafer.rs`), and
//! the reader that turns the engine's output into a "test" result with its maps.

use serde_json::{Value, json};
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{FISHER, engine_values, glossary, m, num, p, table};
use super::descriptive::{data_decimals, python_values, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, json_texts, values_of};

/// The most rings, as the engine's.
pub const MOST_RINGS: f64 = 10.0;
/// The most different codes a map can hold.
const MOST_CODES: usize = 100;
/// What a die that works is often called; a column with none of them needs its passing codes named.
/// Test programs number the good dies' bin 1.
const PASSING: [&str; 10] = ["pass", "passed", "good", "ok", "pasa", "pasó", "bien", "bueno", "buena", "aprobado"];
const COMMAND: &str = "graph.advanced.wafer";

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct WaferSettings {
    pub x: usize,
    pub y: usize,
    /// "value" or "code".
    pub measure: String,
    pub value: usize,
    /// The codes that pass, semicolons between them; the usual words when not given.
    pub pass: Option<String>,
    pub wafer: Option<usize>,
    /// "each" or "stack".
    pub layout: String,
    pub diameter: Option<f64>,
    /// Where the notch is drawn: "bottom", "top", "left" or "right".
    pub notch: String,
    /// The edge exclusion, mm.
    pub exclusion: f64,
    pub rings: f64,
    /// "sequential" or "diverging" (about the target).
    pub scale: String,
    pub target: Option<f64>,
    pub smooth: bool,
}

const CODE: &str = r#"

NEAR = 1e-9  # a site this close to a border, as a share of a ring's width or of the radius, is on it


def mean_of(data):
    """The mean, corrected once by the mean of the deviations from it."""
    mean = math.fsum(data) / len(data)
    return mean + math.fsum(v - mean for v in data) / len(data)


def fit(design, v):
    """Least squares in exact fractions, leaving out a column that the ones before it give: the
    coefficients (None if left out), the error sum of squares and the number kept."""
    kept, basis = [], []
    for k, column in enumerate(design):
        rest = list(column)
        for b in basis:
            f = sum(p * q for p, q in zip(rest, b)) / sum(q * q for q in b)
            rest = [p - f * q for p, q in zip(rest, b)]
        if any(rest):
            basis.append(rest)
            kept.append(k)
    dot = lambda p, q: sum(a * b for a, b in zip(p, q))
    a = [[dot(design[i], design[j]) for j in kept] + [dot(design[i], v)] for i in kept]
    for i in range(len(kept)):
        a[i] = [value / a[i][i] for value in a[i]]
        for k in range(len(kept)):
            if k != i:
                a[k] = [p - a[k][i] * q for p, q in zip(a[k], a[i])]
    beta = [None] * len(design)
    for i, k in enumerate(kept):
        beta[k] = a[i][-1]
    error = [value - sum(beta[k] * design[k][r] for k in kept) for r, value in enumerate(v)]
    return beta, sum(e * e for e in error), len(kept)


def loss_test(loss, terms, sse, sst, df):
    """The F test of what the fit loses without some terms."""
    if df == 0:
        return nan, nan
    if sse <= sst * Fraction(1, 10**26):
        # No scatter to judge by: a term carries some of the pattern, or only its rounding.
        return nan, 1.0 if loss <= sst * Fraction(1, 10**26) else 0.0
    f = float((loss / terms) / (sse / df))
    return f, float(stats.f.sf(f, terms, df))


def pattern(used):
    """v = b0 + b1 (x/R) + b2 (y/R) + b3 (r/R)^2: the side-to-side tilt and the center-to-edge change."""
    v = [Fraction(u["value"]) for u in used]
    if len(set(v)) == 1:
        return None, None
    R = Fraction(radius)
    one = [Fraction(1)] * len(v)
    along = [[Fraction(u[key]) / R for u in used] for key in ("x", "y")]
    out = [a * a + b * b for a, b in zip(*along)]
    if float(max(out)) - float(min(out)) < 0.1:  # all at about one distance: they say nothing about it
        out = one
    beta, sse, rank = fit([one, *along, out], v)
    df, middle = len(v) - rank, sum(v) / len(v)
    sst = sum((value - middle) ** 2 for value in v)
    tilt = bowl = None
    if beta[1] is not None and beta[2] is not None:
        f, p = loss_test(fit([one, out], v)[1] - sse, 2, sse, sst, df)
        bx, by = float(beta[1]), float(beta[2])
        tilt = {"x": bx, "y": by, "size": 2 * math.hypot(bx, by), "direction": math.degrees(math.atan2(by, bx)),
                "F": f, "p": p, "DF": df}
    if beta[3] is not None:
        f, p = loss_test(fit([one, *along], v)[1] - sse, 1, sse, sst, df)
        bowl = {"size": float(beta[3]), "F": f, "p": p, "DF": df}
    return tilt, bowl


def quadrant(px, py):
    """Upper right 0, upper left 1, lower left 2, lower right 3; none for the center."""
    if px > 0 and py >= 0:
        return 0
    if px <= 0 and py > 0:
        return 1
    if px < 0 and py <= 0:
        return 2
    return 3 if px >= 0 and py < 0 else None


def yields(dies, count):
    """The yield of each part, and the lowest against the rest by Fisher's exact test, its p-value
    times the parts compared."""
    table = [[sum(1 for part, _ in dies if part == k), sum(1 for part, good in dies if part == k and good)] for k in range(count)]
    held = [k for k in range(count) if table[k][0]]
    lowest = p = None
    if len(held) > 1:
        lowest = min(held, key=lambda k: (Fraction(table[k][1], table[k][0]), k))
        n, good = table[lowest]
        rest_n, rest = sum(t[0] for t in table) - n, sum(t[1] for t in table) - good
        p = min(len(held) * float(fisher(float(good), float(n), float(rest), float(rest_n))), 1.0)
    return [{"N": n, "passes": good, "yield": 100 * good / n if n else None} for n, good in table], lowest, p


def shade(used, mesh):
    """Shepard's inverse distance (power 2) at the nodes of a square mesh around the wafer."""
    values_ = [u["value"] for u in used]
    center = mean_of(values_)
    node = lambda k: ((2 * k) / (mesh - 1) - 1) * radius
    rows_ = []
    for b in range(mesh):
        line = []
        for a in range(mesh):
            d2 = [(u["x"] - node(a)) ** 2 + (u["y"] - node(b)) ** 2 for u in used]
            on = [v for v, d in zip(values_, d2) if d == 0]
            if on:
                line.append(mean_of(on))
                continue
            weights = [min(d2) / d for d in d2]
            line.append(center + math.fsum(w * (v - center) for w, v in zip(weights, values_)) / math.fsum(weights))
        rows_.append(line)
    return rows_


# The rows with a place, a value (or a code) and, if the wafers are named, a wafer.
measured = values if values is not None else codes
gone = lambda v: v is None or (isinstance(v, float) and math.isnan(v))
cell = lambda column, i: column[i] if i < len(column) else None
rows, missing = [], 0
for i in range(max(len(x), len(y), len(measured))):
    row = [cell(x, i), cell(y, i), cell(measured, i)] + ([cell(wafers, i)] if wafers is not None else [])
    if any(gone(v) for v in row):
        missing += not all(gone(v) for v in row)
    else:
        rows.append((row[0] + 0.0, row[1] + 0.0, row[2], row[3] if wafers is not None else 0))
if len(rows) < 3:
    raise ValueError("Give at least 3 rows with a position and a value.")
farthest = max(math.hypot(r[0], r[1]) for r in rows)
if diameter is None:  # the smallest usual wafer that holds every site
    diameter = next(d for d in (100.0, 125.0, 150.0, 200.0, 300.0) if 2 * farthest <= d * (1 + NEAR))
if 2 * farthest > diameter * (1 + NEAR):
    raise ValueError("A site lies outside the wafer: give a larger diameter, with positions in mm from the wafer's center.")
radius = diameter / 2
keep = radius - exclusion + radius * NEAR

maps = []
each = layout == "each" and wafers is not None
for wafer in sorted({r[3] for r in rows}) if each else [None]:
    places = {}
    for px, py, v, w in rows:
        if wafer is None or w == wafer:
            places.setdefault((px, py), []).append(v)
    sites, used = [], []
    for (px, py), found in places.items():
        r = math.hypot(px, py)
        site = {"x": px, "y": py, "N": len(found), "excluded": r > keep}
        if values is not None:
            site.update({"value": mean_of(found), "passes": None, "code": None})
        else:
            good = sum(passes[c] for c in found)
            site.update({"value": 100 * good / len(found), "passes": good, "code": found[0] if len(set(found)) == 1 else None})
        sites.append(site)
        if not site["excluded"]:
            place = r / radius * rings
            ring = round(place) if abs(place - round(place)) <= NEAR else math.floor(place)
            used.append({**site, "ring": min(ring, rings - 1), "found": found})
    summary = by_code = None
    if values is not None:
        v = [u["value"] for u in used]
        mean, low, high = mean_of(v), min(v), max(v)
        sd = math.sqrt(math.fsum((value - mean) ** 2 for value in v) / (len(v) - 1)) if len(v) > 1 else nan
        one_sign = low > 0 or high < 0
        profile = []
        for k in range(rings):
            own = [u["value"] for u in used if u["ring"] == k]
            profile.append({"N": len(own), "mean": mean_of(own) if own else None, "min": min(own, default=None), "max": max(own, default=None)})
        tilt, bowl = pattern(used)
        summary = {"mean": mean, "sd": sd, "min": low, "max": high,
                   "byRange": 100 * (high - low) / (2 * abs(mean)) if one_sign else None,
                   "bySigma": 100 * sd / abs(mean) if one_sign and len(v) > 1 else None,
                   "rings": profile, "tilt": tilt, "bowl": bowl}
        print(f"{'' if wafer is None else wafer_names[wafer] + ': '}{len(v)} sites, mean {mean:.6g}, SD {sd:.6g}, {low:.6g} to {high:.6g}")
        if bowl:
            print(f"  center to edge {bowl['size']:.6g}, P-value {bowl['p']:.6g}")
        if tilt:
            print(f"  edge to edge {tilt['size']:.6g} toward {tilt['direction']:.6g} degrees, P-value {tilt['p']:.6g}")
    else:
        dies = [(u["ring"], quadrant(u["x"], u["y"]), c) for u in used for c in u["found"]]
        good = sum(passes[c] for _, _, c in dies)
        ring_table, lowest_ring, ring_p = yields([(ring, passes[c]) for ring, _, c in dies], rings)
        quarters, lowest_quadrant, quadrant_p = yields([(q, passes[c]) for _, q, c in dies], 4)
        by_code = {"N": len(dies), "passes": good, "yield": 100 * good / len(dies),
                   "codes": [sum(1 for d in dies if d[2] == c) for c in range(len(passes))],
                   "rings": ring_table, "lowestRing": lowest_ring, "ringP": ring_p,
                   "quadrants": quarters, "lowestQuadrant": lowest_quadrant, "quadrantP": quadrant_p}
        print(f"{'' if wafer is None else wafer_names[wafer] + ': '}{good} of {len(dies)} dies pass, {by_code['yield']:.6g}%")
    maps.append({"wafer": wafer, "N": len(used), "excluded": len(sites) - len(used), "sites": sites, "values": summary,
                 "yields": by_code, "shading": shade(used, 25 if each and len(wafer_names) > 1 else 41) if smooth else None})
shown = [s["value"] for item in maps for s in item["sites"] if not s["excluded"]]
result = {"rows": len(rows), "missing": missing, "diameter": diameter, "farthest": farthest,
          "low": min(shown), "high": max(shown), "maps": maps}
"#;

/// The passing codes among the labels: those named, or the usual words, or 1 when no label is a word.
fn passing(labels: &[String], given: Option<&str>, column: &str) -> Result<Vec<bool>, String> {
    let same = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
    if let Some(given) = given.map(str::trim).filter(|text| !text.is_empty()) {
        let named: Vec<&str> = given.split(';').map(str::trim).filter(|name| !name.is_empty()).collect();
        if let Some(unknown) = named.iter().find(|name| !labels.iter().any(|label| same(label, name))) {
            return Err(format!("{column} has no {unknown}."));
        }
        return Ok(labels.iter().map(|label| named.iter().any(|name| same(label, name))).collect());
    }
    let usual: Vec<bool> = labels.iter().map(|label| PASSING.iter().any(|word| same(label, word))).collect();
    if usual.contains(&true) {
        return Ok(usual);
    }
    let numbers = labels.iter().all(|label| statlab_data::js::number(label).is_finite());
    if numbers && labels.iter().any(|label| label.trim() == "1") {
        return Ok(labels.iter().map(|label| label.trim() == "1").collect());
    }
    Err(format!("Name the codes of {column} that pass."))
}

/// The run of a wafer plot: its Python, its meta and the engine's input.
pub fn wafer_script(worksheet: &Worksheet, settings: &WaferSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let mut used = vec![settings.x, settings.y, settings.value];
    used.extend(settings.wafer);
    if (1..used.len()).any(|k| used[..k].contains(&used[k])) {
        return Err("Choose a different column for each: X, Y, the value and the wafer.".to_owned());
    }
    if !(settings.rings.fract() == 0.0 && (1.0..=MOST_RINGS).contains(&settings.rings)) {
        return Err("Give from 1 to 10 rings.".to_owned());
    }
    let by_code = settings.measure == "code";
    let diverging = !by_code && settings.scale == "diverging";
    if diverging && settings.target.is_none() {
        return Err("Give the target the colors part from.".to_owned());
    }
    let names: Vec<String> = [settings.x, settings.y, settings.value].iter().map(|&c| variable_name(worksheet, c)).collect();
    let has_numbers =
        |column: &[CellValue]| column.iter().any(|cell| matches!(cell, Some(statlab_data::worksheet::Value::Number(v)) if v.is_finite()));
    let columns: Vec<&[CellValue]> = [settings.x, settings.y, settings.value].iter().map(|&c| values_of(worksheet, c)).collect();
    for (name, column) in names.iter().zip(&columns).take(if by_code { 2 } else { 3 }) {
        if !has_numbers(column) {
            return Err(format!("{name} has no numbers."));
        }
    }
    let codes = if by_code { group_index(worksheet, Some(settings.value), regional, natural) } else { None };
    let mut passes = Vec::new();
    if let Some(codes) = &codes {
        if codes.labels.is_empty() {
            return Err(format!("{} has no values.", codes.name));
        }
        if codes.labels.len() > MOST_CODES {
            return Err(format!("{} has {} different codes: at most {MOST_CODES} can be drawn.", codes.name, codes.labels.len()));
        }
        passes = passing(&codes.labels, settings.pass.as_deref(), &codes.name)?;
    }
    let wafers = group_index(worksheet, settings.wafer, regional, natural);
    let smooth = settings.smooth && !by_code;

    let index = |of: &[Option<usize>]| of.iter().map(|k| k.map_or("None".to_owned(), |k| k.to_string())).collect::<Vec<_>>().join(", ");
    let number = |v: f64| format!("{v:?}");
    let mut code = String::from(
        "# Wafer plot, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nfrom fractions import Fraction\n\nimport numpy as np\nfrom scipy import stats\n\nnan = float(\"nan\")\nTIE = 1e-12  # two probabilities this close, relatively, are a tie\nalternative = \"not-equal\"\n",
    );
    code.push_str(&format!(
        "\nlayout = \"{}\"  # one map a wafer, or one for them all\ndiameter = {}  # mm; None for the smallest usual one that holds every site\nexclusion = {}  # the edge exclusion, mm\nrings = {}\nsmooth = {}  # shade between the sites\n",
        settings.layout,
        settings.diameter.map_or("None".to_owned(), number),
        number(settings.exclusion),
        settings.rings,
        if smooth { "True" } else { "False" },
    ));
    for ((variable, name), column) in ["x", "y"].iter().zip(&names).zip(&columns) {
        code.push_str(&format!(
            "\n# {}, mm from the wafer's center (nan marks a missing value).\n{variable} = [\n{}\n]\n",
            json_texts(std::slice::from_ref(name)),
            python_values(column)
        ));
    }
    match &codes {
        None => code.push_str(&format!(
            "\n# {}: the value at each site.\nvalues = [\n{}\n]\ncodes, passes = None, []\n",
            json_texts(std::slice::from_ref(&names[2])),
            python_values(columns[2])
        )),
        Some(codes) => code.push_str(&format!(
            "\n# {}: each die's code by its place among the names, and whether each code passes.\ncode_names = {}\npasses = [{}]\nvalues, codes = None, [{}]\n",
            json_texts(std::slice::from_ref(&names[2])),
            json_texts(&codes.labels),
            passes.iter().map(|v| if *v { "True" } else { "False" }).collect::<Vec<_>>().join(", "),
            index(&codes.of)
        )),
    }
    match &wafers {
        None => code.push_str("wafers, wafer_names = None, []\n"),
        Some(wafers) => code.push_str(&format!(
            "\n# {}: each row's wafer by its place among the names.\nwafer_names = {}\nwafers = [{}]\n",
            json_texts(std::slice::from_ref(&wafers.name)),
            json_texts(&wafers.labels),
            index(&wafers.of)
        )),
    }
    if by_code {
        code.push_str(FISHER);
    }
    code.push_str(CODE);
    let input = json!({
        "x": engine_values(columns[0]),
        "y": engine_values(columns[1]),
        "values": if by_code { Value::Null } else { json!(engine_values(columns[2])) },
        "codes": codes.as_ref().map(|codes| codes.of.clone()),
        "passes": passes,
        "wafers": wafers.as_ref().map(|wafers| wafers.of.clone()),
        "waferCount": wafers.as_ref().map_or(0, |wafers| wafers.labels.len()),
        "layout": settings.layout,
        "diameter": settings.diameter,
        "exclusion": settings.exclusion,
        "rings": settings.rings as u64,
        "smooth": smooth,
    });
    let meta = json!({
        "x": names[0],
        "y": names[1],
        "value": names[2],
        "codes": codes.as_ref().map_or(Vec::new(), |codes| codes.labels.clone()),
        "passes": passes,
        "byCode": by_code,
        "waferName": wafers.as_ref().map(|wafers| wafers.name.clone()),
        "wafers": wafers.as_ref().map_or(Vec::new(), |wafers| wafers.labels.clone()),
        "layout": settings.layout,
        "given": settings.diameter.is_some(),
        "notch": settings.notch,
        "exclusion": settings.exclusion,
        "rings": settings.rings,
        "diverging": diverging,
        "target": if by_code { None } else { settings.target },
        "smooth": smooth,
        "decimals": if by_code { 0 } else { data_decimals(columns[2]) as u64 },
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

/// A plain name as a message.
fn name(text: &Value) -> Value {
    m("anomName", &[("name", text.clone())])
}

/// The level each of a map's two patterns (or its lowest ring and quadrant) is held to: 0.05 over
/// how many are looked at.
pub(crate) fn cutoff(maps: usize) -> f64 {
    0.05 / (2 * maps.max(1)) as f64
}

/// The side of the map a direction in degrees points to, as a word.
pub(crate) fn side(direction: f64) -> &'static str {
    const SIDES: [&str; 8] = ["wfRight", "wfUpperRight", "wfUp", "wfUpperLeft", "wfLeft", "wfLowerLeft", "wfDown", "wfLowerRight"];
    SIDES[(direction / 45.0).round().rem_euclid(8.0) as usize]
}

/// A ring's inner and outer radius, mm.
pub(crate) fn ring_ends(value: &Value, rings: usize, k: usize) -> [f64; 2] {
    let radius = value["diameter"].as_f64().unwrap_or(f64::NAN) / 2.0;
    [radius * k as f64 / rings as f64, radius * (k + 1) as f64 / rings as f64]
}

/// How the maps write their sites' values, all to the same decimals: as many as the readings have
/// (up to 6 digits), or five digits of the largest where a site is a mean of several.
fn site_format(maps: &[Value], several: bool) -> String {
    let values = || maps.iter().flat_map(|map| map["sites"].as_array()).flatten().filter_map(|site| site["value"].as_f64());
    let largest = values().fold(0.0f64, |most, v| most.max(v.abs()));
    if !(1e-3..1e6).contains(&largest) {
        return "sig4".to_owned();
    }
    let room = |digits: f64| (digits - 1.0 - largest.log10().floor()).clamp(0.0, 9.0) as usize;
    if several {
        return format!("fixed{}", room(5.0));
    }
    let written = values()
        .map(|v| statlab_data::js::number_to_string(v).split_once('.').map_or(0, |(_, decimals)| decimals.len()))
        .max()
        .unwrap_or(0);
    format!("fixed{}", written.min(room(6.0)))
}

/// The quadrants' words, as the engine orders them.
pub(crate) const QUADRANTS: [&str; 4] = ["wfUpperRight", "wfUpperLeft", "wfLowerLeft", "wfLowerRight"];

/// A wafer plot's result, from the engine's output and the builder's meta.
pub fn read_wafer(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let maps = value["maps"].as_array()?;
    let wafers = meta["wafers"].as_array()?;
    let codes = meta["codes"].as_array()?;
    let passes = meta["passes"].as_array()?;
    let by_code = meta["byCode"].as_bool()?;
    let measured = json!(meta["value"].as_str()?);
    let rings = meta["rings"].as_f64()? as usize;
    let each = maps.first()?["wafer"].is_u64();
    // The maps' names, a column of its own in the tables when each wafer has one.
    let named = |map: &Value| map["wafer"].as_u64().and_then(|w| wafers.get(w as usize)).cloned().unwrap_or(json!(""));
    let table_of = |caption: Value, head: Vec<(Value, &'static str)>, rows: Vec<(usize, Vec<Value>)>| {
        let mut columns = Vec::new();
        if each {
            columns.push((name(&meta["waferName"]), "text"));
        }
        columns.extend(head);
        let rows = rows.into_iter().map(|(k, cells)| if each { [vec![named(&maps[k])], cells].concat() } else { cells }).collect();
        table(caption, &columns, rows)
    };
    let ring = |k: usize| {
        let [from, to] = ring_ends(&value, rings, k);
        m("wfRingFromTo", &[("from", num("sig4", &json!(from))), ("to", num("sig4", &json!(to)))])
    };
    // The sites at the edge have a column only when an edge is left out.
    let edge = meta["exclusion"].as_f64().is_some_and(|e| e > 0.0);
    let left_out = |columns: &mut Vec<(Value, &'static str)>, at: usize| {
        if edge {
            columns.insert(at, (p("wfExcluded"), "count"));
        }
    };

    let mut tables = Vec::new();
    if by_code {
        let summaries: Vec<&Value> = maps.iter().map(|map| &map["yields"]).collect();
        tables.push(table_of(
            m("wfYieldCaption", &[("name", measured.clone())]),
            {
                let mut columns = vec![(p("wfDies"), "count"), (p("wfPassed"), "count"), (p("wfYield"), "fixed2")];
                left_out(&mut columns, 3);
                columns
            },
            summaries
                .iter()
                .enumerate()
                .map(|(k, y)| {
                    let mut row = vec![y["N"].clone(), y["passes"].clone(), y["yield"].clone()];
                    row.extend(edge.then(|| maps[k]["excluded"].clone()));
                    (k, row)
                })
                .collect(),
        ));
        let totals: Vec<u64> = (0..codes.len()).map(|c| summaries.iter().map(|y| y["codes"][c].as_u64().unwrap_or(0)).sum()).collect();
        let dies: u64 = totals.iter().sum();
        let mut order: Vec<usize> = (0..codes.len()).collect();
        order.sort_by_key(|&c| std::cmp::Reverse(totals[c]));
        tables.push(table(
            p("wfCodesCaption"),
            &[(name(&measured), "text"), (p("wfCounts"), "text"), (p("wfDies"), "count"), (p("wfShare"), "fixed2")],
            order
                .iter()
                .map(|&c| {
                    let good = passes[c].as_bool() == Some(true);
                    vec![
                        codes[c].clone(),
                        p(if good { "wfPass" } else { "wfFail" }),
                        json!(totals[c]),
                        json!(100.0 * totals[c] as f64 / dies.max(1) as f64),
                    ]
                })
                .collect(),
        ));
        let part = |key: &str, label: &dyn Fn(usize) -> Value| {
            let mut rows = Vec::new();
            for (k, y) in summaries.iter().enumerate() {
                for (j, part) in y[key].as_array().into_iter().flatten().enumerate() {
                    rows.push((k, vec![label(j), part["N"].clone(), part["passes"].clone(), part["yield"].clone()]));
                }
            }
            rows
        };
        let head = |first: (Value, &'static str)| vec![first, (p("wfDies"), "count"), (p("wfPassed"), "count"), (p("wfYield"), "fixed2")];
        tables.push(table_of(p("wfRingYieldCaption"), head((p("wfRing"), "text")), part("rings", &ring)));
        tables.push(table_of(p("wfQuadrantCaption"), head((p("wfQuadrant"), "text")), part("quadrants", &|j| p(QUADRANTS[j]))));
        let mut rows = Vec::new();
        for (k, y) in summaries.iter().enumerate() {
            if let Some(j) = y["lowestRing"].as_u64() {
                rows.push((k, vec![p("wfLowestRing"), ring(j as usize), y["rings"][j as usize]["yield"].clone(), y["ringP"].clone()]));
            }
            if let Some(j) = y["lowestQuadrant"].as_u64() {
                let shown = p(QUADRANTS[(j as usize).min(3)]);
                rows.push((k, vec![p("wfLowestQuadrant"), shown, y["quadrants"][j as usize]["yield"].clone(), y["quadrantP"].clone()]));
            }
        }
        if !rows.is_empty() {
            tables.push(table_of(
                p("wfLowestCaption"),
                vec![(p("wfPart"), "text"), (p("wfWhich"), "text"), (p("wfYield"), "fixed2"), (p("wfP"), "p")],
                rows,
            ));
        }
    } else {
        let summaries: Vec<&Value> = maps.iter().map(|map| &map["values"]).collect();
        tables.push(table_of(
            m("wfSummaryCaption", &[("name", measured.clone())]),
            {
                let mut columns = vec![
                    (p("wfSites"), "count"),
                    (p("wfMean"), "stat"),
                    (p("wfSd"), "stat"),
                    (p("wfMin"), "sig6"),
                    (p("wfMax"), "sig6"),
                    (p("wfByRange"), "fixed2"),
                    (p("wfBySigma"), "fixed2"),
                ];
                left_out(&mut columns, 1);
                columns
            },
            summaries
                .iter()
                .enumerate()
                .map(|(k, v)| {
                    let mut row = vec![maps[k]["N"].clone()];
                    row.extend(edge.then(|| maps[k]["excluded"].clone()));
                    row.extend(["mean", "sd", "min", "max", "byRange", "bySigma"].iter().map(|key| v[*key].clone()));
                    (k, row)
                })
                .collect(),
        ));
        let mut rows = Vec::new();
        for (k, v) in summaries.iter().enumerate() {
            for (j, r) in v["rings"].as_array().into_iter().flatten().enumerate() {
                rows.push((k, vec![ring(j), r["N"].clone(), r["mean"].clone(), r["min"].clone(), r["max"].clone()]));
            }
        }
        tables.push(table_of(
            p("wfRingsCaption"),
            vec![(p("wfRing"), "text"), (p("wfSites"), "count"), (p("wfMean"), "stat"), (p("wfMin"), "sig6"), (p("wfMax"), "sig6")],
            rows,
        ));
        let mut rows = Vec::new();
        for (k, v) in summaries.iter().enumerate() {
            let (bowl, tilt) = (&v["bowl"], &v["tilt"]);
            if bowl.is_object() {
                rows.push((
                    k,
                    vec![p("wfBowl"), bowl["size"].clone(), json!(""), bowl["F"].clone(), bowl["DF"].clone(), bowl["p"].clone()],
                ));
            }
            if tilt.is_object() {
                let toward =
                    m("wfToward", &[("side", p(side(tilt["direction"].as_f64()?))), ("degrees", num("fixed0", &tilt["direction"]))]);
                rows.push((k, vec![p("wfTilt"), tilt["size"].clone(), toward, tilt["F"].clone(), tilt["DF"].clone(), tilt["p"].clone()]));
            }
        }
        if !rows.is_empty() {
            tables.push(table_of(
                p("wfPatternCaption"),
                vec![
                    (p("wfPattern"), "text"),
                    (p("wfChange"), "sig4"),
                    (p("wfTowardHead"), "text"),
                    (p("wfF"), "fixed2"),
                    (p("wfDf"), "count"),
                    (p("wfP"), "p"),
                ],
                rows,
            ));
        }
    }

    let mut readings = vec![m(
        if meta["given"].as_bool() == Some(true) { "wfReadGiven" } else { "wfReadStandard" },
        &[("diameter", num("sig6", &value["diameter"])), ("farthest", num("sig4", &value["farthest"]))],
    )];
    let exclusion = meta["exclusion"].as_f64().unwrap_or(0.0);
    if exclusion > 0.0 {
        let out: u64 = maps.iter().map(|map| map["excluded"].as_u64().unwrap_or(0)).sum();
        readings.push(m("wfReadExcluded", &[("mm", num("sig4", &json!(exclusion))), ("count", json!(out.to_string()))]));
    }
    let level = cutoff(maps.len());
    for map in maps {
        let own = |key: &str, values: &[(&str, Value)]| {
            let text = m(key, values);
            if each { m("wfOn", &[("wafer", named(map)), ("text", text)]) } else { text }
        };
        let (bowl, tilt, yields) = (&map["values"]["bowl"], &map["values"]["tilt"], &map["yields"]);
        let below = |p: &Value| p.as_f64().is_some_and(|p| p < level);
        if below(&bowl["p"]) {
            let size = bowl["size"].as_f64().unwrap_or(0.0);
            readings.push(own(if size < 0.0 { "wfReadDome" } else { "wfReadDish" }, &[("size", num("sig3", &json!(size.abs())))]));
        }
        if below(&tilt["p"]) {
            let toward = p(side(tilt["direction"].as_f64().unwrap_or(0.0)));
            readings.push(own("wfReadTilt", &[("size", num("sig3", &tilt["size"])), ("side", toward)]));
        }
        if below(&yields["ringP"]) {
            let [a, b] = ring_ends(&value, rings, yields["lowestRing"].as_u64()? as usize);
            readings.push(own("wfReadRing", &[("from", num("sig4", &json!(a))), ("to", num("sig4", &json!(b)))]));
        }
        if below(&yields["quadrantP"]) {
            readings.push(own("wfReadQuadrant", &[("side", p(QUADRANTS[(yields["lowestQuadrant"].as_u64()? as usize).min(3)]))]));
        }
    }
    if readings.len() == 1 + usize::from(exclusion > 0.0) {
        readings.push(p("wfReadNone"));
    }
    if let Some(missing) = value["missing"].as_u64().filter(|count| *count > 0) {
        readings.push(m("wfReadMissing", &[("count", json!(missing.to_string()))]));
    }

    // A site's value as written: as the data, or to five digits where it is a mean of readings.
    let several = maps.iter().flat_map(|map| map["sites"].as_array()).flatten().any(|site| site["N"].as_u64() > Some(1));
    let digits = |v: &Value| v.as_f64().map(|v| statlab_data::js::number(&statlab_data::js::to_precision(v, 6)));
    let title = match (&meta["waferName"], each) {
        (Value::String(wafer), true) => m("wfTitleBy", &[("name", measured.clone()), ("wafer", json!(wafer))]),
        (Value::String(_), false) => m("wfTitleStack", &[("name", measured.clone()), ("count", json!(wafers.len().to_string()))]),
        _ => m("wfTitle", &[("name", measured.clone())]),
    };
    let chart = json!({
        "title": title,
        "keyTitle": name(&measured),
        "diameter": value["diameter"],
        "exclusion": exclusion,
        "notch": meta["notch"],
        "kind": if by_code { "codes" } else if meta["diverging"].as_bool() == Some(true) { "diverging" } else { "sequential" },
        "low": value["low"],
        "high": value["high"],
        "target": meta["target"],
        "codes": codes,
        "passes": passes,
        "format": if by_code { "sig3".to_owned() } else { site_format(maps, several) },
        "maps": maps.iter().map(|map| json!({
            "name": if each { named(map) } else { json!("") },
            "sites": map["sites"].as_array().map_or(Vec::new(), |sites| sites.iter().map(|s| {
                json!([s["x"], s["y"], s["value"], s["code"], s["excluded"]])
            }).collect::<Vec<_>>()),
            "shading": map["shading"].as_array().map_or(Vec::new(), |rows| rows.iter().map(|row| {
                row.as_array().map_or(Vec::new(), |row| row.iter().map(digits).collect::<Vec<_>>())
            }).collect::<Vec<_>>()),
        })).collect::<Vec<_>>(),
        "key": m(
            match (by_code, meta["diverging"].as_bool() == Some(true)) {
                (true, _) => "wfKeyCodes",
                (_, true) => "wfKeyDiverging",
                _ => "wfKeySequential",
            },
            &[
                ("name", measured.clone()),
                ("target", num("sig6", &meta["target"])),
                ("notch", p(match meta["notch"].as_str() {
                    Some("top") => "wfNotchTop",
                    Some("left") => "wfNotchLeft",
                    Some("right") => "wfNotchRight",
                    _ => "wfNotchBottom",
                })),
                ("smooth", p(if meta["smooth"].as_bool() == Some(true) { "wfKeySmooth" } else { "plainEmpty" })),
            ],
        ),
    });
    let terms: Vec<(&str, &str)> = if by_code {
        vec![("wfYieldTerm", "glossaryWfYield"), ("wfNotchTerm", "glossaryWfNotch")]
    } else {
        vec![("wfNonuniformityTerm", "glossaryWfNonuniformity"), ("wfPatternTerm", "glossaryWfPattern"), ("wfNotchTerm", "glossaryWfNotch")]
    };
    let (plain, details) = crate::views::plain::wafer::wafer_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": COMMAND,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "wafers": [chart],
        "readings": readings,
        "glossary": glossary(&terms),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
