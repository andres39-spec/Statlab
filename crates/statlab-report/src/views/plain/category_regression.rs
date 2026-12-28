//! In plain words and The details for Ordinal logistic regression and Nominal logistic regression
//! (P11), with the words of their tables, readings and glossary beyond Fit regression model's and
//! binary logistic regression's.

use serde_json::{Value, json};
use statlab_data::js;

use super::fit_regression::settings_of;
use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value, share};
use crate::scripts::fit_regression::{coefficient_name, predictor_names};

/// The level the model's and the terms' tests are read at.
pub const ALPHA: f64 = 0.05;

/// The observations each setting and category should hold on average for the goodness-of-fit
/// statistics to follow chi-square.
const ENOUGH: f64 = 5.0;

/// The most categories, levels and rows In plain words goes through one by one.
const MOST_CATEGORIES: usize = 5;
const MOST_LEVELS: usize = 4;
const MOST_ROWS: usize = 8;

words! {
    // Tables.
    catCategoryInOrder: "Category, first to last", "Categoría, de la primera a la última";
    catReferenceRow: "{value} (reference event)", "{value} (evento de referencia)";
    catLogit: "Logit", "Logit";
    catAgainst: "{category} / {reference}", "{category} / {reference}";
    catConstant: "Constant: {category} or before", "Constante: {category} o antes";
    catLogLikelihood: "Log-likelihood", "Log-verosimilitud";
    catRsq: "R-sq, McFadden (%)", "R-cuad. de McFadden (%)";
    catTestsCaption: "Tests that the slopes are 0", "Pruebas de que las pendientes son 0";
    catAllSlopes: "All slopes", "Todas las pendientes";
    catLr: "G (LR chi-square)", "G (chi-cuadrada RV)";
    catProportionalTest: "Proportional odds (score)", "Momios proporcionales (puntajes)";
    catPairsCaption: "Pairs of observations in different categories", "Pares de observaciones en categorías distintas";
    catPairs: "Pairs", "Pares";
    catNumber: "Number", "Número";
    catPercent: "Percent", "Porcentaje";
    catConcordant: "Concordant", "Concordantes";
    catDiscordant: "Discordant", "Discordantes";
    catTies: "Ties", "Empates";
    catAssociationCaption: "Measures of association", "Medidas de asociación";
    catSomers: "Somers' D", "D de Somers";
    catGamma: "Goodman-Kruskal gamma", "Gamma de Goodman-Kruskal";
    catTau: "Kendall's tau-a", "Tau-a de Kendall";
    catFitsCaption: "Observed counts and fitted chances", "Conteos observados y probabilidades ajustadas";
    catProfileCaption: "Fitted chances as each predictor changes, the others held", "Probabilidades ajustadas al cambiar cada predictor, con los demás fijos";
    catPredictor: "Predictor", "Predictor";
    catSetting: "Value", "Valor";
    catSeenColumn: "{category}: count", "{category}: conteo";
    catChanceColumn: "{category}: chance", "{category}: probabilidad";
    catPredictCaption: "Predicted chances, with {level}% confidence intervals", "Probabilidades predichas, con intervalos de confianza de {level}%";
    catCategory: "Category", "Categoría";
    catChance: "Chance", "Probabilidad";

    // Plots.
    catCurveTitle: "Fitted chance of each {response} by {predictor}", "Probabilidad ajustada de cada {response} según {predictor}";
    catCurveTitleGroup: "Fitted chance of each {response} by {predictor}, {groups}", "Probabilidad ajustada de cada {response} según {predictor}, {groups}";
    catGroupIs: "{name} = {level}", "{name} = {level}";
    catCurveKey: "Each line is one category; at any setting the lines add up to 1. The other predictors are held at their means.", "Cada línea es una categoría; en cualquier valor las líneas suman 1. Los demás predictores se mantienen en sus medias.";

    // Readings.
    catLinkLogit: "P({response} is {category} or before) = exp(Y′)/(1 + exp(Y′)), and likewise for each later category but the last: Y′ is that category's constant plus the same slopes times the predictors, so a positive slope makes the first categories more likely.", "P({response} es {category} o antes) = exp(Y′)/(1 + exp(Y′)), e igual para cada categoría siguiente menos la última: Y′ es la constante de esa categoría más las mismas pendientes por los predictores, así que una pendiente positiva hace más probables las primeras categorías.";
    catLinkNormit: "P({response} is {category} or before) = Φ(Y′), the standard normal distribution function, and likewise for each later category but the last: Y′ is that category's constant plus the same slopes times the predictors, so a positive slope makes the first categories more likely.", "P({response} es {category} o antes) = Φ(Y′), la función de distribución normal estándar, e igual para cada categoría siguiente menos la última: Y′ es la constante de esa categoría más las mismas pendientes por los predictores, así que una pendiente positiva hace más probables las primeras categorías.";
    catLinkGompit: "P({response} is {category} or before) = 1 − exp(−exp(Y′)), and likewise for each later category but the last: Y′ is that category's constant plus the same slopes times the predictors, so a positive slope makes the first categories more likely.", "P({response} es {category} o antes) = 1 − exp(−exp(Y′)), e igual para cada categoría siguiente menos la última: Y′ es la constante de esa categoría más las mismas pendientes por los predictores, así que una pendiente positiva hace más probables las primeras categorías.";
    catLinkNominal: "Reference event: {reference}. Each other category k has its own Y′ = ln(P(k)/P({reference})), a constant plus slopes times the predictors, so a positive slope makes k more likely against {reference}.", "Evento de referencia: {reference}. Cada otra categoría k tiene su propia Y′ = ln(P(k)/P({reference})), una constante más pendientes por los predictores, así que una pendiente positiva hace k más probable frente a {reference}.";
    catSparseReading: "The settings hold fewer than 5 observations a category on average, too few for the Pearson and deviance statistics to follow chi-square: read them as a guide only.", "Los valores de los predictores tienen en promedio menos de 5 observaciones por categoría, muy pocas para que los estadísticos de Pearson y de devianza sigan una chi-cuadrada: léelos solo como guía.";
    catProportionalShown: "The test of proportional odds has a p-value of {p}, below 0.05: one slope for every cut does not describe the data well.", "La prueba de momios proporcionales tiene un valor p de {p}, menor que 0.05: una sola pendiente para todos los cortes no describe bien los datos.";
    catProportionalNone: "The test of proportional odds has a p-value of {p}, not below 0.05: no sign that the slopes differ from cut to cut.", "La prueba de momios proporcionales tiene un valor p de {p}, no menor que 0.05: no hay señal de que las pendientes cambien de un corte a otro.";

    // Glossary.
    catCumulativeTerm: "Cumulative chance", "Probabilidad acumulada";
    glossaryCatCumulative: "the chance of a category or any before it in the order. The model gives each one but the last a constant of its own, and all of them the same slopes.", "la probabilidad de una categoría o de cualquiera anterior en el orden. El modelo da a cada una, menos a la última, una constante propia, y a todas las mismas pendientes.";
    catProportionalTerm: "Proportional odds", "Momios proporcionales";
    glossaryCatProportional: "the assumption that one slope serves every cut of the order: a step of a predictor multiplies the odds of a category or before by the same factor wherever the order is cut (with the logit link).", "el supuesto de que una sola pendiente sirve para todos los cortes del orden: un paso de un predictor multiplica los momios de una categoría o antes por el mismo factor donde sea que se corte el orden (con el enlace logit).";
    catReferenceTerm: "Reference event", "Evento de referencia";
    glossaryCatReference: "the category every other is compared with. Another choice changes how the coefficients are written, not the fitted chances.", "la categoría con la que se compara cada una de las demás. Elegir otra cambia cómo se escriben los coeficientes, no las probabilidades ajustadas.";
    catLogLikelihoodTerm: "Log-likelihood", "Log-verosimilitud";
    glossaryCatLogLikelihood: "the logarithm of the probability the model gives to the categories observed; closer to 0 is a better fit, and twice the gap between two nested models is G, their likelihood-ratio chi-square.", "el logaritmo de la probabilidad que el modelo da a las categorías observadas; más cerca de 0 es mejor ajuste, y el doble de la diferencia entre dos modelos anidados es G, su chi-cuadrada de razón de verosimilitud.";
    catConcordantTerm: "Concordant pair", "Par concordante";
    glossaryCatConcordant: "two observations in different categories whose fitted chances fall in the same order as their categories; discordant when they fall in the opposite order.", "dos observaciones en categorías distintas cuyas probabilidades ajustadas quedan en el mismo orden que sus categorías; discordante cuando quedan en el orden contrario.";

    // In plain words.
    plainCatAskOrdinal: "You asked how {response}, whose categories run in order from {first} to {last}, depends on {predictors}, from {n} observations.", "Preguntaste cómo depende {response}, cuyas categorías van en orden de {first} a {last}, de {predictors}, a partir de {n} observaciones.";
    plainCatAskNominal: "You asked how the mix of {response} depends on {predictors}, from {n} observations sorted into {k} categories with no order.", "Preguntaste cómo depende la mezcla de {response} de {predictors}, a partir de {n} observaciones clasificadas en {k} categorías sin orden.";
    plainCatFitted: "StatLab gave each category its chance at every setting, the chances adding up to 1, choosing them so that the outcomes seen are as likely as they can be.", "StatLab dio a cada categoría su probabilidad en cada combinación de valores, de modo que las probabilidades suman 1, eligiéndolas para que los resultados vistos sean lo más probables posible.";
    plainCatFittedOrdinal: "It uses the order: a setting can only slide the whole scale toward one end or the other.", "Usa el orden: un valor solo puede deslizar toda la escala hacia un extremo o hacia el otro.";
    plainCatShift: "As {predictor} goes from {low} to {high}, the chances move: {list}.", "Cuando {predictor} pasa de {low} a {high}, las probabilidades cambian: {list}.";
    plainCatFromTo: "{category} from {a} to {b}", "{category} de {a} a {b}";
    plainCatPercent: "{value}%", "{value}%";
    plainCatTiny: "under 1 in ten thousand", "menos de 1 en diez mil";
    plainCatRare: "{value} in ten thousand", "{value} en diez mil";
    plainCatSure: "over 99%", "más de 99%";
    plainCatHeld: "The other settings are held at their averages, and other groups at the first of each.", "Los demás valores se mantienen en sus promedios, y los demás grupos en el primero de cada uno.";
    plainCatLevel: "With {factor} at {level} rather than {reference}, the chances move: {list}.", "Con {factor} en {level} en lugar de {reference}, las probabilidades cambian: {list}.";
    plainCatStrayShown: "The counts stray from the model more than luck easily explains: the chance of a gap this large from luck alone is {p}. The model may miss a bend, or a setting whose effect depends on another, so check its chances against the counts in the table.", "Los conteos se apartan del modelo más de lo que el azar explica con facilidad: la probabilidad de una diferencia así de grande solo por azar es {p}. Puede que al modelo se le escape una curva, o un valor cuyo efecto depende de otro, así que compara sus probabilidades con los conteos de la tabla.";
    plainCatStrayNone: "The counts stay about as close to the model as luck allows: the chance of a gap this large from luck alone is {p}, so there is no sign that it misses a pattern.", "Los conteos quedan tan cerca del modelo como el azar lo permite: la probabilidad de una diferencia así de grande solo por azar es {p}, así que no hay señal de que se le escape un patrón.";
    plainCatSlideShown: "The data do not go along with sliding the whole scale at once: the chance of a mismatch this large from luck alone is {p}. A setting seems to pull some steps of the scale harder than others, so treat the chances with care, and compare them with those of the command for categories with no order, in the same menu.", "Los datos no van de acuerdo con deslizar toda la escala a la vez: la probabilidad de un desajuste así de grande solo por azar es {p}. Parece que un valor jala algunos escalones de la escala más que otros, así que toma las probabilidades con cuidado, y compáralas con las del comando para categorías sin orden, en el mismo menú.";
    plainCatSlideNone: "Sliding the whole scale at once agrees with the data: the chance of a mismatch at least this large from luck alone is {p}, so there is no sign that a setting pulls some steps of the scale harder than others.", "Deslizar toda la escala a la vez concuerda con los datos: la probabilidad de un desajuste al menos así de grande solo por azar es {p}, así que no hay señal de que un valor jale algunos escalones de la escala más que otros.";
    plainCatPairs: "Take two observations that landed in different categories: the model puts them in the right order {right} of the time and in the wrong one {wrong} of the time, where guessing would do as often one as the other.", "Toma dos observaciones que quedaron en categorías distintas: el modelo las pone en el orden correcto {right} de las veces y en el contrario {wrong} de las veces, mientras que adivinar haría lo uno tanto como lo otro.";
    plainCatPredict: "Row {row} has no {response}, so StatLab works out the chances from that row's settings ({settings}): {list}.", "La fila {row} no tiene {response}, así que StatLab calcula las probabilidades a partir de los valores de esa fila ({settings}): {list}.";
    plainCatPredictItem: "{chance} for {category}", "{chance} para {category}";
    plainCatPredictRange: "The true chance of {category} there likely lies between {low} and {high}; ranges worked out this way hold the true value in {share} studies like this one.", "La probabilidad verdadera de {category} ahí probablemente está entre {low} y {high}; los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainCatNextReal: "Next: use the picture of the chances to find settings where the categories you want are likely, then make a new batch there and count what you get. Moving together is not proof that one causes the other; that new batch, or a planned experiment, can show it.", "Siguiente paso: usa la gráfica de las probabilidades para encontrar valores donde las categorías que quieres sean probables; luego haz ahí un lote nuevo y cuenta lo que obtienes. Moverse juntos no prueba que uno cause al otro; ese lote nuevo, o un experimento planeado, puede mostrarlo.";

    // The details.
    detailsCatOrdinal: "Maximum likelihood fit of McCullagh's cumulative link model {equation}, one constant θₖ for each of the {cuts} cuts between the {k} ordered categories and one β for all of them, from n = {n} observations at {patterns} settings of the predictors; p = {p} coefficients. The sign is common quality software's: β > 0 makes the first categories more likely. Programs that write θₖ − xᵀβ give −β.", "Ajuste por máxima verosimilitud del modelo de enlace acumulado de McCullagh {equation}, una constante θₖ para cada uno de los {cuts} cortes entre las {k} categorías ordenadas y una sola β para todos, a partir de n = {n} observaciones en {patterns} combinaciones de valores de los predictores; p = {p} coeficientes. El signo es el del software de calidad habitual: β > 0 hace más probables las primeras categorías. Los programas que escriben θₖ − xᵀβ dan −β.";
    detailsCatLogit: "ln[P(Y ≤ k)/(1 − P(Y ≤ k))] = θₖ + xᵀβ (proportional odds)", "ln[P(Y ≤ k)/(1 − P(Y ≤ k))] = θₖ + xᵀβ (momios proporcionales)";
    detailsCatNormit: "Φ⁻¹(P(Y ≤ k)) = θₖ + xᵀβ", "Φ⁻¹(P(Y ≤ k)) = θₖ + xᵀβ";
    detailsCatGompit: "ln(−ln(1 − P(Y ≤ k))) = θₖ + xᵀβ (proportional hazards)", "ln(−ln(1 − P(Y ≤ k))) = θₖ + xᵀβ (riesgos proporcionales)";
    detailsCatNominal: "Maximum likelihood fit of the baseline-category logit model ln[P(Y = k)/P(Y = r)] = θₖ + xᵀβₖ, with r = {reference} and a constant and slopes of its own for each of the other {cuts} categories, from n = {n} observations at {patterns} settings of the predictors; p = {p} coefficients.", "Ajuste por máxima verosimilitud del modelo logit de categoría base ln[P(Y = k)/P(Y = r)] = θₖ + xᵀβₖ, con r = {reference} y una constante y pendientes propias para cada una de las otras {cuts} categorías, a partir de n = {n} observaciones en {patterns} combinaciones de valores de los predictores; p = {p} coeficientes.";
    detailsCatLikelihood: "ln L = {ll}, without the multinomial coefficients, against ln L₀ = {ll0} for constants alone: McFadden's R² = 1 − ln L/ln L₀ = {r2}%. AIC = −2 ln L + 2p = {aic} and BIC = −2 ln L + p ln n = {bic}; between models of the same response, smaller is better.", "ln L = {ll}, sin los coeficientes multinomiales, contra ln L₀ = {ll0} para las constantes solas: R² de McFadden = 1 − ln L/ln L₀ = {r2}%. AIC = −2 ln L + 2p = {aic} y BIC = −2 ln L + p ln n = {bic}; entre modelos de la misma respuesta, menor es mejor.";
    detailsCatTests: "All slopes 0: G = 2(ln L − ln L₀) = {lr} on {d} DF, p = {p}; Wald's χ² = b′V⁻¹b = {wald}, p = {pw}. Each term's G is twice the fall in ln L when its columns are dropped and the model refitted, and its Wald χ² is b′V⁻¹b over its own coefficients; each coefficient's z = b/SE(b).", "Todas las pendientes 0: G = 2(ln L − ln L₀) = {lr} con {d} GL, p = {p}; χ² de Wald = b′V⁻¹b = {wald}, p = {pw}. La G de cada término es el doble de la caída de ln L al quitar sus columnas y reajustar el modelo, y su χ² de Wald es b′V⁻¹b sobre sus propios coeficientes; z = b/EE(b) para cada coeficiente.";
    detailsCatSe: "Standard errors come from the expected (Fisher) information, V = [Σⱼ mⱼ Dⱼ′ΣⱼDⱼ]⁻¹ at the fit, as in binary logistic regression and in common quality software. Programs that take the observed information, the negative Hessian, differ slightly in an ordinal model of more than two categories.", "Los errores estándar salen de la información esperada (de Fisher), V = [Σⱼ mⱼ Dⱼ′ΣⱼDⱼ]⁻¹ en el ajuste, como en la regresión logística binaria y en el software de calidad habitual. Los programas que toman la información observada, el hessiano negativo, difieren un poco en un modelo ordinal de más de dos categorías.";
    detailsCatSeNominal: "Standard errors come from the information matrix at the fit, V = I(θ, β)⁻¹; for this model the expected and the observed information are the same.", "Los errores estándar salen de la matriz de información en el ajuste, V = I(θ, β)⁻¹; en este modelo la información esperada y la observada son la misma.";
    detailsCatGoodness: "On the {patterns} settings and {k} categories: Pearson's χ² = Σ(nⱼₖ − mⱼπ̂ⱼₖ)²/(mⱼπ̂ⱼₖ) = {chi} and the deviance 2Σnⱼₖ ln(nⱼₖ/(mⱼπ̂ⱼₖ)) = {d}, each on {df} DF (p = {pp} and {pd}). Both need about 5 expected observations in most cells to follow χ²; here a cell holds {mean} on average.", "Sobre las {patterns} combinaciones de valores y {k} categorías: χ² de Pearson = Σ(nⱼₖ − mⱼπ̂ⱼₖ)²/(mⱼπ̂ⱼₖ) = {chi} y la devianza 2Σnⱼₖ ln(nⱼₖ/(mⱼπ̂ⱼₖ)) = {d}, cada una con {df} GL (p = {pp} y {pd}). Ambas necesitan unas 5 observaciones esperadas en la mayoría de las celdas para seguir una χ²; aquí una celda tiene {mean} en promedio.";
    detailsCatGoodnessNone: "The model has as many coefficients as the {patterns} settings and {k} categories have free counts, so it matches them exactly and no goodness-of-fit test is left.", "El modelo tiene tantos coeficientes como conteos libres tienen las {patterns} combinaciones de valores y {k} categorías, así que las reproduce exactamente y no queda prueba de bondad de ajuste.";
    detailsCatProportional: "Proportional odds: the score test of one β for every cut against a β of its own for each (Peterson and Harrell, 1990), χ² = U′I⁻¹U = {chi} on {df} DF, p = {p}, with the expected information. It needs no fit of the larger model, whose cumulative chances can cross; with few observations in a category it rejects too often.", "Momios proporcionales: la prueba de puntajes de una sola β para todos los cortes contra una β propia para cada uno (Peterson y Harrell, 1990), χ² = U′I⁻¹U = {chi} con {df} GL, p = {p}, con la información esperada. No necesita ajustar el modelo mayor, cuyas probabilidades acumuladas pueden cruzarse; con pocas observaciones en una categoría rechaza demasiado.";
    detailsCatPairs: "Of the {pairs} pairs of observations in different categories, {nc} are concordant, {nd} discordant and {nt} tied: Somers' D = (nc − nd)/(nc + nd + nt) = {somers}, gamma = (nc − nd)/(nc + nd) = {gamma} and tau-a = (nc − nd)/(N(N − 1)/2) = {tau}. StatLab orders the pairs by the fitted linear predictor and calls a tie only what is equal in it (within 10⁻¹⁰); common quality software also ties chances that are nearly equal, so its counts can differ a little.", "De los {pairs} pares de observaciones en categorías distintas, {nc} son concordantes, {nd} discordantes y {nt} empatados: D de Somers = (nc − nd)/(nc + nd + nt) = {somers}, gamma = (nc − nd)/(nc + nd) = {gamma} y tau-a = (nc − nd)/(N(N − 1)/2) = {tau}. StatLab ordena los pares por el predictor lineal ajustado y solo llama empate a lo que es igual en él (dentro de 10⁻¹⁰); el software de calidad habitual también empata probabilidades casi iguales, así que sus conteos pueden diferir un poco.";
    detailsCatRatios: "Odds ratios: exp(b·u) for a step u of a continuous predictor in no other term, exp(bₐ − b_b) between two levels of a factor, each with the Wald interval exp(estimate ± z·SE) at {level}%.", "Razones de probabilidades: exp(b·u) para un paso u de un predictor continuo que no está en otro término, exp(bₐ − b_b) entre dos niveles de un factor, cada una con el intervalo de Wald exp(estimación ± z·EE) al {level}%.";
    detailsCatStepOrdinal: "A step of Δx = {step} in {predictor} multiplies the odds of a category or before, at every cut, by exp(b·Δx) = {ratio}.", "Un paso de Δx = {step} en {predictor} multiplica los momios de una categoría o antes, en cada corte, por exp(b·Δx) = {ratio}.";
    detailsCatStepNominal: "A step of Δx = {step} in {predictor} multiplies the odds of {category} against {reference} by exp(b·Δx) = {ratio}.", "Un paso de Δx = {step} en {predictor} multiplica los momios de {category} frente a {reference} por exp(b·Δx) = {ratio}.";
    detailsCatPredict: "Predictions at the {count} rows with every predictor but no response: each category's chance π̂ₖ with its standard error by the delta method, and the {level}% interval taken on the logit of that chance, so it stays between 0 and 1. A row is marked beyond the data when x₀ᵀ(XᵀX)⁻¹x₀ is above every setting's.", "Predicciones en las {count} filas con todos los predictores pero sin respuesta: la probabilidad π̂ₖ de cada categoría con su error estándar por el método delta, y el intervalo de {level}% tomado en el logit de esa probabilidad, así que queda entre 0 y 1. Una fila se marca fuera de los datos cuando x₀ᵀ(XᵀX)⁻¹x₀ es mayor que el de todas las combinaciones ajustadas.";
    detailsCatNumerics: "The log-likelihood is concave, so StatLab maximizes it by Newton's method on its exact gradient and Hessian, each step halved while it overshoots, on columns made orthonormal in double-double arithmetic. Before it reports a fit it proves that a finite one exists (Albert and Anderson, 1984): data whose predictors separate the categories, completely or nearly, are refused, since their coefficients run off without bound however long a program iterates.", "La log-verosimilitud es cóncava, así que StatLab la maximiza por el método de Newton sobre su gradiente y hessiano exactos, partiendo cada paso a la mitad mientras se pase, sobre columnas ortonormales en aritmética de doble-doble. Antes de reportar un ajuste demuestra que existe uno finito (Albert y Anderson, 1984): los datos cuyos predictores separan las categorías, por completo o casi, se rechazan, porque sus coeficientes crecen sin límite por más que un programa itere.";
    detailsCatSourcesOrdinal: "It reproduces the mental impairment data of Agresti, Categorical Data Analysis (2nd ed., 2002), section 7.2, and the coal miners of McCullagh and Nelder, Generalized Linear Models (2nd ed., 1989), chapter 5. The method is McCullagh's, Regression Models for Ordinal Data (Journal of the Royal Statistical Society B 42, 1980).", "Reproduce los datos de deterioro mental de Agresti, Categorical Data Analysis (2.ª ed., 2002), sección 7.2, y los mineros del carbón de McCullagh y Nelder, Generalized Linear Models (2.ª ed., 1989), capítulo 5. El método es el de McCullagh, Regression Models for Ordinal Data (Journal of the Royal Statistical Society B 42, 1980).";
    detailsCatSourcesNominal: "It reproduces the alligators' food choice of Agresti, Categorical Data Analysis (2nd ed., 2002), section 7.1, whose text gives the method.", "Reproduce la elección de alimento de los caimanes de Agresti, Categorical Data Analysis (2.ª ed., 2002), sección 7.1, cuyo texto da el método.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// A term's p-value: its likelihood-ratio test's, or its Wald test's.
fn term_p(test: &Value) -> Option<f64> {
    f(&test["lrP"]).or_else(|| f(&test["waldP"]))
}

/// The observations a setting and category hold on average.
fn cell_mean(value: &Value) -> f64 {
    let k = value["counts"].as_array().map_or(1, Vec::len) as f64;
    f(&value["n"]).unwrap_or(0.0) / (k * f(&value["patterns"]).unwrap_or(1.0))
}

/// Whether the settings hold too few observations for the Pearson and deviance tests.
pub fn sparse(value: &Value) -> bool {
    cell_mean(value) < ENOUGH
}

/// How the chances follow from the coefficients.
pub fn equation_reading(meta: &Value) -> Value {
    if meta["ordinal"].as_bool() != Some(true) {
        let reference = meta["reference"].as_u64().unwrap_or(0) as usize;
        return m("catLinkNominal", &[("reference", meta["categories"][reference].clone())]);
    }
    let key = match meta["link"].as_str() {
        Some("normit") => "catLinkNormit",
        Some("gompit") => "catLinkGompit",
        _ => "catLinkLogit",
    };
    m(key, &[("response", meta["response"].clone()), ("category", meta["categories"][0].clone())])
}

/// A chance in whole numbers: "59%", "over 99%", and below 1%, "35 in ten thousand".
fn percent(chance: f64) -> Value {
    if chance < 0.0001 {
        p("plainCatTiny")
    } else if chance < 0.0095 {
        m("plainCatRare", &[("value", num("count", js::round(10_000.0 * chance)))])
    } else if chance > 0.995 {
        p("plainCatSure")
    } else {
        m("plainCatPercent", &[("value", num("count", js::round(100.0 * chance)))])
    }
}

fn plain_term(names: &[String], term: &[usize]) -> Value {
    let name = |f: usize| json!(names.get(f).cloned().unwrap_or_default());
    match term {
        [a] => name(*a),
        [a, b] if a == b => m("plainFitBend", &[("name", name(*a))]),
        [a, b] => m("plainFitTogether", &[("a", name(*a)), ("b", name(*b))]),
        _ => json!(""),
    }
}

/// How each category's chance moves between two settings: every category, or the few that move most.
fn moves(categories: &[Value], from: &Value, to: &Value) -> Option<Value> {
    let ends: Vec<(usize, f64, f64)> = (0..categories.len()).filter_map(|c| Some((c, f(&from[c])?, f(&to[c])?))).collect();
    let mut told = ends.clone();
    if told.len() > MOST_CATEGORIES {
        told.sort_by(|a, b| (b.2 - b.1).abs().total_cmp(&(a.2 - a.1).abs()));
        told.truncate(MOST_CATEGORIES);
        told.sort_by_key(|end| end.0);
    }
    (ends.len() == categories.len()).then(|| {
        list(
            told.into_iter()
                .map(|(c, a, b)| m("plainCatFromTo", &[("category", categories[c].clone()), ("a", percent(a)), ("b", percent(b))]))
                .collect(),
        )
    })
}

/// Ordinal logistic regression or Nominal logistic regression.
pub fn category_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let ordinal = meta["ordinal"].as_bool() == Some(true);
    let link = meta["link"].as_str().unwrap_or("logit");
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let categories: Vec<Value> = meta["categories"].as_array().cloned().unwrap_or_default();
    let reference = meta["reference"].as_u64().map(|r| r as usize);
    let named = |c: usize| categories.get(c).cloned().unwrap_or_default();
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_tests: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    // The coefficients by logit: one set for the ordinal model.
    let logits: Vec<(Option<usize>, Vec<Value>)> = if ordinal {
        vec![(None, value["coefficients"].as_array().cloned().unwrap_or_default())]
    } else {
        value["logits"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|logit| (logit["category"].as_u64().map(|c| c as usize), logit["coefficients"].as_array().cloned().unwrap_or_default()))
            .collect()
    };
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let whole = |key: &str| num("count", f(&value[key]).unwrap_or(f64::NAN));
    let k = categories.len();
    let model = meta["model"].as_str().unwrap_or("linear");
    let regression = &value["regression"];
    let model_p = f(&regression["lrP"]);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the model.
    let predictors: Vec<Value> = names.iter().map(|name| json!(name)).collect();
    let mut opening = vec![if ordinal {
        m(
            "plainCatAskOrdinal",
            &[
                ("response", response.clone()),
                ("first", named(0)),
                ("last", named(k.saturating_sub(1))),
                ("predictors", list(predictors)),
                ("n", whole("n")),
            ],
        )
    } else {
        m("plainCatAskNominal", &[("response", response.clone()), ("predictors", list(predictors)), ("n", whole("n")), ("k", count(k))])
    }];
    opening.push(p("plainCatFitted"));
    if ordinal {
        opening.push(p("plainCatFittedOrdinal"));
    }
    if names.len() > 1 && model == "interactions" {
        opening.push(p("plainFitAskInteractions"));
    } else if model == "quadratic" && continuous > 0 {
        opening.push(p("plainFitAskQuadratic"));
    }
    plain.push(join(opening));

    // How sure the link is.
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(model_p) = model_p {
        plain.push(join(vec![
            m("plainGlmHowSure", &[("what", response.clone()), ("p", p_value(model_p)), ("chance", chance(model_p))]),
            m(if real { "plainFitReal" } else { "plainFitNotReal" }, &[("cutoff", cutoff(ALPHA)), ("response", response.clone())]),
        ]));
    }

    // Which settings matter, and how the chances move with them.
    let tested: Vec<(usize, f64)> = term_tests.iter().enumerate().filter_map(|(t, test)| Some((t, term_p(test)?))).collect();
    let (shown, rest): (Vec<_>, Vec<_>) = tested.into_iter().partition(|(_, p_value)| *p_value < ALPHA);
    if real && terms.len() > 1 {
        let told = |some: &[(usize, f64)]| list(some.iter().map(|(t, _)| plain_term(&names, &terms[*t])).collect());
        plain.push(if shown.is_empty() {
            p("plainFitMatterNone")
        } else {
            let mut said = vec![m("plainFitMatter", &[("list", told(&shown))])];
            if !rest.is_empty() {
                said.push(m("plainFitMatterRest", &[("list", told(&rest))]));
            }
            join(said)
        });
    }
    let profiles: Vec<Value> = value["profiles"].as_array().cloned().unwrap_or_default();
    let (mut moved, mut steps) = (Vec::new(), Vec::new());
    if real {
        for &(t, _) in &shown {
            let [factor] = terms[t][..] else { continue };
            // Each logit's coefficients of this term.
            let own: Vec<(Option<usize>, Vec<&Value>)> = logits
                .iter()
                .map(|(category, list)| {
                    (
                        *category,
                        list.iter().filter(|c| c["term"].as_u64() == Some(t as u64) && c["aliased"].as_bool() != Some(true)).collect(),
                    )
                })
                .collect();
            let Some(profile) = profiles.iter().find(|profile| profile["predictor"].as_u64() == Some(factor as u64)) else { continue };
            let at = |i: usize| &profile["chances"][i];
            if factor < continuous {
                let xs = indices_len(&profile["xs"]);
                let (low, high) = (f(&profile["xs"][0]).unwrap_or(f64::NAN), f(&profile["xs"][xs.saturating_sub(1)]).unwrap_or(f64::NAN));
                if let Some(list) = moves(&categories, at(0), at(xs.saturating_sub(1))) {
                    moved.push(m(
                        "plainCatShift",
                        &[("predictor", json!(names[factor])), ("low", sig(low)), ("high", sig(high)), ("list", list)],
                    ));
                }
                // A step the predictor's own range holds: the power of ten at most its width.
                let alone = terms.iter().filter(|term| term.contains(&factor)).count() == 1;
                let width = high - low;
                if alone && link == "logit" && width.is_finite() && width > 0.0 {
                    let step = 10f64.powi(width.log10().floor() as i32);
                    for (category, list) in &own {
                        let Some(ratio) = list.first().and_then(|c| f(&c["coef"])).map(|b| (b * step).exp()) else { continue };
                        if !ratio.is_finite() || ratio == 0.0 {
                            continue;
                        }
                        let mut values = vec![("step", sig(step)), ("predictor", json!(names[factor])), ("ratio", num("sig4", ratio))];
                        steps.push(match category {
                            None => m("detailsCatStepOrdinal", &values),
                            Some(c) => {
                                values.extend([("category", named(*c)), ("reference", named(reference.unwrap_or(0)))]);
                                m("detailsCatStepNominal", &values)
                            }
                        });
                    }
                }
            } else {
                let factor_meta = &factors[factor - continuous];
                for level in 1..factor_meta["levels"].as_array().map_or(0, Vec::len).min(1 + MOST_LEVELS) {
                    // A level is told from the first only by its own tests, one for each logit.
                    let told = own.iter().any(|(_, list)| {
                        list.iter()
                            .find(|c| c["levels"][0].as_u64() == Some(level as u64))
                            .and_then(|c| f(&c["p"]))
                            .is_some_and(|p_value| p_value < ALPHA / own.len() as f64)
                    });
                    let ends = [("level", factor_meta["levels"][level].clone()), ("reference", factor_meta["levels"][0].clone())];
                    if !told {
                        moved.push(m("plainFitLevelSame", &ends));
                    } else if let Some(list) = moves(&categories, at(0), at(level)) {
                        moved.push(m("plainCatLevel", &[&ends[..], &[("factor", factor_meta["name"].clone()), ("list", list)]].concat()));
                    }
                }
            }
        }
    }
    if !moved.is_empty() {
        if names.len() > 1 {
            moved.push(p("plainCatHeld"));
        }
        plain.push(join(moved));
    }
    // How well it fits.
    let goodness = &value["goodness"];
    if !sparse(value)
        && let Some(dev_p) = f(&goodness["deviance"]["p"])
    {
        plain.push(m(if dev_p < ALPHA { "plainCatStrayShown" } else { "plainCatStrayNone" }, &[("p", p_value(dev_p))]));
    }
    if real && let Some(slide_p) = f(&value["proportional"]["p"]) {
        plain.push(m(if slide_p < ALPHA { "plainCatSlideShown" } else { "plainCatSlideNone" }, &[("p", p_value(slide_p))]));
    }
    let association = &value["association"];
    let pairs = |key: &str| f(&association[key]).unwrap_or(f64::NAN);
    let every = pairs("concordant") + pairs("discordant") + pairs("ties");
    if real && every > 0.0 {
        plain.push(m("plainCatPairs", &[("right", percent(pairs("concordant") / every)), ("wrong", percent(pairs("discordant") / every))]));
    }
    let aliased: Vec<Value> = logits
        .first()
        .map(|(_, list)| list.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect())
        .unwrap_or_default();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    // The predictions at the rows with no response.
    let predictions: Vec<Value> = value["predictions"].as_array().cloned().unwrap_or_default();
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    for (i, at) in predictions.iter().enumerate().take(MOST_ROWS) {
        let chances: Vec<f64> = at["chances"].as_array().into_iter().flatten().filter_map(|c| f(&c["fit"])).collect();
        if chances.len() != k {
            continue;
        }
        // The likeliest categories first.
        let mut order: Vec<usize> = (0..k).collect();
        order.sort_by(|&a, &b| chances[b].total_cmp(&chances[a]));
        let told = order
            .iter()
            .take(MOST_CATEGORIES)
            .map(|&c| m("plainCatPredictItem", &[("category", named(c)), ("chance", percent(chances[c]))]))
            .collect();
        let mut said = vec![m(
            "plainCatPredict",
            &[
                ("row", num("count", f(&at["row"]).unwrap_or(f64::NAN))),
                ("response", response.clone()),
                ("settings", settings_of(meta, i)),
                ("list", list(told)),
            ],
        )];
        let best = &at["chances"][order[0]];
        if let (Some(low), Some(high)) = (f(&best["lower"]), f(&best["upper"])) {
            said.push(m(
                "plainCatPredictRange",
                &[("category", named(order[0])), ("low", percent(low)), ("high", percent(high)), ("share", share(level))],
            ));
        }
        if at["beyond"].as_bool() == Some(true) {
            said.push(p("plainFitPredictBeyond"));
        }
        plain.push(join(said));
    }
    if predictions.len() > MOST_ROWS {
        plain.push(m("plainFitPredictMore", &[("count", count(predictions.len() - MOST_ROWS))]));
    }
    plain.push(p(if real { "plainCatNextReal" } else { "plainFitNextNone" }));

    // The details.
    let mut shared = vec![
        ("k", count(k)),
        ("cuts", count(k.saturating_sub(1))),
        ("n", whole("n")),
        ("patterns", whole("patterns")),
        ("p", whole("rank")),
    ];
    details.push(if ordinal {
        shared.push((
            "equation",
            p(match link {
                "normit" => "detailsCatNormit",
                "gompit" => "detailsCatGompit",
                _ => "detailsCatLogit",
            }),
        ));
        m("detailsCatOrdinal", &shared)
    } else {
        shared.push(("reference", named(reference.unwrap_or(0))));
        m("detailsCatNominal", &shared)
    });
    if !factors.is_empty() {
        let references = factors
            .iter()
            .map(|factor| m("detailsFitReference", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]))
            .collect();
        details.push(m("detailsFitCoding", &[("references", list(references))]));
    }
    if let (Some(ll), Some(ll0), Some(r2), Some(aic), Some(bic)) =
        (f(&value["logLikelihood"]), f(&value["nullLogLikelihood"]), f(&value["rSquared"]), f(&value["aic"]), f(&value["bic"]))
    {
        details.push(m(
            "detailsCatLikelihood",
            &[
                ("ll", sig(ll)),
                ("ll0", sig(ll0)),
                ("r2", num("fixed2", 100.0 * r2)),
                ("aic", num("fixed2", aic)),
                ("bic", num("fixed2", bic)),
            ],
        ));
    }
    if let (Some(lr), Some(lr_p)) = (f(&regression["lr"]), model_p) {
        details.push(m(
            "detailsCatTests",
            &[
                ("lr", num("fixed2", lr)),
                ("d", num("count", f(&regression["df"]).unwrap_or(f64::NAN))),
                ("p", p_shown(lr_p)),
                ("wald", num("fixed2", f(&regression["wald"]).unwrap_or(f64::NAN))),
                ("pw", p_shown(f(&regression["waldP"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    details.push(p(if ordinal { "detailsCatSe" } else { "detailsCatSeNominal" }));
    let (pearson, deviance) = (&goodness["pearson"], &goodness["deviance"]);
    details.push(
        if let (Some(chi), Some(d), Some(pp), Some(pd)) = (f(&pearson["chi"]), f(&deviance["chi"]), f(&pearson["p"]), f(&deviance["p"])) {
            m(
                "detailsCatGoodness",
                &[
                    ("patterns", whole("patterns")),
                    ("k", count(k)),
                    ("chi", num("fixed2", chi)),
                    ("d", num("fixed2", d)),
                    ("df", num("count", f(&deviance["df"]).unwrap_or(f64::NAN))),
                    ("pp", p_shown(pp)),
                    ("pd", p_shown(pd)),
                    ("mean", num("sig3", cell_mean(value))),
                ],
            )
        } else {
            m("detailsCatGoodnessNone", &[("patterns", whole("patterns")), ("k", count(k))])
        },
    );
    let proportional = &value["proportional"];
    if let (Some(chi), Some(slide_p)) = (f(&proportional["chi"]), f(&proportional["p"])) {
        details.push(m(
            "detailsCatProportional",
            &[("chi", num("fixed2", chi)), ("df", num("count", f(&proportional["df"]).unwrap_or(f64::NAN))), ("p", p_shown(slide_p))],
        ));
    }
    if every > 0.0 {
        details.push(m(
            "detailsCatPairs",
            &[
                ("pairs", num("count", every)),
                ("nc", num("count", pairs("concordant"))),
                ("nd", num("count", pairs("discordant"))),
                ("nt", num("count", pairs("ties"))),
                ("somers", num("fixed4", pairs("somersD"))),
                ("gamma", num("fixed4", pairs("gamma"))),
                ("tau", num("fixed4", pairs("tauA"))),
            ],
        ));
    }
    let ratios = !value["ratios"].as_array().is_none_or(Vec::is_empty)
        || value["logits"].as_array().into_iter().flatten().any(|logit| !logit["ratios"].as_array().is_none_or(Vec::is_empty));
    if ratios {
        details.push(m("detailsCatRatios", &[("level", num("number", f(&meta["level"]).unwrap_or(95.0)))]));
    }
    if !steps.is_empty() {
        details.push(join(steps));
    }
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if !predictions.is_empty() {
        details.push(m("detailsCatPredict", &[("count", count(predictions.len())), ("level", num("number", 100.0 * level))]));
    }
    details.push(p("detailsCatNumerics"));
    details.push(p(if ordinal { "detailsCatSourcesOrdinal" } else { "detailsCatSourcesNominal" }));
    (plain, details)
}

fn indices_len(value: &Value) -> usize {
    value.as_array().map_or(0, Vec::len)
}
