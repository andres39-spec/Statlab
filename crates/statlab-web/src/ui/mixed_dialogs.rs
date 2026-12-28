//! Stat › ANOVA › Mixed effects model (P11): a response, fixed factors, random factors and
//! covariates, which factor is nested in which, the terms (by order, or ticked one by one), how the
//! variances are estimated and the fixed terms tested, and what to report. The nesting's rows and
//! the ticked terms are the Expanded gage R&R dialog's too (`gage_expanded_dialogs.rs`).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::fit_regression::MOST_LEVELS;
use statlab_report::scripts::mixed_model::{enclosing, mixed_terms};

use super::analyses::{group_count, hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, level_of};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios};

/// The most terms ticked one by one, as the engine's.
const MOST_TERMS: usize = 60;

/// The most rows of nesting.
const MOST_NESTED: usize = 20;

/// One row of the nesting: a factor and the one it is nested in, −1 for none yet.
pub(crate) type NestedPair = (RwSignal<i64>, RwSignal<i64>);

/// The rows of nesting the settings hold, or a blank one.
pub(crate) fn nested_rows(tool: Tool) -> RwSignal<Vec<NestedPair>> {
    let pair = |factor: i64, within: i64| (RwSignal::new(factor), RwSignal::new(within));
    tool.start_from(vec![pair(-1, -1)], |saved| {
        let mut rows: Vec<NestedPair> = saved
            .get("nested")?
            .as_array()?
            .iter()
            .map(|each| Some(pair(each.get("factor")?.as_i64()?, each.get("within")?.as_i64()?)))
            .collect::<Option<_>>()?;
        if rows.is_empty() {
            rows.push(pair(-1, -1));
        }
        Some(rows)
    })
}

/// The pairs filled in, of the factors chosen, each once.
pub(crate) fn nested_pairs(rows: RwSignal<Vec<NestedPair>>, factors: &[usize]) -> Vec<(usize, usize)> {
    let known = |column: i64| usize::try_from(column).ok().filter(|column| factors.contains(column));
    let mut pairs = Vec::new();
    rows.with(|rows| {
        for (factor, within) in rows {
            if let (Some(factor), Some(within)) = (known(factor.get()), known(within.get()))
                && factor != within
                && !pairs.contains(&(factor, within))
            {
                pairs.push((factor, within));
            }
        }
    });
    pairs
}

/// The nesting as the settings hold it.
pub(crate) fn nested_settings(pairs: &[(usize, usize)]) -> Vec<Value> {
    pairs.iter().map(|(factor, within)| json!({ "factor": factor, "within": within })).collect()
}

/// The factors each factor is nested in, by their places in `factors`; none when one would be nested
/// in itself.
pub(crate) fn above_of(factors: &[usize], pairs: &[(usize, usize)]) -> Option<Vec<Vec<usize>>> {
    let place = |column: usize| factors.iter().position(|&factor| factor == column);
    let own: Vec<Vec<usize>> =
        factors.iter().map(|&factor| pairs.iter().filter(|pair| pair.0 == factor).filter_map(|pair| place(pair.1)).collect()).collect();
    enclosing(&own)
}

/// The terms of a model of these factors (and covariates, which come first), as columns.
fn terms_of(model: &str, covariates: &[usize], factors: &[usize], pairs: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let Some(above) = above_of(factors, pairs) else { return Vec::new() };
    let columns: Vec<usize> = covariates.iter().chain(factors).copied().collect();
    let terms = mixed_terms(model, covariates.len(), &above).unwrap_or_default();
    terms.into_iter().map(|term| term.into_iter().map(|f| columns[f]).collect()).collect()
}

/// The terms ticked one by one: those that could be in the model, and those that are.
#[derive(Clone, Copy)]
pub(crate) struct Ticked {
    /// Every term offered, the smaller first.
    pub offered: Memo<Vec<Vec<usize>>>,
    /// The terms ticked, some perhaps no longer offered.
    pub picked: RwSignal<Vec<Vec<usize>>>,
}

fn same(a: &[usize], b: &[usize]) -> bool {
    a.len() == b.len() && a.iter().all(|column| b.contains(column))
}

impl Ticked {
    /// The terms ticked among those offered, as the settings hold them.
    pub(crate) fn terms(self) -> Vec<Vec<usize>> {
        self.offered.with(|offered| {
            self.picked.with(|picked| offered.iter().filter(|term| picked.iter().any(|each| same(each, term))).cloned().collect())
        })
    }
}

/// The terms offered once the model is to be chosen: ticked, to begin with, as the factors' two-way
/// interactions would have them, the interaction of every factor left out unless `repeats` says that
/// each combination has readings of its own to spare. A covariate is offered with each fixed factor
/// too.
pub(crate) fn ticked(
    tool: Tool,
    model: RwSignal<&'static str>,
    factors: Memo<(Vec<usize>, Vec<usize>, Vec<usize>)>,
    pairs: Memo<Vec<(usize, usize)>>,
    repeats: bool,
) -> Ticked {
    let of = move |model: &str| {
        factors.with(|(fixed, random, covariates)| {
            let all: Vec<usize> = fixed.iter().chain(random).copied().collect();
            pairs.with(|pairs| {
                let mut terms = terms_of(model, covariates, &all, pairs);
                if model == "full" {
                    let nested_in_random = |f: usize| {
                        above_of(&all, pairs)
                            .and_then(|above| {
                                all.iter().position(|&g| g == f).map(|at| above[at].iter().any(|&g| random.contains(&all[g])))
                            })
                            .unwrap_or(true)
                    };
                    let crossed: Vec<Vec<usize>> = covariates
                        .iter()
                        .flat_map(|&x| fixed.iter().filter(|&&f| !nested_in_random(f)).map(move |&f| vec![x, f]))
                        .collect();
                    let at = terms.iter().position(|term| term.len() > 2).unwrap_or(terms.len());
                    terms.splice(at..at, crossed);
                }
                terms.truncate(MOST_TERMS);
                terms
            })
        })
    };
    let offered = Memo::new(move |_| of("full"));
    let picked = tool.start_from(Vec::<Vec<usize>>::new(), |saved| {
        saved
            .get("terms")?
            .as_array()?
            .iter()
            .map(|term| term.as_array()?.iter().map(|column| column.as_u64().map(|column| column as usize)).collect())
            .collect()
    });
    Effect::new(move |_| {
        if model.get() == "chosen" && picked.with_untracked(Vec::is_empty) {
            let mut terms = of("twoWay");
            let most = terms.iter().map(Vec::len).max().unwrap_or(1);
            if !repeats && most > 1 && factors.with_untracked(|(fixed, random, _)| fixed.len() + random.len()) == most {
                terms.retain(|term| term.len() < most);
            }
            picked.set(terms);
        }
    });
    Ticked { offered, picked }
}

/// The rows of nesting, shown once there are two factors.
pub(crate) fn nested_view(tool: Tool, rows: RwSignal<Vec<NestedPair>>, factors: Signal<Vec<usize>>, circular: Signal<bool>) -> AnyView {
    // A row added later belongs to the dialog, not to the add button.
    let owner = StoredValue::new(Owner::current());
    let several = Memo::new(move |_| factors.with(|factors| factors.len() > 1));
    let row = move |(i, (factor, within)): (usize, NestedPair)| {
        let n = (i + 1).to_string();
        let (n1, n2) = (n.clone(), n);
        let others = Signal::derive(move || {
            let chosen = factor.get();
            factors.with(|factors| factors.iter().copied().filter(|&column| column as i64 != chosen).collect::<Vec<_>>())
        });
        view! {
            <div class="tool__row">
                {column_choice(tool, move || tool.say(dl::mmNestedFactor, &[("n", &n1)]), factors, factor.into(), move |chosen| factor.set(chosen), true, None)}
                {column_choice(tool, move || tool.say(dl::mmNestedWithin, &[("n", &n2)]), others, within.into(), move |chosen| within.set(chosen), true, None)}
            </div>
        }
    };
    let shown = move || {
        several.get().then(|| {
            let can_add = Memo::new(move |_| rows.with(Vec::len) < MOST_NESTED);
            let hint = move || tool.t(if circular.get() { dl::mmNestedCircle } else { dl::mmNestedHint })();
            view! {
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::mmNested)}</legend>
                    <span class="field__hint">{hint}</span>
                    <For each=move || rows.get().into_iter().enumerate() key=|(i, _)| *i children=row />
                </fieldset>
                {move || {
                    can_add
                        .get()
                        .then(|| {
                            view! {
                                <button
                                    type="button"
                                    class="button"
                                    on:click=move |_| {
                                        let make = || (RwSignal::new(-1), RwSignal::new(-1));
                                        let added = owner.with_value(|owner| owner.as_ref().map_or_else(make, |owner| owner.with(make)));
                                        rows.update(|rows| rows.push(added));
                                    }
                                >
                                    {tool.t(dl::mmAddNested)}
                                </button>
                            }
                        })
                }}
            }
        })
    };
    view! { {shown} }.into_any()
}

/// The terms' check boxes, shown while the model is to be chosen.
pub(crate) fn ticked_view(tool: Tool, model: RwSignal<&'static str>, ticked: Ticked, usual: Localized) -> AnyView {
    let name = move |term: &[usize]| {
        let worksheet = &tool.worksheet().worksheet;
        term.iter().map(|&column| worksheet.columns[column].name.clone()).collect::<Vec<_>>().join(" * ")
    };
    let row = move |term: Vec<usize>| {
        let words = name(&term);
        let (of, to) = (term.clone(), term);
        let on = Signal::derive(move || ticked.picked.with(|picked| picked.iter().any(|each| same(each, &of))));
        view! {
            <label>
                <input
                    type="checkbox"
                    prop:checked=move || on.get()
                    on:change=move |event| {
                        let wanted = event_target_checked(&event);
                        ticked.picked.update(|picked| {
                            picked.retain(|each| !same(each, &to));
                            if wanted {
                                picked.push(to.clone());
                            }
                        });
                    }
                />
                {words}
            </label>
        }
    };
    let shown = move || {
        (model.get() == "chosen").then(|| {
            let none = Signal::derive(move || ticked.terms().is_empty());
            view! {
                <fieldset class="field field--radios field--nested">
                    <legend class="field__label">{tool.t(dl::mmTerms)}</legend>
                    <span class="field__hint">{move || tool.t(if none.get() { dl::mmTermsNone } else { usual })()}</span>
                    <For each=move || ticked.offered.get() key=Clone::clone children=row />
                </fieldset>
            }
        })
    };
    view! { {shown} }.into_any()
}

/// Stat › ANOVA › Mixed effects model.
pub(crate) fn mixed_model(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    let response = tool.start("response", initial.first().map_or(-1, |&index| index as i64));
    let fixed = tool.start("fixed", Vec::<usize>::new());
    let random = tool.start("random", Vec::<usize>::new());
    let covariates = tool.start("covariates", Vec::<usize>::new());
    let nested = nested_rows(tool);
    let model = tool.start("model", "twoWay");
    let method = tool.start("method", "reml");
    let test = tool.start("test", "kenwardRoger");
    let means = tool.start("means", true);
    let comparisons = tool.start("comparisons", true);
    let (level_text, level) = level_of(tool);
    let residuals = tool.start("residuals", true);
    let predict = tool.start("predict", false);
    let factors = Memo::new(move |_| (fixed.get(), random.get(), covariates.get()));
    let columns = Memo::new(move |_| factors.with(|(fixed, random, _)| fixed.iter().chain(random).copied().collect::<Vec<usize>>()));
    let pairs = Memo::new(move |_| columns.with(|columns| nested_pairs(nested, columns)));
    let circular = Signal::derive(move || columns.with(|columns| pairs.with(|pairs| above_of(columns, pairs).is_none())));
    let ticked = ticked(tool, model, factors, pairs, false);
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        fixed.with(|factors| {
            factors.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    });
    let none = Signal::derive(move || random.with(Vec::is_empty));
    let can_submit = Signal::derive(move || {
        response.get() >= 0
            && !none.get()
            && too_many.get().is_none()
            && !circular.get()
            && level.with(|(value, _)| value.is_some())
            && (model.get() != "chosen" || !ticked.terms().is_empty())
    });
    // A column chosen as the response leaves the others.
    Effect::new(move |_| {
        if let Ok(chosen) = usize::try_from(response.get()) {
            for picks in [fixed, random, covariates] {
                if picks.with_untracked(|picked| picked.contains(&chosen)) {
                    picks.update(|picked| picked.retain(|&column| column != chosen));
                }
            }
        }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "response": response.get_untracked(),
                "fixed": fixed.get_untracked(),
                "random": random.get_untracked(),
                "covariates": covariates.get_untracked(),
                "nested": nested_settings(&pairs.get_untracked()),
                "model": model.get_untracked(),
                "terms": if model.get_untracked() == "chosen" { untrack(|| ticked.terms()) } else { Vec::new() },
                "method": method.get_untracked(),
                "test": test.get_untracked(),
                "means": means.get_untracked(),
                "comparisons": comparisons.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "residuals": residuals.get_untracked(),
                "predict": predict.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let responses = Signal::stored(usable.clone());
            // Each list offers what the response and the other two lists have not taken.
            let left = move |columns: Vec<usize>, others: [RwSignal<Vec<usize>>; 2]| {
                Signal::derive(move || {
                    let response = response.get();
                    columns
                        .iter()
                        .copied()
                        .filter(|&index| index as i64 != response && !others.iter().any(|other| other.with(|other| other.contains(&index))))
                        .collect::<Vec<_>>()
                })
            };
            let fixed_hint: super::tools::Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(dl::mmFixedHint)().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let random_hint: super::tools::Hint =
                Some(Box::new(move || tool.t(if none.get() { dl::mmNoRandom } else { dl::mmRandomHint })().to_owned()));
            let many = Signal::derive(move || too_many.get().is_some());
            view! {
                {column_choice(tool, words(tool, dl::flResponse), responses, response.into(), move |chosen| response.set(chosen), false, hint(tool, dl::frResponseHint))}
                {column_picks(tool, words(tool, dl::mmFixed), left(all.clone(), [random, covariates]), fixed.into(), move |picked| fixed.set(picked), fixed_hint, many)}
                {column_picks(tool, words(tool, dl::mmRandom), left(all.clone(), [fixed, covariates]), random.into(), move |picked| random.set(picked), random_hint, none)}
                {column_picks(tool, words(tool, dl::gmCovariates), left(usable.clone(), [fixed, random]), covariates.into(), move |picked| covariates.set(picked), hint(tool, dl::gmCovariatesHint), Signal::stored(false))}
                {nested_view(tool, nested, columns.into(), circular)}
                {radios(tool, "mixed-model", dl::flModel, &[("main", dl::gmMain), ("twoWay", dl::gmTwoWay), ("full", dl::gmFull), ("chosen", dl::mmChosen)], model)}
                {ticked_view(tool, model, ticked, dl::mmTermsHint)}
                {radios(tool, "mixed-method", dl::mmMethod, &[("reml", dl::mmReml), ("ml", dl::mmMl)], method)}
                {radios(tool, "mixed-test", dl::mmTest, &[("kenwardRoger", dl::mmKenwardRoger), ("satterthwaite", dl::mmSatterthwaite)], test)}
                {check(tool, dl::mmMeans, means)}
                {check(tool, dl::mmComparisons, comparisons)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
                {check(tool, dl::flResiduals, residuals)}
                {check(tool, dl::frPredict, predict)}
            }
            .into_any()
        }),
    }
}
