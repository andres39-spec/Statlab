//! Components search and variables search (P5), two tools of a dominant-cause search after Keki and
//! Adi Bhote's *World Class Quality* (2nd ed., 2000, the chapters on components search and variables
//! search). Both work on one table of runs, each with its stage, what was swapped and two results:
//!
//! - **Stage 1** (the runs with stage 1): the best unit and the worst unit, each built and measured,
//!   then taken apart and put back together and measured again (components search), or every
//!   suspect at its best level and every suspect at its marginal level, each run several times
//!   (variables search). The first result of a run is the best one's, the second the worst one's.
//!   With m readings of each, D is the gap between the two medians and d the average of the two
//!   ranges, the noise of a rebuild. Stage 1 passes when every best reading beats every worst
//!   reading and D/d is at least 1.25.
//! - **Decision limits**: each median ± t(0.975, ν)·d/d₂*, with d₂* = √(d₂² + d₃²/2) Duncan's
//!   constant for the average of two ranges of m values (the MSA manual's table; 1.81 for m = 3) and
//!   ν = 2(m − 1), Bhote's 4 degrees of freedom for three readings each (t = 2.776).
//! - **Stage 2**: each swap (a component exchanged between the two units, or a variable set to its
//!   other level) gives the best-built result and the worst-built result. Inside both limits the
//!   swap is unimportant; one or both outside, important; a complete reversal (the best-built result
//!   outside its own band, toward the worst and at or past the worst's band, and the worst-built
//!   result likewise past the best's) is a dominant cause. When D is at most twice the half-width
//!   the two bands overlap, and the result says so (`bandsOverlap`). A swap may name several members, joined by +, a comma, a semicolon or &, as when a list
//!   is halved; each member alone takes the verdict of its own swap, or is cleared by a group that
//!   stayed inside its limits.
//! - **Stage 3**, the capping run: the important members swapped together; a complete reversal
//!   confirms that they carry the whole difference.
//! - **The factorial**: with one to four important members, every result is a run of a 2ᵏ factorial
//!   in them (each member from the best unit, +, or the worst, −; the unimportant ones left as they
//!   are; a swap holding a member whose own verdict is unknown, unresolved or only the capping run's
//!   is left out, `leftOut` counting them). When every cell has a result, each effect is (1/2ᵏ⁻¹)·Σ ±ȳ_cell, its standard error
//!   σ̂·√(Σ 1/n_cell)/2ᵏ⁻¹ with σ̂ = d/d₂*, and its t test on ν degrees of freedom.

use serde::Deserialize;
use serde_json::{Value, json};
use statlab_core::constants::range_constants;
use statlab_core::scipy::{t_quantile, t_upper_tail};
use statlab_core::sum::{fsum, np_median, sort_floats};

use crate::EngineError;

/// The most runs a search takes.
pub const MOST_RUNS: usize = 1000;
/// The most readings of each unit in stage 1.
pub const MOST_READINGS: usize = 10;
/// The ratio D/d stage 1 must reach.
pub const RATIO_NEEDED: f64 = 1.25;
/// The most important members a factorial is worked out for.
pub const MOST_FACTORS: usize = 4;

#[derive(Debug, Clone, Deserialize)]
pub struct Run {
    /// 1, 2 or 3; null on a blank row.
    pub stage: Option<f64>,
    /// What was swapped (stage 2 and 3), or a label (stage 1).
    #[serde(default)]
    pub name: Option<String>,
    pub best: Option<f64>,
    pub worst: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SearchInput {
    /// "components" or "variables".
    pub kind: String,
    pub runs: Vec<Run>,
}

fn err(message: &str) -> EngineError {
    EngineError::new(message)
}

fn finite(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { Value::Null }
}

/// The members a swap names: its text split at +, commas, semicolons and &, each trimmed.
pub fn members_of(name: &str) -> Vec<String> {
    name.split(['+', ',', ';', '&']).map(str::trim).filter(|member| !member.is_empty()).map(str::to_owned).collect()
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sort_floats(&mut sorted);
    np_median(&sorted)
}

fn range(values: &[f64]) -> f64 {
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    most - least
}

/// Where a result lies against its own band: inside, toward the other unit, or away from it.
fn place(x: Option<f64>, band: [f64; 2], toward_low: bool) -> &'static str {
    match x {
        None => "missing",
        Some(x) if x >= band[0] && x <= band[1] => "inside",
        Some(x) if (x < band[0]) == toward_low => "toward",
        Some(_) => "away",
    }
}

const SEVERITY: [&str; 4] = ["unknown", "unimportant", "important", "dominant"];

fn severity(verdict: &str) -> usize {
    SEVERITY.iter().position(|v| *v == verdict).unwrap_or(0)
}

pub fn search(input: &SearchInput) -> Result<Value, EngineError> {
    if input.kind != "components" && input.kind != "variables" {
        return Err(err("The search is a components search or a variables search."));
    }
    if input.runs.len() > MOST_RUNS {
        return Err(EngineError::new(format!("A search takes at most {MOST_RUNS} runs.")));
    }
    // Blank rows are skipped; every other row needs its stage.
    let runs: Vec<(usize, &Run)> =
        input.runs.iter().enumerate().filter(|(_, run)| run.stage.is_some() || run.best.is_some() || run.worst.is_some()).collect();
    let mut stage_of = Vec::with_capacity(runs.len());
    for (_, run) in &runs {
        match run.stage {
            Some(s) if s == 1.0 || s == 2.0 || s == 3.0 => stage_of.push(s as u8),
            _ => {
                return Err(err(
                    "Each run's stage must be 1 (the best and worst as built and rebuilt), 2 (a swap) or 3 (the capping run).",
                ));
            }
        }
    }
    if [run_best(&runs), run_worst(&runs)].iter().flatten().any(|v| !v.is_finite()) {
        return Err(err("A result is too large to work with."));
    }

    // Stage 1.
    let first: Vec<&Run> = runs.iter().zip(&stage_of).filter(|(_, s)| **s == 1).map(|((_, run), _)| *run).collect();
    if first.iter().any(|run| run.best.is_none() || run.worst.is_none()) {
        return Err(err("Each stage 1 run needs both results, the best one's and the worst one's."));
    }
    let best: Vec<f64> = first.iter().filter_map(|run| run.best).collect();
    let worst: Vec<f64> = first.iter().filter_map(|run| run.worst).collect();
    let m = best.len();
    if !(2..=MOST_READINGS).contains(&m) {
        return Err(EngineError::new(format!(
            "Stage 1 needs from 2 to {MOST_READINGS} runs, each with the best one's and the worst one's result (usually 3)."
        )));
    }
    let (median_best, median_worst) = (median(&best), median(&worst));
    let (range_best, range_worst) = (range(&best), range(&worst));
    let higher_better = median_best >= median_worst;
    let big_d = (median_best - median_worst).abs();
    let small_d = (range_best + range_worst) / 2.0;
    if !(big_d.is_finite() && small_d.is_finite()) {
        return Err(err("A result is too large to work with."));
    }
    let ratio = if small_d > 0.0 { big_d / small_d } else { f64::INFINITY };
    let separated = if higher_better {
        best.iter().copied().fold(f64::INFINITY, f64::min) > worst.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    } else {
        best.iter().copied().fold(f64::NEG_INFINITY, f64::max) < worst.iter().copied().fold(f64::INFINITY, f64::min)
    };
    let passes = separated && ratio >= RATIO_NEEDED;
    let (d2, d3) = range_constants(m as u32);
    let d2_star = (d2 * d2 + d3 * d3 / 2.0).sqrt();
    let df = 2 * (m - 1);
    let t = t_quantile(0.975, df as f64);
    let sigma = small_d / d2_star;
    let half = t * sigma;
    let best_band = [median_best - half, median_best + half];
    let worst_band = [median_worst - half, median_worst + half];
    // The two bands overlap when D is at most twice the half-width (D/d below about 3.07 for three
    // readings each): a result can then lie inside both, and a reversal is harder to tell from noise.
    let bands_overlap = best_band[0] <= worst_band[1] && worst_band[0] <= best_band[1];

    // The members swapped, in the order they first appear.
    let mut items: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    let mut swaps = Vec::new();
    // Each swap's stage, members and verdict, for the members' verdicts and the factorial.
    let mut swapped: Vec<Swapped> = Vec::new();
    for ((row, run), &stage) in runs.iter().zip(&stage_of) {
        if stage == 1 {
            continue;
        }
        let name = run.name.as_deref().map(str::trim).unwrap_or("");
        let names = members_of(name);
        if names.is_empty() {
            return Err(err("Each swap (stage 2 or 3) needs the name of what was swapped."));
        }
        let mut members = Vec::new();
        for member in names {
            let key = member.to_lowercase();
            let index = match keys.iter().position(|k| *k == key) {
                Some(index) => index,
                None => {
                    keys.push(key);
                    items.push(member);
                    items.len() - 1
                }
            };
            if !members.contains(&index) {
                members.push(index);
            }
        }
        // Higher is better: the best-built result moves toward the worst by falling.
        let best_place = place(run.best, best_band, higher_better);
        let worst_place = place(run.worst, worst_band, !higher_better);
        let best_reversed = run.best.map(|x| if higher_better { x <= worst_band[1] } else { x >= worst_band[0] });
        let worst_reversed = run.worst.map(|x| if higher_better { x >= best_band[0] } else { x <= best_band[1] });
        // Inside both bands first: where the bands overlap, a result inside its own band may also lie
        // inside the other's, which is no reversal. A reversal needs each result outside its own band,
        // toward the other unit, and at or past the other unit's band.
        let verdict = match (best_place, worst_place) {
            ("missing", _) | (_, "missing") => "unknown",
            ("inside", "inside") => "unimportant",
            ("toward", "toward") if best_reversed == Some(true) && worst_reversed == Some(true) => "dominant",
            _ => "important",
        };
        swaps.push(json!({
            "row": row,
            "stage": stage,
            "name": name,
            "members": members,
            "best": run.best,
            "worst": run.worst,
            "bestPlace": best_place,
            "worstPlace": worst_place,
            "verdict": verdict,
        }));
        swapped.push((stage, members, verdict, run.best, run.worst));
    }
    if items.len() > 100 {
        return Err(err("A search takes at most 100 different things swapped."));
    }

    // Each member's verdict: its own swap's (the most severe, if it was swapped alone more than
    // once), else cleared by a group that stayed inside its limits or that a smaller swap without it
    // reproduced, else unknown (its own swap lacks a result), unresolved (only in groups) or only
    // in the capping run.
    let item_verdicts: Vec<&str> = (0..items.len())
        .map(|i| {
            let alone = swapped
                .iter()
                .filter(|(stage, members, ..)| *stage == 2 && members.len() == 1 && members[0] == i)
                .map(|(_, _, verdict, ..)| *verdict)
                .max_by_key(|verdict| severity(verdict));
            match alone {
                Some(verdict) if verdict != "unknown" => verdict,
                _ if swapped
                    .iter()
                    .any(|(stage, members, verdict, ..)| *stage == 2 && members.contains(&i) && *verdict == "unimportant") =>
                {
                    "cleared"
                }
                _ if swapped.iter().any(|group| swapped.iter().any(|sub| reproduced(i, group, sub, half))) => "cleared",
                Some(_) => "unknown",
                _ if swapped.iter().any(|(stage, members, ..)| *stage == 2 && members.contains(&i)) => "unresolved",
                _ => "capping",
            }
        })
        .collect();
    let important: Vec<usize> = (0..items.len()).filter(|&i| matches!(item_verdicts[i], "important" | "dominant")).collect();
    let dominant: Vec<usize> = (0..items.len()).filter(|&i| item_verdicts[i] == "dominant").collect();

    // The factorial takes only the swaps whose every member has a verdict of its own: a member whose
    // swap lacks a result, that was only swapped in groups, or only in the capping run might matter,
    // and its swaps would otherwise count as if it did not.
    let (used, left_out): (Vec<Swapped>, Vec<Swapped>) = swapped
        .into_iter()
        .partition(|(_, members, ..)| members.iter().all(|&i| !matches!(item_verdicts[i], "unknown" | "unresolved" | "capping")));
    let factorial = factorial(&important, &best, &worst, &used, left_out.len(), sigma, df);
    Ok(json!({
        "kind": input.kind,
        "readings": m,
        "best": best,
        "worst": worst,
        "medianBest": median_best,
        "medianWorst": median_worst,
        "rangeBest": range_best,
        "rangeWorst": range_worst,
        "higherBetter": higher_better,
        "bigD": big_d,
        "smallD": small_d,
        "ratio": finite(ratio),
        "ratioNeeded": RATIO_NEEDED,
        "separated": separated,
        "passes": passes,
        "d2": d2_star,
        "df": df,
        "t": t,
        "sigma": sigma,
        "halfWidth": half,
        "bestLimits": best_band,
        "worstLimits": worst_band,
        "bandsOverlap": bands_overlap,
        "swaps": swaps,
        "items": items,
        "itemVerdicts": item_verdicts,
        "important": important,
        "dominant": dominant,
        "factorial": factorial,
    }))
}

/// Whether a member of a group is cleared by a smaller swap inside the group, without it, that gives
/// both of the group's results within the decision limits' half-width.
fn reproduced(i: usize, group: &Swapped, sub: &Swapped, half: f64) -> bool {
    let (gs, gm, _, gb, gw) = group;
    let (ss, sm, _, sb, sw) = sub;
    *gs == 2
        && *ss == 2
        && gm.contains(&i)
        && !sm.contains(&i)
        && sm.len() < gm.len()
        && sm.iter().all(|member| gm.contains(member))
        && match (gb, gw, sb, sw) {
            (Some(gb), Some(gw), Some(sb), Some(sw)) => (sb - gb).abs() <= half && (sw - gw).abs() <= half,
            _ => false,
        }
}

/// A swap's stage, members, verdict and two results.
type Swapped = (u8, Vec<usize>, &'static str, Option<f64>, Option<f64>);

fn run_best(runs: &[(usize, &Run)]) -> Vec<f64> {
    runs.iter().filter_map(|(_, run)| run.best).collect()
}

fn run_worst(runs: &[(usize, &Run)]) -> Vec<f64> {
    runs.iter().filter_map(|(_, run)| run.worst).collect()
}

/// The 2ᵏ factorial in the important members, from every result: each cell's results and mean, and,
/// when every cell has one, each effect with its standard error from stage 1's noise.
fn factorial(important: &[usize], best: &[f64], worst: &[f64], swapped: &[Swapped], left_out: usize, sigma: f64, df: usize) -> Value {
    let k = important.len();
    if k == 0 {
        return Value::Null;
    }
    if k > MOST_FACTORS {
        return json!({ "factors": important, "tooMany": true, "leftOut": left_out });
    }
    let cells = 1usize << k;
    // A cell's index: bit j set when the j-th factor comes from the best unit (or level).
    let mut results: Vec<Vec<f64>> = vec![Vec::new(); cells];
    results[cells - 1].extend_from_slice(best);
    results[0].extend_from_slice(worst);
    for (_, members, _, b, w) in swapped {
        let mut cell = 0;
        for (j, factor) in important.iter().enumerate() {
            if members.contains(factor) {
                cell |= 1 << j;
            }
        }
        // The best-built unit takes the worst one's members, and the worst-built the best one's.
        if let Some(b) = b {
            results[(cells - 1) & !cell].push(*b);
        }
        if let Some(w) = w {
            results[cell].push(*w);
        }
    }
    let means: Vec<Option<f64>> = results.iter().map(|r| (!r.is_empty()).then(|| fsum(r.iter().copied()) / r.len() as f64)).collect();
    let complete = means.iter().all(Option::is_some);
    let cell_rows: Vec<Value> = (0..cells)
        .map(|c| {
            json!({
                "levels": (0..k).map(|j| c >> j & 1 == 1).collect::<Vec<_>>(),
                "n": results[c].len(),
                "mean": means[c],
            })
        })
        .collect();
    let mut effects = Vec::new();
    if complete {
        let scale = (1usize << (k - 1)) as f64;
        let spread = fsum(results.iter().map(|r| 1.0 / r.len() as f64)).sqrt();
        for term in 1..cells {
            let total = fsum((0..cells).map(|c| {
                let sign = if (term & !c).count_ones() % 2 == 0 { 1.0 } else { -1.0 };
                sign * means[c].unwrap_or(f64::NAN)
            }));
            let effect = total / scale;
            let se = sigma * spread / scale;
            let (t, p) = if se > 0.0 && se.is_finite() {
                let t = effect / se;
                (finite(t), finite(2.0 * t_upper_tail(t.abs(), df as f64)))
            } else {
                (Value::Null, Value::Null)
            };
            effects.push(json!({
                "term": (0..k).filter(|j| term >> j & 1 == 1).collect::<Vec<_>>(),
                "effect": effect,
                "se": se,
                "t": t,
                "p": p,
            }));
        }
    }
    json!({
        "factors": important,
        "tooMany": false,
        "complete": complete,
        "cells": cell_rows,
        "missing": means.iter().filter(|m| m.is_none()).count(),
        "leftOut": left_out,
        "effects": effects,
    })
}
