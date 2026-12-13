//! Stat › Control Charts: the Show-code Python against the Rust engine, on the reference datasets,
//! on sequences built to set off every test for special causes, and on seeded random worksheets
//! with every chart, subgroup layout, stage column, estimate of σ and historical value, agreeing to
//! 12 significant digits or both refusing the data (v1's `controlCharts.differential.test.ts`).

use serde_json::{Value, json};
use statlab_core::random::{Random, SeededRandom, create_random};
use statlab_data::worksheet::{Column, Worksheet};

use super::descriptive::random_values;
use super::{Referee, Test, Verdict, check, none, numbers, numeric, reference, sheet, strings_of, text, values_of};
use crate::Result;

pub const TESTS: &[Test] = &[
    ("control charts: the reference datasets, with every chart of each family", references),
    ("control charts: sequences that set off every test, with stages and missing values", patterns),
    ("control charts: 100 seeded random worksheets, with every chart and setting", random_worksheets),
    ("control charts: subgroups of up to 2,000 values; above, within c4's own error", large_subgroups),
    ("control charts: refusals where Python raises", refusals),
    ("control charts: only the last data of a repeated name", repeated_names),
];

const CONTROL_CHARTS: [&str; 12] = ["xbar-r", "xbar-s", "xbar", "r", "s", "i-mr", "i", "mr", "p", "np", "c", "u"];
const SUBGROUP_KINDS: [&str; 5] = ["xbar-r", "xbar-s", "xbar", "r", "s"];
const SIGMA_METHODS: [&str; 3] = ["rbar", "sbar", "pooled"];

fn family_of(kind: &str) -> &'static str {
    match kind {
        "i-mr" | "i" | "mr" => "individuals",
        "p" | "np" | "c" | "u" => "attributes",
        _ => "subgroups",
    }
}

fn id(kind: &str) -> String {
    format!("stat.control-charts.{}.{kind}", family_of(kind))
}

fn base(columns: &[usize]) -> Value {
    json!({
        "columns": columns,
        "layout": "column",
        "subgroup": { "kind": "number", "value": 1 },
        "stage": -1,
        "tests": [1, 2, 3, 4, 5, 6, 7, 8],
        "sigma": "rbar",
        "historical": { "mean": [], "sigma": [] },
    })
}

/// A copy of the settings with these fields changed.
fn with(settings: &Value, changes: Value) -> Value {
    let mut settings = settings.clone();
    for (key, value) in changes.as_object().into_iter().flatten() {
        settings[key] = value.clone();
    }
    settings
}

fn verdict(referee: &mut Referee, kind: &str, worksheet: &Worksheet, settings: &Value) -> Result<Verdict> {
    referee.verdict(&id(kind), worksheet, settings)
}

/// The two engines agree (and neither refused).
fn agree(referee: &mut Referee, kind: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    match verdict(referee, kind, worksheet, settings)? {
        Verdict::Differ(found) => none(&found, label),
        Verdict::BothRefused => Err(format!("{label}: both refused")),
    }
}

/// Both engines refuse the data.
fn refuse(referee: &mut Referee, kind: &str, worksheet: &Worksheet, settings: &Value, label: &str) -> Result<()> {
    check(matches!(verdict(referee, kind, worksheet, settings)?, Verdict::BothRefused), || format!("{label}: not both refused"))
}

/// The worksheet and settings that give a reference case.
fn setup(case: &Value) -> (Worksheet, Value) {
    let data = &case["data"];
    let given = &case["settings"];
    let mut columns: Vec<Column> = Vec::new();
    let mut settings = base(&[0]);
    settings["sigma"] = json!(given["sigma"].as_str().unwrap_or("rbar"));
    settings["historical"] = json!({ "mean": given["mean"].as_array().cloned().unwrap_or_default(), "sigma": given["sd"].as_array().cloned().unwrap_or_default() });
    if let Some(rows) = data["rows"].as_array() {
        let width = rows[0].as_array().map_or(0, Vec::len);
        for j in 0..width {
            columns.push(numeric(&format!("X{}", j + 1), rows.iter().map(|row| row[j].as_f64()).collect()));
        }
        settings["layout"] = json!("rows");
        settings["columns"] = json!((0..width).collect::<Vec<_>>());
    } else {
        let values = if data["counts"].is_array() { &data["counts"] } else { &data["values"] };
        columns.push(numeric("Data", values_of(values)));
    }
    if let Some(size) = data["size"].as_f64() {
        settings["subgroup"] = json!({ "kind": "number", "value": size });
    }
    for (key, name) in [("sizes", "Size"), ("ids", "ID")] {
        if data[key].is_array() {
            columns.push(numeric(name, values_of(&data[key])));
            settings["subgroup"] = json!({ "kind": "column", "column": columns.len() - 1 });
        }
    }
    if data["stage"].is_array() {
        columns.push(text("Phase", strings_of(&data["stage"])));
        settings["stage"] = json!(columns.len() - 1);
    }
    (sheet(columns), settings)
}

fn references(referee: &mut Referee) -> Result<()> {
    let refs = reference("control-charts.json")?;
    for case in refs["cases"].as_array().ok_or("no cases")? {
        let (worksheet, settings) = setup(case);
        let kind = case["chart"].as_str().unwrap_or_default();
        let kinds: Vec<&str> = match family_of(kind) {
            "subgroups" => SUBGROUP_KINDS.to_vec(),
            "individuals" => vec!["i-mr", "i", "mr"],
            _ => vec![kind],
        };
        for chart in kinds {
            agree(referee, chart, &worksheet, &settings, &format!("{} as {chart}", case["name"]))?;
        }
    }
    Ok(())
}

fn patterns(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261207);
    for k in 0..6 {
        for stages in [false, true] {
            let pattern: Vec<f64> = (0..30)
                .map(|i| match k {
                    0 => 0.3 + f64::from(i % 3) * 0.1, // one side, within 1 σ
                    1 => f64::from(i) * 0.2 - 3.0,     // a trend
                    2 => {
                        if i % 2 == 1 {
                            1.5
                        } else {
                            -1.5
                        }
                    } // alternating, beyond 1 σ
                    3 => {
                        if i % 4 == 0 {
                            0.0
                        } else {
                            2.5
                        }
                    } // beyond 2 σ, broken
                    4 => ((random.next() - 0.5) * 8.0).round() / 2.0, // ties and the center line
                    _ => (random.next() - 0.5) * 7.0,
                })
                .collect();
            let values: Vec<Option<f64>> = pattern.into_iter().map(|z| if random.next() < 0.1 { None } else { Some(z) }).collect();
            let rows = values.len();
            let mut columns = vec![numeric("Z", values)];
            if stages {
                columns.push(text(
                    "Stage",
                    (0..rows)
                        .map(|i| {
                            Some(
                                (if i < 11 {
                                    "A"
                                } else if i < 23 {
                                    "B"
                                } else {
                                    "C"
                                })
                                .to_owned(),
                            )
                        })
                        .collect(),
                ));
            }
            let worksheet = sheet(columns);
            let settings = with(&base(&[0]), json!({ "stage": if stages { 1 } else { -1 }, "historical": { "mean": [0], "sigma": [1] } }));
            for kind in ["i-mr", "i", "mr"] {
                agree(referee, kind, &worksheet, &settings, &format!("pattern {k}, {kind}"))?;
            }
            let estimated = with(&settings, json!({ "historical": { "mean": [], "sigma": [] } }));
            agree(referee, "i-mr", &worksheet, &estimated, &format!("pattern {k}, estimated"))?;
        }
    }
    Ok(())
}

/// Random values for a chart's family: counts of defects for attributes, measurements otherwise.
fn chart_values(random: &mut SeededRandom, kind: &str, size: f64) -> Vec<Option<f64>> {
    if family_of(kind) != "attributes" {
        return random_values(random);
    }
    let n = [0, 1, 5, 20, 25, 60][(random.next() * 6.0).floor() as usize];
    let rate = random.next() * if kind == "p" || kind == "np" { 0.5 } else { 6.0 };
    (0..n)
        .map(|_| {
            if random.next() < 0.08 {
                return None;
            }
            let base = random.next() * 2.0 * rate * size;
            let extra = if random.next() < 0.02 { size * 3.0 } else { 0.0 };
            Some((base + extra).floor().min(1e9))
        })
        .collect()
}

fn pick<T: Clone>(random: &mut SeededRandom, items: &[T]) -> T {
    items[(random.next() * items.len() as f64).floor() as usize].clone()
}

fn random_worksheets(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(20261208);
    let mut refused = 0;
    for k in 0..100 {
        let kind = CONTROL_CHARTS[k % CONTROL_CHARTS.len()];
        let family = family_of(kind);
        let size = pick(&mut random, &[1.0, 2.0, 3.0, 5.0, 8.0]);
        let count = 1 + (random.next() * 2.0).floor() as usize;
        let mut columns: Vec<Column> = (0..count)
            .map(|j| {
                let name = pick(&mut random, &["Diameter", "Width", "", "Diameter"]);
                let name = if name.is_empty() { format!("C{}", j + 1) } else { name.to_owned() };
                numeric(&name, chart_values(&mut random, kind, size))
            })
            .collect();
        let rows = columns.iter().map(|column| column.values.len()).max().unwrap_or(0);
        let mut settings = base(&(0..count).collect::<Vec<_>>());
        let tests: Vec<u32> = (1..=8).filter(|_| random.next() < 0.6).collect();
        settings["tests"] = json!(tests);
        settings["sigma"] = json!(pick(&mut random, &SIGMA_METHODS));
        if family == "subgroups" {
            let layout = if random.next() < 0.2 && count == 2 { "rows" } else { "column" };
            settings["layout"] = json!(layout);
            if layout == "column" {
                if random.next() < 0.5 {
                    settings["subgroup"] = json!({ "kind": "number", "value": pick(&mut random, &[2, 3, 4, 5, 7]) });
                } else {
                    let lot = (0..rows)
                        .map(|i| {
                            let width = pick(&mut random, &[1.0, 2.0, 3.0, 4.0, 6.0]);
                            Some((i as f64 / width).floor() + if random.next() < 0.05 { 0.5 } else { 0.0 })
                        })
                        .collect();
                    columns.push(numeric("Lot", lot));
                    settings["subgroup"] = json!({ "kind": "column", "column": columns.len() - 1 });
                }
            }
        } else if family == "attributes" && kind != "c" {
            if random.next() < 0.5 {
                settings["subgroup"] = json!({ "kind": "number", "value": size });
            } else {
                let inspected = (0..rows)
                    .map(|_| {
                        if random.next() < 0.05 {
                            return None;
                        }
                        let more = (random.next() * 3.0).floor();
                        Some(size + more * if random.next() < 0.1 { 0.0 } else { 1.0 })
                    })
                    .collect();
                columns.push(numeric("Inspected", inspected));
                settings["subgroup"] = json!({ "kind": "column", "column": columns.len() - 1 });
            }
        }
        let stages = random.next() < 0.4;
        if stages {
            let cut = 1 + (random.next() * (rows.max(2) - 1) as f64).floor() as usize;
            let phases = (0..rows)
                .map(|i| {
                    Some(
                        (if i < cut {
                            "Before"
                        } else if i < cut + 7 {
                            "After"
                        } else {
                            "Later"
                        })
                        .to_owned(),
                    )
                })
                .collect();
            columns.push(text("Phase", phases));
            settings["stage"] = json!(columns.len() - 1);
        }
        if random.next() < 0.3 {
            let mean = if family == "attributes" {
                if kind == "p" || kind == "np" { 0.05 + random.next() * 0.3 } else { 0.5 + random.next() * 4.0 }
            } else {
                random.next() * 10.0
            };
            let means = if stages && random.next() < 0.5 {
                json!([mean, null, mean * 1.1])
            } else {
                json!([if random.next() < 0.3 { None } else { Some(mean) }])
            };
            let sigmas = if family == "attributes" {
                json!([])
            } else {
                json!([if random.next() < 0.5 { None } else { Some(0.1 + random.next()) }])
            };
            settings["historical"] = json!({ "mean": means, "sigma": sigmas });
        }
        match verdict(referee, kind, &sheet(columns), &settings)? {
            Verdict::BothRefused => refused += 1,
            Verdict::Differ(found) => none(&found, &format!("case {k}: {kind}"))?,
        }
    }
    // Some proportions above 1, which both refuse (negative counts and historical proportions
    // outside 0 to 1 are tried in the refusals); most runs give charts.
    check(refused < 20, || format!("{refused} refused"))
}

fn large_subgroups(referee: &mut Referee) -> Result<()> {
    let mut random = create_random(7);
    for size in [2, 25, 100, 400, 2000] {
        let values: Vec<f64> = (0..size * 3).map(|_| 10.0 + random.next()).collect();
        let worksheet = sheet(vec![numbers("X", &values)]);
        for sigma in SIGMA_METHODS {
            let settings = with(&base(&[0]), json!({ "subgroup": { "kind": "number", "value": size }, "sigma": sigma }));
            for kind in ["xbar-r", "xbar-s"] {
                agree(referee, kind, &worksheet, &settings, &format!("{size}, {sigma}, {kind}"))?;
            }
        }
    }
    // c4 = √(2/(n − 1))·exp(lgamma(n/2) − lgamma((n − 1)/2)): its two log-gammas, about
    // (n/2)·ln(n/2) each, cancel, so a last-bit difference between the Rust's ln and CPython's
    // moves c4 by up to ε·(n/2)·ln(n/2) (statlab-core's constants.rs), 1e-11 at n = 10⁴; σ from
    // Sbar or the pooled standard deviation, divided by c4, and the S chart's limits carry that;
    // √(1 − c4²) multiplies it by about 2n, but that term is only about 1/√(2n) of each limit.
    // 1e-12·n bounds both with room to spare.
    let size = 6000.0;
    let values: Vec<f64> = (0..12000).map(|_| 10.0 + random.next()).collect();
    let worksheet = sheet(vec![numbers("X", &values)]);
    for sigma in SIGMA_METHODS {
        let settings = with(&base(&[0]), json!({ "subgroup": { "kind": "number", "value": size }, "sigma": sigma }));
        for kind in ["xbar-r", "xbar-s"] {
            let Verdict::Differ(found) = verdict(referee, kind, &worksheet, &settings)? else {
                return Err(format!("{sigma}, {kind}: both refused"));
            };
            let beyond: Vec<_> = found
                .into_iter()
                .filter(|d| !matches!((d.python.as_f64(), d.rust.as_f64()), (Some(p), Some(r)) if (p - r).abs() <= 1e-12 * size * p.abs()))
                .collect();
            none(&beyond, &format!("{sigma}, {kind}"))?;
        }
    }
    Ok(())
}

fn refusals(referee: &mut Referee) -> Result<()> {
    let stage = || text("Stage", ["A", "A", "B", "B", "C", "C"].iter().map(|s| Some((*s).to_owned())).collect());
    let pairs = json!({ "kind": "number", "value": 2 });
    refuse(
        referee,
        "i",
        &sheet(vec![numbers("X", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), stage()]),
        &with(&base(&[0]), json!({ "stage": 1, "historical": { "mean": [1, 2], "sigma": [] } })),
        "more stages than historical values",
    )?;
    refuse(
        referee,
        "p",
        &sheet(vec![numbers("X", &[3.0, 3.0, 1.0])]),
        &with(&base(&[0]), json!({ "subgroup": pairs })),
        "a proportion above 1",
    )?;
    refuse(referee, "c", &sheet(vec![numbers("X", &[-1.0, -2.0, 1.0])]), &base(&[0]), "negative counts")?;
    refuse(
        referee,
        "p",
        &sheet(vec![numbers("X", &[1.0, 0.0, 1.0])]),
        &with(&base(&[0]), json!({ "subgroup": pairs, "historical": { "mean": [1.5], "sigma": [] } })),
        "a historical proportion above 1",
    )?;
    refuse(
        referee,
        "np",
        &sheet(vec![numbers("X", &[1.0, 0.0, 1.0])]),
        &with(&base(&[0]), json!({ "subgroup": pairs, "historical": { "mean": [-0.1], "sigma": [] } })),
        "a negative historical proportion",
    )
}

fn repeated_names(referee: &mut Referee) -> Result<()> {
    let pairs = json!({ "kind": "number", "value": 2 });
    let worksheet = sheet(vec![numbers("D", &[3.0, 3.0]), numbers("D", &[0.0, 1.0])]);
    agree(referee, "p", &worksheet, &with(&base(&[0, 1]), json!({ "subgroup": pairs })), "p")?;
    let stage = text("Stage", ["A", "A", "B", "B", "C", "C"].iter().map(|s| Some((*s).to_owned())).collect());
    let worksheet = sheet(vec![numbers("X", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), numbers("X", &[1.0, 3.0]), stage]);
    let settings = with(&base(&[0, 1]), json!({ "subgroup": pairs, "stage": 2, "historical": { "mean": [1, 2], "sigma": [] } }));
    agree(referee, "xbar-r", &worksheet, &settings, "xbar-r")?;
    let worksheet = sheet(vec![numbers("A", &[1.0, 2.0]), numbers("B", &[3.0, 4.0, 9.0]), numbers("A", &[5.0, 7.0, 6.0])]);
    agree(referee, "i", &worksheet, &base(&[0, 1, 2]), "i")
}
