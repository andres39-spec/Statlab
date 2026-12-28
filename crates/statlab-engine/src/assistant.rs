//! The Assistant's report cards (P10): whether the data behind a result can bear it. Each check
//! runs one of this engine's own commands (a normality test, a control chart, a power calculation)
//! on the data and weighs its answer against a threshold; nothing statistical is worked out a
//! second way here. A check's verdict is `good`, `caution` or `stop`, or `none` when these data
//! cannot answer its question, and its `case` names the finding the report writes out.
//!
//! The thresholds are StatLab's own. Two rules run through them:
//!
//! * A check that is a hypothesis test cautions at 1 in 100 ([`RARE`]), shared by Bonferroni among
//!   the tests the check makes, where the analysis itself usually takes 1 in 20: a card makes half
//!   a dozen checks at once, and one that cries wolf on good data is soon ignored.
//! * A share of points past control limits is judged by [`allowed`], since a chart in perfect order
//!   still flags one point in a few hundred.
//!
//! Each threshold is justified where it is defined, and `xtask/src/assistant_cards.rs`
//! measures how often good data are cautioned.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value, json};
use statlab_core::scipy::{ndtr, t_upper_tail};

use crate::EngineError;

/// How rarely luck alone may set off a check that is a hypothesis test.
const RARE: f64 = 0.01;
/// The power usually asked of a study: 4 chances in 5 of seeing a difference that is there.
const POWER: f64 = 0.8;
/// Below even odds a study that finds nothing says next to nothing.
const EVEN_ODDS: f64 = 0.5;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistantInput {
    /// The command checked.
    pub command: String,
    /// What the checks need to know of its settings, and what only the person knows.
    #[serde(default)]
    pub options: Map<String, Value>,
    /// The samples the checks take one by one.
    #[serde(default)]
    pub samples: Vec<Vec<f64>>,
    /// The engine's commands the checks run, each with its input; what a check fills in is null.
    #[serde(default)]
    pub sections: BTreeMap<String, Section>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Section {
    pub command: String,
    pub input: Value,
}

/// One area's card.
pub fn report_card(area: &str, input: &AssistantInput) -> Result<Value, EngineError> {
    let card = Card { input };
    let checks = match area {
        "assistant.tests" => card.tests()?,
        "assistant.capability" => card.capability()?,
        "assistant.control-charts" => card.control_charts()?,
        "assistant.msa" => card.msa()?,
        "assistant.regression" => card.regression()?,
        "assistant.doe" => card.doe()?,
        "assistant.graphs" => card.graphs(),
        _ => return Err(EngineError::new(format!("The Rust engine has no command named {area}."))),
    };
    Ok(json!({ "command": input.command, "checks": checks }))
}

/// A check's finding, with the numbers behind it.
fn check(id: &str, verdict: &str, case: &str, numbers: Value) -> Value {
    let mut out = Map::new();
    out.insert("id".to_owned(), json!(id));
    out.insert("verdict".to_owned(), json!(verdict));
    out.insert("case".to_owned(), json!(case));
    if let Value::Object(numbers) = numbers {
        out.extend(numbers);
    }
    Value::Object(out)
}

/// How many of `points` past the 3-sigma limits count as a chart's own false alarms: one, and one
/// more for every 50 points. A steady process puts about 1 point in 300 past them, a few more when
/// the limits come from the same few points; two or more in the first 50 is rare enough to mean
/// something (`xtask/src/assistant_cards.rs` measures it).
fn allowed(points: f64) -> f64 {
    1.0 + (points / 50.0).floor()
}

/// The verdict on `outside` of `points` past the limits: more than the chart's own false alarms is
/// a caution, and more than a tenth (3 at least) a stop, since limits and capability then describe
/// a process that never was.
fn steadiness(outside: f64, points: f64) -> &'static str {
    if outside >= 4.0 && outside > points / 10.0 {
        "stop"
    } else if outside > allowed(points) {
        "caution"
    } else {
        "good"
    }
}

fn number(value: &Value) -> Option<f64> {
    value.as_f64().filter(|x| x.is_finite())
}

fn numbers(value: &Value) -> Vec<Option<f64>> {
    value.as_array().map(|items| items.iter().map(number).collect()).unwrap_or_default()
}

fn length(value: &Value) -> f64 {
    value.as_array().map_or(0.0, |items| items.len() as f64)
}

/// The smallest and the largest of the numbers.
fn extremes(values: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    values.fold(None, |ends, x| match ends {
        None => Some((x, x)),
        Some((low, high)) => Some((f64::min(low, x), f64::max(high, x))),
    })
}

/// The chart of a control chart's result: its only one.
fn only(out: &Value) -> &Value {
    out.as_object().and_then(|charts| charts.values().next()).unwrap_or(&Value::Null)
}

/// How many different points test 1 flags on a chart's panels, and how many points it has.
fn outside(chart: &Value) -> (f64, f64) {
    let mut flagged = std::collections::BTreeSet::new();
    let mut points = 0.0_f64;
    for panel in chart["panels"].as_object().into_iter().flat_map(|panels| panels.values()) {
        points = points.max(numbers(&panel["values"]).iter().flatten().count() as f64);
        flagged.extend(panel["tests"]["1"].as_array().into_iter().flatten().filter_map(Value::as_u64));
    }
    (flagged.len() as f64, points)
}

/// The same for the charts of P8, whose panels and tests are lists.
fn outside_special(chart: &Value) -> (f64, f64) {
    let mut flagged = std::collections::BTreeSet::new();
    let mut points = 0.0_f64;
    for panel in chart["panels"].as_array().into_iter().flatten() {
        points = points.max(numbers(&panel["values"]).iter().flatten().count() as f64);
        for test in panel["tests"].as_array().into_iter().flatten().filter(|test| test["test"] == 1) {
            flagged.extend(test["points"].as_array().into_iter().flatten().filter_map(Value::as_u64));
        }
    }
    (flagged.len() as f64, points)
}

/// The externally studentized residual furthest out, with its two-sided p-value shared by
/// Bonferroni among the n rows (Cook and Weisberg, 1982, section 2.2.2), from the internally
/// studentized residuals rᵢ on `df` degrees of freedom: t = r·√((df − 1)/(df − r²)).
fn furthest(standardized: &[Option<f64>], df: f64) -> Option<(usize, f64)> {
    if df < 2.0 {
        return None;
    }
    let n = standardized.iter().flatten().count() as f64;
    let mut found: Option<(usize, f64)> = None;
    for (i, r) in standardized.iter().enumerate() {
        let Some(r) = r else { continue };
        let left = df - r * r;
        let p = if left <= 0.0 { 0.0 } else { (2.0 * n * t_upper_tail(r.abs() * ((df - 1.0) / left).sqrt(), df - 1.0)).min(1.0) };
        if found.is_none_or(|(_, least)| p < least) {
            found = Some((i, p));
        }
    }
    found
}

/// The largest of Cook's distances Dᵢ = rᵢ²·hᵢ/((1 − hᵢ)·p) and its row.
fn cook(standardized: &[Option<f64>], leverage: &[Option<f64>], rank: f64) -> Option<(usize, f64)> {
    let mut found: Option<(usize, f64)> = None;
    for (i, (r, h)) in standardized.iter().zip(leverage).enumerate() {
        let (Some(r), Some(h)) = (r, h) else { continue };
        if *h >= 1.0 {
            continue;
        }
        let distance = r * r * h / ((1.0 - h) * rank);
        if found.is_none_or(|(_, most)| distance > most) {
            found = Some((i, distance));
        }
    }
    found
}

struct Card<'a> {
    input: &'a AssistantInput,
}

impl Card<'_> {
    fn has(&self, key: &str) -> bool {
        self.input.sections.contains_key(key)
    }

    /// Run a section's command, with what this check fills in at each pointer of its input.
    fn call(&self, key: &str, binds: &[(&str, Value)]) -> Result<Value, EngineError> {
        let section = self.input.sections.get(key).ok_or_else(|| EngineError::new(format!("The report card needs its {key} section.")))?;
        if section.command.starts_with("assistant.") {
            return Err(EngineError::new("A report card cannot check another report card."));
        }
        let mut input = section.input.clone();
        for (pointer, value) in binds {
            if let Some(slot) = input.pointer_mut(pointer) {
                *slot = value.clone();
            }
        }
        let text = serde_json::to_string(&input).map_err(|error| EngineError::new(error.to_string()))?;
        serde_json::from_str(&crate::run(&section.command, &text)?).map_err(|error| EngineError::new(error.to_string()))
    }

    /// The same, or null where the command refuses these data (a sample whose values are all equal
    /// has no shape to test): the check then says it could not be made.
    fn attempt(&self, key: &str, binds: &[(&str, Value)]) -> Value {
        if self.has(key) { self.call(key, binds).unwrap_or(Value::Null) } else { Value::Null }
    }

    fn option(&self, key: &str) -> &Value {
        self.input.options.get(key).unwrap_or(&Value::Null)
    }

    fn number(&self, key: &str) -> Option<f64> {
        number(self.option(key))
    }

    fn flag(&self, key: &str) -> bool {
        self.option(key) == &Value::Bool(true)
    }

    // ---- Comparisons ------------------------------------------------------------------------

    fn tests(&self) -> Result<Vec<Value>, EngineError> {
        let out = self.call("analysis", &[])?;
        let mut checks = Vec::new();
        match self.input.command.as_str() {
            "stat.basic.one-t" | "stat.basic.two-t" | "stat.basic.paired-t" | "stat.anova.one-way" => {
                let (sigma, p, statistic) = match self.input.command.as_str() {
                    "stat.basic.one-t" => {
                        let row = &out["samples"][0];
                        (number(&row["StDev"]), number(&row["p"]), number(&row["statistic"]))
                    }
                    "stat.basic.two-t" => {
                        // The spread one value has about its own mean, the two samples counted alike.
                        let (a, b) = (number(&out["first"]["StDev"]), number(&out["second"]["StDev"]));
                        let sigma = a.zip(b).map(|(a, b)| (a / 2f64.sqrt()).hypot(b / 2f64.sqrt()));
                        (sigma, number(&out["p"]), number(&out["statistic"]))
                    }
                    "stat.basic.paired-t" => (number(&out["difference"]["StDev"]), number(&out["p"]), number(&out["statistic"])),
                    _ => (number(&out["S"]), number(&out["welch"]["p"]).or_else(|| number(&out["anova"]["p"])), None),
                };
                checks.push(self.power_of_means(sigma, p));
                checks.push(self.outliers());
                checks.push(self.shape_of_means());
                if self.has("spread") {
                    checks.push(self.spread());
                }
                checks.push(self.order());
                if self.input.command != "stat.anova.one-way" {
                    checks.push(self.direction(p, statistic));
                }
            }
            "stat.basic.one-variance" | "stat.basic.two-variances" | "stat.anova.equal-variances" => {
                checks.push(self.amount_for_spread());
                checks.push(self.outliers());
                checks.push(self.shape_of_spread());
                checks.push(self.order());
                if self.input.command != "stat.anova.equal-variances" {
                    // Which side the data lie on: the standard deviation against the value, or the first's against the second's.
                    let (estimate, p) = if self.input.command == "stat.basic.one-variance" {
                        let row = &out["samples"][0];
                        (number(&row["StDev"]), number(&row["bonett"]["p"]))
                    } else {
                        let p = if self.flag("normal") { &out["f"]["p"] } else { &out["bonett"]["p"] };
                        (number(&out["ratio"]), number(p))
                    };
                    let side = estimate.zip(self.number("hypothesized")).map(|(s, h)| s - h);
                    checks.push(self.direction(p, side));
                }
            }
            "stat.basic.one-proportion" | "stat.basic.two-proportions" => {
                let rows = if self.input.command == "stat.basic.one-proportion" {
                    vec![&out["samples"][0]]
                } else {
                    vec![&out["first"], &out["second"]]
                };
                let counts: Vec<(f64, f64)> = rows.iter().filter_map(|row| Some((number(&row["events"])?, number(&row["N"])?))).collect();
                let p = if rows.len() == 1 { number(&rows[0]["p"]) } else { number(&out["fisher"]).or_else(|| number(&out["p"])) };
                checks.push(self.power_of_proportions(&counts, p));
                checks.push(self.few_events(&counts));
                let side = if rows.len() == 1 {
                    number(&rows[0]["proportion"]).zip(self.number("hypothesized")).map(|(p, h)| p - h)
                } else {
                    number(&out["difference"]).map(|d| d - self.number("hypothesized").unwrap_or(0.0))
                };
                checks.push(self.direction(p, side));
            }
            "stat.basic.one-poisson" | "stat.basic.two-poisson" => {
                let single = self.input.command == "stat.basic.one-poisson";
                let rows = if single { vec![&out["samples"][0]] } else { vec![&out["first"], &out["second"]] };
                let least = rows.iter().filter_map(|row| number(&row["total"])).fold(f64::INFINITY, f64::min);
                // With 10 events the 95% interval already runs from half to nearly twice the rate; with
                // fewer than 3 it reaches from almost nothing to several times it.
                let (verdict, case) = if least >= 10.0 {
                    ("good", "rate")
                } else if least >= 3.0 {
                    ("caution", "rateFew")
                } else {
                    ("stop", "rateHardlyAny")
                };
                checks.push(check("amount", verdict, case, json!({ "events": least })));
                let (p, side) = if single {
                    let rate = number(&rows[0]["rate"]).zip(self.number("hypothesized")).map(|(r, h)| r - h);
                    (number(&rows[0]["p"]), rate)
                } else {
                    let p = number(&out["exact"]).or_else(|| number(&out["p"]));
                    (p, number(&out["difference"]).map(|d| d - self.number("hypothesized").unwrap_or(0.0)))
                };
                checks.push(self.direction(p, side));
            }
            _ => {
                let expected: Vec<f64> =
                    out["expected"].as_array().into_iter().flatten().flat_map(|row| numbers(row).into_iter().flatten()).collect();
                checks.push(self.expected_counts(&expected, number(&out["fisher"]).is_some()));
                let (n, missing) = (number(&out["N"]).unwrap_or(0.0), number(&out["missing"]).unwrap_or(0.0));
                checks.push(gaps(missing, missing + n));
            }
        }
        Ok(checks)
    }

    /// Enough data to see the difference that matters: the power of this very test, by the power
    /// command, at the spread these data show.
    fn power_of_means(&self, sigma: Option<f64>, p: Option<f64>) -> Value {
        let sizes: Vec<f64> = self.input.samples.iter().map(|values| values.len() as f64).collect();
        // Two unequal samples see as much as two of their harmonic mean; several levels, at least
        // as much as if all had the smallest one's size.
        let size = match sizes.as_slice() {
            [a, b] if self.input.command == "stat.basic.two-t" => (2.0 / (1.0 / a + 1.0 / b)).floor(),
            _ => sizes.iter().copied().fold(f64::INFINITY, f64::min),
        };
        let Some(sigma) = sigma.filter(|sigma| *sigma > 0.0) else {
            return check("amount", "stop", "flat", json!({ "n": size }));
        };
        let less = self.option("alternative") == "less";
        let signed = |difference: f64| if less { -difference } else { difference };
        let run = |sizes: Value, effects: Value, powers: Value| {
            let binds = [("/sigma", json!(sigma)), ("/sizes", sizes), ("/effects", effects), ("/powers", powers)];
            self.attempt("power", &binds)["rows"][0].clone()
        };
        let Some(difference) = self.number("difference") else {
            let seen = number(&run(json!([size]), json!([]), json!([POWER]))["effect"]).map(f64::abs);
            // Nobody said what difference matters: ten values a group is where a spread is known
            // within about a quarter either way, and two give no idea of it.
            let (verdict, case) = if size < 3.0 {
                ("stop", "hardlyAny")
            } else if size < 10.0 {
                ("caution", "few")
            } else {
                ("good", "sees")
            };
            return check("amount", verdict, case, json!({ "n": size, "detectable": seen }));
        };
        let power = number(&run(json!([size]), json!([signed(difference)]), json!([]))["power"]);
        let enough = power.is_some_and(|power| power >= POWER);
        let needed = if enough { None } else { number(&run(json!([]), json!([signed(difference)]), json!([POWER]))["size"]) };
        let numbers = json!({ "n": size, "difference": difference, "power": power, "needed": needed });
        let found = p.zip(self.number("alpha")).is_some_and(|(p, alpha)| p < alpha);
        match power {
            None => check("amount", "none", "noPower", numbers),
            Some(_) if enough => check("amount", "good", "power", numbers),
            Some(_) if found => check("amount", "good", "found", numbers),
            Some(power) if power < EVEN_ODDS => check("amount", "stop", "blind", numbers),
            Some(_) => check("amount", "caution", "weak", numbers),
        }
    }

    fn power_of_proportions(&self, counts: &[(f64, f64)], p: Option<f64>) -> Value {
        let n = match counts {
            [(_, a), (_, b)] => (2.0 / (1.0 / a + 1.0 / b)).floor(),
            _ => counts.first().map_or(0.0, |(_, n)| *n),
        };
        // The share the difference is counted from: the target, or both samples' together.
        let base = if counts.len() == 1 {
            self.number("hypothesized")
        } else {
            Some(counts.iter().map(|(events, _)| events).sum::<f64>() / counts.iter().map(|(_, n)| n).sum::<f64>())
        };
        let base = base.filter(|base| *base > 0.0 && *base < 1.0);
        let less = self.option("alternative") == "less";
        let (Some(base), Some(difference)) = (base, self.number("difference")) else {
            // Without a difference that matters, 30 items a sample: a share is then known within
            // about 18 points either way at worst.
            let (verdict, case) = if n >= 30.0 { ("good", "items") } else { ("caution", "fewItems") };
            return check("amount", verdict, case, json!({ "n": n }));
        };
        let up = base + difference;
        let other = if less || up >= 1.0 { base - difference } else { up };
        let numbers = |power: Option<f64>, needed: Option<f64>| json!({ "n": n, "difference": difference, "base": base, "other": other, "power": power, "needed": needed });
        if other <= 0.0 || other >= 1.0 {
            return check("amount", "none", "noPower", numbers(None, None));
        }
        let run = |sizes: Value, powers: Value| {
            let binds = [("/hypothesized", json!(base)), ("/sizes", sizes), ("/effects", json!([other])), ("/powers", powers)];
            self.attempt("power", &binds)["rows"][0].clone()
        };
        let power = number(&run(json!([n]), json!([]))["power"]);
        let enough = power.is_some_and(|power| power >= POWER);
        let needed = if enough { None } else { number(&run(json!([]), json!([POWER]))["size"]) };
        let numbers = numbers(power, needed);
        let found = p.zip(self.number("alpha")).is_some_and(|(p, alpha)| p < alpha);
        match power {
            None => check("amount", "none", "noPower", numbers),
            Some(_) if enough => check("amount", "good", "power", numbers),
            Some(_) if found => check("amount", "good", "found", numbers),
            Some(power) if power < EVEN_ODDS => check("amount", "stop", "blind", numbers),
            Some(_) => check("amount", "caution", "weak", numbers),
        }
    }

    /// The normal approximation for two proportions asks for 5 events and 5 non-events in each
    /// sample; one proportion's exact test asks for nothing.
    fn few_events(&self, counts: &[(f64, f64)]) -> Value {
        let least = counts.iter().map(|(events, n)| events.min(n - events)).fold(f64::INFINITY, f64::min);
        let (verdict, case) = if self.flag("exact") {
            ("good", "exact")
        } else if least >= 5.0 {
            ("good", "enoughEvents")
        } else {
            ("caution", "rareEvents")
        };
        check("counts", verdict, case, json!({ "least": least }))
    }

    /// Cochran's rule for the chi-square test: at most a fifth of the cells expected below 5 and
    /// none below 1 (Cochran, 1954); a 2 × 2 table has Fisher's exact test besides.
    fn expected_counts(&self, expected: &[f64], fisher: bool) -> Value {
        if expected.is_empty() {
            return check("counts", "stop", "noTable", json!({}));
        }
        let small = expected.iter().filter(|e| **e < 5.0).count() as f64;
        let least = expected.iter().copied().fold(f64::INFINITY, f64::min);
        let cells = expected.len() as f64;
        let thin = small > cells / 5.0 || least < 1.0;
        let (verdict, case) = match (thin, fisher) {
            (false, _) => ("good", "cells"),
            (true, true) => ("good", "cellsFisher"),
            (true, false) => ("caution", "thinCells"),
        };
        check("counts", verdict, case, json!({ "small": small, "cells": cells, "least": least }))
    }

    /// Grubbs' test on each sample, its p-value shared among them.
    fn outliers(&self) -> Value {
        let tested: Vec<(usize, Value)> = self
            .input
            .samples
            .iter()
            .enumerate()
            .filter(|(_, values)| values.len() >= 3)
            .map(|(i, values)| (i, self.attempt("outliers", &[("/columns/0", json!(values))])["samples"][0].clone()))
            .filter(|(_, row)| number(&row["p"]).is_some())
            .collect();
        let k = tested.len() as f64;
        let worst = tested.iter().min_by(|(_, a), (_, b)| number(&a["p"]).unwrap_or(1.0).total_cmp(&number(&b["p"]).unwrap_or(1.0)));
        let Some((sample, row)) = worst else { return check("unusual", "none", "tooFew", json!({})) };
        let p = (number(&row["p"]).unwrap_or(1.0) * k).min(1.0);
        let (verdict, case) = if p < RARE { ("caution", "unusual") } else { ("good", "nothingUnusual") };
        check("unusual", verdict, case, json!({ "sample": sample, "row": row["row"], "value": row["value"], "p": p }))
    }

    /// The least Anderson-Darling p-value of the samples, shared among them, with its sample. A
    /// p-value given as a bound ("below 0.005") counts as 0.
    fn least_shape(&self, samples: &[(usize, &Vec<f64>)]) -> Option<(usize, f64)> {
        let mut found: Option<(usize, f64)> = None;
        let mut tested = 0.0;
        for (i, values) in samples {
            let out = self.attempt("shape", &[("/values", json!(values))]);
            let Some(p) = number(&out["p"]) else { continue };
            let p = if out["bound"] == "<" { 0.0 } else { p };
            tested += 1.0;
            if found.is_none_or(|(_, least)| p < least) {
                found = Some((*i, p));
            }
        }
        found.map(|(i, p)| (i, f64::min(p * tested, 1.0)))
    }

    /// A mean of 30 or more values is close to normal whatever the values' own shape, unless they
    /// are very skewed, so the shape is only weighed for smaller samples; below 8 no test could tell.
    fn shape_of_means(&self) -> Value {
        let small: Vec<(usize, &Vec<f64>)> = self.input.samples.iter().enumerate().filter(|(_, values)| values.len() < 30).collect();
        let least = self.input.samples.iter().map(Vec::len).min().unwrap_or(0) as f64;
        if small.is_empty() {
            return check("shape", "good", "large", json!({ "n": least }));
        }
        let testable: Vec<(usize, &Vec<f64>)> = small.into_iter().filter(|(_, values)| values.len() >= 8).collect();
        match self.least_shape(&testable) {
            None => check("shape", "none", "tooFew", json!({ "n": least })),
            Some((sample, p)) => {
                let (verdict, case) = if p < RARE { ("caution", "skewed") } else { ("good", "ordinary") };
                check("shape", verdict, case, json!({ "n": least, "sample": sample, "p": p }))
            }
        }
    }

    /// Bonett's and Levene's methods hold for other shapes; the F, chi-square and Bartlett tests
    /// do not at any size, so with them the shape is weighed for every sample.
    fn shape_of_spread(&self) -> Value {
        let testable: Vec<(usize, &Vec<f64>)> = self.input.samples.iter().enumerate().filter(|(_, values)| values.len() >= 8).collect();
        let least = self.input.samples.iter().map(Vec::len).min().unwrap_or(0) as f64;
        match self.least_shape(&testable) {
            None => check("shape", "none", "tooFew", json!({ "n": least })),
            Some((sample, p)) => {
                let (verdict, case) = match (p < RARE, self.flag("normal")) {
                    (false, _) => ("good", "ordinary"),
                    (true, true) => ("caution", "needsNormal"),
                    (true, false) => ("good", "robust"),
                };
                check("shape", verdict, case, json!({ "n": least, "sample": sample, "p": p }))
            }
        }
    }

    /// Standard deviations take more data than means: from 10 values one is known within about 45%
    /// either way, from 30 within about 25% (1.96/√(2(n − 1)), the large-sample margin).
    fn amount_for_spread(&self) -> Value {
        let n = self.input.samples.iter().map(Vec::len).min().unwrap_or(0) as f64;
        let margin = (n >= 2.0).then(|| 1.96 / (2.0 * (n - 1.0)).sqrt());
        let (verdict, case) = if n >= 30.0 {
            ("good", "spreadKnown")
        } else if n >= 10.0 {
            ("caution", "spreadRough")
        } else {
            ("stop", "spreadUnknown")
        };
        check("amount", verdict, case, json!({ "n": n, "margin": margin }))
    }

    /// Levene's test of equal spreads, which only matters to a test that pools them.
    fn spread(&self) -> Value {
        let out = self.attempt("spread", &[("/levels", json!(self.input.samples))]);
        let p = number(&out["levene"]["p"]);
        let spreads: Vec<f64> = out["levels"].as_array().into_iter().flatten().filter_map(|level| number(&level["StDev"])).collect();
        let ratio = extremes(spreads.into_iter()).and_then(|(low, high)| (low > 0.0).then_some(high / low));
        let pooled = self.flag("pooled");
        let (verdict, case) = match p {
            None => ("none", "tooFew"),
            Some(p) if p < RARE && pooled => ("caution", "unequalPooled"),
            Some(p) if p < RARE => ("good", "unequal"),
            Some(_) if pooled => ("good", "alikePooled"),
            Some(_) => ("good", "alike"),
        };
        check("spread", verdict, case, json!({ "ratio": ratio, "p": p }))
    }

    /// Rows in time order: each sample's individuals chart and its runs about the mean.
    fn order(&self) -> Value {
        if !self.flag("inOrder") {
            return check("order", "none", "noOrder", json!({}));
        }
        let (mut out, mut points, mut runs) = (0.0, 0.0, Vec::new());
        for values in self.input.samples.iter().filter(|values| values.len() >= 8) {
            let chart = self.attempt("chart", &[("/charts/0/values", json!(values))]);
            let individuals = &only(&chart)["panels"]["i"];
            out += length(&individuals["tests"]["1"]);
            points += length(&individuals["values"]);
            runs.extend(number(&self.attempt("runs", &[("/samples/0", json!(values))])["samples"][0]["p"]));
        }
        steady(out, points, &runs)
    }

    /// A one-sided test: fair when the side was chosen before the data were seen.
    fn direction(&self, p: Option<f64>, side: Option<f64>) -> Value {
        let alternative = self.option("alternative");
        let numbers = json!({ "p": p });
        if alternative == "not-equal" || alternative.is_null() {
            return check("direction", "good", "bothWays", numbers);
        }
        let less = alternative == "less";
        let other = side.is_some_and(|side| if less { side > 0.0 } else { side < 0.0 });
        let hangs = p.zip(self.number("alpha")).is_some_and(|(p, alpha)| p < alpha && 2.0 * p >= alpha);
        if other {
            check("direction", "caution", "otherWay", numbers)
        } else if hangs {
            check("direction", "caution", "hangs", numbers)
        } else {
            check("direction", "good", "oneWay", numbers)
        }
    }

    // ---- Capability -------------------------------------------------------------------------

    fn capability(&self) -> Result<Vec<Value>, EngineError> {
        let out = self.call("analysis", &[])?;
        let mut checks = Vec::new();
        if matches!(self.input.command.as_str(), "stat.quality.capability.binomial" | "stat.quality.capability.poisson") {
            let events = number(&out["defectives"]).or_else(|| number(&out["defects"])).unwrap_or(0.0);
            let samples = number(&out["samples"]).unwrap_or(0.0);
            checks.push(amount_of_points(samples, "samples"));
            checks.push(average_count(events, samples));
            let points = numbers(&out["points"]);
            let past = out["limits"].as_array().into_iter().flatten().zip(&points).filter(|(limits, point)| {
                let ends = numbers(limits);
                let (low, high) = (ends.first().copied().flatten(), ends.get(1).copied().flatten());
                point.is_some_and(|x| low.is_some_and(|low| x < low) || high.is_some_and(|high| x > high))
            });
            let (count, all) = (past.count() as f64, points.iter().flatten().count() as f64);
            checks.push(limits_check("stability", count, all));
            return Ok(checks);
        }
        let values = self.input.samples.first().cloned().unwrap_or_default();
        let n = values.len() as f64;
        // 100 values know a capability index within about 15% either way (Bissell, 1990); 25, only
        // within about 30%.
        let subgroups = self.number("subgroups");
        let (verdict, case) = if n < 25.0 {
            ("stop", "valuesHardlyAny")
        } else if n < 100.0 {
            ("caution", "valuesFew")
        } else if subgroups.is_some_and(|k| k < 20.0) {
            ("caution", "valuesFewSubgroups")
        } else {
            ("good", "values")
        };
        checks.push(check("amount", verdict, case, json!({ "n": n, "subgroups": subgroups })));
        // A skewed process sends a steady share past limits drawn for the bell curve, so with
        // another shape only its runs are read.
        let normal = self.input.command == "stat.quality.capability.normal";
        checks.push(if !self.flag("inOrder") {
            check("stability", "none", "noOrder", json!({}))
        } else if normal {
            let (past, points) = outside(only(&self.attempt("chart", &[])));
            limits_check("stability", past, points)
        } else {
            let p = number(&self.attempt("runs", &[("/samples/0", json!(values))])["samples"][0]["p"]);
            let (verdict, case) = match p {
                None => ("none", "tooFew"),
                Some(p) if p < RARE => ("caution", "drift"),
                Some(_) => ("good", "noDrift"),
            };
            check("stability", verdict, case, json!({ "runsP": p }))
        });
        checks.push(if normal {
            let shape = self.attempt("shape", &[("/values", json!(values))]);
            fits(number(&shape["p"]), &shape["bound"], "bell", "notBell")
        } else {
            fits(number(&out["adP"]["value"]), &out["adP"]["bound"], "fits", "misfits")
        });
        checks.push(self.resolution());
        let (lsl, usl, target) = (self.number("lsl"), self.number("usl"), self.number("target"));
        let worst = number(&out["indices"]["Ppk"]).or_else(|| number(&out["ppk"]));
        checks.push(match (lsl, usl) {
            (Some(low), Some(high)) if normal => {
                let middle = target.unwrap_or((low + high) / 2.0);
                let half = f64::min(middle - low, high - middle);
                let off = number(&out["mean"]).map(|mean| (mean - middle).abs() / half);
                // A quarter of the way from the middle to a limit costs a quarter of the capability;
                // from a Ppk of 1.33 on there is room to spare anyway.
                let verdict = match (off, worst) {
                    (None, _) => ("none", "tooFew"),
                    (Some(off), _) if off <= 0.25 => ("good", "centered"),
                    (Some(_), Some(ppk)) if ppk >= 4.0 / 3.0 => ("good", "offWithRoom"),
                    _ => ("caution", "offCenter"),
                };
                check("center", verdict.0, verdict.1, json!({ "off": off, "mean": out["mean"], "middle": middle }))
            }
            (Some(_), Some(_)) => check("center", "good", "bothLimits", json!({})),
            _ => check("center", "good", "oneLimit", json!({})),
        });
        Ok(checks)
    }

    /// The data recorded finely enough, by the chunky-data check's own verdict.
    fn resolution(&self) -> Value {
        let out = self.attempt("resolution", &[]);
        let row = only(&out);
        let limits = row["limits"].as_array().cloned().unwrap_or_default();
        // The worst verdict of the subgroup sizes.
        let rank = |verdict: &Value| ["adequate", "borderline", "chunky", "severe"].iter().position(|known| verdict == known);
        let Some(worst) = limits.iter().filter(|row| rank(&row["verdict"]).is_some()).max_by_key(|row| rank(&row["verdict"])) else {
            return check("resolution", "none", "tooFew", json!({}));
        };
        let (verdict, case) = match rank(&worst["verdict"]) {
            Some(0) => ("good", "fine"),
            Some(1) => ("caution", "borderline"),
            Some(2) => ("caution", "coarse"),
            _ => ("stop", "tooCoarse"),
        };
        check("resolution", verdict, case, json!({ "increment": row["increment"], "steps": worst["values"] }))
    }

    // ---- Control charts ---------------------------------------------------------------------

    fn control_charts(&self) -> Result<Vec<Value>, EngineError> {
        let out = self.call("analysis", &[])?;
        let mut checks = Vec::new();
        match self.input.command.as_str() {
            "stat.control-charts.individuals.i-mr" => {
                let (past, points) = outside(only(&out));
                let values = self.input.samples.first().cloned().unwrap_or_default();
                checks.push(amount_of_points(points, "points"));
                checks.push(limits_check("limits", past, points));
                let shape = self.attempt("shape", &[("/values", json!(values))]);
                checks.push(fits(number(&shape["p"]), &shape["bound"], "bell", "notBell"));
                checks.push(self.resolution());
                checks.push(self.memory(&values));
            }
            "stat.control-charts.subgroups.xbar-r" | "stat.control-charts.subgroups.xbar-s" => {
                let chart = only(&out);
                let (past, points) = outside(chart);
                checks.push(amount_of_points(points, "subgroups"));
                checks.push(limits_check("limits", past, points));
                checks.push(self.subgroups());
                checks.push(self.resolution());
                let means: Vec<f64> = numbers(&chart["panels"]["xbar"]["values"]).into_iter().flatten().collect();
                checks.push(self.memory(&means));
            }
            "stat.control-charts.rare-events.g" => {
                let points = number(&out["points"]).unwrap_or(0.0);
                let past = out["tests"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|test| test["test"] == 1)
                    .map_or(0.0, |test| length(&test["points"]));
                checks.push(amount_of_points(points, "points"));
                checks.push(limits_check("limits", past, points));
            }
            command if command.contains("laney") => {
                let (past, points) = outside_special(&out);
                checks.push(amount_of_points(points, "points"));
                checks.push(limits_check("limits", past, points));
                checks.push(self.average());
            }
            _ => {
                let (past, points) = outside(only(&out));
                checks.push(amount_of_points(points, "points"));
                checks.push(limits_check("limits", past, points));
                checks.push(self.average());
                if self.has("scatter") {
                    // How much further apart the samples lie than chance alone puts them. From k
                    // samples σ_z itself varies by about 0.9/√k (the average moving range's own
                    // scatter), so its caution waits past 2.6 of that, and never comes before 1.5.
                    let sigma = number(&self.attempt("scatter", &[])["sigmaZ"]);
                    let room = 2.6 * 0.91 / points.sqrt();
                    let (verdict, case) = match sigma {
                        None => ("none", "tooFew"),
                        Some(sigma) if sigma > f64::max(1.5, 1.0 + room) => ("caution", "extraScatter"),
                        Some(_) => ("good", "chanceScatter"),
                    };
                    checks.push(check("scatter", verdict, case, json!({ "ratio": sigma })));
                }
            }
        }
        Ok(checks)
    }

    /// The counts' average, from the builder's totals.
    fn average(&self) -> Value {
        average_count(self.number("events").unwrap_or(0.0), self.number("samples").unwrap_or(0.0))
    }

    /// Whether each point remembers the one before: r₁ past 2.58/√n, the 1 in 100 of a series
    /// without memory, and above 0, since only a positive one draws the limits too tight.
    fn memory(&self, values: &[f64]) -> Value {
        let out = self.attempt("memory", &[("/values", json!(values))]);
        let r = number(&out["rows"][0]["r"]);
        let (verdict, case) = match r {
            None => ("none", "tooFew"),
            Some(_) if values.len() < 10 => ("none", "tooFew"),
            Some(r) if r * (values.len() as f64).sqrt() > 2.576 => ("caution", "remembers"),
            Some(_) => ("good", "forgets"),
        };
        check("memory", verdict, case, json!({ "r": r }))
    }

    /// Rational subgroups: the spread from subgroup to subgroup against the one the spread within
    /// them explains. The first is an average moving range's estimate from k subgroups, which
    /// varies by about 0.9/√k, so either caution waits past 2.6 of that.
    fn subgroups(&self) -> Value {
        let out = self.attempt("between", &[]);
        let sizes: Vec<f64> = numbers(&out["sizes"]).into_iter().flatten().filter(|n| *n > 0.0).collect();
        let k = sizes.len() as f64;
        let size = sizes.iter().sum::<f64>() / k;
        let ratio = number(&out["sigmaMeans"]).zip(number(&out["sigmaWithin"])).filter(|(_, within)| *within > 0.0);
        let ratio = ratio.map(|(means, within)| means / (within / size.sqrt()));
        let room = 2.6 * 0.91 / k.sqrt();
        let (verdict, case) = match ratio {
            Some(_) if k < 10.0 => ("none", "tooFew"),
            None => ("none", "tooFew"),
            Some(ratio) if ratio > f64::max(1.5, 1.0 + room) => ("caution", "between"),
            Some(ratio) if ratio < f64::min(0.6, 1.0 - room) => ("caution", "mixed"),
            Some(_) => ("good", "rational"),
        };
        check("subgroups", verdict, case, json!({ "ratio": ratio }))
    }

    // ---- Measurement systems ----------------------------------------------------------------

    fn msa(&self) -> Result<Vec<Value>, EngineError> {
        let mut checks = Vec::new();
        match self.input.command.as_str() {
            "stat.quality.gage.crossed" | "stat.quality.gage.nested" => {
                let run = self.call("run", &[])?;
                let means: Vec<f64> = numbers(&run["partMeans"]).into_iter().flatten().collect();
                let parts = means.len() as f64;
                let operators = numbers(&run["operatorCounts"]).into_iter().flatten().filter(|n| *n > 0.0).count() as f64;
                // The study's own convention, 10 parts by 3 operators by 2 or 3 readings: 5 parts leave
                // the part-to-part spread known only within a factor of about 3.
                let (verdict, case) = if parts < 5.0 {
                    ("stop", "hardlyAnyParts")
                } else if parts < 10.0 {
                    ("caution", "fewParts")
                } else {
                    ("good", "parts")
                };
                checks.push(check("parts", verdict, case, json!({ "parts": parts })));
                let (verdict, case) = if operators >= 3.0 { ("good", "operators") } else { ("caution", "fewOperators") };
                checks.push(check("operators", verdict, case, json!({ "operators": operators })));
                let (least, most) = (self.number("fewest").unwrap_or(0.0), self.number("most").unwrap_or(0.0));
                let (verdict, case) = if most < 2.0 {
                    ("stop", "unrepeated")
                } else if least == most {
                    ("good", "balanced")
                } else {
                    ("stop", "unbalanced")
                };
                checks.push(check("balance", verdict, case, json!({ "fewest": least, "most": most })));
                let tolerance = self.number("tolerance");
                let spread = extremes(means.into_iter()).map(|(low, high)| high - low);
                // Ten parts of a process that just fills three quarters of its tolerance spread over
                // about 40% of it. Less than a fifth is what parts picked alike give, and what a very
                // capable process gives too (one set in two at a Cp of 2.5), which the readings cannot
                // tell apart. With the process's known spread the parts' own no longer counts.
                let share = spread.zip(tolerance).map(|(spread, tolerance)| spread / tolerance);
                let (verdict, case) = match share {
                    _ if self.attempt("study", &[])["historicalUsed"] == true => ("good", "knownSpread"),
                    None => ("none", "noTolerance"),
                    Some(share) if share < 0.2 => ("none", "narrow"),
                    Some(_) => ("good", "covers"),
                };
                checks.push(check("cover", verdict, case, json!({ "spread": spread, "share": share })));
                let limit = number(&run["rUpper"]);
                let ranges: Vec<f64> =
                    run["ranges"].as_array().into_iter().flatten().flat_map(|part| numbers(part).into_iter().flatten()).collect();
                let cells = ranges.len() as f64;
                let past = limit.map(|limit| ranges.iter().filter(|range| **range > limit).count() as f64);
                let (verdict, case) = match past {
                    None => ("none", "tooFew"),
                    // A range is right-skewed: about 1 in 110 pairs passes the limit by luck.
                    Some(past) if past > allowed(cells) => ("caution", "unevenRanges"),
                    Some(_) => ("good", "evenRanges"),
                };
                checks.push(check("ranges", verdict, case, json!({ "outside": past, "cells": cells })));
                checks.push(self.step(tolerance));
            }
            "stat.quality.gage.type-1" => {
                let out = self.call("analysis", &[])?;
                let n = number(&out["n"]).unwrap_or(0.0);
                let (verdict, case) = if n >= 50.0 {
                    ("good", "readings")
                } else if n >= 25.0 {
                    ("caution", "fewReadings")
                } else {
                    ("stop", "hardlyAnyReadings")
                };
                checks.push(check("amount", verdict, case, json!({ "n": n })));
                checks.push(self.order());
                checks.push(self.outliers());
                checks.push(self.step(self.number("tolerance")));
            }
            "stat.quality.gage.linearity-bias" => {
                let out = self.call("analysis", &[])?;
                let levels: Vec<f64> = out["levels"].as_array().into_iter().flatten().filter_map(|level| number(&level["n"])).collect();
                let (masters, least) = (levels.len() as f64, levels.iter().copied().fold(f64::INFINITY, f64::min));
                // The manual's own layout: 5 masters across the range, each read 12 times.
                let (verdict, case) = if masters >= 5.0 {
                    ("good", "masters")
                } else if masters >= 3.0 {
                    ("caution", "fewMasters")
                } else {
                    ("stop", "twoMasters")
                };
                checks.push(check("parts", verdict, case, json!({ "parts": masters })));
                let (verdict, case) = if least >= 10.0 {
                    ("good", "perMaster")
                } else if least >= 3.0 {
                    ("caution", "fewPerMaster")
                } else {
                    ("stop", "hardlyAnyPerMaster")
                };
                checks.push(check("amount", verdict, case, json!({ "n": least })));
            }
            _ => {
                let out = self.call("analysis", &[])?;
                let (samples, appraisers) = (number(&out["samples"]).unwrap_or(0.0), number(&out["appraisers"]).unwrap_or(0.0));
                let trials = number(&out["trials"]).unwrap_or(0.0);
                // With 20 items all agreed on, the 95% interval still starts at 86%; with 10, at 74%.
                let (verdict, case) = if samples >= 20.0 {
                    ("good", "items")
                } else if samples >= 10.0 {
                    ("caution", "fewItems")
                } else {
                    ("stop", "hardlyAnyItems")
                };
                checks.push(check("parts", verdict, case, json!({ "parts": samples })));
                let (verdict, case) = if appraisers >= 2.0 { ("good", "appraisers") } else { ("caution", "oneAppraiser") };
                checks.push(check("operators", verdict, case, json!({ "operators": appraisers })));
                let (verdict, case) = if trials >= 2.0 { ("good", "repeated") } else { ("caution", "once") };
                checks.push(check("balance", verdict, case, json!({ "fewest": trials })));
                // Ninety good items and ten bad ones can be "agreed on" 90% of the time by calling
                // everything good, so the rarest answer needs a tenth of the ratings at least.
                let rarest = self.number("rarest");
                let (verdict, case) = match rarest {
                    None => ("none", "tooFew"),
                    Some(share) if share < 0.1 => ("caution", "oneSidedItems"),
                    Some(_) => ("good", "mixedItems"),
                };
                checks.push(check("cover", verdict, case, json!({ "share": rarest })));
                let (verdict, case) = if self.flag("standard") { ("good", "standard") } else { ("caution", "noStandard") };
                checks.push(check("standard", verdict, case, json!({})));
            }
        }
        Ok(checks)
    }

    /// The instrument's step against what it must tell apart: at most a tenth of the tolerance and
    /// of the spread of all the readings (six standard deviations), the usual rule of ten.
    fn step(&self, tolerance: Option<f64>) -> Value {
        let increment = number(&only(&self.attempt("resolution", &[]))["increment"]);
        let step = self.number("resolution").or(increment);
        let sd = number(&only(&self.attempt("readings", &[]))["StDev"]).filter(|sd| *sd > 0.0);
        // A type 1 study reads one part over and over: its readings' spread is the gauge's own.
        let whole = if self.input.command == "stat.quality.gage.type-1" { None } else { sd.map(|sd| 6.0 * sd) };
        let against = match (whole, tolerance) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let share = step.zip(against).map(|(step, against)| step / against);
        let limit = if self.input.command == "stat.quality.gage.type-1" { 0.05 } else { 0.1 };
        let (verdict, case) = match share {
            None => ("none", "tooFew"),
            // A step of exactly a tenth passes, whatever its last digit.
            Some(share) if share <= limit * (1.0 + 1e-9) => ("good", "fineStep"),
            Some(share) if share <= 2.0 * limit * (1.0 + 1e-9) => ("caution", "coarseStep"),
            Some(_) => ("stop", "tooCoarseStep"),
        };
        check("resolution", verdict, case, json!({ "increment": step, "share": share, "limit": limit }))
    }

    // ---- Regression -------------------------------------------------------------------------

    fn regression(&self) -> Result<Vec<Value>, EngineError> {
        let out = self.call("analysis", &[])?;
        let line = self.input.command == "stat.regression.fitted-line";
        let n = number(&out["n"]).unwrap_or(0.0);
        let rank = if line { length(&out["coefficients"]) } else { number(&out["rank"]).unwrap_or(1.0) };
        let slopes = (rank - 1.0).max(1.0);
        let mut checks = Vec::new();
        let least_squares = line || self.input.command == "stat.regression.fit";
        // Ten rows for each number the model estimates (ten events, for a chance or a count), the
        // usual rule of thumb; with fewer than 3 rows to spare the fit follows whatever it is given.
        if least_squares {
            let spare = n - rank;
            let (verdict, case) = if spare < 3.0 {
                ("stop", "noneToSpare")
            } else if spare < 10.0 || n < 10.0 * slopes {
                ("caution", "fewRows")
            } else {
                ("good", "rows")
            };
            checks.push(check("amount", verdict, case, json!({ "n": n, "coefficients": slopes, "spare": spare })));
        } else {
            let events = number(&out["events"]);
            let events = match (events, number(&out["trials"])) {
                (Some(events), Some(trials)) => events.min(trials - events),
                (events, _) => events.unwrap_or(0.0),
            };
            let each = events / slopes;
            let (verdict, case) = if each < 3.0 {
                ("stop", "hardlyAnyEvents")
            } else if each < 10.0 {
                ("caution", "fewEvents")
            } else {
                ("good", "events")
            };
            checks.push(check("amount", verdict, case, json!({ "events": events, "coefficients": slopes, "each": each })));
        }
        let standardized = numbers(&out["standardized"]);
        if least_squares {
            checks.push(self.curvature(line));
            let df = n - rank;
            let far = furthest(&standardized, df);
            let pull = cook(&standardized, &numbers(&out["leverage"]), rank);
            // Cook's distance of 1: leaving the row out moves the whole fit to the edge of its 50%
            // joint confidence region (Cook and Weisberg, 1982).
            checks.push(match (far, pull) {
                (None, _) => check("unusual", "none", "tooFew", json!({})),
                (Some((i, p)), _) if p < RARE => check("unusual", "caution", "farRow", json!({ "row": i, "p": p })),
                (_, Some((i, distance))) if distance > 1.0 => {
                    check("unusual", "caution", "pullingRow", json!({ "row": i, "distance": distance }))
                }
                (Some((_, p)), pull) => {
                    check("unusual", "good", "noFarRow", json!({ "p": p, "distance": pull.map(|(_, distance)| distance) }))
                }
            });
            checks.push(self.fan(&out));
            checks.push(if self.flag("inOrder") {
                let residuals: Vec<f64> = numbers(&out["residuals"]).into_iter().flatten().collect();
                let r = number(&self.attempt("memory", &[("/values", json!(residuals))])["rows"][0]["r"]);
                let (verdict, case) = match r {
                    Some(_) if residuals.len() < 10 => ("none", "tooFew"),
                    None => ("none", "tooFew"),
                    Some(r) if r.abs() * (residuals.len() as f64).sqrt() > 2.576 => ("caution", "leftoverOrder"),
                    Some(_) => ("good", "noLeftoverOrder"),
                };
                check("order", verdict, case, json!({ "r": r }))
            } else {
                check("order", "none", "noOrder", json!({}))
            });
        } else {
            // A residual of a chance or a count is only roughly normal, so Bonferroni's share is taken
            // of the normal tail.
            let mut far: Option<(usize, f64)> = None;
            let rows = standardized.iter().flatten().count() as f64;
            for (i, r) in standardized.iter().enumerate() {
                let Some(r) = r else { continue };
                let p = (2.0 * rows * ndtr(-r.abs())).min(1.0);
                if far.is_none_or(|(_, least)| p < least) {
                    far = Some((i, p));
                }
            }
            checks.push(match far {
                None => check("unusual", "none", "tooFew", json!({})),
                Some((i, p)) if p < RARE => check("unusual", "caution", "farRow", json!({ "row": i, "p": p })),
                Some((_, p)) => check("unusual", "good", "noFarRow", json!({ "p": p, "distance": Value::Null })),
            });
            // The deviance test of a single 0 or 1 a row says nothing, so there Hosmer and
            // Lemeshow's groups are read.
            let tests = &out["goodness"];
            let single = tests["hosmerLemeshow"].is_object();
            let p = if single { number(&tests["hosmerLemeshow"]["p"]) } else { number(&tests["deviance"]["p"]) };
            let (verdict, case) = match p {
                None => ("none", "tooFew"),
                Some(p) if p < RARE => ("caution", if single { "badFit" } else { "extraScatter" }),
                Some(_) => ("good", "goodFit"),
            };
            checks.push(check("fit", verdict, case, json!({ "p": p })));
        }
        if !line {
            checks.push(self.together(&out));
        }
        let beyond: Vec<bool> =
            out["predictions"].as_array().into_iter().flatten().map(|row| row["beyond"] == true || row["extrapolated"] == true).collect();
        if !beyond.is_empty() {
            let far = beyond.iter().filter(|far| **far).count() as f64;
            let (verdict, case) = if far > 0.0 { ("caution", "beyond") } else { ("good", "within") };
            checks.push(check("beyond", verdict, case, json!({ "outside": far, "points": beyond.len() })));
        }
        Ok(checks)
    }

    /// Whether a bend is left out: the square of each continuous predictor added to the model, its
    /// p-value shared among them.
    fn curvature(&self, line: bool) -> Value {
        if self.flag("curved") {
            return check("curvature", "good", "curved", json!({}));
        }
        if line {
            let p = number(&self.attempt("curvature", &[])["sequential"][1]["p"]);
            let (verdict, case) = match p {
                None => ("none", "tooFew"),
                Some(p) if p < RARE => ("caution", "bend"),
                Some(_) => ("good", "straight"),
            };
            return check("curvature", verdict, case, json!({ "p": p, "predictor": 0 }));
        }
        let fit = self.attempt("curvature", &[]);
        // The squares come last among the fit's terms, one for each predictor in `squares`.
        let first = self.number("firstSquare").unwrap_or(0.0) as usize;
        let squares = numbers(self.option("squares"));
        let mut least: Option<(f64, f64)> = None;
        let mut tested = 0.0;
        for (place, term) in fit["model"].as_array().into_iter().flatten().enumerate() {
            let square = term.as_u64().and_then(|term| (term as usize).checked_sub(first));
            let Some(term) = square.and_then(|square| squares.get(square).copied().flatten()) else { continue };
            let Some(p) = number(&fit["terms"][place]["p"]) else { continue };
            tested += 1.0;
            if least.is_none_or(|(_, found)| p < found) {
                least = Some((term, p));
            }
        }
        match least {
            None => check("curvature", "none", "tooFew", json!({})),
            Some((predictor, p)) => {
                let p = f64::min(p * tested, 1.0);
                let (verdict, case) = if p < RARE { ("caution", "bend") } else { ("good", "straight") };
                check("curvature", verdict, case, json!({ "p": p, "predictor": predictor }))
            }
        }
    }

    /// Whether the scatter grows with the fit: Spearman's correlation of the residuals' sizes with
    /// the fits.
    fn fan(&self, out: &Value) -> Value {
        let pairs: Vec<(f64, f64)> =
            numbers(&out["fits"]).into_iter().zip(numbers(&out["residuals"])).filter_map(|(fit, e)| Some((fit?, e?.abs()))).collect();
        let (fits, sizes): (Vec<f64>, Vec<f64>) = pairs.into_iter().unzip();
        let row = self.attempt("fan", &[("/columns", json!([fits, sizes]))])["pairs"][0].clone();
        let (r, p) = (number(&row["r"]), number(&row["p"]));
        let (verdict, case) = match p {
            Some(_) if fits.len() < 10 => ("none", "tooFew"),
            None => ("none", "tooFew"),
            Some(p) if p < RARE => ("caution", if r.is_some_and(|r| r > 0.0) { "widens" } else { "narrows" }),
            Some(_) => ("good", "level"),
        };
        check("fan", verdict, case, json!({ "r": r, "p": p }))
    }

    /// Continuous predictors that move together, by the variance inflation factors of the model of
    /// each one's own effect: at 5 a coefficient's standard error is 2.2 times what separate
    /// predictors would give, at 10 more than 3 times (the usual two marks).
    fn together(&self, out: &Value) -> Value {
        let predictors = self.number("continuous").unwrap_or(0.0);
        if predictors + self.number("categorical").unwrap_or(0.0) < 2.0 {
            return check("together", "good", "single", json!({}));
        }
        let main = if self.has("main") { self.attempt("main", &[]) } else { out.clone() };
        let mut worst: Option<(f64, f64)> = None;
        for entry in main["coefficients"].as_array().into_iter().flatten() {
            let (Some(term), Some(vif)) = (number(&entry["term"]), number(&entry["vif"])) else { continue };
            if term < predictors && worst.is_none_or(|(_, most)| vif > most * (1.0 + 1e-9)) {
                worst = Some((term, vif));
            }
        }
        let aliased = main["coefficients"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["aliased"] == true)
            .find_map(|entry| number(&entry["term"]).filter(|term| *term < predictors));
        if let Some(term) = aliased {
            return check("together", "stop", "copies", json!({ "predictor": term }));
        }
        let Some((term, vif)) = worst else { return check("together", "none", "tooFew", json!({})) };
        let (verdict, case) = if vif >= 10.0 {
            ("stop", "inseparable")
        } else if vif >= 5.0 {
            ("caution", "overlap")
        } else {
            ("good", "separate")
        };
        check("together", verdict, case, json!({ "vif": vif, "predictor": term }))
    }

    // ---- Designed experiments ---------------------------------------------------------------

    fn doe(&self) -> Result<Vec<Value>, EngineError> {
        let out = self.call("analysis", &[])?;
        let factorial = self.input.command == "stat.doe.factorial.analyze";
        let mut checks = Vec::new();
        let row =
            |kind: &str| out["anova"].as_array().into_iter().flatten().find(|row| row["kind"] == kind).cloned().unwrap_or(Value::Null);
        let n = number(&out["n"]).unwrap_or(0.0);
        let spare = number(&row("error")["df"]).unwrap_or(0.0);
        // The runs beyond the first at each setting, which the analysis of variance names pure error
        // only when it stands beside a lack of fit.
        let pure = self.number("repeats").unwrap_or(0.0);
        // Runs repeated at the same settings are the only honest measure of luck; with fewer than 3
        // runs to spare the error itself is hardly known (t(0.975) on 2 degrees of freedom is 4.3).
        let (verdict, case) = if spare < 1.0 {
            ("caution", "noError")
        } else if pure < 1.0 {
            ("caution", "noRepeats")
        } else if spare < 3.0 {
            ("caution", "thinError")
        } else {
            ("good", "repeats")
        };
        checks.push(check("repeats", verdict, case, json!({ "runs": n, "spare": spare, "repeats": pure })));
        if factorial {
            checks.push(self.power_of_effect(&out, spare));
            let uneven = numbers(self.option("lows")).into_iter().zip(numbers(self.option("highs"))).enumerate();
            let uneven = uneven.filter_map(|(i, (low, high))| Some((i, low?, high?))).find(|(_, low, high)| low != high);
            checks.push(match uneven {
                None => check("balance", "good", "balancedRuns", json!({})),
                Some((factor, low, high)) => {
                    check("balance", "caution", "unbalancedRuns", json!({ "factor": factor, "low": low, "high": high }))
                }
            });
            let botched = number(&out["botched"]).unwrap_or(0.0);
            let (verdict, case) = if botched > 0.0 { ("caution", "missed") } else { ("good", "asPlanned") };
            checks.push(check("settings", verdict, case, json!({ "outside": botched, "points": n })));
        }
        // A main effect sharing its column with a pair's interaction cannot be told from it.
        let left = length(&out["aliased"]);
        let terms = self.option("terms");
        let main = |term: &Value| term.as_u64().is_some_and(|term| length(&terms[term as usize]) == 1.0);
        let pair = |alias: &Value| length(&alias["factors"]) == 2.0;
        let chains = out["aliases"].as_array().into_iter().flatten();
        let shared =
            chains.filter(|chain| main(&chain["term"]) && chain["aliases"].as_array().into_iter().flatten().any(pair)).count() as f64;
        let (verdict, case) = if shared > 0.0 {
            ("caution", "sharedMain")
        } else if left > 0.0 {
            ("caution", "leftOut")
        } else {
            ("good", "apart")
        };
        checks.push(check("aliasing", verdict, case, json!({ "shared": shared, "leftOut": left })));
        let standardized = numbers(&out["standardized"]);
        checks.push(match furthest(&standardized, spare) {
            None => check("unusual", "none", "tooFew", json!({})),
            Some((i, p)) if p < RARE => check("unusual", "caution", "farRow", json!({ "row": i, "p": p })),
            Some((_, p)) => check("unusual", "good", "noFarRow", json!({ "p": p, "distance": Value::Null })),
        });
        let bend = number(&if factorial { row("curvature") } else { row("lackOfFit") }["p"]);
        let (verdict, case) = match bend {
            None => ("none", "noMiddle"),
            Some(p) if p < RARE => ("caution", if factorial { "middleBend" } else { "lackOfFit" }),
            Some(_) => ("good", if factorial { "middleStraight" } else { "modelFits" }),
        };
        checks.push(check("curvature", verdict, case, json!({ "p": bend })));
        Ok(checks)
    }

    /// The chance this design had of seeing the effect that matters, at the spread its own error shows.
    fn power_of_effect(&self, out: &Value, spare: f64) -> Value {
        let (Some(difference), Some(sigma)) = (self.number("difference"), number(&out["s"]).filter(|s| *s > 0.0)) else {
            let case = if self.number("difference").is_some() { "noPower" } else { "noDifference" };
            return check("amount", "none", case, json!({ "difference": self.number("difference") }));
        };
        // The design as one replicate of all its corner points, its terms counted so that the
        // error keeps the degrees of freedom this analysis left it.
        let corners = number(&out["cornerPoints"]).unwrap_or(0.0);
        let binds = [
            ("/corners", json!(corners)),
            ("/terms", json!(corners - 1.0 - spare)),
            ("/sigma", json!(sigma)),
            ("/effects", json!([difference])),
        ];
        let power = if corners - 1.0 - spare >= 1.0 { number(&self.attempt("power", &binds)["rows"][0]["power"]) } else { None };
        let numbers = json!({ "runs": corners, "difference": difference, "power": power });
        match power {
            None => check("amount", "none", "noPower", numbers),
            Some(power) if power >= POWER => check("amount", "good", "effectPower", numbers),
            Some(power) if power >= EVEN_ODDS => check("amount", "caution", "effectWeak", numbers),
            Some(_) => check("amount", "stop", "effectBlind", numbers),
        }
    }

    // ---- Graphs -----------------------------------------------------------------------------

    fn graphs(&self) -> Vec<Value> {
        let sizes: Vec<f64> = self.input.samples.iter().map(|values| values.len() as f64).collect();
        let least = sizes.iter().copied().fold(f64::INFINITY, f64::min);
        let most = sizes.iter().copied().fold(0.0, f64::max);
        let command = self.input.command.as_str();
        // How many values each picture needs before its shape means something: a histogram's bars
        // move about below 30 and are noise below 10; a box needs its quarters filled; a cloud or a
        // line shows a pattern or luck alike below about 10 points.
        let (enough, few) = match command {
            "graph.histogram" => (30.0, 10.0),
            "graph.boxplot" => (10.0, 5.0),
            "graph.individual-value" => (2.0, 1.0),
            "graph.time-series" => (10.0, 3.0),
            _ => (20.0, 5.0),
        };
        let (verdict, case) = if least >= enough {
            ("good", "enoughToDraw")
        } else if least >= few {
            ("caution", "fewToDraw")
        } else {
            ("stop", "tooFewToDraw")
        };
        let mut checks = vec![check("amount", verdict, case, json!({ "n": least, "enough": enough }))];
        checks.push(gaps(self.number("missing").unwrap_or(0.0), self.number("rows").unwrap_or(0.0)));
        // Points drawn on top of each other hide how many there are: more than half repeated, or
        // more than 5,000 on one picture. A histogram and a box draw no points.
        if !matches!(command, "graph.histogram" | "graph.boxplot") {
            let repeated = self.number("repeated").unwrap_or(0.0);
            let (verdict, case) = if most > 5000.0 {
                ("caution", "crowded")
            } else if repeated > 0.5 * most {
                ("caution", "stacked")
            } else {
                ("good", "clear")
            };
            checks.push(check("crowding", verdict, case, json!({ "n": most, "repeated": repeated })));
        }
        checks
    }
}

/// Missing cells: a tenth or more is worth a reason, since what is missing is seldom missing by luck.
fn gaps(missing: f64, rows: f64) -> Value {
    let share = if rows > 0.0 { missing / rows } else { 0.0 };
    let (verdict, case) = if missing == 0.0 {
        ("good", "noGaps")
    } else if share < 0.1 {
        ("good", "someGaps")
    } else {
        ("caution", "manyGaps")
    };
    check("missing", verdict, case, json!({ "missing": missing, "rows": rows, "share": share }))
}

/// The points behind a chart's limits: 20 to 25 is the usual advice, and below 10 the limits move
/// by a third from one set of data to the next.
fn amount_of_points(points: f64, what: &str) -> Value {
    let (verdict, case) = if points >= 20.0 {
        ("good", what.to_owned())
    } else if points >= 10.0 {
        ("caution", format!("{what}Few"))
    } else {
        ("stop", format!("{what}HardlyAny"))
    };
    check("amount", verdict, &case, json!({ "points": points }))
}

/// Counts of 5 a sample on average are where the P, NP, C and U charts' 3-sigma limits begin to
/// hold, since below it the counts' distribution leans hard against 0.
fn average_count(events: f64, samples: f64) -> Value {
    let average = if samples > 0.0 { Some(events / samples) } else { None };
    let (verdict, case) = match average {
        None => ("none", "tooFew"),
        Some(average) if average >= 5.0 => ("good", "counts"),
        Some(_) => ("caution", "smallCounts"),
    };
    check("counts", verdict, case, json!({ "average": average }))
}

/// The points past a chart's limits; none where the chart could not be drawn.
fn limits_check(id: &str, outside: f64, points: f64) -> Value {
    if points == 0.0 {
        return check(id, "none", "tooFew", json!({}));
    }
    check(id, steadiness(outside, points), stable_case(outside, points), json!({ "outside": outside, "points": points }))
}

fn stable_case(outside: f64, points: f64) -> &'static str {
    match steadiness(outside, points) {
        "stop" => "unstable",
        "caution" => "pointsOutside",
        _ if outside > 0.0 => "fewOutside",
        _ => "steady",
    }
}

/// Points past an individuals chart's limits, and too few runs, in rows in time order.
fn steady(outside: f64, points: f64, runs: &[f64]) -> Value {
    if points == 0.0 {
        return check("order", "none", "tooFew", json!({}));
    }
    let p = runs.iter().copied().reduce(f64::min).map(|p| (p * runs.len() as f64).min(1.0));
    let (verdict, case) = if outside > allowed(points) {
        ("caution", "outside")
    } else if p.is_some_and(|p| p < RARE) {
        ("caution", "drift")
    } else {
        ("good", "steady")
    };
    check("order", verdict, case, json!({ "outside": outside, "points": points, "runsP": p }))
}

/// The shape against a distribution's, by its Anderson-Darling p-value.
fn fits(p: Option<f64>, bound: &Value, good: &str, bad: &str) -> Value {
    let (verdict, case) = match p {
        None => ("none", "tooFew"),
        Some(p) if p < RARE || bound == "<" => ("caution", bad),
        Some(_) => ("good", good),
    };
    check("shape", verdict, case, json!({ "p": p }))
}
