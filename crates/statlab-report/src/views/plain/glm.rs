//! In plain words and The details for Binary logistic regression and Poisson regression (P6e),
//! with the words of their tables, readings and glossary beyond Fit regression model's.

use serde_json::{Value, json};

use super::fit_regression::settings_of;
use super::{chance, cutoff, join, list, m, num, p, p_value, share};
use crate::scripts::fit_regression::{coefficient_name, predictor_names};

/// The level the model's and the terms' tests are read at.
pub const ALPHA: f64 = 0.05;

/// A term's p-value: its likelihood-ratio test's, or its Wald test's when the model without it
/// could not be fitted.
fn term_p(test: &Value) -> Option<f64> {
    f(&test["lrP"]).or_else(|| f(&test["waldP"]))
}

/// The most unusual patterns In plain words names, and the most levels it compares one by one.
const MOST_ROWS: usize = 8;
const MOST_LEVELS: usize = 4;

words! {
    plainGlmPredictChance: "Row {row} has no {response}, so StatLab works out {what} from that row's settings ({settings}): {fit}.", "La fila {row} no tiene {response}, así que StatLab calcula {what} a partir de los valores de esa fila ({settings}): {fit}.";
    plainGlmPredictCount: "Row {row} has no {response}, so StatLab works out the average count to expect there from that row's settings ({settings}): {fit}.", "La fila {row} no tiene {response}, así que StatLab calcula el conteo promedio que se espera ahí a partir de los valores de esa fila ({settings}): {fit}.";
    plainGlmPredictRange: "The true value there likely lies between {low} and {high}; ranges worked out this way hold the true value in {share} studies like this one.", "El valor verdadero ahí probablemente está entre {low} y {high}; los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    detailsGlmPredict: "Predictions at the {count} rows with every predictor but no response: the linear predictor η₀ = x₀ᵀb (plus the log of the exposure for counts), SE(η₀) = √(x₀ᵀ(XᵀWX)⁻¹x₀), the fit g⁻¹(η₀) with its standard error |dμ/dη|·SE(η₀) by the delta method, and the {level}% interval g⁻¹(η₀ ± z·SE(η₀)), z the 1 − α/2 point of the standard normal, so it stays within the mean's range. A row is marked beyond the data when x₀ᵀ(XᵀX)⁻¹x₀ is above every pattern's xᵢᵀ(XᵀX)⁻¹xᵢ.", "Predicciones en las {count} filas con todos los predictores pero sin respuesta: el predictor lineal η₀ = x₀ᵀb (más el logaritmo de la exposición para conteos), EE(η₀) = √(x₀ᵀ(XᵀWX)⁻¹x₀), el ajuste g⁻¹(η₀) con su error estándar |dμ/dη|·EE(η₀) por el método delta, y el intervalo del {level}% g⁻¹(η₀ ± z·EE(η₀)), z el punto 1 − α/2 de la normal estándar, así que queda dentro del rango de la media. Una fila se marca fuera de los datos cuando x₀ᵀ(XᵀX)⁻¹x₀ es mayor que el xᵢᵀ(XᵀX)⁻¹xᵢ de cada patrón.";
    // Tables.
    glmResponseCaption: "Response information: {name}", "Información de la respuesta: {name}";
    glmValue: "Value", "Valor";
    glmCount: "Count", "Conteo";
    glmEventRow: "{value} (event)", "{value} (evento)";
    glmOtherRow: "Other value", "Otro valor";
    glmEventsRow: "Events", "Eventos";
    glmNoneventsRow: "Nonevents", "No eventos";
    glmZ: "Z-value", "Valor Z";
    glmOddsCaption: "Odds ratios", "Razones de probabilidades";
    glmRateCaption: "Rate ratios", "Razones de tasas";
    glmComparison: "Comparison", "Comparación";
    glmOddsRatio: "Odds ratio", "Razón de probabilidades";
    glmRateRatio: "Rate ratio", "Razón de tasas";
    glmLower: "Lower {level}%", "Inferior {level}%";
    glmUpper: "Upper {level}%", "Superior {level}%";
    glmPerUnit: "{name} (per {unit})", "{name} (por {unit})";
    glmLevelPair: "{name}: {a} vs {b}", "{name}: {a} vs {b}";
    glmDevRsq: "Deviance R-sq (%)", "R-cuad. de devianza (%)";
    glmDevRsqAdj: "Deviance R-sq(adj) (%)", "R-cuad. de devianza (ajust.) (%)";
    glmAic: "AIC", "AIC";
    glmAuc: "Area under ROC curve", "Área bajo la curva ROC";
    glmDevianceCaption: "Deviance table", "Tabla de devianza";
    glmWald: "Wald chi-square", "Chi-cuadrada de Wald";
    glmLr: "LR chi-square (adj. deviance)", "Chi-cuadrada RV (devianza ajust.)";
    glmGoodnessCaption: "Goodness-of-fit tests", "Pruebas de bondad de ajuste";
    glmTest: "Test", "Prueba";
    glmChi: "Chi-square", "Chi-cuadrada";
    glmDevianceTest: "Deviance", "Devianza";
    glmPearsonTest: "Pearson", "Pearson";
    glmHosmerTest: "Hosmer-Lemeshow", "Hosmer-Lemeshow";
    glmEvents: "Events", "Eventos";
    glmTrials: "Trials", "Ensayos";
    glmCountColumn: "Count", "Conteo";
    glmFitChance: "Fitted probability", "Probabilidad ajustada";

    // Readings.
    glmEventIs: "Event: {response} = {event}.", "Evento: {response} = {event}.";
    glmLinkLogit: "P(event) = exp(Y′)/(1 + exp(Y′)), with", "P(evento) = exp(Y′)/(1 + exp(Y′)), con";
    glmLinkNormit: "P(event) = Φ(Y′), the standard normal distribution function, with", "P(evento) = Φ(Y′), la función de distribución normal estándar, con";
    glmLinkGompit: "P(event) = 1 − exp(−exp(Y′)), with", "P(evento) = 1 − exp(−exp(Y′)), con";
    glmLinkLog: "Expected {response} = exp(Y′), with", "{response} esperado = exp(Y′), con";
    glmLinkLogExposure: "Expected {response} = {exposure}·exp(Y′), with", "{response} esperado = {exposure}·exp(Y′), con";
    glmModelShown: "The regression's likelihood-ratio p-value is {p}, below 0.05: the predictors explain the response better than the constant alone.", "El valor p de razón de verosimilitud de la regresión es {p}, menor que 0.05: los predictores explican la respuesta mejor que la constante sola.";
    glmModelNone: "The regression's likelihood-ratio p-value is {p}, not below 0.05: no evidence that the predictors explain the response better than the constant alone.", "El valor p de razón de verosimilitud de la regresión es {p}, no menor que 0.05: no hay evidencia de que los predictores expliquen la respuesta mejor que la constante sola.";
    glmRsqReading: "Deviance R-sq = {rsq}%: the share of the constant-only model's deviance the predictors remove.", "R-cuad. de devianza = {rsq}%: la parte de la devianza del modelo con solo la constante que quitan los predictores.";
    glmFitShown: "The {test} goodness-of-fit p-value is {p}, below 0.05: the model does not describe the data well.", "El valor p de bondad de ajuste de {test} es {p}, menor que 0.05: el modelo no describe bien los datos.";
    glmFitNone: "The {test} goodness-of-fit p-value is {p}, not below 0.05: no sign that the model misses a pattern.", "El valor p de bondad de ajuste de {test} es {p}, no menor que 0.05: no hay señal de que al modelo se le escape un patrón.";

    // Glossary.
    glmDevianceTerm: "Deviance", "Devianza";
    glossaryGlmDeviance: "twice the gap in log-likelihood between a model and the saturated model that fits every observation exactly; it plays the part of the error sum of squares, and the drop in deviance when a term is added is its likelihood-ratio chi-square.", "el doble de la diferencia en log-verosimilitud entre un modelo y el modelo saturado que ajusta exactamente cada observación; hace el papel de la suma de cuadrados del error, y la caída de la devianza al agregar un término es su chi-cuadrada de razón de verosimilitud.";
    glmLinkTerm: "Link function", "Función de enlace";
    glossaryGlmLink: "the function of the mean that the model makes a straight-line combination of the predictors: the logit ln(π/(1 − π)), the normit Φ⁻¹(π) or the gompit ln(−ln(1 − π)) for a probability, the logarithm for a count's mean.", "la función de la media que el modelo hace una combinación lineal de los predictores: el logit ln(π/(1 − π)), el normit Φ⁻¹(π) o el gompit ln(−ln(1 − π)) para una probabilidad, el logaritmo para la media de un conteo.";
    glmResidTerm: "Deviance residual", "Residuo de devianza";
    glossaryGlmResid: "an observation's signed share of the deviance, ±√dᵢ, the sign of y − its fit; standardized by √(1 − hᵢ), values beyond ±2 are unusual.", "la parte con signo de la devianza de una observación, ±√dᵢ, con el signo de y − su ajuste; estandarizado por √(1 − hᵢ), los valores más allá de ±2 son poco comunes.";
    glmOddsTerm: "Odds ratio", "Razón de probabilidades";
    glossaryGlmOdds: "the odds of an event, π/(1 − π), at one setting divided by the odds at another; exp(b) for a step of one unit of a continuous predictor. 1 means no effect.", "las probabilidades a favor de un evento, π/(1 − π), en un valor divididas entre las de otro; exp(b) para un paso de una unidad de un predictor continuo. 1 significa sin efecto.";
    glmRateTerm: "Rate ratio", "Razón de tasas";
    glossaryGlmRate: "the expected count at one setting divided by the expected count at another, exp(b) for a step of one unit of a continuous predictor. 1 means no effect.", "el conteo esperado en un valor dividido entre el conteo esperado en otro, exp(b) para un paso de una unidad de un predictor continuo. 1 significa sin efecto.";
    glmHosmerTerm: "Hosmer-Lemeshow test", "Prueba de Hosmer-Lemeshow";
    glossaryGlmHosmer: "a goodness-of-fit test that sorts the observations by their fitted probability into about ten groups and compares the events seen in each with the events the model expects.", "una prueba de bondad de ajuste que ordena las observaciones por su probabilidad ajustada en unos diez grupos y compara los eventos vistos en cada uno con los que el modelo espera.";
    glmAucTerm: "Area under the ROC curve", "Área bajo la curva ROC";
    glossaryGlmAuc: "the chance that the model gives a random event a higher fitted probability than a random nonevent, ties counted half: 0.5 is no better than a coin, 1 a perfect sort.", "la probabilidad de que el modelo dé a un evento al azar una probabilidad ajustada mayor que a un no evento al azar, contando los empates como medio: 0.5 no es mejor que una moneda, 1 es una separación perfecta.";

    // In plain words.
    plainGlmWhatEvent: "the chance that {response} is {event}", "la probabilidad de que {response} sea {event}";
    plainGlmWhatTrials: "the chance of {response} among {trials}", "la probabilidad de {response} entre {trials}";
    plainGlmWhatCount: "the count {response}", "el conteo {response}";
    plainGlmAsk: "You asked how {what} depends on {predictors}, from {n} rows where every one of them was recorded.", "Preguntaste cómo depende {what} de {predictors}, a partir de {n} filas donde se registraron todos.";
    plainGlmCurveBinary: "StatLab fitted a curve that keeps every chance between 0 and 1, choosing it so that the outcomes seen are as likely as they can be.", "StatLab ajustó una curva que mantiene cada probabilidad entre 0 y 1, eligiéndola para que los resultados vistos sean lo más probables posible.";
    plainGlmCurveCount: "StatLab fitted a model in which each setting multiplies the expected count by a fixed amount, choosing it so that the counts seen are as likely as they can be.", "StatLab ajustó un modelo en el que cada valor multiplica el conteo esperado por una cantidad fija, eligiéndolo para que los conteos vistos sean lo más probables posible.";
    plainGlmAskExposure: "Each count is taken over its {exposure}, so a row watched twice as long is expected to count twice as many.", "Cada conteo se toma sobre su {exposure}, así que una fila observada el doble de tiempo debería contar el doble.";
    plainGlmExplainsBinary: "Together the settings close {rsq}% of the gap between the plainest guess, the same chance for every row, and a perfect fit.", "Juntos, los valores cierran el {rsq}% de la distancia entre la suposición más simple, la misma probabilidad para cada fila, y un ajuste perfecto.";
    plainGlmExplainsCount: "Together the settings close {rsq}% of the gap between the plainest guess, the same average count for every row, and a perfect fit.", "Juntos, los valores cierran el {rsq}% de la distancia entre la suposición más simple, el mismo conteo promedio para cada fila, y un ajuste perfecto.";
    plainGlmAuc: "Pick one try that ended in the event and one that did not: the model gives the first the higher chance {auc}% of the time, where 50% would be a coin toss and 100% a perfect sort.", "Toma un intento que terminó en el evento y uno que no: el modelo le da al primero la probabilidad más alta el {auc}% de las veces, donde 50% sería echar una moneda y 100% una separación perfecta.";
    plainGlmHowSure: "How sure is that? If none of these settings had anything to do with {what}, the chance of a pattern at least this strong from luck alone (the p-value) would be {p}: luck would give it {chance}.", "¿Qué tan seguro es eso? Si ninguno de estos valores tuviera que ver con {what}, la probabilidad de ver un patrón al menos así de fuerte solo por azar (el valor p) sería {p}: el azar lo daría {chance}.";
    plainGlmOddsUp: "Each step of {step} in {predictor} multiplies the odds of the event, its chance against the chance of not, by {ratio}, the other settings held where they are.", "Cada paso de {step} en {predictor} multiplica las probabilidades a favor del evento, su probabilidad contra la de que no ocurra, por {ratio}, con los demás valores fijos donde están.";
    plainGlmOddsDown: "Each step of {step} in {predictor} shrinks the odds of the event, its chance against the chance of not, to {ratio} of what they were, the other settings held where they are.", "Cada paso de {step} en {predictor} reduce las probabilidades a favor del evento, su probabilidad contra la de que no ocurra, a {ratio} de lo que eran, con los demás valores fijos donde están.";
    plainGlmChanceUp: "A higher {predictor} goes with a higher chance of the event, the other settings held where they are.", "Un {predictor} más alto va con una probabilidad más alta del evento, con los demás valores fijos donde están.";
    plainGlmChanceDown: "A higher {predictor} goes with a lower chance of the event, the other settings held where they are.", "Un {predictor} más alto va con una probabilidad más baja del evento, con los demás valores fijos donde están.";
    plainGlmRateUp: "Each step of {step} in {predictor} multiplies the expected count by {ratio}, the other settings held where they are.", "Cada paso de {step} en {predictor} multiplica el conteo esperado por {ratio}, con los demás valores fijos donde están.";
    plainGlmRateDown: "Each step of {step} in {predictor} shrinks the expected count to {ratio} of what it was, the other settings held where they are.", "Cada paso de {step} en {predictor} reduce el conteo esperado a {ratio} de lo que era, con los demás valores fijos donde están.";
    plainGlmLevelOdds: "{level} has {ratio} times the odds of the event, its chance against the chance of not, that {reference} has, the other settings held where they are.", "{level} tiene {ratio} veces las probabilidades a favor del evento, su probabilidad contra la de que no ocurra, que tiene {reference}, con los demás valores fijos donde están.";
    plainGlmLevelRate: "{level} is expected to count {ratio} times as many as {reference}, the other settings held where they are.", "Se espera que {level} cuente {ratio} veces lo que cuenta {reference}, con los demás valores fijos donde están.";
    plainGlmLevelChanceUp: "{level} has a higher chance of the event than {reference}, the other settings held where they are.", "{level} tiene una probabilidad más alta del evento que {reference}, con los demás valores fijos donde están.";
    plainGlmLevelChanceDown: "{level} has a lower chance of the event than {reference}, the other settings held where they are.", "{level} tiene una probabilidad más baja del evento que {reference}, con los demás valores fijos donde están.";
    plainGlmGroupsShown: "Sorting the rows into groups by their fitted chance, the events seen in some groups stray from what the model expects more than luck easily explains: the chance of a gap this large from luck alone is {p}. The model may miss a bend, or a setting whose effect depends on another.", "Al ordenar las filas en grupos por su probabilidad ajustada, los eventos vistos en algunos grupos se apartan de lo que el modelo espera más de lo que el azar explica con facilidad: la probabilidad de una diferencia así de grande solo por azar es {p}. Puede que al modelo se le escape una curva, o un valor cuyo efecto depende de otro.";
    plainGlmGroupsNone: "Sorting the rows into groups by their fitted chance, the events seen in each group agree with what the model expects about as well as luck allows: the chance of a gap this large from luck alone is {p}, so there is no sign that it misses a pattern.", "Al ordenar las filas en grupos por su probabilidad ajustada, los eventos vistos en cada grupo concuerdan con lo que el modelo espera tan bien como el azar lo permite: la probabilidad de una diferencia así de grande solo por azar es {p}, así que no hay señal de que se le escape un patrón.";
    plainGlmStrayShown: "The counts stray from the model more than luck easily explains: the chance of a gap this large from luck alone is {p}. Either the model misses a setting, a bend, or a setting whose effect depends on another, or the counts swing more than pure chance would make them; check both. Until then, the chances of luck above and the ranges look surer than they are, since that extra swing is not counted in them.", "Los conteos se apartan del modelo más de lo que el azar explica con facilidad: la probabilidad de una diferencia así de grande solo por azar es {p}. O al modelo se le escapa un valor, una curva, o un valor cuyo efecto depende de otro, o los conteos varían más de lo que el puro azar haría; revisa las dos cosas. Mientras tanto, las probabilidades de azar de arriba y los rangos parecen más seguros de lo que son, porque esa variación extra no se cuenta en ellos.";
    plainGlmStrayNone: "The counts stay about as close to the model as luck allows: the chance of a gap this large from luck alone is {p}, so there is no sign that it misses a pattern.", "Los conteos quedan tan cerca del modelo como el azar lo permite: la probabilidad de una diferencia así de grande solo por azar es {p}, así que no hay señal de que se le escape un patrón.";
    plainGlmNextReal: "Next: look at the plots of the leftovers, each row's distance from the model, for a pattern; try leaving out the settings that make no clear difference and fitting again; and keep in mind that moving together is not proof that one causes the other, which a planned experiment can show.", "Siguiente paso: busca un patrón en las gráficas de lo que sobra, la distancia de cada fila al modelo; prueba quitar los valores que no hacen una diferencia clara y ajustar otra vez; y recuerda que moverse juntos no prueba que uno cause al otro, cosa que un experimento planeado puede mostrar.";

    // The details.
    detailsGlmModel: "Maximum likelihood fit of the {family} model {equation} by Fisher's scoring, from n = {n} rows in {k} covariate patterns (rows with the same value of every predictor), p = {p} coefficients with the constant.", "Ajuste por máxima verosimilitud del modelo {family} {equation} por el método de puntajes de Fisher, a partir de n = {n} filas en {k} patrones de covariables (filas con el mismo valor de cada predictor), p = {p} coeficientes con la constante.";
    detailsGlmBinomial: "binomial", "binomial";
    detailsGlmPoisson: "Poisson", "de Poisson";
    detailsGlmLogit: "ln(π/(1 − π)) = Xβ", "ln(π/(1 − π)) = Xβ";
    detailsGlmNormit: "Φ⁻¹(π) = Xβ", "Φ⁻¹(π) = Xβ";
    detailsGlmGompit: "ln(−ln(1 − π)) = Xβ", "ln(−ln(1 − π)) = Xβ";
    detailsGlmLog: "ln μ = Xβ", "ln μ = Xβ";
    detailsGlmLogExposure: "ln μ = ln({exposure}) + Xβ", "ln μ = ln({exposure}) + Xβ";
    detailsGlmDeviance: "Deviance D = 2(ln L_saturated − ln L) = {d}, against D₀ = {d0} for the constant alone: deviance R² = 1 − D/D₀ = {r2}% and R²(adj) = 1 − (D + p − 1)/D₀ = {adj}% (0 when negative).", "Devianza D = 2(ln L_saturado − ln L) = {d}, contra D₀ = {d0} para la constante sola: R² de devianza = 1 − D/D₀ = {r2}% y R²(ajust.) = 1 − (D + p − 1)/D₀ = {adj}% (0 si es negativa).";
    detailsGlmCriteria: "ln L = {ll}, with the binomial coefficients (ln yᵢ! for counts): AIC = −2 ln L + 2p = {aic}, AICc = AIC + 2p(p + 1)/(n − p − 1) = {aicc} and BIC = −2 ln L + p ln n = {bic}; between models of the same response, smaller is better.", "ln L = {ll}, con los coeficientes binomiales (ln yᵢ! para conteos): AIC = −2 ln L + 2p = {aic}, AICc = AIC + 2p(p + 1)/(n − p − 1) = {aicc} y BIC = −2 ln L + p ln n = {bic}; entre modelos de la misma respuesta, menor es mejor.";
    detailsGlmCriteriaNoAicc: "ln L = {ll}, with the binomial coefficients (ln yᵢ! for counts): AIC = −2 ln L + 2p = {aic} and BIC = −2 ln L + p ln n = {bic}; AICc needs n − p − 1 > 0.", "ln L = {ll}, con los coeficientes binomiales (ln yᵢ! para conteos): AIC = −2 ln L + 2p = {aic} y BIC = −2 ln L + p ln n = {bic}; AICc necesita n − p − 1 > 0.";
    detailsGlmTests: "The regression's likelihood-ratio χ² = D₀ − D = {lr} on {d} degrees of freedom, p = {p}; Wald's χ² = b′V⁻¹b = {wald}, p = {pw}. Each term's likelihood-ratio χ² is the rise in D when its columns are dropped and the model refitted, and its Wald χ² is b′V⁻¹b over its coefficients; each coefficient's z = b/SE(b), SE(b) = √[(XᵀWX)⁻¹]ⱼⱼ at the fit.", "La χ² de razón de verosimilitud de la regresión = D₀ − D = {lr} con {d} grados de libertad, p = {p}; la χ² de Wald = b′V⁻¹b = {wald}, p = {pw}. La χ² de razón de verosimilitud de cada término es el aumento de D al quitar sus columnas y reajustar el modelo, y su χ² de Wald es b′V⁻¹b sobre sus coeficientes; la z de cada coeficiente = b/EE(b), EE(b) = √[(XᵀWX)⁻¹]ⱼⱼ en el ajuste.";
    detailsGlmTestsOne: "The regression's likelihood-ratio χ² = D₀ − D = {lr} on 1 degree of freedom, p = {p}; Wald's χ² = b′V⁻¹b = {wald}, p = {pw}. Each term's likelihood-ratio χ² is the rise in D when its columns are dropped and the model refitted, and its Wald χ² is b′V⁻¹b over its coefficients; each coefficient's z = b/SE(b), SE(b) = √[(XᵀWX)⁻¹]ⱼⱼ at the fit.", "La χ² de razón de verosimilitud de la regresión = D₀ − D = {lr} con 1 grado de libertad, p = {p}; la χ² de Wald = b′V⁻¹b = {wald}, p = {pw}. La χ² de razón de verosimilitud de cada término es el aumento de D al quitar sus columnas y reajustar el modelo, y su χ² de Wald es b′V⁻¹b sobre sus coeficientes; la z de cada coeficiente = b/EE(b), EE(b) = √[(XᵀWX)⁻¹]ⱼⱼ en el ajuste.";
    detailsGlmGoodness: "On the {k} patterns: deviance {d} and Pearson's χ² = Σ(yᵢ − ŷᵢ)²/V̂ᵢ = {chi}, each on k − p = {df} degrees of freedom (p = {pd} and {pp}); both need several trials or a fair count in each pattern to follow χ².", "Sobre los {k} patrones: devianza {d} y χ² de Pearson = Σ(yᵢ − ŷᵢ)²/V̂ᵢ = {chi}, cada una con k − p = {df} grados de libertad (p = {pd} y {pp}); ambas necesitan varios ensayos o un conteo razonable en cada patrón para seguir una χ².";
    detailsGlmHosmer: "Hosmer and Lemeshow's test: the patterns sorted by fitted probability into {g} groups of about a tenth of the trials each, χ² = Σ(Oₖ − Eₖ)²/(Eₖ(1 − Eₖ/mₖ)) = {chi} on g − 2 = {df} degrees of freedom, p = {p}.", "Prueba de Hosmer y Lemeshow: los patrones ordenados por probabilidad ajustada en {g} grupos de cerca de una décima de los ensayos cada uno, χ² = Σ(Oₖ − Eₖ)²/(Eₖ(1 − Eₖ/mₖ)) = {chi} con g − 2 = {df} grados de libertad, p = {p}.";
    detailsGlmAuc: "Area under the ROC curve: the share of event and nonevent pairs the fitted probabilities order correctly, ties counted half, {auc} ({pct}%).", "Área bajo la curva ROC: la parte de los pares de evento y no evento que las probabilidades ajustadas ordenan bien, contando los empates como medio, {auc} ({pct}%).";
    detailsGlmRatios: "{kind}: exp(b·u) for a step u of a continuous predictor in no other term, exp(bₐ − b_b) between two levels of a factor, each with the Wald interval exp(estimate ± z·SE) at {level}%.", "{kind}: exp(b·u) para un paso u de un predictor continuo que no está en otro término, exp(bₐ − b_b) entre dos niveles de un factor, cada una con el intervalo de Wald exp(estimación ± z·EE) al {level}%.";
    detailsGlmOddsKind: "Odds ratios", "Razones de probabilidades";
    detailsGlmRateKind: "Rate ratios", "Razones de tasas";
    detailsGlmStepOdds: "A step of Δx = {step} in {predictor} multiplies the odds by exp(b·Δx) = {ratio}.", "Un paso de Δx = {step} en {predictor} multiplica las probabilidades a favor por exp(b·Δx) = {ratio}.";
    detailsGlmStepRate: "A step of Δx = {step} in {predictor} multiplies the expected count by exp(b·Δx) = {ratio}.", "Un paso de Δx = {step} en {predictor} multiplica el conteo esperado por exp(b·Δx) = {ratio}.";
    detailsGlmUnusual: "A pattern is flagged R for a standardized deviance residual rᵢ/√(1 − hᵢ) beyond ±2 and X for a leverage hᵢ = wᵢxᵢᵀ(XᵀWX)⁻¹xᵢ above 3p/k = {cut}.", "Un patrón se marca R por un residuo de devianza estandarizado rᵢ/√(1 − hᵢ) más allá de ±2 y X por una influencia hᵢ = wᵢxᵢᵀ(XᵀWX)⁻¹xᵢ mayor que 3p/k = {cut}.";
    detailsGlmNumerics: "StatLab maximizes the likelihood by Fisher's scoring, each step a weighted least squares by Householder QR in double-double arithmetic, until no coefficient moves by more than 10⁻¹² of its standard error, and refuses data whose predictors separate the outcomes; it reproduces Bliss's beetles by the three links and the Challenger O-rings as Dobson and Barnett and Agresti print them. The method follows Agresti, Categorical Data Analysis (3rd ed., 2013), and Hosmer, Lemeshow and Sturdivant, Applied Logistic Regression (3rd ed., 2013).", "StatLab maximiza la verosimilitud por el método de puntajes de Fisher, cada paso unos mínimos cuadrados ponderados por QR de Householder en aritmética doble-doble, hasta que ningún coeficiente se mueve más de 10⁻¹² de su error estándar, y rechaza datos cuyos predictores separan los resultados; reproduce los escarabajos de Bliss con los tres enlaces y las juntas tóricas del Challenger como los imprimen Dobson y Barnett y Agresti. El método sigue a Agresti, Categorical Data Analysis (3.ª ed., 2013), y a Hosmer, Lemeshow y Sturdivant, Applied Logistic Regression (3.ª ed., 2013).";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The link's equation as readings: how the chance or mean follows from Y′, then Y′ for each
/// combination of the categorical predictors' levels.
pub fn equation_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let first = match meta["link"].as_str() {
        Some("normit") => p("glmLinkNormit"),
        Some("gompit") => p("glmLinkGompit"),
        Some("log") => match meta["exposure"].as_str() {
            Some(exposure) => m("glmLinkLogExposure", &[("response", response), ("exposure", json!(exposure))]),
            None => m("glmLinkLog", &[("response", response)]),
        },
        _ => p("glmLinkLogit"),
    };
    let mut linear = meta.clone();
    linear["response"] = json!("Y′");
    let mut readings = vec![first];
    readings.extend(super::fit_regression::equations(&linear, value));
    readings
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

/// Binary logistic regression or Poisson regression.
pub fn glm_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let binary = meta["binary"].as_bool() == Some(true);
    let link = meta["link"].as_str().unwrap_or("logit");
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_tests: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let ratios: Vec<Value> = value["ratios"].as_array().cloned().unwrap_or_default();
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let k = value["patterns"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let model = meta["model"].as_str().unwrap_or("linear");
    let model_p = f(&value["regression"]["lrP"]);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the model.
    let what = if !binary {
        m("plainGlmWhatCount", &[("response", response.clone())])
    } else if let Some(event) = meta["event"].as_str() {
        m("plainGlmWhatEvent", &[("response", response.clone()), ("event", json!(event))])
    } else {
        m("plainGlmWhatTrials", &[("response", response.clone()), ("trials", json!(meta["trials"].as_str().unwrap_or_default()))])
    };
    let predictors: Vec<Value> = names.iter().map(|name| json!(name)).collect();
    let mut opening = vec![m("plainGlmAsk", &[("what", what.clone()), ("predictors", list(predictors)), ("n", count(n))])];
    if let Some(exposure) = meta["exposure"].as_str() {
        opening.push(m("plainGlmAskExposure", &[("exposure", json!(exposure))]));
    }
    opening.push(p(if binary { "plainGlmCurveBinary" } else { "plainGlmCurveCount" }));
    for factor in &factors {
        opening.push(m("plainFitAskGroups", &[("factor", factor["name"].clone()), ("reference", factor["levels"][0].clone())]));
    }
    if names.len() > 1 && model == "interactions" {
        opening.push(p("plainFitAskInteractions"));
    } else if model == "quadratic" && continuous > 0 {
        opening.push(p("plainFitAskQuadratic"));
    }
    plain.push(join(opening));

    // How well it fits, and how sure the link is.
    let mut fits = Vec::new();
    if let Some(r2) = f(&value["devianceRSquared"]) {
        fits.push(m(if binary { "plainGlmExplainsBinary" } else { "plainGlmExplainsCount" }, &[("rsq", num("fixed2", 100.0 * r2))]));
    }
    if let Some(auc) = f(&value["auc"]) {
        fits.push(m("plainGlmAuc", &[("auc", num("fixed2", 100.0 * auc))]));
    }
    if !fits.is_empty() {
        plain.push(join(fits));
    }
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(model_p) = model_p {
        plain.push(join(vec![
            m("plainGlmHowSure", &[("what", what.clone()), ("p", p_value(model_p)), ("chance", chance(model_p))]),
            m(if real { "plainFitReal" } else { "plainFitNotReal" }, &[("cutoff", cutoff(ALPHA)), ("response", what.clone())]),
        ]));
    }

    // Which settings matter, and which way.
    let tested: Vec<(usize, f64)> = term_tests.iter().enumerate().filter_map(|(t, test)| Some((t, term_p(test)?))).collect();
    if real && !tested.is_empty() {
        let (shown, rest): (Vec<_>, Vec<_>) = tested.iter().partition(|(_, p_value)| *p_value < ALPHA);
        let mut said = Vec::new();
        if shown.is_empty() {
            said.push(p("plainFitMatterNone"));
        } else {
            said.push(m("plainFitMatter", &[("list", list(shown.iter().map(|(t, _)| plain_term(&names, &terms[*t])).collect()))]));
            if !rest.is_empty() {
                said.push(m("plainFitMatterRest", &[("list", list(rest.iter().map(|(t, _)| plain_term(&names, &terms[*t])).collect()))]));
            }
        }
        plain.push(join(said));
    }
    let alone = |factor: usize| terms.iter().filter(|term| term.contains(&factor)).count() == 1;
    let mut steps = Vec::new();
    let mut directions = Vec::new();
    for (t, term) in terms.iter().enumerate() {
        let shown = term_tests.get(t).and_then(term_p).is_some_and(|p_value| p_value < ALPHA);
        let [factor] = term[..] else { continue };
        if !real || !shown || !alone(factor) {
            continue;
        }
        let own: Vec<&Value> =
            coefficients.iter().filter(|c| c["term"].as_u64() == Some(t as u64) && c["aliased"].as_bool() != Some(true)).collect();
        let predictor = json!(names[factor]);
        if factor < continuous {
            let Some(b) = own.first().and_then(|c| f(&c["coef"])) else { continue };
            if link == "normit" || link == "gompit" {
                directions.push(m(if b < 0.0 { "plainGlmChanceDown" } else { "plainGlmChanceUp" }, &[("predictor", predictor)]));
                continue;
            }
            // A step the predictor's own range holds: the power of ten at most its width.
            let (low, high) = meta["ranges"][factor].as_array().map_or((f64::NAN, f64::NAN), |r| {
                (r.first().and_then(Value::as_f64).unwrap_or(f64::NAN), r.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN))
            });
            let width = high - low;
            let step = if width.is_finite() && width > 0.0 { 10f64.powi(width.log10().floor() as i32) } else { 1.0 };
            let ratio = (b * step).exp();
            if !ratio.is_finite() || ratio == 0.0 {
                continue;
            }
            let key = match (binary, b < 0.0) {
                (true, false) => "plainGlmOddsUp",
                (true, true) => "plainGlmOddsDown",
                (false, false) => "plainGlmRateUp",
                (false, true) => "plainGlmRateDown",
            };
            let values = [("step", sig(step)), ("predictor", predictor), ("ratio", num("sig4", ratio))];
            directions.push(m(key, &values));
            steps.push(m(if binary { "detailsGlmStepOdds" } else { "detailsGlmStepRate" }, &values));
        } else {
            let factor_meta = &factors[factor - continuous];
            for c in own.iter().take(MOST_LEVELS) {
                let Some(level) = c["levels"].get(0).and_then(Value::as_u64) else { continue };
                let values = |ratio: Value| {
                    vec![
                        ("level", factor_meta["levels"][level as usize].clone()),
                        ("ratio", ratio),
                        ("reference", factor_meta["levels"][0].clone()),
                    ]
                };
                // A level is told from the first only by its own test, not by its factor's.
                if !f(&c["p"]).is_some_and(|p_value| p_value < ALPHA) {
                    directions.push(m(
                        "plainFitLevelSame",
                        &[("level", factor_meta["levels"][level as usize].clone()), ("reference", factor_meta["levels"][0].clone())],
                    ));
                    continue;
                }
                if link == "normit" || link == "gompit" {
                    let Some(b) = f(&c["coef"]) else { continue };
                    directions.push(m(if b < 0.0 { "plainGlmLevelChanceDown" } else { "plainGlmLevelChanceUp" }, &values(Value::Null)));
                    continue;
                }
                let ratio = ratios.iter().find(|r| {
                    r["predictor"].as_u64() == Some(factor as u64) && r["levelA"].as_u64() == Some(level) && r["levelB"].as_u64() == Some(0)
                });
                let Some(ratio) = ratio.and_then(|r| f(&r["ratio"])) else { continue };
                directions.push(m(if binary { "plainGlmLevelOdds" } else { "plainGlmLevelRate" }, &values(num("sig4", ratio))));
            }
        }
    }
    if !directions.is_empty() {
        plain.push(join(directions));
    }
    // The goodness of fit.
    let goodness = &value["goodness"];
    // One trial a row: Hosmer and Lemeshow's groups; trials or counts a row: the deviance test.
    let one_a_row = binary && meta["trials"].is_null();
    if one_a_row && let Some(hl_p) = f(&goodness["hosmerLemeshow"]["p"]) {
        plain.push(m(if hl_p < ALPHA { "plainGlmGroupsShown" } else { "plainGlmGroupsNone" }, &[("p", p_value(hl_p))]));
    } else if !one_a_row && let Some(dev_p) = f(&goodness["deviance"]["p"]) {
        plain.push(m(if dev_p < ALPHA { "plainGlmStrayShown" } else { "plainGlmStrayNone" }, &[("p", p_value(dev_p))]));
    }
    // What could not be worked out.
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    // The predictions at the rows with no response.
    let predictions: Vec<Value> = value["predictions"].as_array().cloned().unwrap_or_default();
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    for (i, at) in predictions.iter().enumerate().take(MOST_ROWS) {
        let (Some(fit), Some(low), Some(high)) = (f(&at["fit"]), f(&at["lower"]), f(&at["upper"])) else { continue };
        let mut settings = settings_of(meta, i);
        if let (Some(name), Some(exposure)) = (meta["exposure"].as_str(), f(&meta["predict"]["exposure"][i])) {
            settings = list(vec![settings, m("plainFitSetting", &[("name", json!(name)), ("value", sig(exposure))])]);
        }
        let row = num("count", f(&at["row"]).unwrap_or(f64::NAN));
        let mut said = vec![if binary {
            m(
                "plainGlmPredictChance",
                &[("row", row), ("response", response.clone()), ("what", what.clone()), ("settings", settings), ("fit", sig(fit))],
            )
        } else {
            m("plainGlmPredictCount", &[("row", row), ("response", response.clone()), ("settings", settings), ("fit", sig(fit))])
        }];
        said.push(m("plainGlmPredictRange", &[("low", sig(low)), ("high", sig(high)), ("share", share(level))]));
        if at["beyond"].as_bool() == Some(true) {
            said.push(p("plainFitPredictBeyond"));
        }
        plain.push(join(said));
    }
    if predictions.len() > MOST_ROWS {
        plain.push(m("plainFitPredictMore", &[("count", count(predictions.len() - MOST_ROWS))]));
    }
    // The unusual patterns.
    let unusual: Vec<Value> = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        let mut items = Vec::new();
        for key in ["plainFitRowAway", "plainFitRowEdge", "plainFitRowBoth"] {
            let rows: Vec<Value> = unusual
                .iter()
                .take(MOST_ROWS)
                .filter(|u| {
                    let (away, edge) = (u["largeResidual"].as_bool() == Some(true), u["unusualX"].as_bool() == Some(true));
                    key == match (away, edge) {
                        (true, true) => "plainFitRowBoth",
                        (true, false) => "plainFitRowAway",
                        _ => "plainFitRowEdge",
                    }
                })
                .map(|u| count(u["row"].as_u64().unwrap_or(0) as usize))
                .collect();
            let rows = match rows.len() {
                0 => continue,
                1 => m("plainRegRow", &[("row", rows[0].clone())]),
                _ => m("plainRegRows", &[("rows", list(rows))]),
            };
            items.push(m(key, &[("rows", rows)]));
        }
        if unusual.len() > MOST_ROWS {
            items.push(m("plainRegMore", &[("count", count(unusual.len() - MOST_ROWS))]));
        }
        plain.push(m("plainFitUnusual", &[("list", list(items))]));
    }
    plain.push(p(if real { "plainGlmNextReal" } else { "plainFitNextNone" }));

    // The details.
    let equation = match (link, meta["exposure"].as_str()) {
        ("normit", _) => p("detailsGlmNormit"),
        ("gompit", _) => p("detailsGlmGompit"),
        ("log", Some(exposure)) => m("detailsGlmLogExposure", &[("exposure", json!(exposure))]),
        ("log", None) => p("detailsGlmLog"),
        _ => p("detailsGlmLogit"),
    };
    let mut first = vec![m(
        "detailsGlmModel",
        &[
            ("family", p(if binary { "detailsGlmBinomial" } else { "detailsGlmPoisson" })),
            ("equation", equation),
            ("n", count(n)),
            ("k", count(k)),
            ("p", count(rank)),
        ],
    )];
    if let (Some(d), Some(d0)) = (f(&value["deviance"]), f(&value["nullDeviance"])) {
        first.push(m(
            "detailsGlmDeviance",
            &[
                ("d", sig(d)),
                ("d0", sig(d0)),
                ("r2", num("fixed2", 100.0 * f(&value["devianceRSquared"]).unwrap_or(f64::NAN))),
                ("adj", num("fixed2", 100.0 * f(&value["devianceRSquaredAdj"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    details.push(join(first));
    if !factors.is_empty() {
        let references = factors
            .iter()
            .map(|factor| m("detailsFitReference", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]))
            .collect();
        details.push(m("detailsFitCoding", &[("references", list(references))]));
    }
    if let (Some(ll), Some(aic), Some(bic)) = (f(&value["logLikelihood"]), f(&value["aic"]), f(&value["bic"])) {
        details.push(match f(&value["aicc"]) {
            Some(aicc) => m(
                "detailsGlmCriteria",
                &[("ll", sig(ll)), ("aic", num("fixed2", aic)), ("aicc", num("fixed2", aicc)), ("bic", num("fixed2", bic))],
            ),
            None => m("detailsGlmCriteriaNoAicc", &[("ll", sig(ll)), ("aic", num("fixed2", aic)), ("bic", num("fixed2", bic))]),
        });
    }
    let regression = &value["regression"];
    if let (Some(lr), Some(lr_p)) = (f(&regression["lr"]), model_p) {
        details.push(m(
            if regression["df"].as_u64() == Some(1) { "detailsGlmTestsOne" } else { "detailsGlmTests" },
            &[
                ("lr", num("fixed2", lr)),
                ("d", count(regression["df"].as_u64().unwrap_or(0) as usize)),
                ("p", super::p_shown(lr_p)),
                ("wald", num("fixed2", f(&regression["wald"]).unwrap_or(f64::NAN))),
                ("pw", super::p_shown(f(&regression["waldP"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    let deviance = &goodness["deviance"];
    let pearson = &goodness["pearson"];
    if let (Some(d), Some(chi)) = (f(&deviance["chi"]), f(&pearson["chi"])) {
        details.push(m(
            "detailsGlmGoodness",
            &[
                ("k", count(k)),
                ("d", num("fixed2", d)),
                ("chi", num("fixed2", chi)),
                ("df", count(deviance["df"].as_u64().unwrap_or(0) as usize)),
                ("pd", super::p_shown(f(&deviance["p"]).unwrap_or(f64::NAN))),
                ("pp", super::p_shown(f(&pearson["p"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    let hl = &goodness["hosmerLemeshow"];
    if let (Some(chi), Some(hl_p)) = (f(&hl["chi"]), f(&hl["p"])) {
        details.push(m(
            "detailsGlmHosmer",
            &[
                ("g", count(hl["groups"].as_array().map_or(0, Vec::len))),
                ("chi", num("fixed2", chi)),
                ("df", count(hl["df"].as_u64().unwrap_or(0) as usize)),
                ("p", super::p_shown(hl_p)),
            ],
        ));
    }
    if let Some(auc) = f(&value["auc"]) {
        details.push(m("detailsGlmAuc", &[("auc", num("fixed4", auc)), ("pct", num("fixed2", 100.0 * auc))]));
    }
    if !ratios.is_empty() {
        details.push(m(
            "detailsGlmRatios",
            &[
                ("kind", p(if binary { "detailsGlmOddsKind" } else { "detailsGlmRateKind" })),
                ("level", num("number", meta["level"].as_f64().unwrap_or(95.0))),
            ],
        ));
    }
    let largest = coefficients.iter().filter_map(|c| Some((f(&c["vif"])?, c))).max_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((vif, c)) = largest {
        details.push(m("detailsFitVif", &[("vif", num("fixed2", vif)), ("term", coefficient_name(meta, c))]));
    }
    if !steps.is_empty() {
        details.push(join(steps));
    }
    if k > 0 {
        details.push(m("detailsGlmUnusual", &[("cut", num("fixed4", (3.0 * rank as f64 / k as f64).min(0.99)))]));
    }
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if !predictions.is_empty() {
        details.push(m("detailsGlmPredict", &[("count", count(predictions.len())), ("level", num("number", 100.0 * level))]));
    }
    details.push(p("detailsGlmNumerics"));
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Odds and rate ratios of a group against the first are told only where the group's own test
    /// shows them (M4 review 8).
    #[test]
    fn each_level_is_told_by_its_own_test() {
        let meta = json!({
            "family": "poisson", "response": "Defects", "continuous": [], "categorical": [{"name": "Line", "levels": ["A", "B", "C"]}],
            "terms": [[0]], "model": "linear",
        });
        let value = json!({
            "n": 30, "rank": 3, "regression": {"lr": 20.0, "lrP": 0.0001}, "terms": [{"lr": 20.0, "lrP": 0.0001}],
            "coefficients": [
                {"term": null, "levels": [], "coef": 1.0, "p": 0.0},
                {"term": 0, "levels": [1], "coef": 0.9, "p": 0.0002},
                {"term": 0, "levels": [2], "coef": -0.155, "p": 0.6},
            ],
            "ratios": [
                {"predictor": 0, "levelA": 1, "levelB": 0, "ratio": 2.46, "lower": 1.5, "upper": 4.0},
                {"predictor": 0, "levelA": 2, "levelB": 0, "ratio": 0.856, "lower": 0.5, "upper": 1.4},
            ],
        });
        let text = serde_json::to_string(&glm_story(&meta, &value).0).unwrap();
        assert!(text.contains("plainGlmLevelRate") && text.contains("plainFitLevelSame"), "{text}");
        assert_eq!(text.matches("plainGlmLevelRate").count(), 1, "{text}");
        // A saved result refuses a message with an empty value.
        assert!(!text.contains("null"), "{text}");
    }
}
