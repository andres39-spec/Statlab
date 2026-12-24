//! In plain words and The details for P5's dominant-cause tools: components search, variables
//! search and the concentration chart, with the words of their tables, charts and readings.

use serde_json::{Value, json};

use super::{chance, join, list, m, num, p};

words! {
    // Components search and variables search: tables, chart and readings.
    csStage1Components: "Stage 1: the best and the worst unit, as built and rebuilt", "Etapa 1: la mejor y la peor unidad, tal como se armaron y rearmaron";
    csStage1Variables: "Stage 1: every suspect at its best and at its marginal level", "Etapa 1: todos los sospechosos en su nivel mejor y en su nivel marginal";
    csRun: "Run", "Corrida";
    csSummary: "Stage 1 and the decision limits", "Etapa 1 y los límites de decisión";
    csItem: "Item", "Concepto";
    csValue: "Value", "Valor";
    csMedianBest: "Median of the best", "Mediana de la mejor";
    csMedianWorst: "Median of the worst", "Mediana de la peor";
    csRangeBest: "Range of the best", "Rango de la mejor";
    csRangeWorst: "Range of the worst", "Rango de la peor";
    csBigD: "D, the gap between the medians", "D, la diferencia entre las medianas";
    csSmallD: "d, the average range", "d, el rango promedio";
    csRatio: "D/d (at least 1.25)", "D/d (al menos 1.25)";
    csD2: "d₂* for the average of two ranges", "d₂* para el promedio de dos rangos";
    csDf: "Degrees of freedom", "Grados de libertad";
    csT: "t(0.975)", "t(0.975)";
    csSigma: "σ̂ = d/d₂*", "σ̂ = d/d₂*";
    csBestLower: "Lower decision limit of the best", "Límite de decisión inferior de la mejor";
    csBestUpper: "Upper decision limit of the best", "Límite de decisión superior de la mejor";
    csWorstLower: "Lower decision limit of the worst", "Límite de decisión inferior de la peor";
    csWorstUpper: "Upper decision limit of the worst", "Límite de decisión superior de la peor";
    csSwapsComponents: "Stages 2 and 3: the parts swapped", "Etapas 2 y 3: las piezas intercambiadas";
    csSwapsVariables: "Stages 2 and 3: the settings swapped", "Etapas 2 y 3: los ajustes intercambiados";
    csStage: "Stage", "Etapa";
    csStageSwap: "Swap", "Intercambio";
    csStageCapping: "Capping run", "Corrida de confirmación";
    csSwappedComponents: "Parts swapped", "Piezas intercambiadas";
    csSwappedVariables: "Settings swapped", "Ajustes intercambiados";
    csPlace: "Against its limits", "Frente a sus límites";
    csInside: "Inside", "Dentro";
    csToward: "Out, toward the other side", "Fuera, hacia el otro lado";
    csAway: "Out, away from the other side", "Fuera, lejos del otro lado";
    csMissing: "Missing", "Falta";
    csVerdict: "Verdict", "Veredicto";
    csDominant: "Dominant cause", "Causa dominante";
    csImportant: "Important", "Importante";
    csUnimportant: "Unimportant", "Sin importancia";
    csCleared: "Cleared with a group", "Descartado con un grupo";
    csUnresolved: "Unresolved (only in groups that moved)", "Sin resolver (solo en grupos que movieron)";
    csCappingOnly: "In the capping run only", "Solo en la corrida de confirmación";
    csUnknown: "Unknown (a result is missing)", "Desconocido (falta un resultado)";
    csConfirmed: "Confirmed", "Confirmada";
    csItems: "Each one's verdict", "Veredicto de cada uno";
    csComponent: "Part", "Pieza";
    csVariable: "Setting", "Ajuste";
    csCells: "Every result as a factorial of the important ones", "Cada resultado como un factorial de los importantes";
    csLevelBestUnit: "From the best unit", "De la mejor unidad";
    csLevelWorstUnit: "From the worst unit", "De la peor unidad";
    csLevelBest: "Best", "Mejor";
    csLevelMarginal: "Marginal", "Marginal";
    csMean: "Mean", "Media";
    csEffects: "Effects", "Efectos";
    csTerm: "Term", "Término";
    csEffect: "Effect", "Efecto";
    csSe: "SE of the effect", "EE del efecto";
    csTStat: "t", "t";
    csP: "p-value", "Valor p";
    csChartComponents: "Components search: every result against the decision limits", "Búsqueda de componentes: cada resultado frente a los límites de decisión";
    csChartVariables: "Variables search: every result against the decision limits", "Búsqueda de variables: cada resultado frente a los límites de decisión";
    csRunNumber: "Run", "Corrida";
    csResult: "Result", "Resultado";
    csBestBand: "Best's decision limits", "Límites de decisión de la mejor";
    csWorstBand: "Worst's decision limits", "Límites de decisión de la peor";
    csChartKey: "Runs 1 to {runs} are stage 1; the rest are the swaps in the order of the table. Each dot is a result; the dashed lines are each side's decision limits.", "Las corridas 1 a {runs} son la etapa 1; las demás son los intercambios en el orden de la tabla. Cada punto es un resultado; las líneas punteadas son los límites de decisión de cada lado.";
    csGlossBigD: "D", "D";
    csGlossBigDText: "the gap between the median of the best side's stage 1 readings and the worst side's.", "la diferencia entre la mediana de las lecturas de la etapa 1 del lado mejor y la del lado peor.";
    csGlossSmallD: "d", "d";
    csGlossSmallDText: "the average of the two sides' ranges in stage 1: the noise of taking a unit apart and rebuilding it, or of repeating a run.", "el promedio de los rangos de los dos lados en la etapa 1: el ruido de desarmar y rearmar una unidad, o de repetir una corrida.";
    csGlossLimits: "Decision limits", "Límites de decisión";
    csGlossLimitsText: "each side's median ± t(0.975, 2(m − 1))·d/d₂*: a swap's result outside them has moved more than rebuild noise explains.", "la mediana de cada lado ± t(0.975, 2(m − 1))·d/d₂*: el resultado de un intercambio fuera de ellos se movió más de lo que explica el ruido del rearmado.";
    csGlossDominant: "Dominant cause", "Causa dominante";
    csGlossDominantText: "a part or setting whose swap reverses the two sides completely: it carries the difference by itself.", "una pieza o ajuste cuyo intercambio invierte por completo los dos lados: lleva la diferencia por sí sola.";
    csGlossCapping: "Capping run", "Corrida de confirmación";
    csGlossCappingText: "the important parts or settings swapped together; a complete reversal confirms they carry the whole difference.", "las piezas o ajustes importantes intercambiados juntos; una inversión completa confirma que llevan toda la diferencia.";
    csReadPass: "Stage 1 passes: D/d is at least 1.25 and the two sides are apart.", "La etapa 1 pasa: D/d es al menos 1.25 y los dos lados están separados.";
    csReadFail: "Stage 1 does not pass, so the swaps' verdicts cannot be trusted.", "La etapa 1 no pasa, así que los veredictos de los intercambios no son confiables.";
    csReadOverlap: "The two decision bands overlap, so a reversal is harder to tell from noise.", "Las dos bandas de decisión se traslapan, así que una inversión es más difícil de distinguir del ruido.";
    csReadDominant: "Dominant: {list}.", "Dominante: {list}.";
    csReadImportant: "Important: {list}.", "Importante: {list}.";

    // Components search and variables search: In plain words.
    plainCsIntroComponents: "A components search asks which part of an assembly carries the difference between a good unit and a bad one: the best and the worst unit were each measured {m} times, as built and after being taken apart and put back together, and then their parts were swapped to see whether the problem follows a part.", "Una búsqueda de componentes pregunta qué pieza de un ensamble lleva la diferencia entre una unidad buena y una mala: la mejor y la peor unidad se midieron {m} veces cada una, tal como se armaron y después de desarmarlas y volver a armarlas, y luego se intercambiaron sus piezas para ver si el problema sigue a una pieza.";
    plainCsIntroVariables: "A variables search asks which of the suspected settings carries the difference between good and bad results: every setting at its best level and every setting at its marginal level were each run {m} times, and then the settings were swapped between the two sides, one or a few at a time, to see which ones move the result.", "Una búsqueda de variables pregunta cuál de los ajustes sospechosos lleva la diferencia entre resultados buenos y malos: todos los ajustes en su nivel mejor y todos en su nivel marginal se corrieron {m} veces cada uno, y luego se intercambiaron los ajustes entre los dos lados, uno o unos pocos a la vez, para ver cuáles mueven el resultado.";
    plainCsStage1Components: "The best unit's readings have a middle value, their median, of {mb}, and the worst unit's {mw}: a gap of {gap}, while taking a unit apart and putting it back together moved its readings over a spread of about {d}, the noise of a rebuild.", "Las lecturas de la mejor unidad tienen un valor del medio, su mediana, de {mb}, y las de la peor {mw}: una diferencia de {gap}, mientras que desarmar una unidad y volver a armarla movió sus lecturas en un rango de cerca de {d}, el ruido del rearmado.";
    plainCsStage1Variables: "The runs with every setting at its best level have a middle value, their median, of {mb}, and the runs with every setting at its marginal level {mw}: a gap of {gap}, while repeating a run moved its result over a spread of about {d}, the noise of a repeat.", "Las corridas con todos los ajustes en su nivel mejor tienen un valor del medio, su mediana, de {mb}, y las corridas con todos en su nivel marginal {mw}: una diferencia de {gap}, mientras que repetir una corrida movió su resultado en un rango de cerca de {d}, el ruido de una repetición.";
    plainCsPassComponents: "The gap is {ratio} times that noise, past the 1.25 times this method asks for, and every best reading beats every worst one, so the difference lies in the parts themselves rather than in how they were put together.", "La diferencia es {ratio} veces ese ruido, más que las 1.25 veces que pide este método, y cada lectura de la mejor supera a cada lectura de la peor, así que la diferencia está en las piezas mismas y no en cómo se armaron.";
    plainCsPassVariables: "The gap is {ratio} times that noise, past the 1.25 times this method asks for, and every best result beats every marginal one, so the difference is large enough to trace by swapping the settings.", "La diferencia es {ratio} veces ese ruido, más que las 1.25 veces que pide este método, y cada resultado mejor supera a cada resultado marginal, así que la diferencia es lo bastante grande para rastrearla intercambiando los ajustes.";
    plainCsPassNoNoise: "The repeats did not move at all, and every best reading beats every worst one, so the gap stands clear of any noise.", "Las repeticiones no se movieron nada, y cada lectura de la mejor supera a cada lectura de la peor, así que la diferencia queda clara de cualquier ruido.";
    plainCsOverlap: "Some best readings do not beat every worst one, so the two sides are not cleanly apart.", "Algunas lecturas de la mejor no superan a todas las de la peor, así que los dos lados no están bien separados.";
    plainCsShort: "The gap is only {ratio} times that noise, short of the 1.25 times this method asks for.", "La diferencia es solo {ratio} veces ese ruido, menos que las 1.25 veces que pide este método.";
    plainCsStopComponents: "Until stage 1 passes, swapping parts would not give a clear answer: the difference may come from how the units are put together or measured rather than from a part.", "Mientras la etapa 1 no pase, intercambiar piezas no daría una respuesta clara: la diferencia puede venir de cómo se arman o se miden las unidades y no de una pieza.";
    plainCsStopVariables: "Until stage 1 passes, swapping settings would not give a clear answer: the best and marginal levels may be too close, or the cause may be missing from the list.", "Mientras la etapa 1 no pase, intercambiar ajustes no daría una respuesta clara: los niveles mejor y marginal pueden estar demasiado cerca, o la causa puede faltar en la lista.";
    plainCsLimits: "From that noise each side gets a band of ordinary results, wide enough that the noise alone would rarely push a result outside it: from {bl} to {bu} for the best side and from {wl} to {wu} for the worst.", "Con ese ruido cada lado recibe una banda de resultados ordinarios, lo bastante ancha para que el ruido solo rara vez saque un resultado de ella: de {bl} a {bu} para el lado mejor y de {wl} a {wu} para el peor.";
    plainCsBandsOverlap: "The two bands overlap, because the gap between the sides is small next to that noise, so a result can sit inside both: a result counts as moved only when it leaves its own band, and a complete turnaround is harder to tell from noise than when the bands stand apart, so repeat any swap that looks decisive before acting on it.", "Las dos bandas se traslapan, porque la diferencia entre los lados es pequeña frente a ese ruido, así que un resultado puede quedar dentro de ambas: un resultado cuenta como movido solo cuando sale de su propia banda, y una inversión completa es más difícil de distinguir del ruido que cuando las bandas están separadas, así que repite cualquier intercambio que parezca decisivo antes de actuar.";
    plainCsUntrusted: "The swaps are listed in the tables, but their verdicts cannot be trusted until stage 1 passes.", "Los intercambios aparecen en las tablas, pero sus veredictos no son confiables mientras la etapa 1 no pase.";
    plainCsDominantOne: "Swapping {list} turned the results around completely, the best side becoming bad and the worst good, so {list} carries the problem by itself: it is the dominant cause.", "Intercambiar {list} invirtió los resultados por completo, el lado mejor se volvió malo y el peor bueno, así que {list} lleva el problema por sí sola: es la causa dominante.";
    plainCsDominantMany: "Each of {list} turned the results around completely when swapped, so each carries the problem by itself.", "Cada uno de {list} invirtió los resultados por completo al intercambiarlo, así que cada uno lleva el problema por sí solo.";
    plainCsImportantOne: "Swapping {list} moved the results out of their bands without turning them around, so it plays a part, together with something else.", "Intercambiar {list} sacó los resultados de sus bandas sin invertirlos, así que tiene un papel, junto con algo más.";
    plainCsImportantMany: "Swapping {list} one at a time each moved the results out of their bands without turning them around, so each plays a part, and the problem comes from them together.", "Intercambiar {list} uno a la vez sacó cada vez los resultados de sus bandas sin invertirlos, así que cada uno tiene un papel, y el problema viene de ellos juntos.";
    plainCsClearedOne: "{list} left the results inside their bands, so it can be set aside.", "{list} dejó los resultados dentro de sus bandas, así que puede descartarse.";
    plainCsClearedMany: "{list} left the results inside their bands, so they can be set aside.", "{list} dejaron los resultados dentro de sus bandas, así que pueden descartarse.";
    plainCsUnknownOne: "{list} still lacks a result in its own swap, so it is still open.", "A {list} todavía le falta un resultado en su propio intercambio, así que sigue abierto.";
    plainCsUnknownMany: "{list} still lack a result in their own swaps, so they are still open.", "A {list} todavía les falta un resultado en sus propios intercambios, así que siguen abiertos.";
    plainCsUnresolvedOne: "{list} was only swapped together with others, and that group moved the results, so whether it matters is not yet known.", "{list} solo se intercambió junto con otros, y ese grupo movió los resultados, así que aún no se sabe si importa.";
    plainCsUnresolvedMany: "{list} were only swapped together with others, and those groups moved the results, so whether each matters is not yet known.", "{list} solo se intercambiaron junto con otros, y esos grupos movieron los resultados, así que aún no se sabe si cada uno importa.";
    plainCsCappingYes: "The final check, swapping {list} at once, turned the results around completely: together they carry the whole difference.", "La comprobación final, intercambiar {list} a la vez, invirtió los resultados por completo: juntos llevan toda la diferencia.";
    plainCsCappingYesOne: "The final check, swapping {list} again, turned the results around completely: it carries the whole difference.", "La comprobación final, intercambiar {list} de nuevo, invirtió los resultados por completo: lleva toda la diferencia.";
    plainCsCappingNo: "The final check, swapping {list} at once, did not turn the results fully around, so something left out still plays a part.", "La comprobación final, intercambiar {list} a la vez, no invirtió del todo los resultados, así que algo que quedó fuera todavía tiene un papel.";
    plainCsEffectItem: "{effect} for {name}", "{effect} para {name}";
    plainCsEffects: "Reading every result as one small experiment, moving each from the worst side to the best changes the result on average by {list}.", "Leyendo cada resultado como un pequeño experimento, pasar cada uno del lado peor al mejor cambia el resultado en promedio en {list}.";
    plainCsDependsYes: "How much {a} matters depends on {b}: swapping both together moves the result by {effect} more than the two alone add up to, more than the noise explains.", "Cuánto importa {a} depende de {b}: intercambiar ambos juntos mueve el resultado {effect} más de lo que suman los dos por separado, más de lo que explica el ruido.";
    plainCsDependsNo: "How much {a} matters hardly depends on {b}: swapping both together moves the result by only {effect} beyond what the two alone add up to, within the noise.", "Cuánto importa {a} casi no depende de {b}: intercambiar ambos juntos mueve el resultado solo {effect} más allá de lo que suman los dos por separado, dentro del ruido.";
    plainCsMissingCells: "To see how {list} work together, {missing} of the {cells} combinations still need runs.", "Para ver cómo actúan juntos {list}, todavía faltan corridas en {missing} de las {cells} combinaciones.";
    plainCsTooMany: "More than four of them matter, too many to sort out from these runs.", "Importan más de cuatro, demasiados para separarlos con estas corridas.";
    plainCsNextStopComponents: "Next: check how the units are assembled and measured, and repeat stage 1.", "Siguiente paso: revisa cómo se arman y se miden las unidades, y repite la etapa 1.";
    plainCsNextStopVariables: "Next: move the best and marginal levels further apart or add suspects, and repeat stage 1.", "Siguiente paso: separa más los niveles mejor y marginal o agrega sospechosos, y repite la etapa 1.";
    plainCsNextDominantComponents: "Next: compare {list} with good ones feature by feature to find what in it differs, then set how tightly that must be held.", "Siguiente paso: compara {list} con piezas buenas característica por característica para encontrar qué difiere, y luego fija qué tan estrecho debe mantenerse.";
    plainCsNextDominantVariables: "Next: hold {list} at its best level, and find how tightly it must be held.", "Siguiente paso: mantén {list} en su nivel mejor, y encuentra qué tan estrecho debe mantenerse.";
    plainCsNextImportant: "Next: work out how {list} combine, with a small experiment of their own if these runs do not cover every combination, and then set how tightly each must be held.", "Siguiente paso: averigua cómo se combinan {list}, con un pequeño experimento propio si estas corridas no cubren todas las combinaciones, y luego fija qué tan estrecho debe mantenerse cada uno.";
    plainCsNextNoneComponents: "Next: no swap moved the results, so check that the swaps were done right and look at how the units are assembled.", "Siguiente paso: ningún intercambio movió los resultados, así que revisa que los intercambios se hicieron bien y mira cómo se arman las unidades.";
    plainCsNextNoneVariables: "Next: no swap moved the results, so the cause may be a setting not on the list.", "Siguiente paso: ningún intercambio movió los resultados, así que la causa puede ser un ajuste que no está en la lista.";
    plainCsNextSwapComponents: "Next: swap the parts between the two units, one at a time.", "Siguiente paso: intercambia las piezas entre las dos unidades, una a la vez.";
    plainCsNextSwapVariables: "Next: swap the settings between the two sides, one or a few at a time.", "Siguiente paso: intercambia los ajustes entre los dos lados, uno o unos pocos a la vez.";

    // Components search and variables search: The details.
    detailsCsMethodComponents: "Components search (Bhote, World Class Quality, 2000): stage 1 medians {mb} and {mw} from {m} readings each, D = {bigD}, d = (R_best + R_worst)/2 = {d}, D/d = {ratio} against at least 1.25, every best reading beyond every worst one: {sep}.", "Búsqueda de componentes (Bhote, World Class Quality, 2000): medianas de la etapa 1 {mb} y {mw} con {m} lecturas cada una, D = {bigD}, d = (R_mejor + R_peor)/2 = {d}, D/d = {ratio} frente a al menos 1.25, cada lectura de la mejor más allá de cada una de la peor: {sep}.";
    detailsCsMethodVariables: "Variables search (Bhote, World Class Quality, 2000): stage 1 medians {mb} and {mw} from {m} runs each, D = {bigD}, d = (R_best + R_marginal)/2 = {d}, D/d = {ratio} against at least 1.25, every best result beyond every marginal one: {sep}.", "Búsqueda de variables (Bhote, World Class Quality, 2000): medianas de la etapa 1 {mb} y {mw} con {m} corridas cada una, D = {bigD}, d = (R_mejor + R_marginal)/2 = {d}, D/d = {ratio} frente a al menos 1.25, cada resultado mejor más allá de cada marginal: {sep}.";
    detailsCsYes: "yes", "sí";
    detailsCsNo: "no", "no";
    detailsCsLimits: "Decision limits: median ± t(0.975, {df})·d/d₂* = ± {t} × {d}/{d2} = ± {half}, with d₂* = √(d₂² + d₃²/2) for the average of two ranges of {m} values (MSA manual's table).", "Límites de decisión: mediana ± t(0.975, {df})·d/d₂* = ± {t} × {d}/{d2} = ± {half}, con d₂* = √(d₂² + d₃²/2) para el promedio de dos rangos de {m} valores (tabla del manual MSA).";
    detailsCsRules: "A swap is unimportant when both results stay inside their own limits, a dominant cause on a complete reversal (each result outside its own band, toward the other side and at or past the other side's band), and important otherwise; a member of a group that stayed inside, or of one that a smaller swap without it reproduced within the half-width, is cleared.", "Un intercambio es sin importancia cuando ambos resultados quedan dentro de sus propios límites, causa dominante con una inversión completa (cada resultado fuera de su propia banda, hacia el otro lado y en o más allá de la banda del otro lado), e importante en otro caso; un miembro de un grupo que quedó dentro, o de uno que un intercambio menor sin él reprodujo dentro del semiancho, queda descartado.";
    detailsCsOverlap: "The bands overlap: D = {bigD} is at most twice the half-width {half}. A result inside its own band counts as inside even where it also lies inside the other band, and a reversal needs both results outside their own bands, toward the other side.", "Las bandas se traslapan: D = {bigD} es a lo más el doble del semiancho {half}. Un resultado dentro de su propia banda cuenta como dentro aunque también quede dentro de la otra banda, y una inversión requiere ambos resultados fuera de sus propias bandas, hacia el otro lado.";
    detailsCsLeftOut: "{n} of the swaps are left out of the factorial: each holds a member whose own verdict is unknown, unresolved or only from the capping run, which might matter, so its results would not belong to the cells the important members alone set.", "{n} de los intercambios quedan fuera del factorial: cada uno contiene un miembro cuyo propio veredicto es desconocido, sin resolver o solo de la corrida de confirmación, que podría importar, así que sus resultados no pertenecerían a las celdas que fijan solo los miembros importantes.";
    detailsCsFactorial: "Every result as a 2^{k} factorial in {list}: each effect (1/2^(k − 1))·Σ ±ȳ over the {cells} cell means, its standard error σ̂·√(Σ 1/n)/2^(k − 1) = {se} with σ̂ = d/d₂* = {sigma}, and t on {df} degrees of freedom.", "Cada resultado como un factorial 2^{k} en {list}: cada efecto (1/2^(k − 1))·Σ ±ȳ sobre las {cells} medias de celda, su error estándar σ̂·√(Σ 1/n)/2^(k − 1) = {se} con σ̂ = d/d₂* = {sigma}, y t con {df} grados de libertad.";

    // The concentration chart: tables, charts and readings.
    cnCell: "column {column}, row {row}", "columna {column}, fila {row}";
    cnZonesTable: "Defects by place", "Defectos por lugar";
    cnZone: "Zone", "Zona";
    cnCellHead: "Cell", "Celda";
    cnObserved: "Defects", "Defectos";
    cnAreaShare: "Share of the area (%)", "Parte del área (%)";
    cnExpected: "Expected", "Esperados";
    cnDensity: "Density (observed/expected)", "Densidad (observados/esperados)";
    cnStdResidual: "Standardized deviation", "Desviación estandarizada";
    cnContribution: "Contribution to chi-square", "Contribución a chi-cuadrada";
    cnTest: "Test of an even spread", "Prueba de una distribución pareja";
    cnItem: "Item", "Concepto";
    cnValue: "Value", "Valor";
    cnDefects: "Defects counted", "Defectos contados";
    cnZonesCount: "Places", "Lugares";
    cnChiSquare: "Chi-square", "Chi-cuadrada";
    cnDfHead: "Degrees of freedom", "Grados de libertad";
    cnPChi: "p-value (chi-square)", "Valor p (chi-cuadrada)";
    cnSmallest: "Smallest expected count", "Menor conteo esperado";
    cnPExact: "p-value (exact)", "Valor p (exacto)";
    cnPSimulated: "p-value (simulated)", "Valor p (simulado)";
    cnMissingHead: "Defects with no zone or position", "Defectos sin zona o posición";
    cnOutsideHead: "Defects outside the part", "Defectos fuera de la pieza";
    cnHeatTitle: "Concentration chart", "Gráfica de concentración";
    cnHeatKey: "Each cell is shaded by its count of defects, the darkest where they gather most.", "Cada celda se sombrea según su conteo de defectos, la más oscura donde más se juntan.";
    cnBarsTitle: "Concentration chart by {name}", "Gráfica de concentración por {name}";
    cnDefectsAxis: "Defects", "Defectos";
    cnGlossExpected: "Expected count", "Conteo esperado";
    cnGlossExpectedText: "the defects a place would hold if they fell evenly over the part: N times its share of the area.", "los defectos que tendría un lugar si cayeran parejo sobre la pieza: N por su parte del área.";
    cnGlossDensity: "Density", "Densidad";
    cnGlossDensityText: "a place's defects over its expected count: 1 for an even spread, 3 for three times as many.", "los defectos de un lugar entre su conteo esperado: 1 para una distribución pareja, 3 para el triple.";
    cnGlossChi: "Chi-square test of an even spread", "Prueba chi-cuadrada de una distribución pareja";
    cnGlossChiText: "Σ (O − E)²/E over the places, on k − 1 degrees of freedom: large when the defects gather.", "Σ (O − E)²/E sobre los lugares, con k − 1 grados de libertad: grande cuando los defectos se juntan.";
    cnReadGathered: "The defects gather more than an even spread explains (p = {p}).", "Los defectos se juntan más de lo que explica una distribución pareja (p = {p}).";
    cnReadEven: "No sign that the defects gather (p = {p}).", "No hay señal de que los defectos se junten (p = {p}).";

    // The concentration chart: In plain words.
    plainCnIntroZones: "This concentration chart shows where {n} defects fall on the part, counted in {k} zones, to see whether they pile up in one place, which points to whatever touches that spot.", "Esta gráfica de concentración muestra dónde caen {n} defectos en la pieza, contados en {k} zonas, para ver si se amontonan en un lugar, lo que apunta a lo que toque ese punto.";
    plainCnIntroGrid: "This concentration chart shows where {n} defects fall on the part, counted in a grid of {columns} columns by {rows} rows laid over it, columns counted from the left and rows from the bottom, to see whether they pile up in one place, which points to whatever touches that spot.", "Esta gráfica de concentración muestra dónde caen {n} defectos en la pieza, contados en una cuadrícula de {columns} columnas por {rows} filas puesta sobre ella, las columnas contadas desde la izquierda y las filas desde abajo, para ver si se amontonan en un lugar, lo que apunta a lo que toque ese punto.";
    plainCnAreas: "Each zone counts by its size, so a big zone is expected to hold more.", "Cada zona cuenta según su tamaño, así que se espera que una zona grande tenga más.";
    plainCnHottest: "The densest place, {zone}, has {count} defects where an even spread would put about {expected}, {ratio} times as many.", "El lugar más denso, {zone}, tiene {count} defectos donde una distribución pareja pondría cerca de {expected}, {ratio} veces más.";
    plainCnHalfOne: "That place alone holds {defects}% of the defects on {area}% of the part.", "Ese lugar solo tiene {defects}% de los defectos en {area}% de la pieza.";
    plainCnHalfMany: "{list} together hold {defects}% of the defects on {area}% of the part.", "{list} juntos tienen {defects}% de los defectos en {area}% de la pieza.";
    plainCnTest: "If every defect were equally likely to land anywhere on the part, a pile-up this uneven or more would turn up {chance}.", "Si cada defecto tuviera la misma probabilidad de caer en cualquier parte de la pieza, un amontonamiento así de disparejo o más aparecería {chance}.";
    plainCnExact: "With so few defects expected in some places, that chance was worked out by counting every way the {n} defects could fall.", "Con tan pocos defectos esperados en algunos lugares, esa probabilidad se calculó contando cada forma en que podían caer los {n} defectos.";
    plainCnSimulated: "With so few defects expected in some places, that chance comes from dropping {n} defects on the part at random {sims} times.", "Con tan pocos defectos esperados en algunos lugares, esa probabilidad sale de dejar caer {n} defectos al azar sobre la pieza {sims} veces.";
    plainCnRough: "With so few defects expected in some places, that chance is only rough.", "Con tan pocos defectos esperados en algunos lugares, esa probabilidad es solo aproximada.";
    plainCnGathered: "So the data give good reason to conclude that the defects gather in some places more than luck explains.", "Así que los datos dan buenas razones para concluir que los defectos se juntan en algunos lugares más de lo que explica el azar.";
    plainCnEven: "So the data give no sign that the defects gather anywhere more than luck would put them, though that is not proof that they are spread evenly; marking more parts would tell more.", "Así que los datos no dan señal de que los defectos se junten en algún lugar más de lo que los pondría el azar, aunque eso no prueba que estén repartidos parejo; marcar más piezas diría más.";
    plainCnOutsideOne: "1 defect fell outside the part's extent and was left out.", "1 defecto cayó fuera de la extensión de la pieza y se dejó fuera.";
    plainCnOutside: "{count} defects fell outside the part's extent and were left out.", "{count} defectos cayeron fuera de la extensión de la pieza y se dejaron fuera.";
    plainCnMissingOne: "1 defect lacks a zone or a position and was left out.", "1 defecto no tiene zona o posición y se dejó fuera.";
    plainCnMissing: "{count} defects lack a zone or a position and were left out.", "{count} defectos no tienen zona o posición y se dejaron fuera.";
    plainCnNextGathered: "Next: look at what touches {zone} as the part is made, held or carried, such as a fixture, a tool, a step or the way it is packed.", "Siguiente paso: mira qué toca {zone} cuando la pieza se hace, se sujeta o se transporta, como un dispositivo, una herramienta, un paso o la forma de empacarla.";
    plainCnNextEven: "Next: keep marking defects on more parts; if no place stands out, look for a cause that acts on the whole part, such as the material.", "Siguiente paso: sigue marcando defectos en más piezas; si ningún lugar destaca, busca una causa que actúe sobre toda la pieza, como el material.";

    // The concentration chart: The details.
    detailsCnTest: "Pearson's chi-square goodness-of-fit test of an even density per unit area: E = N·a/Σa with N = {n}, χ² = Σ (O − E)²/E = {stat} on {df} degrees of freedom, p = {p}; each place's standardized deviation (O − E)/√E.", "Prueba de bondad de ajuste chi-cuadrada de Pearson de una densidad pareja por unidad de área: E = N·a/Σa con N = {n}, χ² = Σ (O − E)²/E = {stat} con {df} grados de libertad, p = {p}; la desviación estandarizada de cada lugar (O − E)/√E.";
    detailsCnExact: "{small} expected counts are below 5 (the smallest {smallest}), where the chi-square distribution is a poor guide; the exact multinomial p-value, summed over the tables of the {tables} possible whose statistic is at least the observed one, is {p}.", "{small} conteos esperados están por debajo de 5 (el menor {smallest}), donde la distribución chi-cuadrada guía mal; el valor p multinomial exacto, sumado sobre las tablas de las {tables} posibles cuyo estadístico es al menos el observado, es {p}.";
    detailsCnSimulated: "{small} expected counts are below 5 (the smallest {smallest}); by {sims} tables of N defects dropped at random by the shares of the area (NumPy's default_rng, seed {seed}), p = (1 + {extreme})/(1 + {sims}) = {p}.", "{small} conteos esperados están por debajo de 5 (el menor {smallest}); con {sims} tablas de N defectos dejados caer al azar según las partes del área (default_rng de NumPy, semilla {seed}), p = (1 + {extreme})/(1 + {sims}) = {p}.";
    detailsCnNone: "{small} expected counts are below 5 (the smallest {smallest}), with too many defects to count every table or simulate, so the chi-square p-value is only approximate.", "{small} conteos esperados están por debajo de 5 (el menor {smallest}), con demasiados defectos para contar cada tabla o simular, así que el valor p chi-cuadrada es solo aproximado.";
    detailsCnHalf: "The densest places, taken until they hold at least half the defects: {defects}% of the defects on {area}% of the area.", "Los lugares más densos, tomados hasta que tienen al menos la mitad de los defectos: {defects}% de los defectos en {area}% del área.";
    detailsCnSource: "Concentration chart after Bhote (World Class Quality, 2000); the defects are entered by zone or by their coordinates, not marked on a picture of the part.", "Gráfica de concentración según Bhote (World Class Quality, 2000); los defectos se capturan por zona o por sus coordenadas, no se marcan sobre una imagen de la pieza.";
}

fn f(value: &Value) -> f64 {
    value.as_f64().unwrap_or(f64::NAN)
}

fn sig(x: f64) -> Value {
    num("sig6", x)
}

fn indices(value: &Value) -> Vec<usize> {
    value.as_array().map(|items| items.iter().filter_map(|i| i.as_u64().map(|i| i as usize)).collect()).unwrap_or_default()
}

/// The names of the members at `which`, as values for a list.
fn names(value: &Value, which: &[usize]) -> Vec<Value> {
    which.iter().map(|&i| json!(value["items"][i].as_str().unwrap_or(""))).collect()
}

/// The members whose verdict is one of `kinds`.
fn with_verdict(value: &Value, kinds: &[&str]) -> Vec<usize> {
    value["itemVerdicts"]
        .as_array()
        .map(|verdicts| verdicts.iter().enumerate().filter(|(_, v)| kinds.iter().any(|k| v.as_str() == Some(k))).map(|(i, _)| i).collect())
        .unwrap_or_default()
}

/// A sentence about a list of members, in its one or many form.
fn about(value: &Value, which: &[usize], one: &str, many: &str) -> Option<Value> {
    (!which.is_empty()).then(|| m(if which.len() == 1 { one } else { many }, &[("list", list(names(value, which)))]))
}

/// The readings of a components search or a variables search.
pub fn search_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let passes = value["passes"] == json!(true);
    let mut out = vec![p(if passes { "csReadPass" } else { "csReadFail" })];
    if passes {
        if value["bandsOverlap"] == json!(true) {
            out.push(p("csReadOverlap"));
        }
        let (dominant, important) = (with_verdict(value, &["dominant"]), with_verdict(value, &["important"]));
        if !dominant.is_empty() {
            out.push(m("csReadDominant", &[("list", list(names(value, &dominant)))]));
        }
        if !important.is_empty() {
            out.push(m("csReadImportant", &[("list", list(names(value, &important)))]));
        }
    }
    out
}

/// In plain words and The details of a components search or a variables search.
pub fn search_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let variables = meta["kind"] == "variables";
    let pick = |components: &'static str, variables_key: &'static str| if variables { variables_key } else { components };
    let readings = num("count", f(&value["readings"]));
    let stat = |key: &str| num("sig6", f(&value[key]));
    let mut plain = vec![m(pick("plainCsIntroComponents", "plainCsIntroVariables"), &[("m", readings.clone())])];

    // Stage 1.
    let mut stage = vec![m(
        pick("plainCsStage1Components", "plainCsStage1Variables"),
        &[("mb", stat("medianBest")), ("mw", stat("medianWorst")), ("gap", stat("bigD")), ("d", stat("smallD"))],
    )];
    let passes = value["passes"] == json!(true);
    let ratio = num("sig6", f(&value["ratio"]));
    if passes {
        stage.push(if value["ratio"].is_null() {
            p("plainCsPassNoNoise")
        } else {
            m(pick("plainCsPassComponents", "plainCsPassVariables"), &[("ratio", ratio.clone())])
        });
    } else {
        stage.push(if value["separated"] == json!(true) { m("plainCsShort", &[("ratio", ratio.clone())]) } else { p("plainCsOverlap") });
        stage.push(p(pick("plainCsStopComponents", "plainCsStopVariables")));
    }
    plain.push(join(stage));
    let limits = m(
        "plainCsLimits",
        &[
            ("bl", stat_of(&value["bestLimits"][0])),
            ("bu", stat_of(&value["bestLimits"][1])),
            ("wl", stat_of(&value["worstLimits"][0])),
            ("wu", stat_of(&value["worstLimits"][1])),
        ],
    );
    let overlap = value["bandsOverlap"] == json!(true);
    plain.push(if overlap && passes { join(vec![limits, p("plainCsBandsOverlap")]) } else { limits });

    // The swaps.
    let swaps = value["swaps"].as_array().cloned().unwrap_or_default();
    let dominant = with_verdict(value, &["dominant"]);
    let important = with_verdict(value, &["important"]);
    if !swaps.is_empty() && !passes {
        plain.push(p("plainCsUntrusted"));
    } else if !swaps.is_empty() {
        let mut said = Vec::new();
        said.extend(about(value, &dominant, "plainCsDominantOne", "plainCsDominantMany"));
        said.extend(about(value, &important, "plainCsImportantOne", "plainCsImportantMany"));
        said.extend(about(value, &with_verdict(value, &["unimportant", "cleared"]), "plainCsClearedOne", "plainCsClearedMany"));
        said.extend(about(value, &with_verdict(value, &["unknown"]), "plainCsUnknownOne", "plainCsUnknownMany"));
        said.extend(about(value, &with_verdict(value, &["unresolved"]), "plainCsUnresolvedOne", "plainCsUnresolvedMany"));
        if !said.is_empty() {
            plain.push(join(said));
        }
        // The capping run, the last one given.
        if let Some(capping) = swaps.iter().rev().find(|swap| swap["stage"] == json!(3) && swap["verdict"] != "unknown") {
            let members = indices(&capping["members"]);
            let key = match (capping["verdict"] == "dominant", members.len() == 1) {
                (true, true) => "plainCsCappingYesOne",
                (true, false) => "plainCsCappingYes",
                _ => "plainCsCappingNo",
            };
            plain.push(m(key, &[("list", list(names(value, &members)))]));
        }

        // The factorial of the important ones.
        let factorial = &value["factorial"];
        let factors = indices(&factorial["factors"]);
        if factorial["tooMany"] == json!(true) {
            plain.push(p("plainCsTooMany"));
        } else if factorial["complete"] == json!(true) && factors.len() >= 2 {
            let effects = factorial["effects"].as_array().cloned().unwrap_or_default();
            let mains: Vec<Value> = effects
                .iter()
                .filter(|e| indices(&e["term"]).len() == 1)
                .map(|e| {
                    let j = indices(&e["term"])[0];
                    m("plainCsEffectItem", &[("effect", num("stat", f(&e["effect"]))), ("name", names(value, &[factors[j]])[0].clone())])
                })
                .collect();
            let mut said = vec![m("plainCsEffects", &[("list", list(mains))])];
            if let Some(pair) = effects
                .iter()
                .filter(|e| indices(&e["term"]).len() == 2)
                .max_by(|a, b| f(&a["effect"]).abs().total_cmp(&f(&b["effect"]).abs()))
            {
                let term = indices(&pair["term"]);
                let shows = pair["p"].as_f64().is_some_and(|pv| pv < 0.05);
                said.push(m(
                    if shows { "plainCsDependsYes" } else { "plainCsDependsNo" },
                    &[
                        ("a", names(value, &[factors[term[0]]])[0].clone()),
                        ("b", names(value, &[factors[term[1]]])[0].clone()),
                        ("effect", num("stat", f(&pair["effect"]).abs())),
                    ],
                ));
            }
            plain.push(join(said));
        } else if factorial["complete"] == json!(false) && factors.len() >= 2 {
            plain.push(m(
                "plainCsMissingCells",
                &[
                    ("list", list(names(value, &factors))),
                    ("missing", num("count", f(&factorial["missing"]))),
                    ("cells", num("count", (1usize << factors.len()) as f64)),
                ],
            ));
        }
    }

    // What to do next.
    plain.push(if !passes {
        p(pick("plainCsNextStopComponents", "plainCsNextStopVariables"))
    } else if swaps.is_empty() {
        p(pick("plainCsNextSwapComponents", "plainCsNextSwapVariables"))
    } else if !dominant.is_empty() {
        m(pick("plainCsNextDominantComponents", "plainCsNextDominantVariables"), &[("list", list(names(value, &dominant)))])
    } else if !important.is_empty() {
        m("plainCsNextImportant", &[("list", list(names(value, &important)))])
    } else {
        p(pick("plainCsNextNoneComponents", "plainCsNextNoneVariables"))
    });

    // The details.
    let mut details = vec![
        m(
            pick("detailsCsMethodComponents", "detailsCsMethodVariables"),
            &[
                ("mb", sig(f(&value["medianBest"]))),
                ("mw", sig(f(&value["medianWorst"]))),
                ("m", readings.clone()),
                ("bigD", sig(f(&value["bigD"]))),
                ("d", sig(f(&value["smallD"]))),
                ("ratio", num("sig4", f(&value["ratio"]))),
                ("sep", p(if value["separated"] == json!(true) { "detailsCsYes" } else { "detailsCsNo" })),
            ],
        ),
        m(
            "detailsCsLimits",
            &[
                ("df", num("count", f(&value["df"]))),
                ("t", sig(f(&value["t"]))),
                ("d", sig(f(&value["smallD"]))),
                ("d2", sig(f(&value["d2"]))),
                ("half", sig(f(&value["halfWidth"]))),
                ("m", readings),
            ],
        ),
    ];
    if overlap {
        details.push(m("detailsCsOverlap", &[("bigD", sig(f(&value["bigD"]))), ("half", sig(f(&value["halfWidth"])))]));
    }
    if !swaps.is_empty() {
        details.push(p("detailsCsRules"));
    }
    let factorial = &value["factorial"];
    if factorial["leftOut"].as_f64().is_some_and(|n| n > 0.0) {
        details.push(m("detailsCsLeftOut", &[("n", num("count", f(&factorial["leftOut"])))]));
    }
    if factorial["complete"] == json!(true) && indices(&factorial["factors"]).len() >= 2 {
        let factors = indices(&factorial["factors"]);
        details.push(m(
            "detailsCsFactorial",
            &[
                ("k", num("count", factors.len() as f64)),
                ("list", list(names(value, &factors))),
                ("cells", num("count", (1usize << factors.len()) as f64)),
                ("se", sig(f(&factorial["effects"][0]["se"]))),
                ("sigma", sig(f(&value["sigma"]))),
                ("df", num("count", f(&value["df"]))),
            ],
        ));
    }
    (plain, details)
}

fn stat_of(value: &Value) -> Value {
    num("sig6", f(value))
}

/// The p-value the concentration chart reads: the exact or simulated one when an expected count is
/// small, else the chi-square one.
fn concentration_p(value: &Value) -> f64 {
    value["smallP"]["p"].as_f64().unwrap_or_else(|| f(&value["p"]))
}

/// The readings of a concentration chart.
pub fn concentration_readings(_meta: &Value, value: &Value) -> Vec<Value> {
    let pv = concentration_p(value);
    vec![m(if pv < 0.05 { "cnReadGathered" } else { "cnReadEven" }, &[("p", super::p_shown(pv))])]
}

/// In plain words and The details of a concentration chart.
pub fn concentration_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let n = f(&value["N"]);
    let names = crate::scripts::concentration::zone_names(meta, value).unwrap_or_default();
    let name = |i: usize| names.get(i).cloned().unwrap_or_else(|| json!(""));
    let mut intro = vec![if meta["layout"] == "grid" {
        m(
            "plainCnIntroGrid",
            &[
                ("n", num("count", n)),
                ("columns", num("count", f(&value["grid"]["columns"]))),
                ("rows", num("count", f(&value["grid"]["rows"]))),
            ],
        )
    } else {
        m("plainCnIntroZones", &[("n", num("count", n)), ("k", num("count", f(&value["zones"])))])
    }];
    let areas = value["areas"].as_array().map(|a| a.iter().filter_map(Value::as_f64).collect::<Vec<_>>()).unwrap_or_default();
    if areas.windows(2).any(|w| w[0] != w[1]) {
        intro.push(p("plainCnAreas"));
    }
    let mut plain = vec![join(intro)];

    // Where they gather.
    let hottest = value["hottest"].as_u64().unwrap_or(0) as usize;
    let half = indices(&value["half"]);
    let mut where_ = vec![m(
        "plainCnHottest",
        &[
            ("zone", name(hottest)),
            ("count", num("count", f(&value["observed"][hottest]))),
            ("expected", num("sig4", f(&value["expected"][hottest]))),
            ("ratio", num("sig4", f(&value["densities"][hottest]))),
        ],
    )];
    let shares = [("defects", num("fixed2", f(&value["halfDefects"]) * 100.0)), ("area", num("fixed2", f(&value["halfArea"]) * 100.0))];
    if half.len() == 1 && half[0] == hottest {
        where_.push(m("plainCnHalfOne", &shares));
    } else if half.len() > 1 {
        let mut values = vec![("list", list(half.iter().map(|&i| name(i)).collect()))];
        values.extend(shares.iter().cloned());
        where_.push(m("plainCnHalfMany", &values));
    }
    plain.push(join(where_));

    // The test.
    let pv = concentration_p(value);
    let mut test = vec![m("plainCnTest", &[("chance", chance(pv))])];
    match value["smallP"]["method"].as_str() {
        Some("exact") => test.push(m("plainCnExact", &[("n", num("count", n))])),
        Some("simulated") => {
            test.push(m("plainCnSimulated", &[("n", num("count", n)), ("sims", num("count", f(&value["smallP"]["simulations"])))]))
        }
        Some(_) => test.push(p("plainCnRough")),
        None => {}
    }
    let gathered = pv < 0.05;
    test.push(p(if gathered { "plainCnGathered" } else { "plainCnEven" }));
    plain.push(join(test));

    // What was left out.
    let mut left = Vec::new();
    for (field, one, many) in [("outside", "plainCnOutsideOne", "plainCnOutside"), ("missing", "plainCnMissingOne", "plainCnMissing")] {
        let count = f(&value[field]);
        if count == 1.0 {
            left.push(p(one));
        } else if count > 1.0 {
            left.push(m(many, &[("count", num("count", count))]));
        }
    }
    if !left.is_empty() {
        plain.push(join(left));
    }
    plain.push(if gathered { m("plainCnNextGathered", &[("zone", name(hottest))]) } else { p("plainCnNextEven") });

    // The details.
    let mut details = vec![m(
        "detailsCnTest",
        &[
            ("n", num("count", n)),
            ("stat", sig(f(&value["statistic"]))),
            ("df", num("count", f(&value["df"]))),
            ("p", super::p_shown(f(&value["p"]))),
        ],
    )];
    let small = [("small", num("count", f(&value["small"]))), ("smallest", num("sig4", f(&value["smallest"])))];
    let small_p = &value["smallP"];
    match small_p["method"].as_str() {
        Some("exact") => {
            let mut values = small.to_vec();
            values.extend([("tables", num("count", f(&small_p["tables"]))), ("p", super::p_shown(f(&small_p["p"])))]);
            details.push(m("detailsCnExact", &values));
        }
        Some("simulated") => {
            let mut values = small.to_vec();
            values.extend([
                ("sims", num("count", f(&small_p["simulations"]))),
                ("seed", num("count", f(&small_p["seed"]))),
                ("extreme", num("count", f(&small_p["extreme"]))),
                ("p", super::p_shown(f(&small_p["p"]))),
            ]);
            details.push(m("detailsCnSimulated", &values));
        }
        Some(_) => details.push(m("detailsCnNone", &small)),
        None => {}
    }
    details.push(m("detailsCnHalf", &shares));
    details.push(p("detailsCnSource"));
    (plain, details)
}
