//! P5's charts of variation and dominant-cause tools: Stat › Quality Tools › Multi-vari chart and
//! Variability chart, a response by 1 to 4 factors; Stat › Dominant-Cause Tools › Measurement
//! agreement plot, two readings of the same parts; and Realistic tolerance parallelogram, an output
//! against its cause with a specification.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::Localized;
use statlab_report::i18n::dialogs as dl;
use statlab_report::scripts::multi_vari::{MOST_FACTORS, MOST_LEVELS};

use super::analyses::{group_count, initial_columns, numeric_columns, words};
use super::gage_dialogs::{number_box, number_reader};
use super::power_dialogs::{field, read_one};
use super::tools::{Form, Tool, check, column_choice, column_picks, empty, radios};

pub(crate) fn multi_vari(tool: Tool) -> Form {
    variation(tool, false)
}

pub(crate) fn variability(tool: Tool) -> Form {
    variation(tool, true)
}

/// The multi-vari and variability charts: a response, its factors from the outermost in, and the
/// chart's own choices (the multi-vari's center, the variability chart's model and lower panel).
fn variation(tool: Tool, variability: bool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let all: Vec<usize> = {
        let worksheet = &tool.worksheet().worksheet;
        worksheet.columns.iter().enumerate().filter(|(_, column)| !column.values.is_empty()).map(|(index, _)| index).collect()
    };
    let response = tool.start("response", initial_columns(&usable, tool).first().map_or(-1, |&index| index as i64));
    let factors = tool.start("factors", Vec::<usize>::new());
    let center = tool.start("center", "mean");
    let model = tool.start("model", "nested");
    let sd_chart = tool.start("sdChart", true);
    let factors_problem = Memo::new(move |_| {
        let worksheet = &tool.worksheet().worksheet;
        let count = factors.with(Vec::len);
        if count > MOST_FACTORS {
            return Some(tool.say(dl::vrdTooManyFactors, &[("max", &MOST_FACTORS.to_string())]));
        }
        factors.with(|factors| {
            factors.iter().find_map(|&column| {
                let levels = group_count(worksheet, column as i64);
                (levels > MOST_LEVELS).then(|| {
                    tool.say(
                        dl::vrdTooManyLevels,
                        &[("name", &worksheet.columns[column].name), ("count", &levels.to_string()), ("max", &MOST_LEVELS.to_string())],
                    )
                })
            })
        })
    });
    let can_submit =
        Signal::derive(move || response.get() >= 0 && factors.with(|factors| !factors.is_empty()) && factors_problem.get().is_none());
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            let mut settings = json!({ "response": response.get_untracked(), "factors": factors.get_untracked() });
            if variability {
                settings["model"] = json!(model.get_untracked());
                settings["sdChart"] = json!(sd_chart.get_untracked());
            } else {
                settings["center"] = json!(center.get_untracked());
            }
            tool.run(settings);
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            let available = Signal::derive({
                let all = all.clone();
                move || {
                    let response = response.get();
                    all.iter().copied().filter(|&index| index as i64 != response).collect::<Vec<_>>()
                }
            });
            // A factor chosen as the response stops being a factor.
            Effect::new(move |_| {
                let response = response.get();
                if factors.with_untracked(|factors| factors.iter().any(|&factor| factor as i64 == response)) {
                    factors.update(|factors| factors.retain(|&factor| factor as i64 != response));
                }
            });
            let factors_hint: Option<Box<dyn Fn() -> String + Send + Sync>> = Some(Box::new(move || {
                factors_problem.get().unwrap_or_else(|| {
                    tool.say(
                        if variability { dl::vrdFactorsHintVariability } else { dl::vrdFactorsHint },
                        &[("max", &MOST_FACTORS.to_string())],
                    )
                })
            }));
            let bad_factors = Signal::derive(move || factors_problem.get().is_some());
            let choices = if variability {
                view! {
                    {radios(tool, "variability-model", dl::vrdModel, &[("nested", dl::vrdNested), ("crossed", dl::vrdCrossed)], model)}
                    {check(tool, dl::vrdSdChart, sd_chart)}
                }
                .into_any()
            } else {
                radios(tool, "multi-vari-center", dl::vrdCenter, &[("mean", dl::vrdMeans), ("median", dl::vrdMedians)], center)
            };
            view! {
                {column_choice(tool, words(tool, dl::vrdResponse), columns, response.into(), move |chosen| response.set(chosen), false, None)}
                {column_picks(tool, words(tool, dl::vrdFactors), available, factors.into(), move |picked| factors.set(picked), factors_hint, bad_factors)}
                {choices}
            }
            .into_any()
        }),
    }
}

fn level_ok(value: f64) -> bool {
    (50.0..=99.99).contains(&value)
}

/// The measurement agreement plot: two readings of each part, the band and the guide for the
/// ratio, and the confidence level of the bias's interval.
pub(crate) fn measurement_agreement(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let first = tool.start("first", usable.first().map_or(-1, |&index| index as i64));
    let second = tool.start("second", usable.get(1).map_or(-1, |&index| index as i64));
    let band = tool.start("band", "range");
    let guide_text = tool.start("guide", "6".to_owned());
    let guide = read_one(tool, guide_text, |value| (1.0..=100.0).contains(&value), dl::mgdGuideInvalid);
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, level_ok, dl::mgdLevelInvalid);
    let can_submit = Signal::derive(move || {
        let (first, second) = (first.get(), second.get());
        first >= 0 && second >= 0 && first != second && guide.with(|(value, _)| value.is_some()) && level.with(|(value, _)| value.is_some())
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "first": first.get_untracked(),
                "second": second.get_untracked(),
                "band": band.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
                "guide": guide.get_untracked().0.unwrap_or(6.0),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::mgdNeedsTwo);
            }
            let columns = Signal::stored(usable.clone());
            let same = Signal::derive(move || first.get() == second.get());
            let second_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || if same.get() { tool.t(dl::mgdSame)().to_owned() } else { tool.t(dl::mgdSecondHint)().to_owned() }));
            view! {
                {column_choice(tool, words(tool, dl::mgdFirst), columns, first.into(), move |chosen| first.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::mgdSecond), columns, second.into(), move |chosen| second.set(chosen), false, second_hint)}
                {radios(tool, "agreement-band", dl::mgdBand, &[("range", dl::mgdBandRange), ("sd", dl::mgdBandSd)], band)}
                {field(tool, dl::mgdGuide, guide_text, problem(guide), Some(dl::mgdGuideHint))}
                {field(tool, dl::mgdLevel, level_text, problem(level), None)}
            }
            .into_any()
        }),
    }
}

type One = Memo<(Option<f64>, Option<String>)>;

fn problem(memo: One) -> Signal<Option<String>> {
    Signal::derive(move || memo.with(|(_, problem)| problem.clone()))
}

fn any_number(_: f64) -> Option<Localized> {
    None
}

/// The realistic tolerance parallelogram: the cause and the output, the output's specification,
/// and how wide the band is drawn.
pub(crate) fn tolerance_parallelogram(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let x = tool.start("x", usable.first().map_or(-1, |&index| index as i64));
    let y = tool.start("y", usable.get(1).map_or(-1, |&index| index as i64));
    let lsl_text = tool.start("lsl", String::new());
    let usl_text = tool.start("usl", String::new());
    let lsl = number_reader(tool, lsl_text, any_number);
    let usl = number_reader(tool, usl_text, any_number);
    let band = tool.start("band", "sigma");
    let k_text = tool.start("k", "3".to_owned());
    let k = read_one(tool, k_text, |value| (0.1..=10.0).contains(&value), dl::tpdKInvalid);
    let level_text = tool.start_level("level");
    let level = read_one(tool, level_text, level_ok, dl::mgdLevelInvalid);
    // The specification's problem: a number that does not read, no limit, or the limits the wrong way round.
    let spec_problem = Memo::new(move |_| {
        if let Some(error) = lsl.with(|(_, error)| error.clone()).or_else(|| usl.with(|(_, error)| error.clone())) {
            return Some(error);
        }
        match (lsl.get().0, usl.get().0) {
            (None, None) => Some(tool.t(dl::tpdNeedsLimit)().to_owned()),
            (Some(low), Some(high)) if low >= high => Some(tool.t(dl::tpdOrder)().to_owned()),
            _ => None,
        }
    });
    let can_submit = Signal::derive(move || {
        let (x, y) = (x.get(), y.get());
        x >= 0
            && y >= 0
            && x != y
            && spec_problem.get().is_none()
            && match band.get() {
                "sigma" => k.with(|(value, _)| value.is_some()),
                "prediction" => level.with(|(value, _)| value.is_some()),
                _ => true,
            }
    });
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "x": x.get_untracked(),
                "y": y.get_untracked(),
                "lsl": lsl.get_untracked().0,
                "usl": usl.get_untracked().0,
                "band": band.get_untracked(),
                "k": k.get_untracked().0.unwrap_or(3.0),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.len() < 2 {
                return empty(tool, dl::mgdNeedsTwo);
            }
            let columns = Signal::stored(usable.clone());
            let same = Signal::derive(move || x.get() == y.get());
            let y_hint: Option<Box<dyn Fn() -> String + Send + Sync>> =
                Some(Box::new(move || if same.get() { tool.t(dl::tpdSame)().to_owned() } else { tool.t(dl::tpdOutputHint)().to_owned() }));
            let lsl_error = Signal::derive(move || lsl.with(|(_, error)| error.clone()));
            let usl_error =
                Signal::derive(
                    move || if lsl_error.with(Option::is_some) { usl.with(|(_, error)| error.clone()) } else { spec_problem.get() },
                );
            let band_field = move || match band.get() {
                "sigma" => Some(field(tool, dl::tpdK, k_text, problem(k), Some(dl::tpdKHint))),
                "prediction" => Some(field(tool, dl::mgdLevel, level_text, problem(level), None)),
                _ => None,
            };
            view! {
                {column_choice(tool, words(tool, dl::tpdCause), columns, x.into(), move |chosen| x.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::tpdOutput), columns, y.into(), move |chosen| y.set(chosen), false, y_hint)}
                {number_box(tool, dl::tpdLsl, lsl_text, lsl_error, None)}
                {number_box(tool, dl::tpdUsl, usl_text, usl_error, Some(dl::tpdSpecHint))}
                {radios(
                    tool,
                    "parallelogram-band",
                    dl::tpdBand,
                    &[("sigma", dl::tpdBandSigma), ("enclose", dl::tpdBandEnclose), ("prediction", dl::tpdBandPrediction)],
                    band,
                )}
                {band_field}
            }
            .into_any()
        }),
    }
}
