//! Stat › Dominant-Cause Tools › Tukey end-count test, B vs C test, Paired comparisons and
//! Product/process search (P5). The Show-code Python that works each out as the Rust engine does
//! (statlab-engine's `end_count.rs`): the end count with its exact chance over the blocks of tied
//! values in Python's integers (Tukey's chance for large groups past 500 values), Tukey's adjustment
//! and Bhote's confidence; B vs C by 1/C(n_B + n_C, n_B) and the exact one-sided rank-sum test; and
//! each characteristic's end count between good and bad units, ranked. Also the engines' input, and
//! the readers that turn their output into "test" results.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::{CellValue, Worksheet};

use super::basic_tests::{glossary, m, num, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::graphs::{group_index, grouped_series};
use super::{Built, Natural, PythonScript, finite, json_text, py_bool, values_of};

/// How many values the rank-order plot draws at most.
const MOST_PLOTTED: usize = 1000;
/// How many characteristics the paired comparisons plot.
const MOST_PLOTS: usize = 4;

/// The end-count test's settings: two columns, or one column split by a column of two groups.
#[derive(Clone, Debug, PartialEq)]
pub struct EndCountSettings {
    pub first: Option<usize>,
    pub second: Option<usize>,
    pub samples: Option<usize>,
    pub groups: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BVsCSettings {
    pub better: usize,
    pub current: usize,
    pub higher: bool,
}

/// Paired comparisons' and product/process search's settings: the characteristics or parameters,
/// the good/bad column and the value in it that means good.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchSettings {
    pub columns: Vec<usize>,
    pub status: usize,
    pub good: String,
    /// Product/process search rather than paired comparisons.
    pub process: bool,
}

const ENDS: &str = r#"
EXACT_MOST = 500  # up to how many pooled values the chance is counted exactly


def median(values):
    s = sorted(values)
    n = len(s)
    return s[n // 2] if n % 2 else (s[n // 2 - 1] + s[n // 2]) / 2


def summary(values, missing):
    return {"n": len(values), "missing": missing, "median": median(values), "min": min(values), "max": max(values)}


def one_way(high, low):
    """The top and bottom counts when high holds the highest value alone and low the lowest alone."""
    if not (max(high) > max(low) and min(low) < min(high)):
        return None
    top = sum(1.0 if v > max(low) else 0.5 if v == max(low) else 0.0 for v in high)
    bottom = sum(1.0 if v < min(high) else 0.5 if v == min(high) else 0.0 for v in low)
    return top, bottom


def ends(first, second):
    """The end count's top and bottom parts, and which group (0 or 1) holds the top."""
    for high, (a, b) in ((0, (first, second)), (1, (second, first))):
        found = one_way(a, b)
        if found:
            return found[0], found[1], high
    return 0.0, 0.0, None


def tied_blocks(values):
    """The sizes of the blocks of equal values, from the highest down."""
    pooled = sorted(values, reverse=True)
    blocks = []
    for i, v in enumerate(pooled):
        if i and v == pooled[i - 1]:
            blocks[-1] += 1
        else:
            blocks.append(1)
    return blocks


def high_ways(blocks, m, t2):
    """How many splits put the group of m values on top with twice the end count at least t2: from
    the first block holding a value of the other group (i, with kx of this group's in it, a half
    each) and the last block holding one of this group (j, with ky of the other's in it)."""
    k, total = len(blocks), sum(blocks)
    pre = [0]
    for s in blocks:
        pre.append(pre[-1] + s)
    ways = 1 if 2 * total >= t2 and any(pre[b] == m for b in range(1, k)) else 0
    for i in range(1, k):
        before = pre[i]
        if before > m:
            break
        si = blocks[i]
        for kx in range(si):
            used = before + kx
            if used > m:
                break
            top2 = 2 * before + kx
            if kx >= 1 and used == m and i + 1 < k and top2 + 2 * (total - pre[i + 1]) + (si - kx) >= t2:
                ways += math.comb(si, kx)
            for j in range(i + 1, k - 1):
                sj, middle, after = blocks[j], pre[j] - pre[i + 1], total - pre[j + 1]
                for ky in range(sj):
                    rest = m - used - (sj - ky)
                    if 0 <= rest <= middle and top2 + 2 * after + ky >= t2:
                        ways += math.comb(si, kx) * math.comb(sj, ky) * math.comb(middle, rest)
    return ways


def large_tail(count, p):
    """Tukey's chance for large groups: 2pq times the sum over s >= t of g(s), g(2) = pq and
    g(s + 1) = q g(s) + p^s q."""
    q = 1 - p
    t = max(math.ceil(count), 2)
    g, power, terms, running, s = p * q, p * p, [], 0.0, 2
    while True:
        if s >= t:
            terms.append(g)
            running += g
            if g < 1e-18 * running or g == 0:
                break
        g = q * g + power * q
        power *= p
        s += 1
        if s > 10_000_000:
            break
    return min(2 * p * q * math.fsum(terms), 1.0)


def tail(first, second, count):
    """The chance, either group on top, of an end count at least this large, and whether it is exact."""
    if count <= 0:
        return 1.0, True
    n = len(first) + len(second)
    if n > EXACT_MOST:
        return large_tail(count, len(first) / n), False
    blocks = tied_blocks(first + second)
    t2 = round(2 * count)
    ways = high_ways(blocks, len(first), t2) + high_ways(blocks, len(second), t2)
    return min(ways / math.comb(n, len(first)), 1.0), True


def levels(n1, n2, count):
    """Tukey's adjustment for unequal sizes, whether his counts apply, and Bhote's confidence."""
    small, large = min(n1, n2), max(n1, n2)
    beyond = large > 2 * small
    adjusted = not beyond and 3 * large >= 9 + 4 * small
    effective = max(count - 1, 0.0) if adjusted else count
    confidence = None
    if not beyond:
        for c, level in ((13, 0.999), (10, 0.99), (7, 0.95), (6, 0.90)):
            if effective >= c:
                confidence = level
                break
    return adjusted, beyond, effective, confidence


def end_count_of(first, second):
    top, bottom, high = ends(first, second)
    count = top + bottom
    p, exact = tail(first, second, count)
    adjusted, beyond, effective, confidence = levels(len(first), len(second), count)
    return {"high": high, "top": top, "bottom": bottom, "count": count, "p": p, "exact": exact,
            "adjusted": adjusted, "beyond": beyond, "effective": effective, "confidence": confidence,
            "medianDiff": median(first) - median(second)}
"#;

const END_COUNT: &str = r#"
a = [v for v in first if v is not None]
b = [v for v in second if v is not None]
if not a or not b:
    raise ValueError("Each group needs at least one value.")
result = end_count_of(a, b)
result["first"] = summary(a, len(first) - len(a))
result["second"] = summary(b, len(second) - len(b))
print(f"End count: {result['top']} + {result['bottom']} = {result['count']}    P = {result['p']:.6g}")
"#;

const B_VS_C: &str = r#"
def rank_sum_p(b, c, higher):
    """The exact one-sided chance of B's rank sum (midranks for ties), as large where higher is
    better, as small where lower is: every split of the doubled ranks counted, the smaller group's."""
    pooled = sorted(b + c)
    doubled = {}
    i = 0
    while i < len(pooled):
        j = i
        while j < len(pooled) and pooled[j] == pooled[i]:
            j += 1
        doubled[pooled[i]] = i + 1 + j  # twice the midrank
        i = j
    weights = [doubled[v] for v in pooled]
    w2 = sum(doubled[v] for v in b)
    whole = len(pooled) * (len(pooled) + 1)
    r, observed, upper = len(b), w2, higher
    if len(c) < len(b):
        r, observed, upper = len(c), whole - w2, not higher
    counts = np.zeros((r + 1, whole + 1))
    counts[0, 0] = 1
    for w in weights:
        counts[1:, w:] += counts[:-1, :-w].copy()
    final = counts[r]
    p = final[observed:].sum() if upper else final[:observed + 1].sum()
    return w2 / 2, float(p / final.sum())


b = sorted(v for v in better if v is not None)
c = sorted(v for v in current if v is not None)
if not b or not c:
    raise ValueError("B and C each need at least one unit.")
if len(b) + len(c) > 100:
    raise ValueError("A B vs C test takes at most 100 units; for more, use the Mann-Whitney test.")
worst, best = (b[0], c[-1]) if higher else (b[-1], c[0])
gap = worst - best if higher else best - worst
w, p = rank_sum_p(b, c, higher)
result = {
    "better": summary(b, len(better) - len(b)), "current": summary(c, len(current) - len(c)), "higher": higher,
    "allOutrank": gap > 0, "pAll": 1 / math.comb(len(b) + len(c), len(b)), "worstBetter": worst, "bestCurrent": best,
    "gap": gap, "overlap": sum(1 for v in c if (v >= worst if higher else v <= worst)),
    "medianDiff": median(b) - median(c), "rankSum": w, "p": p,
}
print(f"Every B better than every C: {result['allOutrank']}, chance {result['pAll']:.6g}; rank-sum p = {p:.6g}")
"#;

const SEARCH: &str = r#"
if not any(b is False for b in bad) or not any(b is True for b in bad):
    raise ValueError("The comparison needs at least one good unit and one bad unit.")
rows = []
for k, feature in enumerate(features):
    good_cells = [v for v, b in zip(feature, bad) if b is False]
    bad_cells = [v for v, b in zip(feature, bad) if b is True]
    good = [v for v in good_cells if v is not None]
    worse = [v for v in bad_cells if v is not None]
    if not good or not worse:
        raise ValueError(f"Characteristic {k + 1} needs a value for at least one good unit and one bad unit.")
    row = end_count_of(good, worse)
    row["good"] = summary(good, len(good_cells) - len(good))
    row["bad"] = summary(worse, len(bad_cells) - len(worse))
    rows.append(row)
# Ranked by end count, then by the chance, then as given.
order = sorted(range(len(rows)), key=lambda k: (-rows[k]["count"], rows[k]["p"], k))
good_units = sum(1 for b in bad if b is False)
bad_units = sum(1 for b in bad if b is True)
result = {"features": rows, "order": order, "good": good_units, "bad": bad_units,
          "unclassified": len(bad) - good_units - bad_units}
for k in order:
    print(f"{names[k]}: end count {rows[k]['count']}, P = {rows[k]['p']:.4g}")
"#;

fn py_value(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn py_values(values: &[Option<f64>]) -> String {
    let items: Vec<String> = values.iter().map(|&v| py_value(v)).collect();
    items.chunks(12).map(|chunk| format!("    {},", chunk.join(", "))).collect::<Vec<_>>().join("\n")
}

fn header(title: &str, numpy: bool) -> String {
    format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3{}.\nimport math\n{}",
        if numpy { " and NumPy" } else { "" },
        if numpy { "\nimport numpy as np\n" } else { "" }
    )
}

fn cells(worksheet: &Worksheet, index: usize) -> Vec<Option<f64>> {
    values_of(worksheet, index).iter().map(finite).collect()
}

/// An end-count test's run: its Python, its meta and the engine's input.
pub fn end_count_script(worksheet: &Worksheet, settings: &EndCountSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let (names, first, second, all): (Vec<String>, Vec<Option<f64>>, Vec<Option<f64>>, Vec<CellValue>) =
        match (settings.samples, settings.groups) {
            (Some(samples), Some(groups)) => {
                let (series, _) = grouped_series(worksheet, &[samples], Some(groups), regional, natural);
                if series.len() != 2 {
                    return Err(format!(
                        "An end-count test with a column of groups needs exactly 2 groups; {} has {}.",
                        statlab_data::source::column_ref(worksheet, groups),
                        series.len()
                    ));
                }
                let of = |i: usize| series[i].values.iter().map(finite).collect::<Vec<_>>();
                (series.iter().map(|s| s.group.clone().unwrap_or_default()).collect(), of(0), of(1), values_of(worksheet, samples).to_vec())
            }
            _ => {
                let first = settings.first.ok_or("Choose the first group's column.")?;
                let second = settings.second.ok_or("Choose the second group's column.")?;
                (
                    vec![variable_name(worksheet, first), variable_name(worksheet, second)],
                    cells(worksheet, first),
                    cells(worksheet, second),
                    values_of(worksheet, first).iter().chain(values_of(worksheet, second)).cloned().collect(),
                )
            }
        };
    let mut code = header("Tukey end-count test", false);
    code.push_str(&format!(
        "\n# {}: the first group's values, None where one is missing.\nfirst = [\n{}\n]\n# {}: the second group's.\nsecond = [\n{}\n]\n",
        names[0].replace('\n', " "),
        py_values(&first),
        names[1].replace('\n', " "),
        py_values(&second),
    ));
    code.push_str(ENDS);
    code.push_str(END_COUNT);
    let present = |values: &[Option<f64>]| values.iter().flatten().copied().collect::<Vec<f64>>();
    let meta = json!({
        "names": names,
        "values": [present(&first), present(&second)],
        "decimals": data_decimals(all.iter()),
    });
    let input = json!({ "first": first, "second": second });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

/// A B vs C test's run.
pub fn b_vs_c_script(worksheet: &Worksheet, settings: &BVsCSettings) -> Result<Built, String> {
    let names = vec![variable_name(worksheet, settings.better), variable_name(worksheet, settings.current)];
    let (better, current) = (cells(worksheet, settings.better), cells(worksheet, settings.current));
    let mut code = header("B vs C test", true);
    code.push_str(&format!(
        "\n# {}: the units made the better way (B), None where one is missing.\nbetter = [\n{}\n]\n# {}: the units made the current way (C).\ncurrent = [\n{}\n]\nhigher = {}  # whether a higher value is better\n",
        names[0].replace('\n', " "),
        py_values(&better),
        names[1].replace('\n', " "),
        py_values(&current),
        py_bool(settings.higher),
    ));
    code.push_str(ENDS);
    code.push_str(B_VS_C);
    let present = |values: &[Option<f64>]| values.iter().flatten().copied().collect::<Vec<f64>>();
    let all: Vec<CellValue> = values_of(worksheet, settings.better).iter().chain(values_of(worksheet, settings.current)).cloned().collect();
    let meta = json!({
        "names": names,
        "values": [present(&better), present(&current)],
        "decimals": data_decimals(all.iter()),
    });
    let input = json!({ "better": better, "current": current, "higher": settings.higher });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy"] }, meta, input })
}

/// A paired comparison's or product/process search's run: the good/bad column's two values, the
/// one that means good matched as typed (without case or surrounding spaces).
pub fn search_script(worksheet: &Worksheet, settings: &SearchSettings, regional: Regional, natural: Natural) -> Result<Built, String> {
    let what = if settings.process { "A product/process search" } else { "Paired comparisons" };
    let status = group_index(worksheet, Some(settings.status), regional, natural).ok_or(format!("{what} need a good/bad column."))?;
    if status.labels.len() != 2 {
        return Err(format!("The good/bad column, {}, must hold exactly two values; it has {}.", status.name, status.labels.len()));
    }
    let wanted = js::trim(&settings.good).to_lowercase();
    let good = status.labels.iter().position(|label| js::trim(label).to_lowercase() == wanted).ok_or(format!(
        "No row of {} reads \"{}\"; its values are {} and {}.",
        status.name, settings.good, status.labels[0], status.labels[1]
    ))?;
    let bad: Vec<Option<bool>> = status.of.iter().map(|g| g.map(|g| g != good)).collect();
    let rows = bad.len();
    let names: Vec<String> = settings.columns.iter().map(|&index| variable_name(worksheet, index)).collect();
    let features: Vec<Vec<Option<f64>>> = settings
        .columns
        .iter()
        .map(|&index| {
            let values = values_of(worksheet, index);
            (0..rows).map(|row| values.get(row).and_then(finite)).collect()
        })
        .collect();
    let title = if settings.process { "Product/process search" } else { "Paired comparisons" };
    let mut code = header(title, false);
    let bad_text: Vec<&str> = bad.iter().map(|b| b.map_or("None", py_bool)).collect();
    code.push_str(&format!(
        "\n# Each unit's status from {} ({} means good): True for bad, None where it is missing.\nbad = [\n{}\n]\n# Each {}'s value for each unit, None where one is missing.\nnames = [{}]\nfeatures = [\n{}\n]\n",
        status.name.replace('\n', " "),
        status.labels[good].replace('\n', " "),
        bad_text.chunks(12).map(|chunk| format!("    {},", chunk.join(", "))).collect::<Vec<_>>().join("\n"),
        if settings.process { "parameter" } else { "characteristic" },
        names.iter().map(|name| json_text(name)).collect::<Vec<_>>().join(", "),
        features.iter().map(|f| format!("    [\n{}\n    ],", py_values(f))).collect::<Vec<_>>().join("\n"),
    ));
    code.push_str(ENDS);
    code.push_str(SEARCH);
    let groups_of = |f: &Vec<Option<f64>>| {
        let pick = |wanted: bool| f.iter().zip(&bad).filter(|(_, b)| **b == Some(wanted)).filter_map(|(v, _)| *v).collect::<Vec<f64>>();
        json!([pick(false), pick(true)])
    };
    let meta = json!({
        "names": names,
        "status": status.name,
        "good": status.labels[good],
        "bad": status.labels[1 - good],
        "values": features.iter().map(groups_of).collect::<Vec<_>>(),
        "decimals": settings.columns.iter().map(|&index| data_decimals(values_of(worksheet, index).iter())).collect::<Vec<_>>(),
    });
    let input = json!({ "features": features, "bad": bad });
    Ok(Built { script: PythonScript { code, packages: vec![] }, meta, input })
}

// ---- Reading the engines' results ---------------------------------------------------------------

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn name_of(meta: &Value, i: usize) -> Value {
    meta["names"].get(i).cloned().unwrap_or(Value::Null)
}

/// Two groups' values in rank order, one plot panel with a series of each group's points.
fn rank_plot(title: Value, y_title: Value, names: [Value; 2], values: &Value) -> Option<Value> {
    let groups: Vec<Vec<f64>> =
        (0..2).map(|g| values[g].as_array().map(|v| v.iter().filter_map(Value::as_f64).collect()).unwrap_or_default()).collect();
    let mut pooled: Vec<(f64, usize)> = groups.iter().enumerate().flat_map(|(g, v)| v.iter().map(move |&x| (x, g))).collect();
    if pooled.is_empty() || pooled.len() > MOST_PLOTTED {
        return None;
    }
    pooled.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let labels: Vec<String> = (1..=pooled.len()).map(|r| r.to_string()).collect();
    let series: Vec<Value> = (0..2)
        .map(|g| {
            let points: Vec<Value> = pooled.iter().map(|&(x, h)| if h == g { json!(x) } else { Value::Null }).collect();
            json!({ "name": names[g].clone(), "values": points })
        })
        .collect();
    Some(json!({
        "title": title,
        "yTitle": y_title,
        "reference": Value::Null,
        "panels": [{ "title": p("ecRankPanel"), "xTitle": p("ecRank"), "labels": labels, "series": series }],
    }))
}

fn finish(command: &str, meta: &Value, result: Value) -> Option<statlab_data::json::Js> {
    let mut result = result;
    result["kind"] = json!("test");
    result["command"] = json!(command);
    if result["decimals"].is_null() {
        result["decimals"] = json!(meta["decimals"].as_f64().unwrap_or(0.0));
    }
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}

/// A group's row of the groups' table: its name, size, median and extremes.
fn group_row(name: Value, summary: &Value) -> Vec<Value> {
    vec![name, summary["n"].clone(), summary["median"].clone(), summary["min"].clone(), summary["max"].clone()]
}

/// An end-count test's result, from the engine's output and the builder's meta.
pub fn read_end_count(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value["count"].is_number() || !value["first"].is_object() || !value["second"].is_object() {
        return None;
    }
    let names = [name_of(&meta, 0), name_of(&meta, 1)];
    let group_head =
        [(p("ecGroup"), "text"), (p("testN"), "count"), (p("ecMedian"), "data"), (p("ecLowest"), "data"), (p("ecHighest"), "data")];
    let mut tables = vec![table(
        p("ecGroups"),
        &group_head,
        vec![group_row(names[0].clone(), &value["first"]), group_row(names[1].clone(), &value["second"])],
    )];
    let high = value["high"].as_u64().map(|h| h as usize);
    tables.push(table(
        p("ecTest"),
        &[
            (p("ecTop"), "text"),
            (p("ecAbove"), "number"),
            (p("ecBelow"), "number"),
            (p("ecCount"), "number"),
            (p(if value["exact"] == json!(true) { "ecPExact" } else { "ecPApprox" }), "p"),
        ],
        vec![vec![
            high.map_or_else(|| p("ecNeither"), |h| names[h].clone()),
            value["top"].clone(),
            value["bottom"].clone(),
            value["count"].clone(),
            value["p"].clone(),
        ]],
    ));
    if value["beyond"] != json!(true) {
        tables.push(critical_table(&value));
    }
    let readings = crate::views::plain::end_count::end_count_readings(&meta, &value);
    let (plain, details) = crate::views::plain::end_count::end_count_story(&meta, &value);
    let mut result = json!({
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("ecCountTerm", "glossaryEcCount"), ("ecCriticalTerm", "glossaryEcCritical")]),
    });
    if let Some(plot) =
        rank_plot(p("ecPlotTitle"), m("ecPlotAxis", &[("a", names[0].clone()), ("b", names[1].clone())]), names, &meta["values"])
    {
        result["plots"] = json!([plot]);
    }
    finish("stat.dominant-cause.end-count", &meta, result)
}

/// Tukey's critical counts against the count, one more each where his adjustment takes one off.
fn critical_table(value: &Value) -> Value {
    let effective = f(&value["effective"]);
    let extra = if value["adjusted"] == json!(true) { 1.0 } else { 0.0 };
    let rows: Vec<Vec<Value>> = [(0.05, 7.0), (0.01, 10.0), (0.001, 13.0)]
        .iter()
        .map(|&(level, critical)| vec![json!(level), json!(critical + extra), p(if effective >= critical { "ecYes" } else { "ecNo" })])
        .collect();
    table(p("ecCritical"), &[(p("ecLevel"), "sig3"), (p("ecCriticalCount"), "number"), (p("ecReached"), "text")], rows)
}

/// A B vs C test's result.
pub fn read_b_vs_c(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    if !value["pAll"].is_number() || !value["better"].is_object() || !value["current"].is_object() {
        return None;
    }
    let names = [name_of(&meta, 0), name_of(&meta, 1)];
    let higher = value["higher"] == json!(true);
    // Each group's best and worst in the direction that is better.
    let ends = |summary: &Value| {
        if higher { (summary["max"].clone(), summary["min"].clone()) } else { (summary["min"].clone(), summary["max"].clone()) }
    };
    let row = |name: Value, key: &str, summary: &Value| {
        let (best, worst) = ends(summary);
        vec![m(key, &[("name", name)]), summary["n"].clone(), summary["median"].clone(), best, worst]
    };
    let mut tables = vec![table(
        p("bcUnits"),
        &[(p("ecGroup"), "text"), (p("testN"), "count"), (p("ecMedian"), "data"), (p("bcBest"), "data"), (p("bcWorst"), "data")],
        vec![row(names[0].clone(), "bcB", &value["better"]), row(names[1].clone(), "bcC", &value["current"])],
    )];
    tables.push(table(
        p("bcTest"),
        &[(p("bcAll"), "text"), (p("bcPAll"), "sig4"), (p("bcGap"), "stat"), (p("bcRankSum"), "number"), (p("bcP"), "p")],
        vec![vec![
            p(if value["allOutrank"] == json!(true) { "ecYes" } else { "ecNo" }),
            value["pAll"].clone(),
            value["gap"].clone(),
            value["rankSum"].clone(),
            value["p"].clone(),
        ]],
    ));
    let readings = crate::views::plain::end_count::b_vs_c_readings(&meta, &value);
    let (plain, details) = crate::views::plain::end_count::b_vs_c_story(&meta, &value);
    let mut result = json!({
        "plain": plain,
        "details": details,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("bcAllTerm", "glossaryBcAll"), ("bcRankSumTerm", "glossaryBcRankSum")]),
    });
    let label = |side: &str, name: &Value| json!(format!("{side}: {}", name.as_str().unwrap_or_default()));
    let plot_names = [label("B", &names[0]), label("C", &names[1])];
    if let Some(plot) =
        rank_plot(p("bcPlotTitle"), m("ecPlotAxis", &[("a", names[0].clone()), ("b", names[1].clone())]), plot_names, &meta["values"])
    {
        result["plots"] = json!([plot]);
    }
    finish("stat.dominant-cause.b-vs-c", &meta, result)
}

/// A paired comparison's or product/process search's result.
pub fn read_search(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>, process: bool) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let features = value["features"].as_array()?;
    let order: Vec<usize> = value["order"].as_array()?.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect();
    if features.is_empty() || order.len() != features.len() || order.iter().any(|&i| i >= features.len()) {
        return None;
    }
    let (good, bad) = (meta["good"].clone(), meta["bad"].clone());
    let side = |row: &Value| match row["high"].as_u64() {
        Some(0) => good.clone(),
        Some(1) => bad.clone(),
        _ => p("ecNeither"),
    };
    let confidence =
        |row: &Value| row["confidence"].as_f64().map_or_else(|| p("pcBelow"), |c| m("pcPercent", &[("level", num("percent", &json!(c)))]));
    let feature = if process { "psParameter" } else { "pcFeature" };
    let ranking: Vec<Vec<Value>> = order
        .iter()
        .map(|&i| {
            let row = &features[i];
            vec![
                name_of(&meta, i),
                row["good"]["median"].clone(),
                row["bad"]["median"].clone(),
                side(row),
                row["count"].clone(),
                row["p"].clone(),
                confidence(row),
            ]
        })
        .collect();
    let mut tables = vec![table(
        p(if process { "psRanking" } else { "pcRanking" }),
        &[
            (p(feature), "text"),
            (m("pcMedianOf", &[("group", good.clone())]), "sig6"),
            (m("pcMedianOf", &[("group", bad.clone())]), "sig6"),
            (p("pcHigher"), "text"),
            (p("ecCount"), "number"),
            (p("ecP"), "p"),
            (p("pcConfidence"), "text"),
        ],
        ranking,
    )];
    let counts: Vec<Vec<Value>> = order
        .iter()
        .map(|&i| {
            let row = &features[i];
            vec![
                name_of(&meta, i),
                row["good"]["n"].clone(),
                row["bad"]["n"].clone(),
                row["top"].clone(),
                row["bottom"].clone(),
                p(if row["exact"] == json!(true) { "pcExact" } else { "pcApprox" }),
            ]
        })
        .collect();
    tables.push(table(
        p("pcCounts"),
        &[
            (p(feature), "text"),
            (m("pcNOf", &[("group", good.clone())]), "count"),
            (m("pcNOf", &[("group", bad.clone())]), "count"),
            (p("ecAbove"), "number"),
            (p("ecBelow"), "number"),
            (p("pcChance"), "text"),
        ],
        counts,
    ));
    let readings = crate::views::plain::end_count::search_readings(&meta, &value);
    let (plain, details) = crate::views::plain::end_count::search_story(&meta, &value, process);
    let plots: Vec<Value> = order
        .iter()
        .filter(|&&i| f(&features[i]["count"]) > 0.0)
        .take(MOST_PLOTS)
        .filter_map(|&i| {
            rank_plot(
                m("pcPlotTitle", &[("name", name_of(&meta, i))]),
                m("pcValue", &[("name", name_of(&meta, i))]),
                [good.clone(), bad.clone()],
                &meta["values"][i],
            )
        })
        .collect();
    let mut result = json!({
        "plain": plain,
        "details": details,
        "decimals": 0,
        "tables": tables,
        "readings": readings,
        "glossary": glossary(&[("ecCountTerm", "glossaryEcCount"), ("pcConfidenceTerm", "glossaryPcConfidence")]),
    });
    if !plots.is_empty() {
        result["plots"] = json!(plots);
    }
    finish(if process { "stat.dominant-cause.product-process-search" } else { "stat.dominant-cause.paired-comparisons" }, &meta, result)
}
