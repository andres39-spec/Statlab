//! In plain words and The details for EMP crossed, Wheeler's evaluation of the measurement process,
//! with the words of its tables, readings, charts and glossary. The reader writes them into the
//! saved result.

use serde_json::{Value, json};

use super::{join, list, m, num, p, p_detail};
use crate::scripts::emp::Flags;

words! {
    // The tables, readings, charts and glossary.
    empTestRetest: "Test-retest error", "Error de prueba y reprueba";
    empProbableError: "Probable error", "Error probable";
    empIccNoBias: "Intraclass correlation (no bias)", "Correlación intraclase (sin sesgo)";
    empIccWithBias: "Intraclass correlation (with bias)", "Correlación intraclase (con sesgo)";
    empIccWithInteraction: "Intraclass correlation (with bias and interaction)", "Correlación intraclase (con sesgo e interacción)";
    empIccTerm: "Intraclass correlation", "Correlación intraclase";
    empBiasImpact: "Bias impact", "Impacto del sesgo";
    empInteractionImpact: "Bias and interaction impact", "Impacto del sesgo y la interacción";
    empStatistics: "EMP statistics", "Estadísticas EMP";
    empStatistic: "Statistic", "Estadística";
    empValue: "Value", "Valor";
    empClass: "Class", "Clase";
    empAttenuation: "Attenuation (%)", "Atenuación (%)";
    empClass1: "First class", "Primera clase";
    empClass2: "Second class", "Segunda clase";
    empClass3: "Third class", "Tercera clase";
    empClass4: "Fourth class", "Cuarta clase";
    empGuidelines: "Classification guidelines", "Guía de clasificación";
    empIccFrom: "Intraclass correlation from", "Correlación intraclase desde";
    empIccTo: "to", "hasta";
    empAttenuationFrom: "Attenuation from (%)", "Atenuación desde (%)";
    empAttenuationTo: "to (%)", "hasta (%)";
    empResolution: "Effective resolution", "Resolución efectiva";
    empLowerBound: "Lower bound of the increment (0.1 × PE)", "Cota inferior del incremento (0.1 × EP)";
    empSmallest: "Smallest effective increment (0.22 × PE)", "Incremento efectivo más pequeño (0.22 × EP)";
    empIncrement: "Measurement increment (from the data)", "Incremento de medición (de los datos)";
    empIncrementGiven: "Measurement increment (given)", "Incremento de medición (dado)";
    empLargest: "Largest effective increment (2.2 × PE)", "Incremento efectivo más grande (2.2 × EP)";
    empRecommended: "Recommended increment", "Incremento recomendado";
    empIncrementTooFine: "The measurement increment, {inc}, is below the lower bound {lower}: the last digit recorded is mostly noise; strongly consider recording fewer decimals.", "El incremento de medición, {inc}, es menor que la cota inferior {lower}: el último dígito registrado es casi todo ruido; considera seriamente registrar menos decimales.";
    empIncrementFine: "The measurement increment, {inc}, is below the smallest effective increment {smallest}: consider recording one decimal fewer.", "El incremento de medición, {inc}, es menor que el incremento efectivo más pequeño {smallest}: considera registrar un decimal menos.";
    empIncrementCoarse: "The measurement increment, {inc}, is above the largest effective increment {largest}: the rounding hides real differences; record more decimals.", "El incremento de medición, {inc}, es mayor que el incremento efectivo más grande {largest}: el redondeo oculta diferencias reales; registra más decimales.";
    empIncrementRight: "The measurement increment, {inc}, is between the smallest and largest effective increments: the measurements are recorded about as finely as they can be trusted.", "El incremento de medición, {inc}, está entre los incrementos efectivos más pequeño y más grande: las mediciones se registran con la finura en que se puede confiar.";
    empNoError: "Every repeated reading is identical, so the probable error is 0 and the effective resolution has no bounds; check that the gage reads enough decimals.", "Cada lectura repetida es idéntica, así que el error probable es 0 y la resolución efectiva no tiene cotas; revisa que el instrumento lea suficientes decimales.";
    empNoWideRange: "No range is above the repeatability chart's upper limit.", "Ningún rango está sobre el límite superior de la gráfica de repetibilidad.";
    empNoWideStdev: "No standard deviation is above the repeatability chart's upper limit.", "Ninguna desviación estándar está sobre el límite superior de la gráfica de repetibilidad.";
    empWideRange: "Ranges above the repeatability chart's upper limit (operator · part): {names}. Look for a special cause in those readings.", "Rangos sobre el límite superior de la gráfica de repetibilidad (operador · pieza): {names}. Busca una causa especial en esas lecturas.";
    empWideStdev: "Standard deviations above the repeatability chart's upper limit (operator · part): {names}. Look for a special cause in those readings.", "Desviaciones estándar sobre el límite superior de la gráfica de repetibilidad (operador · pieza): {names}. Busca una causa especial en esas lecturas.";
    empAnomeNone: "Analysis of main effects: every operator's average is within the decision limits (α = {alpha}), so the operators show no bias between them.", "Análisis de efectos principales: el promedio de cada operador está dentro de los límites de decisión (α = {alpha}), así que los operadores no muestran sesgo entre ellos.";
    empAnomeSome: "Analysis of main effects: the averages of {names} are outside the decision limits (α = {alpha}), so the operators add bias to the measurements.", "Análisis de efectos principales: los promedios de {names} están fuera de los límites de decisión (α = {alpha}), así que los operadores agregan sesgo a las mediciones.";
    empAnomrNone: "Analysis of mean ranges: every operator's test-retest error is within the decision limits (α = {alpha}), so they measure about equally consistently.", "Análisis de rangos medios: el error de prueba y reprueba de cada operador está dentro de los límites de decisión (α = {alpha}), así que miden con una consistencia parecida.";
    empAnomrSome: "Analysis of mean ranges: the test-retest errors of {names} are outside the decision limits (α = {alpha}), so some operators measure more or less consistently than the others.", "Análisis de rangos medios: los errores de prueba y reprueba de {names} están fuera de los límites de decisión (α = {alpha}), así que algunos operadores miden con más o menos consistencia que los demás.";
    empXbarRNote: "The Xbar and R method estimates the test-retest error from the average range, on Patnaik's degrees of freedom for that average, and gives no interaction.", "El método de Xbarra y R estima el error de prueba y reprueba a partir del rango promedio, con los grados de libertad de Patnaik para ese promedio, y no da interacción.";
    empClassesNote: "Wheeler's classes: first from an intraclass correlation of 0.8, second from 0.5, third from 0.2, fourth below; the attenuation is how much the measurement error weakens a process signal on a process behavior chart.", "Las clases de Wheeler: primera desde una correlación intraclase de 0.8, segunda desde 0.5, tercera desde 0.2, cuarta por debajo; la atenuación es cuánto debilita el error de medición una señal del proceso en una gráfica de comportamiento del proceso.";
    empRepeatRange: "Repeatability chart (ranges)", "Gráfica de repetibilidad (rangos)";
    empRepeatStdev: "Repeatability chart (standard deviations)", "Gráfica de repetibilidad (desviaciones estándar)";
    empStdev: "Standard deviation", "Desviación estándar";
    empSBar: "S̄", "S̄";
    empRepeatKeyRange: "Each point is the range of one operator's repeated readings of one part. A point above the upper limit is a part the operator could not read consistently.", "Cada punto es el rango de las lecturas repetidas de un operador en una pieza. Un punto sobre el límite superior es una pieza que el operador no pudo leer de forma consistente.";
    empRepeatKeyStdev: "Each point is the standard deviation of one operator's repeated readings of one part. A point above the upper limit is a part the operator could not read consistently.", "Cada punto es la desviación estándar de las lecturas repetidas de un operador en una pieza. Un punto sobre el límite superior es una pieza que el operador no pudo leer de forma consistente.";
    empSignalTitle: "Signal-to-noise chart (averages)", "Gráfica de señal a ruido (promedios)";
    empSignalKey: "Each point is one operator's average for one part. The limits come from the test-retest error alone, so the more points outside them, the better the measurement tells the parts apart.", "Cada punto es el promedio de un operador en una pieza. Los límites salen solo del error de prueba y reprueba, así que entre más puntos queden fuera, mejor distingue la medición las piezas.";
    empAnomeTitle: "Analysis of main effects (ANOME)", "Análisis de efectos principales (ANOME)";
    empAnomeKey: "Each point is one operator's average over every part. A point outside the decision limits is an operator whose readings run higher or lower than the others'.", "Cada punto es el promedio de un operador sobre todas las piezas. Un punto fuera de los límites de decisión es un operador cuyas lecturas salen más altas o más bajas que las de los demás.";
    empAnomrRangeTitle: "Analysis of mean ranges (ANOMR)", "Análisis de rangos medios (ANOMR)";
    empAnomrStdevTitle: "Analysis of mean standard deviations", "Análisis de desviaciones estándar medias";
    empAnomrTerm: "Analysis of mean ranges", "Análisis de rangos medios";
    empMeanRange: "Mean range", "Rango medio";
    empPooledStdev: "Pooled standard deviation", "Desviación estándar combinada";
    empAnomrKeyRange: "Each point is one operator's average range over every part. A point above the upper decision limit is an operator who measures less consistently than the others; below the lower one, more consistently.", "Cada punto es el rango promedio de un operador sobre todas las piezas. Un punto sobre el límite de decisión superior es un operador que mide con menos consistencia que los demás; bajo el inferior, con más.";
    empAnomrKeyStdev: "Each point is one operator's pooled standard deviation over every part. A point above the upper decision limit is an operator who measures less consistently than the others; below the lower one, more consistently.", "Cada punto es la desviación estándar combinada de un operador sobre todas las piezas. Un punto sobre el límite de decisión superior es un operador que mide con menos consistencia que los demás; bajo el inferior, con más.";
    empUdl: "UDL", "LDS";
    empLdl: "LDL", "LDI";
    empParallelTitle: "Parallelism plot", "Gráfica de paralelismo";
    glossaryEmpTestRetest: "the standard deviation of repeated readings of the same part by the same operator: the measurement's own noise, σₑ.", "la desviación estándar de las lecturas repetidas de la misma pieza por el mismo operador: el ruido propio de la medición, σₑ.";
    glossaryEmpProbableError: "0.6745σₑ: half of the readings of one part fall within one probable error of their average, so it is the uncertainty of a single reading.", "0.6745σₑ: la mitad de las lecturas de una pieza caen a no más de un error probable de su promedio, así que es la incertidumbre de una sola lectura.";
    glossaryEmpIcc: "the share of the variation in the readings that comes from the parts themselves, σ²(part)/σ²(total); 1 is a perfect measurement.", "la parte de la variación de las lecturas que viene de las piezas mismas, σ²(pieza)/σ²(total); 1 es una medición perfecta.";
    glossaryEmpAttenuation: "1 − √ICC: how much measurement error weakens a change in the process as it shows on a chart of the measurements.", "1 − √CCI: cuánto debilita el error de medición un cambio del proceso tal como se ve en una gráfica de las mediciones.";
    glossaryEmpResolution: "how finely the measurements are worth recording, from 0.22 to 2.2 probable errors (Wheeler).", "con qué finura vale la pena registrar las mediciones, de 0.22 a 2.2 errores probables (Wheeler).";
    glossaryEmpAnome: "each operator's average against decision limits about the grand average, from the analysis of means: a point outside is an operator's bias.", "el promedio de cada operador frente a límites de decisión alrededor del promedio general, del análisis de medias: un punto fuera es un sesgo del operador.";
    glossaryEmpAnomr: "each operator's average range against decision limits about their mean, from the analysis of means for variances: a point outside is an operator whose test-retest error differs.", "el rango promedio de cada operador frente a límites de decisión alrededor de su media, del análisis de medias para varianzas: un punto fuera es un operador cuyo error de prueba y reprueba es distinto.";

    // In plain words.
    plainEmpShare: "Of the scatter in these readings, {pct}% comes from real differences between the parts; the rest is what the measuring adds.", "De la dispersión de estas lecturas, el {pct}% viene de diferencias reales entre las piezas; el resto es lo que agrega la medición.";
    plainEmpClass1: "That puts the measuring in the first of four classes, the best: it dulls a change in the process by only {att}%, so a chart of these readings will show a real change in the process almost as quickly as perfect measuring would.", "Eso pone la medición en la primera de cuatro clases, la mejor: atenúa un cambio del proceso solo un {att}%, así que una gráfica de estas lecturas mostrará un cambio real del proceso casi tan rápido como lo haría una medición perfecta.";
    plainEmpClass2: "That puts the measuring in the second of four classes: it dulls a change in the process by about {att}%, so a chart of these readings still shows a large change quickly, but a small one takes longer to show.", "Eso pone la medición en la segunda de cuatro clases: atenúa un cambio del proceso cerca de un {att}%, así que una gráfica de estas lecturas todavía muestra rápido un cambio grande, pero uno pequeño tarda más en verse.";
    plainEmpClass3: "That puts the measuring in the third of four classes: it dulls a change in the process by about {att}%, so a chart of these readings shows only large changes, and slowly.", "Eso pone la medición en la tercera de cuatro clases: atenúa un cambio del proceso cerca de un {att}%, así que una gráfica de estas lecturas muestra solo cambios grandes, y despacio.";
    plainEmpClass4: "That puts the measuring in the fourth and last class: it dulls a change in the process by {att}%, more than half, so a chart of these readings can hardly show changes in the process at all.", "Eso pone la medición en la cuarta y última clase: atenúa un cambio del proceso un {att}%, más de la mitad, así que una gráfica de estas lecturas casi no puede mostrar cambios del proceso.";
    plainEmpNoVariation: "Every reading came out the same, so there is nothing to compare: check that the parts really differ and that the gage shows enough decimals.", "Todas las lecturas salieron iguales, así que no hay nada que comparar: revisa que las piezas de verdad difieran y que el instrumento muestre suficientes decimales.";
    plainEmpHigh: "the readings by {names} run higher on average than the rest", "las lecturas de {names} salen más altas en promedio que las demás";
    plainEmpLow: "the readings by {names} run lower on average than the rest", "las lecturas de {names} salen más bajas en promedio que las demás";
    plainEmpBias: "The operators do not read alike: {said}, by more than the scatter of measuring the same part again can explain.", "Los operadores no leen igual: {said}, por más de lo que explica la dispersión de medir la misma pieza otra vez.";
    plainEmpBiasCost: "If they all read alike, real part differences would make up {pct}% of the scatter instead.", "Si todos leyeran igual, las diferencias reales entre piezas serían el {pct}% de la dispersión.";
    plainEmpAlike: "The operators read alike: their averages differ by no more than the scatter of measuring the same part again can explain.", "Los operadores leen igual: sus promedios difieren por no más de lo que explica la dispersión de medir la misma pieza otra vez.";
    plainEmpLessSteady: "When measuring the same part again, the readings by {names} scatter more than the rest; watch how they measure.", "Al medir la misma pieza otra vez, las lecturas de {names} se dispersan más que las demás; observa cómo miden.";
    plainEmpSteadier: "When measuring the same part again, the readings by {names} scatter less than the rest; their way of measuring may be worth copying.", "Al medir la misma pieza otra vez, las lecturas de {names} se dispersan menos que las demás; su forma de medir puede valer la pena copiarla.";
    plainEmpOnPart: "{operator} on part {part}", "{operator} en la pieza {part}";
    plainEmpWide: "A few single parts were read much less consistently than usual ({names}); check what happened with those readings.", "Algunas piezas sueltas se leyeron con mucha menos consistencia que lo usual ({names}); revisa qué pasó con esas lecturas.";
    plainEmpTooFine: "Your readings are written in steps of {inc}, much finer than this measuring can really tell apart (steps of about {smallest} at best): the last digit is mostly noise, so you could record one decimal fewer.", "Tus lecturas se escriben en pasos de {inc}, mucho más finos de lo que esta medición puede distinguir de verdad (pasos de unos {smallest} en el mejor caso): el último dígito es casi todo ruido, así que podrías registrar un decimal menos.";
    plainEmpFine: "Your readings are written in steps of {inc}, a little finer than this measuring can tell apart (steps of about {smallest}); recording one decimal fewer would lose little.", "Tus lecturas se escriben en pasos de {inc}, un poco más finos de lo que esta medición puede distinguir (pasos de unos {smallest}); registrar un decimal menos perdería poco.";
    plainEmpCoarse: "Your readings are written in steps of {inc}, coarser than this measuring can tell apart (it can show steps of about {largest}), so the rounding hides real differences: record more decimals.", "Tus lecturas se escriben en pasos de {inc}, más gruesos de lo que esta medición puede distinguir (puede mostrar pasos de unos {largest}), así que el redondeo oculta diferencias reales: registra más decimales.";
    plainEmpRight: "Your readings are written in steps of {inc}, about as finely as this measuring can tell apart, so keep recording them that way.", "Tus lecturas se escriben en pasos de {inc}, más o menos con la finura que esta medición puede distinguir, así que sigue registrándolas así.";
    plainEmpNextGood: "Next: the measuring is good enough to follow the process, so chart these readings over time and act on what the chart shows.", "Siguiente paso: la medición es suficiente para seguir el proceso, así que grafica estas lecturas a lo largo del tiempo y actúa según lo que muestre la gráfica.";
    plainEmpNextOperators: "Next: bring the operators' ways of measuring together (one written method, training, or a fixture that leaves less to the person), which would raise the share of real part differences toward {pct}%; then run the study again.", "Siguiente paso: unifica las formas de medir de los operadores (un método escrito, capacitación o una sujeción que deje menos a la persona), lo que subiría la parte de diferencias reales entre piezas hacia el {pct}%; luego repite el estudio.";
    plainEmpNextSteady: "Next: find out why some operators' readings scatter more (how they hold the part, read the gage or set it up), bring them in line with the steadier ones, then run the study again.", "Siguiente paso: averigua por qué las lecturas de algunos operadores se dispersan más (cómo sujetan la pieza, leen el instrumento o lo ajustan), alinéalos con los más estables y luego repite el estudio.";

    // The details.
    detailsEmpAnovaKept: "EMP crossed (Wheeler's evaluation of the measurement process): {operators} operators × {parts} parts × {trials} trials. The variance components come from the two-way ANOVA, whose interaction p = {p} keeps it at α = {alpha}: σ²(test-retest) = MS(error) = {ve}; σ²(operator) = (MS(operator) − MS(part × operator))/(a·n) = {vo}; σ²(part × operator) = (MS(part × operator) − MS(error))/n = {vpo}; σ²(part) = (MS(part) − MS(part × operator))/(b·n) = {vp}; negative estimates are set to 0. σₑ = {se} on ν = {df} degrees of freedom, the error's.", "EMP cruzado (la evaluación del proceso de medición de Wheeler): {operators} operadores × {parts} piezas × {trials} ensayos. Los componentes de varianza salen del ANOVA de dos factores, cuyo p de la interacción, {p}, la conserva con α = {alpha}: σ²(prueba y reprueba) = MC(error) = {ve}; σ²(operador) = (MC(operador) − MC(pieza × operador))/(a·n) = {vo}; σ²(pieza × operador) = (MC(pieza × operador) − MC(error))/n = {vpo}; σ²(pieza) = (MC(pieza) − MC(pieza × operador))/(b·n) = {vp}; las estimaciones negativas se ponen en 0. σₑ = {se} con ν = {df} grados de libertad, los del error.";
    detailsEmpAnovaRemoved: "EMP crossed (Wheeler's evaluation of the measurement process): {operators} operators × {parts} parts × {trials} trials. The variance components come from the two-way ANOVA, whose interaction p = {p} is at least α = {alpha}, so it is pooled with the error: σ²(test-retest) = MS(error) = {ve}; σ²(operator) = (MS(operator) − MS(error))/(a·n) = {vo}; σ²(part) = (MS(part) − MS(error))/(b·n) = {vp}; negative estimates are set to 0. σₑ = {se} on ν = {df} degrees of freedom, the pooled error's.", "EMP cruzado (la evaluación del proceso de medición de Wheeler): {operators} operadores × {parts} piezas × {trials} ensayos. Los componentes de varianza salen del ANOVA de dos factores, cuyo p de la interacción, {p}, es al menos α = {alpha}, así que se combina con el error: σ²(prueba y reprueba) = MC(error) = {ve}; σ²(operador) = (MC(operador) − MC(error))/(a·n) = {vo}; σ²(pieza) = (MC(pieza) − MC(error))/(b·n) = {vp}; las estimaciones negativas se ponen en 0. σₑ = {se} con ν = {df} grados de libertad, los del error combinado.";
    detailsEmpXbarR: "EMP crossed (Wheeler's evaluation of the measurement process) by Xbar and R: {operators} operators × {parts} parts × {trials} trials. σₑ = R̄/d₂*(ab, n) = {se}; σ²(operator) = (x̄diff/d₂*(1, b))² − σₑ²/(a·n) = {vo}; σ²(part) = (Rp/d₂*(1, a))² = {vp}. σₑ's degrees of freedom are Patnaik's for the average of {g} ranges of {trials} values, the ν with Γ((ν + 1)/2)²·2/(ν·Γ(ν/2)²) = d₂²/(d₂² + d₃²/g): ν = {df}.", "EMP cruzado (la evaluación del proceso de medición de Wheeler) por Xbarra y R: {operators} operadores × {parts} piezas × {trials} ensayos. σₑ = R̄/d₂*(ab, n) = {se}; σ²(operador) = (x̄dif/d₂*(1, b))² − σₑ²/(a·n) = {vo}; σ²(pieza) = (Rp/d₂*(1, a))² = {vp}. Los grados de libertad de σₑ son los de Patnaik para el promedio de {g} rangos de {trials} valores, el ν con Γ((ν + 1)/2)²·2/(ν·Γ(ν/2)²) = d₂²/(d₂² + d₃²/g): ν = {df}.";
    detailsEmpProbable: "Probable error PE = Φ⁻¹(0.75)·σₑ = 0.674490 × {se} = {pe}.", "Error probable EP = Φ⁻¹(0.75)·σₑ = 0.674490 × {se} = {pe}.";
    detailsEmpIccNoBias: "ICC(no bias) = σ²(part)/(σ²(part) + σₑ²) = {icc} ({pct}%), class {class}, attenuation 1 − √ICC = {att}%.", "CCI(sin sesgo) = σ²(pieza)/(σ²(pieza) + σₑ²) = {icc} ({pct}%), clase {class}, atenuación 1 − √CCI = {att}%.";
    detailsEmpIccWithBias: "ICC(with bias) = σ²(part)/(σ²(part) + σₑ² + σ²(operator)) = {icc} ({pct}%), class {class}, attenuation {att}%.", "CCI(con sesgo) = σ²(pieza)/(σ²(pieza) + σₑ² + σ²(operador)) = {icc} ({pct}%), clase {class}, atenuación {att}%.";
    detailsEmpIccWithInteraction: "ICC(with bias and interaction) = σ²(part)/(σ²(part) + σₑ² + σ²(operator) + σ²(part × operator)) = {icc} ({pct}%), class {class}, attenuation {att}%.", "CCI(con sesgo e interacción) = σ²(pieza)/(σ²(pieza) + σₑ² + σ²(operador) + σ²(pieza × operador)) = {icc} ({pct}%), clase {class}, atenuación {att}%.";
    detailsEmpBiasImpact: "Bias impact = ICC(no bias) − ICC(with bias) = {impact}.", "Impacto del sesgo = CCI(sin sesgo) − CCI(con sesgo) = {impact}.";
    detailsEmpInteractionImpact: "Bias and interaction impact = ICC(no bias) − ICC(with bias and interaction) = {impact}.", "Impacto del sesgo y la interacción = CCI(sin sesgo) − CCI(con sesgo e interacción) = {impact}.";
    detailsEmpClasses: "Classes: first from ICC 0.8 (attenuation up to 10.56%), second from 0.5 (up to 29.29%), third from 0.2 (up to 55.28%), fourth below.", "Clases: primera desde CCI 0.8 (atenuación hasta 10.56%), segunda desde 0.5 (hasta 29.29%), tercera desde 0.2 (hasta 55.28%), cuarta por debajo.";
    detailsEmpResolutionData: "Effective resolution: 0.1·PE = {lower}, 0.22·PE = {smallest}, 2.2·PE = {largest}; the measurement increment, {inc}, is one unit of the last decimal place the data use; the recommended increment is the power of ten at or above 0.22·PE, {rec}.", "Resolución efectiva: 0.1·EP = {lower}, 0.22·EP = {smallest}, 2.2·EP = {largest}; el incremento de medición, {inc}, es una unidad del último lugar decimal que usan los datos; el incremento recomendado es la potencia de diez igual o mayor que 0.22·EP, {rec}.";
    detailsEmpResolutionGiven: "Effective resolution: 0.1·PE = {lower}, 0.22·PE = {smallest}, 2.2·PE = {largest}; the measurement increment, {inc}, is the one given; the recommended increment is the power of ten at or above 0.22·PE, {rec}.", "Resolución efectiva: 0.1·EP = {lower}, 0.22·EP = {smallest}, 2.2·EP = {largest}; el incremento de medición, {inc}, es el dado; el incremento recomendado es la potencia de diez igual o mayor que 0.22·EP, {rec}.";
    detailsEmpChartsRange: "The repeatability chart plots each operator's range of each part's {trials} readings about R̄ = {center}, with limits D₃R̄ = {lo} and D₄R̄ = {hi}; the signal-to-noise chart plots each operator's averages against x̄ ± 3σ̂/√n with σ̂ = R̄/d₂, from {mlo} to {mhi}: averages outside them are parts the measurement tells apart from its own noise.", "La gráfica de repetibilidad marca el rango de cada operador en las {trials} lecturas de cada pieza alrededor de R̄ = {center}, con límites D₃R̄ = {lo} y D₄R̄ = {hi}; la gráfica de señal a ruido marca los promedios de cada operador frente a x̄ ± 3σ̂/√n con σ̂ = R̄/d₂, de {mlo} a {mhi}: los promedios fuera de ellos son piezas que la medición distingue de su propio ruido.";
    detailsEmpChartsStdev: "With {trials} readings a part (more than 8), the repeatability chart plots each operator's standard deviation of each part's readings about S̄ = {center}, with limits B₃S̄ = {lo} and B₄S̄ = {hi}; the signal-to-noise chart plots each operator's averages against x̄ ± 3σ̂/√n with σ̂ = S̄/c₄, from {mlo} to {mhi}: averages outside them are parts the measurement tells apart from its own noise.", "Con {trials} lecturas por pieza (más de 8), la gráfica de repetibilidad marca la desviación estándar de cada operador en las lecturas de cada pieza alrededor de S̄ = {center}, con límites B₃S̄ = {lo} y B₄S̄ = {hi}; la gráfica de señal a ruido marca los promedios de cada operador frente a x̄ ± 3σ̂/√n con σ̂ = S̄/c₄, de {mlo} a {mhi}: los promedios fuera de ellos son piezas que la medición distingue de su propio ruido.";
    detailsEmpAnome: "Analysis of main effects: each operator's average against x̄ ± h·σₑ·√((k − 1)/(k·a·n)), from {lo} to {hi}, where h = {h} is the exact critical value of the analysis of means (Nelson, 1983) for k = {k} operators on ν = {df} degrees of freedom at α = {alpha}. Taking Student's t(α/2) for each operator alone, as some software does, would flag operators more often than α.", "Análisis de efectos principales: el promedio de cada operador frente a x̄ ± h·σₑ·√((k − 1)/(k·a·n)), de {lo} a {hi}, donde h = {h} es el valor crítico exacto del análisis de medias (Nelson, 1983) para k = {k} operadores con ν = {df} grados de libertad y α = {alpha}. Tomar la t de Student(α/2) para cada operador por separado, como hace algún software, señalaría operadores más seguido que α.";
    detailsEmpAnomrRange: "Analysis of mean ranges: each operator's mean range R̄ⱼ against the beta form of the analysis of means for variances (Wludyka and Nelson, 1997): R̄ⱼ²/ΣR̄ᵢ² lies between the α/(2k) and 1 − α/(2k) points of Beta(ν/2, (k − 1)ν/2) (α/2 each with two operators), each mean range a scaled χ on Patnaik's ν = {rdf}; the limits are {lo} and {hi} about {center}.", "Análisis de rangos medios: el rango medio R̄ⱼ de cada operador frente a la forma beta del análisis de medias para varianzas (Wludyka y Nelson, 1997): R̄ⱼ²/ΣR̄ᵢ² está entre los puntos α/(2k) y 1 − α/(2k) de Beta(ν/2, (k − 1)ν/2) (α/2 cada uno con dos operadores), cada rango medio una χ escalada con la ν de Patnaik = {rdf}; los límites son {lo} y {hi} alrededor de {center}.";
    detailsEmpAnomrStdev: "Analysis of mean standard deviations: each operator's pooled standard deviation Sⱼ against the beta form of the analysis of means for variances (Wludyka and Nelson, 1997): Sⱼ²/ΣSᵢ² lies between the α/(2k) and 1 − α/(2k) points of Beta(ν/2, (k − 1)ν/2) (α/2 each with two operators), each Sⱼ² on ν = a(n − 1) = {rdf} degrees of freedom; the limits are {lo} and {hi} about {center}.", "Análisis de desviaciones estándar medias: la desviación estándar combinada Sⱼ de cada operador frente a la forma beta del análisis de medias para varianzas (Wludyka y Nelson, 1997): Sⱼ²/ΣSᵢ² está entre los puntos α/(2k) y 1 − α/(2k) de Beta(ν/2, (k − 1)ν/2) (α/2 cada uno con dos operadores), cada Sⱼ² con ν = a(n − 1) = {rdf} grados de libertad; los límites son {lo} y {hi} alrededor de {center}.";
    detailsEmpReference: "Wheeler's EMP III: Using Imperfect Data (SPC Press, 2006) and \"An Honest Gauge R&R Study\" (2009) define the probable error, the intraclass correlations with their classes and attenuation, the effective resolution and the charts; the variance components follow the crossed gage R&R of AIAG's Measurement Systems Analysis (4th ed., 2010).", "EMP III: Using Imperfect Data de Wheeler (SPC Press, 2006) y \"An Honest Gauge R&R Study\" (2009) definen el error probable, las correlaciones intraclase con sus clases y atenuación, la resolución efectiva y las gráficas; los componentes de varianza siguen el R&R cruzado del manual Measurement Systems Analysis de AIAG (4.ª ed., 2010).";
}

/// A component's variance by its source.
fn variance(value: &Value, source: &str) -> f64 {
    value["components"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["source"] == source)
        .and_then(|row| row["variance"].as_f64())
        .unwrap_or(f64::NAN)
}

/// Names as a list in words.
fn names(items: &[String]) -> Value {
    list(items.iter().map(|name| json!(name)).collect())
}

/// The EMP crossed study.
pub fn emp_story(meta: &Value, value: &Value, flags: &Flags) -> (Vec<Value>, Vec<Value>) {
    let operators = meta["operators"].as_array().map_or(0, Vec::len);
    let parts = meta["parts"].as_array().map_or(0, Vec::len);
    let trials = meta["trials"].as_u64().unwrap_or(0) as usize;
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let decision = meta["decision"].as_f64().unwrap_or(0.05);
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    let sig = |x: f64| num("sig6", x);
    let pct = |x: f64| num("fixed2", 100.0 * x);
    let get = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
    let intraclass: Vec<&Value> = value["intraclass"].as_array().map(|items| items.iter().collect()).unwrap_or_default();
    let find = |kind: &str| intraclass.iter().find(|item| item["kind"] == kind).copied();
    let actual = intraclass.last().copied();
    let no_bias = find("noBias");
    let test_retest = get(&value["testRetest"]);
    let resolution = &value["resolution"];
    let field = |key: &str| get(&resolution[key]);
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    // The question and the study.
    plain.push(join(vec![
        m("plainGageAsk", &[("measurement", measurement)]),
        m("plainGageDesign", &[("operators", count(operators)), ("parts", count(parts)), ("trials", count(trials))]),
    ]));
    // The answer: the parts' share of the scatter and its class.
    match actual {
        Some(item) => {
            let class = item["class"].as_u64().unwrap_or(4).clamp(1, 4);
            plain.push(join(vec![
                m("plainEmpShare", &[("pct", pct(get(&item["value"])))]),
                m(
                    ["plainEmpClass1", "plainEmpClass2", "plainEmpClass3", "plainEmpClass4"][class as usize - 1],
                    &[("att", pct(get(&item["attenuation"])))],
                ),
            ]));
        }
        None => plain.push(p("plainEmpNoVariation")),
    }
    // The operators.
    let mut said = Vec::new();
    let mut sides = Vec::new();
    if !flags.anome_high.is_empty() {
        sides.push(m("plainEmpHigh", &[("names", names(&flags.anome_high))]));
    }
    if !flags.anome_low.is_empty() {
        sides.push(m("plainEmpLow", &[("names", names(&flags.anome_low))]));
    }
    let biased = !sides.is_empty();
    if biased {
        said.push(m("plainEmpBias", &[("said", list(sides))]));
        if let Some(item) = no_bias.filter(|_| actual.is_some_and(|a| a["kind"] != "noBias")) {
            said.push(m("plainEmpBiasCost", &[("pct", pct(get(&item["value"])))]));
        }
    } else {
        said.push(p("plainEmpAlike"));
    }
    if value["interaction"] == json!(true) && variance(value, "interaction") > 0.0 {
        said.push(p("plainGageInteraction"));
    }
    if !flags.anomr_high.is_empty() {
        said.push(m("plainEmpLessSteady", &[("names", names(&flags.anomr_high))]));
    }
    if !flags.anomr_low.is_empty() {
        said.push(m("plainEmpSteadier", &[("names", names(&flags.anomr_low))]));
    }
    if !flags.wide.is_empty() {
        let items: Vec<Value> = flags
            .wide
            .iter()
            .map(|(operator, part)| m("plainEmpOnPart", &[("operator", json!(operator)), ("part", json!(part))]))
            .collect();
        said.push(m("plainEmpWide", &[("names", list(items))]));
    }
    plain.push(join(said));
    // How finely the readings are worth recording.
    let increment = field("increment");
    plain.push(if test_retest.is_nan() || test_retest <= 0.0 {
        p("plainGageNoError")
    } else if increment < field("lower") {
        m("plainEmpTooFine", &[("inc", sig(increment)), ("smallest", sig(field("smallest")))])
    } else if increment < field("smallest") {
        m("plainEmpFine", &[("inc", sig(increment)), ("smallest", sig(field("smallest")))])
    } else if increment > field("largest") {
        m("plainEmpCoarse", &[("inc", sig(increment)), ("largest", sig(field("largest")))])
    } else {
        m("plainEmpRight", &[("inc", sig(increment))])
    });
    plain.push(p("plainGageSample"));
    let good = actual.is_some_and(|item| item["class"].as_u64().is_some_and(|class| class <= 2));
    plain.push(if good && !biased && flags.anomr_high.is_empty() {
        p("plainEmpNextGood")
    } else if biased && let Some(item) = no_bias {
        m("plainEmpNextOperators", &[("pct", pct(get(&item["value"])))])
    } else if !flags.anomr_high.is_empty() {
        p("plainEmpNextSteady")
    } else {
        p("plainGageNextRepeat")
    });
    // The details: the components, the statistics, the resolution and the charts with their numbers.
    let design = [("operators", count(operators)), ("parts", count(parts)), ("trials", count(trials))];
    let df = get(&value["df"]);
    let mut values = design.to_vec();
    values.extend([("se", sig(test_retest)), ("vo", sig(variance(value, "operator"))), ("vp", sig(variance(value, "part")))]);
    if meta["method"] == "xbarR" {
        values.extend([("g", count(operators * parts)), ("df", num("fixed2", df))]);
        details.push(m("detailsEmpXbarR", &values));
    } else {
        let p_inter = value["anova"][2]["P"].as_f64();
        values.extend([
            ("p", p_detail(p_inter, 1.0 - alpha)),
            ("alpha", num("number", alpha)),
            ("ve", sig(variance(value, "testRetest"))),
            ("df", num("number", df)),
        ]);
        if value["interaction"] == json!(true) {
            values.push(("vpo", sig(variance(value, "interaction"))));
            details.push(m("detailsEmpAnovaKept", &values));
        } else {
            details.push(m("detailsEmpAnovaRemoved", &values));
        }
    }
    let mut stats = vec![m("detailsEmpProbable", &[("se", sig(test_retest)), ("pe", sig(get(&value["probableError"])))])];
    for item in &intraclass {
        let key = match item["kind"].as_str().unwrap_or_default() {
            "noBias" => "detailsEmpIccNoBias",
            "withBias" => "detailsEmpIccWithBias",
            _ => "detailsEmpIccWithInteraction",
        };
        stats.push(m(
            key,
            &[
                ("icc", sig(get(&item["value"]))),
                ("pct", pct(get(&item["value"]))),
                ("class", count(item["class"].as_u64().unwrap_or(4) as usize)),
                ("att", pct(get(&item["attenuation"]))),
            ],
        ));
    }
    if let Some(impact) = value["biasImpact"].as_f64() {
        stats.push(m("detailsEmpBiasImpact", &[("impact", sig(impact))]));
    }
    if let Some(impact) = value["interactionImpact"].as_f64() {
        stats.push(m("detailsEmpInteractionImpact", &[("impact", sig(impact))]));
    }
    stats.push(p("detailsEmpClasses"));
    details.push(join(stats));
    details.push(m(
        if resolution["given"] == json!(true) { "detailsEmpResolutionGiven" } else { "detailsEmpResolutionData" },
        &[
            ("lower", sig(field("lower"))),
            ("smallest", sig(field("smallest"))),
            ("largest", sig(field("largest"))),
            ("inc", sig(increment)),
            ("rec", sig(field("recommended"))),
        ],
    ));
    let charts = &value["charts"];
    let chart = |key: &str| sig(get(&charts[key]));
    let mut graphs = vec![m(
        if charts["spread"] == "range" { "detailsEmpChartsRange" } else { "detailsEmpChartsStdev" },
        &[
            ("trials", count(trials)),
            ("center", chart("spreadCenter")),
            ("lo", chart("spreadLower")),
            ("hi", chart("spreadUpper")),
            ("mlo", chart("meanLower")),
            ("mhi", chart("meanUpper")),
        ],
    )];
    graphs.push(m(
        "detailsEmpAnome",
        &[
            ("lo", chart("anomeLower")),
            ("hi", chart("anomeUpper")),
            ("h", chart("anomeH")),
            ("k", count(operators)),
            ("df", num(if meta["method"] == "xbarR" { "fixed2" } else { "number" }, df)),
            ("alpha", num("number", decision)),
        ],
    ));
    graphs.push(m(
        if charts["spread"] == "range" { "detailsEmpAnomrRange" } else { "detailsEmpAnomrStdev" },
        &[
            ("rdf", num(if charts["spread"] == "range" { "fixed2" } else { "number" }, get(&charts["anomrDf"]))),
            ("lo", chart("anomrLower")),
            ("hi", chart("anomrUpper")),
            ("center", chart("anomrCenter")),
        ],
    ));
    details.push(join(graphs));
    details.push(p("detailsEmpReference"));
    (plain, details)
}
