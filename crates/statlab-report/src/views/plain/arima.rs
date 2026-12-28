//! In plain words and The details for ARIMA and Forecast with best ARIMA (P11), with the words of
//! their tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p, share};

words! {
    // The model's name.
    ariName: "ARIMA({p}, {d}, {q})", "ARIMA({p}, {d}, {q})";
    ariNameSeasonal: "ARIMA({p}, {d}, {q})({sp}, {sd}, {sq}) with a season of {s}", "ARIMA({p}, {d}, {q})({sp}, {sd}, {sq}) con temporada de {s}";
    // Tables.
    ariEstimates: "Estimates of {model}", "Estimaciones de {model}";
    ariTerm: "Term", "Término";
    ariCoef: "Coefficient", "Coeficiente";
    ariSe: "Std. error", "Error est.";
    ariT: "T", "T";
    ariP: "P", "P";
    ariAr: "AR {lag}", "AR {lag}";
    ariSar: "SAR {lag}", "SAR {lag}";
    ariMa: "MA {lag}", "MA {lag}";
    ariSma: "SMA {lag}", "SMA {lag}";
    ariConstant: "Constant", "Constante";
    ariMean: "Mean", "Media";
    ariMeanChange: "Mean of the differences", "Media de las diferencias";
    ariFit: "Model and fit", "Modelo y ajuste";
    ariItem: "Item", "Elemento";
    ariValue: "Value", "Valor";
    ariValues: "Values", "Valores";
    ariUsed: "Values after the differences", "Valores tras las diferencias";
    ariSs: "Sum of squares, SS", "Suma de cuadrados, SC";
    ariDf: "Degrees of freedom, DF", "Grados de libertad, GL";
    ariMs: "Mean square, MS", "Cuadrado medio, CM";
    ariSigma: "Standard deviation of the shocks, √MS", "Desviación estándar de los choques, √CM";
    ariLogLikelihood: "Log-likelihood", "Log-verosimilitud";
    ariBox: "Ljung-Box test of the residuals", "Prueba de Ljung-Box de los residuos";
    ariLag: "Lag", "Rezago";
    ariChiSquare: "Chi-square", "Chi-cuadrada";
    ariFreedom: "DF", "GL";
    ariCorrelations: "Correlations of the estimates", "Correlaciones de las estimaciones";
    ariForecasts: "Forecasts from period {origin}, with {level} limits", "Pronósticos desde el periodo {origin}, con límites del {level}";
    ariPeriod: "Period", "Periodo";
    ariForecast: "Forecast", "Pronóstico";
    ariLower: "Lower", "Inferior";
    ariUpper: "Upper", "Superior";
    ariActual: "Actual", "Real";
    ariPeriods: "Each period", "Cada periodo";
    ariFitted: "Fit", "Ajuste";
    ariResidual: "Residual", "Residuo";
    ariModels: "Models tried, the lowest {criterion} first", "Modelos probados, primero el de menor {criterion}";
    ariModel: "Model", "Modelo";
    ariYes: "Yes", "Sí";
    ariNo: "No", "No";
    ariNote: "Note", "Nota";
    ariChosen: "Chosen", "Elegido";
    ariNotFitted: "Could not be fitted", "No se pudo ajustar";
    ariHeldNote: "A root on the unit circle", "Una raíz en el círculo unitario";
    ariEdgeNote: "Better still at the edge, where its parts cancel", "Aún mejor en el borde, donde sus partes se cancelan";
    ariChosenHeld: "Chosen; a root on the unit circle", "Elegido; una raíz en el círculo unitario";
    ariChosenEdge: "Chosen; better still at the edge, where its parts cancel", "Elegido; aún mejor en el borde, donde sus partes se cancelan";
    // Charts.
    ariPlotTitle: "{model} for {name}", "{model} de {name}";
    ariPlotKey: "The data and the forecasts beyond the origin are solid lines; the one-step fits and the forecast limits are dashed.", "Los datos y los pronósticos después del origen son líneas continuas; los ajustes a un paso y los límites de pronóstico van con guiones.";
    ariFitsLine: "Fits", "Ajustes";
    ariForecastsLine: "Forecasts", "Pronósticos";
    ariLowerLine: "Lower limit", "Límite inferior";
    ariUpperLine: "Upper limit", "Límite superior";
    ariAcfTitle: "Autocorrelation of the residuals", "Autocorrelación de los residuos";
    ariPacfTitle: "Partial autocorrelation of the residuals", "Autocorrelación parcial de los residuos";
    // Glossary.
    ariTermModel: "ARIMA(p, d, q)(P, D, Q)", "ARIMA(p, d, q)(P, D, Q)";
    ariTermAr: "AR and SAR terms", "Términos AR y SAR";
    ariTermMa: "MA and SMA terms", "Términos MA y SMA";
    ariTermBox: "Ljung-Box test", "Prueba de Ljung-Box";
    ariTermCriteria: "AIC, AICc and BIC", "AIC, AICc y BIC";
    glossaryAriModel: "a model of a series by its own past: p autoregressive and q moving average terms on the series after d differences, with P, D and Q the same for the season.", "un modelo de una serie por su propio pasado: p términos autorregresivos y q de promedios móviles sobre la serie tras d diferencias, con P, D y Q lo mismo para la temporada.";
    glossaryAriAr: "how much of a past value (1, 2, … periods back, or whole seasons back) carries over into the next one.", "cuánto de un valor pasado (1, 2, … periodos atrás, o temporadas completas atrás) pasa al siguiente.";
    glossaryAriMa: "how much of a past shock, the part of a value the model did not expect, is still felt.", "cuánto de un choque pasado, la parte de un valor que el modelo no esperaba, se sigue sintiendo.";
    glossaryAriBox: "a test of whether the residuals still hold a pattern over several lags taken together; a small p-value says they do.", "una prueba de si los residuos aún guardan un patrón en varios rezagos juntos; un valor p pequeño dice que sí.";
    glossaryAriCriteria: "measures that weigh how closely a model fits against how many numbers it estimates; lower is better, among models with the same differences.", "medidas que sopesan qué tan de cerca ajusta un modelo contra cuántos números estima; menor es mejor, entre modelos con las mismas diferencias.";
    // Readings.
    ariReadTermsAll: "Every term differs from 0 at the 0.05 level.", "Todos los términos difieren de 0 al nivel de 0.05.";
    ariReadTermsSome: "Terms that do not differ from 0 at the 0.05 level: {terms}.", "Términos que no difieren de 0 al nivel de 0.05: {terms}.";
    ariReadBoxOk: "The residuals show no sign of a remaining pattern (Ljung-Box, smallest p-value {p}, at lag {lag}).", "Los residuos no muestran señal de un patrón restante (Ljung-Box, menor valor p {p}, en el rezago {lag}).";
    ariReadBoxBad: "The residuals still hold a pattern (Ljung-Box at lag {lag}, p-value {p}): the model misses part of it.", "Los residuos aún guardan un patrón (Ljung-Box en el rezago {lag}, valor p {p}): al modelo se le escapa una parte.";
    ariReadBest: "{model} has the lowest {criterion}, {value}, of the {count} models tried.", "{model} tiene el menor {criterion}, {value}, de los {count} modelos probados.";
    ariReadForecast: "For period {period} the forecast is {forecast}, with {level} limits from {lower} to {upper}.", "Para el periodo {period} el pronóstico es {forecast}, con límites del {level} de {lower} a {upper}.";
    ariReadHeld: "A root of {parts} lies on the unit circle, which usually means one difference too many.", "Una raíz de {parts} está en el círculo unitario, lo que suele indicar una diferencia de más.";

    // In plain words.
    plainAriIntro: "This guesses what comes next in {name} from the series' own past, the way you might guess tomorrow's weather from today's. From the {n} values it learned how far recent values carry over into the next one and how long a surprise goes on being felt.", "Esto adivina qué sigue en {name} a partir del propio pasado de la serie, como podrías adivinar el clima de mañana por el de hoy. De los {n} valores aprendió cuánto pasan los valores recientes al siguiente y cuánto tiempo se sigue sintiendo una sorpresa.";
    plainAriBare: "This guesses what comes next in {name} from its {n} values with the simplest model there is: it learns no tie between a value and the ones before it, and takes each value as a fresh draw around one average.", "Esto adivina qué sigue en {name} a partir de sus {n} valores con el modelo más simple que hay: no aprende ningún lazo entre un valor y los anteriores, y toma cada valor como un sorteo nuevo alrededor de un promedio.";
    plainAriBareChange: "This guesses what comes next in {name} from its {n} values with the simplest model of a wandering series: each change is a fresh draw, so the best guess for the next value starts from the last one.", "Esto adivina qué sigue en {name} a partir de sus {n} valores con el modelo más simple de una serie que deambula: cada cambio es un sorteo nuevo, así que la mejor adivinanza del siguiente valor parte del último.";
    plainAriDiff: "It works with the change from each value to the next, so a series that wanders up or down is no obstacle.", "Trabaja con el cambio de cada valor al siguiente, así que una serie que deambula hacia arriba o hacia abajo no es obstáculo.";
    plainAriDiffTwice: "It works with the changes of the changes from one value to the next, so even a trend that bends is no obstacle.", "Trabaja con los cambios de los cambios de un valor al siguiente, así que ni una tendencia que se curva es obstáculo.";
    plainAriSeason: "It first compares each value with the one {s} periods before, which takes out the pattern that repeats every {s} periods.", "Primero compara cada valor con el de {s} periodos antes, lo que quita el patrón que se repite cada {s} periodos.";
    plainAriCarry: "What it learned is simple: when a value strays from the usual, about {share}% of the gap is still there one period later.", "Lo que aprendió es simple: cuando un valor se aparta de lo usual, cerca del {share}% de la distancia sigue ahí un periodo después.";
    plainAriCarryChange: "What it learned is simple: about {share}% of each change carries over into the next one.", "Lo que aprendió es simple: cerca del {share}% de cada cambio pasa al siguiente.";
    plainAriSwing: "What it learned is simple: a value above the usual tends to be followed by one below it, and the other way round.", "Lo que aprendió es simple: a un valor por encima de lo usual suele seguirle uno por debajo, y al revés.";
    plainAriSwingChange: "What it learned is simple: a rise tends to be followed by a fall, and the other way round.", "Lo que aprendió es simple: a una subida suele seguirle una bajada, y al revés.";
    plainAriOneMatters: "That tie to the past stands out from luck: without one, an estimate this strong would turn up {chance}.", "Ese lazo con el pasado sobresale del azar: sin él, una estimación tan fuerte aparecería {chance}.";
    plainAriOneLuck: "But that tie to the past could be luck: without one, an estimate this strong would still turn up {chance}.", "Pero ese lazo con el pasado podría ser azar: sin él, una estimación tan fuerte aparecería de todos modos {chance}.";
    plainAriTieMatters: "The one tie to the past it uses stands out from luck: without it, an estimate this strong would turn up {chance}.", "El único lazo con el pasado que usa sobresale del azar: sin él, una estimación tan fuerte aparecería {chance}.";
    plainAriTieLuck: "The one tie to the past it uses could be luck: without it, an estimate this strong would still turn up {chance}, so a simpler model may do as well.", "El único lazo con el pasado que usa podría ser azar: sin él, una estimación tan fuerte aparecería de todos modos {chance}, así que un modelo más simple puede servir igual.";
    plainAriAllMatter: "Each of the {k} ties to the past it uses stands out from luck: without the tie, an estimate that strong would turn up less than 5 times in 100.", "Cada uno de los {k} lazos con el pasado que usa sobresale del azar: sin el lazo, una estimación tan fuerte aparecería menos de 5 veces en 100.";
    plainAriSomeMatter: "Luck does not explain {s} of the {k} ties to the past it uses: without a tie, an estimate that strong would turn up less than 5 times in 100. The rest could be luck, so a simpler model may do as well.", "El azar no explica {s} de los {k} lazos con el pasado que usa: sin un lazo, una estimación tan fuerte aparecería menos de 5 veces en 100. El resto podría ser azar, así que un modelo más simple puede servir igual.";
    plainAriNoneMatter: "None of the {k} ties to the past it uses stands out from luck, so there may be little memory here to learn from, and a simpler model may do as well.", "Ninguno de los {k} lazos con el pasado que usa sobresale del azar, así que puede haber poca memoria de la cual aprender, y un modelo más simple puede servir igual.";
    plainAriMiss: "Looking back, its guesses one period ahead missed by about {sigma} in a typical period, in the units of the data.", "En retrospectiva, sus adivinanzas de un periodo adelante fallaron por unas {sigma} en un periodo típico, en las unidades de los datos.";
    plainAriClean: "What it leaves unexplained shows no sign of a pattern still to learn: luck alone would leave one at least this strong {chance}.", "Lo que deja sin explicar no muestra señal de un patrón por aprender: el puro azar dejaría uno al menos así de fuerte {chance}.";
    plainAriPattern: "But what it leaves unexplained still holds a pattern over {lag} periods: luck alone would leave one this strong {chance}. So the model misses part of how the series works, and its ranges may look surer than they are.", "Pero lo que deja sin explicar aún guarda un patrón a lo largo de {lag} periodos: el puro azar dejaría uno así de fuerte {chance}. Así que al modelo se le escapa parte de cómo funciona la serie, y sus rangos pueden parecer más seguros de lo que son.";
    plainAriShort: "The series is too short to check whether what the model leaves unexplained still holds a pattern.", "La serie es demasiado corta para revisar si lo que el modelo deja sin explicar aún guarda un patrón.";
    plainAriHeldDiff: "One warning: the fit ran to the very edge of what such a model can be, which usually means the series was compared with its past once too often. Run it again with one difference fewer and compare.", "Una advertencia: el ajuste llegó al borde mismo de lo que un modelo así puede ser, lo que suele indicar que la serie se comparó con su pasado una vez de más. Córrelo de nuevo con una diferencia menos y compara.";
    plainAriHeldDrift: "One warning: the fit ran to the very edge of what such a model can be. The changes average {drift}, clearly not zero, and this model has no room for a steady climb or fall, so that is the likely reason. Run it again with a constant and compare.", "Una advertencia: el ajuste llegó al borde mismo de lo que un modelo así puede ser. Los cambios promedian {drift}, claramente distinto de cero, y este modelo no deja lugar para una subida o bajada constante, así que esa es la razón probable. Córrelo de nuevo con una constante y compara.";
    plainAriDrift: "One warning: the changes average {drift}, clearly not zero, and this model has no room for a steady climb or fall, so it bends its other parts to follow one and its forecasts may miss it. Run it again with a constant and compare.", "Una advertencia: los cambios promedian {drift}, claramente distinto de cero, y este modelo no deja lugar para una subida o bajada constante, así que tuerce sus otras partes para seguirla y sus pronósticos pueden no verla. Córrelo de nuevo con una constante y compara.";
    plainAriHeld: "One warning: the fit ran to the very edge of what such a model can be, which usually means it has more terms than the data can pin down. Run it again with a term less and compare.", "Una advertencia: el ajuste llegó al borde mismo de lo que un modelo así puede ser, lo que suele indicar que tiene más términos de los que los datos pueden fijar. Córrelo de nuevo con un término menos y compara.";
    plainAriEdge: "One warning: the fit would go on improving as two parts of the model grow alike and cancel each other, a sign of more terms than the data can pin down. What is shown is the best model short of that, and a simpler one is worth trying.", "Una advertencia: el ajuste seguiría mejorando mientras dos partes del modelo se parecen cada vez más y se cancelan, señal de más términos de los que los datos pueden fijar. Lo que se muestra es el mejor modelo antes de eso, y vale la pena probar uno más simple.";
    plainAriApart: "One warning: two parts of the model nearly cancel each other, so their own numbers mean little; a model without that pair would say almost the same.", "Una advertencia: dos partes del modelo casi se cancelan, así que sus números por separado dicen poco; un modelo sin ese par diría casi lo mismo.";
    plainAriSlow: "The pull back to the usual level is very weak, so this series comes close to wandering freely; a model of its changes from one value to the next (one difference more) may describe it better.", "El regreso al nivel usual es muy débil, así que esta serie casi deambula libremente; un modelo de sus cambios de un valor al siguiente (una diferencia más) puede describirla mejor.";
    plainAriSlowSeason: "The pattern of each season hardly fades from one cycle to the next, so a model that compares each value with the same period a cycle before (one seasonal difference more) may describe it better.", "El patrón de cada temporada casi no se desvanece de un ciclo al siguiente, así que un modelo que compare cada valor con el mismo periodo un ciclo antes (una diferencia estacional más) puede describirla mejor.";
    plainAriRival: "Another set of numbers fits these data almost as well, so do not read much into the terms themselves; more data would settle it.", "Otro conjunto de números ajusta estos datos casi igual de bien, así que no leas demasiado en los términos mismos; más datos lo resolverían.";
    plainAriNoForecasts: "No forecasts were asked for; ask for some to see where the series is heading.", "No se pidieron pronósticos; pide algunos para ver hacia dónde va la serie.";
    plainAriForecasts: "From period {origin} it forecasts the next {count} periods.", "Desde el periodo {origin} pronostica los siguientes {count} periodos.";
    plainAriForecastOne: "From period {origin} it forecasts the next period.", "Desde el periodo {origin} pronostica el periodo siguiente.";
    plainAriLast: "For period {period} it expects {forecast}, and if the model is right the range from {lower} to {upper} should catch the actual value about {share} times.", "Para el periodo {period} espera {forecast}, y si el modelo es correcto el rango de {lower} a {upper} debería atrapar el valor real unas {share} veces.";
    plainAriWiden: "The ranges grow with the distance, and they suppose the past carries on: a new product, a lost customer or a repaired machine would break them.", "Los rangos crecen con la distancia, y suponen que el pasado sigue: un producto nuevo, un cliente perdido o una máquina reparada los rompería.";
    plainAriTested: "The forecasts start before the last value, so the {count} values after period {origin} show how they would have done: the ranges catch {inside} of them.", "Los pronósticos empiezan antes del último valor, así que los {count} valores después del periodo {origin} muestran cómo les habría ido: los rangos atrapan {inside} de ellos.";
    plainAriTestedOneIn: "The forecasts start one period before the last value, and that value falls inside its range.", "Los pronósticos empiezan un periodo antes del último valor, y ese valor cae dentro de su rango.";
    plainAriTestedOneOut: "The forecasts start one period before the last value, and that value falls outside its range.", "Los pronósticos empiezan un periodo antes del último valor, y ese valor cae fuera de su rango.";
    plainAriNext: "Next: compare each new value with its forecast as it arrives, and fit the model again when values start falling outside their ranges.", "Siguiente: compara cada valor nuevo con su pronóstico cuando llegue, y vuelve a ajustar el modelo cuando los valores empiecen a caer fuera de sus rangos.";
    plainAriNextPattern: "Next: try one term more, or let Forecast with best ARIMA look for a better model, before relying on the forecasts.", "Siguiente: prueba un término más, o deja que Pronóstico con el mejor ARIMA busque un modelo mejor, antes de confiar en los pronósticos.";
    plainAriNextPatternBest: "Next: raise the limits of the search, or check the plot for a jump or a change of pace that no such model can learn, before relying on the forecasts.", "Siguiente: sube los límites de la búsqueda, o revisa en la gráfica si hay un salto o un cambio de ritmo que ningún modelo así puede aprender, antes de confiar en los pronósticos.";
    plainBestIntro: "There are many ways to guess a series from its own past. This tried {count} of them on the {n} values of {name} and kept the one with the best balance between following the past closely and staying simple, since every extra tie to the past counts against a model unless it earns its place.", "Hay muchas formas de adivinar una serie por su propio pasado. Esto probó {count} de ellas en los {n} valores de {name} y se quedó con la de mejor equilibrio entre seguir el pasado de cerca y ser simple, pues cada lazo adicional con el pasado cuenta en contra de un modelo si no se gana su lugar.";
    plainBestOne: "Only one model lay within the limits given, so there was nothing to choose from.", "Solo un modelo quedaba dentro de los límites dados, así que no había de dónde elegir.";
    plainBestNear: "{near} of the others come almost as close, so the data do not settle which one is right; do not read much into the exact form of the one kept.", "{near} de los demás quedan casi igual de cerca, así que los datos no deciden cuál es el correcto; no leas demasiado en la forma exacta del elegido.";
    plainBestNearOne: "One other comes almost as close, so the data do not settle which of the two is right; do not read much into the exact form of the one kept.", "Otro queda casi igual de cerca, así que los datos no deciden cuál de los dos es el correcto; no leas demasiado en la forma exacta del elegido.";
    plainBestClear: "None of the others comes close to it.", "Ninguno de los demás queda cerca.";
    plainBestFailed: "The table names the models that could not be fitted.", "La tabla nombra los modelos que no se pudieron ajustar.";

    // The details.
    detailsAriModel: "{model}, for wₜ = (1 − B)ᵈ(1 − Bˢ)ᴰyₜ with B the step back: φ(B)Φ(Bˢ)(wₜ − μ) = θ(B)Θ(Bˢ)aₜ, φ(B) = 1 − φ₁B − … and θ(B) = 1 − θ₁B − … (Box, Jenkins, Reinsel and Ljung, Time Series Analysis, 5th ed.). Moving average terms are subtracted, as in common quality software; R and statsmodels print them with the opposite sign.", "{model}, para wₜ = (1 − B)ᵈ(1 − Bˢ)ᴰyₜ con B el paso atrás: φ(B)Φ(Bˢ)(wₜ − μ) = θ(B)Θ(Bˢ)aₜ, φ(B) = 1 − φ₁B − … y θ(B) = 1 − θ₁B − … (Box, Jenkins, Reinsel y Ljung, Time Series Analysis, 5.ª ed.). Los términos de promedios móviles se restan, como en el software de calidad habitual; R y statsmodels los muestran con el signo opuesto.";
    detailsAriConstant: "The constant is μ·φ(1)·Φ(1) = {constant}, with μ̂ = {mean} the mean of wₜ.", "La constante es μ·φ(1)·Φ(1) = {constant}, con μ̂ = {mean} la media de wₜ.";
    detailsAriLikelihood: "Fitted by exact Gaussian maximum likelihood on the {m} values the differences leave: −2 ln L = m ln(2πσ²) + ln|Ω| + S/σ², with ln|Ω| = Σ ln Vₜ and S = Σ eₜ²/Vₜ from the one-step prediction errors eₜ and their variances σ²Vₜ (a Kalman filter in Morf, Sidhu and Kailath's form), μ and σ² at their own best, by Newton's method on exact derivatives from several starts over stationary, invertible models: ln L = {logL}. Common quality software's ARIMA command minimizes a sum of squares with back-forecasts instead; Least squares comes close to it.", "Ajustado por máxima verosimilitud gaussiana exacta sobre los {m} valores que dejan las diferencias: −2 ln L = m ln(2πσ²) + ln|Ω| + S/σ², con ln|Ω| = Σ ln Vₜ y S = Σ eₜ²/Vₜ de los errores de predicción a un paso eₜ y sus varianzas σ²Vₜ (un filtro de Kalman en la forma de Morf, Sidhu y Kailath), μ y σ² en su propio óptimo, por el método de Newton con derivadas exactas desde varios inicios sobre modelos estacionarios e invertibles: ln L = {logL}. El comando ARIMA del software de calidad habitual minimiza una suma de cuadrados con pronósticos hacia atrás; Mínimos cuadrados se le acerca.";
    detailsAriLeastSquares: "Fitted by unconditional least squares on the {m} values the differences leave: S = Σ eₜ²/Vₜ, the one-step prediction errors over their own variance ratios, at its lowest point inside the invertible models. S is exact here, where common quality software approaches it by forecasting back before the first value. Maximum likelihood, the default, also counts ln|Ω| = Σ ln Vₜ, which matters most in short series and near the unit circle; without it there is no AIC.", "Ajustado por mínimos cuadrados incondicionales sobre los {m} valores que dejan las diferencias: S = Σ eₜ²/Vₜ, los errores de predicción a un paso entre sus propias razones de varianza, en su punto más bajo dentro de los modelos invertibles. Aquí S es exacta, mientras que el software de calidad habitual se le acerca pronosticando hacia atrás del primer valor. La máxima verosimilitud, el método por defecto, también cuenta ln|Ω| = Σ ln Vₜ, que importa sobre todo en series cortas y cerca del círculo unitario; sin ella no hay AIC.";
    detailsAriErrors: "MS = S/(m − {k}) = {ms} on {df} degrees of freedom, so a shock has a standard deviation of about √MS = {sigma}. Standard errors come from the second derivatives at the peak (the observed information); t = coefficient/standard error on {df} degrees of freedom holds approximately, better the longer the series.", "CM = S/(m − {k}) = {ms} con {df} grados de libertad, así que un choque tiene una desviación estándar de cerca de √CM = {sigma}. Los errores estándar salen de las segundas derivadas en el pico (la información observada); t = coeficiente/error estándar con {df} grados de libertad vale de forma aproximada, mejor cuanto más larga la serie.";
    detailsAriCriteria: "AIC = −2 ln L + 2c = {aic}, AICc = AIC + 2c(c + 1)/(m − c − 1) = {aicc} and BIC = −2 ln L + c ln m = {bic}, with c = {c} numbers estimated, σ² among them. They compare models with the same differences only.", "AIC = −2 ln L + 2c = {aic}, AICc = AIC + 2c(c + 1)/(m − c − 1) = {aicc} y BIC = −2 ln L + c ln m = {bic}, con c = {c} números estimados, σ² entre ellos. Solo comparan modelos con las mismas diferencias.";
    detailsAriCriteriaShort: "AIC = −2 ln L + 2c = {aic} and BIC = −2 ln L + c ln m = {bic}, with c = {c} numbers estimated, σ² among them; the series is too short for AICc, which needs m > c + 1.", "AIC = −2 ln L + 2c = {aic} y BIC = −2 ln L + c ln m = {bic}, con c = {c} números estimados, σ² entre ellos; la serie es demasiado corta para el AICc, que necesita m > c + 1.";
    detailsAriResiduals: "The residuals are eₜ/√Vₜ, so that all have the shocks' own spread; the fits are the one-step predictions themselves.", "Los residuos son eₜ/√Vₜ, para que todos tengan la dispersión de los choques; los ajustes son las predicciones a un paso mismas.";
    detailsAriBox: "Ljung and Box's (Biometrika 65, 1978) Q = m(m + 2)·Σₖ rₖ²/(m − k) on the residuals, against chi-square on the lag less {terms} degrees of freedom, {terms} the number of autoregressive and moving average terms; common quality software takes one more off for a constant.", "La Q de Ljung y Box (Biometrika 65, 1978) = m(m + 2)·Σₖ rₖ²/(m − k) sobre los residuos, contra ji cuadrada con el rezago menos {terms} grados de libertad, {terms} el número de términos autorregresivos y de promedios móviles; el software de calidad habitual quita uno más por la constante.";
    detailsAriRoots: "Largest inverse roots by modulus, where 1 is the unit circle: {roots}.", "Mayores raíces inversas por módulo, donde 1 es el círculo unitario: {roots}.";
    detailsAriRootAr: "autoregressive {x}", "autorregresiva {x}";
    detailsAriRootSar: "seasonal autoregressive {x}", "autorregresiva estacional {x}";
    detailsAriRootMa: "moving average {x}", "de promedios móviles {x}";
    detailsAriRootSma: "seasonal moving average {x}", "de promedios móviles estacional {x}";
    detailsAriPartAr: "the autoregressive part", "la parte autorregresiva";
    detailsAriPartSar: "the seasonal autoregressive part", "la parte autorregresiva estacional";
    detailsAriPartMa: "the moving average part", "la parte de promedios móviles";
    detailsAriPartSma: "the seasonal moving average part", "la parte de promedios móviles estacional";
    detailsAriHeld: "The likelihood peaks with a root of {parts} on the unit circle. It is held there, without a standard error, while the others' are worked out. After differences this usually means one too many (Plosser and Schwert, Journal of Econometrics 6, 1977).", "La verosimilitud alcanza su pico con una raíz de {parts} en el círculo unitario. Se mantiene ahí, sin error estándar, mientras se calculan los demás. Tras diferenciar suele indicar una diferencia de más (Plosser y Schwert, Journal of Econometrics 6, 1977).";
    detailsAriEdge: "The criterion goes lower still toward the edge where an autoregressive and a moving average root meet on the unit circle, where no model of these orders is best; the estimates are the best peak inside.", "El criterio baja aún más hacia el borde donde una raíz autorregresiva y una de promedios móviles se encuentran en el círculo unitario, donde ningún modelo de estos órdenes es el mejor; las estimaciones son el mejor pico interior.";
    detailsAriApart: "An autoregressive and a moving average inverse root lie only {apart} apart: they nearly cancel, so the likelihood is almost flat along that pair and their standard errors understate the doubt.", "Una raíz inversa autorregresiva y una de promedios móviles están a solo {apart} de distancia: casi se cancelan, así que la verosimilitud es casi plana a lo largo de ese par y sus errores estándar subestiman la duda.";
    detailsAriRival: "The search found {peaks} peaks; the second stands {rival} below the first in ln L, so the likelihood has another set of estimates almost as good.", "La búsqueda encontró {peaks} picos; el segundo queda {rival} por debajo del primero en ln L, así que la verosimilitud tiene otro conjunto de estimaciones casi igual de bueno.";
    detailsAriForecast: "The forecasts are the best predictions given the values up to period {origin}, summed back through the differences, within ± z·√(MS·vₕ): z = {z} for {level}, vₕ the exact variance of the h-step error over σ² for this length of series. They take the model as known, so the doubt in its coefficients is left out, and the shocks as normal.", "Los pronósticos son las mejores predicciones dados los valores hasta el periodo {origin}, sumados de vuelta a través de las diferencias, dentro de ± z·√(CM·vₕ): z = {z} para el {level}, vₕ la varianza exacta del error a h pasos entre σ² para este largo de serie. Toman el modelo como conocido, así que dejan fuera la duda en sus coeficientes, y los choques como normales.";
    detailsBestSearch: "Every model with p up to {p}, q up to {q}, P up to {sp} and Q up to {sq}, at most {most} terms in all, on the same differences ({count} models), each fitted by exact maximum likelihood; a larger model also starts from the smaller ones' estimates, so it never fits worse unless its best lies at the edge. The lowest {criterion} is {value}.", "Todos los modelos con p hasta {p}, q hasta {q}, P hasta {sp} y Q hasta {sq}, a lo más {most} términos en total, sobre las mismas diferencias ({count} modelos), cada uno ajustado por máxima verosimilitud exacta; un modelo mayor también parte de las estimaciones de los menores, así que nunca ajusta peor salvo que su óptimo esté en el borde. El menor {criterion} es {value}.";
    detailsBestSecond: "The next is {model}, {gap} above; models within about 2 of the lowest have much the same support (Burnham and Anderson, Model Selection and Multimodel Inference, 2nd ed., 2002).", "El siguiente es {model}, {gap} por encima; los modelos a no más de unas 2 unidades del menor tienen casi el mismo respaldo (Burnham y Anderson, Model Selection and Multimodel Inference, 2.ª ed., 2002).";
    detailsBestCaution: "Its p-values and limits take the model as if it had been chosen in advance, so they look surer than they are.", "Sus valores p y límites toman el modelo como si se hubiera elegido de antemano, así que parecen más seguros de lo que son.";
    detailsBestTwice: "With two differences or more no model has a constant, which would make a trend that bends for ever.", "Con dos diferencias o más ningún modelo lleva constante, que haría una tendencia que se curva para siempre.";
}

/// How near the unit circle an autoregressive root is before the plain words speak of it, how close
/// two roots are said to cancel, and how close a second peak or a second model is almost as good.
const SLOW: f64 = 0.95;
const CLOSE: f64 = 0.1;
const RIVAL: f64 = 1.0;
const NEAR: f64 = 2.0;

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn sig(value: &Value) -> Value {
    num("sig6", f(value))
}

fn count(value: &Value) -> Value {
    num("count", f(value))
}

/// A forecast and its limits, to two digits past the first of their half-width.
fn forecast_numbers(row: &Value) -> [(&'static str, Value); 3] {
    let [forecast, lower, upper] = ["forecast", "lower", "upper"].map(|key| f(&row[key]));
    let largest = forecast.abs().max(lower.abs()).max(upper.abs());
    let share = largest / ((upper - lower) / 2.0);
    let digits = if share.is_finite() && share > 0.0 { (share.log10().ceil() + 2.0).clamp(3.0, 12.0) } else { 6.0 };
    // The formats stop at nine digits; a series far from 0 takes decimals instead.
    let decimals = digits - 1.0 - largest.log10().floor();
    let format =
        if digits > 9.0 && largest < 1e15 { format!("fixed{}", decimals.clamp(0.0, 9.0)) } else { format!("sig{}", digits.min(9.0)) };
    [("forecast", num(&format, forecast)), ("lower", num(&format, lower)), ("upper", num(&format, upper))]
}

/// The number of a model's terms.
fn terms(value: &Value) -> f64 {
    ["ar", "ma", "seasonalAr", "seasonalMa"].iter().map(|key| f(&value[*key])).sum()
}

/// A model's name, with the differences and season of `of`.
pub fn model_name(value: &Value, of: &Value) -> Value {
    let mut values = vec![("p", count(&value["ar"])), ("d", count(&of["difference"])), ("q", count(&value["ma"]))];
    let seasonal = f(&value["seasonalAr"]) + f(&of["seasonalDifference"]) + f(&value["seasonalMa"]) > 0.0;
    if !seasonal {
        return m("ariName", &values);
    }
    values.extend([
        ("sp", count(&value["seasonalAr"])),
        ("sd", count(&of["seasonalDifference"])),
        ("sq", count(&value["seasonalMa"])),
        ("s", count(&of["period"])),
    ]);
    m("ariNameSeasonal", &values)
}

/// A term's name in the tables.
pub fn term_name(row: &Value, differenced: bool) -> Value {
    let lag = [("lag", count(&row["lag"]))];
    match row["kind"].as_str() {
        Some("ar") => m("ariAr", &lag),
        Some("sar") => m("ariSar", &lag),
        Some("ma") => m("ariMa", &lag),
        Some("sma") => m("ariSma", &lag),
        Some("constant") => p("ariConstant"),
        _ if differenced => p("ariMeanChange"),
        _ => p("ariMean"),
    }
}

/// A criterion's own name.
pub fn criterion_name(key: &str) -> Value {
    json!(match key {
        "aic" => "AIC",
        "bic" => "BIC",
        _ => "AICc",
    })
}

fn differenced(value: &Value) -> bool {
    f(&value["difference"]) + f(&value["seasonalDifference"]) > 0.0
}

/// The rows of the estimates that are ties to the past, with a p-value.
fn ties(value: &Value) -> Vec<&Value> {
    let rows = value["estimates"].as_array().map(Vec::as_slice).unwrap_or_default();
    rows.iter().filter(|row| !matches!(row["kind"].as_str(), Some("constant" | "mean")) && row["p"].is_number()).collect()
}

/// The Ljung-Box row with the smallest p-value.
fn worst_box(value: &Value) -> Option<&Value> {
    value["ljungBox"].as_array()?.iter().min_by(|a, b| f(&a["p"]).total_cmp(&f(&b["p"])))
}

/// The models tried but the one kept, by their criterion: (criterion, model).
fn others(value: &Value) -> Vec<(f64, &Value)> {
    let key = value["criterion"].as_str().unwrap_or("aicc");
    let best = value["best"].as_u64().map(|b| b as usize);
    let models = value["models"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut out: Vec<(f64, &Value)> = models
        .iter()
        .enumerate()
        .filter(|(i, model)| Some(*i) != best && model[key].is_number())
        .map(|(_, model)| (f(&model[key]), model))
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// The mean of the differenced series when the model has no constant and that mean is clearly not 0:
/// more than 4 of its standard errors, Newey and West's (or the plain ones where larger), which
/// wrongly finds a drift in fewer than 1 in 100 series whose changes carry over by half.
fn drift(value: &Value, actual: &dyn Fn(usize) -> Option<f64>) -> Option<f64> {
    if value["constant"] == json!(true) {
        return None;
    }
    let first = value["first"].as_u64().unwrap_or(0) as usize;
    let mut w: Vec<f64> = (1..=value["n"].as_u64()? as usize).map(|i| actual(first + i)).collect::<Option<_>>()?;
    let (d, seasonal) = (value["difference"].as_u64()? as usize, value["seasonalDifference"].as_u64()? as usize);
    let period = value["period"].as_u64().unwrap_or(1) as usize;
    for lag in std::iter::repeat_n(1, d).chain(std::iter::repeat_n(period, seasonal)) {
        w = (lag..w.len()).map(|i| w[i] - w[i - lag]).collect();
    }
    let n = w.len() as f64;
    if w.len() < 10 {
        return None;
    }
    let mean = w.iter().sum::<f64>() / n;
    let shared = |lag: usize| (lag..w.len()).map(|i| (w[i] - mean) * (w[i - lag] - mean)).sum::<f64>() / n;
    let lags = (4.0 * (n / 100.0).powf(2.0 / 9.0)) as usize;
    let long: f64 = shared(0) + (1..=lags).map(|lag| 2.0 * (1.0 - lag as f64 / (lags + 1) as f64) * shared(lag)).sum::<f64>();
    let se = (long.max(shared(0)) / n).sqrt();
    (mean.abs() > 4.0 * se).then_some(mean)
}

fn held_parts(value: &Value) -> Vec<Value> {
    let held = value["held"].as_array().map(Vec::as_slice).unwrap_or_default();
    held.iter()
        .map(|part| {
            p(match part.as_str() {
                Some("ar") => "detailsAriPartAr",
                Some("sar") => "detailsAriPartSar",
                Some("ma") => "detailsAriPartMa",
                _ => "detailsAriPartSma",
            })
        })
        .collect()
}

/// The readings beneath the tables.
pub fn arima_readings(value: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(key) = value["criterion"].as_str() {
        out.push(m(
            "ariReadBest",
            &[
                ("model", model_name(value, value)),
                ("criterion", criterion_name(key)),
                ("value", num("fixed3", f(&value[key]))),
                ("count", num("count", value["models"].as_array().map_or(0, Vec::len) as f64)),
            ],
        ));
    }
    let ties = ties(value);
    let weak: Vec<Value> = ties.iter().filter(|row| f(&row["p"]) >= 0.05).map(|row| term_name(row, false)).collect();
    if !weak.is_empty() {
        out.push(m("ariReadTermsSome", &[("terms", list(weak))]));
    } else if !ties.is_empty() {
        out.push(p("ariReadTermsAll"));
    }
    let held = held_parts(value);
    if !held.is_empty() {
        out.push(m("ariReadHeld", &[("parts", list(held))]));
    }
    if let Some(row) = worst_box(value) {
        let key = if f(&row["p"]) < 0.05 { "ariReadBoxBad" } else { "ariReadBoxOk" };
        out.push(m(key, &[("p", num("p", f(&row["p"]))), ("lag", count(&row["lag"]))]));
    }
    if let Some(last) = value["forecasts"].as_array().and_then(|rows| rows.last()) {
        let mut words = vec![("period", count(&last["period"])), ("level", num("percent", f(&value["confidence"])))];
        words.extend(forecast_numbers(last));
        out.push(m("ariReadForecast", &words));
    }
    out
}

/// In plain words and The details of either command; `actual` gives a row's own value.
pub fn arima_story(name: &Value, value: &Value, actual: &dyn Fn(usize) -> Option<f64>) -> (Vec<Value>, Vec<Value>) {
    let best = value["models"].is_array();
    let k = terms(value);
    let changes = differenced(value);
    let mut plain = Vec::new();

    // What it does, and what it learned.
    let n = count(&value["n"]);
    if best {
        let models = value["models"].as_array().map_or(0, Vec::len);
        let failed = value["models"].as_array().is_some_and(|rows| rows.iter().any(|row| !row["logLikelihood"].is_number()));
        let mut opening = vec![m("plainBestIntro", &[("count", num("count", models as f64)), ("n", n.clone()), ("name", name.clone())])];
        if models == 1 {
            opening = vec![p("plainBestOne")];
        } else {
            let least = f(&value[value["criterion"].as_str().unwrap_or("aicc")]);
            let near = others(value).iter().filter(|(x, _)| *x < least + NEAR).count();
            opening.push(match near {
                0 => p("plainBestClear"),
                1 => p("plainBestNearOne"),
                _ => m("plainBestNear", &[("near", num("count", near as f64))]),
            });
        }
        if failed {
            opening.push(p("plainBestFailed"));
        }
        plain.push(join(opening));
    }
    let intro = if k > 0.0 {
        "plainAriIntro"
    } else if changes {
        "plainAriBareChange"
    } else {
        "plainAriBare"
    };
    let mut opening = vec![m(intro, &[("name", name.clone()), ("n", n)])];
    if f(&value["seasonalDifference"]) > 0.0 {
        opening.push(m("plainAriSeason", &[("s", count(&value["period"]))]));
    }
    match f(&value["difference"]) {
        d if d >= 2.0 => opening.push(p("plainAriDiffTwice")),
        d if d >= 1.0 && k > 0.0 => opening.push(p("plainAriDiff")),
        _ => {}
    }
    plain.push(join(opening));
    let ties = ties(value);
    let mut learned = Vec::new();
    let one = &value["estimates"][0];
    if k == 1.0 && one["kind"] == json!("ar") {
        let phi = f(&one["estimate"]);
        learned.push(match (phi > 0.0, changes) {
            (true, false) => m("plainAriCarry", &[("share", num("sig2", 100.0 * phi))]),
            (true, true) => m("plainAriCarryChange", &[("share", num("sig2", 100.0 * phi))]),
            (false, false) => p("plainAriSwing"),
            (false, true) => p("plainAriSwingChange"),
        });
    }
    let strong = ties.iter().filter(|row| f(&row["p"]) < 0.05).count();
    let all = [("k", num("count", ties.len() as f64)), ("s", num("count", strong as f64))];
    match (ties.len(), strong) {
        (0, _) => {}
        (1, s) => {
            let key = match (learned.is_empty(), s == 1) {
                (false, true) => "plainAriOneMatters",
                (false, false) => "plainAriOneLuck",
                (true, true) => "plainAriTieMatters",
                (true, false) => "plainAriTieLuck",
            };
            learned.push(m(key, &[("chance", chance(f(&ties[0]["p"])))]));
        }
        (_, 0) => learned.push(m("plainAriNoneMatter", &all[..1])),
        (n, s) if n == s => learned.push(m("plainAriAllMatter", &all[..1])),
        _ => learned.push(m("plainAriSomeMatter", &all)),
    }
    learned.push(m("plainAriMiss", &[("sigma", num("sig3", f(&value["sigma"])))]));
    plain.push(join(learned));

    // What is left, and what to be wary of.
    let left = worst_box(value);
    let pattern = left.is_some_and(|row| f(&row["p"]) < 0.05);
    let mut checks = vec![match left {
        None => p("plainAriShort"),
        Some(row) if pattern => m("plainAriPattern", &[("lag", count(&row["lag"])), ("chance", chance(f(&row["p"])))]),
        Some(row) => m("plainAriClean", &[("chance", chance(f(&row["p"])))]),
    }];
    let held = held_parts(value);
    let edge = value["edge"] == json!(true);
    let apart = ["plain", "seasonal"].iter().map(|key| f(&value["apart"][*key])).fold(f64::INFINITY, f64::min);
    let rival = value["rival"].as_f64().is_some_and(|r| r < RIVAL);
    let drift = changes.then(|| drift(value, actual)).flatten();
    if !held.is_empty() {
        checks.push(match drift {
            Some(drift) => m("plainAriHeldDrift", &[("drift", num("sig3", drift))]),
            None => p(if changes { "plainAriHeldDiff" } else { "plainAriHeld" }),
        });
    } else if let Some(drift) = drift {
        checks.push(m("plainAriDrift", &[("drift", num("sig3", drift))]));
    } else if edge {
        checks.push(p("plainAriEdge"));
    } else if apart < CLOSE {
        checks.push(p("plainAriApart"));
    }
    // A drift the model has no room for passes for a pull that hardly fades.
    let fades = drift.is_none();
    if fades && f(&value["roots"]["ar"]) >= SLOW {
        checks.push(p("plainAriSlow"));
    } else if fades && f(&value["roots"]["sar"]) >= SLOW {
        checks.push(p("plainAriSlowSeason"));
    }
    if rival {
        checks.push(p("plainAriRival"));
    }
    plain.push(join(checks));

    // The forecasts.
    let forecasts = value["forecasts"].as_array().map(Vec::as_slice).unwrap_or_default();
    let origin = count(&value["origin"]);
    let confidence = f(&value["confidence"]);
    if let Some(last) = forecasts.last() {
        let mut parts = vec![if forecasts.len() == 1 {
            m("plainAriForecastOne", &[("origin", origin.clone())])
        } else {
            m("plainAriForecasts", &[("origin", origin.clone()), ("count", num("count", forecasts.len() as f64))])
        }];
        let mut words = vec![("period", count(&last["period"])), ("share", share(confidence))];
        words.extend(forecast_numbers(last));
        parts.push(m("plainAriLast", &words));
        parts.push(p("plainAriWiden"));
        let inside: Vec<bool> = forecasts
            .iter()
            .filter_map(|row| actual(row["period"].as_u64()? as usize).map(|y| y >= f(&row["lower"]) && y <= f(&row["upper"])))
            .collect();
        match inside.as_slice() {
            [] => {}
            [one] => parts.push(p(if *one { "plainAriTestedOneIn" } else { "plainAriTestedOneOut" })),
            many => parts.push(m(
                "plainAriTested",
                &[
                    ("count", num("count", many.len() as f64)),
                    ("origin", origin.clone()),
                    ("inside", num("count", many.iter().filter(|x| **x).count() as f64)),
                ],
            )),
        }
        plain.push(join(parts));
    } else {
        plain.push(p("plainAriNoForecasts"));
    }
    plain.push(p(match (pattern, best) {
        (true, false) => "plainAriNextPattern",
        (true, true) => "plainAriNextPatternBest",
        _ => "plainAriNext",
    }));

    // The details.
    let used = f(&value["used"]);
    let numbers = k + f64::from(u8::from(value["constant"] == json!(true)));
    let likelihood = value["method"] == json!("likelihood");
    let mut details = Vec::new();
    if best {
        let models = value["models"].as_array().map(Vec::as_slice).unwrap_or_default();
        let key = value["criterion"].as_str().unwrap_or("aicc");
        let most = |name: &str| models.iter().map(|row| f(&row[name])).fold(0.0, f64::max);
        let size = models.iter().map(terms).fold(0.0, f64::max);
        let mut parts = vec![m(
            "detailsBestSearch",
            &[
                ("p", num("count", most("ar"))),
                ("q", num("count", most("ma"))),
                ("sp", num("count", most("seasonalAr"))),
                ("sq", num("count", most("seasonalMa"))),
                ("most", num("count", size)),
                ("count", num("count", models.len() as f64)),
                ("criterion", criterion_name(key)),
                ("value", num("fixed3", f(&value[key]))),
            ],
        )];
        if let Some((next, model)) = others(value).first() {
            parts.push(m("detailsBestSecond", &[("model", model_name(model, value)), ("gap", num("fixed3", next - f(&value[key])))]));
        }
        parts.push(p("detailsBestCaution"));
        if f(&value["difference"]) + f(&value["seasonalDifference"]) >= 2.0 {
            parts.push(p("detailsBestTwice"));
        }
        details.push(join(parts));
    }
    let mut about = vec![m("detailsAriModel", &[("model", model_name(value, value))])];
    let rows = value["estimates"].as_array().map(Vec::as_slice).unwrap_or_default();
    let of = |kind: &str| rows.iter().find(|row| row["kind"] == json!(kind)).map(|row| sig(&row["estimate"]));
    if let (Some(constant), Some(mean)) = (of("constant"), of("mean")) {
        about.push(m("detailsAriConstant", &[("constant", constant), ("mean", mean)]));
    }
    details.push(join(about));
    details.push(if likelihood {
        m("detailsAriLikelihood", &[("m", num("count", used)), ("logL", sig(&value["logLikelihood"]))])
    } else {
        m("detailsAriLeastSquares", &[("m", num("count", used))])
    });
    let mut errors = vec![m(
        "detailsAriErrors",
        &[("k", num("count", numbers)), ("ms", sig(&value["ms"])), ("sigma", num("sig3", f(&value["sigma"]))), ("df", count(&value["df"]))],
    )];
    if likelihood {
        let values =
            [("aic", sig(&value["aic"])), ("bic", sig(&value["bic"])), ("c", num("count", numbers + 1.0)), ("aicc", sig(&value["aicc"]))];
        errors.push(if value["aicc"].is_number() { m("detailsAriCriteria", &values) } else { m("detailsAriCriteriaShort", &values[..3]) });
    }
    details.push(join(errors));
    let mut after = vec![p("detailsAriResiduals")];
    if left.is_some() {
        after.push(m("detailsAriBox", &[("terms", num("count", k))]));
    }
    details.push(join(after));
    let roots: Vec<Value> =
        [("ar", "detailsAriRootAr"), ("sar", "detailsAriRootSar"), ("ma", "detailsAriRootMa"), ("sma", "detailsAriRootSma")]
            .iter()
            .filter(|(key, _)| value["roots"][*key].is_number())
            .map(|(key, word)| m(word, &[("x", num("fixed4", f(&value["roots"][*key])))]))
            .collect();
    if !roots.is_empty() {
        let mut parts = vec![m("detailsAriRoots", &[("roots", list(roots))])];
        if !held.is_empty() {
            parts.push(m("detailsAriHeld", &[("parts", list(held))]));
        }
        if edge {
            parts.push(p("detailsAriEdge"));
        }
        if apart < CLOSE {
            parts.push(m("detailsAriApart", &[("apart", num("sig2", apart))]));
        }
        if rival {
            parts.push(m("detailsAriRival", &[("peaks", count(&value["peaks"])), ("rival", num("sig2", f(&value["rival"])))]));
        }
        details.push(join(parts));
    }
    if !forecasts.is_empty() {
        details.push(m(
            "detailsAriForecast",
            &[("origin", origin), ("z", num("sig6", f(&value["z"]))), ("level", num("percent", confidence))],
        ));
    }
    (plain, details)
}
