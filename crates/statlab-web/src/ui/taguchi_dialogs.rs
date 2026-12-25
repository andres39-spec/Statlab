//! Stat › DOE › Taguchi design: Create Taguchi design (an orthogonal array with each factor's name,
//! levels and column, written into new columns in the array's order of runs) and Analyze Taguchi
//! design (signal-to-noise ratios, means and standard deviations by level, and their linear models).

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::doe_design::{FactorLevels, factor_letters};
use statlab_data::doe_taguchi::{TaguchiArray, add_taguchi_worksheet, interaction_columns};
use statlab_data::format::column_label;
use statlab_data::js::trim;
use statlab_data::parse::parse_number;
use statlab_data::worksheet::{Value, used_column_count};
use statlab_report::i18n::dialogs as dl;
use statlab_report::i18n::{Localized, translate};
use statlab_report::scripts::taguchi::{MOST_FACTORS, MOST_RESPONSES};

use super::analyses::{initial_columns, numeric_columns, words};
use super::calc_tools::{count_all, fill_all, same};
use super::doe_dialogs::listed_levels;
use super::gage_dialogs::{number_box, number_reader, required};
use super::tools::{Form, Tool, choice, column_picks, empty, marked, radios, text_box};

/// One factor's row: its name, levels and array column (from 1) as typed.
type Row = (RwSignal<String>, RwSignal<String>, RwSignal<String>);

/// A factor ready to write: its name, its levels and its column of the array (from 0).
type Factor = (String, Vec<Value>, usize);

/// The usual levels for a column of `count` levels: 1; 2; …
fn default_levels(count: usize) -> String {
    (1..=count).map(|level| level.to_string()).collect::<Vec<_>>().join("; ")
}

pub(crate) fn create(tool: Tool) -> Form {
    let regional = tool.regional;
    let most = TaguchiArray::ALL.iter().map(|array| array.columns()).max().unwrap_or(1);
    let array_key = tool.start("array", TaguchiArray::L8.key());
    let array = Memo::new(move |_| TaguchiArray::parse(array_key.get()).unwrap_or(TaguchiArray::L8));
    let factors_text = tool.start("factors", "3".to_owned());
    let rows: Vec<Row> = factor_letters(most)
        .into_iter()
        .enumerate()
        .map(|(j, letter)| {
            (
                tool.start(format!("name.{j}"), letter),
                tool.start(format!("levels.{j}"), "1; 2".to_owned()),
                tool.start(format!("column.{j}"), (j + 1).to_string()),
            )
        })
        .collect();
    // A new array resets each factor's column and levels to the array's own.
    {
        let rows = rows.clone();
        Effect::new(move |previous: Option<TaguchiArray>| {
            let now = array.get();
            if previous.is_some_and(|previous| previous != now) {
                let levels = now.levels();
                for (j, (_, text, column)) in rows.iter().enumerate() {
                    column.set((j + 1).to_string());
                    text.set(default_levels(levels.get(j).copied().unwrap_or(2)));
                }
            }
            now
        });
    }
    let k = Memo::new(move |_| {
        factors_text
            .with(|text| parse_number(trim(text), regional.decimal))
            .filter(|value| value.fract() == 0.0 && *value >= 1.0 && *value <= array.get().columns() as f64)
            .map(|value| value as usize)
    });
    let factors = {
        let rows = rows.clone();
        Memo::new(move |_| -> Result<Vec<Factor>, usize> {
            let levels = array.get().levels();
            let mut out: Vec<Factor> = Vec::new();
            for (j, (name, text, column)) in rows.iter().take(k.get().unwrap_or(0)).enumerate() {
                let name = name.with(|name| trim(name).to_owned());
                let column = column
                    .with(|text| parse_number(trim(text), regional.decimal))
                    .filter(|c| c.fract() == 0.0 && *c >= 1.0 && *c <= levels.len() as f64)
                    .map(|c| c as usize - 1);
                let listed = text.with(|text| listed_levels(text, regional.decimal));
                match (column, listed) {
                    (Some(column), Some(FactorLevels::Listed(values)))
                        if !name.is_empty()
                            && values.len() == levels[column]
                            && out.iter().all(|(other, _, used)| *other != name && *used != column) =>
                    {
                        out.push((name, values, column));
                    }
                    _ => return Err(j + 1),
                }
            }
            Ok(out)
        })
    };
    let problem = Memo::new(move |_| {
        let lang = tool.lang.get();
        let columns = array.get().columns().to_string();
        if k.get().is_none() {
            return Some(translate(&dl::tagFactorCountInvalid, lang, &[("max", &columns)]));
        }
        if let Err(n) = factors.get() {
            // The level counts the array's columns have, such as 2 / 3 for a mixed array.
            let mut counts = array.get().levels();
            counts.sort_unstable();
            counts.dedup();
            let wanted = counts.iter().map(usize::to_string).collect::<Vec<_>>().join(" / ");
            return Some(translate(&dl::tagRowInvalid, lang, &[("n", &n.to_string()), ("max", &columns), ("levels", &wanted)]));
        }
        None
    });
    let ready = Memo::new(move |_| if problem.with(Option::is_some) { None } else { factors.get().ok() });
    Form {
        wide: true,
        can_submit: Signal::derive(move || ready.with(Option::is_some)),
        submit: Rc::new(move || {
            let Some(factors) = ready.get_untracked() else { return };
            let array = array.get_untracked();
            let table = array.table();
            let target = used_column_count(&tool.worksheet().worksheet);
            let log = fill_all(
                dl::tagLog,
                &[
                    ("array", same(array.label().to_owned())),
                    ("factors", count_all(factors.len() as f64)),
                    ("runs", count_all(array.runs() as f64)),
                    ("first", same(column_label(target, None))),
                    ("last", same(column_label(target + factors.len() - 1, None))),
                ],
            );
            tool.apply(move |worksheet| add_taguchi_worksheet(worksheet, &table, &factors), log);
        }),
        submit_label: None,
        body: Box::new(move || {
            let options =
                move || TaguchiArray::ALL.iter().map(|a| (a.key(), Localized { en: a.label(), es: a.label() })).collect::<Vec<_>>();
            let factors_hint = move || Some(tool.say(dl::tagFactorCountHint, &[("max", &array.get().columns().to_string())]));
            let factors_bad = Signal::derive(move || k.with(Option::is_none));
            let bad_row = Memo::new(move |_| factors.with(|f| f.as_ref().err().copied()));
            let row_view = {
                let rows = rows.clone();
                move |j: usize| {
                    let (name, text, column) = rows[j];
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
                            {text_box(tool, label(dl::tagColumnN), column, || None, bad, marked(false, bad), Some("numeric"))}
                        </div>
                    }
                }
            };
            let preview = move || problem.get().unwrap_or_else(|| summary(tool, array.get(), factors.get().unwrap_or_default()));
            view! {
                {choice(tool, dl::tagArray, options, array_key.into(), move |key| array_key.set(key), move || Some(tool.t(dl::tagArrayHint)().to_owned()))}
                {text_box(tool, words(tool, dl::tagFactorCount), factors_text, factors_hint, factors_bad, marked(false, factors_bad), Some("numeric"))}
                <fieldset class="field field--radios">
                    <legend class="field__label">{tool.t(dl::doeFactorTable)}</legend>
                    <span class="field__hint">{tool.t(dl::tagFactorTableHint)}</span>
                    <For each=move || 0..k.get().unwrap_or(0) key=|j| *j children=row_view />
                </fieldset>
                <div class="tool__preview-box">
                    <span class="field__label">{tool.t(statlab_report::i18n::strings::preview)}</span>
                    <p class=move || if problem.with(Option::is_some) { "tool__preview tool__preview--error" } else { "tool__preview" } role="status">
                        {preview}
                    </p>
                </div>
            }
            .into_any()
        }),
    }
}

/// The preview: the runs and columns, and where two factors' interaction falls on another factor.
fn summary(tool: Tool, array: TaguchiArray, factors: Vec<Factor>) -> String {
    let lang = tool.lang.get();
    let columns: Vec<String> = factors.iter().map(|(_, _, c)| (c + 1).to_string()).collect();
    let mut lines = vec![translate(
        &dl::tagSummary,
        lang,
        &[("runs", &array.runs().to_string()), ("array", array.label()), ("columns", &columns.join(", "))],
    )];
    if array.spread() {
        lines.push(dl::tagSummarySpread.get(lang).to_owned());
    } else if factors.len() > 1 {
        let table = array.table();
        let mut clashes = Vec::new();
        for (i, (a, _, ca)) in factors.iter().enumerate() {
            for (b, _, cb) in &factors[i + 1..] {
                for column in interaction_columns(&table, *ca, *cb) {
                    if let Some((c, _, _)) = factors.iter().find(|(_, _, used)| *used == column) {
                        clashes.push(translate(
                            &dl::tagSummaryAlias,
                            lang,
                            &[("column", &(column + 1).to_string()), ("a", a), ("b", b), ("c", c)],
                        ));
                    }
                }
            }
        }
        if clashes.is_empty() {
            lines.push(dl::tagSummaryFree.get(lang).to_owned());
        } else {
            lines.extend(clashes.into_iter().take(6));
        }
    }
    lines.push(dl::tagSummaryNext.get(lang).to_owned());
    lines.join(" ")
}

/// Stat › DOE › Taguchi design › Analyze Taguchi design: the response columns (one for each noise
/// condition), the factor columns, the signal-to-noise ratio and the significance level.
pub(crate) fn analyze(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let initial = initial_columns(&usable, tool);
    let responses = tool.start("responses", initial.iter().take(1).copied().collect::<Vec<usize>>());
    let factors = tool.start("factors", Vec::<usize>::new());
    let signal = tool.start("signal", "larger");
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = number_reader(tool, alpha_text, |value| (!(0.000_001..=0.5).contains(&value)).then_some(dl::gageAlphaInvalid));
    let no_response = Signal::derive(move || responses.with(Vec::is_empty));
    let too_many_responses = Signal::derive(move || responses.with(Vec::len) > MOST_RESPONSES);
    let nominal_short = Signal::derive(move || signal.get().starts_with("nominal") && responses.with(Vec::len) < 2);
    let no_factor = Signal::derive(move || factors.with(Vec::is_empty));
    let too_many_factors = Signal::derive(move || factors.with(Vec::len) > MOST_FACTORS);
    let can_submit = Signal::derive(move || {
        !no_response.get()
            && !too_many_responses.get()
            && !nominal_short.get()
            && !no_factor.get()
            && !too_many_factors.get()
            && alpha.with(|(value, _)| value.is_some())
    });
    Effect::new(move |_| {
        let chosen = responses.get();
        factors.update(|picked| picked.retain(|column| !chosen.contains(column)));
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "responses": responses.get_untracked(),
                "factors": factors.get_untracked(),
                "signal": signal.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let response_columns = Signal::stored(usable.clone());
            let factor_columns = Signal::derive({
                let all = all.clone();
                move || responses.with(|chosen| all.iter().copied().filter(|index| !chosen.contains(index)).collect::<Vec<_>>())
            });
            let responses_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if too_many_responses.get() {
                    tool.say(dl::tagaTooMany, &[("max", &MOST_RESPONSES.to_string())])
                } else if no_response.get() {
                    tool.t(dl::tagaNoResponse)().to_owned()
                } else if nominal_short.get() {
                    tool.t(dl::tagaNominalNeedsTwo)().to_owned()
                } else {
                    tool.t(dl::tagaResponsesHint)().to_owned()
                }
            }));
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                if too_many_factors.get() {
                    tool.say(dl::tagaTooMany, &[("max", &MOST_FACTORS.to_string())])
                } else {
                    tool.t(if no_factor.get() { dl::tagaNoFactor } else { dl::tagaFactorsHint })().to_owned()
                }
            }));
            let bad_responses = Signal::derive(move || no_response.get() || too_many_responses.get() || nominal_short.get());
            let bad_factors = Signal::derive(move || no_factor.get() || too_many_factors.get());
            view! {
                {column_picks(tool, words(tool, dl::tagaResponses), response_columns, responses.into(), move |picked| responses.set(picked), responses_hint, bad_responses)}
                {column_picks(tool, words(tool, dl::tagaFactors), factor_columns, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {radios(tool, "taguchi-signal", dl::tagaSignal, &[("larger", dl::tagaLarger), ("smaller", dl::tagaSmaller), ("nominal", dl::tagaNominal), ("nominalSd", dl::tagaNominalSd)], signal)}
                {number_box(tool, dl::facAlpha, alpha_text, required(tool, alpha, alpha_text), Some(dl::rsaAlphaHint))}
            }
            .into_any()
        }),
    }
}
