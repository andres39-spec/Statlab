//! Plain-language readings of results, so the numbers come with what they mean (`explain.ts`). Each
//! sentence is a text with its numbers already written the way the user's region writes them.

use super::descriptive::format_statistic;
use super::result_strings as results;
use super::results::{DescriptiveRow, Stats, stat};
use crate::i18n::Localized;
use statlab_core::distributions::t_inv;
use statlab_data::js;
use statlab_data::regional::Regional;

pub struct Sentence {
    pub text: Localized,
    pub vars: Vec<(&'static str, String)>,
}

fn sentence(text: Localized, vars: Vec<(&'static str, String)>) -> Sentence {
    Sentence { text, vars }
}

/// How far apart the mean and median must be, in Pearson's 3 (mean − median) / StDev, to call the data skewed.
const SKEW: f64 = 0.5;
/// Fewer values than this say little about the shape.
const SHAPE_MIN_N: f64 = 10.0;

/// Where the fences are passed: Q3 + 1.5 IQR above, Q1 − 1.5 IQR below.
pub struct Unusual {
    pub high: Option<f64>,
    pub low: Option<f64>,
}

/// Tukey's fences, Q1 − 1.5 IQR and Q3 + 1.5 IQR, where the minimum or maximum passes them:
/// then at least one value lies outside them. The quartiles are the (n + 1)p ones, as in the table.
pub fn unusual_values(stats: &Stats) -> Unusual {
    let none = Unusual { high: None, low: None };
    let (Some(q1), Some(q3), Some(minimum), Some(maximum)) =
        (stat(stats, "Q1"), stat(stats, "Q3"), stat(stats, "Minimum"), stat(stats, "Maximum"))
    else {
        return none;
    };
    if stat(stats, "N").unwrap_or(0.0) < 4.0 {
        return none;
    }
    let iqr = q3 - q1;
    if iqr.is_nan() || iqr <= 0.0 {
        return none;
    }
    let high = q3 + 1.5 * iqr;
    let low = q1 - 1.5 * iqr;
    Unusual { high: (maximum > high).then_some(high), low: (minimum < low).then_some(low) }
}

/// What one variable's descriptive statistics say, sentence by sentence.
pub fn explain_descriptive(row: &DescriptiveRow, regional: Regional) -> Vec<Sentence> {
    let stats = &row.stats;
    let name = row.name.clone();
    let value = |v: f64| format_statistic(Some(v), false, row.decimals, regional);
    let n = stat(stats, "N").unwrap_or(0.0);
    let missing = stat(stats, "N*").unwrap_or(0.0);
    let mut sentences = Vec::new();

    if n == 0.0 {
        sentences.push(sentence(results::explainEmpty, vec![("name", name.clone())]));
    } else if n == 1.0 {
        sentences.push(sentence(results::explainCountOne, vec![("name", name.clone())]));
    } else {
        sentences.push(sentence(results::explainCount, vec![("name", name.clone()), ("n", js::number_to_string(n))]));
    }
    if missing == 1.0 {
        sentences.push(sentence(results::explainMissingOne, vec![]));
    } else if missing > 1.0 {
        sentences.push(sentence(results::explainMissing, vec![("missing", js::number_to_string(missing))]));
    }
    if n == 0.0 {
        return sentences;
    }

    let (mean, median, stdev) = (stat(stats, "Mean"), stat(stats, "Median"), stat(stats, "StDev"));
    let (min, max, q1, q3) = (stat(stats, "Minimum"), stat(stats, "Maximum"), stat(stats, "Q1"), stat(stats, "Q3"));
    if let (Some(mean), Some(median)) = (mean, median) {
        sentences.push(sentence(results::explainCenter, vec![("mean", value(mean)), ("median", value(median))]));
        if n < SHAPE_MIN_N {
            sentences.push(sentence(results::explainFewForShape, vec![]));
        } else if let Some(stdev) = stdev.filter(|&s| s > 0.0) {
            let skew = (3.0 * (mean - median)) / stdev;
            let text = if skew > SKEW {
                results::explainRight
            } else if skew < -SKEW {
                results::explainLeft
            } else {
                results::explainBalanced
            };
            sentences.push(sentence(text, vec![]));
        }
    }

    let Some(stdev) = stdev.filter(|_| n != 1.0) else {
        sentences.push(sentence(results::explainSingle, vec![]));
        return sentences;
    };
    if stdev == 0.0 {
        sentences.push(sentence(results::explainSame, vec![]));
        return sentences;
    }
    if let (Some(min), Some(max)) = (min, max) {
        let spread = vec![("stdev", value(stdev)), ("min", value(min)), ("max", value(max))];
        sentences.push(match (q1, q3) {
            (Some(q1), Some(q3)) => sentence(results::explainSpread, [spread, vec![("q1", value(q1)), ("q3", value(q3))]].concat()),
            _ => sentence(results::explainRange, spread),
        });
    }

    let unusual = unusual_values(stats);
    if let (Some(fence), Some(max)) = (unusual.high, max) {
        sentences.push(sentence(results::explainHigh, vec![("max", value(max)), ("fence", value(fence))]));
    }
    if let (Some(fence), Some(min)) = (unusual.low, min) {
        sentences.push(sentence(results::explainLow, vec![("min", value(min)), ("fence", value(fence))]));
    }

    let se = stat(stats, "SE Mean");
    let t = t_inv(0.975, n - 1.0);
    if let (Some(mean), Some(se), Some(t)) = (mean, se, t)
        && se > 0.0
    {
        let fixed = js::to_fixed(t, 3);
        let t_text = if super::comma(regional) { fixed.replacen('.', ",", 1) } else { fixed };
        sentences.push(sentence(
            results::explainInterval,
            vec![("low", value(mean - t * se)), ("high", value(mean + t * se)), ("t", t_text), ("df", js::number_to_string(n - 1.0))],
        ));
    }
    sentences
}
