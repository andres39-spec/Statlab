//! P11's designed experiments: Stat › DOE › Optimal design, which chooses a design's runs among
//! settings described here, added to runs already done or picked from the worksheet's rows, by the
//! D-optimality or the distance criterion (`statlab_data::doe_optimal`); Stat › DOE › Screening
//! design › Create definitive screening design; and Stat › DOE › Factorial design › Create
//! split-plot design. `design_analysis_dialogs` analyzes the last two.

use std::rc::Rc;

use leptos::prelude::*;
use statlab_core::random::{MAX_SEED, is_seed};
use statlab_data::doe_definitive::{
    DEFINITIVE_FACTORS, Definitive, DefinitiveProblem, LEAST_NUMERIC, MOST_FAKE_PAIRS, block_choices, definitive_runs,
};
use statlab_data::doe_design::{
    DesignColumnNames, FactorLevels, MOST_CENTER_POINTS, MOST_DESIGN_RUNS, MOST_REPLICATES, TwoLevel, add_design_worksheet, effect_name,
    factor_letters,
};
use statlab_data::doe_optimal::{
    Criterion, MOST_COEFFICIENTS, MOST_GRID, MOST_LEVELS, MOST_OPTIMAL_RUNS, MOST_ROWS, MOST_STARTS, OPTIMAL_FACTORS, OptimalColumnNames,
    OptimalDesign, OptimalLevels, OptimalModel, OptimalPlan, OptimalProblem, PlanProblem, RowsAre, Selection, Term, add_optimal_worksheet,
    model_terms, plan_from_rows, plan_new, read_levels, read_terms, select_optimal, term_name,
};
use statlab_data::doe_split_plot::{
    HARD_FACTORS, MOST_SPLIT_PLOT_FACTORS, SplitPlot, SplitPlotColumnNames, SplitPlotProblem, add_split_plot_worksheet,
    split_plot_run_choices, split_plot_runs,
};
use statlab_data::format::column_label;
use statlab_data::js::trim;
use statlab_data::parse::parse_number;
use statlab_data::worksheet::used_column_count;
use statlab_report::examples::recipe_texts::formula_message;
use statlab_report::i18n::designs as dd;
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::{Lang, Localized, strings as ui, translate};

use super::analyses::{hint, words};
use super::calc_tools::{count_all, fill_all, new_seed, same};
use super::doe_dialogs::{blocks_in, count_in, roman, short};
use super::tools::{Form, Tool, boxed, check, column_choice, column_picks, marked, pick, radios, text_box};

const LANGS: [Lang; 2] = [Lang::En, Lang::Es];

/// A whole number typed in a box, within its limits.
fn whole(tool: Tool, text: RwSignal<String>, low: usize, high: usize) -> Memo<Option<usize>> {
    let decimal = tool.regional.decimal;
    Memo::new(move |_| {
        text.with(|text| parse_number(trim(text), decimal))
            .filter(|value| value.fract() == 0.0 && *value >= low as f64 && *value <= high as f64)
            .map(|value| value as usize)
    })
}

/// The seed typed in a box.
fn seed_of(tool: Tool, text: RwSignal<String>) -> Memo<Option<f64>> {
    let decimal = tool.regional.decimal;
    Memo::new(move |_| text.with(|text| parse_number(trim(text), decimal)).filter(|seed| is_seed(*seed)))
}

fn seed_invalid(lang: Lang) -> String {
    translate(&ui::randomSeedInvalid, lang, &[("max", &(MAX_SEED as u64).to_string())])
}

fn seed_box(tool: Tool, text: RwSignal<String>, bad: Signal<bool>) -> AnyView {
    text_box(
        tool,
        words(tool, ui::randomSeed),
        text,
        move || Some(tool.t(ui::randomSeedHint)().to_owned()),
        bad,
        marked(false, bad),
        Some("numeric"),
    )
}

/// The preview at a dialog's foot: what is wrong, or what the design will be.
fn preview_box(tool: Tool, problem: Memo<Option<String>>, summary: impl Fn() -> String + Send + Sync + 'static) -> AnyView {
    view! {
        <div class="tool__preview-box">
            <span class="field__label">{tool.t(ui::preview)}</span>
            <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                {move || problem.get().unwrap_or_else(&summary)}
            </p>
        </div>
    }
    .into_any()
}

/// The factors as letters stand for them: "A Temperature, B Time".
fn lettered(names: &[String]) -> String {
    let letters = factor_letters(names.len());
    names
        .iter()
        .zip(letters)
        .map(|(name, letter)| if *name == letter { letter } else { format!("{letter} {name}") })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Up to a dozen terms by name, then "…".
fn listed(terms: &[Term], names: &[String]) -> String {
    let mut shown: Vec<String> = terms.iter().take(12).map(|term| term_name(term, names)).collect();
    if terms.len() > 12 {
        shown.push("…".to_owned());
    }
    shown.join(", ")
}

/// What an optimal design is chosen from: the settings and runs, and the model's terms.
type Chosen = (OptimalPlan, Vec<Term>);

/// The most levels each number's grid takes beside runs already done.
const MOST_GRID_LEVELS: usize = 21;

/// Stat › DOE › Optimal design.
pub(crate) fn optimal(tool: Tool) -> Form {
    let regional = tool.regional;
    let (least_factors, most) = (*OPTIMAL_FACTORS.start(), *OPTIMAL_FACTORS.end());
    let used: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let numeric: Vec<usize> = super::analyses::numeric_columns(&tool.worksheet().worksheet);
    let source = tool.start("source", "new");
    let factors_text = tool.start("factors", "3".to_owned());
    let rows: Vec<(RwSignal<String>, RwSignal<String>, RwSignal<bool>)> = factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("levels.{j}"), "-1; 0; 1".to_owned()),
                tool.start(format!("category.{j}"), false),
            )
        })
        .collect();
    let columns = tool.start("columns", Vec::<usize>::new());
    let categories = tool.start("categories", Vec::<usize>::new());
    let grid_text = tool.start("gridLevels", "3".to_owned());
    let kept = tool.start("kept", -1_i64);
    let mixture = tool.start("mixture", false);
    let condition = tool.start("condition", String::new());
    let model = tool.start("model", "quadratic");
    let terms_text = tool.start("terms", "A; B; A*B".to_owned());
    let block = tool.start("block", true);
    let criterion = tool.start("criterion", "d");
    let runs_text = tool.start("runs", "14".to_owned());
    let starts_text = tool.start("starts", "20".to_owned());
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());

    let k = whole(tool, factors_text, least_factors, most);
    let grid = whole(tool, grid_text, 2, MOST_GRID_LEVELS);
    let starts = whole(tool, starts_text, 1, MOST_STARTS);
    let seed = seed_of(tool, seed_text);
    let is_mixture = Memo::new(move |_| source.get() == "rows" && mixture.get());
    // The factors typed, or the place (from 1) of the first that cannot be read.
    let typed = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Vec<(String, OptimalLevels)>, usize> {
            let mut factors: Vec<(String, OptimalLevels)> = Vec::new();
            for (j, (name, text, category)) in rows.iter().take(k.get().unwrap_or(0)).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                match text.with(|text| read_levels(text, regional.decimal, category.get())) {
                    Some(levels) if !name.is_empty() && factors.iter().all(|(other, _)| *other != name) => factors.push((name, levels)),
                    _ => return Err(j + 1),
                }
            }
            Ok(factors)
        })
    };
    // The settings to choose among, or why there are none.
    let plan = Memo::new(move |_| -> Result<OptimalPlan, String> {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        let most_levels = MOST_LEVELS.to_string();
        let source = source.get();
        let planned = if source == "new" {
            if k.get().is_none() {
                return Err(say(dd::optFactorsHint, &[("max", &most.to_string())]));
            }
            let factors = typed.get().map_err(|n| say(dd::optLevelsInvalid, &[("n", &n.to_string()), ("max", &most_levels)]))?;
            condition.with(|condition| plan_new(factors, condition))
        } else {
            let columns = columns.get();
            if !OPTIMAL_FACTORS.contains(&columns.len()) {
                return Err(say(dd::optNoColumns, &[("max", &most.to_string())]));
            }
            let rows_are = if source == "done" {
                let Some(levels) = grid.get() else {
                    return Err(say(dd::optGridLevelsInvalid, &[("max", &MOST_GRID_LEVELS.to_string())]));
                };
                RowsAre::Done { levels }
            } else {
                RowsAre::Candidates { kept: usize::try_from(kept.get()).ok(), mixture: is_mixture.get() }
            };
            let condition = if source == "done" { condition.get() } else { String::new() };
            categories.with(|categories| plan_from_rows(&tool.worksheet().worksheet, &columns, categories, rows_are, &condition))
        };
        planned.map_err(|problem| match problem {
            PlanProblem::Levels(n) => {
                let name = columns.with(|columns| columns.get(n - 1).map(|&column| tool.column_title(column))).unwrap_or_default();
                say(dd::optColumnLevels, &[("name", &name), ("max", &most_levels)])
            }
            PlanProblem::Condition(error) => formula_message(&error, lang),
            PlanProblem::NoTest => ui::conditionNotLogical.get(lang).to_owned(),
            PlanProblem::TooMany(count) if source == "rows" => {
                say(dd::optTooManyRows, &[("count", &count_in(count, lang)), ("max", &count_in(MOST_ROWS, lang))])
            }
            PlanProblem::TooMany(count) => {
                say(dd::optTooManyPoints, &[("count", &count_in(count, lang)), ("max", &count_in(MOST_GRID, lang))])
            }
            PlanProblem::None if source == "new" => dd::optNoPoints.get(lang).to_owned(),
            PlanProblem::None if is_mixture.get() => dd::optNoMixtureRows.get(lang).to_owned(),
            PlanProblem::None if source == "done" && condition.with(|condition| !trim(condition).is_empty()) => {
                dd::optNoPoints.get(lang).to_owned()
            }
            PlanProblem::None => dd::optNoRows.get(lang).to_owned(),
            PlanProblem::Count(row) => say(dd::optKeptInvalid, &[("row", &row.to_string()), ("max", &MOST_OPTIMAL_RUNS.to_string())]),
        })
    });
    // The settings with the model's terms, or why there are none.
    let chosen = Memo::new(move |_| -> Result<Chosen, String> {
        let plan = plan.get()?;
        let lang = tool.lang.get();
        let codings = plan.codings();
        let mixture = is_mixture.get();
        let terms = match model.get() {
            "linear" => model_terms(OptimalModel::Linear, &codings, mixture),
            "interactions" => model_terms(OptimalModel::Interactions, &codings, mixture),
            "specialCubic" if mixture => model_terms(OptimalModel::SpecialCubic, &codings, mixture),
            "chosen" => {
                let names: Vec<String> = plan.factors.iter().map(|(name, _)| name.clone()).collect();
                let terms = terms_text
                    .with(|text| read_terms(text, &names, &codings))
                    .map_err(|term| translate(&dd::optTermsInvalid, lang, &[("term", &term), ("letters", &lettered(&names))]))?;
                if terms.is_empty() {
                    return Err(dd::optTermsNone.get(lang).to_owned());
                }
                terms
            }
            _ => model_terms(OptimalModel::Quadratic, &codings, mixture),
        };
        Ok((plan, terms))
    });
    // The design asked for, but for its runs, starts and seed.
    let asked = Memo::new(move |_| -> Option<OptimalDesign> {
        let (plan, terms) = chosen.get().ok()?;
        Some(OptimalDesign {
            factors: plan.codings(),
            mixture: is_mixture.get(),
            terms,
            block: block.get() && !plan.kept.is_empty(),
            candidates: plan.candidates.clone(),
            kept: plan.kept.clone(),
            runs: 1,
            criterion: if criterion.get() == "distance" { Criterion::Distance } else { Criterion::D },
            starts: 1,
            seed: 0,
        })
    });
    let coefficients = Memo::new(move |_| asked.with(|asked| asked.as_ref().map(OptimalDesign::coefficients)));
    let kept_runs = Memo::new(move |_| asked.with(|asked| asked.as_ref().map_or(0, |design| design.kept.len())));
    // The least runs to choose: runs kept may fix some of the coefficients already.
    let least =
        Memo::new(move |_| coefficients.get().map_or(1, |p| if criterion.get() == "distance" || kept_runs.get() > 0 { 1 } else { p }));
    let runs = whole(tool, runs_text, 1, MOST_OPTIMAL_RUNS);
    // A new model offers four runs more than its coefficients; a design with runs kept, four more.
    Effect::new(move |previous: Option<Option<(usize, bool)>>| {
        let now = coefficients.get().map(|p| (p, kept_runs.get() > 0));
        let before = previous.flatten();
        if let (Some(before), Some((p, kept))) = (before, now)
            && before != (p, kept)
        {
            runs_text.set(if kept { 4 } else { (p + 4).min(MOST_OPTIMAL_RUNS) }.to_string());
        }
        now.or(before)
    });
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
        if let Err(why) = chosen.get() {
            return Some(why);
        }
        let p = coefficients.get().unwrap_or(0);
        if p > MOST_COEFFICIENTS {
            return Some(say(dd::optTooManyCoefficients, &[("count", &p.to_string()), ("max", &MOST_COEFFICIENTS.to_string())]));
        }
        if runs.get().is_none_or(|runs| runs < least.get()) {
            return Some(say(
                dd::optRunsInvalid,
                &[("least", &least.get().to_string()), ("max", &MOST_OPTIMAL_RUNS.to_string()), ("coefficients", &p.to_string())],
            ));
        }
        if starts.get().is_none() {
            return Some(say(dd::optStartsInvalid, &[("max", &count_in(MOST_STARTS, lang))]));
        }
        seed.get().is_none().then(|| seed_invalid(lang))
    });
    // The column of times kept is no factor, and only a factor can be a category.
    Effect::new(move |_| {
        let kept = kept.get();
        if columns.with_untracked(|columns| columns.iter().any(|&column| column as i64 == kept)) {
            columns.update(|columns| columns.retain(|&column| column as i64 != kept));
        }
    });
    Effect::new(move |_| {
        let picked = columns.get();
        if categories.with_untracked(|categories| categories.iter().any(|column| !picked.contains(column))) {
            categories.update(|categories| categories.retain(|column| picked.contains(column)));
        }
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || problem.with(Option::is_none)),
        submit: Rc::new(move || {
            let (Ok((plan, terms)), Some(asked), Some(runs), Some(starts), Some(seed)) =
                (chosen.get_untracked(), asked.get_untracked(), runs.get_untracked(), starts.get_untracked(), seed.get_untracked())
            else {
                return;
            };
            let names: Vec<String> = plan.factors.iter().map(|(name, _)| name.clone()).collect();
            let design = OptimalDesign { runs, starts, seed: seed as u32, ..asked };
            let lang = tool.lang.get_untracked();
            let selection = match select_optimal(&design) {
                Ok(selection) => selection,
                Err(problem) => return tool.refuse(&refusal(&problem, &names, lang)),
            };
            let randomize = randomize.get_untracked();
            let rows = plan.runs(&selection.chosen, randomize, design.seed);
            let times = plan.times(&selection.chosen);
            let target = used_column_count(&tool.worksheet().worksheet);
            let columns = plan.columns();
            let last = target + 1 + columns.len() + usize::from(times.is_some()) + usize::from(!plan.kept.is_empty());
            let log = design_log(tool, &design, &selection, &names, rows.len(), (target, last), randomize);
            debug_assert_eq!(terms, design.terms);
            tool.apply(
                move |worksheet| {
                    let names = OptimalColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                        chosen: dd::optColumnChosen.get(lang),
                    };
                    add_optimal_worksheet(worksheet, &rows, &columns, times.clone(), &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let bad_row = Memo::new(move |_| typed.with(|typed| typed.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, levels, category) = rows[j];
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    let label = move |text: Localized| {
                        let n = n.clone();
                        move || tool.say(text, &[("n", &n)])
                    };
                    let category_label = label(dd::optCategoryN);
                    // Words are categories already.
                    let numbers = Memo::new(move |_| {
                        levels.with(|text| matches!(read_levels(text, regional.decimal, false), Some(OptimalLevels::Numeric { .. })))
                    });
                    view! {
                        <div class="tool__row">
                            {text_box(tool, label(dl::doeNameN), name, || None, bad, marked(false, bad), None)}
                            {text_box(tool, label(dl::genLevelsN), levels, || None, bad, marked(false, bad), None)}
                        </div>
                        {move || numbers.get().then(|| boxed(category_label.clone(), category))}
                    }
                }
            };
            let k_bad = Signal::derive(move || k.with(Option::is_none));
            let new_fields = move || {
                let factors_hint = move || Some(tool.say(dd::optFactorsHint, &[("max", &most.to_string())]));
                view! {
                    {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, k_bad, marked(false, k_bad), Some("numeric"))}
                    <fieldset class="field field--radios">
                        <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                        <span class="field__hint">{tool.t(dd::optFactorTableHint)}</span>
                        <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view.clone() />
                    </fieldset>
                }
                .into_any()
            };
            let fine = Signal::derive(|| false);
            let all = Signal::stored(used.clone());
            let all_numeric = Signal::stored(numeric.clone());
            // The factor columns that hold numbers.
            let numbers = {
                let numeric = numeric.clone();
                Signal::derive(move || {
                    columns.with(|columns| columns.iter().copied().filter(|column| numeric.contains(column)).collect::<Vec<_>>())
                })
            };
            let has_numbers = Memo::new(move |_| !is_mixture.get() && numbers.with(|numbers| !numbers.is_empty()));
            let row_fields = move |done: bool| {
                let bad = Signal::derive(move || !OPTIMAL_FACTORS.contains(&columns.with(Vec::len)));
                let grid_bad = Signal::derive(move || grid.with(Option::is_none));
                view! {
                    {column_picks(tool, words(tool, dd::optColumns), all, columns.into(), move |picked| columns.set(picked), hint(tool, dd::optColumnsHint), bad)}
                    {(!done).then(|| check(tool, dd::optMixture, mixture))}
                    {move || has_numbers.get().then(|| {
                        column_picks(tool, words(tool, dd::optCategories), numbers, categories.into(), move |picked| categories.set(picked), hint(tool, dd::optCategoriesHint), fine)
                    })}
                    {if done {
                        text_box(tool, words(tool, dd::optGridLevels), grid_text, move || Some(tool.t(dd::optGridLevelsHint)().to_owned()), grid_bad, marked(false, grid_bad), Some("numeric"))
                    } else {
                        column_choice(tool, words(tool, dd::optKept), all_numeric, kept.into(), move |column| kept.set(column), true, hint(tool, dd::optKeptHint))
                    }}
                }
                .into_any()
            };
            let models = move || {
                let mut options = vec![("linear", dd::optLinear), ("interactions", dd::optInteractions), ("quadratic", dd::optQuadratic)];
                if is_mixture.get() {
                    options.push(("specialCubic", dd::optSpecialCubic));
                }
                options.push(("chosen", dd::optChosen));
                radios(tool, "optimal-model", dd::optModel, &options, model)
            };
            let names = Memo::new(move |_| {
                plan.with(|plan| {
                    plan.as_ref().map(|plan| plan.factors.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>()).unwrap_or_default()
                })
            });
            let terms_hint = move || Some(tool.say(dd::optTermsHint, &[("letters", &names.with(|names| lettered(names)))]));
            let terms_bad = Signal::derive(move || plan.with(Result::is_ok) && chosen.with(Result::is_err));
            let has_kept = Memo::new(move |_| kept_runs.get() > 0);
            let runs_bad = Signal::derive(move || runs.get().is_none_or(|runs| runs < least.get()));
            let runs_hint = move || Some(tool.say(dd::optRunsHint, &[("least", &least.get().to_string())]));
            let starts_bad = Signal::derive(move || starts.with(Option::is_none));
            let starts_hint = move || Some(tool.say(dd::optStartsHint, &[("max", &count_in(MOST_STARTS, tool.lang.get()))]));
            let seed_bad = Signal::derive(move || seed.with(Option::is_none));
            let summary = move || {
                let Ok((plan, terms)) = chosen.get() else { return String::new() };
                let lang = tool.lang.get();
                let mut lines = vec![tool.say(
                    dd::optSummary,
                    &[
                        ("points", &count_in(plan.count(), lang)),
                        ("coefficients", &coefficients.get().unwrap_or(0).to_string()),
                        ("terms", &names.with(|names| listed(&terms, names))),
                    ],
                )];
                if !plan.kept.is_empty() {
                    lines.push(tool.say(dd::optSummaryKept, &[("kept", &count_in(plan.kept.len(), lang))]));
                }
                if is_mixture.get() {
                    lines.push(tool.t(dd::optSummaryMixture)().to_owned());
                }
                lines.push(tool.t(if is_mixture.get() { dd::optSummaryAnalyzeMixture } else { dd::optSummaryAnalyze })().to_owned());
                lines.join(" ")
            };
            let sources: &[(&'static str, Localized)] =
                &[("new", dd::optSourceNew), ("done", dd::optSourceDone), ("rows", dd::optSourceRows)];
            view! {
                {(!used.is_empty()).then(|| radios(tool, "optimal-source", dd::optSource, sources, source))}
                {move || match source.get() {
                    "new" => new_fields(),
                    source => row_fields(source == "done"),
                }}
                {move || (source.get() != "rows").then(|| {
                    text_box(tool, words(tool, dd::optCondition), condition, move || Some(tool.t(dd::optConditionHint)().to_owned()), fine, marked(false, fine), None)
                })}
                {models}
                {move || (model.get() == "chosen").then(|| text_box(tool, words(tool, dd::optTerms), terms_text, terms_hint, terms_bad, marked(true, terms_bad), None))}
                {move || has_kept.get().then(|| check(tool, dd::optBlock, block))}
                {radios(tool, "optimal-criterion", dd::optCriterion, &[("d", dd::optCriterionD), ("distance", dd::optCriterionDistance)], criterion)}
                {text_box(tool, words(tool, dd::optRuns), runs_text, runs_hint, runs_bad, marked(false, runs_bad), Some("numeric"))}
                {text_box(tool, words(tool, dd::optStarts), starts_text, starts_hint, starts_bad, marked(false, starts_bad), Some("numeric"))}
                {check(tool, dd::optRandomize, randomize)}
                {seed_box(tool, seed_text, seed_bad)}
                {preview_box(tool, problem, summary)}
            }
            .into_any()
        }),
    }
}

/// Why no design could be chosen, in words.
fn refusal(problem: &OptimalProblem, names: &[String], lang: Lang) -> String {
    let say = |text: Localized, vars: &[(&str, &str)]| translate(&text, lang, vars);
    match problem {
        OptimalProblem::Aliased(Some(term)) => say(dd::optAliased, &[("term", &term_name(term, names))]),
        OptimalProblem::Aliased(None) => say(dd::optAliasedConstant, &[]),
        OptimalProblem::TooFewPoints(count) => say(dd::optTooFewPoints, &[("count", &count.to_string())]),
        OptimalProblem::TooFewRuns(least) => say(dd::optTooFewRuns, &[("least", &least.to_string())]),
        _ => say(dd::optNoDesign, &[]),
    }
}

/// What the log says of a design chosen: its runs, its model and how good it is.
fn design_log(
    tool: Tool,
    design: &OptimalDesign,
    selection: &Selection,
    names: &[String],
    runs: usize,
    (first, last): (usize, usize),
    randomize: bool,
) -> super::tools::LogText {
    let regional = tool.regional;
    let number = |x: f64| short(x, regional);
    let percent = |x: f64| short((1e4 * x).round() / 100.0, regional);
    let measures = LANGS.map(|lang| match &selection.metrics {
        Some(m) => translate(
            &dd::optMeasures,
            lang,
            &[
                ("determinant", &number(m.determinant)),
                ("d", &percent(m.d_efficiency)),
                ("a", &percent(m.a_efficiency)),
                ("g", &percent(m.g_efficiency)),
                ("condition", &number(m.condition)),
                ("average", &number(m.average_leverage)),
                ("largest", &number(m.largest_leverage)),
                ("prediction", &number(m.prediction)),
            ],
        ),
        None => dd::optNoMeasures.get(lang).to_owned(),
    });
    let order = LANGS.map(|lang| {
        if randomize {
            translate(&dd::optLogRandom, lang, &[("seed", &design.seed.to_string())])
        } else {
            dl::doeLogStandard.get(lang).to_owned()
        }
    });
    fill_all(
        if design.criterion == Criterion::D { dd::optLogD } else { dd::optLogDistance },
        &[
            ("runs", count_all(runs as f64)),
            ("coefficients", count_all(design.coefficients() as f64)),
            ("terms", same(listed(&design.terms, names))),
            ("first", same(column_label(first, None))),
            ("last", same(column_label(last, None))),
            ("order", order),
            ("measures", measures),
            ("reached", count_all(selection.reached as f64)),
            ("starts", count_all(selection.starts as f64)),
        ],
    )
}

/// A factor's row in a two-level table: its name, its low level and its high one.
type LevelRow = (RwSignal<String>, RwSignal<String>, RwSignal<String>);

/// A row for every factor a design can have, so that what is typed survives fewer factors.
fn level_rows(tool: Tool, most: usize) -> Vec<LevelRow> {
    factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("low.{j}"), "-1".to_owned()),
                tool.start(format!("high.{j}"), "1".to_owned()),
            )
        })
        .collect()
}

/// The first k factors' names and levels, or the first one (from 1) whose are not usable.
fn level_table(tool: Tool, rows: &[LevelRow], k: Memo<Option<usize>>) -> Memo<Result<Vec<(String, FactorLevels)>, usize>> {
    let (rows, decimal) = (rows.to_vec(), tool.regional.decimal);
    Memo::new(move |_| {
        let mut factors: Vec<(String, FactorLevels)> = Vec::new();
        for (j, (name, low, high)) in rows.iter().take(k.get().unwrap_or(0)).enumerate() {
            let name = name.with(|name| trim(name).to_owned());
            let (low, high) = (low.with(|low| trim(low).to_owned()), high.with(|high| trim(high).to_owned()));
            let number = |text: &str| parse_number(text, decimal).filter(|value| value.is_finite());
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
}

/// A factor's three boxes, marked when its name or levels are not usable.
fn level_row(tool: Tool, (name, low, high): LevelRow, j: usize, bad: Signal<bool>) -> AnyView {
    let n = (j + 1).to_string();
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
    .into_any()
}

/// A box for a whole number, marked when it is not one within its limits.
fn count_box(tool: Tool, label: Localized, text: RwSignal<String>, value: Memo<Option<usize>>, hint: Option<Localized>) -> AnyView {
    let bad = Signal::derive(move || value.with(Option::is_none));
    text_box(tool, words(tool, label), text, move || hint.map(|hint| tool.t(hint)().to_owned()), bad, marked(false, bad), Some("numeric"))
}

/// Stat › DOE › Screening design › Create definitive screening design
/// (`statlab_data::doe_definitive`).
pub(crate) fn definitive(tool: Tool) -> Form {
    let (least, most) = (*DEFINITIVE_FACTORS.start(), *DEFINITIVE_FACTORS.end());
    let factors_text = tool.start("factors", "6".to_owned());
    let rows = level_rows(tool, most);
    let two: Vec<RwSignal<bool>> = (0..most).map(|j| tool.start(format!("two.{j}"), false)).collect();
    let fake_pairs = tool.start("fakePairs", 1usize);
    let blocks = tool.start("blocks", 1usize);
    let centers_text = tool.start("centers", "1".to_owned());
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let k = whole(tool, factors_text, least, most);
    let centers = whole(tool, centers_text, 1, MOST_CENTER_POINTS);
    let seed = seed_of(tool, seed_text);
    let levels = level_table(tool, &rows, k);
    // Each factor: a number run at three levels, or one of two levels only.
    let numeric = {
        let two = two.clone();
        Memo::new(move |_| {
            let ticked: Vec<bool> = two.iter().map(RwSignal::get).collect();
            levels.with(|levels| {
                let factors = levels.as_ref().map_or(&[][..], Vec::as_slice);
                factors.iter().zip(ticked).map(|((_, levels), two)| !two && !levels.is_text()).collect::<Vec<bool>>()
            })
        })
    };
    let order = Memo::new(move |_| {
        let design = Definitive {
            numeric: vec![true; k.get().unwrap_or(0)],
            fake_pairs: fake_pairs.get(),
            blocks: 1,
            centers: 1,
            randomize: false,
            seed: 0,
        };
        design.order()
    });
    Effect::new(move |_| {
        if !block_choices(order.get()).contains(&blocks.get_untracked()) {
            blocks.set(1);
        }
    });
    let plan = Memo::new(move |_| {
        Some(Definitive {
            numeric: numeric.get(),
            fake_pairs: fake_pairs.get(),
            blocks: blocks.get(),
            centers: centers.get()?,
            randomize: randomize.get(),
            seed: if randomize.get() { seed.get()? as u32 } else { 0 },
        })
    });
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| Some(translate(&text, lang, vars));
        if k.get().is_none() {
            return say(dd::dsdFactorsInvalid, &[("least", &least.to_string()), ("max", &most.to_string())]);
        }
        if let Err(n) = levels.get() {
            return say(dl::doeLevelsInvalid, &[("n", &n.to_string())]);
        }
        if centers.get().is_none() {
            return say(dd::dsdCentersInvalid, &[("max", &MOST_CENTER_POINTS.to_string())]);
        }
        if randomize.get() && seed.get().is_none() {
            return Some(seed_invalid(lang));
        }
        match plan.get().map(|plan| plan.check()) {
            Some(Ok(())) => None,
            Some(Err(DefinitiveProblem::Numeric)) => say(dd::dsdTooFewNumeric, &[("least", &LEAST_NUMERIC.to_string())]),
            _ => say(dd::dsdFactorsInvalid, &[("least", &least.to_string()), ("max", &most.to_string())]),
        }
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || problem.with(Option::is_none)),
        submit: Rc::new(move || {
            let (Some(plan), Ok(factors)) = (plan.get_untracked(), levels.get_untracked()) else { return };
            let Ok(runs) = definitive_runs(&plan) else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let log = fill_all(
                dd::dsdLog,
                &[
                    ("factors", count_all(factors.len() as f64)),
                    ("runs", count_all(runs.len() as f64)),
                    ("blocks", LANGS.map(|lang| blocks_in(plan.blocks, lang))),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 3 + factors.len(), None))),
                    ("order", order_words(plan.randomize, dl::doeLogRandom, plan.seed)),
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
                    add_design_worksheet(worksheet, &runs, &factors, &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let factors_hint = move || {
                let (least, max, numeric) = (least.to_string(), most.to_string(), LEAST_NUMERIC.to_string());
                Some(tool.say(dd::dsdFactorsHint, &[("least", &least), ("max", &max), ("numeric", &numeric)]))
            };
            let bad_row = Memo::new(move |_| levels.with(|levels| levels.as_ref().err().copied()));
            let row_view = {
                let (rows, two) = (rows.clone(), two.clone());
                move |j: usize| {
                    let n = (j + 1).to_string();
                    let bad = Signal::derive(move || bad_row.get() == Some(j + 1));
                    view! {
                        {level_row(tool, rows[j], j, bad)}
                        {boxed(move || tool.say(dd::dsdTwoN, &[("n", &n)]), two[j])}
                    }
                }
            };
            let extras = move || {
                let lang = tool.lang.get();
                (0..=MOST_FAKE_PAIRS)
                    .map(|pairs| {
                        let label = match pairs {
                            0 => dd::dsdExtraNone.get(lang).to_owned(),
                            pairs => translate(&dd::dsdExtraRuns, lang, &[("runs", &count_in(4 * pairs, lang))]),
                        };
                        (pairs, label)
                    })
                    .collect::<Vec<_>>()
            };
            let blocks_shown = move || {
                let lang = tool.lang.get();
                block_choices(order.get()).into_iter().map(|blocks| (blocks, blocks_in(blocks, lang))).collect::<Vec<_>>()
            };
            let paired = Memo::new(move |_| numeric.with(|numeric| numeric.contains(&false)));
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let summary = move || {
                let Some(plan) = plan.get() else { return String::new() };
                let lang = tool.lang.get();
                [
                    tool.say(
                        dd::dsdSummary,
                        &[
                            ("runs", &count_in(plan.runs(), lang)),
                            ("pairs", &count_in(plan.order(), lang)),
                            ("centers", &count_in(plan.blocks * plan.block_centers(), lang)),
                            ("blocks", &blocks_in(plan.blocks, lang)),
                            ("left", &count_in(plan.left(), lang)),
                        ],
                    ),
                    tool.t(if paired.get() { dd::dsdSummaryTwo } else { dd::dsdSummaryClear })().to_owned(),
                    tool.t(dd::dsdSummaryAnalyze)().to_owned(),
                ]
                .join(" ")
            };
            view! {
                {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{tool.t(dd::dsdFactorTableHint)}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {pick(tool, words(tool, dd::dsdExtra), extras, fake_pairs, move || Some(tool.t(dd::dsdExtraHint)().to_owned()))}
                {pick(tool, words(tool, dl::doeBlocks), blocks_shown, blocks, move || Some(tool.t(dl::doeBlocksHint)().to_owned()))}
                {move || if paired.get() {
                    count_box(tool, dd::dsdCentersPairs, centers_text, centers, Some(dd::dsdCentersPairsHint))
                } else {
                    count_box(tool, dd::dsdCenters, centers_text, centers, Some(dd::dsdCentersHint))
                }}
                {check(tool, dl::doeRandomize, randomize)}
                {seed_box(tool, seed_text, seed_bad)}
                {preview_box(tool, problem, summary)}
            }
            .into_any()
        }),
    }
}

/// The log's words on the order the runs come in.
fn order_words(randomize: bool, shuffled: Localized, seed: u32) -> [String; 2] {
    LANGS.map(
        |lang| {
            if randomize { translate(&shuffled, lang, &[("seed", &seed.to_string())]) } else { dl::doeLogStandard.get(lang).to_owned() }
        },
    )
}

/// Stat › DOE › Factorial design › Create split-plot design (`statlab_data::doe_split_plot`).
pub(crate) fn split_plot(tool: Tool) -> Form {
    let most = MOST_SPLIT_PLOT_FACTORS;
    let factors_text = tool.start("factors", "3".to_owned());
    let hard = tool.start("hard", 1usize);
    let rows = level_rows(tool, most);
    let runs = tool.start("runs", 8usize);
    let plots_text = tool.start("plots", "4".to_owned());
    let subplots_text = tool.start("subplots", "1".to_owned());
    let blocked = tool.start("blocked", false);
    let randomize = tool.start("randomize", true);
    let seed_text = RwSignal::new(new_seed().to_string());
    let k = whole(tool, factors_text, 2, most);
    let plots = whole(tool, plots_text, 1, MOST_REPLICATES);
    let subplots = whole(tool, subplots_text, 1, MOST_REPLICATES);
    let seed = seed_of(tool, seed_text);
    let levels = level_table(tool, &rows, k);
    let hard_choices = Memo::new(move |_| {
        let k = k.get().unwrap_or(2);
        HARD_FACTORS.filter(|&hard| !split_plot_run_choices(k, hard).is_empty()).collect::<Vec<usize>>()
    });
    let options = Memo::new(move |_| k.get().map(|k| split_plot_run_choices(k, hard.get())).unwrap_or_default());
    // The factors decide how many may be hard, and both which base designs there are: the largest of
    // up to 16 runs is offered first.
    Effect::new(move |_| {
        if let Some(&last) = hard_choices.get().last()
            && hard.get_untracked() > last
        {
            hard.set(last);
        }
    });
    Effect::new(move |_| {
        let options = options.get();
        if !options.contains(&runs.get_untracked())
            && let Some(&first) = options.iter().rfind(|&&runs| runs <= 16).or(options.first())
        {
            runs.set(first);
        }
    });
    let plan = Memo::new(move |_| {
        Some(SplitPlot {
            design: TwoLevel::of(k.get()?, runs.get())?,
            hard: hard.get(),
            plots: plots.get()?,
            subplots: subplots.get()?,
            blocked: blocked.get() && plots.get()? > 1,
            randomize: randomize.get(),
            seed: if randomize.get() { seed.get()? as u32 } else { 0 },
        })
    });
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let say = |text: Localized, vars: &[(&str, &str)]| Some(translate(&text, lang, vars));
        if k.get().is_none() {
            return say(dl::doeFactorsInvalid, &[("max", &most.to_string())]);
        }
        if let Err(n) = levels.get() {
            return say(dl::doeLevelsInvalid, &[("n", &n.to_string())]);
        }
        if plots.get().is_none() || subplots.get().is_none() {
            return say(dd::splReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]);
        }
        if randomize.get() && seed.get().is_none() {
            return Some(seed_invalid(lang));
        }
        match plan.get().map(|plan| plan.check()) {
            Some(Ok(())) => None,
            Some(Err(SplitPlotProblem::TooManyRuns)) => say(dl::doeTooManyRuns, &[("max", &count_in(MOST_DESIGN_RUNS, lang))]),
            Some(Err(SplitPlotProblem::Replicates)) => say(dd::splReplicatesInvalid, &[("max", &MOST_REPLICATES.to_string())]),
            _ => say(dd::splNoRuns, &[]),
        }
    });
    Form {
        wide: true,
        can_submit: Signal::derive(move || problem.with(Option::is_none)),
        submit: Rc::new(move || {
            let (Some(plan), Ok(factors)) = (plan.get_untracked(), levels.get_untracked()) else { return };
            let Ok(design_runs) = split_plot_runs(&plan) else { return };
            let lang = tool.lang.get_untracked();
            let target = used_column_count(&tool.worksheet().worksheet);
            let blocks = if plan.blocked { plan.plots } else { 1 };
            let log = fill_all(
                dd::splLog,
                &[
                    ("factors", count_all(factors.len() as f64)),
                    ("hard", count_all(plan.hard as f64)),
                    ("runs", count_all(design_runs.len() as f64)),
                    ("plots", count_all(plan.whole_plots() as f64)),
                    ("blocks", LANGS.map(|lang| blocks_in(blocks, lang))),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + 3 + factors.len(), None))),
                    ("order", order_words(plan.randomize, dd::splLogRandom, plan.seed)),
                ],
            );
            tool.apply(
                move |worksheet| {
                    let names = SplitPlotColumnNames {
                        standard: dl::doeColumnStandard.get(lang),
                        run: dl::doeColumnRun.get(lang),
                        blocks: dl::doeColumnBlocks.get(lang),
                        plots: dd::splColumnPlots.get(lang),
                    };
                    add_split_plot_worksheet(worksheet, &design_runs, &factors, &names)
                },
                log,
            );
        }),
        submit_label: None,
        body: Box::new(move || {
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let factors_hint = move || Some(tool.say(dl::doeFactorsHint, &[("max", &most.to_string())]));
            let bad_row = Memo::new(move |_| levels.with(|levels| levels.as_ref().err().copied()));
            // The factors' names as typed, or their letters: the hard ones, then the easy.
            let named = {
                let rows = rows.clone();
                Memo::new(move |_| {
                    let k = k.get().unwrap_or(0);
                    let letters = factor_letters(k);
                    let names: Vec<String> = rows
                        .iter()
                        .take(k)
                        .zip(letters)
                        .map(|((name, ..), letter)| name.with(|name| if trim(name).is_empty() { letter } else { trim(name).to_owned() }))
                        .collect();
                    let (hard, easy) = names.split_at(hard.get().min(names.len()));
                    (hard.join(", "), easy.join(", "))
                })
            };
            let row_view = {
                let rows = rows.clone();
                move |j: usize| level_row(tool, rows[j], j, Signal::derive(move || bad_row.get() == Some(j + 1)))
            };
            let hard_shown = move || hard_choices.get().into_iter().map(|hard| (hard, hard.to_string())).collect::<Vec<_>>();
            let runs_shown = move || {
                let (lang, k) = (tool.lang.get(), k.get().unwrap_or(0));
                options.get().into_iter().filter_map(|runs| Some((runs, runs_words(&TwoLevel::of(k, runs)?, lang)))).collect::<Vec<_>>()
            };
            let seed_bad = Signal::derive(move || randomize.get() && seed.with(Option::is_none));
            let summary = move || {
                let Some(plan) = plan.get() else { return String::new() };
                let lang = tool.lang.get();
                let letters = factor_letters(plan.design.k);
                let each = count_in(plan.plot_runs(), lang);
                let mut lines = vec![tool.say(
                    dd::splSummary,
                    &[
                        ("runs", &count_in(plan.whole_plots() * plan.plot_runs(), lang)),
                        ("plots", &count_in(plan.whole_plots(), lang)),
                        ("each", &each),
                        ("blocks", &blocks_in(if plan.blocked { plan.plots } else { 1 }, lang)),
                        ("hard", &named.with(|(hard, _)| hard.clone())),
                    ],
                )];
                lines.push(match plan.whole_left(2) {
                    0 => tool.t(dd::splSummaryNone)().to_owned(),
                    left => tool.say(dd::splSummaryLeft, &[("left", &count_in(left, lang))]),
                });
                if plan.design.p() > 0 {
                    let generators: Vec<String> = plan
                        .design
                        .generators
                        .iter()
                        .enumerate()
                        .map(|(g, &word)| format!("{} = {}", letters[plan.design.base + g], effect_name(word, &letters)))
                        .collect();
                    lines.push(tool.say(dd::splSummaryGenerators, &[("generators", &generators.join(", "))]));
                }
                let confounded: Vec<String> = plan.confounded(2).into_iter().map(|effect| effect_name(effect, &letters)).collect();
                if !confounded.is_empty() {
                    lines.push(tool.say(dd::splSummaryConfounded, &[("effects", &confounded.join(", "))]));
                }
                lines.push(tool.t(dd::splSummaryAnalyze)().to_owned());
                lines.join(" ")
            };
            view! {
                {text_box(tool, words(tool, dl::doeFactors), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                {pick(tool, words(tool, dd::splHard), hard_shown, hard, move || Some(tool.t(dd::splHardHint)().to_owned()))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{move || named.with(|(hard, easy)| tool.say(dd::splTableHint, &[("hard", hard), ("easy", easy)]))}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                {pick(tool, words(tool, dd::splRuns), runs_shown, runs, move || Some(tool.t(dl::doeRunsHint)().to_owned()))}
                {count_box(tool, dd::splPlots, plots_text, plots, Some(dd::splPlotsHint))}
                {count_box(tool, dd::splSubplots, subplots_text, subplots, None)}
                {check(tool, dd::splBlocked, blocked)}
                {check(tool, dd::splRandomize, randomize)}
                {seed_box(tool, seed_text, seed_bad)}
                {preview_box(tool, problem, summary)}
            }
            .into_any()
        }),
    }
}

/// A base design's runs in words: a full factorial, or a fraction with its resolution.
fn runs_words(design: &TwoLevel, lang: Lang) -> String {
    let count = count_in(design.runs(), lang);
    if design.p() == 0 {
        return translate(&dl::doeRunsFull, lang, &[("runs", &count)]);
    }
    let resolution = design.resolution().map(roman).unwrap_or_default();
    let fraction = (1usize << design.p()).to_string();
    translate(&dl::doeRunsFraction, lang, &[("runs", &count), ("fraction", &fraction), ("resolution", &resolution)])
}
