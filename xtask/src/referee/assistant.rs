//! The Assistant's report cards (P10): the Show-code Python, made of the Python of the commands a
//! card runs and the card's own weighing of their answers, against the Rust engine: the same
//! verdict, the same finding and the same numbers for every check, on seeded worksheets built to
//! pass and to fail the checks, every command a card takes among them, and the edges.

use std::collections::BTreeSet;

use serde_json::{Value, json};
use statlab_core::random::{Random, create_random};
use statlab_data::assistant::{AREAS, WITH_DIFFERENCE, area_of};
use statlab_data::collate::natural_compare;
use statlab_data::json;
use statlab_data::json::{from_serde, to_serde};
use statlab_data::recipe::{StepCheck, check_step};
use statlab_data::regional::DEFAULT_REGIONAL;
use statlab_data::worksheet::{Column, Worksheet};
use statlab_report::scripts::analyses::analysis_run;

use super::{Referee, Verdict, none, numeric, sheet, texts, within};
use crate::Result;

pub const TESTS: &[super::Test] = &[
    ("report cards: seeded comparisons", comparisons),
    ("report cards: seeded capability studies", capability),
    ("report cards: seeded control charts", control_charts),
    ("report cards: seeded measurement studies", measurement),
    ("report cards: seeded regressions", regressions),
    ("report cards: seeded experiments", experiments),
    ("report cards: seeded graphs", graphs),
    ("report cards: the edges", edges),
];

/// A card's step on a worksheet, its settings as a recipe reads them.
fn settings_of(worksheet: &Worksheet, step: &Value) -> Result<(String, Value)> {
    match check_step(&from_serde(step), worksheet) {
        StepCheck::Analysis { id, settings, .. } => Ok((id, to_serde(&settings))),
        other => Err(format!("{step}: {other:?}")),
    }
}

/// Hold a card's Python to the engine; its checks' verdicts, or None if both refuse.
fn card(referee: &mut Referee, worksheet: &Worksheet, step: &Value, label: &str) -> Result<Option<Vec<String>>> {
    let (id, settings) = settings_of(worksheet, step).map_err(|error| format!("{label}: {error}"))?;
    let run = analysis_run(&id, worksheet, &settings, DEFAULT_REGIONAL, &natural_compare).map_err(|error| format!("{label}: {error}"))?;
    match referee.verdict(&id, worksheet, &settings).map_err(|error| format!("{label}: {error}"))? {
        Verdict::BothRefused => Ok(None),
        Verdict::Differ(found) => {
            // A p-value or a residual correlation near 0 keeps its absolute digits, as each command's
            // own referee test allows; the verdicts and findings must be the same word for word.
            let found: Vec<_> = found
                .into_iter()
                .filter(|d| {
                    let (Some(a), Some(b)) = (d.python.as_f64(), d.rust.as_f64()) else { return true };
                    !within(a, b, 1e-9 * a.abs().max(b.abs()).max(1e-3))
                })
                .collect();
            none(&found, label)?;
            let output = statlab_engine::run(&run.command, &json::stringify(&from_serde(&run.input))).map_err(|e| e.to_string())?;
            let status = run.finished_status(Some(&json::parse(&output).map_err(|error| error.to_string())?));
            if json::text(json::get(Some(&status), "state")) != Some("done") {
                return Err(format!("{label}: the report could not read the card: {output}"));
            }
            let output: Value = serde_json::from_str(&output).map_err(|error| error.to_string())?;
            let words = |key: &str, check: &Value| check[key].as_str().unwrap_or_default().to_owned();
            let checks = output["checks"].as_array().ok_or("no checks")?;
            Ok(Some(checks.iter().map(|check| format!("{}:{}", words("verdict", check), words("case", check))).collect()))
        }
    }
}

fn normal(random: &mut impl Random) -> f64 {
    let (u, v) = (random.next().max(1e-12), random.next());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

fn round(x: f64, decimals: i32) -> f64 {
    let scale = 10f64.powi(decimals);
    (x * scale).round() / scale
}

/// A sample with a fault or none: skewed, with a stray value, drifting, coarse, or following itself.
fn sample(random: &mut impl Random, n: usize, mean: f64, sd: f64, fault: usize) -> Vec<Option<f64>> {
    let mut last = 0.0;
    (0..n)
        .map(|i| {
            let z = normal(random);
            let z = match fault % 7 {
                1 => (0.9 * z).exp(),
                2 if i == n / 2 => 7.0,
                3 => z + 4.0 * i as f64 / n as f64,
                4 => {
                    last = 0.8 * last + 0.6 * z;
                    last
                }
                _ => z,
            };
            let missing = fault % 7 == 5 && i % 6 == 5;
            (!missing).then(|| round(mean + sd * z, if fault % 7 == 6 { 0 } else { 3 }))
        })
        .collect()
}

/// A card to weigh: what the set is, its worksheet and the card's step in a recipe.
pub type Set = (String, Worksheet, Value);

/// Hold each set's card to the engine, and check the seeded sets reach these findings.
fn hold(referee: &mut Referee, sets: Vec<Set>, wanted: &[&str]) -> Result<()> {
    let mut seen = BTreeSet::new();
    for (label, worksheet, step) in &sets {
        seen.extend(card(referee, worksheet, step, label)?.into_iter().flatten());
    }
    let missing: Vec<&&str> = wanted.iter().filter(|case| !seen.contains(**case)).collect();
    if missing.is_empty() { Ok(()) } else { Err(format!("no seeded set found {missing:?}; found {seen:?}")) }
}

fn step(command: &str, settings: Value, more: Value) -> Value {
    let mut out = json!({ "analysis": { "command": command, "settings": settings } });
    for (key, value) in more.as_object().into_iter().flatten() {
        if key == "difference" && !WITH_DIFFERENCE.contains(&command) {
            continue;
        }
        out[key.as_str()] = value.clone();
    }
    json!({ "command": area_of(command), "settings": out })
}

const COMPARISONS_FINDINGS: &[&str] = &[
    "good:power",
    "caution:weak",
    "stop:blind",
    "good:sees",
    "caution:few",
    "caution:unusual",
    "good:nothingUnusual",
    "good:large",
    "good:ordinary",
    "caution:skewed",
    "good:alike",
    "caution:unequalPooled",
    "good:unequal",
    "good:steady",
    "good:oneWay",
    "caution:otherWay",
    "good:bothWays",
    "stop:spreadUnknown",
    "caution:spreadRough",
    "good:spreadKnown",
    "good:cells",
    "caution:rareEvents",
    "good:exact",
    "good:rate",
    "caution:manyGaps",
];

pub fn comparisons_sets() -> Vec<Set> {
    let mut random = create_random(20261225);
    let mut sets = Vec::new();
    for case in 0..56 {
        let label = format!("comparison {case}");
        let n = [6, 12, 25, 40, 8, 3, 60, 18][case % 8];
        let sd = [1.0, 2.0, 0.5][case % 3];
        let columns = vec![
            numeric("A", sample(&mut random, n, 20.0, sd, case % 7)),
            numeric("B", sample(&mut random, n + case % 5, 20.0 + 0.4 * (case % 4) as f64, if case % 4 == 1 { 4.0 * sd } else { sd }, 0)),
            numeric("C", sample(&mut random, n.max(4), 21.0, sd, (case / 7) % 7)),
        ];
        let ws = sheet(columns);
        let alternative = ["not-equal", "less", "greater"][case % 3];
        let level = [95, 90, 99][(case / 3) % 3];
        let difference = if case % 5 == 4 { Value::Null } else { json!([0.5, 1.0, 3.0][case % 3]) };
        let more = json!({ "difference": difference, "inOrder": case % 2 == 0 });
        let settings = json!({ "alternative": alternative, "level": level });
        let with = |extra: Value| {
            let mut settings = settings.clone();
            for (key, value) in extra.as_object().into_iter().flatten() {
                settings[key.as_str()] = value.clone();
            }
            settings
        };
        let (command, settings) = match case % 7 {
            0 => ("stat.basic.one-t", with(json!({ "columns": ["A"], "hypothesized": 20 }))),
            1 | 2 => ("stat.basic.two-t", with(json!({ "first": "A", "second": "B", "pooled": case % 2 == 1 }))),
            3 => ("stat.basic.paired-t", with(json!({ "first": "A", "second": "B" }))),
            4 => (
                "stat.anova.one-way",
                json!({ "columns": ["A", "B", "C"], "level": level, "equalVariances": case % 2 == 0, "comparisons": ([["tukey"], ["games-howell"]][case % 2]) }),
            ),
            5 => ("stat.basic.two-variances", with(json!({ "first": "A", "second": "B", "normal": case % 2 == 1 }))),
            _ => ("stat.basic.one-variance", with(json!({ "columns": ["A"], "hypothesized": sd }))),
        };
        let step = step(command, settings, more);
        sets.push((label, ws, step));
    }
    for case in 0..24 {
        let label = format!("counts {case}");
        let n = [12, 40, 200, 25][case % 4];
        let p = [0.3, 0.05, 0.5][case % 3];
        let events = |random: &mut _, p: f64| (0..n).map(|_| Some(f64::from(u8::from(Random::next(random) < p)))).collect::<Vec<_>>();
        let (a, b) = (events(&mut random, p), events(&mut random, p * 1.5));
        let counts: Vec<Option<f64>> = (0..n).map(|_| Some((random.next() * 3.0 * p).floor())).collect();
        let kinds: Vec<Option<&str>> = (0..n)
            .map(|_| {
                if case % 5 == 0 && random.next() < 0.2 { None } else { Some(["scratch", "dent", "short"][(random.next() * 3.0) as usize]) }
            })
            .collect();
        let shifts: Vec<Option<&str>> = (0..n).map(|_| Some(if random.next() < 0.6 { "day" } else { "night" })).collect();
        let ws = sheet(vec![numeric("A", a), numeric("B", b), numeric("Counts", counts), texts("Defect", &kinds), texts("Shift", &shifts)]);
        let alternative = ["not-equal", "less", "greater"][case % 3];
        let more = json!({ "difference": if case % 4 == 3 { Value::Null } else { json!([0.1, 0.25][case % 2]) } });
        let (command, settings) = match case % 5 {
            0 => ("stat.tables.cross-tabulation", json!({ "rowVariable": "Defect", "columnVariable": "Shift" })),
            1 => ("stat.basic.one-proportion", json!({ "columns": ["A"], "hypothesized": 0.2, "alternative": alternative })),
            2 => ("stat.basic.two-proportions", json!({ "first": "A", "second": "B", "alternative": alternative })),
            3 => ("stat.basic.one-poisson", json!({ "columns": ["Counts"], "hypothesized": 0.5, "alternative": alternative })),
            _ => ("stat.basic.two-poisson", json!({ "first": "Counts", "second": "A", "alternative": alternative })),
        };
        let step = step(command, settings, more);
        sets.push((label, ws, step));
    }
    sets
}

fn comparisons(referee: &mut Referee) -> Result<()> {
    hold(referee, comparisons_sets(), COMPARISONS_FINDINGS)
}

const CAPABILITY_FINDINGS: &[&str] = &[
    "good:values",
    "caution:valuesFew",
    "stop:valuesHardlyAny",
    "good:steady",
    "good:bell",
    "caution:notBell",
    "good:fine",
    "good:oneLimit",
];

pub fn capability_sets() -> Vec<Set> {
    let mut random = create_random(31415);
    let mut sets = Vec::new();
    for case in 0..28 {
        let label = format!("capability {case}");
        let n = [125, 60, 20, 100, 200][case % 5];
        let fault = [0, 0, 1, 2, 3, 4, 6][case % 7];
        let values = sample(&mut random, n, 25.0, if fault == 6 { 1.0 } else { 0.5 }, fault);
        let counts: Vec<Option<f64>> = (0..n.min(30)).map(|_| Some((random.next() * [12.0, 6.0][case % 2]).floor())).collect();
        let ws = sheet(vec![numeric("Diameter", values), numeric("Counts", counts)]);
        let (lsl, usl) =
            [(json!(23), json!(27)), (json!(24), json!(29)), (Value::Null, json!(27)), (json!(20), json!(35))][case % 4].clone();
        let (command, settings) = match case % 7 {
            0..=3 => {
                let size = [1, 5, 10][case % 3];
                (
                    "stat.quality.capability.normal",
                    json!({ "columns": ["Diameter"], "subgroup": { "kind": "number", "value": size }, "lsl": lsl, "usl": usl }),
                )
            }
            4 => {
                ("stat.quality.capability.nonnormal", json!({ "columns": ["Diameter"], "distribution": "weibull", "lsl": lsl, "usl": usl }))
            }
            5 => ("stat.quality.capability.binomial", json!({ "columns": ["Counts"], "size": { "kind": "number", "value": 100 } })),
            _ => ("stat.quality.capability.poisson", json!({ "columns": ["Counts"], "size": { "kind": "number", "value": 10 } })),
        };
        let step = step(command, settings, json!({ "inOrder": case % 9 != 8 }));
        sets.push((label, ws, step));
    }
    sets
}

fn capability(referee: &mut Referee) -> Result<()> {
    hold(referee, capability_sets(), CAPABILITY_FINDINGS)
}

const CONTROL_CHARTS_FINDINGS: &[&str] = &[
    "good:points",
    "caution:pointsFew",
    "stop:pointsHardlyAny",
    "good:subgroups",
    "good:rational",
    "caution:between",
    "good:forgets",
    "good:counts",
    "caution:smallCounts",
    "good:chanceScatter",
    "good:steady",
];

pub fn control_charts_sets() -> Vec<Set> {
    let mut random = create_random(271828);
    let mut sets = Vec::new();
    let commands = AREAS.iter().find(|(area, _)| *area == "assistant.control-charts").map(|(_, commands)| *commands).unwrap_or_default();
    for case in 0..40 {
        let label = format!("control chart {case}");
        let command = commands[case % commands.len()];
        let n = [30, 15, 8, 60][(case / 10) % 4];
        let grouped = command.contains("subgroups");
        let rows = if grouped { 5 * n } else { n };
        let mut values = sample(&mut random, rows, 25.0, 1.0, [0, 4, 1, 6][(case / 10) % 4]);
        if grouped && case % 20 >= 10 {
            // The groups drift between each other.
            for (i, value) in values.iter_mut().enumerate() {
                *value = value.map(|x| round(x + 2.0 * ((i / 5) as f64 * 1.7).sin(), 3));
            }
        }
        let scale = [12.0, 3.0][(case / 10) % 2];
        let counts: Vec<Option<f64>> =
            (0..n).map(|_| Some((random.next() * scale * if random.next() < 0.1 { 3.0 } else { 1.0 }).floor())).collect();
        let sizes: Vec<Option<f64>> = (0..n).map(|_| Some(100.0 + (random.next() * 50.0).floor())).collect();
        let ws = sheet(vec![numeric("Value", values), numeric("Count", counts), numeric("Size", sizes)]);
        let settings = match command.rsplit('.').next().unwrap_or_default() {
            "i-mr" => json!({ "columns": ["Value"] }),
            "xbar-r" | "xbar-s" => json!({ "columns": ["Value"], "subgroup": { "kind": "number", "value": 5 } }),
            "np" => json!({ "columns": ["Count"], "subgroup": { "kind": "number", "value": 100 } }),
            "c" | "g" => json!({ "columns": ["Count"] }),
            _ => json!({ "columns": ["Count"], "subgroup": { "kind": "column", "column": "Size" } }),
        };
        let step = step(command, settings, json!({}));
        sets.push((label, ws, step));
    }
    sets
}

fn control_charts(referee: &mut Referee) -> Result<()> {
    hold(referee, control_charts_sets(), CONTROL_CHARTS_FINDINGS)
}

const MEASUREMENT_FINDINGS: &[&str] = &[
    "good:parts",
    "caution:fewParts",
    "good:operators",
    "good:balanced",
    "good:covers",
    "none:narrow",
    "good:knownSpread",
    "good:masters",
    "good:repeated",
];

pub fn measurement_sets() -> Vec<Set> {
    let mut random = create_random(161803);
    let mut sets = Vec::new();
    for case in 0..25 {
        let label = format!("measurement {case}");
        let (parts, operators, trials) = [(10, 3, 2), (6, 2, 3), (4, 3, 2), (10, 3, 3), (10, 2, 1)][case % 5];
        let (mut part, mut operator, mut value, mut rating) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let sizes: Vec<f64> = (0..parts).map(|_| if case % 3 == 1 { 0.1 } else { 1.0 } * normal(&mut random)).collect();
        for t in 0..trials {
            for o in 0..operators {
                for (p, size) in sizes.iter().enumerate() {
                    if case % 4 == 3 && case % 5 != 2 && t == 1 && o == 0 && p == 2 {
                        continue;
                    }
                    part.push(Some((p + 1) as f64));
                    operator.push(Some(["Ana", "Ben", "Cruz"][o]));
                    value.push(Some(round(20.0 + size + 0.1 * normal(&mut random), [3, 1, 0][case % 3])));
                    rating.push(Some(if (p % 3 == 0 && case % 2 == 0) != (random.next() < 0.1) { "fail" } else { "pass" }));
                }
            }
        }
        let known: Vec<Option<&str>> =
            part.iter().map(|p| Some(if p.unwrap_or(0.0) as usize % 3 == 1 { "fail" } else { "pass" })).collect();
        let reference: Vec<Option<f64>> = part.iter().map(|p| p.map(|p| p * 2.0)).collect();
        let read: Vec<Option<f64>> = reference.iter().map(|r| r.map(|r| round(r + 0.02 * r + 0.1 * normal(&mut random), 3))).collect();
        let one = sample(&mut random, [50, 30, 20][case % 3], 25.0, 0.01, [0, 2, 3][case % 3]);
        let ws = sheet(vec![
            numeric("Part", part),
            texts("Operator", &operator),
            numeric("Reading", value),
            texts("Rating", &rating),
            texts("Known", &known),
            numeric("Reference", reference),
            numeric("Read", read),
            numeric("Ring", one),
        ]);
        let known = if [6, 20].contains(&case) { json!(2) } else { Value::Null };
        let study = json!({ "part": "Part", "operator": "Operator", "column": "Reading", "lower": 15, "upper": 25, "historical": known });
        let (command, settings) = match case % 5 {
            0 | 1 if case % 2 == 0 => ("stat.quality.gage.crossed", study),
            0 | 1 => ("stat.quality.gage.nested", study),
            2 => (
                "stat.quality.attribute-agreement",
                json!({ "rating": "Rating", "sample": "Part", "appraiser": "Operator", "standard": if case % 2 == 0 { json!("Known") } else { Value::Null } }),
            ),
            3 => ("stat.quality.gage.linearity-bias", json!({ "reference": "Reference", "column": "Read" })),
            _ => ("stat.quality.gage.type-1", json!({ "column": "Ring", "reference": 25, "tolerance": 0.3 })),
        };
        let step = step(command, settings, json!({}));
        sets.push((label, ws, step));
    }
    sets
}

fn measurement(referee: &mut Referee) -> Result<()> {
    hold(referee, measurement_sets(), MEASUREMENT_FINDINGS)
}

const REGRESSIONS_FINDINGS: &[&str] = &[
    "good:rows",
    "caution:fewRows",
    "good:straight",
    "caution:bend",
    "good:curved",
    "good:noFarRow",
    "caution:farRow",
    "good:level",
    "good:separate",
    "stop:inseparable",
];

pub fn regressions_sets() -> Vec<Set> {
    let mut random = create_random(141421);
    let mut sets = Vec::new();
    for case in 0..32 {
        let label = format!("regression {case}");
        let n = [40, 25, 8, 120][case % 4];
        let x: Vec<f64> = (0..n).map(|_| round(10.0 * random.next(), 2)).collect();
        // The second predictor follows the first closely in some sets.
        let close = case % 5 == 2;
        let z: Vec<f64> =
            x.iter().map(|x| if close { round(x + 0.2 * normal(&mut random), 2) } else { round(10.0 * random.next(), 2) }).collect();
        let groups: Vec<Option<&str>> = (0..n).map(|i| Some(["north", "south"][i % 2])).collect();
        let mut y: Vec<Option<f64>> = (0..n)
            .map(|i| {
                let bend = if case % 3 == 1 { 0.6 * (x[i] - 5.0).powi(2) } else { 0.0 };
                let noise = normal(&mut random) * if case % 4 == 3 { 0.2 + 0.4 * x[i] } else { 1.0 };
                Some(round(5.0 + 2.0 * x[i] + bend + noise, 3))
            })
            .collect();
        if case % 6 == 5 {
            y[n / 2] = y[n / 2].map(|y| y + 15.0);
        }
        let event: Vec<Option<f64>> =
            x.iter().map(|x| Some(f64::from(u8::from(random.next() < 1.0 / (1.0 + (2.0 - 0.5 * x).exp()))))).collect();
        let count: Vec<Option<f64>> = x.iter().map(|x| Some((random.next() * (0.2 * x).exp() * 3.0).floor())).collect();
        let mut xs: Vec<Option<f64>> = x.into_iter().map(Some).collect();
        let mut zs: Vec<Option<f64>> = z.into_iter().map(Some).collect();
        let predict = case % 3 == 0;
        if predict {
            y.extend([None, None]);
            xs.extend([Some(5.0), Some(30.0)]);
            zs.extend([Some(5.0), Some(5.0)]);
        }
        let mut groups = groups;
        groups.resize(xs.len(), Some("north"));
        let ws = sheet(vec![
            numeric("Y", y),
            numeric("X", xs),
            numeric("Z", zs),
            texts("Site", &groups),
            numeric("Event", event),
            numeric("Count", count),
        ]);
        let model = ["linear", "interactions", "quadratic"][(case / 4) % 3];
        let fit = json!({ "response": "Y", "continuous": ["X", "Z"], "categorical": if case % 2 == 0 { json!(["Site"]) } else { json!([]) },
            "model": model, "predict": predict, "selection": if case % 7 == 3 { "stepwise" } else { "none" } });
        let (command, settings) = match case % 4 {
            0 if case % 8 == 0 => (
                "stat.regression.fitted-line",
                json!({ "response": "Y", "predictor": "X", "model": (["linear", "quadratic"][(case / 8) % 2]), "predict": if predict { json!([5, 30]) } else { json!([]) } }),
            ),
            0..=2 => ("stat.regression.fit", fit),
            // By group alone, with nothing in numbers.
            _ if case == 11 => ("stat.regression.binary-logistic", json!({ "response": "Event", "categorical": ["Site"] })),
            _ if case == 15 => ("stat.regression.poisson", json!({ "response": "Count", "categorical": ["Site"] })),
            _ if case % 8 == 3 => ("stat.regression.binary-logistic", json!({ "response": "Event", "continuous": ["X"] })),
            _ => ("stat.regression.poisson", json!({ "response": "Count", "continuous": ["X", "Z"] })),
        };
        let step = step(command, settings, json!({ "inOrder": case % 2 == 0 }));
        sets.push((label, ws, step));
    }
    sets
}

fn regressions(referee: &mut Referee) -> Result<()> {
    hold(referee, regressions_sets(), REGRESSIONS_FINDINGS)
}

const EXPERIMENTS_FINDINGS: &[&str] = &[
    "good:repeats",
    "caution:noRepeats",
    "good:effectPower",
    "none:noDifference",
    "good:balancedRuns",
    "caution:unbalancedRuns",
    "good:asPlanned",
    "caution:missed",
    "good:apart",
    "caution:sharedMain",
    "good:middleStraight",
    "caution:middleBend",
    "good:modelFits",
];

pub fn experiments_sets() -> Vec<Set> {
    let mut random = create_random(173205);
    let mut sets = Vec::new();
    for case in 0..20 {
        let label = format!("experiment {case}");
        let factors = [3, 4, 3, 2][case % 4];
        let copies = [2, 1, 1, 3][case % 4];
        let half = case % 8 == 2;
        let mut rows: Vec<Vec<f64>> = Vec::new();
        for _ in 0..copies {
            for run in 0..(1 << factors) {
                let mut levels: Vec<f64> = (0..factors).map(|k| if (run >> k) & 1 == 1 { 1.0 } else { -1.0 }).collect();
                if half && levels.iter().product::<f64>() < 0.0 {
                    continue;
                }
                if case % 7 == 4 && run == 3 {
                    levels[0] *= 0.9;
                }
                rows.push(levels);
            }
        }
        if case % 3 == 0 {
            rows.extend(vec![vec![0.0; factors]; 3]);
        }
        let y: Vec<Option<f64>> = rows
            .iter()
            .enumerate()
            .map(|(i, levels)| {
                let bend = if case % 6 == 3 && levels.iter().all(|x| *x == 0.0) { 9.0 } else { 0.0 };
                let gone = case % 9 == 7 && i == 1;
                (!gone).then(|| round(50.0 + 3.0 * levels[0] - 2.0 * levels[1] + bend + normal(&mut random), 2))
            })
            .collect();
        let names = ["A", "B", "C", "D"];
        let mut columns = vec![numeric("Y", y)];
        columns.extend((0..factors).map(|k| numeric(names[k], rows.iter().map(|row| Some(100.0 + 10.0 * row[k])).collect())));
        let ws = sheet(columns);
        let more = json!({ "difference": if case % 5 == 4 { Value::Null } else { json!([1, 3, 6][case % 3]) } });
        let planned = if case % 7 == 4 { json!(vec![json!([90, 110]); factors]) } else { Value::Null };
        let settings = json!({ "response": "Y", "factors": names[..factors], "order": ([2, 1][case / 10]), "levels": planned });
        let step = step("stat.doe.factorial.analyze", settings, more);
        sets.push((label, ws, step));
    }
    for case in 0..6 {
        let label = format!("response surface {case}");
        let alpha = [1.4, 1.0][case % 2];
        let mut rows = vec![(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (-alpha, 0.0), (alpha, 0.0), (0.0, -alpha), (0.0, alpha)];
        rows.extend(vec![(0.0, 0.0); [4, 1, 3][case % 3]]);
        let y = rows.iter().map(|(a, b)| {
            let cubic = if case == 4 { 8.0 * a * a * b } else { 0.0 };
            Some(round(80.0 - 3.0 * a * a - 2.0 * b * b + a + cubic + 0.4 * normal(&mut random), 2))
        });
        let ws = sheet(vec![
            numeric("Y", y.collect()),
            numeric("A", rows.iter().map(|(a, _)| Some(100.0 + 10.0 * a)).collect()),
            numeric("B", rows.iter().map(|(_, b)| Some(50.0 + 5.0 * b)).collect()),
        ]);
        let settings = json!({ "response": "Y", "factors": ["A", "B"], "model": (["full", "linear"][case / 5]) });
        let step = step("stat.doe.response-surface.analyze", settings, json!({}));
        sets.push((label, ws, step));
    }
    sets
}

fn experiments(referee: &mut Referee) -> Result<()> {
    hold(referee, experiments_sets(), EXPERIMENTS_FINDINGS)
}

const GRAPHS_FINDINGS: &[&str] =
    &["good:enoughToDraw", "caution:fewToDraw", "stop:tooFewToDraw", "good:noGaps", "caution:manyGaps", "good:clear", "caution:stacked"];

pub fn graphs_sets() -> Vec<Set> {
    let mut random = create_random(223606);
    let mut sets = Vec::new();
    let commands = AREAS.iter().find(|(area, _)| *area == "assistant.graphs").map(|(_, commands)| *commands).unwrap_or_default();
    for case in 0..18 {
        let label = format!("graph {case}");
        let command = commands[case % commands.len()];
        let n = [60, 12, 4][case / 6];
        let ws = sheet(vec![
            numeric("A", sample(&mut random, n, 20.0, 1.0, [0, 5, 6][(case + case / 6) % 3])),
            numeric("B", sample(&mut random, n, 30.0, 1.0, [0, 6, 5][(case + case / 6) % 3])),
            texts("Shift", &(0..n).map(|i| Some(["day", "night"][i % 2])).collect::<Vec<_>>()),
        ]);
        let settings = match command {
            "graph.scatterplot" => json!({ "x": "A", "ys": ["B"] }),
            "graph.boxplot" | "graph.individual-value" => json!({ "columns": ["A"], "group": "Shift" }),
            _ => json!({ "columns": ["A", "B"] }),
        };
        let step = step(command, settings, json!({}));
        sets.push((label, ws, step));
    }
    sets
}

fn graphs(referee: &mut Referee) -> Result<()> {
    hold(referee, graphs_sets(), GRAPHS_FINDINGS)
}

pub fn edges_sets() -> Vec<Set> {
    let column = |name: &str, values: &[f64]| -> Column { numeric(name, values.iter().map(|x| Some(*x)).collect()) };
    let flat = sheet(vec![column("A", &[5.0; 12]), column("B", &[5.0, 5.1, 4.9, 5.0, 5.2, 5.1, 4.8, 5.0, 5.1, 5.3, 4.9, 5.0])]);
    let huge: Vec<f64> = (0..20).map(|i| 1e9 + f64::from((i * 7) % 11)).collect();
    let tiny: Vec<f64> = (0..20).map(|i| 1e-9 * (3.0 + f64::from((i * 7) % 11))).collect();
    let far = sheet(vec![column("A", &huge), column("B", &tiny)]);
    let two = sheet(vec![column("A", &[1.0, 2.0]), column("B", &[1.5, 2.5])]);
    let cases: Vec<(&str, &Worksheet, Value)> = vec![
        (
            "every value the same",
            &flat,
            step("stat.basic.one-t", json!({ "columns": ["A"], "hypothesized": 5 }), json!({ "difference": 1 })),
        ),
        (
            "one sample without spread",
            &flat,
            step("stat.basic.two-t", json!({ "first": "A", "second": "B" }), json!({ "difference": 1, "inOrder": true })),
        ),
        ("an individuals chart of one value", &flat, step("stat.control-charts.individuals.i-mr", json!({ "columns": ["B"] }), json!({}))),
        (
            "values a billion off",
            &far,
            step("stat.basic.one-t", json!({ "columns": ["A"], "hypothesized": 1e9 }), json!({ "difference": 2, "inOrder": true })),
        ),
        (
            "values near 1e-9",
            &far,
            step("stat.basic.one-t", json!({ "columns": ["B"], "hypothesized": 1e-9 }), json!({ "difference": 2e-9, "inOrder": true })),
        ),
        (
            "a tiny difference",
            &far,
            step("stat.basic.one-t", json!({ "columns": ["A"], "hypothesized": 1e9 }), json!({ "difference": 0.001 })),
        ),
        ("two values", &two, step("stat.basic.two-t", json!({ "first": "A", "second": "B" }), json!({ "inOrder": true }))),
        (
            "a capability study of a billion",
            &far,
            step(
                "stat.quality.capability.normal",
                json!({ "columns": ["A"], "subgroup": { "kind": "number", "value": 1 }, "lsl": 999_999_990, "usl": 1_000_000_020 }),
                json!({}),
            ),
        ),
    ];
    cases.into_iter().map(|(label, ws, step)| (label.to_owned(), ws.clone(), step)).collect()
}

fn edges(referee: &mut Referee) -> Result<()> {
    hold(referee, edges_sets(), &[])
}
