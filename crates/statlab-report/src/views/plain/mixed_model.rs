//! In plain words and The details for the mixed effects model (P11), with the words of its tables and
//! readings.

use serde_json::{Value, json};

use super::fit_regression::{ALPHA, plain_term, predictions_plain, unusual_plain};
use super::{chance, cutoff, join, list, m, num, p, p_value};
use crate::scripts::fit_regression::predictor_names;
use crate::scripts::mixed_model::{coefficient_label, indices, term_label};

/// The most levels In plain words lists a factor's averages for.
const MOST_LEVELS: usize = 8;
/// The most pairs In plain words names.
const MOST_PAIRS: usize = 6;
/// The most terms In plain words tells one by one.
const MOST_TERMS: usize = 6;

words! {
    // Tables.
    mixType: "Type", "Tipo";
    mixFixed: "Fixed", "Fijo";
    mixRandom: "Random", "Aleatorio";
    mixedComponentsCaption: "Variance components", "Componentes de varianza";
    mixVariance: "Variance", "Varianza";
    mixedShare: "% of total", "% del total";
    mixDeviation: "StDev", "Desv. est.";
    mixSeVariance: "SE variance", "EE de la varianza";
    mixZ: "Z", "Z";
    mixLogL: "−2 log likelihood", "−2 log-verosimilitud";
    mixTestsCaption: "Tests of the fixed effects", "Pruebas de los efectos fijos";
    mixNumDf: "DF num", "GL num.";
    mixDenDf: "DF den", "GL den.";
    mixEffectsCaption: "Random effects (best linear unbiased predictions)", "Efectos aleatorios (mejores predicciones lineales insesgadas)";
    mixEffect: "Effect", "Efecto";
    mixSeEffect: "SE effect", "EE del efecto";
    mixNewLevel: "new level of a random factor", "nivel nuevo de un factor aleatorio";
    mixBeyondNew: "beyond the data; new level of a random factor", "fuera de los datos; nivel nuevo de un factor aleatorio";
    mixBarsTitle: "Where the variance of {response} comes from", "De dónde viene la varianza de {response}";

    // Readings.
    mixRemlNote: "The variances are estimated by restricted maximum likelihood (REML), which counts the fixed terms' coefficients and, with balanced data and no component at 0, gives the analysis of variance's estimates.",
        "Las varianzas se estiman por máxima verosimilitud restringida (REML), que cuenta los coeficientes de los términos fijos y, con datos balanceados y ningún componente en 0, da las estimaciones del análisis de varianza.";
    mixMlNote: "The variances are estimated by maximum likelihood (ML), which does not count the fixed terms' coefficients and so runs a little low; REML corrects that.",
        "Las varianzas se estiman por máxima verosimilitud (ML), que no cuenta los coeficientes de los términos fijos y por eso quedan un poco bajas; REML lo corrige.";
    mixAtZero: "{term}: its variance is estimated at 0, the lowest it can be, so it has no standard error, test or interval, and the rest is as if it were left out.",
        "{term}: su varianza se estima en 0, lo más baja que puede ser, así que no tiene error estándar, prueba ni intervalo, y lo demás queda como si no estuviera.";
    mixShown: "{term} gives {share}% of the total variance; its Z test's p-value is {p}, below 0.05.",
        "{term} da {share}% de la varianza total; el valor p de su prueba Z es {p}, menor que 0.05.";
    mixNotShown: "{term} gives {share}% of the total variance; its Z test's p-value is {p}, not below 0.05, a rough test that few levels rarely pass.",
        "{term} da {share}% de la varianza total; el valor p de su prueba Z es {p}, no menor que 0.05, una prueba aproximada que con pocos niveles rara vez se pasa.";
    mixKrNote: "The fixed terms are tested with Kenward and Roger's correction for estimated variances.",
        "Los términos fijos se prueban con la corrección de Kenward y Roger por las varianzas estimadas.";
    mixSatNote: "The fixed terms are tested with Satterthwaite's approximate degrees of freedom.",
        "Los términos fijos se prueban con los grados de libertad aproximados de Satterthwaite.";
    mixFixedShown: "Fixed terms with a p-value below 0.05: {terms}.", "Términos fijos con un valor p menor que 0.05: {terms}.";
    mixFixedNone: "No fixed term has a p-value below 0.05.", "Ningún término fijo tiene un valor p menor que 0.05.";
    mixEffectsMore: "The random effects have {count} more levels than the table lists.", "Los efectos aleatorios tienen {count} niveles más de los que da la tabla.";
    mixTukeyDiffer: "{factor}: by Tukey's method, {count} of the {pairs} pairs of fitted means differ at α = {alpha}; the intervals hold all together with {level} confidence.",
        "{factor}: según el método de Tukey, {count} de los {pairs} pares de medias ajustadas difieren con α = {alpha}; los intervalos se cumplen todos juntos con {level} de confianza.";
    mixTukeyNone: "{factor}: by Tukey's method, no pair of fitted means differs at α = {alpha}; the intervals hold all together with {level} confidence.",
        "{factor}: según el método de Tukey, ningún par de medias ajustadas difiere con α = {alpha}; los intervalos se cumplen todos juntos con {level} de confianza.";
    mixComponentTerm: "Variance component", "Componente de varianza";
    glossaryMixComponent: "how much a random term's levels scatter, as a variance; with the error's they add up to the total.",
        "cuánto se dispersan los niveles de un término aleatorio, como varianza; con la del error suman el total.";
    mixEffectTerm: "Random effect", "Efecto aleatorio";
    glossaryMixEffect: "the model's best guess of how far one level of a random term sits from the average, pulled toward 0 the more, the fewer its rows and the noisier they are.",
        "la mejor estimación del modelo de qué tan lejos del promedio está un nivel de un término aleatorio, jalada hacia 0 cuantas menos filas tenga y más ruidosas sean.";
    glossaryMixS: "the error's standard deviation, the scatter between rows with every factor at the same level, in the response's units.",
        "la desviación estándar del error, la dispersión entre filas con todos los factores en el mismo nivel, en las unidades de la respuesta.";
    mixKrTerm: "Kenward and Roger's test", "Prueba de Kenward y Roger";
    glossaryMixKr: "an F test of a fixed term that allows for the variances' being estimated: it widens the standard errors and sets the denominator's degrees of freedom from the data.",
        "una prueba F de un término fijo que toma en cuenta que las varianzas son estimadas: amplía los errores estándar y fija los grados de libertad del denominador a partir de los datos.";
    mixSatTerm: "Satterthwaite's test", "Prueba de Satterthwaite";
    glossaryMixSat: "an F test of a fixed term whose denominator's degrees of freedom are matched to how well the variances behind it are known.",
        "una prueba F de un término fijo cuyos grados de libertad del denominador se ajustan a qué tan bien se conocen las varianzas que la sustentan.";

    // In plain words.
    plainMixedAsk: "You asked how {response} changes with {fixed}, when {random} vary too, from {n} rows where all of them were recorded.",
        "Preguntaste cómo cambia {response} con {fixed}, cuando {random} también varían, a partir de {n} filas donde se registraron todos.";
    plainMixAskOne: "You asked how {response} changes with {fixed}, when {random} varies too, from {n} rows where all of them were recorded.",
        "Preguntaste cómo cambia {response} con {fixed}, cuando {random} también varía, a partir de {n} filas donde se registraron todos.";
    plainMixAskOnly: "You asked how much of the scatter in {response} comes from {random}, and how much from one row to the next, from {n} rows where all of them were recorded.",
        "Preguntaste cuánta de la dispersión de {response} viene de {random}, y cuánta de una fila a la siguiente, a partir de {n} filas donde se registraron todos.";
    plainMixSample: "The levels of {random} you measured stand for all the others you could have drawn, such as the batches, people or days still to come, so StatLab measures how much they scatter instead of comparing one with another.",
        "Los niveles de {random} que mediste representan a todos los que podrían haber tocado, como los lotes, las personas o los días por venir, así que StatLab mide cuánto se dispersan en vez de comparar uno con otro.";
    plainMixScatter: "Of the scatter in {response} that is left once the chosen settings are taken out, {list}.",
        "De la dispersión de {response} que queda al quitar el efecto de los valores elegidos, {list}.";
    plainMixScatterOnly: "Of the scatter in {response}, {list}.", "De la dispersión de {response}, {list}.";
    plainMixPart: "{share}% comes from differences between the levels of {term} (a typical distance of {sd} from their average)",
        "{share}% viene de diferencias entre los niveles de {term} (una distancia típica de {sd} respecto a su promedio)";
    plainMixPartTogether: "{share}% comes from {term}, where each combination goes its own way (a typical distance of {sd})",
        "{share}% viene de {term}, donde cada combinación va por su lado (una distancia típica de {sd})";
    plainMixPartRows: "{share}% comes from one row to the next with everything else the same (a typical distance of {sd})",
        "{share}% viene de una fila a la siguiente con todo lo demás igual (una distancia típica de {sd})";
    plainMixPartZero: "For {term}, the data show no scatter beyond what the rows' own ups and downs would give, so its part is put at 0; that is not proof that there is none.",
        "En {term}, los datos no muestran dispersión más allá de la que darían las subidas y bajadas de las propias filas, así que su parte se pone en 0; eso no prueba que no haya.";
    plainMixLoose: "Those shares are known only loosely, since they rest on few levels: the typical distance for {term} rests on {levels}, and could be anywhere from about {low} to {high}.",
        "Esas partes se conocen solo de forma aproximada, porque se apoyan en pocos niveles: la distancia típica de {term} se apoya en {levels}, y podría estar entre cerca de {low} y {high}.";
    plainMixSure: "How sure is each effect? For each, StatLab works out the chance that luck alone, the levels of {random} you happened to draw included, would give a difference at least this big (the p-value), and compares it with the usual cutoff of {cutoff}.",
        "¿Qué tan seguro es cada efecto? Para cada uno, StatLab calcula la probabilidad de que solo el azar, incluidos los niveles de {random} que te tocaron, diera una diferencia al menos así de grande (el valor p), y la compara con el umbral usual de {cutoff}.";
    plainMixTermShown: "{term}: {p}, so luck would give it {chance}, rarer than the cutoff; the data give good reason to conclude that it changes {response}.",
        "{term}: {p}, así que el azar lo daría {chance}, más raro que el umbral; los datos dan buenas razones para concluir que cambia {response}.";
    plainMixTermNot: "{term}: {p}, so luck would give it {chance}, not rarer than the cutoff; there is no clear sign that it changes {response}, though that is not proof that it does not.",
        "{term}: {p}, así que el azar lo daría {chance}, no más raro que el umbral; no hay señal clara de que cambie {response}, aunque eso no prueba que no lo haga.";
    plainMixTermsMore: "The table gives the other {count}.", "La tabla da los otros {count}.";
    plainMixStep: "Each step of 1 in {name} goes with a change of {coef} in {response}.", "Cada paso de 1 en {name} va con un cambio de {coef} en {response}.";
    plainMixNextTerm: "Next: the largest part of the scatter comes from {term}, so look for what differs between its levels before you tune anything else; making them alike would steady {response} the most.",
        "Siguiente paso: la mayor parte de la dispersión viene de {term}, así que busca qué cambia entre sus niveles antes de ajustar otra cosa; hacerlos parejos es lo que más estabilizaría {response}.";
    plainMixNextRows: "Next: the largest part of the scatter comes from one row to the next with everything the same, so look first at how the work is done and measured each time.",
        "Siguiente paso: la mayor parte de la dispersión viene de una fila a la siguiente con todo igual, así que mira primero cómo se hace y se mide el trabajo cada vez.";
    plainMixNextLevels: "To pin these shares down, or to notice smaller effects, more levels of {term} help far more than more rows of the ones you have.",
        "Para precisar estas partes, o notar efectos más pequeños, sirven mucho más niveles nuevos de {term} que más filas de los que ya tienes.";
    plainMixNextPlots: "And look at the plots of what is left over, each row's distance above or below the model: they should scatter evenly around zero with no pattern.",
        "Y mira las gráficas de lo que sobra, la distancia de cada fila por encima o por debajo del modelo: deben dispersarse parejo alrededor de cero sin patrón.";

    // The details.
    detailsMixModel: "Linear mixed model y = Xβ + ΣZᵢuᵢ + e of {response}, uᵢ ~ N(0, σᵢ²I) and e ~ N(0, σ²I) independent, with fixed terms {fixed} and random terms {random}, on n = {n} rows and p = {p} fixed coefficients with the constant; a term that holds a random factor is random, and each fixed factor is coded (1, 0, −1).",
        "Modelo lineal mixto y = Xβ + ΣZᵢuᵢ + e de {response}, uᵢ ~ N(0, σᵢ²I) y e ~ N(0, σ²I) independientes, con términos fijos {fixed} y términos aleatorios {random}, con n = {n} filas y p = {p} coeficientes fijos con la constante; un término que contiene un factor aleatorio es aleatorio, y cada factor fijo se codifica (1, 0, −1).";
    detailsMixNoFixed: "the constant alone", "solo la constante";
    detailsMixReml: "REML: the variances maximize the likelihood of the n − p contrasts free of β, −2 ln L_R = (n − p)·ln 2π + ln|V| + ln|X'V⁻¹X| + (y − Xb)'V⁻¹(y − Xb) = {l}, b = (X'V⁻¹X)⁻¹X'V⁻¹y; AICc and BIC count the {d} variances above 0, on n − p.",
        "REML: las varianzas maximizan la verosimilitud de los n − p contrastes libres de β, −2 ln L_R = (n − p)·ln 2π + ln|V| + ln|X'V⁻¹X| + (y − Xb)'V⁻¹(y − Xb) = {l}, b = (X'V⁻¹X)⁻¹X'V⁻¹y; AICc y BIC cuentan las {d} varianzas mayores que 0, sobre n − p.";
    detailsMixMl: "ML: the variances maximize the full likelihood, −2 ln L = n·ln 2π + ln|V| + (y − Xb)'V⁻¹(y − Xb) = {l}, b = (X'V⁻¹X)⁻¹X'V⁻¹y; AICc and BIC count the coefficients and the variances above 0, {d} in all, on n.",
        "ML: las varianzas maximizan la verosimilitud completa, −2 ln L = n·ln 2π + ln|V| + (y − Xb)'V⁻¹(y − Xb) = {l}, b = (X'V⁻¹X)⁻¹X'V⁻¹y; AICc y BIC cuentan los coeficientes y las varianzas mayores que 0, {d} en total, sobre n.";
    detailsMixOptimum: "StatLab takes the optimum by Newton's method on the variances' ratios to σ² from several starts, in double-double arithmetic where the random levels are up to {most}, and keeps it only where the gradient is 0 to rounding and the likelihood falls away on every side.",
        "StatLab halla el óptimo por el método de Newton sobre las razones de las varianzas a σ² desde varios puntos de partida, en aritmética doble-doble mientras los niveles aleatorios sean hasta {most}, y lo acepta solo donde el gradiente es 0 salvo redondeo y la verosimilitud baja hacia todos lados.";
    detailsMixComponents: "Each variance's SE comes from the inverse of the observed information; Z = σ̂ᵢ²/SE with a one-sided p-value, and the {level}% interval exp(ln σ̂ᵢ² ± z·SE/σ̂ᵢ²). Both lean on many levels: with few, the Z test hardly ever shows a variance that is there. S = √σ̂² = {s}; R² = {r2}% and R²(adj) = {adj}%, from the conditional fits Xb + ΣZᵢûᵢ.",
        "El EE de cada varianza sale de la inversa de la información observada; Z = σ̂ᵢ²/EE con un valor p de una cola, y el intervalo de {level}% es exp(ln σ̂ᵢ² ± z·EE/σ̂ᵢ²). Ambos se apoyan en que haya muchos niveles: con pocos, la prueba Z casi nunca muestra una varianza que sí existe. S = √σ̂² = {s}; R² = {r2}% y R²(ajust.) = {adj}%, con los ajustes condicionales Xb + ΣZᵢûᵢ.";
    detailsMixDeviations: "As standard deviations, those intervals run {list}.", "Como desviaciones estándar, esos intervalos van {list}.";
    detailsMixDeviation: "from {low} to {high} for {term}", "de {low} a {high} para {term}";
    detailsMixZero: "At its lowest value, 0: {terms}. The likelihood still rises toward a negative variance there, so the estimate sits on the boundary, where neither the Z test nor the interval holds; none is given, and the other estimates and tests are those of the model without it.",
        "En su valor más bajo, 0: {terms}. Ahí la verosimilitud todavía sube hacia una varianza negativa, así que la estimación queda en la frontera, donde ni la prueba Z ni el intervalo son válidos; no se dan, y las demás estimaciones y pruebas son las del modelo sin él.";
    detailsMixKr: "Fixed terms by Kenward and Roger's (1997) method: F = (λ/ℓ)·(Lb)'(LΦ_A L')⁻¹(Lb), Φ_A = Φ + 2Φ[ΣΣ Wᵢⱼ(Qᵢⱼ − PᵢΦPⱼ)]Φ the covariance of b corrected for the variances' being estimated, W their covariance from the observed information, and λ and the denominator's degrees of freedom matched to the statistic's first two moments. With balanced data and no variance at 0 it gives the exact F tests.",
        "Términos fijos por el método de Kenward y Roger (1997): F = (λ/ℓ)·(Lb)'(LΦ_A L')⁻¹(Lb), Φ_A = Φ + 2Φ[ΣΣ Wᵢⱼ(Qᵢⱼ − PᵢΦPⱼ)]Φ la covarianza de b corregida por ser las varianzas estimadas, W la covarianza de estas según la información observada, y λ y los grados de libertad del denominador ajustados a los dos primeros momentos del estadístico. Con datos balanceados y ninguna varianza en 0 da las pruebas F exactas.";
    detailsMixSat: "Fixed terms by Satterthwaite's method: F = (Lb)'(LΦL')⁻¹(Lb)/ℓ; with one degree of freedom the denominator has 2v²/(g'Wg), v = LΦL' and g its gradient in the variances, W their covariance; with more, Fai and Cornelius's (1996) combination of those along the eigenvectors of LΦL' in the (1, 0, −1) coding. The standard errors are not corrected for the variances' being estimated, as Kenward and Roger's are.",
        "Términos fijos por el método de Satterthwaite: F = (Lb)'(LΦL')⁻¹(Lb)/ℓ; con un grado de libertad el denominador tiene 2v²/(g'Wg), v = LΦL' y g su gradiente en las varianzas, W la covarianza de estas; con más, la combinación de Fai y Cornelius (1996) de los que dan los vectores propios de LΦL' en la codificación (1, 0, −1). Los errores estándar no se corrigen por ser las varianzas estimadas, como sí lo hacen los de Kenward y Roger.";
    detailsMixNoDf: "No p-value for {terms}: its denominator would have so few degrees of freedom (2 or fewer in the directions it combines) that the statistic has no mean to match an F distribution to. Kenward and Roger's method, or more levels of the random terms, gives a test.",
        "Sin valor p para {terms}: su denominador tendría tan pocos grados de libertad (2 o menos en las direcciones que combina) que el estadístico no tiene media con la cual ajustar una distribución F. El método de Kenward y Roger, o más niveles de los términos aleatorios, da una prueba.";
    detailsMixFewDf: "The denominator of {terms} has 2 degrees of freedom or fewer, where an F statistic has no mean, so λ is taken as 1: read that p-value as rough.",
        "El denominador de {terms} tiene 2 grados de libertad o menos, donde un estadístico F no tiene media, así que λ se toma como 1: toma ese valor p como aproximado.";
    detailsMixEffects: "Random effects: ûᵢ = σ̂ᵢ²Zᵢ'V⁻¹(y − Xb), the best linear unbiased predictions, each with the standard error of û − u and Satterthwaite's degrees of freedom.",
        "Efectos aleatorios: ûᵢ = σ̂ᵢ²Zᵢ'V⁻¹(y − Xb), las mejores predicciones lineales insesgadas, cada una con el error estándar de û − u y los grados de libertad de Satterthwaite.";
    detailsMixMeans: "Fitted means: x₀'b with every other fixed factor's levels weighed alike, each covariate at its mean and the random effects at 0, each on its own degrees of freedom.",
        "Medias ajustadas: x₀'b con los niveles de cada otro factor fijo ponderados por igual, cada covariable en su media y los efectos aleatorios en 0, cada una con sus propios grados de libertad.";
    detailsMixTukey: "Tukey's comparisons: T = d/SE(d) for each pair of a fixed factor's fitted means, the adjusted p-value P(Q > |T|·√2) and the simultaneous interval from the studentized range of k means on that pair's own degrees of freedom.",
        "Comparaciones de Tukey: T = d/EE(d) para cada par de medias ajustadas de un factor fijo, el valor p ajustado P(Q > |T|·√2) y el intervalo simultáneo con el rango estudentizado de k medias y los grados de libertad propios de ese par.";
    detailsMixPredict: "Predictions at the {count} rows with every predictor but no response: x₀'b plus the random effects of the levels the data have, a new level's put at 0; the {level}% interval for the fit takes the error of b and û, and of a new level its whole variance, and the prediction interval adds σ̂².",
        "Predicciones en las {count} filas con todos los predictores pero sin respuesta: x₀'b más los efectos aleatorios de los niveles que tienen los datos, con el de un nivel nuevo en 0; el intervalo de {level}% del ajuste toma el error de b y û, y de un nivel nuevo toda su varianza, y el de predicción suma σ̂².";
    detailsMixUnusual: "A row is flagged for a standardized conditional residual beyond ±2.", "Una fila se marca por un residuo condicional estandarizado más allá de ±2.";
    detailsMixedReference: "Assumes that the random levels are a fair draw from many, that their effects and the errors are normal, and that each has one spread throughout. References: Searle, Casella and McCulloch, Variance Components (1992); Kenward and Roger, Small sample inference for fixed effects from restricted maximum likelihood, Biometrics 53 (1997).",
        "Supone que los niveles aleatorios son una muestra justa de muchos, que sus efectos y los errores son normales, y que cada uno tiene una sola dispersión en todas partes. Referencias: Searle, Casella y McCulloch, Variance Components (1992); Kenward y Roger, Small sample inference for fixed effects from restricted maximum likelihood, Biometrics 53 (1997).";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// In plain words and The details of a mixed effects model.
pub fn mixed_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = predictor_names(meta);
    let covariates = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_of = |t: &Value| t.as_u64().and_then(|t| terms.get(t as usize)).cloned().unwrap_or_default();
    let label = |t: &Value| json!(term_label(meta, &term_of(t)));
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    let random: Vec<Value> = value["random"].as_array().cloned().unwrap_or_default();
    let tests: Vec<Value> = value["tests"].as_array().cloned().unwrap_or_default();
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let is_random = |g: &Value| g["random"].as_bool() == Some(true);
    let in_terms = |g: usize| terms.iter().any(|term| term.contains(&(covariates + g)));
    let named = |wanted: bool| -> Vec<Value> {
        factors
            .iter()
            .enumerate()
            .filter(|(g, factor)| is_random(factor) == wanted && in_terms(*g))
            .map(|(_, factor)| factor["name"].clone())
            .collect()
    };
    let drawn = named(true);
    let mut settings: Vec<Value> = named(false);
    settings.extend(names.iter().take(covariates).map(|name| json!(name)));
    let asked = [("response", response.clone()), ("random", list(drawn.clone())), ("n", count(n))];
    plain.push(join(vec![
        if settings.is_empty() {
            m("plainMixAskOnly", &asked)
        } else {
            let mut values = asked.to_vec();
            values.push(("fixed", list(settings.clone())));
            m(if drawn.len() == 1 { "plainMixAskOne" } else { "plainMixedAsk" }, &values)
        },
        m("plainMixSample", &[("random", list(drawn.clone()))]),
    ]));

    // Where the scatter comes from, the largest part first.
    let percent = |c: &Value| 100.0 * f(&c["share"]).unwrap_or(f64::NAN);
    let spread = |c: &Value| sig(f(&c["variance"]).unwrap_or(f64::NAN).sqrt());
    let above: Vec<&Value> = random.iter().filter(|entry| f(&entry["variance"]).is_some_and(|v| v > 0.0)).collect();
    let mut parts: Vec<(f64, Value)> = above
        .iter()
        .map(|entry| {
            let term = term_of(&entry["term"]);
            (
                percent(entry),
                m(
                    if term.len() == 1 { "plainMixPart" } else { "plainMixPartTogether" },
                    &[("share", num("fixed2", percent(entry))), ("term", plain_term(&names, &term)), ("sd", spread(entry))],
                ),
            )
        })
        .collect();
    let error = &value["error"];
    parts.push((percent(error), m("plainMixPartRows", &[("share", num("fixed2", percent(error))), ("sd", spread(error))])));
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut said = vec![m(
        if settings.is_empty() { "plainMixScatterOnly" } else { "plainMixScatter" },
        &[("response", response.clone()), ("list", list(parts.into_iter().map(|(_, part)| part).collect()))],
    )];
    for entry in random.iter().filter(|entry| f(&entry["variance"]) == Some(0.0)) {
        said.push(m("plainMixPartZero", &[("term", plain_term(&names, &term_of(&entry["term"])))]));
    }
    // The part known least well: the one with the fewest levels.
    let fewest = above.iter().min_by_key(|entry| entry["levels"].as_u64().unwrap_or(0));
    if let Some(entry) = fewest
        && let (Some(low), Some(high)) = (f(&entry["lower"]), f(&entry["upper"]))
    {
        said.push(m(
            "plainMixLoose",
            &[
                ("term", plain_term(&names, &term_of(&entry["term"]))),
                ("levels", count(entry["levels"].as_u64().unwrap_or(0) as usize)),
                ("low", num("sig4", low.sqrt())),
                ("high", num("sig4", high.sqrt())),
            ],
        ));
    }
    plain.push(join(said));

    // The fixed terms: how sure each is.
    let tested: Vec<&Value> = tests.iter().filter(|t| f(&t["p"]).is_some()).collect();
    let shown = |t: &Value| f(&t["p"]).is_some_and(|p_value| p_value < ALPHA);
    if !tested.is_empty() {
        plain.push(m("plainMixSure", &[("random", list(drawn.clone())), ("cutoff", cutoff(ALPHA))]));
        for test in tested.iter().take(MOST_TERMS) {
            let p_of = f(&test["p"]).unwrap_or(f64::NAN);
            plain.push(m(
                if shown(test) { "plainMixTermShown" } else { "plainMixTermNot" },
                &[
                    ("term", plain_term(&names, &term_of(&test["term"]))),
                    ("p", p_value(p_of)),
                    ("chance", chance(p_of)),
                    ("response", response.clone()),
                ],
            ));
        }
        if tested.len() > MOST_TERMS {
            plain.push(m("plainMixTermsMore", &[("count", count(tested.len() - MOST_TERMS))]));
        }
    }

    // Each fixed term that matters: a covariate's slope, a factor's averages and which of them differ,
    // and the factors that work together.
    let means = value["means"].as_array().cloned().unwrap_or_default();
    let comparisons = value["comparisons"].as_array().cloned().unwrap_or_default();
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    for test in tested.iter().filter(|t| shown(t)).take(MOST_TERMS) {
        let term = term_of(&test["term"]);
        if term.len() > 1 {
            let crossed = list(term.iter().map(|&k| json!(names.get(k).cloned().unwrap_or_default())).collect());
            plain.push(m(if term.len() == 2 { "plainGenDependsTwo" } else { "plainGenDependsMore" }, &[("factors", crossed)]));
            continue;
        }
        let [at] = term[..] else { continue };
        if at < covariates {
            let slope = coefficients.iter().find(|c| c["term"] == test["term"]).and_then(|c| f(&c["coef"]));
            if let Some(slope) = slope {
                plain.push(m("plainMixStep", &[("name", json!(names[at])), ("coef", sig(slope)), ("response", response.clone())]));
            }
            continue;
        }
        let factor = &factors[at - covariates];
        let Some(fitted) = means.iter().find(|entry| entry["term"] == test["term"]) else { continue };
        // A nested factor's levels come with the ones they sit in: the table gives those.
        if fitted["factors"].as_array().is_some_and(|inside| inside.len() > 1) {
            continue;
        }
        let level_name = |l: usize| factor["levels"][l].clone();
        let entries = fitted["means"].as_array().cloned().unwrap_or_default();
        let mut items: Vec<Value> = entries
            .iter()
            .take(MOST_LEVELS)
            .filter_map(|entry| {
                let level = entry["levels"][0].as_u64()? as usize;
                Some(m("plainGenLevelMean", &[("level", level_name(level)), ("mean", sig(f(&entry["mean"])?))]))
            })
            .collect();
        if entries.len() > MOST_LEVELS {
            items.push(m("plainGenMeansMore", &[("count", count(entries.len() - MOST_LEVELS))]));
        }
        let mut said =
            vec![m("plainGenMeans", &[("response", response.clone()), ("factor", factor["name"].clone()), ("list", list(items))])];
        let tukey = comparisons.iter().find(|c| c["term"] == test["term"]).and_then(|c| c["pairs"].as_array());
        if let Some(all) = tukey.filter(|all| all.iter().all(|pair| pair["p"].is_number()) && entries.len() > 2) {
            let alpha = super::alpha_of(level);
            let pairs: Vec<&Value> = all.iter().filter(|pair| f(&pair["p"]).is_some_and(|p_value| p_value < alpha)).collect();
            if pairs.is_empty() {
                said.push(p("plainGenPairsNone"));
            } else {
                let mut named: Vec<Value> = pairs
                    .iter()
                    .take(MOST_PAIRS)
                    .map(|pair| {
                        let level = |key: &str| level_name(pair[key].as_u64().unwrap_or(0) as usize);
                        m("plainGenPair", &[("a", level("i")), ("b", level("j"))])
                    })
                    .collect();
                if pairs.len() > MOST_PAIRS {
                    named.push(m("plainGenPairsMore", &[("count", count(pairs.len() - MOST_PAIRS))]));
                }
                said.push(m("plainGenPairsApart", &[("list", list(named))]));
            }
        }
        plain.push(join(said));
    }

    // What could not be worked out, the predictions and the unusual rows.
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_label(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    plain.extend(predictions_plain(meta, value, &response));
    let mut away = value.clone();
    for row in away["unusual"].as_array_mut().into_iter().flatten() {
        row["largeResidual"] = json!(true);
    }
    plain.extend(unusual_plain(&away));

    // What to do next.
    let largest = above.iter().max_by(|a, b| percent(a).total_cmp(&percent(b)));
    let mut next = vec![match largest {
        Some(entry) if percent(entry) > percent(error) => {
            m("plainMixNextTerm", &[("term", plain_term(&names, &term_of(&entry["term"]))), ("response", response.clone())])
        }
        _ => p("plainMixNextRows"),
    }];
    if let Some(entry) = random.iter().min_by_key(|entry| entry["levels"].as_u64().unwrap_or(0)) {
        next.push(m("plainMixNextLevels", &[("term", plain_term(&names, &term_of(&entry["term"])))]));
    }
    if meta["residuals"].as_bool() != Some(false) {
        next.push(p("plainMixNextPlots"));
    }
    plain.push(join(next));

    // The details.
    let fixed_terms: Vec<Value> = tests.iter().map(|t| label(&t["term"])).collect();
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let mut first = vec![m(
        "detailsMixModel",
        &[
            ("response", response.clone()),
            ("fixed", if fixed_terms.is_empty() { p("detailsMixNoFixed") } else { list(fixed_terms) }),
            ("random", list(random.iter().map(|entry| label(&entry["term"])).collect())),
            ("n", count(n)),
            ("p", count(rank)),
        ],
    )];
    let ml = meta["method"] == "ml";
    let variances = above.len() + 1;
    first.push(m(
        if ml { "detailsMixMl" } else { "detailsMixReml" },
        &[("l", sig(f(&value["minusTwoLogL"]).unwrap_or(f64::NAN))), ("d", count(if ml { variances + rank } else { variances }))],
    ));
    first.push(m("detailsMixOptimum", &[("most", count(statlab_core::mixed::MOST_DOUBLE_DOUBLE))]));
    details.push(join(first));
    let level_shown = num("number", 100.0 * level);
    let r2 = |key: &str| f(&value[key]).map_or(json!("–"), |r| num("fixed2", 100.0 * r.max(0.0)));
    let mut components = vec![m(
        "detailsMixComponents",
        &[
            ("level", level_shown.clone()),
            ("s", sig(f(&value["s"]).unwrap_or(f64::NAN))),
            ("r2", r2("rSquared")),
            ("adj", r2("rSquaredAdj")),
        ],
    )];
    let deviations: Vec<Value> = random
        .iter()
        .map(|entry| (json!(label(&entry["term"])), entry))
        .chain([(p("regError"), &value["error"])])
        .filter_map(|(term, entry)| {
            let ends = [("low", num("sig4", f(&entry["lower"])?.sqrt())), ("high", num("sig4", f(&entry["upper"])?.sqrt()))];
            Some(m("detailsMixDeviation", &[ends[0].clone(), ends[1].clone(), ("term", term)]))
        })
        .collect();
    if !deviations.is_empty() {
        components.push(m("detailsMixDeviations", &[("list", list(deviations))]));
    }
    let zeros: Vec<Value> = random.iter().filter(|entry| f(&entry["variance"]) == Some(0.0)).map(|entry| label(&entry["term"])).collect();
    if !zeros.is_empty() {
        components.push(m("detailsMixZero", &[("terms", list(zeros))]));
    }
    details.push(join(components));
    if !tests.is_empty() {
        let satterthwaite = meta["test"] == "satterthwaite";
        details.push(p(if satterthwaite { "detailsMixSat" } else { "detailsMixKr" }));
        let of = |test: &&Value| label(&test["term"]);
        let bare: Vec<Value> = tests.iter().filter(|t| f(&t["f"]).is_some() && f(&t["p"]).is_none()).map(|t| of(&t)).collect();
        let few: Vec<Value> = tests.iter().filter(|t| f(&t["denDf"]).is_some_and(|df| df <= 2.0)).map(|t| of(&t)).collect();
        if !bare.is_empty() {
            details.push(m("detailsMixNoDf", &[("terms", list(bare))]));
        }
        if !satterthwaite && !few.is_empty() {
            details.push(m("detailsMixFewDf", &[("terms", list(few))]));
        }
    }
    details.push(p("detailsMixEffects"));
    if !means.is_empty() {
        details.push(p("detailsMixMeans"));
    }
    if !comparisons.is_empty() {
        details.push(p("detailsMixTukey"));
    }
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if let Some(predictions) = value["predictions"].as_array().filter(|list| !list.is_empty()) {
        details.push(m("detailsMixPredict", &[("count", count(predictions.len())), ("level", level_shown)]));
    }
    details.push(join(vec![p("detailsMixUnusual"), p("detailsMixedReference")]));
    (plain, details)
}
