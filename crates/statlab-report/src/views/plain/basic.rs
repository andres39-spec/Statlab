//! In plain words and The details for the tests of proportions, rates and spreads (P2b): 1 and 2
//! proportions, 1- and 2-sample Poisson rates, 1 and 2 variances. The reader writes them into the
//! saved result from the engine's numbers.

use serde_json::{Value, json};

use super::{TestStory, alpha_of, join, m, num, p, p_detail, p_value, small_bell, test_story};

words! {
    plainBasicSubjectShare: "the true share of {event} in {name}", "la proporción verdadera de {event} en {name}";
    plainBasicEvents: "events", "eventos";
    plainBasicSubjectShareAll: "the true share of {event}", "la proporción verdadera de {event}";
    plainBasicSubjectRateAll: "the true rate", "la tasa verdadera";
    plainBasicSubjectSpreadAll: "the true spread", "la dispersión verdadera";
    plainBasicSeenShareAll: "{x} of the {n} items count as {event}: a share of {share}.", "{x} de los {n} elementos cuentan como {event}: una proporción de {share}.";
    plainBasicSeenRateAll: "You counted {total} occurrences in {n} units: a rate of {rate} {per}.", "Contaste {total} ocurrencias en {n} unidades: una tasa de {rate} {per}.";
    plainBasicSeenSpreadAll: "The {n} values sit a typical distance of {sd} from their average; that distance, the standard deviation, is how spread is measured here.", "Los {n} valores quedan a una distancia típica de {sd} de su promedio; esa distancia, la desviación estándar, es como se mide aquí la dispersión.";
    plainBasicSubjectRate: "the true rate of {name}", "la tasa verdadera de {name}";
    plainBasicSubjectShareGap: "the true gap between the shares of {event} ({a} minus {b})", "la diferencia verdadera entre las proporciones de {event} ({a} menos {b})";
    plainBasicSubjectRateGap: "the true gap between the rates ({a} minus {b})", "la diferencia verdadera entre las tasas ({a} menos {b})";
    plainBasicSubjectSpread: "the true spread of {name}", "la dispersión verdadera de {name}";
    plainBasicSubjectRatio: "the true ratio of the spreads ({a} divided by {b})", "la razón verdadera de las dispersiones ({a} entre {b})";
    plainBasicIfShare: "the true share were exactly {h}", "la proporción verdadera fuera exactamente {h}";
    plainBasicIfRate: "the true rate were exactly {h}", "la tasa verdadera fuera exactamente {h}";
    plainBasicIfSpread: "the true spread were exactly {h}", "la dispersión verdadera fuera exactamente {h}";
    plainBasicIfSameShare: "both had the same true share", "las dos tuvieran la misma proporción verdadera";
    plainBasicIfSameRate: "both had the same true rate", "las dos tuvieran la misma tasa verdadera";
    plainBasicIfGap: "the true gap were exactly {h}", "la diferencia verdadera fuera exactamente {h}";
    plainBasicIfSameSpread: "both had the same true spread", "las dos tuvieran la misma dispersión verdadera";
    plainBasicIfRatio: "the true ratio were exactly {h}", "la razón verdadera fuera exactamente {h}";
    plainBasicSeenShare: "{x} of the {n} items of {name} count as {event}: a share of {share}.", "{x} de los {n} elementos de {name} cuentan como {event}: una proporción de {share}.";
    plainBasicSeenRate: "{name} counts {total} occurrences in {n} units: a rate of {rate} {per}.", "{name} cuenta {total} ocurrencias en {n} unidades: una tasa de {rate} {per}.";
    plainBasicPerUnit: "per unit", "por unidad";
    plainBasicPerLength: "per {length} units", "por cada {length} unidades";
    plainBasicSeenShares: "{a} has {x1} of {n1} ({p1}) and {b} has {x2} of {n2} ({p2}): a gap of {diff}.", "{a} tiene {x1} de {n1} ({p1}) y {b} tiene {x2} de {n2} ({p2}): una diferencia de {diff}.";
    plainBasicSeenRates: "{a} has a rate of {r1} over {n1} units and {b} {r2} over {n2}: a gap of {diff}.", "{a} tiene una tasa de {r1} en {n1} unidades y {b} de {r2} en {n2}: una diferencia de {diff}.";
    plainBasicSeenSpread: "The {n} values of {name} sit a typical distance of {sd} from their average; that distance, the standard deviation, is how spread is measured here.", "Los {n} valores de {name} quedan a una distancia típica de {sd} de su promedio; esa distancia, la desviación estándar, es como se mide aquí la dispersión.";
    plainBasicSeenSpreads: "The values of {a} sit a typical distance of {s1} from their average and those of {b} {s2}, so the first spread is {ratio} times the second.", "Los valores de {a} quedan a una distancia típica de {s1} de su promedio y los de {b} a {s2}, así que la primera dispersión es {ratio} veces la segunda.";
    plainBasicExactDiffers: "The p-value above is from the exact test; the quicker approximate test, which the likely range comes from, gives {p}, on the other side of the cutoff, so treat the likely range as rough.", "El valor p de arriba es de la prueba exacta; la prueba aproximada, más rápida, de la que sale el rango probable, da {p}, del otro lado del umbral, así que toma el rango probable como aproximado.";
    plainBasicSmallCounts: "Some counts here are below 5, which makes this quick method rough; the exact method in the same dialog gives a better answer.", "Algunos conteos aquí son menores que 5, y eso vuelve tosco este método rápido; el método exacto del mismo cuadro de diálogo da una mejor respuesta.";
    plainBasicSpreadBell: "This answer leans heavily on the values following a bell-shaped curve: most values near the average and fewer far from it. Spreads are thrown off by a few extreme values much more than averages are, so check a histogram first: a chart of bars that count the values in each range.", "Esta respuesta depende mucho de que los valores sigan una curva en forma de campana: la mayoría de los valores cerca del promedio y menos lejos de él. Unos cuantos valores extremos desvían la dispersión mucho más que el promedio, así que revisa antes un histograma: una gráfica de barras que cuenta los valores en cada rango.";
    plainBasicIndependentItems: "The answer assumes each item or unit was counted on its own, with nothing linking one to the next, and the process ran steadily while you counted.", "La respuesta supone que cada elemento o unidad se contó por separado, sin nada que una a uno con el siguiente, y que el proceso estuvo estable mientras contabas.";
    plainBasicNextShift: "Next: if {subject} should be {h}, look for what moved it (a setting, a material, a shift) and check again once it is fixed.", "Siguiente paso: si {subject} debería ser {h}, busca qué la movió (un ajuste, un material, un turno) y vuelve a revisar cuando lo corrijas.";
    plainBasicNextCause: "Next: find out what makes {a} and {b} differ before acting on it, and confirm it with new data.", "Siguiente paso: averigua qué hace diferentes a {a} y {b} antes de actuar, y confírmalo con datos nuevos.";

    detailsBasicShare: "p̂ = x/n = {x}/{n} = {share} for {name}.", "p̂ = x/n = {x}/{n} = {share} para {name}.";
    detailsBasicBlaker: "The two-sided test and interval are exact, from the binomial distribution, by the adjusted Blaker method (Klaschka and Reiczigel 2021): the p-value sums every outcome no more likely than the one observed, ties within a relative 10⁻¹² counted, and the interval, which keeps its coverage at least {level}, is never wider than Clopper–Pearson's.", "La prueba y el intervalo de dos lados son exactos, de la distribución binomial, por el método de Blaker ajustado (Klaschka y Reiczigel 2021): el valor p suma todo resultado no más probable que el observado, con los empates dentro de 10⁻¹² relativo, y el intervalo, que mantiene su cobertura en al menos {level}, nunca es más ancho que el de Clopper–Pearson.";
    detailsBasicClopper: "The bound is Clopper–Pearson's, from the beta distribution, and the p-value the exact binomial tail.", "La cota es la de Clopper–Pearson, de la distribución beta, y el valor p la cola binomial exacta.";
    detailsBasicWilson: "Wilson's score interval, (p̂ + z²/2n ± z√(p̂(1 − p̂)/n + z²/4n²))/(1 + z²/n), and the score test z = (p̂ − p₀)/√(p₀(1 − p₀)/n).", "El intervalo de puntaje de Wilson, (p̂ + z²/2n ± z√(p̂(1 − p̂)/n + z²/4n²))/(1 + z²/n), y la prueba de puntaje z = (p̂ − p₀)/√(p₀(1 − p₀)/n).";
    detailsBasicAgresti: "The Agresti–Coull interval: z²/2 events and z²/2 non-events are added, p̃ = (x + z²/2)/(n + z²), and p̃ ± z√(p̃(1 − p̃)/(n + z²)); the p-value is the exact binomial one.", "El intervalo de Agresti–Coull: se suman z²/2 eventos y z²/2 no eventos, p̃ = (x + z²/2)/(n + z²), y p̃ ± z√(p̃(1 − p̃)/(n + z²)); el valor p es el binomial exacto.";
    detailsBasicNormalShare: "The normal approximation: p̂ ± z√(p̂(1 − p̂)/n), and z = (p̂ − p₀)/√(p₀(1 − p₀)/n).", "La aproximación normal: p̂ ± z√(p̂(1 − p̂)/n), y z = (p̂ − p₀)/√(p₀(1 − p₀)/n).";
    detailsBasicRate: "λ̂ = x/(n·t) = {total}/({n} × {length}) = {rate} for {name}.", "λ̂ = x/(n·t) = {total}/({n} × {length}) = {rate} para {name}.";
    detailsBasicRateExact: "The exact test compares the Poisson likelihoods (outcomes no more likely than the observed one), and the interval is Garwood's, [χ²(α/2; 2x)/2, χ²(1 − α/2; 2x + 2)/2]/(n·t).", "La prueba exacta compara las verosimilitudes de Poisson (los resultados no más probables que el observado), y el intervalo es el de Garwood, [χ²(α/2; 2x)/2, χ²(1 − α/2; 2x + 2)/2]/(n·t).";
    detailsBasicRateNormal: "The normal approximation: λ̂ ± z√(x)/(n·t), and z = (λ̂ − λ₀)/√(λ₀/(n·t)).", "La aproximación normal: λ̂ ± z√(x)/(n·t), y z = (λ̂ − λ₀)/√(λ₀/(n·t)).";
    detailsBasicTest: "Test of H₀: {symbol} = {h} against H₁: {symbol} {op} {h} at α = {alpha}: {statistic}p = {p}.", "Prueba de H₀: {symbol} = {h} contra H₁: {symbol} {op} {h} con α = {alpha}: {statistic}p = {p}.";
    detailsBasicZ: "z = {z}, ", "z = {z}, ";
    detailsBasicNone: "", "";
    detailsBasicShareGap: "p̂₁ − p̂₂ = {p1} − {p2} = {diff}; the normal test's z = {z} uses {pooling}, p = {p}.", "p̂₁ − p̂₂ = {p1} − {p2} = {diff}; la z = {z} de la prueba normal usa {pooling}, p = {p}.";
    detailsBasicPooledShare: "the pooled share p̂ = (x₁ + x₂)/(n₁ + n₂) in its standard error", "la proporción combinada p̂ = (x₁ + x₂)/(n₁ + n₂) en su error estándar";
    detailsBasicSeparateShares: "each sample's own share in its standard error", "la proporción propia de cada muestra en su error estándar";
    detailsBasicPooledRate: "the pooled rate in its standard error", "la tasa combinada en su error estándar";
    detailsBasicSeparateRates: "each sample's own rate in its standard error", "la tasa propia de cada muestra en su error estándar";
    detailsBasicFisher: "Fisher's exact test of H₀: p₁ = p₂ conditions on both margins (the hypergeometric distribution) and sums both tails, outcomes as likely as the observed one included: p = {p}.", "La prueba exacta de Fisher de H₀: p₁ = p₂ condiciona en ambos márgenes (la distribución hipergeométrica) y suma las dos colas, incluidos los resultados tan probables como el observado: p = {p}.";
    detailsBasicRateGap: "λ̂₁ − λ̂₂ = {r1} − {r2} = {diff}; the normal test's z = {z} uses {pooling}, p = {p}.", "λ̂₁ − λ̂₂ = {r1} − {r2} = {diff}; la z = {z} de la prueba normal usa {pooling}, p = {p}.";
    detailsBasicRateConditional: "The exact test conditions on the total count x₁ + x₂, under which x₁ is binomial with probability n₁t₁/(n₁t₁ + n₂t₂) when the rates are equal: p = {p}.", "La prueba exacta condiciona en el conteo total x₁ + x₂, con el que x₁ es binomial con probabilidad n₁t₁/(n₁t₁ + n₂t₂) cuando las tasas son iguales: p = {p}.";
    detailsBasicSpread: "s = {sd} and s² = {variance} for {name}, from n = {n} values.", "s = {sd} y s² = {variance} para {name}, con n = {n} valores.";
    detailsBasicBonett: "Bonett's (2006) method works on ln s with a standard error from the sample's kurtosis, so it does not assume normal data: p = {p}.", "El método de Bonett (2006) trabaja con ln s y un error estándar a partir de la curtosis de la muestra, así que no supone datos normales: p = {p}.";
    detailsBasicChiSquare: "The chi-square method, valid only for normal data: χ² = (n − 1)s²/σ₀² = {statistic} with {df} degrees of freedom, p = {p}; its interval is [√((n − 1)s²/χ²(1 − α/2)), √((n − 1)s²/χ²(α/2))].", "El método chi-cuadrada, válido solo con datos normales: χ² = (n − 1)s²/σ₀² = {statistic} con {df} grados de libertad, p = {p}; su intervalo es [√((n − 1)s²/χ²(1 − α/2)), √((n − 1)s²/χ²(α/2))].";
    detailsBasicRatio: "s₁/s₂ = {s1}/{s2} = {ratio}.", "s₁/s₂ = {s1}/{s2} = {ratio}.";
    detailsBasicF: "The F test, valid only for normal data: F = s₁²/s₂² = {statistic} with ({df1}, {df2}) degrees of freedom, p = {p}.", "La prueba F, válida solo con datos normales: F = s₁²/s₂² = {statistic} con ({df1}, {df2}) grados de libertad, p = {p}.";
    detailsBasicBonettTwo: "Bonett's (2006) test of two standard deviations, from each sample's kurtosis, does not assume normal data: p = {p}.", "La prueba de Bonett (2006) de dos desviaciones estándar, a partir de la curtosis de cada muestra, no supone datos normales: p = {p}.";
    detailsBasicLevene: "Levene's test in Brown and Forsythe's form, an ANOVA of the absolute deviations from each sample's median: F = {statistic} with ({df1}, {df2}) degrees of freedom, p = {p}.", "La prueba de Levene en la forma de Brown y Forsythe, un ANOVA de las desviaciones absolutas respecto a la mediana de cada muestra: F = {statistic} con ({df1}, {df2}) grados de libertad, p = {p}.";
    detailsBasicAssumeCounts: "Assumes independent trials with a constant probability (binomial) or independent occurrences at a constant rate (Poisson).", "Supone ensayos independientes con una probabilidad constante (binomial) u ocurrencias independientes a una tasa constante (Poisson).";
    detailsBasicAssumeSpread: "Assumes independent observations from a stable process.", "Supone observaciones independientes de un proceso estable.";
    detailsBasicReferenceShare: "Reference: Montgomery and Runger, Applied Statistics and Probability for Engineers, sections 9-5 and 10-6; Klaschka and Reiczigel (2021), Computational Statistics 36, 1557–1585; Agresti and Coull (1998), The American Statistician 52, 119–126.", "Referencia: Montgomery y Runger, Applied Statistics and Probability for Engineers, secciones 9-5 y 10-6; Klaschka y Reiczigel (2021), Computational Statistics 36, 1557–1585; Agresti y Coull (1998), The American Statistician 52, 119–126.";
    detailsBasicReferenceRate: "Reference: Garwood (1936), Biometrika 28, 437–442; Przyborowski and Wilenski (1940), Biometrika 31, 313–323 (the conditional test of two rates).", "Referencia: Garwood (1936), Biometrika 28, 437–442; Przyborowski y Wilenski (1940), Biometrika 31, 313–323 (la prueba condicional de dos tasas).";
    detailsBasicReferenceSpread: "Reference: Montgomery and Runger, sections 9-4 and 10-5; Bonett (2006), Computational Statistics & Data Analysis 50, 775–782; Brown and Forsythe (1974), Journal of the American Statistical Association 69, 364–367.", "Referencia: Montgomery y Runger, secciones 9-4 y 10-5; Bonett (2006), Computational Statistics & Data Analysis 50, 775–782; Brown y Forsythe (1974), Journal of the American Statistical Association 69, 364–367.";
}

/// The operator of the alternative hypothesis.
pub fn op(alternative: &str) -> &'static str {
    match alternative {
        "less" => "<",
        "greater" => ">",
        _ => "≠",
    }
}

/// A sample's name: its column's, or Sample (1, 2) for summarized data.
pub fn sample_name(meta: &Value, index: usize, count: usize) -> Value {
    match meta["names"].get(index) {
        Some(Value::String(name)) => json!(name),
        _ if count == 1 => p("testSample"),
        _ => m("testSampleNumber", &[("k", json!((index + 1).to_string()))]),
    }
}

/// A plain-words key for a named sample, or its `…All` form when the sample has no column's name.
fn keyed(meta: &Value, index: usize, key: &'static str) -> String {
    if meta["names"].get(index).and_then(Value::as_str).is_some() { key.to_owned() } else { format!("{key}All") }
}

/// A number from the result, with its format.
fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

/// An end of an interval, or None.
fn end(format: &str, value: &Value) -> Option<Value> {
    value.as_f64().map(|value| num(format, value))
}

/// The paragraph of what a test leans on and the next step, after a story.
fn finish(plain: &mut Vec<Value>, leans: Vec<Value>, next: Value) {
    plain.push(join(leans));
    plain.push(next);
}

/// The next step after a test: look for the cause, measure more, or narrow the range.
fn next(significant: Option<bool>, cause: Value) -> Value {
    match significant {
        Some(true) => cause,
        Some(false) => p("plainNextMore"),
        None => p("plainNextNarrow"),
    }
}

/// In plain words and The details of a test of proportions, rates or spreads, as messages.
pub fn basic_story(test: &str, meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let alternative = meta["alternative"].as_str().unwrap_or("not-equal");
    let level = meta["level"].as_f64().unwrap_or(0.95);
    let hypothesized = meta["hypothesized"].as_f64();
    let summarized = meta["summarized"].as_bool().unwrap_or(false);
    let alpha = num("number", alpha_of(level));
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let event = || match meta["event"].as_str().filter(|_| !summarized) {
        Some(event) => json!(event),
        None => p("plainBasicEvents"),
    };
    let test_details = |symbol: &str, h: f64, statistic: Value, pv: &Value| {
        m(
            "detailsBasicTest",
            &[
                ("symbol", json!(symbol)),
                ("h", num("number", h)),
                ("op", json!(op(alternative))),
                ("alpha", alpha.clone()),
                ("statistic", statistic),
                ("p", p_detail(pv.as_f64(), level)),
            ],
        )
    };
    match test {
        "one-proportion" | "one-poisson" => {
            let proportion = test == "one-proportion";
            let samples = value["samples"].as_array().cloned().unwrap_or_default();
            let count = samples.len();
            let method = meta["method"].as_str().unwrap_or("exact");
            let format = if proportion { "fixed6" } else { "sig6" };
            let length = meta["length"].as_f64().unwrap_or(1.0);
            let mut significant = None;
            let mut subjects = Vec::new();
            for (index, row) in samples.iter().enumerate() {
                let name = sample_name(meta, index, count);
                let (subject, seen, nothing) = if proportion {
                    (
                        m(&keyed(meta, index, "plainBasicSubjectShare"), &[("event", event()), ("name", name.clone())]),
                        m(
                            &keyed(meta, index, "plainBasicSeenShare"),
                            &[
                                ("x", n("count", &row["events"])),
                                ("n", n("count", &row["N"])),
                                ("name", name.clone()),
                                ("event", event()),
                                ("share", n(format, &row["proportion"])),
                            ],
                        ),
                        m("plainBasicIfShare", &[("h", num("number", hypothesized.unwrap_or(f64::NAN)))]),
                    )
                } else {
                    let per =
                        if length == 1.0 { p("plainBasicPerUnit") } else { m("plainBasicPerLength", &[("length", num("number", length))]) };
                    (
                        m(&keyed(meta, index, "plainBasicSubjectRate"), &[("name", name.clone())]),
                        m(
                            &keyed(meta, index, "plainBasicSeenRate"),
                            &[
                                ("name", name.clone()),
                                ("total", n("count", &row["total"])),
                                ("n", n("count", &row["N"])),
                                ("rate", n(format, &row["rate"])),
                                ("per", per),
                            ],
                        ),
                        m("plainBasicIfRate", &[("h", num("number", hypothesized.unwrap_or(f64::NAN)))]),
                    )
                };
                let (story, found) = test_story(&TestStory {
                    subject: subject.clone(),
                    seen: vec![seen],
                    h: hypothesized.map(|h| num("number", h)),
                    alternative,
                    level,
                    p: hypothesized.and(row["p"].as_f64()),
                    nothing,
                    lower: end(format, &row["lower"]),
                    upper: end(format, &row["upper"]),
                    leans: hypothesized.and_then(|h| row[if proportion { "proportion" } else { "rate" }].as_f64().map(|seen| seen - h)),
                });
                plain.extend(story);
                if found == Some(true) {
                    subjects.push(subject);
                }
                significant = match (significant, found) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (_, found) => found.or(significant),
                };
                if proportion {
                    details.push(m(
                        "detailsBasicShare",
                        &[
                            ("x", n("count", &row["events"])),
                            ("n", n("count", &row["N"])),
                            ("share", n(format, &row["proportion"])),
                            ("name", name.clone()),
                        ],
                    ));
                } else {
                    details.push(m(
                        "detailsBasicRate",
                        &[
                            ("total", n("count", &row["total"])),
                            ("n", n("count", &row["N"])),
                            ("length", num("number", length)),
                            ("rate", n(format, &row["rate"])),
                            ("name", name.clone()),
                        ],
                    ));
                }
                if let Some(h) = hypothesized {
                    let z = if matches!(method, "wilson" | "normal") {
                        m("detailsBasicZ", &[("z", n("fixed2", &row["statistic"]))])
                    } else {
                        p("detailsBasicNone")
                    };
                    details.push(test_details(if proportion { "p" } else { "λ" }, h, z, &row["p"]));
                }
            }
            details.push(match (proportion, method, alternative) {
                (true, "exact", "not-equal") => m("detailsBasicBlaker", &[("level", num("percent", level))]),
                (true, "exact", _) => p("detailsBasicClopper"),
                (true, "wilson", _) => p("detailsBasicWilson"),
                (true, "agresti-coull", _) => p("detailsBasicAgresti"),
                (true, _, _) => p("detailsBasicNormalShare"),
                (false, "exact", _) => p("detailsBasicRateExact"),
                _ => p("detailsBasicRateNormal"),
            });
            let mut leans = Vec::new();
            if proportion
                && method == "normal"
                && samples.iter().any(|row| {
                    let (x, n) = (row["events"].as_f64().unwrap_or(0.0), row["N"].as_f64().unwrap_or(0.0));
                    x < 5.0 || n - x < 5.0
                })
            {
                leans.push(p("plainBasicSmallCounts"));
            }
            leans.push(p("plainBasicIndependentItems"));
            let cause = match subjects.first() {
                Some(subject) => {
                    m("plainBasicNextShift", &[("subject", subject.clone()), ("h", num("number", hypothesized.unwrap_or(f64::NAN)))])
                }
                None => p("plainNextMore"),
            };
            finish(&mut plain, leans, next(significant, cause));
            details.push(p("detailsBasicAssumeCounts"));
            details.push(p(if proportion { "detailsBasicReferenceShare" } else { "detailsBasicReferenceRate" }));
        }
        "two-proportions" | "two-poisson" => {
            let proportion = test == "two-proportions";
            let format = if proportion { "fixed6" } else { "sig6" };
            let h = hypothesized.unwrap_or(0.0);
            let (a, b) = (sample_name(meta, 0, 2), sample_name(meta, 1, 2));
            let (first, second) = (&value["first"], &value["second"]);
            let exact = if proportion { &value["fisher"] } else { &value["exact"] };
            let pv = exact.as_f64().or(value["p"].as_f64());
            let (subject, seen, nothing) = if proportion {
                (
                    m("plainBasicSubjectShareGap", &[("event", event()), ("a", a.clone()), ("b", b.clone())]),
                    m(
                        "plainBasicSeenShares",
                        &[
                            ("a", a.clone()),
                            ("b", b.clone()),
                            ("x1", n("count", &first["events"])),
                            ("n1", n("count", &first["N"])),
                            ("p1", n(format, &first["proportion"])),
                            ("x2", n("count", &second["events"])),
                            ("n2", n("count", &second["N"])),
                            ("p2", n(format, &second["proportion"])),
                            ("diff", n(format, &value["difference"])),
                        ],
                    ),
                    if h == 0.0 { p("plainBasicIfSameShare") } else { m("plainBasicIfGap", &[("h", num("number", h))]) },
                )
            } else {
                (
                    m("plainBasicSubjectRateGap", &[("a", a.clone()), ("b", b.clone())]),
                    m(
                        "plainBasicSeenRates",
                        &[
                            ("a", a.clone()),
                            ("b", b.clone()),
                            ("r1", n(format, &first["rate"])),
                            ("n1", n("count", &first["N"])),
                            ("r2", n(format, &second["rate"])),
                            ("n2", n("count", &second["N"])),
                            ("diff", n(format, &value["difference"])),
                        ],
                    ),
                    if h == 0.0 { p("plainBasicIfSameRate") } else { m("plainBasicIfGap", &[("h", num("number", h))]) },
                )
            };
            let (story, significant) = test_story(&TestStory {
                subject,
                seen: vec![seen],
                h: Some(num("number", h)),
                alternative,
                level,
                p: pv,
                nothing,
                lower: end(format, &value["lower"]),
                upper: end(format, &value["upper"]),
                leans: value["difference"].as_f64().map(|gap| gap - h),
            });
            plain.extend(story);
            let mut leans = Vec::new();
            // The p-value told is the exact test's; when the quick approximate one, whose interval is
            // the likely range, falls on the other side of the cutoff, say so.
            if let (true, Some(exact_p), Some(quick_p)) = (proportion, exact.as_f64(), value["p"].as_f64()) {
                let alpha = alpha_of(level);
                if (exact_p < alpha) != (quick_p < alpha) {
                    leans.push(m("plainBasicExactDiffers", &[("p", p_value(quick_p))]));
                }
            }
            if proportion
                && exact.is_null()
                && [first, second].iter().any(|row| {
                    let (x, n) = (row["events"].as_f64().unwrap_or(0.0), row["N"].as_f64().unwrap_or(0.0));
                    x < 5.0 || n - x < 5.0
                })
            {
                leans.push(p("plainBasicSmallCounts"));
            }
            leans.push(p("plainBasicIndependentItems"));
            finish(&mut plain, leans, next(significant, m("plainBasicNextCause", &[("a", a.clone()), ("b", b.clone())])));
            let pooled = meta["pooled"].as_bool().unwrap_or(false);
            let pooling = p(match (proportion, pooled) {
                (true, true) => "detailsBasicPooledShare",
                (true, false) => "detailsBasicSeparateShares",
                (false, true) => "detailsBasicPooledRate",
                (false, false) => "detailsBasicSeparateRates",
            });
            let (key, ends) = if proportion { ("detailsBasicShareGap", ["p1", "p2"]) } else { ("detailsBasicRateGap", ["r1", "r2"]) };
            let field = if proportion { "proportion" } else { "rate" };
            details.push(m(
                key,
                &[
                    (ends[0], n(format, &first[field])),
                    (ends[1], n(format, &second[field])),
                    ("diff", n(format, &value["difference"])),
                    ("z", n("fixed2", &value["statistic"])),
                    ("pooling", pooling),
                    ("p", p_detail(value["p"].as_f64(), level)),
                ],
            ));
            if !exact.is_null() {
                details.push(m(
                    if proportion { "detailsBasicFisher" } else { "detailsBasicRateConditional" },
                    &[("p", p_detail(exact.as_f64(), level))],
                ));
            }
            details.push(p("detailsBasicAssumeCounts"));
            details.push(p(if proportion { "detailsBasicReferenceShare" } else { "detailsBasicReferenceRate" }));
        }
        "one-variance" => {
            let samples = value["samples"].as_array().cloned().unwrap_or_default();
            let count = samples.len();
            let bonett = !summarized;
            let mut significant = None;
            let mut subjects = Vec::new();
            let mut smallest = f64::INFINITY;
            for (index, row) in samples.iter().enumerate() {
                let name = sample_name(meta, index, count);
                smallest = smallest.min(row["N"].as_f64().unwrap_or(f64::NAN));
                let ends = if bonett && !row["bonett"].is_null() { &row["bonett"] } else { &row["chisquare"] };
                let subject = m(&keyed(meta, index, "plainBasicSubjectSpread"), &[("name", name.clone())]);
                let (story, found) = test_story(&TestStory {
                    subject: subject.clone(),
                    seen: vec![m(
                        &keyed(meta, index, "plainBasicSeenSpread"),
                        &[("n", n("count", &row["N"])), ("name", name.clone()), ("sd", n("stat", &row["StDev"]))],
                    )],
                    h: hypothesized.map(|h| num("number", h)),
                    alternative,
                    level,
                    p: hypothesized.and(ends["p"].as_f64()),
                    nothing: m("plainBasicIfSpread", &[("h", num("number", hypothesized.unwrap_or(f64::NAN)))]),
                    lower: end("stat", &ends["lower"]),
                    upper: end("stat", &ends["upper"]),
                    // Which side of the hypothesized σ the sample's falls, so a one-sided test whose
                    // data point the other way says so (M4 review).
                    leans: hypothesized.and_then(|h| row["StDev"].as_f64().map(|sd| sd - h)),
                });
                plain.extend(story);
                if found == Some(true) {
                    subjects.push(subject);
                }
                significant = match (significant, found) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (_, found) => found.or(significant),
                };
                details.push(m(
                    "detailsBasicSpread",
                    &[
                        ("sd", n("stat", &row["StDev"])),
                        ("variance", n("sig6", &row["Variance"])),
                        ("name", name),
                        ("n", n("count", &row["N"])),
                    ],
                ));
                if hypothesized.is_some() {
                    if bonett && !row["bonett"].is_null() {
                        details.push(m("detailsBasicBonett", &[("p", p_detail(row["bonett"]["p"].as_f64(), level))]));
                    }
                    let chi = &row["chisquare"];
                    details.push(m(
                        "detailsBasicChiSquare",
                        &[
                            ("statistic", n("fixed2", &chi["statistic"])),
                            ("df", n("df", &chi["df"])),
                            ("p", p_detail(chi["p"].as_f64(), level)),
                        ],
                    ));
                }
            }
            let mut leans = Vec::new();
            if !bonett {
                leans.push(p("plainBasicSpreadBell"));
            } else if smallest < 30.0 {
                leans.push(small_bell(smallest));
            }
            leans.push(p("plainFairSample"));
            let cause = match subjects.first() {
                Some(subject) => {
                    m("plainBasicNextShift", &[("subject", subject.clone()), ("h", num("number", hypothesized.unwrap_or(f64::NAN)))])
                }
                None => p("plainNextMore"),
            };
            finish(&mut plain, leans, next(significant, cause));
            details.push(p("detailsBasicAssumeSpread"));
            details.push(p("detailsBasicReferenceSpread"));
        }
        "two-variances" => {
            let normal = meta["normal"].as_bool().unwrap_or(false);
            let h = hypothesized.unwrap_or(1.0);
            let (a, b) = (sample_name(meta, 0, 2), sample_name(meta, 1, 2));
            let (first, second) = (&value["first"], &value["second"]);
            let main = if normal { &value["f"] } else { &value["bonett"] };
            let (story, significant) = test_story(&TestStory {
                subject: m("plainBasicSubjectRatio", &[("a", a.clone()), ("b", b.clone())]),
                seen: vec![m(
                    "plainBasicSeenSpreads",
                    &[
                        ("a", a.clone()),
                        ("b", b.clone()),
                        ("s1", n("stat", &first["StDev"])),
                        ("s2", n("stat", &second["StDev"])),
                        ("ratio", n("sig6", &value["ratio"])),
                    ],
                )],
                h: Some(num("number", h)),
                alternative,
                level,
                p: main["p"].as_f64(),
                nothing: if h == 1.0 { p("plainBasicIfSameSpread") } else { m("plainBasicIfRatio", &[("h", num("number", h))]) },
                lower: end("sig6", &main["lower"]),
                upper: end("sig6", &main["upper"]),
                // The hypothesized value is a ratio of standard deviations, as `ratio` is.
                leans: value["ratio"].as_f64().map(|ratio| ratio - h),
            });
            plain.extend(story);
            let smallest = first["N"].as_f64().unwrap_or(f64::NAN).min(second["N"].as_f64().unwrap_or(f64::NAN));
            let mut leans = Vec::new();
            if normal {
                leans.push(p("plainBasicSpreadBell"));
            } else if smallest < 30.0 {
                leans.push(small_bell(smallest));
            }
            leans.push(p("plainFairSample"));
            finish(&mut plain, leans, next(significant, m("plainBasicNextCause", &[("a", a), ("b", b)])));
            details.push(m(
                "detailsBasicRatio",
                &[("s1", n("stat", &first["StDev"])), ("s2", n("stat", &second["StDev"])), ("ratio", n("sig6", &value["ratio"]))],
            ));
            let test_numbers = |key: &str, test: &Value| {
                m(
                    key,
                    &[
                        ("statistic", n("fixed2", &test["statistic"])),
                        ("df1", n("df", &test["df1"])),
                        ("df2", n("df", &test["df2"])),
                        ("p", p_detail(test["p"].as_f64(), level)),
                    ],
                )
            };
            if normal {
                details.push(test_numbers("detailsBasicF", &value["f"]));
            } else {
                details.push(m("detailsBasicBonettTwo", &[("p", p_detail(value["bonett"]["p"].as_f64(), level))]));
                details.push(test_numbers("detailsBasicLevene", &value["levene"]));
            }
            details.push(test_details("σ₁/σ₂", h, p("detailsBasicNone"), &main["p"]));
            details.push(p("detailsBasicAssumeSpread"));
            details.push(p("detailsBasicReferenceSpread"));
        }
        _ => {}
    }
    (plain, details)
}
