//! Stat › Quality Tools › OEE calculator (P5). The builder writes Show-code Python that works out
//! overall equipment effectiveness as the Rust engine does (statlab-engine's `oee.rs`): each row's
//! run time, net run time and fully productive time, availability, performance, quality and OEE,
//! the six big losses, and the overall figures from the summed times. Also the engine's input, and
//! the reader that turns the engine's output into a "test" result.

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::{glossary, m, p, table};
use super::descriptive::variable_name;
use super::{Built, PythonScript, finite, json_text, values_of};

/// The most rows the calculator takes, as the engine's `MOST_ROWS`.
pub const MOST_ROWS: usize = 100_000;

/// The numbers of one set typed in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OeeNumbers {
    pub planned: Option<f64>,
    pub downtime: Option<f64>,
    pub breakdowns: Option<f64>,
    pub setups: Option<f64>,
    pub small_stops: Option<f64>,
    pub total: Option<f64>,
    pub good: Option<f64>,
    pub startup_rejects: Option<f64>,
}

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct OeeSettings {
    /// "columns" or "numbers".
    pub entry: String,
    pub labels: Option<usize>,
    pub planned: Option<usize>,
    pub downtime: Option<usize>,
    pub breakdowns: Option<usize>,
    pub setups: Option<usize>,
    pub small_stops: Option<usize>,
    pub cycle: Option<usize>,
    pub cycle_value: Option<f64>,
    pub total: Option<usize>,
    pub good: Option<usize>,
    pub startup_rejects: Option<usize>,
    pub numbers: OeeNumbers,
    pub time_unit: String,
    pub cycle_unit: String,
}

const CODE: &str = r#"
MOST_ROWS = 100_000
UNIT = {"seconds": 1.0, "minutes": 60.0, "hours": 3600.0}

if time_unit not in UNIT or cycle_unit not in UNIT:
    raise ValueError("The time units are seconds, minutes or hours.")
if downtime is not None and (breakdowns is not None or setups is not None):
    raise ValueError("Give the downtime or its breakdowns and setups, not both.")
n = len(planned)
optional = [downtime, breakdowns, setups, small_stops, startup_rejects]
if any(len(c) != n for c in (cycle, total, good)) or any(c is not None and len(c) != n for c in optional):
    raise ValueError("The columns must have the same number of rows.")
if n > MOST_ROWS:
    raise ValueError(f"The calculator takes at most {MOST_ROWS} rows.")


def finite(x):
    return x if x is not None and math.isfinite(x) else None


def cell(column, i):
    """An optional column's cell: None without the column, 0 where its cell is empty."""
    if column is None:
        return None
    return finite(column[i]) if finite(column[i]) is not None else 0.0


rows, left_out = [], []
for i in range(n):
    p, c, t, g = finite(planned[i]), finite(cycle[i]), finite(total[i]), finite(good[i])
    if None in (p, c, t, g):
        left_out.append(i)
        continue
    at = i + 1
    if p <= 0:
        raise ValueError(f"In row {at}, the planned time must be above 0.")
    b, s, d, small, startup = (cell(col, i) for col in (breakdowns, setups, downtime, small_stops, startup_rejects))
    if any(x is not None and x < 0 for x in (b, s, d, small, startup)):
        raise ValueError(f"In row {at}, a loss must be 0 or more.")
    down = d if d is not None else (b or 0.0) + (s or 0.0)
    run = p - down
    if run <= 0:
        raise ValueError(f"In row {at}, the downtime takes the whole planned time or more.")
    if c <= 0:
        raise ValueError(f"In row {at}, the ideal cycle time must be above 0.")
    if t <= 0:
        raise ValueError(f"In row {at}, the total count must be above 0.")
    if not 0 <= g <= t:
        raise ValueError(f"In row {at}, the good count must lie between 0 and the total count.")
    if startup is not None and startup > t - g:
        raise ValueError(f"In row {at}, the startup rejects are more than all the rejects.")
    if small is not None and small > run:
        raise ValueError(f"In row {at}, the small stops take more than the run time.")

    def in_time(count):
        """A count of parts at the ideal cycle time, in the time unit."""
        return c * count * UNIT[cycle_unit] / UNIT[time_unit]

    net, fully = in_time(t), in_time(g)
    if not all(math.isfinite(x) for x in (net, fully, run)):
        raise ValueError(f"In row {at}, the numbers are too large to work with.")
    rows.append({"index": i, "planned": p, "breakdowns": b, "setups": s, "downtime": down, "run": run, "net": net,
                 "small": small, "startup": in_time(startup) if startup is not None else None,
                 "qualityLoss": in_time(t - g), "fully": fully, "total": t, "good": g})
if not rows:
    raise ValueError("Give at least one row with the planned time, the ideal cycle time and the total and good counts.")
split = downtime is None and (breakdowns is not None or setups is not None)


def figures(t):
    speed = t["run"] - t["net"]
    return {
        "planned": t["planned"], "breakdowns": t["breakdowns"], "setups": t["setups"], "downtime": t["downtime"],
        "run": t["run"], "smallStops": t["small"], "reducedSpeed": speed - t["small"] if t["small"] is not None else None,
        "speedLoss": speed, "net": t["net"], "startupLoss": t["startup"],
        "productionLoss": t["qualityLoss"] - t["startup"] if t["startup"] is not None else None,
        "qualityLoss": t["qualityLoss"], "fully": t["fully"],
        "availability": t["run"] / t["planned"], "performance": t["net"] / t["run"],
        "quality": t["fully"] / t["net"], "oee": t["fully"] / t["planned"],
    }


out_rows = []
for r in rows:
    v = figures(dict(r, breakdowns=r["breakdowns"] if split else None, setups=r["setups"] if split else None))
    v.update({"row": r["index"], "total": r["total"], "good": r["good"]})
    out_rows.append(v)


def total_of(key):
    values = [r[key] for r in rows]
    if any(v is None for v in values):
        return None
    return math.fsum(values)


overall = figures({key: total_of(key) for key in
                   ("planned", "downtime", "run", "net", "fully", "qualityLoss", "small", "startup")} |
                  {"breakdowns": total_of("breakdowns") if split else None, "setups": total_of("setups") if split else None})
overall["total"], overall["good"] = total_of("total"), total_of("good")
oees = [r["fully"] / r["planned"] for r in rows]
best = max(range(len(rows)), key=lambda k: (oees[k], -k))
worst = min(range(len(rows)), key=lambda k: (oees[k], k))
result = {
    "rows": out_rows, "overall": overall, "leftOut": left_out, "split": split,
    "best": rows[best]["index"], "worst": rows[worst]["index"],
    "fast": [r["index"] for r in rows if r["net"] > r["run"]],
    "stopsOver": [r["index"] for r in rows if r["net"] <= r["run"] and r["small"] is not None and r["small"] > r["run"] - r["net"]],
    "timeUnit": time_unit, "cycleUnit": cycle_unit,
}
o = overall
print(f"Availability {100 * o['availability']:.4g}%, performance {100 * o['performance']:.4g}%, "
      f"quality {100 * o['quality']:.4g}%, OEE {100 * o['oee']:.4g}%")
"#;

fn number_or_none(value: Option<f64>) -> String {
    value.map_or_else(|| "None".to_owned(), js::number_to_string)
}

fn list_literal(values: &[Option<f64>]) -> String {
    format!("[{}]", values.iter().map(|v| number_or_none(*v)).collect::<Vec<_>>().join(", "))
}

/// The run of the OEE calculator: its Python, its meta and the engine's input.
pub fn oee_script(worksheet: &Worksheet, settings: &OeeSettings) -> Result<Built, String> {
    let read = |index: usize| -> Vec<Option<f64>> { values_of(worksheet, index).iter().map(finite).collect() };
    let typed = settings.entry == "numbers";
    let required = |column: Option<usize>, value: Option<f64>, what: &str| -> Result<Vec<Option<f64>>, String> {
        if typed { Ok(vec![value]) } else { column.map(read).ok_or_else(|| format!("Choose the column of {what}.")) }
    };
    let optional = |column: Option<usize>, value: Option<f64>| -> Option<Vec<Option<f64>>> {
        if typed { value.map(|v| vec![Some(v)]) } else { column.map(read) }
    };
    let t = &settings.numbers;
    let planned = required(settings.planned, t.planned, "planned time")?;
    let total = required(settings.total, t.total, "total counts")?;
    let good = required(settings.good, t.good, "good counts")?;
    // The columns may differ in length; each is taken to the longest, a missing cell left empty.
    let mut rows = planned.len().max(total.len()).max(good.len());
    let downtime = optional(settings.downtime, t.downtime);
    let breakdowns = optional(settings.breakdowns, t.breakdowns);
    let setups = optional(settings.setups, t.setups);
    let small_stops = optional(settings.small_stops, t.small_stops);
    let startup_rejects = optional(settings.startup_rejects, t.startup_rejects);
    let cycle_column = if typed { None } else { settings.cycle.map(read) };
    for column in [&downtime, &breakdowns, &setups, &small_stops, &startup_rejects, &cycle_column].into_iter().flatten() {
        rows = rows.max(column.len());
    }
    if rows > MOST_ROWS {
        return Err(format!("The calculator takes at most {MOST_ROWS} rows."));
    }
    let pad = |mut column: Vec<Option<f64>>| {
        column.resize(rows, None);
        column
    };
    let cycle = match cycle_column {
        Some(column) => pad(column),
        None => vec![settings.cycle_value.filter(|c| c.is_finite()); rows],
    };
    let (planned, total, good) = (pad(planned), pad(total), pad(good));
    let (downtime, breakdowns, setups, small_stops, startup_rejects) =
        (downtime.map(pad), breakdowns.map(pad), setups.map(pad), small_stops.map(pad), startup_rejects.map(pad));
    let labels: Vec<String> = match settings.labels.filter(|_| !typed) {
        Some(index) => (0..rows)
            .map(|i| {
                values_of(worksheet, index).get(i).and_then(|cell| cell.as_ref()).map_or_else(
                    || (i + 1).to_string(),
                    |v| match v {
                        statlab_data::worksheet::Value::Number(x) => js::number_to_string(*x),
                        statlab_data::worksheet::Value::Text(text) => text.clone(),
                    },
                )
            })
            .collect(),
        None => (1..=rows).map(|i| i.to_string()).collect(),
    };
    let name_of = |column: Option<usize>| column.map(|index| variable_name(worksheet, index));

    let mut code =
        "# OEE calculator, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3.\nimport math\n\n".to_owned();
    code.push_str(&format!(
        "# Each row a shift, a day or a line; None where a value is missing, and None for a column not given.\nplanned = {}  # planned production time\ndowntime = {}\nbreakdowns = {}\nsetups = {}\nsmall_stops = {}\ncycle = {}  # ideal cycle time\ntotal = {}\ngood = {}\nstartup_rejects = {}\ntime_unit, cycle_unit = {}, {}\n",
        list_literal(&planned),
        downtime.as_deref().map_or_else(|| "None".to_owned(), list_literal),
        breakdowns.as_deref().map_or_else(|| "None".to_owned(), list_literal),
        setups.as_deref().map_or_else(|| "None".to_owned(), list_literal),
        small_stops.as_deref().map_or_else(|| "None".to_owned(), list_literal),
        list_literal(&cycle),
        list_literal(&total),
        list_literal(&good),
        startup_rejects.as_deref().map_or_else(|| "None".to_owned(), list_literal),
        json_text(&settings.time_unit),
        json_text(&settings.cycle_unit),
    ));
    code.push_str(CODE);
    let mut input = json!({
        "planned": planned,
        "cycle": cycle,
        "total": total,
        "good": good,
        "timeUnit": settings.time_unit,
        "cycleUnit": settings.cycle_unit,
    });
    for (key, column) in [
        ("downtime", &downtime),
        ("breakdowns", &breakdowns),
        ("setups", &setups),
        ("smallStops", &small_stops),
        ("startupRejects", &startup_rejects),
    ] {
        if let Some(column) = column {
            input[key] = json!(column);
        }
    }
    let meta = json!({
        "name": name_of(settings.planned).filter(|_| !typed),
        "labels": labels,
        "typed": typed,
    });
    Ok(Built { script: PythonScript { code, packages: Vec::new() }, meta, input })
}

// ---- Reading the engine's result ----------------------------------------------------------------

fn pct(value: &Value) -> Value {
    value.as_f64().map_or(Value::Null, |v| json!(v * 100.0))
}

/// The unit's word, for the tables' headings and the plain words.
pub fn unit_word(unit: &str) -> &'static str {
    match unit {
        "hours" => "oeeUnitHours",
        "seconds" => "oeeUnitSeconds",
        _ => "oeeUnitMinutes",
    }
}

/// The losses, each with its word and time: the six big losses where they are split, else the
/// three groups; then the fully productive time.
pub fn losses(o: &Value) -> Vec<(&'static str, Value)> {
    let mut out = Vec::new();
    if o["breakdowns"].is_number() || o["setups"].is_number() {
        out.push(("oeeLossBreakdowns", o["breakdowns"].clone()));
        out.push(("oeeLossSetups", o["setups"].clone()));
    } else {
        out.push(("oeeLossDowntime", o["downtime"].clone()));
    }
    if o["smallStops"].is_number() {
        out.push(("oeeLossSmallStops", o["smallStops"].clone()));
        out.push(("oeeLossReducedSpeed", o["reducedSpeed"].clone()));
    } else {
        out.push(("oeeLossSpeed", o["speedLoss"].clone()));
    }
    if o["startupLoss"].is_number() {
        out.push(("oeeLossStartup", o["startupLoss"].clone()));
        out.push(("oeeLossProduction", o["productionLoss"].clone()));
    } else {
        out.push(("oeeLossQuality", o["qualityLoss"].clone()));
    }
    out
}

/// The OEE calculator's result, from the engine's output and the builder's meta.
pub fn read_oee(meta: &statlab_data::json::Js, value: Option<&statlab_data::json::Js>) -> Option<statlab_data::json::Js> {
    let meta = statlab_data::json::to_serde(meta);
    let value = statlab_data::json::to_serde(value?);
    let rows = value["rows"].as_array()?;
    let o = &value["overall"];
    o["oee"].as_f64()?;
    if rows.is_empty() {
        return None;
    }
    let unit = p(unit_word(value["timeUnit"].as_str().unwrap_or("minutes")));
    let label = |row: &Value| -> Value {
        let i = row["row"].as_u64().unwrap_or(0) as usize;
        json!(meta["labels"].get(i).and_then(Value::as_str).map_or_else(|| (i + 1).to_string(), str::to_owned))
    };

    // The overall figures.
    let summary = vec![
        vec![p("oeeAvailability"), pct(&o["availability"])],
        vec![p("oeePerformance"), pct(&o["performance"])],
        vec![p("oeeQuality"), pct(&o["quality"])],
        vec![p("oeeOee"), pct(&o["oee"])],
    ];
    let mut tables = vec![table(p("oeeSummary"), &[(p("oeeItem"), "text"), (p("oeePercent"), "fixed1")], summary)];
    let times = vec![
        vec![p("oeePlanned"), o["planned"].clone()],
        vec![p("oeeDowntime"), o["downtime"].clone()],
        vec![p("oeeRun"), o["run"].clone()],
        vec![p("oeeNet"), o["net"].clone()],
        vec![p("oeeFully"), o["fully"].clone()],
        vec![p("oeeTotal"), o["total"].clone()],
        vec![p("oeeGood"), o["good"].clone()],
    ];
    tables.push(table(m("oeeTimes", &[("unit", unit.clone())]), &[(p("oeeItem"), "text"), (p("oeeValue"), "sig6")], times));

    // The losses.
    let planned = o["planned"].as_f64().unwrap_or(f64::NAN);
    let mut loss_rows: Vec<Vec<Value>> = losses(o)
        .into_iter()
        .map(|(key, time)| {
            let share = time.as_f64().map_or(Value::Null, |t| json!(t / planned * 100.0));
            vec![p(key), time, share]
        })
        .collect();
    loss_rows.push(vec![p("oeeFully"), o["fully"].clone(), pct(&o["oee"])]);
    tables.push(table(
        m("oeeLosses", &[("unit", unit.clone())]),
        &[(p("oeeLoss"), "text"), (m("oeeTimeIn", &[("unit", unit.clone())]), "sig6"), (p("oeeShare"), "fixed1")],
        loss_rows,
    ));

    // Each row.
    if rows.len() > 1 || meta["typed"] != json!(true) {
        let fast: Vec<u64> = value["fast"].as_array().map(|f| f.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
        let row_rows: Vec<Vec<Value>> = rows
            .iter()
            .map(|r| {
                vec![
                    label(r),
                    r["planned"].clone(),
                    r["downtime"].clone(),
                    r["run"].clone(),
                    r["total"].clone(),
                    r["good"].clone(),
                    pct(&r["availability"]),
                    pct(&r["performance"]),
                    pct(&r["quality"]),
                    pct(&r["oee"]),
                    if r["row"].as_u64().is_some_and(|i| fast.contains(&i)) { p("oeeFastMark") } else { json!("") },
                ]
            })
            .collect();
        tables.push(table(
            p("oeeRows"),
            &[
                (p("oeeRowLabel"), "text"),
                (p("oeePlanned"), "sig6"),
                (p("oeeDowntime"), "sig6"),
                (p("oeeRun"), "sig6"),
                (p("oeeTotal"), "sig6"),
                (p("oeeGood"), "sig6"),
                (p("oeeAvailabilityPct"), "fixed1"),
                (p("oeePerformancePct"), "fixed1"),
                (p("oeeQualityPct"), "fixed1"),
                (p("oeeOeePct"), "fixed1"),
                (p("oeeCheck"), "text"),
            ],
            row_rows,
        ));
    }

    // The losses as bars, from the planned time down to the fully productive time.
    let mut categories = vec![p("oeePlanned")];
    let mut heights = vec![o["planned"].clone()];
    for (key, time) in losses(o) {
        categories.push(p(key));
        heights.push(time);
    }
    categories.push(p("oeeFully"));
    heights.push(o["fully"].clone());
    let bars = json!({
        "title": p("oeeBarsTitle"),
        "yTitle": m("oeeTimeIn", &[("unit", unit.clone())]),
        "categories": categories,
        "series": [{ "name": m("oeeTimeIn", &[("unit", unit)]), "values": heights }],
    });

    let readings = crate::views::plain::oee::oee_readings(&meta, &value);
    let (plain, details) = crate::views::plain::oee::oee_story(&meta, &value);
    let result = json!({
        "kind": "test",
        "command": "stat.quality.oee",
        "plain": plain,
        "details": details,
        "decimals": 2,
        "tables": tables,
        "bars": [bars],
        "readings": readings,
        "glossary": glossary(&[("oeeOee", "glossaryOee"), ("oeeSixLosses", "glossaryOeeSixLosses"), ("oeeIdealCycle", "glossaryOeeIdealCycle")]),
    });
    let result = statlab_data::json::from_serde(&result);
    statlab_data::results::test::is_test_result(Some(&result)).then_some(result)
}
