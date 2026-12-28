//! Stat › Reliability/Survival › Distribution analysis (P11). The builder reads a life test's rows,
//! which units failed and which were still running, from a status column, a time or a number of
//! failures at which the test stopped, or the looks between which each unit failed, and writes
//! Show-code Python that repeats the Rust engine's analysis (statlab-engine's
//! `life_distribution.rs`), in the blocks of `python.rs`. Also the engine's input; `reader.rs`
//! turns the engine's output into a "test" result.

mod python;
mod reader;

pub use reader::read_life_distribution;

use serde_json::{Value, json};
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

use super::basic_tests::label;
use super::descriptive::{data_decimals, variable_name};
use super::graphs::group_index;
use super::{Built, Natural, PythonScript, finite, json_text, json_texts, values_of};

/// The settings as the builder takes them.
#[derive(Clone, Debug, PartialEq)]
pub struct LifeDistributionSettings {
    /// The failure times, or how long each unit has run; with `end`, the last time it was seen running.
    pub time: usize,
    /// The first time each unit was found failed.
    pub end: Option<usize>,
    /// Which units failed and which were still running, and the word for those still running.
    pub status: Option<usize>,
    pub censored: Option<String>,
    /// The test stopped at this time, or at this many failures in each sample.
    pub stop_time: Option<f64>,
    pub stop_failures: Option<usize>,
    pub frequencies: Option<usize>,
    pub group: Option<usize>,
    pub mode: Option<usize>,
    /// "fit", "compare", "survival" or "modes".
    pub analysis: String,
    pub distribution: String,
    pub distributions: Vec<String>,
    pub method: String,
    pub assumed: Option<f64>,
    pub positions: String,
    pub estimate: String,
    pub cuts: Vec<f64>,
    pub percents: Vec<f64>,
    pub times: Vec<f64>,
    /// As a fraction (0.95).
    pub confidence: f64,
}

/// Words a status column uses for a unit still running, and for one that failed, in lower case.
const RUNNING: &[&str] = &[
    "running",
    "still running",
    "censored",
    "right-censored",
    "suspended",
    "suspension",
    "survived",
    "survivor",
    "surviving",
    "working",
    "alive",
    "active",
    "unfailed",
    "not failed",
    "no failure",
    "did not fail",
    "ok",
    "good",
    "pass",
    "passed",
    "runout",
    "run-out",
    "run out",
    "no",
    "none",
    "n",
    "c",
    "s",
    "r",
    "0",
    "-",
    "false",
    "funciona",
    "funcionando",
    "sigue funcionando",
    "en marcha",
    "censurado",
    "censurada",
    "suspendido",
    "suspendida",
    "suspensión",
    "sobrevivió",
    "sobrevive",
    "vivo",
    "viva",
    "activo",
    "activa",
    "sin falla",
    "sin fallo",
    "sin fallar",
    "no falló",
    "bien",
    "ninguna",
    "ninguno",
];
const FAILED: &[&str] = &[
    "failed", "failure", "fail", "f", "1", "x", "yes", "y", "true", "dead", "broken", "broke", "died", "event", "exact", "falló", "fallo",
    "falla", "fallado", "fallada", "fallida", "fallido", "sí", "si", "muerto", "muerta", "roto", "rota", "murió", "evento",
];

/// One unit's record, or several alike: the last time it was seen running, the first time it was
/// found failed, how many, and the place of what failed among the ways to fail.
#[derive(Clone, Debug, PartialEq)]
struct Record {
    start: Option<f64>,
    end: Option<f64>,
    count: f64,
    mode: Option<String>,
}

impl Record {
    fn failed(&self) -> bool {
        self.end.is_some()
    }
}

/// The values of a status column that mean still running: the one given, or those StatLab knows.
/// A word given that no row says is no mistake when every unit may have failed (a recipe on new
/// data), but is one when the column says still running in another word.
fn running_words(name: &str, labels: &[String], given: Option<&String>, modes_too: bool) -> Result<Vec<String>, String> {
    if let Some(word) = given {
        let word = js::trim(word).to_owned();
        let failed = match running_words(name, labels, None, modes_too) {
            Ok(running) => running.is_empty(),
            Err(_) => labels.len() < 2,
        };
        if !labels.contains(&word) && !failed {
            return Err(format!("No row of {name} says {word}; choose the word there that means a unit was still running."));
        }
        return Ok(vec![word]);
    }
    let known = |list: &[&str], label: &String| list.contains(&label.to_lowercase().as_str());
    let running: Vec<String> = labels.iter().filter(|label| known(RUNNING, label)).cloned().collect();
    let failed = labels.iter().filter(|label| known(FAILED, label)).count();
    // A column of what failed holds the ways to fail beside the word for those still running.
    if modes_too || running.len() + failed == labels.len() {
        return Ok(running);
    }
    if labels.len() == 2 {
        if running.len() == 1 {
            return Ok(running);
        }
        if failed == 1 {
            return Ok(labels.iter().filter(|label| !known(FAILED, label)).cloned().collect());
        }
    }
    Err(format!("StatLab cannot tell which value of {name} means a unit was still running; choose it in the dialog."))
}

/// The words a status column holds, the first 50 in their natural order, for the dialog to offer;
/// and those StatLab takes for still running, or none when it cannot tell.
pub fn status_words(worksheet: &Worksheet, column: usize, modes_too: bool, natural: Natural) -> (Vec<String>, Option<Vec<String>>) {
    let mut labels: Vec<String> = Vec::new();
    for word in values_of(worksheet, column).iter().filter_map(label) {
        if !labels.contains(&word) {
            labels.push(word);
        }
        if labels.len() == 50 {
            break;
        }
    }
    labels.sort_by(|a, b| natural(a, b));
    let running = running_words("", &labels, None, modes_too).ok();
    (labels, running)
}

/// The records after the test stopped at a time or at a number of failures: whatever a unit did
/// later, all that counts is that it was still running then.
fn stopped(records: &mut [Record], at: f64) {
    for record in records.iter_mut() {
        if record.start.is_some_and(|start| start >= at) {
            (record.start, record.end, record.mode) = (Some(at), None, None);
        }
    }
}

/// The time of the r-th failure, every failure at that same time counted; none with fewer.
fn time_of_failure(records: &[Record], r: usize) -> Option<f64> {
    let mut failures: Vec<(f64, f64)> = records.iter().filter(|x| x.failed()).filter_map(|x| Some((x.end?, x.count))).collect();
    failures.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut seen = 0.0;
    failures.into_iter().find_map(|(time, count)| {
        seen += count;
        (seen >= r as f64).then_some(time)
    })
}

/// Python's literal of a list of numbers, None where there is none, ten to a line.
fn listed(values: &[Option<f64>]) -> String {
    let lines: Vec<String> = values
        .chunks(12)
        .map(|chunk| chunk.iter().map(|v| v.map_or_else(|| "None".to_owned(), js::number_to_string)).collect::<Vec<_>>().join(", "))
        .collect();
    match lines.len() {
        0 | 1 => format!("[{}]", lines.concat()),
        _ => format!("[\n        {},\n    ]", lines.join(",\n        ")),
    }
}

fn plain_list(values: &[f64]) -> String {
    format!("[{}]", values.iter().map(|v| js::number_to_string(*v)).collect::<Vec<_>>().join(", "))
}

pub fn life_distribution_script(
    worksheet: &Worksheet,
    settings: &LifeDistributionSettings,
    regional: Regional,
    natural: Natural,
) -> Result<Built, String> {
    let time_name = variable_name(worksheet, settings.time);
    let times = values_of(worksheet, settings.time);
    let ends = settings.end.map(|k| values_of(worksheet, k));
    let status = settings.status.map(|k| values_of(worksheet, k));
    let counts = settings.frequencies.map(|k| values_of(worksheet, k));
    let what = settings.mode.map(|k| values_of(worksheet, k));
    let groups = group_index(worksheet, settings.group, regional, natural);
    let modes_analysis = settings.analysis == "modes";
    let same = settings.status.is_some() && settings.status == settings.mode;

    // The rows that hold a time (or two), each in its sample.
    let rows = times.len().max(ends.map_or(0, <[_]>::len));
    let at = |cells: Option<&[_]>, i: usize| cells.and_then(|cells| cells.get(i)).and_then(finite);
    let mut kept: Vec<(usize, usize)> = Vec::new();
    for i in 0..rows {
        if at(Some(times), i).is_none() && at(ends, i).is_none() {
            continue;
        }
        let sample = match &groups {
            None => 0,
            Some(groups) => match groups.of.get(i).copied().flatten() {
                Some(k) => k,
                None => continue,
            },
        };
        kept.push((i, sample));
    }
    if kept.is_empty() {
        return Err("There are no times to analyze; choose the column that holds how long each unit ran.".to_owned());
    }

    // Which words mean still running.
    let text_at = |cells: Option<&[_]>, i: usize| cells.and_then(|cells| cells.get(i)).and_then(label);
    let mut running = Vec::new();
    if let Some(k) = settings.status {
        let mut labels: Vec<String> = Vec::new();
        for (i, _) in &kept {
            match text_at(status, *i) {
                Some(word) if !labels.contains(&word) => labels.push(word),
                None if !same => {
                    return Err(format!(
                        "Row {} has a time but {} is blank there; write whether the unit failed or was still running.",
                        i + 1,
                        variable_name(worksheet, k)
                    ));
                }
                _ => {}
            }
            if labels.len() > 200 {
                break;
            }
        }
        running = running_words(&variable_name(worksheet, k), &labels, settings.censored.as_ref(), same)?;
    }

    let labels: Vec<Value> = groups.as_ref().map_or_else(|| vec![Value::Null], |g| g.labels.iter().map(|label| json!(label)).collect());
    let mut samples: Vec<Vec<Record>> = vec![Vec::new(); labels.len()];
    for (i, sample) in &kept {
        let i = *i;
        let count = match counts {
            None => 1.0,
            Some(_) => match at(counts, i) {
                Some(w) if w >= 0.0 && w.fract() == 0.0 => w,
                _ => return Err(format!("Row {} needs how many units it stands for, a whole number of 0 or more.", i + 1)),
            },
        };
        let status = text_at(status, i);
        let mut mode = text_at(what, i);
        let (start, end) = if ends.is_some() {
            let (start, end) = (at(Some(times), i), at(ends, i));
            if let (Some(start), Some(end)) = (start, end)
                && start > end
            {
                return Err(format!("In row {}, the unit was found failed before it was last seen running.", i + 1));
            }
            (start, end)
        } else {
            let time = at(Some(times), i);
            let still = match settings.status {
                Some(_) => status.as_ref().is_none_or(|word| running.contains(word)),
                // With what failed alone, a blank means nothing had.
                None => modes_analysis && mode.is_none(),
            };
            (time, if still { None } else { time })
        };
        if modes_analysis && end.is_some() && mode.is_none() {
            return Err(format!("Row {} failed, but what failed is blank; name it, or give all such rows one name.", i + 1));
        }
        if end.is_none() {
            mode = None;
        }
        samples[*sample].push(Record { start, end, count, mode });
    }
    for records in &mut samples {
        if let Some(stop) = settings.stop_time {
            stopped(records, stop);
        }
        if let Some(at) = settings.stop_failures.and_then(|r| time_of_failure(records, r)) {
            for record in records.iter_mut().filter(|record| record.start.is_some_and(|start| start > at)) {
                (record.start, record.end, record.mode) = (Some(at), None, None);
            }
        }
    }

    // A group with no times is no sample.
    let (labels, samples): (Vec<Value>, Vec<Vec<Record>>) =
        labels.into_iter().zip(samples).filter(|(_, records)| records.iter().any(|record| record.count > 0.0)).unzip();
    if samples.is_empty() {
        return Err("Every row stands for 0 units, so there is nothing to analyze.".to_owned());
    }
    let mut modes: Vec<String> = Vec::new();
    for mode in samples.iter().flatten().filter_map(|record| record.mode.as_ref()) {
        if !modes.contains(mode) {
            modes.push(mode.clone());
        }
        if modes.len() > 100 {
            break;
        }
    }
    modes.sort_by(|a, b| natural(a, b));

    let families: Vec<&String> = match settings.analysis.as_str() {
        "compare" => settings.distributions.iter().collect(),
        _ => vec![&settings.distribution],
    };
    let place = |record: &Record| record.mode.as_ref().and_then(|mode| modes.iter().position(|m| m == mode));
    let weighed = settings.frequencies.is_some();
    let sample_json = |records: &Vec<Record>| {
        let mut value = json!({
            "start": records.iter().map(|r| r.start).collect::<Vec<_>>(),
            "end": records.iter().map(|r| r.end).collect::<Vec<_>>(),
        });
        if weighed {
            value["count"] = json!(records.iter().map(|r| r.count).collect::<Vec<_>>());
        }
        if modes_analysis {
            value["mode"] = json!(records.iter().map(&place).collect::<Vec<_>>());
        }
        value
    };
    let input = json!({
        "analysis": settings.analysis,
        "samples": samples.iter().map(sample_json).collect::<Vec<_>>(),
        "modes": modes.len(),
        "families": families,
        "method": settings.method,
        "assumed": settings.assumed,
        "positions": settings.positions,
        "estimate": settings.estimate,
        "cuts": settings.cuts,
        "percents": settings.percents,
        "times": settings.times,
        "confidence": settings.confidence,
    });

    // The script.
    let name_of = |label: &Value| label.as_str().map_or_else(|| "All units".to_owned(), str::to_owned);
    let mut code = format!(
        "# Distribution analysis of life data, as computed by StatLab (https://statlab.cc).\n# Runs as is with Python 3, NumPy and SciPy.\nimport bisect\nimport itertools\nimport math\n\nimport numpy as np\nfrom scipy import integrate, optimize, special\n\n# {time_name}: each unit's last time seen running (start) and first time found failed (end). They are\n# the same for a failure seen as it happened; end is None for a unit still running.\n"
    );
    code.push_str(&format!("names = {}\nsamples = [\n", json_texts(&labels.iter().map(name_of).collect::<Vec<_>>())));
    for records in &samples {
        let list = |of: &dyn Fn(&Record) -> Option<f64>| listed(&records.iter().map(of).collect::<Vec<_>>());
        code.push_str(&format!("    {{\"start\": {},\n     \"end\": {}", list(&|r| r.start), list(&|r| r.end)));
        if weighed {
            code.push_str(&format!(",\n     \"count\": {}", list(&|r| Some(r.count))));
        }
        if modes_analysis {
            code.push_str(&format!(",\n     \"mode\": {}", list(&|r| place(r).map(|k| k as f64))));
        }
        code.push_str("},\n");
    }
    code.push_str("]\n");
    code.push_str(&match settings.analysis.as_str() {
        "survival" => format!(
            "estimate = {}\ncuts = {}  # where the life table's intervals begin (none: ten or so round ones)\npercents = {}\ntimes = {}\nconfidence = {}\n",
            json_text(&settings.estimate),
            plain_list(&settings.cuts),
            plain_list(&settings.percents),
            plain_list(&settings.times),
            js::number_to_string(settings.confidence),
        ),
        _ => format!(
            "analysis = {}  # fit: one distribution; compare: several; modes: one for each way to fail\nfamilies = {}\nmethod = {}  # ml: maximum likelihood; ls: least squares on the probability plot\nassumed = {}  # the shape (or scale) taken as known\npositions = {}  # where the plot's points go\nmodes = {}\npercents = {}\ntimes = {}\nconfidence = {}\n",
            json_text(&settings.analysis),
            json_texts(&families),
            json_text(&settings.method),
            settings.assumed.map_or_else(|| "None".to_owned(), js::number_to_string),
            json_text(&settings.positions),
            modes.len(),
            plain_list(&settings.percents),
            plain_list(&settings.times),
            js::number_to_string(settings.confidence),
        ),
    });
    if modes_analysis {
        code.push_str(&format!("mode_names = {}\n", json_texts(&modes)));
    }
    use python as py;
    let read = "samples = [read(sample) for sample in samples]\n";
    let blocks: &[&str] = match settings.analysis.as_str() {
        "survival" => &[py::COMMON, read, py::STEPS, py::SURVIVAL, py::PRINT_SURVIVAL],
        "compare" => &[py::COMMON, read, py::STEPS, py::POINTS, py::BASE, py::ML, py::DESCRIBE, py::COMPARE, py::PRINT_COMPARE],
        "modes" => &[py::COMMON, read, py::STEPS, py::POINTS, py::BASE, py::ML, py::DESCRIBE, py::MODES, py::PRINT_MODES],
        _ => &[py::COMMON, read, py::STEPS, py::POINTS, py::BASE, py::ML, py::DESCRIBE, py::FIT, py::PRINT_FIT],
    };
    for block in blocks {
        code.push_str("\n\n");
        code.push_str(block);
    }

    let meta = json!({
        "name": time_name,
        "end": settings.end.map(|k| variable_name(worksheet, k)),
        "status": settings.status.map(|k| variable_name(worksheet, k)),
        "group": groups.as_ref().map(|g| g.name.clone()),
        "samples": labels,
        "modeName": settings.mode.map(|k| variable_name(worksheet, k)),
        "modes": modes,
        "decimals": data_decimals(times.iter()),
        "analysis": settings.analysis,
        "distribution": settings.distribution,
        "method": settings.method,
        "assumed": settings.assumed,
        "positions": settings.positions,
        "estimate": settings.estimate,
        "stopTime": settings.stop_time,
        "stopFailures": settings.stop_failures,
        "running": running,
        "confidence": settings.confidence,
    });
    Ok(Built { script: PythonScript { code, packages: vec!["numpy", "scipy"] }, meta, input })
}
