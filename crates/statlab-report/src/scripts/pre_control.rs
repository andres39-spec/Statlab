//! Stat › Dominant-Cause Tools › Pre-Control (P5). The builder writes Show-code Python that applies
//! the rules as the Rust engine does (statlab-engine's `pre_control.rs`): the zones from the
//! specification, qualification by five greens in a row, two-piece samples in running, and the
//! chance of each decision for a normal process at Cpk 1.0, 1.33, 1.67 and 2.0 and at the readings'
//! own mean and standard deviation. Also the engine's input, and the reader that turns the engine's
//! output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::{data_decimals, variable_name};
use super::{Built, PythonScript, finite, values_of};

/// The most readings Pre-Control takes, as the engine's `MOST_READINGS`.
pub const MOST_READINGS: usize = 100_000;

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct PreControlSettings {
    pub column: usize,
    pub lsl: Option<f64>,
    pub usl: Option<f64>,
    pub target: Option<f64>,
}

const CODE: &str = r#"
from fractions import Fraction

from scipy.special import ndtr

MOST_READINGS = 100_000
QUALIFYING = 5
TABLE_CPKS = [1.0, 1.33, 1.67, 2.0]
inf = float("inf")


def finite(x):
    return x if x is not None and math.isfinite(x) else None


lsl, usl, target = finite(lsl), finite(usl), finite(target)
if lsl is None and usl is None:
    raise ValueError("Give at least one specification limit.")
if lsl is not None and usl is not None:
    if lsl >= usl:
        raise ValueError("The lower specification limit must be below the upper one.")
    if target is not None:
        raise ValueError("With both limits the zones come from the tolerance; leave the target out.")
    quarter = (usl - lsl) / 4
    if not math.isfinite(quarter) or quarter == 0:
        raise ValueError("The tolerance is too wide or too narrow to work with.")
    sides, center, anchor = "both", lsl + 2 * quarter, lsl
    lower_line, upper_line = lsl + quarter, usl - quarter
    # The limits and lines as offsets from the anchor, so the chances keep their digits far from 0.
    offsets = {"lsl": 0.0, "lower": quarter, "upper": 3 * quarter, "usl": 4 * quarter}
elif usl is not None:
    base = target if target is not None else 0.0
    if base >= usl:
        raise ValueError("With only an upper limit, the target (0 if none is given) must be below it.")
    half = (usl - base) / 2
    if not math.isfinite(half) or half == 0:
        raise ValueError("The tolerance is too wide or too narrow to work with.")
    sides, center, anchor = "upper", base, base
    lower_line, upper_line = None, base + half
    offsets = {"lsl": None, "lower": None, "upper": half, "usl": 2 * half}
else:
    if target is None or not target > lsl:
        raise ValueError("With only a lower limit, give a target above it.")
    half = (target - lsl) / 2
    if not math.isfinite(half) or half == 0:
        raise ValueError("The tolerance is too wide or too narrow to work with.")
    sides, center, anchor = "lower", target, lsl
    lower_line, upper_line = lsl + half, None
    offsets = {"lsl": 0.0, "lower": half, "upper": None, "usl": None}
if len(readings) > MOST_READINGS:
    raise ValueError(f"Pre-Control takes at most {MOST_READINGS} readings.")
present = [(i, x) for i, x in enumerate(readings) if finite(x) is not None]
if not present:
    raise ValueError("Give at least one reading.")


def written(x):
    """A value as it is written: the exact fraction of its shortest digits."""
    return None if x is None else Fraction(repr(x))


# The lines in exact fractions of the limits as written, so a reading written on a line lies on it
# (13.66 − 0.03 is 13.629999999999999 as doubles, 13.63 as written).
exact_lsl, exact_usl = written(lsl), written(usl)
if sides == "both":
    exact_lower, exact_upper = exact_lsl + (exact_usl - exact_lsl) / 4, exact_usl - (exact_usl - exact_lsl) / 4
elif sides == "upper":
    exact_lower, exact_upper = None, written(center) + (exact_usl - written(center)) / 2
else:
    exact_lower, exact_upper = exact_lsl + (written(center) - exact_lsl) / 2, None


def zone(x):
    """A reading's zone: on a pre-control line it is green, on a limit yellow."""
    if usl is not None and x > usl:
        return "redHigh"
    if lsl is not None and x < lsl:
        return "redLow"
    if exact_upper is not None and written(x) > exact_upper:
        return "yellowHigh"
    if exact_lower is not None and written(x) < exact_lower:
        return "yellowLow"
    return "green"


zones = [zone(x) if finite(x) is not None else None for x in readings]

# The rules, step by step.
steps = []
qualifying, count, last_yellow = True, 0, False
pairs, stretch, stretches = 0, 0, []
tally = {"qualified": 0, "continues": 0, "adjustments": 0, "stops": 0, "variationStops": 0, "qualificationAdjustments": 0}
k = 0
while k < len(present):
    if qualifying:
        i, x = present[k]
        z = zone(x)
        yellow, red = z.startswith("yellow"), z.startswith("red")
        side = None
        if red or (yellow and last_yellow):
            # A red, or a second yellow in a row: adjust, and qualify again.
            count, last_yellow, decision = 0, False, "adjust"
            tally["qualificationAdjustments"] += 1
            side = "high" if z.endswith("High") else "low"
        elif yellow:
            count, last_yellow, decision = 0, True, "restart"
        else:
            count += 1
            last_yellow = False
            if count == QUALIFYING:
                qualifying, stretch, decision = False, 0, "qualified"
                tally["qualified"] += 1
            else:
                decision = "count"
        steps.append({"phase": "qualification", "readings": [i], "decision": decision, "count": count, "side": side})
        k += 1
    else:
        if k + 1 >= len(present):
            steps.append({"phase": "running", "readings": [present[k][0]], "decision": "incomplete", "count": None, "side": None})
            break
        (i, a), (j, b) = present[k], present[k + 1]
        za, zb = zone(a), zone(b)
        pairs += 1
        stretch += 1
        side = None
        if za.startswith("red") or zb.startswith("red"):
            red = za if za.startswith("red") else zb
            decision, side = "stop", ("high" if red.endswith("High") else "low")
            tally["stops"] += 1
        elif za.startswith("yellow") and zb.startswith("yellow"):
            if za == zb:
                decision, side = "adjust", ("high" if za.endswith("High") else "low")
                tally["adjustments"] += 1
            else:
                decision = "stopVariation"
                tally["variationStops"] += 1
        else:
            decision = "continue"
            tally["continues"] += 1
        if decision != "continue":
            qualifying, count, last_yellow = True, 0, False
            stretches.append(stretch)
        steps.append({"phase": "running", "readings": [i, j], "decision": decision, "count": None, "side": side})
        k += 2


def between(a, b):
    """P(a < Z <= b) for a standard normal Z, from the tail where both bounds lie."""
    if a >= 0:
        return float(ndtr(-a) - ndtr(-b))
    if b <= 0:
        return float(ndtr(b) - ndtr(a))
    return float(1 - ndtr(a) - ndtr(-b))


def zone_chances(d, sigma):
    """The chance of each zone for a normal process whose mean is d from the anchor."""
    def z(x, missing):
        return missing if x is None else (x - d) / sigma
    l = z(offsets["lsl"], -inf)
    ll = z(offsets["lower"] if offsets["lower"] is not None else offsets["lsl"], -inf)
    ul = z(offsets["upper"] if offsets["upper"] is not None else offsets["usl"], inf)
    u = z(offsets["usl"], inf)
    return [between(ll, ul), between(l, ll), between(ul, u), float(ndtr(l)), float(ndtr(-u))]


def decision_chances(chances):
    g, yl, yh, rl, rh = chances
    r = rl + rh
    return {"pGreen": g, "pYellow": yl + yh, "pRed": r, "pContinue": g * g + 2 * g * (yl + yh),
            "pAdjust": yl * yl + yh * yh, "pStop": 2 * yl * yh + r * (2 - r), "pQualify": g ** QUALIFYING}


def line_near(d):
    """The pre-control line a drifting mean reaches first."""
    lo, hi = offsets["lower"], offsets["upper"]
    if lo is not None and hi is not None:
        return lo if d - lo < hi - d else hi
    return lo if lo is not None else hi


def row(cpk, d, sigma, own):
    r = decision_chances(zone_chances(d, sigma))
    r["pCatch"] = 1 - decision_chances(zone_chances(line_near(d), sigma))["pContinue"]
    r.update({"cpk": cpk, "own": own, "mean": anchor + d, "sigma": sigma})
    return r


middle = 0.0 if sides == "upper" else 2 * offsets["lower"]


def spread(cpk):
    if sides == "both":
        return offsets["usl"] / (6 * cpk)
    if sides == "upper":
        return offsets["usl"] / (3 * cpk)
    return middle / (3 * cpk)


table = [row(cpk, middle, spread(cpk), False) for cpk in TABLE_CPKS]
values = [x for _, x in present]
estimate = None
if len(values) >= 2:
    # The mean and standard deviation from the departures from the first reading.
    origin = values[0]
    departures = [v - origin for v in values]
    shift = math.fsum(departures) / len(values)
    sd = math.sqrt(math.fsum((x - shift) ** 2 for x in departures) / (len(values) - 1))
    if sd > 0 and math.isfinite(sd):
        d = (origin - anchor) + shift
        if sides == "both":
            cpk = min(offsets["usl"] - d, d) / (3 * sd)
        elif sides == "upper":
            cpk = (offsets["usl"] - d) / (3 * sd)
        else:
            cpk = d / (3 * sd)
        estimate = {"n": len(values), "mean": origin + shift, "sd": sd, "cpk": cpk}
        own = row(cpk, d, sd, True)
        own["mean"] = origin + shift
        table.append(own)

result = {
    "sides": sides, "lsl": lsl, "usl": usl, "center": center, "lowerLine": lower_line, "upperLine": upper_line,
    "zones": zones, "steps": steps, "readings": len(present),
    "greens": zones.count("green"),
    "yellows": sum(1 for z in zones if z is not None and z.startswith("yellow")),
    "reds": sum(1 for z in zones if z is not None and z.startswith("red")),
    "qualified": tally["qualified"], "pairs": pairs, "continues": tally["continues"],
    "adjustments": tally["adjustments"], "stops": tally["stops"], "variationStops": tally["variationStops"],
    "qualificationAdjustments": tally["qualificationAdjustments"], "stretches": stretches,
    "pairsBetween": sum(stretches) / len(stretches) if stretches else None,
    "running": not qualifying, "count": count if qualifying else None,
    "estimate": estimate, "table": table,
}
for s in steps:
    print(s["phase"], [i + 1 for i in s["readings"]], s["decision"])
for r in table:
    print(f"Cpk {r['cpk']:.4g}: a pair continues {100 * r['pContinue']:.4g}% of the time, five greens first {100 * r['pQualify']:.4g}%")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

/// The run of Pre-Control: its Python, its meta and the engine's input.
pub fn pre_control_script(worksheet: &Worksheet, settings: &PreControlSettings) -> Result<Built, String> {
    let cells = values_of(worksheet, settings.column);
    if cells.len() > MOST_READINGS {
        return Err(format!("Pre-Control takes at most {MOST_READINGS} readings."));
    }
    let readings: Vec<Option<f64>> = cells.iter().map(finite).collect();
    let name = variable_name(worksheet, settings.column);
    let mut code =
        "# Pre-Control, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3 and SciPy.\nimport math\n\n".to_owned();
    code.push_str(&format!(
        "# {}: the readings in production order, None where one is missing.\nreadings = [{}]\nlsl, usl = {}, {}\ntarget = {}  # with one limit, the best value (0 for an upper limit alone if None)\n",
        name.replace('\n', " "),
        readings.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "),
        number_or_none(settings.lsl),
        number_or_none(settings.usl),
        number_or_none(settings.target),
    ));
    code.push_str(CODE);
    let input = json!({ "readings": readings, "lsl": settings.lsl, "usl": settings.usl, "target": settings.target });
    let meta = json!({ "name": name, "readings": readings, "decimals": data_decimals(cells.iter()) });
    Ok(Built { script: PythonScript { code, packages: vec!["scipy"] }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn zone_word(zone: &Value) -> Value {
    p(match zone.as_str() {
        Some("green") => "pcGreen",
        Some("yellowLow") => "pcYellowLow",
        Some("yellowHigh") => "pcYellowHigh",
        Some("redLow") => "pcRedLow",
        Some("redHigh") => "pcRedHigh",
        _ => "pcMissing",
    })
}

fn decision_word(step: &Value) -> Value {
    let side = step["side"].as_str() == Some("high");
    match step["decision"].as_str() {
        Some("count") => m("pcDoCount", &[("count", json!({ "f": "count", "v": step["count"] }))]),
        Some("qualified") => p("pcDoQualified"),
        Some("restart") => p("pcDoRestart"),
        Some("adjust") if step["phase"] == "qualification" => p(if side { "pcDoAdjustQualHigh" } else { "pcDoAdjustQualLow" }),
        Some("adjust") => p(if side { "pcDoAdjustHigh" } else { "pcDoAdjustLow" }),
        Some("stop") => p(if side { "pcDoStopHigh" } else { "pcDoStopLow" }),
        Some("stopVariation") => p("pcDoStopVariation"),
        Some("incomplete") => p("pcDoIncomplete"),
        _ => p("pcDoContinue"),
    }
}

/// A chance as a percentage.
fn pct(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(v * 100.0))
}

/// Pre-Control's result, from the engine's output and the builder's meta.
pub fn read_pre_control(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let zones = value["zones"].as_array()?;
    let steps = value["steps"].as_array()?;
    let table_rows = value["table"].as_array()?;
    if zones.is_empty() || steps.is_empty() || table_rows.len() < 4 {
        return None;
    }
    // The readings, back from the zones' places.
    let readings: Vec<Value> = meta["readings"].as_array().cloned().unwrap_or_default();

    // The zones.
    let mut limits = Vec::new();
    for (key, field) in [("pcLsl", "lsl"), ("pcLowerLine", "lowerLine"), ("pcUpperLine", "upperLine"), ("pcUsl", "usl")] {
        if value[field].is_number() {
            limits.push(vec![p(key), value[field].clone()]);
        }
    }
    if value["sides"] != "both" {
        limits.push(vec![p(if value["sides"] == "upper" { "pcTargetUpper" } else { "pcTargetLower" }), value["center"].clone()]);
    }
    let mut tables = vec![table(p("pcZones"), &[(p("pcItem"), "text"), (p("preValue"), "stat")], limits)];

    // The counts.
    let count = |field: &str| value[field].clone();
    let mut counts = vec![
        vec![p("pcReadings"), count("readings")],
        vec![p("pcGreens"), count("greens")],
        vec![p("pcYellows"), count("yellows")],
        vec![p("pcReds"), count("reds")],
        vec![p("pcQualifiedTimes"), count("qualified")],
        vec![p("pcQualAdjustments"), count("qualificationAdjustments")],
        vec![p("pcPairs"), count("pairs")],
        vec![p("pcContinues"), count("continues")],
        vec![p("pcAdjustments"), count("adjustments")],
        vec![p("pcStops"), count("stops")],
        vec![p("pcVariationStops"), count("variationStops")],
    ];
    if value["pairsBetween"].is_number() {
        counts.push(vec![p("pcPairsBetween"), value["pairsBetween"].clone()]);
    }
    tables.push(table(p("preCounts"), &[(p("pcItem"), "text"), (p("preValue"), "sig6")], counts));

    // The steps.
    let step_rows: Vec<Vec<Value>> = steps
        .iter()
        .enumerate()
        .map(|(k, step)| {
            let places: Vec<usize> =
                step["readings"].as_array().map(|r| r.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default();
            let reading = |n: usize| places.get(n).map_or(Value::Null, |&i| readings.get(i).cloned().unwrap_or(Value::Null));
            let zone = |n: usize| places.get(n).map_or(json!(""), |&i| zone_word(&zones[i]));
            vec![
                json!((k + 1) as f64),
                p(if step["phase"] == "qualification" { "pcPhaseQualification" } else { "pcPhaseRunning" }),
                json!(places.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(", ")),
                reading(0),
                zone(0),
                reading(1),
                zone(1),
                decision_word(step),
            ]
        })
        .collect();
    tables.push(table(
        p("pcSteps"),
        &[
            (p("pcStep"), "count"),
            (p("pcPhase"), "text"),
            (p("pcRows"), "text"),
            (p("pcFirst"), "data"),
            (p("pcFirstZone"), "text"),
            (p("pcSecond"), "data"),
            (p("pcSecondZone"), "text"),
            (p("pcDecision"), "text"),
        ],
        step_rows,
    ));

    // The chances.
    let chance_rows: Vec<Vec<Value>> = table_rows
        .iter()
        .map(|r| {
            vec![
                m(if r["own"] == json!(true) { "pcOwnCpk" } else { "pcCenteredCpk" }, &[("cpk", json!({ "f": "fixed2", "v": r["cpk"] }))]),
                r["mean"].clone(),
                r["sigma"].clone(),
                pct(&r["pGreen"]),
                pct(&r["pYellow"]),
                pct(&r["pRed"]),
                pct(&r["pContinue"]),
                pct(&r["pAdjust"]),
                pct(&r["pStop"]),
                pct(&r["pQualify"]),
                pct(&r["pCatch"]),
            ]
        })
        .collect();
    tables.push(table(
        p("pcChances"),
        &[
            (p("pcProcess"), "text"),
            (p("pcMean"), "sig6"),
            (p("pcSd"), "sig6"),
            (p("pcPGreen"), "sig4"),
            (p("pcPYellow"), "sig4"),
            (p("pcPRed"), "sig4"),
            (p("pcPContinue"), "sig4"),
            (p("pcPAdjust"), "sig4"),
            (p("pcPStop"), "sig4"),
            (p("pcPQualify"), "sig4"),
            (p("pcPCatch"), "sig4"),
        ],
        chance_rows,
    ));

    // The chart.
    let qualified: Vec<usize> =
        steps.iter().filter(|s| s["decision"] == "qualified").filter_map(|s| s["readings"][0].as_u64().map(|i| i as usize)).collect();
    let signals: Vec<usize> = steps
        .iter()
        .filter(|s| matches!(s["decision"].as_str(), Some("adjust" | "stop" | "stopVariation")))
        .flat_map(|s| s["readings"].as_array().cloned().unwrap_or_default())
        .filter_map(|i| i.as_u64().map(|i| i as usize))
        .filter(|&i| zones[i].as_str().is_some_and(|z| z != "green"))
        .collect();
    let name = meta["name"].clone();
    let chart = json!({
        "title": m("pcChart", &[("name", name)]),
        "xTitle": p("pcReading"),
        "yTitle": m("pcValueOf", &[("name", meta["name"].clone())]),
        "key": p("pcKey"),
        "names": [p("pcZoneGreen"), p("pcZoneYellow"), p("pcZoneRed")],
        "lines": [p("pcLineLsl"), p("pcLineLower"), p("pcLineUpper"), p("pcLineUsl")],
        "values": readings,
        "zones": zones,
        "lsl": value["lsl"],
        "usl": value["usl"],
        "lowerLine": value["lowerLine"],
        "upperLine": value["upperLine"],
        "qualified": qualified,
        "signals": signals,
    });

    let readings_text = crate::views::plain::pre_control::pre_control_readings(&meta, &value);
    let (plain, details) = crate::views::plain::pre_control::pre_control_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.dominant-cause.pre-control",
        "plain": plain,
        "details": details,
        "decimals": meta["decimals"],
        "tables": tables,
        "zones": [chart],
        "readings": readings_text,
        "glossary": glossary(&[("pcGlossZones", "glossaryPcZones"), ("pcGlossQualify", "glossaryPcQualify"), ("pcGlossPair", "glossaryPcPair")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
