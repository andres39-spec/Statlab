//! Stat › Dominant-Cause Tools › Components search and Variables search (P5). The Show-code Python
//! that works a search out as the Rust engine does (statlab-engine's `dominant_search.rs`): stage
//! 1's medians, D, d and D/d, the decision limits median ± t(0.975, 2(m − 1))·d/d₂*, each swap's
//! verdict, each member's, and the factorial of the important members over every result. Also the
//! engine's input, and the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::{CellValue, Value as Cell, Worksheet};

use super::basic_tests::{glossary, m, p, table};
use super::control_python::RANGE_CONSTANTS;
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The settings as the builder takes them: the columns of each run's stage, what was swapped, and
/// the best-built and worst-built results.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchSettings {
    /// "components" or "variables".
    pub kind: String,
    pub stage: usize,
    pub name: usize,
    pub best: usize,
    pub worst: usize,
}

const CODE: &str = r#"
${RANGE_CONSTANTS}


def members_of(name):
    """The members a swap names: its text split at +, commas, semicolons and &."""
    return [part.strip() for part in re.split(r"[+,;&]", name) if part.strip()]


def median(values):
    return float(np.median(np.array(values, dtype=float)))


def place(x, band, toward_low):
    """Where a result lies against its own band: inside, toward the other unit, or away from it."""
    if x is None:
        return "missing"
    if band[0] <= x <= band[1]:
        return "inside"
    return "toward" if (x < band[0]) == toward_low else "away"


kept = [(row, r) for row, r in enumerate(runs) if r[0] is not None or r[2] is not None or r[3] is not None]
if any(r[0] not in (1, 2, 3) for _, r in kept):
    raise ValueError("Each run's stage must be 1, 2 or 3.")
first = [r for _, r in kept if r[0] == 1]
if any(r[2] is None or r[3] is None for r in first):
    raise ValueError("Each stage 1 run needs both results, the best one's and the worst one's.")
best = [r[2] for r in first]
worst = [r[3] for r in first]
m = len(best)
if not 2 <= m <= 10:
    raise ValueError("Stage 1 needs from 2 to 10 runs.")

# Stage 1: the gap between the medians against the noise of a rebuild.
median_best, median_worst = median(best), median(worst)
range_best, range_worst = max(best) - min(best), max(worst) - min(worst)
higher_better = median_best >= median_worst
big_d = abs(median_best - median_worst)
small_d = (range_best + range_worst) / 2
if not (math.isfinite(big_d) and math.isfinite(small_d)):
    raise ValueError("A result is too large to work with.")
ratio = big_d / small_d if small_d > 0 else math.inf
separated = min(best) > max(worst) if higher_better else max(best) < min(worst)
passes = separated and ratio >= 1.25

# The decision limits: each median ± t(0.975, 2(m − 1)) · d / d2*, d2* = √(d2² + d3²/2).
d2, d3 = range_constants(m)
d2_star = math.sqrt(d2 * d2 + d3 * d3 / 2)
df = 2 * (m - 1)
t = float(stats.t.ppf(0.975, df))
sigma = small_d / d2_star
half = t * sigma
best_band = [median_best - half, median_best + half]
worst_band = [median_worst - half, median_worst + half]
bands_overlap = best_band[0] <= worst_band[1] and worst_band[0] <= best_band[1]

# Each swap's verdict.
items, keys, swaps, swapped = [], [], [], []
for row, r in kept:
    if r[0] == 1:
        continue
    name = (r[1] or "").strip()
    names = members_of(name)
    if not names:
        raise ValueError("Each swap (stage 2 or 3) needs the name of what was swapped.")
    members = []
    for member in names:
        key = member.lower()
        if key not in keys:
            keys.append(key)
            items.append(member)
        if keys.index(key) not in members:
            members.append(keys.index(key))
    b, w = r[2], r[3]
    best_place, worst_place = place(b, best_band, higher_better), place(w, worst_band, not higher_better)
    best_reversed = b is not None and (b <= worst_band[1] if higher_better else b >= worst_band[0])
    worst_reversed = w is not None and (w >= best_band[0] if higher_better else w <= best_band[1])
    # Inside both bands first: where the bands overlap, a result inside its own band is no reversal.
    if "missing" in (best_place, worst_place):
        verdict = "unknown"
    elif best_place == worst_place == "inside":
        verdict = "unimportant"
    elif best_place == worst_place == "toward" and best_reversed and worst_reversed:
        verdict = "dominant"
    else:
        verdict = "important"
    swaps.append({"row": row, "stage": r[0], "name": name, "members": members, "best": b, "worst": w,
                  "bestPlace": best_place, "worstPlace": worst_place, "verdict": verdict})
    swapped.append((r[0], members, verdict, b, w))
if len(items) > 100:
    raise ValueError("A search takes at most 100 different things swapped.")


def reproduced(i, group, sub):
    """Whether a smaller swap inside a group, without member i, gave both of the group's results
    within the decision limits' half-width."""
    (gs, gm, _, gb, gw), (ss, sm, _, sb, sw) = group, sub
    return (gs == 2 and ss == 2 and i in gm and i not in sm and len(sm) < len(gm) and set(sm) <= set(gm)
            and None not in (gb, gw, sb, sw) and abs(sb - gb) <= half and abs(sw - gw) <= half)


# Each member's verdict.
order = ["unknown", "unimportant", "important", "dominant"]
verdicts = []
for i in range(len(items)):
    alone = [v for s, mem, v, _, _ in swapped if s == 2 and mem == [i]]
    top = max(alone, key=order.index) if alone else None
    if top is not None and top != "unknown":
        verdicts.append(top)
    elif any(s == 2 and i in mem and v == "unimportant" for s, mem, v, _, _ in swapped):
        verdicts.append("cleared")
    elif any(reproduced(i, g, sub) for g in swapped for sub in swapped):
        verdicts.append("cleared")
    elif alone:
        verdicts.append("unknown")
    elif any(s == 2 and i in mem for s, mem, _, _, _ in swapped):
        verdicts.append("unresolved")
    else:
        verdicts.append("capping")
important = [i for i, v in enumerate(verdicts) if v in ("important", "dominant")]

# Only the swaps whose every member has a verdict of its own enter the factorial.
unsure = {i for i, v in enumerate(verdicts) if v in ("unknown", "unresolved", "capping")}
left_out = sum(1 for _, mem, _, _, _ in swapped if unsure & set(mem))
swapped = [s for s in swapped if not unsure & set(s[1])]

# The factorial of the important members over every result: each cell from the best (bit set) or
# the worst unit for each member.
factorial = None
k = len(important)
if 0 < k <= 4:
    cells = 1 << k
    results = [[] for _ in range(cells)]
    results[cells - 1] += best
    results[0] += worst
    for _, mem, _, b, w in swapped:
        cell = sum(1 << j for j, f in enumerate(important) if f in mem)
        if b is not None:
            results[(cells - 1) & ~cell].append(b)
        if w is not None:
            results[cell].append(w)
    means = [math.fsum(r) / len(r) if r else None for r in results]
    complete = all(x is not None for x in means)
    effects = []
    if complete:
        scale = 1 << (k - 1)
        spread = math.sqrt(math.fsum(1 / len(r) for r in results))
        for term in range(1, cells):
            total = math.fsum((1 if bin(term & ~c).count("1") % 2 == 0 else -1) * means[c] for c in range(cells))
            effect = total / scale
            se = sigma * spread / scale
            tt = effect / se if se > 0 and math.isfinite(se) else None
            effects.append({"term": [j for j in range(k) if term >> j & 1], "effect": effect, "se": se, "t": tt,
                            "p": 2 * float(stats.t.sf(abs(tt), df)) if tt is not None else None})
    factorial = {"factors": important, "tooMany": False, "complete": complete,
                 "cells": [{"levels": [bool(c >> j & 1) for j in range(k)], "n": len(results[c]), "mean": means[c]} for c in range(cells)],
                 "missing": sum(x is None for x in means), "leftOut": left_out, "effects": effects}
elif k > 4:
    factorial = {"factors": important, "tooMany": True, "leftOut": left_out}

result = {
    "kind": kind, "readings": m, "best": best, "worst": worst, "medianBest": median_best, "medianWorst": median_worst,
    "rangeBest": range_best, "rangeWorst": range_worst, "higherBetter": higher_better, "bigD": big_d, "smallD": small_d,
    "ratio": ratio if math.isfinite(ratio) else None, "ratioNeeded": 1.25, "separated": separated, "passes": passes,
    "d2": d2_star, "df": df, "t": t, "sigma": sigma, "halfWidth": half, "bestLimits": best_band, "worstLimits": worst_band,
    "bandsOverlap": bands_overlap, "swaps": swaps, "items": items, "itemVerdicts": verdicts, "important": important,
    "dominant": [i for i, v in enumerate(verdicts) if v == "dominant"], "factorial": factorial,
}
print(f"D = {big_d:.6g}, d = {small_d:.6g}, D/d = {ratio:.4g}: stage 1 {'passes' if passes else 'does not pass'}")
print(f"Decision limits: best {best_band[0]:.6g} to {best_band[1]:.6g}, worst {worst_band[0]:.6g} to {worst_band[1]:.6g}")
for item, verdict in zip(items, verdicts):
    print(f"  {item}: {verdict}")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// A cell as text: its text, or its number as JavaScript writes it.
pub(super) fn cell_text(cell: Option<&CellValue>) -> Option<String> {
    match cell? {
        Some(Cell::Text(text)) => Some(text.clone()),
        Some(Cell::Number(x)) => Some(js::number_to_string(*x)),
        None => None,
    }
}

/// A run as the worksheet gives it: its stage, what was swapped and the two results.
type Run = (Option<f64>, Option<String>, Option<f64>, Option<f64>);

/// The run of a components search or a variables search: its Python, its meta and the engine's input.
pub fn search_script(worksheet: &Worksheet, settings: &SearchSettings) -> Result<Built, String> {
    let (stage, name, best, worst) = (
        values_of(worksheet, settings.stage),
        values_of(worksheet, settings.name),
        values_of(worksheet, settings.best),
        values_of(worksheet, settings.worst),
    );
    let rows = stage.len().max(name.len()).max(best.len()).max(worst.len());
    let number = |column: &[CellValue], row: usize| column.get(row).and_then(finite);
    let runs: Vec<Run> =
        (0..rows).map(|row| (number(stage, row), cell_text(name.get(row)), number(best, row), number(worst, row))).collect();
    let title = if settings.kind == "variables" { "Variables search" } else { "Components search" };
    let literal = runs
        .iter()
        .map(|(s, n, b, w)| {
            format!(
                "    ({}, {}, {}, {}),",
                number_or_none(*s),
                n.as_deref().map_or_else(|| "None".to_owned(), super::json_text),
                number_or_none(*b),
                number_or_none(*w)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let names = [settings.stage, settings.name, settings.best, settings.worst].map(|index| variable_name(worksheet, index));
    let mut code = format!(
        "# {title}, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport math\nimport re\n\nimport numpy as np\nfrom scipy import stats\n\nkind = {}\n# Each run: its stage (1 the best and worst as built and rebuilt, 2 a swap, 3 the capping run),\n# what was swapped, and the results of the best-built ({}) and worst-built ({}) unit.\nruns = [\n{literal}\n]\n",
        super::json_text(&settings.kind),
        names[2].replace('\n', " "),
        names[3].replace('\n', " "),
    );
    code.push_str(&super::fill(CODE, &[("RANGE_CONSTANTS", RANGE_CONSTANTS)]));
    let labels: Vec<String> = runs.iter().enumerate().map(|(row, run)| run.1.clone().unwrap_or_else(|| format!("{}", row + 1))).collect();
    let input = json!({
        "kind": settings.kind,
        "runs": runs.iter().map(|(s, n, b, w)| json!({ "stage": s, "name": n, "best": b, "worst": w })).collect::<Vec<_>>(),
    });
    let meta = json!({
        "kind": settings.kind,
        "names": names,
        "labels": labels,
        "decimals": data_decimals(best.iter().chain(worst.iter())),
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

fn text(value: &str) -> Value {
    super::basic_tests::m("testText", &[("text", json!(value))])
}

/// A components search's or variables search's result, from the engine's output and the builder's meta.
pub fn read_search(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let variables = meta["kind"] == "variables";
    let command = if variables { "stat.dominant-cause.variables-search" } else { "stat.dominant-cause.components-search" };
    let (best, worst, swaps, items) =
        (value["best"].as_array()?, value["worst"].as_array()?, value["swaps"].as_array()?, value["items"].as_array()?);
    let verdicts = value["itemVerdicts"].as_array()?;
    if best.len() != worst.len() || verdicts.len() != items.len() {
        return None;
    }
    let (best_head, worst_head) = (text(meta["names"][2].as_str()?), text(meta["names"][3].as_str()?));

    // Stage 1.
    let stage_rows: Vec<Vec<Value>> =
        (0..best.len()).map(|i| vec![json!((i + 1).to_string()), best[i].clone(), worst[i].clone()]).collect();
    let mut tables = vec![table(
        p(if variables { "csStage1Variables" } else { "csStage1Components" }),
        &[(p("csRun"), "text"), (best_head.clone(), "stat"), (worst_head.clone(), "stat")],
        stage_rows,
    )];
    let summary = vec![
        vec![p("csMedianBest"), value["medianBest"].clone()],
        vec![p("csMedianWorst"), value["medianWorst"].clone()],
        vec![p("csRangeBest"), value["rangeBest"].clone()],
        vec![p("csRangeWorst"), value["rangeWorst"].clone()],
        vec![p("csBigD"), value["bigD"].clone()],
        vec![p("csSmallD"), value["smallD"].clone()],
        vec![p("csRatio"), value["ratio"].clone()],
        vec![p("csD2"), value["d2"].clone()],
        vec![p("csDf"), value["df"].clone()],
        vec![p("csT"), value["t"].clone()],
        vec![p("csSigma"), value["sigma"].clone()],
        vec![p("csBestLower"), value["bestLimits"][0].clone()],
        vec![p("csBestUpper"), value["bestLimits"][1].clone()],
        vec![p("csWorstLower"), value["worstLimits"][0].clone()],
        vec![p("csWorstUpper"), value["worstLimits"][1].clone()],
    ];
    tables.push(table(p("csSummary"), &[(p("csItem"), "text"), (p("csValue"), "sig6")], summary));

    // The swaps.
    let place = |place: &Value| {
        p(match place.as_str() {
            Some("inside") => "csInside",
            Some("toward") => "csToward",
            Some("away") => "csAway",
            _ => "csMissing",
        })
    };
    let verdict = |verdict: &Value| {
        p(match verdict.as_str() {
            Some("dominant") => "csDominant",
            Some("important") => "csImportant",
            Some("unimportant") => "csUnimportant",
            Some("cleared") => "csCleared",
            Some("unresolved") => "csUnresolved",
            Some("capping") => "csCappingOnly",
            _ => "csUnknown",
        })
    };
    if !swaps.is_empty() {
        let rows: Vec<Vec<Value>> = swaps
            .iter()
            .map(|swap| {
                let capping = swap["stage"] == json!(3);
                vec![
                    p(if capping { "csStageCapping" } else { "csStageSwap" }),
                    text(swap["name"].as_str().unwrap_or("")),
                    swap["best"].clone(),
                    place(&swap["bestPlace"]),
                    swap["worst"].clone(),
                    place(&swap["worstPlace"]),
                    if capping && swap["verdict"] == "dominant" { p("csConfirmed") } else { verdict(&swap["verdict"]) },
                ]
            })
            .collect();
        tables.push(table(
            p(if variables { "csSwapsVariables" } else { "csSwapsComponents" }),
            &[
                (p("csStage"), "text"),
                (p(if variables { "csSwappedVariables" } else { "csSwappedComponents" }), "text"),
                (best_head.clone(), "stat"),
                (p("csPlace"), "text"),
                (worst_head.clone(), "stat"),
                (p("csPlace"), "text"),
                (p("csVerdict"), "text"),
            ],
            rows,
        ));
        let rows: Vec<Vec<Value>> =
            items.iter().zip(verdicts).map(|(item, v)| vec![text(item.as_str().unwrap_or("")), verdict(v)]).collect();
        tables.push(table(
            p("csItems"),
            &[(p(if variables { "csVariable" } else { "csComponent" }), "text"), (p("csVerdict"), "text")],
            rows,
        ));
    }

    // The factorial of the important members.
    let factorial = &value["factorial"];
    if factorial["complete"] == json!(true) {
        let factors = indices(&factorial["factors"]);
        let factor_name = |j: usize| items.get(factors[j]).and_then(Value::as_str).unwrap_or("").to_owned();
        let (from_best, from_worst) = if variables { ("csLevelBest", "csLevelMarginal") } else { ("csLevelBestUnit", "csLevelWorstUnit") };
        let mut columns: Vec<(Value, &str)> = (0..factors.len()).map(|j| (text(&factor_name(j)), "text")).collect();
        columns.extend([(p("testN"), "count"), (p("csMean"), "stat")]);
        let rows: Vec<Vec<Value>> = factorial["cells"]
            .as_array()?
            .iter()
            .rev()
            .map(|cell| {
                let mut row: Vec<Value> = cell["levels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|level| p(if level == &json!(true) { from_best } else { from_worst }))
                    .collect();
                row.extend([cell["n"].clone(), cell["mean"].clone()]);
                row
            })
            .collect();
        tables.push(table(p("csCells"), &columns, rows));
        let rows: Vec<Vec<Value>> = factorial["effects"]
            .as_array()?
            .iter()
            .map(|effect| {
                let term: Vec<String> = indices(&effect["term"]).into_iter().map(factor_name).collect();
                vec![text(&term.join(" × ")), effect["effect"].clone(), effect["se"].clone(), effect["t"].clone(), effect["p"].clone()]
            })
            .collect();
        tables.push(table(
            p("csEffects"),
            &[(p("csTerm"), "text"), (p("csEffect"), "stat"), (p("csSe"), "stat"), (p("csTStat"), "sig4"), (p("csP"), "p")],
            rows,
        ));
    }

    // The chart: every result against both decision bands, run by run.
    let mut best_ys: Vec<Value> = best.clone();
    let mut worst_ys: Vec<Value> = worst.clone();
    for swap in swaps {
        best_ys.push(swap["best"].clone());
        worst_ys.push(swap["worst"].clone());
    }
    let count = best_ys.len();
    let xs: Vec<f64> = (1..=count).map(|x| x as f64).collect();
    let marks: Vec<Value> =
        xs.iter().zip(&best_ys).chain(xs.iter().zip(&worst_ys)).filter_map(|(x, y)| y.as_f64().map(|y| json!([x, y]))).collect();
    let ends = vec![1.0, count as f64];
    let band = |y: &Value| vec![y.clone(); 2];
    let curves = vec![json!({
        "title": m(if variables { "csChartVariables" } else { "csChartComponents" }, &[]),
        "xTitle": p("csRunNumber"),
        "yTitle": p("csResult"),
        "fitY": true,
        "series": [
            { "name": best_head, "xs": xs, "ys": best_ys, "color": 0 },
            { "name": worst_head, "xs": xs, "ys": worst_ys, "color": 1 },
            { "name": p("csBestBand"), "xs": ends, "ys": band(&value["bestLimits"][0]), "dashed": true, "color": 0 },
            { "name": "", "xs": ends, "ys": band(&value["bestLimits"][1]), "dashed": true, "color": 0 },
            { "name": p("csWorstBand"), "xs": ends, "ys": band(&value["worstLimits"][0]), "dashed": true, "color": 1 },
            { "name": "", "xs": ends, "ys": band(&value["worstLimits"][1]), "dashed": true, "color": 1 },
        ],
        "marks": marks,
        "key": m("csChartKey", &[("runs", json!(best.len().to_string()))]),
    })];

    let readings = crate::views::plain::dominant_cause::search_readings(&meta, &value);
    let (plain, details) = crate::views::plain::dominant_cause::search_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": command,
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "curves": curves,
        "readings": readings,
        "glossary": glossary(&[
            ("csGlossBigD", "csGlossBigDText"),
            ("csGlossSmallD", "csGlossSmallDText"),
            ("csGlossLimits", "csGlossLimitsText"),
            ("csGlossDominant", "csGlossDominantText"),
            ("csGlossCapping", "csGlossCappingText"),
        ]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
