//! In plain words and The details for partial least squares (P11), with the words of its tables,
//! readings, plots and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p, p_shown};
use crate::scripts::partial_least_squares::term_name;

/// The most columns, rows and responses In plain words names.
const MOST_COLUMNS: usize = 6;
const MOST_ROWS: usize = 8;
const MOST_RESPONSES: usize = 4;
/// Two columns this correlated tell the same story.
const ALIKE: f64 = 0.9;
/// A standardized residual past this is large.
const LARGE: f64 = 2.0;

words! {
    // Tables.
    plsOf: "{caption}: {response}", "{caption}: {response}";
    plsSizesCaption: "How many components", "Cuántos componentes";
    plsComponents: "Components", "Componentes";
    plsXVariance: "X variance (%)", "Varianza de X (%)";
    plsSse: "Error SS", "SC del error";
    plsRsqMean: "Mean R-sq (%)", "R-cuad. media (%)";
    plsRsqPredMean: "Mean R-sq(pred) (%)", "R-cuad.(pred.) media (%)";
    plsRsqOf: "{response}: R-sq (%)", "{response}: R-cuad. (%)";
    plsRsqPredOf: "{response}: R-sq(pred) (%)", "{response}: R-cuad.(pred.) (%)";
    plsUsed: "used", "usado";
    plsSummaryCaption: "How closely it predicts, components: {m}", "Qué tan cerca predice, componentes: {m}";
    plsResponse: "Response", "Respuesta";
    plsMiss: "Typical error, rows left out", "Error típico, filas apartadas";
    plsSd: "StDev of the response", "Desv. est. de la respuesta";
    plsStandardized: "Standardized coef", "Coef. estandarizado";
    plsVip: "VIP", "VIP";
    plsWeightsCaption: "X weights", "Pesos de X";
    plsLoadingsCaption: "Loadings", "Cargas";
    plsComponent: "Component {k}", "Componente {k}";
    plsResponseRow: "{response} (response)", "{response} (respuesta)";
    plsScoresCaption: "Scores", "Puntuaciones";
    plsLeverage: "Leverage", "Influencia";
    plsFitsCaption: "Fits and residuals", "Ajustes y residuos";
    plsLeftOutFit: "Predicted without the row", "Predicho sin la fila";
    plsMeasured: "Measured", "Medido";
    // Readings.
    plsReadChosen: "Of 1 to {tried} components, {m} give the largest R-sq(pred), {pred}%, so the model has {m}.", "De 1 a {tried} componentes, {m} dan la R-cuad.(pred.) más grande, {pred}%, así que el modelo tiene {m}.";
    plsReadChosenMean: "Of 1 to {tried} components, {m} give the largest R-sq(pred) averaged over the responses, {pred}%, so the model has {m}.", "De 1 a {tried} componentes, {m} dan la R-cuad.(pred.) promedio de las respuestas más grande, {pred}%, así que el modelo tiene {m}.";
    plsReadGiven: "Components used: {m}. No row was left out, so nothing here says how well the model predicts new rows.", "Componentes usados: {m}. No se apartó ninguna fila, así que nada aquí dice qué tan bien predice el modelo filas nuevas.";
    plsReadClose: "With fewer components, {m}, the R-sq(pred) is {pred}%, within a point of the largest: the simpler model does about as well.", "Con menos componentes, {m}, la R-cuad.(pred.) es {pred}%, a menos de un punto de la más grande: el modelo más simple hace casi lo mismo.";
    plsReadPredicts: "{response}: R-sq = {rsq}% on the rows fitted and R-sq(pred) = {pred}% on rows left out.", "{response}: R-cuad. = {rsq}% en las filas ajustadas y R-cuad.(pred.) = {pred}% en las filas apartadas.";
    plsReadNoUse: "{response}: R-sq = {rsq}% on the rows fitted, but R-sq(pred) = {pred}% on rows left out: the model predicts no better than the average.", "{response}: R-cuad. = {rsq}% en las filas ajustadas, pero R-cuad.(pred.) = {pred}% en las filas apartadas: el modelo no predice mejor que el promedio.";
    plsReadFit: "{response}: R-sq = {rsq}% on the rows fitted.", "{response}: R-cuad. = {rsq}% en las filas ajustadas.";
    plsReadExact: "{response}: the model gives every row exactly, so there is no test.", "{response}: el modelo da todas las filas exactamente, así que no hay prueba.";
    plsReadImportant: "Terms with a VIP above 1, the most important first: {terms}.", "Términos con un VIP mayor que 1, del más importante al menos: {terms}.";
    plsReadLeftOut: "Left out, having one value in every row: {terms}.", "Quedan fuera, por tener un solo valor en todas las filas: {terms}.";
    // Plots.
    plsSelectionTitle: "R-sq by number of components", "R-cuad. por número de componentes";
    plsPercent: "R-sq (%)", "R-cuad. (%)";
    plsPercentMean: "R-sq, mean of the responses (%)", "R-cuad., media de las respuestas (%)";
    plsRsqSeries: "R-sq", "R-cuad.";
    plsRsqPredSeries: "R-sq(pred)", "R-cuad.(pred.)";
    plsSelectionKey: "R-sq always rises with another component; R-sq(pred), on rows left out, peaks where more of them only follow noise. The dot is the model used; an R-sq(pred) below −100% is not drawn.", "La R-cuad. siempre sube con otro componente; la R-cuad.(pred.), en filas apartadas, llega a su máximo donde más componentes solo siguen el ruido. El punto es el modelo usado; una R-cuad.(pred.) menor que −100% no se dibuja.";
    plsSelectionGivenKey: "R-sq always rises with another component, so it cannot say how many to use: leave rows out for that. The dot is the model used.", "La R-cuad. siempre sube con otro componente, así que no puede decir cuántos usar: aparta filas para eso. El punto es el modelo usado.";
    plsPredictedTitle: "Predicted without the row against measured", "Predicho sin la fila contra medido";
    plsFittedTitle: "Fitted against measured", "Ajustado contra medido";
    plsEqual: "Predicted equals measured", "Predicho igual a medido";
    plsPredictedKey: "Each row predicted by a model that never saw it. The closer the points lie to the dashed line, the better the model predicts.", "Cada fila predicha por un modelo que nunca la vio. Entre más cerca estén los puntos de la línea punteada, mejor predice el modelo.";
    plsFittedKey: "Each row's fit. The closer the points lie to the dashed line, the closer the model follows the rows it was fitted to.", "El ajuste de cada fila. Entre más cerca estén los puntos de la línea punteada, más de cerca sigue el modelo las filas con las que se ajustó.";
    plsCoefTitle: "Standardized coefficients", "Coeficientes estandarizados";
    plsTermNumber: "Term, in the order of the table", "Término, en el orden de la tabla";
    plsCoefKey: "How many standard deviations the response moves for one of each term, the others held: long stretches on one side of 0 are what the model reads.", "Cuántas desviaciones estándar se mueve la respuesta por una de cada término, con los demás fijos: los tramos largos de un lado del 0 son lo que lee el modelo.";
    plsScoreTitle: "Score plot", "Gráfica de puntuaciones";
    plsScoreKey: "Each point is a row, by its first two components. Points far from the rest pull the model toward them; clumps are rows of different kinds.", "Cada punto es una fila, por sus dos primeros componentes. Los puntos lejos del resto jalan el modelo hacia ellos; los grupos son filas de distinto tipo.";
    plsLoadingTitle: "Loading plot", "Gráfica de cargas";
    plsLoadingKey: "How each term goes with the first two components: terms that point the same way move together, and terms that point opposite ways move against each other.", "Cómo va cada término con los dos primeros componentes: los términos que apuntan hacia el mismo lado se mueven juntos, y los que apuntan a lados opuestos se mueven al revés.";
    // Glossary.
    plsComponentTerm: "Component", "Componente";
    glossaryPlsComponent: "A weighted sum of the standardized predictors, chosen to share as much as it can with the responses. The model regresses the responses on a few of them instead of on every predictor.", "Una suma ponderada de los predictores estandarizados, elegida para compartir lo más posible con las respuestas. El modelo ajusta las respuestas a unos cuantos de ellos en vez de a cada predictor.";
    plsRsqPredTerm: "R-sq(pred)", "R-cuad.(pred.)";
    glossaryPlsRsqPred: "The share of the response's variation the model predicts in rows left out of its fit: 1 − PRESS/SST. Below 0, the average predicts better.", "La parte de la variación de la respuesta que el modelo predice en filas apartadas de su ajuste: 1 − PRESS/SCT. Menor que 0, el promedio predice mejor.";
    plsStandardizedTerm: "Standardized coefficient", "Coeficiente estandarizado";
    glossaryPlsStandardized: "How many of its standard deviations the response moves for one standard deviation of the term, the others held, so terms in different units compare.", "Cuántas de sus desviaciones estándar se mueve la respuesta por una desviación estándar del término, con los demás fijos, para comparar términos en unidades distintas.";
    plsVipTerm: "VIP", "VIP";
    glossaryPlsVip: "Variable importance in the projection: how much a term counts in the components, weighted by what each explains of the responses. The squares average 1, so above 1 is more than its share.", "Importancia de la variable en la proyección: cuánto cuenta un término en los componentes, ponderado por lo que cada uno explica de las respuestas. Los cuadrados promedian 1, así que más de 1 es más que su parte.";
    plsLeverageTerm: "Leverage", "Influencia";
    glossaryPlsLeverage: "How far a row's components lie from the middle of the others': 1/n plus its scores' squares over their sums.", "Qué tan lejos quedan los componentes de una fila del centro de los demás: 1/n más los cuadrados de sus puntuaciones entre sus sumas.";
    // In plain words.
    plainPlsAsk: "You asked for a rule that predicts {responses} from {columns}, using the {n} rows where all of them were recorded.", "Pediste una regla que prediga {responses} a partir de {columns}, con las {n} filas donde se registró todo.";
    plainPlsColumns: "{count} columns together", "{count} columnas juntas";
    plainPlsUp: "{first} and {second} rise and fall together, so closely that these rows cannot say which of the two does the work.", "{first} y {second} suben y bajan juntos, tan de cerca que estas filas no pueden decir cuál de los dos hace el trabajo.";
    plainPlsDown: "When {first} is high, {second} is low, so closely that these rows cannot say which of the two does the work.", "Cuando {first} es alto, {second} es bajo, tan de cerca que estas filas no pueden decir cuál de los dos hace el trabajo.";
    plainPlsBlends: "Rather than give each column a say of its own, StatLab mixes them into a few blends. Each blend is a recipe with some of every column, made to follow {responses} as closely as it can.", "En vez de darle a cada columna una voz propia, StatLab las combina en unas cuantas mezclas. Cada mezcla es una receta con algo de cada columna, hecha para seguir a {responses} lo más de cerca que puede.";
    plainPlsOne: "The rule is a straight line along {column}.", "La regla es una línea recta a lo largo de {column}.";
    plainPlsHidOne: "How many blends? StatLab hid one row at a time, predicted it from the others, and compared the prediction with what was measured.", "¿Cuántas mezclas? StatLab escondió una fila a la vez, la predijo con las demás y comparó la predicción con lo medido.";
    plainPlsHidRuns: "How many blends? StatLab hid rows in runs of {size}, predicted them from the others, and compared the predictions with what was measured.", "¿Cuántas mezclas? StatLab escondió las filas en tramos de {size}, las predijo con las demás y comparó las predicciones con lo medido.";
    plainPlsHidGroups: "How many blends? StatLab hid the rows of each {group} in turn, predicted them from the others, and compared the predictions with what was measured.", "¿Cuántas mezclas? StatLab escondió por turno las filas de cada {group}, las predijo con las demás y comparó las predicciones con lo medido.";
    plainPlsBest: "The hidden rows came out closest with {m}.", "Las filas escondidas salieron más cerca con {m}.";
    plainPlsBlendOne: "one blend", "una mezcla";
    plainPlsBlendMany: "{count} blends", "{count} mezclas";
    plainPlsClose: "With only {m} they come out almost as close, so a simpler rule is there if you prefer it.", "Con solo {m} salen casi igual de cerca, así que hay una regla más simple si la prefieres.";
    plainPlsGiven: "The rule uses {m}, and no rows were hidden to test it, so nothing here says how well it would do on new rows.", "La regla usa {m}, y no se escondió ninguna fila para probarla, así que nada aquí dice qué tal lo haría con filas nuevas.";
    plainPlsMissGood: "How good is it? On rows it had not seen, its typical miss in {response} was {miss}. Guessing the average every time would miss by about {sd}, so the rule takes away much of the doubt.", "¿Qué tan buena es? En filas que no había visto, su error típico en {response} fue {miss}. Adivinar siempre el promedio fallaría por unos {sd}, así que la regla quita buena parte de la duda.";
    plainPlsMissSome: "How good is it? On rows it had not seen, its typical miss in {response} was {miss}. Guessing the average every time would miss by about {sd}, so the rule helps, but only somewhat.", "¿Qué tan buena es? En filas que no había visto, su error típico en {response} fue {miss}. Adivinar siempre el promedio fallaría por unos {sd}, así que la regla ayuda, pero solo un poco.";
    plainPlsMissNone: "How good is it? On rows it had not seen, its typical miss in {response} was {miss}. Guessing the average every time does as well, at about {sd}, so there is no sign that these columns can tell what a new row's {response} will be.", "¿Qué tan buena es? En filas que no había visto, su error típico en {response} fue {miss}. Adivinar siempre el promedio hace lo mismo, con unos {sd}, así que no hay señal de que estas columnas puedan decir cuánto será {response} en una fila nueva.";
    plainPlsRosier: "On the rows it learned from it looks better than that, with a typical miss of {s}. Trust the hidden rows instead: a rule always flatters itself on what it has already seen.", "En las filas de las que aprendió se ve mejor que eso, con un error típico de {s}. Confía mejor en las filas escondidas: una regla siempre se ve bien con lo que ya vio.";
    plainPlsSeen: "On the rows it learned from, its typical miss in {response} is {s}, where guessing the average every time would miss by about {sd}. A rule always looks better on rows it has already seen.", "En las filas de las que aprendió, su error típico en {response} es {s}, mientras que adivinar siempre el promedio fallaría por unos {sd}. Una regla siempre se ve mejor en filas que ya vio.";
    plainPlsExact: "The rule gives {response} exactly in every row, so luck plays no part. That is unusual in measured data; check that {response} was not worked out from these same columns.", "La regla da {response} exactamente en todas las filas, así que el azar no tiene nada que ver. Eso es raro en datos medidos; revisa que {response} no se haya calculado con estas mismas columnas.";
    plainPlsRest: "The table gives the other responses.", "La tabla da las demás respuestas.";
    plainPlsCounts: "Some columns count for more than others.", "Unas columnas cuentan más que otras.";
    plainPlsHigher: "The higher these are, the more {response} the rule predicts, the other columns staying as they are: {terms}.", "Cuanto más altas son estas, más {response} predice la regla, si las demás columnas se quedan como están: {terms}.";
    plainPlsLower: "The higher these are, the less {response} it predicts: {terms}.", "Cuanto más altas son estas, menos {response} predice: {terms}.";
    plainPlsShareOf: "For {terms}, higher means that the row comes from there.", "Para {terms}, más alta quiere decir que la fila viene de ahí.";
    plainPlsNotCause: "That is how the rule adds the columns up, not proof that turning one column alone would move {responses} the same way.", "Así suma la regla las columnas; no es prueba de que mover una sola movería {responses} de la misma forma.";
    plainPlsConstant: "{terms} had the same value in every row, so nothing can be said about it.", "{terms} tuvo el mismo valor en todas las filas, así que no se puede decir nada de eso.";
    plainPlsFarOne: "Row {rows} lands more than twice the typical miss away from the rule. Check what was recorded there before you trust it.", "La fila {rows} cae a más del doble del error típico de la regla. Revisa qué se registró ahí antes de confiar en ella.";
    plainPlsFarMany: "Rows {rows} land more than twice the typical miss away from the rule. Check what was recorded there before you trust it.", "Las filas {rows} caen a más del doble del error típico de la regla. Revisa qué se registró ahí antes de confiar en ella.";
    plainPlsPredict: "For row {row}, which has no {response} yet, the rule predicts {fit}; a new measurement there likely lies between {low} and {high}.", "Para la fila {row}, que todavía no tiene {response}, la regla predice {fit}; una medición nueva ahí probablemente está entre {low} y {high}.";
    plainPlsPredictExact: "For row {row}, which has no {response} yet, the rule predicts {fit}.", "Para la fila {row}, que todavía no tiene {response}, la regla predice {fit}.";
    plainPlsBeyond: "That row is outside what you measured, so it is a guess that things go on the same way there.", "Esa fila está fuera de lo que mediste, así que es una suposición de que ahí todo sigue igual.";
    plainPlsMorePredictions: "The table predicts {count} more rows.", "La tabla predice {count} filas más.";
    plainPlsNextGood: "Next, predict a few new rows, measure them too, and see that the misses are about as small as said here. Use the rule only for rows like these.", "Siguiente paso: predice unas cuantas filas nuevas, mídelas también y comprueba que los errores sean más o menos tan chicos como aquí se dice. Usa la regla solo para filas como estas.";
    plainPlsNextNone: "Next, do not predict with this rule. Look for other columns that might tell {responses}, or record more rows over a wider range.", "Siguiente paso: no predigas con esta regla. Busca otras columnas que puedan decir algo de {responses}, o registra más filas en un rango más amplio.";
    plainPlsNextTest: "Next, run it again leaving out one row at a time. That chooses how many blends to use and shows how the rule does on rows it has not seen.", "Siguiente paso: córrelo otra vez apartando una fila a la vez. Eso elige cuántas mezclas usar y muestra cómo le va a la regla con filas que no ha visto.";
    // The details.
    detailsPlsModel: "Partial least squares on {k} standardized predictor columns, by the model NIPALS builds (Geladi and Kowalski, Analytica Chimica Acta 185, 1986): each component's weights w, of length 1, maximize what its scores t = Xw share with the responses; its loadings are p = Xᵀt/tᵀt and q = Yᵀt/tᵀt, and both are taken off before the next. The standardized coefficients are W(PᵀW)⁻¹Qᵀ, and each raw one is that times s(y)/s(x). It is worked on the cross-products (Dayal and MacGregor, Journal of Chemometrics 11, 1997) in double-double arithmetic.", "Mínimos cuadrados parciales sobre {k} columnas predictoras estandarizadas, con el modelo que construye NIPALS (Geladi y Kowalski, Analytica Chimica Acta 185, 1986): los pesos w de cada componente, de longitud 1, maximizan lo que sus puntuaciones t = Xw comparten con las respuestas; sus cargas son p = Xᵀt/tᵀt y q = Yᵀt/tᵀt, y ambas se quitan antes del siguiente. Los coeficientes estandarizados son W(PᵀW)⁻¹Qᵀ, y cada uno sin estandarizar es ese por s(y)/s(x). Se calcula sobre los productos cruzados (Dayal y MacGregor, Journal of Chemometrics 11, 1997) en aritmética doble-doble.";
    detailsPlsSeveral: "With several responses, w is the leading eigenvector of the predictors' share, found exactly rather than by NIPALS's iteration; the components are common to all of them, and their number is the one with the largest mean R-sq(pred).", "Con varias respuestas, w es el vector propio principal de lo que comparten los predictores, hallado exactamente en vez de con la iteración de NIPALS; los componentes son comunes a todas, y su número es el de la mayor R-cuad.(pred.) media.";
    detailsPlsCoded: "Each categorical predictor is a column of 1 and 0 for each level but its first, standardized like the rest.", "Cada predictor categórico es una columna de 1 y 0 por cada nivel menos el primero, estandarizada como las demás.";
    detailsPlsLinear: "The model is linear in the predictors: add a column of their products or squares (Calc › Calculator) if the response bends.", "El modelo es lineal en los predictores: agrega una columna con sus productos o cuadrados (Cálculo › Calculadora) si la respuesta se curva.";
    detailsPlsFolds: "Cross-validation left out {parts} parts in turn and fitted the rest, centered and scaled anew each time, so a row has no say in its own prediction; PRESS = Σ(y − ŷ without the row)² and R-sq(pred) = 1 − PRESS/SST. Tried: 1 to {tried} components; the largest is {pred}% with {m}, the fewest when equal. A negative R-sq(pred) is given as it is, where common quality software prints 0.", "La validación cruzada apartó {parts} partes por turno y ajustó el resto, centrado y escalado de nuevo cada vez, así que una fila no opina en su propia predicción; PRESS = Σ(y − ŷ sin la fila)² y R-cuad.(pred.) = 1 − PRESS/SCT. Se probaron de 1 a {tried} componentes; la mayor es {pred}% con {m}, los menos cuando empatan. Una R-cuad.(pred.) negativa se da como es, donde el software de calidad habitual escribe 0.";
    detailsPlsFit: "{response}: SSE = {sse} of SST = {sst}, R² = {rsq}%, s = √(SSE/(n − m − 1)) = {s} with n = {n} and m = {m}, F({m}, {df}) = {f}, p = {p}.", "{response}: SCE = {sse} de SCT = {sst}, R² = {rsq}%, s = √(SCE/(n − m − 1)) = {s} con n = {n} y m = {m}, F({m}, {df}) = {f}, p = {p}.";
    detailsPlsExact: "{response}: every row lies on the model, so SSE = 0 and there is no F test or interval.", "{response}: todas las filas están sobre el modelo, así que SCE = 0 y no hay prueba F ni intervalo.";
    detailsPlsHopeful: "The F test and the intervals take the components as if they had been given, though they were built by looking at the responses, so they are somewhat hopeful: judge the model by R-sq(pred).", "La prueba F y los intervalos toman los componentes como si estuvieran dados, aunque se construyeron mirando las respuestas, así que son algo optimistas: juzga el modelo por la R-cuad.(pred.).";
    detailsPlsTogether: "The most correlated pair of terms from different predictors: {first} and {second}, r = {r}. Least squares would split their joint effect almost arbitrarily; the components keep it shared, at the price of coefficients biased toward 0.", "El par de términos más correlacionado de predictores distintos: {first} y {second}, r = {r}. Los mínimos cuadrados repartirían su efecto conjunto casi al azar; los componentes lo mantienen compartido, a cambio de coeficientes sesgados hacia 0.";
    detailsPlsVip: "VIPⱼ = √(k·Σ SSₐwₐⱼ²/Σ SSₐ), SSₐ being what component a explains of the standardized responses; the largest is {term}'s, {vip}.", "VIPⱼ = √(k·Σ SCₐwₐⱼ²/Σ SCₐ), donde SCₐ es lo que el componente a explica de las respuestas estandarizadas; el mayor es el de {term}, {vip}.";
    detailsPlsFar: "A row is listed as unusual when its standardized residual e/(s√(1 − h)) passes 2 or its leverage h = 1/n + Σ t²/tᵀt passes 3(m + 1)/n = {limit}.", "Una fila se lista como poco común cuando su residuo estandarizado e/(s√(1 − h)) pasa de 2 o su influencia h = 1/n + Σ t²/tᵀt pasa de 3(m + 1)/n = {limit}.";
    detailsPlsPredict: "At a new row the fit's standard error is s√h and a new value's s√(1 + h), each times Student's t on {df} degrees of freedom.", "En una fila nueva el error estándar del ajuste es s√h y el de un valor nuevo s√(1 + h), cada uno por la t de Student con {df} grados de libertad.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// A number of the result in a format, null left as missing.
fn shown(format: &str, value: &Value) -> Value {
    num(format, f(value).unwrap_or(f64::NAN))
}

fn sig(value: &Value) -> Value {
    shown("sig6", value)
}

fn count(k: usize) -> Value {
    num("count", k as f64)
}

/// The leverage past which a row is listed.
fn leverage_limit(value: &Value) -> f64 {
    let (n, m) = (f(&value["n"]).unwrap_or(f64::NAN), f(&value["chosen"]).unwrap_or(f64::NAN));
    3.0 * (m + 1.0) / n
}

/// The rows far from the rest: each row's place, its response's, and whether its residual is large
/// and its leverage is. A row that only its leverage lists is listed once, with the first response.
pub fn far_from_the_rest(value: &Value) -> Vec<(usize, usize, bool, bool)> {
    let limit = leverage_limit(value);
    let responses = value["responses"].as_array().cloned().unwrap_or_default();
    let mut far = Vec::new();
    for (i, h) in value["leverage"].as_array().into_iter().flatten().enumerate() {
        let apart = f(h).is_some_and(|h| h > limit);
        let large: Vec<usize> =
            (0..responses.len()).filter(|&k| f(&responses[k]["standardizedResiduals"][i]).is_some_and(|r| r.abs() > LARGE)).collect();
        if large.is_empty() && apart {
            far.push((i, 0, false, true));
        }
        far.extend(large.into_iter().map(|k| (i, k, true, apart)));
    }
    far
}

/// A number of blends, in words.
fn blends(k: usize) -> Value {
    if k == 1 { p("plainPlsBlendOne") } else { m("plainPlsBlendMany", &[("count", count(k))]) }
}

/// In plain words and The details of a partial least squares regression.
pub fn pls_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let names: Vec<Value> = meta["responses"].as_array().cloned().unwrap_or_default();
    let responses: Vec<Value> = value["responses"].as_array().cloned().unwrap_or_default();
    let all: Vec<Value> = value["terms"].as_array().cloned().unwrap_or_default();
    let terms: Vec<Value> = all.iter().map(|term| json!(term_name(meta, term))).collect();
    let varies: Vec<bool> = all.iter().map(|term| term["varies"].as_bool() == Some(true)).collect();
    let used = varies.iter().filter(|varies| **varies).count();
    let columns: Vec<Value> = meta["continuous"]
        .as_array()
        .into_iter()
        .flatten()
        .cloned()
        .chain(meta["categorical"].as_array().into_iter().flatten().map(|own| own["name"].clone()))
        .collect();
    let (n, chosen) = (f(&value["n"]).unwrap_or(0.0) as usize, f(&value["chosen"]).unwrap_or(1.0) as usize);
    let sizes: Vec<Value> = value["sizes"].as_array().cloned().unwrap_or_default();
    let validated = !value["parts"].is_null();
    let told: Vec<Value> = names.iter().take(MOST_RESPONSES).cloned().collect();
    let called = list(told.clone());
    let exact = |own: &Value| own["f"].is_null();
    let useful = |own: &Value| f(&own["rSquaredPred"]).is_some_and(|pred| pred > 0.0);
    let (mut plain, mut details) = (Vec::new(), Vec::new());

    // The question, and why the columns are blended.
    let from = if columns.len() <= MOST_COLUMNS { list(columns.clone()) } else { m("plainPlsColumns", &[("count", count(columns.len()))]) };
    let mut opening = vec![m("plainPlsAsk", &[("responses", called.clone()), ("columns", from), ("n", count(n))])];
    let pair = &value["together"];
    let at = |key: &str| f(&pair[key]).map(|j| terms[j as usize].clone()).unwrap_or_default();
    let r = f(&pair["correlation"]);
    if let Some(r) = r.filter(|r| r.abs() >= ALIKE) {
        opening.push(m(if r > 0.0 { "plainPlsUp" } else { "plainPlsDown" }, &[("first", at("first")), ("second", at("second"))]));
    }
    if used > 1 {
        opening.push(m("plainPlsBlends", &[("responses", called.clone())]));
    } else if let Some(j) = varies.iter().position(|varies| *varies) {
        opening.push(m("plainPlsOne", &[("column", terms[j].clone())]));
    }
    plain.push(join(opening));

    // How many blends.
    if used > 1 {
        let mut how = Vec::new();
        if validated {
            how.push(match meta["validation"].as_str() {
                Some("runs") => m("plainPlsHidRuns", &[("size", count(f(&meta["size"]).unwrap_or(1.0) as usize))]),
                Some("groups") => m("plainPlsHidGroups", &[("group", meta["groups"].clone())]),
                _ => p("plainPlsHidOne"),
            });
            how.push(m("plainPlsBest", &[("m", blends(chosen))]));
            if let Some(close) = f(&value["close"]).map(|close| close as usize).filter(|&close| close < chosen) {
                how.push(m("plainPlsClose", &[("m", blends(close))]));
            }
        } else {
            how.push(m("plainPlsGiven", &[("m", blends(chosen))]));
        }
        plain.push(join(how));
    }

    // How good it is.
    for (name, own) in told.iter().zip(&responses) {
        if exact(own) {
            plain.push(m("plainPlsExact", &[("response", name.clone())]));
            continue;
        }
        let parts = |more: &[(&'static str, &Value)]| -> Vec<(&'static str, Value)> {
            let mut all = vec![("response", name.clone()), ("sd", sig(&own["sd"]))];
            all.extend(more.iter().map(|(key, value)| (*key, sig(value))));
            all
        };
        let Some(pred) = f(&own["rSquaredPred"]) else {
            plain.push(m("plainPlsSeen", &parts(&[("s", &own["s"])])));
            continue;
        };
        let key = if pred >= 0.5 {
            "plainPlsMissGood"
        } else if pred > 0.0 {
            "plainPlsMissSome"
        } else {
            "plainPlsMissNone"
        };
        let mut said = vec![m(key, &parts(&[("miss", &own["predictionError"])]))];
        if f(&own["rSquared"]).unwrap_or(0.0) - pred > 0.2 && f(&own["s"]) < f(&own["predictionError"]) {
            said.push(m("plainPlsRosier", &[("s", sig(&own["s"]))]));
        }
        plain.push(join(said));
    }
    if names.len() > told.len() {
        plain.push(p("plainPlsRest"));
    }

    // What counts.
    let (mut counts, mut named) = (Vec::new(), Vec::new());
    for (name, own) in told.iter().zip(&responses).filter(|(_, own)| exact(own) || !validated || useful(own)) {
        let mut ranked: Vec<(usize, f64)> = own["standardized"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(j, _)| varies[*j])
            .filter_map(|(j, v)| Some((j, f(v)?)))
            .collect();
        ranked.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
        let largest = ranked.first().map_or(0.0, |own| own.1.abs());
        let most: Vec<(usize, f64)> = ranked.into_iter().take_while(|(_, v)| v.abs() >= 0.5 * largest && *v != 0.0).take(6).collect();
        if used > 1 {
            for (key, up) in [("plainPlsHigher", true), ("plainPlsLower", false)] {
                let own: Vec<Value> = most.iter().filter(|(_, v)| (*v > 0.0) == up).map(|(j, _)| terms[*j].clone()).collect();
                if !own.is_empty() {
                    counts.push(m(key, &[("response", name.clone()), ("terms", list(own))]));
                }
            }
            named.extend(most.iter().map(|(j, _)| *j).filter(|&j| !all[j]["level"].is_null()));
        }
    }
    if !counts.is_empty() {
        counts.insert(0, p("plainPlsCounts"));
        named.sort_unstable();
        named.dedup();
        if !named.is_empty() {
            counts.push(m("plainPlsShareOf", &[("terms", list(named.iter().map(|&j| terms[j].clone()).collect()))]));
        }
        counts.push(m("plainPlsNotCause", &[("responses", called.clone())]));
        plain.push(join(counts));
    }
    let constant: Vec<Value> = terms.iter().zip(&varies).filter(|(_, varies)| !**varies).map(|(name, _)| name.clone()).take(5).collect();
    if !constant.is_empty() {
        plain.push(m("plainPlsConstant", &[("terms", list(constant))]));
    }

    // The rows far from it.
    let mut far: Vec<usize> = far_from_the_rest(value).into_iter().filter(|own| own.2).map(|own| own.0).collect();
    far.dedup();
    if !far.is_empty() {
        let rows: Vec<Value> = far.iter().take(MOST_ROWS).map(|&i| shown("count", &value["rows"][i])).collect();
        plain.push(m(if rows.len() == 1 { "plainPlsFarOne" } else { "plainPlsFarMany" }, &[("rows", list(rows))]));
    }

    // The predictions, when the rule is any good.
    let predictions: Vec<Value> = value["predictions"].as_array().cloned().unwrap_or_default();
    let worth: Vec<usize> = (0..told.len().min(2)).filter(|&k| !validated || exact(&responses[k]) || useful(&responses[k])).collect();
    if !worth.is_empty() {
        for at in predictions.iter().take(4) {
            let mut said: Vec<Value> = worth
                .iter()
                .map(|&k| {
                    let own = &at["responses"][k];
                    let key = if exact(&responses[k]) { "plainPlsPredictExact" } else { "plainPlsPredict" };
                    let mut parts = vec![("row", shown("count", &at["row"])), ("response", told[k].clone()), ("fit", sig(&own["fit"]))];
                    if key == "plainPlsPredict" {
                        parts.extend([("low", sig(&own["piLower"])), ("high", sig(&own["piUpper"]))]);
                    }
                    m(key, &parts)
                })
                .collect();
            if at["beyond"].as_bool() == Some(true) {
                said.push(p("plainPlsBeyond"));
            }
            plain.push(join(said));
        }
        if predictions.len() > 4 {
            plain.push(m("plainPlsMorePredictions", &[("count", count(predictions.len() - 4))]));
        }
    }
    plain.push(if !validated {
        p("plainPlsNextTest")
    } else if responses.iter().any(|own| exact(own) || useful(own)) {
        p("plainPlsNextGood")
    } else {
        m("plainPlsNextNone", &[("responses", called)])
    });

    // The details.
    let mut method = vec![m("detailsPlsModel", &[("k", count(used))])];
    if names.len() > 1 {
        method.push(p("detailsPlsSeveral"));
    }
    if meta["categorical"].as_array().is_some_and(|own| !own.is_empty()) {
        method.push(p("detailsPlsCoded"));
    }
    method.push(p("detailsPlsLinear"));
    details.push(join(method));
    let share = |own: &Value| num("fixed2", f(own).map_or(f64::NAN, |v| 100.0 * v));
    if validated {
        details.push(m(
            "detailsPlsFolds",
            &[
                ("parts", shown("count", &value["parts"])),
                ("tried", count(sizes.len())),
                ("pred", share(&sizes[chosen - 1]["average"])),
                ("m", count(chosen)),
            ],
        ));
    }
    let mut fits: Vec<Value> = names
        .iter()
        .zip(&responses)
        .map(|(name, own)| {
            if exact(own) {
                return m("detailsPlsExact", &[("response", name.clone())]);
            }
            m(
                "detailsPlsFit",
                &[
                    ("response", name.clone()),
                    ("sse", sig(&own["ssError"])),
                    ("sst", sig(&own["ssTotal"])),
                    ("rsq", share(&own["rSquared"])),
                    ("s", sig(&own["s"])),
                    ("n", count(n)),
                    ("m", count(chosen)),
                    ("df", shown("count", &own["dfError"])),
                    ("f", shown("fixed2", &own["f"])),
                    ("p", p_shown(f(&own["p"]).unwrap_or(f64::NAN))),
                ],
            )
        })
        .collect();
    if responses.iter().any(|own| !exact(own)) {
        fits.push(p("detailsPlsHopeful"));
    }
    details.push(join(fits));
    let mut about = Vec::new();
    if let Some(r) = r {
        about.push(m("detailsPlsTogether", &[("first", at("first")), ("second", at("second")), ("r", num("fixed4", r))]));
    }
    let largest = value["importance"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(j, v)| Some((j, f(v)?)))
        .fold(None, |best: Option<(usize, f64)>, own| if best.is_none_or(|best| own.1 > best.1) { Some(own) } else { best });
    if let Some((j, vip)) = largest {
        about.push(m("detailsPlsVip", &[("term", terms[j].clone()), ("vip", num("fixed3", vip))]));
    }
    about.push(m("detailsPlsFar", &[("limit", num("fixed4", leverage_limit(value)))]));
    if !predictions.is_empty()
        && let Some(own) = responses.iter().find(|own| !exact(own))
    {
        about.push(m("detailsPlsPredict", &[("df", shown("count", &own["dfError"]))]));
    }
    details.push(join(about));
    (plain, details)
}
