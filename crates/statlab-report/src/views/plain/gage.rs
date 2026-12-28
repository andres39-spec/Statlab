//! In plain words and The details for the measurement systems studies (P3): the crossed gage R&R
//! study, by ANOVA or by Xbar and R, and the nested one. The reader writes them into the saved result. The words of the
//! result's tables, charts and glossary are here too.

use serde_json::{Value, json};
use statlab_core::constants::range_constants;

use super::{join, m, num, p, p_detail};

words! {
    // The tables, readings, charts and glossary.
    gageBy: "{a} × {b}", "{a} × {b}";
    gageByName: "By {name}", "Por {name}";
    gageWithin: "{a} ({b})", "{a} ({b})";
    gageAnovaNested: "Nested ANOVA table", "Tabla de ANOVA anidado";
    gageNestedNote: "Each operator measured parts of their own, so the parts are nested within operators: operators are tested over the parts' mean square, and there is no interaction. Each part's repeated readings are of separate pieces assumed alike, so any real difference between them counts as repeatability.", "Cada operador midió piezas propias, así que las piezas están anidadas dentro de los operadores: los operadores se prueban sobre el cuadrado medio de las piezas y no hay interacción. Las lecturas repetidas de cada pieza son de especímenes distintos que se suponen iguales, así que cualquier diferencia real entre ellos cuenta como repetibilidad.";
    gageRepeatability: "Repeatability", "Repetibilidad";
    gageReproducibility: "Reproducibility", "Reproducibilidad";
    gageTotalRR: "Total gage R&R", "R&R total del sistema de medición";
    gageTotal: "Total variation", "Variación total";
    gageAnovaOne: "One-way ANOVA table", "Tabla de ANOVA de un factor";
    gageAnovaWith: "Two-way ANOVA table with interaction", "Tabla de ANOVA de dos factores con interacción";
    gageAnovaWithout: "Two-way ANOVA table without interaction", "Tabla de ANOVA de dos factores sin interacción";
    gageComponents: "Variance components", "Componentes de varianza";
    gageVarComp: "VarComp", "CompVar";
    gageContribution: "%Contribution", "%Contribución";
    gageEvaluation: "Gage evaluation", "Evaluación del sistema de medición";
    gageStdDev: "StdDev (SD)", "DesvEst (DE)";
    gageStudyVar: "Study var ({k} × SD)", "Var. del estudio ({k} × DE)";
    gageStudyPercent: "%Study Var", "%Var. del estudio";
    gageTolerancePercent: "%Tolerance", "%Tolerancia";
    gageNdcTerm: "Number of distinct categories", "Número de categorías distintas";
    gageInteractionKept: "The interaction's p-value, {p}, is below α = {alpha}, so the variance components keep it.", "El valor p de la interacción, {p}, es menor que α = {alpha}, así que los componentes de varianza la conservan.";
    gageInteractionRemoved: "The interaction's p-value, {p}, is at least α = {alpha}, so it is removed: its sum of squares joins repeatability's in the table without interaction.", "El valor p de la interacción, {p}, es al menos α = {alpha}, así que se quita: su suma de cuadrados se une a la de la repetibilidad en la tabla sin interacción.";
    gageInteractionNoTest: "Every operator's repeated readings of each part are identical, so the interaction has no test and the variance components keep it.", "Las lecturas repetidas de cada operador en cada pieza son idénticas, así que la interacción no tiene prueba y los componentes de varianza la conservan.";
    gageNdc: "Number of distinct categories = {ndc}.", "Número de categorías distintas = {ndc}.";
    gageNoGageError: "Every repeated reading is identical, so the gage shows no error and the number of distinct categories has no value; check that the gage reads enough decimals.", "Cada lectura repetida es idéntica, así que el sistema de medición no muestra error y el número de categorías distintas no tiene valor; revisa que el instrumento lea suficientes decimales.";
    gageOneLimit: "With one specification limit, %Tolerance compares half the study variation with the distance from the overall mean, {mean}, to the limit.", "Con un solo límite de especificación, el %Tolerancia compara la mitad de la variación del estudio con la distancia de la media general, {mean}, al límite.";
    gageHistoricalUsed: "The historical standard deviation, {h}, sets the total variation; part-to-part is what it leaves beyond the gage.", "La desviación estándar histórica, {h}, fija la variación total; la variación de pieza a pieza es lo que deja más allá del sistema de medición.";
    gageHistoricalSmall: "The historical standard deviation, {h}, is smaller than the gage's own, so the study's parts set the total variation instead.", "La desviación estándar histórica, {h}, es menor que la del propio sistema de medición, así que las piezas del estudio fijan la variación total.";
    gageGuidelines: "A common guideline (AIAG): a total gage R&R under 10% of the study variation or the tolerance is acceptable, from 10% to 30% may be acceptable depending on the application, and over 30% is not; 5 or more distinct categories.", "Una guía común (AIAG): un R&R total menor que el 10% de la variación del estudio o de la tolerancia es aceptable, del 10% al 30% puede serlo según la aplicación, y más del 30% no lo es; 5 o más categorías distintas.";
    gageXbarRNote: "The Xbar and R method estimates repeatability from the average range and reproducibility from the range of the operators' averages; it gives no interaction.", "El método de Xbarra y R estima la repetibilidad a partir del rango promedio y la reproducibilidad a partir del rango de los promedios de los operadores; no da interacción.";
    gageComponentsTitle: "Components of variation", "Componentes de variación";
    gagePercent: "Percent", "Porcentaje";
    gageBarGage: "Gage R&R", "R&R";
    gageBarRepeat: "Repeat", "Repet.";
    gageBarReprod: "Reprod", "Reprod.";
    gageBarPart: "Part-to-part", "Pieza a pieza";
    gageRChartTitle: "R chart by operator", "Gráfica R por operador";
    gageXChartTitle: "Xbar chart by operator", "Gráfica Xbarra por operador";
    gagePartAxis: "Part", "Pieza";
    gageOperatorPartAxis: "Operator · part", "Operador · pieza";
    gageRange: "Range", "Rango";
    gageMeanOf: "Mean of {name}", "Media de {name}";
    gageMeansTitle: "Means of {name}", "Medias de {name}";
    gageUcl: "UCL", "LCS";
    gageLcl: "LCL", "LCI";
    gageRBar: "R̄", "R̄";
    gageXBar: "X̄", "X̄";
    gageRKey: "Each point is the range of one operator's repeated readings of one part. A point above the upper limit is a part the operator could not read consistently.", "Cada punto es el rango de las lecturas repetidas de un operador en una pieza. Un punto sobre el límite superior es una pieza que el operador no pudo leer de forma consistente.";
    gageXKey: "Each point is one operator's average for one part. The limits come from repeatability alone, so most points should fall outside them: the parts differ by more than the gage's own scatter.", "Cada punto es el promedio de un operador en una pieza. Los límites salen solo de la repetibilidad, así que la mayoría de los puntos debe quedar fuera de ellos: las piezas difieren más que la dispersión propia del sistema de medición.";
    glossaryGageRepeatability: "the variation when the same operator measures the same part again with the same gage: the gage's own scatter.", "la variación cuando el mismo operador mide la misma pieza otra vez con el mismo instrumento: la dispersión propia del instrumento.";
    glossaryGageReproducibility: "the variation from different operators measuring the same parts: the gaps between their averages, and their interaction with the parts.", "la variación de que distintos operadores midan las mismas piezas: las diferencias entre sus promedios y su interacción con las piezas.";
    glossaryGageRepeatabilityNested: "the variation between the repeated readings of one part by one operator; in a nested study they are of separate pieces assumed alike, so it holds any real difference between them too.", "la variación entre las lecturas repetidas de una pieza por un operador; en un estudio anidado son de especímenes distintos que se suponen iguales, así que también incluye cualquier diferencia real entre ellos.";
    glossaryGageReproducibilityNested: "the variation from different operators: the gaps between their averages, each over parts of their own.", "la variación de que distintos operadores midan: las diferencias entre sus promedios, cada uno sobre piezas propias.";
    glossaryGageStudy: "each source's standard deviation as a percentage of the total's; the percentages do not add to 100.", "la desviación estándar de cada fuente como porcentaje de la total; los porcentajes no suman 100.";
    glossaryGageTolerance: "each source's study variation as a percentage of the tolerance (USL − LSL).", "la variación del estudio de cada fuente como porcentaje de la tolerancia (LSE − LIE).";
    glossaryGageNdc: "how many groups of parts the measurement system can tell apart, ⌊1.41 × σ(part)/σ(gage)⌋.", "cuántos grupos de piezas puede distinguir el sistema de medición, ⌊1.41 × σ(pieza)/σ(sistema)⌋.";

    // In plain words.
    plainGageAsk: "You asked whether your way of measuring {measurement} is good enough: whether the differences in the readings come from real differences between the parts or from the measuring itself.", "Preguntaste si tu forma de medir {measurement} es suficientemente buena: si las diferencias entre las lecturas vienen de diferencias reales entre las piezas o de la medición misma.";
    plainGageDesign: "In the study, {operators} operators each measured the same {parts} parts {trials} times.", "En el estudio, {operators} operadores midieron cada uno las mismas {parts} piezas {trials} veces.";
    plainGageDesignNested: "A test like this can be done only once on each piece, so in the study {operators} operators each tested {parts} parts of their own, {trials} pieces of each, taken side by side and assumed to be alike.", "Una prueba así solo puede hacerse una vez en cada espécimen, así que en el estudio {operators} operadores probaron cada uno {parts} piezas propias, {trials} especímenes de cada una, tomados lado a lado y que se suponen iguales.";
    plainGageDesignOne: "In the study, each of {parts} parts was measured {trials} times.", "En el estudio, cada una de {parts} piezas se midió {trials} veces.";
    plainGageStudy: "The measuring system's own scatter is {pct}% as wide as the whole scatter of the readings.", "La dispersión propia del sistema de medición mide el {pct}% de la dispersión completa de las lecturas.";
    plainGageStudyHistory: "The measuring system's own scatter is {pct}% as wide as the process's usual spread from its history, {h}.", "La dispersión propia del sistema de medición mide el {pct}% de la dispersión usual del proceso según su historial, {h}.";
    plainGageGood: "That is under 10%, the usual mark of a measuring system good enough to trust.", "Eso es menos del 10%, la marca usual de un sistema de medición en el que se puede confiar.";
    plainGageMaybe: "That is between 10% and 30%: it may be good enough, depending on how much the measurement matters and what a better one would cost.", "Eso está entre el 10% y el 30%: puede ser suficiente, según cuánto importe la medición y cuánto costaría una mejor.";
    plainGageBad: "That is over 30%: the measuring blurs real differences between the parts, so it is not good enough yet.", "Eso es más del 30%: la medición borra diferencias reales entre las piezas, así que todavía no es suficiente.";
    plainGageTolerance: "Against your tolerance, the room of {width} between your specification limits, the measuring system's spread ({k} times its typical scatter) takes up {pct}%.", "Frente a tu tolerancia, el espacio de {width} entre tus límites de especificación, la dispersión del sistema de medición ({k} veces su dispersión típica) ocupa el {pct}%.";
    plainGageToleranceOne: "Against your specification limit, half the measuring system's spread ({k} times its typical scatter) takes up {pct}% of the room between the average reading, {mean}, and the limit.", "Frente a tu límite de especificación, la mitad de la dispersión del sistema de medición ({k} veces su dispersión típica) ocupa el {pct}% del espacio entre la lectura promedio, {mean}, y el límite.";
    plainGageSources: "Of the measuring system's scatter, repeatability, the scatter when the same person measures the same part again, has a typical size of {repeat}; reproducibility, the extra scatter because different people measure differently, has a typical size of {reprod}.", "De la dispersión del sistema de medición, la repetibilidad, la dispersión cuando la misma persona mide la misma pieza otra vez, tiene un tamaño típico de {repeat}; la reproducibilidad, la dispersión extra porque distintas personas miden de forma distinta, tiene un tamaño típico de {reprod}.";
    plainGageSourcesNested: "Of the measuring system's scatter, repeatability, the scatter between pieces of the same part tested by the same person, has a typical size of {repeat}; reproducibility, the extra scatter because different people get different results, has a typical size of {reprod}.", "De la dispersión del sistema de medición, la repetibilidad, la dispersión entre especímenes de la misma pieza probados por la misma persona, tiene un tamaño típico de {repeat}; la reproducibilidad, la dispersión extra porque distintas personas obtienen resultados distintos, tiene un tamaño típico de {reprod}.";
    plainGageMostlyRepeatNested: "Most of it is the pieces of one part giving different results, and some of that may be real differences between the pieces rather than the test.", "La mayor parte es que los especímenes de una pieza dan resultados distintos, y parte de eso puede ser diferencia real entre los especímenes y no la prueba.";
    plainGageMostlyReprodNested: "Most of it is the operators' averages differing; since each operator tested different parts, some of that may be the parts themselves.", "La mayor parte es que los promedios de los operadores difieren; como cada operador probó piezas distintas, parte de eso pueden ser las piezas mismas.";
    plainGageMostlyRepeat: "Most of it is the gage giving different readings on the same part.", "La mayor parte es el instrumento dando lecturas distintas en la misma pieza.";
    plainGageMostlyReprod: "Most of it is the operators getting different readings from the same parts.", "La mayor parte es que los operadores obtienen lecturas distintas de las mismas piezas.";
    plainGageInteraction: "The operators also differ part by part: how far apart they are depends on the part, so one of them may read some parts differently.", "Los operadores también difieren pieza por pieza: qué tan separados están depende de la pieza, así que alguno puede leer ciertas piezas de otra manera.";
    plainGageOneOperator: "All of that scatter comes from measuring the same part again, with a typical size of {repeat}; with one operator, differences between people can't show.", "Toda esa dispersión viene de medir la misma pieza otra vez, con un tamaño típico de {repeat}; con un solo operador, las diferencias entre personas no pueden verse.";
    plainGageNdc: "In practice, the system sorts these parts into about {ndc} groups it can reliably tell apart; 5 or more is the usual mark.", "En la práctica, el sistema separa estas piezas en unos {ndc} grupos que puede distinguir con seguridad; 5 o más es la marca usual.";
    plainGageNdcFew: "In practice, the system sorts these parts into only about {ndc} groups it can reliably tell apart, fewer than the usual 5, so it can't sort parts finely.", "En la práctica, el sistema separa estas piezas en solo unos {ndc} grupos que puede distinguir con seguridad, menos que los 5 usuales, así que no puede clasificar piezas con finura.";
    plainGageNdcProcess: "In practice, the system sorts parts from your whole process into about {ndc} groups it can reliably tell apart; 5 or more is the usual mark.", "En la práctica, el sistema separa las piezas de todo tu proceso en unos {ndc} grupos que puede distinguir con seguridad; 5 o más es la marca usual.";
    plainGageNdcProcessFew: "In practice, the system sorts parts from your whole process into only about {ndc} groups it can reliably tell apart, fewer than the usual 5, so it can't sort parts finely.", "En la práctica, el sistema separa las piezas de todo tu proceso en solo unos {ndc} grupos que puede distinguir con seguridad, menos que los 5 usuales, así que no puede clasificar piezas con finura.";
    plainGageNdcOne: "In practice, the system can't reliably tell parts apart at all.", "En la práctica, el sistema no puede distinguir piezas con seguridad.";
    plainGageNoError: "Every repeated reading came out exactly the same, so the measuring adds no scatter here; check that the gage shows enough decimals to see real differences.", "Cada lectura repetida salió exactamente igual, así que la medición no agrega dispersión aquí; revisa que el instrumento muestre suficientes decimales para ver diferencias reales.";
    plainGageSample: "These percentages lean on the parts covering the range the process really makes: parts picked too much alike make the measuring look worse than it is, and parts picked too far apart make it look better.", "Estos porcentajes dependen de que las piezas cubran el rango que el proceso realmente produce: piezas demasiado parecidas hacen ver peor la medición de lo que es, y piezas demasiado distintas la hacen ver mejor.";
    plainGageHistory: "You gave the process's usual spread from its history, so the comparison is against that rather than against these parts.", "Diste la dispersión usual del proceso según su historial, así que la comparación es contra eso y no contra estas piezas.";
    plainGageNextGood: "Next: the measuring system can be trusted for this, so use it to study the process itself.", "Siguiente paso: se puede confiar en el sistema de medición para esto, así que úsalo para estudiar el proceso mismo.";
    plainGageNextMaybe: "Next: it may serve, but before you trust it for decisions close to the limits, weigh the cost of a better measurement; the biggest part of its scatter, above, is where to start.", "Siguiente paso: puede servir, pero antes de confiar en él para decisiones cerca de los límites, compara el costo de una medición mejor; la parte más grande de su dispersión, arriba, es por dónde empezar.";
    plainGageNextRepeat: "Next: work on the gage itself (its fixture, wear, cleanliness, or how many decimals it shows), then run the study again.", "Siguiente paso: trabaja en el instrumento mismo (su sujeción, desgaste, limpieza o cuántos decimales muestra) y luego repite el estudio.";
    plainGageNextRepeatNested: "Next: check the test itself on a uniform reference material, and take each part's pieces closer together, then run the study again.", "Siguiente paso: revisa la prueba misma con un material de referencia uniforme y toma los especímenes de cada pieza más juntos; luego repite el estudio.";
    plainGageNextReprod: "Next: work on how people measure (one written method, training, or a fixture that leaves less to the person), then run the study again.", "Siguiente paso: trabaja en cómo mide la gente (un método escrito, capacitación o una sujeción que deje menos a la persona) y luego repite el estudio.";

    // The details.
    detailsGageAnovaOne: "Gage R&R by ANOVA with one operator: {parts} parts × {trials} trials. The one-way ANOVA gives σ²(repeatability) = MS(error) = {mse} and σ²(part) = (MS(part) − MS(error))/n = {vp}, a negative estimate set to 0.", "R&R por ANOVA con un operador: {parts} piezas × {trials} ensayos. El ANOVA de un factor da σ²(repetibilidad) = MC(error) = {mse} y σ²(pieza) = (MC(pieza) − MC(error))/n = {vp}, con una estimación negativa puesta en 0.";
    detailsGageAnovaKept: "Crossed gage R&R by ANOVA: {operators} operators × {parts} parts × {trials} trials. The two-way ANOVA tests parts and operators over MS(part × operator) and the interaction over MS(repeatability); its p = {p} keeps it at α = {alpha}. σ²(repeatability) = MS(error) = {mse}; σ²(operator) = (MS(operator) − MS(part × operator))/(a·n) = {vo}; σ²(part × operator) = (MS(part × operator) − MS(error))/n = {vpo}; σ²(part) = (MS(part) − MS(part × operator))/(b·n) = {vp}; negative estimates are set to 0.", "R&R cruzado por ANOVA: {operators} operadores × {parts} piezas × {trials} ensayos. El ANOVA de dos factores prueba piezas y operadores sobre MC(pieza × operador) y la interacción sobre MC(repetibilidad); su p = {p} la conserva con α = {alpha}. σ²(repetibilidad) = MC(error) = {mse}; σ²(operador) = (MC(operador) − MC(pieza × operador))/(a·n) = {vo}; σ²(pieza × operador) = (MC(pieza × operador) − MC(error))/n = {vpo}; σ²(pieza) = (MC(pieza) − MC(pieza × operador))/(b·n) = {vp}; las estimaciones negativas se ponen en 0.";
    detailsGageAnovaRemoved: "Crossed gage R&R by ANOVA: {operators} operators × {parts} parts × {trials} trials. The interaction's p = {p} is at least α = {alpha}, so the reduced model pools it with the error: MS(error) = {mse}. σ²(repeatability) = {mse}; σ²(operator) = (MS(operator) − MS(error))/(a·n) = {vo}; σ²(part) = (MS(part) − MS(error))/(b·n) = {vp}; negative estimates are set to 0.", "R&R cruzado por ANOVA: {operators} operadores × {parts} piezas × {trials} ensayos. El p de la interacción, {p}, es al menos α = {alpha}, así que el modelo reducido la combina con el error: MC(error) = {mse}. σ²(repetibilidad) = {mse}; σ²(operador) = (MC(operador) − MC(error))/(a·n) = {vo}; σ²(pieza) = (MC(pieza) − MC(error))/(b·n) = {vp}; las estimaciones negativas se ponen en 0.";
    detailsGageNested: "Nested gage R&R by ANOVA: {operators} operators × {parts} parts each × {trials} trials, each part measured by one operator only. The nested ANOVA tests operators over MS(part(operator)) and parts within operators over MS(repeatability). σ²(repeatability) = MS(error) = {mse}; σ²(reproducibility) = (MS(operator) − MS(part(operator)))/(p·n) = {vo}; σ²(part) = (MS(part(operator)) − MS(error))/n = {vp}; negative estimates are set to 0. No part is measured by two operators, so there is no interaction, and the repeats being separate pieces, any real difference between them counts as repeatability.", "R&R anidado por ANOVA: {operators} operadores × {parts} piezas cada uno × {trials} ensayos, cada pieza medida por un solo operador. El ANOVA anidado prueba los operadores sobre MC(pieza(operador)) y las piezas dentro de los operadores sobre MC(repetibilidad). σ²(repetibilidad) = MC(error) = {mse}; σ²(reproducibilidad) = (MC(operador) − MC(pieza(operador)))/(p·n) = {vo}; σ²(pieza) = (MC(pieza(operador)) − MC(error))/n = {vp}; las estimaciones negativas se ponen en 0. Ninguna pieza la miden dos operadores, así que no hay interacción, y como las repeticiones son especímenes distintos, cualquier diferencia real entre ellos cuenta como repetibilidad.";
    detailsGageXbarR: "Crossed gage R&R by Xbar and R: {operators} operators × {parts} parts × {trials} trials. σ(repeatability) = R̄/d₂*(ab, n) = {rbar}/{d2r} = {sr}; σ(reproducibility) = √((x̄diff/d₂*(1, b))² − σ²(repeatability)/(a·n)), with x̄diff = {xdiff} and d₂*(1, b) = {d2o}, = {so}; σ(part) = Rp/d₂*(1, a) = {rp}/{d2p} = {sp}. d₂*(g, m) is Duncan's constant for the average of g ranges of m values, √(d₂² + d₃²/g) by Patnaik's approximation up to g = 20 and d₂ beyond.", "R&R cruzado por Xbarra y R: {operators} operadores × {parts} piezas × {trials} ensayos. σ(repetibilidad) = R̄/d₂*(ab, n) = {rbar}/{d2r} = {sr}; σ(reproducibilidad) = √((x̄dif/d₂*(1, b))² − σ²(repetibilidad)/(a·n)), con x̄dif = {xdiff} y d₂*(1, b) = {d2o}, = {so}; σ(pieza) = Rp/d₂*(1, a) = {rp}/{d2p} = {sp}. d₂*(g, m) es la constante de Duncan para el promedio de g rangos de m valores, √(d₂² + d₃²/g) por la aproximación de Patnaik hasta g = 20 y d₂ después.";
    detailsGageStudy: "σ(gage) = √(σ²(repeatability) + σ²(reproducibility)) = {sg} and σ(total) = {st}; study variation = {k}σ; %Study Var = 100·σ(gage)/σ(total) = {pct}%, and %Contribution = 100·σ²(gage)/σ²(total) = {contrib}%.", "σ(sistema) = √(σ²(repetibilidad) + σ²(reproducibilidad)) = {sg} y σ(total) = {st}; variación del estudio = {k}σ; %Var. del estudio = 100·σ(sistema)/σ(total) = {pct}%, y %Contribución = 100·σ²(sistema)/σ²(total) = {contrib}%.";
    detailsGageTolerance: "%Tolerance = 100·{k}σ(gage)/(USL − LSL) = 100·{study}/{width} = {pct}%.", "%Tolerancia = 100·{k}σ(sistema)/(LSE − LIE) = 100·{study}/{width} = {pct}%.";
    detailsGageToleranceOne: "With one limit, %Tolerance = 100·({k}σ(gage)/2)/|limit − x̄|, with x̄ = {mean}: {pct}%.", "Con un solo límite, %Tolerancia = 100·({k}σ(sistema)/2)/|límite − x̄|, con x̄ = {mean}: {pct}%.";
    detailsGageHistorical: "The historical σ = {h} sets σ(total), so %Study Var is against the process's own variation, and σ(part) = √(σ²(total) − σ²(gage)) = {sp}.", "La σ histórica = {h} fija σ(total), así que el %Var. del estudio es frente a la variación propia del proceso, y σ(pieza) = √(σ²(total) − σ²(sistema)) = {sp}.";
    detailsGageHistoricalSmall: "The historical σ = {h} is below σ(gage) = {sg}, so the study's own total is kept.", "La σ histórica = {h} es menor que σ(sistema) = {sg}, así que se conserva el total del propio estudio.";
    detailsGageNdc: "Number of distinct categories = ⌊1.41·σ(part)/σ(gage)⌋ = ⌊1.41·{sp}/{sg}⌋ = {ndc}, at least 1 (AIAG asks for 5 or more).", "Número de categorías distintas = ⌊1.41·σ(pieza)/σ(sistema)⌋ = ⌊1.41·{sp}/{sg}⌋ = {ndc}, al menos 1 (AIAG pide 5 o más).";
    detailsGageCharts: "The R chart by operator has its center at R̄ = {rbar} and its limits at D₃R̄ and D₄R̄; the Xbar chart its center at x̄ = {mean} and its limits at x̄ ± A₂R̄ ({lower} and {upper}).", "La gráfica R por operador tiene su centro en R̄ = {rbar} y sus límites en D₃R̄ y D₄R̄; la gráfica Xbarra su centro en x̄ = {mean} y sus límites en x̄ ± A₂R̄ ({lower} y {upper}).";
    detailsGageReferenceNested: "AIAG's Measurement Systems Analysis (4th ed., 2010) reads a gage R&R under 10% of the study variation or the tolerance as acceptable, 10% to 30% as possibly acceptable and over 30% as not; the nested ANOVA and its variance components follow Montgomery (Design and Analysis of Experiments, the two-stage nested design) and Burdick, Borror and Montgomery (Design and Analysis of Gauge R&R Studies, 2005).", "El manual Measurement Systems Analysis de AIAG (4.ª ed., 2010) considera aceptable un R&R menor que el 10% de la variación del estudio o de la tolerancia, posiblemente aceptable del 10% al 30% e inaceptable por encima del 30%; el ANOVA anidado y sus componentes de varianza siguen a Montgomery (Design and Analysis of Experiments, el diseño anidado de dos etapas) y a Burdick, Borror y Montgomery (Design and Analysis of Gauge R&R Studies, 2005).";
    detailsGageReference: "AIAG's Measurement Systems Analysis (4th ed., 2010) reads a gage R&R under 10% of the study variation or the tolerance as acceptable, 10% to 30% as possibly acceptable and over 30% as not; the ANOVA method follows Montgomery and Runger (Quality Engineering, 1993) and Burdick, Borror and Montgomery (Design and Analysis of Gauge R&R Studies, 2005), the Xbar and R method AIAG's manual with Duncan's d₂*.", "El manual Measurement Systems Analysis de AIAG (4.ª ed., 2010) considera aceptable un R&R menor que el 10% de la variación del estudio o de la tolerancia, posiblemente aceptable del 10% al 30% e inaceptable por encima del 30%; el método ANOVA sigue a Montgomery y Runger (Quality Engineering, 1993) y a Burdick, Borror y Montgomery (Design and Analysis of Gauge R&R Studies, 2005), el de Xbarra y R el manual de AIAG con el d₂* de Duncan.";
}

/// Duncan's d2* (`gage.rs` in the engine): the mean of the average of g ranges of m values over σ.
fn d2_star(g: usize, size: usize) -> f64 {
    let (d2, d3) = range_constants(size as u32);
    if g > 20 { d2 } else { (d2 * d2 + d3 * d3 / g as f64).sqrt() }
}

/// A component's row by its source.
fn component<'a>(value: &'a Value, source: &str) -> Option<&'a Value> {
    value["components"].as_array()?.iter().find(|row| row["source"] == source)
}

pub(super) fn field(value: &Value, source: &str, key: &str) -> f64 {
    component(value, source).and_then(|row| row[key].as_f64()).unwrap_or(f64::NAN)
}

/// The guideline's verdict on a percentage.
fn verdict(pct: f64) -> Value {
    p(if pct < 10.0 {
        "plainGageGood"
    } else if pct <= 30.0 {
        "plainGageMaybe"
    } else {
        "plainGageBad"
    })
}

/// The spread of a list of numbers, largest less smallest.
fn range_of(values: &Value) -> f64 {
    let numbers: Vec<f64> = values.as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
    let most = numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let least = numbers.iter().copied().fold(f64::INFINITY, f64::min);
    most - least
}

/// The study's answer: the measuring system's share of the readings' spread and of the tolerance.
pub(super) fn study_answer(meta: &Value, value: &Value) -> Value {
    let k = meta["multiplier"].as_f64().unwrap_or(6.0);
    let mean = value["mean"].as_f64().unwrap_or(f64::NAN);
    let (study, tolerance) = (field(value, "gage", "studyPercent"), field(value, "gage", "tolerancePercent"));
    let history = meta["historical"].as_f64().filter(|_| value["historicalUsed"] == json!(true));
    let said = match history {
        Some(h) => m("plainGageStudyHistory", &[("pct", num("fixed2", study)), ("h", num("sig6", h))]),
        None => m("plainGageStudy", &[("pct", num("fixed2", study))]),
    };
    let mut answer = vec![said, verdict(study)];
    let one_limit = meta["lower"].is_null() != meta["upper"].is_null();
    if tolerance.is_finite() {
        if one_limit {
            answer.push(m(
                "plainGageToleranceOne",
                &[("k", num("number", k)), ("pct", num("fixed2", tolerance)), ("mean", num("stat", mean))],
            ));
        } else {
            let width = match (meta["lower"].as_f64(), meta["upper"].as_f64()) {
                (Some(lower), Some(upper)) => upper - lower,
                _ => meta["tolerance"].as_f64().unwrap_or(f64::NAN),
            };
            answer.push(m(
                "plainGageTolerance",
                &[("width", num("sig6", width)), ("k", num("number", k)), ("pct", num("fixed2", tolerance))],
            ));
        }
        answer.push(verdict(tolerance));
    }
    join(answer)
}

/// How many groups of parts the measuring system tells apart.
pub(super) fn groups_told(value: &Value) -> Value {
    match value["ndc"].as_u64() {
        None => p("plainGageNoError"),
        Some(1) => p("plainGageNdcOne"),
        Some(ndc) => {
            let process = value["historicalUsed"] == json!(true);
            let key = match (process, ndc >= 5) {
                (false, true) => "plainGageNdc",
                (false, false) => "plainGageNdcFew",
                (true, true) => "plainGageNdcProcess",
                (true, false) => "plainGageNdcProcessFew",
            };
            m(key, &[("ndc", num("count", ndc as f64))])
        }
    }
}

/// The details of the evaluation: the study variation, the tolerance, the historical standard
/// deviation and the number of distinct categories, with their numbers.
pub(super) fn evaluation_details(meta: &Value, value: &Value) -> Value {
    let k = meta["multiplier"].as_f64().unwrap_or(6.0);
    let mean = value["mean"].as_f64().unwrap_or(f64::NAN);
    let (study, tolerance) = (field(value, "gage", "studyPercent"), field(value, "gage", "tolerancePercent"));
    let one_limit = meta["lower"].is_null() != meta["upper"].is_null();
    let sig = |x: f64| num("sig6", x);
    let (gage_sd, part_sd) = (field(value, "gage", "stdev"), field(value, "part", "stdev"));
    let mut summary = vec![m(
        "detailsGageStudy",
        &[
            ("sg", sig(gage_sd)),
            ("st", sig(field(value, "total", "stdev"))),
            ("k", num("number", k)),
            ("pct", num("fixed2", study)),
            ("contrib", num("fixed2", field(value, "gage", "contribution"))),
        ],
    )];
    if tolerance.is_finite() {
        if one_limit {
            summary.push(m(
                "detailsGageToleranceOne",
                &[("k", num("number", k)), ("mean", num("stat", mean)), ("pct", num("fixed2", tolerance))],
            ));
        } else {
            let width = match (meta["lower"].as_f64(), meta["upper"].as_f64()) {
                (Some(lower), Some(upper)) => upper - lower,
                _ => meta["tolerance"].as_f64().unwrap_or(f64::NAN),
            };
            summary.push(m(
                "detailsGageTolerance",
                &[
                    ("k", num("number", k)),
                    ("study", sig(field(value, "gage", "study"))),
                    ("width", sig(width)),
                    ("pct", num("fixed2", tolerance)),
                ],
            ));
        }
    }
    if let Some(h) = meta["historical"].as_f64() {
        summary.push(if value["historicalUsed"] == json!(true) {
            m("detailsGageHistorical", &[("h", sig(h)), ("sp", sig(part_sd))])
        } else {
            m("detailsGageHistoricalSmall", &[("h", sig(h)), ("sg", sig(gage_sd))])
        });
    }
    if let Some(ndc) = value["ndc"].as_u64() {
        summary.push(m("detailsGageNdc", &[("sp", sig(part_sd)), ("sg", sig(gage_sd)), ("ndc", num("count", ndc as f64))]));
    }
    join(summary)
}

/// The charts by operator, with their center lines and limits.
pub(super) fn chart_details(value: &Value) -> Value {
    let mean = value["mean"].as_f64().unwrap_or(f64::NAN);
    let sig = |x: f64| num("sig6", x);
    let charts = &value["charts"];
    m(
        "detailsGageCharts",
        &[
            ("rbar", sig(charts["rBar"].as_f64().unwrap_or(f64::NAN))),
            ("mean", num("stat", mean)),
            ("lower", num("stat", charts["xLower"].as_f64().unwrap_or(f64::NAN))),
            ("upper", num("stat", charts["xUpper"].as_f64().unwrap_or(f64::NAN))),
        ],
    )
}

/// The crossed gage R&R study.
pub fn crossed_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let nested = meta["method"] == "nested";
    let operators = meta["operators"].as_array().map_or(0, Vec::len);
    // A nested study's parts are each operator's own: count them by operator.
    let parts = meta["parts"].as_array().map_or(0, Vec::len) / if nested { operators.max(1) } else { 1 };
    let trials = meta["trials"].as_u64().unwrap_or(0) as usize;
    let alpha = meta["alpha"].as_f64().unwrap_or(0.05);
    let measurement = json!(meta["measurement"].as_str().unwrap_or_default());
    let count = |n: usize| num("count", n as f64);
    let study = field(value, "gage", "studyPercent");
    let tolerance = field(value, "gage", "tolerancePercent");
    let repeat = field(value, "repeatability", "stdev");
    let reprod = field(value, "reproducibility", "stdev");
    let (mut plain, mut details) = (Vec::new(), Vec::new());
    // The question and the study.
    let design = if nested {
        m("plainGageDesignNested", &[("operators", count(operators)), ("parts", count(parts)), ("trials", count(trials))])
    } else if operators == 0 {
        m("plainGageDesignOne", &[("parts", count(parts)), ("trials", count(trials))])
    } else {
        m("plainGageDesign", &[("operators", count(operators)), ("parts", count(parts)), ("trials", count(trials))])
    };
    plain.push(join(vec![m("plainGageAsk", &[("measurement", measurement)]), design]));
    // The answer: against the readings, the tolerance and the history.
    plain.push(study_answer(meta, value));
    // Where the scatter comes from.
    if operators == 0 {
        plain.push(m("plainGageOneOperator", &[("repeat", num("sig6", repeat))]));
    } else {
        let mut said = vec![
            m(
                if nested { "plainGageSourcesNested" } else { "plainGageSources" },
                &[("repeat", num("sig6", repeat)), ("reprod", num("sig6", reprod))],
            ),
            p(match (nested, repeat >= reprod) {
                (false, true) => "plainGageMostlyRepeat",
                (false, false) => "plainGageMostlyReprod",
                (true, true) => "plainGageMostlyRepeatNested",
                (true, false) => "plainGageMostlyReprodNested",
            }),
        ];
        if value["interaction"] == json!(true) && field(value, "interaction", "variance") > 0.0 {
            said.push(p("plainGageInteraction"));
        }
        plain.push(join(said));
    }
    // How finely it sorts parts.
    plain.push(groups_told(value));
    plain.push(p(if value["historicalUsed"] == json!(true) { "plainGageHistory" } else { "plainGageSample" }));
    let worst = if tolerance.is_finite() { study.max(tolerance) } else { study };
    let enough = value["ndc"].as_u64().is_none_or(|ndc| ndc >= 5);
    plain.push(p(if worst < 10.0 && enough {
        "plainGageNextGood"
    } else if worst <= 30.0 && enough {
        "plainGageNextMaybe"
    } else if operators > 0 && reprod > repeat {
        "plainGageNextReprod"
    } else if nested {
        "plainGageNextRepeatNested"
    } else {
        "plainGageNextRepeat"
    }));
    // The details: the method with its numbers.
    let sig = |x: f64| num("sig6", x);
    let variance = |source: &str| sig(field(value, source, "variance"));
    let ms = |table: &str, index: usize| sig(value[table][index]["MS"].as_f64().unwrap_or(f64::NAN));
    let design = [("operators", count(operators)), ("parts", count(parts)), ("trials", count(trials))];
    if nested {
        let mut values = design.to_vec();
        values.extend([("mse", ms("anova", 2)), ("vo", variance("reproducibility")), ("vp", variance("part"))]);
        details.push(m("detailsGageNested", &values));
    } else if meta["method"] == "xbarR" {
        let charts = &value["charts"];
        let rbar = charts["rBar"].as_f64().unwrap_or(f64::NAN);
        let b = operators.max(1);
        let (d2r, d2o, d2p) = (d2_star(parts * b, trials), d2_star(1, b), d2_star(1, parts));
        let mut values = design.to_vec();
        values.extend([
            ("rbar", sig(rbar)),
            ("d2r", num("fixed4", d2r)),
            ("sr", sig(repeat)),
            ("xdiff", sig(range_of(&charts["operatorMeans"]))),
            ("d2o", num("fixed4", d2o)),
            ("so", sig(reprod)),
            ("rp", sig(range_of(&charts["partMeans"]))),
            ("d2p", num("fixed4", d2p)),
            ("sp", sig(field(value, "part", "stdev"))),
        ]);
        details.push(m("detailsGageXbarR", &values));
    } else if operators == 0 {
        details.push(m(
            "detailsGageAnovaOne",
            &[("parts", count(parts)), ("trials", count(trials)), ("mse", ms("anova", 1)), ("vp", variance("part"))],
        ));
    } else {
        let p_inter = value["anova"][2]["P"].as_f64();
        let mut values = design.to_vec();
        values.extend([
            ("p", p_detail(p_inter, 1.0 - alpha)),
            ("alpha", num("number", alpha)),
            ("vo", variance("operator")),
            ("vp", variance("part")),
        ]);
        if value["interaction"] == json!(true) {
            values.extend([("mse", ms("anova", 3)), ("vpo", variance("interaction"))]);
            details.push(m("detailsGageAnovaKept", &values));
        } else {
            values.push(("mse", ms("reduced", 2)));
            details.push(m("detailsGageAnovaRemoved", &values));
        }
    }
    details.push(evaluation_details(meta, value));
    details.push(chart_details(value));
    details.push(p(if nested { "detailsGageReferenceNested" } else { "detailsGageReference" }));
    (plain, details)
}
