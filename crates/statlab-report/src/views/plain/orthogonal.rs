//! In plain words and The details for orthogonal (Deming) regression (P11), with the words of its
//! tables, readings, plot and glossary.

use serde_json::Value;

use super::{chance, join, list, m, num, p, p_shown, share};

/// The most rows In plain words names, and the parts below which its ranges are called rough.
const MOST_ROWS: usize = 8;
const FEW_PARTS: usize = 10;

words! {
    // Tables.
    orCoefficientsCaption: "The line: {y} against {x}, with {percent}% intervals", "La recta: {y} contra {x}, con intervalos del {percent}%";
    orTerm: "Term", "Término";
    orCoef: "Coef", "Coef.";
    orSe: "SE Coef", "EE del coef.";
    orZ: "T", "T";
    orLower: "Lower", "Inferior";
    orUpper: "Upper", "Superior";
    orConstant: "Constant", "Constante";
    orSlope: "Slope: {x}", "Pendiente: {x}";
    orAlikeCaption: "Against two instruments that read alike", "Contra dos instrumentos que leen lo mismo";
    orAlikeValue: "They would give", "Darían";
    orDiffers: "differs", "difiere";
    orNoSign: "no sign of a difference", "sin señal de diferencia";
    orJackCaption: "The same by the jackknife: {percent}% intervals from the line refitted without each part", "Lo mismo por el jackknife: intervalos del {percent}% con la recta reajustada sin cada pieza";
    orJackSe: "Jackknife SE", "EE jackknife";
    orErrorsCaption: "The errors about the line", "Los errores alrededor de la recta";
    orSource: "Source", "Fuente";
    orVariance: "Variance", "Varianza";
    orSd: "StDev", "Desv. est.";
    orErrorOf: "Error of {name}", "Error de {name}";
    orErrorOfAverage: "Error of {name}, averaged over {k}", "Error de {name}, promediado en {k}";
    orTrue: "True sizes, on {x}", "Tamaños verdaderos, en {x}";
    orRepeatsCaption: "Repeated readings of the same part", "Lecturas repetidas de la misma pieza";
    orInstrument: "Instrument", "Instrumento";
    orReadings: "Readings a part", "Lecturas por pieza";
    orDf: "DF", "GL";
    orSummaryCaption: "Summary", "Resumen";
    orParts: "Parts", "Piezas";
    orRatio: "Error variance ratio δ ({y}/{x})", "Razón de varianzas del error δ ({y}/{x})";
    orCorrelation: "Correlation", "Correlación";
    orLsConstant: "Least-squares constant", "Constante por mínimos cuadrados";
    orLsSlope: "Least-squares slope", "Pendiente por mínimos cuadrados";
    orAtCaption: "The line at values of {x}, with {percent}% intervals", "La recta en valores de {x}, con intervalos del {percent}%";
    orLine: "Line", "Recta";
    orSeLine: "SE", "EE";
    orGap: "Gap: {y} − {x}", "Brecha: {y} − {x}";
    orSmallest: "smallest part", "pieza más chica";
    orMiddle: "mean of the parts", "media de las piezas";
    orLargest: "largest part", "pieza más grande";

    // Readings.
    orEquation: "{y} = {constant} + {slope}·{x}.", "{y} = {constant} + {slope}·{x}.";
    orEquationMinus: "{y} = {constant} − {slope}·{x}.", "{y} = {constant} − {slope}·{x}.";
    orReadSlopeAlike: "The slope's {percent}% interval, {lower} to {upper}, contains 1: no evidence that the difference between the two changes with size.", "El intervalo del {percent}% de la pendiente, de {lower} a {upper}, contiene el 1: no hay evidencia de que la diferencia entre los dos cambie con el tamaño.";
    orReadSlopeDiffers: "The slope's {percent}% interval, {lower} to {upper}, leaves out 1: the difference between the two changes with size.", "El intervalo del {percent}% de la pendiente, de {lower} a {upper}, no contiene el 1: la diferencia entre los dos cambia con el tamaño.";
    orReadConstantAlike: "The constant's, {lower} to {upper}, contains 0: no evidence of an offset where {x} reads 0.", "El de la constante, de {lower} a {upper}, contiene el 0: no hay evidencia de un desfase donde {x} marca 0.";
    orReadConstantDiffers: "The constant's, {lower} to {upper}, leaves out 0: there is an offset where {x} reads 0.", "El de la constante, de {lower} a {upper}, no contiene el 0: hay un desfase donde {x} marca 0.";
    orReadGapAlike: "At the parts' mean, {mean}, {y} − {x} is {gap} ({lower} to {upper}): no evidence that the two differ there.", "En la media de las piezas, {mean}, {y} − {x} es {gap} (de {lower} a {upper}): no hay evidencia de que los dos difieran ahí.";
    orReadGapDiffers: "At the parts' mean, {mean}, {y} − {x} is {gap} ({lower} to {upper}): the two differ there.", "En la media de las piezas, {mean}, {y} − {x} es {gap} (de {lower} a {upper}): los dos difieren ahí.";
    orReadSlope: "The slope's {percent}% interval is {lower} to {upper}: {y} moves with {x}.", "El intervalo del {percent}% de la pendiente va de {lower} a {upper}: {y} se mueve con {x}.";
    orReadWeak: "The slope's {percent}% interval, {lower} to {upper}, contains 0: these parts do not show that {y} moves with {x} at all.", "El intervalo del {percent}% de la pendiente, de {lower} a {upper}, contiene el 0: estas piezas no muestran siquiera que {y} se mueva con {x}.";
    orReadExact: "Every part lies exactly on the line.", "Todas las piezas quedan exactamente en la recta.";

    // The plot.
    orTitle: "{y} against {x}, with the line for errors in both", "{y} contra {x}, con la recta para errores en los dos";
    orFitted: "Orthogonal line", "Recta ortogonal";
    orLeastSquares: "Least squares", "Mínimos cuadrados";
    orEqual: "Equal readings", "Lecturas iguales";
    orKey: "The dots are the parts and the solid line the orthogonal one, with its {percent}% confidence band dashed.", "Los puntos son las piezas y la línea continua la recta ortogonal, con su banda de confianza del {percent}% punteada.";

    // Glossary.
    orRatioTerm: "Error variance ratio (δ)", "Razón de varianzas del error (δ)";
    orSlopeTerm: "Slope", "Pendiente";
    orConstantTerm: "Constant", "Constante";
    orJackTerm: "Jackknife", "Jackknife";
    glossaryOrRatio: "the variance of Y's measuring error over X's, from repeated readings of the same parts by each instrument.", "la varianza del error de medición de Y entre la de X, a partir de lecturas repetidas de las mismas piezas con cada instrumento.";
    glossaryOrSlope: "how much Y goes up when X goes up by 1; two instruments that read alike have a slope of 1.", "cuánto sube Y cuando X sube 1; dos instrumentos que leen lo mismo tienen pendiente 1.";
    glossaryOrConstant: "what the line gives for Y where X is 0; two instruments that read alike have a constant of 0.", "lo que la recta da para Y donde X es 0; dos instrumentos que leen lo mismo tienen constante 0.";
    glossaryOrJack: "a standard error from the data alone: the line is fitted again without each part in turn, and the spread of those lines measures how sure it is.", "un error estándar sacado solo de los datos: la recta se ajusta de nuevo sin cada pieza por turno, y la dispersión de esas rectas mide qué tan segura es.";

    // In plain words.
    plainOrAsk: "You measured {n} parts with both {x} and {y}, and asked whether the two read alike. Neither reading is exact, so StatLab drew the straight line that best links the two while allowing for the measuring error in both.", "Mediste {n} piezas con {x} y con {y}, y preguntaste si los dos leen lo mismo. Ninguna de las dos lecturas es exacta, así que StatLab trazó la recta que mejor las une tomando en cuenta el error de medición de ambas.";
    plainOrAskOther: "You asked how {y} goes with {x}, from {n} rows where both were measured. Neither one is measured exactly, so StatLab drew the straight line that best links the two while allowing for the measuring error in both.", "Preguntaste cómo va {y} con {x}, a partir de {n} filas donde se midieron los dos. Ninguno se mide con exactitud, así que StatLab trazó la recta que mejor los une tomando en cuenta el error de medición de ambos.";
    plainOrEven: "It counts on the two erring by the same amount, as you said.", "Cuenta con que los dos se equivocan en la misma cantidad, como dijiste.";
    plainOrTimes: "It counts on {y} erring {times} times as much as {x}, as you said.", "Cuenta con que {y} se equivoca {times} veces lo que {x}, como dijiste.";
    plainOrRepeats: "The repeated readings of each part show how much each one errs: a single reading typically falls {sdX} from its part's average on {x}, and {sdY} on {y}.", "Las lecturas repetidas de cada pieza muestran cuánto se equivoca cada uno: una sola lectura suele quedar a {sdX} del promedio de su pieza con {x}, y a {sdY} con {y}.";
    plainOrGaps: "This is how far {y} reads from {x} on that line: {gapLow} at the smallest part, {low} on {x} (likely between {lowFrom} and {lowTo}); {gapMean} at the middle, {mean} (likely between {meanFrom} and {meanTo}); and {gapHigh} at the largest, {high} (likely between {highFrom} and {highTo}). Below zero, {y} reads lower than {x}.", "Así de lejos lee {y} de {x} en esa recta: {gapLow} en la pieza más chica, {low} con {x} (probablemente entre {lowFrom} y {lowTo}); {gapMean} a la mitad, {mean} (probablemente entre {meanFrom} y {meanTo}); y {gapHigh} en la más grande, {high} (probablemente entre {highFrom} y {highTo}). Por debajo de cero, {y} lee menos que {x}.";
    plainOrGapsExact: "This is how far {y} reads from {x} on that line: {gapLow} at the smallest part, {low} on {x}; {gapMean} at the middle, {mean}; and {gapHigh} at the largest, {high}. Below zero, {y} reads lower than {x}.", "Así de lejos lee {y} de {x} en esa recta: {gapLow} en la pieza más chica, {low} con {x}; {gapMean} a la mitad, {mean}; y {gapHigh} en la más grande, {high}. Por debajo de cero, {y} lee menos que {x}.";
    plainOrAlike: "There is no sign that the two read differently: neither a fixed gap nor one that changes with size stands out from the scatter, though that is not proof that they agree.", "No hay señal de que los dos lean distinto: ni una brecha fija ni una que cambie con el tamaño sobresale de la dispersión, aunque eso no prueba que coincidan.";
    plainOrOffsetHigher: "The data give good reason to conclude that {y} reads higher than {x}, by {gap} at the middle. If the two really read alike there, a gap that large would turn up only {chance}. There is no sign that the gap changes with size.", "Los datos dan buenas razones para concluir que {y} lee más alto que {x}, por {gap} a la mitad. Si los dos en realidad leyeran lo mismo ahí, una brecha así de grande aparecería solo {chance}. No hay señal de que la brecha cambie con el tamaño.";
    plainOrOffsetLower: "The data give good reason to conclude that {y} reads lower than {x}, by {gap} at the middle. If the two really read alike there, a gap that large would turn up only {chance}. There is no sign that the gap changes with size.", "Los datos dan buenas razones para concluir que {y} lee más bajo que {x}, por {gap} a la mitad. Si los dos en realidad leyeran lo mismo ahí, una brecha así de grande aparecería solo {chance}. No hay señal de que la brecha cambie con el tamaño.";
    plainOrNear: "There is a hint that the two read differently, but two questions were asked at once, whether there is a gap and whether it changes with size, and either could raise a false alarm. Allowing for that, neither stands out from the scatter; more parts would settle it.", "Hay un indicio de que los dos leen distinto, pero se hicieron dos preguntas a la vez, si hay una brecha y si cambia con el tamaño, y cualquiera de las dos podría dar una falsa alarma. Tomando eso en cuenta, ninguna sobresale de la dispersión; más piezas lo aclararían.";
    plainOrStretch: "The data give good reason to conclude that the gap between the two changes with size: each time {x} goes up by 1, {y} goes up by {slope}, likely between {lower} and {upper}, where two that read alike would go up by 1 together. If they really did, a difference that large would turn up only {chance}.", "Los datos dan buenas razones para concluir que la brecha entre los dos cambia con el tamaño: cada vez que {x} sube 1, {y} sube {slope}, probablemente entre {lower} y {upper}, cuando dos que leen lo mismo subirían 1 juntos. Si en realidad lo hicieran, una diferencia así de grande aparecería solo {chance}.";
    plainOrStretchExact: "Each time {x} goes up by 1, {y} goes up by {slope}, where two that read alike would go up by 1 together.", "Cada vez que {x} sube 1, {y} sube {slope}, cuando dos que leen lo mismo subirían 1 juntos.";
    plainOrFalls: "On this line {y} goes down when {x} goes up, which two instruments measuring the same thing would not do: check that you chose the right columns.", "En esta recta {y} baja cuando {x} sube, y dos instrumentos que miden lo mismo no harían eso: revisa que hayas elegido las columnas correctas.";
    plainOrWeak: "These rows hardly show that the two go together at all: a flat line would do nearly as well, so do not lean on this one. Measure parts that differ more in size.", "Estas filas apenas muestran que los dos vayan juntos: una recta plana serviría casi igual, así que no te apoyes en esta. Mide piezas que difieran más en tamaño.";
    plainOrUp: "Each time {x} goes up by 1, {y} goes up by {slope}, likely between {lower} and {upper}.", "Cada vez que {x} sube 1, {y} sube {slope}, probablemente entre {lower} y {upper}.";
    plainOrDown: "Each time {x} goes up by 1, {y} goes down by {slope}, likely between {lower} and {upper}.", "Cada vez que {x} sube 1, {y} baja {slope}, probablemente entre {lower} y {upper}.";
    plainOrUpExact: "Each time {x} goes up by 1, {y} goes up by {slope}.", "Cada vez que {x} sube 1, {y} sube {slope}.";
    plainOrDownExact: "Each time {x} goes up by 1, {y} goes down by {slope}.", "Cada vez que {x} sube 1, {y} baja {slope}.";
    plainOrPasses: "At the middle of the data, where {x} is {mean}, the line gives {fit}.", "A la mitad de los datos, donde {x} es {mean}, la recta da {fit}.";
    plainOrSure: "How sure are these ranges? Worked out this way, they hold the true value in about {share} studies like this one, as long as the errors are as told.", "¿Qué tan seguros son estos rangos? Calculados así, contienen el valor verdadero en cerca de {share} estudios como este, siempre que los errores sean como se dijo.";
    plainOrFew: "With only {n} rows they are rough: 20 parts or more, spread over all the sizes you measure, would settle more.", "Con solo {n} filas son aproximados: 20 piezas o más, repartidas en todos los tamaños que mides, aclararían más.";
    plainOrErrors: "What is left around the line is measuring error: a reading typically misses the true size by {sdX} on {x} and by {sdY} on {y}.", "Lo que queda alrededor de la recta es error de medición: una lectura suele fallar el tamaño verdadero por {sdX} con {x} y por {sdY} con {y}.";
    plainOrErrorsAverages: "What is left around the line is measuring error: the average of a part's readings typically misses the true size by {sdX} on {x} and by {sdY} on {y}.", "Lo que queda alrededor de la recta es error de medición: el promedio de las lecturas de una pieza suele fallar el tamaño verdadero por {sdX} con {x} y por {sdY} con {y}.";
    plainOrExact: "Every row lies exactly on the line, which real readings hardly ever do: check that {y} was measured, not worked out from {x}.", "Todas las filas quedan exactamente en la recta, y las lecturas reales casi nunca lo hacen: revisa que {y} se haya medido y no calculado a partir de {x}.";
    plainOrUnusual: "Look again at {rows}: it lies further from the line than the rest. About 1 part in 20 does so by luck alone, so measure it again before you read anything into it.", "Vuelve a mirar {rows}: queda más lejos de la recta que las demás. Más o menos 1 pieza de cada 20 lo hace por puro azar, así que mídela otra vez antes de sacar conclusiones.";
    plainOrUnusualSome: "Look again at {rows}: they lie further from the line than the rest. About 1 part in 20 does so by luck alone, so measure them again before you read anything into them.", "Vuelve a mirar {rows}: quedan más lejos de la recta que las demás. Más o menos 1 pieza de cada 20 lo hace por puro azar, así que mídelas otra vez antes de sacar conclusiones.";
    plainOrNextAlike: "What to do next: look at the ranges of the gap above. If a gap at their far end would not matter for your work, either instrument can stand in for the other over these sizes; if it would, measure more parts.", "Qué hacer ahora: mira los rangos de la brecha de arriba. Si una brecha en su extremo no importara para tu trabajo, cualquiera de los dos instrumentos puede sustituir al otro en estos tamaños; si importara, mide más piezas.";
    plainOrNextOffset: "What to do next: find out which of the two is off, by measuring a part of known size with both, reset it, and measure some parts again to check.", "Qué hacer ahora: averigua cuál de los dos está desviado, midiendo con ambos una pieza de tamaño conocido, ajústalo y mide de nuevo algunas piezas para comprobar.";
    plainOrNextStretch: "What to do next: find out which of the two is off, by measuring a small and a large part of known size with both, and have it calibrated. Until then, to turn a reading of {y} into what {x} would show, {move} {constant} and divide by {slope}.", "Qué hacer ahora: averigua cuál de los dos está desviado, midiendo con ambos una pieza chica y una grande de tamaño conocido, y manda calibrarlo. Mientras tanto, para convertir una lectura de {y} en lo que marcaría {x}, {move} {constant} y divide entre {slope}.";
    plainOrTakeAway: "take away", "resta";
    plainOrAdd: "add", "suma";
    plainOrNextOther: "What to do next: measure a few more rows and see whether they fall about as close to the line as these did.", "Qué hacer ahora: mide unas cuantas filas más y mira si quedan más o menos tan cerca de la recta como estas.";

    // The details.
    detailsOrFit: "Deming's line on {n} parts, with the error variances of {y} and {x} in the ratio δ = {ratio}: slope = [s²y − δs²x + √((s²y − δs²x)² + 4δs²xy)]/(2sxy) = {slope} and constant = Ȳ − slope·X̄ = {meanY} − {slope}·{meanX} = {constant}. With δ = 1 the distances it makes least are at right angles to the line; as δ grows they turn vertical, as in ordinary least squares.", "La recta de Deming con {n} piezas, con las varianzas del error de {y} y {x} en la razón δ = {ratio}: pendiente = [s²y − δs²x + √((s²y − δs²x)² + 4δs²xy)]/(2sxy) = {slope} y constante = Ȳ − pendiente·X̄ = {meanY} − {slope}·{meanX} = {constant}. Con δ = 1 las distancias que hace mínimas forman ángulo recto con la recta; al crecer δ se vuelven verticales, como en los mínimos cuadrados ordinarios.";
    detailsOrTimes: "That is a standard deviation {times} times as large, √{ratio}.", "Es decir, una desviación estándar {times} veces mayor, √{ratio}.";
    detailsOrAverages: "The line is fitted to each part's average, {kx} readings of {x} and {ky} of {y}, whose errors have the ratio {ratio}·{kx}/{ky} = {averages}, the δ of the formulas.", "La recta se ajusta al promedio de cada pieza, {kx} lecturas de {x} y {ky} de {y}, cuyos errores tienen la razón {ratio}·{kx}/{ky} = {averages}, la δ de las fórmulas.";
    detailsOrEstimated: "The ratio is estimated from the repeated readings, pooled within the parts: s = {sdY} for {y} on {dfY} degrees of freedom over s = {sdX} for {x} on {dfX}, squared. The intervals take it as known.", "La razón se estima con las lecturas repetidas, combinadas dentro de las piezas: s = {sdY} para {y} con {dfY} grados de libertad entre s = {sdX} para {x} con {dfX}, al cuadrado. Los intervalos la toman como conocida.";
    detailsOrErrors: "The scatter about the line splits into σ² = {errorX} for the error of {x} and δσ² = {errorY} for that of {y} (standard deviations {sdX} and {sdY}), and the true sizes have a variance of {trueX}.", "La dispersión alrededor de la recta se divide en σ² = {errorX} para el error de {x} y δσ² = {errorY} para el de {y} (desviaciones estándar {sdX} y {sdY}), y los tamaños verdaderos tienen una varianza de {trueX}.";
    detailsOrLs: "Ordinary least squares, which takes {x} as exact, gives {y} = {lsConstant} + {lsSlope}·{x}: the error of {x} pulls its slope toward 0. That line is still the better one to predict a reading of {y} from a reading of {x}; the orthogonal line tells how the true sizes relate.", "Los mínimos cuadrados ordinarios, que toman {x} como exacta, dan {y} = {lsConstant} + {lsSlope}·{x}: el error de {x} acerca su pendiente a 0. Esa recta sigue siendo la mejor para predecir una lectura de {y} a partir de una de {x}; la ortogonal dice cómo se relacionan los tamaños verdaderos.";
    detailsOrNormal: "The standard errors are those of the model with a known error variance ratio (Fuller, Measurement Error Models, 1987, section 1.3), as common quality software gives them. The {percent} intervals and the tests take Student's t on {df} degrees of freedom (±{z} standard errors) where that software takes the normal distribution: with it, two identical instruments come out different in 13% of studies of 20 parts and 21% of 6, by our simulations of the two tests of agreement at 95%, and with t each test errs 5% of the time.", "Los errores estándar son los del modelo con razón de varianzas del error conocida (Fuller, Measurement Error Models, 1987, sección 1.3), como los da el software de calidad habitual. Los intervalos del {percent} y las pruebas usan la t de Student con {df} grados de libertad (±{z} errores estándar) donde ese software usa la distribución normal: con ella, dos instrumentos idénticos salen distintos en el 13% de los estudios de 20 piezas y el 21% de los de 6, según nuestras simulaciones de las dos pruebas de concordancia al 95%, y con la t cada prueba se equivoca el 5% de las veces.";
    detailsOrJack: "The jackknife, which refits the line without each part in turn, asks less of the errors: with t = {t} on {df} degrees of freedom, the slope runs from {slopeLower} to {slopeUpper} and the constant from {constantLower} to {constantUpper}. Where the two sets of intervals part, the errors may not be normal or of constant size.", "El jackknife, que reajusta la recta sin cada pieza por turno, exige menos de los errores: con t = {t} y {df} grados de libertad, la pendiente va de {slopeLower} a {slopeUpper} y la constante de {constantLower} a {constantUpper}. Donde los dos juegos de intervalos difieren, los errores quizá no son normales o de tamaño constante.";
    detailsOrTests: "Two instruments that read alike have a slope of 1 (t = {zSlope}, p = {pSlope}) and a constant of 0 (t = {zConstant}, p = {pConstant}). The two estimates are tied to each other, so a fixed offset shows best at the parts' mean, {mean}: Y − X = {gap} there, {lower} to {upper} (t = {zGap}, p = {pGap}). In plain words weighs the slope and that gap as one family (Holm's method), so that two identical instruments are called different in 5% of studies, not 10%.", "Dos instrumentos que leen lo mismo tienen pendiente 1 (t = {zSlope}, p = {pSlope}) y constante 0 (t = {zConstant}, p = {pConstant}). Las dos estimaciones están atadas una a la otra, así que un desfase fijo se ve mejor en la media de las piezas, {mean}: Y − X = {gap} ahí, de {lower} a {upper} (t = {zGap}, p = {pGap}). En palabras sencillas pesa la pendiente y esa brecha como una sola familia (método de Holm), para que dos instrumentos idénticos se llamen distintos en el 5% de los estudios, no en el 10%.";
    detailsOrZero: "The slope against 0: t = {z}, p = {p}.", "La pendiente contra 0: t = {z}, p = {p}.";
    detailsOrExact: "The parts lie on the line to the last digit, so there is no scatter to give standard errors, tests or intervals.", "Las piezas quedan en la recta hasta el último dígito, así que no hay dispersión que dé errores estándar, pruebas ni intervalos.";
    detailsOrAssume: "It assumes a straight-line relation, errors independent of each other and of the size, the same δ throughout and, for the intervals and tests, normal errors. A funnel in the residuals (Y − constant − slope·X) means that the errors grow with size; standardized residuals past ±2 are listed as unusual.", "Supone una relación en línea recta, errores independientes entre sí y del tamaño, la misma δ en todo el rango y, para los intervalos y pruebas, errores normales. Un embudo en los residuos (Y − constante − pendiente·X) significa que los errores crecen con el tamaño; los residuos estandarizados más allá de ±2 se listan como poco comunes.";
    detailsOrSource: "The method for comparing instruments: K. Linnet, Clinical Chemistry 39 (1993), 424–432; the jackknife intervals are those of NIST's Dataplot, on n − 2 degrees of freedom.", "El método para comparar instrumentos: K. Linnet, Clinical Chemistry 39 (1993), 424–432; los intervalos jackknife son los de Dataplot, del NIST, con n − 2 grados de libertad.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64().filter(|v| v.is_finite())
}

fn sig(value: Option<f64>) -> Value {
    num("sig6", value.unwrap_or(f64::NAN))
}

fn count(value: usize) -> Value {
    num("count", value as f64)
}

/// In plain words and The details of a line for two instruments, from its meta and the engine's
/// output.
pub fn orthogonal_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    let (x, y) = (meta["x"].clone(), meta["y"].clone());
    let level = f(&meta["level"]).unwrap_or(0.95);
    let compare = meta["compare"].as_bool() != Some(false);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let (constant, slope) = (&value["constant"], &value["slope"]);
    let exact = slope["z"].is_null();
    let names = |more: Vec<(&'static str, Value)>| -> Vec<(&'static str, Value)> {
        let mut all = vec![("x", x.clone()), ("y", y.clone())];
        all.extend(more);
        all
    };
    let alpha = 1.0 - level;
    let below = |p: &Value| f(p).is_some_and(|p| p < alpha);
    let b1 = f(&slope["estimate"]).unwrap_or(f64::NAN);
    let b0 = f(&constant["estimate"]).unwrap_or(f64::NAN);
    let ratio = f(&value["ratio"]).unwrap_or(f64::NAN);
    let estimated = value["estimated"].as_bool() == Some(true);
    let at = |k: usize| &value["at"][k];
    let (low, mean, high) = (at(0), at(1), at(2));
    let (gap, gap_se) = (f(&mean["gap"]).unwrap_or(f64::NAN), f(&mean["se"]).unwrap_or(0.0));
    let gap_p = f(&mean["gapP"]);
    let apart = |variance: &Value| sig(f(variance).map(f64::sqrt));
    let averaged = value["ratio"] != value["ratioOfAverages"] || !value["repeatX"].is_null() || !value["repeatY"].is_null();

    // What was asked, and the errors it counts on.
    let mut opening = vec![m(if compare { "plainOrAsk" } else { "plainOrAskOther" }, &names(vec![("n", count(n))]))];
    if estimated {
        opening.push(m("plainOrRepeats", &names(vec![("sdX", sig(f(&value["repeatX"]["sd"]))), ("sdY", sig(f(&value["repeatY"]["sd"])))])));
    } else if ratio == 1.0 {
        opening.push(p("plainOrEven"));
    } else {
        opening.push(m("plainOrTimes", &names(vec![("times", sig(Some(ratio.sqrt())))])));
    }
    plain.push(join(opening));

    // What the line says.
    let weak = !exact && !below(&slope["p"]);
    let falls = b1 < 0.0;
    // Holm's method on the two questions, the slope and the gap at the middle: the clearer one at half
    // of α, and the other at α once that one stands out.
    let (slope_p, middle_p) = (f(&slope["alikeP"]).unwrap_or(1.0), gap_p.unwrap_or(1.0));
    let told = compare && !weak && !falls;
    let apart_at_all = slope_p.min(middle_p) < alpha / 2.0;
    let stretch = told && if exact { b1 != 1.0 } else { apart_at_all && slope_p < alpha };
    let offset = told && !stretch && !exact && apart_at_all;
    let near = told && !exact && !apart_at_all && slope_p.min(middle_p) < alpha;
    let magnitudes = |sign: f64| {
        let ends = (f(&slope["lower"]).unwrap_or(f64::NAN) * sign, f(&slope["upper"]).unwrap_or(f64::NAN) * sign);
        vec![("slope", sig(Some(b1 * sign))), ("lower", sig(Some(ends.0.min(ends.1)))), ("upper", sig(Some(ends.0.max(ends.1))))]
    };
    let gaps = |key: &str| {
        let mut values = names(vec![
            ("gapLow", sig(f(&low["gap"]))),
            ("low", sig(f(&low["x"]))),
            ("gapMean", sig(Some(gap))),
            ("mean", sig(f(&mean["x"]))),
            ("gapHigh", sig(f(&high["gap"]))),
            ("high", sig(f(&high["x"]))),
        ]);
        if !exact {
            for (name, (from, to)) in [(low, ("lowFrom", "lowTo")), (mean, ("meanFrom", "meanTo")), (high, ("highFrom", "highTo"))] {
                values.extend([(from, sig(f(&name["gapLower"]))), (to, sig(f(&name["gapUpper"])))]);
            }
        }
        m(key, &values)
    };
    if weak {
        plain.push(m("plainOrWeak", &names(vec![])));
    } else if compare && falls {
        plain.push(m("plainOrFalls", &names(vec![])));
    } else if compare {
        let mut told = Vec::new();
        if stretch && exact {
            told.push(m("plainOrStretchExact", &names(vec![("slope", sig(Some(b1)))])));
        } else if stretch {
            let mut values = names(magnitudes(1.0));
            values.push(("chance", chance(f(&slope["alikeP"]).unwrap_or(1.0))));
            told.push(m("plainOrStretch", &values));
        } else if offset {
            let key = if gap > 0.0 { "plainOrOffsetHigher" } else { "plainOrOffsetLower" };
            told.push(m(key, &names(vec![("gap", sig(Some(gap.abs()))), ("chance", chance(gap_p.unwrap_or(1.0)))])));
        } else if near {
            told.push(p("plainOrNear"));
        } else if !exact {
            told.push(p("plainOrAlike"));
        }
        if !told.is_empty() {
            plain.push(join(told));
        }
        plain.push(gaps(if exact { "plainOrGapsExact" } else { "plainOrGaps" }));
    } else {
        let key = match (falls, exact) {
            (false, false) => "plainOrUp",
            (true, false) => "plainOrDown",
            (false, true) => "plainOrUpExact",
            (true, true) => "plainOrDownExact",
        };
        let values = if exact { vec![("slope", sig(Some(b1.abs())))] } else { magnitudes(if falls { -1.0 } else { 1.0 }) };
        plain.push(join(vec![
            m(key, &names(values)),
            m("plainOrPasses", &names(vec![("mean", sig(f(&mean["x"]))), ("fit", sig(f(&mean["fit"])))])),
        ]));
    }
    if exact {
        plain.push(m("plainOrExact", &names(vec![])));
    } else {
        if !weak && !(compare && falls) {
            let mut sure = vec![m("plainOrSure", &[("share", share(level))])];
            if n < FEW_PARTS {
                sure.push(m("plainOrFew", &[("n", count(n))]));
            }
            plain.push(join(sure));
        }
        plain.push(m(
            if averaged { "plainOrErrorsAverages" } else { "plainOrErrors" },
            &names(vec![("sdX", apart(&value["errorVarianceX"])), ("sdY", apart(&value["errorVarianceY"]))]),
        ));
    }

    // The rows that stand apart, and what to do.
    let unusual: Vec<Value> =
        value["unusual"].as_array().into_iter().flatten().map(|u| count(u["row"].as_u64().unwrap_or(0) as usize)).collect();
    if !unusual.is_empty() {
        let more = unusual.len().saturating_sub(MOST_ROWS);
        let mut shown: Vec<Value> = unusual.iter().take(MOST_ROWS).cloned().collect();
        if more > 0 {
            shown.push(m("plainRegMore", &[("count", count(more))]));
        }
        let one = shown.len() == 1;
        let rows = if one { m("plainRegRow", &[("row", shown.remove(0))]) } else { m("plainRegRows", &[("rows", list(shown))]) };
        plain.push(m(if one { "plainOrUnusual" } else { "plainOrUnusualSome" }, &[("rows", rows)]));
    }
    if !exact && !weak && !(compare && falls) {
        plain.push(if stretch {
            m(
                "plainOrNextStretch",
                &names(vec![
                    ("move", p(if b0 < 0.0 { "plainOrAdd" } else { "plainOrTakeAway" })),
                    ("constant", sig(Some(b0.abs()))),
                    ("slope", sig(Some(b1))),
                ]),
            )
        } else if offset {
            p("plainOrNextOffset")
        } else if compare {
            p("plainOrNextAlike")
        } else {
            p("plainOrNextOther")
        });
    }

    // The details.
    let averages = f(&value["ratioOfAverages"]).unwrap_or(f64::NAN);
    let mut first = vec![m(
        "detailsOrFit",
        &names(vec![
            ("n", count(n)),
            ("ratio", sig(Some(averages))),
            ("slope", sig(Some(b1))),
            ("constant", sig(Some(b0))),
            ("meanX", sig(f(&value["meanX"]))),
            ("meanY", sig(f(&value["meanY"]))),
        ]),
    )];
    if averaged {
        first.push(m(
            "detailsOrAverages",
            &names(vec![
                ("kx", count(meta["readingsX"].as_u64().unwrap_or(1) as usize)),
                ("ky", count(meta["readingsY"].as_u64().unwrap_or(1) as usize)),
                ("ratio", sig(Some(ratio))),
                ("averages", sig(Some(averages))),
            ]),
        ));
    }
    if estimated {
        let own = |side: &str, key: &str| f(&value[side][key]);
        first.push(m(
            "detailsOrEstimated",
            &names(vec![
                ("sdX", sig(own("repeatX", "sd"))),
                ("sdY", sig(own("repeatY", "sd"))),
                ("dfX", count(own("repeatX", "df").unwrap_or(0.0) as usize)),
                ("dfY", count(own("repeatY", "df").unwrap_or(0.0) as usize)),
            ]),
        ));
    } else if ratio != 1.0 {
        first.push(m("detailsOrTimes", &[("times", sig(Some(ratio.sqrt()))), ("ratio", sig(Some(ratio)))]));
    }
    details.push(join(first));
    let mut scatter = Vec::new();
    if exact {
        scatter.push(p("detailsOrExact"));
    } else {
        scatter.push(m(
            "detailsOrErrors",
            &names(vec![
                ("errorX", sig(f(&value["errorVarianceX"]))),
                ("errorY", sig(f(&value["errorVarianceY"]))),
                ("sdX", apart(&value["errorVarianceX"])),
                ("sdY", apart(&value["errorVarianceY"])),
                ("trueX", sig(f(&value["trueVarianceX"]))),
            ]),
        ));
        scatter.push(m(
            "detailsOrLs",
            &names(vec![("lsConstant", sig(f(&value["leastSquaresConstant"]))), ("lsSlope", sig(f(&value["leastSquaresSlope"])))]),
        ));
    }
    details.push(join(scatter));
    if !exact {
        let mut sure = vec![m(
            "detailsOrNormal",
            &[
                ("z", num("fixed4", f(&value["critical"]).unwrap_or(f64::NAN))),
                ("df", count(n.saturating_sub(2))),
                ("percent", num("percent", level)),
            ],
        )];
        if value["jackknifeSlope"].is_object() && value["jackknifeConstant"].is_object() {
            let (own, other) = (&value["jackknifeSlope"], &value["jackknifeConstant"]);
            sure.push(m(
                "detailsOrJack",
                &[
                    ("t", num("fixed4", f(&value["jackknifeCritical"]).unwrap_or(f64::NAN))),
                    ("df", count(f(&value["jackknifeDf"]).unwrap_or(0.0) as usize)),
                    ("slopeLower", sig(f(&own["lower"]))),
                    ("slopeUpper", sig(f(&own["upper"]))),
                    ("constantLower", sig(f(&other["lower"]))),
                    ("constantUpper", sig(f(&other["upper"]))),
                ],
            ));
        }
        details.push(join(sure));
        let z = |v: &Value| num("fixed2", f(v).unwrap_or(f64::NAN));
        let p_of = |v: &Value| p_shown(f(v).unwrap_or(f64::NAN));
        details.push(if compare {
            m(
                "detailsOrTests",
                &[
                    ("zSlope", z(&slope["alikeZ"])),
                    ("pSlope", p_of(&slope["alikeP"])),
                    ("zConstant", z(&constant["alikeZ"])),
                    ("pConstant", p_of(&constant["alikeP"])),
                    ("mean", sig(f(&mean["x"]))),
                    ("gap", sig(Some(gap))),
                    ("lower", sig(f(&mean["gapLower"]))),
                    ("upper", sig(f(&mean["gapUpper"]))),
                    ("zGap", num("fixed2", gap / gap_se)),
                    ("pGap", p_shown(gap_p.unwrap_or(f64::NAN))),
                ],
            )
        } else {
            m("detailsOrZero", &[("z", z(&slope["z"])), ("p", p_of(&slope["p"]))])
        });
    }
    details.push(join(vec![p("detailsOrAssume"), p("detailsOrSource")]));
    (plain, details)
}
