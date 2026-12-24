//! The OEE calculator (P5): overall equipment effectiveness for each row (a shift, a day, a line)
//! and overall, with the six big losses in time units, after Nakajima's definitions (Introduction
//! to TPM, Productivity Press, 1988, ch. 2).
//!
//! - Run time = planned production time − downtime (the availability losses: breakdowns, and
//!   setups and adjustments); net run time = ideal cycle time × total count; fully productive time
//!   = ideal cycle time × good count.
//! - Availability = run time / planned time, performance = net run time / run time, quality =
//!   fully productive time / net run time (good / total when the row has one ideal cycle time),
//!   and OEE = availability × performance × quality = fully productive time / planned time.
//! - The speed losses, run time − net run time, split into the small stops given and the reduced
//!   speed left; the quality losses, ideal cycle time × rejects, into the startup rejects given and
//!   the production rejects left.
//! - Overall from the summed times, so each row weighs by its planned time, not the mean of the
//!   rows' OEEs; the overall quality is Σ fully productive / Σ net run time, which is Σ good /
//!   Σ total when every row has the same ideal cycle time.
//! - A performance above 100% means the ideal cycle time is slower than the machine really runs.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::sum::fsum;

use crate::EngineError;

/// The most rows the calculator takes.
pub const MOST_ROWS: usize = 100_000;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OeeInput {
    pub planned: Vec<Option<f64>>,
    /// The availability losses as one column, or split into breakdowns and setups.
    #[serde(default)]
    pub downtime: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub breakdowns: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub setups: Option<Vec<Option<f64>>>,
    #[serde(default)]
    pub small_stops: Option<Vec<Option<f64>>>,
    /// The ideal cycle time of each row, in `cycle_unit`.
    pub cycle: Vec<Option<f64>>,
    pub total: Vec<Option<f64>>,
    pub good: Vec<Option<f64>>,
    #[serde(default)]
    pub startup_rejects: Option<Vec<Option<f64>>>,
    /// The unit of the times: "minutes", "hours" or "seconds".
    #[serde(default = "minutes")]
    pub time_unit: String,
    #[serde(default = "seconds")]
    pub cycle_unit: String,
}

fn minutes() -> String {
    "minutes".to_owned()
}

fn seconds() -> String {
    "seconds".to_owned()
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn unit_seconds(unit: &str) -> Option<f64> {
    match unit {
        "seconds" => Some(1.0),
        "minutes" => Some(60.0),
        "hours" => Some(3600.0),
        _ => None,
    }
}

/// One row's times, in the time unit.
struct Row {
    index: usize,
    planned: f64,
    breakdowns: Option<f64>,
    setups: Option<f64>,
    downtime: f64,
    run: f64,
    net: f64,
    small_stops: Option<f64>,
    startup: Option<f64>,
    quality_loss: f64,
    fully: f64,
    total: f64,
    good: f64,
}

/// A row's or the totals' times, for its figures.
struct Times {
    planned: f64,
    downtime: f64,
    run: f64,
    net: f64,
    fully: f64,
    quality_loss: f64,
    breakdowns: Option<f64>,
    setups: Option<f64>,
    small: Option<f64>,
    startup: Option<f64>,
}

/// A row's or the totals' figures: the losses and the four ratios.
fn figures(t: &Times) -> Value {
    let speed = t.run - t.net;
    json!({
        "planned": t.planned,
        "breakdowns": t.breakdowns,
        "setups": t.setups,
        "downtime": t.downtime,
        "run": t.run,
        "smallStops": t.small,
        "reducedSpeed": t.small.map(|s| speed - s),
        "speedLoss": speed,
        "net": t.net,
        "startupLoss": t.startup,
        "productionLoss": t.startup.map(|s| t.quality_loss - s),
        "qualityLoss": t.quality_loss,
        "fully": t.fully,
        "availability": t.run / t.planned,
        "performance": t.net / t.run,
        "quality": t.fully / t.net,
        "oee": t.fully / t.planned,
    })
}

pub fn oee(input: &OeeInput) -> Result<Value, EngineError> {
    let (Some(time), Some(cycle_seconds)) = (unit_seconds(&input.time_unit), unit_seconds(&input.cycle_unit)) else {
        return Err(err("The time units are seconds, minutes or hours."));
    };
    if input.downtime.is_some() && (input.breakdowns.is_some() || input.setups.is_some()) {
        return Err(err("Give the downtime or its breakdowns and setups, not both."));
    }
    let n = input.planned.len();
    let columns = [Some(&input.cycle), Some(&input.total), Some(&input.good)];
    let optional = [&input.downtime, &input.breakdowns, &input.setups, &input.small_stops, &input.startup_rejects];
    if columns.iter().flatten().any(|c| c.len() != n) || optional.iter().any(|c| c.as_ref().is_some_and(|c| c.len() != n)) {
        return Err(err("The columns must have the same number of rows."));
    }
    if n > MOST_ROWS {
        return Err(EngineError::new(format!("The calculator takes at most {MOST_ROWS} rows.")));
    }
    let cell = |column: &Option<Vec<Option<f64>>>, i: usize| -> Option<f64> {
        column.as_ref().map(|c| c[i].filter(|x| x.is_finite()).unwrap_or(0.0))
    };
    let finite = |x: Option<f64>| x.filter(|x| x.is_finite());
    let mut rows: Vec<Row> = Vec::new();
    let mut left_out: Vec<usize> = Vec::new();
    for i in 0..n {
        let (Some(planned), Some(cycle), Some(total), Some(good)) =
            (finite(input.planned[i]), finite(input.cycle[i]), finite(input.total[i]), finite(input.good[i]))
        else {
            left_out.push(i);
            continue;
        };
        let at = i + 1;
        if planned <= 0.0 {
            return Err(EngineError::new(format!("In row {at}, the planned time must be above 0.")));
        }
        let (breakdowns, setups, given, small, startup) = (
            cell(&input.breakdowns, i),
            cell(&input.setups, i),
            cell(&input.downtime, i),
            cell(&input.small_stops, i),
            cell(&input.startup_rejects, i),
        );
        if [breakdowns, setups, given, small, startup].iter().flatten().any(|x| *x < 0.0) {
            return Err(EngineError::new(format!("In row {at}, a loss must be 0 or more.")));
        }
        let downtime = given.unwrap_or(breakdowns.unwrap_or(0.0) + setups.unwrap_or(0.0));
        let run = planned - downtime;
        if run <= 0.0 {
            return Err(EngineError::new(format!("In row {at}, the downtime takes the whole planned time or more.")));
        }
        if cycle <= 0.0 {
            return Err(EngineError::new(format!("In row {at}, the ideal cycle time must be above 0.")));
        }
        if total <= 0.0 {
            return Err(EngineError::new(format!("In row {at}, the total count must be above 0.")));
        }
        if !(0.0..=total).contains(&good) {
            return Err(EngineError::new(format!("In row {at}, the good count must lie between 0 and the total count.")));
        }
        if startup.is_some_and(|s| s > total - good) {
            return Err(EngineError::new(format!("In row {at}, the startup rejects are more than all the rejects.")));
        }
        if small.is_some_and(|s| s > run) {
            return Err(EngineError::new(format!("In row {at}, the small stops take more than the run time.")));
        }
        // The ideal cycle time in the time unit, each product over the unit's seconds once.
        let in_time = |count: f64| cycle * count * cycle_seconds / time;
        let (net, fully) = (in_time(total), in_time(good));
        if ![net, fully, run].iter().all(|x| x.is_finite()) {
            return Err(EngineError::new(format!("In row {at}, the numbers are too large to work with.")));
        }
        rows.push(Row {
            index: i,
            planned,
            breakdowns,
            setups,
            downtime,
            run,
            net,
            small_stops: small,
            startup: startup.map(in_time),
            quality_loss: in_time(total - good),
            fully,
            total,
            good,
        });
    }
    if rows.is_empty() {
        return Err(err("Give at least one row with the planned time, the ideal cycle time and the total and good counts."));
    }

    let split = input.downtime.is_none() && (input.breakdowns.is_some() || input.setups.is_some());
    let row_values: Vec<Value> = rows
        .iter()
        .map(|r| {
            let mut v = figures(&Times {
                planned: r.planned,
                downtime: r.downtime,
                run: r.run,
                net: r.net,
                fully: r.fully,
                quality_loss: r.quality_loss,
                breakdowns: if split { r.breakdowns } else { None },
                setups: if split { r.setups } else { None },
                small: r.small_stops,
                startup: r.startup,
            });
            v["row"] = json!(r.index);
            v["total"] = json!(r.total);
            v["good"] = json!(r.good);
            v
        })
        .collect();
    let sum = |f: &dyn Fn(&Row) -> f64| fsum(rows.iter().map(f));
    let maybe_sum = |f: &dyn Fn(&Row) -> Option<f64>| rows.iter().map(f).collect::<Option<Vec<f64>>>().map(fsum);
    let mut overall = figures(&Times {
        planned: sum(&|r| r.planned),
        downtime: sum(&|r| r.downtime),
        run: sum(&|r| r.run),
        net: sum(&|r| r.net),
        fully: sum(&|r| r.fully),
        quality_loss: sum(&|r| r.quality_loss),
        breakdowns: if split { maybe_sum(&|r| r.breakdowns) } else { None },
        setups: if split { maybe_sum(&|r| r.setups) } else { None },
        small: maybe_sum(&|r| r.small_stops),
        startup: maybe_sum(&|r| r.startup),
    });
    overall["total"] = json!(sum(&|r| r.total));
    overall["good"] = json!(sum(&|r| r.good));

    // The rows to look at: the best and the worst, those faster than their ideal cycle time, and
    // the others whose small stops exceed their speed losses.
    let oees: Vec<f64> = rows.iter().map(|r| r.fully / r.planned).collect();
    let best = (0..rows.len()).fold(0, |b, i| if oees[i] > oees[b] { i } else { b });
    let worst = (0..rows.len()).fold(0, |w, i| if oees[i] < oees[w] { i } else { w });
    let fast: Vec<usize> = rows.iter().filter(|r| r.net > r.run).map(|r| r.index).collect();
    let stops: Vec<usize> =
        rows.iter().filter(|r| r.net <= r.run && r.small_stops.is_some_and(|s| s > r.run - r.net)).map(|r| r.index).collect();

    Ok(json!({
        "rows": row_values,
        "overall": overall,
        "leftOut": left_out,
        "split": split,
        "best": rows[best].index,
        "worst": rows[worst].index,
        "fast": fast,
        "stopsOver": stops,
        "timeUnit": input.time_unit,
        "cycleUnit": input.cycle_unit,
    }))
}
