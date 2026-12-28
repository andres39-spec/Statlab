//! Stat › Time Series › ARIMA, Forecast with best ARIMA and Augmented Dickey-Fuller test (P11): a
//! column in time order with the model's orders, its constant, method and starting values; the limits
//! within which every model is tried and the criterion that picks one; and the test's terms and
//! lagged changes. The two models forecast from an origin with their confidence level.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::{Value, json};
use statlab_data::js::trim;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{initial_columns, numeric_columns, whole_number, words};
use super::power_dialogs::{field, read_list, read_one};
use super::tools::{Form, Tool, check, column_choice, empty, marked, pick, radios, text_box};

/// A text box and what it holds: a value (none when it is blank and may be), or what is wrong.
type Whole = Memo<Result<Option<f64>, Localized>>;

/// Reads a whole number from `least` to `most`; a blank box is none when it `may_be_blank`.
fn whole(text: RwSignal<String>, least: f64, most: f64, may_be_blank: bool, invalid: Localized) -> Whole {
    Memo::new(move |_| {
        text.with(|text| {
            if may_be_blank && trim(text).is_empty() {
                return Ok(None);
            }
            whole_number(text, least).filter(|&n| n <= most).map(Some).ok_or(invalid)
        })
    })
}

fn whole_box(tool: Tool, label: Localized, text: RwSignal<String>, read: Whole, note: Localized) -> AnyView {
    let bad = Signal::derive(move || read.with(Result::is_err));
    let hint = move || Some(tool.t(read.get().err().unwrap_or(note))().to_owned());
    text_box(tool, words(tool, label), text, hint, bad, marked(false, bad), Some("numeric"))
}

/// A choice of a small whole number, from 0 to `most`.
fn order(tool: Tool, label: Localized, value: RwSignal<usize>, most: usize) -> AnyView {
    pick(tool, words(tool, label), move || (0..=most).map(|n| (n, n.to_string())).collect(), value, || None)
}

/// A group of fields side by side where there is room, with a note under its name.
fn group(tool: Tool, label: Localized, note: Localized, fields: AnyView) -> AnyView {
    view! {
        <fieldset class="field field--radios">
            <legend class="field__label">{tool.t(label)}</legend>
            <p class="field__hint">{tool.t(note)}</p>
            <div class="field-row">{fields}</div>
        </fieldset>
    }
    .into_any()
}

fn series(tool: Tool, numeric: &[usize], column: RwSignal<i64>) -> AnyView {
    let columns = Signal::stored(numeric.to_vec());
    let hint: super::tools::Hint = Some(Box::new(move || tool.t(dl::windColumnHint)().to_owned()));
    column_choice(tool, words(tool, dl::windColumn), columns, column.into(), move |chosen| column.set(chosen), false, hint).into_any()
}

fn first_column(tool: Tool, numeric: &[usize]) -> RwSignal<i64> {
    tool.start("column", initial_columns(numeric, tool).first().map_or(-1, |&c| c as i64))
}

/// How many forecasts, from which row, and the level of their limits; and the residual plots.
#[derive(Clone, Copy)]
struct Ahead {
    forecasts_text: RwSignal<String>,
    forecasts: Whole,
    origin_text: RwSignal<String>,
    origin: Whole,
    confidence_text: RwSignal<String>,
    confidence: Memo<(Option<f64>, Option<String>)>,
    residuals: RwSignal<bool>,
}

impl Ahead {
    fn new(tool: Tool) -> Ahead {
        let forecasts_text = tool.start("forecasts", "0".to_owned());
        let origin_text = tool.start("origin", String::new());
        let confidence_text = tool.start_level("confidence");
        Ahead {
            forecasts_text,
            forecasts: whole(forecasts_text, 0.0, 1000.0, false, dl::arimaForecastsInvalid),
            origin_text,
            origin: whole(origin_text, 1.0, 100_000.0, true, dl::windOriginInvalid),
            confidence_text,
            confidence: read_one(tool, confidence_text, |level| (50.0..=99.99).contains(&level), dl::windLevelInvalid),
            residuals: tool.start("residuals", true),
        }
    }

    fn ok(self) -> bool {
        self.forecasts.with(Result::is_ok) && self.origin.with(Result::is_ok) && self.confidence.with(|(value, _)| value.is_some())
    }

    /// Adds these fields to a command's settings.
    fn into(self, mut settings: Value) -> Value {
        settings["forecasts"] = json!(self.forecasts.get_untracked().ok().flatten().unwrap_or(0.0));
        settings["origin"] = json!(self.origin.get_untracked().ok().flatten());
        settings["confidence"] = json!(self.confidence.get_untracked().0.unwrap_or(95.0) / 100.0);
        settings["residuals"] = json!(self.residuals.get_untracked());
        settings
    }

    fn view(self, tool: Tool) -> AnyView {
        let level = self.confidence;
        view! {
            {whole_box(tool, dl::windForecasts, self.forecasts_text, self.forecasts, dl::arimaForecastsHint)}
            {whole_box(tool, dl::windOrigin, self.origin_text, self.origin, dl::windOriginHint)}
            {field(tool, dl::meansLevelField, self.confidence_text, Signal::derive(move || level.with(|(_, problem)| problem.clone())), None)}
            {check(tool, dl::arimaResiduals, self.residuals)}
        }
        .into_any()
    }
}

/// The seasonal length: 1 for no season, 2 or more once a seasonal term is asked for.
fn season(tool: Tool, seasonal: impl Fn() -> bool + Send + Sync + 'static) -> (RwSignal<String>, Whole) {
    let text = tool.start("period", "1".to_owned());
    let read = whole(text, 1.0, 366.0, false, dl::arimaPeriodInvalid);
    let checked = Memo::new(move |_| match read.get() {
        Ok(Some(length)) if length < 2.0 && seasonal() => Err(dl::arimaPeriodNeeded),
        other => other,
    });
    (text, checked)
}

/// ARIMA: one model of the orders given, seasonal ones too.
pub(crate) fn arima(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = first_column(tool, &numeric);
    let ar = tool.start("ar", 1usize);
    let difference = tool.start("difference", 0usize);
    let ma = tool.start("ma", 0usize);
    let seasonal_ar = tool.start("seasonalAr", 0usize);
    let seasonal_difference = tool.start("seasonalDifference", 0usize);
    let seasonal_ma = tool.start("seasonalMa", 0usize);
    let (period_text, period) = season(tool, move || seasonal_ar.get() + seasonal_difference.get() + seasonal_ma.get() > 0);
    let constant = tool.start("constant", true);
    let method = tool.start("method", "likelihood");
    let start_text = tool.start("start", String::new());
    let list = read_list(tool, start_text, f64::is_finite, dl::pwListInvalid);
    let start = Memo::new(move |_| -> Result<Option<Vec<f64>>, String> {
        let terms = ar.get() + ma.get() + seasonal_ar.get() + seasonal_ma.get();
        match list.get() {
            (_, Some(problem)) => Err(problem),
            (Some(values), None) if values.len() != terms => Err(dl::arimaStartCount.get(tool.lang.get()).to_owned()),
            (values, None) => Ok(values),
        }
    });
    let ahead = Ahead::new(tool);
    let can_submit = Signal::derive(move || column.get() >= 0 && period.with(Result::is_ok) && start.with(Result::is_ok) && ahead.ok());
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(ahead.into(json!({
                "column": column.get_untracked(),
                "ar": ar.get_untracked(),
                "difference": difference.get_untracked(),
                "ma": ma.get_untracked(),
                "seasonalAr": seasonal_ar.get_untracked(),
                "seasonalDifference": seasonal_difference.get_untracked(),
                "seasonalMa": seasonal_ma.get_untracked(),
                "period": period.get_untracked().ok().flatten().unwrap_or(1.0),
                "constant": constant.get_untracked(),
                "method": method.get_untracked(),
                "start": start.get_untracked().ok().flatten(),
            })));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let plain = view! {
                {order(tool, dl::arimaAr, ar, 5)}
                {order(tool, dl::arimaDifference, difference, 3)}
                {order(tool, dl::arimaMa, ma, 5)}
            }
            .into_any();
            let seasonal = view! {
                {order(tool, dl::arimaSeasonalAr, seasonal_ar, 3)}
                {order(tool, dl::arimaSeasonalDifference, seasonal_difference, 2)}
                {order(tool, dl::arimaSeasonalMa, seasonal_ma, 3)}
            }
            .into_any();
            let start_bad = Signal::derive(move || start.with(Result::is_err));
            let start_hint = move || Some(start.get().err().unwrap_or_else(|| tool.t(dl::arimaStartHint)().to_owned()));
            view! {
                {series(tool, &numeric, column)}
                {group(tool, dl::arimaModel, dl::arimaModelHint, plain)}
                {whole_box(tool, dl::arimaPeriod, period_text, period, dl::arimaPeriodHint)}
                {group(tool, dl::arimaSeason, dl::arimaSeasonHint, seasonal)}
                {check(tool, dl::arimaConstant, constant)}
                <p class="field__hint">{tool.t(dl::arimaConstantHint)}</p>
                {ahead.view(tool)}
                {radios(tool, "arima-method", dl::arimaMethod, &[("likelihood", dl::arimaLikelihood), ("leastSquares", dl::arimaLeastSquares)], method)}
                {text_box(tool, words(tool, dl::arimaStart), start_text, start_hint, start_bad, marked(false, start_bad), None)}
            }
            .into_any()
        }),
    }
}

/// Forecast with best ARIMA: every model within the limits, the best kept by a criterion.
pub(crate) fn best_arima(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = first_column(tool, &numeric);
    let difference = tool.start("difference", 0usize);
    let seasonal_difference = tool.start("seasonalDifference", 0usize);
    let most_ar = tool.start("mostAr", 2usize);
    let most_ma = tool.start("mostMa", 2usize);
    let most_seasonal_ar = tool.start("mostSeasonalAr", 0usize);
    let most_seasonal_ma = tool.start("mostSeasonalMa", 0usize);
    let most_terms = tool.start("mostTerms", 6usize);
    let (period_text, period) = season(tool, move || seasonal_difference.get() + most_seasonal_ar.get() + most_seasonal_ma.get() > 0);
    let constant = tool.start("constant", "with");
    let criterion = tool.start("criterion", "aicc");
    let ahead = Ahead::new(tool);
    let can_submit = Signal::derive(move || column.get() >= 0 && period.with(Result::is_ok) && ahead.ok());
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(ahead.into(json!({
                "column": column.get_untracked(),
                "difference": difference.get_untracked(),
                "seasonalDifference": seasonal_difference.get_untracked(),
                "period": period.get_untracked().ok().flatten().unwrap_or(1.0),
                "mostAr": most_ar.get_untracked(),
                "mostMa": most_ma.get_untracked(),
                "mostSeasonalAr": most_seasonal_ar.get_untracked(),
                "mostSeasonalMa": most_seasonal_ma.get_untracked(),
                "mostTerms": most_terms.get_untracked(),
                "constant": constant.get_untracked(),
                "criterion": criterion.get_untracked(),
            })));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let differences = view! {
                {order(tool, dl::arimaDifference, difference, 3)}
                {order(tool, dl::arimaSeasonalDifference, seasonal_difference, 2)}
            }
            .into_any();
            let limits = view! {
                {order(tool, dl::arimaMostAr, most_ar, 5)}
                {order(tool, dl::arimaMostMa, most_ma, 5)}
                {order(tool, dl::arimaMostSeasonalAr, most_seasonal_ar, 3)}
                {order(tool, dl::arimaMostSeasonalMa, most_seasonal_ma, 3)}
                {order(tool, dl::arimaMostTerms, most_terms, 16)}
            }
            .into_any();
            let constants = [("with", dl::arimaConstantWith), ("without", dl::arimaConstantWithout), ("both", dl::arimaConstantBoth)];
            let criteria = [("aicc", dl::arimaAicc), ("aic", dl::arimaAic), ("bic", dl::arimaBic)];
            view! {
                {series(tool, &numeric, column)}
                {whole_box(tool, dl::arimaPeriod, period_text, period, dl::arimaPeriodHint)}
                {group(tool, dl::arimaDifferences, dl::arimaDifferencesHint, differences)}
                {group(tool, dl::arimaLimits, dl::arimaLimitsHint, limits)}
                {radios(tool, "arima-constants", dl::arimaConstants, &constants, constant)}
                {radios(tool, "arima-criterion", dl::arimaCriterion, &criteria, criterion)}
                {ahead.view(tool)}
            }
            .into_any()
        }),
    }
}

/// Augmented Dickey-Fuller test: whether a series wanders or keeps coming back.
pub(crate) fn dickey_fuller(tool: Tool) -> Form {
    let numeric = numeric_columns(&tool.worksheet().worksheet);
    let column = first_column(tool, &numeric);
    let terms = tool.start("terms", "constant");
    let choice = tool.start("choice", "aic");
    let lags_text = tool.start("lags", String::new());
    let blank_or_whole = whole(lags_text, 0.0, 5000.0, true, dl::dfuLagsInvalid);
    let lags = Memo::new(move |_| match blank_or_whole.get() {
        Ok(None) if choice.get() == "given" => Err(dl::dfuLagsNeeded),
        other => other,
    });
    let difference = tool.start("difference", 0usize);
    let alpha_text = tool.start("alpha", "0.05".to_owned());
    let alpha = read_one(tool, alpha_text, |alpha| alpha > 0.0 && alpha < 1.0, dl::dfuAlphaInvalid);
    let can_submit = Signal::derive(move || column.get() >= 0 && lags.with(Result::is_ok) && alpha.with(|(value, _)| value.is_some()));
    Form {
        wide: true,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "column": column.get_untracked(),
                "terms": terms.get_untracked(),
                "choice": choice.get_untracked(),
                "lags": lags.get_untracked().ok().flatten(),
                "difference": difference.get_untracked(),
                "alpha": alpha.get_untracked().0.unwrap_or(0.05),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if numeric.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let kinds = [("none", dl::dfuNone), ("constant", dl::dfuConstant), ("trend", dl::dfuTrend), ("quadratic", dl::dfuQuadratic)];
            let choices = [("aic", dl::dfuAic), ("bic", dl::dfuBic), ("t", dl::dfuT), ("given", dl::dfuGiven)];
            let lags_bad = Signal::derive(move || lags.with(Result::is_err));
            let given = move || choice.get() == "given";
            let lags_hint = move || match lags.get() {
                Err(problem) => Some(tool.t(problem)().to_owned()),
                Ok(_) => (!given()).then(|| tool.t(dl::dfuMostHint)().to_owned()),
            };
            let lags_label = move || tool.t(if given() { dl::dfuLags } else { dl::dfuMost })().to_owned();
            let alpha_problem = Signal::derive(move || alpha.with(|(_, problem)| problem.clone()));
            let difference_hint = move || Some(tool.t(dl::dfuDifferenceHint)().to_owned());
            view! {
                {series(tool, &numeric, column)}
                {radios(tool, "dfu-terms", dl::dfuTerms, &kinds, terms)}
                {radios(tool, "dfu-choice", dl::dfuChoice, &choices, choice)}
                {text_box(tool, lags_label, lags_text, lags_hint, lags_bad, marked(false, lags_bad), Some("numeric"))}
                {pick(tool, words(tool, dl::dfuDifference), || (0..=2).map(|n| (n, n.to_string())).collect(), difference, difference_hint)}
                {field(tool, dl::dfuAlpha, alpha_text, alpha_problem, Some(dl::dfuAlphaHint))}
            }
            .into_any()
        }),
    }
}
