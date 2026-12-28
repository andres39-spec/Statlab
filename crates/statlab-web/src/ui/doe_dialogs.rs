//! Stat › DOE › Factorial design › Create 2-level factorial design and Stat › DOE › Screening
//! design › Create Plackett-Burman design: the design's runs written into new columns, with the
//! standard order, the run order, the center points and the blocks, each factor in its own units.
//! Stat › DOE › Factorial design › Create general full factorial design: every combination of
//! each factor's levels, replicated, in one block or one per replicate, written the same way.
//! And Stat › DOE › Factorial design › Analyze factorial design: the response, the factors, the
//! blocks, the terms' highest order, the curvature test, the significance level and the residuals.
//! Stat › DOE › Response surface design › Create response surface design and Analyze response
//! surface design.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_core::random::{MAX_SEED, is_seed};
use statlab_data::doe_design::{
    DesignColumnNames, FactorLevels, Layout, MOST_CENTER_POINTS, MOST_DESIGN_RUNS, MOST_FACTORIAL_FACTORS, MOST_GENERAL_FACTORS,
    MOST_GENERAL_LEVELS, MOST_PB_FACTORS, MOST_REPLICATES, PB_RUNS, TwoLevel, add_design_worksheet, block_choices, effect_name,
    factor_letters, factorial_runs, factorial_splits, general_runs, plackett_burman_runs,
};
use statlab_data::doe_surface::{
    Alpha, BOX_BEHNKEN_FACTORS, COMPOSITE_FACTORS, Composite, PointType, SurfaceColumnNames, SurfaceProblem, SurfaceRun,
    add_surface_worksheet, box_behnken_centers, box_behnken_runs, composite_block_choices, composite_centers, composite_cubes,
    composite_runs,
};
use statlab_data::format::column_label;
use statlab_data::js::trim;
use statlab_data::parse::parse_number;
use statlab_data::worksheet::{Value, used_column_count};
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};
use statlab_report::scripts::factorial::MOST_FACTORS;

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::calc_tools::{count_all, fill_all, new_seed, same};
use super::gage_dialogs::{number_box, number_reader, required};
use super::remember::interned;
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, marked, pick, radios, text_box};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Factorial,
    PlackettBurman,
}

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

pub(crate) fn factorial(tool: Tool) -> Form {
    design(tool, Kind::Factorial)
}

pub(crate) fn plackett_burman(tool: Tool) -> Form {
    design(tool, Kind::PlackettBurman)
}

/// A resolution as a Roman numeral.
pub(crate) fn roman(n: usize) -> String {
    const NUMERALS: [(usize, &str); 9] =
        [(100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut left = n;
    let mut out = String::new();
    for (value, numeral) in NUMERALS {
        while left >= value {
            out.push_str(numeral);
            left -= value;
        }
    }
    out
}

/// The run counts a design of k factors can have.
fn run_options(kind: Kind, k: usize) -> Vec<usize> {
    match kind {
        Kind::Factorial => TwoLevel::run_choices(k),
        Kind::PlackettBurman => PB_RUNS.iter().copied().filter(|&runs| runs > k).collect(),
    }
}

/// The run count offered first: for a factorial, the fewest runs of resolution IV or more (main
/// effects free of two-factor interactions) up to 128 runs, else the fewest; for Plackett-Burman,
/// the fewest.
fn default_runs(kind: Kind, k: usize) -> usize {
    let options = run_options(kind, k);
    let good = |&&runs: &&usize| {
        kind == Kind::Factorial
            && runs <= 128
            && TwoLevel::of(k, runs).is_some_and(|design| design.resolution().is_none_or(|resolution| resolution >= 4))
    };
    options.iter().find(good).or_else(|| options.first()).copied().unwrap_or(0)
}

/// The blocks in words, in a language.
pub(crate) fn blocks_in(blocks: usize, lang: Lang) -> String {
    if blocks == 1 { dl::doeOneBlock.get(lang).to_owned() } else { translate(&dl::doeBlocksCount, lang, &[("count", &blocks.to_string())]) }
}

/// What the dialog builds: the design, its layout and its factors.
#[derive(Clone, PartialEq)]
struct Spec {
    k: usize,
    runs: usize,
    layout: Layout,
    factors: Vec<(String, FactorLevels)>,
}

fn design(tool: Tool, kind: Kind) -> Form {
    let regional = tool.regional;
    let most = match kind {
        Kind::Factorial => MOST_FACTORIAL_FACTORS,
        Kind::PlackettBurman => MOST_PB_FACTORS,
    };
    let first_k = if kind == Kind::Factorial { 3 } else { 7 };
    let factors_text = tool.start("factors", first_k.to_string());
    let replicates_text = tool.start("replicates", "1".to_owned());
    let center_text = tool.start("centers", "0".to_owned());
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let runs = tool.start("runs", default_runs(kind, first_k));
    let blocks = tool.start("blocks", 1usize);
    // A row for every factor the design can have, so that what is typed survives fewer factors.
    let rows: Vec<(RwSignal<String>, RwSignal<String>, RwSignal<String>)> = factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("low.{j}"), "-1".to_owned()),
                tool.start(format!("high.{j}"), "1".to_owned()),
            )
        })
        .collect();
    let whole = move |text: RwSignal<String>, low: usize, high: usize| {
        Memo::new(move |_| {
            text.with(|text| parse_number(trim(text), regional.decimal))
                .filter(|value| value.fract() == 0.0 && *value >= low as f64 && *value <= high as f64)
                .map(|value| value as usize)
        })
    };
    let k = whole(factors_text, 2, most);
    let replicates = whole(replicates_text, 1, MOST_REPLICATES);
    let center = whole(center_text, 0, MOST_CENTER_POINTS);
    let options = Memo::new(move |_| k.get().map(|k| run_options(kind, k)).unwrap_or_default());
    // A new number of factors offers its own first choice of runs.
    Effect::new(move |previous: Option<Option<usize>>| {
        let now = k.get();
        if previous.is_some_and(|previous| previous != now)
            && let Some(k) = now
        {
            runs.set(default_runs(kind, k));
        }
        now
    });
    let two_level = Memo::new(move |_| match kind {
        Kind::Factorial => TwoLevel::of(k.get()?, runs.get()),
        Kind::PlackettBurman => None,
    });
    let splits = Memo::new(move |_| two_level.with(|design| design.as_ref().map(factorial_splits).unwrap_or_default()));
    let block_options = Memo::new(move |_| block_choices(replicates.get().unwrap_or(1), &splits.get()));
    Effect::new(move |_| {
        if !block_options.with(|options| options.contains(&blocks.get_untracked())) {
            blocks.set(1);
        }
    });
    // Each factor's name and levels, or the first factor (from 1) whose are not usable.
    let levels = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Vec<(String, FactorLevels)>, usize> {
            let k = k.get().unwrap_or(0);
            let mut factors: Vec<(String, FactorLevels)> = Vec::with_capacity(k);
            for (j, (name, low, high)) in rows.iter().take(k).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                let (low, high) = (low.with(|low| trim(low).to_owned()), high.with(|high| trim(high).to_owned()));
                let number = |text: &str| parse_number(text, regional.decimal).filter(|value| value.is_finite());
                let levels = match (number(&low), number(&high)) {
                    (Some(low), Some(high)) if low != high => Some(FactorLevels::Numeric { low, high }),
                    (Some(_), Some(_)) => None,
                    _ => (!low.is_empty() && !high.is_empty() && low != high).then_some(FactorLevels::Text { low, high }),
                };
                match levels {
                    Some(levels) if !name.is_empty() && factors.iter().all(|(other, _)| *other != name) => factors.push((name, levels)),
                    _ => return Err(j + 1),
                }
            }
            Ok(factors)
        })
    };
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(trim(text), regional.decimal)).filter(|seed| is_seed(*seed)));
    // The runs in all: the corner runs of every replicate and the center points of every block.
    let counts = Memo::new(move |_| {
        let (runs, replicates, center, blocks) = (runs.get(), replicates.get()?, center.get()?, blocks.get());
        let corners = runs.checked_mul(replicates)?;
        let centers = center.checked_mul(blocks)?;
        Some((corners, centers, corners.checked_add(centers)?))
    });
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        if k.get().is_none() {
            return Some(say(dl::doeFactorsInvalid, &[("max", &most.to_string())]));
        }
        if replicates.get().is_none() {
            return Some(say(dl::doeReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]));
        }
        if center.get().is_none() {
            return Some(say(dl::doeCenterInvalid, &[("max", &MOST_CENTER_POINTS.to_string())]));
        }
        let factors = match levels.get() {
            Ok(factors) => factors,
            Err(n) => return Some(say(dl::doeLevelsInvalid, &[("n", &n.to_string())])),
        };
        if center.get().unwrap_or(0) > 0
            && let Some(n) = factors.iter().position(|(_, levels)| matches!(levels, FactorLevels::Text { .. }))
        {
            return Some(say(dl::doeCenterText, &[("n", &(n + 1).to_string())]));
        }
        if counts.get().is_none_or(|(_, _, total)| total > MOST_DESIGN_RUNS) {
            return Some(say(dl::doeTooManyRuns, &[("max", &count_in(MOST_DESIGN_RUNS, lang))]));
        }
        if randomize.get() && seed.get().is_none() {
            return Some(say(ui::randomSeedInvalid, &[("max", &(MAX_SEED as u64).to_string())]));
        }
        None
    });
    let ready = Memo::new(move |_| {
        if problem.with(Option::is_some) {
            return None;
        }
        let layout = Layout {
            replicates: replicates.get()?,
            blocks: blocks.get(),
            center_points: center.get()?,
            randomize: randomize.get(),
            seed: if randomize.get() { seed.get()? as u32 } else { 0 },
        };
        Some(Spec { k: k.get()?, runs: runs.get(), layout, factors: levels.get().ok()? })
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some(Spec { k, runs, layout, factors }) = ready.get_untracked() else { return };
            let built = match kind {
                Kind::Factorial => TwoLevel::of(k, runs).ok_or(()).and_then(|design| factorial_runs(&design, &layout).map_err(|_| ())),
                Kind::PlackettBurman => plackett_burman_runs(runs, k, &layout).map_err(|_| ()),
            };
            let Ok(design_runs) = built else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let order = LANGS.map(|lang| {
                if layout.randomize {
                    translate(&dl::doeLogRandom, lang, &[("seed", &layout.seed.to_string())])
                } else {
                    dl::doeLogStandard.get(lang).to_owned()
                }
            });
            let log = fill_all(
                if kind == Kind::Factorial { dl::doeLogFactorial } else { dl::doeLogPb },
                &[
                    ("factors", count_all(k as f64)),
                    ("runs", count_all(design_runs.len() as f64)),
                    ("blocks", LANGS.map(|lang| blocks_in(layout.blocks, lang))),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 3 + k, None))),
                    ("order", order),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let names = DesignColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        center: dl::doeColumnCenter.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                    };
                    add_design_worksheet(worksheet, &design_runs, &factors, &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let number_field = move |label: Localized, text: RwSignal<String>, value: Memo<Option<usize>>, hint: Option<Localized>| {
                let bad = Signal::derive(move || value.with(Option::is_none));
                let shown = move || hint.map(|hint| tool.t(hint)().to_owned());
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("numeric"))
            };
            let factors_hint = move || Some(tool.say(dl::doeFactorsHint, &[("max", &most.to_string())]));
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let run_choices = move || {
                let lang = tool.lang.get();
                let k = k.get().unwrap_or(0);
                options
                    .get()
                    .into_iter()
                    .map(|runs| {
                        let count = count_in(runs, lang);
                        let label = match (kind, TwoLevel::of(k, runs)) {
                            (Kind::Factorial, Some(design)) if design.p() > 0 => translate(
                                &dl::doeRunsFraction,
                                lang,
                                &[
                                    ("runs", &count),
                                    ("fraction", &(1usize << design.p()).to_string()),
                                    ("resolution", &design.resolution().map(roman).unwrap_or_default()),
                                ],
                            ),
                            (Kind::Factorial, _) => translate(&dl::doeRunsFull, lang, &[("runs", &count)]),
                            (Kind::PlackettBurman, _) => translate(&dl::doeRunsPb, lang, &[("runs", &count)]),
                        };
                        (runs, label)
                    })
                    .collect::<Vec<_>>()
            };
            let runs_hint = move || Some(tool.t(if kind == Kind::Factorial { dl::doeRunsHint } else { dl::doeRunsPbHint })().to_owned());
            let block_choices_shown = move || {
                let lang = tool.lang.get();
                block_options.get().into_iter().map(|blocks| (blocks, blocks_in(blocks, lang))).collect::<Vec<_>>()
            };
            let bad_row = Memo::new(move |_| levels.with(|levels| levels.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, low, high) = rows[j];
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    let label = move |text: Localized| {
                        let n = n.clone();
                        move || tool.say(text, &[("n", &n)])
                    };
                    view! {
                        <div class="tool__row">
                            {text_box(tool, label(dl::doeNameN), name, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::doeLowN), low, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::doeHighN), high, || None, bad, marked(false, bad), None)}
                        </div>
                    }
                }
            };
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let preview =
                move || problem.get().unwrap_or_else(|| summary(tool, kind, two_level.get(), counts.get(), blocks.get(), replicates.get()));
            view! {
                {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                {pick(tool, words(tool, dl::doeRuns), run_choices, runs, runs_hint)}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{tool.t(dl::doeFactorTableHint)}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {number_field(dl::doeReplicates, replicates_text, replicates, None)}
                {number_field(dl::doeCenterPoints, center_text, center, Some(dl::doeCenterPointsHint))}
                {pick(tool, words(tool, dl::doeBlocks), block_choices_shown, blocks, move || Some(tool.t(dl::doeBlocksHint)().to_owned()))}
                {check(tool, dl::doeRandomize, randomize)}
                {text_box(tool, words(tool, ui::randomSeed), seed_text, move || Some(tool.t(ui::randomSeedHint)().to_owned()), seed_bad, marked(false, seed_bad), Some("numeric"))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

/// The optional field of planned levels, flagged when it cannot be read.
pub(crate) fn levels_field(tool: Tool, text: RwSignal<String>, levels: Memo<Option<serde_json::Value>>) -> AnyView {
    let bad = Signal::derive(move || levels.with(Option::is_none));
    let shown = move || Some(tool.t(if levels.with(Option::is_none) { dl::facLevelsInvalid } else { dl::facLevelsHint })().to_owned());
    text_box(tool, words(tool, dl::facLevels), text, shown, bad, marked(false, bad), None)
}

/// The highest order of the terms as the dialog's choices name it: every order (`15`) from as many as
/// the factors up, and a number the choices lack as it is.
pub(crate) fn order_word(saved: &serde_json::Value) -> Option<&'static str> {
    let order = saved.get("order")?.as_u64()?;
    let factors =
        saved.get("factors").map_or(0, |factors| factors.as_array().map_or(factors.as_u64().unwrap_or(0), |list| list.len() as u64));
    Some(if order > 3 && order >= factors { "15" } else { interned(&order.to_string()) })
}

/// Planned levels as the box that `planned_levels` reads holds them.
pub(crate) fn levels_text(tool: Tool, saved: &serde_json::Value) -> Option<String> {
    let entries: Option<Vec<String>> = saved
        .get("levels")?
        .as_array()?
        .iter()
        .map(|entry| match entry.as_array() {
            Some(pair) => Some(pair.iter().map(|level| Some(tool.number_words(level.as_f64()?))).collect::<Option<Vec<_>>>()?.join(" ")),
            None => Some(String::new()),
        })
        .collect();
    Some(entries?.join("; "))
}

/// The planned levels typed for the factors chosen: an entry for each factor in order, with
/// semicolons between them, each empty (its levels from the data) or its low and high level with a
/// space between; `Some(null)` when nothing is typed, `None` when the text cannot be read.
pub(crate) fn planned_levels(text: &str, factors: usize, decimal: statlab_data::regional::Decimal) -> Option<serde_json::Value> {
    if trim(text).is_empty() {
        return Some(serde_json::Value::Null);
    }
    let entries: Vec<&str> = text.split(';').collect();
    if entries.len() > factors {
        return None;
    }
    let mut levels: Vec<serde_json::Value> = Vec::with_capacity(factors);
    for entry in entries {
        let parts: Vec<&str> = trim(entry).split_whitespace().collect();
        match parts[..] {
            [] => levels.push(serde_json::Value::Null),
            [low, high] => {
                let low = parse_number(low, decimal).filter(|x| x.is_finite())?;
                let high = parse_number(high, decimal).filter(|x| x.is_finite())?;
                if low >= high {
                    return None;
                }
                levels.push(json!([low, high]));
            }
            _ => return None,
        }
    }
    levels.resize(factors, serde_json::Value::Null);
    Some(serde_json::Value::Array(levels))
}

/// A factor's levels typed with semicolons between them: all numbers, or else all texts as typed;
/// `None` unless there are 2 to `MOST_GENERAL_LEVELS` of them, all different.
pub(crate) fn listed_levels(text: &str, decimal: statlab_data::regional::Decimal) -> Option<FactorLevels> {
    let parts: Vec<String> = text.split(';').map(|part| trim(part).to_owned()).filter(|part| !part.is_empty()).collect();
    if !(2..=MOST_GENERAL_LEVELS).contains(&parts.len()) {
        return None;
    }
    let numbers: Option<Vec<f64>> = parts.iter().map(|part| parse_number(part, decimal).filter(|x| x.is_finite())).collect();
    let values: Vec<Value> = match numbers {
        Some(numbers) => {
            if numbers.iter().enumerate().any(|(i, x)| numbers[..i].contains(x)) {
                return None;
            }
            numbers.into_iter().map(Value::Number).collect()
        }
        None => {
            if parts.iter().enumerate().any(|(i, part)| parts[..i].contains(part)) {
                return None;
            }
            parts.into_iter().map(Value::Text).collect()
        }
    };
    Some(FactorLevels::Listed(values))
}

/// Stat › DOE › Factorial design › Create general full factorial design.
pub(crate) fn general(tool: Tool) -> Form {
    let regional = tool.regional;
    let factors_text = tool.start("factors", "2".to_owned());
    let replicates_text = tool.start("replicates", "1".to_owned());
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let blocks = tool.start("blocks", 1usize);
    let rows: Vec<(RwSignal<String>, RwSignal<String>)> = factor_letters(MOST_GENERAL_FACTORS)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (tool.start(format!("name.{j}"), letter), tool.start(format!("levels.{j}"), if j == 0 { "1; 2; 3" } else { "1; 2" }.to_owned()))
        })
        .collect();
    let whole = move |text: RwSignal<String>, low: usize, high: usize| {
        Memo::new(move |_| {
            text.with(|text| parse_number(trim(text), regional.decimal))
                .filter(|value| value.fract() == 0.0 && *value >= low as f64 && *value <= high as f64)
                .map(|value| value as usize)
        })
    };
    let k = whole(factors_text, 2, MOST_GENERAL_FACTORS);
    let replicates = whole(replicates_text, 1, MOST_REPLICATES);
    let block_options = Memo::new(move |_| block_choices(replicates.get().unwrap_or(1), &[]));
    Effect::new(move |_| {
        if !block_options.with(|options| options.contains(&blocks.get_untracked())) {
            blocks.set(1);
        }
    });
    let levels = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Vec<(String, FactorLevels)>, usize> {
            let mut factors: Vec<(String, FactorLevels)> = Vec::new();
            for (j, (name, text)) in rows.iter().take(k.get().unwrap_or(0)).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                match text.with(|text| listed_levels(text, regional.decimal)) {
                    Some(levels) if !name.is_empty() && factors.iter().all(|(other, _)| *other != name) => factors.push((name, levels)),
                    _ => return Err(j + 1),
                }
            }
            Ok(factors)
        })
    };
    let counts = Memo::new(move |_| -> Option<Vec<usize>> {
        let factors = levels.get().ok()?;
        Some(factors.iter().map(|(_, levels)| if let FactorLevels::Listed(values) = levels { values.len() } else { 2 }).collect())
    });
    // The runs in all, if no more than the most a design may write.
    let total = Memo::new(move |_| {
        let combinations = counts.get()?.iter().try_fold(1usize, |product, &n| product.checked_mul(n))?;
        combinations.checked_mul(replicates.get()?).filter(|&total| total <= MOST_DESIGN_RUNS)
    });
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(trim(text), regional.decimal)).filter(|seed| is_seed(*seed)));
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        if k.get().is_none() {
            return Some(say(dl::doeFactorsInvalid, &[("max", &MOST_GENERAL_FACTORS.to_string())]));
        }
        if replicates.get().is_none() {
            return Some(say(dl::doeReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]));
        }
        if let Err(n) = levels.get() {
            return Some(say(dl::genLevelsInvalid, &[("n", &n.to_string()), ("max", &MOST_GENERAL_LEVELS.to_string())]));
        }
        if total.get().is_none() {
            return Some(say(dl::doeTooManyRuns, &[("max", &count_in(MOST_DESIGN_RUNS, lang))]));
        }
        if randomize.get() && seed.get().is_none() {
            return Some(say(ui::randomSeedInvalid, &[("max", &(MAX_SEED as u64).to_string())]));
        }
        None
    });
    let ready = Memo::new(move |_| {
        if problem.with(Option::is_some) {
            return None;
        }
        let layout = Layout {
            replicates: replicates.get()?,
            blocks: blocks.get(),
            center_points: 0,
            randomize: randomize.get(),
            seed: if randomize.get() { seed.get()? as u32 } else { 0 },
        };
        Some((counts.get()?, layout, levels.get().ok()?))
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some((counts, layout, factors)) = ready.get_untracked() else { return };
            let Ok(design_runs) = general_runs(&counts, &layout) else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let k = factors.len();
            let order = LANGS.map(|lang| {
                if layout.randomize {
                    translate(&dl::doeLogRandom, lang, &[("seed", &layout.seed.to_string())])
                } else {
                    dl::doeLogStandard.get(lang).to_owned()
                }
            });
            let log = fill_all(
                dl::genLog,
                &[
                    ("factors", count_all(k as f64)),
                    ("runs", count_all(design_runs.len() as f64)),
                    ("blocks", LANGS.map(|lang| blocks_in(layout.blocks, lang))),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 3 + k, None))),
                    ("order", order),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let names = DesignColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        center: dl::doeColumnCenter.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                    };
                    add_design_worksheet(worksheet, &design_runs, &factors, &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let factors_hint = move || Some(tool.say(dl::doeFactorsHint, &[("max", &MOST_GENERAL_FACTORS.to_string())]));
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let replicates_bad = Signal::derive(move || replicates.with(Option::is_none));
            let block_choices_shown = move || {
                let lang = tool.lang.get();
                block_options.get().into_iter().map(|blocks| (blocks, blocks_in(blocks, lang))).collect::<Vec<_>>()
            };
            let bad_row = Memo::new(move |_| levels.with(|levels| levels.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, text) = rows[j];
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    let label = move |text: Localized| {
                        let n = n.clone();
                        move || tool.say(text, &[("n", &n)])
                    };
                    view! {
                        <div class="tool__row">
                            {text_box(tool, label(dl::doeNameN), name, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::genLevelsN), text, || None, bad, marked(false, bad), None)}
                        </div>
                    }
                }
            };
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let preview = move || {
                problem.get().unwrap_or_else(|| {
                    let lang = tool.lang.get();
                    let levels = counts.get().unwrap_or_default().iter().map(usize::to_string).collect::<Vec<_>>().join(" × ");
                    let runs = total.get().unwrap_or(0);
                    format!(
                        "{} {}",
                        tool.say(
                            dl::genSummary,
                            &[("runs", &count_in(runs, lang)), ("levels", &levels), ("blocks", &blocks_in(blocks.get(), lang))]
                        ),
                        tool.t(dl::genSummaryAnalyze)()
                    )
                })
            };
            view! {
                {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{tool.t(dl::genFactorTableHint)}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {text_box(tool, words(tool, dl::genReplicates), replicates_text, || None, replicates_bad, marked(false, replicates_bad), Some("numeric"))}
                {pick(tool, words(tool, dl::doeBlocks), block_choices_shown, blocks, move || Some(tool.t(dl::doeBlocksHint)().to_owned()))}
                {check(tool, dl::doeRandomize, randomize)}
                {text_box(tool, words(tool, ui::randomSeed), seed_text, move || Some(tool.t(ui::randomSeedHint)().to_owned()), seed_bad, marked(false, seed_bad), Some("numeric"))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

pub(crate) fn count_in(n: usize, lang: Lang) -> String {
    super::tools::count_in(n as f64, lang)
}

/// The preview: the runs, then the design's generators, defining relation and aliases, or what a
/// Plackett-Burman design mixes.
fn summary(
    tool: Tool,
    kind: Kind,
    design: Option<TwoLevel>,
    counts: Option<(usize, usize, usize)>,
    blocks: usize,
    replicates: Option<usize>,
) -> String {
    let lang = tool.lang.get();
    let Some((corners, centers, total)) = counts else { return String::new() };
    let mut lines = vec![tool.say(
        dl::doeSummary,
        &[
            ("runs", &count_in(total, lang)),
            ("corners", &count_in(corners, lang)),
            ("centers", &count_in(centers, lang)),
            ("blocks", &blocks_in(blocks, lang)),
        ],
    )];
    match (kind, design) {
        (Kind::Factorial, Some(design)) => {
            let letters = factor_letters(design.k);
            let name = |effect| effect_name(effect, &letters);
            if design.p() == 0 {
                lines.push(tool.t(dl::doeSummaryFull)().to_owned());
            } else {
                const SHOWN: usize = 15;
                let generators: Vec<String> = design
                    .generators
                    .iter()
                    .enumerate()
                    .map(|(g, &word)| format!("{} = {}", letters[design.base + g], name(word)))
                    .collect();
                let words = design.words();
                let mut relation: Vec<String> = words.iter().take(SHOWN).map(|&word| name(word)).collect();
                if words.len() > SHOWN {
                    relation.push(tool.say(dl::doeMoreWords, &[("count", &count_in(words.len() - SHOWN, lang))]));
                }
                lines.push(
                    tool.say(dl::doeSummaryGenerators, &[("generators", &generators.join(", ")), ("relation", &relation.join(" = "))]),
                );
                let chains: Vec<String> = design
                    .alias_chains(2, 3)
                    .into_iter()
                    .filter(|chain| chain.len() > 1)
                    .map(|chain| chain.iter().map(|&effect| name(effect)).collect::<Vec<_>>().join(" + "))
                    .collect();
                if !chains.is_empty() {
                    let mut shown: Vec<String> = chains.iter().take(SHOWN).cloned().collect();
                    if chains.len() > SHOWN {
                        shown.push(tool.say(dl::doeMoreChains, &[("count", &count_in(chains.len() - SHOWN, lang))]));
                    }
                    lines.push(tool.say(dl::doeSummaryAliases, &[("chains", &shown.join("; "))]));
                }
            }
            // Blocks within each replicate are confounded with the block generators' effects.
            let replicates = replicates.unwrap_or(1);
            if blocks > replicates && blocks.is_multiple_of(replicates) {
                let m = (blocks / replicates).trailing_zeros() as usize;
                if let Some(generators) = design.block_generators(m) {
                    let mut effects: Vec<u32> = (1u32..1 << m)
                        .filter_map(|subset| {
                            let base = (0..m).filter(|g| subset >> g & 1 == 1).fold(0, |acc, g| acc ^ generators[g]);
                            design.lowest_alias(base)
                        })
                        .collect();
                    effects.sort_by(statlab_data::doe_design::effect_order);
                    let effects: Vec<String> = effects.into_iter().map(name).collect();
                    lines.push(tool.say(dl::doeSummaryBlocks, &[("effects", &effects.join(", "))]));
                }
            }
        }
        (Kind::PlackettBurman, _) => lines.push(tool.t(dl::doeSummaryPb)().to_owned()),
        _ => {}
    }
    lines.join(" ")
}

/// Stat › DOE › Factorial design › Analyze factorial design: a response, the factors (each with two
/// levels, numbers with center points halfway between), the blocks if any, the highest order of
/// the terms, the test for curvature, the significance level and the residual plots.
pub(crate) fn analyze(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    // The first column chosen is the response.
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let factors = tool.start("factors", Vec::<usize>::new());
    let blocks = tool.start("blocks", -1_i64);
    let order = tool.start_from("2", order_word);
    let curvature = tool.start("curvature", true);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = tool.start("residuals", true);
    let levels_text = tool.start_from(String::new(), |saved| levels_text(tool, saved));
    let regional = tool.regional;
    let levels = Memo::new(move |_| levels_text.with(|text| planned_levels(text, factors.with(Vec::len), regional.decimal)));
    // A factor with other than two levels (three numbers allow a center point; the analysis checks
    // that the middle one is halfway), unless its planned levels are given.
    let not_two = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let given = levels.get().and_then(|levels| levels.as_array().cloned()).unwrap_or_default();
        factors.with(|factors| {
            factors.iter().enumerate().find_map(|(j, &column)| {
                let count = group_count(worksheet, column as i64);
                let numeric = worksheet.columns[column].values.iter().flatten().all(|value| matches!(value, Value::Number(_)));
                let planned = numeric && given.get(j).is_some_and(|pair| !pair.is_null());
                let fine = count == 2 || (numeric && count == 3) || (planned && count >= 2);
                (!fine).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || factors.with(Vec::is_empty));
    let too_many = Signal::derive(move || factors.with(Vec::len) > MOST_FACTORS);
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !none.get()
            && !too_many.get()
            && not_two.get().is_none()
            && levels.with(Option::is_some)
            && alpha.with(|(value, _)| value.is_some())
    });
    // A column chosen as the response or as the blocks leaves the factors.
    Effect::new(move |_| {
        let (chosen, block) = (response.get(), blocks.get());
        factors.update(|picked| picked.retain(|&column| column as i64 != chosen && column as i64 != block));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let order: usize = order.get_untracked().parse().unwrap_or(2);
            tool.run(json!({
                "response": response.get_untracked(),
                "factors": factors.get_untracked(),
                "levels": levels.get_untracked().unwrap_or(serde_json::Value::Null),
                "blocks": blocks.get_untracked(),
                "order": order,
                "curvature": curvature.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let factor_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let (response, block) = (response.get(), blocks.get());
                    all.iter().copied().filter(|&index| index as i64 != response && index as i64 != block).collect::<Vec<_>>()
                }
            });
            let block_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    factors.with(|factors| {
                        all.iter().copied().filter(|&index| index as i64 != response && !factors.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if let Some((name, count)) = not_two.get() {
                    tool.say(dl::facNotTwoLevels, &[("name", &name), ("count", &count.to_string())])
                } else if too_many.get() {
                    tool.say(dl::facTooManyFactors, &[("max", &MOST_FACTORS.to_string())])
                } else {
                    tool.t(if none.get() { dl::facNoFactor } else { dl::facFactorsHint })().to_owned()
                }
            }));
            let bad_factors = Signal::derive(move || none.get() || too_many.get() || not_two.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::facFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {levels_field(tool, levels_text, levels)}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {radios(tool, "factorial-order", dl::facOrder, &[("1", dl::facOrder1), ("2", dl::facOrder2), ("3", dl::facOrder3), ("15", dl::facOrderAll)], order)}
                {check(tool, dl::facCurvature, curvature)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::facAlphaHint))}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// Stat › DOE › Factorial design › Analyze binary response: each run's outcome (or its events with
/// a column of trials), the factors, their planned levels, the blocks, the terms' highest order,
/// the curvature test, the link, the significance level and the residual plots.
pub(crate) fn analyze_binary(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&all, tool);
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let trials = tool.start("trials", -1_i64);
    let event = tool.start("event", String::new());
    let factors = tool.start("factors", Vec::<usize>::new());
    let blocks = tool.start("blocks", -1_i64);
    let order = tool.start_from("2", order_word);
    let curvature = tool.start("curvature", true);
    let link = tool.start("link", "logit");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = tool.start("residuals", true);
    let levels_text = tool.start_from(String::new(), |saved| levels_text(tool, saved));
    let regional = tool.regional;
    let levels = Memo::new(move |_| levels_text.with(|text| planned_levels(text, factors.with(Vec::len), regional.decimal)));
    let not_two = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let given = levels.get().and_then(|levels| levels.as_array().cloned()).unwrap_or_default();
        factors.with(|factors| {
            factors.iter().enumerate().find_map(|(j, &column)| {
                let count = group_count(worksheet, column as i64);
                let numeric = worksheet.columns[column].values.iter().flatten().all(|value| matches!(value, Value::Number(_)));
                let planned = numeric && given.get(j).is_some_and(|pair| !pair.is_null());
                let fine = count == 2 || (numeric && count == 3) || (planned && count >= 2);
                (!fine).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || factors.with(Vec::is_empty));
    let too_many = Signal::derive(move || factors.with(Vec::len) > MOST_FACTORS);
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !none.get()
            && !too_many.get()
            && not_two.get().is_none()
            && levels.with(Option::is_some)
            && alpha.with(|(value, _)| value.is_some())
    });
    // A column chosen as the response, the trials or the blocks leaves the factors.
    Effect::new(move |_| {
        let (chosen, count, block) = (response.get(), trials.get(), blocks.get());
        factors.update(|picked| picked.retain(|&column| ![chosen, count, block].contains(&(column as i64))));
        if count == chosen {
            trials.set(-1);
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let order: usize = order.get_untracked().parse().unwrap_or(2);
            let typed = trim(&event.get_untracked()).to_owned();
            let one_a_run = trials.get_untracked() < 0;
            tool.run(json!({
                "response": response.get_untracked(),
                "trials": trials.get_untracked(),
                "event": if typed.is_empty() || !one_a_run { serde_json::Value::Null } else { json!(typed) },
                "factors": factors.get_untracked(),
                "levels": levels.get_untracked().unwrap_or(serde_json::Value::Null),
                "blocks": blocks.get_untracked(),
                "order": order,
                "curvature": curvature.get_untracked(),
                "link": link.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if all.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(all.clone());
            let countable = usable.clone();
            let trial_columns = Signal::derive(move || {
                let response = response.get();
                factors.with(|factors| {
                    countable.iter().copied().filter(|&index| index as i64 != response && !factors.contains(&index)).collect::<Vec<_>>()
                })
            });
            let factor_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let (response, count, block) = (response.get(), trials.get(), blocks.get());
                    all.iter().copied().filter(|&index| ![response, count, block].contains(&(index as i64))).collect::<Vec<_>>()
                }
            });
            let block_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let (response, count) = (response.get(), trials.get());
                    factors.with(|factors| {
                        all.iter()
                            .copied()
                            .filter(|&index| index as i64 != response && index as i64 != count && !factors.contains(&index))
                            .collect::<Vec<_>>()
                    })
                }
            });
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if let Some((name, count)) = not_two.get() {
                    tool.say(dl::facNotTwoLevels, &[("name", &name), ("count", &count.to_string())])
                } else if too_many.get() {
                    tool.say(dl::facTooManyFactors, &[("max", &MOST_FACTORS.to_string())])
                } else {
                    tool.t(if none.get() { dl::facNoFactor } else { dl::facFactorsHint })().to_owned()
                }
            }));
            let bad_factors = Signal::derive(move || none.get() || too_many.get() || not_two.get().is_some());
            let event_part = move || {
                (trials.get() < 0).then(|| {
                    text_box(
                        tool,
                        words(tool, dl::glEvent),
                        event,
                        move || Some(tool.t(dl::glEventHint)().to_owned()),
                        Signal::stored(false),
                        marked(false, Signal::stored(false)),
                        None,
                    )
                })
            };
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::glResponseBinaryHint))}
                {column_choice(tool, words(tool, dl::glTrials), trial_columns, trials.into(), move |chosen| trials.set(chosen), true, hint(tool, dl::glTrialsHint))}
                {event_part}
                {column_picks(tool, words(tool, dl::facFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {levels_field(tool, levels_text, levels)}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {radios(tool, "binary-factorial-order", dl::facOrder, &[("1", dl::facOrder1), ("2", dl::facOrder2), ("3", dl::facOrder3), ("15", dl::facOrderAll)], order)}
                {check(tool, dl::facCurvature, curvature)}
                {radios(tool, "binary-factorial-link", dl::glLink, &[("logit", dl::glLogit), ("normit", dl::glNormit), ("gompit", dl::glGompit)], link)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::bfacAlphaHint))}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

/// Stat › DOE › Response surface design › Analyze response surface design: a response, 2 to 10
/// numeric factors, the blocks if any, the terms, the significance level and the residual plots.
pub(crate) fn analyze_surface(tool: Tool) -> Form {
    use statlab_report::scripts::response_surface::{FEWEST_FACTORS, MOST_FACTORS as MOST_SURFACE_FACTORS};
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let factors = tool.start("factors", Vec::<usize>::new());
    let blocks = tool.start("blocks", -1_i64);
    let model = tool.start("model", "full");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = tool.start("residuals", true);
    let levels_text = tool.start_from(String::new(), |saved| levels_text(tool, saved));
    let regional = tool.regional;
    let levels = Memo::new(move |_| levels_text.with(|text| planned_levels(text, factors.with(Vec::len), regional.decimal)));
    // A factor that takes a single value.
    let one_value = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        factors.with(|factors| {
            factors.iter().find_map(|&column| (group_count(worksheet, column as i64) < 2).then(|| worksheet.columns[column].name.clone()))
        })
    });
    let too_few = Signal::derive(move || factors.with(Vec::len) < FEWEST_FACTORS);
    let too_many = Signal::derive(move || factors.with(Vec::len) > MOST_SURFACE_FACTORS);
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !too_few.get()
            && !too_many.get()
            && one_value.get().is_none()
            && levels.with(Option::is_some)
            && alpha.with(|(value, _)| value.is_some())
    });
    Effect::new(move |_| {
        let (chosen, block) = (response.get(), blocks.get());
        factors.update(|picked| picked.retain(|&column| column as i64 != chosen && column as i64 != block));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "factors": factors.get_untracked(),
                "levels": levels.get_untracked().unwrap_or(serde_json::Value::Null),
                "blocks": blocks.get_untracked(),
                "model": model.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
                "residuals": residuals.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            let factor_columns = Signal::derive({
                let usable = usable.clone();
                move || {
                    let (response, block) = (response.get(), blocks.get());
                    usable.iter().copied().filter(|&index| index as i64 != response && index as i64 != block).collect::<Vec<_>>()
                }
            });
            let block_columns = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    factors.with(|factors| {
                        all.iter().copied().filter(|&index| index as i64 != response && !factors.contains(&index)).collect::<Vec<_>>()
                    })
                }
            });
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if let Some(name) = one_value.get() {
                    tool.say(dl::rsaOneValue, &[("name", &name)])
                } else if too_many.get() {
                    tool.say(dl::facTooManyFactors, &[("max", &MOST_SURFACE_FACTORS.to_string())])
                } else {
                    tool.t(if too_few.get() { dl::rsaTooFew } else { dl::rsaFactorsHint })().to_owned()
                }
            }));
            let bad_factors = Signal::derive(move || too_few.get() || too_many.get() || one_value.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::facFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {levels_field(tool, levels_text, levels)}
                {column_choice(tool, words(tool, dl::facBlocks), block_columns, blocks.into(), move |chosen| blocks.set(chosen), true, hint(tool, dl::facBlocksHint))}
                {radios(tool, "surface-model", dl::rsaModel, &[("full", dl::rsaModelFull), ("linear", dl::rsaModelLinear), ("squares", dl::rsaModelSquares), ("interactions", dl::rsaModelInteractions)], model)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::rsaAlphaHint))}
                {check(tool, dl::flResiduals, residuals)}
            }
            .into_any()
        }),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Surface {
    Composite,
    BoxBehnken,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AlphaChoice {
    Rotatable,
    Orthogonal,
    FaceCentered,
    Custom,
}

/// What the response surface dialog builds.
#[derive(Clone, PartialEq)]
enum SurfacePlan {
    Composite(Composite),
    BoxBehnken { k: usize, centers: usize, blocked: bool },
}

impl SurfacePlan {
    fn runs(&self, replicates: usize, randomize: bool, seed: u32) -> Result<Vec<SurfaceRun>, SurfaceProblem> {
        match self {
            SurfacePlan::Composite(design) => composite_runs(design, replicates, randomize, seed),
            SurfacePlan::BoxBehnken { k, centers, blocked } => box_behnken_runs(*k, *centers, replicates, *blocked, randomize, seed),
        }
    }
}

/// A number to six significant digits, in the regional settings' decimal mark.
pub(crate) fn short(value: f64, regional: statlab_data::regional::Regional) -> String {
    let text = statlab_data::js::to_precision_number(value, 6);
    statlab_data::format::format_number(text.parse().unwrap_or(value), regional)
}

/// The blocks of a central composite design's replicate in words.
fn composite_blocks_in(blocks: usize, lang: Lang) -> String {
    match blocks {
        1 => dl::doeOneBlock.get(lang).to_owned(),
        2 => dl::rsmBlocks2.get(lang).to_owned(),
        _ => translate(&dl::rsmBlocksSplit, lang, &[("count", &blocks.to_string()), ("cube", &(blocks - 1).to_string())]),
    }
}

/// Stat › DOE › Response surface design › Create response surface design: a central composite
/// design (its cube, blocks, α, center points and whether it is inscribed) or a Box-Behnken design,
/// each factor's name and low and high levels, replicates and the runs shuffled within each block.
pub(crate) fn response_surface(tool: Tool) -> Form {
    let regional = tool.regional;
    let most = *COMPOSITE_FACTORS.end();
    let kind = tool.start("kind", Surface::Composite);
    let factors_text = tool.start("factors", "3".to_owned());
    let replicates_text = tool.start("replicates", "1".to_owned());
    let centers_text = tool.start("centers", "6".to_owned());
    let axial_text = tool.start("axialCenters", "2".to_owned());
    let alpha_choice = tool.start("alphaChoice", AlphaChoice::Rotatable);
    let alpha_text = tool.start("alpha", "1".to_owned());
    let inscribed = tool.start("inscribed", false);
    let block_replicates = tool.start("blockReplicates", false);
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let cube = tool.start("cube", 8usize);
    let blocks = tool.start("blocks", 1usize);
    let rows: Vec<(RwSignal<String>, RwSignal<String>, RwSignal<String>)> = factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("low.{j}"), "-1".to_owned()),
                tool.start(format!("high.{j}"), "1".to_owned()),
            )
        })
        .collect();
    let whole = move |text: RwSignal<String>, low: usize, high: usize| {
        Memo::new(move |_| {
            text.with(|text| parse_number(trim(text), regional.decimal))
                .filter(|value| value.fract() == 0.0 && *value >= low as f64 && *value <= high as f64)
                .map(|value| value as usize)
        })
    };
    let range = move || match kind.get() {
        Surface::Composite => COMPOSITE_FACTORS,
        Surface::BoxBehnken => BOX_BEHNKEN_FACTORS,
    };
    let k = Memo::new(move |_| {
        let range = range();
        factors_text
            .with(|text| parse_number(trim(text), regional.decimal))
            .filter(|value| value.fract() == 0.0 && range.contains(&(*value as usize)))
            .map(|value| value as usize)
    });
    let replicates = whole(replicates_text, 1, MOST_REPLICATES);
    let centers = whole(centers_text, 0, MOST_CENTER_POINTS);
    let axial_centers = whole(axial_text, 0, MOST_CENTER_POINTS);
    let cube_options =
        Memo::new(move |_| if kind.get() == Surface::Composite { k.get().map(composite_cubes).unwrap_or_default() } else { Vec::new() });
    Effect::new(move |_| {
        let options = cube_options.get();
        if !options.contains(&cube.get_untracked())
            && let Some(&first) = options.first()
        {
            cube.set(first);
        }
    });
    let two_level = Memo::new(move |_| TwoLevel::of(k.get()?, cube.get()));
    let block_options =
        Memo::new(move |_| two_level.with(|design| design.as_ref().map(composite_block_choices).unwrap_or_else(|| vec![1])));
    Effect::new(move |_| {
        if !block_options.with(|options| options.contains(&blocks.get_untracked())) {
            blocks.set(1);
        }
    });
    // A new design, number of factors, cube or blocking offers the center points usually run.
    Effect::new(move |previous: Option<(Surface, Option<usize>, usize, usize)>| {
        let now = (kind.get(), k.get(), cube.get(), blocks.get());
        if previous.is_some_and(|previous| previous != now)
            && let Some(k) = now.1
        {
            match now.0 {
                Surface::Composite => {
                    let (cube_centers, axial) = composite_centers(k, now.2, now.3);
                    centers_text.set(cube_centers.to_string());
                    axial_text.set(axial.to_string());
                }
                Surface::BoxBehnken => centers_text.set(box_behnken_centers(k).to_string()),
            }
        }
        now
    });
    let levels = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Vec<(String, f64, f64)>, usize> {
            let mut factors: Vec<(String, f64, f64)> = Vec::new();
            for (j, (name, low, high)) in rows.iter().take(k.get().unwrap_or(0)).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                let number =
                    |text: RwSignal<String>| text.with(|text| parse_number(trim(text), regional.decimal)).filter(|value| value.is_finite());
                match (number(*low), number(*high)) {
                    (Some(low), Some(high)) if low != high && !name.is_empty() && factors.iter().all(|(other, _, _)| *other != name) => {
                        factors.push((name, low, high));
                    }
                    _ => return Err(j + 1),
                }
            }
            Ok(factors)
        })
    };
    let alpha = Memo::new(move |_| match alpha_choice.get() {
        AlphaChoice::Rotatable => Some(Alpha::Rotatable),
        AlphaChoice::Orthogonal => Some(Alpha::Orthogonal),
        AlphaChoice::FaceCentered => Some(Alpha::FaceCentered),
        AlphaChoice::Custom => alpha_text
            .with(|text| parse_number(trim(text), regional.decimal))
            .filter(|alpha| alpha.is_finite() && *alpha > 0.0)
            .map(Alpha::Custom),
    });
    let plan = Memo::new(move |_| -> Option<SurfacePlan> {
        let k = k.get()?;
        Some(match kind.get() {
            Surface::Composite => SurfacePlan::Composite(Composite {
                cube: two_level.get()?,
                blocks: blocks.get(),
                cube_centers: centers.get()?,
                axial_centers: if blocks.get() == 1 { 0 } else { axial_centers.get()? },
                alpha: alpha.get()?,
                inscribed: inscribed.get(),
            }),
            Surface::BoxBehnken => SurfacePlan::BoxBehnken { k, centers: centers.get()?, blocked: block_replicates.get() },
        })
    });
    // The runs in standard order, or why there are none.
    let built = Memo::new(move |_| plan.get().map(|plan| plan.runs(replicates.get().unwrap_or(1), false, 0)));
    let seed = Memo::new(move |_| seed_text.with(|text| parse_number(trim(text), regional.decimal)).filter(|seed| is_seed(*seed)));
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        let range = range();
        if k.get().is_none() {
            return Some(say(dl::rsmFactorsInvalid, &[("min", &range.start().to_string()), ("max", &range.end().to_string())]));
        }
        if replicates.get().is_none() {
            return Some(say(dl::doeReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]));
        }
        let composite = kind.get() == Surface::Composite;
        if centers.get().is_none() || (composite && blocks.get() > 1 && axial_centers.get().is_none()) {
            return Some(say(dl::doeCenterInvalid, &[("max", &MOST_CENTER_POINTS.to_string())]));
        }
        if composite && alpha.get().is_none() {
            return Some(say(dl::rsmAlphaInvalid, &[]));
        }
        if composite && alpha_choice.get() == AlphaChoice::Orthogonal && blocks.get() < 2 {
            return Some(say(dl::rsmOrthogonalUnblocked, &[]));
        }
        if let Err(n) = levels.get() {
            return Some(say(dl::rsmLevelsInvalid, &[("n", &n.to_string())]));
        }
        match built.get() {
            Some(Ok(_)) => {}
            Some(Err(SurfaceProblem::Alpha)) => return Some(say(dl::rsmAlphaInvalid, &[])),
            _ => return Some(say(dl::doeTooManyRuns, &[("max", &count_in(MOST_DESIGN_RUNS, lang))])),
        }
        if randomize.get() && seed.get().is_none() {
            return Some(say(ui::randomSeedInvalid, &[("max", &(MAX_SEED as u64).to_string())]));
        }
        None
    });
    // The blocks in all: a composite design's in each replicate, or one; a Box-Behnken design's one
    // per replicate when asked.
    let total_blocks = Memo::new(move |_| {
        let replicates = replicates.get().unwrap_or(1);
        match kind.get() {
            Surface::Composite if blocks.get() > 1 => blocks.get() * replicates,
            Surface::BoxBehnken if block_replicates.get() => replicates,
            _ => 1,
        }
    });
    let ready = Memo::new(move |_| {
        if problem.with(Option::is_some) {
            return None;
        }
        Some((plan.get()?, replicates.get()?, randomize.get(), if randomize.get() { seed.get()? as u32 } else { 0 }, levels.get().ok()?))
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some((plan, replicates, randomize, seed, factors)) = ready.get_untracked() else { return };
            let Ok(design_runs) = plan.runs(replicates, randomize, seed) else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let k = factors.len();
            let order = LANGS.map(|lang| {
                if randomize {
                    translate(&dl::doeLogRandom, lang, &[("seed", &seed.to_string())])
                } else {
                    dl::doeLogStandard.get(lang).to_owned()
                }
            });
            let mut fills = vec![
                ("factors", count_all(k as f64)),
                ("runs", count_all(design_runs.len() as f64)),
                ("blocks", LANGS.map(|lang| blocks_in(total_blocks.get_untracked(), lang))),
                ("first", same(column_label(target, None))),
                ("last", same(column_label(target + 3 + k, None))),
                ("order", order),
            ];
            let text = match &plan {
                SurfacePlan::Composite(design) => {
                    let alpha = design.alpha_value().unwrap_or(1.0);
                    fills.push(("alpha", same(short(alpha, regional))));
                    dl::rsmLogComposite
                }
                SurfacePlan::BoxBehnken { .. } => dl::rsmLogBoxBehnken,
            };
            let log = fill_all(text, &fills);
            tool.apply(
                move |worksheet| {
                    let names = SurfaceColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        point: dl::rsmColumnPoint.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                    };
                    add_surface_worksheet(worksheet, &design_runs, &factors, &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let composite = Memo::new(move |_| kind.get() == Surface::Composite);
            let number_field = move |label: Localized, text: RwSignal<String>, value: Memo<Option<usize>>, hint: Option<Localized>| {
                let bad = Signal::derive(move || value.with(Option::is_none));
                let shown = move || hint.map(|hint| tool.t(hint)().to_owned());
                text_box(tool, words(tool, label), text, shown, bad, marked(false, bad), Some("numeric"))
            };
            let factors_hint = move || {
                let range = range();
                Some(tool.say(dl::rsmFactorsHint, &[("min", &range.start().to_string()), ("max", &range.end().to_string())]))
            };
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let cube_choices = move || {
                let lang = tool.lang.get();
                let k = k.get().unwrap_or(0);
                cube_options
                    .get()
                    .into_iter()
                    .map(|runs| {
                        let count = count_in(runs, lang);
                        let label = match TwoLevel::of(k, runs) {
                            Some(design) if design.p() > 0 => translate(
                                &dl::doeRunsFraction,
                                lang,
                                &[
                                    ("runs", &count),
                                    ("fraction", &(1usize << design.p()).to_string()),
                                    ("resolution", &design.resolution().map(roman).unwrap_or_default()),
                                ],
                            ),
                            _ => translate(&dl::doeRunsFull, lang, &[("runs", &count)]),
                        };
                        (runs, label)
                    })
                    .collect::<Vec<_>>()
            };
            let block_choices_shown = move || {
                let lang = tool.lang.get();
                block_options.get().into_iter().map(|blocks| (blocks, composite_blocks_in(blocks, lang))).collect::<Vec<_>>()
            };
            let bad_row = Memo::new(move |_| levels.with(|levels| levels.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, low, high) = rows[j];
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    let label = move |text: Localized| {
                        let n = n.clone();
                        move || tool.say(text, &[("n", &n)])
                    };
                    view! {
                        <div class="tool__row">
                            {text_box(tool, label(dl::doeNameN), name, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::doeLowN), low, || None, bad, marked(false, bad), Some("decimal"))}
                            {text_box(tool, label(dl::doeHighN), high, || None, bad, marked(false, bad), Some("decimal"))}
                        </div>
                    }
                }
            };
            let alpha_bad = Signal::derive(move || alpha_choice.get() == AlphaChoice::Custom && alpha.with(Option::is_none));
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let centers_label = move || {
                if kind.get() == Surface::Composite && blocks.get() > 1 {
                    tool.t(dl::rsmCubeCenters)().to_owned()
                } else {
                    tool.t(dl::rsmCenters)().to_owned()
                }
            };
            let centers_bad = Signal::derive(move || centers.with(Option::is_none));
            let axial_bad = Signal::derive(move || axial_centers.with(Option::is_none));
            let preview =
                move || problem.get().unwrap_or_else(|| surface_summary(tool, plan.get(), built.get(), levels.get(), total_blocks.get()));
            view! {
                {radios(tool, "rsm-design", dl::rsmType, &[(Surface::Composite, dl::rsmComposite), (Surface::BoxBehnken, dl::rsmBoxBehnken)], kind)}
                {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                {move || composite.get().then(|| view! {
                    {pick(tool, words(tool, dl::rsmCube), cube_choices, cube, move || Some(tool.t(dl::rsmCubeHint)().to_owned()))}
                    {pick(tool, words(tool, dl::doeBlocks), block_choices_shown, blocks, move || Some(tool.t(dl::rsmBlocksHint)().to_owned()))}
                    {radios(
                        tool,
                        "rsm-alpha",
                        dl::rsmAlpha,
                        &[
                            (AlphaChoice::Rotatable, dl::rsmAlphaRotatable),
                            (AlphaChoice::Orthogonal, dl::rsmAlphaOrthogonal),
                            (AlphaChoice::FaceCentered, dl::rsmAlphaFace),
                            (AlphaChoice::Custom, dl::rsmAlphaCustom),
                        ],
                        alpha_choice,
                    )}
                    <p class="field__hint">{tool.t(dl::rsmAlphaHint)}</p>
                    {move || (alpha_choice.get() == AlphaChoice::Custom).then(|| text_box(tool, words(tool, dl::rsmAlphaValue), alpha_text, || None, alpha_bad, marked(true, alpha_bad), Some("decimal")))}
                    {check(tool, dl::rsmInscribed, inscribed)}
                })}
                {text_box(tool, centers_label, centers_text, move || Some(tool.t(dl::rsmCentersHint)().to_owned()), centers_bad, marked(false, centers_bad), Some("numeric"))}
                {move || (composite.get() && blocks.get() > 1).then(|| text_box(tool, words(tool, dl::rsmAxialCenters), axial_text, || None, axial_bad, marked(false, axial_bad), Some("numeric")))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{move || if composite.get() { tool.t(dl::rsmFactorTableHint)() } else { tool.t(dl::rsmFactorTableHintBb)() }}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {number_field(dl::genReplicates, replicates_text, replicates, None)}
                {move || (!composite.get()).then(|| check(tool, dl::rsmBlockReplicates, block_replicates))}
                {check(tool, dl::doeRandomize, randomize)}
                {text_box(tool, words(tool, ui::randomSeed), seed_text, move || Some(tool.t(ui::randomSeedHint)().to_owned()), seed_bad, marked(false, seed_bad), Some("numeric"))}
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(ui::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

/// The preview of a response surface design: its runs by kind, α, the range each factor runs over
/// when the axial points reach past the levels given, and how to analyze it.
fn surface_summary(
    tool: Tool,
    plan: Option<SurfacePlan>,
    built: Option<Result<Vec<SurfaceRun>, SurfaceProblem>>,
    factors: Result<Vec<(String, f64, f64)>, usize>,
    blocks: usize,
) -> String {
    let lang = tool.lang.get();
    let (Some(plan), Some(Ok(runs)), Ok(factors)) = (plan, built, factors) else { return String::new() };
    let count = |point: PointType| runs.iter().filter(|run| run.point == point).count();
    let total = count_in(runs.len(), lang);
    let centers = count_in(count(PointType::Center), lang);
    let blocks = blocks_in(blocks, lang);
    let mut lines = Vec::new();
    match plan {
        SurfacePlan::Composite(design) => {
            let alpha = design.alpha_value().unwrap_or(1.0);
            lines.push(tool.say(
                dl::rsmSummaryComposite,
                &[
                    ("runs", &total),
                    ("cube", &count_in(count(PointType::Cube), lang)),
                    ("axial", &count_in(count(PointType::Axial), lang)),
                    ("alpha", &short(alpha, tool.regional)),
                    ("centers", &centers),
                    ("blocks", &blocks),
                ],
            ));
            // Where the axial points reach past the levels given.
            if !design.inscribed && alpha != 1.0 {
                let ranges: Vec<String> = factors
                    .iter()
                    .map(|(name, low, high)| {
                        let (middle, half) = (low + (high - low) / 2.0, (high - low) / 2.0);
                        let (from, to) = (middle - alpha * half, middle + alpha * half);
                        tool.say(dl::rsmRange, &[("name", name), ("low", &short(from, tool.regional)), ("high", &short(to, tool.regional))])
                    })
                    .collect();
                lines.push(tool.say(dl::rsmSummaryRanges, &[("ranges", &ranges.join("; "))]));
            }
        }
        SurfacePlan::BoxBehnken { .. } => lines.push(tool.say(
            dl::rsmSummaryBoxBehnken,
            &[("runs", &total), ("edges", &count_in(count(PointType::Edge), lang)), ("centers", &centers), ("blocks", &blocks)],
        )),
    }
    lines.push(tool.t(dl::rsmSummaryAnalyze)().to_owned());
    lines.join(" ")
}
