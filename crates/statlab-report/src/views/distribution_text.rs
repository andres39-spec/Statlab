//! Names of the distributions and their parameters (`src/i18n/distributionText.ts`), shared by the
//! Calc dialogs and Graph › Distribution plot; here what the result views use.

use crate::i18n::strings as ui;
use crate::i18n::{Lang, Localized, translate};

/// The names the dialogs list (`DISTRIBUTION_NAMES`).
pub fn distribution_name(id: &str) -> Option<Localized> {
    Some(match id {
        "normal" => ui::distNormal,
        "lognormal" => ui::distLognormal,
        "exponential" => ui::distExponential,
        "weibull" => ui::distWeibull,
        "gamma" => ui::distGamma,
        "beta" => ui::distBeta,
        "uniform" => ui::distUniform,
        "t" => ui::distT,
        "chisquare" => ui::distChiSquare,
        "f" => ui::distF,
        "binomial" => ui::distBinomial,
        "poisson" => ui::distPoisson,
        "integer" => ui::distInteger,
        _ => return None,
    })
}

/// The names in descriptions, such as “Integer, minimum = 1, maximum = 6” (`SHORT_NAMES`).
fn short_name(id: &str) -> Option<Localized> {
    if id == "integer" { Some(ui::distIntegerShort) } else { distribution_name(id) }
}

/// `PARAMETER_LABELS`.
pub fn parameter_label(id: &str) -> Option<Localized> {
    Some(match id {
        "mean" => ui::paramMean,
        "sd" => ui::paramSd,
        "location" => ui::paramLocation,
        "scale" => ui::paramScale,
        "shape" => ui::paramShape,
        "threshold" => ui::paramThreshold,
        "a" => ui::paramA,
        "b" => ui::paramB,
        "lower" => ui::paramLower,
        "upper" => ui::paramUpper,
        "df" => ui::paramDf,
        "df1" => ui::paramDf1,
        "df2" => ui::paramDf2,
        "trials" => ui::paramTrials,
        "probability" => ui::paramProbability,
        "minimum" => ui::paramMinimum,
        "maximum" => ui::paramMaximum,
        _ => return None,
    })
}

/// `text.charAt(0).toLocaleLowerCase(lang) + text.slice(1)`: a first character outside the BMP is
/// half a UTF-16 pair to `charAt`, which leaves it as it is.
pub fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) if (first as u32) < 0x10000 => first.to_lowercase().chain(chars).collect(),
        _ => text.to_owned(),
    }
}

/// The distribution and its parameters in one line, such as “Normal, mean = 10, standard deviation
/// = 0.02”. Parameters left at an optional 0 threshold are left out.
pub fn describe_distribution(id: &str, params: &[&str], values: &[f64], lang: Lang, format: &dyn Fn(f64) -> String) -> String {
    let mut parts = vec![short_name(id).map_or_else(|| "undefined".to_owned(), |name| translate(&name, lang, &[]))];
    for (i, param) in params.iter().enumerate() {
        let value = values.get(i).copied().unwrap_or(f64::NAN);
        if *param == "threshold" && value == 0.0 {
            continue;
        }
        let label = parameter_label(param).map_or_else(|| "undefined".to_owned(), |label| translate(&label, lang, &[]));
        parts.push(format!("{} = {}", lower_first(&label), format(value)));
    }
    parts.join(", ")
}
