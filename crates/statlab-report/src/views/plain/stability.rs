//! The words of Stat › Reliability/Survival › Stability study (P11): its tables and readings, and In
//! plain words and The details. The reader (`scripts/stability.rs`) writes them into the saved result.

use serde_json::{Value, json};

use super::{chance, join, m, num, p, p_shown};

words! {
    // The periods.
    sbMonth: "month", "mes";
    sbMonths: "months", "meses";
    sbWeek: "week", "semana";
    sbWeeks: "weeks", "semanas";
    sbDay: "day", "día";
    sbDays: "days", "días";
    sbQuarter: "quarter", "trimestre";
    sbQuarters: "quarters", "trimestres";
    sbYear: "year", "año";
    sbYears: "years", "años";
    sbPeriodOne: "period", "periodo";
    sbPeriods: "periods", "periodos";

    // The tables.
    sbBatch: "Batch", "Lote";
    sbAllBatches: "All batches", "Todos los lotes";
    sbEveryBatch: "Every batch like these", "Todo lote como estos";
    sbStudy: "Shelf life (the shortest)", "Vida útil (la más corta)";
    sbLifeCaption: "Shelf life, with {level}% confidence that the mean is within the limits", "Vida útil, con {level}% de confianza en que la media está dentro de los límites";
    sbLifeCaptionPercent: "Shelf life, with {level}% confidence that at least {percent}% of the units are within the limits", "Vida útil, con {level}% de confianza en que al menos {percent}% de las unidades están dentro de los límites";
    sbMeets: "The line meets the limit ({unit})", "La recta llega al límite ({unit})";
    sbLife: "Shelf life ({unit})", "Vida útil ({unit})";
    sbLimitMet: "Limit met", "Límite al que llega";
    sbLowerLimit: "Lower limit", "Límite inferior";
    sbUpperLimit: "Upper limit", "Límite superior";
    sbOutside: "None: the bound is outside from the start", "Ninguna: la cota está fuera desde el inicio";
    sbNever: "The bound never meets a limit", "La cota nunca llega a un límite";
    sbTestsCaption: "May the batches share a slope and a line?", "¿Pueden los lotes compartir una pendiente y una recta?";
    sbTestsCaptionOne: "Analysis of variance", "Análisis de varianza";
    sbSource: "Source", "Fuente";
    sbTermTime: "Time", "Tiempo";
    sbTermBatch: "Batch (their levels)", "Lote (sus niveles)";
    sbTermInteraction: "Batch × time (their slopes)", "Lote × tiempo (sus pendientes)";
    sbError: "Error", "Error";
    sbTotal: "Total", "Total";
    sbDf: "DF", "GL";
    sbSs: "SS", "SC";
    sbMs: "MS", "CM";
    sbF: "F", "F";
    sbP: "p-value", "Valor p";
    sbRandomTestsCaption: "Do batches differ? Likelihood-ratio tests", "¿Difieren los lotes? Pruebas de razón de verosimilitudes";
    sbTest: "Tested", "Se prueba";
    sbSlopesVary: "The slopes vary from batch to batch", "Las pendientes varían de lote a lote";
    sbLevelsVary: "The levels vary from batch to batch", "Los niveles varían de lote a lote";
    sbRatio: "Likelihood ratio", "Razón de verosimilitudes";
    sbDeviance: "−2 ln L with it", "−2 ln L con ella";
    sbComponentsCaption: "Variance components", "Componentes de varianza";
    sbLevels: "Between batches (level)", "Entre lotes (nivel)";
    sbSlopes: "Between batches (slope)", "Entre lotes (pendiente)";
    sbWithin: "Error", "Error";
    sbVariance: "Variance", "Varianza";
    sbSe: "Standard error", "Error estándar";
    sbAverageLine: "Average line", "Recta promedio";
    sbRandomLinesCaption: "The average line and each batch's own, as predicted", "La recta promedio y la de cada lote, según se predice";
    sbLinesCaption: "Fitted lines", "Rectas ajustadas";
    sbIntercept: "At time 0", "En el tiempo 0";
    sbSlope: "Change per unit of time ({unit})", "Cambio por unidad de tiempo ({unit})";
    sbFitCaption: "The fit", "El ajuste";
    sbS: "S", "S";
    sbR2: "R² (%)", "R² (%)";
    sbR2Adj: "R² adj (%)", "R² aj (%)";
    sbR2Pred: "R² pred (%)", "R² pred (%)";
    sbUnusualCaption: "Unusual values", "Valores inusuales";
    sbRow: "Row", "Fila";
    sbTime: "Time ({unit})", "Tiempo ({unit})";
    sbMeasured: "Measured", "Medido";
    sbFit: "Fitted", "Ajustado";
    sbResidual: "Residual", "Residuo";
    sbStandardized: "Standardized residual", "Residuo estandarizado";
    sbWhy: "Why", "Motivo";
    sbLarge: "Large residual", "Residuo grande";
    sbFar: "Unusual time", "Tiempo inusual";
    sbBoth: "Large residual and unusual time", "Residuo grande y tiempo inusual";

    // The charts.
    sbName: "{name}", "{name}";
    sbShelfTitle: "Shelf life", "Vida útil";
    sbShelfTitleOf: "Shelf life, from batch {batch}", "Vida útil, según el lote {batch}";
    sbTimeAxis: "Time ({unit})", "Tiempo ({unit})";
    sbLine: "Fitted line", "Recta ajustada";
    sbLineOf: "Batch {batch}", "Lote {batch}";
    sbBound: "{level}% confidence bound of the mean", "Cota de confianza de {level}% de la media";
    sbBoundPercent: "{level}% confidence bound for {percent}% of the units", "Cota de confianza de {level}% para el {percent}% de las unidades";
    sbLifeLine: "Shelf life", "Vida útil";
    sbShelfKey: "Points: the values measured. The shelf life ends where the bound meets the limit.", "Puntos: los valores medidos. La vida útil termina donde la cota llega al límite.";
    sbShelfKeyOf: "Points: that batch's values. It is the batch whose bound meets the limit first.", "Puntos: los valores de ese lote. Es el lote cuya cota llega primero al límite.";
    sbLinesTitle: "Every batch", "Todos los lotes";
    sbLinesKey: "Each batch's line and the values measured.", "La recta de cada lote y los valores medidos.";
    sbLinesKeyRandom: "Each batch's line, drawn toward the average line, and the values measured.", "La recta de cada lote, acercada a la recta promedio, y los valores medidos.";

    // The readings.
    sbReadSingle: "A straight line of {response} against time from {n} values of one batch.", "Una recta de {response} contra el tiempo con {n} valores de un lote.";
    sbReadSeparate: "The batches' slopes may differ (p = {p}, below {alpha}), so each batch keeps its own line, from {n} values in all.", "Las pendientes de los lotes pueden diferir (p = {p}, menor que {alpha}), así que cada lote conserva su propia recta, con {n} valores en total.";
    sbReadParallel: "The batches may share a slope (p = {pSlopes}) but not a level (p = {p}, below {alpha}): parallel lines, from {n} values in all.", "Los lotes pueden compartir la pendiente (p = {pSlopes}), pero no el nivel (p = {p}, menor que {alpha}): rectas paralelas, con {n} valores en total.";
    sbReadPooled: "Neither the slopes (p = {pSlopes}) nor the levels (p = {p}) of the batches differ at {alpha}: one line for all, from {n} values.", "Ni las pendientes (p = {pSlopes}) ni los niveles (p = {p}) de los lotes difieren al nivel {alpha}: una sola recta para todos, con {n} valores.";
    sbReadRandom: "The {batches} batches are taken as a sample of all the batches to come.", "Los {batches} lotes se toman como una muestra de todos los lotes por venir.";
    sbReadLife: "The shelf life is {life} {unit}, rounded down.", "La vida útil es de {life} {unit}, redondeada hacia abajo.";
    sbReadLifeLine: "The shelf life is {life} {unit}, rounded down; the line itself meets the limit at {meets}.", "La vida útil es de {life} {unit}, redondeada hacia abajo; la recta misma llega al límite en {meets}.";
    sbReadBeyond: "The shelf life lies past the last time measured, {last} {unit}: it assumes that the change goes on in a straight line.", "La vida útil queda más allá del último tiempo medido, {last} {unit}: supone que el cambio sigue en línea recta.";
    sbReadTwoSided: "With two limits, half of the {miss}% error is kept for each side.", "Con dos límites, la mitad del error de {miss}% se guarda para cada lado.";
    sbReadFewBatches: "{batches} batches say little about how batches vary; the bound allows for that and is wide.", "{batches} lotes dicen poco de cuánto varían los lotes; la cota lo tiene en cuenta y queda ancha.";

    // The glossary.
    sbTermLife: "Shelf life", "Vida útil";
    sbTermLifeText: "how long the product can be kept with the stated confidence of staying within its limits.", "cuánto tiempo puede guardarse el producto con la confianza indicada de que sigue dentro de sus límites.";
    sbTermBound: "Confidence bound", "Cota de confianza";
    sbTermBoundText: "the edge of what the data leave possible for the line, on the side of the limit.", "el borde de lo que los datos dejan posible para la recta, del lado del límite.";
    sbTermPool: "Pooling the batches", "Agrupar los lotes";
    sbTermPoolText: "fitting one slope, or one line, to several batches when the data do not show that they differ.", "ajustar una misma pendiente, o una misma recta, a varios lotes cuando los datos no muestran que difieran.";

    // In plain words.
    plainSbLife: "How long can the product be kept before it slips out of its limits? These measurements support {life} {unit}.", "¿Cuánto tiempo puede guardarse el producto antes de salirse de sus límites? Estas mediciones respaldan {life} {unit}.";
    plainSbLifeShort: "How long can the product be kept before it slips out of its limits? These measurements support less than one {unit}.", "¿Cuánto tiempo puede guardarse el producto antes de salirse de sus límites? Estas mediciones respaldan menos de un {unit}.";
    plainSbLifeNever: "How long can the product be kept before it slips out of its limits? These measurements cannot say, because they show no change that would surely carry it out.", "¿Cuánto tiempo puede guardarse el producto antes de salirse de sus límites? Estas mediciones no permiten decirlo, porque no muestran un cambio que de seguro lo lleve fuera.";
    plainSbLifeNone: "How long can the product be kept before it slips out of its limits? These measurements support no shelf life at all: already at the start, they leave room for it to be outside.", "¿Cuánto tiempo puede guardarse el producto antes de salirse de sus límites? Estas mediciones no respaldan ninguna vida útil: ya desde el inicio dejan lugar a que esté fuera.";
    plainSbNeverUse: "Do not read that as a product that lasts for ever. Quote no more than the longest time measured, {last} {unit}, and keep measuring.", "No lo leas como un producto que dura para siempre. No prometas más que el tiempo más largo medido, {last} {unit}, y sigue midiendo.";
    plainSbSure: "That date is on the careful side. If the study were repeated many times, a date worked out this way would come out too long only {chance}.", "Esa fecha va del lado prudente. Si el estudio se repitiera muchas veces, una fecha calculada así saldría demasiado larga solo {chance}.";
    plainSbSureRandom: "That date leaves room for doubt, but it leans on how well a few batches show how all batches vary. In our trials with made-up studies of 3 to 10 batches, dates worked out this way came out too long about 7 to 10 times in 100, more often with fewer batches.", "Esa fecha deja margen a la duda, pero se apoya en qué tan bien unos pocos lotes muestran cómo varían todos. En nuestras pruebas con estudios inventados de 3 a 10 lotes, las fechas calculadas así salieron demasiado largas unas 7 a 10 veces de cada 100, más seguido con menos lotes.";
    plainSbLine: "The straight line through the measurements itself reaches the limit later, at about {meets} {unit}; the difference is the room left for doubt.", "La propia recta que pasa por las mediciones llega al límite más tarde, cerca de {meets} {unit}; la diferencia es el margen que se deja a la duda.";
    plainSbMean: "It speaks of the average of each batch. Single units scatter about their average, so at that date up to about half of them could already be past the limit.", "Habla del promedio de cada lote. Las unidades sueltas se dispersan alrededor de su promedio, así que en esa fecha hasta cerca de la mitad podría haber pasado ya el límite.";
    plainSbPercent: "Until then, at least {percent} of every 100 units should still be within the limits.", "Hasta entonces, al menos {percent} de cada 100 unidades deberían seguir dentro de los límites.";
    plainSbSeparate: "The batches may not all change at the same pace. To be safe, each one gets a date of its own, and the batch that runs out first, {batch}, sets the date for all.", "Puede que no todos los lotes cambien al mismo ritmo. Para ir a lo seguro, cada uno recibe su propia fecha, y el lote que se agota primero, {batch}, pone la fecha de todos.";
    plainSbParallel: "The batches change at much the same pace, but they did not all start from the same place. The batch that runs out first, {batch}, sets the date for all.", "Los lotes cambian casi al mismo ritmo, pero no todos partieron del mismo lugar. El lote que se agota primero, {batch}, pone la fecha de todos.";
    plainSbSeparateOnly: "The batches may not all change at the same pace, so each one was looked at on its own.", "Puede que no todos los lotes cambien al mismo ritmo, así que cada uno se miró por separado.";
    plainSbParallelOnly: "The batches change at much the same pace, but they did not all start from the same place.", "Los lotes cambian casi al mismo ritmo, pero no todos partieron del mismo lugar.";
    plainSbPooled: "The batches behave so much alike that all their measurements could be put together, which makes the answer surer.", "Los lotes se comportan de forma tan parecida que todas sus mediciones pudieron juntarse, lo que da una respuesta más segura.";
    plainSbOneBatch: "It rests on a single batch. Another batch may start lower or change faster, so measure at least three before you promise a date.", "Se apoya en un solo lote. Otro lote puede partir de más abajo o cambiar más rápido, así que mide al menos tres antes de prometer una fecha.";
    plainSbRandom: "It is meant for the batches you will make, not only for the {batches} measured: these are taken as a fair sample of the rest.", "Está pensada para los lotes que harás, no solo para los {batches} medidos: estos se toman como una muestra fiel de los demás.";
    plainSbRandomSlopes: "Batches may not all change at the same pace, and the date allows for one that changes faster than those seen.", "Puede que no todos los lotes cambien al mismo ritmo, y la fecha tiene en cuenta uno que cambie más rápido que los vistos.";
    plainSbRandomLevels: "Batches change at much the same pace but start from different places, and the date allows for one that starts closer to the limit than those seen.", "Los lotes cambian casi al mismo ritmo, pero parten de lugares distintos, y la fecha tiene en cuenta uno que parta más cerca del límite que los vistos.";
    plainSbRandomFew: "With only {batches} batches, how much batches differ is hard to tell, and the date is short to allow for it. More batches would help more than more measurements of these.", "Con solo {batches} lotes, es difícil saber cuánto difieren los lotes, y la fecha es corta para tenerlo en cuenta. Más lotes ayudarían más que más mediciones de estos.";
    plainSbBeyond: "Nothing has been measured past {last} {unit}. The rest of that time is a guess that the change will go on at the same pace, so keep measuring and work the date out again.", "No se ha medido nada después de {last} {unit}. El resto de ese tiempo es una suposición de que el cambio seguirá al mismo ritmo, así que sigue midiendo y vuelve a calcular la fecha.";
    plainSbInside: "It falls within the time you have measured, up to {last} {unit}, so it does not lean on a guess about later on.", "Cae dentro del tiempo que has medido, hasta {last} {unit}, así que no se apoya en una suposición sobre lo que viene después.";
    plainSbCheckRow: "Look again at row {row}: its value, {value}, is further from its line than the others. It may be a slip in a measurement or in the typing.", "Mira de nuevo la fila {row}: su valor, {value}, queda más lejos de su recta que los demás. Puede ser un descuido al medir o al escribir.";
    plainSbCheckRows: "Look again at rows {rows}: their values are further from their lines than the others. They may be slips in measuring or in the typing.", "Mira de nuevo las filas {rows}: sus valores quedan más lejos de sus rectas que los demás. Pueden ser descuidos al medir o al escribir.";
    plainSbNext: "Next: look at the first graph. If the points bend instead of following the line, this date cannot be trusted, and the later points say more than the early ones. Store the batches as your customers do, since heat and damp shorten every date.", "Siguiente paso: mira la primera gráfica. Si los puntos se curvan en vez de seguir la recta, no puedes fiarte de esta fecha, y los puntos más tardíos dicen más que los primeros. Guarda los lotes como lo hacen tus clientes, porque el calor y la humedad acortan toda fecha.";
    plainSbNextNone: "Next: check whether the product left the line too close to its limit, or whether the measurements scatter so much that they hide where it stands. Measuring several units each time helps with the second.", "Siguiente paso: revisa si el producto salió de la línea demasiado cerca de su límite, o si las mediciones se dispersan tanto que esconden dónde está. Medir varias unidades cada vez ayuda con lo segundo.";

    // The details.
    detailsSbModelSingle: "y = a + b·x + ε by least squares; S = {s} on {df} degrees of freedom.", "y = a + b·x + ε por mínimos cuadrados; S = {s} con {df} grados de libertad.";
    detailsSbModelSeparate: "Model: yᵢⱼ = aᵢ + bᵢ·xᵢⱼ + ε, a line for each batch with one variance for all; S = {s} on {df} degrees of freedom.", "Modelo: yᵢⱼ = aᵢ + bᵢ·xᵢⱼ + ε, una recta para cada lote con una sola varianza para todos; S = {s} con {df} grados de libertad.";
    detailsSbModelParallel: "Model: yᵢⱼ = aᵢ + b·xᵢⱼ + ε, lines of one slope; S = {s} on {df} degrees of freedom.", "Modelo: yᵢⱼ = aᵢ + b·xᵢⱼ + ε, rectas de una misma pendiente; S = {s} con {df} grados de libertad.";
    detailsSbModelPooled: "Model: yᵢⱼ = a + b·xᵢⱼ + ε, one line for every batch; S = {s} on {df} degrees of freedom.", "Modelo: yᵢⱼ = a + b·xᵢⱼ + ε, una sola recta para todos los lotes; S = {s} con {df} grados de libertad.";
    detailsSbPool: "Pooling as ICH Q1E proposes it: first the slopes, F = {fSlopes}, p = {pSlopes}, then the levels, F = {fLevels}, p = {pLevels}, each sum of squares over the error mean square of the lines fitted batch by batch ({dfError} degrees of freedom), stopping at the first p below {alpha}. The level is this high because pooling batches that differ makes the shelf life too long.", "Agrupamiento como lo propone la guía ICH Q1E: primero las pendientes, F = {fSlopes}, p = {pSlopes}, y luego los niveles, F = {fLevels}, p = {pLevels}, cada suma de cuadrados sobre el cuadrado medio del error de las rectas ajustadas lote por lote ({dfError} grados de libertad), hasta el primer p menor que {alpha}. El nivel es tan alto porque agrupar lotes que difieren alarga de más la vida útil.";
    detailsSbMean: "Shelf life: the first time at which ŷ(x) ± t·S·√h(x), with − for a lower limit and + for an upper one, meets it, with h(x) the variance of the line over σ² and t = {t} the {one}% quantile of Student's t, solved in closed form.", "Vida útil: el primer tiempo en que ŷ(x) ± t·S·√h(x), con − para un límite inferior y + para uno superior, llega a él, con h(x) la varianza de la recta entre σ² y t = {t} el cuantil de {one}% de la t de Student, resuelto en forma cerrada.";
    detailsSbPercent: "Shelf life: the first time at which the bound of the percentile, ŷ(x) ± t′·S·√h(x), with − for a lower limit and + for an upper one, meets it, with t′ the {one}% quantile of the noncentral t of noncentrality z/√h(x), z = {z}. That is exact for normal errors; common quality software approximates the percentile's bound with normal quantiles, which gives a somewhat longer shelf life from few values.", "Vida útil: el primer tiempo en que la cota del percentil, ŷ(x) ± t′·S·√h(x), con − para un límite inferior y + para uno superior, llega a él, con t′ el cuantil de {one}% de la t no central de no centralidad z/√h(x), z = {z}. Es exacta para errores normales; el software de calidad habitual aproxima la cota del percentil con cuantiles normales, lo que da una vida útil algo más larga con pocos valores.";
    detailsSbShortest: "Each batch has its own, and the shortest is the study's, so the confidence holds for the batches measured.", "Cada lote tiene la suya, y la más corta es la del estudio, así que la confianza vale para los lotes medidos.";
    detailsSbTrend: "StatLab does not first ask that the slope be significant, as common quality software does: where the line is flat within its error, the bound may still meet the limit, or never does, and the table says which.", "StatLab no exige antes que la pendiente sea significativa, como hace el software de calidad habitual: donde la recta es plana dentro de su error, la cota aún puede llegar al límite, o no llega nunca, y la tabla dice cuál.";
    detailsSbTwoSided: "Two limits and a change that could go either way: each side takes half the error, ({level}% confidence between them). If the response can only fall, or only rise, say so and the whole error goes to that side.", "Dos límites y un cambio que podría ir en cualquier sentido: cada lado toma la mitad del error ({level}% de confianza entre ambos). Si la respuesta solo puede bajar, o solo subir, indícalo y todo el error irá a ese lado.";
    detailsSbRandomModel: "Model: y = β₀ + β₁·x + bᵢ + dᵢ·x + ε, with independent bᵢ ~ N(0, σ²_b), dᵢ ~ N(0, σ²_d) and ε ~ N(0, σ²), by restricted maximum likelihood; −2 ln L = {deviance}. A component is kept while its likelihood-ratio test is significant at {alpha}, the slopes' first: p = {pSlopes} for the slopes and {pLevels} for the levels.", "Modelo: y = β₀ + β₁·x + bᵢ + dᵢ·x + ε, con bᵢ ~ N(0, σ²_b), dᵢ ~ N(0, σ²_d) y ε ~ N(0, σ²) independientes, por máxima verosimilitud restringida; −2 ln L = {deviance}. Un componente se conserva mientras su prueba de razón de verosimilitudes sea significativa al nivel {alpha}, primero el de las pendientes: p = {pSlopes} para las pendientes y {pLevels} para los niveles.";
    detailsSbRandomPooled: "Batches as a random sample: neither the slopes (p = {pSlopes}) nor the levels (p = {pLevels}) vary at {alpha} by their restricted likelihood-ratio tests, so the model is one line, y = a + b·x + ε, by least squares; S = {s} on {df} degrees of freedom.", "Lotes como muestra aleatoria: ni las pendientes (p = {pSlopes}) ni los niveles (p = {pLevels}) varían al nivel {alpha} según sus pruebas de razón de verosimilitudes restringidas, así que el modelo es una sola recta, y = a + b·x + ε, por mínimos cuadrados; S = {s} con {df} grados de libertad.";
    detailsSbRandomTests: "Each p-value is ½P(χ²₁ > d), since a variance cannot fall below 0 and half the time its estimate is 0 when there is none. Common quality software takes a mixture of 1 and 2 degrees of freedom for the slopes, which fits a model that also has their covariance.", "Cada valor p es ½P(χ²₁ > d), porque una varianza no puede bajar de 0 y la mitad de las veces su estimación es 0 cuando no la hay. El software de calidad habitual toma para las pendientes una mezcla de 1 y 2 grados de libertad, que corresponde a un modelo que además tiene su covarianza.";
    detailsSbRandomBound: "Shelf life: the first time at which ŷ(x) ± t′·se(ŷ(x)), with − for a lower limit and + for an upper one, meets it, for the percentile over all batches and units, whose variance is σ²_b + x²·σ²_d + σ². t′ is the {one}% quantile of the noncentral t with Satterthwaite's degrees of freedom for that variance ({df} at the shelf life), as Mee and Owen (1983) do for a one-way layout; common quality software takes normal quantiles, which are too short on doubt with few batches. The model is chosen by tests and the variances come from few batches, so the confidence held is somewhat below the level: 91 to 93% of simulated studies of 3 to 10 batches at 95%.", "Vida útil: el primer tiempo en que ŷ(x) ± t′·ee(ŷ(x)), con − para un límite inferior y + para uno superior, llega a él, para el percentil sobre todos los lotes y unidades, cuya varianza es σ²_b + x²·σ²_d + σ². t′ es el cuantil de {one}% de la t no central con los grados de libertad de Satterthwaite de esa varianza ({df} en la vida útil), como hacen Mee y Owen (1983) para un diseño de una vía; el software de calidad habitual toma cuantiles normales, que cuentan muy poca duda con pocos lotes. El modelo se elige con pruebas y las varianzas salen de pocos lotes, así que la confianza que se cumple queda algo por debajo del nivel: entre 91 y 93% de estudios simulados de 3 a 10 lotes al 95%.";
    detailsSbExtrapolate: "The last time measured is {last} {unit}. For medicines, ICH Q1E lets a proposed shelf life go past the long-term data by no more than their own length and no more than 12 months, and only with a statistical analysis and supporting data; other products have rules of their own.", "El último tiempo medido es {last} {unit}. Para medicamentos, la guía ICH Q1E permite que la vida útil propuesta pase de los datos de largo plazo no más que su propia duración ni más de 12 meses, y solo con un análisis estadístico y datos de apoyo; otros productos tienen sus propias reglas.";
    detailsSbAssume: "Assumes a straight line in time over the whole shelf life, independent normal errors with one variance for every batch and time, and storage like the study's. A loss in proportion to what is left is straight on the logarithm: analyze the logarithm of the response and of the limit.", "Supone una recta en el tiempo durante toda la vida útil, errores normales e independientes con una misma varianza en todos los lotes y tiempos, y un almacenamiento como el del estudio. Una pérdida proporcional a lo que queda es recta en el logaritmo: analiza el logaritmo de la respuesta y del límite.";
    detailsSbReference: "ICH, Q1E Evaluation of Stability Data (2003); Chow, Statistical Design and Analysis of Stability Studies (2007).", "ICH, Q1E Evaluation of Stability Data (2003); Chow, Statistical Design and Analysis of Stability Studies (2007).";
    detailsSbReferenceRandom: "ICH, Q1E Evaluation of Stability Data (2003); Chow, Statistical Design and Analysis of Stability Studies (2007); Mee and Owen, Journal of the American Statistical Association 78 (1983), for the bound.", "ICH, Q1E Evaluation of Stability Data (2003); Chow, Statistical Design and Analysis of Stability Studies (2007); Mee y Owen, Journal of the American Statistical Association 78 (1983), para la cota.";
}

/// The word for so many periods: one or several.
fn unit_of(meta: &Value, several: bool) -> Value {
    let (one, many) = match meta["unit"].as_str() {
        Some("month") => ("sbMonth", "sbMonths"),
        Some("week") => ("sbWeek", "sbWeeks"),
        Some("day") => ("sbDay", "sbDays"),
        Some("quarter") => ("sbQuarter", "sbQuarters"),
        Some("year") => ("sbYear", "sbYears"),
        _ => ("sbPeriodOne", "sbPeriods"),
    };
    p(if several { many } else { one })
}

/// The periods' word for a heading.
pub fn units(meta: &Value) -> Value {
    unit_of(meta, true)
}

/// A shelf life rounded down, as one must be to keep its confidence: whole periods from 100 on, a
/// decimal from 1, and three digits below.
fn rounded_down(life: f64) -> Value {
    let down = |by: f64| (life * by * (1.0 + 1e-12)).floor() / by;
    if life >= 1e6 {
        num("sig4", life)
    } else if life >= 100.0 {
        num("number", down(1.0))
    } else if life >= 1.0 {
        num("number", down(10.0))
    } else {
        num("sig2", life)
    }
}

fn near(v: f64) -> Value {
    num("sig3", v)
}

fn test<'a>(value: &'a Value, term: &str) -> Option<&'a Value> {
    value["tests"].as_array()?.iter().find(|t| t["term"] == term)
}

fn p_of(value: &Value, term: &str) -> Value {
    p_shown(test(value, term).and_then(|t| t["p"].as_f64()).unwrap_or(f64::NAN))
}

fn count_of(value: &Value) -> f64 {
    value["batches"].as_array().map_or(0, Vec::len) as f64
}

/// Where the line that sets the shelf life itself meets the limit, a little after its bound; a
/// percentile's bound is another matter.
fn line_meets(meta: &Value, value: &Value) -> Option<f64> {
    let own_lines = matches!(value["model"].as_str(), Some("separate" | "parallel"));
    let meets = if meta["random"] == true && own_lines {
        &value["mean"]["meets"]
    } else {
        &value["lines"].as_array()?.get(value["shortest"].as_u64().unwrap_or(0) as usize)?["meets"]
    };
    meets.as_f64().filter(|meets| meta["percent"].is_null() && *meets >= 1.0)
}

/// The readings under the tables.
pub fn readings(meta: &Value, value: &Value) -> Vec<Value> {
    let random = meta["random"] == true;
    let response = json!(meta["response"].as_str().unwrap_or_default());
    let n = num("count", value["n"].as_f64().unwrap_or(f64::NAN));
    let alpha = num("number", meta["alpha"].as_f64().unwrap_or(f64::NAN));
    let batches = count_of(value);
    let mut out = Vec::new();
    if random {
        out.push(m("sbReadRandom", &[("batches", num("count", batches))]));
    }
    let slopes = ("pSlopes", p_of(value, "interaction"));
    out.push(match value["model"].as_str() {
        Some("separate") => m("sbReadSeparate", &[("p", p_of(value, "interaction")), ("alpha", alpha), ("n", n)]),
        Some("parallel") => m("sbReadParallel", &[slopes, ("p", p_of(value, "batch")), ("alpha", alpha), ("n", n)]),
        Some("pooled") => m("sbReadPooled", &[slopes, ("p", p_of(value, "batch")), ("alpha", alpha), ("n", n)]),
        _ => m("sbReadSingle", &[("response", response), ("n", n)]),
    });
    let last = value["lastTime"].as_f64().unwrap_or(f64::NAN);
    if let Some(life) = value["life"].as_f64() {
        let said = [("life", rounded_down(life)), ("unit", unit_of(meta, !(1.0..1.1).contains(&life)))];
        out.push(match line_meets(meta, value) {
            Some(meets) => m("sbReadLifeLine", &[said[0].clone(), said[1].clone(), ("meets", near(meets))]),
            None => m("sbReadLife", &said),
        });
    }
    if value["life"].as_f64().is_some_and(|life| life > last) {
        out.push(m("sbReadBeyond", &[("last", num("number", last)), ("unit", unit_of(meta, last != 1.0))]));
    }
    if sides(meta) == 2.0 {
        out.push(m("sbReadTwoSided", &[("miss", num("sig4", 100.0 - meta["level"].as_f64().unwrap_or(f64::NAN)))]));
    }
    if random && value["model"] != "pooled" && batches < 6.0 {
        out.push(m("sbReadFewBatches", &[("batches", num("count", batches))]));
    }
    out
}

/// How many sides the error is split between.
fn sides(meta: &Value) -> f64 {
    if meta["lower"].is_number() && meta["upper"].is_number() && meta["change"] == "either" { 2.0 } else { 1.0 }
}

/// In plain words and The details.
pub fn stability_story(meta: &Value, value: &Value) -> (Vec<Value>, Vec<Value>) {
    let random = meta["random"] == true;
    let model = value["model"].as_str().unwrap_or("single");
    let level = meta["level"].as_f64().unwrap_or(f64::NAN);
    let miss = 1.0 - level / 100.0;
    let batches = count_of(value);
    let life = value["life"].as_f64();
    let last = value["lastTime"].as_f64().unwrap_or(f64::NAN);
    let last_said = [("last", num("number", last)), ("unit", unit_of(meta, last != 1.0))];
    let state = value["state"].as_str().unwrap_or("never");
    let lines = value["lines"].as_array().map_or(&[][..], Vec::as_slice);
    let setting = lines.get(value["shortest"].as_u64().unwrap_or(0) as usize);
    let own_lines = matches!(model, "separate" | "parallel");

    let mut plain = Vec::new();
    match life {
        Some(life) => {
            let mut told = vec![if life < 1.0 {
                m("plainSbLifeShort", &[("unit", unit_of(meta, false))])
            } else {
                m("plainSbLife", &[("life", rounded_down(life)), ("unit", unit_of(meta, life >= 1.1))])
            }];
            told.push(if random { p("plainSbSureRandom") } else { m("plainSbSure", &[("chance", chance(miss))]) });
            if let Some(meets) = line_meets(meta, value) {
                told.push(m("plainSbLine", &[("meets", near(meets)), ("unit", unit_of(meta, true))]));
            }
            plain.push(join(told));
            plain.push(match meta["percent"].as_f64() {
                Some(percent) => m("plainSbPercent", &[("percent", num("number", percent))]),
                None => p("plainSbMean"),
            });
        }
        None if state == "outside" => plain.push(p("plainSbLifeNone")),
        None => plain.push(join(vec![p("plainSbLifeNever"), m("plainSbNeverUse", &last_said)])),
    }

    // The batches.
    let said = [("batches", num("count", batches))];
    let batch = ("batch", setting.map_or(json!("–"), |line| line["batch"].clone()));
    let telling = life.is_some() || state == "outside";
    plain.push(if random {
        let mut told = vec![m("plainSbRandom", &said)];
        match model {
            "separate" => told.push(p("plainSbRandomSlopes")),
            "parallel" => told.push(p("plainSbRandomLevels")),
            _ => told.push(p("plainSbPooled")),
        }
        if own_lines && batches < 6.0 {
            told.push(m("plainSbRandomFew", &said));
        }
        join(told)
    } else {
        match (model, telling) {
            ("separate", true) => m("plainSbSeparate", &[batch]),
            ("parallel", true) => m("plainSbParallel", &[batch]),
            ("separate", false) => p("plainSbSeparateOnly"),
            ("parallel", false) => p("plainSbParallelOnly"),
            ("pooled", _) => p("plainSbPooled"),
            _ => p("plainSbOneBatch"),
        }
    });

    if let Some(life) = life {
        plain.push(m(if life > last { "plainSbBeyond" } else { "plainSbInside" }, &last_said));
    }
    let odd: Vec<&Value> = value["unusual"].as_array().map(|rows| rows.iter().filter(|u| u["large"] == true).collect()).unwrap_or_default();
    let row = |u: &Value| num("count", u["row"].as_f64().unwrap_or(f64::NAN));
    match odd.as_slice() {
        [] => {}
        [one] => plain.push(m("plainSbCheckRow", &[("row", row(one)), ("value", num("number", one["y"].as_f64().unwrap_or(f64::NAN)))])),
        // One value in twenty lies that far by chance: more than a few are told by the table.
        many if many.len() <= 6 => plain.push(m("plainSbCheckRows", &[("rows", super::list(many.iter().map(|u| row(u)).collect()))])),
        _ => {}
    }
    plain.push(p(if state == "outside" { "plainSbNextNone" } else { "plainSbNext" }));

    let mut details = Vec::new();
    let df = ("df", num("count", value["df"].as_f64().unwrap_or(f64::NAN)));
    let s = ("s", num("sig5", value["s"].as_f64().unwrap_or(f64::NAN)));
    let alpha = ("alpha", num("number", meta["alpha"].as_f64().unwrap_or(f64::NAN)));
    let ps = [("pSlopes", p_of(value, "interaction")), ("pLevels", p_of(value, "batch"))];
    let one = 100.0 - 100.0 * miss / sides(meta);
    let one_side = ("one", num("sig5", one));
    let score = meta["percent"].as_f64().map(|percent| -statlab_core::pymath::normal_inv_cdf((100.0 - percent) / 100.0));
    if random && own_lines {
        let [slopes, levels] = ps;
        let deviance = ("deviance", num("sig6", value["minusTwoLogL"].as_f64().unwrap_or(f64::NAN)));
        details.push(m("detailsSbRandomModel", &[deviance, alpha, slopes, levels]));
        details.push(p("detailsSbRandomTests"));
        let df = ("df", num("sig3", value["df"].as_f64().unwrap_or(f64::NAN)));
        details.push(m("detailsSbRandomBound", &[one_side, df]));
    } else {
        if random {
            let [slopes, levels] = ps;
            details.push(m("detailsSbRandomPooled", &[slopes, levels, alpha, s, df]));
            details.push(p("detailsSbRandomTests"));
        } else {
            details.push(m(
                match model {
                    "separate" => "detailsSbModelSeparate",
                    "parallel" => "detailsSbModelParallel",
                    "pooled" => "detailsSbModelPooled",
                    _ => "detailsSbModelSingle",
                },
                &[s, df],
            ));
            if batches > 1.0 {
                let f_of = |term: &str| num("sig4", test(value, term).and_then(|t| t["f"].as_f64()).unwrap_or(f64::NAN));
                let error = ("dfError", num("count", value["error"]["df"].as_f64().unwrap_or(f64::NAN)));
                let [slopes, levels] = ps;
                details.push(m(
                    "detailsSbPool",
                    &[("fSlopes", f_of("interaction")), slopes, ("fLevels", f_of("batch")), levels, error, alpha],
                ));
            }
        }
        match score {
            Some(z) => details.push(m("detailsSbPercent", &[one_side, ("z", num("sig5", z))])),
            None => {
                let nu = value["df"].as_f64().unwrap_or(f64::NAN);
                let t = -statlab_core::scipy::t_quantile(miss / sides(meta), nu);
                details.push(m("detailsSbMean", &[("t", num("sig5", t)), one_side]));
            }
        }
        if own_lines {
            details.push(p("detailsSbShortest"));
        }
        details.push(p("detailsSbTrend"));
    }
    if sides(meta) == 2.0 {
        details.push(m("detailsSbTwoSided", &[("level", num("number", level))]));
    }
    details.push(m("detailsSbExtrapolate", &last_said));
    details.push(p("detailsSbAssume"));
    details.push(p(if random && own_lines { "detailsSbReferenceRandom" } else { "detailsSbReference" }));
    (plain, details)
}
