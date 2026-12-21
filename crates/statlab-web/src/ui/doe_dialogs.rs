//! Stat › DOE › Factorial design › Create 2-level factorial design and Stat › DOE › Screening
//! design › Create Plackett-Burman design: the design's runs written into new columns, with the
//! standard order, the run order, the center points and the blocks, each factor in its own units.
//! Stat › DOE › Factorial design › Create general full factorial design: every combination of
//! each factor's levels, replicated, in one block or one per replicate, written the same way.
//! And Stat › DOE › Factorial design › Analyze factorial design: the response, the factors, the
//! blocks, the terms' highest order, the curvature test, the significance level and the residuals.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_core::random::{MAX_SEED, is_seed};
use statlab_data::doe_design::{
    DesignColumnNames, FactorLevels, Layout, MOST_CENTER_POINTS, MOST_DESIGN_RUNS, MOST_FACTORIAL_FACTORS, MOST_GENERAL_FACTORS,
    MOST_GENERAL_LEVELS, MOST_PB_FACTORS, MOST_REPLICATES, PB_RUNS, TwoLevel, add_design_worksheet, block_choices, effect_name,
    factor_letters, factorial_runs, factorial_splits, general_runs, plackett_burman_runs,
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
fn roman(n: usize) -> String {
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
fn blocks_in(blocks: usize, lang: Lang) -> String {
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
    let factors_text = RwSignal::new(first_k.to_string());
    let replicates_text = RwSignal::new("1".to_owned());
    let center_text = RwSignal::new("0".to_owned());
    let randomize = RwSignal::new(true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let runs = RwSignal::new(default_runs(kind, first_k));
    let blocks = RwSignal::new(1usize);
    // A row for every factor the design can have, so that what is typed survives fewer factors.
    let rows: Vec<(RwSignal<String>, RwSignal<String>, RwSignal<String>)> = factor_letters(most)
        .into_iter()
        .map(|letter| (RwSignal::new(letter), RwSignal::new("-1".to_owned()), RwSignal::new("1".to_owned())))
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

/// A factor's levels typed with semicolons between them: all numbers, or else all texts as typed;
/// `None` unless there are 2 to `MOST_GENERAL_LEVELS` of them, all different.
fn listed_levels(text: &str, decimal: statlab_data::regional::Decimal) -> Option<FactorLevels> {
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
    let factors_text = RwSignal::new("2".to_owned());
    let replicates_text = RwSignal::new("1".to_owned());
    let randomize = RwSignal::new(true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let blocks = RwSignal::new(1usize);
    let rows: Vec<(RwSignal<String>, RwSignal<String>)> = factor_letters(MOST_GENERAL_FACTORS)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| (RwSignal::new(letter), RwSignal::new(if j == 0 { "1; 2; 3" } else { "1; 2" }.to_owned())))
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

fn count_in(n: usize, lang: Lang) -> String {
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
    let response = RwSignal::new(initial.first().map_or(-1, |&index| index as i64));
    let factors = RwSignal::new(Vec::<usize>::new());
    let blocks = RwSignal::new(-1_i64);
    let order = RwSignal::new("2");
    let curvature = RwSignal::new(true);
    let alpha_text = RwSignal::new("0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let residuals = RwSignal::new(true);
    // A factor with other than two levels (three numbers allow a center point; the analysis checks
    // that the middle one is halfway).
    let not_two = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        factors.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                let numeric = worksheet.columns[column].values.iter().flatten().all(|value| matches!(value, Value::Number(_)));
                let fine = count == 2 || (numeric && count == 3);
                (!fine).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || factors.with(Vec::is_empty));
    let too_many = Signal::derive(move || factors.with(Vec::len) > MOST_FACTORS);
    let can_submit = Signal::derive(move || {
        response.get() >= 0 && !none.get() && !too_many.get() && not_two.get().is_none() && alpha.with(|(value, _)| value.is_some())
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
