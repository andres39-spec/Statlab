//! The tests of means as a view: 1-sample Z, 1-sample t, 2-sample t and Paired t. A table of each
//! sample's statistics, a table of each estimate with its interval (or bound) and test, the reading
//! in words and a glossary.
#![allow(non_upper_case_globals)]

use super::descriptive::statistic as stat_text;
use super::results::{MeansTestResult, MeansTestRow};
use super::{ResultView, Say, TableData, ViewTable, entry, list_separator, numeric_column, text_column, tick};
use crate::i18n::{Lang, Localized};
use crate::views::result_strings as results;
use statlab_data::js;
use statlab_data::regional::Regional;
use statlab_data::worksheet::Worksheet;

pub const meansDescriptive: Localized = Localized { en: "Descriptive statistics", es: "Estadísticas descriptivas" };
pub const meansTest: Localized = Localized { en: "Estimate and test", es: "Estimación y prueba" };
pub const meansSample: Localized = Localized { en: "Sample", es: "Muestra" };
pub const meansDifference: Localized = Localized { en: "Difference", es: "Diferencia" };
pub const meansDifferenceSymbol: Localized = Localized { en: "μ (difference)", es: "μ (diferencia)" };
pub const meansEstimate: Localized = Localized { en: "Estimate", es: "Estimación" };
pub const meansCi: Localized = Localized { en: "{level} CI for {symbol}", es: "IC de {level} para {symbol}" };
pub const meansUpperBound: Localized =
    Localized { en: "{level} upper bound for {symbol}", es: "Límite superior de {level} para {symbol}" };
pub const meansLowerBound: Localized =
    Localized { en: "{level} lower bound for {symbol}", es: "Límite inferior de {level} para {symbol}" };
pub const meansZValue: Localized = Localized { en: "Z-Value", es: "Valor Z" };
pub const meansTValue: Localized = Localized { en: "T-Value", es: "Valor T" };
pub const meansDf: Localized = Localized { en: "DF", es: "GL" };
pub const meansDfTitle: Localized = Localized { en: "Degrees of freedom", es: "Grados de libertad" };
pub const meansPValue: Localized = Localized { en: "P-Value", es: "Valor p" };
pub const meansHypotheses: Localized = Localized {
    en: "Null hypothesis H₀: {symbol} = {h}; alternative hypothesis H₁: {symbol} {op} {h}.",
    es: "Hipótesis nula H₀: {symbol} = {h}; hipótesis alternativa H₁: {symbol} {op} {h}.",
};
pub const meansInterval: Localized = Localized {
    en: "{name}: with {level} confidence, {symbol} is between {lower} and {upper}.",
    es: "{name}: con una confianza de {level}, {symbol} está entre {lower} y {upper}.",
};
pub const meansAtMost: Localized = Localized {
    en: "{name}: with {level} confidence, {symbol} is at most {upper}.",
    es: "{name}: con una confianza de {level}, {symbol} es como máximo {upper}.",
};
pub const meansAtLeast: Localized = Localized {
    en: "{name}: with {level} confidence, {symbol} is at least {lower}.",
    es: "{name}: con una confianza de {level}, {symbol} es como mínimo {lower}.",
};
pub const meansEvidence: Localized = Localized {
    en: "The p-value, {p}, is below {alpha}, so the data give evidence that {symbol} {op} {h}.",
    es: "El valor p, {p}, es menor que {alpha}, así que los datos dan evidencia de que {symbol} {op} {h}.",
};
pub const meansNoEvidence: Localized = Localized {
    en: "The p-value, {p}, is not below {alpha}, so the data give no evidence that {symbol} {op} {h}. That does not show that {symbol} = {h}: the interval holds every value the data allow.",
    es: "El valor p, {p}, no es menor que {alpha}, así que los datos no dan evidencia de que {symbol} {op} {h}. Eso no demuestra que {symbol} = {h}: el intervalo contiene todos los valores que los datos permiten.",
};
pub const meansTooFew: Localized = Localized {
    en: "{name}: too few values, or values all the same, to work out an interval or a test.",
    es: "{name}: hay muy pocos valores, o todos son iguales, para calcular un intervalo o una prueba.",
};
pub const meansWelch: Localized = Localized {
    en: "The variances are not assumed equal (Welch's t), so the degrees of freedom, {df}, need not be a whole number.",
    es: "No se suponen varianzas iguales (t de Welch), así que los grados de libertad, {df}, no tienen por qué ser un número entero.",
};
pub const meansPooled: Localized = Localized {
    en: "The variances are assumed equal: the pooled standard deviation is {sp}.",
    es: "Se suponen varianzas iguales: la desviación estándar combinada es {sp}.",
};
pub const meansMissingPairs: Localized = Localized {
    en: "Rows left out for a missing value in either column: {count}.",
    es: "Filas omitidas por un valor faltante en alguna de las dos columnas: {count}.",
};
pub const meansSigma: Localized = Localized {
    en: "The standard deviation is taken as known, σ = {sigma}, so the test is a Z test.",
    es: "La desviación estándar se toma como conocida, σ = {sigma}, así que la prueba es una prueba Z.",
};
pub const glossaryMeansSe: Localized = Localized {
    en: "the standard error of the mean, StDev/√N (σ/√N for a Z test): how far a sample's mean typically falls from the population's.",
    es: "el error estándar de la media, Desv. est./√N (σ/√N en una prueba Z): cuánto se aleja normalmente la media de una muestra de la de la población.",
};
pub const glossaryMeansCi: Localized = Localized {
    en: "the confidence interval: the range of values the data allow for the population's mean, at the confidence level chosen. A one-sided alternative gives one bound instead.",
    es: "el intervalo de confianza: el rango de valores que los datos permiten para la media de la población, al nivel de confianza elegido. Una alternativa de un solo lado da un límite en su lugar.",
};
pub const glossaryMeansStatistic: Localized = Localized {
    en: "how many standard errors the estimate lies from the hypothesized value.",
    es: "a cuántos errores estándar está la estimación del valor hipotético.",
};
pub const glossaryMeansDf: Localized = Localized {
    en: "the degrees of freedom of the t distribution the T-value is compared with.",
    es: "los grados de libertad de la distribución t con la que se compara el valor T.",
};
pub const glossaryMeansP: Localized = Localized {
    en: "the chance of an estimate at least this far from the hypothesized value, in the direction of H₁, if H₀ were true. Below α, 1 minus the confidence level, is the usual sign against H₀.",
    es: "la probabilidad de una estimación al menos tan lejos del valor hipotético, en la dirección de H₁, si H₀ fuera cierta. Menos de α, 1 menos el nivel de confianza, es la señal habitual en contra de H₀.",
};

/// Every text of this view, for the tests that hold both languages to the same placeholders.
pub const ALL: &[(&str, Localized)] = &[
    ("meansDescriptive", meansDescriptive),
    ("meansTest", meansTest),
    ("meansSample", meansSample),
    ("meansDifference", meansDifference),
    ("meansDifferenceSymbol", meansDifferenceSymbol),
    ("meansEstimate", meansEstimate),
    ("meansCi", meansCi),
    ("meansUpperBound", meansUpperBound),
    ("meansLowerBound", meansLowerBound),
    ("meansZValue", meansZValue),
    ("meansTValue", meansTValue),
    ("meansDf", meansDf),
    ("meansDfTitle", meansDfTitle),
    ("meansPValue", meansPValue),
    ("meansHypotheses", meansHypotheses),
    ("meansInterval", meansInterval),
    ("meansAtMost", meansAtMost),
    ("meansAtLeast", meansAtLeast),
    ("meansEvidence", meansEvidence),
    ("meansNoEvidence", meansNoEvidence),
    ("meansTooFew", meansTooFew),
    ("meansWelch", meansWelch),
    ("meansPooled", meansPooled),
    ("meansMissingPairs", meansMissingPairs),
    ("meansSigma", meansSigma),
    ("glossaryMeansSe", glossaryMeansSe),
    ("glossaryMeansCi", glossaryMeansCi),
    ("glossaryMeansStatistic", glossaryMeansStatistic),
    ("glossaryMeansDf", glossaryMeansDf),
    ("glossaryMeansP", glossaryMeansP),
];

/// The parameter an estimate is of: μ, μ₁ − μ₂ or the mean of the differences.
fn symbol(test: &str, lang: Lang) -> String {
    match test {
        "two-t" => "μ₁ − μ₂".to_owned(),
        "paired-t" => Say(lang).t(meansDifferenceSymbol),
        _ => "μ".to_owned(),
    }
}

/// The alternative's sign.
fn operator(alternative: &str) -> &'static str {
    match alternative {
        "less" => "<",
        "greater" => ">",
        _ => "≠",
    }
}

/// A level as a percentage: 95%, or 95 % where the region writes a decimal comma.
fn percent(level: f64, regional: Regional) -> String {
    let value = js::number_to_string(js::number(&js::to_precision(level * 100.0, 12)));
    let value = if super::comma(regional) { value.replace('.', ",") } else { value };
    format!("{value}{}", if super::comma(regional) { " %" } else { "%" })
}

/// A value the person typed, as they would write it: 25, 502.5 (502,5 where the region writes a
/// decimal comma).
fn typed(value: f64, regional: Regional) -> String {
    let value = js::number_to_string(value);
    if super::comma(regional) { value.replace('.', ",") } else { value }
}

/// A row's name, or "Difference" for the paired differences.
fn row_name(name: &Option<String>, lang: Lang) -> String {
    name.clone().unwrap_or_else(|| Say(lang).t(meansDifference))
}

/// The p-value to three decimals, or * where there is none.
fn format_p(p: Option<f64>, regional: Regional) -> String {
    p.map_or("*".to_owned(), |p| tick(p, 3.0, regional))
}

/// Degrees of freedom: a whole number as it is, else to two decimals.
fn format_df(df: Option<f64>, regional: Regional) -> String {
    match df {
        None => "*".to_owned(),
        Some(df) if df.fract() == 0.0 => js::number_to_string(df),
        Some(df) => tick(df, 2.0, regional),
    }
}

pub fn means_test_view(result: &MeansTestResult, regional: Regional, lang: Lang) -> ResultView {
    let t = Say(lang);
    let decimals = result.decimals + 1.0;
    let stat = |value: Option<f64>| stat_text(value, decimals, regional);
    let z = result.test == "one-z";
    let symbol = symbol(&result.test, lang);
    let level = percent(result.level, regional);
    let op = operator(&result.alternative);

    // The samples' statistics; the paired test counts its missing values by pair, in the reading.
    let with_missing = !result.summarized && result.test != "paired-t";
    let mut head = vec![t.t(meansSample), t.t(results::statN)];
    if with_missing {
        head.push(t.t(results::statNMissing));
    }
    head.extend([t.t(results::statMean), t.t(results::statStDev), t.t(results::statSEMean)]);
    let rows: Vec<&MeansTestRow> = result.rows.iter().collect();
    let mut table_rows = Vec::new();
    for row in &rows {
        let mut cells = vec![row_name(&row.name, lang), js::number_to_string(row.n)];
        if with_missing {
            cells.push(row.missing.map_or("*".to_owned(), js::number_to_string));
        }
        cells.extend([stat(row.mean), stat(row.stdev), stat(row.se)]);
        table_rows.push(cells);
    }
    let mut columns = vec![
        text_column(&head[0], rows.iter().map(|row| row_name(&row.name, lang))),
        numeric_column(&head[1], rows.iter().map(|row| Some(row.n))),
    ];
    if with_missing {
        columns.push(numeric_column(&head[2], rows.iter().map(|row| row.missing)));
    }
    let offset = columns.len();
    columns.push(numeric_column(&head[offset], rows.iter().map(|row| row.mean)));
    columns.push(numeric_column(&head[offset + 1], rows.iter().map(|row| row.stdev)));
    columns.push(numeric_column(&head[offset + 2], rows.iter().map(|row| row.se)));
    let mut titles: Vec<Option<String>> = vec![None, Some(t.t(results::statNTitle))];
    if with_missing {
        titles.push(Some(t.t(results::statNMissingTitle)));
    }
    titles.extend([None, Some(t.t(results::statStDevTitle)), Some(t.t(results::statSEMeanTitle))]);
    let statistics = ViewTable {
        table: TableData { numeric: (0..head.len()).map(|i| i > 0).collect(), rows: table_rows, sheet: Worksheet { columns }, head },
        titles: Some(titles),
        caption: Some(t.t(meansDescriptive)),
    };

    // Each estimate with its interval and test.
    let interval_head = match result.alternative.as_str() {
        "less" => t.v(meansUpperBound, &[("level", &level), ("symbol", &symbol)]),
        "greater" => t.v(meansLowerBound, &[("level", &level), ("symbol", &symbol)]),
        _ => t.v(meansCi, &[("level", &level), ("symbol", &symbol)]),
    };
    let tested = result.hypothesized.is_some();
    let statistic_name = t.t(if z { meansZValue } else { meansTValue });
    let mut head = vec![t.t(meansSample), t.t(meansEstimate), interval_head];
    if tested {
        head.push(statistic_name.clone());
    }
    if !z {
        head.push(t.t(meansDf));
    }
    if tested {
        head.push(t.t(meansPValue));
    }
    let separator = list_separator(regional);
    let shown_interval = |lower: Option<f64>, upper: Option<f64>| match result.alternative.as_str() {
        "less" => stat(upper),
        "greater" => stat(lower),
        _ => format!("({}{separator}{})", stat(lower), stat(upper)),
    };
    let names: Vec<String> = result
        .estimates
        .iter()
        .map(|estimate| match (&estimate.name, result.test.as_str()) {
            (Some(name), _) => name.clone(),
            (None, "two-t") => {
                format!("{} − {}", result.names.first().cloned().unwrap_or_default(), result.names.get(1).cloned().unwrap_or_default())
            }
            (None, _) => t.t(meansDifference),
        })
        .collect();
    let mut table_rows = Vec::new();
    for (estimate, name) in result.estimates.iter().zip(&names) {
        let mut cells = vec![name.clone(), stat(estimate.estimate), shown_interval(estimate.lower, estimate.upper)];
        if tested {
            cells.push(estimate.statistic.map_or("*".to_owned(), |value| tick(value, 2.0, regional)));
        }
        if !z {
            cells.push(format_df(estimate.df, regional));
        }
        if tested {
            cells.push(format_p(estimate.p, regional));
        }
        table_rows.push(cells);
    }
    let estimates = &result.estimates;
    let mut columns = vec![
        text_column(&head[0], names.iter().cloned()),
        numeric_column(&head[1], estimates.iter().map(|e| e.estimate)),
        text_column(&head[2], estimates.iter().map(|e| shown_interval(e.lower, e.upper))),
    ];
    let mut next = 3;
    if tested {
        columns.push(numeric_column(&head[next], estimates.iter().map(|e| e.statistic)));
        next += 1;
    }
    if !z {
        columns.push(numeric_column(&head[next], estimates.iter().map(|e| e.df)));
        next += 1;
    }
    if tested {
        columns.push(numeric_column(&head[next], estimates.iter().map(|e| e.p)));
    }
    let mut titles: Vec<Option<String>> = vec![None, None, None];
    if tested {
        titles.push(None);
    }
    if !z {
        titles.push(Some(t.t(meansDfTitle)));
    }
    if tested {
        titles.push(None);
    }
    let test_table = ViewTable {
        table: TableData { numeric: (0..head.len()).map(|i| i > 0).collect(), rows: table_rows, sheet: Worksheet { columns }, head },
        titles: Some(titles),
        caption: Some(t.t(meansTest)),
    };

    // The reading.
    let alpha = tick(1.0 - result.level, if (100.0 * (1.0 - result.level)).fract() == 0.0 { 2.0 } else { 3.0 }, regional);
    let h = result.hypothesized.map(|h| typed(h, regional)).unwrap_or_default();
    let mut sentences = Vec::new();
    if tested {
        sentences.push(t.v(meansHypotheses, &[("symbol", &symbol), ("h", &h), ("op", op)]));
    }
    for (estimate, name) in estimates.iter().zip(&names) {
        let (lower, upper) = (stat(estimate.lower), stat(estimate.upper));
        let vars = [("name", name.as_str()), ("level", &level), ("symbol", &symbol), ("lower", &lower), ("upper", &upper)];
        let ends_known = match result.alternative.as_str() {
            "less" => estimate.upper.is_some(),
            "greater" => estimate.lower.is_some(),
            _ => estimate.lower.is_some() && estimate.upper.is_some(),
        };
        if !ends_known {
            sentences.push(t.v(meansTooFew, &[("name", name)]));
            continue;
        }
        sentences.push(match result.alternative.as_str() {
            "less" => t.v(meansAtMost, &vars),
            "greater" => t.v(meansAtLeast, &vars),
            _ => t.v(meansInterval, &vars),
        });
        if let (true, Some(p)) = (tested, estimate.p) {
            let shown = format_p(Some(p), regional);
            let vars = [("p", shown.as_str()), ("alpha", &alpha), ("symbol", &symbol), ("op", op), ("h", &h)];
            sentences.push(t.v(if p < 1.0 - result.level { meansEvidence } else { meansNoEvidence }, &vars));
        }
    }
    if let Some(sigma) = result.sigma {
        sentences.push(t.v(meansSigma, &[("sigma", &typed(sigma, regional))]));
    }
    if result.test == "two-t" {
        match result.pooled_stdev {
            Some(sp) if result.pooled => sentences.push(t.v(meansPooled, &[("sp", &stat(Some(sp)))])),
            _ if !result.pooled => {
                let df = format_df(estimates.first().and_then(|e| e.df), regional);
                sentences.push(t.v(meansWelch, &[("df", &df)]));
            }
            _ => {}
        }
    }
    if let Some(count) = result.missing_pairs.filter(|count| *count > 0.0) {
        sentences.push(t.v(meansMissingPairs, &[("count", &js::number_to_string(count))]));
    }

    let mut glossary = vec![
        entry(t.t(results::statSEMean), t.t(glossaryMeansSe)),
        entry(t.v(meansCi, &[("level", &level), ("symbol", &symbol)]), t.t(glossaryMeansCi)),
    ];
    if tested {
        glossary.push(entry(statistic_name, t.t(glossaryMeansStatistic)));
    }
    if !z {
        glossary.push(entry(t.t(meansDf), t.t(glossaryMeansDf)));
    }
    if tested {
        glossary.push(entry(t.t(meansPValue), t.t(glossaryMeansP)));
    }
    ResultView { tables: vec![statistics, test_table], graphs: Vec::new(), explain: vec![sentences.join(" ")], glossary }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        let mut found: Vec<&str> = text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name)).collect();
        found.sort_unstable();
        found.dedup();
        found
    }

    #[test]
    fn says_the_same_placeholders_in_both_languages() {
        for (name, text) in ALL {
            assert_eq!(placeholders(text.en), placeholders(text.es), "{name}");
        }
    }
}
