//! Cox regression's words (P11): its tables, graphs and readings, In plain words and The details.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p, p_shown, p_value, share};
use super::{fit_regression::settings_of, regression::ALPHA};
use crate::scripts::fit_regression::{coefficient_name, predictor_names};

/// The most rows, levels and predictions In plain words names one by one.
const MOST_NAMED: usize = 5;

/// Failures for each coefficient below which the relative risks are rough (Peduzzi and others, 1995).
const FEW_FAILURES: f64 = 10.0;

words! {
    // The tables.
    coxUnitsCaption: "Units followed: {name}", "Unidades observadas: {name}";
    coxRows: "Rows", "Filas";
    coxFailed: "Failed", "Fallaron";
    coxRunning: "Still running (censored)", "Seguían funcionando (censuradas)";
    coxRunningShare: "Still running %", "% que seguía funcionando";
    coxRobustSe: "Robust SE Coef", "EE robusto del coef.";
    coxRatioCaption: "Relative risks", "Riesgos relativos";
    coxRatio: "Relative risk", "Riesgo relativo";
    coxLogL: "Log-likelihood", "Log-verosimilitud";
    coxNullLogL: "Without predictors", "Sin predictores";
    coxRsq: "R-sq (generalized)", "R-cuad. (generalizado)";
    coxConcordance: "Concordance", "Concordancia";
    coxTestsCaption: "Tests of the model and its terms", "Pruebas del modelo y de sus términos";
    coxLr: "LR chi-square", "Chi-cuadrada RV";
    coxScore: "Score chi-square", "Chi-cuadrada de puntaje";
    coxRobustScore: "Robust score chi-square", "Chi-cuadrada de puntaje robusta";
    coxProportionalCaption: "Test of proportional hazards", "Prueba de riesgos proporcionales";
    coxOverall: "Overall", "Global";
    coxSurvivalCaption: "Survival at the reference setting", "Supervivencia en los valores de referencia";
    coxAtRisk: "At risk", "En riesgo";
    coxHazard: "Cumulative hazard", "Riesgo acumulado";
    coxSurvival: "Survival", "Supervivencia";
    coxPredictCaption: "Relative risk at the new settings", "Riesgo relativo en los valores nuevos";
    coxHalf: "Median life", "Vida mediana";
    coxSurvivalAt: "Survival at {time}", "Supervivencia en {time}";
    coxEnd: "Ended", "Terminó";
    coxEndFailed: "failed", "falló";
    coxEndRunning: "running", "funcionaba";
    coxExpected: "Expected failures", "Fallas esperadas";
    // The graphs.
    coxSurvivalTitle: "Survival at the reference setting", "Supervivencia en los valores de referencia";
    coxSurvivalLevels: "Survival by {name}, the other predictors at the reference setting", "Supervivencia por {name}, con los demás predictores en sus valores de referencia";
    coxSurvivalStrata: "Survival by {name}, at the reference setting", "Supervivencia por {name}, en los valores de referencia";
    coxSurvivalAxis: "Share still running", "Parte que sigue funcionando";
    coxSurvivalKey: "The model's survival, a step down at each time of failure; the reference setting has every continuous predictor at its mean and every categorical one at its first level.", "La supervivencia del modelo, un escalón hacia abajo en cada tiempo de falla; los valores de referencia tienen cada predictor continuo en su media y cada categórico en su primer nivel.";
    coxSnellTitle: "Cox-Snell residuals", "Residuos de Cox-Snell";
    coxSnellResidual: "Cox-Snell residual", "Residuo de Cox-Snell";
    coxSnellHazard: "Their cumulative hazard", "Su riesgo acumulado";
    coxSnellKey: "If the model fits, the points follow the line, which has a slope of 1.", "Si el modelo ajusta, los puntos siguen la línea, que tiene pendiente 1.";
    coxDevianceTitle: "Deviance residuals against the linear predictor", "Residuos de devianza contra el predictor lineal";
    coxPredictorAxis: "Linear predictor (0 at the reference setting)", "Predictor lineal (0 en los valores de referencia)";
    coxDevianceResidual: "Deviance residual", "Residuo de devianza";
    coxDevianceKey: "Positive: failed sooner than the model expects; negative: lasted longer. Past ±2, look at the row.", "Positivo: falló antes de lo que el modelo espera; negativo: duró más. Más allá de ±2, revisa la fila.";
    coxMartingaleTitle: "Martingale residuals against {name}", "Residuos martingala contra {name}";
    coxMartingaleResidual: "Martingale residual", "Residuo martingala";
    coxMartingaleKey: "A bend in the points suggests that the predictor needs a square or another scale.", "Una curva en los puntos sugiere que el predictor necesita un cuadrado u otra escala.";
    coxSchoenfeldTitle: "Scaled Schoenfeld residuals of {name}", "Residuos de Schoenfeld escalados de {name}";
    coxSchoenfeldAxis: "Coefficient over time", "Coeficiente en el tiempo";
    coxSchoenfeldKey: "Each failure's own estimate of the coefficient; the dashed line is the model's. A trend says that the effect changes with time.", "La estimación del coeficiente en cada falla; la línea punteada es la del modelo. Una tendencia dice que el efecto cambia con el tiempo.";
    coxScaleKm: "1 − Kaplan-Meier survival at {time}", "1 − supervivencia de Kaplan-Meier en {time}";
    coxScaleTime: "{time}", "{time}";
    coxScaleLog: "ln({time})", "ln({time})";
    coxScaleRank: "Rank of {time}", "Rango de {time}";
    // The readings.
    coxEquationIntro: "Hazard at a setting = baseline hazard × exp(Y′), with the relative risk between two settings the ratio of their exp(Y′).", "Riesgo con unos valores = riesgo base × exp(Y′), y el riesgo relativo entre dos juegos de valores es la razón de sus exp(Y′).";
    coxReferenceReading: "Reference setting: {settings}. Survival, relative risks at new settings and the residuals' linear predictor are against it.", "Valores de referencia: {settings}. La supervivencia, los riesgos relativos en valores nuevos y el predictor lineal de los residuos se miden contra ellos.";
    coxFirstTerm: "{coef} {term}", "{coef} {term}";
    coxEquationLine: "{equation}.", "{equation}.";
    coxCutReading: "The survival table shows {shown} of the times of failure, evenly spread; the graph draws more of them.", "La tabla de supervivencia muestra {shown} de los tiempos de falla, repartidos de manera pareja; la gráfica dibuja más.";
    coxCutStrataReading: "The survival table shows up to {shown} of each baseline's times of failure, evenly spread; the graph draws more of them.", "La tabla de supervivencia muestra hasta {shown} de los tiempos de falla de cada riesgo base, repartidos de manera pareja; la gráfica dibuja más.";
    coxTiesReading: "{tied} failures share their time with another; ties by {method}.", "{tied} fallas comparten su tiempo con otra; empates por {method}.";
    coxEfron: "Efron's method", "el método de Efron";
    coxBreslow: "Breslow's method", "el método de Breslow";
    coxExact: "the exact partial likelihood", "la verosimilitud parcial exacta";
    coxClustersReading: "Robust standard errors over {count} clusters of {name}. The likelihood-ratio tests are left out, since they take the rows as independent.", "Errores estándar robustos sobre {count} conglomerados de {name}. Se omiten las pruebas de razón de verosimilitud, porque toman las filas como independientes.";
    coxHazardsKept: "Proportional hazards: no evidence against them (overall p = {p}).", "Riesgos proporcionales: sin evidencia en contra (p global = {p}).";
    coxHazardsBroken: "Proportional hazards are in doubt (overall p = {p}; below 0.05: {terms}): their relative risks change with time.", "Los riesgos proporcionales están en duda (p global = {p}; por debajo de 0.05: {terms}): sus riesgos relativos cambian con el tiempo.";
    coxHazardsBrokenAll: "Proportional hazards are in doubt (overall p = {p}), though no coefficient alone is below 0.05.", "Los riesgos proporcionales están en duda (p global = {p}), aunque ningún coeficiente por sí solo queda por debajo de 0.05.";
    coxRunningReading: "{running} in {status} means still running; every other value, failed.", "{running} en {status} significa que seguía funcionando; cualquier otro valor, que falló.";
    coxNoStatusReading: "No column says which units were still running, so every row counts as a failure.", "Ninguna columna dice qué unidades seguían funcionando, así que cada fila cuenta como una falla.";
    // The glossary.
    coxHazardTerm: "Hazard", "Riesgo instantáneo";
    glossaryCoxHazard: "The rate at which units still running fail at a given age.", "La tasa a la que fallan, a una edad dada, las unidades que siguen funcionando.";
    coxRatioTerm: "Relative risk", "Riesgo relativo";
    glossaryCoxRatio: "How many times the hazard at one setting is that at another, the other predictors held fixed: above 1 fails sooner, below 1 lasts longer.", "Cuántas veces el riesgo con un valor es el de otro, con los demás predictores fijos: arriba de 1 falla antes, abajo de 1 dura más.";
    coxCensoredTerm: "Censored", "Censurada";
    glossaryCoxCensored: "A unit still running when last seen: its life is only known to be longer than its time.", "Una unidad que seguía funcionando la última vez que se vio: de su vida solo se sabe que es más larga que su tiempo.";
    coxConcordanceTerm: "Concordance", "Concordancia";
    glossaryCoxConcordance: "Among pairs of units of which one is known to fail first, the share where the model gives that one the higher risk, ties counted half.", "Entre los pares de unidades de las que se sabe cuál falla primero, la parte en que el modelo le da a esa el riesgo más alto, contando los empates como medio.";
    coxProportionalTerm: "Proportional hazards", "Riesgos proporcionales";
    glossaryCoxProportional: "The model's assumption that a predictor multiplies the hazard by the same factor at every age.", "La suposición del modelo de que un predictor multiplica el riesgo por el mismo factor a toda edad.";
    coxSnellTerm: "Cox-Snell residual", "Residuo de Cox-Snell";
    glossaryCoxSnell: "The cumulative hazard the model gives a unit at its own time; if the model fits, these behave as times from an exponential distribution of mean 1.", "El riesgo acumulado que el modelo da a una unidad en su propio tiempo; si el modelo ajusta, se comportan como tiempos de una distribución exponencial de media 1.";
    coxMartingaleTerm: "Martingale and deviance residuals", "Residuos martingala y de devianza";
    glossaryCoxMartingale: "Martingale: the failures seen (0 or 1) less those the model expects of the unit; deviance: the same, reshaped to be about as far above 0 as below.", "Martingala: las fallas vistas (0 o 1) menos las que el modelo espera de la unidad; devianza: lo mismo, transformado para quedar tan lejos arriba de 0 como abajo.";
    coxSchoenfeldTerm: "Scaled Schoenfeld residual", "Residuo de Schoenfeld escalado";
    glossaryCoxSchoenfeld: "At each failure, the failed unit's predictor against the average of those at risk, scaled so that a trend shows how the coefficient changes with time.", "En cada falla, el predictor de la unidad que falló contra el promedio de las que estaban en riesgo, escalado para que una tendencia muestre cómo cambia el coeficiente con el tiempo.";

    // In plain words.
    plainCoxAsk: "You asked whether how long a unit lasts, by {time}, depends on {predictors}. StatLab followed {n} rows: {events} ended in a failure and {running} were still running when last seen, and those count too, since they are known to have lasted that long. At each failure it compared the unit that failed with every unit still running at that moment.", "Preguntaste si lo que dura una unidad, según {time}, depende de {predictors}. StatLab siguió {n} filas: {events} terminaron en una falla y {running} seguían funcionando la última vez que se vieron, y esas también cuentan, porque se sabe que duraron al menos eso. En cada falla comparó la unidad que falló con todas las que seguían funcionando en ese momento.";
    plainCoxAskAll: "You asked whether how long a unit lasts, by {time}, depends on {predictors}. All {n} rows ended in a failure. At each failure StatLab compared the unit that failed with every unit still running at that moment.", "Preguntaste si lo que dura una unidad, según {time}, depende de {predictors}. Las {n} filas terminaron en una falla. En cada falla, StatLab comparó la unidad que falló con todas las que seguían funcionando en ese momento.";
    plainCoxAskStrata: "Units are compared only within their own group of {strata}, so each group may wear out at its own pace.", "Las unidades se comparan solo dentro de su propio grupo de {strata}, así que cada grupo puede desgastarse a su propio paso.";
    plainCoxAskStart: "Each row counts only from its {start} on, when it came under watch.", "Cada fila cuenta solo a partir de su {start}, cuando empezó a observarse.";
    plainCoxAskCluster: "Rows of the same {cluster} are counted as belonging together, so repeats of one unit do not make the answer look surer than it is.", "Las filas del mismo {cluster} se cuentan como parte de lo mismo, para que las repeticiones de una unidad no hagan ver la respuesta más segura de lo que es.";
    // With one predictor.
    plainCoxAskBend: "It also allows for a bend, where the effect of {name} grows or shrinks along its range.", "También permite una curva, donde el efecto de {name} crece o se achica a lo largo de su rango.";
    plainCoxHowSureOne: "How sure is that? If {name} had nothing to do with how soon units fail, the chance of a pattern at least this strong from luck alone (the p-value) would be {p}: luck would give it {chance}.", "¿Qué tan seguro es eso? Si {name} no tuviera nada que ver con qué tan pronto fallan las unidades, la probabilidad de ver un patrón al menos así de fuerte solo por azar (el valor p) sería {p}: el azar lo daría {chance}.";
    plainCoxRealOne: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that {name} goes with how soon units fail.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que {name} va con qué tan pronto fallan las unidades.";
    plainCoxNotRealOne: "That is not rarer than the usual cutoff of {cutoff}, so there is no clear sign that {name} goes with how soon units fail, though that is not proof that it does not.", "Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal clara de que {name} vaya con qué tan pronto fallan las unidades, aunque eso no prueba que no vaya.";
    plainCoxUpOne: "Each step of {step} in {predictor} multiplies the risk of failing by {ratio} (likely between {low} and {high}) at any moment, so units fail sooner.", "Cada paso de {step} en {predictor} multiplica por {ratio} (probablemente entre {low} y {high}) el riesgo de fallar en cualquier momento, así que las unidades fallan antes.";
    plainCoxDownOne: "Each step of {step} in {predictor} cuts the risk of failing to {ratio} of what it was (likely between {low} and {high}) at any moment, so units last longer.", "Cada paso de {step} en {predictor} baja el riesgo de fallar a {ratio} de lo que era (probablemente entre {low} y {high}) en cualquier momento, así que las unidades duran más.";
    plainCoxLevelUpOne: "At any moment, a running unit of {level} has {ratio} times the risk of failing that one of {reference} has (likely between {low} and {high}), so {level} fails sooner.", "En cualquier momento, una unidad de {level} que sigue funcionando tiene {ratio} veces el riesgo de fallar que tiene una de {reference} (probablemente entre {low} y {high}), así que {level} falla antes.";
    plainCoxLevelDownOne: "At any moment, a running unit of {level} has only {ratio} times the risk of failing that one of {reference} has (likely between {low} and {high}), so {level} lasts longer.", "En cualquier momento, una unidad de {level} que sigue funcionando tiene solo {ratio} veces el riesgo de fallar que tiene una de {reference} (probablemente entre {low} y {high}), así que {level} dura más.";
    plainCoxBendOnly: "The effect of {name} and its bend stand out from luck only together, so these rows cannot say whether it bends: fit it without the bend for a plain answer.", "El efecto de {name} y su curva se distinguen del azar solo juntos, así que estas filas no pueden decir si se curva: ajústalo sin la curva para una respuesta sencilla.";
    plainCoxWhat: "how soon units fail", "qué tan pronto fallan las unidades";
    plainCoxOrder: "Take two units of which one is known to have failed first: the model gives that one the higher risk {c}% of the time, where 50% would be a coin toss and 100% a perfect order.", "Toma dos unidades de las que se sabe cuál falló primero: el modelo le da a esa el riesgo más alto el {c}% de las veces, donde 50% sería echar una moneda y 100% un orden perfecto.";
    plainCoxUp: "Each step of {step} in {predictor} multiplies the risk of failing by {ratio} (likely between {low} and {high}) at any moment, the other settings held where they are, so units fail sooner.", "Cada paso de {step} en {predictor} multiplica por {ratio} (probablemente entre {low} y {high}) el riesgo de fallar en cualquier momento, con los demás valores fijos donde están, así que las unidades fallan antes.";
    plainCoxDown: "Each step of {step} in {predictor} cuts the risk of failing to {ratio} of what it was (likely between {low} and {high}) at any moment, the other settings held where they are, so units last longer.", "Cada paso de {step} en {predictor} baja el riesgo de fallar a {ratio} de lo que era (probablemente entre {low} y {high}) en cualquier momento, con los demás valores fijos donde están, así que las unidades duran más.";
    plainCoxLevelUp: "At any moment, a running unit of {level} has {ratio} times the risk of failing that one of {reference} has (likely between {low} and {high}), the other settings held where they are, so {level} fails sooner.", "En cualquier momento, una unidad de {level} que sigue funcionando tiene {ratio} veces el riesgo de fallar que tiene una de {reference} (probablemente entre {low} y {high}), con los demás valores fijos donde están, así que {level} falla antes.";
    plainCoxLevelDown: "At any moment, a running unit of {level} has only {ratio} times the risk of failing that one of {reference} has (likely between {low} and {high}), the other settings held where they are, so {level} lasts longer.", "En cualquier momento, una unidad de {level} que sigue funcionando tiene solo {ratio} veces el riesgo de fallar que tiene una de {reference} (probablemente entre {low} y {high}), con los demás valores fijos donde están, así que {level} dura más.";
    plainCoxRanges: "Ranges worked out this way hold the true value in {share} studies like this one.", "Los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainCoxFew: "With {events} failures to work out {count} effects, fewer than 10 for each, those multipliers are rough: they may move a good deal with more failures.", "Con {events} fallas para calcular {count} efectos, menos de 10 para cada uno, esos multiplicadores son aproximados: pueden moverse bastante con más fallas.";
    plainCoxSteadyYes: "All this takes each effect to be the same from the first hour to the last. Nothing here speaks against that: the chance that luck alone would give a drift at least as large as the one seen is {p}.", "Todo esto toma cada efecto como igual desde la primera hora hasta la última. Nada aquí habla en contra: la probabilidad de que el azar solo diera una deriva al menos tan grande como la vista es {p}.";
    plainCoxSteadyNo: "All this takes each effect to be the same from the first hour to the last, and the data cast doubt on that for {list}: the chance that luck alone would give a drift that large is {p}. Read its multiplier as an average over the whole time, and look at its graph over time to see when it matters more.", "Todo esto toma cada efecto como igual desde la primera hora hasta la última, y los datos lo ponen en duda para {list}: la probabilidad de que el azar solo diera una deriva así de grande es {p}. Lee su multiplicador como un promedio de todo el tiempo, y mira su gráfica en el tiempo para ver cuándo importa más.";
    plainCoxSteadyNoAll: "All this takes each effect to be the same from the first hour to the last, and together the data cast doubt on that: the chance that luck alone would give a drift that large is {p}. Read the multipliers as averages over the whole time.", "Todo esto toma cada efecto como igual desde la primera hora hasta la última, y en conjunto los datos lo ponen en duda: la probabilidad de que el azar solo diera una deriva así de grande es {p}. Lee los multiplicadores como promedios de todo el tiempo.";
    plainCoxPredict: "At the settings of row {row} ({settings}), the risk of failing at any moment is {ratio} times that of a typical unit, one with every number at its average and every group at its first (likely between {low} and {high}).", "Con los valores de la fila {row} ({settings}), el riesgo de fallar en cualquier momento es {ratio} veces el de una unidad típica, con cada número en su promedio y cada grupo en el primero (probablemente entre {low} y {high}).";
    plainCoxPredictHalf: "Half of such units would be expected to have failed by {median}.", "Se esperaría que la mitad de esas unidades hubiera fallado para {median}.";
    plainCoxPredictNoHalf: "The model cannot say when half of such units would have failed, since fewer than half of them would have by the last failure seen.", "El modelo no puede decir cuándo habría fallado la mitad de esas unidades, porque para la última falla vista lo habría hecho menos de la mitad.";
    plainCoxEarly: "{rows} failed much sooner than the model expects", "{rows}, que fallaron mucho antes de lo que el modelo espera";
    plainCoxLate: "{rows} lasted much longer than the model expects", "{rows}, que duraron mucho más de lo que el modelo espera";
    plainCoxUnusualOne: "One row stands apart: {row}. Check that it was written down right, and what was different about that unit.", "Una fila se aparta: {row}. Revisa que se haya anotado bien, y qué tenía de distinto esa unidad.";
    plainCoxEarlyOne: "{row} failed much sooner than the model expects", "{row}, que falló mucho antes de lo que el modelo espera";
    plainCoxLateOne: "{row} lasted much longer than the model expects", "{row}, que duró mucho más de lo que el modelo espera";
    plainCoxUnusual: "Some rows stand apart: {list}. Check that they were written down right, and what was different about those units.", "Algunas filas se apartan: {list}. Revisa que se hayan anotado bien, y qué tenían de distinto esas unidades.";
    plainCoxNextReal: "Next: act on the settings that matter most and that you can change, and confirm with a planned test, since moving together is not proof that one causes the other; and keep following the units still running, which each failure to come makes more telling.", "Siguiente paso: actúa sobre los valores que más importan y que puedes cambiar, y confírmalo con una prueba planeada, porque moverse juntos no prueba que uno cause al otro; y sigue observando las unidades que siguen funcionando, que dicen más con cada falla que llegue.";
    plainCoxNextNone: "Next: if you expected a link, follow the units longer or watch more of them, since only failures tell settings apart, and cover a wider range of the settings.", "Siguiente paso: si esperabas una relación, sigue las unidades por más tiempo u observa más, porque solo las fallas distinguen los valores, y cubre un rango más amplio de los valores.";

    // The details.
    detailsCoxModel: "Cox's proportional hazards model h(t | x) = h₀(t)·exp(x′b), fitted by maximum partial likelihood to n = {n} rows with {events} events ({running} right-censored), {k} coefficients and no constant, since h₀ is left free; the baseline is the same for every row.", "Modelo de riesgos proporcionales de Cox h(t | x) = h₀(t)·exp(x′b), ajustado por máxima verosimilitud parcial a n = {n} filas con {events} eventos ({running} censuradas por la derecha), {k} coeficientes y sin constante, porque h₀ queda libre; el riesgo base es el mismo para todas las filas.";
    detailsCoxModelStrata: "Cox's proportional hazards model h(t | x) = h₀ₛ(t)·exp(x′b), fitted by maximum partial likelihood to n = {n} rows with {events} events ({running} right-censored), {k} coefficients and no constant, with a baseline of its own for each of the {strata} strata of {name}.", "Modelo de riesgos proporcionales de Cox h(t | x) = h₀ₛ(t)·exp(x′b), ajustado por máxima verosimilitud parcial a n = {n} filas con {events} eventos ({running} censuradas por la derecha), {k} coeficientes y sin constante, con un riesgo base propio para cada uno de los {strata} estratos de {name}.";
    detailsCoxStart: "Rows enter the risk sets after their {start} (the counting process form, (start, stop]), so left truncation and predictors that change with time are allowed.", "Las filas entran a los conjuntos en riesgo después de su {start} (la forma de proceso de conteo, (inicio, fin]), así que se permiten el truncamiento por la izquierda y predictores que cambian con el tiempo.";
    detailsCoxNoTies: "No two failures share a time, so every way of handling ties gives the same fit.", "No hay dos fallas al mismo tiempo, así que todas las formas de tratar los empates dan el mismo ajuste.";
    detailsCoxEfron: "{tied} failures are tied; Efron's (1977) approximation averages the risk set over the orders in which they could have failed.", "{tied} fallas están empatadas; la aproximación de Efron (1977) promedia el conjunto en riesgo sobre los órdenes en que pudieron fallar.";
    detailsCoxBreslow: "{tied} failures are tied; Breslow's (1974) approximation gives each the whole risk set, which pulls the coefficients toward 0 when ties are many (Efron's is closer to the exact fit).", "{tied} fallas están empatadas; la aproximación de Breslow (1974) da a cada una el conjunto en riesgo completo, lo que acerca los coeficientes a 0 cuando hay muchos empates (la de Efron queda más cerca del ajuste exacto).";
    detailsCoxExact: "{tied} failures are tied; the exact partial likelihood treats time as discrete, each tied set against every set of that size that could have failed (Cox 1972, as a conditional logistic likelihood).", "{tied} fallas están empatadas; la verosimilitud parcial exacta trata el tiempo como discreto, cada grupo empatado contra todos los grupos de ese tamaño que pudieron fallar (Cox 1972, como una verosimilitud logística condicional).";
    detailsCoxLikelihood: "ln L = {ll} against ln L₀ = {ll0} with no predictor: Nagelkerke's generalized R² = [1 − (L₀/L)^(2/n)]/[1 − L₀^(2/n)] = {r2}%, which measures fit to the order of the failures, not a share of a variance; AIC = −2 ln L + 2k = {aic} and BIC = −2 ln L + k ln d = {bic}, with d the {events} events as the sample size.", "ln L = {ll} contra ln L₀ = {ll0} sin predictores: R² generalizado de Nagelkerke = [1 − (L₀/L)^(2/n)]/[1 − L₀^(2/n)] = {r2}%, que mide el ajuste al orden de las fallas, no una parte de una varianza; AIC = −2 ln L + 2k = {aic} y BIC = −2 ln L + k ln d = {bic}, con d los {events} eventos como tamaño de muestra.";
    detailsCoxTests: "The model: likelihood-ratio χ² = 2(ln L − ln L₀) = {lr} (p = {plr}), Wald's χ² = b′Ib = {wald} (p = {pw}) and the score (log-rank) χ² = U₀′I₀⁻¹U₀ = {score} (p = {ps}), each on {df} degrees of freedom; they agree in large samples, and the likelihood ratio is the one to trust when they part. Each coefficient's z = b/SE(b) with SE² the diagonal of I⁻¹.", "El modelo: χ² de razón de verosimilitud = 2(ln L − ln L₀) = {lr} (p = {plr}), χ² de Wald = b′Ib = {wald} (p = {pw}) y χ² de puntaje (log-rank) = U₀′I₀⁻¹U₀ = {score} (p = {ps}), cada una con {df} grados de libertad; coinciden en muestras grandes, y la de razón de verosimilitud es la más confiable cuando difieren. La z de cada coeficiente = b/EE(b), con EE² la diagonal de I⁻¹.";
    detailsCoxTestsRobust: "Standard errors are Lin and Wei's (1989) sandwich I⁻¹(ΣU_c U_c′)I⁻¹ over the {count} clusters of {name}, U_c the sum of the cluster's score residuals; the model's Wald χ² = {wald} (p = {pw}) and robust score χ² = {score} (p = {ps}) use it, on {df} degrees of freedom, and no likelihood ratio is given, since it takes the rows as independent.", "Los errores estándar son los de sándwich de Lin y Wei (1989), I⁻¹(ΣU_c U_c′)I⁻¹ sobre los {count} conglomerados de {name}, con U_c la suma de los residuos de puntaje del conglomerado; la χ² de Wald del modelo = {wald} (p = {pw}) y la χ² de puntaje robusta = {score} (p = {ps}) los usan, con {df} grados de libertad, y no se da razón de verosimilitud, porque toma las filas como independientes.";
    detailsCoxConcordance: "Harrell's concordance (good + ties/2)/(good + bad + ties) = {c}, or {percent}%, from {good} pairs in the model's order, {bad} against it and {ties} with equal risk.", "Concordancia de Harrell (a favor + empates/2)/(a favor + en contra + empates) = {c}, o {percent}%, de {good} pares en el orden del modelo, {bad} en contra y {ties} con riesgo igual.";
    detailsCoxStep: "A step of {step} in {predictor} has the relative risk exp({step}·b) = {ratio}, between {low} and {high}.", "Un paso de {step} en {predictor} tiene el riesgo relativo exp({step}·b) = {ratio}, entre {low} y {high}.";
    detailsCoxRatios: "Relative risks: exp(b·u) for a step u of a continuous predictor in no other term, exp(bₐ − b_b) between two levels of a factor, each with the Wald interval exp(estimate ± z·SE) at {level}%.", "Riesgos relativos: exp(b·u) para un paso u de un predictor continuo que no está en otro término, exp(bₐ − b_b) entre dos niveles de un factor, cada uno con el intervalo de Wald exp(estimación ± z·EE) al {level}%.";
    detailsCoxProportional: "Proportional hazards by Grambsch and Therneau (1994): the score test of a slope of each coefficient in g(t), {scale}; overall χ² = {chi} on {df} degrees of freedom, p = {p}. StatLab gives each failure time its own information matrix, where common quality software takes their average, so its p-values may differ a little.", "Riesgos proporcionales según Grambsch y Therneau (1994): la prueba de puntaje de una pendiente de cada coeficiente en g(t), {scale}; χ² global = {chi} con {df} grados de libertad, p = {p}. StatLab da a cada tiempo de falla su propia matriz de información, donde el software de calidad habitual toma su promedio, así que sus valores p pueden diferir un poco.";
    detailsCoxScaleKm: "1 less the Kaplan-Meier survival just before t", "1 menos la supervivencia de Kaplan-Meier justo antes de t";
    detailsCoxScaleIdentity: "the time itself", "el tiempo mismo";
    detailsCoxScaleLog: "the logarithm of time", "el logaritmo del tiempo";
    detailsCoxScaleRank: "the rank of the failure times", "el rango de los tiempos de falla";
    detailsCoxBaseline: "The baseline cumulative hazard is {estimator}, at the reference setting (continuous predictors at their means, categorical ones at their first level), S(t) = exp(−H(t)), with limits on ln(−ln S) that count the coefficients' error too.", "El riesgo acumulado base es {estimator}, en los valores de referencia (predictores continuos en sus medias, categóricos en su primer nivel), S(t) = exp(−H(t)), con límites en ln(−ln S) que cuentan también el error de los coeficientes.";
    detailsCoxBaseEfron: "Efron's estimator", "el estimador de Efron";
    detailsCoxBaseBreslow: "Breslow's estimator", "el estimador de Breslow";
    detailsCoxResiduals: "Residuals: Cox-Snell rᵢ = Ĥ(tᵢ | xᵢ), against their own Nelson-Aalen estimate; martingale Mᵢ = δᵢ − rᵢ; deviance sign(Mᵢ)·√(−2[Mᵢ + δᵢ ln(δᵢ − Mᵢ)]), listed past ±2.", "Residuos: Cox-Snell rᵢ = Ĥ(tᵢ | xᵢ), contra su propia estimación de Nelson-Aalen; martingala Mᵢ = δᵢ − rᵢ; devianza signo(Mᵢ)·√(−2[Mᵢ + δᵢ ln(δᵢ − Mᵢ)]), listada más allá de ±2.";
    detailsCoxPredict: "Relative risk at {count} new settings: exp((x₀ − x̄)′b), with the interval exp((x₀ − x̄)′b ± z·√((x₀ − x̄)′V(x₀ − x̄))) at {level}%.", "Riesgo relativo en {count} juegos de valores nuevos: exp((x₀ − x̄)′b), con el intervalo exp((x₀ − x̄)′b ± z·√((x₀ − x̄)′V(x₀ − x̄))) al {level}%.";
    detailsCoxFew: "{ratio} events a coefficient; simulations by Peduzzi and others (1995) find coefficients biased and their intervals off below about 10.", "{ratio} eventos por coeficiente; las simulaciones de Peduzzi y otros (1995) encuentran coeficientes sesgados e intervalos inexactos por debajo de unos 10.";
    detailsCoxNumerics: "StatLab maximizes the partial likelihood by Newton's method with step halving, on the predictors combined into columns that hardly move together, with sums over the risk sets in double-double arithmetic, and refuses data whose likelihood rises without end (some combination of the predictors ranks every failure highest in its risk set). It reproduces the examples Therneau works by hand and the remission times of Freireich and others that Cox analyzed (1972). The method follows Cox, \"Regression Models and Life-Tables\" (Journal of the Royal Statistical Society B 34, 1972), and Therneau and Grambsch, Modeling Survival Data (2000).", "StatLab maximiza la verosimilitud parcial por el método de Newton con pasos partidos a la mitad, sobre los predictores combinados en columnas que casi no se mueven juntas, con las sumas sobre los conjuntos en riesgo en aritmética doble-doble, y rechaza datos cuya verosimilitud crece sin fin (alguna combinación de los predictores pone cada falla en lo más alto de su conjunto en riesgo). Reproduce los ejemplos que Therneau resuelve a mano y los tiempos de remisión de Freireich y otros que analizó Cox (1972). El método sigue a Cox, \"Regression Models and Life-Tables\" (Journal of the Royal Statistical Society B 34, 1972), y a Therneau y Grambsch, Modeling Survival Data (2000).";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// The key of the time scale of the proportional hazards test as a graph's axis.
pub fn transform_axis(transform: &str) -> &'static str {
    match transform {
        "identity" => "coxScaleTime",
        "log" => "coxScaleLog",
        "rank" => "coxScaleRank",
        _ => "coxScaleKm",
    }
}

/// The coefficients whose proportional hazards test falls below 0.05.
fn drifting(meta: &Value, value: &Value) -> Vec<Value> {
    value["coefficients"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(value["proportional"]["each"].as_array().into_iter().flatten())
        .filter(|(_, test)| f(&test["p"]).is_some_and(|p_value| p_value < ALPHA))
        .map(|(c, _)| coefficient_name(meta, c))
        .collect()
}

/// The reference setting in words: each continuous predictor's mean and each categorical one's
/// first level.
fn reference_setting(meta: &Value, value: &Value) -> Value {
    let continuous = meta["continuous"]
        .as_array()
        .into_iter()
        .flatten()
        .zip(value["reference"].as_array().into_iter().flatten())
        .map(|(name, mean)| m("fitLevelIs", &[("name", name.clone()), ("level", num("sig6", f(mean).unwrap_or(f64::NAN)))]));
    let categorical = meta["categorical"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|factor| m("fitLevelIs", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]));
    list(continuous.chain(categorical).collect())
}

/// The readings under the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let mut readings = vec![p("coxEquationIntro")];
    let mut linear = meta.clone();
    linear["response"] = json!("Y′");
    let equations = super::fit_regression::equations(&linear, value);
    readings.extend(if value["equations"].as_array().is_some_and(|given| !given.is_empty()) {
        equations.into_iter().map(|equation| m("coxEquationLine", &[("equation", equation)])).collect()
    } else {
        equations
    });
    readings.push(m("coxReferenceReading", &[("settings", reference_setting(meta, value))]));
    readings.push(match (meta["status"].as_str(), meta["running"].as_str()) {
        (Some(status), Some(running)) => m("coxRunningReading", &[("running", json!(running)), ("status", json!(status))]),
        _ => p("coxNoStatusReading"),
    });
    let tied = value["tied"].as_u64().unwrap_or(0);
    if tied > 0 {
        let method = match value["ties"].as_str() {
            Some("breslow") => "coxBreslow",
            Some("exact") => "coxExact",
            _ => "coxEfron",
        };
        readings.push(m("coxTiesReading", &[("tied", num("count", tied as f64)), ("method", p(method))]));
    }
    if let (Some(count), Some(name)) = (value["clusters"].as_u64(), meta["cluster"].as_str()) {
        readings.push(m("coxClustersReading", &[("count", num("count", count as f64)), ("name", json!(name))]));
    }
    // Without times of its own, the table lists a few of the times of failure, stratum by stratum.
    let listed = value["survival"].as_array().map_or(&[][..], Vec::as_slice);
    let shown = listed.chunk_by(|a, b| a["stratum"] == b["stratum"]).map(<[Value]>::len).max().unwrap_or(0);
    let drawn =
        value["curves"].as_array().into_iter().flatten().filter_map(|curve| curve["times"].as_array().map(Vec::len)).max().unwrap_or(0);
    if meta["times"].as_array().is_none_or(Vec::is_empty) && drawn > shown {
        let key = if meta["strata"].is_object() { "coxCutStrataReading" } else { "coxCutReading" };
        readings.push(m(key, &[("shown", num("count", shown as f64))]));
    }
    if let Some(global) = f(&value["proportional"]["global"]["p"]) {
        let drifts = drifting(meta, value);
        readings.push(if !drifts.is_empty() {
            m("coxHazardsBroken", &[("p", p_shown(global)), ("terms", list(drifts))])
        } else {
            m(if global < ALPHA { "coxHazardsBrokenAll" } else { "coxHazardsKept" }, &[("p", p_shown(global))])
        });
    }
    let aliased: Vec<Value> = value["coefficients"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["aliased"].as_bool() == Some(true))
        .map(|c| coefficient_name(meta, c))
        .collect();
    if !aliased.is_empty() {
        readings.push(m("fitAliasedReading", &[("terms", list(aliased))]));
    }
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

/// A term's p-value: the likelihood ratio's, or the robust Wald's when there are clusters.
fn term_p(test: &Value) -> Option<f64> {
    f(&test["lr"]["p"]).or_else(|| f(&test["wald"]["p"]))
}

/// The rows named in words: "row 3", "rows 3, 5 and 8".
fn rows_named(rows: &[Value]) -> Value {
    match rows {
        [one] => m("plainRegRow", &[("row", one.clone())]),
        _ => m("plainRegRows", &[("rows", list(rows.to_vec()))]),
    }
}

/// Cox regression, in plain words and in detail.
pub fn cox_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let term_tests: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let ratios: Vec<Value> = value["ratios"].as_array().cloned().unwrap_or_default();
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let short = |x: f64| num("sig4", x);
    let whole = |v: &Value| v.as_u64().unwrap_or(0) as usize;
    let (n, events, rank) = (whole(&value["n"]), whole(&value["events"]), whole(&value["rank"]));
    let running = n.saturating_sub(events);
    let time = json!(meta["time"].as_str().unwrap_or_default());
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    let regression = &value["regression"];
    let model_p = term_p(regression);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question.
    let predictors: Vec<Value> = names.iter().map(|name| json!(name)).collect();
    let mut opening = vec![if running > 0 {
        m(
            "plainCoxAsk",
            &[
                ("predictors", list(predictors)),
                ("time", time.clone()),
                ("n", count(n)),
                ("events", count(events)),
                ("running", count(running)),
            ],
        )
    } else {
        m("plainCoxAskAll", &[("predictors", list(predictors)), ("time", time.clone()), ("n", count(n))])
    }];
    if let Some(start) = meta["start"].as_str() {
        opening.push(m("plainCoxAskStart", &[("start", json!(start))]));
    }
    if let Some(strata) = meta["strata"]["name"].as_str() {
        opening.push(m("plainCoxAskStrata", &[("strata", json!(strata))]));
    }
    if let Some(cluster) = meta["cluster"].as_str() {
        opening.push(m("plainCoxAskCluster", &[("cluster", json!(cluster))]));
    }
    for factor in &factors {
        opening.push(m("plainFitAskGroups", &[("factor", factor["name"].clone()), ("reference", factor["levels"][0].clone())]));
    }
    let model = meta["model"].as_str().unwrap_or("linear");
    if names.len() > 1 && model == "interactions" {
        opening.push(p("plainFitAskInteractions"));
    } else if model == "quadratic" && continuous > 0 {
        opening.push(match &names[..] {
            [name] => m("plainCoxAskBend", &[("name", json!(name))]),
            _ => p("plainFitAskQuadratic"),
        });
    }
    plain.push(join(opening));

    // How sure the link is, and how well the model orders the units.
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(model_p) = model_p {
        let mut said = match &names[..] {
            [name] => vec![
                m("plainCoxHowSureOne", &[("name", json!(name)), ("p", p_value(model_p)), ("chance", chance(model_p))]),
                m(if real { "plainCoxRealOne" } else { "plainCoxNotRealOne" }, &[("cutoff", cutoff(ALPHA)), ("name", json!(name))]),
            ],
            _ => vec![
                m("plainGlmHowSure", &[("what", p("plainCoxWhat")), ("p", p_value(model_p)), ("chance", chance(model_p))]),
                m(if real { "plainFitReal" } else { "plainFitNotReal" }, &[("cutoff", cutoff(ALPHA)), ("response", p("plainCoxWhat"))]),
            ],
        };
        if let Some(c) = f(&value["concordance"]["value"]) {
            said.push(m("plainCoxOrder", &[("c", num("fixed1", 100.0 * c))]));
        }
        plain.push(join(said));
    }

    // Which settings matter, and which way.
    let tested: Vec<(usize, f64)> = term_tests.iter().enumerate().filter_map(|(t, test)| Some((t, term_p(test)?))).collect();
    if real && tested.len() > 1 {
        let (shown, rest): (Vec<_>, Vec<_>) = tested.iter().partition(|(_, p_value)| *p_value < ALPHA);
        let named = |these: &[&(usize, f64)]| list(these.iter().map(|(t, _)| plain_term(&names, &terms[*t])).collect());
        plain.push(if shown.is_empty() {
            match &names[..] {
                [name] => m("plainCoxBendOnly", &[("name", json!(name))]),
                _ => p("plainFitMatterNone"),
            }
        } else if rest.is_empty() {
            m("plainFitMatter", &[("list", named(&shown))])
        } else {
            join(vec![m("plainFitMatter", &[("list", named(&shown))]), m("plainFitMatterRest", &[("list", named(&rest))])])
        });
    }
    let alone = |factor: usize| terms.iter().filter(|term| term.contains(&factor)).count() == 1;
    let mut directions = Vec::new();
    let mut by_step = Vec::new();
    let mut ranged = false;
    for (t, term) in terms.iter().enumerate() {
        let shown = term_tests.get(t).and_then(term_p).is_some_and(|p_value| p_value < ALPHA);
        let [factor] = term[..] else { continue };
        if !real || !shown || !alone(factor) {
            continue;
        }
        let predictor = json!(names[factor]);
        let ratio_of = |level: Option<u64>| {
            ratios.iter().find(|r| {
                r["predictor"].as_u64() == Some(factor as u64)
                    && level.is_none_or(|level| r["levelA"].as_u64() == Some(level) && r["levelB"].as_u64() == Some(0))
            })
        };
        if factor < continuous {
            let ends = ratio_of(None).and_then(|r| {
                let unit = f(&r["unit"]).unwrap_or(1.0);
                Some(((f(&r["ratio"])?.ln() / unit), (f(&r["lower"])?.ln() / unit), (f(&r["upper"])?.ln() / unit)))
            });
            // A step the predictor's own range holds: the power of ten at most its width.
            let range = |k: usize| f(&meta["ranges"][factor][k]).unwrap_or(f64::NAN);
            let width = range(1) - range(0);
            let step = if width.is_finite() && width > 0.0 { 10f64.powi(width.log10().floor() as i32) } else { 1.0 };
            let Some((ratio, low, high)) = ends.map(|(b, low, high)| ((b * step).exp(), (low * step).exp(), (high * step).exp())) else {
                continue;
            };
            if !(ratio.is_finite() && low.is_finite() && high.is_finite()) || ratio == 0.0 {
                continue;
            }
            let values =
                [("step", sig(step)), ("predictor", predictor), ("ratio", short(ratio)), ("low", short(low)), ("high", short(high))];
            directions.push(m(
                match (ratio < 1.0, names.len() > 1) {
                    (true, true) => "plainCoxDown",
                    (true, false) => "plainCoxDownOne",
                    (false, true) => "plainCoxUp",
                    (false, false) => "plainCoxUpOne",
                },
                &values,
            ));
            by_step.push(m("detailsCoxStep", &values));
            ranged = true;
        } else {
            let factor_meta = &factors[factor - continuous];
            let own = coefficients.iter().filter(|c| c["term"].as_u64() == Some(t as u64) && c["aliased"].as_bool() != Some(true));
            for c in own.take(MOST_NAMED) {
                let Some(level) = c["levels"][0].as_u64() else { continue };
                let (name, reference) = (factor_meta["levels"][level as usize].clone(), factor_meta["levels"][0].clone());
                // A level is told from the first only by its own test, not by its factor's.
                if !f(&c["p"]).is_some_and(|p_value| p_value < ALPHA) {
                    directions.push(m("plainFitLevelSame", &[("level", name), ("reference", reference)]));
                    continue;
                }
                let ends = ratio_of(Some(level)).and_then(|r| Some((f(&r["ratio"])?, f(&r["lower"])?, f(&r["upper"])?)));
                let Some((ratio, low, high)) = ends else { continue };
                directions.push(m(
                    match (ratio < 1.0, names.len() > 1) {
                        (true, true) => "plainCoxLevelDown",
                        (true, false) => "plainCoxLevelDownOne",
                        (false, true) => "plainCoxLevelUp",
                        (false, false) => "plainCoxLevelUpOne",
                    },
                    &[("level", name), ("ratio", short(ratio)), ("reference", reference), ("low", short(low)), ("high", short(high))],
                ));
                ranged = true;
            }
        }
    }
    if ranged {
        directions.push(m("plainCoxRanges", &[("share", share(level))]));
    }
    let few = rank > 0 && (events as f64) < FEW_FAILURES * rank as f64;
    if few && real {
        directions.push(m("plainCoxFew", &[("events", count(events)), ("count", count(rank))]));
    }
    if !directions.is_empty() {
        plain.push(join(directions));
    }

    // Whether the effects stay the same over time.
    if let Some(global) = f(&value["proportional"]["global"]["p"]) {
        let drifts = drifting(meta, value);
        let least =
            value["proportional"]["each"].as_array().into_iter().flatten().filter_map(|test| f(&test["p"])).fold(f64::NAN, f64::min);
        plain.push(if !drifts.is_empty() {
            m("plainCoxSteadyNo", &[("list", list(drifts)), ("p", p_value(least))])
        } else {
            m(if global < ALPHA { "plainCoxSteadyNoAll" } else { "plainCoxSteadyYes" }, &[("p", p_value(global))])
        });
    }
    // What could not be worked out.
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    // The new settings.
    let predictions: Vec<Value> = value["predictions"].as_array().cloned().unwrap_or_default();
    for (i, at) in predictions.iter().enumerate().take(MOST_NAMED) {
        let (Some(ratio), Some(low), Some(high)) = (f(&at["ratio"]), f(&at["lower"]), f(&at["upper"])) else { continue };
        let mut said = vec![m(
            "plainCoxPredict",
            &[
                ("row", count(whole(&at["row"]))),
                ("settings", settings_of(meta, i)),
                ("ratio", short(ratio)),
                ("low", short(low)),
                ("high", short(high)),
            ],
        )];
        if !meta["strata"].is_object() {
            said.push(match f(&at["median"]) {
                Some(median) => m("plainCoxPredictHalf", &[("median", sig(median))]),
                None => p("plainCoxPredictNoHalf"),
            });
        }
        if at["beyond"].as_bool() == Some(true) {
            said.push(p("plainFitPredictBeyond"));
        }
        plain.push(join(said));
    }
    if predictions.len() > MOST_NAMED {
        plain.push(m("plainFitPredictMore", &[("count", count(predictions.len() - MOST_NAMED))]));
    }
    // The rows far from the model.
    let unusual: Vec<Value> = value["unusual"].as_array().cloned().unwrap_or_default();
    if !unusual.is_empty() {
        let mut items = Vec::new();
        for (key, early) in [("plainCoxEarly", true), ("plainCoxLate", false)] {
            let rows: Vec<Value> = unusual
                .iter()
                .take(MOST_NAMED)
                .filter(|u| f(&u["deviance"]).is_some_and(|d| (d > 0.0) == early))
                .map(|u| count(whole(&u["row"])))
                .collect();
            match &rows[..] {
                [] => {}
                [_] => items.push(m(if early { "plainCoxEarlyOne" } else { "plainCoxLateOne" }, &[("row", rows_named(&rows))])),
                _ => items.push(m(key, &[("rows", rows_named(&rows))])),
            }
        }
        if unusual.len() > MOST_NAMED {
            items.push(m("plainRegMore", &[("count", count(unusual.len() - MOST_NAMED))]));
        }
        if unusual.len() == 1 && items.len() == 1 {
            plain.push(m("plainCoxUnusualOne", &[("row", items.remove(0))]));
        } else if !items.is_empty() {
            plain.push(m("plainCoxUnusual", &[("list", list(items))]));
        }
    }
    plain.push(p(if real { "plainCoxNextReal" } else { "plainCoxNextNone" }));

    // The details.
    let sizes = [("n", count(n)), ("events", count(events)), ("running", count(running)), ("k", count(rank))];
    let mut first = vec![match meta["strata"]["name"].as_str() {
        Some(name) => {
            let strata = value["strata"].as_array().map_or(0, Vec::len);
            m("detailsCoxModelStrata", &[&sizes[..], &[("strata", count(strata)), ("name", json!(name))]].concat())
        }
        None => m("detailsCoxModel", &sizes),
    }];
    if let Some(start) = meta["start"].as_str() {
        first.push(m("detailsCoxStart", &[("start", json!(start))]));
    }
    let tied = whole(&value["tied"]);
    first.push(match (tied, value["ties"].as_str()) {
        (0, _) => p("detailsCoxNoTies"),
        (_, Some("breslow")) => m("detailsCoxBreslow", &[("tied", count(tied))]),
        (_, Some("exact")) => m("detailsCoxExact", &[("tied", count(tied))]),
        _ => m("detailsCoxEfron", &[("tied", count(tied))]),
    });
    details.push(join(first));
    if !factors.is_empty() {
        let references = factors
            .iter()
            .map(|factor| m("detailsFitReference", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]))
            .collect();
        details.push(m("detailsFitCoding", &[("references", list(references))]));
    }
    if let (Some(ll), Some(ll0), Some(aic), Some(bic)) =
        (f(&value["logLikelihood"]), f(&value["nullLogLikelihood"]), f(&value["aic"]), f(&value["bic"]))
    {
        details.push(m(
            "detailsCoxLikelihood",
            &[
                ("ll", sig(ll)),
                ("ll0", sig(ll0)),
                ("r2", num("fixed2", 100.0 * f(&value["rSquared"]).unwrap_or(f64::NAN))),
                ("aic", num("fixed2", aic)),
                ("bic", num("fixed2", bic)),
                ("events", count(events)),
            ],
        ));
    }
    let chi = |test: &str| num("fixed2", f(&regression[test]["chi"]).unwrap_or(f64::NAN));
    let p_of = |test: &str| p_shown(f(&regression[test]["p"]).unwrap_or(f64::NAN));
    let df = count(whole(&regression["wald"]["df"]));
    if let (Some(clusters), Some(name)) = (value["clusters"].as_u64(), meta["cluster"].as_str()) {
        details.push(m(
            "detailsCoxTestsRobust",
            &[
                ("count", count(clusters as usize)),
                ("name", json!(name)),
                ("wald", chi("wald")),
                ("pw", p_of("wald")),
                ("score", chi("score")),
                ("ps", p_of("score")),
                ("df", df),
            ],
        ));
    } else {
        details.push(m(
            "detailsCoxTests",
            &[
                ("lr", chi("lr")),
                ("plr", p_of("lr")),
                ("wald", chi("wald")),
                ("pw", p_of("wald")),
                ("score", chi("score")),
                ("ps", p_of("score")),
                ("df", df),
            ],
        ));
    }
    if !ratios.is_empty() {
        details.push(join([vec![m("detailsCoxRatios", &[("level", num("number", 100.0 * level))])], by_step].concat()));
    }
    if few {
        details.push(m("detailsCoxFew", &[("ratio", num("fixed1", events as f64 / rank as f64))]));
    }
    let concordance = &value["concordance"];
    if let Some(c) = f(&concordance["value"]) {
        details.push(m(
            "detailsCoxConcordance",
            &[
                ("c", num("fixed4", c)),
                ("percent", num("fixed1", 100.0 * c)),
                ("good", count(whole(&concordance["concordant"]))),
                ("bad", count(whole(&concordance["discordant"]))),
                ("ties", count(whole(&concordance["tied"]))),
            ],
        ));
    }
    let global = &value["proportional"]["global"];
    if let (Some(chi), Some(global_p)) = (f(&global["chi"]), f(&global["p"])) {
        let scale = match value["proportional"]["transform"].as_str() {
            Some("identity") => "detailsCoxScaleIdentity",
            Some("log") => "detailsCoxScaleLog",
            Some("rank") => "detailsCoxScaleRank",
            _ => "detailsCoxScaleKm",
        };
        details.push(m(
            "detailsCoxProportional",
            &[("scale", p(scale)), ("chi", num("fixed2", chi)), ("df", count(whole(&global["df"]))), ("p", p_shown(global_p))],
        ));
    }
    let estimator = if value["ties"].as_str() == Some("efron") { "detailsCoxBaseEfron" } else { "detailsCoxBaseBreslow" };
    details.push(m("detailsCoxBaseline", &[("estimator", p(estimator))]));
    details.push(p("detailsCoxResiduals"));
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if !predictions.is_empty() {
        details.push(m("detailsCoxPredict", &[("count", count(predictions.len())), ("level", num("number", 100.0 * level))]));
    }
    details.push(p("detailsCoxNumerics"));
    (plain, details)
}
