//! Stat › Resampling: the 1-sample and 2-sample bootstraps and the randomization test.

use std::rc::Rc;

use leptos::prelude::*;
use serde_json::json;
use statlab_report::i18n::{Localized, dialogs as dl};

use super::analyses::{hint, initial_columns, numeric_columns, words};
use super::association_dialogs::{field_of, read};
use super::tools::{Form, Tool, choice, column_choice, column_list, empty};

type Read = Memo<(Option<f64>, Option<String>)>;

fn one_statistics() -> Vec<(&'static str, Localized)> {
    vec![
        ("mean", dl::rsMean),
        ("median", dl::rsMedian),
        ("stdev", dl::rsStdev),
        ("variance", dl::rsVariance),
        ("sum", dl::rsSum),
        ("minimum", dl::rsMinimum),
        ("maximum", dl::rsMaximum),
    ]
}

fn compared_statistics() -> Vec<(&'static str, Localized)> {
    vec![("mean", dl::rsMean), ("median", dl::rsMedian)]
}

fn intervals() -> Vec<(&'static str, Localized)> {
    vec![("two-sided", dl::ssTwoSided), ("lower", dl::ssLowerBound), ("upper", dl::ssUpperBound)]
}

fn alternatives() -> Vec<(&'static str, Localized)> {
    vec![("not-equal", dl::meansNotEqual), ("less", dl::meansLess), ("greater", dl::meansGreater)]
}

fn methods() -> Vec<(&'static str, Localized)> {
    vec![("auto", dl::rsAuto), ("sampled", dl::rsSampled)]
}

/// The resamples, the seed and, for a bootstrap, the confidence level: their texts and values.
struct Draws {
    resamples_text: RwSignal<String>,
    resamples: Read,
    seed_text: RwSignal<String>,
    seed: Read,
    level_text: RwSignal<String>,
    level: Read,
}

impl Draws {
    fn new(tool: Tool) -> Self {
        let resamples_text = tool.start("resamples", "10000".to_owned());
        let seed_text = tool.start("seed", "2026".to_owned());
        let level_text = tool.start_level("level");
        Draws {
            resamples_text,
            resamples: read(tool, resamples_text, |value| value.fract() == 0.0 && (1.0..=1e6).contains(&value), dl::rsResamplesInvalid),
            seed_text,
            seed: read(
                tool,
                seed_text,
                |value| value.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&value),
                dl::rsSeedInvalid,
            ),
            level_text,
            level: read(tool, level_text, |value| (50.0..=99.99).contains(&value), dl::rsLevelInvalid),
        }
    }

    /// Whether the resamples and the seed (and the level, for a bootstrap) are filled in and valid.
    fn ready(&self, bootstrap: bool) -> Signal<bool> {
        let (resamples, seed, level) = (self.resamples, self.seed, self.level);
        Signal::derive(move || {
            let has = |memo: Read| memo.with(|(value, _)| value.is_some());
            has(resamples) && has(seed) && (!bootstrap || has(level))
        })
    }
}

/// The 1-sample bootstrap: a statistic of each column, with its percentile interval.
pub(crate) fn bootstrap_one(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let chosen = tool.start("columns", initial_columns(&usable, tool));
    let statistic = tool.start("statistic", "mean");
    let interval = tool.start("interval", "two-sided");
    let draws = Draws::new(tool);
    let ready = draws.ready(true);
    let can_submit = Signal::derive(move || chosen.with(|chosen| !chosen.is_empty()) && ready.get());
    let Draws { resamples_text, resamples, seed_text, seed, level_text, level } = draws;
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "columns": chosen.get_untracked(),
                "statistic": statistic.get_untracked(),
                "resamples": resamples.get_untracked().0.unwrap_or(10000.0),
                "seed": seed.get_untracked().0.unwrap_or(2026.0),
                "interval": interval.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            view! {
                {column_list(tool, words(tool, dl::meansSamples), usable.clone(), chosen, hint(tool, dl::rsSamplesHint), Signal::stored(false))}
                {choice(tool, dl::rsStatistic, one_statistics, statistic.into(), move |chosen| statistic.set(chosen), || None)}
                {field_of(tool, dl::rsResamples, resamples_text, resamples, Some(dl::rsResamplesHint), true)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::rsSeedHint), true)}
                {choice(tool, dl::ssInterval, intervals, interval.into(), move |chosen| interval.set(chosen), || None)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

/// Two different numeric columns to compare, the first two chosen if any.
fn two_columns(usable: &[usize], tool: Tool) -> (RwSignal<i64>, RwSignal<i64>) {
    let initial = initial_columns(usable, tool);
    let first = tool.start("first", initial.first().or(usable.first()).map_or(-1, |&index| index as i64));
    let second = tool.start(
        "second",
        initial
            .get(1)
            .copied()
            .or_else(|| usable.iter().copied().find(|&index| index as i64 != first.get_untracked()))
            .map_or(-1, |index| index as i64),
    );
    (first, second)
}

fn second_hint(tool: Tool, same: Signal<bool>) -> Option<Box<dyn Fn() -> String + Send + Sync>> {
    Some(Box::new(move || tool.t(if same.get() { dl::meansSameColumns } else { dl::rsDifferenceHint })().to_owned()))
}

/// The 2-sample bootstrap: the difference between two columns' means or medians, with its
/// percentile interval.
pub(crate) fn bootstrap_two(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let (first, second) = two_columns(&usable, tool);
    let statistic = tool.start("statistic", "mean");
    let interval = tool.start("interval", "two-sided");
    let draws = Draws::new(tool);
    let ready = draws.ready(true);
    let same = Signal::derive(move || first.get() >= 0 && first.get() == second.get());
    let can_submit = Signal::derive(move || first.get() >= 0 && second.get() >= 0 && !same.get() && ready.get());
    let Draws { resamples_text, resamples, seed_text, seed, level_text, level } = draws;
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "first": first.get_untracked(),
                "second": second.get_untracked(),
                "statistic": statistic.get_untracked(),
                "resamples": resamples.get_untracked().0.unwrap_or(10000.0),
                "seed": seed.get_untracked().0.unwrap_or(2026.0),
                "interval": interval.get_untracked(),
                "level": level.get_untracked().0.unwrap_or(95.0) / 100.0,
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            view! {
                {column_choice(tool, words(tool, dl::meansSample1), columns, first.into(), move |chosen| first.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::meansSample2), columns, second.into(), move |chosen| second.set(chosen), false, second_hint(tool, same))}
                {choice(tool, dl::rsStatistic, compared_statistics, statistic.into(), move |chosen| statistic.set(chosen), || None)}
                {field_of(tool, dl::rsResamples, resamples_text, resamples, Some(dl::rsResamplesHint), true)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::rsSeedHint), true)}
                {choice(tool, dl::ssInterval, intervals, interval.into(), move |chosen| interval.set(chosen), || None)}
                {field_of(tool, dl::meansLevelField, level_text, level, None, true)}
            }
            .into_any()
        }),
    }
}

/// The randomization test: whether two columns' means or medians differ by more than splitting
/// their values at random would give.
pub(crate) fn randomization(tool: Tool) -> Form {
    let usable = numeric_columns(&tool.worksheet().worksheet);
    let (first, second) = two_columns(&usable, tool);
    let statistic = tool.start("statistic", "mean");
    let alternative = tool.start("alternative", "not-equal");
    let method = tool.start("method", "auto");
    let draws = Draws::new(tool);
    let ready = draws.ready(false);
    let same = Signal::derive(move || first.get() >= 0 && first.get() == second.get());
    let can_submit = Signal::derive(move || first.get() >= 0 && second.get() >= 0 && !same.get() && ready.get());
    let Draws { resamples_text, resamples, seed_text, seed, .. } = draws;
    Form {
        wide: false,
        can_submit,
        submit: Rc::new(move || {
            tool.run(json!({
                "first": first.get_untracked(),
                "second": second.get_untracked(),
                "statistic": statistic.get_untracked(),
                "alternative": alternative.get_untracked(),
                "method": method.get_untracked(),
                "resamples": resamples.get_untracked().0.unwrap_or(10000.0),
                "seed": seed.get_untracked().0.unwrap_or(2026.0),
            }));
        }),
        submit_label: None,
        body: Box::new(move || {
            if usable.is_empty() {
                return empty(tool, dl::analysisNoNumeric);
            }
            let columns = Signal::stored(usable.clone());
            view! {
                {column_choice(tool, words(tool, dl::meansSample1), columns, first.into(), move |chosen| first.set(chosen), false, None)}
                {column_choice(tool, words(tool, dl::meansSample2), columns, second.into(), move |chosen| second.set(chosen), false, second_hint(tool, same))}
                {choice(tool, dl::rsStatistic, compared_statistics, statistic.into(), move |chosen| statistic.set(chosen), || None)}
                {choice(tool, dl::meansAlternative, alternatives, alternative.into(), move |chosen| alternative.set(chosen), || None)}
                {choice(tool, dl::rsMethod, methods, method.into(), move |chosen| method.set(chosen), || None)}
                {field_of(tool, dl::rsResamples, resamples_text, resamples, Some(dl::rsResamplesHint), true)}
                {field_of(tool, dl::rsSeed, seed_text, seed, Some(dl::rsSeedHint), true)}
            }
            .into_any()
        }),
    }
}
