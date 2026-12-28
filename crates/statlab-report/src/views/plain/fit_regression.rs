//! In plain words and The details for Fit regression model (P6), with the words of its tables,
//! readings and glossary beyond the fitted line plot's.

use serde_json::{Value, json};

use super::{chance, cutoff, join, list, m, num, p, p_value, share};
use crate::scripts::fit_regression::{coefficient_name, fitted_terms, predictor_names, term_name};

/// The level the model's and the terms' tests are read at.
pub const ALPHA: f64 = 0.05;

/// The most unusual rows In plain words names, and the most levels it compares one by one.
const MOST_ROWS: usize = 8;
const MOST_LEVELS: usize = 4;

words! {
    // Tables.
    fitFactorCaption: "Factor information", "Información del factor";
    fitFactor: "Factor", "Factor";
    fitLevels: "Levels", "Niveles";
    fitValues: "Values", "Valores";
    fitVif: "VIF", "FIV";
    fitAicc: "AICc", "AICc";
    fitBic: "BIC", "BIC";
    fitIndent: "  {name}", "  {name}";
    fitLackOfFit: "  Lack-of-fit", "  Falta de ajuste";
    fitPureError: "  Pure error", "  Error puro";
    fitAdjSs: "Adj SS", "SC ajust.";
    fitAdjMs: "Adj MS", "MC ajust.";
    fitStepsCaption: "Stepwise selection", "Selección por pasos";
    fitStep: "Step", "Paso";
    fitChange: "Change", "Cambio";
    fitEnter: "Enter {term}", "Entra {term}";
    fitRemove: "Remove {term}", "Sale {term}";
    fitStart: "All terms", "Todos los términos";
    fitKept: "{change} (kept)", "{change} (elegido)";
    fitCp: "Mallows' Cp", "Cp de Mallows";

    // Readings.
    fitEquationAt: "{levels}: {equation}", "{levels}: {equation}";
    fitLevelIs: "{name} = {level}", "{name} = {level}";
    fitEquationsMany: "The categorical predictors have too many combinations of levels to write each one's equation; the coefficients give them.", "Los predictores categóricos tienen demasiadas combinaciones de niveles para escribir la ecuación de cada una; los coeficientes las dan.";
    fitModelShown: "The regression's p-value is {p}, below 0.05: the model explains {response} better than its mean alone.", "El valor p de la regresión es {p}, menor que 0.05: el modelo explica {response} mejor que su media sola.";
    fitModelNone: "The regression's p-value is {p}, not below 0.05: no evidence that the model explains {response} better than its mean alone.", "El valor p de la regresión es {p}, no menor que 0.05: no hay evidencia de que el modelo explique {response} mejor que su media sola.";
    fitTermsShown: "Terms with a p-value below 0.05: {terms}.", "Términos con un valor p menor que 0.05: {terms}.";
    fitTermsNone: "No term has a p-value below 0.05.", "Ningún término tiene un valor p menor que 0.05.";
    fitLackShown: "The lack-of-fit p-value is {p}, below 0.05: the model misses part of the pattern; try interactions or squares.", "El valor p de la falta de ajuste es {p}, menor que 0.05: al modelo se le escapa parte del patrón; prueba interacciones o cuadrados.";
    fitLackNone: "The lack-of-fit p-value is {p}, not below 0.05: no sign that the model misses a pattern.", "El valor p de la falta de ajuste es {p}, no menor que 0.05: no hay señal de que al modelo se le escape un patrón.";
    fitSelectionStepwise: "Stepwise selection: α to enter = {enter}, α to remove = {remove}.", "Selección por pasos: α para entrar = {enter}, α para salir = {remove}.";
    fitSelectionForward: "Forward selection: α to enter = {enter}.", "Selección hacia adelante: α para entrar = {enter}.";
    fitSelectionBackward: "Backward elimination: α to remove = {remove}.", "Eliminación hacia atrás: α para salir = {remove}.";
    fitSelectionCriterion: "Forward selection by {criterion}: the model kept is step {step}'s, with the smallest {criterion}.", "Selección hacia adelante por {criterion}: el modelo elegido es el del paso {step}, con el menor {criterion}.";
    fitSelectionEmpty: "No term entered: the model is the constant alone.", "Ningún término entró: el modelo es la constante sola.";
    fitHierarchyOn: "Every step's model is hierarchical.", "El modelo de cada paso es jerárquico.";
    fitHierarchyOff: "The steps need not keep the model hierarchical.", "Los pasos no necesitan mantener el modelo jerárquico.";
    fitAliasedReading: "Left out, being combinations of the terms before them: {terms}.", "Excluidos, por ser combinaciones de los términos anteriores: {terms}.";

    // Glossary.
    fitVifTerm: "VIF", "FIV";
    fitLackTerm: "Lack of fit", "Falta de ajuste";
    fitStepwiseTerm: "Stepwise selection", "Selección por pasos";
    fitCpTerm: "Mallows' Cp", "Cp de Mallows";
    glossaryFitStepwise: "choosing a model's terms one step at a time by the p-values of their F tests: a term enters when its p-value is at most α to enter and leaves when it is above α to remove. The result depends on the alphas and the order of the steps, and its p-values are smaller than a model fixed in advance would give, so check it against what you know and against new data.", "elegir los términos de un modelo un paso a la vez por los valores p de sus pruebas F: un término entra cuando su valor p es a lo más α para entrar y sale cuando es mayor que α para salir. El resultado depende de las alfas y del orden de los pasos, y sus valores p son menores de lo que daría un modelo fijado de antemano, así que compáralo con lo que sabes y con datos nuevos.";
    glossaryFitCp: "SSE of a model / MSE of the model with every candidate term − n + 2p: close to p, the model's number of coefficients, when it leaves out nothing that matters; well above p, it misses something.", "SCE de un modelo / MCE del modelo con todos los términos candidatos − n + 2p: cerca de p, el número de coeficientes del modelo, cuando no deja fuera nada que importe; muy por encima de p, le falta algo.";
    glossaryFitVif: "the variance inflation factor, 1/(1 − R²) of a predictor's column on the others: how much its coefficient's variance grows because the predictors move together; above about 5 to 10, the coefficient is poorly separated from the others.", "el factor de inflación de la varianza, 1/(1 − R²) de la columna de un predictor sobre las demás: cuánto crece la varianza de su coeficiente porque los predictores se mueven juntos; arriba de 5 a 10, el coeficiente queda mal separado de los demás.";
    glossaryFitLack: "a test of whether rows taken at the same settings agree with each other better than with the model; when they do, the model misses part of the pattern (a bend or an interaction).", "una prueba de si las filas tomadas en los mismos valores concuerdan entre sí mejor que con el modelo; si es así, al modelo se le escapa parte del patrón (una curva o una interacción).";

    // In plain words.
    plainFitAsk: "You asked how {response} depends on {predictors}, from {n} rows where every one of them was recorded. StatLab found the combination of them that comes as close as it can to {response} in every row.", "Preguntaste cómo depende {response} de {predictors}, a partir de {n} filas donde se registraron todos. StatLab encontró la combinación de ellos que se acerca lo más que puede a {response} en cada fila.";
    plainFitAskWeighted: "Rows with a larger {weights} count for more in that.", "En eso cuentan más las filas con un {weights} mayor.";
    plainFitAskGroups: "Each group of {factor} gets its own starting point, measured from the first, {reference}.", "Cada grupo de {factor} tiene su propio punto de partida, medido desde el primero, {reference}.";
    plainFitAskInteractions: "It also allows for an interaction, where the effect of one setting depends on the level of another.", "También permite una interacción, donde el efecto de un valor depende del nivel de otro.";
    plainFitAskQuadratic: "It also allows for bends, where a setting's effect grows or shrinks along its range, and for an interaction, where the effect of one setting depends on the level of another.", "También permite curvas, donde el efecto de un valor crece o se achica a lo largo de su rango, y una interacción, donde el efecto de un valor depende del nivel de otro.";
    plainFitChoseStepwise: "Rather than keep every setting you named, StatLab chose among them one step at a time. At each step it took out a setting whose chance of looking tied to {response} from luck alone, with the others in, had risen above {remove}, or else added the setting most clearly tied to it, if that chance was at most {enter}.", "En vez de quedarse con todos los valores que nombraste, StatLab eligió entre ellos un paso a la vez. En cada paso quitó un valor cuya probabilidad de parecer ligado a {response} solo por azar, con los demás dentro, había subido por encima de {remove}, o si no agregó el valor más claramente ligado, si esa probabilidad era a lo más {enter}.";
    plainFitChoseForward: "Rather than keep every setting you named, StatLab added them one at a time, the one most clearly tied to {response} first, as long as the chance of a tie that strong from luck alone was at most {enter}.", "En vez de quedarse con todos los valores que nombraste, StatLab los agregó uno por uno, primero el más claramente ligado a {response}, mientras la probabilidad de un lazo así de fuerte solo por azar fuera a lo más {enter}.";
    plainFitChoseBackward: "Rather than keep every setting you named, StatLab started with all of them and took them out one at a time, the one least clearly tied to {response} first, as long as its chance of looking tied from luck alone was above {remove}.", "En vez de quedarse con todos los valores que nombraste, StatLab empezó con todos y los quitó uno por uno, primero el menos claramente ligado a {response}, mientras su probabilidad de parecer ligado solo por azar fuera mayor que {remove}.";
    plainFitChoseScore: "Rather than keep every setting you named, StatLab added them one at a time, the one most clearly tied to {response} first, and kept the step with the best score, a score that rewards coming close to the rows but charges for every setting added, so that the model does not chase the scatter.", "En vez de quedarse con todos los valores que nombraste, StatLab los agregó uno por uno, primero el más claramente ligado a {response}, y se quedó con el paso de mejor puntaje, un puntaje que premia acercarse a las filas pero cobra por cada valor agregado, para que el modelo no persiga la dispersión.";
    plainFitStepIn: "added {term}", "agregó {term}";
    plainFitStepOut: "took out {term}", "quitó {term}";
    plainFitOrder: "In order, it {list}.", "En orden, {list}.";
    plainFitKept: "The model it kept has {list}.", "El modelo que eligió tiene {list}.";
    plainFitKeptNone: "None of them was clear enough to add, so the model is just the average of {response}, {mean}, and the settings tell you nothing more about it in these rows.", "Ninguno fue lo bastante claro para agregarlo, así que el modelo es solo el promedio de {response}, {mean}, y los valores no dicen nada más de él en estas filas.";
    plainFitChoseCaution: "Settings picked this way look more convincing than they really are, since they were picked for looking tied, and a search among many settings often keeps some that do nothing. Check the model on new rows before trusting it.", "Los valores elegidos así parecen más convincentes de lo que son, porque se eligieron por parecer ligados, y una búsqueda entre muchos valores suele quedarse con algunos que no hacen nada. Revisa el modelo con filas nuevas antes de confiar en él.";
    plainFitExplains: "Together they explain {rsq}% of the ups and downs in {response}; the rows sit a typical distance of {s} above or below what the model gives.", "Juntos explican el {rsq}% de las subidas y bajadas de {response}; las filas quedan a una distancia típica de {s} por encima o por debajo de lo que da el modelo.";
    plainFitPredicts: "Tried on rows it has not seen, by leaving each row out in turn, it would explain about {pred}%, a fairer guide to how well it predicts.", "Probado en filas que no ha visto, dejando fuera cada fila por turno, explicaría cerca del {pred}%, una mejor guía de qué tan bien predice.";
    plainFitPredictsNone: "Tried on rows it has not seen, by leaving each row out in turn, it would predict worse than the plain average, so it is chasing the scatter in these rows rather than a pattern: use fewer settings.", "Probado en filas que no ha visto, dejando fuera cada fila por turno, predeciría peor que el promedio simple, así que está persiguiendo la dispersión de estas filas en vez de un patrón: usa menos valores.";
    plainFitExact: "Every row sits on the model exactly, so it accounts for all of the ups and downs in {response}, and luck plays no part.", "Todas las filas caen exactamente sobre el modelo, así que da cuenta de todas las subidas y bajadas de {response}, y el azar no tiene nada que ver.";
    plainFitFlat: "Every {response} is the same, so there is nothing for the settings to account for.", "Todos los valores de {response} son iguales, así que no hay nada que los valores tengan que explicar.";
    plainFitHowSure: "How sure is that? If none of these settings had anything to do with {response}, the chance of a pattern at least this strong from luck alone (the p-value) would be {p}: luck would give it {chance}.", "¿Qué tan seguro es eso? Si ninguno de estos valores tuviera que ver con {response}, la probabilidad de ver un patrón al menos así de fuerte solo por azar (el valor p) sería {p}: el azar lo daría {chance}.";
    plainFitRealChosen: "That is rarer than the usual cutoff of {cutoff}, but it is worked out as if these settings had been named beforehand rather than picked by a search, so the true chance is larger. Take them as the likeliest suspects until new rows agree.", "Eso es más raro que el umbral usual de {cutoff}, pero se calcula como si estos valores se hubieran nombrado de antemano y no elegido con una búsqueda, así que la probabilidad verdadera es mayor. Tómalos como los sospechosos más probables hasta que filas nuevas lo confirmen.";
    plainFitReal: "That is rarer than the usual cutoff of {cutoff}, so the data give good reason to conclude that at least one of them goes with {response}.", "Eso es más raro que el umbral usual de {cutoff}, así que los datos dan buenas razones para concluir que al menos uno de ellos va con {response}.";
    plainFitNotReal: "That is not rarer than the usual cutoff of {cutoff}, so there is no clear sign that any of them goes with {response}, though that is not proof that none does.", "Eso no es más raro que el umbral usual de {cutoff}, así que no hay señal clara de que alguno de ellos vaya con {response}, aunque eso no prueba que ninguno vaya.";
    plainFitMatter: "Taken one at a time, with the others in the model, the ones whose own chance from luck alone is below the cutoff are {list}.", "Tomados uno por uno, con los demás en el modelo, aquellos cuya propia probabilidad por azar está por debajo del umbral son {list}.";
    plainFitMatterRest: "The rest, {list}, may be luck in these rows.", "El resto, {list}, puede ser azar en estas filas.";
    plainFitMatterNone: "Taken one at a time, with the others in the model, none of them stands out from luck on its own, though together they do: they may be tangled up with each other.", "Tomados uno por uno, con los demás en el modelo, ninguno se distingue del azar por sí solo, aunque juntos sí: pueden estar enredados entre sí.";
    plainFitBend: "the bend in {name}", "la curva de {name}";
    plainFitTogether: "{a} together with {b}", "{a} junto con {b}";
    plainFitUp: "Each step of {step} in {predictor} goes with {slope} more {response}, the other settings held where they are.", "Cada paso de {step} en {predictor} va con {slope} más de {response}, con los demás valores fijos donde están.";
    plainFitDown: "Each step of {step} in {predictor} goes with {slope} less {response}, the other settings held where they are.", "Cada paso de {step} en {predictor} va con {slope} menos de {response}, con los demás valores fijos donde están.";
    plainFitLevelUp: "{level} gives {diff} more {response} than {reference}, the other settings held where they are.", "{level} da {diff} más de {response} que {reference}, con los demás valores fijos donde están.";
    plainFitLevelDown: "{level} gives {diff} less {response} than {reference}, the other settings held where they are.", "{level} da {diff} menos de {response} que {reference}, con los demás valores fijos donde están.";
    plainFitLevelSame: "The data cannot tell {level} apart from {reference}, the other settings held where they are: a gap like theirs comes easily from luck alone.", "Los datos no permiten distinguir {level} de {reference}, con los demás valores fijos donde están: una diferencia como la suya surge fácilmente solo por azar.";
    plainFitLackShown: "Rows taken at exactly the same settings agree with each other far better than with the model: the chance of a gap this large from luck alone is {p}, so the model misses part of the pattern; try letting it bend, or letting one setting's effect depend on another.", "Las filas tomadas exactamente en los mismos valores concuerdan entre sí mucho mejor que con el modelo: la probabilidad de una diferencia así de grande solo por azar es {p}, así que al modelo se le escapa parte del patrón; prueba dejar que se curve, o que el efecto de un valor dependa de otro.";
    plainFitLackNone: "Rows taken at exactly the same settings agree with the model about as well as with each other: the chance of a gap this large from luck alone is {p}, so there is no sign that it misses a pattern.", "Las filas tomadas exactamente en los mismos valores concuerdan con el modelo casi tan bien como entre sí: la probabilidad de una diferencia así de grande solo por azar es {p}, así que no hay señal de que se le escape un patrón.";
    plainFitAliased: "{count} of the model's pieces could not be worked out, because in these rows they always move in step with others; the table lists them without a value.", "{count} de las piezas del modelo no se pudieron calcular, porque en estas filas siempre van al mismo paso que otras; la tabla las muestra sin valor.";
    plainFitUnusual: "Some rows stand apart: {list}. Check that they were measured and written down right, since a row far from the rest can pull the model toward itself.", "Algunas filas se apartan: {list}. Revisa que se hayan medido y anotado bien, porque una fila lejos del resto puede jalar el modelo hacia sí.";
    plainFitRowAway: "{rows}, far above or below the model", "{rows}, muy por encima o por debajo del modelo";
    plainFitRowEdge: "{rows}, an unusual mix of settings", "{rows}, una mezcla poco común de valores";
    plainFitRowBoth: "{rows}, an unusual mix of settings and far from the model", "{rows}, una mezcla poco común de valores y lejos del modelo";
    plainFitNextReal: "Next: look at the plots of the leftovers, each row's distance above or below the model. They should scatter evenly around zero with no pattern. Then try leaving out the settings that make no clear difference and fitting again. And moving together is not proof that one causes the other; a planned experiment can show that.", "Siguiente paso: mira las gráficas de lo que sobra, la distancia de cada fila por encima o por debajo del modelo. Deben dispersarse parejo alrededor de cero sin ningún patrón. Luego prueba quitar los valores que no hacen una diferencia clara y ajustar otra vez. Y moverse juntos no prueba que uno cause al otro; un experimento planeado puede mostrarlo.";
    plainFitNextNone: "Next: if you expected a link, measure over wider ranges of the settings or collect more rows; another factor may matter more than these.", "Siguiente paso: si esperabas una relación, mide en rangos más amplios de los valores o junta más filas; puede que otro factor importe más que estos.";
    plainFitNextExact: "Next: rows that fall exactly on a model are unusual in measured data; check that {response} was not worked out from the settings.", "Siguiente paso: que las filas caigan exactamente sobre un modelo es raro en datos medidos; revisa que {response} no se haya calculado a partir de los valores.";

    // The details.
    detailsFitModel: "Least squares fit of {response} on {terms} from n = {n} rows, p = {p} coefficients with the constant: S = √MSE = {s}, R² = 1 − SSE/SST = {r2}%, R²(adj) = 1 − MSE/(SST/(n − 1)) = {adj}%.", "Ajuste por mínimos cuadrados de {response} sobre {terms} a partir de n = {n} filas, p = {p} coeficientes con la constante: S = √MCE = {s}, R² = 1 − SCE/SCT = {r2}%, R²(ajust.) = 1 − MCE/(SCT/(n − 1)) = {adj}%.";
    detailsFitExact: "Least squares fit of {response} on {terms} from n = {n} rows, p = {p} coefficients with the constant. The rows lie on it to the doubles' rounding (SSE within (8ε)² of SST is taken as 0), so S = 0 and the tests have no value.", "Ajuste por mínimos cuadrados de {response} sobre {terms} a partir de n = {n} filas, p = {p} coeficientes con la constante. Las filas caen sobre él salvo el redondeo de los dobles (una SCE dentro de (8ε)² de la SCT se toma como 0), así que S = 0 y las pruebas no tienen valor.";
    detailsFitFlat: "The response does not vary (SST = 0), so R² and the tests have no value.", "La respuesta no varía (SCT = 0), así que R² y las pruebas no tienen valor.";
    detailsFitPress: "PRESS = Σwᵢ(eᵢ/(1 − hᵢ))² = {press}, so R²(pred) = 1 − PRESS/SST = {pred}%.", "PRESS = Σwᵢ(eᵢ/(1 − hᵢ))² = {press}, así que R²(pred.) = 1 − PRESS/SCT = {pred}%.";
    detailsFitWeights: "Weighted least squares, wᵢ from {weights} (rows of weight 0 left out): b = (XᵀWX)⁻¹XᵀWy, and every sum of squares is weighted.", "Mínimos cuadrados ponderados, wᵢ de {weights} (filas de peso 0 excluidas): b = (XᵀWX)⁻¹XᵀWy, y cada suma de cuadrados es ponderada.";
    detailsFitCoding: "Categorical predictors are coded (1, 0) against their first level ({references}); squares and products are of the predictors as recorded, neither centred nor standardized.", "Los predictores categóricos se codifican (1, 0) contra su primer nivel ({references}); los cuadrados y productos son de los predictores tal como se registraron, sin centrar ni estandarizar.";
    detailsFitReference: "{name}: {level}", "{name}: {level}";
    detailsFitCriteria: "−2 ln L = n ln(SSE/n) + n + n ln 2π − Σ ln wᵢ, so AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) = {aicc} and BIC = −2 ln L + (p + 1) ln n = {bic}; between models of the same response, smaller is better.", "−2 ln L = n ln(SCE/n) + n + n ln 2π − Σ ln wᵢ, así que AICc = −2 ln L + 2(p + 1) + 2(p + 1)(p + 2)/(n − p − 2) = {aicc} y BIC = −2 ln L + (p + 1) ln n = {bic}; entre modelos de la misma respuesta, menor es mejor.";
    detailsFitBicOnly: "−2 ln L = n ln(SSE/n) + n + n ln 2π − Σ ln wᵢ, so BIC = −2 ln L + (p + 1) ln n = {bic}; AICc needs n − p − 2 > 0.", "−2 ln L = n ln(SCE/n) + n + n ln 2π − Σ ln wᵢ, así que BIC = −2 ln L + (p + 1) ln n = {bic}; AICc necesita n − p − 2 > 0.";
    detailsFitF: "Analysis of variance: F = MS(regression)/MSE = {f} on {d} and {df} degrees of freedom, p = {p}. Each term's adjusted SS is the rise in SSE when its columns are removed and the rest refitted, F = Adj MS/MSE on its columns' count and {df}; each coefficient's t = b/SE(b) on {df}, SE(b) = S·√[(XᵀWX)⁻¹]ⱼⱼ.", "Análisis de varianza: F = MC(regresión)/MCE = {f} con {d} y {df} grados de libertad, p = {p}. La SC ajustada de cada término es el aumento de la SCE al quitar sus columnas y reajustar el resto, F = MC ajust./MCE con tantos grados como columnas y {df}; la t de cada coeficiente = b/EE(b) con {df}, EE(b) = S·√[(XᵀWX)⁻¹]ⱼⱼ.";
    detailsFitVif: "VIFⱼ = 1/(1 − Rⱼ²) = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)²; the largest is {vif}, for {term}. Above about 5 to 10 a coefficient is poorly separated from the others'; squares and products of uncentred predictors raise it without harming the fit.", "FIVⱼ = 1/(1 − Rⱼ²) = [(XᵀWX)⁻¹]ⱼⱼ·Σwᵢ(xᵢⱼ − x̄ⱼ)²; el mayor es {vif}, de {term}. Arriba de 5 a 10 un coeficiente queda mal separado de los demás; los cuadrados y productos de predictores sin centrar lo elevan sin dañar el ajuste.";
    detailsFitLack: "Pure error from the {m} distinct settings of the predictors: SSPE = Σwᵢ(yᵢ − ȳ_setting)² = {sspe} on {dfpe}; lack of fit SSE − SSPE = {sslof} on {dflof}, F = {f}, p = {p}.", "Error puro de los {m} valores distintos de los predictores: SCEP = Σwᵢ(yᵢ − ȳ_valor)² = {sspe} con {dfpe}; falta de ajuste SCE − SCEP = {sslof} con {dflof}, F = {f}, p = {p}.";
    detailsFitLackExact: "Pure error from the {m} distinct settings of the predictors: SSPE = 0 on {dfpe}, so the lack of fit, {sslof} on {dflof}, has no F test.", "Error puro de los {m} valores distintos de los predictores: SCEP = 0 con {dfpe}, así que la falta de ajuste, {sslof} con {dflof}, no tiene prueba F.";
    detailsFitNoLack: "No pure-error test of lack of fit: it needs rows that repeat a setting of every predictor, and more distinct settings than coefficients.", "No hay prueba de falta de ajuste por error puro: necesita filas que repitan los valores de todos los predictores, y más valores distintos que coeficientes.";
    detailsFitStep: "A step of Δx = {step} in {predictor} moves the fit by b·Δx = {slope}, the other predictors fixed.", "Un paso de Δx = {step} en {predictor} mueve el ajuste en b·Δx = {slope}, con los demás predictores fijos.";
    detailsFitAliased: "Aliased, each within 1e-9 of its spread a combination of the columns before it, and left out: {terms}.", "Alias, cada uno a menos de 1e-9 de su dispersión una combinación de las columnas anteriores, y excluidos: {terms}.";
    detailsFitUnusual: "A row is flagged R for a standardized residual √wᵢ·eᵢ/(S·√(1 − hᵢ)) beyond ±2 and X for a leverage hᵢ above 3p/n = {cut}.", "Una fila se marca R por un residuo estandarizado √wᵢ·eᵢ/(S·√(1 − hᵢ)) más allá de ±2 y X por una influencia hᵢ mayor que 3p/n = {cut}.";
    detailsFitStepwise: "Stepwise selection over {count} candidate terms (α to enter = {enter}, α to remove = {remove}), as Efroymson's method: each step removes the term whose adjusted F test has the largest p-value, when that is above α to remove, or else adds the candidate whose F test in the model with it has the smallest p-value, when that is at most α to enter.", "Selección por pasos sobre {count} términos candidatos (α para entrar = {enter}, α para salir = {remove}), como el método de Efroymson: cada paso quita el término cuya prueba F ajustada tiene el mayor valor p, si es mayor que α para salir, o si no agrega el candidato cuya prueba F en el modelo con él tiene el menor valor p, si es a lo más α para entrar.";
    detailsFitForward: "Forward selection over {count} candidate terms (α to enter = {enter}): each step adds the candidate whose F test in the model with it has the smallest p-value, while that is at most α to enter.", "Selección hacia adelante sobre {count} términos candidatos (α para entrar = {enter}): cada paso agrega el candidato cuya prueba F en el modelo con él tiene el menor valor p, mientras sea a lo más α para entrar.";
    detailsFitBackward: "Backward elimination from {count} candidate terms (α to remove = {remove}): each step removes the term whose adjusted F test has the largest p-value, while that is above α to remove.", "Eliminación hacia atrás desde {count} términos candidatos (α para salir = {remove}): cada paso quita el término cuya prueba F ajustada tiene el mayor valor p, mientras sea mayor que α para salir.";
    detailsFitCriterion: "Forward selection by {criterion} over {count} candidate terms: each step adds the candidate whose F test in the model with it has the smallest p-value, until none can enter; the model kept is step {step}'s, the smallest {criterion}, {value}.", "Selección hacia adelante por {criterion} sobre {count} términos candidatos: cada paso agrega el candidato cuya prueba F en el modelo con él tiene el menor valor p, hasta que ninguno pueda entrar; el modelo elegido es el del paso {step}, el menor {criterion}, {value}.";
    detailsFitHierarchy: "Every step's model is hierarchical: a square or product enters only after its predictors, and a predictor leaves only after its squares and products.", "El modelo de cada paso es jerárquico: un cuadrado o producto entra solo después de sus predictores, y un predictor sale solo después de sus cuadrados y productos.";
    detailsFitNoHierarchy: "The steps need not keep the model hierarchical.", "Los pasos no necesitan mantener el modelo jerárquico.";
    detailsFitNoHierarchyScore: "The steps need not keep the model hierarchical, so the search also stops after 8 steps that do not improve the criterion.", "Los pasos no necesitan mantener el modelo jerárquico, así que la búsqueda también se detiene tras 8 pasos que no mejoran el criterio.";
    detailsFitPathIn: "+{term} (p = {p})", "+{term} (p = {p})";
    detailsFitPathOut: "−{term} (p = {p})", "−{term} (p = {p})";
    detailsFitPath: "Steps: {list}.", "Pasos: {list}.";
    detailsFitPathCp: "Steps: {list}. Mallows' Cp = SSE/MSE(every candidate) − n + 2p is {cp} for the model kept, with p = {p}.", "Pasos: {list}. La Cp de Mallows = SCE/MCE(todos los candidatos) − n + 2p es {cp} para el modelo elegido, con p = {p}.";
    detailsFitSelectionCaution: "The tests of a model chosen this way are optimistic: its terms were picked for small p-values, so confirm the model on new data.", "Las pruebas de un modelo elegido así son optimistas: sus términos se eligieron por valores p pequeños, así que confirma el modelo con datos nuevos.";
    detailsFitEmpty: "No candidate entered, so the model is the constant alone: ȳ = {mean} and S = {s} on n − 1 = {df} degrees of freedom.", "Ningún candidato entró, así que el modelo es la constante sola: ȳ = {mean} y S = {s} con n − 1 = {df} grados de libertad.";
    plainFitPredict: "Row {row} has no {response}, so StatLab predicts it from that row's settings ({settings}): {fit}. The average {response} at those settings likely lies between {ciLow} and {ciHigh}, and a single new value between {piLow} and {piHigh}; ranges worked out this way hold the true value in {share} studies like this one.", "La fila {row} no tiene {response}, así que StatLab lo predice a partir de los valores de esa fila ({settings}): {fit}. El promedio de {response} con esos valores probablemente está entre {ciLow} y {ciHigh}, y un solo valor nuevo entre {piLow} y {piHigh}; los rangos calculados así contienen el valor verdadero en {share} estudios como este.";
    plainFitPredictBeyond: "Those settings lie outside the rows you measured, so this is a guess that assumes the pattern carries on there.", "Esos valores quedan fuera de las filas que mediste, así que esto es una suposición de que el patrón sigue igual ahí.";
    plainFitPredictMore: "The table gives {count} more rows predicted the same way.", "La tabla da {count} filas más predichas de la misma manera.";
    plainFitSetting: "{name} {value}", "{name} {value}";
    detailsFitPredict: "Predictions at the {count} rows with every predictor but no response: fit = x₀ᵀb and SE fit = S·√h₀ with h₀ = x₀ᵀ(XᵀWX)⁻¹x₀; the {level}% confidence interval for the mean is fit ± t·SE fit and the prediction interval for one new value (of weight 1) fit ± t·S·√(1 + h₀), t the 1 − α/2 point of Student's t on {df} degrees of freedom. A row is marked beyond the data when x₀ᵀ(XᵀX)⁻¹x₀ is above every fitted row's xᵢᵀ(XᵀX)⁻¹xᵢ, so its prediction extrapolates.", "Predicciones en las {count} filas con todos los predictores pero sin respuesta: ajuste = x₀ᵀb y EE del ajuste = S·√h₀ con h₀ = x₀ᵀ(XᵀWX)⁻¹x₀; el intervalo de confianza del {level}% para la media es ajuste ± t·EE del ajuste y el intervalo de predicción para un valor nuevo (de peso 1) ajuste ± t·S·√(1 + h₀), t el punto 1 − α/2 de la t de Student con {df} grados de libertad. Una fila se marca fuera de los datos cuando x₀ᵀ(XᵀX)⁻¹x₀ es mayor que el xᵢᵀ(XᵀX)⁻¹xᵢ de cada fila ajustada, así que su predicción extrapola.";
    detailsFitNumerics: "StatLab solves the least squares by Householder QR in double-double arithmetic, which reproduces the certified values of NIST's Statistical Reference Datasets (Longley, Filip, Wampler 1 to 5 and the rest) to at least 13 digits. The method follows Montgomery, Peck and Vining, Introduction to Linear Regression Analysis (5th ed., 2012), chapters 3, 4, 8 and 9.", "StatLab resuelve los mínimos cuadrados por QR de Householder en aritmética doble-doble, lo que reproduce los valores certificados de los Statistical Reference Datasets de NIST (Longley, Filip, Wampler 1 a 5 y los demás) con al menos 13 dígitos. El método sigue a Montgomery, Peck y Vining, Introduction to Linear Regression Analysis (5.ª ed., 2012), capítulos 3, 4, 8 y 9.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().into_iter().flatten().filter_map(|v| v.as_u64().map(|v| v as usize)).collect()
}

/// A product of continuous predictors as an equation names it: "Conc", "Conc*Ratio".
fn monomial_name(names: &[String], monomial: &[usize]) -> Value {
    json!(term_name(names, monomial))
}

/// The regression equations as readings: one for each combination of the categorical
/// predictors' levels, "Supplier = B: Strength = 52.1 − 20.3 Moisture".
pub fn equations(meta: &Value, value: &Value) -> Vec<Value> {
    let names = predictor_names(meta);
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let equations = value["equations"].as_array().cloned().unwrap_or_default();
    if equations.is_empty() {
        return vec![p("fitEquationsMany")];
    }
    equations
        .iter()
        .map(|equation| {
            let terms = equation["terms"].as_array().cloned().unwrap_or_default();
            let constant = terms.iter().find(|t| indices(&t["monomial"]).is_empty()).and_then(|t| f(&t["coef"]));
            // Cox regression has no constant: its equations start with their first term.
            let mut right = constant.filter(|&constant| constant != 0.0).map(|constant| num("sig6", constant));
            for term in &terms {
                let monomial = indices(&term["monomial"]);
                let Some(b) = f(&term["coef"]) else { continue };
                if monomial.is_empty() || b == 0.0 {
                    continue;
                }
                let term = ("term", monomial_name(&names, &monomial));
                right = Some(match right {
                    None => m("coxFirstTerm", &[("coef", num("sig6", b)), term]),
                    Some(first) => {
                        m(if b < 0.0 { "regMinus" } else { "regPlus" }, &[("first", first), ("coef", num("sig6", b.abs())), term])
                    }
                });
            }
            let right = right.unwrap_or_else(|| num("sig6", 0.0));
            let equation_text = m("regEquation", &[("response", response.clone()), ("right", right)]);
            let at: Vec<Value> = factors
                .iter()
                .enumerate()
                .filter_map(|(i, factor)| {
                    let level = equation["levels"][i].as_u64()? as usize;
                    Some(m("fitLevelIs", &[("name", factor["name"].clone()), ("level", factor["levels"][level].clone())]))
                })
                .collect();
            if at.is_empty() {
                return equation_text;
            }
            m("fitEquationAt", &[("levels", list(at)), ("equation", equation_text)])
        })
        .collect()
}

/// The criterion forward selection by information criterion keeps the smallest of.
fn criterion_name(method: &str) -> Value {
    json!(if method == "forwardAicc" { "AICc" } else { "BIC" })
}

/// The selection's method, alphas and hierarchy as readings, and a model with no term.
pub fn selection_readings(meta: &Value, value: &Value) -> Vec<Value> {
    let selection = &value["selection"];
    let Some(method) = selection["method"].as_str() else { return Vec::new() };
    let alpha = |key: &str| num("number", f(&selection[key]).unwrap_or(f64::NAN));
    let step = selection["chosen"].as_u64().map_or(f64::NAN, |c| c as f64 + 1.0);
    let mut first = vec![match method {
        "stepwise" => m("fitSelectionStepwise", &[("enter", alpha("alphaEnter")), ("remove", alpha("alphaRemove"))]),
        "forward" => m("fitSelectionForward", &[("enter", alpha("alphaEnter"))]),
        "backward" => m("fitSelectionBackward", &[("remove", alpha("alphaRemove"))]),
        _ => m("fitSelectionCriterion", &[("criterion", criterion_name(method)), ("step", num("count", step))]),
    }];
    if meta["terms"].as_array().is_some_and(|terms| terms.iter().any(|t| indices(t).len() > 1)) {
        first.push(p(if selection["hierarchical"].as_bool() == Some(false) { "fitHierarchyOff" } else { "fitHierarchyOn" }));
    }
    let mut readings = vec![join(first)];
    if value["model"].as_array().is_some_and(Vec::is_empty) {
        readings.push(p("fitSelectionEmpty"));
    }
    readings
}

/// The selection as plain words and the details tell it.
pub(crate) fn selection_story(meta: &Value, value: &Value, names: &[String], terms: &[Vec<usize>]) -> Option<(Value, Vec<Value>)> {
    let selection = &value["selection"];
    let method = selection["method"].as_str()?;
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let steps = selection["steps"].as_array().cloned().unwrap_or_default();
    let model = fitted_terms(value, terms.len());
    let alpha = |key: &str| f(&selection[key]).unwrap_or(f64::NAN);
    let name = |t: usize| terms.get(t).map_or(json!(""), |term| json!(term_name(names, term)));
    let plain_name = |t: usize| terms.get(t).map_or(json!(""), |term| plain_term(names, term));
    // In plain words: how it chose, in what order, and what it kept.
    let mut plain = vec![match method {
        "stepwise" => m(
            "plainFitChoseStepwise",
            &[("response", response.clone()), ("enter", cutoff(alpha("alphaEnter"))), ("remove", cutoff(alpha("alphaRemove")))],
        ),
        "forward" => m("plainFitChoseForward", &[("response", response.clone()), ("enter", cutoff(alpha("alphaEnter")))]),
        "backward" => m("plainFitChoseBackward", &[("response", response.clone()), ("remove", cutoff(alpha("alphaRemove")))]),
        _ => m("plainFitChoseScore", &[("response", response.clone())]),
    }];
    let chosen = selection["chosen"].as_u64().map(|c| c as usize);
    let taken: Vec<Value> = steps
        .iter()
        .take(chosen.map_or(0, |c| c + 1))
        .filter_map(|step| {
            let t = step["term"].as_u64()? as usize;
            Some(m(
                if step["action"].as_str() == Some("remove") { "plainFitStepOut" } else { "plainFitStepIn" },
                &[("term", plain_name(t))],
            ))
        })
        .collect();
    if !taken.is_empty() {
        plain.push(m("plainFitOrder", &[("list", list(taken))]));
    }
    if model.is_empty() {
        let mean = value["coefficients"][0]["coef"].as_f64().unwrap_or(f64::NAN);
        plain.push(m("plainFitKeptNone", &[("response", response.clone()), ("mean", num("sig6", mean))]));
    } else {
        plain.push(m("plainFitKept", &[("list", list(model.iter().map(|&t| plain_name(t)).collect()))]));
        plain.push(p("plainFitChoseCaution"));
    }
    // The details: the method, the hierarchy and the path.
    let count = num("count", terms.len() as f64);
    let mut details = vec![match method {
        "stepwise" => m(
            "detailsFitStepwise",
            &[("count", count), ("enter", num("number", alpha("alphaEnter"))), ("remove", num("number", alpha("alphaRemove")))],
        ),
        "forward" => m("detailsFitForward", &[("count", count), ("enter", num("number", alpha("alphaEnter")))]),
        "backward" => m("detailsFitBackward", &[("count", count), ("remove", num("number", alpha("alphaRemove")))]),
        _ => {
            let kept = chosen.and_then(|c| steps.get(c));
            let key = if method == "forwardAicc" { "aicc" } else { "bic" };
            m(
                "detailsFitCriterion",
                &[
                    ("criterion", criterion_name(method)),
                    ("count", count),
                    ("step", num("count", chosen.map_or(f64::NAN, |c| c as f64 + 1.0))),
                    ("value", num("fixed2", kept.and_then(|k| f(&k[key])).unwrap_or(f64::NAN))),
                ],
            )
        }
    }];
    if terms.iter().any(|t| t.len() > 1) {
        details.push(p(if selection["hierarchical"].as_bool() == Some(false) {
            if method.starts_with("forward") && method != "forward" { "detailsFitNoHierarchyScore" } else { "detailsFitNoHierarchy" }
        } else {
            "detailsFitHierarchy"
        }));
    }
    let path: Vec<Value> = steps
        .iter()
        .filter_map(|step| {
            let t = step["term"].as_u64()? as usize;
            let key = if step["action"].as_str() == Some("remove") { "detailsFitPathOut" } else { "detailsFitPathIn" };
            Some(m(key, &[("term", name(t)), ("p", super::p_shown(f(&step["p"]).unwrap_or(f64::NAN)))]))
        })
        .collect();
    if !path.is_empty() {
        let cp = chosen.and_then(|c| steps.get(c)).and_then(|k| f(&k["cp"]));
        details.push(match cp {
            Some(cp) => m(
                "detailsFitPathCp",
                &[("list", list(path)), ("cp", num("fixed2", cp)), ("p", num("count", value["rank"].as_f64().unwrap_or(f64::NAN)))],
            ),
            None => m("detailsFitPath", &[("list", list(path))]),
        });
    }
    if !model.is_empty() {
        details.push(p("detailsFitSelectionCaution"));
    }
    Some((join(plain), vec![join(details)]))
}

/// A term as plain words name it: a predictor, "the bend in X" or "X together with Y".
pub(crate) fn plain_term(names: &[String], term: &[usize]) -> Value {
    let name = |f: usize| json!(names.get(f).cloned().unwrap_or_default());
    match term {
        [a] => name(*a),
        [a, b] if a == b => m("plainFitBend", &[("name", name(*a))]),
        [first, rest @ ..] => rest.iter().fold(name(*first), |together, &b| m("plainFitTogether", &[("a", together), ("b", name(b))])),
        [] => json!(""),
    }
}

/// The rows that stand apart, far from the model or at an unusual mix of settings.
pub(crate) fn unusual_plain(value: &Value) -> Option<Value> {
    let count = |n: usize| num("count", n as f64);
    let unusual: Vec<Value> = value["unusual"].as_array().cloned().unwrap_or_default();
    if unusual.is_empty() {
        return None;
    }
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
    Some(m("plainFitUnusual", &[("list", list(items))]))
}

/// Fit regression model.
/// A new row's settings in words: each predictor's name and value.
pub fn settings_of(meta: &Value, i: usize) -> Value {
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let shown = &meta["predict"];
    list(
        names
            .iter()
            .enumerate()
            .map(|(g, name)| {
                let value = if g < continuous {
                    num("sig6", f(&shown["continuous"][g][i]).unwrap_or(f64::NAN))
                } else {
                    shown["categorical"][g - continuous][i].clone()
                };
                m("plainFitSetting", &[("name", json!(name)), ("value", value)])
            })
            .collect(),
    )
}

/// In plain words, each prediction (the first few) with its intervals, and whether it extrapolates.
pub(crate) fn predictions_plain(meta: &Value, value: &Value, response: &Value) -> Vec<Value> {
    let predictions: Vec<Value> = value["predictions"].as_array().cloned().unwrap_or_default();
    let level = f(&meta["level"]).unwrap_or(95.0) / 100.0;
    let sig = |key: &str, at: &Value| num("sig6", f(&at[key]).unwrap_or(f64::NAN));
    let mut said = Vec::new();
    for (i, at) in predictions.iter().enumerate().take(MOST_ROWS) {
        if f(&at["fit"]).is_none() || f(&at["piLower"]).is_none() {
            continue;
        }
        let mut words = vec![m(
            "plainFitPredict",
            &[
                ("row", num("count", f(&at["row"]).unwrap_or(f64::NAN))),
                ("response", response.clone()),
                ("settings", settings_of(meta, i)),
                ("fit", sig("fit", at)),
                ("ciLow", sig("lower", at)),
                ("ciHigh", sig("upper", at)),
                ("piLow", sig("piLower", at)),
                ("piHigh", sig("piUpper", at)),
                ("share", share(level)),
            ],
        )];
        if at["beyond"].as_bool() == Some(true) {
            words.push(p("plainFitPredictBeyond"));
        }
        said.push(join(words));
    }
    if predictions.len() > MOST_ROWS {
        said.push(m("plainFitPredictMore", &[("count", num("count", (predictions.len() - MOST_ROWS) as f64))]));
    }
    said
}

pub fn fit_regression_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let names = predictor_names(meta);
    let continuous = meta["continuous"].as_array().map_or(0, Vec::len);
    let factors = meta["categorical"].as_array().cloned().unwrap_or_default();
    let candidates: Vec<Vec<usize>> = meta["terms"].as_array().into_iter().flatten().map(indices).collect();
    let model_terms = fitted_terms(value, candidates.len());
    // The terms fitted, in the order of the tests.
    let terms: Vec<Vec<usize>> = model_terms.iter().filter_map(|&t| candidates.get(t).cloned()).collect();
    let empty = terms.is_empty();
    let term_tests: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let coefficients: Vec<Value> = value["coefficients"].as_array().cloned().unwrap_or_default();
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let rank = value["rank"].as_u64().unwrap_or(0) as usize;
    let s = f(&value["s"]);
    let r_squared = f(&value["rSquared"]);
    let model_p = f(&value["regression"]["p"]);
    let flat = r_squared.is_none();
    let exact = !flat && s == Some(0.0);
    let model = meta["model"].as_str().unwrap_or("linear");
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question and the model.
    let predictors: Vec<Value> = names.iter().map(|name| json!(name)).collect();
    let mut opening = vec![m("plainFitAsk", &[("response", response.clone()), ("predictors", list(predictors)), ("n", count(n))])];
    if let Some(weights) = meta["weights"].as_str() {
        opening.push(m("plainFitAskWeighted", &[("weights", json!(weights))]));
    }
    for factor in &factors {
        opening.push(m("plainFitAskGroups", &[("factor", factor["name"].clone()), ("reference", factor["levels"][0].clone())]));
    }
    if names.len() > 1 && model == "interactions" {
        opening.push(p("plainFitAskInteractions"));
    } else if model == "quadratic" && continuous > 0 {
        opening.push(p("plainFitAskQuadratic"));
    }
    plain.push(join(opening));
    let selection = selection_story(meta, value, &names, &candidates);
    if let Some((told, _)) = &selection {
        plain.push(told.clone());
    }

    // How well it fits, and how sure the link is.
    if empty {
        // The constant alone: the selection's words say so.
    } else if flat {
        plain.push(m("plainFitFlat", &[("response", response.clone())]));
    } else if exact {
        plain.push(m("plainFitExact", &[("response", response.clone())]));
    } else {
        let mut fits = vec![m(
            "plainFitExplains",
            &[
                ("rsq", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
                ("response", response.clone()),
                ("s", sig(s.unwrap_or(f64::NAN))),
            ],
        )];
        match f(&value["rSquaredPred"]) {
            Some(pred) if pred > 0.0 => fits.push(m("plainFitPredicts", &[("pred", num("fixed2", 100.0 * pred))])),
            Some(_) => fits.push(p("plainFitPredictsNone")),
            None => {}
        }
        plain.push(join(fits));
    }
    let real = model_p.is_some_and(|p_value| p_value < ALPHA);
    if let Some(model_p) = model_p {
        plain.push(join(vec![
            m("plainFitHowSure", &[("response", response.clone()), ("p", p_value(model_p)), ("chance", chance(model_p))]),
            m(
                match (real, selection.is_some()) {
                    (true, true) => "plainFitRealChosen",
                    (true, false) => "plainFitReal",
                    _ => "plainFitNotReal",
                },
                &[("cutoff", cutoff(ALPHA)), ("response", response.clone())],
            ),
        ]));
    }

    // Which settings matter, and which way.
    let tested: Vec<(usize, f64)> = term_tests.iter().enumerate().filter_map(|(t, test)| Some((t, f(&test["p"])?))).collect();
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
    // A predictor in no other term has one effect, which plain words can tell.
    let alone = |f: usize| terms.iter().filter(|term| term.contains(&f)).count() == 1;
    let mut steps = Vec::new();
    let mut directions = Vec::new();
    for (t, term) in terms.iter().enumerate() {
        let shown = term_tests.get(t).and_then(|test| f(&test["p"])).is_some_and(|p_value| p_value < ALPHA);
        let [factor] = term[..] else { continue };
        if !real || !shown || !alone(factor) {
            continue;
        }
        let candidate = model_terms[t] as u64;
        let own: Vec<&Value> =
            coefficients.iter().filter(|c| c["term"].as_u64() == Some(candidate) && c["aliased"].as_bool() != Some(true)).collect();
        if factor < continuous {
            // A step the predictor's own range holds: the power of ten at most its width.
            let Some(slope) = own.first().and_then(|c| f(&c["coef"])) else { continue };
            let (low, high) = meta["ranges"][factor].as_array().map_or((f64::NAN, f64::NAN), |r| {
                (r.first().and_then(Value::as_f64).unwrap_or(f64::NAN), r.get(1).and_then(Value::as_f64).unwrap_or(f64::NAN))
            });
            let width = high - low;
            let step = if width.is_finite() && width > 0.0 { 10f64.powi(width.log10().floor() as i32) } else { 1.0 };
            let predictor = json!(names[factor]);
            directions.push(m(
                if slope < 0.0 { "plainFitDown" } else { "plainFitUp" },
                &[
                    ("step", sig(step)),
                    ("predictor", predictor.clone()),
                    ("slope", sig(slope.abs() * step)),
                    ("response", response.clone()),
                ],
            ));
            steps.push(m("detailsFitStep", &[("step", sig(step)), ("predictor", predictor), ("slope", sig(slope * step))]));
        } else {
            let factor_meta = &factors[factor - continuous];
            for c in own.iter().take(MOST_LEVELS) {
                let (Some(diff), Some(level)) = (f(&c["coef"]), c["levels"].get(0).and_then(Value::as_u64)) else { continue };
                // A level is told from the first only by its own test, not by its factor's.
                if !f(&c["p"]).is_some_and(|p_value| p_value < ALPHA) {
                    directions.push(m(
                        "plainFitLevelSame",
                        &[("level", factor_meta["levels"][level as usize].clone()), ("reference", factor_meta["levels"][0].clone())],
                    ));
                    continue;
                }
                directions.push(m(
                    if diff < 0.0 { "plainFitLevelDown" } else { "plainFitLevelUp" },
                    &[
                        ("level", factor_meta["levels"][level as usize].clone()),
                        ("diff", sig(diff.abs())),
                        ("response", response.clone()),
                        ("reference", factor_meta["levels"][0].clone()),
                    ],
                ));
            }
        }
    }
    if !directions.is_empty() {
        plain.push(join(directions));
    }
    // Lack of fit.
    if let Some(lack_p) = f(&value["lackOfFit"]["p"]) {
        plain.push(m(if lack_p < ALPHA { "plainFitLackShown" } else { "plainFitLackNone" }, &[("p", p_value(lack_p))]));
    }
    // What could not be worked out.
    let aliased: Vec<Value> =
        coefficients.iter().filter(|c| c["aliased"].as_bool() == Some(true)).map(|c| coefficient_name(meta, c)).collect();
    if !aliased.is_empty() {
        plain.push(m("plainFitAliased", &[("count", count(aliased.len()))]));
    }
    // The predictions at the rows with no response.
    plain.extend(predictions_plain(meta, value, &response));
    // The unusual rows.
    plain.extend(unusual_plain(value));
    // What to do next.
    plain.push(if exact {
        m("plainFitNextExact", &[("response", response.clone())])
    } else if real {
        p("plainFitNextReal")
    } else {
        p("plainFitNextNone")
    });

    // The details.
    let term_names = list(terms.iter().map(|term| json!(term_name(&names, term))).collect());
    let fit_values = [("response", response.clone()), ("terms", term_names), ("n", count(n)), ("p", count(rank))];
    let mut first = Vec::new();
    if empty {
        first.push(m(
            "detailsFitEmpty",
            &[
                ("mean", sig(f(&coefficients.first().map_or(Value::Null, |c| c["coef"].clone())).unwrap_or(f64::NAN))),
                ("s", sig(s.unwrap_or(f64::NAN))),
                ("df", count(n.saturating_sub(1))),
            ],
        ));
    } else if flat || exact {
        first.push(m("detailsFitExact", &fit_values));
        if flat {
            first.push(p("detailsFitFlat"));
        }
    } else {
        let mut values = fit_values.to_vec();
        values.extend([
            ("s", sig(s.unwrap_or(f64::NAN))),
            ("r2", num("fixed2", 100.0 * r_squared.unwrap_or(f64::NAN))),
            ("adj", num("fixed2", 100.0 * f(&value["rSquaredAdj"]).unwrap_or(f64::NAN))),
        ]);
        first.push(m("detailsFitModel", &values));
        first.push(match (f(&value["press"]), f(&value["rSquaredPred"])) {
            (Some(press), Some(pred)) => m("detailsFitPress", &[("press", sig(press)), ("pred", num("fixed2", 100.0 * pred))]),
            _ => p("detailsRegPressNone"),
        });
    }
    details.push(join(first));
    let mut setup = Vec::new();
    if let Some(weights) = meta["weights"].as_str() {
        setup.push(m("detailsFitWeights", &[("weights", json!(weights))]));
    }
    if !factors.is_empty() {
        let references = factors
            .iter()
            .map(|factor| m("detailsFitReference", &[("name", factor["name"].clone()), ("level", factor["levels"][0].clone())]))
            .collect();
        setup.push(m("detailsFitCoding", &[("references", list(references))]));
    }
    if !setup.is_empty() {
        details.push(join(setup));
    }
    if let Some((_, told)) = selection {
        details.extend(told);
    }
    if !flat && !exact && !empty {
        let df = f(&value["error"]["df"]).unwrap_or(f64::NAN);
        if let (Some(f_value), Some(p_value)) = (f(&value["regression"]["f"]), model_p) {
            details.push(m(
                "detailsFitF",
                &[
                    ("f", num("fixed2", f_value)),
                    ("d", count(rank.saturating_sub(1))),
                    ("df", num("count", df)),
                    ("p", super::p_shown(p_value)),
                ],
            ));
        }
        match (f(&value["aicc"]), f(&value["bic"])) {
            (Some(aicc), Some(bic)) => details.push(m("detailsFitCriteria", &[("aicc", num("fixed2", aicc)), ("bic", num("fixed2", bic))])),
            (None, Some(bic)) => details.push(m("detailsFitBicOnly", &[("bic", num("fixed2", bic))])),
            _ => {}
        }
        let largest = coefficients.iter().filter_map(|c| Some((f(&c["vif"])?, c))).max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((vif, c)) = largest {
            details.push(m("detailsFitVif", &[("vif", num("fixed2", vif)), ("term", coefficient_name(meta, c))]));
        }
        let lack = &value["lackOfFit"];
        let pure = &value["pureError"];
        if lack.is_object() && pure.is_object() {
            let settings = n as f64 - f(&pure["df"]).unwrap_or(0.0);
            let shared = [
                ("m", num("count", settings)),
                ("sspe", sig(f(&pure["ss"]).unwrap_or(f64::NAN))),
                ("dfpe", num("count", f(&pure["df"]).unwrap_or(f64::NAN))),
                ("sslof", sig(f(&lack["ss"]).unwrap_or(f64::NAN))),
                ("dflof", num("count", f(&lack["df"]).unwrap_or(f64::NAN))),
            ];
            details.push(match (f(&lack["f"]), f(&lack["p"])) {
                (Some(f_value), Some(p_value)) => {
                    let mut values = shared.to_vec();
                    values.extend([("f", num("fixed2", f_value)), ("p", super::p_shown(p_value))]);
                    m("detailsFitLack", &values)
                }
                _ => m("detailsFitLackExact", &shared),
            });
        } else {
            details.push(p("detailsFitNoLack"));
        }
        if !steps.is_empty() {
            details.push(join(steps));
        }
        let cut = (3.0 * rank as f64 / n as f64).min(0.99);
        details.push(m("detailsFitUnusual", &[("cut", num("fixed4", cut))]));
    }
    if !aliased.is_empty() {
        details.push(m("detailsFitAliased", &[("terms", list(aliased))]));
    }
    if let Some(predictions) = value["predictions"].as_array().filter(|list| !list.is_empty()) {
        details.push(m(
            "detailsFitPredict",
            &[
                ("count", count(predictions.len())),
                ("level", num("number", f(&meta["level"]).unwrap_or(95.0))),
                ("df", num("count", f(&value["error"]["df"]).unwrap_or(f64::NAN))),
            ],
        ));
    }
    details.push(p("detailsFitNumerics"));
    (plain, details)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A group's difference from the first is told only where its own test shows it (M4 review 8):
    /// B differs from A, C does not, though the supplier as a whole matters.
    #[test]
    fn each_level_is_told_by_its_own_test() {
        let meta = json!({
            "response": "Strength", "continuous": [], "categorical": [{"name": "Supplier", "levels": ["A", "B", "C"]}],
            "terms": [[0]], "model": "linear",
        });
        let value = json!({
            "n": 30, "rank": 3, "s": 1.2, "rSquared": 0.6, "rSquaredPred": 0.5,
            "regression": {"p": 0.001}, "terms": [{"p": 0.001}],
            "coefficients": [
                {"term": null, "levels": [], "coef": 50.0, "p": 0.0},
                {"term": 0, "levels": [1], "coef": -3.5, "p": 0.0004},
                {"term": 0, "levels": [2], "coef": -0.110487, "p": 0.856},
            ],
        });
        let text = serde_json::to_string(&fit_regression_story(&meta, &value).0).unwrap();
        assert!(text.contains("plainFitLevelDown") && text.contains("\"B\""), "{text}");
        assert!(text.contains("plainFitLevelSame") && text.contains("\"C\""), "{text}");
        assert_eq!(text.matches("plainFitLevelDown").count(), 1, "{text}");
    }
}
