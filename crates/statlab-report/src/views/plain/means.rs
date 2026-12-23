//! In plain words and The details for the tests of means: 1-sample Z, 1-sample t, 2-sample t and
//! paired t (P2a). They are worked out from the saved result, so results saved before P3 read both ways too.

use serde_json::{Value, json};

use super::{TestStory, join, m, num, p_detail, test_story};
use crate::i18n::Lang;
use crate::views::results::{MeansTestEstimate, MeansTestResult};
use crate::views::test_result::render;
use statlab_data::js;
use statlab_data::regional::Regional;

words! {
    plainMeansSubjectOne: "the true average of {name}", "el promedio verdadero de {name}";
    plainMeansSubjectTwo: "the true gap between the averages ({a} minus {b})", "la diferencia verdadera entre los promedios ({a} menos {b})";
    plainMeansSubjectPaired: "the true average difference ({a} minus {b})", "la diferencia promedio verdadera ({a} menos {b})";
    plainMeansIfOne: "the true average were exactly {h}", "el promedio verdadero fuera exactamente {h}";
    plainMeansIfSame: "both had the same true average", "los dos tuvieran el mismo promedio verdadero";
    plainMeansIfGap: "the true gap were exactly {h}", "la diferencia verdadera fuera exactamente {h}";
    plainMeansIfNoDifference: "there were no difference on average", "no hubiera diferencia en promedio";
    plainMeansIfDifference: "the true average difference were exactly {h}", "la diferencia promedio verdadera fuera exactamente {h}";
    plainMeansSeenOne: "The {n} values of {name} average {mean}.", "Los {n} valores de {name} promedian {mean}.";
    plainMeansSeenOneValue: "The one value of {name} is {mean}.", "El único valor de {name} es {mean}.";
    plainMeansSeenTwo: "{a} averages {m1} over {n1} values and {b} averages {m2} over {n2}: a gap of {diff}.", "{a} promedia {m1} en {n1} valores y {b} promedia {m2} en {n2}: una diferencia de {diff}.";
    plainMeansSeenPaired: "Over the {n} items measured both ways, {a} minus {b} averages {diff}.", "En las {n} unidades medidas de las dos formas, {a} menos {b} promedia {diff}.";
    plainMeansKnownSpread: "The answer also takes the spread of the process as known from past data: a typical distance of {sigma} between a value and the average.", "La respuesta también da por conocida la dispersión del proceso, de datos anteriores: una distancia típica de {sigma} entre un valor y el promedio.";
    plainMeansMissingPairsOne: "1 row had only one of the two values and was left out.", "Se dejó fuera 1 fila que tenía solo uno de los dos valores.";
    plainMeansMissingPairs: "{count} rows had only one of the two values and were left out.", "Se dejaron fuera {count} filas que tenían solo uno de los dos valores.";
    plainMeansNextOne: "Next: if the average should be {h}, look for what moved it (a setting, a material, a shift) and measure again once it is fixed.", "Siguiente paso: si el promedio debería ser {h}, busca qué lo movió (un ajuste, un material, un turno) y vuelve a medir cuando lo corrijas.";
    plainMeansNextTwo: "Next: find out what makes {a} and {b} differ before acting on it, and confirm it with new data.", "Siguiente paso: averigua qué hace diferentes a {a} y {b} antes de actuar, y confírmalo con datos nuevos.";
    plainMeansNextPaired: "Next: decide whether a difference this size matters in practice, and look for its cause.", "Siguiente paso: decide si una diferencia de este tamaño importa en la práctica y busca su causa.";

    detailsMeansOneZ: "1-sample Z test of H₀: μ = {h} against H₁: μ {op} {h} at α = {alpha}, with σ = {sigma} known: SE = σ/√n = {se}, z = (x̄ − μ₀)/SE = ({mean} − {h})/{se} = {statistic}; p = {p} from the standard normal distribution.", "Prueba Z de 1 muestra de H₀: μ = {h} contra H₁: μ {op} {h} con α = {alpha} y σ = {sigma} conocida: EE = σ/√n = {se}, z = (x̄ − μ₀)/EE = ({mean} − {h})/{se} = {statistic}; p = {p} de la distribución normal estándar.";
    detailsMeansOneT: "1-sample t test of H₀: μ = {h} against H₁: μ {op} {h} at α = {alpha}: SE = s/√n = {se}, t = (x̄ − μ₀)/SE = ({mean} − {h})/{se} = {statistic}, with n − 1 = {df} degrees of freedom; p = {p} from Student's t distribution.", "Prueba t de 1 muestra de H₀: μ = {h} contra H₁: μ {op} {h} con α = {alpha}: EE = s/√n = {se}, t = (x̄ − μ₀)/EE = ({mean} − {h})/{se} = {statistic}, con n − 1 = {df} grados de libertad; p = {p} de la distribución t de Student.";
    detailsMeansWelch: "Welch's 2-sample t test of H₀: μ₁ − μ₂ = {h} against H₁: μ₁ − μ₂ {op} {h} at α = {alpha}, without assuming equal variances: SE = √(s₁²/n₁ + s₂²/n₂) = {se}, t = (x̄₁ − x̄₂ − δ₀)/SE = ({mean} − {h})/{se} = {statistic}, with the Welch–Satterthwaite degrees of freedom ν = {df} (not truncated); p = {p}.", "Prueba t de 2 muestras de Welch de H₀: μ₁ − μ₂ = {h} contra H₁: μ₁ − μ₂ {op} {h} con α = {alpha}, sin suponer varianzas iguales: EE = √(s₁²/n₁ + s₂²/n₂) = {se}, t = (x̄₁ − x̄₂ − δ₀)/EE = ({mean} − {h})/{se} = {statistic}, con los grados de libertad de Welch–Satterthwaite ν = {df} (sin truncar); p = {p}.";
    detailsMeansPooled: "Pooled 2-sample t test of H₀: μ₁ − μ₂ = {h} against H₁: μ₁ − μ₂ {op} {h} at α = {alpha}, assuming equal variances: sₚ = {sp}, SE = sₚ√(1/n₁ + 1/n₂) = {se}, t = (x̄₁ − x̄₂ − δ₀)/SE = ({mean} − {h})/{se} = {statistic}, with n₁ + n₂ − 2 = {df} degrees of freedom; p = {p}.", "Prueba t de 2 muestras combinada de H₀: μ₁ − μ₂ = {h} contra H₁: μ₁ − μ₂ {op} {h} con α = {alpha}, suponiendo varianzas iguales: sₚ = {sp}, EE = sₚ√(1/n₁ + 1/n₂) = {se}, t = (x̄₁ − x̄₂ − δ₀)/EE = ({mean} − {h})/{se} = {statistic}, con n₁ + n₂ − 2 = {df} grados de libertad; p = {p}.";
    detailsMeansPaired: "Paired t test on the differences d = {a} − {b}, of H₀: μ_d = {h} against H₁: μ_d {op} {h} at α = {alpha}: SE = s_d/√n = {se}, t = (d̄ − δ₀)/SE = ({mean} − {h})/{se} = {statistic}, with n − 1 = {df} degrees of freedom; p = {p}.", "Prueba t pareada sobre las diferencias d = {a} − {b}, de H₀: μ_d = {h} contra H₁: μ_d {op} {h} con α = {alpha}: EE = s_d/√n = {se}, t = (d̄ − δ₀)/EE = ({mean} − {h})/{se} = {statistic}, con n − 1 = {df} grados de libertad; p = {p}.";
    detailsMeansIntervalZ: "The {level} interval is the estimate ± z* × SE, with z* from the standard normal distribution: {interval}.", "El intervalo de {level} es la estimación ± z* × EE, con z* de la distribución normal estándar: {interval}.";
    detailsMeansIntervalT: "The {level} interval is the estimate ± t* × SE, with t* from Student's t distribution with {df} degrees of freedom: {interval}.", "El intervalo de {level} es la estimación ± t* × EE, con t* de la distribución t de Student con {df} grados de libertad: {interval}.";
    detailsMeansBound: "A one-sided test gives a one-sided bound, the estimate {sign} t* × SE (z* for the Z test) with all of 1 − {level} in one tail: {interval}.", "Una prueba de un lado da una cota de un lado, la estimación {sign} t* × EE (z* en la prueba Z), con todo 1 − {level} en una cola: {interval}.";
    detailsMeansAssumeZ: "Assumes independent observations from a stable process and σ known in advance; x̄ is then normal for a normal population, and close to normal by the central limit theorem for larger n (here n = {n}).", "Supone observaciones independientes de un proceso estable y σ conocida de antemano; x̄ es normal si la población lo es, y casi normal por el teorema del límite central cuando n crece (aquí n = {n}).";
    detailsMeansAssumeT: "Assumes independent observations from a stable process and a normal population; the t test is robust to moderate skewness once a sample has about 30 values (here n = {n}). Check the shape with a histogram or Stat › Basic Statistics › Normality test.", "Supone observaciones independientes de un proceso estable y una población normal; la prueba t tolera una asimetría moderada cuando la muestra tiene unos 30 valores (aquí n = {n}). Revisa la forma con un histograma o con Estadísticas › Estadística básica › Prueba de normalidad.";
    detailsMeansAssumePooled: "The pooled test also assumes equal population variances (here s₁ = {s1} and s₂ = {s2}); Welch's test, the default, does not.", "La prueba combinada supone además varianzas poblacionales iguales (aquí s₁ = {s1} y s₂ = {s2}); la de Welch, la predeterminada, no.";
    detailsMeansReference: "Reference: Montgomery and Runger, Applied Statistics and Probability for Engineers, sections 9-2 and 9-3 (one sample), 10-2 to 10-4 (two samples and paired data); Welch (1947), Biometrika 34, 28–35.", "Referencia: Montgomery y Runger, Applied Statistics and Probability for Engineers, secciones 9-2 y 9-3 (una muestra), 10-2 a 10-4 (dos muestras y datos pareados); Welch (1947), Biometrika 34, 28–35.";
}

fn text(value: &str) -> Value {
    json!(value)
}

/// A value the person typed, as they typed it.
fn typed(value: f64) -> Value {
    num("typed", value)
}

/// A statistic, to one decimal more than the data, as the table shows it.
fn stat(value: Option<f64>) -> Value {
    num("stat", value.unwrap_or(f64::NAN))
}

/// The operator of the alternative hypothesis.
fn op(alternative: &str) -> &'static str {
    match alternative {
        "less" => "<",
        "greater" => ">",
        _ => "≠",
    }
}

/// Plain words and details for one estimate.
#[allow(clippy::too_many_arguments)]
fn estimate_story(
    result: &MeansTestResult,
    estimate: &MeansTestEstimate,
    names: &[String],
    plain: &mut Vec<Value>,
    details: &mut Vec<Value>,
    row: usize,
) {
    let test = result.test.as_str();
    let alternative = result.alternative.as_str();
    let alpha = js::number(&js::to_precision(1.0 - result.level, 12));
    let (a, b) = (names.first().cloned().unwrap_or_default(), names.get(1).cloned().unwrap_or_default());
    let one_name = estimate.name.clone().map_or_else(|| a.clone(), |_| names.get(row).cloned().unwrap_or_default());
    let subject = match test {
        "two-t" => m("plainMeansSubjectTwo", &[("a", text(&a)), ("b", text(&b))]),
        "paired-t" => m("plainMeansSubjectPaired", &[("a", text(&a)), ("b", text(&b))]),
        _ => m("plainMeansSubjectOne", &[("name", text(&one_name))]),
    };

    // What was asked, what the data show, the answer, how sure, and the likely range.
    let h = result.hypothesized;
    let seen = match test {
        "two-t" => {
            let row = |i: usize| result.rows.get(i);
            m(
                "plainMeansSeenTwo",
                &[
                    ("a", text(&a)),
                    ("b", text(&b)),
                    ("m1", stat(row(0).and_then(|r| r.mean))),
                    ("m2", stat(row(1).and_then(|r| r.mean))),
                    ("n1", num("count", row(0).map_or(f64::NAN, |r| r.n))),
                    ("n2", num("count", row(1).map_or(f64::NAN, |r| r.n))),
                    ("diff", stat(estimate.estimate)),
                ],
            )
        }
        "paired-t" => m(
            "plainMeansSeenPaired",
            &[
                ("a", text(&a)),
                ("b", text(&b)),
                ("n", num("count", result.rows.last().map_or(f64::NAN, |r| r.n))),
                ("diff", stat(estimate.estimate)),
            ],
        ),
        _ => m(
            if result.rows.get(row).is_some_and(|r| r.n == 1.0) { "plainMeansSeenOneValue" } else { "plainMeansSeenOne" },
            &[
                ("name", text(&one_name)),
                ("n", num("count", result.rows.get(row).map_or(f64::NAN, |r| r.n))),
                ("mean", stat(estimate.estimate)),
            ],
        ),
    };
    let nothing = match (test, h.unwrap_or(f64::NAN)) {
        ("two-t", 0.0) => m("plainMeansIfSame", &[]),
        ("two-t", h) => m("plainMeansIfGap", &[("h", typed(h))]),
        ("paired-t", 0.0) => m("plainMeansIfNoDifference", &[]),
        ("paired-t", h) => m("plainMeansIfDifference", &[("h", typed(h))]),
        (_, h) => m("plainMeansIfOne", &[("h", typed(h))]),
    };
    let (story, significant) = test_story(&TestStory {
        subject,
        seen: vec![seen],
        h: h.map(typed),
        alternative,
        level: result.level,
        p: estimate.p,
        nothing,
        lower: estimate.lower.map(|lower| stat(Some(lower))),
        upper: estimate.upper.map(|upper| stat(Some(upper))),
        leans: estimate.estimate.zip(h).map(|(estimate, h)| estimate - h),
    });
    let ranged = story.last().is_some_and(|last| last["key"] != "plainRangeNone");
    plain.extend(story);

    // The details: the test with this result's numbers, and its interval.
    if let (Some(h), Some(_)) = (h, estimate.p) {
        let key = match test {
            "one-z" => "detailsMeansOneZ",
            "two-t" if result.pooled => "detailsMeansPooled",
            "two-t" => "detailsMeansWelch",
            "paired-t" => "detailsMeansPaired",
            _ => "detailsMeansOneT",
        };
        details.push(m(
            key,
            &[
                ("h", typed(h)),
                ("op", text(op(alternative))),
                ("alpha", typed(alpha)),
                ("sigma", typed(result.sigma.unwrap_or(f64::NAN))),
                ("se", stat(estimate.se)),
                ("mean", stat(estimate.estimate)),
                ("statistic", num("fixed2", estimate.statistic.unwrap_or(f64::NAN))),
                ("df", num("df", estimate.df.unwrap_or(f64::NAN))),
                ("p", p_detail(estimate.p, result.level)),
                ("sp", stat(result.pooled_stdev)),
                ("a", text(&a)),
                ("b", text(&b)),
            ],
        ));
    }
    if ranged {
        let interval = match alternative {
            "less" => stat(estimate.upper),
            "greater" => stat(estimate.lower),
            _ => json!({ "f": "interval:stat", "v": [estimate.lower, estimate.upper] }),
        };
        let level = num("percent", result.level);
        details.push(match alternative {
            "less" | "greater" => m(
                "detailsMeansBound",
                &[("level", level), ("sign", text(if alternative == "less" { "+" } else { "−" })), ("interval", interval)],
            ),
            _ if test == "one-z" => m("detailsMeansIntervalZ", &[("level", level), ("interval", interval)]),
            _ => {
                m("detailsMeansIntervalT", &[("level", level), ("df", num("df", estimate.df.unwrap_or(f64::NAN))), ("interval", interval)])
            }
        });
    }

    // What to do next.
    plain.push(match (significant, test) {
        (Some(true), "two-t") => m("plainMeansNextTwo", &[("a", text(&a)), ("b", text(&b))]),
        (Some(true), "paired-t") => m("plainMeansNextPaired", &[]),
        (Some(true), _) => m("plainMeansNextOne", &[("h", typed(h.unwrap_or(f64::NAN)))]),
        (Some(false), _) => m("plainNextMore", &[]),
        (None, _) => m("plainNextNarrow", &[]),
    });
}

/// In plain words and The details of a test of means.
pub fn means_story(result: &MeansTestResult, names: &[String], regional: Regional, lang: Lang) -> (Vec<String>, Vec<String>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    for (row, estimate) in result.estimates.iter().enumerate() {
        estimate_story(result, estimate, names, &mut plain, &mut details, row);
    }
    // What the answer leans on, once for every estimate.
    let smallest = result.rows.iter().map(|row| row.n).fold(f64::INFINITY, f64::min);
    let mut leans = Vec::new();
    if result.test == "one-z" {
        leans.push(m("plainMeansKnownSpread", &[("sigma", typed(result.sigma.unwrap_or(f64::NAN)))]));
    } else if smallest < 30.0 && smallest.is_finite() {
        leans.push(super::small_bell(smallest));
    }
    leans.push(m("plainFairSample", &[]));
    if let Some(count) = result.missing_pairs.filter(|count| *count > 0.0) {
        leans.push(if count == 1.0 {
            m("plainMeansMissingPairsOne", &[])
        } else {
            m("plainMeansMissingPairs", &[("count", num("count", count))])
        });
    }
    // Before the last paragraph, the next step of the last estimate.
    let next = plain.pop();
    plain.push(join(leans));
    plain.extend(next);

    details.push(m(if result.test == "one-z" { "detailsMeansAssumeZ" } else { "detailsMeansAssumeT" }, &[("n", num("count", smallest))]));
    if result.test == "two-t" && result.pooled {
        let sd = |i: usize| stat(result.rows.get(i).and_then(|row| row.stdev));
        details.push(m("detailsMeansAssumePooled", &[("s1", sd(0)), ("s2", sd(1))]));
    }
    details.push(m("detailsMeansReference", &[]));
    (render(&plain, result.decimals, regional, lang), render(&details, result.decimals, regional, lang))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::plain::check;
    use crate::views::results::MeansTestRow;
    use statlab_data::regional::DEFAULT_REGIONAL;

    fn result(test: &str, alternative: &str, hypothesized: Option<f64>, p: f64, pooled: bool) -> MeansTestResult {
        let row = |name: &str, n: f64| MeansTestRow {
            name: Some(name.to_owned()),
            n,
            missing: Some(0.0),
            mean: Some(10.2),
            stdev: Some(0.5),
            se: Some(0.158),
        };
        let (lower, upper) = match alternative {
            "less" => (None, Some(10.4)),
            "greater" => (Some(9.6), None),
            _ => (Some(9.6), Some(10.4)),
        };
        MeansTestResult {
            test: test.to_owned(),
            names: vec!["Width".to_owned(), "Length".to_owned()],
            summarized: false,
            decimals: 1.0,
            hypothesized,
            alternative: alternative.to_owned(),
            level: 0.95,
            sigma: (test == "one-z").then_some(0.5),
            pooled,
            rows: if test.starts_with("one") { vec![row("Width", 10.0)] } else { vec![row("Width", 10.0), row("Length", 12.0)] },
            estimates: vec![MeansTestEstimate {
                name: None,
                estimate: Some(0.2),
                se: Some(0.158),
                lower,
                upper,
                statistic: Some(1.27),
                df: Some(9.0),
                p: Some(p),
            }],
            pooled_stdev: pooled.then_some(0.5),
            missing_pairs: (test == "paired-t").then_some(2.0),
        }
    }

    #[test]
    fn every_variant_keeps_the_rules_of_plain_words_in_both_languages() {
        let names = ["Width".to_owned(), "Length".to_owned()];
        for test in ["one-z", "one-t", "two-t", "paired-t"] {
            for alternative in ["not-equal", "less", "greater"] {
                for (hypothesized, p) in [(Some(0.0), 0.0001), (Some(0.0), 0.3), (Some(10.0), 0.04), (None, f64::NAN)] {
                    for pooled in [false, true] {
                        let result = result(test, alternative, hypothesized, p, pooled);
                        for lang in [Lang::En, Lang::Es] {
                            let (plain, details) = means_story(&result, &names, DEFAULT_REGIONAL, lang);
                            let context = format!("{test} {alternative} {hypothesized:?} {p} {pooled} {lang:?}");
                            check(&plain, lang).unwrap_or_else(|error| panic!("{context}: {error}"));
                            assert!(plain.len() >= 3 && !details.is_empty(), "{context}");
                            assert!(plain.iter().chain(&details).all(|text| !text.contains('{')), "{context}: {plain:?} {details:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn says_what_the_test_found_in_everyday_words() {
        let result = result("one-t", "not-equal", Some(10.0), 0.03, false);
        let (plain, details) = means_story(&result, &["Width".to_owned()], DEFAULT_REGIONAL, Lang::En);
        let text = plain.join(" ");
        assert!(text.contains("You asked whether the true average of Width is different from 10."), "{text}");
        assert!(text.contains("So the answer is yes"), "{text}");
        assert!(text.contains("luck alone would give a gap like this about 3 times in 100"), "{text}");
        assert!(text.contains("With only 10 values"), "{text}");
        assert!(details.join(" ").contains("t = (x̄ − μ₀)/SE = (0.2000 − 10)/0.1580 = 1.27"), "{details:?}");
    }
}
