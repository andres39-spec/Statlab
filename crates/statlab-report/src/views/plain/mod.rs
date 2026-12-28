//! In plain words and The details: every result explains itself twice (P3a).
//!
//! **In plain words** is for someone who has never studied statistics: with the result's own numbers
//! it says what question was asked, what the answer is, how sure the answer is and why, whether
//! anything in the data looks wrong, and what to do next. Each statistical word it needs is
//! explained in the sentence where it first appears, and it uses no formulas and no symbols.
//! **The details** is for the specialist: the method and its options, its assumptions, the formulas
//! with this result's numbers and the reference the method follows.
//!
//! Both are messages, `{ key, values }`, as the tests' readings are, so a saved result keeps numbers
//! and keys and reads in either language. The words are here, by family; `check` holds the plain
//! words to their rules, and the tests run it on every result of Help › Examples in both languages.
#![allow(non_upper_case_globals)]

/// A table of texts by key, `NAME: "English", "Spanish";`.
macro_rules! words {
    ($($name:ident: $en:expr, $es:expr;)*) => {
        $(pub const $name: crate::i18n::Localized = crate::i18n::Localized { en: $en, es: $es };)*
        /// Every text, by its key.
        pub const WORDS: &[(&str, crate::i18n::Localized)] = &[$((stringify!($name), $name)),*];
    };
}

pub mod agreement_tolerance;
pub mod anova;
pub mod association;
pub mod attribute_agreement;
pub mod attribute_gage;
pub mod basic;
pub mod best_subsets;
pub mod binary_factorial;
pub mod capability_more;
pub mod category_regression;
pub mod cluster;
pub mod control;
pub mod correlation_map;
pub mod correlogram;
pub mod design_power;
pub mod dominant_cause;
pub mod emp;
pub mod end_count;
pub mod equivalence;
pub mod factorial;
pub mod fit_regression;
pub mod gage;
pub mod gage_accuracy;
pub mod gage_run;
pub mod general_linear_model;
pub mod glm;
pub mod graph_builder;
pub mod graphs;
pub mod heatmap;
pub mod item_analysis;
// P11: MANOVA and the multivariate methods.
pub mod correspondence;
pub mod discriminant;
// P12: the decision tree.
pub mod decision_tree;
pub mod factor_analysis;
pub mod manova;
// P12: the random forest.
pub mod means;
pub mod mixture;
pub mod multi_vari;
pub mod multivariate;
pub mod nonparametrics;
pub mod oee;
pub mod optimizer;
pub mod plots;
pub mod power;
pub mod pre_control;
pub mod principal_components;
pub mod quality;
pub mod random_forest;
pub mod rare_events;
pub mod regression;
pub mod resampling;
pub mod response_surface;
pub mod sample_size;
pub mod smoothing;
pub mod special_charts;
pub mod summaries;
pub mod surface_plots;
pub mod tables;
pub mod tabulated;
pub mod taguchi;
pub mod time_weighted;
pub mod tolerance_sampling;
pub mod vda5_acceptance;
// P9: trend analysis and decomposition.
pub mod decomposition;
pub mod trend_analysis;
// P9: Winters' method.
pub mod winters;
// P11: the mixed effects model and the expanded gage R&R.
pub mod gage_expanded;
pub mod mixed_model;
// P11: ARIMA, the best ARIMA and the Dickey-Fuller test.
pub mod arima;
pub mod dickey_fuller;
// P11: the distribution analysis of life data.
pub mod life_distribution;
// P11: test plans, warranty analysis and the stability study.
pub mod stability;
pub mod test_plans;
pub mod warranty;
// P11: distribution identification, the Johnson transformation and automated capability.
pub mod capability_automated;
pub mod fits;
// P12: gradient boosting.
pub mod gradient_boosting;
// P12: model comparison.
pub mod model_comparison;
// P10: the parallel coordinates, binned scatter and wafer plots.
pub mod binned_scatter;
pub mod parallel_plot;
pub mod wafer;
// P11: Cox regression and repairable systems.
pub mod cox;
pub mod repairable;
// P11: accelerated life testing, regression with life data and probit analysis.
pub mod accelerated_life;
pub mod life_regression;
pub mod life_stress;
pub mod probit_analysis;
// P10: the Assistant's report cards.
pub mod assistant;
// P11: nonlinear, orthogonal and partial least squares regression.
pub mod nonlinear;
pub mod orthogonal;
pub mod partial_least_squares;
pub mod words;

use serde_json::{Value, json};
// P11: screening and split-plot designs.
pub mod screening;
pub mod split_plot;

use crate::i18n::{Lang, Localized};

/// P11's commands, in one list, since the compiler takes no longer chain than `all`'s already is.
const HARDEST_MATH: &[&[(&str, Localized)]] = &[
    manova::WORDS,
    factor_analysis::WORDS,
    discriminant::WORDS,
    // P12: the decision tree.
    decision_tree::WORDS,
    gradient_boosting::WORDS,
    // P12: model comparison.
    model_comparison::WORDS,
    correspondence::WORDS,
    // P12: the random forest.
    random_forest::WORDS,
    screening::WORDS,
    split_plot::WORDS,
    category_regression::WORDS,
    gage_expanded::WORDS,
    mixed_model::WORDS,
    arima::WORDS,
    dickey_fuller::WORDS,
    life_distribution::WORDS,
    cox::WORDS,
    repairable::WORDS,
    life_stress::WORDS,
    accelerated_life::WORDS,
    life_regression::WORDS,
    probit_analysis::WORDS,
    nonlinear::WORDS,
    orthogonal::WORDS,
    partial_least_squares::WORDS,
    test_plans::WORDS,
    fits::WORDS,
    capability_automated::WORDS,
    warranty::WORDS,
    stability::WORDS,
];

/// Every text of In plain words and The details, by its key.
pub fn all() -> impl Iterator<Item = &'static (&'static str, Localized)> {
    // Two chains joined, since rustc refuses the type of one of 65 links.
    let first = words::WORDS
        .iter()
        .chain(means::WORDS)
        .chain(basic::WORDS)
        .chain(association::WORDS)
        .chain(anova::WORDS)
        .chain(tables::WORDS)
        .chain(nonparametrics::WORDS)
        .chain(equivalence::WORDS)
        .chain(resampling::WORDS)
        .chain(power::WORDS)
        .chain(design_power::WORDS)
        .chain(sample_size::WORDS)
        .chain(summaries::WORDS)
        .chain(graphs::WORDS)
        .chain(plots::WORDS)
        .chain(control::WORDS)
        .chain(quality::WORDS)
        .chain(gage::WORDS)
        .chain(gage_run::WORDS)
        .chain(gage_accuracy::WORDS)
        .chain(attribute_gage::WORDS)
        .chain(attribute_agreement::WORDS)
        .chain(emp::WORDS)
        .chain(regression::WORDS)
        .chain(fit_regression::WORDS)
        .chain(general_linear_model::WORDS)
        .chain(best_subsets::WORDS)
        .chain(glm::WORDS)
        .chain(optimizer::WORDS)
        .chain(factorial::WORDS);
    let second = binary_factorial::WORDS
        .iter()
        .chain(time_weighted::WORDS)
        .chain(special_charts::WORDS)
        .chain(rare_events::WORDS)
        .chain(capability_more::WORDS)
        .chain(tolerance_sampling::WORDS)
        .chain(vda5_acceptance::WORDS)
        .chain(pre_control::WORDS)
        .chain(oee::WORDS)
        .chain(cluster::WORDS)
        // P9: principal components and item analysis.
        .chain(principal_components::WORDS)
        // P11.
        .chain(HARDEST_MATH.iter().copied().flatten())
        .chain(item_analysis::WORDS)
        .chain(multivariate::WORDS)
        .chain(response_surface::WORDS)
        .chain(mixture::WORDS)
        .chain(multi_vari::WORDS)
        .chain(agreement_tolerance::WORDS)
        .chain(taguchi::WORDS)
        .chain(surface_plots::WORDS)
        .chain(dominant_cause::WORDS)
        .chain(end_count::WORDS)
        // P9: trend analysis and decomposition.
        .chain(trend_analysis::WORDS)
        .chain(decomposition::WORDS)
        .chain(correlogram::WORDS)
        .chain(smoothing::WORDS)
        // P9: Winters' method.
        .chain(winters::WORDS)
        // P10: the heatmap, the correlogram and tabulated statistics.
        .chain(heatmap::WORDS)
        .chain(graph_builder::WORDS)
        .chain(correlation_map::WORDS)
        .chain(tabulated::WORDS)
        // P10: the parallel coordinates, binned scatter and wafer plots.
        .chain(parallel_plot::WORDS)
        .chain(binned_scatter::WORDS)
        .chain(wafer::WORDS)
        // P10: the Assistant's report cards.
        .chain(assistant::WORDS);
    first.chain(second)
}

/// In plain words and The details of a result whose view writes them from its own numbers (the
/// tests keep theirs in the saved result).
pub fn story(
    result: &crate::views::results::AnalysisResult,
    regional: statlab_data::regional::Regional,
    lang: Lang,
) -> Option<(Vec<String>, Vec<String>)> {
    use crate::views::results::AnalysisResult::*;
    match result {
        Descriptive(result) => Some(summaries::descriptive_story(result, regional, lang)),
        GraphicalSummary(result) => Some(summaries::graphical_summary_story(result, regional, lang)),
        Normality(result) => Some(summaries::normality_story(result, regional, lang)),
        Histogram(result) => Some(graphs::histogram_story(result, regional, lang)),
        Boxplot(result) => Some(graphs::grouped_story(result, true, regional, lang)),
        IndividualValue(result) => Some(graphs::grouped_story(result, false, regional, lang)),
        TimeSeries(result) => Some(graphs::time_series_story(result, regional, lang)),
        Dotplot(result) => Some(graphs::dotplot_story(result, regional, lang)),
        IntervalPlot(result) => Some(graphs::interval_story(result, regional, lang)),
        Scatterplot(result) => Some(graphs::scatter_story(result, regional, lang)),
        MatrixPlot(result) => Some(graphs::matrix_story(result, regional, lang)),
        BubblePlot(result) => Some(graphs::bubble_story(result, regional, lang)),
        ControlChart(result) => Some(control::control_story(result, regional, lang)),
        RunChart(result) => Some(control::run_story(result, regional, lang)),
        Pareto(result) => Some(quality::pareto_story(result, regional, lang)),
        CauseEffect(result) => Some(quality::cause_effect_story(result, regional, lang)),
        Chunky(result) => Some(quality::chunky_story(result, regional, lang)),
        Capability(result) => Some(crate::views::capability::story(result, regional, lang)),
        _ => None,
    }
}

/// A message with its values.
pub fn m(key: &str, values: &[(&str, Value)]) -> Value {
    let map: serde_json::Map<String, Value> = values.iter().map(|(name, value)| ((*name).to_owned(), value.clone())).collect();
    json!({ "key": key, "values": map })
}

/// A message with no values.
pub fn p(key: &str) -> Value {
    json!({ "key": key, "values": {} })
}

/// Messages as one paragraph, a space between them.
pub fn join(messages: Vec<Value>) -> Value {
    messages.into_iter().reduce(|first, second| m("plainJoin", &[("first", first), ("second", second)])).unwrap_or_else(|| p("plainEmpty"))
}

/// Items as a list in words: "A", "A and B", "A, B and C".
pub fn list(mut items: Vec<Value>) -> Value {
    let Some(last) = items.pop() else { return p("plainEmpty") };
    let Some(before) = items.pop() else { return last };
    let mut out = m("plainAnd", &[("a", before), ("b", last)]);
    while let Some(item) = items.pop() {
        out = m("plainComma", &[("a", item), ("b", out)]);
    }
    out
}

/// A number with its format (see `views/test_result.rs` for the formats).
pub fn num(format: &str, value: f64) -> Value {
    json!({ "f": format, "v": if value.is_finite() { json!(value) } else { Value::Null } })
}

/// How many in each of `total` (100, a thousand, …, a million) as a message.
fn total(total: f64) -> Value {
    p(match total as u64 {
        100 => "plainTotal100",
        1_000 => "plainTotal1000",
        10_000 => "plainTotal10000",
        100_000 => "plainTotal100000",
        _ => "plainTotal1000000",
    })
}

/// The same after "of every": "95 of every 100", "999 of every thousand".
fn every(total: f64) -> Value {
    p(match total as u64 {
        100 => "plainTotal100",
        1_000 => "plainEvery1000",
        10_000 => "plainEvery10000",
        100_000 => "plainEvery100000",
        _ => "plainEvery1000000",
    })
}

/// A chance as an everyday frequency: "about 3 times in 100", "about once in a thousand", "almost
/// every time", "less than once in a million". Below 1 in 100 it counts in a thousand, and so on,
/// so the count it gives is from 1 to 99 (or 100 at the top of a range).
pub fn chance(probability: f64) -> Value {
    if probability.is_nan() || probability < 0.0 {
        return p("plainChanceUnknown");
    }
    if probability >= 0.995 {
        return p("plainChanceAlways");
    }
    if probability < 0.000_000_5 {
        return p("plainChanceUnder");
    }
    let mut out_of = 100.0;
    while (probability * out_of).round() < 1.0 && out_of < 1_000_000.0 {
        out_of *= 10.0;
    }
    let count = (probability * out_of).round();
    if count == 1.0 {
        m("plainChanceOnce", &[("total", total(out_of))])
    } else {
        m("plainChanceAbout", &[("count", num("count", count)), ("total", total(out_of))])
    }
}

/// A level of significance as "5 in 100", "1 in a thousand" (exact, so 0.025 is 25 in a thousand).
pub fn cutoff(alpha: f64) -> Value {
    let mut out_of = 100.0;
    while out_of < 1_000_000.0 && ((alpha * out_of).round() - alpha * out_of).abs() > 1e-9 {
        out_of *= 10.0;
    }
    m("plainOutOf", &[("count", num("number", (alpha * out_of).round())), ("total", total(out_of))])
}

/// A share as "95 of every 100" (a level of confidence).
pub fn share(level: f64) -> Value {
    let mut out_of = 100.0;
    while out_of < 1_000_000.0 && ((level * out_of).round() - level * out_of).abs() > 1e-9 {
        out_of *= 10.0;
    }
    m("plainOfEvery", &[("count", num("number", (level * out_of).round())), ("total", every(out_of))])
}

/// What a test with few values leans on: the values following a bell-shaped curve.
pub fn small_bell(n: f64) -> Value {
    if n == 1.0 { p("plainSmallBellOne") } else { m("plainSmallBell", &[("n", num("count", n))]) }
}

/// A p-value for The details: three decimals as the tables give it, or its own digits below 0.001,
/// where three decimals would read 0.000.
pub fn p_shown(p_value: f64) -> Value {
    if p_value > 0.0 && p_value < 0.001 { num("sig4", p_value) } else { num("p", p_value) }
}

/// A p-value as a number a reader can find in the table, or "less than 0.001".
pub fn p_value(p_value: f64) -> Value {
    if p_value < 0.001 { m("plainPBelow", &[("p", num("fixed3", 0.001))]) } else { m("plainPIs", &[("p", num("p", p_value))]) }
}

/// A test of an estimate against a value, as plain words tell it.
pub struct TestStory<'a> {
    /// What is estimated, as a nested message: "the true average of Diameter".
    pub subject: Value,
    /// What the data show, a sentence or more after the question.
    pub seen: Vec<Value>,
    /// The value tested against, formatted, if there is a test.
    pub h: Option<Value>,
    /// `not-equal`, `less` or `greater`.
    pub alternative: &'a str,
    pub level: f64,
    pub p: Option<f64>,
    /// When luck alone would explain it, as a clause after "if": "the true average were exactly 25".
    pub nothing: Value,
    /// The interval's ends, formatted; an end is None when the alternative or the data give none.
    pub lower: Option<Value>,
    pub upper: Option<Value>,
    /// Which way the estimate lies from the value tested against (estimate − value, or its sign),
    /// when it is known in the value's own units: a one-sided test whose data lie on the other side
    /// is told so, rather than read as wanting more data.
    pub leans: Option<f64>,
}

/// The level of significance as the level gives it (0.05, 0.0001).
pub fn alpha_of(level: f64) -> f64 {
    statlab_data::js::number(&statlab_data::js::to_precision(1.0 - level, 12))
}

/// In plain words for a test: the question with what the data show and the answer, how sure it is,
/// and the likely range, a paragraph each; and whether the test found evidence (None without a test,
/// or when a one-sided test's data lie on the other side).
pub fn test_story(story: &TestStory) -> (Vec<Value>, Option<bool>) {
    let subject = &story.subject;
    let mut plain = Vec::new();
    let question = match (&story.h, story.alternative) {
        (None, _) => m("plainQRange", &[("subject", subject.clone())]),
        (Some(h), "less") => m("plainQLess", &[("subject", subject.clone()), ("h", h.clone())]),
        (Some(h), "greater") => m("plainQGreater", &[("subject", subject.clone()), ("h", h.clone())]),
        (Some(h), _) => m("plainQNotEqual", &[("subject", subject.clone()), ("h", h.clone())]),
    };
    let mut opening = vec![question];
    opening.extend(story.seen.iter().cloned());
    let significant = match (&story.h, story.p) {
        (Some(h), Some(pv)) if pv.is_finite() => {
            let below = pv < alpha_of(story.level);
            let other = !below
                && match (story.alternative, story.leans) {
                    ("less", Some(gap)) => gap > 0.0,
                    ("greater", Some(gap)) => gap < 0.0,
                    _ => false,
                };
            let key = match (below, story.alternative) {
                (false, "less") if other => "plainOtherLess",
                (false, "greater") if other => "plainOtherGreater",
                (true, "less") => "plainYesLess",
                (true, "greater") => "plainYesGreater",
                (true, _) => "plainYesNotEqual",
                (false, "less") => "plainNoLess",
                (false, "greater") => "plainNoGreater",
                (false, _) => "plainNoNotEqual",
            };
            opening.push(m(key, &[("subject", subject.clone()), ("h", h.clone())]));
            plain.push(join(std::mem::take(&mut opening)));
            let cutoff_key = if below {
                "plainBelowCutoff"
            } else if other {
                "plainCutoffOther"
            } else {
                "plainAboveCutoff"
            };
            plain.push(join(vec![
                m(
                    if other { "plainHowSureOther" } else { "plainHowSure" },
                    &[("nothing", story.nothing.clone()), ("p", p_value(pv)), ("chance", chance(pv))],
                ),
                m(cutoff_key, &[("cutoff", cutoff(alpha_of(story.level)))]),
            ]));
            // With the data on the other side, measuring more would not help, so the next step is
            // the one for a range alone.
            if other { None } else { Some(below) }
        }
        _ => {
            plain.push(join(std::mem::take(&mut opening)));
            None
        }
    };
    let range = match (story.alternative, &story.lower, &story.upper) {
        ("less", _, Some(upper)) => m("plainRangeAtMost", &[("subject", subject.clone()), ("upper", upper.clone())]),
        ("greater", Some(lower), _) => m("plainRangeAtLeast", &[("subject", subject.clone()), ("lower", lower.clone())]),
        ("not-equal", Some(lower), Some(upper)) => {
            m("plainRangeBoth", &[("subject", subject.clone()), ("lower", lower.clone()), ("upper", upper.clone())])
        }
        _ => m("plainRangeNone", &[("subject", subject.clone())]),
    };
    plain.push(if range["key"] == "plainRangeNone" {
        range
    } else {
        join(vec![range, m("plainLikely", &[("level", num("percent", story.level)), ("share", share(story.level))])])
    });
    (plain, significant)
}

/// A p-value for The details, to as many digits as tell it from α (as the readings give it).
pub fn p_detail(p_value: Option<f64>, level: f64) -> Value {
    let pv = p_value.unwrap_or(f64::NAN);
    num(&format!("sig{}", crate::views::p_digits(pv, alpha_of(level))), pv)
}

/// A word that needs explaining where it first appears in plain words, in each language, with the
/// words that explain it: the sentence of its first use must hold one of them. A word is matched
/// at the start of a word of the text, in any of its forms (plurals, feminines, other spellings).
pub struct Term {
    pub words: [&'static [&'static str]; 2],
    pub explained_by: [&'static [&'static str]; 2],
}

/// The statistical words plain words may use, each only where it is explained: the glossary's
/// (crates/statlab-site's `glossary.rs`) that plain words need, and a few more.
pub const TERMS: &[Term] = &[
    Term { words: [&["p-value", "p value"], &["valor p", "valores p"]], explained_by: [&["chance"], &["probabilidad"]] },
    Term {
        words: [&["significance level", "level of significance"], &["nivel de significancia", "niveles de significancia"]],
        explained_by: [&["cutoff"], &["umbral"]],
    },
    Term { words: [&["confiden"], &["confianza"]], explained_by: [&["catches", "out of every"], &["atrapa", "de cada"]] },
    Term {
        words: [&["standard deviation"], &["desviación estándar", "desviaciones estándar"]],
        explained_by: [&["typical distance"], &["distancia típica", "distancias típicas"]],
    },
    Term { words: [&["median"], &["mediana"]], explained_by: [&["middle"], &["en medio", "del medio"]] },
    Term { words: [&["outlier"], &["atípic"]], explained_by: [&["far from the rest"], &["lejos del resto"]] },
    Term {
        words: [&["correlat"], &["correlaci"]],
        explained_by: [&["move together", "moves together", "moves with"], &["se mueven junt", "se mueve junt", "se mueve con"]],
    },
    Term {
        words: [&["bell-shaped", "bell curve"], &["forma de campana"]],
        explained_by: [&["most values", "most of the values"], &["la mayoría de los valores", "la mayoría cerca"]],
    },
    Term { words: [&["statistically significant"], &["estadísticamente significativ"]], explained_by: [&["luck"], &["azar"]] },
    Term {
        // Whole words, so that "potenciación del gradiente" is not one of them.
        words: [&["power"], &["potencia ", "potencias "]],
        explained_by: [&["chance of noticing", "chance of catching"], &["probabilidad de notar", "probabilidad de detectar"]],
    },
    Term {
        words: [&["margin of error", "margins of error"], &["margen de error", "márgenes de error"]],
        explained_by: [&["within"], &["a no más de", "dentro de"]],
    },
    Term {
        words: [&["tolerance interval"], &["intervalo de tolerancia", "intervalos de tolerancia"]],
        explained_by: [&["covers"], &["cubre"]],
    },
    Term {
        words: [&["control limit"], &["límite de control", "límites de control"]],
        explained_by: [&["expected", "ordinary"], &["esperad", "ordinari"]],
    },
    Term {
        words: [&["control chart"], &["gráfica de control", "gráficas de control"]],
        explained_by: [
            &["over time", "in time order", "in the order", "one after another"],
            &["a lo largo del tiempo", "en el orden", "en orden", "uno tras otro"],
        ],
    },
    Term {
        words: [&["subgroup"], &["subgrupo"]],
        explained_by: [&["measured together", "taken together", "small group"], &["medid", "tomad", "grupo pequeño", "grupos pequeños"]],
    },
    Term { words: [&["histogram"], &["histograma"]], explained_by: [&["bar"], &["barra"]] },
    Term {
        words: [&["capab"], &["capacidad"]],
        explained_by: [
            &["fits inside", "fit inside", "inside the spec", "within the spec"],
            &["cabe", "dentro de la especificación", "dentro de las especificaciones"],
        ],
    },
    Term { words: [&["interaction"], &["interacci"]], explained_by: [&["depends on"], &["depende de"]] },
    Term { words: [&["resampl"], &["remuestr"]], explained_by: [&["draw", "reshuffl", "shuffl"], &["saca", "baraj", "revuelv"]] },
    Term {
        words: [&["repeatab"], &["repetibilidad"]],
        explained_by: [
            &["same part again", "measured again", "pieces of the same part"],
            &["misma pieza otra vez", "medida otra vez", "especímenes de la misma pieza"],
        ],
    },
    Term {
        words: [&["reproducib"], &["reproducibilidad"]],
        explained_by: [&["different people", "different operators"], &["distintas personas", "distintos operadores"]],
    },
];

/// Words plain words never use: the reader would need a textbook for them. A word ending in a
/// space must end where the text's word ends ("statistic" but not "statistics").
pub const BANNED: [&[&str]; 2] = [
    &[
        "hypothes",
        "null ",
        "statistic ",
        "degrees of freedom",
        "alpha",
        "sigma",
        "variance",
        "chi-square",
        "anova",
        "t-test",
        "z-test",
        "f-test",
        "standard error",
        "normality",
        "nonparametric",
        "parameter",
        "quantile",
        "percentile",
        "residual",
        "estimator",
        "asymptotic",
        "kurtosis",
        "skewness",
    ],
    &[
        "hipótesis",
        "nula",
        "estadístico ",
        "estadísticos ",
        "grados de libertad",
        "alfa",
        "sigma",
        "varianza",
        "chi-cuadrad",
        "anova",
        "prueba t",
        "prueba z",
        "prueba f",
        "error estándar",
        "errores estándar",
        "normalidad",
        "no paramétric",
        "parámetro",
        "cuantil",
        "percentil",
        "residuo",
        "estimador",
        "asintótic",
        "curtosis",
    ],
];

/// Symbols plain words never use.
pub const SYMBOLS: &[char] = &[
    'σ', 'μ', 'α', 'β', 'γ', 'δ', 'Δ', 'ε', 'η', 'θ', 'κ', 'λ', 'ν', 'π', 'ρ', 'τ', 'φ', 'Φ', 'χ', 'ω', 'Ω', 'Σ', '∑', '±', '√', '≤', '≥',
    '≠', '≈', '=', '<', '>', '+', '^', '*', '²', '³', '⁰', '¹', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹', 'ⁿ', '₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇',
    '₈', '₉', 'ᵢ', 'ⱼ', 'ₙ', '×', '÷', '∞', '\u{0304}', '\u{0302}',
];

/// The sentences of a text: split after a full stop, question or exclamation mark, and any closing
/// bracket or quote after it, followed by a space, so decimals stay whole.
pub fn sentences(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((_, c)) = chars.next() {
        if !matches!(c, '.' | '?' | '!') {
            continue;
        }
        while let Some(&(_, close)) = chars.peek() {
            if matches!(close, ')' | ']' | '"' | '”' | '’' | '»' | '\'') {
                chars.next();
            } else {
                break;
            }
        }
        if let Some(&(space, ' ')) = chars.peek() {
            out.push(&text[start..space]);
            start = space + 1;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// Whether a word starts a word of the text: a stem matches any ending ("hypothes" in
/// "hypotheses"), but not inside another word ("variance" in "covariance"); a word ending in a
/// space, or whose last word is one letter, must end there ("prueba t" is not "prueba tiende").
fn banned_in(text: &str, word: &str) -> bool {
    let whole = word.ends_with(' ');
    let word = word.trim_end();
    let short_end = word.rsplit(' ').next().is_some_and(|last| last.chars().count() == 1);
    text.match_indices(word).any(|(at, _)| {
        let starts = text[..at].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
        let ends = !(whole || short_end) || text[at + word.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        starts && ends
    })
}

/// Whether plain words keep their rules: no symbol, no banned word, and each statistical word
/// explained in the sentence where it first appears in the section (the whole In plain words of a
/// result, every paragraph read in order). The error names what broke a rule.
pub fn check(paragraphs: &[String], lang: Lang) -> Result<(), String> {
    let index = if lang == Lang::En { 0 } else { 1 };
    let text = paragraphs.join(" ");
    if let Some(symbol) = text.chars().find(|c| SYMBOLS.contains(c)) {
        return Err(format!("a symbol, {symbol}, in: {text}"));
    }
    let lower = text.to_lowercase();
    if let Some(word) = BANNED[index].iter().find(|word| banned_in(&lower, word)) {
        return Err(format!("a word plain words don't use, \"{word}\", in: {text}"));
    }
    for term in TERMS {
        let words = term.words[index];
        if let Some(sentence) = sentences(&lower).into_iter().find(|sentence| words.iter().any(|word| banned_in(sentence, word)))
            && !term.explained_by[index].iter().any(|explanation| sentence.contains(explanation))
        {
            return Err(format!("\"{}\" is not explained where it first appears: {sentence}", words[0]));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(value: &Value) -> String {
        crate::views::test_result::render(std::slice::from_ref(value), 0.0, statlab_data::regional::DEFAULT_REGIONAL, Lang::En).join(" ")
    }

    #[test]
    fn says_a_chance_as_an_everyday_frequency() {
        assert_eq!(written(&chance(0.03)), "about 3 times in 100");
        assert_eq!(written(&chance(0.0123)), "about once in 100");
        assert_eq!(written(&chance(0.0042)), "about 4 times in a thousand");
        assert_eq!(written(&chance(0.00004)), "about 4 times in a hundred thousand");
        assert_eq!(written(&chance(0.84)), "about 84 times in 100");
        assert_eq!(written(&chance(0.999)), "almost every time");
        assert_eq!(written(&chance(1e-9)), "less than once in a million");
        assert_eq!(written(&chance(0.000_000_6)), "about once in a million");
    }

    #[test]
    fn says_a_cutoff_exactly() {
        assert_eq!(written(&cutoff(0.05)), "5 in 100");
        assert_eq!(written(&cutoff(0.01)), "1 in 100");
        assert_eq!(written(&cutoff(0.025)), "25 in a thousand");
        assert_eq!(written(&cutoff(0.001)), "1 in a thousand");
    }

    /// Every message of In plain words, in every family and both languages, keeps the rules by
    /// itself, whatever branch a result takes; its values are left as a neutral word. A message
    /// that uses a word explained by the message before it in every story that tells it is listed
    /// in `EXPLAINED_BEFORE`.
    #[test]
    fn every_plain_message_keeps_the_rules_by_itself() {
        const EXPLAINED_BEFORE: &[&str] = &[
            // The p-value, by the story's answer before it.
            "plainBasicExactDiffers",
            "plainTablesQuickDiffers",
            // An outlier, by the question before it.
            "plainAssocOutlierYes",
            // The power, by plainPwIntro.
            "plainPwPowerRow",
            "plainPwSizeRow",
            // The power, by plainDesIntro.
            "plainDesPowerRow",
            "plainDesRepRow",
            "plainDesEffectAny",
            // The confidence, by plainTiIntro.
            "plainTiShort",
            "plainTiTargetNone",
            // The median, by plainSumCenter, plainBoxWhat, plainBoxRow's story, plainDotRow or plainRcWhat.
            "plainSumRight",
            "plainSumLeft",
            "plainGsMedian",
            "plainBoxRow",
            "plainBoxCompare",
            "plainBoxNext",
            "plainDotCompare",
            "plainRcRow",
            "plainRcRuns",
            // The standard deviation, by plainSumSpread.
            "plainGsIntervals",
            // A bell curve, by plainBellQuestion.
            "plainBellP",
            "plainBellPBelow",
            "plainBellPAbove",
            "plainBellNot",
            "plainBellFits",
            "plainBellLarge",
            "plainBellPlot",
            // A histogram, by plainHistWhat.
            "plainHistNext",
            // The correlation, by plainScatterR.
            "plainScatterRAgain",
            "plainScatterNext",
            // The control limits, by plainCcWhat.
            "plainCcPanel",
            "plainCcPanelUpper",
        ];
        let mut problems = Vec::new();
        for (key, text) in all() {
            if !key.starts_with("plain") || EXPLAINED_BEFORE.contains(key) {
                continue;
            }
            for (lang, text) in [(Lang::En, text.en), (Lang::Es, text.es)] {
                let mut neutral = String::new();
                let mut rest = text;
                while let Some(open) = rest.find('{') {
                    let close = rest[open..].find('}').map_or(rest.len(), |at| open + at + 1);
                    neutral.push_str(&rest[..open]);
                    neutral.push('X');
                    rest = &rest[close..];
                }
                neutral.push_str(rest);
                if let Err(error) = check(&[neutral], lang) {
                    problems.push(format!("{key} ({lang:?}): {error}"));
                }
            }
        }
        assert!(problems.is_empty(), "{}", problems.join("\n"));
    }

    #[test]
    fn says_a_share_of_every_hundred_or_thousand() {
        assert_eq!(written(&share(0.95)), "95 of every 100");
        assert_eq!(written(&share(0.999)), "999 of every thousand");
        assert_eq!(written(&share(0.975)), "975 of every thousand");
    }

    #[test]
    fn an_exact_p_at_the_cutoff_is_not_below_it() {
        let story = TestStory {
            subject: p("plainEmpty"),
            seen: Vec::new(),
            h: Some(num("number", 5.0)),
            alternative: "not-equal",
            level: 0.95,
            p: Some(0.05),
            nothing: p("plainEmpty"),
            lower: None,
            upper: None,
            leans: None,
        };
        assert_eq!(test_story(&story).1, Some(false));
        assert_eq!(test_story(&TestStory { p: Some(0.049_999), ..story }).1, Some(true));
    }

    #[test]
    fn a_one_sided_test_with_data_on_the_other_side_says_so() {
        let told = |alternative: &str, leans: Option<f64>| {
            let story = TestStory {
                subject: p("plainEmpty"),
                seen: Vec::new(),
                h: Some(num("number", 0.0)),
                alternative,
                level: 0.95,
                p: Some(1.0),
                nothing: p("plainEmpty"),
                lower: None,
                upper: None,
                leans,
            };
            test_story(&story).0.iter().map(written).collect::<Vec<_>>().join(" ")
        };
        let text = told("less", Some(1.27));
        assert!(text.contains("the data point the other way"), "{text}");
        assert!(text.contains("Measuring more will not change"), "{text}");
        assert!(!text.contains("not enough to tell"), "{text}");
        // The same p on the side asked about, or with the side unknown, reads as before.
        for leans in [Some(-1.27), None] {
            let text = told("less", leans);
            assert!(text.contains("not enough to tell") && !text.contains("other way"), "{text}");
        }
        let greater = told("greater", Some(-0.5));
        assert!(greater.contains("looks to be below"), "{greater}");
    }

    #[test]
    fn holds_plain_words_to_their_rules() {
        let ok = |text: &str| check(&[text.to_owned()], Lang::En);
        assert!(ok("The p-value, the chance of data this far apart from luck alone, is 0.03.").is_ok());
        assert!(ok("Here the p-value is 0.03.").is_err());
        assert!(ok("The average is 5 ± 2.").is_err());
        assert!(ok("We reject the null hypothesis.").is_err());
        assert!(ok("Covariance says whether they move together.").is_ok());
        assert!(ok("Its variance is 4.").is_err());
        assert!(check(&["La prueba tiende a conservarlo.".to_owned()], Lang::Es).is_ok());
        assert!(check(&["Usa la prueba t.".to_owned()], Lang::Es).is_err());
        // A word explained once may be used again.
        assert!(ok("The median, the value in the middle, is 4. The median moved.").is_ok());
        assert!(check(&["El valor p es 0,03.".to_owned()], Lang::Es).is_err());
        assert!(check(&["El valor p, la probabilidad de ver algo así por azar, es 0,03.".to_owned()], Lang::Es).is_ok());
    }

    #[test]
    fn splits_sentences_but_not_decimals() {
        assert_eq!(sentences("It is 0.03. Then: more"), ["It is 0.03.", "Then: more"]);
    }

    #[test]
    fn says_the_same_placeholders_in_both_languages() {
        let placeholders = |text: &str| {
            let mut found: Vec<String> =
                text.split('{').skip(1).filter_map(|part| part.split_once('}').map(|(name, _)| name.to_owned())).collect();
            found.sort();
            found.dedup();
            found
        };
        for (name, text) in all() {
            assert_eq!(placeholders(text.en), placeholders(text.es), "{name}");
        }
    }
}
