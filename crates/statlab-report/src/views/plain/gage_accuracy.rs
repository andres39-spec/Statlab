//! In plain words and The details for gage linearity and bias and the type 1 gage study (P3), with
//! the words of their tables, readings, plots and glossary.

use serde_json::{Value, json};

use super::{join, list, m, num, p};

/// The level the bias and slope tests are read at.
pub const ALPHA: f64 = 0.05;
/// The usual least Cg and Cgk.
pub const LEAST_CG: f64 = 1.33;
/// The largest share of the tolerance a gage's smallest step should take, in percent.
pub const MOST_RESOLUTION: f64 = 5.0;

words! {
    // Gage linearity and bias: tables, readings, plot and glossary.
    gageLinFitCaption: "Gage linearity: the bias against the reference value", "Linealidad del sistema de medición: el sesgo frente al valor de referencia";
    gageLinPredictor: "Term", "Término";
    gageLinConstant: "Constant", "Constante";
    gageLinSlope: "Slope", "Pendiente";
    gageLinCoef: "Coef", "Coef";
    gageLinSeCoef: "SE Coef", "EE del coef.";
    gageLinT: "T", "T";
    gageLinP: "P", "P";
    gageLinSummary: "Fit and linearity", "Ajuste y linealidad";
    gageLinS: "S", "S";
    gageLinRSq: "R-sq (%)", "R-cuad. (%)";
    gageLinLinearity: "Linearity", "Linealidad";
    gageLinPercentLinearity: "% Linearity", "% Linealidad";
    gageLinBiasCaption: "Gage bias", "Sesgo del sistema de medición";
    gageLinReference: "Reference", "Referencia";
    gageLinN: "N", "N";
    gageLinBias: "Bias", "Sesgo";
    gageLinSd: "StDev", "Desv.Est.";
    gageLinPercentBias: "% Bias", "% Sesgo";
    gageLinAverage: "Average", "Promedio";
    gageLinAt: "{value}", "{value}";
    gageLinSlopeShown: "The slope's p-value is {p}, below 0.05: the bias changes across the range of the reference values (the gage is not linear).", "El valor p de la pendiente es {p}, menor que 0.05: el sesgo cambia a lo largo del rango de los valores de referencia (el sistema no es lineal).";
    gageLinSlopeNone: "The slope's p-value is {p}, not below 0.05: no evidence that the bias changes across the range.", "El valor p de la pendiente es {p}, no menor que 0.05: no hay evidencia de que el sesgo cambie a lo largo del rango.";
    gageLinBiasShown: "The average bias is {bias} with p-value {p}, below 0.05: the gage is biased.", "El sesgo promedio es {bias} con valor p {p}, menor que 0.05: el sistema tiene sesgo.";
    gageLinBiasNone: "The average bias is {bias} with p-value {p}, not below 0.05: no evidence of a bias on average.", "El sesgo promedio es {bias} con valor p {p}, no menor que 0.05: no hay evidencia de sesgo en promedio.";
    gageLinBiasUntested: "The average bias is {bias}; no reference value was read twice, so it has no test.", "El sesgo promedio es {bias}; ningún valor de referencia se leyó dos veces, así que no tiene prueba.";
    gageLinTitle: "Gage linearity and bias of {name}", "Linealidad y sesgo del sistema de medición de {name}";
    gageLinYTitle: "Bias", "Sesgo";
    gageLinFit: "Fitted line", "Recta ajustada";
    gageLinBand: "95% confidence band", "Banda de confianza del 95%";
    gageLinAverages: "Average bias at each reference", "Sesgo promedio en cada referencia";
    gageLinNoBias: "No bias", "Sin sesgo";
    gageLinKey: "The dots are each reading's bias (the reading less its reference value); the dashed band is the 95% confidence band of the fitted line. If the band holds the zero line across the range, the gage reads true there.", "Los puntos son el sesgo de cada lectura (la lectura menos su valor de referencia); la banda punteada es la banda de confianza del 95% de la recta ajustada. Si la banda contiene la línea del cero en todo el rango, el sistema mide bien ahí.";
    gageLinBiasTerm: "Bias", "Sesgo";
    gageLinLinearityTerm: "Linearity", "Linealidad";
    glossaryGageLinBias: "a reading less the true (reference) value of the part; its average is how far the gage reads high or low.", "una lectura menos el valor verdadero (de referencia) de la pieza; su promedio es cuánto mide de más o de menos el sistema.";
    glossaryGageLinLinearity: "how much the bias changes across the gage's range: the slope of the bias against the reference value times the process variation.", "cuánto cambia el sesgo a lo largo del rango del sistema: la pendiente del sesgo frente al valor de referencia por la variación del proceso.";

    // The type 1 gage study: tables, readings, plot and glossary.
    gageT1Caption: "Basic statistics", "Estadísticas básicas";
    gageT1Reference: "Reference", "Referencia";
    gageT1Mean: "Mean", "Media";
    gageT1Sd: "StDev", "Desv.Est.";
    gageT1Spread: "{multiplier} × StDev", "{multiplier} × Desv.Est.";
    gageT1Tolerance: "Tolerance", "Tolerancia";
    gageT1BiasCaption: "Bias", "Sesgo";
    gageT1Bias: "Bias", "Sesgo";
    gageT1T: "T", "T";
    gageT1Df: "DF", "GL";
    gageT1P: "P", "P";
    gageT1CapabilityCaption: "Capability", "Capacidad";
    gageT1Cg: "Cg", "Cg";
    gageT1Cgk: "Cgk", "Cgk";
    gageT1VarRep: "%Var (repeatability)", "%Var (repetibilidad)";
    gageT1VarRepBias: "%Var (repeatability and bias)", "%Var (repetibilidad y sesgo)";
    gageT1Resolution: "% Resolution", "% Resolución";
    gageT1BothPass: "Cg = {cg} and Cgk = {cgk} are both at least 1.33: the gage is capable for this tolerance.", "Cg = {cg} y Cgk = {cgk} son ambos al menos 1.33: el sistema es capaz para esta tolerancia.";
    gageT1BiasFails: "Cg = {cg} is at least 1.33 but Cgk = {cgk} is not: the gage repeats well, but its bias is too large.", "Cg = {cg} es al menos 1.33 pero Cgk = {cgk} no: el sistema repite bien, pero su sesgo es demasiado grande.";
    gageT1Fails: "Cg = {cg} is below 1.33: the gage's scatter is too large for this tolerance.", "Cg = {cg} es menor que 1.33: la dispersión del sistema es demasiado grande para esta tolerancia.";
    gageT1NoScatter: "The readings do not scatter at all, so Cg and Cgk have no value; a gage this coarse cannot show its own scatter.", "Las lecturas no se dispersan en absoluto, así que Cg y Cgk no tienen valor; un sistema así de grueso no puede mostrar su propia dispersión.";
    gageT1BiasShown: "Bias = {bias} with p-value {p}, below 0.05: the gage is biased.", "Sesgo = {bias} con valor p {p}, menor que 0.05: el sistema tiene sesgo.";
    gageT1BiasNone: "Bias = {bias} with p-value {p}, not below 0.05: no evidence of a bias.", "Sesgo = {bias} con valor p {p}, no menor que 0.05: no hay evidencia de sesgo.";
    gageT1Coarse: "The resolution is {resolution}% of the tolerance, more than 5%: the readings are too coarse to estimate the scatter well.", "La resolución es {resolution}% de la tolerancia, más del 5%: las lecturas son demasiado gruesas para estimar bien la dispersión.";
    gageT1Title: "Type 1 gage study of {name}", "Estudio tipo 1 del sistema de medición de {name}";
    gageT1XTitle: "Reading", "Lectura";
    gageT1Readings: "Readings", "Lecturas";
    gageT1Limits: "Reference ± {percent}% of the tolerance", "Referencia ± {percent}% de la tolerancia";
    gageT1RefName: "Reference", "Referencia";
    gageT1Key: "The readings in the order taken, with the reference value dashed and the band of ± {percent}% of the tolerance around it: a capable gage keeps its readings well inside that band.", "Las lecturas en el orden en que se tomaron, con el valor de referencia punteado y la banda de ± {percent}% de la tolerancia a su alrededor: un sistema capaz mantiene sus lecturas bien dentro de esa banda.";
    gageT1CgTerm: "Cg", "Cg";
    gageT1CgkTerm: "Cgk", "Cgk";
    glossaryGageT1Cg: "the share K of the tolerance over the gage's spread L·s; at least 1.33 means the gage's scatter is small enough for the tolerance.", "la parte K de la tolerancia entre la dispersión L·s del sistema; al menos 1.33 significa que su dispersión es lo bastante pequeña para la tolerancia.";
    glossaryGageT1Cgk: "like Cg, but with the bias taken off half the share: (K/200·T − |bias|)/(L/2·s); it falls below Cg as the gage reads off the reference value.", "como Cg, pero con el sesgo restado de la mitad de la parte: (K/200·T − |sesgo|)/(L/2·s); queda por debajo de Cg cuanto más se aleja el sistema del valor de referencia.";

    // In plain words: gage linearity and bias.
    plainLinAsk: "You asked whether your gage reads correctly across its whole range: {n} readings ({measurement}) of reference parts whose true values were known, at {refs} values from {low} to {high}.", "Preguntaste si tu sistema de medición lee correctamente en todo su rango: {n} lecturas ({measurement}) de piezas de referencia cuyos valores verdaderos se conocían, en {refs} valores de {low} a {high}.";
    plainLinHigh: "A gage's bias is how far its readings sit from the true value on average. Over every reading, this gage read {bias} too high.", "El sesgo de un sistema es qué tan lejos quedan sus lecturas del valor verdadero en promedio. Sobre todas las lecturas, este sistema midió {bias} de más.";
    plainLinLow: "A gage's bias is how far its readings sit from the true value on average. Over every reading, this gage read {bias} too low.", "El sesgo de un sistema es qué tan lejos quedan sus lecturas del valor verdadero en promedio. Sobre todas las lecturas, este sistema midió {bias} de menos.";
    plainLinReal: "That is more than the scatter of readings of the same part measured again could explain by luck, so the data give good reason to conclude the gage is off on average.", "Eso es más de lo que la dispersión de las lecturas de la misma pieza medida otra vez podría explicar por azar, así que los datos dan buenas razones para concluir que el sistema está desviado en promedio.";
    plainLinNoise: "That is within what the scatter of readings of the same part measured again can explain by luck, so there is no clear sign the gage is off on average.", "Eso cabe en lo que la dispersión de las lecturas de la misma pieza medida otra vez puede explicar por azar, así que no hay señal clara de que el sistema esté desviado en promedio.";
    plainLinUntested: "No reference part was read twice, so there is no way to tell that from the gage's ordinary scatter.", "Ninguna pieza de referencia se leyó dos veces, así que no hay forma de distinguir eso de la dispersión ordinaria del sistema.";
    plainLinChanges: "The bias also changes across the range: the straight line that fits the biases best runs from {lowFit} at {low} to {highFit} at {high}, a change too large to put down to luck. A gage like this reads differently at small and large sizes, so no single correction fixes it.", "El sesgo además cambia a lo largo del rango: la recta que mejor se ajusta a los sesgos va de {lowFit} en {low} a {highFit} en {high}, un cambio demasiado grande para atribuirlo al azar. Un sistema así mide distinto en tamaños chicos y grandes, así que ninguna corrección única lo arregla.";
    plainLinSteady: "The bias stays about the same across the range: the straight line that fits the biases best runs from {lowFit} at {low} to {highFit} at {high}, a change luck alone can explain.", "El sesgo se mantiene más o menos igual a lo largo del rango: la recta que mejor se ajusta a los sesgos va de {lowFit} en {low} a {highFit} en {high}, un cambio que el azar solo puede explicar.";
    plainLinLevels: "Looking at each reference value on its own, the gage is clearly off at {list}.", "Mirando cada valor de referencia por separado, el sistema está claramente desviado en {list}.";
    plainLinLevelsNone: "Looking at each reference value on its own, the gage is not clearly off at any of them.", "Mirando cada valor de referencia por separado, el sistema no está claramente desviado en ninguno.";
    plainLinLevel: "{reference} (off by {bias})", "{reference} (desviado {bias})";
    plainLinShare: "Against the process spread you gave, {pv}, the average bias is {bias}% of it and the change in bias across the range {linearity}% of it.", "Frente a la dispersión del proceso que diste, {pv}, el sesgo promedio es {bias}% de ella y el cambio del sesgo a lo largo del rango {linearity}% de ella.";
    plainLinNextFix: "Next: have the gage calibrated or repaired across its range, then repeat this study; until then, take most care with readings near the end of the range where it is furthest off.", "Siguiente paso: haz calibrar o reparar el sistema en todo su rango y luego repite este estudio; mientras tanto, ten más cuidado con las lecturas cerca del extremo del rango donde está más desviado.";
    plainLinNextOffset: "Next: since the bias is about the same everywhere, recalibrating the gage, or taking {bias} off every reading, corrects it; repeat the study to confirm.", "Siguiente paso: como el sesgo es más o menos igual en todas partes, recalibrar el sistema, o restar {bias} a cada lectura, lo corrige; repite el estudio para confirmarlo.";
    plainLinNextOffsetLow: "Next: since the bias is about the same everywhere, recalibrating the gage, or adding {bias} to every reading, corrects it; repeat the study to confirm.", "Siguiente paso: como el sesgo es más o menos igual en todas partes, recalibrar el sistema, o sumar {bias} a cada lectura, lo corrige; repite el estudio para confirmarlo.";
    plainLinNextOk: "Next: the gage reads true across this range; keep checking it against the reference parts on a schedule, and run a gage R&R study to see how much of your process's variation the measuring itself takes.", "Siguiente paso: el sistema mide bien en este rango; sigue revisándolo con las piezas de referencia periódicamente, y haz un estudio R&R para ver cuánto de la variación de tu proceso se lleva la medición misma.";

    // The details: gage linearity and bias.
    detailsLinFit: "Gage linearity and bias: bias = reading − reference for each of {n} readings at {refs} reference values, regressed on the reference by least squares: bias = {a} + {b} × reference, S = {s}, R² = {r2}%. The slope's t = {t} on {df} degrees of freedom gives p = {p}.", "Linealidad y sesgo del sistema de medición: sesgo = lectura − referencia para cada una de {n} lecturas en {refs} valores de referencia, en regresión sobre la referencia por mínimos cuadrados: sesgo = {a} + {b} × referencia, S = {s}, R² = {r2}%. La t de la pendiente = {t} con {df} grados de libertad da p = {p}.";
    detailsLinFitFlat: "Gage linearity and bias: bias = reading − reference for each of {n} readings at {refs} reference values, regressed on the reference by least squares: bias = {a} + {b} × reference, S = {s}; the biases fall on the line exactly, so the slope has no test.", "Linealidad y sesgo del sistema de medición: sesgo = lectura − referencia para cada una de {n} lecturas en {refs} valores de referencia, en regresión sobre la referencia por mínimos cuadrados: sesgo = {a} + {b} × referencia, S = {s}; los sesgos caen exactamente sobre la recta, así que la pendiente no tiene prueba.";
    detailsLinEnds: "The fitted bias is {lowFit} at {low} and {highFit} at {high}; the 95% confidence band of the line is a + b·x ± t(0.975, {df})·S·√(1/n + (x − x̄)²/Sxx).", "El sesgo ajustado es {lowFit} en {low} y {highFit} en {high}; la banda de confianza del 95% de la recta es a + b·x ± t(0.975, {df})·S·√(1/n + (x − x̄)²/Sxx).";
    detailsLinAverage: "Each reference's average bias is tested against 0 by a 1-sample t test on its own readings, its standard deviation on m − 1 degrees of freedom; the average bias of all readings, {bias}, by the pooled repeatability s_r = {sr} on {df} degrees of freedom: t = {t}, p = {p}.", "El sesgo promedio de cada referencia se prueba contra 0 con una prueba t de 1 muestra sobre sus propias lecturas, su desviación estándar con m − 1 grados de libertad; el sesgo promedio de todas las lecturas, {bias}, con la repetibilidad combinada s_r = {sr} con {df} grados de libertad: t = {t}, p = {p}.";
    detailsLinAverageRange: "By the sample-range method of the AIAG manual, each reference's repeatability is its range over Duncan's d₂*(1, m), R/d₂*, on Patnaik's degrees of freedom, and its average bias is tested against 0 by t = bias·√m/(R/d₂*); the average bias of all readings, {bias}, by s_r = R̄/d₂*(g, m) = {sr} on {df} degrees of freedom: t = {t}, p = {p}.", "Por el método del rango muestral del manual de AIAG, la repetibilidad de cada referencia es su rango entre el d₂*(1, m) de Duncan, R/d₂*, con los grados de libertad de Patnaik, y su sesgo promedio se prueba contra 0 con t = sesgo·√m/(R/d₂*); el sesgo promedio de todas las lecturas, {bias}, con s_r = R̄/d₂*(g, m) = {sr} con {df} grados de libertad: t = {t}, p = {p}.";
    detailsLinAverageMixed: "By the sample-range method of the AIAG manual, each reference's repeatability is its range over Duncan's d₂*(1, m), on Patnaik's degrees of freedom; the references were not all read the same number of times, so no single d₂*(g, m) applies, and the average bias of all readings, {bias}, is tested by the pooled standard deviation s_r = {sr} on {df} degrees of freedom: t = {t}, p = {p}.", "Por el método del rango muestral del manual de AIAG, la repetibilidad de cada referencia es su rango entre el d₂*(1, m) de Duncan, con los grados de libertad de Patnaik; las referencias no se leyeron todas el mismo número de veces, así que no aplica un solo d₂*(g, m), y el sesgo promedio de todas las lecturas, {bias}, se prueba con la desviación estándar combinada s_r = {sr} con {df} grados de libertad: t = {t}, p = {p}.";
    detailsLinAverageUntested: "No reference value has two readings, so no bias has a test.", "Ningún valor de referencia tiene dos lecturas, así que ningún sesgo tiene prueba.";
    detailsLinVariation: "With process variation PV = {pv}: linearity = |b| × PV = {linearity}, %linearity = 100|b| = {percent}%, and %bias = 100|bias|/PV = {bias}% on average.", "Con variación del proceso PV = {pv}: linealidad = |b| × PV = {linearity}, %linealidad = 100|b| = {percent}%, y %sesgo = 100|sesgo|/PV = {bias}% en promedio.";
    detailsLinReference: "The method follows AIAG's Measurement Systems Analysis (4th ed., 2010), chapter III, section B: the slope's t test checks linearity and the t tests check bias, each at the 5% level; the gage is accepted as linear and unbiased where the band holds bias = 0.", "El método sigue el manual Measurement Systems Analysis de AIAG (4.ª ed., 2010), capítulo III, sección B: la prueba t de la pendiente revisa la linealidad y las pruebas t revisan el sesgo, cada una al 5%; el sistema se acepta como lineal y sin sesgo donde la banda contiene sesgo = 0.";

    // In plain words: the type 1 gage study.
    plainT1Ask: "You asked whether your gage is good enough for a tolerance of {tolerance}: one reference part, whose true value is {reference}, was measured {n} times in a row ({measurement}).", "Preguntaste si tu sistema de medición es lo bastante bueno para una tolerancia de {tolerance}: una pieza de referencia, cuyo valor verdadero es {reference}, se midió {n} veces seguidas ({measurement}).";
    plainT1Spread: "Measured again and again, the readings averaged {mean} and sat a typical distance of {sd} from that average.", "Medida una y otra vez, las lecturas promediaron {mean} y quedaron a una distancia típica de {sd} de ese promedio.";
    plainT1High: "A gage's bias is how far its readings sit from the true value on average: this gage read {bias} too high.", "El sesgo de un sistema es qué tan lejos quedan sus lecturas del valor verdadero en promedio: este sistema midió {bias} de más.";
    plainT1Low: "A gage's bias is how far its readings sit from the true value on average: this gage read {bias} too low.", "El sesgo de un sistema es qué tan lejos quedan sus lecturas del valor verdadero en promedio: este sistema midió {bias} de menos.";
    plainT1Real: "That is more than the scatter of the readings could explain by luck, so the data give good reason to conclude the gage is off.", "Eso es más de lo que la dispersión de las lecturas podría explicar por azar, así que los datos dan buenas razones para concluir que el sistema está desviado.";
    plainT1Noise: "That is within what the scatter of the readings can explain by luck, so there is no clear sign the gage is off.", "Eso cabe en lo que la dispersión de las lecturas puede explicar por azar, así que no hay señal clara de que el sistema esté desviado.";
    plainT1Share: "The band where nearly all of the gage's readings fall takes {repeat}% of the tolerance, and {both}% once the bias is counted too. The usual rule allows at most {most}%, so most of the tolerance is left for the parts themselves.", "La banda donde caen casi todas las lecturas del sistema ocupa {repeat}% de la tolerancia, y {both}% al contar también el sesgo. La regla usual permite como máximo {most}%, para que la mayor parte de la tolerancia quede para las piezas mismas.";
    plainT1ShareFar: "The band where nearly all of the gage's readings fall takes {repeat}% of the tolerance, and its bias alone uses up the share the gage is allowed. The usual rule allows at most {most}%.", "La banda donde caen casi todas las lecturas del sistema ocupa {repeat}% de la tolerancia, y su sesgo solo ya agota la parte que se le permite al sistema. La regla usual permite como máximo {most}%.";
    plainT1Good: "Both are within that, so the gage is good enough for this tolerance.", "Ambas están dentro de eso, así que el sistema es suficientemente bueno para esta tolerancia.";
    plainT1BiasBad: "The scatter alone is within that, but with the bias it is not: the gage repeats well but reads off.", "La dispersión sola está dentro de eso, pero con el sesgo no: el sistema repite bien pero mide desviado.";
    plainT1ScatterBad: "The scatter alone is already more than that: the gage's readings wander too much for this tolerance.", "La dispersión sola ya es más que eso: las lecturas del sistema varían demasiado para esta tolerancia.";
    plainT1Still: "Every reading was the same, so the gage shows no scatter at all: its smallest step is too coarse to see how much it wanders, and the study cannot judge it.", "Todas las lecturas fueron iguales, así que el sistema no muestra dispersión alguna: su paso más pequeño es demasiado grueso para ver cuánto varía, y el estudio no puede juzgarlo.";
    plainT1Coarse: "Its smallest step, {resolution}, is {percent}% of the tolerance, more than the 5% a gage should take, so it is too coarse to show its scatter well.", "Su paso más pequeño, {resolution}, es {percent}% de la tolerancia, más del 5% que debería ocupar un sistema, así que es demasiado grueso para mostrar bien su dispersión.";
    plainT1NextGood: "Next: the gage passes this first check under the best conditions; run a gage R&R study with real parts and several operators before relying on it.", "Siguiente paso: el sistema pasa esta primera revisión en las mejores condiciones; haz un estudio R&R con piezas reales y varios operadores antes de confiar en él.";
    plainT1NextBias: "Next: reset the gage against its reference part, which should take the bias away, then repeat the study; there is no need for a new gage.", "Siguiente paso: ajusta el sistema con su pieza de referencia, lo que debería quitar el sesgo, y repite el estudio; no hace falta un sistema nuevo.";
    plainT1NextScatter: "Next: look for what makes the readings wander (how the part sits, dirt, temperature, wear) and fix it, or choose a more precise gage; a gage R&R study is not worth running until this passes.", "Siguiente paso: busca qué hace variar las lecturas (cómo se coloca la pieza, suciedad, temperatura, desgaste) y corrígelo, o elige un sistema más preciso; no vale la pena un estudio R&R hasta que esto pase.";
    plainT1NextStill: "Next: repeat the study with a gage whose smallest step is much finer than the tolerance.", "Siguiente paso: repite el estudio con un sistema cuyo paso más pequeño sea mucho más fino que la tolerancia.";

    // The details: the type 1 gage study.
    detailsT1Method: "Type 1 gage study: n = {n} readings of a reference part with x_m = {reference}; x̄ = {mean}, s = {sd}, bias = x̄ − x_m = {bias}; its 1-sample t test gives t = {t} on {df} degrees of freedom, p = {p}.", "Estudio tipo 1 del sistema de medición: n = {n} lecturas de una pieza de referencia con x_m = {reference}; x̄ = {mean}, s = {sd}, sesgo = x̄ − x_m = {bias}; su prueba t de 1 muestra da t = {t} con {df} grados de libertad, p = {p}.";
    detailsT1MethodStill: "Type 1 gage study: n = {n} readings of a reference part with x_m = {reference}; x̄ = {mean}, s = 0, bias = x̄ − x_m = {bias}: with no scatter, neither Cg, Cgk nor the bias's t test can be worked out.", "Estudio tipo 1 del sistema de medición: n = {n} lecturas de una pieza de referencia con x_m = {reference}; x̄ = {mean}, s = 0, sesgo = x̄ − x_m = {bias}: sin dispersión, no se pueden calcular Cg, Cgk ni la prueba t del sesgo.";
    detailsT1Indices: "With T = {tolerance}, K = {percent}% and L = {multiplier}: Cg = (K/100 × T)/(L × s) = {cg} and Cgk = (K/200 × T − |bias|)/(L/2 × s) = {cgk}; %Var(repeatability) = K/Cg = {repeat}% and %Var(repeatability and bias) = K/Cgk = {both}%. The usual requirement, Cg and Cgk of at least 1.33, is %Var at most K/1.33 = {most}%.", "Con T = {tolerance}, K = {percent}% y L = {multiplier}: Cg = (K/100 × T)/(L × s) = {cg} y Cgk = (K/200 × T − |sesgo|)/(L/2 × s) = {cgk}; %Var(repetibilidad) = K/Cg = {repeat}% y %Var(repetibilidad y sesgo) = K/Cgk = {both}%. El requisito usual, Cg y Cgk de al menos 1.33, es %Var de a lo más K/1.33 = {most}%.";
    detailsT1IndicesNoCgk: "With T = {tolerance}, K = {percent}% and L = {multiplier}: Cg = (K/100 × T)/(L × s) = {cg} and Cgk = (K/200 × T − |bias|)/(L/2 × s) = {cgk}, at or below 0 since the bias is at least K/200 × T; %Var(repeatability) = K/Cg = {repeat}%. The usual requirement, Cg and Cgk of at least 1.33, is %Var at most K/1.33 = {most}%.", "Con T = {tolerance}, K = {percent}% y L = {multiplier}: Cg = (K/100 × T)/(L × s) = {cg} y Cgk = (K/200 × T − |sesgo|)/(L/2 × s) = {cgk}, en o bajo 0 porque el sesgo es al menos K/200 × T; %Var(repetibilidad) = K/Cg = {repeat}%. El requisito usual, Cg y Cgk de al menos 1.33, es %Var de a lo más K/1.33 = {most}%.";
    detailsT1Resolution: "The resolution {resolution} is {percent}% of the tolerance; a common rule wants at most 5%.", "La resolución {resolution} es {percent}% de la tolerancia; una regla común pide a lo más 5%.";
    detailsT1Reference: "The indices follow the type 1 study of Robert Bosch GmbH's Booklet No. 10, Capability of Measurement and Test Processes (2010), which VDA 5 builds on; other company rules take other K and L, so state the ones used.", "Los índices siguen el estudio tipo 1 del cuaderno n.º 10 de Robert Bosch GmbH, Capability of Measurement and Test Processes (2010), en el que se basa VDA 5; otras reglas de empresa toman otros K y L, así que indica los usados.";
}

fn f(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// The p-value's format, as the tables show it.
fn pv(x: f64) -> Value {
    super::p_shown(x)
}

/// The most reference values In plain words names.
const MOST_NAMED: usize = 8;

/// Gage linearity and bias.
pub fn linearity_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig4", x);
    let ref_value = |x: f64| num("sig6", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let levels: Vec<&Value> = value["levels"].as_array().into_iter().flatten().collect();
    let references: Vec<f64> = levels.iter().filter_map(|level| f(&level["reference"])).collect();
    let (low, high) = (references.first().copied().unwrap_or(f64::NAN), references.last().copied().unwrap_or(f64::NAN));
    let fit = &value["fit"];
    let average = &value["average"];
    let bias = f(&average["bias"]).unwrap_or(f64::NAN);
    let band: Vec<&Value> = value["band"].as_array().into_iter().flatten().collect();
    let (low_fit, high_fit) = (
        band.first().and_then(|point| f(&point["fit"])).unwrap_or(f64::NAN),
        band.last().and_then(|point| f(&point["fit"])).unwrap_or(f64::NAN),
    );
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    plain.push(m(
        "plainLinAsk",
        &[
            ("measurement", measurement),
            ("n", count(n)),
            ("refs", count(references.len())),
            ("low", ref_value(low)),
            ("high", ref_value(high)),
        ],
    ));
    // The average bias.
    let bias_p = f(&average["p"]);
    let mut said = vec![m(if bias >= 0.0 { "plainLinHigh" } else { "plainLinLow" }, &[("bias", sig(bias.abs()))])];
    said.push(match bias_p {
        Some(p_value) if p_value < ALPHA => p("plainLinReal"),
        Some(_) => p("plainLinNoise"),
        None => p("plainLinUntested"),
    });
    plain.push(join(said));
    // The slope.
    let slope_p = f(&fit["pSlope"]);
    let changes = slope_p.is_some_and(|p_value| p_value < ALPHA);
    let ends = [("lowFit", sig(low_fit)), ("low", ref_value(low)), ("highFit", sig(high_fit)), ("high", ref_value(high))];
    plain.push(m(if changes { "plainLinChanges" } else { "plainLinSteady" }, &ends));
    // Each reference on its own.
    let tested: Vec<&&Value> = levels.iter().filter(|level| f(&level["p"]).is_some()).collect();
    if !tested.is_empty() {
        let off: Vec<Value> = tested
            .iter()
            .filter(|level| f(&level["p"]).is_some_and(|p_value| p_value < ALPHA))
            .take(MOST_NAMED)
            .map(|level| {
                m(
                    "plainLinLevel",
                    &[
                        ("reference", ref_value(f(&level["reference"]).unwrap_or(f64::NAN))),
                        ("bias", sig(f(&level["bias"]).unwrap_or(f64::NAN))),
                    ],
                )
            })
            .collect();
        plain.push(if off.is_empty() { p("plainLinLevelsNone") } else { m("plainLinLevels", &[("list", list(off))]) });
    }
    // Against the process variation.
    let variation = f(&meta["variation"]);
    if let (Some(pv_value), Some(percent_bias), Some(percent_linearity)) =
        (variation, f(&average["percentBias"]), f(&value["percentLinearity"]))
    {
        plain.push(m(
            "plainLinShare",
            &[("pv", num("sig6", pv_value)), ("bias", num("fixed2", percent_bias)), ("linearity", num("fixed2", percent_linearity))],
        ));
    }
    // What to do next.
    let biased = bias_p.is_some_and(|p_value| p_value < ALPHA);
    plain.push(if changes {
        p("plainLinNextFix")
    } else if biased {
        m(if bias >= 0.0 { "plainLinNextOffset" } else { "plainLinNextOffsetLow" }, &[("bias", sig(bias.abs()))])
    } else {
        p("plainLinNextOk")
    });
    // The details.
    let df = fit["df"].as_u64().unwrap_or(0) as usize;
    let a = f(&fit["intercept"]).unwrap_or(f64::NAN);
    let b = f(&fit["slope"]).unwrap_or(f64::NAN);
    let s = f(&fit["s"]).unwrap_or(f64::NAN);
    let line = [("n", count(n)), ("refs", count(references.len())), ("a", sig(a)), ("b", sig(b)), ("s", sig(s))];
    let mut first = match (f(&fit["tSlope"]), slope_p, f(&fit["rSquared"])) {
        (Some(t), Some(p_value), Some(r2)) => {
            let mut values = line.to_vec();
            values.extend([("r2", num("fixed1", 100.0 * r2)), ("t", num("fixed2", t)), ("df", count(df)), ("p", pv(p_value))]);
            vec![m("detailsLinFit", &values)]
        }
        _ => vec![m("detailsLinFitFlat", &line)],
    };
    let mut ends = ends.to_vec();
    ends.push(("df", count(df)));
    first.push(m("detailsLinEnds", &ends));
    details.push(join(first));
    details.push(match (f(&average["sd"]), f(&average["t"]), bias_p) {
        (Some(sr), Some(t), Some(p_value)) => m(
            match (value["method"].as_str(), average["method"].as_str()) {
                (Some("range"), Some("range")) => "detailsLinAverageRange",
                (Some("range"), _) => "detailsLinAverageMixed",
                _ => "detailsLinAverage",
            },
            &[
                ("bias", sig(bias)),
                ("sr", sig(sr)),
                ("df", {
                    let df = average["df"].as_f64().unwrap_or(0.0);
                    if df.fract() == 0.0 { count(df as usize) } else { num("fixed2", df) }
                }),
                ("t", num("fixed2", t)),
                ("p", pv(p_value)),
            ],
        ),
        _ => p("detailsLinAverageUntested"),
    });
    if let (Some(pv_value), Some(linearity), Some(percent), Some(percent_bias)) =
        (variation, f(&value["linearity"]), f(&value["percentLinearity"]), f(&average["percentBias"]))
    {
        details.push(m(
            "detailsLinVariation",
            &[
                ("pv", num("sig6", pv_value)),
                ("linearity", sig(linearity)),
                ("percent", num("fixed2", percent)),
                ("bias", num("fixed2", percent_bias)),
            ],
        ));
    }
    details.push(p("detailsLinReference"));
    (plain, details)
}

/// The share of the tolerance Cg and Cgk of 1.33 leave the gage, in percent.
pub fn most_percent(percent: f64) -> f64 {
    percent / LEAST_CG
}

/// The type 1 gage study.
pub fn type1_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig4", x);
    let n = value["n"].as_u64().unwrap_or(0) as usize;
    let reference = f(&meta["reference"]).unwrap_or(f64::NAN);
    let tolerance = f(&meta["tolerance"]).unwrap_or(f64::NAN);
    let percent = f(&meta["percent"]).unwrap_or(20.0);
    let multiplier = f(&meta["multiplier"]).unwrap_or(6.0);
    let mean = f(&value["mean"]).unwrap_or(f64::NAN);
    let sd = f(&value["sd"]).unwrap_or(f64::NAN);
    let bias = f(&value["bias"]).unwrap_or(f64::NAN);
    let (cg, cgk) = (f(&value["cg"]), f(&value["cgk"]));
    let most = most_percent(percent);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    plain.push(m(
        "plainT1Ask",
        &[("measurement", measurement), ("tolerance", num("sig6", tolerance)), ("reference", num("sig8", reference)), ("n", count(n))],
    ));
    let Some(cg) = cg else {
        // No scatter: nothing to judge.
        plain.push(p("plainT1Still"));
        plain.push(p("plainT1NextStill"));
        details.push(m(
            "detailsT1MethodStill",
            &[("n", count(n)), ("reference", num("sig8", reference)), ("mean", num("sig8", mean)), ("bias", sig(bias))],
        ));
        details.push(p("detailsT1Reference"));
        return (plain, details);
    };
    let cgk = cgk.unwrap_or(f64::NAN);
    let mut said = vec![m("plainT1Spread", &[("mean", num("sig8", mean)), ("sd", sig(sd))])];
    said.push(m(if bias >= 0.0 { "plainT1High" } else { "plainT1Low" }, &[("bias", sig(bias.abs()))]));
    let biased = f(&value["p"]).is_some_and(|p_value| p_value < ALPHA);
    said.push(p(if biased { "plainT1Real" } else { "plainT1Noise" }));
    plain.push(join(said));
    let repeat = f(&value["percentRepeatability"]).unwrap_or(f64::NAN);
    let both = f(&value["percentRepeatabilityBias"]);
    let mut verdict = vec![match both {
        Some(both) => m("plainT1Share", &[("repeat", num("fixed1", repeat)), ("both", num("fixed1", both)), ("most", num("fixed1", most))]),
        None => m("plainT1ShareFar", &[("repeat", num("fixed1", repeat)), ("most", num("fixed1", most))]),
    }];
    let scatter_ok = cg >= LEAST_CG;
    let bias_ok = cgk >= LEAST_CG;
    verdict.push(p(match (scatter_ok, bias_ok) {
        (true, true) => "plainT1Good",
        (true, false) => "plainT1BiasBad",
        _ => "plainT1ScatterBad",
    }));
    plain.push(join(verdict));
    let resolution = f(&meta["resolution"]);
    let percent_resolution = f(&value["percentResolution"]);
    if let (Some(resolution), Some(share)) = (resolution, percent_resolution)
        && share > MOST_RESOLUTION
    {
        plain.push(m("plainT1Coarse", &[("resolution", num("sig6", resolution)), ("percent", num("fixed2", share))]));
    }
    plain.push(p(match (scatter_ok, bias_ok) {
        (true, true) => "plainT1NextGood",
        (true, false) => "plainT1NextBias",
        _ => "plainT1NextScatter",
    }));
    // The details.
    details.push(m(
        "detailsT1Method",
        &[
            ("n", count(n)),
            ("reference", num("sig8", reference)),
            ("mean", num("sig8", mean)),
            ("sd", sig(sd)),
            ("bias", sig(bias)),
            ("t", num("fixed2", f(&value["t"]).unwrap_or(f64::NAN))),
            ("df", count(value["df"].as_u64().unwrap_or(0) as usize)),
            ("p", pv(f(&value["p"]).unwrap_or(f64::NAN))),
        ],
    ));
    let mut indices = vec![
        ("tolerance", num("sig6", tolerance)),
        ("percent", num("number", percent)),
        ("multiplier", num("number", multiplier)),
        ("cg", num("fixed2", cg)),
        ("cgk", num("fixed2", cgk)),
        ("repeat", num("fixed1", repeat)),
        ("most", num("fixed1", most)),
    ];
    details.push(match both {
        Some(both) => {
            indices.push(("both", num("fixed1", both)));
            m("detailsT1Indices", &indices)
        }
        None => m("detailsT1IndicesNoCgk", &indices),
    });
    if let (Some(resolution), Some(share)) = (resolution, percent_resolution) {
        details.push(m("detailsT1Resolution", &[("resolution", num("sig6", resolution)), ("percent", num("fixed2", share))]));
    }
    details.push(p("detailsT1Reference"));
    (plain, details)
}
