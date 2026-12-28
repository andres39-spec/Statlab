//! Stat › ANOVA › MANOVA and the multivariate methods of P11: factor analysis, discriminant
//! analysis and correspondence analysis.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};
use statlab_report::scripts::correspondence::MOST_CATEGORIES;
use statlab_report::scripts::discriminant::MOST_GROUPS;
use statlab_report::scripts::fit_regression::MOST_LEVELS;
use statlab_report::scripts::graphs::group_index;

use super::analyses::{group_count, initial_columns, labelled_group_select, numeric_columns, words};
use super::association_dialogs::{Read, field_of, read};
use super::power_dialogs::read_list;
use super::sheet::natural_order;
use super::tools::{Form, Tool, check, column_choice, column_list, column_picks, empty, radios, text_box};

type Hint = Option<Box<dyn Fn() -> String + Send + Sync>>;

/// The columns with anything in them, numbers or text.
fn filled_columns(tool: Tool) -> Vec<usize> {
    let worksheet = &tool.worksheet().worksheet;
    worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
}

/// `columns` less those another list holds.
fn without(columns: Vec<usize>, others: [RwSignal<Vec<usize>>; 2]) -> Signal<Vec<usize>> {
    Signal::derive(move || {
        columns.iter().copied().filter(|index| others.iter().all(|other| other.with(|other| !other.contains(index)))).collect()
    })
}

/// The first of these columns with more than 50 groups: its name and how many.
fn too_many_levels(tool: Tool, chosen: RwSignal<Vec<usize>>) -> Memo<Option<(String, usize)>> {
    Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        chosen.with(|chosen| {
            chosen.iter().find_map(|&column| {
                let count = group_count(worksheet, column as i64);
                (count > MOST_LEVELS).then(|| (worksheet.columns[column].name.clone(), count))
            })
        })
    })
}

/// MANOVA: responses, factors, covariates, the model's terms and which tables to show.
pub(crate) fn manova(tool: Tool) -> Form {
    const MOST: usize = 20;
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all = filled_columns(tool);
    let responses = tool.start("responses", initial_columns(&usable, tool));
    let factors = tool.start("factors", Vec::<usize>::new());
    let covariates = tool.start("covariates", Vec::<usize>::new());
    let model = tool.start("model", "full");
    let means = tool.start("means", true);
    let anovas = tool.start("anovas", true);
    let matrices = tool.start("matrices", true);
    let too_many = too_many_levels(tool, factors);
    let none = Signal::derive(move || factors.with(Vec::is_empty));
    let wrong_count = Signal::derive(move || responses.with(|chosen| !(2..=MOST).contains(&chosen.len())));
    let can_submit = Signal::derive(move || !wrong_count.get() && !none.get() && too_many.get().is_none());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "responses": responses.get_untracked(),
                "factors": factors.get_untracked(),
                "covariates": covariates.get_untracked(),
                "model": model.get_untracked(),
                "means": means.get_untracked(),
                "anovas": anovas.get_untracked(),
                "matrices": matrices.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let response_columns = without(usable.clone(), [factors, covariates]);
            let factor_columns = without(all.clone(), [responses, covariates]);
            let covariate_columns = without(usable.clone(), [responses, factors]);
            let responses_hint: Hint =
                Some(Box::new(move || tool.t(if wrong_count.get() { dl::mvTwoResponses } else { dl::mvResponsesHint })().to_owned()));
            let factors_hint: Hint = Some(Box::new(move || {
                too_many.get().map_or_else(
                    || tool.t(if none.get() { dl::gmNoFactor } else { dl::gmFactorsHint })().to_owned(),
                    |(name, count)| {
                        tool.say(dl::frTooManyLevels, &[("name", &name), ("count", &count.to_string()), ("max", &MOST_LEVELS.to_string())])
                    },
                )
            }));
            let bad_factors = Signal::derive(move || none.get() || too_many.get().is_some());
            let covariates_hint: Hint = Some(Box::new(move || tool.t(dl::gmCovariatesHint)().to_owned()));
            view! {
                {column_picks(tool, words(tool, dl::mvResponses), response_columns, responses.into(), move |picked| responses.set(picked), responses_hint, wrong_count)}
                {column_picks(tool, words(tool, dl::gmFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {column_picks(tool, words(tool, dl::gmCovariates), covariate_columns, covariates.into(), move |picked| covariates.set(picked), covariates_hint, Signal::stored(false))}
                {radios(tool, "manova-model", dl::flModel, &[("main", dl::gmMain), ("twoWay", dl::gmTwoWay), ("full", dl::gmFull)], model)}
                {check(tool, dl::mvMeans, means)}
                {check(tool, dl::mvAnovas, anovas)}
                {check(tool, dl::mvMatrices, matrices)}
            }
            .into_any()
        }),
    }
}

/// Factor analysis: the columns and what they hold, the extraction, how many factors, the rotation
/// and what to list.
pub(crate) fn factor(tool: Tool) -> Form {
    const MOST: usize = 50;
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let source = tool.start("source", "data");
    let n_text = tool.start("n", String::new());
    let n = read(tool, n_text, |n| (3.0..=1e15).contains(&n) && n.fract() == 0.0, dl::faNInvalid);
    let matrix = tool.start("matrix", "correlation");
    let method = tool.start("method", "principal");
    let factors_text = tool.start("factors", String::new());
    let factors = read(tool, factors_text, |k| (1.0..=MOST as f64).contains(&k) && k.fract() == 0.0, dl::faFactorsInvalid);
    let rotation = tool.start("rotation", "varimax");
    let gamma_text = tool.start("gamma", String::new());
    let gamma = read(tool, gamma_text, |gamma| (0.0..=10.0).contains(&gamma), dl::faGammaInvalid);
    let normalize = tool.start("normalize", true);
    let sort = tool.start("sort", false);
    let residuals = tool.start("residuals", false);
    let scores = tool.start("scores", false);
    let wrong_count = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty() && !(3..=MOST).contains(&chosen.len())));
    // The number of factors against the columns chosen and the extraction.
    let checked = Memo::new(move |_| -> Read {
        let (value, problem) = factors.get();
        let p = chosen.with(Vec::len);
        let Some(k) = value.filter(|_| problem.is_none() && p >= 3) else { return (value, problem) };
        let k = k as usize;
        if method.get() == "ml" {
            let most = (1..p).take_while(|m| (p - m).pow(2) >= p + m).last().unwrap_or(1);
            if k > most {
                return (None, Some(tool.say(dl::faFactorsMl, &[("most", &most.to_string()), ("p", &p.to_string())])));
            }
        }
        if k > p { (None, Some(tool.t(dl::faFactorsInvalid)().to_owned())) } else { (value, None) }
    });
    let typed = Signal::derive(move || source.get() == "matrix");
    let orthomax = Signal::derive(move || rotation.get() == "orthomax");
    let can_submit = Signal::derive(move || {
        (3..=MOST).contains(&chosen.with(Vec::len))
            && checked.with(|(_, problem)| problem.is_none())
            && (!typed.get() || n.with(|(_, problem)| problem.is_none()))
            && (!orthomax.get() || gamma.with(|(value, _)| value.is_some()))
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "source": source.get_untracked(),
                "n": typed.get_untracked().then(|| n.get_untracked().0).flatten(),
                "matrix": matrix.get_untracked(),
                "method": method.get_untracked(),
                "factors": checked.get_untracked().0,
                "rotation": rotation.get_untracked(),
                "gamma": orthomax.get_untracked().then(|| gamma.get_untracked().0).flatten(),
                "normalize": normalize.get_untracked(),
                "sort": sort.get_untracked(),
                "residuals": residuals.get_untracked(),
                "scores": scores.get_untracked() && !typed.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns_hint: Hint =
                Some(Box::new(move || tool.t(if wrong_count.get() { dl::faThreeColumns } else { dl::faColumnsHint })().to_owned()));
            view! {
                {column_list(tool, words(tool, dl::pcaColumns), usable.clone(), chosen, columns_hint, wrong_count)}
                {radios(tool, "factor-source", dl::faSource, &[("data", dl::faData), ("matrix", dl::faTyped)], source)}
                {move || typed.get().then(|| field_of(tool, dl::faN, n_text, n, Some(dl::faNHint), false))}
                {radios(tool, "factor-matrix", dl::pcaMatrix, &[("correlation", dl::pcaCorrelation), ("covariance", dl::pcaCovariance)], matrix)}
                {radios(tool, "factor-method", dl::faMethod, &[("principal", dl::faPrincipal), ("ml", dl::faMl)], method)}
                {field_of(tool, dl::faFactors, factors_text, checked, Some(dl::faFactorsHint), false)}
                {radios(
                    tool,
                    "factor-rotation",
                    dl::faRotation,
                    &[
                        ("varimax", dl::faVarimax),
                        ("quartimax", dl::faQuartimax),
                        ("equimax", dl::faEquimax),
                        ("orthomax", dl::faOrthomax),
                        ("none", dl::faNone),
                    ],
                    rotation,
                )}
                {move || orthomax.get().then(|| field_of(tool, dl::faGamma, gamma_text, gamma, None, true))}
                {move || (rotation.get() != "none").then(|| check(tool, dl::faNormalize, normalize))}
                {check(tool, dl::faSort, sort)}
                {check(tool, dl::faResiduals, residuals)}
                {move || (!typed.get()).then(|| check(tool, dl::pcaScores, scores))}
            }
            .into_any()
        }),
    }
}

/// Discriminant analysis: the known groups, the predictors, the rule, the prior probabilities and
/// what to list.
pub(crate) fn discriminant(tool: Tool) -> Form {
    const MOST: usize = 50;
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let groups = tool.start("groups", -1_i64);
    let chosen = tool.start("predictors", initial_columns(&usable, tool));
    let method = tool.start("method", "linear");
    let prior = tool.start("prior", "equal");
    let priors_text = tool.start("priors", String::new());
    let priors = read_list(tool, priors_text, |p| p > 0.0 && p.is_finite(), dl::daPriorsPositive);
    let cross = tool.start("cross", true);
    let every = tool.start("every", false);
    let summary = tool.start("summary", false);
    let count = Memo::new(move |_| group_count(&tool.worksheet().worksheet, groups.get()));
    // One prior for each group.
    let checked = Memo::new(move |_| -> (Option<Vec<f64>>, Option<String>) {
        let (values, problem) = priors.get();
        match &values {
            Some(given) if given.len() != count.get() && count.get() >= 2 => {
                (None, Some(tool.say(dl::daPriorsCount, &[("count", &count.get().to_string())])))
            }
            _ => (values, problem),
        }
    });
    let given = Signal::derive(move || prior.get() == "given");
    let wrong_count = Signal::derive(move || chosen.with(|chosen| chosen.len() > MOST));
    let can_submit = Signal::derive(move || {
        (2..=MOST_GROUPS).contains(&count.get())
            && chosen.with(|chosen| (1..=MOST).contains(&chosen.len()) && !chosen.contains(&(groups.get().max(0) as usize)))
            && (!given.get() || checked.with(|(values, _)| values.is_some()))
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "groups": groups.get_untracked(),
                "predictors": chosen.get_untracked(),
                "method": method.get_untracked(),
                "prior": prior.get_untracked(),
                "priors": given.get_untracked().then(|| checked.get_untracked().0).flatten(),
                "cross": cross.get_untracked(),
                "every": every.get_untracked(),
                "summary": summary.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let numeric = usable.clone();
            let predictors = Signal::derive(move || {
                let group = groups.get();
                numeric.iter().copied().filter(|&index| index as i64 != group).collect::<Vec<_>>()
            });
            let predictors_hint: Hint =
                Some(Box::new(move || tool.t(if wrong_count.get() { dl::daTooMany } else { dl::daPredictorsHint })().to_owned()));
            // The groups as the priors are given for them.
            let priors_hint = move || {
                checked.with(|(_, problem)| problem.clone()).or_else(|| {
                    let names = group_names(tool, groups.get(), MOST_GROUPS);
                    Some(tool.say(dl::daPriorsHint, &[("groups", &names.join("; "))]))
                })
            };
            let priors_bad = Signal::derive(move || checked.with(|(_, problem)| problem.is_some()));
            view! {
                {labelled_group_select(tool, dl::daGroups, Vec::new, groups, MOST_GROUPS, move || tool.t(dl::daGroupsHint)().to_owned())}
                {column_picks(tool, words(tool, dl::daPredictors), predictors, chosen.into(), move |picked| chosen.set(picked), predictors_hint, wrong_count)}
                {radios(tool, "discriminant-method", dl::daMethod, &[("linear", dl::daLinear), ("quadratic", dl::daQuadratic)], method)}
                {radios(
                    tool,
                    "discriminant-prior",
                    dl::daPrior,
                    &[("equal", dl::daEqual), ("proportional", dl::daProportional), ("given", dl::daGiven)],
                    prior,
                )}
                {move || {
                    given.get().then(|| {
                        text_box(tool, words(tool, dl::daPriors), priors_text, priors_hint, priors_bad, || "field--nested".to_owned(), None)
                    })
                }}
                {check(tool, dl::daCross, cross)}
                {check(tool, dl::daEvery, every)}
                {check(tool, dl::daSummary, summary)}
            }
            .into_any()
        }),
    }
}

/// Correspondence analysis: a table made from two columns of categories, one typed in columns of
/// counts, or several columns of categories, with the supplementary ones, the axes and the map.
pub(crate) fn correspondence(tool: Tool) -> Form {
    const MOST: usize = 50;
    let used = filled_columns(tool);
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let data = tool.start("data", "raw");
    let rows = tool.start("rowVariable", -1_i64);
    let columns = tool.start("columnVariable", -1_i64);
    let frequencies = tool.start("frequencies", -1_i64);
    let counts = tool.start("counts", Vec::<usize>::new());
    let variables = tool.start("variables", Vec::<usize>::new());
    let extra_variables = tool.start("extraVariables", Vec::<usize>::new());
    let extra_rows = tool.start("extraRows", String::new());
    let extra_columns = tool.start("extraColumns", String::new());
    let components_text = tool.start("components", "2".to_owned());
    let components = read(tool, components_text, |k| (1.0..=10.0).contains(&k) && k.fract() == 0.0, dl::caComponentsRange);
    let map = tool.start("map", "symmetric");
    let tables = tool.start("tables", false);
    let source = move |value: &'static str| data.get() == value;
    // A column with more categories than the analysis takes.
    let too_many = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let chosen: Vec<i64> = match data.get() {
            "raw" => vec![rows.get(), columns.get()],
            "multiple" => variables.get().into_iter().chain(extra_variables.get()).map(|column| column as i64).collect(),
            _ => Vec::new(),
        };
        chosen.into_iter().find_map(|column| {
            let count = group_count(worksheet, column);
            let name = || worksheet.columns[column as usize].name.clone();
            (count > MOST_CATEGORIES).then(|| {
                tool.say(dl::caTooMany, &[("name", &name()), ("count", &count.to_string()), ("max", &MOST_CATEGORIES.to_string())])
            })
        })
    });
    let same = Signal::derive(move || {
        let (rows, columns, weights) = (rows.get(), columns.get(), frequencies.get());
        source("raw") && ((rows >= 0 && rows == columns) || (weights >= 0 && (weights == rows || weights == columns)))
    });
    // A supplementary row or column that is not in the table.
    let unknown = move |text: RwSignal<String>, across: bool| {
        Memo::new(move |_| {
            let names: Vec<String> = match (data.get(), across) {
                ("raw", true) => group_names(tool, rows.get(), MOST_CATEGORIES),
                ("raw", false) => group_names(tool, columns.get(), MOST_CATEGORIES),
                ("table", true) if rows.get() >= 0 => group_names(tool, rows.get(), MOST_CATEGORIES),
                ("table", false) => {
                    let worksheet = &tool.worksheet().worksheet;
                    counts.with(|counts| counts.iter().map(|&column| worksheet.columns[column].name.trim().to_owned()).collect())
                }
                _ => return None,
            };
            let missing = text.with(|text| {
                let given = text.split(';').map(str::trim).filter(|name| !name.is_empty());
                given.filter(|name| !names.iter().any(|own| own.trim() == *name)).map(str::to_owned).next()
            });
            missing.map(|name| tool.say(dl::caUnknown, &[("name", &name)]))
        })
    };
    let (unknown_row, unknown_column) = (unknown(extra_rows, true), unknown(extra_columns, false));
    let can_submit = Signal::derive(move || {
        let whole = match data.get() {
            "raw" => rows.get() >= 0 && columns.get() >= 0 && !same.get(),
            "table" => counts.with(|counts| (2..=MOST_CATEGORIES).contains(&counts.len())),
            _ => variables.with(|chosen| (2..=MOST).contains(&chosen.len())) && extra_variables.with(|chosen| chosen.len() <= MOST),
        };
        let extras = source("multiple") || unknown_row.with(Option::is_none) && unknown_column.with(Option::is_none);
        whole && extras && too_many.with(Option::is_none) && components.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let data = data.get_untracked();
            let of = |here: bool, column: RwSignal<i64>| if here { column.get_untracked().max(-1) } else { -1 };
            let list = |here: bool, columns: RwSignal<Vec<usize>>| if here { columns.get_untracked() } else { Vec::new() };
            let names = |text: RwSignal<String>| if data == "multiple" { String::new() } else { text.get_untracked().trim().to_owned() };
            tool.run(json!({
                "data": data,
                "rowVariable": of(data != "multiple", rows),
                "columnVariable": of(data == "raw", columns),
                "frequencies": of(data != "table", frequencies),
                "counts": list(data == "table", counts),
                "variables": list(data == "multiple", variables),
                "extraVariables": list(data == "multiple", extra_variables),
                "extraRows": names(extra_rows),
                "extraColumns": names(extra_columns),
                "components": components.get_untracked().0,
                "map": map.get_untracked(),
                "tables": tables.get_untracked(),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if used.is_empty() {
                return empty(tool, dl::qtNoColumns);
            }
            let all = Signal::stored(used.clone());
            let numbers = Signal::stored(numeric.clone());
            let hint = move |usual: Localized| -> Hint {
                Some(Box::new(move || {
                    let wrong = if same.get() { Some(tool.t(dl::tablesSame)().to_owned()) } else { too_many.get() };
                    wrong.unwrap_or_else(|| tool.t(usual)().to_owned())
                }))
            };
            let plain = move |usual: Localized| -> Hint { Some(Box::new(move || tool.t(usual)().to_owned())) };
            let free = [variables, extra_variables];
            let used = used.clone();
            view! {
                {radios(
                    tool,
                    "correspondence-data",
                    dl::caData,
                    &[("raw", dl::caRaw), ("table", dl::caTable), ("multiple", dl::caMultiple)],
                    data,
                )}
                {move || match data.get() {
                    "raw" => view! {
                        {column_choice(tool, words(tool, dl::caRows), all, rows.into(), move |chosen| rows.set(chosen), false, hint(dl::caRowsHint))}
                        {column_choice(tool, words(tool, dl::caColumns), all, columns.into(), move |chosen| columns.set(chosen), false, hint(dl::caColumnsHint))}
                        {column_choice(tool, words(tool, dl::caFrequencies), numbers, frequencies.into(), move |chosen| frequencies.set(chosen), true, hint(dl::caFrequenciesHint))}
                    }.into_any(),
                    "table" => view! {
                        {column_choice(tool, words(tool, dl::caNames), all, rows.into(), move |chosen| rows.set(chosen), true, plain(dl::caNamesHint))}
                        {column_picks(tool, words(tool, dl::caCounts), numbers, counts.into(), move |picked| counts.set(picked), plain(dl::caCountsHint), Signal::stored(false))}
                    }.into_any(),
                    _ => view! {
                        {column_picks(tool, words(tool, dl::caVariables), without(used.clone(), [free[1], free[1]]), variables.into(), move |picked| variables.set(picked), hint(dl::caVariablesHint), Signal::derive(move || too_many.with(Option::is_some)))}
                        {column_picks(tool, words(tool, dl::caExtraVariables), without(used.clone(), [free[0], free[0]]), extra_variables.into(), move |picked| extra_variables.set(picked), plain(dl::caExtraVariablesHint), Signal::stored(false))}
                        {column_choice(tool, words(tool, dl::caFrequencies), numbers, frequencies.into(), move |chosen| frequencies.set(chosen), true, plain(dl::caFrequenciesHint))}
                    }.into_any(),
                }}
                {move || (data.get() != "multiple").then(|| {
                    let named = move |problem: Memo<Option<String>>| {
                        move || problem.get().or_else(|| Some(tool.t(dl::caExtraHint)().to_owned()))
                    };
                    view! {
                        {text_box(tool, words(tool, dl::caExtraRows), extra_rows, named(unknown_row), Signal::derive(move || unknown_row.with(Option::is_some)), String::new, None)}
                        {text_box(tool, words(tool, dl::caExtraColumns), extra_columns, named(unknown_column), Signal::derive(move || unknown_column.with(Option::is_some)), String::new, None)}
                    }
                })}
                {field_of(tool, dl::caComponents, components_text, components, Some(dl::caComponentsHint), true)}
                {move || (data.get() != "multiple").then(|| view! {
                    {radios(
                        tool,
                        "correspondence-map",
                        dl::caMap,
                        &[("symmetric", dl::caSymmetric), ("rows", dl::caRowMap), ("columns", dl::caColumnMap)],
                        map,
                    )}
                    {check(tool, dl::caTables, tables)}
                })}
            }
            .into_any()
        }),
    }
}

/// The first `most` groups of a column as the analysis orders them.
fn group_names(tool: Tool, column: i64, most: usize) -> Vec<String> {
    let Ok(column) = usize::try_from(column) else { return Vec::new() };
    let natural = natural_order();
    group_index(&tool.worksheet().worksheet, Some(column), tool.regional, &natural)
        .map(|index| index.labels.into_iter().take(most).collect())
        .unwrap_or_default()
}
