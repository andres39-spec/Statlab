//! In plain words and The details for tolerance intervals and acceptance sampling (P8e), with the
//! words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, join, m, num, p, share};

/// How many samples or plans plain words tell; the tables give the rest.
const TOLD: usize = 4;

words! {
    // Tolerance intervals: tables, charts and readings.
    tlVariable: "Variable", "Variable";
    tlSummaryName: "Summary", "Resumen";
    tlN: "N", "N";
    tlMean: "Mean", "Media";
    tlSd: "StDev", "Desv. est.";
    tlFactor: "Factor k", "Factor k";
    tlNormalLower: "Lower bound", "Límite inferior";
    tlNormalUpper: "Upper bound", "Límite superior";
    tlNormalCaption: "Normal method", "Método normal";
    tlNpCaption: "Nonparametric method", "Método no paramétrico";
    tlNpLower: "Lower bound", "Límite inferior";
    tlNpUpper: "Upper bound", "Límite superior";
    tlRank: "Order statistic r", "Estadístico de orden r";
    tlAchieved: "Achieved confidence", "Confianza lograda";
    tlAdCaption: "Test of normality", "Prueba de normalidad";
    tlAd: "Anderson-Darling A²", "A² de Anderson-Darling";
    tlAdP: "P-value", "Valor p";
    tlAdPValue: "{p}", "{p}";
    tlHistogram: "Histogram of {name} with its tolerance interval", "Histograma de {name} con su intervalo de tolerancia";
    tlHistogramKey: "Each bar counts the values in its range; the lines mark the interval by the normal and the nonparametric method.", "Cada barra cuenta los valores en su rango; las líneas marcan el intervalo por el método normal y por el no paramétrico.";
    tlNormalLine: "Normal method", "Método normal";
    tlNpLine: "Nonparametric method", "Método no paramétrico";
    tlReadTwo: "Each interval covers at least {coverage} of the population with {level} confidence.", "Cada intervalo cubre por lo menos el {coverage} de la población con {level} de confianza.";
    tlReadLower: "Each lower bound has at least {coverage} of the population above it, with {level} confidence.", "Cada límite inferior tiene por lo menos el {coverage} de la población por encima, con {level} de confianza.";
    tlReadUpper: "Each upper bound has at least {coverage} of the population below it, with {level} confidence.", "Cada límite superior tiene por lo menos el {coverage} de la población por debajo, con {level} de confianza.";
    tlMethodTwo: "The normal method's k is exact, from Odeh, Chou and Owen's integral, where tables print Howe's approximation.", "El k del método normal es exacto, de la integral de Odeh, Chou y Owen, donde las tablas imprimen la aproximación de Howe.";
    tlMethodOne: "The normal method's k is exact, from the noncentral t distribution.", "El k del método normal es exacto, de la distribución t no central.";
    tlMethodNp: "The nonparametric method takes order statistics of the data, whatever their distribution; its confidence is the one the sample size allows.", "El método no paramétrico toma estadísticos de orden de los datos, sea cual sea su distribución; su confianza es la que permite el tamaño de la muestra.";
    tlNpShort: "A sample is too small for the nonparametric method to reach the confidence asked: its interval is the smallest to the largest value, at the confidence shown.", "Una muestra es demasiado pequeña para que el método no paramétrico alcance la confianza pedida: su intervalo va del valor más pequeño al más grande, con la confianza que se muestra.";
    tlTerm: "Tolerance interval", "Intervalo de tolerancia";
    tlCoverageTerm: "Coverage", "Cobertura";
    tlNpTerm: "Nonparametric tolerance interval", "Intervalo de tolerancia no paramétrico";
    glossaryTlInterval: "a range that holds at least a given share of the population's values (not just its mean) with a given confidence.", "un rango que contiene por lo menos cierta parte de los valores de la población (no solo su media) con cierta confianza.";
    glossaryTlCoverage: "the share of the population the interval should hold, such as 95% or 99%.", "la parte de la población que el intervalo debe contener, como 95% o 99%.";
    glossaryTlNp: "an interval between two order statistics of the sample, valid for any continuous distribution; small samples cannot reach a high confidence.", "un intervalo entre dos estadísticos de orden de la muestra, válido para cualquier distribución continua; las muestras pequeñas no alcanzan una confianza alta.";

    // Tolerance intervals: In plain words.
    plainTlIntro: "A tolerance interval is a range that covers a given share of everything the process makes, not just its average. Each range here is worked out with {level} confidence: a range worked out this way catches at least that share for {share} samples.", "Un intervalo de tolerancia es un rango que cubre cierta parte de todo lo que hace el proceso, no solo su promedio. Cada rango aquí se calcula con {level} de confianza: un rango calculado así atrapa por lo menos esa parte en {share} muestras.";
    plainTlTwo: "From the {n} values of {name}, at least {coverage} of all of it lies between {lower} and {upper}.", "Con los {n} valores de {name}, por lo menos el {coverage} de todo ello queda entre {lower} y {upper}.";
    plainTlLower: "From the {n} values of {name}, at least {coverage} of all of it lies above {lower}.", "Con los {n} valores de {name}, por lo menos el {coverage} de todo ello queda por encima de {lower}.";
    plainTlUpper: "From the {n} values of {name}, at least {coverage} of all of it lies below {upper}.", "Con los {n} valores de {name}, por lo menos el {coverage} de todo ello queda por debajo de {upper}.";
    plainTlSummaryTwo: "From {n} values with an average of {mean}, at least {coverage} of everything the process makes lies between {lower} and {upper}.", "Con {n} valores de promedio {mean}, por lo menos el {coverage} de todo lo que hace el proceso queda entre {lower} y {upper}.";
    plainTlSummaryLower: "From {n} values with an average of {mean}, at least {coverage} of everything the process makes lies above {lower}.", "Con {n} valores de promedio {mean}, por lo menos el {coverage} de todo lo que hace el proceso queda por encima de {lower}.";
    plainTlSummaryUpper: "From {n} values with an average of {mean}, at least {coverage} of everything the process makes lies below {upper}.", "Con {n} valores de promedio {mean}, por lo menos el {coverage} de todo lo que hace el proceso queda por debajo de {upper}.";
    plainTlMore: "The tables give the other {k} samples.", "Las tablas dan las otras {k} muestras.";
    plainTlBell: "These ranges assume the values follow a bell-shaped curve, most values near the middle and fewer far out; a range this wide is needed because a few values only hint at where the far ends of the curve lie.", "Estos rangos suponen que los valores siguen una curva en forma de campana, la mayoría de los valores cerca del centro y menos lejos de él; hace falta un rango así de ancho porque unos pocos valores solo insinúan dónde quedan los extremos de la curva.";
    plainTlShapeGood: "The values of {name} fit that shape well enough.", "Los valores de {name} encajan bastante bien con esa forma.";
    plainTlShapePoor: "The values of {name} do not look like that shape: if they really had it, data this far from it would turn up {chance}. Trust instead the range that works for any shape, from {lower} to {upper}.", "Los valores de {name} no parecen tener esa forma: si de verdad la tuvieran, datos así de lejos de ella saldrían {chance}. Confía mejor en el rango que sirve para cualquier forma, de {lower} a {upper}.";
    plainTlShapePoorBound: "The values of {name} do not look like that shape: if they really had it, data this far from it would turn up {chance}. Trust instead the bound that works for any shape, {bound}.", "Los valores de {name} no parecen tener esa forma: si de verdad la tuvieran, datos así de lejos de ella saldrían {chance}. Confía mejor en el límite que sirve para cualquier forma, {bound}.";
    plainTlNeither: "The values of {name} do not look like that shape: if they really had it, data this far from it would turn up {chance}. The method that works for any shape cannot help yet either: with only {n} values, even the most extreme ones catch the share only {achieved}. Neither answer can be trusted yet; the method for any shape needs at least {needed} values.", "Los valores de {name} no parecen tener esa forma: si de verdad la tuvieran, datos así de lejos de ella saldrían {chance}. El método que sirve para cualquier forma tampoco ayuda todavía: con solo {n} valores, incluso los más extremos atrapan esa parte solo {achieved}. Ninguna de las dos respuestas es confiable todavía; el método para cualquier forma necesita por lo menos {needed} valores.";
    plainTlFew: "With only {n} values, the range for any shape is simply the smallest to the largest value, and even that catches the share only {chance}; take more values if the shape is in doubt.", "Con solo {n} valores, el rango para cualquier forma es simplemente del valor más pequeño al más grande, y aun así atrapa esa parte solo {chance}; toma más valores si la forma está en duda.";
    plainTlNext: "Next: set the range beside the specification limits. If it sits inside them, nearly everything the process makes meets the specification; if it pokes out, expect parts outside.", "Siguiente paso: pon el rango junto a los límites de especificación. Si queda dentro, casi todo lo que hace el proceso cumple la especificación; si se sale, espera piezas fuera.";

    // Tolerance intervals: The details.
    detailsTlTwo: "{name}: n = {n}, x̄ = {mean}, s = {sd}; x̄ ± k₂·s with k₂ = {k} for P = {coverage} and γ = {level}, solved from Odeh, Chou and Owen's (1987) integral P(coverage ≥ P) = √(2/π) ∫₀^∞ Q_χ²(ν r²(u/√n)/k²) e^(−u²/2) du = γ, ν = n − 1, r the half-width with Φ(z + r) − Φ(z − r) = P.", "{name}: n = {n}, x̄ = {mean}, s = {sd}; x̄ ± k₂·s con k₂ = {k} para P = {coverage} y γ = {level}, despejado de la integral de Odeh, Chou y Owen (1987) P(cobertura ≥ P) = √(2/π) ∫₀^∞ Q_χ²(ν r²(u/√n)/k²) e^(−u²/2) du = γ, ν = n − 1, r la semiamplitud con Φ(z + r) − Φ(z − r) = P.";
    detailsTlOne: "{name}: n = {n}, x̄ = {mean}, s = {sd}; the bound x̄ ∓ k₁·s with k₁ = {k} for P = {coverage} and γ = {level}, where k₁√n is the γ quantile of the noncentral t with ν = n − 1 and δ = z_P·√n.", "{name}: n = {n}, x̄ = {mean}, s = {sd}; el límite x̄ ∓ k₁·s con k₁ = {k} para P = {coverage} y γ = {level}, donde k₁√n es el cuantil γ de la t no central con ν = n − 1 y δ = z_P·√n.";
    detailsTlNpTwo: "Nonparametric: x₍ᵣ₎ to x₍ₙ₊₁₋ᵣ₎ with r = {rank}, the largest whose coverage, distributed as Beta(n + 1 − 2r, 2r), reaches P with confidence I_(1−P)(2r, n + 1 − 2r) = {achieved}.", "No paramétrico: x₍ᵣ₎ a x₍ₙ₊₁₋ᵣ₎ con r = {rank}, el mayor cuya cobertura, distribuida como Beta(n + 1 − 2r, 2r), alcanza P con confianza I_(1−P)(2r, n + 1 − 2r) = {achieved}.";
    detailsTlNpOne: "Nonparametric: the order statistic of rank {rank} from its end, whose coverage, distributed as Beta(n + 1 − r, r), reaches P with confidence {achieved}.", "No paramétrico: el estadístico de orden de rango {rank} desde su extremo, cuya cobertura, distribuida como Beta(n + 1 − r, r), alcanza P con confianza {achieved}.";
    detailsTlAd: "Anderson-Darling A² = {ad}, p {pv}, against a normal distribution with the sample's mean and standard deviation.", "A² de Anderson-Darling = {ad}, p {pv}, contra una distribución normal con la media y la desviación estándar de la muestra.";
    detailsTlPIs: "= {p}", "= {p}";
    detailsTlPBelow: "< 0.005", "< 0.005";
    detailsTlHowe: "Howe's (1969) approximation k₂ ≈ z_((1+P)/2)·√(ν(1 + 1/n)/χ²_(1−γ, ν)), which most tables print, runs a little below the exact factor for small n.", "La aproximación de Howe (1969) k₂ ≈ z_((1+P)/2)·√(ν(1 + 1/n)/χ²_(1−γ, ν)), que imprimen la mayoría de las tablas, queda un poco por debajo del factor exacto para n pequeña.";

    // Acceptance sampling: tables, charts and readings.
    asPlanCaption: "The plan", "El plan";
    asSampleSize: "Sample size (n)", "Tamaño de muestra (n)";
    asAcceptanceNumber: "Acceptance number (c)", "Número de aceptación (c)";
    asCriticalDistance: "Critical distance (k)", "Distancia crítica (k)";
    asExactSize: "Size before rounding up", "Tamaño antes de redondear hacia arriba";
    asRisksCaption: "Chance of acceptance and the risks", "Probabilidad de aceptación y los riesgos";
    asN: "n", "n";
    asC: "c", "c";
    asK: "k", "k";
    asPaAql: "Pa at the AQL", "Pa en el NCA";
    asPaRql: "Pa at the RQL", "Pa en el NCR";
    asAlphaActual: "Producer's risk", "Riesgo del productor";
    asBetaActual: "Consumer's risk", "Riesgo del consumidor";
    asOutgoingCaption: "Average outgoing quality (rejected lots sorted)", "Calidad promedio de salida (lotes rechazados seleccionados)";
    asAoqAql: "AOQ at the AQL (%)", "AOQ en el NCA (%)";
    asAoqRql: "AOQ at the RQL (%)", "AOQ en el NCR (%)";
    asAtiAql: "ATI at the AQL", "ATI en el NCA";
    asAtiRql: "ATI at the RQL", "ATI en el NCR";
    asAoql: "AOQL (%)", "AOQL (%)";
    asAoqlAt: "At incoming (%)", "Con entrada de (%)";
    asOcTitle: "Operating characteristic (OC) curve", "Curva característica de operación (OC)";
    asOcKey: "The chance of accepting a lot at each incoming quality; the AQL and RQL are marked on each plan's curve.", "La probabilidad de aceptar un lote con cada calidad de entrada; el NCA y el NCR están marcados en la curva de cada plan.";
    asAoqTitle: "Average outgoing quality (AOQ) curve", "Curva de calidad promedio de salida (AOQ)";
    asAoqKey: "The defectives left after inspection at each incoming quality, rejected lots sorted; its peak is the AOQL.", "Los defectuosos que quedan después de la inspección con cada calidad de entrada, con los lotes rechazados seleccionados; su pico es el AOQL.";
    asAtiTitle: "Average total inspection (ATI) curve", "Curva de inspección total promedio (ATI)";
    asAtiKey: "The items inspected per lot at each incoming quality, rejected lots sorted in full.", "Los artículos inspeccionados por lote con cada calidad de entrada, con los lotes rechazados seleccionados por completo.";
    asFractionAxis: "Incoming fraction defective (%)", "Fracción defectuosa de entrada (%)";
    asDefectsAxis: "Incoming defects per 100 units", "Defectos de entrada por 100 unidades";
    asPaAxis: "Probability of acceptance", "Probabilidad de aceptación";
    asAoqAxis: "Average outgoing quality (%)", "Calidad promedio de salida (%)";
    asAtiAxis: "Items inspected per lot", "Artículos inspeccionados por lote";
    asReadLevels: "AQL {aql}% with producer's risk {alpha}; RQL {rql}% with consumer's risk {beta}.", "NCA {aql}% con riesgo del productor {alpha}; NCR {rql}% con riesgo del consumidor {beta}.";
    asMethodBinomial: "The chance of acceptance is binomial: the sample is a small part of a large lot.", "La probabilidad de aceptación es binomial: la muestra es una parte pequeña de un lote grande.";
    asMethodHyper: "The chance of acceptance is hypergeometric: the sample is drawn without replacement from a lot holding round(p·N) defectives.", "La probabilidad de aceptación es hipergeométrica: la muestra se saca sin reemplazo de un lote con round(p·N) defectuosos.";
    asMethodPoisson: "The chance of acceptance is Poisson: defects per unit, more than one possible on a unit.", "La probabilidad de aceptación es de Poisson: defectos por unidad, más de uno posible en una unidad.";
    asMethodKnown: "By variables with σ known: accept when (limit − x̄)/σ ≥ k.", "Por variables con σ conocida: aceptar cuando (límite − x̄)/σ ≥ k.";
    asMethodUnknown: "By variables with σ unknown: accept when (limit − x̄)/s ≥ k.", "Por variables con σ desconocida: aceptar cuando (límite − x̄)/s ≥ k.";
    asMethodOutgoing: "The outgoing quality assumes rejected lots are sorted in full and their defectives replaced.", "La calidad de salida supone que los lotes rechazados se seleccionan por completo y se reemplazan sus defectuosos.";
    asAqlTerm: "AQL", "NCA";
    asRqlTerm: "RQL", "NCR";
    asOcTerm: "OC curve", "Curva OC";
    asAoqlTerm: "AOQL", "AOQL";
    glossaryAsAql: "the acceptable quality level: a fraction defective good enough that its lots should nearly always be accepted (with chance 1 − α).", "el nivel de calidad aceptable: una fracción defectuosa lo bastante buena para que sus lotes casi siempre se acepten (con probabilidad 1 − α).";
    glossaryAsRql: "the rejectable quality level (also LTPD): a fraction defective bad enough that its lots should rarely be accepted (with chance β).", "el nivel de calidad rechazable (también LTPD): una fracción defectuosa tan mala que sus lotes casi nunca deben aceptarse (con probabilidad β).";
    glossaryAsOc: "the chance of accepting a lot, plotted against the lot's fraction defective.", "la probabilidad de aceptar un lote, graficada contra la fracción defectuosa del lote.";
    glossaryAsAoql: "the average outgoing quality limit: the worst long-run fraction defective that leaves inspection when rejected lots are sorted.", "el límite de calidad promedio de salida: la peor fracción defectuosa a largo plazo que sale de la inspección cuando se seleccionan los lotes rechazados.";

    // Acceptance sampling: In plain words.
    plainAsIntro: "An acceptance plan decides from a sample whether to take a lot or send it back, so not every item has to be checked.", "Un plan de aceptación decide con una muestra si se toma un lote o se regresa, para no revisar cada artículo.";
    plainAsAttributes: "Plan {plan}: check {n} items from each lot, and accept the lot if {c} or fewer of them are defective.", "Plan {plan}: revisa {n} artículos de cada lote y acepta el lote si {c} o menos de ellos son defectuosos.";
    plainAsDefects: "Plan {plan}: check {n} units from each lot, and accept the lot if {c} or fewer defects turn up on them.", "Plan {plan}: revisa {n} unidades de cada lote y acepta el lote si aparecen {c} defectos o menos en ellas.";
    plainAsVariables: "Plan {plan}: measure {n} items from each lot, and accept the lot if their average sits at least {k} typical distances (the usual distance of a value from the average) inside the limit.", "Plan {plan}: mide {n} artículos de cada lote y acepta el lote si su promedio queda por lo menos {k} distancias típicas (la distancia usual de un valor al promedio) dentro del límite.";
    plainAsGood: "A good lot, {aql}% defective, is accepted {chance}: the goal was at least {goal}.", "Un lote bueno, con {aql}% de defectuosos, se acepta {chance}: la meta era por lo menos {goal}.";
    plainAsBad: "A bad lot, {rql}% defective, slips through {chance}: the goal was at most {goal}.", "Un lote malo, con {rql}% de defectuosos, se cuela {chance}: la meta era como mucho {goal}.";
    plainAsMeets: "This plan meets both goals.", "Este plan cumple ambas metas.";
    plainAsMissesGood: "This plan turns away too many good lots.", "Este plan rechaza demasiados lotes buenos.";
    plainAsMissesBad: "This plan lets too many bad lots through.", "Este plan deja pasar demasiados lotes malos.";
    plainAsMissesBoth: "This plan misses both goals.", "Este plan no cumple ninguna de las dos metas.";
    plainAsOutgoing: "If every rejected lot is sorted and its defectives replaced, the quality that leaves inspection is never worse on average than {aoql}% defective, the worst case coming when lots arrive about {at}% defective.", "Si cada lote rechazado se selecciona y se reemplazan sus defectuosos, la calidad que sale de la inspección nunca es en promedio peor que {aoql}% de defectuosos, y el peor caso llega cuando los lotes vienen con alrededor de {at}% de defectuosos.";
    plainAsMore: "The tables give the other {k} plans.", "Las tablas dan las otras {k} planes.";
    plainAsBigger: "A larger sample tells good lots from bad ones more sharply, at the cost of more checking.", "Una muestra más grande distingue mejor los lotes buenos de los malos, a cambio de revisar más.";
    plainAsNext: "Next: pick items for the sample at random from all over the lot, and keep a record of each lot's result to see whether quality drifts.", "Siguiente paso: escoge los artículos de la muestra al azar de todo el lote y lleva registro del resultado de cada lote para ver si la calidad cambia.";

    // Acceptance sampling: The details.
    detailsAsAttributes: "Plan n = {n}, c = {c}: Pa(AQL) = {paAql}, α = 1 − Pa(AQL) = {alpha}; Pa(RQL) = {paRql} = β.", "Plan n = {n}, c = {c}: Pa(NCA) = {paAql}, α = 1 − Pa(NCA) = {alpha}; Pa(NCR) = {paRql} = β.";
    detailsAsVariables: "Plan n = {n}, k = {k}: Pa(p) = Φ(√n·(z_p − k)) with σ known; Pa(AQL) = {paAql}, Pa(RQL) = {paRql}.", "Plan n = {n}, k = {k}: Pa(p) = Φ(√n·(z_p − k)) con σ conocida; Pa(NCA) = {paAql}, Pa(NCR) = {paRql}.";
    detailsAsVariablesUnknown: "Plan n = {n}, k = {k}: with σ estimated, Pa(p) = P(T′ > k√n) exactly, T′ the noncentral t with n − 1 degrees of freedom and noncentrality z_p·√n; Pa(AQL) = {paAql}, Pa(RQL) = {paRql}.", "Plan n = {n}, k = {k}: con σ estimada, Pa(p) = P(T′ > k√n) exactamente, T′ la t no central con n − 1 grados de libertad y no centralidad z_p·√n; Pa(NCA) = {paAql}, Pa(NCR) = {paRql}.";
    detailsAsBinomial: "Pa(p) = P(D ≤ c) for D binomial (n, p), from the regularized incomplete beta function I_(1−p)(n − c, c + 1).", "Pa(p) = P(D ≤ c) para D binomial (n, p), con la función beta incompleta regularizada I_(1−p)(n − c, c + 1).";
    detailsAsHyper: "Pa(p) = P(D ≤ c) for D hypergeometric: n drawn from a lot of N = {lot} holding round(p·N) defectives.", "Pa(p) = P(D ≤ c) para D hipergeométrica: n sacados de un lote de N = {lot} con round(p·N) defectuosos.";
    detailsAsPoisson: "Pa(p) = P(D ≤ c) for D Poisson with mean n·p, from the regularized incomplete gamma function Q(c + 1, n·p).", "Pa(p) = P(D ≤ c) para D de Poisson con media n·p, con la función gamma incompleta regularizada Q(c + 1, n·p).";
    detailsAsSearch: "The plan is the smallest c, and for it the smallest n with Pa(RQL) ≤ β, whose Pa(AQL) ≥ 1 − α.", "El plan es la c más pequeña, y para ella la n más pequeña con Pa(NCR) ≤ β, cuya Pa(NCA) ≥ 1 − α.";
    detailsAsVariablesPlan: "k = (z_AQL·z_β + z_RQL·z_α)/(z_α + z_β) = {k} and n = ((z_α + z_β)/(z_AQL − z_RQL))² = {exact}, rounded up to {n}.", "k = (z_NCA·z_β + z_NCR·z_α)/(z_α + z_β) = {k} y n = ((z_α + z_β)/(z_NCA − z_NCR))² = {exact}, redondeado hacia arriba a {n}.";
    detailsAsVariablesPlanUnknown: "Wallis's approximation n ≈ ((z_α + z_β)/(z_AQL − z_RQL))²·(1 + k²/2) = {exact} starts the search; n = {n} is the smallest sample size whose k with Pa(AQL) = 1 − α exactly, k = {k}, gives Pa(RQL) at most β.", "La aproximación de Wallis n ≈ ((z_α + z_β)/(z_NCA − z_NCR))²·(1 + k²/2) = {exact} inicia la búsqueda; n = {n} es el menor tamaño de muestra cuyo k con Pa(NCA) = 1 − α exactamente, k = {k}, da Pa(NCR) de β como mucho.";
    detailsAsOutgoing: "AOQ(p) = p·Pa(p)·(N − n)/N and ATI(p) = n + (1 − Pa(p))·(N − n) with N = {lot}; the AOQL, {aoql}, at p = {at}, where Pa(p) − n·p·f(p) = 0, f the probability of exactly c in n − 1 (Poisson: at n·p); over p = D/N for the hypergeometric.", "AOQ(p) = p·Pa(p)·(N − n)/N y ATI(p) = n + (1 − Pa(p))·(N − n) con N = {lot}; el AOQL, {aoql}, en p = {at}, donde Pa(p) − n·p·f(p) = 0, f la probabilidad de exactamente c en n − 1 (Poisson: en n·p); sobre p = D/N para la hipergeométrica.";
}

fn f(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap_or(f64::NAN)
}

fn stat(x: f64) -> Value {
    num("sig6", x)
}

/// The fewest values whose smallest and largest (or, for a bound, the most extreme) cover the share
/// with the confidence asked, whatever the shape: 1 − nPⁿ⁻¹ + (n − 1)Pⁿ two-sided, 1 − Pⁿ one-sided.
fn fewest_for_any_shape(coverage: f64, confidence: f64, two: bool) -> f64 {
    let reached = |n: f64| {
        let achieved = if two { 1.0 - n * coverage.powf(n - 1.0) + (n - 1.0) * coverage.powf(n) } else { 1.0 - coverage.powf(n) };
        achieved >= confidence
    };
    let (mut low, mut high) = (1.0, 2.0);
    while !reached(high) && high < 1e12 {
        low = high;
        high *= 2.0;
    }
    while high - low > 1.0 {
        let middle = ((low + high) / 2.0).floor();
        if reached(middle) { high = middle } else { low = middle }
    }
    high
}

/// In plain words and The details of tolerance intervals.
pub fn tolerance_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let samples = value["samples"].as_array().cloned().unwrap_or_default();
    let interval = value["interval"].as_str().unwrap_or("two-sided");
    let two = interval == "two-sided";
    let coverage = num("percent", f(value, "coverage"));
    let level = f(value, "confidence");
    let mut plain = vec![m("plainTlIntro", &[("level", num("percent", level)), ("share", share(level))])];
    let mut told = Vec::new();
    for row in samples.iter().take(TOLD) {
        let (lower, upper) = (stat(f(row, "lower")), stat(f(row, "upper")));
        let values = [("coverage", coverage.clone()), ("lower", lower), ("upper", upper)];
        told.push(if row["name"].is_null() {
            let mut values = values.to_vec();
            values.extend([("n", num("count", f(row, "n"))), ("mean", stat(f(row, "mean")))]);
            m(
                match interval {
                    "two-sided" => "plainTlSummaryTwo",
                    "lower" => "plainTlSummaryLower",
                    _ => "plainTlSummaryUpper",
                },
                &values,
            )
        } else {
            let mut values = values.to_vec();
            values.extend([("n", num("count", f(row, "n"))), ("name", row["name"].clone())]);
            m(
                match interval {
                    "two-sided" => "plainTlTwo",
                    "lower" => "plainTlLower",
                    _ => "plainTlUpper",
                },
                &values,
            )
        });
    }
    if samples.len() > TOLD {
        told.push(m("plainTlMore", &[("k", num("count", (samples.len() - TOLD) as f64))]));
    }
    plain.push(join(told));
    let mut shape = vec![p("plainTlBell")];
    for row in samples.iter().take(TOLD).filter(|row| !row["name"].is_null()) {
        let name = row["name"].clone();
        let np = &row["nonparametric"];
        let pv = f(&row["adP"], "value");
        let below = row["adP"]["bound"] == json!("<");
        if row["adP"].is_null() {
            continue;
        }
        if (below || pv < 0.05) && np["reached"].as_bool() == Some(false) {
            // Neither the bell-shaped range nor the one for any shape is safe (M4 review 9).
            shape.push(m(
                "plainTlNeither",
                &[
                    ("name", name.clone()),
                    ("chance", chance(pv)),
                    ("n", num("count", f(row, "n"))),
                    ("achieved", chance(f(np, "achieved"))),
                    ("needed", num("count", fewest_for_any_shape(f(value, "coverage"), level, two))),
                ],
            ));
        } else if below || pv < 0.05 {
            shape.push(if two {
                m(
                    "plainTlShapePoor",
                    &[("name", name.clone()), ("chance", chance(pv)), ("lower", stat(f(np, "lower"))), ("upper", stat(f(np, "upper")))],
                )
            } else {
                let bound = if interval == "lower" { f(np, "lower") } else { f(np, "upper") };
                m("plainTlShapePoorBound", &[("name", name.clone()), ("chance", chance(pv)), ("bound", stat(bound))])
            });
        } else {
            shape.push(m("plainTlShapeGood", &[("name", name)]));
        }
    }
    plain.push(join(shape));
    plain.push(p("plainTlNext"));

    let mut details = Vec::new();
    for row in &samples {
        let name = if row["name"].is_null() { p("tlSummaryName") } else { row["name"].clone() };
        details.push(m(
            if two { "detailsTlTwo" } else { "detailsTlOne" },
            &[
                ("name", name),
                ("n", num("count", f(row, "n"))),
                ("mean", stat(f(row, "mean"))),
                ("sd", stat(f(row, "sd"))),
                ("k", stat(f(row, "k"))),
                ("coverage", num("number", f(value, "coverage"))),
                ("level", num("number", level)),
            ],
        ));
        if row["name"].is_null() {
            continue;
        }
        let np = &row["nonparametric"];
        details.push(m(
            if two { "detailsTlNpTwo" } else { "detailsTlNpOne" },
            &[("rank", num("count", f(np, "rank"))), ("achieved", num("sig6", f(np, "achieved")))],
        ));
        if !row["adP"].is_null() {
            let pv = if row["adP"]["bound"] == json!("<") {
                p("detailsTlPBelow")
            } else {
                m("detailsTlPIs", &[("p", num("sig4", f(&row["adP"], "value")))])
            };
            details.push(m("detailsTlAd", &[("ad", num("sig4", f(row, "ad"))), ("pv", pv)]));
        }
    }
    if two {
        details.push(p("detailsTlHowe"));
    }
    let _ = meta;
    (plain, details)
}

fn verdict(good: bool, bad: bool) -> Value {
    p(match (good, bad) {
        (true, true) => "plainAsMeets",
        (false, true) => "plainAsMissesGood",
        (true, false) => "plainAsMissesBad",
        _ => "plainAsMissesBoth",
    })
}

/// In plain words and The details of acceptance sampling.
pub fn acceptance_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let attributes = value["kind"].as_str() == Some("attributes");
    let poisson = attributes && value["distribution"].as_str() == Some("poisson");
    let plans = value["plans"].as_array().cloned().unwrap_or_default();
    let (aql, rql, alpha, beta) = (f(value, "aql"), f(value, "rql"), f(value, "alpha"), f(value, "beta"));
    let lot = value["lot"].as_f64();
    let mut plain = vec![p("plainAsIntro")];
    for (i, row) in plans.iter().take(TOLD).enumerate() {
        let label = num("count", (i + 1) as f64);
        let opening = if attributes {
            m(
                if poisson { "plainAsDefects" } else { "plainAsAttributes" },
                &[("plan", label), ("n", num("count", f(row, "n"))), ("c", num("count", f(row, "c")))],
            )
        } else {
            m("plainAsVariables", &[("plan", label), ("n", num("count", f(row, "n"))), ("k", num("sig4", f(row, "k")))])
        };
        let (pa_good, pa_bad) = (f(row, "paAql"), f(row, "paRql"));
        let mut paragraph = vec![
            opening,
            m("plainAsGood", &[("aql", num("sig6", aql * 100.0)), ("chance", chance(pa_good)), ("goal", chance(1.0 - alpha))]),
            m("plainAsBad", &[("rql", num("sig6", rql * 100.0)), ("chance", chance(pa_bad)), ("goal", chance(beta))]),
            verdict(pa_good >= 1.0 - alpha - 1e-12, pa_bad <= beta + 1e-12),
        ];
        if attributes && lot.is_some() {
            paragraph.push(m(
                "plainAsOutgoing",
                &[("aoql", num("sig4", f(row, "aoql") * 100.0)), ("at", num("sig4", f(row, "aoqlAt") * 100.0))],
            ));
        }
        plain.push(join(paragraph));
    }
    if plans.len() > TOLD {
        plain.push(m("plainAsMore", &[("k", num("count", (plans.len() - TOLD) as f64))]));
    }
    plain.push(join(vec![p("plainAsBigger"), p("plainAsNext")]));

    let mut details = Vec::new();
    for row in &plans {
        let (pa_good, pa_bad) = (f(row, "paAql"), f(row, "paRql"));
        details.push(if attributes {
            m(
                "detailsAsAttributes",
                &[
                    ("n", num("count", f(row, "n"))),
                    ("c", num("count", f(row, "c"))),
                    ("paAql", num("sig4", pa_good)),
                    ("alpha", num("sig4", 1.0 - pa_good)),
                    ("paRql", num("sig4", pa_bad)),
                ],
            )
        } else {
            m(
                if value["sigma"].as_str() == Some("known") { "detailsAsVariables" } else { "detailsAsVariablesUnknown" },
                &[
                    ("n", num("count", f(row, "n"))),
                    ("k", num("sig6", f(row, "k"))),
                    ("paAql", num("sig4", pa_good)),
                    ("paRql", num("sig4", pa_bad)),
                ],
            )
        });
        if attributes && let Some(lot) = lot {
            details.push(m(
                "detailsAsOutgoing",
                &[("lot", num("count", lot)), ("aoql", num("sig4", f(row, "aoql"))), ("at", num("sig4", f(row, "aoqlAt")))],
            ));
        }
    }
    if attributes {
        details.push(match value["distribution"].as_str() {
            Some("hypergeometric") => m("detailsAsHyper", &[("lot", num("count", lot.unwrap_or(f64::NAN)))]),
            Some("poisson") => p("detailsAsPoisson"),
            _ => p("detailsAsBinomial"),
        });
        if value["plan"].is_object() {
            details.push(p("detailsAsSearch"));
        }
    } else if value["plan"].is_object() {
        let plan = &value["plan"];
        details.push(m(
            if value["sigma"].as_str() == Some("known") { "detailsAsVariablesPlan" } else { "detailsAsVariablesPlanUnknown" },
            &[("k", num("sig6", f(plan, "k"))), ("exact", num("sig6", f(plan, "exact"))), ("n", num("count", f(plan, "n")))],
        ));
    }
    let _ = meta;
    (plain, details)
}

#[cfg(test)]
mod review_tests {
    use super::*;

    /// Values that are not bell-shaped, too few for the method for any shape: neither range is
    /// trusted, and the fewest values that method needs is told (M4 review 9).
    #[test]
    fn neither_range_is_trusted_when_both_fall_short() {
        let value = json!({
            "interval": "two-sided", "coverage": 0.95, "confidence": 0.95,
            "samples": [{
                "name": "Head 1", "n": 30, "mean": 502.0, "sd": 1.5, "lower": 498.0, "upper": 506.0,
                "adP": {"value": 0.012, "bound": null},
                "nonparametric": {"lower": 498.8, "upper": 504.8, "rank": 1, "achieved": 0.446, "reached": false},
            }],
        });
        let text = serde_json::to_string(&tolerance_story(&json!({}), &value).0).unwrap();
        assert!(text.contains("plainTlNeither") && text.contains("93"), "{text}");
        assert!(!text.contains("plainTlShapePoor"), "{text}");
        assert_eq!(fewest_for_any_shape(0.95, 0.95, true), 93.0);
        assert_eq!(fewest_for_any_shape(0.95, 0.95, false), 59.0);
    }
}
