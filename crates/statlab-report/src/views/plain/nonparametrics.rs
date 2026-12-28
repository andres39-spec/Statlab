//! In plain words and The details for the nonparametric tests (P2f): the 1-sample sign test,
//! 1-sample Wilcoxon, Mann-Whitney, Kruskal-Wallis, Mood's median test, the Friedman test and the
//! runs test. The reader writes them into the saved result.

use serde_json::{Value, json};

use super::basic::{op, sample_name};
use super::{TestStory, alpha_of, chance, cutoff, join, m, num, p, p_detail, p_value, test_story};

/// The level of significance of the tests of several levels and of the runs test, as the reader takes it.
const ALPHA: f64 = 0.05;

words! {
    plainNpSubjectMiddle: "the true middle value of {name}", "el valor medio verdadero de {name}";
    plainNpSubjectGap: "the true gap between the middle values of {a} and {b} ({a} minus {b})", "la diferencia verdadera entre los valores medios de {a} y {b} ({a} menos {b})";
    plainNpIfMiddle: "the true middle value were exactly {h}", "el valor medio verdadero fuera exactamente {h}";
    plainNpIfGap: "the true gap were exactly {h}", "la diferencia verdadera fuera exactamente {h}";
    plainNpSeenSign: "Of the {n} values of {name}, {below} are below {h}, {equal} equal it and {above} are above it. Their median, the value in the middle, is {median}.", "De los {n} valores de {name}, {below} están por debajo de {h}, {equal} son iguales y {above} están por encima. Su mediana, el valor que queda en medio, es {median}.";
    plainNpSeenMedian: "The median of the {n} values of {name}, the value in the middle, is {median}.", "La mediana de los {n} valores de {name}, el valor que queda en medio, es {median}.";
    plainNpSeenWilcoxon: "The {n} values of {name} have an estimated middle value of {median}, worked out from the averages of every pair of values.", "Los {n} valores de {name} tienen un valor medio estimado de {median}, calculado con los promedios de cada par de valores.";
    plainNpSeenMannWhitney: "The middle value of {a} is {m1} and that of {b} is {m2}. The estimated gap, worked out from the gaps between every value of one and every value of the other, is {estimate}.", "El valor medio de {a} es {m1} y el de {b} es {m2}. La diferencia estimada, calculada con las diferencias entre cada valor de uno y cada valor del otro, es {estimate}.";
    plainNpAchieved: "With values like these a range can't be made to catch the true value exactly that often; this one catches it {achieved}% of the time.", "Con valores así no se puede armar un rango que atrape el valor verdadero exactamente con esa frecuencia; este lo atrapa el {achieved}% de las veces.";
    plainNpSignLeans: "This test only counts values above and below, so it needs no bell-shaped curve (most values near the middle, fewer far out), and a few extreme values can't throw it off. It assumes each value was measured on its own, with nothing linking one to the next.", "Esta prueba solo cuenta valores arriba y abajo, así que no necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), y unos cuantos valores extremos no la desvían. Supone que cada valor se midió por separado, sin nada que una a uno con el siguiente.";
    plainNpWilcoxonLeans: "This test needs no bell-shaped curve (most values near the middle, fewer far out), but it assumes the values spread about as much on one side of their middle as on the other. It assumes each value was measured on its own, with nothing linking one to the next.", "Esta prueba no necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él), pero supone que los valores se reparten más o menos igual a cada lado de su valor medio. Supone que cada valor se midió por separado, sin nada que una a uno con el siguiente.";
    plainNpRankLeans: "This test works with the order of the values rather than the values themselves, so it needs no bell-shaped curve (most values near the middle, fewer far out) and a few extreme values barely move it. It assumes the groups have the same shape and spread, so that only their middles differ, and that each value was measured on its own.", "Esta prueba trabaja con el orden de los valores y no con los valores mismos, así que no necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él) y unos cuantos valores extremos casi no la mueven. Supone que los grupos tienen la misma forma y dispersión, de modo que solo difieran sus valores medios, y que cada valor se midió por separado.";
    plainNpMoodLeans: "This test only counts the values above and below the overall middle in each group, so a few extreme values can't throw it off; the price is that it notices smaller gaps less often than a test of ranks does. It assumes each value was measured on its own.", "Esta prueba solo cuenta los valores arriba y abajo del valor medio general en cada grupo, así que unos cuantos valores extremos no la desvían; a cambio, nota con menos frecuencia las diferencias chicas que una prueba de rangos. Supone que cada valor se midió por separado.";
    plainNpFriedmanLeans: "This test compares the levels of {factor} within each {block}, so differences from one {block} to another don't get in the way. It works with the order of the values within each {block}, so it needs no bell-shaped curve (most values near the middle, fewer far out).", "Esta prueba compara los niveles de {factor} dentro de cada {block}, así que las diferencias de un {block} a otro no estorban. Trabaja con el orden de los valores dentro de cada {block}, así que no necesita una curva en forma de campana (la mayoría de los valores cerca del centro, menos lejos de él).";
    plainNpNextMoved: "Next: if the middle should be {h}, look for what moved it (a setting, a material, a shift) and check again once it is fixed.", "Siguiente paso: si el valor medio debería ser {h}, busca qué lo movió (un ajuste, un material, un turno) y vuelve a revisar cuando lo corrijas.";
    plainNpNextCause: "Next: find out what makes the groups differ before acting on it, and confirm it with new data.", "Siguiente paso: averigua qué hace diferentes a los grupos antes de actuar, y confírmalo con datos nuevos.";
    plainNpNextMore: "Next: if a gap would matter to you, measure more; with more values a smaller one shows.", "Siguiente paso: si una diferencia te importaría, mide más; con más valores se nota una más chica.";

    plainNpLevelsAsk: "You asked whether the middle values of {response} differ between the levels of {factor}.", "Preguntaste si los valores medios de {response} cambian entre los niveles de {factor}.";
    plainNpLevelsSeen: "The middles run from {low} for {lowName} to {high} for {highName}.", "Los valores medios van de {low} en {lowName} a {high} en {highName}.";
    plainNpLevelsYes: "The answer is yes: the data give good reason to conclude that at least one level has a different middle.", "La respuesta es sí: los datos dan buenas razones para concluir que por lo menos un nivel tiene un valor medio distinto.";
    plainNpLevelsNo: "These data can't show that the middles differ: gaps like these could come from luck alone.", "Estos datos no alcanzan para mostrar que los valores medios cambien: diferencias así podrían deberse solo al azar.";
    plainNpLevelsHowSure: "The p-value is the chance of gaps at least this big from luck alone, if every level had the same middle. Here it is {p}, so luck alone would give gaps like these {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de ver diferencias al menos así de grandes solo por azar, si todos los niveles tuvieran el mismo valor medio. Aquí es {p}, así que el puro azar daría diferencias así {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainNpNoTest: "There are too few values to test.", "Hay muy pocos valores para hacer la prueba.";

    plainNpRunsAsk: "You asked whether the values of {name} go up and down at random in the order they were measured.", "Preguntaste si los valores de {name} suben y bajan al azar en el orden en que se midieron.";
    plainNpRunsSeen: "A run is a stretch of values in a row on the same side of {k}: {name} has {runs} of them, where random order would give about {expected}.", "Una racha es un tramo de valores seguidos del mismo lado de {k}: {name} tiene {runs}, donde un orden al azar daría unas {expected}.";
    plainNpRunsFew: "The answer is no: the data give good reason to conclude that the order is not random. With fewer runs than expected, the values stay on one side for long stretches, as when the process drifts or shifts.", "La respuesta es no: los datos dan buenas razones para concluir que el orden no es al azar. Con menos rachas de las esperadas, los valores se quedan de un lado por tramos largos, como cuando el proceso se desvía o se recorre.";
    plainNpRunsMany: "The answer is no: the data give good reason to conclude that the order is not random. With more runs than expected, the values flip from side to side more than luck would, as when someone over-adjusts the process or two sources take turns.", "La respuesta es no: los datos dan buenas razones para concluir que el orden no es al azar. Con más rachas de las esperadas, los valores brincan de un lado a otro más de lo que daría el azar, como cuando alguien sobreajusta el proceso o dos fuentes se turnan.";
    plainNpRunsNo: "These data give no reason to doubt that the order is random.", "Estos datos no dan razón para dudar que el orden sea al azar.";
    plainNpRunsHowSure: "The p-value is the chance of a count of runs at least this far from the expected one from luck alone, if the order were random. Here it is {p}, so luck alone would give it {chance}, against a cutoff of {cutoff} (the significance level: how rare a result must be before you stop blaming luck).", "El valor p es la probabilidad de un número de rachas al menos así de lejos del esperado solo por azar, si el orden fuera al azar. Aquí es {p}, así que el puro azar lo daría {chance}, contra un umbral de {cutoff} (el nivel de significancia: qué tan raro debe ser un resultado para dejar de culparle al azar).";
    plainNpRunsNoTest: "{name} has too few values on one side to count runs.", "{name} tiene muy pocos valores de un lado para contar rachas.";
    plainNpRunsLeans: "The test only looks at the order of the values, so it needs the values in the order they were made or measured.", "La prueba solo ve el orden de los valores, así que necesita los valores en el orden en que se hicieron o se midieron.";
    plainNpRunsNextYes: "Next: plot the values in order (Stat › Quality Tools › Run chart) and look for when the pattern starts.", "Siguiente paso: grafica los valores en orden (Estadísticas › Herramientas de calidad › Gráfica de corridas) y busca cuándo empieza el patrón.";
    plainNpRunsNextNo: "Next: keep watching the process in order; a control chart, which plots the values in time order, tells you when something changes.", "Siguiente paso: sigue vigilando el proceso en orden; una gráfica de control, que grafica los valores en el orden en que se tomaron, te avisa cuando algo cambia.";

    detailsNpSign: "The sign test for {name}: of the n = {n} values not equal to η₀ = {h}, {above} are above; under H₀ that count is binomial (n, ½), so p = {p} exactly against H₁: η {op} {h} at α = {alpha} (the normal approximation gives {normal}).", "La prueba del signo para {name}: de los n = {n} valores distintos de η₀ = {h}, {above} están arriba; bajo H₀ ese conteo es binomial (n, ½), así que p = {p} exacto contra H₁: η {op} {h} con α = {alpha} (la aproximación normal da {normal}).";
    detailsNpSignInterval: "The interval interpolates between the order statistics whose achieved confidences lie just below and above the level (Hettmansperger and Sheather 1986): {lower} to {upper} for {name}.", "El intervalo interpola entre los estadísticos de orden cuyas confianzas alcanzadas quedan justo abajo y arriba del nivel (Hettmansperger y Sheather 1986): de {lower} a {upper} para {name}.";
    detailsNpWilcoxon: "Wilcoxon's signed-rank test for {name}: W⁺ = {w}, the sum of the ranks of |x − η₀| over the {n} values with x − η₀ > 0 or < 0 (zeros dropped, ties given mean ranks), against H₁: η {op} {h} at α = {alpha}: p = {p}.", "La prueba de rangos con signo de Wilcoxon para {name}: W⁺ = {w}, la suma de los rangos de |x − η₀| sobre los {n} valores con x − η₀ > 0 o < 0 (sin ceros, empates con rangos promedio), contra H₁: η {op} {h} con α = {alpha}: p = {p}.";
    detailsNpWalsh: "The estimate for {name} is the Hodges–Lehmann median of the Walsh averages (xᵢ + xⱼ)/2, i ≤ j, {median}, and the interval their order statistics, {lower} to {upper}, with achieved confidence {achieved}%.", "La estimación para {name} es la mediana de Hodges–Lehmann de los promedios de Walsh (xᵢ + xⱼ)/2, i ≤ j, {median}, y el intervalo sus estadísticos de orden, de {lower} a {upper}, con confianza alcanzada de {achieved}%.";
    detailsNpMannWhitney: "Mann-Whitney: W = {w}, the sum of the ranks of {a} in the pooled sample, against H₁: η₁ − η₂ {op} {h} at α = {alpha}: p = {p} ({method}). The estimate is the median of the differences xᵢ − yⱼ, {estimate}, and the interval their order statistics, {lower} to {upper}, with achieved confidence {achieved}%.", "Mann-Whitney: W = {w}, la suma de los rangos de {a} en la muestra combinada, contra H₁: η₁ − η₂ {op} {h} con α = {alpha}: p = {p} ({method}). La estimación es la mediana de las diferencias xᵢ − yⱼ, {estimate}, y el intervalo sus estadísticos de orden, de {lower} a {upper}, con confianza alcanzada de {achieved}%.";
    detailsNpAchieved: "The achieved confidence is exact, from the statistic's own distribution, and the interval is the narrowest whose confidence is at least the level asked for; common quality software takes the closest level by a normal approximation, which can be a little below it, so the two can differ by one order statistic.", "La confianza alcanzada es exacta, de la propia distribución del estadístico, y el intervalo es el más angosto cuya confianza es al menos el nivel pedido; el software de calidad habitual toma el nivel más cercano con una aproximación normal, que puede quedar un poco abajo, así que los dos pueden diferir en un estadístico de orden.";
    detailsNpExact: "exact, given the ties", "exacto, dados los empates";
    detailsNpAdjusted: "normal approximation, adjusted for ties", "aproximación normal, ajustada por empates";
    detailsNpNormal: "normal approximation", "aproximación normal";
    detailsNpReferenceOne: "Assumes independent observations; Wilcoxon's test also a distribution symmetric about η. Reference: Hollander, Wolfe and Chicken, Nonparametric Statistical Methods, 3rd ed., chapters 3 and 4.", "Supone observaciones independientes; la de Wilcoxon también una distribución simétrica alrededor de η. Referencia: Hollander, Wolfe y Chicken, Nonparametric Statistical Methods, 3.ª ed., capítulos 3 y 4.";
    detailsNpKruskal: "Kruskal-Wallis: H = 12/(N(N + 1))·Σnᵢ(R̄ᵢ − (N + 1)/2)² = {h}{adjusted} with k − 1 = {df} degrees of freedom: p = {p} against H₀: every level's median is the same, at α = 0.05.", "Kruskal-Wallis: H = 12/(N(N + 1))·Σnᵢ(R̄ᵢ − (N + 1)/2)² = {h}{adjusted} con k − 1 = {df} grados de libertad: p = {p} contra H₀: todos los niveles tienen la misma mediana, con α = 0.05.";
    detailsNpKruskalAdjusted: ", {value} divided by the ties' correction 1 − Σ(t³ − t)/(N³ − N)", ", {value} dividido entre la corrección por empates 1 − Σ(t³ − t)/(N³ − N)";
    detailsNpMood: "Mood's median test: the chi-square test of the 2 × k table of counts at or below and above the overall median, {overall}: χ² = {statistic} with {df} degrees of freedom, p = {p}, at α = 0.05. Each level's interval is its sign-test interval for the median.", "La prueba de la mediana de Mood: la prueba chi-cuadrada de la tabla de 2 × k de conteos en o debajo y arriba de la mediana general, {overall}: χ² = {statistic} con {df} grados de libertad, p = {p}, con α = 0.05. El intervalo de cada nivel es su intervalo de la prueba del signo para la mediana.";
    detailsNpFriedman: "Friedman: the values are ranked within each block of {block}, and S = 12/(bk(k + 1))·ΣRⱼ² − 3b(k + 1) = {s}{adjusted} with k − 1 = {df} degrees of freedom: p = {p}, at α = 0.05. Each treatment's estimated median is the grand median, {grand}, plus its share of the pairwise median differences (Doksum).", "Friedman: los valores se ordenan dentro de cada bloque de {block}, y S = 12/(bk(k + 1))·ΣRⱼ² − 3b(k + 1) = {s}{adjusted} con k − 1 = {df} grados de libertad: p = {p}, con α = 0.05. La mediana estimada de cada tratamiento es la mediana general, {grand}, más su parte de las diferencias de medianas por pares (Doksum).";
    detailsNpReferenceLevels: "Assumes independent observations (blocks, for Friedman's test) and, for the rank tests, distributions of the same shape. Reference: Hollander, Wolfe and Chicken, chapters 6 and 7; Conover, Practical Nonparametric Statistics, 3rd ed., section 4.3.", "Supone observaciones independientes (bloques, en la de Friedman) y, en las pruebas de rangos, distribuciones de la misma forma. Referencia: Hollander, Wolfe y Chicken, capítulos 6 y 7; Conover, Practical Nonparametric Statistics, 3.ª ed., sección 4.3.";
    detailsNpRuns: "Runs test for {name}: about K = {k}, n₁ = {above} values above and n₂ = {below} at or below give R = {runs} runs, against E(R) = 1 + 2n₁n₂/(n₁ + n₂) = {expected}; the exact p-value, from the distribution of R given n₁ and n₂, is {p} (the normal approximation gives {normal}), at α = 0.05.", "Prueba de rachas para {name}: respecto a K = {k}, n₁ = {above} valores arriba y n₂ = {below} en o debajo dan R = {runs} rachas, contra E(R) = 1 + 2n₁n₂/(n₁ + n₂) = {expected}; el valor p exacto, de la distribución de R dados n₁ y n₂, es {p} (la aproximación normal da {normal}), con α = 0.05.";
    detailsNpReferenceRuns: "Reference: Wald and Wolfowitz (1940), Annals of Mathematical Statistics 11, 147–162; Swed and Eisenhart (1943), Annals of Mathematical Statistics 14, 66–87.", "Referencia: Wald y Wolfowitz (1940), Annals of Mathematical Statistics 11, 147–162; Swed y Eisenhart (1943), Annals of Mathematical Statistics 14, 66–87.";
}

fn n(format: &str, value: &Value) -> Value {
    num(format, value.as_f64().unwrap_or(f64::NAN))
}

fn end(format: &str, value: &Value) -> Option<Value> {
    value.as_f64().map(|value| num(format, value))
}

/// An achieved confidence, as a percent with two decimals (as the tables show it).
fn achieved(confidence: &Value) -> Value {
    num("fixed2", confidence.as_f64().unwrap_or(f64::NAN) * 100.0)
}

/// Whether an achieved confidence is not the level asked for (to two decimals of a percent).
fn off_level(confidence: &Value, level: f64) -> bool {
    confidence.as_f64().is_some_and(|c| ((c - level) * 100.0).abs() >= 0.005)
}

/// The best p-value of a sample or test: the exact one, else the ties' adjusted one, else the normal one.
fn best(value: &Value) -> Option<f64> {
    value["p"].as_f64().or(value["adjustedP"].as_f64()).or(value["normalP"].as_f64())
}

/// A level's name, from its index in the meta's levels, or its place.
fn level_name(meta: &Value, row: &Value, index: usize) -> Value {
    let labels = meta["levels"].as_array();
    let at = row["level"].as_u64().map_or(index, |level| level as usize);
    match labels.and_then(|labels| labels.get(at)) {
        Some(Value::String(name)) => json!(name),
        Some(other) if !other.is_null() => json!(other.to_string()),
        _ => json!((at + 1).to_string()),
    }
}

/// The next step after a test of a value.
fn next_moved(significant: Option<bool>, h: Option<f64>) -> Value {
    match (significant, h) {
        (Some(true), Some(h)) => m("plainNpNextMoved", &[("h", num("number", h))]),
        (Some(false), _) => p("plainNpNextMore"),
        _ => p("plainNextNarrow"),
    }
}

/// In plain words and The details of a nonparametric test.
pub fn nonparametric_story(command: &str, meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let alternative = meta["alternative"].as_str().unwrap_or("not-equal");
    let level = meta["level"].as_f64().unwrap_or(1.0 - ALPHA);
    let alpha = num("number", alpha_of(level));
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    match command {
        "stat.nonparametrics.sign" | "stat.nonparametrics.wilcoxon" => {
            let wilcoxon = command.ends_with("wilcoxon");
            let hypothesized = meta["hypothesized"].as_f64();
            let samples = value["samples"].as_array().cloned().unwrap_or_default();
            let count = samples.len();
            let mut significant = None;
            for (index, sample) in samples.iter().enumerate() {
                let name = sample_name(meta, index, count);
                let subject = m("plainNpSubjectMiddle", &[("name", name.clone())]);
                let seen = if wilcoxon {
                    m(
                        "plainNpSeenWilcoxon",
                        &[("n", n("count", &sample["N"])), ("name", name.clone()), ("median", n("data", &sample["median"]))],
                    )
                } else if let Some(h) = hypothesized {
                    m(
                        "plainNpSeenSign",
                        &[
                            ("n", n("count", &sample["N"])),
                            ("name", name.clone()),
                            ("below", n("count", &sample["below"])),
                            ("equal", n("count", &sample["equal"])),
                            ("above", n("count", &sample["above"])),
                            ("h", num("number", h)),
                            ("median", n("data", &sample["median"])),
                        ],
                    )
                } else {
                    m(
                        "plainNpSeenMedian",
                        &[("n", n("count", &sample["N"])), ("name", name.clone()), ("median", n("data", &sample["median"]))],
                    )
                };
                // The interval: Wilcoxon's own, or the sign test's interpolated one.
                let chosen = if wilcoxon {
                    sample.clone()
                } else {
                    let intervals = sample["intervals"].as_array().cloned().unwrap_or_default();
                    intervals.iter().find(|chosen| chosen["kind"] == "interpolated").or(intervals.first()).cloned().unwrap_or(Value::Null)
                };
                let (story, found) = test_story(&TestStory {
                    subject,
                    seen: vec![seen],
                    h: hypothesized.map(|h| num("number", h)),
                    alternative,
                    level,
                    p: hypothesized.and(best(sample)),
                    nothing: m("plainNpIfMiddle", &[("h", num("number", hypothesized.unwrap_or(f64::NAN)))]),
                    lower: end("data", &chosen["lower"]),
                    upper: end("data", &chosen["upper"]),
                    leans: hypothesized.and_then(|h| sample["median"].as_f64().map(|median| median - h)),
                });
                plain.extend(story);
                if off_level(&chosen["confidence"], level) {
                    plain.push(m("plainNpAchieved", &[("achieved", achieved(&chosen["confidence"]))]));
                }
                significant = match (significant, found) {
                    (Some(true), _) | (_, Some(true)) => Some(true),
                    (_, found) => found.or(significant),
                };
                if let Some(h) = hypothesized {
                    if wilcoxon {
                        details.push(m(
                            "detailsNpWilcoxon",
                            &[
                                ("name", name.clone()),
                                ("w", n("number", &sample["statistic"])),
                                ("n", n("count", &sample["nTest"])),
                                ("h", num("number", h)),
                                ("op", json!(op(alternative))),
                                ("alpha", alpha.clone()),
                                ("p", p_detail(best(sample), level)),
                            ],
                        ));
                    } else {
                        let tested = sample["below"].as_f64().unwrap_or(f64::NAN) + sample["above"].as_f64().unwrap_or(f64::NAN);
                        details.push(m(
                            "detailsNpSign",
                            &[
                                ("name", name.clone()),
                                ("n", num("count", tested)),
                                ("h", num("number", h)),
                                ("above", n("count", &sample["above"])),
                                ("op", json!(op(alternative))),
                                ("alpha", alpha.clone()),
                                ("p", p_detail(sample["p"].as_f64(), level)),
                                ("normal", p_detail(sample["normalP"].as_f64(), level)),
                            ],
                        ));
                    }
                }
                if wilcoxon {
                    details.push(m(
                        "detailsNpWalsh",
                        &[
                            ("name", name.clone()),
                            ("median", n("data", &sample["median"])),
                            ("lower", n("data", &sample["lower"])),
                            ("upper", n("data", &sample["upper"])),
                            ("achieved", achieved(&sample["confidence"])),
                        ],
                    ));
                } else if chosen.is_object() {
                    details.push(m(
                        "detailsNpSignInterval",
                        &[("name", name.clone()), ("lower", n("data", &chosen["lower"])), ("upper", n("data", &chosen["upper"]))],
                    ));
                }
            }
            plain.push(p(if wilcoxon { "plainNpWilcoxonLeans" } else { "plainNpSignLeans" }));
            plain.push(next_moved(significant, hypothesized));
            if wilcoxon {
                details.push(p("detailsNpAchieved"));
            }
            details.push(p("detailsNpReferenceOne"));
        }
        "stat.nonparametrics.mann-whitney" => {
            let (a, b) = (sample_name(meta, 0, 2), sample_name(meta, 1, 2));
            let h = meta["hypothesized"].as_f64().unwrap_or(0.0);
            let subject = m("plainNpSubjectGap", &[("a", a.clone()), ("b", b.clone())]);
            let seen = m(
                "plainNpSeenMannWhitney",
                &[
                    ("a", a.clone()),
                    ("b", b.clone()),
                    ("m1", n("data", &value["first"]["median"])),
                    ("m2", n("data", &value["second"]["median"])),
                    ("estimate", n("data", &value["estimate"])),
                ],
            );
            let (story, found) = test_story(&TestStory {
                subject,
                seen: vec![seen],
                h: Some(num("number", h)),
                alternative,
                level,
                p: best(value),
                nothing: m("plainNpIfGap", &[("h", num("number", h))]),
                lower: end("data", &value["lower"]),
                upper: end("data", &value["upper"]),
                leans: value["estimate"].as_f64().map(|estimate| estimate - h),
            });
            plain.extend(story);
            if off_level(&value["confidence"], level) {
                plain.push(m("plainNpAchieved", &[("achieved", achieved(&value["confidence"]))]));
            }
            plain.push(p("plainNpRankLeans"));
            plain.push(match found {
                Some(true) => p("plainNpNextCause"),
                Some(false) => p("plainNpNextMore"),
                None => p("plainNextNarrow"),
            });
            let method = if value["p"].is_number() {
                "detailsNpExact"
            } else if value["adjustedP"].is_number() {
                "detailsNpAdjusted"
            } else {
                "detailsNpNormal"
            };
            details.push(m(
                "detailsNpMannWhitney",
                &[
                    ("w", n("number", &value["statistic"])),
                    ("a", a),
                    ("h", num("number", h)),
                    ("op", json!(op(alternative))),
                    ("alpha", alpha.clone()),
                    ("p", p_detail(best(value), level)),
                    ("method", p(method)),
                    ("estimate", n("data", &value["estimate"])),
                    ("lower", n("data", &value["lower"])),
                    ("upper", n("data", &value["upper"])),
                    ("achieved", achieved(&value["confidence"])),
                ],
            ));
            details.push(p("detailsNpAchieved"));
            details.push(p("detailsNpReferenceOne"));
        }
        "stat.nonparametrics.kruskal-wallis" | "stat.nonparametrics.mood-median" | "stat.nonparametrics.friedman" => {
            let friedman = command.ends_with("friedman");
            let rows = value[if friedman { "treatments" } else { "levels" }].as_array().cloned().unwrap_or_default();
            let mut opening = vec![m("plainNpLevelsAsk", &[("response", meta["response"].clone()), ("factor", meta["factor"].clone())])];
            let medians: Vec<(f64, Value)> = rows
                .iter()
                .enumerate()
                .filter_map(|(index, row)| row["median"].as_f64().map(|median| (median, level_name(meta, row, index))))
                .collect();
            let low = medians.iter().min_by(|x, y| x.0.total_cmp(&y.0));
            let high = medians.iter().max_by(|x, y| x.0.total_cmp(&y.0));
            if let (Some(low), Some(high)) = (low, high) {
                opening.push(m(
                    "plainNpLevelsSeen",
                    &[("low", num("data", low.0)), ("lowName", low.1.clone()), ("high", num("data", high.0)), ("highName", high.1.clone())],
                ));
            }
            let pv = value["pAdjusted"].as_f64().or(value["p"].as_f64());
            let found = match pv {
                Some(pv) => {
                    opening.push(p(if pv < ALPHA { "plainNpLevelsYes" } else { "plainNpLevelsNo" }));
                    plain.push(join(opening));
                    plain.push(m("plainNpLevelsHowSure", &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(ALPHA))]));
                    Some(pv < ALPHA)
                }
                None => {
                    opening.push(p("plainNpNoTest"));
                    plain.push(join(opening));
                    None
                }
            };
            plain.push(match command {
                "stat.nonparametrics.kruskal-wallis" => p("plainNpRankLeans"),
                "stat.nonparametrics.mood-median" => p("plainNpMoodLeans"),
                _ => m("plainNpFriedmanLeans", &[("factor", meta["factor"].clone()), ("block", meta["block"].clone())]),
            });
            plain.push(p(if found == Some(true) { "plainNpNextCause" } else { "plainNpNextMore" }));
            match command {
                "stat.nonparametrics.kruskal-wallis" => {
                    let tie = if value["hAdjusted"].is_number() {
                        m("detailsNpKruskalAdjusted", &[("value", n("fixed2", &value["hAdjusted"]))])
                    } else {
                        p("detailsBasicNone")
                    };
                    details.push(m(
                        "detailsNpKruskal",
                        &[
                            ("h", n("fixed2", &value["h"])),
                            ("adjusted", tie),
                            ("df", n("df", &value["df"])),
                            ("p", p_detail(pv, 1.0 - ALPHA)),
                        ],
                    ));
                }
                "stat.nonparametrics.mood-median" => details.push(m(
                    "detailsNpMood",
                    &[
                        ("overall", n("data", &value["overall"])),
                        ("statistic", n("fixed2", &value["statistic"])),
                        ("df", n("df", &value["df"])),
                        ("p", p_detail(pv, 1.0 - ALPHA)),
                    ],
                )),
                _ => {
                    let tie = if value["sAdjusted"].is_number() {
                        m("detailsNpKruskalAdjusted", &[("value", n("fixed2", &value["sAdjusted"]))])
                    } else {
                        p("detailsBasicNone")
                    };
                    details.push(m(
                        "detailsNpFriedman",
                        &[
                            ("block", meta["block"].clone()),
                            ("s", n("fixed2", &value["s"])),
                            ("adjusted", tie),
                            ("df", n("df", &value["df"])),
                            ("p", p_detail(pv, 1.0 - ALPHA)),
                            ("grand", n("data", &value["grandMedian"])),
                        ],
                    ));
                }
            }
            details.push(p("detailsNpReferenceLevels"));
        }
        _ => {
            let samples = value["samples"].as_array().cloned().unwrap_or_default();
            let count = samples.len();
            let mut found = false;
            for (index, sample) in samples.iter().enumerate() {
                let name = sample_name(meta, index, count);
                let mut opening = vec![m("plainNpRunsAsk", &[("name", name.clone())])];
                match sample["p"].as_f64() {
                    Some(pv) => {
                        opening.push(m(
                            "plainNpRunsSeen",
                            &[
                                ("k", n("stat", &sample["k"])),
                                ("name", name.clone()),
                                ("runs", n("count", &sample["runs"])),
                                ("expected", n("fixed2", &sample["expected"])),
                            ],
                        ));
                        let few = sample["runs"].as_f64() < sample["expected"].as_f64();
                        opening.push(p(match (pv < ALPHA, few) {
                            (true, true) => "plainNpRunsFew",
                            (true, false) => "plainNpRunsMany",
                            _ => "plainNpRunsNo",
                        }));
                        found |= pv < ALPHA;
                        plain.push(join(opening));
                        plain.push(m("plainNpRunsHowSure", &[("p", p_value(pv)), ("chance", chance(pv)), ("cutoff", cutoff(ALPHA))]));
                        details.push(m(
                            "detailsNpRuns",
                            &[
                                ("name", name.clone()),
                                ("k", n("stat", &sample["k"])),
                                ("above", n("count", &sample["above"])),
                                ("below", n("count", &sample["below"])),
                                ("runs", n("count", &sample["runs"])),
                                ("expected", n("fixed3", &sample["expected"])),
                                ("p", p_detail(Some(pv), 1.0 - ALPHA)),
                                ("normal", p_detail(sample["normalP"].as_f64(), 1.0 - ALPHA)),
                            ],
                        ));
                    }
                    None => {
                        opening.push(m("plainNpRunsNoTest", &[("name", name.clone())]));
                        plain.push(join(opening));
                    }
                }
            }
            plain.push(p("plainNpRunsLeans"));
            plain.push(p(if found { "plainNpRunsNextYes" } else { "plainNpRunsNextNo" }));
            details.push(p("detailsNpReferenceRuns"));
        }
    }
    (plain, details)
}
