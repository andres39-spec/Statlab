//! Stat › ANOVA › Analysis of means: measurements by one or two factors, or counts of defectives
//! (binomial) or defects (Poisson) one sample a row, each point against decision limits about the
//! overall mean.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_data::js::trim;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::anom::MOST_POINTS;

use super::analyses::{group_count, labelled_group_select, number, numeric_columns, whole_number, words};
use super::tools::{Form, Tool, column_choice, empty, marked, radios, text_box};

pub(crate) fn analysis_of_means(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = usable.iter().copied().find(|&index| super::analyses::selected(tool, index)).or_else(|| usable.first().copied());
    let column = tool.start("column", first.map_or(-1, |index| index as i64));
    let distribution = tool.start("distribution", "normal");
    let factor = tool.start("factor", -1i64);
    let factor2 = tool.start("factor2", -1i64);
    let size_text = tool.start("size", String::new());
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let normal = Signal::derive(move || distribution.get() == "normal");
    let binomial = Signal::derive(move || distribution.get() == "binomial");
    let size = Memo::new(move |_| size_text.with(|text| whole_number(text, 1.0).filter(|&value| value <= 1e15)));
    let alpha = Memo::new(move |_| {
        alpha_text
            .with(|text| if trim(text).is_empty() { None } else { number(tool, text).filter(|value| (0.000_001..=0.5).contains(value)) })
    });
    let points = Memo::new(move |_| {
        let sheet = &tool.worksheet().worksheet;
        let count = |column: i64| if column >= 0 { group_count(sheet, column).max(1) } else { 1 };
        count(factor.get()) * count(factor2.get())
    });
    let too_many = Memo::new(move |_| normal.get() && points.get() > MOST_POINTS);
    let can_submit = Signal::derive(move || {
        column.get() >= 0
            && alpha.get().is_some()
            && if normal.get() {
                let (one, two) = (factor.get(), factor2.get());
                one >= 0 && one != column.get() && (two < 0 || (two != column.get() && two != one)) && !too_many.get()
            } else {
                !binomial.get() || size.get().is_some()
            }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let normal = normal.get_untracked();
            tool.run(json!({
                "column": column.get_untracked(),
                "distribution": distribution.get_untracked(),
                "factor": if normal { factor.get_untracked() } else { -1 },
                "factor2": if normal { factor2.get_untracked() } else { -1 },
                "size": if binomial.get_untracked() { size.get_untracked() } else { None },
                "alpha": alpha.get_untracked().unwrap_or(0.05),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let column_label = move || tool.t(if normal.get() { dl::anomResponse } else { dl::anomCounts })().to_owned();
            let column_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || if normal.get() { String::new() } else { tool.t(dl::anomCountsHint)().to_owned() }));
            let max = MOST_POINTS.to_string();
            let factor_hint = {
                let max = max.clone();
                move || if too_many.get() { tool.say(dl::anomTooMany, &[("max", &max)]) } else { tool.t(dl::anomFactorHint)().to_owned() }
            };
            let factor2_hint =
                move || if too_many.get() { tool.say(dl::anomTooMany, &[("max", &max)]) } else { tool.t(dl::anomFactor2Hint)().to_owned() };
            let size_bad = Signal::derive(move || size.get().is_none());
            let size_error = move || {
                Some(
                    tool.t(if size_bad.get() && !size_text.with(|text| trim(text).is_empty()) {
                        dl::anomSizeInvalid
                    } else {
                        dl::anomSizeHint
                    })()
                    .to_owned(),
                )
            };
            let alpha_bad = Signal::derive(move || alpha.get().is_none());
            let alpha_error = move || alpha_bad.get().then(|| tool.t(dl::anomAlphaInvalid)().to_owned());
            let factors = move || {
                normal.get().then(|| {
                    view! {
                        {labelled_group_select(tool, dl::anomFactor, move || vec![column.get(), factor2.get()], factor, MOST_POINTS, factor_hint.clone())}
                        {labelled_group_select(tool, dl::anomFactor2, move || vec![column.get(), factor.get()], factor2, MOST_POINTS, factor2_hint.clone())}
                    }
                })
            };
            let sample_size = move || {
                binomial.get().then(|| {
                    text_box(tool, words(tool, dl::anomSize), size_text, size_error, size_bad, marked(false, size_bad), Some("numeric"))
                })
            };
            view! {
                {radios(
                    tool,
                    "anom-distribution",
                    dl::anomDistribution,
                    &[("normal", dl::anomNormal), ("binomial", dl::anomBinomial), ("poisson", dl::anomPoisson)],
                    distribution,
                )}
                {column_choice(tool, column_label, columns, column.into(), move |chosen| column.set(chosen), false, column_hint)}
                {factors}
                {sample_size}
                {text_box(tool, words(tool, dl::anomAlpha), alpha_text, alpha_error, alpha_bad, marked(false, alpha_bad), Some("decimal"))}
            }
            .into_any()
        }),
    }
}
